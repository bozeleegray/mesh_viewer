//! Thin panels between two edge curves: hanging cloth, wing skin (`membrane.py`).
use crate::geom::{interp, UP, V3};
use crate::kits::prims::Slab;
use crate::sdf::{add, Op, Prim};
use std::f64::consts::PI;

/// Curve through points by arc length: u (0 to 1) -> point (`polyline`).
pub fn polyline(pts: &[V3]) -> impl Fn(f64) -> V3 {
    let mut at = vec![0.0];
    for w in pts.windows(2) {
        at.push(at[at.len() - 1] + (w[1] - w[0]).len());
    }
    let total = at[at.len() - 1];
    at.iter_mut().for_each(|a| *a /= total);
    let axis = [0, 1, 2].map(|k| pts.iter().map(|p| p[k]).collect::<Vec<f64>>());
    move |u| V3([0, 1, 2].map(|k| interp(u, &at, &axis[k])))
}

/// Panel of slabs `t` thick between the edge curves a and b, n = (cells along, cells across). scallop: how far the free
/// edge (u = 1) is cut back in its middle, as a fraction of the length; sag: billow toward `hint` (`membrane_ops`).
#[allow(clippy::too_many_arguments)]
pub fn membrane_ops(a: impl Fn(f64) -> V3, b: impl Fn(f64) -> V3, t: f64, n: (usize, usize), scallop: f64, sag: f64, hint: V3, k: f64) -> Vec<Op> {
    let side = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0));
    let side = if side.len() > 1e-9 { side.unit() } else { UP };
    let side = if side.dot(hint) < 0.0 { -side } else { side };
    let at = |i: usize, j: usize| {
        let across = j as f64 / n.1 as f64;
        let u = (1.0 - scallop * (PI * across).sin()) * i as f64 / n.0 as f64;
        let billow = sag * (PI * across).sin() * (0.5 * PI * (u * 1.3).min(1.0)).sin();
        a(u) * (1.0 - across) + b(u) * across + side * billow
    };
    let mut ops = Vec::new();
    for i in 0..n.0 {
        for j in 0..n.1 {
            let (p, q, r, s) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            for tri in [[p, q, r], [p, r, s]] {
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).len() > 1e-4 {
                    ops.push(add(Slab(tri, t), k));
                }
            }
        }
    }
    ops
}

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
    if inside { (p - t[0]).dot(n).powi(2) / n.dot(n) } else { best }
}

impl Prim for Sheet {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.tris.iter().map(|t| tri_dist2(p, t)).fold(f64::INFINITY, f64::min).sqrt() - self.r
    }
}
