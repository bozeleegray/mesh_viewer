//! Haunted Gothic Town (#141), batch 7: Hanging Tree (#160), 1x1, solid scenery 75 mm high. A dead tree, twisted as if it had
//! been wrung, with a face in the hollow of its trunk. An iron cage with its last guest hangs from the longest limb over a
//! small grave between the roots, out of which a hand reaches; crows wait.
//!
//! Detail pass (#2548): a vampire did not get home before sunrise. He sleeps on the limb opposite the cage, upside down in
//! stockinged feet, tied up in his cape, with a sleeping mask and a nightcap that points straight down. A bat hangs beside him
//! in the same pose; another sits upright on the limb and cannot make him out. Below stand his shoes, side by side, and his
//! top hat, into which a rat has moved.
//!
//! Units mm, Z up, front = -Y. One piece.
use crate::geom::{M3, V3, interp, rot, v};
use crate::kits::gothic::{ZG, grave};
use crate::kits::gothic_outskirts::{dead_hand, earth, leaves};
use crate::kits::gothic_props::{cage, cage_top};
use crate::kits::place::Local;
use crate::kits::underdark::filled;
use crate::kits::village::{G, chain, field, solid, torus, union};
use crate::kits::village_props::crow;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

const H: f64 = G / 2.0;
/// Middle line of the trunk from the ground to the fork: height, x, y, radius.
const TRUNK: [[f64; 4]; 6] =
    [[1.0, 4.2, 3.4, 4.7], [6.0, 3.8, 3.2, 3.7], [14.0, 3.4, 2.8, 3.4], [23.0, 4.4, 2.0, 3.5], [32.0, 3.8, 1.4, 2.9], [41.0, 2.8, 1.2, 2.6]];
/// Hook on the long limb, from which the cage hangs; radius and height of the cage.
const HOOK: [f64; 3] = [-7.6, -4.4, 47.4];
const CAGE: [f64; 2] = [3.65, 11.5];
/// Middle line of the vampire's limb: x, y, z, radius. It is level where he hangs, and runs across his line of sight there.
const PERCH: [[f64; 4]; 6] = [
    [3.6, 1.0, 38.5, 2.0],
    [4.8, -3.0, 44.0, 1.6],
    [6.7, -7.36, 46.6, 1.3],
    [8.2, -6.49, 46.7, 1.15],
    [11.4, -4.65, 46.7, 0.95],
    [11.7, -3.9, 50.2, 0.5],
];
/// Point of the limb between his feet, and the direction he faces (degrees from the front toward +X).
const SLEEPER: [f64; 4] = [9.4, -5.8, 46.7, 30.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(160);
    let rng = &mut rng;
    let ground = earth(cfg, H, H, 1600, |x, y, z| {
        // the grave: a low mound, sunk in the middle
        let q = ((x + 6.8) / 3.4).powi(2) + ((y + 6.6) / 5.2).powi(2);
        z + 1.5 * (1.0 - q).max(0.0).sqrt() - 0.5 * (1.0 - 4.0 * q).max(0.0)
    });
    let k = cfg.pick(1.0, 1.25);
    let parts = [
        ground,
        tree(cfg),
        hanging(cfg),
        grave(cfg, 2, 8.4).rotate(4.0, 5.0, 6.0).translate(-6.8, -1.0, ZG),
        dead_hand(cfg).rotate(0.0, 0.0, -20.0).translate(-6.4, -7.6, ZG + 0.6),
        // on the gravestone, on the limb over the cage, on the highest fork
        crow(cfg, -6.1, -1.6, ZG + 8.0, 250.0),
        crow(cfg, -2.2, -2.0, 48.6, 215.0),
        crow(cfg, 6.6, 3.7, 50.2 + 0.4 * k, 330.0),
        // none under the hat and the shoes
        leaves(cfg, 6, [H, H, ZG], rng, |x, y| (x - 4.0).hypot(y - 3.4) > 7.5 && (x > 0.0 || y > 3.0) && (x < -1.0 || y > -4.5)),
        sleepers(cfg),
        belongings(cfg),
    ];
    filled(vec![("tree", union(&parts))])
}

/// Middle of the trunk at the height z.
fn axis(z: f64) -> V3 {
    let col = |i: usize| TRUNK.map(|t| t[i]);
    v(interp(z, &col(0), &col(1)), interp(z, &col(0), &col(2)), z)
}

fn tree(cfg: &Cfg) -> Manifold {
    let tip = cfg.pick(0.55, 0.75);
    let mut ops: Vec<Op> = TRUNK
        .windows(2)
        .map(|w| add(Cone(v(w[0][1], w[0][2], w[0][0]), v(w[1][1], w[1][2], w[1][0]), w[0][3], w[1][3]), 0.6))
        .collect();
    // roots that grip the ground
    for &[a, reach, z] in &[[-100.0, 8.6, 2.6], [-55.0, 8.0, 2.0], [-10.0, 7.0, 2.8], [50.0, 7.6, 2.2], [105.0, 7.6, 2.6], [160.0, 9.2, 2.4], [205.0, 7.0, 2.0]] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let p = |f: f64, z: f64| {
            let q = TRUNK[0];
            v((q[1] + c * f).clamp(1.2 - H, H - 1.2), (q[2] + s * f).clamp(1.2 - H, H - 1.2), z)
        };
        ops.push(add(Cone(p(2.0, 5.4), p(reach * 0.6, z), 1.7, 1.15), 0.9));
        ops.push(add(Cone(p(reach * 0.6, z), p(reach, 1.2), 1.15, 0.7), 0.4));
    }
    let mut limb = |pts: &[[f64; 3]], rs: &[f64]| {
        for i in 1..pts.len() {
            ops.push(add(Cone(V3(pts[i - 1]), V3(pts[i]), rs[i - 1].max(tip), rs[i].max(tip)), 0.35));
        }
    };
    // the long limb, the right one, the crown
    limb(&[[2.9, 1.2, 38.0], [-0.8, -1.0, 45.4], [-4.6, -3.0, 48.6], [-7.6, -4.4, 48.2], [-9.8, -5.0, 49.6], [-10.8, -4.6, 53.4]], &[2.3, 1.8, 1.5, 1.25, 0.8, 0.5]);
    limb(&[[2.8, 1.2, 40.0], [5.4, 2.8, 47.0], [8.6, 4.6, 51.4], [9.4, 7.6, 56.6], [10.8, 8.6, 62.0]], &[2.2, 1.6, 1.2, 0.85, 0.5]);
    limb(&[[2.8, 1.2, 40.0], [1.0, 1.0, 50.0], [3.0, 3.0, 58.0], [1.0, 1.4, 65.0], [3.2, 2.8, 70.4], [2.6, 1.6, 75.0]], &[2.4, 1.9, 1.4, 1.05, 0.75, 0.5]);
    // the crooked limb on which the vampire sleeps
    limb(&PERCH.map(|[x, y, z, _]| [x, y, z]), &PERCH.map(|p| p[3]));
    // broken stump at the back
    limb(&[[4.0, 2.0, 30.0], [6.0, 6.0, 34.0], [6.6, 8.2, 37.4]], &[1.8, 1.4, 1.2]);
    let (a, b) = (0.75, 0.5);
    for pts in [
        [[-4.6, -3.0, 48.6], [-5.4, -0.4, 53.0], [-8.2, 0.8, 57.0]],
        [[-5.2, -1.0, 52.0], [-3.4, 0.2, 56.0], [-4.4, -1.2, 60.0]],
        [[-0.8, -1.0, 45.4], [-1.6, -5.0, 50.4], [0.6, -7.4, 55.0]],
        [[-1.4, -4.2, 49.4], [-4.0, -7.0, 53.6], [-3.4, -9.4, 57.4]],
        [[8.6, 4.6, 51.4], [10.8, 1.4, 54.6], [10.0, -1.4, 59.2]],
        [[9.4, 7.6, 56.6], [6.6, 9.8, 60.4], [6.8, 10.6, 65.0]],
        [[5.4, 2.8, 47.0], [4.6, 7.2, 51.8], [1.8, 9.6, 56.6]],
        [[1.0, 1.0, 50.0], [-3.0, 3.6, 55.0], [-6.2, 4.6, 60.6]],
        [[-3.0, 3.6, 55.0], [-2.8, 7.2, 59.0], [-5.0, 9.4, 63.0]],
        [[3.0, 3.0, 58.0], [6.0, 1.0, 62.6], [7.6, 2.4, 67.6]],
        [[6.0, 1.0, 62.6], [6.4, -2.6, 65.6], [4.8, -4.4, 69.6]],
        [[1.0, 1.4, 65.0], [-2.4, 0.4, 68.4], [-4.0, 2.0, 72.4]],
    ] {
        limb(&pts, &[1.0, a, b]);
    }
    // the face: brow, nose and cheeks stand out, eyes slant, the mouth gapes
    let c = axis(23.0);
    let front = |x: f64, d: f64, z: f64| v(c[0] + x, c[1] - 3.4 - d, z);
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(front(s * 0.5, 0.2, 27.0), front(s * 2.5, -0.9, 28.8), 0.75, 0.6), 0.4));
        ops.push(add(Ellipsoid(front(s * 2.0, -0.7, 22.6), v(0.9, 0.9, 1.4), M3::ID), 0.5));
        ops.push(sub(Ellipsoid(front(s * 1.45, 0.0, 26.0), v(1.05, 1.9, 0.75), rot(0.0, -s * 28.0, 0.0)), 0.15));
    }
    ops.push(add(Cone(front(0.0, 0.1, 26.6), front(0.2, 0.7, 23.6), 0.55, 0.8), 0.35));
    ops.push(sub(Ellipsoid(front(0.1, -0.1, 19.6), v(1.5, 2.2, 2.7), rot(0.0, 6.0, 0.0)), 0.2));
    let mut f = field(cfg, &ops, 0.32, 1.0);
    // bark wrung round the trunk; it dies away in the limbs
    f.map(|p, d| {
        let q = p - axis(p[2].min(41.0));
        let deep = 0.42 * ((46.0 - p[2]) / 10.0).clamp(0.0, 1.0);
        let turn = 7.0 * q[1].atan2(q[0]) + 0.24 * p[2];
        // not inside the features of the face
        let face = (1.0 - ((p[0] - 4.2) / 3.0).powi(2) - ((p[2] - 23.0) / 6.5).powi(2)).clamp(0.0, 1.0) * if q[1] < 0.0 { 1.0 } else { 0.0 };
        d + deep * (1.0 - face) * (1.0 - (0.5 * turn).sin().abs()).powi(2)
    });
    f.floor(1.0);
    solid(f)
}

/// Chain and cage.
fn hanging(cfg: &Cfg) -> Manifold {
    let [x, y, z] = HOOK;
    let [r, h] = CAGE;
    let low = 25.0;
    let ring = |z: f64, a: f64| torus(1.0, cfg.pick(0.45, 0.6), 8, 20).rotate(90.0, 0.0, a).translate(x, y, z);
    // links on a core, so that nothing hangs by a single wire
    let knob = low + cage_top(r, h);
    // the lowest link runs through the knob on the cage
    let (top, first) = (z + 0.4, knob + 0.6);
    let n = ((top - first) / 1.7).ceil() as usize;
    let links: Vec<Manifold> = (0..=n).map(|k| ring(first + (top - first) * k as f64 / n as f64, 90.0 * (k % 2) as f64)).collect();
    union(&[
        cage(cfg, r, h).rotate(0.0, 0.0, -25.0).translate(x, y, low),
        chain(&[v(x, y, knob - 0.8), v(x, y, top)], &[cfg.pick(0.5, 0.65)], 12),
        union(&links),
    ])
}

/// The vampire and his two bats on the limb `PERCH`.
fn sleepers(cfg: &Cfg) -> Manifold {
    let [x, y, z, yaw] = SLEEPER;
    // hanging frames: z points down, the face still looks to -y
    let vampire = vampire(cfg, &Local::new(v(x, y, z), rot(0.0, 180.0, yaw), 0.92));
    let on = |a: usize, t: f64| V3(std::array::from_fn(|i| PERCH[a][i] + t * (PERCH[a + 1][i] - PERCH[a][i])));
    let hanging = hanging_bat(cfg, &Local::new(on(1, 0.3) + v(-0.5, 0.0, 0.0), rot(0.0, 180.0, 10.0), 1.0));
    let sitting = sitting_bat(cfg, &Local::new(on(2, 0.0) + v(-0.3, 0.0, 0.9), rot(0.0, 0.0, 35.0), 1.0));
    union(&[vampire, hanging, sitting].map(|o| solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))))
}

/// Half width and half depth of the closed cape at the height z above his soles: hem, ribbon round the shins, hips, shoulders.
fn cape(z: f64) -> [f64; 2] {
    let zs = [5.0, 6.8, 9.0, 14.0, 18.0, 20.6, 22.4];
    [
        interp(z, &zs, &[2.3, 1.75, 2.3, 2.7, 3.15, 3.2, 1.5]),
        interp(z, &zs, &[1.9, 1.4, 1.75, 2.0, 2.3, 2.15, 1.3]),
    ]
}

/// A vampire, 27 mm tall, asleep in the hanging frame k: the origin lies in the middle of the limb, z runs from his soles to his
/// crown.
fn vampire(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let least = |r: f64| r.max(cfg.min_feature() / 2.0 / k.s);
    let mut o = Vec::new();
    // his legs come down behind the limb, his feet are hooked over it
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.95 * s, 1.0, 6.5], [0.95 * s, 1.0, 0.0], 1.0, 0.75), 0.2));
        o.push(add(k.cone([0.95 * s, 1.0, 0.0], [0.95 * s, 0.8, -1.2], 0.75, 0.7), 0.15));
        o.push(add(k.cone([0.95 * s, 0.8, -1.25], [0.95 * s, -1.2, -1.35], 0.7, 0.62), 0.15));
        o.push(add(k.cone([0.95 * s, -1.2, -1.35], [0.95 * s, -1.75, -0.5], 0.62, 0.55), 0.12));
        // trouser cuff
        o.push(add(Ring(k.p(0.95 * s, 1.0, 2.6), k.dir(0.0, 0.0, 1.0), 0.75 * k.s, 0.3), 0.08));
    }
    // a hole in the left stocking: the big toe has come out
    o.push(add(k.sphere([0.6, -2.1, -0.2], least(0.36)), 0.03));
    // everything else hangs in line with the legs
    let b = Local::new(k.p(0.0, 0.7, 0.0), k.r, k.s);
    let half = b.r.extent(v(3.8, 3.0, 9.6) * b.s);
    let mid = b.p(0.0, 0.0, 13.7);
    let deep = cfg.pick(0.2, 0.26);
    let wrap = move |p: V3| {
        let q = b.local(p);
        let [w, t] = cape(q[2]);
        let e = (q[0] / w).hypot(q[1] / t);
        let a = q[0].atan2(-q[1]);
        // folds that run from the shoulders to the ribbon; the hem below it is frilled
        let fade = ((21.0 - q[2]) / 4.0).clamp(0.0, 1.0);
        let fold = deep * fade * (9.0 * a + 0.12 * q[2]).sin();
        let ribbon = 0.28 * (1.0 - ((q[2] - 6.8) / 0.55).powi(4)).max(0.0);
        (0.8 * ((e - 1.0) * t - fold - ribbon)).max(5.0 - q[2]).max(q[2] - 22.4) * b.s
    };
    o.push(add(Func(wrap, mid - half, mid + half), 0.2));
    // the edge of the cape crosses his front from the right shoulder to the left shin
    let front = |x: f64, z: f64, out: f64| {
        let [w, t] = cape(z);
        [x, -(t + out) * (1.0 - (x / w).powi(2)).max(0.0).sqrt(), z]
    };
    let edge = [(-1.3, 20.6), (-0.7, 18.4), (0.1, 15.0), (0.8, 11.5), (1.0, 8.6), (0.8, 7.0)].map(|(x, z)| front(x, z, 0.1));
    o.push(add(b.vine(&edge, &[least(0.34); 6]), 0.12));
    // bow of the ribbon
    for s in [-1.0, 1.0] {
        o.push(add(b.ell_r([0.75 * s, -1.75, 6.8], [0.8, least(0.4), 0.5], rot(0.0, 18.0 * s, 0.0)), 0.08));
    }
    o.push(add(b.sphere([0.0, -1.85, 6.8], least(0.42)), 0.05));
    // pale hands crossed on his chest hold it shut
    for (s, z, y) in [(-1.0, 18.5, 0.25), (1.0, 17.3, 0.3)] {
        let (wrist, hand) = (front(1.5 * s, z - 0.9, y), front(0.35 * s, z, y + 0.1));
        o.push(add(b.cone(wrist, hand, 0.62, 0.6), 0.15));
        let fingers: &[f64] = cfg.choose(&[-0.55, -0.1, 0.35], &[-0.2]);
        for &f in fingers {
            let r = cfg.pick(0.27, 0.6);
            o.push(add(b.cone(front(0.2 * s, z + f, y + 0.25), front(-0.95 * s, z + f * 1.3 + 0.35, y + 0.1), r, r), 0.05));
        }
    }
    // high collar, open in front, its two points beside his jaw
    let (thick, top) = (cfg.pick(0.7, 1.15), 24.9);
    let reach = b.r.extent(v(3.7, 3.7, 2.4) * b.s);
    let neck = b.p(0.0, 0.0, 23.0);
    let collar = move |p: V3| {
        let q = b.local(p);
        let r = 1.95 + 0.33 * (q[2] - 21.2);
        // it rises toward the points
        let rim = top - 0.35 * (q[1] + 0.9).max(0.0);
        let wall = ((q[0].hypot(q[1]) - r) * 0.95).abs() - thick / 2.0;
        wall.max(-q[1] - 0.9).max(20.9 - q[2]).max(0.9 * (q[2] - rim)) * b.s
    };
    o.push(add(Func(collar, neck - reach, neck + reach), 0.12));
    // head: gaunt, pointed ears, long nose, mouth open to snore
    o.extend([
        add(b.cone([0.0, 0.1, 21.6], [0.0, -0.1, 23.6], 1.05, 1.0), 0.2),
        add(b.ell([0.0, -0.1, 24.7], [1.5, 1.7, 1.75]), 0.2),
        add(b.ell([0.0, -0.75, 23.4], [0.98, 1.05, 0.95]), 0.3),
        add(b.sphere([0.0, -1.5, 22.85], 0.42), 0.2),
        add(b.cone([0.0, -1.7, 24.75], [0.0, -2.35, 24.2], 0.3, least(0.36)), 0.1),
        sub(b.ell([0.0, -1.85, 23.45], [0.5, 0.6, 0.33]), 0.06),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(b.ell([0.85 * s, -1.05, 24.05], [0.5, 0.5, 0.35]), 0.2));
        o.push(add(b.cone([1.4 * s, 0.1, 24.2], [1.95 * s, 0.4, 25.4], least(0.45), cfg.pick(0.22, 0.55)), 0.08));
        // the sleeping mask bulges over the eyes
        o.push(add(b.ell([0.68 * s, -1.5, 25.05], [0.75, 0.45, 0.52]), 0.08));
        if !cfg.fdm {
            // fangs, from the upper lip toward the chin
            o.push(add(b.cone([0.3 * s, -1.62, 23.85], [0.3 * s, -1.66, 23.2], 0.18, 0.1), 0.03));
        }
    }
    o.push(add(Ring(b.p(0.0, -0.1, 25.05), b.dir(0.0, 0.0, 1.0), 1.5 * b.s, least(0.26)), 0.05));
    // the nightcap obeys the law of gravity
    o.extend([
        add(Ring(b.p(0.0, 0.05, 26.0), b.dir(0.0, 0.0, 1.0), 1.25 * b.s, 0.45), 0.08),
        add(b.vine(&[[0.0, 0.05, 26.0], [0.05, 0.2, 27.4], [0.15, 0.35, 29.0], [0.05, 0.25, 30.6]], &[1.4, 1.15, 0.75, 0.5]), 0.12),
        add(b.sphere([0.0, 0.2, 31.3], 0.85), 0.06),
    ]);
    if !cfg.fdm {
        // creases round the cap, tufts of the bobble
        for (z, r) in [(27.6, 1.12), (28.7, 0.85)] {
            o.push(sub(Ring(b.p(0.1, 0.25, z), b.dir(0.12, 0.0, 1.0), r * b.s, 0.13), 0.06));
        }
        for i in 0..8 {
            let (s, c) = (f64::from(i) * std::f64::consts::FRAC_PI_4).sin_cos();
            o.push(sub(b.cone([0.85 * c, 0.2 + 0.85 * s, 30.8], [0.8 * c, 0.2 + 0.8 * s, 31.9], 0.1, 0.1), 0.04));
        }
    }
    o
}

/// Head of a bat in the frame h (nose to -y, ears to +z): large ears, short snout. asleep: the eyes are shut.
fn bat_head(cfg: &Cfg, h: &Local, asleep: bool) -> Vec<Op> {
    let mut o = vec![
        add(h.sphere([0.0, 0.0, 0.0], 0.95), 0.15),
        add(h.ell([0.0, -0.8, -0.2], [0.5, 0.5, 0.42]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        let (a, b) = ([0.55 * s, 0.15, 0.6], [0.95 * s, 0.15, 1.95]);
        o.push(add(h.cone(a, b, 0.55, cfg.pick(0.3, 0.5)), 0.08));
        if !cfg.fdm {
            o.push(sub(h.cone([0.65 * s, -0.4, 0.9], [0.9 * s, -0.2, 1.7], 0.24, 0.14), 0.05));
        }
        if !asleep {
            o.push(add(h.sphere([0.42 * s, -0.8, 0.28], cfg.pick(0.27, 0.36)), 0.03));
        } else if !cfg.fdm {
            // closed lids
            o.push(sub(h.cone([0.25 * s, -0.95, 0.2], [0.62 * s, -0.78, 0.15], 0.09, 0.09), 0.03));
        }
    }
    o
}

/// Wings folded round a bat's body, from z0 to z1 in the frame k: the bones of the hands and the slit where the wings meet.
fn folded_wings(cfg: &Cfg, k: &Local, z0: f64, z1: f64) -> Vec<Op> {
    let (m, h) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
    let on = |a: f64, z: f64, r: f64| {
        let q = (1.0 - ((z - m) / (h + 0.25)).powi(2)).max(0.0).sqrt();
        let (s, c) = a.to_radians().sin_cos();
        [1.35 * r * q * s, -1.15 * r * q * c, z]
    };
    let mut o = vec![add(k.ell([0.0, 0.0, m], [1.35, 1.15, h + 0.25]), 0.1)];
    let ribs: &[f64] = cfg.choose(&[-120.0, -75.0, -32.0, 32.0, 75.0, 120.0], &[-60.0, 60.0]);
    for &a in ribs {
        let line = [0.12, 0.4, 0.7, 0.92].map(|f| on(a * (0.55 + 0.45 * (1.0 - f)), z0 + f * (z1 - z0), 1.0));
        o.push(add(k.vine(&line, &[cfg.pick(0.2, 0.45); 4]), 0.08));
    }
    let slit = [0.15, 0.4, 0.65, 0.85].map(|f| on(0.0, z0 + f * (z1 - z0), 1.02));
    o.push(sub(k.vine(&slit, &[cfg.pick(0.14, 0.2); 4]), 0.05));
    o
}

/// Bat asleep in the hanging frame k, whose origin lies in the middle of the limb; 9 mm long.
fn hanging_bat(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = folded_wings(cfg, k, 2.2, 6.9);
    let r = cfg.pick(0.38, 0.55);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.5 * s, 0.0, 3.2], [0.5 * s, 0.0, 1.0], 0.5, r), 0.12));
    }
    o.extend(bat_head(cfg, &Local::new(k.p(0.0, -0.25, 7.5), k.r, 0.9), true));
    o
}

/// Bat that sits upright on z = 0, its head turned to the sleeper and bent over him; 7 mm high.
fn sitting_bat(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = folded_wings(cfg, k, 0.2, 4.4);
    let r = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.6 * s, -0.7, 0.25], [r, 0.7, r]), 0.08));
    }
    o.extend(bat_head(cfg, &Local::new(k.p(0.1, -0.3, 4.9), k.r * rot(0.0, 0.0, 40.0) * rot(24.0, 0.0, 0.0), 0.9), false));
    o
}

/// What the vampire has put down under his limb: shoes and hat, and the rat in the hat.
fn belongings(cfg: &Cfg) -> Manifold {
    // sunk a little: the earth is up to 0.3 mm lower than ZG
    let on = |x: f64, y: f64, yaw: f64| Local::new(v(x, y, ZG - 0.3), rot(0.0, 0.0, yaw), 1.0);
    let scene = [
        [shoe(cfg, &on(7.9, -9.2, 14.0), false), shoe(cfg, &on(9.9, -8.7, 14.0), true)].into_iter().flatten().collect(),
        top_hat(cfg, &on(3.0, -9.3, -12.0)),
    ];
    union(&scene.map(|o: Vec<Op>| solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))))
}

/// Low shoe with a pointed toe, 4.4 mm long, its toe to -y. sock: a stocking hangs out of it.
fn shoe(cfg: &Cfg, k: &Local, sock: bool) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, -0.9, 0.55], [0.82, 1.35, 0.6]), 0.0),
        add(k.cone([0.0, -1.2, 0.5], [0.0, -2.0, 0.45], 0.6, 0.45), 0.2),
        add(k.ell([0.0, 0.7, 0.95], [0.85, 1.25, 1.05]), 0.25),
        // heel and sole
        add(k.cuboid([0.0, 1.15, 0.3], [0.78, 0.75, 0.6], 0.15), 0.05),
        sub(k.ell([0.0, 0.75, 2.1], [0.48, 0.8, 0.95]), 0.08),
        // bow on the instep
        add(k.ell([0.0, -0.45, 1.25], [0.7, cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.5)]), 0.05),
    ];
    if sock {
        let r = cfg.pick(0.42, 0.55);
        o.push(add(k.vine(&[[0.0, 0.7, 1.4], [0.25, 0.8, 2.2], [0.95, 0.9, 1.9], [1.2, 0.8, 1.0], [1.25, 0.3, 0.5]], &[r; 5]), 0.06));
    }
    o
}

/// Top hat that stands on its crown on z = 0, 5.4 mm across the brim, with a rat looking out of it to -y.
fn top_hat(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.disc([0.0; 3], [0.0, 0.0, 3.6], 2.05, 1.8, 0.15), 0.0),
        // the brim, chamfered below so that it prints without supports
        add(k.disc([0.0, 0.0, 2.9], [0.0, 0.0, 3.7], 1.9, 2.7, 0.1), 0.05),
        add(k.disc([0.0, 0.0, 3.6], [0.0, 0.0, 4.1], 2.7, 2.7, 0.15), 0.0),
        // ribbon
        add(k.disc([0.0, 0.0, 2.1], [0.0, 0.0, 2.8], 2.1, 2.1, 0.1), 0.03),
        sub(k.disc([0.0, 0.0, 1.2], [0.0, 0.0, 5.0], 1.2, 1.35, 0.1), 0.1),
        // the rat
        add(k.ell([0.0, 0.1, 2.4], [1.05, 1.05, 1.6]), 0.05),
        add(k.cone([0.0, 0.0, 3.4], [0.0, -0.3, 4.7], 0.95, 0.8), 0.15),
        add(k.ell([0.0, -0.6, 5.0], [0.8, 1.05, 0.75]), 0.15),
        add(k.cone([0.0, -1.2, 4.9], [0.0, -2.0, 4.75], 0.55, cfg.pick(0.3, 0.5)), 0.12),
        // its tail over the brim
        add(k.vine(&[[0.4, 0.7, 3.0], [0.9, 1.5, 4.3], [1.7, 2.1, 4.3], [2.3, 2.0, 3.6], [2.55, 1.5, 3.0]], &[cfg.pick(0.38, 0.5); 5]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.7 * s, -0.2, 5.65], [0.5, cfg.pick(0.3, 0.5), 0.55]), 0.06));
        o.push(add(k.sphere([0.42 * s, -1.35, 5.3], cfg.pick(0.22, 0.32)), 0.03));
        // forepaws on the brim
        o.push(add(k.cone([0.65 * s, -0.6, 4.0], [0.75 * s, -1.75, 4.2], cfg.pick(0.38, 0.5), cfg.pick(0.32, 0.5)), 0.06));
        if !cfg.fdm {
            o.push(sub(k.ell([0.72 * s, -0.55, 5.7], [0.26, 0.2, 0.3]), 0.04));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cage hangs on its chain in one piece, and the chain reaches the limb.
    #[test]
    fn the_cage_hangs() {
        for fdm in [false, true] {
            let m = hanging(&Cfg { fdm, ..Cfg::default() });
            assert_eq!(m.decompose().len(), 1, "fdm {fdm}");
            let b = crate::kits::village::bounds(&m);
            assert!((b[2] - 25.0).abs() < 1e-3 && b[5] > HOOK[2] && b[0] > -H && b[1] > -H, "fdm {fdm}: {b:.2?}");
        }
    }
}
