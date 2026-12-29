//! Scenery round the dragons of `great_dragon`: sand and snow, clay and brass ware, carpets, fulgurites, what lies on a beach,
//! treasure, fluted columns, shields and ice. All
//! sizes are in the units of the dragon, before it is enlarged.
use crate::bases::base_dims;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::folk::{curve, hoop};
use crate::kits::great_dragon::up;
use crate::kits::place::{frame, Disc, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::TAU;

/// Ground or water over the whole base, `relief(x, y)` high (at most `max`) and level with the bevel at the edge.
/// scale: how much the dragon is enlarged.
pub fn cover(scale: f64, max: f64, relief: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> Op {
    let (_, h, top) = base_dims(50.0);
    let r_top = top / scale;
    let f = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let e = ((r_top - 0.1 - r) / 1.2).clamp(0.0, 1.0);
        (0.78 * (p[2] - h - relief(p[0], p[1]) * e * (2.0 - e))).max(r - r_top)
    };
    add(Func(f, v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + max)), 0.15)
}

/// Wind-rippled sand. `deg`: where the wind blows.
pub fn sand(scale: f64, deg: f64) -> Op {
    let (s, c) = deg.to_radians().sin_cos();
    cover(scale, 0.95, move |x, y| {
        let (a, b) = (x * c + y * s, y * c - x * s);
        let wave = (2.3 * a + 0.9 * (0.55 * b).sin() + 0.5 * (0.9 * b + 0.4 * a).sin()).sin();
        0.5 + 0.2 * wave + 0.12 * (0.31 * a - 0.44 * b).sin()
    })
}

/// Clay jar with two handles, 5 units high; its foot at the origin.
pub fn amphora(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.r_feature(0.34);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 2.1], [1.4, 1.4, 1.95]), 0.05),
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.7], 0.8, 0.7, 0.15), 0.15),
        add(l.disc([0.0, 0.0, 3.4], [0.0, 0.0, 4.7], 0.72, 0.62, 0.1), 0.3),
        add(hoop(l.p(0.0, 0.0, 4.75), l.dir(0.0, 0.0, 1.0), 0.72 * l.s, 0.3 * l.s), 0.08),
        add(hoop(l.p(0.0, 0.0, 2.6), l.dir(0.0, 0.0, 1.0), 1.33 * l.s, 0.24 * l.s), 0.08),
        sub(l.sphere([0.0, 0.0, 5.1], 0.55), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.6, 0.0, 4.4], [s * 1.5, 0.0, 4.3], [s * 1.15, 0.0, 3.1]], &[r]), 0.12));
    }
    o
}

/// Brass coffee pot with a beaked spout toward -Y and a pointed lid, 4.4 units high; its foot at the origin.
pub fn coffee_pot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.r_feature(0.34);
    vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.5], 1.15, 0.95, 0.12), 0.1),
        add(l.ell([0.0, 0.0, 1.25], [1.25, 1.25, 1.05]), 0.15),
        add(l.disc([0.0, 0.0, 1.9], [0.0, 0.0, 3.2], 0.72, 0.95, 0.1), 0.35),
        add(hoop(l.p(0.0, 0.0, 2.15), l.dir(0.0, 0.0, 1.0), 0.76 * l.s, 0.24 * l.s), 0.06),
        add(l.cone([0.0, 0.0, 3.2], [0.0, 0.0, 4.0], 0.85, 0.34), 0.1),
        add(l.sphere([0.0, 0.0, 4.3], 0.36), 0.08),
        // spout like a beak, handle behind
        add(l.tube(&[[0.0, -0.7, 2.0], [0.0, -1.5, 2.6], [0.0, -2.1, 3.4]], &[0.55 * l.s, 0.42 * l.s, r]), 0.15),
        add(l.tube(&[[0.0, 0.8, 3.0], [0.0, 1.9, 2.9], [0.0, 1.95, 1.7], [0.0, 1.1, 1.0]], &[r]), 0.12),
    ]
}

/// Small cup without a handle, open at the top.
pub fn cup(l: &Local) -> Vec<Op> {
    vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.95], 0.42, 0.72, 0.08), 0.06),
        sub(l.sphere([0.0, 0.0, 1.15], 0.5), 0.04),
    ]
}

/// Rolled-up carpet from a to b, tied with two cords; the roll shows at both ends.
pub fn carpet_roll(a: V3, b: V3, r: f64) -> Vec<Op> {
    let d = (b - a).unit();
    let mut o = vec![add(Disc { a, b, ra: r, rb: r, ease: 0.2 }, 0.06)];
    for t in [0.22, 0.78] {
        o.push(add(hoop(a.lerp(b, t), d, r, 0.3), 0.06));
    }
    for e in [a, b] {
        for k in [0.32, 0.68] {
            o.push(sub(hoop(e, d, k * r, 0.14), 0.04));
        }
    }
    o
}

/// Square cushion with a tassel at each corner, its middle pressed in. e: half its side.
pub fn cushion(l: &Local, e: f64) -> Vec<Op> {
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.7], [e, e, 0.75], 0.6), 0.1)];
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        o.push(add(l.sphere([0.98 * e * x, 0.98 * e * y, 0.6], 0.48), 0.15));
    }
    o.push(sub(l.ell([0.0, 0.0, 2.1], [0.75 * e, 0.75 * e, 0.95]), 0.3));
    o
}

/// Carpet lying flat, with a border, a row of lozenges and a fringe at both ends; e: half its length (x) and width (y).
pub fn carpet(cfg: &Cfg, l: &Local, e: [f64; 2]) -> Vec<Op> {
    let groove = |a: [f64; 2], b: [f64; 2]| sub(l.cone([a[0], a[1], 0.72], [b[0], b[1], 0.72], 0.24, 0.24), 0.05);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.2], [e[0], e[1], 0.45], 0.12), 0.05)];
    let n = (e[1] / 0.55) as usize;
    for i in 0..=n {
        let y = -e[1] + 0.35 + (2.0 * e[1] - 0.7) * i as f64 / n as f64;
        for s in [-1.0, 1.0] {
            let r = cfg.r_feature(0.3);
            o.push(add(l.tube(&[[s * (e[0] - 0.2), y, 0.35], [s * (e[0] + 0.8), y + 0.12 * (3.0 * y).sin(), 0.3]], &[r]), 0.08));
        }
    }
    let (x, y) = (e[0] - 0.75, e[1] - 0.75);
    for s in [-1.0, 1.0] {
        o.push(groove([-x, s * y], [x, s * y]));
        o.push(groove([s * x, -y], [s * x, y]));
    }
    let (w, q) = ((x - 0.5) / 3.0, y - 0.6);
    for i in 0..3 {
        let c = 2.0 * w * (i as f64 - 1.0);
        let p = [[c - w, 0.0], [c, q], [c + w, 0.0], [c, -q]];
        (0..4).for_each(|j| o.push(groove(p[j], p[(j + 1) % 4])));
        o.push(sub(l.sphere([c, 0.0, 0.85], 0.4), 0.05));
    }
    o
}

/// Glass that lightning left in the sand, laid bare by the wind: a knotted, branching tube.
pub fn fulgurite(cfg: &Cfg, root: V3, lean: V3, h: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let thin = cfg.r_haft(0.42);
    let n = (h / 1.5) as usize + 2;
    let (mut p, mut r) = (vec![root - UP * 0.4], vec![1.0]);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        let shake = v(rng.uniform(-0.45, 0.45), rng.uniform(-0.45, 0.45), 0.0);
        p.push(root + UP * (h * t) + lean * (t * t) + shake);
        // knots
        r.push((0.95 - 0.5 * t + if i % 2 == 0 { 0.16 } else { -0.06 }).max(thin));
    }
    let mut o = Vec::new();
    for i in (1..n).step_by(2) {
        let a = rng.uniform(0.0, TAU);
        let out = v(a.cos(), a.sin(), 0.0) * rng.uniform(1.3, 2.0);
        let q = [p[i], p[i] + out * 0.55 + UP * 0.6, p[i] + out + UP * 1.8];
        o.push(add(Tube::new(&q, &[0.8 * r[i], thin.max(0.55 * r[i]), thin], true), 0.2));
    }
    o.insert(0, add(Tube::new(&p, &r, true), 0.15));
    o
}

/// Starfish of radius r on a surface with the normal n.
pub fn starfish(cfg: &Cfg, c: V3, n: V3, r: f64, turn: f64) -> Vec<Op> {
    let m = frame(n, v(0.3, 1.0, 0.2));
    let mut o = vec![add(Ellipsoid(c, v(0.42 * r, 0.42 * r, 0.42), m), 0.1)];
    for i in 0..5 {
        let (s, k) = (turn + TAU * i as f64 / 5.0).sin_cos();
        let d = m * v(k, s, 0.0);
        o.push(add(Cone(c, c + d * r, 0.3 * r, cfg.r_haft(0.32)), 0.12));
        o.push(add(Sphere(c + d * (0.45 * r) + n * (0.22 * r), 0.26), 0.05));
    }
    o
}

/// Barnacle on a surface with the normal n: a blunt cone with a mouth.
pub fn barnacle(c: V3, n: V3, r: f64) -> [Op; 2] {
    let e = c + n * (0.85 * r);
    [add(Disc { a: c - n * 0.2, b: e, ra: r, rb: 0.62 * r, ease: 0.08 }, 0.08), sub(Sphere(e + n * (0.1 * r), 0.4 * r), 0.03)]
}

/// Surf that runs along the points (x, y) and breaks in foam.
pub fn surf(p: &[[f64; 2]], r: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let q: Vec<V3> = p.iter().map(|q| up(q[0], q[1], 0.25)).collect();
    let mut o = vec![add(curve(&q, &[0.45 * r, r, 0.85 * r, 0.45 * r]), 0.3)];
    for w in q.windows(2) {
        for _ in 0..3 {
            let c = w[0].lerp(w[1], rng.uniform(0.0, 1.0));
            let k = rng.uniform(0.38, 0.7) * r;
            o.push(add(Sphere(c + v(rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), 0.55 * r), k), 0.12));
        }
    }
    o
}

/// Cask from a to b with four hoops; r: radius of its ends.
pub fn cask(a: V3, b: V3, r: f64) -> Vec<Op> {
    let d = (b - a).unit();
    let mid = a.lerp(b, 0.5);
    let mut o = vec![
        add(Disc { a, b: mid, ra: r, rb: 1.22 * r, ease: 0.1 }, 0.0),
        add(Disc { a: mid, b, ra: 1.22 * r, rb: r, ease: 0.1 }, 0.1),
    ];
    for t in [0.07, 0.3, 0.7, 0.93] {
        o.push(add(hoop(a.lerp(b, t), d, r * (1.22 - 0.44 * (t - 0.5f64).abs()), 0.26), 0.05));
    }
    let m = frame(d, UP);
    for e in [a - d * 0.1, b + d * 0.1] {
        o.push(sub(Disc { a: e - d * 0.25, b: e + d * 0.25, ra: 0.8 * r, rb: 0.8 * r, ease: 0.05 }, 0.04));
        for x in [-0.3, 0.3] {
            let side = m.0[0] * (x * r);
            let end = m.0[1] * (0.7 * r);
            let into = d * if (e - mid).dot(d) > 0.0 { -0.35 } else { 0.35 };
            o.push(sub(Cone(e + into + side - end, e + into + side + end, 0.12, 0.12), 0.02));
        }
    }
    o
}

/// Spoked wheel, of a wagon or, with `handles`, of a ship. The frame's z is its axle.
pub fn wheel(cfg: &Cfg, l: &Local, r: f64, spokes: usize, handles: bool) -> Vec<Op> {
    let rr = cfg.r_haft(0.45);
    let mut o = vec![
        add(hoop(l.c, l.dir(0.0, 0.0, 1.0), r, 0.55), 0.05),
        add(l.disc([0.0, 0.0, -0.75], [0.0, 0.0, 0.75], 0.95, 0.95, 0.15), 0.1),
    ];
    for i in 0..spokes {
        let (s, c) = (TAU * i as f64 / spokes as f64 + 0.2).sin_cos();
        let e = if handles { r + 1.7 } else { r };
        o.push(add(Cone(l.c, l.p(e * c, e * s, 0.0), rr, rr), 0.1));
        if handles {
            o.push(add(l.sphere([(r + 1.3) * c, (r + 1.3) * s, 0.0], 0.58), 0.12));
        }
    }
    o
}

/// Arrow or javelin stuck at a, pointing out along d, the hide healed round its shaft; `vanes`: with feathers.
pub fn shaft(cfg: &Cfg, a: V3, d: V3, len: f64, vanes: bool) -> Vec<Op> {
    let d = d.unit();
    let r = cfg.r_haft(0.36);
    let e = a + d * len;
    let mut o = vec![add(Cone(a - d * 1.2, e, r, r), 0.1), add(hoop(a + d * 0.3, d, r + 0.2, 0.3), 0.15)];
    if vanes {
        let m = frame(d, UP);
        for t in [45.0, 135.0] {
            o.push(add(Cuboid(e - d * 0.9, v(0.95, cfg.pick(0.24, 0.38), 0.9), 0.1, m * rot(0.0, 0.0, t)), 0.05));
        }
    } else {
        // splintered
        o.push(add(Cone(e - d * 0.2, e + d * 0.9 + frame(d, UP).0[0] * 0.25, 0.8 * r, cfg.tip(0.16)), 0.05));
    }
    o
}

/// Snow in soft drifts.
pub fn snow(scale: f64, seed: u64) -> Op {
    let drift = Noise3::new(3.4, seed);
    cover(scale, 1.1, move |x, y| (0.55 + 0.4 * drift.at(v(x, 1.6 * y, 0.0))).clamp(0.1, 1.05))
}

/// Heap of n coins: a mound with the radii r round c, and coins lying all over it.
pub fn coins(c: V3, r: V3, n: usize, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut o = vec![add(Ellipsoid(c, r, M3::ID), 0.1)];
    for i in 0..n {
        // spread evenly over the upper half
        let z = 0.08 + 0.9 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64 + rng.uniform(-0.3, 0.3);
        let q = (1.0 - z * z).sqrt();
        let u = v(q * a.cos(), q * a.sin(), z);
        let p = c + u.zip(r, |a, b| a * b);
        let slope = u.zip(r, |a, b| a / b).unit();
        let lean = v(rng.uniform(-0.45, 0.45), rng.uniform(-0.45, 0.45), 0.0);
        let d = (slope + UP * 0.5 + lean).unit();
        o.push(add(Disc { a: p - d * 0.3, b: p + d * 0.26, ra: 0.78, rb: 0.78, ease: 0.06 }, 0.03));
    }
    o
}

/// Goblet with a knob on its stem, 3.4 units high; its foot at the origin.
pub fn goblet(l: &Local) -> Vec<Op> {
    vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.4], 1.0, 0.8, 0.1), 0.05),
        add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 1.8], 0.42, 0.4), 0.2),
        add(l.sphere([0.0, 0.0, 1.1], 0.58), 0.1),
        add(l.disc([0.0, 0.0, 1.7], [0.0, 0.0, 3.4], 0.7, 1.15, 0.1), 0.15),
        sub(l.ell([0.0, 0.0, 3.6], [0.8, 0.8, 1.2]), 0.05),
    ]
}

/// Crown with eight points, each with a pearl; r: its radius. It lies round the origin.
pub fn crown(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let t = cfg.r_haft(0.4);
    let mut o = Vec::new();
    for z in [0.0, 0.7] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), r * l.s, t), 0.1));
    }
    for i in 0..8 {
        let (s, c) = (TAU * i as f64 / 8.0).sin_cos();
        let h = if i % 2 == 0 { 2.2 } else { 1.7 };
        o.push(add(l.cone([r * c, r * s, 0.6], [1.1 * r * c, 1.1 * r * s, h], 0.42, 0.34), 0.1));
        o.push(add(l.sphere([1.1 * r * c, 1.1 * r * s, h + 0.15], 0.46), 0.05));
    }
    o
}

/// Six-sided spike of ice from c along d, `len` long and r thick, with a sharp end; `turn`: degrees round its axis.
pub fn ice_spike(cfg: &Cfg, c: V3, d: V3, len: f64, r: f64, turn: f64) -> Op {
    let d = d.unit();
    let m = frame(d, v(0.0, 1.0, 0.0)) * rot(0.0, 0.0, turn);
    let e = V3::splat(1.2 * r);
    let (tip, b) = (cfg.pick(0.18, 0.4), c + d * len);
    let f = move |p: V3| {
        let q = m.inv(p - c);
        let w = (r * (1.0 - 0.3 * q[2] / len)).min(tip + 0.42 * (len - q[2]));
        let (x, y) = (q[0].abs(), q[1].abs());
        (0.9 * (x.max(0.5 * x + 0.866 * y) - w)).max(q[2] - len).max(-q[2])
    };
    add(Func(f, c.min(b) - e, c.max(b) + e), 0.05)
}

/// Fluted drum of a column from a to b with n flutes.
pub fn fluted(a: V3, b: V3, r: f64, n: usize) -> Op {
    let (d, len) = ((b - a).unit(), (b - a).len());
    let m = frame(d, UP);
    let e = V3::splat(r + 0.1);
    let f = move |p: V3| {
        let q = m.inv(p - a);
        let u = 2.0 * ((q[1].atan2(q[0]) / TAU + 0.5) * n as f64).fract() - 1.0;
        let deep = (0.2 * r).min(0.45) * (1.0 - u * u);
        (0.8 * (q[0].hypot(q[1]) - r + deep)).max(q[2] - len).max(-q[2])
    };
    add(Func(f, a.min(b) - e, a.max(b) + e), 0.05)
}

/// Round shield with a rim, a boss and rivets; its face looks along z of the frame.
pub fn shield(l: &Local, r: f64) -> Vec<Op> {
    let axis = l.dir(0.0, 0.0, 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 0.35], r, r, 0.12), 0.05),
        add(hoop(l.p(0.0, 0.0, 0.2), axis, r - 0.1, 0.42), 0.05),
        add(l.ell([0.0, 0.0, 0.3], [0.75, 0.75, 0.65]), 0.08),
        add(hoop(l.p(0.0, 0.0, 0.35), axis, 0.95, 0.24), 0.05),
    ];
    for i in 0..8 {
        let (s, c) = (TAU * i as f64 / 8.0).sin_cos();
        o.push(add(l.sphere([0.68 * r * c, 0.68 * r * s, 0.35], 0.3), 0.04));
    }
    o
}
