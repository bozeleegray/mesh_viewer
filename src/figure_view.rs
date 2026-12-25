//! A catalog item in the 3D view: builds a draft of it once and keeps the files in the
//! cache folder, so the next look is immediate.

use crate::catalog::{Catalog, Item};
use crate::engine::{self, Event, Job, Outcome, Running, Task};
use crate::loader::stl_files;
use crate::theme;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};
use three_d::egui;
use three_d::egui::RichText;

pub struct FigureView {
    /// Index of the item in the catalog.
    pub item: usize,
    pub name: String,
    /// None after it ended without a model.
    running: Option<Running>,
    /// The files move from `part` to `dir` once they are complete.
    part: PathBuf,
    dir: PathBuf,
    begun: Instant,
    /// The build itself began, so Python was found.
    started: bool,
    line: String,
    error: Option<String>,
}

/// What the window's buttons ask for.
#[derive(PartialEq)]
pub enum Answer {
    Nothing,
    Close,
    SetUpPython,
}

fn root() -> PathBuf {
    crate::thumbs::cache_root().unwrap_or_else(|| std::env::temp_dir().join("mesh_viewer")).join("figures")
}

/// Folder for the drafts made from this index file; a rebuilt index gets another one.
fn index_dir(index: &Path) -> PathBuf {
    let (size, time) = std::fs::metadata(index).map_or((0, 0), |m| {
        let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
        (m.len(), t.map_or(0, |d| d.as_nanos()))
    });
    root().join(format!("{size:x}-{time:x}"))
}

fn item_dir(index: &Path, id: &str) -> PathBuf {
    let name: String = id.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    index_dir(index).join(name)
}

/// What to open: the only file, or the folder when the item comes in several pieces.
fn model_in(dir: &Path) -> Option<PathBuf> {
    let files = stl_files(dir);
    match files.len() {
        0 => None,
        1 => files.into_iter().next(),
        _ => Some(dir.to_path_buf()),
    }
}

/// The draft of an item, if it was built before.
pub fn cached(index: &Path, item: &Item) -> Option<PathBuf> {
    model_in(&item_dir(index, &item.id))
}

/// Deletes every kept draft. Returns how many items there were.
pub fn clear_cache() -> std::io::Result<usize> {
    let root = root();
    if !root.is_dir() {
        return Ok(0);
    }
    let n = std::fs::read_dir(&root)?.flatten().filter_map(|d| std::fs::read_dir(d.path()).ok()).map(|d| d.count()).sum();
    std::fs::remove_dir_all(&root)?;
    Ok(n)
}

impl FigureView {
    pub fn start(catalog: &Catalog, item: usize) -> FigureView {
        let it = &catalog.items[item];
        let dir = item_dir(&catalog.index, &it.id);
        // Drafts of an older index are of no use any more.
        let keep = index_dir(&catalog.index);
        for old in std::fs::read_dir(root()).into_iter().flatten().flatten().filter(|d| d.path() != keep) {
            let _ = std::fs::remove_dir_all(old.path());
        }
        let stamp = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let part = dir.with_extension(format!("{stamp:x}.part"));
        let task = Task { item_id: it.id.clone(), script: it.script.clone(), key: it.key.clone(), name: it.name.clone(), stats: Vec::new() };
        let job = Job {
            index: catalog.index.clone(),
            out: part.clone(),
            print_quality: false,
            fdm: false,
            hit_points: true,
            workers: 1,
            tasks: vec![task],
        };
        FigureView {
            item,
            name: it.name.clone(),
            running: Some(engine::start_export(job)),
            part,
            dir,
            begun: Instant::now(),
            started: false,
            line: String::new(),
            error: None,
        }
    }

    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    pub fn needs_python(&self) -> bool {
        self.error.is_some() && !self.started
    }

    /// Takes in progress reports. Returns the model once it is there.
    pub fn poll(&mut self) -> Option<PathBuf> {
        let mut end = None;
        for ev in self.running.iter().flat_map(|r| r.events.try_iter()) {
            match ev {
                Event::Log(l) if !l.trim().is_empty() => self.line = l,
                Event::Log(_) => {}
                Event::Started(_) => self.started = true,
                Event::Done(_, Outcome::Failed(why), _) => self.error = Some(why),
                Event::Done(..) => {}
                Event::Finished(r) => end = Some(r),
            }
        }
        let result = end?;
        self.running = None;
        if let Err(e) = result {
            self.error = Some(e);
        }
        if self.error.is_some() {
            return None;
        }
        let _ = std::fs::remove_dir_all(&self.dir);
        if let Err(e) = std::fs::rename(&self.part, &self.dir) {
            self.error = Some(format!("could not write to {}: {e}", self.dir.display()));
            return None;
        }
        let model = model_in(&self.dir);
        if model.is_none() {
            self.error = Some("no 3D file was written".into());
        }
        model
    }

    pub fn window(&self, ctx: &egui::Context, picture: Option<egui::TextureHandle>) -> Answer {
        let mut answer = Answer::Nothing;
        egui::Window::new(&self.name)
            .id(egui::Id::new("figure_view"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.horizontal(|ui| {
                    if let Some(t) = &picture {
                        ui.add(egui::Image::new((t.id(), egui::vec2(96.0, 96.0))).tint(theme::PARCHMENT));
                    }
                    ui.vertical(|ui| {
                        if let Some(e) = &self.error {
                            ui.label(RichText::new(format!("This model could not be built: {e}")).color(theme::BAD));
                        } else {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(format!("Building a draft… {} s", self.begun.elapsed().as_secs()));
                            });
                            ui.label(RichText::new("Needed the first time only. It opens here when it is ready.").weak().small());
                            ui.add(egui::Label::new(RichText::new(&self.line).weak().small()).truncate(true));
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if self.needs_python()
                        && ui.add(theme::primary("Set up Python")).on_hover_text("Downloads the 3D packages into their own folder (a few minutes, once).").clicked()
                    {
                        answer = Answer::SetUpPython;
                    }
                    if ui.button(if self.error.is_some() { "Close" } else { "Cancel" }).clicked() {
                        answer = Answer::Close;
                    }
                });
            });
        answer
    }
}

impl Drop for FigureView {
    fn drop(&mut self) {
        self.running = None; // stops the build
        let _ = std::fs::remove_dir_all(&self.part);
    }
}
