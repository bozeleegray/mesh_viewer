//! Adult Silver Dragon (#1041), Huge, on the 50 mm base: `kits::great_dragon` with the silver dragon's head. It stands in the snow of a
//! mountain pass with a forefoot on the wayside shrine it keeps, and looks down at the traveler who has set down pack and lantern.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::cup;
use crate::kits::dragon_peaks::{fir, footprints, snow};
use crate::kits::folk::{boulder, curve, hoop};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::litter::lantern;
use crate::kits::place::{frame, Disc, Local};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Stone shrine with a niche in front, a bell hanging in it and two candles on the step.
fn shrine(cfg: &Cfg) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| up(-5.4 + x, -8.1 + y, z);
    let mut o = vec![
        add(Cuboid(at(0.0, -0.2, 0.3), v(3.5, 3.5, 0.9), 0.12, M3::ID), 0.05),
        add(Cuboid(at(0.0, 0.0, 2.6), v(2.5, 2.4, 2.2), 0.1, M3::ID), 0.05),
        // cornice, level under the foot
        add(Cuboid(at(0.0, 0.0, 5.0), v(2.95, 2.8, 0.6), 0.12, M3::ID), 0.05),
        // niche with a round head
        sub(Cuboid(at(0.0, -2.4, 2.2), v(1.45, 1.5, 1.0), 0.08, M3::ID), 0.04),
        sub(Disc { a: at(0.0, -4.0, 3.0), b: at(0.0, -0.9, 3.0), ra: 1.45, rb: 1.45, ease: 0.08 }, 0.04),
        // bell on the back wall of the niche
        add(Disc { a: at(0.0, -1.7, 1.8), b: at(0.0, -1.7, 3.1), ra: 0.98, rb: 0.6, ease: 0.1 }, 0.05),
        add(hoop(at(0.0, -1.7, 1.85), UP, 0.95, 0.22), 0.04),
        add(rod(at(0.0, -1.7, 3.0), at(0.0, -1.7, 4.6), cfg.r_haft(0.4)), 0.06),
        add(Sphere(at(0.0, -1.7, 1.55), 0.42), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // pillars beside the niche, candles before them
        o.push(add(rod(at(2.0 * s, -2.4, 1.2), at(2.0 * s, -2.4, 4.5), 0.42), 0.05));
        let c = at(2.3 * s, -3.1, 1.1);
        let h = 1.5 + 0.35 * s;
        o.push(add(rod(c, c + UP * h, cfg.r_haft(0.42)), 0.08));
        o.push(add(Cone(c + UP * (h + 0.3), c + UP * (h + 1.1), 0.36, cfg.tip(0.12)), 0.05));
    }
    // snow on the cornice, off the toes
    for (x, y, a, b) in [(1.9, 1.5, 1.2, 1.3), (-1.9, 1.6, 1.1, 1.2), (0.2, 2.1, 1.7, 0.8)] {
        o.push(add(Ellipsoid(at(x, y, 5.6), v(a, b, 0.42), M3::ID), 0.12));
    }
    o
}

/// The traveler's things in the snow: pack with a bedroll, lantern, cup, staff, and the footprints that lead to them.
fn traveler(cfg: &Cfg) -> Vec<Op> {
    let mut o = footprints(&[[-4.8, -18.6], [-2.6, -15.4], [0.4, -13.4]], 1.9);
    let l = Local::new(up(4.4, -13.2, 0.7), rot(-14.0, 0.0, 24.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 1.6], [1.7, 1.15, 1.9], 0.6), 0.08));
    // flap, buckle, side pockets, bedroll with two straps
    o.push(add(l.cuboid_r([0.0, -0.75, 2.7], [1.55, 0.72, 0.85], 0.35, rot(-12.0, 0.0, 0.0)), 0.06));
    o.push(add(l.cuboid([0.0, -1.5, 1.85], [0.36, 0.3, 0.45], 0.08), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([1.75 * s, 0.0, 1.05], [0.6, 0.8, 0.9], 0.3), 0.08));
        o.push(add(hoop(l.p(0.95 * s, 0.1, 4.15), l.dir(1.0, 0.0, 0.0), 0.88, 0.26), 0.05));
    }
    o.push(add(l.disc([-2.3, 0.1, 4.15], [2.3, 0.1, 4.15], 0.85, 0.85, 0.12), 0.06));
    for s in [-1.0, 1.0] {
        let e = l.p(2.3 * s, 0.1, 4.15);
        o.push(sub(hoop(e, l.dir(1.0, 0.0, 0.0), 0.42, 0.13), 0.03));
    }
    o.extend(lantern(cfg, up(8.4, -14.2, 1.5), 34.0));
    o.extend(cup(&Local::new(up(8.8, -11.6, 0.7), M3::ID, 1.0)));
    let r = cfg.r_haft(0.42);
    o.push(add(curve(&[up(9.4, -16.6, 0.9), up(5.6, -16.9, 1.0), up(2.6, -17.8, 0.9)], &[r + 0.12, r]), 0.08));
    o
}

/// Ice axe standing in the snow by its spike, beside the end of the footprints.
fn ice_axe(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (up(1.2, -14.8, 0.0), up(0.2, -14.2, 8.0));
    let f = Local::new(b, frame(b - a, UP), 1.0);
    vec![
        add(rod(a, b, cfg.r_haft(0.45)), 0.1),
        add(f.tube(&[[0.0, 2.6, -0.8], [0.0, 1.4, 0.1], [0.0, 0.0, 0.2]], &[cfg.r_feature(0.32), 0.46, 0.55]), 0.08),
        add(f.cuboid([0.0, -1.2, 0.1], [0.85, 1.0, cfg.pick(0.36, 0.45)], 0.12), 0.1),
    ]
}

fn pass(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![snow(ADULT, 10421)];
    for (i, (x, y, h)) in [(-13.4, 7.2, 12.4), (-15.8, 1.6, 8.6), (-9.4, 13.8, 9.4)].into_iter().enumerate() {
        o.extend(fir(cfg, up(x, y, 0.2), h, v(-0.5, 0.5, 0.0), true, 10422 + i as u64));
    }
    // rocks with caps of snow
    for (i, (x, y, r)) in [(-12.6, -3.6, 1.7), (-14.2, -7.4, 1.2), (-10.8, -13.2, 1.5), (11.4, -10.6, 1.2)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.25 * r, r, r), rot(0.0, 0.0, 38.0 * i as f64), 10426 + i as u64), 0.1));
        o.push(add(Ellipsoid(up(x, y, 0.4 + 0.95 * r), v(0.95 * r, 0.76 * r, 0.42), rot(0.0, 0.0, 38.0 * i as f64)), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = pass(cfg);
    scene.extend(shrine(cfg));
    scene.extend(traveler(cfg));
    scene.extend(ice_axe(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [30.0, 16.0];
    pose.head.2 = 14.0;
    dragon(cfg, Color::Silver, 10420, &pose, Style::Rocky, &scene, &[])
}
