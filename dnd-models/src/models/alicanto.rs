//! Alicanto (#2828), Large, 50 mm base: the bird of Chilean miners' folklore that lives among the ore hills of the Atacama and eats gold and
//! silver. When it has eaten its fill it is too heavy to fly.
//! Here it has. It sits in a mine cart full of ore, belly bulging with lumps, feet over the front rim, wings spread, scarf streaming, eyes
//! shut, and believes that it is flying. A viscacha in a miner's helmet does the pushing.
//! Everything on the track is given in the frame `track`: the cart rolls toward its -y, to the right front of the base (x > 0, y < 0).
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::fire_kin::lick;
use crate::kits::folk::curve;
use crate::kits::legends::{eye, floor, fur, hide, on, shingles, soil, TOP as H, WIDE};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::sculpt::{self, hull, vine, Boulder};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2828;
/// Middle of the cart along the track, bottom and top of its tub.
const CART: f64 = -4.0;
const TUB: [f64; 2] = [4.3, 10.6];
const RAIL: f64 = 3.9;
/// Trunk of the bird: middle and radii.
const BODY: [[f64; 3]; 2] = [[0.0, -4.2, 14.0], [5.5, 6.2, 5.4]];
/// Height of the axis about which the bird banks.
const BANK: f64 = 15.0;
/// Shoulder, elbow and wrist of a wing before banking.
const ARM: [V3; 3] = [v(3.8, -4.4, 16.0), v(8.2, -3.6, 19.2), v(12.2, -3.8, 21.4)];
/// Tips of the flight feathers, from the body outward.
const TIPS: [V3; 10] = [
    v(6.6, -1.6, 15.6), v(9.2, -1.4, 15.2), v(11.8, -1.4, 15.5), v(14.2, -1.6, 16.4), v(16.4, -1.8, 17.8),
    v(18.2, -2.2, 19.6), v(19.3, -2.6, 21.7), v(19.5, -3.0, 23.9), v(18.8, -3.4, 26.0), v(17.4, -3.8, 27.7),
];

fn track() -> Local {
    Local::new(on(0.3, -0.2, 0.0), rot(0.0, 0.0, 55.0), 1.0)
}

/// Head of the bird, turned to the viewer and thrown back with delight.
fn bird_head() -> Local {
    let k = track();
    Local::new(k.p(-0.4, -11.4, 22.6), k.r * rot(-8.0, -6.0, -30.0), 1.15)
}

/// Head of the viscacha, turned to the viewer.
fn pusher_head() -> Local {
    let k = track();
    Local::new(k.p(-2.0, 7.4, 11.4), k.r * rot(4.0, 8.0, -48.0), 1.1)
}

/// Half width and half length of the tub at a height.
fn tub_half(z: f64) -> [f64; 2] {
    let t = (z - TUB[0]) / (TUB[1] - TUB[0]);
    [3.7 + 1.9 * t, 5.8 + 1.6 * t]
}

/// Point of a wing in the world; the bird banks, its right wing (q = -1) is up.
fn wing_at(q: f64, p: V3) -> V3 {
    let (s, c) = (if q < 0.0 { 17.0f64 } else { -7.0 }).to_radians().sin_cos();
    let z = p[2] - BANK;
    track().p(q * (p[0] * c - z * s), p[1], BANK + p[0] * s + z * c)
}

fn rails(o: &mut Vec<Op>, cfg: &Cfg) {
    let k = track();
    for (i, y) in [-20.0f64, -15.4, -10.8, -6.2, -1.6, 3.0, 7.6, 12.2, 16.8].into_iter().enumerate() {
        let turn = rot(0.0, 0.0, [1.5, -2.0, 0.5, 2.0, -1.0][i % 5]);
        // the outer ones are shorter, to stay on the base
        let half = if y.abs() > 18.0 { 5.4 } else { 6.0 };
        o.push(add(hide(k.cuboid_r([0.0, y, 0.45], [half, 1.05, 0.7], 0.2, turn), 1.2, 0.1, SEED + i as u64), 0.05));
        if !cfg.fdm {
            for x in [-RAIL - 0.95, -RAIL + 0.95, RAIL - 0.95, RAIL + 0.95] {
                o.push(add(k.sphere([x, y + 0.2, 1.15], 0.3), 0.03)); // spikes
            }
        }
    }
    for x in [-RAIL, RAIL] {
        o.push(add(k.cuboid([x, 0.0, 1.2], [0.62, 22.2, 0.24], 0.1), 0.05));
        o.push(add(k.cuboid([x, 0.0, 1.45], [0.42, 22.2, 0.4], 0.12), 0.05));
    }
}

fn wheel(o: &mut Vec<Op>, cfg: &Cfg, x: f64, y: f64) {
    let k = track();
    let s = x.signum();
    let z = 3.7;
    let at = |dx: f64| [x + s * dx, y, z];
    o.push(add(k.disc(at(-0.8), at(0.75), 1.95, 1.9, 0.12), 0.03));
    o.push(sub(k.disc(at(0.4), at(1.6), 1.4, 1.45, 0.08), 0.03));
    for i in 0..cfg.choose(5, 4) {
        let (n, c) = (TAU * (f64::from(i) + 0.3) / cfg.choose(5.0, 4.0)).sin_cos();
        let r = cfg.pick(0.26, 0.38);
        o.push(add(k.cone([x + s * 0.4, y, z], [x + s * 0.4, y + 1.55 * n, z + 1.55 * c], r, r), 0.05));
    }
    o.push(add(k.disc(at(0.0), at(1.0), 0.6, 0.5, 0.12), 0.04));
}

fn cart(o: &mut Vec<Op>, cfg: &Cfg) {
    let k = track();
    // axles in a solid frame, so that nothing below the tub hangs free
    o.push(add(k.cuboid([0.0, CART, 3.6], [3.0, 6.0, 1.0], 0.2), 0.05));
    for y in [CART - 3.6, CART + 3.6] {
        for x in [-RAIL, RAIL] {
            wheel(o, cfg, x, y);
        }
    }
    let mid = 0.5 * (TUB[0] + TUB[1]);
    let half = tub_half(mid);
    let up = 0.5 * (TUB[1] - TUB[0]);
    let tilt = [1.9 / (TUB[1] - TUB[0]), 1.6 / (TUB[1] - TUB[0])];
    let shell = |thinner: f64, floor: f64, top: f64| {
        let n = [
            k.dir(1.0, 0.0, -tilt[0]), k.dir(-1.0, 0.0, -tilt[0]), k.dir(0.0, 1.0, -tilt[1]), k.dir(0.0, -1.0, -tilt[1]), UP, -UP,
        ];
        let (a, b) = (half[0] / 1f64.hypot(tilt[0]) - thinner, half[1] / 1f64.hypot(tilt[1]) - thinner);
        hull(k.p(0.0, CART, mid), &n, &[a, a, b, b, top, floor], 11.0)
    };
    o.push(add(shell(0.0, up, up), 0.05));
    let ring = |z: f64, more: f64| {
        let [a, b] = tub_half(z).map(|h| h + more);
        [k.p(-a, CART - b, z), k.p(a, CART - b, z), k.p(a, CART + b, z), k.p(-a, CART + b, z), k.p(-a, CART - b, z)]
    };
    let w = cfg.pick(0.16, 0.24);
    for z in [6.3, 8.3] {
        ring(z, 0.0).windows(2).for_each(|p| o.push(sub(Cone(p[0], p[1], w, w), 0.03)));
    }
    o.push(sub(shell(0.95, -1.9, up + 2.0), 0.05));
    ring(TUB[1], -0.1).windows(2).for_each(|p| o.push(add(Cone(p[0], p[1], 0.58, 0.58), 0.05)));
    // iron straps with rivets: the corners, and two on each side
    let thick = cfg.pick(0.5, 0.7);
    let mut strap = |fx: f64, fy: f64, side: V3| {
        let at = |z: f64| {
            let [a, b] = tub_half(z);
            k.p(fx * a, CART + fy * b, z)
        };
        o.push(add(FlatCone::new(at(TUB[0] + 0.2), at(TUB[1] - 0.2), 0.62, 0.62, thick, side), 0.04));
        let out = (at(7.0) - k.p(fx * tub_half(7.0)[0] * f64::from(fx.abs() < 0.99), CART + fy * tub_half(7.0)[1] * f64::from(fy.abs() < 0.99), 7.0)).unit();
        for z in [5.3, 7.3, 9.3] {
            o.push(add(crate::sdf::Sphere(at(z) + out * (0.5 * thick), cfg.pick(0.27, 0.38)), 0.03));
        }
    };
    let (along, across) = (k.dir(0.0, 1.0, 0.0), k.dir(1.0, 0.0, 0.0));
    for s in [-1.0, 1.0] {
        for f in [-0.86, 0.0, 0.86] {
            strap(s, f, along);
        }
        for f in [-0.8, 0.8] {
            strap(f, s, across);
        }
    }
    // coupling hook at the front
    let y = CART - 6.0;
    o.push(add(k.vine(&[[0.0, y + 0.6, 3.7], [0.0, y - 1.5, 3.7], [0.0, y - 2.6, 4.2], [0.0, y - 2.3, 5.1]], &[0.6, 0.55, 0.5, cfg.pick(0.36, 0.45)]), 0.08));
}

/// Lumps of ore round the bird, on the ground, and the outcrop it has pecked at.
fn ore(o: &mut Vec<Op>, cfg: &Cfg) {
    let k = track();
    let mut g = Rng::new(SEED + 20);
    let mut lump = |x: f64, y: f64, z: f64, r: f64, o: &mut Vec<Op>| {
        let radii = v(r * g.uniform(0.9, 1.15), r * g.uniform(0.85, 1.1), r * g.uniform(0.8, 1.0));
        let turn = rot(g.uniform(0.0, 90.0), g.uniform(0.0, 90.0), 0.0);
        let seed = SEED + 100 + o.len() as u64;
        o.push(add(Boulder::new(k.p(x, y, z), radii, turn, seed, 11, 0.12), 0.05));
    };
    let n = 18;
    for i in 0..n {
        let (s, c) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
        // along the inside of the rim, on a rounded rectangle
        let q = 1.0 / (c.powi(4) + s.powi(4)).powf(0.25);
        lump(4.1 * c * q, CART + 5.9 * s * q, 10.2, if i % 3 == 0 { 1.45 } else { 1.15 }, o);
    }
    // dropped along the track
    for (x, y, r) in [(-8.2, -4.0, 1.0), (-9.6, -2.4, 0.75), (-7.6, 0.8, 0.8), (8.4, -9.6, 1.1), (9.8, -8.0, 0.8), (-7.4, -13.4, 0.9), (7.8, 6.8, 0.9), (0.4, -16.6, 0.85)] {
        lump(x, y, 0.45 * r + 0.35, r, o);
    }
    // outcrop behind the cart, with a hollow pecked into it and a vein of nuggets
    for (x, y, z, r) in [(14.6, 4.0, 2.4, 4.6), (16.2, -0.4, 1.2, 3.0), (12.0, 7.6, 1.2, 3.0), (15.4, 6.4, 5.0, 3.0)] {
        lump(x, y, z, r, o);
    }
    o.push(sub(k.sphere([10.6, 1.6, 4.2], 1.9), 0.1));
    for (x, y, z) in [(11.2, 4.6, 5.2), (11.4, 5.4, 4.0), (12.6, 3.4, 6.2), (12.0, 0.6, 3.0), (13.6, -1.4, 3.2)] {
        lump(x, y, z, cfg.pick(0.75, 0.9), o);
    }
}

/// Wing with three layers of feathers, the outer face to the front.
fn wing(o: &mut Vec<Op>, cfg: &Cfg, q: f64) {
    let [root, elbow, wrist] = ARM;
    let at = |p: V3| wing_at(q, p);
    o.push(add(curve(&[at(root), at(elbow), at(wrist)], &[2.0, 1.45, 1.0]), 0.7));
    let front = track().dir(0.0, -1.0, 0.0);
    let thick = cfg.pick(0.72, 1.0);
    let last = (TIPS.len() - 1) as f64;
    for (i, tip) in TIPS.into_iter().enumerate() {
        let t = i as f64 / last;
        let base = if t < 0.5 { root.lerp(elbow, 0.35 + 1.3 * t) } else { elbow.lerp(wrist, 2.0 * t - 1.0) };
        let tip = tip + v(0.0, 0.18 * (i % 2) as f64, 0.0);
        // flight feather, longer covert, short covert: each layer lies before the one below it
        for (layer, (reach, w0, w1)) in [(1.0, 0.8, 0.72), (0.6, 0.85, 0.85), (0.33, 0.85, 0.8)].into_iter().enumerate() {
            let lift = v(0.0, -0.36 * layer as f64, 0.0);
            let (a, b) = (at(base + lift), at(base.lerp(tip, reach) + lift));
            let side = front.cross((b - a).unit());
            let wide = cfg.pick(1.18, 1.25);
            let m = a.lerp(b, 0.7);
            o.push(add(FlatCone::new(a, m, w0, wide * w1, thick, side), 0.05));
            o.push(add(FlatCone::new(m, b, wide * w1, 0.5, thick, side), 0.03));
            if layer == 0 && !cfg.fdm {
                // shaft
                let out = front * (0.5 * thick);
                o.push(add(Cone(a.lerp(b, 0.5) + out, a.lerp(b, 0.94) + out, 0.15, 0.1), 0.03));
            }
        }
    }
}

fn bird(o: &mut Vec<Op>, cfg: &Cfg) {
    let k = track();
    let [c, r] = BODY;
    let h = bird_head();
    let body = (k.p(c[0], c[1], c[2]), V3(r), k.r);
    o.push(add(Ellipsoid(body.0, body.1, body.2), 0.1));
    // crop and neck
    o.push(add(k.ell([0.0, -8.2, 16.4], [3.4, 3.0, 3.3]), 1.0));
    o.push(add(curve(&[k.p(0.0, -8.0, 16.6), k.p(-0.1, -10.4, 19.0), h.p(0.0, 0.5, -0.4)], &[2.7, 2.0, 1.75]), 0.8));
    // no feathers in the cart, on the crop, under the wings, or where the lumps show
    let keep = move |p: V3| {
        let q = k.local(p);
        q[2] > 12.4 && q[1] > -7.6 && !(q[0].abs() > 3.4 && (q[1] - ARM[0][1]).abs() < 2.4 && q[2] > 14.0)
    };
    o.extend(shingles(cfg, body, (0.95, 1.25), SEED + 40, keep));
    // the last meal shows through the skin
    for (i, (x, y, z)) in [(-3.6, -8.4, 13.2), (-1.3, -9.9, 13.6), (1.5, -9.8, 13.3), (3.7, -8.2, 13.4), (-2.7, -9.7, 15.6), (2.6, -9.9, 15.4), (-4.9, -6.6, 14.6), (0.0, -10.6, 15.6)]
        .into_iter()
        .enumerate()
    {
        let turn = rot(31.0 * i as f64, 57.0 * i as f64, 0.0);
        o.push(add(Boulder::new(k.p(x, y, z), v(1.35, 1.2, 1.25), turn, SEED + 60 + i as u64, 10, 0.12), 0.3));
    }
    for q in [-1.0, 1.0] {
        wing(o, cfg, q);
        // leg over the rim, toes spread in the wind
        let (knee, foot) = (k.p(2.5 * q, -9.6, 11.6), k.p(3.0 * q, -13.0, 12.0));
        o.push(add(Cone(k.p(2.4 * q, -7.6, 12.2), knee, 1.7, 1.2), 0.4));
        o.push(add(Cone(knee, foot, 0.85, 0.75), 0.2));
        for a in [-38.0f64, 0.0, 38.0] {
            let (s, c) = a.to_radians().sin_cos();
            let d = k.dir(s, -0.35, c);
            let e = foot + d * 2.5;
            o.push(add(curve(&[foot, foot + d * 1.3 - k.dir(0.0, 1.0, 0.0) * 0.25, e], &[0.72, 0.6, 0.55]), 0.15));
            o.push(add(Cone(e, e + (d + k.dir(0.0, 0.6, 0.0)).unit() * 1.0, 0.45, cfg.pick(0.2, 0.42)), 0.05));
        }
        o.push(add(Cone(foot, foot - UP * 1.2 - k.dir(0.0, 1.0, 0.0) * 0.6, 0.6, cfg.pick(0.28, 0.42)), 0.1));
    }
    // fan of the tail, raised over the back rim
    let root = k.p(0.0, 0.4, 15.4);
    let back = k.dir(0.0, 0.75, -0.66);
    for (i, x) in linspace(-1.0, 1.0, 7).enumerate() {
        let tip = k.p(5.6 * x, 5.6 - 0.8 * x * x, 21.6 - 2.0 * x * x) + back * (0.2 * (i % 2) as f64);
        let side = back.cross((tip - root).unit());
        let (a, m) = (root + k.dir(1.0, 0.0, 0.0) * (1.6 * x), root.lerp(tip, 0.72));
        o.push(add(FlatCone::new(a, m, 0.8, 1.05, cfg.pick(0.75, 1.0), side), 0.08));
        o.push(add(FlatCone::new(m, tip, 1.05, 0.55, cfg.pick(0.75, 1.0), side), 0.03));
    }
}

/// Blissful face, crest and the scarf in the wind that only the bird can feel.
fn bird_face(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, h) = (track(), bird_head());
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.95, 2.25, 1.95]), 0.4));
    // upper half of the bill with its hook, lower half, open in a smile
    o.push(add(h.vine(&[[0.0, -1.3, 0.15], [0.0, -2.9, 0.1], [0.0, -4.1, -0.45], [0.0, -4.35, -1.35]], &[1.15, 0.95, 0.62, cfg.pick(0.24, 0.42)]), 0.12));
    o.push(add(h.vine(&[[0.0, -1.2, -1.05], [0.0, -2.5, -1.5], [0.0, -3.35, -1.65]], &[0.85, 0.6, cfg.pick(0.32, 0.42)]), 0.1));
    let line = cfg.pick(0.14, 0.21);
    for s in [-1.0, 1.0] {
        // corner of the mouth, drawn up into the cheek
        o.push(add(h.ell([1.35 * s, -1.25, -0.55], [0.62, 0.7, 0.55]), 0.2));
        o.push(sub(h.vine(&[[0.75 * s, -2.75, -0.75], [1.15 * s, -2.05, -0.6], [1.75 * s, -1.55, 0.05]], &[line, 1.2 * line, line]), 0.03));
        // shut eye: a lid with a happy arch
        o.push(add(h.ell([1.12 * s, -1.3, 0.62], [0.78, 0.72, 0.72]), 0.08));
        let arch: Vec<V3> = linspace(-1.0, 1.0, 7)
            .map(|t| h.p(1.12 * s, -1.3, 0.62) + h.r * v(0.6 * s - 0.5 * t * s, -0.62 - 0.12 * t, 0.42 - 0.62 * t * t).unit() * (0.76 * h.s))
            .collect();
        o.push(sub(curve(&arch, &[line * h.s]), 0.03));
        o.push(sub(h.sphere([0.5 * s, -3.0, 0.72], cfg.pick(0.17, 0.24)), 0.03)); // nostril
    }
    // crest, blown back
    for (x, y, z, r) in [(0.0, 3.6, 3.9, 0.62), (-0.9, 3.9, 2.8, 0.55), (0.9, 3.9, 2.8, 0.55), (0.0, 1.8, 4.6, 0.58)] {
        let (a, b) = (h.p(0.4 * x, 0.2, 1.5), h.p(x, y, z));
        o.push(add(curve(&[a, a.lerp(b, 0.5) + UP * 0.5, b], &[0.55, cfg.pick(0.42, 0.5)]), 0.12));
        o.push(add(Ellipsoid(b, v(r, cfg.pick(0.4, 0.5), 1.15), basis(b - a, UP)), 0.1));
    }
    // scarf: two turns round the neck, two ends behind
    let (c, up) = (k.p(-0.15, -10.35, 19.0), (h.c - k.p(0.0, -9.6, 18.0)).unit());
    let M3([x, y, _]) = basis(up, k.dir(0.0, 1.0, 0.0));
    for (lift, r) in [(-0.45, 2.3), (0.5, 2.15)] {
        let ring: Vec<V3> = linspace(0.0, TAU, 17).map(|a| c + up * (lift + 0.2 * (2.0 * a).sin()) + (x * a.sin() + y * a.cos()) * r).collect();
        o.push(add(curve(&ring, &[0.72]), 0.08));
    }
    let knot = c + y * 2.4 + up * 0.2;
    o.push(add(Ellipsoid(knot, v(1.0, 0.9, 1.0), M3::ID), 0.15));
    for (s, len, rise) in [(-1.0, 1.0, 1.0), (1.0, 0.8, 0.2)] {
        let line = [[0.0, 0.0, 0.0], [0.5 * s, 2.6, 1.4], [1.1 * s, 5.2, 1.3], [1.3 * s, 7.8, 2.6 + rise], [1.8 * s, 10.0, 2.5 + rise]];
        let pts: Vec<V3> = line.iter().map(|p| knot + k.r * v(p[0], p[1] * len, p[2])).collect();
        let pts = sculpt::spline(&pts, 5);
        let t = cfg.pick(0.75, 1.0);
        for w in pts.windows(2) {
            o.push(add(FlatCone::new(w[0], w[1], 0.95, 0.95, t, UP.cross(w[1] - w[0]).unit().lerp(UP * s, 0.25)), 0.05));
        }
        // fringe
        let (e, d) = (pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 2]).unit());
        let side = UP.cross(d).unit();
        for i in cfg.choose(vec![-0.75, 0.0, 0.75], vec![-0.6, 0.6]) {
            o.push(add(Cone(e + side * i, e + side * (1.4 * i) + d * 1.9, cfg.pick(0.32, 0.45), cfg.pick(0.26, 0.42)), 0.05));
        }
    }
}

/// The viscacha that keeps the bird in the air.
fn pusher(o: &mut Vec<Op>, cfg: &Cfg) {
    let (k, h) = (track(), pusher_head());
    let x0 = -1.8;
    let (hips, chest) = (k.p(x0 + 0.2, 11.6, 4.4), k.p(x0, 8.8, 7.6));
    let tail = [k.p(x0 + 0.2, 13.6, 3.8), k.p(x0 + 0.4, 16.2, 3.2), k.p(x0 + 0.8, 18.2, 5.0), k.p(x0 + 1.0, 18.0, 8.0), k.p(x0 + 0.8, 16.2, 9.4)];
    let mut body = vec![
        add(Ellipsoid(hips, v(2.7, 2.8, 2.8), k.r), 0.1),
        add(Cone(hips, chest, 2.5, 2.1), 1.0),
        add(Cone(chest, h.p(0.0, 0.3, -0.5), 1.9, 1.6), 0.8),
        add(curve(&tail, &[1.0, 1.1, 1.35, 1.5, 1.1]), 0.6),
    ];
    // legs: the right one bears the load in front, the left one pushes from behind
    let feet = [(-1.0, 9.8, 0.0), (1.0, 14.2, 0.0)].map(|(s, y, _): (f64, f64, f64)| (s, k.p(x0 + 1.9 * s, y, 1.1)));
    for (s, foot) in feet {
        let knee = hips.lerp(foot, 0.5) + k.dir(0.45 * s, -1.0, 0.25) * 1.7;
        let heel = foot + k.dir(0.0, 1.0, 0.0) * 1.1 + UP * (if s > 0.0 { 0.9 } else { 0.1 });
        body.push(add(curve(&[hips + k.dir(s, 0.0, 0.0) * 1.3, knee, heel], &[2.0, 1.55, 0.9]), 0.5));
        body.push(add(Cone(heel, foot - k.dir(0.0, 1.0, 0.0) * 1.3, 0.85, 0.95), 0.25));
    }
    // the right one at the corner of the rim, the left one below it, clear of the bird's back
    let hands = [(-1.0, -5.3, 9.8), (1.0, 0.5, 8.4)].map(|(s, x, z)| (s, k.p(x, CART + tub_half(9.0)[1] + 0.4, z)));
    for (s, hand) in hands {
        let shoulder = chest + k.dir(s, -0.2, 0.1) * 1.5;
        body.push(add(curve(&[shoulder, k.p(x0 + 2.9 * s, 6.0, 7.0), hand], &[1.15, 0.9, 0.75]), 0.4));
    }
    let limbs = [(chest, hips), (hips, tail[0]), (tail[1], tail[2]), (tail[2], tail[3]), (tail[3], tail[4])];
    let keep = move |p: V3| p[2] > H + 2.2 && h.local(p).len() > 2.9;
    let coat = fur(cfg, &body, &limbs, 1.5, (0.42, 1.7), SEED + 80, keep);
    o.extend(body);
    o.extend(coat);
    let r = cfg.pick(0.36, 0.48);
    for (_, foot) in feet {
        for a in cfg.choose(vec![-0.62, 0.0, 0.62], vec![-0.5, 0.5]) {
            let c = foot + k.r * v(a, -1.7, -0.15);
            o.push(add(Cone(c, c + k.r * v(0.3 * a, -1.1, -0.15), r + 0.1, r), 0.08));
        }
    }
    for (_, hand) in hands {
        for a in cfg.choose(vec![-0.65, 0.0, 0.65], vec![-0.5, 0.5]) {
            o.push(add(Cone(hand + k.r * v(a, -0.2, 0.2), hand + k.r * v(1.4 * a, -0.35, 1.35), r, r), 0.06));
        }
    }
}

/// Its face, with cheeks blown up, and the helmet with a candle.
fn pusher_face(o: &mut Vec<Op>, cfg: &Cfg) {
    let h = pusher_head();
    let line = cfg.pick(0.13, 0.2);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.95, 2.0, 1.8]), 0.3));
    o.push(add(h.ell([0.0, -1.5, -0.45], [1.1, 1.0, 0.9]), 0.35));
    o.push(add(h.ell([0.0, -2.42, -0.05], [0.42, 0.32, 0.32]), 0.05)); // nose
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.15 * s, -1.15, -0.75], [0.95, 0.95, 0.85]), 0.12));
        o.extend(eye(cfg, &h, [0.92 * s, -1.5, 0.45], 0.58, [-0.1, -1.0, 0.75], [0.42, 0.46]));
        // brow, raised in the middle
        o.push(add(h.vine(&[[0.35 * s, -1.95, 1.15], [0.95 * s, -1.85, 1.05], [1.5 * s, -1.4, 0.75]], &[cfg.pick(0.22, 0.34)]), 0.05));
        // long ears, hanging out from under the helmet
        let (a, b) = (h.p(1.5 * s, 0.4, 0.9), h.p(3.9 * s, 0.9, 2.2));
        let m = basis(b - a, h.dir(0.0, -1.0, 0.25));
        o.push(add(Ellipsoid(a.lerp(b, 0.55), v(0.95, cfg.pick(0.5, 0.6), 1.75), m), 0.12));
        o.push(sub(Ellipsoid(a.lerp(b, 0.62) + h.dir(0.0, -1.0, 0.25) * 0.55, v(0.5, 0.32, 1.1), m), 0.05));
        for z in cfg.choose(vec![-0.35, -0.85], vec![]) {
            o.push(add(h.vine(&[[1.0 * s, -1.9, z], [2.1 * s, -2.1, z + 0.05], [3.1 * s, -1.8, z - 0.3]], &[0.16, 0.14, 0.12]), 0.04));
        }
        // beads of sweat
        o.push(add(h.ell([1.62 * s, -1.05, 0.45 - 0.3 * s], [0.26, 0.26, 0.42]), 0.02));
    }
    // front teeth over the lip
    for x in [-0.24, 0.24] {
        o.push(add(h.cuboid([x, -2.25, -1.05], [0.22, cfg.pick(0.2, 0.28), 0.42], 0.06), 0.02));
    }
    o.push(sub(h.vine(&[[-0.95, -2.05, -0.95], [0.0, -2.5, -0.62], [0.95, -2.05, -0.95]], &[line]), 0.03));
    // helmet: dome, ridge, brim, plate with the candle in a lump of clay
    o.push(add(h.ell([0.0, 0.25, 1.35], [2.05, 2.15, 1.55]), 0.06));
    o.push(add(h.disc([0.0, 0.15, 1.1], [0.0, 0.05, 1.5], 2.55, 2.45, 0.15), 0.08));
    o.push(add(h.vine(&[[0.0, -1.7, 1.9], [0.0, 0.2, 2.95], [0.0, 2.0, 2.0]], &[0.34]), 0.08));
    o.push(add(h.ell([0.0, -1.6, 2.2], [0.75, 0.65, 0.6]), 0.1));
    let (a, b) = (h.p(0.0, -1.65, 2.2), h.p(0.0, -1.75, 3.9));
    o.push(add(Cone(a, b, cfg.pick(0.48, 0.55), cfg.pick(0.44, 0.52)), 0.05));
    o.push(lick(cfg, b - UP * 0.1, UP, 1.9, 0.5));
}

/// Pickaxe left on the ground, the prospector's pan with what the bird spat out.
fn tools(o: &mut Vec<Op>, cfg: &Cfg) {
    let r = cfg.r_haft(0.55);
    let (a, b) = (on(-19.6, -8.0, 0.9), on(-12.6, -14.6, 1.1));
    o.push(add(Cone(a, b, r, 1.1 * r), 0.06));
    let d = (b - a).unit();
    let side = UP.cross(d).unit();
    let tip = cfg.pick(0.32, 0.45);
    o.push(add(vine(&[b - side * 4.0 - d * 1.2 - UP * 0.2, b - side * 2.0, b + d * 0.2, b + side * 2.0, b + side * 4.0 - d * 1.2 - UP * 0.2], &[tip, 0.7, 0.95, 0.7, tip]), 0.06));
    let l = Local::new(on(-3.4, -17.4, 0.3), rot(6.0, -5.0, 0.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 1.1], 2.2, 3.3, 0.12), 0.05));
    o.push(sub(l.disc([0.0, 0.0, 0.45], [0.0, 0.0, 1.8], 2.0, 3.3, 0.1), 0.05));
    for (i, (x, y, s)) in [(-0.7, 0.2, 0.85), (0.9, 0.6, 0.7), (0.4, -0.9, 0.7)].into_iter().enumerate() {
        o.push(add(Boulder::new(l.p(x, y, 0.75), V3::splat(s), M3::ID, SEED + 90 + i as u64, 10, 0.08), 0.04));
    }
    // a gold bar would have been too easy: one lies in the pan with a bite out of it
    let bar = l.p(0.0, 1.5, 1.05);
    o.push(add(Cuboid(bar, v(1.3, 0.6, 0.5), 0.12, rot(0.0, 0.0, 14.0)), 0.04));
    o.push(sub(crate::sdf::Sphere(bar + v(1.25, 0.0, 0.5), 0.62), 0.03));
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    // what is cut out of the cart must not cut its load, so the cart comes first
    let mut o = vec![floor(WIDE, soil(cfg, SEED))];
    rails(&mut o, cfg);
    cart(&mut o, cfg);
    ore(&mut o, cfg);
    tools(&mut o, cfg);
    bird(&mut o, cfg);
    bird_face(&mut o, cfg);
    pusher(&mut o, cfg);
    pusher_face(&mut o, cfg);
    o
}

/// Height of the raised wing over the base top.
fn wing_top() -> f64 {
    TIPS.map(|p| wing_at(-1.0, p)[2]).into_iter().fold(0.0, f64::max) + 0.5 - H
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", wing_top())])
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
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let (k, h, w) = (track(), bird_head(), pusher_head());
        let points = [
            ("bird's right eye", h.p(-1.2, -2.3, 0.65)),
            ("bird's left eye", h.p(1.1, -2.35, 0.65)),
            ("bill", h.p(-0.5, -4.8, -0.2)),
            ("right foot", k.p(-3.2, -14.4, 14.0)),
            ("left foot", k.p(2.8, -14.6, 14.0)),
            ("lumps in the belly", k.p(-3.9, -11.0, 14.6)),
            ("viscacha's right eye", w.p(-0.95, -2.35, 0.7)),
            ("viscacha's left eye", w.p(0.95, -2.35, 0.7)),
            ("teeth", w.p(0.0, -2.85, -1.0)),
            ("candle", w.p(0.0, -2.5, 3.6)),
            ("viscacha's right hand", k.p(-6.0, 3.7, 11.8)),
            ("tail of the viscacha", k.p(-3.0, 18.0, 7.0)),
            ("side of the cart", k.p(-6.2, -4.0, 7.3)),
            ("front wheel", k.p(-5.4, -7.6, 4.2)),
            ("bar in the pan", on(-3.6, -16.2, 2.2)),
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
    fn bird_and_viscacha_are_apart() {
        for cfg in both() {
            let (mut a, mut b) = (vec![], vec![]);
            bird(&mut a, &cfg);
            bird_face(&mut a, &cfg);
            pusher(&mut b, &cfg);
            pusher_face(&mut b, &cfg);
            let (a, b) = (boxed(a), boxed(b));
            let k = track();
            let mut least = (f64::INFINITY, V3::default());
            for x in linspace(-9.0, 6.0, 38) {
                for y in linspace(1.0, 13.0, 31) {
                    for z in linspace(8.0, 24.0, 41) {
                        let p = k.p(x, y, z);
                        let d = distance(&a, p).max(0.0) + distance(&b, p).max(0.0);
                        if d < least.0 {
                            least = (d, v(x, y, z));
                        }
                    }
                }
            }
            assert!(least.0 > 0.8, "fdm {}: {:.2} mm at {:?}", cfg.fdm, least.0, least.1);
        }
    }

    #[test]
    fn height_and_outline() {
        let mut wrong = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            let top = wing_top();
            // the height in the Python file
            if (top - 32.7).abs() > 0.3 {
                wrong.push(format!("fdm {}: the wing ends at {top:.2}", cfg.fdm));
            }
            for x in linspace(-24.0, 24.0, 65) {
                for y in linspace(-24.0, 24.0, 65) {
                    if distance(&o, on(x, y, top + 0.25)) < 0.0 {
                        wrong.push(format!("fdm {}: higher than the wing at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, 360.0, 361) {
                let (s, c) = a.to_radians().sin_cos();
                for z in linspace(1.3, 32.7, 100) {
                    if distance(&o, on(24.6 * c, 24.6 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
