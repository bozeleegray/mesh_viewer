//! Tsuchigumo, Large, 50 mm base: the giant earth-spider yokai of Japanese legend that lairs in mountain
//! caves. It has a tiger-striped spider's body and long legs, and the face of an oni. When Minamoto no Raiko
//! cut it open, the skulls of the people it had eaten poured out of its belly. Here it rears its front legs
//! over the last one who came for it, skulls already rolling out of the cut in its side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::monster::loft::{lock, Loft};
use crate::kits::monster::num::{arange, sorted};
use crate::kits::monster::tsuchigumo::{cord, Furred};
use crate::kits::monster::mushhushshu;
use crate::kits::parts;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const ABDOMEN: &[[f64; 6]] = &[
    [0.0, 1.6, 11.2, 1.7, 1.5, 1.5],
    [0.0, 3.4, 12.0, 4.0, 3.6, 3.2],
    [0.0, 6.6, 13.2, 6.0, 5.6, 5.0],
    [0.0, 10.6, 14.2, 6.9, 6.6, 6.0],
    [0.0, 14.6, 14.4, 6.0, 5.7, 5.6],
    [0.0, 17.6, 13.9, 3.9, 3.6, 3.9],
    [0.0, 19.4, 13.3, 1.8, 1.6, 1.9],
];
const HEAD: V3 = v(0.0, -9.0, 12.6);
const LEGS: &[[f64; 5]] = &[
    [1.0, -4.6, 18.6, -11.4, 16.5],
    [1.0, -2.4, 22.0, -2.6, 17.5],
    [1.0, -0.4, 20.6, 7.4, 16.8],
    [-1.0, -4.6, -19.6, -9.6, 16.8],
    [-1.0, -2.4, -22.2, 1.0, 17.5],
    [-1.0, -0.4, -18.4, 11.6, 17.4],
];
const RAISED: &[V3] = &[
    v(2.4, -6.2, 10.2),
    v(4.2, -6.6, 12.0),
    v(6.4, -7.2, 15.4),
    v(8.0, -8.0, 18.6),
    v(9.3, -9.2, 20.4),
    v(10.6, -12.4, 20.9),
    v(11.2, -15.4, 19.4),
    v(11.2, -17.6, 16.8),
    v(10.6, -18.8, 13.6),
];
const SKULLS: &[[f64; 6]] = &[
    [6.0, 9.2, 13.0, 75.0, 10.0, 15.0],
    [6.3, 11.8, 12.0, 100.0, -15.0, -20.0],
    [6.6, 10.4, 10.4, 60.0, 25.0, 10.0],
    [7.7, 12.4, 9.8, 120.0, 20.0, 30.0],
    [8.0, 11.0, 8.3, 80.0, -20.0, 40.0],
    [8.9, 12.9, 7.4, 60.0, 15.0, -30.0],
    [9.2, 11.4, 6.1, 95.0, 10.0, 5.0],
    [9.4, 13.8, 5.2, 130.0, -20.0, 20.0],
    [10.6, 12.2, 4.3, 70.0, 10.0, -15.0],
    [8.4, 12.0, 3.6, 40.0, 0.0, 0.0],
    [9.2, 15.2, 3.2, 150.0, 10.0, 10.0],
    [11.8, 13.9, 2.9, 95.0, -5.0, 20.0],
    [12.4, 11.6, 1.6, 60.0, 0.0, -10.0],
    [8.0, 14.0, 1.6, 0.0, 0.0, 0.0],
    [7.2, 16.4, 1.4, 160.0, 5.0, 15.0],
    [10.0, 17.6, 1.4, 140.0, -10.0, 0.0],
    [12.6, 16.2, 1.4, 110.0, 10.0, 25.0],
    [14.6, 14.0, 1.3, 80.0, 0.0, -20.0],
    [10.6, 14.6, 1.5, 0.0, 0.0, 0.0],
    [10.4, 11.6, 1.6, 30.0, 0.0, 0.0],
    [14.6, 16.6, 1.3, 95.0, 0.0, 12.0],
    [8.6, 20.4, 1.2, 170.0, -20.0, 30.0],
];

fn leg_tiers(s: f64, _th: f64) -> (f64, f64) {
    (s / 2.3, 0.36)
}

fn body_tiers(s: f64, _th: f64) -> (f64, f64) {
    (s / 1.7, 0.05)
}

/// Stripes that run to points down the sides and lean back.
fn abdomen_tiers(s: f64, th: f64) -> (f64, f64) {
    let a = th.abs();
    let p = s / 2.55 - 0.16 * a.powf(1.5);
    (p, 0.5 * (1.0 - a / (2.0 + 0.4 * (p.floor() * 2.2).sin())).clamp(0.0, 1.0).powf(0.6))
}

/// Row of a `Loft`.
fn sect(p: V3, w: f64, u: f64, d: f64) -> [f64; 6] {
    [p[0], p[1], p[2], w, u, d]
}

/// One leg through nine joints (hip, coxa, femur, before the knee, knee, tibia x2, ankle, tip).
fn leg_ops(cfg: &Cfg, pts: &[V3], h: f64, spines: bool) -> Vec<Op> {
    let pts = pts.iter().map(|&q| q + v(0.0, 0.0, h)).collect::<Vec<_>>();
    let r = vec![1.75, 1.45, 1.55, 1.2, 1.38, 1.2, 1.0, 0.78, 0.55];
    let chord = pts[pts.len() - 1] - pts[0];
    let dorsal = v(0.0, 0.0, 1.0).cross(v(chord[0], chord[1], 0.0)).unit();
    let leg = Furred::new(
        cfg,
        &pts.iter().zip(r).map(|(p, a)| [p[0], p[1], p[2], a, a, a]).collect::<Vec<_>>(),
        dorsal,
        cfg.pick(6.0, 5.0),
        0.32,
        leg_tiers,
    );
    let (c, tg, uu, rr) = (leg.form.c.clone(), leg.form.t.clone(), leg.form.u.clone(), leg.form.r.clone());
    let mut ops = vec![add(leg, 0.5)];
    let n = c.len();
    let rs = cfg.pick(0.3, 0.52);
    if spines {
        for (u, a) in [(0.4, 20.0), (0.52, -25.0), (0.6, 25.0), (0.68, -25.0), (0.76, 25.0), (0.3, -20.0)] {
            let i = (u * n as f64) as usize;
            for side in [-1.0, 1.0] {
                // spines on the outer (upper) face, leaning to the tip
                let up = tg[i].cross(uu[i]);
                let up = if up[2] > 0.0 || up[2].abs() < 0.2 { up } else { -up };
                let d = (up * f64::to_radians(a).cos() + uu[i] * side * 0.75).unit();
                let q = c[i] + d * rr[i][0] * 0.8;
                ops.push(add(Cone(q, q + d * 1.0 + tg[i] * 0.9, 0.42, rs), 0.08));
            }
        }
    }
    let (tip, t) = (c[c.len() - 1], tg[tg.len() - 1]);
    for side in [-1.0, 1.0] {
        // paired claws
        let d = (t + dorsal * side * 0.55).unit();
        ops.push(add(cord(cfg, &[tip - t * 0.3, tip + d * 0.8, tip + d * 1.4 - v(0.0, 0.0, 0.35)], &[0.5, 0.42, rs]), 0.08));
    }
    ops
}

fn standing([side, hy, fx, fy, zk]: [f64; 5]) -> Vec<V3> {
    let h = v(side * 2.6, hy, 9.4);
    let d = v(fx, fy, 0.0) - v(h[0], h[1], 0.0);
    let rows = [
        [0.0, 9.4],
        [0.12, 10.6],
        [0.27, zk - 2.6],
        [0.38, zk - 0.3],
        [0.47, zk],
        [0.62, zk * 0.68],
        [0.77, zk * 0.36],
        [0.9, 2.6],
        [0.985, 0.75],
    ];
    rows.into_iter().map(|[u, z]| v(h[0] + d[0] * u, h[1] + d[1] * u, z)).collect::<Vec<_>>()
}

/// Oni's head facing local -Y. Returns (flesh ops, mane ops, detail ops).
fn head_ops(cfg: &Cfg, cc: V3, rm: M3) -> [Vec<Op>; 3] {
    let p = |x: f64, y: f64, z: f64| {
        let q = v(x, y, z);
        cc + rm * q
    };
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(p(q[0], q[1], q[2]), rad, rr.map_or(rm, |rr| rm * rr));
    let mut b = vec![
        add(e(v(0.0, 0.2, 0.5), v(3.6, 3.4, 3.4), None), 0.0),
        add(e(v(0.0, -2.0, -0.9), v(2.5, 1.7, 1.0), None), 0.6),
        add(e(v(0.0, -1.5, -4.3), v(2.3, 2.3, 0.95), Some(rot(14.0, 0.0, 0.0))), 0.4),
    ];
    for s in [-1.0, 1.0] {
        b.push(add(e(v(s * 2.5, -1.7, -0.5), v(1.15, 1.1, 0.8), None), 0.45));
        b.push(add(e(v(s * 2.45, -0.1, -2.6), v(0.85, 1.5, 2.0), None), 0.5));
    }
    b.push(sub(e(v(0.0, -2.6, -2.65), v(2.0, 2.7, 1.15), Some(rot(6.0, 0.0, 0.0))), 0.25)); // roaring mouth
    for s in [-1.0, 1.0] {
        b.push(sub(Sphere(p(s * 1.5, -3.5, 0.8), 1.12), 0.15));
        b.push(add(Sphere(p(s * 1.5, -2.9, 0.75), 0.95), 0.0));
        b.push(add(
            cord(
                cfg,
                &[p(s * 0.35, -3.7, 1.25), p(s * 1.3, -3.55, 2.05), p(s * 2.5, -2.75, 2.85), p(s * 3.3, -1.5, 3.5)],
                &[0.62, 0.66, 0.58, 0.38],
            ),
            0.22,
        ));
        b.push(add(cord(cfg, &[p(s * 0.7, -3.4, -0.2), p(s * 1.5, -3.4, -0.45), p(s * 2.5, -2.7, 0.05)], &[0.3, 0.34, 0.3]), 0.15)); // lower lid
        b.push(add(cord(cfg, &[p(s * 0.9, -3.6, -0.75), p(s * 1.9, -3.2, -1.3), p(s * 2.5, -2.3, -2.6)], &[0.42, 0.45, 0.35]), 0.2)); // snarl fold
        b.push(add(e(v(s * 0.85, -3.95, -0.6), v(0.6, 0.62, 0.5), None), 0.2));
        b.push(add(cord(cfg, &[p(s * 0.2, -3.2, 2.25), p(s * 0.9, -2.85, 2.95), p(s * 1.7, -2.0, 3.5)], &[0.28, 0.32, 0.28]), 0.18));
        // forehead furrow
    }
    b.push(add(e(v(0.0, -3.8, -0.25), v(0.75, 1.0, 0.85), None), 0.25));
    for z in [0.62, 1.15] {
        b.push(add(e(v(0.0, -3.85, z), v(0.75, 0.42, 0.22), None), 0.1)); // knotted root of the nose
    }
    for s in [-1.0, 1.0] {
        b.push(sub(Sphere(p(s * 0.6, -4.5, -0.85), 0.3), 0.08));
        b.push(sub(Sphere(p(s * 1.42, -3.95, 0.72), 0.36), 0.04)); // pupils
    }
    let mut d = Vec::new();
    for s in [-1.0, 1.0] {
        // horns, ears, tusks, spider's fangs, small eyes
        let hp = vec![p(s * 1.9, -1.3, 3.2), p(s * 2.9, -1.4, 4.9), p(s * 3.5, -1.0, 6.7), p(s * 3.2, -0.9, 8.3), p(s * 2.5, -1.2, 9.5)];
        let hr = vec![1.05, 0.88, 0.68, 0.5, cfg.r_feature(0.3)];
        let horn = cord(cfg, &hp, &hr);
        d.push(add(horn.clone(), 0.25));
        for u in [0.12, 0.22, 0.32, 0.42, 0.52] {
            let (c, t, _, _, r) = horn.at_t(u);
            d.push(add(Ring(c, t.unit(), r[0] * 0.92, cfg.pick(0.22, 0.3)), 0.08));
        }
        let ear = Loft::new(
            &[
                sect(p(s * 3.2, -0.2, 0.2), 0.45, 0.9, 0.9),
                sect(p(s * 4.4, 0.3, 0.9), 0.42, 0.95, 0.8),
                sect(p(s * 5.9, 1.0, 2.1), cfg.r_feature(0.34), cfg.r_feature(0.36), cfg.r_feature(0.36)),
            ],
            Some(v(0.0, 0.0, 1.0)),
            14,
        )
        .blade(0.0);
        d.push(add(ear, 0.2));
        d.push(add(
            cord(cfg, &[p(s * 1.55, -3.0, -3.85), p(s * 1.8, -3.75, -2.9), p(s * 1.85, -3.75, -1.7)], &[0.58, 0.48, cfg.r_feature(0.24)]),
            0.08,
        ));
        d.push(add(
            cord(cfg, &[p(s * 1.05, -3.2, -1.3), p(s * 1.1, -3.6, -2.0), p(s * 1.05, -3.6, -2.75)], &[0.46, 0.4, cfg.r_feature(0.24)]),
            0.06,
        ));
        let fang = cord(
            cfg,
            &[p(s * 2.7, -0.9, -3.4), p(s * 3.7, -2.7, -3.6), p(s * 3.3, -4.5, -4.6), p(s * 2.1, -5.3, -5.7)],
            &[1.05, 0.95, 0.68, cfg.r_feature(0.3)],
        );
        d.push(add(fang, 0.3));
        for (x, y, z, r) in [(0.42, -2.55, 3.3, 0.38), (1.0, -1.85, 3.85, 0.34), (0.38, -1.75, 4.0, 0.32)] {
            d.push(add(Sphere(p(s * x, y, z), cfg.pick(r, r + 0.08)), 0.02));
        }
    }
    for x in [-0.55, 0.0, 0.55] {
        d.push(add(Cone(p(x, -3.4, -1.35), p(x, -3.6, -1.95), cfg.pick(0.3, 0.52), cfg.r_feature(0.24)), 0.04));
    }
    for x in [-1.0, -0.36, 0.36, 1.0] {
        d.push(add(
            Cone(p(x, -3.55 + 0.25 * x * x, -3.75), p(x, -3.75 + 0.25 * x * x, -3.05), cfg.pick(0.32, 0.52), cfg.r_feature(0.24)),
            0.04,
        ));
    }
    let k = cfg.pick(1.0, 1.65); // thickness of the tongue
    let tongue = [
        [0.0, 0.2, -3.4, 0.9, 0.4, 0.5],
        [0.05, -2.2, -3.3, 0.85, 0.38, 0.45],
        [0.2, -4.2, -3.7, 0.78, 0.36, 0.4],
        [0.4, -5.0, -4.9, 0.62, 0.34, 0.36],
        [0.4, -5.0, -6.1, cfg.pick(0.4, 0.55), 0.32, 0.32],
    ];
    d.push(add(
        Loft::new(
            &tongue.into_iter().map(|[x, y, z, w, u, vv]| sect(p(x, y, z), w, u * k, vv * k)).collect::<Vec<_>>(),
            Some(v(0.0, -0.6, 1.0)),
            14,
        ),
        0.12,
    ));
    let mut m = Vec::new();
    let mut rng = Rng::new(4);
    for (ring, (y, rad, l, n)) in [(-0.9, 3.45, 3.8, 15), (0.7, 3.6, 4.8, 17), (2.2, 2.9, 5.2, 13)].into_iter().enumerate() {
        for i in 0..n {
            // mane: rings of locks from the cheeks over the crown, swept back
            let a = (-48.0 + 276.0 * (i as f64 + 0.5 * (ring % 2) as f64) / (n as f64 - 0.5)).to_radians();
            let o = v(a.cos(), 0.0, a.sin());
            let q = cc + rm * (o * rad * 0.93 + v(0.0, y, 0.4));
            let side = rm * o.cross(v(0.0, 1.0, 0.0));
            m.push(add(
                lock(
                    cfg,
                    q,
                    rm * (o * 0.85 + v(0.0, 0.55, 0.0)),
                    l * rng.uniform(0.85, 1.15),
                    0.62,
                    side,
                    rm * (o * 0.15 + v(0.0, 1.0, -0.35)),
                    0.36,
                    11,
                    rng.uniform(-0.14, 0.14),
                ),
                0.12,
            ));
        }
    }
    for (i, x) in [-1.7, -0.9, 0.0, 0.9, 1.7].into_iter().enumerate() {
        // beard
        m.push(add(
            lock(
                cfg,
                p(x, -2.7 + 0.35 * x.abs(), -4.75),
                rm * v(x * 0.2, -0.5, -1.0),
                2.9 - 0.5 * x.abs(),
                0.5,
                rm * v(1.0, 0.0, 0.0),
                rm * v(0.0, 0.5, -1.0),
                0.34,
                11,
                0.12 * f64::powf(-1.0, i as f64),
            ),
            0.12,
        ));
    }
    [b, m, d]
}

fn skulls(cfg: &Cfg, h: f64) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(v(8.4, 14.9, h + 0.2), v(2.6, 2.7, 1.9), M3::ID), 0.0)]; // core of the heap, so that no pocket is sealed under it
    for [x, y, z, yaw, pit, rol] in SKULLS.iter().copied() {
        ops.extend(parts::small_skull(cfg, v(x, y, h + z), yaw, pit, rol, cfg.pick(0.7, 0.78), false, None));
    }
    ops
}

fn beast(cfg: &Cfg, h: f64) -> Result<Manifold> {
    let mut f = Field::new(v(-24.4, -24.0, h - 0.9), v(24.4, 24.0, h + 24.8), cfg.vox(cfg.pick(0.125, 0.128)));
    let zv = |p0: V3| p0 + v(0.0, 0.0, h);
    let ops = vec![
        add(
            Furred::new(
                cfg,
                &ABDOMEN.iter().copied().map(|[x, y, z, a, b, c]| [x, y, z + h, a, b, c]).collect::<Vec<_>>(),
                v(0.0, 0.0, 1.0),
                cfg.pick(24.0, 16.0),
                cfg.pick(0.46, 0.4),
                abdomen_tiers,
            ),
            0.0,
        ),
        add(
            Furred::new(
                cfg,
                &[
                    (-8.5, 11.6, 2.8, 2.3, 2.6),
                    (-5.6, 10.8, 4.0, 2.7, 3.0),
                    (-2.4, 10.4, 4.1, 2.7, 2.9),
                    (0.4, 10.4, 2.9, 2.1, 2.3),
                    (2.2, 11.2, 1.5, 1.3, 1.3),
                ]
                .into_iter()
                .map(|(y, z, a, b, c)| [0.0, y, z + h, a, b, c])
                .collect::<Vec<_>>(),
                v(0.0, 0.0, 1.0),
                cfg.pick(16.0, 11.0),
                0.36,
                body_tiers,
            ),
            0.5,
        ),
    ];
    f.apply_ops(&ops);
    let mut legs = Vec::new();
    for lg in LEGS.iter().copied() {
        legs.extend(leg_ops(cfg, &standing(lg), h, true));
    }
    for s in [-1.0, 1.0] {
        // the right one higher and wider
        let n = RAISED.len();
        let wide = |i: usize| if s < 0.0 { v(-1.6, 1.6, 2.6) * (i as f64 / (n as f64 - 1.0)) } else { V3::default() };
        let pts = (0..n).map(|i| v(RAISED[i][0] * s, RAISED[i][1], RAISED[i][2]) + wide(i)).collect::<Vec<_>>();
        legs.extend(leg_ops(cfg, &pts, h, true));
    }
    // spinnerets
    for (x, z) in [(-0.75, 12.9), (0.75, 12.9), (0.0, 13.9)] {
        legs.push(add(Cone(v(x, 19.2, h + z), v(x * 1.3, 21.0, h + z + 0.2), 0.75, 0.48), 0.2));
    }
    f.apply_ops(&legs);
    // the cut: a deep slot down the left side with curled lips
    let cut = vec![v(5.4, 7.6, 16.4), v(6.9, 9.0, 14.2), v(7.0, 10.6, 12.0), v(6.2, 12.2, 9.9), v(4.6, 13.4, 8.6)];
    f.apply_ops(&[sub(cord(cfg, &cut.iter().copied().map(zv).collect::<Vec<_>>(), &[0.35, 1.5, 1.9, 1.6, 0.4]), 0.25)]);
    let skin = mushhushshu::Swept::new(
        &ABDOMEN.iter().copied().map(|[x, y, z, a, b, c]| [x, y, z + h, a, b, c]).collect::<Vec<_>>(),
        Some(v(0.0, 0.0, 1.0)),
    );
    let on_skin = |p0: V3| {
        let o = v(0.0, p0[1], 14.0 + h);
        let d = (zv(p0) - o).unit();
        let ts = linspace(2.0, 9.0, 141).collect::<Vec<_>>();
        ts.iter().map(|&t| o + d * t).min_by(|a, b| skin.coords(*a).0.abs().total_cmp(&skin.coords(*b).0.abs())).unwrap()
    };
    let mut lips = Vec::new();
    for sgn in [-1.0, 1.0] {
        let w = [0.1, 1.5, 1.9, 1.6, 0.1].map(|a| v(0.0, 0.83, 0.55) * (a * sgn));
        lips.push(add(
            cord(cfg, &cut.iter().copied().zip(w).map(|(p0, o)| on_skin(p0 + o)).collect::<Vec<_>>(), &[0.4, 0.55, 0.62, 0.55, 0.4]),
            0.25,
        ));
    }
    lips.extend(skulls(cfg, h));
    f.apply_ops(&lips);
    let (cc, r) = (zv(HEAD), rot(-6.0, 0.0, 7.0));
    let [flesh, mut mane, det] = head_ops(cfg, cc, r);
    let mut front = mane.split_off(mane.len() - 5); // the beard
    front.extend(det);
    f.apply_ops(&mane);
    f.apply_ops(&flesh);
    f.apply_ops(&front);
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - 24.0));
    f.fill_voids();
    let m = f.to_solid()?;
    // skulls at the edge of the heap touch only the floor: keep them, drop loose crumbs
    let mut parts = m.decompose().into_iter().filter(|q| q.volume() > 2.0);
    let first = parts.next().ok_or("no beast")?;
    Ok(parts.fold(first, |a, b| a.union(&b)))
}

/// A torn orb web lying over the floor, as raised threads.
fn web_ops(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let r = cfg.pick(0.32, 0.56);
    let (c, n) = ([-1.0, 1.0], 17);
    let ang = sorted(&(0..n).map(|i| 2.0 * PI * (i as f64 + rng.uniform(-0.25, 0.25)) / n as f64).collect::<Vec<_>>());
    let pt = |a: f64, q: f64| v(c[0] + q * a.cos(), c[1] + q * a.sin(), h + 0.36);
    let mut ops = ang.iter().copied().map(|a| add(Cone(pt(a, 2.0), pt(a, 24.5), r, r), 0.0)).collect::<Vec<_>>();
    for q in arange(5.0, 23.0, cfg.pick(2.6, 3.6)) {
        for i in 0..n {
            if rng.unit() < 0.13 {
                continue;
            }
            let (a, b) = (ang[i], ang[(i + 1) % n] + (if i == n - 1 { 2.0 * PI } else { 0.0 }));
            let mid = pt((a + b) / 2.0, q * ((b - a) / 2.0).cos() - 0.45);
            ops.push(add(Cone(pt(a, q), mid, r, r), 0.08));
            ops.push(add(Cone(mid, pt(b, q), r, r), 0.08));
        }
    }
    ops
}

/// Samurai's helmet: ribbed bowl, lamed neck guard, turned-back wings, peak and stag-beetle crest.
fn kabuto(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| {
        let q = v(x, y, z);
        c + m * q
    };
    let mut ops = Vec::new();
    for (rr, z) in [(2.75, 0.55), (3.1, 0.05), (3.45, -0.45)] {
        // neck guard, wide at the back
        for j in 0..15 {
            let a0 = (-55.0 + 290.0 * j as f64 / 15.0).to_radians();
            let a1 = (-55.0 + 290.0 * (j as f64 + 1.0) / 15.0).to_radians();
            ops.push(add(Cone(p(rr * a0.cos(), rr * a0.sin(), z), p(rr * a1.cos(), rr * a1.sin(), z), 0.36, 0.36), 0.04));
        }
    }
    ops.push(add(Ellipsoid(p(0.0, 0.0, 0.8), v(2.65, 2.85, 2.45), m), 0.05));
    for i in 0..12 {
        let a = PI * 2.0 * i as f64 / 12.0;
        let q = linspace(0.05, 1.35, 6)
            .map(|e| p(2.68 * a.cos() * e.cos(), 2.88 * a.sin() * e.cos(), 0.8 + 2.48 * e.sin()))
            .collect::<Vec<_>>();
        ops.push(add(cord(cfg, &q, &vec![cfg.pick(0.17, 0.3); 6]), 0.04));
    }
    ops.push(add(Ring(p(0.0, 0.0, 3.2), m.0[2].unit(), 0.5, 0.28), 0.05));
    ops.push(add(Ellipsoid(p(0.0, -2.9, 0.6), v(2.0, 1.0, cfg.pick(0.42, 0.62)), m * rot(18.0, 0.0, 0.0)), 0.1));
    ops.push(add(Sphere(p(0.0, -2.95, 1.5), 0.62), 0.05));
    let r = cfg.r_haft(0.4);
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p(s * 2.75, -1.9, 0.9), v(0.95, cfg.pick(0.42, 0.6), 0.8), m * rot(0.0, 0.0, -s * 25.0)), 0.1));
        ops.push(add(
            cord(cfg, &[p(s * 0.2, -2.9, 1.5), p(s * 1.3, -3.2, 2.5), p(s * 1.9, -3.2, 4.0), p(s * 1.5, -3.1, 5.6)], &[0.5, 0.52, 0.48, r]),
            0.05,
        ));
    }
    ops
}

/// Sword stuck point down at p, its grip along d; side: the direction the blade is broad in.
fn katana(cfg: &Cfg, p: V3, d: V3, side: V3) -> Vec<Op> {
    let M3([u, _, w]) = frame(d, side);
    let vv = w.cross(u);
    let m = M3([u, vv, w]);
    let pp = |x: f64, y: f64, z: f64| {
        let q = v(x, y, z);
        p + m * q
    };
    let t = cfg.pick(0.36, 0.56);
    let mut ops = vec![
        add(
            Loft::new(
                &[
                    sect(pp(0.0, -0.35, -1.0), t, 0.75, 0.75),
                    sect(pp(0.0, 0.0, 3.0), t, 0.75, 0.75),
                    sect(pp(0.0, -0.1, 6.6), t, 0.75, 0.75),
                ],
                Some(vv),
                14,
            )
            .blade(0.0),
            0.0,
        ),
        add(Ellipsoid(pp(0.0, 0.0, 6.7), v(1.35, 1.35, cfg.pick(0.44, 0.62)), m), 0.05),
        add(Cone(pp(0.0, 0.0, 6.7), pp(0.0, 0.25, 11.0), 0.6, 0.55), 0.05),
        add(Sphere(pp(0.0, 0.25, 11.0), 0.66), 0.05),
    ];
    for i in 0..6 {
        // crossed wrapping
        let z = 7.5 + 0.62 * i as f64;
        ops.push(add(
            Ring(pp(0.0, 0.05 * i as f64, z), (m * v(0.0, 0.55 * f64::powf(-1.0, i as f64), 1.0).unit()).unit(), 0.55, 0.2),
            0.03,
        ));
    }
    ops
}

/// A victim wrapped in silk, lying on his back, the face pressing through and one hand free.
fn cocoon(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (c, m) = (v(-8.2, -17.0, h + 1.35), rot(0.0, 0.0, -24.0));
    let p = |x: f64, y: f64, z: f64| {
        let q = v(x, y, z);
        c + m * q
    };
    let e = |q: V3, rad: V3| Ellipsoid(p(q[0], q[1], q[2]), rad, m);
    let body = Loft::new(
        &[
            sect(p(6.2, 0.0, 0.2), 0.75, 0.7, 0.9),
            sect(p(5.4, 0.0, 0.3), 0.95, 1.15, 1.3),
            sect(p(3.0, 0.0, 0.0), 1.25, 1.15, 1.3),
            sect(p(0.2, 0.0, 0.1), 1.65, 1.4, 1.5),
            sect(p(-2.2, 0.0, 0.2), 2.05, 1.65, 1.6),
            sect(p(-3.3, 0.0, 0.2), 1.4, 1.2, 1.4),
            sect(p(-4.6, 0.0, 0.45), 1.35, 1.35, 1.5),
            sect(p(-6.0, 0.0, 0.3), 0.8, 0.8, 1.0),
        ],
        Some(v(0.0, 0.0, 1.0)),
        14,
    );
    let mut ops = vec![add(body.clone(), 0.0)];
    let r = cfg.pick(0.22, 0.32);
    for (u, tilt) in [
        (0.06, 20.0),
        (0.13, -25.0),
        (0.2, 25.0),
        (0.27, -20.0),
        (0.34, 25.0),
        (0.42, -25.0),
        (0.5, 20.0),
        (0.57, -20.0),
        (0.64, 25.0),
        (0.97, 0.0),
    ] {
        let rr = body.at_t(u).4;
        let mut q = Vec::new();
        for a in linspace(-115.0, 115.0, 13) {
            let sl = f64::to_radians(tilt).tan() * a.to_radians().sin() * rr[0];
            let (c2, _, u2, s2, r2) = body.at_t((u + sl / 12.5).clamp(0.0, 1.0));
            q.push(c2 + s2 * a.to_radians().sin() * r2[0] + u2 * a.to_radians().cos() * (if a.abs() < 90.0 { r2[1] } else { r2[2] }));
        }
        ops.push(add(cord(cfg, &q, &vec![r; 13]), 0.06));
    }
    let f0 = v(-4.7, 0.0, 1.45); // face: brow, nose, cheeks, open mouth, eye hollows
    ops.push(add(e(f0 + v(0.0, 0.0, 0.1), v(1.25, 1.0, 0.6)), 0.25));
    ops.push(add(e(f0 + v(-0.05, 0.0, 0.6), v(0.5, 0.28, 0.42)), 0.1));
    ops.push(add(e(f0 + v(-0.6, 0.0, 0.55), v(0.24, 0.85, 0.28)), 0.12));
    for s in [-1.0, 1.0] {
        ops.push(sub(Sphere(c + m * (f0 + v(-0.2, s * 0.48, 0.82)), 0.36), 0.08));
    }
    ops.push(sub(Ellipsoid(c + m * (f0 + v(0.78, 0.0, 0.7)), v(0.34, 0.4, 0.5), m), 0.08));
    let w = vec![p(-1.4, -1.6, 0.6), p(-1.0, -2.3, 1.8), p(-1.1, -2.4, 3.3)]; // forearm and clawing hand
    ops.push(add(cord(cfg, &w, &[0.62, 0.55, 0.48]), 0.15));
    ops.push(add(e(v(-1.1, -2.4, 3.8), v(0.62, 0.36, 0.62)), 0.15));
    for dx in [-0.75, -0.25, 0.25, 0.75] {
        let a = p(-1.1 + dx * 0.65, -2.4, 4.1);
        ops.push(add(
            cord(
                cfg,
                &[a, a + m * v(dx * 0.45, 0.0, 0.8), a + m * v(dx * 0.6, 0.45, 1.3)],
                &[cfg.r_feature(0.3), cfg.r_feature(0.3), cfg.r_feature(0.28)],
            ),
            0.03,
        ));
    }
    ops
}

fn ground(cfg: &Cfg, h: f64, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let ops = web_ops(cfg, h, &mut rng);
    let rock = Arc::new(Noise3::new(1.3, seed + 3));
    let st = vec![
        [-12.4, 17.6, 2.2, 11.5],
        [-9.2, 19.6, 1.5, 6.2],
        [-15.6, 15.4, 1.3, 5.0],
        [-4.6, 20.9, 1.1, 3.0],
        [1.6, 21.8, 1.5, 1.9],
        [17.0, 11.0, 1.3, 1.6],
        [-21.8, -5.0, 1.0, 1.9],
        [21.8, 2.6, 1.1, 1.8],
        [-17.6, -14.6, 1.2, 1.7],
        [15.6, -15.6, 1.5, 1.8],
    ];
    let mut f = Field::new(v(-24.4, -24.4, h - 0.9), v(24.4, 24.4, h + 15.0), cfg.vox(0.125));
    for [x, y, r, z] in st.iter().copied() {
        // stalagmites: stacked, dripped drums
        let n = 3usize.max((z / 1.3) as usize);
        let q = (0..n + 1)
            .map(|i| v(x + 0.12 * (i as f64 * 2.1).sin(), y + 0.12 * (i as f64 * 1.7).cos(), h - 0.5 + (z + 0.5) * i as f64 / n as f64))
            .collect::<Vec<_>>();
        let rr = (0..n + 1)
            .map(|i| 0.5f64.max(r * (1.0 - 0.78 * (i as f64 / n as f64).powf(0.8)) * (1.0 + 0.1 * f64::powf(-1.0, i as f64))))
            .collect::<Vec<_>>();
        let l = cord(cfg, &q, &rr);
        let rock = rock.clone();
        f.add(Displace(l, move |p: V3| 0.22 * rock.at(v(p[0], p[1], p[2] * 0.6)), 0.25), 0.4);
    }
    let r = cfg.r_haft(0.42);
    let top = v(-12.4, 17.6, h + 10.6);
    f.apply_ops(&ops);
    let mut ex = vec![add(cord(cfg, &[v(0.0, 20.6, h + 13.9), v(-6.2, 20.4, h + 10.6), top], &[0.6, r, 0.6]), 0.2)];
    for e in [[-20.4, 11.0], [-6.0, 22.6]] {
        ex.push(add(
            cord(cfg, &[top - v(0.0, 0.0, 1.2), (top + v(e[0], e[1], h)) / 2.0 - v(0.0, 0.0, 0.6), v(e[0], e[1], h + 0.1)], &[0.6, r, 0.7]),
            0.2,
        ));
    }
    ex.extend(cocoon(cfg, h));
    ex.extend(kabuto(cfg, v(5.2, -18.6, h + 1.0), rot(-6.0, 8.0, 14.0)));
    ex.extend(katana(cfg, v(12.4, -17.4, h + 0.2), v(0.22, 0.12, 1.0), v(0.5, 0.9, 0.0)));
    f.apply_ops(&ex);
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - 23.8));
    f.fill_voids();
    f.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1032;
    let d = DIAM;
    let (_, h, _) = base_dims(d);
    let base = textured_base(d, Style::Rocky, seed, cfg)?;
    // merge the flat runs of voxel facets, far below print resolution; the round base keeps its own facets
    let slim = |m: Manifold| if cfg.fdm || cfg.draft { m } else { m.simplify(0.01) };
    let solid = base.union(&slim(ground(cfg, h, seed)?)).union(&slim(beast(cfg, h)?));
    // crown of the head above the base top (horns and legs excluded)
    Ok(Built { pieces: vec![("", solid)], info: vec![("top", HEAD[2] + 3.9)] })
}
