//! Adult Silver Dragon (#1041), Huge, on the 50 mm base: `kits::great_dragon` with the silver dragon's head. It stands on a snowy pass, a
//! forefoot on the cairn that marks the way, and looks down at a climber's pack; prayer flags hang behind it.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::snow;
use crate::kits::folk::{boulder, curve, hoop};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::place::{frame, Local};
use crate::sdf::{add, rod, Cuboid, Ellipsoid, Op};
use crate::{Built, Cfg, Result};

/// Flat stones stacked up to the raised foot.
fn cairn() -> Vec<Op> {
    [
        ((-7.0, -7.2, 0.5), (2.5, 2.2, 1.5), 10.0),
        ((-3.9, -7.6, 0.5), (2.3, 2.3, 1.4), 48.0),
        ((-5.6, -9.9, 0.5), (2.6, 2.0, 1.4), -12.0),
        ((-6.5, -8.4, 2.4), (2.4, 2.4, 1.4), 24.0),
        ((-4.3, -8.6, 2.4), (2.3, 2.3, 1.4), -30.0),
        ((-5.4, -8.4, 4.3), (3.0, 2.7, 1.3), 6.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, ((x, y, z), (a, b, c), t))| add(boulder(up(x, y, z), v(a, b, c), rot(0.0, 0.0, t), 10411 + i as u64), 0.08))
    .collect()
}

/// Pack with a rolled blanket, an ice axe, a rope and a lantern.
fn gear(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.42);
    let l = Local::new(up(5.8, -13.8, 0.3), rot(-14.0, 0.0, 12.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 2.3], [2.0, 1.35, 2.4], 0.8), 0.05),
        add(l.ell([0.0, -0.3, 4.2], [2.05, 1.6, 0.9]), 0.15), // flap
        add(l.cuboid([0.0, -1.4, 1.5], [1.2, 0.7, 1.0], 0.35), 0.08), // pocket
        add(l.disc([-2.5, 0.2, 5.3], [2.5, 0.2, 5.3], 1.05, 1.05, 0.2), 0.08), // blanket
    ];
    for x in [-1.1, 1.1] {
        o.push(add(l.tube(&[[x, -1.4, 5.4], [x, -1.75, 4.0], [x, -1.5, 2.6]], &[r]), 0.06));
        o.push(add(hoop(l.p(x, 0.2, 5.3), l.dir(1.0, 0.0, 0.0), 1.05, 0.34), 0.05));
        o.push(add(l.cuboid([x, -1.65, 3.2], [0.5, 0.35, 0.45], 0.1), 0.05));
    }
    // axe, its spike in the snow
    let (a, b) = (up(1.2, -14.8, 0.0), up(0.2, -14.2, 8.0));
    o.push(add(rod(a, b, cfg.r_haft(0.45)), 0.1));
    let f = Local::new(b, frame(b - a, UP), 1.0);
    o.push(add(f.tube(&[[0.0, 2.6, -0.8], [0.0, 1.4, 0.1], [0.0, 0.0, 0.2]], &[cfg.r_feature(0.32), 0.46, 0.55]), 0.08));
    o.push(add(f.cuboid([0.0, -1.2, 0.1], [0.85, 1.0, cfg.pick(0.36, 0.45)], 0.12), 0.1));
    // rope in a coil
    for (k, (x, y)) in [(0.0, 0.0), (0.25, -0.15), (-0.1, 0.2)].into_iter().enumerate() {
        o.push(add(hoop(up(11.0 + x, -10.8 + y, 0.75 + 0.6 * k as f64), UP, 1.6, 0.42), 0.05));
    }
    // lantern
    let l = Local::new(up(-2.0, -15.4, 0.4), rot(0.0, 0.0, 20.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.6], 1.1, 1.0, 0.1), 0.05));
    o.push(add(l.disc([0.0, 0.0, 0.5], [0.0, 0.0, 2.6], 0.72, 0.72, 0.1), 0.05));
    o.push(add(l.disc([0.0, 0.0, 2.5], [0.0, 0.0, 3.4], 1.1, 0.45, 0.1), 0.05));
    for (x, y) in [(-0.7, -0.7), (0.7, -0.7), (-0.7, 0.7), (0.7, 0.7)] {
        o.push(add(l.cone([x, y, 0.4], [x, y, 2.7], 0.34, 0.34), 0.05));
    }
    o.push(add(hoop(l.p(0.0, 0.0, 3.9), l.dir(0.0, 1.0, 0.0), 0.62, 0.34), 0.06));
    o
}

/// Line of prayer flags between two poles.
fn flags(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.45);
    let (a, b) = (up(-15.0, 1.6, 0.0), up(-9.2, 14.0, 0.0));
    let mut o = Vec::new();
    for (p, h) in [(a, 10.6), (b, 11.6)] {
        o.push(add(rod(p - UP * 0.2, p + UP * h, 1.25 * r), 0.1));
        // stones hold the pole
        for (x, y) in [(0.9, 0.2), (-0.6, 0.8), (-0.3, -0.9)] {
            o.push(add(Ellipsoid(p + v(x, y, 0.5), v(0.9, 0.8, 0.7), rot(0.0, 0.0, 50.0 * x)), 0.08));
        }
    }
    let line = |t: f64| (a + UP * 10.2).lerp(b + UP * 11.2, t) - UP * (6.4 * t * (1.0 - t));
    let p: Vec<V3> = (0..=6).map(|i| line(i as f64 / 6.0)).collect();
    o.push(add(curve(&p, &[r]), 0.08));
    let along = (b - a).unit();
    let side = UP.cross(along);
    for i in 0..5 {
        let t = 0.13 + 0.185 * i as f64;
        // the wind lifts them all to one side
        let down = (-UP + side * (0.3 + 0.12 * (2.0 * i as f64).sin())).unit();
        let m = M3([along, down.cross(along), down]);
        let c = line(t) + down * 1.45;
        o.push(add(Cuboid(c, v(0.95, cfg.pick(0.34, 0.45), 1.5), 0.1, m), 0.08));
        o.push(add(Cuboid(c + down * 1.35, v(1.05, cfg.pick(0.42, 0.52), 0.28), 0.1, m), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = vec![snow(ADULT, 10418)];
    scene.extend(cairn());
    scene.extend(gear(cfg));
    scene.extend(flags(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [24.0, 16.0];
    pose.head.2 = 18.0;
    dragon(cfg, Color::Silver, 10417, &pose, Style::Rocky, &scene, &[])
}
