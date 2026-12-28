//! Parts of `detailed/mushhushshu.py` that other figures use.
use crate::geom::{V3, modulo, v};
use crate::kits::monster::loft::curve;
use crate::kits::monster::num::{cumsum, gradient, smoothstep, units};
use crate::sdf::Prim;
use std::f64::consts::PI;

/// Tube with an egg-shaped section along a spline (rows: x, y, z, half width, height above, depth below). `coords` gives
/// each point the conformal coordinates (length / radius, angle from the back) in which equal scales stay in proportion.
#[derive(Clone)]
pub struct Swept {
    pub c: Vec<V3>,
    pub r: Vec<V3>,
    pub t: Vec<V3>,
    pub u: Vec<V3>,
    pub s: Vec<V3>,
    /// Length along the line, in mm.
    pub len: Vec<f64>,
    /// Length along the line, in radii.
    pub turns: Vec<f64>,
    /// Longest step between two samples.
    step: f64,
}

impl Swept {
    pub fn new(rows: &[[f64; 6]], dorsal: Option<V3>) -> Swept {
        let at = |a: &[f64; 6]| v(a[0], a[1], a[2]);
        let n = (rows.windows(2).map(|w| (at(&w[1]) - at(&w[0])).len()).sum::<f64>() / 0.08) as usize + 2;
        let q = curve(rows, n);
        let c: Vec<V3> = q.iter().map(at).collect();
        let r: Vec<V3> = q.iter().map(|a| v(a[3], a[4], a[5])).collect();
        let t = units(&gradient(&c));
        let u: Vec<V3> = t
            .iter()
            .map(|&t| {
                let u = dorsal.unwrap_or_else(|| v(1.0, 0.0, 0.0).cross(t));
                (u - t * u.dot(t)).unit()
            })
            .collect();
        let s = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        let ds: Vec<f64> = (0..n).map(|i| if i == 0 { 0.0 } else { (c[i] - c[i - 1]).len() }).collect();
        let turns = cumsum(&ds.iter().zip(&r).map(|(d, r)| d / ((r[0] + r[1] + r[2]) / 3.0)).collect::<Vec<_>>());
        let step = ds.iter().copied().fold(1e-9, f64::max);
        Swept { c, r, t, u, s, len: cumsum(&ds), turns, step }
    }

    /// The sample nearest to p. Samples are at most `step` apart, so those which cannot be nearer than the best are skipped.
    fn nearest(&self, p: V3) -> usize {
        let (mut best, mut j, mut i) = (f64::INFINITY, 0, 0);
        while i < self.c.len() {
            let d = (p - self.c[i]).len();
            if d < best {
                (best, j) = (d, i);
            }
            i += (((d - best) / self.step) as usize).max(1);
        }
        j
    }

    /// Distance, sample index and angle from the back (-pi..pi) of p.
    pub fn coords(&self, p: V3) -> (f64, usize, f64) {
        let j = self.nearest(p);
        let d = p - self.c[j];
        let (a, u, q) = (d.dot(self.s[j]), d.dot(self.u[j]), d.dot(self.t[j]));
        let (ra, rb) = (self.r[j][0], if u > 0.0 { self.r[j][1] } else { self.r[j][2] });
        let rc = 0.8 * ra.min(rb);
        let k0 = v(a / ra, u / rb, q / rc).len();
        let k1 = v(a / (ra * ra), u / (rb * rb), q / (rc * rc)).len() + 1e-6;
        (if k0 < 0.25 { -0.75 * ra.min(rb) } else { k0 * (k0 - 1.0) / k1 }, j, a.atan2(u))
    }
}

impl Prim for Swept {
    fn bbox(&self) -> (V3, V3) {
        let far = V3::splat(f64::INFINITY);
        self.c.iter().zip(&self.r).fold((far, -far), |(lo, hi), (&c, r)| {
            let m = V3::splat(r[0].max(r[1]).max(r[2]));
            (lo.min(c - m), hi.max(c + m))
        })
    }
    fn at(&self, p: V3) -> f64 {
        self.coords(p).0
    }
}

/// Relief 0..1 of overlapping round-ended scales, n_round to the circumference, tips toward +t; `belly` (0..1) fades to
/// broad scutes across the underside.
pub fn scale_height(t: f64, th: f64, n_round: f64, belly: f64) -> f64 {
    let dth = 2.0 * PI / n_round;
    let dt = dth * 0.72;
    let mut h = 0.0;
    // the scale rooted nearest the head lies on top
    for back in [2.0, 1.0, 0.0] {
        let k = (t / dt).floor() - back;
        let x = (t - k * dt) / (2.35 * dt);
        let q = th / dth - 0.5 * modulo(k, 2.0);
        let y = q - q.round_ties_even();
        if (y.abs() / 0.56).powf(2.4) + ((x - 0.35) / 0.65).max(0.0).powi(2) < 1.0 {
            h = (0.2 + 0.8 * x) * (1.0 - 0.35 * (y / 0.5).powi(2));
            break;
        }
    }
    let p = modulo(t / (dt * 1.5) + 0.25 * th.cos(), 1.0);
    let plate = (p / 0.8).clamp(0.0, 1.0) * (1.0 - smoothstep(0.84, 1.0, p));
    h * (1.0 - belly) + plate * belly
}
