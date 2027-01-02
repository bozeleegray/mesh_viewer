//! Lou Carcolh (#2860), Large, 50 mm base: the serpent with a snail's shell of Gascon folklore, which lives in a cave under Hastingues
//! and drags in whoever comes near with its long, hairy tentacles.
//! Here a cook has come to the cave for escargots. The Carcolh has put the cook into the cook's own buttered pan, has tied on a
//! napkin, and holds the snail fork and a sprig of parsley. The small snails creep out of the pail and away.
//! The shell stands at the right back; the neck rises at the left and bends over the cook, who stands in front.
use crate::geom::{linspace, rot, tangents, v, UP, V3};
use crate::kits::folk::Mouth;
use crate::kits::legends::{eye, floor, hide, on, person, soil, TOP as H, WIDE};
use crate::kits::place::{facing, Local};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, boulder, ramp, spline, vine};
use crate::kits::snail;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2860;
/// Under the shell, whose kit frame is scaled by `SHELL`.
const COIL: V3 = v(7.0, 6.0, 0.4);
const SHELL: f64 = 1.3;
/// From the mouth of the shell along the ground and up into the head.
const NECK: [V3; 7] = [v(3.0, 6.0, 3.5), v(-4.0, 6.2, 3.7), v(-11.0, 7.0, 4.4), v(-14.5, 6.0, 9.0), v(-13.0, 4.0, 15.0), v(-10.5, 1.5, 20.0), v(-9.2, -0.4, 23.6)];
const NECK_R: [f64; 7] = [3.9, 3.9, 3.7, 3.3, 3.0, 2.7, 2.4];
/// The tail, out from under the shell and round to the front.
const TAIL: [V3; 6] = [v(10.0, 9.0, 1.9), v(17.4, 8.6, 1.8), v(20.4, 3.0, 1.6), v(19.4, -3.0, 1.4), v(15.6, -6.6, 1.1), v(11.6, -6.0, 1.0)];
const HEAD: V3 = v(-9.0, -1.6, 24.8);
/// Where the head looks: down at the cook.
const LOOK: V3 = v(0.45, -0.85, -0.3);
/// Middle and radius of the pan.
const PAN: V3 = v(3.0, -13.5, 0.3);
const PAN_R: f64 = 5.6;
/// Lower end and tip of the handle of the fork.
const FORK: [V3; 2] = [v(-17.0, -9.0, 9.5), v(-18.0, -9.4, 19.0)];
/// Top of the eyes of the Carcolh over the base top.
const HIGHEST: f64 = 32.6;

fn head() -> Local {
    Local::new(HEAD + UP * H, facing(LOOK, UP), 1.0)
}

fn cook() -> Pose {
    let p = |x: f64, y: f64, z: f64| on(PAN[0] + x, PAN[1] + y, z);
    Pose {
        scale: 0.62,
        pelvis: p(0.0, 0.3, 9.9),
        chest_rot: v(-4.0, 0.0, 0.0),
        head_rot: v(-6.0, 0.0, -6.0),
        head_scale: 1.5,
        leg_mul: 0.95,
        arm_mul: 1.1,
        ankle: Sides(p(-1.5, 0.3, 2.2), p(1.5, 0.3, 2.2)),
        hand: Sides(p(-5.3, -0.9, 18.2), p(5.3, -0.9, 18.2)),
        knee_pole: Sides(v(0.5, -1.0, 0.0), v(-0.5, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.1, -0.5), v(1.0, 0.1, -0.5)),
        ..Pose::default()
    }
}

/// Shell, body and tail.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let neck = NECK.map(|q| q + UP * H);
    let tail = TAIL.map(|q| q + UP * H);
    o.push(add(hide(vine(&neck, &NECK_R), 1.6, cfg.pick(0.22, 0.12), SEED), 0.2));
    o.push(add(hide(vine(&tail, &[2.3, 2.2, 1.9, 1.5, 1.1, cfg.pick(0.5, 0.7)]), 1.4, cfg.pick(0.18, 0.1), SEED + 1), 0.6));
    // the soft foot, on which the shell lies
    o.push(add(hide(Local::new(on(COIL[0], COIL[1], 0.8), rot(0.0, 0.0, 0.0), 1.0).ell([0.0, 0.0, 0.0], [12.0, 5.4, 2.4]), 1.6, 0.2, SEED + 2), 0.8));
    // plates across the throat, each from side to side
    let line = spline(&neck, 6);
    let (radii, dirs) = (ramp(&NECK_R, line.len()), tangents(&line));
    let r = cfg.pick(0.34, 0.46);
    for i in (17..line.len() - 3).step_by(cfg.choose(1, 2)) {
        let front = v(0.2, -1.0, -0.35).perp(dirs[i]).unit();
        let side = dirs[i].cross(front);
        let arc: Vec<V3> = linspace(-50.0, 50.0, 7).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); line[i] + (front * c + side * s) * (radii[i] - 0.05) }).collect();
        o.push(add(vine(&arc, &[0.7 * r, r, 0.7 * r]), 0.08));
    }
    o.push(add(snail::shell(cfg, &Local::new(on(COIL[0], COIL[1], COIL[2]), rot(0.0, 0.0, 0.0), SHELL)), 0.2));
}

/// Head of a serpent with the eyes of a snail, in good spirits.
fn face(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head();
    o.push(add(l.ell([0.0, 0.3, 0.0], [3.0, 3.2, 2.4]), 1.0));
    o.push(add(l.ell([0.0, -3.0, -0.3], [2.4, 2.9, 1.5]), 0.9));
    o.push(add(l.ell([0.0, -2.4, -1.7], [2.2, 2.9, 1.0]), 0.3));
    // a wide smile, its corners up in the cheeks
    let smile = [[-2.9, -0.9, -0.1], [-2.45, -2.6, -1.1], [-1.5, -5.0, -1.35], [0.0, -5.75, -1.35], [1.5, -5.0, -1.35], [2.45, -2.6, -1.1], [2.9, -0.9, -0.1]];
    o.push(sub(l.vine(&smile, &[cfg.pick(0.3, 0.38)]), 0.06));
    // the tongue licks the upper lip at the cook's side
    o.push(add(l.vine(&[[0.7, -4.2, -1.3], [1.2, -5.5, -1.3], [1.7, -5.7, -0.7], [1.8, -5.2, 0.1]], &[0.6, 0.62, 0.6, 0.5]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([0.75 * s, -5.45, 0.25], [0.28, 0.4, 0.26]), 0.06));
        o.push(add(l.sphere([2.3 * s, -0.9, -0.5], 1.05), 0.6));
        // stalks; both eyes look down at the cook
        let stalk = [[1.3 * s, 0.0, 1.6], [1.8 * s, 0.1, 3.8], [2.1 * s, -0.5, 5.6]];
        o.push(add(l.vine(&stalk, &[1.0, 0.72, 0.72]), 0.4));
        for z in cfg.choose(vec![3.0, 3.8, 4.6], vec![3.4, 4.4]) {
            o.push(add(Ring(l.p((1.25 + 0.15 * z) * s, 0.0, z), l.dir(0.2 * s, -0.1, 1.0), 0.72, cfg.pick(0.24, 0.34)), 0.1));
        }
        let q = [2.15 * s, -0.8, 6.4];
        o.extend(eye(cfg, &l, q, 1.35, [0.35 - 0.3 * s, -0.8, -0.45], [0.42, 0.5]));
        // lid
        o.push(add(l.ell([q[0], q[1] + 0.3, q[2] + 0.35], [1.42, 1.3, 1.2]), 0.05));
    }
    // short feelers at the jaw, curled like a moustache
    let thin = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        let p = [[2.0 * s, -3.4, -1.3], [3.3 * s, -4.2, -2.3], [4.5 * s, -4.3, -1.9], [4.7 * s, -4.2, -0.8], [3.9 * s, -4.3, -0.6]];
        o.push(add(l.vine(&p, &[0.8, 0.62, 0.5, thin, thin]), 0.3));
    }
}

/// A tentacle with hair all round; `bare`: the part of its length at the end without hair.
fn tentacle(o: &mut Vec<Op>, cfg: &Cfg, line: &[V3], radii: &[f64], bare: f64, seed: u64) {
    o.push(add(vine(line, radii), 0.5));
    let p = spline(line, 6);
    let (r, d) = (ramp(radii, p.len()), tangents(&p));
    let mut g = Rng::new(seed);
    let last = ((1.0 - bare) * p.len() as f64) as usize;
    for i in (3..last).step_by(cfg.choose(1, 2)) {
        for k in 0..cfg.choose(4, 3) {
            let a = TAU * f64::from(k) / f64::from(cfg.choose(4, 3)) + 1.1 * i as f64 + g.uniform(-0.3, 0.3);
            let side = v(0.3, 0.2, 1.0).perp(d[i]).unit();
            let out = side * a.cos() + d[i].cross(side) * a.sin();
            let root = p[i].lerp(p[i + 1], g.uniform(0.0, 0.9)) + out * (0.75 * r[i]);
            let tip = root + (out + d[i] * 0.8 - UP * 0.25).unit() * g.uniform(1.1, 1.6);
            o.push(add(Cone(root, tip, cfg.pick(0.3, 0.46), cfg.pick(0.12, 0.3)), 0.08));
        }
    }
}

/// Three tentacles: round the cook, round the fork, round the parsley.
fn arms(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head();
    let from = |x: f64, y: f64, z: f64| l.p(x, y, z);
    let waist = cook().solve();
    let mut line = vec![from(2.0, -0.6, -0.9), on(-4.4, -3.4, 21.0), on(-2.4, -6.6, 16.6)];
    for t in linspace(0.0, 1.0, 14) {
        let (s, c) = (-130.0 + 560.0 * t).to_radians().sin_cos();
        line.push(on(PAN[0] + 2.55 * s, waist.pelvis[1] - 0.05 - 2.15 * c, 13.2 - 2.9 * t));
    }
    line.push(on(PAN[0] + 4.4, waist.pelvis[1] - 1.5, 10.6));
    line.push(on(PAN[0] + 5.3, waist.pelvis[1] - 1.9, 11.8));
    tentacle(o, cfg, &line, &[1.2, 1.1, 1.0, 0.95, 0.9, 0.85, 0.8, cfg.pick(0.5, 0.6)], 0.72, SEED + 10);

    let (a, b) = (FORK[0] + UP * H, FORK[1] + UP * H);
    let mut line = vec![from(-2.0, -0.6, -0.9), on(-15.6, -2.6, 22.4), on(-19.6, -2.0, 18.2), on(-20.3, -4.2, 13.6)];
    for t in linspace(0.0, 1.0, 12) {
        let (s, c) = (-165.0 + 480.0 * t).to_radians().sin_cos();
        line.push(a.lerp(b, 0.3 + 0.3 * t) + v(1.05 * s, -1.05 * c, 0.0));
    }
    tentacle(o, cfg, &line, &[1.2, 1.1, 1.0, 0.9, 0.8, 0.75, cfg.pick(0.55, 0.6)], 0.68, SEED + 11);

    let stem = sprig();
    let mut line = vec![from(2.1, 0.6, 0.6), on(-3.6, -1.6, 27.4), on(1.4, -3.2, 28.6), on(6.6, -5.6, 27.6)];
    for t in linspace(0.0, 1.0, 9) {
        let (s, c) = (-150.0 + 400.0 * t).to_radians().sin_cos();
        line.push(stem + v(0.95 * s, -0.95 * c, 0.6 - 1.7 * t));
    }
    tentacle(o, cfg, &line, &[1.2, 1.05, 0.95, 0.85, 0.75, cfg.pick(0.5, 0.6)], 0.66, SEED + 12);
}

/// Where the sprig of parsley is held.
fn sprig() -> V3 {
    on(9.4, -7.6, 25.6)
}

/// Parsley, its leaves down over the cook, and the fork for snails with two tines.
fn cutlery(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = sprig();
    let r = cfg.pick(0.36, 0.5);
    o.push(add(Cone(c + UP * 1.6, c - UP * 3.0, r, r), 0.06));
    for (i, d) in [v(0.0, -0.3, -1.0), v(1.0, -0.3, -0.6), v(-1.0, -0.3, -0.6), v(0.6, -0.7, -0.1), v(-0.6, -0.7, -0.1)].into_iter().enumerate() {
        let root = c - UP * if i < 3 { 2.8 } else { 2.2 };
        let tip = root + d.unit() * 1.7;
        o.push(add(Cone(root, tip, r, r), 0.06));
        for k in 0..3 {
            let (s, n) = (TAU * f64::from(k) / 3.0 + i as f64).sin_cos();
            o.push(add(hide(Sphere(tip + v(0.55 * s, -0.25, 0.55 * n), cfg.pick(0.68, 0.75)), 0.5, 0.14, SEED + 20), 0.08));
        }
    }

    let (a, b) = (FORK[0] + UP * H, FORK[1] + UP * H);
    let d = (b - a).unit();
    let side = d.cross(v(0.0, -1.0, 0.0)).unit();
    let r = cfg.pick(0.45, 0.6);
    o.push(add(Cone(a, b, r, r), 0.05));
    o.push(add(Cone(a - d * 0.3, a + d * 2.2, 0.85, 0.6), 0.1)); // grip
    o.push(add(Cone(b - side * 0.75, b + side * 0.75, r, r), 0.1));
    for s in [-1.0, 1.0] {
        let root = b + side * (0.85 * s);
        o.push(add(Cone(root, root + d * 4.0, r, cfg.pick(0.22, 0.45)), 0.05));
    }
}

/// Napkin round the neck, hanging down in front.
fn napkin(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(on(-11.5, 2.5, 18.0), rot(0.0, 0.0, 14.0), 1.0);
    let r = cfg.pick(0.42, 0.52);
    let ring: Vec<V3> = linspace(0.0, TAU, 25).map(|a| l.p(3.0 * a.sin(), 0.1 - 3.3 * a.cos(), -0.6 * a.cos())).collect();
    o.push(add(vine(&ring, &[1.5 * r]), 0.1));
    for a in linspace(-66.0, 66.0, cfg.choose(19, 15)) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let top = [3.05 * s, 0.1 - 3.35 * c, -0.6 * c];
        let long = 6.6 * (1.0 - (a.abs() / 74.0));
        let fold = 0.22 * (0.16 * a).cos();
        o.push(add(l.vine(&[top, [top[0] * 1.02, top[1] - 0.25 - fold, top[2] - 0.5 * long], [top[0] * 0.95, top[1] + 0.3 - fold, top[2] - long]], &[r]), 0.12));
    }
    // knot at the nape, its two ends stand out at the side
    o.push(add(l.sphere([0.0, 3.5, 0.6], 1.0), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.0, 3.5, 0.6], [2.6 * s, 4.3, 1.9], 0.6, 0.95), 0.1));
    }
}

/// Pan with melted butter, garlic and parsley in it.
fn pan(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(on(PAN[0], PAN[1], PAN[2]), rot(0.0, 0.0, 0.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 2.6], PAN_R, PAN_R + 0.7, 0.15), 0.05));
    o.push(sub(l.disc([0.0, 0.0, 1.0], [0.0, 0.0, 4.2], PAN_R - 0.75, PAN_R + 0.15, 0.1), 0.05));
    // handle, riveted
    let end = [14.2, -0.7, 2.3];
    o.push(add(l.cone([PAN_R, -0.2, 1.7], end, 0.85, 0.7), 0.15));
    o.push(add(Ring(l.p(end[0], end[1], end[2]), UP, 0.9, cfg.pick(0.45, 0.55)), 0.1));
    for y in [-0.5, 0.5] {
        o.push(add(l.sphere([PAN_R - 0.45, y - 0.2, 2.0], 0.36), 0.04));
    }
    let mut g = Rng::new(SEED + 30);
    // butter: a lump that has not melted, and bubbles
    o.push(add(l.cuboid_r([-2.6, -2.9, 1.5], [1.0, 0.75, 0.6], 0.2, rot(6.0, 4.0, 25.0)), 0.25));
    for i in 0..cfg.choose(22, 12) {
        let a = TAU * (0.618 * f64::from(i));
        let q = g.uniform(2.9, 4.4);
        o.push(add(l.sphere([q * a.sin(), q * a.cos(), 1.0], g.uniform(0.32, 0.5)), 0.06));
    }
    // cloves of garlic
    for (x, y, a) in [(2.6, -3.2, 30.0), (3.9, 1.0, 110.0), (-4.1, 0.2, -40.0)] {
        let k = Local::new(l.p(x, y, 1.35), rot(0.0, 0.0, a), 1.0);
        o.push(add(k.ell([0.0, 0.0, 0.0], [0.62, 0.95, 0.6]), 0.05));
        o.push(add(k.cone([0.0, 0.6, 0.0], [0.0, 1.35, 0.15], 0.4, cfg.pick(0.2, 0.34)), 0.1));
    }
}

/// The cook: tall hat, moustache, jacket, apron, both hands in the air.
fn victim(o: &mut Vec<Op>, cfg: &Cfg) -> Joints {
    let p = cook();
    let (j, parts) = person(cfg, &p, Mouth::Grit, (-0.16, 0.14), true);
    o.extend(parts);
    let l = Local::new(j.head, j.rh, j.hs);
    // toque: band, and the puffed top in folds
    o.push(add(l.disc([0.0, 0.25, 1.0], [0.0, 0.35, 3.1], 2.15, 2.15, 0.12), 0.06));
    o.push(add(l.ell([0.0, 0.4, 3.9], [2.5, 2.5, 1.35]), 0.15));
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let (s, c) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
        o.push(add(l.sphere([1.95 * s, 0.4 - 1.95 * c, 3.9], 1.0), 0.12));
    }
    let b = cfg.pick(0.26, 0.38);
    for s in [-1.0, 1.0] {
        // brows up, moustache with its ends curled
        o.push(add(l.vine(&[[0.3 * s, -2.05, 0.95], [0.8 * s, -1.95, 0.9], [1.4 * s, -1.5, 0.5]], &[b]), 0.06));
        o.push(add(l.vine(&[[0.1 * s, -2.5, -0.95], [0.9 * s, -2.4, -1.05], [1.7 * s, -2.1, -0.85], [2.0 * s, -2.0, -0.35]], &[1.2 * b, 1.3 * b, b, cfg.pick(0.2, 0.34)]), 0.05));
        let up = (j.hand[s] - j.elbow[s]).unit();
        o.extend(pose::open_hand(cfg, j.hand[s] + up * 0.35, up + v(0.25 * s, 0.0, 0.3), v(0.0, -1.0, 0.0), cfg.pick(0.74, 0.9), 1.6));
        o.push(add(Ring(j.wrist[s], up, 0.52, cfg.pick(0.3, 0.42)), 0.06));
    }
    // neckerchief, buttons over the coil
    let c = Local::new(j.chest, j.rc, j.s);
    let ring: Vec<V3> = linspace(0.0, TAU, 17).map(|a| c.p(1.7 * a.sin(), 0.2 - 1.7 * a.cos(), 3.2 - 0.3 * a.cos())).collect();
    o.push(add(vine(&ring, &[cfg.pick(0.42, 0.5)]), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(c.cone([0.0, -1.7, 2.8], [0.9 * s, -2.5, 1.5], 0.5, 0.7), 0.08));
    }
    // apron to the knees, in folds
    let r = cfg.pick(0.38, 0.5);
    let belt = j.pelvis;
    for x in linspace(-1.0, 1.0, cfg.choose(11, 9)) {
        let d = 0.15 * (9.0 * x).cos();
        let y = -1.55 + 0.75 * x * x;
        o.push(add(vine(&[belt + v(1.75 * x, y, 0.2), belt + v(1.95 * x, y - 0.35 + d, -2.3), belt + v(2.15 * x, y - 0.5 + d, -5.0)], &[r]), 0.15));
    }
    j
}

/// The pail on its side and the snails that leave.
fn escape(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = pail();
    o.push(add(l.disc([0.0, 2.6, 0.0], [0.0, -2.6, 0.25], 1.8, 2.2, 0.1), 0.05));
    o.push(sub(l.disc([0.0, 1.9, 0.1], [0.0, -3.6, 0.25], 1.25, 1.75, 0.1), 0.04));
    for y in [1.7, -2.0] {
        o.push(add(Ring(l.p(0.0, y, 0.1), l.dir(0.0, -1.0, 0.05), 1.97 - 0.06 * y, cfg.pick(0.28, 0.38)), 0.05));
    }
    for (at, turn, s) in small_snails() {
        o.extend(snail::snail(cfg, &Local::new(at, rot(0.0, 0.0, turn), s), false));
    }
}

fn pail() -> Local {
    Local::new(on(-8.6, -10.6, 2.0), rot(0.0, 0.0, -24.0), 1.0)
}

/// Where the small snails are, how they are turned and how large they are. They look toward -x before they are turned.
fn small_snails() -> [(V3, f64, f64); 3] {
    [(on(-10.9, -15.6, 0.6), 38.0, 0.25), (on(-6.2, -18.6, 0.6), 15.0, 0.23), (on(-16.2, -14.2, 0.6), -12.0, 0.22)]
}

/// Cave floor with stones and dripstone.
fn cave(o: &mut Vec<Op>, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 40);
    for (x, y, r, h) in [(-7.5, 16.2, 2.5, 13.0), (-12.4, 15.6, 2.0, 7.5), (-3.4, 18.4, 1.8, 5.5), (3.6, 19.6, 1.5, 3.6)] {
        let c = on(x, y, -0.2);
        let top = cfg.pick(0.45, 0.6);
        o.push(add(hide(Cone(c, c + v(0.3, -0.2, h), r, top), 1.5, 0.3, SEED + 41), 0.5));
        // rings where the water ran down
        for t in linspace(0.12, 0.72, cfg.choose(5, 3)) {
            o.push(add(Ring(c + v(0.3, -0.2, h) * t, UP, 0.92 * (r + (top - r) * t), 0.35), 0.35));
        }
    }
    for (x, y, s) in [(-19.6, 9.6, 1.9), (-20.8, 3.6, 1.3), (12.6, 18.0, 1.7), (20.0, -9.6, 1.2), (-1.6, -20.6, 1.0), (9.8, -20.0, 1.1)] {
        o.push(add(boulder(on(x, y, 0.5), v(s, 0.85 * s, 0.8 * s), &mut g, 14), 0.12));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, SEED + 42))];
    cave(&mut o, cfg);
    pan(&mut o, cfg);
    escape(&mut o, cfg);
    body(&mut o, cfg);
    face(&mut o, cfg);
    napkin(&mut o, cfg);
    victim(&mut o, cfg);
    arms(&mut o, cfg);
    cutlery(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.05), &parts(cfg))?, &[("top", HIGHEST)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith::{assert_seen, assert_top, assert_whole};
    use crate::sdf::{ops_bounds, Prim};

    #[test]
    fn every_part_is_attached() {
        assert_whole(WIDE, parts);
    }

    #[test]
    fn limbs_are_within_reach() {
        let (p, j) = (cook(), cook().solve());
        for s in [-1.0, 1.0] {
            assert!((j.hand[s] - p.hand[s]).len() < 0.05 && (j.ankle[s] - p.ankle[s]).len() < 0.05, "side {s}");
        }
    }

    #[test]
    fn height() {
        assert_top(parts, H, HIGHEST);
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        let view = v(0.0, -0.94, 0.34).unit();
        let (l, j) = (head(), cook().solve());
        let f = Local::new(j.head, j.rh, j.hs);
        let fork = (FORK[1] - FORK[0]).unit();
        let points = [
            ("right eye", l.p(-2.15, -0.8, 6.4) + view * 2.0),
            ("left eye", l.p(2.15, -0.8, 6.4) + view * 2.0),
            ("smile", l.p(0.0, -6.3, -1.3)),
            ("tongue", l.p(1.7, -5.7, -0.7) + view * 1.1),
            ("napkin", on(-11.0, -1.2, 15.5) + view * 1.0),
            ("tines", FORK[1] + UP * H + fork * 2.5 + view),
            ("parsley", sprig() - UP * 3.5 + view * 2.6),
            ("shell", on(9.0, 2.0, 15.0) + view * 4.0),
            ("cook's right eye", f.p(-0.72, -2.45, 0.0)),
            ("cook's left eye", f.p(0.72, -2.45, 0.0)),
            ("teeth", f.p(0.0, -2.5, -1.55)),
            ("hat", f.p(0.0, -2.6, 3.9)),
            ("right hand", j.hand[-1.0] + view * 1.1),
            ("left hand", j.hand[1.0] + view * 1.1),
            ("coil round the waist", on(PAN[0], PAN[1] - 2.2, 12.0) + view * 1.2),
            ("butter", on(PAN[0] - 2.6, PAN[1] - 2.9, 2.5) + view * 0.6),
            ("pail", pail().p(0.0, -2.0, 2.25) + view * 0.6),
            ("first snail", small_snails()[0].0 + UP * 3.6 + view),
            ("second snail", small_snails()[1].0 + UP * 3.3 + view),
            ("third snail", small_snails()[2].0 + UP * 3.2 + view),
        ];
        assert_seen(parts, view, &points);
    }

    /// Distance to a group of parts, the blends left out.
    fn distance(o: &[(Op, V3, V3)], p: V3) -> f64 {
        o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
            let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
            let near = if far > 1.5 { far } else { a.prim.at(p) };
            if a.cut { d.max(-near) } else { d.min(near) }
        })
    }

    /// Groups that should not grow together, and nothing beyond the rim.
    #[test]
    fn everyone_is_apart() {
        type Maker = fn(&mut Vec<Op>, &Cfg);
        let cook: Maker = |o, cfg| { victim(o, cfg); };
        let groups: [(&str, Maker); 8] = [("body", body), ("face", face), ("napkin", napkin), ("cook", cook), ("pan", pan), ("pail and snails", escape), ("cutlery", cutlery), ("tentacles", arms)];
        // these touch on purpose; the tentacles grow where the head meets the neck
        let meant = |a: &str, b: &str| {
            let t = |x: &str, y: &str| (a == x && b == y) || (a == y && b == x);
            t("body", "face") || t("body", "napkin") || t("cook", "pan") || a == "tentacles" && ["body", "face", "cook", "cutlery"].contains(&b) || b == "tentacles" && ["body", "face", "cook", "cutlery"].contains(&a)
        };
        let mut close = Vec::new();
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let made: Vec<_> = groups
                .iter()
                .map(|(n, m)| {
                    let mut o = Vec::new();
                    m(&mut o, &cfg);
                    let b = ops_bounds(&o);
                    (*n, b, o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect::<Vec<_>>())
                })
                .collect();
            for (n, _, o) in &made {
                for a in linspace(0.0, TAU, 181) {
                    for z in linspace(1.5, 32.0, 62) {
                        if distance(o, on(24.5 * a.cos(), 24.5 * a.sin(), z)) < 0.0 {
                            close.push(format!("fdm {fdm}: {n} over the rim at {:.0} degrees, {z:.1}", a.to_degrees()));
                        }
                    }
                }
            }
            for (i, (a, ba, oa)) in made.iter().enumerate() {
                for (b, bb, ob) in &made[..i] {
                    let (lo, hi) = (ba.0.max(bb.0) - V3::splat(0.7), ba.1.min(bb.1) + V3::splat(0.7));
                    if meant(a, b) || (0..3).any(|k| lo[k] > hi[k]) {
                        continue;
                    }
                    let steps = |k: usize| linspace(lo[k], hi[k], ((hi[k] - lo[k]) / 0.5) as usize + 2);
                    let mut least = (f64::INFINITY, V3::default());
                    for x in steps(0) {
                        for y in steps(1) {
                            for z in steps(2) {
                                let p = v(x, y, z);
                                let d = distance(oa, p).max(0.0);
                                if d < least.0.min(0.7) {
                                    let d = d + distance(ob, p).max(0.0);
                                    if d < least.0 {
                                        least = (d, p - UP * H);
                                    }
                                }
                            }
                        }
                    }
                    if least.0 < 0.5 {
                        close.push(format!("fdm {fdm}: {a} and {b}, {:.2} mm at {:.1?}", least.0, least.1));
                    }
                }
            }
        }
        assert!(close.is_empty(), "{close:#?}");
    }
}
