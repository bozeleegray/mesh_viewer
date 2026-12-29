//! Tag files of an export, as `dnd-minis/src/tagging.py` and `figtags.py` write them: `<file>.tags.json` beside the STL
//! file of a figure, and `figures_index.json` and `.csv` with all of them in the export folder. The data come from the
//! index file (`catalog.sqlite`).

use anyhow::{Context as _, Result};
use rusqlite::Connection;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const SCHEMA: &str = "dnd-minis-figure-tags/1";
const SUFFIX: &str = ".tags.json";
/// Fields of a figure, in the order of the table.
const FIELDS: [&str; 18] = [
    "id", "script", "key", "name", "category", "race", "creature_type", "role", "size", "base_mm", "height_mm", "armor", "pose",
    "weapons", "gear", "features", "environments", "source",
];
/// Fields of the build that the table shows.
const BUILD_FIELDS: [&str; 4] = ["file", "quality", "fdm", "triangles"];

/// What the index file knows of an item.
pub struct Record {
    pub id: String,
    pub script: String,
    pub key: String,
    pub name: String,
    pub kind: String,
    pub size: Option<String>,
    pub base_mm: Option<f64>,
    height_mm: Option<f64>,
    pub grid: Option<(i64, i64)>,
    source: String,
    tags: BTreeMap<String, Vec<String>>,
}

pub fn record(db: &Connection, id: &str) -> Result<Record> {
    let sql = "SELECT script, key, name, kind, size, base_mm, height_mm, grid_w, grid_h, source FROM items WHERE id = ?";
    let mut r = db
        .query_row(sql, [id], |r| {
            Ok(Record {
                id: id.into(),
                script: r.get(0)?,
                key: r.get(1)?,
                name: r.get(2)?,
                kind: r.get(3)?,
                size: r.get(4)?,
                base_mm: r.get(5)?,
                height_mm: r.get(6)?,
                grid: r.get::<_, Option<i64>>(7)?.zip(r.get(8)?),
                source: r.get(9)?,
                tags: BTreeMap::new(),
            })
        })
        .with_context(|| format!("{id} is not in the index"))?;
    let mut stmt = db.prepare("SELECT facet, value FROM item_tags JOIN tags ON tags.id = tag_id WHERE item_id = ? ORDER BY facet, value")?;
    for tag in stmt.query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (facet, value) = tag?;
        r.tags.entry(facet).or_default().push(value);
    }
    Ok(r)
}

impl Record {
    /// Only the figures of these programs have tag files.
    pub fn tagged(&self) -> bool {
        matches!(self.script.as_str(), "detail" | "catalog")
    }

    fn list(&self, facet: &str) -> &[String] {
        self.tags.get(facet).map_or(&[], |v| v)
    }

    fn one(&self, facet: &str) -> &str {
        self.list(facet).first().map_or("", |v| v)
    }

    /// The text at the start of an STL file. It never starts with "solid", which marks a text file.
    pub fn header(&self, quality: &str, fdm: bool) -> String {
        let fdm = if fdm { " fdm" } else { "" };
        let size = self.size.as_deref().unwrap_or("");
        format!("dnd-minis {} q={quality}{fdm} {}/{} {size}", self.id, self.one("race"), self.one("role"))
    }

    fn fields(&self) -> Map<String, Value> {
        let value = |field: &str| match field {
            "id" => json!(self.id),
            "script" => json!(self.script),
            "key" => json!(self.key),
            "name" => json!(self.name),
            "category" => json!(self.kind),
            "size" => json!(self.size.as_deref().unwrap_or("")),
            "base_mm" => json!(self.base_mm),
            "height_mm" => json!(self.height_mm),
            "source" => json!(self.source.strip_prefix("dnd-minis/").unwrap_or(&self.source)),
            "weapons" | "gear" | "features" => json!(self.list(field)),
            "environments" => json!(self.list("environment")),
            _ => json!(self.one(field)),
        };
        FIELDS.iter().map(|f| (f.to_string(), value(f))).collect()
    }

    /// Writes the tag file of an STL file.
    pub fn write_tags(&self, stl: &Path, quality: &str, fdm: bool, passed: bool) -> Result<()> {
        let mut head = [0u8; 84];
        fs::File::open(stl)?.read_exact(&mut head)?;
        let mut doc = self.fields();
        doc.insert("schema".into(), json!(SCHEMA));
        let build = json!({
            "file": stl.file_name().unwrap_or_default().to_string_lossy(),
            "quality": quality,
            "fdm": fdm,
            "triangles": u32::from_le_bytes([head[80], head[81], head[82], head[83]]),
            "generated_utc": utc(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())),
            "git_commit": null,
            "passed_validation": passed,
            "header_stamped": true,
        });
        doc.insert("build".into(), build);
        fs::write(sidecar(stl), serde_json::to_string_pretty(&doc)? + "\n")?;
        Ok(())
    }
}

fn sidecar(stl: &Path) -> PathBuf {
    stl.with_extension(&SUFFIX[1..])
}

/// "2026-12-29T07:05:09Z" from the seconds since 1970.
fn utc(seconds: u64) -> String {
    let (days, s) = (seconds / 86_400, seconds % 86_400);
    // civil date from a day count, in eras of 400 years that begin on March 1
    let z = days + 719_468;
    let (era, day) = (z / 146_097, z % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let in_year = day - (365 * year + year / 4 - year / 100);
    let m = (5 * in_year + 2) / 153;
    let (d, month) = (in_year - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    let y = year + era * 400 + u64::from(month <= 2);
    format!("{y:04}-{month:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

/// Writes the table of all tagged STL files below `dir`. Returns (tagged, without a readable tag file).
pub fn write_index(db: &Connection, dir: &Path) -> Result<(usize, usize)> {
    let mut stls = Vec::new();
    find_stls(dir, &mut stls)?;
    let (mut rows, mut untagged) = (Vec::new(), 0);
    for stl in stls {
        let doc = fs::read_to_string(sidecar(&stl)).ok().and_then(|t| serde_json::from_str::<Map<String, Value>>(&t).ok());
        let Some(mut row) = doc else {
            untagged += 1;
            continue;
        };
        row.remove("schema");
        if let Some(Value::Object(mut build)) = row.remove("build") {
            row.extend(BUILD_FIELDS.iter().filter_map(|f| build.remove(*f).map(|v| (f.to_string(), v))));
        }
        let path: Vec<_> = stl.strip_prefix(dir).unwrap_or(&stl).iter().map(|p| p.to_string_lossy()).collect();
        row.insert("path".into(), json!(path.join("/")));
        // files made before the environments of a figure changed
        if let Some(now) = row.get("id").and_then(Value::as_str).and_then(|id| record(db, id).ok()) {
            row.insert("environments".into(), json!(now.list("environment")));
        }
        rows.push(row);
    }
    rows.sort_by_cached_key(|r| ["category", "race", "name", "path"].map(|f| text(r.get(f)).to_lowercase()));

    let columns: Vec<&str> = ["path"].into_iter().chain(FIELDS).chain(BUILD_FIELDS[1..].iter().copied()).collect();
    let mut csv = columns.join(",") + "\r\n";
    for r in &rows {
        let cells: Vec<String> = columns.iter().map(|c| quoted(&text(r.get(*c)))).collect();
        csv += &(cells.join(",") + "\r\n");
    }
    fs::write(dir.join("figures_index.csv"), csv)?;
    let n = rows.len();
    fs::write(dir.join("figures_index.json"), serde_json::to_string_pretty(&json!({"schema": SCHEMA, "figures": rows}))? + "\n")?;
    Ok((n, untagged))
}

fn find_stls(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
        if e.file_type()?.is_dir() {
            if !name.starts_with('.') && name != "previews" {
                find_stls(&path, out)?;
            }
        } else if name.ends_with(".stl") {
            out.push(path);
        }
    }
    Ok(())
}

fn text(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => if *b { "yes" } else { "no" }.into(),
        Some(Value::Array(a)) => a.iter().map(|x| text(Some(x))).collect::<Vec<_>>().join("; "),
        Some(other) => other.to_string(),
    }
}

fn quoted(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Connection {
        crate::catalog::open_index(&Path::new(env!("CARGO_MANIFEST_DIR")).join("dnd").join(crate::catalog::INDEX_FILE)).unwrap()
    }

    #[test]
    fn dates() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_798_761_599), "2026-12-31T23:59:59Z");
        assert_eq!(utc(4_107_542_400), "2100-03-01T00:00:00Z");
    }

    #[test]
    fn tag_files_and_their_table() {
        let db = index();
        let dir = std::env::temp_dir().join(format!("mesh_viewer_figtags_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("detail")).unwrap();
        let wolf = record(&db, "detail:wolf").unwrap();
        assert_eq!(wolf.header("draft", true), "dnd-minis detail:wolf q=draft fdm wolf/animal M");
        assert!(wolf.tagged() && !record(&db, "heroes:elf_wizard").unwrap().tagged());
        assert!(record(&db, "detail:no_such_figure").is_err());

        let mut stl = vec![0u8; 80];
        stl.extend(7u32.to_le_bytes());
        for name in ["detail/wolf_fdm.stl", "detail/other.stl"] {
            fs::write(dir.join(name), &stl).unwrap();
        }
        wolf.write_tags(&dir.join("detail/wolf_fdm.stl"), "print", true, false).unwrap();
        let doc: Value = serde_json::from_str(&fs::read_to_string(dir.join("detail/wolf_fdm.tags.json")).unwrap()).unwrap();
        assert_eq!((&doc["category"], &doc["creature_type"], &doc["armor"]), (&json!("monster"), &json!("beast"), &json!("none")));
        assert_eq!((&doc["source"], &doc["weapons"]), (&json!("src/detailed/wolf.py"), &json!([])));
        assert_eq!((&doc["build"]["triangles"], &doc["build"]["passed_validation"]), (&json!(7), &json!(false)));

        assert_eq!(write_index(&db, &dir).unwrap(), (1, 1));
        let csv = fs::read_to_string(dir.join("figures_index.csv")).unwrap();
        let lines: Vec<&str> = csv.lines().collect();
        assert!(lines[0].starts_with("path,id,script,key,name,") && lines[0].ends_with(",source,quality,fdm,triangles"));
        assert!(lines[1].starts_with("detail/wolf_fdm.stl,detail:wolf,detail,wolf,Wolf,monster,wolf,beast,animal,M,25.0,19.0,none,stalking,,,"));
        assert!(lines[1].contains(",arctic; forest; grassland; hills,") && lines[1].ends_with(",print,yes,7"), "{}", lines[1]);
        let all: Value = serde_json::from_str(&fs::read_to_string(dir.join("figures_index.json")).unwrap()).unwrap();
        assert_eq!((&all["figures"][0]["file"], &all["figures"][0]["build"]), (&json!("wolf_fdm.stl"), &Value::Null));
        assert_eq!(quoted("Knight, \"old\""), "\"Knight, \"\"old\"\"\"");
        fs::remove_dir_all(dir).unwrap();
    }
}
