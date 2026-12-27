//! Limbs, chains and flat blades that many figures use: from `detailed/young_dragon.py`, `gray_ooze.py`, `canine.py`.
use crate::geom::{basis, interp, linspace, M3, V3};
use crate::sdf::{add, Cone, Op, Prim, Tube};

/// Catmull-Rom curve through the points, n steps between two of them (`catmull`, `_curve`, `spline`).
pub fn catmull(pts: &[V3], n: usize) -> Vec<V3> {
    let m = pts.len();
    assert!(m > 1, "a curve needs two or more points");
    let mut c = vec![pts[0] * 2.0 - pts[1]];
    c.extend(pts);
    c.push(pts[m - 1] * 2.0 - pts[m - 2]);
    let mut out = Vec::with_capacity((m - 1) * n + 1);
    for w in c.windows(4) {
        let (p0, p1, p2, p3) = (w[0], w[1], w[2], w[3]);
        for i in 0..n {
            let t = i as f64 / n as f64;
            let (a, b) = (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3, p1 * 3.0 - p0 - p2 * 3.0 + p3);
            out.push((p1 * 2.0 + (p2 - p0) * t + a * (t * t) + b * (t * t * t)) * 0.5);
        }
    }
    out.push(pts[m - 1]);
    out
}

/// Seamless limb: a curve through the joints, the radius eased from joint to joint (`_limb`, `limb_tube`).
pub fn limb(joints: &[V3], radii: &[f64], n: usize) -> Tube {
    let q = catmull(joints, n);
    let knots: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
    let rs: Vec<f64> = linspace(0.0, 1.0, q.len()).map(|u| interp(u, &knots, radii)).collect();
    Tube::new(&q, &rs, true)
}

/// Cones from point to point, each blended by itself.
pub fn chain(pts: &[V3], radii: &[f64], k: f64) -> Vec<Op> {
    assert_eq!(pts.len(), radii.len());
    (1..pts.len()).map(|i| add(Cone(pts[i - 1], pts[i], radii[i - 1], radii[i]), k)).collect()
}

/// Flat rounded blade from `base` (half width r0) to `tip` (half width r1), `t` thick, its width along `side`.
pub struct FlatCone {
    base: V3,
    tip: V3,
    r0: f64,
    r1: f64,
    t: f64,
    round: f64,
    m: M3,
    len: f64,
}

impl FlatCone {
    pub fn new(base: V3, tip: V3, r0: f64, r1: f64, t: f64, side: V3) -> FlatCone {
        FlatCone { base, tip, r0, r1, t, round: 0.12, m: basis(tip - base, side), len: (tip - base).len() }
    }
    /// Another rounding of the edges than 0.12 mm.
    pub fn rounded(self, round: f64) -> FlatCone {
        FlatCone { round, ..self }
    }
}

impl Prim for FlatCone {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r0.max(self.t));
        (self.base.min(self.tip) - r, self.base.max(self.tip) + r)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.base);
        let u = (q[2] / self.len).clamp(0.0, 1.0);
        let wide = q[1].hypot(q[2] - u * self.len) - (self.r0 + (self.r1 - self.r0) * u) + self.round;
        let thick = q[0].abs() - self.t / 2.0 + self.round;
        wide.max(0.0).hypot(thick.max(0.0)) + wide.max(thick).min(0.0) - self.round
    }
}
