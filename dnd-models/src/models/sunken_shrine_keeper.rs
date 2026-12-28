//! Sunken Shrine Keeper (#1806), Medium NPC, 25 mm base: blindfolded and up to her knees in the swamp, she shields the
//! candle on the head of the drowned idol. The firm ground that her sounding staff has found is a crocodile. It keeps
//! still: one of the floating candles has come to rest on its nose.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::kits::pose::{add_strap, surface_ring, Joints, Pose};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
/// Level of the water above the base top.
const WATER: f64 = 0.4;
/// Middle of her robe, of the idol; the eyes of the crocodile.
const ROBE: (f64, f64) = (-1.2, 1.5);
const IDOL: (f64, f64) = (3.6, -4.3);
const CROC: (f64, f64) = (-5.3, -5.8);
/// Top of the idol's candle.
const WICK: f64 = 8.7;
/// Floating candles: x, y, height.
const LIGHTS: [(f64, f64, f64); 3] = [(8.5, 2.7, 1.9), (4.9, 7.7, 2.6), (-7.6, 5.4, 1.5)];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(ROBE.0, ROBE.1, 9.0),
        pelvis_rot: v(3.0, 0.0, 10.0),
        chest_rot: v(10.0, -3.0, 6.0),
        head_rot: v(8.0, 0.0, 14.0),
        head_scale: 1.12,
        span_mul: 0.86,
        ..Pose::default()
    }
    .solve()
}

/// The crocodile, facing her left: x across, -y along the snout, z up from the base top.
fn croc_frame() -> Local {
    Local(at(CROC.0, CROC.1, 0.0), rot(0.0, 0.0, 64.0), 1.0)
}

/// Foot of the sounding staff, in the crocodile's neck, the hand on it, and the way it points.
fn staff() -> (V3, V3, V3) {
    let (a, c) = (croc_frame().p(0.0, 2.0, 0.75), at(-6.6, -3.1, 11.2));
    (a, c, (c - a).unit())
}

/// The robe: soaked and close to the legs, spread on the water.
fn robe(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(1.0, 0.85);
    let (n, m) = cfg.choose((8.0, 13.0), (6.0, 9.0));
    Gown {
        rows: vec![
            [-0.3, 4.9, 4.6, 0.0, 0.3],
            [0.5, 4.75, 4.45, 0.0, 0.3],
            [1.6, 3.95, 3.65, 0.0, 0.2],
            [4.0, 3.45, 3.05, 0.0, 0.1],
            [7.0, 3.25, 2.8, 0.0, 0.0],
            [9.2, 3.1, 2.6, 0.0, 0.0],
            [11.4, 2.35, 2.0, 0.0, -0.3],
            [13.4, 2.65, 2.1, 0.05, -0.65],
            [15.2, 2.75, 1.95, 0.05, -0.9],
            [16.4, 2.2, 1.55, 0.0, -1.05],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(0.0, 0.42), (2.0, 0.36), (6.0, 0.24), (10.0, 0.1), (12.0, 0.05), (14.0, 0.0)]);
            deep * amp * ((n * a + 0.14 * z).sin() + 0.5 * (m * a - 0.2 * z + 1.1).sin())
        },
        frame: Local(at(ROBE.0, ROBE.1, 0.0), M3::ID, 1.0),
    }
}

/// Shoulders, neck, collar, both arms in their wide sleeves, both hands.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let mut o = vec![
        add(Ellipsoid(c(0.0, 0.2, 0.2), v(2.7, 1.9, 2.6) * S, j.rc), 0.4),
        add(Ellipsoid(c(0.0, 0.35, 2.0), v(3.5, 1.5, 1.15) * S, j.rc), 0.8),
        add(Cone(c(0.0, 0.35, 2.3), j.neck + j.rh * v(0.0, 0.1, 1.3), 1.05 * S, 0.9 * S), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        o.push(add(Ellipsoid(c(sx * 1.05, -1.2, 0.55), v(1.05, 0.85, 1.0), j.rc), 0.8));
    }
    // collar: two soft rolls, lower in front
    for (r, x, y, z, dip) in [(0.62, 1.75, 1.6, 2.95, 0.55), (0.5, 2.45, 2.0, 2.45, 0.85)] {
        let ring: Vec<V3> = linspace(0.0, TAU, 33).map(|a| c(x * a.sin(), 0.2 - y * a.cos(), z - dip * a.cos())).collect();
        o.push(add(Tube::new(&ring, &[r; 33], true), 0.25));
    }

    // left hand round the flame, against the draft
    let (h, fwd, palm) = (at(IDOL.0 + 2.1, IDOL.1 + 0.4, WICK + 1.9), v(-0.15, -0.9, 0.35).unit(), v(-1.0, -0.1, 0.0));
    let (e, w) = two_bone(j.sh[1.0], h - fwd * 1.3, 4.7, 4.3, v(1.0, 0.2, -0.5));
    o.extend(wide_sleeve_on(cfg, [j.sh[1.0], e, w], 0.6, h - fwd * 0.5, 1.7, 0.55));
    o.extend(open_hand(cfg, h, fwd, palm, 1.08, 0.3, 0.12, true));

    // right hand on the staff, its back toward the shoulder; the thumb is up, the axis down: a right hand
    let (_, g, d) = staff();
    let out = (j.sh[-1.0] - g).perp(d).unit();
    let (e, w) = two_bone(j.sh[-1.0], g + out * 1.5, 4.7, 4.3, v(-1.0, 0.3, -0.5));
    o.extend(wide_sleeve_on(cfg, [j.sh[-1.0], e, w], 0.55, g + out * 0.9, 1.7, 0.55));
    o.extend(grip(cfg, g, d * -1.0, out, cfg.r_haft(0.5), 1.08, -1.0));
    o
}

/// Her face below the blindfold, wet hair combed back into a knot.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.75, 2.15, 2.1]), 0.3),
        add(l.ell([0.0, -0.72, -0.7], [1.38, 1.33, 1.6]), 0.6),
        add(l.sphere([0.0, -1.55, -2.02], 0.42), 0.45), // chin
        add(l.cone([0.0, -1.88, 0.2], [0.0, -2.34, -0.6], 0.2, 0.24), 0.16),
        add(l.sphere([0.0, -2.35, -0.64], 0.26), 0.1),
        add(l.ell([0.0, -1.9, -1.24], [0.46, 0.25, 0.16]), 0.08),
        add(l.ell([0.0, -1.86, -1.5], [0.38, 0.27, 0.18]), 0.08),
    ];
    for sx in [-1.0, 1.0] {
        o.push(add(l.sphere([sx * 0.88, -1.4, -0.76], 0.52), 0.4)); // cheekbone
        o.push(add(l.sphere([sx * 0.2, -2.16, -0.7], 0.18), 0.1)); // wing of the nose
    }
    if !cfg.fdm {
        // a faint smile
        o.push(sub(l.tube(&[[-0.52, -1.92, -1.28], [0.0, -2.15, -1.38], [0.52, -1.92, -1.28]], &[0.07]), 0.03));
    }
    // combed from the brow to the knot, over the ears
    let teeth = cfg.pick(12.0, 7.0);
    let amp = 0.1;
    let comb = move |p: V3| {
        let q = l.r.inv(p - l.c) / l.s;
        amp * smoothstep(2.4, 1.2, q[1]) * (teeth * q[0].atan2(q[2] + 0.7)).sin()
    };
    o.push(add(Displace(l.ell([0.0, 0.6, 0.5], [2.1, 2.25, 2.15]), comb, amp), 0.08));
    for sx in [-1.0, 1.0] {
        o.push(add(l.ell([sx * 1.45, 0.45, -0.75], [0.62, 1.25, 1.1]), 0.3));
        // a strand that has come loose, stuck to the cheek
        let p = [[sx * 1.75, -0.75, 0.2], [sx * 1.72, -1.05, -0.9], [sx * 1.4, -1.2, -1.9], [sx * 1.25, -0.9, -2.7]];
        o.extend(lock(cfg, &l, &p, [0.0, 1.0, 0.0], 0.2, 2, (0.3, 0.27), 0.08));
    }
    o.push(add(l.ell([0.0, 1.7, -0.9], [1.3, 1.0, 1.2]), 0.4));
    // the knot, a coil wound round itself
    let coil: Vec<[f64; 3]> = linspace(0.0, 2.2 * TAU, 34).map(|a: f64| {
        let r = 0.85 * (1.0 - a / (3.0 * TAU));
        [r * a.cos(), 2.55 + 0.05 * a, -1.15 + r * a.sin()]
    }).collect();
    o.push(add(l.sphere([0.0, 2.45, -1.15], 1.0), 0.15));
    o.push(add(l.tube(&coil, &[cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)]), 0.05));
    o
}

/// Staff with its depth marks, and the shrine's three eyes at the top.
fn sounding_staff(cfg: &Cfg) -> Vec<Op> {
    let (a, _, d) = staff();
    let r = cfg.r_haft(0.5);
    let q = |t: f64| a + d * t;
    let mut o = vec![add(Cone(a, q(23.0), r, r), 0.1), add(Cone(q(0.0), q(1.0), r + 0.2, r + 0.12), 0.06)];
    for (i, t) in [2.6, 4.4, 6.2, 8.0].into_iter().enumerate() {
        // rings for the depth, every second one a double one
        for k in 0..=(i % 2) {
            o.push(add(hoop(q(t + 0.72 * k as f64), d, r + 0.03, cfg.pick(0.24, 0.32)), 0.05));
        }
    }
    let top = q(23.3);
    o.push(add(hoop(q(21.9), d, r + 0.05, cfg.pick(0.3, 0.36)), 0.06));
    o.push(add(Sphere(top, 1.15), 0.2));
    for (deg, up) in [(-38.0, 0.0), (38.0, 0.0), (0.0, 0.75)] {
        let n = (v(f64::sin(f64::to_radians(deg + 12.0)), -f64::cos(f64::to_radians(deg + 12.0)), up)).unit();
        o.push(add(Sphere(top + n * 1.0, cfg.pick(0.4, 0.5)), 0.03));
        if !cfg.fdm {
            o.push(sub(Sphere(top + n * 1.42, 0.17), 0.02));
        }
    }
    o
}

/// Candle standing at c, r wide and h high, wax running down its side, with a flame.
fn candle(cfg: &Cfg, c: V3, r: f64, h: f64, flame: f64, lean: V3) -> Vec<Op> {
    let top = c + UP * h;
    let mut o = vec![add(Disc(c - UP * 0.4, top, r, 0.2), 0.12), add(Ellipsoid(c, v(r * 1.5, r * 1.5, 0.42), M3::ID), 0.2)];
    o.push(sub(Ellipsoid(top + UP * 0.08, v(r * 0.68, r * 0.68, 0.28), M3::ID), 0.08));
    for (i, a) in round(cfg.choose(6, 4), c[0]).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let len = h * [0.75, 0.4, 0.6, 0.3, 0.85, 0.5][i];
        let w = cfg.pick(0.24, 0.36);
        o.push(add(curve(&[top + d * (r * 0.85) - UP * 0.1, top + d * r - UP * 0.4, top + d * (r + 0.03) - UP * len.max(0.6)], &[w, w, w * 1.25]), 0.08));
    }
    o.push(tongue(cfg, top - UP * 0.15, lean, flame, cfg.pick(0.52, 0.62)));
    o
}

/// What the water has left of the idol: hood, three eyes, a crest of horns with a candle in place of the middle one.
fn idol(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(IDOL.0, IDOL.1, 0.0), rot(-6.0, 5.0, 14.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.9, 0.0], [2.9, 2.0, 1.1]), 0.0), // shoulders
        add(l.ell([0.0, 0.15, 1.1], [2.35, 2.2, 3.2]), 0.5),
    ];
    // the hood's opening and the face in it
    let rim: Vec<[f64; 3]> = linspace(-140.0, 140.0, 19).map(|a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [1.55 * s, -1.75 + 0.42 * c.max(0.0) + 0.25 * s * s, 1.35 + 1.75 * c]
    }).collect();
    o.push(sub(l.ell([0.0, -2.2, 1.35], [1.35, 0.75, 1.6]), 0.15));
    o.push(add(l.tube(&rim, &[cfg.pick(0.36, 0.46)]), 0.12));
    for (x, z, r) in [(-0.58, 1.35, 0.43), (0.58, 1.35, 0.43), (0.0, 2.15, 0.46)] {
        o.push(add(l.sphere([x, -1.55, z], cfg.pick(r, r + 0.06)), 0.04));
        if !cfg.fdm {
            // upright pupils
            o.push(sub(l.cone([x, -2.03, z - 0.17], [x, -2.03, z + 0.17], 0.1, 0.1), 0.03));
        }
    }
    // horns to both sides of the candle
    for sx in [-1.0, 1.0] {
        for (x, z, dx, h) in [(1.55, 3.55, 0.45, 1.7), (2.2, 2.45, 0.95, 1.6)] {
            let r = cfg.pick(0.3, 0.5);
            let p = [[sx * x * 0.8, 0.2, z - 0.4], [sx * (x + dx * 0.7), 0.15, z + h * 0.45], [sx * (x + dx * 0.85), 0.05, z + h]];
            // the outermost one on her side has broken off
            let p = if sx < 0.0 && x > 1.5 { [p[0], [sx * 2.3, 0.18, z], [sx * 2.55, 0.15, z + 0.3]] } else { p };
            o.push(add(l.tube(&p, &[0.62, 0.5, r]), 0.12));
        }
    }
    // cracks, and carved bands on the hood
    if !cfg.fdm {
        o.push(sub(l.tube(&[[1.2, -1.75, 3.0], [1.55, -1.1, 2.6], [1.75, -1.0, 1.9], [2.15, -0.5, 1.3]], &[0.12, 0.15, 0.1]), 0.04));
        for z in [1.1, 1.75] {
            let back: Vec<[f64; 3]> = linspace(70.0, 290.0, 17).map(|a: f64| {
                let (s, c) = a.to_radians().sin_cos();
                let k = (1.0 - ((z - 1.1) / 3.2_f64).powi(2)).sqrt();
                [2.35 * k * s, 0.15 - 2.2 * k * c, z]
            }).collect();
            o.push(sub(l.tube(&back, &[0.13]), 0.05));
        }
    }
    let stem = at(IDOL.0, IDOL.1, 4.1);
    o.extend(candle(cfg, stem, 0.78, WICK - 4.1, 2.7, v(0.3, -0.15, 0.0)));
    o
}

/// Head and neck of the crocodile at the surface, cross-eyed over the candle on its nose.
fn crocodile(cfg: &Cfg) -> Vec<Op> {
    let l = croc_frame();
    let mut o = vec![
        add(l.ell([0.0, 1.0, 0.1], [1.75, 2.1, 1.25]), 0.0),
        add(l.ell([0.0, 3.6, 0.0], [2.0, 2.9, 1.15]), 0.6),
        add(l.cone([0.0, -0.6, 0.15], [0.0, -4.6, 0.1], 1.15, 0.8), 0.5),
        add(l.ell([0.0, -5.0, 0.25], [0.98, 0.95, 0.85]), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.38, -5.3, 1.0], cfg.pick(0.3, 0.36)), 0.12));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.42, -5.45, 1.3], 0.13), 0.03));
        }
        // eyes on their bumps, looking down the nose
        o.push(add(l.ell([s * 0.92, 0.25, 1.1], [0.62, 0.85, 0.7]), 0.2));
        o.push(add(l.sphere([s * 0.9, -0.15, 1.5], 0.55), 0.05));
        o.push(add(l.tube(&[[s * 1.4, -0.2, 1.72], [s * 0.95, 0.05, 2.02], [s * 0.45, -0.1, 1.85]], &[cfg.pick(0.22, 0.34)]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.68, -0.66, 1.58], 0.17), 0.02));
        }
        // teeth over the lip
        for (i, y) in linspace(-1.4, -4.6, cfg.choose(6, 3)).enumerate() {
            let x = s * (1.12 + 0.09 * y + 0.03 * (i % 2) as f64);
            o.push(add(l.cone([x, y, 0.72], [x * 1.04, y, 0.3], cfg.pick(0.22, 0.34), cfg.pick(0.12, 0.3)), 0.04));
        }
        // two rows of scutes down the neck, clear of the staff
        for y in cfg.choose(vec![3.0, 3.85, 4.7, 5.5], vec![3.3, 4.7]) {
            let z = 1.15 * (1.0 - ((y - 3.6) / 2.9_f64).powi(2)).max(0.1).sqrt();
            o.push(add(l.cone([s * 0.72, y + 0.2, z - 0.35], [s * 0.76, y + 0.3, z + 0.42], cfg.pick(0.5, 0.62), cfg.pick(0.22, 0.4)), 0.1));
        }
    }
    o.extend(candle(cfg, l.p(0.0, -3.7, 0.95), 0.72, 1.6, 1.9, v(-0.2, 0.1, 0.0)));
    o
}

/// Candles on lily pads, and pads without one.
fn afloat(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let pads = LIGHTS.iter().map(|&(x, y, h)| (x, y, 1.6, h)).chain([(9.2, -1.5, 1.15, 0.0), (1.2, 9.2, 1.2, 0.0), (7.0, 5.5, 1.0, 0.0)]);
    for (i, (x, y, r, h)) in pads.enumerate() {
        let c = at(x, y, WATER);
        o.push(add(Disc(c - UP * 0.4, c + UP * 0.3, r, 0.12), 0.05));
        let turn = 2.1 * i as f64 + 0.4;
        let d = v(turn.cos(), turn.sin(), 0.0);
        o.push(sub(Cone(c + d * (r * 0.55) + UP * 0.35, c + d * (r + 0.4) + UP * 0.35, 0.12, 0.45), 0.05));
        if h > 0.0 {
            o.extend(candle(cfg, c + UP * 0.35, 0.78, h, 1.9, v(0.15, -0.2, 0.0)));
        } else if !cfg.fdm {
            for b in round(6, turn + 0.52) {
                o.push(sub(Cone(c + UP * 0.38, c + v(b.cos(), b.sin(), 0.0) * (r - 0.25) + UP * 0.38, 0.1, 0.1), 0.03));
            }
        }
    }
    o
}

/// Moss and water weed that the robe has gathered at the waterline, and moss on the idol.
fn moss(cfg: &Cfg, gown: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Vec<Op> {
    let mut rng = Rng::new(1806);
    let mut o = Vec::new();
    for a0 in [-150.0, -98.0, -35.0, 12.0, 75.0, 128.0, 170.0] {
        for _ in 0..cfg.choose(7, 4) {
            let (a, z) = (a0 + rng.uniform(-15.0, 15.0), rng.uniform(0.6, 2.3));
            let r = rng.uniform(0.34, 0.58) * cfg.pick(1.0, 1.35);
            o.push(add(Ellipsoid(gown.on(a, z, 0.05).0, v(r, r, r * 0.8), M3::ID), 0.1));
        }
    }
    for (a, z) in [(-120.0, 5.2), (-62.0, 4.4), (-12.0, 5.6), (40.0, 4.2), (102.0, 5.0), (150.0, 4.0)] {
        // weed hanging from a fold, with small leaves
        let p = gown.line(&[(a, z), (a + 4.0, z * 0.66), (a - 3.0, z * 0.33), (a + 5.0, 0.4)], 0.12);
        o.push(add(curve(&p, &[cfg.pick(0.3, 0.42)]), 0.08));
        if !cfg.fdm {
            for (k, t) in linspace(0.15, 0.8, 5).enumerate() {
                let da = if k % 2 == 0 { 7.0 } else { -7.0 };
                let (c, n) = gown.on(a + da, z * (1.0 - t), 0.1);
                o.push(add(Ellipsoid(c, v(0.52, 0.3, 0.32), crate::geom::basis(UP + n * 0.3, n)), 0.08));
            }
        }
    }
    for i in 0..cfg.choose(12, 7) {
        // on the side of the idol's hood that faces her
        let (a, u) = (i as f64 * 2.4, (i as f64 / 12.0).sqrt() * 1.1);
        let n = v(-0.75 + 0.6 * u * a.cos(), 0.75 + 0.6 * u * a.sin(), 0.55 + 0.4 * u * (a * 1.3).sin()).unit();
        let k = 1.0 / v(n[0] / 2.35, n[1] / 2.2, n[2] / 3.2).len();
        o.push(add(Sphere(at(IDOL.0, IDOL.1, 1.1) + n * (k + 0.02), rng.uniform(0.36, 0.55) * cfg.pick(1.0, 1.25)), 0.1));
    }
    o
}

/// What lies on the finished surface: the blindfold, the prayer cords, the seam of the robe.
fn dress(cfg: &Cfg, f: &mut Field, j: &Joints, gown: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Result<()> {
    // blindfold over the eyes, lower behind, knotted above the hair knot
    let c = j.on_head(v(0.0, 0.2, 0.15));
    let line = surface_ring(f, c, j.rh * v(0.0, 0.05, 1.0).unit(), j.rh * v(0.0, -1.0, 0.0), 44, 0.04, 4.0, None);
    add_strap(f, &line, c, 1.3, cfg.pick(0.5, 0.7), true, 0.05, 1.6);
    if !cfg.fdm {
        for dz in [-0.2, 0.22] {
            // creases of the cloth
            let up = j.rh * UP * dz;
            for w in line.windows(2).filter(|w| (w[1] - w[0]).len() < 1.0) {
                let out = |p: V3| p + (p - c).unit() * 0.27 + up;
                f.sub(Cone(out(w[0]), out(w[1]), 0.07, 0.07), 0.04);
            }
        }
    }
    let knot = f.surface_point(c, j.rh * v(0.0, 1.0, 0.05), 5.0).ok_or("no back of the head")?;
    f.add(Ellipsoid(knot, v(0.7, 0.5, 0.55), j.rh), 0.08);
    let h = |x: f64, y: f64, z: f64| j.on_head(v(x, y, z));
    for (sx, len) in [(-1.0, 0.0), (1.0, 0.6)] {
        let p = [knot, h(sx * 0.95, 2.75, -0.35), h(sx * 1.25, 2.35, -1.5), h(sx * 1.2, 2.2, -2.6 - len)];
        let r = cfg.pick(0.36, 0.5);
        f.add(curve(&p, &[r, r, r * 1.15]), 0.08);
    }

    // prayer cords: two turns round the waist, three ends with a knot for every prayer
    let r = cfg.pick(0.32, 0.48);
    for z in cfg.choose(vec![11.25, 11.85], vec![11.5]) {
        let p: Vec<V3> = linspace(-180.0, 180.0, 61).map(|a: f64| gown.on(a, z - 0.35 * a.to_radians().cos(), 0.1).0).collect();
        f.add(Tube::new(&p, &[r; 61], true), 0.06);
    }
    f.add(Sphere(gown.on(-14.0, 11.1, 0.25).0, 0.75), 0.08);
    for (a, len) in cfg.choose(vec![(-23.0, 5.6), (-13.0, 7.0), (-3.0, 4.6)], vec![(-24.0, 5.6), (-2.0, 7.0)]) {
        let on = |t: f64| gown.on(-14.0 + (a + 14.0) * (t * 3.0).min(1.0), 11.0 - len * t, 0.22).0;
        f.add(curve(&linspace(0.0, 1.0, 9).map(on).collect::<Vec<_>>(), &[cfg.pick(0.3, 0.46)]), 0.08);
        for t in linspace(0.42, 0.82, 3) {
            f.add(Sphere(on(t), cfg.pick(0.47, 0.62)), 0.05);
        }
        let e = on(1.0);
        f.add(Cone(e + UP * 0.3, e - UP * 0.75, 0.4, 0.56), 0.08);
    }
    // folds of the wet cloth, drawn from the cords to the knees
    for (a, b, z) in [(38.0, 14.0, 5.4), (62.0, 30.0, 4.4), (-52.0, -34.0, 4.8), (-88.0, -66.0, 5.6), (110.0, 122.0, 4.6), (178.0, 164.0, 5.2)] {
        f.add(curve(&gown.line(&[(a, 10.4), (0.6 * a + 0.4 * b, 8.0), (b, z)], -0.02), &[0.16, cfg.pick(0.3, 0.38), 0.18]), 0.25);
    }
    Ok(())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // rings on the water round everything that stands in it
    let nose = croc_frame().p(0.0, -4.8, 0.0);
    let amp = cfg.pick(0.13, 0.16);
    let ripple = move |x: f64, y: f64| {
        let ring = |c: (f64, f64), r: f64| {
            let d = (x - c.0).hypot(y - c.1) - r;
            (d * 2.0 * PI / 1.5).cos() * (-(d.max(0.0) / 2.6)).exp()
        };
        WATER + amp * (ring(ROBE, 5.0) + 0.8 * ring(IDOL, 2.5) + 0.7 * ring((nose[0], nose[1]), 1.2))
    };
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, ripple)];
    let (j, gown) = (joints(), robe(cfg));
    ops.extend(idol(cfg));
    ops.extend(crocodile(cfg));
    ops.extend(afloat(cfg));
    ops.push(add(robe(cfg), 0.12));
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(sounding_staff(cfg));
    ops.extend(moss(cfg, &gown));
    let mut f = field(cfg, &ops, 0.112);
    dress(cfg, &mut f, &j, &gown)?;
    let mut built: Built = finish(cfg, f, DIAM)?.into();
    built.info.push(("crown", j.crown[2] - H));
    Ok(built)
}
