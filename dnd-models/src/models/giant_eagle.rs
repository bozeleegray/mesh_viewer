//! Giant Eagle (#1090), Large, 50 mm base: the air taxi. The eagle stands at its rank in a driver's cap, a taximeter on its breast
//! and a seat over a suitcase on its back. A barefoot halfling holds up a ring and asks for the obvious shortcut; the eagle
//! looks down its bill at it and points a wing at the sign: no volcanoes. Its chick waits in the nest in a cap of its own.
//! Coordinates count z from the top of the base; the halfling, the sign and the caps have frames of their own.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::plumage::Plume;
use crate::kits::sculpt::{boulder, disc, finish, ground, ramp, spline, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 10_903;
/// The eagle's trunk: middle, half axes (across, to the back, along), the way from tail to breast and the way to the back.
const TRUNK: (V3, V3) = (v(0.0, 6.0, 17.0), v(6.2, 6.0, 10.0));
const RISE: V3 = v(0.0, -0.423, 0.906);
const BACK: V3 = v(0.0, 0.906, 0.423);
/// Middle of its skull and the way its bill points: down at the halfling.
const SKULL: V3 = v(-0.8, -1.6, 31.0);
const GAZE: V3 = v(-0.48, -0.76, -0.44);
/// The way its cap stands.
const CAP: V3 = v(-0.1, -0.2, 0.97);
/// Middle of the sign and the way it faces.
const SIGN: V3 = v(14.6, -11.2, 13.6);
const SIGN_FACE: V3 = v(-0.12, -1.0, 0.0);

/// Point beside the trunk on side s: x out, b toward the back and a up along the trunk from its middle.
fn beside(s: f64, x: f64, b: f64, a: f64) -> V3 {
    TRUNK.0 + v(s * x, 0.0, 0.0) + BACK * b + RISE * a
}

/// Small feather of the body, lying along `flow` on a surface with the normal n.
fn small(cfg: &Cfg, p: V3, flow: V3, n: V3, len: f64, w: f64) -> Plume {
    let mut q = Plume::new(p - flow * (0.25 * len), flow + n * 0.16, n, len, w, cfg.pick(0.42, 0.55));
    (q.cup, q.shaft, q.taper) = (0.3 * w, (cfg.pick(0.15, 0.0), 0.24), 1.6);
    q
}

/// Flight feather or covert, turned about its shaft by `roll` to overlap the next one.
fn quill(cfg: &Cfg, root: V3, way: V3, face: V3, (len, wide): (f64, f64), roll: f64) -> Op {
    let mut q = Plume::new(root, way, face, len, wide, cfg.pick(0.45, 0.58));
    (q.sag, q.barbs) = (0.25, cfg.pick(0.06, 0.0));
    add(q.rolled(roll), 0.12)
}

/// Trunk in rows of feathers, and the tail.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let (c, r) = TRUNK;
    let m = basis(RISE, BACK);
    o.push(add(Ellipsoid(c, r, m), 0.8));
    for i in 0..7 {
        let a = (f64::from(i) - 3.0) / 3.0;
        let root = v(1.9 * a, 10.4, 11.6 - 0.3 * a * a);
        o.push(quill(cfg, root, v(0.26 * a, 0.42, -0.87), v(0.5 * a, 0.86, 0.42), (10.2 - 0.9 * a * a, 1.35), 0.18));
    }
    let mut g = Rng::new(SEED + 1);
    // rows from the tail to the breast; each feather covers the roots of the row behind it
    for row in 0..9 {
        let t = -0.8 + 0.2 * f64::from(row);
        let wide = (1.0 - t * t).max(0.05).sqrt();
        let n = (6.0 + 9.0 * wide) as i32;
        for i in 0..n {
            let a = TAU * (f64::from(i) + 0.5 * f64::from(row % 2)) / f64::from(n);
            let s = v(wide * a.sin(), wide * a.cos(), t);
            let normal = (m * s.zip(r, |x, y| x / y)).unit();
            let flow = (-RISE).perp(normal);
            o.push(add(small(cfg, c + m * s.zip(r, |x, y| x * y), flow, normal, 4.3 * g.uniform(0.9, 1.12), 1.3), 0.12));
        }
    }
}

/// The right wing, folded: flight feathers below three rows of coverts.
fn folded_wing(o: &mut Vec<Op>, cfg: &Cfg) {
    let s = -1.0;
    let at = |x: f64, b: f64, a: f64| beside(s, x, b, a);
    let (way, face) = (-RISE + v(-0.13 * s, 0.0, 0.0), v(s, 0.05, 0.15));
    o.push(add(Ellipsoid(at(5.8, -0.9, -0.3), v(2.0, 5.2, 8.8), basis(-way, BACK)), 0.6));
    // shoulder and the bend of the wing
    o.push(add(Tube::new(&[at(4.6, -0.1, 7.7), at(6.3, -2.0, 6.8), at(6.6, -3.8, 4.1)], &[2.6, 2.2, 1.7], true), 0.8));
    // rows: roots at the front and rear end, how far out, how many, length, half width
    let rows = [
        (at(6.8, -5.8, 0.8), at(6.6, 2.4, 1.4), 0.0, 8, 13.4, 1.25),
        (at(6.8, -5.6, 1.7), at(6.4, 2.5, 3.0), 0.6, 8, 8.0, 1.2),
        (at(6.7, -5.0, 3.1), at(6.1, 2.1, 4.9), 1.1, 7, 5.4, 1.15),
        (at(6.5, -4.4, 4.8), at(5.7, 1.5, 6.8), 1.5, 6, 3.8, 1.1),
    ];
    for (k, (front, rear, out, n, len, wide)) in rows.into_iter().enumerate() {
        for i in 0..n {
            let t = f64::from(i) / f64::from(n - 1);
            // the rear flight feathers end above the tail
            let len = if k == 0 { len * (1.0 - 0.16 * t) } else { len };
            o.push(quill(cfg, front.lerp(rear, t) + face * out, way + BACK * (0.06 * t), face, (len, wide), -0.2 * s));
        }
    }
}

/// The left wing, held out like an arm: its first feather lies on the rim of the sign.
fn pointing_wing(o: &mut Vec<Op>, cfg: &Cfg) {
    let (shoulder, elbow, wrist) = (v(4.4, 2.8, 23.0), v(9.6, 5.0, 19.6), v(15.2, 1.2, 22.2));
    let down = v(0.0, 0.1, -1.0);
    let point = v(-0.032, -0.957, -0.288).unit();
    o.push(add(Tube::new(&[shoulder, elbow, wrist], &[2.5, 1.7, 1.3], true), 0.6));
    o.push(add(Cone(wrist, wrist + point * 4.0, 1.25, 0.85), 0.4));
    // tertials from the upper arm, secondaries from the forearm
    let (upper, fore) = ((elbow - shoulder).cross(down).unit(), (wrist - elbow).cross(down).unit());
    for t in linspace(0.15, 0.85, 4) {
        o.push(quill(cfg, shoulder.lerp(elbow, t), down, upper, (8.2, 1.3), 0.2));
    }
    for t in linspace(0.0, 1.0, 8) {
        o.push(quill(cfg, elbow.lerp(wrist, t), down + v(0.05 * t, 0.0, 0.0), fore, (9.8 - 1.0 * t, 1.25), 0.2));
    }
    // primaries, fanned from the pointing one down to the last secondary
    let side = point.cross(down).unit();
    let dip = down.perp(point);
    for i in 0..7 {
        let a = f64::from(13 * i).to_radians();
        let root = wrist + point * (1.6 - 0.25 * f64::from(i));
        let len = if i == 0 { 11.9 } else { 9.8 - 0.25 * f64::from(i) };
        o.push(quill(cfg, root, point * a.cos() + dip * a.sin(), side, (len, 1.25), 0.16));
    }
    // two rows of coverts on both faces
    for f in [-1.0, 1.0] {
        for (n, len, out) in [(7, 5.4, 0.65), (6, 3.4, 1.15)] {
            for i in 0..n {
                let t = f64::from(i) / f64::from(n - 1);
                o.push(quill(cfg, elbow.lerp(wrist, t) + fore * (f * out), down, fore * f, (len, 1.15), 0.2 * f));
            }
            for i in 0..4 {
                let a = f64::from(8 + 21 * i).to_radians();
                let root = wrist + point * 0.8 + side * (f * out);
                o.push(quill(cfg, root, point * a.cos() + dip * a.sin(), side * f, (0.9 * len, 1.1), 0.16 * f));
            }
        }
    }
}

/// Feathered thighs, scaled shanks, long toes.
fn legs(o: &mut Vec<Op>, cfg: &Cfg) {
    for s in [-1.0, 1.0] {
        let (hip, knee, foot) = (v(3.4 * s, 5.4, 12.4), v(4.2 * s, 2.6, 7.2), v(4.4 * s, 4.4, 1.3));
        o.push(add(Cone(hip, knee, 3.6, 1.9), 0.8));
        let down = (knee - hip).unit();
        for (row, t) in [0.92, 0.66, 0.4].into_iter().enumerate() {
            for i in 0..8 {
                let a = TAU * (f64::from(i) + 0.5 * (row % 2) as f64) / 8.0;
                let n = v(a.sin(), -a.cos(), 0.0).perp(down);
                let p = hip.lerp(knee, t) + n * (3.5 - 1.7 * t);
                o.push(add(small(cfg, p, down, n, 3.6, 1.0), 0.12));
            }
        }
        o.push(add(Cone(knee, foot, 1.25, 1.05), 0.3));
        for t in linspace(0.4, 0.88, 5) {
            o.push(add(Ring(knee.lerp(foot, t), (foot - knee).unit(), 1.0, cfg.pick(0.32, 0.4)), 0.12));
        }
        o.push(add(Sphere(foot, 1.35), 0.3));
        for (deg, l) in [(-32.0, 3.7), (0.0, 4.4), (32.0, 3.7), (180.0, 2.6)] {
            let a = f64::to_radians(deg + 9.0 * s);
            let d = v(a.sin(), -a.cos(), 0.0);
            let toe = [foot, foot + d * (0.5 * l) + UP * 0.1, foot + d * l - UP * 0.35];
            o.push(add(vine(&toe, &[1.05, 0.95, 0.85]), 0.2));
            o.push(add(Sphere(toe[1], 1.05), 0.15));
            let claw = [toe[2] + UP * 0.1, toe[2] + d * 1.3 + UP * 0.2, toe[2] + d * 2.2 - UP * 0.75];
            o.push(add(vine(&claw, &[0.75, 0.58, cfg.pick(0.32, 0.5)]), 0.08));
        }
    }
}

/// Neck under long hackles, and the head: a deep hooked bill, lids at half mast.
fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let neck = [v(0.0, 3.0, 22.5), v(-0.1, 1.4, 26.5), v(-0.4, -0.4, 29.4), SKULL];
    let girth = [4.6, 3.7, 3.0, 2.7];
    o.push(add(vine(&neck, &girth), 0.6));
    let line = spline(&neck, 6);
    let girth = ramp(&girth, line.len());
    for (row, (i, n, len)) in [(3, 14, 5.0), (6, 13, 4.6), (9, 12, 4.2), (12, 11, 3.6)].into_iter().enumerate() {
        let along = (line[i + 1] - line[i - 1]).unit();
        let m = basis(along, v(0.0, 1.0, 0.0));
        for j in 0..n {
            let a = TAU * (f64::from(j) + 0.5 * (row % 2) as f64) / f64::from(n);
            let out = m * v(a.sin(), a.cos(), 0.0);
            let mut q = small(cfg, line[i] + out * girth[i], -along, out, len, 0.98);
            q.taper = 2.6; // hackles are pointed
            o.push(add(q, 0.12));
        }
    }

    let m = basis(GAZE, UP);
    let p = |x: f64, y: f64, z: f64| SKULL + m * v(x, y, z);
    o.push(add(Ellipsoid(SKULL, v(2.8, 2.7, 3.3), m), 0.5));
    o.push(add(Cone(p(0.0, -0.2, 2.0), p(0.0, 0.0, 4.6), 1.9, 1.5), 0.4));
    o.push(add(Ring(p(0.0, -0.1, 4.1), m.0[2], 1.4, cfg.pick(0.4, 0.45)), 0.15)); // edge of the cere
    let hook = [p(0.0, 0.1, 4.4), p(0.0, -0.3, 6.4), p(0.0, -1.7, 7.7), p(0.0, -3.3, 7.6)];
    o.push(add(vine(&hook, &[1.5, 1.25, 0.9, 0.5]), 0.15));
    o.push(add(Cone(p(0.0, -1.6, 1.5), p(0.0, -1.9, 5.4), 1.1, 0.7), 0.15));
    for s in [-1.0, 1.0] {
        // gape with its corner drawn down, nostril
        let gape = [p(2.1 * s, -1.4, 1.8), p(1.55 * s, -1.05, 3.5), p(1.05 * s, -1.15, 5.6)];
        o.push(sub(vine(&gape, &[0.26, 0.3, 0.2]), 0.06));
        o.push(sub(Ellipsoid(p(1.35 * s, 0.6, 4.75), v(0.42, 0.3, 0.6), m), 0.05));
        // the lids of someone who has had this conversation before
        let eye = p(2.05 * s, 0.6, 1.5);
        o.push(add(Sphere(eye, 1.0), 0.08));
        o.push(sub(Sphere(eye + m * v(0.66 * s, -0.2, 0.7), cfg.pick(0.34, 0.4)), 0.03));
        o.push(add(Ellipsoid(eye + m * v(0.1 * s, 0.55, 0.05), v(1.15, 0.55, 1.2), m), 0.05));
        o.push(add(vine(&[p(0.9 * s, 1.2, 2.9), p(2.1 * s, 1.55, 1.7), p(2.75 * s, 1.0, 0.2)], &[0.45, 0.6, 0.4]), 0.15));
        o.push(add(vine(&[p(2.0 * s, -0.45, 2.3), p(2.7 * s, -0.4, 1.2), p(2.6 * s, 0.1, 0.3)], &[0.3, 0.36, 0.3]), 0.12));
    }
}

/// Middle of the band of the eagle's cap.
fn cap_seat() -> V3 {
    SKULL + basis(GAZE, UP) * v(0.0, 2.0, -0.3)
}

/// Driver's cap of size s with a chequered band: c is the middle of the band's lower edge.
fn cap(o: &mut Vec<Op>, c: V3, up: V3, fwd: V3, s: f64, cfg: &Cfg) {
    let up = up.unit();
    let m = basis(up, fwd);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    o.push(add(disc(c - up * (0.7 * s), c + up * (0.4 * s), 2.7 * s, 2.8 * s, 0.1), 0.08));
    let squares = if s > 0.8 { 8.0 } else { 4.0 };
    let band = move |q: V3| {
        let q = m.inv(q - c) / s;
        let square = (3.0 * (squares * q[0].atan2(q[1])).sin() * (PI * q[2]).sin()).clamp(-1.0, 1.0);
        0.7 * s * (q[0].hypot(q[1]) - 2.95 - 0.17 * square).max((q[2] - 1.0).abs() - 1.0)
    };
    let reach = V3::splat(3.8 * s);
    o.push(add(Func(band, c - reach, c + reach), 0.04));
    o.push(add(disc(p(0.0, 0.0, 1.8), p(0.0, 0.0, 3.4), 3.1 * s, 4.3 * s, 0.2), 0.05));
    o.push(add(Ellipsoid(p(0.0, 0.0, 3.4), v(4.3, 4.3, 1.2) * s, m), 0.1));
    o.push(add(Sphere(p(0.0, 0.0, 4.6), (0.5 * s).max(0.4)), 0.08)); // button
    o.push(add(Ellipsoid(p(0.0, 3.8, 2.7), v(1.0, 0.55, 0.85) * s, m), 0.05)); // badge
    let thick = (0.55 * s).max(cfg.pick(0.42, 0.55));
    o.push(add(Ellipsoid(p(0.0, 3.2, 0.2), v(2.9 * s, 2.7 * s, thick), m * rot(-14.0, 0.0, 0.0)), 0.08));
}

/// Breast strap with the taximeter: 999, and the flag is down.
fn meter(o: &mut Vec<Op>, cfg: &Cfg) {
    let m = basis(RISE, BACK);
    let skin = Ellipsoid(TRUNK.0, TRUNK.1, m);
    let strap = move |p: V3| {
        let e = skin.at(p);
        0.9 * (e - 1.2).max(-0.3 - e).max((RISE.dot(p - TRUNK.0) - 3.0).abs() - 1.0)
    };
    let (lo, hi) = skin.bbox();
    o.push(add(Func(strap, lo - V3::splat(1.3), hi + V3::splat(1.3)), 0.1));
    let c = v(0.0, -2.0, 16.8);
    let at = |x: f64, y: f64, z: f64| c + v(x, y, z);
    o.push(add(Cuboid(c, v(3.3, 1.7, 2.5), 0.35, M3::ID), 0.08));
    o.push(add(Cuboid(at(0.0, 0.0, 2.5), v(2.2, 1.2, 0.5), 0.25, M3::ID), 0.08));
    // the window and its three nines
    o.push(sub(Cuboid(at(0.0, -1.7, 0.4), v(2.85, 0.3, 1.5), 0.1, M3::ID), 0.03));
    let r = cfg.pick(0.24, 0.32);
    for x in [-1.8, 0.0, 1.8] {
        let nine = [(0.5, -0.95), (0.5, 0.95), (-0.5, 0.95), (-0.5, 0.05), (0.5, 0.05)].map(|(u, w)| at(x + u, -1.45, 0.4 + w));
        o.push(add(Tube::new(&nine, &[r; 5], false), 0.03));
    }
    for x in [-1.6, 0.0, 1.6] {
        o.push(add(Sphere(at(x, -1.65, -1.75), cfg.pick(0.42, 0.5)), 0.05)); // buttons
    }
    // lever with the flag
    let (hub, end) = (at(3.2, -0.4, 0.8), at(5.0, -0.7, 3.4));
    o.push(add(Cone(hub, end, 0.6, 0.55), 0.1));
    o.push(add(Cone(at(3.0, -0.4, 0.8), at(3.7, -0.4, 0.8), 0.9, 0.9), 0.08));
    o.push(add(FlatCone::new(end, end + v(0.7, -0.1, 1.6), 0.8, 0.95, cfg.pick(0.9, 1.1), v(1.0, 0.0, -0.4)).rounded(0.2), 0.08));
}

/// On its back: a suitcase, and the passenger's seat over it.
fn seat(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = Local { c: TRUNK.0, r: basis(RISE, BACK), s: 1.0 };
    o.push(add(b.cuboid(v(0.0, 7.3, 2.0), v(3.7, 2.1, 3.0), 0.5, M3::ID), 0.1));
    for x in [-2.1, 2.1] {
        o.push(add(b.cuboid(v(x, 7.4, 2.0), v(0.6, 2.4, 3.3), 0.25, M3::ID), 0.05)); // belts
        o.push(add(b.cuboid(v(x, 9.7, 2.6), v(0.9, 0.4, 0.8), 0.15, M3::ID), 0.05));
    }
    o.push(add(Cuboid(v(0.0, 10.2, 25.0), v(3.4, 2.7, 0.9), 0.5, M3::ID), 0.15));
    let back = Local { c: v(0.0, 12.9, 27.4), r: rot(-10.0, 0.0, 0.0), s: 1.0 };
    o.push(add(back.cuboid(v(0.0, 0.0, 0.0), v(3.4, 0.8, 3.0), 0.5, M3::ID), 0.15));
    for x in [-1.8, 0.0, 1.8] {
        for z in [-0.4, 1.4] {
            o.push(sub(back.sphere(v(x, -0.95, z), cfg.pick(0.34, 0.42)), 0.2)); // buttoned upholstery
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(Tube::new(&[v(3.2 * s, 12.6, 27.6), v(3.4 * s, 9.2, 27.6), v(3.3 * s, 8.6, 25.2)], &[0.65; 3], true), 0.1)); // arm rests
    }
}

/// The sign: a volcano, struck out.
fn sign(o: &mut Vec<Op>, cfg: &Cfg) {
    let n = SIGN_FACE.unit();
    let m = basis(n, UP); // x to the right of who reads it, y up, z toward him
    let p = |x: f64, y: f64, z: f64| SIGN + m * v(x, y, z);
    let foot = (SIGN - n * 0.9).with_z(-0.4);
    o.push(add(Cone(foot, SIGN - n * 0.9 - UP * 2.0, 0.95, 0.85), 0.15));
    o.push(add(disc(p(0.0, 0.0, -0.8), p(0.0, 0.0, 0.6), 5.0, 5.0, 0.25), 0.08));
    o.push(add(Ring(p(0.0, 0.0, 0.6), n, 4.45, 0.6), 0.05));
    let mountain = move |q: V3| {
        let q = m.inv(q - SIGN);
        // slopes that grow steeper toward the crater, which has a notch
        let half = 0.75 + 0.55 * (0.7 - q[1]).max(0.0) + 0.06 * (0.7 - q[1]).max(0.0).powi(2);
        let top = 0.7 - 0.35 * (1.0 - q[0].abs() / 0.6).max(0.0);
        0.75 * (q[0].abs() - half).max(q[1] - top).max(-2.6 - q[1]).max((q[2] - 0.6).abs() - 0.42)
    };
    o.push(add(Func(mountain, SIGN - V3::splat(3.9), SIGN + V3::splat(3.9)), 0.04));
    // what it throws up
    for (x, y, r) in [(0.0, 1.55, 0.6), (-0.75, 2.45, 0.75), (0.65, 2.6, 0.8), (0.0, 3.2, 0.65)] {
        o.push(add(Ellipsoid(p(x, y, 0.6), v(r, r, 0.55), m), 0.05));
    }
    // the bar across, with a groove along both sides
    let (d, e) = (3.1, 2.7);
    for s in [-1.0, 1.0] {
        let off = 0.62 * s;
        let r = cfg.pick(0.24, 0.3);
        o.push(sub(Cone(p(-e + off, e + off, 1.05), p(e + off, -e + off, 1.05), r, r), 0.03));
    }
    o.push(add(FlatCone::new(p(-d, d, 0.9), p(d, -d, 0.9), 0.55, 0.55, 1.0, m * v(1.0, 1.0, 0.0)).rounded(0.15), 0.03));
    // stones at its foot
    let mut g = Rng::new(SEED + 3);
    for (x, y, s) in [(-1.5, -0.8, 1.3), (1.4, -1.0, 1.4), (0.3, 1.7, 1.5)] {
        o.push(add(boulder(foot + v(x, y, 0.8), v(s, s, 0.85 * s), &mut g, 16), 0.1));
    }
}

/// The customer: big bare feet, cloak, staff. `b` stands on the ground, he faces -y of it.
fn halfling(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    for s in [-1.0, 1.0] {
        o.push(add(b.ball(v(1.5 * s, -1.0, 0.85), v(1.15, 2.1, 0.9)), 0.15));
        for i in 0..4 {
            let x = 1.5 * s + 0.6 * (f64::from(i) - 1.5);
            o.push(add(b.sphere(v(x, -2.95 + 0.125 * (f64::from(i) - 1.5).powi(2), 0.65), 0.42), 0.06)); // toes
        }
        for (x, y) in [(-0.35, -1.7), (0.35, -1.5), (0.0, -1.0)] {
            let root = v(1.5 * s + x, y, 1.45);
            o.push(add(b.cone(root, root + v(0.4 * x, -0.55, 0.45), 0.4, cfg.pick(0.24, 0.36)), 0.06)); // hair on them
        }
        o.push(add(b.cone(v(1.4 * s, -0.1, 1.0), v(1.3 * s, 0.0, 3.2), 0.95, 1.05), 0.15));
        o.push(add(b.cone(v(1.35 * s, 0.0, 2.9), v(1.2 * s, 0.0, 4.6), 1.35, 1.5), 0.08)); // breeches end at the calf
    }
    o.push(add(b.cone(v(0.0, -0.1, 4.8), v(0.0, 0.0, 8.0), 2.5, 1.9), 0.2));
    // cloak with folds, open in front
    let cloak = disc(v(0.0, 1.2, 1.9), v(0.0, 0.5, 8.9), 3.1, 1.75, 0.3);
    let (lo, hi) = (b.p(v(0.0, 0.8, 5.4)) - V3::splat(5.2), b.p(v(0.0, 0.8, 5.4)) + V3::splat(5.2));
    let folds = move |p: V3| {
        let q = b.inv(p);
        let a = q[0].atan2(q[1] - 1.0);
        let deep = 0.32 * ((9.0 - q[2]) / 7.0).clamp(0.0, 1.0);
        0.8 * (cloak.at(q) + deep * (9.0 * a).sin())
    };
    o.push(add(Func(folds, lo, hi), 0.08));
    o.push(add(Ring(b.p(v(0.0, 0.2, 8.9)), b.r * UP, 1.35, 0.75), 0.15)); // hood, thrown back
    o.push(add(b.ball(v(0.0, 2.0, 8.4), v(1.6, 1.0, 1.3)), 0.2));
    o.push(add(b.sphere(v(0.0, -1.75, 8.3), 0.55), 0.05)); // clasp
    for z in [5.4, 6.7] {
        o.push(add(b.sphere(v(0.0, -2.45 + 0.17 * (z - 5.4), z), cfg.pick(0.38, 0.46)), 0.05)); // waistcoat buttons
    }

    // the right hand holds up the ring, the left one the staff
    let hand = v(-2.0, -4.6, 10.4);
    o.push(add(Tube::new(&[v(-1.9, 0.0, 7.9), v(-3.4, -2.4, 7.4), hand].map(|q| b.p(q)), &[1.15, 1.0, 0.8], true), 0.15));
    o.push(add(b.sphere(hand, 0.95), 0.1));
    let ring = b.p(hand + v(0.0, -0.3, 2.35));
    for (x, y) in [(-0.5, -0.1), (0.45, -0.3)] {
        o.push(add(b.cone(hand, hand + v(x, y, 1.35), 0.45, cfg.pick(0.38, 0.46)), 0.06));
    }
    o.push(add(Ring(ring, v(0.1, 1.0, 0.1).unit(), 1.25, cfg.pick(0.48, 0.55)), 0.05));
    let grip = v(3.3, -1.7, 7.2);
    o.push(add(Tube::new(&[v(1.9, 0.0, 7.9), v(3.5, 0.3, 6.2), grip].map(|q| b.p(q)), &[1.15, 1.0, 0.8], true), 0.15));
    o.push(add(b.sphere(grip, 0.95), 0.1));
    let staff = [v(3.2, -1.8, -0.3), v(3.45, -1.9, 4.0), v(3.2, -1.75, 9.0), v(3.5, -1.9, 13.4)].map(|q| b.p(q));
    o.push(add(vine(&staff, &[0.55, 0.62, 0.58, 0.72]), 0.08));
    o.push(add(b.sphere(v(3.5, -1.9, 13.6), 0.95), 0.12));

    // his head, turned up to the eagle
    let k = Local { c: b.p(v(0.0, -0.4, 11.3)), r: b.r * rot(-28.0, 0.0, 0.0), s: 1.0 };
    o.push(add(b.cone(v(0.0, 0.0, 8.4), v(0.0, -0.3, 10.4), 1.0, 1.0), 0.15));
    o.push(add(k.ball(v(0.0, 0.0, 0.0), v(2.05, 2.05, 2.15)), 0.15));
    o.push(add(k.ball(v(0.0, -2.05, -0.15), v(0.5, 0.6, 0.5)), 0.1));
    o.push(sub(k.ball(v(0.0, -2.1, -1.1), v(0.62, 0.55, 0.4)), 0.05)); // he explains it
    for s in [-1.0, 1.0] {
        let eye = v(0.8 * s, -1.65, 0.5);
        o.push(add(k.sphere(eye, 0.6), 0.05));
        o.push(sub(k.sphere(eye + v(0.05 * s, -0.55, 0.22), cfg.pick(0.26, 0.32)), 0.02));
        // hopeful brows, high in the middle
        let r = cfg.pick(0.28, 0.36);
        o.push(add(k.cone(v(0.35 * s, -1.75, 1.45), v(1.45 * s, -1.45, 1.05), r, r), 0.06));
        o.push(add(k.ball(v(1.1 * s, -1.4, -0.45), v(0.65, 0.6, 0.55)), 0.15));
        let ear = [k.p(v(1.8 * s, 0.1, 0.0)), k.p(v(2.9 * s, 0.6, 0.9))];
        o.push(add(Cone(ear[0], ear[1], 0.7, cfg.pick(0.32, 0.46)), 0.1));
    }
    // curls
    let mut g = Rng::new(SEED + 4);
    for i in 0..26 {
        let z = 1.0 - 1.25 * (f64::from(i) + 0.5) / 26.0;
        let a = 2.39996 * f64::from(i);
        let d = v((1.0 - z * z).sqrt() * a.sin(), (1.0 - z * z).sqrt() * a.cos(), z);
        // the face stays free
        if d[1] < -0.45 && d[2] < 0.72 {
            continue;
        }
        o.push(add(k.sphere(d * 2.05, g.uniform(0.6, 0.8)), 0.08));
    }
}

/// His luggage: a pack with a bedroll and a frying pan.
fn luggage(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = Local { c: v(3.0, -17.4, 0.0), r: rot(0.0, 0.0, 14.0), s: 1.0 };
    o.push(add(b.cuboid(v(0.0, 0.0, 2.0), v(2.2, 1.6, 2.4), 0.8, M3::ID), 0.15));
    o.push(add(b.cuboid(v(0.0, -0.4, 3.5), v(2.3, 1.7, 1.0), 0.6, M3::ID), 0.05)); // flap
    o.push(add(b.cuboid(v(0.0, -2.0, 2.4), v(0.5, 0.35, 0.7), 0.15, M3::ID), 0.05)); // buckle
    o.push(add(disc(b.p(v(-3.0, 0.1, 5.3)), b.p(v(3.0, 0.1, 5.3)), 1.25, 1.25, 0.25), 0.1));
    for s in [-1.0, 1.0] {
        o.push(sub(Ring(b.p(v(3.05 * s, 0.1, 5.3)), b.r * v(1.0, 0.0, 0.0), 0.65, cfg.pick(0.2, 0.26)), 0.03));
        o.push(add(Ring(b.p(v(1.6 * s, 0.1, 5.3)), b.r * v(1.0, 0.0, 0.0), 1.2, cfg.pick(0.36, 0.46)), 0.05));
    }
    // the pan leans on its side
    let n = b.r * v(0.95, -0.2, 0.3).unit();
    let c = b.p(v(2.7, -0.2, 2.0));
    o.push(add(disc(c - n * 0.4, c + n * 0.7, 1.7, 1.95, 0.2), 0.06));
    o.push(sub(disc(c + n * 0.25, c + n * 1.2, 1.4, 1.65, 0.15), 0.05));
    let up = UP.perp(n);
    o.push(add(Cone(c + up * 1.6, c + up * 4.4, 0.52, 0.6), 0.1));
}

/// The nest, and in it the next generation in a cap that is too big.
fn nest(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = v(-16.0, 8.4, 0.0);
    o.push(add(Ellipsoid(c + UP * 0.4, v(4.0, 4.0, 1.4), M3::ID), 0.3));
    o.push(add(Ring(c + UP * 1.5, UP, 3.3, 1.25), 0.3));
    let mut g = Rng::new(SEED + 5);
    for i in 0..cfg.choose(34, 24) {
        // twigs that lie along the rim, some of them sticking out
        let a = 2.39996 * f64::from(i);
        let (out, along) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let mid = c + out * (3.3 + g.uniform(-0.5, 0.95)) + UP * g.uniform(1.0, 2.6);
        let d = (along + out * g.uniform(-0.3, 0.3) + UP * g.uniform(-0.18, 0.22)).unit() * g.uniform(1.6, 2.3);
        let r = cfg.pick(0.36, 0.48);
        o.push(add(Cone(mid - d, mid + d, r + 0.08, r), 0.05));
    }
    let fwd = v(0.3, -0.95, 0.0).unit();
    let b = Local { c: c + UP * 1.6, r: basis(UP, -fwd), s: 1.0 };
    o.push(add(b.ball(v(0.0, 0.2, 1.4), v(2.2, 2.1, 2.5)), 0.2));
    let skull = v(0.0, -0.5, 4.8);
    o.push(add(b.ball(skull, v(1.9, 1.9, 1.8)), 0.25));
    let down = Noise3::new(0.8, SEED + 6);
    let fluff = b.ball(v(0.0, 0.2, 1.6), v(2.3, 2.2, 2.5));
    let (lo, hi) = fluff.bbox();
    o.push(add(Func(move |p: V3| 0.8 * (fluff.at(p) + 0.2 * down.at(p)), lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.1));
    // beak wide open: it wants the fare as well
    o.push(add(b.cone(skull + v(0.0, -1.6, 0.1), skull + v(0.0, -3.1, 0.1), 0.8, cfg.pick(0.35, 0.48)), 0.1));
    o.push(add(b.cone(skull + v(0.0, -1.5, -0.7), skull + v(0.0, -2.7, -1.4), 0.7, cfg.pick(0.35, 0.48)), 0.1));
    for s in [-1.0, 1.0] {
        let eye = skull + v(1.15 * s, -1.3, 0.25);
        o.push(add(b.sphere(eye, 0.58), 0.05));
        o.push(sub(b.sphere(eye + v(0.2 * s, -0.5, 0.05), cfg.pick(0.27, 0.33)), 0.02));
        // stubs of wings, thrown up
        let (a, t) = (b.p(v(1.8 * s, 0.1, 2.2)), b.p(v(3.6 * s, -0.4, 3.9)));
        o.push(add(FlatCone::new(a, t, 0.95, 0.6, cfg.pick(0.8, 1.1), b.r * v(0.0, 0.4, 1.0)).rounded(0.25), 0.15));
    }
    cap(o, b.p(skull + v(0.0, 0.1, 0.9)), b.r * v(0.12, 0.12, 1.0), fwd, 0.62, cfg);
}

/// Rocks and grass of the ledge.
fn ledge(o: &mut Vec<Op>, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 9);
    let rocks = [
        (11.6, 17.0, 3.0), (15.6, 13.4, 2.2), (7.6, 19.8, 1.7), (-5.6, 20.2, 1.8), (20.8, 4.0, 1.4),
        (-20.6, -3.6, 1.4), (-18.8, -10.2, 1.1), (-3.6, -20.6, 1.0), (10.2, -18.6, 1.1),
    ];
    for (x, y, s) in rocks {
        o.push(add(boulder(v(x, y, 0.25), v(s, 0.88 * s, 0.85 * s), &mut g, 18), 0.1));
    }
    for (x, y) in [(18.2, 9.4), (-9.4, 18.6), (2.6, 20.6), (-14.8, -4.4), (-18.4, -7.6), (8.4, -14.0), (19.8, -1.2)] {
        for _ in 0..cfg.choose(7, 5) {
            let a = g.uniform(0.0, TAU);
            let root = v(x + 0.7 * a.cos(), y + 0.7 * a.sin(), 0.0);
            let tip = root + v(1.1 * a.cos(), 1.1 * a.sin(), g.uniform(1.6, 2.9));
            o.push(add(Cone(root, tip, cfg.pick(0.46, 0.6), cfg.pick(0.3, 0.45)), 0.1));
        }
    }
}

/// Bare rock in low steps.
fn rock(x: f64, y: f64) -> f64 {
    let t = 1.6 + 1.2 * (0.21 * x + 0.8 * (0.17 * y).sin()).sin() + 0.8 * (0.26 * y - 0.13 * x).sin();
    let level = t.floor() + (4.0 * (t - t.floor()) - 3.0).max(0.0);
    (0.15 + 0.17 * level + 0.05 * (1.7 * x + 1.3 * y).sin()).max(0.08)
}

/// The parts moved up by h.
fn raised(parts: Vec<Op>, h: f64) -> impl Iterator<Item = Op> {
    parts.into_iter().map(move |o| {
        let (lo, hi) = o.prim.bbox();
        let prim = o.prim;
        let moved = Func(move |p: V3| prim.at(p - UP * h), lo + UP * h, hi + UP * h);
        Op { cut: o.cut, prim: Box::new(moved), k: o.k }
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut parts = Vec::new();
    body(&mut parts, cfg);
    legs(&mut parts, cfg);
    folded_wing(&mut parts, cfg);
    pointing_wing(&mut parts, cfg);
    head(&mut parts, cfg);
    cap(&mut parts, cap_seat(), CAP, GAZE, 1.0, cfg);
    meter(&mut parts, cfg);
    seat(&mut parts, cfg);
    sign(&mut parts, cfg);
    halfling(&mut parts, Local { c: v(-10.0, -14.0, 0.3), r: rot(0.0, 0.0, 111.0), s: 1.0 }, cfg);
    luggage(&mut parts, cfg);
    nest(&mut parts, cfg);
    ledge(&mut parts, cfg);
    let mut o = vec![ground(h, r_top, 1.4, rock)];
    o.extend(raised(parts, h));
    // the button on the cap is the highest point
    let top = (cap_seat() + CAP.unit() * 4.6)[2] + 0.5;
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}
