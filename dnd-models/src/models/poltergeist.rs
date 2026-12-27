//! Poltergeist (#1151), Medium, 25 mm base: a noisy spirit that is mostly the air it has stirred up.
//!
//! A twisting column of force rises from a swirl on a plank floor and swells into a hunched chest and a howling face,
//! its hair streaming back. Ribbons of the whirlwind carry what it has snatched from the room: a tumbling chair, an
//! open book, a candlestick, a plate, a bottle and a carving knife. Every object is rooted in the column, a ribbon or
//! a hand, so the figure prints as one piece.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::limbs::{chain, FlatCone};
use crate::noise::Noise3;
use crate::sdf::{add, ops_bounds, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1151;

/// Center line of the column, u from 0 (floor) to 1 (chest), heights above the base top.
fn spine(u: f64) -> V3 {
    v(1.5 * (u * 5.2).sin(), 0.9 * (u * 4.0).cos() - 0.3 - 0.7 * u, 0.3 + 22.0 * u)
}

fn core_r(u: f64) -> f64 {
    1.15 + 1.5 * u.powf(1.6) + 2.0 * (1.0 - u).powi(5)
}

/// Flat band of moving air through the points, its half width running from w0 to w1.
fn ribbon(pts: &[V3], w0: f64, w1: f64, t: f64, k: f64) -> Vec<Op> {
    let n = (pts.len() - 1) as f64;
    pts.windows(2)
        .enumerate()
        .map(|(i, s)| {
            let d = (s[1] - s[0]).unit();
            let side = if d[2].abs() < 0.85 { UP } else { d.cross(v(0.0, 1.0, 0.0)) };
            let w = |i: usize| w0 + (w1 - w0) * i as f64 / n;
            add(FlatCone::new(s[0], s[1], w(i), w(i + 1), t, side).rounded(0.35 * t), k)
        })
        .collect()
}

fn column(cfg: &Cfg, h: f64) -> Vec<Op> {
    let us = linspace(0.0, 1.0, 26);
    let core: Vec<V3> = us.clone().map(|u| spine(u) + UP * h).collect();
    let mut ops = chain(&core, &us.map(core_r).collect::<Vec<_>>(), 0.4);
    for j in 0..3 {
        // ribbons winding up round the core
        let pts: Vec<V3> = linspace(0.02, 0.98, 40)
            .map(|u| {
                let a = TAU * (j as f64 / 3.0 + 1.5 * u);
                let r = core_r(u) + 0.45 + 0.35 * (PI * u).sin();
                spine(u) + v(r * a.cos(), r * a.sin(), h)
            })
            .collect();
        ops.extend(ribbon(&pts, 0.85, 0.7, cfg.pick(0.9, 1.35), 0.25));
    }
    for j in 0..4 {
        // the swirl on the floor
        let pts: Vec<V3> = linspace(0.0, 1.0, 16)
            .map(|u| {
                let (a, r) = (FRAC_PI_2 * j as f64 + 2.4 * u, 1.5 + 6.6 * u);
                v(r * a.cos(), r * a.sin(), h + 0.45 - 0.2 * u)
            })
            .collect();
        ops.extend(chain(&pts, &linspace(0.85, cfg.r_feature(0.32), 16).collect::<Vec<_>>(), 0.5));
    }
    ops
}

fn torso(cfg: &Cfg, h: f64) -> Vec<Op> {
    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut ops = vec![
        add(Cone(spine(1.0) + UP * (h - 1.0), z(0.0, -1.3, 24.6), 2.4, 2.9), 1.2),
        add(Ellipsoid(z(0.0, -1.1, 25.2), v(3.5, 2.4, 2.5), rot(-12.0, 0.0, 0.0)), 1.0),
        add(Cone(z(0.0, -1.6, 26.6), z(0.0, -2.3, 28.4), 1.3, 1.2), 0.8),
    ];
    for j in -2..=2 {
        // ragged wisps trailing down the back
        let (x, q) = (1.35 * f64::from(j), f64::from(i32::abs(j)));
        let pts = [z(x * 0.7, 0.4, 26.0), z(x * 1.1, 2.3, 23.6 + 0.3 * q), z(x * 1.2, 3.0, 20.4 + 0.9 * q), z(x * 1.5, 4.6, 19.0 + 1.2 * q)];
        ops.extend(ribbon(&pts, 0.95, cfg.r_feature(0.28), cfg.pick(0.85, 1.3), 0.4));
    }
    ops
}

/// The howling head: its solid parts, and what is cut and set into them afterwards.
fn head(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>) {
    let c = v(0.0, -2.7, h + 30.6);
    let m = rot(-8.0, 0.0, 0.0);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let mut solid = vec![
        add(Ellipsoid(c, v(2.35, 2.5, 2.75), m), 0.7),
        add(Ellipsoid(p(0.0, -0.9, -2.1), v(1.55, 1.45, 1.7), m), 0.8), // dropped jaw
        add(Cone(p(0.0, -2.25, 0.4), p(0.0, -2.75, -0.45), 0.32, cfg.r_feature(0.38)), 0.3), // nose
    ];
    let (mut fine, mut eyes) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        solid.push(add(Cone(p(sx * 0.2, -2.3, 0.75), p(sx * 1.8, -1.8, 1.35), 0.48, 0.34), 0.35)); // brow
        solid.push(add(Cone(p(sx * 1.75, -1.6, -0.35), p(sx * 0.95, -2.1, -0.9), 0.42, 0.3), 0.4)); // cheekbone
        fine.push(sub(Ellipsoid(p(sx * 0.95, -2.35, 0.1), v(0.68, 0.95, 0.55), m * rot(0.0, sx * -18.0, 0.0)), 0.15));
        eyes.push(add(Sphere(p(sx * 0.95, -1.75, 0.08), cfg.r_feature(0.3)), 0.05));
    }
    fine.push(sub(Ellipsoid(p(0.0, -2.35, -1.85), v(0.85, 1.5, 1.2), m), 0.2)); // gaping mouth
    fine.extend(eyes);
    // hair blown back and up: (root x, z, sweep x, z)
    for (j, (x, z, dx, dz)) in [
        (-1.7, 1.2, -2.6, 0.4),
        (-1.0, 2.1, -1.4, 2.2),
        (0.0, 2.4, 0.2, 2.9),
        (1.0, 2.1, 1.6, 1.8),
        (1.7, 1.2, 2.8, -0.2),
        (-1.8, -0.2, -2.0, -1.4),
        (1.8, -0.2, 1.9, -1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let a = p(x * 0.85, 0.2, z * 0.85);
        let end = a + v(dx, 4.3, dz + if j % 2 == 1 { 0.9 } else { -0.2 });
        solid.extend(chain(&[a, a + v(dx * 0.6, 2.2, dz * 0.6 + 0.3), end], &[0.85, 0.6, cfg.r_feature(0.25)], 0.35));
    }
    (solid, fine)
}

/// Arm through shoulder, elbow and wrist; a splayed clawed hand opening toward `reach`.
fn arm(cfg: &Cfg, sx: f64, [sh, el, wr]: [V3; 3], reach: V3) -> Vec<Op> {
    let rf = |r: f64| cfg.r_feature(r);
    let mut ops = chain(&[sh, el, wr], &[1.3, 0.9, 0.65], 0.5);
    let d = reach.unit();
    let s = d.cross(UP).unit();
    let palm = wr + d * 0.8;
    ops.push(add(Sphere(palm, 0.95), 0.3));
    for x in [-1.05, -0.35, 0.35, 1.05] {
        let k1 = palm + d * 1.15 + s * x;
        let k2 = k1 + d * 0.95 + s * (x * 0.45) - UP * 0.45;
        ops.extend(chain(&[palm, k1, k2], &[rf(0.42), rf(0.36), rf(0.3)], 0.12));
        ops.push(add(Cone(k2, k2 + d * 0.3 - UP * 0.8, rf(0.28), cfg.tip(0.1)), 0.05));
    }
    let th = palm - s * (sx * 1.2) + d * 0.6 - UP * 0.5;
    ops.extend(chain(&[palm, th, th + d * 0.9], &[rf(0.45), rf(0.36), cfg.tip(0.12)], 0.12));
    // torn sleeve of mist streaming from the forearm
    let a = el * 0.55 + wr * 0.45;
    ops.extend(ribbon(&[el, a + v(sx * 0.2, 0.6, -1.8), a + v(sx * 0.6, 1.8, -3.6)], 0.95, rf(0.28), cfg.pick(0.85, 1.3), 0.4));
    ops
}

/// A tumbling ladder-back chair, about 4.4 x 4.4 x 9 mm.
fn chair(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let r = cfg.pick(0.5, 0.65);
    let mut ops = vec![add(Cuboid(c, v(2.3, 2.2, 0.55), 0.2, m), 0.05)];
    for x in [-1.8, 1.8] {
        for y in [-1.7, 1.7] {
            ops.push(add(Cone(p(x, y, 0.0), p(x * 1.1, y * 1.1, -4.1), r, r), 0.1));
        }
        ops.push(add(Cone(p(x, 1.7, 0.0), p(x, 2.1, 4.8), r + 0.05, r), 0.1));
        ops.push(add(Sphere(p(x, 2.1, 4.95), r * 1.35), 0.05));
        ops.push(add(Cone(p(x * 1.06, -1.82, -2.6), p(x * 1.06, 1.82, -2.6), r * 0.85, r * 0.85), 0.05));
    }
    for (z, y) in [(2.4, 1.9), (4.1, 2.04)] {
        ops.push(add(Cuboid(p(0.0, y, z), v(1.9, 0.42, 0.55), 0.15, m), 0.05));
    }
    ops
}

/// An open book, pages fluttering.
fn book(c: V3, m: M3) -> Vec<Op> {
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let ms = m * rot(0.0, -sx * 24.0, 0.0);
        let mid = c + ms * v(sx * 1.45, 0.0, 0.0);
        ops.push(add(Cuboid(mid, v(1.55, 2.05, 0.42), 0.15, ms), 0.05));
        ops.push(add(Cuboid(mid + ms * v(-sx * 0.12, 0.0, 0.55), v(1.3, 1.78, 0.34), 0.2, ms), 0.05));
        for y in [-0.9, -0.2, 0.5] {
            ops.push(sub(Cuboid(mid + ms * v(0.0, y, 0.95), v(0.9, 0.13, 0.17), 0.05, ms), 0.0));
        }
    }
    ops.push(add(Cone(c + m * v(0.0, -2.0, -0.1), c + m * v(0.0, 2.0, -0.1), 0.55, 0.55), 0.1));
    ops
}

fn candlestick(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |z: f64| c + m.0[2] * z;
    vec![
        add(Ellipsoid(p(-2.2), v(1.35, 1.35, 0.5), m), 0.05),
        add(Cone(p(-2.2), p(0.6), 0.55, 0.5), 0.2),
        add(Sphere(p(-0.9), 0.8), 0.15),
        add(Ellipsoid(p(0.75), v(1.0, 1.0, 0.35), m), 0.1),
        add(Cone(p(0.7), p(2.9), 0.62, 0.55), 0.05),
        add(Cone(p(3.25), p(4.3), cfg.r_feature(0.45), cfg.tip(0.1)), 0.25), // flame
        add(Cone(p(2.9), p(3.3), cfg.r_feature(0.3), cfg.r_feature(0.35)), 0.15),
    ]
}

fn plate(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    vec![
        add(Ellipsoid(c, v(2.3, 2.3, cfg.pick(0.6, 0.85)), m), 0.05),
        sub(Ellipsoid(c + m.0[2] * 0.75, v(1.55, 1.55, 0.45), m), 0.1),
    ]
}

fn bottle(c: V3, m: M3) -> Vec<Op> {
    let p = |z: f64| c + m.0[2] * z;
    vec![
        add(Cone(p(-1.7), p(0.5), 1.05, 1.0), 0.05),
        add(Cone(p(0.5), p(1.7), 1.0, 0.45), 0.2),
        add(Cone(p(1.5), p(3.0), 0.48, 0.45), 0.15),
        add(Sphere(p(3.0), 0.6), 0.05),
    ]
}

fn knife(cfg: &Cfg, grip: V3, tip: V3) -> Vec<Op> {
    let d = (tip - grip).unit();
    let s = d.cross(v(0.0, 1.0, 0.0)).unit();
    let guard = grip + d * 1.9;
    let r = cfg.r_feature(0.35);
    vec![
        add(Cone(grip, guard, 0.55, 0.5), 0.05),
        add(Cone(guard - s * 0.8, guard + s * 0.8, r, r), 0.05),
        add(FlatCone::new(guard, tip, 0.8, cfg.r_feature(0.15), cfg.pick(0.7, 1.2), s), 0.05),
    ]
}

/// Everything it flings, each carried by a ribbon from the column.
fn objects(cfg: &Cfg, h: f64) -> Vec<Op> {
    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let carry = |u: f64, a: V3, b: V3, w0: f64, w1: f64| ribbon(&[spine(u) + UP * h, a, b], w0, w1, cfg.pick(0.8, 1.3), 0.3);
    let mut ops = carry(0.25, z(3.6, -1.6, 7.0), z(5.8, -1.6, 9.3), 2.2, 0.8);
    ops.extend(carry(0.08, z(4.4, 0.6, 3.4), z(6.4, -0.6, 6.0), 1.1, 0.5));
    ops.extend(chair(cfg, z(6.3, -1.5, 9.8), rot(14.0, 32.0, -28.0)));
    ops.extend(carry(0.5, z(-3.6, -2.4, 12.2), z(-5.8, -3.6, 14.3), 2.0, 1.0));
    ops.extend(book(z(-6.0, -3.8, 15.0), rot(64.0, -14.0, -24.0)));
    ops.extend(carry(0.7, z(3.6, 3.0, 17.0), z(6.0, 3.2, 19.0), 2.0, 0.6));
    ops.extend(plate(cfg, z(6.4, 3.2, 19.6), rot(55.0, 30.0, 35.0)));
    ops.extend(carry(0.32, z(-3.4, 3.4, 8.6), z(-5.4, 3.8, 10.0), 2.0, 0.6));
    ops.extend(bottle(z(-5.8, 4.0, 10.4), rot(-25.0, -48.0, 0.0)));
    ops.extend(carry(0.55, z(0.2, 4.2, 12.6), z(1.6, 6.0, 14.4), 1.6, 0.6));
    ops.extend(knife(cfg, z(1.3, 5.6, 13.9), z(4.6, 8.0, 18.2)));
    // the candlestick swung up in the raised hand, about to be hurled
    ops.extend(candlestick(cfg, z(6.0, -3.2, 33.3), rot(-6.0, 24.0, 0.0)));
    ops
}

/// Plank floorboards: seams, staggered end joints, nail heads and a little grain.
fn floor(cfg: &Cfg) -> Result<Manifold> {
    const W: f64 = 3.4;
    let (_, h, r_top) = base_dims(DIAM);
    let rp = r_top - 0.15;
    let mut f = Field::new(v(-rp - 0.3, -rp - 0.3, h - 0.6), v(rp + 0.3, rp + 0.3, h + 0.8), cfg.vox(0.14));
    let grain = Noise3::new(0.5, 7);
    f.map(|p, _| {
        let i = ((p[0] + 1.7) / W).floor();
        let edge = ((p[0] + 1.7) / W - i - 0.5).abs() * W; // distance from the plank center
        let joint = modulo(p[1] + 5.7 * i + 3.0, 13.0);
        let nail = [1.1, 11.9].iter().any(|y| edge.hypot(joint - y) < 0.42);
        let seam = if edge > W / 2.0 - 0.22 || joint < 0.4 { 0.4 } else { 0.0 };
        let top = if nail { h + 0.42 } else { h + 0.18 + 0.05 * grain.at(v(p[0] * 2.5, p[1] * 0.3, 0.0)) - seam };
        (p[2] - top).max(h - 0.5 - p[2]).max(p[0].hypot(p[1]) - rp)
    });
    f.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, _) = base_dims(DIAM);
    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (face, fine) = head(cfg, h);
    let mut ops = column(cfg, h);
    ops.extend(torso(cfg, h));
    ops.extend(face);
    ops.extend(arm(cfg, 1.0, [z(2.7, -1.2, 26.2), z(5.9, -0.8, 28.6), z(5.8, -2.4, 32.4)], v(0.1, -0.85, 0.5)));
    ops.extend(arm(cfg, -1.0, [z(-2.7, -1.2, 25.8), z(-5.6, -2.6, 23.0), z(-5.0, -5.8, 23.6)], v(0.1, -1.0, 0.1)));
    let stuff = objects(cfg, h);
    let (a, b, c) = (ops_bounds(&ops), ops_bounds(&fine), ops_bounds(&stuff));
    let lo = a.0.min(b.0).min(c.0) - V3::splat(1.0);
    let hi = a.1.max(b.1).max(c.1) + V3::splat(1.0);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(h - 1.0)), hi, cfg.vox(cfg.pick(0.11, 0.115)));
    f.apply_ops(&ops);

    // streaks of rushing air over the spirit, before the face and the objects are cut in
    let noise = Noise3::new(2.0, SEED);
    f.map(|p, d| {
        if d.abs() >= 0.5 {
            return d;
        }
        let swirl = p[1].atan2(p[0]) * 2.0 - 0.55 * p[2];
        let calm = (((p - z(0.0, -4.5, 30.2)).len() - 2.2) / 1.5).clamp(0.0, 1.0);
        d + calm * 0.07 * (3.0 * swirl + 1.5 * noise.at(p)).sin()
    });
    for op in &fine {
        f.apply_ops(std::slice::from_ref(op));
    }
    f.apply_ops(&stuff);
    // FDM: grow the surface so fingers, hair tips and rims reach the 1.0 mm minimum
    let grow = cfg.pick(0.0, 0.14);
    f.map(|p, d| (d - grow).max(h - 0.6 - p[2]));
    Ok(Manifold::batch_union(&[bevel_base(DIAM, cfg), floor(cfg)?, f.to_solid()?]).into())
}
