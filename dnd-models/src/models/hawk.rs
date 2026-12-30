//! Hawk (#1090), Tiny, 25 mm base: the falconer. The hawk stands on a stump in a feathered hat, a game bag on its hip and a
//! gauntlet over the end of its left wing. On the glove sits its mouse, hooded and belled as a falcon would be; a second
//! mouse waits on a block. The lure is a wedge of cheese with two feathers tied on. The mice are over life size so that they
//! print. Coordinates count z from the top of the base.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::plumage::Plume;
use crate::kits::sculpt::{disc, finish, ground, hull, ramp, spline, vine};
use crate::kits::{folk, place};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 10_908;
/// The trunk: middle and half axes (across, to the back, along), the way from tail to breast and the way to the back.
const TRUNK: (V3, V3) = (v(-1.5, 2.0, 11.6), v(2.9, 2.7, 4.6));
const RISE: V3 = v(0.0, -0.35, 0.936_75);
const BACK: V3 = v(0.0, 0.936_75, 0.35);
/// Middle of the skull and the way the bill points: past the mouse, chin up.
const SKULL: V3 = v(-1.2, -0.1, 18.3);
const GAZE: V3 = v(0.5, -0.86, 0.06);
/// Middle, radius and height of the stump.
const STUMP: (f64, f64, f64, f64) = (-1.5, 1.6, 3.9, 4.0);
/// Middle of the gloved fist.
const FIST: V3 = v(7.0, -3.6, 12.6);
/// Where the second mouse waits, and the height of its block.
const BLOCK: V3 = v(-5.0, -7.2, 2.6);

fn over(q: V3) -> V3 {
    q + UP * base_dims(DIAM).1
}

/// Small feather of the body, lying along `flow` on a surface with the normal n.
fn small(cfg: &Cfg, p: V3, flow: V3, n: V3, len: f64, w: f64) -> Plume {
    let mut q = Plume::new(p - flow * (0.25 * len), flow + n * 0.16, n, len, w, cfg.pick(0.32, 0.5));
    (q.cup, q.shaft, q.taper) = (0.3 * w, (cfg.pick(0.12, 0.0), 0.2), 1.6);
    q
}

/// Barred flight feather or covert, turned about its shaft by `roll` to overlap the next one.
fn quill(cfg: &Cfg, root: V3, way: V3, face: V3, (len, wide): (f64, f64), roll: f64) -> Op {
    let mut q = Plume::new(root, way, face, len, wide, cfg.pick(0.36, 0.52));
    (q.sag, q.barbs, q.bars) = (0.15, cfg.pick(0.04, 0.0), (cfg.pick(0.06, 0.09), 1.7));
    add(q.rolled(roll), 0.08)
}

/// Trunk in rows of feathers, and the tail.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let (c, r) = (over(TRUNK.0), TRUNK.1);
    let m = basis(RISE, BACK);
    o.push(add(Ellipsoid(c, r, m), 0.4));
    for i in 0..7 {
        let a = (f64::from(i) - 3.0) / 3.0;
        let root = c + v(0.9 * a, 2.0, -2.6);
        o.push(quill(cfg, root, v(0.26 * a, 0.42, -0.87), v(0.5 * a, 0.86, 0.42), (5.3 - 0.5 * a * a, 0.75), 0.18));
    }
    let mut g = Rng::new(SEED);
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
            let mut q = small(cfg, c + m * s.zip(r, |x, y| x * y), flow, normal, 2.1 * g.uniform(0.9, 1.12), 0.66);
            if normal[1] < 0.0 {
                q.bars = (cfg.pick(0.06, 0.08), 0.8); // the barred breast
            }
            o.push(add(q, 0.08));
        }
    }
}

/// The right wing, folded: flight feathers below three rows of coverts.
fn folded_wing(o: &mut Vec<Op>, cfg: &Cfg) {
    // x out, b toward the back, a up along the trunk
    let at = |x: f64, b: f64, a: f64| over(TRUNK.0) - v(x, 0.0, 0.0) + BACK * b + RISE * a;
    let (way, face) = (-RISE + v(0.13, 0.0, 0.0), v(-1.0, 0.05, 0.15));
    o.push(add(Ellipsoid(at(2.7, -0.4, -0.15), v(0.95, 2.4, 4.0), basis(-way, BACK)), 0.3));
    // shoulder and the bend of the wing
    o.push(add(Tube::new(&[at(2.1, 0.0, 3.5), at(2.9, -0.9, 3.1), at(3.05, -1.75, 1.9)], &[1.2, 1.0, 0.8], true), 0.4));
    // roots at the front and rear end, how far out, how many, length, half width
    let rows = [
        (at(3.15, -2.6, 0.4), at(3.05, 1.1, 0.65), 0.0, 7, 6.0, 0.68),
        (at(3.15, -2.55, 0.8), at(2.95, 1.15, 1.4), 0.3, 7, 3.7, 0.65),
        (at(3.1, -2.3, 1.45), at(2.8, 1.0, 2.25), 0.55, 6, 2.5, 0.62),
        (at(3.0, -2.0, 2.2), at(2.6, 0.7, 3.1), 0.75, 5, 1.8, 0.6),
    ];
    for (k, (front, rear, out, n, len, wide)) in rows.into_iter().enumerate() {
        for t in linspace(0.0, 1.0, n) {
            // the rear flight feathers end above the tail
            let len = if k == 0 { len * (1.0 - 0.16 * t) } else { len };
            o.push(quill(cfg, front.lerp(rear, t) + face * out, way + BACK * (0.06 * t), face, (len, wide), 0.2));
        }
    }
}

/// The left wing, bent and held out like a falconer's arm, with the gauntlet over its end.
fn gloved_wing(o: &mut Vec<Op>, cfg: &Cfg) {
    let (shoulder, elbow, wrist) = (over(v(0.7, 1.6, 14.2)), over(v(4.4, 3.5, 11.5)), over(v(6.6, 0.2, 12.1)));
    let down = v(0.0, 0.1, -1.0);
    o.push(add(Tube::new(&[shoulder, elbow, wrist], &[1.25, 0.95, 0.85], true), 0.3));
    let (upper, fore) = ((elbow - shoulder).cross(down).unit(), (wrist - elbow).cross(down).unit());
    for t in linspace(0.2, 0.85, 4) {
        o.push(quill(cfg, shoulder.lerp(elbow, t), down, upper, (4.6, 0.7), 0.2));
    }
    for t in linspace(0.0, 0.85, 6) {
        o.push(quill(cfg, elbow.lerp(wrist, t), down + v(0.06 * t, 0.0, 0.0), fore, (5.6 - 0.7 * t, 0.68), 0.2));
    }
    // two rows of coverts on both faces
    for f in [-1.0, 1.0] {
        for (n, len, out) in [(5, 3.0, 0.4), (4, 1.9, 0.7)] {
            for t in linspace(0.0, 0.8, n) {
                o.push(quill(cfg, elbow.lerp(wrist, t) + fore * (f * out), down, fore * f, (len, 0.64), 0.2 * f));
            }
            for t in linspace(0.3, 0.9, 4) {
                o.push(quill(cfg, shoulder.lerp(elbow, t) + upper * (f * (out + 0.1)), down, upper * f, (0.9 * len, 0.64), 0.2 * f));
            }
        }
    }

    // the gauntlet: a flared cuff with a seam and a tassel, and a fist, thumb on top
    let fist = over(FIST);
    let (mouth, neck) = (over(v(6.5, 0.9, 12.0)), over(v(6.9, -2.1, 12.5)));
    let run = (neck - mouth).unit();
    o.push(add(disc(mouth, neck, 2.15, 1.3, 0.15), 0.1));
    o.push(add(Ring(mouth + run * 0.2, run, 2.0, cfg.pick(0.28, 0.38)), 0.05));
    o.push(add(Ring(mouth + run * 1.0, run, 1.88, cfg.pick(0.16, 0.24)), 0.04));
    let low = mouth + run * 0.2 - UP * 2.1;
    o.push(add(Cone(low + UP * 0.3, low - UP * 0.9, cfg.pick(0.26, 0.5), cfg.pick(0.26, 0.5)), 0.08));
    o.push(add(Cone(low - UP * 0.8, low - UP * 2.0, 0.42, 0.62), 0.08));
    o.push(add(Ellipsoid(fist, v(1.4, 1.5, 1.5), M3::ID), 0.3));
    o.push(add(Cone(neck, fist, 1.3, 1.3), 0.3));
    for z in [1.0, 0.33, -0.34, -1.0] {
        let finger = [(1.3, -0.2), (1.05, -1.3), (-0.2, -1.6), (-1.15, -0.9)].map(|(x, y)| fist + v(x, y, z));
        o.push(add(vine(&finger, &[0.46, 0.5, 0.48, 0.44]), 0.06));
    }
    o.push(add(vine(&[fist + v(-1.0, 0.5, 0.8), fist + v(-0.9, -0.6, 1.2), fist + v(-0.4, -1.5, 1.3)], &[0.55, 0.52, 0.48]), 0.08));
}

/// Feathered thighs, scaled shanks, toes with claws on the stump.
fn legs(o: &mut Vec<Op>, cfg: &Cfg) {
    for s in [-1.0, 1.0] {
        let at = |x: f64, y: f64, z: f64| over(v(TRUNK.0[0] + s * x, y, z));
        let (hip, knee, foot) = (at(1.4, 2.0, 9.2), at(1.8, 0.8, 7.0), at(1.85, 1.6, STUMP.3 + 0.55));
        o.push(add(Cone(hip, knee, 1.65, 0.95), 0.4));
        let down = (knee - hip).unit();
        for (row, t) in [0.85, 0.45].into_iter().enumerate() {
            for i in 0..8 {
                let a = TAU * (f64::from(i) + 0.5 * row as f64) / 8.0;
                let n = v(a.sin(), -a.cos(), 0.0).perp(down);
                o.push(add(small(cfg, hip.lerp(knee, t) + n * (1.6 - 0.7 * t), down, n, 1.8, 0.55), 0.08));
            }
        }
        o.push(add(Cone(knee, foot, 0.68, 0.6), 0.15));
        for t in linspace(0.45, 0.85, 3) {
            o.push(add(Ring(knee.lerp(foot, t), (foot - knee).unit(), 0.54, cfg.pick(0.2, 0.28)), 0.06));
        }
        o.push(add(Sphere(foot, 0.75), 0.15));
        for (deg, l) in [(-34.0, 1.8), (0.0, 2.1), (34.0, 1.8), (180.0, 1.3)] {
            let a = f64::to_radians(deg + 9.0 * s);
            let d = v(a.sin(), -a.cos(), 0.0);
            let end = foot + d * l - UP * 0.15;
            o.push(add(vine(&[foot, foot + d * (0.5 * l) + UP * 0.05, end], &[0.58, 0.52, 0.48]), 0.1));
            o.push(add(vine(&[end, end + d * 0.6 + UP * 0.1, end + d * 0.95 - UP * 0.4], &[0.42, 0.36, cfg.pick(0.24, 0.42)]), 0.04));
        }
    }
}

/// Neck under pointed hackles, and the head: a short hooked bill, lids half shut, very sure of its mouse.
fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let line = spline(&[over(v(-1.5, 1.0, 14.2)), over(v(-1.4, 0.4, 16.2)), over(SKULL)], 6);
    let girth = ramp(&[2.25, 1.9, 1.6], line.len());
    o.push(add(Tube::new(&line, &girth, true), 0.3));
    for (row, (i, n, len)) in [(3, 13, 2.5), (6, 12, 2.3), (9, 11, 2.0)].into_iter().enumerate() {
        let along = (line[i + 1] - line[i - 1]).unit();
        let m = basis(along, v(0.0, 1.0, 0.0));
        for j in 0..n {
            let a = TAU * (f64::from(j) + 0.5 * (row % 2) as f64) / f64::from(n);
            let out = m * v(a.sin(), a.cos(), 0.0);
            let mut q = small(cfg, line[i] + out * girth[i], -along, out, len, 0.52);
            q.taper = 2.6;
            o.push(add(q, 0.08));
        }
    }

    // x to its left, y up, z along the bill
    let l = Local { c: over(SKULL), r: basis(GAZE, UP), s: 1.0 };
    o.push(add(l.ball(v(0.0, 0.0, 0.0), v(1.8, 1.65, 1.95)), 0.25));
    o.push(add(l.cone(v(0.0, -0.15, 1.2), v(0.0, -0.1, 2.5), 1.2, 0.85), 0.2));
    o.push(add(Ring(l.p(v(0.0, -0.12, 2.2)), l.r.0[2], 0.76, cfg.pick(0.25, 0.32)), 0.08)); // edge of the cere
    let hook = [v(0.0, -0.05, 2.4), v(0.0, -0.3, 3.4), v(0.0, -1.05, 4.0), v(0.0, -1.95, 3.85)].map(|q| l.p(q));
    o.push(add(vine(&hook, &[0.86, 0.72, 0.52, cfg.pick(0.28, 0.45)]), 0.08));
    o.push(add(l.cone(v(0.0, -1.0, 0.8), v(0.0, -1.1, 3.0), 0.68, 0.42), 0.08)); // lower bill
    for s in [-1.0, 1.0] {
        // the gape, its corner drawn up
        let gape = [v(1.32 * s, -0.5, 1.0), v(1.02 * s, -0.75, 1.9), v(0.68 * s, -0.75, 3.1)].map(|q| l.p(q));
        o.push(sub(vine(&gape, &[cfg.pick(0.16, 0.22), cfg.pick(0.18, 0.24), 0.13]), 0.04));
        o.push(sub(l.ball(v(0.8 * s, 0.25, 2.65), v(0.26, 0.2, 0.34)), 0.03)); // nostril
        let eye = v(1.25 * s, 0.3, 1.0);
        o.push(add(l.sphere(eye, 0.68), 0.05));
        o.push(sub(l.sphere(eye + v(0.42 * s, -0.14, 0.5), cfg.pick(0.23, 0.28)), 0.02));
        o.push(add(l.ball(eye + v(0.06 * s, 0.36, 0.04), v(0.78, 0.36, 0.82)), 0.03)); // lid
        let brow = [v(0.6 * s, 0.68, 1.95), v(1.38 * s, 0.86, 1.2), v(1.8 * s, 0.6, 0.1)].map(|q| l.p(q));
        o.push(add(vine(&brow, &[0.3, 0.36, 0.28]), 0.08));
    }

    // the hat: a tall crown, the brim turned up behind and drawn out to a point over the bill
    o.push(add(l.ball(v(0.0, 1.35, -0.45), v(1.65, 1.55, 1.75)), 0.08));
    let t = cfg.pick(0.62, 0.9);
    o.push(add(FlatCone::new(l.p(v(0.0, 1.25, -0.2)), l.p(v(0.0, 1.4, 3.1)), 1.85, 0.4, t, l.r.0[0]).rounded(0.2), 0.08));
    let brim = [v(1.5, 1.3, 1.0), v(1.95, 1.4, -0.4), v(1.3, 1.75, -1.75), v(0.0, 2.0, -2.25), v(-1.3, 1.75, -1.75), v(-1.95, 1.4, -0.4), v(-1.5, 1.3, 1.0)];
    o.push(add(vine(&brim.map(|q| l.p(q)), &[0.36, 0.48, 0.52, 0.55, 0.52, 0.48, 0.36]), 0.12));
    // one of its own feathers in it
    let mut q = Plume::new(l.p(v(1.35, 1.4, -0.1)), l.r * v(0.22, 0.72, -0.66), l.r * v(1.0, 0.0, 0.33), 5.2, 0.8, cfg.pick(0.38, 0.52));
    (q.sag, q.barbs, q.bars) = (0.35, cfg.pick(0.05, 0.0), (cfg.pick(0.06, 0.09), 1.5));
    o.push(add(q, 0.1));
}

/// Wedge of cheese round c, its back along the third axis of m and its holes on both sides: half thickness, size.
fn cheese(o: &mut Vec<Op>, c: V3, m: M3, thick: f64, s: f64) {
    let n = [v(1.0, 0.0, 0.0), v(-1.0, 0.0, 0.0), v(0.0, 0.87, 0.5), v(0.0, -0.87, 0.5), v(0.0, 0.0, -1.0)].map(|q| m * q);
    o.push(add(hull(c, &n, &[thick, thick, 0.75 * s, 0.75 * s, 0.75 * s], 2.2 * s), 0.06));
    for (y, z, r) in [(0.5, -0.25, 0.32), (-0.4, 0.15, 0.27), (0.1, 0.75, 0.2)] {
        for x in [-1.0, 1.0] {
            o.push(sub(Sphere(c + m * v(x * (thick + 0.1), x * y * s, z * s), r * s), 0.03));
        }
    }
}

/// Strap across the breast and the game bag on the right hip, cheese in it.
fn bag(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = over(TRUNK.0);
    let skin = Ellipsoid(c, TRUNK.1, basis(RISE, BACK));
    let n = v(0.7, 0.0, -0.714).unit();
    let half = cfg.pick(0.5, 0.6);
    let strap = move |p: V3| {
        let e = skin.at(p);
        0.85 * (e - 0.8).max(-0.4 - e).max(((p - c).dot(n) + 0.68).abs() - half)
    };
    let (lo, hi) = skin.bbox();
    o.push(add(Func(strap, lo - V3::splat(0.9), hi + V3::splat(0.9)), 0.05));
    let b = over(v(-4.7, -1.3, 8.7));
    o.push(add(vine(&[over(v(-3.0, -0.6, 10.7)), over(v(-3.8, -1.0, 10.3)), b + v(0.2, 0.2, 1.0)], &[half; 3]), 0.08));
    o.push(add(Cuboid(b, v(1.0, 1.4, 1.4), 0.4, M3::ID), 0.1));
    o.push(add(Ellipsoid(b + v(0.0, 0.0, -0.8), v(1.15, 1.6, 0.95), M3::ID), 0.25));
    cheese(o, b + v(-0.05, -0.1, 1.75), rot(12.0, 0.0, 0.0), cfg.pick(0.55, 0.65), 1.0);
    // flap with its button on the outside
    let flap = b + v(-0.95, 0.0, 0.0);
    o.push(add(FlatCone::new(flap + UP * 0.8, flap - UP * 0.25, 1.15, 0.6, cfg.pick(0.5, 0.7), v(0.0, 1.0, 0.0)).rounded(0.15), 0.04));
    o.push(add(Sphere(flap + v(-0.25, 0.0, -0.4), cfg.pick(0.27, 0.38)), 0.03));
}

/// A mouse under a falcon's hood with a plume: feet at c, turned by `deg`.
fn mouse(o: &mut Vec<Op>, cfg: &Cfg, c: V3, deg: f64, s: f64, tail: &[[f64; 3]]) -> place::Local {
    let l = place::Local::new(c, rot(0.0, 0.0, deg), s);
    o.extend(folk::mouse(cfg, &l, tail));
    o.push(add(l.ell([0.0, -0.03, 1.53], [0.66, 0.72, 0.57]), 0.03));
    for x in [-1.0, 1.0] {
        o.push(add(l.sphere([0.42 * x, -0.4, 1.62], 0.25), 0.04)); // the hood's bulges over the eyes
    }
    let r = cfg.pick(0.17, 0.32);
    o.push(add(l.cone([0.0, 0.0, 1.9], [0.0, 0.02, 2.3], 0.24, 0.24), 0.05));
    for (x, y, z) in [(0.0, 0.35, 3.15), (-0.42, 0.2, 2.9), (0.42, 0.2, 2.9)] {
        o.push(add(l.vine(&[[0.0, 0.02, 2.2], [0.5 * x, 0.35 * y, 0.5 * (2.2 + z) + 0.05], [x, y, z]], &[r, r + 0.03, r - 0.02]), 0.04));
    }
    l
}

/// The mouse on the glove, its jesses over the fist and a bell on one of them.
fn flyer(o: &mut Vec<Op>, cfg: &Cfg) {
    let tail = [[0.0, 0.7, 0.3], [0.75, 1.15, 0.15], [1.35, 0.9, -0.6], [1.45, 0.65, -1.5]];
    mouse(o, cfg, over(FIST) + v(0.0, 0.1, 1.38), 16.0, 1.5, &tail);
    let r = cfg.pick(0.26, 0.42);
    let f = over(FIST);
    for (x, low) in [(-0.45, -2.6), (0.6, -2.0)] {
        o.push(add(vine(&[f + v(x, -0.7, 1.5), f + v(x, -1.9, 1.35), f + v(x, -2.25, 0.1), f + v(x, -2.2, low)], &[r; 4]), 0.04));
    }
    let bell = f + v(0.6, -2.2, -2.4);
    o.push(add(Sphere(bell, 0.68), 0.05));
    o.push(sub(Cuboid(bell - UP * 0.6, v(0.6, cfg.pick(0.12, 0.18), 0.45), 0.05, M3::ID), 0.02));
}

/// Stump, the second mouse on its block, the lure with its line, and grass.
fn scene(o: &mut Vec<Op>, cfg: &Cfg) {
    let h = base_dims(DIAM).1;
    let (sx, sy, r, top) = STUMP;
    let bark = move |p: V3| {
        let (x, y, z) = (p[0] - sx, p[1] - sy, p[2] - h);
        let (q, a) = (x.hypot(y), y.atan2(x));
        let roots = 1.1 * (-z.max(0.0) / 0.9).exp() * (0.55 + 0.45 * (5.0 * a + 0.6).cos());
        let ridges = 0.12 * (17.0 * a + 1.3 * (1.1 * z).sin()).sin();
        // year rings on the cut
        let ring = 0.08 * (TAU * (x - 0.3).hypot(y + 0.2) / 0.85).sin();
        0.75 * (q - r - roots - ridges).max(z - top - ring)
    };
    o.push(add(Func(bark, over(v(sx - r - 1.4, sy - r - 1.4, -0.5)), over(v(sx + r + 1.4, sy + r + 1.4, top + 0.2))), 0.15));

    let at = |z: f64| over(BLOCK.with_z(z));
    o.push(add(disc(at(-0.3), at(0.8), 1.9, 0.95, 0.12), 0.15));
    o.push(add(disc(at(0.6), at(BLOCK[2]), 0.85, 1.75, 0.12), 0.1));
    o.push(add(Ring(at(1.0), UP, 1.05, cfg.pick(0.24, 0.32)), 0.04));
    let tail = [[0.0, 0.7, 0.3], [-0.85, 1.0, 0.1], [-1.4, 0.6, -0.6], [-1.45, 0.4, -1.5]];
    mouse(o, cfg, at(BLOCK[2] - 0.05), -22.0, 1.35, &tail);

    // the lure: cheese that flies, on a line
    let c = over(v(2.4, -7.6, 1.45));
    let m = rot(0.0, 0.0, 62.0);
    cheese(o, c, m, 1.0, 1.75);
    for s in [-1.0, 1.0] {
        let root = c + m * v(0.75 * s, 0.35, 0.3);
        let mut q = Plume::new(root, m * v(0.62 * s, 0.35, 0.75), m * v(-0.75 * s, 0.0, 0.62), 3.4, 0.75, cfg.pick(0.38, 0.52));
        (q.barbs, q.bars) = (cfg.pick(0.05, 0.0), (cfg.pick(0.06, 0.09), 1.3));
        o.push(add(q, 0.08));
    }
    let r = cfg.pick(0.32, 0.48);
    let line = [c + m * v(0.0, -1.4, -0.7), over(v(5.0, -8.0, 0.4)), over(v(7.6, -7.0, 0.4)), over(v(8.0, -4.9, 0.4)), over(v(6.2, -4.6, 0.45)), over(v(6.3, -6.2, 0.8))];
    o.push(add(vine(&line, &[r; 6]), 0.05));

    let mut g = Rng::new(SEED + 1);
    for (x, y) in [(8.2, 4.6), (4.6, 8.6), (-9.0, 4.2), (-9.2, -2.2), (9.6, 0.4)] {
        for _ in 0..cfg.choose(5, 3) {
            let root = over(v(x + g.uniform(-0.5, 0.5), y + g.uniform(-0.5, 0.5), -0.1));
            let lean = v(g.uniform(-0.7, 0.7), g.uniform(-0.7, 0.7), 0.0);
            let tall = g.uniform(1.5, 2.5);
            o.push(add(vine(&[root, root + lean * 0.3 + UP * (0.55 * tall), root + lean + UP * tall], &[0.42, 0.36, cfg.pick(0.22, 0.42)]), 0.08));
        }
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let soil = heightfield(Style::Earth, SEED);
    let mut o = vec![ground(h, r_top, 1.6, soil)];
    scene(&mut o, cfg);
    body(&mut o, cfg);
    legs(&mut o, cfg);
    bag(&mut o, cfg);
    folded_wing(&mut o, cfg);
    gloved_wing(&mut o, cfg);
    head(&mut o, cfg);
    flyer(&mut o, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    // the top of the hat's crown, not its feather
    figure(finish(cfg, DIAM, 0.09, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", SKULL[2] + 2.9)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}
