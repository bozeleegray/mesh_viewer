//! Adult Blue Dragon (#1034), Huge, on the 50 mm base: `kits::great_dragon` with the blue dragon's head. It stands in the desert with
//! a forefoot on the stump of an obelisk, whose top lies in the sand before it; lightning has left glass in the ground.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::{bone, plain_skull, rib};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{amphora, fulgurite, sand};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::place::{frame, Local};
use crate::sdf::{add, sub, Cuboid, Func, Op};
use crate::{Built, Cfg, Result};

/// Carved signs on a flat face: l.c is the middle of the face, x runs along it, z up it, -y out of it. h: half the height.
fn signs(l: &Local, h: f64) -> Vec<Op> {
    let cut = |a: [f64; 2], b: [f64; 2]| sub(l.cone([a[0], -0.05, a[1]], [b[0], -0.05, b[1]], 0.25, 0.25), 0.04);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(cut([1.75 * s, -h], [1.75 * s, h]));
    }
    // sun disc over water
    o.push(sub(l.ell([0.0, -0.1, 0.55 * h], [0.75, 0.42, 0.75]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(cut([1.1 * s, 0.55 * h], [1.2 * s, 0.2 * h]));
        let z = -0.45 * h + 0.4 * s;
        let p = [[-1.2, z], [-0.6, z + 0.45], [0.0, z], [0.6, z + 0.45], [1.2, z]];
        o.extend(p.windows(2).map(|w| cut(w[0], w[1])));
    }
    o
}

/// The stump under the raised foot, and the upper part with its pyramid, half sunk in the sand.
fn obelisk() -> Vec<Op> {
    let mut o = vec![
        add(Cuboid(up(-5.4, -8.1, 0.2), v(3.3, 3.2, 1.0), 0.15, M3::ID), 0.0),
        // level under the foot, broken behind it
        add(
            Func(
                |p: V3| {
                    let q = p - up(-5.4, -8.1, 0.0);
                    let side = q[0].abs().max(q[1].abs()) - (2.72 - 0.03 * q[2]);
                    let back = (0.4 * (q[1] - 0.4)).max(0.0) * (0.6 + 0.4 * (2.1 * q[0]).sin());
                    (0.9 * side).max(0.75 * (q[2] - 5.6 + back))
                },
                up(-8.3, -11.0, -0.5),
                up(-2.5, -5.2, 5.8),
            ),
            0.05,
        ),
    ];
    o.extend(signs(&Local::new(up(-5.4, -10.75, 3.0), M3::ID, 1.0), 1.75));
    o.extend(signs(&Local::new(up(-2.74, -8.1, 3.0), rot(0.0, 0.0, 90.0), 1.0), 1.75));

    // z of this frame runs to the point of the pyramid
    let (a, b) = (up(0.4, -16.0, 1.5), up(11.6, -12.9, 1.2));
    let m = frame(b - a, UP) * rot(0.0, 0.0, 9.0);
    let len = (b - a).len();
    let e = v(2.9, 2.9, 2.9);
    o.push(add(
        Func(
            move |p: V3| {
                let q = m.inv(p - a);
                let w = (2.05 - 0.04 * q[2]).min(0.8 * (len - q[2]));
                let broken = 0.35 * (1.9 * q[0]).sin() + 0.3 * (2.3 * q[1] + 1.0).sin();
                (0.78 * (q[0].abs().max(q[1].abs()) - w)).max(broken - q[2])
            },
            a.min(b) - e,
            a.max(b) + e,
        ),
        0.05,
    ));
    // the upper face of the fallen part
    let n = m.0[1];
    let along = m.0[2];
    let l = Local::new(a + along * 4.6 + n * 1.88, M3([along.cross(n), -n, along]), 0.9);
    o.extend(signs(&l, 2.6));
    o
}

fn desert(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(ADULT, 24.0)];
    for (i, (x, y, h, lean)) in [(-12.6, 9.0, 9.6, v(-0.6, 0.8, 0.0)), (-15.0, 4.6, 6.4, v(-0.8, 0.2, 0.0)), (-9.4, 13.2, 6.8, v(0.3, 0.9, 0.0))].into_iter().enumerate() {
        o.extend(fulgurite(cfg, up(x, y, 0.2), lean, h, 10340 + i as u64));
    }
    // the ribs of a pack animal
    for (i, r) in [2.0, 2.4, 2.3, 1.9].into_iter().enumerate() {
        let c = up(-14.6 + 0.75 * i as f64, -4.0 - 1.7 * i as f64, 0.0);
        let across = v(0.92, 0.4, 0.0).unit();
        let m = M3([across, UP, across.cross(UP)]);
        for (a0, a1) in [(-0.1, 1.35), (3.24, 1.79)] {
            o.extend(rib(cfg, c, m, r, a0, a1, 0.5));
        }
    }
    o.extend(bone(cfg, up(-10.6, -12.6, 0.8), up(-7.4, -13.8, 0.8), 0.45, 0.8));
    for (x, y, s, t) in [(-4.0, -14.8, 0.64, -14.0), (-6.4, -16.2, 0.6, 24.0), (11.6, -6.6, 0.6, 62.0)] {
        o.extend(plain_skull(cfg, up(x, y, 1.1), rot(-12.0, 9.0, t), s, None));
    }
    o.extend(amphora(cfg, &Local::new(up(-14.2, 0.6, 0.7), rot(58.0, 0.0, -64.0), 0.86)));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = desert(cfg);
    scene.extend(obelisk());
    let mut pose = adult_pose();
    pose.head.1 = [12.0, 12.0];
    pose.head.2 = 32.0;
    dragon(cfg, Color::Blue, 10341, &pose, Style::Earth, &scene, &[])
}
