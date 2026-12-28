//! Model library: a parent folder scanned recursively for STL / 3MF files,
//! with tags stored in a JSON file in that folder, and file operations
//! (move, rename, new folder) that keep the tags in step.

use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Tag file kept in the library's root folder. Keys are paths relative to the root.
pub const TAG_FILE: &str = ".mesh_viewer_tags.json";
/// Format of the tag file. Files of a later version are not read.
const TAG_VERSION: u32 = 1;

const MAX_DEPTH: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Stl,
    ThreeMf,
}

impl Format {
    pub fn from_path(path: &Path) -> Option<Format> {
        let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
        match ext.as_str() {
            "stl" => Some(Format::Stl),
            "3mf" => Some(Format::ThreeMf),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Format::Stl => "STL",
            Format::ThreeMf => "3MF",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    /// Path relative to the library root, with '/' separators.
    pub rel: String,
    /// File name including extension.
    pub name: String,
    /// Folder relative to the root ("" for the root itself).
    pub folder: String,
    pub format: Format,
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// Lower-case copy of `rel`, for filtering.
    rel_lower: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortKey {
    Name,
    Folder,
    Size,
    Modified,
}

impl SortKey {
    pub const ALL: [SortKey; 4] = [SortKey::Name, SortKey::Folder, SortKey::Size, SortKey::Modified];
    pub fn label(self) -> &'static str {
        match self {
            SortKey::Name => "Name",
            SortKey::Folder => "Folder",
            SortKey::Size => "Size",
            SortKey::Modified => "Modified",
        }
    }
}

/// Everything that decides which entries are listed and in which order.
#[derive(Clone, PartialEq, Debug)]
pub struct Filter {
    /// Free text. Space-separated terms must all match; a term starting with '#' matches tags only.
    pub text: String,
    /// Entries must carry every one of these tags.
    pub tags: BTreeSet<String>,
    pub untagged_only: bool,
    /// Only entries in this folder or below it. None = whole library.
    pub folder: Option<String>,
    pub show_stl: bool,
    pub show_3mf: bool,
    pub sort: SortKey,
    pub descending: bool,
}

impl Default for Filter {
    fn default() -> Self {
        Filter {
            text: String::new(),
            tags: BTreeSet::new(),
            untagged_only: false,
            folder: None,
            show_stl: true,
            show_3mf: true,
            sort: SortKey::Name,
            descending: false,
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct TagFile {
    version: u32,
    files: BTreeMap<String, BTreeSet<String>>,
}

pub struct Library {
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    /// Every folder under the root, relative, '/'-separated, sorted. Includes "" (the root).
    pub folders: Vec<String>,
    tags: BTreeMap<String, BTreeSet<String>>,
    /// The tag file is there but could not be read: `save_tags` sets it aside instead of replacing it.
    tags_unread: bool,
    /// Something the user has to know about the tag file.
    notice: Option<String>,
    /// Bumped on every change to entries or tags, so cached views can refresh.
    pub generation: u64,
}

impl Library {
    pub fn open(root: &Path) -> Result<Library> {
        let root = root
            .canonicalize()
            .with_context(|| format!("cannot open folder {}", root.display()))?;
        if !root.is_dir() {
            bail!("{} is not a folder", root.display());
        }
        let mut lib = Library {
            root,
            entries: Vec::new(),
            folders: Vec::new(),
            tags: BTreeMap::new(),
            tags_unread: false,
            notice: None,
            generation: 0,
        };
        lib.load_tags();
        lib.rescan();
        Ok(lib)
    }

    pub fn display_name(&self) -> String {
        self.root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.root.display().to_string())
    }

    // ----- scanning -------------------------------------------------------

    pub fn rescan(&mut self) {
        let mut entries = Vec::new();
        let mut folders = vec![String::new()];
        scan_dir(&self.root, &self.root, 0, &mut entries, &mut folders);
        entries.sort_by(|a: &Entry, b: &Entry| a.rel_lower.cmp(&b.rel_lower));
        folders.sort_by_key(|f| f.to_lowercase());
        self.entries = entries;
        self.folders = folders;
        self.generation += 1;
    }

    pub fn rel_path(&self, path: &Path) -> Option<String> {
        let canonical;
        let rel = match path.strip_prefix(&self.root) {
            Ok(r) => r,
            Err(_) => {
                // The path may reach the library through a symlink (on macOS
                // /var is /private/var). Canonicalize the parent, because the
                // file itself may not exist yet.
                let parent = path.parent()?.canonicalize().ok()?;
                canonical = parent.join(path.file_name()?);
                canonical.strip_prefix(&self.root).ok()?
            }
        };
        let parts: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        Some(parts.join("/"))
    }

    pub fn abs_path(&self, rel: &str) -> PathBuf {
        if rel.is_empty() {
            return self.root.clone();
        }
        let mut p = self.root.clone();
        for part in rel.split('/') {
            p.push(part);
        }
        p
    }

    pub fn entry(&self, path: &Path) -> Option<&Entry> {
        self.entries.iter().find(|e| e.path == path)
    }

    // ----- filtering ------------------------------------------------------

    /// Indices into `entries` that pass the filter, in display order.
    pub fn filtered(&self, filter: &Filter) -> Vec<usize> {
        let terms: Vec<String> = filter
            .text
            .split_whitespace()
            .map(|t| t.to_lowercase())
            .collect();
        let folder_prefix = filter.folder.as_ref().map(|f| {
            if f.is_empty() {
                String::new()
            } else {
                format!("{}/", f.to_lowercase())
            }
        });
        let empty = BTreeSet::new();

        let mut out: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                match e.format {
                    Format::Stl if !filter.show_stl => return false,
                    Format::ThreeMf if !filter.show_3mf => return false,
                    _ => {}
                }
                if let Some(prefix) = &folder_prefix {
                    if !e.rel_lower.starts_with(prefix.as_str()) {
                        return false;
                    }
                }
                let tags = self.tags.get(&e.rel).unwrap_or(&empty);
                if filter.untagged_only && !tags.is_empty() {
                    return false;
                }
                if !filter.tags.iter().all(|t| tags.contains(t)) {
                    return false;
                }
                terms.iter().all(|term| {
                    if let Some(tag_term) = term.strip_prefix('#') {
                        tags.iter().any(|t| t.to_lowercase().contains(tag_term))
                    } else {
                        e.rel_lower.contains(term.as_str())
                            || tags.iter().any(|t| t.to_lowercase().contains(term.as_str()))
                    }
                })
            })
            .map(|(i, _)| i)
            .collect();

        let entries = &self.entries;
        out.sort_by(|&a, &b| {
            let (ea, eb) = (&entries[a], &entries[b]);
            let ord = match filter.sort {
                SortKey::Name => ea.name.to_lowercase().cmp(&eb.name.to_lowercase()),
                SortKey::Folder => ea.rel_lower.cmp(&eb.rel_lower),
                SortKey::Size => ea.size.cmp(&eb.size),
                SortKey::Modified => ea.modified.cmp(&eb.modified),
            };
            let ord = ord.then_with(|| ea.rel_lower.cmp(&eb.rel_lower));
            if filter.descending {
                ord.reverse()
            } else {
                ord
            }
        });
        out
    }

    // ----- tags -----------------------------------------------------------

    pub fn tags_of(&self, entry: &Entry) -> Option<&BTreeSet<String>> {
        self.tags.get(&entry.rel).filter(|t| !t.is_empty())
    }

    /// All tags used by files that exist in the library, with how many files carry each.
    pub fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for e in &self.entries {
            if let Some(tags) = self.tags.get(&e.rel) {
                for t in tags {
                    *counts.entry(t.as_str()).or_default() += 1;
                }
            }
        }
        let mut v: Vec<(String, usize)> =
            counts.into_iter().map(|(t, n)| (t.to_string(), n)).collect();
        v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        v
    }

    /// Cleans up a typed tag and reuses the spelling of an existing tag that
    /// differs only in case, so "Bracket" and "bracket" do not both appear.
    fn normalize_tag(&self, tag: &str) -> Option<String> {
        let tag = clean_tag(tag)?;
        let lower = tag.to_lowercase();
        for set in self.tags.values() {
            if let Some(existing) = set.iter().find(|t| t.to_lowercase() == lower) {
                return Some(existing.clone());
            }
        }
        Some(tag)
    }

    pub fn add_tag(&mut self, paths: &[PathBuf], tag: &str) -> Result<()> {
        let Some(tag) = self.normalize_tag(tag) else {
            return Ok(());
        };
        for p in paths {
            if let Some(rel) = self.rel_path(p) {
                self.tags.entry(rel).or_default().insert(tag.clone());
            }
        }
        self.generation += 1;
        self.save_tags()
    }

    /// Adds different tags to different files and saves once.
    pub fn add_tags(&mut self, list: &[(PathBuf, Vec<String>)]) -> Result<()> {
        for (path, tags) in list {
            let Some(rel) = self.rel_path(path) else { continue };
            for tag in tags.iter().filter_map(|t| self.normalize_tag(t)).collect::<Vec<_>>() {
                self.tags.entry(rel.clone()).or_default().insert(tag);
            }
        }
        self.generation += 1;
        self.save_tags()
    }

    pub fn remove_tag(&mut self, paths: &[PathBuf], tag: &str) -> Result<()> {
        for p in paths {
            if let Some(rel) = self.rel_path(p) {
                if let Some(set) = self.tags.get_mut(&rel) {
                    set.remove(tag);
                    if set.is_empty() {
                        self.tags.remove(&rel);
                    }
                }
            }
        }
        self.generation += 1;
        self.save_tags()
    }

    /// Renames a tag on every file that carries it. Returns the new tag as it is stored: in the spelling of an
    /// existing tag, unless only the case of `old` changes. None: `new` is empty, and nothing was renamed.
    pub fn rename_tag(&mut self, old: &str, new: &str) -> Result<Option<String>> {
        let Some(new) = clean_tag(new) else { return Ok(None) };
        let new = if new.to_lowercase() == old.to_lowercase() { new } else { self.normalize_tag(&new).unwrap_or(new) };
        if new == old {
            return Ok(Some(new));
        }
        for set in self.tags.values_mut() {
            if set.remove(old) {
                set.insert(new.clone());
            }
        }
        self.generation += 1;
        self.save_tags()?;
        Ok(Some(new))
    }

    fn load_tags(&mut self) {
        let path = self.root.join(TAG_FILE);
        match read_tags(&path) {
            Ok(tags) => self.tags = tags,
            Err(e) => {
                self.tags_unread = true;
                self.notice = Some(format!(
                    "The tags of this library could not be read: {}: {e:#}. Correct the file and open the library again. \
                     If you change tags or move files before that, the file is kept under another name.",
                    path.display()
                ));
            }
        }
    }

    /// A message about the tag file that was not shown yet.
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    fn save_tags(&mut self) -> Result<()> {
        let path = self.root.join(TAG_FILE);
        let file = TagFile {
            version: TAG_VERSION,
            files: self
                .tags
                .iter()
                .filter(|(_, t)| !t.is_empty())
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        };
        let text = serde_json::to_string_pretty(&file)?;
        // Write to a temporary file first, so a crash never leaves a half-written tag file.
        let tmp = self.root.join(format!("{TAG_FILE}.tmp"));
        std::fs::write(&tmp, text).with_context(|| format!("cannot write {}", tmp.display()))?;
        if self.tags_unread {
            if let Some(kept) = set_aside(&path)? {
                self.notice = Some(format!(
                    "The tag file that could not be read is now {}. New tags go to a new file.",
                    kept.display()
                ));
            }
            self.tags_unread = false;
        }
        std::fs::rename(&tmp, &path).with_context(|| format!("cannot write {}", path.display()))?;
        Ok(())
    }

    /// Moves the tags of a file that was moved or renamed.
    fn retarget_tags(&mut self, old: &Path, new: &Path) {
        let Some(old_rel) = self.rel_path(old) else { return };
        if let Some(tags) = self.tags.remove(&old_rel) {
            if let Some(new_rel) = self.rel_path(new) {
                self.tags.entry(new_rel).or_default().extend(tags);
            }
        }
    }

    // ----- file operations ------------------------------------------------

    /// Moves files into `dest_dir`. Never overwrites. Returns (old, new) for
    /// every file that moved, and one message per file that did not.
    pub fn move_files(&mut self, paths: &[PathBuf], dest_dir: &Path) -> (Vec<(PathBuf, PathBuf)>, Vec<String>) {
        let mut moved = Vec::new();
        let mut errors = Vec::new();
        for src in paths {
            let Some(name) = src.file_name() else { continue };
            let dest = dest_dir.join(name);
            if dest == *src {
                continue;
            }
            match move_file(src, &dest) {
                Ok(()) => {
                    self.retarget_tags(src, &dest);
                    moved.push((src.clone(), dest));
                }
                Err(e) => errors.push(format!("{}: {e:#}", name.to_string_lossy())),
            }
        }
        if !moved.is_empty() {
            if let Err(e) = self.save_tags() {
                errors.push(format!("{e:#}"));
            }
            self.rescan();
        }
        (moved, errors)
    }

    /// Renames a file in place, keeping its extension if the new name has none.
    pub fn rename(&mut self, path: &Path, new_name: &str) -> Result<PathBuf> {
        let new_name = new_name.trim();
        if new_name.is_empty() || new_name.contains('/') || new_name.contains('\\') {
            bail!("invalid file name");
        }
        let mut new_name = new_name.to_string();
        if Format::from_path(Path::new(&new_name)).is_none() {
            if let Some(ext) = path.extension() {
                new_name = format!("{new_name}.{}", ext.to_string_lossy());
            }
        }
        let dest = path
            .parent()
            .ok_or_else(|| anyhow!("file has no parent folder"))?
            .join(&new_name);
        if dest == path {
            return Ok(dest);
        }
        move_file(path, &dest)?;
        self.retarget_tags(path, &dest);
        self.save_tags()?;
        self.rescan();
        Ok(dest)
    }

    /// Creates a folder `name` (may be nested, "a/b") inside the library folder `parent_rel`.
    pub fn create_folder(&mut self, parent_rel: &str, name: &str) -> Result<PathBuf> {
        let parts: Vec<&str> = name.trim().split('/').map(str::trim).collect();
        if parts.iter().any(|p| p.is_empty() || p.starts_with('.') || p.contains('\\')) {
            bail!("invalid folder name");
        }
        let mut dir = self.abs_path(parent_rel);
        for p in parts {
            dir.push(p);
        }
        if dir.exists() {
            bail!("{} already exists", dir.display());
        }
        std::fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
        self.rescan();
        Ok(dir)
    }
}

/// Reads a tag file. No file means no tags; a file that cannot be used is an error.
fn read_tags(path: &Path) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e.into()),
    };
    let file: TagFile = serde_json::from_str(&text)?;
    if file.version > TAG_VERSION {
        bail!("it was written by a newer version of this program (format {})", file.version);
    }
    Ok(file.files)
}

/// Renames a tag file that could not be read to a free name. Returns the new name, or None if the file is gone.
fn set_aside(path: &Path) -> Result<Option<PathBuf>> {
    let kept = (1..)
        .map(|n| path.with_file_name(format!("{TAG_FILE}.unreadable-{n}")))
        .find(|p| p.symlink_metadata().is_err())
        .expect("a free number");
    match std::fs::rename(path, &kept) {
        Ok(()) => Ok(Some(kept)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| {
            format!("tags not saved: {} could not be read, and it cannot be renamed to keep it", path.display())
        }),
    }
}

/// Moves one file, refusing to overwrite. Falls back to copy + delete when a
/// plain rename fails (for example across drives).
fn move_file(src: &Path, dest: &Path) -> Result<()> {
    if is_same_file(src, dest) {
        // Never copy + delete here: that would delete the only copy.
        return std::fs::rename(src, dest).with_context(|| format!("cannot rename to {}", dest.display()));
    }
    if dest.symlink_metadata().is_ok() {
        bail!("{} already exists", dest.display());
    }
    if std::fs::rename(src, dest).is_ok() {
        return Ok(());
    }
    copy_and_delete(src, dest, |a, b| std::fs::copy(a, b).map(|_| ()), |p| std::fs::remove_file(p))
}

/// True if `dest` is `src` under another spelling: "Wolf.stl" for "wolf.stl" on a file system that ignores case.
fn is_same_file(src: &Path, dest: &Path) -> bool {
    let is_link = |p: &Path| p.symlink_metadata().map_or(true, |m| m.file_type().is_symlink());
    if is_link(src) || is_link(dest) {
        return false; // a link to the other file is a file of its own
    }
    matches!((src.canonicalize(), dest.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// The copy gets its name only when it is complete, and goes away again if the original cannot be deleted: after an
/// error everything is as it was.
fn copy_and_delete(
    src: &Path,
    dest: &Path,
    copy: impl Fn(&Path, &Path) -> std::io::Result<()>,
    delete: impl Fn(&Path) -> std::io::Result<()>,
) -> Result<()> {
    // Names with a leading dot are not listed in the library.
    let part = dest.with_file_name(format!(".mesh_viewer_move_{}.part", std::process::id()));
    if let Err(e) = copy(src, &part).and_then(|_| std::fs::rename(&part, dest)) {
        let _ = std::fs::remove_file(&part);
        return Err(e).with_context(|| format!("cannot copy to {}", dest.display()));
    }
    if let Err(e) = delete(src) {
        // Give up the copy only while the original is certainly there.
        if src.symlink_metadata().is_err() {
            bail!("copied to {}, but the original cannot be reached any more: {e}", dest.display());
        }
        if std::fs::remove_file(dest).is_err() {
            bail!("copied to {}, but could not remove the original: {e}", dest.display());
        }
        bail!("not moved, because the original cannot be removed: {e}");
    }
    Ok(())
}

fn scan_dir(root: &Path, dir: &Path, depth: usize, entries: &mut Vec<Entry>, folders: &mut Vec<String>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(read) = std::fs::read_dir(dir) else { return };
    for item in read.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        // file_type() does not follow symlinks, so linked folders cannot cause loops.
        let Ok(ft) = item.file_type() else { continue };
        let path = item.path();
        let rel = match path.strip_prefix(root) {
            Ok(r) => r
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/"),
            Err(_) => continue,
        };
        if ft.is_dir() {
            folders.push(rel);
            scan_dir(root, &path, depth + 1, entries, folders);
        } else if ft.is_file() || ft.is_symlink() {
            let Some(format) = Format::from_path(&path) else { continue };
            let meta = std::fs::metadata(&path).ok();
            if meta.as_ref().map(|m| !m.is_file()).unwrap_or(true) {
                continue;
            }
            let folder = rel.rsplit_once('/').map(|(f, _)| f.to_string()).unwrap_or_default();
            entries.push(Entry {
                rel_lower: rel.to_lowercase(),
                path,
                rel,
                name,
                folder,
                format,
                size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                modified: meta.and_then(|m| m.modified().ok()),
            });
        }
    }
}

/// A typed tag without extra spaces and the leading '#'. None if nothing is left.
pub fn clean_tag(tag: &str) -> Option<String> {
    let tag = tag.split_whitespace().collect::<Vec<_>>().join(" ");
    let tag = tag.trim_start_matches('#').trim_start();
    (!tag.is_empty()).then(|| tag.to_string())
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// "5 min ago", "3 days ago", or a UTC date for anything older than a month.
pub fn format_age(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return "unknown".into() };
    let Ok(age) = SystemTime::now().duration_since(t) else { return "just now".into() };
    let s = age.as_secs();
    match s {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", s / 60),
        3600..=86_399 => format!("{} h ago", s / 3600),
        86_400..=2_591_999 => format!("{} days ago", s / 86_400),
        _ => {
            let secs = t
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
            format!("{y:04}-{m:02}-{d:02}")
        }
    }
}

/// Days since 1970-01-01 to (year, month, day). Howard Hinnant's algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Shows a file in Finder / Explorer / the file manager.
pub fn reveal_in_file_manager(path: &Path) {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let r = std::process::Command::new("xdg-open")
        .arg(path.parent().unwrap_or(path))
        .spawn();
    if let Err(e) = r {
        eprintln!("could not open file manager: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_test_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub/deeper")).unwrap();
        std::fs::create_dir_all(dir.join(".hidden")).unwrap();
        for f in ["a.stl", "B.3MF", "notes.txt", "sub/c.stl", "sub/deeper/d.stl", ".hidden/e.stl"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        dir
    }

    #[test]
    fn scan_filter_tags_move() {
        let dir = scratch("lib");
        let mut lib = Library::open(&dir).unwrap();
        let names: Vec<&str> = lib.entries.iter().map(|e| e.rel.as_str()).collect();
        assert_eq!(names, ["a.stl", "B.3MF", "sub/c.stl", "sub/deeper/d.stl"]);
        assert!(lib.folders.contains(&"sub/deeper".to_string()));

        let c = lib.abs_path("sub/c.stl");
        let d = lib.abs_path("sub/deeper/d.stl");
        lib.add_tag(&[c.clone(), d.clone()], "Bracket").unwrap();
        lib.add_tag(&[d.clone()], "bracket").unwrap(); // reuses existing spelling
        lib.add_tag(&[d.clone()], "  PETG ").unwrap();

        let mut f = Filter::default();
        f.tags.insert("Bracket".into());
        assert_eq!(lib.filtered(&f).len(), 2);
        f.text = "#pet".into();
        assert_eq!(lib.filtered(&f).len(), 1);

        let mut f = Filter::default();
        f.folder = Some("sub".into());
        assert_eq!(lib.filtered(&f).len(), 2);
        f.untagged_only = true;
        assert_eq!(lib.filtered(&f).len(), 0);

        // Moving keeps tags; reopening reads them back from disk.
        let (moved, errors) = lib.move_files(&[d.clone()], &dir);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(moved.len(), 1);
        let lib = Library::open(&dir).unwrap();
        let e = lib.entries.iter().find(|e| e.rel == "d.stl").unwrap();
        let tags: Vec<&String> = lib.tags_of(e).unwrap().iter().collect();
        assert_eq!(tags, ["Bracket", "PETG"]);

        // Never overwrites.
        let mut lib = lib;
        std::fs::write(dir.join("sub/a.stl"), b"y").unwrap();
        lib.rescan();
        let (moved, errors) = lib.move_files(&[dir.join("sub/a.stl")], &dir);
        assert!(moved.is_empty());
        assert_eq!(errors.len(), 1);

        let renamed = lib.rename(&dir.join("a.stl"), "alpha").unwrap();
        assert_eq!(renamed.file_name().unwrap(), "alpha.stl");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Whatever is wrong with a tag file, the next change must not destroy it.
    #[test]
    fn unreadable_tag_file_is_kept() {
        let dir = scratch("unread");
        let file = dir.join(TAG_FILE);
        let kept = |n: u32| dir.join(format!("{TAG_FILE}.unreadable-{n}"));
        let bad: [&[u8]; 3] = [
            br#"{"version": 1, "files": {"a.stl": ["Precious"],}}"#,
            br#"{"version": 2, "files": {"a.stl": ["Precious"]}}"#,
            b"\xff\xfe not UTF-8",
        ];
        for (n, content) in (1..).zip(bad) {
            std::fs::write(&file, content).unwrap();
            let mut lib = Library::open(&dir).unwrap();
            assert!(lib.take_notice().unwrap().contains(TAG_FILE));
            assert_eq!(std::fs::read(&file).unwrap(), content, "opening changes nothing");

            lib.add_tag(&[dir.join("B.3MF")], "new").unwrap();
            assert_eq!(std::fs::read(kept(n)).unwrap(), content);
            assert!(lib.take_notice().unwrap().contains(&format!("unreadable-{n}")));

            // The new file is an ordinary one: later changes replace it.
            lib.add_tag(&[dir.join("a.stl")], "new").unwrap();
            assert!(lib.take_notice().is_none() && !kept(n + 1).exists());
            let mut lib = Library::open(&dir).unwrap();
            assert!(lib.take_notice().is_none());
            assert_eq!(lib.tag_counts(), [("new".to_string(), 2)]);
        }

        // Deleted while the library was open: nothing to keep.
        std::fs::write(&file, "{").unwrap();
        let mut lib = Library::open(&dir).unwrap();
        std::fs::remove_file(&file).unwrap();
        lib.add_tag(&[dir.join("a.stl")], "new").unwrap();
        assert!(file.is_file() && !kept(4).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A linked folder gives one file two paths, as "a.stl" and "A.stl" are on a file system that ignores case.
    #[cfg(unix)]
    #[test]
    fn move_to_another_spelling_of_the_same_file() {
        let dir = scratch("same");
        std::os::unix::fs::symlink(&dir, dir.join("link")).unwrap();
        move_file(&dir.join("a.stl"), &dir.join("link/a.stl")).unwrap();
        assert_eq!(std::fs::read(dir.join("a.stl")).unwrap(), b"x");

        // Links to a file are files of their own, whether they lead anywhere or not.
        std::os::unix::fs::symlink(dir.join("a.stl"), dir.join("A.stl")).unwrap();
        std::os::unix::fs::symlink(dir.join("nowhere"), dir.join("dead.stl")).unwrap();
        for name in ["A.stl", "dead.stl"] {
            assert!(move_file(&dir.join("a.stl"), &dir.join(name)).unwrap_err().to_string().contains("already exists"));
        }
        assert!(dir.join("a.stl").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// On macOS and Windows this renames one file; elsewhere the two names are two files.
    #[test]
    fn rename_that_changes_only_case() {
        let dir = scratch("case");
        let mut lib = Library::open(&dir).unwrap();
        lib.add_tag(&[dir.join("a.stl")], "t").unwrap();
        lib.rename(&dir.join("a.stl"), "A.stl").unwrap();
        let e = lib.entries.iter().find(|e| e.rel == "A.stl").expect("renamed");
        assert!(lib.tags_of(e).unwrap().contains("t"));
        assert!(lib.entries.iter().all(|e| e.rel != "a.stl"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_copy_changes_nothing() {
        let dir = scratch("copy");
        let (src, dest) = (dir.join("a.stl"), dir.join("sub/a.stl"));
        let files = |p: &Path| std::fs::read_dir(p).unwrap().count();
        let before = files(&dir.join("sub"));
        let fail = || Err(std::io::Error::new(std::io::ErrorKind::Other, "stopped"));
        let copy = |a: &Path, b: &Path| std::fs::copy(a, b).map(|_| ());

        let partial = |_: &Path, b: &Path| std::fs::write(b, b"pa").and_then(|_| fail());
        assert!(copy_and_delete(&src, &dest, partial, |p| std::fs::remove_file(p)).is_err());
        assert!(copy_and_delete(&src, &dest, copy, |_| fail()).unwrap_err().to_string().contains("not moved"));
        assert_eq!(files(&dir.join("sub")), before);
        assert_eq!(std::fs::read(&src).unwrap(), b"x");

        copy_and_delete(&src, &dest, copy, |p| std::fs::remove_file(p)).unwrap();
        assert!(!src.exists() && files(&dir.join("sub")) == before + 1);
        assert_eq!(std::fs::read(&dest).unwrap(), b"x");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn renaming_tags() {
        let dir = std::env::temp_dir().join(format!("mesh_viewer_rename_tag_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.stl"), b"x").unwrap();
        std::fs::write(dir.join("b.stl"), b"x").unwrap();
        let mut lib = Library::open(&dir).unwrap();
        let (a, b) = (lib.root.join("a.stl"), lib.root.join("b.stl"));
        lib.add_tag(&[a], "PETG").unwrap();
        lib.add_tag(&[b], "new").unwrap();
        let counts = |lib: &Library| lib.tag_counts().into_iter().map(|(t, n)| format!("{t} {n}")).collect::<Vec<_>>();

        for empty in ["", "  ", "#", " # "] {
            assert_eq!(lib.rename_tag("new", empty).unwrap(), None);
        }
        assert_eq!(counts(&lib), ["new 1", "PETG 1"]);
        assert_eq!(lib.rename_tag("new", " #big  boss ").unwrap().as_deref(), Some("big boss"));
        assert_eq!(counts(&lib), ["big boss 1", "PETG 1"]);
        assert_eq!(lib.rename_tag("big boss", "petg").unwrap().as_deref(), Some("PETG"), "the existing spelling");
        assert_eq!(counts(&lib), ["PETG 2"]);
        assert_eq!(lib.rename_tag("PETG", "Petg").unwrap().as_deref(), Some("Petg"), "only the case changes");
        assert_eq!(counts(&lib), ["Petg 2"]);
        assert_eq!(counts(&Library::open(&dir).unwrap()), ["Petg 2"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
    }
}
