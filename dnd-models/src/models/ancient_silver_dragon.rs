//! Ancient Silver Dragon (#1041), Gargantuan, on the 50 mm base: `kits::great_dragon` with the silver dragon's head. It perches on the
//! last standing column of a temple in the mountains; drums, a lintel and the head of a statue lie in the snow.
use crate::bases::Style;
use crate::geom::{linspace, rot, v, M3, UP};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{fluted, shaft, shield, snow};
use crate::kits::folk::{face, hoop, Mouth};
use crate::kits::great_dragon::{ancient_pose, build as dragon, pillar, up, ANCIENT, TOWER};
use crate::kits::place::{frame, Local};
use crate::sdf::{add, sub, Cuboid, Op};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// The column: three fluted drums on a molded foot, a plain ring at the rim for the feet.
fn column() -> Op {
    let [r0, top] = TOWER;
    pillar(
        move |r, a, z| {
            let n = 22.0;
            let u = 2.0 * ((a / TAU + 0.5) * n).fract() - 1.0;
            let mut edge = r0 + 0.06 * (top - z);
            if z < 0.9 {
                edge += 0.9;
            } else if z < 1.8 {
                edge += 0.9 * (1.0 - ((z - 1.35) / 0.45).powi(2)).max(0.0).sqrt() * 0.7;
            } else if z < top - 1.1 {
                edge -= 0.42 * (1.0 - u * u);
                // joints between the drums
                let joint = (z - 4.9).abs().min((z - 8.0).abs());
                edge -= 0.3 * (1.0 - joint / 0.28).max(0.0);
            }
            (0.75 * (r - edge)).max(z - top)
        },
        r0 + 2.0,
    )
}

/// Head of a statue with a laurel wreath, looking up out of the snow.
fn statue(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(up(3.8, -12.2, 1.9), rot(-34.0, 6.0, 16.0), 1.15);
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, 0.0), (0.4, 0.5), 0.0);
    // hair in short locks, the wreath over it
    o.push(add(l.ell([0.0, 0.35, 0.95], [1.98, 2.1, 1.65]), 0.05));
    for x in linspace(-1.3, 1.3, 6) {
        o.push(add(l.tube(&[[x, -1.0, 2.1], [1.05 * x, -1.6, 1.6], [1.1 * x + 0.12, -1.85, 1.1]], &[0.42, 0.42, 0.34]), 0.1));
    }
    o.push(add(hoop(l.p(0.0, 0.2, 1.35), l.dir(0.0, 0.0, 1.0), 2.05 * l.s, 0.34), 0.08));
    for i in 0..14 {
        let a = TAU * (i as f64 + 0.5) / 14.0;
        let (s, c) = a.sin_cos();
        // two rows of leaves that meet over the brow
        let sweep = if s > 0.0 { 40.0 } else { -40.0 };
        let m = rot(0.0, 0.0, a.to_degrees()) * rot(0.0, sweep, 0.0);
        o.push(add(l.ell_r([2.1 * s, 0.2 - 2.15 * c, 1.45], [0.42, 0.36, 0.85], m), 0.05));
    }
    // a crack across the cheek, and the tip of an ear is gone
    o.push(sub(l.tube(&[[0.9, -2.2, 0.9], [1.3, -1.9, -0.1], [1.0, -1.9, -0.8], [1.3, -1.3, -1.7]], &[0.14]), 0.03));
    o
}

fn ruins(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![snow(ANCIENT, 10424)];
    o.push(fluted(up(-13.0, -5.8, 1.3), up(-8.0, -11.4, 1.1), 1.9, 14));
    o.push(fluted(up(-12.2, 5.6, -0.2), up(-12.0, 5.9, 4.4), 2.2, 16));
    // a cap of snow on the standing drum
    o.push(add(crate::sdf::Ellipsoid(up(-12.0, 5.9, 4.3), v(1.9, 1.8, 0.7), M3::ID), 0.2));
    o.extend(statue(cfg));
    // lintel with a row of teeth
    let l = Local::new(up(-6.6, 13.0, 1.0), rot(10.0, 6.0, 28.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [3.4, 1.2, 1.1], 0.12), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 1.1], [3.7, 1.5, 0.4], 0.12), 0.05));
    for x in linspace(-3.0, 3.0, 6) {
        o.push(add(l.cuboid([x, 1.25, 0.45], [0.36, 0.42, 0.5], 0.08), 0.05));
    }
    o.extend(shield(&Local::new(up(10.0, -9.2, 1.4), frame(v(0.5, -0.45, 0.72), UP), 1.0), 2.1));
    for (i, (x, y)) in [(-3.2, -12.8), (-0.8, -14.6), (8.6, -12.6), (-13.6, 0.4)].into_iter().enumerate() {
        o.push(add(Cuboid(up(x, y, 0.5), v(1.0, 0.75, 0.8), 0.15, rot(14.0, 10.0, 31.0 * i as f64)), 0.1));
    }
    o
}

/// A lance broken off in the left shoulder and an arrow beside it.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let mut o = shaft(cfg, up(3.8, -3.1, 21.5), v(0.68, -0.68, 0.28), 4.6, false);
    o.extend(shaft(cfg, up(4.1, -1.5, 23.0), v(0.9, -0.34, 0.4), 3.6, true));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = ruins(cfg);
    scene.push(column());
    let mut pose = ancient_pose();
    pose.head.1 = [26.0, 14.0];
    pose.head.2 = 22.0;
    pose.holes = vec![(-1.0, 1, 0.62, 1.0), (1.0, 2, 0.66, 1.1)];
    dragon(cfg, Color::Silver, 10423, &pose, Style::Rocky, &scene, &scars(cfg))
}
