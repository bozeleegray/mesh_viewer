//! Bodies swept along a spine: every point is given its place along the curve, round the section and out from it, so a
//! long body, its relief and its fins are a single skin (`detailed/hippocampus.py`, `detailed/onamazu.py`).
use crate::geom::{interp, linspace, v, V3};
use crate::kits::monster::num::{arclen, cumsum, gradient, Cells};
use crate::kits::undead::spline;
use crate::sdf::Tube;

/// A point of the spine: x, y, z above the base top, half width, half depth, dorsal hint.
pub type Row = (f64, f64, f64, f64, f64, V3);

/// Samples per span of the spine.
pub const N: usize = 24;

/// The spine as a dense curve with frames: point, tangent, dorsal and lateral direction, half width, half depth and arc
/// length of every sample, the length in units of the local size, and the length at each of the rows.
pub struct Sweep {
    pub p: Vec<V3>,
    pub t: Vec<V3>,
    pub d: Vec<V3>,
    pub u: Vec<V3>,
    pub a: Vec<f64>,
    pub b: Vec<f64>,
    pub s: Vec<f64>,
    pub sigma: Vec<f64>,
    pub knot: Vec<f64>,
    near: Cells,
}

/// Where a point lies: length along the spine, lateral, dorsal and beyond the ends, the half width and depth there, and
/// the distance to the bare elliptical body.
pub struct Place {
    pub s: f64,
    pub u: f64,
    pub v: f64,
    pub w: f64,
    pub a: f64,
    pub b: f64,
    pub d: f64,
}

impl Sweep {
    pub fn new(rows: &[Row], hh: f64) -> Sweep {
        let p = spline(&rows.iter().map(|a| v(a.0, a.1, a.2 + hh)).collect::<Vec<_>>(), N);
        let col = |j: fn(&Row) -> f64| spline(&rows.iter().map(|a| v(j(a), 0.0, 0.0)).collect::<Vec<_>>(), N).iter().map(|q| q[0]).collect::<Vec<_>>();
        let (a, b, s) = (col(|a| a.3), col(|a| a.4), arclen(&p));
        let t = gradient(&p).into_iter().map(V3::unit).collect::<Vec<_>>();
        let at = (0..rows.len()).map(|i| i as f64).collect::<Vec<_>>();
        let hints = [0, 1, 2].map(|j| rows.iter().map(|a| a.5[j]).collect::<Vec<_>>());
        let hint = |k: f64| V3([0, 1, 2].map(|j| interp(k, &at, &hints[j])));
        let d = t.iter().enumerate().map(|(i, &t)| hint(i as f64 / N as f64).perp(t)).collect::<Vec<_>>();
        let u = d.iter().zip(&t).map(|(d, &t)| d.cross(t)).collect();
        let sigma = (0..s.len()).map(|i| if i == 0 { 0.0 } else { (s[i] - s[i - 1]) * 2.0 / (a[i] + b[i]) }).collect::<Vec<_>>();
        Sweep { sigma: cumsum(&sigma), knot: s.iter().copied().step_by(N).collect(), near: Cells::new(&p, 0.8), p, t, d, u, a, b, s }
    }

    /// The place of a point within `reach` of the spine.
    pub fn place(&self, q: V3, reach: f64) -> Option<Place> {
        let (i, dist) = self.near.nearest_within::<1>(q, reach)[0];
        if dist >= reach {
            return None;
        }
        let q = q - self.p[i];
        let along = q.dot(self.t[i]);
        let s = (self.s[i] + along).clamp(0.0, self.s[self.s.len() - 1]);
        let (u, v, w) = (q.dot(self.u[i]), q.dot(self.d[i]), along - (s - self.s[i]));
        let (a, b) = (interp(s, &self.s, &self.a), interp(s, &self.s, &self.b));
        let k0 = ((u / a).powi(2) + (v / b).powi(2) + (w / a).powi(2)).sqrt();
        let k1 = ((u / a.powi(2)).powi(2) + (v / b.powi(2)).powi(2) + (w / a.powi(2)).powi(2)).sqrt() + 1e-6;
        Some(Place { s, u, v, w, a, b, d: k0 * (k0 - 1.0) / k1 })
    }
}

/// Tube along a curve through pts, n steps a span, r0 thick at its start and r1 at its end.
pub fn tube(pts: &[V3], r0: f64, r1: f64, n: usize) -> Tube {
    let q = spline(pts, n);
    Tube::new(&q, &linspace(r0, r1, q.len()).collect::<Vec<_>>(), true)
}

/// 1 on a ray of a fin, 0 midway between rays.
pub fn tri(ph: f64) -> f64 {
    (2.0 * (ph - ph.floor()) - 1.0).abs()
}
