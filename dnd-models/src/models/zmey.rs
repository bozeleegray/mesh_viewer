//! Zmey Gorynych, Large, 50 mm base: the three-headed, fire-breathing dragon of Slavic folklore (the Slavic
//! dragon: Russian zmey, Ukrainian zmiy, Bulgarian zmei). In the Russian bylina he breaks his truce with the
//! bogatyr Dobrynya Nikitich and carries off the princess Zabava; in the wonder tales the many-headed zmei comes
//! to the Kalinov Bridge over the burning river Smorodina, where a hero waits for him at midnight. Here he has
//! come to the bridge: reared on his hind legs, wings spread, the right forefoot crushing down on the bridge's
//! cap beam, the left one raised to strike, the three heads fanned out over the river.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::{arange, arclen, gradient, grain};
use crate::kits::dragon::{Trunk, scale_pass};
use crate::kits::limbs::{FlatCone, limb_swell};
use crate::kits::monster::young_dragon;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::true_dragon::{Spine, claw, dorsal_spines, hind_leg, tail_spade};
use crate::kits::undead::spline;
use crate::kits::{bones, monster};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const BEAM_Y: f64 = -11.0;
const BEAM_Z: f64 = 7.6;
const BEAM_R: f64 = 1.45;
const RIVER_Y: f64 = -15.2;
const HEADS: [(V3, f64, f64, f64); 3] =
    [(v(0.0, -7.6, 37.4), 4.0, 0.0, 38.0), (v(-10.4, -9.4, 27.0), 20.0, -34.0, 28.0), (v(10.6, -8.6, 30.2), 2.0, 38.0, 15.0)];
fn river_y(x: f64) -> f64 {
    RIVER_Y + 0.011 * x * x + 0.8 * (x * 0.22 + 0.6).sin() // bends round with the base's rim
}

/// Right foreleg reaching down, the toes hooked over the cap beam.
fn grip_arm(cfg: &Cfg, hh: f64) -> (Vec<Op>, Vec<Op>) {
    let aa = |x: f64, y: f64, z: f64| v(-x, y, hh + z);
    let (sh, el, wr) = (aa(3.7, -2.6, 20.0), aa(6.9, -3.4, 15.0), aa(5.6, -8.2, 11.4));
    let palm = aa(5.4, BEAM_Y + 0.7, BEAM_Z + BEAM_R + 0.6);
    let mut ops = vec![
        add(Ellipsoid(aa(3.9, -2.0, 20.0), v(2.0, 2.3, 2.5), M3::ID), 1.2),
        add(Ellipsoid(aa(5.4, -3.0, 17.6), v(1.4, 1.45, 2.0), rot(0.0, 32.0, 0.0)), 0.6),
        add(Ellipsoid(aa(6.3, -5.4, 13.6), v(1.05, 1.6, 1.05), rot(38.0, 0.0, 0.0)), 0.5),
        add(limb_swell(&[sh, el, wr, palm], &[1.6, 1.15, 0.9, 0.9], 8, &[(0.34, 0.06)]), 0.5),
        add(Ellipsoid(palm, v(1.3, 1.35, 0.65), M3::ID), 0.4),
    ];
    let mut det = Vec::new();
    let rr = BEAM_R + 0.4;
    let on = |x: f64, a: f64| v(x, BEAM_Y - rr * a.sin(), hh + BEAM_Z + rr * a.cos());
    let r = [0.58, 0.52, 0.48, 0.45].into_iter().map(|q| q + cfg.pick(0.0, 0.1)).collect::<Vec<_>>();
    for dx in [-1.25, 0.0, 1.25] {
        let pts = [-12.0_f64, 25.0, 62.0, 98.0]
            .into_iter()
            .enumerate()
            .map(|(j, a)| on(palm[0] + dx * (0.7 + 0.2 * j as f64), a.to_radians()))
            .collect::<Vec<_>>();
        ops.push(add(limb_swell(&pts, &r, 6, &[(1.0 / 3.0, 0.05), (2.0 / 3.0, 0.04)]), 0.15));
        det.extend(claw(
            cfg,
            pts[pts.len() - 1],
            (pts[pts.len() - 1] - pts[pts.len() - 2]).unit(),
            v(0.0, 0.75, -0.65),
            1.7,
            0.42,
        ));
    }
    let tb = palm + v(0.9, 0.3, -0.1);
    let te = on(palm[0] + 1.7, (-55.0_f64).to_radians());
    ops.push(add(Tube::new(&[tb, te], &[0.52, 0.45], true), 0.2));
    det.extend(claw(cfg, te, v(0.1, 0.5, -0.8).unit(), v(0.0, -0.5, -0.8), 1.1, 0.38));
    (ops, det)
}

/// Left foreleg raised to strike, the toes spread.
fn raised_arm(cfg: &Cfg, hh: f64) -> (Vec<Op>, Vec<Op>) {
    let aa = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let (sh, el, wr) = (aa(3.7, -2.6, 20.0), aa(8.4, -2.6, 16.6), aa(9.8, -8.0, 18.6));
    let palm = aa(9.9, -9.9, 19.3);
    let mut ops = vec![
        add(Ellipsoid(aa(3.9, -2.0, 20.0), v(2.0, 2.3, 2.5), M3::ID), 1.2),
        add(Ellipsoid(aa(6.0, -2.6, 18.6), v(2.1, 1.45, 1.4), rot(0.0, 34.0, 0.0)), 0.6),
        add(Ellipsoid(aa(8.9, -4.6, 17.3), v(1.05, 1.7, 1.05), rot(-20.0, 0.0, -14.0)), 0.5),
        add(limb_swell(&[sh, el, wr, palm], &[1.6, 1.15, 0.9, 0.95], 8, &[(0.34, 0.06)]), 0.5),
        add(Ellipsoid(palm, v(1.35, 1.2, 0.75), rot(-20.0, 0.0, 0.0)), 0.4),
    ];
    let mut det = Vec::new();
    let r = [0.56, 0.5, 0.46].into_iter().map(|q| q + cfg.pick(0.0, 0.1)).collect::<Vec<_>>();
    for [ang, lift] in [[-34.0_f64, 0.0_f64], [0.0, 0.4], [34.0, 0.0]] {
        let a = ang.to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let p0 = palm + d * 0.7;
        let p1 = p0 + d * 1.5 + v(0.0, 0.0, 0.75 + lift);
        let p2 = p1 + d * 1.35 + v(0.0, 0.0, -0.25);
        ops.push(add(limb_swell(&[p0, p1, p2], &r, 6, &[(0.5, 0.05)]), 0.2));
        det.extend(claw(cfg, p2, (p2 - p1).unit(), v(0.0, 0.25, -0.95), 2.0, 0.44));
    }
    let te = palm + v(-1.5, 0.1, -0.9);
    ops.push(add(Tube::new(&[palm + v(-0.6, 0.2, -0.2), te], &[0.52, 0.45], true), 0.2));
    det.extend(claw(cfg, te, v(-0.5, -0.7, -0.4).unit(), v(0.0, 0.0, -1.0), 1.2, 0.38));
    (ops, det)
}

/// One wing (sx = +1 left), the bones, then the skin: wide and high, the trailing panel running down to the hip.
fn wing(cfg: &Cfg, sx: f64, hh: f64) -> Vec<Op> {
    let zz = |x: f64, y: f64, z: f64| v(sx * x, y, hh + z);
    let (sh, el, wr) = (zz(2.6, 1.2, 21.6), zz(8.2, 5.4, 26.4), zz(13.2, 4.6, 34.0));
    let tips = vec![zz(14.6, 3.4, 46.0), zz(20.6, 6.0, 41.6), zz(21.9, 8.4, 32.6), zz(18.8, 11.6, 22.6)];
    let bend = vec![v(sx * 0.9, -0.6, 0.0), v(0.0, -0.4, 0.9), v(0.0, -0.2, 0.9), v(sx * 0.7, 0.0, 0.3)];
    let digits = tips
        .iter()
        .copied()
        .zip(bend.iter().copied())
        .map(|(tp, bd)| monster::membrane::bezier(wr, (wr + tp) / 2.0 + bd, tp))
        .collect::<Vec<_>>();
    let t = cfg.pick(0.85, 1.1);
    let hint = v(0.0, 1.0, -0.25);
    let mut bones = vec![
        add(limb_swell(&[sh, el, wr], &[1.35, 0.95, cfg.r_haft(0.78)], 8, &[(0.5, 0.08), (0.97, 0.14)]), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.3, v(1.45, 1.4, 1.45), M3::ID), 0.7),
    ];
    let th = wr + v(sx * 0.1, -1.4, 0.9);
    bones.push(add(Tube::new(&[wr, th], &[0.55, 0.42], true), 0.15));
    bones.extend(claw(cfg, th, (th - wr).unit(), v(0.0, 0.0, -1.0), 1.3, 0.38));
    for dg in &digits {
        let us = linspace(0.0, 1.0, 23).collect::<Vec<_>>();
        let rs = us
            .iter()
            .copied()
            .map(|u| {
                cfg.pick(0.0, 0.08)
                    + cfg.r_feature(
                        0.64 - 0.3 * u + [0.3, 0.62].into_iter().map(|k| 0.08 * (-((u - k) / 0.05).powi(2)).exp()).sum::<f64>(),
                    )
            })
            .collect::<Vec<_>>();
        bones.push(add(Tube::new(&us.iter().copied().map(|u| dg(u)).collect::<Vec<_>>(), &rs, true), 0.06));
        bones.extend(claw(cfg, dg(1.0), (dg(1.0) - dg(0.95)).unit(), v(0.0, 1.0, -0.3), 0.8, 0.34));
    }
    let mut mem = membrane(
        polyline(&[sh, wr]),
        polyline(&[sh, el, wr]),
        Panel { t: t, nu: 12, nv: 5, sag: 0.3, hint: hint, closed: true, ..Panel::default() },
    );
    for (w, sc) in digits.windows(2).zip([0.16, 0.18, 0.18]) {
        let (a, b) = (&w[0], &w[1]);
        mem.extend(membrane(a, b, Panel { t: t, nu: 20, nv: 10, scallop: sc, sag: 0.8, hint: hint, ..Panel::default() }));
        let nrm = (a(1.0) - wr).cross(b(1.0) - wr).unit();
        let nrm = if nrm.dot(hint) > 0.0 { nrm } else { -nrm };
        let crease = linspace(0.12, 0.72, 13)
            .map(|u| (a(u) + b(u)) * 0.5 + nrm * (0.8 * (0.5 * PI * (u * 1.3).min(1.0)).sin() + 0.05))
            .collect::<Vec<_>>();
        mem.push(add(
            Tube::new(&crease, &linspace(0.0, 1.0, 13).map(|vv| t * 0.5 + 0.2 - 0.14 * vv).collect::<Vec<_>>(), true),
            0.25,
        ));
    }
    mem.extend(membrane(
        polyline(&[sh, el, wr, tips[3]]),
        polyline(&[sh, zz(2.8, 3.4, 17.0), zz(3.1, 5.8, 12.4)]),
        Panel { t: t, nu: 24, nv: 11, scallop: 0.13, sag: 0.9, hint: hint, ..Panel::default() },
    ));
    bones.extend(mem);
    bones
}

/// A debarked log, sawn square at both ends: a round bar with grain grooves along it and a slight waviness.
fn log_ops(a: V3, b: V3, r: f64, seed: u64, k: f64) -> Vec<Op> {
    let ax = (b - a).unit();
    let e1 = ax.cross(v(0.3, 0.2, 1.0)).unit();
    let e2 = ax.cross(e1);
    let ll = (b - a).len();
    let nz = Noise3::new(1.0, seed);
    let grain = move |p: V3| {
        let [u, vv, w] = [e1, e2, ax].map(|e| (p - a).dot(e));
        let body = (u * u + vv * vv).sqrt() - r + 0.15 * nz.at(v(1.7 * u, 1.7 * vv, 0.22 * w));
        let rings = 0.07 * ((u * u + vv * vv).sqrt() * 7.0).sin(); // growth rings on the sawn ends
        body.max((w - ll / 2.0).abs() - ll / 2.0 + rings)
    };
    vec![add(Func(grain, a.min(b) - V3::splat(r) - V3::splat(0.2), a.max(b) + V3::splat(r) + V3::splat(0.2)), k)]
}

fn bridge_ops(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let bb = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut ops = log_ops(bb(-11.6, BEAM_Y, BEAM_Z), bb(11.4, BEAM_Y, BEAM_Z), BEAM_R, seed, 0.0);
    for sx in [-1.0, 1.0] {
        ops.extend(log_ops(
            bb(sx * 9.2, BEAM_Y + 0.2, -0.5),
            bb(sx * 9.0, BEAM_Y, BEAM_Z),
            1.35,
            (seed as f64 + 2.0 + sx) as u64,
            0.15,
        ));
        ops.push(add(Ring(bb(sx * 10.6, BEAM_Y, BEAM_Z), v(1.0, 0.0, 0.0).unit(), BEAM_R - 0.1, 0.4), 0.05)); // iron band
        // a knee brace from the post up to the beam
        ops.push(add(Cone(bb(sx * 9.0, BEAM_Y, 2.4), bb(sx * 5.6, BEAM_Y, BEAM_Z - 0.6), 0.65, 0.65), 0.15));
    }
    let deck = vec![[-1.0, -18.2, 7.4, 1.05], [1.4, -20.0, 5.9, 1.15], [4.0, -17.2, 8.2, 1.05]];
    for (j, [x, y1, z1, r]) in deck.iter().copied().enumerate() {
        let (a, b) = (bb(x, BEAM_Y + 1.7, BEAM_Z + BEAM_R + 0.75), bb(x + 0.25 * j as f64, y1, z1));
        ops.extend(log_ops(a, b, r, seed + 5 + j as u64, 0.12));
        let d = (b - a).unit();
        for i in 0..4 {
            // splintered end
            let an = 2.0 * PI * i as f64 / 4.0 + j as f64;
            let o = v(an.cos(), 0.0, an.sin()) * r * 0.5;
            ops.push(add(Cone(b + o, b + o + d * (1.3 + 0.7 * ((i * 7 + j) % 3) as f64), cfg.r_haft(0.5), cfg.tip(0.2)), 0.1));
        }
    }
    // a trestle post in the river under the longest log: it carries the log, so nothing hangs free
    ops.extend(log_ops(bb(1.6, -18.6, -0.5), bb(1.6, -18.3, 5.6), 1.0, seed + 11, 0.2));
    ops.extend(log_ops(bb(-6.4, -18.2, -0.5), bb(-6.0, -18.4, 3.0), 1.1, seed + 12, 0.2)); // stump of its neighbour
    for i in 0..3 {
        let an = 2.1 * i as f64;
        let q = bb(-6.0 + 0.5 * an.cos(), -18.4 + 0.5 * an.sin(), 3.4);
        ops.push(add(Cone(q, q + v(0.0, 0.0, 1.2 + 0.5 * i as f64), cfg.r_haft(0.5), cfg.tip(0.2)), 0.1));
    }
    ops
}

/// Water sheet with wave ridges, stony banks and tongues of flame.
fn river_ops(cfg: &Cfg, hh: f64, r_top: f64, seed: u64) -> Vec<Op> {
    let n = Noise3::new(1.6, seed);
    let water = move |p: V3| {
        let (xx, yy) = (p[0], p[1]);
        let vv = yy - river_y(xx);
        let wav = 0.2 * (1.9 * vv + 0.9 * (0.45 * xx).sin() + 1.2 * n.at(v(xx, yy, 0.0))).sin();
        ((p[2] - (hh + 0.7 + wav)) * 0.85).max(vv.abs() - 4.3)
    };
    let mut ops = vec![add(Func(water, v(-r_top, RIVER_Y - 6.0, hh - 0.7), v(r_top, RIVER_Y + 12.0, hh + 1.2)), 0.1)];
    let mut rng = Rng::new(seed);
    let rough = Arc::new(Noise3::new(0.8, seed + 1));
    for side in [-1.0, 1.0] {
        for x in arange(-22.0, 22.1, 1.7).collect::<Vec<_>>() {
            let q = v(x + rng.uniform(-0.3, 0.3), river_y(x) + side * (4.5 + rng.uniform(-0.2, 0.3)), hh + 0.35);
            if q[0].hypot(q[1]) < r_top - 0.8 {
                let rad = v(rng.uniform(1.0, 1.5), rng.uniform(0.8, 1.1), rng.uniform(0.65, 1.05));
                ops.push(add(
                    Displace(Ellipsoid(q, rad, rot(0.0, 0.0, rng.uniform(-40.0, 40.0))), grain([(0.12, &rough)]), 0.15),
                    0.3,
                ));
            }
        }
    }
    for [x, dy, ll, lean] in [
        [-15.2, 0.4, 5.0, 1.0],
        [-13.4, -1.0, 3.4, -1.0],
        [-10.8, -2.4, 4.0, 1.0],
        [-3.6, -1.2, 3.6, -1.0],
        [6.6, -2.6, 4.2, 1.0],
        [9.4, -1.6, 5.4, -1.0],
        [12.4, -0.2, 3.8, 1.0],
        [14.8, 0.8, 4.8, -1.0],
        [6.8, 0.6, 3.0, -1.0],
    ] {
        let p0 = v(x, river_y(x) + dy, hh + 0.4);
        let p1 = p0 + v(lean * 1.5, 0.2, ll * 0.6);
        let p2 = p0 + v(-lean * 0.5, -0.1, ll);
        ops.extend(bones::bezier_tube(p0, p1, p2, 1.0, cfg.tip(0.16), 12, 0.12));
        let q2 = p0 + v(-lean * 1.7, 0.1, ll * 0.5); // a smaller tongue beside it
        ops.extend(bones::bezier_tube(p0, p0 + v(-lean * 0.4, 0.0, ll * 0.3), q2, 0.8, cfg.tip(0.16), 8, 0.2));
    }
    ops
}

/// The last hero's shield, helmet and sword.
fn gear_ops(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let gg = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let rough = Arc::new(Noise3::new(1.2, seed));
    let mut ops = vec![add(Displace(Ellipsoid(gg(16.2, 3.6, 0.6), v(3.0, 2.6, 2.6), M3::ID), grain([(0.3, &rough)]), 0.35), 0.0)];
    // kite shield, its broad end up on the rock
    let (top, foot) = (gg(15.2, 1.4, 3.7), gg(12.6, -4.4, 0.7));
    let ax = (foot - top).unit();
    let side = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let nrm = side.cross(ax).unit();
    let nrm = if nrm[2] > 0.0 { nrm } else { -nrm };
    ops.push(add(FlatCone::new(top, foot, 2.7, 0.7, 1.1, side).rounded(0.3), 0.1));
    let inner = cfg.pick(0.5, 0.75);
    ops.push(sub(FlatCone::new(top + nrm * 0.72, foot + nrm * 0.72 - ax * 0.5, 2.7 - inner, 0.45, 0.8, side).rounded(0.1), 0.05));
    let c = top + ax * 0.6 + nrm * 0.35;
    ops.push(add(Ellipsoid(c, v(0.95, 0.95, 0.95), M3::ID), 0.1));
    for d in [side, ax] {
        // iron straps crossing at the boss
        ops.push(add(Cone(c - d * 1.9 - nrm * 0.1, c + d * 1.9 - nrm * 0.1, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05));
    }
    // pointed helmet
    let (hc, h_r) = (gg(18.4, -3.6, 1.2), rot(-14.0, 16.0, 20.0));
    let pp = |q: V3| hc + h_r * q;
    ops.push(add(Ellipsoid(pp(v(0.0, 0.0, 0.0)), v(1.75, 1.9, 1.9), h_r), 0.05));
    ops.push(add(Cone(pp(v(0.0, 0.0, 1.0)), pp(v(0.0, 0.0, 2.9)), 1.2, 0.42), 0.5));
    ops.push(add(Cone(pp(v(0.0, 0.0, 2.6)), pp(v(0.0, 0.0, 3.9)), cfg.r_haft(0.45), cfg.tip(0.22)), 0.1));
    ops.push(add(Sphere(pp(v(0.0, 0.0, 3.0)), 0.55), 0.05));
    ops.push(add(Ring(pp(v(0.0, 0.0, -0.3)), (h_r * v(0.0, 0.0, 1.0)).unit(), 1.75, 0.34), 0.05));
    ops.push(add(Cone(pp(v(0.0, -1.85, 0.2)), pp(v(0.0, -2.0, -1.5)), cfg.r_feature(0.36), cfg.r_feature(0.36)), 0.05));
    // sword driven into the ground
    let (s0, sd) = (gg(20.6, 0.6, -0.4), v(-0.16, -0.1, 1.0).unit());
    let sw = sd.cross(v(0.3, 1.0, 0.0)).unit();
    ops.push(add(FlatCone::new(s0, s0 + sd * 6.4, 0.6, 0.75, cfg.pick(0.75, 1.1), sw).rounded(0.25), 0.1));
    ops.push(add(Cone(s0 + sd * 6.6 - sw * 1.6, s0 + sd * 6.6 + sw * 1.6, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.1));
    ops.push(add(Cone(s0 + sd * 6.6, s0 + sd * 8.9, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.1));
    ops.push(add(Sphere(s0 + sd * 9.2, 0.72), 0.1));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2171;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.162, 0.17));
    let t_fin = cfg.pick(0.7, 1.1);
    let grow = cfg.pick(0.0, 0.12);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    // heads
    let (mut hb, mut det, mut infos) = (Vec::new(), Vec::new(), Vec::new());
    for (c, pitch, yaw, jaw) in HEADS.iter().copied() {
        let (b, d, info) = young_dragon::head_ops(cfg, zz(c[0], c[1], c[2]), rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0), jaw);
        hb.push(b);
        det.extend(d);
        infos.push(info);
    }
    let nape = |i: usize, back: f64, up: f64| {
        let (c, pitch, yaw, _) = HEADS[i];
        zz(c[0], c[1], c[2]) + rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0) * v(0.0, back, up)
    };
    // central neck, trunk and tail
    let p = spline(
        &[
            nape(0, 1.4, -0.4),
            nape(0, 3.0, -1.6),
            zz(0.0, -3.2, 31.4),
            zz(0.0, -2.9, 27.2),
            zz(0.0, -2.9, 23.4),
            zz(0.0, -1.7, 19.6),
            zz(0.0, 0.8, 15.6),
            zz(0.0, 3.6, 11.8),
            zz(0.0, 6.8, 8.4),
            zz(-0.4, 10.4, 5.0),
            zz(-3.0, 14.2, 2.7),
            zz(-8.0, 16.4, 1.7),
            zz(-13.4, 14.2, 1.5),
            zz(-16.8, 9.2, 1.7),
            zz(-17.4, 4.0, 2.6),
            zz(-16.2, 0.2, 3.8),
        ],
        8,
    );
    let knots = [0.0, 3.0, 8.0, 13.0, 17.0, 21.0, 26.0, 30.0, 35.0, 44.0, 58.0, arclen(&p)[p.len() - 1]];
    let radii = [1.75, 1.85, 2.05, 2.6, 3.9, 4.2, 3.7, 3.0, 2.3, 1.6, 0.95, 0.55];
    let trunk = Spine::along(p, &knots, &radii, grow, cfg.r_haft(0.5), |p, _| {
        let w = ((p[1] - 6.0) / 6.0).clamp(0.0, 1.0); // neck and torso: up and back; tail on the ground: up
        v(0.0, 0.75, 0.66).unit() * (1.0 - w) + UP * w
    });
    let mut chains = vec![trunk];
    // side necks
    for (i, sx) in [(1, -1.0), (2, 1.0)] {
        let (V3([hx, hy, hz]), _, yaw, _) = HEADS[i];
        let pts = [
            nape(i, 1.4, -0.4),
            nape(i, 3.2, -1.2),
            zz(hx * 0.8, hy + 6.4, hz - 2.6),
            zz(sx * 5.6, -2.0, 23.6 + 0.2 * (hz - 27.0)),
            zz(sx * 2.8, -2.2, 20.4),
        ];
        let p = spline(&pts, 8);
        let (s, n) = (arclen(&p), p.len());
        let t = gradient(&p).into_iter().map(V3::unit).collect::<Vec<_>>();
        let r = s.iter().map(|s0| interp(s0 / s[n - 1], &[0.0, 0.3, 0.7, 1.0], &[1.7, 1.75, 2.15, 2.9]) + grow).collect();
        // the back: up and back, turned with the head by the neck's end
        let back = |i: usize| {
            let a = yaw.to_radians() * (1.0 - i as f64 / (n as f64 - 1.0));
            v(-0.8 * a.sin(), 0.8 * a.cos(), 0.6).perp(t[i]).unit()
        };
        let back = (0..n).map(back).collect();
        chains.push(Spine { p, r, s, t, back });
    }
    let mut ops = chains[0].tubes(0.1);
    // broad chest belly hips
    ops.push(add(Ellipsoid(zz(0.0, -2.2, 19.6), v(5.2, 3.9, 4.4), rot(22.0, 0.0, 0.0)), 1.5));
    ops.push(add(Ellipsoid(zz(0.0, 0.6, 15.4), v(4.3, 3.8, 4.1), rot(32.0, 0.0, 0.0)), 1.5));
    ops.push(add(Ellipsoid(zz(0.0, 3.8, 11.4), v(3.8, 3.5, 3.3), rot(40.0, 0.0, 0.0)), 1.2));
    for c in &chains[1..] {
        ops.push(add(Tube::new(&c.p, &c.r, true), 1.1));
    }
    for mut b in hb {
        b[0].k = 0.7;
        ops.extend(b);
    }
    for sx in [-1.0, 1.0] {
        hind_leg(cfg, sx, hh, &mut ops, &mut det);
    }
    for (b, d) in [grip_arm(cfg, hh), raised_arm(cfg, hh)] {
        ops.extend(b);
        det.extend(d);
    }
    for c in &chains {
        det.extend(dorsal_spines(cfg, c, t_fin));
    }
    let end = chains[0].p.len() - 1;
    det.extend(tail_spade(cfg, chains[0].p[end], chains[0].t[end], t_fin));
    for sx in [-1.0, 1.0] {
        det.extend(wing(cfg, sx, hh));
    }
    // the figure's field
    let ((lo0, hi0), (lo1, hi1)) = (ops_bounds(&ops), ops_bounds(&det));
    let (mut lo, hi) = (lo0.min(lo1) - V3::splat(1.0), hi0.max(hi1) + V3::splat(1.0));
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    let quiet = infos.iter().map(|info| (info.mouth0, info.mouth1, 0.9)).collect::<Vec<_>>();
    // the belly plates and scale flow follow whichever neck is nearest
    let all = |part: fn(&Spine) -> &Vec<V3>| chains.iter().flat_map(|c| part(c).iter().copied()).collect::<Vec<_>>();
    let (p, t, back) = (all(|c| &c.p), all(|c| &c.t), all(|c| &c.back));
    let (r, s) = (
        chains.iter().flat_map(|c| c.r.clone()).collect::<Vec<_>>(),
        chains.iter().flat_map(|c| c.s.clone()).collect::<Vec<_>>(),
    );
    scale_pass(&mut f, &Trunk { p: &p, r: &r, s: &s, t: &t, back: &back }, &quiet, 0.6, seed);
    f.apply_each(&det);
    for info in &infos {
        young_dragon::eye_details(&mut f, &info.eyes);
        for h in &info.horns {
            // a core through each horn: the kit's ring grooves cut right across a tilted one
            f.apply_each(&bones::bezier_tube(h[0], h[1], h[2], 0.68, cfg.pick(0.2, 0.5), 14, 0.05));
        }
    }
    f.map(|_, d| d - cfg.pick(0.035, 0.02)); // a hair of growth for the tooth, claw and spine tips
    f.floor(hh - 0.6);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let top = f.surface_point(infos[0].top, v(0.0, 0.0, 1.0), 4.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let fig = f.to_solid()?;
    // scenery
    let sops = [river_ops(cfg, hh, r_top, seed), bridge_ops(cfg, hh, seed), gear_ops(cfg, hh, seed)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let (lo, hi) = ops_bounds(&sops);
    let lo = (lo - V3::splat(0.6)).max(v(-r_top - 0.5, -r_top - 0.5, hh - 1.0));
    let mut g = Field::new(lo, hi + V3::splat(0.6), cfg.vox(0.15));
    g.apply_ops(&sops);
    g.floor(hh - 0.6);
    g.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.2)));
    g.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&g.to_solid()?).union(&fig);
    let out = largest(out);
    figure(out, &[("head_top", head_top)])
}
