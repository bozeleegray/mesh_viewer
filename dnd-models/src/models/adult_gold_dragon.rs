//! Adult Gold Dragon (#1038), Huge, on the 50 mm base: `kits::great_dragon` with the gold dragon's head. It stands in a meadow with a
//! forefoot on an altar with two suns, where people have left a sheaf, a flame and a knight's sword and shield.
use crate::bases::Style;
use crate::geom::{rot, v, V3};
use crate::kits::bones::sword;
use crate::kits::deer::grass;
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{curve, hoop, round, tongue, Local};
use crate::kits::great_dragon::{adult_pose, build as dragon, up};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Altar under the right forefoot, whose toes hang over its front edge; a bowl with a flame at its far end.
fn altar(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(-5.6, -8.4, -0.1), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 2.8], [4.7, 2.05, 2.7], 0.12), 0.05),
        add(l.cuboid([0.0, 0.0, 0.5], [5.1, 2.5, 0.55], 0.15), 0.1),
        add(l.cuboid([0.0, 0.0, 5.05], [5.1, 2.35, 0.55], 0.2), 0.1),
    ];
    for x in [-3.0, 3.0] {
        o.push(add(l.disc([x, -1.8, 2.8], [x, -2.4, 2.8], 0.85, 0.75, 0.12), 0.04));
        for a in round(10, 0.0) {
            let (s, c) = a.sin_cos();
            o.push(add(l.cone([x + 1.05 * s, -2.05, 2.8 + 1.05 * c], [x + 1.6 * s, -2.05, 2.8 + 1.6 * c], 0.27, 0.2), 0.04));
        }
    }
    let b = Local(l.p(-3.5, 0.0, 5.5), rot(0.0, 0.0, 0.0), 1.0);
    o.push(add(b.disc([0.0, 0.0, 0.0], [0.0, 0.0, 1.3], 0.7, 1.35, 0.12), 0.08));
    o.push(sub(b.disc([0.0, 0.0, 0.9], [0.0, 0.0, 1.6], 0.75, 0.95, 0.08), 0.06));
    for (x, y, h, r) in [(0.0, 0.0, 3.2, 0.62), (-0.5, 0.2, 2.1, 0.45), (0.45, -0.25, 2.3, 0.45)] {
        o.push(tongue(cfg, b.p(x, y, 0.8), v(0.35 - 0.5 * x, 0.2, 0.0), h, r));
    }
    o
}

/// Sheaf of wheat standing at c, tied round the middle.
fn sheaf(cfg: &Cfg, c: V3) -> Vec<Op> {
    let mut o = vec![add(Cone(c, c + v(0.0, 0.0, 5.6), 1.0, 0.85), 0.1)];
    let n = cfg.choose(12, 8);
    for (i, a) in round(n, 0.2).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let z = 6.6 + 0.7 * (2.3 * i as f64).sin();
        let line = [c + d * 1.5, c + d * 0.95 + v(0.0, 0.0, 3.2), c + d * 1.75 + v(0.0, 0.0, z)];
        o.push(add(curve(&line, &[cfg.r_haft(0.42)]), 0.08));
        // the ear nods outward
        let e = line[2];
        o.push(add(Cone(e, e + d * 0.6 + v(0.0, 0.0, 1.3), 0.62, cfg.r_feature(0.35)), 0.06));
    }
    o.push(add(hoop(c + v(0.0, 0.0, 3.1), v(0.0, 0.0, 1.0), 1.3, 0.36), 0.08));
    o.push(add(Sphere(c + v(0.3, -1.6, 3.1), 0.55), 0.1));
    o
}

/// Flower with six petals on a stem, turned toward the front.
fn flower(cfg: &Cfg, x: f64, y: f64, z: f64) -> Vec<Op> {
    let l = Local(up(x, y, z), rot(38.0, 0.0, 9.0 * x), 1.0);
    let mut o = vec![add(curve(&[up(x + 0.4, y + 0.3, -0.3), up(x + 0.3, y + 0.5, 0.6 * z), l.c], &[cfg.r_haft(0.4)]), 0.08)];
    for a in round(6, 0.0) {
        let turn = rot(0.0, 0.0, a.to_degrees());
        o.push(add(l.ell_r([0.85 * a.cos(), 0.85 * a.sin(), 0.05], [0.62, 0.42, cfg.pick(0.3, 0.42)], turn), 0.05));
    }
    o.push(add(l.sphere([0.0, 0.0, 0.2], 0.48), 0.04));
    o
}

/// The meadow with the knight's sword and shield.
fn meadow(cfg: &Cfg) -> Vec<Op> {
    let mut o = sword(cfg, up(-8.6, -14.4, 0.35), v(1.0, -0.05, 0.0), 9.0, 0.0);
    // round shield, its face up and forward
    let l = Local(up(8.6, -13.0, 0.75), rot(14.0, -8.0, 0.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.75], [0.0, 0.0, 0.2], 2.6, 2.6, 0.15), 0.05));
    o.push(add(Ellipsoid(l.p(0.0, 0.0, 0.1), v(2.3, 2.3, 0.6), l.r), 0.05));
    o.push(add(hoop(l.p(0.0, 0.0, 0.2), l.dir(0.0, 0.0, 1.0), 2.35, 0.3), 0.05));
    o.push(add(l.sphere([0.0, 0.0, 0.5], 0.75), 0.08));
    for a in round(8, 0.2) {
        o.push(add(l.sphere([1.65 * a.cos(), 1.65 * a.sin(), 0.42], 0.27), 0.05));
    }
    o.extend(sheaf(cfg, up(-14.4, -3.6, -0.2)));
    for (x, y, z) in [(-12.8, 6.4, 4.2), (-14.8, 4.6, 3.0), (-10.6, 9.4, 3.6), (-13.4, 9.6, 2.6), (-8.4, 12.6, 3.2), (3.4, -11.6, 2.4), (-13.8, -10.0, 2.8)] {
        o.extend(flower(cfg, x, y, z));
    }
    let mut rng = Rng::new(10381);
    for (x, y) in [(-11.8, 8.0), (-15.8, 6.6), (-9.6, 11.4), (-6.2, 14.8), (-15.6, 0.6), (-15.0, -8.6), (2.0, -12.0), (12.4, -10.4)] {
        o.extend(grass(cfg, up(x, y, -0.2), &mut rng));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut pose = adult_pose();
    pose.head.1 = [8.0, -8.0];
    pose.head.2 = 16.0;
    let mut scene = altar(cfg);
    scene.extend(meadow(cfg));
    dragon(cfg, Color::Gold, 10380, &pose, Style::Earth, &scene, &[])
}
