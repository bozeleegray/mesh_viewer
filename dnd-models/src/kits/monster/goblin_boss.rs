//! Parts of `detailed/goblin_boss.py` that other figures use.
use crate::geom::{basis, linspace, v, M3, V3};
use crate::kits::monster::num::arange;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Prim, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Round shield board: centre c, frame M (columns: a, b, front normal), radius R, thickness t, the
/// front face domed by `dome`.
pub struct DomedDisc {
    c: V3,
    m: M3,
    r: f64,
    t: f64,
    dome: f64,
}

impl DomedDisc {
    pub fn new(c: V3, m: M3, r: f64, t: f64, dome: f64) -> DomedDisc {
        DomedDisc { c, m, r, t, dome }
    }
}

impl Prim for DomedDisc {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r + self.t + self.dome);
        (self.c - r, self.c + r)
    }
    fn at(&self, p: V3) -> f64 {
        let [qa, qb, qn] = self.m.inv(p - self.c).0;
        let rad = (qa * qa + qb * qb).sqrt();
        let qn = qn - self.dome * (1.0 - (rad / self.r).powi(2)).clamp(0.0, 1.0);
        let rr = 0.3f64.min(self.t * 0.4);
        let q0 = rad - self.r + rr;
        let q1 = qn.abs() - self.t / 2.0 + rr;
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr
    }
}

/// Wooden round shield: five planks with seams across a slightly domed face, an iron rim with nails, a
/// riveted domed boss and two sword cuts; battens on the back. Returns (ops, frame M, t).
pub fn shield_ops(cfg: &Cfg, c: V3, nrm: V3, up_hint: V3, r: f64) -> (Vec<Op>, M3, f64) {
    let (c, nrm) = (c, nrm.unit());
    let m = basis(nrm, up_hint); // columns: a (across the planks), b (along the planks), n
    let (a_, b_) = (m.0[0], m.0[1]);
    let t = cfg.pick(0.85, 1.1);
    let dome = 0.25;
    let front = |qa: f64, qb: f64| c + a_ * qa + b_ * qb + nrm * (t / 2.0 + dome * 0.0f64.max(1.0 - (qa * qa + qb * qb) / (r * r)));
    let mut ops = vec![add(DomedDisc::new(c, m, r, t, dome), 0.0)];
    for qa in [-1.74, -0.6, 0.55, 1.7] {
        // plank seams
        let span = (r * r - qa * qa).max(0.0).sqrt() - 0.65;
        let pts = linspace(-span, span, 7).map(|qb| front(qa + 0.03 * qb.sin(), qb)).collect::<Vec<_>>();
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(p + nrm * 0.05, q + nrm * 0.05, 0.1, 0.1), 0.03));
        }
    }
    let rim_r = cfg.r_feature(0.36).max(t / 2.0 + 0.06);
    let ring = arange(0.0, 361.0, 8.0)
        .map(|a| a.to_radians())
        .map(|a| c + (a_ * a.cos() + b_ * a.sin()) * r + nrm * dome * 0.05)
        .collect::<Vec<_>>();
    ops.push(add(Tube::new(&ring, &vec![rim_r; ring.len()], false), 0.08)); // iron rim, one smooth hoop
    for a in arange(12.0, 360.0, cfg.pick(40.0, 72.0)).map(|a| a.to_radians()) {
        // rim nails (fewer, as FDM makes them larger), low heads
        ops.push(add(Sphere(front((r - 0.45) * a.cos(), (r - 0.45) * a.sin()) - nrm * 0.06, cfg.r_feature(0.14)), 0.04));
    }
    let f0 = front(0.0, 0.0);
    ops.push(add(Ellipsoid(f0 - nrm * 0.15, v(1.15, 1.15, 0.75), m), 0.15)); // domed boss
    ops.push(add(Ellipsoid(f0 - nrm * 0.12, v(1.45, 1.45, cfg.pick(0.3, 0.45)), m), 0.1)); // flange
    for k in 0..5 {
        let ang = 2.0 * PI * k as f64 / 5.0 + 0.3;
        ops.push(add(Sphere(front(1.25 * ang.cos(), 1.25 * ang.sin()) + nrm * 0.1, cfg.r_feature(0.13)), 0.04));
    }
    if !cfg.fdm {
        // two sword cuts across the planks
        for ((a0, b0), (a1, b1)) in [((-2.2, 0.9), (-1.2, 1.9)), ((0.9, -2.2), (2.0, -1.1))] {
            ops.push(sub(Cone(front(a0, b0) + nrm * 0.05, front(a1, b1) + nrm * 0.05, 0.12, 0.05), 0.02));
        }
    }
    let back = c - nrm * t / 2.0;
    for qb in [-1.3, 1.3] {
        // battens on the back
        let span = (r * r - qb * qb).max(0.0).sqrt() - 0.5;
        let bt = cfg.pick(0.3, 0.55);
        ops.push(add(Cuboid(back + b_ * qb - nrm * (bt - 0.05), v(span, bt, bt), 0.12, m), 0.06));
    }
    (ops, m, t)
}
