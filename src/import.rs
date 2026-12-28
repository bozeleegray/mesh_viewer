//! Imports D&D source files into a catalog on this computer.
//!
//! Every figure, hero kit, building and map file carries its catalog entry (name, numbers, tags) in a comment
//! block at its end, written by `tools/embed_tags.sh`; the format is described in `dnd-minis/src/embedded.py`.
//! Importing reads those blocks, so files can be added or updated one by one, without Python and without
//! rebuilding `dnd/catalog.sqlite`. The first import copies the catalog in use (if any) to
//! `~/.mesh_viewer_catalog.sqlite`; that copy is changed, never the original.

use crate::catalog::read_file;
use anyhow::{bail, Context as _, Result};
use rusqlite::{params, Connection, OptionalExtension as _};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;

/// Same limit as `dnd/build_index.py`.
const PREVIEW_PX: u32 = 960;
const FIGURES: &str = "dnd-minis/src/";
const MAPS: &str = "dnd-maps/src/";
const RACES: &str = "dnd-minis/src/heroes/races/";
const CLASSES: &str = "dnd-minis/src/heroes/classes/";
/// What the build programs read besides Python and map files (`BUILD_FILES` in `dnd/build_index.py`).
const DATA_FILES: [&str; 4] = [
    "dnd-maps/footprints.yaml",
    "dnd-minis/stl-export/fonts/DejaVuSans.ttf",
    "dnd-minis/stl-export/fonts/DejaVuSans-Bold.ttf",
    "dnd-minis/stl-export/fonts/LICENSE-DejaVu",
];

pub fn catalog_path() -> Option<PathBuf> {
    Some(crate::catalog::user_db_path()?.with_file_name(".mesh_viewer_catalog.sqlite"))
}

#[derive(Deserialize)]
struct Block {
    path: String,
    #[serde(default)]
    items: Vec<Entry>,
    race: Option<Named>,
    class: Option<Named>,
}

#[derive(Deserialize)]
struct Named {
    key: String,
    name: String,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: String,
    kind: String,
    size: Option<String>,
    base_mm: Option<f64>,
    height_mm: Option<f64>,
    grid_w: Option<i64>,
    grid_h: Option<i64>,
    preview: Option<String>,
    description: Option<String>,
    hp: Option<i64>,
    hp_note: Option<String>,
    armor_class: Option<i64>,
    challenge: Option<f64>,
    stat_block: Option<String>,
    #[serde(default)]
    tags: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    uses: BTreeMap<String, u32>,
}

#[derive(Default, Debug)]
pub struct Summary {
    /// Names of the items added and updated.
    pub added: Vec<String>,
    pub updated: Vec<String>,
    /// Source files written to the catalog, `along` of them not chosen but needed by those that were.
    pub files: usize,
    pub along: usize,
    /// Chosen files that do not belong in the catalog.
    pub ignored: Vec<String>,
    /// New figures without embedded tags: they cannot be listed.
    pub untagged: Vec<String>,
    /// Modules that an imported file needs and that are neither in the catalog nor beside it.
    pub missing: Vec<String>,
}

impl Summary {
    pub fn text(&self) -> String {
        let list = |v: &[String]| {
            let more = if v.len() > 3 { format!(" and {} more", v.len() - 3) } else { String::new() };
            format!("{}{more}", v[..v.len().min(3)].join(", "))
        };
        let mut parts = Vec::new();
        for (what, v) in [("added", &self.added), ("updated", &self.updated)] {
            if !v.is_empty() {
                parts.push(format!("{} {what} ({})", v.len(), list(v)));
            }
        }
        if parts.is_empty() {
            parts.push(if self.files > 0 { "no items changed".into() } else { "nothing new".to_string() });
        }
        let mut text = format!("Import: {}; {} source file{}", parts.join(", "), self.files, if self.files == 1 { "" } else { "s" });
        if self.along > 0 {
            text += &format!(", {} of them needed by the chosen ones", self.along);
        }
        for (what, v) in [
            ("Without embedded tags, not listed (run tools/embed_tags.sh)", &self.untagged),
            ("Not a catalog file", &self.ignored),
            ("Also import, or it will not build", &self.missing),
        ] {
            if !v.is_empty() {
                text += &format!(". {what}: {}", list(v));
            }
        }
        text
    }

    pub fn has_problem(&self) -> bool {
        !(self.untagged.is_empty() && self.missing.is_empty() && self.ignored.is_empty())
    }
}

pub enum Event {
    Progress(String),
    Finished(Result<Summary>),
}

/// Imports on its own thread. `base`: the catalog to start from if there is no imported one yet.
pub fn start(paths: Vec<PathBuf>, catalog: PathBuf, base: Option<PathBuf>) -> Receiver<Event> {
    let (tx, events) = channel();
    std::thread::spawn(move || {
        let progress = Mutex::new(tx.clone());
        let result = import(&paths, &catalog, base.as_deref(), &|text| {
            let _ = progress.lock().unwrap().send(Event::Progress(text));
        });
        let _ = tx.send(Event::Finished(result));
    });
    events
}

// ----- files ---------------------------------------------------------------

struct Source {
    data: Vec<u8>,
    /// Folder holding `dnd-minis/` and `dnd-maps/`; None for a file on its own.
    root: Option<PathBuf>,
    /// Folder the file lies in.
    folder: PathBuf,
    chosen: bool,
}

impl Source {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.data).into_owned()
    }
}

/// True for a path the catalog holds: relative, below the source folders, not hidden or compiled.
fn belongs(rel: &str) -> bool {
    let plain = !rel.contains('\\')
        && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))
        && !rel.split('/').any(|c| c.starts_with('.') || c == "__pycache__")
        && !rel.ends_with(".pyc");
    plain && ([FIGURES, MAPS, "dnd-maps/maps/"].iter().any(|d| rel.starts_with(d)) || DATA_FILES.contains(&rel))
}

/// Where a file lies in a source tree: (folder holding the tree, path in it).
fn in_tree(path: &Path) -> Option<(PathBuf, String)> {
    let parts: Vec<_> = path.components().collect();
    let at = parts.iter().rposition(|c| matches!(c, Component::Normal(n) if *n == "dnd-minis" || *n == "dnd-maps"))?;
    let rel: Vec<_> = parts[at..].iter().map(|c| c.as_os_str().to_string_lossy()).collect();
    Some((parts[..at].iter().collect(), rel.join("/"))).filter(|(_, rel)| belongs(rel))
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))?.collect::<std::io::Result<_>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "__pycache__" {
            continue;
        }
        if e.file_type()?.is_dir() {
            walk(&e.path(), out)?;
        } else {
            out.push(e.path());
        }
    }
    Ok(())
}

fn collect(paths: &[PathBuf], summary: &mut Summary) -> Result<BTreeMap<String, Source>> {
    let mut found = BTreeMap::new();
    for path in paths {
        let path = path.canonicalize().with_context(|| format!("cannot open {}", path.display()))?;
        let mut files = Vec::new();
        let is_dir = path.is_dir();
        if is_dir {
            walk(&path, &mut files)?;
        } else {
            files.push(path);
        }
        for file in files {
            let tree = in_tree(&file);
            let code = file.extension().is_some_and(|e| e == "py" || e == "yaml");
            if tree.is_none() && !code {
                if !is_dir {
                    summary.ignored.push(file_name(&file));
                }
                continue;
            }
            let data = fs::read(&file).with_context(|| format!("cannot read {}", file.display()))?;
            let (root, rel) = match tree {
                Some((root, rel)) => (Some(root), rel),
                // A file on its own says itself where it belongs.
                None => match block(&String::from_utf8_lossy(&data), &file_name(&file))?.filter(|b| belongs(&b.path)) {
                    Some(b) => (None, b.path),
                    None => {
                        if !is_dir {
                            summary.ignored.push(file_name(&file));
                        }
                        continue;
                    }
                },
            };
            let folder = file.parent().unwrap_or(Path::new("")).to_path_buf();
            found.insert(rel, Source { data, root, folder, chosen: true });
        }
    }
    Ok(found)
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The embedded block of a source file.
fn block(text: &str, name: &str) -> Result<Option<Block>> {
    let mut lines = text.lines().map(str::trim_end).skip_while(|l| *l != "# /// mesh_viewer").skip(1);
    let mut json = String::new();
    loop {
        match lines.next() {
            Some("# ///") => break,
            Some(l) if l.starts_with('#') => {
                json.push_str(&l[1..]);
                json.push('\n');
            }
            _ => return Ok(None),
        }
    }
    let block: Block = serde_json::from_str(&json).with_context(|| format!("the embedded tags of {name} cannot be read"))?;
    let good = |key: &str| !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    for id in block.items.iter().map(|i| i.id.as_str()) {
        if !matches!(id.split_once(':'), Some(("catalog" | "detail" | "village" | "maps", key)) if good(key)) {
            bail!("the embedded tags of {name} have a bad id: {id:?}");
        }
    }
    if let Some(n) = block.race.iter().chain(&block.class).find(|n| !good(&n.key)) {
        bail!("the embedded tags of {name} have a bad key: {:?}", n.key);
    }
    Ok(Some(block))
}

/// A source file without its embedded block.
fn code(data: &[u8]) -> &[u8] {
    let start = b"\n# /// mesh_viewer";
    let end = data.windows(start.len()).position(|w| w == start).unwrap_or(data.len());
    let last = data[..end].iter().rposition(|b| !b.is_ascii_whitespace());
    &data[..last.map_or(0, |i| i + 1)]
}

/// The docstring of a Python module on one line, as `build_index.py` stores it.
fn docstring(text: &str) -> String {
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    while rest.starts_with('#') {
        rest = rest.split_once('\n').map_or("", |(_, r)| r).trim_start();
    }
    let raw = rest.starts_with(['r', 'R']);
    let Some(body) = rest.trim_start_matches(['r', 'R']).strip_prefix("\"\"\"") else { return String::new() };
    let mut out = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        if body[i..].starts_with("\"\"\"") {
            break;
        }
        if c != '\\' || raw {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some((_, 'n' | 't' | '\n')) => out.push(' '),
            Some((_, e @ ('\\' | '"' | '\''))) => out.push(e),
            Some((_, e)) => out.extend(['\\', e]),
            None => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// An import statement of a Python file.
struct Import {
    /// `X` in `from X import a` or `import X`.
    module: Vec<String>,
    /// `a`: a module in the package X, or a name defined by it.
    names: Vec<String>,
}

fn imports(rel: &str, text: &str) -> Vec<Import> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim_start();
        let bare = |l: &str| l.split('#').next().unwrap_or("").to_string();
        let words = |s: &str| -> Vec<String> {
            s.split(',')
                .filter_map(|n| n.trim_matches(|c: char| c.is_whitespace() || "()\\;".contains(c)).split_whitespace().next())
                .map(String::from)
                .collect()
        };
        if let Some(rest) = line.strip_prefix("from ") {
            let mut rest = bare(rest);
            while (rest.contains('(') && !rest.contains(')')) || rest.trim_end().ends_with('\\') {
                rest = rest.trim_end().trim_end_matches('\\').to_string();
                let Some(next) = lines.next() else { break };
                rest.push_str(&bare(next));
            }
            if let Some((module, names)) = rest.split_once(" import ") {
                out.push(Import { module: module_path(rel, module.trim()), names: words(names) });
            }
        } else if let Some(rest) = line.strip_prefix("import ") {
            out.extend(words(&bare(rest)).iter().map(|m| Import { module: module_path(rel, m), names: Vec::new() }));
        }
    }
    out
}

/// Packages of dnd-minis/src.
const PACKAGES: [&str; 4] = ["detailed", "detailkit", "heroes", "village"];

/// `detailed.wolf` -> dnd-minis, src, detailed, wolf; dots at the start are relative to the file `rel`. Programs in
/// dnd-maps/src (trace_plans.py) load the packages of dnd-minis/src too.
fn module_path(rel: &str, module: &str) -> Vec<String> {
    let mut path: Vec<String> = rel.split('/').map(String::from).collect();
    path.pop();
    let dots = module.len() - module.trim_start_matches('.').len();
    if dots == 0 {
        path.truncate(2); // dnd-minis/src or dnd-maps/src
        if module.split('.').next().is_some_and(|m| PACKAGES.contains(&m)) {
            path = vec!["dnd-minis".into(), "src".into()];
        }
    } else {
        path.truncate(path.len().saturating_sub(dots - 1));
    }
    path.extend(module.split('.').filter(|m| !m.is_empty()).map(String::from));
    path
}

/// The program that builds what a file defines, with everything it loads.
fn program(rel: &str) -> &'static str {
    match rel {
        r if r.starts_with("dnd-maps/") => "dnd-maps/src/build_maps.py",
        r if r.starts_with("dnd-minis/src/village/") => "dnd-minis/src/build_village.py",
        r if r.starts_with("dnd-minis/src/heroes/") => "dnd-minis/src/build_heroes.py",
        r if r.starts_with("dnd-minis/src/detailed/") => "dnd-minis/src/build_detail.py",
        _ => "dnd-minis/src/catalog.py",
    }
}

/// Adds the files that the chosen ones need: from their tree where they have one, otherwise they must be in the
/// catalog already. A tree's programs and shared modules come along, so that they fit its figures.
fn add_needed(found: &mut BTreeMap<String, Source>, db: &Connection, summary: &mut Summary) -> Result<()> {
    let known: HashSet<String> = db.prepare("SELECT path FROM files WHERE kind = 'source'")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut missing = BTreeSet::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: Vec<(String, Option<PathBuf>)> = Vec::new();
    for (rel, s) in found.iter() {
        queue.push((rel.clone(), s.root.clone()));
        queue.push((program(rel).to_string(), s.root.clone()));
        if rel.starts_with(FIGURES) {
            // figtags.py runs after every export; embedded.py builds files that no roster lists.
            queue.extend(["figtags.py", "embedded.py"].map(|f| (format!("{FIGURES}{f}"), s.root.clone())));
        }
        // Fonts are unpacked for every build, footprints are read for maps.
        let data = DATA_FILES.iter().filter(|d| rel.starts_with("dnd-maps/") || !d.starts_with("dnd-maps/"));
        queue.extend(data.map(|d| (d.to_string(), s.root.clone())));
    }
    while let Some((rel, root)) = queue.pop() {
        if !seen.insert(rel.clone()) {
            continue;
        }
        let on_disk = root.as_ref().map(|r| r.join(&rel)).filter(|p| p.is_file());
        let text = match (found.get(&rel), on_disk) {
            (Some(s), _) => s.text(),
            (None, Some(path)) => {
                let data = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
                let folder = path.parent().unwrap_or(Path::new("")).to_path_buf();
                let s = Source { data, root: root.clone(), folder, chosen: false };
                let text = s.text();
                found.insert(rel.clone(), s);
                text
            }
            // The catalog's own files are complete; what they load is there.
            (None, None) if known.contains(&rel) => continue,
            (None, None) => {
                missing.insert(rel);
                continue;
            }
        };
        if !rel.ends_with(".py") {
            continue;
        }
        let exists = |p: &str| found.contains_key(p) || known.contains(p) || root.as_ref().is_some_and(|r| r.join(p).is_file());
        for import in imports(&rel, &text) {
            let base = import.module.join("/");
            let init = format!("{base}/__init__.py");
            let mut candidates = vec![format!("{base}.py"), init.clone()];
            candidates.extend((3..import.module.len()).map(|n| format!("{}/__init__.py", import.module[..n].join("/"))));
            candidates.extend(import.names.iter().map(|n| format!("{base}/{n}.py")));
            candidates.retain(|c| exists(c));
            // A package of ours without this module. Other names (numpy, words in a text) are not ours.
            let ours = import.module.len() > 2 && PACKAGES.contains(&import.module[2].as_str());
            if ours && import.module.len() > 3 && !exists(&format!("{base}.py")) && !exists(&init) {
                missing.insert(format!("{base}.py"));
            } else if ours && import.module.len() == 3 {
                let inits = found.get(&init).map(Source::text).or_else(|| {
                    read_file(db, &init).ok().map(|d| String::from_utf8_lossy(&d).into_owned())
                });
                let inits = inits.unwrap_or_default();
                for n in import.names.iter().filter(|n| !exists(&format!("{base}/{n}.py")) && !inits.contains(n.as_str())) {
                    missing.insert(format!("{base}/{n}.py"));
                }
            }
            queue.extend(candidates.into_iter().map(|c| (c, root.clone())));
        }
    }
    summary.missing = missing.into_iter().collect();
    Ok(())
}

// ----- catalog -------------------------------------------------------------

/// Opens the imported catalog for writing; the first time, it starts as a copy of `base` or empty.
fn open_catalog(path: &Path, base: Option<&Path>) -> Result<Connection> {
    if !path.exists() {
        let tmp = path.with_extension("sqlite.new");
        let _ = fs::remove_file(&tmp);
        match base {
            Some(base) => {
                fs::copy(base, &tmp).with_context(|| format!("cannot copy {} to {}", base.display(), tmp.display()))?;
                // The copy must be writable even if the original is not.
                let mut perm = fs::metadata(&tmp)?.permissions();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt as _;
                    perm.set_mode(perm.mode() | 0o600);
                }
                #[cfg(not(unix))]
                perm.set_readonly(false);
                fs::set_permissions(&tmp, perm)?;
            }
            None => {
                let db = Connection::open(&tmp)?;
                db.execute_batch(include_str!("../dnd/schema.sql"))?;
                db.execute_batch("INSERT INTO meta VALUES ('schema', '3'), ('source_commit', '')")?;
            }
        }
        fs::rename(&tmp, path)?;
    }
    let db = Connection::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let schema: Option<String> = db.query_row("SELECT value FROM meta WHERE key = 'schema'", [], |r| r.get(0)).ok();
    if schema.as_deref() != Some("3") {
        bail!("{} was made by another version of the program; move it away and import again", path.display());
    }
    db.execute_batch(
        "PRAGMA foreign_keys = OFF; -- items arrive in any order
         -- checksum of every file as it was imported, to skip what has not changed
         CREATE TABLE IF NOT EXISTS imported (path TEXT PRIMARY KEY, crc INTEGER NOT NULL, size INTEGER NOT NULL) WITHOUT ROWID;",
    )?;
    Ok(db)
}

type Mark = (u32, i64);

fn mark(data: &[u8]) -> Mark {
    let mut crc = flate2::Crc::new();
    crc.update(data);
    (crc.sum(), data.len() as i64)
}

fn shrink(data: &[u8]) -> Result<Vec<u8>> {
    let mut img = image::load_from_memory(data)?;
    if img.width().max(img.height()) > PREVIEW_PX {
        img = img.resize(PREVIEW_PX, PREVIEW_PX, image::imageops::FilterType::CatmullRom);
    }
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode_image(&img.to_rgb8())?;
    Ok(out)
}

/// (key, name, file) of the races or classes: those of `heroes/roster.py`, then files that name themselves.
fn hero_parts(db: &Connection, found: &BTreeMap<String, Source>, folder: &str) -> Result<Vec<(String, String, String)>> {
    let text = |rel: &str| match found.get(rel) {
        Some(s) => Some(s.text()),
        None => read_file(db, rel).ok().map(|d| String::from_utf8_lossy(&d).into_owned()),
    };
    let mut parts = BTreeMap::new();
    let mut inside = false;
    for line in text("dnd-minis/src/heroes/roster.py").unwrap_or_default().lines() {
        if line.starts_with(if folder == RACES { "RACES = {" } else { "CLASSES = {" }) {
            inside = true;
        } else if line.starts_with('}') {
            inside = false;
        } else if inside {
            // "half_elf": ("Half-Elf", "half_elf"),
            if let [_, key, _, name, _, module, _] = line.split('"').collect::<Vec<_>>()[..] {
                parts.insert(format!("{folder}{module}.py"), (key.to_string(), name.to_string()));
            }
        }
    }
    let mut stmt = db.prepare("SELECT path FROM files WHERE kind = 'source' AND path GLOB ?")?;
    let mut files: BTreeSet<String> = stmt.query_map([format!("{folder}*.py")], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    files.extend(found.keys().filter(|k| k.starts_with(folder)).cloned());
    parts.retain(|f, _| files.contains(f));
    for f in &files {
        if found.contains_key(f) || !parts.contains_key(f) {
            if let Some(b) = block(&text(f).unwrap_or_default(), f)? {
                if let Some(n) = if folder == RACES { b.race } else { b.class } {
                    parts.insert(f.clone(), (n.key, n.name));
                }
            }
        }
    }
    Ok(parts.into_iter().map(|(f, (k, n))| (k, n, f)).collect())
}

struct NewItem {
    script: &'static str,
    source: String,
    entry: Entry,
}

fn import(paths: &[PathBuf], catalog: &Path, base: Option<&Path>, progress: &(dyn Fn(String) + Sync)) -> Result<Summary> {
    let mut summary = Summary::default();
    progress("Import: reading files…".into());
    let mut found = collect(paths, &mut summary)?;
    if found.is_empty() {
        bail!("no D&D source files there. Choose figure, building or map files, or the folder that holds dnd-minis and dnd-maps");
    }
    let mut db = open_catalog(catalog, base)?;
    add_needed(&mut found, &db, &mut summary)?;

    let old_mark = |path: &str| -> Result<Option<Mark>> {
        Ok(db.query_row("SELECT crc, size FROM imported WHERE path = ?", [path], |r| Ok((r.get(0)?, r.get(1)?))).optional()?)
    };
    let mut changed: BTreeMap<&str, Mark> = BTreeMap::new();
    for (rel, s) in &found {
        let m = mark(&s.data);
        // A file that only came along is left alone if its code is the same: its items were not asked for.
        let same = old_mark(rel)? == Some(m) || !s.chosen && read_file(&db, rel).is_ok_and(|d| code(&d) == code(&s.data));
        if !same {
            changed.insert(rel, m);
        }
    }

    // Items of the files, whether changed or not: a preview may be new.
    let mut items: Vec<NewItem> = Vec::new();
    let mut tagged: BTreeSet<&str> = BTreeSet::new();
    let hero_file = |rel: &str| rel.starts_with(RACES) || rel.starts_with(CLASSES);
    for (rel, s) in found.iter().filter(|(rel, s)| s.chosen || changed.contains_key(rel.as_str())) {
        let text = s.text();
        let Some(b) = block(&text, rel)? else {
            let listed: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM items WHERE source = ?)", [rel], |r| r.get(0))?;
            if rel.starts_with("dnd-minis/src/detailed/") && text.contains("\nMETA = ") && !listed {
                summary.untagged.push(rel.clone());
            }
            continue;
        };
        tagged.insert(rel);
        for mut entry in b.items {
            let script = match entry.id.split(':').next() {
                Some("detail") => "detail",
                Some("village") => "village",
                Some("maps") => "maps",
                _ => "catalog",
            };
            entry.description.get_or_insert_with(|| docstring(&text));
            items.push(NewItem { script, source: rel.clone(), entry });
        }
    }
    if found.keys().any(|rel| hero_file(rel)) {
        let classes = hero_parts(&db, &found, CLASSES)?;
        for (rkey, rname, rfile) in hero_parts(&db, &found, RACES)? {
            let text = match found.get(&rfile) {
                Some(s) => s.text(),
                None => String::from_utf8_lossy(&read_file(&db, &rfile)?).into_owned(),
            };
            let description = docstring(&text);
            for (ckey, cname, cfile) in &classes {
                let touched = |f: &str| found.get(f).is_some_and(|s| s.chosen) || changed.contains_key(f);
                if !touched(&rfile) && !touched(cfile) {
                    continue;
                }
                let key = format!("{rkey}_{ckey}");
                let tags = [("race", rname.as_str()), ("role", cname.as_str()), ("environment", crate::catalog::ANY)];
                items.push(NewItem {
                    script: "heroes",
                    source: rfile.clone(),
                    entry: Entry {
                        id: format!("heroes:{key}"),
                        name: format!("{rname} {cname}"),
                        kind: "hero".into(),
                        size: None,
                        base_mm: None,
                        height_mm: None,
                        grid_w: None,
                        grid_h: None,
                        preview: Some(format!("dnd-minis/previews/heroes/{rkey}/{key}.jpg")),
                        description: Some(description.clone()),
                        hp: None,
                        hp_note: Some("Player character".into()),
                        armor_class: None,
                        challenge: None,
                        stat_block: None,
                        tags: tags.map(|(f, v)| (f.to_string(), vec![v.to_string()])).into(),
                        uses: BTreeMap::new(),
                    },
                });
            }
        }
    }

    // Pictures: in the tree, or beside a file on its own.
    let mut pictures: Vec<(String, PathBuf, Option<Mark>)> = Vec::new();
    let mut picture_paths = BTreeSet::new();
    for it in &items {
        let Some(p) = it.entry.preview.as_ref().filter(|p| picture_paths.insert(p.to_string())) else { continue };
        if !p.starts_with("dnd-minis/previews/") && !p.starts_with("dnd-maps/previews/") || p.split('/').any(|c| c == "..") {
            bail!("{}: bad preview path {p:?}", it.source);
        }
        let Some(s) = found.get(&it.source).or_else(|| found.values().find(|s| s.chosen)) else { continue };
        let file = match &s.root {
            Some(root) => root.join(p),
            None => s.folder.join(file_name(Path::new(p))),
        };
        if file.is_file() {
            pictures.push((p.clone(), file, old_mark(p)?));
        }
    }
    let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let ready: Mutex<Vec<(String, Mark, Vec<u8>)>> = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8);
    std::thread::scope(|s| -> Result<()> {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| -> Result<()> {
                    while let Some((path, file, old)) = pictures.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let data = fs::read(file).with_context(|| format!("cannot read {}", file.display()))?;
                        let m = mark(&data);
                        if *old != Some(m) {
                            let small = shrink(&data).with_context(|| format!("cannot read the picture {}", file.display()))?;
                            ready.lock().unwrap().push((path.clone(), m, small));
                        }
                        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                        if n % 20 == 0 || n == pictures.len() {
                            progress(format!("Import: pictures {n} of {}", pictures.len()));
                        }
                    }
                    Ok(())
                })
            })
            .collect();
        handles.into_iter().try_for_each(|h| h.join().unwrap_or_else(|_| bail!("reading the pictures stopped unexpectedly")))
    })?;

    let ready = ready.into_inner().unwrap();
    if changed.is_empty() && ready.is_empty() {
        return Ok(summary);
    }
    let new_pictures: HashSet<&str> = ready.iter().map(|(p, ..)| p.as_str()).collect();

    // Compressed before the transaction, which keeps readers waiting.
    progress("Import: writing the catalog…".into());
    let mut packed = Vec::new();
    for (rel, m) in &changed {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        z.write_all(&found[*rel].data)?;
        packed.push((*rel, *m, z.finish()?));
        summary.files += 1;
        summary.along += !found[*rel].chosen as usize;
    }

    let tx = db.transaction()?;
    {
        let mut file = tx.prepare("INSERT OR REPLACE INTO files (path, kind, zlib, size, data) VALUES (?, ?, ?, ?, ?)")?;
        let mut seen = tx.prepare("INSERT OR REPLACE INTO imported VALUES (?, ?, ?)")?;
        for (rel, m, data) in &packed {
            file.execute(params![rel, "source", true, m.1, data])?;
            seen.execute(params![rel, m.0, m.1])?;
        }
        for (path, m, data) in &ready {
            file.execute(params![path, "preview", false, data.len(), data])?;
            seen.execute(params![path, m.0, m.1])?;
        }

        // Items a file no longer has. A file without a block says nothing about its items.
        let new_ids: HashSet<&str> = items.iter().map(|i| i.entry.id.as_str()).collect();
        for rel in tagged.iter().filter(|r| changed.contains_key(**r) && !hero_file(r)) {
            let ids: Vec<String> = tx.prepare("SELECT id FROM items WHERE source = ?")?.query_map([rel], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            for id in ids.iter().filter(|id| !new_ids.contains(id.as_str())) {
                for sql in ["DELETE FROM item_tags WHERE item_id = ?", "DELETE FROM map_items WHERE map_id = ?", "DELETE FROM items WHERE id = ?"] {
                    tx.execute(sql, [id])?;
                }
            }
        }

        let has_file = |p: &str| tx.query_row("SELECT EXISTS (SELECT 1 FROM files WHERE path = ?)", [p], |r| r.get::<_, bool>(0));
        for NewItem { script, source, entry: e } in &items {
            let id = &e.id;
            let key = id.split_once(':').map_or("", |(_, k)| k);
            let preview = match &e.preview {
                Some(p) if has_file(p)? => Some(p),
                _ => None,
            };
            let known: bool = tx.query_row("SELECT EXISTS (SELECT 1 FROM items WHERE id = ?)", [id], |r| r.get(0))?;
            let touched = changed.contains_key(source.as_str()) || preview.is_some_and(|p| new_pictures.contains(p.as_str()));
            if !known {
                summary.added.push(e.name.clone());
            } else if touched {
                summary.updated.push(e.name.clone());
            }
            tx.execute(
                "INSERT OR REPLACE INTO items (id, script, key, name, kind, size, base_mm, height_mm, grid_w, grid_h, source, preview,
                     description, hp, hp_note, armor_class, challenge, stat_block)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    id, script, key, e.name, e.kind, e.size, e.base_mm, e.height_mm, e.grid_w, e.grid_h, source, preview,
                    e.description, e.hp, e.hp_note, e.armor_class, e.challenge, e.stat_block
                ],
            )?;
            tx.execute("DELETE FROM item_tags WHERE item_id = ?", [id])?;
            for (facet, values) in &e.tags {
                for v in values {
                    let v = v.trim().to_lowercase();
                    tx.execute("INSERT OR IGNORE INTO tags (facet, value) VALUES (?, ?)", [facet, &v])?;
                    tx.execute(
                        "INSERT OR IGNORE INTO item_tags SELECT ?, id, 'embedded in the file' FROM tags WHERE facet = ? AND value = ?",
                        [id, facet, &v],
                    )?;
                }
            }
            tx.execute("DELETE FROM map_items WHERE map_id = ?", [id])?;
            for (other, n) in &e.uses {
                tx.execute("INSERT INTO map_items VALUES (?, ?, ?)", params![id, other, n])?;
            }
        }
        // A baseline figure gives way to its detailed version.
        tx.execute_batch(
            "UPDATE items SET superseded_by = (SELECT d.id FROM items d WHERE d.id = 'detail:' || items.key) WHERE script = 'catalog'",
        )?;
    }
    tx.commit()?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::previews::Picture;
    use crate::catalog::Catalog;

    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Dir {
            let d = std::env::temp_dir().join(format!("mesh_viewer_import_test_{}_{name}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Dir(d.canonicalize().unwrap())
        }

        fn write(&self, rel: &str, text: &str) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        }

        fn picture(&self, rel: &str, px: u32) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            image::RgbImage::from_pixel(px, px, image::Rgb([90, 120, 60])).save(p).unwrap();
        }

        fn run(&self, paths: &[PathBuf]) -> Result<Summary> {
            import(paths, &self.0.join("catalog.sqlite"), None, &|_| {})
        }

        fn open(&self) -> Catalog {
            Catalog::open(&self.0.join("catalog.sqlite"), &self.0.join("user.sqlite")).unwrap()
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn figure(key: &str, name: &str, env: &str, code: &str) -> String {
        format!(
            "\"\"\"{name}: a\n  test \\\"figure\\\".\"\"\"\n{code}\nMETA = {{}}\n\n\n# /// mesh_viewer\n\
             # {{\"path\": \"dnd-minis/src/detailed/{key}.py\",\n#  \"items\": [\n\
             #   {{\"id\": \"detail:{key}\", \"name\": \"{name}\", \"kind\": \"monster\", \"size\": \"M\", \"hp\": 7,\n\
             #    \"preview\": \"dnd-minis/previews/detail/{key}.jpg\", \"tags\": {{\"environment\": [\"{env}\"]}}}}\n#  ]}}\n# ///\n"
        )
    }

    fn tree(d: &Dir) {
        for (rel, text) in [
            ("build_detail.py", "import tagging\nfrom detailkit.engrave import (\n    HP,  # text\n    engrave)\n"),
            ("tagging.py", ""),
            ("figtags.py", ""),
            ("embedded.py", ""),
            ("catalog.py", ""),
            ("detailkit/__init__.py", ""),
            ("detailkit/engrave.py", "from . import config\n"),
            ("detailkit/config.py", ""),
            ("detailkit/unused.py", ""),
            ("detailed/__init__.py", ""),
            ("detailed/parts.py", "FUR = 1\n"),
        ] {
            d.write(&format!("tree/dnd-minis/src/{rel}"), text);
        }
        for font in &DATA_FILES[1..] {
            d.write(&format!("tree/{font}"), "");
        }
        d.write("tree/dnd-minis/src/detailed/newt.py", &figure("newt", "Newt", "swamp", "from detailed import parts"));
        d.write("tree/dnd-minis/src/detailed/toad.py", &figure("toad", "Toad", "swamp", ""));
        d.picture("tree/dnd-minis/previews/detail/newt.jpg", 1200);
    }

    #[test]
    fn adds_and_updates_files_one_by_one() {
        let d = Dir::new("single");
        tree(&d);
        let newt = d.0.join("tree/dnd-minis/src/detailed/newt.py");
        let s = d.run(&[newt.clone()]).unwrap();
        assert_eq!((s.added.as_slice(), s.updated.len(), s.missing.len()), (&["Newt".to_string()][..], 0, 0), "{s:?}");
        let c = d.open();
        assert_eq!(c.items.len(), 1, "the toad was not chosen");
        let it = &c.items[0];
        assert_eq!((it.id.as_str(), it.hp, it.description.as_str()), ("detail:newt", Some(7), "Newt: a test \"figure\"."));
        assert!(it.tags.contains(&("environment".into(), "swamp".into())) && it.tags.contains(&("size".into(), "medium".into())));
        let db = crate::catalog::open_index(&c.index).unwrap();
        let picture = image::load_from_memory(&read_file(&db, it.preview.as_deref().unwrap()).unwrap()).unwrap();
        assert_eq!(picture.width(), PREVIEW_PX);
        // The program and the modules it loads came along, others did not.
        for (rel, there) in [("build_detail.py", true), ("detailkit/config.py", true), ("detailed/parts.py", true), ("detailkit/unused.py", false), ("detailed/toad.py", false)] {
            assert_eq!(read_file(&db, &format!("{FIGURES}{rel}")).is_ok(), there, "{rel}");
        }
        drop(db);

        let time = || fs::metadata(d.0.join("catalog.sqlite")).unwrap().modified().unwrap();
        let before = time();
        let s = d.run(&[newt.clone()]).unwrap();
        assert!(s.files == 0 && s.added.is_empty() && s.updated.is_empty() && before == time(), "{s:?}");

        // Changed tags replace the old ones; the next figure joins the first.
        d.write("tree/dnd-minis/src/detailed/newt.py", &figure("newt", "Great Newt", "caves", ""));
        d.run(&[newt]).unwrap();
        // Of the files that come along, only changed code counts.
        d.write("tree/dnd-minis/src/detailkit/config.py", "\n\n# /// mesh_viewer\n# {\"path\": \"dnd-minis/src/detailkit/config.py\"}\n# ///\n");
        let s = d.run(&[d.0.join("tree/dnd-minis/src/detailed/toad.py")]).unwrap();
        assert_eq!(s.files, 1, "only the toad is new: {s:?}");
        let c = d.open();
        assert_eq!(c.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["Great Newt", "Toad"]);
        assert_eq!(c.items[0].values("environment").collect::<Vec<_>>(), ["caves"]);
    }

    #[test]
    fn modules_of_the_other_folder() {
        let of = |rel: &str, text: &str| imports(rel, text).iter().map(|i| i.module.join("/")).collect::<Vec<_>>();
        let text = "    from village.buildings import BUILDINGS\n    from detailkit import config\nimport artkit\nfrom maplib.x import y\n";
        assert_eq!(
            of("dnd-maps/src/trace_plans.py", text),
            ["dnd-minis/src/village/buildings", "dnd-minis/src/detailkit", "dnd-maps/src/artkit", "dnd-maps/src/maplib/x"]
        );
        assert_eq!(of("dnd-minis/src/village/a.py", "from .b import c\nfrom detailed import d\n"), ["dnd-minis/src/village/b", "dnd-minis/src/detailed"]);
    }

    #[test]
    fn a_file_on_its_own() {
        let d = Dir::new("alone");
        tree(&d);
        let alone = d.write("download/whatever (1).py", &figure("eel", "Eel", "water", "from detailed.fins import FIN"));
        d.picture("download/eel.jpg", 50);
        let s = d.run(&[alone.clone()]).unwrap();
        assert!(s.missing.contains(&"dnd-minis/src/build_detail.py".to_string()), "{s:?}");
        d.run(&[d.0.join("tree")]).unwrap();
        let s = d.run(&[alone, d.write("download/notes.txt", "")]).unwrap();
        assert_eq!((s.missing, s.ignored), (vec!["dnd-minis/src/detailed/fins.py".to_string()], vec!["notes.txt".to_string()]));
        let c = d.open();
        assert_eq!(c.items.len(), 3);
        assert_eq!(c.items[0].preview.as_deref(), Some("dnd-minis/previews/detail/eel.jpg"));
    }

    #[test]
    fn heroes_are_every_race_with_every_class() {
        let d = Dir::new("heroes");
        tree(&d);
        d.write("tree/dnd-minis/src/build_heroes.py", "from heroes.roster import CLASSES\n");
        d.write("tree/dnd-minis/src/heroes/roster.py", "CLASSES = {\n    \"bard\": (\"Bard\", \"bard\"),\n}\n\nRACES = {\n    \"half_elf\": (\"Half-Elf\", \"half_elf\"),\n}\n");
        for f in ["__init__", "classes/bard", "races/half_elf"] {
            d.write(&format!("tree/dnd-minis/src/heroes/{f}.py"), "\"\"\"Kit.\"\"\"\n");
        }
        assert_eq!(d.run(&[d.0.join("tree")]).unwrap().added.len(), 3);
        // Not in the roster.
        let monk = "# /// mesh_viewer\n# {\"path\": \"dnd-minis/src/heroes/classes/monk.py\", \"class\": {\"key\": \"monk\", \"name\": \"Monk\"}}\n# ///\n";
        let s = d.run(&[d.write("monk.py", monk)]).unwrap();
        assert_eq!(s.added, ["Half-Elf Monk"]);
        let model = |id| {
            let c = d.open();
            c.items[c.index_of(id).unwrap()].model.clone()
        };
        assert_eq!(model("heroes:half_elf_monk"), None);
        // Drawn by this program once both the race and the class are handed to Rust.
        let elf = "# /// mesh_viewer\n# {\"path\": \"dnd-minis/src/heroes/races/half_elf.py\", \"race\": {\"key\": \"half_elf\", \"name\": \"Half-Elf\"}}\n# ///\n";
        d.run(&[d.write("half_elf.py", &format!("class HalfElf:\n    RUST = True\n    COLOR = (1, 2, 3)\n\n{elf}"))]).unwrap();
        assert_eq!(model("heroes:half_elf_monk"), None);
        d.run(&[d.write("monk.py", &format!("class Monk:\n    RUST = True\n\n{monk}"))]).unwrap();
        assert_eq!(model("heroes:half_elf_monk"), Some(("hero-half_elf_monk".to_string(), [1, 2, 3])));
        assert_eq!(model("heroes:half_elf_bard"), None);
    }

    #[test]
    fn refuses_bad_files() {
        let d = Dir::new("bad");
        for (what, from, to) in [("path", "dnd-minis/src/detailed/eel.py", "../../eel.py"), ("id", "detail:eel", "detail:--eel"), ("json", "\"hp\": 7", "\"hp\": seven")] {
            let p = d.write(&format!("{what}.py"), &figure("eel", "Eel", "water", "").replace(from, to));
            assert!(d.run(&[p]).is_err(), "{what}");
        }
        assert!(!belongs("dnd-minis/src/../../x.py") && !belongs("/dnd-minis/src/x.py") && !belongs("dnd-minis/README.md"));
    }

    /// Every source file here, into an empty catalog and into a copy of dnd/catalog.sqlite. Slow without --release:
    /// cargo test --release -- --ignored whole_tree
    #[test]
    #[ignore]
    fn whole_tree() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let d = Dir::new("tree");
        let s = d.run(&["dnd-minis", "dnd-maps"].map(|f| repo.join(f))).unwrap();
        assert!(s.missing.is_empty() && s.untagged.is_empty(), "{s:?}");
        let c = d.open();
        let db = crate::catalog::open_index(&c.index).unwrap();
        for it in &c.items {
            assert!(it.values("environment").next().is_some(), "{} has no environment", it.id);
            match it.picture() {
                Some(Picture::Stored(p)) => assert!(read_file(&db, p).is_ok(), "{p}"),
                Some(Picture::Model(..)) => {}
                None => panic!("{} has no picture", it.id),
            }
        }
        let copy = d.0.join("copy.sqlite");
        let wolf = repo.join("dnd-minis/src/detailed/wolf.py");
        let s = import(&[wolf], &copy, Some(&repo.join("dnd/catalog.sqlite")), &|_| {}).unwrap();
        assert!(s.updated.contains(&"Wolf".to_string()) && s.missing.is_empty(), "{s:?}");
        if let Some(keep) = std::env::var_os("MESH_VIEWER_KEEP_IMPORT") {
            fs::copy(d.0.join("catalog.sqlite"), Path::new(&keep).join("tree.sqlite")).unwrap();
            fs::copy(copy, Path::new(&keep).join("copy.sqlite")).unwrap();
        }
    }
}
