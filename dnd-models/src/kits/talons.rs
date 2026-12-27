//! The long, bony hand with hooked talons (`_hand` and `_digit` of `detailed/ghoul.py`).
use crate::Cfg;
use crate::geom::{M3, V3, v};
use crate::kits::snake::ProfileLimb;
use crate::sdf::{Cone, Ellipsoid, Op, add};

/// v turned about the unit axis by `deg` degrees.
pub fn turn(p: V3, axis: V3, deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    p * c + axis.cross(p) * s + axis * (axis.dot(p) * (1.0 - c))
}

/// The part of v across the unit vector d, as a unit vector.
fn across(p: V3, d: V3) -> V3 {
    (p - d * p.dot(d)).unit()
}

/// Bony finger or toe from `base`: waisted phalanges of the lengths `lens` with swollen knuckles, bending about `axis` by
/// `curl` degrees per joint, and a hooked talon. `dorsal`: the knuckle side.
#[allow(clippy::too_many_arguments)]
pub fn digit(cfg: &Cfg, ops: &mut Vec<Op>, base: V3, d: V3, axis: V3, lens: &[f64], r: f64, curl: f64, talon: f64, dorsal: V3) {
    let (mut p, mut d, axis) = (base, d.unit(), axis.unit());
    let min = cfg.pick(0.31, 0.5);
    for (i, l) in lens.iter().enumerate() {
        let q = p + d * *l;
        let rr = r * (1.0 - 0.1 * i as f64);
        let prof = [(0.0, rr * 1.18, rr * 1.12, 0.03), (0.45, rr * 0.92, rr * 0.86, 0.0), (1.0, rr * 1.04, rr, 0.02)];
        ops.push(add(ProfileLimb::with_min(min, p, q, across(dorsal, d), &prof), 0.07));
        p = q;
        d = turn(d, axis, curl).unit();
    }
    let (r0, r1) = ((r * 0.82).max(min), cfg.pick(0.09, 0.5));
    let at = |i: usize| r0 + (r1 - r0) * (i as f64 / 4.0).powf(2.5);
    for i in 0..4 {
        d = turn(d, axis, 10.0 * (1.0 + 0.3 * i as f64)).unit();
        let q = p + d * talon / 4.0;
        ops.push(add(Cone(p, q, at(i), at(i + 1)), if i == 0 { 0.04 } else { 0.0 }));
        p = q;
    }
}

/// Hand from the wrist towards `fwd`, its palm facing `palm`: tendons on the back, four fingers of three phalanges
/// fanned by `spread` degrees and a thumb of two.
#[allow(clippy::too_many_arguments)]
pub fn hand(cfg: &Cfg, wrist: V3, fwd: V3, palm: V3, s: f64, spread: f64, curl: f64, talon: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = across(palm, f);
    let sd = pn.cross(f).unit();
    let m = M3([sd, pn, f]);
    let c = wrist + f * 0.75 * s;
    let mut ops = vec![
        add(Ellipsoid(c - pn * 0.02, v(0.68, cfg.pick(0.3, 0.5), 0.85) * s, m), 0.22),
        add(Ellipsoid(c + pn * 0.12 - sd * 0.32 * s - f * 0.25 * s, v(0.26, 0.2, 0.36) * s, m), 0.18), // ball of the thumb
    ];
    let (r, tendon) = (cfg.pick(0.3, 0.5) * s, cfg.pick(0.1, 0.42));
    for a in [-1.5, -0.5, 0.5, 1.5f64] {
        let knuckle = c + f * 0.7 * s + sd * a * 0.32 * s;
        ops.push(add(Cone(wrist + f * 0.15 * s + sd * a * 0.12 * s - pn * 0.18 * s, knuckle - pn * 0.2 * s, tendon, tendon), 0.1));
        ops.push(add(Ellipsoid(knuckle - pn * 0.12 * s, v(0.22, 0.2, 0.24) * s, m), 0.08));
        let l = (0.95 - 0.13 * a.abs() - if a > 1.0 { 0.08 } else { 0.0 }) * s;
        digit(cfg, &mut ops, knuckle, turn(f, pn, a * spread), -sd, &[l, l * 0.72, l * 0.55], r, curl, talon * 0.95 * s, -pn);
    }
    let base = c - sd * 0.6 * s - f * 0.25 * s + pn * 0.12 * s;
    let d = (f * 0.6 - sd * 0.6 + pn * 0.5).unit();
    let dorsal = across(-pn - sd * 0.5, d);
    digit(cfg, &mut ops, base, d, -sd, &[0.6 * s, 0.48 * s], r * 1.05, 18.0, talon * 0.75 * s, dorsal);
    ops
}
