//! Application state and the actions the UI and keyboard trigger.

use crate::anim::Splash;
use crate::catalog::{self, Catalog};
use crate::catalog_ui::{CatalogUi, Request};
use crate::{figure_view, figures};
use crate::import;
use crate::library::{reveal_in_file_manager, Filter, Library};
use crate::loader::{LoadedModel, Loader};
use crate::thumbs::Thumbnails;
use crate::view::{DARK_BACKGROUND, ModelView, OrbitCamera, Overlays, ViewPreset, ViewSettings};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use three_d::*;

const MAX_RECENT: usize = 8;

/// Settings kept between runs, in ~/.mesh_viewer.json.
#[derive(Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub recent_libraries: Vec<PathBuf>,
    #[serde(default)]
    pub hide_thumbnails: bool,
    #[serde(default)]
    pub no_animations: bool,
    /// `theme::Look::key`; empty: the default.
    #[serde(default)]
    pub theme: String,
    /// The D&D catalog file (`catalog.sqlite`, or older: its folder), once it was chosen by hand.
    #[serde(default, alias = "dnd_root")]
    pub dnd_index: Option<PathBuf>,
}

impl Config {
    fn path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
        Some(PathBuf::from(home).join(".mesh_viewer.json"))
    }

    pub fn load() -> Config {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let (Some(p), Ok(text)) = (Self::path(), serde_json::to_string_pretty(self)) {
            let _ = std::fs::write(p, text);
        }
    }

    fn remember_library(&mut self, path: &Path) {
        self.recent_libraries.retain(|p| p != path);
        self.recent_libraries.insert(0, path.to_path_buf());
        self.recent_libraries.truncate(MAX_RECENT);
        self.save();
    }
}

pub enum Action {
    OpenFolderDialog,
    OpenFileDialog,
    OpenLibrary(PathBuf),
    Refresh,
    Load(PathBuf),
    Navigate(i32),
    Fit,
    Preset(ViewPreset),
    AddTag(Vec<PathBuf>, String),
    RemoveTag(Vec<PathBuf>, String),
    RenameTag(String, String),
    DeleteTag(String),
    MoveTo(Vec<PathBuf>, PathBuf),
    MoveToChosen(Vec<PathBuf>),
    CreateFolderAndMove(Vec<PathBuf>, String),
    Rename(PathBuf, String),
    Reveal(PathBuf),
    CopyText(String),
    /// Thumbnails and the drafts of catalog items.
    ClearCache,
    OpenCatalog,
    /// Choose another catalog file and open it.
    ChooseCatalog,
    /// Choose D&D source files, or a folder of them, and add them to the catalog.
    ImportFiles,
    ImportFolder,
}

pub struct Status {
    pub text: String,
    pub error: bool,
    at: Instant,
}

pub struct MoveDialog {
    pub paths: Vec<PathBuf>,
    pub filter: String,
    pub new_folder: String,
}

impl MoveDialog {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        MoveDialog { paths, filter: String::new(), new_folder: String::new() }
    }
}

pub struct RenameDialog {
    pub path: PathBuf,
    pub name: String,
    pub focused: bool,
}

impl RenameDialog {
    pub fn new(path: &Path) -> Self {
        RenameDialog {
            path: path.to_path_buf(),
            name: path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            focused: false,
        }
    }
}

pub struct TagRenameDialog {
    pub old: String,
    pub new: String,
}

pub struct App {
    pub context: Context,
    pub config: Config,

    pub library: Option<Library>,
    pub filter: Filter,
    /// Indices into `library.entries` that pass `filter`, in display order.
    pub filtered: Vec<usize>,
    filtered_key: Option<(u64, Filter)>,
    pub selection: BTreeSet<PathBuf>,
    /// Last clicked / navigated row: start of shift-click ranges and of ↑/↓.
    pub cursor: Option<PathBuf>,
    pub scroll_to_cursor: bool,
    /// (scroll offset, visible height) of the file list, from the last frame.
    pub list_scroll: (f32, f32),
    pub focus_filter: bool,
    pub tag_input: String,

    pub loader: Loader,
    pub thumbs: Thumbnails,
    pub model: Option<ModelView>,
    pub load_error: Option<String>,
    pub overlays: Option<Overlays>,
    pub overlays_dirty: bool,
    pub transforms_dirty: bool,
    overlays_dark: bool,

    pub settings: ViewSettings,
    pub orbit: OrbitCamera,
    pub camera: Camera,
    /// Physical-pixel area of the window used by the 3D view (bottom-left origin).
    pub viewport3d: Viewport,
    pub dpr: f32,
    pub window_h: u32,
    drag: Option<MouseButton>,
    drag_pans: bool,

    /// Loaded when it is first opened.
    pub catalog: Option<CatalogUi>,
    pub show_catalog: bool,
    /// Runs while D&D source files are imported.
    pub importing: Option<std::sync::mpsc::Receiver<import::Event>>,
    /// Path and name of the catalog item opened last: its file name says little.
    pub figure: Option<(PathBuf, String, bool)>,
    /// The next model takes the place of its draft: the camera stays.
    keep_camera: bool,
    pub splash: Splash,

    pub show_library: bool,
    pub show_view_panel: bool,
    pub show_help: bool,
    pub move_dialog: Option<MoveDialog>,
    pub rename_dialog: Option<RenameDialog>,
    pub tag_rename_dialog: Option<TagRenameDialog>,
    pub status: Option<Status>,
    pub actions: Vec<Action>,
}

impl App {
    pub fn new(context: Context, viewport: Viewport) -> App {
        let config = Config::load();
        App {
            context,
            catalog: None,
            show_catalog: false,
            importing: None,
            figure: None,
            keep_camera: false,
            splash: Splash::new(!config.no_animations),
            config,
            library: None,
            filter: Filter::default(),
            filtered: Vec::new(),
            filtered_key: None,
            selection: BTreeSet::new(),
            cursor: None,
            scroll_to_cursor: false,
            list_scroll: (0.0, 0.0),
            focus_filter: false,
            tag_input: String::new(),
            loader: Loader::new(),
            thumbs: Thumbnails::new(),
            model: None,
            load_error: None,
            overlays: None,
            overlays_dirty: false,
            transforms_dirty: false,
            overlays_dark: true,
            settings: ViewSettings::default(),
            orbit: OrbitCamera::default(),
            camera: Camera::new_perspective(
                viewport,
                vec3(3.0, -3.0, 3.0),
                vec3(0.0, 0.0, 0.0),
                vec3(0.0, 0.0, 1.0),
                degrees(40.0),
                0.01,
                100.0,
            ),
            viewport3d: viewport,
            dpr: 1.0,
            window_h: viewport.height,
            drag: None,
            drag_pans: false,
            show_library: true,
            show_view_panel: true,
            show_help: false,
            move_dialog: None,
            rename_dialog: None,
            tag_rename_dialog: None,
            status: None,
            actions: Vec::new(),
        }
    }

    // ----- status ---------------------------------------------------------

    pub fn info(&mut self, text: impl Into<String>) {
        self.status = Some(Status { text: text.into(), error: false, at: Instant::now() });
    }

    pub fn error(&mut self, text: impl Into<String>) {
        let text = text.into();
        eprintln!("error: {text}");
        self.status = Some(Status { text, error: true, at: Instant::now() });
    }

    /// Clears an old status message. Returns true while one is showing.
    pub fn tick_status(&mut self) -> bool {
        if let Some(s) = &self.status {
            let keep = if s.error { Duration::from_secs(10) } else { Duration::from_secs(5) };
            if s.at.elapsed() > keep {
                self.status = None;
            }
        }
        // Waits for the message before it, which would otherwise hide it (or be hidden).
        if self.status.is_none() {
            if let Some(notice) = self.library.as_mut().and_then(|l| l.take_notice()) {
                self.error(notice);
            }
        }
        self.status.is_some()
    }

    // ----- D&D catalog ----------------------------------------------------

    fn open_catalog(&mut self) {
        if self.catalog.is_some() {
            return;
        }
        let root = catalog::find_index(self.config.dnd_index.as_deref()).or_else(|| {
            let file = pick_catalog_file()?;
            self.config.dnd_index = Some(file.clone());
            self.config.save();
            Some(file)
        });
        match root {
            Some(root) => self.load_catalog(&root),
            None => self.show_catalog = false,
        }
    }

    fn load_catalog(&mut self, root: &Path) {
        let Some(user) = catalog::user_db_path() else {
            self.show_catalog = false;
            return;
        };
        match Catalog::open(root, &user) {
            Ok(c) => self.catalog = Some(CatalogUi::new(c)),
            Err(e) => {
                self.show_catalog = false;
                self.error(format!("{e:#}"));
            }
        }
    }

    fn start_import(&mut self, paths: Vec<PathBuf>) {
        let Some(target) = import::catalog_path() else {
            self.error("no home folder to keep the imported catalog in");
            return;
        };
        let base = match &self.catalog {
            Some(c) => Some(c.catalog.index.clone()),
            None => catalog::find_index(self.config.dnd_index.as_deref()),
        };
        self.importing = Some(import::start(paths, target, base));
    }

    /// Progress of an import; opens the catalog when it is done. Returns true while it runs.
    pub fn tick_import(&mut self) -> bool {
        let Some(events) = &self.importing else { return false };
        // The catalog is opened again afterwards, which would stop an export, a draft or a Python set-up.
        if self.catalog.as_ref().is_some_and(|c| c.working()) {
            return true;
        }
        let mut result = None;
        let mut progress = None;
        loop {
            use std::sync::mpsc::TryRecvError;
            match events.try_recv() {
                Ok(import::Event::Progress(t)) => progress = Some(t),
                Ok(import::Event::Finished(r)) => result = Some(r),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    result.get_or_insert_with(|| Err(anyhow::anyhow!("it stopped unexpectedly")));
                    break;
                }
            }
        }
        let Some(result) = result else {
            if let Some(t) = progress {
                self.info(t);
            }
            return true;
        };
        self.importing = None;
        match result {
            Ok(summary) => {
                if let Some(target) = import::catalog_path() {
                    self.config.dnd_index = Some(target.clone());
                    self.config.save();
                    self.catalog = None;
                    self.show_catalog = true;
                    self.load_catalog(&target);
                }
                if summary.has_problem() {
                    self.error(summary.text());
                } else {
                    self.info(summary.text());
                }
            }
            Err(e) => self.error(format!("import failed: {e:#}")),
        }
        true
    }

    /// Progress of exports and requests of the catalog screen. Returns true while it is busy.
    pub fn tick_catalog(&mut self) -> bool {
        let Some(cat) = &mut self.catalog else { return false };
        cat.animate = !self.config.no_animations;
        for r in cat.poll() {
            match r {
                Request::Info(t) => self.info(t),
                Request::Error(t) => self.error(t),
                Request::Reveal(p) => reveal_in_file_manager(&p),
                Request::ShowViewer => self.show_catalog = false,
                Request::ShowModel { path, name, draft, replaces: Some(old), .. } => {
                    // The print version of a draft, unless another model is shown by now.
                    let shown = self.loader.pending.as_ref().or(self.model.as_ref().map(|m| &m.path));
                    if shown == Some(&old) {
                        self.keep_camera = self.loader.pending.is_none();
                        self.loader.request(&path);
                        self.figure = Some((path, name, draft));
                    }
                }
                Request::ShowModel { path, name, switch, draft, replaces: None } => {
                    if switch {
                        self.show_catalog = false;
                    } else if self.show_catalog {
                        self.info(format!("{name} is ready in the 3D viewer"));
                    }
                    self.selection.clear();
                    self.cursor = None;
                    self.loader.request(&path);
                    self.figure = Some((path, name, draft));
                }
                Request::OpenExport { folder, tags } => {
                    self.show_catalog = false;
                    self.open_library(&folder);
                    if let Some(Err(e)) = self.library.as_mut().map(|lib| lib.add_tags(&tags)) {
                        self.error(format!("{e:#}"));
                    }
                    // The library lists canonical paths; steps to its first model.
                    self.navigate(1);
                }
            }
        }
        self.catalog.as_ref().is_some_and(|c| c.busy())
    }

    // ----- library & selection -------------------------------------------

    pub fn open_library(&mut self, path: &Path) {
        match Library::open(path) {
            Ok(lib) => {
                self.config.remember_library(&lib.root);
                self.info(format!("{}: {} models", lib.display_name(), lib.entries.len()));
                self.library = Some(lib);
                self.filter = Filter { sort: self.filter.sort, descending: self.filter.descending, ..Default::default() };
                self.selection.clear();
                self.cursor = None;
                self.filtered_key = None;
                self.show_library = true;
                self.show_catalog = false;
            }
            Err(e) => self.error(format!("{e:#}")),
        }
    }

    pub fn refresh_filtered(&mut self) {
        let Some(lib) = &self.library else {
            self.filtered.clear();
            return;
        };
        let key = (lib.generation, self.filter.clone());
        if self.filtered_key.as_ref() != Some(&key) {
            self.filtered = lib.filtered(&self.filter);
            self.filtered_key = Some(key);
        }
    }

    fn path_at(&self, i: usize) -> Option<PathBuf> {
        let lib = self.library.as_ref()?;
        self.filtered.get(i).map(|&e| lib.entries[e].path.clone())
    }

    pub fn cursor_index(&self) -> Option<usize> {
        let cursor = self.cursor.as_ref()?;
        let lib = self.library.as_ref()?;
        self.filtered.iter().position(|&e| &lib.entries[e].path == cursor)
    }

    pub fn select_single(&mut self, path: &Path) {
        self.selection.clear();
        self.selection.insert(path.to_path_buf());
        self.cursor = Some(path.to_path_buf());
    }

    pub fn toggle_select(&mut self, path: &Path) {
        if !self.selection.remove(path) {
            self.selection.insert(path.to_path_buf());
        }
        self.cursor = Some(path.to_path_buf());
    }

    pub fn select_range_to(&mut self, path: &Path) {
        let lib = self.library.as_ref().unwrap();
        let pos = |p: &Path| self.filtered.iter().position(|&e| lib.entries[e].path == p);
        let (Some(a), Some(b)) = (self.cursor.as_deref().and_then(pos), pos(path)) else {
            self.select_single(path);
            return;
        };
        let (lo, hi) = (a.min(b), a.max(b));
        self.selection = (lo..=hi).map(|i| lib.entries[self.filtered[i]].path.clone()).collect();
    }

    pub fn select_all(&mut self) {
        self.refresh_filtered();
        if let Some(lib) = &self.library {
            self.selection = self.filtered.iter().map(|&e| lib.entries[e].path.clone()).collect();
        }
    }

    fn navigate(&mut self, delta: i32) {
        self.refresh_filtered();
        let n = self.filtered.len();
        if n == 0 {
            return;
        }
        let idx = match self.cursor_index() {
            Some(i) => (i as i64 + delta as i64).clamp(0, n as i64 - 1) as usize,
            None if delta >= 0 => 0,
            None => n - 1,
        };
        if let Some(p) = self.path_at(idx) {
            self.select_single(&p);
            self.scroll_to_cursor = true;
            if self.loader.show(&p, self.model.as_ref().map(|m| m.path.as_path())) {
                self.keep_camera = false; // was meant for the dropped model
            }
        }
    }

    /// Updates paths held by the app after files moved or were renamed.
    fn apply_moves(&mut self, moves: &[(PathBuf, PathBuf)]) {
        for (old, new) in moves {
            if self.selection.remove(old) {
                self.selection.insert(new.clone());
            }
            if self.cursor.as_ref() == Some(old) {
                self.cursor = Some(new.clone());
            }
            if let Some(m) = &mut self.model {
                if &m.path == old {
                    m.path = new.clone();
                }
            }
        }
        // Files moved out of the library are no longer listed.
        if let Some(lib) = &self.library {
            self.selection.retain(|p| lib.entry(p).is_some());
        }
    }

    // ----- models ---------------------------------------------------------

    /// How a model is called in the window.
    pub fn model_name(&self, path: &Path) -> String {
        match &self.figure {
            Some((p, name, true)) if p == path => format!("{name} (draft)"),
            Some((p, name, false)) if p == path => name.clone(),
            _ => path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        }
    }

    pub fn on_loaded(&mut self, path: PathBuf, result: Result<LoadedModel>) {
        match result {
            Ok(loaded) => {
                let had_model = self.model.is_some();
                let keep_camera = std::mem::take(&mut self.keep_camera) && self.figure.as_ref().is_some_and(|f| f.0 == path);
                if !keep_camera {
                    self.settings.explode = 0.0;
                }
                let model = ModelView::new(&self.context, loaded, &self.settings);
                println!(
                    "Loaded {}: {} part(s), {} triangle(s) in {} ms",
                    path.display(),
                    model.parts.len(),
                    model.triangles,
                    model.load_ms
                );
                self.model = Some(model);
                self.load_error = None;
                if !keep_camera {
                    if !(had_model && self.settings.keep_orientation) {
                        self.orbit.set_preset(ViewPreset::Iso);
                    }
                    self.fit();
                }
                self.overlays_dirty = true;
            }
            Err(e) => {
                self.model = None;
                self.overlays = None;
                self.load_error = Some(format!("{e:#}"));
                self.error(format!("{}: {e:#}", path.display()));
            }
        }
    }

    pub fn fit(&mut self) {
        if let Some(m) = &self.model {
            let (min, max) = m.visible_bounds(&self.settings);
            self.orbit.fit(min, max, self.viewport3d);
        }
    }

    /// Rebuilds GPU state that the UI marked as stale.
    pub fn sync_gpu(&mut self) {
        let dark = self.settings.is_dark();
        if dark != self.overlays_dark {
            self.overlays_dark = dark;
            self.overlays_dirty = true;
        }
        if let Some(m) = &mut self.model {
            if self.transforms_dirty {
                m.update_transforms(&self.settings);
                self.overlays_dirty = true;
            }
            if m.materials_dirty {
                m.rebuild_materials(&self.context, &self.settings);
            }
            if self.overlays_dirty {
                let (bmin, bmax) = m.visible_bounds(&self.settings);
                self.overlays = Some(Overlays::new(&self.context, m.min, m.max, bmin, bmax, dark));
            }
        }
        self.transforms_dirty = false;
        self.overlays_dirty = false;
    }

    // ----- actions --------------------------------------------------------

    pub fn process_actions(&mut self) {
        for action in std::mem::take(&mut self.actions) {
            self.run(action);
        }
    }

    fn run(&mut self, action: Action) {
        match action {
            Action::OpenCatalog => self.open_catalog(),
            Action::ChooseCatalog => {
                if let Some(file) = pick_catalog_file() {
                    self.config.dnd_index = Some(file);
                    self.config.save();
                    self.catalog = None;
                    self.show_catalog = true;
                    self.open_catalog();
                }
            }
            Action::ImportFiles => {
                let dlg = rfd::FileDialog::new()
                    .set_title("Import D&D files (figures, heroes, buildings, maps)")
                    .add_filter("D&D sources", &["py", "yaml"]);
                if let Some(paths) = dlg.pick_files() {
                    self.start_import(paths);
                }
            }
            Action::ImportFolder => {
                let dlg = rfd::FileDialog::new().set_title("Import a folder of D&D files (all: the one holding dnd-minis)");
                if let Some(path) = dlg.pick_folder() {
                    self.start_import(vec![path]);
                }
            }
            Action::OpenFolderDialog => {
                let mut dlg = rfd::FileDialog::new().set_title("Open a folder of models");
                if let Some(lib) = &self.library {
                    dlg = dlg.set_directory(&lib.root);
                }
                if let Some(dir) = dlg.pick_folder() {
                    self.open_library(&dir);
                }
            }
            Action::OpenFileDialog => {
                let mut dlg = rfd::FileDialog::new()
                    .set_title("Open STL or 3MF file")
                    .add_filter("3D models", &["stl", "STL", "3mf", "3MF"]);
                if let Some(lib) = &self.library {
                    dlg = dlg.set_directory(&lib.root);
                }
                if let Some(path) = dlg.pick_file() {
                    self.show_catalog = false;
                    self.loader.request(&path);
                }
            }
            Action::OpenLibrary(path) => self.open_library(&path),
            Action::Refresh => {
                if let Some(lib) = &mut self.library {
                    lib.rescan();
                    let n = lib.entries.len();
                    self.selection.retain(|p| lib.entry(p).is_some());
                    self.info(format!("Rescanned: {n} models"));
                }
            }
            Action::Load(path) => self.loader.request(&path),
            Action::Navigate(d) => self.navigate(d),
            Action::Fit => {
                self.show_catalog = false;
                self.fit();
            }
            Action::Preset(p) => {
                self.show_catalog = false;
                self.orbit.set_preset(p);
                self.fit();
            }
            Action::AddTag(paths, tag) => {
                if let Some(lib) = &mut self.library {
                    if let Err(e) = lib.add_tag(&paths, &tag) {
                        self.error(format!("{e:#}"));
                    }
                }
            }
            Action::RemoveTag(paths, tag) => {
                if let Some(lib) = &mut self.library {
                    if let Err(e) = lib.remove_tag(&paths, &tag) {
                        self.error(format!("{e:#}"));
                    }
                }
            }
            Action::RenameTag(old, new) => {
                if let Some(lib) = &mut self.library {
                    match lib.rename_tag(&old, &new) {
                        Ok(Some(new)) => {
                            if self.filter.tags.remove(&old) {
                                self.filter.tags.insert(new);
                            }
                        }
                        Ok(None) => {}
                        Err(e) => self.error(format!("{e:#}")),
                    }
                }
            }
            Action::DeleteTag(tag) => {
                if let Some(lib) = &mut self.library {
                    let all: Vec<PathBuf> = lib.entries.iter().map(|e| e.path.clone()).collect();
                    match lib.remove_tag(&all, &tag) {
                        Ok(()) => {
                            self.filter.tags.remove(&tag);
                            self.info(format!("Deleted tag \"{tag}\""));
                        }
                        Err(e) => self.error(format!("{e:#}")),
                    }
                }
            }
            Action::MoveTo(paths, dest) => self.move_files(&paths, &dest),
            Action::MoveToChosen(paths) => {
                let mut dlg = rfd::FileDialog::new().set_title("Move to folder");
                if let Some(lib) = &self.library {
                    dlg = dlg.set_directory(&lib.root);
                }
                if let Some(dest) = dlg.pick_folder() {
                    self.move_files(&paths, &dest);
                }
            }
            Action::CreateFolderAndMove(paths, name) => {
                let Some(lib) = &mut self.library else { return };
                match lib.create_folder("", &name) {
                    Ok(dir) => self.move_files(&paths, &dir),
                    Err(e) => self.error(format!("{e:#}")),
                }
            }
            Action::Rename(path, name) => {
                let Some(lib) = &mut self.library else { return };
                match lib.rename(&path, &name) {
                    Ok(new) => {
                        self.apply_moves(&[(path, new.clone())]);
                        self.info(format!(
                            "Renamed to {}",
                            new.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                        ));
                    }
                    Err(e) => self.error(format!("{e:#}")),
                }
            }
            Action::Reveal(path) => reveal_in_file_manager(&path),
            Action::CopyText(text) => match copy_to_clipboard(&text) {
                Ok(()) => self.info("Copied to clipboard"),
                Err(e) => self.error(format!("could not copy: {e:#}")),
            },
            Action::ClearCache => match self.thumbs.clear_cache().and_then(|n| Ok((n + figures::clear_cache()?, figure_view::clear_cache()?))) {
                Ok((n, m)) => self.info(format!("Deleted {n} pictures and {m} catalog models; they are made again when needed")),
                Err(e) => self.error(format!("could not clear the cache: {e:#}")),
            },
        }
    }

    fn move_files(&mut self, paths: &[PathBuf], dest: &Path) {
        let Some(lib) = &mut self.library else { return };
        let (moved, errors) = lib.move_files(paths, dest);
        let outside = moved.iter().filter(|(_, n)| lib.rel_path(n).is_none()).count();
        self.apply_moves(&moved);
        if errors.is_empty() {
            let mut msg = format!("Moved {} file(s) to {}", moved.len(), dest.display());
            if outside > 0 {
                msg.push_str(" (outside the library: no longer listed, tags dropped)");
            }
            self.info(msg);
        } else {
            self.error(format!("Moved {}, failed {}: {}", moved.len(), errors.len(), errors.join("; ")));
        }
    }

    // ----- 3D input -------------------------------------------------------

    fn in_viewport(&self, p: PhysicalPoint) -> bool {
        let v = self.viewport3d;
        p.x >= v.x as f32 && p.x <= (v.x + v.width as i32) as f32 && p.y >= v.y as f32 && p.y <= (v.y + v.height as i32) as f32
    }

    /// Mouse and keyboard events egui did not use.
    pub fn handle_input(&mut self, events: &[Event], egui_wants_keyboard: bool, egui_takes_esc: bool) {
        if self.splash.active() {
            return;
        }
        if self.show_catalog {
            // No 3D view: only the keys that leave the catalog.
            let leave = |e: &Event| {
                matches!(e, Event::KeyPress { kind: Key::D, modifiers, handled: false } if !modifiers.command && !modifiers.ctrl)
            };
            let esc = |e: &Event| matches!(e, Event::KeyPress { kind: Key::Escape, .. });
            if !egui_wants_keyboard && events.iter().any(leave) {
                self.show_catalog = false;
            } else if !egui_takes_esc && events.iter().any(esc) {
                // An open dialog, then the map window closes first; the next Esc leaves.
                if !self.close_dialogs() && !self.catalog.as_mut().is_some_and(|c| c.close_map()) {
                    self.show_catalog = false;
                }
            }
            return;
        }
        for event in events {
            match *event {
                Event::MousePress { button, position, modifiers, handled: false } if self.in_viewport(position) => {
                    self.drag = Some(button);
                    self.drag_pans = button != MouseButton::Left || modifiers.shift || modifiers.command || modifiers.ctrl;
                }
                Event::MouseRelease { button, .. } if self.drag == Some(button) => {
                    self.drag = None;
                }
                Event::MouseMotion { delta, .. } if self.drag.is_some() => {
                    // delta is in logical pixels, y down.
                    if self.drag_pans {
                        self.orbit.pan(delta.0 * self.dpr, delta.1 * self.dpr, self.viewport3d);
                    } else {
                        self.orbit.orbit(delta.0, delta.1);
                    }
                }
                Event::MouseWheel { delta, position, handled: false, .. } if self.in_viewport(position) => {
                    let factor = (-delta.1 * 0.003).exp();
                    self.orbit.zoom(factor, Some(position), &self.camera);
                }
                Event::KeyPress { kind, modifiers, handled: false } if !egui_wants_keyboard => {
                    self.key(kind, modifiers);
                }
                _ => {}
            }
        }
    }

    /// Returns true if one was open.
    fn close_dialogs(&mut self) -> bool {
        let open = self.show_help || self.move_dialog.is_some() || self.rename_dialog.is_some() || self.tag_rename_dialog.is_some();
        self.move_dialog = None;
        self.rename_dialog = None;
        self.tag_rename_dialog = None;
        self.show_help = false;
        open
    }

    fn key(&mut self, key: Key, m: Modifiers) {
        if m.command || m.ctrl {
            match key {
                Key::O => self.actions.push(Action::OpenFolderDialog),
                Key::F => {
                    self.show_library = true;
                    self.focus_filter = true;
                }
                Key::A => self.select_all(),
                _ => {}
            }
            return;
        }
        let s = &mut self.settings;
        match key {
            Key::ArrowDown | Key::J => self.actions.push(Action::Navigate(1)),
            Key::ArrowUp | Key::K => self.actions.push(Action::Navigate(-1)),
            Key::ArrowLeft => self.orbit.yaw += 15f32.to_radians(),
            Key::ArrowRight => self.orbit.yaw -= 15f32.to_radians(),
            Key::O => self.actions.push(Action::OpenFileDialog),
            Key::F => self.fit(),
            Key::R => {
                self.orbit.set_preset(ViewPreset::Iso);
                self.fit();
            }
            Key::Num0 => self.actions.push(Action::Preset(ViewPreset::Iso)),
            Key::Num1 => self.actions.push(Action::Preset(ViewPreset::Front)),
            Key::Num2 => self.actions.push(Action::Preset(ViewPreset::Back)),
            Key::Num3 => self.actions.push(Action::Preset(ViewPreset::Left)),
            Key::Num4 => self.actions.push(Action::Preset(ViewPreset::Right)),
            Key::Num5 => self.actions.push(Action::Preset(ViewPreset::Top)),
            Key::Num6 => self.actions.push(Action::Preset(ViewPreset::Bottom)),
            Key::P => self.orbit.ortho = !self.orbit.ortho,
            Key::T => {
                s.xray = !s.xray;
                if let Some(m) = &mut self.model {
                    m.materials_dirty = true;
                }
            }
            Key::W => s.render_mode = s.render_mode.next(),
            Key::H => {
                use crate::view::Visibility::*;
                s.visibility = match s.visibility {
                    All => TransparentOnly,
                    TransparentOnly => OpaqueOnly,
                    OpaqueOnly => All,
                };
                self.overlays_dirty = true;
            }
            Key::G => s.show_grid = !s.show_grid,
            Key::A => s.show_axes = !s.show_axes,
            Key::X => s.show_bbox = !s.show_bbox,
            Key::B => {
                s.background = if s.is_dark() { [217, 219, 224] } else { DARK_BACKGROUND };
            }
            Key::D => {
                self.show_catalog = true;
                self.actions.push(Action::OpenCatalog);
            }
            Key::L => self.show_library = !self.show_library,
            Key::V => self.show_view_panel = !self.show_view_panel,
            Key::Escape => {
                self.close_dialogs();
            }
            _ => {}
        }
    }
}

fn copy_to_clipboard(text: &str) -> Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("pbcopy");
    #[cfg(target_os = "windows")]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("clip");
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flash
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut cmd = {
        let mut c = Command::new("xclip");
        c.args(["-selection", "clipboard"]);
        c
    };
    let mut child = cmd.stdin(Stdio::piped()).spawn()?;
    child.stdin.take().unwrap().write_all(text.as_bytes())?;
    child.wait()?;
    Ok(())
}

/// Asks for a D&D catalog file (`catalog.sqlite`, made by tools/import_dnd.sh).
fn pick_catalog_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Choose the D&D catalog file (catalog.sqlite)")
        .add_filter("D&D catalog", &["sqlite", "db"])
        .pick_file()
}
