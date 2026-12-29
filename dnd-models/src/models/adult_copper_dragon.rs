//! Adult Copper Dragon (#1037), Huge, on the 50 mm base: `kits::great_dragon` with the copper dragon's head. It stands on a stony
//! hill and holds a miner's strongbox shut with one forefoot.
use crate::bases::Style;
use crate::geom::{rot, v, UP};
use crate::kits::deer::grass;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{boulder, Local};
use crate::kits::great_dragon::{adult_pose, build as dragon, up};
use crate::kits::dragon_lairs::{coin, heap, pickaxe, strongbox};
use crate::rng::Rng;
use crate::sdf::{add, Op, Sphere};
use crate::{Built, Cfg, Result};

/// The box under the right forefoot, whose toes hang over its front edge, and what it lost on the way.
fn treasure(cfg: &Cfg) -> Vec<Op> {
    let mut o = strongbox(cfg, &Local(up(-5.4, -8.45, -0.1), rot(0.0, 0.0, -2.0), 1.0), 4.1, 2.3, 5.5);
    o.extend(heap(cfg, up(-11.2, -12.0, 0.0), v(2.7, 2.0, 1.2), cfg.choose(22, 14), 0, 10371));
    for (x, y, tilt) in [(-1.2, -13.8, 0.1), (-3.6, -15.6, -0.2), (0.8, -11.8, 0.15), (-6.8, -14.8, 0.2), (-1.6, -17.2, -0.1)] {
        o.extend(coin(cfg, up(x, y, 0.25), v(tilt, -0.5 * tilt, 1.0), 0.85));
    }
    o
}

/// The hill: a cairn that marks the way, a rock with copper in it, a miner's pickaxe on a boulder, grass.
fn hill(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, z, r)) in [
        (-13.2, -3.0, 0.7, v(2.7, 2.3, 0.9)),
        (-13.0, -2.8, 2.15, v(2.0, 1.7, 0.75)),
        (-13.4, -3.0, 3.35, v(1.5, 1.3, 0.65)),
        (-13.1, -3.1, 4.4, v(1.0, 0.9, 0.6)),
        (-11.6, 9.4, 0.9, v(3.0, 2.4, 2.5)),
        (-8.4, 11.4, 0.5, v(1.7, 1.4, 1.3)),
        (7.6, -14.8, 0.5, v(2.2, 1.8, 1.6)),
    ].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, z), r, rot(0.0, 0.0, 53.0 * i as f64), 10372 + i as u64), 0.06));
    }
    // nuggets in the rock behind
    for (x, y, z) in [(-0.75, -0.62, 0.2), (-0.92, -0.3, 0.1), (-0.8, 0.1, 0.55), (-0.35, -0.75, 0.5), (0.1, -0.93, 0.25), (-0.5, -0.4, 0.75)] {
        let d = v(x, y, z).unit();
        o.push(add(Sphere(up(-11.6, 9.4, 0.9) + v(2.5 * d[0], 2.3 * d[1], 2.2 * d[2]), 0.62), 0.08));
    }
    o.extend(pickaxe(cfg, up(1.6, -16.8, 0.4), up(7.4, -14.8, 2.2)));
    let mut rng = Rng::new(10379);
    for (x, y) in [(-6.8, 14.2), (-15.4, 5.2), (-15.4, -7.4), (3.4, -13.2), (-16.4, 1.2), (11.0, -12.8)] {
        o.extend(grass(cfg, up(x, y, 0.0) - UP * 0.2, &mut rng));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut pose = adult_pose();
    pose.head.1 = [12.0, 14.0];
    pose.head.2 = 20.0;
    let mut scene = treasure(cfg);
    scene.extend(hill(cfg));
    dragon(cfg, Color::Copper, 10370, &pose, Style::Rocky, &scene, &[])
}
