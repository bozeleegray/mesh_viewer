//! Shared logic for the GUI and the CLI: finding the source tree and a Python
//! interpreter, listing the models, and running an export job.
//!
//! The Python scripts write to fixed paths next to their source (`../stl`,
//! `../stl_draft`, `../previews`). To leave the repository untouched, the
//! `src` tree is copied to a temporary work directory, the scripts are run
//! there, and the resulting STL trees are copied into the output folder.

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// (name, entry script) in the order they run.
pub const SCRIPTS: [(&str, &str); 3] = [
    ("catalog", "catalog.py"),
    ("detail", "build_detail.py"),
    ("village", "build_village.py"),
];

pub const PY_DEPS: [&str; 10] = [
    "manifold3d>=4", "trimesh", "numpy", "scipy", "scikit-image", "pillow",
    // dnd-maps (battle-map PDFs)
    "reportlab", "pikepdf", "pyyaml", "shapely",
];
/// Import names matching PY_DEPS.
const PY_MODULES: [&str; 10] = ["manifold3d", "trimesh", "numpy", "scipy", "skimage", "PIL", "reportlab", "pikepdf", "yaml", "shapely"];

/// PY_DEPS[..CORE_DEPS] (and the same PY_MODULES) build the figures; the rest only the maps.
pub const CORE_DEPS: usize = 6;

/// The missing modules that stop a job: map packages count only when maps are selected.
pub fn blocking_missing(missing: &[String], maps: bool) -> Vec<String> {
    missing.iter().filter(|m| maps || !PY_MODULES[CORE_DEPS..].contains(&m.as_str())).cloned().collect()
}

/// Battle maps: built in place by `dnd-maps/src/build_maps.py` (its `pdf/` output is git-ignored)
/// and listed in the window next to the figures, under this script name.
pub const MAPS: &str = "maps";

/// `dnd-maps` beside `dnd-minis` in the repository, if present.
pub fn maps_dir(src: &Path) -> Option<PathBuf> {
    let d = src.parent()?.parent()?.join("dnd-maps");
    d.join("src").join("build_maps.py").is_file().then_some(d)
}

/// Every map: key from `maps/<key>.yaml`, name from its `title:` line.
pub fn list_maps(src: &Path) -> Vec<Model> {
    let Some(d) = maps_dir(src) else { return Vec::new() };
    let mut v: Vec<Model> = fs::read_dir(d.join("maps"))
        .map(|it| it.flatten().map(|e| e.path()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.extension().map_or(false, |x| x == "yaml"))
        .filter_map(|p| {
            let key = p.file_stem()?.to_str()?.to_string();
            let text = fs::read_to_string(&p).unwrap_or_default();
            let name = text
                .lines()
                .find_map(|l| l.strip_prefix("title:"))
                .map(|t| t.trim().trim_matches(['"', '\'']).to_string())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| key.replace('_', " "));
            Some(Model { script: MAPS.into(), group: MAPS.into(), key, name, tags: Vec::new() })
        })
        .collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

/// The scripts engrave labels with `ImageFont.truetype("DejaVuSans-Bold.ttf")`, a bare name that
/// resolves on Linux but not on macOS or Windows. The fonts ship in the binary and are written
/// into the work directory, which is the scripts' current directory, where Pillow finds them first.
const FONTS: [(&str, &[u8]); 2] = [
    ("DejaVuSans.ttf", include_bytes!("../fonts/DejaVuSans.ttf")),
    ("DejaVuSans-Bold.ttf", include_bytes!("../fonts/DejaVuSans-Bold.ttf")),
];

/// Reads the rosters with `ast`; needs no third-party packages.
const LIST_MODELS_PY: &str = include_str!("list_models.py");

#[derive(Clone, Debug)]
pub struct Model {
    /// catalog | detail | village
    pub script: String,
    /// heroes, npcs, monsters, detail, buildings, props, ...
    pub group: String,
    pub key: String,
    pub name: String,
    /// ID tags of a figure (`src/tagging.py`): (field, value) in record order, list values joined
    /// with "; ". Empty for village models and maps.
    pub tags: Vec<(String, String)>,
}

impl Model {
    /// Value of one tag field, "" if absent.
    pub fn tag(&self, field: &str) -> &str {
        self.tags.iter().find(|(k, _)| k == field).map_or("", |(_, v)| v.as_str())
    }

    /// `field=value[,value]` (equals; list fields: contains the element) or `field~text`
    /// (substring); case-insensitive; commas separate alternatives.
    pub fn matches_tag(&self, expr: &str) -> bool {
        let (field, op, vals) = match expr.find(['=', '~']) {
            Some(i) => (expr[..i].trim(), &expr[i..i + 1], &expr[i + 1..]),
            None => return false,
        };
        let have: Vec<String> = self.tag(field).split("; ").map(|x| x.trim().to_lowercase()).collect();
        vals.split(',').map(|v| v.trim().to_lowercase()).filter(|v| !v.is_empty()).any(|v| {
            if op == "=" {
                have.iter().any(|h| *h == v)
            } else {
                have.iter().any(|h| h.contains(&v))
            }
        })
    }

    /// All tag values in one lowercase string, for searching.
    pub fn tag_text(&self) -> String {
        self.tags.iter().map(|(_, v)| v.to_lowercase()).collect::<Vec<_>>().join(" ")
    }

    /// Keys repeat across scripts (catalog and detail both have `wolf`), so selections use `script:key`.
    pub fn id(&self) -> String {
        format!("{}:{}", self.script, self.key)
    }
}

#[derive(Clone, Debug)]
pub struct Job {
    pub out: PathBuf,
    pub src: PathBuf,
    pub python: String,
    pub quality: String,
    pub fdm: bool,
    pub jobs: u32,
    pub previews: bool,
    pub no_validate: bool,
    pub clean: bool,
    pub install_deps: bool,
    pub keep_work: bool,
    /// true (GUI): pipe script output to `log` and run scripts in their own process group so
    /// Cancel can stop them. false (CLI): scripts share the terminal, so their output and
    /// Ctrl-C reach them directly.
    pub capture: bool,
    pub dry_run: bool,
    /// Scripts to run, in order, each with the keys to build (`None` = every model of that script).
    /// Empty: only install packages (if asked) and stop.
    pub selection: Vec<(String, Option<Vec<String>>)>,
    /// Map sheet: archE (36 x 48 in) or roll42 (42 x 60 in).
    pub map_paper: String,
}

pub fn default_python() -> String {
    if let Ok(p) = env::var("STL_EXPORT_PYTHON") {
        return p;
    }
    let managed = managed_python();
    if managed.is_file() {
        return managed.to_string_lossy().into_owned();
    }
    if cfg!(windows) { "python".into() } else { "python3".into() }
}

/// The tool's own virtual environment, created by `setup_managed_python`:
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
                "No Python 3.9 or newer was found on this computer. Install Python from https://www.python.org/downloads/ and reopen stl-export."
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
        if !run_cmd(cmd, true, log, cancel)? {
            return Err(fail("creating the Python environment failed; see the log"));
        }
    }

    log("\n== updating pip ==");
    let mut cmd = Command::new(&py);
    cmd.args(["-m", "pip", "install", "--disable-pip-version-check", "--upgrade", "pip"]);
    if !run_cmd(cmd, true, log, cancel)? {
        return Err(fail("updating pip failed; see the log"));
    }
    // --prefer-binary: take the newest release with a prebuilt wheel for this machine instead of
    // compiling a newer one from source (pikepdf has no Intel-Mac wheel for its latest release).
    let pip = |deps: &[&str]| {
        let mut cmd = Command::new(&py);
        cmd.args(["-m", "pip", "install", "--disable-pip-version-check", "--prefer-binary"]).args(deps);
        run_cmd(cmd, true, log, cancel)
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

/// `~/x` -> `$HOME/x` (text fields in the GUI are not expanded by a shell).
pub fn expand_tilde(s: &str) -> PathBuf {
    let s = s.trim();
    if s == "~" {
        home()
    } else if let Some(rest) = s.strip_prefix("~/").or_else(|| s.strip_prefix("~\\")) {
        home().join(rest)
    } else {
        PathBuf::from(s)
    }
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

pub fn missing_modules_help(exe: &str, missing: &[String]) -> String {
    format!(
        "{exe} is missing Python module(s): {}\n\
         Fix one of:\n  \
         - rerun with --install-deps (installs into {exe})\n  \
         - {exe} -m pip install \"{}\"\n  \
         - point at an interpreter that has them: --python <BIN> or STL_EXPORT_PYTHON",
        missing.join(" "),
        PY_DEPS.join("\" \"")
    )
}

/// Every buildable model, in roster order.
pub fn list_models(python: &str, src: &Path) -> Result<Vec<Model>, String> {
    let out = quiet(Command::new(python).arg("-I").arg("-c").arg(LIST_MODELS_PY).arg(src))
        .output()
        .map_err(|e| format!("could not start {python}: {e}"))?;
    if !out.status.success() {
        return Err(format!("listing models failed:\n{}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let models: Vec<Model> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.splitn(5, '\t').collect();
            (f.len() >= 4).then(|| Model {
                script: f[0].into(),
                group: f[1].into(),
                key: f[2].into(),
                name: f[3].into(),
                tags: f
                    .get(4)
                    .map(|t| {
                        t.split('\x1f')
                            .filter_map(|kv| kv.split_once('='))
                            .map(|(k, v)| (k.to_string(), v.to_string()))
                            .collect()
                    })
                    .unwrap_or_default(),
            })
        })
        .collect();
    let mut models = models;
    models.extend(list_maps(src));
    if models.is_empty() {
        return Err("no models found".into());
    }
    Ok(models)
}

fn is_src_dir(p: &Path) -> bool {
    SCRIPTS.iter().all(|(_, f)| p.join(f).is_file())
}

/// Look for dnd-minis/src (or src, or the directory itself) from `start` upward.
fn search_up(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(d) = cur {
        for cand in [d.to_path_buf(), d.join("src"), d.join("dnd-minis").join("src")] {
            if is_src_dir(&cand) {
                return Some(cand);
            }
        }
        cur = d.parent();
    }
    None
}

/// `explicit` if given (and valid), else $STL_EXPORT_SRC, else searched upward from the
/// current directory and the executable.
pub fn find_src(explicit: Option<&Path>) -> Result<PathBuf, String> {
    let explicit = explicit.map(Path::to_path_buf).or_else(|| env::var_os("STL_EXPORT_SRC").map(PathBuf::from));
    let found = if let Some(s) = explicit {
        if !is_src_dir(&s) {
            return Err(format!("{} does not contain catalog.py, build_detail.py and build_village.py", s.display()));
        }
        s
    } else {
        let mut starts = Vec::new();
        if let Ok(c) = env::current_dir() {
            starts.push(c);
        }
        if let Some(p) = env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
            starts.push(p);
        }
        starts
            .iter()
            .find_map(|s| search_up(s))
            .ok_or("could not find dnd-minis/src; pass --src <DIR> or set STL_EXPORT_SRC")?
    };
    Ok(found.canonicalize().unwrap_or(found))
}

/// Recursive copy. `filter(path, is_dir)` decides which entries to copy.
fn copy_tree(from: &Path, to: &Path, filter: &dyn Fn(&Path, bool) -> bool, count: &mut (u64, u64)) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let p = e.path();
        let is_dir = e.file_type()?.is_dir();
        if !filter(&p, is_dir) {
            continue;
        }
        let dest = to.join(e.file_name());
        if is_dir {
            copy_tree(&p, &dest, filter, count)?;
        } else {
            count.1 += fs::copy(&p, &dest)?;
            count.0 += 1;
        }
    }
    Ok(())
}

/// `<stem>.tags.json`, the ID tags written beside each figure STL (`src/tagging.py`).
fn is_tag_sidecar(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).map_or(false, |n| n.to_ascii_lowercase().ends_with(".tags.json"))
}

fn remove_stls(dir: &Path) -> io::Result<u64> {
    let mut n = 0;
    if !dir.is_dir() {
        return Ok(0);
    }
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            n += remove_stls(&p)?;
        } else if p.extension().map_or(false, |x| x.eq_ignore_ascii_case("stl")) {
            fs::remove_file(&p)?;
            n += 1;
        } else if is_tag_sidecar(&p) {
            fs::remove_file(&p)?;
        }
    }
    Ok(n)
}

pub fn script_args(name: &str, file: &str, j: &Job, keys: &Option<Vec<String>>) -> Vec<String> {
    let mut a = vec!["-u".to_string(), file.to_string(), "--quality".into(), j.quality.clone()];
    if j.fdm {
        a.push("--fdm".into());
    }
    if name == "catalog" {
        a.push("--jobs".into());
        a.push(j.jobs.to_string());
        if j.no_validate {
            a.push("--no-validate".into());
        }
    } else if !j.previews {
        a.push("--no-render".into());
    }
    if let Some(k) = keys {
        a.extend(k.iter().cloned());
    }
    a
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
    // Not the external `kill`: procps-ng 4.0.4 (Ubuntu 24.04) returns 0 for a group but signals nothing.
    #[cfg(unix)]
    // SAFETY: killpg takes no pointers; the child leads its own group (process_group(0) in run_cmd) and has not
    // been waited for, so its ID cannot have been reused.
    unsafe {
        libc::killpg(child.id() as libc::pid_t, libc::SIGTERM);
    }
    #[cfg(windows)]
    let _ = quiet(Command::new("taskkill").args(["/T", "/F", "/PID", &child.id().to_string()])).status();
    let _ = child.kill();
}

/// Run `cmd`. Ok(true) if it exited successfully; Ok(false) if it failed or was cancelled.
/// With `capture`, each stdout/stderr line goes to `log`; otherwise the child inherits stdio.
fn run_cmd(mut cmd: Command, capture: bool, log: &(dyn Fn(&str) + Sync), cancel: &AtomicBool) -> Result<bool, String> {
    if !capture {
        let prog = cmd.get_program().to_string_lossy().into_owned();
        return cmd.status().map(|s| s.success()).map_err(|e| format!("could not start {prog}: {e}"));
    }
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
                Ok(Some(st)) => return Ok(st.success() && !killed),
                Ok(None) => std::thread::sleep(Duration::from_millis(100)),
                Err(e) => return Err(format!("waiting for {prog} failed: {e}")),
            }
        }
    })
}

/// Run a job, reporting progress through `log`. Ok(true) if every script succeeded,
/// Ok(false) if one reported failures (STLs that were written are still copied),
/// Err on setup errors or cancellation.
pub fn run_job(j: &Job, log: &(dyn Fn(&str) + Sync), cancel: &AtomicBool) -> Result<bool, String> {
    let say = |s: String| log(&s);
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let work = env::temp_dir().join(format!("stl-export-{}-{stamp}", std::process::id()));
    let scripts: Vec<(&str, &str, &Option<Vec<String>>)> = SCRIPTS
        .iter()
        .filter_map(|(n, f)| j.selection.iter().find(|(s, _)| s == n).map(|(_, k)| (*n, *f, k)))
        .collect();

    let maps = j.selection.iter().find(|(s, _)| s == MAPS).map(|(_, k)| k);
    say(format!("source : {}", j.src.display()));
    say(format!("output : {}", j.out.display()));
    say(format!("python : {}", j.python));
    say(format!("work   : {}", work.display()));

    if j.dry_run {
        if j.install_deps {
            say(format!("would run: {} -m pip install {}", j.python, PY_DEPS.join(" ")));
        }
        for (name, file, keys) in &scripts {
            say(format!("would run [{name}]: {} {}", j.python, script_args(name, file, j, keys).join(" ")));
        }
        if let Some(keys) = maps {
            say(format!("would run [maps]: {} {}", j.python, map_args(j, keys).join(" ")));
        }
        return Ok(true);
    }

    if j.install_deps {
        say("\n== installing Python packages ==".into());
        let mut cmd = Command::new(&j.python);
        cmd.args(["-m", "pip", "install", "--prefer-binary"]).args(PY_DEPS);
        if !run_cmd(cmd, j.capture, log, cancel)? {
            return Err(if cancel.load(Ordering::Relaxed) { "cancelled".into() } else { "pip install failed".into() });
        }
    }
    if scripts.is_empty() && maps.is_none() {
        return Ok(true);
    }

    let (exe, missing) = check_python(&j.python)?;
    let missing = blocking_missing(&missing, maps.is_some());
    if !missing.is_empty() {
        return Err(missing_modules_help(&exe, &missing));
    }
    say(format!("python : {exe} (packages OK)"));

    // Stage a private copy of the source tree so the scripts' fixed output
    // paths (../stl, ../previews) land in the work directory. From here on the
    // work directory is removed on every return path (unless --keep-work).
    let r = if scripts.is_empty() {
        Ok((Vec::new(), (0, 0), (0, 0)))
    } else {
        build_and_collect(j, &scripts, &work, log, cancel)
    };
    if j.keep_work && work.exists() {
        say(format!("\nwork directory kept: {}", work.display()));
    } else if work.exists() {
        if let Err(e) = fs::remove_dir_all(&work) {
            say(format!("warning: could not remove {}: {e}", work.display()));
        }
    }
    let (mut results, stl, prev) = r?;
    let mut pdf = (0, 0);
    if let Some(keys) = maps {
        let (ok, secs, n) = build_maps(j, keys, log, cancel)?;
        results.push((MAPS.to_string(), ok, secs));
        pdf = n;
    }

    say("\n== summary ==".into());
    for (name, ok, secs) in &results {
        say(format!("{name:8} {:4}  {secs:8.1} s", if *ok { "OK" } else { "FAIL" }));
    }
    if !scripts.is_empty() {
        say(format!("{} STL file(s), {:.1} MB -> {}", stl.0, stl.1 as f64 / 1e6, j.out.display()));
    }
    if maps.is_some() {
        say(format!("{} map PDF(s), {:.1} MB -> {}", pdf.0, pdf.1 as f64 / 1e6, j.out.join("maps").display()));
    }
    if j.previews {
        say(format!("{} preview file(s) -> {}", prev.0, j.out.join("previews").display()));
    }
    let all_ok = results.iter().all(|r| r.1);
    if !all_ok {
        say("one or more scripts reported failures (see output above)".into());
    }
    Ok(all_ok)
}

type Counts = (u64, u64);

pub fn map_args(j: &Job, keys: &Option<Vec<String>>) -> Vec<String> {
    let mut a = vec!["-u".to_string(), "build_maps.py".into(), "--paper".into(), j.map_paper.clone()];
    if let Some(k) = keys {
        a.extend(k.iter().cloned());
    }
    a
}

/// Run build_maps.py in dnd-maps/src (it writes only the git-ignored dnd-maps/pdf) and copy the
/// PDFs it built to `<out>/maps`. Returns (ok, seconds, (files, bytes)).
fn build_maps(
    j: &Job,
    keys: &Option<Vec<String>>,
    log: &(dyn Fn(&str) + Sync),
    cancel: &AtomicBool,
) -> Result<(bool, f64, Counts), String> {
    let d = maps_dir(&j.src).ok_or("dnd-maps was not found next to dnd-minis")?;
    let keys: Vec<String> = match keys {
        Some(k) => k.clone(),
        None => list_maps(&j.src).into_iter().map(|m| m.key).collect(),
    };
    let args = map_args(j, &Some(keys.clone()));
    log(&format!("\n== [maps] {} {} ==", j.python, args.join(" ")));
    let t = Instant::now();
    let mut cmd = Command::new(&j.python);
    cmd.args(&args).current_dir(d.join("src"));
    let ok = run_cmd(cmd, j.capture, log, cancel).unwrap_or_else(|e| {
        log(&e);
        false
    });
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    let out = j.out.join("maps");
    fs::create_dir_all(&out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let suffix = if j.map_paper == "archE" { String::new() } else { format!("_{}", j.map_paper) };
    let mut n = (0, 0);
    for k in &keys {
        let name = format!("{k}{suffix}.pdf");
        let from = d.join("pdf").join(&name);
        if let Ok(meta) = fs::metadata(&from) {
            // Only PDFs written by this run: an older one would hide a failure.
            if meta.modified().map_or(false, |m| m.elapsed().map_or(true, |e| e <= t.elapsed() + Duration::from_secs(2))) {
                fs::copy(&from, out.join(&name)).map_err(|e| format!("copy {} failed: {e}", from.display()))?;
                n = (n.0 + 1, n.1 + meta.len());
            }
        }
    }
    Ok((ok, t.elapsed().as_secs_f64(), n))
}

/// Stage the source, run the scripts and copy their output. Returns per-script
/// (name, ok, seconds) and (files, bytes) for STLs and previews.
fn build_and_collect(
    j: &Job,
    scripts: &[(&str, &str, &Option<Vec<String>>)],
    work: &Path,
    log: &(dyn Fn(&str) + Sync),
    cancel: &AtomicBool,
) -> Result<(Vec<(String, bool, f64)>, Counts, Counts), String> {
    let say = |s: String| log(&s);
    let work_src = work.join("src");
    let mut c = (0, 0);
    copy_tree(&j.src, &work_src, &|p, is_dir| {
        let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        !(is_dir && n == "__pycache__")
    }, &mut c)
    .map_err(|e| format!("staging source failed: {e}"))?;
    for (name, bytes) in FONTS {
        fs::write(work_src.join(name), bytes).map_err(|e| format!("staging fonts failed: {e}"))?;
    }

    let mut results = Vec::new();
    for (name, file, keys) in scripts {
        let args = script_args(name, file, j, keys);
        say(format!("\n== [{name}] {} {} ==", j.python, args.join(" ")));
        let t = Instant::now();
        let mut cmd = Command::new(&j.python);
        cmd.args(&args).current_dir(&work_src);
        let ok = run_cmd(cmd, j.capture, log, cancel).unwrap_or_else(|e| {
            say(e);
            false
        });
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled; nothing was copied".into());
        }
        results.push((name.to_string(), ok, t.elapsed().as_secs_f64()));
    }

    fs::create_dir_all(&j.out).map_err(|e| format!("cannot create {}: {e}", j.out.display()))?;
    if j.clean {
        let n = remove_stls(&j.out).map_err(|e| format!("deleting old STLs failed: {e}"))?;
        say(format!("\nremoved {n} old STL file(s) from {}", j.out.display()));
    }
    let stl_only = |p: &Path, is_dir: bool| is_dir || p.extension().map_or(false, |x| x.eq_ignore_ascii_case("stl"));
    let copy = |from: PathBuf, to: PathBuf, f: &dyn Fn(&Path, bool) -> bool, c: &mut Counts| -> Result<(), String> {
        if from.is_dir() {
            copy_tree(&from, &to, f, c).map_err(|e| format!("copy {} failed: {e}", from.display()))?;
        }
        Ok(())
    };
    let mut stl = (0, 0);
    copy(work.join("stl"), j.out.clone(), &stl_only, &mut stl)?;
    copy(work.join("stl_draft"), j.out.join("draft"), &stl_only, &mut stl)?;
    // ID tags beside the STLs, then one index of every tagged STL in the output folder.
    let tags_only = |p: &Path, is_dir: bool| is_dir || is_tag_sidecar(p);
    let mut tags = (0, 0);
    copy(work.join("stl"), j.out.clone(), &tags_only, &mut tags)?;
    copy(work.join("stl_draft"), j.out.join("draft"), &tags_only, &mut tags)?;
    if work_src.join("figtags.py").is_file() {
        let mut cmd = Command::new(&j.python);
        cmd.arg("figtags.py").arg("index").arg(fs::canonicalize(&j.out).unwrap_or_else(|_| j.out.clone())).current_dir(&work_src);
        match run_cmd(cmd, j.capture, log, cancel) {
            Ok(true) => say(format!("figure index: {}", j.out.join("figures_index.csv").display())),
            _ => say("warning: writing figures_index.json/.csv failed (STLs were copied)".into()),
        }
    }
    let mut prev = (0, 0);
    if j.previews {
        copy(work.join("previews"), j.out.join("previews"), &|_, _| true, &mut prev)?;
    }
    Ok((results, stl, prev))
}

/// Open a folder in Finder / Explorer / the desktop's file manager.
pub fn open_folder(p: &Path) {
    let prog = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = Command::new(prog).arg(p).spawn();
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn capture_streams_lines_and_cancel_kills_the_group() {
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            c2.store(true, Ordering::Relaxed);
        });
        let mut cmd = Command::new("sh");
        // the background sleep stands in for a pool worker: it must die with the group
        cmd.args(["-c", "echo out; echo err >&2; sleep 30 & sleep 30"]);
        let l2 = lines.clone();
        let t = Instant::now();
        let ok = run_cmd(cmd, true, &move |l: &str| l2.lock().unwrap().push(l.to_string()), &cancel).unwrap();
        assert!(!ok);
        assert!(t.elapsed() < Duration::from_secs(5), "cancel took {:?}", t.elapsed());
        let got = lines.lock().unwrap().clone();
        assert!(got.contains(&"out".to_string()) && got.contains(&"err".to_string()), "{got:?}");
    }

    #[test]
    fn expand_tilde_uses_home() {
        assert_eq!(expand_tilde("~/Desktop/stl"), home().join("Desktop/stl"));
        assert_eq!(expand_tilde("/abs"), PathBuf::from("/abs"));
    }
}
