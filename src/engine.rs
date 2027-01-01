//! Creates 3D files and battle maps and reports progress.
//!
//! Models written in Rust are built by this program itself, in a second process (`--dnd-model export`,
//! `dnd-models/src/finish.rs`), so that a build can be stopped and cannot take the window down with it. The others, and
//! all battle maps, come from the Python sources packed into the index file.
//!
//! Finding or creating a Python environment follows `dnd-minis/stl-export`, and
//! shares its environment folder, so one set-up serves both programs.
//!
//! The Python programs write to fixed paths next to their source. Each worker
//! gets a private copy of the sources, unpacked from the index into a temporary
//! folder if an item needs them, builds one item at a time there, and moves the
//! result to the output folder as soon as it is ready. Rust models take the same way.

use crate::figtags::{self, Record};
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PY_DEPS: [&str; 10] = [
    "manifold3d>=4", "trimesh", "numpy", "scipy", "scikit-image", "pillow",
    // dnd-maps (battle-map PDFs)
    "reportlab", "pikepdf", "pyyaml", "shapely",
];
/// Import names matching PY_DEPS.
const PY_MODULES: [&str; 10] = ["manifold3d", "trimesh", "numpy", "scipy", "skimage", "PIL", "reportlab", "pikepdf", "yaml", "shapely"];

/// Draws PDFs for the map window (pdf_pages.py). Maps are built without it.
const VIEW_DEP: &str = "pypdfium2";

/// PY_DEPS[..CORE_DEPS] (and the same PY_MODULES) build the figures; the rest only the maps.
const CORE_DEPS: usize = 6;

/// The missing modules that stop a job: map packages count only when maps are selected.
fn blocking_missing(missing: &[String], maps: bool) -> Vec<String> {
    missing.iter().filter(|m| maps || !PY_MODULES[CORE_DEPS..].contains(&m.as_str())).cloned().collect()
}

/// The sources engrave labels with `ImageFont.truetype("DejaVuSans-Bold.ttf")`, a bare name that only
/// resolves on Linux. The fonts are copied into the current directory of the programs, where Pillow looks first.
const FONTS: [&str; 2] = ["DejaVuSans.ttf", "DejaVuSans-Bold.ttf"];

/// The shared virtual environment, created by `setup_managed_python`:
/// macOS `~/Library/Application Support/stl-export/python`, Windows `%LOCALAPPDATA%\stl-export\python`,
/// elsewhere `$XDG_DATA_HOME/stl-export/python` (default `~/.local/share`).
pub fn managed_env_dir() -> PathBuf {
    let base = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Local"))
    } else if cfg!(target_os = "macos") {
        home().join("Library").join("Application Support")
    } else {
        env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local").join("share"))
    };
    base.join("stl-export").join("python")
}

pub fn managed_python() -> PathBuf {
    let d = managed_env_dir();
    if cfg!(windows) { d.join("Scripts").join("python.exe") } else { d.join("bin").join("python") }
}

/// Python (major, minor) of an interpreter, if it runs and can create virtual environments.
fn python_version(python: &str) -> Option<(u32, u32)> {
    let out = quiet(Command::new(python).args(["-c", "import sys, venv; print(*sys.version_info[:2])"]))
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut it = text.split_whitespace().map(|x| x.parse::<u32>().ok());
    Some((it.next()??, it.next()??))
}

/// Create (or repair) the tool's own virtual environment and install the required packages
/// into it, so no interpreter has to be chosen or prepared by hand. Uses the newest
/// Python 3.9+ found on the machine as the base. Returns the environment's interpreter.
pub fn setup_managed_python(log: &(dyn Fn(&str) + Sync), cancel: &AtomicBool) -> Result<String, String> {
    let dir = managed_env_dir();
    let py = managed_python();
    let py_s = py.to_string_lossy().into_owned();
    if py.is_file() {
        if let Ok((_, missing)) = check_python(&py_s) {
            if missing.is_empty() {
                log(&format!("Python environment ready: {py_s}"));
                return Ok(py_s);
            }
        }
    }
    let fail = |what: &str| if cancel.load(Ordering::Relaxed) { "cancelled".to_string() } else { what.to_string() };

    if !py.is_file() || python_version(&py_s).is_none() {
        let managed = py_s.clone();
        let base = python_candidates()
            .into_iter()
            .filter(|c| *c != managed)
            .filter_map(|c| python_version(&c).map(|v| (v, c)))
            .filter(|(v, _)| *v >= (3, 9))
            // Prefer a standalone install over a project's conda environment, which may be deleted.
            .max_by_key(|(v, c)| (!c.contains("/envs/") && !c.contains("\\envs\\"), *v))
            .map(|(_, c)| c)
            .ok_or_else(|| {
                "No Python 3.9 or newer was found on this computer. Install Python from https://www.python.org/downloads/ and try again."
                    .to_string()
            })?;
        log(&format!("== creating Python environment ==\nbase   : {base}\nfolder : {}", dir.display()));
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|e| format!("could not remove {}: {e}", dir.display()))?;
        }
        if let Some(parent) = dir.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("could not create {}: {e}", parent.display()))?;
        }
        let mut cmd = Command::new(&base);
        cmd.args(["-m", "venv"]).arg(&dir);
        if run_cmd(cmd, log, cancel)? != Some(0) {
            return Err(fail("creating the Python environment failed; see the log"));
        }
    }

    log("\n== updating pip ==");
    let mut cmd = Command::new(&py);
    cmd.args(["-m", "pip", "install", "--disable-pip-version-check", "--upgrade", "pip"]);
    if run_cmd(cmd, log, cancel)? != Some(0) {
        return Err(fail("updating pip failed; see the log"));
    }
    // --prefer-binary: take the newest release with a prebuilt wheel for this machine instead of
    // compiling a newer one from source (pikepdf has no Intel-Mac wheel for its latest release).
    let pip = |deps: &[&str]| {
        let mut cmd = Command::new(&py);
        cmd.args(["-m", "pip", "install", "--disable-pip-version-check", "--prefer-binary"]).args(deps);
        run_cmd(cmd, log, cancel).map(|code| code == Some(0))
    };
    log("\n== installing packages (a few minutes the first time) ==");
    if !pip(&PY_DEPS[..CORE_DEPS])? {
        return Err(fail("installing the Python packages failed; see the log"));
    }
    log("\n== installing battle-map packages ==");
    if !pip(&PY_DEPS[CORE_DEPS..])? {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        log("warning: the battle-map packages could not be installed; figures still export, maps will not.");
    }
    if !pip(&[VIEW_DEP])? && !cancel.load(Ordering::Relaxed) {
        log("warning: pypdfium2 could not be installed; the map window needs it, or pdftoppm, to show maps in full detail.");
    }
    let (_, missing) = check_python(&py_s)?;
    let blocking = blocking_missing(&missing, false);
    if !blocking.is_empty() {
        return Err(format!("still missing after install: {}", blocking.join(" ")));
    }
    log(&format!("\nPython environment ready: {py_s}"));
    Ok(py_s)
}

pub fn home() -> PathBuf {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default()
}

/// Interpreters worth offering: env/default names plus common install locations that exist.
/// Apps started from Finder get a minimal PATH, so absolute paths matter.
pub fn python_candidates() -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    if let Ok(p) = env::var("STL_EXPORT_PYTHON") {
        c.push(p);
    }
    let managed = managed_python();
    if managed.is_file() {
        c.push(managed.to_string_lossy().into_owned());
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    let h = home();
    if cfg!(windows) {
        c.extend(["python".into(), "py".into()]);
        if let Some(local) = env::var_os("LOCALAPPDATA") {
            paths.extend(glob_dirs(&PathBuf::from(local).join("Programs").join("Python"), "python.exe"));
        }
        for base in ["miniconda3", "anaconda3", "miniforge3"] {
            let b = h.join(base);
            paths.push(b.join("python.exe"));
            paths.extend(glob_dirs(&b.join("envs"), "python.exe"));
        }
    } else {
        c.extend(["python3".into(), "python".into()]);
        for base in [
            h.join("miniconda3"), h.join("anaconda3"), h.join("miniforge3"), h.join("mambaforge"),
            "/opt/miniconda3".into(), "/opt/anaconda3".into(), "/opt/homebrew/Caskroom/miniconda/base".into(),
        ] {
            paths.push(base.join("bin/python"));
            paths.extend(glob_dirs(&base.join("envs"), "bin/python"));
        }
        paths.extend(glob_dirs(&h.join(".pyenv/versions"), "bin/python"));
        paths.extend(["/opt/homebrew/bin/python3", "/usr/local/bin/python3", "/usr/bin/python3"].map(PathBuf::from));
    }
    for p in paths {
        if p.is_file() {
            c.push(p.to_string_lossy().into_owned());
        }
    }
    let mut seen = std::collections::HashSet::new();
    c.retain(|x| seen.insert(x.clone()));
    c
}

/// `dir/*/<rel>` for every subdirectory of `dir`.
fn glob_dirs(dir: &Path, rel: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map(|it| it.flatten().map(|e| e.path().join(rel)).collect())
        .unwrap_or_default();
    v.sort();
    v
}

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flash from the GUI
    }
    cmd
}

/// Which required modules the interpreter is missing (an old manifold3d counts as missing:
/// the detailed models need 4.x). Ok((sys.executable, missing)).
pub fn check_python(python: &str) -> Result<(String, Vec<String>), String> {
    let mods = PY_MODULES.map(|m| format!("'{m}'")).join(",");
    let code = format!(
        "import sys, importlib.util\n\
         print(sys.executable)\n\
         print('%d.%d' % sys.version_info[:2])\n\
         missing = [m for m in ({mods},) if importlib.util.find_spec(m) is None]\n\
         if 'manifold3d' not in missing:\n\
         \x20   try:\n\
         \x20       from importlib.metadata import version\n\
         \x20       if int(version('manifold3d').split('.')[0]) < 4: missing.append('manifold3d>=4')\n\
         \x20   except Exception: pass\n\
         print(' '.join(missing))"
    );
    let out = quiet(Command::new(python).args(["-c", &code]))
        .output()
        .map_err(|e| format!("could not start {python}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{python} failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines();
    let exe = lines.next().unwrap_or(python).trim().to_string();
    let ver = lines.next().unwrap_or("").trim().to_string();
    let minor = ver.strip_prefix("3.").and_then(|m| m.parse::<u32>().ok());
    if minor.map_or(true, |m| m < 9) {
        return Err(format!("{exe} is Python {ver}; manifold3d 4 needs Python 3.9 or newer"));
    }
    let missing = lines.next().unwrap_or("").split_whitespace().map(String::from).collect();
    Ok((exe, missing))
}

/// The interpreter to use: `$MESH_VIEWER_PYTHON` / `$STL_EXPORT_PYTHON`, the shared environment,
/// or the first one found that has the packages. Err explains what is missing.
pub fn find_python(maps: bool) -> Result<String, String> {
    if let Some(p) = env::var_os("MESH_VIEWER_PYTHON").or_else(|| env::var_os("STL_EXPORT_PYTHON")) {
        let p = p.to_string_lossy().into_owned();
        let (exe, missing) = check_python(&p)?;
        let missing = blocking_missing(&missing, maps);
        return if missing.is_empty() { Ok(p) } else { Err(format!("{exe} is missing: {}", missing.join(" "))) };
    }
    for p in python_candidates() {
        if let Ok((_, missing)) = check_python(&p) {
            if blocking_missing(&missing, maps).is_empty() {
                return Ok(p);
            }
        }
    }
    Err("no Python with the 3D packages was found".into())
}

#[derive(Clone, Debug)]
pub struct Task {
    pub item_id: String,
    /// catalog | detail | heroes | village | maps
    pub script: String,
    pub key: String,
    pub name: String,
    /// Key of the Rust model (`Item::model`). None: a Python program builds the item.
    pub model: Option<String>,
    /// Stats besides the hit points to engrave under the base if it has room, most important first: "AC 13".
    pub stats: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Job {
    /// The index file (`catalog.sqlite`), which holds the sources.
    pub index: PathBuf,
    pub out: PathBuf,
    /// false: quick, coarse meshes.
    pub print_quality: bool,
    /// Thicken thin parts to at least 1.0 mm for filament printers.
    pub fdm: bool,
    /// Engrave the hit points under the base of figures that have them.
    pub hit_points: bool,
    /// Items built at the same time.
    pub workers: usize,
    pub tasks: Vec<Task>,
}

/// Exit code of the build programs for `Outcome::Flagged`: also CHECKS_FAILED in dnd-minis/src/detailkit/config.py.
const CHECKS_FAILED: i32 = dnd_models::finish::CHECKS_FAILED;

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Built,
    /// Files were written, but the program's own printability check did not pass.
    Flagged,
    Failed(String),
}

pub enum Event {
    Log(String),
    Started(usize),
    Done(usize, Outcome, Vec<PathBuf>),
    /// The last event. Err: the job could not run or was cancelled.
    Finished(Result<(), String>),
}

/// Runs on its own threads; dropping the handle cancels the job.
pub struct Running {
    pub events: Receiver<Event>,
    pub cancel: Arc<AtomicBool>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub fn start_export(job: Job) -> Running {
    spawn(move |tx, cancel| {
        let mut python = None;
        if job.tasks.iter().any(|t| t.model.is_none()) {
            let found = find_python(job.tasks.iter().any(|t| t.script == "maps"))?;
            let _ = tx.send(Event::Log(format!("python: {found}")));
            python = Some(found);
        }
        export(&job, python.as_deref(), tx, cancel)
    })
}

/// Builds a battle map and draws every page of its PDFs as a picture, `maps/00-Map.jpg` and so on, in the output folder.
pub fn start_map_pages(job: Job) -> Running {
    spawn(move |tx, cancel| {
        let python = find_python(true)?;
        export(&job, Some(&python), tx, cancel)?;
        let folder = job.out.join("maps");
        if !folder.is_dir() {
            return Ok(()); // the build failed and said why
        }
        let mut cmd = Command::new(&python);
        cmd.args(["-u", "-c", include_str!("pdf_pages.py")]).arg(folder);
        match run_logged(cmd, tx, cancel)? {
            (Some(0), _) => Ok(()),
            (_, last) => Err(if last.is_empty() { "the pages could not be drawn".into() } else { last }),
        }
    })
}

/// Creates the shared Python environment (needs an internet connection).
pub fn start_python_setup() -> Running {
    spawn(|tx, cancel| {
        let tx = Mutex::new(tx.clone());
        let log = move |s: &str| {
            let _ = tx.lock().unwrap().send(Event::Log(s.to_string()));
        };
        setup_managed_python(&log, cancel).map(|_| ())
    })
}

fn spawn(f: impl FnOnce(&Sender<Event>, &AtomicBool) -> Result<(), String> + Send + 'static) -> Running {
    let (tx, events) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    std::thread::spawn(move || {
        let result = f(&tx, &flag);
        let _ = tx.send(Event::Finished(result));
    });
    Running { events, cancel }
}

fn export(job: &Job, python: Option<&str>, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<(), String> {
    fs::create_dir_all(&job.out).map_err(|e| format!("cannot create {}: {e}", job.out.display()))?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let work = env::temp_dir().join(format!("mesh-viewer-export-{}-{stamp}", std::process::id()));
    let sources = match python {
        None => Vec::new(),
        Some(_) => crate::catalog::open_index(&job.index)
            .and_then(|db| crate::catalog::read_files(&db, "source"))
            .map_err(|e| format!("could not read the sources from {}: {e:#}", job.index.display()))?,
    };
    let queue: Mutex<VecDeque<usize>> = Mutex::new((0..job.tasks.len()).collect());
    let workers = job.workers.clamp(1, 16).min(job.tasks.len().max(1));

    let result = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let (tx, queue, dir, sources) = (tx.clone(), &queue, work.join(w.to_string()), &sources);
                s.spawn(move || -> Result<(), String> {
                    stage(sources, &dir).map_err(|e| format!("could not unpack the sources to {}: {e}", dir.display()))?;
                    while !cancel.load(Ordering::Relaxed) {
                        let Some(i) = queue.lock().unwrap().pop_front() else { break };
                        let _ = tx.send(Event::Started(i));
                        let (outcome, files) = build(job, &job.tasks[i], python, &dir, &tx, cancel);
                        if !cancel.load(Ordering::Relaxed) {
                            let _ = tx.send(Event::Done(i, outcome, files));
                        }
                    }
                    Ok(())
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("a worker stopped unexpectedly".into())))
            .collect::<Result<(), String>>()
    });

    if result.is_ok() && !cancel.load(Ordering::Relaxed) && job.tasks.iter().any(|t| t.script != "maps") {
        let index = crate::catalog::open_index(&job.index).and_then(|db| figtags::write_index(&db, &job.out));
        let _ = tx.send(Event::Log(match index {
            Ok((n, untagged)) => format!("indexed {n} tagged STL(s); {untagged} STL(s) without tags"),
            Err(e) => format!("could not write the table of figures: {e:#}"),
        }));
    }
    if let Err(e) = fs::remove_dir_all(&work) {
        let _ = tx.send(Event::Log(format!("could not remove {}: {e}", work.display())));
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    result
}

/// Private copy of everything the programs read: the packed sources, each at its path.
fn stage(sources: &[(String, Vec<u8>)], dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    if sources.is_empty() {
        return Ok(()); // only Rust models
    }
    for (rel, data) in sources {
        // Paths come from the index: refuse anything that would leave the work folder.
        let rel = Path::new(rel);
        if rel.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("bad path in the index: {}", rel.display())));
        }
        let dest = dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, data)?;
    }
    for font in FONTS {
        fs::copy(dir.join("dnd-minis/stl-export/fonts").join(font), dir.join("dnd-minis/src").join(font))?;
    }
    Ok(())
}

/// Runs the Python program of an item in its copy of the sources.
fn python_command(job: &Job, t: &Task, python: &str, dir: &Path) -> Result<Command, String> {
    let mut cmd = Command::new(python);
    // Python files the user imported may call back for a Rust model.
    if let Some(exe) = models_program() {
        cmd.env("DND_MODELS", exe);
    }
    cmd.args(task_args(job, t)?).current_dir(dir.join(if t.script == "maps" { "dnd-maps/src" } else { "dnd-minis/src" }));
    Ok(cmd)
}

/// This program (main.rs). Under `cargo test` it is the test harness, which builds no models, so DND_MODELS names it.
fn models_program() -> Option<PathBuf> {
    if cfg!(test) { Some(env::var_os("DND_MODELS").map_or("no-program".into(), PathBuf::from)) } else { env::current_exe().ok() }
}

/// Runs this program for a Rust model. The files go where the Python programs would put them.
fn model_command(job: &Job, t: &Task, model: &str, rec: &Record, dir: &Path) -> Result<Command, String> {
    let exe = models_program().ok_or("this program could not find its own file")?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(dir).args(["--dnd-model", "export", model, "--name", &rec.name, "--out"]).arg(dir.join(model_folder(job, rec)));
    if !job.print_quality {
        cmd.arg("--draft");
    }
    if job.fdm {
        cmd.arg("--fdm");
    }
    // the drafts of baseline figures have a folder of their own
    let draft = !job.print_quality;
    let suffix = match rec.script.as_str() {
        "catalog" if draft => String::new(),
        _ => format!("{}{}", if job.fdm { "_fdm" } else { "" }, if draft { "_draft" } else { "" }),
    };
    cmd.args(["--suffix", &suffix]);
    match rec.script.as_str() {
        "village" => {
            let (w, h) = rec.grid.ok_or_else(|| format!("the index has no size for {}", t.name))?;
            cmd.args(["--grid", &format!("{w}x{h}")]);
            if rec.kind == "prop" {
                cmd.arg("--prop");
            }
        }
        // the base of a hero follows from its race
        "heroes" => {}
        _ => {
            let (base, size) = rec.base_mm.zip(rec.size.as_ref()).ok_or_else(|| format!("the index has no base for {}", t.name))?;
            cmd.args(["--base", &base.to_string(), "--size", size, "--header", &rec.header(quality(job), job.fdm)]);
            if !job.hit_points {
                cmd.arg("--no-hp");
            }
            t.stats.iter().for_each(|s| { cmd.args(["--stat", s]); });
        }
    }
    Ok(cmd)
}

/// Folder of an item's files below the copy of the sources, which need not be there.
fn model_folder(job: &Job, rec: &Record) -> String {
    match rec.script.as_str() {
        "catalog" => {
            let top = if job.print_quality { "stl" } else { "stl_draft" };
            let group = match rec.kind.as_str() {
                "hero" => "heroes",
                "npc" => "npcs",
                _ => "monsters",
            };
            format!("dnd-minis/{top}/{group}")
        }
        "heroes" => {
            let race = dnd_models::heroes::find(&rec.key).map_or("other", |(race, _)| race.key);
            format!("dnd-minis/stl/heroes_rc/{race}")
        }
        script => format!("dnd-minis/stl/{script}"),
    }
}

fn quality(job: &Job) -> &'static str {
    if job.print_quality { "print" } else { "draft" }
}

fn task_args(job: &Job, t: &Task) -> Result<Vec<String>, String> {
    let program = match t.script.as_str() {
        "catalog" => "catalog.py",
        "detail" => "build_detail.py",
        "heroes" => "build_heroes.py",
        "village" => "build_village.py",
        "maps" => return Ok(vec!["-u".into(), "build_maps.py".into(), t.key.clone()]),
        other => return Err(format!("no program builds \"{other}\" items")),
    };
    let mut a: Vec<String> = ["-u", program, "--quality", quality(job)].map(String::from).into();
    if job.fdm {
        a.push("--fdm".into());
    }
    if t.script != "catalog" {
        a.push("--no-render".into());
    }
    if t.script == "heroes" {
        a.push("--keep-stl".into());
    }
    if matches!(t.script.as_str(), "catalog" | "detail") {
        if !job.hit_points {
            a.push("--no-hp".into());
        }
        a.extend(t.stats.iter().map(|s| format!("--stat={s}")));
    }
    a.push(t.key.clone());
    Ok(a)
}

fn build(
    job: &Job,
    t: &Task,
    python: Option<&str>,
    dir: &Path,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> (Outcome, Vec<PathBuf>) {
    let mut record = None;
    let cmd = match (&t.model, python) {
        (Some(model), _) => crate::catalog::open_index(&job.index)
            .and_then(|db| figtags::record(&db, &t.item_id))
            .map_err(|e| format!("{e:#}"))
            .and_then(|rec| model_command(job, t, model, record.insert(rec), dir)),
        (None, Some(python)) => python_command(job, t, python, dir),
        (None, None) => Err("this item needs Python".into()),
    };
    let cmd = match cmd {
        Ok(c) => c,
        Err(e) => return (Outcome::Failed(e), Vec::new()),
    };
    run_build(job, t, cmd, record, dir, tx, cancel)
}

/// Runs the program that builds an item and moves its files to the output folder. `record`: of a Rust model.
fn run_build(
    job: &Job,
    t: &Task,
    cmd: Command,
    record: Option<Record>,
    dir: &Path,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> (Outcome, Vec<PathBuf>) {
    let maps = t.script == "maps";
    let _ = tx.send(Event::Log(format!("== {}: {} {}{}", t.name, t.key, quality(job), if job.fdm { ", FDM" } else { "" })));
    let begun = Instant::now();
    let (code, last_line) = match run_logged(cmd, tx, cancel) {
        Ok(r) => r,
        Err(e) => return (Outcome::Failed(e), Vec::new()),
    };
    // A stopped program leaves incomplete files: they must not replace an earlier export.
    if cancel.load(Ordering::Relaxed) {
        return (Outcome::Failed("cancelled".into()), Vec::new());
    }

    // One item was built in this copy, so everything found belongs to it.
    let places: &[(&str, &str)] = if maps {
        &[("dnd-maps/pdf", "maps")]
    } else {
        &[("dnd-minis/stl", ""), ("dnd-minis/stl_draft", "draft")]
    };
    if !matches!(code, Some(0 | CHECKS_FAILED)) {
        // The program stopped part way: its files are not a complete item, must not replace an earlier export, and must
        // not be taken for files of the next item.
        for (from, _) in places {
            let from = dir.join(from);
            if let Err(e) = if from.exists() { fs::remove_dir_all(&from) } else { Ok(()) } {
                let _ = tx.send(Event::Log(format!("could not remove {}: {e}", from.display())));
            }
        }
        let why = if last_line.is_empty() { "the build program stopped".into() } else { last_line };
        return (Outcome::Failed(why), Vec::new());
    }
    if let Some(rec) = record.filter(Record::tagged) {
        if let Err(e) = tag_files(&dir.join(model_folder(job, &rec)), &rec, job, code == Some(0)) {
            let _ = tx.send(Event::Log(format!("could not write the tags of {}: {e:#}", t.name)));
        }
    }
    let mut files = Vec::new();
    for (from, to) in places {
        let from = dir.join(from);
        if from.is_dir() {
            if let Err(e) = move_tree(&from, &job.out.join(to), &mut files) {
                return (Outcome::Failed(format!("could not write to {}: {e}", job.out.display())), files);
            }
        }
    }
    files.retain(|f| !f.to_string_lossy().ends_with(".tags.json"));
    files.sort();
    let _ = tx.send(Event::Log(format!("== {}: {} file(s) in {:.1} s", t.name, files.len(), begun.elapsed().as_secs_f32())));
    match (files.is_empty(), code) {
        (true, _) => (Outcome::Failed(if last_line.is_empty() { "no file was written".into() } else { last_line }), files),
        (false, Some(0)) => (Outcome::Built, files),
        (false, _) => (Outcome::Flagged, files),
    }
}

fn tag_files(dir: &Path, rec: &Record, job: &Job, passed: bool) -> anyhow::Result<()> {
    for e in fs::read_dir(dir)? {
        let path = e?.path();
        if path.extension().is_some_and(|x| x == "stl") {
            rec.write_tags(&path, quality(job), job.fdm, passed)?;
        }
    }
    Ok(())
}

/// Moves every file below `from` to the same place below `to`, replacing older exports.
fn move_tree(from: &Path, to: &Path, moved: &mut Vec<PathBuf>) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let (p, dest) = (e.path(), to.join(e.file_name()));
        if e.file_type()?.is_dir() {
            move_tree(&p, &dest, moved)?;
        } else {
            copy_whole(&p, &dest)?; // not rename: the output folder is often on another disk
            fs::remove_file(&p)?;
            moved.push(dest);
        }
    }
    Ok(())
}

/// Copies a file by way of a temporary name next to `dest`, so that a copy that fails leaves an older `dest` as it was.
fn copy_whole(from: &Path, dest: &Path) -> io::Result<()> {
    static COPIES: AtomicUsize = AtomicUsize::new(0);
    let n = COPIES.fetch_add(1, Ordering::Relaxed);
    let part = dest.with_file_name(format!(".mesh-viewer-{}-{n}.part", std::process::id()));
    let result = fs::copy(from, &part).and_then(|_| fs::rename(&part, dest));
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

/// Runs a program, passing its output on. Returns (exit code as in `run_cmd`, last line printed).
fn run_logged(cmd: Command, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<(Option<i32>, String), String> {
    let state = Mutex::new((tx.clone(), String::new()));
    let code = run_cmd(
        cmd,
        &|line: &str| {
            let mut st = state.lock().unwrap();
            let _ = st.0.send(Event::Log(line.to_string()));
            if !line.trim().is_empty() {
                st.1 = line.trim().to_string();
            }
        },
        cancel,
    )?;
    Ok((code, state.into_inner().unwrap().1))
}

fn pump(r: impl Read, log: &(dyn Fn(&str) + Sync)) {
    let mut r = BufReader::new(r);
    let mut buf = Vec::new();
    while matches!(r.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
        let s = String::from_utf8_lossy(&buf);
        log(s.trim_end_matches(['\r', '\n']));
        buf.clear();
    }
}

/// Stop the child and anything it started (catalog.py --jobs N uses a process pool).
fn kill_tree(child: &mut std::process::Child) {
    #[cfg(unix)]
    // SAFETY: plain system call. Not the `kill` program: procps 4.0.4 ignores a group id without an error.
    unsafe {
        libc::killpg(child.id() as libc::pid_t, libc::SIGTERM);
    }
    #[cfg(windows)]
    let _ = quiet(Command::new("taskkill").args(["/T", "/F", "/PID", &child.id().to_string()])).status();
    let _ = child.kill();
}

/// Run `cmd`. Ok(exit code), or Ok(None) if it was cancelled or ended by a signal.
/// Each stdout/stderr line goes to `log`.
fn run_cmd(mut cmd: Command, log: &(dyn Fn(&str) + Sync), cancel: &AtomicBool) -> Result<Option<i32>, String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).env("PYTHONUNBUFFERED", "1");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0); // so kill_tree can signal the whole group
    }
    quiet(&mut cmd);
    let prog = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd.spawn().map_err(|e| format!("could not start {prog}: {e}"))?;
    let (out, err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    std::thread::scope(|s| {
        s.spawn(|| pump(out, log));
        s.spawn(|| pump(err, log));
        let mut killed = false;
        loop {
            if !killed && cancel.load(Ordering::Relaxed) {
                kill_tree(&mut child);
                killed = true;
            }
            match child.try_wait() {
                Ok(Some(st)) => return Ok(st.code().filter(|_| !killed)),
                Ok(None) => std::thread::sleep(Duration::from_millis(100)),
                Err(e) => return Err(format!("waiting for {prog} failed: {e}")),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(script: &str, key: &str) -> Task {
        Task { item_id: format!("{script}:{key}"), script: script.into(), key: key.into(), name: key.into(), model: None, stats: Vec::new() }
    }

    fn run(tasks: Vec<Task>, name: &str) -> (PathBuf, Vec<(usize, Outcome, Vec<PathBuf>)>, Result<(), String>) {
        let out = env::temp_dir().join(format!("mesh_viewer_export_test_{}_{name}", std::process::id()));
        let index = Path::new(env!("CARGO_MANIFEST_DIR")).join("dnd").join(crate::catalog::INDEX_FILE);
        let job = Job { index, out: out.clone(), print_quality: false, fdm: false, hit_points: true, workers: 3, tasks };
        let running = start_export(job);
        let mut done = Vec::new();
        loop {
            match running.events.recv().unwrap() {
                Event::Log(l) => println!("{l}"),
                Event::Started(_) => {}
                Event::Done(i, o, f) => done.push((i, o, f)),
                Event::Finished(r) => {
                    done.sort_by_key(|d| d.0);
                    return (out, done, r);
                }
            }
        }
    }

    #[test]
    fn stats_go_to_figures_only() {
        let mut job = Job {
            index: PathBuf::new(), out: PathBuf::new(), print_quality: true, fdm: false, hit_points: false, workers: 1, tasks: Vec::new(),
        };
        let mut t = task("detail", "wolf");
        t.stats = vec!["AC 13".into(), "CR 1/4".into()];
        assert_eq!(task_args(&job, &t).unwrap()[4..], ["--no-render", "--no-hp", "--stat=AC 13", "--stat=CR 1/4", "wolf"]);
        t.script = "village".into();
        assert_eq!(task_args(&job, &t).unwrap()[4..], ["--no-render", "wolf"]);
        job.hit_points = true;
        t.script = "catalog".into();
        assert_eq!(task_args(&job, &t).unwrap()[4..], ["--stat=AC 13", "--stat=CR 1/4", "wolf"]);
    }

    fn model(script: &str, key: &str) -> Task {
        Task { model: Some(crate::figures::model_key(script, key)), ..task(script, key) }
    }

    /// Needs the built program, and no Python:
    /// cargo build --release && DND_MODELS=$PWD/target/release/mesh_viewer cargo test --release builds_models -- --ignored
    #[test]
    #[ignore]
    fn builds_models_without_python() {
        let tasks = vec![
            model("detail", "wolf"),
            model("heroes", "elf_wizard"),
            model("village", "jp_gate"),
            model("catalog", "lamplighter"),
            model("detail", "no_such_figure"),
        ];
        let (out, done, result) = run(tasks, "models");
        result.unwrap();
        assert_eq!(done.len(), 5);
        for (i, outcome, files) in &done[..4] {
            assert_eq!(*outcome, Outcome::Built, "task {i}");
            assert!(!files.is_empty() && files.iter().all(|f| f.is_file()));
        }
        assert!(matches!(done[4].1, Outcome::Failed(_)), "{:?}", done[4].1);
        for name in ["detail/wolf_draft.stl", "detail/wolf_draft.tags.json", "heroes_rc/elf/elf_wizard_draft.stl", "draft/npcs/lamplighter.stl", "figures_index.csv"] {
            assert!(out.join(name).is_file(), "{name}");
        }
        crate::loader::load_scene(&out.join("detail/wolf_draft.stl")).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    /// Needs Python with the packages for the maps, and the built program (above).
    #[test]
    #[ignore]
    fn builds_a_map() {
        let (out, done, result) = run(vec![task("maps", "river_ford")], "map");
        result.unwrap();
        assert_eq!(done[0].1, Outcome::Built);
        assert!(!done[0].2.is_empty());
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn rust_models_get_what_the_index_knows() {
        let index = Path::new(env!("CARGO_MANIFEST_DIR")).join("dnd").join(crate::catalog::INDEX_FILE);
        let db = crate::catalog::open_index(&index).unwrap();
        let mut job = Job {
            index, out: PathBuf::new(), print_quality: true, fdm: true, hit_points: false, workers: 1, tasks: Vec::new(),
        };
        let args = |job: &Job, mut t: Task| -> Vec<String> {
            t.stats = vec!["AC 13".into()];
            let rec = figtags::record(&db, &t.item_id).unwrap();
            let cmd = model_command(job, &t, t.model.as_ref().unwrap(), &rec, Path::new("/w")).unwrap();
            let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().replace('\\', "/")).collect();
            assert_eq!(args[..2], ["--dnd-model", "export"]);
            args[2..].to_vec()
        };
        assert_eq!(
            args(&job, model("detail", "wolf")),
            [
                "wolf", "--name", "Wolf", "--out", "/w/dnd-minis/stl/detail", "--fdm", "--suffix", "_fdm", "--base", "25", "--size", "M",
                "--header", "dnd-minis detail:wolf q=print fdm wolf/animal M", "--no-hp", "--stat", "AC 13",
            ]
        );
        (job.print_quality, job.fdm) = (false, false);
        assert_eq!(
            args(&job, model("heroes", "half_elf_wizard")),
            ["hero-half_elf_wizard", "--name", "Half-Elf Wizard", "--out", "/w/dnd-minis/stl/heroes_rc/half_elf", "--draft", "--suffix", "_draft"]
        );
        assert_eq!(
            args(&job, model("village", "jp_gate"))[4..],
            ["/w/dnd-minis/stl/village", "--draft", "--suffix", "_draft", "--grid", &{
                let (w, h) = figtags::record(&db, "village:jp_gate").unwrap().grid.unwrap();
                format!("{w}x{h}")
            }]
        );
        assert!(args(&job, model("village", "barrels")).contains(&"--prop".to_string()));
        let lamps = args(&job, model("catalog", "lamplighter"));
        assert_eq!((&lamps[0][..], &lamps[4][..], &lamps[7][..]), ("catalog-lamplighter", "/w/dnd-minis/stl_draft/npcs", ""));
    }

    /// A shell script in place of this program: the files arrive in the export folder with their tags, and nobody looks
    /// for Python.
    #[cfg(unix)]
    #[test]
    fn rust_models_need_no_python() {
        use std::os::unix::fs::PermissionsExt;
        let root = env::temp_dir().join(format!("mesh_viewer_export_test_{}_native", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (work, out) = (root.join("work"), root.join("out"));
        fs::create_dir_all(&work).unwrap();
        let program = root.join("program");
        // the folder is the argument after --out; 84 bytes are an STL file without triangles
        let script = "#!/bin/sh\nwhile [ \"$1\" != --out ]; do shift; done\nmkdir -p \"$2\"; head -c 84 /dev/zero > \"$2/wolf.stl\"\necho 'wolf: FAIL'; exit 3\n";
        fs::write(&program, script).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let job = Job {
            index: Path::new(env!("CARGO_MANIFEST_DIR")).join("dnd").join(crate::catalog::INDEX_FILE),
            out: out.clone(), print_quality: true, fdm: false, hit_points: true, workers: 1, tasks: Vec::new(),
        };
        let rec = figtags::record(&crate::catalog::open_index(&job.index).unwrap(), "detail:wolf").unwrap();
        let built = model_command(&job, &model("detail", "wolf"), "wolf", &rec, &work).unwrap();
        let mut cmd = Command::new(&program);
        cmd.args(built.get_args());
        let (tx, _rx) = channel();
        let (outcome, files) = run_build(&job, &task("detail", "wolf"), cmd, Some(rec), &work, &tx, &AtomicBool::new(false));
        assert_eq!((outcome, files), (Outcome::Flagged, vec![out.join("detail/wolf.stl")]));
        assert!(fs::read_to_string(out.join("detail/wolf.tags.json")).unwrap().contains("\"passed_validation\": false"));
        let (outcome, _) = build(&job, &task("maps", "river_ford"), None, &work, &tx, &AtomicBool::new(false));
        assert_eq!(outcome, Outcome::Failed("this item needs Python".into()));
        fs::remove_dir_all(root).unwrap();
    }

    /// Runs `script` in place of build_detail.py over an older export, and cancels at its first line if asked to.
    /// Returns the outcome and the names and contents in the output folder.
    #[cfg(unix)]
    fn build_over_old(name: &str, script: &str, cancel_it: bool) -> (Outcome, Vec<(String, String)>) {
        let root = env::temp_dir().join(format!("mesh_viewer_export_test_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (out, work) = (root.join("out"), root.join("work"));
        fs::create_dir_all(out.join("detail")).unwrap();
        fs::create_dir_all(work.join("dnd-minis/src")).unwrap();
        fs::write(out.join("detail/wolf.stl"), "OLD").unwrap();
        fs::write(work.join("dnd-minis/src/build_detail.py"), script).unwrap();
        let job = Job {
            index: PathBuf::new(), out: out.clone(), print_quality: true, fdm: false, hit_points: true, workers: 1, tasks: Vec::new(),
        };
        let cancel = AtomicBool::new(false);
        let (tx, rx) = channel();
        let outcome = std::thread::scope(|s| {
            let cancel = &cancel;
            s.spawn(move || {
                for ev in rx {
                    if cancel_it && matches!(ev, Event::Log(l) if l == "written") {
                        cancel.store(true, Ordering::Relaxed);
                    }
                }
            });
            // The shell takes "-u" too, so it can stand in for Python.
            let (outcome, _) = build(&job, &task("detail", "wolf"), Some("sh"), &work, &tx, cancel);
            drop(tx);
            outcome
        });
        let mut files: Vec<_> = fs::read_dir(out.join("detail"))
            .unwrap()
            .map(|e| e.unwrap())
            .map(|e| (e.file_name().into_string().unwrap(), fs::read_to_string(e.path()).unwrap_or_default()))
            .collect();
        files.sort();
        fs::remove_dir_all(root).unwrap();
        (outcome, files)
    }

    #[cfg(unix)]
    #[test]
    fn cancel_keeps_the_older_export() {
        let script = "mkdir -p ../stl/detail; printf PARTIAL > ../stl/detail/wolf.stl; echo written; exec sleep 30";
        let (outcome, files) = build_over_old("cancel", script, true);
        assert_eq!(files, [("wolf.stl".into(), "OLD".into())]);
        assert_eq!(outcome, Outcome::Failed("cancelled".into()));
    }

    #[cfg(unix)]
    #[test]
    fn a_finished_build_replaces_the_older_export() {
        let script = "mkdir -p ../stl/detail; printf NEW > ../stl/detail/wolf.stl; echo written";
        let (outcome, files) = build_over_old("replace", script, false);
        assert_eq!(files, [("wolf.stl".into(), "NEW".into())]); // and no .part file
        assert_eq!(outcome, Outcome::Built);
    }

    #[test]
    fn a_failed_copy_leaves_no_trace() {
        let dir = env::temp_dir().join(format!("mesh_viewer_export_test_{}_copy", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("dest.stl/full")).unwrap(); // a folder in the way: the rename fails
        fs::write(dir.join("new.stl"), "NEW").unwrap();
        assert!(copy_whole(&dir.join("new.stl"), &dir.join("dest.stl")).is_err());
        let mut left: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        left.sort();
        assert_eq!(left, ["dest.stl", "new.stl"]);
        fs::remove_dir_all(dir).unwrap();
    }

    /// Only the exit code tells a complete building with a failed check from one with missing pieces.
    #[cfg(unix)]
    #[test]
    fn a_build_that_stops_part_way_has_failed() {
        let root = env::temp_dir().join(format!("mesh_viewer_export_test_{}_codes", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (out, work) = (root.join("out"), root.join("work"));
        fs::create_dir_all(out.join("village")).unwrap();
        fs::create_dir_all(work.join("dnd-minis/src")).unwrap();
        let roof = out.join("village/inn_roof.stl");
        fs::write(&roof, "OLD").unwrap();
        let job = Job {
            index: PathBuf::new(), out, print_quality: true, fdm: false, hit_points: true, workers: 1, tasks: Vec::new(),
        };
        let (tx, _rx) = channel();
        // The shell takes "-u" too, so it can stand in for Python.
        let run = |script: &str| {
            fs::write(work.join("dnd-minis/src/build_village.py"), format!("mkdir -p ../stl/village; {script}")).unwrap();
            build(&job, &task("village", "inn"), Some("sh"), &work, &tx, &AtomicBool::new(false))
        };
        for end in ["exit 1", "exit 2", "kill -9 $$"] {
            let (outcome, files) = run(&format!("printf NEW > ../stl/village/inn_roof.stl; echo 'ValueError: walls'; {end}"));
            assert_eq!((outcome, files), (Outcome::Failed("ValueError: walls".into()), vec![]), "{end}");
            assert_eq!(fs::read_to_string(&roof).unwrap(), "OLD");
        }
        // The roof of the failed builds must not show up here.
        let (outcome, files) = run("printf NEW > ../stl/village/inn_base.stl; exit 3");
        assert_eq!((outcome, files.len()), (Outcome::Flagged, 1));
        assert_eq!(run("printf NEW > ../stl/village/inn_roof.stl").0, Outcome::Built);
        assert_eq!(fs::read_to_string(&roof).unwrap(), "NEW");
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn cancel_stops_the_process_group() {
        let cancel = AtomicBool::new(false);
        let t = Instant::now();
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "echo out; sleep 30 & sleep 30"]);
        let lines = Mutex::new(Vec::new());
        let code = std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                cancel.store(true, Ordering::Relaxed);
            });
            run_cmd(cmd, &|l: &str| lines.lock().unwrap().push(l.to_string()), &cancel).unwrap()
        });
        assert!(code.is_none() && t.elapsed() < Duration::from_secs(5));
        assert_eq!(*lines.lock().unwrap(), ["out"]);
    }
}
