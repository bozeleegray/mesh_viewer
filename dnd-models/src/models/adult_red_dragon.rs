//! Adult Red Dragon (#1040), Huge, on the 50 mm base: `kits::great_dragon` with the red dragon's head. It stands in a castle it has
//! burned down, a forefoot on the parapet, the treasure before it, the beams of the roof still on fire behind it.
use crate::bases::Style;
use crate::geom::{rot, v, UP, V3};
use crate::kits::bones::{plain_skull, sword};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{coins, crown, goblet, shield};
use crate::kits::folk::tongue;
use crate::kits::great_dragon::{adult_pose, build as dragon, up};
use crate::kits::place::{frame, Local};
use crate::sdf::{add, sub, Cuboid, Func, Op};
use crate::{Built, Cfg, Result};

/// Piece of the parapet: a merlon under the raised foot, the wall broken off beside it, an arrow slit in front.
fn parapet() -> Vec<Op> {
    let half = v(4.0, 2.6, 0.0);
    let f = move |p: V3| {
        let q = p - up(-5.6, -8.1, 0.0);
        let (x, y) = (q[0].abs() - half[0], q[1].abs() - half[1]);
        // courses, their joints set off, on whichever face is nearer
        let course = (q[2] / 1.42).floor();
        let u = if x > y { q[1] } else { q[0] } / 2.1 + 0.5 * course.rem_euclid(2.0) + 0.25;
        let (a, b) = (u - u.floor(), q[2] / 1.42 - course);
        let joint = (2.1 * a.min(1.0 - a)).min(1.42 * b.min(1.0 - b));
        let stone = 0.12 * (12.9 * u.floor() + 7.7 * course).sin();
        let side = x.max(y) - stone + 0.32 * (1.0 - (joint / 0.3).min(1.0)).powi(2);
        // the foot needs a level top; on the outer side the stones are gone, course by course
        let top = if q[0] > -2.2 { 5.6 } else if q[0] > -3.1 { 4.26 } else { 2.84 };
        (0.85 * side).max(q[2] - top)
    };
    let slit = |z: f64, x: f64, h: f64| sub(Cuboid(up(-5.0, -10.8, z), v(x, 0.9, h), 0.06, rot(0.0, 0.0, 0.0)), 0.04);
    vec![add(Func(f, up(-9.9, -11.0, -0.5), up(-1.3, -5.2, 5.7)), 0.0), slit(2.2, 0.3, 1.25), slit(2.3, 0.85, 0.3)]
}

/// Charred beams, one over the other, with flames.
fn fire(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (a, b)) in [
        (up(-15.0, 2.8, 0.7), up(-9.6, 12.4, 1.0)),
        (up(-15.6, 7.8, 0.7), up(-8.6, 5.4, 3.0)),
        (up(-12.6, 11.4, 0.6), up(-12.4, 0.6, 3.4)),
    ]
    .into_iter()
    .enumerate()
    {
        let m = frame(b - a, UP);
        let l = Local::new(a.lerp(b, 0.5), m * rot(0.0, 0.0, 14.0 * i as f64), 1.0);
        let h = 0.5 * (b - a).len();
        o.push(add(l.cuboid([0.0, 0.0, 0.0], [0.85, 0.85, h], 0.2), 0.06));
        // the wood has burned into scales
        for k in 0..(h / 0.8) as usize {
            let z = -h + 1.0 + 1.6 * k as f64;
            for s in [-1.0, 1.0] {
                o.push(sub(l.cone([-1.0, 0.92 * s, z], [1.0, 0.92 * s, z + 0.3], 0.2, 0.2), 0.05));
                o.push(sub(l.cone([0.92 * s, -1.0, z + 0.6], [0.92 * s, 1.0, z + 0.4], 0.2, 0.2), 0.05));
            }
        }
    }
    for (x, y, z, h, r) in [(-12.6, 6.8, 2.4, 6.2, 1.15), (-13.8, 5.2, 1.4, 4.6, 0.9), (-11.2, 9.0, 1.4, 5.0, 0.95), (-10.6, 6.2, 2.4, 3.8, 0.8), (-12.5, 3.4, 2.6, 3.4, 0.75)] {
        o.push(tongue(cfg, up(x, y, z), v(0.5, 0.35, 0.0), h, r));
    }
    o
}

fn treasure(cfg: &Cfg) -> Vec<Op> {
    let mut o = coins(up(5.8, -14.0, 0.1), v(5.0, 3.0, 2.0), 90, 10401);
    o.extend(goblet(&Local::new(up(3.0, -14.8, 1.2), rot(18.0, -14.0, 0.0), 0.95)));
    o.extend(crown(cfg, &Local::new(up(6.0, -15.2, 1.9), rot(24.0, 8.0, 0.0), 1.0), 1.5));
    o.extend(sword(cfg, up(8.2, -13.0, 0.8), v(0.22, -0.1, 1.0), 5.4, 24.0));
    o.extend(shield(&Local::new(up(-11.6, -7.6, 1.7), frame(v(-0.72, -0.3, 0.6), UP), 1.0), 2.4));
    for (x, y, s, t) in [(-8.4, -13.4, 0.62, -22.0), (-5.6, -14.6, 0.6, 12.0), (-13.4, -2.4, 0.58, -85.0)] {
        o.extend(plain_skull(cfg, up(x, y, 1.0), rot(-12.0, 8.0, t), s, None));
    }
    // blocks from the wall
    for (i, (x, y)) in [(-2.4, -13.0), (-10.8, -11.6), (0.0, -16.6)].into_iter().enumerate() {
        o.push(add(Cuboid(up(x, y, 0.5), v(1.0, 0.8, 0.75), 0.15, rot(12.0, 9.0, 37.0 * i as f64)), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = parapet();
    scene.extend(fire(cfg));
    scene.extend(treasure(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [10.0, -14.0];
    pose.head.2 = 36.0;
    dragon(cfg, Color::Red, 10402, &pose, Style::Flagstone, &scene, &[])
}
