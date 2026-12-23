//! stl-export: runs the dnd-minis Python build scripts and collects the STLs
//! they write into one output folder.
//!
//! With no arguments (or `--gui`) it opens a window for choosing the output
//! folder, options and individual models. With arguments it is a command-line tool.

mod engine;
mod gui;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use crate::engine::{Job, Model, SCRIPTS};

const USAGE: &str = "\
stl-export: build dnd-minis STLs into a folder of your choice

USAGE:
    stl-export                      Open the window (same as --gui)
    stl-export --out <DIR> [OPTIONS]
    stl-export --list [--tag <FILTER>]...
    stl-export --list-tags
    stl-export --setup-python

OPTIONS:
    -o, --out <DIR>          Destination folder (created if missing). Required unless --list.
        --src <DIR>          dnd-minis/src folder. Default: $STL_EXPORT_SRC, else
                             searched upward from the current directory and the executable.
        --python <BIN>       Python interpreter. Default: $STL_EXPORT_PYTHON, else the tool's
                             own environment (see --setup-python) if it exists, else python3
                             (python on Windows).
        --quality <Q>        draft | print (default: print).
        --fdm                Build FDM-safe variants (<key>_fdm.stl).
        --jobs <N>           Parallel processes for catalog.py (default: 1).
        --only <LIST>        Comma-separated subset of: catalog,detail,village,maps
                             (default: catalog,detail,village; maps only when named).
        --paper <P>          Map sheet: archE (36 x 48 in, default) or roll42 (42 x 60 in).
        --keys <LIST>        Comma-separated models to build, as script:key (catalog:wolf) or
                             a bare key when only one script has it. See --list.
        --tag <FILTER>       Select figures by ID tag (repeatable; all must match): field=value
                             (list fields: contains the value) or field~text (substring);
                             commas separate alternatives, e.g. --tag race=elf,half-elf
                             --tag category=hero --tag weapons~bow. Fields: category race
                             creature_type role size base_mm height_mm armor pose weapons gear
                             features source. Adds to --keys; restricted to --only.
        --list               Print every model (script, group, key, name, category, race, role)
                             and exit; with --tag, only the matching figures.
        --list-tags          Print every figure with all its tags, tab-separated with a header.
        --previews           Also render preview images and copy them to <DIR>/previews.
        --no-validate        Skip catalog.py printability checks (faster).
        --clean              Delete existing *.stl files under <DIR> before copying.
        --install-deps       Run `<python> -m pip install` for the required packages first.
        --setup-python       Create the tool's own Python environment with the required
                             packages (the window does this by itself) and exit.
        --keep-work          Keep the temporary work directory (path is printed).
        --dry-run            Print what would run, build nothing.
        --gui                Open the window.
    -h, --help               Show this help.

Output layout: <DIR>/<category>/<key>.stl for catalog.py, <DIR>/detail/, <DIR>/village/.
Draft catalog builds land in <DIR>/draft/<category>/.
Exit code: 0 if every script succeeded, 1 if any script failed (STLs that were
written are still copied), 2 on usage or setup errors.
";

struct Cli {
    job: Job,
    src: Option<PathBuf>,
    only: Vec<String>,
    keys: Vec<String>,
    tags: Vec<String>,
    list: bool,
    list_tags: bool,
    /// --only was given; otherwise a full export leaves the maps out.
    only_set: bool,
}

fn parse_args(args: Vec<String>) -> Result<Cli, String> {
    let mut args = args.into_iter();
    let mut out = None;
    let mut c = Cli {
        job: Job {
            out: PathBuf::new(),
            src: PathBuf::new(),
            python: engine::default_python(),
            quality: "print".into(),
            fdm: false,
            jobs: 1,
            previews: false,
            no_validate: false,
            clean: false,
            install_deps: false,
            keep_work: false,
            capture: false,
            dry_run: false,
            selection: Vec::new(),
            map_paper: "archE".into(),
        },
        src: None,
        only: SCRIPTS.iter().map(|s| s.0.to_string()).chain([engine::MAPS.to_string()]).collect(),
        keys: Vec::new(),
        tags: Vec::new(),
        list: false,
        list_tags: false,
        only_set: false,
    };
    let list_arg = |s: String| -> Vec<String> {
        s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
    };
    while let Some(a) = args.next() {
        let mut val = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        let o = &mut c.job;
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                std::process::exit(0);
            }
            "-o" | "--out" => out = Some(PathBuf::from(val("--out")?)),
            "--src" => c.src = Some(PathBuf::from(val("--src")?)),
            "--python" => o.python = val("--python")?,
            "--quality" => {
                o.quality = val("--quality")?;
                if o.quality != "draft" && o.quality != "print" {
                    return Err("--quality must be draft or print".into());
                }
            }
            "--jobs" => {
                o.jobs = val("--jobs")?
                    .parse()
                    .ok()
                    .filter(|n| *n >= 1)
                    .ok_or("--jobs must be a positive integer")?
            }
            "--only" => {
                let list = list_arg(val("--only")?);
                if let Some(s) = list.iter().find(|s| !SCRIPTS.iter().any(|(n, _)| n == s) && *s != engine::MAPS) {
                    return Err(format!("unknown --only entry '{s}' (use catalog, detail, village, maps)"));
                }
                c.only = list;
                c.only_set = true;
            }
            "--keys" => c.keys.extend(list_arg(val("--keys")?)),
            "--tag" => {
                let t = val("--tag")?;
                if !t.contains(['=', '~']) {
                    return Err(format!("--tag '{t}' must be field=value or field~text"));
                }
                c.tags.push(t);
            }
            "--list" => c.list = true,
            "--list-tags" => c.list_tags = true,
            "--paper" => {
                o.map_paper = val("--paper")?;
                if o.map_paper != "archE" && o.map_paper != "roll42" {
                    return Err("--paper must be archE or roll42".into());
                }
            }
            "--fdm" => o.fdm = true,
            "--previews" => o.previews = true,
            "--no-validate" => o.no_validate = true,
            "--clean" => o.clean = true,
            "--install-deps" => o.install_deps = true,
            "--keep-work" => o.keep_work = true,
            "--dry-run" => o.dry_run = true,
            "--gui" => return Err("--gui takes no other arguments".into()),
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    if !c.list && !c.list_tags {
        c.job.out = out.ok_or("--out <DIR> is required")?;
    }
    Ok(c)
}

/// Turn --keys entries into (script, keys) pairs, restricted to --only.
fn resolve_keys(keys: &[String], only: &[String], models: &[Model]) -> Result<Vec<(String, Option<Vec<String>>)>, String> {
    let mut by_script: Vec<(String, Vec<String>)> =
        SCRIPTS.iter().map(|(n, _)| n.to_string()).chain([engine::MAPS.to_string()]).map(|n| (n, Vec::new())).collect();
    for k in keys {
        let hits: Vec<&Model> = match k.split_once(':') {
            Some((s, key)) => models.iter().filter(|m| m.script == s && m.key == key).collect(),
            None => models.iter().filter(|m| m.key == *k && only.contains(&m.script)).collect(),
        };
        match hits.as_slice() {
            [m] if !only.contains(&m.script) => {
                return Err(format!("'{k}' is a {} model, but --only leaves {} out", m.script, m.script))
            }
            [m] => {
                let list = &mut by_script.iter_mut().find(|(s, _)| *s == m.script).unwrap().1;
                if !list.contains(&m.key) {
                    list.push(m.key.clone());
                }
            }
            [] => return Err(format!("unknown model '{k}' (see --list)")),
            many => {
                let ids: Vec<String> = many.iter().map(|m| m.id()).collect();
                return Err(format!("'{k}' is ambiguous: use one of {}", ids.join(", ")));
            }
        }
    }
    Ok(by_script
        .into_iter()
        .filter(|(s, k)| !k.is_empty() && only.contains(s))
        .map(|(s, k)| (s, Some(k)))
        .collect())
}

fn run_cli(args: Vec<String>) -> Result<bool, String> {
    let mut c = parse_args(args).map_err(|e| format!("{e}\n\n{USAGE}"))?;
    c.job.src = engine::find_src(c.src.as_deref())?;

    if c.list || c.list_tags || !c.keys.is_empty() || !c.tags.is_empty() {
        let models = engine::list_models(&c.job.python, &c.job.src)?;
        let tagged = |m: &Model| !m.tags.is_empty() && c.tags.iter().all(|t| m.matches_tag(t));
        if c.list_tags {
            let fields: Vec<&str> = models.iter().find(|m| !m.tags.is_empty()).map_or(Vec::new(), |m| {
                m.tags.iter().map(|(k, _)| k.as_str()).collect()
            });
            println!("id\tname\t{}", fields.join("\t"));
            for m in models.iter().filter(|m| tagged(m)) {
                let vals: Vec<&str> = fields.iter().map(|f| m.tag(f)).collect();
                println!("{}\t{}\t{}", m.id(), m.name, vals.join("\t"));
            }
            return Ok(true);
        }
        if c.list {
            for m in models.iter().filter(|m| c.tags.is_empty() || tagged(m)) {
                println!(
                    "{:8} {:10} {:32} {:40} {:8} {:22} {}",
                    m.script, m.group, m.key, m.name, m.tag("category"), m.tag("race"), m.tag("role")
                );
            }
            return Ok(true);
        }
        let mut keys = c.keys.clone();
        if !c.tags.is_empty() {
            let hits: Vec<String> =
                models.iter().filter(|m| tagged(m) && c.only.contains(&m.script)).map(|m| m.id()).collect();
            if hits.is_empty() {
                return Err(format!("--tag {} matched no figure (see --list-tags)", c.tags.join(" --tag ")));
            }
            keys.extend(hits);
        }
        c.job.selection = resolve_keys(&keys, &c.only, &models)?;
        if c.job.selection.is_empty() {
            return Err("--keys/--tag selected nothing from the --only scripts".into());
        }
    } else {
        c.job.selection = SCRIPTS
            .iter()
            .map(|(n, _)| n.to_string())
            .chain([engine::MAPS.to_string()])
            .filter(|n| c.only.iter().any(|x| x == n) && (c.only_set || n != engine::MAPS))
            .map(|n| (n, None))
            .collect();
    }

    if !c.job.dry_run {
        // Fail before staging anything if the interpreter cannot run the scripts.
        if !c.job.install_deps {
            let (exe, missing) = engine::check_python(&c.job.python)
                .map_err(|e| format!("{e} (use --python <BIN> or set STL_EXPORT_PYTHON)"))?;
            let maps = c.job.selection.iter().any(|(s, _)| s == engine::MAPS);
            let missing = engine::blocking_missing(&missing, maps);
            if !missing.is_empty() {
                return Err(engine::missing_modules_help(&exe, &missing));
            }
        }
    }
    // Ignore write errors (e.g. `| head` closing the pipe) instead of panicking.
    let log = |l: &str| {
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), "{l}");
    };
    engine::run_job(&c.job, &log, &AtomicBool::new(false))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args == ["--setup-python"] {
        let log = |l: &str| println!("{l}");
        return match engine::setup_managed_python(&log, &AtomicBool::new(false)) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        };
    }
    if args.is_empty() || args == ["--gui"] {
        return match gui::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: could not open the window: {e}\n\n{USAGE}");
                ExitCode::from(2)
            }
        };
    }
    match run_cli(args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
