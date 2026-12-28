//! Parts of `detailed/cockatrice.py` that other figures use.
use crate::geom::{v, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arclen, FieldExt};
use crate::sdf::{add, Field, Op, Tube};
use crate::Cfg;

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

/// Seamless tube (one Tube primitive) along pts with radius rfun(u), u the normalised arc length.
pub fn seam(ops: &mut Vec<Op>, pts: &[V3], rfun: impl Fn(f64) -> f64, k: f64) {
    let l = arclen(pts);
    let u = l.iter().map(|&a| a / l[l.len() - 1]).collect::<Vec<_>>();
    ops.push(add(Tube::new(pts, &u.iter().map(|&x| rfun(x)).collect::<Vec<_>>(), false), k));
}

/// A flat feather or scale lying on the surface at p: root tucked in, the free end lifted along
/// flow so it overlaps the row below (shingled). t: its thickness.
pub fn plate(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    t: f64,
    p: V3,
    nrm: V3,
    flow: V3,
    length: f64,
    w_root: f64,
    w_tip: f64,
    lift: f64,
    k: f64,
    rr: f64,
    sink: f64,
) {
    let flow = flow - nrm * flow.dot(nrm);
    if flow.len() < 0.001 {
        return;
    }
    let flow = flow.unit();
    let side = nrm.cross(flow);
    let a = p - flow * length * 0.3 - nrm * sink;
    let b = p + flow * length * 0.7 + nrm * lift;
    ops.push(add(FlatCone::new(a, b, cfg.r_feature(w_root), cfg.r_feature(w_tip), t, side).rounded(rr * t), k));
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
