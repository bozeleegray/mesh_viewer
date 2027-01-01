//! Gumberoo (#2833), Large, 50 mm base: a creature of American lumberjack folklore, larger than a bear, round and almost hairless, with
//! bristly brows and chin. Its shiny black hide is so tough that whatever is shot at it bounces off; only fire harms it.
//! Here a goblin has fired a cannon at it from close by. The ball has sunk into the belly, rings run through the hide, and the Gumberoo looks
//! down with interest at what will come out again. The goblin has understood and pulls a cooking pot over its head.
//! The Gumberoo sits and faces the cannon (-x, -y); the goblin stands beside the cannon and looks to the front. Heights count from the base top.
use crate::bases::base_dims;
use crate::geom::{basis, v, M3, UP, V3};
use crate::kits::flame::Flame;
use crate::kits::goblin::{self, Mood, Trunk};
use crate::kits::legends::{blades, floor, hide, soil, trunk};
use crate::kits::lumberwoods::axe;
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::sculpt::{boulder, finish};
use crate::kits::{folk, folk::shoe};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 2833;
/// The Gumberoo: where it sits, where it faces, middle and half axes of its belly, middle of its head.
const SEAT: V3 = v(5.5, 4.0, 0.0);
const AHEAD: V3 = v(-0.55, -0.835, 0.0);
const BELLY: [f64; 3] = [0.0, 0.0, 10.0];
const GIRTH: [f64; 3] = [9.5, 9.0, 9.8];
const HEAD: [f64; 3] = [0.0, -2.5, 22.0];
/// Half axes of the skull; middle and half axes of an ear, in the frame of the head.
const SKULL: [f64; 3] = [5.0, 4.6, 4.5];
const EAR: [f64; 3] = [4.0, 0.3, 3.5];
const EAR_R: [f64; 3] = [1.7, 0.9, 1.7];
/// Where the ball struck, and the breech of the cannon, both in the frame of the Gumberoo.
const STRUCK: [f64; 3] = [0.0, -8.98, 9.4];
const BREECH: [f64; 3] = [0.0, -24.0, 3.2];
/// Radius of the balls; how far the middle of the one in the belly lies under the hide; radius of the hollow round it.
const BALL: f64 = 1.75;
const SUNK: f64 = 1.7;
const HOLLOW: f64 = 3.1;
/// The goblin: where it stands and its scale; length of each half of its arms.
const GOBLIN: V3 = v(-13.6, -8.6, 0.0);
const GOBLIN_S: f64 = 0.92;
const ARM: f64 = 2.75;
/// The tree behind: foot and top. A ball that came back earlier sticks in it at this height.
const TREE: [V3; 2] = [v(-10.5, 13.0, -0.2), v(-10.0, 13.4, 22.0)];
const LODGED: f64 = 17.0;

fn world() -> Local {
    Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
}

/// x to its left, -y ahead, z up.
fn bear() -> Local {
    Local::new(world().at(SEAT), facing(AHEAD, UP), 1.0)
}

fn head_frame() -> Local {
    let b = bear();
    Local::new(b.at(V3(HEAD)), facing(b.dir(0.12, -1.0, -0.2), UP), 1.0)
}

/// Direction of the shot.
fn shot() -> V3 {
    let b = bear();
    (b.at(V3(STRUCK)) - b.at(V3(BREECH))).unit()
}

/// The barrel runs from the origin along -y.
fn cannon_frame() -> Local {
    Local::new(bear().at(V3(BREECH)), facing(shot(), UP), 1.0)
}

/// Middle of the ball in the belly.
fn stuck() -> V3 {
    bear().at(V3(STRUCK)) + shot() * SUNK
}

fn goblin_frame() -> Local {
    Local::new(world().at(GOBLIN), facing(v(0.2, -1.0, 0.0), UP), GOBLIN_S)
}

fn goblin_head() -> Local {
    let g = goblin_frame();
    Local::new(g.p(0.0, -0.7, 11.6), facing(v(0.3, -1.0, 0.05), UP), 0.95 * GOBLIN_S)
}

/// Shoulder and hand of the goblin; the hands hold the rim of the pot.
fn goblin_arm(s: f64) -> (V3, V3) {
    (goblin_frame().p(1.8 * s, -0.05, 8.5), goblin_head().p(2.75 * s, -0.5, 1.9))
}

/// Iron ball with the seam of its mold.
fn iron_ball(o: &mut Vec<Op>, cfg: &Cfg, c: V3, seam: V3, k: f64) {
    o.push(add(Sphere(c, BALL), k));
    o.push(sub(Ring(c, seam.unit(), BALL, cfg.pick(0.12, 0.18)), 0.04));
}

/// Belly with the rings that run through it from where the ball struck, rump, short legs, arms, and paws beside the hollow.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = bear();
    let hit = b.at(V3(STRUCK));
    let amp = cfg.pick(0.36, 0.42);
    let wave = move |p: V3| {
        let d = (p - hit).len() - HOLLOW - 0.8;
        -amp * (TAU * d / 2.9).cos() * (-d.max(0.0) / 6.5).exp()
    };
    o.push(add(Displace(b.ell(BELLY, GIRTH), wave, amp), 0.0));
    o.push(add(b.ell([0.0, 0.4, 4.0], [8.4, 7.6, 4.2]), 2.0));
    o.push(add(b.ell([0.0, -1.6, 18.5], [5.5, 5.0, 1.8]), 0.5)); // roll of fat under the chin
    o.push(add(b.sphere([0.0, 8.2, 3.2], 1.5), 0.4)); // tail
    let claw = cfg.r_feature(0.36);
    for s in [-1.0, 1.0] {
        // leg, stretched out, the sole toward the cannon
        o.push(add(b.cone([5.2 * s, -3.0, 4.0], [7.2 * s, -9.8, 3.1], 3.6, 2.6), 0.8));
        let (x, z) = (7.3 * s, 3.4);
        o.push(add(b.ell([x, -10.8, z], [2.7, 1.5, 3.2]), 0.3));
        o.push(sub(Ring(b.p(6.8 * s, -8.3, 3.3), b.dir(2.0 * s, -6.8, -0.9), 2.85, cfg.pick(0.22, 0.3)), 0.15));
        o.push(add(b.ell([x, -12.0, z - 0.8], [1.6, 0.55, 1.3]), 0.08));
        for (dx, dz) in [(-1.7, 1.5), (-0.6, 2.1), (0.6, 2.1), (1.7, 1.5)] {
            o.push(add(b.sphere([x + dx, -11.6, z + dz], 0.6), 0.06));
            o.push(add(b.cone([x + dx, -10.9, z + dz + 0.6], [x + 1.15 * dx, -11.9, z + dz + 1.7], 0.6, claw), 0.1));
        }
        // arm, and the paw on the belly
        let (elbow, paw) = ([9.8 * s, -4.2, 11.8], [6.5 * s, -7.0, 12.2]);
        o.push(add(b.cone([7.0 * s, -1.2, 15.6], elbow, 2.7, 2.2), 0.7));
        o.push(add(b.cone(elbow, paw, 2.2, 1.7), 0.3));
        o.push(add(b.ell(paw, [1.8, 1.5, 1.9]), 0.3));
        for i in 0..4 {
            let dz = 0.95 * (f64::from(i) - 1.5);
            let tip = [4.3 * s, -8.25, paw[2] + 1.15 * dz];
            o.push(add(b.cone([paw[0] - 0.6 * s, -7.4, paw[2] + dz], tip, 0.75, 0.66), 0.1));
            o.push(add(b.cone([tip[0] + 0.2 * s, -8.5, tip[2]], [3.5 * s, -8.85, tip[2]], 0.55, claw), 0.06));
        }
    }
    // the ball in its hollow
    o.push(sub(Sphere(hit, HOLLOW), 1.4));
    iron_ball(o, cfg, stuck(), b.dir(1.0, 0.3, 0.5), 0.12);
}

/// Round head with small ears, bristles for brows and on the chin, the eyes on the ball, a faint smile.
fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    let skull = |x: f64, z: f64| -SKULL[1] * (1.0 - (x / SKULL[0]).powi(2) - (z / SKULL[2]).powi(2)).max(0.0).sqrt();
    let tip = cfg.pick(0.24, 0.45);
    o.push(add(l.ell([0.0; 3], SKULL), 0.8));
    o.push(add(l.ell([0.0, -4.2, -1.2], [2.5, 2.4, 1.9]), 0.6));
    o.push(add(l.ell([0.0, -6.5, -0.2], [1.1, 0.75, 0.75]), 0.08));
    let smile = [[-1.7, -5.75, -1.65], [-0.9, -6.15, -2.1], [0.0, -6.2, -2.3], [0.9, -6.15, -2.1], [1.7, -5.75, -1.65]];
    o.push(sub(l.vine(&smile, &[cfg.pick(0.26, 0.32)]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([0.48 * s, -7.15, -0.2], cfg.pick(0.22, 0.26)), 0.04));
        o.push(add(l.ell([EAR[0] * s, EAR[1], EAR[2]], EAR_R), 0.25));
        o.push(sub(l.ell([(EAR[0] + 0.1) * s, EAR[1] - 1.0, EAR[2] + 0.1], [1.05, 0.55, 1.05]), 0.1));
        // eye, turned down to the ball
        let (c, r) = eye(s);
        o.push(add(l.sphere(c, r), 0.05));
        let d = v(-0.2 * s, -0.93, -0.3).unit() * r;
        o.push(sub(l.sphere([c[0] + d[0], c[1] + d[1], c[2] + d[2]], cfg.pick(0.45, 0.5)), 0.04));
        o.push(add(l.vine(&[[0.8 * s, skull(0.8, 0.1), 0.1], [1.9 * s, skull(1.9, -0.3) - 0.25, -0.3], [3.1 * s, skull(3.1, 0.2), 0.2]], &[0.3, 0.45, 0.3]), 0.12));
        let n = cfg.choose(7, 4);
        for i in 0..n {
            let t = f64::from(i) / f64::from(n - 1);
            let x = 0.7 + 2.7 * t;
            let y = skull(x, 2.5) + 0.2;
            let up = 1.6 + 0.5 * (2.7 * f64::from(i)).sin();
            o.push(add(l.cone([x * s, y, 2.5 - 0.3 * t], [(1.12 * x + 0.25) * s, y - 1.2, 2.5 + up - 0.7 * t], 0.55, tip), 0.12));
        }
    }
    let n = cfg.choose(6, 4);
    for i in 0..n {
        let x = 2.4 * f64::from(i) / f64::from(n - 1) - 1.2;
        let long = 1.9 + 0.5 * (3.1 * f64::from(i)).sin();
        o.push(add(l.cone([x, -4.6, -2.4], [1.4 * x, -5.3 + 0.2 * x * x, -2.7 - long], 0.55, tip), 0.12));
    }
}

/// Middle of an eye in the frame of the head, and its radius.
fn eye(s: f64) -> ([f64; 3], f64) {
    ([1.95 * s, -3.6, 1.1], 1.15)
}

/// Stubby cannon on two wheels, smoke at its muzzle.
fn cannon(o: &mut Vec<Op>, cfg: &Cfg) {
    let (b, c) = (bear(), cannon_frame());
    o.push(add(c.disc([0.0; 3], [0.0, -8.0, 0.0], 2.65, 2.3, 0.2), 0.0));
    o.push(add(c.ell([0.0, 0.1, 0.0], [2.45, 1.4, 2.45]), 0.2));
    o.push(add(c.cone([0.0, 1.2, 0.0], [0.0, 2.3, 0.0], 0.7, 0.7), 0.15));
    o.push(add(c.sphere([0.0, 2.6, 0.0], 0.95), 0.08));
    o.push(add(c.disc([0.0, -7.0, 0.0], [0.0, -8.3, 0.0], 2.65, 2.95, 0.25), 0.15));
    for (y, r) in [(-0.4, 2.65), (-2.4, 2.55), (-5.4, 2.42)] {
        o.push(add(Ring(c.p(0.0, y, 0.0), shot(), r, cfg.pick(0.3, 0.4)), 0.06));
    }
    o.push(sub(c.disc([0.0, -5.4, 0.0], [0.0, -9.5, 0.0], BALL + 0.08, BALL + 0.08, 0.1), 0.06));
    o.push(sub(c.sphere([0.0, -1.4, 2.65], cfg.pick(0.32, 0.4)), 0.06)); // touch hole
    // carriage
    let (y, z) = (-20.6, 2.7);
    o.push(add(b.cone([-3.8, y, z], [3.8, y, z], 0.65, 0.65), 0.05));
    let r = cfg.pick(0.4, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(b.cone([1.5 * s, y, z], [1.1 * s, -25.4, 0.7], 0.75, 0.75), 0.1));
        o.push(add(b.disc([3.2 * s, y, z], [4.2 * s, y, z], 2.9, 2.9, 0.15), 0.05));
        o.push(sub(b.disc([3.85 * s, y, z], [5.2 * s, y, z], 2.15, 2.15, 0.05), 0.05));
        for i in 0..6 {
            let (n, k) = (TAU * (f64::from(i) + 0.25) / 6.0).sin_cos();
            o.push(add(b.cone([3.9 * s, y, z], [3.9 * s, y + 2.4 * k, z + 2.4 * n], r, r), 0.05));
        }
        o.push(add(b.sphere([4.05 * s, y, z], 0.8), 0.08));
    }
    for (q, r) in [
        ([0.3, -7.8, 3.3], 1.2),
        ([-0.8, -8.6, 4.4], 1.3),
        ([0.6, -8.7, 4.9], 1.1),
        ([-0.3, -9.1, 6.1], 1.0),
        ([-1.1, -9.4, 6.9], 0.7),
    ] {
        o.push(add(c.sphere(q, r), 0.12));
    }
}

/// The goblin, knees together, both hands on the pot over its head.
fn gunner(o: &mut Vec<Op>, cfg: &Cfg) {
    let (g, k) = (goblin_frame(), goblin_head());
    let (t, m) = (Trunk::new(g), V3::splat(2.2));
    o.push(add(Func(move |p| t.at(p), g.p(0.0, 0.0, 4.5) - m, g.p(0.0, 0.0, 8.0) + m), 0.1));
    o.push(add(g.disc([0.0, 0.2, 5.2], [0.0, 0.2, 3.1], 1.75, 2.2, 0.2), 0.2)); // hem of the tunic
    o.push(add(g.ell([0.0, 0.1, 5.2], [2.05, 1.95, 0.45]), 0.06)); // belt
    o.push(add(g.cuboid([0.0, -1.85, 5.2], [0.6, 0.3, 0.55], 0.1), 0.04));
    o.push(add(g.cone([0.0, -0.2, 8.6], [0.0, -0.6, 10.4], 0.95, 0.9), 0.3));
    for s in [-1.0, 1.0] {
        let (knee, ankle) = ([0.85 * s, -1.1, 2.4], [1.45 * s, 0.0, 0.95]);
        o.push(add(g.cone([0.95 * s, 0.2, 4.1], knee, 0.95, 0.75), 0.2));
        o.push(add(g.cone(knee, ankle, 0.75, 0.6), 0.1));
        o.extend(shoe(g.at(V3(ankle)), g.dir(0.25 * s, -1.0, 0.0), 0.7));
        let (a, h) = goblin_arm(s);
        let (e, h) = two_bone(a, h, ARM, ARM, g.dir(s, -0.35, -0.1));
        o.push(add(Cone(a, e, 0.95, 0.75), 0.25));
        o.push(add(Cone(e, h, 0.7, 0.58), 0.1));
    }
    o.extend(goblin::head(cfg, &k, Mood::Stare, [3.5, 1.5, -0.5]));
    // the pot, upside down, three feet, a dent, a handle on the back
    let (low, high) = (1.75, 4.4);
    o.push(add(k.disc([0.0, 0.25, low], [0.0, 0.25, high], 2.5, 2.2, 0.35), 0.03));
    o.push(add(Ring(k.p(0.0, 0.25, low + 0.1), k.dir(0.0, 0.0, 1.0), 2.5 * k.s, cfg.pick(0.32, 0.42)), 0.05));
    o.push(sub(k.sphere([1.3, -2.6, 3.7], 1.15), 0.15));
    for i in 0..3 {
        let (n, c) = (TAU * f64::from(i) / 3.0 + 0.5).sin_cos();
        o.push(add(k.cone([1.5 * n, 0.25 + 1.5 * c, high - 0.3], [1.7 * n, 0.25 + 1.7 * c, high + 0.75], 0.5, 0.45), 0.1));
    }
    let f = cfg.pick(0.36, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(goblin_arm(s).1, v(0.7, 0.9, 0.75), k.r), 0.12));
        for i in 0..3 {
            let y = -1.1 + 0.62 * f64::from(i);
            o.push(add(k.vine(&[[2.85 * s, y, 1.9], [2.9 * s, y, 2.7], [2.45 * s, y, 3.2]], &[f]), 0.06));
        }
    }
}

/// What was tried before: a ball that came back and sticks in the tree.
fn tree(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = world();
    let [a, b] = TREE.map(|p| w.at(p));
    o.push(trunk(cfg, a, b, [2.5, 1.9], SEED + 1));
    let c = lodged();
    let front = c - v(0.0, 0.45, 0.0);
    for (x, z) in [(0.3, 4.2), (-0.3, -4.4), (-0.9, 3.2), (0.9, -3.0)] {
        o.push(sub(Cone(front, front + v(x, 0.2 * f64::abs(x), z), 0.5, 0.14), 0.05));
    }
    iron_ball(o, cfg, c, v(0.4, 0.3, 1.0), 0.05);
}

fn lodged() -> V3 {
    let t = (LODGED - TREE[0][2]) / (TREE[1][2] - TREE[0][2]);
    world().at(TREE[0].lerp(TREE[1], t) - v(-0.1, 1.5, 0.0))
}

/// Balls for the next shots, the axe with a chipped edge, a crumpled arrow, the burning linstock the goblin dropped, stones and grass.
fn litter(o: &mut Vec<Op>, cfg: &Cfg) {
    let w = world();
    for (x, y, d) in [(1.6, -18.6, v(1.0, 0.2, 0.4)), (5.0, -18.6, v(0.2, 1.0, 0.7)), (3.3, -15.7, v(-0.6, 0.3, 1.0))] {
        iron_ball(o, cfg, w.p(x, y, 1.75), d, 0.05);
    }
    let a = folk::Local(w.p(16.6, -11.0, 0.75), basis(v(-0.8, -0.59, 0.0), UP), 1.0);
    o.extend(axe(cfg, &a, 9.0));
    for (z, r) in [(7.4, 0.55), (8.7, 0.45)] {
        o.push(sub(a.sphere([-3.2, 0.0, z], r), 0.04));
    }
    let r = cfg.pick(0.42, 0.55);
    let shaft = [[16.6, -7.6, 0.7], [17.6, -5.6, 0.8], [17.0, -4.6, 1.5], [18.6, -3.6, 0.8], [19.8, 0.4, 0.7]];
    for i in 1..shaft.len() {
        o.push(add(w.cone(shaft[i - 1], shaft[i], r, r), 0.03));
    }
    o.push(add(w.cone([16.7, -7.4, 0.7], [15.9, -8.7, 0.9], 0.85, cfg.pick(0.3, 0.45)), 0.05)); // point
    let along = V3(shaft[4]) - V3(shaft[3]);
    for turn in [0.0, 1.0] {
        let side = UP.cross(along) * (1.0 - turn) + UP * turn;
        let m = basis(along, side);
        o.push(add(Ellipsoid(w.at(V3(shaft[4]) - along * 0.2), v(cfg.pick(0.28, 0.42), 1.05, 1.5), m), 0.05));
    }
    // linstock
    let (a, b) = ([-18.0, -12.0, 0.75], [-12.4, -14.5, 0.8]);
    let r = cfg.pick(0.48, 0.58);
    o.push(add(w.cone(a, b, r, r), 0.05));
    let d = (V3(b) - V3(a)).unit();
    for t in [0.6, 1.4, 2.2] {
        o.push(add(Ring(w.at(V3(b) - d * t), d, r + 0.12, cfg.pick(0.28, 0.36)), 0.05)); // match cord
    }
    let e = V3(b);
    let line = [e - UP * 0.2, e + v(0.25, -0.1, 1.0), e + v(-0.05, 0.0, 2.0), e + v(0.35, 0.0, 3.1)].map(|p| w.at(p));
    o.push(add(Flame::new(cfg, &line, v(1.0, 0.2, 0.0), 0.95, 0.7), 0.12));
    let mut g = Rng::new(SEED + 2);
    for (x, y, r) in [(-19.6, 2.0, 1.6), (-17.6, 4.4, 1.2), (17.4, 9.4, 1.7), (15.2, 13.4, 1.3), (11.6, -18.6, 1.2)] {
        o.push(add(hide(boulder(w.p(x, y, 0.4), v(r, 0.85 * r, 0.75 * r), &mut g, 16), 0.9, 0.08, SEED + 3), 0.1));
    }
    for (i, (x, y, z)) in [(-19.4, -2.6, 3.6), (-17.0, 9.6, 4.6), (-3.6, 19.4, 4.4), (8.4, 18.8, 4.0), (19.6, 5.4, 3.8), (13.6, -16.4, 3.0)].into_iter().enumerate() {
        o.extend(blades(cfg, w.p(x, y, 0.2), z, 6, SEED + 10 + i as u64));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, SEED))];
    litter(&mut o, cfg);
    tree(&mut o, cfg);
    body(&mut o, cfg);
    head(&mut o, cfg);
    cannon(&mut o, cfg);
    gunner(&mut o, cfg);
    o
}

/// Top of the ears over the base top.
fn ear_top() -> f64 {
    // the box of a tilted ellipsoid is wider than the ellipsoid itself, so this is worked out from its axes
    let l = head_frame();
    let half = V3(std::array::from_fn(|i| l.r.0[i][2] * EAR_R[i])).len();
    l.at(V3(EAR))[2] + half - base_dims(DIAM).1
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.13, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", ear_top())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::linspace;
    use crate::sdf::Prim;

    /// Height in the Python file.
    const TOP: f64 = 27.2;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// Distance to the nearest added part; what is cut out is not counted.
    fn near(o: &[Op], p: V3) -> f64 {
        // a part whose box is farther away than the nearest one so far cannot be nearer
        o.iter().filter(|a| !a.cut).fold(f64::INFINITY, |best, a| {
            let (lo, hi) = a.prim.bbox();
            if (lo - p).max(p - hi).max(V3::splat(0.0)).len() > best { best } else { best.min(a.prim.at(p)) }
        })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn the_shot_fits() {
        let b = bear();
        let belly = b.ell(BELLY, GIRTH);
        assert!(belly.at(b.at(V3(STRUCK))).abs() < 0.05, "the ball struck beside the hide");
        // it rests on the bottom of the hollow and does not stick out of the belly by more than a third
        assert!(SUNK + BALL > HOLLOW + 0.2 && BALL - SUNK < BALL / 3.0);
        for s in [-1.0, 1.0] {
            let (a, h) = goblin_arm(s);
            assert!((a - h).len() < 0.98 * 2.0 * ARM, "side {s}: the pot is out of reach, {:.2}", (a - h).len());
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (b, h, k, c) = (bear(), head_frame(), goblin_head(), cannon_frame());
        let look = |s: f64| {
            let (c, r) = eye(s);
            h.p(c[0], c[1] - r - 0.15, c[2])
        };
        let points = [
            ("right eye", look(-1.0)),
            ("left eye", look(1.0)),
            ("nose", h.p(0.0, -7.4, 0.1)),
            ("left sole", b.p(7.3, -12.8, 2.6)),
            ("goblin's right eye", k.p(-0.95, -2.6, 0.6)),
            ("goblin's left eye", k.p(0.95, -2.6, 0.6)),
            ("dent in the pot", k.p(1.0, -2.6, 3.6)),
            ("breech", c.p(0.0, -1.2, 3.1)),
            ("ball in the tree", lodged() - v(0.0, BALL + 0.15, 0.0)),
            ("flame", world().p(-12.4, -15.6, 2.2)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = parts(&cfg);
            for (name, q) in &points {
                if let Some(t) = linspace(0.0, 45.0, 300).find(|t| near(&o, *q + view * *t) <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it", cfg.fdm));
                }
            }
            // the ball lies within the belly as it was before the shot, so its way out is followed from outside the rings
            let q = stuck() + view * BALL;
            if let Some(t) = linspace(2.6, 45.0, 280).find(|t| near(&o, q + view * *t) <= 0.0) {
                covered.push(format!("fdm {}: ball in the belly, {t:.1} mm before it", cfg.fdm));
            }
        }
        assert!(covered.is_empty(), "{covered:#?}");
    }

    #[test]
    fn neighbors_are_apart() {
        let mut close = Vec::new();
        for cfg in both() {
            let part = |f: fn(&mut Vec<Op>, &Cfg)| {
                let mut o = Vec::new();
                f(&mut o, &cfg);
                o
            };
            let mut animal = part(body);
            animal.extend(part(head));
            let groups = [animal, part(cannon), part(gunner), part(tree), part(litter)];
            let names = ["Gumberoo", "cannon", "goblin", "tree", "litter"];
            let mut least = [[(f64::INFINITY, [0.0; 3]); 5]; 5];
            for x in linspace(-22.0, 22.0, 56) {
                for y in linspace(-22.0, 20.0, 54) {
                    for z in linspace(0.4, 27.0, 35) {
                        let d = groups.each_ref().map(|g| near(g, world().p(x, y, z)).max(0.0));
                        for i in 0..5 {
                            for k in 0..i {
                                if d[i] + d[k] < least[i][k].0 {
                                    least[i][k] = (d[i] + d[k], [x, y, z]);
                                }
                            }
                        }
                    }
                }
            }
            for i in 0..5 {
                for k in 0..i {
                    let (d, p) = least[i][k];
                    if d < 0.5 {
                        close.push(format!("fdm {}: {}, {}: {d:.2} mm at {p:.1?}", cfg.fdm, names[i], names[k]));
                    }
                }
            }
        }
        assert!(close.is_empty(), "{close:#?}");
    }

    #[test]
    fn height_and_outline() {
        assert!((ear_top() - TOP).abs() < 0.1, "the ears end at {:.2}", ear_top());
        let mut wrong = Vec::new();
        for cfg in both() {
            let (o, w) = (parts(&cfg), world());
            for x in linspace(-24.0, 24.0, 97) {
                for y in linspace(-24.0, 24.0, 97) {
                    if near(&o, w.p(x, y, ear_top() + 0.1)) <= 0.0 {
                        wrong.push(format!("fdm {}: higher than the ears at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, TAU, 360) {
                for z in linspace(1.0, 27.0, 80) {
                    if near(&o, w.p(24.4 * a.cos(), 24.4 * a.sin(), z)) <= 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {:.0} degrees, {z:.1}", cfg.fdm, a.to_degrees()));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
