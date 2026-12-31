//! Befana (#2749), Medium, 25 mm base: the old woman of Italian folklore who flies on her broom on the eve of Epiphany, comes down
//! the chimney and fills the children's stockings with sweets, or with coal.
//! This year she does not fit. The scene is a house cut down to its chimney: above the strip of roof she is stuck to the waist, chin on
//! her fist; below, in the fireplace, hang her legs. One boot has dropped, her big toe looks out of the stocking, and the cat has seen it.
//! She faces -y. Broom, sweets and wine are at x > 0; sack, coal and cat at x < 0.
use crate::bases::base_dims;
use crate::geom::{rot, smoothstep, v, M3, UP, V3};
use crate::kits::legends::{eye, floor, hide};
use crate::kits::lumberwoods::{cat_head, paw, sitter};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::sculpt::finish;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Op, Prim, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2749;
const HEAD: V3 = v(0.0, 0.2, 25.0);
/// The head leans on the right fist.
const FORWARD: V3 = v(0.06, -1.0, -0.14);
const CROWN: V3 = v(-0.16, 0.0, 1.0);
/// Left shoulder; the right one is mirrored.
const SHOULDER: V3 = v(2.7, 1.6, 21.3);
/// Right elbow, on the rim of the chimney, and the fist under the cheek.
const ELBOW: V3 = v(-3.5, -0.4, 17.5);
const FIST: V3 = v(-2.15, -0.9, 22.5);
/// Left hand, round the broom, and the length of upper arm and forearm.
const GRIP: V3 = v(7.1, -1.2, 19.6);
const ARM: [f64; 2] = [4.3, 3.9];
/// Foot of the broomstick.
const STICK: V3 = v(8.6, -2.2, 0.3);
/// Knee and ankle of the booted left leg and of the right one.
const LEGS: [[V3; 2]; 2] = [[v(1.4, 0.8, 8.6), v(1.6, -0.9, 3.9)], [v(-1.4, 0.6, 8.6), v(-1.5, -1.7, 4.6)]];
/// Fireplace: middle of its arch (x = 0) and half its width.
const ARCH: f64 = 4.6;
const OPEN: f64 = 3.5;
const CAT: V3 = v(-5.5, -5.9, 0.45);
const SACK: V3 = v(-3.6, 4.9, 19.4);
/// Highest point: the twigs of the broom.
const TOP: f64 = 29.1;

fn mirror(q: V3, s: f64) -> V3 {
    v(q[0] * s, q[1], q[2])
}

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, CROWN), 1.0)
}

/// The boot she still has, at a right angle to the shin.
fn boot_frame(at: &Local) -> Local {
    Local::new(at.at(LEGS[0][1]), rot(-16.0, 0.0, 12.0), 1.0)
}

/// Bare toe up, in the right stocking.
fn foot_frame(at: &Local) -> Local {
    Local::new(at.at(LEGS[1][1]), facing(v(-0.05, -1.0, 0.3), UP), 1.0)
}

fn cat_frames(at: &Local) -> (Local, Local) {
    let l = Local::new(at.at(CAT), facing(v(1.0, 0.25, 0.0), UP), 0.52);
    (l, Local::new(l.p(0.0, -0.8, 9.1), facing(v(0.93, -0.36, 0.08), UP), 0.5))
}

/// z along the broom, upward from the hand.
fn broom_frame(at: &Local) -> Local {
    let d = (GRIP - STICK).unit();
    Local::new(at.at(GRIP), M3([v(0.0, 1.0, 0.0).cross(d).unit(), d.cross(v(0.0, 1.0, 0.0).cross(d).unit()), d]), 1.0)
}

/// Walls of brick: a block with its joints sunk in.
fn bricks(cfg: &Cfg, at: &Local, c: [f64; 3], e: [f64; 3]) -> impl Prim {
    let (m, h) = (at.at(V3(c)), V3(e));
    let (deep, wide) = (cfg.pick(0.24, 0.3), cfg.pick(0.24, 0.34));
    let relief = move |p: V3| {
        let q = p - m;
        let row = (q[2] / 1.3).floor();
        let along = if q[1].abs() - h[1] > q[0].abs() - h[0] { q[0] } else { q[1] };
        let near = |x: f64, step: f64| (x / step - (x / step).round()).abs() * step;
        let joint = near(q[2], 1.3).min(near(along + 0.7 + 1.35 * row.rem_euclid(2.0), 2.7));
        deep * (1.0 - smoothstep(0.4 * wide, wide, joint))
    };
    Displace(Cuboid(m, h, 0.2, M3::ID), relief, 0.3)
}

/// Floor of square terracotta tiles, laid slantwise.
fn tiles(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = cfg.pick(0.26, 0.4);
    o.push(floor(DIAM, move |x, y| {
        let near = |a: f64| ((a / 3.1) - (a / 3.1).round()).abs() * 3.1;
        let (a, b) = (0.7071 * (x + y) + 1.2, 0.7071 * (x - y) + 0.4);
        0.12 + 0.36 * smoothstep(0.35 * w, w, near(a).min(near(b)))
    }));
}

/// Fireplace with its arch, chimney breast and mantelpiece, and the coal under her feet.
fn hearth(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(bricks(cfg, at, [0.0, 2.0, 4.6], [6.2, 3.5, 4.8]), 0.0));
    o.push(add(bricks(cfg, at, [0.0, 2.2, 11.2], [5.0, 3.2, 2.4]), 0.0));
    o.push(sub(at.cuboid([0.0, 0.5, 2.5], [OPEN, 2.9, 2.1], 0.1), 0.05));
    o.push(sub(at.disc([0.0, -2.4, ARCH], [0.0, 3.4, ARCH], OPEN, OPEN, 0.1), 0.05));
    // bricks of the arch, on edge
    let r = cfg.pick(0.14, 0.2);
    for i in 0..9 {
        let (s, c) = (-1.4 + 2.8 * i as f64 / 8.0_f64).sin_cos();
        let q = |r: f64| [r * s, -1.5, ARCH + r * c];
        o.push(sub(at.cone(q(OPEN - 0.2), q(OPEN + 1.1), r, r), 0.04));
    }
    o.push(add(at.cuboid([0.0, 1.6, 9.3], [6.8, 4.4, 0.5], 0.15), 0.05));
    o.push(add(at.cuboid([0.0, 1.7, 8.75], [6.45, 3.9, 0.35], 0.15), 0.05));
    let mut g = Rng::new(SEED);
    for i in 0..14 {
        let (x, y) = (-2.6 + 5.2 * f64::from(i % 5) / 4.0, 0.0 + 1.1 * f64::from(i / 5));
        let (e, t) = (g.uniform(0.6, 0.85), rot(g.uniform(0.0, 90.0), g.uniform(0.0, 90.0), g.uniform(0.0, 90.0)));
        o.push(add(at.cuboid_r([x + g.uniform(-0.2, 0.2), y, 0.75], [e, 0.8 * e, 0.75 * e], 0.12, t), 0.03));
    }
}

/// The strip of roof round the chimney: rows of half-round tiles, and snow.
fn roof(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.p(0.0, 0.9, 13.2), rot(17.0, 0.0, 0.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [7.5, 5.2, 0.5], 0.12), 0.05));
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let x = -6.7 + 13.4 * i as f64 / (n - 1) as f64;
        for y in [-1.7, 1.75, 5.2] {
            // each tile lies on the one below it
            let r = cfg.pick(0.62, 0.78);
            o.push(add(l.disc([x, y, 0.42], [x, y - 3.45, 0.62], r, 1.12 * r, 0.1), 0.03));
        }
    }
    for (i, (x, y, rx, ry)) in [(-5.9, 1.6, 1.5, 2.7), (5.9, 2.2, 1.5, 2.5), (-3.6, -2.6, 2.5, 1.0), (2.2, -2.5, 1.9, 0.9)].into_iter().enumerate() {
        o.push(add(hide(l.ell([x, y, 1.15], [rx, ry, 0.75]), 1.2, 0.12, SEED + 1 + i as u64), 0.25));
    }
}

/// Chimney above the roof, with a projecting rim.
fn chimney(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(bricks(cfg, at, [0.0, 2.3, 13.8], [4.2, 3.1, 2.4]), 0.0));
    o.push(add(at.cuboid([0.0, 2.3, 15.95], [4.9, 3.75, 0.7], 0.18), 0.05));
    let r = cfg.pick(0.13, 0.2);
    for x in [-3.2, -1.0, 1.2, 3.4] {
        o.push(sub(at.cone([x, -1.5, 15.2], [x, -1.5, 16.7], r, r), 0.04));
    }
    o.push(add(hide(at.ell([3.9, 3.6, 16.6], [1.1, 2.3, 0.65]), 1.0, 0.1, SEED + 6), 0.2)); // snow
}

/// One stocking on the mantelpiece on each side: coal at x < 0, sweets at x > 0.
fn stockings(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    for s in [-1.0, 1.0] {
        let l = Local::new(at.p(5.1 * s, -3.45, 8.9), M3::ID, 1.0);
        o.push(add(l.vine(&[[0.0, 0.0, 0.0], [0.0, 0.0, -2.1], [0.35 * s, 0.0, -3.1], [1.5 * s, 0.0, -3.4]], &[0.95, 0.85, 0.88, 0.72]), 0.08));
        o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 0.75], 1.16, 1.22, 0.15), 0.05));
        o.push(add(Ring(l.p(1.15 * s, 0.0, -3.32), l.dir(s, 0.0, -0.25), 0.72, cfg.pick(0.2, 0.28)), 0.05)); // seam of the toe
        if s < 0.0 {
            for (i, (x, y, z)) in [(-0.5, 0.0, 1.0), (0.55, -0.1, 0.95), (0.0, 0.1, 1.5)].into_iter().enumerate() {
                let a = 31.0 * i as f64;
                o.push(add(l.cuboid_r([x, y, z], [0.62, 0.55, 0.5], 0.1, rot(20.0 + a, 35.0, 2.0 * a)), 0.03));
            }
            // patch
            o.push(add(l.cuboid([0.0, -0.72, -1.7], [0.5, 0.35, 0.5], 0.1), 0.03));
        } else {
            o.push(add(l.sphere([-0.5, -0.1, 1.0], 0.68), 0.03));
            o.push(add(l.sphere([0.45, -0.15, 1.15], 0.72), 0.03));
            // wrapped sweet
            let w = cfg.pick(0.32, 0.45);
            for d in [-1.0, 1.0] {
                o.push(add(l.cone([0.45, -0.15, 1.15], [0.45 + 1.1 * d, -0.3, 1.15 + 0.35 * d], 0.3, 1.2 * w), 0.05));
            }
            for z in cfg.choose(vec![-0.8, -1.5, -2.2], vec![-0.9, -2.0]) {
                o.push(add(Ring(l.p(0.0, 0.0, z), UP, 0.82, cfg.pick(0.22, 0.3)), 0.05));
            }
        }
    }
}

/// Boot in the frame of an ankle: shaft up +z, toe toward -y.
fn boot(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.push(add(l.cone([0.0, 0.1, 1.5], [0.0, 0.0, -0.2], 1.05, 0.88), 0.1));
    o.push(add(Ring(l.p(0.0, 0.1, 1.75), l.dir(0.0, 0.0, 1.0), 0.95, cfg.pick(0.32, 0.42)), 0.05));
    o.push(add(l.vine(&[[0.0, 0.2, -0.55], [0.0, -1.3, -0.65], [0.0, -2.5, -0.7], [0.0, -3.1, -0.15]], &[0.85, 0.85, 0.68, cfg.pick(0.36, 0.48)]), 0.2));
    o.push(add(l.cuboid([0.0, 0.45, -1.35], [0.62, 0.5, 0.45], 0.1), 0.05));
    // laces
    let r = cfg.pick(0.2, 0.28);
    for (y, z) in cfg.choose(vec![(-0.85, 0.9), (-1.0, 0.35), (-1.4, 0.05)], vec![(-0.9, 0.8), (-1.3, 0.1)]) {
        o.push(add(l.cone([-0.45, y + 0.05, z], [0.45, y + 0.05, z], r, r), 0.04));
    }
}

/// Her legs, hanging out of the flue: frilled drawers, striped stockings, one boot, one big toe.
fn legs(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    for (i, [knee, ankle]) in LEGS.into_iter().enumerate() {
        let (k, a) = (at.at(knee), at.at(ankle));
        let d = (a - k).unit();
        o.push(add(Cone(k - d * 1.2, k.lerp(a, 0.27), 1.35, 1.4), 0.1));
        for j in 0..8 {
            // frill
            let (s, c) = (TAU * j as f64 / 8.0).sin_cos();
            let side = v(1.0, 0.0, 0.0).perp(d).unit();
            o.push(add(crate::sdf::Sphere(k.lerp(a, 0.37) + (side * c + d.cross(side) * s) * 1.12, cfg.pick(0.52, 0.58)), 0.06));
        }
        o.push(add(Cone(k, a, 1.05, 0.72), 0.05));
        for t in cfg.choose(vec![0.52, 0.65, 0.78, 0.91], vec![0.55, 0.75, 0.94]) {
            if i == 1 || t < 0.7 {
                o.push(add(Ring(k.lerp(a, t), d, 0.98 - 0.3 * t, cfg.pick(0.24, 0.3)), 0.05));
            }
        }
    }
    boot(o, &boot_frame(at), cfg);
    let l = foot_frame(at);
    o.push(add(l.ell([0.0, 0.1, -0.3], [0.8, 0.95, 0.85]), 0.2));
    o.push(add(l.cone([0.0, -0.1, -0.4], [0.0, -2.1, -0.5], 0.78, 0.78), 0.2));
    let r = cfg.pick(0.22, 0.3);
    o.push(add(l.vine(&[[-0.8, -1.5, -0.4], [0.0, -1.5, 0.32], [0.8, -1.5, -0.4]], &[r]), 0.05));
    // the hole, and what looks out of it
    o.push(add(Ring(l.p(0.1, -2.62, -0.42), l.dir(0.0, -1.0, 0.1), 0.56, cfg.pick(0.24, 0.3)), 0.05));
    o.push(add(l.cone([0.1, -2.3, -0.45], [0.1, -3.15, -0.25], 0.5, 0.56), 0.03));
    o.push(sub(l.ell([0.1, -3.45, 0.28], [0.3, 0.32, 0.12]), 0.03)); // nail
}

/// Skirts bunched up on the rim, dress, crossed shawl.
fn body(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(at.ell([0.0, 2.3, 16.9], [3.5, 2.6, 1.3]), 0.2));
    let n = cfg.choose(12, 9);
    for i in 0..n {
        let (s, c) = (TAU * i as f64 / n as f64).sin_cos();
        let q = |r: f64, z: f64| [r * 3.3 * s, 2.3 - r * 2.5 * c, z];
        o.push(add(at.vine(&[q(0.72, 18.3), q(1.0, 17.6), q(1.03, 16.8)], &[0.55, 0.78, 0.7]), 0.15));
    }
    o.push(add(at.cone([0.0, 2.3, 17.6], [0.0, 1.9, 20.4], 2.35, 2.3), 0.4));
    o.push(add(at.cone([0.0, 1.5, 21.4], [0.0, 0.7, 23.6], 1.3, 1.1), 0.3));
    // shawl: over the shoulders, a point down the back, the ends crossed in front
    o.push(add(at.ell([0.0, 1.9, 21.0], [3.4, 2.35, 1.55]), 0.4));
    o.push(add(at.ell([0.0, 3.6, 19.6], [2.2, 1.0, 2.2]), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(at.vine(&[[2.7 * s, 0.6, 21.9], [1.5 * s, -0.55, 20.8], [-0.4 * s, -0.75, 19.3], [-1.5 * s, -0.1, 18.4]], &[0.75, 0.8, 0.72, 0.6]), 0.1));
        let r = cfg.pick(0.13, 0.2);
        o.push(sub(at.vine(&[[2.4 * s, -0.25, 21.7], [1.4 * s, -1.3, 20.7], [-0.3 * s, -1.45, 19.3]], &[r]), 0.05));
    }
}

/// Kerchief tied under the chin, long nose, and no patience left.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    let (c, r) = ([0.0, 0.45, 0.35], [2.35, 2.3, 2.45]);
    o.push(add(l.ell(c, r), 0.15));
    o.push(add(l.vine(&[[0.0, 1.9, -0.6], [0.0, 2.5, -2.0], [0.0, 2.7, -3.4]], &[1.4, 1.0, cfg.pick(0.45, 0.55)]), 0.3));
    for (x, y, z) in [(0.0, -0.45, 0.9), (0.6, -0.2, 0.78), (-0.6, -0.2, 0.78), (0.85, 0.3, 0.45), (-0.85, 0.3, 0.45), (0.95, -0.1, -0.05), (-0.95, -0.1, -0.05), (0.0, 0.5, 0.86), (0.55, 0.75, 0.35), (-0.55, 0.75, 0.35)] {
        // dots
        let d = v(x, y, z).unit();
        o.push(add(l.sphere([c[0] + r[0] * d[0], c[1] + r[1] * d[1], c[2] + r[2] * d[2]], cfg.pick(0.32, 0.42)), 0.03));
    }
    o.push(sub(l.ell([0.0, -2.2, -0.2], [1.75, 1.6, 2.0]), 0.1));
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.75, 1.95, 2.0]), 0.1));
    o.push(add(l.ell([0.0, -0.9, -1.35], [1.3, 1.15, 1.05]), 0.4));
    o.push(add(l.sphere([0.0, -1.85, -2.0], 0.5), 0.3));
    let edge: Vec<[f64; 3]> = (0..=16)
        .map(|i| {
            let (s, c) = (-2.3 + 4.6 * f64::from(i) / 16.0).sin_cos();
            [1.8 * s, -1.2, 0.15 + 1.95 * c]
        })
        .collect();
    o.push(add(l.vine(&edge, &[cfg.pick(0.34, 0.42)]), 0.08));
    for s in [-1.0, 1.0] {
        // gray hair under the kerchief
        o.push(add(l.vine(&[[0.0, -1.45, 1.6], [0.8 * s, -1.6, 1.25], [1.45 * s, -1.4, 0.5]], &[0.32, 0.42, cfg.pick(0.28, 0.42)]), 0.1));
        o.push(add(l.sphere([1.0 * s, -1.4, -0.75], 0.58), 0.25));
        o.extend(eye(cfg, &l, [0.76 * s, -1.6, 0.2], 0.52, [0.0, -1.0, -0.3], [0.42, 0.48]));
        // heavy lids and bags
        o.push(add(l.ell_r([0.78 * s, -1.68, 0.56], [0.62, 0.56, 0.24], rot(0.0, 10.0 * s, 0.0)), 0.05));
        o.push(add(l.vine(&[[0.35 * s, -1.95, -0.35], [0.8 * s, -1.98, -0.45], [1.3 * s, -1.65, -0.2]], &[cfg.pick(0.16, 0.24)]), 0.08));
        let b = cfg.pick(0.26, 0.38);
        // one brow up
        let up = if s > 0.0 { 0.25 } else { -0.05 };
        o.push(add(l.vine(&[[0.3 * s, -2.05, 0.75], [0.85 * s, -2.05, 1.0 + up], [1.45 * s, -1.6, 0.75 + up]], &[b, 1.15 * b, 0.9 * b]), 0.06));
        // kerchief down to the knot
        o.push(add(l.vine(&[[1.55 * s, -0.9, -1.1], [1.15 * s, -1.2, -2.1], [0.1 * s, -1.5, -2.85]], &[0.5, 0.5, 0.5]), 0.12));
        o.push(add(l.vine(&[[0.1 * s, -1.7, -2.9], [0.55 * s, -2.1, -3.5], [0.8 * s, -2.1, -4.3]], &[0.42, 0.45, 0.4]), 0.08));
    }
    o.push(add(l.sphere([0.0, -1.75, -2.9], 0.55), 0.05));
    // mouth, drawn down
    o.push(add(l.ell([0.0, -1.95, -1.68], [0.62, 0.32, 0.22]), 0.08));
    let m = cfg.pick(0.11, 0.17);
    o.push(sub(l.vine(&[[-0.95, -1.75, -1.75], [-0.4, -2.12, -1.42], [0.4, -2.12, -1.4], [0.95, -1.75, -1.65]], &[m]), 0.03));
    // nose and wart
    o.push(add(l.vine(&[[0.0, -1.75, 0.35], [0.0, -2.75, 0.05], [0.0, -3.35, -0.55], [0.0, -3.25, -1.05]], &[0.36, 0.5, 0.48, cfg.pick(0.32, 0.42)]), 0.1));
    o.push(add(l.sphere([0.36, -3.0, 0.2], cfg.pick(0.24, 0.32)), 0.04));
}

/// The right elbow on the rim and the fist under the cheek; the left hand on the broom.
fn arms(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let (e, w) = two_bone(at.at(SHOULDER), at.at(GRIP), ARM[0], ARM[1], v(0.0, 0.5, -1.0));
    for (sh, e, w) in [(at.at(mirror(SHOULDER, -1.0)), at.at(ELBOW), at.at(FIST)), (at.at(SHOULDER), e, w)] {
        o.push(add(Cone(sh, e, 1.35, 1.05), 0.4));
        o.push(add(Cone(e, e.lerp(w, 0.62), 1.05, 0.95), 0.2));
        o.push(add(Cone(e.lerp(w, 0.5), w, 0.62, 0.6), 0.1));
        o.push(add(Ring(e.lerp(w, 0.62), (w - e).unit(), 0.75, cfg.pick(0.36, 0.44)), 0.06)); // cuff
    }
    // patch on the right sleeve
    let p = at.at(ELBOW).lerp(at.at(FIST), 0.25);
    o.push(add(Ellipsoid(p + v(0.0, -0.75, 0.0), v(0.6, 0.45, 0.65), rot(0.0, 12.0, 0.0)), 0.04));
    let r = cfg.pick(0.38, 0.5);
    let f = Local::new(at.at(FIST), M3::ID, 1.0);
    o.push(add(f.ell([0.0, 0.05, 0.0], [0.85, 1.0, 0.85]), 0.12));
    for i in 0..cfg.choose(4, 3) {
        let y = -0.85 + f64::from(i) * cfg.pick(0.58, 0.85);
        o.push(add(f.vine(&[[-0.55, y, -0.2], [-0.6, y, 0.65], [0.15, y + 0.05, 1.05]], &[r, r, 0.9 * r]), 0.05));
    }
    let b = broom_frame(at);
    o.push(add(b.ell([-0.45, 0.25, 0.0], [0.85, 0.85, 1.0]), 0.12));
    for z in cfg.choose(vec![-0.93, -0.31, 0.31, 0.93], vec![-0.85, 0.0, 0.85]) {
        o.push(add(Ring(b.p(0.0, 0.0, z), b.dir(0.0, 0.0, 1.0), 0.64, cfg.pick(0.36, 0.45)), 0.05));
    }
}

/// Besom, twigs up, its stick on the ground.
fn broom(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = broom_frame(at);
    let r = cfg.pick(0.48, 0.58);
    o.push(add(Cone(at.at(STICK), l.p(0.0, 0.0, 4.0), r, r), 0.05));
    o.push(add(l.cone([0.0, 0.0, 2.6], [0.0, 0.0, 7.6], 0.75, 1.45), 0.05));
    let mut g = Rng::new(SEED + 8);
    let n = cfg.choose(14, 9);
    for i in 0..n {
        let (s, c) = (TAU * i as f64 / n as f64).sin_cos();
        let z = g.uniform(8.4, 9.4);
        let k = g.uniform(1.5, 1.85);
        let t = cfg.pick(0.34, 0.5);
        o.push(add(l.vine(&[[0.5 * s, 0.5 * c, 1.9], [0.72 * s, 0.72 * c, 3.2], [1.3 * s, 1.3 * c, 6.0], [k * s, k * c, z]], &[t, t, 1.25 * t, 0.9 * t]), 0.05));
    }
    for z in [2.7, 3.7] {
        o.push(add(Ring(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), 0.9 + 0.12 * (z - 2.7), cfg.pick(0.3, 0.36)), 0.04));
    }
}

/// Sack of presents on the rim behind her: a teddy bear and a sugar cane look out.
fn sack(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(SACK), M3::ID, 1.0);
    o.push(add(hide(l.ell([0.0, 0.0, 0.0], [2.8, 2.5, 3.0]), 1.8, 0.2, SEED + 9), 0.15));
    let n = cfg.choose(9, 7);
    for i in 0..n {
        // gathered mouth
        let (s, c) = (TAU * i as f64 / n as f64).sin_cos();
        o.push(add(l.vine(&[[2.0 * s, 1.8 * c, 1.7], [1.55 * s, 1.4 * c, 2.7], [1.9 * s, 1.75 * c, 3.5]], &[0.55, 0.5, 0.5]), 0.12));
    }
    o.push(add(l.disc([0.0, 0.0, 2.0], [0.0, 0.0, 3.2], 1.6, 1.7, 0.1), 0.1));
    o.push(add(l.cuboid_r([-1.6, -1.75, -0.2], [0.75, 0.6, 0.75], 0.12, rot(0.0, 0.0, -40.0)), 0.05)); // patch
    let b = Local::new(l.p(-1.0, -0.6, 4.3), rot(0.0, -8.0, -12.0), 1.0);
    o.push(add(b.cone([0.0, 0.1, -1.6], [0.0, 0.0, -0.6], 1.1, 1.0), 0.1));
    o.push(add(b.sphere([0.0, 0.0, 0.0], 1.3), 0.1));
    o.push(add(b.ell([0.0, -1.15, -0.3], [0.62, 0.5, 0.5]), 0.08));
    o.push(add(b.sphere([0.0, -1.65, -0.12], cfg.pick(0.22, 0.3)), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell([0.95 * s, 0.05, 1.0], [0.58, 0.45, 0.58]), 0.1));
        o.push(sub(b.sphere([0.5 * s, -1.25, 0.32], cfg.pick(0.2, 0.26)), 0.03));
        o.push(add(b.cone([1.0 * s, -0.3, -1.4], [1.35 * s, -1.3, -1.1], 0.5, 0.55), 0.1)); // paws over the edge
    }
    let cane = [[1.0, 0.7, 2.4], [0.9, 0.8, 5.6], [0.3, 0.8, 7.2], [-0.8, 0.8, 7.3], [-1.1, 0.8, 6.3]];
    let r = cfg.pick(0.5, 0.58);
    o.push(add(l.vine(&cane, &[r]), 0.05));
    let t = cfg.pick(0.13, 0.2);
    for z in [4.0, 4.9, 5.8] {
        o.push(sub(l.cone([0.35, 0.8 - r - 0.02, z - 0.25], [1.45, 0.8 - r - 0.02, z + 0.25], t, t), 0.04));
    }
}

/// The cat, one paw out toward the toe.
fn cat(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let (l, h) = cat_frames(at);
    o.extend(sitter(&l));
    o.push(add(Cone(l.p(0.0, -0.6, 7.4), h.c, 0.85, 0.8), 0.2));
    for s in [-1.0, 1.0] {
        paw(cfg, o, l.p(2.5 * s, -2.6, 0.5), l.dir(0.2 * s, -1.0, 0.0), 0.6, 0.0);
    }
    o.push(add(l.cone([1.0, -1.4, 5.4], [1.1, -2.4, 0.9], 1.05, 0.85), 0.15));
    paw(cfg, o, l.p(1.1, -2.6, 0.5), l.dir(0.0, -1.0, 0.0), 0.55, 0.0);
    // the viewer sees the raised one in front of the chest
    o.push(add(l.vine(&[[-1.1, -1.2, 5.6], [-1.4, -3.2, 5.8], [-0.5, -4.8, 7.6]], &[1.05, 0.9, 0.95]), 0.15));
    o.push(add(l.sphere([-0.4, -5.0, 7.9], 1.12), 0.1));
    let t = cfg.pick(0.9, 1.05);
    o.push(add(l.vine(&[[0.0, 2.6, 0.9], [-2.0, 3.6, 0.8], [-4.0, 2.6, 0.8], [-4.4, 0.4, 1.1]], &[1.1, t, t, 0.95 * t]), 0.15));
    o.extend(cat_head(cfg, &h, 1.7));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &h, [0.88 * s, -1.4, 0.5], 0.7, [0.3, -1.0, 0.0], [0.6, 0.66]));
    }
}

/// The dropped boot, and the wine and mandarins left out for her.
fn leftovers(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    boot(o, &Local::new(at.p(-0.4, -8.3, 1.2), rot(0.0, 0.0, 75.0) * rot(0.0, 88.0, 0.0), 1.0), cfg);
    let l = Local::new(at.p(6.6, -6.2, 0.4), M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.45], 1.9, 2.35, 0.12), 0.05));
    o.push(sub(l.disc([0.0, 0.0, 0.3], [0.0, 0.0, 0.9], 1.75, 2.0, 0.08), 0.04));
    for (x, y) in [(-0.8, -0.5), (0.75, -0.65), (0.0, 0.75)] {
        o.push(add(l.sphere([x, y, 0.95], 0.8), 0.03));
        o.push(add(l.sphere([x, y, 1.75], cfg.pick(0.22, 0.32)), 0.05));
    }
    let g = Local::new(at.p(3.0, -5.6, 0.4), M3::ID, 1.0);
    o.push(add(g.disc([0.0, 0.0, -0.2], [0.0, 0.0, 2.1], 0.78, 1.02, 0.1), 0.05));
    o.push(sub(g.disc([0.0, 0.0, 1.5], [0.0, 0.0, 2.6], 0.62, 0.68, 0.08), 0.04));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0);
    let mut o = Vec::new();
    tiles(&mut o, cfg);
    for f in [hearth, roof, chimney, stockings, legs, sack, body, head, arms, broom, cat, leftovers] {
        f(&mut o, &at, cfg);
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::linspace;

    type Part = fn(&mut Vec<Op>, &Local, &Cfg);

    fn frame() -> Local {
        Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
    }

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// Distance from p to the nearest of these added parts.
    fn near(o: &[Op], p: V3) -> f64 {
        o.iter().filter(|a| !a.cut).fold(f64::INFINITY, |d, a| {
            // a part is no nearer than its box
            let (lo, hi) = a.prim.bbox();
            if (lo - p).max(p - hi).max(V3::splat(0.0)).len() > d { d } else { d.min(a.prim.at(p)) }
        })
    }

    /// Whether p is inside the figure, with what was cut out of it.
    fn inside(o: &[Op], p: V3) -> bool {
        let within = |q: &Op| {
            let (lo, hi) = q.prim.bbox();
            (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k]) && q.prim.at(p) < 0.0
        };
        o.iter().fold(false, |was, q| if within(q) { !q.cut } else { was })
    }

    fn some(cfg: &Cfg, f: &[Part]) -> Vec<Op> {
        let mut o = Vec::new();
        f.iter().for_each(|f| f(&mut o, &frame(), cfg));
        o
    }

    /// Smallest gap between two groups of parts within a box (z from the top of the base).
    fn gap(cfg: &Cfg, a: &[Part], b: &[Part], lo: V3, hi: V3) -> (f64, V3) {
        let (a, b) = (some(cfg, a), some(cfg, b));
        let mut best = (f64::INFINITY, lo);
        let n = |k: usize| ((hi[k] - lo[k]) / 0.3) as usize + 1;
        for x in linspace(lo[0], hi[0], n(0)) {
            for y in linspace(lo[1], hi[1], n(1)) {
                for z in linspace(lo[2], hi[2], n(2)) {
                    let p = frame().p(x, y, z);
                    let d = near(&a, p).max(near(&b, p));
                    if d < best.0 {
                        best = (d, v(x, y, z));
                    }
                }
            }
        }
        best
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn the_left_arm_reaches_the_broom() {
        assert!((SHOULDER - GRIP).len() < 0.98 * (ARM[0] + ARM[1]));
    }

    #[test]
    fn everything_stays_on_the_base() {
        // `finish` cuts off what is outside this radius
        let reach = DIAM / 2.0 - 0.15;
        for cfg in both() {
            let o = parts(&cfg);
            for z in linspace(1.2, 30.0, 120) {
                for a in linspace(0.0, TAU, 200) {
                    let p = frame().p(reach * a.cos(), reach * a.sin(), z);
                    assert!(near(&o, p) > 0.0, "fdm {}: cut at {p:.1?}", cfg.fdm);
                }
            }
        }
    }

    #[test]
    fn nothing_covers_what_the_joke_needs() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let at = frame();
        let (l, f, h) = (head_frame(&at), foot_frame(&at), cat_frames(&at).1);
        let mut covered = Vec::new();
        for cfg in both() {
            let o = parts(&cfg);
            let points = [
                ("right eye", l.p(-0.76, -2.12, 0.1)),
                ("left eye", l.p(0.76, -2.12, 0.1)),
                ("mouth", l.p(0.55, -2.2, -1.45)),
                ("mouth", l.p(-0.55, -2.2, -1.45)),
                ("toe", f.p(0.1, -3.75, -0.2)),
                ("boot", boot_frame(&at).p(0.0, -3.7, -0.1)),
                ("shin", at.p(1.5, -1.4, 6.4)),
                ("eye of the cat", h.p(-0.88, -2.15, 0.5)),
                ("coal", at.p(-5.1, -4.4, 10.0)),
                ("sweets", at.p(5.1, -4.5, 10.0)),
                ("teddy", at.p(-4.8, 2.2, 23.9)),
            ];
            for (what, q) in points {
                if let Some(t) = linspace(0.3, 16.0, 100).find(|t| inside(&o, q + view * *t)) {
                    covered.push(format!("fdm {}: {what}, {t:.1} mm before it", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "{covered:#?}");
    }

    #[test]
    fn what_should_be_apart_is_apart() {
        let mut touch = Vec::new();
        for cfg in both() {
            let checks: [(&str, &[Part], &[Part], V3, V3); 5] = [
                ("cat and legs", &[cat], &[legs, leftovers], v(-6.0, -9.0, 0.8), v(1.0, -1.0, 9.0)),
                ("feet and coal", &[legs], &[|o, at, cfg| hearth_coal(o, at, cfg)], v(-3.4, -5.0, 0.6), v(3.4, 3.0, 4.0)),
                ("broom and head", &[broom], &[head], v(0.0, -4.0, 18.0), v(9.0, 4.0, 29.0)),
                ("cat and stockings", &[cat], &[stockings], v(-9.0, -7.0, 2.0), v(-2.0, -2.0, 9.0)),
                ("broom and stockings", &[broom], &[stockings], v(4.0, -5.0, 3.0), v(9.5, 0.0, 11.0)),
            ];
            for (what, a, b, lo, hi) in checks {
                let (d, p) = gap(&cfg, a, b, lo, hi);
                if d <= 0.15 {
                    touch.push(format!("fdm {}: {what} at {p:.1?} ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(touch.is_empty(), "{touch:#?}");
    }

    /// Only the coal of the fireplace.
    fn hearth_coal(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
        let mut all = Vec::new();
        hearth(&mut all, at, cfg);
        o.extend(all.into_iter().rev().take(14));
    }

    #[test]
    fn the_fireplace_is_open_and_the_chimney_is_full() {
        let at = frame();
        for cfg in both() {
            let o = parts(&cfg);
            for q in [at.p(0.0, -1.0, 3.5), at.p(-2.9, 1.0, 4.0), at.p(2.9, 1.5, 4.0), at.p(0.0, 2.8, 4.0)] {
                assert!(!inside(&o, q), "fdm {}: {q:.1?} is filled", cfg.fdm);
            }
            // no hollow between fireplace, roof, rim and body, and her legs hang on the ceiling
            for z in linspace(8.6, 22.0, 90) {
                assert!(inside(&o, at.p(0.0, 2.2, z)), "fdm {}: hollow at {z:.1}", cfg.fdm);
            }
            for [knee, ankle] in LEGS {
                for t in linspace(-0.1, 1.0, 40) {
                    assert!(inside(&o, at.at(knee.lerp(ankle, t))), "fdm {}: leg broken at {t:.2}", cfg.fdm);
                }
            }
        }
    }

    #[test]
    fn the_broom_is_the_top() {
        let o = parts(&Cfg::default());
        let mut top: f64 = 0.0;
        for x in linspace(-9.0, 10.0, 96) {
            for y in linspace(-5.0, 9.0, 71) {
                for z in linspace(27.0, 31.0, 81) {
                    if z > top && inside(&o, frame().p(x, y, z)) {
                        top = z;
                    }
                }
            }
        }
        assert!((top - TOP).abs() < 0.12, "{top:.2}");
    }
}
