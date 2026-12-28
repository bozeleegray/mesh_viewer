//! Ushi-oni, Large, 50 mm base: the ox demon of western Japan's coasts, a bull-headed, fanged giant on the body of a
//! spider, that comes out of the surf to take fishermen.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai::{axes, finish_whole, kelp, lay, merge, rock, straw_hat, SKEW};
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;
use std::sync::LazyLock;

const DIAM: f64 = 50.0;
static HEAD: LazyLock<Local> = LazyLock::new(|| Local::new(v(0.6, -8.6, 18.2), rot(-15.0, -6.0, -12.0), 1.05));
const LEGS: [[V3; 4]; 8] = [
    [v(3.4, -3.6, 14.6), v(10.4, -7.6, 24.0), v(14.4, -15.0, 24.4), v(13.0, -19.4, 17.6)],
    [v(-3.4, -3.6, 14.6), v(-11.6, -6.6, 22.4), v(-15.6, -13.6, 21.0), v(-13.8, -17.4, 13.8)],
    [v(4.2, -0.8, 13.4), v(13.6, -3.4, 17.6), v(14.6, -10.2, 9.4), v(13.6, -12.9, 3.0)],
    [v(-4.2, -0.8, 13.4), v(-13.6, -1.6, 17.0), v(-19.4, -4.4, 7.2), v(-20.4, -5.8, 1.6)],
    [v(4.2, 2.2, 13.0), v(14.0, 4.0, 17.2), v(20.0, 5.0, 7.0), v(20.9, 5.2, 1.4)],
    [v(-4.2, 2.2, 13.0), v(-14.0, 5.4, 17.0), v(-19.4, 8.4, 7.0), v(-20.0, 9.0, 1.4)],
    [v(3.2, 5.0, 12.6), v(11.2, 11.6, 16.6), v(14.2, 17.2, 6.4), v(14.4, 18.4, 1.0)],
    [v(-3.2, 5.0, 12.6), v(-10.6, 12.6, 16.4), v(-12.2, 18.6, 6.4), v(-12.2, 19.8, 1.0)],
];
const THORAX: &[V3] = &[v(0.0, 5.5, 13.0), v(0.1, 1.5, 13.6), v(0.2, -2.5, 14.8), v(0.4, -6.0, 16.6)];

fn sea(cfg: &Cfg, f: &mut Field, rm: f64, seed: u64) {
    let (n1, n2) = (Arc::new(Noise3::new(5.0, seed)), Arc::new(Noise3::new(1.5, seed + 1)));
    let fine = cfg.pick(0.08, 0.0);
    let func_ = |p: V3| {
        let o = 0.0 * p[2];
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let a = (p[1] - 1.0).atan2(p[0]);
        let n = n1.at(v(p[0], p[1], o));
        let w = modulo((r + 1.5 * n + 0.8 * (3.0 * a).sin()) / 3.9, 1.0);
        let crest = w.powf(2.2) * ((1.0 - w) / 0.14).clamp(0.0, 1.0);
        let h = 0.35 + 1.25 * crest + 0.22 * n + fine * (12.0 * w + 4.0 * n2.at(v(p[0], p[1], o))).sin() * (1.0 - w);
        (p[2] - 0.05 - h * ((rm - 0.25 - r) / 1.2).clamp(0.0, 1.0)) * 0.65
    };
    f.add(Func(func_, v(-rm, -rm, -0.7), v(rm, rm, 2.4)), 0.0);
}

/// Bow of a fishing boat, broken off amidships: local x runs to the stem, z up.
fn boat(cfg: &Cfg, f: &mut Field, b: &Local) {
    let (l, th) = (10.8, cfg.pick(0.5, 0.62));
    let nz = Arc::new(Noise3::new(0.35, 5));
    let (bc, br) = (b.c, b.r);
    let func_ = |p: V3| {
        let [x, y, z] = br.inv(p - bc).0;
        let rake = 0.35 * z;
        let u = ((x - rake) / l).clamp(0.0, 1.0);
        let w = 3.6 * f64::clamp(1.0 - u.powf(2.2), 0.0, 1.0).sqrt() * (0.62 + 0.38 * (z / 3.6).clamp(0.0, 1.0));
        let plank = if cfg.fdm {
            0.0
        } else {
            0.2 * (1.0 - (modulo(z / 1.3, 1.0) - 0.5).abs() * 2.0 / 0.22).clamp(0.0, 1.0) - 0.06 * nz.at(v(x * 0.1, y, z))
        };
        let out = (y.abs() - w).max(x - rake - l) * 0.8 + 0.5 * plank;
        let inn = (y.abs() - w + 2.0 * th).max(x - rake - l + 1.8) * 0.8;
        let hollow = inn.max(0.8 - z);
        let top = z - 3.7 - 1.5 * u * u;
        let jag = -x + 0.9 * f64::sin(2.1 * z + 1.0) + 0.7 * f64::sin(4.4 * y + 2.0 * z);
        out.max(-hollow).max(top.max(-z - 0.6)).max(jag)
    };
    let corners =
        [-1.6, l + 2.4].into_iter().flat_map(|x| [-3.9, 3.9].map(|y| [-0.8, 5.6].map(|z| b.p(x, y, z)))).flatten().collect::<Vec<_>>();
    let (lo, hi) = corners.iter().fold((corners[0], corners[0]), |(lo, hi), &c| (lo.min(c), hi.max(c)));
    f.add(Func(func_, lo, hi), 0.05);
    // gunwales, stem post, frames
    for s in [-1.0, 1.0] {
        let g = [0.2, 3.0, 5.6, 8.0, 9.7, 10.6]
            .into_iter()
            .map(|x| b.p(x + 0.35 * 3.7, s * (3.6 * (1.0 - (x / l).powf(2.2)).max(0.0).sqrt() - 0.35), 3.7 + 1.5 * (x / l).powi(2)))
            .collect::<Vec<_>>();
        f.add(limb(&g, &vec![cfg.pick(0.5, 0.62); 6], 5), 0.05);
        for x in [1.7, 4.2, 6.7] {
            let w = 3.6 * (1.0 - (x / l).powf(2.2)).sqrt();
            f.add(
                limb(
                    &[b.p(x, 0.0, 0.8), b.p(x + 0.3, s * (w * 0.62 - 0.9), 1.0), b.p(x + 1.0, s * (w - 1.05), 3.4)],
                    &vec![cfg.pick(0.42, 0.58); 3],
                    5,
                ),
                0.05,
            );
        }
    }
    f.add(limb(&[b.p(l - 0.3, 0.0, -0.3), b.p(l + 1.0, 0.0, 2.6), b.p(l + 2.4, 0.0, 6.2)], &[0.75, 0.72, 0.6], 5), 0.08);
    f.add(b.cuboid([8.0, 0.0, 3.6], [0.7, 2.3, 0.35], 0.12), 0.05); // thwart

    // planks sprung where the claw went through
    for (x, y, a, ln) in
        [(5.6, 2.4, 40.0, 3.2), (3.9, 3.1, 75.0, 2.6), (6.9, 1.6, 15.0, 2.4), (0.0, -2.2, 200.0, 2.6), (-0.2, 2.0, 160.0, 2.8)]
    {
        let t = f64::to_radians(a);
        let d = (v(0.8 * t.cos(), t.sin() * 0.8, 0.75)).unit();
        let c = b.at((v(x, y, 2.6)) + d * ln * 0.4);
        let M3([x, y, w]) = axes(d, SKEW);
        f.add(Cuboid(c, v(ln * 0.62, cfg.pick(0.55, 0.62), cfg.pick(0.32, 0.57)), 0.1, b.r * M3([w, x, y])), 0.05);
    }
}

fn shore(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    // oar, snapped
    let (a, b) = ((v(-20.0, -9.6, 1.6)), (v(-10.6, -19.4, 2.0)));
    let d = (b - a).unit();
    f.add(limb(&[a, (a + b) / 2.0, b], &[0.62, 0.6, 0.6], 4), 0.08);
    f.add(
        Cuboid(
            b + d * -1.0 + (v(0.0, 0.0, 0.1)),
            v(3.2, 1.15, cfg.pick(0.42, 0.55)),
            0.3,
            M3([d, v(0.0, 0.0, 1.0).cross(d).unit(), (v(0.0, 0.0, 1.0))]),
        ),
        0.15,
    );
    for j in 0..cfg.pick(4.0, 3.0) as usize {
        f.add(
            Cone(
                a + V3(std::array::from_fn(|_| rng.uniform(-0.25, 0.25))),
                a - d * rng.uniform(1.0, 2.2) + (v(0.0, 0.0, 0.25 * j as f64)),
                0.45,
                cfg.pick(0.3, 0.57),
            ),
            0.05,
        );
    }
    // hat on the rock
    let p0 = lay(f, -8.6, -13.6, 0.0, 8.0);
    straw_hat(cfg, f, p0 + (v(0.0, 0.0, 0.5)), rot(16.0, 12.0, 0.0), 3.4, 1.9, 0.1);
    // basket on its side, fish spilled out
    let (c, ax) = (lay(f, 0.4, -18.4, 0.0, 6.0) + (v(0.0, 0.0, 1.5)), (v(-0.75, -0.55, 0.12)).unit());
    let m = axes(ax, v(0.0, 0.0, 1.0));
    let basket = |p: V3| {
        let q = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let x = m.0[0][0] * q[0] + m.0[0][1] * q[1] + m.0[0][2] * q[2];
        let y = m.0[1][0] * q[0] + m.0[1][1] * q[1] + m.0[1][2] * q[2];
        let z = m.0[2][0] * q[0] + m.0[2][1] * q[1] + m.0[2][2] * q[2];
        let (r, t) = ((x * x + y * y).sqrt(), y.atan2(x));
        let w = 2.0 + 0.16 * z;
        let weave = cfg.pick(0.13, 0.0) * (9.0 * t).sin() * (2.0 * PI * z / 1.1).sin();
        (r - w - weave).max(z.abs() - 2.1).max(-(r - w + cfg.pick(0.75, 1.15)).max(0.9 - z)) * 0.85
    };
    f.add(Func(basket, c - V3::splat(3.4), c + V3::splat(3.4)), 0.06);
    f.add(Ring(c + ax * 2.0, ax.unit(), 2.2, cfg.pick(0.42, 0.55)), 0.06);
    for (x, y, yaw, s) in [(-3.2, -20.0, 200.0, 1.0), (-4.6, -17.4, 120.0, 0.85), (-0.9, -21.8, 250.0, 0.9), (-2.0, -18.8, 170.0, 0.8)] {
        let p0 = lay(f, x, y, 0.0, 6.0);
        let ff = Local::new(p0 + (v(0.0, 0.0, 0.35)), rot(10.0, 0.0, yaw), s);
        f.add(ff.ell([0.0, 0.0, 0.0], [1.9, 0.62, 0.75]), 0.05);
        f.add(limb(&[ff.p(-1.4, 0.0, 0.0), ff.p(-2.2, 0.0, 0.35), ff.p(-2.9, 0.0, 0.9)], &[0.5 * s, 0.4, cfg.pick(0.32, 0.57)], 3), 0.1);
        f.add(limb(&[ff.p(-1.8, 0.0, 0.0), ff.p(-2.4, 0.0, -0.1), ff.p(-3.0, 0.0, -0.35)], &[0.45 * s, 0.4, cfg.pick(0.32, 0.57)], 3), 0.1);
        if !cfg.fdm {
            for q in [-1.0, 1.0] {
                f.sub(ff.sphere([1.35, q * 0.5, 0.22], 0.16), 0.03);
                f.sub(
                    limb(&[ff.p(0.85, q * 0.66, 0.6), ff.p(0.65, q * 0.72, 0.0), ff.p(0.85, q * 0.66, -0.5)], &[0.07, 0.12, 0.07], 3),
                    0.03,
                );
            }
        }
    }
    // kelp over the rocks
    for (i, (x, y, a, ln)) in [
        (-9.0, 3.0, 200.0, 7.0),
        (9.5, 7.5, 20.0, 6.5),
        (-6.0, 12.0, 120.0, 7.0),
        (5.0, 14.5, 70.0, 6.5),
        (-15.0, -10.5, 230.0, 6.0),
        (8.5, -4.0, -60.0, 6.0),
        (-3.0, -11.0, 260.0, 6.0),
    ]
    .into_iter()
    .enumerate()
    {
        let t = f64::to_radians(a);
        let mut pt = Vec::new();
        for k in linspace(0.0, 1.0, 5) {
            let q = [x + t.cos() * ln * k + 0.8 * (5.0 * k + i as f64).sin(), y + t.sin() * ln * k + 0.8 * (4.0 * k + i as f64).cos()];
            pt.push(lay(f, q[0], q[1], 0.0, 9.0) + (v(0.0, 0.0, 0.25)));
        }
        f.add(kelp(&pt, v(-t.sin(), t.cos(), 0.0), 0.95, 0.3, cfg.pick(0.36, 0.56), i as f64), 0.12);
    }
    // barnacles and limpets
    let mut n = 0.0;
    for _ in 0..400 {
        let [x, y] = [rng.uniform(-21.0, 21.0), rng.uniform(-21.0, 21.0)];
        if x.hypot(y) > 21.5 {
            continue;
        }
        let p0 = lay(f, x, y, 0.0, 9.0);
        if p0[2] < 1.9 || p0[2] > 9.0 {
            continue;
        }
        let r = rng.uniform(0.5, 0.95);
        f.add(Cone(p0 - (v(0.0, 0.0, 0.3)), p0 + (v(0.0, 0.0, r * 0.75)), r, r * 0.6), 0.08);
        if !cfg.fdm && r > 0.62 {
            f.sub(Sphere(p0 + (v(0.0, 0.0, r * 1.35)), r * 0.42), 0.04);
        }
        n += 1.0;
        if n > 44.0 {
            break;
        }
    }
}

/// Point, direction and radius at the fraction t of the path P.
fn along(p: &[V3], rs: &[f64], t: f64) -> (V3, V3, f64) {
    let q = Cubic::even(p);
    let (c, d) = (q.at(t), q.slope(t));
    (c, d.unit(), interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs))
}

/// Rows of pointed fur locks lying backward over the body round the path P: (place, locks, length). span = degrees
/// from the ridge of the back to the last lock on each side.
fn coat(cfg: &Cfg, f: &mut Field, pp: &[V3], rows: &[V3], span: f64, w: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let sg = if pp[pp.len() - 1][1] > pp[0][1] { 1.0 } else { -1.0 }; // the hair always points to the tail
    for (j, V3([t, n, ln])) in rows.iter().copied().enumerate() {
        let (c, d, _) = along(pp, &[1.0, 1.0], t);
        let d = d * sg;
        let x = d.cross(v(0.0, 0.0, 1.0)).unit();
        let z = x.cross(d);
        let m = cfg.pick(n, ((n * 0.72) as usize) as f64);
        for i in 0..m as usize {
            let a = (-span + 2.0 * span * (i as f64 + 0.5 + 0.35 * f64::powf(-1.0, j as f64) + rng.uniform(-0.2, 0.2)) / m).to_radians();
            let o = z * a.cos() + x * a.sin();
            let Some(p) = f.surface_point(c, o, 9.0) else {
                continue;
            };
            let ahead = f.surface_point(c + d * 0.6 * ln, o, 9.0).map(|q| q - p);
            let vv = ahead.filter(|q| q.len() < 1.4 * ln).map_or(d, |q| q.unit());
            let l = ln * rng.uniform(0.8, 1.2);
            let sw = vv.cross(o) * rng.uniform(-0.35, 0.35);
            f.add(
                limb(
                    &[p - o * 0.35, p + vv * l * 0.35 + o * 0.28 + sw, p + vv * l * 0.72 + o * 0.22 + sw * 0.4, p + vv * l + o * 0.42 - sw],
                    &[w * 0.8, w, w * 0.72, cfg.pick(0.33, 0.57)],
                    5,
                ),
                0.12,
            );
        }
    }
}

fn body(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(limb(THORAX, &[4.4, 4.9, 4.6, 3.7], 10), 0.0);
    coat(cfg, f, THORAX, &[v(0.05, 9.0, 3.0), v(0.28, 11.0, 3.4), v(0.5, 11.0, 3.6)], 105.0, 0.8, 1);
    // abdomen: raised and heavy, tapering to the spinnerets; tufted tiger bands with bald, ringed skin between
    let pp = vec![v(0.0, 7.2, 13.6), v(0.0, 10.5, 15.8), v(0.1, 14.4, 16.6), v(0.1, 18.2, 14.6), v(0.1, 20.4, 11.4)];
    let body = limb(&pp, &[3.0, 6.2, 7.2, 5.4, 1.9], 12);
    f.add(body, 0.7);
    for t in [0.33, 0.515, 0.7, 0.86] {
        let (c, d, r) = along(&pp, &[3.0, 6.2, 7.2, 5.4, 1.9], t);
        for &o in cfg.choose(&[-0.42, 0.42][..], &[0.0]) {
            f.sub(Ring(c + d * o, d.unit(), r + 0.12, cfg.pick(0.26, 0.3)), 0.22);
        }
    }
    coat(
        cfg,
        f,
        &pp,
        &[
            v(0.22, 13.0, 3.4),
            v(0.4, 17.0, 3.6),
            v(0.455, 17.0, 2.9),
            v(0.595, 17.0, 3.5),
            v(0.645, 16.0, 2.8),
            v(0.775, 14.0, 3.0),
            v(0.82, 12.0, 2.4),
            v(0.93, 9.0, 1.9),
        ],
        128.0,
        0.72,
        2,
    );
    for s in [-1.0, 0.0, 1.0] {
        f.add(
            limb(
                &[v(0.1 + s * 0.7, 20.6, 11.0), v(0.1 + s * 1.0, 21.9, 10.0), v(0.1 + s * 0.9, 22.5, 9.2)],
                &[0.75, 0.6, cfg.pick(0.42, 0.55)],
                4,
            ),
            0.25,
        );
    }
    // long guard hairs along the ridge of the back
    for _ in 0..cfg.pick(34.0, 18.0) as usize {
        let a = rng.uniform(-0.95, 0.95);
        let y = rng.uniform(7.5, 19.0);
        let c = v(0.0, y, interp(y, &[7.2, 10.5, 14.4, 18.2, 20.4], &[13.6, 15.8, 16.6, 14.6, 11.4]));
        let d = v(a.sin(), 0.15, a.cos());
        let Some(p) = f.surface_point(c, d, 11.0) else {
            continue;
        };
        let ln = rng.uniform(1.3, 2.3);
        let o = (d + (v(0.0, 0.9, 0.0))).unit();
        f.add(
            limb(
                &[p - d * 0.3, p + o * ln * 0.55, p + o * ln - (v(0.0, 0.0, 0.2))],
                &[cfg.pick(0.48, 0.62), cfg.pick(0.4, 0.56), cfg.pick(0.31, 0.57)],
                4,
            ),
            0.1,
        );
    }
    // chelicerae under the throat
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[v(0.4 + s * 1.7, -6.0, 14.0), v(0.5 + s * 2.1, -7.6, 11.8), v(0.5 + s * 1.5, -7.6, 9.6)],
                &[1.35, 1.1, cfg.pick(0.4, 0.55)],
                6,
            ),
            0.3,
        );
    }
}

fn leg(cfg: &Cfg, f: &mut Field, [hip, knee, ank, tip]: [V3; 4], i: f64) {
    let up = v(0.0, 0.0, 1.0);
    let (d1, d2, d3) = ((knee - hip).unit(), (ank - knee).unit(), (tip - ank).unit());
    let (l1, l2) = ((knee - hip).len(), (ank - knee).len());
    f.add(Ellipsoid(hip, v(2.0, 1.9, 1.9), M3::ID), 0.6);
    let m1 = hip + d1 * l1 * 0.5 + up * 0.35;
    f.add(limb(&[hip, m1, knee - d1 * 0.4], &[1.55, 1.75, 1.15], 7), 0.4);
    f.add(Ellipsoid(m1 + up * 0.45, v(1.35, 1.35, l1 * 0.33), axes(d1, SKEW)), 0.35); // thigh
    f.add(Ellipsoid(knee + up * 0.1, v(1.25, 1.25, 1.35), axes(d1 - d2, SKEW)), 0.7);
    let k2 = knee + d2 * 2.0;
    f.add(limb(&[knee, k2, knee + d2 * l2 * 0.45, ank], &[1.25, 1.3, 1.2, 0.85], 6), 0.2);
    f.add(Sphere(ank, 1.05), 0.2);
    // hooked claw: one great talon and a spur
    let side = (d3.cross(up) + (v(0.001, 0.0, 0.0))).unit();
    let bow = side.cross(d3).unit();
    let bow = bow * (if bow.dot((v(hip[0], hip[1], 0.0)) - (v(ank[0], ank[1], 0.0))) < 0.0 { 1.0 } else { -1.0 });
    let mid = (ank + tip) / 2.0 + bow * 0.9;
    f.add(limb(&[ank, mid, tip], &[1.0, 0.85, cfg.pick(0.42, 0.55)], 8), 0.12);
    f.add(limb(&[ank - bow * 0.4, ank - bow * 1.4 + d3 * 0.7, ank - bow * 1.7 + d3 * 1.8], &[0.7, 0.52, cfg.pick(0.33, 0.57)], 5), 0.15);
    // collars at the joints
    for (p, d, r) in [(hip + d1 * 2.1, d1, 1.72), (knee - d1 * 1.5, d1, 1.32), (knee + d2 * 1.6, d2, 1.36), (ank - d2 * 0.9, d2, 1.05)] {
        f.add(Ring(p, d.unit(), r - 0.05, cfg.pick(0.33, 0.4)), 0.15);
    }
    if !cfg.fdm {
        // tendon grooves in the femur
        for q in [-0.75, 0.0, 0.75] {
            let n = (d1.cross(up) * f64::sin(q + 1.57) + d1.cross(up).cross(d1) * f64::sin(q)).unit();
            let c = [(0.36, 1.82), (0.55, 1.95), (0.75, 1.62)].into_iter().map(|(t, w)| hip + d1 * l1 * t + n * w).collect::<Vec<_>>();
            f.sub(limb(&c, &[0.08, 0.2, 0.08], 4), 0.12);
        }
    }
    // comb of bristles along the back of each segment
    let out = d2.cross(up).cross(d2).unit();
    for &t in cfg.choose(&[0.26, 0.4, 0.55, 0.7, 0.84][..], &[0.25, 0.5, 0.75]) {
        let r = interp(t, &[0.0, 0.45, 1.0], &[1.25, 1.2, 0.85]);
        for q in (if !cfg.fdm { &[-0.75, 0.75][..] } else { &[0.0][..] }).iter().copied() {
            let jt = t + 0.05 * (9.0 * t + 3.0 * q + i).sin();
            let wv = 0.35 * (23.0 * t + 2.0 * q + i).sin();
            let n = (out * (q + wv).cos() + d2.cross(out) * (q + wv).sin()).unit();
            let m = 1.05 + 0.4 * (17.0 * t + q + 2.0 * i).sin();
            let b = knee + d2 * l2 * jt + n * r * 0.75;
            let e = (n + d2 * 0.95).unit();
            f.add(
                limb(
                    &[b, b + e * 0.95 * m, b + (e * 1.6 + d2 * 0.55) * m],
                    &[cfg.pick(0.52, 0.6), cfg.pick(0.38, 0.57), cfg.pick(0.31, 0.57)],
                    3,
                ),
                0.08,
            );
        }
    }
    for t in cfg.choose(&[0.36, 0.5, 0.64, 0.78][..], &[0.4, 0.7]).iter().copied() {
        let n = (up - d1 * up.dot(d1)).unit();
        for q in (if !cfg.fdm { &[-0.5, 0.5][..] } else { &[0.0][..] }).iter().copied() {
            let vv = (n * f64::cos(q) + d1.cross(n) * f64::sin(q)).unit();
            let b = hip + d1 * l1 * t + vv * 1.75;
            let e = (vv + d1 * 0.9).unit();
            f.add(
                limb(
                    &[b - vv * 0.2, b + e * 0.9, b + e * 1.6 + d1 * 0.2],
                    &[cfg.pick(0.46, 0.58), cfg.pick(0.38, 0.57), cfg.pick(0.31, 0.57)],
                    3,
                ),
                0.08,
            );
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field) {
    let l = *HEAD;
    // neck and skull
    f.add(limb(&[(THORAX[2]), (THORAX[3]), l.p(0.0, 1.5, 0.2)], &[4.3, 3.9, 3.5], 8), 0.8);
    f.add(l.ell([0.0, 0.2, 1.2], [3.7, 3.6, 3.0]), 0.6);
    let mut ops = Vec::new();
    // upper jaw: the ox's long, broad-nosed face
    ops.push(add(limb(&[l.p(0.0, -1.5, 1.2), l.p(0.0, -4.2, 0.4), l.p(0.0, -7.0, -0.5)], &[3.0, 2.35, 2.25], 8), 0.6));
    ops.push(add(l.ell([0.0, -8.0, -0.6], [2.75, 1.5, 1.75]), 0.5));
    ops.push(add(l.ell([0.0, -6.4, -1.7], [2.5, 2.7, 0.85]), 0.4));
    // lower jaw, dropped
    let jj = Local::new(l.p(0.0, -0.6, -1.9), l.r * rot(27.0, 0.0, 0.0), 1.0);
    ops.push(add(
        limb(
            &[
                jj.p(-2.6, 0.6, 0.6),
                jj.p(-2.1, -2.5, -0.6),
                jj.p(-1.2, -5.9, -0.6),
                jj.p(0.0, -6.9, -0.5),
                jj.p(1.2, -5.9, -0.6),
                jj.p(2.1, -2.5, -0.6),
                jj.p(2.6, 0.6, 0.6),
            ],
            &[1.2, 1.05, 0.95, 0.95, 0.95, 1.05, 1.2],
            6,
        ),
        0.5,
    ));
    ops.push(add(jj.ell([0.0, -3.0, -1.0], [2.0, 3.8, 0.75]), 0.5));
    ops.push(sub(l.ell_r([0.0, -3.6, -2.9], [2.0, 3.4, 1.05], rot(14.0, 0.0, 0.0)), 0.3));
    for s in [-1.0, 1.0] {
        // cheeks, stretched at the corner of the mouth
        ops.push(add(l.ell_r([s * 2.55, -0.8, -1.1], [1.2, 2.0, 2.2], rot(18.0, 0.0, 0.0)), 0.5));
        ops.push(add(limb(&[l.p(s * 2.5, -1.7, -1.0), jj.p(s * 2.45, -1.9, 0.2)], &[0.75, 0.75], 4), 0.3));
    }
    // tongue
    ops.push(add(
        limb(
            &[jj.p(0.0, -1.0, 0.3), jj.p(0.1, -3.8, 0.6), jj.p(0.6, -6.6, 1.0), jj.p(1.3, -8.4, 0.3), jj.p(1.6, -9.0, -1.0)],
            &[1.05, 1.1, 0.95, 0.8, cfg.pick(0.55, 0.62)],
            8,
        ),
        0.15,
    ));
    // nose: nostrils, ring, wrinkles, lip
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell([s * 1.45, -8.7, -0.35], [1.15, 0.95, 1.0]), 0.3));
        ops.push(sub(l.ell_r([s * 1.4, -9.7, -0.35], [0.62, 0.8, 0.45], rot(0.0, s * 28.0, 0.0)), 0.15));
        ops.push(add(limb(&[l.p(s * 0.75, -9.4, 0.15), l.p(s * 1.5, -9.5, 0.4), l.p(s * 2.25, -9.0, 0.05)], &[0.35, 0.42, 0.33], 4), 0.15));
        if !cfg.fdm {
            for j in 0..4 {
                ops.push(sub(
                    limb(
                        &[
                            l.p(s * 0.2, -7.3 + 1.1 * j as f64, 1.95 + 0.42 * j as f64),
                            l.p(s * 1.1, -7.0 + 1.1 * j as f64, 1.65 + 0.45 * j as f64),
                            l.p(s * 2.0, -6.7 + 1.1 * j as f64, 0.7 + 0.45 * j as f64),
                        ],
                        &[0.1, 0.24, 0.12],
                        5,
                    ),
                    0.18,
                ));
            }
        }
        // eye under a knotted brow
        ops.push(sub(l.ell([s * 2.5, -3.3, 2.0], [0.95, 1.15, 0.95]), 0.25));
        ops.push(add(l.sphere([s * 2.15, -3.0, 2.0], 1.05), 0.05));
        ops.push(add(
            limb(
                &[l.p(s * 1.2, -4.7, 2.4), l.p(s * 2.45, -4.2, 3.0), l.p(s * 3.4, -2.6, 3.0), l.p(s * 3.6, -1.2, 2.3)],
                &[0.7, 0.85, 0.75, 0.5],
                6,
            ),
            0.25,
        ));
        ops.push(add(limb(&[l.p(s * 1.75, -4.3, 1.45), l.p(s * 2.75, -3.5, 1.05), l.p(s * 3.3, -2.2, 1.4)], &[0.42, 0.48, 0.4], 5), 0.18));
        ops.push(sub(l.sphere([s * 2.95, -3.75, 2.02], cfg.pick(0.33, 0.4)), 0.05));
        // ear
        ops.push(add(
            limb(
                &[l.p(s * 3.2, 0.6, 1.4), l.p(s * 5.0, 1.0, 1.0), l.p(s * 6.6, 0.8, 0.0), l.p(s * 7.4, 0.5, -0.9)],
                &[0.8, 1.15, 0.9, cfg.pick(0.42, 0.55)],
                6,
            ),
            0.3,
        ));
        ops.push(sub(limb(&[l.p(s * 4.2, 0.0, 0.9), l.p(s * 5.4, -0.1, 0.5), l.p(s * 6.6, 0.0, -0.3)], &[0.25, 0.5, 0.2], 5), 0.2));
        // horn: out, forward and up, ridged at the root
        let h = [v(s * 2.2, 0.0, 3.2), v(s * 5.2, 0.2, 4.4), v(s * 8.4, -1.2, 6.0), v(s * 9.6, -2.8, 9.0), v(s * 8.2, -3.8, 12.2)]
            .into_iter()
            .map(|q| l.at(q))
            .collect::<Vec<_>>();
        let rr = vec![1.6, 1.45, 1.15, 0.8, cfg.pick(0.42, 0.55)];
        ops.push(add(limb(&h, &rr, 10), 0.3));
        ops.push(add(Ellipsoid(h[0], v(1.95, 1.9, 1.7), M3::ID), 0.4));
        for j in 0..cfg.pick(8.0, 5.0) as usize {
            let t = 0.2 + cfg.pick(0.21, 0.34) * j as f64;
            let k = t as usize;
            let q = h[k] + (h[k + 1] - h[k]) * (t - k as f64);
            let vv = if (t - k as f64) < 0.5 { h[(k + 1).min(4)] - h[k.saturating_sub(1)] } else { h[(k + 2).min(4)] - h[k] };
            let bulge = 4.0 * (t - k as f64) * (1.0 - (t - k as f64)) * 0.22;
            let q = q + (l.r * (v(s * 0.3, 0.3, -1.0))).unit() * bulge * (if k != 0 { 1.0 } else { 0.3 });
            ops.push(add(Ring(q, vv.unit(), interp(t, &[0.0, 1.0, 2.0, 3.0, 4.0], &rr) - 0.05, cfg.pick(0.27, 0.32)), 0.18));
        }
    }
    // nose ring
    ops.push(add(Ring(l.p(0.0, -9.7, -1.45), (l.r * (v(0.0, 1.0, -0.5))).unit(), 0.85, cfg.pick(0.36, 0.57)), 0.05));
    // upper lip edge and teeth
    ops.push(add(
        limb(
            &[l.p(-2.5, -3.6, -2.0), l.p(-2.3, -6.6, -2.1), l.p(0.0, -8.8, -2.0), l.p(2.3, -6.6, -2.1), l.p(2.5, -3.6, -2.0)],
            &[0.5, 0.55, 0.55, 0.55, 0.5],
            7,
        ),
        0.2,
    ));
    let tr = cfg.pick(0.33, 0.57);
    for s in [-1.0, 1.0] {
        ops.push(add(limb(&[l.p(s * 1.75, -7.2, -2.0), l.p(s * 1.95, -7.5, -3.3), l.p(s * 1.75, -7.3, -4.5)], &[0.68, 0.58, tr], 5), 0.08)); // fang
        ops.push(add(limb(&[jj.p(s * 1.45, -5.6, -0.1), jj.p(s * 2.15, -6.0, 1.4), jj.p(s * 2.25, -5.4, 2.9)], &[0.75, 0.62, tr], 6), 0.1)); // tusk
        for y in cfg.choose(&[-6.0, -4.9, -3.8][..], &[-5.2]).iter().copied() {
            ops.push(add(l.cuboid([s * 1.95, y, -2.45], [0.42, cfg.pick(0.42, 0.57), 0.62], 0.14), 0.05));
        }
        for y in cfg.choose(&[-4.4, -3.3, -2.3][..], &[-3.6]).iter().copied() {
            ops.push(add(jj.cuboid([s * 1.9, y, 0.5], [0.42, cfg.pick(0.42, 0.57), 0.6], 0.14), 0.05));
        }
    }
    for x in cfg.choose(&[-0.75, 0.0, 0.75][..], &[-0.6, 0.6]).iter().copied() {
        ops.push(add(jj.cuboid([x, -6.6, 0.45], [cfg.pick(0.32, 0.57), 0.36, 0.6], 0.1), 0.05));
    }
    // spittle
    for (x, _, z0, _) in [(-1.35, -5.3, -2.3, 1.1)] {
        ops.push(add(limb(&[l.p(x, -6.4, z0), jj.p(x, -5.2, 0.2)], &[cfg.pick(0.31, 0.57), cfg.pick(0.31, 0.57)], 3), 0.12));
    }
    f.apply_ops(&ops);
    // beard
    for (i, (x, y, ln)) in [(-1.9, -2.6, 3.4), (-1.1, -4.6, 4.0), (0.0, -6.0, 4.6), (1.1, -4.6, 4.2), (1.9, -2.6, 3.2), (0.0, -3.4, 4.4)]
        .into_iter()
        .enumerate()
    {
        let p = jj.p(x, y, -1.0);
        f.add(
            limb(
                &[p + (v(0.0, 0.0, 0.4)), p + (v(0.3 * (i as f64).sin(), 0.5, -ln * 0.5)), p + (v(0.7 * (2.0 * i as f64).sin(), 1.3, -ln))],
                &[0.9, 0.72, cfg.pick(0.36, 0.57)],
                6,
            ),
            0.2,
        );
    }
    // forelock and mane: thick locks swept back over neck and shoulders
    let mut n: f64 = 0.0;
    for (row, (y, _, ln, m)) in [(-1.6, 3.9, 3.0, 5), (0.8, 4.2, 5.0, 9), (3.0, 3.0, 6.0, 11), (5.2, 1.0, 6.4, 11)].into_iter().enumerate()
    {
        for j in 0..m {
            let a = if row != 0 {
                (-118.0 + 236.0 * (j as f64 + 0.5 * (row % 2) as f64) / (m as f64 - 0.5)).to_radians()
            } else {
                (-40.0 + 80.0 * j as f64 / (m as f64 - 1.0)).to_radians()
            };
            let o = v(a.sin(), 0.0, a.cos());
            let c = l.p(0.0, y, 0.6 - 0.5 * row as f64);
            let w = 3.1 + 0.35 * row as f64;
            let b = c + l.r * o * w;
            let back = v(0.0, if row != 0 { 0.95 } else { -0.8 }, 0.12);
            let e = (back + o.zip(v(0.75, 0.0, 0.55), |a, b| a * b) - (v(0.0, 0.0, 0.28 * row as f64 * (1.0 - o[2])))).unit();
            let q = e.cross(o).unit() * 0.5 * (2.1 * n).sin();
            f.add(
                limb(
                    &[
                        b - o * 0.5,
                        b + e * ln * 0.4 + o * 0.5 + q,
                        b + e * ln * 0.75 + o * 0.25 - q,
                        b + e * ln + q * 0.8 - (v(0.0, 0.0, 0.5)),
                    ],
                    &[1.0, 0.95, 0.72, cfg.pick(0.36, 0.57)],
                    6,
                ),
                0.12,
            );
            n += 1.0;
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5521;
    let (r, _, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(0.14);
    let mut g = Field::new(v(-r, -r, -0.7), v(r, r, 13.0), h);
    sea(cfg, &mut g, r_top, seed);
    for (i, (c, rad, n)) in [
        (v(0.0, 3.0, 0.5), v(11.5, 11.0, 3.4), 18.0),
        (v(-1.5, 5.5, 2.0), v(8.0, 8.0, 5.4), 16.0),
        (v(-3.0, -8.0, 0.5), v(7.6, 6.6, 2.7), 16.0),
        (v(-16.5, -8.0, 0.0), v(5.0, 5.0, 2.2), 13.0),
        (v(17.0, 7.0, 0.0), v(5.6, 5.0, 2.0), 13.0),
        (v(-16.8, 9.6, 0.0), v(5.6, 5.4, 2.0), 13.0),
        (v(12.0, 17.0, 0.0), v(4.6, 4.0, 1.7), 12.0),
        (v(-10.5, 18.0, 0.0), v(4.2, 3.6, 1.6), 12.0),
        (v(3.0, 1.0, 3.0), v(4.2, 4.6, 5.6), 14.0),
    ]
    .into_iter()
    .enumerate()
    {
        g.add(rock(c, rad, seed + i as u64, n as usize), 0.1);
    }
    let wreck = Local::new(v(6.9, -12.4, 0.9), rot(0.0, 0.0, -7.0) * rot(12.0, -8.0, 0.0), 1.0);
    boat(cfg, &mut g, &wreck);
    shore(cfg, &mut g, &mut rng);
    let mut f = Field::new(v(-r, -r, -0.7), v(r, r, 33.0), h);
    body(cfg, &mut f, &mut rng);
    for (i, q) in LEGS.into_iter().enumerate() {
        leg(cfg, &mut f, q, i as f64);
    }
    head(cfg, &mut f);
    merge(&mut f, &g, 0.4);
    Ok(finish_whole(cfg, &mut f, DIAM, cfg.vox(0.009))?.into())
}
