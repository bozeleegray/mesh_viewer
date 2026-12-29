//! Defences of the Goblinoid War Camp (#189), batch 7: the ditch and the mud bank with its fire-step, the wall of pointed
//! logs, outward stakes, plank walls and decks of the towers, broken logs, an alarm gong, and the joint between the modules.
//! No Python original.
//!
//! A module runs along X, front (outer side) = -Y, and is one square deep: ditch, wall, then the fire-step `STEP_Z` high
//! from y = -7.7 to the back. Each end has a half dog-bone socket in the step at y = `JOINT_Y`.
use crate::geom::{V3, interp, linspace, smoothstep, v};
use crate::kits::village::{G, bx, cyl, cyl_x, cyl_y, diff, relief_slab, rod, sphere, torus, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::kits::war::{DEEP, boards, log, stake, tie};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Half depth of a module.
pub const HALF: f64 = G / 2.0;
/// Top of the fire-step; the mud is nowhere higher.
pub const STEP_Z: f64 = 8.0;
/// Socket line of the step.
pub const JOINT_Y: f64 = 2.4;
/// Axis of the logs of the wall, and their distance: nine to a square, the first half a pitch from the joint.
pub const WALL_Y: f64 = -9.3;
pub const PITCH: f64 = G / 9.0;
/// Rear edge of the earth; logs hold it there.
pub const BACK: f64 = 11.6;
/// Outer side of the core of a plank wall that continues a wall of logs, and the thickness of that core.
pub const PLANK_Y: f64 = -10.2;
pub const PLANK_T: f64 = 1.8;
/// Heights of the two rails on the outside of the logs.
pub const RAILS: [f64; 2] = [13.0, 21.5];
const RAIL_Y: f64 = -11.2;
const RAIL_R: f64 = 0.9;
const LOG_R: f64 = 1.5;

/// Height of ditch, bank and step at the distance y.
pub fn ditch(y: f64) -> f64 {
    interp(y, &[-12.7, -12.2, -11.5, -10.9, -9.9, -9.0, 13.0], &[2.1, 2.1, 1.1, 1.1, 7.4, STEP_Z, STEP_Z])
}

/// Churned earth of the given height, from z = 0 up; the churning and the footprints (x, y, direction in degrees, length)
/// only go down, and the churning ends at the edges, so that modules meet flush.
pub fn earth(cfg: &Cfg, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], rng: &mut Rng, prints: &[[f64; 4]], height: impl Fn(f64, f64) -> f64) -> Manifold {
    let step = cfg.vox(cfg.pick(0.5, 0.7));
    let line = |a: f64, b: f64| linspace(a, b, ((b - a) / step) as usize + 2).collect::<Vec<f64>>();
    let waves: Vec<[f64; 3]> = (0..5)
        .map(|k| {
            let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.3, 0.5) * (1.0 + 0.5 * k as f64));
            [f * a.cos(), f * a.sin(), rng.uniform(0.0, 2.0 * PI)]
        })
        .collect();
    relief_slab(&line(x0, x1), &line(y0, y1), 0.0, |x, y| {
        let edge = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
        let rough = waves.iter().map(|w| 0.5 + 0.5 * (w[0] * x + w[1] * y + w[2]).sin()).sum::<f64>() / waves.len() as f64;
        let mut z = height(x, y) - 0.6 * rough * smoothstep(0.0, 2.5, edge);
        for &[px, py, a, l] in prints {
            let (s, c) = a.to_radians().sin_cos();
            let (u, w) = ((x - px) * c + (y - py) * s, (y - py) * c - (x - px) * s);
            // broader at the ball of the foot, as in `war::mud`
            let q = (u / (0.5 * l)).powi(2) + (w / (l * (0.24 + 0.1 * u / l))).powi(2);
            z -= 0.45 * (1.0 - q * q).max(0.0);
        }
        z.max(DEEP)
    })
}

/// Three logs that hold the rear edge of the step from x0 to x1, on a strip of plate, with pegs at the given places.
pub fn revetment(cfg: &Cfg, x0: f64, x1: f64, pegs: &[f64]) -> Manifold {
    let mut out = vec![bx(x0, x1, BACK - 0.6, HALF - 0.1, 0.0, 1.8)];
    out.extend([2.6, 4.7, 6.75].map(|z| cyl_x(BACK - 0.1, z, 1.2, x0, x1, cfg.seg(20))));
    out.extend(pegs.iter().map(|&x| cyl(x, 11.9, DEEP, 0.8, STEP_Z - DEEP - 0.1, cfg.seg(16))));
    union(&out)
}

/// Pointed logs of the wall at the places xs, with a core behind their joints from x0 to x1. Their points are between
/// `low` and 6 mm above it.
pub fn palings(cfg: &Cfg, xs: &[f64], [x0, x1]: [f64; 2], low: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![bx(x0, x1, WALL_Y - 0.6, WALL_Y + 0.6, 1.5, low - 4.0)];
    for (i, &x) in xs.iter().enumerate() {
        let z = low + rng.uniform(0.0, 4.0) + if i % 2 == 0 { 2.0 } else { 0.0 };
        let r = LOG_R * rng.uniform(0.95, 1.05);
        let (a, b) = (v(x, WALL_Y, 1.5), v(x + rng.uniform(-0.4, 0.4), WALL_Y + rng.uniform(-0.12, 0.12), z));
        let d = (b - a).unit();
        out.push(log(cfg, a, b - d * 4.0, r, rng));
        out.push(stake(cfg, b - d * 6.5, b, 0.88 * r));
    }
    union(&out)
}

/// Rail on the outside of the logs at the height z from x0 to x1, tied on at the places xs.
pub fn rail(cfg: &Cfg, z: f64, x0: f64, x1: f64, xs: &[f64]) -> Manifold {
    let mut out = vec![cyl_x(RAIL_Y, z, RAIL_R, x0, x1, cfg.seg(16))];
    out.extend(xs.iter().map(|&x| tie(cfg, v(x, RAIL_Y, z), v(1.0, 0.0, 0.0), RAIL_R)));
    union(&out)
}

/// Stakes that stick out of the bank over the ditch at the places xs. They rise steeply enough to print without supports.
pub fn low_stakes(cfg: &Cfg, xs: &[f64], rng: &mut Rng) -> Manifold {
    let one = |&x: &f64| stake(cfg, v(x, -10.0, 3.0), v(x + rng.uniform(-0.8, 0.8), -12.1, rng.uniform(10.8, 12.2)), 0.95);
    union(&xs.iter().map(one).collect::<Vec<_>>())
}

/// Stakes that lean out of the wall between its logs, from between the rails to about z = 27.
pub fn high_stakes(cfg: &Cfg, xs: &[f64], rng: &mut Rng) -> Manifold {
    let one = |&x: &f64| stake(cfg, v(x, -9.4, 16.0), v(x + rng.uniform(-0.6, 0.6), -12.1, rng.uniform(25.4, 27.6)), 0.95);
    union(&xs.iter().map(one).collect::<Vec<_>>())
}

/// A part built for a face (facing -Y, its wall behind y = 0), on the inner side of the log wall at x and z.
pub fn inside(m: &Manifold, x: f64, z: f64) -> Manifold {
    m.rotate(0.0, 0.0, 180.0).translate(x, WALL_Y + LOG_R - 0.1, z)
}

/// Face-local plank wall from x0 to x1 and z0 to z1: a core `PLANK_T` thick with planks on both sides.
pub fn plank_wall(cfg: &Cfg, [x0, x1]: [f64; 2], [z0, z1]: [f64; 2], rng: &mut Rng) -> Manifold {
    let back = boards(cfg, [-x1, -x0], [z0, z1], rng, [0.35, 0.7], false);
    union(&[
        bx(x0, x1, 0.0, PLANK_T, z0, z1 - 0.3),
        boards(cfg, [x0, x1], [z0, z1], rng, [0.5, 1.2], true),
        back.rotate(0.0, 0.0, 180.0).translate(0.0, PLANK_T, 0.0),
    ])
}

/// Row of points on the top of a plank wall (face-local), from x0 to x1 at the height z.
pub fn pickets(cfg: &Cfg, [x0, x1]: [f64; 2], z: f64, rng: &mut Rng) -> Manifold {
    let n = ((x1 - x0) / 3.3).round().max(1.0) as usize;
    let one = |i: usize| {
        let x = x0 + (x1 - x0) * (i as f64 + 0.5) / n as f64;
        stake(cfg, v(x, 0.9, z - 2.5), v(x + rng.uniform(-0.5, 0.5), 0.9, z + rng.uniform(2.0, 3.8)), 0.9)
    };
    union(&(0..n).map(one).collect::<Vec<_>>())
}

/// Deck of uneven planks along X with its top at z: a core 1.1 mm thick under planks with gaps between them.
pub fn decking(cfg: &Cfg, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], z: f64, rng: &mut Rng) -> Manifold {
    let g = cfg.pick(0.3, 0.5);
    let n = ((y1 - y0) / 2.7).round() as usize;
    let w = (y1 - y0) / n as f64;
    let mut out = vec![bx(x0 + 0.8, x1 - 0.8, y0 + 0.2, y1 - 0.2, z - 1.6, z - 0.5)];
    for i in 0..n {
        let y = y0 + w * i as f64;
        let (a, b) = (rng.uniform(0.0, 0.7), rng.uniform(0.0, 0.7));
        out.push(bx(x0 + a, x1 - b, y + g / 2.0, y + w - g / 2.0, z - 1.2, z - rng.uniform(0.0, 0.2)));
    }
    union(&out)
}

/// Log that broke off: from a to b, with splinters standing out of its end at b.
pub fn broken_log(cfg: &Cfg, a: V3, b: V3, r: f64, rng: &mut Rng) -> Manifold {
    let d = (b - a).unit();
    let s = d.cross(v(0.3, 0.9, 0.1)).unit();
    let t = d.cross(s);
    let mut out = vec![log(cfg, a, b, r, rng)];
    let k = rng.uniform(0.0, 6.0);
    for i in 0..4 {
        let q = k + 0.5 * PI * i as f64;
        let p = b + (s * q.cos() + t * q.sin()) * (0.42 * r);
        out.push(stake(cfg, p - d * 1.2, p + d * rng.uniform(1.6, 4.0), 0.38 * r));
    }
    union(&out)
}

/// Face-local gong of beaten iron, radius r, hanging on two ropes from z = 0: its center is r + 2 below that.
pub fn gong(cfg: &Cfg, r: f64) -> Manifold {
    let (c, s, b) = (-r - 2.0, cfg.seg(48), cfg.pick(0.55, 0.7));
    let ring = |rr: f64, k: f64| torus(rr, k, 10, s).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, c);
    let rope = cfg.pick(0.5, 0.65);
    let mut out = vec![
        cyl_y(0.0, c, r, -0.6, 0.6, s),
        ring(r - 0.3, b + 0.3),
        &ring(0.55 * r, b) + &sphere(1.0, 20).scale(0.32 * r, 1.4, 0.32 * r).translate(0.0, 0.0, c),
    ];
    out.extend([-1.0, 1.0].map(|q| rod(v(q * 0.5 * r, 0.0, c + 0.84 * r), v(q * 0.5 * r, 0.0, 0.3), rope, 10)));
    union(&out)
}

/// Cutters for the sockets at the ends (x, y, direction outward in degrees).
pub fn sockets(cfg: &Cfg, ends: &[[f64; 3]]) -> Manifold {
    union(&ends.iter().map(|&e| dogbone_socket(cfg, e, STEP_Z, 3.0, 2.4, 2.2, 4.0)).collect::<Vec<_>>())
}

/// Loose clip for one joint, lying on the step at (x, y).
pub fn clip(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    dogbone_clip(cfg, x, y, STEP_Z + 0.01, ang, 3.0, 2.4, 2.2, 4.0)
}

/// Center of the i-th log of a module whose left end is at x0.
pub fn log_x(x0: f64, i: usize) -> f64 {
    x0 + (i as f64 + 0.5) * PITCH
}

/// `m` without what reaches beyond the footprint of half sizes hx, hy.
pub fn within(m: &Manifold, hx: f64, hy: f64, cuts: &[Manifold]) -> Manifold {
    diff(&(m ^ &bx(-hx, hx, -hy, hy, 0.0, 130.0)), cuts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each small part is one closed body at both print targets and keeps to its room.
    #[test]
    fn parts_are_one_body() {
        let mut wrong = Vec::new();
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(207);
            let xs = [0, 1, 2, 3].map(|i| log_x(0.0, i));
            let flat = |_: f64, y: f64| ditch(y);
            let parts = [
                ("earth", earth(cfg, [-6.0, 6.0], [-HALF, BACK], rng, &[[0.0, 2.0, 80.0, 3.4]], flat), [-6.1, -12.8, -0.1, 6.1, 11.7, STEP_Z + 0.001]),
                ("revetment", revetment(cfg, -6.0, 6.0, &[0.0]), [-6.1, 10.2, -0.1, 6.1, HALF + 0.05, STEP_Z]),
                ("palings", palings(cfg, &xs, [0.0, 4.0 * PITCH], 26.0, rng), [-0.5, -11.2, 1.3, 11.8, -7.4, 32.5]),
                ("rail", rail(cfg, RAILS[0], 0.0, 10.0, &[3.0]), [-0.1, -13.0, 11.0, 10.1, -9.5, 15.0]),
                ("plank_wall", plank_wall(cfg, [-8.0, 8.0], [2.0, 24.0], rng), [-8.1, -2.2, 1.9, 8.1, PLANK_T + 0.7 + 0.56, 24.1]),
                ("decking", decking(cfg, [0.0, 20.0], [0.0, 18.0], 30.0, rng), [-0.1, -0.1, 28.3, 20.1, 18.1, 30.01]),
                ("broken_log", broken_log(cfg, v(0.0, 0.0, 0.0), v(1.0, 0.0, 9.0), 1.4, rng), [-2.0, -2.0, -0.3, 3.4, 2.0, 13.5]),
                ("gong", gong(cfg, 4.2), [-5.1, -1.6, -11.4, 5.1, 1.6, 0.6]),
            ];
            for (name, m, room) in parts {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                if bodies.len() != 1 {
                    wrong.push(format!("{name}, fdm {fdm}: bodies {bodies:?}"));
                }
                let b = bounds(&m);
                if (0..3).any(|i| b[i] < room[i] || b[i + 3] > room[i + 3]) {
                    wrong.push(format!("{name}, fdm {fdm}: {b:.2?} outside {room:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Clear width of the fire-step behind the logs.
    #[test]
    fn step_is_wide_enough() {
        assert!(HALF - 0.1 - (WALL_Y + 1.05 * LOG_R) > 20.0);
        assert!((ditch(WALL_Y + LOG_R) - STEP_Z).abs() < 1e-9);
    }
}
