//! Living skin: round bodies with relief that follows the spine, and thin webs with folds, veins and a rolled hem.
use crate::geom::{V3, interp, linspace};
use crate::kits::common::smoothstep;
use crate::kits::monster::num::{Cells, arclen, gradient, interp3, resample, stretch, units};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::Prim;
use std::f64::consts::{PI, TAU};

/// How far the relief of a `Swept` body may stand out, in mm.
const AMP: f64 = 0.4;

/// Where a point lies on a `Swept` body.
pub struct Spot {
    /// Place along the spine, 0 to 1.
    pub t: f64,
    /// The same in mm.
    pub s: f64,
    /// Angle round the spine: 0 at the back, +-pi at the belly.
    pub phi: f64,
    /// Radius of the body there.
    pub r: f64,
    /// The point itself.
    pub q: V3,
}

/// Round body swept through points, with a height added to its surface (`Swept` in `stirge.py` and `darkmantle.py`).
pub struct Swept<F> {
    s: Vec<f64>,
    p: Vec<V3>,
    r: Vec<f64>,
    /// Along the spine, toward the back, and across both.
    axes: Vec<[V3; 3]>,
    cells: Cells,
    relief: F,
}

impl<F: Fn(Spot) -> f64> Swept<F> {
    pub fn new(pts: &[V3], rs: &[f64], back: V3, relief: F) -> Swept<F> {
        let curve = spline(pts, 14);
        let at = arclen(&curve);
        let total = at[at.len() - 1];
        let n = ((total / 0.1) as usize).max(10);
        let (p, _) = resample(&curve, n);
        let s: Vec<f64> = linspace(0.0, total, n).collect();
        let along = stretch(rs, curve.len());
        let r: Vec<f64> = s.iter().map(|&x| interp(x, &at, &along)).collect();
        let hann = |i: usize| 0.5 - 0.5 * (TAU * i as f64 / 16.0).cos();
        let sum: f64 = (0..17).map(hann).sum();
        let r = (0..n).map(|i| (0..17).map(|j| hann(j) * r[(i + j).saturating_sub(8).min(n - 1)]).sum::<f64>() / sum).collect();
        let axes = units(&gradient(&p))
            .into_iter()
            .map(|t| {
                let u = (back - t * t.dot(back)).unit();
                [t, u, t.cross(u)]
            })
            .collect();
        Swept { s, r, axes, cells: Cells::new(&p, 0.5), p, relief }
    }
}

impl<F: Fn(Spot) -> f64 + Send + Sync> Prim for Swept<F> {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r.iter().fold(0.0, |a: f64, &b| a.max(b)) + AMP + 0.3);
        let (lo, hi) = self.p.iter().fold((self.p[0], self.p[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - m, hi + m)
    }
    fn at(&self, q: V3) -> f64 {
        let [(i, dist)] = self.cells.nearest::<1>(q);
        let mut d = dist - self.r[i];
        if d.abs() < 0.9 {
            let (w, [t, u, side]) = (q - self.p[i], self.axes[i]);
            let s = self.s[i] + w.dot(t);
            let phi = w.dot(side).atan2(w.dot(u));
            d -= (self.relief)(Spot { t: s / self.s[self.s.len() - 1], s, phi, r: self.r[i], q });
        }
        d * 0.82
    }
}

/// Skin between two edge curves: a dense cloud of points, each with its own half thickness, so that veins and folds are
/// thicker lines in it (`Sheet` in `stirge.py` and `darkmantle.py`).
pub struct Web {
    cells: Cells,
    t: Vec<f64>,
    lo: V3,
    hi: V3,
}

impl Web {
    /// Between the curves a and b (0 to 1), half `th` thick, billowed by `sag` toward `hint`; `scallop`: how far the free
    /// edge is cut back.
    pub fn new(a: impl Fn(f64) -> V3, b: impl Fn(f64) -> V3, th: f64, sag: f64, hint: V3, scallop: f64, seed: u64) -> Web {
        let g: Vec<f64> = linspace(0.0, 1.0, 60).collect();
        let (a, b): (Vec<V3>, Vec<V3>) = g.iter().map(|&u| (a(u), b(u))).unzip();
        let length = arclen(&a)[59].max(arclen(&b)[59]);
        let width = a.iter().zip(&b).map(|(p, q)| (*p - *q).len()).fold(0.0, f64::max);
        let (nu, nv) = ((length / 0.12) as usize + 2, (width / 0.12) as usize + 2);
        let n = (a[35] - a[0]).cross(b[35] - a[0]).unit();
        let n = if n.dot(hint) < 0.0 { -n } else { n };
        let mut rng = Rng::new(seed);
        let veins: [(f64, f64); 3] = std::array::from_fn(|_| (rng.uniform(0.2, 0.8), rng.uniform(-0.25, 0.25)));
        let (mut pts, mut t) = (Vec::with_capacity(nu * nv), Vec::with_capacity(nu * nv));
        for u in linspace(0.0, 1.0, nu) {
            for c in linspace(0.0, 1.0, nv) {
                let arch = (PI * c).sin().max(0.0);
                let uu = u * (1.0 - scallop * arch.powf(0.7));
                let (pa, pb) = (interp3(uu, &g, &a), interp3(uu, &g, &b));
                let billow = sag * (PI * c).sin() * (0.5 * PI * (uu * 1.3).min(1.0)).sin();
                pts.push(pa * (1.0 - c) + pb * c + n * billow);
                let w = (pa - pb).len();
                // tension folds, wandering veins, rolled hem
                let fold = 0.055 * (TAU * c * w.max(0.5) / 0.95 + 2.0 * (4.0 * uu).sin()).sin() * smoothstep(0.6, 1.6, w);
                let vein = |&(v0, k): &(f64, f64)| {
                    let at = v0 + k * uu + 0.05 * (9.0 * uu + v0 * 20.0).sin();
                    0.10 * (-((c - at) * w / 0.16).powi(2)).exp() * smoothstep(0.12, 0.3, uu)
                };
                t.push(th + fold + veins.iter().map(vein).sum::<f64>() + 0.12 * smoothstep(1.0 - 0.5 / length, 1.0, u));
            }
        }
        let m = V3::splat(t.iter().fold(0.0, |a: f64, &b| a.max(b)) + 0.2);
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
        Web { cells: Cells::new(&pts, 0.25), t, lo: lo - m, hi: hi + m }
    }
}

impl Prim for Web {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let [(j, d)] = self.cells.nearest_within::<1>(p, 2.0);
        if d < 2.0 { d - self.t[j] } else { 2.0 - self.t[0] }
    }
}
