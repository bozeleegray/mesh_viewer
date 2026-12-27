//! The Lion's pose and head (`detailed/lion.py`), which its winged kin share.
use super::bones::bezier_tube;
use super::limbs::FlatCone;
use super::wolf::{Leg, Skeleton};
use crate::geom::{rot, v, M3, V3};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Joints of the Lion, stalking on ground at height g: the muzzle a little down, the head turned to its left.
pub fn skeleton(g: f64) -> Skeleton {
    let leg = |q: [[f64; 3]; 4]| -> Leg { q.map(|q| v(q[0], q[1], g + q[2])) };
    Skeleton {
        head: v(0.3, -7.2, g + 8.2),
        head_r: rot(-8.0, 0.0, 10.0),
        right_fore: leg([[-1.7, -3.9, 8.0], [-2.0, -2.5, 4.8], [-1.9, -4.3, 1.9], [-1.9, -4.8, 0.85]]),
        left_fore: leg([[1.7, -3.9, 8.0], [2.0, -2.4, 5.2], [2.0, -4.3, 3.9], [2.0, -5.0, 3.2]]),
        left_hind: leg([[1.65, 5.4, 8.4], [2.0, 2.6, 5.0], [1.9, 7.2, 2.9], [1.9, 6.5, 0.85]]),
        right_hind: leg([[-1.65, 5.4, 8.4], [-2.0, 3.2, 4.8], [-1.9, 7.8, 2.7], [-1.9, 7.2, 0.85]]),
    }
}

/// Short, broad snarling cat head (local -Y forward, +X the figure's left).
/// Returns (body ops, detail ops, ear ops).
pub fn head_ops(cfg: &Cfg, cc: V3, r: M3, s: f64, jaw_open: f64) -> (Vec<Op>, Vec<Op>, Vec<Op> /*None*/) {
    let p = |q: V3| cc + r * q * s;
    let e = |q: V3, rad: V3, rr: M3| Ellipsoid(p(q), rad * s, r * rr);
    let rf = |r| cfg.r_feature(r);
    let (mut body, mut det, mut ears) = (Vec::new(), Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.25, 0.1), v(1.45, 1.55, 1.2), M3::ID), 0.0)); // rounded cranium
    body.push(add(e(v(0.0, 1.1, 0.55), v(0.4, 0.9, 0.45), M3::ID), 0.35 * s)); // sagittal crest
    body.push(add(e(v(0.0, -0.75, 0.42), v(1.1, 0.75, 0.66), M3::ID), 0.4 * s)); // forehead
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.18, -0.45, -0.35), v(0.72, 1.0, 0.72), M3::ID), 0.4 * s)); // zygomatic cheeks
        body.push(add(e(v(sx * 0.7, -1.3, 0.58), v(0.5, 0.36, 0.24), rot(0.0, -sx * 14.0, 0.0)), 0.2 * s)); // heavy brows

        // whisker pads
        body.push(add(e(v(sx * 0.46, -2.05, -0.5), v(0.5, 0.5, 0.45), M3::ID), 0.25 * s));
    }
    body.push(add(e(v(0.0, -1.55, -0.2), v(0.82, 0.9, 0.66), M3::ID), 0.4 * s)); // short muzzle
    body.push(add(e(v(0.0, -1.85, 0.12), v(0.46, 0.75, 0.38), M3::ID), 0.3 * s)); // nose bridge

    // open mouth: cut the gape, then the lower jaw swung down about its hinge
    body.push(sub(e(v(0.0, -1.7, -0.98), v(0.62, 1.15, 0.3), rot(jaw_open * 0.45, 0.0, 0.0)), 0.1 * s));
    let piv = v(0.0, -0.2, -0.75);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let jj = |q: V3| cc + r * (piv + rj0 * (q - piv)) * s;
    let rj = r * rj0;
    body.push(add(Ellipsoid(jj(v(0.0, -1.2, -1.05)), v(0.75, 1.1, 0.38) * s, rj), 0.3 * s)); // lower jaw
    body.push(add(Ellipsoid(jj(v(0.0, -1.95, -1.08)), v(0.45, 0.4, 0.32) * s, rj), 0.2 * s)); // chin
    body.push(add(Ellipsoid(jj(v(0.0, -1.45, -0.86)), v(0.42, 0.95, 0.16) * s, rj), 0.08 * s)); // tongue

    // crisp details
    det.push(add(e(v(0.0, -2.45, -0.1), v(0.36, 0.22, 0.22), M3::ID), 0.1 * s)); // broad nose leather
    for sx in [-1.0, 1.0] {
        // nostrils
        det.push(sub(Sphere(p(v(sx * 0.15, -2.66, -0.16)), 0.09 * s), 0.03 * s));
    }
    det.push(sub(Cone(p(v(0.0, -2.6, -0.3)), p(v(0.0, -2.45, -0.62)), 0.06 * s, 0.06 * s), 0.04 * s)); // philtrum
    if !cfg.fdm {
        // snarl wrinkles across the nose bridge
        for k in (0..3).map(f64::from) {
            let y = -1.45 - 0.22 * k;
            det.push(sub(Cone(p(v(-0.42, y, 0.28 - 0.03 * k)), p(v(0.42, y, 0.28 - 0.03 * k)), 0.05 * s, 0.05 * s), 0.04 * s));
        }
    }
    for sx in [-1.0, 1.0] {
        let sl = rot(0.0, -sx * 12.0, 0.0);
        let ec = v(sx * 0.68, -1.32, 0.2);
        det.push(sub(e(v(ec[0], ec[1] - 0.08, ec[2]), v(0.46, 0.28, 0.28), sl), 0.08 * s)); // almond socket
        det.push(add(Sphere(p(ec), 0.32 * s), 0.03 * s)); // eyeball, forward-facing
        det.push(add(e(v(ec[0], ec[1] - 0.15, ec[2] + 0.25), v(0.44, 0.22, 0.12), sl), 0.06 * s)); // upper lid, lowered
        det.push(add(e(v(ec[0], ec[1] - 0.14, ec[2] - 0.24), v(0.38, 0.2, 0.09), sl), 0.05 * s)); // lower lid

        // slit pupil, whisker-root dots
        if !cfg.fdm {
            det.push(sub(
                Cone(p(v(ec[0], ec[1] - 0.33, ec[2] - 0.15)), p(v(ec[0], ec[1] - 0.33, ec[2] + 0.15)), 0.05 * s, 0.05 * s),
                0.02 * s,
            ));
            for (dz, dy) in [(0.12, -0.15), (-0.08, -0.05), (-0.28, 0.05)] {
                for i in (0..3).map(f64::from) {
                    let q = v(sx * (0.72 + 0.1 * i), -2.2 + dy + 0.18 * i, -0.45 + dz);
                    det.push(add(Sphere(p(q), rf(0.07 * s)), 0.015 * s));
                }
            }
        }
        // canines: long, the upper ones overlapping the lower lip line
        det.push(add(
            Cone(p(v(sx * 0.4, -2.2, -0.75)), p(v(sx * 0.38, -2.15, -1.55)), rf(0.21 * s), cfg.tip(0.07 * s)),
            0.05 * s,
        ));
        det.push(add(
            Cone(jj(v(sx * 0.36, -1.95, -0.92)), jj(v(sx * 0.35, -2.0, -0.3)), rf(0.19 * s), cfg.tip(0.07 * s)),
            0.05 * s,
        ));
        // lips drawn back from the teeth
        det.extend(bezier_tube(
            p(v(sx * 0.8, -1.0, -0.82)),
            p(v(sx * 0.72, -1.7, -0.82)),
            p(v(sx * 0.3, -2.35, -0.78)),
            0.17 * s,
            0.14 * s,
            6,
            0.06 * s,
        ));
        det.extend(bezier_tube(
            jj(v(sx * 0.62, -0.95, -1.0)),
            jj(v(sx * 0.55, -1.6, -0.98)),
            jj(v(sx * 0.22, -2.1, -0.95)),
            0.16 * s,
            0.13 * s,
            6,
            0.06 * s,
        ));
        // premolars
        for k in (0..2).map(f64::from) {
            let yk = -1.4 + 0.35 * k;
            det.push(add(
                Cone(p(v(sx * 0.56, yk, -0.78)), p(v(sx * 0.56, yk, -1.08)), rf(0.15 * s), cfg.tip(0.07 * s)),
                0.03 * s,
            ));
        }
    }
    // small incisors between the canines
    for k in (0..4).map(f64::from) {
        let x = -0.24 + 0.16 * k;
        det.push(add(Sphere(p(v(x, -2.32, -0.82)), rf(0.11 * s)), 0.03 * s));
        det.push(add(Sphere(jj(v(x * 0.9, -2.05, -0.88)), rf(0.1 * s)), 0.03 * s));
    }
    // ears: small and rounded, set wide, laid back and out for the snarl, each cupped
    let t = cfg.pick(0.6, 1.1);
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 1.0, 0.55, 0.85));
        let tip = p(v(sx * 1.6, 1.25, 1.45));
        let opening = r * v(sx * 0.6, -0.6, 0.45).unit();
        let side = opening.cross(tip - b0);
        ears.push(add(FlatCone::new(b0, tip, 0.62 * s, rf(0.32 * s), t, side).rounded(0.35 * t), 0.2 * s));
        let cut = opening * (t * 0.5 + 0.08);
        ears.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.42 * s, 0.15 * s, 0.5 * s, side),
            0.1 * s,
        ));
    }
    (body, det, ears)
}
