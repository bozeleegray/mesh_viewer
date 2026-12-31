//! Parts of `detailed/cockatrice.py` that other figures use.
use crate::geom::{v, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::FieldExt;
use crate::sdf::{add, Field, Op};
pub use crate::kits::avian::{seam, shingle as plate};

/// Unit outward normal of the field at p (central differences).
pub fn grad(f: &Field, p: V3) -> V3 {
    let g = f.grad(p, f.h);
    if g.len() > 1e-9 {
        g.unit()
    } else {
        v(0.0, -1.0, 0.0)
    }
}

pub fn bump(u: f64, c: f64, w: f64) -> f64 {
    (-((u - c) / w).powi(2)).exp()
}

/// A flat blade (sickle feather, comb, barb) along path in the plane perpendicular to `normal`.
pub fn blade(ops: &mut Vec<Op>, path: &[V3], widths: &[f64], t: f64, normal: V3, k: f64) {
    for i in 0..path.len() - 1 {
        let seg = path[i + 1] - path[i];
        let side = normal.cross(seg);
        if side.len() < 1e-06 {
            continue;
        }
        ops.push(add(FlatCone::new(path[i], path[i + 1], widths[i], widths[i + 1], t, side).rounded(0.4 * t), k));
    }
}
