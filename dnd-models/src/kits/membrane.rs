//! Thin skin stretched between two curves: bat wings, fins, webbed hands and feet.
use crate::geom::{interp, linspace, UP, V3};
use crate::sdf::{add, Op, Prim, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Thin skin between two ribs: triangles with a rounded thickness.
pub struct Sheet {
    tris: Vec<[V3; 3]>,
    r: f64,
    lo: V3,
    hi: V3,
}

impl Sheet {
    /// Between the curves a and b, which run outward; the free edge is cut back by `scallop` and the skin sags by `sag`.
    pub fn new(a: &[V3], b: &[V3], scallop: f64, sag: V3, r: f64) -> Sheet {
        const N: usize = 14;
        const M: usize = 12;
        let on = |c: &[V3], t: f64| {
            let x = t * (c.len() - 1) as f64;
            let i = (x as usize).min(c.len() - 2);
            c[i] + (c[i + 1] - c[i]) * (x - i as f64)
        };
        let g = |i: usize, j: usize| {
            let w = j as f64 / M as f64;
            let arch = 4.0 * w * (1.0 - w);
            let t = i as f64 / N as f64 * (1.0 - scallop * arch.sqrt().min(1.0));
            on(a, t) * (1.0 - w) + on(b, t) * w + sag * (arch * (t * PI * 0.8).sin())
        };
        let mut tris = Vec::new();
        for i in 0..N {
            for j in 0..M {
                let (p, q, s, t) = (g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1));
                tris.extend([[p, q, s], [p, s, t]]);
            }
        }
        tris.retain(|t| (t[1] - t[0]).cross(t[2] - t[0]).len() > 1e-6);
        let (mut lo, mut hi) = (V3::splat(1e9), V3::splat(-1e9));
        for p in tris.iter().flatten() {
            lo = lo.min(*p - V3::splat(r));
            hi = hi.max(*p + V3::splat(r));
        }
        Sheet { tris, r, lo, hi }
    }
}

/// Squared distance from a point to a triangle.
fn tri_dist2(p: V3, t: &[V3; 3]) -> f64 {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let (mut inside, mut best) = (true, f64::INFINITY);
    for i in 0..3 {
        let (a, d) = (t[i], t[(i + 1) % 3] - t[i]);
        let q = p - a;
        inside &= n.cross(d).dot(q) >= 0.0;
        let e = q - d * (q.dot(d) / (d.dot(d) + 1e-12)).clamp(0.0, 1.0);
        best = best.min(e.dot(e));
    }
    if inside {
        (p - t[0]).dot(n).powi(2) / n.dot(n)
    } else {
        best
    }
}

impl Prim for Sheet {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.tris.iter().map(|t| tri_dist2(p, t)).fold(f64::INFINITY, f64::min).sqrt() - self.r
    }
}

/// Point at u in 0..1 of the length of a line through points (`polyline` of `membrane.py`).
#[derive(Clone)]
pub struct Edge {
    pts: Vec<V3>,
    at: Vec<f64>,
}

impl Edge {
    pub fn new(pts: &[V3]) -> Edge {
        let mut at = vec![0.0];
        for w in pts.windows(2) {
            at.push(at[at.len() - 1] + (w[1] - w[0]).len());
        }
        let l = at[at.len() - 1];
        at.iter_mut().for_each(|a| *a /= l);
        Edge { pts: pts.to_vec(), at }
    }
    pub fn p(&self, u: f64) -> V3 {
        V3(std::array::from_fn(|k| interp(u, &self.at, &self.pts.iter().map(|p| p[k]).collect::<Vec<_>>())))
    }
}

/// Triangle thickened to t: flat faces, rounded rims.
pub struct Slab(pub [V3; 3], pub f64);

impl Prim for Slab {
    fn bbox(&self) -> (V3, V3) {
        let [a, b, c] = self.0;
        (a.min(b).min(c) - V3::splat(self.1), a.max(b).max(c) + V3::splat(self.1))
    }
    fn at(&self, p: V3) -> f64 {
        tri_dist2(p, &self.0).sqrt() - self.1 / 2.0
    }
}

/// Membrane between two edges that start together at u = 0, as a grid of `Slab`s t thick (`membrane_ops` of
/// `membrane.py`, `Panel` of `imp.py`).
pub struct Panel {
    pub a: Edge,
    pub b: Edge,
    pub t: f64,
    /// Steps along the edges and from edge to edge.
    pub n: (usize, usize),
    /// Cut of the free edge at its middle, as a part of its length, and the power of its curve.
    pub scallop: (f64, f64),
    /// Billow along the normal, on the side of `hint`.
    pub sag: f64,
    pub hint: V3,
    /// The edges also meet at u = 1.
    pub closed: bool,
}

impl Panel {
    fn axis(&self) -> V3 {
        let n = (self.a.p(0.6) - self.a.p(0.0)).cross(self.b.p(0.6) - self.a.p(0.0));
        let n = if n.len() > 1e-9 { n.unit() } else { UP };
        if n.dot(self.hint) < 0.0 {
            -n
        } else {
            n
        }
    }
    /// Point at s along the edges and w from a to b.
    pub fn point(&self, s: f64, w: f64) -> V3 {
        let u = (1.0 - self.scallop.0 * (PI * w).sin().max(0.0).powf(self.scallop.1)) * s;
        let full = if self.closed { (PI * u).sin() } else { (0.5 * PI * (u * 1.3).min(1.0)).sin() };
        self.a.p(u) * (1.0 - w) + self.b.p(u) * w + self.axis() * (self.sag * (PI * w).sin() * full)
    }
    /// Direction out of the membrane at a point, on the side of `hint`.
    pub fn normal(&self, s: f64, w: f64) -> V3 {
        const E: f64 = 0.02;
        let du = self.point((s + E).min(1.0), w) - self.point((s - E).max(0.0), w);
        let dw = self.point(s, (w + E).min(1.0)) - self.point(s, (w - E).max(0.0));
        let (n, axis) = (du.cross(dw), self.axis());
        if n.len() < 1e-9 {
            axis
        } else if n.dot(axis) < 0.0 {
            -n.unit()
        } else {
            n.unit()
        }
    }
    /// The free edge, thickened.
    pub fn hem(&self, cfg: &Cfg) -> Op {
        let pts: Vec<V3> = linspace(0.0, 1.0, 3 * self.n.1 + 1).map(|w| self.point(1.0, w)).collect();
        add(Tube::new(&pts, &vec![self.t * 0.5 + cfg.pick(0.08, 0.05); pts.len()], false), 0.05)
    }
    /// A raised line on one face (side: 1 toward `hint`, -1 away) along path(0..1) -> (s, w), fading out at both ends.
    pub fn ridge(&self, path: impl Fn(f64) -> (f64, f64), side: f64, rise: f64, r: f64) -> Op {
        let on = |x: f64| {
            let (s, w) = path(x);
            let off = self.t * 0.5 + rise * (PI * x).sin().max(0.0).powf(0.6) - r;
            self.point(s, w) + self.normal(s, w) * (side * off)
        };
        let pts: Vec<V3> = linspace(0.0, 1.0, 10).map(on).collect();
        add(Tube::new(&pts, &[r; 10], false), 0.06)
    }
    pub fn ops(&self, k: f64) -> Vec<Op> {
        let (n, m) = self.n;
        let q: Vec<Vec<V3>> =
            (0..=n).map(|i| (0..=m).map(|j| self.point(i as f64 / n as f64, j as f64 / m as f64)).collect()).collect();
        let mut ops = Vec::new();
        for i in 0..n {
            for j in 0..m {
                for t in [[q[i][j], q[i + 1][j], q[i + 1][j + 1]], [q[i][j], q[i + 1][j + 1], q[i][j + 1]]] {
                    if (t[1] - t[0]).cross(t[2] - t[0]).len() > 1e-4 {
                        ops.push(add(Slab(t, self.t), k));
                    }
                }
            }
        }
        ops
    }
}
