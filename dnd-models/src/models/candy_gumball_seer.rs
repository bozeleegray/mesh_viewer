//! Gumball Seer, Medium, 25 mm base: a coin-worked oracle who has stood at the crossroads longer than the road has. Its
//! head is a glass globe of gumballs, two of which are watching you. Put a copper in the slot and it will read the one
//! that rolls out, held up here between finger and thumb.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::candy::{self, marshmallow};
use crate::kits::garb::Dress;
use crate::kits::undead::even;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4824;
    let (_, h, r_top) = base_dims(DIAM);
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let ell = |x: f64, y: f64, z: f64, r: V3| Ellipsoid(at(x, y, z), r, M3::ID);
    let cuboid = |x: f64, y: f64, z: f64, e: V3, round: f64| Cuboid(at(x, y, z), e, round, M3::ID);
    // robe and body
    let robe = Dress {
        c: v(0.0, 0.4, 0.0),
        rx: 3.5,
        ry: 3.1,
        z_top: h + 12.6,
        z_bot: h + 0.5,
        flare: 0.27,
        folds: (0.3, 14.0),
        hem_amp: 0.15,
        bead: 0.36,
        back_bulge: 0.0,
    };
    let mut ops = vec![
        add(robe, 0.0),
        add(Cone(at(0.0, 0.4, 12.2), at(0.0, 0.4, 15.8), 3.55, 3.4), 0.5),
        add(Cone(at(0.0, 0.3, 16.6), at(0.0, 0.3, 17.8), 2.9, 3.3), 0.2),
        add(Ring(at(0.0, 0.3, 18.4), UP, 3.35, 0.7), 0.12),
        add(Ring(at(0.0, 0.3, 17.0), UP, 3.0, 0.42), 0.08),
    ];

    // the globe: gumballs on a sphere, brass hoops, cap
    let c = at(0.0, 0.2, 23.0);
    ops.push(add(Sphere(c, 4.5), 0.0));
    let gold = PI * (3.0 - 5.0_f64.sqrt());
    let eyes = [-1.0, 1.0].map(|sx| v(sx * 0.4, -1.0, 0.12).unit());
    for i in 0..74 {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / 74.0;
        let (q, a) = ((1.0 - z * z).sqrt(), i as f64 * gold);
        let u = v(q * a.cos(), q * a.sin(), z);
        if z.abs() <= 0.86 && eyes.iter().all(|e| u.dot(*e) <= 0.93) {
            ops.push(add(Sphere(c + u * 4.5, 1.02), 0.03));
        }
    }
    for e in eyes {
        let m = basis(e, UP);
        ops.push(add(Sphere(c + e * 4.4, 1.6), 0.03));
        ops.push(sub(Ellipsoid(c + e * 6.05, v(0.62, 0.62, 0.4), m), 0.06));
        let brow = linspace(0.15, PI - 0.15, 9).map(|t| c + e * 5.0 + m.0[0] * (1.75 * t.cos()) + m.0[1] * (1.75 * t.sin()));
        ops.push(add(even(&brow.collect::<Vec<_>>(), 0.46), 0.08));
    }
    for k in 0..4 {
        let t = (45.0 + 90.0 * k as f64).to_radians();
        let o = v(t.cos(), t.sin(), 0.0);
        let hoop: Vec<V3> = linspace(-1.1, 1.25, 15).map(|a| c + (o * a.cos() + UP * a.sin()) * 5.65).collect();
        ops.push(add(even(&hoop, cfg.r_feature(0.42)), 0.05));
    }
    ops.push(add(ell(0.0, 0.2, 27.9, v(3.1, 3.1, 1.1)), 0.05));
    ops.push(add(Ring(at(0.0, 0.2, 27.6), UP, 2.95, 0.46), 0.06));
    ops.push(add(Sphere(at(0.0, 0.2, 29.5), 0.95), 0.2));
    ops.push(add(Cone(at(0.0, 0.2, 29.8), at(0.0, 0.2, 31.6), 0.55, 0.3), 0.15));

    // coin plate, turning key, chute with a gumball in it
    ops.push(add(cuboid(0.0, -2.9, 13.3, v(2.0, 1.1, 2.3), 0.35), 0.08));
    ops.push(add(marshmallow(at(0.0, -4.0, 14.0), v(0.0, 1.0, 0.0), 1.35, cfg.pick(0.42, 0.58), 0.18), 0.05));
    ops.push(sub(cuboid(1.1, -4.0, 15.1, v(0.16, 0.5, 0.5), 0.03), 0.03));
    ops.push(add(rod(at(-0.95, -4.65, 13.7), at(0.95, -4.65, 14.3), 0.46), 0.08));
    ops.push(add(Sphere(at(0.0, -4.6, 14.0), 0.55), 0.08));
    ops.push(add(cuboid(0.0, -4.4, 10.3, v(1.45, 1.2, 1.15), 0.3), 0.15));
    ops.push(sub(ell(0.0, -5.7, 10.6, v(0.95, 1.1, 0.8)), 0.1));
    ops.push(add(Sphere(at(0.0, -5.25, 10.15), 0.72), 0.05));

    // shawl: a mantle over the shoulders, open in front, with a knotted fringe
    let half = cfg.pick(0.48, 0.74);
    let hem = |a: f64| 12.2 - 1.5 * (a / 2.0).sin().powi(2);
    let mantle = move |p: V3| {
        let (x, y, z) = (p[0], p[1] - 0.5, p[2] - h);
        let (q, a) = (x.hypot(y), x.atan2(-y));
        let r = 3.3 + 0.66 * (16.9 - z).clamp(0.0, 6.0) + 0.16 * (10.0 * a).sin();
        let d = smax(((q - r).abs() - half).max(z - 16.9), hem(a) - z, 0.3);
        0.85 * smax(d, (0.62 - a.abs()) * q, 0.3)
    };
    ops.push(add(Func(mantle, at(-8.0, -7.5, 10.0), at(8.0, 8.5, 17.6)), 0.15));
    for a in linspace(0.72, 2.0 * PI - 0.72, 24) {
        let r = 3.3 + 0.66 * (16.9 - hem(a));
        let p = at(r * a.sin(), 0.5 - r * a.cos(), hem(a) + 0.2);
        ops.push(add(Cone(p, p - UP * 1.5, 0.46, 0.4), 0.06));
        ops.push(add(Sphere(p - UP * 0.1, 0.55), 0.06));
    }

    // arms: brass rods with ball joints
    let left = [at(4.4, -0.2, 15.4), at(8.2, -2.0, 13.8), at(7.4, -5.0, 19.2)];
    let right = [at(-4.4, -0.2, 15.4), at(-8.0, -0.6, 11.6), at(-7.4, -4.8, 12.6)];
    for arm in [left, right] {
        for (a, b) in [(arm[0], arm[1]), (arm[1], arm[2])] {
            let d = (b - a).unit();
            ops.push(add(rod(a, b, 0.72), 0.05));
            ops.push(add(rod(a + d * 1.6, b - d * 1.4, 0.95), 0.05));
        }
        ops.extend([add(Sphere(arm[0], 1.5), 0.1), add(Sphere(arm[1], 1.15), 0.05), add(Sphere(arm[2], 1.05), 0.05)]);
    }
    let w = left[2];
    let ball = w + v(-0.3, -0.7, 3.4);
    ops.push(add(Sphere(ball, 1.55), 0.05));
    for a in [20.0_f64, 95.0, 170.0, 245.0, 320.0].map(f64::to_radians) {
        let o = v(a.cos(), a.sin(), 0.0);
        let finger = [w + o * 0.5, w + o * 1.7 + UP * 1.3, ball + o * 1.45 - UP * 0.3];
        ops.push(add(Tube::new(&finger, &[0.46, 0.43, 0.38], false), 0.08));
    }

    // cane under the right hand
    let hand = right[2];
    let top = hand + v(0.0, 0.0, 0.4);
    let hook = [
        at(hand[0], hand[1], 0.4),
        at(hand[0], hand[1], 6.0),
        top,
        top + v(0.0, 0.4, 1.9),
        top + v(0.2, 2.0, 2.8),
        top + v(0.3, 3.5, 2.0),
    ];
    ops.push(candy::cane(cfg, &hook, 0.78));
    for i in 0..3 {
        let q = hand + v(0.0, -0.5, 0.65 - 0.65 * i as f64);
        ops.push(add(even(&[q + v(-1.05, 0.5, 0.0), q + v(-0.4, -0.7, 0.0), q + v(0.85, -0.4, 0.0)], 0.42), 0.05));
    }

    candy::stout_ops(cfg, &mut ops);
    let f = candy::figure_field(cfg, &ops, h, 0.120);
    let balls = [(-6.8, 5.2, 1.3), (-4.6, 7.8, 1.3), (-7.6, 7.0 - 5.4, 1.1), (8.2, -4.0, 1.3), (6.6, 6.4, 1.2)];
    let coins = [(2.4, -9.0), (4.4, -7.9), (-1.2, -9.6)];
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.6, 1.0)];
    ground.extend(balls.map(|(x, y, r)| add(Sphere(at(x, y, 0.5 + 0.8 * r), r), 0.08)));
    for (i, (x, y)) in coins.into_iter().enumerate() {
        let coin = marshmallow(at(x, y, 0.95), v(0.12, 0.1 * i as f64, 1.0), 1.05, cfg.pick(0.34, 0.56), 0.12);
        ground.push(add(coin, 0.04));
    }
    let mut clear = vec![(0.0, 0.4, 7.4), (hand[0], hand[1], 1.6)];
    clear.extend(balls.map(|(x, y, r)| (x, y, r + 1.0)));
    clear.extend(coins.map(|(x, y)| (x, y, 2.0)));
    ground.extend(candy::sprinkles(cfg, h, r_top, 18, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.123)?.into())
}
