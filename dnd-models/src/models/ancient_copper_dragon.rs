//! Ancient Copper Dragon (#1037), Gargantuan, on the 50 mm base: `kits::great_dragon` with the copper dragon's head. It sits on a crag, its
//! tail wound round it, over the adit of a small copper mine whose crew has left cart and pickaxe behind.
use crate::bases::Style;
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{boulder, curve, Local};
use crate::kits::great_dragon::{ancient_pose, build as dragon, hoard, on_tower, up, TOWER};
use crate::kits::legends::blades;
use crate::kits::litter::lantern;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Func, Op};
use crate::{Built, Cfg, Result};

/// Where the adit is, in degrees round the crag.
const ADIT: f64 = 12.0;

/// The crag in the place of the tower: beds of rock that jut and recede, cracks between them, a level top.
fn crag() -> Vec<Op> {
    let [r0, top] = TOWER;
    let (big, fine) = (Noise3::new(3.4, 10471), Noise3::new(0.9, 10472));
    let zero = up(0.0, 0.0, 0.0)[2];
    let rock = move |p: V3| {
        let (r, z) = (p[0].hypot(p[1]), p[2] - zero);
        // the beds dip to one side
        let bed = z + 0.12 * p[0] + 0.5 * big.at(v(p[0], p[1], 0.0));
        let n = (bed / 1.7).floor();
        let t = bed / 1.7 - n;
        let jut = 0.28 * (7.3 * n + 1.0).sin() - 0.32 * (1.0 - (t.min(1.0 - t) / 0.16).min(1.0)).powi(2);
        let edge = r0 + 0.06 * (top - z) + jut + 0.45 * big.at(p) + 0.12 * fine.at(p);
        (0.7 * (r - edge)).max(z - top + 0.12 * (1.0 + fine.at(p)))
    };
    let e = r0 + 2.2;
    vec![add(Func(rock, up(-e, -e, -0.6), up(e, e, top + 0.3)), 0.0)]
}

/// Frame at the mouth of the adit: x across, -y out of the hill, z up from the ground.
fn mouth() -> Local {
    Local(on_tower(ADIT, 0.0, 0.0), rot(0.0, 0.0, ADIT), 1.0)
}

/// The adit with its timber, the rails and the cart full of ore. The tail passes over it at 5.8.
fn mine(cfg: &Cfg) -> Vec<Op> {
    let l = mouth();
    let mut o = vec![
        // level ground in front, dug into the scree
        sub(l.cuboid([0.0, 0.6, 2.3], [1.5, 2.6, 2.1], 0.3), 0.1),
        add(l.cuboid([-1.75, -0.7, 2.0], [0.42, 0.45, 2.3], 0.12), 0.05),
        add(l.cuboid([1.75, -0.7, 2.0], [0.42, 0.45, 2.3], 0.12), 0.05),
        add(l.cuboid([0.0, -0.75, 4.6], [2.7, 0.5, 0.48], 0.12), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // the timber is let into the rock
        o.push(add(l.cuboid([1.75 * s, 0.1, 2.0], [0.4, 0.9, 2.2], 0.1), 0.05));
        o.push(add(l.cone([1.6 * s, -0.8, 3.3], [0.8 * s, -0.8, 4.4], 0.36, 0.36), 0.05));
        let r = cfg.r_feature(0.3);
        o.push(add(l.cone([0.95 * s, 1.6, 0.55], [0.95 * s, -9.2, 0.55], r, r), 0.05));
    }
    for i in 0..8 {
        o.push(add(l.cuboid_r([0.0, 0.8 - 1.35 * i as f64, 0.15], [1.7, 0.4, 0.3], 0.1, rot(0.0, 0.0, [4.0, -3.0, 2.0][i % 3])), 0.05));
    }
    // cart
    let y = -5.6;
    o.push(add(l.cuboid([0.0, y, 2.3], [1.45, 1.9, 1.05], 0.15), 0.05));
    for z in [1.45, 3.15] {
        o.push(add(l.cuboid([0.0, y, z], [1.65, 2.1, 0.24], 0.1), 0.05));
    }
    for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        o.push(add(l.disc([0.55 * sx, y + 1.15 * sy, 1.15], [1.35 * sx, y + 1.15 * sy, 1.15], 0.85, 0.85, 0.12), 0.05));
        o.push(add(l.sphere([1.4 * sx, y + 1.15 * sy, 1.15], 0.34), 0.05));
        o.push(add(l.cuboid([1.5 * sx, y + 1.0 * sy, 2.3], [0.24, 0.26, 1.0], 0.08), 0.05));
    }
    let mut rng = Rng::new(10473);
    for i in 0..9 {
        let (a, b) = ((i % 3) as f64 - 1.0, (i / 3) as f64 - 1.0);
        let c = l.p(0.85 * a + rng.uniform(-0.15, 0.15), y + 1.15 * b, 3.35 + 0.35 * (2.0 - a.abs() - b.abs()));
        o.push(add(boulder(c, v(0.95, 0.85, 0.8), rot(20.0, 0.0, 77.0 * i as f64), 10480 + i), 0.06));
    }
    // ore under the ground of the cart, so that it stands firm
    o.push(add(l.cuboid([0.0, y, 0.8], [0.6, 1.6, 0.8], 0.1), 0.05));
    o
}

/// Veins of copper in the crag, thick where they swell into nuggets, clear of the tail.
fn veins() -> Vec<Op> {
    let mut o = Vec::new();
    for (k, line) in [
        [(-44.0, 11.2), (-54.0, 9.6), (-50.0, 8.0), (-64.0, 6.9)],
        [(-76.0, 10.8), (-86.0, 9.0), (-98.0, 7.6), (-108.0, 6.4)],
        [(46.0, 6.4), (56.0, 4.8), (52.0, 3.2), (64.0, 1.4)],
        [(-2.0, 11.0), (6.0, 10.2), (16.0, 10.6), (24.0, 11.2)],
        [(-26.0, 3.2), (-32.0, 2.2), (-28.0, 1.2), (-36.0, 0.2)],
    ]
    .into_iter()
    .enumerate()
    {
        let p = line.map(|(a, z)| on_tower(a, 0.05, z));
        o.push(add(curve(&p, &[0.4, 0.6, 0.45, 0.6]), 0.12));
        for (i, q) in p.into_iter().enumerate() {
            let r = 0.75 + 0.2 * ((i + k) % 2) as f64;
            o.push(add(boulder(q, V3::splat(r), rot(31.0 * i as f64, 0.0, 70.0 * k as f64), 10500 + (4 * k + i) as u64), 0.1));
        }
    }
    o
}

/// Round the foot: scree, a heap of copper coins with ingots, the pickaxe in a boulder, tufts of grass.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = hoard(cfg, up(-8.2, -11.2, -0.2), v(3.4, 2.8, 1.9), cfg.choose(44, 28), 10474);
    for (x, y, z, turn) in [(-11.0, -8.2, 0.9, 30.0), (-10.2, -7.4, 2.0, -24.0), (-12.4, -7.0, 0.7, 70.0)] {
        o.push(add(Cuboid(up(x, y, z), v(1.7, 0.75, 0.6), 0.2, rot(4.0, 5.0, turn)), 0.05));
    }
    for (i, (x, y, r)) in [(9.4, -9.6, 1.9), (-13.4, 1.4, 1.6), (-10.6, 8.6, 1.9), (-13.2, 5.4, 1.1), (12.6, -7.4, 1.0), (-3.6, -15.4, 1.0)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.5), v(1.2 * r, r, 0.95 * r), rot(0.0, 12.0, 51.0 * i as f64), 10520 + i as u64), 0.1));
    }
    // a miner's lantern, dropped beside the rails
    o.extend(lantern(cfg, up(-1.4, -11.2, 1.6), -90.0));
    // pickaxe: its point has gone into the big boulder, the handle stands off to the front
    let (a, d) = (up(9.2, -8.7, 2.6), v(0.25, -0.75, 0.62).unit());
    let e = a + d * 5.2;
    let r = cfg.r_haft(0.4);
    o.push(add(Cone(a - d * 0.7, e, r, r), 0.05));
    let m = basis(d, UP);
    let side = m.0[1];
    let bow = |t: f64| a + side * (2.4 * t) - d * (0.7 * t * t);
    o.push(add(curve(&[bow(-1.0), bow(0.0), bow(1.0)], &[0.3, 0.55, 0.3].map(|r| cfg.r_feature(r))), 0.1));
    o.push(add(curve(&[a, up(9.3, -9.0, 1.4)], &[0.6]), 0.1));
    for (i, (x, y, h)) in [(-14.6, -2.2, 3.0), (-12.0, 10.0, 3.4), (-15.4, 4.0, 2.6), (13.6, -4.6, 2.4)].into_iter().enumerate() {
        o.extend(blades(cfg, up(x, y, 0.0), h, cfg.choose(7, 5), 10530 + i as u64));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = crag();
    scene.extend(veins());
    scene.extend(mine(cfg));
    scene.extend(ground(cfg));
    let mut pose = ancient_pose().look(-1.0, 20.0, -16.0, 24.0);
    pose.holes.clear();
    dragon(cfg, Color::Copper, 10470, &pose, Style::Rocky, &scene, &[])
}
