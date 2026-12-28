//! Myconid Adult (#1068), Medium, 25 mm base: a mushroom folk gardener that has heard strangers in the cave. It has
//! stepped in front of its sprout and holds up an open palm; heavy pacifying spores pour out of the palm, down to the rock
//! and over the torch that one of the intruders dropped.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, interp, linspace, modulo, rot, v, Pair, M3, UP, V3};
use crate::kits::common::top_of;
use crate::kits::fungi::{bracket, toadstool, veil, Outline};
use crate::kits::monster::num::{one_piece, FieldExt};
use crate::kits::undead::spline;
use crate::noise::crust;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const OUTER: [[f64; 2]; 11] = [
    [8.55, 0.0],
    [8.95, 0.8],
    [8.6, 2.1],
    [7.6, 3.7],
    [6.1, 5.4],
    [4.6, 7.2],
    [3.3, 9.0],
    [2.2, 10.8],
    [1.45, 12.2],
    [0.98, 13.2],
    [0.55, 13.75],
];
const INNER: [[f64; 2]; 5] = [[7.7, 0.0], [7.35, 0.9], [6.7, 2.3], [5.3, 3.5], [3.6, 4.2]];
/// Bell cap with its rim plane through c: hollow, on radial gills. bend: local xy shift of the tip.
fn cap(c: V3, mm: M3, s: f64, bend: [f64; 2], seed: u64, gills: f64, th: f64) -> impl Prim {
    let sp = |pp: &[[f64; 2]]| {
        spline(&pp.iter().map(|q| v(q[0], q[1], 0.0)).collect::<Vec<_>>(), 5).iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>()
    };
    let (top, inn) = (sp(&OUTER), sp(&INNER));
    let (lo, hi) = ([-1.0, -3.0], [13.0, 17.0]);
    let outline = [
        &[[-1.0, 13.95], [0.0, 13.95]][..],
        &top.iter().rev().copied().collect::<Vec<_>>(),
        &[[8.12, -0.3]],
        &inn,
        &[[-1.0, 4.3]],
    ]
    .concat();
    let shell = Outline::new(&outline, lo, hi);
    let lip = if th > 5.0 { v(-0.75, -0.75, -0.7) } else { v(1.5, 1.3, 1.2) }; // a small FDM cap is solid down to its rim
    let mut core = vec![[0.0, lip[0]], [6.9, lip[1]], [if th > 5.0 { 8.0 } else { 7.6 }, lip[2]]];
    core.extend(inn[4..].iter().map(|q| [q[0] + 0.35, q[1] + 0.35]));
    core.push([0.0, 4.7]);
    let fill = Outline::new(&core, lo, hi);
    let ph = Rng::new(seed).uniforms(0.0, 6.28, 4);
    let fn_ = move |p: V3| {
        let [x, y, w] = (mm.inv(p - c) / s).0;
        let q = ((w - 4.0) / 10.0).clamp(0.0, 1.3).powi(2);
        let (x, y) = (x - q * bend[0], y - q * bend[1]);
        let (a, r) = (y.atan2(x), x.hypot(y));
        let e = (r / 8.5).clamp(0.0, 1.2).powi(3);
        let w = w - e * (0.55 * (3.0 * a + ph[0]).sin() + 0.3 * (5.0 * a + ph[1]).sin());
        let r = r * (1.0 + 0.02 * (4.0 * a + ph[2]).sin() + 0.012 * (9.0 * a + ph[3]).sin() * e);
        let body = shell.at(r, w)
            + (if s > 0.6 {
                0.1 * (21.0 * a + 0.5 * (4.0 * a).sin()).sin().abs() * ((r - 5.2) / 2.5).clamp(0.0, 1.0)
            } else {
                0.0
            });
        let g = (modulo(a / (2.0 * PI) * gills, 1.0) - 0.5).abs() * 2.0 * PI / gills * r - th / s / 2.0;
        let g = if r < 3.9 { g.min(r - 3.8) } else { g };
        body.min(fill.at(r, w).max(g)) * s * 0.85
    };
    let e = 14.8 * s;
    let ctr = c + mm * v(0.0, 0.0, 5.5 * s);
    Func(fn_, ctr - V3::splat(e * 0.82), ctr + V3::splat(e * 0.82))
}

fn fingers(o: &mut Vec<Op>, pts_list: &[Vec<V3>], r0: f64, r1: f64, k: f64) {
    for pts in pts_list {
        let sp = spline(&pts, 4);
        o.push(add(Tube::new(&sp, &linspace(r0, r1, sp.len()).collect::<Vec<_>>(), false), k));
        o.push(add(Sphere(pts[pts.len() - 1], r1 * 1.18), 0.15));
        o.push(add(Sphere(pts[1], (r0 + r1) / 2.0 * 1.14), 0.15));
    }
}

/// Child clinging to the leg at `leg` (point on the leg's axis at chest height). Returns the top of its cap.
fn sprout(cfg: &Cfg, o: &mut Vec<Op>, foot: V3, yaw: f64, s: f64, leg: V3) -> (V3, M3, f64) {
    let mm = rot(0.0, 0.0, yaw);
    let pp = |x: f64, y: f64, z: f64| foot + mm * (v(x, y, z) * s);
    o.push(add(Ellipsoid(pp(0.0, 0.0, 2.5), v(1.75, 1.65, 2.0) * s, mm), 0.0));
    o.push(add(Cone(pp(0.0, 0.0, 3.4), pp(0.0, 0.1, 6.2), 1.5 * s, 1.35 * s), 0.6));
    for sx in [-1.0, 1.0] {
        o.push(add(Cone(pp(sx * 0.95, 0.0, 1.6), pp(sx * 1.1, -0.2, 0.3), 0.85 * s, 0.85 * s), 0.3));
        o.push(add(Ellipsoid(pp(sx * 1.15, -0.75, 0.3), v(0.85, 1.2, 0.65) * s, mm), 0.25));
    }
    for [z, sd] in [[2.7, -1.0], [3.5, 1.0]] {
        // both hands on the leg
        let side = UP.cross(leg - foot).unit() * sd;
        let hand =
            v(leg[0], leg[1], foot[2] + z * s) + side * 2.35 - (leg - foot).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit() * 0.9;
        let sh = foot + UP * 3.6 * s + side * 1.2 * s;
        o.push(add(Tube::new(&[sh, (sh + hand) / 2.0 + side * 0.5 - UP * 0.25, hand], &[0.62, 0.58, 0.66], false), 0.25));
    }
    let mc = mm * rot(-16.0, 5.0, 0.0);
    let c = pp(0.0, 0.2, 5.9);
    let cs = 0.36 * s;
    o.push(add(cap(c, mc, cs, [1.4, 1.6], 5, cfg.pick(12.0, 9.0), cfg.pick(0.62, 9.0)), 0.2));
    for sx in [-1.0, 1.0] {
        let e = pp(sx * 0.62, -1.2, 4.85);
        o.push(sub(Sphere(e, 0.55 * s), 0.08));
        o.push(add(Sphere(e + mm * v(0.0, 0.18, 0.0), 0.44 * s), 0.0));
    }
    o.push(sub(Ellipsoid(pp(0.0, -1.55, 3.7), v(0.32, 0.45, 0.34) * s, mm), 0.08));
    (c, mc, cs)
}

/// Dropped torch: haft, cloth binding and a charred head.
fn torch(cfg: &Cfg, o: &mut Vec<Op>, a: V3, b: V3, rng: &mut Rng) {
    let ax = (b - a).unit();
    let (u, vv, _) = frame(ax, UP);
    o.push(add(Cone(a, b, cfg.pick(0.5, 0.6), cfg.pick(0.62, 0.7)), 0.05));
    o.push(add(Cone(b - ax * 0.3, b + ax * 2.0, 0.95, 1.15), 0.1));
    for i in 0..3 {
        // wound cloth
        let t = linspace(0.0, 2.0 * PI, 14).collect::<Vec<_>>();
        let q = b + ax * (0.1 + 0.75 * i as f64);
        o.push(add(
            Tube::new(
                &t.iter()
                    .copied()
                    .map(|k| q + (u * k.cos() + vv * k.sin()) * (0.95 + 0.07 * i as f64) + ax * 0.09 * k)
                    .collect::<Vec<_>>(),
                &vec![0.32; 14],
                false,
            ),
            0.05,
        ));
    }
    for _ in 0..5 {
        let d = (rng.normal3(0.0, 1.0) + ax * 1.2).unit();
        o.push(add(Sphere(b + ax * 2.0 + d * 0.6, 0.62), 0.12));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1068;
    let diam = 25.0;
    let (rr, hhh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let lumpy = crust(seed, 0.1, 0.0, 1.4);
    let ww = r_top + 1.6;
    let mut f = Field::new(v(-ww, -ww, hhh - 0.7), v(ww, ww + 1.5, hhh + 36.0), cfg.vox(0.139));
    let fibres = |axis: &[V3], n: f64, amp: f64, lo: f64, hi: f64| {
        let [zs, xs, ys] = {
            let mut q = axis.to_vec();
            q.sort_by(|a, b| a[2].total_cmp(&b[2]));
            [2, 0, 1].map(|i| q.iter().map(|p| p[i]).collect::<Vec<_>>())
        };
        let lumpy = lumpy.clone();
        move |p: V3| {
            let a = (p[1] - interp(p[2], &zs, &ys)).atan2(p[0] - interp(p[2], &zs, &xs));
            let q = (n * a + 0.8 * (0.6 * p[2]).sin() + 1.1 * (3.0 * a + 0.2 * p[2]).sin()).sin();
            amp * q.abs() * ((p[2] - hhh - lo) / 1.0).clamp(0.0, 1.0) * ((hhh + hi - p[2]) / 1.5).clamp(0.0, 1.0) + lumpy(p)
        }
    };
    // stalk and legs
    let mut o = Vec::new();
    let spine = vec![vv(0.4, 1.6, 7.6), vv(0.4, 1.5, 9.8), vv(0.4, 0.9, 13.4), vv(0.4, 0.2, 17.0), vv(0.4, 0.3, 21.2)];
    o.push(add(
        Displace(
            Tube::new(
                &spline(&spine, 4),
                &linspace(0.0, 1.0, spline(&spine, 4).len())
                    .map(|t| interp(t, &[0.0, 0.25, 0.5, 0.75, 1.0], &[4.3, 4.6, 3.8, 3.35, 3.0]))
                    .collect::<Vec<_>>(),
                false,
            ),
            fibres(&spine, 15.0, 0.2, 6.0, 60.0),
            0.4,
        ),
        0.0,
    ));
    let legs = Pair([
        vec![vv(-1.9, 1.2, 7.6), vv(-3.6, -0.6, 4.4), vv(-3.5, -1.8, 1.2)],
        vec![vv(2.6, 1.8, 7.6), vv(4.2, 2.6, 4.6), vv(4.4, 4.4, 1.2)],
    ]);
    for sx in [-1.0, 1.0] {
        let ft = legs[sx][2];
        o.push(add(
            Displace(
                Tube::new(&spline(&legs[sx], 5), &linspace(3.0, 2.2, spline(&legs[sx], 5).len()).collect::<Vec<_>>(), false),
                fibres(&legs[sx], 10.0, 0.2, 0.8, 7.0),
                0.4,
            ),
            1.0,
        ));
        o.push(add(Displace(Ellipsoid(ft - UP * 0.5, v(2.75, 2.95, 1.5), M3::ID), lumpy.clone(), 0.15), 0.7));
        for j in 0..8 {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.15, 0.15)) / 8.0;
            let d = v(a.cos(), a.sin(), 0.0);
            let e = v(-d[1], d[0], 0.0) * rng.uniform(-0.5, 0.5);
            let g = v(ft[0], ft[1], hhh);
            o.push(add(
                Tube::new(
                    &[g + d * 2.0 + UP * 1.0, g + d * 3.1 + UP * 0.6, g + d * (4.0 + 0.5 * rng.unit()) + e + UP * 0.1],
                    &[0.8, 0.66, cfg.r_feature(0.4)],
                    false,
                ),
                0.35,
            ));
        }
    }
    // arms
    let sp_c = vv(-8.0, -4.2, 0.0); // the sprout stands here
    let arms = Pair([
        vec![vv(-2.2, 0.8, 15.0), vv(-5.4, 1.9, 14.6), vv(-8.1, 2.8, 12.7), vv(-8.6, 0.6, 12.0), vv(-8.2, -1.9, 11.7)],
        vec![vv(3.0, 0.6, 15.0), vv(5.8, 1.2, 13.9), vv(7.6, -0.2, 12.7), vv(7.6, -3.0, 13.8), vv(6.8, -5.3, 15.2)],
    ]);
    for sx in [-1.0, 1.0] {
        let sp = spline(&arms[sx], 5);
        let rad = linspace(0.0, 1.0, sp.len())
            .map(|t| interp(t, &[0.0, 0.25, 0.5, 0.75, 1.0], &[1.8, 1.5, 1.4, 1.4, 1.05]))
            .collect::<Vec<_>>();
        o.push(add(Displace(Tube::new(&sp, &rad, false), lumpy.clone(), 0.15), 0.7));
        for j in 0..6 {
            // cords of flesh down the arm
            let mut pts = Vec::new();
            for i in 2..sp.len() - 1 {
                let (u, vvv, _) = frame(sp[i + 1] - sp[i - 1], v(0.15, 1.0, 0.1));
                let a = 2.0 * PI * j as f64 / 6.0 + 0.06 * i as f64 + 0.25 * (0.55 * i as f64 + 2.0 * j as f64).sin();
                pts.push(sp[i] + (u * a.cos() + vvv * a.sin()) * (rad[i] - 0.05));
            }
            o.push(add(Tube::new(&pts, &vec![0.27; pts.len()], false), 0.16));
        }
        for (q, r) in [(v(0.5 * sx, 0.55, -0.3), 0.95), (v(0.2 * sx, 0.9, 0.4), 0.6)] {
            o.push(add(Sphere(arms[sx][2] + q, r), 0.35));
        }
    }
    // left hand: palm forward, fingers spread
    let w = arms[1.0][arms[1.0].len() - 1];
    let pn = v(0.12, -1.0, -0.12).unit(); // palm normal
    let pu = (v(0.1, 0.0, 1.0) - pn * v(0.1, 0.0, 1.0).dot(pn)).unit();
    let mut ps = pu.cross(pn);
    if ps[0] < 0.0 {
        ps = -ps;
    }
    let pc = w + pu * 0.9 + pn * 0.75;
    o.push(add(Ellipsoid(pc, v(1.55, 0.85, 1.6), M3([ps, -pn, pu])), 0.5));
    let mut hand = Vec::new();
    for [a, ln] in [[-34.0_f64, 3.3_f64], [-6.0, 3.7], [22.0, 3.4], [-88.0, 2.6]] {
        let d = pu * a.to_radians().cos() + ps * a.to_radians().sin();
        hand.push(vec![pc + d * 0.9, pc + d * (0.9 + 0.55 * ln) - pn * 0.25, pc + d * (0.9 + ln) + pn * 0.45]);
    }
    fingers(&mut o, &hand, cfg.pick(0.72, 0.8), cfg.pick(0.56, 0.66), 0.2);
    f.apply_ops(&o);
    // face, on the stalk under the rim
    let fz = hhh + 17.7;
    let front = |x: f64, z: f64| f.surface_point(v(0.4 + x, 0.4, z), v(0.0, -1.0, 0.0), 7.0).expect("no stalk under the face");
    let eyes = Pair([-1.0, 1.0].map(|sx: f64| front(sx * 1.4, fz)));
    let brow =
        Pair([-1.0, 1.0].map(|sx: f64| [(0.3, 0.45), (1.1, 1.05), (2.0, 1.2), (2.65, 0.6)].map(|(x, z)| front(sx * x, fz + z))));
    let bag = Pair(
        [-1.0, 1.0].map(|sx: f64| [(0.55, -0.6), (1.25, -1.05), (2.05, -0.9), (2.55, -0.25)].map(|(x, z)| front(sx * x, fz + z))),
    );
    let mouth = linspace(-1.35, 1.35, 7).map(|x| front(x, fz - 2.6 - 0.16 * x * x)).collect::<Vec<_>>();
    let mut o = Vec::new();
    for sx in [-1.0, 1.0] {
        o.push(sub(Ellipsoid(eyes[sx], v(0.98, 0.9, 0.82), M3::ID), 0.2));
        o.push(add(Sphere(eyes[sx] + v(0.0, 0.32, 0.0), 0.74), 0.0));
        o.push(sub(Sphere(eyes[sx] + v(-sx * 0.05, -0.5, -0.05), 0.24), 0.04));
        o.push(add(
            Tube::new(
                &brow[sx].iter().copied().map(|p| p + v(0.0, -0.1, 0.0)).collect::<Vec<_>>(),
                &[0.42, 0.55, 0.5, 0.36],
                false,
            ),
            0.18,
        ));
        o.push(add(
            Tube::new(
                &bag[sx].iter().copied().map(|p| p + v(0.0, 0.08, 0.0)).collect::<Vec<_>>(),
                &[0.26, 0.36, 0.34, 0.26],
                false,
            ),
            0.15,
        ));
    }
    o.push(sub(Tube::new(&mouth, &[0.12, 0.28, 0.36, 0.4, 0.36, 0.28, 0.12], false), 0.1));
    o.push(add(
        Tube::new(
            &mouth[1..mouth.len() - 1].iter().copied().map(|p| p + v(0.0, 0.08, -0.62)).collect::<Vec<_>>(),
            &[0.28, 0.36, 0.42, 0.36, 0.28],
            false,
        ),
        0.18,
    ));
    // collar and brackets
    o.push(add(veil(vv(0.4, 0.75, 14.4), 3.55, 1.7, 3.6, cfg.pick(0.75, 1.35), seed + 3, 0.0), 0.3));
    for [x, y, z, www] in [[-1.6, 5.4, 11.0, 1.6], [0.5, 5.6, 9.2, 1.75], [2.6, 5.4, 11.4, 1.35], [-2.9, 5.0, 8.4, 1.3]] {
        o.extend(bracket(vv(x, y - 0.4, z), v(x * 0.15, 1.0, 0.1), www, cfg.pick(0.5, 0.68)));
    }
    for [x, y, z, www] in [[5.2, 1.3, 15.4, 1.5], [-4.6, 1.9, 16.0, 1.6]] {
        o.extend(bracket(vv(x, y, z), v(1.0_f64.copysign(x), 0.35, 0.1), www, cfg.pick(0.48, 0.66)));
    }
    // cap
    let cc = vv(0.4, 0.9, 20.2);
    let mm = rot(-13.0, -5.0, 0.0);
    let s = 1.0;
    o.push(add(cap(cc, mm, s, [3.2, 3.4], seed, cfg.pick(22.0, 16.0), cfg.pick(0.66, 1.05)), 0.15));
    o.push(add(Cone(spine[spine.len() - 1] - UP * 1.0, cc + mm * v(0.0, 0.0, 3.6), 3.0, 3.3), 0.5));
    // sprout, with the right hand on its cap
    let leg = v(-3.5, -1.5, hhh + 3.5);
    let (_, _, _) = sprout(cfg, &mut o, sp_c, 14.0, 1.06, leg);
    f.apply_ops(&o);
    let mut o = Vec::new();
    let w = arms[-1.0][arms[-1.0].len() - 1];
    let hp = w + v(0.15, -1.0, -0.65);
    o.push(add(Ellipsoid(hp, v(1.45, 1.6, 0.85), rot(14.0, 0.0, 0.0)), 0.45));
    let mut hand = Vec::new();
    for (x, y, y2) in [(-1.35, -1.6, -2.4), (-0.05, -2.0, -2.9), (1.3, -1.6, -2.3), (1.7, -0.2, -0.6)] {
        let kn = hp + v(x * 0.8, y * 0.8, 0.0);
        let tip = v(hp[0] + x * 1.25, hp[1] + y2, hhh + 12.0);
        // fingertips follow the cap
        let on = f.surface_point(tip.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + UP * (hhh + 6.3), UP, 6.0);
        let tip = on.map_or(tip - UP * 2.0, |on| on + UP * 0.25);
        hand.push(vec![hp + v(x * 0.4, y * 0.3, 0.0), kn, tip]);
    }
    fingers(&mut o, &hand, cfg.pick(0.7, 0.78), cfg.pick(0.55, 0.66), 0.18);
    // scabs on the cap
    let top = cc + mm * v(0.0, 0.0, 4.6);
    for (ring, V3([t, n, sz])) in
        [v(1.42, 13.0, 0.62), v(1.12, 11.0, 0.78), v(0.8, 8.0, 0.75), v(0.5, 6.0, 0.6)].into_iter().enumerate()
    {
        for j in 0..n as usize {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.28, 0.28)) / n + ring as f64 * 0.7;
            let tt = t + rng.uniform(-0.09, 0.09);
            let d = mm * v(tt.sin() * a.cos(), tt.sin() * a.sin(), tt.cos());
            let Some(p) = f.surface_point(top, d, 12.0) else { continue };
            let nr = f.grad(p, 0.4).unit();
            let r = sz * rng.uniform(0.75, 1.25);
            let (a, b, c) = frame(nr, UP);
            o.push(add(Ellipsoid(p + nr * 0.03, v(r, r * rng.uniform(0.65, 0.95), 0.3 * r + 0.12), M3([a, b, c])), 0.08));
        }
    }
    // spores: they well out of the palm, fall and roll over the rock
    let path = spline(
        &[
            pc + pn * 0.5,
            pc + pn * 1.3 - UP * 1.5,
            vv(7.1, -7.3, 10.4),
            vv(6.3, -6.9, 7.2),
            vv(5.9, -5.9, 4.2),
            vv(5.2, -5.6, 1.4),
        ],
        6,
    );
    let m = path.len();
    o.push(add(
        Tube::new(
            &path,
            &linspace(0.0, 1.0, m).map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.6, 0.85, 1.5, 2.0])).collect::<Vec<_>>(),
            false,
        ),
        0.15,
    ));
    for i in 0..80 {
        let t = ((i as f64 + 0.5) / 80.0).powf(0.85);
        let p = path[(t * (m as f64 - 1.0)) as usize];
        let a = 2.4 * i as f64; // billows wind round the stream, larger towards the ground
        let d = v(a.cos(), a.sin(), rng.uniform(-0.6, 0.6)).unit();
        let r = rng.uniform(0.6, 1.0) * (0.8 + 0.75 * t);
        let mut c = p + d * (0.3 + 1.75 * t);
        let lim = rr - 0.25 - r - (if c[2] < hhh + 3.0 { 1.4 } else { 0.0 });
        let k = (lim / c[0].hypot(c[1])).min(1.0);
        (c[0], c[1]) = (c[0] * k, c[1] * k);
        o.push(add(Sphere(c, r), 0.12));
    }
    for (a, q, r) in [
        (-1.0_f64, 9.4_f64, 1.35_f64),
        (13.0, 9.1, 1.6),
        (27.0, 8.8, 1.9),
        (42.0, 8.6, 2.1),
        (57.0, 8.8, 1.9),
        (71.0, 9.2, 1.6),
        (84.0, 9.6, 1.2),
        (20.0, 7.6, 1.6),
        (62.0, 7.6, 1.5),
    ] {
        // bank of cloud along the ground
        let t = a.to_radians();
        let c = vv(q * t.sin(), -q * t.cos(), 0.35 * r);
        o.push(add(Sphere(c, r), 0.12));
        for _ in 0..4 {
            let d = (rng.normal3(0.0, 1.0) + UP * 0.5).unit();
            o.push(add(Sphere(c + d * r * 0.72, r * rng.uniform(0.36, 0.46)), 0.1));
        }
    }
    // ground
    torch(cfg, &mut o, vv(-6.0, -9.0, 0.45), vv(0.4, -9.3, 0.95), &mut rng);
    for (x, y, hh, rrr, lean) in [
        (-3.0, 9.0, 4.4, 1.7, [-0.3, 0.6]),
        (-6.4, 7.2, 3.0, 1.35, [-0.6, 0.3]),
        (-0.2, 10.2, 2.5, 1.15, [0.1, 0.5]),
        (9.8, 3.4, 2.9, 1.3, [0.5, 0.1]),
    ] {
        o.extend(toadstool(cfg, x, y, hhh, hh, rrr * cfg.pick(1.0, 1.2), lean.into()));
    }
    for (x, y, r) in [(-9.6, 4.0, 1.2), (8.6, 6.4, 0.9), (-10.6, 1.6, 0.8)] {
        let c = vv(x, y, r * 0.6);
        o.push(add(Displace(Sphere(c, r), lumpy.clone(), 0.15), 0.2));
        o.push(add(Sphere(c + UP * r * 0.95, r * 0.36), 0.2));
    }
    f.apply_ops(&o);
    f.floor(hhh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.2) - ((p[2] - hhh - 1.0) / 3.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let head_top = top_of(&f) - hhh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(one_piece(&base + &f.to_solid()?)?, &[("head_top", head_top)])
}
