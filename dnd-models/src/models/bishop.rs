//! Bishop (#1724), Medium, 25 mm base: an old bishop blesses the crowd from the altar step, two fingers raised, the crozier
//! planted beside him. He has to know the words by heart tonight: the cathedral's cat is asleep on the open book.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the altar step above the base top.
const STEP: f64 = 1.1;
/// Foot of the crozier, and the height of the hand on it.
const STAFF: [f64; 2] = [6.0, -1.9];
const HOLD: f64 = 13.2;
const SIDES: [f64; 2] = [-1.0, 1.0];

fn stand() -> Local {
    Local(at(0.9, 2.0, STEP), rot(0.0, 0.0, -5.0), 1.0)
}

/// 1 inside a band of half width w round 0, 0 outside, with a soft edge of 0.12.
fn within(x: f64, w: f64) -> f64 {
    ((w - x.abs()) / 0.12 + 0.5).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------- the floor
/// Marble tiles laid cornerwise, every other one with a sunk ring and a raised lozenge.
fn tiles(x: f64, y: f64) -> f64 {
    const W: f64 = 3.6;
    let (a, b) = ((x + y) * 0.5f64.sqrt() + 0.9, (y - x) * 0.5f64.sqrt() + 0.4);
    let (i, j) = ((a / W).floor(), (b / W).floor());
    let (p, q) = (modulo(a, W) - W / 2.0, modulo(b, W) - W / 2.0);
    let joint = (W / 2.0 - p.abs().max(q.abs())).min(0.3) / 0.3;
    let inlay = if modulo(i + j, 2.0) < 0.5 {
        0.16 * within(p.abs() + q.abs(), 0.75) - 0.16 * within(p.hypot(q) - 1.15, 0.2)
    } else {
        0.0
    };
    0.38 * joint + 0.03 * (i * 3.1 + j * 1.7).sin() + inlay
}

/// Round altar step with a molded edge.
fn step() -> Vec<Op> {
    let c = |z: f64| at(0.9, 2.2, z);
    let vein = Noise2::new(2.2, 1724);
    let top = move |p: V3| {
        let r = (p[0] - 0.9).hypot(p[1] - 2.2);
        let line = 0.1 * (1.0 - vein.at(p[0], p[1]).abs() / 0.07).clamp(0.0, 1.0);
        smax(r - 6.2, (p[2] - H - STEP + line) * 0.9, 0.18)
    };
    vec![
        add(Func(top, at(-5.5, -4.2, -0.5), at(7.3, 8.6, STEP + 0.2)), 0.0),
        sub(Ring(c(STEP * 0.52), UP, 6.3, 0.2), 0.06),
    ]
}

// ---------------------------------------------------------------- props
/// Tall turned candlestick on three feet, wax run down a thick candle.
fn candlestick(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.3, 7.0, 0.3), M3::ID, 0.94);
    let r = cfg.r_haft(0.52);
    let mut o = vec![add(l.cone([0.0, 0.0, 1.0], [0.0, 0.0, 10.2], r + 0.1, r), 0.1)];
    for a in round(3, 0.4) {
        let (s, c) = a.sin_cos();
        o.push(add(l.tube(&[[0.0, 0.0, 2.3], [0.9 * c, 0.9 * s, 1.7], [1.5 * c, 1.5 * s, 0.6]], &[0.75, 0.55, 0.55]), 0.2));
        o.push(add(l.sphere([1.65 * c, 1.65 * s, 0.35], 0.68), 0.1));
    }
    for (z, q, t) in [(2.7, 1.0, 0.5), (4.0, 0.8, 0.95), (5.3, 0.95, 0.35), (7.3, 1.05, 0.7), (9.0, 0.85, 0.4)] {
        o.push(add(l.ell([0.0, 0.0, z], [q, q, t]), 0.1));
    }
    if !cfg.fdm {
        for a in round(8, 0.0) {
            let (s, c) = a.sin_cos();
            o.push(sub(l.tube(&[[0.95 * c, 0.95 * s, 6.75], [1.15 * c, 1.15 * s, 7.3], [0.95 * c, 0.95 * s, 7.85]], &[0.11]), 0.06)); // gadroons
        }
    }
    o.push(add(l.cone([0.0, 0.0, 9.3], [0.0, 0.0, 10.3], 0.5, 1.4), 0.15));
    o.push(add(Disc(l.p(0.0, 0.0, 10.1), l.p(0.0, 0.0, cfg.pick(10.8, 11.25)), 1.8, 0.2), 0.05));
    o.push(add(Disc(l.p(0.0, 0.0, 10.5), l.p(0.0, 0.0, 14.6), 1.05, 0.25), 0.15));
    o.push(sub(l.ell([0.0, 0.0, 14.75], [0.7, 0.7, 0.35]), 0.1));
    let w = cfg.pick(0.28, 0.5);
    for (i, a) in round(cfg.choose(7, 5), 0.3).enumerate() {
        let (s, c) = a.sin_cos();
        let z = [11.6, 13.0, 12.2, 13.4, 11.3, 12.7, 13.2][i];
        o.push(add(l.tube(&[[0.9 * c, 0.9 * s, 14.5], [1.1 * c, 1.1 * s, 14.1], [1.12 * c, 1.12 * s, z]], &[w, w, w * 1.25]), 0.08));
    }
    o.push(tongue(cfg, l.p(0.0, 0.0, 14.7), v(0.35, 0.1, 0.0), 2.7, cfg.pick(0.62, 0.7)));
    o
}

/// Censer set down on the tiles, its chains thrown over beside it, incense curling out of the lid.
fn censer(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.3, -7.4, 0.3), rot(0.0, 0.0, 20.0), 1.0);
    let mut o = vec![
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, 0.7], 1.15, 0.6), 0.1),
        add(l.ell([0.0, 0.0, 1.6], [1.55, 1.55, 1.1]), 0.15),
        add(hoop(l.p(0.0, 0.0, 1.95), UP, 1.45, cfg.pick(0.3, 0.38)), 0.05),
        add(l.ell([0.0, 0.0, 2.3], [1.35, 1.35, 1.35]), 0.08),
        add(l.sphere([0.0, 0.0, 3.65], 0.5), 0.15),
    ];
    for a in round(6, 0.3) {
        // smoke holes
        let (s, c) = a.sin_cos();
        o.push(sub(l.ell([1.25 * c, 1.25 * s, 2.75], [0.26, 0.26, 0.36]), 0.06));
    }
    let r = cfg.pick(0.31, 0.45);
    for (k, s) in [(0.0, -1.0), (1.0, 1.0)] {
        let p = spline(&[l.p(1.4 * s, -0.3, 2.0), l.p(1.9 * s, -0.7, 1.0), l.p(1.5 * s + 0.4, -1.75, 0.3), l.p(2.5 + 0.2 * k, -0.9 + 0.7 * k, 0.35)], 7);
        let n = p.len();
        let rs: Vec<f64> = (0..n).map(|i| r * if i % 2 == 0 { 1.18 } else { 0.95 }).collect();
        o.push(add(Tube::new(&p, &rs, true), 0.04));
    }
    o.push(add(l.tube(&[[0.0, 0.0, 3.8], [0.45, 0.1, 4.9], [-0.35, -0.1, 6.2], [0.35, 0.0, 7.5], [0.1, 0.1, 8.5]], &[cfg.pick(0.55, 0.62), cfg.pick(0.62, 0.7), 0.55, cfg.pick(0.36, 0.5)]), 0.15));
    o.push(add(l.tube(&[[0.35, 0.0, 5.0], [0.95, 0.2, 5.8], [1.2, 0.1, 6.7], [0.8, 0.0, 7.2]], &[0.45, 0.42, cfg.pick(0.33, 0.5)]), 0.2));
    o
}

/// Kneeling cushion with the missal open on it, and the cat asleep on the missal.
fn cat_on_book(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.3, -4.8, 0.2), rot(0.0, 0.0, -24.0), 1.0);
    let (lo, hi) = (l.p(0.0, 0.0, 0.9) - V3::splat(4.0), l.p(0.0, 0.0, 0.9) + V3::splat(4.0));
    let cushion = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (x, y) = (q[0].abs() / 3.2, q[1].abs() / 2.6);
        let full = (1.0 - x * x).max(0.0) * (1.0 - y * y).max(0.0);
        let half = 0.25 + 1.25 * full.powf(0.4);
        // the sides pinched between the corners
        let side = (q[0].abs() - 3.2 + 0.35 * (1.0 - y * y)).max(q[1].abs() - 2.6 + 0.35 * (1.0 - x * x));
        smax((q[2] - 0.9).abs() - half, side, 0.3) * 0.6
    };
    let mut o = vec![add(Func(cushion, lo, hi), 0.05)];
    for x in SIDES {
        for y in SIDES {
            let c = l.p(3.15 * x, 2.55 * y, 0.9);
            o.push(add(Sphere(c, 0.52), 0.1));
            o.push(add(Cone(c, l.p(3.35 * x, 2.75 * y, 0.05), 0.36, 0.55), 0.05)); // tassel
        }
    }
    // book: boards, then the two halves of the pages
    let pages = move |p: V3| {
        let q = l.r.inv(p - l.c) - v(0.0, 0.0, 2.55);
        let x = q[0].abs();
        let top = 0.34 + 0.42 * (x / 0.75).min(1.0).powf(0.6) - 0.32 * (x / 2.5).powi(2);
        let lines = if writing(q) { 0.07 } else { 0.0 };
        smax((q[2] - top + lines) * 0.8, (x - 2.35).max(q[1].abs() - 1.75).max(-0.25 - q[2]), 0.05)
    };
    o.push(add(l.cuboid([0.0, 0.0, 2.3], [2.6, 1.98, 0.27], 0.1), 0.05));
    o.push(add(Func(pages, lo, hi), 0.02));
    o.push(add(l.tube(&[[0.3, -1.5, 2.9], [0.45, -2.05, 2.65], [0.5, -2.45, 1.7], [0.75, -2.65, 0.9]], &[cfg.pick(0.3, 0.45)]), 0.04)); // ribbon

    // the cat, curled up nose to tail
    let c = Local(l.p(0.2, 0.45, 3.1), l.r * rot(0.0, 0.0, 10.0), 0.84);
    let ring = |a: f64, r: f64, z: f64| { let (s, k) = a.to_radians().sin_cos(); [r * k, r * s * 0.88, z] };
    let body: Vec<V3> = linspace(-20.0, 250.0, 15).map(|a| { let q = ring(a, 1.12, 0.72); c.p(q[0], q[1], q[2]) }).collect();
    let rr: Vec<f64> = linspace(0.0, 1.0, 15).map(|t| c.s * interp(t, &[(0.0, 0.62), (0.25, 0.86), (0.5, 0.9), (0.8, 1.05), (1.0, 0.95)])).collect();
    o.push(add(Tube::new(&body, &rr, true), 0.12));
    o.push(add(c.ell([0.0, 0.1, 0.4], [1.2, 1.0, 0.8]), 0.3));
    // head on its paws, toward the front
    let hd = Local(c.p(0.75, -1.3, 0.85), c.r * rot(12.0, 14.0, 24.0), 0.8);
    o.push(add(hd.ell([0.0, 0.0, 0.1], [0.88, 0.8, 0.72]), 0.1));
    o.push(add(hd.ell([0.0, -0.66, -0.14], [0.45, 0.36, 0.32]), 0.12));
    for s in SIDES {
        o.push(add(hd.cone([s * 0.5, 0.1, 0.5], [s * 0.68, 0.12, 1.22], cfg.pick(0.4, 0.55), cfg.pick(0.2, 0.42)), 0.06));
        o.push(add(hd.ell([s * 0.42, -0.65, -0.5], [0.3, 0.55, 0.26]), 0.08)); // paws
        if !cfg.fdm {
            o.push(sub(hd.ell([s * 0.52, -0.22, 0.85], [0.17, 0.2, 0.3]), 0.04));
            o.push(sub(hd.tube(&[[s * 0.2, -0.79, 0.16], [s * 0.4, -0.76, 0.05], [s * 0.6, -0.6, 0.17]], &[0.09]), 0.03)); // shut eyes
        }
    }
    let tail: Vec<[f64; 3]> = [-25.0, -55.0, -85.0, -112.0, -138.0].iter().zip([1.5, 1.98, 2.05, 2.1, 1.98]).map(|(&a, r)| ring(a, r, 0.3)).collect();
    o.push(add(c.tube(&tail, &[cfg.pick(0.38, 0.5), cfg.pick(0.42, 0.52), cfg.pick(0.34, 0.5)]), 0.08));
    if !cfg.fdm {
        // tabby stripes over the back
        for a in linspace(35.0, 200.0, 7) {
            let p: Vec<[f64; 3]> = linspace(-35.0, 75.0, 6).map(|t: f64| { let (s, k) = t.to_radians().sin_cos(); ring(a + 5.0 * s, 1.12 + 0.93 * k, 0.72 + 0.93 * s) }).collect();
            o.push(sub(c.tube(&p, &[0.05, 0.14, 0.05]), 0.06));
        }
    }
    o
}

/// Lines of writing on the open pages.
fn writing(q: V3) -> bool {
    let x = q[0].abs();
    x > 0.5 && x < 2.0 && q[1].abs() < 1.45 && modulo(q[1], 0.42) < 0.17
}

/// The staff, its knop, and the crook: a spiral with leaves along its back and a sun in the middle.
fn crozier(cfg: &Cfg) -> Vec<Op> {
    let at = |z: f64| at(STAFF[0], STAFF[1], z);
    let r = cfg.r_haft(0.47);
    let mut o = vec![add(Cone(at(-0.2), at(23.2), r, r), 0.05), add(Cone(at(0.0), at(1.2), 0.5, 0.7), 0.1)];
    for (z, q, t) in [(1.4, 0.8, 0.3), (8.0, 0.7, 0.25), (17.0, 0.7, 0.25), (20.6, 0.85, 0.3), (21.7, 1.15, 0.85), (22.8, 0.85, 0.3)] {
        o.push(add(Ellipsoid(at(z), v(q, q, t), M3::ID), 0.12));
    }
    if !cfg.fdm {
        for a in round(6, 0.0) {
            o.push(add(Sphere(at(21.7) + v(a.cos(), a.sin(), 0.0) * 1.08, 0.27), 0.04)); // studs of the knop
        }
    }
    let u = v(0.93, -0.37, 0.0);
    let c = at(24.6) + u * 2.3;
    let spiral = |t: f64| {
        let (a, r) = (PI + 0.35 - t * TAU * 1.2, 2.45 - 1.72 * t);
        c + u * (r * a.cos()) + UP * (r * a.sin())
    };
    let mut p = vec![at(22.8)];
    p.extend(linspace(0.03, 1.0, 40).map(spiral));
    let n = p.len();
    let rs: Vec<f64> = linspace(0.0, 1.0, n).map(|t| 0.55 - cfg.pick(0.13, 0.05) * t).collect();
    o.push(add(Tube::new(&p, &rs, true), 0.05));
    for t in [0.12, 0.23, 0.34, 0.45, 0.57] {
        let q = spiral(t);
        let out = (q - c).unit();
        let fwd = (spiral(t + 0.02) - q).unit();
        o.push(add(Cone(q + out * 0.3, q + out * 0.88 + fwd * 0.42, 0.36, cfg.pick(0.27, 0.42)), 0.08));
    }
    // sun
    let w = u.cross(UP);
    o.push(add(Disc(c - w * 0.42, c + w * 0.42, 0.78, 0.12), 0.05));
    if !cfg.fdm {
        for s in SIDES {
            o.push(add(Sphere(c + w * (0.34 * s), 0.38), 0.04));
            for a in round(8, 0.2) {
                o.push(sub(Sphere(c + w * (0.46 * s) + (u * a.cos() + UP * a.sin()) * 0.72, 0.13), 0.03));
            }
        }
    }
    o
}

// ---------------------------------------------------------------- the bishop
/// Half of the angle (radians) by which the cope stands open in front.
fn opening(z: f64) -> f64 {
    interp(z, &[(-1.0, 0.74), (3.0, 0.62), (8.0, 0.54), (11.0, 0.42), (12.6, 0.24), (13.6, 0.3), (15.0, 0.5)])
}

type Folds = fn(f64, f64) -> f64;

/// White alb with a lace hem, the stole hanging down its front.
fn alb() -> Gown<Folds> {
    let folds: Folds = |a, z| {
        let skirt = ((8.0 - z) / 6.0).clamp(0.0, 1.0) * 0.26 * (13.0 * a + 0.5 * (3.0 * a).sin()).cos();
        let lace = 0.14 * within(z - 0.6, 0.75) * (0.6 + 0.4 * (26.0 * a).cos() * (4.2 * z).cos());
        let half = interp(z, &[(2.4, 0.17), (4.5, 0.125), (14.0, 0.12)]);
        let on = within((a.abs() - 0.27) * 3.0, half * 3.0) * within(z - 8.2, 6.0);
        let marks = 0.13 * within((a.abs() - 0.27) * 3.0, 0.2) * (within(z - 4.2, 0.55) + within(z - 9.6, 0.4));
        let fringe = if z < 3.1 { 0.1 * (60.0 * a).cos() } else { 0.0 };
        skirt * (1.0 - on) + lace + on * (0.34 + marks + fringe)
    };
    Gown {
        rows: vec![[-0.3, 3.9, 3.75, 0.0, 0.0], [3.0, 3.35, 3.2, 0.0, 0.0], [7.0, 2.95, 2.75, 0.0, 0.0], [9.5, 2.9, 2.6, 0.0, 0.0], [12.0, 3.0, 2.45, 0.0, 0.0], [13.6, 2.7, 2.0, 0.0, 0.1], [15.0, 1.4, 1.35, 0.0, 0.1]],
        folds,
        frame: stand(),
    }
}

/// The cope as if it were closed: borders with lozenges, deep folds, the shield-shaped hood on the back.
fn cope() -> Gown<Folds> {
    let folds: Folds = |a, z| {
        let edge = (a.abs() - opening(z)) * 3.6;
        let border = within(edge - 0.62, 0.5);
        let gem = |t: f64| (0.42 - (edge - 0.62).abs() - (modulo(t, 1.7) - 0.85).abs() * 0.7).max(0.0).min(0.16);
        let hem = within(z + 0.1, 0.75);
        // hood
        let (x, back) = ((PI - a.abs()) * 3.2, a.abs() > 1.6);
        let half = interp(z, &[(8.3, 0.0), (8.9, 0.9), (9.8, 1.6), (11.0, 2.0), (14.0, 2.1)]);
        let hood = if back { within(x, half) } else { 0.0 };
        let rim = hood * within(x - half + 0.35, 0.22);
        let cross = hood * within(x.hypot(z - 11.2) - 0.75, 0.16);
        let fall = ((13.0 - z) / 9.0).clamp(0.0, 1.0);
        let deep = 0.42 * fall * (10.0 * a + 0.7 * (2.0 * a).sin() + 0.1 * z).cos();
        deep * (1.0 - border) * (1.0 - hood) + border * (0.22 + gem(z)) + hem * 0.16 * (1.0 - border) + 0.35 * hood + 0.16 * rim + 0.16 * cross
    };
    Gown {
        rows: vec![[-1.05, 5.3, 5.0, 0.0, 1.3], [0.4, 4.8, 4.5, 0.0, 0.8], [4.0, 4.2, 3.8, 0.0, 0.25], [8.0, 3.8, 3.35, 0.0, 0.05], [11.0, 3.75, 3.1, 0.0, 0.1], [13.0, 3.45, 2.75, 0.0, 0.15], [14.3, 2.5, 2.2, 0.0, 0.2], [15.3, 1.7, 1.75, 0.0, 0.25]],
        folds,
        frame: stand(),
    }
}

/// Wide sleeve over the tight one of the alb, which ends in a cuff.
fn sleeve(cfg: &Cfg, sh: V3, wrist: V3, pole: V3, cut: f64, hand: V3) -> (Vec<Op>, V3) {
    let (mut o, e, w) = wide_sleeve(cfg, sh, wrist, pole, cut, hand, 1.95, cfg.pick(0.55, 0.75));
    for t in [0.8, 0.9] {
        o.push(add(hoop(mix(e, w, t), w - e, 0.72, cfg.pick(0.22, 0.3)), 0.06));
    }
    (o, e)
}

/// Right hand in blessing: the first two fingers up, the others folded under the thumb. Frame: x toward the thumb, -y out of
/// the palm, z along the fingers.
fn blessing(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.32, 0.5);
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [0.95, 0.5, 1.0]), 0.15), add(l.ell([0.55, -0.25, -0.35], [0.5, 0.42, 0.65]), 0.2)];
    for (x, h, lean) in [(0.55, 2.9, 0.2), (-0.02, 3.1, 0.0)] {
        o.push(add(l.tube(&[[x, 0.0, 0.5], [x + 0.4 * lean, -0.02, 1.7], [x + lean, 0.08, h]], &[r * 1.12, r * 1.04, r * 0.9]), 0.06));
    }
    for x in cfg.choose(vec![-0.5, -0.93], vec![-0.75]) {
        o.push(add(l.tube(&[[x, 0.0, 0.5], [x, -0.42, 1.12], [x + 0.05, -0.98, 0.85], [x + 0.12, -0.8, 0.2]], &[r * 1.08, r * 1.08, r * 0.95]), 0.05));
    }
    o.push(add(l.tube(&[[0.8, -0.3, -0.35], [0.72, -0.95, 0.35], [-0.25, -1.3, 0.7]], &[r * 1.25, r * 1.1, r * 0.95]), 0.06));
    o
}

/// Lean old face with a long beard, under the miter.
fn head(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let l = Local(b.p(0.0, -0.75, 17.75), b.r * rot(3.0, 0.0, -7.0), 1.0);
    let mut o = vec![add(Cone(b.p(0.0, 0.1, 14.2), l.p(0.0, 0.3, -0.8), 1.35, 1.25), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.06, -0.06), (0.62, 0.42), 0.8));
    // amice: folded linen round the neck
    for (r, z) in [(1.95, 14.75), (1.7, 15.25)] {
        let p: Vec<[f64; 3]> = linspace(0.0, TAU, 25).map(|a: f64| [r * a.sin(), 0.1 - r * a.cos(), z - 0.45 * a.cos()]).collect();
        o.push(add(b.tube(&p, &[0.5]), 0.15));
    }
    // hair to the collar
    let n = cfg.choose(15, 9);
    for a in linspace(72.0, 288.0, n) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let w = 0.12 * (a * 0.31).sin();
        let p = [[1.75 * s, 0.1 - 1.95 * c, 0.75], [2.12 * s + w, 0.2 - 2.15 * c, -0.6], [2.0 * s - w, 0.3 - 2.1 * c, -1.7], [2.25 * s + w, 0.35 - 2.4 * c, -2.45]];
        if a < 100.0 || a > 260.0 {
            // in front of the ear only a short lock
            o.extend(lock(cfg, &l, &[[1.8 * s, -0.55, 0.9], [1.98 * s, -0.75, -0.2], [1.75 * s, -1.0, -1.1]], [0.0, 1.0, 0.0], 0.2, 2, (0.34, 0.28), 0.08));
        } else {
            o.extend(lock(cfg, &l, &p, [c, s, 0.0], 0.25, 2, (0.42, 0.3), 0.08));
        }
    }
    // beard in long wavy locks, then the mustache over it
    for (i, x) in linspace(-1.35, 1.35, cfg.choose(7, 5)).enumerate() {
        let long = 5.3 - 1.25 * x.abs() + 0.25 * (i as f64 * 2.1).sin();
        let y = -1.75 + 0.42 * x * x;
        let sway = 0.22 * (i as f64 * 1.7).cos();
        let p = [[x, y + 0.2, -1.3 + 0.45 * x.abs()], [1.12 * x, y - 0.42, -2.5], [0.95 * x + sway, y - 0.5, -0.35 - 0.62 * long], [0.45 * x, y - 0.25, -long]];
        o.extend(lock(cfg, &l, &p, [1.0, 0.0, 0.0], 0.3, 3, (0.42, 0.28), 0.1));
    }
    for s in SIDES {
        let p = [[s * 0.12, -2.42, -1.02], [s * 0.75, -2.36, -1.22], [s * 1.35, -2.1, -1.5], [s * 1.95, -1.95, -1.35]];
        o.extend(lock(cfg, &l, &p, [0.0, 0.0, 1.0], 0.16, 2, (0.34, 0.27), 0.06));
        // bushy brows
        let y = cfg.pick(0.0, 0.3); // sunk in on FDM, where they are thicker
        o.extend(lock(cfg, &l, &[[s * 0.3, -2.12 + y, 0.92 + 0.3 * y], [s * 0.85, -2.1 + y, 0.86 + 0.3 * y], [s * 1.55, -1.72 + y, 0.3 + y]], [0.0, 0.0, 1.0], 0.13, 2, (0.29, 0.24), 0.06));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 0.5, -2.05, -0.5], [s * 0.95, -1.95, -0.75], [s * 1.15, -1.75, -1.15]], &[0.05, 0.1, 0.05]), 0.08));
        }
    }
    o.extend(miter(cfg, &l));
    o
}

/// Two stiff pointed shields with a cleft between them, banded and jeweled; two lappets down the back.
fn miter(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let l = Local(l.p(0.0, 0.1, 0.95), l.r * rot(-5.0, 0.0, 0.0), l.s);
    const TOP: f64 = 7.4;
    let f = move |p: V3| {
        let q = l.r.inv(p - l.c) / l.s;
        let (x, y, z) = (q[0], q[1], q[2]);
        let half = interp(z, &[(0.0, 2.12), (1.5, 2.3), (3.0, 2.45), (4.0, 2.32), (5.2, 1.72), (6.4, 0.92), (TOP, 0.12)]);
        let (rx, ry) = (interp(z, &[(0.0, 2.12), (3.0, 2.5), (TOP, 2.6)]), interp(z, &[(0.0, 2.32), (3.0, 2.3), (TOP, 1.45)]));
        // borders, brow band and the upright band stand out
        let rim = within(half - x.abs() - 0.32, 0.3) * within(z - 5.5, 3.6);
        let band = within(z - 0.75, 0.75);
        let pale = within(x, 0.42);
        let gems = band * (0.3 - (z - 0.75).abs() - (modulo(x + 0.7, 1.4) - 0.7).abs() * 0.8).clamp(0.0, 0.2);
        let relief = 0.2 * rim.max(band).max(pale) + gems;
        let k = (x / rx).hypot(y / ry);
        let round = (k - 1.0) * rx.min(ry) - relief;
        let cleft = interp(z, &[(2.6, -0.4), (3.4, 0.25), (TOP, 0.62)]);
        smax(smax(round * 0.85, (x.abs() - half) * 0.75, 0.12), smax((z - TOP).max(-z), cleft - y.abs(), 0.15), 0.12) * l.s
    };
    let c = l.p(0.0, 0.0, TOP / 2.0);
    let mut o = vec![add(Func(f, c - V3::splat(5.0), c + V3::splat(5.0)), 0.04)];
    // sun on the front
    let s = Local(l.p(0.0, -2.2, 3.5), l.r, 1.0);
    o.push(add(s.ell([0.0, 0.0, 0.0], [0.72, 0.42, 0.72]), 0.05));
    if !cfg.fdm {
        for a in round(8, 0.0) {
            o.push(add(s.cone([0.6 * a.cos(), 0.0, 0.6 * a.sin()], [1.12 * a.cos(), 0.08, 1.12 * a.sin()], 0.27, 0.2), 0.04));
        }
    }
    for s in SIDES {
        let mut p: Vec<V3> = spline(&[l.p(s * 0.95, 2.1, 0.5), l.p(s * 1.05, 2.75, -1.3), l.p(s * 1.2, 2.95, -3.0), l.p(s * 1.4, 3.05, -4.8)], 4);
        p.dedup_by(|a, b| (*a - *b).len() < 1e-6);
        for q in p.windows(2) {
            let (d, m) = ((q[1] - q[0]).unit(), mix(q[0], q[1], 0.5));
            let t = basis(d, l.dir(0.0, 1.0, 0.0));
            o.push(add(crate::sdf::Cuboid(m, v(0.6, cfg.pick(0.34, 0.5), (q[1] - q[0]).len() / 2.0 + 0.12), 0.15, t), 0.05));
        }
        let e = p[p.len() - 1];
        for x in [-0.36, 0.0, 0.36] {
            o.push(add(Cone(e + l.dir(1.0, 0.0, 0.0) * x, e + l.dir(1.0, 0.0, 0.0) * (x * 1.15) - UP * 0.75, cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.45)), 0.03));
        }
    }
    o
}

fn bishop(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    // the points of two slippers under the lace
    for (s, y) in [(1.0, -2.75), (-1.0, -2.45)] {
        o.extend(shoe(b.p(s * 1.35, y, 0.95), b.dir(0.22 * s, -1.0, 0.0), 0.85));
    }
    o.push(add(alb(), 0.08));
    // cope, cut open in front
    let g = cope();
    let (lo, hi) = g.bbox();
    let open = move |p: V3| {
        let q = b.r.inv(p - b.c);
        let a = q[0].atan2(-q[1]).abs();
        let gap = (opening(q[2]) - a) * q[0].hypot(q[1]);
        smax(g.at(p), if a > 1.5 { -1.0 } else { gap * 0.9 }, 0.15)
    };
    o.push(add(Func(open, lo, hi), 0.06));
    let g = cope();
    // tassel at the point of the hood
    let (t, n) = g.on(180.0, 8.6, 0.5);
    o.push(add(Sphere(t + n * 0.1, 0.52), 0.1));
    o.push(add(Cone(t + n * 0.05, t - UP * 1.7 + n * 0.1, 0.4, 0.62), 0.05));
    // clasp across the chest
    let m = Local(g.on(0.0, 12.55, 0.05).0, b.r * rot(-12.0, 0.0, 0.0), 1.0);
    o.push(add(m.cuboid([0.0, 0.1, 0.0], [1.35, 0.42, 0.62], 0.2), 0.08));

    // right arm raised in blessing, the cope hanging from it
    let hand = Local(b.p(-5.7, -3.0, 17.2), b.r * rot(-4.0, -8.0, 14.0), 1.02);
    let sh = b.p(-2.7, 0.1, 13.2);
    let (parts, e) = sleeve(cfg, sh, hand.p(0.0, 0.15, -1.3), b.dir(-1.0, 0.45, -0.9), 0.42, hand.p(0.0, 0.0, -0.6));
    o.extend(parts);
    o.extend(blessing(cfg, &hand));
    for (t, deg, z) in [(0.25, -72.0, 7.0), (0.45, -80.0, 6.5), (0.65, -90.0, 6.0), (0.85, -101.0, 6.0)] {
        let a = mix(sh, e, t) - UP * 0.5;
        let c = g.on(deg, z, -0.1).0;
        o.push(add(curve(&[a, mix(a, c, 0.5) - UP * 0.4, c], &[1.05, 0.85, 0.5]), 0.35));
    }

    // left hand on the crozier
    let c = at(STAFF[0], STAFF[1], HOLD);
    let out = b.dir(0.75, 0.6, -0.25);
    let sh = b.p(2.7, 0.1, 13.2);
    let (parts, e) = sleeve(cfg, sh, c + out * 1.5 - UP * 0.4, b.dir(1.0, 0.6, -1.0), 0.6, c + out * 0.85);
    o.extend(parts);
    o.extend(grip(cfg, c, UP, (out - UP * out[2]).unit(), cfg.r_haft(0.47), 1.08, 1.0));
    for (t, deg, z) in [(0.3, 74.0, 6.5), (0.55, 86.0, 5.8), (0.8, 98.0, 5.8)] {
        let a = mix(sh, e, t) - UP * 0.5;
        let c = g.on(deg, z, -0.1).0;
        o.push(add(curve(&[a, mix(a, c, 0.5) - UP * 0.4, c], &[1.05, 0.85, 0.5]), 0.35));
    }
    o.extend(head(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![ground(base_dims(DIAM).2, 1.0, tiles)];
    ops.extend(step());
    ops.extend(candlestick(cfg));
    ops.extend(bishop(cfg));
    ops.extend(crozier(cfg));
    ops.extend(cat_on_book(cfg));
    ops.extend(censer(cfg));
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.045); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    Ok(finish(cfg, f, DIAM)?.into())
}
