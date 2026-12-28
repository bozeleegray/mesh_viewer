//! Konaki-jiji, Small, 25 mm base: the old man who cries like a baby, from the folklore of Tokushima. A creature with the
//! body of an infant and the wrinkled face of an old man lies crying by a mountain path; whoever picks it up finds it growing
//! heavier and heavier, until it is a boulder that crushes them.
use crate::bases::base_dims;
use crate::geom::smoothstep;
use crate::geom::{M3, V3, linspace, modulo, rot, v};
use crate::kits::common::Sites;
use crate::kits::common::arange;
use crate::kits::edt::open;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::Displace;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.15, -1.35, 16.1), r: rot(3.0, 5.0, -9.0), s: 1.0 });
static MAN: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.5, -6.1, 8.3), r: rot(-6.0, -7.0, 10.0), s: 1.06 });
const PELVIS: V3 = v(0.0, 4.1, 6.5);
const CHEST: V3 = v(0.0, -1.3, 7.4);
const KNEE: V3 = v(-2.7, 2.6, 1.5);
/// Open hand from the wrist along d, its back toward n; s = +1 puts the thumb toward cross(n, d).
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, n: V3, s: f64, spread: f64, curl: f64, size: f64, k: f64) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let x = n.cross(d);
    let c = wr + d * 0.85 * size;
    f.add(Ellipsoid(c, v(0.85 * size, 0.46 * size, 0.95 * size), M3([x, n, d])), 0.15);
    let m = cfg.choose(4, 3);
    for i in 0..m {
        let q = i as f64 / (m as f64 - 1.0) * 2.0 - 1.0;
        let p0 = c + x * q * 0.6 * size + d * 0.55 * size;
        let vv = (d + x * q * spread * 1.6).unit();
        let ln = (1.55 - 0.22 * q * q) * size;
        let pp = vec![p0, p0 + vv * ln * 0.5 + n * 0.16 * size, p0 + vv * ln - n * curl * size];
        f.add(limb(&pp, &[cfg.pick(0.32, 0.46) * size.powf(0.5), cfg.pick(0.33, 0.5), cfg.pick(0.29, 0.5)], 4), k);
    }
    let p0 = c + x * s * 0.55 * size - d * 0.3 * size;
    let pp = vec![p0, p0 + (x * s * 0.75 + d * 0.35) * size, p0 + (x * s * 1.0 + d * 1.0 - n * curl * 0.6) * size];
    f.add(limb(&pp, &[cfg.pick(0.36, 0.5), cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)], 4), k);
}

fn man(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    // trunk under the load, back bent
    f.add(Ellipsoid(PELVIS, v(2.2, 2.0, 1.9), M3::ID), 0.0);
    f.add(
        robed::folded(
            &[PELVIS, PELVIS * 0.5 + CHEST * 0.5 + v(0.0, 0.0, -0.35), CHEST],
            &[2.1, 1.9, 2.15],
            &[0.0, 0.14, 0.05],
            8,
            Folds { n: 9.0, twist: 0.5, seed: 1.0, soft: 0.0 },
        ),
        0.5,
    );
    f.add(Ellipsoid(CHEST, v(2.65, 1.9, 1.75), M3::ID), 0.6);
    f.add(limb(&[CHEST + v(0.0, -0.8, 0.1), MAN.p(v(0.0, 0.7, -0.9))], &[1.25, 1.0], 6), 0.4);
    for s in [-1.0, 1.0] {
        // crossed collar, round the neck
        let pp = [v(s * 1.1, 0.2, 1.7), v(s * 1.6, -1.3, 1.0), v(s * 1.0, -2.0, -0.2), v(-s * 0.4, -1.5, -1.4)]
            .into_iter()
            .map(|q| CHEST + q)
            .collect::<Vec<_>>();
        f.add(limb(&pp, &vec![cfg.pick(0.4, 0.5); 4], 6), 0.08);
    }
    for z in [-0.42, 0.42] {
        // sash
        let c = PELVIS + v(0.0, -1.75 + z, 0.15);
        let ring = linspace(0.0, 2.0 * PI, 33)
            .map(|a| c + v(2.15 * a.sin(), 0.08 * (3.0 * a).sin(), 2.05 * a.cos()))
            .collect::<Vec<_>>();
        f.add(limb(&ring, &vec![0.42; 33], 2), 0.06);
    }
    // skirt of the kimono, hitched over the thighs and flapping behind
    for (i, V3([a0, a1, ll])) in [v(-2.0, 0.05, 3.7), v(-0.05, 2.0, 3.4)].into_iter().enumerate() {
        let fn_ = |u: f64, vv: f64| {
            let a = a0 + (a1 - a0) * u;
            let r = 2.15 + 0.75 * vv;
            let fold = 0.2 * vv * (9.0 * u + 2.0 * i as f64).sin();
            v(
                (r + fold) * a.sin(),
                2.8 + ll * vv + 0.3 * (6.0 * u).sin() * vv,
                6.55 + (r + fold) * 0.95 * a.cos() - 1.7 * vv.powf(1.6),
            )
        };
        f.add(Cloth::new(fn_, cfg.pick(0.36, 0.55), 7.0), 0.2);
    }
    // legs: right knee down, left foot braced
    let toe_l = v(4.6, -0.3, 0.6);
    for (s, hip, kn, an, heel, toe) in [
        (-1.0, PELVIS + v(-1.2, 0.0, -0.4), KNEE, v(-3.3, 7.3, 1.5), v(-3.4, 8.2, 2.1), v(-3.4, 8.9, 0.6)),
        (1.0, PELVIS + v(1.2, -0.2, -0.3), v(4.7, -0.5, 6.0), v(4.7, 2.2, 1.9), v(4.7, 2.5, 0.9), toe_l),
    ] {
        f.add(
            robed::folded(
                &[hip, hip * 0.5 + kn * 0.5, kn],
                &[1.6, 1.5, 1.2],
                &[0.0, 0.17, 0.0],
                8,
                Folds { n: 7.0, twist: 0.6, seed: s, soft: 0.0 },
            ),
            0.4,
        );
        f.add(Ellipsoid(kn, v(1.15, 1.15, 1.15), M3::ID), 0.25);
        let d = (an - kn).unit();
        let ll = (an - kn).len();
        let shin = limb(
            &[kn, kn * 0.6 + an * 0.4 + (if s > 0.0 { v(0.0, 0.35, 0.0) } else { v(0.0, 0.0, 0.3) }), an],
            &[1.1, 1.18, 0.75],
            6,
        );
        let ax = (d + v(0.3 * s, 0.1, 0.0)).unit();
        let ((lo, hi), relief) = (shin.bbox(), cfg.pick(0.17, 0.0));
        let wrapped = move |p: V3| {
            let t = ax.dot(p - kn);
            let on = ((t - 1.5) / 0.3).clamp(0.0, 1.0) * ((ll - 0.3 - t) / 0.3).clamp(0.0, 1.0);
            shin.at(p) + relief * on * (-((modulo(t / 0.68, 1.0) - 0.5) / 0.17).powi(2)).exp()
        };
        f.add(Func(wrapped, lo, hi), 0.2);
        f.add(Ring(kn + d * 1.35, d.unit(), 0.98, cfg.pick(0.28, 0.42)), 0.06); // gaiter tie
        f.add(limb(&[an, heel, (heel + toe) / 2.0 + v(0.0, 0.0, 0.25), toe], &[0.72, 0.68, 0.72, 0.6], 6), 0.15);
        if s > 0.0 {
            // straw sandal on the braced foot, with its cords
            f.add(Cuboid((heel + toe) / 2.0 + v(0.0, -0.25, -0.42), v(0.95, 2.05, 0.3), 0.28, M3::ID), 0.04);
            for y in [0.55, 1.25] {
                f.add(
                    limb(&[v(3.75, y + 0.5, 0.6), v(4.65, y, 1.62), v(5.6, y + 0.5, 0.6)], &vec![cfg.pick(0.25, 0.42); 3], 6),
                    0.04,
                );
            }
            for x in [-0.55, -0.18, 0.18, 0.55] {
                f.add(Sphere(toe + v(x, -0.45 + 0.4 * x * x, 0.12), cfg.pick(0.3, 0.36)), 0.05);
            }
        } else {
            // sole turned up behind, toes dug in
            f.add(limb(&[heel + v(0.0, 0.35, 0.1), toe + v(0.0, 0.3, 0.6)], &[0.85, 0.9], 6), 0.05);
            for y in [0.2, 0.8] {
                f.add(
                    limb(
                        &[an + v(-0.85, y, -0.3), an + v(0.0, y - 0.1, 0.95), an + v(0.85, y, -0.3)],
                        &vec![cfg.pick(0.25, 0.42); 3],
                        6,
                    ),
                    0.04,
                );
            }
        }
    }
    // arms: the right one planted and buckling, the left clutching at the air
    let sh = CHEST + v(-2.3, -0.5, 0.3);
    let el = v(-5.5, -2.6, 4.6);
    let wr = v(-4.6, -5.0, 1.7);
    f.add(
        robed::folded(
            &[sh, (sh + el) / 2.0, el],
            &[1.35, 1.3, 1.45],
            &[0.0, 0.18, 0.02],
            8,
            Folds { n: 7.0, twist: 0.8, seed: 2.0, soft: 0.0 },
        ),
        0.45,
    );
    f.add(limb(&[el, (el + wr) / 2.0, wr], &[0.95, 0.88, 0.62], 6), 0.1);
    f.add(Ring(el + (wr - el) * 0.16, (wr - el).unit(), 1.1, cfg.pick(0.36, 0.48)), 0.12); // sleeve hem
    hand(cfg, f, wr, v(-0.12, -1.0, -0.42), v(0.1, -0.3, 1.0), -1.0, 0.4, 0.25, 1.1, 0.05);
    let sh = CHEST + v(2.3, -0.5, 0.4);
    let el = v(5.4, -3.6, 5.9);
    let wr = v(5.2, -7.0, 7.0);
    f.add(
        robed::folded(
            &[sh, (sh + el) / 2.0, el],
            &[1.35, 1.3, 1.45],
            &[0.0, 0.18, 0.02],
            8,
            Folds { n: 7.0, twist: -0.8, seed: 4.0, soft: 0.0 },
        ),
        0.45,
    );
    let bag = |u: f64, vv: f64| {
        let p = (0..3).map(|k| sh[k] + (el[k] - sh[k]) * (0.2 + 0.95 * u)).collect::<Vec<_>>();
        v(p[0] + 0.25 * (8.0 * u).sin() * vv, p[1] + 0.35 * vv, p[2] - (1.5 + 1.2 * (PI * u.clamp(0.0, 1.0) * 0.8).sin()) * vv)
    };
    f.add(Cloth::new(bag, cfg.pick(0.5, 0.6), 6.0), 0.3);
    let d = (wr - el).unit();
    f.add(Ring(el + d * 0.35, d.unit(), 1.1, cfg.pick(0.36, 0.48)), 0.12);
    f.add(limb(&[el, (el + wr) / 2.0, wr], &[0.95, 0.88, 0.62], 6), 0.1);
    hand(cfg, f, wr, v(0.05, -1.0, 0.5), v(0.1, 0.5, 1.0), -1.0, 0.5, 0.45, 1.12, 0.05);
    for [a, b] in [[v(-5.5, -2.6, 4.6), v(-4.6, -5.0, 1.7)], [v(5.4, -3.6, 5.9), v(5.2, -7.0, 7.0)]] {
        // cloth hand guards, tied
        f.add(Ring(b - (b - a).unit() * 0.35, (b - a).unit(), 0.62, cfg.pick(0.24, 0.36)), 0.05);
        f.add(Ring(b - (b - a).unit() * 1.5, (b - a).unit(), 0.76, cfg.pick(0.24, 0.36)), 0.05);
    }
    man_head(cfg, f);
}

fn man_head(cfg: &Cfg, f: &mut Field) {
    let ll = &MAN;
    // chin
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.1, 0.45), v(1.5, 1.7, 1.5), M3::ID), 0.2),
        add(ll.ell(v(0.0, -0.45, -0.75), v(1.15, 1.2, 1.15), M3::ID), 0.35),
        add(ll.ell(v(0.0, -1.2, -1.55), v(0.6, 0.45, 0.4), M3::ID), 0.25),
    ];
    for s in [-1.0, 1.0] {
        // cheekbone
        ops.push(add(ll.ell(v(s * 0.85, -1.05, -0.35), v(0.5, 0.5, 0.4), M3::ID), 0.2));
        ops.push(sub(ll.ell(v(s * 0.62, -1.62, 0.12), v(0.46, 0.4, 0.34), M3::ID), 0.1));
        ops.push(add(ll.sphere(v(s * 0.6, -1.27, 0.12), 0.38), 0.02));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.2, -1.72, 0.42)), ll.p(v(s * 0.65, -1.62, 0.7)), ll.p(v(s * 1.2, -1.15, 0.62))],
                &[cfg.pick(0.23, 0.32), cfg.pick(0.25, 0.34), 0.2],
                6,
            ),
            0.06,
        ));
        ops.push(add(ll.ell(v(s * 1.5, 0.15, -0.05), v(0.26, 0.42, 0.6), M3::ID), 0.08));
        ops.push(sub(
            limb(
                &[ll.p(v(s * 0.42, -1.75, -0.35)), ll.p(v(s * 0.85, -1.5, -0.8)), ll.p(v(s * 0.85, -1.35, -1.35))],
                &vec![cfg.pick(0.09, 0.1); 3],
                6,
            ),
            0.08,
        ));
        if !cfg.fdm {
            ops.push(sub(ll.sphere(v(s * 0.58, -1.68, 0.25), 0.13), 0.02)); // pupils turned up
        }
    }
    // clenched mouth
    ops.push(add(
        limb(&[ll.p(v(0.0, -1.5, 0.4)), ll.p(v(0.0, -1.95, -0.15)), ll.p(v(0.0, -2.02, -0.35))], &[0.22, 0.27, 0.34], 6),
        0.1,
    ));
    ops.push(sub(ll.ell(v(0.0, -1.72, -1.0), v(0.68, 0.42, cfg.pick(0.4, 0.34)), M3::ID), 0.05));
    ops.push(add(ll.ell(v(0.0, -1.3, -1.0), v(0.66, 0.36, 0.42), M3::ID), 0.02));
    if !cfg.fdm {
        ops.push(sub(
            limb(&[ll.p(v(-0.6, -1.5, -1.0)), ll.p(v(0.0, -1.72, -1.0)), ll.p(v(0.6, -1.5, -1.0))], &vec![0.07; 3], 6),
            0.02,
        ));
        for x in [-0.36, -0.12, 0.12, 0.36] {
            ops.push(sub(limb(&[ll.p(v(x, -1.72, -0.65)), ll.p(v(x, -1.72, -1.35))], &vec![0.055; 2], 6), 0.02));
        }
    }
    // headband
    ops.push(add(
        limb(
            &linspace(0.0, 2.0 * PI, 21)
                .map(|a| ll.p(v(1.55 * a.sin(), 0.1 - 1.78 * a.cos(), 1.02 + 0.12 * a.cos())))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.45); 21],
            2,
        ),
        0.04,
    ));
    for s in [-1.0, 1.0] {
        // knotted on the right temple
        ops.push(add(
            limb(
                &[
                    ll.p(v(-1.6, -0.3, 1.0)),
                    ll.p(v(-2.2, -0.45 - 0.2 * s, 1.1 + 0.4 * s)),
                    ll.p(v(-2.75, -0.35, 1.05 + 0.75 * s)),
                ],
                &[cfg.pick(0.3, 0.45), cfg.pick(0.33, 0.5), cfg.pick(0.28, 0.5)],
                6,
            ),
            0.05,
        ));
    }
    for i in 0..cfg.choose(15, 7) {
        // combed-back hair
        let a = -1.35 + 2.7 * i as f64 / (cfg.pick(15.0, 7.0) - 1.0);
        let pp = vec![
            ll.p(v(1.4 * a.sin(), -1.0 * a.cos(), 1.35 + 0.25 * a.cos())),
            ll.p(v(1.1 * a.sin(), 0.2, 1.65 + 0.35 * a.cos())),
            ll.p(v(0.2 * a.sin(), 1.2, 1.75)),
        ];
        ops.push(add(limb(&pp, &[cfg.pick(0.24, 0.4), cfg.pick(0.27, 0.45), 0.35], 6), 0.04));
    }
    f.apply_ops(&ops);
}

/// Fat infant body astride the traveller, turning to stone from the feet up.
fn infant(cfg: &Cfg, f: &mut Field, _rng: &mut Rng, seed: u64) {
    let gr = cfg.pick(0.13, 0.17);
    f.add(Ellipsoid(v(0.0, 2.5, 10.2), v(3.0, 2.7, 2.1), M3::ID), 0.0);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 1.35, 3.4, 9.9), v(1.65, 1.8, 1.7), M3::ID), 0.25); // buttocks
    }
    f.add(Ellipsoid(v(0.0, 1.35, 12.0), v(2.75, 2.5, 2.3), M3::ID), 0.6);
    f.add(Ellipsoid(v(0.0, 0.9, 13.6), v(2.5, 1.9, 1.5), M3::ID), 0.6);
    for s in [-1.0, 1.0] {
        // legs gripping the man's ribs
        let (hip, kn, an) = (v(s * 1.9, 2.0, 10.1), v(s * 4.0, -0.1, 9.2), v(s * 3.6, 0.3, 6.4));
        f.add(limb(&[hip, (hip + kn) / 2.0 + v(s * 0.2, 0.0, 0.35), kn], &[1.75, 1.75, 1.45], 6), 0.4);
        f.add(limb(&[kn, (kn + an) / 2.0 + v(s * 0.25, 0.0, 0.0), an], &[1.4, 1.35, 0.95], 6), 0.2);
        let ft = an + v(s * 0.2, -0.75, -0.55);
        f.add(Ellipsoid(ft, v(0.85, 1.35, 0.72), rot(14.0, 0.0, s * 12.0)), 0.2);
        for j in 0..cfg.choose(4, 3) {
            f.add(
                Sphere(
                    ft + v(s * (-0.5 + cfg.pick(0.34, 0.5) * j as f64) + s * 0.2, -1.2 + 0.1 * j as f64, -0.12),
                    cfg.pick(0.36, 0.45) - 0.03 * j as f64,
                ),
                0.05,
            );
        }
    }
    f.fill_voids();
    // stone: split blocks up to an uneven line round the belly
    let cell = cfg.pick(1.55, 2.2);
    let mut r2 = Rng::new(seed);
    let g = arange(-6.0, 7.0, cell).collect::<Vec<_>>();
    let mut pts = Vec::new();
    for i in 0..g.len().pow(3) {
        let q = [i / g.len() / g.len(), i / g.len() % g.len(), i % g.len()].map(|k| g[k] + r2.uniform(-0.42, 0.42) * cell);
        pts.push(V3(q) + v(0.0, 0.0, 9.0));
    }
    let warp = Noise3::new(1.3, seed + 2);
    let fine = Noise3::new(0.45, seed + 3);
    let line = r2.uniforms(-1.0, 1.0, pts.len());
    let tilt: Vec<V3> = pts.iter().map(|_| r2.normal3(0.0, 1.0) * cfg.pick(0.16, 0.06)).collect();
    let step = r2.uniforms(cfg.pick(-0.22, -0.15), 0.0, pts.len());
    let blocks = Sites::new(pts, cell);
    let (wide, deep) = (cfg.pick(0.42, 0.6), cfg.pick(0.26, 0.22));
    f.map(|p, d| {
        if d.abs() >= 0.9 {
            return d;
        }
        let w3 = warp.at(p);
        let [(i, d0), (_, d1)] = blocks.nearest::<2>(p + V3::splat(0.16 * w3), 5.0);
        let w = ((11.7 + 0.9 * line[i] - p[2]) / 0.5).clamp(0.0, 1.0);
        let up = ((13.1 - p[2] + 0.5 * w3) / 0.9).clamp(0.0, 1.0); // the cracks run on into the flesh
        let e = smoothstep(0.0, wide, d1 - d0);
        let rel = (p - blocks.pts[i]).dot(tilt[i]).clamp(-0.2, 0.2);
        d + up * deep * (1.0 - e) + w * (e * (step[i] + rel) + 0.05 * fine.at(p))
    });
    let r = cfg.pick(0.3, 0.45);
    let zc = 13.2;
    let mut ring = Vec::new();
    for a in linspace(-2.0, 2.0, 15) {
        if let Some(p) = f.surface_point(v(0.0, 1.3, zc), v(a.sin(), a.cos(), 0.0), 4.5) {
            if p[1] < 5.0 {
                ring.push(p);
            }
        }
    }
    // arms: the right round his throat, the left with a fist in his topknot
    for (s, sh, el, wr, hd) in [
        (-1.0, v(-2.3, 0.4, 13.2), v(-4.1, -2.7, 11.1), v(-2.9, -5.0, 8.0), v(-1.7, -5.6, 6.9)),
        (1.0, v(2.3, 0.4, 13.2), v(4.2, -2.9, 12.2), v(2.5, -5.0, 11.1), MAN.p(v(0.75, 0.0, 2.35))),
    ] {
        f.add(limb(&[sh, (sh + el) / 2.0 + v(s * 0.25, 0.0, 0.1), el], &[1.35, 1.45, 1.15], 6), 0.4);
        f.add(limb(&[el, (el + wr) / 2.0 + v(s * 0.15, 0.0, 0.0), wr], &[1.12, 1.25, 0.82], 6), 0.15);
        f.add(limb(&[wr, hd], &[0.7, 0.85], 6), 0.1);
        f.sub(Ring(wr, (hd - wr).unit(), 0.84, gr), 0.06);
        for q in [0.0, 0.42] {
            // rolls of fat at the elbow and on the forearm
            let c = el + (wr - el) * q;
            f.sub(
                Ring(
                    c + v(if q > 0.0 { s * 0.15 } else { 0.0 }, 0.0, 0.0),
                    (wr - el + (el - sh) * (if q == 0.0 { 0.9 } else { 0.0 })).unit(),
                    if q > 0.0 { 1.3 } else { 1.2 },
                    gr,
                ),
                0.12,
            );
        }
        let d = (hd - wr).unit();
        let o = (d.cross(v(0.0, 0.3, 1.0)) * s).unit();
        for j in 0..cfg.choose(4, 3) {
            let q = (j as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.46, 0.62);
            let u = d.cross(o);
            let p3 = vec![hd + d * 0.45 + u * q + o * 0.35, hd + d * 0.95 + u * q, hd + d * 0.75 + u * q - o * 0.55];
            f.add(limb(&p3, &vec![cfg.pick(0.36, 0.46); 3], 3), 0.04);
        }
    }
    // bib over the chest and belly, its cords tied in a bow behind
    let b = v(0.0, 1.2, 12.6);
    let bib = move |p: V3| {
        let (x, y, z) = (p[0] - b[0], p[1] - b[1], p[2] - b[2]);
        let a = x.atan2(-y);
        let shell = ((x / 2.95).powi(2) + (y / 2.72).powi(2) + (z / 3.3).powi(2)).sqrt() - 1.0;
        let span = ((a / 1.25).powi(2) + ((z + 0.2) / 2.6).powi(4)).sqrt() - 1.0;
        let hem = ((span + 0.24) / 0.05).clamp(0.0, 1.0);
        smax(shell * 2.7 - 0.17 * hem, (span * 2.0).max(y + 0.2), 0.1)
    };
    f.add(Func(bib, b - V3::splat(3.6), b + V3::splat(3.6)), 0.06);
    f.add(limb(&ring, &vec![r; ring.len()], 3), 0.05);
    let bk = ring[ring.len() / 2] + v(0.0, 0.3, 0.0);
    f.add(Ellipsoid(bk, v(0.55, 0.5, 0.5), M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[bk, bk + v(s * 1.15, 0.3, 0.95), bk + v(s * 2.1, 0.0, 0.45), bk + v(s * 1.15, 0.2, -0.3), bk],
                &vec![r * 1.1; 5],
                5,
            ),
            0.04,
        );
        f.add(limb(&[bk, bk + v(s * 0.6, 0.45, -1.0), bk + v(s * 1.1, 0.75, -2.2)], &[r, r, r * 1.1], 4), 0.04);
    }
}

fn face(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = &HEAD;
    f.add(ll.ell(v(0.0, 0.35, 0.3), v(3.1, 3.05, 2.85), M3::ID), 0.3);
    f.add(ll.ell(v(0.0, -0.55, -1.7), v(2.65, 2.2, 1.85), M3::ID), 0.7);
    // points of the front of the bare skull at local (x, z), moved outward by off
    let skull = f.clone();
    let at = |x: f64, z: f64, off: f64| {
        let p = skull.surface_point(ll.p(v(x, 0.0, z)), ll.r * v(0.0, -1.0, 0.0), 6.0).expect("the skull is solid");
        p + (p - ll.c).unit() * off
    };
    // forehead: heaped wrinkles, drawn up in the middle
    for j in 0..cfg.choose(4, 3) {
        let z = 1.35 + cfg.pick(0.42, 0.55) * j as f64;
        let (w, w5) = (1.75 - 0.22 * j as f64, cfg.pick(0.21, 0.27));
        let pp = linspace(-1.0, 1.0, 7).map(|x| at(x * w, z + 0.34 * (x * 2.6).cos() - 0.1, 0.02)).collect::<Vec<_>>();
        f.add(limb(&pp, &[0.1, w5, w5, w5, w5, w5, 0.1], 4), 0.12);
    }
    for s in [-1.0, 1.0] {
        // brow, squeezed eye, bags, crow's feet
        f.sub(Ellipsoid(at(s * 1.15, 0.2, 0.1), v(0.95, 0.45, 0.6), ll.r * rot(0.0, s * 14.0, 0.0)), 0.25);
        f.add(
            limb(
                &[at(s * 0.34, 1.38, 0.12), at(s * 0.95, 1.08, 0.24), at(s * 1.75, 0.6, 0.2), at(s * 2.35, 0.0, 0.05)],
                &[cfg.pick(0.33, 0.4), cfg.pick(0.4, 0.46), 0.36, 0.24],
                6,
            ),
            0.08,
        );
        f.add(Ellipsoid(at(s * 1.2, 0.18, -0.12), v(0.92, 0.6, 0.55), ll.r * rot(0.0, s * 16.0, 0.0)), 0.06);
        f.sub(
            limb(
                &[at(s * 0.45, 0.02, 0.2), at(s * 0.95, 0.3, 0.42), at(s * 1.5, 0.2, 0.42), at(s * 2.1, -0.25, 0.14)],
                &[0.14, cfg.pick(0.2, 0.19), cfg.pick(0.2, 0.19), 0.13],
                6,
            ),
            0.05,
        );
        f.add(
            limb(
                &[at(s * 0.55, -0.32, 0.03), at(s * 1.15, -0.5, 0.08), at(s * 1.8, -0.45, 0.02)],
                &[0.2, cfg.pick(0.28, 0.32), 0.18],
                6,
            ),
            0.08,
        );
        if !cfg.fdm {
            for (z0, dz) in [(0.25, 0.35), (-0.05, 0.02), (-0.32, -0.3)] {
                f.sub(limb(&[at(s * 2.12, z0, 0.02), at(s * 2.6, z0 + dz * 0.8, 0.0)], &[0.11, 0.08], 6), 0.05);
            }
        }
        // cheeks bunched up over the wail, folds, jowls
        f.add(Ellipsoid(at(s * 1.75, -1.05, -0.45), v(0.95, 0.8, 0.75), M3::ID), 0.2);
        f.add(ll.ell(v(s * 1.95, -0.85, -2.45), v(0.95, 1.15, 1.15), M3::ID), 0.35);
        f.sub(
            limb(
                &[at(s * 0.75, -0.55, 0.12), at(s * 1.35, -1.3, 0.12), at(s * 1.6, -2.2, 0.1), at(s * 1.35, -2.9, 0.05)],
                &vec![cfg.pick(0.13, 0.15); 4],
                6,
            ),
            0.12,
        );
        // ears with long lobes
        f.add(ll.ell(v(s * 3.05, 0.45, 0.05), v(0.42, 0.85, 1.05), rot(0.0, s * 8.0, s * 24.0)), 0.12);
        f.add(ll.ell(v(s * 3.1, 0.2, -1.15), v(0.42, 0.5, 0.75), M3::ID), 0.15);
        f.sub(ll.ell(v(s * 3.45, 0.2, 0.1), v(0.28, 0.42, 0.55), rot(0.0, s * 8.0, s * 24.0)), 0.12);
        // tears: a stream down the cheek and a fat drop flying off
        let pp = vec![at(s * 1.75, -0.3, 0.12), at(s * 2.1, -0.95, 0.12), at(s * 2.2, -1.7, 0.2), at(s * 2.15, -2.5, 0.3)];
        f.add(limb(&pp, &[cfg.pick(0.25, 0.3), cfg.pick(0.3, 0.36), cfg.pick(0.36, 0.42), cfg.pick(0.5, 0.54)], 6), 0.03);
        f.add(
            limb(
                &[at(s * 1.2, -0.45, 0.12), at(s * 1.28, -0.95, 0.2), at(s * 1.32, -1.4, 0.22)],
                &[0.18, cfg.pick(0.26, 0.32), cfg.pick(0.36, 0.42)],
                6,
            ),
            0.03,
        );
    }
    // mouth
    let m = at(0.0, -1.95, 0.0);
    f.add(Ellipsoid(m, v(1.62, 0.7, 1.5), ll.r), 0.3);
    f.sub(
        Ellipsoid(
            m + ll.r * v(0.0, -0.35, 0.0),
            v(cfg.pick(1.1, 0.95), cfg.pick(1.3, 0.9), cfg.pick(0.96, 0.8)),
            ll.r * rot(12.0, 0.0, 0.0),
        ),
        0.16,
    );
    f.add(ll.ell(v(0.0, -1.35, -2.5), v(0.72, 0.95, 0.4), rot(-12.0, 0.0, 0.0)), 0.08); // tongue
    f.add(ll.ell(v(0.0, -1.95, -1.1), v(0.85, 0.6, 0.27), M3::ID), 0.08); // gum
    for (x, z, h) in [(-0.32, -1.38, 0.36), (0.5, -1.4, 0.3)] {
        // the last teeth
        f.add(ll.cuboid(v(x, -2.32, z), v(cfg.pick(0.27, 0.36), 0.3, h), 0.12, M3::ID), 0.03);
    }
    // nose
    let n = at(0.0, -0.35, 0.25);
    f.add(limb(&[at(0.0, 0.75, 0.0), at(0.0, 0.1, 0.2), n], &[0.35, 0.45, 0.7], 6), 0.15);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(n + ll.r * v(s * 0.58, 0.18, -0.18), v(0.42, 0.42, 0.36), M3::ID), 0.08);
        if !cfg.fdm {
            f.sub(Sphere(n + ll.r * v(s * 0.34, -0.42, -0.52), 0.17), 0.05);
        }
    }
    // hair: a fringe of wild locks round the bald crown, one tuft on top, beard
    let t = cfg.pick(0.3, 0.5);
    for (nn, z0, r0, ln) in
        [(cfg.choose(19, 8), 0.6_f64, 0.98, 1.7), (cfg.choose(18, 8), -0.1, 1.0, 1.8), (cfg.choose(17, 7), -0.9, 1.0, 1.7)]
    {
        for i in 0..nn {
            let a = -1.75 + 3.5 * i as f64 / (nn - 1) as f64 + rng.uniform(-0.05, 0.05);
            let o = v(a.sin(), a.cos(), 0.0);
            let q = (1.0 - (z0 / 2.85).powi(2)).max(0.1).sqrt() * r0;
            let p0 = v(3.1 * o[0] * q, 0.35 + 3.05 * o[1] * q, z0);
            let l1 = ln * rng.uniform(0.8, 1.2);
            let side = v(o[1], -o[0], 0.0) * rng.uniform(-0.35, 0.35);
            let pp = vec![
                p0,
                p0 + o * 0.25 + side * 0.4 + v(0.0, 0.0, -0.45 * l1),
                p0 + (o * 0.65 + side) * l1 * 0.6 + v(0.0, 0.0, -0.8 * l1),
            ];
            f.add(
                limb(&pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(), &[t * 1.2, t * 1.3, cfg.pick(0.28, 0.5)], 5),
                0.03,
            );
        }
    }
    for (dx, h) in [(-0.95, 1.2), (0.0, 1.8), (0.85, 1.0)] {
        let pp = vec![v(0.1 + 0.2 * dx, 0.3, 3.0), v(0.1 + 0.5 * dx, 0.2, 3.1 + 0.5 * h), v(0.1 + dx, 0.55, 3.05 + 0.85 * h)];
        f.add(
            limb(&pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(), &[t * 1.4, t * 1.2, cfg.pick(0.24, 0.48)], 5),
            0.04,
        );
    }
    let nb = cfg.choose(9, 5);
    for i in 0..nb {
        let q = 2.0 * i as f64 / (nb as f64 - 1.0) - 1.0;
        let p0 = v(1.5 * q, -1.75 + 0.5 * q * q, -3.05 + 0.25 * q * q);
        let l1 = 1.7 - 0.6 * q * q + rng.uniform(-0.2, 0.2);
        let pp = vec![p0, p0 + v(0.15 * q, -0.45, -0.5 * l1), p0 + v(0.55 * q + 0.15 * (4.0 * i as f64).sin(), -0.35, -l1)];
        f.add(
            limb(&pp.iter().copied().map(|vv| ll.p(vv)).collect::<Vec<_>>(), &[t * 1.3, t * 1.35, cfg.pick(0.29, 0.5)], 5),
            0.06,
        );
    }
    if !cfg.fdm {
        // liver spots
        for (x, y, z, r) in [
            (1.5, -1.2, 2.4, 0.4),
            (-1.3, 0.4, 2.75, 0.45),
            (0.9, 1.4, 2.6, 0.35),
            (-2.0, -0.6, 1.9, 0.33),
            (1.9, 0.9, 2.0, 0.42),
        ] {
            let u = v(x / 3.1, (y - 0.35) / 3.05, (z - 0.3) / 2.85).unit();
            f.add(Sphere(ll.p(v(0.0, 0.35, 0.3) + u.zip(v(3.1, 3.05, 2.85), |a, b| a * b) * 0.98), r * 0.42), 0.18);
        }
    }
}

/// Mountain path burst into slabs that dip toward the planted hand and knee.
fn ground(cfg: &Cfg, rr: f64, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let mut rng = Rng::new(seed);
    let c0 = v(-1.6, -1.2, 0.0);
    let mut pp = vec![c0];
    for (k, (r, n)) in [(3.0, 6), (6.2, 10), (9.6, 13), (13.2, 17)].into_iter().enumerate() {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * (k % 2) as f64) / n as f64 + rng.uniform(-0.2, 0.2);
            pp.push(c0 + v(a.cos(), a.sin(), 0.0) * (r + rng.uniform(-0.7, 0.7)));
        }
    }
    let bump = |r: f64, at: f64, w: f64| (-((r - at) / w).powi(2)).exp();
    let lift: Vec<f64> = pp.iter().map(|q| 0.35 + 0.75 * bump((*q - c0).len(), 7.0, 2.6) * rng.uniform(0.35, 1.0)).collect();
    let dip: Vec<V3> = pp
        .iter()
        .map(|q| {
            let r = (*q - c0).len();
            (*q - c0) / (r + 1e-6) * rng.uniform(0.02, 0.13) * bump(r, 6.5, 4.5)
        })
        .collect();
    let tilt: Vec<V3> = dip.iter().map(|t| *t + v(rng.uniform(-0.03, 0.03), rng.uniform(-0.03, 0.03), 0.0)).collect();
    let slabs = Sites::new(pp, 3.0);
    let (warp, fine, mid) = (Noise2::new(1.6, seed + 1), Noise2::new(0.55, seed + 2), Noise2::new(2.6, seed + 3));
    let wd = cfg.pick(0.62, 0.7);
    let fn_ = move |p: V3| {
        let (at, wv) = (v(p[0], p[1], 0.0), 0.45 * warp.at(p[0], p[1]));
        let [(i, d0), (_, d1)] = slabs.nearest::<2>(at + v(wv, -wv, 0.0), 15.0);
        let e = smoothstep(0.2, 1.2, (d1 - d0) / wd);
        let h = lift[i] + (at - slabs.pts[i]).dot(tilt[i]);
        let h = h * e - 0.15 * (1.0 - e) + 0.05 * fine.at(p[0], p[1]) + 0.09 * mid.at(p[0], p[1]);
        let q = ((rr - 0.25 - p[0].hypot(p[1])) / 0.9).clamp(0.0, 1.0);
        (p[2] - 0.05 - h * q) * 0.7
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 2.4))
}

fn props(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // sedge hat, thrown off, resting on its brim
    let (c, rm) = (v(-8.0, 3.2, 1.5), rot(-14.0, -20.0, 0.0));
    let hat = move |p: V3| {
        let V3([x, y, z]) = rm.inv(p - c);
        let r = (x * x + y * y).sqrt();
        let a = y.atan2(x);
        let rib = cfg.pick(0.07, 0.0) * (18.0 * a).cos() * r.clamp(0.0, 1.0)
            + cfg.pick(0.05, 0.06) * (2.0 * PI * r / cfg.pick(0.7, 1.1)).cos();
        smax((z - 1.75 * (1.0 - r / 3.2) - 0.12 - rib) * 0.8, (r - 3.2).max(-z - 2.6), 0.2)
    };
    f.add(Func(hat, c - V3::splat(3.9), c + V3::splat(3.9)), 0.05);
    f.add(Sphere(c + rm * v(0.0, 0.0, 1.8), cfg.pick(0.42, 0.5)), 0.08);
    // cloth bundle with its knot
    let (b, rb) = (v(7.6, 5.6, 1.7), rot(6.0, -8.0, 32.0));
    let bb = Local { c: b, r: rb, s: 1.0 };
    let nz = Noise3::new(1.5, 5);
    f.add(Displace(bb.cuboid(v(0.0, 0.0, 0.0), v(2.1, 1.75, 1.5), 1.0, M3::ID), move |p: V3| 0.12 * nz.at(p), 0.12), 0.05);
    let kt = v(0.0, 0.0, 1.75);
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            f.add(
                limb(
                    &[
                        bb.p(kt),
                        bb.p(v(x * 1.0, y * 0.8, 1.45)),
                        bb.p(v(x * 1.62, y * 1.3, 0.65)),
                        bb.p(v(x * 1.62, y * 1.3, -0.6)),
                    ],
                    &[0.4, 0.33, cfg.pick(0.3, 0.36), 0.3],
                    6,
                ),
                0.12,
            );
            f.sub(
                limb(
                    &[bb.p(v(x * 0.35, y * 1.0, 1.6)), bb.p(v(x * 0.6, y * 1.7, 0.6)), bb.p(v(x * 0.5, y * 1.85, -0.7))],
                    &[0.08, 0.17, 0.08],
                    6,
                ),
                0.12,
            );
        }
    }
    f.add(bb.ell(kt, v(0.65, 0.55, 0.5), M3::ID), 0.06);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[bb.p(kt), bb.p(v(s * 0.9, 0.1, 2.4)), bb.p(v(s * 1.7, -0.1 * s, 2.35))],
                &[0.4, cfg.pick(0.48, 0.55), cfg.pick(0.33, 0.5)],
                4,
            ),
            0.05,
        );
    }
    // gourd on its cord
    let g = v(8.7, -2.6, 1.15);
    f.add(Sphere(g, 1.15), 0.0);
    f.add(Sphere(g + v(-0.55, -1.5, 0.05), 0.8), 0.3);
    f.add(limb(&[g + v(-0.8, -2.15, 0.1), g + v(-1.05, -2.8, 0.25)], &[0.36, cfg.pick(0.36, 0.5)], 6), 0.06);
    f.add(Ring(g + v(-0.33, -0.92, 0.0), v(-0.55, -1.5, 0.05).unit(), 0.68, cfg.pick(0.27, 0.4)), 0.05);
    f.add(
        limb(
            &[g + v(0.2, -0.8, 0.3), v(10.0, -3.9, 0.75), v(9.0, -5.9, 0.7), v(7.4, -5.9, 0.6)],
            &vec![cfg.pick(0.3, 0.5); 4],
            6,
        ),
        0.05,
    );
    // walking staff snapped in two, the breaks splintered
    let r = cfg.r_haft(0.5);
    for [a, e] in [[v(-9.4, -3.0, 0.85), v(-7.4, -7.6, 1.1)], [v(3.8, -9.9, 0.55), v(-2.2, -9.7, 1.05)]] {
        let d = (e - a).unit();
        f.add(limb(&[a, (a + e) / 2.0 + v(0.0, 0.0, 0.08), e], &[r, r * 1.08, r], 6), 0.05);
        f.add(Sphere(a * 0.6 + e * 0.4, r + 0.15), 0.2);
        let x = d.cross(v(0.0, 0.0, 1.0)).unit();
        for (i, V3([u, vv, ln])) in
            [v(-0.3, 0.1, 1.2), v(0.28, 0.2, 0.75), v(0.0, 0.4, 1.6)][..cfg.choose(3, 1)].iter().copied().enumerate()
        {
            let p = e + x * u + v(0.0, 0.0, vv * 0.5);
            f.add(Cone(p - d * 0.4, p + d * ln * 0.7 + v(0.0, 0.0, 0.2 * i as f64), 0.36, cfg.pick(0.31, 0.45)), 0.04);
        }
    }
    // tufts of mountain grass, loose stones
    for (x, y, n) in [(-6.8, 8.0, 7), (2.4, 10.2, 6), (9.8, 2.2, 5)] {
        for i in 0..cfg.choose(n, 4) {
            let a = 2.0 * PI * i as f64 / cfg.choose(n, 4) as f64 + 0.4;
            let o = v(a.cos(), a.sin(), 0.0);
            let h = rng.uniform(1.7, 3.0);
            let p = v(x, y, 0.2) + o * 0.3;
            f.add(
                limb(
                    &[p, p + o * 0.3 + v(0.0, 0.0, h * 0.6), p + o * cfg.pick(1.15, 0.6) + v(0.0, 0.0, h)],
                    &[0.42, cfg.pick(0.38, 0.52), cfg.pick(0.3, 0.5)],
                    4,
                ),
                0.05,
            );
        }
    }
    for (x, y, r0) in [
        (-10.0, -1.0, 0.8),
        (-6.2, -9.0, 0.7),
        (6.2, -8.4, 0.75),
        (0.4, -7.6, 0.6),
        (6.4, 9.0, 0.8),
        (-0.4, 7.8, 0.8),
        (-10.0, 6.0, 0.7),
        (1.4, -4.2, 0.7),
        (7.6, 1.2, 0.6),
    ] {
        let nn: Vec<V3> = (0..9).map(|_| rng.normal3(0.0, 1.0).unit()).collect();
        let faces: Vec<(V3, f64)> = nn.into_iter().map(|n| (n, rng.uniform(0.62, 0.95) * r0)).collect();
        let p = v(x, y, 0.75);
        let stone = move |at: V3| faces.iter().fold((at - p).len() - r0 * 1.1, |g, (n, o)| smax(g, n.dot(at - p) - o, 0.06));
        f.add(Func(stone, p - V3::splat(r0 * 1.2), p + V3::splat(r0 * 1.2)), 0.1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7575;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let (lo, hi, h) = (v(-rr, -rr, -0.7), v(rr, rr, 22.0), cfg.vox(0.088));
    let (mut f, mut porter, mut imp) = (Field::new(lo, hi, h), Field::new(lo, hi, h), Field::new(lo, hi, h));
    f.add(ground(cfg, r_top, seed), 0.0);
    props(cfg, &mut f, &mut rng);
    man(cfg, &mut porter, &mut rng);
    infant(cfg, &mut imp, &mut rng, seed);
    face(cfg, &mut imp, &mut rng);
    yokai::merge(&mut f, &porter, 0.1);
    let (nz, z0) = (f.n[2], f.lo[2]);
    for (line, stone) in f.d.chunks_mut(nz).zip(imp.d.chunks(nz)) {
        for (i, (d, s)) in line.iter_mut().zip(stone).enumerate() {
            // the stone settles into the man's back
            let k = 0.06 + 0.4 * ((11.0 - z0 - h * i as f64) / 1.5).clamp(0.0, 1.0);
            *d = -smax(-f64::from(*d), -f64::from(*s), k) as f32;
        }
    }
    if !cfg.draft {
        open(&mut f, cfg.pick(0.25, 0.42), 0.8, 0.13);
    }
    let head_top = HEAD.p(v(0.0, 0.35, 3.15))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
