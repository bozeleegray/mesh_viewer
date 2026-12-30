//! Ancient Gold Dragon (#1038), Gargantuan, on the 50 mm base: `kits::great_dragon` with the gold dragon's head. It sits on a round temple of
//! engaged columns, its tail wound round it, over a niche with a burning lamp, between a fire bowl and its hoard.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::sword;
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_peaks::goblet;
use crate::kits::folk::{boulder, tongue, Local};
use crate::kits::great_dragon::{ancient_pose, build as dragon, crown, hoard, up, TOWER};
use crate::kits::legends::blades;
use crate::sdf::{add, sub, Func, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// Radius of the wall between the columns.
const CELLA: f64 = 6.05;

/// The temple in the place of the tower: a stepped foot, twelve columns let into a round wall, a molded top. A gap between two
/// columns is at the front.
fn temple() -> Vec<Op> {
    let [r0, top] = TOWER;
    let zero = up(0.0, 0.0, 0.0)[2];
    let shape = move |p: V3| {
        let (r, z) = (p[0].hypot(p[1]), p[2] - zero);
        // columns at 15, 45, ... degrees from the front
        let step = TAU / 12.0;
        let a = p[0].atan2(-p[1]) / step;
        let da = (a - a.floor() - 0.5) * step;
        let (x, y) = (r * da.cos() - (r0 - 0.2), r * da.sin());
        // the shaft tapers and swells to a base and a capital
        let end = (z - 1.3).min(9.6 - z);
        let shaft = 0.86 - 0.012 * z + 0.24 * (1.0 - (end / 0.9).clamp(0.0, 1.0)).powi(2);
        let flute = 0.07 * (8.0 * y.atan2(x)).cos();
        let column = x.hypot(y) - shaft - flute;
        let ring = |r1: f64, z0: f64, z1: f64| (r - r1).max(z0 - z).max(z - z1);
        let d = (r - CELLA).min(column).min(ring(r0 + 1.3, -1.0, 0.65)).min(ring(r0 + 0.85, -1.0, 1.3));
        let d = d.min(ring(r0 + 0.45, 9.6, 10.3)).min(ring(r0 + 0.1, 9.6, 11.1)).min(ring(r0 + 0.4, 11.0, 12.0));
        (0.85 * d).max(z - top)
    };
    let e = r0 + 1.9;
    vec![add(Func(shape, up(-e, -e, -0.6), up(e, e, top + 0.2)), 0.0)]
}

/// Niche at the front with a lamp in it and steps that lead up to it. The tail passes over it at 5.5.
fn niche(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(0.0, -CELLA, 0.0), M3::ID, 1.0);
    let mut o = vec![
        sub(l.cuboid([0.0, 0.0, 2.9], [0.78, 1.1, 1.55], 0.1), 0.04),
        sub(l.cone([0.0, -0.6, 4.4], [0.0, 1.1, 4.4], 0.78, 0.78), 0.04),
        // lamp
        add(l.disc([0.0, 0.1, 1.2], [0.0, 0.1, 1.75], 0.6, 0.45, 0.1), 0.05),
        add(l.ell([0.0, 0.1, 2.1], [0.68, 0.68, 0.42]), 0.08),
        tongue(cfg, l.p(0.0, 0.1, 2.3), v(0.1, 0.0, 0.0), 1.9, 0.36),
    ];
    for (i, y) in [-1.8, -2.8, -3.8].into_iter().enumerate() {
        let z = 0.98 - 0.36 * i as f64;
        o.push(add(l.cuboid([0.0, y, 0.5 * z - 0.2], [2.2 + 0.3 * i as f64, 0.75, 0.5 * z + 0.2], 0.1), 0.03));
    }
    o
}

/// Fire bowl on three legs.
fn fire_bowl(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(7.8, -11.4, 0.0), M3::ID, 1.0);
    let mut o = Vec::new();
    for i in 0..3 {
        let (s, c) = (TAU * i as f64 / 3.0).sin_cos();
        let r = cfg.r_haft(0.42);
        o.push(add(l.tube(&[[1.9 * s, -1.9 * c, 0.2], [1.1 * s, -1.1 * c, 1.9], [1.7 * s, -1.7 * c, 3.6]], &[r]), 0.1));
        o.push(add(l.sphere([1.95 * s, -1.95 * c, 0.3], 0.62), 0.1));
    }
    o.push(add(l.disc([0.0, 0.0, 2.6], [0.0, 0.0, 4.3], 1.2, 2.4, 0.2), 0.1));
    o.push(add(crate::kits::folk::hoop(l.p(0.0, 0.0, 4.25), UP, 2.4, 0.36), 0.05));
    // embers and flames
    for (i, (x, y)) in [(-1.0, -0.6), (0.9, -0.9), (0.2, 1.0), (-0.9, 0.8), (1.2, 0.5), (0.0, -0.1)].into_iter().enumerate() {
        o.push(add(boulder(l.p(x, y, 4.4), V3::splat(0.75), rot(0.0, 20.0, 60.0 * i as f64), 10485 + i as u64), 0.05));
    }
    for (x, y, h, lean) in [(0.0, 0.0, 5.2, 0.7), (-0.9, -0.5, 3.4, -0.5), (0.9, -0.4, 3.8, 0.6), (0.3, 0.9, 3.6, -0.4), (-0.6, 0.6, 3.0, -0.7)] {
        o.push(tongue(cfg, l.p(x, y, 4.4), v(lean, 0.25 * lean, 0.0), h, 0.75));
    }
    o
}

/// Round the foot: the hoard with sword, crown and a vase, a fallen piece of the cornice, grass.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = hoard(cfg, up(-7.8, -10.4, -0.2), v(4.1, 3.6, 2.6), cfg.choose(76, 46), 10481);
    o.extend(hoard(cfg, up(-13.0, -4.6, -0.2), v(2.8, 3.4, 1.6), cfg.choose(38, 24), 10482));
    o.extend(sword(cfg, up(-8.6, -10.2, 1.0), v(-0.22, 0.1, 1.0), 6.2, 20.0));
    o.extend(crown(cfg, &Local(up(-6.4, -11.8, 1.7), rot(16.0, 12.0, 0.0), 1.0), 1.4));
    // pearls among the coins, given as shares of the half axes of the heap
    for (x, y, r) in [(-0.62, -0.42, 0.62), (-0.3, -0.72, 0.7), (0.12, -0.86, 0.55), (-0.8, 0.1, 0.6), (0.72, -0.1, 0.65), (0.2, 0.3, 0.6)] {
        let z = (1.0 - x * x - y * y as f64).sqrt();
        o.push(add(Sphere(up(-7.8 + 4.1 * x, -10.4 + 3.6 * y, -0.2 + 2.6 * z), r), 0.04));
    }
    o.extend(goblet(cfg, &Local(up(-13.0, -5.0, 1.2), rot(8.0, -14.0, 0.0), 0.95)));
    // vase on its side, coins run out of it
    let l = Local(up(-13.4, 1.6, 1.4), rot(82.0, 0.0, -20.0), 1.0);
    for (z, r) in [(-1.6, 1.0), (-0.4, 1.6), (0.8, 1.55), (1.8, 0.95)] {
        o.push(add(l.sphere([0.0, 0.0, z], r), 0.6));
    }
    o.push(add(l.disc([0.0, 0.0, 2.3], [0.0, 0.0, 3.0], 0.95, 1.25, 0.15), 0.12));
    o.push(sub(l.cone([0.0, 0.0, 2.4], [0.0, 0.0, 3.4], 0.5, 0.75), 0.06));
    // piece of the cornice
    let l = Local(up(-9.8, 8.8, 0.9), rot(12.0, 8.0, 40.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [2.6, 1.5, 0.9], 0.15), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 1.1], [2.9, 1.8, 0.4], 0.12), 0.04));
    for x in [-1.8, -0.6, 0.6, 1.8] {
        o.push(add(l.cuboid([x, -1.55, 0.45], [0.35, 0.3, 0.35], 0.08), 0.03));
    }
    for (i, (x, y, h)) in [(-13.6, 6.4, 3.0), (-7.0, 12.4, 3.2), (12.6, -8.0, 2.6), (3.6, -14.4, 2.2)].into_iter().enumerate() {
        o.extend(blades(cfg, up(x, y, 0.0), h, cfg.choose(7, 5), 10495 + i as u64));
    }
    // a jewel on top of the hoard
    o.push(add(Sphere(up(-8.0, -9.0, 2.2), 0.85), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = temple();
    scene.extend(niche(cfg));
    scene.extend(fire_bowl(cfg));
    scene.extend(ground(cfg));
    let mut pose = ancient_pose().look(0.8, 16.0, 14.0, 28.0);
    pose.holes.clear();
    dragon(cfg, Color::Gold, 10480, &pose, Style::Flagstone, &scene, &[])
}
