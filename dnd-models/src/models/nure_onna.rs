//! Nure-onna, Medium, 25 mm base: the wet woman of Japanese folklore, a serpent with the head and arms of a woman who
//! haunts the shore, washing her long hair. She holds out a swaddled child to whoever comes by; the bundle turns to stone
//! in their arms, and while they are pinned under it she drinks their blood with her long tongue.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::edt::edt;
use crate::kits::limbs;
use crate::kits::loft;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord;
use crate::kits::parts::Boulder;
use crate::kits::parts::TwistSleeve;
use crate::kits::thin_arms;
use crate::kits::wetland::{Hide, Part};
use crate::mesh::no_specks;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const DIAM: f64 = 25.0;
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -3.0, 21.3), r: rot(12.0, 7.0, 10.0), s: 1.2 });
const BODY: [[f64; 4]; 18] = [
    [-0.5, -0.5, 14.6, 1.5],
    [-0.9, 0.2, 13.0, 1.75],
    [-1.3, 1.6, 11.0, 1.95],
    [0.2, 3.7, 9.2, 2.05],
    [3.6, 3.3, 7.7, 2.15],
    [5.6, -0.4, 6.7, 2.2],
    [3.4, -4.4, 5.9, 2.25],
    [-1.6, -5.6, 5.3, 2.25],
    [-6.2, -3.2, 4.5, 2.2],
    [-7.9, 1.6, 3.5, 2.1],
    [-5.0, 6.7, 2.6, 1.95],
    [0.6, 8.7, 2.0, 1.75],
    [5.9, 7.0, 1.6, 1.5],
    [9.1, 2.3, 1.35, 1.2],
    [9.3, -2.8, 1.3, 0.9],
    [7.4, -6.4, 1.8, 0.66],
    [6.0, -8.0, 3.3, 0.48],
    [6.6, -7.9, 4.7, 0.34],
];
const SH: Pair<V3> = Pair([v(-1.95, -1.35, 18.1), v(1.95, -1.5, 17.9)]);
const EL: Pair<V3> = Pair([v(-5.1, -1.6, 17.0), v(4.4, -2.7, 15.7)]);
const WR: Pair<V3> = Pair([v(-5.0, -4.0, 19.3), v(4.0, -5.7, 15.9)]);
const BUNDLE: V3 = v(3.4, -7.6, 17.0);
const WATER: f64 = 0.85; // river surface above the base top
const TRAIN: f64 = 118.0_f64.to_radians(); // bearing of the current
/// Which way her back faces: up on the coils, away from the viewer where she rears.
fn hint(p: V3) -> V3 {
    let w = if p[1] < 5.0 { smoothstep(9.0, 12.0, p[2]) } else { 0.0 };
    v(0.0, 0.0, 1.0) * (1.0 - w) + v(0.1, 1.0, 0.35) * w
}

fn serpent(cfg: &Cfg, w: &mut Field) -> Arc<Hide> {
    let rows = BODY.map(|[x, y, z, r]| [x, y, z, r, r, r * 0.95]);
    let body = Arc::new(Hide::new(cfg, &rows, hint, cfg.pick(18.0, 13.0), true));
    let n = body.body.c.len();
    let edges = linspace(0.0, n as f64, 15).map(|q| q as usize).collect::<Vec<_>>();
    w.apply_ops(&edges.windows(2).map(|e| add(Part(body.clone(), e[0], (e[1] + 1).min(n)), 0.0)).collect::<Vec<_>>());
    // ridge of low, swept-back keels down the back
    let (mut s, mut ops) = (5.2, vec![]);
    while body.body.r[body.index(s)][0] > 0.95 {
        let i = body.index(s);
        let r = body.body.r[i][0];
        let (p, o) = body.skin(i, 0.0, 0.0);
        let t = body.body.t[i];
        let h = cfg.pick(0.42, 0.34) * r.powf(0.6);
        let row = |q: V3, a: f64, b: f64, c: f64| [q[0], q[1], q[2], a, b, c];
        ops.push(add(
            Loft::new(
                &[
                    row(p - o * 0.3 - t * 0.1 * r, 0.3, 0.3, 0.3),
                    row(p + o * h * 0.5 + t * 0.3 * r, 0.33, h, 0.4),
                    row(p + o * h * 1.4 + t * 0.62 * r, cfg.pick(0.29, 0.5), 0.3, 0.3),
                ],
                Some(o),
                7,
            ),
            0.08,
        ));
        s += cfg.pick(0.62, 0.95) * r;
    }
    // scales too fine to print at the tip
    let tip = &BODY[BODY.len() - 4..];
    ops.push(add(
        cord(&tip.iter().map(|q| v(q[0], q[1], q[2])).collect::<Vec<_>>(), &tip.iter().map(|q| q[3] + 0.09).collect::<Vec<_>>()),
        0.1,
    ));
    w.apply_ops(&ops);
    body
}

fn robe_ops(cfg: &Cfg, body: &Arc<Hide>) -> Vec<Op> {
    let n1 = Noise3::new(0.8, 5);
    let wet = move |p: V3| {
        let th = (p[0] + 0.2).atan2(-(p[1] + 0.9));
        let g = interp(p[2], &[13.6, 15.0, 16.4, 17.6], &[0.13, 0.1, 0.05, 0.0]);
        g * (9.0 * th + 1.1 * (2.0 * th + 1.3 * p[2]).sin()).sin()
            + 0.05 * n1.at(v(p[0], p[1], p[2] * 0.6)) * f64::from(p[2] < 17.4)
    };
    let t = Loft::new(
        &vec![
            [-0.55, -0.4, 14.0, 1.75, 1.6, 1.6],
            [-0.4, -0.75, 15.0, 1.5, 1.25, 1.25],
            [-0.15, -1.15, 16.4, 1.85, 1.45, 1.4],
            [0.0, -1.5, 17.5, 2.1, 1.25, 1.35],
            [0.0, -1.75, 18.3, 1.75, 0.95, 0.95],
            [0.0, -1.95, 18.8, 0.95, 0.75, 0.75],
        ],
        Some(v(0.0, -1.0, 0.0)),
        18,
    );
    let mut ops = vec![add(Displace(t, wet, 0.2), 0.2)];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(-0.1 + s * 0.85, -2.2, 16.7), v(0.9, 0.75, 0.9), M3::ID), 0.5));
    }
    // skirt of the robe, plastered to the serpent, with a torn hem that the scales run out from under
    let k = body.index(3.6);
    let far = V3::splat(f64::INFINITY);
    let (lo, hi) = body.body.c[..k + 14].iter().fold((far, -far), |(lo, hi), &c| (lo.min(c), hi.max(c)));
    let n2 = Noise3::new(1.1, 77);
    let (hide, cfg_) = (body.clone(), *cfg);
    let skirt = move |p: V3| {
        let b = &hide.body;
        let j = b.coords(p).1;
        let d = p - b.c[j];
        let (a, u, q) = (d.dot(b.s[j]), d.dot(b.u[j]), d.dot(b.t[j]));
        let (th, rho) = (a.atan2(u), a.hypot(u));
        let s = b.len[j] + q;
        let w = (s / 4.0).clamp(0.0, 1.3);
        let rr = b.r[j][0] + cfg_.pick(0.3, 0.5) + 0.12 * w;
        let rr = rr + (0.05 + 0.2 * w) * (8.0 * th + 1.2 * (2.0 * th).sin() + 0.5 * s).sin() + 0.06 * n2.at(p);
        let hem = 3.5 + 0.55 * (2.0 * th + 0.7).sin() + 0.4 * (5.0 * th + 2.0).sin() + 0.22 * (11.0 * th).sin();
        0.75 * (rho - rr).max(s - hem).max(-0.4 - s)
    };
    ops.push(add(Func(skirt, lo - V3::splat(2.9), hi + V3::splat(2.9)), 0.08));
    // collars, her left over her right, and the cord sash
    let e = cfg.pick(0.0, 0.1);
    for (s, lift) in [(-1.0, 0.0), (1.0, 0.1)] {
        let q = [
            (v(s * 1.0, -1.35, 18.95), 0.3),
            (v(s * 1.12, -2.55, 18.2), 0.4),
            (v(s * 0.45, -3.02 - lift, 17.0), 0.42),
            (v(-s * 0.5, -2.62 - lift, 15.8), 0.42),
            (v(-s * 0.95, -2.0 - lift, 15.1), 0.4),
        ];
        ops.push(add(loft::band(cfg, &q, v(0.8, 0.0, 0.6 * s), 0.27 + e), 0.05));
    }
    let ring = |z: f64, a: f64, b: f64, r: f64| {
        cord(
            &linspace(0.0, 2.0 * PI, 15)
                .map(|g| v(-0.42 + a * g.sin(), -0.72 - b * g.cos(), z + 0.12 * g.cos()))
                .collect::<Vec<_>>(),
            &vec![r; 15],
        )
    };
    ops.push(add(ring(15.1, 1.52, 1.3, 0.3), 0.04));
    ops.push(add(ring(14.6, 1.6, 1.4, 0.3), 0.04));
    let k = v(-0.9, -2.15, 14.8);
    ops.push(add(Ellipsoid(k, v(0.52, 0.42, 0.48), M3::ID), 0.06));
    for q in [
        [v(0.2, -0.5, -0.9), v(0.0, -0.35, -2.1), v(0.25, -0.2, -3.3)],
        [v(-0.55, -0.3, -0.8), v(-0.7, -0.25, -1.8), v(-0.55, -0.05, -2.6)],
    ] {
        ops.push(add(loft::tube(cfg, &[k, k + q[0], k + q[1], k + q[2]], &[0.32, 0.34, 0.36, 0.4]), 0.06));
    }
    // neck, craned forward
    let neck = [v(0.0, -1.7, 18.2), v(0.0, -2.1, 19.2), HEAD.p(v(0.0, 0.35, -0.9))];
    ops.push(add(loft::tube(cfg, &neck, &[0.95, 0.76, 0.85]), 0.3));
    for s in [-1.0, 1.0] {
        ops.push(add(
            cord(&[v(s * 0.18, -2.62, 18.55), v(s * 0.5, -2.75, 19.2), HEAD.p(v(s * 0.85, 0.0, -1.0))], &[0.13, 0.17, 0.15]),
            0.12,
        ));
    }
    ops
}

/// Water running off a hem: a short neck and a hanging drop.
fn drip(cfg: &Cfg, q: V3, l: f64) -> loft::Loft {
    let r = cfg.pick(0.31, 0.5);
    loft::Loft::free(&[[0.4, 0.45], [-0.35 * l, r], [-l, 1.15 * r]].map(|[z, a]| (q + v(0.0, 0.0, z), a, a, a)), 8).cap(1.0)
}

/// Upper sleeve, a long soaked sleeve hanging from the forearm, and the wrist.
fn arm_ops(cfg: &Cfg, s: f64) -> Vec<Op> {
    let (sh, el, wr) = (SH[s], EL[s], WR[s]);
    let d = (wr - el).unit();
    let fold = Noise3::new(0.8, (90.0 + s) as u64);
    let mut ops = vec![
        add(TwistSleeve::new(sh, el, 0.98, 0.86, 0.13, 1.1, 1.0 + s), 0.4),
        add(Sphere(el, 0.85), 0.2),
        add(loft::tube(cfg, &[el, (el + wr) / 2.0, wr], &[0.7, 0.64, 0.47]), 0.1),
    ];
    let ends: [(V3, f64); 2];
    if s > 0.0 {
        // level forearm: the sleeve hangs from its length
        let ll = Loft::new(
            &[(0.0, 0.95), (0.8, 2.0), (1.6, 3.2), (2.2, 3.9)]
                .into_iter()
                .map(|(a, c)| {
                    let q0 = el + d * a;
                    [q0[0], q0[1], q0[2], 0.88, 0.85, c]
                })
                .collect::<Vec<_>>(),
            Some(v(0.0, 0.0, 1.0)),
            16,
        )
        .cap(0.25);
        let w = {
            let fold = fold.clone();
            move |p: V3| {
                0.14 * (5.4 * ((p[0] - el[0]) * d[0] + (p[1] - el[1]) * d[1]) + 0.4 * (p[2] - el[2]) + 1.2 * fold.at(p)).sin()
                    * smoothstep(el[2] + 0.2, el[2] - 1.0, p[2])
            }
        };
        let mouth = Loft::new(
            &[(1.75, 0.35, 1.3), (2.3, 0.46, 2.6), (3.2, 0.5, 2.9)]
                .into_iter()
                .map(|(a, b, c)| {
                    let q0 = el + d * a - v(0.0, 0.0, 0.1);
                    [q0[0], q0[1], q0[2], b, 0.4, c]
                })
                .collect::<Vec<_>>(),
            Some(v(0.0, 0.0, 1.0)),
            12,
        )
        .cap(0.3);
        ops.push(add(Displace(ll, w, 0.16), 0.12));
        ops.push(sub(mouth, 0.08));
        ops.push(add(loft::tube(cfg, &[el + d * 0.5, wr], &[0.62, 0.47]), 0.05));
        ends = [(el + d * 1.4 - v(0.0, 0.0, 2.9), 0.7), (el + d * 2.15 - v(0.0, 0.0, 3.8), 1.0)];
    } else {
        let ll = Loft::new(
            &vec![
                {
                    let q0 = el * 0.55 + wr * 0.45;
                    [q0[0], q0[1], q0[2], 0.85, 0.8, 0.85]
                },
                [el[0], el[1], el[2], 1.0, 0.95, 1.0],
                {
                    let q0 = el + v(-0.35, 0.25, -1.6);
                    [q0[0], q0[1], q0[2], 1.2, 0.9, 0.9]
                },
                {
                    let q0 = el + v(-0.45, 0.4, -3.2);
                    [q0[0], q0[1], q0[2], 1.45, 0.75, 0.75]
                },
                {
                    let q0 = el + v(-0.35, 0.5, -4.3);
                    [q0[0], q0[1], q0[2], 1.55, 0.65, 0.65]
                },
            ],
            Some(v(0.35, 1.0, 0.1)),
            18,
        )
        .cap(0.7);
        let w = {
            let fold = fold.clone();
            move |p: V3| {
                0.16 * (4.8 * (p[0] * 0.95 - p[1] * 0.3) + 0.3 * (p[2] - el[2]) + 1.1 * fold.at(v(p[0], p[1], p[2] * 0.5))).sin()
                    * smoothstep(el[2] + 0.4, el[2] - 1.0, p[2])
            }
        };
        ops.push(add(Displace(ll, w, 0.2), 0.15));
        ends = [(el + v(-1.35, 0.85, -4.4), 0.6), (el + v(0.6, 0.25, -4.4), 0.95)];
    }
    ops.extend(ends.iter().map(|&(q, l)| add(drip(cfg, q, l), 0.12)));
    ops
}

fn face_ops(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let l = *HEAD;
    let tt = |pts: &[V3], rs: &[f64], n: usize| {
        limbs::limb(
            &pts.iter().copied().map(|p| l.p(p)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * l.s).collect::<Vec<_>>(),
            n,
        )
    };
    let mut ops = vec![
        add(l.ball(v(0.0, 0.3, 0.45), v(1.42, 1.65, 1.5)), 0.0),
        add(l.ball(v(0.0, -0.4, -0.5), v(1.16, 1.17, 1.4)), 0.4),
        add(l.sphere(v(0.0, -1.0, -1.72), 0.36), 0.45),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell(v(s * 0.72, -0.98, -0.32), v(0.42, 0.33, 0.34), rot(0.0, s * 20.0, 0.0)), 0.45));
        ops.push(sub(l.ball(v(s * 1.0, -1.12, -0.92), v(0.16, 0.2, 0.36)), 0.5));
        ops.push(sub(l.ell(v(s * 0.57, -1.7, 0.1), v(0.46, 0.42, 0.3), rot(0.0, -s * 14.0, 0.0)), 0.12)); // cheek bone
    }
    ops.push(add(l.cone(v(0.0, -1.38, 0.35), v(0.0, -1.68, -0.38), 0.14, 0.17), 0.16));
    ops.push(add(l.ball(v(0.0, -1.56, -0.45), v(0.27, 0.2, 0.12)), 0.08));
    let (mut mass, mut ops) = (ops, vec![]); // the features below stay crisp: they are cut after the head is smoothed
    for s in [-1.0, 1.0] {
        // slanted lids
        // brow bone, shaved
        // and a court lady's brow smudged high above it
        mass.push(add(
            tt(&[v(s * 0.2, -1.4, 0.12), v(s * 0.5, -1.47, 0.36), v(s * 1.02, -1.12, 0.42)], &[0.07, 0.1, 0.07], 5),
            0.12,
        ));
        mass.push(add(
            tt(&[v(s * 0.24, -1.38, -0.05), v(s * 0.55, -1.42, -0.2), v(s * 0.95, -1.12, 0.1)], &[0.05, 0.07, 0.05], 5),
            0.12,
        ));
        mass.push(add(
            tt(&[v(s * 0.18, -1.36, 0.42), v(s * 0.55, -1.34, 0.52), v(s * 0.95, -1.06, 0.52)], &[0.08, 0.1, 0.08], 5),
            0.35,
        ));
        mass.push(add(l.ell(v(s * 0.46, -1.24, 0.98), v(0.25, 0.15, 0.13), rot(-18.0, -s * 14.0, s * 20.0)), 0.08));
        ops.push(add(l.ell(v(s * 0.57, -1.12, 0.1), v(0.42, 0.36, 0.27), rot(0.0, -s * 14.0, 0.0)), 0.02));
        ops.push(sub(l.ball(v(s * 0.53, -1.5, 0.1), v(cfg.pick(0.09, 0.12), 0.2, 0.22)), 0.02)); // wide eye, slit pupil
    }
    // the smile: open, cut back to the hinge of the jaw, lips drawn off the teeth
    mass.push(add(
        tt(
            &[v(-0.82, -1.0, -0.8), v(-0.45, -1.33, -1.0), v(0.0, -1.45, -1.08), v(0.45, -1.33, -1.0), v(0.82, -1.0, -0.8)],
            &[0.24, 0.32, 0.36, 0.32, 0.24],
            5,
        ),
        0.3,
    ));
    ops.push(sub(
        tt(
            &[v(-0.84, -1.24, -0.74), v(-0.46, -1.6, -1.02), v(0.0, -1.74, -1.12), v(0.46, -1.6, -1.02), v(0.84, -1.24, -0.74)],
            &[0.14, 0.21, 0.27, 0.21, 0.14].into_iter().map(|q| q + cfg.pick(0.0, 0.12)).collect::<Vec<_>>(),
            6,
        ),
        0.06,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(
            l.cone(v(s * 0.5, -1.42, -0.78), v(s * 0.5, -1.47, -1.06), cfg.pick(0.13, 0.17), cfg.pick(0.08, 0.13)),
            0.02,
        )); // fang
    }
    // the tongue: out, down, and round toward her right, forked
    let r = cfg.pick(0.27, 0.34);
    let pp = vec![
        l.p(v(0.0, -0.9, -1.15)),
        l.p(v(0.0, -1.75, -1.2)),
        l.p(v(-0.05, -2.6, -1.55)),
        l.p(v(-0.4, -3.1, -2.6)),
        l.p(v(-1.0, -3.0, -3.6)),
        l.p(v(-1.75, -3.3, -4.2)),
        l.p(v(-2.3, -4.0, -4.0)),
    ];
    ops.push(add(
        Loft::new(
            &pp.iter()
                .copied()
                .zip([0.9, 0.95, 1.05, 1.1, 1.1, 1.1, 1.15])
                .zip([1.5, 1.6, 1.6, 1.5, 1.4, 1.4, 1.2])
                .map(|((a, b), c)| (a, b, c))
                .map(|(p, a, b)| [p[0], p[1], p[2], r * a, r * b, r * b])
                .collect::<Vec<_>>(),
            Some(l.r * v(1.0, 0.0, -0.2)),
            26,
        ),
        0.03,
    ));
    for a in [(-2.45, -4.75, -3.35), (-3.1, -4.4, -3.9)] {
        ops.push(add(
            cord(
                &[pp[pp.len() - 1], (pp[pp.len() - 1] + l.p(v(a.0, a.1, a.2))) / 2.0, l.p(v(a.0, a.1, a.2))],
                &[r * 1.1, r * 1.05, cfg.pick(0.27, 0.36)],
            ),
            0.05,
        ));
    }
    (mass, ops)
}

/// Wet hair combed flat from a centre parting.
fn cap_ops(cfg: &Cfg) -> Vec<Op> {
    let l = *HEAD;
    let cfg = *cfg;
    let cap = move |p: V3| {
        let V3([x, y, z]) = l.inv(p);
        let d = (((x / 1.62).powi(2) + ((y - 0.42) / 1.86).powi(2) + ((z - 0.5) / 1.72).powi(2)).sqrt() - 1.0) * 1.62;
        let ang = x.abs().atan2(z - 0.2);
        let d = d - cfg.pick(0.055, 0.02) * (7.0 * (y + 0.5 * ang)).cos() * (ang * 1.5).clamp(0.0, 1.0)
            + cfg.pick(0.17, 0.2) * (-(x / 0.14).powi(2)).exp() * f64::from(z > 0.3);
        let face = ((x / 1.22).powi(2) + ((z + 0.36) / 1.98).powi(2)).sqrt() - 1.0;
        smax(d, -(face * 1.3).max(y + 0.35), 0.2) * 0.8 * l.s
    };
    vec![add(Func(cap, l.c - V3::splat(3.4), l.c + V3::splat(3.4)), 0.1)]
}

/// Field of true distances to the surface of w, on every second grid point.
fn distance(w: &Field) -> Field {
    let mut q = Field::new(w.lo, w.lo + V3(w.n.map(|n| (n - 1) as f64)) * w.h, 2.0 * w.h);
    let half = w.n.map(|n| n.div_ceil(2));
    let [hx, hy, hz] = half;
    let [_, ny, nz] = w.n;
    let open: Vec<bool> =
        (0..hx * hy * hz).map(|i| w.d[(2 * (i / (hy * hz)) * ny + 2 * (i / hz % hy)) * nz + 2 * (i % hz)] > 0.0).collect();
    let outside = edt(&open, half);
    let inside = edt(&open.iter().map(|o| !o).collect::<Vec<_>>(), half);
    let [_, qy, qz] = q.n;
    let h = q.h;
    for (at, d) in q.d.iter_mut().enumerate() {
        let (i, j, k) = (at / (qy * qz), at / qz % qy, at % qz);
        *d = if i < hx && j < hy && k < hz {
            let m = (i * hy + j) * hz + k;
            (outside[m] - inside[m]) as f32 * h as f32
        } else {
            9.0
        };
    }
    q
}

/// A wet strand that leaves p along d and runs for length L, clinging to the surface of the distance field f at the
/// height `off`. It stops 2 mm after it has lost it.
fn trace(f: &Field, p: V3, d: V3, l: f64, off: f64, drift: V3) -> Vec<V3> {
    let (stst, mut free) = (0.12, 0.0);
    let (mut p, mut d) = (p, d.unit());
    let mut pts = vec![p];
    for _ in 0..(l / stst) as usize {
        let at = |a: V3| f.sample(p + a) - f.sample(p - a) + 1e-06;
        let (g, h) = (v(at(v(0.2, 0.0, 0.0)), at(v(0.0, 0.2, 0.0)), at(v(0.0, 0.0, 0.2))).unit(), f.sample(p));
        d = d + (v(0.0, 0.0, -1.0) + drift) * 0.15;
        if h > off {
            d = d - g * 0.12 * (h - off).min(1.2);
        } else {
            d = d - g * 0.0_f64.min(d.dot(g));
            p = p + g * (off - h).min(0.15);
        }
        d = d.unit();
        p = p + d * stst;
        free = if h > off + 0.7 { free + stst } else { 0.0 };
        if p[2] < WATER + 0.1 || free > 2.0 {
            break;
        }
        pts.push(p);
    }
    pts
}

/// Long wet hair, traced over the finished body in clumps: each strand runs into the middle strand of its clump.
fn hair(cfg: &Cfg, w: &mut Field) {
    let l = *HEAD;
    let mut rng = Rng::new(12);
    let core = Loft::new(
        &vec![
            {
                let q0 = l.p(v(0.0, 0.9, 0.6));
                [q0[0], q0[1], q0[2], 1.7, 1.3, 1.3]
            },
            {
                let q0 = l.p(v(0.0, 1.25, -1.0));
                [q0[0], q0[1], q0[2], 1.75, 1.0, 1.2]
            },
            [-0.1, 0.25, 17.8, 1.7, 0.7, 1.2],
            [-0.35, 0.75, 15.8, 1.45, 0.55, 1.0],
            [-0.75, 1.3, 13.8, 1.1, 0.45, 0.9],
        ],
        Some(v(0.0, 1.0, 0.2)),
        16,
    );
    w.add(core, 0.2); // the mass under the strands
    let d = distance(w);
    let mut clumps: Vec<(f64, f64, f64, f64, V3, f64)> = Vec::new();
    for &layer in cfg.choose(&[0usize, 1][..], &[0][..]) {
        let n: usize = cfg.choose([9, 8], [7, 7])[layer];
        for b in linspace(-1.0, 1.0, n).map(|q| q * (1.0 - 0.12 * layer as f64)) {
            let a = b * 100.0_f64.to_radians();
            clumps.push((
                a,
                0.0 + 0.6 * layer as f64,
                (if layer == 0 { rng.uniform(15.0, 21.0) } else { rng.uniform(8.0, 13.0) }) * (1.0 - 0.3 * b.abs()),
                cfg.pick(0.16, 0.25) + 0.36 * layer as f64,
                v(0.05 * b + rng.uniform(-0.06, 0.06), 0.1, 0.0),
                100.0_f64.to_radians() / n as f64,
            ));
        }
    }
    for s in [-1.0, 1.0] {
        // before the ears, down over the breast
        clumps.push((s * 108.0_f64.to_radians(), 0.35, 9.5 - s, 0.4, v(-s * 0.02, -0.06, 0.0), 9.0_f64.to_radians()));
    }
    let mut ops: Vec<Op> = Vec::new();
    for (a, z, ln, off, dr, da) in clumps.iter().copied() {
        let mut p: Vec<Vec<V3>> = Vec::new();
        for k in cfg.choose(&[0.0_f64, -1.0, 1.0][..], &[0.0][..]).iter().copied() {
            let g = a + k * da * 0.75;
            let root = l.p(v(1.5 * g.sin(), 0.42 + 1.7 * g.cos(), z + 0.12 * k.abs()));
            p.push(trace(
                &d,
                root,
                l.r * v(0.35 * g.sin(), 0.35 * g.cos(), -1.0),
                ln * (if k == 0.0 { 1.0 } else { rng.uniform(0.72, 0.92) }),
                off + (if k == 0.0 { 0.12 } else { 0.0 }),
                dr,
            ));
        }
        for i in 0..p.len() {
            let mut q = p[i].clone();
            if q.len() < 25 {
                continue;
            }
            let u = linspace(0.0, 1.0, q.len()).collect::<Vec<_>>();
            if i != 0 {
                // drawn into the clump
                for (j, at) in q.iter_mut().enumerate() {
                    let m = p[0][j.min(p[0].len() - 1)];
                    let t = 0.75 * smoothstep(0.25, 1.0, u[j]);
                    *at = *at * (1.0 - t) + m * t;
                }
            }
            for _ in 0..12 {
                let old = q.clone();
                for j in 1..q.len() - 1 {
                    q[j] = old[j - 1] * 0.25 + old[j] * 0.5 + old[j + 1] * 0.25;
                }
            }
            if i == 0 {
                p[0] = q.clone(); // smoothed before the others are drawn into it
            }
            let mut k = (0..q.len() - 4).step_by(7).collect::<Vec<_>>();
            k.push(q.len() - 1);
            let r = cfg.pick(if i == 0 { 0.42 } else { 0.36 }, 0.64);
            let rr = k
                .iter()
                .map(|&j| (r * interp(u[j], &[0.0, 0.12, 0.65, 1.0], &[0.8, 1.0, 1.0, 0.7])).max(cfg.pick(0.3, 0.5)))
                .collect::<Vec<_>>();
            ops.push(add(limbs::limb(&k.iter().map(|&j| q[j]).collect::<Vec<_>>(), &rr, 4), 0.08));
        }
    }
    w.apply_ops(&ops);
}

/// Her right hand, the comb, and the lock drawn out through its teeth.
fn comb_ops(cfg: &Cfg) -> Vec<Op> {
    let l = *HEAD;
    let wr = WR[-1.0];
    let d = v(0.85, -0.22, 0.42).unit();
    let mut ops = thin_arms::long_hand(cfg, wr, d, v(0.35, -0.45, -0.75), v(0.0, -1.0, 0.5), 4.0, [30.0, 34.0, 36.0, 38.0]);
    // the lock
    let pp = vec![
        l.p(v(-1.3, -0.45, 1.0)),
        l.p(v(-1.75, -0.8, 0.1)),
        v(-2.75, -4.5, 19.6),
        v(-3.2, -5.0, 17.8),
        v(-2.9, -4.6, 15.6),
        v(-3.2, -4.3, 13.6),
    ];
    for j in cfg.choose(&[-1.0, 0.0, 1.0][..], &[-0.5, 0.5][..]).iter().copied() {
        let o = v(0.25, 0.32, 0.1) * j;
        ops.push(add(
            limbs::limb(
                &pp.iter()
                    .copied()
                    .enumerate()
                    .map(|(i, p)| p + o * (if [0, 5].contains(&i) { 0.7 } else { 1.0 }))
                    .collect::<Vec<_>>(),
                &[0.32_f64, 0.4, 0.4, 0.42, 0.38, 0.31].into_iter().map(|q| cfg.pick(q, q.max(0.52))).collect::<Vec<_>>(),
                7,
            ),
            0.05,
        ));
    }
    // a half-moon comb across it
    let c = v(-2.65, -5.35, 18.75);
    let mut r = M3([v(0.93, -0.3, 0.12).unit(), v(0.12, 0.1, -1.0).cross(v(0.93, -0.3, 0.12)).unit(), v(0.0, 0.0, 0.0)]);
    r.0[2] = r.0[0].cross(r.0[1]);
    let t = cfg.pick(0.36, 0.52);
    let cfg = *cfg;
    let comb = move |p: V3| {
        let V3([x, y, z]) = r.inv(p - c);
        let q = ((x / 1.1).hypot(z) - 1.4).max(y.abs() - t).max(z - 1.05);
        let teeth = 0.2 * (1.4 * (x * 2.0 * PI / cfg.pick(0.55, 0.9)).cos()).clamp(0.0, 1.0) * ((z + 0.5) * 6.0).clamp(0.0, 1.0);
        0.85 * (q + teeth)
    };
    ops.push(add(Func(comb, c - V3::splat(1.8), c + V3::splat(1.8)), 0.02));
    ops
}

/// Swaddled child on her palm: crossed wrappings, a hood, and a face like a carved stone Jizo's.
fn bundle_ops(cfg: &Cfg) -> Vec<Op> {
    let mut b = Local { c: BUNDLE, r: M3([v(0.9, 0.15, 0.42).unit(), v(-0.1, -0.75, 0.6).unit(), v(0.0, 0.0, 0.0)]), s: 1.0 };
    b.r.0[1] = (b.r.0[1] - b.r.0[0] * b.r.0[1].dot(b.r.0[0])).unit();
    b.r.0[2] = b.r.0[0].cross(b.r.0[1]); // local x along the child, y up toward the viewer
    let nz = Noise3::new(0.7, 21);
    let mut ops = vec![
        add(
            Displace(
                Loft::new(
                    &[(-2.2, 0.55), (-1.3, 0.95), (0.0, 1.15), (1.0, 1.0), (1.4, 0.9)]
                        .into_iter()
                        .map(|(x, a)| {
                            let q0 = b.p(v(x, 0.0, 0.0));
                            [q0[0], q0[1], q0[2], a, a * 0.95, a]
                        })
                        .collect::<Vec<_>>(),
                    Some(b.r.0[1]),
                    14,
                ),
                move |p: V3| 0.05 * nz.at(p),
                0.06,
            ),
            0.0,
        ),
        add(b.ball(v(1.8, 0.1, 0.0), v(1.35, 1.12, 1.28)), 0.15),
        add(b.cone(v(2.4, -0.2, 0.0), v(3.3, 0.0, 0.0), 0.75, 0.36), 0.25),
        sub(b.ball(v(1.75, 1.15, 0.0), v(1.05, 0.55, 0.95)), 0.08),
        add(b.ball(v(1.72, 0.55, 0.0), v(0.86, 0.72, 0.76)), 0.02),
        add(b.sphere(v(1.66, 1.24, 0.0), 0.13), 0.08),
        sub(b.cone(v(1.3, 1.2, -0.13), v(1.3, 1.2, 0.13), 0.1, 0.1), 0.04),
    ]; // nose and mouth
    ops.extend([-1.0, 1.0].into_iter().map(|s| sub(b.cone(v(1.92, 1.26, s * 0.18), v(1.86, 1.12, s * 0.5), 0.1, 0.1), 0.04))); // closed eyes
    for (x0, x1, f0) in [(-1.9, -0.7, 1.0), (-1.0, 0.3, -1.0), (-0.1, 1.0, 1.0)] {
        // crossed wraps
        let mut q: Vec<V3> = Vec::new();
        for g in linspace(-PI, PI, 13) {
            let x = (x0 + x1) / 2.0 + f0 * (x1 - x0) / 2.0 * g.sin();
            let a = interp(x, &[-2.2, -1.3, 0.0, 1.0], &[0.55, 0.95, 1.15, 1.02]);
            q.push(b.p(v(x, a * g.cos(), a * g.sin())));
        }
        ops.push(add(cord(&q, &vec![cfg.pick(0.21, 0.3); 13]), 0.04));
    }
    let e = b.p(v(-2.35, 0.0, 0.0));
    ops.push(add(Sphere(e, 0.5), 0.08));
    let tie = [(e, 0.35), (e + v(-0.35, -0.1, -0.7), 0.5), (e + v(-0.3, 0.0, -1.5), 0.62)];
    ops.push(add(loft::band(cfg, &tie, v(0.3, 1.0, 0.0), 0.27), 0.05));
    ops
}

fn rock_ops() -> Vec<Op> {
    let r = |x: f64, y: f64, a: f64, b: f64, top: f64, seed: u64| {
        add(Boulder::faceted(v(x, y, 0.3), v(a, b, 12.0), top, seed, 13), 0.15)
    };
    vec![
        r(-0.6, 0.6, 5.2, 5.2, 7.0, 3),
        r(-3.4, -4.4, 4.0, 3.4, 3.7, 8),
        r(3.4, -3.6, 3.7, 3.2, 4.3, 5),
        r(-7.4, 2.0, 2.8, 3.8, 2.0, 21),
        r(-3.0, 7.0, 3.4, 2.6, 1.7, 13),
        r(-7.2, -6.0, 1.5, 1.3, 1.9, 33),
        r(5.2, 8.7, 1.3, 1.0, 1.6, 41),
    ]
}

/// Current from the front right, parting round everything that stands in it and closing behind.
fn river(f: &mut Field, hh: f64, seed: u64) {
    let [nx, ny, nz] = f.n;
    let k = ((hh + 1.0 - f.lo[2]) / f.h).round_ties_even() as usize;
    let open: Vec<bool> = (0..nx * ny).map(|i| f.d[i * nz + k] > 0.0).collect();
    let away = edt(&open, [nx, ny, 1]);
    let (n1, n2) = (Noise2::new(2.6, seed), Noise2::new(0.8, seed + 1));
    let (c, s) = (TRAIN.sin(), -TRAIN.cos());
    let (lo, h) = (f.lo, f.h);
    let level = |i: usize| {
        let (x, y, dr) = (lo[0] + h * (i / ny) as f64, lo[1] + h * (i % ny) as f64, away[i] * h);
        let a = -x * s + y * c + 0.55 * n1.at(x * 0.7, y * 0.7) + 0.9 * (-(dr / 2.0).powi(2)).exp(); // across the flow
        let w = WATER
            + 0.1 * (a * 2.9 + 1.2 * n1.at(x * 0.5 + 9.0, y * 0.5)).sin()
            + 0.05 * (a * 6.1 + 2.0 * n1.at(x, y + 5.0)).sin()
            + 0.07 * n1.at(x, y + 20.0);
        let w = w + 0.16 * (dr * 2.0 * PI / 1.25).cos() * (-dr / 1.6).exp() + 0.22 * (-(dr / 0.5).powi(2)).exp();
        let w = w + 0.12 * (1.0 - (n2.at(x, y) / 0.5).powi(2)).clamp(0.0, 1.0).powi(2) * (-(dr / 0.9).powi(2)).exp();
        w * (1.0 - 0.6 * smoothstep(9.8, 11.6, x.hypot(y)))
    };
    let level: Vec<f64> = (0..nx * ny).map(level).collect();
    f.map(|p, d| {
        let [i, j] = [0, 1].map(|a| ((p[a] - lo[a]) / h).round() as usize);
        d.min(0.8 * (p[2] - hh - level[i * ny + j]))
    });
}

/// Height of the top of field f at (x, y).
fn ground_z(f: &Field, x: f64, y: f64) -> f64 {
    let z = common::arange(f.lo[2], f.lo[2] + f.h * (f.n[2] - 1) as f64, f.h * 0.5);
    z.filter(|&z| f.sample(v(x, y, z)) < 0.0).last().unwrap_or(f.lo[2])
}

fn shore_ops(cfg: &Cfg, f: &Field) -> Vec<Op> {
    let mut rng = Rng::new(8);
    let mut ops: Vec<Op> = Vec::new();
    // the fisherman's straw hat, washed against the rock
    let (c, m) = (v(-3.1, -8.9, 1.5), rot(24.0, -12.0, 0.0));
    let hat = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        let r = x.hypot(y);
        let h =
            1.45 - 0.6 * r + 0.09 * (r * 2.0 * PI / 0.52).cos() + 0.04 * (y.atan2(x) * 22.0).cos() * (r - 0.4).clamp(0.0, 1.0);
        0.8 * (z - h).max(r - 2.2).max(-0.5 - z)
    };
    ops.push(add(Func(hat, c - V3::splat(2.7), c + V3::splat(2.7)), 0.05));
    // kelp hung over the rock and trailing in the water
    for (x, y, a, n, ln) in
        [(-7.6, -5.4, 2.6, 3, 3.2), (3.0, -7.0, -0.9, 4, 3.6), (-9.2, 4.2, 2.9, 3, 2.6), (5.4, 8.6, 0.3, 2, 2.4)]
    {
        for j in 0..n {
            let g = a + (j as f64 - (n as f64 - 1.0) / 2.0) * 0.5;
            let o = v(g.cos(), g.sin(), 0.0);
            let (sd, mut rows) = (v(-o[1], o[0], 0.0), vec![]);
            let l = ln * rng.uniform(0.8, 1.15);
            for u in linspace(0.0, 1.0, 8) {
                let mut p = v(x, y, 0.0) + o * l * u + sd * 0.35 * (5.0 * u + j as f64).sin();
                if p[0].hypot(p[1]) > 10.3 {
                    p = p * (10.3 / p[0].hypot(p[1]));
                }
                let z = ground_z(f, p[0], p[1]).max(WATER) + 0.16;
                let hw =
                    cfg.pick(0.33, 0.5).max(0.62 * (PI * (0.15 + 0.8 * u)).sin() * (1.0 + 0.18 * (16.0 * u + j as f64).sin()));
                rows.push([p[0], p[1], z, cfg.pick(0.26, 0.42), hw, hw]);
            }
            ops.push(add(Loft::new(&rows, Some(sd), 20).blade(0.0), 0.06));
        }
    }
    // barnacles
    for _ in 0..400 {
        if ops.len() as f64 > cfg.choose(48, 30) as f64 {
            break;
        }
        let (g, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(3.0, 10.5));
        let (x, y) = (q * g.cos(), q * g.sin());
        let z = ground_z(f, x, y);
        if !(1.1 < z && z < 2.7) {
            continue;
        }
        let r = rng.uniform(0.34, 0.5);
        ops.push(add(Cone(v(x, y, z - 0.2), v(x, y, z + 0.22), r * 1.25, r * 0.8), 0.04));
        ops.push(sub(Sphere(v(x, y, z + 0.22 + r * 0.85), r * 0.55), 0.03));
    }
    // starfish on the front rock
    let mut c = v(0.3, -8.4, 0.0);
    c[2] = ground_z(f, c[0], c[1]).max(WATER) + 0.1;
    for k in 0..5 {
        let g = 0.3 + k as f64 * 2.0 * PI / 5.0;
        let mut e = c + v(1.25 * g.cos(), 1.25 * g.sin(), 0.0);
        e[2] = ground_z(f, e[0], e[1]).max(WATER) + 0.08;
        ops.push(add(cord(&[c, (c + e) / 2.0 + v(0.0, 0.0, 0.12), e], &[0.46, 0.42, cfg.pick(0.31, 0.5)]), 0.1));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 80;
    let d = DIAM;
    let (r, h, r_top) = base_dims(d);
    let mut f = Field::new(v(-r - 0.2, -r - 0.2, -0.8), v(r + 0.2, r + 0.2, 25.2), cfg.vox(0.08));
    f.apply_ops(&rock_ops());
    f.map(|p, dist| dist.max(0.7 * (p[2] - 0.12 - 3.6 * (r_top - 0.3 - p[0].hypot(p[1])).max(0.0).sqrt())));
    f.apply_ops(&shore_ops(cfg, &f));
    let mut w = f.like();
    let body = serpent(cfg, &mut w);
    w.apply_ops(&{
        let mut all: Vec<Op> = robe_ops(cfg, &body);
        all.extend(arm_ops(cfg, -1.0));
        all.extend(arm_ops(cfg, 1.0));
        all
    });
    let mut q = f.like();
    let (mass, features) = face_ops(cfg);
    q.apply_ops(&{
        let mut all: Vec<Op> = mass;
        all.extend(cap_ops(cfg));
        all
    });
    // soft creases
    q.map(|_, dist| dist.min(1.5));
    q.blur(0.055 / f.h);
    q.map(|_, dist| if dist > 1.3 { 9.0 } else { dist });
    q.apply_ops(&features);
    w.merge(&q);
    let mut g = w.clone(); // hair falls over her and over the rock
    g.merge(&f);
    hair(cfg, &mut g);
    f.merge(&w);
    river(&mut f, 0.0, seed);
    f.map(|p, dist| {
        let edge = 0.7 * (p[2] - 0.12 - 1.6 * (r_top - 0.2 - p[0].hypot(p[1])).max(0.0).sqrt());
        dist.max(edge)
    });
    f.merge(&g);
    let mut q = f.like();
    q.apply_ops(&comb_ops(cfg));
    f.merge(&q);
    let mut q = f.like();
    let mut bundle = bundle_ops(cfg);
    let hand = (v(-0.12, -1.0, 0.0), v(0.0, 0.1, 1.0), v(1.0, 0.0, 0.0));
    bundle.extend(thin_arms::long_hand(cfg, WR[1.0], hand.0, hand.1, hand.2, 14.0, [20.0, 16.0, 18.0, 26.0]));
    q.apply_ops(&bundle);
    f.merge(&q);
    if cfg.fdm {
        f.map(|_, dist| dist - 0.15); // thicker all over
    }
    f.map(|p, dist| dist.max(-0.6 - p[2]));
    f.map(|p, dist| dist.max(p[0].hypot(p[1]) - (if p[2] < 2.0 { r_top - 0.2 } else { r - 0.15 })));
    f.fill_voids();
    f.map(|_, dist| if dist.abs() < 0.001 { 0.001 } else { dist }); // no surface exactly through a grid point
    let top = HEAD.p(v(0.0, 0.42, 2.2))[2];
    let mut m = f.to_solid()?.translate(0.0, 0.0, h);
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008);
    }
    let base = textured_base(d, Style::Rocky, seed, cfg)?;
    let out = no_specks(&base.union(&m), 200)?;
    let parts = common::largest(out);
    figure(parts, &[("top", top)])
}
