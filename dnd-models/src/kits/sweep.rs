//! A body swept along a line: trunks, tails, snakes and jaws, with coordinates on their skin for rows of scales.
use crate::geom::{basis, interp, tangents, v, M3, V3};
use crate::kits::common::arclen;
use crate::kits::undead::spline;
use crate::sdf::Prim;
use std::f64::consts::TAU;

/// Center line with a frame and an elliptical section at every point.
#[derive(Clone)]
pub struct Sweep {
    pub line: Vec<V3>,
    /// Columns: left, back (dorsal), along the line.
    pub m: Vec<M3>,
    /// Half width and half depth.
    pub r: Vec<[f64; 2]>,
    pub run: Vec<f64>,
    /// How far the two ends bulge.
    pub cap: [f64; 2],
}

impl Sweep {
    /// `pts`: points with the direction of the back there. `sec`: (share of the length, half width, half depth).
    pub fn new(pts: &[(V3, V3)], sec: &[[f64; 3]], cap: [f64; 2]) -> Sweep {
        let line = spline(&pts.iter().map(|p| p.0).collect::<Vec<_>>(), 10);
        let back = spline(&pts.iter().map(|p| p.1).collect::<Vec<_>>(), 10);
        let run = arclen(&line);
        let len = run[run.len() - 1];
        let m = tangents(&line).iter().zip(&back).map(|(t, b)| basis(*t, *b)).collect();
        let [u, w, h] = [0, 1, 2].map(|k| sec.iter().map(|s| s[k]).collect::<Vec<_>>());
        let r = run.iter().map(|s| [interp(s / len, &u, &w), interp(s / len, &u, &h)]).collect();
        Sweep { line, m, r, run, cap }
    }
    /// Length of the line.
    pub fn len(&self) -> f64 {
        self.run[self.run.len() - 1]
    }
    /// Index of the segment and the share of it at a distance along the line.
    fn seg(&self, s: f64) -> (usize, f64) {
        let i = self.run.partition_point(|&x| x < s).clamp(1, self.line.len() - 1) - 1;
        (i, ((s - self.run[i]) / (self.run[i + 1] - self.run[i])).clamp(0.0, 1.0))
    }
    /// Center, frame and section at a distance along the line.
    pub fn at(&self, s: f64) -> (V3, M3, [f64; 2]) {
        let (i, t) = self.seg(s);
        self.mix(i, t)
    }
    fn mix(&self, i: usize, t: f64) -> (V3, M3, [f64; 2]) {
        let (p, q) = (self.m[i], self.m[i + 1]);
        let m = basis(p.0[2].lerp(q.0[2], t), p.0[1].lerp(q.0[1], t));
        let r = [0, 1].map(|k| self.r[i][k] + (self.r[i + 1][k] - self.r[i][k]) * t);
        (self.line[i].lerp(self.line[i + 1], t), m, r)
    }
    /// Nearest segment and share of it.
    fn near(&self, p: V3) -> (usize, f64) {
        let mut best = (f64::INFINITY, 0, 0.0);
        for i in 0..self.line.len() - 1 {
            let d = self.line[i + 1] - self.line[i];
            let t = ((p - self.line[i]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = p - self.line[i] - d * t;
            let e = e.dot(e);
            if e < best.0 {
                best = (e, i, t);
            }
        }
        (best.1, best.2)
    }
    /// Distance along the line, and left and dorsal offset over the section.
    pub fn coords(&self, p: V3) -> (f64, f64, f64) {
        let (i, t) = self.near(p);
        let (c, m, r) = self.mix(i, t);
        let q = m.inv(p - c);
        (self.run[i] + t * (self.run[i + 1] - self.run[i]), q[0] / r[0], q[1] / r[1])
    }
    /// The same, with the bends of the line rounded: on the outside of a tight coil, `coords` gives all points in the
    /// wedge between two segments one distance along the line, which stretches the scales there.
    pub fn round_coords(&self, p: V3) -> (f64, f64, f64) {
        let (i, t) = self.near(p);
        let mut s = self.run[i] + t * (self.run[i + 1] - self.run[i]);
        for _ in 0..5 {
            let (c, m, _) = self.at(s);
            s = (s + 0.65 * m.0[2].dot(p - c)).clamp(0.0, self.len());
        }
        let (c, m, r) = self.at(s);
        let q = m.inv(p - c);
        (s, q[0] / r[0], q[1] / r[1])
    }
}

/// Rows of domed scales round a body, each row set half a scale off the last: 1 on a dome, 0 in the grooves.
/// (s, x, y): `Sweep::coords`; `n` scales in a ring, rows `pitch` apart.
pub fn scales((s, x, y): (f64, f64, f64), n: f64, pitch: f64) -> f64 {
    let row = (s / pitch).floor();
    let a = s / pitch - row - 0.5;
    let b = (x.atan2(y) / TAU * n + 0.5 * row.rem_euclid(2.0)).rem_euclid(1.0) - 0.5;
    (1.0 - 3.4 * (a * a + b * b)).max(0.0).sqrt()
}

impl Prim for Sweep {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r.iter().map(|r| r[0].max(r[1])).fold(0.0, f64::max));
        let ends = self.line.iter().fold((self.line[0], self.line[0]), |b, p| (b.0.min(*p), b.1.max(*p)));
        (ends.0 - r, ends.1 + r)
    }
    fn at(&self, p: V3) -> f64 {
        let (i, t) = self.near(p);
        let (c, m, r) = self.mix(i, t);
        let q = m.inv(p - c);
        let last = i + 2 == self.line.len() && t >= 1.0;
        let cap = if last { self.cap[1] } else { self.cap[0] };
        let r = v(r[0], r[1], cap.max(0.05));
        let q = v(q[0], q[1], if last || (i == 0 && t <= 0.0) { q[2] } else { 0.0 });
        let (k0, k1) = (q.zip(r, |a, b| a / b).len(), q.zip(r, |a, b| a / (b * b)).len());
        if k1 < 1e-9 { -r[0].min(r[1]) } else { k0 * (k0 - 1.0) / k1 }
    }
}
