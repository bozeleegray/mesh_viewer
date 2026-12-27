//! Allosaurus, Large, 50 mm base: a halfling naturalist has hidden in a hollow log. The allosaurus stands with one foot
//! on it and pushes its jaws at one end; the halfling comes crawling out of the other, reaching for the sketchbook.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, smoothstep, v, UP, V3};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::person;
use crate::kits::place::{two_bone, Local};
use crate::kits::prims::Stone;
use crate::kits::sweep::{scales, Sweep};
use crate::kits::undead::{spline, taper};
use crate::noise::{hide, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 1877;
/// Top of the base.
const H: f64 = 3.6;
/// The log: middle of its two ends, outer radius, radius of the hollow.
const LOG: [V3; 2] = [v(-2.4, -11.8, H + 4.3), v(11.0, -13.0, H + 4.1)];
const LOG_R: f64 = 4.6;
const HOLLOW: f64 = 3.25;

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}
fn log_axis() -> V3 {
    (LOG[1] - LOG[0]).unit()
}
/// The point over the log's bark, `lift` above it, on the ray from the axis through p.
fn on_log(p: V3, lift: f64) -> V3 {
    let w = log_axis();
    let c = LOG[0] + w * (p - LOG[0]).dot(w);
    c + (p - c).unit() * (LOG_R + lift)
}

// ------------------------------------------------------------------ the forest floor

fn log(cfg: &Cfg) -> Vec<Op> {
    let w = log_axis();
    let m = basis(w, UP);
    let len = (LOG[1] - LOG[0]).len();
    let (nz, big) = (Noise3::new(1.0, SEED), Noise3::new(3.0, SEED + 1));
    let deep = cfg.pick(0.42, 0.26);
    let shell = move |p: V3| {
        let q = m.inv(p - LOG[0]);
        let r = q[0].hypot(q[1]);
        let t = q[0].atan2(q[1]);
        // bark: plates between furrows that run along the trunk
        let n = nz.at(v(q[0], q[1], 0.22 * q[2]));
        let furrow = smoothstep(0.24, 0.0, n.abs()) + 0.5 * smoothstep(0.1, 0.0, (nz.at(v(q[0] * 0.6 + 9.0, q[1] * 0.6, 0.7 * q[2]))).abs());
        let out = r - LOG_R + deep * furrow.min(1.0) - 0.22 * big.at(p);
        // the wood is broken off in splinters
        let ragged = 0.55 * (5.0 * t).sin() + 0.4 * (11.0 * t + 1.0).sin() + 0.5 * big.at(v(3.0 * t.cos(), 3.0 * t.sin(), 7.0));
        let ends = (-q[2] - ragged).max(q[2] - len - 0.8 * ragged) * 0.75;
        let inner = HOLLOW + 0.12 * nz.at(p * 0.8) - r;
        smax(smax(out * 0.85, ends, 0.12), inner, 0.12)
    };
    let e = V3::splat(LOG_R + 1.2);
    let mut o = vec![add(Func(shell, LOG[0].min(LOG[1]) - e, LOG[0].max(LOG[1]) + e), 0.0)];
    let at = |s: f64, deg: f64, r: f64| {
        let t = deg.to_radians();
        LOG[0] + w * s + (m.0[0] * t.sin() + m.0[1] * t.cos()) * r
    };
    // stub of a branch, broken off
    let (p, q) = (at(10.4, 28.0, 3.9), at(12.2, 30.0, 8.2));
    let grainy = Noise3::new(0.8, SEED + 6);
    let turn = basis(q - p, w);
    o.push(add(Displace(Cone(p, q, 1.4, 1.0), move |x| { let e = turn.inv(x); 0.3 * grainy.at(v(e[0], e[1], 0.2 * e[2])) }, 0.4), 0.5));
    o.push(sub(Stone::new(q + UP * 0.4, v(0.55, 0.45, 0.5), rot(20.0, 30.0, 0.0), SEED + 2, 10, 0.05), 0.1));
    // shelf fungi down the side that faces the viewer
    let front = if m.0[0][1] < 0.0 { 1.0 } else { -1.0 };
    for (s, deg, r) in [(4.2, 62.0, 1.35), (5.9, 80.0, 1.15), (3.3, 88.0, 1.0), (7.3, 66.0, 0.95), (4.9, 104.0, 0.9)] {
        let c = at(s, front * deg, LOG_R - 0.1);
        let n = (c - at(s, 0.0, 0.0)).unit();
        let n = v(n[0], n[1], 0.12).unit();
        o.push(add(Ellipsoid(c + n * 0.15, v(r * 1.15, cfg.pick(0.44, 0.62), r), basis(n, UP)), 0.12));
        o.push(add(Ellipsoid(c + UP * 0.28, v(r * 0.75, 0.3, r * 0.65), basis(n, UP)), 0.08));
    }
    // soil banked up against it
    for (x, y, rx) in [(0.5, -8.0, 3.0), (6.0, -8.8, 4.0), (3.0, -15.9, 3.2), (8.4, -16.8, 2.6)] {
        o.push(add(Ellipsoid(a(x, y, -0.2), v(rx, 1.5, 1.1), rot(0.0, 0.0, -5.0)), 0.35));
    }
    o
}

/// A frond: an arching rib with two rows of leaflets.
fn frond(cfg: &Cfg, p: V3, dir: V3, rise: f64, len: f64, o: &mut Vec<Op>) {
    let d = v(dir[0], dir[1], 0.0).unit();
    let line = spline(&[p, p + d * (0.35 * len) + UP * (0.8 * rise), p + d * (0.75 * len) + UP * rise, p + d * len + UP * (0.62 * rise)], 6);
    let r = cfg.pick(0.34, 0.52);
    o.push(add(taper(&line, r * 1.15, r), 0.08));
    let n = (0.74 * len / cfg.pick(0.95, 1.75)).round().max(3.0) as i32 + 1;
    for i in 0..n {
        let u = 0.2 + 0.74 * f64::from(i) / f64::from(n - 1);
        let x = u * (line.len() - 1) as f64;
        let j = (x as usize).min(line.len() - 2);
        let (q, t) = (line[j].lerp(line[j + 1], x - j as f64), (line[j + 1] - line[j]).unit());
        let side = t.cross(UP).unit();
        let l = 0.27 * len * (PI * (0.2 + 0.72 * u)).sin() + 0.45;
        for s in [-1.0, 1.0] {
            let e = (side * s + t * 0.6 - UP * 0.22).unit();
            o.push(add(FlatCone::new(q - e * 0.1, q + e * l, cfg.pick(0.33, 0.64), cfg.pick(0.29, 0.6), cfg.pick(0.68, 1.25), t).rounded(cfg.pick(0.14, 0.25)), 0.04));
        }
    }
}

fn plants(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let mut rng = Rng::new(SEED + 3);
    // cycad: a trunk of old leaf bases, a crown of fronds, a cone in the middle
    let (c, tall) = (a(-12.0, 11.4, 0.0), 6.4);
    o.push(add(Cone(c - UP * 0.5, c + UP * tall, 2.35, 1.95), 0.0));
    let rows = cfg.choose(8, 6);
    for i in 0..rows {
        let n = cfg.choose(11, 8);
        for j in 0..n {
            let t = TAU * (f64::from(j) + 0.5 * f64::from(i % 2)) / f64::from(n);
            let z = 0.6 + (tall - 0.4) * f64::from(i) / f64::from(rows - 1);
            let d = v(t.cos(), t.sin(), 0.0);
            let r = 2.35 - 0.4 * z / tall;
            o.push(add(Cone(c + UP * z + d * (r - 0.5), c + UP * (z + 0.42) + d * (r + 0.42), 0.62, cfg.pick(0.36, 0.56)), 0.08));
        }
    }
    o.push(add(Ellipsoid(c + UP * (tall + 1.7), v(1.15, 1.15, 2.0), rot(0.0, 0.0, 0.0)), 0.2));
    for i in 0..cfg.choose(9, 7) {
        let t = TAU * f64::from(i) / f64::from(cfg.choose(9, 7)) + rng.uniform(-0.12, 0.12);
        frond(cfg, c + UP * (tall - 0.2) + v(t.cos(), t.sin(), 0.0) * 0.9, v(t.cos(), t.sin(), 0.0), rng.uniform(2.4, 3.6), rng.uniform(5.4, 6.4), &mut o);
    }
    // ferns
    for (x, y, l, from, to) in [(-20.2, -2.8, 4.6, -60.0, 250.0), (17.6, -4.0, 4.8, -40.0, 220.0), (-1.4, 18.4, 5.0, 0.0, 300.0)] {
        for t in linspace(from, to, cfg.choose(6, 5)) {
            let t = (t + rng.uniform(-9.0, 9.0)).to_radians();
            let d = v(t.cos(), t.sin(), 0.0);
            let p = a(x, y, -0.1) + d * 0.3;
            let room = 22.8 - (p[0] + d[0] * l).hypot(p[1] + d[1] * l);
            frond(cfg, p, d, rng.uniform(1.9, 2.9), l + room.clamp(-2.6, 0.0), &mut o);
        }
        o.push(add(Sphere(a(x, y, 0.1), 0.85), 0.25));
    }
    // horsetails: jointed stalks
    for (x, y, l) in [(13.0, 16.0, 7.0), (14.6, 14.4, 9.2), (11.4, 14.2, 5.4), (15.6, 16.0, 5.8), (-10.2, 18.6, 5.2), (-8.6, 19.8, 3.8)] {
        let lean = v(rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12), 1.0).unit();
        let p = a(x, y, -0.2);
        let r = cfg.pick(0.5, 0.66);
        o.push(add(rod(p, p + lean * l, r), 0.15));
        let mut z = 1.2;
        while z < l - 0.4 {
            o.push(add(Cone(p + lean * z, p + lean * (z + 0.5), r * 1.02, r * 1.45), 0.06));
            z += 1.45;
        }
        o.push(add(Ellipsoid(p + lean * (l + 0.5), v(0.8, 0.8, 1.15), basis(lean, v(1.0, 0.0, 0.0))), 0.1));
    }
    for (i, (x, y, r)) in [(-19.4, 5.8, 1.5), (-20.8, 3.6, 0.9), (18.8, 3.6, 1.7), (20.6, 1.4, 1.0), (4.6, 20.0, 1.4), (7.0, 20.6, 0.9), (-4.6, -20.6, 0.9), (-11.6, -17.6, 0.8), (18.0, -8.8, 0.8), (6.4, 12.6, 1.2)].into_iter().enumerate() {
        let m = rot(rng.uniform(0.0, 40.0), rng.uniform(0.0, 40.0), rng.uniform(0.0, 180.0));
        o.push(add(Stone::new(a(x, y, 0.3 * r), v(r, 0.85 * r, 0.7 * r), m, SEED + 10 + i as u64, 11, 0.1), 0.1));
    }
    o
}

/// What the naturalist dropped: the sketchbook, open at a portrait of the allosaurus, the pencil and the hat.
fn luggage(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(a(4.6, -20.0, 0.62), rot(0.0, 0.0, 9.0), 1.0);
    let mut o = vec![add(k.cuboid([0.0, 0.0, -0.25], [4.3, 2.75, 0.34], 0.12), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(add(k.cuboid_r([2.05 * s, 0.0, 0.22], [1.95, 2.45, 0.32], 0.12, rot(0.0, 5.0 * s, 0.0)), 0.05));
    }
    o.push(sub(k.cone([0.0, -2.6, 0.72], [0.0, 2.6, 0.72], 0.22, 0.22), 0.1));
    // the portrait on the right page, notes on the left
    let r = cfg.pick(0.17, 0.26);
    let mut line = |pts: &[[f64; 2]]| {
        for q in pts.windows(2) {
            let z = |x: f64| 0.5 - 0.087 * (x.abs() - 2.05) + 0.1;
            o.push(sub(k.cone([q[0][0], q[0][1], z(q[0][0])], [q[1][0], q[1][1], z(q[1][0])], r, r), 0.03));
        }
    };
    for (i, l) in [1.0, 0.8, 1.05, 0.5].into_iter().enumerate().take(cfg.choose(4, 3)) {
        let y = 1.5 - f64::from(i as u32) * cfg.pick(0.85, 1.25);
        line(&[[-3.4, y], [-3.4 + 2.5 * l, y]]);
    }
    let mut lump = |p: [f64; 2], q: [f64; 2], ra: f64, rb: f64| o.push(add(k.cone([p[0], p[1], 0.42 - 0.087 * (p[0] - 2.05)], [q[0], q[1], 0.42 - 0.087 * (q[0] - 2.05)], ra, rb), 0.03));
    lump([2.75, 0.75], [0.85, 0.45], 0.7, 0.42);
    lump([2.8, 0.1], [1.15, -1.05], 0.45, 0.3);
    lump([3.05, 0.45], [3.3, -1.7], 0.5, 0.66);
    lump([2.5, 1.2], [2.35, 1.95], 0.34, 0.25);
    if !cfg.fdm {
        o.push(sub(k.sphere([2.6, 0.95, 1.05], 0.24), 0.02));
    }
    // pencil
    let (p, q) = (a(-1.6, -21.3, 0.55), a(-4.2, -18.6, 0.6));
    o.push(add(rod(p, q, cfg.pick(0.38, 0.55)), 0.05));
    o.push(add(Cone(p, p + (p - q).unit() * 0.9, cfg.pick(0.38, 0.55), cfg.pick(0.2, 0.42)), 0.02));
    // wide-brimmed hat, on its side against the ground
    let h = Local::new(a(-12.4, -17.0, 0.6), rot(-14.0, 10.0, 20.0), 0.95);
    o.push(add(h.disc([0.0, 0.0, -cfg.pick(0.32, 0.5)], [0.0, 0.0, cfg.pick(0.32, 0.5)], 3.5, 3.4, 0.2), 0.0));
    o.push(add(Ring(h.p(0.0, 0.0, 0.05), h.dir(0.0, 0.0, 1.0), 3.3, cfg.pick(0.38, 0.5)), 0.12));
    o.push(add(h.ell([0.0, 0.0, 1.0], [1.95, 2.1, 1.75]), 0.3));
    o.push(sub(h.ell([0.0, 0.0, 3.1], [0.7, 1.9, 0.75]), 0.3));
    o.push(add(Ring(h.p(0.0, 0.0, 0.75), h.dir(0.0, 0.0, 1.0), 1.98, cfg.pick(0.34, 0.45)), 0.05));
    o
}

// ------------------------------------------------------------------ the naturalist

fn halfling(cfg: &Cfg) -> Vec<Op> {
    let w = log_axis();
    let b = LOG[1];
    let (chest, neck) = (b + w * 1.5 - UP * 0.25, b + w * 3.1 + UP * 0.7);
    let side = UP.cross(w).unit(); // the left shoulder, away from the viewer
    let folds = Noise3::new(1.0, SEED + 40);
    let coat = move |p: V3| {
        let k = Ellipsoid(chest, v(2.55, 2.0, 2.6), basis(w, UP));
        crate::sdf::Prim::at(&k, p) + 0.2 * folds.at(p.zip(v(1.0, 1.0, 0.7), |a, b| a * b))
    };
    let mut o = vec![
        add(Func(coat, chest - V3::splat(3.0), chest + V3::splat(3.0)), 0.0),
        add(rod(b - w * 5.0 - UP * 0.4, chest, 2.05), 0.5),
        add(Cone(chest + w * 1.2 + UP * 0.4, neck, 1.0, 0.85), 0.3),
    ];
    // scarf, wound twice, one end thrown over the shoulder
    let up = (w * 0.55 + UP).unit();
    o.push(add(Ring(neck - up * 0.35, up, 1.35, 0.62), 0.04));
    o.push(add(Ring(neck + up * 0.45 + w * 0.1, (up + side * 0.25).unit(), 1.25, 0.55), 0.04));
    let end = spline(&[neck - side * 1.3 - up * 0.2, chest - side * 1.9 + UP * 1.7 + w * 0.4, chest - side * 2.0 + UP * 1.9 - w * 1.0], 5);
    for q in end.windows(2) {
        o.push(add(Cuboid((q[0] + q[1]) * 0.5, v(0.78, cfg.pick(0.34, 0.5), 0.5 * (q[1] - q[0]).len() + 0.15), 0.15, basis(q[1] - q[0], (UP - side * 0.6).unit())), 0.06));
    }
    // strap of the satchel across the back
    let m = basis(w, UP);
    let strap: Vec<V3> = linspace(-1.5, 1.5, 12).map(|t: f64| chest + w * (0.9 - 0.55 * t) + (m.0[0] * (2.55 * t.sin()) + m.0[1] * (2.0 * t.cos())) * 0.97).collect();
    o.push(add(taper(&strap, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.05));

    // the right arm reaches for the sketchbook, the left one props
    let s = cfg.pick(0.92, 1.04);
    for (sx, sh, hand, fwd, palm, pole, curl) in [
        (-1.0, chest + w * 0.7 - side * 1.9 + UP * 0.2, a(10.4, -18.9, 1.5), v(-0.75, -0.62, -0.05), v(0.0, 0.0, -1.0), v(0.8, -0.5, 0.5), 0.3),
        (1.0, chest + w * 0.7 + side * 1.9 + UP * 0.2, a(17.6, -11.4, 0.75), v(0.75, 0.3, 0.0), v(0.0, 0.0, -1.0), v(-0.1, 1.0, 0.7), 0.12),
    ] {
        let d = (hand - sh).len();
        let wrist = hand - fwd.unit() * 0.9 + UP * 0.1;
        let (el, _) = two_bone(sh, wrist, (0.54 * d).max(2.5), (0.54 * d).max(2.5), pole);
        o.push(add(Sphere(sh, 1.05), 0.4));
        o.push(add(limb(&[sh, sh.lerp(el, 0.5), el], &[1.0, 0.95, 0.85], 6), 0.25));
        o.push(add(limb(&[el, el.lerp(wrist, 0.55)], &[0.85, 0.82], 6), 0.12));
        // folds, rolled-up sleeve, bare forearm
        for (u, r) in [(0.42, 0.93), (0.66, 0.9), (0.88, 0.86)] {
            let d = (el - sh).unit();
            o.push(add(Ring(sh.lerp(el, u), (d + UP * (0.5 * (9.0 * u).sin())).unit(), r, cfg.pick(0.2, 0.3)), 0.12));
        }
        o.push(add(Ring(el.lerp(wrist, 0.5), (wrist - el).unit(), 0.68, cfg.pick(0.34, 0.45)), 0.08));
        o.push(add(limb(&[el, wrist], &[0.62, 0.5], 6), 0.08));
        o.extend(person::open_hand(cfg, hand, fwd, palm, s, curl, 0.45, sx > 0.0));
    }

    // the head, screaming at the viewer
    let c = neck + w * 1.25 + UP * 2.55 - side * 0.3;
    let m = rot(0.0, 0.0, 38.0) * rot(-8.0, 0.0, 0.0) * rot(0.0, 9.0, 0.0);
    let hs = 0.95;
    o.extend(person::head(cfg, c, m, hs, 1.35));
    let k = Local::new(c, m, hs);
    // curls
    let mut rng = Rng::new(SEED + 41);
    o.push(add(k.ell([0.0, 0.65, 0.75], [2.0, 2.1, 1.95]), 0.15));
    let n = cfg.choose(46, 24);
    for i in 0..n {
        // even points over the scalp
        let z = 1.0 - 1.25 * (f64::from(i) + 0.5) / f64::from(n);
        let t = 2.399_963 * f64::from(i);
        let q = v((1.0 - z * z).sqrt() * t.cos(), (1.0 - z * z).sqrt() * t.sin(), z);
        if q[1] < -0.5 && q[2] < 0.42 {
            continue; // the face
        }
        let r = cfg.pick(rng.uniform(0.42, 0.6), 0.72);
        o.push(add(k.sphere([2.0 * q[0], 0.65 + 2.15 * q[1], 0.75 + 1.95 * q[2]], r), 0.06));
    }
    for (x, z) in [(-0.9, 1.75), (-0.2, 1.95), (0.5, 1.8), (1.1, 1.55)] {
        o.push(add(k.sphere([x, -1.75 + 0.3 * f64::abs(x), z], cfg.pick(0.52, 0.72)), 0.08)); // over the forehead
    }
    // pointed ears, round spectacles pushed askew
    for sx in [-1.0, 1.0] {
        o.push(add(FlatCone::new(k.p(1.75 * sx, 0.1, -0.2), k.p(2.5 * sx, 0.7, 0.6), 0.6, cfg.pick(0.28, 0.48), cfg.pick(0.65, 0.95), k.dir(0.0, 0.3, -1.0)).rounded(0.2), 0.12));
        let lens = [0.66 * sx, -2.2, 0.02 + 0.08 * sx];
        o.push(add(k.ell(lens, [0.6, 0.27, 0.6]), 0.03));
        o.push(sub(k.sphere([0.6 * sx, -2.56, lens[2]], cfg.pick(0.2, 0.22)), 0.03));
        o.push(add(Ring(k.p(0.66 * sx, -2.32, 0.02 + 0.08 * sx), k.dir(0.12 * sx, -1.0, 0.0).unit(), 0.6 * hs, cfg.pick(0.17, 0.3)), 0.03));
    }
    o
}

// ------------------------------------------------------------------ the allosaurus

/// From the tip of the tail over the hips to the back of the head.
fn trunk() -> Sweep {
    let pts = [
        (a(16.0, -2.0, 31.0), v(0.3, 0.5, 0.8)),
        (a(19.4, 2.0, 28.2), v(0.3, 0.4, 0.9)),
        (a(20.0, 7.2, 25.0), v(0.1, 0.2, 1.0)),
        (a(18.0, 11.8, 22.2), UP),
        (a(13.6, 12.2, 20.6), UP),
        (a(9.2, 9.2, 20.0), UP),
        (a(5.0, 5.0, 19.6), UP),
        (a(0.0, 1.0, 19.4), UP),
        (a(-5.0, -1.8, 18.8), v(0.1, 0.0, 1.0)),
        (a(-10.0, -3.6, 19.2), v(-0.1, 0.1, 1.0)),
        (a(-14.8, -5.6, 17.8), v(-0.45, 0.2, 0.9)),
        (a(-17.3, -8.6, 14.6), v(-0.75, 0.2, 0.6)),
        (a(-16.0, -11.0, 11.4), v(-0.8, 0.0, 0.6)),
    ];
    let sec = [
        [0.0, 0.5, 0.55], [0.12, 0.75, 0.95], [0.25, 1.25, 1.75], [0.36, 1.9, 2.6], [0.46, 2.7, 3.5], [0.54, 2.9, 3.8], [0.62, 2.8, 4.0],
        [0.70, 2.95, 4.3], [0.77, 2.5, 3.5], [0.84, 2.0, 2.7], [0.92, 1.8, 2.3], [1.0, 1.75, 2.1],
    ];
    Sweep::new(&pts, &sec, [0.6, 1.2])
}

/// The head: snout along -y, z up.
fn head() -> Local {
    Local::new(a(-15.6, -11.7, 9.6), rot(0.0, 0.0, 82.0) * rot(7.0, 0.0, 0.0) * rot(0.0, 10.0, 0.0), 1.04)
}
const GAPE: f64 = 34.0;

fn head_ops(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let k = head();
    let j = Local::new(k.p(0.0, -0.2, -1.5), k.r * rot(GAPE, 0.0, 0.0), k.s);
    let mut o = vec![
        add(k.ell([0.0, -1.2, 0.2], [2.05, 2.8, 2.3]), 0.7),
        add(k.ell([0.0, -5.6, 0.25], [1.4, 5.0, 1.75]), 0.6),
        add(k.ell([0.0, -8.6, -0.1], [1.25, 2.9, 1.45]), 0.5),
        add(k.ell([0.0, -10.6, -0.35], [1.05, 1.15, 1.15]), 0.4),
        sub(k.ell([0.0, -6.8, -2.25], [0.8, 4.3, 0.95]), 0.2), // palate
        // lower jaw, deeper toward the hinge, hollow between the teeth
        add(j.ell([0.0, -5.2, -0.7], [1.2, 5.5, 0.8]), 0.35),
        add(j.ell([0.0, -2.4, -0.75], [1.45, 2.6, 1.15]), 0.4),
        add(j.ell([0.0, -9.8, -0.5], [0.85, 0.95, 0.75]), 0.3),
        sub(j.ell([0.0, -5.4, 0.35], [0.75, 4.2, 0.65]), 0.15),
        // throat
        add(k.ell_r([0.0, -0.2, -1.9], [1.4, 1.7, 1.35], rot(35.0, 0.0, 0.0)), 0.9),
    ];
    let mut det = Vec::new();
    let fine = |r: f64| cfg.pick(r, r.max(0.42));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.55 * s, -0.5, -0.9], [0.85, 1.7, 1.7], rot(20.0, 0.0, 0.0)), 0.4)); // jaw muscle
        // lips
        o.push(add(k.vine(&[[1.55 * s, -1.6, -1.3], [1.35 * s, -4.5, -1.25], [1.18 * s, -8.0, -1.35], [0.75 * s, -10.6, -1.2]], &[0.42, 0.4, 0.4, 0.4]), 0.2));
        o.push(add(j.vine(&[[1.35 * s, -1.2, 0.05], [1.2 * s, -4.5, -0.15], [1.0 * s, -7.8, -0.1], [0.55 * s, -10.2, 0.0]], &[0.4, 0.36, 0.36, 0.36]), 0.18));
        // cheek between the jaws
        for (y0, y1) in [(-1.0, -0.9), (-1.9, -1.8), (-0.2, -0.1)] {
            o.push(add(Tube::new(&[k.p(1.5 * s, y0, -1.2), k.p(1.3 * s, 0.4 * (y0 + y1) - 0.1, -1.9), j.p(1.3 * s, y1, -0.1)], &[0.45, 0.4, 0.45], false), 0.35));
        }
        // ridge along the snout, up into the horn before the eye
        det.push(add(k.vine(&[[1.2 * s, -3.6, 1.75], [0.95 * s, -5.6, 1.85], [0.78 * s, -8.0, 1.5], [0.6 * s, -9.9, 0.85]], &[0.5, 0.42, 0.38, 0.32]), 0.22));
        det.push(add(FlatCone::new(k.p(1.25 * s, -3.1, 1.3), k.p(1.75 * s, -2.75, 4.0), 1.35, cfg.pick(0.34, 0.5), cfg.pick(0.8, 1.05), k.dir(0.0, 1.0, 0.0)).rounded(0.3), 0.25));
        // eye under the horn: socket, ball, slit, lids
        let look = k.dir(s, -0.28, 0.1).unit();
        let c = k.p(1.62 * s, -2.25, 0.75);
        let m = basis(look, k.dir(0.0, 0.0, 1.0));
        det.push(sub(Sphere(c + look * 0.7, 0.85), 0.18));
        det.push(add(Sphere(c + look * 0.05, 0.78), 0.03));
        det.push(sub(Cuboid(c + look * 0.85, v(cfg.pick(0.14, 0.17), 0.5, 0.3), 0.08, m), 0.02));
        let arc = |t0: f64, t1: f64, r: f64, z: f64| -> Vec<V3> { linspace(t0, t1, 9).map(|t: f64| c + m * v(r * t.cos(), r * t.sin(), z)).collect() };
        det.push(add(taper(&arc(-0.1, PI + 0.1, 0.8, 0.32), fine(0.3), fine(0.3)), 0.1));
        det.push(add(taper(&arc(PI, TAU, 0.8, 0.26), cfg.pick(0.23, 0.4), cfg.pick(0.23, 0.4)), 0.1));
        det.push(add(k.vine(&[[1.45 * s, -3.4, 1.75], [1.85 * s, -2.4, 1.75], [1.85 * s, -1.3, 1.45], [1.7 * s, -0.4, 0.8]], &[0.38, 0.42, 0.42, 0.34]), 0.2));
        // hollows in the skull before the eye, under the skin
        det.push(sub(k.ell_r([1.72 * s, -5.0, 0.35], [0.5, 1.35, 0.8], rot(-18.0, 0.0, 0.0)), 0.3));
        det.push(sub(k.ell([1.6 * s, -7.1, 0.3], [0.4, 0.55, 0.45]), 0.25));
        // ear, nostril
        det.push(sub(k.ell([2.1 * s, 0.1, 0.55], [0.5, 0.35, 0.5]), 0.12));
        let q = k.p(0.92 * s, -10.2, 0.25);
        let n = k.dir(0.85 * s, -0.4, 0.35).unit();
        det.push(sub(Ellipsoid(q + n * 0.1, v(0.3, 0.45, 0.4), basis(n, k.dir(0.0, 1.0, 0.0))), 0.08));
        // scales along the lips
        for i in 0..cfg.choose(8, 0) {
            let u = f64::from(i) / 7.0;
            det.push(add(k.sphere([interp(u, &[0.0, 1.0], &[1.72, 1.1]) * s, -2.6 - 6.8 * u, -0.85], 0.32), 0.1));
        }
        // teeth, curved back
        let n = cfg.choose(10, 5);
        for i in 0..n {
            let u = f64::from(i) / f64::from(n - 1);
            let (y, x) = (-2.7 - 7.6 * u, interp(u, &[0.0, 0.6, 1.0], &[1.32, 1.15, 0.62]));
            let l = (0.85 + 0.6 * (PI * (0.15 + 0.75 * u)).sin()) * if i % 3 == 1 { 0.8 } else { 1.0 };
            let (r0, r1) = (cfg.pick(0.37, 0.55), cfg.pick(0.24, 0.53));
            det.push(add(k.vine(&[[x * s, y, -1.3], [x * s, y + 0.05, -1.5 - 0.55 * l], [x * s * 0.96, y + 0.35, -1.5 - l]], &[r0, 0.8 * r0 + 0.2 * r1, r1]), 0.05));
            // on FDM the thick teeth near the hinge would close the mouth
            if i < n - 1 && i >= cfg.choose(0, 2) {
                let l = cfg.pick(0.78, 0.6) * l;
                det.push(add(j.vine(&[[x * s * 0.88, y - 0.2, 0.0], [x * s * 0.88, y - 0.15, 0.25 + 0.55 * l], [x * s * 0.85, y + 0.12, 0.2 + l]], &[r0, 0.8 * r0 + 0.2 * r1, r1]), 0.05));
            }
        }
    }
    // tongue, lifted, its tip at the hole
    let line = spline(&[j.p(0.0, -1.2, 0.0), j.p(0.0, -4.0, 0.35), j.p(0.0, -7.0, 0.95), j.p(0.1, -9.2, 1.3), j.p(0.25, -10.6, 0.75)], 6);
    det.push(add(taper(&line, 0.85, cfg.pick(0.45, 0.55)), 0.1));
    (o, det)
}

/// Theropod leg: hip, knee, ankle, ball of the foot, direction of the middle toe.
struct Leg {
    s: f64,
    p: [V3; 4],
    toes: V3,
    /// The surface below a point, `lift` over it.
    ground: fn(V3, f64) -> V3,
}

fn legs(t: &Sweep) -> [Leg; 2] {
    let (c, m, _) = t.at(0.535 * t.len());
    let (left, fore) = (m.0[0], m.0[2]);
    let floor: fn(V3, f64) -> V3 = |p, lift| v(p[0], p[1], H + 0.15 + lift);
    [(1.0, a(4.4, -7.2, 13.0), a(4.0, -10.6, 9.6), v(-0.28, -0.96, 0.0), on_log as fn(V3, f64) -> V3), (-1.0, a(-1.0, 6.4, 6.2), a(-3.2, 3.2, 0.9), v(-0.8, -0.6, 0.0), floor)].map(|(s, ankle, ball, toes, ground)| {
        let hip = c + left * (1.9 * s) - UP * 1.0;
        let (knee, _) = two_bone(hip, ankle, 8.0, 8.6, fore + left * (0.35 * s) + UP * 0.1);
        Leg { s, p: [hip, knee, ankle, ball], toes: toes.unit(), ground }
    })
}

fn leg_ops(cfg: &Cfg, l: &Leg, o: &mut Vec<Op>, det: &mut Vec<Op>) {
    let [hip, knee, ankle, ball] = l.p;
    let th = knee - hip;
    let back = (ankle - knee).perp(th).unit();
    // thigh: one deep mass in front, the muscle to the tail behind, the knee
    o.push(add(Ellipsoid(hip.lerp(knee, 0.42), v(2.35, 3.5, 0.72 * th.len()), basis(th, back)), 1.0));
    o.push(add(limb(&[hip, hip.lerp(knee, 0.5), knee], &[2.7, 2.5, 1.65], 8), 0.6));
    o.push(add(Sphere(knee - back * 0.35, 1.4), 0.5));
    // drumstick
    let sh = ankle - knee;
    let calf = -(th.perp(sh).unit());
    o.push(add(Ellipsoid(knee + sh * 0.32 + calf * 0.45, v(1.6, 2.05, 0.45 * sh.len()), basis(sh, calf)), 0.6));
    o.push(add(limb_swell(&[knee, knee.lerp(ankle, 0.55), ankle], &[1.55, 1.25, 1.0], 8, &[]), 0.35));
    o.push(add(Sphere(ankle - (ball - ankle).unit() * 0.25, 1.15), 0.3));
    o.push(add(limb(&[ankle, ankle.lerp(ball, 0.5), ball], &[1.02, 0.92, 1.05], 8), 0.25));
    // scutes down the front of the shank
    let mt = ball - ankle;
    let shin = l.toes.perp(mt).unit();
    for i in 0..cfg.choose(6, 4) {
        let u = 0.08 + 0.84 * f64::from(i) / f64::from(cfg.choose(5, 3));
        let c = ankle + mt * u + shin * 0.76;
        det.push(add(Ellipsoid(c, v(0.62, 0.36, 0.42), basis((mt * 0.9 + shin * 0.3).unit(), shin)), 0.08));
    }
    // toes: three in front, one short behind on the inner side
    let n = (l.ground)(ball, 1.0) - (l.ground)(ball, 0.0);
    let toes = l.toes.perp(n).unit();
    let side = toes.cross(n).unit();
    let mut toe = |deg: f64, ln: f64, r: f64, from: V3| {
        let (sn, cs) = deg.to_radians().sin_cos();
        let d = toes * cs + side * sn;
        let q = |s: f64, lift: f64| (l.ground)(from + d * s, lift);
        let r = cfg.pick(r, r.max(0.62));
        o.push(add(Tube::new(&[from + d * 0.2, q(0.36 * ln, 1.05 * r), q(0.7 * ln, 0.95 * r), q(ln, 0.75 * r)], &[1.15 * r, 1.05 * r, 0.95 * r, 0.85 * r], false), 0.25));
        // pads below, scutes above
        for (u, k) in [(0.42, 1.0), (0.74, 0.9), (1.0, 0.8)] {
            o.push(add(Sphere(q(u * ln, 0.55 * r), 1.08 * r * k), 0.15));
        }
        for i in 0..cfg.choose(5, 0) {
            let u = 0.25 + 0.17 * f64::from(i);
            det.push(add(Ellipsoid(q(u * ln, (1.95 - 0.35 * u) * r), v(0.72 * r, 0.3 * r, 0.12 * ln), basis(d, n)), 0.06));
        }
        let c = [q(ln + 0.2, 0.95 * r), q(ln + 0.95, 1.15 * r), q(ln + 1.75, 0.55 * r), q(ln + 2.15, -0.15)];
        det.push(add(taper(&spline(&c, 4), cfg.pick(0.52, 0.65), cfg.pick(0.24, 0.52)), 0.06));
    };
    toe(-31.0, 3.0, 0.7, ball);
    toe(0.0, 3.8, 0.76, ball);
    toe(31.0, 3.0, 0.7, ball);
    toe(-150.0 * l.s, 1.2, 0.5, ball - mt.unit() * 0.5);
}

/// The short arms, held ready: three fingers with big hooked claws.
fn arm_ops(cfg: &Cfg, t: &Sweep, o: &mut Vec<Op>, det: &mut Vec<Op>) {
    let (c, m, r) = t.at(0.735 * t.len());
    let (left, up, fore) = (m.0[0], m.0[1], m.0[2]);
    for s in [-1.0, 1.0] {
        let at = |x: f64, y: f64, z: f64| c + left * (s * x) + up * y + fore * z;
        let sh = at(0.8 * r[0], -0.5 * r[1], 0.0);
        let (el, wr) = (at(r[0] + 0.7, -0.5 * r[1] - 3.4, -1.7), at(r[0] + 0.5, -0.5 * r[1] - 4.9, 1.3));
        o.push(add(Ellipsoid(sh, v(1.3, 1.5, 2.3), basis(el - sh, fore)), 0.7));
        o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[1.25, 1.05, 0.75], 8, &[(0.45, 0.2)]), 0.4));
        o.push(add(limb_swell(&[el, el.lerp(wr, 0.5), wr], &[0.78, 0.75, 0.55], 8, &[(0.3, 0.15)]), 0.2));
        let d = (wr - el).unit();
        let across = d.cross(left * s).unit();
        o.push(add(Ellipsoid(wr + d * 0.4, v(0.85, 0.55, 0.9), basis(d, left * s)), 0.2));
        for (i, (x, l)) in [(-0.62, 1.5), (0.02, 1.9), (0.62, 1.5)].into_iter().enumerate() {
            let e = (d + across * (0.75 * x) - UP * 0.15).unit();
            let p = wr + d * 0.7 + across * x;
            let (k0, k1) = (p + e * (0.55 * l) + left * (0.22 * s), p + e * l - UP * 0.35);
            let rf = cfg.pick(0.42, 0.56);
            o.push(add(Tube::new(&[p, k0, k1], &[rf * 1.1, rf, rf * 0.95], false), 0.12));
            let big = if i == 0 { 1.25 } else { 1.0 };
            let hook = [k1, k1 + e * (0.75 * big), k1 + e * (1.05 * big) - UP * (0.8 * big), k1 + e * (0.75 * big) - UP * (1.6 * big)];
            det.push(add(taper(&spline(&hook, 4), cfg.pick(0.45, 0.58), cfg.pick(0.22, 0.48)), 0.06));
        }
    }
}

fn beast(cfg: &Cfg, vox: f64) -> (Field, f64) {
    let t = trunk();
    let (n, k) = (t.len(), head());
    let (mut o, mut det) = (vec![add(t.clone(), 0.0)], Vec::new());
    let (h, hd) = head_ops(cfg);
    o.extend(h);
    arm_ops(cfg, &t, &mut o, &mut det);
    let legs = legs(&t);
    for l in &legs {
        leg_ops(cfg, l, &mut o, &mut det);
    }
    // haunches into the tail, shoulder blades
    for s in [-1.0, 1.0] {
        let (c, m, r) = t.at(0.45 * n);
        o.push(add(Ellipsoid(c + m.0[0] * (0.62 * s * r[0]) - m.0[1] * 0.9, v(1.5, 1.9, 5.2), m * rot(0.0, 5.0 * s, 0.0)), 0.8));
        let (c, m, r) = t.at(0.71 * n);
        o.push(add(Ellipsoid(c + m.0[0] * (0.78 * s * r[0]) + m.0[1] * 0.9, v(0.7, 1.2, 3.2), m * rot(-22.0, 0.0, 0.0)), 0.7));
        // neck muscle, from behind the jaw to the shoulder
        let line: Vec<V3> = linspace(0.76, 0.97, 8).map(|u| { let (c, m, r) = t.at(u * n); c + m.0[0] * (0.72 * s * r[0]) + m.0[1] * (0.25 * r[1]) }).collect();
        o.push(add(taper(&line, 1.0, 1.1), 0.7));
    }
    let mut f = Field::new(v(-22.6, -19.5, H - 0.6), v(24.4, 17.0, H + 34.0), vox);
    f.apply_ops(&o);
    let (rough, fine) = (hide(cfg.pick(0.8, 1.1), SEED), hide(0.62, SEED + 1));
    let band = Noise3::new(3.0, SEED + 5);
    let deep = cfg.pick(0.075, 0.08);
    let hp = k.p(0.0, -4.5, -1.0);
    f.ripple(1.0, |p| {
        let (s, x, y) = t.coords(p);
        let hull = smoothstep(1.35, 1.05, x.hypot(y)) * smoothstep(n + 0.3, n - 2.5, s) * smoothstep(0.02 * n, 0.2 * n, s);
        // loose skin: rings on the neck, folds behind the arm and before the thigh
        let u = s / n;
        let neck = smoothstep(0.76, 0.83, u) * smoothstep(1.0, 0.95, u) * smoothstep(0.6, -0.3, y);
        let flank = smoothstep(0.57, 0.6, u) * smoothstep(0.69, 0.66, u) * smoothstep(0.35, 0.8, x.abs());
        let fold = (0.17 * neck + 0.1 * flank) * (s * 2.7 + 1.6 * band.at(p)).sin();
        if cfg.fdm {
            return 0.8 * fold + deep * rough(p) * (1.0 - smoothstep(8.0, 6.0, (p - hp).len()));
        }
        let head = smoothstep(7.5, 5.5, (p - hp).len());
        fold + hull * (0.07 - 0.17 * scales((s, x, y), 30.0, 0.74)) + deep * (1.0 - hull) * (1.0 - 0.45 * head) * fine(p)
    });
    f.apply_ops(&hd);
    f.apply_each(&det);
    // big scales in rows along the flanks
    let mut rng = Rng::new(SEED + 7);
    for (j, ang) in [0.42f64, 0.85, 1.3].into_iter().enumerate() {
        let mut s = n * (0.2 + 0.012 * j as f64);
        while s < 0.9 * n {
            let (c, m, r) = t.at(s);
            for sd in [-1.0, 1.0] {
                let d = m.0[0] * (sd * ang.sin()) + m.0[1] * ang.cos();
                if let Some(p) = f.surface_point(c, d, r[1] + 1.2) {
                    let e = f.normal(p);
                    let q = rng.uniform(0.4, 0.56) * interp(s / n, &[0.2, 0.45, 0.8, 0.9], &[0.8, 1.15, 1.1, 0.85]) + cfg.pick(0.0, 0.14);
                    f.add(Cone(p - e * 0.25, p + e * (0.28 * q) - m.0[2] * 0.12, q, 0.55 * q), 0.12);
                }
            }
            s += cfg.pick(1.55, 2.2) + rng.uniform(-0.15, 0.15);
        }
    }
    // keeled scutes down the middle of the back
    let mut s = 0.06 * n;
    while s < 0.985 * n {
        let (c, m, r) = t.at(s);
        let l = interp(s / n, &[0.06, 0.3, 0.55, 0.72, 0.85, 0.985], &[0.65, 1.0, 1.25, 1.2, 1.45, 1.0]);
        if let Some(p) = f.surface_point(c, m.0[1], r[1] + 1.5) {
            let d = (m.0[1] - m.0[2] * 0.55).unit();
            f.add(FlatCone::new(p - d * 0.45, p + d * l, cfg.pick(0.42 + 0.26 * l, 0.55 + 0.2 * l), cfg.pick(0.27, 0.5), cfg.pick(0.7, 1.15), m.0[2]).rounded(cfg.pick(0.15, 0.3)), 0.14);
        }
        s += cfg.pick(0.7 + 0.45 * l, 1.1 + 0.5 * l);
    }
    let (c, _, r) = t.at(0.54 * n);
    (f, c[2] + r[1] - H)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.15);
    let mut o = log(cfg);
    o.extend(plants(cfg));
    o.extend(luggage(cfg));
    let mut scene = Field::new(v(-24.6, -24.6, H - 0.7), v(24.6, 24.6, H + 35.0), vox);
    scene.apply_ops(&o);

    // each on its own grid, so that skin and cloth do not melt into the wood
    let mut man = Field::new(v(4.0, -23.0, H - 0.6), v(22.5, -6.0, H + 12.0), vox);
    man.apply_ops(&halfling(cfg));
    scene.map_box(man.lo, v(22.2, -6.3, H + 11.7), |p, d| d.min(man.sample(p)));
    let (beast, height) = beast(cfg, vox);
    scene.map_box(beast.lo, v(24.1, 16.7, H + 33.7), |p, d| d.min(beast.sample(p)));
    drop((beast, man));

    scene.map(|p, d| {
        let low = if p[2] < H + 0.45 { p[0].hypot(p[1]) - (r_top - 0.2) } else { f64::NEG_INFINITY };
        d.max(H - 0.6 - p[2]).max(low)
    });
    scene.fill_voids();
    let solid = textured_base(DIAM, Style::Earth, SEED, cfg)?.union(&scene.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", height)] })
}
