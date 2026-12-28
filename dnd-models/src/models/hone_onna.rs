//! Hone-onna, Medium, 25 mm base: the bone woman of Japanese folklore (the Botan Doro peony-lantern tale), the ghost
//! of a woman who returns each night to her lover, who sees a beautiful woman; anyone else sees only a skeleton in a fine
//! kimono.
use crate::bases::{Style, base_dims, heightfield};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::boned;
use crate::kits::common::arange;
use crate::kits::limbs::limb;
use crate::kits::monster::num::arclen;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const PLINTH: f64 = 2.3;
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.15, 0.1, 17.9), r: rot(9.0, 5.0, 8.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.25, -1.0, 23.3), r: rot(8.0, -9.0, -10.0), s: 1.0 });
const HAND_R: V3 = v(-4.9, -3.7, 18.7);
static POLE: LazyLock<V3> = LazyLock::new(|| v(-0.42, -0.55, 0.62).unit());
const HAND_L: V3 = v(5.6, -5.3, 16.4);
const RIB: V3 = v(2.05, 1.5, 2.6);
const CLOTH: V3 = v(2.55, 2.0, 3.1);
static CUT_N: LazyLock<V3> = LazyLock::new(|| v(0.7, -0.3, 0.62).unit());
const CUT_O: f64 = 0.1;
const SLIT: f64 = -0.3;
/// Peony: rings of cupped petals round a heart, facing n. full=False is low relief on cloth.
fn peony(cfg: &Cfg, f: &mut Field, c: V3, n: V3, r: f64, full: bool) {
    let n = n.unit();
    let u = n.cross(v(0.21, 0.35, 0.9)).unit();
    let vv = n.cross(u);
    let c = c;
    let t = if full { cfg.pick(0.31, 0.48) } else { cfg.pick(0.3, 0.46) };
    let rings =
        if full { &[(7, 0.68, 0.42, 0.05, 25.0_f64), (5, 0.36, 0.36, 0.3, 52.0)][..] } else { &[(6, 0.62, 0.4, 0.0, 8.0)] };
    if full {
        f.add(Ellipsoid(c, v(r * 0.75, r * 0.75, r * 0.4), M3([u, vv, n])), 0.05);
    }
    for (j, &(m, d, w, z, tilt)) in rings.iter().enumerate() {
        for i in 0..m {
            let a = 2.0 * PI * (i as f64 + 0.5 * j as f64) / m as f64;
            let (o, s) = (u * a.cos() + vv * a.sin(), vv * a.cos() - u * a.sin());
            let q = tilt.to_radians();
            let (d1, n1) = (o * q.cos() + n * q.sin(), n * q.cos() - o * q.sin());
            f.add(Ellipsoid(c + o * r * d + n * r * z, v(r * 0.44, (r * w).max(t), t), M3([d1, s, n1])), 0.02);
        }
    }
    f.add(Sphere(c + n * (if full { r * 0.42 } else { 0.08 }), (r * 0.27).max(cfg.pick(0.27, 0.4))), 0.03);
}

fn body(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    boned::ribs(cfg, f, &tt, RIB, cfg.choose(6, 4), -0.75, 0.8, 0.8);
    // spine up to the skull
    let pp = vec![
        tt.p(v(0.0, 1.35, -2.6)),
        tt.p(v(0.0, 1.5, 0.0)),
        tt.p(v(0.0, 1.05, 2.2)),
        tt.p(v(0.0, 0.2, 3.3)),
        HEAD.p(v(0.0, 0.7, -0.9)),
    ];
    let qq = spline(&pp, 40);
    f.add(limb(&pp, &vec![cfg.pick(0.5, 0.6); 5], 6), 0.06);
    let s = arclen(&qq);
    for q in arange(0.4, s[s.len() - 1] - 0.3, 0.8).collect::<Vec<_>>() {
        let i = s.partition_point(|&x| x < q);
        let t = (qq[(i + 1).min(qq.len() - 1)] - qq[i.max(1) - 1]).unit();
        f.add(
            Ellipsoid(
                qq[i],
                v(0.68, 0.62, 0.3),
                M3([v(0.0, 1.0, 0.01).cross(t).unit(), t.cross(v(0.0, 1.0, 0.01).cross(t).unit()), t]),
            ),
            0.06,
        );
        if q < s[s.len() - 1] * 0.62 && !cfg.fdm {
            f.add(Cone(qq[i], qq[i] + tt.r * v(0.0, 0.75, -0.3), 0.36, 0.3), 0.05);
        }
    }
    for s in [-1.0, 1.0] {
        // collarbones, shoulder blade, shoulder
        f.add(
            limb(
                &[
                    tt.p(v(s * 0.3, -1.15, 1.95)),
                    tt.p(v(s * 1.2, -1.2, 2.35)),
                    tt.p(v(s * 2.0, -0.55, 2.3)),
                    tt.p(v(s * 2.65, -0.1, 2.35)),
                ],
                &[cfg.pick(0.38, 0.5), cfg.pick(0.32, 0.48), cfg.pick(0.32, 0.48), cfg.pick(0.4, 0.5)],
                5,
            ),
            0.05,
        );
        f.add(tt.ell(v(s * 1.35, 1.35, 1.0), v(0.85, 0.34, 1.3), rot(-8.0, s * 14.0, -s * 24.0)), 0.06);
        f.add(
            limb(
                &[tt.p(v(s * 0.75, 1.75, 1.35)), tt.p(v(s * 1.6, 1.45, 1.9)), tt.p(v(s * 2.6, 0.35, 2.4))],
                &[cfg.pick(0.3, 0.44), cfg.pick(0.32, 0.46), cfg.pick(0.42, 0.5)],
                5,
            ),
            0.05,
        );
        f.add(tt.sphere(v(s * 2.65, 0.05, 2.05), 0.62), 0.08);
    }
}

/// Half widths of the skirt at azimuth a (0 = front, positive toward its left).
fn skirt_r(a: f64, z: f64) -> f64 {
    let zs = [PLINTH - 1.0, PLINTH + 0.6, 4.5, 7.5, 10.5, 12.6, 14.6, 16.0];
    let rx = interp(z, &zs, &[5.0, 4.5, 3.75, 3.05, 2.85, 2.8, 2.2, 2.3]);
    let ry = interp(z, &zs, &[4.6, 4.1, 3.4, 2.75, 2.4, 2.25, 1.8, 1.85]);
    1.0 / ((a.sin() / rx).powi(2) + (a.cos() / ry).powi(2)).sqrt()
}

fn skirt_c(z: f64) -> [f64; 2] {
    let t = ((z - PLINTH) / 11.0).clamp(0.0, 1.0);
    [0.0 + 0.35 * (PI * t).sin(), 1.25 - 0.4 * t - 0.55 * (PI * t).sin()]
}

/// Relief of the skirt: deep folds that fall from the hips and drift round toward the forward knee.
fn skirt_folds(cfg: &Cfg, a: f64, z: f64) -> f64 {
    let g = ((13.6 - z) / 9.0).clamp(0.0, 1.0);
    let aw = a
        + 0.16 * (2.0 * a + 0.6).sin()
        + 0.12 * (5.0 * a).sin()
        + 0.12 * (0.45 * z + 2.0 * a).sin()
        + 0.05 * (z - 8.0) * a.sin();
    let main = ((6.5 * aw + 0.5).sin().powi(2) + 0.03).sqrt() - 0.62;
    let fine = (19.0 * aw + 1.6 * (0.6 * z).sin()).sin();
    let hem = cfg.pick(0.2, 0.0) * (-((z - PLINTH - 0.75) / 0.42).powi(2)).exp();
    cfg.pick(1.0, 0.7) * g.powf(0.7) * 1.3 * main + cfg.pick(0.09, 0.0) * fine * g.powf(0.5) + hem
}

fn slit(z: f64) -> [f64; 2] {
    [SLIT + 0.018 * (z - PLINTH), 0.8 * ((9.6 - z) / 7.0).clamp(0.0, 1.0).powf(1.25)]
}

fn skirt(cfg: &Cfg, f: &mut Field) {
    let fn_ = move |p: V3| {
        let [cx, cy] = skirt_c(p[2]);
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (r, a) = ((x * x + y * y).sqrt(), x.atan2(-y));
        let w = (-(r / 1.6).powi(4)).exp(); // keep the axis clean
        smax((r - skirt_r(a, p[2]) - skirt_folds(cfg, a, p[2]) * (1.0 - w)) * 0.65, p[2] - 15.6, 0.2)
    };
    f.add(Func(fn_, v(-6.6, -5.5, 0.6), v(6.8, 7.6, 15.8)), 0.1);
    // the skirt falls open over the forward leg
    let gap = move |p: V3| {
        let [cx, cy] = skirt_c(p[2]);
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (r, a) = ((x * x + y * y).sqrt(), x.atan2(-y));
        let [a0, w] = slit(p[2]);
        smax(smax(((a - a0).abs() - w) * r.max(0.6) * 0.8, 0.9 - r, 0.3), (p[2] - 9.5).max(PLINTH + 0.1 - p[2]), 0.2)
    };
    f.sub(Func(gap, v(-6.6, -5.5, PLINTH), v(5.0, 2.0, 9.6)), 0.25);
    for s in [-1.0, 1.0] {
        // turned edges of the opening
        let mut pp = Vec::new();
        for z in linspace(9.6, PLINTH + 0.45, 7) {
            let [a0, w] = slit(z);
            let a = a0 + s * (w + 0.06);
            let [cx, cy] = skirt_c(z);
            let r = (skirt_r(a, z) + skirt_folds(cfg, a, z) * 0.6 - 0.15).max(1.5);
            pp.push(v(cx + r * a.sin(), cy - r * a.cos(), z));
        }
        f.add(limb(&pp, &[vec![cfg.pick(0.4, 0.55)], vec![cfg.pick(0.42, 0.56); 6]].concat(), 5), 0.3);
    }
}

/// The hem trails behind her, over the edge of the platform and onto the ground.
fn train(cfg: &Cfg, f: &mut Field) {
    let fn_ = |u: f64, vv: f64| {
        let b = 2.0 * vv - 1.0;
        let w = 3.3 + 1.9 * u;
        let ll = 7.6 * u;
        let z = interp(ll, &[0.0, 1.2, 2.6, 3.6, 4.6, 7.6], &[5.4, 3.5, 2.75, 2.35, 1.0, 0.65]);
        let x = -0.4 - 1.5 * u + b * w;
        let y = 3.2 + ll * (1.0 - 0.13 * b * b);
        v(x, y, z + 0.42 * (8.2 * b + 1.4 * u + 0.4).sin() * (0.35 + 0.65 * u) + 0.1 * (3.0 * ll).sin())
    };
    f.add(Cloth::new(fn_, cfg.pick(0.46, 0.6), 11.0), 0.3);
    let pp = linspace(0.0, 1.0, 14).map(|vv| fn_(1.0, vv)).collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.58, 0.68); 14], 4), 0.1); // padded hem
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (kn, an, yaw) in [
        (v(-1.35_f64, -0.9_f64, 8.6_f64), v(-1.75_f64, -2.0_f64, 4.35_f64), -12.0_f64),
        (v(0.7, 0.2, 8.6), v(0.55, -0.4, 4.3), 8.0),
    ] {
        let d = (an - kn).cross(v(0.0, 1.0, 0.0)).unit();
        boned::bone(cfg, f, kn, an, 0.42, 0.04, 1.35);
        if !cfg.fdm {
            boned::bone(cfg, f, kn + d * 0.62 - v(0.0, 0.0, 0.5), an + d * 0.42, 0.3, 0.04, 1.35);
        }
        let r = yaw.to_radians();
        let ff = Local { c: v(an[0] + 0.55 * r.sin(), an[1] - 0.55 * r.cos(), PLINTH - 0.05), r: rot(0.0, 0.0, yaw), s: 1.0 };
        f.add(ff.cuboid(v(0.0, 0.0, 1.12), v(0.88, 1.75, cfg.pick(0.34, 0.5)), 0.15, M3::ID), 0.0);
        for y in [-0.8, 0.8] {
            f.add(ff.cuboid(v(0.0, y, 0.45), v(0.82, cfg.pick(0.34, 0.5), 0.75), 0.08, M3::ID), 0.05);
        }
        f.add(limb(&[an, ff.p(v(0.0, 0.75, 1.7))], &[0.55, 0.5], 6), 0.1); // heel
        let m = cfg.choose(4, 3);
        for i in 0..m {
            let q = (i as f64 / (m as f64 - 1.0) - 0.5) * 2.0;
            f.add(
                limb(
                    &[
                        an + v(0.0, -0.1, -0.1),
                        ff.p(v(q * 0.42, -0.5, 1.95)),
                        ff.p(v(q * 0.62, -1.25, 1.65)),
                        ff.p(v(q * 0.66, -1.85, 1.5)),
                    ],
                    &[0.36, cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42), cfg.pick(0.29, 0.42)],
                    4,
                ),
                0.03,
            );
        }
    }
}

/// Upper kimono, slipped off the left shoulder, with its doubled collar along the edge.
fn bodice(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    let noise = Noise3::new(1.3, 5);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = tt.inv(p);
        let e = ((x / CLOTH[0]).powi(2) + (y / CLOTH[1]).powi(2) + (z / CLOTH[2]).powi(2)).sqrt();
        let g = (e - 1.0) * 1.9;
        let fold = (2.1 * (x * 0.55 + z * 0.9) + 0.5 * noise.at(p)).sin().abs();
        let g = g + cfg.pick(0.24, 0.1) * (fold.sqrt() - 0.6) * ((e - 0.7) * 5.0).clamp(0.0, 1.0);
        smax(g, x * CUT_N[0] + y * CUT_N[1] + z * CUT_N[2] - CUT_O, 0.1) * 0.85
    };
    f.add(Func(fn_, tt.c - V3::splat(3.7), tt.c + V3::splat(3.7)), 0.08);
    for (_, V3([sc, o, r])) in
        [v(1.0, CUT_O - 0.1, cfg.pick(0.46, 0.55)), v(0.9, CUT_O + 0.4, cfg.pick(0.34, 0.5))].into_iter().enumerate()
    {
        let diam = CLOTH * sc;
        let m = diam.zip(*CUT_N, |a, b| a * b);
        let h = o / m.len();
        let m = m.unit();
        let u = m.cross(v(0.0, 1.0, 0.0)).unit();
        let vv = m.cross(u);
        let pp = linspace(0.0, 2.0 * PI, 25)
            .map(|t| tt.p(diam.zip(m * h + (u * t.cos() + vv * t.sin()) * (1.0 - h * h).sqrt(), |a, b| a * b)))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &vec![r; 25], 3), 0.05);
    }
}

fn obi(cfg: &Cfg, f: &mut Field) {
    let (c, rr) = (v(0.18, 0.72, 14.75), rot(5.0, 3.0, 6.0));
    let ll = Local { c: c, r: rr, s: 1.0 };
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = (rr.inv(q)).0;
        let e = ((x / 2.6).powi(2) + (y / 2.2).powi(2)).sqrt();
        let band = cfg.pick(0.1, 0.0) * (2.0 * PI * z / 0.75 + 0.6 * (3.0 * x.atan2(y)).sin()).sin();
        smax((e - 1.0) * 2.2 - band, z.abs() - 1.35, 0.25) * 0.85
    };
    f.add(Func(fn_, c - V3::splat(3.1), c + V3::splat(3.1)), 0.06);
    let ring = linspace(0.0, 2.0 * PI, 33).map(|a| ll.p(v(2.68 * a.sin(), -2.28 * a.cos(), 0.12 * a.sin()))).collect::<Vec<_>>();
    f.add(limb(&ring, &vec![cfg.pick(0.33, 0.45); 33], 2), 0.04); // cord
    f.add(ll.ell(v(0.25, -2.42, 0.0), v(0.55, 0.42, 0.5), M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        // its tassels
        f.add(
            limb(
                &[ll.p(v(0.25, -2.4, -0.1)), ll.p(v(0.25 + s * 0.4, -2.55, -1.2)), ll.p(v(0.25 + s * 0.5, -2.65, -2.5))],
                &[cfg.pick(0.33, 0.48), cfg.pick(0.33, 0.5), cfg.pick(0.42, 0.55)],
                4,
            ),
            0.04,
        );
    }
    // great bow behind: two drooping loops, a knot and two long ends
    for s in [-1.0, 1.0] {
        let kk = Local { c: ll.p(v(s * 2.0, 2.75, 0.2)), r: rr * rot(0.0, s * 24.0, s * 14.0), s: 1.0 };
        let loop_ = move |p: V3| {
            let V3([x, y, z]) = kk.inv(p);
            let t = ((x * s + 2.0) / 4.0).clamp(0.0, 1.0);
            let h = 0.65 + 1.35 * (PI / 2.0 * t).sin();
            let g = smax(z.abs() - h, x.abs() - 2.0, 0.5);
            let pl = cfg.pick(0.1, 0.0) * (2.6 * z / (0.45 + 0.55 * t)).sin().abs();
            smax(g, y.abs() - 0.55 - 0.45 * (PI * t.clamp(0.05, 1.0).powf(0.8)).sin() + pl, 0.3) * 0.8
        };
        f.add(Func(loop_, kk.c - V3::splat(2.9), kk.c + V3::splat(2.9)), 0.08);
        if !cfg.fdm {
            // the open mouth of the loop
            f.sub(kk.ell(v(s * 2.0, 0.0, 0.0), v(0.5, 0.2, 0.8), M3::ID), 0.25);
        }
    }
    for [s, ln] in [[-1.0, 7.2], [1.0, 6.2]] {
        let p0 = ll.p(v(s * 0.5, 2.5, 0.0));
        let tail = |u: f64, vv: f64| {
            let b = (2.0 * vv - 1.0) * (0.75 + 0.45 * u);
            v(
                p0[0] + s * (0.3 + 1.0 * u) + b,
                p0[1] + 0.3 + 1.7 * u + 0.35 * (5.0 * u + s).sin() + 0.12 * (4.0 * b).cos(),
                p0[2] - ln * u + 0.3 * b * u * s,
            )
        };
        f.add(Cloth::new(tail, cfg.pick(0.36, 0.54), 7.5), 0.1);
    }
    f.add(ll.cuboid(v(0.0, 2.95, 0.15), v(0.72, 0.68, 1.05), 0.3, M3::ID), 0.08);
}

/// Long hanging sleeve (furisode) below the forearm el-cuff; returns its surface function.
fn sleeve(cfg: &Cfg, f: &mut Field, el: V3, cuff: V3, ln: f64, blow: V3, seed: f64) -> (impl Fn(f64, f64) -> V3 + Copy, V3) {
    let d = (cuff - el).unit();
    let side = d.cross(v(0.0, 0.0, -1.0)).unit();
    let fn_ = move |u: f64, vv: f64| {
        let h = ln * (0.86 + 0.14 * u) * vv;
        let w = (0.5 * (6.5 * u + 1.6 * vv + seed).sin() + 0.15 * (13.0 * u + seed).sin()) * vv.powf(0.7);
        let sq = 1.0 - 0.12 * vv;
        el + (cuff - el) * (0.5 + (u - 0.5) * sq) + v(0.0, 0.0, -h) + blow * vv.powf(1.5) + side * w
    };
    f.add(Cloth::new(fn_, cfg.pick(0.5, 0.62), 9.0), 0.25);
    let ee = [
        linspace(0.0, 1.0, 7).map(|vv| [1.0, vv]).collect::<Vec<_>>(),
        [0.75, 0.5, 0.25, 0.0].into_iter().map(|u| [u, 1.0]).collect::<Vec<_>>(),
    ]
    .concat();
    f.add(limb(&ee.iter().map(|&[u, vv]| fn_(u, vv)).collect::<Vec<_>>(), &vec![cfg.pick(0.6, 0.68); ee.len()], 4), 0.08);
    (fn_, side)
}

fn arms(cfg: &Cfg, f: &mut Field) -> Vec<(impl Fn(f64, f64) -> V3 + Copy, V3)> {
    let tt = *TORSO;
    // right: sleeved, lantern pole held out in front
    let (sh, el) = (tt.p(v(-2.45, 0.1, 1.9)), v(-5.0, -0.6, 16.4));
    let d = (HAND_R - el).unit();
    let cuff = el + d * 2.3;
    f.add(
        robed::folded(
            &[sh, sh * 0.5 + el * 0.5, el],
            &[1.25, 1.2, 1.15],
            &[0.05, 0.16, 0.2],
            8,
            Folds { n: 7.0, twist: 1.0, seed: 1.0, soft: 0.0 },
        ),
        0.4,
    );
    f.add(robed::folded(&[el, cuff], &[1.15, 1.3], &[0.2, 0.08], 8, Folds { n: 7.0, twist: -0.8, seed: 2.0, soft: 0.0 }), 0.3);
    let mut sl = vec![sleeve(cfg, f, el + v(0.3, 0.5, -0.2), cuff, 8.6, v(0.6, 1.4, 0.0), 0.4)];
    f.sub(Cone(cuff - d * 0.3, cuff + d * 1.5, cfg.pick(0.6, 0.45), cfg.pick(0.75, 0.5)), 0.2);
    let x = d.cross(v(0.0, 0.0, 1.0)).unit();
    let wr = HAND_R - d * 0.75;
    for s in (if !cfg.fdm { &[-1.0, 1.0][..] } else { &[0.0] }).iter().copied() {
        boned::bone(cfg, f, el + x * s * 0.35, wr + x * s * 0.33, cfg.pick(0.32, 0.55), 0.04, 1.35);
    }
    // left: bare to the elbow, where the slipped sleeve has caught; palm up
    let (sh, el) = (tt.p(v(2.7, 0.0, 2.0)), v(5.0, -0.5, 15.1));
    let d = (HAND_L - el).unit();
    boned::bone(cfg, f, sh, el, 0.42, 0.04, 1.35);
    let x = d.cross(v(0.0, 0.0, 1.0)).unit();
    for s in (if !cfg.fdm { &[-1.0, 1.0][..] } else { &[0.0] }).iter().copied() {
        boned::bone(cfg, f, el + x * s * 0.35, HAND_L + x * s * 0.33, cfg.pick(0.32, 0.55), 0.04, 1.35);
    }
    let hang = el + v(0.0, 0.4, -0.2);
    let pp = vec![tt.p(v(2.1, 0.9, -1.4)), tt.p(v(2.7, 0.9, -1.2)), hang + v(-0.6, 0.6, 0.4), hang + d * 1.0];
    f.add(
        robed::folded(
            &pp,
            &[0.95, 0.9, 1.0, 1.05],
            &[0.1, 0.2, 0.22, 0.1],
            8,
            Folds { n: 7.0, twist: 1.5, seed: 3.0, soft: 0.0 },
        ),
        0.3,
    );
    sl.push(sleeve(cfg, f, hang + v(0.0, 0.2, 0.0), hang + d * 1.9, 8.8, v(1.2, 1.2, 0.0), 2.1));
    for q in [-0.35_f64, 0.45, 1.2] {
        // rucked cloth
        f.add(Ring(hang + d * q, (d + v(0.1, 0.2 * q, 0.2)).unit(), cfg.pick(0.95, 0.9), cfg.pick(0.34, 0.5)), 0.15);
    }
    boned::hand(cfg, f, HAND_L, d + v(0.0, 0.0, 0.12), v(0.0, 0.25, 1.0), cfg.pick(0.32, 0.54), 1.15, 0.45, 1.05, -1.0);
    sl
}

/// Skull facing -y in L, about 3.6 wide and 4.5 tall, jaw parted.
fn skull(cfg: &Cfg, f: &mut Field, ll: &Local, _lod: f64) {
    let fr = |q: f64| (q * ll.s).max(cfg.pick(0.34, 0.6));
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.35, 0.55), v(1.72, 1.95, 1.65), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.75, -0.45), v(1.12, 1.0, 1.15), M3::ID), 0.35),
        add(ll.ell(v(0.0, -1.35, -1.05), v(0.72, 0.6, 0.5), M3::ID), 0.2),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[
                    ll.p(v(s * 0.7, -1.3, -0.62)),
                    ll.p(v(s * 1.25, -1.05, -0.5)),
                    ll.p(v(s * 1.6, -0.3, -0.25)),
                    ll.p(v(s * 1.62, 0.4, -0.15)),
                ],
                &[fr(0.36), fr(0.38), fr(0.32), fr(0.32)],
                5,
            ),
            0.1,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.22, -1.6, 0.62)), ll.p(v(s * 0.8, -1.5, 0.92)), ll.p(v(s * 1.35, -0.95, 0.5))],
                &[fr(0.24), fr(0.26), fr(0.24)],
                5,
            ),
            0.2,
        ));
        ops.push(sub(ll.ell(v(s * 0.68, -1.6, 0.2), v(0.54, 0.75, 0.52), rot(0.0, s * 12.0, 0.0)), 0.05));
        ops.push(sub(ll.cone(v(s * 0.66, -1.5, 0.2), v(s * 0.5, -0.15, -0.5), 0.46, 0.3), 0.05));
        ops.push(sub(ll.ell(v(s * 1.55, -0.45, 0.1), v(0.25, 0.4, 0.4), M3::ID), 0.12));
        ops.push(sub(ll.cone(v(s * 0.13, -2.0, -0.62), v(s * 0.05, -1.75, -0.28), 0.17, 0.13), 0.03));
        ops.push(add(
            limb(
                &[
                    ll.p(v(s * 1.32, 0.05, -0.9)),
                    ll.p(v(s * 1.2, -0.3, -1.85)),
                    ll.p(v(s * 0.75, -1.1, -2.2)),
                    ll.p(v(0.0, -1.5, -2.3)),
                ],
                &[fr(0.36), fr(0.4), fr(0.42), fr(0.46)],
                6,
            ),
            0.12,
        ));
    }
    if !cfg.fdm {
        ops.push(sub(ll.ell(v(0.0, -1.6, -1.62), v(0.75, 0.9, 0.2), M3::ID), 0.05));
    }
    let m = cfg.choose(6, 3);
    let w = cfg.pick(0.17, 0.33);
    for i in 0..(if ll.s >= 1.0 || !cfg.fdm { m } else { 0 }) {
        // teeth
        let b = (i as f64 - (m as f64 - 1.0) / 2.0) * cfg.pick(0.3, 0.6);
        let y = -1.93 + 0.5 * b * b;
        ops.push(add(ll.cuboid(v(b, y, -1.33), v(w, 0.3, 0.26), 0.06, M3::ID), cfg.pick(0.02, 0.12)));
        ops.push(add(ll.cuboid(v(b * 0.95, y + 0.1, -1.96), v(w, 0.3, 0.24), 0.06, M3::ID), cfg.pick(0.02, 0.12)));
    }
    f.apply_ops(&ops);
}

fn hair(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let ll = *HEAD;
    let r = cfg.pick(0.33, 0.52);
    let lk =
        |f: &mut Field, pp: &[V3]| f.add(limb(&pp.iter().map(|&q| ll.p(q)).collect::<Vec<_>>(), &vec![r; pp.len()], 6), 0.04);
    // padding under the strands, then the skull, so that it leaves the sockets clear
    f.add(ll.ell(v(0.0, 0.75, 1.35), v(1.75, 1.75, 1.4), M3::ID), 0.1);
    for s in [-1.0, 1.0] {
        f.add(ll.ell(v(s * 1.7, 0.45, 0.45), v(0.7, 1.35, 0.95), M3::ID), 0.15);
    }
    f.add(ll.ell(v(0.0, 2.0, 0.2), v(1.35, 0.9, 1.35), M3::ID), 0.15);
    skull(cfg, f, &ll, 1.0);
    let n = cfg.choose(11, 7);
    for i in 0..n {
        // swept up from the brow
        let b = -1.0 + 2.0 * i as f64 / (n as f64 - 1.0);
        lk(
            f,
            &[
                v(1.5 * b, -0.95 + 0.75 * b * b, 1.75 - 0.6 * b * b),
                v(1.75 * b, -0.95 + 0.6 * b * b, 2.35 - 0.5 * b * b),
                v(1.45 * b, 0.0, 2.75 - 0.4 * b * b),
                v(0.55 * b, 1.1, 2.7),
            ],
        );
    }
    let m = cfg.choose(7, 4);
    for s in [-1.0, 1.0] {
        // wings over the ears
        for i in 0..m {
            let q = i as f64 / (m as f64 - 1.0);
            let z = 1.35 - 1.75 * q;
            lk(
                f,
                &[
                    v(s * 1.5, -0.6 + 0.2 * q, z * 0.8 + 0.2),
                    v(s * (2.15 + 0.3 * (PI * q).sin()), 0.1, z),
                    v(s * (2.2 + 0.3 * (PI * q).sin()), 1.0, z),
                    v(s * 1.35, 1.95, z + 0.1),
                    v(s * 0.5, 2.3, z * 0.5 + 0.9),
                ],
            );
        }
    }
    let m = cfg.choose(8, 5);
    for i in 0..m {
        // drawn up from the nape
        let b = -1.0 + 2.0 * i as f64 / (m as f64 - 1.0);
        lk(
            f,
            &[
                v(1.0 * b, 1.3, -1.2),
                v(1.25 * b, 2.5 - 0.3 * b * b, -0.85),
                v(1.3 * b, 2.95 - 0.5 * b * b, 0.2),
                v(0.95 * b, 2.35, 1.5),
                v(0.4 * b, 1.4, 2.5),
            ],
        );
    }
    // topknot: a tied loop folded forward
    f.add(ll.ell(v(0.0, 0.85, 3.3), v(0.95, 1.55, 0.7), M3::ID), 0.1);
    let m = cfg.choose(6, 4);
    for i in 0..m {
        let b = -1.0 + 2.0 * i as f64 / (m as f64 - 1.0);
        lk(
            f,
            &[
                v(0.5 * b, 1.5, 2.6),
                v(1.05 * b, 2.35, 3.2),
                v(1.15 * b, 1.6, 3.95 - 0.35 * b * b),
                v(0.95 * b, 0.3, 4.05 - 0.35 * b * b),
                v(0.8 * b, -0.6, 3.4),
                v(0.4 * b, -0.35, 2.8),
            ],
        );
    }
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 17).map(|a| ll.p(v(0.95 * a.sin() * 1.25, 0.75, 3.35 + 0.95 * a.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.46); 17],
            3,
        ),
        0.05,
    );
    // comb: a half-moon with teeth lines
    let cc = Local { c: ll.p(v(0.0, -0.95, 2.75)), r: ll.r * rot(-22.0, 0.0, 0.0), s: 1.0 };
    let comb = move |p: V3| {
        let V3([x, y, z]) = cc.inv(p);
        let cut = cfg.pick(0.09, 0.0) * (2.0 * PI * x / 0.6).sin() * (1.0 - z).clamp(0.0, 1.0);
        smax(((x / 1.15).powi(2) + (z / 0.8).powi(2)).sqrt() * 0.9 - 0.9, y.abs() - cfg.pick(0.46, 0.6) + cut, 0.12) * 0.9
    };
    f.add(Func(comb, cc.c - V3::splat(1.6), cc.c + V3::splat(1.6)), 0.03);
    // pins with peonies and falls of beads
    for [s, z] in [[-1.0, 2.35], [1.0, 2.5]] {
        let c = ll.p(v(s * 2.0, -0.2, z - 0.45));
        peony(cfg, f, c, ll.r * v(s * 0.8, -0.75, 0.35), cfg.pick(0.98, 1.1), true);
        for a in (if !cfg.fdm { &[18.0_f64, 40.0][..] } else { &[28.0] }).iter().copied() {
            let t = a.to_radians();
            let (p, q) = (ll.p(v(s * 1.0, 0.5, 2.6)), ll.p(v(s * (1.0 + 2.9 * t.cos()), 0.35, 2.6 + 2.9 * t.sin())));
            f.add(Cone(p, q, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.03);
            f.add(Ellipsoid(q, v(0.42, cfg.pick(0.36, 0.5), 0.5), ll.r), 0.04);
        }
        f.add(
            limb(
                &[c + v(s * 0.45, -0.1, -0.5), c + v(s * 0.7, -0.1, -1.4), c + v(s * 0.65, 0.0, -2.4)],
                &vec![cfg.pick(0.28, 0.46); 3],
                5,
            ),
            0.03,
        );
        for i in 0..cfg.choose(3, 0) {
            f.add(Sphere(c + v(s * (0.68 - 0.02 * i as f64), -0.08, -1.0 - 0.7 * i as f64), 0.36), 0.03);
        }
    }
    // locks come loose
    for pp in [
        &[v(1.75, -0.4, 0.4), v(2.25, -0.45, -0.8), v(2.0, -0.7, -1.9), v(2.5, -0.9, -3.0)][..],
        &[v(1.6, 1.2, -0.2), v(2.2, 1.6, -1.6), v(1.9, 1.7, -3.2), v(2.6, 2.2, -5.0)][..],
        &[v(-1.75, -0.4, 0.4), v(-2.2, -0.5, -0.9), v(-1.95, -0.7, -2.2), v(-2.4, -1.0, -3.4)][..],
        &[v(0.6, 2.3, -0.8), v(0.9, 2.9, -2.2), v(0.4, 2.6, -4.0), v(0.8, 3.0, -5.8), v(0.5, 2.7, -7.2)][..],
        &[v(-0.5, 2.3, -0.8), v(-0.5, 2.8, -2.4), v(-1.0, 2.5, -4.2), v(-0.6, 2.8, -5.6)][..],
        &[v(0.1, 2.3, -0.9), v(0.3, 3.0, -2.6), v(-0.2, 2.9, -4.4), v(0.2, 3.3, -6.6)][..],
    ] {
        let pp = pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>();
        f.add(limb(&pp, &[vec![cfg.pick(0.42, 0.56); pp.len() - 1], vec![cfg.pick(0.34, 0.54)]].concat(), 6), 0.06);
    }
}

fn lantern(cfg: &Cfg, f: &mut Field) {
    let rh = cfg.r_haft(0.4);
    let (a, b) = (HAND_R - *POLE * 2.2, HAND_R + *POLE * 4.2);
    let tip = b + v(-0.25, -0.75, -0.15);
    f.add(limb(&[a, b], &[rh, rh], 6), 0.03);
    f.add(
        limb(
            &[b, b + v(-0.15, -0.45, 0.25), tip, tip + v(0.0, 0.0, -0.7)],
            &[rh, cfg.pick(0.42, 0.5), cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)],
            5,
        ),
        0.05,
    );
    f.add(Sphere(a, rh + 0.18), 0.05);
    let c = tip + v(0.0, 0.0, -5.3);
    let top = c + v(0.0, 0.0, 2.55);
    f.add(limb(&[tip, top], &vec![cfg.pick(0.45, 0.55); 2], 6), 0.05);
    let body = move |p: V3| {
        let (r, z) = (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt(), p[2] - c[2]);
        let w =
            1.95 * (1.0 - (z / 2.9).powi(2)).clamp(0.02, 1.0).sqrt() + cfg.pick(0.13, 0.0) * ((PI * z / 0.62).sin().abs() - 0.5);
        smax((r - w) * 0.85, z.abs() - 2.0, 0.1)
    };
    f.add(Func(body, c - V3::splat(2.4), c + V3::splat(2.4)), 0.02);
    for s in [-1.0, 1.0] {
        // lacquered caps
        let z = c + v(0.0, 0.0, 2.05 * s);
        f.add(Ring(z, UP, 1.18, cfg.pick(0.36, 0.5)), 0.03);
        f.add(Ellipsoid(z, v(1.25, 1.25, 0.45), M3::ID), 0.03);
    }
    peony(cfg, f, top + v(0.0, 0.0, 0.35), v(0.0, -0.25, 1.0), 1.55, true);
    for i in 0..3 {
        // leaves
        let t = -1.6 + 2.1 * i as f64;
        let o = v(t.cos(), t.sin(), -0.35);
        f.add(
            limb(&[top + v(0.0, 0.0, 0.1), top + o * 1.2, top + o * 1.95], &[0.4, cfg.pick(0.5, 0.55), cfg.pick(0.29, 0.48)], 4),
            0.04,
        );
    }
    for t in [-90.0_f64, 15.0, 160.0] {
        // peonies painted on the paper
        let q = t.to_radians();
        let o = v(q.cos(), q.sin(), 0.0);
        peony(cfg, f, c + o * 1.93 + v(0.0, 0.0, if t != 15.0 { 0.1 } else { -0.4 }), o, 0.95, false);
    }
    for s in [-1.0, 1.0] {
        // paper streamers
        let st = |u: f64, vv: f64| {
            let w = (2.0 * vv - 1.0) * 0.42;
            v(
                c[0] + s * 0.75 + w + 0.35 * (4.5 * u + s).sin() * u,
                c[1] + 0.1 + 0.9 * u.powf(1.4) + 0.25 * (6.0 * u + 2.0 * s).sin(),
                c[2] - 2.1 - (4.4 + 0.7 * s) * u,
            )
        };
        f.add(Cloth::new(st, cfg.pick(0.33, 0.52), 5.5), 0.06);
    }
}

fn ground(rr: f64, seed: u64) -> impl Prim {
    let earth = heightfield(Style::Earth, seed);
    let fn_ = move |p: V3| {
        let h = earth(p[0], p[1]);
        let q = ((rr - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.8).clamp(0.0, 1.0);
        (p[2] - 0.05 - h * q) * 0.8
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.0))
}

/// Dressed stone block with a weathered skin and chipped edges.
fn stone(c: V3, e: V3, rr: M3, seed: u64, r: f64, rough: f64) -> impl Prim {
    let b = Cuboid(c, e, r, rr);
    let (n1, n2) = (Noise3::new(1.1, seed), Noise3::new(0.45, seed + 1));
    let (lo, hi) = b.bbox();
    let fn_ = move |at: V3| {
        let mut s = rr.inv(at - c).0;
        (0..3).for_each(|i| s[i] = s[i].abs() - e[i]);
        s.sort_by(f64::total_cmp);
        let edge = ((s[1] + s[2] + 0.7) / 0.7).clamp(0.0, 1.0);
        let nz = n1.at(at);
        (b.at(at) + rough * nz + 0.04 * n2.at(at) + 0.45 * edge * (nz - 0.25).clamp(0.0, 1.0)) * 0.85
    };
    Func(fn_, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

fn grave(cfg: &Cfg, g: &mut Field, seed: u64) {
    // platform of four slabs round the filled middle
    g.add(stone(v(0.2, 1.7, 0.4), v(6.9, 6.1, 0.75), rot(0.0, 0.0, 3.0), seed, 0.12, 0.09), 0.05);
    for (i, [x, y, ex, ey]) in
        [[-2.95, -0.95, 2.85, 2.55], [2.85, -0.95, 3.05, 2.55], [-3.4, 4.3, 2.35, 2.6], [2.6, 4.3, 3.3, 2.6]]
            .into_iter()
            .enumerate()
    {
        g.add(stone(v(x, y, 1.6), v(ex, ey, PLINTH - 1.6), rot(0.0, 0.0, 3.0), seed + 2 + i as u64, 0.12, 0.09), 0.03);
    }
    // leaning headstone with a cracked corner
    let rr = rot(-7.0, 9.0, -6.0);
    let ll = Local { c: v(5.0, 6.3, PLINTH), r: rr, s: 1.0 };
    g.add(stone(ll.p(v(0.0, 0.0, 0.3)), v(2.2, 1.75, 0.75), rr, seed + 9, 0.12, 0.09), 0.05);
    g.add(stone(ll.p(v(0.0, 0.0, 5.0)), v(1.5, 1.15, 4.3), rr, seed + 10, 0.12, 0.09), 0.05);
    g.add(stone(ll.p(v(0.0, 0.0, 9.1)), v(1.2, 0.9, 0.6), rr, seed + 11, 0.4, 0.09), 0.4);
    if !cfg.fdm {
        for (i, z) in [7.7, 6.2, 4.7, 3.2].into_iter().enumerate() {
            // worn characters (they spell nothing)
            for [x0, z0, x1, z1] in
                [[-0.6, 0.35, 0.6, 0.42], [0.0, 0.6, 0.05, -0.55], [-0.55, -0.45, -0.1, 0.1], [0.1, 0.05, 0.6, -0.5]][i % 2..]
                    .iter()
                    .copied()
            {
                g.sub(Cone(ll.p(v(x0, -1.2, z + z0)), ll.p(v(x1, -1.2, z + z1)), 0.13, 0.13), 0.04);
            }
        }
    }
    let pp = [v(1.7, -1.3, 7.0), v(0.9, -1.25, 6.4), v(1.0, -1.25, 5.6), v(0.2, -1.25, 5.3)]
        .into_iter()
        .map(|q| ll.p(q))
        .collect::<Vec<_>>();
    g.sub(limb(&pp, &[cfg.pick(0.26, 0.3), 0.2, 0.18, 0.1], 3), 0.05);
    g.sub(ll.cone(v(1.9, -1.5, 9.4), v(1.9, 1.5, 9.1), 0.75, 0.65), 0.1); // broken corner
    // grave tablets with notched tops
    for (_, [x, y, h, tl]) in [[-8.7, 4.7, 9.0, -7.0], [-7.2, 6.7, 11.0, 3.0], [-5.0, 8.7, 9.6, 9.0]].into_iter().enumerate() {
        let ss = Local { c: v(x, y, 0.0), r: rot(-3.0, tl, 38.0), s: 1.0 };
        let (w, t) = (cfg.pick(0.72, 0.8), cfg.pick(0.36, 0.52));
        g.add(ss.cuboid(v(0.0, 0.0, h / 2.0 - 0.4), v(w, t, h / 2.0 + 0.6), 0.06, M3::ID), 0.04);
        g.add(ss.cone(v(0.0, 0.0, h), v(0.0, 0.0, h + 0.75), w * 0.8, cfg.pick(0.4, 0.55)), 0.05);
        for z in [h - 0.5, h - 1.4] {
            for s in [-1.0, 1.0] {
                g.sub(ss.cone(v(s * (w + 0.1), -1.0, z), v(s * (w + 0.1), 1.0, z), 0.26, 0.26), 0.03);
            }
        }
        for j in 0..cfg.choose(6, 0) {
            g.sub(
                ss.cone(
                    v(-0.25 + 0.15 * (j % 2) as f64, -t - 0.03, h - 2.3 - 0.85 * j as f64),
                    v(0.3, -t - 0.03, h - 2.55 - 0.85 * j as f64),
                    0.12,
                    0.12,
                ),
                0.03,
            );
        }
    }
    // incense bowl
    let c = v(-3.9, -8.3, 0.2);
    g.add(Ellipsoid(c + v(0.0, 0.0, 0.75), v(1.25, 1.25, 0.95), M3::ID), 0.05);
    g.add(Ring(c + v(0.0, 0.0, 1.45), UP, 0.98, cfg.pick(0.35, 0.56)), 0.05);
    g.sub(Ellipsoid(c + v(0.0, 0.0, 1.95), v(0.85, 0.85, 0.6), M3::ID), 0.05);
    for (i, [x, y]) in [[-0.25, 0.1], [0.3, -0.05], [0.0, 0.35]][..cfg.choose(3, 1)].iter().copied().enumerate() {
        g.add(
            Cone(c + v(x, y, 0.8), c + v(x * 2.0, y * 1.6, 3.2 + 0.4 * i as f64), cfg.pick(0.32, 0.6), cfg.pick(0.32, 0.6)),
            0.03,
        );
    }
    // fallen peonies and petals
    for (x, y, n, r) in
        [(-0.6, -8.6, v(0.2, -0.5, 1.0), 1.35), (-8.4, -4.6, v(-0.3, -0.3, 1.0), 1.3), (1.6, -10.0, v(0.3, -0.3, 1.0), 0.95)]
    {
        if let Some(q) = g.surface_point(v(x, y, -0.4), v(0.0, 0.0, 1.0), 4.0) {
            peony(cfg, g, q + v(0.0, 0.0, 0.35), n, r, true);
        }
    }
    let mut rng = Rng::new(seed);
    for _ in 0..cfg.choose(12, 6) {
        let (a, r) = (rng.uniform(0.0, 6.28), rng.uniform(7.0, 10.8));
        if let Some(q) = g.surface_point(v(r * a.cos(), r * a.sin(), -0.4), v(0.0, 0.0, 1.0), 2.4) {
            g.add(
                Ellipsoid(
                    q + v(0.0, 0.0, 0.1),
                    v(0.62, 0.42, cfg.pick(0.3, 0.45)),
                    rot(rng.uniform(-15.0, 15.0), rng.uniform(-15.0, 15.0), rng.uniform(0.0, 360.0)),
                ),
                0.03,
            );
        }
    }
}

/// Her last lover: a skeleton to the ribs in the earth, one hand in her hem, the other dragging at the ground.
fn lover(cfg: &Cfg, f: &mut Field, seed: u64) {
    let noise = Noise3::new(0.8, seed);
    let mound = move |p: V3| {
        let q = (((p[0] - 6.3) / 3.7).powi(2) + ((p[1] + 5.2) / 3.4).powi(2) + ((p[2] - 0.0) / 1.15).powi(2)).sqrt();
        ((q - 1.0) * 1.2 + 0.16 * noise.at(p)) * 0.8
    };
    f.add(Func(mound, v(2.2, -9.0, -0.6), v(10.4, -1.4, 1.6)), 0.25);
    for i in 0..11 {
        // clods
        let a = 0.57 * i as f64;
        f.add(Sphere(v(6.3 + 3.1 * a.cos(), -5.2 + 2.8 * a.sin(), 0.45), 0.42 + 0.14 * (i % 3) as f64), 0.08);
    }
    let tt = Local { c: v(6.5, -5.4, 2.3), r: rot(16.0, -14.0, 42.0), s: 1.0 };
    boned::ribs(cfg, f, &tt, v(1.75, 1.25, 2.1), cfg.choose(5, 3), -0.6, 0.8, 0.86);
    let hh = Local { c: tt.p(v(-0.1, -0.7, 3.7)), r: rot(0.0, 0.0, -78.0) * rot(-30.0, 8.0, 0.0), s: 0.85 };
    f.add(
        limb(&[tt.p(v(0.0, 1.0, 0.5)), tt.p(v(0.0, 0.6, 2.0)), hh.p(v(0.0, 0.6, -0.6))], &vec![cfg.pick(0.5, 0.6); 3], 6),
        0.06,
    );
    skull(cfg, f, &hh, 1.0);
    for i in 0..cfg.choose(6, 4) {
        // what is left of his hair
        let b = -1.0 + 2.0 * i as f64 / (cfg.pick(6.0, 4.0) - 1.0);
        f.add(
            limb(
                &[
                    hh.p(v(1.1 * b, 0.6, 2.0 - 0.4 * b * b)),
                    hh.p(v(1.5 * b, 2.2, 1.2)),
                    hh.p(v(1.6 * b, 2.6, -0.6 - 0.5 * (i % 2) as f64)),
                ],
                &[cfg.pick(0.38, 0.58), cfg.pick(0.38, 0.58), cfg.pick(0.34, 0.56)],
                5,
            ),
            0.08,
        );
    }
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[tt.p(v(s * 0.25, -0.95, 1.5)), tt.p(v(s * 1.1, -0.9, 1.85)), tt.p(v(s * 2.1, -0.05, 1.7))],
                &vec![cfg.pick(0.32, 0.48); 3],
                5,
            ),
            0.05,
        );
    }
    let (mut sh1, mut sh2) = (tt.p(v(2.1, 0.0, 1.6)), tt.p(v(-2.1, 0.0, 1.6)));
    if sh1[1] < sh2[1] {
        (sh1, sh2) = (sh2, sh1);
    }
    // hand in the hem
    let (el, wr) = (v(7.6, -1.7, 3.9), v(5.6, -1.0, 4.4));
    boned::bone(cfg, f, sh1, el, 0.38, 0.04, 1.35);
    boned::bone(cfg, f, el, wr, 0.38, 0.04, 1.35);
    boned::hand(cfg, f, wr, v(-1.0, 0.45, -0.1), v(-0.2, 0.3, -1.0), cfg.pick(0.31, 0.54), 0.9, 0.75, 0.85, 1.0);
    // hand on the ground
    let (el, wr) = (v(5.2, -8.0, 2.9), v(3.6, -8.2, 1.2));
    boned::bone(cfg, f, sh2, el, 0.38, 0.04, 1.35);
    boned::bone(cfg, f, el, wr, 0.38, 0.04, 1.35);
    boned::hand(cfg, f, wr, v(-1.0, -0.05, -0.12), v(0.0, 0.0, -1.0), cfg.pick(0.31, 0.54), 1.2, 0.3, 0.85, 1.0);
}

/// Peonies woven into skirt and sleeves.
fn pattern(cfg: &Cfg, f: &mut Field, sleeves: &[(impl Fn(f64, f64) -> V3 + Copy, V3)]) {
    if cfg.fdm {
        return;
    }
    for (a, z, r) in [
        (0.75_f64, 4.6_f64, 1.0_f64),
        (1.45, 6.4, 0.9),
        (-1.65, 5.0, 1.0),
        (0.45, 8.0, 0.8),
        (-1.25, 8.6, 0.8),
        (2.1, 8.4, 0.85),
        (-2.3, 7.4, 0.9),
        (1.2, 10.4, 0.7),
        (-0.6, 11.0, 0.65),
        (2.0, 4.6, 0.9),
    ] {
        let [cx, cy] = skirt_c(z);
        let d = v(a.sin(), -a.cos(), 0.0);
        if let Some(q) = f.surface_point(v(cx, cy, z) + d * 1.2, d, 4.6) {
            peony(cfg, f, q - d * 0.13, d + v(0.0, 0.0, 0.12), r, false);
        }
    }
    for (fn_, side) in sleeves.iter().copied() {
        for (u, vv, r) in [(0.6, 0.86, 0.85), (0.35, 0.62, 0.7), (0.72, 0.42, 0.65)] {
            let p = fn_(u, vv);
            for s in [-1.0, 1.0] {
                peony(cfg, f, p + side * s * 0.4, side * s, r, false);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5757;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 30.0), cfg.vox(0.088));
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 15.0), f.h);
    g.add(ground(r_top, seed), 0.0);
    grave(cfg, &mut g, seed);
    legs(cfg, &mut f);
    skirt(cfg, &mut f);
    legs(cfg, &mut f);
    train(cfg, &mut f);
    body(cfg, &mut f);
    bodice(cfg, &mut f);
    obi(cfg, &mut f);
    let sl = arms(cfg, &mut f);
    pattern(cfg, &mut f, &sl);
    hair(cfg, &mut f, &mut rng);
    lantern(cfg, &mut f);
    yokai::fist(cfg, &mut f, HAND_R, *POLE, v(-0.2, 0.75, 0.5), cfg.r_haft(0.4), 1.0);
    lover(cfg, &mut f, seed);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 1.0, 4.4))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
