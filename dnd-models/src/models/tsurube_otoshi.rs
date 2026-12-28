//! Tsurube-otoshi, Medium, 25 mm base: the well-bucket drop of Japanese folklore, a huge head that lurks in the crown of a
//! roadside pine and comes down on whoever walks beneath, as a bucket drops into a well. It has just landed one: the
//! traveller is in its mouth to the waist, one toe still scraping the road, the other leg kicking, one hand clawing at its cheek.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::Sites;
use crate::kits::monster::yokai::merge;
use crate::kits::{loft, monster};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-1.4, -1.7, 12.6), r: rot(9.0, -7.0, -9.0), s: 1.0 });
const SKULL: V3 = v(0.0, 0.9, 1.5);
const SKULL_R: V3 = v(5.5, 5.2, 5.1);
const HOOK: V3 = v(-1.7, 0.1, 25.2);
static TRUNK: LazyLock<Vec<V3>> = LazyLock::new(|| {
    monster::loft::curve3(
        &[v(5.6, 5.9, -0.8), v(6.0, 6.1, 4.0), v(5.1, 6.7, 10.0), v(6.3, 6.2, 16.0), v(5.2, 5.4, 21.5), v(6.2, 5.0, 26.0)],
        26,
    )
});
static BRANCH: LazyLock<Vec<V3>> = LazyLock::new(|| {
    monster::loft::curve3(
        &[v(5.6, 5.5, 20.6), v(3.0, 3.9, 23.4), v(0.6, 1.3, 24.4), HOOK, v(-3.9, -1.0, 24.9), v(-6.0, -2.4, 26.2)],
        20,
    )
});
const MW: f64 = 4.1;
/// `loft.cord`, never thinner than 2 * fdm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64], fdm: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    loft::cord(
        &pts.iter().copied().map(|p| p).collect::<Vec<_>>(),
        &rs.iter().copied().map(|r| cfg.pick(r, r.max(fdm))).collect::<Vec<_>>(),
    )
}

/// (upper edge, lower edge) of the open mouth: a crescent, corners pulled up.
fn mouth_z(x: f64) -> [f64; 2] {
    let q = (x.abs() / MW).clamp(0.0, 1.0);
    [-1.25 + 1.25 * q.powi(2), -5.0 + 4.7 * q.powf(2.3)]
}

/// Front of the tooth row.
fn arch_y(x: f64) -> f64 {
    -4.75 + 0.155 * x * x
}

fn mouth_cut(ll: &Local) -> impl Prim + 'static {
    let ll = *ll;
    let f = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c) / ll.s;
        let [hi, lo] = mouth_z(x);
        let d = smax((z - hi).max(lo - z) * 0.8, x.abs() - MW, 0.25);
        smax(d, y + 1.4, 0.4)
    };
    let c = ll.p(v(0.0, -4.2, -2.6));
    Func(f, c - V3::splat(5.2), c + V3::splat(5.2))
}

/// Eyelid: a shell round the ball, on the far side of a plane through its center.
fn lid(c: V3, r: f64, t: f64, n: V3, off: f64) -> impl Prim + 'static {
    let n = n.unit();
    let m = V3::splat(r + t + 0.2);
    Func(move |p: V3| smax((p - c).len() - (r + t), off - (p - c).dot(n), 0.18), c - m, c + m)
}

fn face_ops(ll: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    o.push(add(ll.ell(SKULL, SKULL_R, M3::ID), 0.0));
    o.push(add(ll.ell(v(0.0, -0.5, -2.2), v(5.0, 4.5, 4.0), M3::ID), 1.6));
    o.push(add(ll.ell(v(0.0, -3.4, -5.6), v(2.4, 1.7, 1.3), M3::ID), 1.1));
    o.push(add(ll.ell(v(0.0, -4.4, -6.1), v(1.25, 0.95, 0.8), M3::ID), 0.6)); // chin
    for s in [-1.0, 1.0] {
        // cheek pushed up by the bite
        o.push(add(ll.ell(v(s * 3.55, -2.95, 0.15), v(1.45, 1.35, 1.1), rot(0.0, s * 24.0, 0.0)), 0.8));
        o.push(add(ll.ell(v(s * 4.2, -1.3, -3.4), v(1.0, 1.9, 1.8), M3::ID), 0.8)); // jaw muscle
        // brow ridge, down at the nose
        o.push(add(ll.ell(v(s * 1.9, -4.15, 3.35), v(1.75, 0.8, 0.6), rot(0.0, s * -20.0, s * 14.0)), 0.5));
    }
    // nose
    o.push(add(
        loft::Loft::new(
            &[
                (v(0.0, -4.0, 3.0), 0.65, 0.5, 0.7),
                (v(0.0, -4.75, 1.9), 0.6, 0.6, 0.8),
                (v(0.0, -5.6, 0.75), 0.85, 0.7, 0.9),
                (v(0.0, -6.05, 0.1), 0.95, 0.7, 0.8),
            ]
            .into_iter()
            .map(|(q, a, h, d)| (ll.p(q), a, h, d))
            .collect::<Vec<_>>(),
            ll.r * v(0.0, -1.0, 0.25),
            14,
        ),
        0.5,
    ));
    for s in [-1.0, 1.0] {
        o.push(add(ll.ell(v(s * 1.1, -5.35, -0.1), v(0.7, 0.8, 0.58), rot(0.0, 0.0, s * 20.0)), 0.25));
        o.push(sub(ll.ell(v(s * 0.62, -5.85, -0.55), v(0.32, 0.45, 0.32), M3::ID), 0.1));
        o.push(sub(
            loft::cord(
                &[ll.p(v(s * 1.35, -5.85, 0.45)), ll.p(v(s * 1.95, -5.2, 0.35)), ll.p(v(s * 1.9, -4.8, -0.4))],
                &[0.1, 0.16, 0.12],
            ),
            0.12,
        ));
    }
    // ears: a cupped shell, rolled rim, long lobe
    for s in [-1.0, 1.0] {
        let rr = rot(0.0, s * -8.0, s * 28.0);
        let c = v(s * 5.55, 0.2, 0.9);
        o.push(add(ll.ell(c, v(0.55, 1.15, 1.75), rr), 0.25));
        o.push(sub(ll.ell(c + rr * v(s * 0.55, -0.15, 0.2), v(0.5, 0.65, 1.05), rr), 0.12));
        o.push(add(ll.cone(c + rr * v(s * 0.05, -0.35, -1.5), c + rr * v(s * 0.1, -0.35, -2.55), 0.5, 0.6), 0.3));
    }
    o
}

fn feature_ops(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    o.push(sub(mouth_cut(ll), 0.18));
    // teeth: big and square, two of them long
    let teeth = cfg.choose(8, 6);
    let n = teeth as f64;
    for row in [0, 1] {
        let m = teeth - row;
        for i in 0..m {
            let x = (i as f64 - (m - 1) as f64 / 2.0) * 7.3 / n * (1.0 - 0.05 * row as f64);
            let z = mouth_z(x)[row];
            let gap = if row == 1 { mouth_z(x)[0] - z } else { z - mouth_z(x)[1] };
            let h = [0.72_f64, 0.6][row].min(0.4 * gap) + (if row == 0 && (i == 1 || i == teeth - 2) { 0.22 } else { 0.0 });
            let a = (0.31 * x).atan().to_degrees();
            let k = if row == 1 { 1.0 } else { -1.0 };
            o.push(add(
                ll.cuboid(
                    v(x, arch_y(x) + 0.5, z + k * (h - 0.35)),
                    v(7.3 / n / 2.0 * 0.96, 0.6, h + 0.3),
                    0.2,
                    rot(0.0, k * x * 1.2, a),
                ),
                0.0,
            ));
        }
    }
    let xs = linspace(-MW, MW, 13).collect::<Vec<_>>();
    for row in [0, 1] {
        let q = xs.iter().copied().map(|t| 1.0 - (t.abs() / MW).powi(2)).collect::<Vec<_>>();
        let pts = xs
            .iter()
            .copied()
            .zip(q.iter().copied())
            .map(|(x, u)| {
                ll.p(v(
                    x,
                    arch_y(x) + (if row == 1 { 0.1 } else { 0.0 }) - 0.25 * u,
                    mouth_z(x)[row] + (if row == 1 { -0.28 } else { 0.28 }),
                ))
            })
            .collect::<Vec<_>>();
        o.push(add(
            cord(
                cfg,
                &pts,
                &q.iter().copied().map(|u| 0.27 + (if row == 1 { 0.24 } else { 0.13 }) * u.powf(0.6)).collect::<Vec<_>>(),
                0.55,
            ),
            if row == 1 { 0.4 } else { 0.2 },
        ));
    }
    for s in [-1.0, 1.0] {
        // folds
        let c = monster::loft::curve3(
            &[ll.p(v(s * 1.7, -5.0, 0.1)), ll.p(v(s * 2.9, -4.55, -0.7)), ll.p(v(s * 4.35, -3.1, -0.55))],
            8,
        );
        o.push(sub(loft::cord(&c, &[0.14, 0.2, 0.24, 0.26, 0.25, 0.22, 0.16, 0.08]), 0.25));
    }
    o.push(sub(
        loft::cord(&[ll.p(v(-1.4, -4.75, -5.45)), ll.p(v(0.0, -5.15, -5.5)), ll.p(v(1.4, -4.75, -5.45))], &[0.08, 0.2, 0.08]),
        0.2,
    ));
    // eyes
    for s in [-1.0, 1.0] {
        let e = v(s * 2.05, -3.75, 1.95);
        o.push(sub(ll.ell(e + v(0.0, -0.8, 0.0), v(1.5, 1.05, 1.15), rot(0.0, s * -14.0, s * 14.0)), 0.4));
        let c = ll.p(e);
        o.push(add(Sphere(c, 1.28), 0.0));
        let look = (ll.r * v(-s * 0.12, -1.0, -0.2)).unit();
        if !cfg.fdm {
            o.push(sub(Ring(c + look * 1.15, look.unit(), 0.62, 0.11), 0.04));
        }
        o.push(sub(Sphere(c + look * 1.36, cfg.pick(0.3, 0.42)), 0.04));
        o.push(add(lid(c, 1.28, cfg.pick(0.32, 0.5), ll.r * v(-s * 0.42, 0.15, 1.0), 0.48), 0.1));
        o.push(add(lid(c, 1.28, cfg.pick(0.28, 0.5), ll.r * v(-s * 0.05, 0.3, -1.0), 0.68), 0.15));
        for j in [0.0, 1.0] {
            // bags
            o.push(sub(
                loft::cord(
                    &[
                        ll.p(v(s * 1.1, -4.95, 0.85 - 0.3 * j)),
                        ll.p(v(s * 2.2, -4.75, 0.35 - 0.38 * j)),
                        ll.p(v(s * 3.4, -3.9, 0.75 - 0.35 * j)),
                    ],
                    &[0.06, 0.15, 0.06],
                ),
                0.15,
            ));
        }
        for (z0, z1) in [(2.5, 3.1), (2.0, 2.1), (1.5, 1.1)] {
            o.push(sub(ll.cone(v(s * 3.6, -3.35, z0), v(s * 4.5, -2.4, z1), 0.14, 0.07), 0.15));
        }
    }
    for x in [-0.4_f64, 0.4] {
        // frown
        o.push(sub(ll.cone(v(x, -4.75, 2.9), v(x * 1.6, -4.6, 3.9), 0.15, 0.07), 0.15));
    }
    for z in [4.55, 5.2] {
        // forehead creases, dipping to the frown
        o.push(sub(
            loft::cord(
                &[[-2.5, 0.0], [-1.3, 0.3], [0.0, -0.15], [1.3, 0.3], [2.5, 0.0]]
                    .into_iter()
                    .map(|[x, w]| {
                        ll.p(v(
                            x,
                            SKULL[1] - 5.2 * (1.0 - (x / 5.5).powi(2) - ((z + w - 1.5) / 5.1).powi(2)).max(0.0).sqrt() - 0.03,
                            z + w,
                        ))
                    })
                    .collect::<Vec<_>>(),
                &[0.06, 0.17, 0.19, 0.17, 0.06],
            ),
            0.18,
        ));
    }
    o
}

/// Bushy brows, each of four locks laid outward and flaring up at the end.
fn brows(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        for (_, [x, z, ln, up]) in
            [[0.5, 2.95, 1.9, 0.35], [1.3, 3.25, 2.4, 0.5], [2.2, 3.65, 2.6, 0.75], [2.9, 3.95, 2.5, 1.0]].into_iter().enumerate()
        {
            let p = ll.p(v(s * x, -4.75 + 0.14 * x * x, z));
            ops.push(add(
                loft::lock(
                    cfg,
                    p,
                    ll.r * v(s * 1.0, -0.4, up),
                    ln,
                    0.55,
                    ll.r * v(-s * up * 0.6, 0.0, 1.0),
                    ll.r * v(s * 0.5, 0.25, 1.0),
                    0.36,
                    0.1,
                ),
                0.08,
            ));
        }
    }
    ops
}

/// Hair dragged up over the skull to the knot: every groove runs to the crown.
fn scalp(cfg: &Cfg, ll: &Local) -> impl Prim + 'static {
    let cfg = *cfg;
    let ll = *ll;
    let r = SKULL_R + V3::splat(0.38);
    let f = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c) / ll.s;
        let q = v(x, y, z) - SKULL;
        let k0 = q.zip(r, |a, b| a / b).len();
        let k1 = q.zip(r, |a, b| a / (b * b)).len() + 1e-6;
        let d = k0 * (k0 - 1.0) / k1;
        let az = q[1].atan2(q[0]);
        let rho = q[0].hypot(q[1]);
        let tw = az + 0.05 * (q[2] * 0.9 + 3.0 * az).sin();
        let g = 0.62 * (tw * 13.0).sin().abs() + 0.38 * (tw * 31.0 + 1.0).sin().abs(); // sharp valleys between round locks
        let d = d - cfg.pick(0.34, 0.2) * (g - 0.5) * (rho / 2.6).clamp(0.0, 1.0);
        // knot: the hair gathers into a neck under the rope
        let neck = rho - (0.95 + 2.6 * (-(z - 5.6).max(0.0) / 0.75).exp()) - 0.14 * (az * 9.0 + z * 1.6).sin();
        let d = smin(d, smax(smax(neck * 0.75, z - 8.4, 0.3), 5.0 - z, 0.3), 0.5);
        // hairline: open face, in front of the ears, ragged nape
        let top = 5.95 - 0.05 * x * x + 0.18 * (x * 4.2).cos();
        let side = 0.55 + 0.12 * (z * 4.0).cos();
        let face = smax(z - top, y - (side - 2.3 * ((z - 2.2) / 3.4).clamp(0.0, 1.0)), 0.5);
        let d = smax(d, -face, 0.15);
        smax(d, -(z + 4.7 + 0.25 * (az * 9.0).sin()), 0.4)
    };
    let p = ll.p(SKULL);
    Func(f, p - V3::splat(8.2), p + V3::splat(8.2))
}

/// A lock that follows the skull upward from azimuth az, elevation el (degrees), then peels off and streams up.
fn peel(cfg: &Cfg, ll: &Local, az: f64, el: f64, ln: f64, w: f64, sway: f64, lift: f64) -> Op {
    let a = az.to_radians();
    let (d, t) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
    let mut rows = Vec::new();
    let mut q0 = V3::default();
    for u in linspace(0.0, 1.0, 7) {
        let e = (el + u.min(0.5) * ln * 11.0).to_radians();
        let mut q = SKULL
            + (SKULL_R + V3::splat(0.35)).zip(d * e.cos() + v(0.0, 0.0, e.sin()), |a, b| a * b)
                * (0.9 + 0.13 * (u / 0.35).min(1.0));
        if u > 0.5 {
            let vv = u - 0.5;
            q = q0 + (d * (0.25 + lift) * (1.0 - 0.8 * vv) + v(0.0, 0.0, 1.0)) * vv * ln;
        } else {
            q0 = q;
        }
        let q = q + t * sway * (PI * 1.9 * u).sin() * (0.3 + u);
        let hw = w * (0.35 + 1.6 * u).min(1.62 * (1.0 - u) + 0.08).min(1.0);
        let tip = cfg.pick(0.29, 0.5);
        rows.push((ll.p(q), tip.max(cfg.pick(0.46, 0.54) * (1.0 - 0.35 * u.powi(2))), tip.max(hw), tip.max(hw)));
    }
    add(loft::Loft::new(&rows, ll.r * t, 15).blade(cfg.pick(0.26, 0.0)), 0.06)
}

/// Loose locks streaming upward from the drop: two staggered tiers round the head.
fn loose_ops(cfg: &Cfg, ll: &Local, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let jt = |rng: &mut Rng, k: f64| k * rng.uniform(-1.0, 1.0);
    for (i, az) in linspace(16.0, 164.0, cfg.choose(11, 8)).enumerate() {
        ops.push(peel(
            cfg,
            ll,
            az + jt(rng, 4.0),
            -40.0 + jt(rng, 8.0),
            7.4 + jt(rng, 1.1),
            1.25 + jt(rng, 0.12),
            0.6 * (if i % 2 == 0 { 1.0 } else { -1.0 }) + jt(rng, 0.2),
            0.45 + jt(rng, 0.15),
        ));
    }
    for (i, az) in linspace(-30.0, 210.0, cfg.choose(11, 8)).enumerate() {
        ops.push(peel(
            cfg,
            ll,
            az + jt(rng, 5.0),
            6.0 + jt(rng, 8.0),
            6.2 + jt(rng, 1.2),
            1.2 + jt(rng, 0.12),
            0.55 * (-1.0_f64).powf((i / 2) as f64) + jt(rng, 0.2),
            0.15 + jt(rng, 0.1),
        ));
    }
    ops
}

/// The rope: uneven locks twisted together, wound round the branch, the end blown loose.
fn rope_ops(cfg: &Cfg, ll: &Local, _rng: &mut Rng) -> Vec<Op> {
    let (a, b) = (ll.p(v(0.0, 0.9, 7.0)), HOOK + v(0.0, 0.0, -0.5));
    let mut ops = vec![add(cord(cfg, &[a, (a + b) / 2.0, b], &vec![0.6; 3], 0.55), 0.0)];
    let (u, vv, _) = frame(b - a, v(0.0, 1.0, 0.0));
    let nn = 5;
    for i in 0..nn {
        let r = [0.56, 0.44, 0.52, 0.4, 0.5][i];
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 14) {
            let th = 2.0 * PI * (i as f64 / nn as f64 + 1.15 * t);
            let rr = (0.72 + 0.12 * (5.0 * t + 2.0 * i as f64).sin()) * (1.15 - 0.2 * t);
            pts.push(a + (b - a) * t + (u * th.cos() + vv * th.sin()) * rr);
        }
        ops.push(add(cord(cfg, &pts, &vec![r; 14], 0.55), 0.05));
    }
    // turns round the branch
    let far = |i: &usize| (BRANCH[*i] - HOOK).len();
    let k = (0..BRANCH.len()).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
    let ax = (BRANCH[k + 1] - BRANCH[k - 1]).unit();
    let (u, vv, _) = frame(ax, UP);
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, 30) {
        let th = 2.0 * PI * 3.0 * t - 1.5;
        pts.push(HOOK + ax * 3.1 * (t - 0.5) + (u * th.cos() + vv * th.sin()) * 1.02);
    }
    ops.push(add(cord(cfg, &pts, &vec![cfg.pick(0.5, 0.52); 30], 0.55), 0.05));
    for (d, ln) in [(v(-0.5, -0.9, 0.1), 3.2), (v(-0.3, 0.9, 0.3), 2.8)] {
        ops.push(add(loft::lock(cfg, HOOK + d.unit() * 0.8, d, ln, 0.8, v(0.0, 0.0, 1.0), v(d[0], d[1], 0.9), 0.42, 0.1), 0.1));
    }
    ops
}

fn traveller_ops(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let hip = ll.p(v(0.1, -5.7, -3.35));
    let ax = (hip - ll.p(v(0.0, -2.0, -2.7))).unit();
    // body in the jaws: kimono with folds, sash
    let rows = vec![
        (ll.p(v(0.0, -1.6, -2.7)), 1.35, 0.95, 0.95),
        (ll.p(v(0.0, -4.4, -2.75)), 1.45, 1.05, 1.0),
        (hip + ax * 0.2 + v(0.0, 0.0, 0.1), 1.75, 1.25, 1.2),
        (hip + v(0.0, -1.1, -1.0), 1.75, 1.1, 1.1),
    ];
    let body = loft::Loft::new(&rows, ll.r * v(0.0, -0.35, 1.0), 16);
    o.push(add(body, 0.0));
    let s = ll.p(v(0.0, -5.35, -2.9));
    o.push(add(Ring(s, (ax + v(0.0, 0.0, -0.15)).unit(), 1.28, cfg.pick(0.36, 0.5)), 0.08)); // sash
    // skirts blown off the thighs
    let knee = vec![v(-3.05, -9.75, 5.6), v(0.55, -9.7, 4.7)];
    let hips = vec![hip + v(-0.75, -0.7, -0.6), hip + v(0.75, -0.7, -0.6)];
    for ((h, k), w) in hips.iter().copied().zip(knee.iter().copied()).zip([-1.0, 1.0].into_iter()) {
        let d = (k - h).unit();
        o.push(add(Cone(h, h + d * 1.7, 1.05, 1.2), 0.25));
        o.push(add(Ring(h + d * 1.75, d.unit(), 1.0, cfg.pick(0.27, 0.42)), 0.08)); // hem
        for j in 0..5 {
            // folds
            let (u, vv, _) = frame(d, UP);
            let a = 2.0 * PI * j as f64 / 5.0 + w;
            let r = u * a.cos() + vv * a.sin();
            o.push(sub(
                loft::cord(&[h + r * 1.1 - d * 0.6, h + d * 0.7 + r * 1.17, h + d * 1.9 + r * 1.25], &[0.05, 0.12, 0.16]),
                0.35,
            ));
        }
        o.push(add(
            loft::Loft::free(&[(h + d * 0.6, 0.9, 0.9, 0.9), (h + d * 2.0, 0.82, 0.82, 0.82), (k, 0.66, 0.66, 0.66)], 8).cap(1.0),
            0.05,
        ));
    }
    let ank = vec![v(-4.35, -9.9, 8.75), v(1.35, -9.15, 1.45)];
    for (i, (k, a)) in knee.iter().copied().zip(ank.iter().copied()).enumerate() {
        let d = (a - k).unit();
        let back = if i == 0 { v(-0.4, 0.8, 0.2) } else { v(0.0, 1.0, 0.0) };
        let back = (back - d * back.dot(d)).unit();
        let ln = (a - k).len();
        o.push(add(
            loft::Loft::free(
                &[
                    (k, 0.66, 0.66, 0.66),
                    (k + d * ln * 0.35 + back * 0.12, 0.74, 0.74, 0.74),
                    (a, cfg.pick(0.45, 0.56), cfg.pick(0.45, 0.56), cfg.pick(0.45, 0.56)),
                ],
                9,
            )
            .cap(1.0),
            0.1,
        ));
        if !cfg.fdm {
            for t in [0.3_f64, 0.46, 0.62, 0.78] {
                // shin wraps
                let rr = 0.74 - 0.32 * (t - 0.35).max(0.0);
                o.push(sub(
                    Ring(
                        k + d * ln * t + back * 0.1,
                        (d + back * 0.35 * (-1.0_f64).powf(((t * 6.0) as usize) as f64)).unit(),
                        rr + 0.03,
                        0.09,
                    ),
                    0.05,
                ));
            }
        }
        o.push(add(Ring(k + d * ln * 0.2 + back * 0.05, d.unit(), 0.6, cfg.pick(0.2, 0.3)), 0.06)); // tie below the knee
        // foot: toes pointed at the ground, or flung up
        let toe = if i == 0 { v(-0.55, -0.75, 0.55).unit() } else { v(0.25, -0.62, -0.75).unit() };
        let sole = if i == 1 { -toe.cross(d).cross(toe).unit() } else { toe.cross(d).cross(toe).unit() };
        let sole = if sole.dot(d) > 0.0 { sole } else { -sole };
        let w = toe.cross(sole);
        let rrr = M3([w, toe, sole]);
        let c = a + d * 0.35 + toe * 0.65;
        o.push(add(Ellipsoid(c, v(0.64, 1.25, 0.5), rrr), 0.18));
        for j in -1..2 {
            o.push(add(Sphere(c + toe * (1.2 - 0.14 * (j as f64).abs()) + w * 0.42 * j as f64, cfg.pick(0.3, 0.38)), 0.05));
        }
        if i == 1 {
            // straw sandal
            o.push(add(Cuboid(c + sole * 0.5 + toe * 0.05, v(0.68, 1.35, cfg.pick(0.2, 0.32)), 0.18, rrr), 0.03));
            o.push(add(Ring(c + toe * 0.1, toe.unit(), 0.52, cfg.pick(0.18, 0.3)), 0.05));
        }
    }
    // arm out of the corner of the mouth, hand clawing at the cheek
    let (sh, el, wr) = (ll.p(v(-2.3, -4.2, -2.3)), ll.p(v(-4.0, -6.4, -2.5)), ll.p(v(-3.9, -5.7, 0.2)));
    o.push(add(cord(cfg, &[sh, (sh + el) / 2.0, el], &[0.62, 0.6, 0.55], 0.55), 0.08));
    o.push(add(cord(cfg, &[el, (el + wr) / 2.0, wr], &[0.55, 0.5, 0.42], 0.55), 0.08));
    let d = (wr - el).unit();
    // sleeve fallen to the elbow
    o.push(add(
        loft::Loft::new(
            &[(el - d * 0.7, 0.7, 0.7, 0.8), (el + d * 0.1, 0.78, 0.65, 1.2), (el + d * 0.9, 0.72, 0.6, 1.0)],
            ll.r * v(0.0, 1.0, 0.0),
            7,
        ),
        0.1,
    ));
    let palm = wr + d * 0.5;
    o.push(add(Ellipsoid(palm, v(0.55, 0.34, 0.6), ll.r), 0.12));
    for [x, z] in [[-0.75, 0.75], [-0.25, 1.15], [0.3, 1.15], [0.85, 0.7]] {
        let q = palm + ll.r * v(x * 1.15, 0.1, z * 1.0);
        o.push(add(
            cord(cfg, &[palm + ll.r * v(x * 0.45, 0.0, 0.2), q, q + ll.r * v(x * 0.25, 0.65, 0.5)], &[0.33, 0.32, 0.3], 0.45),
            0.05,
        ));
    }
    o
}

/// A tuft of pine needles: a fan opening from its bud, the needles as sharp ribs with spiky ends.
fn tuft(cfg: &Cfg, p: V3, out: V3, r: f64, turn: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (u, vv, w) = frame(out, UP);
    let n = cfg.pick(9.0, 7.0);
    let f = move |at: V3| {
        let (dx, dy, dz) = (at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [a, b, h] = [u, vv, w].map(|k| k[0] * dx + k[1] * dy + k[2] * dz);
        let rho = a.hypot(b);
        let rib = ((b.atan2(a) + turn) * n / 2.0).sin().abs(); // 0 between needles
        let rr = (rho.powi(2) + (h * 1.05).powi(2)).sqrt();
        let lean = rho.atan2(h + 0.35);
        let mid = (rho / 0.35).clamp(0.0, 1.0);
        let d = rr - r * (1.12 - cfg.pick(0.3, 0.24) * mid * (1.0 - rib.powf(0.7)) + 0.14 * (lean * 9.0).cos());
        smax(d * 0.75, -h - 0.5, 0.15)
    };
    Func(f, p - V3::splat(r * 1.35), p + V3::splat(r * 1.35))
}

/// Pine bark: rounded plates, taller than wide, with deep fissures between them (jittered cells).
struct Plates {
    lo: V3,
    depth: f64,
    sites: Sites,
}

impl Plates {
    const CELL: V3 = v(1.25, 1.25, 2.1);

    fn new(lo: V3, hi: V3, seed: u64, depth: f64) -> Plates {
        let mut rng = Rng::new(seed);
        let [nx, ny, nz] = (hi - lo).zip(Plates::CELL, |a, b| a / b).0.map(|n| n.ceil() as usize + 2);
        let mut pts = Vec::new();
        for (i, j, k) in (0..nx).flat_map(|i| (0..ny).flat_map(move |j| (0..nz).map(move |k| (i, j, k)))) {
            let jitter = V3(std::array::from_fn(|_| rng.uniform(-0.42, 0.42)));
            pts.push(v(i as f64, j as f64, k as f64) - V3::splat(0.5) + jitter);
        }
        Plates { lo, depth, sites: Sites::new(pts, 1.0) }
    }

    fn at(&self, p: V3) -> f64 {
        let [(_, a), (_, b)] = self.sites.nearest::<2>((p - self.lo).zip(Plates::CELL, |a, b| a / b), 4.0);
        self.depth * ((-((b - a) / 0.16).powi(2)).exp() - 0.35 * (1.0 - a / 0.6).clamp(0.0, 1.0))
    }
}

fn pine_ops(cfg: &Cfg, seed: u64, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let plates = Arc::new(Plates::new(v(-8.0, -4.0, -2.0), v(12.0, 12.0, 30.0), seed, cfg.pick(0.3, 0.26)));
    let bark = || {
        let plates = plates.clone();
        move |p: V3| plates.at(p)
    };
    let n = TRUNK.len();
    let thick = |i: usize| interp(i as f64 / (n - 1) as f64, &[0.0, 0.12, 0.4, 0.75, 1.0], &[2.75, 2.05, 1.75, 1.35, 0.8]);
    let rad = (0..n).map(thick).collect::<Vec<_>>();
    ops.push(add(Displace(loft::cord(&TRUNK, &rad), bark(), 0.35), 0.0));
    for (a, ln) in [(-172.0_f64, 5.2_f64), (-128.0, 5.6), (-88.0, 5.0), (-35.0, 3.9), (35.0, 3.0), (95.0, 3.4), (150.0, 4.6)] {
        // roots gripping the bank
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let t = v(-d[1], d[0], 0.0) * rng.uniform(-1.0, 1.0) * 0.9;
        let p = v(5.7, 6.0, 0.0);
        let c = monster::loft::curve3(
            &[
                p + d * 1.0 + v(0.0, 0.0, 2.6),
                p + d * 2.0 + v(0.0, 0.0, 1.0),
                p + d * (1.9 + ln * 0.35) + t * 0.7 + v(0.0, 0.0, 0.45),
                p + d * (1.7 + ln * 0.7) + t + v(0.0, 0.0, 0.2),
                p + d * (1.7 + ln) - t * 0.2 + v(0.0, 0.0, -0.45),
            ],
            11,
        );
        ops.push(add(Displace(loft::cord(&c, &linspace(1.0, 0.42, 11).collect::<Vec<_>>()), bark(), 0.35), 0.35));
    }
    let m = BRANCH.len();
    ops.push(add(
        Displace(
            loft::cord(&BRANCH, &linspace(1.15, 0.5, m).collect::<Vec<_>>()),
            {
                let bark = bark();
                move |p: V3| 0.6 * bark(v(p[0] * 1.3, p[1] * 1.3, p[2]))
            },
            0.3,
        ),
        0.4,
    ));
    // snag, burl
    ops.push(add(
        Displace(loft::cord(&[v(5.5, 6.4, 11.5), v(7.0, 5.6, 12.6), v(8.2, 5.0, 13.4)], &[0.85, 0.66, 0.6]), bark(), 0.35),
        0.3,
    ));
    ops.push(add(Displace(Sphere(v(4.4, 5.6, 7.4), 1.0), bark(), 0.35), 0.5));
    // needle pads
    let tt = TRUNK[TRUNK.len() - 1];
    let pads = vec![
        (BRANCH[BRANCH.len() - 1] + v(-0.4, -0.3, 0.5), 2.3, BRANCH[BRANCH.len() - 1]),
        (v(1.9, 3.6, 25.8), 1.9, BRANCH[6]),
        (tt + v(-0.2, 0.1, 1.1), 2.7, tt),
        (v(7.9, 4.0, 21.6), 1.8, TRUNK[19]),
        (v(3.2, 8.6, 20.0), 2.1, TRUNK[18]),
        (v(7.8, 6.0, 15.9), 1.5, TRUNK[14]),
    ];
    for (c, r, root) in pads.iter().copied() {
        let mid = (root + c) / 2.0 + v(0.0, 0.0, -0.35);
        ops.push(add(cord(cfg, &[root, mid, c], &[0.55, 0.48, 0.42], 0.55), 0.2));
        ops.push(add(Ellipsoid(c + v(0.0, 0.0, 0.1), v(r * 0.8, r * 0.75, 0.55), M3::ID), 0.2));
        let ring = |n: usize, at: f64, turn: f64, z: f64| {
            (0..n).map(move |i| i as f64 * 2.0 * PI / n as f64 + turn).map(move |t| v(at * r * t.cos(), at * r * t.sin(), z))
        };
        let spots = [v(0.0, 0.0, 0.55)].into_iter().chain(ring(4, 0.5, 0.4, 0.35)).chain(ring(8, 0.86, 0.0, -0.05));
        for (i, V3([x, y, z])) in spots.enumerate() {
            ops.push(add(
                tuft(cfg, c + v(x, y, z), v(0.9 * x / r, 0.9 * y / r, 0.7).unit(), 0.95 + 0.1 * rng.uniform(-1.0, 1.0), i as f64),
                0.02,
            ));
        }
    }
    ops
}

fn road_ops(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // straw hat on its rim
    let (p, ax) = (v(-7.7, -4.6, 0.6), v(-0.12, -0.2, 1.0).unit());
    let (u, vv, w) = frame(ax, UP);
    let shape = *cfg;
    let hat = move |at: V3| {
        let cfg = shape;
        let (dx, dy, dz) = (at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [a, b, h] = [u, vv, w].map(|k| k[0] * dx + k[1] * dy + k[2] * dz);
        let (r, th) = (a.hypot(b), b.atan2(a));
        let top = 1.75 * (1.0 - r / 2.85) + 0.25;
        let rel = 0.04 * (th * 11.0).cos().abs() + cfg.pick(0.06, 0.03) * (r * 2.0 * PI / 0.62).cos();
        smax(smax((h - top) * 0.85 - rel, r - 2.75 - 0.03 * (th * 11.0).cos(), 0.12), -h - cfg.pick(0.42, 0.6), 0.1)
    };
    o.push(add(Func(hat, p - V3::splat(3.1), p + V3::splat(3.1)), 0.03));
    o.push(add(Ellipsoid(p + v(0.15, 0.1, -0.5), v(1.9, 1.9, 0.7), M3::ID), 0.05)); // turf under it
    // chin cord
    o.push(add(
        cord(cfg, &[p + u * 2.4 - w * 0.1, v(-6.2, -7.0, 0.35), v(-5.0, -7.9, 0.3), v(-4.4, -7.2, 0.3)], &vec![0.27; 4], 0.5),
        0.06,
    ));
    // snapped staff
    for [a, b] in [[v(3.6, -8.6, 0.35), v(6.6, -6.4, 0.5)], [v(7.1, -5.4, 0.35), v(9.8, -4.6, 0.75)]] {
        o.push(add(cord(cfg, &[a, (a + b) / 2.0, b], &vec![0.42; 3], 0.55), 0.03));
        let d = (b - a).unit();
        let q = if a[0] < 5.0 { b } else { a };
        let d = if a[0] < 5.0 { d } else { -d };
        for j in [-1.0, 1.0] {
            o.push(add(
                Cone(q, q + d * 0.8 + v(-d[1], d[0], 0.3 * j) * 0.25 * j, cfg.pick(0.32, 0.5), cfg.pick(0.22, 0.42)),
                0.03,
            ));
        }
    }
    // lost sandal
    let rr = rot(8.0, 0.0, 35.0);
    let c = v(-3.5, -9.2, 0.35);
    o.push(add(Cuboid(c, v(0.72, 1.4, cfg.pick(0.28, 0.55)), 0.25, rr), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(
            cord(
                cfg,
                &[c + rr * v(0.0, -0.75, 0.25), c + rr * v(s * 0.4, 0.0, 0.5), c + rr * v(s * 0.6, 0.55, 0.25)],
                &vec![0.31; 3],
                0.45,
            ),
            0.03,
        ));
    }
    // well bucket on its side, rope trailing
    let (c, ax) = (v(-6.9, 4.3, 1.75), v(-0.55, -0.8, 0.12).unit());
    let (u, vv, w) = frame(ax, UP);
    let shape = *cfg;
    let bucket = move |p: V3| {
        let cfg = shape;
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, b, h] = [u, vv, w].map(|k| k[0] * dx + k[1] * dy + k[2] * dz);
        let (r, th) = (a.hypot(b), b.atan2(a));
        let rr = 1.65 + 0.11 * h;
        let mut d = r - rr + cfg.pick(0.12, 0.08) * (-((th * 6.0).sin().abs() / 0.16).powi(2)).exp();
        for z in [-1.15, 1.0] {
            d = d.min(smax(r - rr - 0.2, (h - z).abs() - 0.3, 0.1));
        }
        let d = smax(d, h.abs() - 1.9, 0.08);
        smax(d, -smax(r - rr + cfg.pick(0.6, 1.0), -1.2 - h, 0.1), 0.08)
    };
    o.push(add(Func(bucket, c - V3::splat(2.9), c + V3::splat(2.9)), 0.03));
    let e = c + ax * 1.9;
    let _top = e + v(0.0, 0.0, 1.75);
    // bail
    o.push(add(
        cord(
            cfg,
            &[
                c + ax * 1.6 + u * 1.75,
                c + ax * 2.7 + u * 1.2 + v(0.0, 0.0, -0.5),
                c + ax * 2.9 + v(0.0, 0.0, -1.0),
                c + ax * 2.7 - u * 1.2 + v(0.0, 0.0, -0.5),
                c + ax * 1.6 - u * 1.75,
            ],
            &vec![0.33; 5],
            0.55,
        ),
        0.05,
    ));
    let q = c + ax * 2.9 + v(0.0, 0.0, -1.2);
    o.push(add(
        cord(
            cfg,
            &[
                q,
                v(-9.9, 0.9, 0.3),
                v(-10.3, -0.6, 0.3),
                v(-8.9, -0.9, 0.35),
                v(-7.6, 0.2, 0.3),
                v(-6.6, 1.3, 0.3),
                v(-5.2, 0.9, 0.3),
            ],
            &vec![0.36; 7],
            0.55,
        ),
        0.05,
    ));
    // skull in the roots
    let ss = Local { c: v(2.5, 0.5, 0.95), r: rot(-8.0, 14.0, -22.0), s: 0.95 };
    o.push(add(ss.ell(v(0.0, 0.25, 0.35), v(1.15, 1.35, 1.1), M3::ID), 0.0));
    o.push(add(ss.ell(v(0.0, -0.75, -0.5), v(0.72, 0.65, 0.6), M3::ID), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(ss.ell(v(s * 0.7, -0.75, -0.1), v(0.4, 0.45, 0.3), M3::ID), 0.15));
        o.push(sub(ss.ell(v(s * 0.45, -1.2, 0.12), v(0.34, 0.5, 0.34), M3::ID), 0.08));
    }
    o.push(sub(ss.ell(v(0.0, -1.4, -0.33), v(0.17, 0.35, 0.24), M3::ID), 0.05));
    if !cfg.fdm {
        for x in [-0.36, -0.12, 0.12, 0.36] {
            o.push(sub(ss.cuboid(v(x, -1.4, -0.95), v(0.045, 0.25, 0.25), 0.02, M3::ID), 0.03));
        }
    }
    for [a, b] in [[v(4.6, -2.4, 0.35), v(7.3, -1.2, 0.4)]] {
        // thigh bone
        o.push(add(cord(cfg, &[a, (a + b) / 2.0, b], &[0.4, 0.34, 0.4], 0.55), 0.05));
        let t = (b - a).cross(v(0.0, 0.0, 1.0)).unit();
        for (q, k) in [(a, 1.0), (a, -1.0), (b, 1.0), (b, -1.0)] {
            o.push(add(Sphere(q + t * 0.33 * k, 0.45), 0.1));
        }
    }
    for (x, y, a) in [(9.3, 0.3, 20.0), (-2.3, 8.7, 80.0), (0.6, 6.0, 140.0)] {
        // pine cones
        let rr = rot(0.0, 0.0, a);
        let q = v(x, y, 0.5);
        let cone = move |p: V3| {
            let h = (p[0] - q[0]) * rr.0[1][0] + (p[1] - q[1]) * rr.0[1][1];
            let s = (p[0] - q[0]) * rr.0[0][0] + (p[1] - q[1]) * rr.0[0][1];
            let th = (p[2] - q[2]).atan2(s);
            -0.09 * (th * 4.0 + h * 6.0).cos() * (th * 4.0 - h * 6.0).cos()
        };
        o.push(add(Displace(Ellipsoid(q, v(0.68, 0.95, 0.68), rr), cone, 0.1), 0.0));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6619;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let ll = &HEAD;
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 29.6), cfg.vox(0.092));
    f.apply_ops(&pine_ops(cfg, seed, &mut rng));
    f.apply_ops(&road_ops(cfg));
    let mut g = f.like(); // hair
    g.add(scalp(cfg, ll), 0.0);
    g.apply_ops(&rope_ops(cfg, ll, &mut rng));
    g.apply_ops(&loose_ops(cfg, ll, &mut rng));
    let mut w = f.like(); // face
    w.apply_ops(&face_ops(ll));
    w.apply_ops(&feature_ops(cfg, ll));
    w.apply_ops(&brows(cfg, ll));
    let gape = mouth_cut(ll);
    let (lo, hi) = gape.bbox();
    g.map_box(lo, hi, |p, d| d.max(-gape.at(p)));
    merge(&mut w, &g, 0.1);
    drop(g);
    let mut t = f.like();
    t.apply_ops(&traveller_ops(cfg, ll));
    merge(&mut w, &t, 0.06);
    drop(t);
    merge(&mut f, &w, 0.08);
    drop(w);
    f.map(|_, d| d.clamp(-0.8, 0.8));
    f.blur(0.55);
    f.map(|_, d| d - cfg.pick(0.0, 0.12));
    f.floor(-0.5);
    f.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.12 + (rr - r_top) * ((p[2] - 0.4) / 2.0).clamp(0.0, 1.0)), 0.12));
    f.fill_voids();
    let base = textured_base(25.0, Style::Earth, seed, cfg)?;
    let m = base.union(&f.to_solid()?.translate(0.0, 0.0, hh));
    let head_top = ll.p(v(0.0, 0.9, 7.0))[2];
    let m = largest(m);
    figure(m.simplify(cfg.vox(0.006)), &[("head_top", head_top)])
}
