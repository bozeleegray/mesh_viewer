//! Gummy Bear, Large, 50 mm base: a brown bear's worth of cherry gelatin, set in no mold anyone remembers making. It
//! rears up to roar with its forepaws spread. Everything it has swallowed is still in there: a sword stands out of its
//! back, a shield is stuck fast in its belly and a skeletal hand is reaching out of its flank.
//!
//! Built from the confectionery kit (`candy.py`, #481): rounded, glossy masses that sag into one another, with a soft
//! mold seam up the sides, stubby claws and drips under the arms.
//!
//! Base: piped frosting, a slumped puddle of gelatin, sugar cubes and sprinkles. Original design. Stand-in stat block:
//! Brown Bear.
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy;
use crate::kits::common::Blade;
use crate::kits::limbs::limb;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4817;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let rf = |r| cfg.r_feature(r);
    let zz = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut ops = vec![
        add(Ellipsoid(zz(0.0, 2.6, 9.4), v(9.0, 7.8, 8.0), M3::ID), 0.0),
        add(Ellipsoid(zz(0.0, 1.4, 17.6), v(7.6, 6.6, 7.2), M3::ID), 3.0),
        add(Ellipsoid(zz(0.0, -1.6, 10.6), v(6.4, 5.4, 6.4), M3::ID), 2.0),
        add(Sphere(zz(0.0, 10.2, 6.0), 2.2), 0.9),
    ];
    for sx in [-1.0, 1.0] {
        ops.extend([
            add(limb(&[zz(sx * 5.4, 1.5, 6.6), zz(sx * 8.0, -2.4, 4.6), zz(sx * 8.2, -5.2, 2.6)], &[5.0, 4.2, 3.2], 6), 1.4),
            add(Ellipsoid(zz(sx * 8.4, -7.2, 2.4), v(3.4, 4.6, 2.5), rot(0.0, 0.0, sx * 10.0)), 1.2),
        ]);
        let arm = vec![zz(sx * 5.6, 0.6, 20.0), zz(sx * 11.6, -1.6, 20.4 + sx * 1.0), zz(sx * 14.0, -7.4, 23.6 + sx * 1.6)];
        ops.extend([
            add(limb(&arm, &[4.0, 3.2, 2.9], 8), 1.6),
            add(Ellipsoid(arm[2] + v(0.0, -0.6, 0.4), v(3.0, 2.5, 3.0), M3::ID), 0.9),
        ]);
        // paw claws
        for (_, a) in [-0.75f64, -0.25, 0.25, 0.75].into_iter().enumerate() {
            let p = arm[2] + v(a * 2.9, -1.9, 1.9 - 1.1 * a.abs());
            ops.extend([
                add(Sphere(p, 1.0), 0.5),
                add(
                    Tube::new(&[p, p + v(a * 0.5, -1.7, 0.7), p + v(a * 0.6, -2.9, -0.4)], &[0.75, 0.6, cfg.tip(0.18)], false),
                    0.15,
                ),
            ]);
            let q = zz(sx * 8.4 + a * 3.4 + sx * 0.7, -10.9 + 0.9 * a.abs(), 1.7);
            ops.extend([add(Sphere(q, 1.05), 0.5), add(Cone(q, q + v(a * 0.3, -1.7, -0.45), 0.7, cfg.tip(0.2)), 0.12)]);
        }
        ops.push(sub(Ellipsoid(arm[2] + v(0.0, -3.6, -0.7), v(1.3, 0.7, 1.0), M3::ID), 0.5)); // palm hollow

        // drips under the arms
        for (t, l) in [(0.35, 3.4), (0.62, 2.2)] {
            let b = arm[0] + (arm[1] - arm[0]) * (0.4 + t) + v(0.0, 0.0, -2.4);
            ops.extend([add(Cone(b, b - UP * l, 1.15, 0.5), 0.9), add(Sphere(b - UP * l, 0.75), 0.4)]);
        }
    }
    // head
    let r = rot(-14.0, 0.0, 8.0);
    let hc = zz(0.2, -2.6, 27.4);
    let pp = |x: f64, y: f64, z: f64| hc + r * v(x, y, z);
    let ee = |q: V3, e: V3, m: M3| Ellipsoid(pp(q[0], q[1], q[2]), e, r * m);
    ops.extend([
        add(ee(v(0.0, 0.4, 0.4), v(5.3, 4.9, 4.8), M3::ID), 1.8),
        add(ee(v(0.0, -4.6, -0.3), v(2.7, 3.0, 1.75), M3::ID), 1.0),
        add(ee(v(0.0, -7.1, 0.75), v(1.25, 0.85, 0.85), M3::ID), 0.25),
        add(ee(v(0.0, -3.4, -3.9), v(2.35, 3.0, 1.2), rot(24.0, 0.0, 0.0)), 0.8),
        sub(ee(v(0.0, -5.2, -2.2), v(1.9, 3.4, 1.15), rot(12.0, 0.0, 0.0)), 0.35),
        add(ee(v(0.0, -4.2, -3.05), v(1.0, 2.2, 0.5), rot(24.0, 0.0, 0.0)), 0.2),
    ]);
    for sx in [-1.0, 1.0] {
        ops.extend([
            add(Sphere(pp(sx * 4.0, 1.0, 4.0), 2.1), 0.7),
            sub(Ellipsoid(pp(sx * 4.15, -0.75, 4.25), v(1.2, 0.8, 1.2), r), 0.35),
            add(ee(v(sx * 1.95, -3.75, 1.75), v(0.95, 0.75, 1.0), M3::ID), 0.12),
            sub(Sphere(pp(sx * 1.95, -4.65, 1.85), 0.42), 0.1),
            add(
                Tube::new(&[pp(sx * 0.9, -4.0, 2.4), pp(sx * 2.0, -3.9, 3.2), pp(sx * 3.2, -3.0, 3.2)], &[0.55, 0.7, 0.5], false),
                0.35,
            ),
            sub(Sphere(pp(sx * 0.5, -7.85, 0.75), 0.28), 0.08),
        ]);
        for (x, l) in [(1.35, 1.9), (0.6, 1.0)] {
            ops.extend([
                add(Cone(pp(sx * x, -6.5, -1.35), pp(sx * x, -6.7, -1.35 - l), 0.5, cfg.tip(0.15)), 0.12),
                add(Cone(pp(sx * x, -5.7, -4.3), pp(sx * x, -6.2, -4.3 + 0.8 * l), 0.5, cfg.tip(0.15)), 0.12),
            ]);
        }
    }
    // what it swallowed: shield, sword, hand
    let (sc, sn) = (zz(-2.4, -6.9, 11.4), v(-0.35, -1.0, 0.12).unit());
    let bb = basis(sn, UP);
    ops.extend([
        add(candy::marshmallow(sc, sn, 3.9, 0.75, 0.3), 0.25),
        add(Ring(sc + sn * 0.7, sn.unit(), 3.55, 0.45), 0.08),
        add(Sphere(sc + sn * 0.5, 1.2), 0.1),
    ]);
    for a in (0..8).map(f64::from) {
        let d = bb.0[0] * (a * PI / 4.0).cos() + bb.0[1] * (a * PI / 4.0).sin();
        ops.push(add(Cone(sc + sn * 0.75 + d * 1.2, sc + sn * 0.75 + d * 3.4, 0.33, 0.33), 0.05));
    }
    let (sw, sd) = (zz(3.4, 5.6, 21.0), v(0.42, 0.5, 0.85).unit());
    let side = sd.cross(v(0.3, 1.0, 0.0)).unit();
    ops.extend([
        add(Blade::new(&[sw, sw + sd * 6.2], &[1.05, 1.05], 0.9, side.cross(sd)), 0.35),
        add(Cone(sw + sd * 6.2 - side * 2.1, sw + sd * 6.2 + side * 2.1, 0.55, 0.55), 0.1),
        add(Cone(sw + sd * 6.2, sw + sd * 9.2, 0.5, 0.5), 0.08),
        add(Sphere(sw + sd * 9.6, 0.85), 0.1),
    ]);
    let (ha, hd) = (zz(8.4, 1.8, 12.4), v(1.0, -0.25, 0.45).unit());
    ops.extend([
        add(Cone(ha - hd, ha + hd * 2.4 + v(0.0, 0.4, 0.0), rf(0.42), rf(0.42)), 0.3),
        add(Cone(ha - hd, ha + hd * 2.4 - v(0.0, 0.4, 0.0), rf(0.42), rf(0.42)), 0.3),
        add(Ellipsoid(ha + hd * 3.0, v(0.8, 0.95, 0.6), M3::ID), 0.1),
    ]);
    for a in linspace(-0.75, 0.75, 4) {
        let d = (hd + v(0.0, a, 0.1)).unit();
        let q = ha + hd * 3.1 + v(0.0, a * 0.8, 0.0);
        ops.push(add(Tube::new(&[q, q + d * 1.4, q + d * 2.3 + v(-0.1, 0.0, -0.7)], &[0.4, 0.38, 0.33], false), 0.06));
    }
    let f = candy::figure_field(cfg, &ops, h, 0.14);
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.7, 1.0)];
    ground.extend(
        [(0.0, -3.0, 12.5, 10.5), (-10.5, 4.0, 5.0, 4.6), (6.0, 9.0, 7.0, 5.0), (1.0, -13.4, 3.2, 2.4)]
            .into_iter()
            .map(|(x, y, a, b)| add(Ellipsoid(zz(x, y, 0.6), v(a, b, 0.85), M3::ID), 0.5))
            .collect::<Vec<_>>(),
    );
    for (x, y, z, a, e) in [
        (-16.0, -9.0, 1.9, 20.0, 1.9),
        (-17.4, -4.6, 1.7, 50.0, 1.6),
        (-16.2, -7.0, 5.0, 35.0, 1.6),
        (15.6, 11.0, 1.9, 10.0, 1.9),
    ] {
        ground.push(add(candy::sugar(Cuboid(zz(x, y, z), v(e, e, e), 0.25, rot(0.0, 0.0, a)), SEED, 0.09, 0.42), 0.05));
    }
    ground.extend(candy::sprinkles(
        cfg,
        h,
        r_top,
        60,
        SEED,
        &[(0.0, -2.0, 13.0), (-16.4, -7.0, 5.0), (15.6, 11.0, 3.2), (6.0, 9.0, 7.0), (-10.5, 4.0, 5.0)],
        0.7,
    ));
    Ok(candy::assemble(cfg, dd, SEED, vec![f], &ground, 0.12)?.into())
}
