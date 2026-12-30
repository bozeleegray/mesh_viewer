//! Adult Gold Dragon (#1038), Huge, on the 50 mm base: `kits::great_dragon` with the gold dragon's head. It stands in a meadow with a
//! forefoot on a banded chest, coins heaped round it, a crown and a goblet on the coins and its books beside them.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{book, boulder, curve, hoop, round, Local};
use crate::kits::great_dragon::{adult_pose, build as dragon, crown, hoard, up, REST};
use crate::kits::legends::blades;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// The chest, its flat lid level under the foot.
fn chest(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(-5.5, -10.5, 0.0), rot(0.0, 0.0, 10.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 1.7], [3.6, 2.55, 2.1], 0.2), 0.05),
        add(l.cuboid([0.0, 0.0, REST - 0.85], [3.85, 2.8, 0.85], 0.3), 0.03),
    ];
    // planks
    for z in [1.2, 2.5] {
        for s in [-1.0, 1.0] {
            o.push(sub(l.cone([-3.6, 2.62 * s, z], [3.6, 2.62 * s, z], 0.16, 0.16), 0.04));
            o.push(sub(l.cone([3.67 * s, -2.5, z], [3.67 * s, 2.5, z], 0.16, 0.16), 0.04));
        }
    }
    // iron bands with rivets, handles, lock
    for x in [-2.5, 2.5] {
        o.push(add(l.cuboid([x, 0.0, 1.9], [0.5, 2.85, 2.0], 0.1), 0.03));
        o.push(add(l.cuboid([x, 0.0, REST - 0.85], [0.5, 3.05, 0.8], 0.15), 0.03));
        for y in [-1.0, 1.0] {
            for z in [0.9, 2.6] {
                o.push(add(l.sphere([x, 2.9 * y, z], cfg.r_feature(0.28)), 0.04));
            }
            o.push(add(l.sphere([x, 3.1 * y, REST - 0.85], cfg.r_feature(0.28)), 0.04));
        }
    }
    for s in [-1.0, 1.0] {
        let r = cfg.r_haft(0.38);
        o.push(add(l.tube(&[[3.5 * s, -1.2, 2.6], [4.15 * s, -0.9, 2.1], [4.15 * s, 0.9, 2.1], [3.5 * s, 1.2, 2.6]], &[r]), 0.08));
    }
    o.push(add(l.cuboid([0.0, -2.75, 3.3], [0.85, 0.35, 1.05], 0.15), 0.04));
    o.push(sub(l.sphere([0.0, -3.15, 3.35], 0.32), 0.03));
    o.push(sub(l.cone([0.0, -3.15, 3.2], [0.0, -3.15, 2.7], 0.2, 0.2), 0.03));
    o
}

/// Coins right and left of the chest, the crown, the goblet and a string of pearls.
fn treasure(cfg: &Cfg) -> Vec<Op> {
    let mut o = hoard(cfg, up(-12.4, -9.2, -0.2), v(3.6, 4.2, 2.4), cfg.choose(60, 38), 10381);
    o.extend(hoard(cfg, up(0.6, -14.2, -0.2), v(3.6, 3.2, 2.0), cfg.choose(48, 30), 10382));
    o.extend(crown(cfg, &Local(up(0.2, -14.4, 1.7), rot(14.0, 10.0, 0.0), 1.0), 1.5));
    // goblet, half sunk in the right heap
    let l = Local(up(-12.6, -9.6, 1.9), rot(12.0, -14.0, 0.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 0.15], 0.95, 0.8, 0.1), 0.08));
    o.push(add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, 1.5], 0.42, 0.42), 0.15));
    o.push(add(l.sphere([0.0, 0.0, 0.85], 0.62), 0.12));
    o.push(add(l.disc([0.0, 0.0, 1.4], [0.0, 0.0, 3.4], 0.75, 1.3, 0.15), 0.15));
    o.push(sub(l.disc([0.0, 0.0, 2.2], [0.0, 0.0, 4.0], 0.45, 0.85, 0.1), 0.05));
    // pearls down the front of the left heap
    let c = up(0.6, -14.2, -0.2);
    let string: Vec<V3> = (0..9)
        .map(|i| {
            let (a, z) = ((-0.9 + 0.2 * i as f64), 0.62 - 0.035 * i as f64);
            let q = (1.0f64 - z * z).sqrt();
            c + v(3.6 * q * a.sin(), -3.2 * q * a.cos(), 2.0 * z) + UP * 0.25
        })
        .collect();
    o.push(add(curve(&string, &[cfg.r_feature(0.26)]), 0.08));
    o.extend(string.iter().map(|&p| add(Sphere(p, 0.46), 0.05)));
    o
}

/// Open flower on a stem.
fn flower(cfg: &Cfg, foot: V3, lean: V3, h: f64) -> Vec<Op> {
    let head = foot + lean + UP * h;
    let axis = (lean * 0.5 + UP * h).unit();
    let x = v(1.0, 0.0, 0.0).perp(axis).unit();
    let y = axis.cross(x);
    let mut o = vec![add(curve(&[foot - UP * 0.4, foot + lean * 0.3 + UP * (0.55 * h), head], &[0.55, cfg.r_haft(0.42), cfg.r_haft(0.42)]), 0.1)];
    for i in 0..5 {
        let (s, c) = (TAU * i as f64 / 5.0).sin_cos();
        let d = (x * c + y * s + axis * 0.35).unit();
        let side = axis.cross(d).unit();
        o.push(add(Ellipsoid(head + d * 0.95, v(0.62, cfg.pick(0.34, 0.45), 1.05), M3([side, d.cross(side), d])), 0.06));
    }
    o.push(add(Sphere(head + axis * 0.25, 0.55), 0.05));
    o
}

/// Sheaf of wheat standing at c, tied round the middle.
fn sheaf(cfg: &Cfg, c: V3) -> Vec<Op> {
    let mut o = vec![add(Cone(c, c + v(0.0, 0.0, 5.6), 1.0, 0.85), 0.1)];
    let n = cfg.choose(12, 8);
    for (i, a) in round(n, 0.2).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let z = 6.6 + 0.7 * (2.3 * i as f64).sin();
        let line = [c + d * 1.5, c + d * 0.95 + v(0.0, 0.0, 3.2), c + d * 1.75 + v(0.0, 0.0, z)];
        o.push(add(curve(&line, &[cfg.r_haft(0.42)]), 0.08));
        // the ear nods outward
        let e = line[2];
        o.push(add(Cone(e, e + d * 0.6 + v(0.0, 0.0, 1.3), 0.62, cfg.r_feature(0.35)), 0.06));
    }
    o.push(add(hoop(c + v(0.0, 0.0, 3.1), v(0.0, 0.0, 1.0), 1.3, 0.36), 0.08));
    o.push(add(Sphere(c + v(0.3, -1.6, 3.1), 0.55), 0.1));
    o
}

/// Meadow: books, grass, flowers and two stones.
fn meadow(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (z, turn, e) in [(0.55, 20.0, [1.9, 2.3, 0.65]), (1.75, -8.0, [1.7, 2.1, 0.65]), (2.85, 34.0, [1.45, 1.8, 0.55])] {
        o.extend(book(cfg, &Local(up(8.0, -14.2, z), rot(0.0, 0.0, turn), 1.0), e));
    }
    for (i, (x, y, h)) in [(-11.8, 7.2, 4.6), (-14.6, 4.0, 3.8), (-9.0, 11.6, 4.4), (-13.4, 10.2, 3.6), (-15.6, 0.2, 3.2), (-4.4, 15.8, 3.6), (12.2, 3.6, 3.2), (12.2, -5.0, 2.8), (-11.2, -2.4, 2.8)].into_iter().enumerate() {
        o.extend(blades(cfg, up(x, y, 0.0), h, cfg.choose(8, 5), 10390 + i as u64));
    }
    for (x, y, lean, h) in [(-12.6, 5.6, v(-0.8, -0.6, 0.0), 6.4), (-10.4, 8.8, v(0.5, 0.6, 0.0), 7.6), (-14.4, 7.4, v(-0.9, 0.5, 0.0), 5.4), (-15.0, 1.8, v(-0.6, -0.6, 0.0), 4.6)] {
        o.extend(flower(cfg, up(x, y, 0.0), lean, h));
    }
    o.extend(sheaf(cfg, up(-14.2, -2.8, -0.2)));
    for (i, (x, y, r)) in [(-7.0, 14.2, 1.7), (13.0, 0.4, 1.3)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.2 * r, r, 0.9 * r), rot(0.0, 8.0, 40.0 * i as f64), 10400 + i as u64), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = chest(cfg);
    scene.extend(treasure(cfg));
    scene.extend(meadow(cfg));
    dragon(cfg, Color::Gold, 10380, &adult_pose().flat().look(-0.8, 12.0, -20.0, 27.0), Style::Earth, &scene, &[])
}
