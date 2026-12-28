//! Yamauba, Medium, 25 mm base: the mountain hag of Japanese folklore, who feeds lost travellers at her lonely hut and then eats
//! them. This is the hag of the tale "The Ox-driver and the Yamauba": on the pass she demands his salted mackerel, one after
//! another, then the ox, and then the driver.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Drape, lay, on};
use crate::kits::robed::{self, Folds};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const TOP: f64 = 4.3;
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -5.0, 15.9), r: rot(4.0, -9.0, 6.0), s: 1.28 });
static CHEST: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -1.7, 12.0), r: rot(38.0, 0.0, 0.0), s: 1.0 });
const SH_R: V3 = v(-2.7, -1.9, 13.4);
const EL_R: V3 = v(-6.3, -0.4, 13.7);
const HD_R: V3 = v(-7.0, -2.0, 17.6);
const SH_L: V3 = v(2.7, -1.9, 13.2);
const EL_L: V3 = v(6.2, -2.4, 11.4);
const HD_L: V3 = v(6.6, -6.3, 13.0);
static KNIFE: LazyLock<V3> = LazyLock::new(|| v(0.28, -0.35, 1.0).unit());
const KN_R: V3 = v(-4.0, -3.4, 9.6);
const KN_L: V3 = v(4.0, -2.6, 9.3);
static SKULL: LazyLock<Local> = LazyLock::new(|| Local { c: v(-3.3, -6.2, 3.65), r: rot(-14.0, 6.0, -10.0), s: 1.0 });
fn body(cfg: &Cfg, f: &mut Field) {
    robed::leg(cfg, f, [v(-1.4, 1.4, 7.6), KN_R, v(-2.9, -3.6, TOP + 2.2)], v(-0.2, -1.0, 0.0), TOP + 0.95, 1.05, 0.95);
    robed::leg(cfg, f, [v(1.4, 1.4, 7.6), KN_L, v(3.3, -2.0, TOP + 1.2)], v(0.3, -1.0, 0.0), TOP + 0.05, 1.05, 0.95);
    let cc = &*CHEST;
    f.add(
        limb(&[v(0.0, 1.6, 7.6), v(0.0, 0.9, 9.8), cc.p(v(0.0, 0.3, 0.0)), cc.p(v(0.0, 0.3, 1.8))], &[2.0, 1.75, 2.0, 1.5], 7),
        0.3,
    );
    f.add(cc.ell(v(0.0, 0.2, 0.3), v(2.2, 1.55, 2.0), M3::ID), 0.4);
    f.add(limb(&[SH_R, cc.p(v(0.0, 0.7, 1.9)), SH_L], &[1.0, 1.3, 1.0], 6), 0.4);
    f.add(limb(&[cc.p(v(0.0, 0.4, 1.7)), HEAD.p(v(0.0, 0.8, -0.7))], &[1.0, 0.92], 4), 0.3);
    for s in [-1.0, 1.0] {
        f.add(limb(&[cc.p(v(s * 0.4, -1.0, 1.7)), HEAD.p(v(s * 0.8, 0.2, -0.9))], &[0.32, 0.32], 3), 0.15);
        f.add(
            limb(&[cc.p(v(s * 0.25, -1.3, 1.65)), cc.p(v(s * 1.4, -1.0, 2.0)), cc.p(v(s * 2.5, -0.1, 1.9))], &vec![0.34; 3], 5),
            0.15,
        );
    }
    for i in 0..cfg.choose(3, 2) {
        // breastbone and ribs in the open neck
        let z = 1.05 - 0.6 * i as f64;
        for s in [-1.0, 1.0] {
            let pp = [[0.12, -0.1], [0.6, 0.0], [1.1, 0.1]]
                .into_iter()
                .map(|[a, e]| on(f, cc.p(v(0.0, 0.0, z)), cc.r * v(s * a, -1.0, e), 0.0, 2.8))
                .collect::<Vec<_>>();
            f.add(limb(&pp, &vec![cfg.pick(0.27, 0.56); 2], 5), 0.14);
        }
    }
}

fn kimono(cfg: &Cfg, f: &mut Field) {
    // sleeves of the skirt over the thighs, torn off below the knees
    for (pp, sd) in [
        (vec![v(-1.0, 1.4, 8.2), v(-2.6, -0.9, 9.0), KN_R + v(0.1, 0.1, 0.0), v(-3.8, -4.0, 8.0)], 1.0),
        (vec![v(1.0, 1.4, 8.2), v(2.6, -0.4, 8.8), KN_L + v(0.0, 0.1, 0.0), v(3.9, -3.0, 7.7)], 4.0),
    ] {
        let d = (pp[3] - pp[2]).unit();
        f.add(
            robed::folded(
                &pp,
                &[1.9, 1.85, 1.65, 1.95],
                &[0.05, 0.14, 0.12, 0.2],
                9,
                Folds { n: 7.0, twist: 0.5, seed: sd, soft: 0.25 },
            ),
            0.3,
        );
        robed::open_end(cfg, f, pp[3] + d * 0.1, d, 1.75, 0.6, 0.6, sd, cfg.pick(1.2, 1.4));
    }
}

fn kimono2(cfg: &Cfg, f: &mut Field) {
    let half = cfg.pick(0.4, 0.58);
    let cc = &*CHEST;
    // back and sides
    f.add(
        robed::robe(
            &[[6.6, 0.0, 1.9, 2.9, 2.2], [8.4, 0.0, 1.3, 2.5, 2.1], [10.0, 0.0, 0.5, 2.15, 2.0]],
            9.0,
            &[[6.0, 0.25], [10.0, 0.08]],
            0.0,
            1.0,
            0.0,
        ),
        0.3,
    );
    f.add(
        yokai::cloth(
            cfg,
            &[v(-2.9, -2.3, 14.2), v(-1.5, -0.6, 14.9), v(1.5, -0.6, 14.9), v(2.9, -2.3, 14.2)],
            &[v(-2.2, -0.6, 9.4), v(-1.1, 2.6, 9.4), v(1.1, 2.6, 9.4), v(2.2, -0.6, 9.4)],
            &Drape { wave: 0.25, n: 4.0, rag: 0.0, seed: 0.7, belly: 0.35, out: v(0.0, 0.8, 0.6), size: 11.0, half: Some(half) },
        ),
        0.25,
    );
    for s in [-1.0, 1.0] {
        // crossed fronts, gaping
        f.add(
            yokai::cloth(
                cfg,
                &[v(s * 1.2, -1.8, 14.9), v(s * 2.7, -2.7, 14.0)],
                &[v(-s * 0.3, -1.75, 9.5), v(s * 2.2, -0.7, 9.5)],
                &Drape {
                    wave: 0.12,
                    n: 1.5,
                    rag: 0.0,
                    seed: s,
                    belly: 0.55,
                    out: v(0.0, -1.0, 0.1),
                    size: 9.0,
                    half: Some(half),
                },
            ),
            0.18,
        );
        let pp = vec![v(s * 0.7, -0.4, 15.2), v(s * 1.25, -2.4, 14.8), cc.p(v(s * 0.95, -1.95, 0.3)), v(-s * 0.35, -2.15, 9.9)];
        f.add(yokai::rod(cfg, &pp, &vec![0.42; 2], 7), 0.12);
    }
    // apron of cloth sagging between the knees, tails over the back of the crag
    f.add(
        yokai::cloth(
            cfg,
            &[KN_R + v(0.7, 0.4, 0.9), v(-1.2, -1.4, 9.0), v(1.2, -1.2, 9.0), KN_L + v(-0.7, 0.3, 0.9)],
            &[v(-2.4, -4.2, 6.7), v(-0.9, -3.6, 5.0), v(1.0, -3.4, 4.8), v(2.4, -3.4, 6.4)],
            &Drape { wave: 0.35, n: 3.0, rag: 0.8, seed: 0.4, belly: -0.2, out: v(0.0, -1.0, 0.0), size: 10.0, half: Some(half) },
        ),
        0.2,
    );
    f.add(
        yokai::cloth(
            cfg,
            &[v(-2.3, 2.4, 8.4), v(0.0, 3.6, 8.4), v(2.3, 2.4, 8.4)],
            &[v(-4.2, 6.6, 3.0), v(0.0, 8.0, 2.2), v(4.4, 6.4, 3.2)],
            &Drape { wave: 0.5, n: 3.0, rag: 1.0, seed: 1.3, belly: 0.8, out: v(0.0, 1.0, 0.6), size: 11.0, half: Some(half) },
        ),
        0.25,
    );
    // straw-rope sash
    for dz in [0.0, 0.66] {
        f.add(
            yokai::rod(
                cfg,
                &linspace(0.0, 2.0 * PI, 15)
                    .map(|t| v(2.3 * t.cos(), 0.75 - 0.35 * dz + 2.2 * t.sin(), 9.3 + dz + 0.35 * t.sin()))
                    .collect::<Vec<_>>(),
                &[0.44, 0.44],
                4,
            ),
            0.05,
        );
    }
    if !cfg.fdm {
        for j in 0..26 {
            // lay of the rope
            let t = 2.0 * PI * j as f64 / 26.0;
            let p = v(2.68 * t.cos(), 0.6 + 2.58 * t.sin(), 9.62 + 0.35 * t.sin());
            f.sub(
                limb(
                    &[
                        p + v(0.0, 0.0, 0.7) + v(-t.sin(), t.cos(), 0.0) * 0.22,
                        p - v(0.0, 0.0, 0.6) - v(-t.sin(), t.cos(), 0.0) * 0.22,
                    ],
                    &[0.06, 0.06],
                    2,
                ),
                0.08,
            );
        }
    }
    // gourd at her hip
    let g = v(3.0, 1.7, 8.9);
    f.add(yokai::rod(cfg, &[g + v(-0.6, -0.4, 0.6), g], &[0.36, 0.36], 3), 0.05);
    f.add(yokai::rod(cfg, &[g, g + v(0.3, 0.2, -0.7)], &[0.42, 0.45], 3), 0.05);
    f.add(Sphere(g + v(0.45, 0.3, -1.2), 0.75), 0.12);
    f.add(Sphere(g + v(0.7, 0.45, -2.4), 1.05), 0.18);
}

fn sleeve(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, hd: V3, seed: f64, drop: &[V3]) {
    let d = (hd - el).unit();
    let m = el + d * 0.6;
    f.add(
        robed::folded(
            &[sh, (sh + el) / 2.0, el, m],
            &[1.25, 1.35, 1.55, 1.8],
            &[0.05, 0.12, 0.2, 0.2],
            8,
            Folds { n: 6.0, twist: 0.5, seed: seed, soft: 0.25 },
        ),
        0.25,
    );
    robed::open_end(cfg, f, m - d * 0.05, d, 1.7, 0.7, 0.4, seed, cfg.pick(1.2, 1.4));
    f.add(
        yokai::cloth(
            cfg,
            &[(sh + el) / 2.0 + v(0.0, 0.1, -0.8), el + v(0.0, 0.1, -1.0), el + d * 0.5 + v(0.0, 0.0, -0.9)],
            drop,
            &Drape {
                wave: 0.3,
                n: 1.5,
                rag: 1.2,
                seed: seed,
                belly: 0.3,
                out: v(0.2, 1.0, 0.0),
                half: Some(cfg.pick(0.4, 0.58)),
                ..Drape::default()
            },
        ),
        0.25,
    );
}

/// Long nails standing out from the curled fingers.
fn claws_on_fist(cfg: &Cfg, f: &mut Field, hd: V3, ax: V3, out: V3) {
    let ax = ax.unit();
    let out = (out - ax * out.dot(ax)).unit();
    let t = ax.cross(out);
    for i in 0..cfg.choose(4, 0) {
        let c = hd + ax * (i as f64 - 1.5) * 0.5 + (out * 3.7_f64.cos() + t * 3.7_f64.sin()) * 0.66;
        f.add(limb(&[c, c + out * 0.35 - t * 0.35, c + out * 0.75 - t * 0.35], &[0.32, 0.31, 0.29], 3), 0.06);
    }
}

/// Broad single-edged blade with a square tang wrapped in cord.
fn knife(cfg: &Cfg, f: &mut Field) {
    let d = *KNIFE;
    let n = (v(0.35, 0.93, 0.0) - d * v(0.35, 0.93, 0.0).dot(d)).unit();
    let vv = n.cross(d);
    let r = cfg.r_haft(0.46);
    f.add(Cone(HD_R - d * 1.7, HD_R + d * 1.6, r, r), 0.05);
    f.add(Sphere(HD_R - d * 1.8, 0.62), 0.05);
    f.add(Ring(HD_R + d * 1.55, d.unit(), 0.42, 0.3), 0.05);
    let c = HD_R + d * 1.6;
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, b, w] = [d, vv, n].map(|k| k[0] * q[0] + k[1] * q[1] + k[2] * q[2]);
        let t = (a / 6.4).clamp(0.0, 1.0);
        let back = -0.62 - 0.12 * t;
        let edge = 0.75 + 0.95 * t.powf(0.8);
        let mut g =
            smax(smax(b - edge, back - b, 0.06), (a - 6.4 + 0.55 * (back + 1.6 - b).clamp(0.0, 3.0) * 0.6).max(-a - 0.3), 0.12);
        for [a0, r0] in [[2.1, 0.3], [4.4, 0.36]] {
            // nicks
            g = g.max(cfg.pick(1.0, 0.0) * (r0 - (a - a0).hypot(b - edge - 0.08)) + (cfg.pick(1.0, 0.0) - 1.0) * 9.0);
        }
        let half = cfg.pick(0.42, 0.62) - cfg.pick(0.08, 0.03) * ((b - edge + 0.9) / 0.9).clamp(0.0, 1.0);
        smax(g * 0.85, w.abs() - half, 0.08) * 0.9
    };
    f.add(Func(fn_, c.min(c + d * 6.6) - V3::splat(2.4), c.max(c + d * 6.6) + V3::splat(2.4)), 0.03);
    yokai::fist(cfg, f, HD_R, d, v(-0.7, 0.75, 0.0), r, 1.0);
    claws_on_fist(cfg, f, HD_R, d, v(-0.7, 0.75, 0.0));
}

/// Mackerel hanging from its tail at `tail`, head along d, flank facing n.
fn fish(cfg: &Cfg, f: &mut Field, tail: V3, d: V3, n: V3, ll: f64, bite: bool, k: f64) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let vv = n.cross(d); // toward the back
    let ff = Local { c: tail, r: M3([vv, n, d]), s: ll / 6.0 };
    f.add(ff.ell(v(0.0, 0.0, 3.55), v(1.02, 0.7, 2.3), M3::ID), k);
    f.add(yokai::rod(cfg, &[ff.p(v(0.0, 0.0, 0.6)), ff.p(v(0.0, 0.0, 1.6)), ff.p(v(0.0, 0.0, 3.0))], &[0.4, 0.5, 0.72], 4), 0.2);
    f.add(
        yokai::rod(cfg, &[ff.p(v(0.0, 0.0, 4.4)), ff.p(v(0.02, 0.0, 5.4)), ff.p(v(0.05, 0.0, 5.95))], &[0.72, 0.55, 0.36], 4),
        0.2,
    );
    for s in [-1.0, 1.0] {
        f.add(
            yokai::rod(
                cfg,
                &[ff.p(v(0.0, 0.0, 0.7)), ff.p(v(s * 0.6, 0.0, -0.1)), ff.p(v(s * 1.15, 0.0, -0.8))],
                &[0.36, cfg.pick(0.38, 0.56), cfg.pick(0.3, 0.56)],
                4,
            ),
            0.08,
        );
    }
    f.add(yokai::rod(cfg, &[ff.p(v(0.75, 0.0, 3.0)), ff.p(v(1.3, 0.0, 2.7))], &[0.42, cfg.pick(0.3, 0.56)], 3), 0.1);
    if !cfg.fdm {
        for [z, x] in [[1.9, 0.62], [1.9, -0.6]] {
            // finlets
            f.add(yokai::rod(cfg, &[ff.p(v(x * 0.6, 0.0, z)), ff.p(v(x * 1.25, 0.0, z - 0.3))], &[0.32, 0.27], 3), 0.06);
        }
        for s in [-1.0, 1.0] {
            f.sub(Ring(ff.p(v(0.0, s * 0.95, 5.1)), n.unit(), 0.24 * ff.s, 0.07), 0.03); // eye
            // gill
            f.sub(
                limb(
                    &[ff.p(v(0.75, s * 0.42, 4.55)), ff.p(v(0.1, s * 0.78, 4.3)), ff.p(v(-0.75, s * 0.42, 4.55))],
                    &[0.08, 0.1, 0.08],
                    5,
                ),
                0.05,
            );
            for i in 0..5 {
                // stripes of the back
                let z = 1.9 + 0.5 * i as f64;
                f.sub(
                    limb(
                        &[ff.p(v(0.95, s * 0.4, z)), ff.p(v(0.55, s * 0.72, z + 0.18)), ff.p(v(0.2, s * 0.8, z - 0.05))],
                        &[0.09, 0.09, 0.05],
                        4,
                    ),
                    0.05,
                );
            }
        }
    }
    if bite {
        let c = ff.p(v(-1.25, 0.0, 3.4));
        f.sub(Sphere(c, 1.0), 0.03);
        for a in cfg.choose(&[-0.9_f64, -0.3, 0.3, 0.9][..], &[]).iter().copied() {
            f.sub(
                limb(
                    &[c + (vv * a.cos() + d * a.sin()) * 1.0 + n * 1.3, c + (vv * a.cos() + d * a.sin()) * 1.0 - n * 1.3],
                    &[0.2, 0.2],
                    2,
                ),
                0.03,
            );
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &*HEAD;
    let mut ops = Vec::new();
    ops.push(add(ll.ell(v(0.0, 0.35, 0.6), v(1.5, 1.7, 1.5), M3::ID), 0.2));
    ops.push(add(ll.ell(v(0.0, -0.45, -0.45), v(1.3, 1.25, 1.2), M3::ID), 0.4));
    ops.push(add(
        limb(
            &[
                ll.p(v(-1.25, 0.1, -0.6)),
                ll.p(v(-0.9, -0.95, -1.75)),
                ll.p(v(0.0, -1.75, -2.1)),
                ll.p(v(0.9, -0.95, -1.75)),
                ll.p(v(1.25, 0.1, -0.6)),
            ],
            &[0.42, 0.44, 0.5, 0.44, 0.42],
            6,
        ),
        0.25,
    ));
    ops.push(add(ll.ell(v(0.0, -0.5, -1.5), v(0.95, 0.95, 0.7), M3::ID), 0.3));
    ops.push(add(ll.ell(v(0.05, -2.0, -2.2), v(0.36, 0.4, 0.36), M3::ID), 0.2)); // jutting chin
    // mouth split to the ears
    ops.push(sub(ll.ell(v(0.0, -1.35, -1.15), v(0.85, cfg.pick(0.95, 0.6), cfg.pick(0.52, 0.42)), M3::ID), cfg.pick(0.08, 0.2)));
    for s in [-1.0, 1.0] {
        ops.push(sub(
            limb(
                &[ll.p(v(s * 0.5, -1.75, -1.15)), ll.p(v(s * 1.1, -1.25, -0.95)), ll.p(v(s * 1.6, -0.4, -0.42))],
                &[cfg.pick(0.5, 0.36), cfg.pick(0.4, 0.3), 0.16],
                6,
            ),
            cfg.pick(0.06, 0.15),
        ));
        // upper lip
        ops.push(add(
            limb(
                &[
                    ll.p(v(0.0, -1.78, -0.6)),
                    ll.p(v(s * 0.75, -1.5, -0.62)),
                    ll.p(v(s * 1.3, -0.75, -0.42)),
                    ll.p(v(s * 1.5, -0.2, -0.12)),
                ],
                &[cfg.pick(0.28, 0.42), cfg.pick(0.28, 0.4), 0.26, 0.22],
                6,
            ),
            cfg.pick(0.14, 0.3),
        ));
        ops.push(sub(ll.ell(v(s * 0.62, -1.55, 0.3), v(0.44, 0.42, 0.36), M3::ID), 0.14));
        ops.push(add(ll.sphere(v(s * 0.62, -1.14, 0.28), 0.4), 0.0));
        ops.push(sub(ll.sphere(v(s * 0.58, -1.62, 0.26), cfg.pick(0.16, 0.2)), 0.02));
        // bag
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.2, -1.45, 0.05)), ll.p(v(s * 0.62, -1.46, -0.12)), ll.p(v(s * 1.05, -1.1, 0.12))],
                &[0.13, 0.17, 0.12],
                5,
            ),
            0.06,
        ));
        // brow
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.12, -1.68, 0.55)), ll.p(v(s * 0.6, -1.62, 0.78)), ll.p(v(s * 1.25, -0.95, 0.95))],
                &[0.3, 0.31, 0.2],
                6,
            ),
            0.12,
        ));
        ops.push(add(ll.ell(v(s * 1.1, -0.9, 0.0), v(0.42, 0.45, 0.32), M3::ID), 0.18)); // cheekbone
        // ear
        ops.push(add(
            limb(
                &[ll.p(v(s * 1.5, 0.3, 0.55)), ll.p(v(s * 1.85, 0.35, 0.2)), ll.p(v(s * 1.7, 0.15, -0.9))],
                &[0.42, 0.4, 0.32],
                6,
            ),
            0.12,
        ));
        if !cfg.fdm {
            ops.push(sub(
                limb(
                    &[ll.p(v(s * 0.35, -1.85, -0.2)), ll.p(v(s * 0.8, -1.5, -0.32)), ll.p(v(s * 1.3, -0.95, -0.25))],
                    &[0.07, 0.09, 0.05],
                    5,
                ),
                0.06,
            ));
            ops.push(sub(limb(&[ll.p(v(s * 0.12, -1.95, 0.75)), ll.p(v(s * 0.16, -1.8, 1.05))], &[0.08, 0.05], 3), 0.05));
        }
    }
    // hooked nose
    ops.push(add(
        limb(
            &[ll.p(v(0.0, -1.6, 0.5)), ll.p(v(0.03, -2.2, 0.08)), ll.p(v(0.02, -2.4, -0.42))],
            &[0.2, cfg.pick(0.32, 0.5), cfg.pick(0.31, 0.52)],
            6,
        ),
        0.12,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(ll.sphere(v(s * 0.26, -1.95, -0.28), 0.23), 0.08));
    }
    if !cfg.fdm {
        ops.push(add(ll.sphere(v(0.28, -2.15, 0.2), 0.2), 0.05)); // wart
        for z in [1.15_f64, 1.45] {
            let y = -1.7 * (1.0 - ((z - 0.6) / 1.5).powi(2)).max(0.0).sqrt() + 0.35;
            ops.push(sub(
                limb(
                    &[ll.p(v(-0.8, y + 0.25, z - 0.1)), ll.p(v(0.0, y, z + 0.05)), ll.p(v(0.8, y + 0.25, z - 0.1))],
                    &[0.05, 0.09, 0.05],
                    5,
                ),
                0.06,
            ));
        }
    }
    // tongue and the last teeth
    ops.push(add(
        limb(
            &[ll.p(v(0.1, -0.5, -1.35)), ll.p(v(0.2, -1.5, -1.3)), ll.p(v(0.42, -2.2, -1.6)), ll.p(v(0.5, -2.35, -2.3))],
            &[0.46, cfg.pick(0.44, 0.56), cfg.pick(0.4, 0.56), cfg.pick(0.3, 0.56)],
            6,
        ),
        0.06,
    ));
    for [x, y, z, dz] in cfg
        .choose(
            &[
                [-0.7, -1.45, -0.68, -0.62],
                [-0.25, -1.62, -0.68, -0.4],
                [0.32, -1.6, -0.68, -0.38],
                [0.85, -1.35, -0.65, -0.55],
                [-0.95, -1.2, -1.6, 0.6],
                [-0.42, -1.6, -1.75, 0.5],
                [0.98, -1.15, -1.6, 0.5],
            ][..],
            &[[-0.6, -1.45, -0.7, -0.5]],
        )
        .iter()
        .copied()
    {
        ops.push(add(ll.cone(v(x, y, z), v(x, y - 0.02, z + dz), cfg.pick(0.27, 0.56), cfg.pick(0.22, 0.56)), 0.06));
    }
    f.apply_ops(&ops);
}

/// Small snake's head on the end of a lock.
fn snake(cfg: &Cfg, f: &mut Field, p: V3, d: V3, up: V3) {
    let d = d.unit();
    let u = (up - d * up.dot(d)).unit();
    let ss = Local { c: p, r: M3([d.cross(u), d, u]), s: 1.0 };
    f.add(ss.ell(v(0.0, 0.5, 0.05), v(0.72, 0.85, 0.46), M3::ID), 0.12);
    f.add(ss.ell(v(0.0, 1.2, 0.12), v(0.46, 0.62, 0.34), M3::ID), 0.12);
    f.add(limb(&[ss.p(v(0.0, 0.5, -0.25)), ss.p(v(0.0, 1.45, cfg.pick(-0.55, -0.35)))], &[0.42, 0.3], 3), 0.05);
    if !cfg.fdm {
        f.sub(ss.ell(v(0.0, 1.6, -0.2), v(0.7, 0.75, 0.08), rot(-14.0, 0.0, 0.0)), 0.03);
    }
    for s in [-1.0, 1.0] {
        f.add(ss.sphere(v(s * 0.44, 0.75, 0.36), 0.24), 0.03);
    }
}

/// Mane on end: a comb of locks fanned round the back of the head, tips curling.
fn hair(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = &*HEAD;
    f.add(ll.ell(v(0.0, 0.75, 0.75), v(1.75, 1.6, 1.65), M3::ID), 0.15);
    let rows = cfg.choose(
        &[(100.0, 11, 0.35, 5.0), (92.0, 9, 1.1, 6.2), (75.0, 7, 1.8, 6.6)][..],
        &[(98.0, 7, 0.45, 4.8), (80.0, 5, 1.5, 6.0)],
    );
    for (row, &(a1, m, back, ln)) in rows.iter().enumerate() {
        for i in 0..m {
            let a: f64 = (-a1 + 2.0 * a1 * i as f64 / (m - 1) as f64 + rng.uniform(-5.0, 5.0)).to_radians();
            let o = v(a.sin(), 0.0, a.cos());
            let l = ln * rng.uniform(0.75, 1.1) * (if a.abs() < 0.35 { 0.72 } else { 1.0 });
            let b = 0.35 + 0.55 * back;
            let side = o.cross(v(0.0, 1.0, 0.0)) * (if i % 2 == 1 { 1.0 } else { -1.0 });
            let snake_headed = row == 1 && cfg.choose(&[1, 4, 7][..], &[0, 4]).contains(&i);
            let mut pp = vec![
                ll.p(o * 1.05 + v(0.0, back - 0.45, 0.6)),
                ll.p(o * 1.75 + v(0.0, back, 0.6)),
                ll.p(o * (1.7 + l * 0.32) + v(0.0, back + b * 0.8, 0.5) + side * 0.12),
                ll.p(o * (1.7 + l * 0.55) + v(0.0, back + b * 1.7, 0.25) - side * 0.2),
            ];
            pp.push(pp[pp.len() - 1] + (pp[pp.len() - 1] - pp[pp.len() - 2]) * 0.8 + side * 0.45 + v(0.0, 0.0, -0.25));
            for q in 1..5 {
                // keep inside the base's column
                let r = pp[q][0].hypot(pp[q][1]);
                if r > 11.4 {
                    pp[q] = v(pp[q][0] * 11.4 / r, pp[q][1] * 11.4 / r, pp[q][2]);
                }
            }
            let tip = if !snake_headed { cfg.pick(0.29, 0.56) } else { 0.42 };
            f.add(yokai::rod(cfg, &pp, &[0.8, 1.0, 0.86, 0.58, tip], 8), 0.12);
            if !cfg.fdm {
                for s in [-1.0, 1.0] {
                    let w = (pp[2] - pp[1]).cross(v(0.0, 1.0, 0.2)).unit() * 0.55 * s + v(0.0, -0.3, 0.0);
                    f.add(
                        yokai::rod(
                            cfg,
                            &[pp[1] + w, pp[2] + w * 1.1, pp[3] + w * 0.8, pp[4] * 0.75 + pp[3] * 0.25 + w * 0.5],
                            &[0.52, 0.5, 0.42, 0.3],
                            8,
                        ),
                        0.1,
                    );
                }
            }
            if snake_headed {
                snake(cfg, f, pp[pp.len() - 1], pp[pp.len() - 1] - pp[pp.len() - 2] + v(0.0, -0.9, 0.0), v(0.0, 0.2, 1.0));
            }
        }
    }
    for i in 0..cfg.choose(7, 5) {
        // and down the back
        let x = (i as f64 / cfg.pick(6.0, 4.0) - 0.5) * 2.0;
        let pp = vec![
            ll.p(v(x * 1.1, 1.5, 1.5)),
            ll.p(v(x * 1.7, 2.6, 0.7)),
            ll.p(v(x * 2.4, 3.3 + 0.3 * (i % 2) as f64, -0.9)),
            ll.p(v(x * 3.0, 3.5 + 0.7 * (i % 2) as f64, -2.6)),
            ll.p(v(x * 3.8, 4.6, -3.6 - 0.8 * (i % 2) as f64)),
        ];
        f.add(yokai::rod(cfg, &pp, &[0.85, 1.0, 0.9, 0.65, cfg.pick(0.3, 0.56)], 8), 0.15);
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                let w = v(0.5 * s, 0.3, 0.1);
                f.add(
                    yokai::rod(
                        cfg,
                        &[pp[1] + w, pp[2] + w * 1.1, pp[3] + w, pp[4] + w * 0.6 + v(0.0, 0.0, 0.5)],
                        &[0.5, 0.48, 0.42, 0.3],
                        8,
                    ),
                    0.1,
                );
            }
        }
    }
    for s in [-1.0, 1.0] {
        // thin locks past the cheeks
        f.add(
            yokai::rod(
                cfg,
                &[
                    ll.p(v(s * 1.2, -0.7, 1.5)),
                    ll.p(v(s * 1.75, -0.8, 0.6)),
                    ll.p(v(s * 1.75, -0.7, -0.9)),
                    ll.p(v(s * 2.2, -0.9, -2.3)),
                ],
                &[0.42, 0.4, 0.36, cfg.pick(0.29, 0.56)],
                6,
            ),
            0.08,
        );
    }
}

fn ox_skull(cfg: &Cfg, g: &mut Field) {
    let ss = &*SKULL;
    g.add(ss.ell(v(0.0, 0.9, 0.4), v(1.55, 1.5, 1.05), M3::ID), 0.05);
    g.add(
        yokai::rod(cfg, &[ss.p(v(0.0, 0.3, 0.45)), ss.p(v(0.0, -1.5, 0.1)), ss.p(v(0.0, -3.2, -0.35))], &[1.2, 0.85, 0.72], 5),
        0.3,
    );
    for s in [-1.0, 1.0] {
        g.sub(ss.ell(v(s * 1.15, -0.25, 0.5), v(0.42, 0.55, 0.42), M3::ID), 0.08);
        g.add(Ring(ss.p(v(s * 1.02, -0.25, 0.5)), (ss.r * v(s, -0.15, 0.25)).unit(), 0.55, 0.2), 0.08);
        g.sub(ss.ell(v(s * 0.34, -3.35, 0.0), v(0.2, 0.62, 0.24), M3::ID), 0.05);
        g.add(
            yokai::rod(
                cfg,
                &[ss.p(v(s * 1.1, 1.1, 0.8)), ss.p(v(s * 2.3, 1.2, 1.0)), ss.p(v(s * 3.2, 0.7, 1.7)), ss.p(v(s * 3.3, 0.1, 2.7))],
                &[0.72, 0.6, 0.45, cfg.pick(0.29, 0.56)],
                7,
            ),
            0.12,
        );
        if !cfg.fdm {
            g.sub(limb(&[ss.p(v(s * 0.7, -1.2, -0.3)), ss.p(v(s * 0.75, -2.8, -0.75))], &[0.12, 0.08], 3), 0.06);
        }
    }
    g.add(Ring(ss.p(v(0.0, -3.75, -0.55)), (ss.r * v(1.0, 0.2, 0.2)).unit(), 0.7, cfg.pick(0.3, 0.56)), 0.04); // nose ring
}

/// The driver's fish basket on its side.
fn basket(cfg: &Cfg, g: &mut Field) {
    let (c, ax) = (v(7.4, -4.6, 2.0), v(-0.45, -0.85, -0.12).unit());
    let (ll, r0, r1) = (4.0, 1.6, 2.1);
    let mm = M3([ax.cross(v(0.0, 0.0, 1.0)).unit(), ax.cross(ax.cross(v(0.0, 0.0, 1.0)).unit()), ax]);
    let b = c - ax * ll * 0.55;
    let fn_ = move |p: V3| {
        let q = v(p[0] - b[0], p[1] - b[1], p[2] - b[2]);
        let [x, y, z] = mm.inv(q).0;
        let (rr, a) = (x.hypot(y), y.atan2(x));
        let rrr = r0 + (r1 - r0) * z / ll + 0.12 * (PI * (z / ll).clamp(0.0, 1.0)).sin();
        let weave = cfg.pick(0.11, 0.0) * (z * 5.2).sin() * (a * 9.0).sin().signum();
        let out = smax(rr - rrr - weave, (z - ll).max(-z), 0.15);
        let inn = (rr - rrr + cfg.pick(0.75, 1.1)).max(0.9 - z);
        out.max(-inn) * 0.75
    };
    let e = 3.0;
    g.add(Func(fn_, b.min(b + ax * ll) - V3::splat(e), b.max(b + ax * ll) + V3::splat(e)), 0.06);
    g.add(Ring(b + ax * ll, ax.unit(), r1 - 0.15, cfg.pick(0.38, 0.56)), 0.06);
    // shoulder rope trailing off, snapped
    let mut p = b + ax * 0.6 + mm.0[1] * -1.5;
    if p[2] < c[2] {
        p = b + ax * 0.6 + mm.0[1] * 1.5;
    }
    g.add(
        yokai::rod(
            cfg,
            &[p, p + v(1.0, 0.6, 0.2), p + v(1.4, 1.7, -1.2), v(9.2, 1.4, 0.8), v(8.0, 3.4, 0.7), v(8.8, 5.2, 0.6)],
            &[0.42, 0.42, 0.42, 0.42, 0.42, cfg.pick(0.36, 0.56)],
            7,
        ),
        0.06,
    );
    let m = b + ax * ll;
    fish(cfg, g, m - ax * 2.0 + v(0.0, 0.0, -0.7), ax + v(0.15, 0.0, -0.18), v(0.2, 0.0, 1.0), 5.0, false, 0.05);
}

/// A mackerel she has finished: head, spine and tail.
fn bones(cfg: &Cfg, g: &mut Field) {
    let (a, d) = (v(-0.6, -9.4, 0.62), v(1.0, -0.12, 0.0).unit());
    let vv = v(-d[1], d[0], 0.0);
    g.add(yokai::rod(cfg, &[a, a + d * 3.9], &vec![cfg.pick(0.3, 0.56); 2], 3), 0.05);
    g.add(Ellipsoid(a - d * 0.6, v(1.0, 0.72, 0.5), M3([d, vv, v(0.0, 0.0, 1.0)])), 0.06);
    if !cfg.fdm {
        g.sub(Sphere(a - d * 0.7 + v(0.0, 0.0, 0.55), 0.22), 0.03);
    }
    for i in 0..cfg.choose(5, 3) {
        let c = a + d * (0.75 + cfg.pick(0.6, 1.0) * i as f64);
        let w = 0.95 - 0.12 * i as f64;
        for s in [-1.0, 1.0] {
            g.add(yokai::rod(cfg, &[c, c - d * 0.25 + vv * s * w - v(0.0, 0.0, 0.12)], &[0.32, cfg.pick(0.3, 0.56)], 3), 0.06);
        }
    }
    for s in [-1.0, 1.0] {
        g.add(yokai::rod(cfg, &[a + d * 3.8, a + d * 4.7 + vv * s * 0.75], &[0.34, cfg.pick(0.3, 0.56)], 3), 0.05);
    }
}

fn pass(cfg: &Cfg, g: &mut Field, rr: f64, seed: u64, rng: &mut Rng) {
    g.add(yokai::ground(rr, Style::Earth, seed, 0.0, 1.0), 0.0);
    g.add(yokai::rock(v(0.2, 0.4, 0.2), v(6.6, 6.2, TOP - 0.2), seed + 1, 18), 0.1);
    g.add(yokai::rock(v(-1.6, -3.6, 0.0), v(5.4, 4.2, 2.4), seed + 2, 16), 0.1);
    g.add(yokai::rock(v(3.6, 4.8, 0.0), v(4.8, 4.2, 2.8), seed + 3, 16), 0.1);
    g.add(yokai::rock(v(-6.8, 3.6, 0.0), v(3.4, 3.6, 2.4), seed + 4, 14), 0.1);
    g.add(yokai::rock(v(-9.0, -2.2, 0.0), v(1.9, 2.0, 1.2), seed + 5, 12), 0.1);
    ox_skull(cfg, g);
    basket(cfg, g);
    bones(cfg, g);
    for (x, y, h) in [(-6.4, 8.4, 3.0), (7.6, 7.6, 3.2), (-9.8, 0.8, 2.4), (-8.0, -6.8, 2.4)] {
        // mountain grass
        for j in 0..cfg.choose(7, 4) {
            let t = 2.0 * PI * j as f64 / cfg.pick(7.0, 4.0) + x;
            let o = v(t.cos(), t.sin(), 0.0);
            let b = lay(g, x + 0.3 * o[0], y + 0.3 * o[1], -0.25, 9.0);
            let mut q = b + o * h * 0.55 + v(0.0, 0.0, h * rng.uniform(0.7, 1.0));
            let r = q[0].hypot(q[1]);
            if r > 11.7 {
                q = v(q[0] * 11.7 / r, q[1] * 11.7 / r, q[2]);
            }
            g.add(
                yokai::rod(cfg, &[b, (b + q) / 2.0 + v(0.0, 0.0, 0.35 * h * 0.5), q], &[0.42, 0.4, cfg.pick(0.28, 0.56)], 5),
                0.1,
            );
        }
    }
    for i in 0..16 {
        // scree
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.8, 11.2));
        let p = lay(g, r * a.cos(), r * a.sin(), 0.05, 9.0);
        if p[2] < 1.0 {
            g.add(yokai::rock(p, v(1.0, 0.9, 0.7) * rng.uniform(0.45, 0.85), seed + 20 + i, 10), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2525;
    let r_top = base_dims(25.0).2;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, 25.0, 28.0, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 13.0, 0.088);
    pass(cfg, &mut g, r_top, seed, &mut rng);
    kimono(cfg, &mut f);
    body(cfg, &mut f);
    kimono2(cfg, &mut f);
    sleeve(cfg, &mut f, SH_R, EL_R, HD_R, 1.0, &[v(-4.2, 0.6, 9.6), v(-6.6, 1.6, 8.9), v(-7.6, 1.0, 10.0)]);
    sleeve(cfg, &mut f, SH_L, EL_L, HD_L, 3.0, &[v(4.4, -0.4, 8.6), v(6.6, -1.0, 7.6), v(7.6, -2.8, 8.2)]);
    robed::arm(&mut f, SH_R, EL_R, HD_R - (HD_R - EL_R).unit() * 0.7, 1.0);
    robed::arm(&mut f, SH_L, EL_L, HD_L - (HD_L - EL_L).unit() * 0.7, 1.0);
    head(cfg, &mut f);
    hair(cfg, &mut f, &mut rng);
    knife(cfg, &mut f);
    // the bitten mackerel in her left fist
    fish(cfg, &mut f, HD_L + v(0.0, 0.0, 0.25), v(0.06, -0.12, -1.0), v(-0.15, -1.0, 0.1), cfg.pick(6.6, 7.4), true, 0.05);
    yokai::fist(cfg, &mut f, HD_L, v(0.0, 0.0, 1.0), v(0.3, 1.0, 0.0), cfg.pick(0.42, 0.56), 1.0);
    claws_on_fist(cfg, &mut f, HD_L, v(0.0, 0.0, 1.0), v(0.3, 1.0, 0.0));
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.5, 2.4))[2];
    figure(m, &[("head_top", head_top)])
}
