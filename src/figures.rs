//! Pictures and meshes of the figures and buildings modeled in Rust (`dnd-models/`), made by this program itself:
//! no Python, and no picture stored in the catalog.
//!
//! A picture is a sheet of four views (2 x 2: front, three-quarter, side, back), drawn like the stored ones, which come
//! from `dnd-minis/src/detailkit/render4.py`. It is kept in the cache folder until the program changes.

use anyhow::{anyhow, Context as _, Result};
use image::{Rgb, RgbImage};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::UNIX_EPOCH;

/// Edge of one view in pixels; a sheet is two views wide and high.
const VIEW_PX: usize = 550;
/// Supersampling factor per axis.
const SS: usize = 2;
/// (label, turn in degrees), in the order of the sheet.
pub const VIEWS: [(&str, f32); 4] = [("front", 0.0), ("3/4", -40.0), ("side", -90.0), ("back", 180.0)];
const ELEVATION: f32 = 18.0;
const PAPER: [u8; 3] = [246, 244, 240];
/// Baseline figures neither (`render.py`).
const BASELINE: [u8; 3] = [178, 170, 160];
/// Buildings have no color of their own (`build_village.py`).
const BUILDING: [u8; 3] = [184, 172, 152];
/// Stack of a thread that builds models; the main thread of the command line has 8 MB.
pub const STACK: usize = 16 << 20;
/// Print-quality meshes kept in memory, for the picture and the 3D view of one item.
const KEEP: usize = 3;

type V3 = [f32; 3];

pub struct Piece {
    pub name: &'static str,
    pub verts: Vec<V3>,
    pub tris: Vec<[u32; 3]>,
}

type Pieces = Arc<Vec<Piece>>;

/// The key of the Rust model of an item: a hero or a baseline figure can have the key of another figure ("human_fighter").
pub fn model_key(script: &str, key: &str) -> String {
    let prefix = match script {
        "heroes" => dnd_models::heroes::PREFIX,
        "catalog" => dnd_models::roster::PREFIX,
        _ => "",
    };
    format!("{prefix}{key}")
}

/// The color in which this program draws an item, or None if it cannot build it. The models in this program decide, so a
/// catalog file made before a figure was ported needs no Python for it. Only where the user `imported` the source (the
/// item's Python file; of a hero, the files of its race and its class) must that hand over to the Rust model.
pub fn color(script: &str, key: &str, source: &str, imported: bool) -> Option<[u8; 3]> {
    if !dnd_models::has(&model_key(script, key)) {
        return None;
    }
    let rust = |handed_over: bool| handed_over || !imported;
    match script {
        "heroes" => rust(source.matches("\n    RUST = True").count() == 2).then(|| tuple_after(source, "\n    COLOR =").unwrap_or([150, 140, 128])),
        "detail" => rust(source.contains(&format!("rustmodel.build(\"{key}\""))).then(|| tuple_after(source, "\"color\":").unwrap_or([176, 168, 156])),
        "village" => rust(source.contains(&format!("rustmodel.pieces(\"{key}\""))).then_some(BUILDING),
        // `C.dire_wolf` is the wolf, enlarged
        "catalog" => rust(source.contains(&format!("C.figure(\"{key}\")")) || source.contains(&format!("C.{key})"))).then_some(BASELINE),
        _ => None,
    }
}

/// The numbers after `name`, as in `"color": (92, 134, 138)` of a figure's META.
fn tuple_after(source: &str, name: &str) -> Option<[u8; 3]> {
    let rest = source.split_once(name)?.1.trim_start().strip_prefix('(')?;
    let mut n = rest.split_once(')')?.0.split(',').map(|x| x.trim().parse().ok());
    Some([n.next()??, n.next()??, n.next()??])
}

/// The model's pieces. Print quality takes seconds: the last few are kept, and who asks for one that is being built waits
/// for it.
pub fn mesh(key: &str, draft: bool) -> Result<Pieces> {
    type Slot = Arc<OnceLock<Result<Pieces, String>>>;
    static KEPT: Mutex<Vec<(String, Slot)>> = Mutex::new(Vec::new());
    if draft {
        return build(key, true).map_err(|e| anyhow!(e));
    }
    let slot = {
        let mut kept = KEPT.lock().unwrap();
        let slot = match kept.iter().position(|(k, _)| k == key) {
            Some(i) => kept.remove(i).1,
            None => Slot::default(),
        };
        kept.insert(0, (key.to_string(), slot.clone()));
        kept.truncate(KEEP);
        slot
    };
    slot.get_or_init(|| build(key, false)).clone().map_err(|e| anyhow!(e))
}

fn build(key: &str, draft: bool) -> Result<Pieces, String> {
    let cfg = dnd_models::Cfg { draft, ..Default::default() };
    let built = catch_unwind(AssertUnwindSafe(|| dnd_models::build(key, &cfg)))
        .map_err(|_| format!("{key}: the model stopped unexpectedly"))?
        .map_err(|e| e.to_string())?;
    let pieces = built.pieces.iter().map(|(name, m)| {
        let (props, n, tris) = m.to_mesh_f32();
        Piece {
            name,
            verts: props.chunks_exact(n).map(|v| [v[0], v[1], v[2]]).collect(),
            tris: tris.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
        }
    });
    Ok(Arc::new(pieces.collect()))
}

/// Writes one STL file per piece into `dir`, each standing on z = 0 like the files of an export.
pub fn write_stl(pieces: &[Piece], key: &str, dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for p in pieces {
        let floor = p.verts.iter().map(|v| v[2]).fold(f32::INFINITY, f32::min);
        let mut out = vec![0u8; 80];
        out.extend((p.tris.len() as u32).to_le_bytes());
        for t in &p.tris {
            let [a, b, c] = t.map(|i| p.verts[i as usize]);
            let normal = unit(cross(sub(b, a), sub(c, a)));
            out.extend(normal.iter().flat_map(|x| x.to_le_bytes()));
            for [x, y, z] in [a, b, c] {
                out.extend([x, y, z - floor].iter().flat_map(|x| x.to_le_bytes()));
            }
            out.extend([0, 0]);
        }
        let name = if p.name.is_empty() { format!("{key}.stl") } else { format!("{key}_{}.stl", p.name) };
        std::fs::write(dir.join(name), out)?;
    }
    Ok(())
}

/// Tells one build of this program from another: the models are part of it.
pub fn program_stamp() -> &'static str {
    static STAMP: OnceLock<String> = OnceLock::new();
    STAMP.get_or_init(|| {
        let meta = std::env::current_exe().and_then(std::fs::metadata);
        let (size, time) = meta.map_or((0, 0), |m| {
            (m.len(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos()))
        });
        format!("{size:x}-{time:x}")
    })
}

fn pictures_root() -> Option<PathBuf> {
    crate::thumbs::cache_root().map(|d| d.join("pictures"))
}

/// Folder of the kept pictures. Those of another version of the program are deleted.
fn pictures_dir() -> Option<&'static Path> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = pictures_root()?;
        let dir = root.join(program_stamp());
        for old in std::fs::read_dir(&root).into_iter().flatten().flatten().filter(|d| d.path() != dir) {
            let _ = std::fs::remove_dir_all(old.path());
        }
        Some(dir)
    })
    .as_deref()
}

fn picture_file(dir: &Path, key: &str, [r, g, b]: [u8; 3], draft: bool) -> PathBuf {
    dir.join(format!("{key}-{r:02x}{g:02x}{b:02x}{}.jpg", if draft { "-draft" } else { "" }))
}

/// Whether the print-quality picture was made before.
pub fn has_fine_picture(key: &str, color: [u8; 3]) -> bool {
    pictures_dir().is_some_and(|d| picture_file(d, key, color, false).is_file())
}

/// Deletes the kept pictures. Returns how many there were.
pub fn clear_cache() -> std::io::Result<usize> {
    let Some(root) = pictures_root().filter(|r| r.is_dir()) else { return Ok(0) };
    let n = std::fs::read_dir(&root)?.flatten().filter_map(|d| std::fs::read_dir(d.path()).ok()).map(|d| d.count()).sum();
    std::fs::remove_dir_all(&root)?;
    Ok(n)
}

/// The sheet of four views, from the cache folder or drawn now.
pub fn picture(key: &str, color: [u8; 3], draft: bool) -> Result<RgbImage> {
    picture_in(pictures_dir(), key, color, draft)
}

fn picture_in(dir: Option<&Path>, key: &str, color: [u8; 3], draft: bool) -> Result<RgbImage> {
    let file = dir.map(|d| picture_file(d, key, color, draft));
    if let Some(img) = file.as_ref().and_then(|f| image::open(f).ok()) {
        return Ok(img.into_rgb8());
    }
    let sheet = draw(&mesh(key, draft)?, color, VIEW_PX);
    if let Some(Err(e)) = file.map(|f| save(&sheet, &f)) {
        eprintln!("could not keep the picture of {key}: {e:#}");
    }
    Ok(sheet)
}

/// Under another name first, so that a reader never sees half a file.
fn save(sheet: &RgbImage, file: &Path) -> Result<()> {
    std::fs::create_dir_all(file.parent().context("no folder")?)?;
    let part = file.with_extension(format!("{}.part", std::process::id()));
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(sheet)?;
    std::fs::write(&part, out)?;
    std::fs::rename(&part, file)?;
    Ok(())
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    a.map(|x| x / l)
}

/// Corners of every triangle: (position, normal). Smooth, but flat across creases of more than 35 degrees.
fn corners(pieces: &[Piece]) -> Vec<[(V3, V3); 3]> {
    let crease = 35f32.to_radians().cos();
    let mut out = Vec::new();
    for p in pieces {
        let face: Vec<V3> = p
            .tris
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| p.verts[i as usize]);
                cross(sub(b, a), sub(c, a)) // as long as twice the area: large triangles count more
            })
            .collect();
        let mut smooth = vec![[0f32; 3]; p.verts.len()];
        for (t, n) in p.tris.iter().zip(&face) {
            for &i in t {
                (0..3).for_each(|k| smooth[i as usize][k] += n[k]);
            }
        }
        smooth.iter_mut().for_each(|n| *n = unit(*n));
        out.extend(p.tris.iter().zip(&face).map(|(t, n)| {
            let n = unit(*n);
            t.map(|i| {
                let s = smooth[i as usize];
                (p.verts[i as usize], if dot(s, n) < crease { n } else { s })
            })
        }));
    }
    out
}

/// Axes of a view: right, up, towards the camera. The camera of the front view is on the -Y side.
fn camera(turn: f32) -> [V3; 3] {
    let ((sa, ca), (se, ce)) = (turn.to_radians().sin_cos(), ELEVATION.to_radians().sin_cos());
    [[ca, -sa, 0.0], [se * sa, se * ca, ce], [-ce * sa, -ce * ca, se]]
}

fn draw(pieces: &[Piece], color: [u8; 3], size: usize) -> RgbImage {
    let mut tris = corners(pieces);
    let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for (p, _) in tris.iter().flatten() {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let mid: V3 = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.0);
    tris.iter_mut().flatten().for_each(|(p, _)| *p = sub(*p, mid));
    let cams = VIEWS.map(|(_, turn)| camera(turn));
    let reach = tris.iter().flatten().flat_map(|(p, _)| cams.iter().map(|c| dot(*p, c[0]).abs().max(dot(*p, c[1]).abs())));
    let scale = (size * SS) as f32 * 0.46 / reach.fold(1e-6, f32::max); // the same in all four
    let mut sheet = RgbImage::from_pixel(2 * size as u32, 2 * size as u32, Rgb(PAPER));
    std::thread::scope(|s| {
        let tris = &tris;
        let views = cams.map(|cam| s.spawn(move || draw_view(tris, &cam, scale, color, size)));
        for (i, view) in views.into_iter().enumerate() {
            let view = view.join().expect("drawing a view");
            let (x0, y0) = (i % 2 * size, i / 2 * size);
            for (j, px) in view.into_iter().enumerate() {
                sheet.put_pixel((x0 + j % size) as u32, (y0 + j / size) as u32, Rgb(px));
            }
        }
    });
    sheet
}

fn draw_view(tris: &[[(V3, V3); 3]], cam: &[V3; 3], scale: f32, color: [u8; 3], size: usize) -> Vec<[u8; 3]> {
    let n = size * SS;
    let half = n as f32 / 2.0;
    let turn = |p: V3| cam.map(|axis| dot(p, axis));
    let mut depth = vec![f32::NEG_INFINITY; n * n];
    let mut normal = vec![[0f32; 3]; n * n];
    for t in tris {
        let [a, b, c] = t.map(|(p, _)| {
            let p = turn(p);
            [half + p[0] * scale, half - p[1] * scale, p[2]]
        });
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area > -1e-9 {
            continue; // seen from behind (y points down)
        }
        let ns = t.map(|(_, n)| turn(n));
        let range = |i: usize| {
            let (lo, hi) = (a[i].min(b[i]).min(c[i]), a[i].max(b[i]).max(c[i]));
            (lo - 0.5).ceil().max(0.0) as usize..((hi - 0.5).floor() + 1.0).clamp(0.0, n as f32) as usize
        };
        for y in range(1) {
            for x in range(0) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / area;
                let w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                let (z, i) = (w0 * a[2] + w1 * b[2] + w2 * c[2], y * n + x);
                if z > depth[i] {
                    depth[i] = z;
                    normal[i] = std::array::from_fn(|k| w0 * ns[0][k] + w1 * ns[1][k] + w2 * ns[2][k]);
                }
            }
        }
    }
    // Key light from the upper left, a weak one from the right, light from the sky, a small highlight.
    let (key, fill) = (unit([-0.45, 0.55, 0.70]), unit([0.6, 0.2, 0.35]));
    let shine = unit([key[0], key[1], key[2] + 1.0]);
    let shade = |i: usize| -> [f32; 3] {
        if depth[i] == f32::NEG_INFINITY {
            return PAPER.map(f32::from);
        }
        let n = unit(normal[i]);
        let light = 0.16 + 0.14 * (0.5 + 0.5 * n[1]) + 0.62 * dot(n, key).max(0.0) + 0.16 * dot(n, fill).max(0.0);
        let spot = 0.18 * dot(n, shine).max(0.0).powi(40);
        color.map(|c| (f32::from(c) * light + 255.0 * spot).min(255.0))
    };
    (0..size * size)
        .map(|j| {
            let (x, y) = (j % size * SS, j / size * SS);
            let mut sum = [0f32; 3];
            for i in (0..SS * SS).map(|k| (y + k / SS) * n + x + k % SS) {
                shade(i).iter().zip(&mut sum).for_each(|(c, s)| *s += c);
            }
            sum.map(|s| (s / (SS * SS) as f32).round() as u8)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_imported_items_handed_to_rust_are_drawn() {
        let color = |script: &str, key: &str, source: &str| super::color(script, key, source, true);
        let source = "META = {\"name\": \"Kuo-toa\", \"color\": (92, 134, 138)}\ndef build():\n    return rustmodel.build(\"kuo_toa\")\n";
        assert_eq!(color("detail", "kuo_toa", source), Some([92, 134, 138]));
        assert_eq!(color("detail", "giant_wasp", source), None);
        assert_eq!(color("catalog", "kuo_toa", source), None);
        let roster = "    \"lamplighter\": (\"npcs\", \"Lamplighter\", \"M\", C.figure(\"lamplighter\")),\n    \"killer_whale\": (\"monsters\", \"Killer Whale\", \"L\", C.figure(\"killer_whale\")),\n";
        assert_eq!(color("catalog", "lamplighter", roster), Some(BASELINE));
        assert_eq!(color("catalog", "killer_whale", roster), Some(BASELINE));
        assert_eq!(color("catalog", "zombie", roster), None);
        assert_eq!(color("village", "eth_beacon", "    return rustmodel.pieces(\"eth_beacon\")\n"), Some(BUILDING));
        let race = "class Elf(RaceKit):\n    RUST = True  # elf.rs\n    COLOR = (140, 138, 128)\n";
        let class = "class Wizard(ClassKit):\n    RUST = True\n";
        assert_eq!(color("heroes", "elf_wizard", &[race, class].concat()), Some([140, 138, 128]));
        assert_eq!(color("heroes", "elf_wizard", race), None, "a class of its own in Python");
        assert_eq!(color("heroes", "nobody_wizard", &[race, class].concat()), None, "a race that is not in Rust");
        assert_eq!(color("detail", "newt", "rustmodel.build(\"newt\")"), None, "a model this version does not have");
    }

    #[test]
    fn the_models_of_this_program_decide_for_a_catalog_file() {
        let color = |script: &str, key: &str, source: &str| super::color(script, key, source, false);
        assert_eq!(color("detail", "kuo_toa", "META = {\"color\": (92, 134, 138)}\ndef build():\n    return body()\n"), Some([92, 134, 138]));
        assert_eq!(color("village", "eth_beacon", ""), Some(BUILDING));
        assert_eq!(color("heroes", "elf_wizard", "class Elf(RaceKit):\n    COLOR = (140, 138, 128)\n"), Some([140, 138, 128]));
        assert_eq!(color("detail", "newt", ""), None, "a model this version does not have");
    }

    #[test]
    fn draws_and_keeps_a_figure() {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_pictures_{}", std::process::id()));
        let sheet = picture_in(Some(&dir), "kuo_toa", [92, 134, 138], true).unwrap();
        let px = VIEW_PX as u32;
        assert_eq!(sheet.dimensions(), (2 * px, 2 * px));
        for (x, y) in [(0, 0), (px, 0), (0, px), (px, px)] {
            assert_eq!(sheet.get_pixel(x + 2, y + 2).0, PAPER);
            let drawn = (0..px * px).filter(|i| sheet.get_pixel(x + i % px, y + i / px).0 != PAPER).count();
            assert!((0.1..0.8).contains(&(drawn as f64 / f64::from(px * px))), "view at {x}, {y}: {drawn} pixels");
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        assert_eq!(picture_in(Some(&dir), "kuo_toa", [92, 134, 138], true).unwrap().dimensions(), sheet.dimensions());
        assert!(picture_in(Some(&dir), "no_such_model", [0; 3], true).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stl_files_stand_on_the_plate() {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_model_stl_{}", std::process::id()));
        let tri = |name, z| Piece { name, verts: vec![[0.0, 0.0, z], [1.0, 0.0, z], [0.0, 1.0, z + 2.0]], tris: vec![[0, 1, 2]] };
        write_stl(&[tri("roof", 7.0), tri("walls", 0.0)], "hut", &dir).unwrap();
        let scene = crate::loader::load_scene(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(scene.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["hut_roof", "hut_walls"]);
        assert!(scene.parts.iter().all(|p| p.positions[0][2] == 0.0 && p.positions[2][2] == 2.0));
    }
}
