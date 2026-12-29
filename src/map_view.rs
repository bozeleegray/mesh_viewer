//! A battle map in its own window, to zoom into and move about. The small picture of the catalog is there at once.
//! The first time, the map's PDFs are built and drawn as large pictures, which take its place; they are kept in the
//! cache folder. The window also shows the reference sheets that belong to the map.

use crate::catalog::Catalog;
use crate::engine::{self, Event, Job, Outcome, Running, Task};
use crate::figure_view::{item_dir, Answer};
use crate::theme;
use anyhow::{Context as _, Result};
use image::imageops::FilterType;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Instant, UNIX_EPOCH};
use three_d::egui;
use three_d::egui::{pos2, vec2, Rect, RichText, Vec2};

/// Largest side of a texture: every graphics card takes it.
const TILE: u32 = 2048;
/// A copy of half the size is made until a picture is this small, so that the whole map looks smooth as well.
const SMALLEST: u32 = 1500;
const MAX_ZOOM: f32 = 24.0;
/// Of the buttons and the + and - keys.
const STEP: f32 = 1.25;

/// The part of a picture on the screen: independent of the picture's resolution and of the size of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Zoom {
    /// 1: the whole picture fits.
    factor: f32,
    /// Point of the picture in the middle of the window, 0..1 both ways.
    center: Vec2,
}

impl Default for Zoom {
    fn default() -> Self {
        Zoom { factor: 1.0, center: vec2(0.5, 0.5) }
    }
}

impl Zoom {
    /// Size of the whole picture on the screen; `aspect`: its width by its height.
    fn size(&self, canvas: Vec2, aspect: f32) -> Vec2 {
        let width = canvas.x.min(canvas.y * aspect).max(1.0);
        vec2(width, width / aspect) * self.factor
    }

    /// Where the whole picture lies on the screen.
    fn rect(&self, canvas: Rect, aspect: f32) -> Rect {
        let size = self.size(canvas.size(), aspect);
        Rect::from_min_size(canvas.center() - self.center * size, size)
    }

    /// No empty border where the picture could fill the window; a side that fits is centered.
    fn clamp(&mut self, canvas: Vec2, aspect: f32) {
        self.factor = self.factor.clamp(1.0, MAX_ZOOM);
        let half = canvas / self.size(canvas, aspect) / 2.0;
        let side = |c: f32, half: f32| if half >= 0.5 { 0.5 } else { c.clamp(half, 1.0 - half) };
        self.center = vec2(side(self.center.x, half.x), side(self.center.y, half.y));
    }

    /// Zooms and keeps the point of the picture under `at` (from the middle of the window) where it is.
    fn by(&mut self, by: f32, at: Vec2, canvas: Vec2, aspect: f32) {
        let point = self.center + at / self.size(canvas, aspect);
        self.factor = (self.factor * by).clamp(1.0, MAX_ZOOM);
        self.center = point - at / self.size(canvas, aspect);
        self.clamp(canvas, aspect);
    }

    fn pan(&mut self, by: Vec2, canvas: Vec2, aspect: f32) {
        self.center -= by / self.size(canvas, aspect);
        self.clamp(canvas, aspect);
    }
}

/// Part of a picture, sent to the graphics card when it is first seen.
struct Tile {
    /// In the picture, 0..1 both ways.
    at: Rect,
    image: Option<egui::ColorImage>,
    texture: Option<egui::TextureHandle>,
}

struct Level {
    width: u32,
    tiles: Vec<Tile>,
}

struct Picture {
    aspect: f32,
    /// The full size first, then halves of it.
    levels: Vec<Level>,
}

impl Picture {
    fn read(path: &Path) -> Result<Picture> {
        let mut img = image::open(path).with_context(|| path.display().to_string())?.into_rgb8();
        let aspect = img.width() as f32 / img.height() as f32;
        let mut levels = Vec::new();
        loop {
            levels.push(Level { width: img.width(), tiles: tiles(&img) });
            if img.width().max(img.height()) / 2 < SMALLEST {
                return Ok(Picture { aspect, levels });
            }
            img = image::imageops::resize(&img, img.width() / 2, img.height() / 2, FilterType::Triangle);
        }
    }

    fn paint(&mut self, painter: &egui::Painter, rect: Rect, name: &str) {
        let needed = rect.width() * painter.ctx().pixels_per_point();
        let n = level_for(self.levels.iter().map(|l| l.width), needed);
        for (i, tile) in self.levels[n].tiles.iter_mut().enumerate() {
            let at = Rect::from_min_max(rect.lerp_inside(tile.at.min.to_vec2()), rect.lerp_inside(tile.at.max.to_vec2()));
            if !at.intersects(painter.clip_rect()) {
                continue;
            }
            if let Some(image) = tile.image.take() {
                tile.texture = Some(painter.ctx().load_texture(format!("{name} {n}.{i}"), image, egui::TextureOptions::LINEAR));
            }
            if let Some(t) = &tile.texture {
                painter.image(t.id(), at, WHOLE, egui::Color32::WHITE);
            }
        }
    }
}

const WHOLE: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

/// The smallest level that is sharp at `needed` pixels, else the largest. Widths fall.
fn level_for(widths: impl Iterator<Item = u32>, needed: f32) -> usize {
    widths.take_while(|w| *w as f32 >= needed * 0.95).count().saturating_sub(1)
}

fn tiles(img: &image::RgbImage) -> Vec<Tile> {
    let (w, h) = img.dimensions();
    let mut v = Vec::new();
    for y in (0..h).step_by(TILE as usize) {
        for x in (0..w).step_by(TILE as usize) {
            let (tw, th) = (TILE.min(w - x), TILE.min(h - y));
            let part = image::imageops::crop_imm(img, x, y, tw, th).to_image();
            let share = |x: u32, y: u32| pos2(x as f32 / w as f32, y as f32 / h as f32);
            v.push(Tile {
                at: Rect::from_min_max(share(x, y), share(x + tw, y + th)),
                image: Some(egui::ColorImage::from_rgb([tw as usize, th as usize], part.as_raw())),
                texture: None,
            });
        }
    }
    v
}

/// A page of the map's PDFs.
struct Page {
    title: String,
    path: PathBuf,
    picture: Option<Picture>,
    zoom: Zoom,
}

pub struct MapView {
    /// Index of the item in the catalog.
    pub item: usize,
    name: String,
    /// Empty until the PDFs are drawn: the window then shows the picture of the catalog.
    pages: Vec<Page>,
    page: usize,
    reading: Option<Receiver<(usize, Result<Picture>)>>,
    running: Option<Running>,
    /// The files move from `part` to `dir` once they are complete.
    part: PathBuf,
    dir: PathBuf,
    begun: Instant,
    /// The build itself began, so Python was found.
    started: bool,
    error: Option<String>,
}

/// The pages kept in `dir`, in order: "00-Map.jpg", "01-Player sheet.jpg", ...
fn pages_in(dir: &Path) -> Vec<Page> {
    let files = std::fs::read_dir(dir.join("maps")).into_iter().flatten().flatten().map(|e| e.path());
    let mut files: Vec<PathBuf> = files.filter(|p| p.extension().is_some_and(|e| e == "jpg")).collect();
    files.sort();
    let title = |p: &Path| p.file_stem()?.to_str()?.split_once('-').map(|(_, t)| t.to_string());
    files.into_iter().filter_map(|path| Some(Page { title: title(&path)?, path, picture: None, zoom: Zoom::default() })).collect()
}

impl MapView {
    pub fn start(catalog: &Catalog, item: usize) -> MapView {
        let it = &catalog.items[item];
        let dir = item_dir(&catalog.index, &it.id);
        let stamp = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let mut view = MapView {
            item,
            name: it.name.clone(),
            pages: pages_in(&dir),
            page: 0,
            reading: None,
            running: None,
            part: dir.with_extension(format!("{stamp:x}.part")),
            dir,
            begun: Instant::now(),
            started: false,
            error: None,
        };
        if view.pages.is_empty() {
            view.pages.push(Page { title: "Map".into(), path: PathBuf::new(), picture: None, zoom: Zoom::default() });
            let task = Task { item_id: it.id.clone(), script: it.script.clone(), key: it.key.clone(), name: it.name.clone(), model: None, stats: Vec::new() };
            view.running = Some(engine::start_map_pages(Job {
                index: catalog.index.clone(),
                out: view.part.clone(),
                print_quality: true,
                fdm: false,
                hit_points: false,
                workers: 1,
                tasks: vec![task],
            }));
        } else {
            view.read_page();
        }
        view
    }

    pub fn busy(&self) -> bool {
        self.running.is_some() || self.reading.is_some()
    }

    pub fn needs_python(&self) -> bool {
        self.error.as_ref().is_some_and(|e| !self.started || e.contains("pypdfium2"))
    }

    /// Reads the picture of the current page on a thread of its own, unless it is there or another one is being read.
    fn read_page(&mut self) {
        let (n, page) = (self.page, &self.pages[self.page]);
        if self.reading.is_some() || page.picture.is_some() || page.path.as_os_str().is_empty() || self.error.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let path = page.path.clone();
        std::thread::spawn(move || tx.send((n, Picture::read(&path))));
        self.reading = Some(rx);
    }

    /// Takes in progress reports. Call every frame.
    pub fn poll(&mut self) {
        if let Some((n, result)) = self.reading.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.reading = None;
            match result {
                Ok(p) => self.pages[n].picture = Some(p),
                Err(e) => self.error = Some(format!("{e:#}")),
            }
        }
        let mut end = None;
        for ev in self.running.iter().flat_map(|r| r.events.try_iter()) {
            match ev {
                Event::Started(_) => self.started = true,
                Event::Done(_, Outcome::Failed(why), _) => self.error = Some(why),
                Event::Finished(r) => end = Some(r),
                Event::Log(_) | Event::Done(..) => {}
            }
        }
        if let Some(result) = end {
            self.running = None;
            if let Err(e) = result.and_then(|_| self.take_pages()) {
                self.error.get_or_insert(e);
            }
        }
        self.read_page();
    }

    fn take_pages(&mut self) -> Result<(), String> {
        if self.error.is_some() {
            return Ok(());
        }
        let _ = std::fs::remove_dir_all(&self.dir);
        std::fs::rename(&self.part, &self.dir).map_err(|e| format!("could not write to {}: {e}", self.dir.display()))?;
        let mut pages = pages_in(&self.dir);
        pages.first_mut().ok_or("no picture was made")?.zoom = self.pages[0].zoom; // stay where the user looks
        self.pages = pages;
        Ok(())
    }

    /// `preview`: the picture of the catalog.
    pub fn window(&mut self, ctx: &egui::Context, preview: Option<egui::TextureHandle>) -> Answer {
        let mut answer = Answer::Nothing;
        let mut open = true;
        let screen = ctx.screen_rect().size();
        egui::Window::new(&self.name)
            .id(egui::Id::new("map_view"))
            .open(&mut open)
            .collapsible(false)
            .constrain_to(ctx.screen_rect())
            .default_size(screen * 0.85)
            .default_pos((screen * 0.06).to_pos2())
            .show(ctx, |ui| {
                let mut by = 1.0;
                let mut fit = false;
                ui.horizontal(|ui| {
                    let titles: Vec<&String> = self.pages.iter().map(|p| &p.title).collect();
                    if titles.len() > 1 {
                        for (i, title) in titles.into_iter().enumerate() {
                            ui.selectable_value(&mut self.page, i, title);
                        }
                        ui.separator();
                    }
                    if ui.button("−").on_hover_text("Zoom out (- or the mouse wheel)").clicked() {
                        by /= STEP;
                    }
                    let factor = &mut self.pages[self.page].zoom.factor;
                    let mut wanted = *factor;
                    ui.add(egui::Slider::new(&mut wanted, 1.0..=MAX_ZOOM).logarithmic(true).show_value(false));
                    if wanted != *factor {
                        by *= wanted / *factor;
                    }
                    if ui.button("+").on_hover_text("Zoom in (+ or the mouse wheel)").clicked() {
                        by *= STEP;
                    }
                    ui.label(format!("{:.0} %", *factor * 100.0));
                    fit = ui.button("Fit").on_hover_text("Show the whole page (0)").clicked();
                    ui.separator();
                    self.status(ui, &mut answer);
                });
                self.canvas(ui, preview, by, fit);
            });
        self.read_page();
        if !open {
            answer = Answer::Close;
        }
        answer
    }

    fn status(&self, ui: &mut egui::Ui, answer: &mut Answer) {
        if let Some(e) = &self.error {
            if self.needs_python() && ui.button("Set up Python").on_hover_text("Needed to draw the map in full detail").clicked() {
                *answer = Answer::SetUpPython;
            }
            let text = RichText::new(format!("Only the small picture: {e}")).color(theme::BAD);
            ui.add(egui::Label::new(text).truncate(true)).on_hover_text(e);
        } else if self.running.is_some() {
            ui.spinner();
            let text = format!("Drawing the map in full detail… {} s (the first time only)", self.begun.elapsed().as_secs());
            ui.add(egui::Label::new(RichText::new(text).weak()).truncate(true));
        } else if self.reading.is_some() {
            ui.spinner();
        } else {
            ui.add(egui::Label::new(RichText::new("Wheel: zoom. Drag: move. Double-click: closer.").weak()).truncate(true));
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui, preview: Option<egui::TextureHandle>, mut by: f32, mut fit: bool) {
        let (canvas, resp) = ui.allocate_exact_size(ui.available_size().max(vec2(320.0, 200.0)), egui::Sense::click_and_drag());
        let painter = ui.painter().with_clip_rect(canvas.intersect(ui.clip_rect()));
        painter.rect_filled(canvas, 0.0, theme::look().page_edge);
        let preview = preview.filter(|_| self.page == 0);
        let page = &mut self.pages[self.page];
        let aspect = match (&page.picture, &preview) {
            (Some(p), _) => p.aspect,
            (None, Some(t)) => t.size_vec2().x / t.size_vec2().y,
            (None, None) => return,
        };
        let mut at = Vec2::ZERO; // the buttons and keys zoom about the middle
        let mut pan = resp.drag_delta();
        if !ui.ctx().wants_keyboard_input() {
            ui.input(|i| {
                for e in &i.events {
                    match e {
                        egui::Event::Text(t) if t == "+" || t == "=" => by *= STEP,
                        egui::Event::Text(t) if t == "-" => by /= STEP,
                        egui::Event::Text(t) if t == "0" => fit = true,
                        _ => {}
                    }
                }
                let key = |k| i.key_pressed(k) as i32 as f32;
                pan += vec2(key(egui::Key::ArrowLeft) - key(egui::Key::ArrowRight), key(egui::Key::ArrowUp) - key(egui::Key::ArrowDown)) * 80.0;
            });
        }
        if let Some(pos) = resp.hover_pos() {
            let wheel = ui.input(|i| (i.raw_scroll_delta.y / 300.0).exp() * i.zoom_delta());
            let closer = if resp.double_clicked() { 2.0 } else { 1.0 };
            if wheel * closer != 1.0 {
                by *= wheel * closer;
                at = pos - canvas.center();
            }
        }
        if fit {
            page.zoom = Zoom::default();
        }
        page.zoom.pan(pan, canvas.size(), aspect);
        page.zoom.by(by, at, canvas.size(), aspect);
        let rect = page.zoom.rect(canvas, aspect);
        match (&mut page.picture, preview) {
            (Some(p), _) => p.paint(&painter, rect, &page.title),
            (None, Some(t)) => {
                painter.image(t.id(), rect, WHOLE, egui::Color32::WHITE);
            }
            (None, None) => {}
        }
        if resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if resp.hovered() && page.zoom.factor > 1.0 {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
}

impl Drop for MapView {
    fn drop(&mut self) {
        let part = self.part.clone();
        match self.running.take() {
            Some(running) => {
                running.cancel.store(true, Ordering::Relaxed);
                // The build may still be writing: delete what it made once its threads have ended.
                std::thread::spawn(move || {
                    running.events.iter().for_each(drop);
                    let _ = std::fs::remove_dir_all(part);
                });
            }
            None => {
                let _ = std::fs::remove_dir_all(part);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANVAS: Rect = Rect { min: pos2(100.0, 50.0), max: pos2(1100.0, 650.0) };
    const ASPECT: f32 = 4.0 / 3.0;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 0.01
    }

    #[test]
    fn the_whole_page_fits_at_first() {
        let r = Zoom::default().rect(CANVAS, ASPECT);
        assert!(close(r.size(), vec2(800.0, 600.0)));
        assert!(close(r.center().to_vec2(), CANVAS.center().to_vec2()));
    }

    #[test]
    fn zoom_keeps_the_point_under_the_pointer() {
        let mut z = Zoom::default();
        z.by(4.0, Vec2::ZERO, CANVAS.size(), ASPECT);
        let at = vec2(-210.0, 130.0);
        let under = |z: &Zoom| (CANVAS.center() + at - z.rect(CANVAS, ASPECT).min) / z.size(CANVAS.size(), ASPECT);
        let before = under(&z);
        for by in [1.7, 0.8, 2.0] {
            z.by(by, at, CANVAS.size(), ASPECT);
            assert!((under(&z) - before).length() < 1e-4, "{by}");
        }
    }

    #[test]
    fn zoom_out_ends_at_the_whole_page() {
        let mut z = Zoom::default();
        z.by(6.0, vec2(300.0, -200.0), CANVAS.size(), ASPECT);
        z.by(0.001, vec2(-50.0, 90.0), CANVAS.size(), ASPECT);
        assert_eq!(z, Zoom::default());
        z.by(1e6, Vec2::ZERO, CANVAS.size(), ASPECT);
        assert_eq!(z.factor, MAX_ZOOM);
    }

    #[test]
    fn the_page_cannot_be_dragged_out_of_the_window() {
        let mut z = Zoom::default();
        z.pan(vec2(500.0, 500.0), CANVAS.size(), ASPECT);
        assert_eq!(z, Zoom::default());
        z.by(3.0, Vec2::ZERO, CANVAS.size(), ASPECT);
        z.pan(vec2(1e5, -1e5), CANVAS.size(), ASPECT);
        let r = z.rect(CANVAS, ASPECT);
        assert!((r.left() - CANVAS.left()).abs() < 0.01 && (r.bottom() - CANVAS.bottom()).abs() < 0.01, "{r:?}");
    }

    #[test]
    fn tiles_cover_the_picture_once() {
        let img = image::RgbImage::from_fn(5000, 2100, |x, y| image::Rgb([(x / 20) as u8, (y / 10) as u8, 7]));
        let t = tiles(&img);
        assert_eq!(t.len(), 6);
        assert!((t.iter().map(|t| t.at.area()).sum::<f32>() - 1.0).abs() < 1e-4);
        let last = t[5].image.as_ref().unwrap();
        assert_eq!(last.size, [5000 - 4096, 2100 - 2048]);
        assert_eq!(last.pixels[0], egui::Color32::from_rgb((4096 / 20) as u8, (2048 / 10) as u8, 7));
    }

    #[test]
    fn takes_the_smallest_sharp_level() {
        let widths = [5760, 2880, 1440];
        let level = |needed| level_for(widths.into_iter(), needed);
        assert_eq!([level(900.0), level(1440.0), level(2000.0), level(2900.0), level(20000.0)], [2, 2, 1, 1, 0]);
    }

    #[test]
    fn pages_keep_their_order_and_titles() {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_map_pages_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("maps")).unwrap();
        for f in ["02-DM sheet.jpg", "00-Map.jpg", "river_ford.pdf", "01-Player sheet.jpg"] {
            std::fs::write(dir.join("maps").join(f), b"").unwrap();
        }
        let titles: Vec<String> = pages_in(&dir).into_iter().map(|p| p.title).collect();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(titles, ["Map", "Player sheet", "DM sheet"]);
    }
}
