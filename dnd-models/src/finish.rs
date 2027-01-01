//! From a model to the files to print: the text in the underside, the last repairs, the checks and the STL files. What
//! `build_detail.py`, `build_heroes.py`, `build_village.py` and `catalog.py` do with a model, without Python.
//!
//! ```text
//! export KEY --name NAME [--base MM --size S|M|L | --grid WxH [--prop]] [--draft] [--fdm] [--no-hp] [--stat TEXT]...
//!        [--header TEXT] [--suffix TEXT] --out FOLDER
//! ```
//!
//! KEY is that of the model: `wolf`, `catalog-lamplighter` (baseline figure), `hero-elf_wizard`. A hero's base follows from its
//! race; `--grid` makes it a building or a prop. A building writes one file for each piece. Exit code 3: the files are
//! written, but a check did not pass.
use crate::check::{self, Footprint, Report};
use crate::geom::V3;
use crate::kits::village::{at, bounds};
use crate::{Built, Cfg, Manifold, Result, heroes, label, mesh, roster};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

/// Exit code if a check did not pass (`CHECKS_FAILED` in `detailkit/config.py`).
pub const CHECKS_FAILED: i32 = 3;
/// Edge of a grid square (mm).
const GRID: f64 = 25.4;

/// Buildings whose key goes into the middle of one piece, sized for w x d mm; in all others it goes where it fits.
const KEYED: [(&str, &str, f64, f64); 7] = [
    ("forest_council_hall", "base", 3.0 * GRID, 3.0 * GRID),
    ("desert_adobe_house", "house", 2.0 * (GRID - 0.8), 2.0 * (GRID - 0.8)),
    ("jp_lantern_garden", "garden", 2.0 * GRID, 2.0 * GRID),
    ("arctic_snow_dome", "base", 2.0 * GRID, 2.0 * GRID),
    ("mtn_cliff_stair", "stair", 2.0 * GRID, GRID),
    ("swamp_tree_hut", "base", 2.0 * GRID, 2.0 * GRID),
    ("swamp_rope_bridge", "bridge", 3.0 * GRID, GRID),
];
/// Pieces that are not returned in assembled position, or that overlap others by design (`loose`).
const LOOSE: [(&str, &str); 1] = [("jungle_stone_gate", "clip")];
/// Pieces that stand on locating pins (`on_pins`).
const ON_PINS: [(&str, &str); 1] = [("forest_sky_bridge", "bridge")];

#[derive(Default)]
struct Order {
    model: String,
    name: String,
    base: Option<f64>,
    size: String,
    grid: Option<(f64, f64)>,
    prop: bool,
    cfg: Cfg,
    no_hp: bool,
    stats: Vec<String>,
    header: String,
    suffix: String,
    out: PathBuf,
}

impl Order {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Order> {
        let mut o = Order::default();
        while let Some(a) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{a} needs a value"));
            match a.as_str() {
                "--name" => o.name = value()?,
                "--base" => o.base = Some(value()?.parse()?),
                "--size" => o.size = value()?,
                "--grid" => {
                    let v = value()?;
                    let (w, h) = v.split_once('x').ok_or("--grid needs WxH")?;
                    o.grid = Some((w.parse()?, h.parse()?));
                }
                "--prop" => o.prop = true,
                "--draft" => o.cfg.draft = true,
                "--fdm" => o.cfg.fdm = true,
                "--no-hp" => o.no_hp = true,
                "--stat" => o.stats.push(value()?),
                "--header" => o.header = value()?,
                "--suffix" => o.suffix = value()?,
                "--out" => o.out = value()?.into(),
                _ if o.model.is_empty() && !a.starts_with('-') => o.model = a,
                _ => return Err(format!("unknown argument {a}").into()),
            }
        }
        if o.model.is_empty() || o.name.is_empty() || o.out.as_os_str().is_empty() {
            return Err("export needs KEY, --name and --out".into());
        }
        if let Some((race, _)) = o.model.strip_prefix(heroes::PREFIX).and_then(heroes::find) {
            o.base = Some(race.body.diam);
            o.size = if race.body.diam > 30.0 { "L" } else { "M" }.into();
        }
        if o.base.is_none() == o.grid.is_none() {
            return Err("export needs either --base or --grid".into());
        }
        Ok(o)
    }

    /// The key without the prefix of a hero or a baseline figure: the name of the files.
    fn key(&self) -> &str {
        let m = &self.model;
        m.strip_prefix(heroes::PREFIX).or_else(|| m.strip_prefix(roster::PREFIX)).unwrap_or(m)
    }
}

pub fn command(args: impl Iterator<Item = String>) -> Result<i32> {
    let order = Order::parse(args)?;
    // A model that stops must not end in a message about backtraces: the viewer shows the last line.
    let done = catch_unwind(AssertUnwindSafe(|| crate::build(&order.model, &order.cfg).and_then(|b| export(&order, b))));
    done.unwrap_or_else(|_| Err(format!("{}: the model stopped unexpectedly", order.model).into()))
}

fn export(o: &Order, built: Built) -> Result<i32> {
    let passed = match (o.grid, o.base) {
        (Some(grid), _) => building(o, built, grid)?,
        (_, Some(diam)) => figure(o, built, diam)?,
        _ => return Err("neither a base nor a grid".into()),
    };
    Ok(if passed { 0 } else { CHECKS_FAILED })
}

fn figure(o: &Order, mut built: Built, diam: f64) -> Result<bool> {
    let key = o.key();
    if built.pieces.len() != 1 {
        return Err(format!("{key}: a figure is one solid, not {}", built.pieces.len()).into());
    }
    let m = built.pieces.swap_remove(0).1;
    let floor = bounds(&m)[2];
    if floor.abs() > 1e-3 {
        return Err(format!("{key}: the underside of the base is at z = {floor:.3}, not at 0").into());
    }
    let text = label::label(&o.name, label::second_line(key).unwrap_or(""), diam, &o.stats, !o.no_hp)?;
    if !text.left_out.is_empty() {
        println!("{key}: no room under the base for {}", text.left_out.join(", "));
    }
    let m = label::engrave(&o.cfg, &m, &text, diam)?;
    let (m, report) = if o.model.starts_with(roster::PREFIX) {
        let m = finish_baseline(&o.cfg, m, &o.size)?;
        let report = check::validate_baseline(&o.cfg, &m, diam, &o.size)?;
        (m, report)
    } else {
        let report = check::validate(&o.cfg, &m, &o.size, Footprint::Radius(diam / 2.0), Some(label::DEPTH + 0.1), None)?;
        (m, report)
    };
    write_stl(&m, &o.header, &o.out.join(format!("{key}{}.stl", o.suffix)))?;
    println!("{key}: {report}");
    Ok(report.failed.is_empty())
}

/// The pieces as they are printed: key in the underside of those that stand on the ground, no slivers, no contacts along
/// a line, no sealed cavities. With each piece its state before its key was cut, if it has one.
fn finish_building(cfg: &Cfg, key: &str, built: Built, prop: bool) -> Result<Vec<(&'static str, Manifold, Option<Manifold>)>> {
    let keyed = KEYED.iter().find(|k| k.0 == key);
    let mut out = Vec::new();
    for (name, m) in built.pieces {
        let m = check::solid(&m)?;
        let on_ground = bounds(&m)[2].abs() < 0.005;
        let cut = match keyed {
            _ if prop => None,
            Some(&(_, piece, w, d)) => (piece == name).then(|| label::engrave_key(cfg, &m, key, w, d)).transpose()?,
            None if on_ground => label::engrave_where_fits(cfg, &m, key)?,
            None => None,
        };
        let (m, plain) = match cut {
            Some(cut) => (cut, Some(m)),
            None => (m, None),
        };
        out.push((name, check::solid(&check::weld(&check::solid(&m)?))?, plain));
    }
    Ok(out)
}

fn building(o: &Order, built: Built, (nx, ny): (f64, f64)) -> Result<bool> {
    let key = o.key();
    let has = |list: &[(&str, &str)], piece: &str| list.contains(&(key, piece));
    let class = if o.prop { "prop" } else { "building" };
    let pieces = finish_building(&o.cfg, key, built, o.prop)?;
    let mut passed = true;
    for (name, m, plain) in &pieces {
        let floor = bounds(m)[2];
        let area = Footprint::Box(nx * GRID / 2.0, ny * GRID / 2.0);
        let mut r: Report = check::validate(&o.cfg, m, class, area, None, plain.as_ref())?;
        if !o.prop && floor < 0.005 && !has(&ON_PINS, name) {
            r.fail_unless(check::flat_underside(m), "underside");
        }
        let m = at(m, V3([0.0, 0.0, -floor])); // each piece rests on z = 0
        r.fail_unless(check::shared_edges(&m).is_empty(), "shared_edges");
        r.fail_unless(mesh::voids(&m).is_empty(), "voids");
        write_stl(&m, &o.header, &o.out.join(format!("{key}_{name}{}.stl", o.suffix)))?;
        println!("{key}/{name}: {r}");
        passed &= r.failed.is_empty();
    }
    let fixed: Vec<(&str, &Manifold)> = pieces.iter().filter(|p| !has(&LOOSE, p.0)).map(|p| (p.0, &p.1)).collect();
    for (a, b, volume) in check::overlaps(&fixed) {
        println!("{key}: FAIL (fit); {a} and {b} cut into each other by {volume:.2} mm3");
        passed = false;
    }
    Ok(passed)
}

/// The last steps of `catalog.py`: cavities filled, edges that a reader of the STL would merge taken apart, and the
/// number of triangles brought into its range.
fn finish_baseline(cfg: &Cfg, m: Manifold, size: &str) -> Result<Manifold> {
    let whole = |m: Manifold| {
        let parts = m.decompose();
        let keep: Vec<Manifold> = parts.iter().filter(|p| p.volume() > 0.05).cloned().collect();
        if parts.len() <= 1 || keep.is_empty() { m } else { Manifold::batch_union(&keep) }
    };
    let first = whole(m);
    let mut m = first.clone();
    for tolerance in [0.001, 0.0015, 0.002, 0.003, 0.005] {
        m = whole(first.simplify(tolerance));
        if check::pinched(&m) == 0 {
            break;
        }
    }
    if !cfg.draft {
        let [least, most] = check::triangle_limits(size)?;
        m = whole(fit_triangles(m, least, most));
    }
    if check::pinched(&m) > 0 { depinch(m) } else { Ok(m) }
}

fn fit_triangles(mut m: Manifold, least: usize, most: usize) -> Manifold {
    if m.num_tri() < least {
        let mut finer = m.clone();
        for length in [0.8, 0.55, 0.4, 0.3, 0.22, 0.16] {
            finer = m.refine_to_length(length);
            if finer.num_tri() >= least {
                break;
            }
        }
        m = finer;
    }
    if m.num_tri() <= most {
        return m;
    }
    let mut s = m.clone();
    for tolerance in [0.004, 0.005, 0.008, 0.01, 0.015, 0.02, 0.025, 0.032, 0.04, 0.05, 0.06] {
        s = m.simplify(tolerance);
        if s.num_tri() <= most {
            break;
        }
    }
    s
}

/// Corners at the same place moved 0.0002 mm toward their triangles, so that a reader of the STL does not merge them.
fn depinch(m: Manifold) -> Result<Manifold> {
    let (props, n, tris) = m.to_mesh_f32();
    let mut p: Vec<[f32; 3]> = props.chunks_exact(n).map(|p| [p[0], p[1], p[2]]).collect();
    let mut moved = false;
    for _ in 0..4 {
        let mut seen = HashMap::new();
        let twins: Vec<usize> = (0..p.len()).filter(|&i| seen.insert(p[i].map(|x| (x + 0.0).to_bits()), i).is_some()).collect();
        if twins.is_empty() {
            break;
        }
        moved = true;
        let at = |i: usize| V3(p[i].map(f64::from));
        let mut middle = vec![(V3::splat(0.0), 0.0); p.len()];
        for t in tris.chunks_exact(3) {
            let t = [0, 1, 2].map(|k| t[k] as usize);
            let c = (at(t[0]) + at(t[1]) + at(t[2])) / 3.0;
            for i in t {
                middle[i].0 += c;
                middle[i].1 += 1.0;
            }
        }
        let steps: Vec<V3> = twins
            .iter()
            .map(|&i| {
                let d = middle[i].0 / f64::max(middle[i].1, 1.0) - at(i);
                d * (2e-4 / (d.len() + 1e-12))
            })
            .collect();
        for (i, d) in twins.into_iter().zip(steps) {
            (0..3).for_each(|k| p[i][k] += d[k] as f32);
        }
    }
    if !moved {
        return Ok(m);
    }
    let out = Manifold::from_mesh_f32(p.as_flattened(), 3, &tris);
    Ok(out.ok().filter(|o| o.status().is_ok()).unwrap_or(m))
}

/// A binary STL file. `header`: up to 80 letters that say what it is.
pub fn write_stl(m: &Manifold, header: &str, path: &Path) -> Result<()> {
    let (props, n, tris) = m.to_mesh_f32();
    let mut out = Vec::with_capacity(84 + tris.len() / 3 * 50);
    out.extend(header.chars().map(|c| if c.is_ascii() { c as u8 } else { b'?' }).take(80));
    out.resize(80, 0);
    out.extend(((tris.len() / 3) as u32).to_le_bytes());
    for t in tris.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| {
            let i = t[k] as usize * n;
            [props[i], props[i + 1], props[i + 2]]
        });
        let [a, b, d] = c.map(|p| V3(p.map(f64::from)));
        let normal = (b - a).cross(d - a);
        let normal = if normal.len() > 0.0 { normal / normal.len() } else { normal };
        out.extend(normal.0.iter().flat_map(|x| (*x as f32).to_le_bytes()));
        out.extend(c.iter().flatten().flat_map(|x| x.to_le_bytes()));
        out.extend([0, 0]);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, out).map_err(|e| format!("cannot write {}: {e}", path.display()).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bases::bevel_base;
    use crate::kits::village::{bx, cylinder};

    fn order(args: &[&str]) -> Result<Order> {
        Order::parse(args.iter().map(|a| a.to_string()))
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dnd_models_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn arguments() {
        let o = order(&["catalog-killer_whale", "--name", "Killer Whale", "--base", "50", "--size", "L", "--stat", "AC 13", "--fdm", "--out", "x"]).unwrap();
        assert_eq!((o.key(), o.base, o.cfg.fdm, o.cfg.draft, &o.stats[..]), ("killer_whale", Some(50.0), true, false, &["AC 13".to_string()][..]));
        let o = order(&["hero-centaur_wizard", "--name", "Centaur Wizard", "--out", "x"]).unwrap();
        assert_eq!((o.key(), o.base, &o.size[..]), ("centaur_wizard", Some(50.0), "L"));
        let o = order(&["inn", "--name", "Inn", "--grid", "3x2", "--out", "x"]).unwrap();
        assert_eq!(o.grid, Some((3.0, 2.0)));
        for bad in [&["wolf", "--name", "Wolf", "--out", "x"][..], &["wolf", "--base", "25", "--out", "x"], &["wolf", "--bose"], &["wolf", "--name"]] {
            assert!(order(bad).is_err(), "{bad:?}");
        }
    }

    /// The small solids here stand in for models, which cloud sessions do not build.
    #[test]
    fn a_figure_becomes_an_engraved_file() {
        let dir = folder("figure");
        let mut o = order(&["wolf", "--name", "Wolf", "--base", "25", "--size", "M", "--draft", "--suffix", "_draft", "--out", "x"]).unwrap();
        o.out = dir.join("detail");
        o.header = "dnd-minis detail:wolf q=draft Ä".into();
        let solid = &bevel_base(25.0, &o.cfg) + &cylinder(20.0, 4.0, 3.0, 32);
        assert_eq!(export(&o, solid.clone().into()).unwrap(), 0);
        let stl = std::fs::read(dir.join("detail/wolf_draft.stl")).unwrap();
        assert!(stl.starts_with(b"dnd-minis detail:wolf q=draft ?\0"));
        let n = u32::from_le_bytes(stl[80..84].try_into().unwrap()) as usize;
        assert!(n > solid.num_tri() + 200 && stl.len() == 84 + 50 * n);

        // written all the same: the owner decides whether to print it
        let wide = &solid + &bx(0.0, 14.0, -2.0, 2.0, 0.0, 3.0);
        assert_eq!(export(&o, wide.into()).unwrap(), CHECKS_FAILED);
        assert!(export(&o, at(&solid, V3([0.0, 0.0, 1.0])).into()).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_building_becomes_one_file_for_each_piece() {
        let dir = folder("building");
        let mut o = order(&["old_mill", "--name", "Mill", "--grid", "2x2", "--draft", "--suffix", "_fdm_draft", "--out", "x"]).unwrap();
        o.out = dir.clone();
        let walls = &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 20.0) - &bx(-17.0, 17.0, -17.0, 17.0, 3.0, 21.0);
        let roof = |z: f64| cylinder(12.0, 24.0, 4.0, 64).translate(0.0, 0.0, z);
        let mill = |z: f64| Built { pieces: vec![("walls", walls.clone()), ("roof", roof(z))], info: Vec::new() };

        let done = finish_building(&o.cfg, "old_mill", mill(20.0), false).unwrap();
        assert!(done[0].2.is_some() && done[0].1.volume() < walls.volume(), "the walls carry the key");
        assert!(done[1].2.is_none(), "the roof does not stand on the ground");
        assert!(finish_building(&o.cfg, "old_mill", mill(20.0), true).unwrap()[0].2.is_none(), "a prop has no key");

        export(&o, mill(20.0)).unwrap();
        assert_eq!(files(&dir), ["old_mill_roof_fdm_draft.stl", "old_mill_walls_fdm_draft.stl"]);
        let stl = std::fs::read(dir.join("old_mill_roof_fdm_draft.stl")).unwrap();
        let z = |i: usize| f32::from_le_bytes(stl[i..i + 4].try_into().unwrap());
        let lowest = (84..stl.len()).step_by(50).flat_map(|t| [t + 20, t + 32, t + 44]).map(z).fold(f32::INFINITY, f32::min);
        assert_eq!(lowest, 0.0);
        assert_eq!(export(&o, mill(18.0)).unwrap(), CHECKS_FAILED, "the roof cuts into the walls");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_baseline_figure_gets_enough_triangles() {
        let base = &bevel_base(25.0, &Cfg::default()) + &cylinder(20.0, 4.0, 3.0, 32);
        let m = finish_baseline(&Cfg::default(), base.clone(), "M").unwrap();
        assert!((150_000..=500_000).contains(&m.num_tri()), "{}", m.num_tri());
        assert!(check::pinched(&m) == 0 && (m.volume() / base.volume() - 1.0).abs() < 0.01);
    }

    /// The lists above are those of the Python files.
    #[test]
    fn special_buildings_are_those_of_python() {
        let mut found: Vec<String> = Vec::new();
        let mut attributes = Vec::new();
        for f in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../dnd-minis/src/village")).unwrap() {
            let path = f.unwrap().path();
            if path.extension().is_none_or(|e| e != "py") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for call in text.split("= engrave_key(pieces[\"").skip(1) {
                let q: Vec<&str> = call.split('"').collect();
                found.push(format!("{}/{}", q[2], q[0]));
            }
            for line in text.lines().filter(|l| l.contains(".loose = (") || l.contains(".on_pins = (")) {
                let (function, rest) = line.split_once('.').unwrap();
                let key = text.lines().find_map(|l| l.contains(&format!("), {function})")).then(|| l.split('"').nth(1).unwrap()));
                attributes.push(format!("{} {}/{}", rest.split(' ').next().unwrap(), key.unwrap(), rest.split('"').nth(1).unwrap()));
            }
        }
        let mut ours: Vec<String> = KEYED.iter().map(|k| format!("{}/{}", k.0, k.1)).collect();
        ours.sort();
        found.sort();
        attributes.sort();
        assert_eq!(found, ours);
        let list = |name: &str, l: &[(&str, &str)]| l.iter().map(|(k, p)| format!("{name} {k}/{p}")).collect::<Vec<_>>();
        assert_eq!(attributes, [list("loose", &LOOSE), list("on_pins", &ON_PINS)].concat());
    }
}
