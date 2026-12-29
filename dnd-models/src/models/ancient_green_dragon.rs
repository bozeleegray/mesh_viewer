//! Ancient Green Dragon (#1039), Gargantuan, on the 50 mm base: `kits::great_dragon` with the head of the Young Green Dragon. It sits on
//! the stump of a giant tree, its tail wound round it, holes in its wings and arrows in its shoulder.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, smoothstep, v, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::bow::bow_ops;
use crate::kits::common::mushroom_sized;
use crate::kits::deer::grass;
use crate::kits::dino::fern;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::hoop;
use crate::kits::forest_folk::{ivy, root};
use crate::kits::fungus::{bracket, toadstool};
use crate::kits::great_dragon::{ancient_pose, build as dragon, up, TOWER};
use crate::kits::lair::on_wall;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Func, Op};
use crate::{Built, Cfg, Result};

/// The stump: furrowed bark that widens toward the ground, growth rings on the cut, a broken edge behind the hips.
fn stump() -> Op {
    let [r0, top] = TOWER;
    let h = up(0.0, 0.0, 0.0)[2];
    let (warp, fine) = (Noise3::new(2.6, 10401), Noise3::new(0.8, 10402));
    let wall = move |p: V3| {
        let (r, a, z) = (p[0].hypot(p[1]), p[0].atan2(-p[1]), p[2] - h);
        let n = warp.at(v(p[0], p[1], 0.35 * p[2]));
        let furrow = (13.0 * a + 1.5 * n + 0.12 * z).sin().abs().powf(0.6);
        // less relief at the top, where the claws hold on
        let deep = 0.22 + 0.24 * smoothstep(top, top - 3.0, z);
        let edge = r0 + 0.05 * (top - z).max(0.0) + 0.9 * smoothstep(2.6, 0.0, z) + deep * (furrow - 0.55) + 0.08 * fine.at(p);
        let broken = if a.abs() > 2.0 { 1.2 * (0.5 + 0.5 * (9.0 * a + n).sin()) } else { 0.0 };
        let rings = 0.09 * (5.5 * r + 0.8 * n).sin();
        (0.75 * (r - edge)).max(z - top + broken + rings)
    };
    let e = r0 + 2.2;
    add(Func(wall, up(-e, -e, -0.6), up(e, e, top + 0.2)), 0.0)
}

/// Roots in front and at the right, fungi and ivy where the tail leaves the bark free.
fn growth(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (deg, len)) in [(38.0, 5.0), (6.0, 4.4), (-26.0, 5.4), (-56.0, 5.0), (-88.0, 5.2)].into_iter().enumerate() {
        let z = if deg < -40.0 { 1.9 } else { 3.0 };
        let line = [on_wall(deg, -0.9, z), on_wall(deg, 0.9, 0.55 * z), on_wall(deg + 6.0, 0.6 * len, 0.6), on_wall(deg + 1.0, len, 0.0)];
        o.push(root(cfg, &line, &[1.5, 1.3, 0.95, 0.5], 10403 + i as u64));
    }
    for (deg, z, r) in [(-64.0, 9.2, 1.25), (-90.0, 7.8, 1.4), (-112.0, 9.0, 1.1), (22.0, 3.9, 1.0), (52.0, 4.6, 1.15)] {
        let p = on_wall(deg, 0.0, z);
        bracket(cfg, p, v(p[0], p[1], 0.0), r, &mut o);
    }
    let out = |p: V3| v(p[0], p[1], 0.0);
    for line in [
        [(-14.0, 0.4), (-8.0, 1.8), (-14.0, 3.2), (-5.0, 4.6)],
        [(-124.0, 4.4), (-132.0, 6.2), (-124.0, 8.2), (-134.0, 10.2)],
    ] {
        o.extend(ivy(cfg, &line.map(|(deg, z)| on_wall(deg, 0.15, z)), out, 0.8));
    }
    o
}

/// Round the foot: ferns, toadstools, and the bow and the skulls of those who came with it.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(10409);
    let h = base_dims(50.0).1;
    let mut o = Vec::new();
    for (x, y, len, yaw) in [(-12.6, 5.4, 3.2, 0.2), (10.2, -9.6, 2.9, 0.9)] {
        o.extend(fern(cfg, [x, y], h, 6, len, yaw, &mut rng));
    }
    for (x, y, r, len, seed) in [(-10.8, -8.0, 1.9, 3.6, 5), (-12.8, -5.8, 1.35, 2.5, 6), (-9.0, 10.4, 1.5, 2.8, 7)] {
        toadstool(cfg, up(x, y, 0.0), v(0.12 * x, 0.1 * y, 3.0).unit(), r, len, seed, &mut o);
    }
    for (x, y, s) in [(-12.6, -9.0, 1.2), (-14.2, -1.6, 1.3), (-13.2, -0.4, 0.9)] {
        o.extend(mushroom_sized(cfg, up(x, y, -0.2), UP, s, 0.95, 1.1));
    }
    o.extend(bow_ops(cfg, up(2.6, -14.0, 0.45), v(1.0, 0.06, 0.0), v(0.0, 1.0, 0.0), 11.0, 0.85, up(2.6, -13.2, 0.4)));
    for (x, y, t) in [(-4.6, -13.6, -16.0), (-6.6, -12.4, -34.0)] {
        o.extend(plain_skull(cfg, up(x, y, 0.85), rot(-10.0, 6.0, t), 0.56, None));
    }
    for (x, y) in [(-15.2, 1.8), (7.8, -12.8), (-2.0, -15.8), (-9.4, -12.8)] {
        o.extend(grass(cfg, up(x, y, -0.2), &mut rng));
    }
    o
}

/// Three arrows in the left shoulder that have been there for a long time.
fn arrows(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.34);
    let mut o = Vec::new();
    for (a, d, l) in [(up(3.6, -3.0, 21.6), v(0.62, -0.72, 0.3), 4.6), (up(4.0, -1.2, 22.8), v(0.95, -0.3, 0.42), 4.0), (up(3.9, -2.2, 20.4), v(0.8, -0.6, 0.1), 3.4)] {
        let d = d.unit();
        let e = a + d * l;
        o.push(add(Cone(a - d, e, r, r), 0.1));
        // vanes
        let s = d.cross(UP).unit();
        for n in [s, s * -0.5 + UP * 0.8, s * -0.5 - UP * 0.8] {
            o.push(add(Cone(e - d * 1.5 + n * 0.3, e - d * 0.4 + n * 0.5, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.06));
        }
        o.push(add(hoop(a + d * 1.1, d, r + 0.25, 0.3), 0.15)); // healed hide
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut pose = ancient_pose();
    pose.head.1 = [24.0, 14.0];
    pose.holes = vec![(-1.0, 0, 0.6, 1.0), (-1.0, 1, 0.5, 1.2), (1.0, 0, 0.68, 1.1), (1.0, 2, 0.6, 1.0)];
    let mut scene = vec![stump()];
    scene.extend(growth(cfg));
    scene.extend(ground(cfg));
    dragon(cfg, Color::Green, 10400, &pose, Style::Earth, &scene, &arrows(cfg))
}
