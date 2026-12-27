//! Rock Candy Elemental, Large, 50 mm base: sugar crystals grown over a skeleton of swizzle sticks until they stood up
//! and walked. It drops its weight behind one enormous crystal fist; the other arm is drawn back, and the sticks it grew
//! on still jut from its shoulders.
use crate::bases::base_dims;
use crate::geom::{v, M3, UP, V3};
use crate::kits::candy::{self, crystal};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

/// Part of the mass: center and radii, radius and length of its crystals, how many.
type Clump = (V3, V3, f64, f64, usize);

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4821;
    let (_, h, r_top) = base_dims(DIAM);
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut rng = Rng::new(SEED);
    let mass: [Clump; 12] = [
        (at(0.0, 1.6, 13.6), v(4.4, 3.8, 3.6), 1.15, 2.6, 34),
        (at(0.0, 0.8, 20.0), v(7.0, 5.0, 5.2), 1.55, 3.8, 62),
        (at(-7.6, -0.4, 22.4), v(3.8, 3.6, 3.5), 1.45, 3.9, 34),
        (at(7.8, 1.6, 22.6), v(3.8, 3.6, 3.5), 1.45, 3.9, 34),
        (at(-10.4, -4.6, 17.0), v(2.5, 2.7, 2.9), 1.0, 2.3, 24),
        (at(-9.0, -11.0, 13.6), v(4.4, 4.4, 4.3), 1.7, 3.9, 46),
        (at(12.4, 4.0, 16.6), v(2.5, 2.5, 3.1), 1.0, 2.3, 24),
        (at(14.0, 0.2, 10.8), v(4.2, 4.2, 4.3), 1.65, 3.7, 44),
        (at(-4.6, -3.2, 9.0), v(2.8, 2.9, 3.7), 1.1, 2.3, 26),
        (at(-5.0, -6.0, 3.4), v(3.4, 4.0, 3.0), 1.35, 2.8, 30),
        (at(4.4, 4.6, 8.6), v(2.8, 2.9, 3.7), 1.1, 2.3, 26),
        (at(5.2, 7.4, 3.2), v(3.4, 4.0, 3.0), 1.35, 2.8, 30),
    ];
    let mut ops: Vec<_> = mass.iter().map(|m| add(Ellipsoid(m.0, m.1, M3::ID), 0.6)).collect();
    for (a, b, r) in [
        (0, 1, 3.4),
        (1, 2, 2.8),
        (1, 3, 2.8),
        (2, 4, 2.2),
        (4, 5, 2.2),
        (3, 6, 2.2),
        (6, 7, 2.2),
        (0, 8, 2.5),
        (8, 9, 2.2),
        (0, 10, 2.5),
        (10, 11, 2.2),
    ] {
        ops.push(add(rod(mass[a].0, mass[b].0, r), 0.4));
    }

    // crystals growing outward, spread by the golden angle; none inside a neighbor, under the ground or over the face
    let gold = PI * (3.0 - 5.0_f64.sqrt());
    let face = at(0.0, -5.6, 28.0);
    for (j, &(c, r, cr, cl, count)) in mass.iter().enumerate() {
        for i in 0..count {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / count as f64;
            let a = i as f64 * gold + rng.uniform(-0.25, 0.25);
            let q = (1.0 - z * z).sqrt();
            let u = v(q * a.cos(), q * a.sin(), z).unit();
            let p = c + u.zip(r, |a, b| a * b) * 0.72;
            let inside = |m: &Clump| (p + u * cr - m.0).zip(m.1 * 0.9, |a, b| a / b).len() < 1.0;
            let buried = mass.iter().enumerate().any(|(k, m)| k != j && inside(m));
            if buried || p[2] < h + 0.2 || (p + u * 2.0 - face).len() < 6.4 {
                continue;
            }
            let d = (u + rng.normal3(0.0, 0.2)).unit();
            let k = rng.uniform(0.75, 1.2);
            let radius = cr * rng.uniform(0.78, 1.15);
            let len = 0.3 * (r[0] + r[1] + r[2]) / 3.0 + cl * k;
            ops.push(add(crystal(p, d, radius, len, 0.3, rng.unit()), 0.0));
        }
    }

    // head: a cluster with a heavy brow over two deep eyes and a cracked jaw
    let hd = at(0.0, -4.6, 28.2);
    ops.push(add(Ellipsoid(hd, v(3.3, 3.2, 3.3), M3::ID), 0.4));
    ops.push(add(Cone(at(0.0, 0.0, 22.0), hd, 3.4, 2.8), 0.4));
    for (q, d, r, len) in [
        (v(0.0, 0.4, 1.0), v(0.0, 0.15, 1.0), 1.9, 5.6),
        (v(-1.7, 0.4, 0.8), v(-0.5, 0.2, 1.0), 1.5, 4.8),
        (v(1.8, 0.4, 0.8), v(0.55, 0.2, 1.0), 1.5, 4.4),
        (v(-2.2, 0.8, -0.2), v(-1.0, 0.2, 0.35), 1.3, 3.4),
        (v(2.2, 0.8, -0.2), v(1.0, 0.2, 0.35), 1.3, 3.4),
        (v(-1.0, 1.4, 0.8), v(-0.3, 0.9, 0.8), 1.4, 4.0),
        (v(1.1, 1.4, 0.8), v(0.35, 0.9, 0.8), 1.4, 4.0),
        (v(-3.0, -1.7, 0.95), v(1.0, -0.35, -0.2), 0.95, 3.4),
        (v(3.0, -1.7, 0.95), v(-1.0, -0.35, -0.2), 0.95, 3.4),
        (v(0.0, -1.0, -1.4), v(0.0, -1.0, -0.6), 1.35, 3.0),
        (v(-1.5, -0.8, -1.2), v(-0.35, -1.0, -0.4), 1.05, 2.7),
        (v(1.5, -0.8, -1.2), v(0.35, -1.0, -0.4), 1.05, 2.7),
    ] {
        ops.push(add(crystal(hd + q, d, r, len, 0.32, 0.2), 0.0));
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(hd + v(sx * 1.35, -3.3, 0.0), v(0.95, 1.3, 0.72), M3::ID), 0.08));
        ops.push(add(Sphere(hd + v(sx * 1.3, -2.6, -0.05), 0.55), 0.04));
    }

    // swizzle sticks
    for (a, d, len) in [
        (at(-3.4, 2.6, 21.0), v(-0.42, 0.5, 1.0), 13.4),
        (at(3.8, 2.8, 20.6), v(0.5, 0.62, 0.9), 12.4),
        (at(0.6, 3.6, 17.6), v(0.1, 1.0, 0.55), 11.6),
    ] {
        let d = d.unit();
        ops.push(add(rod(a, a + d * len, 0.72), 0.1));
        ops.push(add(Sphere(a + d * len, 1.35), 0.1));
        ops.push(add(Ring(a + d * (len - 1.6), d, 0.75, 0.42), 0.06));
    }
    let mut f = candy::figure_field(cfg, &ops, h, 0.157);
    f.map(|p, d| if p[2] < h + 5.0 { d.max(p[0].hypot(p[1]) - (DIAM / 2.0 - 0.2)) } else { d });

    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.7, 1.0)];
    let mut clear = Vec::new();
    for (x, y, k) in [(-15.6, 8.4, 1.0), (15.4, -12.4, 0.85), (-17.4, -8.6, 0.7), (-3.6, 17.4, 0.75), (17.6, 10.8, 0.65)] {
        ground.push(add(Ellipsoid(at(x, y, 0.4), v(2.9 * k, 2.9 * k, 1.5), M3::ID), 0.4));
        for i in 0..9 {
            let n = i as f64;
            let (a, t) = (n * gold, 0.25 + 0.075 * n);
            let d = v(a.cos() * t, a.sin() * t, 1.0).unit();
            let foot = at(x, y, 0.2) + (d - UP * d[2]) * (2.2 * k);
            ground.push(add(crystal(foot, d, rng.uniform(0.85, 1.2) * k, (6.4 - 0.42 * n) * k, 0.3, n), 0.0));
        }
        clear.push((x, y, 4.6 * k));
    }
    clear.extend([(-5.0, -6.0, 6.0), (5.2, 7.4, 6.0)]);
    ground.extend(candy::sprinkles(cfg, h, r_top, 46, SEED, &clear, 0.7));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.145)?.into())
}
