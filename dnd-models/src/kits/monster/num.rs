//! Small numeric helpers that stand in for NumPy calls of the Python sources, and passes over whole fields.
use crate::geom::{interp, linspace, M3, V3};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Prim};
use crate::Manifold;
use std::sync::Arc;

/// 0 below e0, 1 above e1, eased between (`_smoothstep`); e0 may be the larger one.
pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `np.sign`: 0 for 0.
pub fn sign(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x.signum()
    }
}

/// a, a + step, ... below b (`np.arange`).
pub fn arange(a: f64, b: f64, step: f64) -> impl Iterator<Item = f64> + Clone {
    (0..((b - a) / step).ceil().max(0.0) as usize).map(move |i| a + step * i as f64)
}

/// Running sum.
pub fn cumsum(x: &[f64]) -> Vec<f64> {
    x.iter()
        .scan(0.0, |s, a| {
            *s += a;
            Some(*s)
        })
        .collect()
}

/// Length along the points up to each of them.
pub fn arclen(p: &[V3]) -> Vec<f64> {
    let mut s = vec![0.0];
    s.extend(p.windows(2).map(|w| (w[1] - w[0]).len()));
    cumsum(&s)
}

/// Central differences along the points, one-sided at the ends (`np.gradient`).
pub fn gradient(p: &[V3]) -> Vec<V3> {
    let n = p.len();
    (0..n)
        .map(|i| match i {
            0 => p[1] - p[0],
            _ if i + 1 == n => p[i] - p[i - 1],
            _ => (p[i + 1] - p[i - 1]) / 2.0,
        })
        .collect()
}

/// Each vector at unit length.
pub fn units(p: &[V3]) -> Vec<V3> {
    p.iter().map(|q| q.unit()).collect()
}

pub fn mean(p: &[V3]) -> V3 {
    p.iter().fold(V3::splat(0.0), |a, &b| a + b) / p.len() as f64
}

pub fn sorted(x: &[f64]) -> Vec<f64> {
    let mut x = x.to_vec();
    x.sort_by(f64::total_cmp);
    x
}

/// Piecewise linear point at x through (xs, ps) (`np.interp` for each coordinate).
pub fn interp3(x: f64, xs: &[f64], ps: &[V3]) -> V3 {
    let i = xs.partition_point(|&a| a <= x);
    if i == 0 {
        ps[0]
    } else if i == xs.len() {
        ps[i - 1]
    } else {
        ps[i - 1] + (ps[i] - ps[i - 1]) * ((x - xs[i - 1]) / (xs[i] - xs[i - 1]))
    }
}

/// n points evenly spaced by length along the polyline, and their 0..1 parameter.
pub fn resample(p: &[V3], n: usize) -> (Vec<V3>, Vec<f64>) {
    let s = arclen(p);
    let total = s[s.len() - 1];
    let si: Vec<f64> = linspace(0.0, total, n).collect();
    (si.iter().map(|&x| interp3(x, &s, p)).collect(), si.iter().map(|x| x / total).collect())
}

/// Values given at even steps over 0..1, read at n even steps.
pub fn stretch(ys: &[f64], n: usize) -> Vec<f64> {
    let xs: Vec<f64> = linspace(0.0, 1.0, ys.len()).collect();
    linspace(0.0, 1.0, n).map(|u| interp(u, &xs, ys)).collect()
}

/// Index of the point nearest to q, and the distance.
pub fn nearest(pts: &[V3], q: V3) -> (usize, f64) {
    let mut best = (0, f64::INFINITY);
    for (i, &p) in pts.iter().enumerate() {
        let d = (q - p).dot(q - p);
        if d < best.1 {
            best = (i, d);
        }
    }
    (best.0, best.1.sqrt())
}

/// The largest of the loose parts of a solid.
pub fn largest(m: Manifold) -> Manifold {
    m.decompose().into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).unwrap_or(m)
}

/// Rows of a matrix (`R[i]`, `R.T`).
pub trait MatExt {
    fn row(&self, i: usize) -> V3;
    fn t(&self) -> M3;
}

impl MatExt for M3 {
    fn row(&self, i: usize) -> V3 {
        V3(std::array::from_fn(|j| self.0[j][i]))
    }
    fn t(&self) -> M3 {
        M3([self.row(0), self.row(1), self.row(2)])
    }
}

pub trait RngExt {
    /// One integer, a <= i < b (`rng.integers(a, b)`).
    fn integers(&mut self, a: usize, b: usize) -> usize;
}

impl RngExt for Rng {
    fn integers(&mut self, a: usize, b: usize) -> usize {
        self.choice(&(a..b).collect::<Vec<_>>())
    }
}

pub trait FieldExt {
    /// Each part now, in order (`f.apply(prim, op, k)`): the windows ignore later blends.
    fn apply_each(&mut self, ops: &[Op]);
    /// d = g(point, d, value of `other`), for a field on the same grid.
    fn zip(&mut self, other: &Field, g: impl Fn(V3, f64, f64) -> f64 + Sync);
    /// Outward direction of the surface at p, from differences over e mm.
    fn grad(&self, p: V3, e: f64) -> V3;
}

impl FieldExt for Field {
    fn apply_each(&mut self, ops: &[Op]) {
        for o in ops {
            if o.cut {
                self.sub(&*o.prim, o.k)
            } else {
                self.add(&*o.prim, o.k)
            }
        }
    }
    fn zip(&mut self, other: &Field, g: impl Fn(V3, f64, f64) -> f64 + Sync) {
        use rayon::prelude::*;
        assert_eq!(self.n, other.n);
        let ([_, ny, nz], lo, h) = (self.n, self.lo, self.h);
        self.d.par_iter_mut().zip(&other.d).enumerate().for_each(|(i, (d, &e))| {
            let at = [i / (ny * nz), i / nz % ny, i % nz];
            let p = V3(std::array::from_fn(|a| lo[a] + h * at[a] as f64));
            *d = g(p, f64::from(*d), f64::from(e)) as f32;
        });
    }
    fn grad(&self, p: V3, e: f64) -> V3 {
        V3(M3::ID.0.map(|a| self.sample(p + a * e) - self.sample(p - a * e)))
    }
}

// Borrowed, boxed and shared parts are parts.
impl<P: Prim + ?Sized> Prim for &P {
    fn bbox(&self) -> (V3, V3) {
        (**self).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        (**self).at(p)
    }
    fn pad(&self) -> f64 {
        (**self).pad()
    }
}

impl<P: Prim + ?Sized> Prim for Box<P> {
    fn bbox(&self) -> (V3, V3) {
        (**self).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        (**self).at(p)
    }
    fn pad(&self) -> f64 {
        (**self).pad()
    }
}

impl<P: Prim + ?Sized> Prim for Arc<P> {
    fn bbox(&self) -> (V3, V3) {
        (**self).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        (**self).at(p)
    }
    fn pad(&self) -> f64 {
        (**self).pad()
    }
}
