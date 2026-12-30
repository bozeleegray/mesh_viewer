//! Feywild Court (#1582), batches 3 and 7: bird legs, roofs of leaves, tendrils, water lilies and their pads, clipped hedges and
//! topiary beasts, bones and skull lamps. (Rust only; the rest of the set's parts are in `kits::fey`.)
use crate::geom::{v, M3, UP, V3};
use crate::kits::eth::smooth;
use crate::kits::folk::Local;
use crate::kits::jungle::leaf;
use crate::kits::underdark::{ball, lathe, polar};
use crate::kits::village::{bx, chain, cyl, diff, field, hull, hull_points, place, solid, sphere, torus, union};
use crate::kits::village_organic::leaf_shingle;
use crate::kits::village_props::skull;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Op};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// How far the leaves of a hedge stand out of its core.
pub const LEAFAGE: f64 = 0.9;

/// Points along a line, about `step` apart.
fn along(a: V3, b: V3, step: f64) -> Vec<V3> {
    let n = ((b - a).len() / step).ceil().max(1.0) as usize;
    (0..=n).map(|i| a.lerp(b, i as f64 / n as f64)).collect()
}

/// Leg of a giant bird: a feathered thigh from the hip to the hock, a shin with scutes down to the ankle, three toes in front and
/// one behind that dig their claws in. `yaw`: where the toes point (0: -Y, 90: +X); r: radius of the shin. The ground lies
/// 1.3 r under the ankle.
pub fn bird_leg(cfg: &Cfg, hip: V3, hock: V3, ankle: V3, yaw: f64, r: f64) -> Manifold {
    let seg = cfg.seg(20);
    let scutes = |p: &[V3], q: f64| chain(p, &(0..p.len()).map(|i| q + if i % 2 == 0 { 0.0 } else { 0.3 }).collect::<Vec<f64>>(), seg);
    let mut out = vec![
        chain(&[hip, hip.lerp(hock, 0.45), hock], &[2.3 * r, 1.9 * r, 1.1 * r], cfg.seg(28)),
        scutes(&along(hock, ankle, 1.2), r),
        ball(cfg, hock[0], hock[1], hock[2], 1.3 * r, [1.0; 3], 20),
        ball(cfg, ankle[0], ankle[1], ankle[2], 1.3 * r, [1.0; 3], 20),
    ];
    // feathers in three rows, each lying over the next
    let d = (hock - hip).unit();
    let e = d.cross(v(1.0, 0.0, 0.0)).unit();
    let f = d.cross(e);
    for (row, (t, q)) in [(0.12, 2.2), (0.38, 1.96), (0.62, 1.6)].into_iter().enumerate() {
        for k in 0..8 {
            let (s, c) = (2.0 * PI * (k as f64 + 0.5 * (row % 2) as f64) / 8.0).sin_cos();
            let n = e * c + f * s;
            out.push(leaf(cfg, hip.lerp(hock, t) + n * (q * r - 0.2), n + d * 0.12, d, 3.2 * r, 1.7 * r));
        }
    }
    let ground = ankle[2] - 1.3 * r;
    for (turn, l) in [(-34.0, 7.6), (0.0, 8.6), (34.0, 7.6), (180.0, 4.6)] {
        let [x, y] = polar(0.0, 0.0, 1.0, yaw + turn);
        let at = |q: f64, z: f64| v(ankle[0] + q * x, ankle[1] + q * y, ground + z);
        let (knuckle, tip) = (at(0.5 * l, 1.05 * r), at(l, 0.6 * r));
        out.push(scutes(&[along(at(0.0, 1.1 * r), knuckle, 1.2), along(knuckle, tip, 1.2)[1..].to_vec()].concat(), 0.66 * r));
        out.push(chain(&[tip, at(l + 1.3, 0.55 * r), at(l + 2.2, 0.1)], &[0.55 * r, 0.42 * r, cfg.pick(0.4, 0.55)], cfg.seg(14)));
    }
    union(&out)
}

/// Roof of overlapping leaves over rectangles [x0, x1, y0, y1] at rising heights: straight between them, `row` mm from one row of
/// leaves to the next. The leaves reach about 0.35 `row` over the eave.
pub fn leaf_roof(cfg: &Cfg, levels: &[([f64; 4], f64)], row: f64) -> Manifold {
    let corners = |([x0, x1, y0, y1], z): ([f64; 4], f64)| [v(x0, y0, z), v(x1, y0, z), v(x1, y1, z), v(x0, y1, z)];
    let mut out = Vec::new();
    for w in levels.windows(2) {
        let (low, high) = (corners(w[0]), corners(w[1]));
        out.push(hull_points(&[low, high].concat()));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let on = |s: f64, t: f64| low[i].lerp(low[j], s).lerp(high[i].lerp(high[j], s), t);
            let up = on(0.5, 1.0) - on(0.5, 0.0);
            let along = (low[j] - low[i]).unit();
            // `perp` returns a unit vector
            let (long, up) = (up.len(), up.perp(along));
            let n = along.cross(up).unit();
            let rows = (long / row).round().max(1.0) as usize;
            for k in 0..rows {
                let t = (k as f64 + 1.0) / rows as f64;
                let wide = (on(1.0, t) - on(0.0, t)).len();
                let m = (wide / (0.95 * row)).round().max(1.0) as usize;
                // every other row is moved by half a leaf, so that it closes the hips
                let places: Vec<f64> = if k % 2 == 0 { (0..m).map(|q| (q as f64 + 0.5) / m as f64).collect() } else { (0..=m).map(|q| q as f64 / m as f64).collect() };
                for s in places {
                    let p = on(s, t) + n * 0.1;
                    out.push(leaf_shingle(cfg, p, -up, n, 1.3 * row, 1.3 * wide / m as f64, cfg.pick(1.0, 1.3), 7.0));
                }
            }
        }
    }
    union(&out)
}

/// Tendril that rises h from its foot and ends in a coil of radius s in the XZ plane, turned toward +X (`side` = 1) or -X.
pub fn tendril(cfg: &Cfg, foot: V3, h: f64, side: f64, s: f64, r: f64) -> Manifold {
    let c = foot + v(side * s, 0.0, h - s);
    let mut p = vec![foot, foot.lerp(c - v(side * s, 0.0, 0.0), 0.5) - v(side * 0.12 * s, 0.0, 0.0)];
    p.extend((0..=16).map(|i| i as f64 / 16.0).map(|t| {
        let (sin, cos) = (400.0 * t).to_radians().sin_cos();
        let q = s * (1.0 - 0.75 * t);
        c + v(-side * q * cos, 0.0, q * sin)
    }));
    let n = p.len() as f64;
    let least = cfg.pick(0.45, 0.6);
    let rs: Vec<f64> = (0..p.len()).map(|i| (r * (1.0 - 0.3 * i as f64 / n)).max(least)).collect();
    chain(&p, &rs, cfg.seg(12))
}

/// Water lily in full bloom: r its radius, standing at p. Three rings of pointed petals round a heart of stamens.
pub fn water_lily(cfg: &Cfg, p: V3, r: f64) -> Manifold {
    let thick = cfg.pick(0.5, 0.65);
    let mut out = vec![
        lathe(cfg, &[[0.0, -0.3], [0.62 * r, -0.3], [0.62 * r, 0.5], [0.4 * r, 0.9], [0.0, 0.9]], p[0], p[1], p[2], 32),
        ball(cfg, p[0], p[1], p[2] + 0.22 * r, 0.24 * r, [1.0, 1.0, 1.1], 20),
    ];
    for (count, ring, tilt, size, a0) in [(9, 0.6, 20.0, 0.42, 0.0), (8, 0.44, 45.0, 0.46, 22.0), (6, 0.28, 66.0, 0.5, 8.0f64)] {
        let (st, ct) = f64::to_radians(tilt).sin_cos();
        // the point lies at the tip
        let petal = hull(&[
            sphere(1.0, cfg.seg(16)).scale(0.7 * size * r, 1.6 * PI * ring * r / count as f64, thick),
            sphere(thick, 10).translate(size * r, 0.0, 0.0),
        ]);
        for k in 0..count {
            let (s, c) = (a0.to_radians() + 2.0 * PI * k as f64 / count as f64).sin_cos();
            let e = v(c, s, 0.0);
            let d = e * ct + UP * st;
            let side = UP.cross(e);
            out.push(place(&petal, M3([d, side, d.cross(side)]), p + e * (ring * r) + UP * (0.3 + 0.6 * size * r * st)));
        }
    }
    for k in 0..7 {
        let [x, y] = if k == 0 { [p[0], p[1]] } else { polar(p[0], p[1], 0.14 * r, 60.0 * k as f64) };
        out.push(ball(cfg, x, y, p[2] + 0.46 * r, cfg.pick(0.4, 0.55), [1.0; 3], 10));
    }
    union(&out)
}

/// Lily pad of radius r floating on z, with a raised rim, veins and a notch toward `ang` (degrees from +X). Returns it and its top.
pub fn lily_pad(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> (Manifold, f64) {
    let t = cfg.pick(0.8, 1.2);
    let q = cfg.pick(0.4, 0.5);
    let mut out = vec![cyl(0.0, 0.0, -0.3, r, 0.3 + t, cfg.seg(48)), torus(r - q, q, 10, cfg.seg(48)).translate(0.0, 0.0, t)];
    for k in 0..7 {
        let [a, b] = polar(0.0, 0.0, r - q, 90.0 + 25.7 + 51.4 * k as f64);
        out.push(chain(&[v(0.0, 0.0, t - 0.1), v(a, b, t - 0.1)], &[q], 8));
    }
    let far = 1.4 * r;
    let notch = hull_points(&[-1.0, 1.0 + t + q].map(|h| [v(0.2 * r, 0.0, h), v(far, 0.28 * far, h), v(far, -0.28 * far, h)]).concat());
    (diff(&union(&out), &[notch]).rotate(0.0, 0.0, ang).translate(x, y, z), z + t)
}

/// Clipped hedge along X, l long and h high from z = 0, its ends cut flat; `half`: half the thickness of its core. Leaves cover both
/// sides and the top and stand out by `LEAFAGE` at most.
pub fn clipped_hedge(cfg: &Cfg, l: f64, half: f64, h: f64, rng: &mut Rng) -> Manifold {
    let c = 0.5 * half;
    let core = hull(&[bx(-l / 2.0, l / 2.0, -half, half, -0.3, h - c), bx(-l / 2.0, l / 2.0, -half + c, half - c, 0.0, h)]);
    let sunk = cfg.pick(0.1, 0.45);
    let mut out = vec![core];
    let n = (l / 3.0).round().max(1.0) as usize;
    let rows = ((h - 1.0) / 2.9).round().max(1.0) as usize;
    for i in 0..n {
        for k in 0..=rows {
            for s in [-1.0, 1.0] {
                let x = -l / 2.0 + l * (i as f64 + if k % 2 == 0 { 0.3 } else { 0.75 } + rng.uniform(-0.15, 0.15)) / n as f64;
                let a = rng.uniform(-1.0, 1.0);
                let (p, m, d) = if k == rows {
                    (v(x, s * 0.45 * half, h - sunk), UP, v(a, s, 0.0))
                } else {
                    let z = 1.6 + (h - 3.0) * k as f64 / (rows - 1).max(1) as f64 + rng.uniform(-0.4, 0.4);
                    (v(x, s * (half - sunk), z), v(0.0, s, 0.0), v(a, 0.0, 1.0))
                };
                out.push(leaf(cfg, p, m, d, 3.6, 2.4));
            }
        }
    }
    let g = half + LEAFAGE;
    &union(&out) ^ &bx(-l / 2.0, l / 2.0, -g, g, -0.3, h + LEAFAGE)
}

/// Topiary beast of the frame l, sitting on z = 0 and facing -Y, 11 to 14 units high and at most 8 across: 0 hare, 1 swan, 2 cat, 3 bear.
pub fn beast(kind: usize, l: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let mut ell = |q: [f64; 3], r: [f64; 3]| o.push(add(l.ell(q, r), 0.5));
    let mut limbs: Vec<([f64; 3], [f64; 3], f64, f64)> = Vec::new();
    match kind {
        0 => {
            ell([0.0, 1.0, 2.9], [2.3, 2.8, 2.9]);
            ell([0.0, -0.8, 4.4], [1.8, 1.8, 2.7]);
            ell([0.0, -1.5, 7.7], [1.5, 1.8, 1.5]);
            ell([0.0, 3.5, 2.2], [1.0, 1.0, 1.0]);
            for s in [-1.0, 1.0] {
                ell([s * 1.9, 1.2, 1.7], [1.1, 2.0, 1.8]);
                limbs.push(([s * 0.7, -1.0, 8.4], [s * 1.3, 0.1, 13.2], 0.85, 0.75));
                limbs.push(([s * 0.8, -1.8, 3.2], [s * 0.9, -2.6, 0.6], 0.75, 0.75));
            }
        }
        1 => {
            ell([0.0, 0.7, 2.3], [2.5, 3.3, 2.4]);
            limbs.push(([0.0, 2.8, 3.0], [0.0, 3.6, 5.0], 1.3, 0.7));
            for s in [-1.0, 1.0] {
                ell([s * 1.9, 1.0, 3.5], [0.9, 2.7, 1.7]);
            }
            ell([0.0, -2.4, 11.2], [0.95, 1.15, 0.95]);
            limbs.push(([0.0, -2.8, 11.0], [0.0, -3.6, 10.5], 0.7, 0.6));
        }
        2 => {
            ell([0.0, 0.9, 2.3], [2.3, 2.5, 2.3]);
            ell([0.0, -0.8, 8.1], [1.75, 1.5, 1.45]);
            limbs.push(([0.0, 0.4, 3.0], [0.0, -0.5, 6.6], 1.9, 1.3));
            for s in [-1.0, 1.0] {
                limbs.push(([s * 1.0, -0.7, 9.0], [s * 1.3, -0.6, 10.7], 0.75, 0.6));
                limbs.push(([s * 0.8, -1.2, 4.4], [s * 0.9, -2.0, 0.7], 0.8, 0.8));
            }
        }
        _ => {
            ell([0.0, 0.6, 3.3], [2.6, 2.5, 3.3]);
            ell([0.0, -0.7, 7.9], [2.0, 1.8, 1.8]);
            ell([0.0, -2.4, 7.4], [0.95, 0.95, 0.85]);
            for s in [-1.0, 1.0] {
                ell([s * 1.4, -0.3, 9.5], [0.85, 0.75, 0.85]);
                limbs.push(([s * 2.3, -0.4, 5.4], [s * 1.5, -2.6, 3.4], 1.0, 0.9));
                limbs.push(([s * 1.5, -0.4, 1.3], [s * 2.0, -2.6, 1.1], 1.2, 1.1));
            }
        }
    }
    o.extend(limbs.into_iter().map(|(a, b, ra, rb)| add(l.cone(a, b, ra, rb), 0.5)));
    match kind {
        1 => o.push(add(l.tube(&[[0.0, -1.4, 3.2], [0.0, -2.9, 5.4], [0.0, -2.6, 8.0], [0.0, -1.6, 9.8], [0.0, -2.2, 11.2]], &[1.2 * l.s, l.s, 0.85 * l.s, 0.85 * l.s, 0.85 * l.s]), 0.5)),
        2 => o.push(add(l.tube(&[[0.0, 2.8, 0.9], [2.0, 2.9, 0.9], [3.1, 1.2, 0.9], [2.7, -0.8, 1.1]], &[0.8 * l.s]), 0.3)),
        _ => {}
    }
    o
}

/// The parts as clipped foliage: a surface of small lumps.
pub fn topiary(cfg: &Cfg, ops: &[Op], seed: u64) -> Manifold {
    let mut f = field(cfg, ops, 0.3, 1.2);
    let n = Noise3::new(cfg.pick(1.1, 1.5), seed);
    f.ripple(0.9, |p| 0.3 * n.at(p));
    solid(f)
}

/// Bone from a to b, with two knobs at either end.
pub fn bone(cfg: &Cfg, a: V3, b: V3, r: f64) -> Manifold {
    let d = (b - a).unit();
    let s = if d[2].abs() < 0.8 { UP.cross(d).unit() } else { v(1.0, 0.0, 0.0).cross(d).unit() };
    let k = 1.35 * r;
    let knob = |p: V3, q: f64| ball(cfg, p[0] + q * s[0], p[1] + q * s[1], p[2] + q * s[2], k, [1.0; 3], 14);
    union(&[chain(&[a, a.lerp(b, 0.5), b], &[1.15 * r, r, 1.15 * r], cfg.seg(14)), knob(a, 0.75 * k), knob(a, -0.75 * k), knob(b, 0.75 * k), knob(b, -0.75 * k)])
}

/// Skull of size s that burns inside, its middle at p, looking toward `ang` (0: -Y): a flame stands out of its crown.
pub fn skull_lamp(cfg: &Cfg, p: V3, s: f64, ang: f64) -> Manifold {
    let q = 0.2 * s;
    let flame = lathe(cfg, &[[0.0, 0.0], [q, 0.0], [1.3 * q, 0.28 * s], [0.9 * q, 0.55 * s], [cfg.pick(0.35, 0.5), 0.85 * s], [0.0, 0.9 * s]], p[0], p[1], p[2] + 0.36 * s, 18);
    union(&[skull(cfg, p[0], p[1], p[2], s, ang), flame])
}

/// Smooth cord or cane of radius r through the points.
pub fn cane(cfg: &Cfg, pts: &[V3], r: f64) -> Manifold {
    chain(&smooth(pts, 5), &[r], cfg.seg(14))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::rot;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1582);
            let o = v(0.0, 0.0, 0.0);
            let l = Local(o, rot(0.0, 0.0, 0.0), 1.0);
            let g = 1.5 + LEAFAGE;
            let mut parts = vec![
                ("leg", bird_leg(cfg, v(2.0, 2.0, 22.0), v(0.5, 9.0, 13.0), v(0.0, 0.0, 2.2), 0.0, 1.7), [-8.5, -11.8, -0.6], [8.5, 14.0, 27.5]),
                ("roof", leaf_roof(cfg, &[([-15.0, 15.0, -13.0, 13.0], 0.0), ([-6.0, 8.0, -5.0, 6.0], 12.0), ([0.0, 3.0, -1.0, 2.0], 24.0)], 5.0), [-18.5, -16.5, -2.5], [18.5, 16.5, 26.0]),
                ("tendril", tendril(cfg, o, 9.0, 1.0, 2.6, 0.8), [-1.4, -0.9, -0.9], [6.0, 0.9, 9.8]),
                ("lily", water_lily(cfg, o, 6.0), [-6.8, -6.8, -0.4], [6.8, 6.8, 7.0]),
                ("pad", lily_pad(cfg, 0.0, 0.0, 0.0, 4.0, 30.0).0, [-4.1, -4.1, -0.4], [4.1, 4.1, 1.8]),
                ("hedge", clipped_hedge(cfg, 26.0, 1.5, 24.0, rng), [-13.0, -g, -0.3], [13.0, g, 24.0 + LEAFAGE]),
                ("bone", bone(cfg, o, v(0.0, 0.0, 10.0), 0.8), [-2.0, -2.0, -1.2], [2.0, 2.0, 11.2]),
                ("skull lamp", skull_lamp(cfg, o, 4.0, 0.0), [-1.9, -2.2, -2.5], [1.9, 2.2, 5.2]),
                ("cane", cane(cfg, &[o, v(3.0, 0.0, 4.0), v(0.0, 2.0, 9.0)], 0.8), [-1.0, -1.0, -1.0], [4.4, 3.0, 10.0]),
            ];
            for k in 0..4 {
                parts.push((["hare", "swan", "cat", "bear"][k], topiary(cfg, &beast(k, &l), 7), [-4.5, -4.8, -0.9], [4.5, 5.2, 14.6]));
            }
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:?}");
            }
        }
    }
}
