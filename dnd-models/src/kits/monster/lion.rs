//! Parts of `detailed/lion.py` that other figures use.
use crate::geom::{rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::parts;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Head center and frame, and the joints of the legs. Front: point of shoulder, elbow, carpus, paw; hind: hip, stifle,
/// hock, paw.
pub struct Skeleton {
    pub head_c: V3,
    pub head_r: M3,
    pub rf: [V3; 4],
    pub lf: [V3; 4],
    pub lh: [V3; 4],
    pub rh: [V3; 4],
}

impl Skeleton {
    /// Joints of a leg by its key: rf, lf, lh or rh.
    pub fn leg(&self, key: &str) -> &[V3; 4] {
        match key {
            "rf" => &self.rf,
            "lf" => &self.lf,
            "lh" => &self.lh,
            _ => &self.rh,
        }
    }
}

pub fn skeleton(g: f64) -> Skeleton {
    Skeleton {
        head_c: v(0.3, -7.2, g + 8.2),
        head_r: rot(-8.0, 0.0, 10.0), // muzzle a little down, head turned to its left
        rf: [v(-1.7, -3.9, g + 8.0), v(-2.0, -2.5, g + 4.8), v(-1.9, -4.3, g + 1.9), v(-1.9, -4.8, g + 0.85)],
        lf: [v(1.7, -3.9, g + 8.0), v(2.0, -2.4, g + 5.2), v(2.0, -4.3, g + 3.9), v(2.0, -5.0, g + 3.2)],
        lh: [v(1.65, 5.4, g + 8.4), v(2.0, 2.6, g + 5.0), v(1.9, 7.2, g + 2.9), v(1.9, 6.5, g + 0.85)],
        rh: [v(-1.65, 5.4, g + 8.4), v(-2.0, 3.2, g + 4.8), v(-1.9, 7.8, g + 2.7), v(-1.9, 7.2, g + 0.85)],
    }
}

/// Short, broad snarling cat head (local -Y forward, +X the figure's left).
/// cheeks: factors on the size of the cheekbones. Returns (body ops, detail ops, ear ops).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, jaw_open: f64, cheeks: V3) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let cc = c;
    let p = |q: V3| cc + r * q * s;
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad * s, rr.map_or(r, |rr| r * rr));
    let (mut body, mut det, mut ears) = (Vec::new(), Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.25, 0.1), v(1.45, 1.55, 1.2), None), 0.0)); // rounded cranium
    body.push(add(e(v(0.0, 1.1, 0.55), v(0.4, 0.9, 0.45), None), 0.35 * s)); // sagittal crest
    body.push(add(e(v(0.0, -0.75, 0.42), v(1.1, 0.75, 0.66), None), 0.4 * s)); // forehead
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.18, -0.45, -0.35), v(0.72, 1.0, 0.72).zip(cheeks, |a, b| a * b), None), 0.4 * s)); // zygomatic cheeks
        body.push(add(e(v(sx * 0.7, -1.3, 0.58), v(0.5, 0.36, 0.24), Some(rot(0.0, -sx * 14.0, 0.0))), 0.2 * s)); // heavy brows
        body.push(add(e(v(sx * 0.46, -2.05, -0.5), v(0.5, 0.5, 0.45), None), 0.25 * s));
        // whisker pads
    }
    body.push(add(e(v(0.0, -1.55, -0.2), v(0.82, 0.9, 0.66), None), 0.4 * s)); // short muzzle
    body.push(add(e(v(0.0, -1.85, 0.12), v(0.46, 0.75, 0.38), None), 0.3 * s)); // nose bridge

    // open mouth: cut the gape, then the lower jaw swung down about its hinge
    body.push(sub(e(v(0.0, -1.7, -0.98), v(0.62, 1.15, 0.3), Some(rot(jaw_open * 0.45, 0.0, 0.0))), 0.1 * s));
    let piv = v(0.0, -0.2, -0.75);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let jj = |q: V3| cc + r * (piv + rj0 * (q - piv)) * s;
    let rj = r * rj0;
    body.push(add(Ellipsoid(jj(v(0.0, -1.2, -1.05)), v(0.75, 1.1, 0.38) * s, rj), 0.3 * s)); // lower jaw
    body.push(add(Ellipsoid(jj(v(0.0, -1.95, -1.08)), v(0.45, 0.4, 0.32) * s, rj), 0.2 * s)); // chin
    body.push(add(Ellipsoid(jj(v(0.0, -1.45, -0.86)), v(0.42, 0.95, 0.16) * s, rj), 0.08 * s)); // tongue

    // ---- crisp details
    det.push(add(e(v(0.0, -2.45, -0.1), v(0.36, 0.22, 0.22), None), 0.1 * s)); // broad nose leather
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(p(v(sx * 0.15, -2.66, -0.16)), 0.09 * s), 0.03 * s));
        // nostrils
    }
    det.push(sub(Cone(p(v(0.0, -2.6, -0.3)), p(v(0.0, -2.45, -0.62)), 0.06 * s, 0.06 * s), 0.04 * s)); // philtrum
    if !cfg.fdm {
        for k in 0..3 {
            // snarl wrinkles across the nose bridge
            let y = -1.45 - 0.22 * k as f64;
            det.push(sub(
                Cone(p(v(-0.42, y, 0.28 - 0.03 * k as f64)), p(v(0.42, y, 0.28 - 0.03 * k as f64)), 0.05 * s, 0.05 * s),
                0.04 * s,
            ));
        }
    }
    for sx in [-1.0, 1.0] {
        let sl = rot(0.0, -sx * 12.0, 0.0);
        let ec = v(sx * 0.68, -1.32, 0.2);
        det.push(sub(e(v(ec[0], ec[1] - 0.08, ec[2]), v(0.46, 0.28, 0.28), Some(sl)), 0.08 * s)); // almond socket
        det.push(add(Sphere(p(ec), 0.32 * s), 0.03 * s)); // eyeball, forward-facing
        det.push(add(e(v(ec[0], ec[1] - 0.15, ec[2] + 0.25), v(0.44, 0.22, 0.12), Some(sl)), 0.06 * s)); // upper lid, lowered
        det.push(add(e(v(ec[0], ec[1] - 0.14, ec[2] - 0.24), v(0.38, 0.2, 0.09), Some(sl)), 0.05 * s)); // lower lid
        if !cfg.fdm {
            // slit pupil, whisker-root dots
            det.push(sub(
                Cone(p(v(ec[0], ec[1] - 0.33, ec[2] - 0.15)), p(v(ec[0], ec[1] - 0.33, ec[2] + 0.15)), 0.05 * s, 0.05 * s),
                0.02 * s,
            ));
            for (_, (dz, dy)) in [(0.12, -0.15), (-0.08, -0.05), (-0.28, 0.05)].into_iter().enumerate() {
                for i in 0..3 {
                    let q = v(sx * (0.72 + 0.1 * i as f64), -2.2 + dy + 0.18 * i as f64, -0.45 + dz);
                    det.push(add(Sphere(p(q), cfg.r_feature(0.07 * s)), 0.015 * s));
                }
            }
        }
        // canines: long, the upper ones overlapping the lower lip line
        det.push(add(
            Cone(p(v(sx * 0.4, -2.2, -0.75)), p(v(sx * 0.38, -2.15, -1.55)), cfg.r_feature(0.21 * s), cfg.tip(0.07 * s)),
            0.05 * s,
        ));
        det.push(add(
            Cone(jj(v(sx * 0.36, -1.95, -0.92)), jj(v(sx * 0.35, -2.0, -0.3)), cfg.r_feature(0.19 * s), cfg.tip(0.07 * s)),
            0.05 * s,
        ));
        // lips drawn back from the teeth
        det.extend(parts::bezier_tube_ops(
            p(v(sx * 0.8, -1.0, -0.82)),
            p(v(sx * 0.72, -1.7, -0.82)),
            p(v(sx * 0.3, -2.35, -0.78)),
            0.17 * s,
            0.14 * s,
            6,
            0.06 * s,
        ));
        det.extend(parts::bezier_tube_ops(
            jj(v(sx * 0.62, -0.95, -1.0)),
            jj(v(sx * 0.55, -1.6, -0.98)),
            jj(v(sx * 0.22, -2.1, -0.95)),
            0.16 * s,
            0.13 * s,
            6,
            0.06 * s,
        ));
        for k in 0..2 {
            // premolars
            let yk = -1.4 + 0.35 * k as f64;
            det.push(add(
                Cone(p(v(sx * 0.56, yk, -0.78)), p(v(sx * 0.56, yk, -1.08)), cfg.r_feature(0.15 * s), cfg.tip(0.07 * s)),
                0.03 * s,
            ));
        }
    }
    for k in 0..4 {
        // small incisors between the canines
        let x = -0.24 + 0.16 * k as f64;
        det.push(add(Sphere(p(v(x, -2.32, -0.82)), cfg.r_feature(0.11 * s)), 0.03 * s));
        det.push(add(Sphere(jj(v(x * 0.9, -2.05, -0.88)), cfg.r_feature(0.1 * s)), 0.03 * s));
    }
    // ears: small and rounded, set wide, laid back and out for the snarl, each cupped
    let t = cfg.pick(0.6, 1.1);
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 1.0, 0.55, 0.85));
        let tip = p(v(sx * 1.6, 1.25, 1.45));
        let opening = r * v(sx * 0.6, -0.6, 0.45).unit();
        let side = opening.cross(tip - b0);
        ears.push(add(FlatCone::new(b0, tip, 0.62 * s, cfg.r_feature(0.32 * s), t, side).rounded(0.35 * t), 0.2 * s));
        let cut = opening * (t * 0.5 + 0.08);
        ears.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.42 * s, 0.15 * s, 0.5 * s, side),
            0.1 * s,
        ));
    }
    (body, det, ears)
}
