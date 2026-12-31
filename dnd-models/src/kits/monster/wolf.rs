//! Parts of `detailed/wolf.py` that other figures use.
use crate::geom::{v, M3, V3};
use crate::kits::monster::bugbear;
use crate::kits::monster::canine::HeadInfo;
use crate::kits::wolf;
pub use crate::kits::wolf::ear_ops;
use crate::sdf::{add, Cone, Op, Sphere};
use crate::Cfg;

pub fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Upper arm, point of elbow, forearm with its muscle belly, flat carpus with the carpal pad on the
/// back, and a short sloping pastern. No joint spheres: the segments blend smoothly.
pub fn foreleg_ops(cfg: &Cfg, j: &[V3; 4]) -> Vec<Op> {
    let [sh, el, wr, pw] = *j;
    let mut ops = vec![
        add(Cone(sh, el, 1.1, 0.82), 0.45),
        add(Cone(el, wr, 0.9, cfg.r_haft(0.56)), 0.3),
        add(Cone(wr, pw, cfg.r_haft(0.56), cfg.r_haft(0.53)), 0.18),
    ]; // upper arm (humerus) under the shoulder muscles; forearm; pastern
    let mut fwd = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit(); // cranial side of the forearm
    if fwd[1] > 0.0 {
        fwd = -fwd;
    }
    ops.push(add(bugbear::seg_ell(sh, el, 0.35, v(0.95, 1.05, 1.6), fwd * 0.2, fwd), 0.5)); // triceps / brachium
    ops.push(add(bugbear::seg_ell(el, wr, 0.24, v(0.84, 0.95, 1.75), fwd * 0.1, fwd), 0.35)); // forearm muscle belly
    ops.push(add(Sphere((el) - fwd * 0.55 + (wr - el).unit() * 0.1, 0.48), 0.3)); // point of the elbow (olecranon)
    ops.push(add(bugbear::seg_ell(el, wr, 0.3, v(0.5, 0.5, 1.4), -fwd * 0.45, fwd), 0.35)); // feathering behind the forearm
    ops.push(add(bugbear::seg_ell(el, wr, 0.97, v(0.56, 0.58, 0.5), v(0.0, 0.0, 0.0), fwd), 0.15)); // carpus, flattened
    ops.push(add(Sphere((wr) - fwd * 0.38 + (el - wr).unit() * 0.05, 0.27), 0.1)); // carpal pad behind the wrist
    ops
}

/// Thigh mass, gaskin with its muscle belly, Achilles tendon to the point of the hock, and a long
/// metatarsus (the hock is a flat joint, not a ball).
pub fn hindleg_ops(cfg: &Cfg, j: &[V3; 4]) -> Vec<Op> {
    let [hp, st, hk, pw] = *j;
    let mut ops = vec![
        add(Cone(hp, st, 1.35, 0.85), 0.5),
        add(Cone(st, hk, 0.95, cfg.r_haft(0.56)), 0.3),
        add(Cone(hk, pw, cfg.r_haft(0.62), cfg.r_haft(0.56)), 0.15),
    ]; // femur under the thigh; gaskin (second thigh); metatarsus
    let back = v(0.0, 1.0, 0.0);
    let ax = (hk - st).unit();
    ops.push(add(bugbear::seg_ell(st, hk, 0.26, v(0.72, 0.98, 1.4), back * 0.3, -back), 0.35)); // gaskin muscle belly
    ops.push(add(Cone((st + (hk - st) * 0.3) + back * 0.6, (hk) + back * 0.42 + v(0.0, 0.0, 0.1), 0.42, 0.3), 0.3)); // Achilles
    ops.push(add(Sphere((hk) + back * 0.38 + ax * 0.08, 0.34), 0.18)); // point of the hock (calcaneus)
    ops.push(add(Sphere(st - back * 0.35, 0.5), 0.3)); // stifle / kneecap
    ops
}

/// `kits::wolf::paw_ops` as [body ops, detail ops].
pub fn paw_ops(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool) -> [Vec<Op>; 2] {
    let (body, det) = wolf::paw_ops(cfg, c, f, u, s, front, side, pads);
    [body, det]
}

/// `kits::wolf::head_ops` without the root of the tongue, with the landmarks of `canine::head_ops`.
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64, mh: f64, jaw_open: f64, stretch: f64) -> (Vec<Op>, Vec<Op>, HeadInfo) {
    let (body, det, h) = wolf::head_of(cfg, c, r, s, w, mh, jaw_open, stretch, false);
    let info = HeadInfo {
        s,
        eyes: h.eyes.into_iter().map(|(p, d)| [p, d]).collect(),
        grooves: h.grooves.into_iter().map(|(o, a, b)| [o, a, b]).collect(),
        scar: Vec::new(),
        nose: h.nose,
        muzzle0: h.muzzle.0,
        muzzle1: h.muzzle.1,
        jaw0: h.jaw.0,
        jaw1: h.jaw.1,
        brow: h.brow,
        skull: h.skull,
        nape: c + r * v(0.0, 1.6, 0.2) * s,
    };
    (body, det, info)
}
