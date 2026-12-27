//! Skulls, bones, curved tubes and an arming sword. From `detailed/parts.py`.
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Local, Op};
use crate::Cfg;
use std::f64::consts::PI;

/// Arming sword from its blade tip along direction (toward the pommel).
/// Blade with a fuller on both faces, cross-guard with knobbed ends, wrapped grip, wheel pommel.
pub fn sword_ops(cfg: &Cfg, tip: V3, direction: V3, blade_len: f64, spin: f64) -> Vec<Op> {
    let (u, vv, w) = frame(direction, UP);
    let r = M3([u, vv, w]) * rot(0.0, 0.0, spin);
    let l = Local { c: tip, r, s: 1.0 };
    let tt = (cfg.min_feature() / 2.0 + 0.2).max(0.5); // half thickness of the blade
    let mut ops = Vec::new();
    ops.push(add(l.cuboid(v(0.0, 0.0, blade_len / 2.0), v(0.95, tt, blade_len / 2.0), 0.25, M3::ID), 0.0));
    // rounded point
    ops.push(add(l.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.2), 0.3, 0.9), 0.3));
    // fuller grooves
    for s in [-1.0, 1.0] {
        ops.push(sub(l.cone(v(0.0, s * (tt + 0.13), 1.6), v(0.0, s * (tt + 0.13), blade_len - 0.6), 0.25, 0.25), 0.05));
    }
    let g = blade_len;
    ops.push(add(l.cuboid(v(0.0, 0.0, g + 0.35), v(2.5, 0.42, 0.35), 0.15, M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 2.55, 0.0, g + 0.45), 0.5), 0.15));
    }
    let (grip0, grip1) = (g + 0.7, g + 3.7);
    let rg = cfg.r_haft(0.45);
    ops.push(add(l.cone(v(0.0, 0.0, grip0), v(0.0, 0.0, grip1), rg, rg * 0.95), 0.0));
    let n = 90; // leather wrap: continuous helical cord, 0.15-0.2 mm relief
    for i in 0..n {
        let t = i as f64 / (n - 1) as f64;
        let a = t * 2.0 * PI * 6.0;
        ops.push(add(l.sphere(v(rg * a.cos(), rg * a.sin(), grip0 + 0.15 + t * 2.7), 0.19), 0.06));
    }
    ops.push(add(l.ball(v(0.0, 0.0, grip1 + 0.75), v(0.95, 0.55, 0.95)), 0.2));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(0.0, s * 0.45, grip1 + 0.75), 0.4), 0.1));
    }
    ops
}

/// Human skull facing local -Y; c is the cranium center.
pub fn skull_ops(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, roll: f64, scale: f64, jaw: bool, decay_seed: Option<u64>) -> Vec<Op> {
    let s = scale;
    let l = Local { c, r: rot(pitch, roll, yaw), s };
    let mut ops = vec![
        add(l.ball(v(0.0, 0.2, 0.0), v(1.95, 2.3, 2.0)), 0.0),
        add(l.ball(v(0.0, -1.55, -1.05), v(1.35, 1.0, 1.25)), 0.55), // face / maxilla
        add(l.ball(v(0.0, -1.9, 0.25), v(1.6, 0.6, 0.55)), 0.35),    // brow ridge
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ball(v(sx * 1.35, -1.25, -0.65), v(0.6, 0.75, 0.42)), 0.3)); // cheekbones
        ops.push(add(l.ball(v(sx * 1.85, 0.2, -0.9), v(0.35, 0.7, 0.6)), 0.3)); // temporal / ear
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.sphere(v(sx * 0.72, -2.15, -0.3), 0.62), 0.12)); // orbits
        ops.push(sub(l.sphere(v(sx * 1.0, 0.6, -1.95), 0.45), 0.2));
    }
    // nasal cavity
    ops.push(sub(l.cone(v(0.0, -2.55, -0.7), v(0.0, -2.55, -1.35), 0.12, 0.32), 0.08));
    // upper teeth
    for i in 0..8 {
        let a = (-58.0 + i as f64 * (116.0 / 7.0)).to_radians();
        ops.push(add(
            l.ball(v(0.95 * a.sin(), -1.55 - 0.9 * a.cos(), -2.05), v(cfg.r_feature(0.2) / s, cfg.r_feature(0.2) / s, cfg.r_feature(0.32) / s)),
            0.04,
        ));
    }
    if jaw {
        ops.push(add(l.ball(v(0.0, -1.3, -2.6), v(1.25, 1.0, 0.45)), 0.2));
    }
    // dissolved pits
    if let Some(seed) = decay_seed {
        let mut rng = Rng::new(seed);
        for _ in 0..7 {
            let (th, ph) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(-0.2, 1.2));
            let q = v(2.0 * th.cos() * ph.cos(), 0.3 + 2.3 * th.sin() * ph.cos(), 2.0 * ph.sin());
            if q[1] < -0.8 {
                continue;
            }
            ops.push(sub(l.sphere(q * 1.02, rng.uniform(0.35, 0.6)), 0.15));
        }
    }
    ops
}

/// Long bone with double-knob ends.
pub fn bone_ops(cfg: &Cfg, a: V3, b: V3, r: f64, knob: f64) -> Vec<Op> {
    let d = (b - a) / (b - a).len();
    let (u, _, _) = frame(d, UP);
    let r = cfg.r_haft(r);
    let mut ops = vec![add(Cone(a, b, r, r * 0.9), 0.0)];
    for (end, sgn) in [(a, 1.0), (b, -1.0)] {
        for s in [-1.0, 1.0] {
            ops.push(add(rod(end + d * sgn * 0.4, end + u * s * knob * 0.55, knob * 0.62), 0.3));
        }
    }
    ops
}

/// Tapered tube along a quadratic Bezier curve.
pub fn bezier_tube_ops(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64) -> Vec<Op> {
    let at = |t: f64| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
    let r = |t: f64| r0 + (r1 - r0) * t;
    let ts: Vec<f64> = linspace(0.0, 1.0, n).collect();
    ts.windows(2).map(|w| add(Cone(at(w[0]), at(w[1]), r(w[0]), r(w[1])), k)).collect()
}
