//! Parts of `detailed/undead.py` that other figures use.
use crate::geom::{v, M3, V3};
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::sdf::{add, sub, Cuboid, Op, Tube};
use crate::Cfg;

/// A long seamless tube as several Tube primitives of at most n segments sharing their end points, so each
/// is evaluated only over its own bounding box (one Tube over a whole coiled body evaluates every segment
/// across the whole body's box). Blend the chunks with a small k: they meet end to end with equal radii.
pub fn tube_chunks(q: &[V3], rs: &[f64], n: usize, exact: bool) -> Vec<Tube> {
    let ends = (0..q.len() - 1).step_by(n).map(|i| (i, (i + n).min(q.len() - 1)));
    ends.map(|(i, j)| Tube::new(&q[i..=j], &rs[i..=j], exact)).collect()
}

/// Flat strap (width w, thickness t) along a spline through pts, its broad face turned away from center.
pub fn strap_ops(pts: &[V3], center: V3, w: f64, t: f64, k: f64, n_per: usize) -> Vec<Op> {
    let q = spline(pts, n_per);
    let mut ops = Vec::new();
    for (a, b) in q.windows(2).map(|w| (w[0], w[1])) {
        let d = (b - a).unit();
        let mid = (a + b) / 2.0;
        let nr = mid - center;
        let nr = (nr - d * nr.dot(d)).unit();
        let wd = d.cross(nr);
        ops.push(add(Cuboid(mid, v(w / 2.0, t / 2.0, (b - a).len() / 2.0 + 0.12), 0.2f64.min(t * 0.4), M3([wd, nr, d])), k));
    }
    ops
}

/// Two-bone chain from S to H with segment lengths a, b; the middle joint bends toward pole.
pub fn ik(s: V3, top: V3, a: f64, b: f64, pole: V3) -> V3 {
    let dd = top - s;
    let l = dd.len();
    let d = dd / l;
    let l = l.min((a + b) * 0.999);
    let x = (a * a - b * b + l * l) / (2.0 * l);
    let h = (a * a - x * x).max(0.0).sqrt();
    let p = pole - d * pole.dot(d);
    s + d * x + p.unit() * h
}

/// Radius of a thin feature: at least half the minimum feature size plus a 0.04 mm margin, so that marching
/// cubes cannot erode it below the wall-thickness limit.
fn rf(cfg: &Cfg, r: f64) -> f64 {
    r.max(cfg.min_feature() / 2.0 + 0.04)
}

/// Anatomical skull facing local -Y; c is the cranium centre. Returns (ops, info).
pub fn skull_ops(cfg: &Cfg, c: V3, r: M3, s: f64, jaw_open: f64, teeth: bool) -> (Vec<Op>, SkullOpsInfo) {
    let l = Local::new(c, r, s);
    let mut ops = Vec::new();
    ops.push(add(l.ell([0.0, 0.3, 0.1], [1.9, 2.3, 2.05]), 0.0)); // cranium
    ops.push(add(l.ell([0.0, -1.15, 0.5], [1.7, 1.1, 1.45]), 0.5)); // frontal bone
    ops.push(add(l.ell([0.0, 1.55, -0.75], [1.45, 0.9, 1.0]), 0.5)); // occiput
    ops.push(add(l.ell([0.0, -1.95, 0.0], [1.55, 0.42, 0.4]), 0.3)); // brow ridge
    ops.push(add(l.ell([0.0, -1.7, -1.45], [1.05, 0.85, 0.72]), 0.45)); // maxilla
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell([sx * 1.3, -1.6, -0.78], [0.55, 0.55, 0.42]), 0.25)); // cheekbones
        ops.push(add(l.cone([sx * 1.45, -1.3, -0.85], [sx * 1.85, 0.05, -0.75], rf(cfg, 0.3) / s, rf(cfg, 0.26) / s), 0.15)); // zygomatic arches
        ops.push(add(l.ell([sx * 1.7, 0.45, -1.25], [0.3, 0.42, 0.42]), 0.2)); // mastoid
    }
    // mandible, hinged at the temporomandibular joints and opened by jaw_open degrees
    let hinge = v(0.0, -0.05, -1.2);
    let (ca, sa) = (jaw_open.to_radians().cos(), jaw_open.to_radians().sin());
    let rj = M3([v(1.0, 0.0, 0.0), v(0.0, ca, sa), v(0.0, -sa, ca)]);
    let j = |q: V3| hinge + rj * (q - hinge);
    ops.push(add(l.ell_r(j(v(0.0, -1.8, -2.68)).0, [0.8, 0.55, 0.48], rj), 0.25)); // chin
    for sx in [-1.0, 1.0] {
        ops.push(add(
            l.cone(j(v(sx * 0.55, -1.75, -2.68)).0, j(v(sx * 1.4, -0.5, -2.58)).0, rf(cfg, 0.4) / s, rf(cfg, 0.36) / s),
            0.2,
        )); // mandible body
        ops.push(add(
            l.cone(j(v(sx * 1.4, -0.5, -2.58)).0, j(v(sx * 1.6, -0.12, -1.35)).0, rf(cfg, 0.36) / s, rf(cfg, 0.3) / s),
            0.15,
        )); // ramus
        ops.push(add(
            l.cone(j(v(sx * 1.42, -0.6, -2.0)).0, j(v(sx * 1.4, -0.95, -1.5)).0, rf(cfg, 0.22) / s, rf(cfg, 0.18) / s),
            0.1,
        )); // coronoid process
    }
    for sx in [-1.0, 1.0] {
        // orbits, spaced so that the bridge of the nose between them stays thicker than the minimum feature
        ops.push(sub(l.sphere([sx * 0.85, -2.1, -0.35], cfg.pick(0.54, 0.44)), 0.12));
        ops.push(sub(l.sphere([sx * 0.8, -1.62, -0.42], cfg.pick(0.46, 0.38)), 0.15));
        ops.push(sub(l.ell([sx * 2.05, -0.55, -0.25], [0.35, 0.8, 0.7]), 0.3)); // temporal fossa
    }
    for sx in [-1.0, 1.0] {
        // nasal aperture: an inverted heart (the two lobes overlap, so no paper-thin septum)
        ops.push(sub(l.cone([sx * 0.1, -2.42, -0.82], [sx * 0.2, -2.42, -1.3], 0.17, 0.24), 0.06));
    }
    if teeth {
        for i in 0..8 {
            // upper teeth
            let a = (-60.0 + i as f64 * (120.0 / 7.0)).to_radians();
            ops.push(add(
                l.ell(
                    [0.92 * a.sin(), -1.62 - 0.88 * a.cos(), -2.08],
                    [rf(cfg, 0.19) / s, rf(cfg, 0.16) / s, rf(cfg, 0.3) / s],
                ),
                0.03,
            ));
        }
        for i in 0..8 {
            // lower teeth
            let a = (-58.0 + i as f64 * (116.0 / 7.0)).to_radians();
            ops.push(add(
                l.ell_r(
                    j(v(0.82 * a.sin(), -1.55 - 0.8 * a.cos(), -2.2)).0,
                    [rf(cfg, 0.18) / s, rf(cfg, 0.15) / s, rf(cfg, 0.27) / s],
                    rj,
                ),
                0.03,
            ));
        }
    }
    let info = SkullOpsInfo { base: l.p(0.0, 0.45, -1.55), top: l.p(0.0, 0.3, 2.15) };
    (ops, info)
}

pub struct SkullOpsInfo {
    pub base: V3,
    pub top: V3,
}
