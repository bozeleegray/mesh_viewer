//! Dretch, Small, 25 mm base: a goose thief who has picked the wrong goose.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, Pair, V3, linspace, modulo, rot, v};
use crate::kits::common::grain;
use crate::kits::limbs::limb;
use crate::kits::loft;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::kits::prims::Tri;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.5, -2.7, 14.2), r: rot(-10.0, 13.0, 6.0), s: 1.08 });
const BEAK: V3 = v(5.3, -3.6, 17.2);
const GB: V3 = v(7.2, 0.5, 13.7);
static GF: LazyLock<V3> = LazyLock::new(|| v(-0.55, -0.8, 0.22).unit());
const FIST: V3 = v(8.0, -1.1, 9.7);
const EGG: V3 = v(-8.7, -3.6, 14.6);
const TOE: V3 = v(-6.7, -4.4, 0.75);
/// Hip, knee, ankle and the way the foot points, right and left.
static LEGS: LazyLock<Pair<[V3; 4]>> = LazyLock::new(|| {
    Pair([
        [v(-2.7, 2.6, 4.2), v(-6.6, -0.6, 7.0), v(-5.9, 1.5, 1.5), v(-0.35, -1.0, 0.0).unit()],
        [v(2.7, 2.6, 4.2), v(6.4, -1.0, 6.6), v(5.8, 1.3, 1.5), v(0.42, -1.0, 0.0).unit()],
    ])
});
/// Shoulder, elbow and wrist, right and left.
const ARMS: Pair<[V3; 3]> =
    Pair([[v(-3.7, 0.8, 11.3), v(-7.6, 2.0, 9.0), v(-8.5, -1.9, 11.7)], [v(3.7, 1.2, 11.3), v(7.0, 4.6, 9.0), v(8.4, 0.9, 9.4)]]);
/// inside(p) in the frame ll, within r of its origin.
fn within(ll: Local, r: f64, inside: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim + 'static {
    Func(move |p: V3| inside(ll.inv(p)) * ll.s, ll.c - V3::splat(r), ll.c + V3::splat(r))
}

fn mass(f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 2.4, 4.4), v(4.3, 3.7, 3.3), M3::ID), 0.0);
    f.add(Ellipsoid(v(0.0, -0.6, 6.3), v(5.0, 4.7, 4.5), M3::ID), 1.2);
    f.add(Ellipsoid(v(0.2, -1.9, 4.3), v(4.4, 3.7, 2.9), M3::ID), 1.0); // hangs between the knees
    f.add(Ellipsoid(v(0.0, 1.6, 10.3), v(3.9, 3.1, 3.2), M3::ID), 1.3);
    f.add(Ellipsoid(v(0.0, 3.0, 11.2), v(3.2, 2.6, 2.9), M3::ID), 1.0); // hump
    f.add(limb(&[v(0.0, 2.0, 12.2), v(-0.2, 0.0, 13.2), HD.p(v(0.0, 1.0, 0.0))], &[2.5, 2.1, 2.2], 5), 0.8);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 2.1, -1.9, 9.7), v(1.75, 1.0, 1.35), rot(-20.0, 0.0, s * 18.0)), 0.5); // slack breast
        f.add(Ellipsoid(v(s * 2.5, 4.1, 10.7), v(1.3, 1.0, 2.0), rot(-12.0, s * 16.0, 0.0)), 0.5); // shoulder blade
        f.add(Ellipsoid(v(s * 2.0, 4.5, 3.4), v(1.9, 1.7, 1.9), M3::ID), 0.5); // buttock
        let [hip, kn, an, fw] = LEGS[s];
        f.add(limb(&[hip, hip * 0.5 + kn * 0.5 + v(0.0, 0.0, 0.3), kn], &[2.2, 1.65, 1.15], 6), 0.8);
        f.add(Sphere(kn + v(s * 0.15, -0.25, 0.15), 1.25), 0.3);
        f.add(limb(&[kn, kn * 0.6 + an * 0.4 + v(s * 0.1, 0.6, 0.0), an], &[1.0, 1.1, 0.72], 6), 0.35);
        f.add(limb(&[kn - fw * -0.6 + v(0.0, 0.0, -0.9), an + fw * 0.45 + v(0.0, 0.0, 0.7)], &[0.5, 0.42], 4), 0.3);
        f.add(Sphere(an - fw * 0.5 + v(0.0, 0.0, -0.35), 0.85), 0.3);
        let [sh, el, wr] = ARMS[s];
        f.add(Sphere(sh, 1.55), 0.8);
        f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.35, 1.05, 0.8], 5), 0.6);
        f.add(Sphere(el + (el * 2.0 - sh - wr).unit() * 0.25, 0.95), 0.2);
        f.add(limb(&[el, el * 0.62 + wr * 0.38, wr], &[0.85, 1.05, 0.64], 6), 0.25);
        let mm = axes(wr - el, SKEW);
        for o in [-0.45, 0.45] {
            f.add(limb(&[el * 0.55 + wr * 0.45 + mm.0[0] * o * 1.4, wr + mm.0[0] * o], &[0.42, 0.3], 3), 0.2);
        }
    }
    // rolls of slack skin under the breast and round the belly
    for [y, z, rx, r] in [[-3.9, 8.55, 3.5, 0.5], [-5.0, 3.5, 3.4, 0.62]] {
        f.add(
            limb(
                &linspace(-1.2, 1.2, 9)
                    .map(|t| v(rx * 1.15 * t.sin(), y + 3.3 * (1.0 - t.cos()), z + 1.1 * (1.0 - t.cos())))
                    .collect::<Vec<_>>(),
                &[0.3, r, r * 1.1, r, 0.3],
                3,
            ),
            0.4,
        );
    }
    // head
    f.add(HD.ell(v(0.0, 0.3, 0.9), v(2.95, 3.0, 2.45), M3::ID), 0.6);
    f.add(HD.ell(v(0.0, 1.3, 1.5), v(2.4, 2.3, 2.2), M3::ID), 0.5);
    f.add(HD.ell(v(0.0, -1.9, -0.1), v(2.35, 1.5, 1.15), M3::ID), 0.5);
    f.add(
        limb(
            &[v(-2.4, 0.3, -0.7), v(-2.1, -1.6, -2.7), v(0.0, -2.75, -3.75), v(2.1, -1.6, -2.7), v(2.4, 0.3, -0.7)]
                .into_iter()
                .map(|q| HD.p(q))
                .collect::<Vec<_>>(),
            &[1.0, 0.85, 0.95, 0.85, 1.0],
            6,
        ),
        0.4,
    );
    f.add(HD.ell(v(0.0, -0.9, -2.9), v(1.9, 1.8, 1.1), M3::ID), 0.5);
    for s in [-1.0, 1.0] {
        f.add(HD.ell(v(s * 2.05, -1.35, 0.15), v(0.95, 0.95, 0.8), M3::ID), 0.4); // cheek
    }
}

fn hide(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (n1, n2, n3) = (Noise3::new(1.5, seed + 1), Noise3::new(0.55, seed + 2), Noise3::new(1.35, seed + 3));
    f.map(|p, d| {
        if d.abs() >= 0.7 {
            return d;
        }
        let c = (1.0 - n3.at(v(p[0], p[1], p[2] * 1.8)).abs() / 0.36).clamp(0.0, 1.0);
        // wrinkles run round the body
        let crease = cfg.pick(0.17, 0.07) * c * c * (3.0 - 2.0 * c) * (0.55 + n1.at(v(p[2], p[0], p[1]))).clamp(0.0, 1.0);
        d - 0.1 * n1.at(p) - cfg.pick(0.07, 0.03) * n2.at(p).clamp(-0.4, 1.0) + crease
    });
}

fn toes(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let [_, _, an, fw] = LEGS[s];
        let ss = v(-fw[1], fw[0], 0.0);
        let ball = v(an[0], an[1], 0.85) + fw * 2.3;
        f.add(limb(&[an, an * 0.5 + ball * 0.5 + v(0.0, 0.0, 0.2), ball], &[0.8, 0.85, 0.9], 4), 0.3);
        f.add(Ellipsoid(ball, v(1.55, 0.95, 0.75), M3([ss, fw, v(0.0, 0.0, 1.0)])), 0.3);
        for [t, ln] in [[-0.62_f64, 1.9_f64], [-0.05, 2.4], [0.5, 2.1]] {
            let d = fw * t.cos() + ss * t.sin();
            let b = ball + ss * t.sin() * 1.1;
            let mut e = b + d * ln;
            if s < 0.0 && t < -0.5 {
                e = TOE + (b - TOE).unit() * 0.5;
            }
            f.add(limb(&[b, b * 0.45 + e * 0.55 + v(0.0, 0.0, 0.5), e], &[0.66, 0.6, 0.56], 5), 0.15);
            f.add(
                limb(
                    &[e + v(0.0, 0.0, 0.12), e + d * 0.75 + v(0.0, 0.0, 0.1), e + d * 1.35 - v(0.0, 0.0, 0.35)],
                    &[cfg.pick(0.46, 0.58), cfg.pick(0.4, 0.58), cfg.pick(0.32, 0.56)],
                    4,
                ),
                0.05,
            );
        }
    }
}

/// Fingers up round the egg.
fn egg_hand(cfg: &Cfg, f: &mut Field) {
    let wr = ARMS[-1.0][2];
    let up = (EGG - wr).unit();
    let mm = axes(up, SKEW);
    let c = EGG - up * 2.0;
    f.add(limb(&[wr, c], &[0.66, 0.85], 4), 0.25);
    f.add(Ellipsoid(c, v(1.2, 1.1, 0.75), mm), 0.25);
    f.add(Ellipsoid(EGG, v(1.45, 1.45, 1.95), rot(8.0, 14.0, 0.0)), 0.03);
    for [a, ln] in [[-28.0_f64, 0.55_f64], [62.0, 0.9], [118.0, 0.95], [205.0, 0.6]] {
        // azimuth round the egg: the front stays open
        let a = a.to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        let o = (o - up * o.dot(up)).unit();
        let r = 1.45 + 0.38;
        let pp = vec![
            c + o * 0.8,
            EGG - up * 1.0 + o * (r - 0.05),
            EGG - up * 0.2 * (1.0 - ln) + o * (r + 0.1),
            EGG + up * 0.8 * ln + o * (r - 0.15),
        ];
        f.add(limb(&pp, &[0.6, 0.58, cfg.pick(0.5, 0.58), cfg.pick(0.46, 0.58)], 5), 0.12);
        f.add(Sphere(pp[1], 0.6), 0.08);
        f.add(
            limb(
                &[pp[3], pp[3] + up * 0.6 - o * 0.25, pp[3] + up * 1.05 - o * 0.6],
                &[cfg.pick(0.42, 0.58), cfg.pick(0.38, 0.58), cfg.pick(0.32, 0.56)],
                4,
            ),
            0.05,
        );
    }
}

fn face(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HD;
    f.sub(ll.ell(v(0.0, -2.6, -1.75), v(1.75, 2.6, 1.45), M3::ID), 0.2);
    f.sub(ll.ell(v(0.0, -0.7, -1.6), v(1.1, 1.3, 0.9), M3::ID), 0.3);
    let ring = linspace(0.0, 2.0 * PI, 21)
        .map(|t| v(1.95 * t.cos(), -2.75 + 0.75 * t.cos().powi(2), -1.75 + 1.62 * t.sin()))
        .collect::<Vec<_>>();
    f.add(limb(&ring.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(), &vec![0.42; 2], 2), 0.2);
    // tongue
    f.add(
        limb(
            &[v(0.1, -0.4, -2.6), v(0.1, -1.8, -2.35), v(0.25, -3.0, -2.5), v(0.45, -3.9, -3.1)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[0.9, 0.85, 0.75, 0.55],
            6,
        ),
        0.15,
    );
    f.sub(
        limb(
            &[v(0.1, -1.6, -1.45), v(0.25, -3.0, -1.72), v(0.45, -4.1, -2.5)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[0.15, 0.2, 0.12],
            5,
        ),
        0.15,
    );
    for [x, z, ln, sg] in [
        [-1.45_f64, -0.62_f64, 0.8_f64, -1.0_f64],
        [-0.75, -0.3, 1.35, -1.0],
        [0.0, -0.22, 0.75, -1.0],
        [0.75, -0.3, 1.0, -1.0],
        [1.45, -0.62, 0.75, -1.0],
        [-1.5, -2.65, 1.3, 1.0],
        [-0.75, -3.15, 0.75, 1.0],
        [1.45, -2.75, 1.45, 1.0],
    ] {
        let p = v(x, -2.75 + 0.3 * x.abs(), z);
        let o = v(rng.uniform(-0.2, 0.2), -0.1, sg);
        let w = cfg.pick(0.42, 0.62);
        f.add(limb(&[ll.p(p - o * 0.25), ll.p(p + o * ln * 0.6), ll.p(p + o * ln)], &[w, w * 0.9, cfg.pick(0.3, 0.56)], 3), 0.06);
    }
    // snout, flat, with the nostrils to the front
    f.add(ll.ell(v(0.0, -3.1, 0.75), v(1.15, 0.7, 0.75), M3::ID), 0.25);
    for s in [-1.0, 1.0] {
        f.add(ll.sphere(v(s * 0.85, -3.15, 0.55), 0.5), 0.15);
        f.sub(ll.ell(v(s * 0.5, -3.75, 0.62), v(0.27, 0.45, 0.36), M3::ID), 0.08);
        // fold to the corner of the mouth
        f.add(
            limb(
                &[v(s * 1.05, -2.95, 0.35), v(s * 2.0, -2.5, -0.35), v(s * 2.35, -1.7, -1.3)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.25, 0.36, 0.3],
                5,
            ),
            0.2,
        );
    }
    for z in [1.35, 1.75] {
        f.sub(
            limb(
                &[-0.7, 0.0, 0.7].into_iter().map(|x| ll.p(v(x, -2.95 + 0.1 * x * x, z + 0.25 * x * x))).collect::<Vec<_>>(),
                &[0.1, cfg.pick(0.17, 0.2), 0.1],
                4,
            ),
            0.1,
        );
    }
    // right eye bulging
    let e = v(-1.35, -2.2, 1.75);
    f.sub(ll.sphere(e + v(0.0, -0.4, 0.0), 0.95), 0.2);
    f.add(ll.sphere(e, 0.98), 0.03);
    let look = ll.r.inv((BEAK - ll.p(e)).unit());
    let look = (v(0.3, -1.0, 0.12) + look * 0.4).unit();
    f.sub(ll.sphere(e + look * 1.02, cfg.pick(0.3, 0.36)), 0.04);
    for [sg, w] in [[1.0, 0.3], [-1.0, 0.32]] {
        f.add(
            limb(
                &linspace(0.0, PI, 9)
                    .map(|t| ll.p(e + v(1.1 * t.cos(), -0.42 - 0.35 * t.sin(), sg * 1.0 * t.sin())))
                    .collect::<Vec<_>>(),
                &[w, w],
                2,
            ),
            0.12,
        );
    }
    // brow flung up
    f.add(
        limb(
            &[v(-0.5, -2.65, 2.55), v(-1.4, -2.3, 3.05), v(-2.5, -1.4, 2.6)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[0.45, 0.6, 0.45],
            5,
        ),
        0.4,
    );
    // left eye screwed shut
    let c = v(1.35, -2.35, 1.6);
    f.add(ll.ell(c + v(0.0, 0.35, 0.0), v(1.0, 0.75, 0.8), M3::ID), 0.2);
    f.sub(
        limb(
            &[c + v(-0.75, -0.35, 0.0), c + v(0.0, -0.55, -0.14), c + v(0.95, 0.05, 0.12)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[0.14, cfg.pick(0.22, 0.25), 0.14],
            5,
        ),
        0.08,
    );
    f.add(
        limb(
            &[v(0.35, -2.95, 1.75), v(1.2, -2.85, 2.25), v(2.4, -1.8, 2.35)].into_iter().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[0.45, 0.6, 0.4],
            5,
        ),
        0.15,
    );
    for a in [-0.35, 0.1, 0.5] {
        let q = c + v(1.15, 0.15, 0.1);
        f.sub(limb(&[ll.p(q), ll.p(q + v(0.55, 0.55, a * 1.2))], &[cfg.pick(0.17, 0.2), 0.1], 3), 0.1);
    }
    // horn stubs, one broken
    for [s, ln] in [[-1.0, 1.7], [1.0, 0.8]] {
        let b = v(s * 1.45, -0.7, 3.0);
        let d = v(s * 0.35, 0.15, 1.0).unit();
        f.add(ll.sphere(b, 0.85), 0.3);
        f.add(
            limb(
                &[ll.p(b), ll.p(b + d * ln * 0.6), ll.p(b + d * ln + v(-s * 0.1, 0.25 * ln, 0.0))],
                &[0.75, 0.62, if s < 0.0 { cfg.pick(0.34, 0.52) } else { 0.55 }],
                5,
            ),
            0.06,
        );
    }
    // drool
    f.add(
        limb(
            &[ll.p(v(-0.75, -3.3, -3.6)), ll.p(v(-0.75, -3.65, -4.4)), ll.p(v(-0.72, -3.4, -5.1))],
            &[0.42, cfg.pick(0.35, 0.56), cfg.pick(0.44, 0.56)],
            4,
        ),
        0.12,
    );
}

/// Ragged bat ear: a cupped fan between a front rib and the tip.
fn ear(cfg: &Cfg, f: &mut Field, s: f64, tip: V3, up: V3) {
    let ll = *HD;
    let h = cfg.pick(0.35, 0.59);
    let tip = tip;
    let (a, b) = (ll.p(v(s * 2.5, -0.7, 1.6)), ll.p(v(s * 2.5, 0.9, -0.5)));
    let m = (a + b) / 2.0;
    let e1 = a * 0.45 + tip * 0.55 + up * 0.75;
    let e2 = b * 0.55 + tip * 0.45 - up * 0.75;
    let back = (tip - m).cross(up).unit() * s;
    let back = if back[1] > 0.0 { back } else { -back };
    let c = m * 0.55 + tip * 0.45 + back * 0.55;
    for t in [
        [a, e1, c],
        [e1, tip, c],
        [tip, e2 * 0.75 + tip * 0.25 + up * 0.3, c],
        [e2, b, c],
        [a, b, c],
        [e2 * 0.55 + tip * 0.45 + up * 0.5, e2, c],
    ] {
        f.add(Tri(t[0], t[1], t[2], h), 0.15);
    }
    f.add(limb(&[a, e1, tip], &[0.55, 0.44, cfg.pick(0.38, 0.54)], 6), 0.12);
    f.add(limb(&[b, e2], &[0.55, 0.42], 4), 0.15);
    f.add(limb(&[m, c - back * 0.1, c * 0.4 + tip * 0.6], &[0.6, 0.4, 0.3], 4), 0.2);
}

/// Navel, ribs, knobs of spine, warts, sores.
fn skin(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let p = f.surface_point(v(0.1, 0.0, 5.9), v(0.0, -1.0, 0.0), 9.0).expect("the belly");
    f.add(Ring(p + v(0.0, 0.1, 0.0), v(0.0, -1.0, 0.1).unit(), 0.62, 0.3), 0.3);
    f.sub(Ellipsoid(p, v(0.32, 0.8, 0.4), M3::ID), 0.12);
    for (z, y, d) in [
        (13.0, 2.4, v(0.0, 0.6, 1.0)),
        (12.0, 3.0, v(0.0, 1.0, 0.6)),
        (10.8, 3.0, v(0.0, 1.0, 0.2)),
        (9.5, 3.0, v(0.0, 1.0, 0.0)),
        (8.2, 2.5, v(0.0, 1.0, -0.05)),
        (7.0, 2.4, v(0.0, 1.0, -0.05)),
        (5.8, 2.4, v(0.0, 1.0, 0.0)),
    ] {
        if let Some(q) = f.surface_point(v(0.0, y * 0.5, z), d, 8.0) {
            f.add(Ellipsoid(q - d.unit() * 0.1, v(0.55, 0.6, 0.45), M3::ID), 0.2);
        }
    }
    for s in [-1.0, 1.0] {
        for z in [10.2, 9.3, 8.4] {
            let q = [0.3_f64, 0.6, 0.9, 1.2]
                .into_iter()
                .map(|t| f.surface_point(v(0.0, 1.5, z + 0.3), v(s * t.sin(), t.cos(), -0.25 * t.sin()), 7.0))
                .collect::<Vec<_>>();
            let q = q.into_iter().flatten().collect::<Vec<_>>();
            if q.len() == 4 {
                f.add(limb(&q, &[0.1, 0.3, 0.1], 4), 0.5);
            }
        }
    }
    let mut seg = vec![(v(0.0, 0.5, 4.5), v(0.0, 1.8, 11.5), 1.0), (HD.p(v(0.0, 0.5, 0.8)), HD.p(v(0.0, 1.2, 1.3)), 0.35)];
    seg.extend(LEGS.0.iter().map(|q| (q[0], q[1], 0.25)));
    seg.extend(ARMS.0.iter().map(|q| (q[0], q[1], 0.2)));
    let w = seg.iter().copied().map(|vv| vv.2).collect::<Vec<_>>();
    let mut done = Vec::new();
    for _ in 0..cfg.choose(230, 70) {
        let (a, b, _) = seg[rng.weighted(&w)];
        let d = rng.normal3(0.0, 1.0).unit();
        let q = f.surface_point(a + (b - a) * rng.unit(), d, 7.0);
        let r = [0.3, 0.36, 0.45, 0.6][rng.weighted(&[0.4, 0.3, 0.2, 0.1])];
        let Some(q) = q else { continue };
        let face = HD.r.inv(q - HD.c);
        if q[2] < 1.6 || done.iter().copied().any(|(vv, s)| (q - vv).len() < r + s + 0.35) || (face[1] < -1.2 && face.len() < 5.2)
        {
            continue;
        }
        done.push((q, r));
        f.add(Ellipsoid(q - d * 0.12, v(r, r, r * 0.8), axes(d, SKEW)), 0.12);
        if r > 0.4 && !cfg.fdm {
            f.sub(Sphere(q + d * r * 0.75, 0.24), 0.08);
        }
    }
}

fn goose(cfg: &Cfg, f: &mut Field) {
    let ss = GF.cross(v(0.0, 0.0, 1.0)).unit(); // to its right
    let uu = ss.cross(*GF);
    let mm = M3([ss, *GF, uu]);
    let p = |x: f64, y: f64, z: f64| GB + mm * v(x, y, z);
    f.add(Ellipsoid(GB, v(1.65, 2.5, 1.6), mm), 0.05);
    f.add(Ellipsoid(p(0.0, 1.2, -0.1), v(1.4, 1.5, 1.4), mm), 0.4);
    let neck = vec![p(0.0, 1.9, 0.5), p(0.0, 3.1, 1.9), p(-0.15, 2.9, 3.6), BEAK + v(1.75, 0.5, 2.0), BEAK + v(0.85, 0.15, 1.3)];
    f.add(limb(&neck, &[1.2, 0.86, 0.72, 0.76, 0.8], 8), 0.35);
    let hd = neck[neck.len() - 1];
    let d = (BEAK - hd).unit();
    let nn = axes(d, SKEW);
    f.add(Ellipsoid(hd, v(0.98, 0.98, 1.25), nn), 0.15);
    f.add(Sphere(hd + d * 0.75 + v(0.0, -0.2, 0.62), 0.36), 0.2); // knob of the bill
    f.add(limb(&[hd + d * 0.6, BEAK + d * 0.25], &[0.72, cfg.pick(0.46, 0.56)], 3), 0.08);
    let side = d.cross(v(0.0, -0.5, 1.0)).unit();
    for s in [-1.0, 1.0] {
        let q = hd + side * s * 0.86 + v(0.0, 0.0, 0.2);
        f.add(Sphere(q, 0.36), 0.02);
    }
    if !cfg.fdm {
        f.sub(limb(&[hd + d * 0.9 + v(-0.55, -0.4, -0.1), BEAK + d * 0.3 + v(-0.4, -0.35, 0.0)], &[0.1, 0.1], 3), 0.05);
        for j in 0..7 {
            // furrows down a goose's neck
            let a = 2.0 * PI * j as f64 / 7.0;
            let pp = neck[1..4]
                .iter()
                .copied()
                .zip([0.86, 0.72, 0.74].into_iter())
                .map(|(n, r)| n + (ss * a.cos() + *GF * a.sin()) * r)
                .collect::<Vec<_>>();
            f.sub(limb(&pp, &[0.06, 0.09, 0.05], 6), 0.08);
        }
    }
    // breast and back: rows of small feathers
    for (i, y) in [-1.6_f64, -0.8, 0.0, 0.8, 1.6].into_iter().enumerate() {
        let rr = (1.0 - (y / 2.6).powi(2)).max(0.05).sqrt();
        let n = cfg.choose(10, 7);
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64;
            let o = mm * v(a.cos(), 0.0, a.sin());
            let q = GB + mm * v(1.62 * rr * a.cos(), y, 1.58 * rr * a.sin());
            f.add(Ellipsoid(q - *GF * 0.15, v(0.52, 0.72, 0.26), M3([GF.cross(o), *GF, o]) * rot(-14.0, 0.0, 0.0)), 0.06);
        }
    }
    // tail
    let th = cfg.pick(0.36, 0.6);
    for j in [-2.0_f64, -1.0, 0.0, 1.0, 2.0] {
        f.add(
            loft::vane(p(0.3 * j, -1.8, 0.1), p(0.85 * j, -4.0 + 0.2 * j.abs(), 0.9), 0.55, ss, th, 0.0, V3::default(), 0.55, 10),
            0.05,
        );
    }
    // wings, up and beating
    for s in [-1.0, 1.0] {
        let u = (ss * s * (if (ss[0] * s) < 0.0 { 0.6 } else { 0.42 }) + uu * 0.95).unit();
        let b = -*GF;
        let n = u.cross(b).unit();
        let n = if n.dot(ss) * s > 0.0 { n } else { -n };
        let s0 = p(s * 1.15, 0.7, 0.9);
        let (el, wr) = (s0 + u * 1.7 + b * 0.7, s0 + u * 3.4 - b * 0.35);
        f.add(limb(&[s0, el, wr], &[0.85, 0.66, 0.6], 6), 0.25);
        for j in 0..5 {
            // primaries
            let t = (2.0 + 15.0 * j as f64).to_radians();
            let q = wr + (el - wr) * 0.12 * j as f64;
            f.add(
                loft::vane(
                    q,
                    q + (u * t.cos() + b * t.sin()) * (3.8 - 0.18 * j as f64) + n * 0.25,
                    0.62,
                    u * -t.sin() + b * t.cos(),
                    th,
                    0.15,
                    n,
                    0.55,
                    10,
                ),
                0.04,
            );
        }
        for j in 0..4 {
            // secondaries
            let t = (74.0 + 9.0 * j as f64).to_radians();
            let q = wr + (el - wr) * (0.62 + 0.2 * j as f64) - u * 0.35 * j as f64;
            f.add(
                loft::vane(
                    q,
                    q + (u * t.cos() + b * t.sin()) * (3.0 - 0.15 * j as f64),
                    0.62,
                    u * -t.sin() + b * t.cos(),
                    th,
                    0.15,
                    n,
                    0.55,
                    10,
                ),
                0.04,
            );
        }
        for j in 0..7 {
            // coverts
            let t = (8.0 + 13.0 * j as f64).to_radians();
            let q = wr * (1.0 - j as f64 / 7.0) + s0 * (j as f64 / 7.0) + n * 0.3;
            f.add(
                loft::vane(
                    q,
                    q + (u * t.cos() + b * t.sin()) * 1.9 + n * 0.05,
                    0.52,
                    u * -t.sin() + b * t.cos(),
                    cfg.pick(0.32, 0.45),
                    0.0,
                    V3::default(),
                    0.55,
                    10,
                ),
                0.04,
            );
        }
    }
    // legs through the fist, feet paddling below it
    let ax = (p(0.0, -0.3, -1.2) - FIST).unit();
    for s in [-1.0, 1.0] {
        let a = p(s * 0.6, -0.4, -1.1);
        let q = FIST + ss * s * 0.22;
        let ft = FIST - ax * 2.0 + ss * s * 0.95;
        f.add(limb(&[a, q, ft], &[cfg.pick(0.55, 0.6), cfg.pick(0.42, 0.52), cfg.pick(0.4, 0.52)], 5), 0.12);
        let d = (*GF * 0.8 - ax * 0.75 + ss * s * 0.25).unit();
        let w = d.cross(ax).unit();
        let tt = [-0.6_f64, 0.0, 0.6].into_iter().map(|vv| ft + d * 1.7 * vv.cos() + w * 1.7 * vv.sin()).collect::<Vec<_>>();
        for t in tt.iter().copied() {
            f.add(limb(&[ft, t], &[cfg.pick(0.42, 0.6), cfg.pick(0.36, 0.6)], 2), 0.06);
        }
        for (t0, t1) in tt.windows(2).map(|w| (w[0], w[1])) {
            f.add(Tri(ft, t0, t1, cfg.pick(0.35, 0.6)), 0.08);
        }
    }
    let wr = ARMS[1.0][2];
    let w = loft::grip(cfg, f, FIST, ax, (wr - FIST).unit(), 0.62, 0.68, 1.0, 0.8);
    f.add(limb(&[w, wr], &[0.8, 0.66], 3), 0.25);
}

fn gosling(cfg: &Cfg, f: &mut Field) {
    let d = v(-0.86, 0.5, 0.0).unit();
    let ss = v(d[1], -d[0], 0.0);
    let c = v(TOE[0], TOE[1], 0.0) - d * 3.75 + v(0.0, 0.0, 1.75);
    let mm = M3([ss, d, v(0.0, 0.0, 1.0)]);
    let fuzz = Arc::new(Noise3::new(0.4, 5));
    let fn_ = grain([(cfg.pick(0.05, 0.0), &fuzz)]);
    f.add(Displace(Ellipsoid(c, v(1.15, 1.45, 1.1), mm * rot(10.0, 0.0, 0.0)), fn_.clone(), 0.06), 0.1);
    f.add(Ellipsoid(c - d * 1.5 + v(0.0, 0.0, 0.45), v(0.6, 0.65, 0.5), mm), 0.3); // tail
    let hd = v(TOE[0], TOE[1], 0.0) - d * 1.75 + v(0.0, 0.0, 3.0);
    f.add(limb(&[c + d * 0.7 + v(0.0, 0.0, 0.4), hd], &[0.8, 0.6], 3), 0.2);
    f.add(Displace(Sphere(hd, 0.92), fn_.clone(), 0.06), 0.1);
    let b = (TOE + v(0.0, 0.0, 0.3) - hd).unit();
    f.add(limb(&[hd + b * 0.6, TOE + v(0.0, 0.0, 0.35)], &[0.58, cfg.pick(0.42, 0.55)], 3), 0.05);
    for s in [-1.0, 1.0] {
        f.sub(Sphere(hd + ss * s * 0.88 + d * 0.25 + v(0.0, 0.0, 0.2), cfg.pick(0.22, 0.27)), 0.03);
        f.add(Ellipsoid(c + ss * s * 1.0 - d * 0.3 + v(0.0, 0.0, 0.25), v(0.42, 0.85, 0.5), mm * rot(22.0, 0.0, 0.0)), 0.05);
        let ft = (c + ss * s * 0.6).with_z(0.4);
        f.add(limb(&[c + ss * s * 0.6 - v(0.0, 0.0, 0.7), ft], &[0.45, 0.45], 2), 0.1);
        f.add(Tri(ft - d * 0.2, ft + d * 0.9 + ss * 0.5, ft + d * 0.9 - ss * 0.5, cfg.pick(0.33, 0.5)), 0.08);
    }
}

fn nest(cfg: &Cfg, g: &mut Field, rng: &mut Rng) {
    let c = v(2.3, -8.0, 0.35);
    for _ in 0..cfg.choose(46, 26) {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(1.9, 2.75);
        let t = a + PI / 2.0 + rng.normal(0.0, 0.35);
        let (o, d) = (v(a.cos() * 1.15, a.sin() * 0.85, 0.0), v(t.cos(), t.sin(), rng.normal(0.0, 0.12)));
        let m = c + o * r + v(0.0, 0.0, rng.uniform(0.0, 0.8) * (1.4 - (r - 2.35).abs()));
        let ln = rng.uniform(1.0, 1.7);
        let q = vec![m - d * ln - o * 0.25, m, m + d * ln - o * 0.25];
        g.add(limb(&q, &vec![cfg.pick(0.33, 0.55); 2], 3), 0.05);
    }
    g.add(Ellipsoid(c - v(0.0, 0.0, 0.1), v(2.4, 1.8, 0.6), M3::ID), 0.2);
    for (x, y, r) in [(-0.85, 0.35, 20.0), (0.95, 0.55, 80.0)] {
        g.add(Ellipsoid(c + v(x, y, 0.95), v(0.95, 1.25, 0.95), rot(12.0, 0.0, r)), 0.03);
    }
    // the trodden one: a cup of shell with a broken rim, yolk running out
    let ll = Local { c: c + v(0.3, -0.95, 0.85), r: rot(25.0, 10.0, 0.0), s: 1.0 };
    let (n, hole) = (7.0, cfg.pick(0.0, 0.3));
    let cup = move |p: V3| {
        let r = p.len();
        let shell = smax(r - 1.05, 0.62 - hole - r, 0.05);
        let rim = (modulo(p[1].atan2(p[0]) / (2.0 * PI) * n, 1.0) - 0.5).abs() * 2.0;
        smax(shell, p[2] - 0.25 - 0.3 * rim, 0.05)
    };
    g.add(within(ll, 1.3, cup), 0.03);
    g.add(ll.ell(v(0.0, 0.0, -0.35), v(0.62, 0.62, 0.5), M3::ID), 0.05);
}

/// Four pickets on their rails, one of them snapped.
fn fence(cfg: &Cfg, g: &mut Field) {
    let cfg = *cfg;
    let pp = vec![[105.0_f64, 0.1, 6.2, 0.0], [127.0, -0.12, 6.9, 0.0], [149.0, 0.22, 4.2, 1.0], [171.0, 0.05, 6.4, 0.0]];
    let mut tops = Vec::new();
    for [a, lean, h, broken] in pp.iter().copied() {
        let a = a.to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        let s = v(0.0, 0.0, 1.0).cross(o);
        let u = (v(0.0, 0.0, 1.0) + s * lean - o * 0.06).unit();
        let x = o.cross(u).unit();
        let ll = Local { c: o * 9.75, r: M3([x, u.cross(x), u]), s: 1.0 };
        let (w, t) = (cfg.pick(0.8, 0.95), cfg.pick(0.43, 0.62));
        let b = broken;
        let slat = move |p: V3| {
            // snapped: splinters on resin, a slant on FDM
            let top = if b != 0.0 {
                h - cfg.choose(0.8 * (3.0 * p[0] + 1.0).sin().abs() + 0.5 * (6.0 * p[0]).sin(), 0.7 * p[0] + 0.5)
            } else {
                h - 0.95 * p[0].abs()
            };
            smax(
                smax(p[0].abs() - w, p[1].abs() - t - cfg.pick(0.06, 0.0) * (8.0 * p[0] + 0.8 * (1.4 * p[2]).sin()).sin(), 0.1),
                ((p[2] - top) * 0.7).max(-0.8 - p[2]),
                0.1,
            ) * 0.85
        };
        g.add(within(ll, 7.6, slat), 0.05);
        for z in [1.9, 4.6] {
            if !(broken != 0.0 && z > 3.0) {
                g.add(ll.sphere(v(0.0, t + 0.05, z), 0.3), 0.03);
            }
        }
        tops.push(ll);
    }
    for (z, k) in [(1.9, 3), (4.6, 1)] {
        for i in 0..k {
            g.add(limb(&[tops[i].p(v(0.0, -0.65, z)), tops[i + 1].p(v(0.0, -0.65, z))], &vec![cfg.pick(0.45, 0.55); 2], 2), 0.05);
        }
    }
}

/// The stench, rolling out behind it.
fn cloud(cfg: &Cfg, g: &mut Field, seed: u64) {
    let nz = Arc::new(Noise3::new(1.1, seed + 9));
    for [x, y, z, r] in [
        [0.3, 7.6, 1.0, 1.9],
        [2.8, 7.9, 0.8, 1.7],
        [5.2, 6.6, 0.7, 1.6],
        [7.4, 4.6, 0.6, 1.4],
        [1.3, 9.0, 0.6, 1.4],
        [4.2, 8.9, 0.5, 1.3],
        [-1.6, 8.6, 0.5, 1.2],
        [1.7, 7.4, 2.7, 1.45],
        [3.9, 7.4, 2.2, 1.25],
        [2.6, 7.9, 4.0, 1.1],
        [3.3, 8.2, 5.1, 0.85],
        [2.7, 8.5, 5.9, 0.62],
        [9.0, 3.0, 0.4, 1.0],
    ] {
        let c = v(x, y, z);
        g.add(Displace(Ellipsoid(c, v(r, r, r * 0.88), M3::ID), grain([(0.14 * r, &nz)]), 0.15 * r), 0.12);
        if r > 1.0 {
            // a scroll on each puff
            let d = (c - v(0.5, 1.5, -1.0)).unit();
            let mm = axes(d, SKEW);
            let q = linspace(0.0, 7.5, 18)
                .map(|t| {
                    c + (d * (1.0 - (0.75 * (1.0 - t / 9.5)).powi(2)).max(0.1).sqrt()
                        + (mm.0[0] * t.cos() + mm.0[1] * t.sin()) * 0.75 * (1.0 - t / 9.5))
                        * r
                        * 1.03
                })
                .collect::<Vec<_>>();
            g.sub(limb(&q, &vec![cfg.pick(0.17, 0.2); 2], 2), 0.08);
        }
    }
}

fn prints(g: &mut Field) {
    for (x, y, a) in
        [(-2.2_f64, -9.2_f64, 100.0_f64), (-1.2, -6.9, 80.0), (9.0, -5.0, 60.0), (7.4, -7.3, 70.0), (-9.8, -1.2, 110.0)]
    {
        let a = a.to_radians();
        let (d, s) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let c = lay(g, x, y, 0.12, 9.0);
        for t in [-0.5_f64, 0.0, 0.5] {
            g.sub(limb(&[c - d * 0.6, c + (d * t.cos() + s * t.sin()) * 0.9], &[0.18, 0.24], 2), 0.12);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1818;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let r_top = base_dims(25.0).2;
    let (mut f, mut g) = (yokai::new_field(cfg, diam, 24.0, 0.085), yokai::new_field(cfg, diam, 9.0, 0.085));
    g.add(yokai::ground(r_top, Style::Earth, seed, 0.15, 1.1), 0.0);
    prints(&mut g);
    nest(cfg, &mut g, &mut rng);
    fence(cfg, &mut g);
    cloud(cfg, &mut g, seed);
    mass(&mut f);
    hide(cfg, &mut f, seed);
    toes(cfg, &mut f);
    skin(cfg, &mut f, &mut rng);
    face(cfg, &mut f, &mut rng);
    let head_top = f.surface_point(HD.p(v(0.0, 0.0, 1.0)), HD.r.0[2], 6.0).ok_or("no surface at the crown")?[2];
    ear(cfg, &mut f, -1.0, HD.p(v(-6.6, 1.6, 1.4)), HD.r * v(-0.25, 0.0, 1.0).unit());
    ear(cfg, &mut f, 1.0, BEAK + v(0.1, 0.0, -0.15), v(-0.45, 0.0, 1.0).unit());
    egg_hand(cfg, &mut f);
    goose(cfg, &mut f);
    gosling(cfg, &mut f);
    g.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.15 + 0.1 * p[2].clamp(0.0, 6.0)), 0.2));
    yokai::merge(&mut f, &g, 0.1);
    figure(yokai::finish(cfg, &mut f, diam, 0.01)?, &[("head_top", head_top)])
}
