//! Giant Owl, Large, 50 mm base: a giant rat has stolen an egg out of the nest in the broken stump. The owl comes down on
//! the rim with both wings raised and pins the thief by the tail; her owlet looks on from between her feet.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::foliage::{Bark, Leaf};
use crate::kits::fungus::bracket;
use crate::kits::loft::{self, cord, curve, Loft};
use crate::kits::parts::small_skull;
use crate::kits::plumage::Plume;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, Cone, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const SEED: u64 = 1937;
/// Axis of the stump and height of its rim.
const STUMP: V3 = v(0.6, 4.6, 0.0);
const RIM: f64 = 8.0;
/// Where the talons hold the tail of the rat, on a root.
const PIN: V3 = v(-5.2, -8.6, 4.3);

/// Small feather of the body.
fn small(cfg: &Cfg, p: V3, d: V3, n: V3, len: f64, w: f64) -> Plume {
    let mut q = Plume::new(p, d, n, len, w, cfg.pick(0.34, 0.54));
    (q.cup, q.barbs, q.shaft) = (0.35 * w, cfg.pick(0.05, 0.0), (0.12, 0.2));
    q
}

/// Raised wing on side x. The flight feathers fan round from the hand (upward) to the elbow (downward), three rows of
/// coverts over them on both faces.
fn wing(cfg: &Cfg, f: &mut Field, x: f64, rng: &mut Rng) {
    let joints =
        [v(3.8, 1.0, 22.6), v(8.6, 4.6, 25.0), v(13.2, 1.6, 31.4), v(15.6, 2.4, 35.0)].map(|q| v(x * q[0], q[1], q[2]));
    // place along the arm (0 shoulder, 1 elbow, 2 wrist, 3 fingertip), angle of the feathers from straight up, length
    let bone = |s: f64| {
        let i = (s as usize).min(2);
        joints[i].lerp(joints[i + 1], s - i as f64)
    };
    let dir = |s: f64| {
        let a = interp(s, &[0.0, 1.0, 2.0, 3.0], &[176.0, 164.0, 112.0, 16.0]).to_radians();
        v(x * a.sin(), interp(s, &[0.0, 1.0, 2.0, 3.0], &[0.45, 0.4, 0.3, 0.1]), a.cos()).unit()
    };
    let back = |d: V3| v(-0.25 * x, 1.0, 0.0).perp(d);
    let long = |s: f64| interp(s, &[0.0, 1.0, 1.9, 2.4, 2.8, 3.0], &[7.2, 9.4, 10.6, 11.8, 12.2, 10.8]);
    let th = cfg.pick(0.36, 0.6);
    let places = linspace(0.35, 1.0, 4).chain(linspace(1.13, 1.95, 7)).chain(linspace(2.08, 3.0, 10));
    for s in places {
        let (p, d) = (bone(s), dir(s));
        // no farther out than the base
        let mut len = long(s);
        while (p + d * len)[0].hypot((p + d * len)[1]) > 24.0 {
            len -= 0.1;
        }
        let w = interp(s, &[0.0, 2.0, 3.0], &[1.5, 1.45, 1.1]);
        let mut q = Plume::new(p, d, back(d), len, w, th).rolled(-0.2 * x);
        (q.sag, q.barbs, q.shaft) = (0.5, cfg.pick(0.07, 0.0), (cfg.pick(0.2, 0.12), 0.34));
        q.bars = (cfg.pick(0.06, 0.1), 3.0);
        f.add(q, 0.05);
    }
    let arm = curve(&joints, 14);
    let rs: Vec<f64> = linspace(0.0, 1.0, 14).map(|t| interp(t, &[0.0, 0.33, 0.7, 1.0], &[2.1, 1.6, 1.25, 0.8])).collect();
    f.add(cord(&arm, &rs), 0.4);
    for face in [1.0, -1.0] {
        for (row, (len, w, lift, n)) in
            [(5.4, 1.15, 0.75, 19), (3.7, 1.0, 1.15, 18), (2.5, 0.9, 1.45, 17)].into_iter().enumerate()
        {
            for i in 0..n {
                let s = 0.25 + 2.7 * (i as f64 + 0.5 * (row % 2) as f64) / n as f64;
                let (p, d) = (bone(s), dir(s));
                let nr = back(d) * face;
                let lift =
                    lift * interp(s, &[0.0, 1.0, 2.0, 3.0], &[1.25, 1.1, 0.9, 0.55]) + if face > 0.0 { 0.7 } else { 0.0 };
                // the flight feathers bow to the rear
                let low = if face > 0.0 { 1.2 } else { 0.45 };
                let from = p + nr * lift - d * 0.5;
                let l = len * rng.uniform(0.93, 1.07) * if s > 2.5 { 0.85 } else { 1.0 };
                f.add(small(cfg, from, d - nr * (lift - low) / len, nr, l, w).rolled(-0.15 * x * face), 0.08);
            }
        }
        // the leading edge: two rows of short feathers over the bone
        for i in 0..24 {
            let s = 0.1 + 2.8 * i as f64 / 23.0;
            let (p, d) = (bone(s), dir(s));
            let nr = back(d) * face;
            let r = interp(s, &[0.0, 1.0, 2.1, 3.0], &[2.0, 1.55, 1.2, 0.75]);
            let n = (nr * 0.8 - d * 0.6).unit();
            f.add(small(cfg, p + n * (r - 0.15), d.perp(n) + n * 0.15, n, 2.4, 0.85), 0.1);
        }
    }
    for i in 0..22 {
        // crest of the arm, feathers lying toward the hand
        let s = 0.12 + 2.75 * i as f64 / 21.0;
        let along = (bone(s + 0.05) - bone(s - 0.05)).unit();
        let n = (v(0.0, 0.25, 0.0) - dir(s)).perp(along);
        let r = interp(s, &[0.0, 1.0, 2.1, 3.0], &[2.0, 1.55, 1.2, 0.75]);
        f.add(small(cfg, bone(s) + n * (r - 0.1), along + n * 0.16, n, 2.1, 0.95), 0.08);
    }
    // alula
    for (o, l) in [(0.0, 4.6), (0.45, 3.6)] {
        let (p, along) = (bone(1.9), (joints[3] - joints[2]).unit());
        let n = v(-0.8 * x, -0.6, 0.3).perp(along);
        f.add(small(cfg, p + n * (1.05 + 0.4 * o), along + n * 0.03, n, l, 0.8), 0.12);
    }
}

/// Trunk, tail and the feathers in rings from the rump to the neck.
fn body(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let line = [
        (v(0.0, 8.6, 13.0), 1.8, 1.4, 1.4),
        (v(0.0, 6.0, 15.6), 3.7, 3.1, 3.0),
        (v(0.0, 3.0, 18.8), 4.7, 4.3, 4.4),
        (v(0.0, 0.2, 22.0), 4.9, 4.2, 4.6),
        (v(0.0, -2.6, 25.0), 4.0, 3.8, 3.6),
        (v(0.0, -4.4, 27.0), 3.6, 3.6, 3.2),
    ];
    let trunk = Loft::new(&line, v(0.0, 0.7, 0.7), 28);
    f.add(trunk.clone(), 0.3);
    for i in 0..9 {
        // tail, spread and pressed on the back of the stump
        let a = (i as f64 - 4.0) / 4.0;
        let (p, e) = (v(1.1 * a, 7.4, 13.8 - 0.1 * a.abs()), v(6.0 * a, 15.2 - 1.9 * a * a, 7.4 + 0.8 * a * a));
        let mut q = Plume::new(p, e - p, v(0.25 * a, 0.7, 0.7), (e - p).len(), 1.25, cfg.pick(0.38, 0.55)).rolled(-0.12);
        (q.sag, q.barbs, q.bars) = (0.4, cfg.pick(0.07, 0.0), (cfg.pick(0.06, 0.1), 2.6));
        f.add(q, 0.06);
    }
    let mut coat = Vec::new();
    for r in 0..15 {
        let q = trunk.station(0.05 + 0.92 * r as f64 / 14.0);
        let n = interp(r as f64, &[0.0, 4.0, 10.0, 14.0], &[11.0, 19.0, 21.0, 17.0]).round() as usize;
        for j in 0..n {
            let a = TAU * (j as f64 + 0.5 * (r % 2) as f64) / n as f64;
            let d = q.s * a.sin() + q.u * a.cos();
            let Some(p) = f.surface_point(q.c, d, 5.6) else { continue };
            let l = rng.uniform(2.9, 3.4);
            // along the skin, also where the body widens toward the tail
            let n = f.normal(p);
            let lie = (v(rng.uniform(-0.1, 0.1), 0.0, 0.0) - q.t).perp(n);
            coat.push(small(cfg, p - n * 0.25, lie + n * 0.22, n, l, 1.02));
        }
    }
    coat.into_iter().rev().for_each(|q| f.add(q, 0.07));
}

/// Feathered leg from the hip over the knee to the ankle, four toes round `hold`, each with a long hooked talon.
fn leg(cfg: &Cfg, f: &mut Field, [hip, knee, ankle]: [V3; 3], toes: [(V3, V3); 4], rng: &mut Rng) {
    f.add(Cone(hip, knee, 2.7, 1.6), 0.6);
    f.add(Cone(knee, ankle, 1.7, 1.05), 0.5);
    let mut coat = Vec::new();
    for (a, b, ra, rb, rows, n) in [(knee, ankle, 1.7, 1.05, 5, 10), (hip, knee, 2.7, 1.6, 5, 13)] {
        let t = (b - a).unit();
        let (s, u) = (v(1.0, 0.0, 0.0).perp(t), v(1.0, 0.0, 0.0).perp(t).cross(t));
        for r in (0..rows).rev() {
            for i in 0..n {
                let w = (r as f64 + 0.3) / rows as f64;
                let q = TAU * (i as f64 + 0.5 * (r % 2) as f64) / n as f64;
                let d = s * q.cos() + u * q.sin();
                let l = rng.uniform(1.9, 2.4);
                coat.push(small(cfg, a.lerp(b, w) + d * (ra + (rb - ra) * w - 0.25), t + d * 0.12, d, l, 0.75));
            }
        }
    }
    coat.into_iter().for_each(|q| f.add(q, 0.07));
    f.add(Sphere(ankle, 1.15), 0.3);
    for (end, tip) in toes {
        let mid = ankle.lerp(end, 0.55) + UP * 0.55;
        f.add(cord(&[ankle, mid, end], &[0.85, 0.78, 0.72]), 0.15);
        for k in 0..4 {
            // scutes on top of the toe
            let c = mid.lerp(end, k as f64 / 3.5);
            f.add(Ellipsoid(c + UP * 0.6, v(0.42, 0.42, 0.24), M3::ID), 0.08);
        }
        let bend = end.lerp(tip, 0.45) + UP * 0.75 + (end - ankle).with_z(0.0).unit() * 0.35;
        f.add(cord(&[end, bend, tip], &[0.62, 0.5, cfg.pick(0.27, 0.5)]), 0.05);
    }
}

/// The head, turned to the thief: skull, facial disc with its ruff, eyes under a scowl, bill, ear tufts.
fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let k = Local { c: v(-0.3, -6.6, 29.0), r: rot(0.0, 7.0, -10.0) * rot(14.0, 0.0, 0.0), s: 1.0 };
    let to = |q: V3| k.r * q;
    f.add(k.ball(v(0.0, 0.0, 0.0), v(5.0, 4.3, 4.6)), 0.8);
    let mut coat = Vec::new();
    for r in 0..9 {
        // crown and nape, from the face to the back
        let polar = (28.0 + 17.0 * r as f64).to_radians();
        let n = (20.0 * polar.sin()).round() as usize;
        for i in 0..n {
            let a = TAU * (i as f64 + 0.5 * (r % 2) as f64) / n as f64;
            if r < 3 && a.sin() < 0.1 {
                continue; // the disc
            }
            let d = to(v(polar.sin() * a.cos(), -polar.cos(), polar.sin() * a.sin()));
            let Some(p) = f.surface_point(k.c, d, 7.0) else { continue };
            let n = f.normal(p);
            let away = to(v(0.0, 1.0, -0.35)).perp(n);
            coat.push(small(cfg, p - n * 0.25, away + n * 0.2, n, rng.uniform(2.2, 2.7), 0.85));
        }
    }
    coat.into_iter().rev().for_each(|q| f.add(q, 0.07));
    for x in [-1.0, 1.0] {
        // ear tufts
        for (j, (l, w)) in [(5.2, 0.95), (4.5, 0.9), (3.5, 0.85)].into_iter().enumerate() {
            let j = j as f64;
            let p = k.p(v(x * (2.3 + 0.35 * j), -2.3 + 0.75 * j, 3.3 - 0.2 * j));
            let d = to(v(x * (0.5 + 0.12 * j), 0.18 + 0.2 * j, 1.0));
            let mut q = small(cfg, p, d, to(v(0.35 * x, -1.0, 0.0)), l, w);
            q.taper = 3.2;
            f.add(q, 0.2);
        }
        // disc
        let eye = v(x * 1.95, 0.0, 0.35);
        f.add(k.ball(v(x * 1.95, -3.0, -0.1), v(2.75, 1.9, 3.5)), 0.35);
        let at = k;
        let rays = move |p: V3| {
            let q = at.inv(p) - eye;
            disc_rays(q[0].hypot(q[2]), q[2].atan2(q[0]))
        };
        let depth = cfg.pick(1.0, 0.6);
        f.sub(Displace(k.ball(v(x * 1.95, -6.0, -0.05), v(2.35, 1.9, 3.0)), move |p| depth * rays(p), 0.12), 0.15);
        for r in 0..2 {
            // ruff: two rows of stiff feathers round the outside of the disc
            for a in linspace(74.0, -118.0, 15 - r).map(f64::to_radians) {
                let (c, s) = (x * a.cos(), a.sin());
                let p = k.p(v(x * 1.95 + 2.45 * c, -3.75 + 0.6 * r as f64, -0.1 + 3.2 * s));
                f.add(small(cfg, p, to(v(c, 0.42 + 0.3 * r as f64, s)), to(v(0.3 * c, -1.0, 0.3 * s)), 1.75, 0.55), 0.06);
            }
        }
        // eye: ball, ring of the iris, pupil
        let e = k.p(v(x * 1.75, -4.0, 0.35));
        let look = to(v(0.12 * x, -1.0, -0.1)).unit();
        f.add(Sphere(e, 1.42), 0.08);
        f.sub(Ring(e + look * 1.17, look, 0.82, cfg.pick(0.13, 0.17)), 0.04);
        f.sub(Sphere(e + look * 1.6, 0.5), 0.03);
        // scowl: brow feathers from the bill up to the tufts
        f.add(k.cone(v(x * 0.4, -4.75, 0.95), v(x * 2.9, -4.2, 2.2), 0.42, 0.36), 0.2);
        for i in (0..7).rev() {
            let u = i as f64 / 6.0;
            let p = k.p(v(x * (0.3 + 2.7 * u), -4.75 + 0.6 * u, 0.95 + 1.35 * u));
            let d = to(v(x * (0.35 + 0.55 * u), 0.5, 1.0 - 0.25 * u));
            f.add(small(cfg, p, d, to(v(0.0, -1.0, 0.5)), 2.3 - 0.5 * u, 0.62), 0.06);
        }
        // bristles beside the bill
        for i in 0..3 {
            let (p, d) = (v(x * 0.55, -5.0, -0.2 - 0.6 * i as f64), v(x * 0.75, 0.15, -0.55 - 0.35 * i as f64));
            f.add(small(cfg, k.p(p), to(d), to(v(0.3 * x, -1.0, 0.0)), 1.6, 0.42), 0.08);
        }
    }
    for (y, z, w) in [(-3.5, 3.0, 0.9), (-4.2, 2.1, 0.8), (-4.7, 1.2, 0.65)] {
        // forehead
        f.add(small(cfg, k.p(v(0.0, y, z)), to(v(0.0, 0.62, 1.0)), to(v(0.0, -1.0, 0.6)), 2.2, w), 0.06);
    }
    // hooked bill, open
    f.add(k.cone(v(0.0, -4.2, 0.5), v(0.0, -5.6, -0.1), 0.95, 0.85), 0.2);
    let hook = [v(0.0, -5.5, 0.0), v(0.0, -6.35, -0.55), v(0.0, -6.6, -1.5), v(0.0, -6.35, -2.35)].map(|q| k.p(q));
    f.add(cord(&hook, &[0.85, 0.75, 0.55, cfg.pick(0.28, 0.5)]), 0.08);
    f.add(k.cone(v(0.0, -4.4, -1.9), v(0.0, -5.45, -2.6), 0.62, cfg.pick(0.38, 0.5)), 0.12);
}

/// Relief of the disc feathers at distance r and angle a from the eye.
fn disc_rays(r: f64, a: f64) -> f64 {
    0.11 * (22.0 * a).sin() * smoothstep(1.0, 1.7, r)
}

/// Broken stump with roots, and the nest in its hollow.
fn stump(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let n = Noise3::new(2.4, SEED);
    let m = Noise3::new(0.8, SEED + 1);
    let deep = cfg.pick(0.5, 0.55);
    let (tall, wall) = (cfg.pick(1.0, 0.55), cfg.pick(5.2, 4.7));
    let trunk = move |p: V3| {
        let q = p - STUMP;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let wob = n.at(p.with_z(0.35 * p[2]));
        let ridge = (11.0 * a + 1.5 * wob + 0.1 * p[2]).sin().abs();
        let plate = (1.0 - (1.1 * p[2] + 2.0 * (11.0 * a / PI).floor() + m.at(p)).sin().abs() / 0.14).clamp(0.0, 1.0);
        let wide = 7.0 + 1.9 * (-p[2] / 2.2).exp() + 0.45 * (3.0 * a + 1.0).cos();
        let side = r - wide + deep * (1.0 - ridge).powf(1.4) + 0.12 * plate + 0.1 * m.at(p);
        // splinters stand up at the back and the sides
        let rear = smoothstep(-0.25, 0.5, a.sin());
        let saw = |w: f64, o: f64| 1.0 - ((a * w + o) / PI).sin().abs();
        let jag = rear * tall * (2.6 * saw(11.0, 0.7).powi(2) + 1.5 * saw(19.0, 0.0)) + 0.2 * m.at(p);
        let top = (p[2] - RIM - jag) * 0.6;
        let hollow = (r - wall - 0.2 * m.at(p)).max(RIM - 1.6 - p[2]);
        (side.max(top).max(-hollow)) * 0.8
    };
    f.add(Func(trunk, STUMP - v(10.0, 10.0, 0.6), STUMP + v(10.0, 10.0, RIM + 4.4)), 0.0);
    let roots: [(&[V3], &[f64]); 6] = [
        (
            &[v(-3.4, 0.0, 5.0), v(-4.9, -5.0, 3.6), v(-5.3, -9.2, 2.6), v(-7.2, -14.0, 1.2), v(-8.6, -18.6, -0.3)],
            &[2.2, 1.9, 1.6, 1.2, 0.6],
        ),
        (&[v(5.6, 0.0, 3.6), v(9.0, -4.0, 1.7), v(13.5, -6.2, 0.7), v(17.0, -10.5, -0.4)], &[2.0, 1.6, 1.1, 0.6]),
        (&[v(6.6, 6.0, 3.4), v(11.2, 7.6, 1.4), v(15.4, 6.6, 0.7), v(20.0, 9.0, -0.4)], &[2.0, 1.5, 1.1, 0.6]),
        (&[v(-5.6, 4.6, 3.6), v(-10.4, 4.0, 1.5), v(-14.6, 6.6, 0.8), v(-20.0, 5.6, -0.4)], &[2.1, 1.6, 1.2, 0.6]),
        (&[v(-3.0, 10.0, 3.0), v(-5.6, 14.4, 1.2), v(-10.4, 18.0, -0.3)], &[1.9, 1.3, 0.6]),
        (&[v(4.0, 10.0, 3.0), v(6.0, 14.6, 1.1), v(5.0, 20.6, -0.3)], &[1.9, 1.3, 0.6]),
    ];
    for (i, (pts, rs)) in roots.into_iter().enumerate() {
        f.add(Bark::new(cfg, pts, rs, SEED + 10 + i as u64, 7, 0.3), 0.7);
    }
    // nest: twigs laid round the front of the hollow
    let c = v(0.2, 0.9, RIM - 0.3);
    f.add(Ring(c, UP, 3.5, 1.15), 0.3);
    for i in 0..cfg.choose(110, 60) {
        let (a, b) = (TAU * i as f64 * 0.618, rng.uniform(-0.9, 3.3));
        let (o, t) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let p = c + o * (3.5 + 1.2 * b.cos()) + UP * (1.2 * b.sin());
        let d = (t + o * rng.uniform(-0.3, 0.4) + UP * rng.uniform(-0.3, 0.3)).unit() * rng.uniform(1.0, 2.1);
        f.add(rod(p - d, p + d, cfg.pick(0.3, 0.5)), 0.04);
    }
    f.add(Ellipsoid(v(2.0, 0.3, RIM + 0.75), v(1.25, 1.2, 1.6), rot(25.0, 30.0, 0.0)), 0.05);
}

/// The owlet: a ball of down with a flat, wide-eyed face, its bill open.
fn owlet(cfg: &Cfg, f: &mut Field) {
    let k = Local { c: v(-0.8, -0.3, RIM + 2.7), r: rot(-6.0, 6.0, -10.0), s: 1.0 };
    f.add(k.ball(v(0.0, 0.3, -1.7), v(1.75, 1.6, 1.9)), 0.1);
    f.add(k.ball(v(0.0, 0.0, 0.5), v(1.95, 1.5, 1.6)), 0.3);
    let t = cfg.pick(0.32, 0.5);
    for (z, w, n) in [(-2.2, 1.65, 11), (-1.3, 1.6, 11), (-0.4, 1.5, 11), (1.0, 1.75, 11), (1.75, 1.2, 8)] {
        // tufts of down, not on the face
        for i in 0..n {
            let a = TAU * (i as f64 + z) / n as f64;
            if z > -0.5 && a.sin() < -0.45 {
                continue;
            }
            let d = v(a.cos(), 0.85 * a.sin(), 0.0);
            let (p, n) = (k.p(d * w + v(0.0, 0.1, z)), k.r * (d + UP * 0.2));
            let mut q = Plume::new(p, k.r * (d * 0.5 - UP), n, 1.2, 0.52, t);
            (q.taper, q.shaft) = (2.0, (0.0, 0.2));
            f.add(q, 0.12);
        }
    }
    for x in [-1.0, 1.0] {
        // disc, eye with a wide pupil
        f.add(k.ball(v(x * 0.78, -1.05, 0.55), v(0.98, 0.6, 1.15)), 0.12);
        f.sub(k.ball(v(x * 0.8, -1.95, 0.55), v(0.76, 0.5, 0.9)), 0.08);
        f.add(k.sphere(v(x * 0.76, -1.12, 0.62), 0.56), 0.03);
        f.sub(k.sphere(v(x * 0.74, -1.74, 0.62), 0.3), 0.03);
        f.add(k.cone(v(x * 1.05, -0.5, 1.7), v(x * 1.45, -0.4, 2.2), 0.4, cfg.pick(0.27, 0.45)), 0.15);
        // stubby wing
        f.add(k.ball(v(x * 1.65, 0.0, -1.3), v(0.5, 0.85, 1.1)), 0.15);
    }
    f.add(k.cone(v(0.0, -1.3, 0.35), v(0.0, -1.85, -0.2), 0.34, cfg.pick(0.26, 0.45)), 0.05);
    f.add(k.cone(v(0.0, -1.2, -0.6), v(0.0, -1.6, -0.75), 0.34, cfg.pick(0.27, 0.45)), 0.05);
}

/// The thief: up on its hind legs in mid-stride, the egg in its arms, screaming, held back by its tail.
fn rat(cfg: &Cfg, f: &mut Field) {
    let k = Local { c: v(3.4, -15.0, 0.2), r: rot(0.0, 0.0, -24.0), s: 1.0 };
    let q = |x: f64, y: f64, z: f64| k.p(v(x, y, z));
    let spine = [
        (q(-3.3, 0.0, 2.7), 1.2, 1.1, 1.1),
        (q(-2.0, 0.0, 3.1), 2.0, 1.8, 1.8),
        (q(-0.2, 0.0, 4.2), 2.0, 1.75, 1.8),
        (q(1.3, 0.0, 5.7), 1.65, 1.5, 1.5),
        (q(2.2, 0.0, 7.0), 1.35, 1.25, 1.25),
    ];
    let mut pelt = f.like();
    pelt.add(Loft::new(&spine, UP, 16), 0.0);
    for (y, knee, heel, toe) in [
        (-1.0, v(-0.2, -1.9, 1.9), v(-2.1, -1.9, 0.65), v(-0.1, -2.1, 0.45)),
        (1.0, v(-2.4, 1.9, 1.5), v(-4.4, 1.7, 1.3), v(-3.6, 1.8, 0.4)),
    ] {
        // haunch, shank, long foot
        pelt.add(Cone(q(-2.0, y * 1.1, 3.0), k.p(knee), 1.6, 1.05), 0.4);
        pelt.add(Cone(k.p(knee), k.p(heel), 0.85, 0.55), 0.2);
        f.add(cord(&[k.p(heel), k.p(heel.lerp(toe, 0.6)), k.p(toe)], &[0.55, 0.52, 0.48]), 0.1);
        for s in [-0.55, 0.0, 0.55] {
            let e = toe + v(0.85, s, -0.12);
            f.add(Cone(k.p(toe), k.p(e), 0.36, cfg.pick(0.28, 0.48)), 0.06);
        }
    }
    // the egg, and arms round it
    let egg = q(2.55, -0.75, 3.7);
    let tilt = k.r * rot(12.0, 24.0, 0.0);
    f.add(
        Func(
            move |p: V3| {
                let w = tilt.inv(p - egg);
                let r = 1.62 * (1.0 - 0.09 * w[2]);
                (v(w[0] / r, w[1] / r, w[2] / 2.1).len() - 1.0) * 1.5
            },
            egg - V3::splat(2.6),
            egg + V3::splat(2.6),
        ),
        0.0,
    );
    for (y, elbow, hand) in [(-1.0, v(1.5, -2.7, 3.9), v(3.3, -2.35, 3.5)), (1.0, v(2.2, 1.9, 4.2), v(3.9, 0.45, 3.0))] {
        pelt.add(Cone(q(1.3, y * 1.2, 5.4), k.p(elbow), 0.85, 0.6), 0.25);
        pelt.add(Cone(k.p(elbow), k.p(hand), 0.55, 0.45), 0.1);
        for i in 0..4 {
            let e = hand + v(0.85 - 0.12 * i as f64, -0.1 * y + 0.35, 0.75 - 0.5 * i as f64);
            f.add(Cone(k.p(hand), k.p(e), 0.34, cfg.pick(0.27, 0.48)), 0.05);
        }
    }
    // head, thrown up and toward the viewer
    let h = Local { c: q(2.75, -0.2, 7.9), r: k.r * rot(0.0, 0.0, 52.0) * rot(-14.0, 0.0, 0.0), s: 1.0 };
    pelt.add(h.ball(v(0.0, 0.0, 0.0), v(1.45, 1.65, 1.35)), 0.4);
    pelt.add(h.cone(v(0.0, -0.9, 0.05), v(0.0, -3.1, 0.1), 1.05, 0.55), 0.3);
    let n = Noise3::new(0.7, SEED + 8);
    pelt.ripple(0.5, |p| {
        let l = k.inv(p);
        // short locks lying toward the tail
        let s = (5.2 * l[1] + 3.0 * n.at(p)).sin() * (2.4 * (l[0] - 0.6 * l[2]) + 2.6 * n.at(p * 0.8)).sin();
        0.1 * s + 0.05 * n.at(p * 1.7)
    });
    f.merge(&pelt);
    f.add(h.cone(v(0.0, -0.9, -1.0), v(0.0, -2.4, -1.75), 0.62, cfg.pick(0.36, 0.5)), 0.12); // jaw
    f.add(h.sphere(v(0.0, -3.5, 0.2), 0.45), 0.1);
    for x in [-1.0, 1.0] {
        f.add(h.cone(v(x * 0.2, -3.05, -0.3), v(x * 0.2, -3.05, -1.1), cfg.pick(0.27, 0.42), cfg.pick(0.24, 0.42)), 0.03);
        f.add(h.sphere(v(x * 0.85, -1.15, 0.65), 0.45), 0.05);
        f.sub(h.sphere(v(x * 1.08, -1.5, 0.75), 0.16), 0.03);
        // cupped ear, laid back
        let (c, m) = (v(x * 1.35, 0.75, 1.35), rot(-20.0, x * 32.0, x * 28.0));
        f.add(h.ell(c, v(1.15, cfg.pick(0.42, 0.66), 1.25), m), 0.12);
        f.sub(h.ell(c + v(x * 0.12, cfg.pick(-0.5, -0.72), 0.05), v(0.78, 0.42, 0.88), m), 0.08);
        if !cfg.fdm {
            for i in 0..3 {
                let i = i as f64;
                f.add(h.cone(v(x * 0.4, -2.9, -0.05), v(x * 1.35, -2.5 + 0.35 * i, 0.3 - 0.4 * i), 0.3, 0.26), 0.05);
            }
        }
    }
    // tail: taut up to the talons, then curling free
    let tail = [
        q(-3.2, 0.0, 2.9),
        q(-5.6, 0.6, 3.7),
        PIN + v(0.4, -0.6, 0.15),
        PIN + v(-0.8, 2.0, 0.6),
        v(-9.0, -6.0, 3.2),
        v(-11.4, -8.4, 1.5),
        v(-11.0, -11.6, 0.6),
        v(-13.4, -12.6, 0.5),
    ];
    let rs = [0.85, 0.72, 0.62, 0.58, 0.54, 0.5, 0.45, 0.4].map(|r| cfg.pick(r, f64::max(r, 0.55)));
    let line = curve(&tail, 60);
    let radii: Vec<f64> =
        linspace(0.0, 7.0, 60).map(|u| interp(u, &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0], &rs)).collect();
    for i in 0..59 {
        f.add(Cone(line[i], line[i + 1], radii[i] + if i % 2 == 0 { 0.05 } else { 0.0 }, radii[i + 1]), 0.02);
    }
}

/// Leaf mold, leaves, toadstools, a pellet with a small skull in it.
fn ground(cfg: &Cfg, g: &mut Field, r_top: f64, rng: &mut Rng) {
    let (a, b) = (Noise2::new(4.5, SEED), Noise2::new(0.9, SEED + 1));
    let height = |x: f64, y: f64| 0.4 + 0.35 * a.at(x, y) + 0.12 * b.at(x, y);
    loft::ground(g, r_top, &height);
    let mut leaves = 0;
    while leaves < 46 {
        let (q, r) = (rng.uniform(0.0, TAU), 22.6 * rng.uniform(0.12, 1.0).sqrt());
        let p = v(r * q.cos(), r * q.sin(), 0.0);
        let p = p.with_z(height(p[0], p[1]));
        if (p - v(4.0, -15.6, 0.0)).with_z(0.0).len() < 4.4 || (p - STUMP).with_z(0.0).len() < 8.6 {
            continue;
        }
        let d = rng.uniform(0.0, TAU);
        let up = v(rng.uniform(-0.16, 0.16), rng.uniform(-0.16, 0.16), 1.0);
        let l = rng.uniform(2.2, 3.5);
        if (p + v(d.cos(), d.sin(), 0.0) * l).with_z(0.0).len() < 23.4 {
            g.add(Leaf::new(p + UP * 0.12, v(d.cos(), d.sin(), 0.1), up, l, 0.3 * l, cfg.pick(0.32, 0.52), 0.12 * l), 0.05);
            leaves += 1;
        }
    }
    let mut ops = Vec::new();
    for (x, y, s) in [
        (12.6, 1.2, 1.7),
        (14.6, 2.6, 1.25),
        (12.4, 3.4, 1.0),
        (-13.2, 0.4, 1.4),
        (-15.0, 1.8, 1.0),
        (9.2, 15.4, 1.5),
        (10.8, 14.0, 1.0),
    ] {
        ops.extend(mushroom(cfg, v(x, y, 0.2), v(0.12, -0.1, 1.0), s));
    }
    for (a, z, r) in [(28.0, 4.4, 1.5), (40.0, 5.9, 1.15), (16.0, 6.1, 1.0), (196.0, 5.0, 1.3), (208.0, 6.3, 1.0)] {
        let d = v(f64::cos(f64::to_radians(a)), f64::sin(f64::to_radians(a)), 0.0);
        bracket(cfg, STUMP + d * 7.2 + UP * z, d, r, &mut ops);
    }
    // pellet
    let n = Noise3::new(0.7, SEED + 9);
    let c = v(-15.2, -7.6, 1.0);
    g.add(Displace(Ellipsoid(c, v(2.3, 1.3, 1.15), rot(0.0, 0.0, 35.0)), move |p| 0.22 * n.at(p), 0.22), 0.1);
    ops.extend(small_skull(cfg, c + v(-0.4, -0.7, 1.0), -20.0, -10.0, 12.0, 0.5, false, None));
    for (p, d) in [(v(1.4, 0.4, 0.8), v(1.4, 0.7, 0.5)), (v(-1.6, -1.0, 0.4), v(-1.3, -1.0, 0.2))] {
        ops.push(add(rod(c + p, c + p + d, cfg.pick(0.32, 0.5)), 0.05));
        ops.push(add(Sphere(c + p + d, cfg.pick(0.45, 0.6)), 0.08));
    }
    g.apply_each(&ops);
    for (x, y, r) in [(17.6, -3.0, 1.3), (-6.0, 20.2, 1.2), (15.6, 13.6, 1.0), (10.6, -19.0, 0.9)] {
        g.add(Ellipsoid(v(x, y, 0.4), v(r, 0.8 * r, 0.65 * r), rot(8.0, 5.0, x * 13.0)), 0.15);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    let mut rng = Rng::new(SEED);
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r, -r, -0.6), v(r, r, 47.6), cfg.vox(0.14));
    body(cfg, &mut f, &mut rng);
    let toes = |a: V3, reach: [(f64, f64, f64); 4]| {
        reach.map(|(deg, l, z)| {
            let d = v(deg.to_radians().sin(), -deg.to_radians().cos(), 0.0);
            let e = (a + d * l).with_z(z);
            (e, e + d * 0.9 - UP * 1.5)
        })
    };
    let rim = v(5.4, -1.0, RIM + 1.7);
    let on_rim =
        toes(rim, [(-22.0, 2.7, RIM + 0.6), (14.0, 2.9, RIM + 0.6), (58.0, 2.6, RIM + 0.4), (188.0, 1.9, RIM + 0.6)]);
    leg(cfg, &mut f, [v(2.7, 1.6, 18.0), v(5.0, -1.2, 14.0), rim], on_rim, &mut rng);
    let pin = PIN + v(-0.2, 0.5, 2.0);
    let on_tail = toes(
        pin,
        [(-34.0, 2.5, PIN[2] + 0.4), (4.0, 2.8, PIN[2] + 0.7), (42.0, 2.4, PIN[2] + 0.3), (176.0, 2.0, PIN[2] + 1.0)],
    );
    leg(cfg, &mut f, [v(-2.7, 0.8, 18.2), v(-4.6, -5.0, 14.0), pin], on_tail, &mut rng);
    for x in [-1.0, 1.0] {
        wing(cfg, &mut f, x, &mut rng);
    }
    head(cfg, &mut f, &mut rng);
    let mut g = f.like();
    ground(cfg, &mut g, r_top, &mut rng);
    stump(cfg, &mut g, &mut rng);
    owlet(cfg, &mut g);
    rat(cfg, &mut g);
    figure(loft::finish(cfg, f, &g, DIAM)?, &[("head_top", 36.2)])
}
