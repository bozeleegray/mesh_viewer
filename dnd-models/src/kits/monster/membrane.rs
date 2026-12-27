//! Parts of `detailed/membrane.py` that other figures use.
use crate::geom::{v, V3};
use crate::kits::monster::num::{arclen, interp3};
use crate::kits::monster::sheet::Slab;
use crate::sdf::{add, Op};
use std::f64::consts::PI;

/// Polyline by its length: u in 0..1 -> point.
pub fn polyline(pts: &[V3]) -> impl Fn(f64) -> V3 + Clone + Send + Sync + 'static {
    let l = arclen(pts);
    let (l, p) = (l.iter().map(|a| a / l[l.len() - 1]).collect::<Vec<_>>(), pts.to_vec());
    move |u| interp3(u, &l, &p)
}

/// Quadratic Bezier: u in 0..1 -> point.
pub fn bezier(p0: V3, p1: V3, p2: V3) -> impl Fn(f64) -> V3 + Clone + Send + Sync + 'static {
    move |u| p0 * (1.0 - u).powi(2) + p1 * (2.0 * (1.0 - u) * u) + p2 * (u * u)
}

/// Slab ops for the panel between edge curves A and B.
/// scallop: inward depth of the free edge u = 1 at its middle, as a fraction of u.
/// sag: billow (mm) along the panel normal, oriented toward `hint`.
/// closed: both edges also meet at u = 1 (a lens-shaped panel such as a propatagium).
pub fn membrane_ops(
    a: impl Fn(f64) -> V3,
    b: impl Fn(f64) -> V3,
    t: f64,
    nu: usize,
    nv: usize,
    scallop: f64,
    sag: f64,
    hint: V3,
    closed: bool,
    k: f64,
) -> Vec<Op> {
    let n = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0));
    let mut n = if n.len() > 1e-9 { n.unit() } else { v(0.0, 0.0, 1.0) };
    if n.dot(hint) < 0.0 {
        n = -n;
    }
    let q = |i: usize, j: usize| {
        let w = j as f64 / nv as f64;
        let u = (1.0 - scallop * (PI * w).sin()) * i as f64 / nu as f64;
        let prof = if closed { (PI * u).sin() } else { (0.5 * PI * (u * 1.3).min(1.0)).sin() };
        a(u) * (1.0 - w) + b(u) * w + n * (sag * (PI * w).sin() * prof)
    };
    let mut ops = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            for [a, b, c] in [[q(i, j), q(i + 1, j), q(i + 1, j + 1)], [q(i, j), q(i + 1, j + 1), q(i, j + 1)]] {
                if (b - a).cross(c - a).len() > 1e-4 {
                    ops.push(add(Slab(a, b, c, t), k));
                }
            }
        }
    }
    ops
}
