//! Owlbear (#73), Large, 50 mm base: reared up on its hind legs to threaten, the right forelimb
//! raised high and the left swiping forward with the claws spread, the head thrust forward and the
//! beak gaping in a roar.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::FieldExt;
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::monster::{bugbear, canine};
use crate::kits::parts;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

fn bez(p0: V3, p1: V3, p2: V3, t: f64) -> V3 {
    p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)
}

/// Heavy bear forelimb: humerus, a deltoid / triceps mass, point of the elbow, a thick forearm
/// with its muscle belly high on the extensor side, a mass of long hanging fur behind the forearm and
/// a broad wrist. No joint spheres. J: shoulder, elbow, wrist; down: the side the fur hangs to.
fn foreleg_ops(j: &[V3; 3], down: V3) -> Vec<Op> {
    let [sh, el, wr] = *j;
    let down = down.unit();
    let mut ops = vec![add(Cone(sh, el, 4.0, 3.3), 1.0), add(Cone(el, wr, 3.2, 2.35), 0.8)]; // upper arm; forearm
    let ext = (el - sh).unit().cross((wr - el).unit()).unit(); // normal of the arm plane
    let back = (el - sh - (wr - el).unit() * (el - sh).dot((wr - el).unit())).unit(); // away from the elbow crook
    ops.push(add(bugbear::seg_ell(sh, el, 0.35, v(4.3, 4.4, 4.6), v(0.0, 0.0, 0.0), back), 1.2)); // deltoid / triceps mass
    ops.push(add(bugbear::seg_ell(sh, el, 0.75, v(3.2, 3.5, 2.6), back * 0.9, back), 0.9)); // triceps over the elbow
    ops.push(add(Sphere(el + back * 2.0, 1.7), 0.8)); // point of the elbow (olecranon)
    ops.push(add(bugbear::seg_ell(el, wr, 0.28, v(3.3, 3.5, 3.5), back * 0.4, back), 0.9)); // forearm muscle belly
    ops.push(add(bugbear::seg_ell(el, wr, 0.5, v(2.2, 2.4, 3.6), down * 1.7 + back * 0.5, down), 0.9)); // hanging forearm fur
    ops.push(add(bugbear::seg_ell(el, wr, 0.92, v(2.7, 2.2, 1.7), v(0.0, 0.0, 0.0), ext), 0.6)); // broad wrist
    ops
}

/// Powerful bear hind leg: one thigh mass over the femur, hamstrings and rump, a kneecap, a calf
/// (gastrocnemius) with an Achilles tendon down to the heel. J: hip, knee, ankle.
fn hindleg_ops(j: &[V3; 3], sx: f64) -> Vec<Op> {
    let [hp, kn, an] = *j;
    let back = v(0.0, 1.0, 0.0);
    let mut ops = vec![add(Cone(hp, kn, 4.6, 3.4), 1.2), add(Cone(kn, an, 3.2, 2.0), 0.9)]; // femur under the thigh; shin
    ops.push(add(bugbear::seg_ell(hp, kn, 0.42, v(4.0, 4.6, 5.8), v(sx * 0.4, 0.4, 0.0), -back), 1.4)); // thigh
    ops.push(add(Ellipsoid(hp + v(sx * 0.6, 2.2, -1.4), v(3.4, 3.5, 4.8), rot(-15.0, 0.0, 0.0)), 1.4)); // hamstrings / rump
    ops.push(add(Sphere(kn - back * 1.4 + v(0.0, 0.0, 0.3), 1.8), 0.8)); // kneecap
    ops.push(add(bugbear::seg_ell(kn, an, 0.3, v(2.6, 2.8, 3.4), back * 1.1, back), 1.0)); // calf
    ops.push(add(Cone(lerp(kn, an, 0.45) + back * 1.5, an + back * 1.0 + v(0.0, 0.0, -0.7), 1.3, 0.95), 0.6)); // Achilles
    ops
}

/// Bear forepaw: a broad, flat paw with five short toes in a shallow arc, long curved claws fanned
/// out for a swipe, and pads on the palm. c: paw centre; fdir: toe direction; udir: back of the paw
/// (palm opposite). Returns (body ops, detail ops).
fn forepaw_ops(cfg: &Cfg, c: V3, fdir: V3, udir: V3, s: f64, spread: f64) -> [Vec<Op>; 2] {
    let m = canine::paw_frame(fdir, udir); // columns: side, toes, dorsal
    let p = |q: V3| c + m * q * s;
    let e = |q: V3, rad: V3| Ellipsoid(p(q), rad * s, m);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(e(v(0.0, -0.1, 0.05), v(2.35, 1.9, 1.05)), 0.0)); // broad, flat paw
    body.push(add(e(v(0.0, -1.6, 0.15), v(2.0, 1.5, 1.15)), 0.6)); // heel of the paw into the wrist
    for x in [-1.9, -0.95, 0.0, 0.95, 1.9] {
        let xs = x * spread;
        let y = 1.55 - 0.14 * x.abs().powf(1.6);
        body.push(add(e(v(xs, y, 0.2), v(0.74, 0.8, 0.7)), 0.4)); // short toe, fused into the paw
        let a = (x * 7.0 * spread).to_radians(); // claws fanned out
        let d = v(a.sin(), a.cos(), 0.0);
        let b = v(xs, y + 0.5, 0.4);
        let ln = 2.3 - 0.2 * x.abs();
        let q1 = b + d * ln * 0.7 + v(0.0, 0.0, 0.75);
        let q2 = b + d * ln * 0.95 + v(0.0, 0.0, -1.6); // long claws curving toward the palm
        det.extend(parts::bezier_tube_ops(p(b), p(q1), p(q2), cfg.r_feature(0.55 * s), cfg.r_feature(0.15 * s), 10, 0.1));
        det.push(add(e(v(xs * 0.97, y - 0.05, -0.5), v(0.48, 0.5, 0.24)), 0.1));
        // digital pad
    }
    det.push(add(e(v(0.0, 0.15, -0.92), v(2.0, 0.85, 0.2)), 0.4)); // metacarpal pad, a broad low transverse bar
    det.push(add(e(v(0.0, -1.75, -0.92), v(0.75, 0.5, 0.26)), 0.2)); // carpal pad
    for x in [-1.42, -0.48, 0.48, 1.42] {
        let xs = x * spread;
        det.push(sub(Cone(p(v(xs, 1.05, 0.95)), p(v(xs, 2.05, 0.6)), 0.13 * s, 0.13 * s), 0.08));
        // clefts between toes
    }
    [body, det]
}

/// Long plantigrade hind foot flat on the ground. heel: back of the sole at ground level; fwd:
/// toe direction (horizontal). Five toes in a shallow arc with short, thick claws.
fn hindfoot_ops(cfg: &Cfg, heel: V3, fwd: V3, side: f64, s: f64) -> [Vec<Op>; 2] {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(v(0.0, 0.0, 1.0));
    let p = |x: f64, y: f64, z: f64| heel + (sd * x + f * y + v(0.0, 0.0, z)) * s;
    let m = M3([sd, f, v(0.0, 0.0, 1.0)]);
    let mut body = vec![
        add(Ellipsoid(p(0.0, 3.6, 1.05), v(2.1, 4.0, 1.25) * s, m), 0.5),
        add(Ellipsoid(p(0.0, 1.0, 1.55), v(1.85, 1.7, 1.6) * s, m), 0.7),
        add(Ellipsoid(p(-side * 0.2, 4.0, 1.9), v(1.7, 2.6, 1.15) * s, m), 0.7),
    ]; // sole; heel; instep
    let mut det = Vec::new();
    for (_, x) in [-1.75, -0.88, 0.0, 0.88, 1.75].into_iter().enumerate() {
        let y = 7.15 - 0.22 * f64::abs(x).powf(1.5) - (if x * side < -1.0 { 0.3 } else { 0.0 }); // inner toe set back a little
        body.push(add(Ellipsoid(p(x * 1.05, y, 0.75), v(0.62, 0.72, 0.68) * s, m), 0.35));
        let a = (x * 6.0).to_radians();
        let d = sd * a.sin() + f * a.cos();
        let b = p(x * 1.05, y + 0.55, 0.85);
        det.extend(parts::bezier_tube_ops(
            b,
            b + d * 0.7 * s + v(0.0, 0.0, 0.1) * s,
            b + d * 1.05 * s + v(0.0, 0.0, -0.5) * s,
            cfg.r_feature(0.42 * s),
            cfg.r_feature(0.24 * s),
            6,
            0.06,
        ));
    }
    [body, det]
}

/// Laterally compressed horn sheath along a curve: ellipsoids with half width w and half depth h
/// (in the plane of the curve) tapering from the base to the tip.
fn beak_ops(cfg: &Cfg, pts_fn: impl Fn(f64) -> V3, n: usize, w0: f64, w1: f64, h0: f64, h1: f64, side: V3, k: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let ts = linspace(0.0, 1.0, n + 1).collect::<Vec<_>>();
    let side = side.unit();
    for (t0, t1) in ts.windows(2).map(|w| (w[0], w[1])) {
        let (a, b) = (pts_fn(t0), pts_fn(t1));
        let tm = 0.5 * (t0 + t1);
        let tg = (b - a).unit();
        let pp = tg.cross(side).unit();
        let sd = pp.cross(tg);
        let mx = M3([sd, pp, tg]);
        let rad = v(
            cfg.r_feature(w0 + (w1 - w0) * tm),
            cfg.r_feature(h0 + (h1 - h0) * tm),
            0.5 * (b - a).len() + 0.6 * cfg.r_feature(w0 + (w1 - w0) * tm),
        );
        ops.push(add(Ellipsoid((a + b) * 0.5, rad, mx), k));
    }
    ops
}

/// Great-horned-owl head. c: cranium centre; R: local-to-world rotation (local -Y forward); s:
/// scale. Returns (body ops, detail ops, info). The disc, brow, beak and tufts are details applied
/// after the fur pass.
fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> (Vec<Op>, Vec<Op>, HeadOpsInfo) {
    let cc = c;
    let p = |q: V3| cc + r * q * s;
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q), rad * s, rr.map_or(r, |rr| r * rr));
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.5, 0.4), v(4.8, 4.0, 3.9), None), 0.0)); // broad cranium
    body.push(add(e(v(0.0, -1.5, -0.7), v(4.7, 3.0, 3.7), None), 1.2)); // flat face mass
    body.push(add(e(v(0.0, 2.0, -2.6), v(4.3, 3.6, 3.4), None), 1.5)); // back of the head into the neck
    body.push(add(e(v(0.0, -1.8, -3.6), v(3.2, 2.6, 1.9), None), 1.2)); // chin and throat under the beak
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 3.55, -0.8, -1.3), v(1.6, 2.6, 2.8), None), 0.9));
        // cheek ruff behind the disc
    }
    // ---- details after the fur pass
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(p(v(sx * 2.0, -7.55, -0.5)), 4.45 * s), 0.6)); // the two dishes of the facial disc
    }
    det.push(add(e(v(0.0, -3.75, 0.9), v(0.85, 0.8, 1.7), None), 0.5)); // feathered ridge between the dishes

    // beak: cere, a hooked upper mandible flattened side to side, the lower mandible dropped for the gape
    let side = r * v(1.0, 0.0, 0.0);
    det.push(add(e(v(0.0, -4.15, 0.1), v(1.0, 0.85, 0.8), None), 0.3)); // cere
    for sx in [-1.0, 1.0] {
        det.push(sub(e(v(sx * 0.45, -4.85, 0.35), v(0.16, 0.2, 0.12), None), 0.04));
        // nostrils in the cere
    }
    let (u0, u1, u2) = (p(v(0.0, -4.35, 0.15)), p(v(0.0, -6.9, 0.1)), p(v(0.0, -6.35, -3.05)));
    det.extend(beak_ops(cfg, |t: f64| bez(u0, u1, u2, t), 14, 0.95 * s, 0.17 * s, 1.15 * s, 0.22 * s, side, 0.12 * s)); // culmen and hook
    det.push(add(e(v(0.0, -5.0, -0.75), v(0.82, 1.0, 0.95), None), 0.25)); // base of the upper mandible, deep
    let (l0, l1, l2) = (p(v(0.0, -3.9, -1.95)), p(v(0.0, -5.1, -2.6)), p(v(0.0, -5.15, -4.15)));
    det.extend(beak_ops(cfg, |t: f64| bez(l0, l1, l2, t), 9, 0.78 * s, 0.22 * s, 0.6 * s, 0.22 * s, side, 0.1 * s)); // lower mandible
    det.push(sub(e(v(0.0, -4.7, -2.0), v(0.55, 1.15, 0.55), Some(rot(-20.0, 0.0, 0.0))), 0.08)); // the open gape
    for sx in [-1.0, 1.0] {
        det.push(sub(Cone(p(v(sx * 0.75, -4.4, -1.55)), p(v(sx * 2.3, -3.25, -2.0)), 0.24 * s, 0.24 * s), 0.12));
        // gape corners
    }
    let info = HeadOpsInfo {
        c,
        r,
        s,
        eyes: [-1.0, 1.0].map(|sx| p(v(sx * 1.95, -3.0, 0.15))),
        face: p(v(0.0, -2.0, 0.0)),
        beak: p(v(0.0, -5.5, -1.5)),
    };
    (body, det, info)
}

/// Facial disc grooves, deep-set eyes, the scowling brow, the rim ruff, bristles over the beak
/// and the layered ear tufts.
fn face_details(cfg: &Cfg, f: &mut Field, info: &HeadOpsInfo) {
    let (c, r, s) = (info.c, info.r, info.s);
    let pp = |q: V3| c + r * q * s;
    let fwd = r * v(0.0, -1.0, 0.0);
    for (sx, ec) in [-1.0, 1.0].into_iter().zip(info.eyes) {
        // radiating feather grooves from the eye socket out to the rim
        let o = pp(v(sx * 1.95, 0.5, 0.15));
        for (j, a) in
            (0..cfg.pick(30.0, 16.0) as usize).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / cfg.pick(30.0, 16.0) as f64).enumerate()
        {
            if a.sin() > 0.55 {
                continue; // none under the brow
            }
            let rd = r * v(a.cos(), 0.0, a.sin());
            let d0 = (ec - o + rd * 2.05 * s).unit();
            let d1 = (ec - o + rd * (3.5 + 0.25 * (j % 2) as f64) * s).unit();
            canine::surface_groove(f, o, d0, d1, cfg.pick(0.11, 0.2), 0.07, 6, 0.0);
        }
        // deep-set eye: a socket, the eyeball sunk in it, a large pupil
        let ed = (fwd + side_vec(r, sx) * 0.12).unit();
        f.sub(Sphere(ec + ed * 0.25 * s, 1.75 * s), 0.3); // socket
        f.add(Sphere(ec - ed * 0.55 * s, 1.55 * s), 0.06); // eyeball, its front below the socket rim
        f.sub(Sphere(ec + ed * 1.55 * s, 0.62 * s), 0.06); // pupil

        // lower lid: a soft rim along the bottom of the socket
        let lid = linspace(200.0, 340.0, 7)
            .map(|a| a.to_radians())
            .map(|a| ec + r * v(a.cos(), 0.0, a.sin()) * 1.65 * s + ed * 0.55 * s)
            .collect::<Vec<_>>();
        for (p0, p1) in lid.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(p0, p1, cfg.r_feature(0.22 * s), cfg.r_feature(0.22 * s)), 0.12);
        }
    }
    // brow ridge: heavy, feathered, dropping from the tuft roots down and in to the cere (the scowl);
    // it overhangs the top of each eye
    for sx in [-1.0, 1.0] {
        let pts =
            vec![pp(v(sx * 0.45, -4.25, 0.95)), pp(v(sx * 1.6, -3.95, 1.75)), pp(v(sx * 2.75, -3.2, 2.35)), pp(v(sx * 3.6, -2.2, 2.85))];
        let rads = vec![0.45, 0.55, 0.55, 0.5];
        for ((p0, p1), (r0, r1)) in pts.windows(2).map(|w| (w[0], w[1])).zip(rads.windows(2).map(|w| (w[0], w[1]))) {
            f.add(Cone(p0, p1, r0 * s, r1 * s), 0.35);
        }
        f.add(Ellipsoid(pp(v(sx * 1.9, -3.55, 1.3)), v(1.45, 0.55, 0.42) * s, r * rot(0.0, -sx * 24.0, 0.0)), 0.3); // overhang

        // short feathers laid along the brow, pointing out and up toward the tufts
        let t = cfg.pick(0.6, 1.05);
        for u in linspace(0.05, 0.9, 9) {
            let q = lerp(pts[0], pts[pts.len() - 1], u);
            let n = f.grad(q, f.h).unit();
            let Some(p) = f.surface_point(q - n * 1.5, n, 4.0) else {
                continue;
            };
            let dirv = (pts[pts.len() - 1] - pts[0]).unit();
            let dirv = (dirv - n * dirv.dot(n)).unit();
            f.add(
                FlatCone::new(
                    p - dirv * 0.45 * s - n * 0.25,
                    p + dirv * 1.1 * s + n * 0.05,
                    0.5 * s,
                    cfg.r_feature(0.2 * s),
                    t,
                    n.cross(dirv),
                )
                .rounded(0.35 * t),
                0.12,
            );
        }
    }
    // bristle feathers over the base of the beak, from the ridge between the dishes
    let t = cfg.pick(0.55, 1.0);
    for sx in [-1.0, 0.0, 1.0] {
        let b0 = pp(v(sx * 0.55, -3.9, 0.9));
        let tip = pp(v(sx * 0.75, -4.75, -0.1));
        f.add(
            FlatCone::new(
                b0,
                tip,
                0.45 * s,
                cfg.r_feature(0.15 * s),
                t,
                if sx == 0.0 { side_vec(r, 1.0) } else { fwd.cross(tip - b0).unit() },
            )
            .rounded(0.3 * t),
            0.15,
        );
    }
    // rim: a heart-shaped ridge around the disc, projected onto the surface from inside the head
    let o = pp(v(0.0, 0.0, 0.0));
    let mut pts = Vec::new();
    for a in (0..52).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / 52 as f64) {
        let (x, mut z) = (4.45 * a.sin(), 3.75 * a.cos() - 0.75);
        if a.sin().abs() < 0.45 && a.cos() > 0.0 {
            z -= 1.2 * (1.0 - a.sin().abs() / 0.45); // notch at the top: the brows meet over the beak
        }
        let p = f.surface_point(o, r * v(x, -3.0, z).unit(), 14.0);
        if let Some(p) = p {
            if a.cos() < 0.75 {
                pts.push(p);
            }
        }
    }
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        if (a - b).len() < 2.0 * s {
            f.add(Cone(a, b, 0.42 * s, 0.42 * s), 0.3);
        }
    }
    // two staggered rows of short pointed feathers laid over the rim, tips toward the disc
    let t = cfg.pick(0.7, 1.05);
    let cen = pp(v(0.0, -4.0, -0.5));
    for (i, p) in pts.iter().copied().enumerate() {
        let n = f.grad(p, f.h).unit();
        let inward = cen - p;
        let inward = (inward - n * inward.dot(n)).unit();
        let ln = (if i % 2 == 0 { 1.35 } else { 0.95 }) * s;
        let off = (if i % 2 == 0 { 0.0 } else { 0.35 }) * s;
        let tip = p + inward * (ln - off);
        f.add(
            FlatCone::new(p - inward * (0.4 * s + off) - n * 0.35, tip - n * 0.1, 0.6 * s, cfg.r_feature(0.22 * s), t, n.cross(inward))
                .rounded(0.35 * t),
            0.15,
        );
    }
    // ear tufts: three layers of curved feathers graded in length, fanned, rising up, out and back
    // from the outer ends of the brows
    let t = cfg.pick(0.8, 1.12);
    for sx in [-1.0, 1.0] {
        let root = pp(v(sx * 3.25, -1.7, 3.1));
        f.add(Ellipsoid(pp(v(sx * 3.0, -1.3, 2.8)), v(1.3, 1.25, 0.9) * s, r), 0.6);
        let layers: [(f64, f64, &[f64]); 3] = [(0.55, 4.9, &[-0.5, 0.0, 0.5]), (0.0, 4.0, &[-0.55, 0.0, 0.55]), (-0.5, 2.9, &[-0.4, 0.4])]; // back, middle, front
        for (dy, ln0, fan) in layers {
            for &u in fan {
                let ang = (20.0 + 7.0 * u).to_radians(); // leaning outward, the feathers lying together in one tuft
                let ln = (ln0 - 0.55 * u.abs()) * s;
                let d0 = r * v(sx * ang.sin(), 0.25 + 0.08 * dy, ang.cos()).unit();
                let b0 = root + r * v(sx * 0.3 * u, 0.7 * dy, -0.2) * s;
                let bend = r * v(sx * 0.25, 0.55, 0.0); // the tip half sweeps back and out
                let mid = b0 + d0 * ln * 0.5;
                let part = r * v(sx * 0.32 * u, 0.12 * dy, 0.0); // the tips part a little: a bundled tuft with feathered ends
                let tip = mid + (d0 + bend * 0.6 + part).unit() * ln * 0.5;
                let sd = fwd.cross(tip - b0);
                f.add(FlatCone::new(b0, mid, 0.72 * s, 0.6 * s, t, sd).rounded(0.3 * t), 0.35);
                f.add(FlatCone::new(mid, tip, 0.6 * s, cfg.r_feature(0.14 * s), t, sd).rounded(0.3 * t), 0.1);
                if !cfg.fdm && dy < 0.3 {
                    // rachis groove down the front of the feather
                    let nf = (fwd - (tip - b0).unit() * fwd.dot((tip - b0).unit())).unit();
                    f.sub(Cone(lerp(b0, mid, 0.5) + nf * t * 0.55, lerp(mid, tip, 0.6) + nf * t * 0.55, 0.09, 0.09), 0.04);
                }
            }
        }
    }
}

fn side_vec(r: M3, sx: f64) -> V3 {
    r * v(sx, 0.0, 0.0)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 73;
    let dd = DIAM;
    let (_, top_, _) = base_dims(dd);
    let h = cfg.vox(0.15);
    let g = top_ + 0.15;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- torso: a long grizzly torso reared up and leaning forward; heavy haunches, a tucked
    // abdomen, a deep ribcage and broad chest, and the big shoulder hump behind the neck
    ops.push(add(Ellipsoid(v(0.0, 4.0, top_ + 13.8), v(7.3, 6.4, 6.0), M3::ID), 0.0)); // haunches / pelvis
    ops.push(add(Ellipsoid(v(0.0, 2.6, top_ + 19.0), v(6.7, 5.5, 5.8), rot(8.0, 0.0, 0.0)), 2.5)); // abdomen, tucked
    ops.push(add(Ellipsoid(v(0.0, 0.2, top_ + 24.0), v(8.2, 6.5, 7.2), rot(22.0, 0.0, 0.0)), 2.5)); // deep ribcage
    ops.push(add(Ellipsoid(v(0.0, -4.0, top_ + 26.0), v(6.8, 3.6, 4.8), rot(20.0, 0.0, 0.0)), 2.2)); // broad chest
    ops.push(add(Ellipsoid(v(0.0, -0.4, top_ + 29.0), v(10.0, 5.6, 4.8), M3::ID), 2.5)); // shoulder girdle
    ops.push(add(Ellipsoid(v(0.0, 2.6, top_ + 28.6), v(7.0, 4.6, 4.6), rot(-20.0, 0.0, 0.0)), 2.5)); // back rising into the hump
    ops.push(add(Ellipsoid(v(0.0, 3.4, top_ + 31.8), v(6.2, 4.8, 4.8), rot(-30.0, 0.0, 0.0)), 2.5)); // shoulder hump
    ops.push(add(Ellipsoid(v(0.0, -3.4, top_ + 33.0), v(5.6, 5.2, 4.4), rot(25.0, 0.0, 0.0)), 2.5)); // thick neck
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 8.3, -1.2, top_ + 28.6), v(4.2, 4.8, 4.9), M3::ID), 2.0)); // shoulders
        ops.push(add(Ellipsoid(v(sx * 5.6, 2.4, top_ + 29.4), v(3.2, 3.8, 4.6), rot(-22.0, 0.0, 0.0)), 2.0)); // shoulder blades
        ops.push(add(Ellipsoid(v(sx * 5.6, 1.0, top_ + 21.5), v(2.4, 4.4, 5.0), M3::ID), 2.0));
        // flank
    }
    let head_c = v(0.0, -6.2, top_ + 38.2);
    let head_r = rot(-4.0, 0.0, 0.0) * rot(0.0, 5.0, 0.0) * rot(0.0, 0.0, 9.0);
    let (hb, hd, info) = head_ops(cfg, head_c, head_r, 1.22);
    ops.extend(hb);
    det.extend(hd);
    // ---- hind legs: powerful, knees forward, on long plantigrade feet flat on the ground
    let mut legs = Vec::new();
    for (sx, dy) in [(-1.0, 1.0), (1.0, -1.4)] {
        // left foot a little ahead of the right
        let j = [v(sx * 5.0, 4.0 + dy * 0.3, top_ + 14.0), v(sx * 5.8, -0.9 + dy, top_ + 8.7), v(sx * 6.0, 3.9 + dy, g + 2.6)];
        legs.push(j);
        ops.extend(hindleg_ops(&j, sx));
        let [b, d] = hindfoot_ops(cfg, v(sx * 6.1, 5.2 + dy, g - 0.15), v(sx * 0.12, -1.0, 0.0), sx, 1.15);
        ops.extend(b);
        det.extend(d);
    }
    // ---- forelimbs: the right raised high beside the head, the left swiping forward
    let arms = [
        (
            [v(-8.6, -1.4, top_ + 29.4), v(-13.9, -2.4, top_ + 32.6), v(-15.0, -5.8, top_ + 38.0)],
            v(-15.5, -7.7, top_ + 41.0),
            v(-0.12, -0.35, 1.0),
            v(0.1, 1.0, 0.3),
            1.12,
        ),
        (
            [v(8.6, -1.4, top_ + 29.0), v(12.8, -4.6, top_ + 26.4), v(13.4, -9.0, top_ + 29.4)],
            v(13.6, -11.0, top_ + 31.0),
            v(0.05, -0.7, 0.7),
            v(0.7, 0.35, 0.45),
            1.2,
        ),
    ];
    for (sx, (j, pc, fd, ud, spread)) in [-1.0, 1.0].into_iter().zip(arms.iter().copied()) {
        ops.extend(foreleg_ops(&j, v(sx * 0.2, 0.35, -1.0)));
        let [b, d] = forepaw_ops(cfg, pc, fd, ud, 1.42, spread);
        ops.extend(b);
        det.extend(d);
    }
    ops.push(add(Ellipsoid(v(0.0, 9.6, top_ + 12.4), v(1.3, 0.9, 1.1), rot(-30.0, 0.0, 0.0)), 1.4)); // stub tail, short and tucked under the rump fur

    // ---- field
    let boxes = ops.iter().chain(&det).filter(|o| !o.cut).map(|o| o.prim.bbox());
    let (lo, hi) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let mut f = Field::new(lo - V3::splat(1.5), hi + V3::splat(1.5), h);
    f.apply_ops(&ops); // windows sized to the largest later blend radius (#99)

    // ---- feathers on the head, neck and breast grading into directional fur on the body
    let (hc, h_r) = (head_c, head_r);
    let arm_caps =
        |a: f64, b: f64, r: f64| arms.iter().copied().map(|(j, ..)| (lerp(j[0], j[1], a), lerp(j[1], j[2], b), r)).collect::<Vec<_>>();
    let regions = vec![
        Pelt::feathers(
            &[(hc + h_r * v(0.0, -1.0, 2.5), hc + h_r * v(0.0, 3.0, 1.5), 4.6)],
            h_r * v(0.0, 1.0, -0.15),
            0.75,
            0.65,
            0.13,
            seed,
        ),
        Pelt::feathers(&[(hc + h_r * v(0.0, 3.5, -2.0), v(0.0, 1.2, top_ + 32.5), 4.6)], v(0.0, 0.55, -0.85), 1.0, 0.9, 0.18, seed + 1),
        Pelt::feathers(&[(hc + h_r * v(0.0, -1.5, -4.5), v(0.0, -6.2, top_ + 30.5), 4.2)], v(0.0, 0.3, -1.0), 1.05, 0.9, 0.2, seed + 2),
        Pelt::feathers(&[(v(0.0, -6.0, top_ + 29.0), v(0.0, -5.4, top_ + 22.5), 5.6)], v(0.0, 0.2, -1.0), 1.5, 1.25, 0.26, seed + 3),
        Pelt::sharp_locks(&[(v(0.0, 3.8, top_ + 33.5), v(0.0, 4.8, top_ + 27.0), 5.2)], v(0.0, 0.55, -0.85), 0.6, 2.2, 0.34, seed + 4),
        Pelt::sharp_locks(
            &[-1.0, 1.0].into_iter().map(|sx| (v(sx * 7.2, 1.8, top_ + 24.5), v(sx * 7.0, 3.0, top_ + 16.0), 4.4)).collect::<Vec<_>>(),
            v(0.0, 0.35, -1.0),
            0.55,
            2.0,
            0.32,
            seed + 5,
        ),
        Pelt::sharp_locks(&[(v(0.0, -2.8, top_ + 20.0), v(0.0, -1.0, top_ + 15.0), 4.2)], v(0.0, 0.15, -1.0), 0.45, 1.2, 0.2, seed + 6),
        Pelt::sharp_locks(&arm_caps(0.1, 0.0, 3.8), v(0.0, 0.3, -1.0), 0.5, 1.6, 0.26, seed + 7),
        Pelt::sharp_locks(&arm_caps(1.0, 0.75, 3.4), v(0.0, 0.3, -1.0), 0.55, 2.1, 0.32, seed + 8),
        Pelt::sharp_locks(
            &arms.iter().copied().map(|(j, pc, ..)| (j[2], pc, 2.6)).collect::<Vec<_>>(),
            v(0.0, 0.2, -1.0),
            0.3,
            0.45,
            0.05,
            seed + 9,
        ),
        Pelt::sharp_locks(
            &legs.iter().copied().map(|j| (j[0], j[1], 4.8)).collect::<Vec<_>>(),
            v(0.0, 0.35, -1.0),
            0.5,
            1.7,
            0.28,
            seed + 10,
        ),
        Pelt::sharp_locks(
            &[-1.0, 1.0].into_iter().map(|sx| (v(sx * 6.4, 7.0, top_ + 13.0), v(sx * 7.0, 5.0, top_ + 8.0), 3.6)).collect::<Vec<_>>(),
            v(0.0, 0.4, -1.0),
            0.55,
            2.0,
            0.3,
            seed + 11,
        ),
        Pelt::sharp_locks(
            &legs.iter().copied().map(|j| (j[1], j[2], 3.0)).collect::<Vec<_>>(),
            v(0.0, 0.2, -1.0),
            0.4,
            0.9,
            0.14,
            seed + 12,
        ),
        Pelt::sharp_locks(
            &legs.iter().copied().map(|j| (j[2] + v(0.0, 0.0, -1.5), j[2] + v(0.0, -6.5, -1.6), 2.4)).collect::<Vec<_>>(),
            v(0.0, 0.0, -1.0),
            0.28,
            0.4,
            0.05,
            seed + 13,
        ),
    ]; // crown: small feathers swept back; nape; throat; breast; hump: long; flanks; belly; upper arms; forearms: long hanging behind; paws; thighs; breeches; lower legs; feet: short
    let body_fur = Pelt::sharp_locks(&[], v(0.0, 0.4, -1.0), 0.5, 1.6, 0.26, seed + 14);
    let quiet = vec![(info.face, info.beak, 2.0)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.0);
    f.apply_each(&det);
    face_details(cfg, &mut f, &info);
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let m_body = f.to_solid()?;
    let top = f.surface_point(head_c, v(0.0, 0.0, 1.0), 40.0);
    let head_top = top.map(|top| top[2] - top_); // -> info

    // ---- a few stones on the ground
    let mut rng = Rng::new(seed + 5);
    let mut gops = Vec::new();
    for (x, y) in [(-12.0, -10.0), (16.5, 6.0), (-10.0, 13.5), (4.0, 16.0), (15.5, -12.0)] {
        let rad = v(rng.uniform(1.2, 2.0), rng.uniform(1.0, 1.6), rng.uniform(0.7, 1.1));
        gops.push(add(Ellipsoid(v(x, y, top_ + 0.1), rad, rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.2));
    }
    let stones = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let solid = base.union(&stones.to_solid()?).union(&m_body);
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("head_top", t)).into_iter().collect() })
}

/// Placement and landmarks of the head.
struct HeadOpsInfo {
    c: V3,
    r: M3,
    s: f64,
    eyes: [V3; 2],
    face: V3,
    beak: V3,
}
