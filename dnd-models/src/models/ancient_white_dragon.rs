//! Ancient White Dragon (#1042), Gargantuan, on the 50 mm base: `kits::great_dragon` with the white dragon's head. It perches on a tower
//! of glacier ice; a mammoth it has killed long ago comes out of the snow below.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP};
use crate::kits::bones::{plain_skull, rib, sword};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{ice_spike, shaft, shield, snow};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, ANCIENT, TOWER};
use crate::kits::place::{frame, Local};
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// Glacier ice, split into storeys of flat faces.
fn glacier() -> Op {
    let [r0, top] = TOWER;
    pillar(
        move |r, a, z| {
            let storey = (z / 3.4).floor().min(3.0);
            let n = 11.0;
            let turn = 0.37 * storey;
            let k = ((a + turn) / TAU * n).round();
            let off = a + turn - k * TAU / n;
            let k = k.rem_euclid(n);
            // every face lies at its own depth and leans a little
            let (deep, lean) = (0.28 * (5.3 * k + 2.9 * storey).sin(), 0.09 * (3.1 * k + 1.7 * storey).sin());
            let calm = ((top - z) / 1.2).clamp(0.0, 1.0);
            let edge = r0 - 0.05 + 0.06 * (top - z) + calm * (deep + lean * (z - 3.4 * storey - 1.7));
            (0.85 * (r * off.cos() - edge)).max(z - top)
        },
        r0 + 1.8,
    )
}

/// Icicles under the rim, between the feet and on the free side.
fn icicles(cfg: &Cfg) -> Vec<Op> {
    [(-104.0, 3.6), (-94.0, 2.4), (-82.0, 4.2), (-70.0, 3.0), (-60.0, 3.8), (-8.0, 2.8), (3.0, 3.6), (13.0, 2.4)]
        .into_iter()
        .map(|(deg, len)| {
            let (a, b) = (on_tower(deg, 0.0, 10.7), on_tower(deg, 0.3, 10.7 - len));
            add(crate::sdf::Cone(a, b, 0.75, cfg.tip(0.2)), 0.15)
        })
        .collect()
}

/// Skull of the mammoth with both tusks, half in the snow, and its ribs.
fn mammoth(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(up(1.6, -11.6, 1.2), rot(-8.0, 0.0, 8.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.4, 0.7], [2.3, 2.1, 2.5]), 0.1),
        add(l.ell([0.0, -1.5, -0.5], [1.7, 1.5, 1.6]), 0.6),
        sub(l.ell([0.0, -1.9, 0.95], [0.75, 0.9, 0.55]), 0.2), // where the trunk was
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([1.75 * s, -1.0, 0.5], [0.6, 0.65, 0.6]), 0.15));
        o.push(add(l.tube(&[[1.0 * s, -1.9, -0.6], [2.6 * s, -3.1, -0.3], [4.0 * s, -3.4, 1.6], [3.9 * s, -3.0, 4.2], [2.4 * s, -2.6, 6.0]], &[0.95, 0.9, 0.8, 0.65, cfg.r_haft(0.4)]), 0.15));
    }
    for (i, r) in [2.2, 2.6, 2.5, 2.0].into_iter().enumerate() {
        let t = i as f64;
        let c = up(-8.2 - 1.5 * t, -10.6 + 1.9 * t, 0.0);
        let across = v(0.78, 0.62, 0.0).unit();
        let m = M3([across, UP, across.cross(UP)]);
        for (a0, a1) in [(-0.1, 1.3), (3.24, 1.84)] {
            o.extend(rib(cfg, c, m, r, a0, a1, 0.5));
        }
    }
    o
}

fn waste(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![snow(ANCIENT, 10444)];
    for (x, y, d, len, r) in [
        (-11.6, 7.4, v(-0.15, 0.1, 1.0), 8.6, 1.5),
        (-13.2, 5.6, v(-0.25, -0.1, 1.0), 5.8, 1.1),
        (-9.8, 9.4, v(0.1, 0.3, 1.0), 6.4, 1.2),
        (-12.6, 8.8, v(-0.2, 0.35, 1.0), 4.0, 0.9),
        (-6.4, 13.4, v(-0.1, 0.2, 1.0), 4.8, 1.1),
        (12.2, -8.6, v(0.15, -0.2, 1.0), 4.0, 1.0),
        (13.4, -7.2, v(0.2, 0.1, 1.0), 2.8, 0.8),
    ] {
        o.push(ice_spike(cfg, up(x, y, -0.3), d, len, r, 17.0 * x));
    }
    o.extend(shield(&Local::new(up(9.4, -10.4, 1.2), frame(v(0.35, -0.5, 0.75), UP), 1.0), 1.9));
    o.extend(sword(cfg, up(-4.4, -13.4, 0.0), v(-0.2, 0.12, 1.0), 4.6, 12.0));
    o.extend(plain_skull(cfg, up(-13.8, 1.2, 1.1), rot(-10.0, 8.0, -86.0), 0.56, None));
    o.extend(plain_skull(cfg, up(8.4, -13.4, 1.0), rot(-10.0, 8.0, 32.0), 0.54, None));
    o
}

/// Harpoon stumps in the left shoulder and an arrow in the neck.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(3.8, -3.1, 21.5), v(0.68, -0.68, 0.28), 4.8, false);
    o.extend(shaft(cfg, up(4.1, -1.5, 23.0), v(0.9, -0.34, 0.42), 3.0, false));
    o.extend(shaft(cfg, up(-2.2, -3.2, 28.2), v(-0.85, -0.5, 0.3), 3.0, true));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = waste(cfg);
    scene.push(glacier());
    scene.extend(icicles(cfg));
    scene.extend(mammoth(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [22.0, -12.0];
    pose.head.2 = 32.0;
    pose.holes = vec![(-1.0, 0, 0.66, 1.0), (-1.0, 1, 0.5, 1.2), (-1.0, 2, 0.7, 1.0), (1.0, 0, 0.58, 1.1), (1.0, 2, 0.62, 1.2)];
    dragon(cfg, Color::White, 10443, &pose, Style::Rocky, &scene, &scars(cfg))
}
