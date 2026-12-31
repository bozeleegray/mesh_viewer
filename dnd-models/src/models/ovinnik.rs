//! Ovinnik (#2801), Large, 50 mm base: the spirit of the threshing barn in Slavic folklore, a big shaggy black cat with burning eyes that
//! sets fire to the grain unless it is kept happy with blini. On New Year's Eve its touch told the future: a warm paw promised a good
//! year, a cold one a bad year.
//! Here a peasant has come to ask, eyes shut, fingers crossed, one hand held out behind the back. The cat has taken the bribe, and
//! touches the palm with an icicle. A pail with more of them stands ready. The tip of its tail has set a sheaf alight.
//! The cat sits right of the middle (x > 0) and faces -y; the peasant stands at its right side with the back toward it.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::fire_kin::lick;
use crate::kits::folk::{curve, Mouth};
use crate::kits::legends::{eye, floor, fur, hide, on, person, soil, TOP as H, WIDE};
use crate::kits::lumberwoods::{cat_head, paw, sitter};
use crate::kits::place::Local;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::person::open_hand;
use crate::kits::sculpt::{self, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2801;
/// Height of the cat's ears in the frame of the head.
const EAR: f64 = 1.8;
/// Tip and upper end of the icicle; the tip lies on the peasant's palm.
const ICE: [V3; 2] = [on(-5.6, -4.4, 10.7), on(-4.4, -3.4, 19.0)];
/// Middle of the peasant's palm, and of the hand with the crossed fingers.
const PALM: V3 = on(-5.8, -4.5, 10.4);
const WISH: V3 = on(-17.0, -8.6, 13.4);
/// Plate with the blini, and the level of the topmost one.
const PLATE: V3 = on(8.6, -9.2, 0.0);
const STACK: f64 = 5.3;
const PAIL: V3 = on(-1.6, -12.6, 0.0);
/// Sheaves: foot, top of the core, the first one burns.
const SHEAVES: [[V3; 2]; 3] = [
    [on(15.4, 9.0, 0.0), on(15.0, 9.4, 12.5)],
    [on(-5.6, 16.0, 0.0), on(-5.0, 15.6, 13.5)],
    [on(-13.4, 10.6, 0.0), on(-12.2, 11.0, 11.5)],
];

fn seat() -> Local {
    Local::new(on(5.0, 3.6, 0.3), rot(0.0, 0.0, -14.0), 1.9)
}

fn head_frame() -> Local {
    Local::new(seat().p(-0.1, -1.0, 9.6), rot(6.0, 7.0, -20.0), 2.1)
}

/// Joints of a foreleg: shoulder, elbow, wrist. The right one holds the icicle, the left one lies on the blini.
fn foreleg(left: bool) -> [V3; 3] {
    if left {
        [seat().p(1.6, -1.1, 6.0), on(11.0, -2.6, 8.4), PLATE + v(0.3, 2.0, STACK + 1.5)]
    } else {
        [seat().p(-1.6, -1.1, 6.0), on(-3.6, 1.0, 11.6), ice(0.72) + v(1.9, 1.1, 0.0)]
    }
}

/// Point on the axis of the icicle, 0 at its tip.
fn ice(t: f64) -> V3 {
    ICE[0].lerp(ICE[1], t)
}

/// The tail: out behind the cat, round and up to the burning sheaf.
fn tail() -> [V3; 6] {
    [seat().p(0.4, 2.4, 1.2), on(8.4, 12.4, 1.9), on(10.6, 15.6, 4.6), on(12.4, 15.6, 9.0), on(13.6, 13.6, 13.2), on(14.4, 11.4, 15.2)]
}

fn peasant_pose() -> Pose {
    Pose {
        scale: 0.6,
        pelvis: on(-13.0, -7.6, 8.7),
        pelvis_rot: v(-2.0, 0.0, -24.0),
        chest_rot: v(4.0, 0.0, 8.0),
        head_rot: v(-2.0, -6.0, 4.0),
        head_scale: 1.5,
        arm_mul: 1.12,
        ankle: Sides(on(-14.9, -7.4, 1.1), on(-11.5, -8.8, 1.1)),
        hand: Sides(WISH, PALM - UP * 0.2),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(-0.1, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.7, 0.5, -0.8), v(0.2, 0.3, -1.0)),
        toe: Sides(v(-0.75, -1.0, 0.0), v(-0.1, -1.0, 0.0)),
        ..Pose::default()
    }
}

fn face_frame(j: &Joints) -> Local {
    Local::new(j.head, j.rh, j.hs)
}

/// Eyes squeezed shut, teeth clenched, fur hat and scarf, the fingers of the right hand crossed.
fn peasant(o: &mut Vec<Op>, cfg: &Cfg) {
    let (j, body) = person(cfg, &peasant_pose(), Mouth::Grit, (0.0, 0.0), true);
    o.extend(body);
    let l = face_frame(&j);
    let line = cfg.pick(0.13, 0.2);
    for s in [-1.0, 1.0] {
        // lid over the eye with the crease where it is pressed shut, brow pulled down to it
        o.push(add(l.ell([0.72 * s, -1.8, 0.05], [0.52, 0.42, 0.45]), 0.06));
        o.push(sub(l.vine(&[[0.3 * s, -2.2, -0.12], [0.72 * s, -2.26, -0.02], [1.16 * s, -2.0, 0.1]], &[line]), 0.03));
        let b = cfg.pick(0.27, 0.4);
        o.push(add(l.vine(&[[0.22 * s, -2.12, 0.42], [0.75 * s, -2.12, 0.68], [1.4 * s, -1.6, 0.72]], &[b, 1.1 * b, 0.9 * b]), 0.08));
        // flaps of the hat, tied up at the sides
        o.push(add(hide(l.ell([1.95 * s, 0.25, 0.55], [0.6, 1.1, 1.45]), 0.5, 0.1, SEED + 1), 0.12));
    }
    o.push(add(l.ell([0.0, 0.25, 1.5], [2.0, 2.15, 1.75]), 0.1));
    let ring: Vec<V3> = linspace(0.0, TAU, 17).map(|a| l.p(2.05 * a.sin(), 0.2 - 2.15 * a.cos(), 1.35 + 0.12 * a.cos())).collect();
    o.push(add(hide(curve(&ring, &[0.62 * l.s]), 0.5, 0.12, SEED + 2), 0.08));
    // scarf, one end blown over the shoulder
    let c = Local::new(j.neck, j.rc, j.s);
    let ring: Vec<V3> = linspace(0.0, TAU, 13).map(|a| c.p(1.75 * a.sin(), -0.1 - 1.7 * a.cos(), 0.1 - 0.35 * a.cos())).collect();
    o.push(add(curve(&ring, &[0.85 * c.s]), 0.08));
    o.push(add(c.vine(&[[-0.8, -1.7, -0.2], [-1.2, -2.5, -1.6], [-1.3, -2.75, -3.6]], &[0.8, 0.95, 1.05]), 0.1));

    o.extend(open_hand(cfg, PALM, PALM - j.elbow[1.0], UP, 1.05, 0.25, 0.35, true));
    // crossed fingers
    let w = j.hand[-1.0];
    let up = (w - j.elbow[-1.0]).unit().lerp(UP, 0.7).unit();
    let side = v(0.85, -0.45, 0.0).perp(up).unit();
    let front = v(-0.45, -0.85, 0.0).perp(up).unit();
    let r = cfg.pick(0.36, 0.48);
    o.push(add(Ellipsoid(w, v(0.85, 0.75, 0.9), basis(up, front)), 0.15));
    o.push(add(Cone(w + side * 0.45 + up * 0.3, w - side * 0.5 + up * 2.5, r, 0.9 * r), 0.06));
    o.push(add(Cone(w - side * 0.45 + up * 0.3 + front * 0.35, w + side * 0.5 + up * 2.5 + front * 0.45, r, 0.9 * r), 0.03));
}

/// Body, coat, forelegs and tail of the cat.
fn cat(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = seat();
    let mut body = sitter(&l);
    let head = head_frame();
    body.push(add(Cone(l.p(0.0, -0.6, 6.8), head.p(0.0, 0.6, -0.3), 3.6, 3.2), 1.2));
    let tail = tail();
    for left in [false, true] {
        body.push(add(curve(&foreleg(left), &[2.4, 1.8, 1.5]), 0.8));
    }
    body.push(add(curve(&tail, &[1.8, 1.9, 1.9, 1.8, 1.6, 1.1]), 0.8));
    let legs = [foreleg(false), foreleg(true)];
    let limbs = [
        (l.p(0.0, 0.4, 0.8), l.p(0.0, -0.7, 8.6)),
        (l.p(2.0, -2.0, 1.9), l.p(2.1, 1.4, 1.9)),
        (l.p(-2.0, -2.0, 1.9), l.p(-2.1, 1.4, 1.9)),
        (legs[0][0], legs[0][1]),
        (legs[0][1], legs[0][2]),
        (legs[1][0], legs[1][1]),
        (legs[1][1], legs[1][2]),
        (tail[1], tail[2]),
        (tail[2], tail[3]),
        (tail[3], tail[4]),
    ];
    // none on the ground, over the face, on the icicle or on the blini
    let keep = move |p: V3| {
        let q = head.local(p);
        p[2] > H + 1.6 && !(q[1] < -0.4 && q.len() < 3.2) && (p - ice(0.7)).len() > 2.8 && (p - PLATE - UP * STACK).len() > 3.6
    };
    let coat = fur(cfg, &body, &limbs, 1.75, (0.5, 2.3), SEED + 3, keep);
    o.extend(body);
    o.extend(coat);
    for s in [-1.0, 1.0] {
        let c = l.p(2.6 * s, -2.7, 0.0).with_z(H + 1.35);
        let fwd = l.dir(0.25 * s, -1.0, 0.0);
        paw(cfg, o, c, fwd, 1.9, 0.9);
        o.push(add(Cone(c + UP * 0.2, l.p(2.2 * s, -1.4, 1.3), 1.5, 2.0), 0.6));
    }
    // the paw on the blini
    paw(cfg, o, PLATE + v(0.0, 0.1, STACK + 0.75), v(-0.15, -1.0, 0.0), 1.75, 0.8);
}

/// The icicle and the paw closed round it, claws out.
fn trick(o: &mut Vec<Op>, cfg: &Cfg) {
    let line: Vec<V3> = [0.0, 0.3, 0.6, 0.85, 1.0].map(ice).to_vec();
    o.push(add(hide(curve(&line, &[cfg.pick(0.42, 0.55), 0.75, 1.05, 1.25, 1.0]), 1.1, 0.14, SEED + 4), 0.05));
    let wrist = foreleg(false)[2];
    o.push(add(Ellipsoid(wrist, v(1.7, 1.6, 1.8), M3::ID), 0.3));
    let d = (ICE[1] - ICE[0]).unit();
    let out = (wrist - ice(0.72)).perp(d).unit();
    let side = d.cross(out);
    let r = cfg.pick(0.6, 0.66);
    for z in cfg.choose(vec![-1.5, -0.5, 0.5, 1.5], vec![-1.3, 0.0, 1.3]) {
        let q = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            ice(0.72) + d * z + (out * c - side * s) * 1.6
        };
        o.push(add(vine(&[wrist + d * (0.8 * z), q(45.0), q(100.0), q(150.0)], &[0.8, r, r, 0.9 * r]), 0.12));
        let e = q(150.0);
        o.push(add(Cone(e, e + (q(178.0) - e).unit() * 1.1, 0.42, cfg.pick(0.2, 0.42)), 0.05));
    }
}

/// Burning eyes under heavy lids, and a blin that hangs out of its mouth.
fn face(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    o.extend(cat_head(cfg, &l, EAR));
    for s in [-1.0, 1.0] {
        let look = [-0.35, -1.0, -0.3];
        o.extend(eye(cfg, &l, [0.86 * s, -1.42, 0.25], 0.66, look, [0.2, 0.62]));
        o.push(add(l.ell_r([0.9 * s, -1.42, 0.8], [0.82, 0.78, 0.26], rot(0.0, -16.0 * s, 0.0)), 0.05));
        // the fire in them licks out at the outer corners
        for (i, (x, z)) in [(1.45, 0.5), (1.62, 0.1)].into_iter().enumerate() {
            o.push(lick(cfg, l.p(x * s, -1.15, z), l.dir(0.9 * s, -0.25, 0.75 - 0.5 * i as f64), 2.7 - 0.6 * i as f64, 0.52));
        }
        for z in cfg.choose(vec![-0.35, -0.95], vec![-0.65]) {
            o.push(add(l.vine(&[[0.7 * s, -1.9, -0.75], [1.7 * s, -2.2, z + 0.05], [2.7 * s, -2.0, z - 0.25]], &[0.16, 0.14, cfg.pick(0.1, 0.2)]), 0.04));
        }
        // ragged fur beside the ears and on the cheeks
        for (a, b) in [([1.9, 0.2, 0.3], [3.0, 0.7, -0.1]), ([1.7, 0.1, -1.0], [2.6, 0.2, -2.1]), ([0.35, 0.1, 1.6], [0.5, 0.1, 2.6])] {
            o.push(add(l.cone([a[0] * s, a[1], a[2]], [b[0] * s, b[1], b[2]], 0.5, cfg.pick(0.12, 0.22)), 0.12));
        }
    }
    // the blin, folded over the lower lip, with a bite out of its edge
    let t = cfg.pick(0.2, 0.27);
    o.push(add(l.ell_r([0.2, -2.3, -2.05], [1.3, t, 1.2], rot(-8.0, 6.0, 0.0)), 0.06));
    o.push(add(l.ell_r([-0.25, -2.55, -1.75], [0.95, t, 0.95], rot(-4.0, -12.0, 0.0)), 0.04));
    for (x, z) in [(1.15, -2.75), (0.75, -3.15)] {
        o.push(sub(l.sphere([x, -2.4, z], 0.42), 0.03));
    }
}

/// Plate with the blini that were meant to buy a good year.
fn blini(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(PLATE, M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 1.0], 2.4, 3.9, 0.2), 0.05));
    let mut g = Rng::new(SEED + 5);
    let n = cfg.choose(6, 4);
    let step = (STACK - 0.9) / n as f64;
    for i in 0..n {
        let (x, y, r) = (g.uniform(-0.3, 0.3), g.uniform(-0.25, 0.25), g.uniform(2.75, 3.15));
        let z = 0.9 + step * i as f64;
        // the edges are round, so that a gap shows between two of them
        o.push(add(hide(l.disc([x, y, z - 0.05], [x, y, z + step], r, r, 0.38 * step), 1.4, 0.09, SEED + 6 + i as u64), 0.0));
    }
}

/// Pail of staves full of snow, with the icicles for the next customers.
fn pail(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(PAIL, M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 4.0], 2.0, 2.5, 0.12), 0.05));
    for i in 0..12 {
        let (s, c) = (TAU * f64::from(i) / 12.0).sin_cos();
        o.push(sub(l.cone([2.03 * c, 2.03 * s, 0.5], [2.52 * c, 2.52 * s, 4.3], cfg.pick(0.13, 0.2), cfg.pick(0.13, 0.2)), 0.03));
    }
    for (z, r) in [(1.2, 2.15), (3.2, 2.4)] {
        o.push(add(Ring(l.p(0.0, 0.0, z), UP, r, cfg.pick(0.32, 0.45)), 0.05));
    }
    o.push(add(hide(l.ell([0.0, 0.0, 3.8], [2.1, 2.1, 0.9]), 0.8, 0.12, SEED + 14), 0.05));
    for (x, y, d, len) in [(-0.8, 0.1, v(-0.3, 0.05, 1.0), 3.2), (0.7, 0.5, v(0.25, 0.15, 1.0), 3.7), (0.1, -0.9, v(0.05, -0.3, 1.0), 2.3)] {
        let (a, d) = (l.p(x, y, 3.9), d.unit());
        o.push(add(hide(Cone(a, a + d * len, 0.78, cfg.pick(0.24, 0.45)), 0.8, 0.08, SEED + 15), 0.06));
    }
}

/// Sheaf: a core, stalks round it that spread at both ends, heavy ears, a band of twisted straw.
fn sheaf(o: &mut Vec<Op>, cfg: &Cfg, [a, b]: [V3; 2], g: &mut Rng) {
    let up = (b - a).unit();
    let M3([x, y, _]) = basis(up, v(0.0, -1.0, 0.0));
    let waist = a.lerp(b, 0.5);
    o.push(add(vine(&[a - UP * 0.3, a.lerp(b, 0.25), waist, a.lerp(b, 0.78), b], &[2.4, 1.9, 1.45, 1.9, 2.0]), 0.1));
    let n = cfg.choose(17, 10);
    let r = cfg.pick(0.4, 0.55);
    for i in 0..n {
        let (s, c) = (TAU * (i as f64 + g.uniform(-0.2, 0.2)) / n as f64).sin_cos();
        let out = x * c + y * s;
        let end = b + out * g.uniform(2.3, 2.9) + up * g.uniform(-0.8, 0.5);
        let foot = (a + out * g.uniform(2.4, 2.8)).with_z(a[2] - 0.2);
        o.push(add(vine(&[foot, a.lerp(b, 0.25) + out * 1.9, waist + out * 1.4, a.lerp(b, 0.75) + out * 1.8, end], &[r]), 0.08));
        // the ear bends over
        let d = (up + out * 0.75).unit();
        o.push(add(Ellipsoid(end + d * 0.8, v(0.62, 0.62, 1.4), basis(d, out)), 0.08));
    }
    for i in 0..cfg.choose(7, 4) {
        let (s, c) = (2.4 * i as f64).sin_cos();
        let q = b + (x * c + y * s) * (0.55 * i as f64).min(1.7) + up * (1.6 + g.uniform(-0.2, 0.4));
        o.push(add(Ellipsoid(q, v(0.65, 0.65, 1.4), basis(up, x)), 0.08));
    }
    for z in [-0.35, 0.35] {
        o.push(add(Ring(waist + up * z, up, 1.75, cfg.pick(0.42, 0.52)), 0.06));
    }
}

/// The tip of the tail burns, and the sheaf with it.
fn fire(o: &mut Vec<Op>, cfg: &Cfg) {
    let t = tail()[5];
    let up = |x: f64, y: f64| v(x, y, 1.0);
    for (dx, dy, dz, d, len, r) in [
        (0.0, 0.0, 0.3, up(0.1, -0.1), 4.4, 1.15),
        (-0.7, -0.3, 0.0, up(-0.45, -0.2), 3.2, 0.85),
        (0.9, -0.3, -0.2, up(0.45, -0.25), 3.3, 0.85),
        (0.1, 0.8, 0.0, up(0.1, 0.4), 3.0, 0.85),
    ] {
        o.push(lick(cfg, t + v(dx, dy, dz), d, len, r));
    }
    let b = SHEAVES[0][1];
    for (dx, dy, d, len, r) in [
        (-1.7, -1.7, up(-0.3, -0.35), 3.6, 0.9),
        (1.5, -1.6, up(0.3, -0.3), 3.9, 0.95),
        (1.8, 0.6, up(0.35, 0.1), 3.1, 0.85),
        (0.0, -2.1, up(0.0, -0.4), 2.9, 0.8),
    ] {
        o.push(lick(cfg, b + v(dx, dy, 0.6), d, len, r));
    }
}

/// Flail on the threshing floor, loose straw and grain.
fn threshing_floor(o: &mut Vec<Op>, cfg: &Cfg) {
    let r = cfg.r_haft(0.55);
    let (a, b) = (on(20.6, -3.6, 0.95), on(14.6, -13.8, 0.95));
    o.push(add(Cone(a, b, r, r), 0.06));
    o.push(add(vine(&[b, on(13.9, -15.4, 1.3), on(12.4, -16.4, 0.95)], &[cfg.pick(0.42, 0.52)]), 0.08));
    o.push(add(Cone(on(12.6, -16.3, 1.05), on(5.6, -18.8, 1.05), 0.8, 0.95), 0.06));
    let mut g = Rng::new(SEED + 20);
    let w = cfg.pick(0.36, 0.5);
    for _ in 0..cfg.choose(34, 20) {
        let (d, turn) = (22.0 * g.uniform(0.15, 1.0).sqrt(), g.uniform(0.0, TAU));
        let (q, s) = (on(d * turn.cos(), d * turn.sin(), 0.5), g.uniform(0.0, TAU));
        let e = v(s.cos(), s.sin(), 0.0) * g.uniform(1.2, 2.3);
        if (q + e).with_z(0.0).len() < 22.4 && (q - e).with_z(0.0).len() < 22.4 {
            o.push(add(curve(&[q - e, q + v(-0.2 * e[1], 0.2 * e[0], 0.06), q + e], &[w]), 0.05));
        }
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    // what is cut out of the pail and the faces must not cut what comes near them later
    let mut o = vec![floor(WIDE, soil(cfg, SEED))];
    threshing_floor(&mut o, cfg);
    let mut g = Rng::new(SEED + 30);
    for s in SHEAVES {
        sheaf(&mut o, cfg, s, &mut g);
    }
    pail(&mut o, cfg);
    blini(&mut o, cfg);
    peasant(&mut o, cfg);
    cat(&mut o, cfg);
    fire(&mut o, cfg);
    face(&mut o, cfg);
    trick(&mut o, cfg);
    o
}

/// Tip of the higher ear over the base top.
fn ear_top(cfg: &Cfg) -> f64 {
    let l = head_frame();
    [-1.6, 1.6].map(|x| l.p(x, 0.2, 1.1 + EAR)[2]).into_iter().fold(0.0, f64::max) - H + cfg.pick(0.3, 0.45) * l.s
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", ear_top(cfg))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdf::Prim;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    fn boxed(o: Vec<Op>) -> Vec<(Op, V3, V3)> {
        o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect()
    }

    /// Distance to the parts, added and cut in order without the blends. Far from the box of a part, the distance to the box will do.
    fn distance(o: &[(Op, V3, V3)], p: V3) -> f64 {
        o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
            let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
            let near = if far > 1.5 { far } else { a.prim.at(p) };
            if a.cut { d.max(-near) } else { d.min(near) }
        })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    #[test]
    fn limbs_are_within_reach() {
        let j = peasant_pose().solve();
        for (name, a, b) in [
            ("palm", j.hand[1.0], PALM - UP * 0.2),
            ("crossed fingers", j.hand[-1.0], WISH),
            ("right foot", j.ankle[-1.0], peasant_pose().ankle[-1.0]),
            ("left foot", j.ankle[1.0], peasant_pose().ankle[1.0]),
        ] {
            assert!((a - b).len() < 0.05, "{name} is {:.2} mm short", (a - b).len());
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let front = v(0.0, -1.0, 0.0);
        let (l, j) = (head_frame(), peasant_pose().solve());
        let k = face_frame(&j);
        let points = [
            ("cat's right eye", l.p(-0.95, -2.2, 0.1)),
            ("cat's left eye", l.p(0.75, -2.2, 0.1)),
            ("blin in the mouth", l.p(0.1, -2.95, -2.1)),
            ("icicle", ice(0.3) + front * 1.1),
            ("paw round the icicle", ice(0.72) + front * 2.6),
            ("palm", PALM + front * 1.4 + UP * 0.6),
            ("peasant's right eye", k.p(-0.72, -2.45, 0.0)),
            ("peasant's left eye", k.p(0.72, -2.45, 0.0)),
            ("teeth", k.p(0.0, -2.4, -1.25)),
            ("crossed fingers", j.hand[-1.0] + UP * 1.6 + front * 1.5),
            ("blini", PLATE + front * 3.5 + UP * 3.0),
            ("icicles in the pail", PAIL + v(0.1, -2.1, 5.7)),
            ("flame", tail()[5] + v(0.2, -1.6, 3.0)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 45.0, 260).map(|t| (t, distance(&o, *q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    #[test]
    fn cat_and_peasant_meet_only_at_the_icicle() {
        for cfg in both() {
            let (mut a, mut b) = (vec![], vec![]);
            peasant(&mut a, &cfg);
            cat(&mut b, &cfg);
            face(&mut b, &cfg);
            let (a, b) = (boxed(a), boxed(b));
            let mut least = (f64::INFINITY, V3::default());
            for x in linspace(-14.0, 2.0, 37) {
                for y in linspace(-12.0, 4.0, 37) {
                    for z in linspace(H + 1.5, H + 24.0, 52) {
                        let p = v(x, y, z);
                        let d = distance(&a, p).max(0.0) + distance(&b, p).max(0.0);
                        if d < least.0 {
                            least = (d, p);
                        }
                    }
                }
            }
            assert!(least.0 > 0.8, "fdm {}: {:.2} mm at {:?}", cfg.fdm, least.0, least.1 - UP * H);
            let mut t = vec![];
            trick(&mut t, &cfg);
            let tip = distance(&a, ICE[0]);
            assert!(tip < 0.2, "fdm {}: the icicle ends {tip:.2} mm over the palm", cfg.fdm);
        }
    }

    #[test]
    fn height_and_outline() {
        let mut wrong = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            let top = ear_top(&cfg);
            // the height in the Python file
            if (top - 25.8).abs() > 0.3 {
                wrong.push(format!("fdm {}: the ear ends at {top:.2}", cfg.fdm));
            }
            for x in linspace(-24.0, 24.0, 65) {
                for y in linspace(-24.0, 24.0, 65) {
                    if distance(&o, on(x, y, top + 0.2)) < 0.0 {
                        wrong.push(format!("fdm {}: higher than the ear at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, 360.0, 361) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 26.0, 90) {
                    if distance(&o, on(24.6 * k, 24.6 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
