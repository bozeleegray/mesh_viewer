//! Ammit, Large, 50 mm base: the Devourer of the Dead of Egyptian myth, who waits beside the scales of judgment to eat
//! the hearts of the unworthy. Head of a crocodile, maned forequarters of a lion, hindquarters of a hippopotamus.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::fur::{FurRegion, LockFur, fur_pass, paw_ops};
use crate::kits::limbs::limb;
use crate::kits::monster::thunderbird::{feather, grad};
use crate::kits::nile::jar;
use crate::kits::prims::Stretched;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const BAND: f64 = 22.0;
fn seg(u: f64, vv: f64, a: [f64; 2], b: [f64; 2], r: f64) -> f64 {
    let (bx, by) = (b[0] - a[0], b[1] - a[1]);
    let t = (((u - a[0]) * bx + (vv - a[1]) * by) / (bx * bx + by * by + 1e-09)).clamp(0.0, 1.0);
    (u - a[0] - bx * t).hypot(vv - a[1] - by * t) - r
}

fn lines(u: f64, vv: f64, pts: &[[f64; 2]], r: f64) -> f64 {
    pts.windows(2).map(|w| seg(u, vv, w[0], w[1], r)).fold(f64::INFINITY, f64::min)
}

fn ring(u: f64, vv: f64, c: [f64; 2], a: f64, b: f64, r: f64) -> f64 {
    let q = ((u - c[0]) / a).hypot((vv - c[1]) / b);
    (q - 1.0).abs() * a.min(b) - r
}

fn glyph(i: i64, u: f64, vv: f64) -> f64 {
    match i {
        // water
        0 => lines(u, vv, &[[-1.2, 0.3], [-0.8, 0.75], [-0.4, 0.3], [0.0, 0.75], [0.4, 0.3], [0.8, 0.75], [1.2, 0.3]], 0.17).min(
            lines(
                u,
                vv,
                &[[-1.2, -0.7], [-0.8, -0.25], [-0.4, -0.7], [0.0, -0.25], [0.4, -0.7], [0.8, -0.25], [1.2, -0.7]],
                0.17,
            ),
        ),
        // sun
        1 => ring(u, vv, [0.0, 0.0], 0.85, 0.85, 0.16).min(u.hypot(vv) - 0.26),
        // feather of Maat
        2 => ring(u, vv, [0.1, 0.25], 0.45, 0.9, 0.16).min(seg(u, vv, [-0.1, -1.15], [0.1, 0.9], 0.14)),
        // ankh
        3 => ring(u, vv, [0.0, 0.62], 0.4, 0.52, 0.16).min(seg(u, vv, [0.0, 0.1], [0.0, -1.15], 0.18).min(seg(
            u,
            vv,
            [-0.7, -0.1],
            [0.7, -0.1],
            0.18,
        ))),
        // eye of Horus
        4 => ring(u, vv, [0.0, 0.2], 0.95, 0.5, 0.16).min((u.hypot(vv - 0.2) - 0.25).min(
            lines(u, vv, &[[-1.0, 0.95], [0.0, 1.1], [1.1, 0.8]], 0.17).min(lines(u, vv, &[[0.1, -0.3], [0.0, -1.1]], 0.17)),
        )),
        // loaf over a stool
        5 => (u.hypot(vv - 0.35) - 0.62)
            .max(0.35 - vv)
            .min((u.abs() - 0.65).max((vv + 0.6).abs() - 0.42).max(-(u.abs() - 0.3).max((vv + 0.6).abs() - 0.1))),
        // horned viper
        6 => lines(u, vv, &[[1.2, -0.6], [0.7, -0.25], [0.2, -0.6], [-0.3, -0.25], [-0.7, 0.3], [-1.1, 0.35]], 0.17).min(lines(
            u,
            vv,
            &[[-0.75, 0.35], [-0.6, 0.9]],
            0.14,
        )),
        // djed pillar
        7 => seg(u, vv, [0.0, -1.1], [0.0, 1.1], 0.22).min(
            seg(u, vv, [-0.6, 1.0], [0.6, 1.0], 0.14).min(seg(u, vv, [-0.6, 0.5], [0.6, 0.5], 0.14)).min(seg(
                u,
                vv,
                [-0.6, 0.0],
                [0.6, 0.0],
                0.14,
            )),
        ),
        // reed and stroke
        _ => seg(u, vv, [-0.35, -1.0], [-0.35, 0.6], 0.16).min(ring(u, vv, [-0.35, 0.75], 0.28, 0.35, 0.14).min(seg(
            u,
            vv,
            [0.55, -1.0],
            [0.55, 1.0],
            0.18,
        ))),
    }
}

/// Distance to a row of hieroglyphs: s runs along the row.
fn glyph_row(s: f64, vv: f64, pitch: f64, order: &[i64]) -> f64 {
    let k = (s / pitch).floor();
    let u = s - (k + 0.5) * pitch;
    let pick = order[(k as i64).rem_euclid(order.len() as i64) as usize];
    glyph(pick, u, vv)
}

fn floor(hh: f64, r_top: f64, seed: u64) -> impl Prim {
    let (n1, n2, n3) = (Noise2::new(3.0, seed), Noise2::new(0.7, seed + 1), Noise2::new(8.0, seed + 2));
    let mut rng = Rng::new(seed);
    let lift = rng.uniforms(-0.07, 0.07, 24 * 24);
    let mut order: Vec<i64> = (0..41).map(|_| rng.integers(0, 9)).collect();
    let was = order.clone();
    for i in 1..order.len() {
        if was[i] == was[i - 1] {
            order[i] = (was[i] + 4) % 9;
        }
    }
    let a = 9.0_f64.to_radians();
    let n = 40;
    let pitch = 2.0 * PI * BAND / n as f64;
    let func = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let (u, vv) = (x * a.cos() + y * a.sin(), -x * a.sin() + y * a.cos());
        let j = (vv / 6.4).floor();
        let q = u + 3.4 * j.rem_euclid(2.0);
        let i = (q / 6.8).floor();
        let e = (q - i * 6.8).min((i + 1.0) * 6.8 - q).min((vv - j * 6.4).min((j + 1.0) * 6.4 - vv)) + 0.1 * n1.at(x, y);
        let slab = 0.75 + lift[(i as i64).rem_euclid(24) as usize * 24 + (j as i64).rem_euclid(24) as usize]
            - 0.42 * (1.0 - (e - 0.12) / 0.3).clamp(0.0, 1.0)
            - 0.25 * (1.0 - n3.at(x, y).abs() / 0.03).clamp(0.0, 1.0);
        let s = y.atan2(x) * BAND + pitch * n as f64 / 2.0;
        let g = glyph_row(s.clamp(0.0, pitch * n as f64 - 1e-06), BAND - r, pitch, &order[..n])
            .min((r - 20.3).abs().min((r - 23.5).abs()) - 0.14);
        let q = (0.5 - g / 0.42).clamp(0.0, 1.0);
        let ring = 0.95 - 0.42 * q * q * (3.0 - 2.0 * q); // eased walls: steeper ones mesh into ragged lips
        let w = ((r - 19.75) / 0.4).clamp(0.0, 1.0);
        let top = slab * (1.0 - w) + ring * w + 0.035 * n2.at(x, y);
        let top = top * ((r_top - 0.2 - r) / 0.55).clamp(0.0, 1.0);
        ((p[2] - hh - top) * 0.75).max(r - (r_top - 0.2))
    };
    Func(func, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 1.4))
}

/// The heart, drawn as in the hieroglyph: a jar-shaped body with the stumps of the vessels.
fn heart(f: &mut Field, c: V3, rr: M3, s: f64, k: f64) {
    let gg = |q: V3| c + rr * q * s;
    f.add(Ellipsoid(gg(v(0.0, 0.0, 0.1)), v(1.1, 0.85, 0.95) * s, rr), k);
    f.add(Ellipsoid(gg(v(0.1, 0.0, -0.5)), v(0.75, 0.65, 0.95) * s, rr), 0.4 * s);
    f.add(limb(&[gg(v(0.0, 0.0, 0.6)), gg(v(0.0, 0.0, 1.5))], &[0.48 * s, 0.42 * s], 2), 0.15);
    f.sub(Sphere(gg(v(0.0, 0.0, 1.75)), 0.24 * s), 0.04);
    for sx in [-1.0, 1.0] {
        f.add(
            limb(
                &[gg(v(sx * 0.6, 0.0, 0.65)), gg(v(sx * 1.1, 0.0, 0.95)), gg(v(sx * 1.2, 0.0, 1.45))],
                &[0.36 * s, 0.32 * s, 0.32 * s],
                3,
            ),
            0.12,
        );
    }
    f.sub(limb(&[gg(v(0.45, -0.95, 0.75)), gg(v(0.05, -0.95, 0.0)), gg(v(0.3, -0.75, -0.9))], &vec![0.12 * s; 3], 4), 0.1);
}

fn scales(cfg: &Cfg, f: &mut Field, hh: f64, x0: f64, y0: f64) {
    let pp = |x: f64, y: f64, z: f64| v(x0 + x, y0 + y, hh + z);
    for [e, z] in [[3.5, 0.9], [2.7, 1.8], [1.9, 2.7]] {
        f.add(Cuboid(pp(0.0, 0.0, z), v(e, e, 0.62), 0.1, M3::ID), 0.0);
    }
    let n = arange(-1.8, 1.81, 0.9);
    for q in n {
        // torus-and-reed moulding on the top block
        for [dx, dy] in [[q, -1.95], [q, 1.95], [-1.95, q], [1.95, q]] {
            f.add(limb(&[pp(dx, dy, 2.45), pp(dx, dy, 3.2)], &[0.26, 0.26], 1), 0.03);
        }
    }
    f.add(limb(&[pp(0.0, 0.0, 3.0), pp(0.0, 0.0, 11.0), pp(0.0, 0.0, 19.6)], &[0.95, 0.74, 0.7], 4), 0.15);
    // papyrus capital
    f.add(limb(&[pp(0.0, 0.0, 15.2), pp(0.0, 0.0, 16.0), pp(0.0, 0.0, 16.6)], &[0.75, 0.95, 1.25], 3), 0.1);
    for [z, r] in [[4.0, 1.0], [4.8, 0.95], [14.2, 0.78], [14.9, 0.78]] {
        f.add(Ring(pp(0.0, 0.0, z), UP, r - 0.12, 0.3), 0.04);
    }
    // Thoth's baboon, squatting on the top
    f.add(Cuboid(pp(0.0, 0.0, 19.7), v(1.25, 1.25, 0.4), 0.08, M3::ID), 0.0);
    f.add(Ellipsoid(pp(0.0, 0.25, 21.3), v(1.0, 0.95, 1.4), M3::ID), 0.1);
    f.add(Ellipsoid(pp(0.0, 0.05, 22.3), v(1.15, 0.95, 0.85), M3::ID), 0.2); // cape of hair
    f.add(Sphere(pp(0.0, -0.35, 23.1), 0.72), 0.15);
    f.add(limb(&[pp(0.0, -0.7, 23.0), pp(0.0, -1.4, 22.8)], &[0.48, 0.4], 2), 0.12);
    f.add(limb(&[pp(-0.5, -0.92, 23.36), pp(0.5, -0.92, 23.36)], &[0.2, 0.2], 1), 0.06);
    for sx in [-1.0, 1.0] {
        f.add(
            limb(&[pp(sx * 0.7, 0.4, 20.5), pp(sx * 0.85, -0.7, 21.3), pp(sx * 0.7, -0.85, 20.2)], &[0.55, 0.42, 0.4], 3),
            0.08,
        );
        f.add(
            limb(&[pp(sx * 0.95, -0.1, 22.0), pp(sx * 0.95, -0.8, 21.6), pp(sx * 0.6, -1.0, 21.1)], &[0.4, 0.34, 0.34], 3),
            0.06,
        );
    }
    // beam, tipped by the weight of the heart
    let ends = Pair([pp(-4.9, 0.0, 17.0), pp(4.9, 0.0, 18.6)]);
    f.add(limb(&[ends[-1.0], pp(0.0, 0.0, 17.9), ends[1.0]], &[0.5, 0.68, 0.5], 4), 0.1);
    f.add(Sphere(pp(0.0, -0.75, 17.8), 0.5), 0.08);
    let t = cfg.pick(0.36, 0.52);
    for sx in [-1.0, 1.0] {
        let e = ends[sx];
        f.add(Sphere(e, 0.68), 0.05);
        let c = e - v(0.0, 0.0, 8.4);
        f.add(Ellipsoid(c, v(2.25, 2.25, 1.15), M3::ID), 0.0);
        f.sub(Ellipsoid(c + v(0.0, 0.0, 0.75), v(2.0, 2.0, 1.05), M3::ID), 0.05);
        f.sub(Cuboid(c + v(0.0, 0.0, 1.4), v(2.6, 2.6, 1.0), 0.0, M3::ID), 0.0);
        f.add(Ring(c + v(0.0, 0.0, 0.3), UP, 2.1, cfg.pick(0.33, 0.5)), 0.05);
        for a in [90.0_f64, 210.0, 330.0] {
            // beaded cords
            let q = c + v(2.1 * a.to_radians().cos(), 2.1 * a.to_radians().sin(), 0.4);
            f.add(limb(&[e, q], &[t, t], 1), 0.05);
            for w in linspace(0.12, 0.95, 9) {
                f.add(Sphere(e + (q - e) * w, t + 0.13), 0.03);
            }
        }
        if sx < 0.0 {
            heart(f, c + v(0.0, 0.0, 0.75), rot(0.0, 8.0, 10.0), 1.15, 0.05);
        } else {
            f.add(limb(&[c + v(0.0, 0.0, -0.4), c + v(0.0, 0.0, 1.4)], &[0.5, 0.42], 2), 0.1);
            f.add(
                feather(
                    cfg,
                    c + v(0.0, 0.0, 0.3),
                    v(0.05, 0.0, 1.0),
                    v(0.0, -1.0, 0.0),
                    5.8,
                    1.05,
                    cfg.pick(0.34, 0.5),
                    0.7,
                    0.0,
                    0.13,
                    3.0,
                ),
                0.05,
            );
        }
    }
}

/// A drum of a papyrus-bundle column, axis along R's z from c, broken across the top.
fn shaft(c: V3, rrr: M3, r: f64, h: f64, seed: u64, foot: f64, bands: Vec<f64>) -> impl Prim {
    let (n, n2) = (Noise3::new(2.2, seed), Noise3::new(0.6, seed + 1));
    let order = [3, 7, 1, 2, 0, 4, 8, 6, 5];
    let func = move |p: V3| {
        let q = rrr.inv(p - c);
        let (x, y, z) = (q[0], q[1], q[2]);
        let (a, rr) = (y.atan2(x), x.hypot(y));
        let prof = r * (1.0 - 0.05 * (1.0 - z / 3.0).clamp(0.0, 1.0) * foot);
        let lobes = 0.3 * (1.0 - (4.0 * a).cos().abs()).powi(2);
        let mut out = rr - prof + lobes;
        for &z0 in &bands {
            // smooth band cut with hieroglyphs between two cords
            let m = ((1.75 - (z - z0).abs()) / 0.2).clamp(0.0, 1.0);
            let g = glyph_row(
                modulo((a + PI) * r * 1.0001, 2.0 * PI * r),
                z - z0,
                2.0 * PI * r / (2.0 * PI * r / 3.0).round_ties_even(),
                &order,
            );
            out = out * (1.0 - m) + m * (rr - prof - 0.02 + 0.32 * (0.5 - g / 0.24).clamp(0.0, 1.0));
            out = out.min((rr - prof).hypot((z - z0).abs() - 1.85) - 0.3);
        }
        let q = n.at(p);
        let top = z - h - 1.5 * q - 0.16 * x * r * 0.6 - 0.2 * n2.at(p);
        smax(smax(out + 0.05 * n2.at(p), top, 0.12), -z, 0.1) * 0.75
    };
    let w = v(r + 0.5, r + 0.5, h / 2.0 + 2.6);
    let e = V3([0, 1, 2].map(|i| (0..3).map(|k| rrr.0[k][i].abs() * w[k]).sum()));
    let m = c + rrr * v(0.0, 0.0, h / 2.0);
    Func(func, m - e, m + e)
}

/// Crocodile head after `sobek.head`, with the jaws wide open. Local -Y is forward.
fn head(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64) {
    let ll = |qq: V3| c + mm * (qq * s);
    let ee = |q: V3, r: V3| Ellipsoid(ll(q), r * s, mm);
    let gg = mm * rot(27.0, 0.0, 0.0); // the lower jaw, hinged behind the eyes
    let hinge = ll(v(0.0, 0.7, -0.75));
    let jt = |qq: V3| hinge + gg * (qq * s);
    let lim = |pts: &[V3], rs: &[f64], n: usize| {
        limb(&pts.iter().map(|&q| ll(q)).collect::<Vec<_>>(), &rs.iter().map(|r| r * s).collect::<Vec<_>>(), n)
    };
    let flat = |pts: &[V3], rs: &[f64], wide: f64, o: V3, mmm: M3| {
        let tube = limb(&pts.iter().map(|&p| p * s).collect::<Vec<_>>(), &rs.iter().map(|r| r * s).collect::<Vec<_>>(), 6);
        Stretched::new(tube, o, mmm, v(wide, 1.0, 1.0))
    };
    f.add(ee(v(0.0, 0.4, 0.1), v(1.6, 1.8, 1.2)), 0.4);
    f.add(Cuboid(ll(v(0.0, 0.25, 0.85)), v(1.15, 1.35, 0.42) * s, 0.35 * s, mm), 0.35); // flat skull table
    f.add(
        flat(
            &[v(0.0, -0.6, 0.42), v(0.0, -2.2, 0.28), v(0.0, -3.9, 0.16), v(0.0, -5.4, 0.2), v(0.0, -6.1, 0.22)],
            &[0.88, 0.62, 0.5, 0.56, 0.42],
            1.5,
            c,
            mm,
        ),
        0.35,
    );
    f.add(
        flat(
            &[v(0.0, 0.3, 0.0), v(0.0, -1.6, 0.0), v(0.0, -3.6, 0.06), v(0.0, -5.4, 0.16), v(0.0, -6.0, 0.2)],
            &[0.72, 0.52, 0.4, 0.42, 0.34],
            1.55,
            hinge,
            gg,
        ),
        0.2,
    );
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 0.62, -3.2, 0.1), v(0.34, 0.65, 0.4)), 0.25); // bulge that carries the big upper teeth
        f.add(ee(v(sx * 1.05, 0.75, -0.4), v(0.72, 1.2, 0.95)), 0.35); // jaw muscle
        // skin at the corner of the mouth
        f.add(lim(&[v(sx * 1.1, -0.3, -0.15), v(sx * 1.18, -0.75, -0.7), v(sx * 0.98, -0.75, -1.35)], &[0.3, 0.2, 0.26], 4), 0.2);
    }
    // trough of the lower jaw
    f.sub(flat(&[v(0.0, -1.6, 0.62), v(0.0, -3.6, 0.6), v(0.0, -5.5, 0.68)], &[0.3, 0.24, 0.22], 1.7, hinge, gg), 0.12);
    // tongue
    f.add(
        flat(
            &[v(0.0, -0.5, 0.3), v(0.0, -2.2, 0.55), v(0.0, -3.6, 0.62), v(0.0, -4.4, 0.85)],
            &[0.5, 0.36, 0.32, 0.26],
            1.7,
            hinge,
            gg,
        ),
        0.1,
    );
    for y in arange(-5.2, -1.6, 0.6) {
        // ridges of the palate
        f.sub(lim(&[v(-0.45, y, -0.36), v(0.0, y - 0.15, -0.3), v(0.45, y, -0.36)], &vec![0.09; 3], 4), 0.05);
    }
    let tip = cfg.pick(0.17, 0.3);
    for sx in [-1.0, 1.0] {
        // teeth
        for [y, ln] in
            [[-5.75, 0.7], [-5.1, 0.95], [-4.45, 0.6], [-3.8, 0.8], [-3.15, 1.1], [-2.5, 0.75], [-1.9, 0.6], [-1.35, 0.5]]
        {
            if let Some(q) = f.surface_point(ll(v(0.0, y, 0.05)), mm * v(sx, 0.0, -0.45).unit(), 3.0) {
                let tt = |x: f64, yy: f64, z: f64| q + mm * (v(sx * x, yy, z) * s);
                f.add(
                    limb(
                        &[tt(-0.14, 0.0, 0.12), tt(0.06, -0.04, -0.45 * ln), tt(0.0, 0.02, -ln)],
                        &[cfg.r_feature(0.25 * s), cfg.r_feature(0.215 * s), tip],
                        3,
                    ),
                    0.05,
                );
            }
        }
        for [y, ln] in [[-5.6, 0.85], [-4.9, 0.6], [-4.2, 0.95], [-3.5, 0.6], [-2.8, 0.7], [-2.15, 0.5]] {
            if let Some(q) = f.surface_point(jt(v(0.0, y, 0.12)), gg * v(sx, 0.0, 0.35).unit(), 3.0) {
                let tt = |x: f64, yy: f64, z: f64| q + gg * (v(sx * x, yy, z) * s);
                f.add(
                    limb(
                        &[tt(-0.14, 0.0, -0.1), tt(0.07, 0.0, 0.42 * ln), tt(0.02, 0.02, ln)],
                        &[cfg.r_feature(0.24 * s), cfg.r_feature(0.21 * s), tip],
                        3,
                    ),
                    0.05,
                );
            }
        }
        let qqq = rot(0.0, 0.0, sx * 12.0);
        let e = ll(v(sx * 0.98, -0.85, 1.08)); // raised eye: slit pupil in a lidded dome
        f.add(Ellipsoid(e, v(0.52, 0.72, 0.54) * s, mm * qqq), 0.15);
        let o = mm * v(sx * 0.95, -0.5, 0.05).unit();
        f.sub(Ellipsoid(e + o * 0.5 * s, v(0.24, 0.48, 0.32) * s, mm * qqq), 0.05);
        f.add(Ellipsoid(e + o * 0.2 * s, v(0.32, 0.38, 0.27) * s, mm * qqq), 0.02);
        f.sub(
            limb(
                &[-0.17, 0.17].into_iter().map(|z| e + o * 0.53 * s + mm * v(0.0, 0.0, z * s)).collect::<Vec<_>>(),
                &[0.1, 0.1],
                1,
            ),
            0.02,
        );
        // heavy lid
        f.add(
            limb(
                &[v(0.2, -0.75, -0.08), v(0.5, -0.45, 0.17), v(0.6, 0.1, 0.3), v(0.42, 0.6, 0.28)]
                    .into_iter()
                    .map(|V3([a, y, z])| e + mm * v(sx * a, y, z) * s)
                    .collect::<Vec<_>>(),
                &[0.13 * s, 0.17 * s, 0.17 * s, 0.13 * s],
                4,
            ),
            0.06,
        );
        f.add(
            lim(
                &[v(sx * 0.5, -1.55, 0.95), v(sx * 0.95, -1.05, 1.55), v(sx * 1.2, 0.0, 1.38), v(sx * 1.15, 1.2, 1.2)],
                &[0.18, 0.24, 0.2, 0.2],
                4,
            ),
            0.15,
        );
        f.add(ee(v(sx * 0.32, -5.8, 0.68), v(0.3, 0.38, 0.26)), 0.12); // nostril
        f.sub(lim(&[v(sx * 0.42, -5.95, 0.92), v(sx * 0.28, -5.7, 0.95)], &[0.12, 0.1], 2), 0.05);
    }
    let up = mm * v(0.0, 0.0, 1.0);
    for y in arange(-5.0, -1.2, 0.55) {
        // keeled scutes
        for sx in [-1.0, 1.0] {
            if let Some(q) = f.surface_point(ll(v(sx * 0.3, y, 0.2)), up, 2.0 * s) {
                f.add(Ellipsoid(q, v(0.23, 0.29, 0.15) * s, mm), 0.05);
            }
        }
    }
    for y in [-0.4, 0.2, 0.8] {
        for x in [-0.55, 0.0, 0.55] {
            if let Some(q) = f.surface_point(ll(v(x, y, 0.4)), up, 2.0 * s) {
                f.add(Ellipsoid(q, v(0.26, 0.3, 0.16) * s, mm), 0.05);
            }
        }
    }
    for y in arange(-5.2, -0.6, 0.62) {
        // scales along the side of the lower jaw
        for sx in [-1.0, 1.0] {
            if let Some(q) = f.surface_point(jt(v(0.0, y, -0.05)), gg * v(sx, 0.0, -0.35).unit(), 2.0 * s) {
                f.add(Ellipsoid(q, v(0.13, 0.27, 0.2) * s, gg), 0.05);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4141;
    let diam = 50.0;
    let (rrr, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-24.8, -24.8, hh - 0.6), v(24.8, 24.8, hh + 28.5), cfg.vox(0.145));
    f.add(floor(hh, r_top, seed + 1), 0.0);
    // body, also kept in a field of its own as the form that the mane follows
    let g = 0.75;
    let (chest, belly, rump) = (pp(0.0, -4.2, 13.4), pp(0.0, 1.6, 11.6), pp(0.0, 7.6, 12.2));
    let (hc, hm, hs) = (pp(0.5, -10.0, 22.0), rot(4.0, 0.0, 13.0), 1.5);
    let neck = vec![chest + v(0.0, 0.4, 1.4), pp(0.0, -5.6, 17.6), pp(0.1, -7.4, 20.2), hc + v(0.0, 1.2, -0.2)];
    let mut ops = vec![
        add(Ellipsoid(chest, v(4.5, 5.0, 5.0), rot(-18.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(belly, v(5.5, 7.4, 5.5), M3::ID), 2.0),
        add(Ellipsoid(rump, v(6.3, 6.5, 6.1), M3::ID), 2.0),
        add(Ellipsoid(pp(0.0, 3.0, 8.4), v(4.5, 5.4, 3.4), M3::ID), 1.5),
        add(limb(&neck, &[4.2, 3.7, 3.0, 2.5], 6), 1.6),
    ];
    let fore = Pair([
        [pp(-3.5, -4.8, 14.2), pp(-4.4, -4.2, 8.8), pp(-4.3, -6.6, 3.4)],
        [pp(3.5, -5.2, 14.2), pp(4.7, -6.6, 9.4), pp(4.2, -11.2, 6.2)],
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = fore[sx];
        ops.push(add(Ellipsoid(sh + v(0.0, 0.2, -0.6), v(2.0, 3.0, 4.2), rot(-12.0, 0.0, 0.0)), 1.0));
        ops.push(add(limb(&[sh, (sh + el) / 2.0 + v(sx * 0.2, 0.0, 0.0), el], &[2.7, 2.4, 1.8], 6), 0.8));
        ops.push(add(limb(&[el, el + (wr - el) * 0.35 + v(sx * 0.15, 0.0, 0.0), wr], &[1.75, 1.75, 1.25], 6), 0.4));
    }
    let hind = Pair([-1.0, 1.0].map(|sx: f64| [pp(sx * 3.5, 7.4, 10.0), pp(sx * 4.8, 5.2, 6.2), pp(sx * 4.9, 7.0, 2.4)]));
    for sx in [-1.0, 1.0] {
        let [hp, kn, an] = hind[sx];
        ops.push(add(limb(&[hp, kn], &[4.2, 3.0], 3), 1.2));
        ops.push(add(limb(&[kn, (kn + an) / 2.0 + v(0.0, 0.2, 0.0), an], &[2.9, 2.35, 2.1], 6), 0.8));
        ops.push(add(Ellipsoid(pp(sx * 4.9, 6.5, g + 0.9), v(2.35, 2.7, 1.25), M3::ID), 0.5));
    }
    let mut b = Field::new(v(-10.5, -16.0, hh + 0.3), v(10.5, 16.0, hh + 27.0), cfg.vox(0.18));
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    // lion's coat in front, creased hide behind
    let mut regs = vec![LockFur::new(
        cfg,
        vec![(chest + v(0.0, 1.5, 0.0), chest - v(0.0, 2.0, 0.0), 5.6)],
        v(0.0, 0.9, -0.5),
        0.62,
        1.9,
        0.17,
        seed + 20,
    )];
    for (i, [sh, el, wr]) in [fore[-1.0], fore[1.0]].into_iter().enumerate() {
        let i = i as u64;
        regs.push(LockFur::new(cfg, vec![(sh, el, 3.2)], (el - sh).unit(), 0.62, 1.9, 0.18, seed + 22 + i));
        regs.push(LockFur::new(cfg, vec![(el, wr, 2.0)], (wr - el).unit(), 0.55, 1.7, 0.16, seed + 25 + i));
    }
    let hide = FurRegion::new(&[], v(0.0, 0.25, 1.0), 0.95, 1.3, 0.15, seed + 30);
    fur_pass(
        &mut f,
        &regs,
        &hide,
        &arange(-25.0, 26.0, 1.4).map(|y| (pp(-25.0, y, 0.3), pp(25.0, y, 0.3), 1.0)).collect::<Vec<_>>(),
        0.5,
    );
    let crease = |f: &mut Field, pts: &[V3], r: f64, k: f64| {
        let mut rs = vec![r; pts.len()];
        (rs[0], rs[pts.len() - 1]) = (r * 0.5, r * 0.5);
        f.sub(limb(pts, &rs, 6), k)
    };
    let on = |o: V3, d: V3| b.surface_point(o, d, 14.0).unwrap_or(o);
    for sx in [-1.0, 1.0] {
        for [y0, bow] in [[1.0, 0.0], [-0.3, 0.5]] {
            // folds where the thigh meets the belly
            crease(
                &mut f,
                &linspace(0.0, 1.0, 6)
                    .map(|t| on(pp(0.0, y0 + 1.6 * t - bow * (PI * t).sin(), 6.8 + 8.0 * t), v(sx, -0.15, 0.0)))
                    .collect::<Vec<_>>(),
                0.3,
                0.35,
            );
        }
        for [z, rr] in [[3.5, 2.55], [4.4, 2.85]] {
            // rolls above the foot
            crease(
                &mut f,
                &linspace(-PI * 0.95, PI * 0.95, 15)
                    .map(|a| pp(sx * 4.9 + rr * a.cos(), 6.6 + rr * a.sin(), z + 0.1 * (3.0 * a).sin()))
                    .collect::<Vec<_>>(),
                0.24,
                0.3,
            );
        }
        for (k, z) in [9.0, 10.6].into_iter().enumerate() {
            // buttock folds
            crease(
                &mut f,
                &linspace(0.05, 1.2, 6)
                    .map(|a| on(pp(sx * 2.0, 8.0, z), v(sx * a.sin(), a.cos(), -0.1 * k as f64)))
                    .collect::<Vec<_>>(),
                0.26,
                0.35,
            );
        }
        for a in [-52.0_f64, -18.0, 18.0, 52.0] {
            // broad toes and nails
            let d = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            let c = pp(sx * 4.9, 6.2, g + 0.62) + v(d[0] * 1.95, d[1] * 2.35, 0.0);
            f.add(Ellipsoid(c, v(0.78, 0.8, 0.75), rot(0.0, 0.0, a)), 0.2);
            f.add(Ellipsoid(c + d * 0.52 + v(0.0, 0.0, -0.02), v(0.56, 0.42, 0.55), rot(0.0, 0.0, a)), 0.02);
        }
    }
    crease(
        &mut f,
        &linspace(0.0, 1.0, 5)
            .map(|t| on(pp(0.0, 3.0 + 7.0 * t, 11.0), v((3.0 * t).sin() * 0.15, 0.02, -1.0)))
            .collect::<Vec<_>>(),
        0.25,
        0.35,
    );
    // tail
    f.add(
        Stretched::new(
            limb(&[v(0.0, 13.1, 14.6), v(0.0, 14.9, 13.2), v(0.0, 15.7, 10.8), v(0.0, 15.6, 8.9)], &[1.1, 0.85, 0.66, 0.6], 6),
            pp(0.0, 0.0, 0.0),
            M3::ID,
            v(1.25, 1.0, 1.0),
        ),
        0.4,
    );
    for j in 0..9 {
        let a = 2.0 * PI * j as f64 / 9.0;
        let d = v(a.cos(), a.sin() * 0.7, 0.0);
        f.add(
            limb(
                &[
                    pp(0.0, 15.6, 9.6) + d * 0.5,
                    pp(0.0, 15.7, 8.4) + d * 0.85,
                    pp(0.0, 15.6, 7.0 - 0.4 * (j % 2) as f64) + d * 0.6,
                ],
                &[0.42, 0.42, cfg.pick(0.3, 0.48)],
                3,
            ),
            0.06,
        );
    }
    // forepaws; the left one pins a heart
    let morsel = pp(4.2, -13.0, 2.4);
    heart(&mut f, morsel, rot(82.0, 0.0, 24.0), 1.85, 0.05);
    let mut det = Vec::new();
    for (sx, c, fw, up) in [
        (-1.0, pp(-4.3, -7.4, g), v(-0.08, -1.0, 0.0), v(0.0, 0.0, 1.0)),
        (1.0, pp(4.2, -12.3, 3.7), v(0.02, -1.0, -0.3), v(0.0, -0.3, 1.0)),
    ] {
        let (pb, pd) = paw_ops(cfg, c, fw, up, 1.85, true, sx, false, 1.0);
        for o in &pb {
            f.apply(&*o.prim, o.cut, o.k.max(0.35), 0.4);
        }
        det.extend(pd);
    }
    f.apply_ops(&det);
    // headcloth
    let lh = |qq: V3| hc + hm * (qq * hs);
    let mut wo = vec![
        add(Ellipsoid(lh(v(0.0, 1.75, -0.35)), v(2.15, 1.35, 2.05) * hs, hm), 0.0),
        add(
            Stretched::new(
                limb(&[v(0.0, -5.6, 22.0), v(0.0, -4.0, 19.4), v(0.0, -2.6, 16.6)], &[2.1, 1.6, 0.9], 6),
                pp(0.0, 0.0, 0.0),
                M3::ID,
                v(1.6, 1.0, 1.0),
            ),
            0.6,
        ),
    ];
    for sx in [-1.0, 1.0] {
        wo.push(add(
            limb(
                &[
                    lh(v(sx * 1.75, 1.4, 0.0)),
                    lh(v(sx * 2.0, 0.9, -1.8)),
                    pp(sx * 3.1 + 0.2, -9.9, 16.0),
                    pp(sx * 2.7, -10.2, 12.6),
                ],
                &[1.45, 1.35, 1.2, 1.05],
                6,
            ),
            0.5,
        ));
    }
    let mut wf = Field::new(v(-10.5, -16.0, hh + 8.0), v(10.5, 2.0, hh + 28.0), f.h);
    wf.apply_ops(&wo);
    f.apply_ops(&wo);
    let i0: [f64; 3] = std::array::from_fn(|k| ((wf.lo[k] - f.lo[k]) / f.h).round_ties_even());
    let i1: [f64; 3] = std::array::from_fn(|k| (i0[k] + wf.n[k] as f64).min(f.n[k] as f64));
    let per = cfg.pick(1.15, 1.7);
    let (lo, h) = (f.lo, f.h);
    f.map(|p, d| {
        if !(0..3).all(|k| (i0[k]..i1[k]).contains(&((p[k] - lo[k]) / h).round())) {
            return d;
        }
        // only where the cloth is the surface
        let near = if d.abs() < 0.8 { ((d + 0.25 - wf.sample(p)) / 0.2).clamp(0.0, 1.0) } else { 0.0 };
        let t = (p[2] + 0.22 * p[0].abs() - 0.12 * p[1]) / per; // stripes sag to the sides
        let t = t - t.floor();
        let band = (((t - 0.5).abs() - 0.2) / 0.22).clamp(0.0, 1.0);
        d + 0.3 * band * near
    });
    // brow band
    f.add(
        limb(
            &[v(-1.75, 0.55, 0.35), v(-1.35, 0.7, 1.2), v(0.0, 0.75, 1.62), v(1.35, 0.7, 1.2), v(1.75, 0.55, 0.35)]
                .into_iter()
                .map(lh)
                .collect::<Vec<_>>(),
            &[0.42; 5],
            5,
        ),
        0.08,
    );
    // mane: tiers of locks behind and below the headcloth
    let lock = |rng: &mut Rng, f: &mut Field, q: V3, mut d: V3, n: V3, ll: f64, ww: f64| {
        let side = d.cross(n) * rng.uniform(-0.4, 0.4);
        let (mut path, mut c) = (vec![q - n * 0.3], q);
        for [t, up] in [[0.4, 0.42], [0.35, 0.45], [0.25, 0.6]] {
            // follow the form, so that the lock lies on it
            c = c + (d + side * (if t > 0.3 { 1.0 } else { -0.6 })) * ll * t;
            let gr = grad(&b, c, 0.3);
            c = c - gr * b.sample(c).clamp(-1.0, 1.0);
            d = (d - gr * d.dot(gr)).unit();
            path.push(c + gr * up);
        }
        f.add(limb(&path, &[ww * 0.8, ww * 1.1, ww * 0.85, cfg.pick(0.31, 0.48)], 4), 0.06);
    };
    let tiers =
        (0..7).map(|i| (pp(0.0, -0.9 - 0.95 * i as f64, 14.3 + 0.75 * i as f64), 3.9 - 0.12 * i as f64)).collect::<Vec<_>>();
    let axis = v(0.0, -0.72, 0.62).unit();
    let u = v(1.0, 0.0, 0.0);
    let vv = axis.cross(u);
    for (i, (o, ll)) in tiers.iter().copied().enumerate() {
        let n = 40 - 2 * i;
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.15, 0.15)) / n as f64;
            let Some(q) = b.surface_point(o, u * a.cos() + vv * a.sin(), 9.0) else { continue };
            if q[2] < hh + 9.0 || wf.sample(q) < 0.12 {
                continue;
            }
            let nn = grad(&b, q, 0.3);
            let fl = -axis * 0.8 + v(0.0, 0.0, -0.75);
            let fl = fl - nn * fl.dot(nn);
            if fl.len() > 0.15 {
                let (long, wide) = (ll * rng.uniform(0.85, 1.12), rng.uniform(0.46, 0.62));
                lock(&mut rng, &mut f, q, fl.unit(), nn, long, wide);
            }
        }
    }
    for (i, z) in [12.0, 14.0, 16.0].into_iter().enumerate() {
        // beard of the chest between the lappets
        for x in linspace(-1.3, 1.3, 4).map(|tt| tt + 0.3 * (i % 2) as f64).collect::<Vec<_>>() {
            if let Some(q) = b.surface_point(pp(x, -5.0, z), v(0.0, -1.0, 0.0), 9.0) {
                lock(&mut rng, &mut f, q, v(x * 0.1, -0.1, -1.0).unit(), grad(&b, q, 0.3), 3.4, 0.6);
            }
        }
    }
    head(cfg, &mut f, hc, hm, hs);
    // the hall
    scales(cfg, &mut f, hh, -15.2, -6.0);
    for (kind, a) in [("man", -56.0_f64), ("baboon", -38.0), ("jackal", -20.0), ("falcon", -2.0)] {
        let (x, y) = (17.4 * a.to_radians().cos(), 17.4 * a.to_radians().sin());
        f.apply_each(&jar(cfg, hh, x, y, 0.35 * (a + 90.0) - 8.0, kind));
    }
    f.add(
        Stretched::new(
            limb(&[v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.7)], &[3.9, 3.7], 1),
            pp(-12.6, 12.4, 0.5),
            M3::ID,
            v(1.0, 1.0, 0.24),
        ),
        0.05,
    );
    f.add(shaft(pp(-12.6, 12.4, 0.9), M3::ID, 3.1, 9.4, seed + 60, 1.0, vec![4.4]), 0.1);
    f.add(shaft(pp(8.4, 18.0, 3.0), rot(90.0, 0.0, 58.0), 2.6, 6.4, seed + 70, 0.0, vec![2.6]), 0.1);
    for _ in 0..22 {
        // chips from the column
        let (x, y) = (rng.uniform(-19.0, 19.0), rng.uniform(4.0, 19.0));
        if x.hypot(y) < 19.4 && x.abs() > 8.2 {
            let s = rng.uniform(0.45, 1.0);
            f.add(
                Cuboid(pp(x, y, 0.75 + s * 0.35), v(s, s * rng.uniform(0.6, 1.0), s * 0.7), 0.05, {
                    let r = rng.uniforms(-35.0, 35.0, 2);
                    rot(r[0], r[1], rng.uniform(0.0, 180.0))
                }),
                0.04,
            );
        }
    }
    if cfg.fdm {
        // round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.8);
        f.map(|_, d| d - 0.12);
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 0.4 { r_top - 0.2 } else { rrr - 0.1 })));
    f.fill_voids(); // fill the air pockets sealed in between overlapping locks
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = (hc + hm * v(0.0, 0.0, 1.6 * hs))[2] - hh;
    let mut out = bevel_base(diam, cfg);
    for q in f.to_solid()?.decompose() {
        if q.bounding_box().is_some_and(|bb| bb.min()[2] < hh - 0.05) {
            out = out.union(&q);
        }
    }
    figure(out, &[("head_top", head_top)])
}
