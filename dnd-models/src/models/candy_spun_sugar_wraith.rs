//! Spun-Sugar Wraith, Medium, 25 mm base: what is left when a fairground closes in the wrong season. A hooded specter
//! of cotton candy boils up out of its paper cone, with nothing in the hood but two burnt-sugar embers, one ragged
//! hand stretched out to pull the warmth from the living. Base: piped frosting with sprinkles.
use crate::bases::base_dims;
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::candy::{self, stout};
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4820;
    let (_, h, r_top) = base_dims(DIAM);
    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let tube = |pts: &[V3], rs: &[f64]| Tube::new(pts, &rs.iter().map(|&r| stout(cfg, r)).collect::<Vec<_>>(), false);

    // the hood is bent down and a little to its right
    let bent = rot(18.0, 0.0, -6.0);

    // floss: trunk swaying up from the cone, shoulders, hood
    let mut ops = vec![
        add(Ellipsoid(z(0.0, 1.4, 10.2), v(4.3, 4.0, 3.0), M3::ID), 0.0),
        add(Ellipsoid(z(0.9, 1.2, 13.6), v(3.6, 3.2, 3.6), M3::ID), 1.4),
        add(Ellipsoid(z(0.4, 0.8, 18.4), v(4.3, 3.3, 4.0), M3::ID), 1.6),
        add(Ellipsoid(z(0.0, 0.6, 21.4), v(5.4, 3.0, 2.3), M3::ID), 1.4),
        add(Ellipsoid(z(-0.2, -1.5, 25.5), v(3.5, 3.7, 4.2), bent), 1.3),
        add(Cone(z(-0.2, 1.4, 28.0), z(0.8, 5.0, 29.6), 2.0, stout(cfg, 0.5)), 1.2),
    ];
    // billows: rings of (height, radius, puffs)
    let mut rng = Rng::new(SEED);
    for (up, rad, count) in [(9.4, 3.7, 9), (12.4, 3.0, 7), (16.0, 3.2, 8), (19.4, 4.0, 9), (22.0, 4.4, 7)] {
        for i in 0..count {
            let a = TAU * (i as f64 + rng.uniform(-0.3, 0.3)) / count as f64;
            if up > 21.0 && a.sin() < -0.2 {
                continue; // the face stays clear
            }
            let r = rng.uniform(1.25, 1.9);
            ops.push(add(Sphere(z(0.4 + rad * a.cos(), 1.1 + 0.82 * rad * a.sin(), up + rng.uniform(-0.8, 0.8)), r), 0.5));
        }
    }
    // arms with wide trailing sleeves
    let arms = [
        (-1.0, [z(-4.2, 0.4, 21.0), z(-7.2, 0.6, 17.2), z(-5.8, -4.2, 19.6)]),
        (1.0, [z(4.2, 0.4, 21.0), z(8.2, 0.8, 20.4), z(7.8, -1.6, 25.0)]),
    ];
    for (sx, q) in arms {
        ops.push(add(limb(&q, &[2.1, 1.7, 1.5], 8), 0.8));
        for (u, l) in [(0.45, 4.6), (0.7, 5.6), (0.92, 4.2)] {
            let p = if u > 0.5 { q[1] + (q[2] - q[1]) * u } else { q[0] + (q[1] - q[0]) * (2.0 * u) };
            let c = spline(&[p, p + v(sx * 0.4, 0.7, -0.5 * l), p + v(sx * 0.1, 1.9, -l)], 5);
            ops.push(add(tube(&c, &linspace(1.25, 0.42, c.len()).collect::<Vec<_>>()), 0.6));
            // the floss is melting: a bead of syrup at every tip
            ops.push(add(Sphere(c[c.len() - 1], stout(cfg, 0.58)), 0.15));
        }
    }
    let mut f = candy::open_field(cfg, &ops, h, 0.106, 4.0);

    // fibers: fine ridges winding up the body, broken by noise
    let (n1, n2) = (Noise3::new(1.6, SEED), Noise3::new(0.6, SEED + 1));
    f.map(|p, d| {
        if d.abs() >= 0.9 {
            return d;
        }
        let a = (p[1] - 1.0).atan2(p[0] - 0.3);
        let w = n1.at(v(p[0], p[1], p[2] * 0.6));
        let fiber = (5.0 * a + 1.15 * (p[2] - h) + 2.4 * w).sin().abs();
        d + 0.30 * (0.5 - fiber.sqrt()) + 0.13 * n2.at(p) + 0.3 * w
    });

    // hood opening with two embers and a small round mouth, then crisp parts
    let m = bent;
    let p = |x: f64, y: f64, up: f64| z(-0.2, -1.7, 25.2) + m * v(x, y, up);
    let mut late = vec![
        sub(Ellipsoid(p(0.0, -3.0, -0.3), v(2.15, 2.8, 2.9), m), 0.35),
        add(Ellipsoid(p(0.0, -0.6, -0.4), v(1.7, 1.1, 2.3), m), 0.3),
        sub(Ellipsoid(p(0.0, -1.7, -1.25), v(0.5, 0.6, 0.72), m), 0.08),
    ];
    let rim: Vec<V3> = linspace(0.0, TAU, 25).map(|t| p(2.35 * t.cos(), -2.6 - 0.35 * t.sin(), -0.3 + 3.1 * t.sin())).collect();
    late.push(add(tube(&rim, &linspace(0.0, TAU, 25).map(|t| 0.62 + 0.12 * (3.0 * t).sin()).collect::<Vec<_>>()), 0.35));
    let reach = cfg.pick(1.0, 0.86); // thicker fingertips stay inside the base
    for (sx, q) in arms {
        late.push(add(Ellipsoid(p(sx * 0.75, -1.75, 0.35), v(0.58, 0.5, 0.42), m * rot(0.0, sx * 26.0, 0.0)), 0.05));
        let hand = q[2];
        let fw = if sx < 0.0 { v(0.2, -0.85, -0.5) } else { v(0.1, -0.5, 1.0) }.unit();
        let side = fw.cross(v(0.0, 0.3, 1.0)).unit();
        let up = side.cross(fw);
        late.push(add(Sphere(hand + fw * 1.3, 0.95), 0.4));
        for t in [-0.8, -0.25, 0.3, 0.85] {
            let d = (fw + side * (t * 0.75)).unit();
            let k = hand + fw * 1.5 + side * (t * 0.8);
            let finger = [k, k + d * 1.7 + up * 0.45, k + d * (3.0 * reach) - up * 0.1, k + d * (3.8 * reach) - up];
            late.push(add(tube(&finger, &[0.5, 0.42, 0.36, cfg.tip(0.15)]), 0.12));
        }
        let t = hand + fw - side * (sx * 0.6);
        late.push(add(tube(&[t, t + up + fw * 0.8, t + up * 1.1 + fw * 2.0], &[0.48, 0.4, cfg.tip(0.2)]), 0.12));
    }
    // curling wisps
    for (q, r) in [
        ([z(0.6, 4.4, 29.4), z(1.6, 6.2, 30.0), z(2.0, 7.4, 28.6), z(1.2, 7.4, 27.6)], 0.95),
        ([z(-3.4, 2.6, 13.0), z(-6.2, 4.4, 13.4), z(-7.2, 4.0, 15.4), z(-6.0, 3.6, 16.2)], 1.0),
        ([z(3.8, 3.2, 14.0), z(6.6, 4.6, 13.0), z(8.0, 3.8, 14.6), z(7.0, 3.2, 15.8)], 1.0),
    ] {
        let c = spline(&q, 6);
        late.push(add(tube(&c, &linspace(r, 0.42, c.len()).collect::<Vec<_>>()), 0.4));
    }
    // paper cone: rolled, with the free edge of the paper as a spiral step and stripes printed round it
    let paper = move |p: V3| {
        let (x, y, up) = (p[0], p[1] - 1.4, p[2] - h);
        let a = y.atan2(x);
        let turn = modulo((a - 0.42 * up) / TAU, 1.0);
        let print = 0.1 * (3.0 * (5.0 * a + 0.9 * up).sin()).clamp(-1.0, 1.0);
        let d = (x.hypot(y) - (1.35 + 0.265 * up.clamp(0.0, 12.0) + 0.32 * turn + print)) * 0.9;
        smax(d, up - 9.6 - 0.25 * (3.0 * a).sin(), 0.3)
    };
    late.push(add(Func(paper, v(-5.0, -3.6, h - 0.8), v(5.0, 6.4, h + 10.2)), 0.08));
    f.apply_ops(&late);

    let coil: Vec<V3> = linspace(0.0, 12.5, 60)
        .map(|t| z(4.0 * t.cos() * (1.0 - t / 26.0), 1.4 + 3.9 * t.sin() * (1.0 - t / 26.0), 1.0 + 0.09 * t))
        .collect();
    let mut ground = vec![
        candy::frosting(h, r_top, SEED, 0.6, 1.0),
        add(Ellipsoid(z(0.0, 1.4, 0.4), v(4.8, 4.6, 2.3), M3::ID), 0.6),
        add(Tube::new(&coil, &[0.75; 60], false), 0.2),
    ];
    ground.extend(candy::sprinkles(cfg, h, r_top, 26, SEED, &[(0.0, 1.4, 5.6)], 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.106)?.into())
}
