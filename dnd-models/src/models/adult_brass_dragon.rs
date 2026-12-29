//! Adult Brass Dragon (#1035), Huge, on the 50 mm base: `kits::great_dragon` with the brass dragon's head. It has walked into a
//! merchant's camp to talk: a forefoot on the locked chest, its head bent to the carpet, where coffee is served. The merchant has
//! left without shoes.
use crate::bases::Style;
use crate::geom::{rot, v, M3};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{amphora, carpet, carpet_roll, coffee_pot, cup, cushion, sand};
use crate::kits::folk::hoop;
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::place::{Disc, Local};
use crate::sdf::{add, sub, Cuboid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Chest with a round lid, just high enough for the raised foot.
fn chest() -> Vec<Op> {
    let y = -8.2;
    let mut o = vec![
        add(Cuboid(up(-5.4, y, 1.4), v(3.4, 2.5, 1.7), 0.12, M3::ID), 0.0),
        add(Disc { a: up(-8.7, y, 3.1), b: up(-2.1, y, 3.1), ra: 2.5, rb: 2.5, ease: 0.12 }, 0.0),
        // gap under the lid, in front and on the free side
        sub(Cuboid(up(-5.4, y - 2.55, 3.15), v(3.6, 0.3, 0.16), 0.05, M3::ID), 0.03),
        sub(Cuboid(up(-2.0, y, 3.15), v(0.3, 2.6, 0.16), 0.05, M3::ID), 0.03),
    ];
    for x in [-7.8, -3.0] {
        o.push(add(hoop(up(x, y, 3.1), v(1.0, 0.0, 0.0), 2.45, 0.36), 0.05));
        o.push(add(Cuboid(up(x, y - 2.5, 1.3), v(0.42, 0.28, 1.7), 0.1, M3::ID), 0.05));
        for z in [0.7, 2.2] {
            o.push(add(Sphere(up(x, y - 2.8, z), 0.27), 0.04));
        }
    }
    // lock
    o.push(add(Cuboid(up(-5.4, y - 2.55, 2.7), v(0.85, 0.42, 0.95), 0.15, M3::ID), 0.05));
    o.push(sub(Cuboid(up(-5.4, y - 3.0, 2.45), v(0.2, 0.3, 0.42), 0.08, M3::ID), 0.03));
    o
}

/// Slipper with a curled toe, its sole at the origin, the toe toward -Y.
fn slipper(cfg: &Cfg, l: &Local) -> Vec<Op> {
    vec![
        add(l.ell([0.0, 0.0, 0.4], [0.62, 1.35, 0.5]), 0.05),
        add(l.ell([0.0, -0.5, 0.65], [0.6, 0.8, 0.5]), 0.15),
        sub(l.ell([0.0, 0.55, 0.95], [0.38, 0.6, 0.45]), 0.06),
        add(l.tube(&[[0.0, -1.1, 0.5], [0.0, -1.7, 0.75], [0.0, -1.55, 1.3]], &[0.42, 0.36, cfg.r_feature(0.3)]), 0.12),
    ]
}

fn camp(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(ADULT, 12.0)];
    let l = Local::new(up(5.2, -13.4, 0.3), rot(0.0, 0.0, 14.0), 1.0);
    o.extend(carpet(cfg, &l, [5.4, 3.1]));
    // on the carpet: a tray with the pot and two cups, and a cushion
    o.push(add(l.disc([-0.6, 0.0, 0.5], [-0.6, 0.0, 0.95], 2.3, 2.4, 0.1), 0.05));
    o.push(add(hoop(l.p(-0.6, 0.0, 1.0), v(0.0, 0.0, 1.0), 2.3, 0.26), 0.05));
    o.extend(coffee_pot(cfg, &Local::new(l.p(-0.3, 0.7, 0.9), rot(0.0, 0.0, -30.0), 0.9)));
    for (x, y) in [(-1.9, -0.6), (-0.5, -1.4)] {
        o.extend(cup(&Local::new(l.p(x, y, 0.9), M3::ID, 0.95)));
    }
    o.extend(cushion(&Local::new(l.p(3.6, 0.3, 0.45), rot(0.0, 0.0, 26.0), 1.0), 1.5));
    for (x, y, t) in [(-2.2, -14.6, -24.0), (-3.9, -15.4, 8.0)] {
        o.extend(slipper(cfg, &Local::new(up(x, y, 0.5), rot(0.0, 0.0, t), 1.05)));
    }
    // the wares: rolled carpets and jars
    for (y, z) in [(4.6, 1.5), (8.0, 1.5), (6.3, 4.0)] {
        o.extend(carpet_roll(up(-15.4 + 0.25 * (y - 4.6), y, z), up(-9.8, y + 1.2, z), 1.6));
    }
    o.extend(amphora(cfg, &Local::new(up(-14.6, -0.8, 0.3), rot(0.0, 0.0, 30.0), 1.05)));
    o.extend(amphora(cfg, &Local::new(up(-13.8, -4.8, 0.3), rot(0.0, 0.0, -40.0), 0.86)));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = camp(cfg);
    scene.extend(chest());
    let mut pose = adult_pose();
    pose.head.1 = [28.0, 20.0];
    pose.head.2 = 16.0;
    dragon(cfg, Color::Brass, 10351, &pose, Style::Earth, &scene, &[])
}
