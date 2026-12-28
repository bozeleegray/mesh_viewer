//! Parts that the figures of Egypt and Mesopotamia share (`detailed/ammit.py`).
use crate::Cfg;
use crate::geom::{UP, V3, rot, v};
use crate::kits::limbs::limb;
use crate::sdf::{Ellipsoid, Op, Ring, Sphere, Tube, add, sub};

/// Canopic jar with the head of one of the sons of Horus as its stopper: parts to be applied one by one.
pub fn jar(cfg: &Cfg, hh: f64, x: f64, y: f64, turn: f64, kind: &str) -> Vec<Op> {
    let mut ops = Vec::new();
    let mm = rot(0.0, 0.0, turn);
    let s = 1.18;
    let pp = |q: V3| v(x, y, hh + 0.5) + mm * q * s;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, mm);
    let lim = |pts: &[V3], rs: &[f64], n: usize| -> Tube {
        limb(&pts.iter().map(|&q| pp(q)).collect::<Vec<_>>(), &rs.iter().map(|r| r * s).collect::<Vec<_>>(), n)
    };
    ops.push(add(
        lim(&[v(0.0, 0.0, 0.5), v(0.0, 0.0, 1.9), v(0.0, 0.0, 3.0), v(0.0, 0.0, 3.7)], &[0.98, 1.28, 1.46, 1.05], 5),
        0.0,
    ));
    ops.push(add(Ring(pp(v(0.0, 0.0, 4.25)), UP, 0.95 * s, 0.26 * s), 0.06));
    for z in [0.9, 2.95] {
        // incised panel
        ops.push(sub(Ring(pp(v(0.0, 0.0, z)), UP, (if z < 1.0 { 1.14 } else { 1.5 }) * s, 0.12), 0.04));
    }
    for u in [-0.55_f64, 0.0, 0.55] {
        ops.push(sub(lim(&[v(u, -1.35 + 0.12 * u.abs(), 1.3), v(u, -1.5 + 0.12 * u.abs(), 2.6)], &[0.1, 0.1], 1), 0.04));
    }
    ops.push(add(ee(v(0.0, 0.0, 5.0), v(0.98, 0.95, 0.95)), 0.1));
    if ["man", "jackal", "falcon"].contains(&kind) {
        // headcloth
        ops.push(add(ee(v(0.0, 0.35, 5.05), v(1.25, 0.85, 1.05)), 0.1));
        for sx in [-1.0, 1.0] {
            ops.push(add(
                lim(&[v(sx * 0.95, 0.1, 5.2), v(sx * 1.0, -0.35, 4.5), v(sx * 0.8, -0.7, 3.8)], &[0.4, 0.36, 0.32], 4),
                0.08,
            ));
        }
    }
    if kind == "man" {
        ops.push(add(ee(v(0.0, -0.62, 5.05), v(0.62, 0.5, 0.78)), 0.08));
        ops.push(add(lim(&[v(0.0, -1.05, 5.2), v(0.0, -1.22, 4.95)], &[0.14, 0.2], 1), 0.06));
        ops.push(add(lim(&[v(0.0, -0.95, 4.4), v(0.0, -1.1, 3.7)], &[0.26, 0.28], 1), 0.06));
        for sx in [-1.0, 1.0] {
            ops.push(add(ee(v(sx * 0.3, -1.03, 5.25), v(0.19, 0.12, 0.12)), 0.03));
        }
        ops.push(add(lim(&[v(-0.24, -1.08, 4.66), v(0.24, -1.08, 4.66)], &[0.11, 0.11], 1), 0.03));
    } else if kind == "baboon" {
        ops.push(add(ee(v(0.0, 0.25, 4.9), v(1.35, 1.0, 1.05)), 0.15));
        ops.push(add(lim(&[v(0.0, -0.6, 4.95), v(0.0, -1.65, 4.75)], &[0.6, 0.48], 2), 0.12));
        ops.push(add(lim(&[v(-0.6, -0.85, 5.5), v(0.6, -0.85, 5.5)], &[0.24, 0.24], 1), 0.08));
        ops.push(sub(lim(&[v(-0.5, -1.85, 4.6), v(0.0, -2.2, 4.6), v(0.5, -1.85, 4.6)], &[0.1; 3], 3), 0.04));
        for sx in [-1.0, 1.0] {
            ops.push(sub(lim(&[v(sx * 0.32, -1.02, 5.24), v(sx * 0.36, -1.3, 5.2)], &[0.12, 0.1], 1), 0.04));
            for j in 0..3 {
                let j = f64::from(j);
                let pts = [v(sx * (0.85 + 0.15 * j), -0.75 + 0.5 * j, 5.6), v(sx * (1.15 + 0.1 * j), -0.6 + 0.45 * j, 4.4)];
                ops.push(sub(lim(&pts, &[0.1, 0.1], 1), 0.06));
            }
        }
    } else if kind == "jackal" {
        ops.push(add(lim(&[v(0.0, -0.5, 5.15), v(0.0, -1.5, 4.9), v(0.0, -2.15, 4.8)], &[0.62, 0.42, 0.34], 3), 0.12));
        for sx in [-1.0, 1.0] {
            let pts = [v(sx * 0.5, 0.0, 5.7), v(sx * 0.62, 0.05, 6.5), v(sx * 0.6, 0.1, 7.2)];
            ops.push(add(lim(&pts, &[0.42, 0.36, cfg.pick(0.24, 0.42)], 3), 0.08));
            ops.push(sub(Sphere(pp(v(sx * 0.42, -0.98, 5.4)), 0.16), 0.04));
        }
    } else {
        ops.push(add(
            lim(&[v(0.0, -0.75, 5.2), v(0.0, -1.3, 5.05), v(0.0, -1.45, 4.55)], &[0.5, 0.36, cfg.pick(0.22, 0.4)], 4),
            0.08,
        ));
        for sx in [-1.0, 1.0] {
            ops.push(add(ee(v(sx * 0.55, -0.68, 5.3), v(0.24, 0.26, 0.26)), 0.03));
            ops.push(sub(lim(&[v(sx * 0.72, -0.85, 5.05), v(sx * 0.72, -0.8, 4.5)], &[0.1, 0.1], 1), 0.04));
        }
    }
    ops
}
