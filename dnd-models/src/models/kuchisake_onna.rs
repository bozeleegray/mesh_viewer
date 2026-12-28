//! Kuchisake-onna, Medium, 25 mm base: the slit-mouthed woman of Japanese urban legend, the ghost of a woman whose mouth was
//! cut from ear to ear. She stops people walking home alone, asks from behind a mask "Am I pretty?", and then takes it off.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Cloth, Drape, lay, on};
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::noise::Noise2;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const KERB: f64 = 1.0;
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -1.5, 18.9), r: rot(6.0, 13.0, 4.0), s: 1.22 });
const SH_R: V3 = v(-2.6, -0.2, 14.9);
const EL_R: V3 = v(-5.9, 0.6, 14.0);
const HD_R: V3 = v(-6.5, -1.9, 17.9);
const SH_L: V3 = v(2.6, -0.3, 15.0);
const EL_L: V3 = v(5.7, -1.7, 13.2);
const WR_L: V3 = v(4.2, -4.4, 15.4);
static SHEAR_D: LazyLock<V3> = LazyLock::new(|| v(-0.12, -0.25, 1.0).unit());
const BELT: f64 = 11.2;
fn legs(cfg: &Cfg, f: &mut Field) {
    for (hip, kn, an, yaw, z) in [
        (v(-0.9, 0.2, 9.5), v(-1.5, -3.0, 6.0), v(-1.5, -4.0, 1.75), -4.0, 0.15),
        (v(1.0, 0.5, 9.5), v(1.5, 0.9, 5.6), v(1.6, 2.6, 2.75), 14.0, KERB + 0.1),
    ] {
        f.add(limb(&[hip, (hip + kn) / 2.0, kn], &[1.35, 1.2, 0.86], 6), 0.2);
        f.add(limb(&[kn, kn * 0.62 + an * 0.38 + v(0.0, 0.28, 0.0), an], &[0.84, 0.9, 0.52], 6), 0.2);
        f.add(Sphere(kn + v(0.0, -0.3, 0.0), 0.68), 0.2);
        // court shoe: sole, toe box, heel
        let ff = Local { c: v(an[0], an[1], z), r: rot(0.0, 0.0, yaw), s: 1.0 };
        let h = an[2] - z;
        f.add(
            limb(&[an + v(0.0, 0.1, -0.1), ff.p(v(0.0, -0.9, h * 0.62)), ff.p(v(0.0, -1.9, 0.5))], &[0.6, 0.62, 0.55], 5),
            0.12,
        );
        f.add(ff.ell(v(0.0, -2.15, 0.42), v(0.68, 1.15, 0.5), M3::ID), 0.15);
        f.add(limb(&[ff.p(v(0.0, 0.35, h - 0.25)), ff.p(v(0.0, 0.6, 0.0))], &[0.62, cfg.pick(0.42, 0.56)], 3), 0.12);
        if !cfg.fdm {
            // edge of the shoe over the instep
            f.add(
                limb(
                    &[
                        ff.p(v(-0.55, -0.2, h * 0.75)),
                        ff.p(v(-0.5, -1.3, h * 0.42 + 0.2)),
                        ff.p(v(0.0, -1.75, h * 0.3 + 0.45)),
                        ff.p(v(0.5, -1.3, h * 0.42 + 0.2)),
                        ff.p(v(0.55, -0.2, h * 0.75)),
                    ],
                    &vec![0.22; 2],
                    5,
                ),
                0.05,
            );
        }
    }
}

fn coat(cfg: &Cfg, f: &mut Field) {
    let half = cfg.pick(0.42, 0.6);
    let b = BELT;
    f.add(
        robed::robe(
            &[
                [b - 2.6, 0.1, 0.4, 2.45, 2.0],
                [b, 0.0, 0.1, 1.72, 1.4],
                [b + 1.9, 0.0, 0.0, 2.15, 1.62],
                [b + 3.4, 0.0, 0.0, 2.35, 1.5],
                [b + 4.3, 0.0, 0.0, 1.75, 1.2],
                [b + 5.0, 0.0, -0.15, 0.9, 0.9],
            ],
            9.0,
            &[[8.0, 0.2], [b, 0.12], [b + 1.5, 0.05], [16.0, 0.0]],
            0.0,
            0.0,
            0.0,
        ),
        0.0,
    );
    f.add(limb(&[SH_R + v(0.3, 0.0, 0.1), v(0.0, 0.15, b + 4.3), SH_L + v(-0.3, 0.0, 0.1)], &[0.95, 1.05, 0.95], 5), 0.35);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 0.95, -1.2, b + 2.35), v(0.95, 0.75, 0.95), M3::ID), 0.35);
    }
    // skirts blown to her left: back panel, a front panel on each side of the stepping leg
    f.add(
        yokai::cloth(
            cfg,
            &[v(-1.9, 0.0, b - 0.2), v(-1.2, 1.3, b), v(0.4, 1.7, b), v(1.6, 1.0, b)],
            &[v(-2.2, 3.4, 4.0), v(0.2, 4.6, 3.3), v(3.4, 5.2, 4.2), v(6.6, 4.0, 5.6)],
            &Drape { wave: 0.55, n: 2.5, rag: 0.35, seed: 0.4, belly: 0.6, out: v(0.1, 1.0, 0.1), size: 14.0, half: Some(half) },
        ),
        0.25,
    );
    f.add(
        yokai::cloth(
            cfg,
            &[v(0.2, -1.55, b - 0.2), v(1.2, -1.2, b), v(1.9, 0.1, b)],
            &[v(4.0, -4.6, 5.6), v(6.5, -2.6, 5.4), v(7.4, 0.8, 6.0)],
            &Drape { wave: 0.5, n: 1.5, rag: 0.35, seed: 1.0, belly: 0.7, out: v(0.2, -0.6, 0.4), size: 12.0, half: Some(half) },
        ),
        0.25,
    );
    f.add(
        yokai::cloth(
            cfg,
            &[v(-1.9, 0.3, b), v(-1.5, -1.0, b), v(-0.3, -1.55, b - 0.2)],
            &[v(-4.0, 1.8, 4.4), v(-4.1, -1.6, 4.8), v(-2.9, -3.8, 6.0)],
            &Drape {
                wave: 0.35,
                n: 1.5,
                rag: 0.35,
                seed: 2.0,
                belly: 0.5,
                out: v(-0.8, -0.4, 0.0),
                size: 12.0,
                half: Some(half),
            },
        ),
        0.25,
    );
    // belt, buckle and flying end
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 17)
                .map(|t| v(1.85 * t.cos(), 0.1 + 1.55 * t.sin(), b + 0.06 * (3.0 * t).sin()))
                .collect::<Vec<_>>(),
            &[0.42, 0.42],
            3,
        ),
        0.05,
    );
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 17).map(|t| v(1.85 * t.cos(), 0.1 + 1.55 * t.sin(), b + 0.45)).collect::<Vec<_>>(),
            &[0.36, 0.36],
            3,
        ),
        0.1,
    );
    let c = v(0.35, -1.62, b + 0.2);
    f.add(Cuboid(c, v(0.7, 0.36, 0.62), 0.15, M3::ID), 0.03);
    f.sub(Cuboid(c - v(0.0, 0.45, 0.0), v(0.38, 0.16, 0.3), 0.05, M3::ID), 0.03);
    f.add(
        yokai::cloth(
            cfg,
            &[c + v(0.6, 0.0, 0.45), c + v(0.6, 0.0, -0.45)],
            &[c + v(3.3, -1.3, -3.4), c + v(2.4, -1.5, -3.9)],
            &Drape {
                wave: 0.0,
                n: 1.0,
                rag: 0.0,
                seed: 0.0,
                belly: 0.6,
                out: v(0.0, 0.6, 1.0),
                size: 6.0,
                half: Some(cfg.pick(0.36, 0.58)),
            },
        ),
        0.08,
    );
    // double-breasted front: overlap edge, buttons, storm flap, lapels, epaulettes
    let pp = [[0.75, b + 0.8], [0.72, b + 1.8], [0.5, b + 2.8]]
        .into_iter()
        .map(|[x, z]| on(f, v(0.0, 0.0, z), v(x, -1.0, 0.0), 0.0, 9.0))
        .collect::<Vec<_>>();
    f.add(limb(&pp, &[0.24, 0.24], 5), 0.05);
    for z in [b + 1.1, b + 2.1] {
        for x in [-0.55, 0.3] {
            f.add(Sphere(on(f, v(x, 0.0, z), v(0.0, -1.0, 0.0), 0.0, 9.0), cfg.pick(0.3, 0.56)), 0.03);
        }
    }
    for s in [-1.0, 1.0] {
        f.add(
            yokai::cloth(
                cfg,
                &[v(s * 0.35, -1.25, b + 4.6), v(s * 1.5, -1.3, b + 4.2)],
                &[v(s * 0.1, -2.0, b + 2.6), v(s * 0.95, -2.15, b + 3.1)],
                &Drape {
                    wave: 0.0,
                    n: 1.0,
                    rag: 0.0,
                    seed: 0.0,
                    belly: 0.15,
                    out: v(0.0, -1.0, 0.0),
                    size: 5.0,
                    half: Some(cfg.pick(0.32, 0.56)),
                },
            ),
            0.05,
        );
        let q = v(s * 2.0, -0.1, b + 4.35);
        f.add(limb(&[q - v(s * 0.75, 0.0, -0.25), q + v(s * 0.75, 0.0, -0.25)], &[0.42, 0.46], 3), 0.05);
        f.add(Sphere(q + v(-s * 0.6, 0.0, 0.62), 0.26), 0.04);
    }
    // turned-up collar
    let n = 9;
    let (mut top, mut bot) = (Vec::new(), Vec::new());
    for i in 0..n {
        let t = (-58.0 + 296.0 * i as f64 / (n as f64 - 1.0)).to_radians();
        let e = 0.25 * (i as f64 - 4.0).abs() / 4.0;
        top.push(v(1.3 * t.cos(), -0.15 + 1.2 * t.sin(), b + 4.4));
        bot.push(v((1.85 + e) * t.cos(), -0.25 + (1.7 + e) * t.sin(), b + 5.95 + 0.25 * (1.0 - e)));
    }
    f.add(
        yokai::cloth(
            cfg,
            &top,
            &bot,
            &Drape {
                wave: 0.0,
                n: 1.0,
                rag: 0.0,
                seed: 0.0,
                belly: 0.0,
                out: v(0.0, 1.0, 0.0),
                size: 9.0,
                half: Some(cfg.pick(0.36, 0.56)),
            },
        ),
        0.12,
    );
    // sleeves
    for (sh, el, hd, sd) in [(SH_R, EL_R, HD_R, 1.0), (SH_L, EL_L, WR_L, 2.0)] {
        let d = (hd - el).unit();
        let wr = hd - d * 1.15;
        f.add(
            robed::folded(
                &[sh, (sh + el) / 2.0, el, (el + wr) / 2.0, wr],
                &[1.15, 1.08, 1.1, 0.98, 1.1],
                &[0.02, 0.1, 0.2, 0.12, 0.06],
                7,
                Folds { n: 5.0, twist: 0.6, seed: sd, soft: 0.3 },
            ),
            0.2,
        );
        for t in [0.0, 0.18] {
            // creases of the elbow
            f.add(Ring(el + (sh - el) * t + v(0.0, 0.0, 0.0), ((el - sh).unit() + d * (0.8 - 3.0 * t)).unit(), 0.92, 0.26), 0.15);
        }
        f.add(Ring(wr - d * 0.45, d.unit(), 0.98, 0.3), 0.06); // cuff strap
        f.add(limb(&[wr - d * 0.2, hd], &[0.55, 0.5], 3), 0.05);
    }
}

/// One blade of the shears from the rivet pv along d, in the plane with normal n; e: side of the cutting edge.
fn blade(cfg: &Cfg, pv: V3, d: V3, n: V3, e: f64, ll: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (d, n) = (d.unit(), n.unit());
    let vv = n.cross(d) * e;
    let c = pv + n * e * cfg.pick(0.3, 0.56);
    let h = cfg.pick(0.4, 0.68);
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, b, w] = [d, vv, n].map(|k| k[0] * q[0] + k[1] * q[1] + k[2] * q[2]);
        let t = (a / ll).clamp(0.0, 1.0);
        let back = -(0.72 + 0.25 * t) * (1.0 - t.powi(3)) - 0.12;
        let edge = 0.42 - cfg.pick(0.14, -0.12) * t;
        let g = smax(smax(b - edge, back - b, 0.08), (a - ll).max(-a - 0.7), 0.15);
        let half = h - 0.1 * ((b - (edge + back) / 2.0) / 0.6).clamp(0.0, 1.0)
            + (if t < 0.75 { 0.07 * (-((b - back - 0.25) / 0.14).powi(2)).exp() } else { 0.0 });
        smax(g * 0.9, w.abs() - half, 0.08) * 0.9
    };
    let m = ll + 1.2;
    Func(fn_, (c - V3::splat(1.8)).min(c + d * m - V3::splat(1.8)), (c + V3::splat(1.8)).max(c + d * m + V3::splat(1.8)))
}

/// Tailor's shears held at the bows, blades gaping.
fn shears(cfg: &Cfg, f: &mut Field) {
    let d = *SHEAR_D;
    let n = (v(-0.25, -1.0, -0.2) - d * v(-0.25, -1.0, -0.2).dot(d)).unit();
    let s = n.cross(d);
    let pv = HD_R + d * 2.5;
    for e in [-1.0, 1.0] {
        let a = 17.0_f64.to_radians();
        f.add(blade(cfg, pv, d * a.cos() + s * e * a.sin(), n, -e, 7.0), 0.0);
        let c = HD_R + s * -e * 1.15 - d * 0.15;
        f.add(yokai::rod(cfg, &[pv + s * e * 0.15, pv - d * 1.0 - s * e * 0.7, c + d * 1.1], &[0.55, 0.46, 0.42], 5), 0.1);
        f.add(
            yokai::rod(
                cfg,
                &linspace(0.0, 2.0 * PI, 11).map(|t| c + (s * -e * 0.72 * t.cos() + d * 1.15 * t.sin())).collect::<Vec<_>>(),
                &vec![cfg.pick(0.4, 0.56); 2],
                3,
            ),
            0.08,
        );
    }
    f.add(Cone(pv - n * 0.85, pv + n * 0.95, 0.5, 0.5), 0.05);
    if !cfg.fdm {
        f.sub(Cuboid(pv + n * 1.42, v(0.09, 0.4, 0.4), 0.02, M3([s, n, d])), 0.02);
    }
    yokai::fist(cfg, f, HD_R - d * 0.1, d, v(-0.6, 0.75, 0.0), 0.5, 1.0);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    f.add(limb(&[v(0.0, 0.0, BELT + 4.4), ll.p(v(0.0, 0.4, -0.9))], &[0.92, 0.85], 4), 0.2);
    let mut ops = Vec::new();
    ops.push(add(ll.ell(v(0.0, 0.35, 0.55), v(1.5, 1.75, 1.6), M3::ID), 0.1));
    ops.push(add(ll.ell(v(0.0, -0.35, -0.65), v(1.36, 1.32, 1.4), M3::ID), 0.4));
    ops.push(add(ll.ell(v(0.0, -1.05, -1.72), v(0.5, 0.45, 0.4), M3::ID), 0.4)); // chin
    for s in [-1.0, 1.0] {
        ops.push(sub(ll.ell(v(s * 0.6, -1.68, 0.12), v(0.46, 0.38, 0.34), M3::ID), 0.12));
        ops.push(add(ll.sphere(v(s * 0.6, -1.12, 0.1), 0.42), 0.0));
        // upper lid
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.2, -1.5, 0.12)), ll.p(v(s * 0.6, -1.55, 0.46)), ll.p(v(s * 1.05, -1.25, 0.2))],
                &[0.12, 0.15, 0.12],
                5,
            ),
            0.04,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.22, -1.48, 0.0)), ll.p(v(s * 0.6, -1.48, -0.27)), ll.p(v(s * 1.02, -1.22, 0.02))],
                &[0.1, 0.13, 0.1],
                5,
            ),
            0.05,
        ));
        ops.push(sub(ll.sphere(v(s * 0.57, -1.62, 0.1), cfg.pick(0.14, 0.17)), 0.02));
    }
    ops.push(add(limb(&[ll.p(v(0.0, -1.5, 0.3)), ll.p(v(0.0, -1.82, -0.32))], &[0.15, 0.24], 4), 0.12));
    ops.push(add(ll.ell(v(0.0, -1.66, -0.4), v(0.33, 0.22, 0.15), M3::ID), 0.08));
    // the gash: an arc from ear to ear, its ends cut up into the cheeks
    let arc = |t: f64, r: f64, dz: f64| ll.p(v(1.42 * t.sin(), 0.12 - r * t.cos(), -1.08 + 0.95 * t.sin().abs().powf(2.4) + dz));
    let tt = linspace(-1.18, 1.18, 13).collect::<Vec<_>>();
    let w = |t: f64| cfg.pick(0.2, 0.26) * (t * 1.15).cos().powf(0.7) + 0.07;
    ops.push(sub(
        limb(
            &tt.iter().copied().map(|t| arc(t, 1.66, 0.0)).collect::<Vec<_>>(),
            &tt.iter().copied().map(|t| w(t) * ll.s).collect::<Vec<_>>(),
            3,
        ),
        0.05,
    ));
    // gums
    ops.push(add(
        limb(
            &tt.iter().copied().map(|t| arc(t, 1.12, 0.0)).collect::<Vec<_>>(),
            &tt.iter().copied().map(|t| (w(t) + 0.12) * ll.s).collect::<Vec<_>>(),
            3,
        ),
        0.0,
    ));
    for i in 0..cfg.choose(11, 0) {
        let t = -0.9 + 1.8 * i as f64 / 10.0;
        for q in [-1.0, 1.0] {
            let o = w(t) * 0.52;
            ops.push(add(limb(&[arc(t, 1.38, q * (o + 0.1)), arc(t, 1.42, q * 0.07)], &[0.18, 0.14], 3), 0.02));
        }
    }
    if cfg.fdm {
        for t in [-0.75, -0.38, 0.0, 0.38, 0.75] {
            ops.push(add(limb(&[arc(t, 1.3, 0.35), arc(t, 1.35, -0.35)], &[0.26, 0.26], 3), 0.04));
        }
    }
    for q in [-1.0, 1.0] {
        // peeled lips
        ops.push(add(
            limb(
                &tt.iter().copied().map(|t| arc(t, 1.52 + 0.06 * (3.0 * t).cos(), q * (w(t) + 0.12))).collect::<Vec<_>>(),
                &(0..13).map(|i| if (i as f64 - 6.0).abs() > 5.0 { 0.12 } else { 0.18 }).collect::<Vec<_>>(),
                3,
            ),
            0.06,
        ));
    }
    f.apply_ops(&ops);
}

/// Straight fringe, long hair torn sideways by the wind.
fn hair(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let cap = move |p: V3| {
        let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = (ll.r.inv(q) / ll.s).0;
        let (px, py, pz) = (x / 1.86, (y - 0.42) / 2.08, (z - 0.55) / 1.92);
        let d = ((px * px + py * py + pz * pz).sqrt() - 1.0) * 1.9;
        let a = (y - 0.3).atan2(x);
        let d = d - cfg.pick(0.07, 0.06)
            * (cfg.pick(22.0, 16.0) * a + 1.2 * z).sin()
            * ((x.hypot(y - 0.3) - 0.45) / 0.7).clamp(0.0, 1.0);
        let fr = 0.66 + 0.1 * (9.0 * x + 1.0).sin(); // fringe
        let face = (z - fr).max((y + 0.15).max(x.abs() - 1.42 + 0.0 * z));
        smax(d * 0.75, -face * 0.7, 0.12) * ll.s
    };
    f.add(Func(cap, ll.c - V3::splat(3.0), ll.c + V3::splat(3.0)), 0.0);
    let r = cfg.pick(0.36, 0.56);
    // locks: (start on the head, reach to her left, back, fall)
    let rows = [
        [-1.5, 0.4, 0.2, 2.6, 2.2, 6.4],
        [-1.3, 1.4, 0.3, 4.0, 3.0, 6.8],
        [-0.6, 2.1, 0.3, 5.2, 3.0, 6.0],
        [0.2, 2.2, 0.4, 6.6, 2.8, 5.0],
        [0.9, 1.9, 0.6, 7.6, 2.2, 3.8],
        [1.4, 1.3, 0.8, 8.2, 1.4, 2.4],
        [1.6, 0.6, 0.6, 7.8, 0.8, 1.0],
        [0.4, 2.0, 1.3, 8.2, 2.4, 1.6],
        [-0.9, 1.9, 0.9, 6.0, 3.4, 4.0],
    ];
    for (i, [x, y, z, dx, dy, dz]) in rows.iter().copied().enumerate() {
        let p = ll.p(v(x, y, z));
        let pp = vec![
            ll.p(v(x * 0.7, y * 0.75, z + 0.7)),
            p,
            p + v(dx * 0.28, dy * 0.6, -dz * 0.42),
            p + v(dx * 0.64, dy * 0.95, -dz * 0.66 + 0.5 * (i as f64).sin()),
            p + v(dx, dy, -dz * 0.86 + 0.9 * (1.7 * i as f64).cos()),
        ];
        f.add(yokai::rod(cfg, &pp, &[0.6, 0.95, 0.9, 0.62, cfg.pick(0.29, 0.56)], 8), 0.12);
        let o = v(0.15, 0.3, 0.62);
        for q in cfg.choose(&[-1.0, 1.0][..], &[]).iter().copied() {
            f.add(
                yokai::rod(
                    cfg,
                    &[
                        pp[1] + o * q * 0.7,
                        pp[2] + o * q * 0.95,
                        pp[3] + o * q * 0.85,
                        pp[4] + o * q * 1.0 + v(0.4 * q, 0.0, 0.0),
                    ],
                    &[0.55, 0.5, 0.42, 0.29],
                    8,
                ),
                0.12,
            );
        }
    }
    for [s, k] in [[-1.0, 0.0], [1.0, 1.0]] {
        // locks in front of the ears
        f.add(
            yokai::rod(
                cfg,
                &[
                    ll.p(v(s * 1.45, -0.55, 1.0)),
                    ll.p(v(s * 1.68, -0.5, -0.4)),
                    ll.p(v(s * 1.6 + 0.3, -0.5, -1.9)),
                    ll.p(v(s * 1.6 + 1.2 + k, -0.6 + k, -3.0)),
                ],
                &[0.45, 0.4, r, cfg.pick(0.29, 0.56)],
                6,
            ),
            0.08,
        );
    }
}

/// Gauze mask swinging from the pinched loop.
fn mask(cfg: &Cfg, f: &mut Field) {
    let d = v(-0.45, -0.3, 0.8).unit();
    f.apply_ops(&robed::hand(cfg, WR_L, d, v(-0.75, -0.5, -0.5), [95.0, 70.0, 50.0, 35.0], 0.2, 1.12, 1.0));
    let p = WR_L + d * 1.6 + v(-0.55, -0.75, 0.1);
    let c = p + v(1.0, -1.5, -2.6);
    let mm = rot(-6.0, 14.0, 24.0);
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = (mm.inv(q)).0;
        let bow = -0.35 * (x * 0.9).cos() + 0.06 * z * z;
        let pleat = cfg.pick(0.11, 0.0) * (z * 6.5).sin();
        let g = (x.abs() - 1.65).max(z.abs() - 1.15);
        let rim = 0.1 * (-((g + 0.18) / 0.14).powi(2)).exp();
        smax(g, (y - bow - pleat).abs() - cfg.pick(0.34, 0.56) - rim, 0.12) * 0.8
    };
    f.add(Func(fn_, c - V3::splat(2.5), c + V3::splat(2.5)), 0.0);
    let e = |x: f64, z: f64| c + mm * v(x, 0.0, z);
    let r = cfg.pick(0.31, 0.56);
    f.add(yokai::rod(cfg, &[e(-1.5, 0.9), p + v(-0.55, -0.3, -0.6), p, p + v(0.5, 0.1, -0.5), e(-0.5, 1.0)], &[r, r], 5), 0.08);
    f.add(yokai::rod(cfg, &[e(1.5, 0.95), e(2.7, 0.7), e(2.9, -0.8), e(1.5, -0.95)], &[r, r], 6), 0.08);
}

fn street(cfg: &Cfg, rr: f64, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let rough = cfg.pick(0.05, 0.0);
    let (n1, n2) = (Noise2::new(1.3, seed), Noise2::new(0.45, seed + 1));
    let fn_ = move |p: V3| {
        let yy = p[1] + 0.08 * p[0]; // kerb line runs a little askew
        let fine = 0.05 * n1.at(p[0], p[1]) + rough * n2.at(p[0], p[1]);
        let road = 0.12 + fine + 0.1 * n1.at(p[0] * 2.1, p[1] * 2.1).clamp(0.0, 1.0);
        let gx = (modulo((p[0] + 1.2) / 5.2, 1.0) - 0.5).abs() * 5.2;
        let gy = (modulo((yy + 0.2) / 4.6, 1.0) - 0.5).abs() * 4.6;
        let joint = (1.0 - (2.6 - gx).min(2.3 - gy) / 0.16).clamp(0.0, 1.0);
        let pave = KERB + 0.6 * fine - 0.3 * joint;
        let kj = (modulo((p[0] + 3.4) / 6.0, 1.0) - 0.5).abs() * 6.0;
        let kerb = KERB + 0.12 + 0.5 * fine - 0.3 * (1.0 - (3.0 - kj) / 0.16).clamp(0.0, 1.0);
        let h = if yy > 0.55 { pave } else { kerb };
        let t = ((yy + 0.75) / 0.3).clamp(0.0, 1.0);
        let h = if yy > 0.3 { if yy < 0.5 { KERB - 0.22 } else { h } } else { road + (h - road) * t };
        let q = ((rr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.5).clamp(0.0, 1.0);
        (p[2] - h * q) * 0.6
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.9))
}

/// Cast-iron street lamp, its neck bent over her.
fn lamp(cfg: &Cfg, g: &mut Field) {
    let (x, y) = (-6.4, 7.0);
    let b = v(x, y, KERB);
    g.add(Cone(b - v(0.0, 0.0, 0.3), b + v(0.0, 0.0, 0.7), 1.5, 1.35), 0.05);
    g.add(Cone(b + v(0.0, 0.0, 0.6), b + v(0.0, 0.0, 3.4), 1.05, 0.72), 0.12);
    for j in 0..cfg.choose(8, 0) {
        let t = j as f64 * PI / 4.0;
        let o = v(t.cos(), t.sin(), 0.0);
        g.add(yokai::rod(cfg, &[b + o * 1.0 + v(0.0, 0.0, 1.0), b + o * 0.75 + v(0.0, 0.0, 3.1)], &[0.24, 0.2], 3), 0.06);
    }
    for [z, r] in [[0.95, 1.05], [3.5, 0.72], [4.0, 0.6], [12.6, 0.52]] {
        g.add(Ring(b + v(0.0, 0.0, z), UP, r, 0.3), 0.06);
    }
    let pp = vec![
        b + v(0.0, 0.0, 3.0),
        b + v(0.0, 0.0, 13.0),
        b + v(0.1, -0.1, 18.0),
        b + v(0.6, -0.6, 21.0),
        b + v(1.9, -1.6, 22.2),
        b + v(3.3, -2.6, 21.4),
        b + v(3.7, -2.9, 20.4),
    ];
    g.add(yokai::rod(cfg, &pp, &[0.58, 0.55, 0.5, 0.48, 0.46, 0.46, 0.46], 7), 0.08);
    // scroll
    g.add(
        yokai::rod(
            cfg,
            &[
                b + v(0.0, 0.0, 17.0),
                b + v(1.2, -0.9, 17.8),
                b + v(1.9, -1.45, 19.4),
                b + v(1.3, -1.0, 20.5),
                b + v(0.75, -0.6, 19.8),
            ],
            &[0.38, 0.38],
            6,
        ),
        0.08,
    );
    let c = pp[pp.len() - 1];
    g.add(Cone(c + v(0.0, 0.0, 0.4), c - v(0.0, 0.0, 0.6), 0.6, 0.75), 0.08);
    g.add(Cone(c - v(0.0, 0.0, 0.6), c - v(0.0, 0.0, 1.5), 0.8, 1.75), 0.05);
    g.add(Ring(c - v(0.0, 0.0, 1.6), UP, 1.75, cfg.pick(0.34, 0.6)), 0.08);
    g.add(Sphere(c - v(0.0, 0.0, 1.75), cfg.pick(1.2, 1.45)), 0.05);
    // enamel street sign on the post
    let s = b + v(0.35, -0.85, 7.6);
    let mm = rot(0.0, 4.0, 20.0);
    g.add(Cuboid(s, v(1.0, cfg.pick(0.42, 0.58), 2.1), 0.12, mm), 0.05);
    if !cfg.fdm {
        for [z, hw] in [[1.2, 0.5], [0.45, 0.35], [-0.3, 0.55], [-1.05, 0.4]] {
            let q = s + mm * v(0.0, -0.45, z);
            g.sub(Cuboid(q, v(hw, 0.12, 0.09), 0.02, mm), 0.03);
            g.sub(Cuboid(q - mm * v(0.1, 0.0, 0.2), v(0.09, 0.12, 0.28), 0.02, mm), 0.03);
        }
    }
}

/// School satchel, shoe and candies, and the gutter grating.
fn dropped(cfg: &Cfg, g: &mut Field) {
    let ss = Local { c: v(6.7, -5.5, 1.35), r: rot(-14.0, 8.0, -32.0), s: 1.0 };
    g.add(ss.cuboid(v(0.0, 0.0, 0.0), v(1.95, 1.25, 1.5), 0.4, M3::ID), 0.08);
    let flap = vec![ss.p(v(0.0, 1.2, 1.2)), ss.p(v(0.0, 0.2, 1.75)), ss.p(v(0.0, -1.1, 2.15)), ss.p(v(0.0, -2.4, 1.75))];
    let ux = ss.r * v(1.95, 0.0, 0.0);
    let fl = |u: f64, vv: f64| {
        let t = u * 3.0;
        let i = (t as usize).min(2);
        flap[i] + (flap[i + 1] - flap[i]) * (t - i as f64) + ux * (2.0 * vv - 1.0)
    };
    g.add(Cloth::new(fl, cfg.pick(0.36, 0.56), 7.0), 0.1);
    for s in [-1.0, 1.0] {
        // straps
        g.add(
            yokai::rod(
                cfg,
                &[
                    ss.p(v(s * 0.9, 1.2, 1.2)),
                    ss.p(v(s * 1.3, 2.3, 0.9)),
                    ss.p(v(s * 1.4, 2.9, -0.4)),
                    ss.p(v(s * 1.1, 1.6, -1.1)),
                ],
                &[0.42, 0.42],
                6,
            ),
            0.08,
        );
    }
    g.add(ss.cuboid(v(0.0, -1.25, 0.2), v(0.42, 0.3, 0.55), 0.1, M3::ID), 0.05); // clasp
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            g.add(yokai::rod(cfg, &[ss.p(v(s * 1.6, -1.25, -1.1)), ss.p(v(s * 1.6, -1.25, 1.0))], &[0.16, 0.16], 2), 0.06);
        }
    }
    // candies: some still in their twisted wrappers
    for (i, V3([x, y, a])) in [
        v(3.6_f64, -8.4_f64, 20.0_f64),
        v(1.6, -9.6, 100.0),
        v(5.2, -9.0, 60.0),
        v(0.9, -7.9, 150.0),
        v(-3.6, -9.4, 40.0),
        v(3.1, -10.6, 170.0),
    ]
    .into_iter()
    .enumerate()
    {
        let p = lay(g, x, y, 0.32, 9.0);
        g.add(Sphere(p, 0.58), 0.05);
        if i % 2 == 0 || cfg.fdm {
            let o = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
            let vv = v(0.0, 0.0, 1.0).cross(o);
            for q in [-1.0, 1.0] {
                for h in cfg.choose(&[-0.35, 0.35][..], &[0.0]).iter().copied() {
                    g.add(
                        yokai::rod(
                            cfg,
                            &[p + o * q * 0.45, p + o * q * 1.2 + vv * h - v(0.0, 0.0, 0.12)],
                            &[0.3, cfg.pick(0.3, 0.56)],
                            3,
                        ),
                        0.05,
                    );
                }
            }
        }
    }
    // the child's shoe on its side
    let ff = Local { c: lay(g, -5.9, -6.9, 0.55, 9.0), r: rot(8.0, 24.0, 205.0), s: 1.0 };
    g.add(
        yokai::rod(cfg, &[ff.p(v(0.0, 1.0, 0.05)), ff.p(v(0.0, -0.1, 0.0)), ff.p(v(0.0, -1.1, -0.1))], &[0.72, 0.62, 0.72], 5),
        0.05,
    );
    g.add(ff.ell(v(0.0, 1.0, 0.45), v(0.72, 0.75, 0.5), M3::ID), 0.1);
    g.sub(ff.ell(v(0.0, 0.75, 0.85), v(0.38, 0.75, 0.55), M3::ID), 0.06);
    g.add(
        yokai::rod(
            cfg,
            &[ff.p(v(-0.7, 0.0, 0.2)), ff.p(v(0.0, -0.1, 0.72)), ff.p(v(0.7, 0.0, 0.2))],
            &vec![cfg.pick(0.28, 0.56); 2],
            5,
        ),
        0.05,
    );
    // grating
    let c = v(-8.4, -3.0, 0.15);
    g.add(Cuboid(c, v(2.0, 1.35, 0.32), 0.1, rot(0.0, 0.0, -5.0)), 0.05);
    for i in 0..cfg.choose(4, 2) {
        g.sub(
            Cuboid(
                c + v(cfg.pick(-1.35, -1.2) + cfg.pick(0.9, 2.1) * i as f64, 0.0, 0.45),
                v(0.15, 0.95, 0.5),
                0.05,
                rot(0.0, 0.0, -5.0),
            ),
            0.03,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4343;
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 31.0, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 26.0, 0.088);
    g.add(street(cfg, r_top, seed), 0.0);
    lamp(cfg, &mut g);
    dropped(cfg, &mut g);
    coat(cfg, &mut f);
    legs(cfg, &mut f);
    head(cfg, &mut f);
    hair(cfg, &mut f);
    shears(cfg, &mut f);
    mask(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.4, 2.45))[2];
    figure(m, &[("head_top", head_top)])
}
