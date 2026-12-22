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

pub fn load_scene(path: &Path) -> Result<Scene> {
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
