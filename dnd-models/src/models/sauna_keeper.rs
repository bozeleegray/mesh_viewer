//! Sauna Keeper (#1791), Medium NPC, 25 mm base: a broad man in a felt hat and a towel tips a ladle of water over the hot
//! stones, eyes shut in bliss, the birch whisk raised for his own back. One bare foot is on the wet boards, the other in
//! the snow. A seal has come in from the ice for the warmth and lies beside the bucket with a folded towel on its head.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the boards above the base top.
const DECK: f64 = 1.15;
/// Middle of the stove and height of its masonry above the base top.
const STOVE: (f64, f64) = (5.6, -2.5);
const WALL: f64 = 3.9;

fn stand() -> Local {
    Local(at(-2.5, 2.7, DECK), rot(0.0, 0.0, 16.0), 1.0)
}

fn head_frame() -> Local {
    let b = stand();
    Local(b.p(0.1, -0.55, 17.5), b.r * rot(-7.0, 4.0, -6.0), 1.0)
}

/// Bowl of the ladle and the place on the stones where the water lands.
fn bowl() -> V3 {
    at(5.5, -3.3, 14.4)
}
fn splash() -> V3 {
    at(6.0, -4.0, WALL + 2.2)
}

/// Wet boards laid front to back, their left ends lost in the snow.
fn deck(cfg: &Cfg) -> Vec<Op> {
    let (r_top, wide) = (base_dims(DIAM).2, 2.55);
    let snow = (Noise2::new(3.2, 1791), Noise2::new(1.1, 1792));
    let relief = move |x: f64, y: f64| {
        let drift = ((-x - 2.7 + 0.5 * (0.8 * y).sin()) / 1.3).clamp(0.0, 1.0);
        let back = ((y - 6.6 + 0.6 * (0.9 * x).sin()) / 1.8).clamp(0.0, 1.0);
        let k = drift.max(back);
        0.25 + k * k * (3.0 - 2.0 * k) * (1.05 + 0.3 * snow.0.at(x, y) + 0.08 * snow.1.at(x, y) + 0.5 * back)
    };
    let mut o = vec![ground(r_top, 3.0, relief)];
    let grain = Noise2::new(0.9, 17);
    let (cut, seam) = (cfg.pick(0.06, 0.0), cfg.pick(0.13, 0.2));
    let boards = move |p: V3| {
        let i = (p[0] / wide).floor();
        let u = (p[0] / wide - i - 0.5).abs() * wide;
        let end = r_top - 0.75 - 0.35 * (i * 2.7).sin().abs();
        let top = DECK - 0.07 * (1.0 + (i * 1.9).sin()) + cut * (5.5 * p[0] + 2.0 * grain.at(p[0] * 2.0, p[1] * 0.25)).sin();
        let z = p[2] - H;
        smax(smax((z - top) * 0.8, seam + u - wide / 2.0, 0.12), p[0].hypot(p[1]) - end, 0.15).max(-4.0 - p[0]).max(p[0] - 4.0 * wide)
    };
    o.push(add(Func(boards, v(-6.0, -r_top, H - 0.6), v(r_top, r_top, H + DECK + 0.4)), 0.06));
    for i in -1..=3 {
        for y in [-7.6, 7.2] {
            let x = (f64::from(i) + 0.5) * wide;
            if x.hypot(y) < 9.6 {
                for s in [-0.6, 0.6] {
                    o.push(add(Sphere(at(x + s, y, DECK - 0.1), cfg.pick(0.24, 0.32)), 0.03)); // pegs
                }
            }
        }
    }
    // tracks: he has come round from the snow behind
    for (x, y, a) in [(-7.4, 5.2, -35.0), (-8.6, 2.2, -10.0)] {
        o.push(sub(Ellipsoid(at(x, y, 1.45), v(0.75, 1.55, 0.6), rot(0.0, 0.0, a)), 0.2));
    }
    o
}

/// Drum of field stones with a fire in front, a heap of round stones on top.
fn stove(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(STOVE.0, STOVE.1, 0.0), rot(0.0, 0.0, 14.0), 1.0);
    let mut rng = Rng::new(1791);
    let mut o = vec![add(Disc(l.p(0.0, 0.0, 0.2), l.p(0.0, 0.0, WALL), 3.35, 0.3), 0.0)];
    let rows = cfg.choose(3, 2);
    for r in 0..rows {
        let h = (WALL - DECK) / rows as f64;
        let n = cfg.choose(12, 9);
        for a in round(n, 0.26 * r as f64) {
            let z = DECK + h * (r as f64 + 0.5);
            let rad = 3.25 + rng.uniform(-0.1, 0.12);
            let half = PI * 3.4 / n as f64 * rng.uniform(0.86, 0.98);
            let c = l.p(rad * a.sin(), -rad * a.cos(), z);
            o.push(add(Cuboid(c, v(half, 0.55, h / 2.0 - 0.05), 0.3, l.r * rot(rng.uniform(-6.0, 6.0), rng.uniform(-5.0, 5.0), a.to_degrees())), 0.05));
        }
    }
    // fire hole under a lintel
    let door = Clip(Disc(l.p(0.0, -5.0, 1.9), l.p(0.0, -1.7, 1.9), 1.25, 0.1), l.cuboid([0.0, -3.0, 2.2], [1.25, 2.4, 1.0], 0.1), 0.1);
    o.push(sub(door, 0.05));
    o.push(add(l.cuboid([0.0, -3.35, 3.4], [1.75, 0.5, 0.36], 0.15), 0.04));
    for (x, a) in [(-0.6, 14.0), (0.45, -12.0)] {
        // logs, their cut ends out
        let m = Local(l.p(x, -2.9, 1.45), l.r * rot(0.0, 0.0, a), 1.0);
        o.push(add(Disc(m.p(0.0, 1.6, 0.0), m.p(0.0, -1.35, 0.0), cfg.pick(0.44, 0.52), 0.08), 0.04));
        if !cfg.fdm {
            o.push(sub(hoop(m.p(0.0, -1.38, 0.0), m.dir(0.0, 1.0, 0.0), 0.23, 0.05), 0.02));
        }
    }
    for (x, h) in [(-0.8, 1.0), (0.0, 1.5), (0.75, 1.1)] {
        o.push(tongue(cfg, l.p(x, -2.5, 1.6), l.r * v(0.2, 0.0, 0.0), h, cfg.pick(0.4, 0.5)));
    }
    // the heap
    o.push(add(l.ell([0.0, 0.0, WALL - 0.1], [2.9, 2.9, 1.75]), 0.1));
    for (n, r, z, a0) in [(11, 2.85, 0.25, 0.1), (8, 1.95, 1.05, 0.4), (4, 0.9, 1.6, 0.2)] {
        for a in round(n, a0) {
            let q = l.p(r * a.sin(), -r * a.cos(), WALL + z + rng.uniform(-0.1, 0.12));
            let e = v(rng.uniform(0.78, 0.98), rng.uniform(0.7, 0.85), rng.uniform(0.55, 0.72));
            o.push(add(boulder(q, e, l.r * rot(rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0), rng.uniform(0.0, 180.0)), rng.integers(1, 9000) as u64), 0.03));
        }
    }
    o
}

/// Cloud of steam: billows heaped along `p`, swelling toward a round head. r: radius at the foot and at the top.
fn cloud(p: &[V3], r: (f64, f64), seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let q = spline(p, 8);
    let mut o = vec![add(curve(p, &[r.0 * 0.8, r.1 * 0.7]), 0.2)];
    let (mut run, mut a) = (9.0, rng.uniform(0.0, TAU));
    for i in 1..q.len() {
        run += (q[i] - q[i - 1]).len();
        let t = i as f64 / (q.len() - 1) as f64;
        let w = r.0 + (r.1 - r.0) * t;
        if run > 0.42 * w {
            run = 0.0;
            a += 2.1 + rng.uniform(-0.3, 0.3);
            let k = w * rng.uniform(0.6, 0.82);
            o.push(add(Sphere(q[i] + v(a.cos(), a.sin(), 0.0) * (w * 0.5), k), 0.1));
        }
    }
    let (top, w) = (p[p.len() - 1], r.1);
    o.push(add(Sphere(top + UP * (0.45 * w), 0.8 * w), 0.1));
    for a in round(5, rng.uniform(0.0, TAU)) {
        o.push(add(Sphere(top + v(a.cos(), a.sin(), rng.uniform(-0.1, 0.3)) * (w * 0.8), w * rng.uniform(0.48, 0.65)), 0.1));
    }
    o
}

/// Water falling from the ladle, and what becomes of it.
fn steam(cfg: &Cfg) -> Vec<Op> {
    let (b, s) = (bowl(), splash());
    let mut o = vec![add(curve(&[b + v(0.45, -0.75, 0.15), b + v(0.6, -1.15, -0.6), mix(b, s, 0.55) + v(0.35, -0.6, 0.0), s + v(0.1, -0.2, 0.0)], &[0.62, 0.58, 0.5, 0.72]), 0.15)];
    for a in round(cfg.choose(7, 5), 0.3) {
        // drops leaping off the stones
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[s + d * 0.2, s + d * 0.95 + UP * 0.6, s + d * 1.35 + UP * 0.95], &[0.42, cfg.pick(0.27, 0.5), cfg.pick(0.35, 0.52)]), 0.12));
    }
    o.extend(cloud(&[at(7.3, -0.9, 5.2), at(8.2, -0.4, 8.0), at(7.2, 0.0, 10.8), at(7.7, 0.1, 13.6), at(7.2, 0.2, 15.6)], (1.15, 1.75), 11));
    o.extend(cloud(&[at(7.9, -3.2, 5.0), at(8.6, -3.1, 7.0), at(8.3, -3.2, 8.6)], (1.0, 1.3), 12));
    o.extend(cloud(&[at(3.5, -4.0, 5.0), at(3.1, -4.3, 6.4), at(3.2, -4.4, 7.4)], (0.8, 1.0), 13));
    o
}

fn arm(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let f = (w - e).unit();
    let mut o = vec![add(union![0.7; Sphere(sh, 1.6), Cone(sh, mix(sh, e, 0.55), 1.35, 1.28), Cone(mix(sh, e, 0.5), e, 1.2, 0.95), Cone(e, mix(e, w, 0.35), 0.98, 1.05), Cone(mix(e, w, 0.35), w, 1.05, 0.66)], 0.55)];
    if !cfg.fdm {
        o.push(add(Sphere(e - f * 0.45, 0.62), 0.25));
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    for (s, a, t) in [(1.0, [2.0, -1.1, 1.3], [0.25, -1.0, 0.0]), (-1.0, [-2.1, 0.9, 1.3], [-0.45, -1.0, 0.0])] {
        let (hip, f) = (b.p(s * 1.7, 0.0, 7.4), b.dir(t[0], t[1], t[2]));
        let (k, a) = two_bone(hip, b.p(a[0], a[1], a[2]), 3.2, 3.2, f);
        o.push(add(union![0.5; Cone(hip, k, 1.9, 1.35), Cone(k, a, 1.2, 0.8), Sphere(mix(k, a, 0.35) - f * 0.35, 1.15)], 0.2));
        let (x, y) = bare_foot_ops(cfg, a, f, b.c[2] - 0.05, 1.0, 1.0);
        o.extend(x);
        o.extend(y);
    }

    // trunk: barrel chest over a paunch that hangs on the towel
    o.push(add(union![1.1;
        b.ell([0.0, -0.75, 9.7], [3.65, 3.4, 2.7]),
        b.ell([0.0, 0.1, 12.6], [3.3, 2.5, 2.4]),
        b.ell([0.0, 0.5, 14.3], [2.7, 1.5, 1.2]),
        b.cone([0.0, 0.3, 14.3], [0.0, -0.1, 16.2], 1.5, 1.35),
    ], 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell_r([s * 1.5, -1.95, 12.75], [1.5, 0.75, 1.0], rot(0.0, s * 10.0, s * 18.0)), 0.3)); // breast
        o.push(add(b.sphere([s * 1.85, -2.72, 12.45], cfg.pick(0.24, 0.3)), 0.06));
        o.push(add(b.ell_r([s * 1.35, 1.95, 13.0], [1.15, 0.7, 1.4], rot(0.0, s * -16.0, 0.0)), 0.45)); // shoulder blade
        o.push(add(b.ell([s * 2.9, 0.4, 8.6], [1.1, 1.8, 0.75]), 0.35)); // roll over the towel
        o.push(sub(b.tube(&[[s * 0.4, -2.6, 11.75], [s * 1.6, -2.75, 11.55], [s * 2.8, -1.8, 11.95]], &[0.1, 0.17, 0.06]), 0.15));
    }
    o.push(sub(b.tube(&[[0.0, 2.7, 13.8], [0.0, 2.75, 12.0], [0.0, 2.6, 9.6]], &[0.2, 0.26, 0.2]), 0.4));
    o.push(sub(b.sphere([0.0, -4.2, 9.5], 0.34), 0.12)); // navel

    // towel round the hips, its end tucked in at the left
    let towel = Gown {
        rows: vec![[3.7, 3.65, 3.3, 0.0, -0.05], [5.2, 3.6, 3.25, 0.0, -0.1], [6.8, 3.65, 3.3, 0.0, -0.2], [8.1, 3.6, 3.25, 0.0, -0.3]],
        folds: |a: f64, z: f64| {
            let k = ((8.0 - z) / 3.5).clamp(0.0, 1.0);
            0.2 * k * (7.0 * a + 0.9 * (2.0 * a).sin() + 0.12 * z).cos() + 0.17 * k.sqrt() * ((a - 0.62) / 0.12).tanh()
        },
        frame: b,
    };
    let r = cfg.pick(0.27, 0.42);
    let mut trim = vec![add(towel.band(-180.0, 180.0, 7.75, 0.1, cfg.pick(0.5, 0.56)), 0.12), add(towel.band(-180.0, 180.0, 4.0, 0.0, r), 0.06)];
    for z in [4.85, 5.4] {
        if !cfg.fdm {
            trim.push(add(towel.band(-180.0, 180.0, z, 0.0, 0.2), 0.05)); // woven stripes
        }
    }
    trim.push(add(curve(&[towel.on(36.0, 8.1, 0.3).0, towel.on(39.0, 7.4, 0.55).0, towel.on(37.0, 6.5, 0.35).0], &[0.55, 0.62, cfg.pick(0.4, 0.5)]), 0.15));
    if !cfg.fdm {
        for a in linspace(-176.0, 176.0, 44) {
            trim.push(add(Cone(towel.on(a, 3.95, 0.0).0, towel.on(a, 3.4, 0.02).0, 0.24, 0.23), 0.05)); // fringe
        }
    }
    o.push(add(towel, 0.08));
    o.extend(trim);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    // left arm: reaches out with the ladle
    let (sh, hand) = (b.p(3.0, 0.1, 13.8), b.p(5.0, -4.3, 13.9));
    let ax = (bowl() + UP * 0.35 - hand).unit();
    let r = cfg.pick(0.42, 0.52);
    let out = (b.dir(0.4, 0.3, -1.0) - ax * ax.dot(b.dir(0.4, 0.3, -1.0))).unit();
    let (e, w) = two_bone(sh, hand + out * (r + 0.6) - ax * 0.75, 3.6, 3.5, b.dir(0.7, 0.4, -1.0));
    let mut o = arm(cfg, sh, e, w);
    o.push(add(Cone(w, hand + out * (r + 0.4), 0.66, 0.62), 0.2));
    o.extend(grip(cfg, hand, ax, out, r, 1.05, 1.0));
    let end = bowl() + UP * 0.35 - ax * 1.1;
    o.push(add(curve(&[hand - ax * 2.3 + UP * 0.35, hand, end], &[r + 0.12, r, r]), 0.0));
    // the bowl, tipped away from him
    let m = Local(bowl(), rot(38.0, 22.0, 0.0), 1.0);
    o.push(add(Clip(m.ell([0.0, 0.0, 0.35], [1.45, 1.45, 1.5]), m.cuboid([0.0, 0.0, -1.0], [2.0, 2.0, 1.5], 0.02), 0.08), 0.12));
    o.push(sub(m.ell([0.0, 0.0, 0.75], [1.0, 1.0, 0.85]), 0.05));
    o.push(add(hoop(m.p(0.0, 0.0, 0.42), m.dir(0.0, 0.0, 1.0), 1.27, cfg.pick(0.27, 0.42)), 0.05));

    // right arm: whisk raised beside the head
    let (sh, hand) = (b.p(-3.0, 0.1, 13.8), b.p(-5.7, -1.2, 16.2));
    let ax = b.dir(-0.28, 0.3, 1.0);
    let out = (b.dir(-0.5, 0.1, -0.35) - ax * ax.dot(b.dir(-0.5, 0.1, -0.35))).unit();
    let (e, w) = two_bone(sh, hand + out * (r + 0.5) - ax * 0.95, 3.5, 3.4, b.dir(-1.0, 0.2, -1.2));
    o.extend(arm(cfg, sh, e, w));
    o.push(add(Cone(w, hand + out * (r + 0.4), 0.68, 0.62), 0.2));
    let r = 0.6;
    o.extend(grip(cfg, hand, ax, out, r, 1.05, 1.0));
    o.extend(whisk(cfg, hand, ax, r));
    o
}

/// Bundle of birch twigs, tied over the hand, leaves lapping toward the tips.
fn whisk(cfg: &Cfg, c: V3, ax: V3, r: f64) -> Vec<Op> {
    let m = basis(ax, UP + v(0.0, -1.0, 0.0));
    let mut rng = Rng::new(383);
    let mut o = vec![
        add(Cone(c - ax * 2.0, c + ax * 1.8, r, r), 0.0),
        add(union![0.6; Cone(c + ax * 1.6, c + ax * 3.2, 0.65, 1.15), Ellipsoid(c + ax * 4.3, v(1.6, 1.15, 2.1), m)], 0.1),
    ];
    for a in round(cfg.choose(6, 0), 0.3) {
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(add(Cone(c - ax * 2.35 + d * 0.38, c - ax * 1.5 + d * 0.42, 0.25, 0.25), 0.04)); // cut twigs
    }
    for t in [1.35, 1.75] {
        o.push(add(hoop(c + ax * t, ax, 0.68, cfg.pick(0.27, 0.4)), 0.04));
    }
    let rows = cfg.choose(6, 4);
    for i in 0..rows {
        let t = i as f64 / (rows - 1) as f64;
        let n = cfg.choose([7, 9, 10, 9, 7, 4][i.min(5)], [6, 7, 6, 3][i.min(3)]);
        let rad = interp(t, &[(0.0, 0.85), (0.4, 1.45), (0.75, 1.2), (1.0, 0.45)]);
        for a in round(n, 0.45 * i as f64) {
            let d = m.0[0] * (a.cos() * 1.15) + m.0[1] * (a.sin() * 0.85);
            let q = c + ax * (2.5 + 3.4 * t) + d * rad;
            // a leaf stands off the bundle, point outward and up
            let y = (ax * (1.0 + rng.uniform(-0.15, 0.25)) + d.unit() * (0.75 - 0.3 * t)).unit();
            let n = (d.unit() - y * y.dot(d.unit())).unit();
            let s = cfg.pick(1.0, 1.25);
            let lm = M3([y.cross(n), n, y]) * rot(0.0, 0.0, rng.uniform(-20.0, 20.0));
            o.push(add(Ellipsoid(q + y * 0.35, v(0.56 * s, cfg.pick(0.32, 0.45), 0.92 * s), lm), 0.04));
            if !cfg.fdm {
                o.push(sub(Cone(q + n * 0.36 - y * 0.2, q + n * 0.3 + y * 1.0, 0.07, 0.04), 0.03)); // midrib
            }
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![add(Cone(stand().p(0.0, 0.2, 15.0), l.p(0.0, 0.5, -1.0), 1.5, 1.4), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (0.0, 0.0), (0.45, 0.52), 0.0));
    for s in [-1.0, 1.0] {
        // eyes shut: full lids with the lashes in an upward arc; brows lifted; round cheeks
        o.push(add(l.ell([s * 0.74, -1.78, 0.04], [0.6, 0.6, 0.52]), 0.05));
        o.push(sub(l.tube(&[[s * 0.32, -2.22, -0.12], [s * 0.74, -2.42, 0.12], [s * 1.18, -2.18, -0.12]], &[0.12, 0.17, 0.12]), 0.03));
        o.push(add(l.tube(&[[s * 0.3, -2.12, 0.62], [s * 0.8, -2.12, 0.86], [s * 1.38, -1.72, 0.5]], &[cfg.pick(0.27, 0.34), cfg.pick(0.22, 0.32)]), 0.05));
        o.push(add(l.ell([s * 1.1, -1.7, -0.72], [0.56, 0.48, 0.42]), 0.18));
        // moustache, turned up
        o.extend(lock(cfg, &l, &[[s * 0.12, -2.35, -0.92], [s * 0.75, -2.35, -1.08], [s * 1.35, -2.0, -1.0], [s * 1.75, -1.75, -0.7]], [0.0, 0.2, 1.0], 0.16, 2, (0.29, 0.25), 0.08));
    }
    // beard round the jaw, broad and short, wet at the points
    let n = cfg.choose(13, 8);
    for (i, a) in linspace(-86.0, 86.0, n).enumerate() {
        let (s, c) = f64::to_radians(a).sin_cos();
        let j = i as f64;
        let drop = 1.7 * c + 0.25 * (j * 2.1).sin();
        let p = [[1.75 * s, 0.1 - 1.65 * c, -1.45 - 0.35 * c], [1.85 * s, -0.05 - 2.05 * c, -2.2 - 0.3 * c], [1.45 * s, -0.2 - 2.15 * c, -2.75 - drop]];
        o.extend(lock(cfg, &l, &p, [c, s, 0.0], 0.24, 2, (0.42, 0.28), 0.12));
    }
    // hair at the nape
    let n = cfg.choose(11, 7);
    for a in linspace(105.0, 255.0, n) {
        let (s, c) = f64::to_radians(a).sin_cos();
        o.extend(lock(cfg, &l, &[[1.75 * s, 0.15 - 1.9 * c, 0.7], [1.95 * s, 0.15 - 2.1 * c, -0.6], [1.75 * s, 0.25 - 1.95 * c, -1.75]], [c, s, 0.0], 0.2, 2, (0.36, 0.27), 0.1));
    }
    o.extend(hat(cfg, &l));
    o
}

/// Felt hat: a tall bell with a bent tip and a turned, stitched brim.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let h = Local(l.p(0.0, 0.15, 1.15), l.r * rot(-6.0, 0.0, 0.0), 1.0);
    let felt = Noise3::new(0.8, 5);
    let crown = move |p: V3| {
        let q = h.r.inv(p - h.c);
        let z = q[2].clamp(-0.2, 4.4);
        // the axis bends back and to his left near the tip
        let k = (z / 4.4).max(0.0).powi(2);
        let (x, y) = (q[0] - 1.1 * k, q[1] - 0.9 * k);
        let edge = interp(z, &[(-0.2, 2.42), (0.8, 2.3), (1.8, 1.98), (2.8, 1.5), (3.7, 0.98), (4.4, 0.62)]);
        let dent = 0.12 * (-((z - 2.5) / 0.5).powi(2)).exp() * (1.0 + (2.0 * y.atan2(x)).sin());
        smax((x.hypot(y) - edge + dent) * 0.85, (q[2] - 4.35).max(-0.2 - q[2]), 0.5) + 0.03 * felt.at(p)
    };
    let e = V3::splat(6.0);
    let mut o = vec![add(Func(crown, h.c - e, h.c + e), 0.0)];
    let rim = |r: f64, z: f64, n: usize| -> Vec<V3> {
        linspace(0.0, TAU, n).map(|a: f64| h.p(r * a.cos(), r * a.sin() * 1.02, z + 0.16 * (3.0 * a + 0.5).sin())).collect()
    };
    // brim rolled up against the crown
    for (r, z, w) in [(2.45, 0.05, 0.5), (2.6, 0.45, 0.42), (2.62, 0.8, cfg.pick(0.32, 0.42))] {
        o.push(add(Tube::new(&rim(r, z, 41), &[w; 41], true), 0.12));
    }
    if !cfg.fdm {
        let (a, b) = (rim(2.98, 0.75, 33), rim(3.02, 0.25, 33));
        for i in 0..32 {
            o.push(sub(Cone(a[i], b[i], 0.09, 0.09), 0.03)); // blanket stitch
        }
        // seams of the four panels
        for a in round(4, 0.785) {
            let p: Vec<[f64; 3]> = [(1.0, 2.26), (1.8, 1.98), (2.8, 1.5), (3.7, 0.98)].map(|(z, r): (f64, f64)| {
                let k = (z / 4.4).powi(2);
                [1.1 * k + r * a.cos(), 0.9 * k + r * a.sin(), z]
            }).into();
            o.push(add(h.tube(&p, &[0.2]), 0.06));
        }
    }
    if !cfg.fdm {
        // loop to hang it by
        o.push(add(hoop(h.p(1.15, 0.95, 4.65), h.dir(0.6, -0.8, 0.0), 0.42, 0.27), 0.08));
    }
    o
}

/// Seal on its belly in the snow, chin up, eyes shut, a folded towel on its head.
fn seal(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.1, -5.0, 1.1), rot(0.0, 0.0, -14.0), 1.0);
    let mut o = vec![add(union![0.9;
        l.ell_r([0.0, 0.6, 1.5], [2.3, 2.9, 1.8], rot(-8.0, 0.0, 0.0)),
        l.cone([0.0, -1.2, 2.1], [0.0, -2.1, 3.7], 1.65, 1.3),
        l.cone([0.0, 2.2, 1.2], [0.2, 4.6, 0.75], 1.5, 0.6),
    ], 0.1)];
    let h = Local(l.p(0.0, -2.5, 4.5), l.r * rot(-10.0, 5.0, 10.0), 1.0);
    o.push(add(union![0.4; h.ell([0.0, 0.0, 0.0], [1.6, 1.6, 1.4]), h.ell([0.0, -1.1, -0.35], [0.95, 0.85, 0.72])], 0.5));
    for s in [-1.0, 1.0] {
        // muzzle pads, smile, shut eyes
        o.push(add(h.ell([s * 0.42, -1.72, -0.38], [0.52, 0.42, 0.4]), 0.08));
        o.push(sub(h.tube(&[[0.0, -2.05, -0.62], [s * 0.45, -1.98, -0.82], [s * 0.95, -1.5, -0.62], [s * 1.12, -1.25, -0.38]], &[0.12, 0.12, 0.09]), 0.04));
        o.push(sub(h.tube(&[[s * 0.45, -1.52, 0.15], [s * 0.8, -1.36, 0.4], [s * 1.18, -1.07, 0.15]], &[cfg.pick(0.17, 0.2)]), 0.03));
        if !cfg.fdm {
            for (x, z) in [(0.45, -0.25), (0.75, -0.3), (0.6, -0.5)] {
                o.push(sub(h.sphere([s * x, -2.14 + 0.3 * (x - 0.42), z], 0.1), 0.02)); // whisker pits
            }
        }
        // fore flipper spread on the snow, hind flippers together
        let f = Local(l.p(s * 1.9, -1.0, 0.85), l.r * rot(0.0, s * 14.0, s * 38.0), 1.0);
        o.push(add(f.ell([s * 0.1, -0.7, 0.0], [0.8, 1.6, 0.45]), 0.25));
        let g = Local(l.p(0.2, 4.7, 0.8), l.r * rot(12.0, 0.0, s * -24.0), 1.0);
        o.push(add(g.ell([0.0, 0.9, 0.05], [0.75, 1.35, cfg.pick(0.42, 0.5)]), 0.2));
        if !cfg.fdm {
            for x in [-0.32, 0.05, 0.4] {
                o.push(sub(f.tube(&[[s * 0.1 + x, -1.0, 0.45], [s * 0.1 + x * 1.2, -2.2, 0.28]], &[0.09]), 0.05));
                o.push(sub(g.tube(&[[x * 0.7, 0.9, 0.46], [x * 1.1, 2.1, 0.3]], &[0.09]), 0.05));
            }
        }
    }
    o.push(add(h.ell([0.0, -2.02, -0.08], [0.32, 0.26, 0.22]), 0.05)); // nose
    // rolls in the neck
    for (y, z) in [(-0.55, 3.0), (-0.1, 2.75)] {
        o.push(sub(l.tube(&[[-1.75, y - 0.9, z - 0.3], [-1.2, y + 0.65, z + 0.55], [0.0, y + 1.15, z + 0.9], [1.2, y + 0.65, z + 0.55], [1.75, y - 0.9, z - 0.3]], &[0.06, 0.16, 0.06]), 0.18));
    }
    // folded towel, corners hanging
    let t = Local(h.p(0.0, 0.15, 1.55), h.r * rot(6.0, -4.0, 12.0), 1.0);
    let lt = cfg.pick(0.36, 0.42);
    for i in 0..2 {
        let z = -0.1 + 1.75 * lt * i as f64;
        let k = 0.06 * i as f64;
        let sag = move |p: V3| {
            let q = t.r.inv(p - t.c);
            let d = q[2] - z + 0.13 * q[0] * q[0];
            let x = (q[0].abs() - 1.45 + k).max((q[1].abs() - 1.1 + k).max(d.abs() - lt));
            x * 0.8
        };
        o.push(add(Func(sag, t.c - V3::splat(2.6), t.c + V3::splat(2.6)), 0.05));
    }
    o
}

/// Staved bucket with a rope handle, full of water.
fn bucket(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(0.9, -7.6, DECK - 0.1), rot(0.0, 0.0, 20.0), 1.0);
    let n = cfg.pick(12.0, 8.0);
    let groove = cfg.pick(0.09, 0.07);
    let staves = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let edge = 1.45 + 0.14 * q[2] - groove * (-(((a * n / TAU).rem_euclid(1.0) - 0.5) / 0.09).powi(2)).exp();
        smax((r - edge) * 0.9, (q[2] - 2.9).max(-q[2]), 0.1)
    };
    let mut o = vec![add(Func(staves, l.c - v(2.2, 2.2, 0.2), l.c + v(2.2, 2.2, 3.2)), 0.03)];
    o.push(sub(Disc(l.p(0.0, 0.0, 2.35), l.p(0.0, 0.0, 3.6), 1.32, 0.05), 0.03));
    for r in [0.45, 0.95] {
        if !cfg.fdm {
            o.push(add(hoop(l.p(0.1, 0.0, 2.33), UP, r, 0.11), 0.06)); // ripples
        }
    }
    for z in [0.65, 2.0] {
        o.push(add(hoop(l.p(0.0, 0.0, z), UP, 1.47 + 0.14 * z, cfg.pick(0.24, 0.34)), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([s * 1.8, 0.0, 2.95], [0.3, 0.45, 0.65], 0.15), 0.06)); // ears
    }
    let rope: Vec<[f64; 3]> = vec![[-1.95, 0.0, 3.2], [-1.75, -1.1, 3.1], [-0.9, -1.75, 2.95], [0.0, -1.95, 2.85], [0.9, -1.75, 2.95], [1.75, -1.1, 3.1], [1.95, 0.0, 3.2]];
    o.push(add(l.tube(&rope, &[cfg.pick(0.32, 0.45)]), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = deck(cfg);
    ops.extend(stove(cfg));
    ops.extend(body(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    ops.extend(seal(cfg));
    ops.extend(bucket(cfg));
    ops.extend(steam(cfg));
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.045); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    let mut built: Built = finish(cfg, f, DIAM)?.into();
    built.info.push(("height", head_frame().p(1.1, 0.9, 5.6)[2] - H));
    Ok(built)
}
