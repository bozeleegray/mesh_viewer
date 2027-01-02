//! Parts of a sheep: curly fleece, fleece that stands on end, head and legs. From the ewe and the lambs of `stone_wall`.
use crate::Cfg;
use crate::geom::{M3, V3, rot, v};
use crate::kits::place::Local;
use crate::kits::sculpt::vine;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Op, Sphere, add, sub};

/// Fleece: an ellipsoid covered with curls of radius r.
pub fn fleece(o: &mut Vec<Op>, body: Ellipsoid, r: f64, k: f64) {
    let Ellipsoid(c, e, m) = body;
    let mut rng = Rng::new(17);
    let mean = (e[0] * e[1] + e[1] * e[2] + e[2] * e[0]) / 3.0;
    let n = (4.0 * std::f64::consts::PI * mean / (1.55 * r).powi(2)).ceil();
    o.push(add(body, k));
    for i in 0..n as usize {
        // even spread over the sphere, along a spiral
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n;
        let (s, cs) = (2.399_963 * i as f64).sin_cos();
        let w = (1.0 - z * z).sqrt();
        let r = r * rng.uniform(0.85, 1.12);
        let q = v(w * cs, w * s, z).zip(e, |d, e| d * (e - 0.45 * r));
        o.push(add(Sphere(c + m * q, r), 0.06));
    }
}

/// Fleece (or plumage) charged with static electricity: an ellipsoid whose tufts stand straight out, `l` long and about `gap` apart.
pub fn charged(cfg: &Cfg, o: &mut Vec<Op>, body: Ellipsoid, l: f64, gap: f64, k: f64) {
    let Ellipsoid(c, e, m) = body;
    let mut rng = Rng::new(23);
    let mean = (e[0] * e[1] + e[1] * e[2] + e[2] * e[0]) / 3.0;
    let n = (4.0 * std::f64::consts::PI * mean / (gap * gap)).ceil();
    o.push(add(body, k));
    for i in 0..n as usize {
        // even spread over the sphere, along a spiral
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n;
        let (s, cs) = (2.399_963 * i as f64).sin_cos();
        let w = (1.0 - z * z).sqrt();
        let d = v(w * cs, w * s, z);
        let normal = d.zip(e, |d, e| d / e).unit();
        let root = d.zip(e, |d, e| d * e) - normal * 0.35;
        let tip = root + normal * (0.35 + l * rng.uniform(0.85, 1.1));
        o.push(add(Cone(c + m * root, c + m * tip, cfg.r_feature(0.36 * gap), cfg.tip(0.16)), 0.08));
    }
}

/// Head of a sheep in the frame h: the skull has a radius of about 1, the muzzle points toward -Y.
pub fn head(cfg: &Cfg, h: &Local, sleepy: bool) -> Vec<Op> {
    let mm = |r: f64| r / h.s; // a length that does not grow with the head
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [0.82, 0.95, 0.85]), 0.12),
        add(h.cone([0.0, -0.55, 0.0], [0.0, -1.55, -0.48], 0.58, 0.45), 0.2),
        add(h.cone([0.0, -0.5, -0.5], [0.0, -1.4, -0.82], 0.42, 0.33), 0.12),
        add(h.ell([0.0, -1.68, -0.55], [0.5, 0.42, 0.42]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        // ears out to the sides, hanging a little
        let ear = [0.75, mm(cfg.pick(0.42, 0.52)), 0.4];
        o.push(add(h.ell_r([1.2 * s, 0.12, 0.08], ear, rot(0.0, 22.0 * s, 0.0)), 0.08));
        o.push(add(h.sphere([0.62 * s, -0.58, 0.2], mm(cfg.pick(0.25, 0.34)).max(0.18)), 0.02));
        if sleepy {
            o.push(add(h.ell([0.62 * s, -0.6, 0.35], [0.25, 0.27, 0.14]), 0.03)); // heavy lid
        }
    }
    if h.s > 1.5 {
        let line = [[-0.52, -1.35, -0.7], [-0.36, -1.85, -0.74], [0.0, -2.08, -0.72], [0.36, -1.85, -0.74], [0.52, -1.35, -0.7]];
        o.push(sub(h.vine(&line, &[mm(cfg.pick(0.16, 0.25)); 5]), 0.02));
        if !cfg.fdm {
            o.extend([-0.2, 0.2].map(|x| sub(h.ell([x, -2.08, -0.42], [0.09, 0.13, 0.13]), 0.02)));
        }
    }
    // wool between the ears
    let r = mm(cfg.pick(0.5, 0.65)).max(0.36);
    for q in [[0.0, -0.42, 0.72], [0.42, -0.1, 0.68], [-0.42, -0.1, 0.68], [0.0, 0.15, 0.82], [0.5, 0.42, 0.5], [-0.5, 0.42, 0.5]] {
        o.push(add(h.sphere(q, r), 0.05));
    }
    o
}

/// Leg along the points down to a cloven hoof that points toward `toe`.
pub fn leg(cfg: &Cfg, pts: [V3; 3], thick: f64, toe: V3) -> Vec<Op> {
    let r = cfg.r_haft(0.45).max(0.55 * thick);
    let (hoof, t) = (pts[2], toe.unit());
    let side = v(-t[1], t[0], 0.0);
    let mut o = vec![
        add(vine(&pts, &[thick, r, r]), 0.12),
        add(Cone(hoof, hoof + t * 0.35 + v(0.0, 0.0, -0.15), r + 0.1, r + 0.08), 0.04),
    ];
    if !cfg.fdm {
        let m = M3([side, t, v(0.0, 0.0, 1.0)]);
        o.push(sub(Cuboid(hoof + t * (r + 0.4), v(0.12, 0.35, 0.6), 0.03, m), 0.02));
    }
    o
}
