//! Thumbnail previews for the library list.
//!
//! Worker threads parse each model and draw it with a small software
//! rasterizer (iso view, flat shading, 2×2 supersampling), so thumbnails never
//! compete with the window for the GPU. Results are cached as PNG files in the
//! user's cache folder, keyed by file name, size and modification time, so a
//! thumbnail is drawn once and survives moves and renames of the folder. Files
//! that no list has used for a while are removed when the program starts.

use crate::loader::load_scene;
use crate::model::Scene;
use anyhow::{bail, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime};
use three_d::egui;

/// Thumbnail edge length in pixels.
pub const THUMB_PX: usize = 160;
/// Supersampling factor per axis.
const SS: usize = 2;
/// Bump when the drawing changes, so old cached images are not reused.
const RENDER_VERSION: u32 = 1;
/// Textures kept in memory (about 100 kB each).
const KEEP: usize = 500;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// Cached images not used for this long are deleted.
const KEEP_FILES: Duration = Duration::from_secs(90 * 24 * 60 * 60);

pub enum Thumb {
    Ready(egui::TextureHandle),
    Failed,
}

/// A finished thumbnail.
struct Made {
    /// The cache key it was made for.
    key: String,
    thumb: Thumb,
    /// The last frame that used it.
    used: u64,
}

struct Job {
    path: PathBuf,
    key: String,
}

#[derive(Default)]
struct State {
    queue: Vec<Job>,
    in_flight: HashSet<PathBuf>,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

pub struct Thumbnails {
    shared: Arc<Shared>,
    results: Receiver<(PathBuf, String, Result<Vec<u8>>)>,
    map: HashMap<PathBuf, Made>,
    frame: u64,
    cache_dir: Option<PathBuf>,
}

impl Thumbnails {
    pub fn new() -> Thumbnails {
        let shared = Arc::new(Shared { state: Mutex::new(State::default()), wake: Condvar::new() });
        let (tx, rx) = channel();
        let cache_dir = cache_dir();
        if let Some(dir) = &cache_dir {
            let _ = std::fs::create_dir_all(dir);
            let dir = dir.clone();
            let clean = move || remove_unused_files(&dir, SystemTime::now());
            std::thread::Builder::new().name("thumbnail-cleanup".into()).spawn(clean).expect("cannot start cleanup thread");
        }
        let workers = std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(2).clamp(1, 4);
        for i in 0..workers {
            let shared = shared.clone();
            let tx = tx.clone();
            let cache_dir = cache_dir.clone();
            std::thread::Builder::new()
                .name(format!("thumbnail-{i}"))
                .spawn(move || loop {
                    let job = {
                        let mut st = shared.state.lock().unwrap();
                        loop {
                            if !st.queue.is_empty() {
                                let job = st.queue.remove(0);
                                st.in_flight.insert(job.path.clone());
                                break job;
                            }
                            st = shared.wake.wait(st).unwrap();
                        }
                    };
                    let cache = cache_dir.as_ref().map(|d| d.join(format!("{}.png", job.key)));
                    let result = make_thumbnail(&job.path, cache.as_deref());
                    if tx.send((job.path, job.key, result)).is_err() {
                        return;
                    }
                })
                .expect("cannot start thumbnail thread");
        }
        Thumbnails { shared, results: rx, map: HashMap::new(), frame: 0, cache_dir }
    }

    pub fn get(&mut self, path: &Path) -> Option<&Thumb> {
        let made = self.map.get_mut(path)?;
        made.used = self.frame;
        Some(&made.thumb)
    }

    /// Sets the files that need thumbnails, most urgent first. Replaces the
    /// previous wish list, so rows scrolled out of view are dropped.
    pub fn want(&mut self, files: &[(PathBuf, u64, Option<SystemTime>)]) {
        let mut st = self.shared.state.lock().unwrap();
        st.queue.clear();
        for (path, size, modified) in files {
            let key = cache_key(path, *size, *modified);
            let done = self.map.get_mut(path).is_some_and(|made| {
                made.used = self.frame;
                made.key == key
            });
            if !done && !st.in_flight.contains(path) {
                st.queue.push(Job { path: path.clone(), key });
            }
        }
        if !st.queue.is_empty() {
            self.shared.wake.notify_all();
        }
    }

    /// Call once per frame before drawing: turns finished images into textures and drops those not used for longest.
    /// Returns true if any arrived.
    pub fn poll(&mut self, ctx: &egui::Context) -> bool {
        self.frame += 1;
        let mut any = false;
        while let Ok((path, key, result)) = self.results.try_recv() {
            self.shared.state.lock().unwrap().in_flight.remove(&path);
            let thumb = match result {
                Ok(rgba) => {
                    let image = egui::ColorImage::from_rgba_unmultiplied([THUMB_PX, THUMB_PX], &rgba);
                    Thumb::Ready(ctx.load_texture(
                        format!("thumb:{}", path.display()),
                        image,
                        egui::TextureOptions::LINEAR,
                    ))
                }
                Err(e) => {
                    eprintln!("thumbnail failed for {}: {e:#}", path.display());
                    Thumb::Failed
                }
            };
            self.map.insert(path, Made { key, thumb, used: self.frame });
            any = true;
        }
        forget_unused(&mut self.map, KEEP, self.frame);
        any
    }

    /// True while thumbnails are queued or being drawn.
    pub fn busy(&self) -> bool {
        let st = self.shared.state.lock().unwrap();
        !st.queue.is_empty() || !st.in_flight.is_empty()
    }

    /// Deletes every cached image and forgets the loaded ones.
    pub fn clear_cache(&mut self) -> Result<usize> {
        self.map.clear();
        let Some(dir) = &self.cache_dir else { return Ok(0) };
        let mut n = 0;
        for item in std::fs::read_dir(dir)?.flatten() {
            let p = item.path();
            if p.extension().map(|e| e == "png").unwrap_or(false) && std::fs::remove_file(&p).is_ok() {
                n += 1;
            }
        }
        Ok(n)
    }
}

/// Keeps the `keep` most recently used thumbnails, and any that the last frames used.
fn forget_unused(map: &mut HashMap<PathBuf, Made>, keep: usize, now: u64) {
    if map.len() > keep {
        let mut used: Vec<u64> = map.values().map(|m| m.used).collect();
        used.sort_unstable_by(|a, b| b.cmp(a));
        let limit = used[keep];
        map.retain(|_, m| m.used > limit || m.used + 2 >= now);
    }
}

/// How long ago the file was written or marked as used. None if that is unknown or in the future.
fn unused_for(meta: &std::fs::Metadata, now: SystemTime) -> Option<Duration> {
    now.duration_since(meta.modified().ok()?).ok()
}

/// Deletes cached images, and rests of interrupted writes, that were not used for `KEEP_FILES`.
fn remove_unused_files(dir: &Path, now: SystemTime) {
    for item in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        let ours = name.ends_with(".png") || name.ends_with(".png.tmp");
        if ours && item.metadata().is_ok_and(|m| unused_for(&m, now).is_some_and(|t| t > KEEP_FILES)) {
            let _ = std::fs::remove_file(item.path());
        }
    }
}

/// Notes that a cached image is in use, at most once a day. The modification time serves as the note, because many
/// systems do not keep access times.
fn mark_used(path: &Path, now: SystemTime) {
    if std::fs::metadata(path).is_ok_and(|m| unused_for(&m, now).is_some_and(|t| t > DAY)) {
        let _ = std::fs::File::options().write(true).open(path).and_then(|f| f.set_modified(now));
    }
}

fn cache_dir() -> Option<PathBuf> {
    cache_root().map(|d| d.join("thumbs"))
}

/// The program's folder in the user's cache folder.
pub fn cache_root() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        home?.join("Library/Caches")
    } else if cfg!(target_os = "windows") {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else {
        std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| home.map(|h| h.join(".cache")))?
    };
    Some(base.join("mesh_viewer"))
}

/// FNV-1a over name, size and modification time: stable across runs and
/// unchanged when the file is moved to another folder.
fn cache_key(path: &Path, size: u64, modified: Option<SystemTime>) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            h = (h ^ *b as u64).wrapping_mul(0x100000001b3);
        }
    };
    feed(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default().as_bytes());
    feed(&size.to_le_bytes());
    let nanos = modified
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    feed(&nanos.to_le_bytes());
    feed(&RENDER_VERSION.to_le_bytes());
    format!("{h:016x}")
}

fn make_thumbnail(path: &Path, cache: Option<&Path>) -> Result<Vec<u8>> {
    if let Some(c) = cache {
        if let Ok(rgba) = read_png(c) {
            mark_used(c, SystemTime::now());
            return Ok(rgba);
        }
    }
    let scene = load_scene(path)?;
    let rgba = render(&scene, THUMB_PX);
    if let Some(c) = cache {
        if let Err(e) = write_png(c, &rgba, THUMB_PX) {
            eprintln!("could not cache thumbnail {}: {e:#}", c.display());
        }
    }
    Ok(rgba)
}

fn read_png(path: &Path) -> Result<Vec<u8>> {
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?));
    let mut reader = decoder.read_info()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf)?;
    if info.width as usize != THUMB_PX
        || info.height as usize != THUMB_PX
        || info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
    {
        bail!("cached thumbnail has the wrong format");
    }
    buf.truncate(info.buffer_size());
    Ok(buf)
}

fn write_png(path: &Path, rgba: &[u8], size: usize) -> Result<()> {
    let tmp = path.with_extension("png.tmp");
    {
        let w = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        let mut enc = png::Encoder::new(w, size as u32, size as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header()?;
        writer.write_image_data(rgba)?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Software rasterizer
// ---------------------------------------------------------------------------

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l > 0.0 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// Calls `f(pixel index, depth)` for each pixel centre inside the triangle.
/// `v` holds screen x, y (pixels, y down) and depth (larger = nearer).
fn raster(v: [V3; 3], n: usize, mut f: impl FnMut(usize, f32)) {
    let edge = |a: V3, b: V3, px: f32, py: f32| (b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0]);
    let area = edge(v[0], v[1], v[2][0], v[2][1]);
    if area.abs() < 1e-9 {
        return;
    }
    let minx = v.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize;
    let maxx = v.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max).ceil().min(n as f32 - 1.0);
    let miny = v.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize;
    let maxy = v.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max).ceil().min(n as f32 - 1.0);
    if maxx < 0.0 || maxy < 0.0 {
        return;
    }
    let (maxx, maxy) = (maxx as usize, maxy as usize);
    let inv = 1.0 / area;
    for y in miny..=maxy {
        let py = y as f32 + 0.5;
        for x in minx..=maxx {
            let px = x as f32 + 0.5;
            let w0 = edge(v[1], v[2], px, py) * inv;
            let w1 = edge(v[2], v[0], px, py) * inv;
            let w2 = edge(v[0], v[1], px, py) * inv;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                f(y * n + x, w0 * v[0][2] + w1 * v[1][2] + w2 * v[2][2]);
            }
        }
    }
}

/// Draws the scene from the iso direction used by the viewer. Returns
/// `size`×`size` RGBA (unpremultiplied) with a transparent background.
pub fn render(scene: &Scene, size: usize) -> Vec<u8> {
    let n = size * SS;
    let mut out = vec![0u8; size * size * 4];

    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in scene.parts.iter().flat_map(|p| p.positions.iter()) {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    if min[0] > max[0] {
        return out;
    }
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5, (min[2] + max[2]) * 0.5];
    let radius = (dot(sub(max, min), sub(max, min)).sqrt() * 0.5).max(1e-6);

    // Same angles as the viewer's iso preset. Z is up.
    let (yaw, pitch) = ((-50f32).to_radians(), 28f32.to_radians());
    let eye = [pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin()];
    let up = [-pitch.sin() * yaw.cos(), -pitch.sin() * yaw.sin(), pitch.cos()];
    let right = cross(up, eye);
    let light = normalize([
        eye[0] * 0.8 + up[0] * 0.5 - right[0] * 0.3,
        eye[1] * 0.8 + up[1] * 0.5 - right[1] * 0.3,
        eye[2] * 0.8 + up[2] * 0.5 - right[2] * 0.3,
    ]);

    // Fit the projected extent, not the bounding sphere, so thumbnails fill the frame.
    let mut ext = 0.0f32;
    for p in scene.parts.iter().flat_map(|p| p.positions.iter()) {
        let d = sub(*p, center);
        ext = ext.max(dot(d, right).abs()).max(dot(d, up).abs());
    }
    let ext = if ext > 0.0 { ext } else { radius };
    let scale = n as f32 / (2.0 * ext * 1.08);
    let half = n as f32 * 0.5;
    let project = |p: V3| {
        let d = sub(p, center);
        [half + dot(d, right) * scale, half - dot(d, up) * scale, dot(d, eye)]
    };

    // Premultiplied colour and depth buffers.
    let mut color = vec![[0f32; 4]; n * n];
    let mut depth = vec![f32::NEG_INFINITY; n * n];
    let shade = |tri: &[V3], rgb: [f32; 3]| -> [f32; 3] {
        let nrm = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
        let s = 0.32 + 0.68 * dot(nrm, light).abs();
        [rgb[0] * s, rgb[1] * s, rgb[2] * s]
    };

    // Opaque parts first, with depth writes.
    for part in scene.parts.iter().filter(|p| p.color[3] == 255) {
        let rgb = [part.color[0] as f32 / 255.0, part.color[1] as f32 / 255.0, part.color[2] as f32 / 255.0];
        for tri in part.positions.chunks_exact(3) {
            let c = shade(tri, rgb);
            raster([project(tri[0]), project(tri[1]), project(tri[2])], n, |i, z| {
                if z > depth[i] {
                    depth[i] = z;
                    color[i] = [c[0], c[1], c[2], 1.0];
                }
            });
        }
    }
    // Then transparent parts, blended over, without depth writes.
    for part in scene.parts.iter().filter(|p| p.color[3] < 255) {
        let a = (part.color[3] as f32 / 255.0).max(0.12);
        let rgb = [part.color[0] as f32 / 255.0, part.color[1] as f32 / 255.0, part.color[2] as f32 / 255.0];
        for tri in part.positions.chunks_exact(3) {
            let c = shade(tri, rgb);
            raster([project(tri[0]), project(tri[1]), project(tri[2])], n, |i, z| {
                if z > depth[i] {
                    let d = &mut color[i];
                    for k in 0..3 {
                        d[k] = c[k] * a + d[k] * (1.0 - a);
                    }
                    d[3] = a + d[3] * (1.0 - a);
                }
            });
        }
    }

    // Average each SS×SS block, then un-premultiply.
    let inv = 1.0 / (SS * SS) as f32;
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0f32; 4];
            for sy in 0..SS {
                for sx in 0..SS {
                    let c = color[(y * SS + sy) * n + x * SS + sx];
                    for k in 0..4 {
                        acc[k] += c[k];
                    }
                }
            }
            let a = acc[3] * inv;
            let o = (y * size + x) * 4;
            if a > 0.0 {
                for k in 0..3 {
                    out[o + k] = ((acc[k] * inv / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
                out[o + 3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{SceneBuilder, DEFAULT_COLOR};

    #[test]
    fn draws_a_cube_centred() {
        let mut b = SceneBuilder::new();
        let v: Vec<V3> = (0..8).map(|i| [(i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32]).collect();
        for f in [[0, 1, 3], [0, 3, 2], [4, 6, 7], [4, 7, 5], [0, 4, 5], [0, 5, 1], [2, 3, 7], [2, 7, 6], [0, 2, 6], [0, 6, 4], [1, 5, 7], [1, 7, 3]] {
            b.push_triangle("cube", DEFAULT_COLOR, [v[f[0]], v[f[1]], v[f[2]]]);
        }
        let img = render(&b.finish(), 64);
        let alpha = |x: usize, y: usize| img[(y * 64 + x) * 4 + 3];
        assert_eq!(alpha(32, 32), 255, "centre is covered");
        assert_eq!(alpha(0, 0), 0, "corner is background");
        let covered = (0..64 * 64).filter(|i| img[i * 4 + 3] > 0).count();
        assert!(covered > 64 * 64 / 3, "cube fills the frame: {covered}");
    }

    #[test]
    fn forgets_the_oldest_thumbnails() {
        let made = |used| Made { key: String::new(), thumb: Thumb::Failed, used };
        let mut map: HashMap<PathBuf, Made> = (0..10).map(|i| (PathBuf::from(i.to_string()), made(i))).collect();
        forget_unused(&mut map, 10, 100);
        assert_eq!(map.len(), 10);
        forget_unused(&mut map, 4, 100);
        let mut left: Vec<u64> = map.values().map(|m| m.used).collect();
        left.sort_unstable();
        assert_eq!(left, [6, 7, 8, 9]);
        map.values_mut().for_each(|m| m.used = 99);
        forget_unused(&mut map, 1, 100);
        assert_eq!(map.len(), 4, "what is on the screen stays");
    }

    #[test]
    fn removes_unused_files() {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_thumbs_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let now = SystemTime::now();
        let write = |name: &str, age: Duration| {
            let f = std::fs::File::create(dir.join(name)).unwrap();
            f.set_modified(now - age).unwrap();
        };
        write("old.png", KEEP_FILES + DAY);
        write("old.png.tmp", KEEP_FILES + DAY);
        write("old.txt", KEEP_FILES + DAY);
        write("used.png", KEEP_FILES + DAY);
        write("recent.png", KEEP_FILES - DAY);
        mark_used(&dir.join("used.png"), now);
        remove_unused_files(&dir, now);
        let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(left, ["old.txt", "recent.png", "used.png"]);
    }

    #[test]
    fn key_ignores_folder() {
        let t = Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(5));
        assert_eq!(cache_key(Path::new("/a/x.stl"), 10, t), cache_key(Path::new("/b/c/x.stl"), 10, t));
        assert_ne!(cache_key(Path::new("/a/x.stl"), 10, t), cache_key(Path::new("/a/x.stl"), 11, t));
    }
}
