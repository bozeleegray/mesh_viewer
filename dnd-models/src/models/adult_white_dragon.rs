//! Adult White Dragon (#1042), Huge, on the 50 mm base: `kits::great_dragon` with the white dragon's head. It stands in the snow with a
//! forefoot on a block of ice in which it keeps a warrior it has frozen; the skeleton of a mammoth lies before it.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::{bezier_tube, bone, plain_skull, rib};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::cask;
use crate::kits::dragon_peaks::{icicle, round_shield, snow};
use crate::kits::elemental::crystal_cluster;
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::grick::sword_ops;
use crate::kits::place::Local;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{Built, Cfg, Result};

/// Block of ice under the raised foot; the warrior's skull, hand and sword have thawed out of its front.
fn block(cfg: &Cfg) -> Vec<Op> {
    let c = up(-5.4, -8.1, 0.0);
    let ice = move |p: V3| {
        let q = p - c;
        let lean = 0.06 * q[2];
        let mut d = (q[0].abs() - 2.9 + lean).max(q[1].abs() - 2.75 + lean);
        // edges broken off at different angles
        for (a, r) in [(38.0f64, 3.55), (131.0, 3.7), (222.0, 3.6), (318.0, 3.45)] {
            let (s, k) = a.to_radians().sin_cos();
            d = d.max(q[0] * k + q[1] * s + 0.1 * q[2] - r);
        }
        // melt runs down the sides
        let flutes = 0.1 * (3.6 * q[0]).sin() + 0.1 * (3.6 * q[1] + 1.0).sin();
        let back = (0.5 * (q[1] - 0.8)).max(0.0);
        (0.85 * (d + flutes)).max(0.8 * (q[2] - 5.6 + back))
    };
    let mut o = vec![add(Func(ice, c + v(-3.4, -3.3, -0.6), c + v(3.4, 3.3, 5.8)), 0.0)];
    let face = c + v(0.5, -2.5, 3.5);
    o.push(sub(Ellipsoid(face - v(0.0, 0.5, 0.2), v(1.75, 1.1, 1.8), M3::ID), 0.25));
    o.extend(plain_skull(cfg, face + v(0.0, 0.1, 0.0), rot(-6.0, 14.0, -12.0), 0.66, None));
    // fingers that reached the air
    for i in 0..3 {
        let a = c + v(-1.9 + 0.55 * i as f64, -2.4, 1.5 + 0.15 * i as f64);
        let r = cfg.r_haft(0.34);
        o.push(add(Cone(a, a + v(0.0, -0.7, 0.35), r, r), 0.06));
        o.push(add(Cone(a + v(0.0, -0.7, 0.35), a + v(0.0, -1.1, -0.2), r, r), 0.06));
    }
    // the sword comes out at the free side
    o.extend(sword_ops(cfg, c + v(5.6, -1.7, 3.0), c + v(-1.6, -1.2, 1.4)));
    for (x, y, z, len) in [(-2.4, -2.55, 5.0, 2.0), (-1.5, -2.65, 5.0, 1.4), (2.3, -2.5, 5.0, 1.7), (2.75, -0.4, 5.0, 2.2), (-2.75, 0.2, 4.6, 2.3)] {
        o.extend(icicle(cfg, c + v(x, y, z), len, 0.5));
    }
    o
}

/// Mammoth: skull with both tusks, ribs standing in the snow, a leg bone.
fn mammoth(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(up(4.2, -13.8, 1.5), rot(10.0, 0.0, 26.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.6, 0.9], [2.0, 1.7, 2.0]), 0.1),
        add(l.ell([0.0, -0.9, 0.1], [1.35, 1.2, 1.6]), 0.5),
        sub(l.ell([0.0, -1.75, 1.1], [0.62, 0.7, 0.5]), 0.15), // the hole of the trunk
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([1.5 * s, -0.7, 0.75], 0.62), 0.12));
        o.push(add(l.ell([1.75 * s, -0.1, 0.0], [0.42, 1.2, 0.42]), 0.2));
        let (a, m, b) = (l.p(0.85 * s, -1.6, -0.6), l.p(2.6 * s, -4.6, -1.0), l.p(1.6 * s, -4.4, 3.0));
        o.extend(bezier_tube(a, m, b, 0.72, cfg.r_haft(0.4), 12, 0.05));
    }
    for (i, r) in [2.5, 2.9, 2.7, 2.2].into_iter().enumerate() {
        let c = up(8.6 + 1.0 * i as f64, -12.6 + 0.9 * i as f64, 0.0);
        let across = v(-0.7, -0.72, 0.0).unit();
        let m = M3([across, UP, across.cross(UP)]);
        for (a0, a1) in [(-0.1, 1.3), (3.24, 1.84)] {
            o.extend(rib(cfg, c, m, r, a0, a1, 0.5));
        }
    }
    o.extend(bone(cfg, up(-3.4, -14.4, 0.95), up(-0.4, -16.4, 0.95), 0.55, 1.0));
    o
}

fn waste(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![snow(ADULT, 10451)];
    let mut rng = Rng::new(10452);
    for (x, y, lean, n, len, r) in [
        (-13.6, 7.4, v(-0.35, 0.25, 1.0), 7, (6.0, 9.6), (0.85, 1.25)),
        (-15.4, -0.6, v(-0.4, 0.0, 1.0), 5, (3.4, 5.6), (0.7, 1.0)),
        (-8.8, 14.2, v(-0.1, 0.4, 1.0), 5, (3.6, 5.8), (0.7, 1.0)),
        (-12.6, -9.4, v(-0.3, -0.25, 1.0), 4, (2.4, 3.8), (0.62, 0.9)),
    ] {
        o.extend(crystal_cluster(cfg, up(x, y, 0.3), lean, &mut rng, n, len, r));
    }
    // a cask of the warrior's stores, sunk into the snow
    o.extend(cask(up(-15.0, -5.7, 0.9), up(-11.4, -4.5, 1.1), 1.2));
    // the warrior's shield, half under the snow, and what else has blown in
    o.extend(round_shield(cfg, up(-8.6, -14.2, 1.1), v(-0.25, -0.5, 0.8), 2.3));
    for (x, y, r) in [(-11.0, 3.2, 1.3), (-10.6, -4.6, 1.0), (11.6, -5.4, 0.9)] {
        o.push(add(Sphere(up(x, y, 0.1), r), 0.6));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = waste(cfg);
    scene.extend(block(cfg));
    scene.extend(mammoth(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [18.0, -14.0];
    pose.head.2 = 30.0;
    dragon(cfg, Color::White, 10450, &pose, Style::Rocky, &scene, &[])
}
