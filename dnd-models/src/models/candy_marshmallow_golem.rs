//! Toasted Marshmallow Golem, Large, 50 mm base: campfire leftovers stacked into the shape of a giant and told to
//! guard the pantry. Its skin is blistered and split where it stood too near the fire. It carries a tree-branch skewer
//! with a burning marshmallow on the end and wears slabs of chocolate and graham cracker for armor.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::candy;
use crate::kits::undead::{spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// Armor plate of half size e (width, thickness, height): a chocolate bar with raised pillows, or a docked cracker
/// (dots). The columns of m: width, normal, height; n pieces across and up.
fn slab(c: V3, m: M3, e: V3, n: (usize, usize), dots: bool) -> Vec<Op> {
    let mut ops = vec![add(Cuboid(c, e, 0.3, m), 0.1)];
    let (nx, nz) = (n.0 as f64, n.1 as f64);
    for i in 0..n.0 {
        for j in 0..n.1 {
            let x = (2.0 * (i as f64 + 0.5) / nx - 1.0) * e[0] * 0.97;
            let z = (2.0 * (j as f64 + 0.5) / nz - 1.0) * e[2] * 0.97;
            let p = c + m * v(x, e[1], z);
            ops.push(match dots {
                true => sub(Sphere(p + m.0[1] * 0.1, 0.36), 0.05),
                false => add(Cuboid(p, v(0.8 * e[0] / nx, 0.45, 0.8 * e[2] / nz), 0.35, m), 0.04),
            });
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4822;
    let (_, h, r_top) = base_dims(DIAM);
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (n1, n2) = (Arc::new(Noise3::new(2.2, SEED)), Arc::new(Noise3::new(0.8, SEED + 1)));
    let bumps = Arc::clone(&n2);
    // blistered patches parted by cracks
    let crust = move |p: V3| {
        let a = n1.at(p);
        let crack = (1.0 - n1.at(p + v(9.0, 0.0, 5.0)).abs() / 0.12).clamp(0.0, 1.0);
        ((a + 0.25) / 0.3).clamp(0.0, 1.0) * (0.12 * n2.at(p) + 0.16 * crack) + 0.06 * a
    };
    let mallow =
        |c: V3, axis: V3, r: f64, hh: f64| Displace(candy::marshmallow(c, axis, r, hh, 0.55 * r.min(hh)), crust.clone(), 0.45);
    let (head, fist_r, fist_l) = (at(0.2, -1.6, 27.2), at(-13.6, -8.4, 23.4), at(13.4, -6.4, 11.4));
    let mut ops: Vec<Op> = [
        (at(0.0, 1.2, 12.6), v(0.05, 0.02, 1.0), 6.6, 3.6),
        (at(0.0, 0.8, 19.0), v(-0.06, -0.05, 1.0), 7.4, 3.9),
        (head, v(0.04, -0.14, 1.0), 4.9, 3.9),
        (at(-4.4, -2.6, 7.6), v(0.12, 0.35, 1.0), 3.6, 3.1),
        (at(-5.0, -5.0, 2.7), v(0.0, 0.1, 1.0), 4.1, 2.8),
        (at(4.4, 3.4, 7.6), v(-0.12, -0.3, 1.0), 3.6, 3.1),
        (at(5.0, 5.2, 2.7), UP, 4.1, 2.8),
        (at(-9.4, 0.2, 21.0), v(1.0, 0.1, 0.25), 3.5, 3.0),
        (at(-13.0, -3.6, 21.4), v(0.5, 1.0, -0.1), 3.1, 3.0),
        (fist_r, v(0.1, 1.0, -0.45), 3.3, 2.4),
        (at(9.2, 0.2, 20.4), v(1.0, -0.1, -0.3), 3.5, 3.0),
        (at(12.6, -2.4, 15.8), v(0.45, -0.5, -1.0), 3.1, 3.0),
        (fist_l, v(0.1, -0.7, -0.8), 3.4, 2.5),
    ]
    .map(|(c, axis, r, hh)| add(mallow(c, axis, r, hh), 0.42))
    .into();

    // face: sagging eyes, a melted mouth with strings across it
    let tilt = rot(8.0, 0.0, 0.0);
    let p = |x: f64, y: f64, z: f64| head + tilt * v(x, y, z);
    for sx in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(p(sx * 1.9, -4.7, 1.0), v(1.0, 1.3, 0.8), rot(0.0, sx * 24.0, 0.0)), 0.3));
        ops.push(add(Sphere(p(sx * 1.85, -4.0, 0.9), 0.62), 0.05));
        let brow = [p(sx * 0.6, -4.75, 1.25), p(sx * 1.9, -4.75, 2.1), p(sx * 3.3, -3.7, 2.1)];
        ops.push(add(Tube::new(&brow, &[0.62, 0.75, 0.55], false), 0.3));
    }
    ops.push(sub(Ellipsoid(p(0.0, -4.6, -1.7), v(2.6, 1.7, 1.15), M3::ID), 0.35));
    for x in [-1.4, 0.1, 1.5] {
        let string = [p(x, -4.55, -0.4), p(x + 0.15, -4.45, -1.7), p(x - 0.1, -4.4, -3.0)];
        ops.push(add(Tube::new(&string, &[0.75, 0.42, 0.8], false), 0.25));
    }
    for (x, y, z, len) in
        [(-9.6, -1.8, 18.2, 3.0), (-12.6, -5.6, 18.8, 4.0), (9.8, -2.4, 17.4, 2.4), (3.6, -5.6, 9.6, 2.2), (-2.0, -5.4, 9.8, 3.0)]
    {
        // drips
        ops.push(add(Cone(at(x, y, z), at(x, y, z - len), 1.2, 0.5), 0.7));
        ops.push(add(Sphere(at(x, y, z - len), 0.8), 0.3));
    }
    // blunt fingers: along the fist, the way they spread, where the last joint bends to
    for (c, d, spread, bend) in [
        (fist_r, v(0.05, -0.75, 0.3).unit(), UP, v(1.8, 0.0, 0.0)),
        (fist_l, v(-0.1, -0.8, -0.6).unit(), v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.2)),
    ] {
        for a in [-1.5, 0.0, 1.5] {
            let q = c + d * 1.8 + spread * a;
            ops.push(add(Tube::new(&[q, q + d * 2.2, q + d * 2.7 + bend], &[1.05, 1.0, 0.85], false), 0.25));
        }
    }

    // armor: chocolate breastplate, cracker shoulder and knee
    let y = rot(-3.0, 0.0, 0.0);
    let front = M3([y.0[0], -y.0[1], y.0[2]]);
    ops.extend(slab(at(0.0, -6.7, 18.6), front, v(4.6, 0.7, 3.7), (4, 3), false));
    for (sx, c) in [(-1.0, at(-9.6, -0.2, 25.0)), (1.0, at(9.6, 0.0, 24.2))] {
        let b = basis(v(sx * 0.42, -0.1, 1.0), v(0.0, 1.0, 0.0));
        ops.extend(slab(c, M3([b.0[0], b.0[2], b.0[1]]), v(4.0, 0.62, 4.0), (4, 4), true));
    }
    ops.extend(slab(at(-4.8, -6.4, 7.6), front, v(2.5, 0.6, 2.7), (3, 3), true));
    ops.push(add(Ring(at(0.0, 1.0, 15.7), UP, 6.9, 0.72), 0.15)); // licorice belt

    // skewer: a peeled branch with a burning marshmallow
    let (h0, d) = (fist_r + v(-0.3, -2.4, 0.0), v(-0.06, -0.22, 1.0).unit());
    let (a, b) = (h0 - d * 15.5, h0 + d * 10.5);
    ops.push(add(taper(&spline(&[a, h0 - d * 6.0 + v(0.3, 0.2, 0.0), h0 + d * 2.0, b], 7), 0.95, 0.8), 0.1));
    ops.push(add(Cone(h0 - d * 7.5, h0 - d * 9.0 + v(-1.8, -0.8, 1.6), 0.6, 0.4), 0.15));
    ops.push(add(Cone(b, b + d * 6.4, 0.7, 0.16), 0.05));
    ops.push(add(mallow(b + d * 1.6, d, 2.5, 2.3), 0.1));
    let mut rng = Rng::new(SEED);
    for i in 0..11 {
        let t = i as f64 * 2.4;
        let o = v(t.cos(), t.sin(), 0.0);
        let p = b + d * rng.uniform(0.2, 2.6) + o * 2.0;
        let len = rng.uniform(3.6, 5.6);
        let flame = [p, p + o * 0.9 + UP * (0.35 * len), p + o * 0.2 + UP * (0.7 * len), p - o * 0.3 + UP * len];
        ops.push(add(taper(&spline(&flame, 4), 1.05, 0.3), 0.35));
    }
    let f = candy::figure_field(cfg, &ops, h, 0.138);

    // campfire: a ring of stones, crossed logs, flames; a fallen cracker
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.7, 1.0)];
    let (fx, fy) = (13.6, -13.2);
    for i in 0..8 {
        let (a, n) = (i as f64 * PI / 4.0, Arc::clone(&bumps));
        let stone = Sphere(at(fx + 3.7 * a.cos(), fy + 3.7 * a.sin(), 0.9), 1.15);
        ground.push(add(Displace(stone, move |p: V3| 0.2 * n.at(p), 0.25), 0.1));
    }
    for a in [0.3_f64, 1.35, 2.4] {
        let o = v(a.cos(), a.sin(), 0.0) * 2.9;
        ground.push(add(rod(at(fx, fy, 1.5) - o, at(fx, fy, 2.0) + o, 0.8), 0.1));
    }
    for i in 0..7 {
        let t = i as f64 * 2.2;
        let o = v(t.cos(), t.sin(), 0.0);
        let (p, len) = (at(fx, fy, 1.8) + o * 1.1, 3.4 + 0.9 * (i % 3) as f64);
        let flame = [p, p + o * 0.6 + UP * (0.4 * len), p + UP * len];
        ground.push(add(taper(&spline(&flame, 5), 1.0, 0.3), 0.35));
    }
    let b = rot(16.0, 10.0, 30.0);
    ground.extend(slab(at(-16.4, 9.4, 1.7), M3([b.0[0], b.0[2], b.0[1]]), v(2.9, 0.62, 2.9), (3, 3), true));
    let clear = [(-5.0, -5.0, 5.5), (5.0, 5.2, 5.5), (fx, fy, 5.8), (-16.4, 9.4, 4.6), (-13.8, -8.6, 2.4)];
    ground.extend(candy::sprinkles(cfg, h, r_top, 56, SEED, &clear, 0.7));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.127)?.into())
}
