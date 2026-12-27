//! The Wolf and parts of it (`detailed/wolf.py`): legs and paws, which other hunting beasts share, head, ears and the
//! whole furred animal. With `_seg_ell` and `first_hit` of `bugbear.py`, `surface_details` of `canine.py`.
use super::bones::bezier_tube;
use super::fur::{fur_pass, Cap, LockFur};
use super::limbs::FlatCone;
use super::membrane::Edge;
use super::place::frame;
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Shoulder, elbow, wrist, paw; or hip, stifle, hock, paw.
pub type Leg = [V3; 4];

/// Where the head sits and how it is turned, and the legs.
pub struct Skeleton {
    pub head: V3,
    pub head_r: M3,
    pub right_fore: Leg,
    pub left_fore: Leg,
    pub left_hind: Leg,
    pub right_hind: Leg,
}

/// Ellipsoid on the segment a-b, t of the way along and moved by `off`; radii: sideways, toward `up`, along it.
pub fn seg_ell(a: V3, b: V3, t: f64, radii: V3, off: V3, up: V3) -> Ellipsoid {
    let w = (b - a).unit();
    Ellipsoid(a + (b - a) * t + off, radii, frame(w, (up - w * up.dot(w)).unit()))
}

/// Where the ray from o (inside) along d first leaves the field.
pub fn first_hit(f: &Field, o: V3, d: V3, reach: f64) -> Option<V3> {
    let (d, step) = (d.unit(), f.h * 0.5);
    let mut a = f.sample(o);
    for i in 1..(reach / step).ceil() as usize {
        let b = f.sample(o + d * (i as f64 * step));
        if a < 0.0 && b >= 0.0 {
            return Some(o + d * ((i as f64 - 1.0 + a / (a - b)) * step));
        }
        a = b;
    }
    None
}

/// Upper arm, point of elbow, forearm with its muscle belly, flat carpus with the carpal pad on the
/// back, and a short sloping pastern. No joint spheres: the segments blend smoothly.
pub fn foreleg_ops(cfg: &Cfg, j: &Leg) -> Vec<Op> {
    let [sh, el, wr, pw] = *j;
    let rh = |r| cfg.r_haft(r);
    // upper arm (humerus) under the shoulder muscles; forearm; pastern
    let mut ops = vec![
        add(Cone(sh, el, 1.1, 0.82), 0.45),
        add(Cone(el, wr, 0.9, rh(0.56)), 0.3),
        add(Cone(wr, pw, rh(0.56), rh(0.53)), 0.18),
    ];
    let mut fwd = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit(); // cranial side of the forearm
    if fwd[1] > 0.0 {
        fwd = -fwd;
    }
    ops.push(add(seg_ell(sh, el, 0.35, v(0.95, 1.05, 1.6), fwd * 0.2, fwd), 0.5)); // triceps / brachium
    ops.push(add(seg_ell(el, wr, 0.24, v(0.84, 0.95, 1.75), fwd * 0.1, fwd), 0.35)); // forearm muscle belly
    ops.push(add(Sphere(el - fwd * 0.55 + (wr - el).unit() * 0.1, 0.48), 0.3)); // point of the elbow (olecranon)
    ops.push(add(seg_ell(el, wr, 0.3, v(0.5, 0.5, 1.4), -fwd * 0.45, fwd), 0.35)); // feathering behind the forearm
    ops.push(add(seg_ell(el, wr, 0.97, v(0.56, 0.58, 0.5), V3::splat(0.0), fwd), 0.15)); // carpus, flattened
    ops.push(add(Sphere(wr - fwd * 0.38 + (el - wr).unit() * 0.05, 0.27), 0.1)); // carpal pad behind the wrist
    ops
}

/// Thigh mass, gaskin with its muscle belly, Achilles tendon to the point of the hock, and a long
/// metatarsus (the hock is a flat joint, not a ball).
pub fn hindleg_ops(cfg: &Cfg, j: &Leg) -> Vec<Op> {
    let [hp, st, hk, pw] = *j;
    let rh = |r| cfg.r_haft(r);
    // femur under the thigh; gaskin (second thigh); metatarsus
    let mut ops = vec![
        add(Cone(hp, st, 1.35, 0.85), 0.5),
        add(Cone(st, hk, 0.95, rh(0.56)), 0.3),
        add(Cone(hk, pw, rh(0.62), rh(0.56)), 0.15),
    ];
    let back = v(0.0, 1.0, 0.0);
    let ax = (hk - st).unit();
    ops.push(add(seg_ell(st, hk, 0.26, v(0.72, 0.98, 1.4), back * 0.3, -back), 0.35)); // gaskin muscle belly

    // Achilles
    ops.push(add(Cone(st + (hk - st) * 0.3 + back * 0.6, hk + back * 0.42 + v(0.0, 0.0, 0.1), 0.42, 0.3), 0.3));
    ops.push(add(Sphere(hk + back * 0.38 + ax * 0.08, 0.34), 0.18)); // point of the hock (calcaneus)
    ops.push(add(Sphere(st - back * 0.35, 0.5), 0.3)); // stifle / kneecap
    ops
}

/// Compact oval canine paw (after canine.paw_ops, tightened): sole centre c, toe direction f,
/// dorsal direction u. Four arched toes, the middle two longest and close together, short claws, a
/// dewclaw on the inner side of a forepaw; digital and a heart-shaped metacarpal pad when the sole
/// shows. Returns (body ops, detail ops).
pub fn paw_ops(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool) -> (Vec<Op>, Vec<Op>) {
    let f = f.unit();
    let u = (u - f * u.dot(f)).unit();
    let m = M3([f.cross(u), f, u]);
    let p = |q: V3| c + m * q * s;
    let rf = |r| cfg.r_feature(r);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(p(v(0.0, -0.15, 0.55)), v(0.72, 0.98, 0.55) * s, m), 0.0));
    let toes = [(-0.47, 0.6), (-0.16, 0.9), (0.16, 0.9), (0.47, 0.6)];
    // four toes, knuckles arched up
    for (x, y) in toes {
        body.push(add(Ellipsoid(p(v(x, y, 0.4)), v(0.25, 0.36, 0.34) * s, m), 0.14 * s));
        det.push(add(Cone(p(v(x, y + 0.28, 0.42)), p(v(x * 1.04, y + 0.5, 0.1)), rf(0.15 * s), rf(0.1 * s)), 0.04));
    }
    // clefts between the toes on the dorsal side
    for x in [-0.31, 0.0, 0.31] {
        det.push(sub(Cone(p(v(x, 0.58, 0.85)), p(v(x, 1.2, 0.5)), 0.07 * s, 0.07 * s), 0.06 * s));
    }
    // dewclaw on the inner side, above the paw
    if front {
        let dx = -side * 0.6;
        body.push(add(Sphere(p(v(dx, -0.45, 1.3)), 0.22 * s), 0.12 * s));
        det.push(add(Cone(p(v(dx * 1.05, -0.35, 1.25)), p(v(dx * 1.12, -0.1, 0.95)), rf(0.13 * s), rf(0.1 * s)), 0.04));
    }
    if pads {
        det.push(add(Ellipsoid(p(v(0.0, -0.2, 0.06)), v(0.46, 0.36, 0.2) * s, m), 0.05 * s));
        for (x, y) in toes {
            det.push(add(Ellipsoid(p(v(x * 0.95, y - 0.02, 0.08)), v(0.2, 0.22, 0.14) * s, m), 0.03 * s));
        }
    }
    (body, det)
}

/// Points of the head from which the fur and the surface details start.
pub struct Head {
    /// Points inside, and the directions in which the eyes come out.
    pub eyes: Vec<(V3, V3)>,
    /// Wrinkles: a point inside, and the first and last direction.
    pub grooves: Vec<(V3, V3, V3)>,
    pub muzzle: [V3; 2],
    pub jaw: [V3; 2],
    pub nose: V3,
    pub brow: V3,
    pub skull: V3,
}

/// Long wedge-shaped snarling wolf head, after canine.head_ops: narrower skull, a flat forehead that
/// drops in a defined stop to the muzzle bridge, and the muzzle stretched forward (every point ahead of
/// the stop is pushed forward by 0.16 of its distance from it) so it tapers long and straight
/// to the nose. Ears are left to ear_ops. Returns (body ops, detail ops, info).
pub fn head_ops(cfg: &Cfg, cc: V3, r: M3) -> (Vec<Op>, Vec<Op>, Head) {
    const W: f64 = 0.9; // width of the skull
    const MH: f64 = 0.92; // and of the muzzle
    const JAW: f64 = 22.0;
    let st = |q: V3| v(q[0], q[1] + 0.16 * (q[1] + 1.5).min(0.0), q[2]);
    let p = |q: V3| cc + r * st(q);
    let rl = |rx: f64, ry: f64, rz: f64| r * rot(rx, ry, rz);
    let e = |q: V3, rad: V3, m: M3| Ellipsoid(p(q), rad, m);
    let rf = |r| cfg.r_feature(r);
    let (mut body, mut det, mut eyes, mut grooves) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.15, 0.0), v(1.6 * W, 2.0, 1.55), r), 0.0)); // cranium
    body.push(add(e(v(0.0, 1.25, 0.7), v(0.45 * W, 1.0, 0.42), r), 0.35)); // occiput
    body.push(add(e(v(0.0, -1.1, 0.55), v(1.2 * W, 0.95, 0.8), r), 0.45)); // forehead, flat
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.62 * W, -1.55, 0.72), v(0.55, 0.45, 0.32), rl(0.0, sx * 20.0, 0.0)), 0.2)); // brow ridge
        body.push(add(e(v(sx * 1.15 * W, -0.85, -0.55), v(0.9 * W, 1.15, 0.85), r), 0.45)); // cheeks / zygomatic arch

        // cheek ruff
        body.push(add(e(v(sx * 1.4 * W, 0.35, -0.85), v(0.8 * W, 1.2, 0.95), rl(0.0, 0.0, sx * 15.0)), 0.45));
    }
    // muzzle: a straight bridge below the forehead (the stop), tapering to the nose
    for (q, rad) in [
        (v(0.0, -2.45, -0.3), v(0.95 * MH, 1.1, 0.88 * MH)),
        (v(0.0, -3.55, -0.42), v(0.75 * MH, 1.05, 0.7 * MH)),
        (v(0.0, -4.55, -0.48), v(0.56 * MH, 0.75, 0.56 * MH)),
    ] {
        body.push(add(e(q, rad, r), 0.4));
    }
    // snarl: the upper lip rolled up off the teeth, curling highest over the canine
    for sx in [-1.0, 1.0] {
        body.extend(bezier_tube(
            p(v(sx * 0.92 * MH, -2.2, -0.62)),
            p(v(sx * 0.86 * MH, -3.6, -0.3)),
            p(v(sx * 0.48 * MH, -4.75, -0.6)),
            0.2,
            0.15,
            8,
            0.18,
        ));
    }
    let rm = rl(JAW * 0.5, 0.0, 0.0);
    body.push(sub(Ellipsoid(p(v(0.0, -3.9, -1.25)), v(0.78 * MH, 2.4, 0.42), rm), 0.12));
    let piv = v(0.0, -1.0, -0.9);
    let rj0 = rot(JAW, 0.0, 0.0);
    let j = |q: V3| cc + r * (st(piv) + rj0 * (st(q) - st(piv)));
    let rj = rl(JAW, 0.0, 0.0);
    for (q, rad) in [
        (v(0.0, -2.3, -1.45), v(0.85 * MH, 1.2, 0.5 * MH)),
        (v(0.0, -3.45, -1.55), v(0.66 * MH, 1.05, 0.42 * MH)),
        (v(0.0, -4.35, -1.55), v(0.5 * MH, 0.6, 0.36 * MH)),
    ] {
        body.push(add(Ellipsoid(j(q), rad, rj), 0.3));
    }
    body.push(add(Ellipsoid(j(v(0.0, -3.3, -1.15)), v(0.42 * MH, 1.3, 0.2), rj), 0.1)); // tongue

    // crisp details (after the fur pass)
    det.push(add(e(v(0.0, -4.98, -0.12), v(0.46 * MH, 0.36, 0.33), r), 0.1)); // nose leather
    for sx in [-1.0, 1.0] {
        det.push(sub(e(v(sx * 0.19, -5.3, -0.16), v(0.1, 0.16, 0.11), rl(0.0, 0.0, sx * 35.0)), 0.04)); // comma nostrils
        det.push(sub(Cone(p(v(sx * 0.25, -5.28, -0.2)), p(v(sx * 0.4, -5.15, -0.33)), 0.06, 0.06), 0.03));
    }
    det.push(sub(Cone(p(v(0.0, -5.32, -0.22)), p(v(0.0, -5.02, -0.6)), 0.055, 0.055), 0.04)); // philtrum
    for sx in [-1.0, 1.0] {
        eyes.push((p(v(sx * 0.28 * W, -0.95, 0.3)), r * v(sx * 0.6 * W, -1.0, 0.22).unit()));
        body.push(add(Ellipsoid(p(v(sx * 0.68 * W, -1.75, 0.92)), v(0.5, 0.28, 0.2), rl(0.0, sx * 25.0, sx * 18.0)), 0.22));
        // side snarl wrinkles, from the nose bridge back toward the cheek
        for k in (0..3).map(f64::from) {
            let o = p(v(0.0, -2.7 - 0.42 * k, -0.35));
            grooves.push((o, r * v(sx * 0.7, -0.2, 1.0).unit(), r * v(sx * 1.0, 0.3, 0.1).unit()));
        }
        det.extend(bezier_tube(
            p(v(sx * 0.8 * MH, -2.4, -0.92)),
            p(v(sx * 0.74 * MH, -3.6, -0.92)),
            p(v(sx * 0.36 * MH, -4.8, -0.92)),
            0.22,
            0.18,
            7,
            0.08,
        ));
        det.extend(bezier_tube(
            j(v(sx * 0.64 * MH, -2.5, -1.0)),
            j(v(sx * 0.58 * MH, -3.6, -1.08)),
            j(v(sx * 0.28 * MH, -4.55, -1.08)),
            0.2,
            0.17,
            7,
            0.08,
        ));
        det.push(add(Cone(p(v(sx * 0.52 * MH, -4.15, -0.9)), p(v(sx * 0.47 * MH, -4.3, -1.75)), rf(0.29), cfg.tip(0.08)), 0.05));
        det.push(add(Cone(j(v(sx * 0.41 * MH, -4.0, -1.05)), j(v(sx * 0.39 * MH, -3.85, -0.35)), rf(0.28), cfg.tip(0.08)), 0.05));
        for k in (0..3).map(f64::from) {
            let yk = -3.55 + 0.45 * k;
            det.push(add(
                Cone(p(v(sx * 0.68 * MH, yk, -0.92)), p(v(sx * 0.68 * MH, yk + 0.05, -1.28)), rf(0.22), cfg.tip(0.1)),
                0.04,
            ));
            det.push(add(
                Cone(j(v(sx * 0.54 * MH, yk + 0.1, -1.05)), j(v(sx * 0.54 * MH, yk + 0.1, -0.74)), rf(0.2), cfg.tip(0.1)),
                0.04,
            ));
        }
    }
    // transverse snarl wrinkles across the nose bridge
    for k in (0..4).map(f64::from) {
        let o = p(v(0.0, -2.6 - 0.42 * k, -0.35));
        grooves.push((o, r * v(-0.55, 0.0, 1.0).unit(), r * v(0.55, 0.0, 1.0).unit()));
    }
    // incisors, upper and lower
    for k in (0..6).map(f64::from) {
        let x = (-0.42 + 0.168 * k) * MH;
        det.push(add(Sphere(p(v(x, -4.82 + 0.06 * (k - 2.5).abs(), -0.98)), rf(0.16)), 0.04));
        det.push(add(Sphere(j(v(x * 0.85, -4.55 + 0.05 * (k - 2.5).abs(), -0.98)), rf(0.15)), 0.04));
    }
    let info = Head {
        eyes,
        grooves,
        muzzle: [p(v(0.0, -2.3, -0.4)), p(v(0.0, -4.9, -0.6))],
        jaw: [j(v(0.0, -2.3, -1.3)), j(v(0.0, -4.5, -1.3))],
        nose: p(v(0.0, -5.1, -0.2)),
        brow: p(v(0.0, -1.5, 0.7)),
        skull: p(v(0.0, 0.4, 0.3)),
    };
    (body, det, info)
}

/// Short, broad-based triangular ears with rounded tips, set high on the skull and laid back and out
/// for the snarl; each deeply cupped forward-out with a ridge of guard hair rising from the base of the
/// cup. Added after the fur pass so the blade stays clean.
pub fn ear_ops(cfg: &Cfg, cc: V3, r: M3) -> Vec<Op> {
    let p = |q: V3| cc + r * q;
    let rf = |r| cfg.r_feature(r);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 0.95, 0.55, 1.15));
        let tip = p(v(sx * 1.45, 1.45, 2.75));
        let opening = r * v(sx * 0.45, -1.0, 0.35).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.72, 1.15);
        ops.push(add(FlatCone::new(b0, tip, 0.98, rf(0.22), t, side).rounded(0.3 * t), 0.25));
        ops.push(add(Ellipsoid(b0 - opening * 0.15 + r * v(0.0, 0.2, -0.2), v(0.72, 0.62, 0.5), r), 0.25));
        let cut = opening * (t * 0.5 + 0.1);
        ops.push(sub(FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.66, 0.12, 0.6, side), 0.15));
        let ax = (tip - b0).unit();
        let wv = (side - ax * side.dot(ax)).unit();
        // guard-hair tufts rising from the base of the cup
        for o in [-0.22, 0.18] {
            let q0 = b0 + ax * 0.25 + wv * o + opening * 0.08;
            ops.extend(bezier_tube(
                q0,
                q0 + ax * 0.45 + opening * 0.04,
                q0 + ax * 0.8 - wv * o * 0.4,
                rf(0.17),
                rf(0.15),
                5,
                0.05,
            ));
        }
    }
    ops
}

/// Eyes and wrinkles, set where a ray from inside the head meets the furred surface.
fn surface_details(f: &mut Field, head: &Head) {
    for &(o, d) in &head.eyes {
        let Some(p) = f.surface_point(o, d, 40.0) else { continue };
        f.sub(Ellipsoid(p + d * 0.08, v(0.5, 0.32, 0.4), basis(d, UP)), 0.12); // almond socket
        f.add(Sphere(p - d * 0.3, 0.3), 0.04);
    }
    for &(o, d0, d1) in &head.grooves {
        let pts: Vec<V3> =
            linspace(0.0, 1.0, 9).filter_map(|t| f.surface_point(o, (d0 * (1.0 - t) + d1 * t).unit(), 40.0)).collect();
        for q in pts.windows(2) {
            f.sub(Cone(q[0], q[1], 0.12, 0.12), 0.1);
        }
    }
}

/// Joints of the Wolf standing on a base h thick.
pub fn skeleton(h: f64) -> Skeleton {
    let g = h + 0.15; // paw soles sit just into the textured ground
    let at = |q: [[f64; 3]; 4]| q.map(|q| v(q[0], q[1], g + q[2]));
    Skeleton {
        head: v(0.4, -6.0, g + 16.0),
        head_r: rot(-10.0, 0.0, 12.0),
        // the chest is narrow, so the legs stand close together under it
        right_fore: at([[-1.55, -4.1, 11.2], [-1.5, -2.5, 8.1], [-1.5, -3.0, 2.3], [-1.5, -3.55, 0.85]]),
        left_fore: at([[1.55, -4.1, 11.2], [1.65, -2.9, 8.1], [1.7, -5.0, 5.7], [1.7, -4.75, 4.25]]),
        left_hind: at([[1.55, 6.0, 11.6], [1.75, 4.0, 7.5], [1.7, 7.3, 3.75], [1.65, 6.75, 0.85]]),
        right_hind: at([[-1.55, 6.0, 11.6], [-1.75, 4.6, 7.2], [-1.7, 8.25, 3.9], [-1.7, 8.5, 1.0]]),
    }
}

/// The Wolf without base or ground, on a 25 mm base, and the height of the crown of its head. coat: size of the locks
/// and depth of their tiers; ruff: bulk of the ruff and reach of its fur (1 for the Wolf itself).
pub fn figure(cfg: &Cfg, seed: u64, coat: f64, ruff: f64) -> Result<(Manifold, Option<f64>)> {
    let (_, h, _) = base_dims(25.0);
    let s = skeleton(h);
    let g = h + 0.15;
    let at = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let ell = |c: V3, r: V3, rx: f64, k: f64| add(Ellipsoid(c, r, rot(rx, 0.0, 0.0)), k);
    let mut ops = vec![
        ell(at(0.0, -1.5, 11.5), v(2.05, 3.8, 3.15), -6.0, 0.0), // ribcage, narrow and deep
        ell(at(0.0, -3.2, 10.0), v(1.45, 2.1, 2.0), 0.0, 0.9),   // keel of the brisket, between the elbows
        ell(at(0.0, -4.3, 11.1), v(1.35, 1.2, 1.5), 0.0, 0.7),   // point of the chest
        ell(at(0.0, -2.3, 14.0), v(1.4, 2.2, 0.95), 0.0, 0.8),   // withers
        ell(at(0.0, 1.6, 11.6), v(1.8, 1.9, 2.05), 18.0, 0.9),   // last ribs rising to the tuck
        ell(at(0.0, 3.3, 12.95), v(1.55, 2.6, 1.5), 0.0, 0.9),   // slim loin, tucked up
        ell(at(0.0, 6.0, 12.75), v(1.85, 2.3, 2.0), -12.0, 0.9), // sloping croup
    ];
    for sx in [-1.0, 1.0] {
        ops.push(ell(at(sx * 1.35, -2.7, 12.3), v(0.85, 1.9, 2.6), -25.0, 0.7)); // shoulder blade
        ops.push(ell(at(sx * 1.4, 5.5, 10.5), v(1.0, 2.3, 2.5), 24.0, 0.8)); // thigh, one smooth mass
    }
    ops.push(add(Cone(at(0.0, -3.4, 13.0), at(0.3, -5.3, 15.0), 1.85, 1.5), 0.8)); // neck under the ruff
    ops.push(ell(at(0.1, -4.2, 13.6), v(2.1, 2.0, 2.4) * ruff, -25.0, 0.8));
    ops.push(ell(at(0.05, -4.8, 11.6), v(1.5, 1.2, 1.5), 0.0, 0.7)); // chest bib
    for leg in [&s.right_fore, &s.left_fore] {
        ops.extend(foreleg_ops(cfg, leg));
    }
    for leg in [&s.left_hind, &s.right_hind] {
        ops.extend(hindleg_ops(cfg, leg));
    }
    let mut det = Vec::new();
    let fwd = v(0.0, -1.0, 0.0);
    let flat = |leg: &Leg| v(leg[3][0], leg[3][1] - 0.2, g - 0.1);
    let raised = s.left_fore[3] + v(0.0, 0.45, -0.35);
    let toes = s.right_hind[3] + v(0.0, -0.4, -0.75); // heel raised, pushing off
    for (b, d) in [
        paw_ops(cfg, flat(&s.right_fore), fwd, UP, 1.0, true, -1.0, false),
        paw_ops(cfg, flat(&s.left_hind), fwd, UP, 1.0, false, 1.0, false),
        paw_ops(cfg, raised, v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), 1.0, true, 1.0, true),
        paw_ops(cfg, toes, v(0.0, -0.8, -0.6), v(0.0, -0.6, 0.8), 1.0, false, -1.0, false),
    ] {
        ops.extend(b);
        det.extend(d);
    }
    // tail: thin at the root, a bushy brush hanging straight down to the hocks
    let tail = [at(0.0, 8.0, 13.3), at(0.15, 9.3, 11.6), at(0.3, 10.0, 8.7), at(0.45, 10.35, 5.9)];
    ops.extend(bezier_tube(tail[0], at(0.1, 9.2, 12.6), tail[1], 0.95, 1.3, 6, 0.3));
    ops.extend(bezier_tube(tail[1], at(0.25, 9.9, 10.3), tail[2], 1.3, 1.4, 6, 0.3));
    ops.extend(bezier_tube(tail[2], at(0.4, 10.15, 7.2), tail[3], 1.4, cfg.r_haft(0.6), 6, 0.3));
    let (hc, hr) = (s.head, s.head_r);
    let (hb, hd, head) = head_ops(cfg, hc, hr);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, cfg.vox(0.095), 1.4);
    // fur: directional locks graded by region
    let mix = |a: V3, b: V3, t: f64| a + (b - a) * t;
    let (fore, hind) = ([&s.right_fore, &s.left_fore], [&s.left_hind, &s.right_hind]);
    // lower legs: short and close from mid-forearm down; the coat of the upper legs overlaps it
    let mut lower: Vec<Cap> = fore.iter().map(|l| (mix(l[1], l[2], 0.5), l[3], 1.05)).collect();
    lower.extend(hind.iter().map(|l| (mix(l[1], l[2], 0.55), l[3], 1.0)));
    let mut upper: Vec<Cap> = fore.iter().map(|l| (l[0], mix(l[1], l[2], 0.4), 1.25)).collect();
    upper.extend(hind.iter().map(|l| (l[1], mix(l[1], l[2], 0.45), 1.25)));
    let mut long: Vec<Cap> = fore.iter().map(|l| (mix(l[1], l[2], 0.05), mix(l[1], l[2], 0.55), 0.8)).collect();
    long.extend([-1.0, 1.0].map(|sx| (at(sx * 1.5, 7.3, 11.0), at(sx * 1.65, 6.0, 7.6), 1.0)));
    let on = |x: f64, y: f64, z: f64| hc + hr * v(x, y, z);
    let cheeks = [-1.0, 1.0].map(|sx| (on(sx * 1.4, 0.3, -0.85), on(sx * 1.5, 1.2, -1.0), 0.9)).to_vec();
    let thighs = [-1.0, 1.0].map(|sx| (at(sx * 1.4, 5.6, 11.6), at(sx * 1.7, 4.6, 7.6), 1.9)).to_vec();
    let short = LockFur::plain;
    let shaggy = |caps: Vec<Cap>, flow: V3, w: f64, l: f64, a: f64, seed: u64| {
        LockFur::plain(caps, flow, w * coat, l * coat, a * coat, seed)
    };
    let regions = [
        short(vec![(head.muzzle[0], head.muzzle[1], 1.1)], hr * v(0.0, 1.0, 0.3), 0.2, 0.32, 0.03, seed), // velvet
        short(vec![(hc, head.skull, 1.7), (head.brow, head.muzzle[0], 1.0)], hr * v(0.0, 1.0, 0.2), 0.24, 0.45, 0.06, seed + 1),
        // ruff: long tiers back and down; bib: down
        shaggy(vec![(at(0.0, -3.4, 13.3), at(0.25, -5.2, 15.0), 2.9 * ruff)], v(0.0, 0.85, -0.5), 0.5, 1.5, 0.28, seed + 9),
        shaggy(vec![(at(0.0, -5.0, 12.6), at(0.0, -4.6, 10.2), 1.8 * ruff)], v(0.0, 0.25, -0.97), 0.48, 1.4, 0.26, seed + 3),
        shaggy(cheeks, hr * v(0.0, 1.0, -0.3).unit(), 0.4, 1.1, 0.2, seed + 10), // swept back
        shaggy(long, v(0.0, 0.2, -1.0), 0.42, 1.2, 0.2, seed + 11),              // feathering of the forearms, breeches
        // saddle: the body coat, deeper (same pattern, no seam)
        shaggy(vec![(at(0.0, -2.6, 14.2), at(0.0, 1.5, 13.8), 1.9)], v(0.0, 0.95, -0.3), 0.4, 0.95, 0.17, seed + 9),
        shaggy(upper, v(0.0, 0.3, -1.0), 0.36, 0.8, 0.12, seed + 5),
        short(lower, v(0.0, 0.15, -1.0), 0.22, 0.38, 0.035, seed + 6),
        shaggy(thighs, v(0.0, 0.45, -0.9), 0.4, 0.95, 0.15, seed + 7),
        shaggy(vec![(tail[0], tail[1], 1.7), (tail[1], tail[3], 1.7)], v(0.05, 0.35, -0.94), 0.5, 1.5, 0.24, seed + 8),
    ];
    let body_fur = shaggy(vec![], v(0.0, 0.95, -0.3), 0.4, 0.95, 0.12, seed + 9);
    let quiet = [(head.muzzle[1], head.nose, 0.75), (head.jaw[0], head.jaw[1], 0.75), (head.muzzle[0], head.muzzle[1], 0.5)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    det.iter().for_each(|o| f.apply_op(o));
    surface_details(&mut f, &head);
    // tail brush: V grooves that run down the tail from the root, twisting slightly, part the locks
    let line = Edge::new(&tail);
    for j in (0..7).map(f64::from) {
        let mut pts = Vec::new();
        for u in linspace(0.3, 0.97, 13) {
            let m = frame(line.p((u + 0.04).min(1.0)) - line.p((u - 0.04).max(0.0)), UP);
            let a = 2.0 * PI * j / 7.0 + 0.5 * u + 0.25 * (7.0 * u + j).sin();
            let d = m.0[0] * a.cos() + m.0[1] * a.sin();
            pts.extend(first_hit(&f, line.p(u), d, 3.0).map(|p| p + d * 0.04)); // shallow, the brush stays solid
        }
        let r = cfg.pick(0.12, 0.2);
        for q in pts.windows(2) {
            f.sub(Cone(q[0], q[1], r, r), 0.06);
        }
    }
    // ears last, so no lock of the ruff lands on them
    ear_ops(cfg, hc, hr).iter().for_each(|o| f.apply_op(o));
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let top = f.surface_point(hc, UP, 40.0).map(|p| p[2] - h);
    Ok((f.to_solid()?, top))
}
