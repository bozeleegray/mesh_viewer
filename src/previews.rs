//! Preview pictures of the D&D catalog, decoded on worker threads.
//!
//! The pictures, packed into the index file, are sheets with four views (2 x 2,
//! or 4 in a row) under a title line; lists show only the three-quarter view cut
//! from them. Models written in Rust have no stored picture: `figures.rs` draws them.

use anyhow::{Context as _, Result};
use image::imageops::FilterType;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use three_d::egui;

pub const CARD_PX: u32 = 192;
const SHEET_PX: u32 = 1100;
/// Card textures kept in memory (about 150 kB each).
const KEEP_CARDS: usize = 500;

/// Print-quality pictures take seconds: one is made only for an item that stays selected this long.
const SETTLED: Duration = Duration::from_millis(800);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Card,
    Sheet,
}

/// Where a picture comes from.
#[derive(Clone, Copy)]
pub enum Picture<'a> {
    /// Path inside the index.
    Stored(&'a str),
    /// Key and color of a model written in Rust.
    Model(&'a str, [u8; 3]),
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    /// Path inside the index, or key of the model.
    name: String,
    /// Of a model; None: stored.
    color: Option<[u8; 3]>,
    kind: Kind,
    /// Drawn in print quality. Always false for a stored picture.
    fine: bool,
}

impl Key {
    fn new(p: Picture, kind: Kind) -> Key {
        let (name, color) = match p {
            Picture::Stored(path) => (path, None),
            Picture::Model(key, color) => (key, Some(color)),
        };
        Key { name: name.to_string(), color, kind, fine: false }
    }

    /// Stored pictures, drafts and print quality have threads of their own, so that slow ones hold up no others.
    fn lane(&self) -> usize {
        self.color.is_some() as usize + self.fine as usize
    }

    fn image(&self, db: &Result<rusqlite::Connection>) -> Result<egui::ColorImage> {
        if let Some(color) = self.color {
            return Ok(scaled(crate::figures::picture(&self.name, color, !self.fine)?.into(), self.kind, false));
        }
        let db = db.as_ref().map_err(|e| anyhow::anyhow!("{e:#}"))?;
        load(&crate::catalog::read_file(db, &self.name)?, self.kind)
    }
}

#[derive(Default)]
struct State {
    queue: Vec<Key>,
    in_flight: HashSet<Key>,
}

type Lane = Arc<(Mutex<State>, Condvar)>;

pub struct Previews {
    lanes: [Lane; 3],
    results: Receiver<(Key, Result<egui::ColorImage>)>,
    /// None: the picture could not be read.
    ready: HashMap<Key, (Option<egui::TextureHandle>, u64)>,
    wanted: Vec<Key>,
    frame: u64,
    /// The model whose sheet is on the screen, since when, and the last frame that asked for it.
    settled: Option<(Key, Instant, u64)>,
}

impl Previews {
    /// Stored pictures come from the index file `index`.
    pub fn new(index: &Path) -> Previews {
        let lanes: [Lane; 3] = Default::default();
        let (tx, results) = channel();
        let half = std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(2).clamp(1, 4);
        for (lane, workers) in lanes.iter().zip([half, half, 1]) {
            for _ in 0..workers {
                let (lane, tx, index) = (lane.clone(), tx.clone(), index.to_path_buf());
                let work = move || {
                    let db = crate::catalog::open_index(&index);
                    loop {
                        let key = {
                            let mut st = lane.0.lock().unwrap();
                            while st.queue.is_empty() {
                                st = lane.1.wait(st).unwrap();
                            }
                            let key = st.queue.remove(0);
                            st.in_flight.insert(key.clone());
                            key
                        };
                        let image = key.image(&db).with_context(|| key.name.clone());
                        if tx.send((key, image)).is_err() {
                            return;
                        }
                    }
                };
                std::thread::Builder::new().name("preview".into()).stack_size(crate::figures::STACK).spawn(work).expect("cannot start a preview thread");
            }
        }
        Previews { lanes, results, ready: HashMap::new(), wanted: Vec::new(), frame: 0, settled: None }
    }

    /// The picture if it is there; otherwise it is requested. The sheet of a model is a draft at first, and print
    /// quality takes its place when the item stays selected.
    pub fn get(&mut self, picture: Picture, kind: Kind) -> Option<egui::TextureHandle> {
        let key = Key::new(picture, kind);
        if let (Picture::Model(name, color), Kind::Sheet) = (picture, kind) {
            let fine = Key { fine: true, ..key.clone() };
            if let Some((Some(texture), used)) = self.ready.get_mut(&fine) {
                *used = self.frame;
                return Some(texture.clone());
            }
            let since = match &self.settled {
                Some((k, since, last)) if *k == key && last + 1 >= self.frame => *since,
                _ if crate::figures::has_fine_picture(name, color) => Instant::now().checked_sub(SETTLED).unwrap_or_else(Instant::now),
                _ => Instant::now(),
            };
            self.settled = Some((key.clone(), since, self.frame));
            let draft = self.look_up(key);
            if since.elapsed() >= SETTLED && !self.ready.contains_key(&fine) {
                self.wanted.push(fine);
            }
            return draft;
        }
        self.look_up(key)
    }

    fn look_up(&mut self, key: Key) -> Option<egui::TextureHandle> {
        if let Some((texture, used)) = self.ready.get_mut(&key) {
            *used = self.frame;
            return texture.clone();
        }
        self.wanted.push(key);
        None
    }

    /// Whether the card's picture could not be made.
    pub fn failed(&self, picture: Picture) -> bool {
        matches!(self.ready.get(&Key::new(picture, Kind::Card)), Some((None, _)))
    }

    /// Call once per frame after drawing: hands over what was asked for this
    /// frame (dropping older wishes) and takes in finished pictures.
    pub fn end_frame(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        while let Ok((key, image)) = self.results.try_recv() {
            self.lanes[key.lane()].0.lock().unwrap().in_flight.remove(&key);
            let texture = match image {
                Ok(image) => Some(ctx.load_texture(key.name.clone(), image, egui::TextureOptions::LINEAR)),
                Err(e) => {
                    eprintln!("preview failed: {e:#}");
                    None
                }
            };
            self.ready.insert(key, (texture, self.frame));
        }
        for (kind, keep) in [(Kind::Card, KEEP_CARDS), (Kind::Sheet, 6)] {
            let mut used: Vec<u64> = self.ready.iter().filter(|(k, _)| k.kind == kind).map(|(_, v)| v.1).collect();
            if used.len() > keep {
                used.sort_unstable_by(|a, b| b.cmp(a));
                let (limit, now) = (used[keep], self.frame);
                self.ready.retain(|k, v| k.kind != kind || v.1 > limit || v.1 + 2 >= now);
            }
        }
        let wanted = std::mem::take(&mut self.wanted);
        for (i, lane) in self.lanes.iter().enumerate() {
            let mut st = lane.0.lock().unwrap();
            let queue = wanted.iter().filter(|k| k.lane() == i && !st.in_flight.contains(k) && !self.ready.contains_key(k));
            st.queue = queue.cloned().collect();
            if !st.queue.is_empty() {
                lane.1.notify_all();
            }
        }
    }

    /// True while pictures are being made, or one is about to be.
    pub fn busy(&self) -> bool {
        let waiting = self.settled.as_ref().is_some_and(|(k, _, last)| {
            last + 1 >= self.frame && !self.ready.contains_key(&Key { fine: true, ..k.clone() })
        });
        waiting || self.lanes.iter().any(|lane| {
            let st = lane.0.lock().unwrap();
            !st.queue.is_empty() || !st.in_flight.is_empty()
        })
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
    Ok(scaled(image::load_from_memory(bytes)?, kind, true))
}

/// The sheet, or the card cut from it. `labeled`: the views have their names drawn in.
fn scaled(mut img: image::DynamicImage, kind: Kind, labeled: bool) -> egui::ColorImage {
    let px = match kind {
        Kind::Card => {
            if let Some((x, y, s)) = three_quarter(img.width(), img.height()) {
                let mut cell = img.crop_imm(x, y, s, s).to_rgb8();
                if labeled {
                    // Paint over the "3/4" label with the background next to it.
                    let paper = *cell.get_pixel(s / 5, s / 100);
                    for (px, py) in (0..s / 14).flat_map(|py| (0..s / 8).map(move |px| (px, py))) {
                        cell.put_pixel(px, py, paper);
                    }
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
    egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw())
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
