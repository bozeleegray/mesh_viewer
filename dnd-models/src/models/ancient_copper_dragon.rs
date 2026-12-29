//! Ancient Copper Dragon (#1037), Gargantuan, on the 50 mm base: `kits::great_dragon` with the copper dragon's head. It sits on a
//! crag of tilted strata with copper in them, its tail wound round it, above the bars and coins that it has gathered.
use crate::bases::Style;
use crate::geom::{rot, smoothstep, v};
use crate::kits::deer::grass;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{boulder, Local};
use crate::kits::great_dragon::{ancient_pose, build as dragon, up, TOWER};
use crate::kits::lair::{bars, goblet, heap, on_wall, pickaxe};
use crate::kits::litter::lantern;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Func, Op, Sphere};
use crate::{Built, Cfg, Result};

/// The crag: level at the top, where the claws hold on, rougher and wider toward the ground.
fn crag() -> Op {
    let [r0, top] = TOWER;
    let h = up(0.0, 0.0, 0.0)[2];
    let (rough, fine) = (Noise3::new(3.4, 10381), Noise3::new(1.1, 10382));
    let wall = move |p: crate::geom::V3| {
        let z = p[2] - h;
        let low = smoothstep(top, top - 5.0, z);
        let layer = (z + 0.22 * p[0] + 0.1 * p[1] + 0.3 * rough.at(p)) / 1.45;
        let k = layer - layer.floor();
        // every layer has a face that leans out and a crack under it
        let ledge = 0.22 * k - 0.3 * (1.0 - (k.min(1.0 - k) / 0.13).min(1.0)).powi(2);
        let edge = r0 + 0.06 * (top - z).max(0.0) + ledge + 0.45 * low * rough.at(p) + 0.12 * fine.at(p);
        (0.8 * (p[0].hypot(p[1]) - edge)).max(z - top - 0.06 * fine.at(p))
    };
    let e = r0 + 2.0;
    add(Func(wall, up(-e, -e, -0.6), up(e, e, top + 0.2)), 0.0)
}

/// Copper in the wall, in two veins that the tail leaves free.
fn veins(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(10383);
    let mut o = Vec::new();
    for (a, b) in [((46.0, 1.4), (-10.0, 4.4)), ((-52.0, 9.8), (-128.0, 6.6))] {
        for i in 0..cfg.choose(13, 9) {
            let t = (i as f64 + 0.5) / cfg.choose(13.0, 9.0);
            let (deg, z) = (a.0 + (b.0 - a.0) * t + rng.uniform(-3.0, 3.0), a.1 + (b.1 - a.1) * t + rng.uniform(-0.45, 0.45));
            o.push(add(Sphere(on_wall(deg, -0.05, z), rng.uniform(0.5, 0.82)), 0.1));
        }
    }
    o
}

/// Round the foot: bars of copper, coins with a goblet on them, a pickaxe on a boulder, a miner's lantern.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = bars(&Local(up(1.4, -11.9, -0.15), rot(0.0, 0.0, 9.0), 1.0));
    o.extend(heap(cfg, up(-5.0, -11.8, 0.0), v(3.2, 2.4, 1.5), cfg.choose(30, 18), 0, 10384));
    o.extend(goblet(cfg, &Local(up(-4.4, -11.7, 1.2), rot(-10.0, 14.0, 0.0), 0.95)));
    for (i, (x, y, z, r)) in [
        (-11.0, -6.4, 0.6, v(2.2, 1.9, 1.9)),
        (-12.8, -3.2, 0.4, v(1.5, 1.3, 1.1)),
        (-12.6, 5.4, 0.5, v(2.0, 1.7, 1.5)),
        (-10.6, 8.2, 0.4, v(1.4, 1.2, 1.0)),
        (5.4, -14.4, 0.4, v(1.3, 1.1, 0.9)),
    ].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, z), r, rot(0.0, 0.0, 61.0 * i as f64), 10385 + i as u64), 0.08));
    }
    o.extend(pickaxe(cfg, up(-9.6, -13.0, 0.3), up(-10.8, -7.2, 2.5)));
    o.extend(lantern(cfg, up(8.0, -9.4, 1.6), 40.0));
    let mut rng = Rng::new(10391);
    for (x, y) in [(-14.4, 1.2), (-8.0, 11.6), (11.2, -11.2), (-1.4, -15.6)] {
        o.extend(grass(cfg, up(x, y, -0.2), &mut rng));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut pose = ancient_pose();
    pose.head.1 = [18.0, -12.0];
    pose.head.2 = 20.0;
    pose.holes = vec![(-1.0, 1, 0.55, 1.1), (1.0, 2, 0.66, 1.0)];
    let mut scene = vec![crag()];
    scene.extend(veins(cfg));
    scene.extend(ground(cfg));
    dragon(cfg, Color::Copper, 10380, &pose, Style::Rocky, &scene, &[])
}
