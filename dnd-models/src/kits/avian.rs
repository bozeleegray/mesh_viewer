//! Feathers and skin of the winged figures: flight feathers as flat vanes, contour feathers lying on a surface, and a
//! sewn-on seam of rounded tubes. Shared by the harpy and the aarakocra.
use crate::geom::V3;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arclen, FieldExt};
use crate::sdf::{add, Cone, Field, Op, Tube};
use crate::Cfg;

pub fn grad(f: &Field, p: V3) -> V3 {
    f.grad(p, f.h).unit()
}

pub fn bump(u: f64, c: f64, w: f64) -> f64 {
    (-((u - c) / w).powi(2)).exp()
}

/// One Tube primitive along pts with radius rfun(u), u the normalised arc length.
pub fn seam(ops: &mut Vec<Op>, pts: &[V3], rfun: impl Fn(f64) -> f64, k: f64) {
    let l = arclen(pts);
    let u = l.iter().map(|&a| a / l[l.len() - 1]).collect::<Vec<_>>();
    ops.push(add(Tube::new(pts, &u.iter().copied().map(rfun).collect::<Vec<_>>(), false), k));
}

/// A flat feather or scale lying on the surface at p: root tucked in, the free end lifted along
/// flow so it overlaps the row below (shingled). t: its thickness;
/// rr: the rounding of its edges as a part of t.
#[allow(clippy::too_many_arguments)]
pub fn shingle(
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

/// Contour feather lying on the surface at p, its free end lifted along flow (shingled).
pub fn plate(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    p: V3,
    nrm: V3,
    flow: V3,
    length: f64,
    w_root: f64,
    w_tip: f64,
    t: f64,
    lift: f64,
    sink: f64,
    k: f64,
) {
    shingle(cfg, ops, t, p, nrm, flow, length, w_root, w_tip, lift, k, 0.22, sink);
}

/// Flight feather: a flat vane from root along d (length L, max half width w) in the plane with
/// normal nrm, narrow at the quill, widest past the middle, tapering to a rounded point; a raised shaft
/// on the upper face (resin).
pub fn feather(cfg: &Cfg, ops: &mut Vec<Op>, root: V3, d: V3, l: f64, w: f64, nrm: V3, t: f64, k: f64) {
    let d = (d - nrm * d.dot(nrm)).unit();
    let side = nrm.cross(d);
    let (a, m, b) = (root, root + d * l * 0.6, root + d * l);
    ops.push(add(FlatCone::new(a, m, cfg.r_feature(0.45 * w), cfg.r_feature(w), t, side).rounded(0.3 * t), k));
    ops.push(add(FlatCone::new(m, b, cfg.r_feature(w), cfg.r_feature(0.3), t, side).rounded(0.3 * t), k * 0.7));
    if !cfg.fdm {
        ops.push(add(Cone(a + d * 0.3 * l + nrm * t * 0.45, b - d * 0.12 * l + nrm * t * 0.45, 0.09, 0.07), 0.02));
    }
}

