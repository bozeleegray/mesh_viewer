//! Wulver, Medium, 25 mm base: the wolf-headed man of Shetland folklore, a solitary, peaceable creature
//! with a man's body covered in short brown hair and the head of a wolf. He fishes from a rock in the water, the
//! Wulver's Stane, and leaves his catch on the windowsills of poor families. He sits on it here with a coalfish on
//! the line, too busy with it to see the gull robbing his creel.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::fur::LockFur;
use crate::kits::fur::fur_pass;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord as lcord;
use crate::kits::monster::loft::lock;
use crate::kits::loft::muscle;
use crate::kits::parts::Boulder;
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// middle of its foot, above the base top
const CREEL: V3 = v(6.3, 6.3, 3.9);
const FISH: [f64; 2] = [-6.7, -6.6];
const ROD: [V3; 7] = [
    v(4.3, -0.7, 10.2),
    v(2.7, -1.7, 11.2),
    v(-1.7, -4.0, 13.7),
    v(-5.0, -5.6, 15.8),
    v(-7.0, -6.6, 16.5),
    v(-8.2, -7.1, 16.0),
    v(-8.5, -7.3, 15.1),
];
const HEAD: V3 = v(-0.25, 0.5, 19.0);
const HROT: M3 = M3([
    v(0.9100691413693562, -0.40518888735174685, -0.08715574274765817),
    v(0.41422277707656585, 0.8821569591415553, 0.22409504766750643),
    v(-0.013915778031435828, -0.2400438814149983, 0.970662292518362),
]);
const HIP: Pair<V3> = Pair([v(-1.6, 2.7, 8.5), v(1.6, 2.7, 8.4)]);
const KNEE: Pair<V3> = Pair([v(-3.5, -2.4, 10.7), v(3.4, -2.9, 8.7)]);
const ANKLE: Pair<V3> = Pair([v(-3.3, -2.7, 5.5), v(3.9, -4.3, 3.6)]);
const SH: Pair<V3> = Pair([v(-3.6, 2.2, 15.4), v(3.6, 2.8, 15.3)]);
const EL: Pair<V3> = Pair([v(-5.9, 0.1, 12.6), v(6.0, 2.5, 11.7)]);

/// `loft.cord`, never thinner than 1.05 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> Loft {
    lcord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.53))).collect::<Vec<_>>())
}

fn rocks(h: f64) -> Vec<Op> {
    let r = |x: f64, y: f64, a: f64, b: f64, top: f64, seed: u64| {
        add(Boulder::faceted(v(x, y, h + 0.5), v(a, b, 12.0), h + top, seed, 13), 0.15)
    };
    vec![
        r(0.2, 4.6, 5.3, 4.9, 7.0, 3),
        r(-3.5, -2.9, 2.9, 2.9, 4.7, 8),
        r(6.1, 6.0, 3.6, 3.6, 3.9, 21),
        r(2.6, -0.7, 2.6, 1.9, 5.0, 5),
        r(-6.8, 4.6, 2.7, 3.0, 3.4, 13),
        r(7.9, -2.8, 1.6, 1.8, 2.1, 31),
        r(-8.9, 0.4, 1.3, 1.5, 2.1, 41),
    ]
}

/// Swell over the whole base, foam where it meets the rock, rings round the fish.
fn sea(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let k = ((h + 1.2 - f.lo[2]) / f.h).round_ties_even() as usize;
    let (n1, n2) = (Noise2::new(3.0, seed), Noise2::new(0.75, seed + 1));
    let [nx, ny, nz] = f.n;
    let (lo, hh) = (f.lo, f.h);
    let level: Vec<f64> = (0..nx * ny)
        .map(|i| {
            let dr = f64::from(f.d[i * nz + k]).max(0.0);
            let (x, y) = (lo[0] + hh * (i / ny) as f64, lo[1] + hh * (i % ny) as f64);
            let w = 1.0 + 0.2 * ((0.35 * x + 0.94 * y) * 2.1 + 1.3 * n1.at(x, y)).sin() + 0.12 * n1.at(x * 1.9, y * 1.9);
            let q = (x - FISH[0]).hypot(y - FISH[1]);
            let ring = (-(q / 3.4).powi(2)).exp();
            let w = w * (1.0 - 0.35 * ring) + ring * (0.35 + 0.2 * (q * 2.0 * PI / 1.25).cos());
            let lace = (1.0 - (n2.at(x, y) / 0.45).powi(2)).clamp(0.0, 1.0).powi(2); // rounded crests
            let w = w
                + (-(dr / 0.75).powi(2)).exp() * cfg.pick(1.0, 0.6) * (0.35 + 0.3 * lace)
                + cfg.pick(0.13, 0.08) * lace * (-(dr / 2.2).powi(2)).exp();
            w * (1.0 - 0.55 * smoothstep(9.6, 11.6, x.hypot(y))) // falls away to the rim
        })
        .collect();
    f.map(|p, d| {
        let [i, j] = [0, 1].map(|a| ((p[a] - lo[a]) / hh).round() as usize);
        d.min(0.8 * (p[2] - h - level[i * ny + j]))
    });
}

/// Limpets, mussels, barnacles and bladder wrack, each set on the rock where a ray from outside meets it.
fn shore_life(cfg: &Cfg, f: &Field, h: f64) -> Vec<Op> {
    let mut rng = Rng::new(77);
    let mut ops: Vec<Op> = Vec::new();
    let hit = |c: (f64, f64), a: f64, z: f64| {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        (f.surface_point(v(c.0, c.1, h + z), d, 9.0), d)
    };
    for (c, a, z, r) in [
        ((0.2, 4.6), 150.0, 4.6, 0.75),
        ((0.2, 4.6), 128.0, 5.6, 0.6),
        ((0.2, 4.6), 95.0, 3.2, 0.8),
        ((0.2, 4.6), 82.0, 4.6, 0.6),
        ((-3.5, -2.9), 250.0, 2.9, 0.7),
        ((-3.5, -2.9), 285.0, 3.7, 0.55),
        ((6.3, 6.1), 330.0, 2.7, 0.65),
        ((2.6, -0.7), 300.0, 3.7, 0.6),
        ((-6.8, 4.6), 200.0, 2.4, 0.6),
    ] {
        let (Some(p), d) = hit(c, a, z) else { continue };
        let n = (d + v(0.0, 0.0, 0.35)).unit();
        ops.push(add(Cone(p - n * 0.2, p + n * r * 0.75, r, cfg.pick(0.3, 0.42)), 0.05));
        let (u, vv, _) = frame(n, UP);
        if !cfg.fdm {
            for t in linspace(0.0, 2.0 * PI, 9).take(8) {
                let o = u * t.cos() + vv * t.sin();
                ops.push(add(Cone(p + o * r * 0.9, p + n * r * 0.72, 0.16, 0.14), 0.08));
            }
        }
    }
    for (c, a, z, n) in
        [((0.2, 4.6), 112.0, 2.0, 7), ((-3.5, -2.9), 215.0, 2.1, 6), ((6.3, 6.1), 20.0, 2.1, 6), ((2.6, -0.7), 325.0, 2.3, 5)]
    {
        for _ in 0..n {
            // mussels
            let (Some(p), d) = hit(c, a + rng.uniform(-14.0, 14.0), z + rng.uniform(-0.5, 0.6)) else { continue };
            let up = (rng.normal3(0.0, 1.0) * 0.5 + v(0.0, 0.0, 1.0)).unit();
            let s = up.cross(d).unit();
            ops.push(add(Ellipsoid(p, v(cfg.pick(0.33, 0.45), 0.48, 0.8), M3([s, up.cross(s), up])), 0.06));
        }
    }
    for (c, a, z, l) in [
        ((0.2, 4.6), 172.0, 3.6, 2.4),
        ((0.2, 4.6), 70.0, 6.0, 3.6),
        ((0.2, 4.6), 104.0, 6.2, 3.0),
        ((-3.5, -2.9), 195.0, 4.0, 2.4),
        ((6.3, 6.1), 350.0, 3.3, 2.0),
        ((-6.8, 4.6), 150.0, 3.0, 2.2),
        ((7.9, -2.8), 300.0, 1.9, 1.2),
    ] {
        for j in 0..3 {
            // wrack: forked straps with paired bladders
            let (Some(p), d) = hit(c, a + (j as f64 - 1.0) * 13.0, z) else { continue };
            let s = d.cross(v(0.0, 0.0, 1.0)).unit();
            ops.push(add(
                lock(
                    cfg,
                    p + v(0.0, 0.0, 0.2),
                    d * 0.5 + v(0.0, 0.0, 0.1) + s * 0.4 * (j as f64 - 1.0),
                    l * rng.uniform(0.8, 1.1),
                    0.5,
                    s,
                    v(0.0, 0.0, -1.0),
                    cfg.pick(0.42, 0.54),
                    11,
                    0.12,
                ),
                0.12,
            ));
            for sg in [-1.0, 1.0] {
                let q = p + d * 0.5 - v(0.0, 0.0, 0.4 * l * (0.6 + 0.2 * j as f64)) + s * sg * 0.32;
                ops.push(add(Sphere(q, cfg.pick(0.34, 0.45)), 0.06));
            }
        }
    }
    ops
}

/// Coalfish along pts from the snout to the root of the tail, r its half depth, `belly` the way its belly faces.
fn fish_ops(cfg: &Cfg, pts: &[V3], r: f64, belly: V3, fins: bool) -> Vec<Op> {
    let prof = linspace(0.0, 1.0, pts.len())
        .map(|t| interp(t, &[0.0, 0.12, 0.35, 0.65, 1.0], &[0.38, 0.75, 1.0, 0.75, 0.34]))
        .collect::<Vec<_>>();
    let up = -belly;
    let body = Loft::new(
        &pts.iter()
            .copied()
            .zip(prof.iter().copied())
            .map(|(p, k)| [p[0], p[1], p[2], cfg.r_feature(0.3).max(0.62 * r * k), 0.3_f64.max(r * k), 0.3_f64.max(r * k * 1.05)])
            .collect::<Vec<_>>(),
        Some(up),
        20,
    )
    .cap(0.8);
    let mut ops = vec![add(body.clone(), 0.05)];
    let (c, tt, uu, _, _) = body.at_t(1.0);
    let t = cfg.pick(0.31, 0.5);
    for sg in [-1.0, 1.0] {
        // tail lobes
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = c - tt * 0.2;
                        [q0[0], q0[1], q0[2], t, 0.3, 0.3]
                    },
                    {
                        let q0 = c + tt * r * 0.7 + uu * sg * r * 0.45;
                        [q0[0], q0[1], q0[2], t, 0.42, 0.42]
                    },
                    {
                        let q0 = c + tt * r * 1.5 + uu * sg * r * 0.95;
                        [q0[0], q0[1], q0[2], t, 0.3, 0.3]
                    },
                ],
                Some(uu),
                8,
            )
            .blade(0.0),
            0.08,
        ));
    }
    if fins {
        for (u, l, sg) in [(0.36, 0.55, 1.0), (0.6, 0.45, 1.0), (0.82, 0.3, 1.0), (0.6, 0.45, -1.0), (0.8, 0.3, -1.0)] {
            let (c, tt, uu, _, q) = body.at_t(u);
            let e = q[1] * 0.8;
            ops.push(add(
                Loft::new(
                    &vec![
                        {
                            let q0 = c + uu * sg * e;
                            [q0[0], q0[1], q0[2], t, 0.55, 0.5]
                        },
                        {
                            let q0 = c + uu * sg * (e + l * r) + tt * 0.35;
                            [q0[0], q0[1], q0[2], t, 0.32, 0.3]
                        },
                    ],
                    Some(tt),
                    6,
                )
                .blade(0.0),
                0.06,
            ));
        }
        for sx in [-1.0, 1.0] {
            let (c, tt, uu, s, q) = body.at_t(0.3);
            ops.push(add(
                Loft::new(
                    &vec![
                        {
                            let q0 = c + s * sx * q[0] * 0.8 - uu * 0.15;
                            [q0[0], q0[1], q0[2], t, 0.3, 0.3]
                        },
                        {
                            let q0 = c + s * sx * (q[0] + 0.45) + tt * 0.8 - uu * 0.4;
                            [q0[0], q0[1], q0[2], t, 0.36, 0.36]
                        },
                    ],
                    Some(uu),
                    6,
                )
                .blade(0.0),
                0.06,
            ));
        }
    }
    let (c, _, uu, s, q) = body.at_t(0.1);
    for sx in [-1.0, 1.0] {
        let e = c + s * sx * q[0] * 0.82 + uu * q[1] * 0.3;
        ops.push(add(Sphere(e, 0.24 * r + 0.08), 0.02));
        ops.push(sub(Sphere(e + s * sx * (0.2 * r + 0.1), 0.13), 0.02));
        let (g, t2, u2, s2, q2) = body.at_t(0.24);
        let a = linspace(-1.0, 1.0, 5)
            .map(|w| g + s2 * sx * q2[0] * w.cos() * 1.02 + u2 * q2[1] * w.sin() * 1.02 + t2 * 0.18 * w.cos())
            .collect::<Vec<_>>();
        ops.extend(a.iter().copied().zip(a[1..].iter().copied()).map(|(p0, p1)| sub(Cone(p0, p1, 0.1, 0.1), 0.03)));
        let a = linspace(0.34, 0.95, 6).map(|u| body.at_t(u)).collect::<Vec<_>>();
        let a = a.iter().map(|q| q.0 + q.3 * sx * q.4[0] * 1.02 + q.2 * 0.12 * r).collect::<Vec<_>>();
        ops.extend(a.iter().copied().zip(a[1..].iter().copied()).map(|(p0, p1)| sub(Cone(p0, p1, 0.07, 0.07), 0.03)));
    }
    ops
}

/// Woven straw creel (a kishie) with a carrying band, heaped with fish.
fn creel_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let c = CREEL + v(0.0, 0.0, h);
    let (hh, n) = (3.7, cfg.choose(14, 9) as f64);
    let row = cfg.pick(0.62, 0.95);
    let cfg_ = *cfg;
    let weave = move |p: V3| {
        let V3([x, y, z]) = p - c;
        let (r, th) = (x.hypot(y), y.atan2(x));
        let u = (z / hh).clamp(0.0, 1.0);
        let rr = 1.65 + 0.75 * u.powf(0.7);
        let rel = cfg_.pick(0.15, 0.17) * (n * th).cos() * (PI * z / row).cos() - 0.1 * (PI * z / row).sin().abs().powi(6);
        0.85 * (r - rr - rel).max(z - hh).max(-0.4 - z)
    };
    let mut ops = vec![add(Func(weave, c + v(-2.8, -2.8, -0.5), c + v(2.8, 2.8, hh + 0.1)), 0.05)];
    let top = c + v(0.0, 0.0, hh);
    ops.push(sub(Ellipsoid(top + v(0.0, 0.0, 0.35), v(1.75, 1.75, 1.3), M3::ID), 0.1));
    for ph in [0.0, PI] {
        // twisted rim
        let q = linspace(0.0, 2.0 * PI, 73)
            .map(|a| {
                top + v(2.32 * a.cos(), 2.32 * a.sin(), 0.0)
                    + v(a.cos() * (9.0 * a + ph).cos(), a.sin() * (9.0 * a + ph).cos(), (9.0 * a + ph).sin()) * 0.2
            })
            .collect::<Vec<_>>();
        ops.push(add(
            Loft::new(&q.iter().copied().map(|p| [p[0], p[1], p[2], 0.3, 0.3, 0.3]).collect::<Vec<_>>(), None, 110).cap(1.0),
            0.05,
        ));
    }
    let a = (-60.0_f64).to_radians(); // band hanging down the front
    let (o, s) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
    ops.push(add(
        cord(
            cfg,
            &[
                top + o * 2.3 - s * 1.0,
                top + o * 2.75 - s * 1.0 - v(0.0, 0.0, 1.0),
                top + o * 2.55 - v(0.0, 0.0, 2.2),
                top + o * 2.75 + s * 1.0 - v(0.0, 0.0, 1.0),
                top + o * 2.3 + s * 1.0,
            ],
            &vec![0.3; 5],
        ),
        0.1,
    ));
    for (a, lean, l) in [(205.0_f64, 0.55, 2.6), (285.0, 0.6, 2.5), (330.0, 0.5, 2.2), (150.0, 0.5, 2.3), (245.0, 0.2, 2.8)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let b = top + d * 0.6 - v(0.0, 0.0, 1.7);
        let e = top + d * (0.9 + lean) + v(0.0, 0.0, l - 1.3);
        let side = d.cross(v(0.0, 0.0, 1.0)).unit();
        ops.extend(fish_ops(cfg, &[e, (e * 2.0 + b) / 3.0 + v(0.0, 0.0, 0.1), (e + b * 2.0) / 3.0, b], 0.72, side, false));
    }
    ops
}

/// Gull standing on the back rim of the creel, a fish in its beak, one eye on the Wulver.
fn gull_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let top = CREEL + v(0.75, 1.75, hh + 3.9);
    let m = rot(0.0, 0.0, 68.0); // local -Y is ahead
    let p = |q: V3| top + m * q;
    let vv = |q: V3| m * q;
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        ops.push(add(cord(cfg, &[p(v(s * 0.5, 0.1, 1.7)), p(v(s * 0.5, 0.0, 0.0))], &[0.5, 0.36]), 0.15));
        ops.extend(
            [-0.3, 0.3]
                .into_iter()
                .map(|d| add(cord(cfg, &[p(v(s * 0.5, 0.1, 0.1)), p(v(s * 0.5 + d, -0.7, -0.05))], &[0.33, 0.28]), 0.08)),
        );
    }
    let body = Loft::new(
        &vec![
            {
                let q0 = p(v(0.0, -1.5, 2.7));
                [q0[0], q0[1], q0[2], 0.9, 0.9, 0.95]
            },
            {
                let q0 = p(v(0.0, -0.4, 2.3));
                [q0[0], q0[1], q0[2], 1.3, 1.1, 1.2]
            },
            {
                let q0 = p(v(0.0, 1.0, 2.2));
                [q0[0], q0[1], q0[2], 1.1, 0.85, 0.9]
            },
            {
                let q0 = p(v(0.0, 2.4, 2.35));
                [q0[0], q0[1], q0[2], 0.6, 0.4, 0.45]
            },
        ],
        Some(v(0.0, 0.0, 1.0)),
        18,
    );
    ops.push(add(body, 0.1));
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = p(v(0.0, -1.4, 2.8));
                    [q0[0], q0[1], q0[2], 0.85, 0.9, 0.9]
                },
                {
                    let q0 = p(v(0.0, -1.9, 3.7));
                    [q0[0], q0[1], q0[2], 0.66, 0.66, 0.66]
                },
                {
                    let q0 = p(v(0.0, -2.1, 4.4));
                    [q0[0], q0[1], q0[2], 0.7, 0.7, 0.7]
                },
            ],
            Some(vv(v(0.0, 1.0, 0.0))),
            12,
        )
        .cap(0.9),
        0.35,
    ));
    let h = p(v(0.0, -2.25, 4.75));
    ops.push(add(Ellipsoid(h, v(0.74, 0.95, 0.76), m), 0.2));
    ops.push(add(cord(cfg, &[p(v(0.0, -2.9, 4.75)), p(v(0.0, -3.7, 4.7)), p(v(0.0, -4.15, 4.4))], &[0.42, 0.36, 0.3]), 0.08));
    ops.push(add(cord(cfg, &[p(v(0.0, -2.9, 4.45)), p(v(0.0, -3.6, 4.2))], &[0.34, 0.3]), 0.05));
    for s in [-1.0, 1.0] {
        ops.push(add(Sphere(p(v(s * 0.6, -2.6, 4.95)), 0.2), 0.02));
        ops.push(sub(Sphere(p(v(s * 0.79, -2.65, 4.95)), 0.09), 0.01));
        // folded wing: shoulder, then three tiers of feathers, the primaries crossing over the tail
        for (j, (y0, z0, y1, z1, w)) in
            [(-1.3, 2.9, 1.7, 2.75, 0.75), (-1.0, 2.5, 2.4, 2.6, 0.62), (-0.6, 2.1, 1.6, 2.15, 0.5)].into_iter().enumerate()
        {
            ops.push(add(
                Loft::new(
                    &vec![
                        {
                            let q0 = p(v(s * 0.95, y0, z0));
                            [q0[0], q0[1], q0[2], cfg.pick(0.33, 0.5), w * 0.8, w * 0.8]
                        },
                        {
                            let q0 = p(v(s * (1.3 - 0.05 * j as f64), (y0 + y1) / 2.0 - 0.4, (z0 + z1) / 2.0 + 0.05));
                            [q0[0], q0[1], q0[2], cfg.pick(0.33, 0.5), w, w]
                        },
                        {
                            let q0 = p(v(s * (if j != 0 { 0.75 } else { 0.55 }), y1, z1));
                            [q0[0], q0[1], q0[2], cfg.pick(0.31, 0.5), 0.36, 0.36]
                        },
                    ],
                    Some(v(0.0, 0.0, 1.0)),
                    12,
                )
                .blade(0.0),
                0.05,
            ));
        }
        ops.push(add(
            cord(cfg, &[p(v(s * 0.8, 1.2, 2.75)), p(v(s * 0.4, 2.7, 2.75)), p(v(-s * 0.15, 3.8, 2.8))], &[0.42, 0.4, 0.3]),
            0.06,
        ));
        for y in [0.3, 0.9, 1.5] {
            // feather edges
            ops.push(sub(Cone(p(v(s * 1.72, y - 0.5, 2.3)), p(v(s * 1.5, y + 0.2, 3.1)), 0.09, 0.09), 0.03));
        }
    }
    for a in [-14.0_f64, 0.0, 14.0] {
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = p(v(0.0, 2.0, 2.3));
                        [q0[0], q0[1], q0[2], cfg.pick(0.33, 0.5), 0.4, 0.4]
                    },
                    {
                        let q0 = p(v(3.7 * a.to_radians().sin() * 0.6, 3.7, 2.35));
                        [q0[0], q0[1], q0[2], cfg.pick(0.31, 0.5), 0.42, 0.42]
                    },
                ],
                Some(vv(v(1.0, 0.0, 0.0))),
                6,
            )
            .blade(0.0),
            0.04,
        ));
    }
    let fs = [(1.7, -3.9, 4.35), (0.7, -3.75, 4.6), (-0.3, -3.7, 4.55), (-1.4, -3.9, 4.1)]
        .into_iter()
        .map(|q| p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>();
    {
        let mut all: Vec<Op> = ops;
        all.extend(fish_ops(cfg, &fs, 0.62, vv(v(0.0, 0.0, -1.0)), false));
        all
    }
}

fn lift(q: V3, h: f64) -> V3 {
    q + v(0.0, 0.0, h)
}

/// (rod point, rod direction, palm direction) of the fist on side s.
fn grip(h: f64, s: f64) -> (V3, V3, V3) {
    let r = ROD.iter().copied().map(|p| lift(p, h)).collect::<Vec<_>>();
    let p = if s > 0.0 { r[1] } else { r[2] };
    let w = if s > 0.0 { (r[2] - r[1]).unit() } else { (r[3] - r[1]).unit() };
    let e = lift(EL[s], h) - p;
    (p, w, (e - w * e.dot(w)).unit())
}

fn flesh_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let a = |q: V3| lift(q, h);
    let mut ops = vec![add(
        Loft::new(
            &vec![
                {
                    let q0 = a(v(0.0, 3.5, 8.3));
                    [q0[0], q0[1], q0[2], 2.35, 1.6, 1.8]
                },
                {
                    let q0 = a(v(0.1, 3.8, 10.3));
                    [q0[0], q0[1], q0[2], 1.95, 1.35, 1.5]
                },
                {
                    let q0 = a(v(0.1, 3.7, 12.3));
                    [q0[0], q0[1], q0[2], 2.45, 1.65, 1.75]
                },
                {
                    let q0 = a(v(0.0, 3.2, 14.2));
                    [q0[0], q0[1], q0[2], 3.05, 1.8, 2.0]
                },
                {
                    let q0 = a(v(0.0, 2.6, 15.9));
                    [q0[0], q0[1], q0[2], 2.4, 1.5, 1.8]
                },
                {
                    let q0 = a(v(-0.1, 1.7, 17.4));
                    [q0[0], q0[1], q0[2], 1.4, 1.4, 1.6]
                },
                {
                    let q0 = a(v(-0.2, 1.0, 18.6));
                    [q0[0], q0[1], q0[2], 1.25, 1.3, 1.4]
                },
            ],
            Some(v(0.0, -1.0, 0.0)),
            30,
        ),
        0.0,
    )];
    for s in [-1.0, 1.0] {
        let (sh, el) = (lift(SH[s], h), lift(EL[s], h));
        let (p, _, n) = grip(h, s);
        let wr = p + n * 1.35;
        // chest
        // shoulder blade
        ops.push(add(Ellipsoid(a(v(s * 1.4, 1.7, 14.4)), v(1.5, 0.85, 1.15), rot(12.0, 0.0, s * -14.0)), 0.5));
        ops.push(add(muscle(a(v(s * 2.6, 4.2, 14.8)), a(v(s * 1.7, 4.8, 10.8)), 1.0, 0.8, 0.5), 0.7));
        ops.push(add(muscle(a(v(s * 0.8, 2.6, 17.6)), sh + v(0.0, 0.5, 0.5), 0.8, 0.85, 0.6), 0.7));
        ops.push(add(Ellipsoid(a(v(s * 1.7, 4.9, 14.2)), v(1.2, 0.6, 1.5), rot(0.0, s * 14.0, 0.0)), 0.4));
        ops.push(add(Sphere(sh, 1.45), 0.7));
        ops.push(add(cord(cfg, &[sh, (sh + el) / 2.0, el], &[1.15, 1.05, 0.88]), 0.4));
        ops.push(add(muscle(sh * 0.75 + el * 0.25, sh * 0.15 + el * 0.85, 1.05, 1.1, 0.5), 0.4));
        ops.push(add(Sphere(el, 0.85), 0.3));
        ops.push(add(cord(cfg, &[el, el * 0.65 + wr * 0.35, wr], &[0.88, 1.02, 0.62]), 0.3));
        let (kn, an) = (lift(KNEE[s], h), lift(ANKLE[s], h));
        let back = v(0.0, 1.0, 0.1).unit();
        ops.push(add(cord(cfg, &[kn, kn * 0.6 + an * 0.4 + back * 0.25, an], &[1.15, 1.05, 0.68]), 0.3));
        ops.push(add(muscle(kn * 0.95 + an * 0.05 + back * 0.4, kn * 0.4 + an * 0.6 + back * 0.45, 0.95, 0.9, 0.5), 0.4));
    }
    for z in [11.0, 12.2] {
        // stomach
        for s in [-1.0, 1.0] {
            ops.push(add(Ellipsoid(a(v(s * 0.75, 2.35, z)), v(0.75, 0.4, 0.6), M3::ID), 0.3));
        }
    }
    ops
}

/// Clawed foot below the ankle; local -Y is ahead.
fn foot_ops(cfg: &Cfg, an: V3, yaw: f64, pitch: f64) -> Vec<Op> {
    let r = rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0);
    let p = |q: V3| an + r * q;
    let mut ops = vec![add(
        Loft::new(
            &vec![
                {
                    let q0 = p(v(0.0, 0.75, -0.55));
                    [q0[0], q0[1], q0[2], 0.62, 0.7, 0.5]
                },
                {
                    let q0 = p(v(0.0, -0.4, -0.3));
                    [q0[0], q0[1], q0[2], 0.72, 0.75, 0.6]
                },
                {
                    let q0 = p(v(0.0, -1.6, -0.5));
                    [q0[0], q0[1], q0[2], 1.0, 0.55, 0.45]
                },
            ],
            Some(r * v(0.0, 0.0, 1.0)),
            12,
        )
        .cap(0.8),
        0.3,
    )];
    for (x, l) in [(-0.84, 1.0), (-0.29, 1.25), (0.29, 1.25), (0.84, 1.0)] {
        ops.push(add(
            cord(
                cfg,
                &[p(v(x * 0.8, -1.6, -0.5)), p(v(x * 1.1, -1.7 - l * 0.55, -0.28)), p(v(x * 1.15, -1.7 - l, -0.6))],
                &[0.42, 0.42, 0.36],
            ),
            0.1,
        ));
        ops.push(add(
            cord(
                cfg,
                &[p(v(x * 1.15, -1.65 - l, -0.4)), p(v(x * 1.2, -2.15 - l, -0.5)), p(v(x * 1.2, -2.4 - l, -0.85))],
                &[0.33, 0.3, cfg.r_feature(0.24)],
            ),
            0.04,
        ));
    }
    ops
}

fn fist_ops(cfg: &Cfg, h: f64, s: f64) -> Vec<Op> {
    let (p, w, n) = grip(h, s);
    let mut b = w.cross(n);
    if b[2] < 0.0 {
        b = -b;
    }
    let m = M3([w, b, n]);
    let mut ops = vec![add(Ellipsoid(p + n * 0.72 + b * 0.1, v(1.15, 0.82, 0.62), m), 0.25)];
    let q = cfg.r_haft(0.45) + 0.24;
    for i in 0..4 {
        // fingers over the top and round the front
        let c = p + w * (0.62 * (i as f64 - 1.5));
        let pts = [35.0_f64, 90.0, 150.0, 205.0]
            .iter()
            .enumerate()
            .map(|(j, t)| c + (n * t.to_radians().cos() + b * t.to_radians().sin()) * q * (if j == 1 { 1.12 } else { 1.0 }))
            .collect::<Vec<_>>();
        ops.push(add(lcord(&pts, &[0.37, 0.4, 0.36, 0.31]), 0.05));
        ops.push(add(Cone(pts[pts.len() - 1], pts[pts.len() - 1] - b * 0.35 + n * 0.1, 0.27, cfg.r_feature(0.2)), 0.03));
    }
    let c = p + w * (if s < 0.0 { 1.0 } else { 1.1 });
    let pts = vec![c * 0.4 + p * 0.6 + n * 0.8 - b * 0.4, c - b * q * 1.05 + n * 0.1, c + w * 0.35 - n * q * 0.8 - b * 0.35];
    ops.push(add(lcord(&pts, &[0.42, 0.4, 0.32]), 0.1));
    ops
}

/// Wool breeches, torn off below the knee, with a patch, a rope belt, a knife and a coil of line.
fn breeches_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let a = |q: V3| lift(q, h);
    let mut rng = Rng::new(4);
    let mut ops = vec![add(
        Loft::new(
            &vec![
                {
                    let q0 = a(v(0.0, 3.3, 7.6));
                    [q0[0], q0[1], q0[2], 2.9, 2.0, 2.2]
                },
                {
                    let q0 = a(v(0.0, 3.5, 8.8));
                    [q0[0], q0[1], q0[2], 2.7, 1.9, 2.05]
                },
                {
                    let q0 = a(v(0.05, 3.7, 10.0));
                    [q0[0], q0[1], q0[2], 2.25, 1.6, 1.75]
                },
            ],
            Some(v(0.0, -1.0, 0.0)),
            14,
        )
        .cap(0.5),
        0.0,
    )];
    for s in [-1.0, 1.0] {
        let (hp, kn, an) = (lift(HIP[s], h), lift(KNEE[s], h), lift(ANKLE[s], h));
        let (t, d) = ((kn - hp).unit(), (an - kn).unit());
        ops.push(add(
            Loft::new(
                &vec![
                    [hp[0], hp[1], hp[2], 1.8, 1.7, 1.7],
                    {
                        let q0 = hp * 0.55 + kn * 0.45;
                        [q0[0], q0[1], q0[2], 1.72, 1.6, 1.75]
                    },
                    {
                        let q0 = kn - t * 0.4;
                        [q0[0], q0[1], q0[2], 1.45, 1.45, 1.4]
                    },
                ],
                Some(v(0.0, 0.0, 1.0)),
                16,
            )
            .cap(0.7),
            0.5,
        ));
        ops.push(add(Sphere(kn, 1.42), 0.4));
        let cuff = kn + d * 1.9;
        ops.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = kn + d * 0.2;
                        [q0[0], q0[1], q0[2], 1.4, 1.4, 1.4]
                    },
                    {
                        let q0 = kn + d * 1.1;
                        [q0[0], q0[1], q0[2], 1.38, 1.35, 1.45]
                    },
                    [cuff[0], cuff[1], cuff[2], 1.55, 1.5, 1.6],
                ],
                Some(v(0.0, -1.0, 0.0)),
                10,
            )
            .cap(0.2),
            0.35,
        ));
        let (u, vv, _) = frame(d, UP);
        for i in 0..9 {
            // torn edge
            let g = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / 9.0;
            let o = u * g.cos() + vv * g.sin();
            ops.push(add(
                lock(cfg, cuff - d * 0.4 + o * 1.25, d + o * 0.15, rng.uniform(1.0, 1.9), 0.62, d.cross(o), d, 0.36, 11, 0.0),
                0.12,
            ));
        }
        for (q, r0) in [(0.18, 0.33), (0.36, 0.3), (0.86, 0.28)] {
            // folds drawn across the thigh and at the knee
            let c = hp * (1.0 - q) + kn * q;
            let up = (v(0.0, 0.0, 1.0) - t * t[2]).unit();
            let sd = t.cross(up) * (if t.cross(up)[0] * s > 0.0 { 1.0 } else { -1.0 });
            let r = 1.75 - 0.3 * q;
            let pts = [-35.0_f64, 10.0, 55.0, 105.0, 140.0].map(|g| {
                let g = g.to_radians();
                c + (sd * g.cos() + up * g.sin()) * r * 1.0 + t * (0.9 * g.sin() - 0.5)
            });
            let fold =
                if !cfg.fdm { cord(cfg, &pts, &[0.18, r0, r0, r0 * 0.9, 0.16]) } else { lcord(&pts, &[0.3, 0.4, 0.4, 0.4, 0.3]) };
            ops.push(add(fold, 0.3));
        }
        for g in [40.0_f64, 160.0, 265.0] {
            let o = u * g.to_radians().cos() + vv * g.to_radians().sin();
            ops.push(add(lcord(&[kn + o * 1.2 + d * 0.2, kn + o * 1.42 + d * 1.0, cuff + o * 1.5], &[0.2, 0.3, 0.26]), 0.3));
        }
        // patch on the outside of the left knee, square with stitches
        if s > 0.0 {
            let n = v(0.35, -0.55, 0.75).unit();
            let (uu, vv2, ww) = frame(n, UP);
            let c = kn + n * 1.36;
            ops.push(add(Ellipsoid(c - n * 0.05, v(1.15, 1.0, 0.3), M3([uu, vv2, ww])), 0.03));
            for i in 0..10 {
                let g = 2.0 * PI * i as f64 / 10.0;
                let o = uu * g.cos() * 1.05 + vv2 * g.sin() * 0.92;
                ops.push(add(
                    Cone(c + o * 0.8 + n * 0.1, c + o * 1.2 - n * 0.22, cfg.pick(0.19, 0.24), cfg.pick(0.19, 0.24)),
                    0.05,
                ));
            }
        }
    }
    // rope belt, twisted, knotted in front
    let c = a(v(0.05, 3.68, 10.05));
    for ph in [0.0, PI] {
        let mut q: Vec<V3> = Vec::new();
        for g in linspace(0.0, 2.0 * PI, 61) {
            let (m, e) = ((12.0 * g + ph).cos() * 0.2, (12.0 * g + ph).sin() * 0.2);
            q.push(c + v(g.sin() * (2.3 + m), -g.cos() * ((if g.cos() > 0.0 { 1.66 } else { 1.82 }) + m), e));
        }
        ops.push(add(
            Loft::new(&q.iter().copied().map(|p| [p[0], p[1], p[2], 0.3, 0.3, 0.3]).collect::<Vec<_>>(), None, 110).cap(1.0),
            0.05,
        ));
    }
    let k = a(v(0.6, 1.95, 10.05));
    ops.push(add(Sphere(k, 0.55), 0.08));
    ops.push(add(cord(cfg, &[k, k + v(0.35, -0.45, -0.8), k + v(0.5, -0.75, -1.9)], &[0.34, 0.32, 0.38]), 0.05));
    ops.push(add(cord(cfg, &[k, k + v(-0.35, -0.4, -0.8), k + v(-0.5, -0.75, -1.5)], &[0.34, 0.32, 0.38]), 0.05));
    // sheathed knife behind the right hip
    let (kp, d) = (a(v(-1.7, 5.25, 9.9)), v(-0.5, 0.35, -1.0).unit());
    let s = d.cross(v(0.4, 1.0, 0.0)).unit();
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = kp + d * 0.1;
                    [q0[0], q0[1], q0[2], 0.42, 0.62, 0.62]
                },
                {
                    let q0 = kp + d * 1.6;
                    [q0[0], q0[1], q0[2], 0.4, 0.56, 0.56]
                },
                {
                    let q0 = kp + d * 2.8;
                    [q0[0], q0[1], q0[2], 0.36, 0.34, 0.34]
                },
            ],
            Some(s),
            8,
        )
        .blade(0.0),
        0.05,
    ));
    ops.push(add(Cone(kp, kp - d * 1.7, 0.42, 0.46), 0.03));
    ops.push(add(Sphere(kp - d * 1.8, 0.52), 0.05));
    // coil of spare line on the left
    let c = a(v(1.6, 5.75, 9.0));
    for (j, (r, z)) in [(1.15, 0.0), (0.98, 0.3), (1.2, -0.3)].into_iter().enumerate() {
        ops.push(add(
            Ring(c + v(0.1 * j as f64, 0.1 * j as f64, z * 0.4), v(0.45, 1.0, 0.1 + z * 0.5).unit(), r, cfg.pick(0.3, 0.42)),
            0.04,
        ));
    }
    ops.push(add(cord(cfg, &[c + v(-0.1, 0.0, 1.1), a(v(1.3, 5.5, 10.2))], &[0.42, 0.42]), 0.08));
    ops
}

/// (masses, details) of the wolf's head; local frame: faces -Y, z up, origin in the middle of the skull.
fn head_ops(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>) {
    let c = HEAD + v(0.0, 0.0, h);
    let pp = |q: V3| c + HROT * q;
    let vv = |q: V3| HROT * q;
    let ee = |q: V3, rad: V3, rr: Option<M3>| {
        Ellipsoid(
            pp(q),
            rad,
            match rr {
                Some(rr) => HROT * rr,
                None => HROT,
            },
        )
    };
    let up = vv(v(0.0, 0.0, 1.0));
    let m =
        vec![add(ee(v(0.0, 0.3, 0.35), v(1.75, 1.95, 1.55), None), 0.4), add(ee(v(0.0, 1.2, -0.7), v(1.6, 1.7, 1.8), None), 0.6)];
    let mut d = vec![
        add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(v(0.0, -0.7, 0.0));
                        [q0[0], q0[1], q0[2], 1.38, 1.05, 0.75]
                    },
                    {
                        let q0 = pp(v(0.0, -1.9, -0.22));
                        [q0[0], q0[1], q0[2], 1.06, 0.82, 0.52]
                    },
                    {
                        let q0 = pp(v(0.0, -3.1, -0.38));
                        [q0[0], q0[1], q0[2], 0.88, 0.7, 0.44]
                    },
                    {
                        let q0 = pp(v(0.0, -4.0, -0.46));
                        [q0[0], q0[1], q0[2], 0.76, 0.6, 0.4]
                    },
                ],
                Some(up),
                16,
            )
            .cap(0.7),
            0.35,
        ),
        add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(v(0.0, -0.2, -1.1));
                        [q0[0], q0[1], q0[2], 1.15, 0.5, 0.6]
                    },
                    {
                        let q0 = pp(v(0.0, -1.7, -1.12));
                        [q0[0], q0[1], q0[2], 0.76, 0.42, 0.42]
                    },
                    {
                        let q0 = pp(v(0.0, -3.45, -1.13));
                        [q0[0], q0[1], q0[2], 0.52, 0.36, 0.34]
                    },
                ],
                Some(up),
                14,
            )
            .cap(0.8),
            0.12,
        ),
    ];
    // lip line, nose, nostrils
    d.push(add(ee(v(0.0, -4.45, -0.18), v(0.62, 0.46, 0.48), None), 0.08));
    d.push(sub(Cone(pp(v(0.0, -4.95, -0.25)), pp(v(0.0, -4.75, -0.7)), 0.08, 0.08), 0.03));
    for s in [-1.0, 1.0] {
        d.push(sub(ee(v(s * 0.3, -4.86, -0.2), v(0.13, 0.2, 0.15), None), 0.03));
        let lip = vec![
            pp(v(s * 0.45, -4.45, -0.82)),
            pp(v(s * 0.74, -3.5, -0.86)),
            pp(v(s * 0.92, -2.2, -0.86)),
            pp(v(s * 1.2, -1.0, -0.72)),
            pp(v(s * 1.42, -0.45, -0.45)),
        ];
        d.extend(lip.iter().copied().zip(lip[1..].iter().copied()).map(|(p, q)| sub(Cone(p, q, 0.13, 0.13), 0.04)));
        d.push(add(
            lcord(
                &lip.iter().copied().map(|p| p + vv(v(-s * 0.05, 0.0, 0.27))).collect::<Vec<_>>(),
                &[0.2, 0.24, 0.26, 0.26, 0.2],
            ),
            0.12,
        ));
        d.push(add(Cone(pp(v(s * 0.58, -3.75, -0.75)), pp(v(s * 0.6, -3.8, -1.35)), 0.24, cfg.pick(0.17, 0.26)), 0.03));
        for y in [-3.2, -2.75, -2.3] {
            // whisker pits
            d.push(sub(Sphere(pp(v(s * 0.86, y, -0.25)), 0.09), 0.03));
        }
        // eye under a slanting brow
        let e = v(s * 1.02, -1.28, 0.72);
        d.push(sub(ee(e + v(s * 0.12, -0.22, 0.02), v(0.6, 0.45, 0.4), Some(rot(0.0, -s * 22.0, 0.0))), 0.1));
        d.push(add(Sphere(pp(e + v(-s * 0.02, 0.0, 0.0)), 0.42), 0.02));
        d.push(sub(Sphere(pp(e + v(s * 0.1, -0.42, 0.0)), 0.14), 0.02));
        d.push(add(
            lcord(
                &[
                    pp(v(s * 0.4, -1.6, 0.9)),
                    pp(v(s * 0.85, -1.5, 1.3)),
                    pp(v(s * 1.38, -0.88, 1.36)),
                    pp(v(s * 1.62, -0.2, 1.1)),
                ],
                &[0.22, 0.28, 0.32, 0.26],
            ),
            0.3,
        ));
        d.push(add(
            lcord(&[pp(v(s * 0.5, -1.85, 0.5)), pp(v(s * 1.0, -1.6, 0.26)), pp(v(s * 1.55, -0.95, 0.5))], &[0.14, 0.18, 0.16]),
            0.1,
        ));
        // ears: broad blades, hollow in front
        let (b, t) = (v(s * 1.15, 0.5, 1.5), v(s * 1.9, 0.55, 3.55));
        let side = vv(v(1.0, -0.0, 0.0));
        let ax = b * 0.55 + t * 0.45;
        d.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(b);
                        [q0[0], q0[1], q0[2], 0.5, 1.05, 1.05]
                    },
                    {
                        let q0 = pp(ax);
                        [q0[0], q0[1], q0[2], cfg.pick(0.42, 0.52), 1.0, 1.0]
                    },
                    {
                        let q0 = pp(b * 0.2 + t * 0.8);
                        [q0[0], q0[1], q0[2], cfg.pick(0.36, 0.5), 0.56, 0.56]
                    },
                    {
                        let q0 = pp(t);
                        [q0[0], q0[1], q0[2], cfg.r_feature(0.31), 0.32, 0.32]
                    },
                ],
                Some(side),
                12,
            )
            .blade(0.0),
            0.2,
        ));
        d.push(sub(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(b + v(s * 0.08, -0.62, 0.35));
                        [q0[0], q0[1], q0[2], 0.2, 0.6, 0.6]
                    },
                    {
                        let q0 = pp(ax + v(0.0, -0.55, 0.0));
                        [q0[0], q0[1], q0[2], 0.24, 0.62, 0.62]
                    },
                    {
                        let q0 = pp(b * 0.25 + t * 0.75 + v(0.0, -0.5, 0.0));
                        [q0[0], q0[1], q0[2], 0.12, 0.2, 0.2]
                    },
                ],
                Some(side),
                10,
            )
            .blade(0.0),
            0.08,
        ));
        d.push(add(
            lock(
                cfg,
                pp(v(s * 0.85, -0.05, 1.6)),
                vv(v(s * 0.25, -0.2, 1.0)),
                1.3,
                0.3,
                vv(v(1.0, 0.0, 0.0)),
                vv(v(s * 0.3, 0.1, 1.0)),
                0.3,
                11,
                0.1,
            ),
            0.08,
        ));
        // cheek locks in three rows, sweeping back
        for (y, a0, l) in [(-0.35, 0.0, 1.7), (0.55, 8.0, 2.1), (1.5, 0.0, 2.4)] {
            for a in common::arange(58.0, 160.0, 21.0).map(|w| w + a0) {
                let g = a.to_radians();
                let o = v(s * g.sin(), 0.0, g.cos());
                let p = v(0.0, y, -0.25) + o.zip(v(1.6, 0.0, 1.55), |a, b| a * b);
                d.push(add(
                    lock(
                        cfg,
                        pp(p),
                        vv(v(o[0] * 0.7, 0.8, o[2] * 0.7 - 0.2)),
                        l * (0.9 + 0.2 * (a * 7.0).sin()),
                        0.45,
                        vv(o.cross(v(0.0, 1.0, 0.0))),
                        vv(v(o[0] * 0.3, 0.6, -0.8)),
                        0.33,
                        11,
                        0.1,
                    ),
                    0.1,
                ));
            }
        }
    }
    d.push(sub(Cone(pp(v(0.0, -1.9, 0.62)), pp(v(0.0, -0.6, 1.72)), 0.14, 0.2), 0.15)); // furrow of the brow
    for (x, y, l) in [(-0.6, 0.0, 1.5), (0.0, -0.2, 1.7), (0.6, 0.0, 1.5), (-0.35, 0.9, 1.9), (0.35, 0.9, 1.9)] {
        d.push(add(
            lock(
                cfg,
                pp(v(x, y, 1.6)),
                vv(v(x * 0.2, 1.0, 0.45)),
                l,
                0.4,
                vv(v(1.0, 0.0, 0.0)),
                vv(v(0.0, 0.8, -0.5)),
                0.32,
                11,
                0.1,
            ),
            0.1,
        ));
    }
    for (z, l, n) in [(1.1, 2.0, 5), (0.2, 2.1, 5), (-0.7, 2.2, 5)] {
        for x in linspace(-1.2, 1.2, n).map(|w| w + (if z == 0.2 { 0.25 } else { 0.0 })) {
            d.push(add(
                lock(
                    cfg,
                    pp(v(x, 2.05 - 0.28 * x * x + 0.25 * (1.1 - z), z)),
                    vv(v(x * 0.3, 0.9, -0.25)),
                    l,
                    0.46,
                    vv(v(1.0, 0.0, 0.0)),
                    vv(v(x * 0.1, 0.25, -1.0)),
                    0.34,
                    11,
                    0.1,
                ),
                0.12,
            ));
        }
    }
    (m, d)
}

/// Ruff, mane and the longer locks on chest, elbows, shins and shoulders.
fn hair_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let a = |q: V3| lift(q, h);
    let mut rng = Rng::new(12);
    let mut ops: Vec<Op> = Vec::new();
    for (z, r, l, n, y0) in [(15.7, 1.9, 2.0, 11, 2.3), (16.7, 1.65, 2.2, 11, 1.9), (17.7, 1.5, 2.2, 10, 1.3)] {
        // ruff, lowest ring first
        for i in 0..n {
            let g = 2.0 * PI * (i as f64 + 0.5 * (n % 2) as f64 + rng.uniform(-0.15, 0.15)) / n as f64;
            let o = v(g.sin(), -g.cos(), 0.0);
            if z < 16.0 && o[0].abs() > 0.75 {
                continue;
            }
            ops.push(add(
                lock(
                    cfg,
                    a(v(-0.1, y0, z)) + o.zip(v(r, r * 0.95, 0.0), |a, b| a * b),
                    o * 0.9 + v(0.0, 0.0, -0.35),
                    l * rng.uniform(0.85, 1.2),
                    0.52,
                    o.cross(v(0.0, 0.0, 1.0)),
                    o * 0.25 + v(0.0, 0.0, -1.0),
                    0.34,
                    11,
                    0.12,
                ),
                0.12,
            ));
        }
    }
    for (i, z) in [15.6, 14.4, 13.2, 12.0].into_iter().enumerate() {
        // mane down the spine
        for x in [-0.7_f64, 0.0, 0.7] {
            let w = 1.0 - 0.14 * i as f64;
            ops.push(add(
                lock(
                    cfg,
                    a(v(x * w, 4.75 + 0.18 * i as f64 - 0.12 * x.abs(), z + 0.25 * x.abs())),
                    v(x * 0.3, 0.9, -0.5),
                    2.0 * w * rng.uniform(0.9, 1.15),
                    0.46,
                    v(1.0, 0.0, 0.0),
                    v(x * 0.1, 0.1, -1.0),
                    0.33,
                    11,
                    0.1,
                ),
                0.12,
            ));
        }
    }
    for (x, z, l) in
        [(-0.9_f64, 14.6, 1.6), (0.9, 14.7, 1.6), (0.0, 14.7, 2.0), (-0.45, 13.6, 1.6), (0.45, 13.5, 1.6), (0.0, 12.7, 1.5)]
    {
        // chest
        ops.push(add(
            lock(
                cfg,
                a(v(x, 1.35 + 0.1 * x.abs() + 0.12 * (14.7 - z), z)),
                v(x * 0.2, -0.6, -0.6),
                l,
                0.42,
                v(1.0, 0.0, 0.0),
                v(-x * 0.2, 0.05, -1.0),
                0.32,
                11,
                0.1,
            ),
            0.12,
        ));
    }
    for s in [-1.0, 1.0] {
        let (sh, el) = (lift(SH[s], h), lift(EL[s], h));
        let out = (el - sh + (el - grip(h, s).0)).unit();
        for g in [-0.4, 0.4] {
            // point of the elbow
            ops.push(add(
                lock(
                    cfg,
                    el + v(0.0, g, 0.35),
                    out + v(0.0, 0.0, 0.2),
                    1.25,
                    0.5,
                    v(0.0, 1.0, 0.0),
                    v(0.0, 0.0, -1.0),
                    0.4,
                    11,
                    0.05,
                ),
                0.35,
            ));
        }
        for g in [-50.0_f64, 0.0, 50.0] {
            // tufts capping the shoulder
            let t = g.to_radians();
            ops.push(add(
                lock(
                    cfg,
                    sh + v(s * 0.85, -1.0 * t.sin(), 0.75),
                    v(s * 0.6, -0.3 * t.sin(), -0.7),
                    1.5,
                    0.5,
                    v(0.0, 1.0, 0.0),
                    v(-s * 0.1, 0.0, -1.0),
                    0.36,
                    11,
                    0.1,
                ),
                0.35,
            ));
        }
        let (an, kn) = (lift(ANKLE[s], h), lift(KNEE[s], h));
        for q in [0.55, 0.78] {
            for e in [-1.0, 1.0] {
                ops.push(add(
                    lock(
                        cfg,
                        kn * (1.0 - q) + an * q + v(e * 0.4, 0.55, 0.0),
                        v(e * 0.4, 0.7, -0.6),
                        1.4,
                        0.38,
                        v(1.0, 0.0, 0.0),
                        v(0.0, 0.15, -1.0),
                        0.32,
                        11,
                        0.1,
                    ),
                    0.12,
                ));
            }
        }
    }
    ops
}

/// Short hair over the bare body, lying along each limb.
fn coat(cfg: &Cfg, f: &mut Field, h: f64) {
    let a = |q: V3| lift(q, h);
    let (amp, ww, l) = (cfg.pick(0.17, 0.15), 0.5, 1.15);
    let mut regs = Vec::new();
    for s in [-1.0, 1.0] {
        let [sh, el, kn, an] = [SH, EL, KNEE, ANKLE].map(|j| lift(j[s], h));
        let (p, _, n) = grip(h, s);
        for (i, (p0, p1, r)) in [(sh, el, 1.8), (el, p + n * 1.6, 1.5), (kn, an, 1.7)].into_iter().enumerate() {
            let flow = (p1 - p0 + v(0.0, 0.0, -0.5)).unit();
            regs.push(LockFur::new(cfg, vec![(p0, p1, r)], flow, ww, l, amp, (50 + 7 * i as i64 + s as i64) as u64));
        }
    }
    let chest = vec![(a(v(0.0, 3.6, 9.5)), a(v(0.0, 2.8, 15.4)), 3.0)];
    regs.push(LockFur::new(cfg, chest, v(0.0, 0.1, -1.0), ww * 1.1, l * 1.1, amp, 91));
    let p = HEAD + v(0.0, 0.0, h);
    regs.push(LockFur::new(cfg, vec![(p, p, 2.4)], HROT * v(0.0, 1.0, -0.2), 0.42, 0.9, amp * 0.8, 95));
    fur_pass(f, &regs, &LockFur::new(cfg, vec![], v(0.0, 0.1, -1.0), ww, l, amp, 99), &[], 0.6);
}

/// Knotty driftwood rod with whippings, the line and the fish on it in its crown of spray.
fn rod_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let r = ROD.iter().copied().map(|p| lift(p, h)).collect::<Vec<_>>();
    let rod_ = lcord(
        &r,
        &[
            cfg.r_haft(0.54),
            cfg.r_haft(0.5),
            cfg.r_haft(0.46),
            cfg.r_haft(0.4),
            cfg.r_haft(0.36),
            cfg.r_haft(0.33),
            cfg.r_haft(0.33),
        ],
    );
    let mut ops = vec![add(rod_.clone(), 0.04)];
    for (q, k) in [(0.04, 1.35), (0.27, 1.25), (0.52, 1.3), (0.66, 1.3)] {
        // knots
        let (c, t, u, ss, rr) = rod_.at_t(q);
        ops.push(add(Ellipsoid(c + u * 0.12, v(rr[0] * k, rr[0] * k, 0.55), M3([ss, u, t])), 0.15));
    }
    let (c, t, u, _, _) = rod_.at_t(0.6);
    ops.push(add(Cone(c, c + (u + t * 0.6).unit() * 1.2, 0.36, cfg.r_feature(0.3)), 0.12)); // stub of a twig
    for q in [0.55, 0.57, 0.59, 0.74, 0.76, 0.93, 0.95, 0.97] {
        let (c, t, _, _, rr) = rod_.at_t(q);
        ops.push(add(Ring(c, t.unit(), rr[0], cfg.pick(0.15, 0.2)), 0.03));
    }
    let mouth = v(FISH[0] - 0.55, FISH[1] - 0.1, h + 6.6);
    ops.push(add(
        lcord(
            &[r[r.len() - 1], (r[r.len() - 1] + mouth) / 2.0 + v(0.05, 0.0, 0.0), mouth - v(0.0, 0.0, 0.3)],
            &vec![cfg.pick(0.31, 0.5); 3],
        ),
        0.05,
    ));
    let [x, y] = FISH;
    let body = vec![
        mouth,
        v(x - 0.35, y - 0.35, h + 5.2),
        v(x + 0.15, y - 0.3, h + 3.6),
        v(x + 0.45, y + 0.1, h + 2.2),
        v(x + 0.4, y + 0.3, h + 0.9),
    ];
    ops.extend(fish_ops(cfg, &body, 1.12, v(1.0, -0.15, 0.0), true));
    let mut rng = Rng::new(8);
    for (ring, (rad, l, m, lean)) in [(0.95, 2.1, 7, 0.45), (1.45, 1.6, 10, 0.75)].into_iter().enumerate() {
        for i in 0..m {
            let g = 2.0 * PI * (i as f64 + 0.5 * ring as f64 + rng.uniform(-0.2, 0.2)) / m as f64;
            let o = v(g.cos(), g.sin(), 0.0);
            let q = v(x + 0.4, y + 0.2, h + 0.75) + o * rad;
            let ll = l * rng.uniform(0.8, 1.25);
            let tip = q + v(0.0, 0.0, ll) + o * lean * 0.8;
            ops.push(add(lcord(&[q, (q + tip) / 2.0 - o * 0.1, tip], &[0.55, 0.42, cfg.pick(0.32, 0.5)]), 0.25));
            if i % 2 == 0 {
                ops.push(add(Sphere(tip, cfg.pick(0.42, 0.56)), 0.12));
            }
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1880;
    let d = DIAM;
    let (rr, h, r_top) = base_dims(d);
    let mut f = Field::new(v(-rr - 0.2, -rr - 0.2, h - 0.8), v(rr + 0.2, rr + 0.2, h + 24.5), cfg.vox(0.083));
    f.apply_ops(&rocks(h));
    let noise = Noise3::new(1.3, seed + 9);
    f.map(|p, dist| {
        let edge = p[0].hypot(p[1]) - (r_top - 0.95) + 0.35 * noise.at(v(p[0], p[1], p[2] * 1.6));
        dist.max(edge)
    });
    sea(cfg, &mut f, h, seed);
    f.apply_ops(&shore_life(cfg, &f, h));
    f.apply_ops(&creel_ops(cfg, h));
    f.apply_ops(&gull_ops(cfg, h));
    let mut g = f.like();
    let (mass, det) = head_ops(cfg, h);
    g.apply_ops(&{
        let mut all: Vec<Op> = flesh_ops(cfg, h);
        all.extend(mass);
        all
    });
    coat(cfg, &mut g, h);
    let mut ops = {
        let mut all: Vec<Op> = hair_ops(cfg, h);
        all.extend(det);
        all
    };
    for (s, yaw, pitch) in [(-1.0, -8.0, 0.0), (1.0, 12.0, 30.0)] {
        ops.extend(foot_ops(cfg, lift(ANKLE[s], h), yaw, pitch));
    }
    g.apply_ops(&ops);
    let mut b = f.like();
    b.apply_ops(&breeches_ops(cfg, h));
    let nz = Noise3::new(0.22, seed + 5);
    b.ripple(0.3, |p| 0.035 * nz.at(p)); // wool
    g.merge(&b);
    g.apply_ops(&{
        let mut all: Vec<Op> = rod_ops(cfg, h);
        all.extend(fist_ops(cfg, h, -1.0));
        all.extend(fist_ops(cfg, h, 1.0));
        all
    });
    f.merge(&g);
    // thicker all over; on resin so that the tips of the locks (0.54 mm) are not right at the limit of the wall check
    let grow = cfg.pick(0.03, 0.09);
    f.map(|_, dist| dist - grow);
    f.map(|p, dist| dist.max(h - 0.6 - p[2]));
    // the water ends at the bevel; what overhangs it higher up may reach the edge of the base
    f.map(|p, dist| {
        let r = p[0].hypot(p[1]);
        dist.max(r - (if p[2] < h + 2.6 { r_top - 0.2 } else { rr - 0.15 }))
    });
    f.fill_voids();
    let top = HEAD[2] + 1.8;
    let mut m = f.to_solid()?;
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008);
    }
    let base = textured_base(d, Style::Rocky, seed, cfg)?;
    let out = no_specks(&base.union(&m), 200)?;
    let parts = common::largest(out);
    figure(parts, &[("top", top)])
}
