//! Ancient Silver Dragon (#1041), Gargantuan, on the 50 mm base: `kits::great_dragon` with the silver dragon's head. It sits on the
//! highest crag of a range, banks of cloud below it; a knight has left sword, shield and wreath at its feet in thanks.
use crate::bases::Style;
use crate::geom::{rot, v, UP};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::shaft;
use crate::kits::dragon_peaks::{cloud, fir, round_shield};
use crate::kits::folk::{boulder, hoop, round};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, pillar, up, TOWER};
use crate::kits::grick::sword_ops;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::sdf::{add, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Slate that splits along slanting joints, with ledges; level at the rim.
fn crag() -> Op {
    let [r0, top] = TOWER;
    let rough = Noise3::new(2.6, 10431);
    pillar(
        move |r, a, z| {
            let (x, y) = (r * a.sin(), -r * a.cos());
            // flat faces: the wall is a polygon that turns a little from ledge to ledge
            let level = ((z + 0.35 * x) / 3.2).floor();
            let n = 7.0;
            let w = std::f64::consts::TAU / n;
            let b = a + 0.45 * level;
            let face = b - w * (b / w).round();
            let flat = 0.93 / face.cos().max(0.8);
            let rise = (z + 0.35 * x) / 3.2 - level;
            let ledge = 0.4 * (1.0 - rise); // each layer steps back upward
            let split = 0.24 * (1.0 - ((face.abs() - 0.2).abs() / 0.05).min(1.0));
            let worn = 0.28 * rough.at(v(x, y, z));
            let calm = ((top - z) / 1.6).clamp(0.0, 1.0); // the feet need an even rim
            let edge = r0 + 0.05 * (top - z) + calm * (r0 * (flat - 0.97) + ledge - split + worn);
            (0.6 * (r - edge)).max(z - top)
        },
        r0 + 2.2,
    )
}

/// Lower peaks that stand out of the cloud, and firs that hold on to them.
fn peaks(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, r, h)) in [(-11.6, 5.4, 2.4, 5.2), (-12.6, -3.0, 2.0, 3.6), (-7.2, 12.0, 1.9, 3.4), (10.8, -8.0, 1.9, 3.0), (-4.8, -12.0, 2.2, 2.5)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.2), v(r, 0.9 * r, h), rot(5.0, -6.0, 63.0 * i as f64), 10432 + i as u64), 0.12));
    }
    o.extend(fir(cfg, up(-11.6, 5.4, 4.8), 6.6, v(-0.9, 0.5, 0.0), false, 10437));
    o.extend(fir(cfg, up(-12.7, -3.0, 3.2), 5.2, v(-0.8, 0.3, 0.0), false, 10438));
    o
}

fn clouds() -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (p, r)) in [
        (vec![(-14.6, -7.0, 0.6), (-10.6, -11.0, 1.0), (-7.4, -14.2, 0.8), (-2.4, -15.8, 0.4)], 1.7),
        (vec![(4.6, -15.6, 0.3), (7.6, -14.0, 0.7), (10.6, -11.6, 0.9), (13.2, -8.4, 0.4)], 1.4),
        (vec![(-14.8, -0.4, 0.5), (-14.6, 3.0, 0.9), (-13.8, 7.6, 0.9), (-10.2, 11.8, 0.4)], 1.6),
        (vec![(-7.0, 14.6, 0.4), (-2.8, 14.4, 0.8), (2.6, 14.8, 0.7), (7.6, 13.6, 0.4)], 1.4),
        (vec![(-9.2, -7.4, 0.8), (-8.6, -4.8, 1.3), (-9.0, 0.4, 1.0)], 1.3),
    ]
    .into_iter()
    .enumerate()
    {
        let q: Vec<_> = p.into_iter().map(|(x, y, z)| up(x, y, z)).collect();
        o.extend(cloud(&q, r, 10440 + i as u64));
    }
    o
}

/// Before the crag: a sword driven into a rock, a wreath over its hilt, a shield leaning on it.
fn thanks(cfg: &Cfg) -> Vec<Op> {
    let c = up(2.4, -11.6, 0.0);
    let mut o = vec![add(boulder(c + UP * 0.3, v(3.0, 2.0, 2.0), rot(0.0, 0.0, 14.0), 10446), 0.12)];
    let hilt = c + v(-0.4, -0.1, 9.0);
    o.extend(sword_ops(cfg, hilt, c + v(-0.4, 0.3, 1.2)));
    // the wreath hangs from the grip in front of the guard
    let w = hilt - UP * 2.0 + v(0.0, -0.75, -0.75);
    let axis = v(0.0, -0.9, 0.44).unit();
    let r = 1.35;
    o.push(add(hoop(w, axis, r, cfg.r_feature(0.4)), 0.06));
    let (x, y) = (v(1.0, 0.0, 0.0), axis.cross(v(1.0, 0.0, 0.0)));
    for (i, a) in round(14, 0.1).enumerate() {
        let d = x * a.cos() + y * a.sin();
        let along = y * a.cos() - x * a.sin();
        // leaves in turn to the inside and the outside
        let s = if i % 2 == 0 { 1.0 } else { -0.7 };
        let m = frame((along + d * (0.6 * s)).unit(), axis);
        o.push(add(Ellipsoid(w + d * (r + 0.3 * s) + axis * 0.2, v(0.36, 0.34, 0.68), m), 0.05));
        if i % 4 == 0 {
            o.push(add(Sphere(w + d * r + axis * 0.5, 0.32), 0.05));
        }
    }
    o.extend(round_shield(cfg, c + v(1.9, -1.4, 1.3), v(0.35, -0.75, 0.55), 2.0));
    o
}

/// Snow in the hollows of the rock.
fn ledges() -> Vec<Op> {
    [(-26.0, 9.0, 1.3), (22.0, 8.4, 1.1), (-48.0, 6.8, 1.2), (-80.0, 8.6, 1.4), (-8.0, 3.4, 1.4)]
        .map(|(deg, z, r)| add(Ellipsoid(on_tower(deg, 0.35, z), v(r, 0.6, 0.45), rot(0.0, 0.0, deg)), 0.2))
        .into()
}

/// Broken lances from old wars in the right shoulder.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(-3.8, -3.0, 21.6), v(-0.72, -0.62, 0.3), 3.6, false);
    o.extend(shaft(cfg, up(-4.1, -1.6, 23.0), v(-0.9, -0.3, 0.4), 2.8, false));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = vec![crag()];
    scene.extend(ledges());
    scene.extend(peaks(cfg));
    scene.extend(clouds());
    scene.extend(thanks(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [30.0, -10.0];
    pose.head.2 = 14.0;
    pose.holes = vec![(-1.0, 1, 0.62, 1.0), (1.0, 2, 0.6, 1.0)];
    dragon(cfg, Color::Silver, 10430, &pose, Style::Rocky, &scene, &scars(cfg))
}
