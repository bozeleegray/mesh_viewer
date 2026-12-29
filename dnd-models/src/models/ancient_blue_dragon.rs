//! Ancient Blue Dragon (#1034), Gargantuan, on the 50 mm base: `kits::great_dragon` with the blue dragon's head. It perches on a pillar
//! of wind-worn sandstone that lightning has struck again and again; a lost caravan lies in the sand below.
use crate::bases::Style;
use crate::geom::{rot, v, UP};
use crate::kits::bones::{bone, plain_skull};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{amphora, fulgurite, sand, shaft, wheel};
use crate::kits::folk::{boulder, curve};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, ANCIENT, TOWER};
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::sdf::{add, Op};
use crate::{Built, Cfg, Result};

/// Sandstone in layers, the soft ones hollowed out by the wind; level at the rim.
fn sandstone() -> Op {
    let [r0, top] = TOWER;
    let rough = Noise3::new(2.2, 10343);
    pillar(
        move |r, a, z| {
            let dip = z + 0.35 * (a + 0.6).sin();
            let layer = 0.3 * (2.4 * dip).sin() + 0.2 * (5.3 * dip + 0.8).sin();
            let bulge = 0.25 * (2.0 * a + 0.5 * z).sin();
            let worn = 0.3 * rough.at(v(r * a.sin(), -r * a.cos(), 2.0 * z));
            let calm = ((top - z) / 1.5).clamp(0.0, 1.0); // the feet need an even rim
            let edge = r0 + 0.06 * (top - z) + calm * (layer + bulge + worn);
            (0.6 * (r - edge)).max(z - top)
        },
        r0 + 2.2,
    )
}

/// Where lightning ran down the front, the stone has melted to cords of glass.
fn scorched(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.4);
    let mut o = Vec::new();
    for p in [
        vec![(-6.0, 11.0), (2.0, 9.6), (-5.0, 8.2), (4.0, 6.6), (-3.0, 5.0), (6.0, 3.2), (0.0, 1.6), (5.0, 0.0)],
        vec![(2.0, 9.6), (15.0, 9.0), (20.0, 8.0)],
        vec![(-3.0, 5.0), (-16.0, 3.8), (-13.0, 2.4), (-24.0, 1.2)],
        vec![(6.0, 3.2), (20.0, 2.4), (17.0, 1.2), (26.0, 0.0)],
    ] {
        let q: Vec<_> = p.into_iter().map(|(deg, z)| on_tower(deg, 0.15, z)).collect();
        // straight pieces, as lightning runs
        o.extend(q.windows(2).map(|w| add(curve(w, &[r + 0.12, r]), 0.1)));
    }
    o
}

fn caravan(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(ANCIENT, -18.0)];
    // wagon wheel, half buried, and a jar
    o.extend(wheel(cfg, &Local::new(up(-10.6, -9.0, 1.6), rot(66.0, 0.0, -48.0), 1.0), 3.2, 8, false));
    o.extend(amphora(cfg, &Local::new(up(5.6, -13.2, 1.0), rot(74.0, 0.0, 100.0), 0.84)));
    for (x, y, z, s, t) in [(-3.4, -12.6, 1.1, 0.58, 12.0), (-0.8, -14.4, 1.0, 0.56, -18.0), (12.0, -8.8, 1.0, 0.56, 50.0), (-13.4, -2.6, 1.0, 0.54, -80.0)] {
        o.extend(plain_skull(cfg, up(x, y, z), rot(-10.0, 8.0, t), s, None));
    }
    o.extend(bone(cfg, up(0.8, -12.0, 0.8), up(3.4, -10.6, 0.8), 0.42, 0.74));
    o.extend(bone(cfg, up(-6.6, -14.0, 0.8), up(-4.2, -15.2, 0.8), 0.42, 0.74));
    for (i, (x, y, h, lean)) in [(-11.8, 8.2, 8.4, v(-0.5, 0.5, 0.0)), (-13.8, 3.8, 5.6, v(-0.6, 0.0, 0.0)), (-7.6, 13.2, 5.4, v(-0.2, 0.6, 0.0))].into_iter().enumerate() {
        o.extend(fulgurite(cfg, up(x, y, 0.2), lean, h, 10350 + i as u64));
    }
    // slabs that have come off the pillar
    for (i, (x, y, r)) in [(7.0, -9.6, 1.3), (12.4, -5.6, 1.1), (-9.4, -5.0, 1.2)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.4 * r, r, 0.6 * r), rot(0.0, 10.0, 52.0 * i as f64), 10360 + i as u64), 0.1));
    }
    o
}

/// Two arrows in the left shoulder and the stump of a lance in the neck.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(3.8, -3.2, 21.4), v(0.7, -0.66, 0.26), 4.2, true);
    o.extend(shaft(cfg, up(4.1, -1.8, 23.0), v(0.86, -0.4, 0.4), 3.8, true));
    o.extend(shaft(cfg, up(-2.2, -3.2, 28.2), v(-0.85, -0.5, 0.0) + UP * 0.3, 3.2, false));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = caravan(cfg);
    scene.push(sandstone());
    scene.extend(scorched(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [18.0, -14.0];
    pose.head.2 = 34.0;
    pose.holes = vec![(-1.0, 0, 0.68, 1.1), (-1.0, 2, 0.5, 1.2), (1.0, 1, 0.6, 1.3), (1.0, 2, 0.74, 0.9)];
    dragon(cfg, Color::Blue, 10342, &pose, Style::Earth, &scene, &scars(cfg))
}
