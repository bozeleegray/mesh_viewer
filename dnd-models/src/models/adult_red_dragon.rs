//! Adult Red Dragon (#1040), Huge, on the 50 mm base: `kits::great_dragon` with the red dragon's head. It stands in the courtyard of
//! a castle it has taken: a forefoot on a fallen merlon, roof beams still burning behind it, the plunder already in a heap.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_peaks::{burnt_beam, coin, crown, fire, goblet, hoard, masonry, round_shield};
use crate::kits::great_dragon::{adult_pose, build as dragon, up};
use crate::kits::grick::{helm_ops, sword_ops};
use crate::kits::place::{Disc, Local};
use crate::sdf::{add, sub, Cone, Cuboid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// The merlon under the raised foot, with its arrow slit, and blocks of the wall it broke from.
fn wall() -> Vec<Op> {
    let mut o = vec![masonry(-5.4, -8.1, [2.9, 2.7], 5.6)];
    // arrow slit with a round foot, in the front
    o.push(sub(Cuboid(up(-5.4, -10.8, 3.0), v(0.32, 0.9, 1.5), 0.05, M3::ID), 0.04));
    o.push(sub(Sphere(up(-5.4, -10.8, 1.5), 0.62), 0.04));
    for (x, y, z, e, r) in [
        (-10.6, -10.4, 0.7, v(1.5, 1.05, 0.95), rot(8.0, 0.0, 34.0)),
        (-1.6, -11.6, 0.6, v(1.25, 0.95, 0.85), rot(0.0, 11.0, -22.0)),
        (-9.6, -4.2, 0.6, v(1.3, 1.0, 0.9), rot(-9.0, 6.0, 71.0)),
        (-7.6, -14.4, 0.5, v(1.1, 0.85, 0.8), rot(0.0, -12.0, 12.0)),
        (10.8, -8.4, 0.5, v(1.1, 0.9, 0.8), rot(10.0, 0.0, 50.0)),
    ] {
        o.push(add(Cuboid(up(x, y, z), e, 0.14, r), 0.05));
    }
    o
}

/// Beams of a fallen roof on the dragon's right, on fire.
fn embers(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        burnt_beam(up(-17.2, -1.6, 0.8), up(-9.4, 10.6, 3.4), 0.95),
        burnt_beam(up(-10.2, 1.8, 0.7), up(-16.4, 8.4, 5.6), 0.85),
        burnt_beam(up(-15.6, 11.2, 0.6), up(-7.0, 14.4, 1.0), 0.8),
    ];
    for (x, y, z, h) in [(-13.4, 5.4, 1.2, 8.8), (-15.8, 1.2, 1.0, 5.0), (-11.2, 12.0, 1.0, 5.6)] {
        o.extend(fire(cfg, up(x, y, z), v(-0.5, 0.9, 0.0), h));
        // ash and glowing wood round the foot of the flames
        o.push(add(Disc { a: up(x, y, -0.3), b: up(x, y, z), ra: 2.3, rb: 1.2, ease: 0.3 }, 0.4));
    }
    o
}

/// What was in the treasury, and what its guards have left.
fn plunder(cfg: &Cfg) -> Vec<Op> {
    let mut o = hoard(cfg, 5.4, -14.0, [4.9, 2.9, 2.2], 46, 10401);
    o.extend(crown(cfg, &Local::new(up(5.0, -14.0, 2.0), rot(16.0, -10.0, 20.0), 0.95)));
    o.extend(goblet(cfg, &Local::new(up(8.4, -13.4, 1.5), rot(24.0, 38.0, 0.0), 0.86)));
    // a guard's sword stands in the heap
    let (tip, hilt) = (up(2.6, -13.4, 0.6), up(2.2, -14.6, 8.6));
    o.extend(sword_ops(cfg, hilt, tip));
    for (x, y) in [(-0.9, -15.2), (0.2, -17.0), (11.2, -12.2), (10.4, -14.8), (4.4, -18.0), (-2.8, -17.2)] {
        o.extend(coin(cfg, up(x, y, 0.55), UP + v(0.08 * x.sin(), 0.08 * y.cos(), 0.0), 0.85));
    }
    o.extend(helm_ops(cfg, up(-4.6, -16.6, 1.3), 28.0, -14.0, 24.0));
    o.extend(round_shield(cfg, up(-11.8, -13.2, 1.0), v(-0.3, -0.45, 0.85), 2.4));
    // what is left of the guard, beside his spear
    o.extend(plain_skull(cfg, up(-13.8, -3.0, 1.0), rot(-12.0, 8.0, -85.0), 0.58, None));
    // spear of a guard, broken
    let r = cfg.r_haft(0.42);
    let (a, b): (V3, V3) = (up(-15.4, -8.8, 0.7), up(-12.0, -5.2, 0.7));
    o.push(add(Cone(a, b, r, r), 0.05));
    o.push(add(Cone(b, b + (b - a).unit() * 2.0, 0.75, cfg.tip(0.16)), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = wall();
    scene.extend(embers(cfg));
    scene.extend(plunder(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [10.0, 14.0];
    pose.head.2 = 36.0;
    dragon(cfg, Color::Red, 10400, &pose, Style::Flagstone, &scene, &[])
}
