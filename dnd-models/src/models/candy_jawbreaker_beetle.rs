//! Jawbreaker Beetle, Large, 50 mm base: a rhinoceros beetle under a wing case of boiled sugar, laid down coat upon coat
//! for a hundred years. A goblin wanted the center. Its pickaxe bent, its hammer broke, so now it lies on top and licks its
//! way in, the snapped haft still in its fist, while the beetle chews up the hammer's head.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{cane, frosting, glaze, sprinkles};
use crate::kits::figure::grip_ops;
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::person::open_hand;
use crate::kits::sculpt::*;
use crate::noise::{hide, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 4818;
/// Top of the base.
const H: f64 = 3.6;
/// Middle and radii of the wing case, and the way from there to the crater (in units of the radii).
const C: V3 = v(0.0, 5.2, H + 9.8);
const RAD: V3 = v(10.8, 12.6, 10.2);
const HIT: V3 = v(0.30, -0.52, 0.80);
/// Radius and depth of the crater in each coat of sugar.
const COATS: [(f64, f64); 5] = [(6.0, 0.65), (4.9, 1.35), (3.8, 2.1), (2.7, 2.9), (1.6, 3.8)];

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn tilt() -> M3 {
    rot(4.0, 0.0, 0.0)
}

/// The point of the whole case in a direction given in units of its radii.
fn case(d: V3) -> V3 {
    C + tilt() * RAD.zip(d.unit(), |r, d| r * d)
}

/// Outward direction at a point of the case.
fn out(p: V3) -> V3 {
    let q = tilt().inv(p - C);
    (tilt() * q.zip(RAD, |q, r| q / (r * r))).unit()
}

/// The point `lift` above the case over (x, y).
fn over(x: f64, y: f64, lift: f64) -> V3 {
    let unit = |p: V3| tilt().inv(p).zip(RAD, |q, r| q / r);
    let (o, d) = (unit(v(x, y, C[2]) - C), unit(UP));
    let (qa, qb, qc) = (d.dot(d), o.dot(d), o.dot(o) - 1.0);
    let t = (-qb + (qb * qb - qa * qc).max(0.0).sqrt()) / qa;
    v(x, y, C[2] + t + lift)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    assert_eq!(h, H);
    let mut o = vec![add(shell(cfg), 0.0)];
    speckles(cfg, &mut o);
    trunk(cfg, &mut o);
    head(cfg, &mut o);
    legs(cfg, &mut o);
    goblin(cfg, &mut o);
    o.push(frosting(H, r_top, SEED, 0.7, 1.0));
    litter(cfg, &mut o);
    let clear = [(0.0, 4.0, 9.5), (13.5, -16.0, 3.2), (18.6, -2.0, 3.2), (-18.6, -2.0, 3.2), (14.6, 16.0, 3.0), (-14.6, 16.0, 3.0), (0.0, -20.0, 5.5), (15.8, 6.6, 3.8), (-16.6, 7.0, 3.6), (-9.5, -18.5, 3.4), (7.4, -18.4, 2.6), (0.6, 19.8, 3.0)];
    o.extend(sprinkles(cfg, H, r_top, 80, SEED, &clear, 0.7));
    Ok(finish(cfg, DIAM, 0.137, cfg.pick(0.03, 0.08), &o)?.into())
}

// ---------------------------------------------------------------- the wing case
/// The case with the crater stepping down through its coats, cracks running out of it, and three dents of the hammer.
fn shell(cfg: &Cfg) -> impl Prim {
    let dome = Ellipsoid(C, RAD, tilt());
    let hit = case(HIT);
    let m = basis(out(hit), v(0.0, 1.0, 0.0));
    let (rough, fine, wide) = (Noise3::new(1.3, SEED), Noise3::new(1.3, SEED), Noise3::new(4.2, SEED + 1));
    let dents = [(v(-0.62, -0.42, 0.66), 1.5), (v(-0.80, 0.1, 0.55), 1.25), (v(0.86, 0.25, 0.42), 1.4)].map(|(d, r)| (case(d), basis(out(case(d)), UP), r));
    let (thin, deep) = (cfg.pick(0.2, 0.34), cfg.pick(0.34, 0.3));
    let (skin, fine_work) = (glaze(SEED + 2, cfg.pick(0.12, 0.0)), cfg.pick(1.0, 0.0));
    // a star of cracks round a blow: angle, reach
    let star = move |q: V3, arms: &[(f64, f64)], from: f64, p: V3| {
        let (r, w) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        arms.iter().fold(0.0, |g: f64, &(at, reach)| {
            let off = w - at.to_radians() - 0.10 * rough.at(p) - 0.12 * (r * 0.9 + at).sin();
            let off = (off + PI).rem_euclid(TAU) - PI;
            let side = if off.abs() < 1.2 { r * off.sin().abs() } else { 9.0 };
            let fade = step(from - 0.4, from + 0.2, r) * step(reach, reach - 1.8, r);
            g.max(deep * fade * (1.0 - side / (thin * (0.5 + 0.7 * fade))).clamp(0.0, 1.0))
        })
    };
    let f = move |p: V3| {
        let d = dome.at(p);
        let q = m.inv(p - hit);
        let far = q.len() + 0.45 * fine.at(p) + 0.9 * wide.at(p);
        let mut z = d;
        for (r, dep) in COATS {
            z = smax(z, -(far - r).max(-(d + dep)), 0.1);
        }
        if fine_work > 0.0 && d > -4.5 {
            // where the coats have broken, the layers they were built of show; the whole outside is a beetle's: rows of
            // fine pits lengthwise, and the glaze over them chipped and crazed
            let inside = step(6.6, 5.6, far);
            let l = tilt().inv(p - C);
            let (row, along) = ((l[0] / RAD[0]).atan2((l[2] / RAD[2]).max(0.05)) / 0.125, l[1] / 1.05);
            let (u, w) = (row - row.floor() - 0.5, (along + 0.5 * row.floor()).rem_euclid(1.0) - 0.5);
            let pit = bump((1.35 * u).hypot(1.05 * w), 0.3) * step(0.12, 0.3, l[2] / RAD[2]);
            z += inside * 0.05 * (12.0 * d).sin() + (1.0 - inside) * (0.13 * pit + skin(p));
        }
        z += star(q, &[(-160.0, 10.5), (-118.0, 8.6), (-20.0, 9.4), (28.0, 10.6), (76.0, 8.8), (148.0, 9.8)], 5.6, p);
        for (c, b, r) in &dents {
            let e = b.inv(p - *c);
            if e.len() < 5.0 {
                z += 0.5 * (-(e.len() / (0.62 * r)).powi(4)).exp() - 0.14 * bump(e.len() - r, 0.5);
                z += star(e, &[(20.0, 3.4), (95.0, 3.0), (170.0, 3.6), (250.0, 3.2), (310.0, 3.5)], 0.9, p);
            }
        }
        // the split between the two cases
        let seam = p[0].hypot(d * 0.9) - 0.4;
        z = smax(z, -seam, 0.25);
        smax(z, H + 5.6 - 0.1 * (p[1] - 5.0) - p[2], 1.0) * 0.92
    };
    let e = RAD + V3::splat(1.0);
    Func(f, C - e, C + e)
}

/// Specks of color in the outer coat, and the turned-up margin of the case.
fn speckles(cfg: &Cfg, o: &mut Vec<Op>) {
    let hit = case(HIT);
    let mut rng = Rng::new(SEED);
    let mut pts: Vec<V3> = Vec::new();
    for _ in 0..4000 {
        let d = rng.normal3(0.0, 1.0).unit();
        let p = case(d);
        let r = rng.uniform(0.4, 0.85);
        let long = rng.uniform(1.0, 1.5);
        if d[2] < -0.12 || (p - hit).len() < 7.2 || p[0].abs() < 1.1 || pts.iter().any(|&q| (p - q).len() < 2.0) {
            continue;
        }
        pts.push(p);
        let turn = v(rng.unit() - 0.5, rng.unit() - 0.5, 0.3);
        o.push(add(Ellipsoid(p, v(r, r * long, cfg.pick(0.24, 0.32)), basis(out(p), turn)), 0.1));
        if pts.len() == 150 {
            break;
        }
    }
    let rim: Vec<V3> = linspace(-0.36 * PI, 1.36 * PI, 60)
        .map(|w| {
            let mut low = 0.35_f64;
            for _ in 0..6 {
                let p = case(v(w.cos() * (1.0 - low * low).sqrt(), w.sin() * (1.0 - low * low).sqrt(), -low));
                low = (low - (H + 6.1 - 0.1 * (p[1] - 5.0) - p[2]) / RAD[2]).clamp(0.0, 0.9);
            }
            case(v(w.cos() * (1.0 - low * low).sqrt(), w.sin() * (1.0 - low * low).sqrt(), -low))
        })
        .collect();
    o.push(add(Tube::new(&rim, &[0.62; 60], false), 0.3));
}

// ---------------------------------------------------------------- the beetle
/// Belly with its plates, and the neck shield with a rim, pits and two blunt horns.
fn trunk(cfg: &Cfg, o: &mut Vec<Op>) {
    let rings = move |p: V3| 0.22 * step(0.3, 0.95, ((p[1] + 0.03 * p[0] * p[0]) * TAU / 3.0).sin());
    o.push(add(Displace(Ellipsoid(a(0.0, 4.8, 5.6), v(9.0, 11.4, 3.8), M3::ID), rings, 0.25), 0.3));
    let k = Local::new(a(0.0, -7.6, 8.3), rot(-6.0, 0.0, 0.0), 1.0);
    o.push(add(k.ell([0.0, 0.0, -0.2], [7.9, 4.5, 5.3]), 0.3));
    o.push(add(k.ell([0.0, -1.6, 0.6], [6.3, 3.9, 4.4]), 0.5));
    // rims behind and in front
    for (y, rx, rz, r) in [(2.0, 7.5, 5.15, 0.62), (-4.0, 4.9, 3.6, 0.5)] {
        let arc: Vec<V3> = linspace(-0.15, PI + 0.15, 31).map(|w| k.p(rx * w.cos(), y - 0.9 * w.sin(), rz * w.sin() - 0.2)).collect();
        o.push(add(Tube::new(&arc, &[r; 31], false), 0.2));
    }
    o.push(sub(k.vine(&[[0.0, 1.2, 5.3], [0.0, -1.6, 5.2], [0.0, -3.6, 4.1]], &[0.3, 0.42, 0.3]), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[4.2 * s, -1.4, 2.8], [5.8 * s, -2.8, 5.4], [6.3 * s, -5.2, 7.4]], &[1.7, 1.15, 0.42]), 0.8));
        o.push(add(k.cone([6.6 * s, 0.8, 0.4], [9.1 * s, 1.4, 0.2], 1.7, 0.55), 0.7));
        if !cfg.fdm {
            for (x, y, z) in [(1.3, -0.2, 5.1), (2.5, -0.9, 4.8), (1.6, -2.2, 4.6), (3.1, 0.5, 4.7), (2.8, -2.6, 4.0), (4.5, 0.6, 3.9), (1.1, -3.4, 4.1), (6.2, -0.4, 2.5), (6.7, -1.0, 1.0), (5.9, -2.4, 0.8), (6.9, 0.9, 1.9)] {
                // on the shield's surface, outward from its middle
                let d = v(x * s, y, z);
                let t = 1.0 / v(d[0] / 7.9, d[1] / 4.6, d[2] / 5.2).len();
                o.push(sub(Sphere(k.at(d * t), 0.3), 0.08));
            }
        }
    }
}

fn head_frame() -> Local {
    Local::new(a(-0.4, -12.6, 7.0), rot(0.0, 0.0, -9.0) * rot(4.0, 0.0, 0.0), 1.0)
}

/// Head with a forked horn, faceted eyes, clubbed antennae and jaws that close on the hammer's head.
fn head(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = head_frame();
    let tip = |r: f64| cfg.pick(r, 0.5);
    o.push(add(k.ell([0.0, 0.0, 0.0], [4.1, 3.5, 3.1]), 0.3));
    o.push(add(k.ell_r([0.0, -2.8, -0.35], [3.0, 1.8, 1.05], rot(14.0, 0.0, 0.0)), 0.3)); // face plate
    let edge: Vec<V3> = linspace(-1.0, 1.0, 15).map(|t: f64| k.p(3.0 * t, -2.9 - 1.75 * (1.0 - t * t).sqrt(), -0.75)).collect();
    o.push(add(Tube::new(&edge, &[cfg.pick(0.36, 0.5); 15], false), 0.12));
    o.push(add(k.ell([0.0, -3.8, -1.45], [1.5, 1.0, 0.65]), 0.15)); // lip
    for s in [-1.0, 1.0] {
        let e = [3.45 * s, -1.0, 0.75];
        let facets = hide(0.5, SEED + 5);
        let amp = cfg.pick(0.07, 0.0);
        o.push(sub(k.sphere(e, 1.55), 0.15));
        o.push(add(Displace(k.sphere(e, 1.4), move |p: V3| -amp * facets(p), 0.1), 0.05));
        // the ridge that half divides a beetle's eye
        o.push(add(k.vine(&[[2.2 * s, -2.6, 1.0], [3.7 * s, -2.5, 1.1], [4.95 * s, -1.3, 1.1]], &[0.55, 0.42, tip(0.34)]), 0.15));
        // jaws
        o.push(add(k.vine(&[[2.0 * s, -2.4, -1.5], [4.6 * s, -4.4, -1.8], [4.7 * s, -7.2, -1.9], [2.7 * s, -9.4, -1.9]], &[1.5, 1.45, 1.1, 0.5]), 0.3));
        o.push(add(k.vine(&[[3.6 * s, -3.4, -1.0], [5.3 * s, -5.0, -1.2], [5.2 * s, -7.2, -1.5]], &[0.35, 0.45, 0.35]), 0.25)); // keel
        for (y, x, l) in [(-4.9, 4.2, 1.5), (-6.4, 4.4, 2.1), (-7.9, 3.9, 1.7)] {
            o.push(add(k.cone([x * s, y, -1.9], [(x - l) * s, y - 0.25, -1.9], 0.85, tip(0.22)), 0.15));
        }
        // palps
        o.push(add(k.vine(&[[1.2 * s, -3.0, -2.0], [1.8 * s, -4.3, -3.3], [1.5 * s, -5.3, -4.3]], &[0.5, 0.45, 0.62]), 0.12));
        o.push(add(Ring(k.p(1.75 * s, -4.4, -3.4), k.dir(0.0, -0.7, -0.7), 0.42, 0.2), 0.05));
        // antennae: beads, then a fan of three leaves
        let line: Vec<V3> = spline(&[k.p(3.0 * s, -2.8, 0.0), k.p(4.9 * s, -4.4, 1.4), k.p(7.4 * s, -4.4, 2.3)], 4);
        for (i, w) in line.windows(2).enumerate() {
            let r = cfg.pick(if i == 0 { 0.6 } else { 0.42 }, 0.55);
            o.push(add(Cone(w[0], w[1], r * 0.85, r * 1.15), 0.05));
        }
        let end = line[line.len() - 1];
        for i in -1..=1 {
            let q = k.dir(s * 0.9, -0.55 * f64::from(i) - 0.15, 0.15 + 0.35 * f64::from(i));
            o.push(add(FlatCone::new(end - q * 0.2, end + q * 2.4, 0.35, 0.62, cfg.pick(0.5, 0.85), k.dir(0.0, 0.3, 1.0)).rounded(0.2), 0.08));
        }
    }
    // horn: a boss, a keeled shaft that sweeps back, a fork
    o.push(add(k.ell([0.0, -1.0, 2.0], [2.2, 2.0, 1.5]), 0.6));
    let shaft = [[0.0, -1.4, 2.2], [0.0, -4.2, 5.0], [0.0, -4.9, 8.0], [0.0, -4.0, 10.4]];
    o.push(add(k.vine(&shaft, &[1.75, 1.3, 1.05, 0.95]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[0.0, -4.2, 9.9], [1.2 * s, -3.6, 11.5], [2.2 * s, -2.3, 12.6]], &[0.9, 0.72, tip(0.3)]), 0.25));
        o.push(add(k.cone([0.0, -4.6, 6.3], [1.6 * s, -5.0, 7.3], 0.75, tip(0.3)), 0.3));
    }
    for i in 0..5 {
        // growth rings at the root
        let p = k.at(v(0.0, -2.5, 3.2).lerp(v(0.0, -4.6, 6.0), f64::from(i) / 4.0));
        o.push(sub(Ring(p, k.dir(0.0, -0.55, 0.8), 1.62 - 0.13 * f64::from(i), cfg.pick(0.15, 0.18)), 0.08));
    }

    // the head of the hammer, cracked, the stub of its haft still in the eye
    let b = Local::new(k.p(0.0, -6.9, -1.9), k.r * rot(9.0, 0.0, 7.0), 1.0);
    o.push(add(b.cuboid([0.0, 0.0, 0.0], [1.7, 1.05, 1.1], 0.18), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(b.disc([1.5 * s, 0.0, 0.0], [2.65 * s, 0.0, 0.0], 1.05, 1.4, 0.18), 0.08));
    }
    o.push(sub(b.vine(&[[0.8, -1.2, 1.2], [1.1, -1.25, 0.4], [0.7, -1.2, -0.2], [1.0, -1.15, -1.2]], &[0.2, 0.17]), 0.03));
    o.push(sub(b.cone([0.8, -1.2, 1.2], [1.1, 0.8, 1.2], 0.2, 0.14), 0.03));
    o.push(add(b.cone([0.0, 0.0, 0.6], [-0.1, -0.1, 2.0], 0.72, 0.68), 0.03));
    for (x, y, l) in [(-0.35, 0.1, 1.5), (0.3, -0.25, 1.0), (0.2, 0.35, 0.7)] {
        o.push(add(b.cone([x, y, 1.7], [1.25 * x, 1.2 * y, 2.0 + l], 0.36, tip(0.22)), 0.04));
    }
}

/// A leg: hip, knee and ankle, then the foot of beads to `toe`. Spines along the outside of the shin.
fn leg(cfg: &Cfg, [hip, knee, ankle, toe]: [V3; 4], outside: V3, o: &mut Vec<Op>) {
    let tip = cfg.pick(0.24, 0.5);
    o.push(add(Sphere(hip, 1.9), 0.4));
    let bow = hip.lerp(knee, 0.5) + UP * 0.5;
    o.push(add(limb_swell(&[hip, bow, knee], &[1.45, 1.75, 1.15], 7, &[(0.45, 0.18)]), 0.3));
    o.push(add(Sphere(knee, 1.3), 0.15));
    let d = (ankle - knee).unit();
    let n = outside.perp(d).unit();
    // the shin widens to the ankle and ends in spurs
    o.push(add(Tube::new(&spline(&[knee, knee.lerp(ankle, 0.5) + n * 0.25, ankle], 5), &ramp(&[0.85, 0.95, 1.25], 11), true), 0.12));
    o.push(add(FlatCone::new(knee + d * 0.8 + n * 0.5, ankle + n * 0.6, 0.35, 0.9, cfg.pick(0.7, 1.0), n).rounded(0.2), 0.2)); // keel
    for u in [0.32, 0.56, 0.80] {
        let q = knee.lerp(ankle, u) + n * 0.7;
        o.push(add(Cone(q, q + n * (1.1 + 0.6 * u) + d * 0.9, 0.62, tip), 0.15));
    }
    let w = d.cross(n);
    if !cfg.fdm {
        // bristles: a comb down the inside of the shin, a few on the thigh
        for i in 0..8 {
            let q = knee.lerp(ankle, 0.2 + 0.095 * f64::from(i)) - n * 0.72 + w * (0.28 * if i % 2 == 0 { 1.0 } else { -1.0 });
            o.push(add(Cone(q, q - n * 0.62 + d * 0.5, 0.32, 0.17), 0.06));
        }
        let up = (knee - hip).unit();
        let side = up.cross(UP).unit();
        for (u, a) in [(0.35, 0.6), (0.5, -0.5), (0.62, 0.9), (0.72, -0.1), (0.42, -1.2), (0.8, 0.5)] {
            let out = UP.perp(up).unit() * f64::cos(a) + side * f64::sin(a);
            let q = hip.lerp(knee, u) + UP * (2.0 * u * (1.0 - u)) + out * 1.35;
            o.push(add(Cone(q, q + out * 0.62 + up * 0.5, 0.32, 0.17), 0.06));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(Cone(ankle + w * (0.6 * s), ankle + d * 1.5 + w * (1.25 * s) - n * 0.2, 0.55, tip), 0.12));
    }
    // foot
    let line: Vec<V3> = linspace(0.0, 1.0, 5).map(|u| ankle.lerp(toe, u) - UP * (0.35 * (u * PI).sin())).collect();
    o.push(add(Tube::new(&line, &[cfg.pick(0.5, 0.58); 5], false), 0.1));
    for q in line.windows(2) {
        let t = (q[1] - q[0]).unit();
        o.push(add(Cone(q[0] + t * 0.1, q[1] - t * 0.12, 0.45, 0.78), 0.05));
    }
    let t = (toe - ankle).unit();
    let side = t.cross(UP).unit();
    for s in [-1.0, 1.0] {
        let e = toe + (t + side * (0.75 * s)).unit() * 1.1 + UP * 0.12;
        o.push(add(vine(&[toe, e, e + t * 0.5 - UP * 0.65], &[0.55, 0.46, cfg.pick(0.28, 0.5)]), 0.1));
    }
}

fn legs(cfg: &Cfg, o: &mut Vec<Op>) {
    for s in [-1.0, 1.0] {
        let front = if s > 0.0 {
            [a(6.4, -8.0, 5.4), a(11.8, -11.2, 10.0), a(12.6, -14.2, 3.2), a(14.2, -16.8, 1.25)]
        } else {
            // pawing the air
            [a(-6.4, -8.0, 5.6), a(-11.6, -11.0, 8.6), a(-14.4, -13.6, 14.0), a(-16.2, -16.0, 12.4)]
        };
        leg(cfg, front, v(s, -0.2, 0.5), o);
        leg(cfg, [a(7.4 * s, 0.6, 5.2), a(14.0 * s, 0.0, 9.8), a(17.2 * s, -1.4, 3.2), a(20.2 * s, -2.2, 1.25)], v(s, 0.2, 0.6), o);
        leg(cfg, [a(6.8 * s, 9.0, 5.2), a(12.4 * s, 11.6, 9.6), a(13.8 * s, 14.6, 3.2), a(15.0 * s, 17.0, 1.25)], v(s, 0.6, 0.6), o);
    }
}

// ---------------------------------------------------------------- the goblin
/// Stretched out on top of the case, one hand beside the crater, its tongue down to the innermost coat.
fn goblin(cfg: &Cfg, o: &mut Vec<Op>) {
    let hip = over(-0.9, 9.2, 1.9);
    let belly = over(-0.3, 6.4, 2.7);
    let chest = over(0.7, 3.6, 3.7);
    let ahead = (chest - hip).unit();
    let m = basis(ahead, UP);
    o.push(add(Ellipsoid(hip, v(1.95, 1.65, 1.6), m), 0.12));
    o.push(add(Ellipsoid(belly, v(1.8, 1.5, 2.2), m), 0.5));
    o.push(add(Ellipsoid(chest, v(2.3, 1.55, 1.75), m), 0.5));
    // backbone and shoulder blades of a goblin that lives on sweets
    let back: Vec<V3> = spline(&[belly + m * v(0.0, 1.45, 0.4), chest + m * v(0.0, 1.5, -0.3), chest + m * v(0.1, 1.15, 1.7)], 4);
    o.extend(back.iter().map(|p| add(Sphere(*p, cfg.pick(0.34, 0.5)), 0.12)));
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(chest + m * v(1.5 * s, 1.0, 0.6), chest + m * v(0.7 * s, 1.35, -0.9), 0.75, 0.4, 0.7, m.0[0]).rounded(0.25), 0.2));
        for i in 0..3 {
            let z = -0.7 - 0.75 * f64::from(i);
            let rib = [m * v(0.6 * s, 1.5, z + 0.3), m * v(1.65 * s, 0.85, z), m * v(2.1 * s, -0.2, z - 0.1)].map(|q| chest + q);
            o.push(add(vine(&rib, &[cfg.pick(0.22, 0.3)]), 0.15));
        }
    }
    // legs: the knees drawn up on both sides, toes dug in
    for (s, kx, ky, fx, fy) in [(1.0, 4.4, 6.4, 4.9, 11.2), (-1.0, -5.8, 7.6, -5.2, 12.4)] {
        let h = hip + v(1.0 * s, 0.1, -0.2);
        let (n, f) = (over(kx, ky, 1.0), over(fx, fy, 0.95));
        o.push(add(limb(&[h, h.lerp(n, 0.5) + UP * 0.35, n], &[1.3, 1.15, 0.9], 6), 0.35));
        o.push(add(limb_swell(&[n, n.lerp(f, 0.5) + UP * 0.2, f], &[0.88, 0.8, 0.58], 6, &[(0.35, 0.14)]), 0.2));
        let d = (f - n).unit();
        o.push(add(Ring(n.lerp(f, 0.42), d, 0.78, cfg.pick(0.3, 0.45)), 0.08)); // cuff
        // foot, sole up, on its toes
        let e = over(fx + 0.1 * s, fy + 2.2, 0.5);
        let t = (e - f).unit();
        let side = t.cross(out(e)).unit();
        o.push(add(Sphere(f + UP * 0.25, 0.72), 0.2));
        o.push(add(FlatCone::new(f, e, 0.6, 0.95, 0.9, side).rounded(0.35), 0.25));
        for x in [-0.8, 0.0, 0.8] {
            let q = e + side * (0.75 * x);
            o.push(add(Cone(q, q + t * 1.0 + side * (0.4 * x) - out(e) * 0.35, 0.44, cfg.pick(0.32, 0.5)), 0.12));
        }
    }
    // belt and ragged tunic
    let belt: Vec<V3> = linspace(0.0, TAU, 25).map(|w| hip.lerp(belly, 0.45) + m * v(2.0 * w.cos(), 1.68 * w.sin(), 0.0)).collect();
    o.push(add(Tube::new(&belt, &[cfg.pick(0.38, 0.5); 25], false), 0.06));
    let n = cfg.choose(9, 6);
    for i in 0..n {
        let w = linspace(-0.25, PI + 0.25, n).nth(i).unwrap_or(0.0);
        let r = m * v(w.cos(), w.sin(), 0.0);
        let p = hip.lerp(belly, 0.3) + m * v(1.75 * w.cos(), 1.5 * w.sin(), 0.0);
        let q = p - ahead * (2.0 + 0.5 * (2.7 * i as f64).sin()) + r * 0.4;
        o.push(add(FlatCone::new(p, q, 0.8, cfg.pick(0.35, 0.5), cfg.pick(0.7, 1.0), ahead.cross(r)).rounded(0.2), 0.12));
    }

    // the hand beside the crater
    let sh = chest + m * v(1.75, 0.2, 0.5);
    let sh = if sh[0] > chest[0] { sh } else { chest + m * v(-1.75, 0.2, 0.5) };
    let palm = over(8.3, 2.2, 0.0);
    let up = out(palm);
    let wr = palm + up * 0.75;
    let (el, wr) = two_bone(sh, wr, 4.0, 4.0, v(0.8, 0.5, 0.9));
    arm(cfg, sh, el, wr, o);
    o.extend(open_hand(cfg, wr - up * 0.15, v(0.35, -1.0, -0.3).perp(up), -up, 0.95, 0.25, 0.35, true));
    // the fist with the snapped haft
    let sh = chest * 2.0 - sh + UP * 0.6;
    let hand = a(-6.4, 2.0, 25.6);
    let (el, _) = two_bone(sh, hand, 3.5, 3.5, v(-0.5, 0.6, -0.8));
    let d = v(-0.42, -0.25, 1.0).unit();
    arm(cfg, sh, el, hand - (hand - el).unit() * 0.5, o);
    let haft = cfg.r_haft(0.55);
    o.extend(grip_ops(cfg, hand, d, v(-0.6, -0.8, 0.0).perp(d).unit(), haft, 0.9));
    o.push(add(Cone(hand - d * 2.6, hand + d * 3.4, haft + 0.1, haft), 0.03));
    o.push(add(Sphere(hand - d * 2.7, haft + 0.22), 0.1));
    let e1 = d.cross(UP).unit();
    for (x, y, l) in [(0.3, 0.1, 1.9), (-0.3, 0.2, 1.3), (0.0, -0.33, 0.9)] {
        let q = hand + d * 3.1 + (e1 * x + d.cross(e1) * y);
        o.push(add(Cone(q, q + d * l + e1 * (0.35 * x), cfg.pick(0.32, 0.5), cfg.pick(0.18, 0.45)), 0.04));
    }

    face(cfg, chest, o);

    // a sack with the day's other sweets
    let s = Local::new(belly + UP * 1.9 + v(-0.7, 1.0, 0.0), rot(-20.0, 8.0, 0.0), 1.0);
    let folds = Noise3::new(1.3, SEED + 7);
    o.push(add(Displace(s.ell([0.0, 0.3, 0.2], [1.75, 2.0, 1.6]), move |p: V3| 0.16 * folds.at(p), 0.2), 0.15));
    o.push(add(s.vine(&[[-0.2, -1.2, 1.0], [0.0, -1.7, 1.6]], &[0.85, 1.0]), 0.2));
    o.push(add(Ring(s.p(-0.1, -1.35, 1.2), s.dir(0.1, -0.6, 0.8), 0.86, cfg.pick(0.28, 0.4)), 0.05));
    o.push(cane(cfg, &[s.p(0.0, -1.3, 1.2), s.p(0.2, -1.8, 3.4), s.p(0.5, -1.9, 4.6), s.p(1.5, -1.8, 5.0), s.p(2.1, -1.7, 4.1)], 0.5));
    // a patch, sewn on
    let q = s.p(0.9, 1.3, 1.2);
    let n = (q - s.p(0.0, 0.3, 0.2)).unit();
    o.push(add(Cuboid(q, v(0.75, 0.7, 0.3), 0.12, basis(n, UP)), 0.04));
    if !cfg.fdm {
        for i in 0..8 {
            let (sn, cs) = (TAU * f64::from(i) / 8.0 + 0.4).sin_cos();
            let e = basis(n, UP) * v(cs, sn, 0.0);
            o.push(add(Cone(q + e * 0.55 + n * 0.25, q + e * 1.05 + n * 0.05, 0.13, 0.13), 0.03));
        }
    }
    let strap = [s.p(-1.2, -0.8, 0.8), chest + m * v(-1.5, 1.3, 0.3), chest + m * v(0.2, 1.62, 0.9), chest + m * v(1.9, 0.7, 0.6)];
    o.push(add(vine(&strap, &[cfg.pick(0.34, 0.48)]), 0.08));
}

fn arm(cfg: &Cfg, sh: V3, el: V3, wr: V3, o: &mut Vec<Op>) {
    o.push(add(Sphere(sh, 1.0), 0.35));
    o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.9, 0.8, 0.64], 6, &[(0.45, 0.14)]), 0.25));
    o.push(add(limb_swell(&[el, el.lerp(wr, 0.5), wr], &[0.66, 0.64, 0.47], 6, &[(0.3, 0.16)]), 0.15));
    for u in [0.45, 0.62] {
        o.push(add(Ring(el.lerp(wr, u), (wr - el).unit(), 0.56, cfg.pick(0.24, 0.4)), 0.06)); // rags round the wrist
    }
}

/// Head with the mouth wide open and both eyes crossed on the tip of its tongue.
fn face(cfg: &Cfg, chest: V3, o: &mut Vec<Op>) {
    let k = Local::new(chest + v(1.7, -3.6, 1.9), rot(0.0, 0.0, 10.0) * rot(4.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0), 1.15);
    let fat = |r: f64| cfg.pick(r, 0.45);
    o.push(add(limb(&[chest + UP * 0.3, k.p(0.0, 1.2, -0.6)], &[1.15, 1.0], 4), 0.4));
    o.push(add(k.ell([0.0, 0.25, 0.4], [2.1, 2.15, 1.85]), 0.1));
    o.push(add(k.ell([0.0, -0.8, -1.0], [1.7, 1.5, 1.2]), 0.45));
    o.push(add(k.ell([0.0, -1.05, -2.75], [1.4, 1.2, 0.7]), 0.4)); // jaw, dropped
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.3 * s, -1.4, -0.35], [0.7, 0.6, 0.5]), 0.25)); // cheek
        // ear
        let (p, q) = (k.p(1.75 * s, 0.35, 0.3), k.p(5.3 * s, 1.5, 1.3 + 0.3 * s));
        o.push(add(FlatCone::new(p, q, 1.3 * k.s, cfg.pick(0.32, 0.5), cfg.pick(0.85, 1.1), k.dir(-0.3 * s, 0.1, 1.0)).rounded(0.25), 0.3));
        let hollow = p.lerp(q, 0.36) + k.dir(0.0, -1.0, 0.0) * 0.45;
        o.push(sub(Ellipsoid(hollow, v(0.7, 0.4, 1.7), basis(q - p, k.dir(0.0, -1.0, 0.0))), 0.12));
        o.push(add(Ring(p.lerp(q, 0.62) - UP * 0.65, (q - p).unit(), 0.52, cfg.pick(0.24, 0.4)), 0.04)); // ear ring
        // eye, brow
        o.push(sub(k.ell([0.92 * s, -2.0, 0.6], [0.95, 0.7, 0.9]), 0.12));
        o.push(add(k.sphere([0.92 * s, -1.5, 0.6], 0.88), 0.03));
        o.push(sub(k.sphere([0.68 * s, -2.38, 0.68], cfg.pick(0.32, 0.36)), 0.03));
        o.push(add(k.vine(&[[0.35 * s, -1.75, 1.75], [1.0 * s, -1.65, 1.85], [1.85 * s, -0.95, 1.25]], &[0.3, 0.36, 0.26].map(fat)), 0.12));
        // corner of the mouth drawn up
        o.push(add(k.vine(&[[0.5 * s, -2.05, -0.75], [1.35 * s, -1.75, -0.8], [1.65 * s, -1.3, -1.6]], &[0.24, 0.27, 0.22].map(fat)), 0.12));
    }
    o.push(sub(k.ell([0.0, -2.0, -1.75], [1.32, 1.15, 0.95]), 0.1));
    for (x, l) in [(-1.0, 0.6), (-0.42, 0.35), (0.95, 0.65)] {
        o.push(add(k.cone([x, -2.0 + 0.3 * x * x, -0.85], [x, -2.05 + 0.3 * x * x, -1.0 - l], fat(0.24), fat(0.1)), 0.03)); // the teeth it still has
    }
    for x in [-1.05, 1.0] {
        o.push(add(k.cone([x, -1.7, -2.6], [x, -1.85, -1.85], fat(0.24), fat(0.12)), 0.03));
    }
    o.push(add(k.vine(&[[0.0, -1.7, 0.45], [0.0, -2.5, 0.2], [0.0, -3.2, 0.05]], &[0.4, 0.44, 0.46]), 0.15)); // nose
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.4 * s, -2.35, -0.12], [0.36, 0.42, 0.3], rot(20.0, 0.0, 0.0)), 0.1));
    }
    for (x, y) in [(-0.5, 0.2), (0.4, 0.6), (0.0, 1.3)] {
        o.push(add(k.vine(&[[x, y, 2.0], [1.4 * x, y + 0.6, 3.0], [2.4 * x, y + 1.6, 3.5]], &[0.5, 0.42, fat(0.28)]), 0.12));
    }
    // the tongue: two halves with a furrow between them, over the lip and down to the innermost coat
    let hit = case(HIT);
    let n = out(hit);
    let floor = hit - n * (COATS[4].1 - 0.25);
    let side = k.dir(1.0, 0.0, 0.0);
    let line = [k.p(0.0, -0.6, -2.0), k.p(0.0, -2.3, -2.35), floor + n * 4.4 + v(-0.1, -1.5, -0.2), floor + n * 1.8 + v(0.0, -0.9, 0.0), floor + v(0.0, 0.3, 0.0)];
    for s in [-1.0, 1.0] {
        let half: Vec<V3> = line.iter().zip([0.4, 0.46, 0.46, 0.4, 0.12]).map(|(p, w)| *p + side * (w * s)).collect();
        o.push(add(vine(&half, &[0.5, 0.56, 0.58, 0.55, 0.46]), 0.16));
    }
    // syrup and slobber: a puddle round the tip, runs over the lower rim
    o.push(add(Ellipsoid(floor - n * 0.2, v(1.3, 1.1, 0.4), basis(n, UP)), 0.2));
    for (x, l) in [(-0.16, 0.34), (0.06, 0.24), (0.24, 0.42)] {
        let pts: Vec<V3> = linspace(0.0, 1.0, 5).map(|u| case(HIT.unit() + v(x, -0.42 - l * u, -0.34 - l * u))).collect();
        let r = cfg.pick(0.36, 0.5);
        o.push(add(vine(&pts, &[r, r, r * 1.05, r * 1.5]), 0.15));
    }
}

// ---------------------------------------------------------------- the ground
/// Splinter of the case: a curved piece of radius e whose coats break off one after the other.
fn splinter(k: Local, e: f64, seed: u64) -> Op {
    let nz = Noise3::new(1.6, seed);
    let f = move |p: V3| {
        let q = k.local(p);
        let r = (q + v(0.0, 0.0, 9.0)).len() - 9.0;
        let w = q[1].atan2(q[0]);
        // a broken outline
        let edge = q[0].hypot(q[1]) * (1.0 + 0.16 * (3.0 * w + seed as f64).sin() + 0.1 * (5.0 * w).cos()) + 0.45 * nz.at(p);
        (0..4)
            .map(|j| {
                let j = f64::from(j);
                smax((r + 0.55 * j + 0.3).abs() - 0.33, edge - e * (0.58 + 0.15 * j), 0.1)
            })
            .fold(9.0, f64::min)
            * 0.8
    };
    let b = V3::splat(e * 1.5 + 1.5);
    add(Func(f, k.c - b, k.c + b), 0.05)
}

/// Splinters of the case, the bent pickaxe and a blunted chisel in the frosting.
fn litter(cfg: &Cfg, o: &mut Vec<Op>) {
    for (i, (x, y, z, e, r)) in [
        (-9.4, -17.6, 2.4, 3.2, rot(38.0, -16.0, 20.0)),
        (-16.8, 6.0, 2.5, 3.0, rot(-14.0, -36.0, 0.0)),
        (-17.4, 10.2, 1.0, 1.7, rot(160.0, 14.0, 10.0)),
        (7.4, -18.4, 1.5, 1.9, rot(24.0, 26.0, 30.0)),
        (0.6, 19.8, 2.2, 2.7, rot(-36.0, 10.0, 0.0)),
    ]
    .into_iter()
    .enumerate()
    {
        o.push(splinter(Local::new(a(x, y, z), r, 1.0), e, SEED + 20 + i as u64));
    }
    // pickaxe: its points curled up like a ram's horns
    let k = Local::new(a(16.6, 7.0, 1.05), rot(0.0, 0.0, 74.0), 1.0);
    let haft = cfg.r_haft(0.55);
    o.push(add(k.cone([-3.8, 0.0, -0.3], [4.2, 0.0, 0.3], haft, haft + 0.08), 0.05));
    o.push(add(Cuboid(k.p(3.9, 0.0, 0.3), v(0.75, 0.95, 0.75), 0.15, k.r), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[3.9, 0.5 * s, 0.4], [3.9, 2.4 * s, 0.6], [4.3, 3.1 * s, 1.9], [3.5, 2.3 * s, 2.8]], &[0.75, 0.68, 0.58, cfg.pick(0.36, 0.5)]), 0.08));
    }
    // chisel, stuck upright
    let k = Local::new(a(7.6, 20.2, 0.6), rot(-14.0, 16.0, 0.0), 1.0);
    o.push(add(k.cone([0.0, 0.0, -0.4], [0.0, 0.0, 2.6], 0.62, 0.55), 0.05));
    o.push(add(k.cone([0.0, 0.0, 2.6], [0.0, 0.0, 4.6], 0.75, 0.9), 0.05));
    o.push(add(k.disc([0.0, 0.0, 4.6], [0.0, 0.0, 5.3], 1.2, 1.05, 0.2), 0.05)); // mushroomed by the blows
}
