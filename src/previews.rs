//! Preview pictures of the D&D catalog, decoded on worker threads.
//!
//! The pictures, packed into the index file, are sheets with four views (2 x 2,
//! or 4 in a row) under a title line; lists show only the three-quarter view cut
//! from them.

use anyhow::{Context as _, Result};
use image::imageops::FilterType;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use three_d::egui;

pub const CARD_PX: u32 = 192;
const SHEET_PX: u32 = 1100;
/// Card textures kept in memory (about 150 kB each).
const KEEP_CARDS: usize = 500;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Card,
    Sheet,
}

/// (path of the picture inside the index, kind)
type Key = (String, Kind);

#[derive(Default)]
struct State {
    queue: Vec<Key>,
    in_flight: HashSet<Key>,
}

pub struct Previews {
    shared: Arc<(Mutex<State>, Condvar)>,
    results: Receiver<(Key, Result<egui::ColorImage>)>,
    /// None: the picture could not be read.
    ready: HashMap<Key, (Option<egui::TextureHandle>, u64)>,
    wanted: Vec<Key>,
    frame: u64,
}

impl Previews {
    /// Pictures from the index file `index`.
    pub fn new(index: &Path) -> Previews {
        let shared: Arc<(Mutex<State>, Condvar)> = Arc::default();
        let (tx, results) = channel();
        let workers = std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(2).clamp(1, 4);
        for _ in 0..workers {
            let (shared, tx, index) = (shared.clone(), tx.clone(), index.to_path_buf());
            std::thread::spawn(move || {
                let db = crate::catalog::open_index(&index);
                loop {
                let key = {
                    let mut st = shared.0.lock().unwrap();
                    while st.queue.is_empty() {
                        st = shared.1.wait(st).unwrap();
                    }
                    let key = st.queue.remove(0);
                    st.in_flight.insert(key.clone());
                    key
                };
                let image = match &db {
                    Ok(db) => crate::catalog::read_file(db, &key.0).and_then(|bytes| load(&bytes, key.1)),
                    Err(e) => Err(anyhow::anyhow!("{e:#}")),
                };
                let image = image.with_context(|| key.0.clone());
                if tx.send((key, image)).is_err() {
                    return;
                }
                }
            });
        }
        Previews { shared, results, ready: HashMap::new(), wanted: Vec::new(), frame: 0 }
    }

    /// The picture if it is there; otherwise it is requested.
    pub fn get(&mut self, path: &str, kind: Kind) -> Option<egui::TextureHandle> {
        let key = (path.to_string(), kind);
        if let Some((texture, used)) = self.ready.get_mut(&key) {
            *used = self.frame;
            return texture.clone();
        }
        self.wanted.push(key);
        None
    }

    /// Call once per frame after drawing: hands over what was asked for this
    /// frame (dropping older wishes) and takes in finished pictures.
    pub fn end_frame(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        while let Ok((key, image)) = self.results.try_recv() {
            self.shared.0.lock().unwrap().in_flight.remove(&key);
            let texture = match image {
                Ok(image) => Some(ctx.load_texture(key.0.clone(), image, egui::TextureOptions::LINEAR)),
                Err(e) => {
                    eprintln!("preview failed: {e:#}");
                    None
                }
            };
            self.ready.insert(key, (texture, self.frame));
        }
        for (kind, keep) in [(Kind::Card, KEEP_CARDS), (Kind::Sheet, 6)] {
            let mut used: Vec<u64> = self.ready.iter().filter(|(k, _)| k.1 == kind).map(|(_, v)| v.1).collect();
            if used.len() > keep {
                used.sort_unstable_by(|a, b| b.cmp(a));
                let (limit, now) = (used[keep], self.frame);
                self.ready.retain(|k, v| k.1 != kind || v.1 > limit || v.1 + 2 >= now);
            }
        }
        let mut st = self.shared.0.lock().unwrap();
        st.queue = std::mem::take(&mut self.wanted);
        let in_flight = std::mem::take(&mut st.in_flight);
        st.queue.retain(|k| !in_flight.contains(k) && !self.ready.contains_key(k));
        st.in_flight = in_flight;
        if !st.queue.is_empty() {
            self.shared.1.notify_all();
        }
    }

    pub fn busy(&self) -> bool {
        let st = self.shared.0.lock().unwrap();
        !st.queue.is_empty() || !st.in_flight.is_empty()
    }
}

/// (x, y, size) of the three-quarter view in a sheet; None for a plain picture.
fn three_quarter(w: u32, h: u32) -> Option<(u32, u32, u32)> {
    if w > 3 * h {
        let cell = w / 4;
        (cell <= h).then(|| (cell, h - cell, cell))
    } else if h >= w && h - w < w / 8 {
        Some((w / 2, h - w, w / 2))
    } else {
        None
    }
}

fn load(bytes: &[u8], kind: Kind) -> Result<egui::ColorImage> {
    let mut img = image::load_from_memory(bytes)?;
    let px = match kind {
        Kind::Card => {
            if let Some((x, y, s)) = three_quarter(img.width(), img.height()) {
                let mut cell = img.crop_imm(x, y, s, s).to_rgb8();
                // Paint over the "3/4" label with the background next to it.
                let paper = *cell.get_pixel(s / 5, s / 100);
                for (px, py) in (0..s / 14).flat_map(|py| (0..s / 8).map(move |px| (px, py))) {
                    cell.put_pixel(px, py, paper);
                }
                img = cell.into();
            }
            CARD_PX
        }
        Kind::Sheet => SHEET_PX,
    };
    if img.width().max(img.height()) > px {
        // Quick box reduction first: a good filter on the full sheet is slow.
        img = img.thumbnail(px * 2, px * 2).resize(px, px, FilterType::Triangle);
    }
    let rgba = img.to_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_three_quarter_view() {
        assert_eq!(three_quarter(2048, 2118), Some((1024, 70, 1024)));
        assert_eq!(three_quarter(1280, 1350), Some((640, 70, 640)));
        assert_eq!(three_quarter(4000, 1092), Some((1000, 92, 1000)));
        assert_eq!(three_quarter(960, 720), None);
        let index = Path::new(env!("CARGO_MANIFEST_DIR")).join("dnd").join(crate::catalog::INDEX_FILE);
        let db = crate::catalog::open_index(&index).unwrap();
        let wolf = crate::catalog::read_file(&db, "dnd-minis/previews/detail/wolf.jpg").unwrap();
        assert_eq!(load(&wolf, Kind::Card).unwrap().size, [CARD_PX as usize; 2]);
    }
}
