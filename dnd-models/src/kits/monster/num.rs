//! Small numeric helpers that stand in for NumPy calls of the Python sources, and passes over whole fields.
use crate::geom::{interp, linspace, M3, V3};
use crate::sdf::{Field, Prim};
use crate::{Manifold, Result};
use rayon::prelude::*;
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

/// The points in order, without those `gap` or less from one that is kept already (thinning with a `cKDTree`).
pub fn thinned(points: &[V3], gap: f64) -> Vec<V3> {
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
    for &p in points {
        if free(&kept, p) {
            kept.entry(cell(p)).or_default().push(p);
            out.push(p);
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

/// Distance of every node of a grid to the nearest node that is not in `set`, in steps of the grid, 0 for those outside
/// the set (`scipy.ndimage.distance_transform_edt`). Exact: a lower envelope of parabolas along each axis in turn.
pub fn distance_transform([nx, ny, nz]: [usize; 3], set: impl Fn(usize) -> bool + Sync) -> Vec<f32> {
    const FAR: f32 = 1e12;
    // d(i) = min over j of (i - j)^2 + d(j)
    fn line(d: &mut [f32], stack: &mut Vec<(usize, f64, f64)>) {
        stack.clear();
        for (j, &g) in d.iter().enumerate().filter(|(_, g)| **g < FAR) {
            let (g, q) = (f64::from(g), j as f64);
            let mut from = f64::NEG_INFINITY;
            while let Some(&(k, gk, start)) = stack.last() {
                let p = k as f64;
                from = (g + q * q - gk - p * p) / (2.0 * (q - p));
                if from > start {
                    break;
                }
                stack.pop();
                from = f64::NEG_INFINITY;
            }
            stack.push((j, g, from));
        }
        let mut k = 0;
        for (i, x) in d.iter_mut().enumerate().filter(|_| !stack.is_empty()) {
            while k + 1 < stack.len() && stack[k + 1].2 < i as f64 {
                k += 1;
            }
            let (j, g, _) = stack[k];
            *x = ((i as f64 - j as f64).powi(2) + g) as f32;
        }
    }
    let mut d = (0..nx * ny * nz).into_par_iter().map(|i| if set(i) { FAR } else { 0.0 }).collect::<Vec<f32>>();
    d.par_chunks_mut(ny * nz).for_each(|slab| {
        let (mut stack, mut row) = (Vec::new(), vec![0.0; ny]);
        slab.chunks_mut(nz).for_each(|c| line(c, &mut stack));
        for z in 0..nz {
            row.iter_mut().enumerate().for_each(|(y, r)| *r = slab[y * nz + z]);
            line(&mut row, &mut stack);
            row.iter().enumerate().for_each(|(y, r)| slab[y * nz + z] = *r);
        }
    });
    let rows = (0..ny * nz)
        .into_par_iter()
        .map_init(Vec::new, |stack, i| {
            let mut row = (0..nx).map(|x| d[x * ny * nz + i]).collect::<Vec<_>>();
            line(&mut row, stack);
            row
        })
        .collect::<Vec<_>>();
    d.par_chunks_mut(ny * nz).enumerate().for_each(|(x, slab)| slab.iter_mut().zip(&rows).for_each(|(d, r)| *d = r[x].sqrt()));
    d
}

#[cfg(test)]
mod distance {
    use super::*;
    use crate::rng::Rng;

    /// The same distances as from comparing every pair of nodes.
    #[test]
    fn transform_as_brute_force() {
        let n = [7, 9, 11];
        let mut rng = Rng::new(3);
        let set = rng.uniforms(0.0, 1.0, n.iter().product()).into_iter().map(|x| x < 0.93).collect::<Vec<_>>();
        let at = |i: usize| [i / (n[1] * n[2]), i / n[2] % n[1], i % n[2]].map(|a| a as f64);
        let far = |i: usize, j: usize| V3(at(i)) - V3(at(j));
        for (i, d) in distance_transform(n, |i| set[i]).into_iter().enumerate() {
            let nearest = (0..set.len()).filter(|&j| !set[j]).map(|j| far(i, j).len()).fold(f64::INFINITY, f64::min);
            assert!((f64::from(d) - nearest).abs() < 1e-5, "{i}: {d} {nearest}");
        }
    }
}
