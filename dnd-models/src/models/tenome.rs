//! Tenome, Medium, 25 mm base: the hand-eyes of Japanese folklore, the ghost of a blind man robbed and murdered in a field,
//! who hunts at night for his killers. His face has no eyes; an eye has opened in the palm of each hand.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Drape, lay, on};
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.2, -5.0, 16.7), r: rot(-6.0, 7.0, -5.0), s: 1.22 });
static CHEST: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -1.9, 12.9), r: rot(32.0, 0.0, -6.0), s: 1.0 });
const SH_R: V3 = v(-2.7, -2.7, 14.0);
const EL_R: V3 = v(-6.0, -4.0, 12.1);
const WR_R: V3 = v(-6.3, -7.0, 14.0);
const SH_L: V3 = v(2.8, -1.7, 14.1);
const EL_L: V3 = v(6.2, -0.4, 15.2);
const WR_L: V3 = v(7.3, -1.9, 19.0);
fn body(cfg: &Cfg, f: &mut Field) {
    robed::leg(cfg, f, [v(-1.2, 0.3, 8.6), v(-2.6, -4.3, 6.0), v(-2.6, -4.6, 1.3)], v(-0.12, -1.0, 0.0), 0.25, 1.05, 1.0);
    robed::leg(cfg, f, [v(1.3, 1.2, 8.4), v(2.8, 2.6, 4.4), v(3.0, 6.6, 1.5)], v(0.25, -1.0, 0.0), 0.25, 1.05, 1.0);
    // chest, bare on the right side
    let cc = *CHEST;
    f.add(
        limb(&[v(0.0, 0.8, 8.8), v(0.1, -0.2, 11.0), cc.p(v(0.0, 0.0, 0.4)), cc.p(v(0.0, 0.2, 2.0))], &[1.75, 1.6, 2.0, 1.5], 7),
        0.3,
    );
    f.add(cc.ell(v(0.0, 0.0, 0.3), v(2.35, 1.6, 2.2), M3::ID), 0.4);
    f.add(limb(&[SH_R, cc.p(v(0.0, 0.35, 2.0)), SH_L], &[1.0, 1.15, 1.0], 6), 0.4);
    f.add(limb(&[cc.p(v(0.0, 0.3, 1.9)), HEAD.p(v(0.0, 0.9, -0.6))], &[1.05, 0.95], 4), 0.35);
    for s in [-1.0, 1.0] {
        f.add(limb(&[cc.p(v(s * 0.4, -1.2, 1.75)), HEAD.p(v(s * 0.9, 0.3, -0.7))], &[0.32, 0.32], 3), 0.15); // neck cords
        // collarbones
        f.add(
            limb(
                &[cc.p(v(s * 0.25, -1.45, 1.75)), cc.p(v(s * 1.4, -1.15, 2.05)), cc.p(v(s * 2.5, -0.1, 1.9))],
                &vec![0.34; 3],
                5,
            ),
            0.15,
        );
    }
    for i in 0..cfg.choose(5, 4) {
        // ribs
        let z = 1.15 - cfg.pick(0.62, 0.78) * i as f64;
        for s in [-1.0, 1.0] {
            let pp = [v(0.15, 1.0, -0.12), v(0.7, 0.8, 0.0), v(1.0, 0.15, 0.15)]
                .into_iter()
                .map(|V3([a, b, e])| on(f, cc.p(v(0.0, 0.0, z)), cc.r * v(s * a, -b, e), 0.0, 9.0))
                .collect::<Vec<_>>();
            f.add(limb(&pp, &[cfg.pick(0.26, 0.56), cfg.pick(0.3, 0.56), 0.24], 5), 0.14);
        }
    }
    f.sub(limb(&[cc.p(v(0.0, -1.75, 1.3)), cc.p(v(0.0, -1.85, -0.9))], &[0.14, 0.2], 3), 0.15);
    for i in 0..6 {
        // spine
        f.add(Sphere(on(f, cc.p(v(0.0, 0.0, 1.6 - 0.75 * i as f64)), cc.r * v(0.0, 1.0, 0.1), 0.0, 9.0), 0.42), 0.15);
    }
}

fn skirt(cfg: &Cfg, f: &mut Field) {
    // skirt: hitched over the front thigh, dragged out along the back leg
    for (pp, sd) in [
        (vec![v(-0.8, 0.4, 9.6), v(-1.7, -1.8, 8.1), v(-2.5, -3.9, 6.6), v(-3.0, -5.2, 5.4)], 1.0),
        (vec![v(0.8, 0.9, 9.6), v(2.0, 1.9, 7.0), v(2.7, 2.9, 4.9), v(3.0, 4.0, 3.2)], 3.0),
    ] {
        let d = (pp[2] - pp[1]).unit();
        f.add(
            robed::folded(
                &pp,
                &[1.8, 2.0, 2.25, 2.5],
                &[0.05, 0.12, 0.2, 0.24],
                8,
                Folds { n: 7.0, twist: 0.5, seed: sd, soft: 0.25 },
            ),
            0.35,
        );
        robed::open_end(cfg, f, pp[2] + d * 0.5, d, 2.3, 1.2, 0.8, sd, 0.0);
    }
    f.add(
        robed::robe(
            &[[7.4, 0.1, 0.8, 2.6, 2.35], [9.0, 0.0, 0.6, 2.25, 1.95], [10.4, 0.05, 0.0, 2.05, 1.75]],
            9.0,
            &[[7.0, 0.25], [11.0, 0.08]],
            0.0,
            0.0,
            0.0,
        ),
        0.35,
    );
}

fn robe(cfg: &Cfg, f: &mut Field) {
    let half = cfg.pick(0.38, 0.58);
    // upper robe: over the left shoulder, slipped off the right one to the waist
    f.add(
        yokai::cloth(
            cfg,
            &[v(0.0, -3.5, 14.9), v(1.7, -3.7, 14.6), v(3.1, -2.3, 14.8), v(3.0, -0.4, 14.9), v(0.8, 0.4, 14.9)],
            &[v(-1.2, -2.0, 10.0), v(1.2, -2.0, 9.8), v(2.4, -0.3, 9.6), v(1.8, 1.8, 9.4), v(-0.3, 2.3, 9.6)],
            &Drape {
                wave: 0.3,
                n: 4.0,
                rag: 0.0,
                seed: 0.4,
                belly: -0.5,
                out: v(0.1, 1.0, 0.0),
                half: Some(half),
                ..Drape::default()
            },
        ),
        0.18,
    );
    f.add(
        yokai::rod(
            cfg,
            &[v(0.8, 0.9, 14.9), v(1.3, -1.9, 15.4), v(0.7, -3.75, 14.4), v(-0.6, -3.4, 12.2), v(-1.5, -2.0, 10.2)],
            &[0.45, 0.42, 0.42, 0.42, 0.4],
            7,
        ),
        0.15,
    );
    // fallen half
    f.add(
        robed::folded(
            &[v(-1.0, -1.9, 10.7), v(-2.4, -0.4, 10.6), v(-1.6, 1.6, 10.9), v(0.4, 2.1, 11.2)],
            &[0.55, 0.95, 0.95, 0.6],
            &[0.1, 0.2, 0.2, 0.1],
            8,
            Folds { n: 6.0, twist: 0.5, seed: 2.0, soft: 0.0 },
        ),
        0.2,
    );
    // tails streaming back
    for [x0, x1, x2, x3, z, y, sd] in [[-2.0, 0.3, -4.6, -0.6, 4.4, 9.4, 0.3], [0.0, 2.2, 0.2, 4.4, 5.9, 9.0, 2.0]] {
        f.add(
            yokai::cloth(
                cfg,
                &[v(x0, 1.7, 9.6), v((x0 + x1) / 2.0, 2.3, 9.6), v(x1, 1.7, 9.6)],
                &[v(x2, y - 1.0, z - 0.8), v((x2 + x3) / 2.0, y, z), v(x3, y - 0.6, z - 0.3)],
                &Drape {
                    wave: 0.5,
                    n: 2.0,
                    rag: 1.2,
                    seed: sd,
                    belly: 1.0,
                    out: v(0.0, 0.4, 1.0),
                    half: Some(half),
                    ..Drape::default()
                },
            ),
            0.15,
        );
    }
    // rope sash with its knot
    for [dz, r] in [[0.0, 0.42], [0.62, 0.42]] {
        f.add(
            yokai::rod(
                cfg,
                &linspace(0.0, 2.0 * PI, 13)
                    .map(|t| v(0.05 + 2.35 * t.cos(), 0.3 - 0.35 * dz + 2.05 * t.sin(), 9.7 + dz + 0.25 * t.sin()))
                    .collect::<Vec<_>>(),
                &[r, r],
                4,
            ),
            0.05,
        );
    }
    let kn = v(1.0, -1.9, 9.9);
    f.add(Sphere(kn, 0.72), 0.1);
    f.add(yokai::rod(cfg, &[kn, kn + v(0.5, -0.5, -1.4), kn + v(1.4, 0.0, -3.0)], &[0.42, 0.4, 0.42], 6), 0.06);
    f.add(yokai::rod(cfg, &[kn, kn + v(-0.4, -0.6, -1.2), kn + v(0.2, -0.7, -2.4)], &[0.42, 0.4, 0.42], 6), 0.06);
}

/// Wide sleeve fallen back to the elbow of a raised arm, its torn mouth streaming.
fn sleeve(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, wr: V3, tip: V3, seed: f64) {
    let d = (wr - el).unit();
    let m = el + d * 0.9;
    f.add(
        robed::folded(
            &[sh * 0.8 + el * 0.2, (sh + el) / 2.0 + v(0.0, 0.0, -0.2), el, m],
            &[1.3, 1.5, 1.7, 1.9],
            &[0.05, 0.12, 0.2, 0.2],
            8,
            Folds { n: 6.0, twist: 0.5, seed: seed, soft: 0.25 },
        ),
        0.25,
    );
    robed::open_end(cfg, f, el + d * 0.75, d, 1.75, 0.7, 0.4, seed, cfg.pick(1.2, 1.3));
    f.add(
        yokai::cloth(
            cfg,
            &[(sh + el) / 2.0 + v(0.0, 0.2, -0.8), el + v(0.0, 0.2, -1.0), m + v(0.0, 0.1, -0.7)],
            &[tip + (sh - el) * 0.45, tip, tip + d * 1.2],
            &Drape {
                wave: 0.35,
                n: 1.5,
                rag: 1.0,
                seed: seed,
                belly: 0.5,
                out: v(0.3, 1.0, 0.0),
                half: Some(cfg.pick(0.38, 0.58)),
                ..Drape::default()
            },
        ),
        0.3,
    );
}

fn eye_hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, thumb: f64, curls: [f64; 4], s: f64) {
    let d = d.unit();
    let pn = (palm - d * palm.dot(d)).unit();
    let sd = pn.cross(d);
    f.apply_ops(&robed::hand(cfg, wr, d, palm, curls, 0.3, s, thumb));
    let mm = M3([sd, pn, d]);
    // local: x across, y out of the palm, z to the fingers
    let ee = Local { c: wr + d * 0.98 * s + pn * 0.36 * s, r: mm, s: s };
    f.add(ee.ell(v(0.0, 0.0, 0.0), v(0.98, 0.42, 0.98), M3::ID), 0.15); // swollen palm
    f.sub(ee.ell(v(0.0, 0.44, 0.0), v(0.72, 0.24, 0.46), M3::ID), 0.08);
    f.add(ee.sphere(v(0.0, cfg.pick(0.08, 0.36), 0.0), cfg.pick(0.54, 0.56)), 0.0);
    f.sub(ee.sphere(v(0.0, cfg.pick(0.72, 1.0), 0.0), cfg.pick(0.19, 0.25)), 0.02);
    for q in [-1.0, 1.0] {
        // lids
        f.add(
            limb(
                &[
                    ee.p(v(-0.86, 0.3, 0.0)),
                    ee.p(v(-0.42, 0.55, q * cfg.pick(0.4, 0.54))),
                    ee.p(v(0.0, 0.63, q * cfg.pick(0.52, 0.7))),
                    ee.p(v(0.42, 0.55, q * cfg.pick(0.4, 0.54))),
                    ee.p(v(0.86, 0.3, 0.0)),
                ],
                &[[vec![cfg.pick(0.16, 0.24) * s], vec![cfg.pick(0.215, 0.3) * s; 3]].concat(), vec![cfg.pick(0.16, 0.24) * s]]
                    .concat(),
                5,
            ),
            cfg.pick(0.12, 0.3),
        );
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let mut ops = Vec::new();
    ops.push(add(ll.ell(v(0.0, 0.35, 0.7), v(1.55, 1.85, 1.6), M3::ID), 0.2));
    ops.push(add(ll.ell(v(0.0, -0.5, -0.4), v(1.2, 1.2, 1.35), M3::ID), 0.4));
    // howling jaw
    ops.push(add(
        limb(
            &[
                ll.p(v(-1.05, 0.1, -0.7)),
                ll.p(v(-0.85, -0.9, -2.0)),
                ll.p(v(0.0, -1.55, -2.45)),
                ll.p(v(0.85, -0.9, -2.0)),
                ll.p(v(1.05, 0.1, -0.7)),
            ],
            &[0.42, 0.42, 0.48, 0.42, 0.42],
            6,
        ),
        0.25,
    ));
    ops.push(add(ll.ell(v(0.0, -0.4, -1.75), v(0.85, 0.9, 0.7), M3::ID), 0.3));
    ops.push(sub(ll.ell(v(0.0, -1.45, -1.32), v(0.62, cfg.pick(0.95, 0.6), cfg.pick(0.78, 0.65)), M3::ID), cfg.pick(0.1, 0.2)));
    ops.push(add(ll.ell(v(0.0, -0.95, -1.95), v(0.42, 0.6, 0.28), M3::ID), 0.12)); // tongue
    // lip
    ops.push(add(
        limb(&[ll.p(v(-0.75, -1.15, -0.95)), ll.p(v(0.0, -1.6, -0.6)), ll.p(v(0.75, -1.15, -0.95))], &[0.2, 0.26, 0.2], 5),
        0.12,
    ));
    for s in [-1.0, 1.0] {
        ops.push(sub(ll.ell(v(s * 0.62, -1.62, 0.22), v(0.52, 0.42, 0.42), M3::ID), 0.2)); // sockets, skinned over
        ops.push(add(ll.ell(v(s * 0.62, -1.02, 0.2), v(0.42, 0.28, 0.32), M3::ID), 0.2));
        // brow
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.1, -1.62, 0.7)), ll.p(v(s * 0.7, -1.5, 0.95)), ll.p(v(s * 1.25, -0.85, 0.65))],
                &[0.26, 0.32, 0.2],
                6,
            ),
            0.12,
        ));
        // cheekbone
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.7, -1.4, -0.35)), ll.p(v(s * 1.2, -0.75, -0.2)), ll.p(v(s * 1.4, 0.1, 0.0))],
                &[0.32, 0.33, 0.2],
                5,
            ),
            0.15,
        ));
        ops.push(sub(ll.ell(v(s * 1.18, -0.75, -1.05), v(0.28, 0.5, 0.5), M3::ID), 0.25));
        ops.push(add(ll.ell(v(s * 1.55, 0.35, 0.05), v(cfg.pick(0.3, 0.5), 0.48, 0.72), rot(12.0, 0.0, s * 25.0)), 0.12)); // ear
        ops.push(add(ll.ell(v(s * 1.55, 0.2, -0.65), v(0.28, 0.3, 0.42), M3::ID), 0.1));
        if !cfg.fdm {
            ops.push(sub(ll.ell(v(s * 1.8, 0.2, 0.12), v(0.16, 0.2, 0.36), M3::ID), 0.06));
            // sealed lids
            ops.push(sub(
                limb(
                    &[ll.p(v(s * 0.3, -1.42, 0.1)), ll.p(v(s * 0.62, -1.4, 0.05)), ll.p(v(s * 0.95, -1.2, 0.12))],
                    &[0.06, 0.08, 0.05],
                    4,
                ),
                0.04,
            ));
            ops.push(sub(
                limb(
                    &[ll.p(v(s * 0.38, -1.75, -0.45)), ll.p(v(s * 0.85, -1.4, -0.85)), ll.p(v(s * 1.0, -1.0, -1.5))],
                    &[0.07, 0.09, 0.06],
                    5,
                ),
                0.07,
            ));
        }
    }
    // hooked nose
    ops.push(add(
        limb(
            &[ll.p(v(0.0, -1.5, 0.6)), ll.p(v(0.0, -2.05, 0.05)), ll.p(v(0.0, -2.1, -0.4))],
            &[0.2, cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.42)],
            5,
        ),
        0.12,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(ll.sphere(v(s * 0.24, -1.78, -0.35), 0.22), 0.08));
    }
    if !cfg.fdm {
        for z in [1.2_f64, 1.55, 1.9] {
            // forehead
            let y = -1.85 * (1.0 - ((z - 0.7) / 1.6).powi(2)).max(0.0).sqrt() + 0.33;
            ops.push(sub(
                limb(
                    &[ll.p(v(-0.75, y + 0.2, z - 0.08)), ll.p(v(0.0, y, z + 0.06)), ll.p(v(0.75, y + 0.2, z - 0.08))],
                    &[0.05, 0.09, 0.05],
                    5,
                ),
                0.06,
            ));
        }
    }
    for V3([x, z0, dz]) in cfg
        .choose(&[v(-0.35, -0.72, -0.42), v(0.18, -0.68, -0.36), v(0.3, -2.05, 0.42), v(-0.22, -2.1, 0.36)][..], &[])
        .iter()
        .copied()
    {
        ops.push(add(ll.cone(v(x, -1.38, z0), v(x, -1.4, z0 + dz), cfg.pick(0.2, 0.56), cfg.pick(0.15, 0.56)), 0.05));
    }
    f.apply_ops(&ops);
    for [x, ln] in cfg.choose(&[[-0.5, 0.7], [0.0, 1.2], [0.5, 0.8]][..], &[[0.0, 0.8]]).iter().copied() {
        // beard
        f.add(
            limb(
                &[ll.p(v(x, -1.6, -2.6)), ll.p(v(x + 0.15, -1.75, -2.8 - ln * 0.5)), ll.p(v(x + 0.6, -1.4, -2.8 - ln))],
                &[cfg.pick(0.3, 0.56), cfg.pick(0.3, 0.56), cfg.pick(0.28, 0.56)],
                5,
            ),
            0.08,
        );
    }
}

/// Tussock with plumes: stems bow with the wind (toward a), plumes hang in one-sided tassels.
fn pampas(cfg: &Cfg, g: &mut Field, x: f64, y: f64, h: f64, a: f64, seed: u64, leaves: usize) {
    let mut rng = Rng::new(seed);
    let w = v(a.cos(), a.sin(), 0.0);
    let vv = v(0.0, 0.0, 1.0).cross(w);
    for (i, k) in cfg.choose(&[-1.0, 1.0][..], &[0.0]).iter().copied().enumerate() {
        let b = v(x, y, -0.2) + vv * 0.45 * k;
        let hh = h * (if i == 0 { 1.0 } else { 0.8 });
        let pp = vec![b, b + v(0.0, 0.0, hh * 0.4) + vv * 0.2 * k + w * 0.1, b + v(0.0, 0.0, hh * 0.7) + vv * 0.5 * k + w * 0.6];
        let q = vec![
            pp[pp.len() - 1],
            pp[pp.len() - 1] + v(0.0, 0.0, hh * 0.17) + w * 0.6,
            pp[pp.len() - 1] + v(0.0, 0.0, hh * 0.29) + w * 1.5,
            pp[pp.len() - 1] + v(0.0, 0.0, hh * 0.33) + w * 2.7,
        ];
        let r = cfg.pick(0.4, 0.56);
        g.add(yokai::rod(cfg, &[pp, vec![q[1]]].concat(), &[r, r, r, r], 5), 0.1);
        g.add(yokai::rod(cfg, &q, &[0.44, 0.66, 0.6, cfg.pick(0.33, 0.56)], 7), 0.1);
        for j in 0..cfg.choose(12, 0) {
            // tassels lying along the plume, tips free
            let t = j as f64 / 13.0;
            let c = q[0] * (1.0 - t).powi(2) + (q[1] * 1.0 + v(0.0, 0.0, 0.35)) * (2.0 * t * (1.0 - t)) + q[3] * (t * t);
            let s = (-1.0_f64).powf(j as f64);
            let u = (q[2] - q[0]).unit();
            g.add(
                yokai::rod(
                    cfg,
                    &[c, c + vv * s * 0.5 + u * 0.7, c + vv * s * 0.72 + u * 1.5 + w * 0.25 - v(0.0, 0.0, 0.12)],
                    &[0.33, 0.33, 0.3],
                    4,
                ),
                0.1,
            );
        }
    }
    for _ in 0..cfg.choose(leaves + 2, leaves) {
        let t = rng.uniform(0.0, 2.0 * PI);
        let mut o = v(t.cos(), t.sin(), 0.0) + w * 0.8;
        let ll = rng.uniform(0.4, 0.62) * h;
        let b = v(x, y, 0.0) + o * 0.3;
        while {
            let q = b + o * 0.9 * ll;
            q[0].hypot(q[1]) > 11.6
        } {
            o = o * 0.8 - v(x, y, 0.0) * 0.03;
        }
        g.add(
            yokai::rod(
                cfg,
                &[
                    b,
                    b + o * 0.25 * ll + v(0.0, 0.0, 0.6 * ll),
                    b + o * 0.6 * ll + v(0.0, 0.0, 0.62 * ll),
                    b + o * 0.85 * ll + v(0.0, 0.0, 0.35 * ll),
                ],
                &[cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56), cfg.pick(0.36, 0.56), cfg.pick(0.29, 0.56)],
                6,
            ),
            0.1,
        );
    }
}

/// What the robbers left: the snapped staff, a skull, the emptied purse and its coins.
fn murder(cfg: &Cfg, g: &mut Field) {
    let r = cfg.r_haft(0.45);
    for [a, b] in [[v(1.2, -10.4, 0.7), v(5.0, -7.7, 0.8)], [v(6.0, -7.4, 0.6), v(9.7, -3.4, 1.5)]] {
        g.add(Cone(a, b, r, r), 0.06);
    }
    let d = v(3.8, 2.7, 0.1).unit();
    for o in [v(0.0, 0.15, 0.2), v(0.1, -0.2, 0.05)] {
        g.add(
            yokai::rod(cfg, &[v(4.8, -7.8, 0.8) + o, v(4.8, -7.8, 0.8) + o * 1.6 + d * 0.9], &[0.32, cfg.pick(0.28, 0.56)], 3),
            0.04,
        );
    }
    g.add(Sphere(v(9.6, -3.5, 1.5), 0.68), 0.08);
    // skull on its side
    let ss = Local { c: lay(g, 7.6, -0.6, 1.0, 9.0), r: rot(12.0, 24.0, 42.0), s: 1.0 };
    g.add(ss.ell(v(0.0, 0.4, 0.3), v(1.25, 1.5, 1.25), M3::ID), 0.05);
    g.add(ss.ell(v(0.0, -0.85, -0.45), v(0.78, 0.7, 0.75), M3::ID), 0.25);
    for s in [-1.0, 1.0] {
        g.sub(ss.ell(v(s * 0.5, -1.25, 0.1), v(0.36, 0.5, 0.34), M3::ID), 0.06);
        g.add(ss.ell(v(s * 0.85, -0.7, -0.35), v(0.3, 0.6, 0.2), M3::ID), 0.1);
    }
    g.sub(ss.ell(v(0.0, -1.6, -0.35), v(0.17, 0.3, 0.26), M3::ID), 0.05);
    for x in cfg.choose(&[-0.42, 0.0, 0.42][..], &[]).iter().copied() {
        g.sub(ss.cone(v(x - 0.2, -1.6, -0.8), v(x - 0.2, -1.6, -1.3), 0.07, 0.07), 0.03);
    }
    // purse and coins
    let p = lay(g, -8.0, -6.2, 0.35, 9.0);
    g.add(Ellipsoid(p, v(1.5, 1.15, 0.62), rot(0.0, 0.0, 30.0)), 0.12);
    let m = p + v(1.4, 0.9, 0.05);
    g.add(Ring(m, v(0.8, 0.5, 0.35).unit(), 0.62, cfg.pick(0.28, 0.56)), 0.1);
    g.add(
        yokai::rod(
            cfg,
            &[m, m + v(0.4, 1.1, 0.1), m + v(-0.6, 1.8, -0.1), m + v(0.1, 2.5, -0.1)],
            &vec![cfg.pick(0.28, 0.56); 2],
            6,
        ),
        0.06,
    );
    for (x, y, t) in [(-5.9, -8.0, 8.0), (-4.4, -9.5, -10.0), (-7.0, -8.6, 0.0), (-0.8, -10.6, 6.0), (-6.0, -6.4, 14.0)] {
        let q = lay(g, x, y, 0.12, 9.0);
        let cc = Local { c: q, r: rot(t, t * 0.6, t * 5.0), s: 1.0 };
        g.add(Cone(cc.p(v(0.0, 0.0, -0.1)), cc.p(v(0.0, 0.0, 0.12)), 0.5, 0.5), 0.0);
        g.add(Ring(cc.p(v(0.0, 0.0, 0.1)), cc.r.0[2].unit(), 0.66, 0.34), 0.06);
        if !cfg.fdm {
            g.sub(cc.cuboid(v(0.0, 0.0, 0.7), v(0.17, 0.17, 0.42), 0.03, M3::ID), 0.02);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6161;
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 26.5, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 16.0, 0.088);
    g.add(yokai::ground(r_top, Style::Earth, seed, 0.0, 1.0), 0.0);
    for (i, [x, y, h, a]) in [
        [-8.6, 3.4, 10.5, 0.9],
        [-5.4, 7.6, 12.0, 0.5],
        [0.2, 8.9, 11.0, 0.5],
        [5.6, 7.2, 9.5, 1.3],
        [8.7, 2.2, 7.0, 2.0],
        [-10.0, -1.8, 6.0, 1.2],
    ]
    .into_iter()
    .enumerate()
    {
        pampas(cfg, &mut g, x, y, h, a, seed + i as u64, 3);
    }
    murder(cfg, &mut g);
    skirt(cfg, &mut f);
    body(cfg, &mut f);
    robe(cfg, &mut f);
    sleeve(cfg, &mut f, SH_R, EL_R, WR_R, v(-6.8, -0.6, 7.6), 1.0);
    sleeve(cfg, &mut f, SH_L, EL_L, WR_L, v(8.2, 2.4, 11.0), 4.0);
    robed::arm(&mut f, SH_R, EL_R, WR_R, 1.0);
    robed::arm(&mut f, SH_L, EL_L, WR_L, 1.0);
    head(cfg, &mut f);
    eye_hand(cfg, &mut f, WR_R, v(-0.05, -0.12, 1.0), v(0.12, -1.0, 0.0), 1.0, [25.0, 12.0, 16.0, 30.0], 1.5);
    eye_hand(cfg, &mut f, WR_L, v(0.12, 0.0, 1.0), v(-0.12, -1.0, -0.12), -1.0, [20.0, 10.0, 14.0, 30.0], 1.4);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 0.3, 2.3))[2];
    figure(m, &[("head_top", head_top)])
}
