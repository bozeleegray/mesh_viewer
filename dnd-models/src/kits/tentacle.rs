//! Tentacles: one tapering body along a smooth curve, ringed on its inner side, with barbs or suckers set on it.
use crate::geom::{basis, V3};
use crate::kits::undead::spline;
use crate::sdf::Prim;
use std::f64::consts::TAU;

/// Tentacle along a Catmull-Rom curve. The radius falls from `ra` to `rb`; folds of skin cross the side that faces
/// `inner` and fade out on the other.
pub struct Tentacle {
    line: Vec<V3>,
    run: Vec<f64>,
    ra: f64,
    rb: f64,
    inner: V3,
    /// Depth and spacing of the folds.
    fold: (f64, f64),
}

impl Tentacle {
    pub fn new(pts: &[V3], ra: f64, rb: f64, inner: V3, fold: (f64, f64)) -> Tentacle {
        let line = spline(pts, 8);
        let mut run = vec![0.0];
        for w in line.windows(2) {
            run.push(run[run.len() - 1] + (w[1] - w[0]).len());
        }
        Tentacle { line, run, ra, rb, inner, fold }
    }
    pub fn length(&self) -> f64 {
        self.run[self.run.len() - 1]
    }
    pub fn radius(&self, s: f64) -> f64 {
        self.rb + (self.ra - self.rb) * (1.0 - s / self.length()).max(0.0).powf(1.25)
    }
    /// Point of the center line at the length s, its direction there, and the direction across it toward `inner`.
    pub fn at_length(&self, s: f64) -> (V3, V3, V3) {
        let i = self.run.partition_point(|&x| x < s).clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[i - 1], self.line[i]);
        let w = (b - a).unit();
        let t = (s - self.run[i - 1]) / (self.run[i] - self.run[i - 1]);
        let q = a + (b - a) * t;
        (q, w, basis(w, self.inner - q).0[1])
    }
}

impl Prim for Tentacle {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.ra.max(self.rb) + self.fold.0);
        let (lo, hi) = self.line.iter().fold((self.line[0], self.line[0]), |(l, h), &p| (l.min(p), h.max(p)));
        (lo - e, hi + e)
    }
    fn at(&self, p: V3) -> f64 {
        let (mut best, mut s, mut off) = (f64::INFINITY, 0.0, V3::default());
        for (i, w) in self.line.windows(2).enumerate() {
            let d = w[1] - w[0];
            let t = ((p - w[0]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let q = p - w[0] - d * t;
            let l = self.run[i] + (self.run[i + 1] - self.run[i]) * t;
            let e = q.len() - self.radius(l);
            if e < best {
                (best, s, off) = (e, l, q);
            }
        }
        if self.fold.0 == 0.0 || best > 1.0 {
            return best;
        }
        let c = p - off;
        let side = off.dot((self.inner - c).unit()) / (off.len() + 1e-9);
        // sharp furrows between round folds
        let u = (s / self.fold.1 * TAU / 2.0).sin().abs();
        best + self.fold.0 * (0.55 + 0.6 * side).clamp(0.08, 1.0) * (1.0 - 2.0 * u.sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v;

    #[test]
    fn tentacle_tapers_and_ends_where_it_should() {
        let t = Tentacle::new(&[v(0.0, 0.0, 0.0), v(0.0, 0.0, 5.0), v(0.0, 0.0, 10.0)], 1.0, 0.5, v(9.0, 0.0, 5.0), (0.0, 1.0));
        assert!((t.length() - 10.0).abs() < 1e-6);
        assert!((t.at(v(1.0, 0.0, 0.0))).abs() < 1e-6);
        assert!((t.at(v(0.0, 0.0, 10.5))).abs() < 1e-6);
        let (q, w, n) = t.at_length(5.0);
        assert!((q - v(0.0, 0.0, 5.0)).len() < 1e-6 && (w - v(0.0, 0.0, 1.0)).len() < 1e-6 && n[0] > 0.99);
    }
}
