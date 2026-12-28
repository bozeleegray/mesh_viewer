//! Biwa-bokuboku, Medium, 25 mm base: the biwa lute spirit of Japanese folklore (Toriyama Sekien), a tsukumogami. An old lute,
//! put away and forgotten until it woke, walks out of its broken storage box as a blind travelling monk whose head is the lute itself.
use crate::bases::base_dims;
use crate::geom::modulo;
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{Cloth, Drape, SKEW, axes};
use crate::kits::robed::{self, Folds};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.1, -4.1, 17.3), r: rot(9.0, 7.0, 7.0), s: 1.12 });
const SH_R: V3 = v(-2.6, -1.3, 13.5);
const EL_R: V3 = v(-5.4, -2.2, 11.3);
const WR_R: V3 = v(-6.0, -5.9, 12.5);
const SH_L: V3 = v(2.7, -1.0, 13.6);
const EL_L: V3 = v(6.0, -0.2, 12.1);
const WR_L: V3 = v(7.2, -3.2, 14.6);
const STAFF: [V3; 2] = [v(-6.9, -7.2, 0.0), v(-6.2, -6.8, 21.5)];
const FLOOR: f64 = 0.35;
/// Half width of the lute along its length.
static W: LazyLock<Pchip> = LazyLock::new(|| {
    let z = [-3.4, -3.25, -2.7, -1.6, -0.3, 1.2, 2.6, 3.7, 4.4, 8.0];
    Pchip::new(z.to_vec(), [0.0, 0.95, 1.95, 2.62, 2.72, 2.2, 1.35, 0.78, 0.6, 0.55].to_vec())
});
/// Pear-shaped body in the frame L: flat face at y = front, domed back; it runs out into the neck at z = 4.4.
fn lute(ll: &Local, grow: f64, front: f64, dome: f64, floor: Option<f64>) -> impl Prim {
    let (c, r, s) = (ll.c, ll.r, ll.s);
    let fn_ = move |p: V3| {
        let [x, y, z] = (r.inv(p - c) / s).0;
        let w = W.at(z.clamp(-3.4, 8.0)).max(0.02) + grow;
        let side = (x.abs() - w) * 0.75;
        let k: f64 = (x / w).clamp(-1.0, 1.0);
        let back = match floor {
            Some(floor) => y - floor, // the shallow recess of the soundboard
            None => y - (0.25 + dome * (w / 2.72).clamp(0.0, 1.0) * (1.0 - k * k).sqrt() - 0.05),
        };
        smax(smax(side, back * 0.7, 0.25), (front - y).max(-3.4 - grow - z).max(z - 4.4), 0.1) * s
    };
    let e = 6.0 * s;
    Func(fn_, ll.c - V3::splat(e), ll.c + V3::splat(e))
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &*HEAD;
    let lb = |pp: Vec<V3>, r: Vec<f64>, n: usize| {
        limb(
            &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &r.iter().copied().map(|vv| vv * ll.s).collect::<Vec<_>>(),
            n,
        )
    };
    let ff = -0.75; // y of the face
    f.add(limb(&[v(0.0, -1.9, 14.2), ll.p(v(0.0, 0.7, -2.6)), ll.p(v(0.0, 0.5, -1.0))], &[1.15, 1.05, 1.0], 5), 0.3);
    f.add(lute(ll, 0.0, -0.75, 1.75, None), 0.15);
    // raised rim round the face, seen as the edge of the soundboard
    f.sub(lute(ll, -cfg.pick(0.66, 0.88), -2.2, 1.75, Some(-0.55)), 0.06);
    // neck, frets and bent pegbox
    f.add(ll.cuboid(v(0.0, -0.1, 5.6), v(0.58, 0.58, 1.9), 0.22, M3::ID), 0.12);
    f.add(ll.cone(v(0.0, 0.15, 3.2), v(0.0, 0.15, 7.2), 0.75, 0.55), 0.2);
    for z in [3.5, 4.5, 5.5, 6.5] {
        f.add(ll.cuboid(v(0.0, ff + 0.02, z), v(if z > 4.0 { 0.78 } else { 0.9 }, 0.3, cfg.pick(0.27, 0.4)), 0.08, M3::ID), 0.04);
    }
    let pb = |t: f64| v(0.0, -0.15 + 2.7 * t, 7.3 + 0.75 * t);
    f.add(limb(&[ll.p(pb(0.0)), ll.p(pb(0.5)), ll.p(pb(1.0))], &[0.72 * ll.s, 0.66 * ll.s, 0.5 * ll.s], 4), 0.1);
    f.add(ll.cuboid(v(0.0, -0.35, 7.55), v(0.7, 0.35, 0.32), 0.12, M3::ID), 0.08); // nut
    f.add(ll.sphere(pb(1.12) + v(0.0, 0.0, -0.2), 0.6), 0.15); // scroll at the end
    for [t, s] in [[0.2, 1.0], [0.42, -1.0], [0.64, 1.0], [0.86, -1.0]] {
        let a = pb(t);
        let r = cfg.pick(0.28, 0.5);
        f.add(ll.cone(a - v(s * 0.8, 0.0, 0.0), a + v(s * 1.55, 0.0, 0.1), r, r), 0.06);
        f.add(ll.ell(a + v(s * 1.75, 0.0, 0.12), v(0.52, cfg.pick(0.3, 0.5), 0.46), M3::ID), 0.08); // flat peg head
        f.add(ll.sphere(a - v(s * 0.95, 0.0, 0.0), cfg.pick(0.3, 0.48)), 0.05);
    }
    // face, carved in the soundboard
    let y0 = ff + 0.17;
    for s in [-1.0, 1.0] {
        f.sub(ll.ell(v(s * 1.28, y0 - 0.05, 0.55), v(0.75, 0.42, 0.5), M3::ID), 0.2); // socket
        f.add(ll.ell(v(s * 1.27, y0 + 0.08, 0.52), v(0.82, 0.52, 0.58), M3::ID), 0.12); // blind eye
        // heavy lower lid
        f.add(
            lb(
                vec![
                    v(s * 0.55, y0 - 0.1, 0.4),
                    v(s * 0.95, y0 - 0.26, 0.14),
                    v(s * 1.45, y0 - 0.26, 0.08),
                    v(s * 2.05, y0 - 0.06, 0.32),
                ],
                cfg.choose(vec![0.2, 0.27, 0.27, 0.2], vec![0.26, 0.34, 0.34, 0.26]),
                6,
            ),
            0.05,
        );
        // brow
        f.add(
            lb(
                vec![
                    v(s * 0.62, y0 - 0.02, 1.15),
                    v(s * 0.95, y0 - 0.2, 1.5),
                    v(s * 1.45, y0 - 0.16, 1.52),
                    v(s * 1.85, y0 + 0.05, 1.15),
                ],
                vec![0.22, 0.32, 0.3, 0.18],
                6,
            ),
            0.1,
        );
        let pp = linspace(-1.25, 1.25, 7)
            .map(|a| v(s * (1.72 - 0.52 * a.cos()), y0 - 0.1, -0.85 + 0.62 * a.sin()))
            .collect::<Vec<_>>();
        f.sub(lb(pp, vec![0.08, 0.2, 0.26, 0.28, 0.26, 0.2, 0.08], 3), 0.04); // crescent sound hole
        // crease of the cheek
        f.add(
            lb(
                vec![v(s * 0.75, y0 + 0.02, -1.15), v(s * 1.05, y0 - 0.08, -1.7), v(s * 0.95, y0 + 0.02, -2.3)],
                vec![0.18, 0.28, 0.18],
                6,
            ),
            0.2,
        );
    }
    // singing mouth under the bridge
    f.sub(ll.ell(v(0.0, y0 - 0.1, -2.05), v(0.62, 0.75, 0.52), M3::ID), 0.1);
    f.add(
        lb(
            vec![
                v(-0.68, y0 - 0.02, -2.0),
                v(-0.42, y0 - 0.14, -2.5),
                v(0.0, y0 - 0.2, -2.66),
                v(0.42, y0 - 0.14, -2.5),
                v(0.68, y0 - 0.02, -2.0),
            ],
            vec![0.15, 0.22, 0.26, 0.22, 0.15],
            6,
        ),
        0.07,
    );
    f.add(ll.ell(v(0.0, y0 + 0.15, -2.3), v(0.36, 0.3, 0.2), M3::ID), 0.08); // tongue
    f.add(ll.cuboid(v(0.0, y0 - 0.12, -1.35), v(0.98, 0.38, cfg.pick(0.28, 0.42)), 0.1, M3::ID), 0.08); // bridge
    for s in [-1.0, 1.0] {
        f.add(ll.sphere(v(s * 1.02, y0 - 0.1, -1.3), 0.3), 0.08);
    }
    // strings
    let (xs, r) = (cfg.choose(&[-0.4, 0.0, 0.4][..], &[-0.35, 0.35]), cfg.pick(0.16, 0.28));
    for &x in xs {
        f.add(
            lb(
                vec![
                    v(x, y0 - 0.26, -1.3),
                    v(x, y0 - 0.06, 0.4),
                    v(x, ff + 0.04, 3.0),
                    v(x * 0.95, ff + 0.05, 5.0),
                    v(x * 0.9, ff + 0.05, 7.6),
                ],
                vec![r; 5],
                3,
            ),
            0.12,
        );
    }
    let q = cfg.pick(0.27, 0.5);
    // the snapped one
    f.add(
        limb(
            &[
                ll.p(v(-0.35, ff, 7.4)),
                ll.p(v(-0.9, -1.9, 7.6)),
                ll.p(v(-2.0, -2.6, 6.6)),
                ll.p(v(-2.9, -2.0, 5.3)),
                ll.p(v(-2.4, -1.1, 4.6)),
                ll.p(v(-1.8, -1.6, 5.1)),
                ll.p(v(-2.0, -2.1, 5.7)),
            ],
            &vec![q * ll.s; 7],
            8,
        ),
        0.05,
    );
    // beard
    for &V3([x, ln, w]) in cfg.choose(&[v(-0.5, 1.2, -0.25), v(0.0, 1.9, 0.05), v(0.5, 1.3, 0.3)][..], &[]) {
        let b = cfg.pick(0.32, 0.6);
        f.add(
            lb(
                vec![
                    v(x, y0 + 0.1, -2.85),
                    v(x * 1.1 + w, y0 - 0.35, -3.3 - ln * 0.4),
                    v(x * 0.9 + w * 1.6, y0 - 0.1, -3.2 - ln),
                ],
                vec![b * 1.1, b, b * 0.92],
                5,
            ),
            0.12,
        );
    }
    if !cfg.fdm {
        for (x, z0, z1) in [(-2.0, -2.0, -1.2), (2.25, 1.0, 1.8), (1.15, 2.0, 2.9), (-1.05, 2.0, 3.0), (1.75, -2.6, -1.9)] {
            // old cracks in the wood
            f.sub(
                lb(
                    vec![v(x, y0 - 0.02, z0), v(x + 0.08, y0 - 0.02, (z0 + z1) / 2.0), v(x - 0.02, y0 - 0.02, z1)],
                    vec![0.05, 0.09, 0.04],
                    3,
                ),
                0.03,
            );
        }
        for x in [-0.95_f64, -0.32, 0.32, 0.95] {
            // staves of the back
            f.sub(
                lb(
                    vec![
                        v(x * 0.7, 3.0 * 0.5, -2.7),
                        v(x * 1.5, 1.97 - 0.33 * x.abs(), -0.5),
                        v(x * 0.85, 1.35 - 0.2 * x.abs(), 2.4),
                    ],
                    vec![0.07, 0.1, 0.05],
                    5,
                ),
                0.05,
            );
        }
    }
}

fn body(cfg: &Cfg, f: &mut Field) {
    // under-robe, split by the stride
    f.add(
        robed::folded(
            &[v(0.9, 0.3, 9.6), v(1.7, -2.0, 7.6), v(2.3, -3.8, 5.9), v(2.45, -4.3, 4.2)],
            &[1.9, 2.05, 1.95, 2.1],
            &[0.05, 0.12, 0.18, 0.14],
            8,
            Folds { n: 7.0, twist: 0.5, seed: 1.0, soft: 0.4 },
        ),
        0.35,
    );
    mouth(cfg, f, v(2.4, -4.2, 4.7), v(0.05, -0.1, -1.0), 2.1, 0.7, 0.35, 1.0, 1.0);
    f.add(
        robed::folded(
            &[v(-0.9, 0.8, 9.6), v(-1.6, 1.9, 6.6), v(-2.05, 3.1, 4.8), v(-2.35, 4.5, 3.6)],
            &[1.9, 2.05, 2.05, 2.15],
            &[0.05, 0.12, 0.18, 0.14],
            8,
            Folds { n: 7.0, twist: 0.5, seed: 4.0, soft: 0.4 },
        ),
        0.35,
    );
    mouth(cfg, f, v(-2.15, 3.6, 4.4), v(-0.12, 0.72, -0.68), 2.1, 0.7, 0.35, 3.0, 1.0);
    // legs, after the hems are cut open
    robed::leg(cfg, f, [v(1.3, 0.0, 8.4), v(2.3, -3.9, 5.7), v(2.3, -4.7, 1.55)], v(0.15, -1.0, 0.0), FLOOR, 1.05, 1.0);
    robed::leg(cfg, f, [v(-1.3, 1.0, 8.4), v(-2.0, 2.4, 4.6), v(-2.4, 6.1, 1.75)], v(-0.2, -1.0, 0.0), FLOOR, 1.05, 1.0);
    // outer robe
    f.add(
        robed::robe(
            &[
                [5.6, 0.1, -0.2, 3.75, 3.9],
                [7.4, 0.0, 0.1, 3.0, 2.95],
                [9.2, 0.0, 0.1, 2.2, 2.0],
                [10.6, 0.0, -0.3, 2.25, 1.8],
                [12.4, 0.0, -0.9, 2.7, 1.9],
                [13.8, 0.0, -1.5, 2.3, 1.55],
                [14.7, 0.0, -1.9, 1.35, 1.2],
            ],
            13.0,
            &[[5.0, cfg.pick(0.3, 0.2)], [9.0, 0.16], [11.0, 0.06], [15.0, 0.03]],
            cfg.pick(0.35, 0.15),
            2.0,
            0.0,
        ),
        0.12,
    );
    f.add(limb(&[SH_R, v(0.0, -1.2, 14.0), SH_L], &[1.05, 1.2, 1.05], 6), 0.4);
    // crossed collar
    for [s, r] in [[1.0, 0.34], [-1.0, 0.4]] {
        let pp = vec![
            [v(0.0, -0.9, 14.2), v(s * 0.7, 0.75, 0.75)],
            [v(0.0, -1.6, 14.0), v(s, -0.35, 0.5)],
            [v(0.0, -1.4, 13.2), v(s * 0.42, -1.0, 0.1)],
            [v(0.0, -0.9, 12.2), v(-s * 0.12, -1.0, 0.0)],
            [v(0.0, -0.4, 11.0), v(-s * 0.6, -1.0, 0.0)],
        ];
        let pts = pp.iter().copied().map(|[c, d]| f.surface_point(c, d.unit(), 5.0)).collect::<Vec<_>>();
        f.add(limb(&pts.into_iter().flatten().collect::<Vec<_>>(), &vec![cfg.pick(r, 0.5); 5], 8), 0.08);
    }
}

/// Patched stole laid over the robe: from the left shoulder across to the right hip, front and back.
fn kesa(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let robe = f.clone();
    let n = v(-0.78, 0.0, 0.62).unit(); // the edge runs from the left of the neck down to under the right arm
    let fn_ = move |p: V3| {
        let d = robe.sample(p);
        let edge = (p[0] + 0.7) * n[0] + (p[2] - 14.7) * n[2] + 0.6;
        let a = p[0].atan2(-(p[1] + 0.4));
        let low = 7.0 + 0.9 * (a + 0.9).sin() - p[2];
        let mut g = 0.0;
        if !cfg.fdm {
            // rice-field patches: long seams with staggered short ones
            let (u, vv) = (a * 2.6 / 1.45, (p[2] - 7.0) / 1.9);
            let c = u.floor();
            let vv = vv + 0.5 * modulo(c, 2.0);
            let (su, sv) = ((u - u.round()).abs() * 1.45, (vv - vv.round()).abs() * 1.9);
            g = 0.2 * (1.0 - su.min(sv) / 0.17).clamp(0.0, 1.0);
        }
        let rim = cfg.pick(0.16, 0.12) * (1.0 - (edge + 0.3).abs() / 0.3).clamp(0.0, 1.0);
        smax(smax(d - cfg.pick(0.4, 0.55) + g - rim, edge * 0.9, 0.3), low, cfg.pick(0.4, 0.6))
    };
    f.add(Func(fn_, v(-4.4, -5.0, 6.0), v(3.4, 5.0, 14.6)), cfg.pick(0.08, 0.35));
    // cord and ring that hold it at the left breast
    let p = f.surface_point(v(0.6, -1.0, 12.7), v(0.55, -1.0, 0.0), 5.0).ok_or("no robe under the clasp")?;
    f.add(Ring(p + v(0.05, -0.1, 0.0), v(0.45, -1.0, 0.1).unit(), 0.55, cfg.pick(0.26, 0.48)), 0.05);
    f.add(
        yokai::rod(cfg, &[p + v(0.0, -0.1, -0.5), p + v(0.25, -0.45, -1.6), p + v(0.1, -0.5, -2.7)], &[0.31, 0.33, 0.4], 5),
        0.08,
    );
    Ok(())
}

fn sash(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.38, 0.55);
    for [z, o] in [[9.35, 0.0], [10.0, 0.4]] {
        let mut pp = Vec::new();
        for t in linspace(0.0, 2.0 * PI, 25) {
            let u = v(t.cos(), t.sin(), 0.0);
            let c = v(0.0, 0.0, z + 0.2 * (t + o).sin());
            let p = f.surface_point(c, u, 5.0);
            pp.push(p.map_or(c + u * 2.5, |p| p));
        }
        let mut q = pp[..24].to_vec();
        for _ in 0..4 {
            q = (0..24).map(|i| q[i] * 0.5 + (q[(i + 23) % 24] + q[(i + 1) % 24]) * 0.25).collect();
        }
        q.push(q[0]);
        f.add(limb(&q, &[r; 25], 2), 0.05);
    }
    let k = v(1.35, -2.35, 9.7);
    f.add(Sphere(k, 0.75), 0.1);
    for q in [[v(0.3, -0.7, -1.3), v(0.2, -1.2, -3.0)], [v(0.9, -0.3, -1.1), v(1.5, -0.9, -2.4)]] {
        f.add(yokai::rod(cfg, &[k, k + q[0], k + q[1]], &[r, r, r], 6), 0.06);
        f.add(Sphere(k + q[1], r * 1.4), 0.08);
    }
}

/// Cuts the end of a cloth tube off at p with a gently waved edge and, on resin, hollows it to `depth`.
fn mouth(cfg: &Cfg, f: &mut Field, p: V3, d: V3, r: f64, depth: f64, wave: f64, seed: f64, wall: f64) {
    let mm = axes(d, SKEW);
    let loc = move |at: V3| {
        let q = v(at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [x, y, z] = mm.inv(q).0;
        v((x * x + y * y).sqrt(), y.atan2(x), z)
    };
    let cut = move |p: V3| {
        let V3([q, a, z]) = loc(p);
        ((wave * (3.0 * a + seed).sin() * (q / r).clamp(0.0, 1.0) - z) * 0.85).max((q - r - 1.3).max(z - r - 2.0))
    };
    let b = r + 3.4;
    f.sub(Func(cut, p - V3::splat(b), p + V3::splat(b)), cfg.pick(0.35, 0.6));
    if !cfg.fdm {
        let hollow = move |p: V3| {
            let V3([q, _, z]) = loc(p);
            smax(q - (r - wall), -z - depth, 0.3)
        };
        f.sub(Func(hollow, p - V3::splat(b), p + V3::splat(b)), 0.25);
    }
}

/// Wide sleeve, its long pocket hanging from the forearm.
fn sleeve(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, wr: V3, drop: V3, seed: f64) {
    let d = (wr - el).unit();
    let m = el + (wr - el) * 0.62;
    f.add(
        robed::folded(
            &[sh, (sh + el) / 2.0, el, m],
            &[1.15, 1.35, 1.5, 1.5],
            &[0.04, 0.1, 0.1, 0.03],
            8,
            Folds { n: 5.0, twist: 0.4, seed, soft: 0.25 },
        ),
        0.3,
    );
    f.add(
        yokai::cloth(
            cfg,
            &[(sh + el) / 2.0 + v(0.0, 0.1, -0.5), el + v(0.0, 0.0, -0.7), m + v(0.0, 0.0, -0.5)],
            &[el + drop + (sh - el) * 0.22, el + drop * 1.12 + d * 0.8, m + drop * 0.95 + d * 0.3],
            &Drape {
                wave: 0.36,
                n: 1.6,
                rag: 0.25,
                seed,
                belly: 0.5,
                out: d.cross(v(0.0, 0.0, 1.0)),
                half: Some(cfg.pick(0.5, 0.62)),
                ..Drape::default()
            },
        ),
        0.4,
    );
    mouth(cfg, f, m, d, 1.5, 0.6, 0.08, seed, 1.0);
    f.add(Ring(m - d * 0.12, d.unit(), 1.3, cfg.pick(0.34, 0.5)), 0.12); // hem
}

/// Hand closed round a rod of radius rh through c along ax; back: where the back of the hand looks.
fn fist(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, back: V3, rh: f64, thumb: f64) {
    let ax = ax.unit();
    let b = (back - ax * back.dot(ax)).unit();
    let sd = ax.cross(b);
    let r = cfg.pick(0.34, 0.5);
    f.add(Ellipsoid(c + b * (rh + 0.42), v(1.0, 0.6, 0.95), M3([ax, b, sd])), 0.15);
    let ring = |a: f64, z: f64| c + ax * z + (b * a.cos() + sd * a.sin()) * (rh + r * 0.8);
    for z in cfg.choose(&[-0.87, -0.29, 0.29, 0.87][..], &[-0.75, 0.0, 0.75]).iter().copied() {
        f.add(
            limb(
                &[40.0, 85.0, 135.0, 185.0, 225.0]
                    .into_iter()
                    .map(f64::to_radians)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|a| ring(a, z))
                    .collect::<Vec<_>>(),
                &[r * 1.12, r * 1.05, r, r, r * 0.95],
                4,
            ),
            0.05,
        );
    }
    f.add(
        limb(
            &[
                c + b * (rh + 0.3) - sd * 0.6 + ax * 0.5 * thumb,
                c - sd * (rh + 0.42) + ax * 0.95 * thumb,
                c - sd * (rh * 0.5) - b * (rh + 0.4) + ax * 1.35 * thumb,
            ],
            &[r * 1.25, r * 1.15, r],
            4,
        ),
        0.1,
    );
}

fn arms(cfg: &Cfg, f: &mut Field) {
    sleeve(cfg, f, SH_R, EL_R, WR_R, v(-0.3, 0.9, -4.0), 1.0);
    sleeve(cfg, f, SH_L, EL_L, WR_L, v(0.9, 1.7, -4.3), 4.0);
    // staff
    let [a, b] = STAFF;
    let r = cfg.r_haft(0.45);
    let ax = (b - a).unit();
    f.add(limb(&[a, a * 0.6 + b * 0.4 + v(0.12, 0.0, 0.0), b], &[r * 1.05, r, r * 1.1], 6), 0.05);
    for t in [0.22, 0.42, 0.8] {
        f.add(Sphere(a + (b - a) * t + v(0.1, 0.02, 0.0), r * 1.3), 0.2); // knots of the wood
    }
    f.add(Ellipsoid(b, v(0.85, 0.8, 0.7), M3::ID), 0.2);
    f.add(limb(&[a, a + ax * 1.2], &[r * 1.35, r * 1.35], 2), 0.05); // iron shoe
    let g = a + (b - a) * 0.605 + v(0.08, 0.0, 0.0);
    robed::arm(f, SH_R, EL_R, WR_R, 1.0);
    f.add(limb(&[WR_R, g + v(0.1, 0.8, 0.0)], &[0.58, 0.6], 3), 0.15);
    fist(cfg, f, g, ax, v(0.45, 1.0, 0.0), r, 1.0);
    // prayer beads round the staff wrist
    let n = cfg.choose(17, 10);
    let w = WR_R + (EL_R - WR_R).unit() * 0.5;
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let z = -1.35 + 1.95 * t.cos();
        f.add(Sphere(w + v(0.95 * t.sin(), 0.1 + 0.2 * t.sin(), z), cfg.pick(0.36, 0.56)), 0.03);
    }
    f.add(yokai::rod(cfg, &[w + v(0.0, 0.1, -3.4), w + v(0.1, 0.2, -4.5)], &[0.34, 0.5], 3), 0.05);
    // plectrum arm
    robed::arm(f, SH_L, EL_L, WR_L, 1.0);
    let d = v(0.12, -0.42, 1.0).unit();
    let c = WR_L + (WR_L - EL_L).unit() * 0.95 + v(0.0, 0.0, 0.1);
    fist(cfg, f, c, d, v(0.45, 1.0, 0.3).unit(), 0.42, 1.0);
    let side = (v(1.0, -0.35, 0.0) - d * v(1.0, -0.35, 0.0).dot(d)).unit();
    let nr = side.cross(d);
    let mm = M3([side, nr, d]);
    let t2 = cfg.pick(0.42, 0.62);
    let bachi = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = mm.inv(q).0;
        let w = interp(z, &[-1.8, 1.0, 1.9, 3.2, 4.6], &[0.42, 0.42, 0.62, 1.5, 2.45]);
        smax(smax((x.abs() - w) * 0.8, y.abs() - t2, 0.12), (-1.9 - z).max(z - 4.5 - 0.1 * x * x * 0.6), 0.12)
    };
    f.add(Func(bachi, c - V3::splat(6.0), c + V3::splat(6.0)), 0.04);
    f.add(Sphere(c - d * 1.8, 0.62), 0.1);
}

fn hat(cfg: &Cfg, f: &mut Field) {
    let n = v(0.12, 1.0, 0.3).unit();
    let u = v(0.0, 0.0, 1.0).cross(n).unit();
    let rr = M3([u, n.cross(u), n]);
    let c = v(0.3, 2.3, 11.7);
    f.add(Cone(v(0.0, -0.4, 11.8), c, 1.4, 1.6), 0.3);
    yokai::straw_hat(cfg, f, c, rr, 3.5, 2.1, 0.1);
    let q = cfg.pick(0.3, 0.52);
    for s in [-1.0, 1.0] {
        // cord to the shoulders
        let pp = [(1.0, -0.9, 13.4, v(0.0, 1.0, 0.6)), (1.0, -1.2, 13.6, v(0.0, 0.2, 1.0)), (0.9, -1.3, 13.3, v(0.0, -1.0, 0.5))]
            .into_iter()
            .map(|(x, y, z, e)| f.surface_point(v(s * x, y, z), e.unit(), 6.0))
            .collect::<Vec<_>>();
        let pp = pp.into_iter().flatten().collect::<Vec<_>>();
        if pp.len() == 3 {
            f.add(limb(&pp, &vec![q; 3], 6), 0.06);
        }
    }
}

fn floor(cfg: &Cfg, rr: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let mut rng = Rng::new(12);
    let w = 3.1_f64;
    let (hs, ph) = (rng.uniforms(-0.09, 0.09, 12), rng.uniforms(0.0, 6.0, 12));
    let bt = rng.uniforms(-8.0, 8.0, 12);
    let fn_ = move |p: V3| {
        let [xx, yy, _] = p.0;
        let u = xx * 0.16_f64.cos() + yy * 0.16_f64.sin();
        let vv = -xx * 0.16_f64.sin() + yy * 0.16_f64.cos();
        let i = (u / w + 6.0).floor().clamp(0.0, 11.0) as usize;
        let e = (u / w - (u / w).round()).abs() * w;
        let b = (vv - bt[i]).abs();
        let mut h: f64 = FLOOR + hs[i] - 0.42 * (1.0 - e.min(b) / cfg.pick(0.24, 0.35)).clamp(0.0, 1.0);
        if !cfg.fdm {
            let x = u / w - (u / w).floor();
            let g = (9.5 * x * PI / 2.2 + 0.5 * (0.5 * vv + ph[i]).sin() + ph[i]).sin().abs();
            h = h - 0.13 * (1.0 - g / 0.35).clamp(0.0, 1.0);
        }
        let q = ((rr - 0.2 - (xx * xx + yy * yy).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - h * q) * 0.7
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.0))
}

fn base(cfg: &Cfg, g: &mut Field) {
    // the storage box, one side burst outward
    let bb = Local { c: v(3.7, 7.1, FLOOR), r: rot(0.0, 0.0, -24.0), s: 1.0 };
    let (xx, yy, hh, t) = (4.1, 1.8, 2.7, cfg.pick(0.42, 0.64));
    g.add(bb.cuboid(v(0.0, 0.0, hh / 2.0 - 0.2), v(xx, yy, hh / 2.0 + 0.2), 0.1, M3::ID), 0.04);
    g.sub(bb.cuboid(v(0.0, 0.0, hh * 0.5 + 0.95), v(xx - 2.0 * t, yy - 2.0 * t, hh * 0.5 + 0.1), 0.1, M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        g.add(bb.cuboid(v(s * (xx - 0.9), 0.0, 0.5), v(0.42, yy + 0.3, 0.75), 0.1, M3::ID), 0.05); // battens
    }
    g.sub(bb.cuboid(v(-1.0, -yy, hh), v(1.5, 1.0, 1.1), 0.05, rot(0.0, 24.0, 0.0)), 0.05); // burst front
    g.sub(bb.cuboid(v(0.7, -yy, hh - 0.1), v(0.8, 1.0, 1.0), 0.05, rot(0.0, -40.0, 0.0)), 0.05);
    // the lid, thrown off and leaning on the end of the box
    let diam = Local { c: v(-3.5, 9.0, 1.7), r: rot(0.0, -36.0, 14.0), s: 1.0 };
    g.add(diam.cuboid(v(0.0, 0.0, 0.0), v(2.5, 1.6, cfg.pick(0.42, 0.66)), 0.1, M3::ID), 0.05);
    for x in [-1.7, 1.7] {
        g.add(diam.cuboid(v(x, 0.0, 0.45), v(0.4, 1.6, 0.42), 0.1, M3::ID), 0.05);
    }
    // wrapping cloth trailing out over the broken side
    g.add(
        yokai::cloth(
            cfg,
            &[bb.p(v(-1.8, 0.4, 1.5)), bb.p(v(-0.2, 0.5, 1.7)), bb.p(v(1.6, 0.4, 1.5))],
            &[bb.p(v(-1.9, -1.5, 1.95)), bb.p(v(-0.3, -1.6, 1.8)), bb.p(v(0.9, -1.5, 1.9))],
            &Drape {
                wave: 0.25,
                n: 2.0,
                rag: 0.0,
                seed: 1.0,
                belly: 0.4,
                out: v(0.0, 0.0, 1.0),
                size: 7.0,
                half: Some(cfg.pick(0.42, 0.58)),
            },
        ),
        0.15,
    );
    g.add(
        yokai::cloth(
            cfg,
            &[bb.p(v(-1.9, -1.4, 1.95)), bb.p(v(-0.3, -1.5, 1.8)), bb.p(v(0.9, -1.4, 1.9))],
            &[bb.p(v(-1.4, -3.0, 0.25)), bb.p(v(0.4, -4.2, 0.2)), bb.p(v(2.0, -3.4, 0.25))],
            &Drape {
                wave: 0.3,
                n: 2.0,
                rag: 0.8,
                seed: 1.0,
                belly: 0.45,
                out: v(0.0, -0.5, 1.0),
                size: 8.0,
                half: Some(cfg.pick(0.42, 0.58)),
            },
        ),
        0.12,
    );
    // splinters of the box
    for [x, y, a, ln] in [[8.8, 2.6, 60.0, 1.2], [6.9, 1.2, -20.0, 0.9]] {
        g.add(Cuboid(v(x, y, FLOOR + 0.25), v(ln, cfg.pick(0.5, 0.6), cfg.pick(0.38, 0.56)), 0.08, rot(6.0, 5.0, a)), 0.04);
    }
    // scroll, half unrolled
    let ss = Local { c: v(-2.5, -9.0, FLOOR), r: rot(0.0, 0.0, -8.0), s: 1.0 };
    let (sc, sr) = (ss.c, ss.r);
    let sheet = move |u: f64, vv: f64| {
        let x = -1.6 + 4.2 * u;
        sc + sr * v(x, -1.25 + 2.5 * vv, 0.25 + 0.22 * (5.5 * u + 0.6).sin())
    };
    g.add(Cloth::new(sheet, cfg.pick(0.33, 0.5), 5.0), 0.05);
    for [x, r] in [[-1.9, 0.75], [2.7, 0.5]] {
        g.add(ss.cone(v(x, -1.2, r), v(x, 1.2, r), r, r), 0.05);
        g.add(ss.cone(v(x, -1.75, r), v(x, 1.75, r), cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.05);
    }
    if !cfg.fdm {
        for j in 0..5 {
            // columns of writing
            let x = -0.8 + 0.6 * j as f64;
            let z = 0.25 + 0.22 * (5.5 * (x + 1.6) / 4.2 + 0.6).sin() + 0.36;
            for y in [-0.7, -0.2, 0.3, 0.75] {
                g.sub(ss.cone(v(x, y - 0.13, z), v(x + 0.05 * (-1.0_f64).powf(j as f64), y + 0.13, z), 0.12, 0.12), 0.02);
            }
        }
    }
    // alms bowl on its side, coins
    let n = v(-0.35, -0.75, 0.42).unit();
    let c = v(8.0, -3.9, FLOOR + 1.15);
    g.add(Sphere(c, 1.5), 0.05);
    g.sub(
        Func(
            move |p: V3| 0.45 - ((p[0] - c[0]) * n[0] + (p[1] - c[1]) * n[1] + (p[2] - c[2]) * n[2]),
            c - V3::splat(1.9),
            c + V3::splat(1.9),
        ),
        0.05,
    );
    g.sub(Sphere(c + n * cfg.pick(0.3, 0.75), cfg.pick(0.92, 0.8)), 0.08);
    g.add(Ring(c + n * 0.42, n.unit(), 1.32, cfg.pick(0.3, 0.5)), 0.08);
    for (i, [x, y]) in cfg.choose(&[[6.6, -6.2], [5.4, -7.6], [7.4, -7.3], [5.9, -9.1]][..], &[]).iter().copied().enumerate() {
        let mm = Local { c: v(x, y, FLOOR + 0.12 + 0.05 * i as f64), r: rot(5.0 * i as f64 - 8.0, 6.0, 20.0 * i as f64), s: 1.0 };
        g.add(Ring(mm.p(v(0.0, 0.0, 0.1)), mm.r.0[2].unit(), 0.6, 0.32), 0.05);
        g.add(mm.cone(v(0.0, 0.0, -0.1), v(0.0, 0.0, 0.1), 0.45, 0.45), 0.0);
        g.sub(mm.cuboid(v(0.0, 0.0, 0.6), v(0.17, 0.17, 0.42), 0.03, M3::ID), 0.02);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r_top = base_dims(25.0).2;
    let mut f = yokai::new_field(cfg, 25.0, 29.0, 0.08);
    let mut g = yokai::new_field(cfg, 25.0, 8.0, 0.08);
    g.add(floor(cfg, r_top), 0.0);
    base(cfg, &mut g);
    body(cfg, &mut f);
    kesa(cfg, &mut f)?;
    sash(cfg, &mut f);
    arms(cfg, &mut f);
    hat(cfg, &mut f);
    head(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = HEAD.p(v(0.0, 1.0, 8.4))[2];
    figure(m, &[("head_top", head_top)])
}
