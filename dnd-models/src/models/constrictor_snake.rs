//! Constrictor Snake, Large, 50 mm base: it has caught a crocodile at the water's edge. The coils close round the
//! trunk, the snake's head rears over it, and the plover on the crocodile's snout goes on picking its teeth.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, interp, linspace, rot, smoothstep, v, UP, V3};
use crate::kits::limbs::{limb_swell, FlatCone};
use crate::kits::place::{two_bone, Local};
use crate::kits::sweep::{scales, Sweep};
use crate::kits::undead::{spline, taper};
use crate::noise::{hide, Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 580;
/// Top of the base.
const H: f64 = 3.6;

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

// ------------------------------------------------------------------ the crocodile

/// From the tip of the tail to the neck.
fn croc() -> Sweep {
    let b = v(0.0, -0.22, 1.0);
    let pts = [
        (a(9.6, 17.4, 6.4), v(0.0, 0.3, 1.0)),
        (a(15.6, 14.2, 2.9), v(0.0, 0.2, 1.0)),
        (a(18.9, 8.2, 1.8), UP),
        (a(17.4, 2.2, 2.3), UP),
        (a(12.4, -0.4, 3.5), b),
        (a(6.0, -0.4, 4.6), b),
        (a(0.0, 0.2, 5.1), b),
        (a(-5.6, -0.3, 4.9), b),
        (a(-9.6, -2.0, 5.0), b),
        (a(-12.2, -4.0, 5.7), UP),
    ];
    let sec = [
        [0.0, 0.5, 0.6], [0.12, 0.7, 1.1], [0.3, 1.35, 1.75], [0.45, 2.2, 2.3], [0.56, 3.3, 2.8], [0.7, 3.9, 3.1], [0.82, 3.6, 3.0], [0.91, 2.8, 2.6],
        [1.0, 2.4, 2.1],
    ];
    Sweep::new(&pts, &sec, [0.5, 1.0])
}

/// The crocodile's head: snout along -y, z up.
fn croc_head() -> Local {
    Local::new(a(-12.4, -4.2, 6.0), rot(0.0, 0.0, -46.0) * rot(-20.0, 0.0, 0.0), 1.04)
}
/// Its lower jaw, hanging from the hinge.
fn croc_jaw() -> Local {
    let k = croc_head();
    Local::new(k.p(0.0, 0.0, -0.7), k.r * rot(35.0, 0.0, 0.0), k.s)
}

/// A jaw: (y, z, half width, half height) from the hinge to the tip.
fn jaw(k: &Local, rows: &[[f64; 4]], cap: f64) -> Sweep {
    let len = rows[0][0] - rows[rows.len() - 1][0];
    let pts: Vec<_> = rows.iter().map(|r| (k.p(0.0, r[0], r[1]), k.dir(0.0, 0.0, 1.0))).collect();
    let sec: Vec<_> = rows.iter().map(|r| [(rows[0][0] - r[0]) / len, r[2] * k.s, r[3] * k.s]).collect();
    Sweep::new(&pts, &sec, [cap * k.s, cap * k.s])
}

/// An eye in its socket under a brow: center, the way it looks, up, radius.
fn eye(cfg: &Cfg, c: V3, look: V3, up: V3, r: f64, det: &mut Vec<Op>) {
    let m = basis(look, up);
    det.push(sub(Sphere(c + look * (0.7 * r), 0.95 * r), 0.15));
    det.push(add(Sphere(c, r), 0.03));
    det.push(sub(Cuboid(c + look * (1.05 * r), v(cfg.pick(0.14, 0.2), 0.62 * r, 0.3), 0.08, m), 0.03));
    let arc = |t0: f64, t1: f64, q: f64| -> Vec<V3> { linspace(t0, t1, 9).map(|t: f64| c + m * v(q * t.cos(), q * t.sin(), 0.32 * r)).collect() };
    let (up, low) = (cfg.pick(0.3, 0.42), cfg.pick(0.24, 0.38));
    det.push(add(taper(&arc(-0.1, PI + 0.1, 1.05 * r), up, up), 0.1));
    det.push(add(taper(&arc(PI, TAU, 1.02 * r), low, low), 0.1));
}

/// Half width of the crocodile's snout at y.
fn snout(y: f64) -> f64 {
    interp(-y, &[0.0, 1.5, 3.2, 5.0, 7.0, 8.4, 9.8], &[2.35, 2.55, 2.1, 1.8, 1.35, 1.5, 1.05])
}

fn croc_head_ops(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let (k, j) = (croc_head(), croc_jaw());
    let up = [
        [1.6, 0.1, 2.2, 1.7], [0.0, 0.25, 2.35, 1.5], [-1.5, 0.35, 2.55, 1.3], [-3.2, 0.2, 2.1, 1.0], [-5.0, 0.1, 1.8, 0.85],
        [-7.0, 0.05, 1.35, 0.75], [-8.4, 0.1, 1.5, 0.85], [-9.8, 0.05, 1.05, 0.7],
    ];
    let low = [[1.2, -0.5, 2.0, 1.1], [0.0, -0.35, 2.3, 0.95], [-3.0, -0.35, 1.95, 0.72], [-6.0, -0.3, 1.45, 0.62], [-8.2, -0.25, 1.3, 0.66], [-9.4, -0.2, 0.95, 0.58]];
    let mut o = vec![
        add(jaw(&k, &up, 0.5), 0.3),
        add(jaw(&j, &low, 0.5), 0.3),
        add(k.ell([0.0, 1.3, -1.3], [1.9, 2.2, 1.6]), 0.7), // throat
        add(k.cuboid_r([0.0, 0.2, 1.25], [1.7, 1.5, 0.45], 0.35, rot(0.0, 0.0, 0.0)), 0.4), // skull table
        add(j.ell([0.0, -3.4, 0.25], [1.05, 3.4, 0.5]), 0.25), // tongue
    ];
    let mut det = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([2.0 * s, 0.5, -0.6], [0.95, 1.6, 1.3], rot(15.0, 0.0, 0.0)), 0.4)); // jaw muscle
        o.push(add(k.sphere([1.3 * s, -1.75, 1.45], 1.0), 0.35)); // the bump of the eye
        o.push(add(k.vine(&[[1.3 * s, -2.5, 1.35], [1.05 * s, -4.4, 0.95], [0.7 * s, -6.6, 0.75], [0.6 * s, -8.6, 0.8]], &[0.45, 0.36, 0.33, 0.33]), 0.25));
        // lips in waves, and the skin at the corner of the mouth
        let wave = |y: f64| 0.16 * (y * 1.75).sin();
        let lip: Vec<_> = linspace(-0.4, -9.7, 16).map(|y| [s * (snout(y) - 0.12), y, wave(y) - 0.12]).collect();
        o.push(add(k.vine(&lip, &[cfg.pick(0.36, 0.42); 16]), 0.12));
        let lip: Vec<_> = linspace(-0.2, -9.1, 16).map(|y| [s * (snout(y - 0.3) - 0.22), y, wave(y + 1.0) - 0.1]).collect();
        o.push(add(j.vine(&lip, &[cfg.pick(0.36, 0.42); 16]), 0.12));
        o.push(add(Tube::new(&[k.p(2.2 * s, -1.0, -0.2), k.p(2.1 * s, -0.55, -0.9), j.p(2.1 * s, -1.1, 0.0)], &[0.5; 3], false), 0.3));
        let look = k.dir(s, -0.35, 0.3).unit();
        eye(cfg, k.p(1.6 * s, -1.95, 1.55), look, k.dir(0.0, 0.0, 1.0), 0.85, &mut det);
        // nostrils on their knob
        det.push(add(k.ell([0.42 * s, -9.1, 0.8], [0.5, 0.62, 0.42]), 0.15));
        det.push(sub(k.sphere([0.45 * s, -9.35, 1.2], cfg.pick(0.24, 0.26)), 0.05));
        // teeth: big and small in turn, the upper ones outside the lower
        let n = cfg.choose(9, 6);
        for i in 0..n {
            let u = f64::from(i) / f64::from(n - 1);
            let y = -2.0 - 7.5 * u;
            let big = 0.75 + 0.25 * (y * 1.75 + PI).sin();
            let (r0, r1) = (cfg.pick(0.4, 0.5), cfg.pick(0.27, 0.42));
            let x = s * (snout(y) - 0.25);
            det.push(add(k.cone([x, y, wave(y) - 0.2], [x * 1.02, y - 0.05, wave(y) - 0.3 - 1.25 * big], r0, r1), 0.05));
            let y = y + 0.4;
            let x = s * (snout(y) - 0.42);
            det.push(add(j.cone([x, y, 0.0], [x, y, 0.15 + 1.15 * big], r0, r1), 0.05));
        }
        // horny knobs behind the eye and along the jaw
        for (x, y, z, r) in [(1.3, 1.5, 1.65, 0.5), (0.45, 1.7, 1.75, 0.5), (2.6, 0.9, 0.3, 0.45), (2.7, 0.2, -0.5, 0.42), (2.55, 1.4, -0.7, 0.42)] {
            det.push(add(k.sphere([x * s, y, z], r), 0.12));
        }
    }
    // ridges of the palate and across the bridge of the nose
    for y in [-3.0, -4.2, -5.4, -6.6] {
        det.push(add(k.cone([-0.55, y, 0.92 + 0.03 * y], [0.55, y, 0.92 + 0.03 * y], cfg.pick(0.26, 0.36), cfg.pick(0.26, 0.36)), 0.15));
    }
    (o, det)
}

struct Leg {
    /// Share of the length of the trunk.
    at: f64,
    side: f64,
    foot: V3,
    pole: V3,
    toes: V3,
    r: f64,
}

fn leg_ops(cfg: &Cfg, t: &Sweep, l: &Leg, o: &mut Vec<Op>, det: &mut Vec<Op>) {
    let (c, m, r) = t.at(l.at * t.len());
    let root = c + m.0[0] * (l.side * r[0] * 0.7) - UP * 0.5;
    let ankle = l.foot + UP * 0.75;
    let d = (ankle - root).len();
    let (l1, l2) = ((0.58 * d).max(3.6), (0.58 * d).max(3.4));
    let (knee, _) = two_bone(root, ankle, l1, l2, l.pole);
    let r = l.r;
    o.push(add(limb_swell(&[root, root.lerp(knee, 0.5), knee], &[r * 1.25, r, r * 0.72], 8, &[(0.4, 0.1 * r)]), 0.8));
    o.push(add(limb_swell(&[knee, knee.lerp(ankle, 0.5), ankle], &[r * 0.76, r * 0.7, r * 0.56], 8, &[(0.3, 0.08 * r)]), 0.3));
    let across = l.toes.cross(UP).unit();
    o.push(add(Ellipsoid(l.foot + UP * 0.4 + l.toes * 0.5, v(1.1, 0.65, 1.3), basis(l.toes, UP)), 0.35));
    let n = cfg.choose(5, 4);
    for i in 0..n {
        let w = (f64::from(i) / f64::from(n - 1) - 0.5) * 115f64.to_radians();
        let d = l.toes * w.cos() + across * w.sin();
        let q = |s: f64, z: f64| l.foot + d * s + UP * z;
        let len = 2.5 - 0.5 * w.abs();
        let (r0, r1) = (cfg.pick(0.5, 0.6), cfg.pick(0.4, 0.55));
        o.push(add(Tube::new(&[q(0.4, 0.55), q(0.55 * len, 0.85), q(len, 0.3)], &[r0 * 1.1, r0, r1], false), 0.18));
        let claw = spline(&[q(len - 0.05, 0.42), q(len + 0.55, 0.42), q(len + 1.0, -0.15)], 4);
        det.push(add(taper(&claw, cfg.pick(0.38, 0.52), cfg.pick(0.28, 0.45)), 0.05));
    }
}

/// Square plates in rows: 1 in the middle, 0 in the grooves.
fn plates((s, x, y): (f64, f64, f64), n: f64, pitch: f64) -> f64 {
    let a = (s / pitch).rem_euclid(1.0) - 0.5;
    let b = (x.atan2(y) / TAU * n).rem_euclid(1.0) - 0.5;
    smoothstep(0.5, 0.3, a.abs().max(b.abs()))
}

fn build_croc(cfg: &Cfg, t: &Sweep, snake: &Field, vox: f64) -> Field {
    let mut o = vec![add(t.clone(), 0.0)];
    let (h, det) = croc_head_ops(cfg);
    o.extend(h);
    let mut claws = Vec::new();
    let legs = [
        Leg { at: 0.915, side: 1.0, foot: a(-7.6, -10.4, 0.1), pole: v(0.6, -0.7, 0.9), toes: v(-0.35, -1.0, 0.0).unit(), r: 1.35 },
        Leg { at: 0.92, side: -1.0, foot: a(-13.4, 4.4, 0.4), pole: v(0.3, 0.7, 0.9), toes: v(-0.9, 0.5, 0.0).unit(), r: 1.35 },
        Leg { at: 0.60, side: 1.0, foot: a(7.4, -10.0, 0.1), pole: v(0.5, -0.6, 1.0), toes: v(-0.2, -1.0, 0.0).unit(), r: 1.7 },
        Leg { at: 0.58, side: -1.0, foot: a(9.0, 8.2, 0.5), pole: v(0.4, 0.6, 1.0), toes: v(-0.3, 1.0, 0.0).unit(), r: 1.7 },
    ];
    for l in &legs {
        leg_ops(cfg, t, l, &mut o, &mut claws);
    }
    let mut f = Field::new(v(-24.5, -24.5, H - 0.7), v(24.5, 24.5, H + 17.0), vox);
    f.apply_ops(&o);
    let (skin, k, n) = (hide(cfg.pick(0.8, 1.05), SEED), croc_head(), t.len());
    let hp = k.p(0.0, -4.5, 0.0);
    f.ripple(1.0, |p| {
        let q = t.coords(p);
        let hull = smoothstep(1.35, 1.0, q.1.hypot(q.2)) * smoothstep(n + 0.3, n - 1.5, q.0);
        let head = smoothstep(7.0, 5.0, (p - hp).len());
        hull * (0.08 - cfg.pick(0.18, 0.2) * plates(q, 22.0, 1.12)) + 0.065 * (1.0 - hull) * (1.0 - 0.6 * head) * skin(p)
    });
    // armor of the back: rows of keeled plates, running into the double and then the single crest of the tail
    let mut s = 0.03 * n;
    while s < 0.97 * n {
        let (c, m, _) = t.at(s);
        let u = s / n;
        let rows: &[f64] = if u < 0.26 { &[0.0] } else if u < 0.5 { &[-0.42, 0.42] } else { &[-0.95, -0.55, -0.18, 0.18, 0.55, 0.95] };
        let rows: &[f64] = if cfg.fdm && u >= 0.5 { &[-0.8, -0.27, 0.27, 0.8] } else { rows };
        let tall = interp(u, &[0.0, 0.1, 0.26, 0.45, 0.55, 1.0], &[0.9, 1.25, 1.5, 1.15, 0.6, 0.6]);
        for w in rows {
            let Some(p) = f.surface_point(c, m.0[0] * w.sin() + m.0[1] * w.cos(), 5.5).filter(|p| snake.sample(*p) > 0.35) else { continue };
            let d = (f.normal(p) - m.0[2] * 0.35).unit();
            let w = cfg.pick(0.5, 0.62);
            f.add(FlatCone::new(p - d * 0.35, p + d * tall, w, cfg.pick(0.32, 0.48), cfg.pick(0.8, 1.05), m.0[2]).rounded(cfg.pick(0.15, 0.3)), 0.14);
        }
        s += 1.12 * if cfg.fdm { 1.25 } else { 1.0 };
    }
    f.apply_each(&det);
    f.apply_each(&claws);
    f
}

// ------------------------------------------------------------------ the snake

/// From the tip of the tail in the water, round the crocodile, to the back of the head.
fn snake(t: &Sweep) -> Sweep {
    let n = t.len();
    let mut pts = vec![
        (a(-5.4, -19.8, 1.0), UP),
        (a(-1.6, -21.0, 0.7), UP),
        (a(3.2, -19.0, 0.9), UP),
        (a(7.4, -16.6, 1.2), UP),
        (a(12.6, -15.0, 1.5), UP),
        (a(16.4, -10.8, 1.6), v(0.2, -0.1, 1.0)),
    ];
    // two and a half turns: from the near side under the belly, up behind and over the back
    let (from, to, step) = (-35.0, -900.0, 26);
    for i in 0..=step {
        let u = f64::from(i) / f64::from(step);
        let (s, c) = f64::to_radians(from + (to - from) * u).sin_cos();
        let (p, m, r) = t.at(n * (0.535 + 0.355 * u));
        let gap = 2.3;
        let q = p + m.0[0] * (c * (r[0] + gap)) + m.0[1] * (s * (r[1] + gap));
        pts.push((q, (m.0[0] * c + m.0[1] * s).unit()));
    }
    pts.extend([
        (a(-8.8, 6.8, 10.8), v(-0.3, 1.0, 0.1)),
        (a(-6.6, 7.8, 16.4), v(0.2, 1.0, 0.25)),
        (a(-3.4, 5.4, 21.2), v(0.5, 0.7, 0.7)),
        (a(-2.0, 1.2, 23.4), v(0.35, 0.2, 1.0)),
        (a(-3.4, -3.0, 22.8), v(0.0, -0.2, 1.0)),
        (a(-5.2, -5.2, 21.8), v(-0.1, -0.2, 1.0)),
    ]);
    let sec = [
        [0.0, 0.5, 0.5], [0.05, 0.9, 0.85], [0.12, 1.5, 1.45], [0.2, 2.2, 2.0], [0.28, 2.7, 2.45], [0.5, 3.0, 2.7], [0.72, 2.9, 2.65], [0.84, 2.45, 2.35], [0.93, 1.95, 1.9],
        [1.0, 1.9, 1.75],
    ];
    Sweep::new(&pts, &sec, [0.6, 1.2])
}

/// The snake's head: snout along -y, z up.
fn head() -> Local {
    Local::new(a(-5.4, -5.6, 21.8), rot(0.0, 0.0, -30.0) * rot(4.0, 0.0, 0.0), 1.62)
}
fn head_jaw() -> Local {
    let k = head();
    Local::new(k.p(0.0, 0.2, -0.55), k.r * rot(50.0, 0.0, 0.0), k.s)
}

/// Half width of the snake's upper jaw at y.
fn lip(y: f64) -> f64 {
    interp(-y, &[0.0, 1.5, 3.2, 4.8, 6.0, 6.6], &[1.85, 2.1, 1.7, 1.3, 0.92, 0.5])
}

fn head_ops(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let (k, j) = (head(), head_jaw());
    let up = [[1.2, 0.0, 1.25, 1.1], [0.0, 0.1, 1.85, 1.15], [-1.5, 0.15, 2.1, 1.05], [-3.2, 0.1, 1.7, 0.9], [-4.8, 0.0, 1.3, 0.75], [-6.0, -0.05, 0.95, 0.62]];
    let low = [[0.6, -0.2, 1.5, 0.75], [-0.6, -0.25, 1.85, 0.7], [-2.2, -0.25, 1.75, 0.6], [-4.0, -0.2, 1.3, 0.54], [-5.6, -0.15, 0.85, 0.5]];
    let mut o = vec![
        add(jaw(&k, &up, 0.7), 0.3),
        add(jaw(&j, &low, 0.6), 0.3),
        add(k.ell([0.0, 0.5, -0.85], [1.35, 1.5, 0.95]), 0.6), // throat
        // the mouth is hollow behind the teeth
        sub(k.ell([0.0, -3.1, -0.8], [1.15, 2.6, 0.72]), 0.2),
        sub(j.ell([0.0, -2.9, 0.5], [1.1, 2.3, 0.5]), 0.2),
    ];
    let mut det = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.35 * s, -0.4, -0.15], [0.95, 1.7, 1.05], rot(10.0, 0.0, 8.0 * s)), 0.4)); // jaw muscle
        // lips, and the skin stretched between the jaws
        let line: Vec<_> = linspace(-0.6, -6.4, 12).map(|y| [s * (lip(y) - 0.1), y, -0.2]).collect();
        o.push(add(k.vine(&line, &[cfg.pick(0.32, 0.38); 12]), 0.12));
        let line: Vec<_> = linspace(-0.5, -5.9, 12).map(|y| [s * (lip(y - 0.5) - 0.12), y, 0.0]).collect();
        o.push(add(j.vine(&line, &[cfg.pick(0.32, 0.38); 12]), 0.12));
        for (b, r) in [(-1.35, 0.4), (-0.75, 0.48), (-0.2, 0.55)] {
            let mid = k.p(1.72 * s, b + 0.35, -0.95);
            o.push(add(Tube::new(&[k.p(1.85 * s, b - 0.3, -0.2), mid, j.p(1.75 * s, b - 0.3, 0.0)], &[r; 3], false), 0.25));
        }
        // eye under its brow
        let look = k.dir(s, -0.5, 0.3).unit();
        eye(cfg, k.p(1.24 * s, -3.3, 0.45), look, k.dir(0.0, 0.0, 1.0), 0.85, &mut det);
        det.push(add(k.vine(&[[0.95 * s, -4.6, 0.45], [1.2 * s, -3.7, 0.88], [1.36 * s, -2.8, 0.92], [1.5 * s, -1.7, 0.6]], &[0.2, 0.26, 0.28, 0.22].map(|r| f64::max(r, cfg.pick(0.0, 0.36)))), 0.15));
        // the stripe from the eye to the corner of the mouth
        det.push(sub(k.vine(&[[1.75 * s, -2.5, 0.35], [2.15 * s, -1.4, 0.15], [2.15 * s, -0.2, 0.0]], &[0.12, 0.17, 0.14]), 0.05));
        // heat pits in the lip, nostril
        for y in [-3.4, -4.2, -5.0, -5.7] {
            let y = if cfg.fdm { -3.6 + (y + 3.4) * 1.05 } else { y };
            det.push(sub(k.sphere([s * (lip(y) + 0.2), y, -0.05], cfg.pick(0.17, 0.2)), 0.04));
        }
        det.push(sub(k.sphere([0.62 * s, -6.1, 0.5], cfg.pick(0.18, 0.2)), 0.04));
        // teeth, curved back into the mouth
        let n = cfg.choose(7, 4);
        for i in 0..n {
            let u = f64::from(i) / f64::from(n - 1);
            let y = -2.1 - 4.0 * u;
            let l = 0.75 + 0.5 * u;
            let (r0, r1) = (cfg.pick(0.26, 0.4), cfg.pick(0.18, 0.34));
            let x = s * (lip(y) - 0.2);
            det.push(add(k.vine(&[[x, y, -0.2], [x * 0.98, y - 0.1, -0.2 - 0.6 * l], [x * 0.93, y + 0.22, -0.2 - 1.15 * l]], &[r0, 0.5 * (r0 + r1), r1]), 0.05));
            let y = y + 0.5;
            let x = s * (lip(y - 0.5) - 0.2);
            det.push(add(j.vine(&[[x, y, 0.0], [x * 0.98, y - 0.1, 0.55 * l], [x * 0.93, y + 0.2, 1.05 * l]], &[r0, 0.5 * (r0 + r1), r1]), 0.05));
        }
    }
    // forked tongue out over the lower lip
    let line = spline(&[j.p(0.0, -1.2, 0.0), j.p(0.0, -3.4, 0.45), j.p(0.0, -5.4, 0.75), j.p(0.1, -7.0, 0.5), j.p(0.2, -8.0, 0.7)], 6);
    det.push(add(taper(&line, 0.6, cfg.pick(0.42, 0.55)), 0.06));
    for s in [-1.0, 1.0] {
        let f = spline(&[j.p(0.2, -7.8, 0.65), j.p(0.2 + 0.45 * s, -8.6, 1.0), j.p(0.2 + 0.95 * s, -9.2, 1.7)], 5);
        det.push(add(taper(&f, cfg.pick(0.4, 0.53), cfg.pick(0.33, 0.5)), 0.05));
    }
    (o, det)
}

fn build_snake(cfg: &Cfg, t: &Sweep, vox: f64) -> Field {
    let (h, det) = head_ops(cfg);
    let mut o = vec![add(t.clone(), 0.0)];
    o.extend(h);
    let mut f = Field::new(v(-24.5, -24.5, H - 0.7), v(24.5, 24.5, H + 26.0), vox);
    f.apply_ops(&o);
    // blotches in two staggered rows down the back: (distance along the body, side, radii)
    let n = t.len();
    let mut rng = Rng::new(SEED + 3);
    let mut spots = Vec::new();
    let (mut s, mut side) = (7.0, 1.0);
    while s < n - 2.5 {
        let r = t.at(s).2[0];
        spots.push((s, side * 0.62 * r, (0.62 * r + rng.uniform(-0.08, 0.08), 0.52 * r)));
        side = -side;
        s += 0.78 * r + rng.uniform(0.0, 0.25);
    }
    let (skin, k) = (hide(cfg.pick(0.55, 0.9), SEED + 4), head());
    let hp = k.p(0.0, -3.4, -1.5);
    f.ripple(1.0, |p| {
        let q = t.round_coords(p);
        let head = smoothstep(6.5 * k.s, 4.6 * k.s, (p - hp).len()).max(smoothstep(n - 0.8, n, q.0));
        let r = t.at(q.0).2[0];
        // broad plates under the belly, scales above
        let belly = smoothstep(-0.55, -0.72, q.2);
        let plate = smoothstep(0.5, 0.36, ((q.0 / 1.15).rem_euclid(1.0) - 0.5).abs());
        let scale = cfg.pick(scales(q, 24.0, 0.74), scales(q, 16.0, 1.15));
        let across = q.1.atan2(q.2) * r;
        let spot = spots.iter().map(|(s, x, e)| ((q.0 - s) / e.0).hypot((across - x) / e.1)).fold(9.0, f64::min);
        let ring = smoothstep(0.26, 0.1, (spot - 1.0).abs());
        let lift = smoothstep(1.0, 0.85, spot);
        let body = belly * (0.05 - 0.15 * plate) + (1.0 - belly) * (0.07 - cfg.pick(0.17, 0.19) * scale * (1.0 - 0.45 * lift.max(ring)) + cfg.pick(0.17, 0.2) * ring - 0.15 * lift);
        (1.0 - head) * body + 0.05 * head * skin(p)
    });
    f.apply_each(&det);
    f
}

// ------------------------------------------------------------------ the bird, the bank and the water

/// The plover on the crocodile's snout, bending down over the edge to a tooth.
fn plover(cfg: &Cfg) -> Vec<Op> {
    let h = croc_head();
    let at = h.p(0.1, -7.2, 0.75);
    let k = Local::new(at + UP * 2.3, rot(0.0, 0.0, 14.0) * rot(24.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.1, 0.3], [1.2, 1.75, 1.2]), 0.0),
        add(k.ell([0.0, -1.3, 0.35], [0.85, 0.95, 0.85]), 0.4),
        add(k.sphere([0.0, -2.35, 0.2], 0.98), 0.25),
        add(FlatCone::new(k.p(0.0, 1.2, 0.5), k.p(0.0, 3.3, 1.0), 0.75, 0.6, cfg.pick(0.7, 1.0), k.dir(1.0, 0.0, 0.0)).rounded(0.2), 0.3),
        // beak
        add(k.cone([0.0, -3.0, 0.0], [0.0, -4.5, -0.85], cfg.pick(0.42, 0.55), cfg.pick(0.26, 0.45)), 0.08),
    ];
    for s in [-1.0, 1.0] {
        // folded wing with three long feathers
        o.push(add(k.ell_r([1.0 * s, 0.35, 0.45], [0.42, 1.6, 0.85], rot(-6.0, 0.0, 6.0 * s)), 0.08));
        for i in 0..cfg.choose(3, 1) {
            let z = 0.75 - 0.42 * f64::from(i);
            o.push(add(k.cone([1.22 * s, 0.6, z], [0.75 * s, 2.5 - 0.3 * f64::from(i), z + 0.1], 0.3, cfg.pick(0.26, 0.42)), 0.04));
        }
        o.push(sub(k.sphere([0.98 * s, -2.6, 0.42], 0.34), 0.05));
        o.push(add(k.sphere([0.78 * s, -2.6, 0.42], 0.3), 0.02));
        // legs straight down to the snout
        let hip = k.p(0.5 * s, 0.3, -0.6);
        let foot = h.p(0.1 + 0.55 * s, -7.2, 0.6);
        o.push(add(rod(hip, foot, cfg.pick(0.38, 0.52)), 0.12));
        for x in [-0.55, 0.0, 0.55] {
            o.push(add(rod(foot + h.dir(0.0, 0.0, 0.15), foot + h.dir(x, -0.85, 0.12), cfg.pick(0.27, 0.42)), 0.08));
        }
    }
    o
}

/// A leaf of a water lily: center, radius, the way its notch points.
fn pad(cfg: &Cfg, x: f64, y: f64, r: f64, notch: f64) -> [Op; 2] {
    let t = cfg.pick(0.62, 0.7);
    let c = a(x, y, 0.35);
    let leaf = move |p: V3| {
        let q = p - c;
        let (d, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let edge = 0.22 * smoothstep(0.7 * r, r, d);
        let vein = 0.12 * smoothstep(0.35, 0.1, ((w * 9.0 / TAU).rem_euclid(1.0) - 0.5).abs() * d * TAU / 9.0) * smoothstep(0.3, 1.0, d);
        ((q[2] - edge).abs() - 0.5 * t - vein).max(d - r) * 0.85
    };
    let n = v(notch.to_radians().cos(), notch.to_radians().sin(), 0.0);
    let wedge = move |p: V3| {
        let q = p - c;
        let along = q.dot(n);
        (q.dot(n.cross(UP)).abs() - 0.42 * along).max(0.25 - along)
    };
    let e = v(r + 0.3, r + 0.3, 1.0);
    [add(Func(leaf, c - e, c + e), 0.05), sub(Func(wedge, c - e, c + e), 0.05)]
}

fn plants(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, r, n) in [(19.4, -6.2, 2.5, 200.0), (13.6, -17.4, 2.0, 80.0), (-10.6, -17.8, 2.3, 20.0), (-14.2, -15.6, 1.6, 130.0)] {
        o.extend(pad(cfg, x, y, r, n));
    }
    // the flower
    let c = a(19.6, -5.9, 0.6);
    for (n, tilt, l) in [(cfg.choose(8, 6), 32.0, 1.9), (cfg.choose(5, 3), 62.0, 1.7)] {
        for i in 0..n {
            let w = TAU * f64::from(i) / f64::from(n) + tilt;
            let e = f64::to_radians(tilt);
            let d = v(w.cos() * e.cos(), w.sin() * e.cos(), e.sin());
            let side = v(-w.sin(), w.cos(), 0.0);
            o.push(add(FlatCone::new(c + d * 0.4, c + d * l, 0.52, cfg.pick(0.3, 0.45), cfg.pick(0.62, 1.0), side).rounded(0.2), 0.08));
        }
    }
    // reeds and cattails behind the head
    let mut rng = Rng::new(SEED + 5);
    for i in 0..cfg.choose(15, 9) {
        let w = rng.uniform(0.0, TAU);
        let q = rng.uniform(0.4, 2.6);
        let (dx, dy) = (w.cos(), w.sin());
        let p = a(-12.8 + 1.2 * q * dx, 11.6 + 0.8 * q * dy, -0.2);
        let l = rng.uniform(7.0, 14.5);
        let lean = v(dx, dy, 0.0) * (0.19 * l);
        let line = spline(&[p, p + UP * (0.5 * l) + lean * 0.3, p + UP * l + lean], 7);
        if i % 4 == 0 {
            let r = cfg.pick(0.46, 0.55);
            let top = line[line.len() - 1];
            let d = (top - line[line.len() - 4]).unit();
            o.push(add(taper(&line, r, r), 0.15));
            o.push(add(rod(top - d * 0.4, top + d * 2.2, 0.95), 0.08));
            o.push(add(Cone(top + d * 2.6, top + d * 4.2, cfg.pick(0.42, 0.52), cfg.pick(0.32, 0.5)), 0.08));
        } else {
            // a blade, folded along its middle
            let m = v(-dy, dx, 0.0);
            for (j, s) in line.windows(2).enumerate() {
                let u = 1.0 - j as f64 / line.len() as f64;
                let half = 0.42 + 0.5 * u;
                o.push(add(FlatCone::new(s[0], s[1], half, half - 0.06, cfg.pick(0.66, 1.0), m).rounded(0.25), 0.1));
            }
        }
    }
    // grass on the bank
    for (x, y, n) in [(1.0, 20.6, 6), (-20.4, 6.0, 5), (21.6, -0.6, 4), (-5.0, 11.4, 5), (12.6, 11.2, 5)] {
        for i in 0..cfg.choose(n, 3) {
            let w = TAU * f64::from(i) / f64::from(cfg.choose(n, 3)) + rng.uniform(-0.4, 0.4);
            let (d, l) = (v(w.cos(), w.sin(), 0.0), rng.uniform(1.8, 3.2));
            let p = a(x, y, -0.1) + d * 0.35;
            let line = spline(&[p, p + UP * (0.65 * l) + d * (0.2 * l), p + UP * l + d * (0.6 * l)], 5);
            o.push(add(taper(&line, cfg.pick(0.48, 0.62), cfg.pick(0.32, 0.52)), 0.12));
        }
    }
    o
}

/// A drifted trunk on the bank, one end broken off, the other hollow.
fn log(cfg: &Cfg) -> Vec<Op> {
    let (p, q) = (a(-9.4, 16.0, 2.2), a(5.6, 16.6, 2.6));
    let m = basis(q - p, UP);
    let len = (q - p).len();
    let (bark, knot) = (Noise3::new(1.5, SEED + 6), Noise2::new(1.2, SEED + 7));
    let deep = cfg.pick(0.24, 0.26);
    let wood = move |w: V3| {
        let c = m.inv(w - p);
        let t = c[0].atan2(c[1]);
        let grain = (t * 11.0 + 2.2 * bark.at(v(c[0] * 0.8, c[1] * 0.8, c[2] * 0.28))).sin();
        let side = c[0].hypot(c[1]) - 2.15 - 0.1 * (c[2] * 0.7).sin() + deep * (0.5 - 0.5 * grain).powi(2);
        let end = (c[2] - len + 0.9 * knot.at(c[0] * 1.3, c[1] * 1.3)).max(-c[2] + 0.2 * knot.at(c[0], c[1]));
        side.max(end * 0.75) * 0.8
    };
    let e = V3::splat(3.6);
    let mut o = vec![add(Func(wood, p.min(q) - e, p.max(q) + e), 0.0)];
    let w = m.0[2];
    o.push(sub(Cone(p - w * 1.0, p + w * 2.5, 1.35, 0.9), 0.15));
    // stub of a branch, shelf fungus
    let b = p + w * 9.0;
    o.push(add(Cone(b, b + v(1.0, -0.4, 4.4), 1.05, 0.75), 0.4));
    for (s, r) in [(3.4, 1.5), (5.2, 1.15), (6.6, 0.9)] {
        let c = p + w * s + v(0.0, -1.95, 0.6 + 0.12 * s);
        o.push(add(Ellipsoid(c, v(r, 0.9 * r, cfg.pick(0.42, 0.55)), rot(-8.0, 0.0, 0.0)), 0.08));
    }
    o
}

/// Mud above, water in front, with rings round everything that stands in it.
fn ground(beasts: &Field, r_top: f64) -> impl Fn(V3) -> f64 + Sync {
    let (big, small, shore) = (Noise2::new(3.6, SEED + 8), Noise2::new(1.1, SEED + 9), Noise2::new(5.0, SEED + 10));
    let step = 0.25;
    let n = (2.0 * r_top / step) as usize + 2;
    let rp = r_top - 0.15;
    let deep = 0.3;
    let height: Vec<f64> = (0..n * n)
        .map(|i| {
            let (x, y) = (-r_top + step * (i / n) as f64, -r_top + step * (i % n) as f64);
            let d = beasts.sample(v(x, y, H + 0.3)).clamp(0.0, 20.0);
            let water = smoothstep(0.9, -0.5, y + 1.0 - 0.18 * x + 2.2 * shore.at(x, y));
            let ring = deep * (2.7 * d - 0.6).cos() * (-d / 6.0).exp() + 0.05 * big.at(x, y);
            let mud = 0.6 + 0.9 * smoothstep(3.0, 15.0, y) + 0.3 * big.at(x, y) + 0.1 * small.at(x, y) + 0.45 * (-d / 0.8).exp();
            let z = 0.3 + water * ring + (1.0 - water) * mud;
            -0.15 + (z + 0.15) * ((rp - x.hypot(y)) / 0.9).clamp(0.0, 1.0)
        })
        .collect();
    move |p: V3| {
        let [u, w] = [0, 1].map(|k| ((p[k] + r_top) / step).clamp(0.0, n as f64 - 1.001));
        let (i, j) = (u as usize, w as usize);
        let (s, t) = (u - i as f64, w - j as f64);
        let z = |i: usize, j: usize| height[i * n + j];
        let z = (z(i, j) * (1.0 - s) + z(i + 1, j) * s) * (1.0 - t) + (z(i, j + 1) * (1.0 - s) + z(i + 1, j + 1) * s) * t;
        (p[2] - H - z).max(p[0].hypot(p[1]) - rp)
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.14);
    let trunk = croc();
    let line = snake(&trunk);
    let coils = build_snake(cfg, &line, vox);
    let beast = build_croc(cfg, &trunk, &coils, vox);

    // skin does not melt into skin: every body has its own grid
    let mut all = coils.like();
    all.map_box(beast.lo, v(24.4, 24.4, H + 16.8), |p, d| d.min(beast.sample(p)));
    drop(beast);
    all.merge(&coils);
    drop(coils);
    let mud = ground(&all, r_top);
    let mut o = log(cfg);
    o.extend(plants(cfg));
    let mut scene = all.like();
    scene.apply_ops(&o);
    scene.map_box(v(-24.5, -24.5, H - 0.7), v(24.5, 24.5, H + 3.0), |p, d| d.min(mud(p)));
    let mut bird = all.like();
    bird.apply_ops(&plover(cfg));
    all.merge(&scene);
    all.merge(&bird);
    drop((scene, bird));
    all.map(|p, d| {
        let low = if p[2] < H + 0.45 { p[0].hypot(p[1]) - (r_top - 0.15) } else { f64::NEG_INFINITY };
        d.max(H - 0.6 - p[2]).max(low)
    });
    all.fill_voids();
    let solid = bevel_base(DIAM, cfg).union(&all.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    let crown = head().p(0.0, -1.5, 1.2)[2] - H;
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}
