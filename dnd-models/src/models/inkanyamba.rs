//! Inkanyamba (#174), Gargantuan, 50 mm base: the great serpent with the head of a horse that the Zulu and the Xhosa know from the pool
//! below Howick Falls. Storms and whirlwinds that take the roofs off houses are its anger; it is said to be angriest when it was deceived by a false
//! pool, some shiny roof or water butt. Here it has found the washtub, and has already taken the roof.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{boulder, curve, spline, Local};
use crate::kits::legends::{blades, fins, floor, horse_head, on, water, WIDE};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const TUB: V3 = on(1.4, -19.0, 0.4);
/// The serpent from the tip of the tail to the head, and its radii.
const LINE: [V3; 16] = [
    on(14.6, 7.6, 26.0), on(16.8, 6.4, 19.0), on(16.6, 8.8, 11.0), on(13.0, 13.4, 5.6), on(5.0, 16.0, 3.6), on(-5.0, 15.6, 3.4), on(-13.4, 9.4, 3.8), on(-15.2, -0.4, 4.0),
    on(-9.8, -8.6, 4.8), on(-0.6, -10.6, 6.4), on(7.4, -6.6, 9.2), on(8.0, 1.0, 13.0), on(2.4, 5.4, 18.0), on(-3.2, 3.0, 24.0), on(-3.0, -1.6, 30.0), on(0.0, -4.2, 35.0),
];
const THICK: [f64; 16] = [0.9, 1.4, 2.0, 2.6, 3.1, 3.5, 3.8, 4.0, 4.0, 3.9, 3.7, 3.4, 3.1, 2.8, 2.5, 2.2];

fn serpent(cfg: &Cfg) -> Vec<Op> {
    let line = spline(&LINE, 6);
    let n = line.len();
    let radii: Vec<f64> = (0..n).map(|i| { let u = i as f64 / 6.0; let k = (u as usize).min(14); THICK[k] + (THICK[k + 1] - THICK[k]) * (u - k as f64) }).collect();
    let (a, big) = (cfg.pick(0.14, 0.08), Noise3::new(3.0, 1881));
    // small scales in slanting rows
    let scales = move |q: V3| a * ((3.9 * (q[0] + q[2])).sin() * (3.9 * (q[1] - q[2])).sin() + 0.5 * (5.5 * q[2]).cos()) + 0.12 * big.at(q);
    let mut o = vec![add(Displace(Tube::new(&line, &radii, true), scales, 0.4), 0.4)];
    // on the coil the back faces up and out, on the neck to the rear
    o.extend(fins(cfg, &line, &radii, 2.6, [1.6, 3.0], |p| {
        let w = ((p[2] - 3.6 - 9.0) / 8.0).clamp(0.0, 1.0);
        let out = v(p[0], p[1], 0.0).unit() * 0.5 + UP;
        out * (1.0 - w) + v(0.25 * p[0], 1.0, 0.35) * w
    }));
    let l = Local(LINE[15] + v(0.5, -0.9, 0.9), rot(30.0, 0.0, 8.0), 1.12);
    o.push(add(Cone(LINE[14], l.c, 2.5, 2.1), 0.8));
    o.extend(horse_head(cfg, &l, 1.5, [0.55, -0.9, -0.2]));
    // mane of fins, wet forelock
    for (i, y) in linspace(0.4, 2.6, 3).enumerate() {
        let z = 2.4 - 0.9 * i as f64;
        o.push(add(l.ell_r([0.0, y + 0.8, z], [cfg.pick(0.34, 0.45), 0.9, 2.3], rot(-34.0 - 18.0 * i as f64, 0.0, 0.0)), 0.25));
    }
    for x in [-0.5, 0.1, 0.6] {
        o.push(add(l.tube(&[[0.5 * x, 0.2, 2.2], [x, -1.4, 2.3], [1.4 * x, -2.9, 1.5]], &[0.5, 0.45, cfg.pick(0.26, 0.4)]), 0.12));
    }
    o
}

/// The whirlwind in the coil: a funnel of water that carries the neck.
fn whirl(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(1.2, 1882);
    let wind = move |p: V3| {
        let z = p[2] - 3.6;
        let (x, y) = (p[0] - 0.8 - 0.9 * (0.3 * z).sin(), p[1] - 1.2 - 0.7 * (0.3 * z).cos());
        let r = 3.0 + 0.16 * z + 3.6 * (-z / 2.0).exp();
        let a = y.atan2(x);
        let groove = 0.5 * (3.0 * a - 0.95 * z).sin() + 0.16 * n.at(p);
        (0.7 * (x.hypot(y) - r - groove)).max(z - 15.6)
    };
    let mut o = vec![add(Func(wind, on(-9.0, -8.0, -0.8), on(10.0, 10.0, 16.4)), 0.6)];
    // spray thrown out of it
    for i in 0..cfg.choose(10, 6) {
        let a = 2.4 * i as f64;
        let z = 2.0 + 1.2 * i as f64;
        let r = 4.2 + 0.16 * z;
        let p = |b: f64, r: f64, z: f64| on(0.8 + r * (a + b).cos(), 1.2 + r * (a + b).sin(), z);
        o.push(add(curve(&[p(0.0, r - 1.7, z), p(0.35, r + 0.4, z + 0.4), p(0.65, r + 1.7, z + 1.3)], &[0.7, 0.55, cfg.pick(0.3, 0.45)]), 0.25));
        o.push(add(Sphere(p(0.65, r + 1.7, z + 1.3), 0.55), 0.1));
    }
    o
}

/// The roof of a round hut, thatched, on the tip of the tail like a plate on a stick.
fn roof(cfg: &Cfg) -> Vec<Op> {
    let l = Local(LINE[0] - UP * 0.6, rot(-14.0, 16.0, 0.0), 1.0);
    let (r0, h) = (6.0, 6.2);
    let a = cfg.pick(0.16, 0.1);
    let thatch = move |p: V3| {
        let q = l.local(p);
        let (r, w) = (q[0].hypot(q[1]), q[0].atan2(q[1]));
        let row = (q[2] / 1.5).rem_euclid(1.0); // every layer hangs over the one below
        let side = r - r0 * (1.0 - (q[2] + 0.6) / h).max(0.0) - 0.4 + 0.34 * row - a * (44.0 * w).sin();
        // hollow from below, with the ring beam showing
        let under = -q[2] - 0.5 * (0.35 * (7.0 * w).sin() + 0.3) + 0.55 * (1.0 - r / 4.6).max(0.0) - 0.4;
        (0.66 * side).max(0.8 * under)
    };
    let mut o = vec![add(Func(thatch, l.c - V3::splat(7.6), l.c + V3::splat(7.6)), 0.15)];
    o.push(add(union![0.3; l.cone([0.0, 0.0, 4.6], [0.0, 0.0, 6.2], 0.9, 0.75), l.sphere([0.0, 0.0, 6.4], 0.85)], 0.2));
    // rafters torn off
    for i in 0..8 {
        let (s, c) = (TAU * (i as f64 + 0.3) / 8.0).sin_cos();
        let e = [4.4, 5.6, 5.0, 6.4][i % 4];
        o.push(add(l.cone([2.2 * c, 2.2 * s, 0.2], [e * c, e * s, -1.0], 0.5, 0.42), 0.15));
    }
    o
}

/// The deception: a tub of water with a scrubbing board, a line of washing in it.
fn tub(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(TUB - UP * 0.4, v(4.6, 4.2, 1.5), M3::ID), 0.3), // the bank it stands on
        add(sculpt::disc(TUB, TUB + UP * 3.4, 2.9, 3.4, 0.12), 0.1),
        sub(sculpt::disc(TUB + UP * 2.4, TUB + UP * 4.0, 2.85, 3.0, 0.05), 0.08),
    ];
    for z in [0.9, 2.5] {
        o.push(add(crate::sdf::Ring(TUB + UP * z, UP, 2.95 + 0.15 * z, cfg.pick(0.32, 0.45)), 0.05));
    }
    let staves = cfg.choose(18, 12);
    for i in 0..staves {
        let (s, c) = (TAU * i as f64 / staves as f64).sin_cos();
        o.push(sub(Cone(TUB + v(3.0 * c, 3.0 * s, 0.4), TUB + v(3.5 * c, 3.5 * s, 3.5), 0.13, 0.13), 0.05));
    }
    let l = Local(TUB + v(1.0, 0.6, 3.4), rot(-24.0, 0.0, -24.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.4], [1.3, cfg.pick(0.32, 0.45), 2.1], 0.1), 0.05));
    for z in linspace(-0.6, 1.8, 5) {
        o.push(add(l.cone([-1.0, -0.36, z], [1.0, -0.36, z], 0.24, 0.24), 0.05));
    }
    // a shirt over the rim
    o.push(add(union![0.4; Ellipsoid(TUB + v(-2.6, -1.0, 3.3), v(1.4, 1.5, 0.5), rot(0.0, -20.0, 0.0)), Ellipsoid(TUB + v(-3.7, -1.3, 1.8), v(0.5, 1.4, 1.6), M3::ID)], 0.15));
    for y in [-2.0, -1.2, -0.4] {
        o.push(sub(Cone(TUB + v(-4.2, y, 2.6), TUB + v(-4.3, y - 0.2, 0.6), 0.2, 0.28), 0.12));
    }
    o
}

fn pool(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, water(1883, vec![[0.8, 1.2, 15.0], [-15.0, 0.0, 8.0], [-2.0, 16.0, 8.0], [10.0, 15.0, 7.0]]))];
    for (i, (x, y, r)) in [(-10.6, -18.4, 2.4), (-14.4, -14.8, 1.8), (13.4, -14.6, 2.7), (18.0, -9.0, 2.0), (21.0, -2.6, 1.6), (-20.8, 9.0, 1.7)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.8), v(1.15 * r, r, r), rot(0.0, 12.0, 67.0 * i as f64), 1884 + i as u64), 0.2));
    }
    for (i, (x, y)) in [(-7.4, -20.4), (9.4, -18.0), (16.4, -12.0), (-18.0, -10.6)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.4), 5.4, cfg.choose(9, 6), 1890 + i as u64));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = pool(cfg);
    ops.extend(whirl(cfg));
    ops.extend(serpent(cfg));
    ops.extend(roof(cfg));
    ops.extend(tub(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 38.6)])
}
