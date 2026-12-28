//! Limbs, chains and flat blades that many figures use: from `detailed/young_dragon.py`, `gray_ooze.py`, `canine.py`.
use crate::geom::{M3, V3, basis, interp, linspace, v};
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Local, Op, Prim, Tube, add};

/// `limb` in the frame ll: points and radii are local, and no radius falls below r_min.
pub fn limb_in(ll: &Local, pts: &[V3], rs: &[f64], n: usize, r_min: f64) -> Tube {
    let pts = pts.iter().map(|&q| ll.p(q)).collect::<Vec<_>>();
    limb(&pts, &rs.iter().map(|r| (r * ll.s).max(r_min)).collect::<Vec<_>>(), n)
}

/// Seamless limb: a curve through the joints, the radius eased from joint to joint (`_limb`, `limb_tube`).
pub fn limb(joints: &[V3], radii: &[f64], n: usize) -> Tube {
    limb_swell(joints, radii, n, &[])
}

/// `limb` with knuckles: (place along the limb from 0 to 1, how much thicker it is there).
pub fn limb_swell(joints: &[V3], radii: &[f64], n: usize, swell: &[(f64, f64)]) -> Tube {
    let q = spline(joints, n);
    let knots: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
    let knuckles = |u: f64| swell.iter().map(|&(at, more)| more * (-((u - at) / 0.06).powi(2)).exp()).sum::<f64>();
    let rs: Vec<f64> = linspace(0.0, 1.0, q.len()).map(|u| interp(u, &knots, radii) + knuckles(u)).collect();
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
    fn thicken(&mut self, r: f64) {
        (self.t, self.r1) = (self.t.max(2.0 * r), self.r1.max(r));
    }
}

/// `chain` of one radius.
pub fn chain_even(pts: &[V3], r: f64, k: f64) -> Vec<Op> {
    chain(pts, &vec![r; pts.len()], k)
}

/// Turn whose third axis runs along d.
pub fn along(d: V3) -> M3 {
    let d = d.unit();
    let u = d.cross(if d[2].abs() > 0.5 { v(0.3, 1.0, 0.2) } else { v(0.0, 0.0, 1.0) }).unit();
    M3([u, d.cross(u), d])
}

/// Ellipsoid from a to b, r thick in the middle.
pub fn seg(a: V3, b: V3, r: f64) -> Ellipsoid {
    Ellipsoid((a + b) / 2.0, v(r, r, (b - a).len() * 0.5), along(b - a))
}
