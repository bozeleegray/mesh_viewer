//! Parts of people: hands, a head, skulls and bones, from `detailed/bandit_kit.py`, `biped.py` and `parts.py`.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::sculpt::Place;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Hand round a haft of radius rh at c: back of the hand toward `out`, four fingers (three on FDM), the thumb over the
/// index finger at the `thumb` (+1 or -1 along the axis) end.
pub fn grip(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, thumb: f64) -> Vec<Op> {
    let m = basis(axis, out);
    let [u, w_out, w] = m.0;
    let nf = if cfg.fdm { 3 } else { 4 };
    let rf = cfg.pick(0.27, 0.5) * s.max(0.9);
    let sp = cfg.pick(0.52, 0.92) * s;
    let mut ops = vec![
        add(Ellipsoid(c + w_out * (rh + 0.42 * s), v(0.72, 0.42, nf as f64 * sp * 0.55 + 0.15) * s, m), 0.25 * s),
        add(Ellipsoid(c + w_out * (rh + 0.2 * s) - w * (thumb * 0.1 * s) + u * (0.35 * s), v(0.55, 0.5, 0.85) * s, m), 0.25 * s),
    ];
    let rr = rh + rf * 0.92;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (w_out * a.to_radians().cos() + u * a.to_radians().sin()) * r;
    let mid = (nf - 1) as f64 / 2.0;
    for i in 0..nf {
        let z = (i as f64 - mid) * sp;
        let end = 245.0 * (1.0 - 0.08 * (i as f64 - mid + 0.5 * thumb).abs());
        ops.push(add(Sphere(ring(z, -35.0, rr + 0.1 * s), rf * 1.18), 0.08 * s));
        for (a, b) in [(-35.0, 55.0), (55.0, 140.0), (140.0, end)] {
            ops.push(add(Cone(ring(z, a, rr), ring(z, b, rr), rf, rf), 0.05 * s));
        }
        for a in [55.0, 140.0] {
            ops.push(add(Sphere(ring(z, a, rr + 0.03 * s), rf * 1.08), 0.04 * s));
        }
    }
    let zt = thumb * (mid * sp + 0.25 * s);
    let t0 = c + w_out * (rh + 0.3 * s) + u * (rh + 0.35 * s) + w * (zt - thumb * 0.4 * s);
    let t1 = c + w_out * (0.05 * s) - u * (rh + 0.35 * s) + w * (zt + thumb * 0.1 * s);
    ops.push(add(Ellipsoid(c + w_out * (rh + 0.15 * s) + u * (rh + 0.35 * s) + w * (zt - thumb * 0.85 * s), v(0.42, 0.38, 0.6) * s, m), 0.15 * s));
    ops.push(add(Cone(t0, t1, 0.3 * s, cfg.r_feature(0.25 * s)), 0.1 * s));
    ops
}

/// Open hand: fingers along `fwd`, curled toward the palm, the thumb apart (on the side of -palm x fwd when `left`).
pub fn open_hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, curl: f64, spread: f64, left: bool) -> Vec<Op> {
    let f = fwd.unit();
    let pn = (palm - f * palm.dot(f)).unit();
    let sd = pn.cross(f) * if left { 1.0 } else { -1.0 };
    let m = M3([sd, pn, f]);
    let mut ops = vec![add(Ellipsoid(c, v(0.82, 0.36, 0.88) * s, m), 0.18 * s)];
    let rf = cfg.pick(0.23, 0.46) * s;
    let nf = if cfg.fdm { 3 } else { 4 };
    for (i, x) in linspace(-0.56, 0.56, nf).enumerate() {
        let ln = (1.0 - 0.13 * (i as f64 - 1.2).abs()) * s;
        let a = c + sd * (x * s) + f * (0.75 * s);
        let d = (f + sd * (x * spread)).unit();
        let b = a + d * (0.6 * ln) + pn * (0.08 * s);
        let e = b + (d + pn * curl).unit() * (0.5 * ln);
        let t = e + (d + pn * (curl * 2.4)).unit() * (0.4 * ln);
        ops.push(add(Sphere(a, rf * 1.15), 0.05 * s));
        ops.push(add(Cone(a, b, rf * 1.05, rf), 0.06 * s));
        ops.push(add(Cone(b, e, rf, rf * 0.95), 0.04 * s));
        ops.push(add(Cone(e, t, rf * 0.95, rf * 0.88), 0.04 * s));
    }
    let t0 = c - sd * (0.6 * s) + pn * (0.12 * s) - f * (0.2 * s);
    let t1 = t0 - sd * (0.5 * s) + f * (0.55 * s) + pn * (0.32 * s);
    ops.push(add(Cone(t0, t1, 0.32 * s, 0.26 * s), 0.12 * s));
    ops.push(add(Cone(t1, t1 + (f + pn * 0.6).unit() * (0.55 * s), 0.26 * s, rf), 0.05 * s));
    ops
}

/// Human skull that faces -Y of m; c is the middle of the cranium.
pub fn skull(cfg: &Cfg, c: V3, m: M3, s: f64, jaw: bool) -> Vec<Op> {
    let l = Place::new(c, m, s);
    let t = |r: f64| cfg.r_feature(r * s) / s;
    let mut ops = vec![
        add(l.ell([0.0, 0.2, 0.0], [1.95, 2.3, 2.0], M3::ID), 0.1),
        add(l.ell([0.0, -1.55, -1.05], [1.35, 1.0, 1.25], M3::ID), 0.55 * s),
        add(l.ell([0.0, -1.9, 0.25], [1.6, 0.6, 0.55], M3::ID), 0.35 * s),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell([sx * 1.35, -1.25, -0.65], [0.6, 0.75, 0.42], M3::ID), 0.3 * s));
        ops.push(add(l.ell([sx * 1.85, 0.2, -0.9], [0.35, 0.7, 0.6], M3::ID), 0.3 * s));
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.ball([sx * 0.74, -2.2, -0.3], 0.64), 0.12 * s));
        ops.push(sub(l.ell([sx * 1.95, -1.0, 0.2], [0.35, 0.7, 0.6], M3::ID), 0.25 * s));
    }
    ops.push(sub(l.cone([0.0, -2.55, -0.7], [0.0, -2.55, -1.35], 0.14, 0.33), 0.08 * s));
    for a in linspace(-58.0, 58.0, if cfg.fdm { 5 } else { 8 }) {
        let (sn, cs) = f64::to_radians(a).sin_cos();
        ops.push(add(l.ell([0.95 * sn, -1.55 - 0.9 * cs, -2.05], [t(0.2), t(0.2), t(0.34)], M3::ID), 0.04));
    }
    if jaw {
        ops.push(add(l.ell([0.0, -1.35, -3.05], [1.2, 1.05, 0.42], M3::ID), 0.15 * s));
        for sx in [-1.0, 1.0] {
            ops.push(add(l.cone([sx * 1.15, -0.9, -2.95], [sx * 1.45, 0.1, -1.2], 0.42, 0.4), 0.15 * s));
        }
    }
    ops
}

/// Long bone with two knobs at each end.
pub fn bone(cfg: &Cfg, a: V3, b: V3, r: f64, knob: f64) -> Vec<Op> {
    let d = (b - a).unit();
    let u = basis(d, if d[2].abs() > 0.9 { v(1.0, 0.0, 0.0) } else { UP }).0[0];
    let r = cfg.r_haft(r);
    let mut ops = vec![add(Cone(a, b, r, r * 0.95), 0.05)];
    for (end, sgn) in [(a, 1.0), (b, -1.0)] {
        for s in [-1.0, 1.0] {
            ops.push(add(Cone(end + d * (sgn * 0.4 * knob), end + u * (s * knob * 0.55), knob * 0.62, knob * 0.62), 0.25 * knob));
        }
    }
    ops
}

/// Adult head that faces -Y of m, without hair; `open`: how far the mouth gapes (0 shut, 1.5 a scream).
pub fn head(cfg: &Cfg, c: V3, m: M3, s: f64, open: f64) -> Vec<Op> {
    let l = Place::new(c, m, s);
    let id = M3::ID;
    let drop = 0.75 * open;
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.82, 2.2, 2.15], id), 0.1),
        add(l.ell([0.0, -0.95, -0.65], [1.42, 1.35, 1.45], id), 0.6 * s),
        add(l.ell([0.0, -1.92, 0.42], [1.3, 0.36, 0.3], id), 0.3 * s),
        add(l.ell([0.0, -1.75, -1.95 - drop], [0.66, 0.5, 0.5], id), 0.35 * s),
    ];
    for sx in [-1.0, 1.0] {
        o.push(add(l.cone([sx * 1.3, 0.15, -0.95], [sx * 1.15, -0.55, -1.85 - 0.6 * drop], 0.5, 0.46), 0.35 * s));
        o.push(add(l.cone([sx * 1.15, -0.55, -1.85 - 0.6 * drop], [sx * 0.5, -1.62, -2.05 - drop], 0.46, 0.42), 0.35 * s));
        o.push(add(l.ell([sx, -1.55, -0.45], [0.58, 0.55, 0.38], rot(0.0, 0.0, -sx * 20.0)), 0.3 * s));
    }
    o.push(sub(l.ball([0.0, -2.32, 0.42], 0.2), 0.12 * s));
    for sx in [-1.0, 1.0] {
        o.push(sub(l.ell([sx * 0.62, -2.12, 0.0], [0.46, 0.34, 0.32], id), 0.12 * s));
        o.push(add(l.ball([sx * 0.62, -1.9, -0.03], 0.33), 0.03));
        if !cfg.fdm {
            o.push(add(l.ell([sx * 0.62, -2.0, 0.24], [0.42, 0.19, 0.1], rot(14.0, 0.0, 0.0)), 0.05 * s));
            o.push(add(l.ell([sx * 0.62, -1.96, -0.29], [0.35, 0.13, 0.08], id), 0.06 * s));
            o.push(sub(l.ball([sx * 0.6, -2.25, -0.03], 0.1), 0.02));
        }
        o.push(add(l.ell([sx * 1.85, 0.25, -0.2], [0.24, 0.5, 0.72], rot(0.0, 0.0, sx * 18.0)), 0.12 * s));
        o.push(add(l.ell([sx * 0.3, -2.36, -0.86], [0.2, 0.22, 0.17], id), 0.08 * s));
    }
    o.push(add(l.cone([0.0, -2.15, 0.2], [0.0, -2.55, -0.72], 0.2, 0.27), 0.12 * s));
    o.push(add(l.ball([0.0, -2.6, -0.78], 0.27), 0.1 * s));
    if open > 0.0 {
        for sx in [-1.0, 1.0] {
            o.push(add(l.ell([sx * 1.02, -0.95, -1.75 - 0.4 * drop], [0.42, 0.75, 0.5 + 0.55 * drop], id), 0.3 * s)); // cheek
        }
        o.push(add(l.ell([0.0, -2.12, -1.12 - 0.1 * drop], [0.72, 0.28, 0.22], id), 0.15 * s)); // upper lip
        o.push(sub(l.ell([0.0, -2.0, -1.5 - 0.55 * drop], [0.5 + 0.22 * drop, 0.95, 0.16 + 0.5 * drop], id), 0.08 * s));
        o.push(add(l.cuboid([0.0, -1.72, -1.42 - 0.1 * drop], [0.42, 0.14, 0.13], 0.05, id), 0.03)); // teeth
    } else {
        o.push(add(l.ell([0.0, -2.2, -1.36], [0.5, 0.2, 0.13], id), 0.05 * s));
        o.push(add(l.ell([0.0, -2.14, -1.6], [0.42, 0.2, 0.15], id), 0.05 * s));
        o.push(sub(l.cone([-0.52, -2.3, -1.47], [0.52, -2.3, -1.47], 0.07, 0.07), 0.03 * s));
    }
    o
}
