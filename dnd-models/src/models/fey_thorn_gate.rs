//! Thorn Gate (#1598), 3x1: two trunks of wound briars that grow together over a pointed arch. A face in the thorns above it asks the
//! riddle; the marks of the answer are cut into the sill. The two leaves stand on pegs in the sill and swing inward. Joints of the
//! thorn wall at both ends. Pieces: gate, leaf_left, leaf_right, clip.
use crate::geom::{linspace, smoothstep, v, V3};
use crate::kits::arctic_village::snow_cap;
use crate::kits::eth::mark;
use crate::kits::fey::{bramble, rose};
use crate::kits::fey_thorn::{at, briar_leaves, hip, rime, thorn_clip, thorn_post, thorn_socket, two_seasons, wound, POST, POST_L};
use crate::kits::folk::Local;
use crate::kits::jungle::leaf;
use crate::kits::underdark::{filled, rock};
use crate::kits::village::{bounds, bx, chain, clean, cyl, cyl_y, diff, section, union};
use crate::kits::village_join::join_clear;
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const HALF: [f64; 2] = [37.9, 12.5];
/// Top of the sill.
const SILL: f64 = 3.0;
/// Clear width and height of the arch, from the sill.
const ARCH: [f64; 2] = [30.0, 37.5];
/// The arch is this much wider all round from the plane REBATE backward, for the leaves.
const WIDER: f64 = 2.5;
const REBATE: f64 = -2.2;
/// The briars over the arch end at this y.
const DEPTH: f64 = 7.8;
/// Leaves: |x| of the axis, reach from it, half the thickness, height at the hinge and at the tip, radius of the stile.
const AXIS: f64 = 12.7;
const REACH: f64 = 12.4;
const HALF_T: f64 = 1.9;
const RISE: [f64; 2] = [24.5, 35.0];
const STILE: f64 = 1.6;
/// Peg of a leaf: radius and length.
const PEG: [f64; 2] = [1.2, 1.6];

/// Height of a leaf at the distance s from its axis.
fn crest(s: f64) -> f64 {
    RISE[0] + (RISE[1] - RISE[0]) * smoothstep(8.4, REACH, s)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1598);
    let [hx, hy] = HALF;
    let ends = [[hx, 0.0, 0.0], [-hx, 0.0, 180.0]];
    let mut keep: Vec<[f64; 3]> = (-5..=5).map(|k| [7.0 * f64::from(k), 0.0, 7.4]).collect();
    keep.extend([-33.0, -24.0, -14.0, -5.0, 5.0, 14.0, 24.0, 33.0].map(|x| [x, 8.8, 3.7]));
    let drifts = [[-30.0, 9.2, 7.6, 3.1], [-22.0, 9.6, 5.0, 2.8], [22.4, 9.4, 5.6, 2.9], [31.0, 9.4, 6.6, 2.9]];
    let mut parts = vec![two_seasons(cfg, 3.0, 1.0, &keep, &drifts, 5, &mut rng), bx(-17.0, 17.0, -8.6, 9.8, 0.0, SILL)];
    parts.extend(ends.map(|e| thorn_post(cfg, e, &mut rng)));
    let canes = trunks(cfg, &mut rng);
    let wood = union(&[&parts[2..], &canes[..]].concat());
    let over = &union(&[canes, face_side(cfg, &wood, &mut rng), winter(cfg, &wood)].concat()) ^ &bx(-hx, hx, -11.0, DEPTH, 0.0, 80.0);
    parts.push(over);
    let mut cuts = vec![opening(cfg), floor_flags(33.0, 18.0, SILL, &mut rng, 0.0, 5.6).translate(0.0, 0.6, 0.0)];
    // the answer: a name, a year, a shadow
    cuts.extend([-8.0, 0.0, 8.0].into_iter().enumerate().map(|(k, x)| mark(cfg, k, 2.2, -0.4, 0.5).rotate(-90.0, 0.0, 0.0).translate(x, -5.6, SILL)));
    cuts.extend([-AXIS, AXIS].map(|x| cyl(x, 0.0, SILL - PEG[1] - 0.4, PEG[0] + join_clear(cfg), 4.0, cfg.seg(40))));
    cuts.extend(ends.map(|[x, ..]| bx(x - POST_L + 0.6, x + POST_L - 0.6, -hy, hy, POST, 80.0)));
    cuts.extend(ends.map(|e| thorn_socket(cfg, e)));
    let gate = diff(&(&union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 80.0)), &cuts);
    let left = wing(cfg, -1.0, &mut rng).translate(-AXIS, 0.0, SILL + 0.01);
    let right = wing(cfg, 1.0, &mut rng).rotate(0.0, 0.0, 180.0).translate(AXIS, 0.0, SILL + 0.01);
    filled(vec![("gate", clean(&gate, 15.0)), ("leaf_left", left), ("leaf_right", right), ("clip", thorn_clip(cfg, -hx + POST_L / 2.0))])
}

/// The arch, with the rebate of the leaves behind it.
fn opening(cfg: &Cfg) -> Manifold {
    let [w, h] = ARCH;
    &pointed_shape(cfg, 0.0, SILL, w, h, -20.0, 20.0, 0.0, None) + &pointed_shape(cfg, 0.0, SILL, w, h, REBATE, 20.0, WIDER, None)
}

/// The trunks that meet over the arch, and the canes that lead from the posts to their crown.
fn trunks(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let half = [[21.6, 1.0], [21.4, 12.0], [20.4, 22.0], [17.2, 31.0], [11.6, 39.0], [5.4, 45.0]];
    let mut path: Vec<V3> = half.iter().map(|&[x, z]| v(-x, 0.0, z)).collect();
    path.push(v(0.0, 0.0, 47.6));
    path.extend(half.iter().rev().map(|&[x, z]| v(x, 0.0, z)));
    let mut out = vec![wound(cfg, &path, &[4.8, 4.5, 4.2, 4.0, 4.2, 4.5, 4.8], 5, 2.6, 1.6, rng, 5)];
    for (s, y) in [(-1.0, -2.4), (-1.0, 2.6), (1.0, -2.0), (1.0, 3.0)] {
        let up = [[31.0, 18.0], [27.6, 25.0], [23.0, 33.0], [16.6, 42.0], [9.6, 50.0], [2.0, 56.0]].map(|[x, z]| v(s * x, y * (1.0 - z / 90.0), z));
        out.push(bramble(cfg, &up, 1.5, rng, 4));
        let root = [[30.0, 14.0], [26.4, 10.0], [24.0, 5.0], [22.0, 0.6]].map(|[x, z]| v(s * x, 1.8 * y, z));
        out.push(bramble(cfg, &root, 1.6, rng, 4));
    }
    // crown of thorns round the face
    for (dy, z) in [(0.6, 57.6), (2.8, 60.4)] {
        let loop_ = [[-13.0, 39.0], [-11.0, 48.0], [-6.6, z - 3.4], [0.0, z], [6.6, z - 3.4], [11.0, 48.0], [13.0, 39.0]].map(|[x, z]| v(x, dy, z));
        out.push(bramble(cfg, &loop_, 1.5, rng, 2));
    }
    out
}

/// Where a line through the wood ends: along Y at the place (a, b) = (x, z) or along Z at (x, y), toward `side`. The brambles are
/// wound at random, so what lies on them has to look for their surface. `None` where the line meets nothing.
fn surface(wood: &Manifold, [a, b]: [f64; 2], upright: bool, side: f64) -> Option<f64> {
    let line = if upright { cyl(a, b, 0.0, 0.3, 80.0, 8) } else { cyl_y(a, b, 0.3, -20.0, 20.0, 8) };
    let hit = wood ^ &line;
    if hit.is_empty() {
        return None;
    }
    let (b, axis) = (bounds(&hit), if upright { 2 } else { 1 });
    Some(if side > 0.0 { b[axis + 3] } else { b[axis] })
}

/// The face, its beard of leaves, the roses and the leaves on the summer side.
fn face_side(cfg: &Cfg, wood: &Manifold, rng: &mut Rng) -> Vec<Manifold> {
    let l = at(v(0.0, -3.0, 50.0), 0.0, 1.0);
    let front = v(0.0, -1.0, 0.25);
    let head = rock(cfg, &riddler(cfg, &l), 0.13);
    let mut out = beard(cfg, &(wood + &head));
    out.push(head);
    for [x, y, z, r] in [[-9.6, -4.2, 44.6, 2.8], [9.8, -4.2, 45.0, 2.6], [-17.6, -5.2, 31.4, 2.6], [20.4, -5.8, 22.0, 2.8], [-22.0, -5.8, 13.0, 2.4], [18.2, -5.2, 32.0, 2.2], [21.8, -5.8, 7.4, 2.4], [-32.4, -5.4, 18.0, 2.6], [33.0, -5.4, 10.0, 2.5]] {
        // its heart a little under the outermost cane
        let y = surface(wood, [x, z], false, -1.0).map_or(y, |s| s + 0.3 * r);
        out.push(rose(cfg, v(x, y, z), front, r));
    }
    for s in [-1.0, 1.0] {
        let line: Vec<V3> = [[25.0, 6.0], [24.6, 13.0], [23.4, 20.0], [21.6, 27.0], [17.8, 34.4], [13.0, 40.6], [8.0, 45.0]].map(|[x, z]| v(s * x, -4.4, z)).to_vec();
        out.push(briar_leaves(cfg, &line, front, 3.8, 1, rng));
    }
    out.extend([[-4.4, 0.8, 58.0], [4.4, 0.8, 58.2], [0.0, 2.8, 61.8]].map(|[x, y, z]| hip(cfg, v(x, y, z), 1.4)));
    out
}

/// Beard of leaves: it hangs from the chin over the crown of the arch, on the surface of `under`.
fn beard(cfg: &Cfg, under: &Manifold) -> Vec<Manifold> {
    let hair = |k: i32| {
        let q = f64::from(k);
        let (x, z) = (1.75 * q, 44.4 + 0.32 * q * q);
        let y = surface(under, [x, z], false, -1.0).unwrap_or(-4.9);
        leaf(cfg, v(x, y, z), v(0.06 * q, -1.0, -0.1), v(0.16 * q, -0.1, -1.0), 5.4 - 0.3 * q.abs(), 2.7)
    };
    (-3..=3).map(hair).collect()
}

/// The face of the riddler: old, hook-nosed, one brow raised, a smile that knows the answer. Faces -Y, 11 wide and 14 high.
fn riddler(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let fat = |r: f64| cfg.pick(r, r.max(0.55));
    let mut o = vec![
        add(l.ell([0.0, 0.6, 0.6], [5.4, 4.0, 6.4]), 0.0),
        add(l.ell([0.0, -1.0, -4.4], [2.6, 2.2, 2.2]), 0.8), // chin
        add(l.ell([0.0, -2.0, 3.6], [3.6, 1.6, 2.0]), 0.8),  // forehead
    ];
    for s in [-1.0, 1.0] {
        let up = if s > 0.0 { 0.9 } else { 0.0 };
        o.extend([
            add(l.ell([3.0 * s, -2.0, -0.9], [1.5, 1.4, 1.2]), 0.5),
            sub(l.ell([2.05 * s, -3.6, 1.0], [1.45, 1.1, 1.0]), 0.25),
            add(l.sphere([2.0 * s, -2.55, 0.95], 1.15), 0.05),
            sub(l.sphere([1.75 * s, -3.7, 0.95], cfg.pick(0.34, 0.42)), 0.04),
            // heavy lids and brows of bent twigs
            add(l.tube(&[[0.9 * s, -3.4, 1.3], [2.0 * s, -3.75, 1.75 + 0.3 * up], [3.3 * s, -2.9, 1.2]], &[fat(0.35), fat(0.42), fat(0.32)]), 0.12),
            add(l.tube(&[[0.7 * s, -3.6, 2.2], [2.2 * s, -3.9, 3.1 + up], [4.4 * s, -2.4, 3.0 + 0.8 * up], [5.6 * s, -1.2, 4.6 + 0.6 * up]], &[0.6, 0.75, 0.6, fat(0.4)]), 0.2),
            add(l.tube(&[[1.1 * s, -3.6, -0.8], [2.4 * s, -3.4, -1.9], [2.7 * s, -2.7, -3.2]], &[fat(0.35), fat(0.4), fat(0.3)]), 0.3),
        ]);
    }
    o.extend([
        add(l.tube(&[[0.0, -3.0, 2.0], [0.0, -4.5, 0.6], [0.1, -5.6, -0.8], [0.1, -5.0, -1.7]], &[0.7, 0.85, 0.95, 0.6]), 0.3),
        add(l.sphere([-0.8, -4.0, -1.1], 0.7), 0.25),
        add(l.sphere([0.9, -4.0, -1.1], 0.7), 0.25),
        // the mouth, higher at one corner
        add(l.tube(&[[-2.2, -2.9, -2.9], [0.0, -3.5, -3.0], [2.5, -2.8, -2.2]], &[0.7, 0.8, 0.6]), 0.4),
        sub(l.tube(&[[-2.0, -3.6, -2.9], [0.0, -4.25, -3.05], [2.6, -3.5, -2.1]], &[cfg.pick(0.24, 0.35)]), 0.08),
    ]);
    o
}

/// Rime and snow behind and above, on the surface of the wood.
fn winter(cfg: &Cfg, wood: &Manifold) -> Vec<Manifold> {
    let back = v(0.0, 1.0, 0.0);
    let mut out = Vec::new();
    for s in [-1.0, 1.0] {
        for [x, y, z] in [[23.0, 5.0, 8.0], [20.0, 5.2, 14.0], [22.4, 5.0, 20.0], [18.6, 5.0, 27.0], [17.0, 4.8, 34.0], [10.6, 4.6, 40.0], [5.4, 4.4, 47.0], [31.0, 5.0, 15.0], [33.4, 5.0, 7.0]] {
            // where the wood leans out over its foot, the needles have to pass in front of that
            let y = [(z, 0.0), (z + 2.5, 0.8)].iter().filter_map(|&(z, off)| Some(surface(wood, [s * x, z], false, 1.0)? - off)).reduce(f64::max).map_or(y, |b| b - 0.3);
            out.push(rime(cfg, v(s * x, y, z), back, 3.4));
        }
        for [x, y, z, rx, ry, h] in [[6.6, 2.4, 57.0, 2.4, 1.6, 1.2], [12.6, 2.4, 47.4, 1.8, 2.0, 1.4]] {
            let z = surface(wood, [s * x, y], true, 1.0).map_or(z, |t| t - 0.5);
            out.push(snow_cap(cfg, s * x, y, z, rx, ry, h));
        }
    }
    out
}

/// One leaf of the gate, its axis on the Z axis, from z = 0 up; it reaches toward +X. `front`: on which side of Y its rose is.
fn wing(cfg: &Cfg, front: f64, rng: &mut Rng) -> Manifold {
    let r = 1.15;
    let mut canes = Vec::new();
    // two layers that cross
    for (y, s) in [(-0.65, 1.0), (0.65, -1.0)] {
        for k in 0..8 {
            let z = -9.0 + 5.6 * f64::from(k);
            let line: Vec<V3> = linspace(0.0, 1.0, 5).map(|t| v(REACH * t, y, z + 12.0 * if s > 0.0 { t } else { 1.0 - t })).collect();
            canes.push(bramble(cfg, &line, r, rng, 5));
        }
    }
    let edge: Vec<V3> = linspace(0.0, REACH - 1.2, 9).map(|s| v(s, 0.0, crest(s + 0.8) - 3.4)).collect();
    canes.push(chain(&edge, &[1.4], cfg.seg(16)));
    canes.push(chain(&[v(REACH - 1.4, 0.0, 0.0), v(REACH - 1.5, 0.0, 14.0), v(REACH - 1.3, 0.0, 24.0), v(REACH - 1.5, 0.0, RISE[1] - 3.0)], &[1.4], cfg.seg(16)));
    canes.push(chain(&[v(0.0, 0.0, 0.8), v(REACH, 0.0, 0.8)], &[1.3], cfg.seg(16)));
    for p in &edge[1..] {
        canes.push(chain(&[*p, *p + v(0.3, 0.0, 3.0)], &[1.1, cfg.pick(0.35, 0.5)], cfg.seg(12)));
    }
    for (s, z, up) in [(3.0, 6.0, 1.0), (8.6, 9.0, -1.0), (4.0, 14.0, -1.0), (9.0, 21.0, 1.0), (3.4, 21.4, 1.0)] {
        canes.push(leaf(cfg, v(s, 0.95 * front, z), v(0.0, front, 0.0), v(0.7 * up, 0.0, 0.8), 4.4, 3.0));
        canes.push(leaf(cfg, v(s, -0.95 * front, z + 1.0), v(0.0, -front, 0.0), v(-0.7 * up, 0.0, 0.8), 4.0, 2.8));
    }
    // the outline that swings free: from the axis to the tip
    let mut p = vec![[0.0, 0.0], [REACH, 0.0]];
    p.extend(linspace(REACH, 0.0, 25).map(|s| [s, crest(s)]));
    let plan = Manifold::extrude(&section(&p), 2.0 * HALF_T).rotate(90.0, 0.0, 0.0).translate(0.0, HALF_T, 0.0);
    union(&[
        clean(&(&union(&canes) ^ &plan), 15.0),
        cyl(0.0, 0.0, 0.0, STILE, RISE[0] - 1.0, cfg.seg(36)),
        cyl(0.0, 0.0, -PEG[1], PEG[0], PEG[1] + 0.5, cfg.seg(36)),
        rose(cfg, v(6.2, 1.5 * front, 17.0), v(0.0, front, 0.2), 2.5),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// Height over the sill's level 0 of the arch at x, `grow` wider all round.
    fn arch(x: f64, grow: f64) -> f64 {
        let [w, h] = ARCH;
        let (r, x) = (w + grow, x.abs() + w / 2.0);
        if x >= r { 0.0 } else { h - w * 0.75f64.sqrt() + (r * r - x * x).sqrt() }
    }

    /// The arch is at least 36 mm high. The leaves swing from shut to square under it without touching it or each other, and
    /// leave 20 mm between them.
    #[test]
    fn the_leaves_swing() {
        assert!((arch(0.0, 0.0) - ARCH[1]).abs() < 1e-9 && ARCH[1] >= 36.0);
        assert!(AXIS - REACH >= 0.25 && 2.0 * (AXIS - HALF_T) >= 20.0);
        for a in linspace(0.0, 90.0, 46) {
            let (sin, cos) = a.to_radians().sin_cos();
            for s in linspace(0.0, REACH, 60) {
                for y in [-HALF_T, 0.0, HALF_T] {
                    // the leaf at +X: s runs toward -X when it is shut
                    let (px, py) = (AXIS - s * cos + y * sin, s * sin + y * cos);
                    assert!(px.abs() < ARCH[0] / 2.0 + WIDER - 0.3, "{a} {s}: {px}");
                    assert!(px > 0.0 && py > REBATE + 0.2, "{a} {s} {y}");
                    assert!(py > DEPTH || crest(s) + 0.3 < arch(px, WIDER), "{a} {s} {y}: {} {}", crest(s), arch(px, WIDER));
                }
            }
        }
    }

    /// The hole of the peg stays inside the plate.
    #[test]
    fn the_peg_fits() {
        assert!(SILL - PEG[1] - 0.4 >= 0.9 && AXIS + STILE + 0.4 < ARCH[0] / 2.0);
    }

    /// Beard, rime and snow can be seen: none lies wholly in the wood, and each touches it.
    #[test]
    fn what_grows_on_the_wood_shows() {
        let mut wrong = Vec::new();
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1598);
            let mut wood = trunks(cfg, rng);
            wood.extend([[HALF[0], 0.0, 0.0], [-HALF[0], 0.0, 180.0]].map(|e| thorn_post(cfg, e, rng)));
            let wood = union(&wood);
            let under = &wood + &rock(cfg, &riddler(cfg, &at(v(0.0, -3.0, 50.0), 0.0, 1.0)), 0.13);
            for (name, all) in [("beard", beard(cfg, &under)), ("winter", winter(cfg, &wood))] {
                for (i, m) in all.iter().enumerate() {
                    let sunk = (m ^ &under).volume() / m.volume();
                    let b = bounds(m);
                    if !(sunk > 0.005 && sunk < 0.75 && b[1] > -11.0 && b[1] < DEPTH - 0.5) {
                        wrong.push(format!("{name} {i}, fdm {fdm}: {sunk:.3} {b:.1?}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
