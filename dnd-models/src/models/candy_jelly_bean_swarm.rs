//! Jelly Bean Swarm, Medium, 25 mm base: a stampede of jelly beans on stubby legs, each no longer than a thumb, that
//! buries whatever it catches. They pour over one another in a heap; one has got hold of a spoon, and a boot sticks
//! out of the pile where the last traveler was. Base: piped frosting with sprinkles.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};

/// One bean: bent body, four legs, eyes and mouth (shut, or open with teeth). s: size.
fn bean(cfg: &Cfg, c: V3, fwd: V3, up: V3, s: f64, open: bool) -> Vec<Op> {
    let m = basis(up, -fwd); // x: its left, y: backward, z: up
    let p = |x: f64, y: f64, z: f64| c + m * (v(x, y, z) * s);
    let spine: Vec<V3> = linspace(-1.35, 1.35, 7).map(|y| p(0.0, y, 0.95 * (y * 0.75).cos() - 0.72)).collect();
    let mut ops = vec![add(Tube::new(&spine, &[1.2, 1.28, 1.24, 1.18, 1.24, 1.26, 1.16].map(|r| r * s), true), 0.05)];
    for sx in [-1.0, 1.0] {
        for y in [-0.95, 1.05] {
            let r = cfg.r_feature(0.36 * s);
            ops.push(add(Cone(p(sx * 0.75, y, -0.6), p(sx * 1.05, y - 0.15, -1.75), r, r), 0.1));
            ops.push(add(Ellipsoid(p(sx * 1.08, y - 0.35, -1.8), v(0.42, 0.6, 0.32) * s, m), 0.08));
        }
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(sx * 0.52, -2.0, 0.72), 0.62 * s), 0.04));
        ops.push(sub(Sphere(p(sx * 0.48, -2.62, 0.74), 0.25 * s), 0.03));
    }
    if open {
        ops.push(sub(Ellipsoid(p(0.0, -2.55, -0.32), v(0.78, 0.6, 0.5) * s, m), 0.05));
        for x in [-0.52, 0.0, 0.52] {
            ops.push(add(Cone(p(x, -2.25, 0.2), p(x, -2.42, -0.35), 0.31 * s, cfg.tip(0.28 * s)), 0.03)); // blunt: a pointed tooth is too thin to print
        }
    } else {
        for a in linspace(-0.6, 0.6, 5) {
            let q = 0.35 * a * a;
            ops.push(sub(Sphere(p(a, -2.42 + q, -0.3 + q), 0.15 * s), 0.03));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4814;
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let g = h + 0.5;
    let mut ops = vec![add(Ellipsoid(v(0.0, 1.2, g), v(6.2, 5.6, 6.0), M3::ID), 0.0)];

    // the heap: rings of (radius, height, beans)
    let mut n = 0;
    for (ring, (rad, z, count)) in [(7.7, 1.75, 12), (5.9, 4.2, 10), (3.7, 6.7, 7), (0.6, 8.9, 1)].into_iter().enumerate() {
        for i in 0..count {
            let a = candy::round_angle(i as f64 + 0.5 * (ring % 2) as f64 + rng.uniform(-0.12, 0.12), count);
            if ring == 0 && (a.to_degrees() - 48.0).abs() < 20.0 {
                continue; // room for the boot
            }
            let c = v(rad * a.cos(), rad * a.sin() + 0.7, g + z + rng.uniform(-0.25, 0.25));
            let out = v(a.cos(), a.sin(), 0.0);
            let stray = v(rng.normal(0.0, 0.22), rng.normal(0.0, 0.22), rng.normal(0.0, 0.22) * 0.4);
            let climb = if (ring == 1 || ring == 2) && a.sin() < 0.0 { 0.35 } else { 0.0 };
            let fwd = v(0.0, -1.0, 0.0) + out * if ring < 3 { 0.55 } else { 0.0 } + stray + UP * climb;
            let up = UP + out * if ring == 0 || ring == 3 { 0.0 } else { 0.55 };
            ops.extend(bean(cfg, c, fwd.unit(), up.unit(), rng.uniform(0.9, 1.05), n % 3 != 1));
            n += 1;
        }
    }

    // the last traveler's boot, sole up
    let m = rot(0.0, 32.0, 40.0);
    let p = |x: f64, y: f64, z: f64| v(5.9, 4.9, g + 1.6) + m * v(x, y, z);
    ops.push(add(Cone(p(0.0, 0.0, -0.5), p(0.0, 0.0, 4.6), 1.45, 1.2), 0.1));
    ops.push(add(Ellipsoid(p(0.0, -1.3, 5.6), v(1.2, 2.5, 1.1), m), 0.4));
    ops.push(add(Ellipsoid(p(0.0, -1.2, 6.45), v(1.35, 2.7, 0.52), m), 0.05));
    ops.push(add(Ring(p(0.0, 0.0, 1.2), m.0[2], 1.42, 0.38), 0.08));

    // the spoon, carried over the crest
    let (s0, d) = (v(-2.4, -2.2, g + 9.4), v(-0.55, -0.35, 0.72).unit());
    let e = s0 + d * 6.4;
    let b = basis(d, v(0.4, -0.9, 0.1));
    let r = cfg.r_haft(0.5);
    ops.push(add(Cone(s0 - d * 2.6, e, r, r), 0.1));
    ops.push(add(Ellipsoid(e + d * 1.5, v(1.5, 0.75, 2.0), b), 0.15));
    ops.push(sub(Ellipsoid(e + d * 1.5 + b.0[1] * 0.85, v(1.05, 0.75, 1.5), b), 0.08));

    let mut f = candy::figure_field(cfg, &ops, h, 0.106);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (DIAM / 2.0 - 0.1)));
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.6, 1.0)];
    ground.extend(candy::sprinkles(cfg, h, r_top, 14, SEED, &[(0.0, 0.5, 8.6)], 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.112)?.into())
}
