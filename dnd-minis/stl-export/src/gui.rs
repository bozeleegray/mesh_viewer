//! The window: pick an output folder, options and individual models, then export.
//! Settings and the model selection are remembered between runs.

use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;

use eframe::egui::{self, Color32, RichText, TextStyle};
use serde::{Deserialize, Serialize};

use crate::engine::{self, Job, Model, SCRIPTS};

const MAX_LOG_LINES: usize = 20_000;

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("dnd-minis STL export")
            .with_inner_size([1150.0, 780.0])
            .with_min_inner_size([820.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native("dnd-minis STL export", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    out: String,
    /// Empty: find automatically.
    src: String,
    python: String,
    draft: bool,
    fdm: bool,
    jobs: u32,
    validate: bool,
    previews: bool,
    clean: bool,
    /// Battle maps on the 42 x 60 in roll sheet instead of ARCH E.
    map_roll: bool,
    /// `script:key` ids.
    selected: BTreeSet<String>,
    /// Tag field the model list is grouped by; empty = the default groups.
    group_by: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            out: engine::home().join("Desktop").join("stl").to_string_lossy().into_owned(),
            src: String::new(),
            python: String::new(),
            draft: false,
            fdm: false,
            jobs: std::thread::available_parallelism().map_or(1, |n| n.get() as u32),
            validate: true,
            previews: false,
            clean: false,
            map_roll: false,
            selected: BTreeSet::new(),
            group_by: String::new(),
        }
    }
}

enum Msg {
    Line(String),
    Done(Result<bool, String>),
}

struct Running {
    rx: Receiver<Msg>,
    cancel: Arc<AtomicBool>,
    started: Instant,
    /// Models still to build, as (script, key); a line starting with the key marks it done.
    pending: HashSet<(String, String)>,
    total: usize,
    script: String,
    install_only: bool,
    worker: Option<std::thread::JoinHandle<()>>,
}

struct Group {
    title: String,
    script: String,
    ids: Vec<usize>,
}

enum PyStatus {
    Unknown,
    Ok(String),
    Missing(String, Vec<String>),
    Broken(String),
}

struct App {
    s: Settings,
    src: Result<PathBuf, String>,
    models: Vec<Model>,
    groups: Vec<Group>,
    models_err: Option<String>,
    py_candidates: Vec<String>,
    py: PyStatus,
    filter: String,
    log: Vec<String>,
    run: Option<Running>,
    result: Option<Result<String, String>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let s: Settings = cc.storage.and_then(|st| eframe::get_value(st, eframe::APP_KEY)).unwrap_or_default();
        let mut app = App {
            s,
            src: Err(String::new()),
            models: Vec::new(),
            groups: Vec::new(),
            models_err: None,
            py_candidates: engine::python_candidates(),
            py: PyStatus::Unknown,
            filter: String::new(),
            log: Vec::new(),
            run: None,
            result: None,
        };
        app.pick_python();
        app.find_src();
        // Nothing usable on this machine yet: build the tool's own environment right away,
        // so the window is ready to export without any setup by hand.
        if !matches!(app.py, PyStatus::Ok(_)) {
            app.start(true, &cc.egui_ctx);
        }
        app
    }

    /// Keep the saved interpreter if it has the packages, else the first candidate that does,
    /// else the first one that runs at all.
    fn pick_python(&mut self) {
        let mut first_runs = None;
        let saved = (!self.s.python.is_empty()).then(|| self.s.python.clone());
        for p in saved.iter().chain(self.py_candidates.iter()) {
            match engine::check_python(p) {
                Ok((_, missing)) if missing.is_empty() => {
                    self.s.python = p.clone();
                    self.check_python();
                    return;
                }
                Ok(_) => {
                    first_runs.get_or_insert(p.clone());
                }
                Err(_) => {}
            }
        }
        self.s.python = first_runs.or(saved).unwrap_or_else(engine::default_python);
        self.check_python();
    }

    fn check_python(&mut self) {
        self.py = match engine::check_python(&self.s.python) {
            Ok((exe, m)) if m.is_empty() => PyStatus::Ok(exe),
            Ok((exe, m)) => PyStatus::Missing(exe, m),
            Err(e) => PyStatus::Broken(e),
        };
    }

    fn find_src(&mut self) {
        let explicit = (!self.s.src.trim().is_empty()).then(|| engine::expand_tilde(&self.s.src));
        self.src = engine::find_src(explicit.as_deref());
        self.load_models();
    }

    fn load_models(&mut self) {
        self.models.clear();
        self.groups.clear();
        let src = match &self.src {
            Ok(s) => s.clone(),
            Err(e) => {
                self.models_err = Some(e.clone());
                return;
            }
        };
        // Listing parses the rosters with the standard library only, so any interpreter will do.
        let mut err = String::new();
        for p in std::iter::once(&self.s.python).chain(self.py_candidates.iter()) {
            match engine::list_models(p, &src) {
                Ok(m) => {
                    self.models = m;
                    break;
                }
                Err(e) if err.is_empty() => err = e,
                Err(_) => {}
            }
        }
        if self.models.is_empty() {
            self.models_err = Some(err);
            return;
        }
        self.models_err = None;
        self.regroup();
    }

    /// Build the list groups: the default ones, or one group per value of the `group_by` tag field
    /// (models without tags, i.e. village models and maps, keep their default group, listed last).
    fn regroup(&mut self) {
        self.groups.clear();
        let field = self.s.group_by.clone();
        let label = GROUP_BY.iter().find(|(f, _)| *f == field).map_or("", |(_, l)| *l);
        let mut untagged = Vec::new();
        for (i, m) in self.models.iter().enumerate() {
            let tagged = !field.is_empty() && !m.tags.is_empty();
            let title = if tagged {
                let v = m.tag(&field);
                format!("{label}: {}", if v.is_empty() { "(none)" } else { v })
            } else {
                group_title(m)
            };
            match self.groups.iter_mut().find(|g| g.script == m.script && g.title == title) {
                Some(g) => g.ids.push(i),
                None => {
                    if !tagged && !field.is_empty() {
                        untagged.push(self.groups.len());
                    }
                    self.groups.push(Group { title, script: m.script.clone(), ids: vec![i] })
                }
            }
        }
        if !field.is_empty() {
            let mut keyed: Vec<(bool, String, String, usize)> = self
                .groups
                .iter()
                .enumerate()
                .map(|(gi, g)| (untagged.contains(&gi), g.title.to_lowercase(), g.script.clone(), gi))
                .collect();
            keyed.sort();
            let mut old: Vec<Option<Group>> = self.groups.drain(..).map(Some).collect();
            self.groups = keyed.into_iter().filter_map(|(_, _, _, gi)| old[gi].take()).collect();
        }
    }

    fn is_selected(&self, i: usize) -> bool {
        self.s.selected.contains(&self.models[i].id())
    }

    fn set_selected(&mut self, i: usize, on: bool) {
        let id = self.models[i].id();
        if on {
            self.s.selected.insert(id);
        } else {
            self.s.selected.remove(&id);
        }
    }

    fn matches(&self, i: usize) -> bool {
        let f = self.filter.trim().to_lowercase();
        let m = &self.models[i];
        f.is_empty() || m.name.to_lowercase().contains(&f) || m.key.contains(&f) || m.tag_text().contains(&f)
    }

    fn selected_count(&self) -> usize {
        (0..self.models.len()).filter(|&i| self.is_selected(i)).count()
    }

    fn start(&mut self, install_only: bool, ctx: &egui::Context) {
        // Installing packages needs no source folder.
        let src = match (&self.src, install_only) {
            (Ok(s), _) => s.clone(),
            (Err(_), true) => PathBuf::new(),
            (Err(_), false) => return,
        };
        let mut selection = Vec::new();
        let mut pending = HashSet::new();
        if !install_only {
            for script in SCRIPTS.iter().map(|s| s.0).chain([engine::MAPS]) {
                let all: Vec<usize> = (0..self.models.len()).filter(|&i| self.models[i].script == script).collect();
                let keys: Vec<String> =
                    all.iter().filter(|&&i| self.is_selected(i)).map(|&i| self.models[i].key.clone()).collect();
                if keys.is_empty() {
                    continue;
                }
                pending.extend(keys.iter().map(|k| (script.to_string(), k.clone())));
                let keys = if keys.len() == all.len() { None } else { Some(keys) };
                selection.push((script.to_string(), keys));
            }
        }
        let job = Job {
            out: engine::expand_tilde(&self.s.out),
            src,
            python: self.s.python.clone(),
            quality: if self.s.draft { "draft" } else { "print" }.into(),
            fdm: self.s.fdm,
            jobs: self.s.jobs.max(1),
            previews: self.s.previews,
            no_validate: !self.s.validate,
            clean: self.s.clean,
            install_deps: install_only,
            keep_work: false,
            capture: true,
            dry_run: false,
            map_paper: if self.s.map_roll { "roll42" } else { "archE" }.into(),
            selection,
        };
        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let (c2, ctx2) = (cancel.clone(), ctx.clone());
        let worker = std::thread::spawn(move || {
            let log = |l: &str| {
                let _ = tx.send(Msg::Line(l.to_string()));
                ctx2.request_repaint();
            };
            let r = if install_only {
                engine::setup_managed_python(&log, &c2).map(|_| true)
            } else {
                engine::run_job(&job, &log, &c2)
            };
            let _ = tx.send(Msg::Done(r));
            ctx2.request_repaint();
        });
        self.log.clear();
        self.result = None;
        self.run = Some(Running {
            rx,
            cancel,
            started: Instant::now(),
            total: pending.len(),
            pending,
            script: String::new(),
            install_only,
            worker: Some(worker),
        });
    }

    fn poll(&mut self) {
        let Some(run) = &mut self.run else { return };
        let mut done = None;
        while let Ok(msg) = run.rx.try_recv() {
            match msg {
                Msg::Line(l) => {
                    if let Some(rest) = l.strip_prefix("\n== [").or_else(|| l.strip_prefix("== [")) {
                        run.script = rest.split(']').next().unwrap_or("").to_string();
                    } else if let Some(tok) = l.split_whitespace().next() {
                        // catalog: "key  heroes ...", detail: "key: PASS ...", village: "  key: 3.1 s"
                        let tok = tok.trim_end_matches(':');
                        run.pending.remove(&(run.script.clone(), tok.to_string()));
                    }
                    self.log.extend(l.split('\n').map(String::from));
                }
                Msg::Done(r) => done = Some(r),
            }
        }
        if self.log.len() > MAX_LOG_LINES {
            self.log.drain(..self.log.len() - MAX_LOG_LINES);
        }
        if let Some(r) = done {
            let secs = run.started.elapsed().as_secs_f64();
            let install_only = run.install_only;
            self.result = Some(match r {
                Ok(true) if install_only => Ok("Python is set up.".into()),
                Ok(true) => Ok(format!("Finished in {}.", fmt_secs(secs))),
                Ok(false) => Err(format!(
                    "Finished in {} with failures; the STLs that were built were still copied. See the log.",
                    fmt_secs(secs)
                )),
                Err(e) => Err(e),
            });
            self.run = None;
            if install_only {
                let managed = engine::managed_python();
                if managed.is_file() {
                    self.s.python = managed.to_string_lossy().into_owned();
                    self.py_candidates = engine::python_candidates();
                }
                self.check_python();
                if self.models.is_empty() {
                    self.find_src();
                }
            }
        }
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        let busy = self.run.is_some();
        ui.add_enabled_ui(!busy, |ui| {
            ui.heading("Output");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let choose = ui.button("Choose…");
                ui.add(egui::TextEdit::singleline(&mut self.s.out).desired_width(f32::INFINITY));
                if choose.clicked() {
                    let start = engine::expand_tilde(&self.s.out);
                    let mut d = rfd::FileDialog::new();
                    if let Some(dir) = start.ancestors().find(|p| p.is_dir()) {
                        d = d.set_directory(dir);
                    }
                    if let Some(p) = d.pick_folder() {
                        self.s.out = p.to_string_lossy().into_owned();
                    }
                }
            });
            ui.checkbox(&mut self.s.clean, "Delete existing STLs in this folder first");

            ui.add_space(10.0);
            ui.heading("Options");
            ui.horizontal(|ui| {
                ui.label("Quality:");
                ui.radio_value(&mut self.s.draft, false, "Print");
                ui.radio_value(&mut self.s.draft, true, "Draft (fast)");
            });
            ui.checkbox(&mut self.s.fdm, "FDM-safe variants (thicker thin parts)");
            ui.checkbox(&mut self.s.validate, "Check printability (catalog figures)");
            ui.checkbox(&mut self.s.previews, "Also save preview images");
            ui.horizontal(|ui| {
                ui.label("Map sheet:");
                ui.radio_value(&mut self.s.map_roll, false, "ARCH E 36×48 in");
                ui.radio_value(&mut self.s.map_roll, true, "42×60 in roll");
            });
            ui.horizontal(|ui| {
                ui.label("Parallel jobs:");
                ui.add(egui::DragValue::new(&mut self.s.jobs).range(1..=64));
            })
            .response
            .on_hover_text("Processes used for the catalog figures");

            ui.add_space(10.0);
            ui.heading("Python");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut picked = None;
                egui::ComboBox::from_id_salt("python-pick").selected_text("").width(20.0).show_ui(ui, |ui| {
                    for c in &self.py_candidates {
                        if ui.selectable_label(*c == self.s.python, c.as_str()).clicked() {
                            picked = Some(c.clone());
                        }
                    }
                });
                let r = ui.add(egui::TextEdit::singleline(&mut self.s.python).desired_width(f32::INFINITY));
                if r.lost_focus() {
                    self.check_python();
                }
                if let Some(p) = picked {
                    self.s.python = p;
                    self.check_python();
                }
            });
            match &self.py {
                PyStatus::Unknown => {}
                PyStatus::Ok(exe) => {
                    ui.label(RichText::new(format!("✔ packages OK\n{exe}")).color(Color32::from_rgb(70, 160, 90)).small());
                }
                PyStatus::Missing(exe, m) => {
                    ui.label(RichText::new(format!("Missing: {}\n{exe}", m.join(", "))).color(Color32::from_rgb(210, 140, 40)).small());
                }
                PyStatus::Broken(e) => {
                    ui.label(RichText::new(e).color(Color32::from_rgb(200, 70, 60)).small());
                }
            }
            if !matches!(self.py, PyStatus::Ok(_) | PyStatus::Unknown)
                && ui
                    .button("Set up Python automatically")
                    .on_hover_text(format!(
                        "Creates a private Python environment in {} and installs: {}",
                        engine::managed_env_dir().display(),
                        engine::PY_DEPS.join(" ")
                    ))
                    .clicked()
            {
                self.start(true, ui.ctx());
            }
            if ui.small_button("Re-check").clicked() {
                self.check_python();
            }

            ui.add_space(10.0);
            ui.heading("Source");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let choose = ui.button("Choose…");
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.s.src)
                        .hint_text("found automatically")
                        .desired_width(f32::INFINITY),
                );
                if r.lost_focus() {
                    self.find_src();
                }
                if choose.clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.s.src = p.to_string_lossy().into_owned();
                        self.find_src();
                    }
                }
            });
            match &self.src {
                Ok(p) => ui.label(RichText::new(p.display().to_string()).small().weak()),
                Err(e) => ui.label(RichText::new(e).small().color(Color32::from_rgb(200, 70, 60))),
            };
        });
    }

    fn models_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Models");
            ui.label(format!("{} of {} selected", self.selected_count(), self.models.len()));
            if ui.button("Reload list").clicked() {
                self.find_src();
            }
        });
        if let Some(e) = &self.models_err {
            ui.colored_label(Color32::from_rgb(200, 70, 60), e);
            return;
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Search name, key or tag").desired_width(220.0));
            if !self.filter.is_empty() && ui.small_button("✖").clicked() {
                self.filter.clear();
            }
            let vis: Vec<usize> = (0..self.models.len()).filter(|&i| self.matches(i)).collect();
            let what = if self.filter.trim().is_empty() { "all" } else { "shown" };
            if ui.button(format!("Select {what}")).clicked() {
                vis.iter().for_each(|&i| self.set_selected(i, true));
            }
            if ui.button(format!("Clear {what}")).clicked() {
                vis.iter().for_each(|&i| self.set_selected(i, false));
            }
        });
        ui.horizontal(|ui| {
            ui.label("Group figures by");
            let before = self.s.group_by.clone();
            let shown = GROUP_BY.iter().find(|(f, _)| *f == self.s.group_by).map_or("Default", |(_, l)| *l);
            egui::ComboBox::from_id_salt("group_by").selected_text(shown).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.s.group_by, String::new(), "Default");
                for (f, l) in GROUP_BY {
                    ui.selectable_value(&mut self.s.group_by, f.to_string(), *l);
                }
            });
            if self.s.group_by != before {
                self.regroup();
            }
            ui.label(RichText::new("search also matches tags, e.g. elf, undead, bow, cloak").weak().small());
        });
        ui.separator();

        let searching = !self.filter.trim().is_empty();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for gi in 0..self.groups.len() {
                let vis: Vec<usize> = self.groups[gi].ids.iter().copied().filter(|&i| self.matches(i)).collect();
                if vis.is_empty() {
                    continue;
                }
                let n_sel = vis.iter().filter(|&&i| self.is_selected(i)).count();
                let id = ui.make_persistent_id(("group", &self.groups[gi].script, &self.groups[gi].title));
                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
                if searching {
                    state.set_open(true);
                }
                let title = self.groups[gi].title.clone();
                let script = self.groups[gi].script.clone();
                state
                    .show_header(ui, |ui| {
                        let mut all = n_sel == vis.len();
                        let cb = egui::Checkbox::new(&mut all, RichText::new(title).strong())
                            .indeterminate(n_sel > 0 && n_sel < vis.len());
                        if ui.add(cb).changed() {
                            vis.iter().for_each(|&i| self.set_selected(i, all));
                        }
                        ui.label(RichText::new(format!("{n_sel}/{}  ·  {script}", vis.len())).weak());
                    })
                    .body(|ui| {
                        for &i in &vis {
                            let mut on = self.is_selected(i);
                            ui.horizontal(|ui| {
                                let m = &self.models[i];
                                let mut r = ui.checkbox(&mut on, m.name.as_str());
                                if !m.tags.is_empty() {
                                    let tip: Vec<String> = m
                                        .tags
                                        .iter()
                                        .filter(|(_, v)| !v.is_empty())
                                        .map(|(k, v)| format!("{k}: {v}"))
                                        .collect();
                                    r = r.on_hover_text(tip.join("\n"));
                                }
                                let sub = if m.tags.is_empty() {
                                    m.key.clone()
                                } else {
                                    format!("{}  ·  {} {}", m.key, m.tag("race"), m.tag("role"))
                                };
                                if r.changed() {
                                    self.set_selected(i, on);
                                }
                                ui.label(RichText::new(sub).weak().small());
                            });
                        }
                    });
            }
        });
    }

    fn run_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let n = self.selected_count();
            if let Some(run) = &self.run {
                if ui.button("Cancel").clicked() {
                    run.cancel.store(true, Ordering::Relaxed);
                }
                let secs = run.started.elapsed().as_secs_f64();
                if run.install_only {
                    ui.spinner();
                    ui.label("Setting up Python (first run only; this takes a few minutes)…");
                } else {
                    let done = run.total - run.pending.len();
                    let frac = if run.total == 0 { 0.0 } else { done as f32 / run.total as f32 };
                    ui.add(
                        egui::ProgressBar::new(frac)
                            .desired_width(ui.available_width() - 10.0)
                            .text(format!("{done} of {} models  ·  {}", run.total, fmt_secs(secs)))
                            .animate(true),
                    );
                }
                if run.cancel.load(Ordering::Relaxed) {
                    ui.label("cancelling…");
                }
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            } else {
                // Missing map packages only block an export that includes maps.
                let maps = (0..self.models.len()).any(|i| self.models[i].script == engine::MAPS && self.is_selected(i));
                let py_ok = match &self.py {
                    PyStatus::Ok(_) => true,
                    PyStatus::Missing(_, m) => engine::blocking_missing(m, maps).is_empty(),
                    _ => false,
                };
                let ready = n > 0 && py_ok && self.src.is_ok() && !self.s.out.trim().is_empty();
                let label = format!("Export {n} model{}", if n == 1 { "" } else { "s" });
                let btn = ui.add_enabled(ready, egui::Button::new(RichText::new(label).strong()).min_size([150.0, 28.0].into()));
                if btn.clicked() {
                    self.start(false, ui.ctx());
                }
                if !ready {
                    let why = if n == 0 {
                        "Select models to export."
                    } else if !py_ok {
                        "Python is not set up yet: click \"Set up Python automatically\" on the left."
                    } else if self.src.is_err() {
                        "The dnd-minis/src folder was not found."
                    } else {
                        "Choose an output folder."
                    };
                    ui.label(RichText::new(why).weak());
                }
                match &self.result {
                    Some(Ok(m)) => {
                        ui.colored_label(Color32::from_rgb(70, 160, 90), m);
                    }
                    Some(Err(m)) => {
                        ui.colored_label(Color32::from_rgb(200, 70, 60), m.lines().next().unwrap_or(""));
                    }
                    None => {}
                }
                if self.result.is_some() && ui.button("Open folder").clicked() {
                    engine::open_folder(&engine::expand_tilde(&self.s.out));
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Log").strong());
            if ui.small_button("Copy").on_hover_text("Copy the whole log").clicked() {
                ui.ctx().copy_text(self.log.join("\n"));
            }
            let failures = failure_lines(&self.log);
            if ui
                .add_enabled(!failures.is_empty(), egui::Button::new("Copy failures").small())
                .on_hover_text("Copy only the FAIL lines, errors and Python tracebacks")
                .clicked()
            {
                ui.ctx().copy_text(failures.join("\n"));
            }
        });
        let row_h = ui.text_style_height(&TextStyle::Monospace);
        egui::ScrollArea::both().auto_shrink(false).stick_to_bottom(true).show_rows(ui, row_h, self.log.len(), |ui, rows| {
            for l in &self.log[rows] {
                ui.add(egui::Label::new(RichText::new(l).monospace().size(11.5)).wrap_mode(egui::TextWrapMode::Extend));
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        egui::Panel::left("settings").resizable(true).default_size(330.0).size_range(260.0..=480.0).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.add_space(6.0);
                self.settings_ui(ui);
            });
        });
        egui::Panel::bottom("run").resizable(true).default_size(230.0).size_range(120.0..=600.0).show(ui, |ui| self.run_ui(ui));
        egui::CentralPanel::default().show(ui, |ui| self.models_ui(ui));
    }

    /// Closing the window mid-export stops the scripts and removes the work directory.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(run) = &mut self.run {
            run.cancel.store(true, Ordering::Relaxed);
            if let Some(w) = run.worker.take() {
                let _ = w.join();
            }
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.s);
    }
}

/// Tag fields offered by "Group figures by": (field, label).
const GROUP_BY: &[(&str, &str)] = &[
    ("category", "Category"),
    ("race", "Race"),
    ("creature_type", "Creature type"),
    ("role", "Role"),
    ("size", "Size"),
    ("armor", "Armor"),
    ("pose", "Pose"),
];

fn group_title(m: &Model) -> String {
    match (m.script.as_str(), m.group.as_str()) {
        ("detail", _) => "Detailed figures".into(),
        ("maps", _) => "Battle maps (PDF)".into(),
        ("village", "buildings") => "Village buildings".into(),
        ("village", "props") => "Village props".into(),
        (_, "npcs") => "NPCs".into(),
        (_, g) => {
            let mut c = g.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
        }
    }
}

/// Lines that report a failure: FAIL results, errors and warnings, and each Python traceback
/// through its final exception line.
fn failure_lines(log: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_tb = false;
    for l in log {
        if l.starts_with("Traceback (most recent call last)") {
            in_tb = true;
        }
        let err = (l.contains("error") || l.contains("Error")) && !l.contains("NoError");
        let hit = in_tb || l.contains("FAIL") || err || l.starts_with("warning");
        if hit && !l.starts_with("== ") {
            out.push(l.clone());
        }
        // A traceback ends at its first unindented line after the header (the exception).
        if in_tb && !l.starts_with(' ') && !l.starts_with("Traceback") {
            in_tb = false;
        }
    }
    out
}

fn fmt_secs(s: f64) -> String {
    if s < 60.0 {
        format!("{s:.0} s")
    } else {
        format!("{}:{:02}", (s / 60.0) as u64, (s as u64) % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::failure_lines;

    #[test]
    fn failure_lines_keeps_failures_and_tracebacks_only() {
        let log: Vec<String> = [
            "== [catalog] python catalog.py ==",
            "wolf      monsters  base M  tris 1  OK",
            "elf_wizard  heroes  FAIL thin walls: 5.2% below 1.0 mm",
            "ogre: PASS {\"status\": \"NoError\"}",
            "Traceback (most recent call last):",
            "  File \"x.py\", line 1, in <module>",
            "TypeError: _sack() got an unexpected keyword argument 'r'",
            "  cottage: 3.1 s",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            failure_lines(&log),
            vec![
                "elf_wizard  heroes  FAIL thin walls: 5.2% below 1.0 mm",
                "Traceback (most recent call last):",
                "  File \"x.py\", line 1, in <module>",
                "TypeError: _sack() got an unexpected keyword argument 'r'",
            ]
        );
    }
}
