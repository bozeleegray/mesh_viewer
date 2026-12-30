//! Adult Copper Dragon (#1037), Huge, on the 50 mm base: `kits::great_dragon` with the copper dragon's head. It stands on a hilltop with
//! a forefoot on a carved block of stone; a jester has left lute and cap in front of it.
use crate::bases::Style;
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_peaks::coin;
use crate::kits::folk::{boulder, curve, hoop, Local};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, REST};
use crate::kits::legends::blades;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cuboid, Displace, Ellipsoid, Op};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// The block: weathered, level on top, a double spiral cut into its front and a single one into each side.
fn block(cfg: &Cfg) -> Vec<Op> {
    let half = v(3.7, 4.2, 0.5 * REST + 0.3);
    let l = Local(up(-5.5, -10.6, REST - half[2]), rot(0.0, 0.0, 8.0), 1.0);
    let worn = Noise3::new(1.4, 10371);
    let top = up(0.0, 0.0, REST)[2];
    // the top stays level under the foot
    let relief = move |p: V3| 0.22 * worn.at(p) * ((top - p[2]) / 1.2).clamp(0.0, 1.0);
    let mut o = vec![add(Displace(Cuboid(l.c, half, 0.55, l.r), relief, 0.3), 0.1)];
    let groove = cfg.pick(0.3, 0.42);
    // spiral on a face: its middle, the two directions of the face, the radius
    let mut spiral = |c: [f64; 3], along: [f64; 3], r: f64, turn: f64| {
        let pts: Vec<[f64; 3]> = linspace(0.0, 1.0, 26)
            .map(|t| {
                let (s, k) = (turn * TAU * 2.0 * t).sin_cos();
                let q = r * (0.12 + 0.88 * t);
                [c[0] + along[0] * q * k, c[1] + along[1] * q * k, c[2] + q * s]
            })
            .collect();
        o.push(sub(l.tube(&pts, &[groove]), 0.06));
    };
    spiral([-1.75, -half[1], 0.2], [1.0, 0.0, 0.0], 1.45, 1.0);
    spiral([1.75, -half[1], 0.2], [-1.0, 0.0, 0.0], 1.45, 1.0);
    for s in [-1.0, 1.0] {
        spiral([s * half[0], -0.4, 0.1], [0.0, 1.0, 0.0], 1.9, s);
    }
    o
}

/// Lute on its back; the neck points to the front left and comes down on the ground.
fn lute(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(3.0, -14.6, 1.1), rot(-8.0, 0.0, 0.0), 1.0);
    let l = Local(l.c, rot(0.0, 0.0, -110.0) * l.r, 1.0);
    let string = cfg.r_feature(0.2);
    let mut o = vec![
        add(l.ell([0.0, -0.4, 0.0], [1.95, 2.0, 1.25]), 0.0),
        add(l.ell([0.0, 0.9, 0.0], [1.35, 2.2, 1.05]), 0.5),
        // flat top with the sound hole
        sub(l.cuboid([0.0, 0.3, 1.55], [2.6, 3.2, 1.0], 0.02), 0.05),
        sub(l.ell([0.0, -0.1, 0.55], [0.7, 0.7, 0.45]), 0.06),
        add(l.cuboid([0.0, 4.3, 0.42], [0.5, 2.4, 0.42], 0.2), 0.12),
        // peg box, bent back
        add(l.cuboid_r([0.0, 7.0, 0.0], [0.55, 0.95, 0.42], 0.2, rot(-38.0, 0.0, 0.0)), 0.15),
        add(l.cone([-0.85, -1.5, 0.62], [0.85, -1.5, 0.62], 0.28, 0.28), 0.06),
    ];
    for x in [-0.32, 0.32] {
        o.push(add(l.cone([1.4 * x, -1.5, 0.75], [x, 6.4, 0.86], string, string), 0.05));
    }
    for (x, y) in [(-1.0, 6.7), (1.0, 6.7), (-1.0, 7.4), (1.0, 7.4)] {
        o.push(add(l.cone([0.0, y, 0.0], [x, y, 0.0], cfg.r_feature(0.28), cfg.r_feature(0.32)), 0.08));
    }
    o
}

/// Jester's cap, flung on the ground: a rolled brim and three limp points with bells.
fn cap(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(-12.6, -11.0, 0.35), rot(-10.0, 0.0, 0.0), 0.9);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.5], [1.7, 1.6, 1.8]), 0.1),
        add(hoop(l.p(0.0, 0.0, 0.3), l.dir(0.0, 0.0, 1.0), 1.6, 0.42), 0.12),
    ];
    for deg in [5.0f64, -90.0, -175.0] {
        let (s, c) = deg.to_radians().sin_cos();
        let q = |r: f64, z: f64| [r * s, -r * c, z];
        o.push(add(l.tube(&[q(0.3, 1.5), q(1.3, 2.7), q(2.5, 2.3), q(3.0, 0.9)], &[1.0, 0.85, 0.6, cfg.r_haft(0.42)]), 0.3));
        o.push(add(l.sphere(q(3.05, 0.55), 0.62), 0.08));
        // slot of the bell
        o.push(sub(l.cone(q(3.7, 0.2), q(3.7, 0.9), 0.14, 0.14), 0.04));
    }
    o
}

/// Coins thrown to the jester, between the cap and the block.
fn pay(cfg: &Cfg) -> Vec<Op> {
    [(-10.2, -15.6, 0.1), (-8.4, -17.0, -0.15), (-6.6, -16.4, 0.2), (-5.0, -17.8, -0.1), (-3.4, -16.6, 0.12)]
        .into_iter()
        .flat_map(|(x, y, tilt)| coin(cfg, up(x, y, 0.3), v(tilt, -0.5 * tilt, 1.0), 0.85))
        .collect()
}

/// Hilltop: a cairn, boulders with threads of copper in them, tufts of grass.
fn hill(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (dx, dy, z, r, rz)) in [(0.0, 0.0, 0.9, 2.7, 1.5), (0.3, -0.2, 2.8, 2.1, 1.25), (-0.2, 0.2, 4.5, 1.6, 1.1), (0.1, 0.0, 5.9, 1.0, 0.8)].into_iter().enumerate() {
        o.push(add(boulder(up(-12.6 + dx, 7.4 + dy, z), v(r, 0.9 * r, rz), rot(0.0, 0.0, 50.0 * i as f64), 10372 + i as u64), 0.08));
    }
    for (i, (x, y, r)) in [(-13.6, -2.6, 1.9), (-8.2, 13.4, 2.0), (0.8, -17.6, 1.2), (12.8, 2.0, 1.5)].into_iter().enumerate() {
        let (c, m) = (up(x, y, 0.5), rot(0.0, 10.0, 63.0 * i as f64));
        o.push(add(boulder(c, v(1.2 * r, r, 0.95 * r), m, 10380 + i as u64), 0.1));
        let q = |a: f64, b: f64, z: f64| c + m * v(a * r, b * r, z * r);
        o.push(add(curve(&[q(-0.95, -0.3, 0.2), q(-0.3, -0.35, 0.78), q(0.35, 0.05, 0.85), q(0.9, 0.3, 0.3)], &[0.3, 0.38, 0.3, 0.36]), 0.1));
    }
    for (i, (x, y, h)) in [(-15.6, 2.4, 3.6), (-9.2, 10.4, 4.2), (-15.0, 11.0, 3.4), (-11.4, -5.6, 2.8), (3.0, -10.4, 2.6), (12.0, 5.2, 3.0), (-3.6, 16.6, 3.2)].into_iter().enumerate() {
        o.extend(blades(cfg, up(x, y, 0.0), h, cfg.choose(7, 5), 10390 + i as u64));
    }
    o.push(add(Ellipsoid(up(-12.4, 7.6, 0.0), v(3.6, 3.2, 0.7), M3::ID), 0.3));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = block(cfg);
    scene.extend(lute(cfg));
    scene.extend(cap(cfg));
    scene.extend(pay(cfg));
    scene.extend(hill(cfg));
    dragon(cfg, Color::Copper, 10370, &adult_pose().flat().look(1.2, 14.0, 16.0, 22.0), Style::Rocky, &scene, &[])
}
