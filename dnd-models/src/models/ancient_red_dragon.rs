//! Ancient Red Dragon (#1040), Gargantuan, on the 50 mm base: `kits::great_dragon` with the red dragon's head. It sits on the plug of a
//! volcano, lava running down between its feet over a crust that has cracked into plates, its hoard at the foot of the rock.
use crate::bases::Style;
use crate::geom::{rot, v, UP};
use crate::kits::bones::plain_skull;
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::shaft;
use crate::kits::dragon_peaks::{coin, crown, fire, goblet, hoard, plates, round_shield};
use crate::kits::folk::{boulder, curve, tongue};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, ANCIENT, TOWER};
use crate::kits::grick::{helm_ops, sword_ops};
use crate::kits::place::{Disc, Local};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Rock that cooled in upright ribs and was torn by gas; level at the rim.
fn plug() -> Op {
    let [r0, top] = TOWER;
    let rough = Noise3::new(1.9, 10411);
    pillar(
        move |r, a, z| {
            let turn = a + 0.12 * (0.7 * z).sin();
            let ribs = 0.34 * (11.0 * turn).sin() + 0.2 * (5.0 * turn + 1.3).sin();
            let torn = 0.45 * rough.at(v(r * a.sin(), -r * a.cos(), 0.7 * z));
            let calm = ((top - z) / 1.6).clamp(0.0, 1.0); // the feet need an even rim
            let edge = r0 + 0.06 * (top - z) + calm * (ribs + torn);
            (0.6 * (r - edge)).max(z - top)
        },
        r0 + 2.2,
    )
}

/// Streams of lava down the rock, given as (degrees, height), each ending in a pool on the ground.
fn lava() -> Vec<Op> {
    let mut o = Vec::new();
    for (p, r, pool) in [
        (vec![(4.0, 11.8), (-3.0, 9.4), (5.0, 6.6), (-1.0, 3.6), (3.0, 0.4)], 0.95, 2.6),
        (vec![(-62.0, 11.6), (-56.0, 8.8), (-64.0, 5.4), (-58.0, 2.4), (-62.0, 0.3)], 0.8, 2.2),
        (vec![(-142.0, 9.4), (-136.0, 6.4), (-144.0, 3.2), (-139.0, 0.3)], 0.75, 2.0),
    ] {
        let q: Vec<_> = p.iter().map(|&(deg, z)| on_tower(deg, 0.25, z)).collect();
        o.push(add(curve(&q, &[0.8 * r, r, 0.85 * r, 1.25 * r]), 0.25));
        let deg = p[p.len() - 1].0;
        let c = on_tower(deg, 1.3, 0.0);
        o.push(add(Disc { a: c - UP * 0.4, b: c + UP * 1.05, ra: pool, rb: pool - 0.5, ease: 0.35 }, 0.3));
        // bubbles, one of them burst
        for (d, z, s) in [(7.0, 1.3, 0.55), (-8.0, 2.0, 0.45)] {
            o.push(add(Sphere(on_tower(deg + d, z, 1.0), s), 0.12));
        }
        o.push(sub(Sphere(on_tower(deg - 8.0, 2.0, 1.45), 0.3), 0.04));
    }
    o
}

fn treasure(cfg: &Cfg) -> Vec<Op> {
    let mut o = hoard(cfg, 6.4, -12.0, [4.3, 2.9, 2.7], 44, 10412);
    o.extend(hoard(cfg, -5.6, -12.8, [3.3, 2.3, 1.7], 26, 10413));
    o.extend(goblet(cfg, &Local::new(up(4.0, -14.2, 0.8), rot(10.0, -30.0, 0.0), 0.82)));
    o.extend(helm_ops(cfg, up(-8.6, -11.4, 1.6), -30.0, 12.0, -20.0));
    // the skull of a king who came for it still wears his crown
    let turn = rot(-8.0, 6.0, 22.0);
    let c = up(7.0, -13.0, 3.6);
    o.extend(plain_skull(cfg, c, turn, 0.72, None));
    o.extend(crown(cfg, &Local::new(c + turn * v(0.0, 0.1, 0.8), turn, 0.78)));
    o.extend(sword_ops(cfg, up(-4.6, -13.6, 7.6), up(-4.9, -12.6, 0.4)));
    o.extend(round_shield(cfg, up(10.6, -9.6, 1.6), v(0.55, -0.6, 0.6), 2.1));
    for (x, y) in [(-1.8, -14.6), (0.6, -15.8), (-9.8, -13.2), (1.6, -13.2), (12.6, -7.0)] {
        o.extend(coin(cfg, up(x, y, 0.8), UP + v(0.1 * x.sin(), 0.1 * y.cos(), 0.0), 0.8));
    }
    o
}

/// Boulders of slag, burning gas and a small cone with a flame in its mouth on the dragon's right.
fn vents(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, r)) in [(-13.2, -4.2, 1.6), (-12.4, 1.2, 1.2), (-13.0, 6.6, 1.8)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.2 * r, r, 1.1 * r), rot(6.0, 0.0, 47.0 * i as f64), 10414 + i as u64), 0.1));
    }
    o.extend(fire(cfg, up(-11.4, 4.2, 0.4), v(-0.6, 0.5, 0.0), 6.6));
    o.extend(fire(cfg, up(-14.0, -1.4, 0.4), v(-0.4, 0.6, 0.0), 4.4));
    let (x, y, r) = (-8.0, 12.0, 2.0);
    o.push(add(Disc { a: up(x, y, -0.3), b: up(x, y, 1.35 * r), ra: r, rb: 0.5 * r, ease: 0.2 }, 0.3));
    o.push(sub(Sphere(up(x, y, 1.5 * r), 0.42 * r), 0.1));
    o.push(tongue(cfg, up(x, y, r), v(0.7, 0.5, 0.0), 2.4 * r, 0.3 * r));
    o
}

/// A lance in the shoulder and two crossbow bolts in the neck: the last who tried.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(-3.8, -3.0, 21.6), v(-0.75, -0.6, 0.3), 4.6, false);
    o.extend(shaft(cfg, up(2.2, -3.2, 28.2), v(0.85, -0.5, 0.3), 3.0, true));
    o.extend(shaft(cfg, up(4.0, -2.2, 22.8), v(0.88, -0.4, 0.36), 3.4, true));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = vec![plates(ANCIENT, 3.6, 0.8, 10416), plug()];
    scene.extend(lava());
    scene.extend(treasure(cfg));
    scene.extend(vents(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [20.0, 12.0];
    pose.head.2 = 36.0;
    pose.holes = vec![(-1.0, 0, 0.66, 1.2), (-1.0, 2, 0.6, 1.1), (1.0, 0, 0.55, 0.9), (1.0, 1, 0.68, 1.3)];
    dragon(cfg, Color::Red, 10410, &pose, Style::Rocky, &scene, &scars(cfg))
}
