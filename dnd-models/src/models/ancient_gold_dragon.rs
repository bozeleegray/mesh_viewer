//! Ancient Gold Dragon (#1038), Gargantuan, on the 50 mm base: `kits::great_dragon` with the gold dragon's head. It sits on the stump of a
//! temple column, its tail wound round it, above a hoard of coins and pearls.
use crate::bases::Style;
use crate::geom::{rot, smoothstep, v, V3};
use crate::kits::deer::grass;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{hoop, round, Local};
use crate::kits::great_dragon::{ancient_pose, build as dragon, up, TOWER};
use crate::kits::lair::{coin, goblet, heap, strongbox};
use crate::rng::Rng;
use crate::sdf::{add, sub, Func, Op};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// The column: a low plinth, a ring, flutes with sharp edges between them, and a plain band at the top, where the claws hold on.
/// Behind the hips pieces of the edge are missing.
fn column() -> Op {
    let [r0, top] = TOWER;
    let h = up(0.0, 0.0, 0.0)[2];
    let wall = move |p: V3| {
        let (r, a, z) = (p[0].hypot(p[1]), p[0].atan2(-p[1]), p[2] - h);
        let u = (a / TAU + 0.5) * 20.0;
        let k = 2.0 * (u - u.floor()) - 1.0;
        let flute = 0.42 * (1.0 - k * k) * smoothstep(1.7, 2.5, z) * smoothstep(10.3, 9.5, z);
        let groove = 0.25 * (1.0 - ((z - 10.6).abs() / 0.25).min(1.0));
        let edge = if z < 0.8 { r0 + 1.0 } else { r0 + 0.05 * (top - z) - flute - groove };
        let ring = (r - r0 - 0.4).hypot(z - 1.25) - 0.5;
        let broken = if a.abs() > 2.0 { 1.1 * (0.5 + 0.5 * (7.0 * a).sin()) } else { 0.0 };
        (0.8 * (r - edge)).max(z - top + broken).min(ring)
    };
    let e = r0 + 1.2;
    add(Func(wall, up(-e, -e, -0.6), up(e, e, top + 0.2)), 0.0)
}

/// Crown with ball points, standing on the origin of l.
fn crown(l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 1.2], 1.7, 1.8, 0.1), 0.05),
        sub(l.disc([0.0, 0.0, 0.3], [0.0, 0.0, 1.6], 1.15, 1.2, 0.08), 0.05),
    ];
    for z in [0.1, 1.05] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), 1.75 * l.s, 0.27), 0.05));
    }
    for a in round(7, 0.0) {
        let (s, c) = a.sin_cos();
        o.push(add(l.cone([1.5 * s, -1.5 * c, 0.9], [1.75 * s, -1.75 * c, 2.3], 0.5, 0.36), 0.06));
        o.push(add(l.sphere([1.78 * s, -1.78 * c, 2.45], 0.48), 0.04));
        o.push(add(l.sphere([1.85 * s, -1.85 * c, 0.58], 0.3), 0.04)); // stones
    }
    o
}

fn hoard(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, r, n, pearls)) in [
        (-5.6, -11.4, v(4.0, 2.7, 1.9), cfg.choose(36, 22), 4),
        (4.4, -11.8, v(3.6, 2.6, 1.6), cfg.choose(30, 18), 3),
        (-11.8, -3.4, v(2.4, 3.2, 1.3), cfg.choose(22, 14), 2),
    ].into_iter().enumerate() {
        o.extend(heap(cfg, up(x, y, 0.0), r, n, pearls, 10386 + i as u64));
    }
    for (x, y, tilt) in [(-0.6, -14.6, 0.12), (0.4, -10.6, -0.1), (8.8, -10.0, 0.15), (7.6, -13.8, -0.15), (-9.6, -13.2, 0.1), (-12.8, 8.2, 0.15)] {
        o.extend(coin(cfg, up(x, y, 0.25), v(tilt, 0.5 * tilt, 1.0), 0.85));
    }
    o.extend(goblet(cfg, &Local(up(-6.6, -11.6, 1.6), rot(8.0, -16.0, 0.0), 1.0)));
    o.extend(crown(&Local(up(4.4, -11.9, 1.4), rot(14.0, 8.0, 0.0), 0.95)));
    o.extend(strongbox(cfg, &Local(up(-12.2, 4.0, -0.2), rot(0.0, 0.0, -72.0), 1.0), 2.6, 1.7, 3.2));
    let mut rng = Rng::new(10389);
    for (x, y) in [(-9.6, 10.4), (-14.6, 0.4), (10.6, -11.6), (-1.6, -15.8)] {
        o.extend(grass(cfg, up(x, y, -0.2), &mut rng));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut pose = ancient_pose();
    pose.head.1 = [12.0, -10.0];
    pose.head.2 = 18.0;
    pose.holes.clear();
    let mut scene = vec![column()];
    scene.extend(hoard(cfg));
    dragon(cfg, Color::Gold, 10385, &pose, Style::Earth, &scene, &[])
}
