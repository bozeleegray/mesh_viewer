//! Parts of the boars (boar, wereboar): head with tusks, tufted ears and eyes.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::fur::Head;
use crate::kits::limbs::FlatCone;
use crate::kits::parts;
use crate::kits::prims::Disc;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::Cfg;

/// Boar head: a long wedge. c: cranium centre; R: local-to-world rotation (local -Y forward).
/// `tusk`: how much thicker than the boar's the tusks are.
/// Returns (body ops, detail ops, head).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, tusk: f64) -> (Vec<Op>, Vec<Op>, Head) {
    let p = |q: V3| c + r * q * s;
    let e = |q: V3, rad: V3, rr: M3| Ellipsoid(p(q), rad * s, r * rr);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    // cranium
    body.push(add(e(v(0.0, 0.4, 0.15), v(1.8, 2.1, 1.85), M3::ID), 0.0));
    // straight nasal profile: one long taper from the poll to the snout disc
    body.push(add(Cone(p(v(0.0, 0.5, 1.2)), p(v(0.0, -5.6, -0.45)), 1.08 * s, 0.64 * s), 0.7 * s));
    body.push(add(e(v(0.0, -1.6, 0.25), v(1.45, 1.8, 1.3), M3::ID), 0.6)); // forehead
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.3, -0.5, -0.7), v(1.05, 1.9, 1.3), rot(-10.0, 0.0, 0.0)), 0.6));
        // heavy jowls
    }
    // muzzle
    body.push(add(e(v(0.0, -2.9, -0.4), v(1.3, 1.9, 1.2), M3::ID), 0.5));
    // snout, tapering to the disc
    body.push(add(Cone(p(v(0.0, -3.0, -0.42)), p(v(0.0, -5.75, -0.74)), 1.25 * s, 0.64 * s), 0.45 * s));
    // lower jaw, tapering forward under the snout
    body.push(add(e(v(0.0, -2.1, -1.45), v(1.2, 2.1, 0.78), M3::ID), 0.5));
    body.push(add(e(v(0.0, -4.0, -1.38), v(0.72, 1.25, 0.5), M3::ID), 0.4));
    // upper lip flaring out and up where the tusks leave the mouth
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.82, -4.05, -1.12), v(0.48, 0.62, 0.42), M3::ID), 0.25));
        body.push(add(e(v(sx * 1.02, -4.2, -0.92), v(0.3, 0.5, 0.36), rot(0.0, sx * 25.0, 0.0)), 0.18));
    }
    // crisp details (after the fur pass)
    let ax = r * v(0.0, -1.0, 0.0);
    det.push(add(Disc(p(v(0.0, -5.88, -0.74)), ax, 0.84 * s, 0.17 * s, 0.12 * s), 0.12 * s)); // rhinarium disc
    det.push(sub(Sphere(p(v(0.0, -7.85, -0.74)), 1.9 * s), 0.08 * s)); // disc face dished inside its rim
    for sx in [-1.0, 1.0] {
        // nostrils
        det.push(sub(Ellipsoid(p(v(sx * 0.3, -6.0, -0.72)), v(0.17, 0.32, 0.28) * s, r * rot(0.0, sx * 20.0, 0.0)), 0.04 * s));
        // mouth line from the lip flare back under the eye
        det.push(sub(rod(p(v(sx * 0.7, -4.75, -1.2)), p(v(sx * 1.08, -2.6, -1.1)), 0.09 * s), 0.05 * s));
        // lower tusks: out of the lip flare, curving out, up and back past the snout
        det.extend(tusk_ops(
            p(v(sx * 0.85, -4.05, -1.25)),
            p(v(sx * 1.55, -4.85, 0.0)),
            p(v(sx * 1.55, -3.95, 0.95)),
            cfg.r_feature(0.44 * s),
            cfg.tip(0.15 * s),
            10,
            0.06 * s,
            tusk,
        ));
        // upper tusks (whetters): short, curving out and up, behind the lower ones
        det.extend(tusk_ops(
            p(v(sx * 0.82, -3.65, -0.92)),
            p(v(sx * 1.3, -3.85, -0.4)),
            p(v(sx * 1.36, -3.45, 0.08)),
            cfg.r_feature(0.33 * s),
            cfg.tip(0.12 * s),
            7,
            0.05 * s,
            tusk,
        ));
        // brow ridge over the small, deep-set eye
        body.push(add(e(v(sx * 1.05, -1.6, 0.85), v(0.6, 0.45, 0.28), M3::ID), 0.3));
    }
    let eyes = [-1.0, 1.0].into_iter().map(|sx| (p(v(sx * 0.55, -1.3, 0.35)), r * v(sx * 0.82, -0.55, 0.2).unit())).collect();
    let (muzzle, jaw) = ((p(v(0.0, -3.4, -0.5)), p(v(0.0, -5.8, -0.74))), (p(v(0.0, -2.2, -1.5)), p(v(0.0, -4.2, -1.4))));
    let (brow, skull) = (p(v(0.0, -1.6, 0.5)), p(v(0.0, 0.6, 0.6)));
    (body, det, Head { s, eyes, grooves: Vec::new(), muzzle, jaw, nose: muzzle.1, brow, skull })
}

/// Tapered tube of a tusk (`parts::bezier_tube_ops`), its thick part `swell` times as thick.
fn tusk_ops(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64, swell: f64) -> Vec<Op> {
    let at = |t: f64| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
    let r = |t: f64| r0 + (r1 - r0) * t;
    let one = |i: usize| {
        let (a, b) = (i as f64 / (n - 1) as f64, (i + 1) as f64 / (n - 1) as f64);
        let m = if r(a) > 0.3 && r(a) < 0.6 { swell } else { 1.0 };
        add(Cone(at(a), at(b), r(a) * m, r(b) * m), k)
    };
    (0..n - 1).map(one).collect()
}

/// Leaf-shaped ears set back on the crown, carried up, out and back: narrow at the root, widest a
/// third of the way up, drawn to a point; cupped forward-out, with guard-hair tufts out of the cup and
/// a fringe at the tip. Applied after the fur pass.
pub fn ear_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> Vec<Op> {
    let p = |q: V3| c + r * q * s;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 1.05, 1.15, 1.3));
        let tip = p(v(sx * 2.25, 2.3, 2.75)); // small, erect
        let mid = b0.lerp(tip, 0.38);
        let opening = r * v(sx * 0.6, -1.0, 0.3).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.72, 1.15) * s;
        ops.push(add(Ellipsoid(b0.lerp(tip, 0.06), v(0.62, 0.55, 0.5) * s, r), 0.25 * s)); // root
        ops.push(add(FlatCone::new(b0, mid, 0.62 * s, 0.95 * s, t, side).rounded(0.35 * t), 0.2 * s));
        ops.push(add(FlatCone::new(mid, tip, 0.95 * s, cfg.r_feature(0.16 * s), t, side).rounded(0.35 * t), 0.15 * s));
        let cut = opening * (t * 0.5 + 0.1 * s);
        ops.push(sub(FlatCone::new(b0.lerp(tip, 0.15) + cut, b0.lerp(tip, 0.8) + cut, 0.5 * s, 0.14 * s, 0.45 * s, side), 0.18 * s));
        let ax = (tip - b0).unit();
        let wv = (side - ax * side.dot(ax)).unit();
        // guard hairs rising out of the cup
        for o in [-0.25, 0.22] {
            let q0 = b0 + ax * 0.35 * s + wv * o * s + opening * 0.08 * s;
            ops.extend(parts::bezier_tube_ops(
                q0,
                q0 + ax * 0.55 * s + opening * 0.06 * s,
                q0 + ax * 1.0 * s - wv * o * 0.3 * s,
                cfg.r_feature(0.2),
                cfg.r_feature(0.17),
                5,
                0.06,
            ));
        }
        // hair fringe drawn out past the tip
        ops.extend(parts::bezier_tube_ops(
            tip - ax * 0.35 * s,
            tip + ax * 0.1 * s,
            tip + ax * 0.4 * s - opening * 0.15 * s,
            cfg.r_feature(0.22),
            cfg.tip(0.1),
            4,
            0.06,
        ));
    }
    ops
}

/// Small eyes set deep in their sockets, on the furred surface.
pub fn eye_details(f: &mut Field, head: &Head) {
    let s = head.s;
    for (o, d) in head.eyes.iter().copied() {
        let Some(p) = f.surface_point(o, d, 40.0) else {
            continue;
        };
        let n = d.unit();
        let re = basis(n, UP);
        f.sub(Ellipsoid(p + n * 0.06 * s, v(0.42, 0.28, 0.32) * s, re), 0.08 * s); // socket
        f.add(Sphere(p - n * 0.22 * s, 0.28 * s), 0.03 * s); // small eyeball, set deep
    }
}
