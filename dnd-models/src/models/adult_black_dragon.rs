//! Adult Black Dragon (#1033), Huge, on the 50 mm base: `kits::great_dragon` with the black dragon's head. It stands in its swamp with
//! a forefoot on the fallen head of a stone king, which its acid has begun to melt.
use crate::bases::Style;
use crate::geom::{linspace, rot, v, M3, UP};
use crate::kits::bones::plain_skull;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{curve, face, hoop, Local, Mouth};
use crate::kits::great_dragon::{adult_pose, build as dragon, up};
use crate::kits::place::Disc;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// The stone head lies on its back, looking up and forward.
fn king(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(-5.4, -10.4, 2.6), rot(-38.0, 0.0, -8.0), 1.42);
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, 0.0), (0.4, 0.5), 0.0);
    // crown with blunt points; the claws lie on its front
    o.push(add(l.ell([0.0, 0.2, 1.25], [2.05, 2.25, 0.7]), 0.05));
    for z in [0.75, 1.75] {
        o.push(add(hoop(l.p(0.0, 0.2, z), l.dir(0.0, 0.0, 1.0), 2.05 * 1.42, 0.36), 0.08));
    }
    for i in 0..9 {
        let (s, c) = (TAU * i as f64 / 9.0).sin_cos();
        o.push(add(l.cone([2.0 * s, 0.2 - 2.15 * c, 1.6], [2.2 * s, 0.2 - 2.35 * c, 2.5], 0.36, 0.3), 0.08));
    }
    // beard in stone curls
    for x in linspace(-1.1, 1.1, 5) {
        o.push(add(l.tube(&[[x, -1.7, -1.7], [1.15 * x, -1.75, -2.6], [0.9 * x, -1.2, -3.4]], &[0.36, 0.4, 0.32]), 0.12));
    }
    // acid: the left cheek and brow have run
    o.push(sub(l.ell([1.7, -1.9, 0.5], [0.85, 0.8, 1.0]), 0.35));
    o.push(sub(l.ell([1.75, -1.6, -0.8], [0.5, 0.6, 0.8]), 0.3));
    for (x, z, e) in [(1.2, 1.0, -1.6), (1.65, 0.7, -2.3), (2.0, 0.3, -1.2)] {
        o.push(add(l.tube(&[[x, -1.65, z], [x + 0.1, -1.6, 0.5 * (z + e)], [x + 0.15, -1.25, e]], &[0.26, 0.24, 0.42]), 0.15));
    }
    o
}

/// Drowned ruin: a fallen drum of a column, bulrushes, skulls, a helmet and stepping ripples.
fn swamp(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // drum, half sunk, fluted
    let (a, b) = (up(5.0, -15.6, 1.5), up(10.8, -13.4, 1.9));
    o.push(add(Disc { a, b, ra: 2.5, rb: 2.4, ease: 0.2 }, 0.05));
    let d = (b - a).unit();
    let side = d.cross(UP).unit();
    for i in 0..12 {
        let (s, c) = (TAU * i as f64 / 12.0).sin_cos();
        let q = (side * c + d.cross(side) * s) * 2.62;
        o.push(sub(Cone(a + q + d * 0.5, b + q - d * 0.5, 0.42, 0.42), 0.08));
    }
    // bulrushes behind it
    let r = |x: f64| cfg.r_haft(x);
    for (i, (x, y, z)) in [(-12.0, 10.6, 13.0), (-13.6, 8.4, 10.6), (-10.4, 12.8, 11.4), (-14.8, 5.8, 8.6), (-8.0, 14.4, 9.4)].into_iter().enumerate() {
        let lean = v(-0.5 + 0.35 * i as f64, 0.3, 0.0);
        let (root, tip) = (up(x, y, -0.2), up(x, y, z) + lean);
        o.push(add(curve(&[root, root.lerp(tip, 0.5) - lean * 0.3, tip], &[r(0.5), r(0.45), r(0.42)]), 0.1));
        let n = (tip - root).unit();
        o.push(add(Cone(tip - n * 3.2, tip - n * 1.0, 0.75, 0.75), 0.08));
        for s in [-1.0, 1.0] {
            let out = v(s * 1.7, -0.9 * s, 0.0);
            o.push(add(curve(&[root, root + out * 0.35 + UP * (0.35 * z), root + out + UP * (0.62 * z)], &[0.6, 0.5, r(0.36)]), 0.12));
        }
    }
    for (x, y, s, t) in [(-1.6, -15.6, 0.62, 20.0), (-11.6, -8.0, 0.62, -50.0), (-13.4, -3.6, 0.58, -100.0)] {
        o.extend(plain_skull(cfg, up(x, y, 0.9), rot(-12.0, 8.0, t), s, None));
    }
    // a great helm with nothing left in it
    let l = Local(up(1.6, -12.6, 1.0), rot(-24.0, 12.0, 24.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -1.2], [0.0, 0.0, 1.5], 1.5, 1.35, 0.2), 0.05));
    o.push(add(l.cone([0.0, -1.42, -1.2], [0.0, -1.32, 1.4], 0.32, 0.32), 0.05));
    for s in [-1.0, 1.0] {
        o.push(sub(l.cuboid([s * 0.72, -1.4, 0.5], [0.5, 0.5, 0.16], 0.04), 0.03));
    }
    // rings on the water where drops have fallen
    for (x, y, r1) in [(-1.8, -11.8, 1.5), (11.6, -6.4, 1.6), (-12.6, 1.2, 1.7)] {
        o.push(add(Ellipsoid(up(x, y, -0.1), v(r1 + 0.6, r1 + 0.6, 0.35), M3::ID), 0.1));
        for k in [0.45, 1.0] {
            o.push(add(hoop(up(x, y, 0.2), UP, r1 * k, 0.3), 0.15));
        }
        o.push(add(Sphere(up(x, y, 0.3), 0.36), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = king(cfg);
    scene.extend(swamp(cfg));
    dragon(cfg, Color::Black, 10331, &adult_pose(), Style::Earth, &scene, &[])
}
