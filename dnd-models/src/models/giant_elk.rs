//! Giant Elk (#1088), Huge in the SRD, on the 50 mm Large base: the old guardian of a wood, with the broad palms of the
//! extinct Irish elk for antlers. Wrens have nested between them. He has planted one hoof on a poacher's bow and lifts the
//! other over the poacher's trap, which has closed on its owner's boot.
use crate::bases::{base_dims, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arclen, mushroom, on_base};
use crate::kits::courtly::arrow;
use crate::kits::deer;
use crate::kits::dino::fern;
use crate::kits::foliage::Leaf;
use crate::kits::fur::{catmull, fur_pass, limb_regions, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::parts::{sheet, Boulder};
use crate::kits::place::{Disc, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const H: f64 = 3.6; // height of the base
const SEED: u64 = 10880;
/// The beast is laid out at the size of the Elk and scaled by this.
const S: f64 = 1.3;

/// A point of the beast, in the Elk's millimeters above the base top.
fn beast(x: f64, y: f64, z: f64) -> V3 {
    v(x * S, y * S, H + z * S)
}

/// A point of the ground, z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// The head's frame: it looks along local -y, up is z. He looks down at whoever comes, a little to his left.
fn head_frame() -> Local {
    Local::new(beast(1.05, -10.0, 28.2), rot(10.0, 0.0, 9.0), S)
}

/// A leg: its joints, then the middle of the sole, the way the toes point and the upper side of the hoof.
fn leg(front: bool, side: f64) -> ([V3; 4], [V3; 3]) {
    let (ahead, down) = (v(0.0, -1.0, 0.0), UP);
    match (front, side > 0.0) {
        (true, true) => {
            let q = |x: f64, y: f64, z: f64| beast(x, y - 0.6, z);
            ([q(2.3, -3.8, 15.0), q(2.7, -2.4, 11.2), q(2.5, -3.6, 6.4), q(2.4, -3.8, 2.1)], [q(2.4, -4.4, 0.2), ahead, down])
        }
        // lifted, the hoof folded back under it
        (true, false) => (
            [beast(-2.3, -4.2, 15.0), beast(-2.7, -2.9, 11.6), beast(-2.6, -7.4, 10.0), beast(-2.5, -6.6, 5.7)],
            [beast(-2.5, -6.17, 3.75), v(0.0, -0.866, -0.5), v(0.0, -0.5, 0.866)],
        ),
        (false, left) => {
            let step = if left { -1.0 } else { 1.4 };
            let q = |x: f64, y: f64, z: f64, t: f64| beast(side * x, y + step * t, z);
            ([q(2.2, 9.0, 16.4, 0.0), q(3.0, 6.4, 11.6, 0.2), q(2.7, 11.4, 7.4, 0.7), q(2.6, 10.7, 2.0, 0.95)], [q(2.6, 10.0, 0.1, 1.0), ahead, down])
        }
    }
}

/// The beast without its antlers: body, neck, legs and head in one coat.
fn body(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let ctrl = [beast(0.0, 12.9, 15.8), beast(0.0, 11.2, 16.3), beast(0.0, 7.4, 16.5), beast(0.0, 2.4, 15.7), beast(0.0, -2.4, 16.0), beast(0.0, -5.3, 17.1), beast(0.1, -7.3, 20.2),
        beast(0.4, -8.5, 23.4), beast(0.8, -9.2, 26.2), beast(1.0, -9.5, 27.6)];
    // (half width, half height) at the control points
    const WIDE: [(f64, f64); 10] = [(1.7, 2.4), (3.0, 3.7), (3.7, 4.2), (4.2, 4.8), (4.0, 5.2), (3.5, 5.0), (2.8, 4.0), (2.2, 3.2), (1.8, 2.5), (1.5, 1.7)];
    let mut ops = deer::torso(&ctrl, &WIDE, S);
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * S, m), k * S);
    ops.push(ell(beast(0.0, -2.6, 20.0), v(1.8, 3.4, 2.0), M3::ID, 1.4)); // withers
    ops.push(ell(beast(0.0, -7.2, 14.8), v(2.1, 1.8, 2.9), rot(-20.0, 0.0, 0.0), 1.2)); // breast
    ops.push(add(Cone(beast(0.0, 13.6, 17.4), beast(0.0, 14.7, 15.2), 0.85 * S, 0.65 * S), 0.5 * S)); // stub tail
    let mut segs: Vec<Cap> = Vec::new();
    let mut hooves = Vec::new();
    for front in [true, false] {
        for s in [-1.0, 1.0] {
            let (joints, [sole, toes, top]) = leg(front, s);
            // the forearm's muscle lies along the raised leg
            ops.extend(deer::leg(&joints, front, s, if front && s < 0.0 { -70.0 } else { 10.0 }, S));
            let [a, b, c, d] = joints;
            segs.extend([(a, b, 2.6 * S), (b, c, 1.8 * S), (c, d, 1.0 * S)]);
            hooves.extend(deer::hoof(cfg, sole, toes, top, d, S));
        }
    }
    ops.extend(deer::head(&l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.0], [0.0, -5.6, -0.95]]));
    f.apply_ops(&ops);

    // the mane: rows of long locks from the throat down to the breast, each over the root of the next
    let mut rng = Rng::new(SEED + 1);
    let mut locks = Vec::new();
    let n = 8;
    for row in (0..n).rev() {
        let t = f64::from(row) / f64::from(n - 1); // 0 at the throat
        let c = ctrl[8].lerp(ctrl[5] + v(0.0, -0.6, -1.5) * S, t);
        for k in 0..5 {
            let a = (-64.0 + 32.0 * f64::from(k) + if row % 2 == 0 { 8.0 } else { -8.0 } + rng.uniform(-5.0, 5.0)).to_radians();
            let o = v(a.sin(), -a.cos(), -0.15).unit();
            let Some(p) = f.surface_point(c, o, 9.0) else { continue };
            let len = (2.6 + 1.6 * t) * rng.uniform(0.85, 1.15);
            let (root, mid) = (p - o * 0.55, p + o * 0.25 - UP * len * 0.5);
            let tip = p + o * 0.45 - UP * len + v(rng.uniform(-0.3, 0.3), 0.0, 0.0);
            locks.push(add(limb(&[root, mid, tip], &[0.95, 0.85, cfg.pick(0.42, 0.55)], 5), 0.3));
        }
    }
    f.apply_ops(&locks);

    // coat: short on the body and legs, long on the neck
    let fur = |caps: Vec<Cap>, flow: V3, w: f64, len: f64, amp: f64, s: u64| LockFur::new(cfg, caps, flow.unit(), w, len, amp, SEED + s);
    let mut reg = vec![
        fur(vec![(ctrl[8], ctrl[7], 3.6)], v(0.0, 0.2, -1.0), 1.1, 3.2, 0.3, 11),
        fur(vec![(ctrl[7], ctrl[6], 4.7)], v(0.0, 0.25, -1.0), 1.25, 3.6, 0.34, 12),
        fur(vec![(ctrl[6], ctrl[5] + v(0.0, -1.2, -0.6), 5.6), (beast(0.0, -7.2, 15.6), beast(0.0, -7.2, 13.2), 2.8)], v(0.0, 0.35, -1.0), 1.35, 3.8, 0.34, 13),
        fur(vec![(ctrl[4], ctrl[3], 6.6)], v(0.0, 1.0, -0.35), 1.0, 2.7, 0.12, 14),
        fur(vec![(ctrl[3], ctrl[1], 6.3)], v(0.0, 0.9, -0.5), 1.0, 2.7, 0.12, 15),
        fur(vec![(ctrl[1], ctrl[0], 4.7)], v(0.0, 0.3, -1.0), 0.9, 2.0, 0.1, 16),
    ];
    reg.extend(limb_regions(cfg, &segs, SEED + 20, 0.9, 2.3, 0.09));
    let rest = fur(Vec::new(), v(0.0, 1.0, -0.4), 0.75, 1.7, 0.06, 40);
    fur_pass(f, &reg, &rest, &[(l.p(0.0, -2.2, -0.3), l.p(0.0, -6.4, -0.4), 1.8 * S)], 1.2);

    // hooves; the closed mouth and the groove under the nose
    f.apply_ops(&hooves);
    let mut det = vec![sub(l.cone([0.0, -7.15, -0.6], [0.0, -7.1, -0.1], 0.11, 0.11), 0.06)];
    for s in [-1.0, 1.0] {
        det.push(sub(l.cone([s * 0.98, -4.0, -0.8], [s * 0.72, -6.0, -0.66], 0.13, 0.15), 0.06));
        det.push(sub(l.cone([s * 0.72, -6.0, -0.66], [0.0, -7.0, -0.6], 0.15, 0.13), 0.06));
    }
    f.apply_ops(&det);
    deer::face(f, &l, (v(1.0, 0.1, 0.3), v(0.15, -1.0, 0.1))); // ears spread, open to the front
}

/// Beam of an antler from the burr to where the palm opens, in the head's coordinates.
const BEAM: [(f64, f64, f64); 5] = [(0.95, 0.3, 1.1), (1.9, 1.1, 2.3), (3.9, 2.0, 3.3), (5.7, 2.3, 4.5), (7.2, 2.5, 6.2)];

/// The antler of one side as a surface: u along the palm from the beam to its top, w across it from the inner edge (-1) to
/// the outer one (1). The palm is hollow toward the front, like a hand held up.
struct Palm {
    l: Local,
    side: f64,
    spine: Vec<V3>,
}

impl Palm {
    fn new(side: f64) -> Palm {
        let line = [(5.7, 2.3, 4.5), (7.2, 2.5, 6.2), (8.6, 2.5, 8.3), (9.6, 2.1, 10.6)].map(|(x, y, z)| v(x, y, z));
        Palm { l: head_frame(), side, spine: catmull(&line, 41).0 }
    }
    fn at(&self, u: f64, w: f64) -> V3 {
        let x = u.clamp(0.0, 1.0) * 40.0;
        let i = (x as usize).min(39);
        let c = self.spine[i].lerp(self.spine[i + 1], x - i as f64);
        let half = 0.55 + 2.15 * crate::geom::smoothstep(0.0, 0.55, u) - 0.5 * crate::geom::smoothstep(0.75, 1.0, u);
        let q = c + v(0.79, -0.15, -0.6) * (half * w) + v(0.0, -0.6, 0.0) * (w * w * u);
        self.l.p(self.side * q[0], q[1], q[2])
    }
}

/// Antlers: burr, beam, a brow tine, and the palm with six points on its edge. Returns the point of the right antler's top
/// tine, where the wren sits.
fn antlers(cfg: &Cfg, f: &mut Field) -> V3 {
    let l = head_frame();
    let mut perch = V3::default();
    let mut ops: Vec<Op> = Vec::new();
    let bark = Arc::new(Noise3::new(0.8, SEED + 60));
    let r1 = cfg.pick(0.44, 0.6); // at the points of the tines
    for s in [-1.0, 1.0] {
        let beam = catmull(&BEAM.map(|(x, y, z)| l.p(s * x, y, z)), 33).0;
        let r: Vec<f64> = linspace(1.25, 0.95, beam.len()).collect();
        let pearl = bark.clone();
        ops.push(add(Displace(Tube::new(&beam, &r, true), move |p: V3| 0.1 * pearl.at(p), 0.11), 0.4));
        let ring = basis(beam[2] - beam[0], UP);
        for k in 0..10 {
            // the burr: a crown of small knobs
            let a = 2.0 * PI * f64::from(k) / 10.0;
            ops.push(add(Sphere(beam[2] + ring * v(a.cos() * 1.3, a.sin() * 1.3, 0.0), 0.46), 0.15));
        }
        // the brow tine, forward over the eye and up
        let (line, r) = deer::tine(beam[8], l.dir(s * 0.45, -1.0, 0.25), l.dir(s * 0.05, -0.6, 1.0), 6.0, 0.9, r1);
        ops.push(add(Tube::new(&line, &r, true), 0.4));

        let palm = Palm::new(s);
        let net: Vec<Vec<V3>> = linspace(0.0, 1.0, 11).map(|u| linspace(-1.0, 1.0, 7).map(|w| palm.at(u, w)).collect()).collect();
        ops.extend(sheet(&net, cfg.pick(1.15, 1.5), 0.15));
        // (root on the palm's middle line, place on its edge, length beyond the edge)
        for (i, (u0, u1, w1, len)) in
            [(0.05, 0.3, 1.0, 3.0), (0.25, 0.55, 1.0, 3.5), (0.45, 0.82, 1.0, 3.9), (0.6, 1.0, 0.55, 4.4), (0.6, 1.0, -0.25, 4.0), (0.5, 0.96, -1.0, 3.4)].into_iter().enumerate()
        {
            // a ridge runs over the palm from the beam into every tine
            let (a, b) = (palm.at(u0, 0.0), palm.at(u1, w1));
            let m = palm.at(0.5 * (u0 + u1), 0.5 * w1);
            ops.push(add(Tube::new(&[a, m, b], &[0.8, 0.78, 0.8], true), 0.3));
            let out = (b - m).unit();
            let (line, r) = deer::tine(b, out, (out * 0.35 + l.dir(0.0, -0.2, 1.0)).unit(), len, 0.8, r1);
            ops.push(add(Tube::new(&line, &r, true), 0.3));
            if i == 4 && s < 0.0 {
                perch = line[line.len() - 1];
            }
        }
        // rounded rim between the tines
        for w in [-1.0, 1.0] {
            let rim: Vec<V3> = linspace(0.0, 1.0, 13).map(|u| palm.at(u, w)).collect();
            ops.push(add(Tube::new(&rim, &[cfg.pick(0.68, 0.8); 13], true), 0.2));
        }
        let top: Vec<V3> = linspace(-1.0, 1.0, 7).map(|w| palm.at(1.0, w)).collect();
        ops.push(add(Tube::new(&top, &[cfg.pick(0.68, 0.8); 7], true), 0.2));
        // moss: pads on the beam, beards hanging from the inner and lower edges
        let cushion = bark.clone();
        ops.push(add(Displace(Ellipsoid(beam[20] + UP * 0.7, v(1.7, 1.25, 0.85), M3::ID), move |p: V3| 0.25 * cushion.at(p * 1.4), 0.28), 0.3));
        let hang = if s < 0.0 { [(0.22, -1.0, 4.6), (0.6, -1.0, 3.2), (0.12, 1.0, 5.4)] } else { [(0.3, -1.0, 3.6), (0.75, -1.0, 4.4), (0.16, 1.0, 4.2)] };
        for (k, (u, w, len)) in hang.into_iter().enumerate() {
            for (j, share) in [(-1.0, 0.7), (0.0, 1.0), (1.0, 0.8)] {
                let p = palm.at(u + 0.055 * j, w);
                let q = |t: f64| p - UP * (len * share * t) + v(0.22 * (5.0 * t + j + k as f64).sin(), 0.18 * (4.0 * t + j).cos(), 0.0);
                let pts: Vec<V3> = linspace(0.0, 1.0, 9).map(q).collect();
                let r: Vec<f64> = linspace(0.62, cfg.pick(0.42, 0.55), 9).collect();
                ops.push(add(Tube::new(&pts, &r, true), 0.3));
            }
        }
    }
    f.apply_ops(&ops);
    perch
}

/// Nest wedged between the beams, with three chicks that want to be fed.
fn nest(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let c = l.p(0.0, 0.9, 3.0);
    let mut rng = Rng::new(SEED + 2);
    let mut ops = vec![
        add(Cone(l.p(0.0, 0.5, 0.9), c - UP * 0.5, 2.0, 2.1), 0.4),
        add(Ellipsoid(c - UP * 0.3, v(2.75, 2.6, 1.4), M3::ID), 0.2),
        add(Ring(c + UP * 0.55, UP, 2.05, 0.8), 0.15),
    ];
    // twigs laid round it, their ends standing out
    for i in 0..cfg.choose(20, 11) {
        let a = f64::from(i) * 2.4 + rng.uniform(-0.2, 0.2);
        let (o, t) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let p = c + o * rng.uniform(2.35, 2.75) + UP * rng.uniform(-0.5, 0.95);
        let (h, lift) = (rng.uniform(1.3, 1.9), rng.uniform(-0.25, 0.3));
        let r = cfg.r_feature(0.32);
        ops.push(add(Cone(p - t * h, p + t * h + UP * lift, r, r), 0.05));
    }
    // chicks: a round body, a stretched neck, the beak wide open to the sky
    let r = cfg.r_feature(0.3);
    for (a, high) in [(-90.0f64, 0.0), (35.0, 0.45), (155.0, 0.2)] {
        let o = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let t = v(-o[1], o[0], 0.0);
        let (p, up) = (c + o * 0.95 + UP * 0.6, (UP + o * 0.25).unit());
        let q = p + up * (1.35 + high);
        ops.push(add(Sphere(p, 0.95), 0.1));
        ops.push(add(Cone(p, q, 0.6, 0.55), 0.15));
        ops.push(add(Sphere(q, 0.78), 0.1));
        if cfg.fdm {
            ops.push(add(Cone(q, q + up * 1.5, 0.6, r), 0.1)); // the beak is shut on FDM
        } else {
            for s in [-1.0, 1.0] {
                ops.push(add(Cone(q + up * 0.45 + o * s * 0.15, q + up * 1.55 + o * s * 0.75, 0.5, r), 0.08));
                ops.push(sub(Sphere(q + up * 0.25 + t * s * 0.72, 0.2), 0.03)); // eyes
            }
        }
    }
    f.apply_ops(&ops);
}

/// The poacher's bow, snapped under the left forefoot; the string still ties its halves together.
fn bow(cfg: &Cfg, ops: &mut Vec<Op>) {
    let r1 = cfg.pick(0.5, 0.6);
    let half = |pts: &[(f64, f64)], ops: &mut Vec<Op>| {
        let q = catmull(&pts.iter().map(|&(x, y)| above(x, y, 0.62)).collect::<Vec<_>>(), 25).0;
        let r: Vec<f64> = linspace(0.95, r1, q.len()).collect();
        // splinters at the break
        let d = (q[0] - q[2]).unit();
        for (side, up, len) in [(0.35, 0.3, 1.1), (-0.35, 0.15, 1.6), (0.0, -0.2, 0.8)] {
            let p = q[0] + d.cross(UP) * side + UP * up;
            ops.push(add(Cone(p, p + d * len, 0.45, cfg.r_feature(0.3)), 0.05));
        }
        // the wound grip and the horn nock
        for i in 1..5 {
            ops.push(add(Ring(q[i * 2], (q[i * 2 + 1] - q[i * 2]).unit(), 0.72, 0.36), 0.05));
        }
        ops.push(add(Sphere(q[24], r1 + 0.22), 0.15));
        ops.push(add(Tube::new(&q, &r, true), 0.1));
        q[24]
    };
    let a = half(&[(4.0, -7.2), (8.0, -9.0), (12.4, -8.6), (15.6, -5.6), (18.2, -4.6)], ops);
    let b = half(&[(3.0, -8.4), (2.7, -12.8), (0.6, -16.6), (-2.6, -18.6), (-4.0, -20.4)], ops);
    let string = [a, above(17.0, -9.0, 0.35), above(12.6, -13.6, 0.35), above(8.4, -13.0, 0.35), above(5.6, -16.8, 0.35), above(1.6, -20.4, 0.35), b];
    ops.push(add(Tube::new(&catmull(&string, 70).0, &[cfg.pick(0.42, 0.55); 70], true), 0.08));
}

/// Steel trap closed on the poacher's own boot, chained to a stake.
fn trap(cfg: &Cfg, ops: &mut Vec<Op>) {
    let c = above(-11.2, -11.4, 0.0);
    let x = v(-0.8, -0.6, 0.0); // along the hinges: the way the boot points
    let y = UP.cross(x);
    let l = Local::new(c, M3([y, -x, UP]), 1.0); // the boot looks along local -y
    // boot: sole, heel, foot, leg with creases, turned-down top, open
    ops.extend([
        add(l.cone([0.0, 0.5, 0.65], [0.0, -3.1, 0.6], 1.15, 1.2), 0.3),
        add(l.ell([0.0, -2.0, 1.0], [1.3, 2.3, 1.15]), 0.4),
        add(l.cone([0.0, 0.3, 1.0], [0.0, 0.5, 6.0], 1.45, 1.75), 0.5),
        sub(l.cone([0.0, 0.5, 5.2], [0.0, 0.55, 8.4], 1.0, 1.3), 0.08),
        add(Ring(l.p(0.0, 0.5, 6.0), l.dir(0.0, 0.05, 1.0), 1.55, 0.55), 0.12),
    ]);
    for (z, r) in [(2.0, 1.5), (4.3, 1.66)] {
        ops.push(sub(Ring(l.p(0.0, 0.4, z), l.dir(0.0, 0.35, 1.0), r + 0.12, 0.2), 0.1));
    }
    // the frame on the ground and the two jaws, their teeth in the leather
    let steel = cfg.pick(0.52, 0.6);
    ops.push(add(Ring(c + UP * 0.35, UP, 3.5, steel), 0.08));
    for s in [-1.0, 1.0] {
        let jaw = |t: f64| {
            let (up, off) = (3.4 * t.sin() * 0.87, 3.5 * t.sin() * 0.5);
            c + x * (3.5 * t.cos() - 0.4 * t.sin()) + y * (s * (off + 0.12)) + UP * (0.5 + up)
        };
        let q: Vec<V3> = linspace(0.0, PI, 17).map(jaw).collect();
        ops.push(add(Tube::new(&q, &[steel; 17], true), 0.08));
        for i in 0..cfg.choose(7, 5) {
            let t = PI * (0.2 + 0.6 * f64::from(i) / f64::from(cfg.choose(6, 4)));
            let p = jaw(t);
            ops.push(add(Cone(p, p - y * (s * 1.1) + UP * 0.35, 0.46, cfg.r_feature(0.3)), 0.06));
        }
        // the flat springs at both ends
        ops.push(add(Cuboid(c + x * (s * 4.4) + UP * 0.45, v(0.75, 1.3, cfg.fdm_min(0.4, 0.5)), 0.15, basis(UP, x)), 0.12));
    }
    // chain to the stake
    let line = catmull(&[c - x * 5.4 + UP * 0.45, above(-8.4, -6.0, 0.45), above(-11.6, -3.6, 0.45), above(-15.6, -4.6, 0.5)], 60).0;
    let total = arclen(&line)[line.len() - 1];
    let n = (total / 1.25).round() as usize;
    for i in 0..=n {
        let j = (i * 59 / n).min(58);
        let d = (line[j + 1] - line[j]).unit();
        // links lie flat and stand on edge in turn
        let axis = if i % 2 == 0 { UP } else { d.cross(UP) };
        ops.push(add(Ring(line[(i * 59 / n).min(59)], axis, 0.62, cfg.pick(0.34, 0.45)), 0.04));
    }
    let (top, foot) = (above(-16.2, -4.7, 3.0), above(-15.8, -4.6, -0.4));
    ops.push(add(Disc { a: foot, b: top, ra: 0.8, rb: 0.95, ease: 0.15 }, 0.08));
    ops.push(add(Ring(foot.lerp(top, 0.32), (top - foot).unit(), 0.95, cfg.pick(0.34, 0.45)), 0.05));
}

/// The poacher's hat with its feather, lost in the flight.
fn hat(cfg: &Cfg, ops: &mut Vec<Op>) {
    let l = Local::new(above(15.4, 6.6, 0.55), rot(5.0, -4.0, 35.0), 1.0);
    let wave = move |p: V3| {
        let q = l.local(p);
        0.22 * (2.0 * q[1].atan2(q[0]) + 0.6).sin() * (q[0].hypot(q[1]) / 3.6).min(1.0)
    };
    ops.push(add(Displace(l.ell([0.0, 0.0, 0.0], [3.7, 4.1, 0.62]), wave, 0.25), 0.1));
    ops.push(add(l.cone([0.0, 0.0, 0.2], [0.0, 0.2, 2.1], 2.15, 1.65), 0.25));
    ops.push(sub(l.ell([0.0, 0.0, 4.1], [0.55, 2.0, 0.9]), 0.4)); // the crease in the crown
    ops.push(add(Ring(l.p(0.0, 0.0, 0.85), l.dir(0.0, 0.0, 1.0), 1.95, 0.42), 0.06));
    ops.push(add(Leaf::new(l.p(2.0, -0.6, 0.9), l.dir(0.35, 1.0, 0.55), l.dir(1.0, 0.0, 0.3), 5.0, 0.95, cfg.pick(0.4, 0.55), 0.6), 0.12));
}

/// Mossy rock with mushrooms, ferns, grass and fallen leaves round what the poacher left behind.
fn forest_floor(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let mut rng = Rng::new(SEED);
    let mut ops: Vec<Op> = Vec::new();
    ops.push(add(Boulder::new(above(-14.6, 6.4, 0.0), v(4.6, 5.4, 4.2), H + 4.0, SEED + 80), 0.1));
    let moss = Noise3::new(0.9, SEED + 81);
    ops.push(add(Displace(Ellipsoid(above(-14.8, 7.6, 3.6), v(3.2, 3.0, 0.95), M3::ID), move |x: V3| 0.3 * moss.at(x), 0.32), 0.4));
    for (x, y, z, s) in [(-10.2, 2.2, 0.0, 2.0), (-9.4, 4.4, 0.0, 1.4), (-11.6, 0.6, 0.0, 1.3)] {
        ops.extend(mushroom(cfg, above(x, y, z), v(0.15, -0.1, 1.0), s));
    }
    bow(cfg, &mut ops);
    trap(cfg, &mut ops);
    hat(cfg, &mut ops);
    ops.extend(fern(cfg, [-9.0, 16.2], H, 7, 4.6, 0.3, &mut rng));
    ops.extend(fern(cfg, [12.4, 14.6], H, 6, 4.2, 0.9, &mut rng));
    for (x, y) in [(-19.6, 1.0), (-17.6, 13.0), (0.4, 20.8), (20.4, 0.8), (13.2, -17.2), (-9.4, -19.0), (-20.4, -8.6), (9.4, 3.4), (-5.6, 7.6)] {
        ops.extend(deer::grass(cfg, above(x, y, -0.3), &mut rng));
    }
    for (x, y) in [(7.8, -18.6), (10.2, -2.8), (-2.4, -13.4), (6.4, 18.8), (-6.0, 2.0), (18.4, -11.6), (1.6, 3.4), (-3.4, 12.6)] {
        let a = rng.uniform(0.0, 2.0 * PI);
        ops.push(add(Leaf::new(above(x, y, 0.12), v(a.cos(), a.sin(), 0.1).unit(), UP, rng.uniform(3.2, 4.2), rng.uniform(1.25, 1.55), cfg.pick(0.36, 0.5), 0.3), 0.1));
    }
    // nothing of this may stand over the rim
    let mut g = Field::new(f.lo, v(-f.lo[0], -f.lo[1], H + 8.0), f.h);
    g.apply_ops(&ops);
    g.within(r_top - 0.3);
    let ([_, fy, fz], [gx, gy, gz]) = (f.n, g.n);
    for x in 0..gx {
        for y in 0..gy {
            for z in 0..gz {
                let d = &mut f.d[(x * fy + y) * fz + z];
                *d = d.min(g.d[(x * gy + y) * gz + z]);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(above(-r_top - 0.5, -r_top - 0.5, -0.8), above(r_top + 0.5, r_top + 0.5, 63.0), cfg.vox(cfg.pick(0.145, 0.16)));
    body(cfg, &mut f);
    let withers = f.surface_point(beast(0.0, -2.6, 17.0), UP, 9.0).ok_or("no withers")?[2] - H;
    let perch = antlers(cfg, &mut f);
    nest(cfg, &mut f);
    // the hen comes home with a grub across her beak
    let to_nest = head_frame().p(0.0, 0.9, 3.0) - perch;
    let dir = v(to_nest[0], to_nest[1], 0.0).unit();
    f.apply_ops(&deer::wren(cfg, perch, dir));
    let (beak, across) = (perch + dir * 2.55 + UP * 2.8, dir.cross(UP));
    let r = cfg.r_feature(0.34);
    f.add(Tube::new(&[beak - across * 0.9 - UP * 0.45, beak, beak + across * 0.9 - UP * 0.3], &[r; 3], true), 0.06);
    // an arrow that did not get past the left antler: the head has come through behind
    let palm = Palm::new(1.0);
    let (p, d) = (palm.at(0.5, 0.35), v(0.34, -1.0, -0.1).unit());
    arrow(cfg, &mut f, p, d, 6.8);
    f.add(Cone(p - d * 0.4, p - d * 1.5, 0.4, 0.75), 0.05);
    f.add(Cone(p - d * 1.5, p - d * 3.0, 0.75, cfg.tip(0.2)), 0.05);
    forest_floor(cfg, &mut f, r_top);
    let mut built: Built = on_base(cfg, f, DIAM, Style::Earth, SEED)?.into();
    built.info.push(("top", withers));
    Ok(built)
}
