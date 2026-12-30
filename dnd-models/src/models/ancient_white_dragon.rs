//! Ancient White Dragon (#1042), Gargantuan, on the 50 mm base: `kits::great_dragon` with the white dragon's head. It sits on a pillar
//! of glacier ice in a sea of floes; the bow of a longship is frozen into its foot, two harpoons are left in its hide.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::{plain_skull, sword};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::shaft;
use crate::kits::dragon_peaks::{icicle, plates, round_shield};
use crate::kits::elemental::crystal_cluster;
use crate::kits::folk::{curve, hoop};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, ANCIENT, TOWER};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Ice in upright flutes, crossed by the bands of old summers; level at the rim.
fn glacier() -> Op {
    let [r0, top] = TOWER;
    let rough = Noise3::new(3.0, 10461);
    pillar(
        move |r, a, z| {
            let turn = 9.0 * a + 0.5 * (0.5 * z).sin();
            // round ridges, sharp furrows
            let flute = 0.62 * (0.5 * turn).sin().abs() - 0.36;
            let band = 0.14 * (2.6 * z + 0.8 * (2.0 * a).sin()).sin();
            let worn = 0.35 * rough.at(v(r * a.sin(), -r * a.cos(), 0.8 * z));
            let calm = ((top - z) / 1.6).clamp(0.0, 1.0); // the feet need an even rim
            let edge = r0 + 0.07 * (top - z) + calm * (flute + band + worn);
            (0.6 * (r - edge)).max(z - top)
        },
        r0 + 2.2,
    )
}

/// Icicles under the rim, between the feet.
fn icicles(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (deg, z, len) in [
        (-8.0, 11.2, 3.6), (0.0, 11.3, 4.8), (9.0, 11.2, 3.2), (-52.0, 11.2, 4.4), (-61.0, 11.3, 6.0), (-70.0, 11.1, 4.0), (-79.0, 11.2, 3.0),
        (54.0, 11.2, 3.0), (63.0, 11.2, 3.8), (72.0, 11.1, 2.6), (-128.0, 10.8, 4.2), (-138.0, 10.8, 5.4), (-148.0, 10.8, 3.4),
    ] {
        o.extend(icicle(cfg, on_tower(deg, 0.1, z), len, 0.6));
    }
    o
}

/// Bow of a longship rising from the ice on the dragon's right front, its stem ending in a scroll, three strakes on each side.
fn longship(cfg: &Cfg) -> Vec<Op> {
    // out: along the keel, away from the pillar; side: across it
    let root = up(-3.8, -7.6, 0.0);
    let out = v(-0.55, -0.835, 0.0).unit();
    let side = out.cross(UP);
    let at = |a: f64, b: f64, z: f64| root + out * a + side * b + UP * z;
    // stem
    let stem = [at(-1.0, 0.0, 0.4), at(2.6, 0.0, 0.9), at(5.4, 0.0, 3.0), at(6.4, 0.0, 6.0), at(6.0, 0.0, 9.0)];
    let mut o = vec![add(curve(&stem, &[0.8, 0.8, 0.75, 0.7, 0.6]), 0.05)];
    // scroll: a spiral that starts where the stem ends
    let c = at(4.6, 0.0, 9.0);
    let spiral: Vec<V3> = (0..=10)
        .map(|i| {
            let t = i as f64 / 10.0;
            let (s, k) = (7.6 * t).sin_cos();
            c + (out * k + UP * s) * (1.4 - 1.05 * t)
        })
        .collect();
    o.push(add(curve(&spiral, &[0.6, 0.55, 0.45]), 0.04));
    for s in [-1.0, 1.0] {
        for (z, b, end) in [(1.5, 1.5, 4.0), (3.0, 2.15, 5.3), (4.5, 2.6, 6.0)] {
            // each strake runs from the ice to the stem, wide in the middle of its height
            let q = [at(-2.2, s * b, z - 0.2), at(0.6, s * b, z - 0.1), at(0.72 * end, s * 0.55 * b, z + 0.25), at(end, s * 0.2, z + 0.7)];
            for w in q.windows(2) {
                let x = (w[1] - w[0]).unit();
                let n = UP.cross(x).unit();
                let m = M3([x, n, x.cross(n)]);
                let half = v(0.5 * (w[1] - w[0]).len() + 0.3, cfg.pick(0.38, 0.48), 0.86);
                o.push(add(Cuboid(w[0].lerp(w[1], 0.5), half, 0.12, m), 0.05));
            }
            for t in [0.3, 0.75] {
                o.push(add(Sphere(q[1].lerp(q[2], t) + side * (0.42 * s), 0.27), 0.04));
            }
        }
    }
    // shield still hanging on the side toward the front
    let c = at(1.7, -2.75, 3.9);
    o.extend(round_shield(cfg, c, out * 0.25 - side, 1.75));
    // ice that has grown over the planks
    for (a, b, z, r) in [(-0.8, 1.6, 1.2, 1.5), (-0.8, -1.6, 1.4, 1.6), (-1.2, 0.0, 3.0, 1.9), (3.6, 0.0, 0.2, 1.5)] {
        o.push(add(Sphere(at(a, b, z), r), 0.5));
    }
    for (a, z) in [(5.9, 4.3), (6.3, 5.6)] {
        o.push(add(hoop(at(a, 0.0, z), (stem[3] - stem[2]).unit(), 0.78, 0.26), 0.04));
    }
    o
}

fn floes(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![plates(ANCIENT, 4.4, 0.9, 10462)];
    let mut rng = Rng::new(10463);
    for (x, y, lean, n, len, r) in [
        (-12.0, 5.4, v(-0.35, 0.2, 1.0), 6, (4.4, 7.4), (0.8, 1.15)),
        (-7.6, 12.0, v(-0.2, 0.4, 1.0), 5, (3.0, 5.0), (0.7, 1.0)),
        (-13.6, -2.4, v(-0.4, -0.1, 1.0), 4, (2.4, 4.0), (0.7, 0.95)),
        (12.2, -7.8, v(0.3, -0.3, 1.0), 4, (2.2, 3.6), (0.65, 0.9)),
    ] {
        o.extend(crystal_cluster(cfg, up(x, y, 0.4), lean, &mut rng, n, len, r));
    }
    // a sword of the crew, upright in the ice
    o.extend(sword(cfg, up(-3.4, -14.0, 0.0), v(-0.1, 0.12, 1.0), 4.6, 12.0));
    // heads of the crew, set out in the ice
    for (x, y, s, t) in [(2.2, -13.2, 0.66, 6.0), (5.4, -12.6, 0.62, 22.0), (8.4, -10.8, 0.6, 38.0)] {
        o.push(add(Ellipsoid(up(x, y + 0.2, 0.5), v(1.6, 1.4, 0.8), rot(0.0, 0.0, t)), 0.4));
        o.extend(plain_skull(cfg, up(x, y, 2.1), rot(-8.0, 0.0, t), s, None));
    }
    o
}

/// Two harpoons in the left shoulder and one in the neck.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(3.8, -3.0, 21.6), v(0.72, -0.62, 0.3), 5.0, false);
    o.extend(shaft(cfg, up(4.1, -1.6, 23.0), v(0.9, -0.3, 0.42), 3.6, false));
    o.extend(shaft(cfg, up(-2.2, -3.2, 28.2), v(-0.85, -0.5, 0.3), 3.0, false));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = floes(cfg);
    scene.push(glacier());
    scene.extend(icicles(cfg));
    scene.extend(longship(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [22.0, 14.0];
    pose.head.2 = 34.0;
    pose.holes = vec![(-1.0, 0, 0.6, 1.0), (-1.0, 1, 0.66, 1.4), (-1.0, 2, 0.5, 1.0), (1.0, 1, 0.55, 1.2), (1.0, 2, 0.72, 1.1)];
    dragon(cfg, Color::White, 10460, &pose, Style::Rocky, &scene, &scars(cfg))
}
