//! Ancient Red Dragon (#1040), Gargantuan, on the 50 mm base: `kits::great_dragon` with the red dragon's head. It perches on a plug of
//! cooled lava from which fresh lava still runs, its hoard heaped up below.
use crate::bases::Style;
use crate::geom::{rot, v, UP};
use crate::kits::bones::{plain_skull, sword};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{coins, crown, goblet, shaft, shield};
use crate::kits::folk::{curve, tongue};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, TOWER};
use crate::kits::place::{frame, Disc, Local};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Lava that cooled as it ran down: ropes and lobes, level at the rim.
fn plug() -> Op {
    let [r0, top] = TOWER;
    let rough = Noise3::new(1.7, 10405);
    pillar(
        move |r, a, z| {
            let ropes = 0.34 * (9.0 * a + 1.4 * (0.6 * z).sin()).sin();
            let lobes = 0.2 * (1.9 * z + 1.3 * (3.0 * a).sin()).sin();
            let calm = ((top - z) / 1.5).clamp(0.0, 1.0);
            let lumps = 0.35 * rough.at(v(r * a.sin(), -r * a.cos(), z));
            let edge = r0 + 0.06 * (top - z) + calm * (ropes + lobes + lumps);
            (0.7 * (r - edge)).max(z - top)
        },
        r0 + 2.0,
    )
}

/// Fresh lava on the front and in pools at the foot, and two vents behind.
fn lava(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (line, r) in [
        (vec![(-14.0, 10.6), (-10.0, 8.0), (-17.0, 5.2), (-12.0, 2.6), (-15.0, 0.2)], 0.6),
        (vec![(4.0, 10.4), (8.0, 7.6), (3.0, 4.6), (6.0, 2.0), (2.0, 0.2)], 0.55),
        (vec![(-66.0, 10.2), (-72.0, 7.4), (-64.0, 4.0), (-70.0, 0.2)], 0.6),
    ] {
        let q: Vec<_> = line.iter().map(|&(deg, z)| on_tower(deg, 0.25, z)).collect();
        o.push(add(curve(&q, &[r, 0.85 * r, r, 1.25 * r]), 0.25));
        // it gathers in drops and spreads at the foot
        o.push(add(Sphere(q[2], 1.35 * r), 0.3));
        let end = q[q.len() - 1];
        o.push(add(Ellipsoid(end + v(0.0, -0.8, -0.1), v(2.0, 1.6, 0.6), rot(0.0, 0.0, 20.0)), 0.3));
    }
    for (x, y, r) in [(-12.2, 6.4, 2.4), (-8.0, 12.0, 2.0)] {
        o.push(add(Disc { a: up(x, y, -0.3), b: up(x, y, 1.35 * r), ra: r, rb: 0.5 * r, ease: 0.2 }, 0.3));
        o.push(sub(Sphere(up(x, y, 1.5 * r), 0.42 * r), 0.1));
        o.push(tongue(cfg, up(x, y, 1.0 * r), v(0.7, 0.5, 0.0), 2.4 * r, 0.3 * r));
    }
    o
}

fn hoard(cfg: &Cfg) -> Vec<Op> {
    let mut o = coins(up(3.4, -12.3, 0.1), v(4.9, 2.9, 1.9), 90, 10406);
    o.extend(coins(up(-8.8, -9.8, 0.1), v(3.0, 2.8, 1.9), 55, 10407));
    o.extend(sword(cfg, up(4.8, -12.0, 0.8), v(0.2, -0.16, 1.0), 4.8, -20.0));
    o.extend(goblet(&Local::new(up(0.6, -13.2, 1.1), rot(16.0, -12.0, 0.0), 0.85)));
    o.extend(goblet(&Local::new(up(-9.6, -11.2, 1.3), rot(64.0, 0.0, -34.0), 0.8)));
    o.extend(crown(cfg, &Local::new(up(-8.4, -9.4, 2.0), rot(12.0, -10.0, 0.0), 0.95), 1.45));
    o.extend(shield(&Local::new(up(9.6, -9.4, 1.4), frame(v(0.5, -0.5, 0.7), UP), 1.0), 2.1));
    for (x, y, s, t) in [(-3.8, -13.0, 0.56, -10.0), (-13.4, -3.0, 0.54, -78.0), (6.4, -14.6, 0.52, 28.0)] {
        o.extend(plain_skull(cfg, up(x, y, 1.0), rot(-10.0, 8.0, t), s, None));
    }
    o
}

/// Two lances broken off in the shoulder and one in the neck.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(3.8, -3.1, 21.5), v(0.66, -0.7, 0.28), 5.2, false);
    o.extend(shaft(cfg, up(4.1, -1.4, 23.0), v(0.92, -0.3, 0.4), 3.2, false));
    o.extend(shaft(cfg, up(2.2, -3.2, 28.2), v(0.85, -0.5, 0.3), 2.8, true));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = vec![plug()];
    scene.extend(lava(cfg));
    scene.extend(hoard(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [20.0, 12.0];
    pose.head.2 = 36.0;
    pose.holes = vec![(-1.0, 0, 0.6, 1.2), (-1.0, 1, 0.7, 0.9), (1.0, 1, 0.52, 1.2), (1.0, 2, 0.7, 1.0)];
    dragon(cfg, Color::Red, 10404, &pose, Style::Rocky, &scene, &scars(cfg))
}
