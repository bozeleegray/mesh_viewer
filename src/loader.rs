//! Loads models on a worker thread, so the window stays responsive while a
//! large file is parsed. Only the most recent request matters: when the user
//! steps quickly through a list, requests that were overtaken are skipped.

use crate::model::Scene;
use crate::{stl, threemf};
use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// One part, ready for upload: non-indexed triangles with flat normals.
pub struct LoadedPart {
    pub name: String,
    pub color: [u8; 4],
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl LoadedPart {
    pub fn triangle_count(&self) -> usize {
        self.positions.len() / 3
    }
}

pub struct LoadedModel {
    pub path: PathBuf,
    pub parts: Vec<LoadedPart>,
    pub elapsed: Duration,
}

/// Every STL file below `dir`, in name order.
pub fn stl_files(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            v.extend(stl_files(&p));
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("stl")) {
            v.push(p);
        }
    }
    v.sort();
    v
}

/// The pieces in a folder as one scene. Each file has its own origin, so they are put side by side.
fn load_pieces(dir: &Path) -> Result<Scene> {
    const GAP: f32 = 6.0;
    let mut scene = Scene::default();
    let mut x = 0.0;
    for file in stl_files(dir) {
        let mut parts = stl::load(&file)?.parts;
        let xs = || parts.iter().flat_map(|p| &p.positions).map(|v| v[0]);
        let (lo, hi) = (xs().fold(f32::INFINITY, f32::min), xs().fold(f32::NEG_INFINITY, f32::max));
        if lo > hi {
            continue; // no triangles
        }
        let name = file.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        for p in &mut parts {
            p.name = name.clone();
            p.positions.iter_mut().for_each(|v| v[0] += x - lo);
        }
        x += hi - lo + GAP;
        scene.parts.append(&mut parts);
    }
    if scene.parts.is_empty() {
        bail!("no STL file with triangles in {}", dir.display());
    }
    Ok(scene)
}

pub fn load_scene(path: &Path) -> Result<Scene> {
    if path.is_dir() {
        return load_pieces(path);
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "stl" => stl::load(path),
        "3mf" => threemf::load(path),
        other => bail!("unsupported file extension '.{other}' (expected .stl or .3mf)"),
    }
}

fn prepare(path: &Path) -> Result<LoadedModel> {
    let start = Instant::now();
    let scene = load_scene(path)?;
    let parts = scene
        .parts
        .into_iter()
        .filter(|p| !p.positions.is_empty())
        .map(|p| {
            let mut normals = Vec::with_capacity(p.positions.len());
            let mut min = [f32::INFINITY; 3];
            let mut max = [f32::NEG_INFINITY; 3];
            for tri in p.positions.chunks_exact(3) {
                let a = tri[0];
                let u = [tri[1][0] - a[0], tri[1][1] - a[1], tri[1][2] - a[2]];
                let v = [tri[2][0] - a[0], tri[2][1] - a[1], tri[2][2] - a[2]];
                let n = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                let n = if len > 0.0 {
                    [n[0] / len, n[1] / len, n[2] / len]
                } else {
                    [0.0, 0.0, 1.0]
                };
                normals.extend_from_slice(&[n, n, n]);
                for vtx in tri {
                    for i in 0..3 {
                        min[i] = min[i].min(vtx[i]);
                        max[i] = max[i].max(vtx[i]);
                    }
                }
            }
            LoadedPart {
                name: p.name,
                color: p.color,
                positions: p.positions,
                normals,
                min,
                max,
            }
        })
        .collect();
    Ok(LoadedModel {
        path: path.to_path_buf(),
        parts,
        elapsed: start.elapsed(),
    })
}

struct Shared {
    request: Mutex<Option<(u64, PathBuf)>>,
    wake: Condvar,
}

pub struct Loader {
    shared: Arc<Shared>,
    results: Receiver<(u64, PathBuf, Result<LoadedModel>)>,
    latest: u64,
    /// The file being loaded right now, if any.
    pub pending: Option<PathBuf>,
}

impl Loader {
    pub fn new() -> Loader {
        let shared = Arc::new(Shared {
            request: Mutex::new(None),
            wake: Condvar::new(),
        });
        let (tx, rx) = channel();
        let worker = shared.clone();
        std::thread::Builder::new()
            .name("model-loader".into())
            .spawn(move || loop {
                let (id, path) = {
                    let mut slot = worker.request.lock().unwrap();
                    loop {
                        if let Some(req) = slot.take() {
                            break req;
                        }
                        slot = worker.wake.wait(slot).unwrap();
                    }
                };
                let result = prepare(&path);
                if tx.send((id, path, result)).is_err() {
                    return;
                }
            })
            .expect("cannot start loader thread");
        Loader {
            shared,
            results: rx,
            latest: 0,
            pending: None,
        }
    }

    /// Asks for `path` to be loaded, replacing any request not yet started.
    pub fn request(&mut self, path: &Path) {
        self.latest += 1;
        *self.shared.request.lock().unwrap() = Some((self.latest, path.to_path_buf()));
        self.shared.wake.notify_one();
        self.pending = Some(path.to_path_buf());
    }

    /// Makes `path` the model on the screen, where `shown` is now: loads it unless it is shown or on its way, and
    /// drops a pending request for another model. Returns true if a request was dropped without a new one.
    pub fn show(&mut self, path: &Path, shown: Option<&Path>) -> bool {
        if self.pending.as_deref().or(shown) == Some(path) {
            return false;
        }
        if shown != Some(path) {
            self.request(path);
            return false;
        }
        self.latest += 1; // `poll` ignores the result if the load has already started
        *self.shared.request.lock().unwrap() = None;
        self.pending = None;
        true
    }

    /// Returns the result of the newest request once it is ready.
    pub fn poll(&mut self) -> Option<(PathBuf, Result<LoadedModel>)> {
        let mut out = None;
        while let Ok((id, path, result)) = self.results.try_recv() {
            if id == self.latest {
                self.pending = None;
                out = Some((path, result));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn going_back_drops_the_pending_model() {
        let missing = |name: &str| std::env::temp_dir().join(format!("mesh_viewer_missing_{}_{name}.stl", std::process::id()));
        let (a, b, c) = (missing("a"), missing("b"), missing("c"));
        let mut loader = Loader::new();
        assert!(!loader.show(&b, Some(&a)));
        assert_eq!(loader.pending.as_ref(), Some(&b));
        let id = loader.latest;
        assert!(!loader.show(&b, Some(&a)));
        assert_eq!(loader.latest, id, "a model on its way is not requested again");
        assert!(loader.show(&a, Some(&a)), "back to the model on the screen");
        assert_eq!(loader.pending, None);
        assert!(!loader.show(&a, Some(&a)));

        // The worker answers in order, so the result for b, if there is one, comes before that for c.
        assert!(!loader.show(&c, Some(&a)));
        let start = Instant::now();
        let (path, result) = loop {
            if let Some(r) = loader.poll() {
                break r;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "no answer");
            std::thread::sleep(Duration::from_millis(2));
        };
        assert_eq!(path, c);
        assert!(result.is_err());
        assert!(loader.poll().is_none());
    }

    #[test]
    fn pieces_stand_side_by_side() {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_pieces_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        assert!(load_scene(&dir).is_err(), "an empty folder is no model");
        let stl = |x: f32| format!("solid a\nfacet normal 0 0 1\nouter loop\nvertex {x} 0 0\nvertex {} 0 0\nvertex {x} 1 0\nendloop\nendfacet\nendsolid a\n", x + 10.0);
        std::fs::write(dir.join("roof.stl"), stl(-5.0)).unwrap();
        std::fs::write(dir.join("sub/walls.STL"), stl(-5.0)).unwrap();
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        let scene = load_scene(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let spans: Vec<(String, f32, f32)> = scene
            .parts
            .iter()
            .map(|p| {
                let xs = p.positions.iter().map(|v| v[0]);
                (p.name.clone(), xs.clone().fold(f32::INFINITY, f32::min), xs.fold(f32::NEG_INFINITY, f32::max))
            })
            .collect();
        assert_eq!(spans, [("roof".into(), 0.0, 10.0), ("walls".into(), 16.0, 26.0)]);
    }
}
