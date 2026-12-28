//! Spider Priestess (#1833), drow, Medium NPC, 25 mm base: she lets the temple's spider walk from hand to hand over her head.
//! Its young have just hatched; they climb the web of her skirt, and the first of them stands on her veil and reaches for
//! its mother.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::kits::place::facing;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the temple floor above the base top.
const STONE: f64 = 0.7;
const ARMS: (f64, f64) = (4.1, 3.9);
/// Scale of her hands.
const HAND: f64 = 1.15;

/// As she stands: -Y ahead of her, x > 0 her left, z from the floor.
fn stand() -> Local {
    Local(at(-0.4, 1.4, STONE), rot(0.0, 0.0, 6.0), 1.0)
}
/// Head laid back to look at the spider.
fn head_frame() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.0, 19.4), b.r * rot(-15.0, 3.0, 5.0), 0.92)
}

/// Upturned hand on side s: middle, direction of the fingers, direction out of the palm.
fn palm(s: f64) -> (V3, V3, V3) {
    let b = stand();
    let (c, f) = if s > 0.0 { (b.p(3.6, -3.0, 22.0), b.dir(-0.68, -0.72, 0.12)) } else { (b.p(-3.6, -2.2, 22.9), b.dir(0.77, -0.62, 0.12)) };
    (c, f, UP.perp(f).unit())
}
/// Shoulder, elbow and wrist on side s.
fn arm(s: f64) -> [V3; 3] {
    let b = stand();
    let (c, f, p) = palm(s);
    let sh = b.p(s * 2.0, 0.15, 15.6);
    let (e, w) = two_bone(sh, c - f * 1.1 - p * 0.15, ARMS.0, ARMS.1, b.dir(s, 0.15, -0.1));
    [sh, e, w]
}

/// Thread of width 2w at distance d: 1 on it, 0 beside it.
fn thread(d: f64, w: f64) -> f64 {
    (1.0 - (d / w).powi(2)).max(0.0)
}
/// Distance of x from the nearest multiple of `step`.
fn off(x: f64, step: f64) -> f64 {
    (x / step - (x / step).round()).abs() * step
}

// ---------------------------------------------------------------- temple

/// Polished stone with a spider's web let into it.
fn floor(cfg: &Cfg) -> Op {
    let worn = Noise2::new(0.7, 1833);
    let (deep, w) = (cfg.pick(0.26, 0.36), cfg.pick(0.22, 0.34));
    let (n, ring) = cfg.choose((16.0, 1.7), (12.0, 2.3));
    ground(base_dims(DIAM).2, 1.2, move |x, y| {
        let c = stand().c;
        let (x, y) = (x - c[0], y - c[1]);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let u = (a / TAU * n).rem_euclid(1.0);
        let ray = u.min(1.0 - u) * TAU / n * r;
        // between two rays the threads sag toward the middle
        let sag = r * (1.0 + 0.09 * (PI * u).sin());
        STONE + 0.05 * worn.at(0.5 * x, 0.5 * y) - deep * thread(ray, w).max(thread(off(sag, ring), w))
    })
}

/// Candle stand on eight jointed legs, wax running over its pan.
fn candle_stand(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.3, 3.6, STONE), M3::ID, 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 2.7], [0.95, 0.95, 0.75]), 0.0),
        add(l.cone([0.0, 0.0, 2.7], [0.0, 0.0, 8.6], cfg.pick(0.55, 0.65), cfg.pick(0.5, 0.6)), 0.25),
        add(l.sphere([0.0, 0.0, 5.6], 0.85), 0.12),
        add(l.cone([0.0, 0.0, 7.7], [0.0, 0.0, 8.7], 0.5, 1.15), 0.12),
        add(Disc(l.p(0.0, 0.0, 8.6), l.p(0.0, 0.0, 9.2), 1.6, 0.12), 0.08),
        add(Disc(l.p(0.0, 0.0, 9.0), l.p(0.0, 0.0, 12.0), 0.85, 0.2), 0.12),
        add(l.cone([0.0, 0.0, 11.9], [0.0, 0.0, 12.4], 0.4, cfg.pick(0.32, 0.45)), 0.1),
        tongue(cfg, l.p(0.0, 0.0, 12.5), v(0.25, 0.1, 0.0), 1.9, 0.55),
    ];
    let r = cfg.pick(0.36, 0.48);
    for a in round(8, PI / 8.0) {
        let q = |d: f64, z: f64| [d * a.cos(), d * a.sin(), z];
        o.push(add(Tube::new(&[q(0.6, 2.7), q(1.45, 3.5), q(1.95, 1.6), q(2.25, -0.1)].map(|p| l.p(p[0], p[1], p[2])), &[r, r, r, r], true), 0.05));
        o.push(add(l.sphere(q(1.45, 3.5), r + 0.1), 0.04)); // knee
    }
    for (a, len) in [(0.3f64, 1.3), (2.2, 2.0), (3.9, 0.9), (5.1, 1.7)] {
        let q = |z: f64| [0.88 * a.cos(), 0.88 * a.sin(), z];
        o.push(add(l.cone(q(11.7), q(11.7 - len), cfg.pick(0.27, 0.42), cfg.pick(0.34, 0.46)), 0.08));
    }
    o
}

/// Bundle spun in silk about an ellipsoid: threads wound round it in two directions.
fn spun(cfg: &Cfg, c: V3, r: V3, m: M3, seed: f64) -> impl Prim {
    let amp = cfg.pick(0.13, 0.16);
    let step = cfg.pick(0.62, 0.95);
    Displace(Ellipsoid(c, r, m), move |p: V3| {
        let q = m.inv(p - c);
        let a = q[2] + 0.45 * q[0] + 0.25 * (1.3 * q[1] + seed).sin();
        let b = q[2] - 0.7 * q[1] + 0.25 * (1.1 * q[0] - seed).sin();
        amp * thread(off(a, step), 0.24).max(thread(off(b, 1.7 * step), 0.24))
    }, amp)
}

/// Egg sacs moored to the floor, one of them open, and the rat that waits, wrapped, as the first meal.
fn nursery(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let g = |x: f64, y: f64, z: f64| at(x, y, STONE + z);
    let sacs = [(-7.7, 1.9, 1.75, 2.15), (-7.6, -2.6, 1.6, 1.9), (-8.0, 5.0, 1.15, 1.3)];
    for (i, (x, y, r, h)) in sacs.into_iter().enumerate() {
        o.push(add(spun(cfg, g(x, y, 0.85 * h), v(r, r, h), rot(6.0 * (i as f64 - 1.0), 8.0, 50.0 * i as f64), i as f64), 0.15));
        for a in round(cfg.choose(6, 4), 0.5 + i as f64) {
            let d = v(a.cos(), a.sin(), 0.0);
            let end = g(x, y, 0.05) + d * (r + 0.75);
            if end[0].hypot(end[1]) < 10.6 {
                o.push(add(curve(&[g(x, y, h) + d * (0.93 * r), g(x, y, 0.35 * h) + d * (r + 0.1), end], &[cfg.pick(0.27, 0.42)]), 0.1));
            }
        }
    }
    // the open one: a tear with a rolled edge, two of the young in it and beside it
    let c = g(-7.6, -2.6, 1.62);
    let out = v(0.55, -0.8, 0.45).unit();
    let mouth = c + out * 1.5;
    o.push(sub(Sphere(c + out * 1.75, 1.0), 0.08));
    o.push(add(hoop(mouth, out, 1.0, cfg.pick(0.27, 0.42)), 0.1));
    o.extend(young(cfg, mouth - out * 0.25, out, UP, 0.9));
    for (x, y, dx, dy) in [(-4.9, -6.7, 0.8, 0.5), (-2.4, -5.2, 0.7, 0.7), (-7.2, -5.7, 0.9, -0.2)] {
        o.extend(young(cfg, g(x, y, 0.0), UP, v(dx, dy, 0.0), 1.0));
    }

    // the rat: nose and ears at one end, the tail at the other
    let l = Local(g(3.7, -6.3, 0.95), rot(0.0, 0.0, 62.0), 1.0);
    o.push(add(spun(cfg, l.p(0.0, 0.0, 0.0), v(1.2, 1.15, 2.2), basis(l.dir(0.0, 1.0, 0.0), UP), 2.0), 0.05));
    o.push(add(l.ell([0.0, -2.2, -0.05], [0.8, 0.9, 0.72]), 0.12));
    o.push(add(l.cone([0.0, -2.6, -0.1], [0.0, -3.4, -0.3], 0.55, cfg.pick(0.27, 0.4)), 0.15));
    o.push(add(hoop(l.p(0.0, -1.85, 0.0), l.dir(0.0, 1.0, 0.0), 0.86, cfg.pick(0.3, 0.42)), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.55, -2.05, 0.75], [0.45, cfg.pick(0.27, 0.4), 0.45], rot(0.0, 0.0, s * 20.0)), 0.08));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.42, -2.85, 0.28], 0.17), 0.02));
        }
    }
    let t = cfg.pick(0.32, 0.45);
    o.push(add(l.tube(&[[0.0, 1.9, -0.3], [0.2, 2.9, -0.7], [-0.7, 3.7, -0.75], [-1.7, 3.3, -0.75], [-1.9, 2.5, -0.75]], &[t * 1.2, t, t, t]), 0.1));
    o
}

// ---------------------------------------------------------------- spiders

/// Young spider on a surface at p with the outward direction n, walking along d.
fn young(cfg: &Cfg, p: V3, n: V3, d: V3, s: f64) -> Vec<Op> {
    let l = Local(p, facing(d.perp(n), n), s * cfg.pick(1.0, 1.2));
    let mut o = vec![add(l.ell([0.0, 0.55, 0.5], [0.62, 0.72, 0.58]), 0.05), add(l.ell([0.0, -0.4, 0.38], [0.45, 0.5, 0.4]), 0.05)];
    let r = cfg.pick(0.26, 0.38);
    for x in [-1.0, 1.0] {
        for (y, turn) in cfg.choose(vec![(-0.6, -0.95), (-0.4, -0.35), (-0.2, 0.35), (-0.05, 1.05)], vec![(-0.5, -0.9), (-0.1, 0.8)]) {
            let (e, f) = (turn * 0.75, turn * 1.25);
            o.push(add(Tube::new(&[l.p(x * 0.3, y, 0.35), l.p(x * 0.95, y + e, 0.5), l.p(x * 1.5, y + f, 0.0)], &[r; 3], true), 0.04));
        }
    }
    o
}

/// The spider: -Y toward her left hand, where it is going.
fn spider_frame() -> Local {
    let b = stand();
    let d = palm(1.0).0 - palm(-1.0).0;
    Local(b.p(0.1, -2.6, 24.95), facing(d, UP), 1.0)
}

fn spider(cfg: &Cfg) -> Vec<Op> {
    let l = spider_frame();
    let c = l.p(0.0, 1.45, 0.5);
    // chevrons down the back of the abdomen, a groove beside them
    let amp = cfg.pick(0.14, 0.16);
    let mark = move |p: V3| {
        let q = l.local(p) - v(0.0, 1.45, 0.5);
        if q[2] < 0.2 {
            return 0.0;
        }
        let edge = ((q[2] - 0.2) / 0.4).min(1.0) * ((1.05 - q[0].abs()) / 0.3).clamp(0.0, 1.0);
        amp * edge * thread(off(q[1] - 0.7 * q[0].abs(), 0.85), 0.3)
    };
    let mut o = vec![
        add(l.ell([0.0, -1.0, 0.0], [1.02, 1.2, 0.75]), 0.05),
        add(l.ell([0.0, -1.75, 0.18], [0.68, 0.55, 0.55]), 0.2),
        add(l.cone([0.0, -0.2, 0.05], [0.0, 0.3, 0.2], 0.45, 0.45), 0.12),
        add(Displace(Ellipsoid(c, v(1.45, 1.8, 1.3), l.r), mark, amp), 0.1),
        add(l.cone([0.0, 3.0, 0.4], [0.0, 3.45, 0.3], 0.5, cfg.pick(0.27, 0.42)), 0.12),
    ];
    for x in [-1.0, 1.0] {
        // fangs and feelers
        o.push(add(l.tube(&[[x * 0.32, -2.05, -0.05], [x * 0.36, -2.4, -0.4], [x * 0.24, -2.35, -0.85]], &[0.36, 0.34, cfg.pick(0.24, 0.4)]), 0.05));
        o.push(add(l.tube(&[[x * 0.7, -1.7, -0.1], [x * 0.95, -2.4, 0.25], [x * 0.8, -2.95, -0.35]], &[cfg.pick(0.28, 0.42)]), 0.05));
        if !cfg.fdm {
            for (ex, ey, ez, r) in [(0.18, -2.24, 0.42, 0.19), (0.5, -2.08, 0.42, 0.15), (0.2, -2.02, 0.7, 0.15), (0.52, -1.75, 0.68, 0.14)] {
                o.push(add(l.sphere([x * ex, ey, ez], r), 0.01));
            }
        }
        // two pairs of legs on the hand ahead, two still on the hand behind. x > 0 is the side away from the viewer
        for (i, (y, s, a, side)) in [(-1.6, 1.0, 0.15, 0.62), (-1.2, 1.0, 1.35, 0.5), (-0.7, -1.0, 1.35, 0.5), (-0.25, -1.0, 0.15, 0.62)].into_iter().enumerate() {
            let (c, f, p) = palm(s);
            let across = l.dir(1.0, 0.0, 0.0).perp(f).perp(p).unit();
            let foot = c + f * (a * HAND) + across * (x * side * HAND) + p * (0.3 * HAND);
            let hip = l.p(x * 0.7, y, 0.05);
            let away = l.dir(x, [-0.35, -0.1, 0.1, 0.35][i], 0.0);
            let knee = mix(hip, foot, 0.3) + away * 1.75 + UP * 1.75;
            let ankle = mix(knee, foot, 0.62) + away * 0.35 + UP * 0.1;
            let r = [0.42, 0.4, 0.36, 0.32].map(|r| cfg.pick(r, r.max(0.45)));
            o.push(add(Tube::new(&[hip, knee, ankle, foot], &r, true), 0.06));
            o.push(add(Sphere(knee, r[1] + 0.09), 0.05));
            o.push(add(Sphere(ankle, r[2] + 0.07), 0.05));
        }
    }
    // its thread, made fast to her right wrist
    let [_, _, w] = arm(-1.0);
    let a = l.p(0.0, 3.4, 0.3);
    o.push(add(curve(&[a, mix(a, w, 0.5) - UP * 0.25, w], &[cfg.pick(0.28, 0.42)]), 0.08));
    o
}

// ---------------------------------------------------------------- the woman

/// Gown whose skirt stands on eight ribs like the legs of a spider.
fn gown(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.3, 0.26);
    Gown {
        rows: vec![
            [-0.2, 4.6, 4.3, 0.0, 0.3],
            [1.0, 4.2, 3.9, 0.0, 0.25],
            [3.5, 3.45, 3.15, 0.05, 0.15],
            [6.5, 2.8, 2.45, 0.15, 0.1],
            [9.0, 2.35, 2.0, 0.25, 0.1],
            [11.3, 1.5, 1.28, 0.12, 0.05],
            [13.2, 1.92, 1.5, 0.0, 0.0],
            [14.9, 2.1, 1.38, 0.0, 0.1],
        ],
        folds: move |a: f64, z: f64| -deep * interp(z, &[(0.0, 1.0), (4.0, 0.8), (8.5, 0.15), (10.0, 0.0)]) * (8.0 * a).cos(),
        frame: stand(),
    }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, l, g) = (stand(), head_frame(), gown(cfg));
    let mut o = vec![
        add(gown(cfg), 0.1),
        add(b.ell([0.0, 0.15, 14.4], [2.0, 1.28, 1.6]), 0.1),
        add(b.ell([0.0, 0.2, 15.45], [2.35, 0.95, 0.8]), 0.5),
        add(Cone(b.p(0.0, 0.25, 15.6), l.p(0.0, 0.4, -1.3), 0.85, 0.76), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(b.ell([s * 0.9, -1.0, 13.7], [0.92, 0.75, 0.88]), 0.7));
        // bare arms
        let [sh, e, w] = arm(s);
        let (c, f, p) = palm(s);
        o.push(add(Cone(b.p(s * 0.7, 0.4, 16.0), sh + UP * 0.2, 0.55, 0.7), 0.5));
        o.push(add(union![0.4; Sphere(sh, 0.92), Cone(sh, mix(sh, e, 0.5), 0.85, 0.8), Cone(mix(sh, e, 0.5), e, 0.8, 0.64)], 0.35));
        o.push(add(union![0.3; Cone(e, mix(e, w, 0.35), 0.64, 0.7), Cone(mix(e, w, 0.35), w, 0.7, 0.5)], 0.15));
        o.push(add(Cone(w, c - f * 0.4, 0.5, 0.52), 0.25));
        o.extend(open_hand(cfg, c, f, p, HAND, 0.14, 0.45, s > 0.0));
        // armlet of two turns, bracelet
        let r = cfg.pick(0.3, 0.42);
        for t in cfg.choose(vec![0.42, 0.56], vec![0.5]) {
            o.push(add(hoop(mix(sh, e, t), e - sh, 0.8, r), 0.05));
        }
        o.push(add(hoop(mix(e, w, 0.8), w - e, 0.56, r), 0.05));
        // halter straps
        let (a, n) = (g.on(s * 24.0, 14.6, 0.0).0, b.p(s * 0.72, -0.35, 16.7));
        o.push(add(curve(&[a, mix(a, n, 0.55) + b.dir(0.0, -1.0, 0.3) * 0.12, n, b.p(s * 0.4, 0.95, 16.9)], &[cfg.pick(0.36, 0.48)]), 0.08));
    }
    o.push(add(g.band(-180.0, 180.0, 14.65, 0.0, cfg.pick(0.3, 0.42)), 0.06));

    // ribs of the skirt, and the web spun between them
    let r = cfg.pick(0.32, 0.46);
    for k in 0..8 {
        let a = 22.5 + 45.0 * k as f64;
        o.push(add(curve(&g.line(&[(a, 9.3), (a, 7.0), (a, 4.5), (a, 2.2), (a, 0.2)], 0.08), &[r, r * 1.15, r, r * 1.05, r * 1.3]), 0.08));
        o.push(add(Sphere(g.on(a, 5.6, 0.12).0, r * 1.45), 0.08)); // joint
        for z in cfg.choose(vec![1.3, 2.5, 3.9, 5.4, 7.0], vec![1.5, 3.7, 6.2]) {
            let p: Vec<(f64, f64)> = linspace(0.0, 1.0, 9).map(|t| (a + 45.0 * t, z - (0.25 + 0.07 * (7.0 - z)) * (PI * t).sin())).collect();
            o.push(add(Tube::new(&g.line(&p, 0.02), &[cfg.pick(0.2, 0.32); 9], true), 0.06));
        }
    }
    // girdle, dipping in front
    for d in cfg.choose(vec![-0.3, 0.3], vec![0.0]) {
        let p: Vec<(f64, f64)> = linspace(-180.0, 180.0, 41).map(|a: f64| (a, 10.0 - 0.8 * (0.5 + 0.5 * a.to_radians().cos()).powi(2) + d)).collect();
        o.push(add(curve(&g.line(&p, 0.05), &[cfg.pick(0.32, 0.48)]), 0.06));
    }
    // folds of the bodice
    for (z, s) in cfg.choose(vec![(11.5, 1.0), (12.2, -1.0), (12.9, 1.0)], vec![(12.2, 1.0)]) {
        o.push(add(curve(&g.line(&[(-s * 70.0, z + 0.4), (0.0, z - 0.1), (s * 70.0, z - 0.4)], 0.0), &[0.15, cfg.pick(0.24, 0.34), 0.15]), 0.18));
    }
    o.extend(pendant(cfg, &g));
    o.extend(dagger(cfg, &g));
    // the young on her skirt
    for (a, z, da) in [(-34.0, 2.6, 6.0), (4.0, 5.4, -8.0), (-58.0, 6.6, 10.0), (52.0, 3.1, -12.0), (-6.0, 1.7, 5.0)] {
        let ((p, n), (q, _)) = (g.on(a, z, 0.05), g.on(a + da, z + 1.0, 0.05));
        o.extend(young(cfg, p, n, q - p, 0.85));
    }
    o
}

/// Spider of silver on the breast; its eight arms hold the cloth.
fn pendant<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>) -> Vec<Op> {
    let (p, n) = g.on(0.0, 13.6, 0.35);
    let m = basis(UP, n);
    let side = m.0[0];
    let mut o = vec![add(Ellipsoid(p - UP * 0.25, v(0.5, 0.42, 0.62), m), 0.05), add(Ellipsoid(p + UP * 0.45, v(0.36, 0.36, 0.34), m), 0.05)];
    let r = cfg.pick(0.26, 0.38);
    for s in [-1.0, 1.0] {
        for (z, z1, z2) in cfg.choose(vec![(0.4, 1.0, 1.15), (0.25, 0.55, 0.35), (0.05, -0.1, -0.6), (-0.1, -0.75, -1.4)], vec![(0.3, 0.75, 0.9), (0.0, -0.5, -1.1)]) {
            o.push(add(Tube::new(&[p + UP * z, p + side * (s * 0.75) + UP * z1 - n * 0.05, p + side * (s * 1.3) + UP * z2 - n * 0.2], &[r; 3], true), 0.04));
        }
        // chain up to the straps
        let q = p + side * (s * 0.3) + UP * 0.6;
        o.push(add(rod(q, g.on(s * 24.0, 14.6, 0.05).0, cfg.pick(0.26, 0.4)), 0.05));
    }
    o
}

/// Ritual dagger in its sheath at her left hip.
fn dagger<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>) -> Vec<Op> {
    let (a, n) = g.on(70.0, 9.4, 0.5);
    let tip = g.on(80.0, 4.6, 0.65).0;
    let d = (a - tip).unit();
    let m = basis(d, n);
    let across = m.0[0];
    let mid = mix(a, tip, 0.5) + across * 0.35;
    let mut o = vec![
        add(curve(&[a, mid, tip], &[0.62, 0.58, cfg.pick(0.36, 0.48)]), 0.1),
        add(Sphere(tip, cfg.pick(0.46, 0.55)), 0.05),
        add(hoop(a - d * 0.35, d, 0.56, cfg.pick(0.27, 0.38)), 0.04),
        add(rod(a + d * 0.3, a + d * 2.1, cfg.pick(0.4, 0.5)), 0.05),
        add(Sphere(a + d * 2.35, 0.6), 0.05),
    ];
    // guard: two bent legs
    for s in [-1.0, 1.0] {
        let q = a + d * 0.35;
        o.push(add(curve(&[q, q + across * (s * 0.8) + d * 0.15, q + across * (s * 1.15) + d * 0.75], &[cfg.pick(0.34, 0.45), cfg.pick(0.32, 0.45), cfg.pick(0.27, 0.42)]), 0.05));
    }
    if !cfg.fdm {
        for t in [0.7, 1.15, 1.6] {
            o.push(sub(hoop(a + d * t, d, 0.43, 0.08), 0.02));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.75, 2.12, 2.1]), 0.2),
        add(l.ell([0.0, -0.72, -0.72], [1.36, 1.33, 1.58]), 0.6),
        add(l.sphere([0.0, -1.58, -2.0], 0.38), 0.45),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.95, -1.42, -0.55], [0.55, 0.5, 0.4]), 0.35)); // cheekbone
        o.push(sub(l.ell([s * 0.67, -2.2, 0.04], [0.5, 0.36, 0.35]), 0.2));
        o.push(add(l.ell([s * 0.67, -1.74, 0.03], [0.43, 0.32, 0.36]), 0.04));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.67, -2.06, 0.13], 0.16), 0.02));
            for (h, r) in [(0.33, 0.14), (-0.31, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7).map(|a: f64| {
                    let (n, c) = a.to_radians().sin_cos();
                    [s * (0.67 + 0.46 * n), -2.0 + 0.2 * n.abs(), 0.03 + h * c + 0.06 * n]
                }).collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
            let brow: Vec<[f64; 3]> = linspace(0.24, 1.25, 6).map(|x: f64| [s * x, -2.0 + 0.27 * x * x, 0.46 + 0.28 * (PI * x / 1.7).sin()]).collect();
            o.push(add(l.tube(&brow, &[0.12, 0.13, 0.08]), 0.08));
        }
        o.push(add(l.sphere([s * 0.19, -2.18, -0.67], 0.18), 0.1));
        // long ears, swept back
        let ear = |t: f64| [s * (1.8 + 1.15 * t), 0.1 + 1.1 * t, -0.3 + 0.95 * t];
        let m = basis(l.dir(s * 0.9, -0.55, 0.15), l.dir(s * 1.15, 1.1, 0.95));
        let c = ear(0.35);
        o.push(add(Ellipsoid(l.p(c[0], c[1], c[2]), v(0.55, 1.05, cfg.pick(0.32, 0.46)), m), 0.12));
        o.push(add(l.cone(ear(0.3), ear(1.05), 0.48, cfg.pick(0.27, 0.44)), 0.12));
        if !cfg.fdm {
            let c = ear(0.35);
            o.push(sub(Ellipsoid(l.p(c[0], c[1], c[2]) + m.0[2] * 0.34, v(0.25, 0.6, 0.12), m), 0.06));
        }
    }
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, -2.36, -0.55], 0.18, 0.2), 0.15));
    o.push(add(l.sphere([0.0, -2.38, -0.58], 0.23), 0.1));
    // a smile, a little to one side
    o.push(add(l.ell([0.0, -1.89, -1.2], [0.48, 0.24, 0.14]), 0.08));
    o.push(add(l.ell([0.0, -1.85, -1.46], [0.4, 0.27, 0.17]), 0.08));
    o.push(sub(l.tube(&[[-0.55, -1.86, -1.24], [0.0, -2.13, -1.35], [0.62, -1.82, -1.12]], &[cfg.pick(0.08, 0.13)]), 0.03));
    o.extend(hair(cfg, &l));
    o.extend(veil(cfg, &l));
    o
}

/// Hair parted in the middle, a long lock over each breast.
fn hair(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let g = gown(cfg);
    let world = Local(V3([0.0; 3]), M3::ID, 1.0);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        for (d, r) in [(0.0, 0.42), (0.42, 0.4)] {
            let q = [[s * 0.1, -1.6 + d, 1.65 + 0.35 * d], [s * 0.95, -1.5 + d, 1.4 + 0.3 * d], [s * 1.6, -1.05 + d, 0.6], [s * 1.82, -0.62 + d, -0.5]];
            o.push(add(l.tube(&q, &[cfg.pick(r, 0.48)]), 0.1));
        }
        let p = [
            l.p(s * 1.72, -0.65, -0.1),
            l.p(s * 1.72, -0.6, -1.7),
            stand().p(s * 1.45, -0.95, 16.0),
            g.on(s * 40.0, 14.4, 0.4).0,
            g.on(s * 48.0, 12.6, 0.45).0,
            g.on(s * 40.0, 10.9, 0.45).0,
        ];
        o.extend(lock(cfg, &world, &p.map(|q| q.0), stand().dir(1.0, 0.0, 0.0).0, 0.42, 3, (0.42, 0.3), 0.08));
    }
    o
}

/// Veil of web: a cap over the hair and a fall of cloth down the back to the floor, its hem in points.
fn veil(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let (amp, w) = (cfg.pick(0.17, 0.2), cfg.pick(0.23, 0.32));
    // cap: rays from the crown, threads that sag between them
    let k = *l;
    let n = cfg.choose(14.0, 10.0);
    let c = v(0.0, 0.45, 0.55);
    let web = move |p: V3| {
        let q = k.local(p) - c;
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(-q[1]));
        let u = (a / TAU * n).rem_euclid(1.0);
        let arc = 2.2 * r.atan2(q[2]);
        let ray = u.min(1.0 - u) * TAU / n * r;
        amp * thread(ray, w).max(thread(off(arc + 0.2 * (PI * u).sin(), 1.05), w))
    };
    let r = v(2.12, 2.28, 2.15);
    let front = v(0.0, -2.3, -2.1).unit();
    let half = Func(move |p: V3| (k.local(p) - v(0.0, -1.3, 1.75)).dot(front) * k.s, k.c - V3::splat(3.6), k.c + V3::splat(3.6));
    let mut o = vec![add(Clip(Displace(l.ell([c[0], c[1], c[2]], [r[0], r[1], r[2]]), web, amp), half, 0.15), 0.04)];
    // rolled edge: where the plane meets the cap
    let edge: Vec<V3> = linspace(-112.0, 112.0, 21).map(|a: f64| {
        // from the forehead down behind the ears
        let along = v(0.0, 2.1, -2.3).unit();
        let from = v(0.0, -1.3, 1.75) + along * 2.0 - c;
        let d = v(1.0, 0.0, 0.0) * a.to_radians().sin() - along * a.to_radians().cos();
        // the ray from + t d on the ellipsoid
        let (p, q) = (from.zip(r, |x, y| x / y), d.zip(r, |x, y| x / y));
        let (aa, bb, cc) = (q.dot(q), p.dot(q), p.dot(p) - 1.0);
        let t = (-bb + (bb * bb - aa * cc).max(0.0).sqrt()) / aa;
        k.at(c + from + d * t)
    }).collect();
    o.push(add(curve(&edge, &[cfg.pick(0.3, 0.44)]), 0.06));

    // the fall
    let b = stand();
    let back = |z: f64| interp(z, &[(0.8, 5.0), (3.0, 4.3), (6.0, 3.35), (9.0, 2.7), (12.0, 2.3), (15.0, 2.3), (17.5, 2.6), (19.4, 2.45), (20.6, 1.9)]);
    let wide = |z: f64| interp(z, &[(0.8, 4.3), (4.0, 3.9), (8.0, 3.2), (12.0, 2.6), (15.0, 2.3), (18.0, 1.95), (20.6, 1.5)]);
    let thick = cfg.pick(0.62, 0.95);
    let step = cfg.pick(1.55, 2.2);
    let fall = move |p: V3| {
        let q = b.local(p);
        let (x, y, z) = (q[0], q[1], q[2]);
        let (half, u) = (wide(z), 3.0 * x / wide(z));
        let f = u.rem_euclid(1.0);
        let sag = (PI * f).sin();
        let fade = ((19.5 - z) / 1.5).clamp(0.0, 1.0);
        // between the threads the cloth sinks in
        let fold = 0.16 * (2.0 * PI * u).cos() * ((16.0 - z) / 6.0).clamp(0.0, 1.0);
        let relief = amp * fade * thread(f.min(1.0 - f) * half / 3.0, w).max(thread(off(z + 0.45 * sag, step), w));
        let s = back(z) - 0.12 * x * x + fold;
        let deep = thick + 0.8 * (1.0 - (x / half).powi(2)).max(0.0);
        let sheet = smax(y - s - relief, s - deep - y, 0.1) * 0.8;
        smax(smax(sheet, (x.abs() - half) * 0.9, 0.2), (0.9 * sag - 0.1 - z).max(z - 20.6), 0.15)
    };
    let (mid, e) = (b.p(0.0, 2.6, 10.4), b.r.extent(v(4.6, 3.6, 10.6)));
    o.push(add(Func(fall, mid - e, mid + e), 0.25));
    // the first of the young, up on her crown, reaching for its mother
    let crown = l.p(0.0, 0.1, 2.72);
    let (n, d) = (l.dir(0.0, -0.15, 1.0), stand().dir(0.45, -1.0, 0.0));
    o.extend(young(cfg, crown, n, d, 0.95));
    for s in [-1.0, 1.0] {
        let side = d.cross(n).unit() * s;
        let a = crown + n * 0.4 + d * 0.65 + side * 0.25;
        o.push(add(curve(&[a, a + d * 0.45 + side * 0.35 + n * 0.55, a + d * 0.5 + side * 0.3 + n * 1.15], &[cfg.pick(0.27, 0.4)]), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(candle_stand(cfg));
    ops.extend(nursery(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(spider(cfg));
    let crown = head_frame().p(0.0, 0.1, 2.7)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("crown", crown)])
}
