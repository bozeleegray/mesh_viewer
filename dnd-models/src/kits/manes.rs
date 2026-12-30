//! What the two manes (#1066; no Python original) have in common: the bloated head with sunken, blind-looking eyes and ragged teeth, long
//! hands with claws, and limbs with uneven, dead skin.
use crate::geom::{basis, v, M3, V3};
use crate::kits::folk::{curve, lock, Local};
use crate::kits::legends::hide;
use crate::kits::true_dragon::claw;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

/// Head in the frame l (origin between the ears, facing -y, about 4 units wide). gape: how far the mouth is open; the right eye is
/// larger than the left one.
pub fn head(cfg: &Cfg, l: &Local, gape: f64, seed: u64) -> Vec<Op> {
    let mut o = vec![
        add(hide(l.ell([0.0, 0.2, 0.45], [2.0, 2.05, 1.95]), 1.3, 0.14, seed), 0.1),
        add(hide(l.ell([0.35, 0.6, 1.3], [1.3, 1.3, 1.1]), 1.3, 0.14, seed + 1), 0.5), // swelling
        add(l.ell([0.0, -1.0, -0.75], [1.55, 1.25, 0.95]), 0.4),
        add(l.ell([0.0, -0.75, -1.45 - gape], [1.4, 1.35, 0.65]), 0.35), // lower jaw
        add(l.cone([0.0, 0.3, -0.6], [0.0, -0.1, -1.3 - gape], 1.5, 1.0), 0.4),
        sub(l.ell([0.0, -2.0, -1.12 - 0.5 * gape], [1.15, 1.35, 0.3 + 0.55 * gape]), 0.12),
    ];
    // teeth, no two alike
    let n = cfg.choose(6, 4);
    for i in 0..n {
        let t = -1.0 + 2.0 * (f64::from(i) + 0.5) / f64::from(n);
        let len = 0.5 + 0.22 * (2.6 * f64::from(i) + seed as f64).sin();
        let (x, y) = (0.95 * t, -1.95 + 0.75 * t * t);
        let r = cfg.pick(0.2, 0.36);
        o.push(add(l.cone([x, y, -0.8], [x * 1.05, y - 0.12, -0.95 - len], r + 0.06, r * 0.8), 0.04));
        let x = x + 0.9 / f64::from(n);
        o.push(add(l.cone([x, y + 0.1, -1.4 - gape], [x, y, -1.2 - gape + len], r + 0.06, r * 0.8), 0.04));
    }
    for (s, r) in [(-1.0, 0.56), (1.0, 0.42)] {
        o.push(sub(l.sphere([s * 0.82, -1.75, 0.35], r + 0.22), 0.18));
        o.push(add(l.sphere([s * 0.8, -1.45, 0.32], r), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.8 - 0.05, -1.47 - r, 0.34], 0.13), 0.02));
        }
        // sagging lids and brow
        o.push(add(l.tube(&[[s * 0.15, -1.85, 0.75], [s * 0.85, -1.85, 1.08], [s * 1.55, -1.3, 0.6]], &[0.3, 0.36, 0.28]), 0.18));
        o.push(add(l.tube(&[[s * 0.35, -1.9, -0.05], [s * 0.85, -1.9, -0.28], [s * 1.35, -1.55, 0.0]], &[cfg.pick(0.2, 0.3)]), 0.12));
        // torn ears
        let tip = [s * 3.0, 0.7, 0.95];
        o.push(add(l.tube(&[[s * 1.75, 0.2, 0.1], [s * 2.4, 0.35, 0.45], tip], &[0.62, 0.55, cfg.pick(0.28, 0.42)]), 0.15));
        o.push(sub(l.sphere([s * 2.55, 0.1, 0.95], 0.34), 0.08));
        o.push(sub(l.ell([s * 0.2, -2.3, -0.3], [0.16, 0.4, 0.24]), 0.06)); // no nose, two slits
    }
    // what is left of the hair
    for (i, (x, y, dx, dy)) in [(-0.9, 0.9, -1.3, 1.2), (0.3, 1.5, 0.4, 1.9), (1.2, 0.6, 1.5, 0.9)].into_iter().enumerate() {
        let q = [[x, y, 1.8], [x + 0.5 * dx, y + 0.5 * dy, 2.1 - 0.2 * i as f64], [x + dx, y + dy, 0.7]];
        o.extend(lock(cfg, l, &q, [1.0, 0.0, 0.0], 0.3, 2, (0.34, 0.24), 0.1));
    }
    o
}

/// Hand at the end of a forearm: the fingers point along d and are bent toward `palm`, each with a long claw. sx: -1 for a
/// right hand, 1 for a left one; s: size, 1 for a human's palm.
pub fn hand(cfg: &Cfg, sx: f64, c: V3, d: V3, palm: V3, s: f64) -> Vec<Op> {
    let d = d.unit();
    let n = palm.perp(d).unit();
    let side = n.cross(d);
    let mut o = vec![add(Ellipsoid(c, v(1.05, 0.6, 1.0) * s, M3([side, n, d])), 0.3)];
    let r = cfg.r_feature(0.33 * s);
    let k = cfg.choose(4, 3);
    for i in 0..k {
        let t = -1.0 + 2.0 * f64::from(i) / f64::from(k - 1);
        let e = (d + side * (0.38 * t)).unit();
        let a = c + side * (0.7 * t * s) + d * (0.5 * s);
        let (b, tip) = (a + e * (1.05 * s) - n * (0.25 * s), a + e * (1.95 * s) + n * (0.2 * s));
        o.push(add(curve(&[a, b, tip], &[1.1 * r, r, 0.9 * r]), 0.15));
        o.push(add(Sphere(b, 1.2 * r), 0.1));
        o.extend(claw(cfg, tip - e * (0.3 * r), e, n, 1.7 * s, 0.9 * r));
    }
    // thumb
    let e = (side * sx + d * 0.5 + n * 0.4).unit();
    let a = c + side * (0.7 * sx * s) - d * (0.2 * s);
    o.push(add(Cone(a, a + e * (1.1 * s), 1.1 * r, r), 0.15));
    o.extend(claw(cfg, a + e * (1.0 * s), (e + d * 0.6).unit(), n, 1.3 * s, 0.9 * r));
    o
}

/// Limb through these points with a swelling in the middle of each part and knobs at the joints. radii: one per point.
pub fn limb(p: &[V3], radii: &[f64], seed: u64) -> Vec<Op> {
    let mut o = Vec::new();
    for i in 1..p.len() {
        let (a, b, ra, rb) = (p[i - 1], p[i], radii[i - 1], radii[i]);
        let len = (b - a).len();
        o.push(add(hide(Cone(a, b, 0.92 * ra, 0.92 * rb), 1.4, 0.12, seed + i as u64), 0.35));
        o.push(add(Ellipsoid(a.lerp(b, 0.38), v(1.06 * ra, 1.06 * ra, 0.34 * len), basis(b - a, v(0.1, 1.0, 0.2))), 0.4));
        if i + 1 < p.len() {
            o.push(add(Sphere(b, 1.12 * rb), 0.25));
        }
    }
    o
}

/// Open sores on a body: cut with a swollen edge at these points of its surface, each with the outward direction and its radius.
pub fn sores(cfg: &Cfg, at: &[(V3, V3, f64)]) -> Vec<Op> {
    let mut o = Vec::new();
    for &(p, n, r) in at {
        o.push(add(crate::sdf::Ring(p, n.unit(), r, cfg.pick(0.24, 0.34)), 0.18));
        o.push(sub(Ellipsoid(p, v(0.75 * r, 0.75 * r, 0.4), basis(n, v(0.1, 0.2, 1.0))), 0.1));
    }
    o
}
