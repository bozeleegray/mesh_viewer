//! Scenery round the dragons of `great_dragon` that live on mountains and in the ice: hoards of coins, burnt beams, fallen
//! masonry, plates of lava or ice, snow, firs, icicles and banks of cloud. All sizes are in the units of the dragon, before it is
//! enlarged; what lies in sand and on beaches is in `dragon_lairs`.
use crate::bases::stones;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::dragon_lairs::cover;
use crate::kits::folk::{curve, hoop, tongue};
use crate::kits::great_dragon::up;
use crate::kits::place::{frame, Disc, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// Coin of radius r lying on a surface with the normal n: a disc with a raised rim.
pub fn coin(cfg: &Cfg, c: V3, n: V3, r: f64) -> [Op; 2] {
    let n = n.unit();
    let t = cfg.r_feature(0.3);
    [add(Disc { a: c - n * t, b: c + n * (0.6 * t), ra: r, rb: r, ease: 0.06 }, 0.04), add(hoop(c + n * (0.6 * t), n, 0.8 * r, 0.2), 0.03)]
}

/// Heap of n coins about (x, y): e holds its half axes and its height.
pub fn hoard(cfg: &Cfg, x: f64, y: f64, e: [f64; 3], n: usize, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let c = up(x, y, 0.0);
    let mut o = vec![add(Ellipsoid(c, V3(e), M3::ID), 0.3)];
    for i in 0..n {
        // even over the heap, then shaken
        let t = (i as f64 + 0.5) / n as f64;
        let a = 2.4 * i as f64 + rng.uniform(-0.3, 0.3);
        let q = t.sqrt();
        let d = v(q * a.cos(), q * a.sin(), (1.0 - 0.94 * t).sqrt());
        let slope = v(d[0] / e[0], d[1] / e[1], d[2] / e[2]).unit();
        let shake = v(rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), 0.0);
        o.extend(coin(cfg, c + d.zip(V3(e), |a, b| a * b) + slope * 0.1, slope + shake, rng.uniform(0.72, 0.9)));
    }
    o
}

/// Goblet, 3.4 units high; its foot at the origin.
pub fn goblet(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.r_haft(0.4);
    vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.4], 1.0, 0.85, 0.1), 0.05),
        add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 1.8], r / l.s, r / l.s), 0.2),
        add(l.sphere([0.0, 0.0, 1.05], 0.58), 0.1),
        add(l.ell([0.0, 0.0, 2.3], [1.05, 1.05, 0.9]), 0.12),
        add(l.disc([0.0, 0.0, 2.3], [0.0, 0.0, 3.4], 1.02, 1.12, 0.08), 0.05),
        sub(l.ell([0.0, 0.0, 3.5], [0.72, 0.72, 1.1]), 0.05),
    ]
}

/// Crown with six points, a ball on each; the middle of its band at the origin.
pub fn crown(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let (r, t) = (1.7, cfg.r_feature(0.36));
    let axis = l.dir(0.0, 0.0, 1.0);
    let mut o = vec![add(hoop(l.c, axis, r * l.s, t), 0.05), add(hoop(l.p(0.0, 0.0, 0.55), axis, r * l.s, t), 0.05)];
    for i in 0..6 {
        let (s, c) = (TAU * i as f64 / 6.0).sin_cos();
        let at = |k: f64, z: f64| [k * r * c, k * r * s, z];
        o.push(add(l.cone(at(1.0, 0.4), at(1.12, 2.0), 0.6, t / l.s), 0.08));
        o.push(add(l.sphere(at(1.12, 2.15), 0.42), 0.06));
        o.push(add(l.sphere(at(1.16, 0.3), 0.34), 0.05));
    }
    o
}

/// Round shield about c, its face along n: rim, boss and four rivets, with a cleft from a blow.
pub fn round_shield(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let n = n.unit();
    let m = frame(n, UP);
    let t = cfg.r_feature(0.36);
    let mut o = vec![add(Disc { a: c - n * t, b: c + n * t, ra: r, rb: r, ease: 0.08 }, 0.05), add(hoop(c + n * t, n, r - 0.25, 0.32), 0.05)];
    o.push(add(Ellipsoid(c + n * t, v(0.3 * r, 0.3 * r, 0.75), m), 0.08));
    for i in 0..4 {
        let (s, k) = (TAU * (i as f64 + 0.5) / 4.0).sin_cos();
        o.push(add(Sphere(c + n * (t + 0.05) + m * v(k, s, 0.0) * (0.6 * r), 0.3), 0.04));
    }
    o.push(sub(Cuboid(c + m * v(0.9 * r, 0.25 * r, 0.0), v(0.42 * r, 0.2, 1.2), 0.05, m * rot(0.0, 0.0, 16.0)), 0.04));
    o
}

/// Squared timber from a to b, half as thick as `w`, charred: its faces are split into scales.
pub fn burnt_beam(a: V3, b: V3, w: f64) -> Op {
    let m = frame(b - a, UP);
    let len = (b - a).len();
    let e = m.extent(v(w, w, 0.5 * len)) + V3::splat(0.3);
    let mid = a.lerp(b, 0.5);
    let f = move |p: V3| {
        let q = m.inv(p - a);
        // cracks across and along the grain
        let row = (q[2] / 1.5).floor();
        let across = (q[2] / 1.5 - row - 0.5).abs();
        let side = if q[0].abs() > q[1].abs() { q[1] } else { q[0] } + 0.3 * (2.3 * row).sin();
        let crack = (1.0 - (0.5 - across) * 1.5 / 0.24).max(1.0 - side.abs() / 0.22).clamp(0.0, 1.0);
        // burnt thinner toward b
        let r = w * (1.0 - 0.28 * (q[2] / len).clamp(0.0, 1.0).powi(2)) - 0.2 * crack;
        let ragged = 0.35 * (3.1 * q[0]).sin() + 0.3 * (2.7 * q[1]).cos();
        (0.8 * (q[0].abs().max(q[1].abs()) - r)).max(0.7 * (q[2] - len + 0.4 + ragged)).max(-q[2])
    };
    add(Func(f, mid - e, mid + e), 0.05)
}

/// Three flames, the middle one h high, that lean along `lean`.
pub fn fire(cfg: &Cfg, c: V3, lean: V3, h: f64) -> Vec<Op> {
    [(0.0, 0.0, 1.0, 0.8), (-0.75, 0.25, 0.66, 0.62), (0.7, -0.2, 0.76, 0.62)].map(|(x, y, k, r)| tongue(cfg, c + v(x, y, 0.0), lean, k * h, r)).into()
}

/// Piece of a wall of squared stone, upright in the ground about (x, y): half axes e, level at the height `top`, crumbling at the back.
pub fn masonry(x: f64, y: f64, e: [f64; 2], top: f64) -> Op {
    let (high, long) = (1.4, 2.3);
    let f = move |p: V3| {
        let q = p - up(x, y, 0.0);
        let course = ((q[2] + 0.2) / high).floor();
        let rise = (q[2] + 0.2) / high - course;
        // the joints of the face this point is nearest to
        let u = if q[0].abs() - e[0] > q[1].abs() - e[1] { q[1] } else { q[0] };
        let u = u / long + 0.5 * course.rem_euclid(2.0) + 0.25;
        let across = u - u.floor();
        let joint = (rise.min(1.0 - rise) * high).min(across.min(1.0 - across) * long);
        let stone = 0.09 * (12.9 * u.floor() + 7.7 * course).sin() - 0.28 * (1.0 - (joint / 0.3).min(1.0)).powi(2);
        let side = (q[0].abs() - e[0]).max(q[1].abs() - e[1]) - stone;
        let back = (0.55 * (q[1] - 0.2 * e[1])).max(0.0) * (0.65 + 0.35 * (2.3 * q[0]).sin());
        (0.85 * side).max(0.75 * (q[2] - top + back))
    };
    add(Func(f, up(x - e[0] - 0.4, y - e[1] - 0.4, -0.6), up(x + e[0] + 0.4, y + e[1] + 0.4, top + 0.2)), 0.05)
}

/// Plates with gaps between them over the whole base, `size` across: the crust of lava, or floes. scale: how much the dragon is
/// enlarged.
pub fn plates(scale: f64, size: f64, gap: f64, seed: u64) -> Op {
    let s = stones(size, seed, gap, 0.5);
    let rough = Noise3::new(1.4, seed + 1);
    cover(scale, 1.1, move |x, y| (0.22 + s(x, y) + 0.06 * rough.at(v(x, y, 0.0))).clamp(0.1, 1.0))
}

/// Snow over the whole base, blown into drifts.
pub fn snow(scale: f64, seed: u64) -> Op {
    let drift = Noise3::new(5.0, seed);
    let ripple = Noise3::new(1.7, seed + 1);
    cover(scale, 1.2, move |x, y| (0.55 + 0.38 * drift.at(v(x, 1.7 * y, 0.0)) + 0.09 * ripple.at(v(0.6 * x, 1.6 * y, 5.0))).clamp(0.15, 1.1))
}

/// Footprints of a person in boots along the points (x, y), to be cut into snow.
pub fn footprints(p: &[[f64; 2]], stride: f64) -> Vec<Op> {
    let mut o = Vec::new();
    let mut left = false;
    for w in p.windows(2) {
        let (a, b) = (up(w[0][0], w[0][1], 0.0), up(w[1][0], w[1][1], 0.0));
        let d = (b - a).unit();
        let side = d.cross(UP);
        let n = ((b - a).len() / stride).max(1.0) as usize;
        for i in 0..n {
            let c = a.lerp(b, (i as f64 + 0.5) / n as f64) + side * if left { -0.62 } else { 0.62 };
            left = !left;
            let m = M3([side, -d, UP]);
            o.push(sub(Ellipsoid(c + d * 0.25 + UP * 0.75, v(0.48, 0.72, 0.6), m), 0.06));
            o.push(sub(Ellipsoid(c - d * 0.62 + UP * 0.75, v(0.4, 0.44, 0.55), m), 0.06));
        }
    }
    o
}

/// Fir of height h: tiers of drooping boughs, on request with snow on them. Its top leans by `lean`.
pub fn fir(cfg: &Cfg, root: V3, h: f64, lean: V3, snowy: bool, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let at = |t: f64| root + UP * (h * t) + lean * (t * t);
    let mut o = vec![add(curve(&[at(0.0) - UP * 0.5, at(0.35), at(0.7), at(1.0)], &[0.13 * h.sqrt() + 0.4, 0.6, 0.5, cfg.r_haft(0.36)]), 0.1)];
    let tiers = (h / 1.9).round().max(3.0) as usize;
    for i in 0..tiers {
        let t = i as f64 / tiers as f64;
        let (z, r) = (0.2 + 0.68 * t, 0.29 * h * (1.0 - 0.78 * t));
        let c = at(z);
        // the solid heart of the tier, then the boughs that stick out of it
        o.push(add(Disc { a: c - UP * 0.1, b: c + UP * (0.17 * h), ra: 0.72 * r, rb: 0.3, ease: 0.1 }, 0.15));
        let n = if r > 1.6 { 8 } else { 6 };
        for k in 0..n {
            let a = TAU * (k as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.12, 0.12);
            let d = v(a.cos(), a.sin(), 0.0);
            let e = c + d * (r * rng.uniform(0.92, 1.08)) - UP * (0.2 * r);
            let w = (0.3 * r).max(cfg.r_haft(0.45));
            o.push(add(Cone(c + d * (0.3 * r) + UP * (0.35 * r), e, w, cfg.r_haft(0.36)), 0.1));
            if snowy {
                let q = c + d * (0.62 * r) + UP * (0.12 * r + 0.3 * w);
                o.push(add(Ellipsoid(q, v(0.24 * r, 0.36 * r, 0.3).max(V3::splat(0.3)), frame(UP + d * 0.5, d)), 0.12));
            }
        }
    }
    o
}

/// Icicle of length len that hangs from c.
pub fn icicle(cfg: &Cfg, c: V3, len: f64, r: f64) -> [Op; 2] {
    let r = cfg.r_haft(r);
    let k = c - UP * (0.45 * len);
    [add(Cone(c + UP * 0.3, k, r, 0.72 * r), 0.15), add(Cone(k, c - UP * len, 0.72 * r, cfg.tip(0.14)), 0.05)]
}

/// Bank of cloud along the points: billows round a core of radius r, flat below the ground.
pub fn cloud(p: &[V3], r: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut o = vec![add(curve(p, &[0.5 * r, 0.9 * r, 0.8 * r, 0.45 * r]), 0.2)];
    let last = p.len() - 1;
    for (i, w) in p.windows(2).enumerate() {
        let n = ((w[1] - w[0]).len() / (0.62 * r)).ceil() as usize;
        for k in 0..n {
            let t = (k as f64 + 0.5) / n as f64;
            let c = w[0].lerp(w[1], t);
            // thinner toward the ends
            let along = (i as f64 + t) / last as f64;
            let s = r * (0.55 + 0.45 * (along * TAU * 0.5).sin());
            for _ in 0..2 {
                let a = rng.uniform(0.0, TAU);
                let d = v(0.7 * a.cos(), 0.7 * a.sin(), rng.uniform(0.1, 0.9));
                o.push(add(Sphere(c + d * (0.7 * s), s * rng.uniform(0.42, 0.66)), 0.1));
            }
        }
    }
    o
}
