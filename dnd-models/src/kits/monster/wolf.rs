//! Parts of `detailed/wolf.py` that other figures use.
use crate::geom::{rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::canine::HeadInfo;
use crate::kits::monster::{bugbear, canine};
use crate::kits::parts;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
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

/// Compact oval canine paw (after canine.paw_ops, tightened): sole centre c, toe direction f,
/// dorsal direction u. Four arched toes, the middle two longest and close together, short claws, a
/// dewclaw on the inner side of a forepaw; digital and a heart-shaped metacarpal pad when the sole
/// shows. Returns (body ops, detail ops).
pub fn paw_ops(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool) -> [Vec<Op>; 2] {
    let m = canine::paw_frame(f, u);
    let p = |q: V3| c + m * q * s;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(p(v(0.0, -0.15, 0.55)), v(0.72, 0.98, 0.55) * s, m), 0.0));
    let xs = vec![-0.47, -0.16, 0.16, 0.47];
    let fy = [0.6, 0.9, 0.9, 0.6];
    for (x, y) in xs.iter().copied().zip(fy) {
        // four toes, knuckles arched up
        body.push(add(Ellipsoid(p(v(x, y, 0.4)), v(0.25, 0.36, 0.34) * s, m), 0.14 * s));
        det.push(add(Cone(p(v(x, y + 0.28, 0.42)), p(v(x * 1.04, y + 0.5, 0.1)), cfg.r_feature(0.15 * s), cfg.r_feature(0.1 * s)), 0.04));
    }
    for x in [-0.31, 0.0, 0.31] {
        // clefts between the toes on the dorsal side
        det.push(sub(Cone(p(v(x, 0.58, 0.85)), p(v(x, 1.2, 0.5)), 0.07 * s, 0.07 * s), 0.06 * s));
    }
    if front {
        // dewclaw on the inner side, above the paw
        let dx = -side * 0.6;
        body.push(add(Sphere(p(v(dx, -0.45, 1.3)), 0.22 * s), 0.12 * s));
        det.push(add(
            Cone(p(v(dx * 1.05, -0.35, 1.25)), p(v(dx * 1.12, -0.1, 0.95)), cfg.r_feature(0.13 * s), cfg.r_feature(0.1 * s)),
            0.04,
        ));
    }
    if pads {
        det.push(add(Ellipsoid(p(v(0.0, -0.2, 0.06)), v(0.46, 0.36, 0.2) * s, m), 0.05 * s));
        for (x, y) in xs.iter().copied().zip(fy) {
            det.push(add(Ellipsoid(p(v(x * 0.95, y - 0.02, 0.08)), v(0.2, 0.22, 0.14) * s, m), 0.03 * s));
        }
    }
    [body, det]
}

/// Long wedge-shaped snarling wolf head, after canine.head_ops: narrower skull, a flat forehead that
/// drops in a defined stop to the muzzle bridge, and the muzzle stretched forward (every point ahead of
/// the stop is pushed forward by `stretch` times its distance from it) so it tapers long and straight
/// to the nose. Ears are left to ear_ops. Returns (body ops, detail ops, info).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64, mh: f64, jaw_open: f64, stretch: f64) -> (Vec<Op>, Vec<Op>, HeadInfo) {
    let cc = c;
    let st = |q: V3| v(q[0], q[1] + stretch * 0.0f64.min(q[1] + 1.5), q[2]);
    let p = |q: V3| cc + r * st(q) * s;
    let rl = |rx: f64, ry: f64, rz: f64| r * rot(rx, ry, rz);
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad * s, rr.map_or(r, |rr| rr));
    let (mut body, mut det, mut eyes, mut grooves) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.15, 0.0), v(1.6 * w, 2.0, 1.55), None), 0.0)); // cranium
    body.push(add(e(v(0.0, 1.25, 0.7), v(0.45 * w, 1.0, 0.42), None), 0.35 * s)); // occiput
    body.push(add(e(v(0.0, -1.1, 0.55), v(1.2 * w, 0.95, 0.8), None), 0.45 * s)); // forehead, flat
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.62 * w, -1.55, 0.72), v(0.55, 0.45, 0.32), Some(rl(0.0, sx * 20.0, 0.0))), 0.2 * s)); // brow ridge
        body.push(add(e(v(sx * 1.15 * w, -0.85, -0.55), v(0.9 * w, 1.15, 0.85), None), 0.45 * s)); // cheeks / zygomatic arch
        body.push(add(e(v(sx * 1.4 * w, 0.35, -0.85), v(0.8 * w, 1.2, 0.95), Some(rl(0.0, 0.0, sx * 15.0))), 0.45 * s));
        // cheek ruff
    }
    // muzzle: a straight bridge below the forehead (the stop), tapering to the nose
    for (q, rad) in [
        (v(0.0, -2.45, -0.3), v(0.95 * mh, 1.1, 0.88 * mh)),
        (v(0.0, -3.55, -0.42), v(0.75 * mh, 1.05, 0.7 * mh)),
        (v(0.0, -4.55, -0.48), v(0.56 * mh, 0.75, 0.56 * mh)),
    ] {
        body.push(add(e(q, rad, None), 0.4 * s));
    }
    // snarl: the upper lip rolled up off the teeth, curling highest over the canine
    for sx in [-1.0, 1.0] {
        body.extend(parts::bezier_tube_ops(
            p(v(sx * 0.92 * mh, -2.2, -0.62)),
            p(v(sx * 0.86 * mh, -3.6, -0.3)),
            p(v(sx * 0.48 * mh, -4.75, -0.6)),
            0.2 * s,
            0.15 * s,
            8,
            0.18 * s,
        ));
    }
    let rm = rl(jaw_open * 0.5, 0.0, 0.0);
    body.push(sub(Ellipsoid(p(v(0.0, -3.9, -1.25)), v(0.78 * mh, 2.4, 0.42) * s, rm), 0.12 * s));
    let piv = v(0.0, -1.0, -0.9);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let j = |q: V3| cc + r * (st(piv) + rj0 * (st(q) - st(piv))) * s;
    let rj = rl(jaw_open, 0.0, 0.0);
    for (q, rad) in [
        (v(0.0, -2.3, -1.45), v(0.85 * mh, 1.2, 0.5 * mh)),
        (v(0.0, -3.45, -1.55), v(0.66 * mh, 1.05, 0.42 * mh)),
        (v(0.0, -4.35, -1.55), v(0.5 * mh, 0.6, 0.36 * mh)),
    ] {
        body.push(add(Ellipsoid(j(q), rad * s, rj), 0.3 * s));
    }
    body.push(add(Ellipsoid(j(v(0.0, -3.3, -1.15)), v(0.42 * mh, 1.3, 0.2) * s, rj), 0.1 * s)); // tongue

    // ---- crisp details (after the fur pass)
    det.push(add(e(v(0.0, -4.98, -0.12), v(0.46 * mh, 0.36, 0.33), None), 0.1 * s)); // nose leather
    for sx in [-1.0, 1.0] {
        det.push(sub(e(v(sx * 0.19, -5.3, -0.16), v(0.1, 0.16, 0.11), Some(rl(0.0, 0.0, sx * 35.0))), 0.04 * s)); // comma nostrils
        det.push(sub(Cone(p(v(sx * 0.25, -5.28, -0.2)), p(v(sx * 0.4, -5.15, -0.33)), 0.06 * s, 0.06 * s), 0.03 * s));
    }
    det.push(sub(Cone(p(v(0.0, -5.32, -0.22)), p(v(0.0, -5.02, -0.6)), 0.055 * s, 0.055 * s), 0.04 * s)); // philtrum
    for sx in [-1.0, 1.0] {
        eyes.push([p(v(sx * 0.28 * w, -0.95, 0.3)), r * v(sx * 0.6 * w, -1.0, 0.22).unit()]);
        body.push(add(Ellipsoid(p(v(sx * 0.68 * w, -1.75, 0.92)), v(0.5, 0.28, 0.2) * s, rl(0.0, sx * 25.0, sx * 18.0)), 0.22 * s));
        for k in 0..3 {
            // side snarl wrinkles, from the nose bridge back toward the cheek
            let o = p(v(0.0, -2.7 - 0.42 * k as f64, -0.35));
            grooves.push([o, r * v(sx * 0.7, -0.2, 1.0).unit(), r * v(sx * 1.0, 0.3, 0.1).unit()]);
        }
        det.extend(parts::bezier_tube_ops(
            p(v(sx * 0.8 * mh, -2.4, -0.92)),
            p(v(sx * 0.74 * mh, -3.6, -0.92)),
            p(v(sx * 0.36 * mh, -4.8, -0.92)),
            0.22 * s,
            0.18 * s,
            7,
            0.08 * s,
        ));
        det.extend(parts::bezier_tube_ops(
            j(v(sx * 0.64 * mh, -2.5, -1.0)),
            j(v(sx * 0.58 * mh, -3.6, -1.08)),
            j(v(sx * 0.28 * mh, -4.55, -1.08)),
            0.2 * s,
            0.17 * s,
            7,
            0.08 * s,
        ));
        det.push(add(
            Cone(p(v(sx * 0.52 * mh, -4.15, -0.9)), p(v(sx * 0.47 * mh, -4.3, -1.75)), cfg.r_feature(0.29 * s), cfg.tip(0.08 * s)),
            0.05 * s,
        ));
        det.push(add(
            Cone(j(v(sx * 0.41 * mh, -4.0, -1.05)), j(v(sx * 0.39 * mh, -3.85, -0.35)), cfg.r_feature(0.28 * s), cfg.tip(0.08 * s)),
            0.05 * s,
        ));
        for k in 0..3 {
            let yk = -3.55 + 0.45 * k as f64;
            det.push(add(
                Cone(p(v(sx * 0.68 * mh, yk, -0.92)), p(v(sx * 0.68 * mh, yk + 0.05, -1.28)), cfg.r_feature(0.22 * s), cfg.tip(0.1 * s)),
                0.04 * s,
            ));
            det.push(add(
                Cone(
                    j(v(sx * 0.54 * mh, yk + 0.1, -1.05)),
                    j(v(sx * 0.54 * mh, yk + 0.1, -0.74)),
                    cfg.r_feature(0.2 * s),
                    cfg.tip(0.1 * s),
                ),
                0.04 * s,
            ));
        }
    }
    for k in 0..4 {
        // transverse snarl wrinkles across the nose bridge
        let o = p(v(0.0, -2.6 - 0.42 * k as f64, -0.35));
        grooves.push([o, r * v(-0.55, 0.0, 1.0).unit(), r * v(0.55, 0.0, 1.0).unit()]);
    }
    for k in 0..6 {
        // incisors, upper and lower
        let x = (-0.42 + 0.168 * k as f64) * mh;
        det.push(add(Sphere(p(v(x, -4.82 + 0.06 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.16 * s)), 0.04 * s));
        det.push(add(Sphere(j(v(x * 0.85, -4.55 + 0.05 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.15 * s)), 0.04 * s));
    }
    let info = HeadInfo {
        eyes: eyes.clone(),
        grooves: grooves.clone(),
        scar: Vec::new(),
        s,
        nose: p(v(0.0, -5.1, -0.2)),
        muzzle0: p(v(0.0, -2.3, -0.4)),
        muzzle1: p(v(0.0, -4.9, -0.6)),
        jaw0: j(v(0.0, -2.3, -1.3)),
        jaw1: j(v(0.0, -4.5, -1.3)),
        brow: p(v(0.0, -1.5, 0.7)),
        skull: p(v(0.0, 0.4, 0.3)),
        nape: p(v(0.0, 1.6, 0.2)),
    };
    (body, det, info)
}

/// Short, broad-based triangular ears with rounded tips, set high on the skull and laid back and out
/// for the snarl; each deeply cupped forward-out with a ridge of guard hair rising from the base of the
/// cup. Added after the fur pass so the blade stays clean.
pub fn ear_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> Vec<Op> {
    let cc = c;
    let p = |q: V3| cc + r * q * s;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 0.95, 0.55, 1.15));
        let tip = p(v(sx * 1.45, 1.45, 2.75));
        let opening = r * v(sx * 0.45, -1.0, 0.35).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.72, 1.15);
        ops.push(add(FlatCone::new(b0, tip, 0.98 * s, cfg.r_feature(0.22 * s), t, side).rounded(0.3 * t), 0.25 * s));
        ops.push(add(Ellipsoid(b0 - opening * 0.15 * s + r * v(0.0, 0.2, -0.2) * s, v(0.72, 0.62, 0.5) * s, r), 0.25 * s));
        let cut = opening * (t * 0.5 + 0.1 * s);
        ops.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.66 * s, 0.12 * s, 0.6 * s, side),
            0.15 * s,
        ));
        let ax = (tip - b0).unit();
        let wv = (side - ax * side.dot(ax)).unit();
        for o in [-0.22, 0.18] {
            // guard-hair tufts rising from the base of the cup
            let q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s;
            ops.extend(parts::bezier_tube_ops(
                q0,
                q0 + ax * 0.45 * s + opening * 0.04 * s,
                q0 + ax * 0.8 * s - wv * o * 0.4 * s,
                cfg.r_feature(0.17),
                cfg.r_feature(0.15),
                5,
                0.05,
            ));
        }
    }
    ops
}
