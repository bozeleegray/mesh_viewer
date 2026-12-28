//! Parts of `detailed/dire_wolf.py` that other figures use.
use crate::geom::{rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::canine::HeadInfo;
use crate::kits::monster::{bugbear, wolf};
use crate::kits::parts;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;

pub fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Upper arm under the triceps, point of the elbow, forearm with its muscle belly high in front,
/// feathering behind, a flattened carpus with the carpal pad and a short sloping pastern; no joint
/// spheres. s scales the wolf's foreleg.
pub fn foreleg_ops(cfg: &Cfg, j: &[V3; 4], s: f64) -> Vec<Op> {
    let [sh, el, wr, pw] = *j;
    let mut ops = vec![
        add(Cone(sh, el, 1.15 * s, 0.84 * s), 0.45 * s),
        add(Cone(el, wr, 0.9 * s, cfg.r_haft(0.55 * s)), 0.3 * s),
        add(Cone(wr, pw, cfg.r_haft(0.56 * s), cfg.r_haft(0.53 * s)), 0.18 * s),
    ];
    let mut fwd = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit();
    if fwd[1] > 0.0 {
        fwd = -fwd;
    }
    ops.push(add(bugbear::seg_ell(sh, el, 0.35, v(1.0, 1.1, 1.6) * s, fwd * 0.2 * s, fwd), 0.5 * s)); // triceps
    ops.push(add(bugbear::seg_ell(el, wr, 0.24, v(0.88, 0.98, 1.75) * s, fwd * 0.1 * s, fwd), 0.35 * s)); // forearm belly
    ops.push(add(Sphere(el - fwd * 0.55 * s + (wr - el).unit() * 0.1 * s, 0.5 * s), 0.3 * s)); // point of the elbow
    ops.push(add(bugbear::seg_ell(el, wr, 0.3, v(0.52, 0.52, 1.4) * s, -fwd * 0.45 * s, fwd), 0.35 * s)); // feathering
    ops.push(add(bugbear::seg_ell(el, wr, 0.97, v(0.58, 0.58, 0.5) * s, v(0.0, 0.0, 0.0), fwd), 0.15 * s)); // carpus, flattened
    ops.push(add(Sphere(wr - fwd * 0.38 * s + (el - wr).unit() * 0.05 * s, 0.27 * s), 0.1 * s)); // carpal pad
    ops
}

/// One smooth thigh mass over the femur, kneecap, gaskin with its muscle belly, Achilles tendon to
/// the point of the hock and the metatarsus.
pub fn hindleg_ops(cfg: &Cfg, j: &[V3; 4], s: f64) -> Vec<Op> {
    let [hp, st, hk, pw] = *j;
    let mut ops = vec![
        add(Cone(hp, st, 1.4 * s, 0.88 * s), 0.5 * s),
        add(Cone(st, hk, 0.95 * s, cfg.r_haft(0.56 * s)), 0.3 * s),
        add(Cone(hk, pw, cfg.r_haft(0.72 * s), cfg.r_haft(0.64 * s)), 0.32 * s),
    ];
    let mut back = (hk - st).unit().cross(v(1.0, 0.0, 0.0)).unit();
    if back[1] < 0.0 {
        back = -back;
    }
    let ax = (hk - st).unit();
    ops.push(add(bugbear::seg_ell(st, hk, 0.26, v(0.62, 0.84, 1.55) * s, back * 0.22 * s, -back), 0.4 * s)); // gaskin belly, tapering into the hock
    ops.push(add(Cone(st + (hk - st) * 0.3 + back * 0.6 * s, hk + back * 0.42 * s + v(0.0, 0.0, 0.1 * s), 0.42 * s, 0.3 * s), 0.3 * s));
    ops.push(add(Sphere(hk + back * 0.38 * s + ax * 0.08 * s, 0.34 * s), 0.18 * s)); // point of the hock
    ops.push(add(Sphere(st + v(0.0, -0.3 * s, 0.1 * s), 0.42 * s), 0.35 * s)); // stifle / kneecap
    ops
}

/// The wolf's snarling head made heavy for the dire wolf: a broad skull with a sagittal crest and
/// bulging temporal muscles, wide zygomatic arches and heavy masseters, a shorter and deeper muzzle
/// (less stretch ahead of the stop), and a healed scar across the left eye.
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64, mh: f64, jaw_open: f64) -> (Vec<Op>, Vec<Op>, HeadInfo) {
    let (mut body, det, mut info) = wolf::head_ops(cfg, c, r, s, w, mh, jaw_open, 0.05);
    let cc = c;
    let p = |q: V3| cc + r * q * s;
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad * s, rr.map_or(r, |rr| rr));
    body.push(add(e(v(0.0, 0.5, 1.25), v(0.32, 1.5, 0.4), None), 0.35 * s)); // sagittal crest
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.95 * w, 0.2, 0.75), v(0.75, 1.35, 0.7), Some(r * rot(0.0, sx * 25.0, 0.0))), 0.45 * s)); // temporalis
        body.push(add(e(v(sx * 1.35 * w, -1.0, -0.65), v(0.6, 1.0, 0.55), None), 0.4 * s)); // zygomatic arch
        body.push(add(e(v(sx * 1.15 * w, -1.25, -1.35), v(0.6, 0.95, 0.75), Some(r * rot(25.0, 0.0, 0.0))), 0.45 * s));
        // masseter
    }
    info.scar = vec![[p(v(0.55 * w, -1.7, 0.1)), r * v(0.15, -0.55, 1.0).unit(), r * v(1.0, -0.2, -0.75).unit()]];
    (body, det, info)
}

/// Short, broad-based triangular ears with rounded tips (the wolf's, set wider on the broad skull),
/// laid back and out for the snarl, deeply cupped with guard-hair tufts. The left ear carries an old
/// notch bitten out of its rear edge.
pub fn ear_ops(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64) -> Vec<Op> {
    let cc = c;
    let p = |q: V3| cc + r * q * s;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 1.0 * w, 0.75, 1.15));
        let tip = p(v(sx * 1.5 * w, 1.75, 2.55));
        let opening = r * v(sx * 0.5, -1.0, 0.3).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.95, 1.2);
        ops.push(add(FlatCone::new(b0, tip, 0.95 * s, cfg.r_feature(0.22 * s), t, side).rounded(0.3 * t), 0.25 * s));
        ops.push(add(Ellipsoid(b0 - opening * 0.15 * s + r * v(0.0, 0.2, -0.2) * s, v(0.7, 0.6, 0.5) * s, r), 0.25 * s));
        let cut = opening * (t * 0.5 + 0.1 * s);
        ops.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.64 * s, 0.12 * s, 0.6 * s, side),
            0.15 * s,
        ));
        let ax = (tip - b0).unit();
        let wv = (side - ax * side.dot(ax)).unit();
        for o in [-0.22, 0.18] {
            let q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s;
            ops.extend(parts::bezier_tube_ops(
                q0,
                q0 + ax * 0.45 * s + opening * 0.04 * s,
                q0 + ax * 0.8 * s - wv * o * 0.4 * s,
                cfg.r_feature(0.2),
                cfg.r_feature(0.17),
                5,
                0.06,
            ));
        }
        if sx == 1.0 {
            // old bite: a round notch out of the rear edge of the left ear
            let q = b0 + (tip - b0) * 0.6 + wv * 0.55 * s;
            ops.push(sub(Cone(q - opening * s, q + opening * s, 0.28 * s, 0.28 * s), 0.05 * s));
        }
    }
    ops
}
