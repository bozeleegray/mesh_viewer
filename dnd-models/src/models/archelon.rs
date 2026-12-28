//! Archelon (#1091), Huge, on the 50 mm Large base: a giant sea turtle gliding low over a reef with an ammonite cracking in its
//! beak.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{frame, interp, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::common::top_of;
use crate::kits::dino::Flipper;
use crate::kits::folk::Union;
use crate::kits::monster::num::one_piece;
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{smin, Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Height of the base top.
const H: f64 = 3.6;
static BODY: LazyLock<Local> = LazyLock::new(|| Local { c: on(0.3, 4.0, 14.8), r: rot(-9.0, 11.0, 6.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: on(-0.6, -14.0, 18.6), r: rot(1.0, 4.0, -14.0), s: 1.12 });
const L0: f64 = 13.8;
const W0: f64 = 11.3;
/// A point at height z above the base top.
fn on(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// A point in the frame of the shell, and how far out it lies: 1 at the rim.
fn shell_coords(p: V3) -> (f64, f64, f64, f64) {
    let V3([x, y, z]) = BODY.r.inv(p - BODY.c);
    let w = W0 * (1.0 - 0.24 * (y / L0).clamp(-1.0, 1.1) - 0.1 * (y / L0).clamp(0.0, 1.1).powi(2));
    (x, y, z, ((x / w).powi(2) + (y / L0).powi(2) + 1e-09).sqrt())
}

fn shell(cfg: &Cfg, p: V3) -> f64 {
    let (x, y, z, q) = shell_coords(p);
    let up = z > 0.0;
    let hz = if up { 5.6 } else { 3.1 };
    let d = ((q.powi(2) + (z / hz).powi(2)).sqrt() - 1.0) * (if up { 5.2 } else { 3.0 });
    let ax = x.abs();
    let s = (y + 0.02 * ax.powi(2) * (y + 0.5).signum()) / 2.75;
    let e = (s - s.round_ties_even()).abs() * 2.75; // distance to the nearest rib
    let rib = (1.0 - e / 0.75).clamp(0.0, 1.0).powf(1.5);
    let pan = ((ax - 1.9) / 1.2).clamp(0.0, 1.0) * ((0.86 - q) / 0.1).clamp(0.0, 1.0);
    let sunk = pan * (0.62 * (1.0 - rib) + 0.12 * (5.5 * ax + 2.0 * s).sin() * (1.0 - rib) * cfg.pick(1.0, 0.4));
    let keel = (1.0 - ax / 1.5).clamp(0.0, 1.0).powf(1.2)
        * (0.62 + 0.38 * (2.0 * PI * y / 2.75).cos())
        * ((0.93 - q) / 0.15).clamp(0.0, 1.0);
    let a = (x / W0).atan2(-y / L0);
    let rim = (-((q - 0.95) / 0.07).powi(2)).exp() * (0.5 + 0.2 * (22.0 * a).cos());
    0.85 * (d + (if up { 1.0 } else { 0.0 }) * (z / 0.8).clamp(0.0, 1.0) * (sunk - 0.85 * keel - rim))
}

/// Plastron: two pairs of star-shaped plates showing under the skin of the belly.
fn under(p: V3) -> f64 {
    let (x, y, z, _) = shell_coords(p);
    let mut d: f64 = 1000.0;
    for py in [-3.6, 3.4] {
        let (u, vv) = (x.abs() - 4.0, y - py);
        let (r, a) = (u.hypot(vv), vv.atan2(u));
        d = d.min(r - 3.0 - 0.75 * (9.0 * a).cos());
    }
    if z < -0.6 {
        -0.4 * (-d / 0.5).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn flippers(cfg: &Cfg) -> [Flipper; 4] {
    let b = *BODY;
    [
        Flipper::new(cfg, [b.p(v(7.0, -7.2, 0.0)), on(20.6, -6.4, 5.6)], v(0.1, 1.0, 0.0), v(0.35, 0.1, 1.0), 4.3, 2.0, 4.6),
        Flipper::new(cfg, [b.p(v(-7.0, -7.2, 0.2)), on(-21.0, -5.0, 20.4)], v(0.0, 1.0, 0.0), v(0.35, 0.2, 1.0), 4.3, 2.6, 4.6),
        Flipper::new(cfg, [b.p(v(5.4, 9.4, -0.8)), on(13.4, 16.6, 10.0)], v(-0.7, 1.0, 0.0), v(0.1, -0.2, 1.0), 2.5, 0.8, 1.2),
        Flipper::new(cfg, [b.p(v(-5.4, 9.4, -0.6)), on(-13.2, 15.4, 16.2)], v(0.7, 1.0, 0.0), v(0.0, 0.2, 1.0), 2.5, 0.9, 1.2),
    ]
}

fn turtle(cfg: &Cfg, f: &mut Field) {
    let b = *BODY;
    f.add(Func(|p: V3| shell(cfg, p) + under(p), b.c - V3::splat(15.8), b.c + V3::splat(15.8)), 0.0);
    for sx in [-1.0, 1.0] {
        // shoulders and hips under loose skin
        f.add(b.ell(v(sx * 6.0, -8.0, -0.6), v(3.4, 3.2, 2.3), M3::ID), 1.0);
        f.add(b.ell(v(sx * 4.6, 9.4, -0.9), v(2.7, 2.8, 1.9), M3::ID), 0.9);
    }
    f.add(
        Tube::new(
            &spline(&[b.p(v(0.0, 11.8, -0.4)), b.p(v(0.4, 14.2, -1.0)), b.p(v(1.3, 16.2, -1.2))], 5),
            &linspace(1.7, 0.6, 11).collect::<Vec<_>>(),
            false,
        ),
        0.6,
    );
    for ff in flippers(cfg) {
        f.add(ff, 1.1);
    }
    let neck =
        spline(&[b.p(v(0.0, -7.5, -0.4)), b.p(v(0.0, -11.2, 0.2)), HEAD.p(v(0.0, 2.4, -0.5)), HEAD.p(v(0.0, 0.4, -0.2))], 6);
    f.add(Tube::new(&neck, &linspace(3.7, 2.5, neck.len()).collect::<Vec<_>>(), false), 0.9);
    for (i, r) in [(8, 3.2), (10, 3.05), (12, 2.9), (14, 2.75)] {
        // skin folds of the neck
        let d = (neck[i + 1] - neck[i - 1]).unit();
        f.add(Ring(neck[i], (d + v(0.1, 0.0, 0.12)).unit(), r - 0.12, 0.42), 0.35);
    }
    f.add(Ring(b.p(v(0.0, -10.4, 0.1)), (b.r * v(0.0, 1.0, 0.1)).unit(), 3.9, 0.75), 0.5);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let up = Local { c: ll.p(v(0.0, 0.0, 0.0)), r: ll.r * rot(-9.0, 0.0, 0.0), s: ll.s };
    let lo = Local { c: ll.p(v(0.0, 0.3, -1.0)), r: ll.r * rot(25.0, 0.0, 0.0), s: ll.s };
    f.add(
        Union(
            vec![
                Box::new(up.ell(v(0.0, 0.4, 0.3), v(2.35, 3.0, 2.0), M3::ID)),
                Box::new(up.ell(v(0.0, -2.2, 0.35), v(1.6, 2.6, 1.5), M3::ID)),
                Box::new(up.cone(v(0.0, -3.6, 0.2), v(0.0, -5.0, -0.05), 1.05, 0.72)),
            ],
            0.8,
        ),
        0.5,
    );
    // beak sheath: cutting edge along each side, hook in front
    f.add(
        Tube::new(
            &spline(&[up.p(v(0.0, -4.2, 0.55)), up.p(v(0.0, -5.4, 0.1)), up.p(v(0.0, -5.95, -1.0)), up.p(v(0.0, -5.7, -2.2))], 5),
            &linspace(0.82, cfg.r_feature(0.36), 16).map(|t| t * 1.1).collect::<Vec<_>>(),
            false,
        ),
        0.25,
    );
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &spline(
                    &[
                        up.p(v(sx * 1.75, -0.6, -0.95)),
                        up.p(v(sx * 1.35, -2.8, -1.05)),
                        up.p(v(sx * 0.7, -4.6, -0.95)),
                        up.p(v(0.0, -5.6, -1.1)),
                    ],
                    5,
                ),
                &vec![0.5; 16],
                false,
            ),
            0.2,
        );
    }
    f.add(
        Union(
            vec![
                Box::new(lo.ell(v(0.0, -0.6, -0.5), v(1.85, 2.4, 0.95), M3::ID)),
                Box::new(lo.cone(v(0.0, -2.0, -0.45), v(0.0, -4.0, -0.3), 1.15, 0.75)),
                Box::new(lo.cone(v(0.0, -4.0, -0.3), v(0.0, -4.7, 0.35), 0.72, 0.5)),
            ],
            0.5,
        ),
        0.3,
    );
    f.add(lo.ell(v(0.0, -2.2, 0.35), v(0.75, 1.6, 0.45), M3::ID), 0.15); // tongue
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 1.7, 0.9, -0.7), v(0.9, 1.5, 1.4), M3::ID), 0.5); // jaw muscle
        let c = v(sx * 1.62, -1.75, 0.75);
        let n = (up.r * v(sx * 1.0, -0.35, 0.2)).unit();
        f.sub(up.sphere(c + v(sx * 0.35, -0.1, 0.05), 0.88), 0.25);
        f.add(up.sphere(c, 0.74), 0.03);
        let (u, vv, w) = frame(n, UP);
        for [s, r] in [[1.0, 0.32], [-1.0, 0.27]] {
            // heavy lids
            let q = linspace(-1.5, 1.5, 9)
                .map(|a| up.p(c) + n * (0.5 + 0.2 * a.cos()) + u * 0.95 * a.sin() + vv * s * 0.7 * a.cos())
                .collect::<Vec<_>>();
            f.add(Tube::new(&q, &vec![cfg.pick(r, 0.5); 9], false), 0.12);
        }
        if !cfg.fdm {
            f.sub(Ellipsoid(up.p(c) + n * 0.86, v(0.24, 0.3, 0.2), M3([u, vv, w])), 0.05);
        }
        f.sub(up.sphere(v(sx * 0.4, -4.9, 0.95), 0.24), 0.08); // nostril
    }
    if !cfg.fdm {
        // scales on the crown and cheeks
        let mut rng = Rng::new(6);
        let mut pp = Vec::new();
        for _ in 0..500 {
            let (a, y) = (rng.uniform(-1.9, 1.9), rng.uniform(-2.3, 2.6));
            let p = v(a.sin(), 0.0, a.cos());
            let Some(q) = f.surface_point(up.p(v(0.0, y, 0.1)), up.r * p, 3.5) else { continue };
            if pp.iter().any(|&o| (q - o).len() < 0.92)
                || [-1.0, 1.0].into_iter().map(|s| (q - up.p(v(s * 1.62, -1.75, 0.75))).len()).fold(f64::MAX, f64::min) < 1.35
            {
                continue;
            }
            pp.push(q);
            let nn = (up.r * p).unit();
            let (a, b, c) = frame(nn, UP);
            f.add(Ellipsoid(q - nn * 0.12, v(0.47, 0.47, 0.3), M3([a, b, c])), 0.04);
        }
    }
    ammonite(cfg, f, &ll);
}

/// Ribbed coil gripped edge-on, its rim broken where the hook has gone through, the owner's arms groping out.
fn ammonite(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let c = ll.p(v(0.35, -4.5, -3.3));
    let n = (ll.r * v(0.75, -0.62, 0.12)).unit();
    let u = UP.cross(n).unit();
    let vv = n.cross(u);
    let (turns, rrr) = (2.35, 3.0);
    let tt = linspace(0.0, 2.0 * PI * turns, 80).collect::<Vec<_>>();
    let g = tt.iter().copied().map(|t| ((t - tt[tt.len() - 1]) * 0.16).exp()).collect::<Vec<_>>();
    let a0 = 4.2 - tt[tt.len() - 1];
    let pp = tt
        .iter()
        .copied()
        .zip(g.iter().copied())
        .map(|(t, k)| c + (u * (t + a0).cos() + vv * (t + a0).sin()) * rrr * k)
        .collect::<Vec<_>>();
    let rr = g.iter().map(|g| (1.28 * g).max(0.4)).collect::<Vec<_>>();
    f.add(Tube::new(&pp, &rr, false), 0.05);
    for _ in [-1.0, 1.0] {
        f.add(Ellipsoid(c, v(1.4, 1.4, 0.7), M3([u, vv, n])), 0.2);
    }
    let mut i = 79;
    while i > 26 {
        // ribs across the whorls
        let d = (pp[(i + 1).min(79)] - pp[i - 1]).unit();
        f.add(Ring(pp[i], d.unit(), rr[i] - 0.05, cfg.pick(0.2, 0.3)), 0.07);
        i -= if i > 45 { 3 } else { 4 };
    }
    let (m, d) = (pp[pp.len() - 1], (pp[pp.len() - 1] - pp[pp.len() - 3]).unit());
    f.sub(Sphere(m + d * 0.75, 0.95), 0.1);
    f.add(Sphere(m + d * 0.2, 0.9), 0.1);
    let o = (m - c).unit();
    for j in 0..cfg.choose(6, 4) {
        // arms
        let a = 2.0 * PI * j as f64 / cfg.pick(6.0, 4.0) + 0.4;
        let s = n * a.cos() + o * a.sin();
        let q = vec![m + d * 0.4 + s * 0.45, m + d * 1.7 + s * 0.85, m + d * 2.7 + s * 1.7, m + d * 2.9 + s * 2.6 + UP * 0.5];
        f.add(
            Tube::new(&spline(&q, 5), &linspace(cfg.pick(0.44, 0.58), cfg.pick(0.32, 0.5), 16).collect::<Vec<_>>(), false),
            0.12,
        );
    }
}

/// Leathery wrinkles on everything but the shell, and old bites out of its rim.
fn skin(cfg: &Cfg, f: &mut Field) {
    if cfg.fdm {
        return;
    }
    let (n1, n2) = (Noise3::new(1.1, 5), Noise3::new(0.55, 9));
    f.map(|p, d| {
        if d.abs() >= 0.7 || p[2] <= H + 5.0 {
            return d;
        }
        let (_, _, _, q) = shell_coords(p);
        let w = ((q - 1.0) / 0.12).clamp(0.0, 1.0) * (((p - HEAD.p(v(0.0, -4.0, -2.0))).len() - 5.0) / 2.0).clamp(0.0, 1.0);
        let crease = (1.0 - n1.at(p).abs() * 3.2).clamp(0.0, 1.0).powi(2);
        let fine = n2.at(p);
        d + w * (0.16 * crease + 0.05 * fine) + (1.0 - ((q - 1.0) / 0.1).clamp(0.0, 1.0)) * 0.045 * fine
    });
}

fn barnacle(f: &mut Field, q: V3, n: V3, r: f64) {
    f.add(Cone(q - n * 0.2, q + n * r * 0.85, r, r * 0.62), 0.08);
    f.sub(Sphere(q + n * r * 1.5, r * 0.55), 0.05);
}

fn dress_shell(f: &mut Field) {
    let b = *BODY;
    for (x, y, r) in [
        (5.6, 3.6, 1.15),
        (4.0, 5.2, 0.9),
        (6.2, 5.6, 0.8),
        (5.3, 1.7, 0.75),
        (-6.4, -4.6, 1.0),
        (-5.0, -5.9, 0.8),
        (-7.2, -2.7, 0.75),
        (2.9, 7.6, 0.75),
    ] {
        if let Some(q) = f.surface_point(b.p(v(x, y, 0.0)), b.r * v(x * 0.02, 0.0, 1.0), 8.0) {
            barnacle(f, q, (b.r * v(x * 0.09, y * 0.04, 1.0)).unit(), r);
        }
    }
    // bite of a mosasaur: a row of tooth scores over the right side
    for i in 0..4 {
        let pp = linspace(-1.5 + 0.2 * i as f64, 2.0 - 0.2 * i as f64, 6)
            .map(|t| f.surface_point(b.p(v(-2.8 - 1.4 * i as f64, 4.4 + 0.2 * i as f64 + t, 0.0)), b.r * UP, 8.0))
            .collect::<Vec<_>>();
        let pp = pp.into_iter().flatten().collect::<Vec<_>>();
        f.sub(
            Tube::new(
                &pp,
                &linspace(0.0, 1.0, pp.len()).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.1, 0.36, 0.1])).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
}

fn coral_branch(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ln: f64, r: f64, depth: usize, rng: &mut Rng) {
    let e = p + d * ln;
    f.add(Cone(p, e, r, r * 0.86), 0.25);
    if depth == 0 {
        f.add(Sphere(e, r * 1.05), 0.1);
        return;
    }
    let s = d.cross(rng.normal3(0.0, 1.0)).unit();
    for q in [-1.0, 1.0] {
        coral_branch(
            cfg,
            f,
            e,
            (d + s * q * 0.62 + UP * 0.25).unit(),
            ln * 0.8,
            (r * 0.84).max(cfg.pick(0.45, 0.58)),
            depth - 1,
            rng,
        );
    }
}

/// Brain coral: a dome covered with winding valleys.
fn brain(cfg: &Cfg, f: &mut Field, c: V3, r: f64, seed: u64, squash: f64) {
    let n = Noise3::new(1.7, seed);
    let g = cfg.pick(0.3, 0.2);
    f.add(
        Displace(
            Ellipsoid(c, v(r, r, r * squash), M3::ID),
            |p: V3| g * (1.0 - (7.5 * n.at(p)).sin().abs() * 1.6).clamp(0.0, 1.0),
            0.35,
        ),
        0.3,
    );
}

fn reef(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(6.0, 3), Noise2::new(2.2, 4), Noise3::new(2.0, 8));
    let k3 = Noise3::new(0.8, 2);
    let sand = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let top = 0.55 + 0.35 * n1.at(x, y) + 0.13 * (2.6 * (y + 0.5 * x) + 2.2 * n2.at(x, y)).sin();
        let top = top - 0.8 * ((r - r_top + 1.4) / 1.3).clamp(0.0, 1.0).powi(2);
        (0.75 * (p[2] - H - top)).max(r - r_top - 1.0)
    };
    f.add(Func(sand, on(-r_top - 1.0, -r_top - 1.0, -0.7), on(r_top + 1.0, r_top + 1.0, 1.8)), 0.0);
    let rock = move |p: V3| {
        let mut d: f64 = 1000.0;
        for [c, r] in [
            [v(0.5, 6.0, 0.6), v(8.6, 7.2, 4.6)],
            [v(1.6, 5.2, 5.0), v(5.0, 4.6, 5.2)],
            [v(0.4, 4.6, 9.0), v(3.7, 3.6, 4.0)],
            [v(-5.6, 9.2, 1.5), v(4.2, 3.6, 3.4)],
            [v(7.2, 1.4, 0.8), v(3.8, 3.2, 2.6)],
        ] {
            d = smin(d, Ellipsoid(on(c[0], c[1], c[2]), r, M3::ID).at(p), 0.8);
        }
        let ledge = 0.35 * (modulo((p[2] - H + 0.8 * n3.at(p)) / 1.9, 1.0) - 0.5).abs();
        0.8 * (d + 0.75 * n3.at(p) + 0.18 * k3.at(p) + ledge)
    };
    f.add(Func(rock, on(-11.0, -4.0, -0.7), on(12.0, 14.0, 13.5)), 0.4);
    // coral head that takes the tip of the left flipper
    brain(cfg, f, on(18.0, -5.4, 1.2), 3.9, 5, 0.95);
    brain(cfg, f, on(14.2, -8.6, 0.6), 2.4, 6, 0.8);
    brain(cfg, f, on(-9.0, 1.4, 0.8), 2.9, 7, 0.8);
    let mut rng = Rng::new(12);
    for (p, d, ln, r, n) in [
        (on(-14.5, 8.0, 0.2), v(-0.1, 0.0, 1.0), 3.0, 1.0, 3),
        (on(10.5, 13.5, 0.2), v(0.15, 0.1, 1.0), 2.4, 0.9, 2),
        (on(-15.6, -8.0, 0.2), v(-0.1, -0.1, 1.0), 2.2, 0.85, 2),
    ] {
        coral_branch(cfg, f, p, d.unit(), ln, f64::max(r, cfg.pick(0.6, 0.8)), n, &mut rng);
    }
    // tube sponges
    for [x, y, h, r, lx] in [
        [6.0, -4.6, 4.6, 1.15, 0.2],
        [8.0, -5.6, 3.2, 1.0, 0.5],
        [4.6, -6.4, 2.6, 0.9, -0.3],
        [-3.0, 15.6, 3.6, 1.1, -0.1],
        [-0.8, 17.0, 2.5, 0.95, 0.2],
    ] {
        let (a, e) = (on(x, y, 0.0), on(x + lx, y, h));
        f.add(Tube::new(&[a, (a + e) / 2.0, e], &[r * 0.85, r * 0.95, r * 1.1], false), 0.35);
        let o = 1.1 * r - cfg.pick(0.68, 1.0); // the wall stays printable
        if o > 0.2 {
            f.sub(Cone(e + UP * r * 1.2, e + UP * (r - 0.5), o, o), 0.08);
        }
        if !cfg.fdm {
            for i in 0..4 {
                f.add(Ring(a + (e - a) * (0.25 + 0.2 * i as f64), (e - a).unit(), r * 0.88, 0.22), 0.15);
            }
        }
    }
    // kelp behind, swept by the wash of the stroke
    let w = cfg.pick(0.42, 0.6);
    for [x, y, h, s] in [[-18.0, 8.6, 12.5, 1.0], [-17.0, 11.6, 9.0, -1.0], [17.6, 9.0, 11.0, 1.0], [18.6, 5.8, 7.5, -1.0]] {
        let pp = spline(
            &[
                on(x, y, 0.0),
                on(x + 0.5 * s, y, h * 0.3),
                on(x * 0.96 - 0.6 * s, y + 0.8, h * 0.65),
                on(x * 0.94 + 0.8 * s, y + 1.9, h),
            ],
            7,
        );
        let o = v(y, -x, 0.0).unit();
        let u = linspace(0.0, 1.0, pp.len()).collect::<Vec<_>>();
        for e in [-0.8, 0.0, 0.8] {
            let sway = |t: f64| e * (PI * (t * 0.85 + 0.1).clamp(0.0, 1.0)).sin() * (1.0 + 0.3 * (14.0 * t).sin());
            let q = pp.iter().zip(&u).map(|(&p, &t)| p + o * sway(t)).collect::<Vec<_>>();
            f.add(Tube::new(&q, &vec![if e != 0.0 { w } else { w * 1.2 }; pp.len()], false), 0.22);
        }
    }
    // what is left of earlier meals: a cracked ammonite and a scallop
    let c = on(3.4, -16.4, 1.0);
    let ttt = linspace(0.0, 4.4 * PI, 60).collect::<Vec<_>>();
    let g = ttt.iter().copied().map(|t| ((t - ttt[ttt.len() - 1]) * 0.15).exp()).collect::<Vec<_>>();
    let pp = ttt
        .iter()
        .copied()
        .zip(g.iter().copied())
        .map(|(t, k)| c + v(t.cos(), t.sin(), 0.12 * t.cos()) * 2.7 * k)
        .collect::<Vec<_>>();
    let r = g.iter().map(|g| (1.1 * g).max(0.4)).collect::<Vec<_>>();
    f.add(Tube::new(&pp, &r, false), 0.06);
    for i in (20..60).step_by(3) {
        f.add(Ring(pp[i], (pp[(i + 1).min(59)] - pp[i - 1]).unit(), r[i] - 0.05, cfg.pick(0.2, 0.3)), 0.07);
    }
    f.sub(Sphere(pp[pp.len() - 1], 0.75), 0.1);
    f.sub(Union(vec![Box::new(Sphere(c + v(-2.6, 1.2, 1.1), 1.0)), Box::new(Sphere(c + v(-3.3, 0.2, 1.0), 0.8))], 0.1), 0.05);
    for (x, y, a) in [(-6.6, -14.2, 0.4), (10.2, -14.6, 2.0)] {
        let q = on(x, y, 0.65);
        f.add(Ellipsoid(q, v(1.7, 1.7, 1.0), M3::ID), 0.1);
        for t in linspace(-1.0, 1.0, cfg.choose(7, 5)) {
            let o = v(f64::cos(a + t), f64::sin(a + t), 0.0);
            f.add(
                Tube::new(
                    &[q - v(f64::cos(a), f64::sin(a), 0.0) * 1.3 + UP * 0.6, q + o * 0.7 + UP * 0.85, q + o * 1.9 + UP * 0.05],
                    &vec![cfg.pick(0.32, 0.42); 3],
                    false,
                ),
                0.08,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (rr, _, r_top) = base_dims(50.0);
    let mut f = Field::new(on(-rr, -rr, -0.7), on(rr, rr, 26.5), cfg.vox(0.165));
    turtle(cfg, &mut f);
    head(cfg, &mut f);
    skin(cfg, &mut f);
    dress_shell(&mut f);
    let top = top_of(&f) - H;
    reef(cfg, &mut f, r_top);
    f.map(|p, d| d.max(H - 0.6 - p[2]).max(p[0].hypot(p[1]) - if p[2] < H + 1.0 { r_top - 0.1 } else { rr - 0.1 }));
    f.fill_voids();
    figure(one_piece(bevel_base(50.0, cfg).union(&f.to_solid()?))?, &[("top", top)])
}
