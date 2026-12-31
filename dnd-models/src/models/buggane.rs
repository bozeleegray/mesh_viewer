//! Buggane (#2811), Large, 50 mm base: the ogre of Manx folklore that tore the roof off St Trinian's church again and again, while a tailor
//! sewed a pair of breeches in it by candlelight to win a bet.
//! Here the breeches are the Buggane's own. It wears the roof like a hat and lifts it politely, holds up its waistband with the other hand,
//! and keeps still while the tailor sews a heart on the torn thigh. He has just pricked it.
//! The Buggane stands right of the middle (x > 0), the tailor on the left in front of it, a wall of the church behind them.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, Mouth};
use crate::kits::folklore::bare_foot;
use crate::kits::legends::{eye, floor, fur, hide, on, person, TOP as H, WIDE};
use crate::kits::place::{facing, Local};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, boulder, bump, courses, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2811;
/// Middle of the Buggane (x, y).
const MID: [f64; 2] = [4.0, 3.5];
/// Middle of its head, and where its face points: down to the tailor.
const HEAD: V3 = on(3.2, 0.2, 32.0);
const FACE: V3 = v(-0.32, -0.93, -0.16);
/// Middle of the roof at the height of the eaves, its half length and half depth there, and the height of the ridge over them.
const ROOF: V3 = on(3.4, 2.6, 37.3);
const SPAN: [f64; 3] = [10.0, 7.0, 7.6];
/// Shoulder, elbow and hand of the right arm, which lifts the roof, and of the left one at the waistband.
const RIGHT: [V3; 3] = [on(-3.0, 3.8, 27.0), on(-10.0, 2.6, 30.0), on(-7.6, 0.0, 36.9)];
const LEFT: [V3; 3] = [on(11.0, 3.8, 27.0), on(16.2, 1.4, 21.8), on(10.8, -3.0, 18.6)];
/// The heart on the right thigh, and where it faces.
const PATCH: V3 = on(-1.18, -0.85, 11.2);
const PATCH_N: V3 = v(-0.27, -0.96, 0.05);
/// The tailor's hands: the right one with the needle, the left one at the patch.
const NEEDLE: V3 = on(-9.0, -8.9, 17.2);
const HOLD: V3 = on(-4.4, -0.9, 11.2);
/// Candle and shears in front.
const CANDLE: V3 = on(15.4, -10.4, 0.6);
const SHEARS: V3 = on(5.8, -15.0, 0.8);

fn head_frame() -> Local {
    Local::new(HEAD, facing(FACE, UP), 1.0)
}

/// Frame of the roof: x along the ridge. The right end is lifted.
fn roof_frame() -> Local {
    Local::new(ROOF, rot(0.0, 7.0, -5.0), 1.0)
}

/// z points out of the thigh, y up.
fn patch_frame() -> Local {
    let n = PATCH_N.unit();
    let up = UP.perp(n).unit();
    Local::new(PATCH, M3([up.cross(n), up, n]) * rot(0.0, 0.0, 12.0), 1.0)
}

/// Hip, knee and ankle. side: +1 is its left, at +x.
fn leg(side: f64) -> [V3; 3] {
    let [x, y] = MID;
    [on(x + 3.4 * side, y, 14.0), on(x + 5.0 * side, y - 1.2, 7.6), on(x + 5.0 * side, y - 0.6, 2.7)]
}

fn tailor() -> Pose {
    Pose {
        scale: 0.6,
        pelvis: on(-13.4, -5.6, 8.7),
        pelvis_rot: v(3.0, 0.0, 52.0),
        chest_rot: v(4.0, 0.0, 0.0),
        head_rot: v(2.0, 0.0, -16.0),
        head_scale: 1.5,
        arm_mul: 1.2,
        ankle: Sides(on(-13.6, -7.8, 1.3), on(-12.4, -3.8, 1.3)),
        hand: Sides(NEEDLE, HOLD),
        knee_pole: Sides(v(0.8, -0.7, 0.0), v(0.9, -0.3, 0.0)),
        elbow_pole: Sides(v(0.0, -0.6, -1.0), v(-0.2, 0.2, -1.0)),
        toe: Sides(v(0.6, -0.8, 0.0), v(0.9, -0.3, 0.0)),
        ..Pose::default()
    }
}

/// Floor of the church: worn flagstones, one course against the next, cracked round the Buggane.
fn flags(cfg: &Cfg) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (big, grit) = (Noise3::new(3.0, SEED), Noise3::new(0.7, SEED + 1));
    let (w, fine) = (cfg.pick(0.5, 0.7), cfg.pick(0.06, 0.03));
    move |x, y| {
        let row = ((y + 30.0) / 6.2).floor();
        let across = 3.1 - ((y + 30.0) - 6.2 * (row + 0.5)).abs();
        let u = x + 2.9 * row;
        let col = (u / 7.6).floor();
        let along = 3.8 - (u - 7.6 * (col + 0.5)).abs();
        let joint = bump(across, w).max(bump(along, w));
        let level = 0.62 + 0.09 * (2.7 * row + 4.1 * col).sin();
        // cracks run out from where it stands
        let (dx, dy) = (x - MID[0], y - MID[1] + 1.0);
        let (r, a) = (dx.hypot(dy), dy.atan2(dx));
        let ray = (3.5 * a + 0.8 * big.at(v(x, y, 5.0))).sin().abs() * r / 3.5;
        let crack = bump(ray, w) * step(13.0, 9.0, r);
        (level + 0.05 * big.at(v(x, y, 0.0)) + fine * grit.at(v(x, y, 2.0)) - 0.42 * joint.max(crack)).clamp(0.08, 0.9)
    }
}

/// The wall behind: stones in courses, a round-headed window, its top torn off with the roof.
fn wall(o: &mut Vec<Op>, cfg: &Cfg) {
    let deep = cfg.pick(1.0, 0.9);
    let rough = Noise3::new(1.6, SEED + 2);
    let (y0, half) = (16.0, 1.35);
    let f = move |p: V3| {
        let z = p[2] - H;
        // each stone of the top row stands or is gone
        let i = (p[0] / 2.6).floor();
        let top = 13.0 + 1.9 * ((2.3 * i).sin() + 0.4 * (5.1 * i).cos()).round() - 0.25 * (p[0] + 4.0).abs();
        let relief = deep * courses(p[0], z, 1.9, 3.1) + 0.08 * rough.at(p);
        let face = (p[1] - y0).abs() - half - relief;
        let ends = p[0].abs() - 15.6 - 0.7 * ((z / 1.9).floor() * 2.1).sin();
        0.7 * smax(face, ends.max(0.8 * (z - top)), 0.25)
    };
    o.push(add(Func(f, on(-17.0, y0 - 2.0, -0.4), on(17.0, y0 + 2.0, 18.0)), 0.1));
    // window beside the Buggane's shoulder, with a sill and a hood of dressed stone
    let x = -8.2;
    let hole = move |p: V3| {
        let (u, z) = (p[0] - x, p[2] - H);
        let d = if z > 8.2 { u.hypot(z - 8.2) - 1.7 } else { u.abs() - 1.7 };
        d.max(4.2 - z).max((p[1] - y0).abs() - 2.4)
    };
    o.push(sub(Func(hole, on(x - 1.8, y0 - 2.4, 4.0), on(x + 1.8, y0 + 2.4, 10.0)), 0.1));
    let arch: Vec<V3> = linspace(0.0, 180.0, 9).map(|a| { let (s, c) = a.to_radians().sin_cos(); on(x + 2.2 * c, y0 - 1.2, 8.2 + 2.2 * s) }).collect();
    o.push(add(curve(&arch, &[0.55]), 0.08));
    let l = Local::new(on(x, y0 - 1.1, 3.8), M3::ID, 1.0);
    o.push(add(l.cuboid([0.0; 3], [2.8, 0.95, 0.5], 0.12), 0.05));
}

/// Broken slabs that its feet have pushed up, and stones that fell when the roof came off.
fn rubble(o: &mut Vec<Op>) {
    for (x, y, turn, tilt, e) in [(-5.4, 5.8, 25.0, 24.0, [2.3, 1.7]), (13.8, 5.2, -30.0, -24.0, [2.2, 1.8]), (4.2, 9.0, 4.0, 14.0, [2.6, 1.6]), (15.2, -2.4, 40.0, -16.0, [2.1, 1.7])] {
        let l = Local::new(on(x, y, 1.0), rot(0.0, 0.0, turn) * rot(0.0, tilt, 0.0), 1.0);
        o.push(add(l.cuboid([0.0; 3], [e[0], e[1], 0.55], 0.12), 0.08));
    }
    let mut g = Rng::new(SEED + 3);
    for (x, y, r) in [(-16.6, 11.4, 1.7), (-13.6, 12.4, 1.2), (18.4, 9.2, 1.6), (19.2, 5.8, 1.0), (-19.6, 3.0, 1.3), (11.8, 12.6, 1.4)] {
        o.push(add(boulder(on(x, y, 0.4 + 0.3 * r), v(r, 0.85 * r, 0.8 * r), &mut g, 14), 0.08));
    }
}

/// Hairy body down to the waistband, arms and shins, all with tufts.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let [x, y] = MID;
    let mut b = vec![
        add(Ellipsoid(on(x, y - 0.6, 20.4), v(7.4, 6.2, 6.8), M3::ID), 0.0),
        add(Ellipsoid(on(x, y + 0.4, 26.2), v(7.8, 5.4, 5.2), M3::ID), 1.6),
        add(Cone(on(x, y + 0.2, 28.0), HEAD + v(0.0, 1.4, -1.0), 4.8, 4.2), 1.2),
    ];
    let mut limbs = vec![(on(x, y, 29.0), on(x, y - 0.5, 16.5))];
    for [s, e, h] in [RIGHT, LEFT] {
        b.push(add(Sphere(s, 3.0), 1.2));
        b.push(add(Cone(s, e, 2.7, 2.1), 0.8));
        b.push(add(Cone(e, h, 2.1, 1.45), 0.6));
        limbs.extend([(s, e), (e, h)]);
    }
    for s in [-1.0, 1.0] {
        let [_, k, a] = leg(s);
        b.push(add(Cone(k, a, 2.3, 1.75), 0.3));
        limbs.push((k, a));
    }
    let (roof, face) = (roof_frame(), head_frame());
    let keep = move |p: V3| {
        let z = p[2] - H;
        let f = face.local(p);
        // not in the breeches, under the hands, in the face or in the roof
        (z > 18.6 || z < 6.0) && z > 1.8 && !(f[1] < -1.0 && f[2] > -6.5 && f[0].abs() < 6.5)
            && roof.local(p)[2] < -1.6 && [RIGHT[2], LEFT[2]].iter().all(|h| (p - *h).len() > 2.6)
    };
    let tufts = fur(cfg, &b, &limbs, 2.0, (0.52, 2.0), SEED + 10, keep);
    o.extend(b);
    o.extend(tufts);
    for s in [-1.0, 1.0] {
        // the toes of the right foot curl up: it was pricked
        let up = if s < 0.0 { v(0.0, 0.22, 1.0) } else { UP };
        let fwd = if s < 0.0 { v(-0.18, -1.0, 0.22) } else { v(0.3, -1.0, 0.0) };
        bare_foot(cfg, o, leg(s)[2], fwd, up, s, 2.1, 0.45);
    }
}

/// Knee breeches: wide seat, folds, cuffs, a rope for a belt, a buttoned fly and the seam down each side.
fn breeches(o: &mut Vec<Op>, cfg: &Cfg) {
    let [x, y] = MID;
    let c = on(x, y - 0.4, 14.6);
    let cloth = Noise3::new(2.7, SEED + 20);
    let folds = move |q: V3| 0.2 * cloth.at(v(q[0], q[1], 0.45 * q[2]));
    let mut hips = vec![add(Displace(Ellipsoid(c, v(7.7, 6.4, 4.6), M3::ID), folds, 0.22), 0.6)];
    for s in [-1.0, 1.0] {
        let [h, k, _] = leg(s);
        let wave = Noise3::new(2.2, SEED + 21);
        hips.push(add(Displace(Cone(h, k, 4.2, 3.35), move |q: V3| 0.2 * wave.at(v(q[0], q[1], 0.4 * q[2])), 0.22), 0.9));
        hips.push(add(Ring(k - UP * 1.1, UP, 2.75, cfg.pick(0.75, 0.8)), 0.25));
    }
    o.extend(hips);
    // waistband and rope: a ring as wide as the body, flattened front to back
    let ring = |z: f64, out: f64| -> Vec<V3> {
        linspace(0.0, 360.0, 33).map(|a| { let (s, k) = a.to_radians().sin_cos(); on(x + (7.35 + out) * k, y - 0.5 + (6.1 + out) * s, z) }).collect()
    };
    o.push(add(curve(&ring(17.4, 0.0), &[0.85]), 0.2));
    // the band is pulled up to the fist
    let up = LEFT[2];
    o.push(add(vine(&[on(7.6, -3.4, 16.8), on(9.4, -3.3, 17.6), up + v(0.2, 0.1, 0.3)], &[1.3, 1.25, 1.1]), 0.5));
    for (dx, dz) in [(-1.4, -3.4), (0.2, -3.9), (1.6, -3.3)] {
        // folds run from the fist
        let p = up + v(dx, 0.4 + 0.25 * dx.abs(), dz);
        o.push(add(vine(&[up + UP * -0.4, up.lerp(p, 0.5) + v(0.0, -0.1, 0.0), p + v(0.0, 0.7, -0.6)], &[0.7, 0.62, 0.45]), 0.25));
    }
    // fly with two buttons
    let r = cfg.pick(0.15, 0.22);
    let front = |z: f64| y - 0.4 - 6.4 * (1.0 - ((z - 14.6) / 4.6_f64).powi(2)).max(0.0).sqrt();
    let seam: Vec<V3> = linspace(11.6, 16.4, 6).map(|z| on(x + 1.1, front(z) - 0.02, z)).collect();
    o.push(sub(curve(&seam, &[r]), 0.05));
    for z in [13.6, 15.6] {
        o.push(add(Ellipsoid(on(x + 0.1, front(z) - 0.05, z), v(0.62, 0.5, 0.62), M3::ID), 0.05));
    }
    // an older patch on the left knee, square and crooked
    let l = Local::new(on(x + 5.6, y - 5.15, 9.0), rot(0.0, 0.0, 12.0) * rot(0.0, 14.0, 0.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.6, 0.0], [1.7, 1.0, 1.6], 0.2), 0.05));
    let t = cfg.pick(0.2, 0.3);
    for i in 0..3 {
        let k = -1.0 + f64::from(i);
        for (a, b) in [([k, -0.42, 1.2], [k, -0.42, 2.0]), ([k, -0.42, -1.2], [k, -0.42, -2.0])] {
            o.push(add(l.cone(a, b, t, t), 0.03));
        }
    }
}

/// Distance to a heart about 4 wide, its middle at the origin.
fn heart(x: f64, z: f64) -> f64 {
    let x = x.abs();
    let lobe = (x - 1.0).hypot(z - 0.75) - 1.5;
    let wedge = ((x - z) * 0.7071 - 1.68).max(z - 1.1).max(x - 2.45);
    lobe.min(wedge)
}

/// How far the thigh curves back at x, across the patch.
fn curved(x: f64) -> f64 {
    x * x / 7.8
}

/// The new patch with its stitches, the thread, and the needle.
fn sewing(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = patch_frame();
    let half = 1.5;
    let f = move |p: V3| {
        let q = l.local(p);
        smax(heart(q[0], q[1]), (q[2] + curved(q[0]) + 1.0).abs() - half, 0.25)
    };
    let e = V3::splat(3.8);
    o.push(add(Func(f, PATCH - e, PATCH + e), 0.04));
    // stitches across the edge; the last ones, on the left, are still to come
    let t = cfg.pick(0.2, 0.3);
    let edge = [[0.0, 1.55], [1.0, 2.25], [2.2, 1.7], [2.35, 0.2], [1.3, -1.1], [0.1, -2.35], [-1.1, -1.25]];
    for [x, y] in edge {
        let d = v(x, y - 0.3, 0.0).unit();
        let [a, b] = [-0.55, 0.45].map(|k| [x + k * d[0], y + k * d[1], 0.45 - curved(x + k * d[0]) - if k > 0.0 { 0.2 } else { 0.0 }]);
        o.push(add(l.cone(a, b, t, t), 0.03));
    }
    // needle between finger and thumb, the thread from its eye back to the edge of the heart
    let r = cfg.pick(0.34, 0.48);
    let (tip, tail) = (NEEDLE + v(-0.7, -0.5, 4.0), NEEDLE + v(0.3, 0.2, -1.1));
    o.push(add(Cone(tail, tip, r + 0.06, cfg.tip(0.26)), 0.05));
    let start = l.p(-1.9, 0.3, 0.4 - curved(1.9));
    let line = [tail, tail + v(1.2, 0.8, -1.6), tail.lerp(start, 0.55) - UP * 1.6, start];
    o.push(add(vine(&line, &[r]), 0.05));
    o.push(add(Sphere(start, r + 0.12), 0.05));
}

/// Paws: one under the eave with its fingers over the edge, one closed on the waistband.
fn paws(o: &mut Vec<Op>, cfg: &Cfg) {
    let roof = roof_frame();
    let h = RIGHT[2];
    o.push(add(Ellipsoid(h, v(1.9, 1.8, 1.7), M3::ID), 0.4));
    let q = roof.local(h);
    let r = cfg.pick(0.62, 0.7);
    let n = cfg.choose(4, 3);
    for i in 0..n {
        // from the palm round the front eave and up the slates
        let x = q[0] - 1.8 + 3.6 * f64::from(i) / f64::from(n - 1);
        let at = |y: f64, z: f64| roof.p(x, y, z);
        let line = [h.lerp(at(q[1], -1.0), 0.8), at(-SPAN[1] - 0.1, -1.1), at(-SPAN[1] - 0.35, 0.6), at(-SPAN[1] + 0.9, 2.0)];
        o.push(add(vine(&line, &[0.95, 0.8, r, r]), 0.12));
        let tip = at(-SPAN[1] + 0.9, 2.1);
        o.push(add(Cone(tip - roof.dir(0.0, -0.5, 0.6) * 0.2, at(-SPAN[1] + 1.9, 3.1), 0.8 * r, cfg.tip(0.26)), 0.05));
    }
    let h = LEFT[2];
    o.push(add(Ellipsoid(h, v(1.75, 1.6, 1.7), M3::ID), 0.4));
    for i in 0..n {
        let z = 1.35 - 2.7 * f64::from(i) / f64::from(n - 1);
        let line = [h + v(1.5, -0.6, z), h + v(0.7, -1.75, z), h + v(-0.8, -1.65, z), h + v(-1.5, -0.6, z)];
        o.push(add(vine(&line, &[0.7, r, r, r]), 0.1));
    }
    o.push(add(vine(&[h + v(0.6, -0.4, 1.4), h + v(-0.4, -1.1, 2.2), h + v(-1.5, -1.0, 2.1)], &[0.8, 0.7, r]), 0.12));
}

/// The church roof: rows of slates, some of them gone, gables of stone, a bell cote at the left end and a stone cross at the right one.
fn roof(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = roof_frame();
    let [len, wide, high] = SPAN;
    let (sn, cs) = { let k = high.hypot(wide); (wide / k, high / k) };
    let slope = high.hypot(wide);
    let thick = cfg.pick(0.34, 0.4);
    let slates = move |p: V3| {
        let q = l.local(p);
        // along the slope from the ridge down, and out of it
        let s = (high - q[2]) * cs + q[1].abs() * sn;
        let out = q[1].abs() * cs - (high - q[2]) * sn;
        let row = (s / 1.75).floor();
        let u = (q[0] + 0.9 * row + if q[1] > 0.0 { 0.7 } else { 0.0 }) / 1.8;
        let col = u.floor();
        let gone = (17.3 * row + 7.7 * col + 3.0 * q[1].signum()).sin() > 0.9;
        // each slate is thickest at its lower edge
        let lift = thick * (s / 1.75 - row) - if gone { 0.4 } else { 0.0 };
        let joint = 0.25 * bump((u - col).min(col + 1.0 - u) * 1.8, 0.28);
        let ends = q[0].abs() - len;
        0.75 * (out - lift + joint).max(ends).max(-q[2]).max(s - slope - 0.2)
    };
    let e = v(len + 1.6, wide + 1.8, 0.0);
    o.push(add(Func(slates, ROOF - e - UP * 2.0, ROOF + e + UP * (high + 2.4)), 0.05));
    // wall plate under the slates, a little narrower; the head is in it
    o.push(add(l.cuboid([0.0, 0.0, -0.5], [len - 0.6, wide - 1.0, 0.9], 0.15), 0.05));
    // torn stones hang from it
    for (x, y, w) in [(-9.0, -3.2, 0.9), (9.0, -4.4, 1.1), (7.0, -5.0, 0.8), (9.0, 0.5, 1.0), (-4.6, 4.8, 1.0), (4.8, 5.0, 0.9)] {
        o.push(add(l.cuboid_r([x, y, -1.5], [w, 0.8, 0.8], 0.15, rot(6.0 * w, 9.0 * y, 0.0)), 0.06));
    }
    // ridge stones
    o.push(add(l.cone([-len, 0.0, high], [len, 0.0, high], 0.62, 0.62), 0.1));
    for x in linspace(-8.0, 8.0, 9) {
        o.push(sub(Ring(l.p(x, 0.0, high), l.dir(1.0, 0.0, 0.0), 0.78, cfg.pick(0.18, 0.24)), 0.04));
    }
    // copings along both gables
    for s in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            o.push(add(l.cone([s * (len - 0.2), 0.0, high + 0.2], [s * (len - 0.2), y * wide, 0.3], 0.7, 0.7), 0.08));
        }
    }
    // bell cote: two posts, a gabled top, and the bell on its bar
    let c = Local::new(l.p(6.2, 0.0, high), l.r, 1.0);
    let post = cfg.pick(0.55, 0.65);
    o.push(add(c.cuboid([0.0, 0.0, -0.1], [2.9, 1.3, 0.8], 0.12), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(c.cuboid([2.2 * s, 0.0, 2.6], [post, 0.95, 2.7], 0.12), 0.05));
        o.push(add(c.cuboid_r([1.45 * s, 0.0, 5.9], [2.1, 1.25, 0.45], 0.12, rot(0.0, 32.0 * s, 0.0)), 0.08));
    }
    o.push(add(c.cone([-2.2, 0.0, 4.6], [2.2, 0.0, 4.6], 0.5, 0.5), 0.06));
    o.push(add(c.ell([0.0, 0.0, 5.6], [1.6, 1.0, 0.8]), 0.1));
    // the bell swings, for the roof is tipped
    let b = Local::new(c.p(0.0, 0.0, 4.5), l.r * rot(0.0, -16.0, 0.0), 1.0);
    o.push(add(b.disc([0.0, 0.0, 0.0], [0.0, 0.0, -1.7], 0.75, 0.95, 0.2), 0.08));
    o.push(add(b.disc([0.0, 0.0, -1.5], [0.0, 0.0, -2.5], 0.9, 1.35, 0.12), 0.1));
    o.push(add(b.sphere([0.0, 0.0, -2.7], 0.5), 0.05));
    // cross with a ring
    let k = Local::new(l.p(-8.2, 0.0, high), l.r, 1.0);
    let t = cfg.pick(0.45, 0.55);
    o.push(add(k.cuboid([0.0, 0.0, 0.3], [1.0, 0.95, 0.75], 0.12), 0.06));
    o.push(add(k.cuboid([0.0, 0.0, 2.6], [0.5, t, 2.4], 0.1), 0.05));
    o.push(add(k.cuboid([0.0, 0.0, 3.3], [1.7, t, 0.5], 0.1), 0.05));
    o.push(add(Ring(k.p(0.0, 0.0, 3.3), k.dir(0.0, 1.0, 0.0), 1.15, cfg.pick(0.3, 0.42)), 0.05));
}

/// Broad head with a pig's snout: one eye on the needle, the other one shut tight, tusks, and a row of clenched teeth.
fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    o.push(add(hide(l.ell([0.0; 3], [5.6, 5.0, 5.4]), 1.4, 0.15, SEED + 30), 0.6));
    o.push(add(l.ell([0.0, -2.6, -2.7], [4.5, 3.6, 2.7]), 0.7));
    // mouth, wide open sideways, with the teeth set back in it
    o.push(sub(l.ell([0.0, -6.0, -3.1], [3.3, 2.0, 0.95]), 0.15));
    o.push(add(l.ell([0.0, -2.9, -3.1], [3.25, 2.6, 1.1]), 0.05));
    let g = cfg.pick(0.13, 0.2);
    let bow = |x: f64| -2.9 - 2.6 * (1.0 - (x / 3.25).powi(2)).max(0.0).sqrt();
    let xs: &[f64] = cfg.choose(&[-2.0, -1.2, -0.4, 0.4, 1.2, 2.0], &[-1.7, -0.6, 0.6, 1.7]);
    for &x in xs {
        o.push(sub(l.cone([x, bow(x), -2.1], [x, bow(x), -4.1], g, g), 0.03));
    }
    let bite: Vec<[f64; 3]> = linspace(-2.6, 2.6, 9).map(|x| [x, bow(x), -3.1]).collect();
    o.push(sub(l.vine(&bite, &[g]), 0.03));
    // snout
    o.push(add(l.disc([0.0, -3.6, -0.5], [0.0, -6.9, -0.75], 1.9, 1.75, 0.3), 0.4));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([0.72 * s, -7.0, -0.7], [0.38, 0.5, 0.58]), 0.08));
        // tusks out of the lower jaw
        let tusk = [[2.9 * s, -4.6, -3.9], [3.7 * s, -6.0, -3.2], [3.8 * s, -6.4, -1.4], [3.3 * s, -6.2, 0.2]];
        o.push(add(l.vine(&tusk, &[0.85, 0.78, 0.6, cfg.pick(0.28, 0.42)]), 0.1));
        // ears hang out from under the roof
        o.push(add(l.vine(&[[4.6 * s, 0.6, 0.8], [6.6 * s, 0.2, 0.9], [8.6 * s, -0.4, -0.6]], &[1.4, 1.35, cfg.pick(0.4, 0.55)]), 0.3));
        o.push(sub(l.vine(&[[5.9 * s, -0.95, 0.8], [7.0 * s, -1.0, 0.5], [7.9 * s, -1.0, -0.2]], &[0.45, 0.5, 0.25]), 0.12));
    }
    // right eye: wide open, on the tailor's needle
    let look = l.r.inv(NEEDLE + UP * 3.0 - l.p(-2.2, -4.2, 1.7)).unit();
    o.push(sub(l.sphere([-2.3, -4.5, 1.6], 1.75), 0.25));
    o.extend(eye(cfg, &l, [-2.2, -3.9, 1.6], 1.6, [look[0], look[1] - 0.25, look[2]], [0.36, 0.36]));
    o.push(add(l.vine(&[[-4.4, -2.6, 2.7], [-2.9, -4.2, 3.9], [-0.9, -4.6, 4.0]], &[0.45, 0.62, 0.5]), 0.12));
    // left eye: squeezed shut, wrinkles from its corner, the brow pressed on it
    o.push(add(l.ell([2.3, -4.0, 1.5], [1.6, 1.0, 1.15]), 0.25));
    let c = cfg.pick(0.17, 0.25);
    o.push(sub(l.vine(&[[0.95, -4.8, 1.2], [2.2, -5.1, 1.55], [3.75, -4.1, 1.3]], &[c]), 0.05));
    for z in [2.0, 0.6] {
        o.push(sub(l.vine(&[[3.3, -4.35, 0.7 * 1.35 + 0.3 * z], [4.3, -3.4, z]], &[c]), 0.05));
    }
    o.push(add(l.vine(&[[0.8, -4.9, 2.5], [2.4, -4.8, 2.9], [4.2, -3.3, 2.5]], &[0.55, 0.7, 0.45]), 0.12));
    // a tear at the outer corner
    let r = cfg.pick(0.45, 0.55);
    o.push(add(l.sphere([3.7, -3.75, -0.2], r), 0.06));
    o.push(add(l.cone([3.7, -3.75, -0.1], [3.65, -3.75, 0.9], 0.8 * r, cfg.pick(0.25, 0.36)), 0.05));
    // coarse hair round the jaw
    let n = cfg.choose(15, 9);
    for i in 0..n {
        let a = (-172.0 + 164.0 * f64::from(i) / f64::from(n - 1)).to_radians();
        let (s, k) = a.sin_cos();
        let out = 2.0 + 0.6 * f64::from(i % 3);
        o.push(add(l.vine(&[[4.4 * k, -0.9, 4.5 * s], [5.4 * k, -1.6, 5.6 * s], [(5.2 + 0.4 * out) * k, -1.5, (5.2 + out) * s - 0.4]], &[1.0, 0.8, cfg.pick(0.3, 0.5)]), 0.15));
    }
}

/// The tailor in a waistcoat, with spectacles, a tape measure round his neck and pins in his cap.
fn man(o: &mut Vec<Op>, cfg: &Cfg) -> Joints {
    let (j, b) = person(cfg, &tailor(), Mouth::Shut, (0.05, 0.0), true);
    o.extend(b);
    let l = Local::new(j.head, j.rh, j.hs);
    let t = cfg.pick(0.24, 0.36);
    for s in [-1.0, 1.0] {
        o.push(add(l.vine(&[[0.3 * s, -1.9, 1.2], [0.85 * s, -1.85, 1.3], [1.4 * s, -1.4, 1.0]], &[t]), 0.08));
        o.push(add(l.ell([1.75 * s, 0.5, 0.0], [0.5, 1.2, 1.1]), 0.15)); // hair over the ears
        if !cfg.fdm {
            o.push(add(Ring(l.p(0.72 * s, -2.2, 0.05), l.dir(0.12 * s, -1.0, 0.0), 0.56 * l.s, 0.16), 0.03));
            o.push(add(l.vine(&[[1.25 * s, -2.05, 0.1], [1.75 * s, -1.2, 0.15], [1.95 * s, 0.0, 0.3]], &[0.18]), 0.04));
        }
    }
    // flat cap
    o.push(add(l.ell_r([0.0, 0.25, 1.75], [2.35, 2.45, 0.95], rot(-8.0, 0.0, 0.0)), 0.1));
    o.push(add(l.ell_r([0.0, -1.7, 1.6], [1.5, 1.15, cfg.pick(0.32, 0.42)], rot(10.0, 0.0, 0.0)), 0.08));
    o.push(add(l.sphere([0.0, 0.3, 2.75], 0.4), 0.06));
    // tape measure: over both shoulders, its ends down the chest
    let c = Local::new(j.chest, j.rc, j.s);
    let w = cfg.pick(0.36, 0.48);
    for (s, z) in [(-1.0, -2.6), (1.0, -1.2)] {
        o.push(add(curve(&[c.p(0.0, 1.6, 3.2), c.p(1.75 * s, 0.7, 3.3), c.p(1.7 * s, -1.5, 2.2), c.p(1.4 * s, -2.55, 0.5), c.p(1.3 * s, -2.3, z)], &[w]), 0.06));
    }
    // needle hand and patch hand: finger and thumb
    let f = cfg.pick(0.32, 0.45);
    for (h, d, e) in [(j.hand[-1.0], v(0.35, -0.5, 0.9), v(-0.6, -0.3, 1.0)), (j.hand[1.0], v(1.0, 0.15, 0.45), v(1.0, 0.15, -0.35))] {
        for (d, k) in [(d.unit(), 1.25), (e.unit(), 1.2)] {
            o.push(add(vine(&[h, h + d * 0.7, h + d * k], &[0.45, f, f]), 0.08));
        }
    }
    j
}

/// The light he sews by, big shears, a reel of thread.
fn tools(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(CANDLE, M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 0.5], 2.3, 2.6, 0.15), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 0.5), UP, 2.35, cfg.pick(0.34, 0.45)), 0.08));
    o.push(add(l.disc([0.0, 0.0, 0.2], [0.0, 0.0, 5.0], 1.2, 1.05, 0.2), 0.1));
    for a in linspace(0.0, 300.0, 6) {
        let (s, c) = (a + 13.0).to_radians().sin_cos();
        let z = 3.0 - 0.9 * (2.0 * a).to_radians().cos();
        o.push(add(l.cone([0.95 * c, 0.95 * s, 4.7], [1.15 * c, 1.15 * s, z], 0.36, 0.44), 0.1));
    }
    o.push(add(l.vine(&[[0.0, 0.0, 4.8], [0.0, 0.0, 6.0], [0.25, 0.0, 7.8]], &[0.5, 0.82, cfg.pick(0.3, 0.45)]), 0.06));

    // shears, half open on the floor
    let l = Local::new(SHEARS, rot(0.0, 0.0, 68.0), 1.0);
    for s in [-1.0, 1.0] {
        let m = rot(0.0, 0.0, 13.0 * s);
        let blade = Local::new(l.c, l.r * m, 1.0);
        o.push(add(blade.ell([0.35 * s, -3.0, 0.05 * s], [0.75, 3.6, cfg.pick(0.5, 0.6)]), 0.08));
        o.push(add(blade.cone([0.0, 0.0, 0.0], [-0.5 * s, 2.4, 0.0], 0.5, 0.45), 0.1));
        o.push(add(Ring(blade.p(-0.9 * s, 3.6, 0.0), UP, 1.15, cfg.pick(0.42, 0.52)), 0.08));
    }
    o.push(add(l.disc([0.0, 0.0, -0.5], [0.0, 0.0, 0.85], 0.62, 0.55, 0.12), 0.05));

    // reel, standing, with thread wound on it
    let l = Local::new(on(-4.6, -15.2, 0.5), M3::ID, 1.0);
    for z in [0.35, 3.4] {
        o.push(add(l.disc([0.0, 0.0, z - 0.42], [0.0, 0.0, z + 0.42], 1.6, 1.6, 0.12), 0.04));
    }
    let wound = |q: V3| 0.12 * (TAU * q[2] / 0.62).sin();
    o.push(add(Displace(l.disc([0.0, 0.0, 0.2], [0.0, 0.0, 3.5], 1.25, 1.25, 0.1), wound, 0.12), 0.04));
    let end = [on(-3.4, -15.5, 1.8), on(-2.5, -16.2, 1.0), on(-0.8, -16.6, 0.75), on(0.2, -17.8, 0.7), on(-1.2, -18.8, 0.7)];
    o.push(add(vine(&end, &[cfg.pick(0.34, 0.48)]), 0.06));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // what is cut out of the faces and the wall must not cut what comes near them
    wall(&mut o, cfg);
    head(&mut o, cfg);
    man(&mut o, cfg);
    o.push(floor(WIDE, flags(cfg)));
    rubble(&mut o);
    body(&mut o, cfg);
    breeches(&mut o, cfg);
    roof(&mut o, cfg);
    paws(&mut o, cfg);
    sewing(&mut o, cfg);
    tools(&mut o, cfg);
    o
}

/// Highest point of the bell cote over the top of the base.
const TOP: f64 = 51.3;

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdf::Prim;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// The parts with their boxes: far from a box, the distance to the box will do.
    struct Shape(Vec<(Op, V3, V3)>);

    impl Shape {
        fn new(o: Vec<Op>) -> Shape {
            Shape(o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect())
        }
        /// Added and cut in order, without the blends.
        fn at(&self, p: V3) -> f64 {
            self.0.iter().fold(1e3, |d: f64, (a, lo, hi)| {
                let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
                let near = if far > 1.5 { far } else { a.prim.at(p) };
                if a.cut { d.max(-near) } else { d.min(near) }
            })
        }
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    #[test]
    fn hands_and_feet_are_within_reach() {
        let (p, j) = (tailor(), tailor().solve());
        for s in [-1.0, 1.0] {
            for (name, a, b) in [("hand", j.hand[s], p.hand[s]), ("foot", j.ankle[s], p.ankle[s])] {
                assert!((a - b).len() < 0.05, "{name} {s} is {:.2} mm short", (a - b).len());
            }
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (l, h, r) = (head_frame(), patch_frame(), roof_frame());
        let j = tailor().solve();
        let k = Local::new(j.head, j.rh, j.hs);
        let points = [
            ("open eye", l.p(-2.2, -5.9, 1.6)),
            ("shut eye", l.p(2.3, -5.5, 1.5)),
            ("snout", l.p(0.0, -7.4, -0.6)),
            ("teeth", l.p(0.0, -5.9, -3.1)),
            ("left tusk", l.p(3.8, -7.3, -1.6)),
            ("right tusk", l.p(-3.8, -7.3, -1.6)),
            ("heart, right lobe", h.p(1.0, 0.6, 0.9)),
            ("heart, left lobe", h.p(-0.9, 0.7, 0.9)),
            ("heart, point", h.p(0.0, -1.4, 0.9)),
            ("tailor's right eye", k.p(-0.72, -2.7, 0.05)),
            ("tailor's nose", k.p(0.0, -3.0, -0.5)),
            ("needle", NEEDLE + v(-0.5, -1.0, 2.8)),
            ("fist at the waistband", LEFT[2] + v(0.0, -2.8, 0.0)),
            ("cross", r.p(-8.2, -0.9, SPAN[2] + 3.3)),
            ("bell", r.p(6.0, -1.6, SPAN[2] + 2.6)),
            ("candle", CANDLE + v(0.0, -1.6, 4.0)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 40.0, 240).map(|t| (t, o.at(*q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    #[test]
    fn tailor_touches_only_the_patch() {
        for cfg in both() {
            let (mut a, mut b) = (vec![], vec![]);
            man(&mut a, &cfg);
            body(&mut b, &cfg);
            head(&mut b, &cfg);
            breeches(&mut b, &cfg);
            paws(&mut b, &cfg);
            roof(&mut b, &cfg);
            let (a, b) = (Shape::new(a), Shape::new(b));
            let mut least = (f64::INFINITY, V3::default());
            for x in linspace(-14.0, 2.0, 33) {
                for y in linspace(-13.0, 6.0, 39) {
                    for z in linspace(1.8, 24.0, 45) {
                        let p = on(x, y, z);
                        if (p - HOLD).len() < 3.2 {
                            continue;
                        }
                        let d = a.at(p).max(0.0) + b.at(p).max(0.0);
                        if d < least.0 {
                            least = (d, p);
                        }
                    }
                }
            }
            assert!(least.0 > 0.8, "fdm {}: {:.2} mm at {:?}", cfg.fdm, least.0, least.1 - UP * H);
        }
    }

    #[test]
    fn height_and_outline() {
        let mut wrong = Vec::new();
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            let mut top: f64 = 0.0;
            for x in linspace(-12.0, 16.0, 57) {
                for y in linspace(-2.0, 7.0, 31) {
                    for z in linspace(50.0, 54.0, 41) {
                        if z > top && o.at(on(x, y, z)) < 0.0 {
                            top = z;
                        }
                    }
                }
            }
            if (top - TOP).abs() > 0.2 {
                wrong.push(format!("fdm {}: the top is at {top:.2}", cfg.fdm));
            }
            for a in linspace(0.0, 360.0, 241) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 54.0, 120) {
                    if o.at(on(24.6 * k, 24.6 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
