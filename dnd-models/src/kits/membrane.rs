//! Thin panels between two edge curves: hanging cloth, wing skin (`membrane.py`).
use crate::geom::{interp, UP, V3};
use crate::kits::prims::Slab;
use crate::sdf::{add, Op};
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
