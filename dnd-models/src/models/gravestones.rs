//! `gravestones` (1x1): the grave in front of the large headstone opens from below. A skeleton has its skull, its ribs and
//! both arms out of the broken earth: one hand pushes against the ground, the other one reaches up. The sexton is gone;
//! his spade still stands in the ground and his hat lies in front. A crow on the stone cross looks down and caws. The
//! large headstone carries a winged skull and worn lettering, and has lost a shoulder; the small one leans over a quiet
//! grave with a bunch of flowers on it.
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::bones::bone;
use crate::kits::monster::undead::skull_ops;
use crate::kits::talons::hand;
use crate::kits::undead::spline;
use crate::kits::village::{bx, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

/// Mean level of the turf.
const TURF: f64 = PH + 0.45;
/// Half the edge of the turf on the plate.
const EDGE: f64 = 11.1;
/// Middle of the open grave, and of the skeleton in it.
const GRAVE: [f64; 2] = [-4.1, 0.0];
/// Mounds of the open and of the quiet grave: middle above the turf, and radii.
const OPEN: (V3, V3) = (V3([-4.1, -0.6, -0.2]), V3([3.5, 5.8, 2.0]));
const QUIET: (V3, V3) = (V3([6.5, -6.6, -0.1]), V3([2.4, 3.5, 1.3]));

/// Point h above the turf.
fn at(x: f64, y: f64, h: f64) -> V3 {
    v(x, y, TURF + h)
}

/// Height of an ellipsoid mound (middle c above the turf, radii r) over the turf at (x, y), 0 beside it.
fn mound_top((c, r): (V3, V3), x: f64, y: f64) -> f64 {
    let k = 1.0 - ((x - c[0]) / r[0]).powi(2) - ((y - c[1]) / r[1]).powi(2);
    (c[2] + r[2] * k.max(0.0).sqrt()).max(0.0)
}

/// Turf, both mounds, the hole with the crust that broke up round it, and clods.
fn earth(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let relief = |cell: f64, seed: u64, amp: f64| {
        let n = Noise3::new(cell, seed);
        move |p: V3| amp * n.at(p)
    };
    let turf = Cuboid(at(0.0, 0.0, -0.6), v(EDGE, EDGE, 0.6), 0.25, M3::ID);
    let [gx, gy] = GRAVE;
    let mut ops = vec![
        add(Displace(turf, relief(1.6, 31, 0.16), 0.2), 0.0),
        add(Displace(Ellipsoid(at(OPEN.0[0], OPEN.0[1], OPEN.0[2]), OPEN.1, M3::ID), relief(1.1, 32, 0.28), 0.35), 0.5),
        add(Displace(Ellipsoid(at(QUIET.0[0], QUIET.0[1], QUIET.0[2]), QUIET.1, M3::ID), relief(1.3, 33, 0.14), 0.2), 0.5),
        sub(Displace(Ellipsoid(at(gx, gy, 1.7), v(2.9, 2.3, 1.7), M3::ID), relief(0.9, 34, 0.25), 0.3), 0.15),
    ];
    // plates of crust heaved up round the hole: the edge towards the hole is the higher one
    let n = 8;
    for k in 0..n {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let (out, along) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let tilt = rng.uniform(25.0, 50.0_f64).to_radians();
        let e = out * tilt.cos() - UP * tilt.sin();
        let (x, y) = (gx + 3.1 * a.cos(), gy + 2.7 * a.sin());
        let c = at(x, y, mound_top(OPEN, x, y) + 0.15);
        let size = v(rng.uniform(0.7, 1.0), rng.uniform(0.7, 1.05), cfg.pick(0.38, 0.55));
        ops.push(add(Displace(Cuboid(c, size, 0.15, M3([e, along, e.cross(along)])), relief(0.8, 40 + k, 0.12), 0.15), 0.1));
    }
    // clods round the open grave
    for _ in 0..34 {
        let (a, far) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.85, 1.25));
        let (x, y) = (gx + 3.7 * far * a.cos(), gy - 0.6 + 5.9 * far * a.sin());
        let r = rng.uniform(0.45, 0.75);
        // none on the headstone, none over the edge
        if y > 5.4 || x.abs().max(y.abs()) + r > EDGE - 0.3 {
            continue;
        }
        let turn = rng.uniforms(0.0, 90.0, 3);
        let size = v(r, r * rng.uniform(0.7, 1.0), r * 0.75);
        ops.push(add(Cuboid(at(x, y, mound_top(OPEN, x, y)), size, 0.3 * r, rot(turn[0], turn[1], turn[2])), 0.12));
    }
    ops
}

/// Slab with the outline `d(x, z)` and the half thickness t, its foot at the origin of `l`, inside |x| < w and z < h.
fn slab(l: Local, d: impl Fn(f64, f64) -> f64 + Send + Sync + 'static, t: f64, w: f64, h: f64, seed: u64) -> Op {
    let n = Noise3::new(0.8, seed);
    let e = l.r.extent(v(w, t, h / 2.0 + 0.5)) + V3::splat(0.2);
    let c = l.p(v(0.0, 0.0, h / 2.0 - 0.5));
    let f = move |p: V3| {
        let q = l.inv(p);
        smax(smax(d(q[0], q[2]), q[1].abs() - t, 0.25), -1.0 - q[2], 0.0) + 0.05 * n.at(p)
    };
    add(Func(f, c - e, c + e), 0.0)
}

/// Rows of worn lettering cut into the face y of a stone, each from x = -w to w at its height, with gaps.
fn lettering(cfg: &Cfg, l: &Local, y: f64, w: f64, rows: &[f64], rng: &mut Rng) -> Vec<Op> {
    let (r, gap) = cfg.choose((0.17, 0.5), (0.26, 1.15));
    let mut ops = Vec::new();
    for &z in rows {
        let mut x = -w;
        while x < w - 0.2 {
            let end = (x + rng.uniform(0.4, 1.3)).min(w);
            ops.push(sub(l.cone(v(x, y, z), v(end, y, z + rng.uniform(-0.06, 0.06)), r, r), 0.05));
            x = end + gap;
        }
    }
    ops
}

/// The large headstone behind the open grave.
fn large_stone(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let l = Local { c: at(-4.2, 7.9, 0.0), r: rot(-5.0, -3.0, 4.0), s: 1.0 };
    let t = cfg.pick(0.85, 1.0);
    // a round arch between two small shoulders
    let outline = |x: f64, z: f64| {
        let body = (x.abs() - 3.3).max(z - 8.3);
        body.min(x.hypot(z - 9.0) - 2.2).min((x.abs() - 2.4).hypot(z - 8.3) - 0.9)
    };
    let mut ops = vec![
        slab(l, outline, t, 3.3, 11.2, 51),
        add(l.cuboid(v(0.0, 0.0, 0.2), v(3.8, t + 0.5, 0.8), 0.2, M3::ID), 0.05),
        // the lost shoulder
        sub(l.ell(v(-3.5, 0.0, 9.0), v(1.5, 2.5, 1.0), rot(0.0, 35.0, 0.0)), 0.05),
        sub(l.ell(v(-2.8, -0.5, 9.4), v(0.7, 2.5, 0.7), M3::ID), 0.05),
    ];
    // winged skull in the arch
    let y = -t;
    for s in [-1.0, 1.0] {
        for (x, z) in [(1.75, 9.75), (1.9, 9.1), (1.65, 8.5)] {
            let r = cfg.pick(0.3, 0.36);
            ops.push(add(l.cone(v(s * 0.5, y, 9.0), v(s * x, y, z), r, r * 0.85), 0.04));
        }
    }
    ops.push(add(l.ball(v(0.0, y, 9.45), v(0.95, 0.55, 0.95)), 0.05));
    ops.push(add(l.cuboid(v(0.0, y, 8.5), v(0.55, 0.42, 0.5), 0.15, M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(sub(l.sphere(v(s * 0.4, y - 0.5, 9.35), cfg.pick(0.27, 0.32)), 0.04));
    }
    if !cfg.fdm {
        ops.push(sub(l.cone(v(0.0, y - 0.55, 8.95), v(0.0, y - 0.5, 8.8), 0.1, 0.16), 0.03));
        for x in [-0.25, 0.0, 0.25] {
            ops.push(sub(l.cone(v(x, y - 0.42, 8.2), v(x, y - 0.42, 8.55), 0.07, 0.07), 0.02));
        }
    }
    // frame and lettering
    let r = cfg.pick(0.17, 0.25);
    let frame = [[-2.7, 1.6], [-2.7, 7.6], [2.7, 7.6], [2.7, 1.6]].map(|[x, z]| l.p(v(x, y, z)));
    ops.push(sub(Tube::new(&frame, &[r; 4], false), 0.05));
    ops.extend(lettering(cfg, &l, y, 1.9, cfg.choose(&[6.7, 5.7, 4.7, 3.7, 2.7], &[6.3, 4.8, 3.3]), rng));
    // a crack runs through the stone from the right edge
    for side in [-t, t] {
        let crack = [[3.4, 5.4], [2.3, 5.0], [1.7, 4.1], [0.7, 3.8], [0.2, 2.9]].map(|[x, z]| l.p(v(x, side, z)));
        ops.push(sub(Tube::new(&crack, &[0.26, 0.24, 0.2, 0.18, 0.12], false), 0.04));
    }
    // the broken shoulder at the foot of the stone
    ops.push(add(Cuboid(at(-9.6, 7.0, 0.35), v(0.95, 0.7, 0.55), 0.15, rot(12.0, -20.0, 35.0)), 0.05));
    ops
}

/// The small headstone at the quiet grave, leaning forward.
fn small_stone(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let l = Local { c: at(6.4, -1.4, 0.0), r: rot(9.0, 6.0, -8.0), s: 1.0 };
    let t = cfg.pick(0.75, 1.0);
    let mut ops = vec![slab(l, |x, z| (x.abs() - 2.3).max(z - 4.3).min(x.hypot(z - 4.3) - 2.3), t, 2.3, 6.6, 52)];
    let y = -t;
    let g = cfg.pick(0.2, 0.28);
    ops.push(sub(l.cone(v(0.0, y, 3.5), v(0.0, y, 5.9), g, g), 0.05));
    ops.push(sub(l.cone(v(-0.85, y, 5.1), v(0.85, y, 5.1), g, g), 0.05));
    ops.extend(lettering(cfg, &l, y, 1.5, cfg.choose(&[2.8, 2.0], &[2.4]), rng));
    // chips in the edge
    ops.push(sub(l.ball(v(1.95, -0.6, 6.0), v(0.6, 0.8, 0.5)), 0.08));
    ops.push(sub(l.ball(v(-2.45, 0.3, 3.4), v(0.45, 1.6, 0.6)), 0.08));
    ops
}

/// The stone cross with a ring on two steps, and the crow on top of it.
fn cross(cfg: &Cfg) -> Vec<Op> {
    let l = Local { c: at(6.4, 6.5, 0.0), r: rot(-2.0, -4.0, -6.0), s: 1.0 };
    let n = Noise3::new(0.8, 53);
    let block = |q: V3, e: V3| l.cuboid(q, e, 0.2, M3::ID);
    let shaft = Displace(block(v(0.0, 0.0, 7.1), v(0.95, 0.75, 6.2)), move |p: V3| 0.05 * n.at(p), 0.06);
    let mut ops = vec![
        add(block(v(0.0, 0.0, 0.2), v(2.7, 2.3, 0.7)), 0.0),
        add(block(v(0.0, 0.0, 1.3), v(1.9, 1.6, 0.6)), 0.05),
        add(shaft, 0.05),
        add(block(v(0.0, 0.0, 10.0), v(3.2, 0.75, 0.9)), 0.05),
        add(Ring(l.p(v(0.0, 0.0, 10.0)), l.r.0[1], 2.4, cfg.pick(0.45, 0.55)), 0.05),
        // wider ends, and a boss in the middle
        add(block(v(0.0, 0.0, 13.3), v(1.2, 0.85, 0.45)), 0.05),
        add(l.ball(v(0.0, -0.7, 10.0), v(0.75, 0.55, 0.75)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(block(v(s * 3.1, 0.0, 10.0), v(0.45, 0.85, 1.15)), 0.05));
    }
    if !cfg.fdm {
        // a zigzag cut into the shaft
        let zigzag = (0..9).map(|k| l.p(v(if k % 2 == 0 { -0.5 } else { 0.5 }, -0.75, 2.6 + 0.65 * k as f64))).collect::<Vec<_>>();
        ops.push(sub(Tube::new(&zigzag, &[0.15; 9], false), 0.04));
    }
    // a chipped step
    ops.push(sub(l.ball(v(-2.6, -2.2, 1.0), v(0.9, 0.7, 0.6)), 0.08));
    ops.extend(crow(cfg, l.p(v(0.0, 0.0, 13.7))));
    ops
}

/// Crow with its feet at `foot`, cawing down at the skeleton.
fn crow(cfg: &Cfg, foot: V3) -> Vec<Op> {
    let l = Local { c: foot, r: rot(0.0, 0.0, -52.0), s: 1.0 };
    let (leg, tip) = (cfg.pick(0.33, 0.55), cfg.r_feature(0.2));
    let mut ops = vec![
        add(l.ell(v(0.0, 0.15, 1.45), v(0.9, 1.5, 0.92), rot(-22.0, 0.0, 0.0)), 0.0),
        add(l.ball(v(0.0, -1.15, 2.45), v(0.68, 0.8, 0.66)), 0.4),
        add(l.cuboid(v(0.0, 2.05, 0.75), v(0.6, 1.2, cfg.pick(0.33, 0.6)), cfg.pick(0.2, 0.45), rot(-24.0, 0.0, 0.0)), 0.2),
    ];
    if cfg.fdm {
        ops.push(add(l.cone(v(0.0, -1.6, 2.35), v(0.0, -2.5, 2.1), 0.55, tip), 0.1));
    } else {
        ops.push(add(l.cone(v(0.0, -1.6, 2.4), v(0.0, -2.6, 2.05), 0.36, tip), 0.05));
        ops.push(add(l.cone(v(0.0, -1.45, 2.15), v(0.0, -2.0, 1.4), 0.32, tip), 0.05));
    }
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell(v(s * 0.76, 0.5, 1.45), v(0.36, 1.65, 0.72), rot(-26.0, 0.0, s * 5.0)), cfg.pick(0.05, 0.25)));
        ops.push(add(l.cone(v(s * 0.42, -0.1, 0.9), v(s * 0.45, -0.25, -0.1), leg, leg), 0.1));
        if !cfg.fdm {
            ops.push(add(l.sphere(v(s * 0.55, -1.4, 2.62), 0.17), 0.03));
            for (a, b) in [(1.75, 1.0), (1.35, 0.65)] {
                ops.push(sub(l.cone(v(s * 1.12, 0.2, a), v(s * 0.98, 1.5, b), 0.1, 0.1), 0.05));
            }
        }
    }
    ops
}

/// The parts mirrored at the plane through `o` with the unit normal `n`.
fn mirrored(ops: Vec<Op>, o: V3, n: V3) -> Vec<Op> {
    let flip = move |p: V3| p - n * (2.0 * (p - o).dot(n));
    ops.into_iter()
        .map(|op| {
            let (lo, hi) = op.prim.bbox();
            let c = flip((lo + hi) * 0.5);
            // the mirrored box fits into the ball round the box
            let r = V3::splat((hi - lo).len() / 2.0);
            Op { cut: op.cut, prim: Box::new(Func(move |p: V3| op.prim.at(flip(p)), c - r, c + r)), k: op.k }
        })
        .collect()
}

/// The two bones of a forearm.
fn forearm(cfg: &Cfg, elbow: V3, wrist: V3, across: V3) -> Vec<Op> {
    if cfg.fdm {
        return bone(cfg, elbow, wrist, 0.6, 0.8);
    }
    let r = cfg.r_feature(0.32);
    let mid = elbow.lerp(wrist, 0.5);
    let mut ops = vec![add(Sphere(elbow, 0.62), 0.1), add(Sphere(wrist, 0.5), 0.1)];
    for s in [-1.0, 1.0] {
        let pts = spline(&[elbow + across * (0.25 * s), mid + across * (0.52 * s), wrist + across * (0.25 * s)], 4);
        ops.push(add(Tube::new(&pts, &vec![r; pts.len()], false), 0.08));
    }
    ops
}

/// The skeleton, out of the ground down to its ribs.
fn skeleton(cfg: &Cfg) -> Vec<Op> {
    let [gx, gy] = GRAVE;
    let p = |x: f64, y: f64, h: f64| at(gx + x, gy + y, h);
    let (mut ops, skull) = skull_ops(cfg, p(0.0, -0.5, 5.85), rot(-8.0, 5.0, 12.0), 0.8, 24.0, !cfg.fdm);
    // spine and neck
    let line = spline(&[p(0.0, 1.3, -0.6), p(0.0, 1.45, 1.4), p(0.0, 1.05, 3.2), skull.base + UP * 0.3], 4);
    ops.push(add(Tube::new(&line, &vec![cfg.pick(0.42, 0.6); line.len()], false), 0.1));
    for q in line.iter().step_by(2) {
        ops.push(add(Sphere(*q, cfg.pick(0.6, 0.7)), 0.05));
        ops.push(add(Cone(*q, *q + v(0.0, 0.85, -0.3), cfg.pick(0.32, 0.5), cfg.r_feature(0.3)), 0.05));
    }
    // breastbone; ribs from the spine round to it, lower in front
    ops.push(add(Cone(p(0.0, -1.2, 2.75), p(0.0, -1.55, -0.4), 0.5, 0.45), 0.1));
    let r = cfg.r_feature(0.33);
    let ribs: &[(f64, f64)] = cfg.choose(&[(2.95, 1.6), (2.1, 2.15), (1.2, 2.45)], &[(2.8, 1.7), (1.3, 2.35)]);
    for &(h, w) in ribs {
        for s in [-1.0, 1.0] {
            let pts = linspace(85.0, -80.0, 12)
                .map(|a: f64| {
                    let (sin, cos) = a.to_radians().sin_cos();
                    p(s * w * cos, 1.4 * sin, h - 0.35 * (1.0 - sin))
                })
                .collect::<Vec<_>>();
            ops.push(add(Tube::new(&pts, &[r; 12], false), 0.08));
        }
    }
    // collarbones, shoulder blades and upper arms
    let shoulders = [p(-2.7, 0.3, 3.2), p(2.7, 0.3, 3.2)];
    let elbows = [p(-6.1, -0.4, 4.4), p(5.7, -1.0, 3.5)];
    let wrists = [p(-4.8, -3.0, 0.95), p(6.0, -2.2, 7.6)];
    for i in 0..2 {
        let s = [-1.0, 1.0][i];
        ops.push(add(Cone(p(0.25 * s, -1.15, 2.8), shoulders[i], cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.1));
        ops.push(add(Ellipsoid(p(1.75 * s, 1.25, 2.5), v(1.0, cfg.pick(0.38, 0.55), 1.25), rot(0.0, -18.0 * s, -15.0 * s)), 0.1));
        ops.push(add(Cone(p(1.9 * s, 1.1, 3.2), shoulders[i], cfg.r_haft(0.4), 0.5), 0.1));
        ops.push(add(Sphere(shoulders[i], 0.72), 0.1));
        ops.extend(bone(cfg, shoulders[i], elbows[i], 0.48, 0.75));
    }
    ops.extend(forearm(cfg, elbows[0], wrists[0], v(1.0, 0.3, 0.2).unit()));
    ops.extend(forearm(cfg, elbows[1], wrists[1], v(1.0, 0.0, 0.0)));
    // the right hand pushes against the ground; the left one, the mirror image of what `hand` makes, reaches up
    ops.extend(hand(cfg, wrists[0], v(0.12, -1.0, -0.25), v(0.0, 0.0, -1.0), 0.8, 13.0, 14.0, 0.4));
    let (reach, palm) = (v(-0.12, -0.3, 1.0).unit(), v(0.0, -1.0, 0.0));
    let side = palm.cross(reach).unit();
    ops.extend(mirrored(hand(cfg, wrists[1], reach, palm, 0.8, 16.0, 19.0, 0.4), wrists[1], side));
    ops
}

/// What the sexton left: his spade in the ground and his hat.
fn left_behind(cfg: &Cfg) -> Vec<Op> {
    let l = Local { c: at(-9.2, -7.6, 0.0), r: rot(-6.0, 2.0, 14.0), s: 1.0 };
    let (r, half) = (cfg.r_haft(0.5), cfg.pick(0.36, 0.55));
    let mut ops = vec![
        add(l.cuboid(v(0.0, 0.0, 0.9), v(1.15, half, 1.7), 0.2, M3::ID), 0.0),
        add(l.cuboid(v(0.0, 0.0, 2.55), v(1.3, half + 0.12, 0.3), 0.15, M3::ID), 0.05),
        add(l.cone(v(0.0, 0.0, 1.2), v(0.0, 0.0, 4.6), 0.45, 0.72), 0.1),
        add(l.cone(v(0.0, 0.0, 2.5), v(0.0, 0.0, 12.2), r, r), 0.05),
        add(l.cone(v(-1.25, 0.0, 12.2), v(1.25, 0.0, 12.2), r + 0.05, r + 0.05), 0.15),
        // earth heaped against the blade
        add(Ellipsoid(at(-9.2, -7.9, 0.0), v(1.5, 1.0, 0.7), M3::ID), 0.3),
    ];
    let hat = Local { c: at(0.9, -8.5, 0.55), r: rot(-10.0, 9.0, 20.0), s: 1.0 };
    ops.extend([
        add(hat.ball(v(0.0, 0.0, -0.15), v(1.9, 1.75, cfg.pick(0.45, 0.6))), 0.0),
        add(Ring(hat.p(v(0.0, 0.0, -0.1)), hat.r.0[2], 1.75, cfg.pick(0.32, 0.5)), 0.1),
        add(hat.cone(v(0.0, 0.0, 0.1), v(0.0, 0.0, 0.85), 1.2, 1.0), 0.15),
        add(Ring(hat.p(v(0.0, 0.0, 0.4)), hat.r.0[2], 1.05, cfg.pick(0.3, 0.4)), 0.05),
        // the dent in its crown
        sub(hat.ball(v(0.0, 0.0, 2.05), v(0.45, 0.9, 0.55)), 0.2),
        // filled below the brim, so that it lies flat on the turf
        add(Ellipsoid(at(0.9, -8.5, 0.0), v(1.6, 1.45, 0.6), M3::ID), 0.1),
    ]);
    ops
}

/// A bunch of flowers on the quiet grave, its blossoms towards the stone.
fn flowers(cfg: &Cfg) -> Vec<Op> {
    let on = |x: f64, y: f64, h: f64| at(x, y, mound_top(QUIET, x, y) + h);
    let mut ops = Vec::new();
    let heads: &[[f64; 2]] =
        cfg.choose(&[[5.3, -5.6], [6.4, -4.9], [7.5, -5.4], [5.9, -6.3], [7.1, -6.4]], &[[5.4, -5.6], [7.4, -5.4], [6.5, -6.6]]);
    let tie = on(6.4, -7.9, 0.2);
    let r = cfg.r_haft(0.32);
    for (k, &[x, y]) in heads.iter().enumerate() {
        let c = on(x, y, 0.4);
        ops.push(add(Cone(tie, c, r, r), 0.05));
        ops.push(add(Cone(tie, tie + (tie - c).with_z(0.0).unit() * 1.3 - UP * 0.15, r, r), 0.05));
        if cfg.fdm {
            ops.push(add(Sphere(c, 0.75), 0.05));
            continue;
        }
        for i in 0..5 {
            let a = 2.0 * PI * (i as f64 / 5.0 + 0.13 * k as f64);
            ops.push(add(Sphere(c + v(a.cos(), a.sin(), 0.1) * 0.45, 0.32), 0.04));
        }
        ops.push(add(Sphere(c + UP * 0.22, 0.32), 0.0));
    }
    ops.push(add(Sphere(tie, 0.6), 0.1));
    ops
}

/// Tufts of grass at the stones and between the graves.
fn grass(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    for [x, y] in [[0.4, 8.9], [-7.6, 9.4], [2.6, 4.4], [9.7, -1.7], [3.5, -2.8], [3.7, -9.7], [-9.7, 3.6], [9.7, 3.3], [-5.2, -9.6]] {
        for _ in 0..cfg.choose(6, 4) {
            let (a, h) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(1.4, 2.5));
            let d = v(a.cos(), a.sin(), 0.0);
            let foot = at(x, y, -0.2) + d * 0.3;
            let blade = spline(&[foot, foot + d * 0.25 + UP * (h * 0.6), foot + d * 0.8 + UP * h], 4);
            let rs = linspace(cfg.pick(0.42, 0.6), cfg.r_feature(0.3), blade.len()).collect::<Vec<_>>();
            ops.push(add(Tube::new(&blade, &rs, false), 0.08));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2330);
    let mut ops = earth(cfg, &mut rng);
    ops.extend(large_stone(cfg, &mut rng));
    ops.extend(small_stone(cfg, &mut rng));
    ops.extend(cross(cfg));
    ops.extend(skeleton(cfg));
    ops.extend(left_behind(cfg));
    ops.extend(flowers(cfg));
    ops.extend(grass(cfg, &mut rng));
    // a bone from an older grave in front of the mound
    ops.extend(bone(cfg, at(-4.6, -8.3, 0.15), at(-1.9, -7.2, 0.2), 0.45, 0.75));
    let half = S / 2.0 - 0.4;
    let scene = &solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6)) ^ &bx(-half, half, -half, half, PH - 0.3, 40.0);
    Ok(Built { pieces: vec![("prop", union(&[plate(S, S), scene]))], info: Vec::new() })
}
