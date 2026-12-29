//! Elephant (#1088), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old savanna bull that the
//! ivory hunters came for. Ears spread, he comes down on a dropped shield, a hunter's spear already in the curl of his
//! trunk; the egret on his back has seen it all before.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, smoothstep, v};
use crate::kits::common;
use crate::kits::insect::polygon;
use crate::kits::monster::num::one_piece;
use crate::kits::pachyderm::{eye, leg, trunk, tusk};
use crate::kits::sculpt::hull;
use crate::kits::undead::{even, spline, taper};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Op, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Middle of the spear in the frame of the head, where the trunk goes round it, and its direction.
const GRIP: V3 = v(0.0, -11.4, 6.6);
const SHAFT: V3 = v(1.0, 0.06, 0.2);

/// An African bull's ear spread wide, on side sg: a broad leaf from the temple out (u) and up (w), its upper rim folded
/// back, with veins on the front.
fn ear(cfg: &Cfg, ll: &Local, sg: f64) -> Vec<Op> {
    let edge = [
        [-0.8, 3.6], [1.5, 5.4], [4.5, 6.1], [7.5, 5.3], [9.3, 3.0], [9.5, 0.2], [8.4, -2.8], [6.4, -5.4], [4.6, -7.4],
        [3.2, -8.1], [2.0, -7.0], [0.8, -4.6], [-0.8, -3.4], [-0.8, 3.6],
    ];
    let line = spline(&edge.map(|[a, b]| v(a, b, 0.0)), 4);
    let poly = line[..line.len() - 1].iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>();
    let (s, c) = 20.0_f64.to_radians().sin_cos();
    let fr = Local { c: ll.p(v(sg * 3.9, 1.2, 0.4)), r: ll.r * M3([v(sg * c, s, 0.0), v(sg * s, -c, 0.0), UP]), s: 1.0 };
    let (thin, thick) = (cfg.pick(0.5, 0.72), cfg.pick(0.85, 1.0));
    let vein = cfg.pick(0.13, 0.0);
    let leaf = {
        let fr = Local { c: fr.c, r: fr.r, s: 1.0 };
        move |p: V3| {
            let V3([a, n, b]) = fr.inv(p);
            let mid = 0.07 * a.max(0.0) * (0.75 * a + 0.35 * b).sin() - 0.06 * (b - 2.0).max(0.0).powi(2);
            let rim = polygon([a, b], &poly);
            let fan = (b - 1.0).atan2(a + 2.5);
            let rib = vein * (0.5 + 0.5 * (13.0 * fan + 0.25 * a).cos()).powi(5) * smoothstep(-0.3, -1.6, rim) * smoothstep(0.5, 2.5, a);
            let half = interp(a, &[0.0, 5.0], &[thick, thin]);
            0.8 * smax(rim, (n - mid).abs() - half - if n > mid { rib } else { 0.0 }, 0.45)
        }
    };
    let corners = (0..8).map(|i| {
        let far = |bit: usize, lo: f64, hi: f64| if i >> bit & 1 == 0 { lo } else { hi };
        fr.p(v(far(0, -1.1, 10.0), far(1, -2.4, 1.9), far(2, -8.6, 6.7)))
    });
    let (lo, hi) = corners.fold((V3::splat(1e3), V3::splat(-1e3)), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let mut ops = vec![add(Func(leaf, lo, hi), 0.7)];
    // tears in the rim, by which his keepers would know him
    let nicks: &[[f64; 3]] = if sg > 0.0 { &[[9.7, -0.6, 0.95], [6.0, -6.2, 0.6]] } else { &[[8.9, 4.2, 0.75]] };
    for &[a, b, r] in nicks {
        ops.push(sub(Cone(fr.p(v(a, -3.0, b)), fr.p(v(a, 3.0, b)), r, r), 0.15));
    }
    ops
}

/// Returns (skin, details over the wrinkles).
fn head(cfg: &Cfg, ll: &Local) -> (Vec<Op>, Vec<Op>) {
    let (mut mm, mut dd) = (Vec::new(), Vec::new());
    mm.push(add(ll.ball(v(0.0, 0.3, 0.6), v(4.3, 4.3, 4.6)), 1.5)); // skull
    mm.push(add(ll.ball(v(0.0, 0.4, 3.4), v(3.3, 3.3, 3.2)), 1.6)); // low, round crown
    mm.push(add(ll.ell(v(0.0, -2.2, -1.8), v(3.1, 2.9, 4.2), rot(-10.0, 0.0, 0.0)), 1.4)); // face
    mm.push(add(ll.ball(v(0.0, 0.2, -4.2), v(2.3, 2.8, 2.2)), 1.2)); // jaw
    mm.push(add(ll.cone(v(0.0, -1.2, -5.0), v(0.0, -3.4, -6.6), 1.3, 0.6), 0.6)); // lower lip
    for sg in [-1.0, 1.0] {
        mm.push(add(ll.ell(v(sg * 2.5, -3.1, 1.3), v(1.3, 1.2, 0.95), rot(0.0, sg * 14.0, 0.0)), 0.7)); // brow
        mm.push(sub(ll.ball(v(sg * 4.3, -2.6, 2.6), v(1.0, 1.3, 1.2)), 0.8)); // hollow temple of an old animal
        mm.push(add(ll.cone(v(sg * 1.9, -2.2, -2.6), v(sg * 2.7, -4.6, -5.2), 1.75, 1.55), 0.7)); // tusk sheath
        mm.extend(ear(cfg, ll, sg));
        dd.extend(eye(ll, sg, v(sg * 3.05, -3.0, 0.15)));
        // the left tusk is worn shorter: he works with that one
        let end = if sg > 0.0 { v(4.5, -10.9, -6.1) } else { v(-4.3, -12.5, -4.6) };
        let line = [v(sg * 2.4, -3.6, -4.2), v(sg * 3.4, -6.1, -6.5), v(sg * 4.3, -8.8, -7.2), end];
        dd.extend(tusk(cfg, ll, &spline(&line, 13)));
    }
    // down from the brow, up in front of the face, and once round the spear from behind over the top
    let axis = SHAFT.unit();
    let back = v(0.0, 1.0, 0.0).perp(axis).unit();
    let up = axis.cross(back);
    let mut line = vec![
        v(0.0, -2.6, -1.0),
        v(0.0, -4.9, -3.8),
        v(0.2, -7.4, -5.0),
        v(0.7, -9.9, -3.2),
        v(1.1, -10.5, 0.6),
        v(1.2, -10.1, 4.2),
    ];
    line.extend((0..=6).map(|i| {
        let t = i as f64 / 6.0;
        let a = (300.0 * t).to_radians();
        GRIP + axis * (1.15 - 2.5 * t) + (back * a.cos() + up * a.sin()) * (1.45 - 0.15 * t)
    }));
    dd.extend(trunk(cfg, ll, &spline(&line, 16), (&[0.0, 0.1, 0.3, 0.5, 0.85, 1.0], &[2.5, 2.1, 1.6, 1.25, 0.98, 1.0])));
    (mm, dd)
}

/// The hunter's spear in the trunk: a leaf blade on one end, snapped at the other.
fn spear(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let d = SHAFT.unit();
    let side = v(0.0, 0.0, 1.0).perp(d).unit();
    let flat = d.cross(side);
    let r = cfg.pick(0.5, 0.6);
    let (a, b) = (GRIP - d * 8.0, GRIP + d * 8.4);
    let mut ops = vec![add(ll.cone(a, b, r, r), 0.1)];
    ops.push(add(ll.ell(b + d * 2.4, v(1.15, cfg.pick(0.5, 0.65), 2.7), M3([side, flat, d])), 0.1));
    ops.push(add(ll.cone(b + d * 0.2, b + d * 4.4, cfg.pick(0.55, 0.68), cfg.pick(0.35, 0.5)), 0.15)); // midrib
    for t in [0.3, 0.9, 1.5] {
        ops.push(add(ll.cone(b - d * t, b - d * (t + 0.12), r + 0.2, r + 0.2), 0.04)); // lashing
    }
    ops.push(add(ll.cone(a, a - d * 1.3 + side * 0.35, r * 0.9, cfg.pick(0.34, 0.5)), 0.05));
    ops.push(sub(ll.ell(a - d * 0.9 - side * 0.65, v(0.55, 0.8, 1.0), M3([side, flat, d])), 0.05));
    ops
}

/// A round wooden shield with an iron rim and boss, split in two under the forefoot; c is its middle on the ground.
fn shield(c: V3, yaw: f64) -> Vec<Op> {
    const R: f64 = 4.7;
    let half = |sg: f64, tilt: f64| {
        let ll = Local { c: c + rot(0.0, 0.0, yaw) * v(sg * 0.2, 0.0, 0.0), r: rot(0.0, 0.0, yaw) * rot(0.0, -sg * tilt, 0.0), s: 1.0 };
        let f = move |p: V3| {
            let V3([x, y, z]) = ll.inv(p);
            let r = x.hypot(y);
            let seam = 0.13 * (1.0 - ((x / 1.55 - 0.5) - (x / 1.55 - 0.5).round()).abs() * 1.55 / 0.16).max(0.0);
            let top = 0.95 * (1.0 - (r / R).powi(2)) + 0.45 - if r < R - 0.9 { seam } else { 0.0 };
            let board = smax((0.9 * (z - top)).max(-z - 0.6), r - R, 0.15);
            let rim = (r - R + 0.35).hypot(z - 0.35) - 0.62;
            let boss = (r / 1.5).hypot((z - 1.0) / 1.25) - 1.0;
            let rivets = (0..10)
                .map(|i| {
                    let a = TAU * (i as f64 + 0.5) / 10.0;
                    (v(x, y, z) - v((R - 0.35) * a.cos(), (R - 0.35) * a.sin(), 0.95)).len() - 0.36
                })
                .fold(f64::INFINITY, f64::min);
            // the break runs along the grain, with splinters
            let zig = 0.45 * ((y / 1.3).rem_euclid(1.0) - 0.5).abs() + 0.18 * (3.1 * y).sin();
            smax(board.min(rim).min(1.25 * boss).min(rivets), 0.15 - sg * (x - zig), 0.08) * 0.85
        };
        let m = v(R + 0.8, R + 0.8, 3.2);
        add(Func(f, c - m, c + m), 0.05)
    };
    vec![half(1.0, 9.0), half(-1.0, 6.0)]
}

/// Kettle helmet lying on its side at c.
fn helmet(cfg: &Cfg, c: V3, turn: M3) -> Vec<Op> {
    let ll = Local { c, r: turn, s: 1.0 };
    let mut ops = vec![add(ll.ball(v(0.0, 0.0, 0.2), v(1.9, 1.9, 2.3)), 0.0)];
    ops.push(add(ll.ball(v(0.0, 0.0, 0.0), v(3.1, 3.1, cfg.pick(0.55, 0.7))), 0.25));
    ops.push(sub(ll.ball(v(0.0, 0.0, -0.6), v(1.35, 1.35, 1.6)), 0.1)); // empty inside
    let comb = linspace(-80.0, 80.0, 13).map(|a: f64| ll.p(v(0.0, 1.9 * a.to_radians().sin(), 0.2 + 2.3 * a.to_radians().cos())));
    ops.push(add(even(&comb.collect::<Vec<_>>(), 0.34), 0.1));
    for i in 0..8 {
        let a = TAU * i as f64 / 8.0;
        ops.push(add(ll.sphere(v(1.95 * a.cos(), 1.95 * a.sin(), 0.75), 0.3), 0.05));
    }
    ops
}

/// Cattle egret standing at p, facing along yaw (0: -Y), looking back over its shoulder.
fn egret(cfg: &Cfg, p: V3, yaw: f64) -> Vec<Op> {
    let ll = Local { c: p, r: rot(0.0, 0.0, yaw), s: 1.0 };
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        let r = cfg.pick(0.36, 0.5);
        ops.push(add(ll.cone(v(s * 0.6, 0.1, -0.6), v(s * 0.5, 0.2, 1.6), r, r), 0.15));
    }
    ops.push(add(ll.ell(v(0.0, 0.35, 2.3), v(0.95, 1.75, 1.05), rot(22.0, 0.0, 0.0)), 0.3));
    ops.push(add(ll.cone(v(0.0, 1.3, 1.9), v(0.0, 2.5, 1.35), 0.6, cfg.pick(0.38, 0.5)), 0.3)); // tail
    let neck = [v(0.0, -0.7, 2.7), v(0.0, -1.35, 3.4), v(0.0, -0.95, 4.2), v(0.1, -1.1, 4.95)].map(|q| ll.p(q));
    ops.push(add(taper(&spline(&neck, 5), 0.72, 0.48), 0.3));
    let look = rot(0.0, 0.0, 55.0);
    let (h, d) = (v(0.1, -1.15, 5.15), look * v(0.0, -1.0, -0.12));
    ops.push(add(ll.ell(h, v(0.58, 0.78, 0.6), look), 0.15));
    ops.push(add(ll.cone(h + d * 0.5, h + d * 1.9, 0.38, cfg.pick(0.3, 0.46)), 0.1));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            ops.push(sub(ll.sphere(h + look * v(s * 0.58, -0.25, 0.1), 0.13), 0.03));
            // edge of the folded wing
            let line = [v(s * 0.75, -0.8, 2.9), v(s * 1.02, 0.4, 2.05), v(s * 0.55, 1.9, 1.6)].map(|q| ll.p(q));
            ops.push(sub(even(&spline(&line, 5), 0.13), 0.06));
        }
    }
    ops
}

/// Furrowed hide: long level wrinkles crossed by short upright ones, deeper low on the legs and at the throat.
fn wrinkles(cfg: &Cfg, f: &mut Field, seed: u64, ground: f64, quiet: &[(V3, V3, f64)]) {
    let n = [0, 7, 13].map(|i| Noise3::with_size(1.0, seed + i, 96));
    let groove = |q: f64, w: f64| (1.0 - q.abs() / w).clamp(0.0, 1.0);
    let depth = cfg.pick(1.0, 0.0);
    f.ripple(0.7, |p| {
        let V3([x, y, z]) = p;
        let low = 0.7 + 0.6 * smoothstep(12.0, 5.0, z - ground);
        let level = groove(n[0].at(v(x / 2.1, y / 2.1, z / 0.62)), 0.13);
        let upright = groove(n[1].at(v(x / 0.8, y / 0.8, z / 2.0)), 0.1);
        let sag = n[2].at(v(x / 2.6, y / 2.6, z / 3.6));
        (0.17 * depth * low * level + 0.1 * depth * upright + 0.13 * sag) * (1.0 - 0.85 * common::capsule_weight(p, quiet))
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1089;
    let diam = 50.0;
    let (rrr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let gg = 0.5; // soil over the base top
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + gg + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 36.0), cfg.vox(0.16));
    // body: high shoulders, a hollow back, high hips; bones show through the hide
    let (mut ops, mut nails) = (Vec::new(), Vec::new());
    ops.push(add(Ellipsoid(vv(0.0, 10.8, 15.5), v(5.8, 5.8, 6.4), M3::ID), 0.0)); // hips
    ops.push(add(Ellipsoid(vv(0.0, 5.0, 14.3), v(6.9, 8.8, 6.7), M3::ID), 2.0)); // barrel
    ops.push(add(Ellipsoid(vv(0.0, -0.3, 16.2), v(6.0, 5.9, 6.9), M3::ID), 2.0)); // shoulders
    ops.push(add(Cone(vv(0.0, -1.5, 17.6), vv(0.3, -6.0, 19.6), 5.1, 4.0), 1.6)); // neck
    let ridge = [vv(0.0, -2.0, 22.1), vv(0.0, 2.6, 21.6), vv(0.0, 6.6, 20.8), vv(0.0, 10.4, 21.5), vv(0.0, 14.2, 19.6)];
    ops.push(add(even(&spline(&ridge, 6), 0.8), 1.5));
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(vv(s * 4.4, 0.6, 17.6), v(1.7, 2.4, 4.4), rot(-12.0, s * 14.0, 0.0)), 1.4)); // shoulder blade
        ops.push(add(Sphere(vv(s * 3.7, 9.4, 19.6), 1.5), 1.6)); // hip bone
        ops.push(sub(Ellipsoid(vv(s * 7.6, 7.9, 16.2), v(1.3, 1.5, 3.0), M3::ID), 1.4)); // hollow flank
    }
    let sl = 1.3; // the shield under the left forefoot
    let feet = [[5.4, -7.6], [-4.7, 2.0], [4.5, 13.2], [-4.5, 8.2]];
    for (jt, r, belly, yaw) in [
        (
            vec![vv(4.0, -2.4, 13.0), vv(5.0, -4.8, 8.4), vv(5.3, -6.8, 4.6), vv(5.4, -7.6, sl + 1.7)],
            vec![3.0, 2.6, 2.15, 2.3],
            Ellipsoid(vv(4.0, -1.6, 14.0), v(2.6, 3.5, 5.0), rot(-14.0, 0.0, 0.0)),
            8.0,
        ),
        (
            vec![vv(-4.0, 0.2, 13.0), vv(-4.6, 0.8, 8.0), vv(-4.6, 1.9, 4.2), vv(-4.7, 2.0, 1.9)],
            vec![3.0, 2.6, 2.15, 2.35],
            Ellipsoid(vv(-4.0, 0.2, 14.0), v(2.6, 3.5, 5.0), rot(6.0, 0.0, 0.0)),
            -8.0,
        ),
        (
            vec![vv(3.4, 11.4, 12.4), vv(4.4, 10.8, 7.6), vv(4.4, 13.4, 4.2), vv(4.5, 13.2, 1.9)],
            vec![3.4, 2.7, 2.05, 2.25],
            Ellipsoid(vv(3.4, 11.2, 12.8), v(2.7, 4.1, 5.2), rot(8.0, 0.0, 0.0)),
            6.0,
        ),
        (
            vec![vv(-3.4, 9.8, 12.4), vv(-4.4, 7.6, 7.6), vv(-4.4, 8.8, 4.2), vv(-4.5, 8.2, 1.9)],
            vec![3.4, 2.7, 2.05, 2.25],
            Ellipsoid(vv(-3.4, 10.0, 12.8), v(2.7, 4.1, 5.2), rot(-8.0, 0.0, 0.0)),
            -6.0,
        ),
    ] {
        let (mm, nn) = leg(&jt, &r, belly, yaw);
        ops.extend(mm);
        nails.extend(nn);
    }
    let hr = rot(-10.0, 0.0, 0.0) * rot(0.0, 4.0, 10.0); // chin up, turned a little to his left
    let ll = Local { c: vv(0.3, -8.0, 20.6), r: hr, s: 1.0 };
    let (mm, face) = head(cfg, &ll);
    ops.extend(mm);
    // tail held out stiffly, with a tuft
    let tail = spline(&[vv(0.0, 15.2, 18.6), vv(0.4, 17.6, 18.6), vv(1.1, 19.4, 16.6), vv(1.8, 19.9, 13.4)], 6);
    ops.push(add(taper(&tail, 1.1, 0.75), 0.7));
    f.apply_ops(&ops);
    let head_top = ll.p(v(0.0, 0.4, 6.6))[2] - hh;
    let quiet = [(ll.p(v(0.0, -3.0, 0.4)), ll.p(v(0.0, -4.6, -4.0)), 2.9)];
    wrinkles(cfg, &mut f, seed, hh + gg, &quiet);
    let perch = f.surface_point(vv(0.2, 7.6, 16.0), UP, 10.0).ok_or("no back for the egret")?;
    let mut over = nails;
    over.extend(face);
    over.extend(spear(cfg, &ll));
    over.extend(egret(cfg, perch, 70.0));
    let e = tail[tail.len() - 1];
    for i in 0..8 {
        let a = TAU * i as f64 / 8.0;
        let o = v(a.cos(), a.sin(), 0.0);
        let long = 2.3 + 0.6 * (i % 3) as f64;
        let line = spline(&[e + o * 0.2 + UP * 1.0, e + o * 0.7 - UP * 0.9, e + o * 0.4 - UP * long], 5);
        let r = (0..line.len()).map(|i| interp(i as f64, &[0.0, 5.0, 10.0], &[0.35, 0.6, cfg.pick(0.34, 0.52)])).collect::<Vec<_>>();
        over.push(add(Tube::new(&line, &r, true), 0.08));
    }
    f.apply_ops(&over);
    // ground
    let mut gnd = shield(vv(7.2, -10.6, 0.1), 35.0);
    gnd.extend(helmet(cfg, vv(-9.4, -13.2, 1.1), rot(0.0, -62.0, 30.0)));
    let nz = Arc::new(Noise3::new(1.0, seed + 3));
    // termite mound: a cluster of spires grown together
    let clay = {
        let nz = nz.clone();
        move |p: V3| 0.22 * nz.at(v(p[0] / 1.1, p[1] / 1.1, p[2] / 2.2)) + 0.07 * nz.at(p * 2.2)
    };
    for (i, [x, y, dx, dy, r0, r1, z]) in [
        [-15.6, 7.6, 0.5, 0.4, 3.0, 0.9, 11.2],
        [-13.7, 10.4, 0.3, 0.8, 2.3, 0.75, 7.6],
        [-17.2, 4.6, -0.3, -0.6, 2.2, 0.75, 6.2],
        [-15.9, 11.6, -0.6, 0.7, 1.9, 0.7, 4.8],
        [-13.4, 5.6, 0.4, -0.5, 1.8, 0.7, 3.4],
    ]
    .into_iter()
    .enumerate()
    {
        let k = if i == 0 { 0.4 } else { 1.1 };
        gnd.push(add(Displace(Cone(v(x, y, hh), vv(x + dx, y + dy, z), r0, r1), clay.clone(), 0.3), k));
    }
    for (a, b) in [([-17.6, 6.4, 5.6], [-15.6, 7.8, 5.4]), ([-13.0, 8.2, 3.2], [-15.0, 8.6, 3.4])] {
        gnd.push(sub(Cone(vv(a[0], a[1], a[2]), vv(b[0], b[1], b[2]), 0.5, 0.5), 0.2)); // openings
    }
    let crag = move |p: V3| 0.16 * nz.at(p * 0.8) + 0.05 * nz.at(p * 2.4);
    for [x, y, rr, zt] in [[14.4, 9.0, 3.0, 2.6], [17.2, 5.4, 1.9, 1.6], [-17.6, -6.4, 2.2, 1.9]] {
        let mut ns = vec![UP + rng.normal3(0.0, 1.0) * 0.2];
        let turn = rng.uniform(0.0, 1.0);
        ns.extend(common::arange(0.0, 6.2, 0.9).map(|a| v((a + turn).cos(), (a + turn).sin(), rng.uniform(0.1, 0.7))));
        let dists = std::iter::once(zt).chain((1..ns.len()).map(|_| rr * rng.uniform(0.85, 1.1))).collect::<Vec<_>>();
        gnd.push(add(Displace(hull(v(x, y, hh), &ns, &dists, rr * 2.0), crag.clone(), 0.25), 0.12));
    }
    // dry grass
    for [x, y, tall] in [[12.4, 12.6, 5.0], [16.6, -1.6, 4.2], [-11.0, 15.2, 4.8], [-14.8, -2.2, 4.4], [-3.4, -17.6, 3.6]] {
        let n = cfg.pick(13.0, 7.0);
        for i in 0..n as usize {
            let a = TAU * (i as f64 + rng.uniform(0.0, 0.7)) / n;
            let (o, r) = (v(a.cos(), a.sin(), 0.0), rng.uniform(0.1, 0.9));
            let (z, lean) = (tall * rng.uniform(0.6, 1.0), rng.uniform(0.6, 1.8));
            let p = vv(x, y, 0.0) + o * r;
            let line = spline(&[p - UP * 0.5, p + o * (0.25 * lean) + UP * (0.6 * z), p + o * lean + UP * z], 5);
            gnd.push(add(taper(&line, cfg.pick(0.42, 0.6), cfg.pick(0.32, 0.5)), 0.12));
        }
    }
    f.apply_ops(&gnd);
    // trodden soil, pushed up round the feet
    let (n2, n3) = (Noise2::new(6.0, seed + 5), Noise2::new(1.7, seed + 6));
    let soil = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let mut t = gg + 0.28 * n2.at(p[0], p[1]) + 0.1 * n3.at(p[0], p[1]);
        for [x, y] in &feet[1..] {
            t = t + 0.35 * (-(((p[0] - x).hypot(p[1] - y) - 3.5) / 0.9).powi(2)).exp();
        }
        (p[2] - hh - t + 1.6 * smoothstep(r_top - 2.4, r_top, r)) * 0.8
    };
    f.add(Func(soil, v(-rrr, -rrr, hh - 0.8), v(rrr, rrr, hh + 2.4)), 0.3);
    if cfg.fdm {
        f.map(|_, d| d - 0.05);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.fill_voids();
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(one_piece(base.union(&f.to_solid()?))?, &[("head_top", head_top)])
}
