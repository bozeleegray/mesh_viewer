//! Parts of `detailed/parts.py` that other figures use.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::place::{frame, Local};
use crate::rng::Rng;
use super::loft::cord;
use crate::sdf::{self, add, sub, Cone, Field, Op};
use crate::Cfg;
use std::f64::consts::PI;

/// Human skull facing local -Y; c is the cranium center.
pub fn skull_ops(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, roll: f64, scale: f64, jaw: bool, decay_seed: Option<u64>) -> Vec<Op> {
    let s = scale;
    let l = Local::new(c, rot(pitch, roll, yaw), s);
    let mut ops = vec![
        add(l.ell([0.0, 0.2, 0.0], [1.95, 2.3, 2.0]), 0.0),
        add(l.ell([0.0, -1.55, -1.05], [1.35, 1.0, 1.25]), 0.55),
        add(l.ell([0.0, -1.9, 0.25], [1.6, 0.6, 0.55]), 0.35),
    ]; // face / maxilla; brow ridge
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell([sx * 1.35, -1.25, -0.65], [0.6, 0.75, 0.42]), 0.3)); // cheekbones
        ops.push(add(l.ell([sx * 1.85, 0.2, -0.9], [0.35, 0.7, 0.6]), 0.3)); // temporal / ear
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.sphere([sx * 0.72, -2.15, -0.3], 0.62), 0.12)); // orbits
        ops.push(sub(l.sphere([sx * 1.0, 0.6, -1.95], 0.45), 0.2));
    }
    ops.push(sub(l.cone([0.0, -2.55, -0.7], [0.0, -2.55, -1.35], 0.12, 0.32), 0.08)); // nasal cavity
    for i in 0..8 {
        // upper teeth
        let a = (-58.0 + i as f64 * (116.0 / 7.0)).to_radians();
        ops.push(add(
            l.ell(
                [0.95 * a.sin(), -1.55 - 0.9 * a.cos(), -2.05],
                [cfg.r_feature(0.2) / s, cfg.r_feature(0.2) / s, cfg.r_feature(0.32) / s],
            ),
            0.04,
        ));
    }
    if jaw {
        ops.push(add(l.ell([0.0, -1.3, -2.6], [1.25, 1.0, 0.45]), 0.2));
    }
    if let Some(decay_seed) = decay_seed {
        let mut rng = Rng::new(decay_seed);
        for _ in 0..7 {
            let (th, ph) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(-0.2, 1.2));
            let q = v(2.0 * th.cos() * ph.cos(), 0.3 + 2.3 * th.sin() * ph.cos(), 2.0 * ph.sin());
            if q[1] < -0.8 {
                continue;
            }
            ops.push(sub(l.sphere((q * 1.02).0, rng.uniform(0.35, 0.6)), 0.15));
        }
    }
    ops
}

/// Long bone with double-knob ends.
pub fn bone_ops(cfg: &Cfg, a: V3, b: V3, r: f64, knob: f64) -> Vec<Op> {
    let (a, b) = (a, b);
    let d = (b - a) / (b - a).len();
    let M3([u, _, _]) = frame(d, UP);
    let r = cfg.r_haft(r);
    let mut ops = vec![add(Cone(a, b, r, r * 0.9), 0.0)];
    for (end, sgn) in [(a, 1.0), (b, -1.0)] {
        for s in [-1.0, 1.0] {
            ops.push(add(Cone(end + d * sgn * 0.4, end + u * s * knob * 0.55, knob * 0.62, knob * 0.62), 0.3));
        }
    }
    ops
}

/// Tapered tube along a quadratic Bezier curve.
pub fn bezier_tube_ops(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64) -> Vec<Op> {
    let ts = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)).collect::<Vec<_>>();
    let rs = ts.iter().copied().map(|t| r0 + (r1 - r0) * t).collect::<Vec<_>>();
    (0..n - 1).map(|i| add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k)).collect::<Vec<_>>()
}

/// Open-faced helmet with a nasal, a riveted brow band and a dent (`_helmet` of `detailed/dire_worg.py`). Add it before the
/// ground: hollowing it cuts what it lies on.
pub fn dented_helmet(cfg: &Cfg, f: &mut Field, c: V3, mm: M3) {
    let ll = sdf::Local { c: c, r: mm, s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(2.0, 2.25, 2.3), M3::ID), 0.05);
    f.sub(ll.cuboid(v(0.0, 0.0, -3.0), v(4.0, 4.0, 2.0), 0.0, M3::ID), 0.03);
    f.add(ll.cone(v(0.0, 0.0, 2.0), v(0.0, 0.0, 2.9), 0.5, cfg.pick(0.25, 0.42)), 0.12);
    f.sub(ll.ell(v(0.0, -0.4, -1.2), v(1.35, 1.75, 1.5), M3::ID), 0.08);
    f.add(
        cord(
            &linspace(-2.6, 2.6, 15).map(|a| ll.p(v(2.05 * a.sin(), 2.3 * -a.cos(), -0.55))).collect::<Vec<_>>(),
            &vec![0.36; 15],
        ),
        0.05,
    );
    f.add(ll.cuboid(v(0.0, -2.2, -1.1), v(0.36, 0.34, 1.0), 0.12, M3::ID), 0.06);
    for a in linspace(-2.2, 2.2, 7) {
        f.add(ll.sphere(v(2.35 * a.sin(), -2.6 * a.cos(), -0.55), 0.28), 0.04);
    }
    f.sub(ll.sphere(v(1.9, -0.6, 1.9), 0.9), 0.25);
}
