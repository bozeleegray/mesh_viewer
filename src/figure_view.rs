//! A catalog item in the 3D view: builds a draft of it once and keeps the files in the
//! cache folder, so the next look is immediate. A model written in Rust is built by this
//! program itself, without Python: the draft is shown at once, print quality takes its place.

use crate::catalog::{Catalog, Item};
use crate::engine::{self, Event, Job, Outcome, Running, Task};
use crate::loader::stl_files;
use crate::{figures, theme};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Instant, UNIX_EPOCH};
use three_d::egui;
use three_d::egui::RichText;

pub struct FigureView {
    /// Index of the item in the catalog.
    pub item: usize,
    pub name: String,
    /// None after it ended without a model.
    running: Option<Running>,
    /// The draft, then the print version, of a model in Rust.
    models: Option<Receiver<Result<PathBuf, String>>>,
    /// The draft on the screen, which the print version replaces.
    draft: Option<PathBuf>,
    /// The files move from `part` to `dir` once they are complete.
    part: PathBuf,
    dir: PathBuf,
    begun: Instant,
    /// The build itself began, so Python was found.
    started: bool,
    line: String,
    error: Option<String>,
}

/// A model that is ready for the 3D view.
pub struct Ready {
    pub path: PathBuf,
    pub draft: bool,
    /// Only take the place of this draft, if it is still shown.
    pub replaces: Option<PathBuf>,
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

/// Folder for the models made from this index file by this program; a rebuilt index or another program gets another one.
fn index_dir(index: &Path) -> PathBuf {
    let (size, time) = std::fs::metadata(index).map_or((0, 0), |m| {
        let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
        (m.len(), t.map_or(0, |d| d.as_nanos()))
    });
    root().join(format!("{size:x}-{time:x}-{}", figures::program_stamp()))
}

pub fn item_dir(index: &Path, id: &str) -> PathBuf {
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

/// The model of an item, if it was built before: print quality in Rust, else a draft.
pub fn cached(index: &Path, item: &Item) -> Option<Ready> {
    let path = model_in(&item_dir(index, &item.id))?;
    Some(Ready { path, draft: item.model.is_none(), replaces: None })
}

/// Builds a Rust model into `dir`, by way of `part`; `key` names the file.
fn build_model(model: &str, key: &str, draft: bool, part: &Path, dir: &Path) -> Result<PathBuf, String> {
    let pieces = figures::mesh(model, draft).map_err(|e| format!("{e:#}"))?;
    let write = || {
        figures::write_stl(&pieces, key, part)?;
        let _ = std::fs::remove_dir_all(dir);
        std::fs::rename(part, dir)
    };
    write().map_err(|e| format!("could not write to {}: {e}", dir.display()))?;
    model_in(dir).ok_or_else(|| "no 3D file was written".into())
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
        let mut view = FigureView {
            item,
            name: it.name.clone(),
            running: None,
            models: None,
            draft: None,
            part,
            dir,
            begun: Instant::now(),
            started: false,
            line: String::new(),
            error: None,
        };
        if let Some((model, _)) = &it.model {
            view.started = true; // needs no Python
            let (tx, rx) = channel();
            let (model, key, part, dir) = (model.clone(), it.key.clone(), view.part.clone(), view.dir.clone());
            // Not stopped when the view is closed: the print version then waits in the cache folder.
            let run = move || {
                for (draft, dir) in [(true, dir.with_extension("draft")), (false, dir)] {
                    let result = build_model(&model, &key, draft, &part, &dir);
                    if result.is_err() {
                        let _ = std::fs::remove_dir_all(&part);
                    }
                    let failed = result.is_err();
                    if tx.send(result).is_err() || failed {
                        return;
                    }
                }
            };
            match std::thread::Builder::new().name("model-builder".into()).stack_size(figures::STACK).spawn(run) {
                Ok(_) => view.models = Some(rx),
                Err(e) => view.error = Some(e.to_string()),
            }
            return view;
        }
        let task = Task { item_id: it.id.clone(), script: it.script.clone(), key: it.key.clone(), name: it.name.clone(), model: None, stats: Vec::new() };
        let job = Job {
            index: catalog.index.clone(),
            out: view.part.clone(),
            print_quality: false,
            fdm: false,
            hit_points: true,
            workers: 1,
            tasks: vec![task],
        };
        view.running = Some(engine::start_export(job));
        view
    }

    pub fn busy(&self) -> bool {
        self.running.is_some() || self.models.is_some()
    }

    /// The draft is on the screen, and its print version is being built.
    pub fn refining(&self) -> bool {
        self.draft.is_some() && self.models.is_some()
    }

    pub fn shown_draft(&self) -> Option<PathBuf> {
        self.draft.clone().filter(|_| self.refining())
    }

    /// Nothing more will come.
    pub fn finished(&self) -> bool {
        !self.busy() && self.error.is_none()
    }

    /// Takes in what the thread of a Rust model has ready.
    fn poll_model(&mut self) -> Option<Ready> {
        match self.models.as_ref()?.try_recv().ok()? {
            Ok(path) if self.draft.is_none() => {
                self.draft = Some(path.clone());
                Some(Ready { path, draft: true, replaces: None })
            }
            Ok(path) => {
                self.models = None;
                Some(Ready { path, draft: false, replaces: self.draft.take() })
            }
            Err(e) => {
                self.models = None;
                self.error = Some(e);
                None
            }
        }
    }

    pub fn needs_python(&self) -> bool {
        self.error.is_some() && !self.started
    }

    /// Takes in progress reports. Returns the model once it is there.
    pub fn poll(&mut self) -> Option<Ready> {
        if self.models.is_some() {
            return self.poll_model();
        }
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
        model.map(|path| Ready { path, draft: true, replaces: None })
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
                        ui.add(egui::Image::new((t.id(), egui::vec2(96.0, 96.0))).tint(theme::look().page));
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
        if self.models.is_some() {
            return;
        }
        let _ = std::fs::remove_dir_all(&self.part);
        if let Some(running) = self.running.take() {
            running.cancel.store(true, Ordering::Relaxed);
            // The build may still be writing: delete again what it made until it stopped.
            let part = self.part.clone();
            std::thread::spawn(move || {
                running.events.iter().for_each(drop); // ends when the build's threads have
                let _ = std::fs::remove_dir_all(part);
            });
        }
    }
}
