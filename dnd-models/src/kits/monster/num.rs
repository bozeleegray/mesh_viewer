//! Small numeric helpers that stand in for NumPy calls of the Python sources, and passes over whole fields.
use crate::geom::{M3, V3, interp, linspace, v};
use crate::rng::Rng;
use crate::sdf::{Field, Prim};
use crate::{Manifold, Result};
use std::sync::Arc;

/// 0 below e0, 1 above e1, eased between (`_smoothstep`); e0 may be the larger one.
pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `np.sign`: 0 for 0.
pub fn sign(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x.signum() }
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

/// Points sorted into cells, to find the ones nearest to a place (`cKDTree`).
pub struct Cells {
    cell: f64,
    lo: V3,
    n: [i64; 3],
    /// Where each cell starts in `pts`.
    start: Vec<usize>,
    pts: Vec<(V3, usize)>,
}

impl Cells {
    /// cell: about the distance between neighbors.
    pub fn new(points: &[V3], cell: f64) -> Cells {
        let (lo, hi) = points.iter().fold((points[0], points[0]), |(a, b), &p| (a.min(p), b.max(p)));
        let n: [i64; 3] = std::array::from_fn(|a| ((hi[a] - lo[a]) / cell) as i64 + 1);
        let at = |p: V3| [0, 1, 2].iter().fold(0, |i, &a| i * n[a] as usize + ((p[a] - lo[a]) / cell) as usize);
        let mut pts = points.iter().copied().enumerate().map(|(i, p)| (p, i)).collect::<Vec<_>>();
        pts.sort_by_key(|&(p, _)| at(p));
        let mut start = vec![0; n.iter().product::<i64>() as usize + 1];
        pts.iter().for_each(|&(p, _)| start[at(p) + 1] += 1);
        for i in 1..start.len() {
            start[i] += start[i - 1];
        }
        Cells { cell, lo, n, start, pts }
    }
    /// Index and distance of the K points nearest to q, the nearest first.
    pub fn nearest<const K: usize>(&self, q: V3) -> [(usize, f64); K] {
        self.nearest_within(q, f64::INFINITY)
    }
    /// `nearest`, but points farther away than `reach` may be missing: their distance is then infinite.
    pub fn nearest_within<const K: usize>(&self, q: V3, reach: f64) -> [(usize, f64); K] {
        let mut best = [(0, f64::INFINITY); K];
        let c: [i64; 3] = std::array::from_fn(|a| ((q[a] - self.lo[a]) / self.cell).floor() as i64);
        let last = (0..3).map(|a| c[a].max(self.n[a] - 1 - c[a])).max().unwrap_or(0);
        let first = (0..3).map(|a| (-c[a]).max(c[a] - self.n[a] + 1)).max().unwrap_or(0).max(0);
        for ring in first..=last {
            // whatever is not seen yet is farther away than this
            if best[K - 1].1.min(reach) <= (ring - 1).max(0) as f64 * self.cell {
                break;
            }
            let span = |a: usize| (c[a] - ring).max(0)..=(c[a] + ring).min(self.n[a] - 1);
            for i in span(0) {
                for j in span(1) {
                    let side = (i - c[0]).abs() == ring || (j - c[1]).abs() == ring;
                    let step = if side { 1 } else { (2 * ring).max(1) as usize };
                    let from = if side { *span(2).start() } else { c[2] - ring };
                    for k in (from..=c[2] + ring).step_by(step).filter(|k| (0..self.n[2]).contains(k)) {
                        let o = ((i * self.n[1] + j) * self.n[2] + k) as usize;
                        for &(p, id) in &self.pts[self.start[o]..self.start[o + 1]] {
                            let d = (p - q).len();
                            if d < best[K - 1].1 {
                                best[K - 1] = (id, d);
                                best.sort_by(|a, b| a.1.total_cmp(&b.1));
                            }
                        }
                    }
                }
            }
        }
        best
    }
}

/// Places on the surface of a field, more than `gap` apart, each with random numbers of its own. They come from a shaken grid
/// fixed in space, not from the corners of a mesh: another mesher finds the same places, and a change to the body moves only
/// those near it. `keep` leaves out places by point and outward normal.
pub fn scattered(f: &Field, gap: f64, seed: u64, keep: impl Fn(V3, V3) -> bool) -> Vec<(V3, Rng)> {
    let step = gap / 3.0;
    // scrambled number of a grid cell
    let hash = |c: [i64; 3]| {
        c.iter().fold(seed, |h, &x| {
            let h = (h ^ x as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
            let h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            let h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            h ^ (h >> 31)
        })
    };
    let from = f.lo.0.map(|x| (x / step).ceil() as i64);
    let to: [i64; 3] = std::array::from_fn(|i| ((f.lo[i] + (f.n[i] - 1) as f64 * f.h) / step).floor() as i64);
    let mut places = Vec::new();
    for x in from[0]..=to[0] {
        for y in from[1]..=to[1] {
            for z in from[2]..=to[2] {
                let h = hash([x, y, z]);
                let shake = |k: u32| ((h >> k) & 0xffff) as f64 / 65535.0 - 0.5;
                let mut p = v(x as f64 + shake(0), y as f64 + shake(16), z as f64 + shake(32)) * step;
                if f.sample(p).abs() > step {
                    continue;
                }
                for _ in 0..3 {
                    p = p - f.normal(p) * f.sample(p);
                }
                if f.sample(p).abs() < 0.05 * step && keep(p, f.normal(p)) {
                    places.push((h, p));
                }
            }
        }
    }
    places.sort_unstable_by_key(|q| q.0);
    let seeds: Vec<u64> = places.iter().map(|q| q.0).collect();
    let points: Vec<V3> = places.iter().map(|q| q.1).collect();
    thinned_at(&points, gap).into_iter().map(|i| (points[i], Rng::new(seeds[i]))).collect()
}

/// The points in order, without those `gap` or less from one that is kept already (thinning with a `cKDTree`).
pub fn thinned(points: &[V3], gap: f64) -> Vec<V3> {
    thinned_at(points, gap).into_iter().map(|i| points[i]).collect()
}

/// `thinned`, as places in the list.
fn thinned_at(points: &[V3], gap: f64) -> Vec<usize> {
    let cell = |p: V3| p.0.map(|x| (x / gap).floor() as i64);
    let mut kept: std::collections::HashMap<[i64; 3], Vec<V3>> = Default::default();
    let near = |i: usize| [i as i64 / 9 - 1, i as i64 / 3 % 3 - 1, i as i64 % 3 - 1];
    let free = |kept: &std::collections::HashMap<_, Vec<V3>>, p: V3| {
        let c = cell(p);
        (0..27).all(|i| {
            let o = near(i);
            kept.get(&[c[0] + o[0], c[1] + o[1], c[2] + o[2]]).is_none_or(|q| q.iter().all(|&q| (p - q).len() > gap))
        })
    };
    let mut out = Vec::new();
    for (i, &p) in points.iter().enumerate() {
        if free(&kept, p) {
            kept.entry(cell(p)).or_default().push(p);
            out.push(i);
        }
    }
    out
}

#[cfg(test)]
mod cells {
    use super::*;

    /// The same points as from comparing every distance, inside and outside the box of the points.
    #[test]
    fn nearest_as_brute_force() {
        let mut r = crate::rng::Rng::new(3);
        let mut draw = |s: f64| V3(std::array::from_fn(|_| r.uniform(-s, s)));
        let pts: Vec<V3> = (0..500).map(|_| draw(5.0)).collect();
        for cell in [0.4, 1.3, 20.0] {
            let c = Cells::new(&pts, cell);
            for _ in 0..200 {
                let q = draw(9.0);
                let mut d: Vec<f64> = pts.iter().map(|&p| (p - q).len()).collect();
                d.sort_by(f64::total_cmp);
                assert_eq!(c.nearest::<3>(q).map(|n| n.1), [d[0], d[1], d[2]]);
            }
        }
    }
}

#[cfg(test)]
mod places {
    use super::*;
    use crate::sdf::Sphere;

    fn ball(bump: f64) -> Field {
        let mut f = Field::new(V3::splat(-7.0), V3::splat(7.0), 0.2);
        f.add(Sphere(V3::splat(0.0), 5.0), 0.0);
        f.add(Sphere(v(4.6, 0.0, 0.0), bump), 0.3);
        f
    }

    /// On the surface, evenly spread, and a change at one side leaves the other side as it was.
    #[test]
    fn scattered_stays_in_place() {
        let gap = 0.8;
        let places = |f: &Field| scattered(f, gap, 7, |p, _| p[0] < 6.0).into_iter().map(|q| q.0).collect::<Vec<V3>>();
        let (a, b) = (places(&ball(0.8)), places(&ball(1.6)));
        assert!(a.iter().all(|p| p[0] > 4.0 || (p.len() - 5.0).abs() < 0.03));
        for (i, p) in a.iter().enumerate() {
            assert!(a[..i].iter().all(|q| (*p - *q).len() > gap));
        }
        let left = |p: &[V3]| p.iter().copied().filter(|p| p[0] < 0.0).collect::<Vec<_>>();
        let (l, r) = (left(&a), left(&b));
        assert!(l.len() == r.len() && l.iter().zip(&r).all(|(p, q)| (*p - *q).len() < 1e-9));
        // no bare patch: every point of the sphere has a place nearby
        for i in 0..2000 {
            let z = 1.0 - (i as f64 + 0.5) / 1000.0;
            let (s, c) = (2.4 * i as f64).sin_cos();
            let q = v(c * (1.0 - z * z).sqrt(), s * (1.0 - z * z).sqrt(), z) * 5.0;
            assert!(q[0] > 3.0 || a.iter().any(|p| (*p - q).len() < 1.35 * gap), "bare at {q:?}");
        }
    }
}

/// The largest of the loose parts of a solid.
pub fn largest(m: Manifold) -> Manifold {
    m.decompose().into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).unwrap_or(m)
}

/// The largest part of a figure on its base; only crumbs up to 0.5 mm3, cut off by the rim, may be lost.
pub fn one_piece(m: Manifold) -> Result<Manifold> {
    if m.decompose().iter().filter(|q| q.volume() > 0.5).count() > 1 {
        return Err("detached piece".into());
    }
    Ok(largest(m))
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

pub trait FieldExt {
    /// d = g(point, d, value of `other`), for a field on the same grid.
    fn zip(&mut self, other: &Field, g: impl Fn(V3, f64, f64) -> f64 + Sync);
    /// Outward direction of the surface at p, from differences over e mm.
    fn grad(&self, p: V3, e: f64) -> V3;
}

impl FieldExt for Field {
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

/// A part that several others share.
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

/// Smooth curve through points at the places x, its first and last two spans one cubic each (`scipy.interpolate.CubicSpline`).
pub struct Cubic {
    x: Vec<f64>,
    p: Vec<V3>,
    d: Vec<V3>,
}

impl Cubic {
    pub fn new(x: &[f64], p: &[V3]) -> Cubic {
        let n = x.len();
        assert!(n > 2 && p.len() == n);
        let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let m: Vec<V3> = (0..n - 1).map(|i| (p[i + 1] - p[i]) / h[i]).collect();
        // rows (below, on, above the diagonal, right side) for the slope at each place
        let mut rows = vec![if n == 3 {
            (0.0, 1.0, 1.0, m[0] * 2.0)
        } else {
            (0.0, h[1], h[0] + h[1], (m[0] * ((h[0] + 2.0 * (h[0] + h[1])) * h[1]) + m[1] * h[0].powi(2)) / (h[0] + h[1]))
        }];
        for i in 1..n - 1 {
            rows.push((h[i], 2.0 * (h[i - 1] + h[i]), h[i - 1], (m[i - 1] * h[i] + m[i] * h[i - 1]) * 3.0));
        }
        let (a, b) = (h[n - 3], h[n - 2]);
        rows.push(if n == 3 {
            (1.0, 1.0, 0.0, m[1] * 2.0)
        } else {
            (a + b, a, 0.0, (m[n - 3] * b.powi(2) + m[n - 2] * ((2.0 * (a + b) + b) * a)) / (a + b))
        });
        for i in 1..n {
            let w = rows[i].0 / rows[i - 1].1;
            rows[i].1 -= w * rows[i - 1].2;
            rows[i].3 = rows[i].3 - rows[i - 1].3 * w;
        }
        let mut d = vec![rows[n - 1].3 / rows[n - 1].1; n];
        for i in (0..n - 1).rev() {
            d[i] = (rows[i].3 - d[i + 1] * rows[i].2) / rows[i].1;
        }
        Cubic { x: x.to_vec(), p: p.to_vec(), d }
    }

    /// The points at even steps of 0..1.
    pub fn even(p: &[V3]) -> Cubic {
        Cubic::new(&crate::geom::linspace(0.0, 1.0, p.len()).collect::<Vec<_>>(), p)
    }

    /// The points at steps of 0..1 in proportion to the distances between them.
    pub fn along(p: &[V3]) -> Cubic {
        let s = arclen(p);
        let total = s[s.len() - 1];
        Cubic::new(&s.iter().map(|a| a / total).collect::<Vec<_>>(), p)
    }

    /// Point at t; the end cubics go on past the ends.
    pub fn at(&self, t: f64) -> V3 {
        let (i, s, c, e) = self.span(t);
        self.p[i] + (self.d[i] + (c + e * s) * s) * s
    }

    /// Derivative at t.
    pub fn slope(&self, t: f64) -> V3 {
        let (i, s, c, e) = self.span(t);
        self.d[i] + (c * 2.0 + e * (3.0 * s)) * s
    }

    fn span(&self, t: f64) -> (usize, f64, V3, V3) {
        let i = self.x[1..self.x.len() - 1].iter().take_while(|&&a| a <= t).count();
        let h = self.x[i + 1] - self.x[i];
        let m = (self.p[i + 1] - self.p[i]) / h;
        let e = (self.d[i] + self.d[i + 1] - m * 2.0) / h;
        (i, t - self.x[i], (m - self.d[i]) / h - e, e / h)
    }
}

#[cfg(test)]
mod cubic {
    use super::*;

    /// `CubicSpline(np.linspace(0, 1, n), y)` at 0.3 and 0.9, value and slope.
    #[test]
    fn cubic_as_scipy() {
        let y = [0.0, 1.0, -0.5, 2.0, 0.7];
        for (n, want) in [
            (3, [[0.8999999999999999, 1.5, -1.1102230246251565e-16, -4.5]]),
            (5, [[0.5776000000000001, -8.910666666666668, 2.404, -7.326666666666668]]),
        ] {
            let c = Cubic::even(&y[..n].iter().map(|&a| V3::splat(a)).collect::<Vec<_>>());
            let got = [c.at(0.3)[0], c.slope(0.3)[0], c.at(0.9)[0], c.slope(0.9)[0]];
            for (a, b) in got.iter().zip(want[0]) {
                assert!((a - b).abs() < 1e-9, "{n}: {got:?}");
            }
        }
    }
}
