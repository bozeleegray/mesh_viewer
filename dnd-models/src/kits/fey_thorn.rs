//! Feywild Court (#1582), batch 6: briars wound round a core, the posts and joints that the thorn wall, its corner and the thorn
//! gate have in common, hoops of thorn, rime, a knight in armor. (Rust only; the rest of the set's parts are in `kits::fey`.)
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::arctic_village::snow_cap;
use crate::kits::eth::smooth;
use crate::kits::fey::{bramble, meadow, GROUND};
use crate::kits::folk::Local;
use crate::kits::jungle::leaf;
use crate::kits::underdark::ball;
use crate::kits::village::{bounds, bx, chain, clean, cyl, cyl_y, hull, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Height of a post: the socket of the joint is in its flat top.
pub const POST: f64 = 26.0;
/// Length of a post along the wall and half its depth.
pub const POST_L: f64 = 10.0;
pub const POST_D: f64 = 4.8;
/// Joint: depth, width of the bar, radius of its heads, reach.
pub const JOINT: [f64; 4] = [2.0, 3.0, 2.6, 5.0];

/// Core along a path in the plane y = const (radii `rs` at its points), with `n` brambles of radius r wound round it, `turns`
/// times from end to end.
#[allow(clippy::too_many_arguments)]
pub fn wound(cfg: &Cfg, path: &[V3], rs: &[f64], n: usize, turns: f64, r: f64, rng: &mut Rng, every: usize) -> Manifold {
    let c = smooth(path, 6);
    let last = c.len() - 1;
    let radius = |k: usize| {
        let t = k as f64 / last as f64 * (rs.len() - 1) as f64;
        let i = (t as usize).min(rs.len() - 2);
        rs[i] + (rs[i + 1] - rs[i]) * (t - i as f64)
    };
    let mut out = vec![chain(&c, &(0..=last).map(radius).collect::<Vec<f64>>(), cfg.seg(28))];
    let side = v(0.0, 1.0, 0.0);
    for i in 0..n {
        let a0 = 2.0 * PI * (i as f64 + rng.uniform(-0.12, 0.12)) / n as f64;
        let line: Vec<V3> = (0..=last)
            .step_by(2)
            .map(|k| {
                let t = (c[(k + 1).min(last)] - c[k.max(1) - 1]).unit();
                let (s, co) = (a0 + 2.0 * PI * turns * k as f64 / last as f64).sin_cos();
                c[k] + (side * co + side.cross(t).unit() * s) * (radius(k) + 0.15 * r)
            })
            .collect();
        out.push(bramble(cfg, &line, r * rng.uniform(0.9, 1.1), rng, every));
    }
    union(&out)
}

/// Post at an end [x, y, ang] of a wall, from the plate up: a stump of woven briars that ends flush with the end face.
pub fn thorn_post(cfg: &Cfg, end: [f64; 3], rng: &mut Rng) -> Manifold {
    let (l, d) = (POST_L, POST_D);
    let core = |g: f64, z0: f64, z1: f64| bx(-l + g, 0.0, -d + g, d - g, z0, z1);
    let mut out = vec![hull(&[core(-0.8, 0.0, 2.4), core(0.4, 8.0, POST)])];
    // round the three free sides, s from 0 to 1: front, inner end, back
    let round = |s: f64, z: f64| {
        let q = s * (2.0 * l + 2.0 * d);
        match q {
            q if q < l => v(-q, -d, z),
            q if q < l + 2.0 * d => v(-l, q - l - d, z),
            q => v(q - 2.0 * (l + d), d, z),
        }
    };
    for (i, z) in [-6.0, 1.0, 8.0, 15.0].into_iter().enumerate() {
        for back in [false, true] {
            let up = if back { 13.0 } else { 15.0 };
            let line: Vec<V3> = linspace(0.0, 1.0, 9).map(|s| round(if back { 1.0 - s } else { s }, z + up * s + if back { 2.5 } else { 0.0 })).collect();
            out.push(bramble(cfg, &line, if i % 2 == 0 { 1.5 } else { 1.25 }, rng, 5));
        }
    }
    // without the tips that the cut parts from their thorns
    let m = clean(&(&union(&out) ^ &bx(-l - 4.0, 0.0, -d - 4.0, d + 4.0, 0.0, POST)), 15.0);
    m.rotate(0.0, 0.0, end[2]).translate(end[0], end[1], 0.0)
}

/// Cutter of the joint at that end; the end face lies 0.2 mm inside the grid line.
pub fn thorn_socket(cfg: &Cfg, [x, y, ang]: [f64; 3]) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    let (s, c) = ang.to_radians().sin_cos();
    dogbone_socket(cfg, [x + 0.2 * c, y + 0.2 * s, ang], POST, depth, bar, r, reach)
}

/// The clip of the joint, laid across the post whose middle is at x.
pub fn thorn_clip(cfg: &Cfg, x: f64) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    dogbone_clip(cfg, x, 0.0, POST + 0.01, 90.0, depth, bar, r, reach)
}

/// Hoop of thorn from foot to foot, h high; `sway`: how far its crown stands off the line of its feet along Y.
#[allow(clippy::too_many_arguments)]
pub fn thorn_hoop(cfg: &Cfg, a: V3, b: V3, h: f64, sway: f64, r: f64, rng: &mut Rng, every: usize) -> Manifold {
    bramble(cfg, &hoop_points(a, b, h, sway), r, rng, every)
}

/// Points along that hoop.
pub fn hoop_points(a: V3, b: V3, h: f64, sway: f64) -> Vec<V3> {
    [0.0, 0.03, 0.1, 0.24, 0.5, 0.76, 0.9, 0.97, 1.0]
        .iter()
        .zip([0.0, 0.3, 0.6, 0.87, 1.0, 0.87, 0.6, 0.3, 0.0])
        .map(|(&t, z)| a.lerp(b, t) + v(0.0, sway * z, h * z))
        .collect()
}

/// Hoarfrost on a cane at p: needles that stand up and lean toward d.
pub fn rime(cfg: &Cfg, p: V3, d: V3, l: f64) -> Manifold {
    let (r0, r1) = (cfg.pick(0.6, 0.75), cfg.pick(0.35, 0.5));
    let side = d.cross(UP).unit();
    let needles = [(0.0, 1.0), (0.55, 0.72), (-0.55, 0.78)].map(|(s, q)| chain(&[p, p + (UP + d.unit() * 0.45 + side * s).unit() * (q * l)], &[r0, r1], cfg.seg(10)));
    union(&needles)
}

/// Where a line through the wood ends: along Y at the place (a, b) = (x, z) or along Z at (x, y), toward `side`. The brambles are
/// wound at random, so what lies on them has to look for their surface. `None` where the line meets nothing.
pub fn surface(wood: &Manifold, [a, b]: [f64; 2], upright: bool, side: f64) -> Option<f64> {
    let line = if upright { cyl(a, b, 0.0, 0.3, 80.0, 8) } else { cyl_y(a, b, 0.3, -20.0, 20.0, 8) };
    let hit = wood ^ &line;
    if hit.is_empty() {
        return None;
    }
    let (b, axis) = (bounds(&hit), if upright { 2 } else { 1 });
    Some(if side > 0.0 { b[axis + 3] } else { b[axis] })
}

/// Rime with needles of the length l on the back (+Y) of the wood at p; the y of p counts only where there is no wood.
pub fn rime_behind(cfg: &Cfg, wood: &Manifold, p: V3, l: f64) -> Manifold {
    let V3([x, y, z]) = p;
    // where the wood leans out over its foot, the needles have to pass in front of that
    let y = [(z, 0.0), (z + 2.5, 0.8)].iter().filter_map(|&(z, off)| Some(surface(wood, [x, z], false, 1.0)? - off)).reduce(f64::max).map_or(y, |b| b - 0.3);
    rime(cfg, v(x, y, z), v(0.0, 1.0, 0.0), l)
}

/// Snow [rx, ry, h] on top of the wood at p; the z of p counts only where there is no wood.
pub fn snow_on(cfg: &Cfg, wood: &Manifold, p: V3, [rx, ry, h]: [f64; 3]) -> Manifold {
    let V3([x, y, z]) = p;
    let z = surface(wood, [x, y], true, 1.0).map_or(z, |t| t - 0.5);
    snow_cap(cfg, x, y, z, rx, ry, h)
}

/// What grows or lies on the wood can be seen and holds: no piece of it is wholly inside the wood or beside it. Names the others.
#[cfg(test)]
pub fn hidden_or_loose(under: &Manifold, on: &[Manifold]) -> Vec<String> {
    let sunk = |m: &Manifold| (m ^ under).volume() / m.volume();
    on.iter().enumerate().map(|(i, m)| (i, sunk(m), bounds(m))).filter(|&(_, s, _)| !(s > 0.005 && s < 0.75)).map(|(i, s, b)| format!("{i}: {s:.3} {b:.1?}")).collect()
}

/// Leaf and thorns: leaves of the length l along a line of points, turned to the front.
pub fn briar_leaves(cfg: &Cfg, line: &[V3], out: V3, l: f64, every: usize, rng: &mut Rng) -> Manifold {
    let mut m = Vec::new();
    for (i, k) in (1..line.len() - 1).step_by(every).enumerate() {
        let t = (line[k + 1] - line[k - 1]).unit();
        let s = out.cross(t).unit() * if i % 2 == 0 { 1.0 } else { -1.0 };
        let d = (s + UP * 0.6).unit();
        let g = l * rng.uniform(0.9, 1.15);
        m.push(leaf(cfg, line[k] + out.unit() * 0.7 + d * (0.3 * g), out + UP * 0.35, d, g, 0.66 * g));
    }
    union(&m)
}

/// Ground of a thorn wall or gate, nx x ny squares: moss on the summer side, drifts of snow along the winter side (+Y) in the
/// range `drifts` [[x, y, rx, ry], ...].
pub fn two_seasons(cfg: &Cfg, nx: f64, ny: f64, keep: &[[f64; 3]], drifts: &[[f64; 4]], daisies: usize, rng: &mut Rng) -> Manifold {
    let mut out = vec![meadow(cfg, nx, ny, rng, keep, &[], daisies)];
    out.extend(drifts.iter().map(|&[x, y, a, b]| crate::kits::arctic_village::snow_cap(cfg, x, y, GROUND, a, b, 1.5)));
    union(&out)
}

/// Knight in armor, caught upright with one hand stretched out above his head and his sword in the ground. He stands on z = 0 of
/// l and faces -Y; 25.6 high without the plume.
pub fn knight(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let fat = |r: f64| cfg.pick(r, r.max(0.5));
    // belt of a given half width and half depth
    let belt = |z: f64, a: f64, b: f64, r: f64| {
        let p: Vec<[f64; 3]> = (0..=16).map(|k| (2.0 * PI * k as f64 / 16.0).sin_cos()).map(|(s, c)| [a * c, b * s, z]).collect();
        l.tube(&p, &[r])
    };
    let mut o = vec![
        add(l.ell([0.0, 0.0, 12.6], [3.4, 2.5, 2.2]), 0.2),
        add(l.cone([0.0, 0.0, 12.6], [0.0, 0.0, 15.6], 2.7, 2.3), 0.4),
        add(l.ell([0.0, -0.2, 17.2], [3.3, 2.5, 3.1]), 0.5),
        add(l.tube(&[[0.0, -2.35, 14.8], [0.0, -2.85, 17.0], [0.0, -2.3, 19.4]], &[fat(0.35)]), 0.4), // keel of the breastplate
        add(belt(11.4, 3.3, 2.45, fat(0.4)), 0.1),
        add(belt(12.8, 3.45, 2.55, fat(0.4)), 0.1),
        add(belt(14.4, 2.75, 2.2, fat(0.45)), 0.1),
        add(l.cone([0.0, 0.0, 19.4], [0.0, -0.1, 21.4], 1.9, 1.5), 0.3),
        // helmet with a pointed visor, its slit and the comb
        add(l.ell([0.0, 0.0, 23.0], [1.95, 2.15, 2.4]), 0.15),
        add(l.cone([0.0, -1.1, 22.7], [0.0, -2.8, 22.2], 1.5, 0.65), 0.25),
        sub(l.cuboid([0.0, -2.3, 23.75], [1.45, 0.8, cfg.pick(0.24, 0.4)], 0.1), 0.05),
        add(l.tube(&[[0.0, -1.5, 24.7], [0.0, 0.0, 25.4], [0.0, 1.9, 24.0]], &[fat(0.35)]), 0.2),
        // the plume droops
        add(l.tube(&[[0.0, 0.9, 25.0], [0.5, 2.0, 26.6], [1.3, 3.2, 25.8], [1.9, 3.8, 23.6]], &[0.7, 1.0, 1.0, 0.7]), 0.2),
    ];
    if !cfg.fdm {
        for (x, z) in [(-0.8, 22.0), (0.8, 22.0), (-0.55, 21.3), (0.55, 21.3)] {
            o.push(sub(l.sphere([x, -2.25, z], 0.24), 0.04));
        }
    }
    for s in [-1.0, 1.0] {
        o.extend([
            add(l.ell([2.0 * s, -0.8, 0.75], [1.15, 2.1, 0.95]), 0.15),
            add(l.cone([2.0 * s, 0.1, 0.8], [1.9 * s, -0.1, 6.4], 1.05, 1.35), 0.2),
            add(l.ell([1.9 * s, -0.4, 7.0], [1.45, 1.5, 1.25]), 0.1), // knee with its fan
            add(l.ell([3.2 * s, -0.1, 7.0], [0.55, 1.1, 1.1]), 0.15),
            add(l.cone([1.85 * s, -0.1, 7.2], [1.6 * s, 0.0, 12.0], 1.45, 1.85), 0.15),
            add(l.ell([3.7 * s, 0.0, 19.0], [1.75, 1.9, 1.5]), 0.12),
            add(l.ell([4.2 * s, 0.0, 17.9], [1.45, 1.65, 1.1]), 0.05),
            sub(l.tube(&[[1.0 * s, -1.9, 9.4], [2.6 * s, -1.9, 9.4]], &[cfg.pick(0.2, 0.35)]), 0.05),
        ]);
    }
    // one hand reaches for the light
    let hand = [-6.6, -1.2, 26.2];
    o.extend([
        add(l.cone([-4.0, 0.0, 18.8], [-6.9, -0.5, 20.8], 1.15, 1.1), 0.2),
        add(l.sphere([-6.9, -0.5, 20.9], 1.35), 0.1),
        add(l.cone([-6.9, -0.5, 20.9], [-6.65, -1.1, 25.0], 1.05, 0.9), 0.15),
        add(l.cone([-6.7, -0.95, 23.8], hand, 0.95, 1.25), 0.1),
    ]);
    for (dx, dz) in [(-1.5, 1.5), (-0.55, 2.2), (0.5, 2.1), (1.5, 1.2)] {
        o.push(add(l.cone(hand, [hand[0] + dx, hand[1] - 0.5, hand[2] + dz], fat(0.5), fat(0.4)), 0.12));
    }
    // the other holds the sword that is stuck in the ground
    let (x, y) = (5.7, -2.6);
    o.extend([
        add(l.cone([4.1, 0.0, 18.4], [5.9, 0.3, 14.6], 1.15, 1.1), 0.2),
        add(l.sphere([5.9, 0.3, 14.5], 1.35), 0.1),
        add(l.cone([5.9, 0.3, 14.5], [x, y + 0.3, 12.2], 1.0, 0.95), 0.15),
        add(l.sphere([x, y, 12.0], 1.2), 0.12),
        add(l.cuboid([x, y, 5.0], [0.95, cfg.pick(0.4, 0.55), 5.4], 0.15), 0.05),
        add(l.cone([x - 2.3, y, 10.5], [x + 2.3, y, 10.5], 0.55, 0.55), 0.1),
        add(l.cone([x, y, 10.0], [x, y, 14.2], 0.55, 0.55), 0.05),
        add(l.sphere([x, y, 14.5], 0.85), 0.1),
    ]);
    o
}

/// Berry or bud that closes the end of a cane.
pub fn hip(cfg: &Cfg, p: V3, r: f64) -> Manifold {
    union(&[ball(cfg, p[0], p[1], p[2], r, [1.0, 1.0, 1.2], 16), chain(&[p, p + UP * (1.7 * r)], &[0.5 * r, cfg.pick(0.35, 0.5)], cfg.seg(10))])
}

/// Frame at p, turned by `yaw` degrees and scaled by s.
pub fn at(p: V3, yaw: f64, s: f64) -> Local {
    Local(p, rot(0.0, 0.0, yaw), s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::underdark::rock;
    use crate::kits::village::{bounds, diff};

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1599);
            let o = v(0.0, 0.0, 0.0);
            let end = [12.5, 0.0, 0.0];
            let trunk = [o, v(1.0, 0.0, 10.0), v(-3.0, 0.0, 22.0)];
            let parts = [
                ("post", diff(&thorn_post(cfg, end, rng), &[thorn_socket(cfg, end)]), [-1.2, -8.8, 0.0], [12.5, 8.8, POST]),
                ("wound", wound(cfg, &trunk, &[4.0, 3.0], 4, 1.0, 1.2, rng, 6), [-9.5, -8.0, -5.5], [9.0, 8.0, 27.5]),
                ("hoop", thorn_hoop(cfg, o, v(16.0, 0.0, 0.0), 20.0, 2.0, 1.2, rng, 5), [-3.8, -3.6, -1.5], [19.8, 6.0, 24.6]),
                ("rime", rime(cfg, o, v(0.0, 1.0, 0.0), 3.0), [-2.2, -0.8, -0.8], [2.2, 2.0, 3.4]),
                ("hip", hip(cfg, o, 1.2), [-1.3, -1.3, -1.5], [1.3, 1.3, 2.7]),
                ("knight", rock(cfg, &knight(cfg, &at(o, 0.0, 1.0)), 0.16), [-9.0, -4.0, -0.6], [8.8, 5.2, 29.2]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:?}");
            }
        }
    }

    /// The socket leaves 1.4 mm of the post on every side, and the clip bridges two of them.
    #[test]
    fn the_joint_fits_the_post() {
        let [_, bar, r, reach] = JOINT;
        let clear = 0.4;
        assert!(POST_D - 0.4 - r - clear >= 1.4 - 1e-9 && POST_L + 0.2 - 0.4 - reach - r - clear >= 1.4);
        assert!(r > bar / 2.0 + 2.0 * clear, "the head holds behind the bar");
    }
}
