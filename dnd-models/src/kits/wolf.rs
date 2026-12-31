//! Parts of the wolves (dire wolf, werewolf): paws, snarling head and laid-back ears; and the whole furred Wolf
//! (`detailed/wolf.py`) on the legs of `quadruped.rs`, with its stance.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::fur::{first_hit, fur_pass, surface_details, Cap, Head, LockFur};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::{self, polyline};
use crate::kits::place::frame;
use crate::kits::quadruped::{foreleg, hindleg, wolf_paw, Stance};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Compact oval canine paw (`fur::paw_ops`, tightened): sole centre c, toe direction f,
/// dorsal direction u. Four arched toes, the middle two longest and close together, short claws, a
/// dewclaw on the inner side of a forepaw; digital and a heart-shaped metacarpal pad when the sole
/// shows. Returns (body ops, detail ops).
pub fn paw_ops(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool) -> (Vec<Op>, Vec<Op>) {
    let m = parts::paw_frame(f, u);
    let p = |q: V3| c + m * q * s;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(p(v(0.0, -0.15, 0.55)), v(0.72, 0.98, 0.55) * s, m), 0.0));
    let xs = [-0.47, -0.16, 0.16, 0.47];
    let fy = [0.6, 0.9, 0.9, 0.6];
    // four toes, knuckles arched up
    for (x, y) in xs.iter().copied().zip(fy.iter().copied()) {
        body.push(add(Ellipsoid(p(v(x, y, 0.4)), v(0.25, 0.36, 0.34) * s, m), 0.14 * s));
        det.push(add(Cone(p(v(x, y + 0.28, 0.42)), p(v(x * 1.04, y + 0.5, 0.1)), cfg.r_feature(0.15 * s), cfg.r_feature(0.1 * s)), 0.04));
    }
    // clefts between the toes on the dorsal side
    for x in [-0.31, 0.0, 0.31] {
        det.push(sub(rod(p(v(x, 0.58, 0.85)), p(v(x, 1.2, 0.5)), 0.07 * s), 0.06 * s));
    }
    // dewclaw on the inner side, above the paw
    if front {
        let dx = side * 0.6;
        body.push(add(Sphere(p(v(dx, -0.45, 1.3)), 0.22 * s), 0.12 * s));
        det.push(add(Cone(p(v(dx * 1.05, -0.35, 1.25)), p(v(dx * 1.12, -0.1, 0.95)), cfg.r_feature(0.13 * s), cfg.r_feature(0.1 * s)), 0.04));
    }
    if pads {
        det.push(add(Ellipsoid(p(v(0.0, -0.2, 0.06)), v(0.46, 0.36, 0.2) * s, m), 0.05 * s));
        for (x, y) in xs.iter().copied().zip(fy.iter().copied()) {
            det.push(add(Ellipsoid(p(v(x * 0.95, y - 0.02, 0.08)), v(0.2, 0.22, 0.14) * s, m), 0.03 * s));
        }
    }
    (body, det)
}

/// Long wedge-shaped snarling wolf head, after `canine.head_ops`: narrower skull, a flat forehead that
/// drops in a defined stop to the muzzle bridge, and the muzzle stretched forward (every point ahead of
/// the stop is pushed forward by `stretch` times its distance from it) so it tapers long and straight
/// to the nose. Ears are left to ear_ops. Returns (body ops, detail ops, info).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64, mh: f64, jaw_open: f64, stretch: f64) -> (Vec<Op>, Vec<Op>, Head) {
    head_of(cfg, c, r, s, w, mh, jaw_open, stretch, true)
}

/// `head_ops`; `root`: with the root of the tongue.
#[allow(clippy::too_many_arguments)]
pub fn head_of(cfg: &Cfg, c: V3, r: M3, s: f64, w: f64, mh: f64, jaw_open: f64, stretch: f64, root: bool) -> (Vec<Op>, Vec<Op>, Head) {
    let st = |q: V3| v(q[0], q[1] + stretch * (q[1] + 1.5).min(0.0), q[2]);
    let p = |q: V3| c + r * st(q) * s;
    let rl = |rx: f64, ry: f64, rz: f64| r * rot(rx, ry, rz);
    let e = |q: V3, rad: V3, rr: M3| Ellipsoid(p(q), rad * s, rr);
    let (mut body, mut det, mut eyes, mut grooves) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.15, 0.0), v(1.6 * w, 2.0, 1.55), r), 0.0)); // cranium
    body.push(add(e(v(0.0, 1.25, 0.7), v(0.45 * w, 1.0, 0.42), r), 0.35 * s)); // occiput
    body.push(add(e(v(0.0, -1.1, 0.55), v(1.2 * w, 0.95, 0.8), r), 0.45 * s)); // forehead, flat
    for sx in [-1.0, 1.0] {
        // brow ridge
        body.push(add(e(v(sx * 0.62 * w, -1.55, 0.72), v(0.55, 0.45, 0.32), rl(0.0, sx * 20.0, 0.0)), 0.2 * s));
        // cheeks / zygomatic arch
        body.push(add(e(v(sx * 1.15 * w, -0.85, -0.55), v(0.9 * w, 1.15, 0.85), r), 0.45 * s));
        // cheek ruff
        body.push(add(e(v(sx * 1.4 * w, 0.35, -0.85), v(0.8 * w, 1.2, 0.95), rl(0.0, 0.0, sx * 15.0)), 0.45 * s));
    }
    // muzzle: a straight bridge below the forehead (the stop), tapering to the nose
    for (q, rad) in [
        (v(0.0, -2.45, -0.3), v(0.95 * mh, 1.1, 0.88 * mh)),
        (v(0.0, -3.55, -0.42), v(0.75 * mh, 1.05, 0.7 * mh)),
        (v(0.0, -4.55, -0.48), v(0.56 * mh, 0.75, 0.56 * mh)),
    ] {
        body.push(add(e(q, rad, r), 0.4 * s));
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
    let jt = |q: V3| c + r * (st(piv) + rj0 * (st(q) - st(piv))) * s;
    let rj = rl(jaw_open, 0.0, 0.0);
    for (q, rad) in [
        (v(0.0, -2.3, -1.45), v(0.85 * mh, 1.2, 0.5 * mh)),
        (v(0.0, -3.45, -1.55), v(0.66 * mh, 1.05, 0.42 * mh)),
        (v(0.0, -4.35, -1.55), v(0.5 * mh, 0.6, 0.36 * mh)),
    ] {
        body.push(add(Ellipsoid(jt(q), rad * s, rj), 0.3 * s));
    }
    // tongue
    body.push(add(Ellipsoid(jt(v(0.0, -3.3, -1.15)), v(0.42 * mh, 1.3, 0.2) * s, rj), 0.1 * s));
    // its root, buried in the throat: at the draft resolution the tongue came loose without it (in the Python model too)
    if root {
        body.push(add(Cone(jt(v(0.0, -2.5, -1.15)), jt(v(0.0, -1.3, -1.1)), 0.18 * s, 0.26 * s), 0.1 * s));
    }
    // crisp details (after the fur pass)
    det.push(add(e(v(0.0, -4.98, -0.12), v(0.46 * mh, 0.36, 0.33), r), 0.1 * s)); // nose leather
    for sx in [-1.0, 1.0] {
        // comma nostrils
        det.push(sub(e(v(sx * 0.19, -5.3, -0.16), v(0.1, 0.16, 0.11), rl(0.0, 0.0, sx * 35.0)), 0.04 * s));
        det.push(sub(rod(p(v(sx * 0.25, -5.28, -0.2)), p(v(sx * 0.4, -5.15, -0.33)), 0.06 * s), 0.03 * s));
    }
    det.push(sub(rod(p(v(0.0, -5.32, -0.22)), p(v(0.0, -5.02, -0.6)), 0.055 * s), 0.04 * s)); // philtrum
    for sx in [-1.0, 1.0] {
        eyes.push((p(v(sx * 0.28 * w, -0.95, 0.3)), r * v(sx * 0.6 * w, -1.0, 0.22).unit()));
        body.push(add(Ellipsoid(p(v(sx * 0.68 * w, -1.75, 0.92)), v(0.5, 0.28, 0.2) * s, rl(0.0, sx * 25.0, sx * 18.0)), 0.22 * s));
        // side snarl wrinkles, from the nose bridge back toward the cheek
        for k in 0..3 {
            let o = p(v(0.0, -2.7 - 0.42 * (k as f64), -0.35));
            grooves.push((o, r * v(sx * 0.7, -0.2, 1.0).unit(), r * v(sx * 1.0, 0.3, 0.1).unit()));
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
            jt(v(sx * 0.64 * mh, -2.5, -1.0)),
            jt(v(sx * 0.58 * mh, -3.6, -1.08)),
            jt(v(sx * 0.28 * mh, -4.55, -1.08)),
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
            Cone(jt(v(sx * 0.41 * mh, -4.0, -1.05)), jt(v(sx * 0.39 * mh, -3.85, -0.35)), cfg.r_feature(0.28 * s), cfg.tip(0.08 * s)),
            0.05 * s,
        ));
        for k in 0..3 {
            let yk = -3.55 + 0.45 * (k as f64);
            det.push(add(
                Cone(p(v(sx * 0.68 * mh, yk, -0.92)), p(v(sx * 0.68 * mh, yk + 0.05, -1.28)), cfg.r_feature(0.22 * s), cfg.tip(0.1 * s)),
                0.04 * s,
            ));
            det.push(add(
                Cone(jt(v(sx * 0.54 * mh, yk + 0.1, -1.05)), jt(v(sx * 0.54 * mh, yk + 0.1, -0.74)), cfg.r_feature(0.2 * s), cfg.tip(0.1 * s)),
                0.04 * s,
            ));
        }
    }
    // transverse snarl wrinkles across the nose bridge
    for k in 0..4 {
        let o = p(v(0.0, -2.6 - 0.42 * (k as f64), -0.35));
        grooves.push((o, r * v(-0.55, 0.0, 1.0).unit(), r * v(0.55, 0.0, 1.0).unit()));
    }
    // incisors, upper and lower
    for k in 0..6 {
        let x = (-0.42 + 0.168 * (k as f64)) * mh;
        det.push(add(Sphere(p(v(x, -4.82 + 0.06 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.16 * s)), 0.04 * s));
        det.push(add(Sphere(jt(v(x * 0.85, -4.55 + 0.05 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.15 * s)), 0.04 * s));
    }
    let (muzzle, jaw) = ((p(v(0.0, -2.3, -0.4)), p(v(0.0, -4.9, -0.6))), (jt(v(0.0, -2.3, -1.3)), jt(v(0.0, -4.5, -1.3))));
    let (nose, brow, skull) = (p(v(0.0, -5.1, -0.2)), p(v(0.0, -1.5, 0.7)), p(v(0.0, 0.4, 0.3)));
    (body, det, Head { s, eyes, grooves, muzzle, jaw, nose, brow, skull })
}

/// Short, broad-based triangular ears with rounded tips, set high on the skull and laid back and out
/// for the snarl; each deeply cupped forward-out with a ridge of guard hair rising from the base of the
/// cup. Added after the fur pass so the blade stays clean.
pub fn ear_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> Vec<Op> {
    let p = |q: V3| c + r * q * s;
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
        ops.push(sub(FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.66 * s, 0.12 * s, 0.6 * s, side), 0.15 * s));
        let ax = (tip - b0).unit();
        let wv = (side - ax * side.dot(ax)).unit();
        // guard-hair tufts rising from the base of the cup
        for o in [-0.22, 0.18] {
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

/// Long bone lying on the ground: a shaft with two knobbed ends (`death_dog._bone`).
pub fn long_bone(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, b: V3, r: f64) {
    let side = (b - a).unit().cross(v(0.0, 0.0, 1.0)).unit();
    ops.push(add(Cone(a, b, cfg.r_feature(r), cfg.r_feature(r * 0.85)), 0.05));
    for p in [a, b] {
        for sg in [-1.0, 1.0] {
            ops.push(add(Sphere(p + side * sg * r * 0.7, cfg.r_feature(r * 1.15)), 0.06));
        }
    }
}

/// What the scavengers left: a split shin bone, an arc of ribs on its spine and four pebbles, on a 25 mm base.
pub fn carcass(cfg: &Cfg, ops: &mut Vec<Op>, h: f64, rng: &mut Rng) {
    let (rib, spine) = (cfg.r_feature(0.22), cfg.r_feature(0.38));
    long_bone(cfg, ops, v(5.6, -6.6, h + 0.25), v(7.8, -3.9, h + 0.25), 0.26);
    ops.push(sub(Cone(v(7.3, -4.5, h + 0.6), v(8.2, -3.4, h + 0.6), 0.22, 0.22), 0.04));
    let (a, b) = (v(5.2, 6.4, h + 0.45), v(8.4, 1.6, h + 0.45));
    ops.push(add(Cone(a, b, spine, spine), 0.05));
    let side = (b - a).cross(v(0.0, 0.0, 1.0)).unit(); // toward the center of the base
    for k in 0..5 {
        let c = a + (b - a) * (0.12 + 0.19 * k as f64);
        let l = 2.0 - 0.18 * (k as f64 - 1.5).abs(); // longest ribs mid-chest
        // arching up and over, curling back toward the ground
        let arc = linspace(0.0, 2.0, 7).map(|t| c + side * l * (1.0 - t.cos()) * 0.9 + v(0.0, 0.0, l * t.sin() * 0.85));
        ops.extend(arc.collect::<Vec<_>>().windows(2).map(|w| add(Cone(w[0], w[1], rib, rib), 0.04)));
        ops.push(add(Sphere(c + v(0.0, 0.0, 0.3), cfg.r_feature(0.34)), 0.05)); // vertebra
    }
    for (x, y, r) in [(-6.8, 6.6, 0.55), (-8.4, -2.4, 0.45), (2.6, 9.6, 0.5), (0.4, -10.4, 0.42)] {
        let turn = rot(0.0, 0.0, rng.uniform(0.0, 180.0));
        ops.push(add(Ellipsoid(v(x, y, h + 0.1), v(r * 1.2, r, r * 0.7), turn), 0.12));
    }
}

/// Joints of the Wolf standing on a base h thick.
pub fn skeleton(h: f64) -> Stance {
    let g = h + 0.15; // paw soles sit just into the textured ground
    let at = |q: [[f64; 3]; 4]| q.map(|q| v(q[0], q[1], g + q[2]));
    Stance {
        head: v(0.4, -6.0, g + 16.0),
        head_r: rot(-10.0, 0.0, 12.0),
        // the chest is narrow, so the legs stand close together under it
        rf: at([[-1.55, -4.1, 11.2], [-1.5, -2.5, 8.1], [-1.5, -3.0, 2.3], [-1.5, -3.55, 0.85]]),
        lf: at([[1.55, -4.1, 11.2], [1.65, -2.9, 8.1], [1.7, -5.0, 5.7], [1.7, -4.75, 4.25]]),
        lh: at([[1.55, 6.0, 11.6], [1.75, 4.0, 7.5], [1.7, 7.3, 3.75], [1.65, 6.75, 0.85]]),
        rh: at([[-1.55, 6.0, 11.6], [-1.75, 4.6, 7.2], [-1.7, 8.25, 3.9], [-1.7, 8.5, 1.0]]),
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
    for leg in [&s.rf, &s.lf] {
        ops.extend(foreleg(cfg, leg));
    }
    for leg in [&s.lh, &s.rh] {
        ops.extend(hindleg(cfg, leg));
    }
    let mut det = Vec::new();
    let fwd = v(0.0, -1.0, 0.0);
    let flat = |leg: &[V3; 4]| v(leg[3][0], leg[3][1] - 0.2, g - 0.1);
    let raised = s.lf[3] + v(0.0, 0.45, -0.35);
    let toes = s.rh[3] + v(0.0, -0.4, -0.75); // heel raised, pushing off
    for (b, d) in [
        wolf_paw(cfg, flat(&s.rf), fwd, UP, 1.0, true, -1.0, false),
        wolf_paw(cfg, flat(&s.lh), fwd, UP, 1.0, false, 1.0, false),
        wolf_paw(cfg, raised, v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), 1.0, true, 1.0, true),
        wolf_paw(cfg, toes, v(0.0, -0.8, -0.6), v(0.0, -0.6, 0.8), 1.0, false, -1.0, false),
    ] {
        ops.extend(b);
        det.extend(d);
    }
    // tail: thin at the root, a bushy brush hanging straight down to the hocks
    let tail = [at(0.0, 8.0, 13.3), at(0.15, 9.3, 11.6), at(0.3, 10.0, 8.7), at(0.45, 10.35, 5.9)];
    ops.extend(parts::bezier_tube_ops(tail[0], at(0.1, 9.2, 12.6), tail[1], 0.95, 1.3, 6, 0.3));
    ops.extend(parts::bezier_tube_ops(tail[1], at(0.25, 9.9, 10.3), tail[2], 1.3, 1.4, 6, 0.3));
    ops.extend(parts::bezier_tube_ops(tail[2], at(0.4, 10.15, 7.2), tail[3], 1.4, cfg.r_haft(0.6), 6, 0.3));
    let (hc, hr) = (s.head, s.head_r);
    let (hb, hd, head) = head_ops(cfg, hc, hr, 1.0, 0.9, 0.92, 22.0, 0.16);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, cfg.vox(0.095), 1.4);
    // fur: directional locks graded by region
    let mix = |a: V3, b: V3, t: f64| a + (b - a) * t;
    let (fore, hind) = ([&s.rf, &s.lf], [&s.lh, &s.rh]);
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
    let short = |caps: Vec<Cap>, flow: V3, w: f64, l: f64, a: f64, seed: u64| LockFur::plain(&caps, flow, w, l, a, seed);
    let shaggy = |caps: Vec<Cap>, flow: V3, w: f64, l: f64, a: f64, seed: u64| {
        LockFur::plain(&caps, flow, w * coat, l * coat, a * coat, seed)
    };
    let regions = [
        short(vec![(head.muzzle.0, head.muzzle.1, 1.1)], hr * v(0.0, 1.0, 0.3), 0.2, 0.32, 0.03, seed), // velvet
        short(vec![(hc, head.skull, 1.7), (head.brow, head.muzzle.0, 1.0)], hr * v(0.0, 1.0, 0.2), 0.24, 0.45, 0.06, seed + 1),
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
    let quiet = [(head.muzzle.1, head.nose, 0.75), (head.jaw.0, head.jaw.1, 0.75), (head.muzzle.0, head.muzzle.1, 0.5)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    det.iter().for_each(|o| f.apply_op(o));
    surface_details(&mut f, &head);
    // tail brush: V grooves that run down the tail from the root, twisting slightly, part the locks
    let line = polyline(&tail);
    for j in (0..7).map(f64::from) {
        let mut pts = Vec::new();
        for u in linspace(0.3, 0.97, 13) {
            let m = frame(line((u + 0.04).min(1.0)) - line((u - 0.04).max(0.0)), UP);
            let a = 2.0 * PI * j / 7.0 + 0.5 * u + 0.25 * (7.0 * u + j).sin();
            let d = m.0[0] * a.cos() + m.0[1] * a.sin();
            pts.extend(first_hit(&f, line(u), d, 3.0).map(|p| p + d * 0.04)); // shallow, the brush stays solid
        }
        let r = cfg.pick(0.12, 0.2);
        for q in pts.windows(2) {
            f.sub(Cone(q[0], q[1], r, r), 0.06);
        }
    }
    // ears last, so no lock of the ruff lands on them
    f.apply_each(&ear_ops(cfg, hc, hr, 1.0));
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let top = f.surface_point(hc, UP, 40.0).map(|p| p[2] - h);
    Ok((f.to_solid()?, top))
}
