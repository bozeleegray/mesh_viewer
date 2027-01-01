//! Plans of the buildings for the battle maps, cut from their models: `dnd-maps/src/trace_plans.py` without Python.
//!
//! ```text
//! plan KEY --grid WxH [--lift PIECE]... --out FILE
//! ```
//!
//! Each piece is cut horizontally at many heights. The file is that of the Python program, which describes it, and
//! `modelplan.py` reads either one. The size in squares and the pieces that open the ground floor (`open_view`) are not
//! known to the models, so the caller gives them. Like the Python program, `plan` takes the model in draft quality.
use crate::geom::V3;
use crate::kits::village::bounds;
use crate::{Cfg, Manifold, Result};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

/// Edge of a grid square (mm).
const GRID: f64 = 25.4;
/// Smallest area of an outline (mm2), and how far a simpler one may be from it (mm).
const LEAST_AREA: f64 = 0.12;
const TOLERANCE: f64 = 0.12;

/// Outline in 0.1 mm: x along the front, y from the back wall (0) to the front. Even-odd filled with the others.
pub type Ring = Vec<[i32; 2]>;

pub struct Part {
    pub name: String,
    /// Height (mm) and outlines there.
    pub levels: Vec<(f64, Vec<Ring>)>,
}

pub struct Plan {
    /// Squares along the front and in depth.
    pub size: [u32; 2],
    /// Height of the floor (mm).
    pub floor: f64,
    /// Pieces taken off to see the ground floor.
    pub lifted: Vec<String>,
    pub parts: Vec<Part>,
}

impl Plan {
    pub fn new(pieces: &[(&str, &Manifold)], size: [u32; 2], lifted: &[String]) -> Result<Plan> {
        if let Some(l) = lifted.iter().find(|l| !pieces.iter().any(|p| p.0 == l.as_str())) {
            return Err(format!("no piece \"{l}\" to lift").into());
        }
        let floor = floor_height(pieces.iter().map(|p| p.1));
        let part = |&(name, m): &(&str, &Manifold)| Part {
            name: name.to_string(),
            levels: heights(bounds(m)[2], bounds(m)[5], floor).into_iter().map(|z| (round2(z), rings(m, z, size))).collect(),
        };
        Ok(Plan { size, floor: round2(floor), lifted: lifted.to_vec(), parts: pieces.iter().map(part).collect() })
    }

    /// As `json.dump` writes it without spaces.
    pub fn json(&self) -> String {
        let list = |items: Vec<String>| items.join(",");
        let ring = |r: &Ring| format!("[{}]", list(r.iter().flatten().map(|c| c.to_string()).collect()));
        let level = |(z, rings): &(f64, Vec<Ring>)| format!("[{z:?},[{}]]", list(rings.iter().map(ring).collect()));
        let part = |p: &Part| format!("{:?}:{{\"levels\":[{}]}}", p.name, list(p.levels.iter().map(level).collect()));
        let mut out = String::new();
        let [w, h] = self.size;
        let lifted = list(self.lifted.iter().map(|l| format!("{l:?}")).collect());
        let _ = write!(out, "{{\"size\":[{w},{h}],\"floor\":{:?},\"lifted\":[{lifted}],", self.floor);
        let _ = write!(out, "\"parts\":{{{}}}}}", list(self.parts.iter().map(part).collect()));
        out
    }
}

/// Two decimals, as Python's `round`.
fn round2(x: f64) -> f64 {
    format!("{x:.2}").parse().unwrap_or(x)
}

/// Height of the largest level surface that faces up below 12 mm: the floor or the ground plate.
fn floor_height<'a>(pieces: impl Iterator<Item = &'a Manifold>) -> f64 {
    const STEP: f64 = 0.2;
    let mut area: BTreeMap<i64, f64> = BTreeMap::new();
    for m in pieces {
        let (props, n, tris) = m.to_mesh_f32();
        let p = |i: u32| V3([0, 1, 2].map(|k| f64::from(props[i as usize * n + k])));
        for t in tris.chunks_exact(3) {
            let [a, b, c] = [p(t[0]), p(t[1]), p(t[2])];
            let normal = (b - a).cross(c - a);
            let z = (a[2] + b[2] + c[2]) / 3.0;
            if normal[2] > 0.99 * 0.99 * normal.len() && z > 0.5 && z < 12.0 {
                *area.entry((z / STEP).round_ties_even() as i64).or_default() += normal.len() / 2.0;
            }
        }
    }
    let mut best = None;
    for (z, a) in area {
        if best.is_none_or(|(_, most)| a > most) {
            best = Some((z, a));
        }
    }
    best.map_or(2.0, |(z, _)| z as f64 * STEP)
}

/// Where a piece from z0 to z1 is cut: round the floor, then every 1 mm, from 18 mm above the floor on every 1.5 mm, and
/// just under the top.
fn heights(z0: f64, z1: f64, floor: f64) -> Vec<f64> {
    let mut zs: Vec<f64> = [0.6, floor - 0.2, floor + 0.45].into_iter().filter(|z| z0 < *z && *z < z1).collect();
    let mut z = (floor + 1.3).max(z0 + 0.3);
    while z < z1 {
        zs.push(z);
        z += if z < floor + 18.0 { 1.0 } else { 1.5 };
    }
    zs.push(z1 - 0.12);
    zs.sort_by(f64::total_cmp);
    zs.dedup();
    zs
}

fn rings(m: &Manifold, z: f64, [w, h]: [u32; 2]) -> Vec<Ring> {
    let (right, front) = (f64::from(w) * GRID / 2.0, f64::from(h) * GRID / 2.0);
    let outlines = m.slice_to_cross_section(z).to_polygons();
    let large = outlines.into_iter().filter(|p| p.len() > 2 && area(p).abs() >= LEAST_AREA);
    large
        .map(|p| {
            let p: Vec<[f64; 2]> = p.iter().map(|[x, y]| [x + right, front - y]).collect();
            simplify(&p, TOLERANCE).iter().map(|q| q.map(|c| (c * 10.0).round_ties_even() as i32)).collect()
        })
        .collect()
}

fn area(p: &[[f64; 2]]) -> f64 {
    let next = p.iter().cycle().skip(1);
    p.iter().zip(next).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0
}

/// Distance of p from the line segment a b.
fn distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (d, e) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let l = d[0] * d[0] + d[1] * d[1];
    let t = if l > 0.0 { ((e[0] * d[0] + e[1] * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
    (e[0] - t * d[0]).hypot(e[1] - t * d[1])
}

/// Whether the segments a b and c d have a point in common. Segments that only share an end do not count.
fn cross([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> bool {
    if a == c || a == d || b == c || b == d {
        return false;
    }
    let apart = |k: usize| a[k].max(b[k]) < c[k].min(d[k]) || c[k].max(d[k]) < a[k].min(b[k]);
    if apart(0) || apart(1) {
        return false;
    }
    let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    side(a, b, c) * side(a, b, d) <= 0.0 && side(c, d, a) * side(c, d, b) <= 0.0
}

/// The closed outline p with fewer corners, none of those left out farther than `tolerance` from it (Douglas and
/// Peucker). A shortcut that would cross the outline is not taken, and at least three corners stay, as in Shapely's
/// `simplify`. The corners kept are not always the same ones as there.
fn simplify(p: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
    let n = p.len();
    if n < 4 {
        return p.to_vec();
    }
    // Starts at the corner farthest from the first one: both ends of the two halves are then real corners.
    let far = |from: usize| {
        let d = |i: usize| (p[i][0] - p[from][0]).hypot(p[i][1] - p[from][1]);
        (0..n).max_by(|&i, &j| d(i).total_cmp(&d(j))).unwrap_or(0)
    };
    let (a, b) = { let a = far(0); let b = far(a); (a.min(b), a.max(b)) };
    if a == b {
        return p.to_vec();
    }
    let at = |i: usize| p[i % n];
    let mut keep = vec![true; n];
    let mut todo = vec![(b, a + n), (a, b)];
    while let Some((i, j)) = todo.pop() {
        if j - i < 2 {
            continue;
        }
        let d = |k: usize| distance(at(k), at(i), at(j));
        let worst = (i + 1..j).max_by(|&k, &l| d(k).total_cmp(&d(l))).unwrap_or(i + 1);
        if d(worst) <= tolerance && keep.iter().filter(|k| **k).count() - (j - i - 1) > 2 {
            // against the outline as it is now, without the piece that the shortcut replaces
            let rest: Vec<usize> = (j..=i + n).filter(|k| keep[k % n]).collect();
            if !rest.windows(2).any(|s| cross([at(i), at(j)], [at(s[0]), at(s[1])])) {
                (i + 1..j).for_each(|k| keep[k % n] = false);
                continue;
            }
        }
        todo.extend([(worst, j), (i, worst)]);
    }
    p.iter().zip(keep).filter(|(_, k)| *k).map(|(q, _)| *q).collect()
}

/// The command `plan`.
pub fn command(mut args: impl Iterator<Item = String>) -> Result<i32> {
    const USAGE: &str = "usage: plan KEY --grid WxH [--lift PIECE]... --out FILE";
    let (mut key, mut size, mut lifted, mut out) = (None, None, Vec::new(), None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--grid" => {
                let v = args.next().ok_or(USAGE)?;
                let (w, h) = v.split_once('x').ok_or(USAGE)?;
                size = Some([w.parse()?, h.parse()?]);
            }
            "--lift" => lifted.push(args.next().ok_or(USAGE)?),
            "--out" => out = args.next().map(PathBuf::from),
            _ if key.is_none() && !a.starts_with('-') => key = Some(a),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(key), Some(size), Some(out)) = (key, size, out) else { return Err(USAGE.into()) };
    let built = crate::build(&key, &Cfg { draft: true, ..Cfg::default() })?;
    let pieces: Vec<(&str, &Manifold)> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
    std::fs::write(out, Plan::new(&pieces, size, &lifted)?.json())?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::{bx, cylinder, diff, union};

    /// A plate of 2 x 1 squares with a room, a door in the front wall and a roof.
    fn house() -> [Manifold; 2] {
        let plate = bx(-25.4, 25.4, -12.7, 12.7, 0.0, 2.0);
        let walls = diff(&bx(-15.0, 15.0, -10.0, 10.0, 1.0, 30.0), &[bx(-12.6, 12.6, -7.6, 7.6, 2.0, 31.0)]);
        let door = bx(-5.0, 5.0, -11.0, -7.0, 2.0, 25.0);
        [union(&[plate, diff(&walls, &[door])]), cylinder(10.0, 14.0, 2.0, 64).translate(0.0, 0.0, 30.0)]
    }

    fn plan() -> Plan {
        let [base, roof] = house();
        Plan::new(&[("base", &base), ("roof", &roof)], [2, 1], &["roof".to_string()]).unwrap()
    }

    #[test]
    fn floor_and_heights() {
        let p = plan();
        assert_eq!(p.floor, 2.0);
        let z: Vec<f64> = p.parts[0].levels.iter().map(|l| l.0).collect();
        assert_eq!(z[..5], [0.6, 1.8, 2.45, 3.3, 4.3]);
        assert_eq!(z[z.len() - 3..], [27.8, 29.3, 29.88]);
        let z: Vec<f64> = p.parts[1].levels.iter().map(|l| l.0).collect();
        assert_eq!((z[0], z[1], z[z.len() - 1]), (30.3, 31.8, 39.88));
    }

    /// x runs along the front, y from the back wall: the door is at the large y.
    #[test]
    fn outlines_lie_on_the_grid() {
        let p = plan();
        let at = |z: f64| &p.parts[0].levels.iter().find(|l| l.0 == z).unwrap().1;
        let sorted = |r: &Ring| { let mut r = r.clone(); r.sort_unstable(); r };
        assert_eq!(at(0.6).len(), 1);
        assert_eq!(sorted(&at(0.6)[0]), [[0, 0], [0, 254], [508, 0], [508, 254]]);
        let [walls] = &at(4.3)[..] else { panic!("the door opens the room, so there is one outline") };
        assert_eq!(walls.len(), 12);
        let door: Vec<[i32; 2]> = sorted(walls).into_iter().filter(|q| q[0] == 204 || q[0] == 304).collect();
        assert_eq!(door, [[204, 203], [204, 227], [304, 203], [304, 227]]);
        assert_eq!(at(26.3).len(), 2, "above the door the room is a hole");
    }

    #[test]
    fn reads_like_the_python_file() {
        let part = Part { name: "base".into(), levels: vec![(0.6, vec![vec![[0, 1], [20, 3], [4, 50]]]), (13.0, vec![])] };
        let p = Plan { size: [2, 1], floor: 2.0, lifted: vec!["roof".into()], parts: vec![part] };
        let want = r#"{"size":[2,1],"floor":2.0,"lifted":["roof"],"parts":{"base":{"levels":[[0.6,[[0,1,20,3,4,50]]],[13.0,[]]]}}}"#;
        assert_eq!(p.json(), want);
    }

    #[test]
    fn simpler_outlines_stay_close_and_do_not_cross() {
        // a star with ragged edges, and a comb whose gaps are narrower than the tolerance
        let star = |i: usize| { let a = i as f64 * 0.01; let r = 8.0 + 3.0 * (5.0 * a).sin() + 0.04 * (97.0 * a).sin(); [r * a.cos(), r * a.sin()] };
        let star: Vec<[f64; 2]> = (0..628).map(star).collect();
        let mut comb = vec![[0.0, -3.0]];
        comb.extend((0..10).flat_map(|i| { let x = 0.5 * i as f64; [[x, 0.0], [x + 0.2, 5.0], [x + 0.42, 5.0], [x + 0.45, 0.05]] }));
        comb.push([5.0, -3.0]);
        for p in [star, comb] {
            let q = simplify(&p, TOLERANCE);
            assert!(q.len() > 3 && q.len() < p.len(), "{} of {}", q.len(), p.len());
            let side = |i: usize| [q[i], q[(i + 1) % q.len()]];
            for c in &p {
                let d = (0..q.len()).map(|i| distance(*c, side(i)[0], side(i)[1])).fold(f64::MAX, f64::min);
                assert!(d <= TOLERANCE + 1e-9, "{d}");
            }
            for i in 0..q.len() {
                assert!((0..i).all(|j| !cross(side(i), side(j))), "sides cross at {i}");
            }
        }
    }

    #[test]
    fn small_outlines_and_unknown_pieces() {
        let rod = cylinder(20.0, 0.15, 0.15, 16);
        assert!(rings(&rod, 5.0, [1, 1]).is_empty());
        let triangle = [[0.0, 0.0], [0.1, 0.0], [0.0, 0.1], [0.0, 0.05]];
        assert!(simplify(&triangle, TOLERANCE).len() >= 3);
        assert!(Plan::new(&[("base", &rod)], [1, 1], &["lid".to_string()]).is_err());
    }
}
