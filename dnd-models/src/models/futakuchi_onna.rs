//! Futakuchi-onna, Medium, 25 mm base: the two-mouthed woman of Japanese folklore. A miser is delighted with a wife who
//! never eats, until he sees why his rice store is empty: a second mouth gapes in the back of her head, and her own hair
//! feeds it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{Sites, arclen, gradient};
use crate::kits::human::Pchip;
use crate::kits::loft;
use crate::kits::parts::plank_floor;
use crate::kits::thin_arms::{long_hand, sleeve};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

/// Top of the planks.
const FLOOR: f64 = 0.4;
static HEAD: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(-0.3, -0.85, 22.9), r: rot(0.0, 0.0, -32.0) * rot(9.0, 7.0, 0.0), s: 1.2 });
const SH: Pair<V3> = Pair([v(-2.1, 0.0, 18.5), v(1.85, -0.1, 18.2)]);
const EL: Pair<V3> = Pair([v(-4.7, -1.5, 16.4), v(3.9, -2.0, 15.2)]);
const WR: Pair<V3> = Pair([v(-4.1, -4.6, 18.9), v(1.7, -5.0, 16.0)]);
const BOWL: V3 = v(-0.1, -6.3, 17.1);
static MOUTH: LazyLock<V3> = LazyLock::new(|| HEAD.p(v(0.0, 2.6, -0.1)));
const TRAY: V3 = v(-6.7, -4.5, FLOOR);
const TUB: V3 = v(6.4, -4.9, FLOOR);
const ZS: [f64; 14] = [0.0, 0.5, 1.2, 2.4, 4.5, 8.0, 11.5, 13.2, 14.8, 16.2, 17.5, 18.5, 19.2, 19.9];
const RX: [f64; 14] = [4.5, 4.35, 3.65, 3.05, 2.7, 2.6, 2.75, 2.45, 2.1, 2.1, 2.35, 2.15, 1.45, 0.95];
const RY: [f64; 14] = [4.3, 4.15, 3.5, 2.95, 2.65, 2.4, 2.4, 2.05, 1.7, 1.7, 1.7, 1.45, 1.15, 0.95];
const CX: [f64; 14] = [0.0, 0.0, 0.05, 0.1, 0.25, 0.45, 0.6, 0.45, 0.2, 0.0, -0.1, -0.15, -0.2, -0.2];
const CY: [f64; 14] = [0.6, 0.6, 0.6, 0.6, 0.55, 0.5, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0, -0.1, -0.2];
/// Half widths and center of the kimono at a height.
static SHAPE: LazyLock<[Pchip; 4]> = LazyLock::new(|| [RX, RY, CX, CY].map(|q| Pchip::new(ZS.to_vec(), q.to_vec())));
/// Plum blossoms: bearing, height, radius.
const BLOSSOMS: [V3; 13] = [
    v(-1.15, 2.6, 0.95),
    v(-0.75, 5.2, 0.8),
    v(-1.6, 7.0, 0.7),
    v(0.85, 1.9, 0.95),
    v(1.05, 4.6, 0.85),
    v(1.75, 6.6, 0.8),
    v(0.75, 7.9, 0.65),
    v(2.3, 3.4, 0.95),
    v(-2.1, 3.9, 0.95),
    v(3.05, 6.2, 0.8),
    v(-2.55, 8.2, 0.7),
    v(-1.0, 9.6, 0.6),
    v(2.35, 9.4, 0.6),
];
static FEED: LazyLock<V3> = LazyLock::new(|| *MOUTH + HEAD.r * v(0.3, 2.9, 2.75));
const FISH: V3 = v(-8.6, -1.3, 25.6);
const STOLEN: V3 = v(-7.4, -4.0, 7.6);
const FLASK: V3 = v(-3.8, 8.2, 0.0);
/// Relief 0..1 of a five-petalled plum blossom of radius r.
fn blossom(u: f64, vv: f64, r: f64) -> f64 {
    let (q, g) = (u.hypot(vv), vv.atan2(u));
    let e = r * (0.74 + 0.26 * (2.5 * g).cos().abs().powf(0.7));
    ((e - q) / 0.1).clamp(0.0, 1.0) * (1.0 - 0.75 * (-((q - 0.36 * r) / 0.09).powi(2)).exp())
}

/// Radius of the kimono at bearing th (0 = front, + toward her left) and height z, about its own axis.
fn robe_radius(cfg: &Cfg, th: f64, z: f64, relief: bool) -> f64 {
    let zc = z.clamp(0.0, ZS[ZS.len() - 1]);
    let (rx, ry) = (SHAPE[0].at(zc), SHAPE[1].at(zc));
    let (s, c) = (th.sin(), th.cos());
    let rr = 1.0 / ((s / rx).powi(2) + (c / ry).powi(2)).sqrt();
    let low = smoothstep(3.4, 0.1, z);
    let a = (th - 2.75).sin().atan2((th - 2.75).cos());
    let rr = rr + 3.6 * (-(a / 0.62).powi(2)).exp() * low.powf(1.6); // the train
    // folds: straight falls that open toward the hem, and pulls slanting up to the hip she stands on
    let amp = interp(z, &[0.0, 1.5, 5.0, 9.0, 12.5], &[0.42, 0.36, 0.25, 0.15, 0.0]);
    let rr = rr + amp * (7.0 * th + 0.8 * (2.0 * th + 0.35 * z).sin() + 0.22 * z).sin();
    let rr = rr + 0.17 * (1.35 * z - 2.6 * th).sin() * (-((z - 10.2) / 2.0).powi(2)).exp() * (0.6 + 0.4 * (th + 0.7).sin());
    if !relief {
        return rr;
    }
    // left panel over the right one; it swings open at the hem over a pleated under-robe
    let e = interp(z, &[0.0, 3.0, 7.0, 13.5], &[0.42, 0.2, -0.18, -0.42]);
    let rr = rr
        + (if z < 14.0 {
            (if th.abs() < 1.9 { 0.28 * smoothstep(e - 0.035, e + 0.035, th) } else { 0.0 })
                * ((1.9 - th.abs()) / 0.8).clamp(0.0, 1.0)
        } else {
            0.0
        });
    let o = interp(z, &[0.0, 5.4], &[0.42, 0.0]);
    let gap = if z < 5.4 { ((o - (th - e + o).abs()) / 0.05).clamp(0.0, 1.0) } else { 0.0 };
    let rr = rr - gap * (0.36 - 0.08 * (34.0 * th).cos());
    let hem = (-((z - 0.42) / 0.34).powi(2)).exp();
    let rr = rr + 0.2 * hem * (1.0 - gap);
    let mut f = 0.0_f64;
    for V3([t0, z0, r]) in BLOSSOMS.iter().copied() {
        let u = (th - t0).sin().atan2((th - t0).cos()) * SHAPE[0].at(z0);
        f = f.max(blossom(u, z - z0, r * cfg.pick(1.0, 1.15)));
    }
    rr + cfg.pick(0.15, 0.2) * f * (1.0 - gap)
}

fn axis(z: f64) -> [f64; 2] {
    let z = z.clamp(0.0, ZS[ZS.len() - 1]);
    [SHAPE[2].at(z), SHAPE[3].at(z)]
}

fn surf(cfg: &Cfg, th: f64, z: f64, lift: f64) -> V3 {
    let [cx, cy] = axis(z);
    let r = robe_radius(cfg, th, z, false) + lift;
    v(cx + r * th.sin(), cy - r * th.cos(), z)
}

fn robe_ops(cfg: &Cfg) -> Vec<Op> {
    let c = *cfg;
    let robe = move |p: V3| {
        let [cx, cy] = axis(p[2]);
        let (th, rho) = ((p[0] - cx).atan2(-(p[1] - cy)), (p[0] - cx).hypot(p[1] - cy));
        let k = interp(p[2], &[0.0, 1.0, 2.5, 5.0, 17.5, 19.0], &[0.5, 0.5, 0.75, 0.85, 0.85, 0.6]);
        ((rho - robe_radius(&c, th, p[2], true)) * k).max(p[2] - 19.6)
    };
    let obi = move |p: V3| {
        // diamond brocade between two plain borders
        let [cx, cy] = axis(p[2]);
        let (th, rho) = ((p[0] - cx).atan2(-(p[1] - cy)), (p[0] - cx).hypot(p[1] - cy));
        let rr = robe_radius(&c, th, p[2], false) + c.pick(0.42, 0.5);
        let u = th * 2.1 + 0.375;
        let vv =
            (modulo(u / 1.5 + (p[2] - 15.05) / 1.5, 1.0) - 0.5).abs() + (modulo(u / 1.5 - (p[2] - 15.05) / 1.5, 1.0) - 0.5).abs();
        let mid = ((1.0 - (p[2] - 15.05).abs()) / 0.08).clamp(0.0, 1.0);
        let rr = rr - c.pick(0.11, 0.1) * mid * (((vv - 0.5).abs() - 0.12) / 0.06).clamp(0.0, 1.0);
        smax((rho - rr) * 0.85, (p[2] - 15.05).abs() - 1.55, 0.15)
    };
    let mut ops = vec![
        add(Func(robe, v(-9.8, -5.6, -0.5), v(9.8, 9.8, 19.8)), 0.0),
        add(Func(obi, v(-3.4, -2.7, 13.3), v(3.4, 3.2, 16.8)), 0.0),
    ];
    let ring = |z: f64, l: f64, r: f64| {
        loft::cord(&linspace(0.0, 2.0 * PI, 21).map(|g| surf(cfg, g, z, l)).collect::<Vec<_>>(), &vec![r; 21])
    };
    ops.push(add(ring(15.05, 0.5, cfg.pick(0.33, 0.38)), 0.03));
    ops.push(add(Ellipsoid(surf(cfg, 0.0, 15.05, 0.7), v(0.5, 0.3, 0.36), M3::ID), 0.05));
    ops.push(add(ring(16.75, 0.12, 0.34), 0.08)); // the scarf tucked in at the top of the obi
    // collars: white under-collar, then the kimono, left over right, set back off the nape
    for (lay, V3([l, w, d])) in [v(0.05, 0.42, 0.0), v(0.14, 0.5, 0.36)].into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            let q = l + (if s > 0.0 { 0.12 } else { 0.0 });
            let mut pp = vec![
                v(0.0, 1.75 + 0.1 * lay as f64, 19.5 - 0.15 * lay as f64),
                v(s * (1.05 + 0.3 * d), 1.2, 19.55 - d * 0.4),
                v(s * (1.22 + d), -0.05, 19.2 - 0.3 * d),
            ];
            pp.extend(
                [[0.72 + 0.3 * d, 18.4], [0.3 + 0.28 * d, 17.5], [-0.12 + 0.2 * d, 16.75]]
                    .into_iter()
                    .map(|[a, z]| surf(cfg, s * a, z, q))
                    .collect::<Vec<_>>(),
            );
            ops.push(add(
                loft::band(cfg, &pp.iter().map(|&p| (p, w)).collect::<Vec<_>>(), v(s * 0.75, 0.25, 0.65), cfg.pick(0.27, 0.36)),
                0.04,
            ));
        }
    }
    // neck
    ops.push(add(
        loft::tube(cfg, &[v(-0.2, 0.15, 18.6), v(-0.25, -0.1, 20.0), HEAD.p(v(0.0, 0.35, -0.8))], &[0.95, 0.78, 0.86]),
        0.25,
    ));
    // bow at her back: two loops, a knot and two tails
    let b = surf(cfg, PI, 15.1, 0.5);
    for s in [-1.0, 1.0] {
        let ll = loft::Loft::new(
            &[
                (b + v(s * 0.2, 0.3, 0.1), 0.42, 0.6, 0.6),
                (b + v(s * 1.3, 0.75, 0.55), 0.6, 1.15, 1.15),
                (b + v(s * 2.5, 0.7, 0.35), 0.62, 1.35, 1.35),
                (b + v(s * 3.0, 0.5, 0.2), 0.56, 1.2, 1.2),
            ],
            v(0.0, 0.0, 1.0),
            16,
        )
        .cap(0.4);
        ops.push(add(Displace(ll, move |p: V3| 0.07 * (5.0 * (p[2] - b[2]) + 1.1 * s * p[0]).sin(), 0.1), 0.05));
        ops.push(sub(Ellipsoid(b + v(s * 3.35, 0.6, 0.25), v(0.55, cfg.pick(0.16, 0.08), 0.7), M3::ID), 0.05));
        ops.push(add(
            loft::band(
                cfg,
                &[
                    (b + v(s * 0.35, 0.35, -0.3), 0.5),
                    (b + v(s * 0.85, 0.75, -1.9), 0.8),
                    (b + v(s * 1.15, 0.7, -3.7), 0.95),
                    (b + v(s * 1.3, 0.95, -5.2), 1.05),
                ],
                v(1.0, 0.0, 0.0),
                cfg.pick(0.34, 0.45),
            ),
            0.06,
        ));
    }
    ops.push(add(Ellipsoid(b + v(0.0, 0.65, 0.0), v(0.62, 0.55, 0.85), M3::ID), 0.05));
    ops
}

/// Upper sleeve, the long hanging sleeve with its open cuff, and the forearm.
fn arm_ops(cfg: &Cfg, s: f64) -> Vec<Op> {
    let (sh, el, wr) = (SH[s], EL[s], WR[s]);
    let d = (wr - el).unit();
    let ln = (wr - el).len();
    let fold = Arc::new(Noise3::new(0.9, if s > 0.0 { 91 } else { 89 }));
    let mut ops = vec![add(sleeve(sh, el, 1.12, 1.0, 0.1, 1.5, 1.0 + s), 0.45), add(Sphere(el, 0.98), 0.3)];
    let drop = Pair([6.0, 5.0])[s];
    let cfg = *cfg;
    let dh = v(d[0], d[1], 0.0).unit();
    let lh = ln * d[0].hypot(d[1]);
    let slope = d[2] / d[0].hypot(d[1]);
    let (a0, a1) = (-0.75, 0.76 * lh);
    let panel = move |p: V3, t: f64, [b0, b1]: [f64; 2], [lo, hi]: [f64; 2]| {
        let V3([xx, yy, zz]) = p - el;
        let b = xx * dh[0] + yy * dh[1];
        let w = -xx * dh[1] + yy * dh[0];
        let h = zz - slope * b * (0.75 + 0.25 * smoothstep(-3.0, 0.0, zz));
        let low = smoothstep(0.0, -2.5, h);
        let w = w + low * (0.24 * (2.9 * b + 0.35 * h + 1.0 * fold.at(v(xx, yy, zz * 0.5))).sin() + 0.05 * h * s * 0.5);
        let lo = lo - 0.25 * (2.9 * b + 1.0).sin();
        let mut f: f64 = 0.0;
        for (u0, h0, r) in [(1.0, -3.7, 0.85), (0.1, -2.0, 0.62), (2.1, -2.0, 0.6)] {
            f = f.max(blossom(b - u0, h - h0, r));
        }
        let q = [
            (b - (b0 + b1) / 2.0).abs() - (b1 - b0) / 2.0 + 0.25,
            (h - hi).max(lo - h) + 0.25,
            w.abs() - t + 0.25 - cfg.pick(0.14, 0.18) * f,
        ];
        0.75 * (q.iter().map(|w| w.max(0.0).powi(2)).sum::<f64>().sqrt() + q[0].max(q[1]).max(q[2]).min(0.0) - 0.25)
    };
    let (loo, hii) = (el.min(wr) - v(1.6, 1.6, drop + 0.6), el.max(wr) + v(1.6, 1.6, 1.4));
    ops.push(add(loft::tube(&cfg, &[el - d * 0.2, el + d * ln * 0.45, el + d * ln * 0.76], &[0.98, 0.93, 0.86]), 0.25));
    let slit = panel.clone();
    ops.push(add(Func(move |p: V3| panel(p, cfg.pick(0.92, 1.0), [a0, a1], [-drop, 0.5]), loo, hii), 0.25));
    ops.push(sub(
        Func(move |p: V3| slit(p, cfg.pick(0.19, 0.18), [a1 - cfg.pick(0.65, 0.35), a1 + 1.5], [0.95 - drop, -0.95]), loo, hii),
        0.05,
    ));
    ops.push(add(loft::tube(&cfg, &[el + d * 0.4, wr], &[0.6, 0.47]), 0.05));
    ops
}

fn face_ops(cfg: &Cfg) -> [Vec<Op>; 2] {
    let ll = &HEAD;
    let tt = |pts: &[V3], rs: &[f64]| {
        loft::cord(
            &pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * ll.s).collect::<Vec<_>>(),
        )
    };
    let mut mass = vec![
        add(ll.ell(v(0.0, 0.3, 0.45), v(1.42, 1.65, 1.5), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.42, -0.5), v(1.18, 1.17, 1.32), M3::ID), 0.4),
        add(ll.sphere(v(0.0, -1.0, -1.62), 0.34), 0.45),
    ];
    for s in [-1.0, 1.0] {
        // full cheeks
        mass.push(add(ll.ell(v(s * 0.62, -1.02, -0.5), v(0.46, 0.36, 0.42), M3::ID), 0.45));
        mass.push(sub(ll.ell(v(s * 0.56, -1.72, 0.08), v(0.44, 0.36, 0.24), rot(0.0, -s * 6.0, 0.0)), 0.2));
    }
    mass.push(add(ll.cone(v(0.0, -1.4, 0.3), v(0.0, -1.66, -0.36), 0.12, 0.15), 0.16));
    mass.push(add(ll.ell(v(0.0, -1.56, -0.42), v(0.22, 0.17, 0.11), M3::ID), 0.08));
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        // smudged court brows
        mass.push(add(ll.ell(v(s * 0.47, -1.24, 0.92), v(0.24, 0.14, 0.12), rot(-18.0, -s * 14.0, s * 20.0)), 0.08));
        // lowered lid lashes
        ops.push(add(ll.ell(v(s * 0.56, -1.14, 0.1), v(0.4, 0.33, 0.27), M3::ID), 0.04));
        ops.push(sub(
            tt(&[v(s * 0.2, -1.5, -0.02), v(s * 0.55, -1.56, -0.13), v(s * 0.95, -1.3, 0.05)], &vec![cfg.pick(0.055, 0.1); 3]),
            0.03,
        ));
        ops.push(add(
            tt(&[v(s * 0.2, -1.4, 0.03), v(s * 0.55, -1.44, -0.05), v(s * 0.98, -1.17, 0.13)], &[0.05, 0.075, 0.05]),
            0.03,
        ));
    }
    // small painted lips, corners up
    ops.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| add(ll.ell(v(s * 0.13, -1.52, -0.86), v(0.19, 0.15, 0.1), rot(0.0, -s * 12.0, 0.0)), 0.04))
            .collect::<Vec<_>>(),
    );
    ops.push(add(ll.ell(v(0.0, -1.49, -1.06), v(0.24, 0.16, 0.12), M3::ID), 0.05));
    ops.push(sub(
        tt(
            &[v(-0.48, -1.42, -0.84), v(-0.2, -1.68, -0.96), v(0.0, -1.72, -0.95), v(0.2, -1.68, -0.96), v(0.48, -1.42, -0.84)],
            &vec![cfg.pick(0.05, 0.09); 5],
        ),
        0.03,
    ));
    [mass, ops]
}

/// The second mouth, set in a swelling of the skull behind.
fn maw_ops(cfg: &Cfg) -> [Vec<Op>; 2] {
    let ll = &HEAD;
    let mut mass = vec![add(ll.ell(v(0.0, 1.35, -0.1), v(1.8, 1.15, 1.6), M3::ID), 0.35)];
    let ring = |g: f64, a: f64, b: f64, y: f64| {
        v(
            a * g.cos(),
            y - 0.42 * (a * g.cos()).powi(2) * 0.6 - 0.1 * (b * g.sin()).abs(),
            -0.1 + b * g.sin() + 0.16 * (2.0 * g).cos() * -1.0,
        )
    };
    let gg = linspace(0.0, 2.0 * PI, 25).collect::<Vec<_>>();
    let lips = loft::cord(
        &gg.iter().copied().map(|g| ll.p(ring(g, 1.5, 1.14, 2.52))).collect::<Vec<_>>(),
        &gg.iter().copied().map(|g| ll.s * (0.3 + 0.07 * g.sin().abs())).collect::<Vec<_>>(),
    );
    mass.push(add(lips, 0.16));
    let mut ops = vec![sub(ll.ell(v(0.0, 2.35, -0.1), v(1.38, 1.6, 0.96), M3::ID), 0.08)];
    let gum = loft::cord(&gg.iter().copied().map(|g| ll.p(ring(g, 1.32, 0.99, 2.2))).collect::<Vec<_>>(), &vec![ll.s * 0.2; 25]);
    ops.push(add(gum, 0.08));
    let n = cfg.choose(7, 5);
    for up in [1.0, -1.0] {
        for i in 0..n {
            let g = up * (PI / 2.0 + (i as f64 - (n as f64 - 1.0) / 2.0) * cfg.pick(0.33, 0.46));
            let a = ll.p(ring(g, 1.27, 1.0, 2.28));
            let e = ll.p(ring(g, 1.12, cfg.pick(0.42, 0.46) + 0.06 * (i % 2) as f64, 2.42));
            let r = cfg.pick(0.24, 0.29) * (if [1, n - 2].contains(&i) { 1.15 } else { 1.0 });
            ops.push(add(
                loft::Loft::free(&[(a, r, r, r), ((a + e) / 2.0, r, r, r), (e, 0.5 * r, 0.5 * r, 0.5 * r)], 7).cap(1.0),
                0.02,
            ));
        }
    }
    let pp = vec![
        v(0.0, 1.3, -0.55),
        v(0.0, 2.3, -0.62),
        v(0.05, 3.0, -0.8),
        v(0.2, 3.35, -1.3),
        v(0.3, 3.55, -2.1),
        v(0.3, 4.05, -2.55),
        v(0.2, 4.6, -2.3),
    ];
    ops.push(add(
        loft::Loft::new(
            &pp.iter()
                .copied()
                .zip([0.5, 0.56, 0.58, 0.55, 0.48, 0.38, 0.24].into_iter())
                .zip([0.22, 0.24, 0.25, 0.25, 0.25, 0.25, 0.23].into_iter())
                .map(|((p, w), t)| (ll.p(p), w * ll.s, t * ll.s, t * ll.s))
                .collect::<Vec<_>>(),
            ll.r * v(0.0, 0.5, 1.0),
            24,
        ),
        0.03,
    ));
    ops.push(sub(
        loft::cord(
            &pp[1..5]
                .iter()
                .copied()
                .zip([0.05, 0.22, 0.32, 0.32].into_iter())
                .zip([0.3, 0.24, 0.1, 0.02].into_iter())
                .map(|((p, q), w)| ll.p(p) + ll.r * v(0.0, q, w))
                .collect::<Vec<_>>(),
            &vec![0.1; 4],
        ),
        0.05,
    ));
    for (x, l) in [(-0.75_f64, 1.0), (0.95, 0.75)] {
        // drool
        let q = ll.p(v(x, 2.42 - 0.25 * x * x, -0.95));
        ops.push(add(
            loft::Loft::free(
                &[[0.3, 0.3], [-0.5 * l, cfg.pick(0.26, 0.42)], [-l, cfg.pick(0.33, 0.48)]]
                    .into_iter()
                    .map(|[z, a]| (q + v(0.0, 0.0, z), a, a, a))
                    .collect::<Vec<_>>(),
                7,
            )
            .cap(1.0),
            0.1,
        ));
    }
    [mass, ops]
}

/// Hair combed flat from a centre parting, swept back over the ears and open round the second mouth.
fn cap_ops(cfg: &Cfg) -> Vec<Op> {
    let ll = &HEAD;
    let cfg = *cfg;
    let cap = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c) / ll.s;
        let w = 1.68 + 0.2 * (-((z - 0.0) / 0.7).powi(2)).exp(); // fuller over the ears
        let d = (((x / w).powi(2) + ((y - 0.45) / 1.95).powi(2) + ((z - 0.45) / 1.78).powi(2)).sqrt() - 1.0) * 1.65;
        let ang = x.abs().atan2(z - 0.2);
        let d = d - cfg.pick(0.06, 0.03) * (7.5 * (y + 0.55 * ang)).cos() * (ang * 1.5).clamp(0.0, 1.0)
            + (if z > 0.3 && y < 0.7 { cfg.pick(0.16, 0.2) * (-(x / 0.14).powi(2)).exp() } else { 0.0 });
        let face = ((x / 1.2).powi(2) + ((z + 0.4) / 1.86).powi(2)).sqrt() - 1.0;
        let d = smax(d, -(face * 1.3).max(y + 0.35), 0.2);
        let maw = ((x / 1.72).powi(2) + ((z + 0.12) / 1.42).powi(2)).sqrt() - 1.0;
        smax(d, -(maw * 1.3).max(0.9 - y), 0.2) * 0.8 * ll.s
    };
    vec![add(Func(cap, ll.c - V3::splat(3.6), ll.c + V3::splat(3.6)), 0.1)]
}

/// Topknot, comb and two pins.
fn pins_ops(cfg: &Cfg) -> Vec<Op> {
    let ll = &HEAD;
    let k = ll.p(v(0.0, 0.35, 2.55));
    let rr = ll.r;
    let bun = Ellipsoid(k, v(1.25, 1.05, 0.85), rr);
    let cfg = *cfg;
    let twist = move |p: V3| {
        let (x, y) = (p[0] - k[0], p[1] - k[1]);
        0.1 * (4.0 * y.atan2(x) + 3.2 * (p[2] - k[2])).sin()
    };
    let mut ops = vec![add(ll.cone(v(0.0, 0.4, 1.8), v(0.0, 0.38, 2.3), 0.75, 0.7), 0.2), add(Displace(bun, twist, 0.12), 0.1)];
    let c = ll.p(v(0.0, -0.62, 2.3));
    let cc = rr * rot(22.0, 0.0, 0.0);
    let comb = move |p: V3| {
        let V3([x, y, z]) = cc.inv(p - c);
        let q = x.hypot((z + 0.55) * 1.2);
        let rim = cfg.pick(0.1, 0.0) * smoothstep(0.95, 1.05, q);
        0.8 * (q - 1.45).max(y.abs() - cfg.pick(0.3, 0.45) - rim).max(-0.7 - z)
    };
    ops.push(add(Func(comb, c - V3::splat(1.7), c + V3::splat(1.7)), 0.03));
    for s in [-1.0, 1.0] {
        let (a, b) = (ll.p(v(s * 0.4, 0.3, 2.5)), ll.p(v(s * 2.15, -0.15, 2.95)));
        ops.push(add(loft::tube(&cfg, &[a, b], &[0.3, 0.3]), 0.03));
        ops.push(add(Sphere(b, cfg.pick(0.46, 0.6)), 0.03));
    }
    ops
}

/// Rows for the end of a tress wound round something at c.
fn coil(c: V3, axis: V3, r: f64, a0: f64, turns: f64, start: f64, rt: &[f64], n: usize, rise: f64) -> Vec<(V3, f64)> {
    let ax = axis.unit();
    let u = (if ax[1].abs() < 0.9 { ax.cross(v(0.2, 0.9, 0.1)) } else { ax.cross(v(1.0, 0.0, 0.0)) }).unit();
    let vv = ax.cross(u);
    linspace(0.0, 1.0, n)
        .map(|k| [k, a0 + turns * 2.0 * PI * k])
        .collect::<Vec<_>>()
        .iter()
        .copied()
        .map(|[k, g]| (c + (u * g.cos() + vv * g.sin()) * r + ax * (start + rise * k), rt[0] + (rt[1] - rt[0]) * k))
        .collect::<Vec<_>>()
}

fn tresses(cfg: &Cfg) -> [Vec<(V3, f64)>; 6] {
    let ll = &HEAD;
    let t = |r: &[f64]| r.iter().copied().map(|q| q.max(cfg.pick(0.33, 0.52))).collect::<Vec<_>>();
    let p = |x: f64, y: f64, z: f64| ll.p(v(x, y, z));
    let feed = [
        [p(1.0, 0.5, 1.6), p(1.75, 0.95, 2.3), v(4.2, 1.5, 27.5), v(6.6, 3.0, 28.9), v(7.4, 5.2, 28.4)]
            .into_iter()
            .zip(t(&[0.7, 0.95, 0.95, 0.85, 0.72]).into_iter())
            .collect::<Vec<_>>(),
        [
            v(2.5, 1.0, 1.35),
            v(1.45, -0.55, 0.8),
            v(0.1, -1.3, 0.35),
            v(-1.35, -0.6, 0.0),
            v(-1.25, 0.65, -0.3),
            v(-0.2, 1.2, -0.6),
        ]
        .into_iter()
        .zip(t(&[0.6, 0.53, 0.48, 0.44, 0.4, 0.34]).into_iter())
        .map(|(o, r)| (*FEED + o, r))
        .collect::<Vec<_>>(),
    ]
    .concat();
    let fish = [
        [p(-1.0, 0.6, 1.6), p(-1.7, 1.1, 2.3), v(-3.6, 2.0, 27.8), v(-5.9, 1.6, 29.3), v(-8.3, 0.4, 29.0), v(-9.6, -0.8, 27.3)]
            .into_iter()
            .zip(t(&[0.7, 0.92, 0.9, 0.8, 0.7, 0.6]).into_iter())
            .collect::<Vec<_>>(),
        coil(FISH, v(0.0, 0.0, -1.0), 0.62, 2.2, 1.2, -0.5, &t(&[0.5, 0.34]), 9, 1.0),
    ]
    .concat();
    let tub = [
        p(1.35, 0.9, 0.4),
        p(2.1, 1.3, 0.2),
        v(5.0, 0.9, 22.0),
        v(7.9, 0.3, 19.4),
        v(8.9, -1.6, 14.4),
        v(7.4, -3.3, 9.8),
        v(6.2, -4.4, 6.6),
        v(6.4, -5.3, 4.2),
    ]
    .into_iter()
    .zip(t(&[0.7, 1.0, 1.05, 1.0, 0.9, 0.82, 0.75, 0.62]).into_iter())
    .collect::<Vec<_>>();
    let tray = [
        [p(-1.35, 0.9, 0.3), p(-2.1, 1.3, 0.0), v(-4.2, 2.8, 21.0), v(-7.2, 2.7, 18.2), v(-9.4, 0.8, 14.0), v(-9.3, -2.0, 10.8)]
            .into_iter()
            .zip(t(&[0.7, 1.0, 1.05, 0.98, 0.86, 0.72]).into_iter())
            .collect::<Vec<_>>(),
        [v(-1.0, 1.25, 1.1), v(0.75, 1.2, 0.5), v(1.6, -0.1, -0.1), v(0.8, -1.2, -0.6), v(-0.6, -1.3, -0.75)]
            .into_iter()
            .zip(t(&[0.6, 0.53, 0.47, 0.4, 0.34]).into_iter())
            .map(|(o, r)| (STOLEN + o, r))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let flask = [
        [p(-0.9, 1.3, -0.9), p(-1.1, 1.9, -1.9), v(-1.9, 4.0, 18.2), v(-3.7, 6.0, 14.6), v(-5.8, 7.0, 10.4), v(-5.6, 7.7, 6.9)]
            .into_iter()
            .zip(t(&[0.7, 0.95, 1.0, 0.95, 0.82, 0.68]).into_iter())
            .collect::<Vec<_>>(),
        coil(FLASK + v(0.0, 0.0, 3.9), v(0.0, 0.0, -1.0), 1.0, 2.6, 1.25, -0.9, &t(&[0.55, 0.34]), 9, 1.1),
    ]
    .concat();
    // loose falls beside the bow
    let fall = [
        p(0.95, 1.2, -0.9),
        p(1.2, 1.75, -1.9),
        v(2.9, 2.9, 18.0),
        v(3.0, 3.6, 15.4),
        v(3.6, 3.7, 12.6),
        v(3.2, 4.3, 10.4),
        v(3.9, 4.9, 9.2),
    ]
    .into_iter()
    .zip(t(&[0.7, 0.95, 0.95, 0.8, 0.62, 0.46, 0.33]).into_iter())
    .collect::<Vec<_>>();
    [feed, fish, tub, tray, flask, fall]
}

/// A rope of n strands twisted along a smooth line.
struct Tress {
    line: Sites,
    t: Vec<V3>,
    u: Vec<V3>,
    s: Vec<V3>,
    along: Vec<f64>,
    r: Vec<f64>,
    big: f64,
    n: f64,
    twist: f64,
    ph: f64,
    wob: Vec<f64>,
    depth: f64,
}

impl Tress {
    fn new(cfg: &Cfg, rows: &[(V3, f64)], n: usize, twist: f64, ph: f64) -> Tress {
        let len = rows.windows(2).map(|w| (w[1].0 - w[0].0).len()).sum::<f64>();
        let m = (len / 0.12) as usize + 4;
        let c = loft::curve(&rows.iter().map(|q| q.0).collect::<Vec<_>>(), m);
        let r =
            loft::curve(&rows.iter().map(|q| v(q.1, 0.0, 0.0)).collect::<Vec<_>>(), m).iter().map(|q| q[0]).collect::<Vec<_>>();
        let t = gradient(&c).into_iter().map(|t| t.unit()).collect::<Vec<_>>();
        let mut up = v(0.31, 0.2, 0.9);
        let u = t
            .iter()
            .map(|&t| {
                up = up.perp(t);
                up
            })
            .collect::<Vec<_>>();
        let s = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        let big = r.iter().copied().fold(0.0, f64::max);
        let wob = Rng::new((ph * 100.0) as u64 + 7).uniforms(-0.8, 0.8, 40);
        let (along, depth) = (arclen(&c), cfg.pick(0.34, 0.2));
        Tress { line: Sites::new(c, 0.5), t, u, s, along, r, big, n: n as f64, twist, ph, wob, depth }
    }
}

impl Prim for Tress {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.big * 1.25);
        let c = &self.line.pts;
        (c.iter().fold(c[0], |a, &b| a.min(b)) - m, c.iter().fold(c[0], |a, &b| a.max(b)) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let reach = self.big * 1.3 + 1.0;
        let [(j, dist)] = self.line.nearest(p, reach);
        if dist >= reach {
            return 2.0;
        }
        let w = p - self.line.pts[j];
        let (a, u, q) = (w.dot(self.s[j]), w.dot(self.u[j]), w.dot(self.t[j]));
        let end = if j == 0 || j == self.r.len() - 1 { q * q } else { 0.0 };
        let rho = (a * a + u * u + end).sqrt();
        let s = self.along[j] + q;
        let k = (s / 1.3).clamp(0.0, 39.0);
        let i = (k as usize).min(38);
        let wob = self.wob[i] + (self.wob[i + 1] - self.wob[i]) * (k - i as f64);
        let g = self.n / 2.0 * (a.atan2(u) + self.ph - self.twist * s - 0.5 * wob);
        let round = (g.sin().powi(2) + 0.015).sqrt(); // round strands
        (rho - self.r[j] * (1.12 - self.depth * (1.0 - round))) * 0.75
    }
}

fn hair_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::new();
    for (i, (rows, twist)) in tresses(cfg).iter().zip([0.5, -0.45, 0.42, -0.5, 0.45, -0.4]).enumerate() {
        let tr = Tress::new(cfg, rows, cfg.choose(6, 5), twist, 0.7 * i as f64);
        let m = tr.r.len();
        let mut stray = Vec::new();
        // stray locks that leave the rope and curl away
        for (j, V3([u, ln, sg])) in [v(0.34, 3.0, 1.0), v(0.52, 2.6, -1.0)].into_iter().enumerate() {
            if cfg.fdm && j > 0 {
                continue;
            }
            let a = (u * m as f64) as usize;
            let (c, tt, r) = (tr.line.pts[a], tr.t[a], tr.r[a]);
            // out of the underside
            let o = (v(0.45 * sg * tt[1], -0.45 * sg * tt[0], -1.0) - tt * -tt[2] + tr.s[a] * 0.15 * sg).unit();
            let g = v(0.0, 0.0, -1.0) * ln * (1.0 - tt[2].abs());
            let pp = vec![
                c + o * r * 0.5 - tt * 0.9,
                c + o * r * 0.9 + tt * 0.1,
                c + o * (r + 0.12) + tt * ln * 0.4 + g * 0.06,
                c + o * (r + 0.3) + tt * ln * 0.68 + g * 0.3,
                c + o * (r + 0.15) + tt * ln * 0.85 + g * 0.65,
            ];
            stray.push(add(loft::cord(&pp, &[0.3, 0.36, cfg.pick(0.36, 0.52), cfg.pick(0.33, 0.5), cfg.pick(0.29, 0.5)]), 0.1));
        }
        ops.push(add(tr, 0.18));
        ops.append(&mut stray);
    }
    let ll = &HEAD;
    for s in [-1.0, 1.0] {
        // locks before the ears
        let pp = vec![
            ll.p(v(s * 1.35, -0.35, 0.7)),
            ll.p(v(s * 1.62, -0.5, -0.4)),
            ll.p(v(s * 1.5, -0.75, -1.6)),
            ll.p(v(s * 1.62, -0.8, -2.7)),
            ll.p(v(s * 1.35, -1.0, -3.5)),
        ];
        ops.push(add(
            loft::Loft::new(
                &pp.iter()
                    .copied()
                    .zip([0.35, 0.5, 0.46, 0.4, 0.3].into_iter())
                    .map(|(q, w)| (q, cfg.pick(0.3, 0.46), w, w))
                    .collect::<Vec<_>>(),
                v(0.2, 1.0, 0.0),
                14,
            )
            .blade(0.0),
            0.08,
        ));
    }
    ops
}

/// Rice grains over an ellipsoid.
fn grains(cfg: &Cfg, c: V3, rad: V3, n: f64, seed: u64, zmin: f64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    let m = (n * cfg.pick(1.0, 0.45)) as usize;
    for i in 0..m {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / m as f64;
        let g = i as f64 * 2.39996;
        let q = v((1.0 - z * z).sqrt() * g.cos(), (1.0 - z * z).sqrt() * g.sin(), z);
        if q[2] < zmin {
            continue;
        }
        let o = q.cross(rng.normal3(0.0, 1.0)).unit();
        let w = cfg.pick(0.2, 0.32);
        let mm = M3([o.cross(q).unit(), q, o]);
        ops.push(add(Ellipsoid(c + q.zip(rad, |a, b| a * b), v(w, w, 1.9 * w), mm), 0.03));
    }
    ops
}

/// Rounded triangle of rice with a strip of seaweed; local z up, y the thin way.
fn onigiri(cfg: &Cfg, c: V3, rr: M3, s: f64, seed: u64) -> Vec<Op> {
    let vv = [v(0.0, 0.0, 1.2) * s, v(-1.12, 0.0, -0.75) * s, v(1.12, 0.0, -0.75) * s];
    let tri = move |p: V3| {
        let V3([x, y, z]) = rr.inv(p - c) / s;
        let e = smax(smax(0.866 * x + 0.5 * z - 0.72, -0.866 * x + 0.5 * z - 0.72, 0.75), -z - 0.84, 0.6);
        0.9 * s * smax(e, y.abs() - 0.62, 0.45)
    };
    let mut ops = vec![add(Func(tri, c - V3::splat(1.9 * s), c + V3::splat(1.9 * s)), 0.0)];
    if !cfg.fdm {
        let mut rng = Rng::new(seed);
        for _ in 0..46 {
            let (a, b) = (rng.shares(), rng.choice(&[-1.0, 1.0]));
            let q = (vv[0] * a[0] + vv[1] * a[1] + vv[2] * a[2]) * 0.66 + v(0.0, b * 0.52 * s, 0.0);
            if q[0].abs() < 0.45 * s && q[2] < 0.25 {
                continue;
            }
            let g = rng.uniform(0.0, PI);
            ops.push(add(Ellipsoid(c + rr * q, v(0.36, 0.2, 0.2), rr * rot(0.0, g.to_degrees(), 0.0)), 0.03));
        }
    }
    ops.push(add(Cuboid(c + rr * v(0.0, 0.0, -0.4 * s), v(0.46 * s, cfg.pick(0.7, 0.8) * s, 0.62 * s), 0.12, rr), 0.03));
    ops
}

/// A sea bream held by the tail, head down.
fn fish_ops(cfg: &Cfg) -> Vec<Op> {
    let c = FISH;
    let xx = v(0.25, -0.1, -1.0).unit(); // from tail to nose
    let uu = (v(0.95, 0.15, 0.2) - xx * v(0.95, 0.15, 0.2).dot(xx)).unit(); // its back
    let q = |a: f64, u: f64, w: f64| c + xx * a + uu * u + xx.cross(uu) * w;
    let bb = loft::Loft::new(
        &[
            [-0.3, 0.32, 0.36, 0.36],
            [0.8, 0.42, 0.55, 0.5],
            [2.2, 0.68, 1.2, 0.95],
            [3.5, 0.74, 1.35, 1.05],
            [4.5, 0.62, 1.0, 0.85],
            [5.3, 0.36, 0.4, 0.45],
        ]
        .into_iter()
        .map(|[a, w, h, h2]| (q(a, 0.0, 0.0), w, h, h2))
        .collect::<Vec<_>>(),
        uu,
        18,
    )
    .cap(0.7);
    let sc = move |p: V3| {
        let d = p - c;
        if d.dot(xx) < 3.7 { -0.07 * ((d.dot(xx + uu) * 4.2).sin() * (d.dot(xx - uu) * 4.2).sin()).abs() } else { 0.0 }
    };
    let f = cfg.pick(0.29, 0.45);
    let mut ops = vec![add(Displace(bb, sc, 0.08), 0.0)];
    for e in [0.95, -0.95] {
        ops.push(add(
            loft::Loft::new(
                &[
                    (q(0.1, 0.0, 0.0), f, 0.4, 0.4),
                    (q(-0.9, 0.5 * e, 0.0), f, 0.42, 0.42),
                    (q(-1.8, 1.0 * e, 0.0), f, 0.34, 0.34),
                ],
                uu,
                9,
            )
            .blade(0.0),
            0.08,
        ));
    }
    ops.push(add(
        loft::Loft::new(
            &[(q(1.3, 0.75, 0.0), f, 0.35, 0.35), (q(2.4, 1.35, 0.0), f, 0.6, 0.5), (q(3.7, 1.35, 0.0), f, 0.45, 0.45)],
            uu,
            9,
        )
        .blade(0.0),
        0.08,
    ));
    ops.push(add(
        loft::Loft::new(&[(q(1.2, -0.6, 0.0), f, 0.3, 0.35), (q(2.1, -1.05, 0.0), f, 0.4, 0.4)], uu, 6).blade(0.0),
        0.08,
    ));
    for w in [-1.0, 1.0] {
        ops.push(add(Sphere(q(4.55, 0.25, w * 0.56), 0.24), 0.02));
        ops.push(sub(loft::cord(&[q(3.75, 0.8, w * 0.75), q(4.0, 0.1, w * 0.84), q(3.75, -0.6, w * 0.72)], &vec![0.1; 3]), 0.04));
        ops.push(add(
            loft::Loft::new(&[(q(3.5, -0.1, w * 0.72), 0.24, 0.24, 0.24), (q(2.6, -0.25, w * 0.95), 0.24, 0.4, 0.4)], uu, 6)
                .blade(0.0),
            0.05,
        ));
    }
    ops.push(sub(loft::cord(&[q(5.6, -0.12, -0.5), q(5.35, -0.12, 0.0), q(5.6, -0.12, 0.5)], &vec![0.12; 3]), 0.03));
    ops
}

/// Her own meal: a small bowl on her left palm and one grain between the chopsticks.
fn bowl_ops(cfg: &Cfg) -> Vec<Op> {
    let c = BOWL;
    let g = *cfg;
    let bowl = move |p: V3| {
        let V3([xx, yy, zz]) = p - c;
        let r = xx.hypot(yy);
        let o = ((r.powi(2) + (zz - 1.0).powi(2)).sqrt() - 1.75).max(zz - 1.0);
        let o = o.min((r - 0.8).max((zz + 0.72).abs() - 0.3));
        let i = (r.powi(2) + (zz - 1.15).powi(2)).sqrt() - g.pick(1.12, 1.0);
        0.9 * o.max(-i)
    };
    let mut ops = vec![add(Func(bowl, c - v(1.9, 1.9, 1.2), c + v(1.9, 1.9, 1.2)), 0.03)];
    ops.extend(grains(cfg, c + v(0.0, 0.0, 0.3), v(0.95, 0.95, 0.35), 26.0, 5, 0.0));
    ops.push(add(Ellipsoid(c + v(0.0, 0.0, 0.25), v(1.15, 1.15, 0.38), M3::ID), 0.05));
    ops
}

fn sticks_ops(cfg: &Cfg) -> Vec<Op> {
    let w = WR[-1.0];
    let tip = HEAD.p(v(-0.3, -2.85, -1.75));
    let h = w + v(0.95, -0.75, 1.0);
    let d = (tip - h).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        ops.push(add(
            loft::tube(
                cfg,
                &[h - d * 2.4 + sd * s * 0.62 + v(0.0, 0.0, 0.15) * s, h + sd * s * 0.4, tip + sd * s * cfg.pick(0.16, 0.2)],
                &[0.33, 0.31, 0.29],
            ),
            0.02,
        ));
    }
    ops.push(add(Ellipsoid(tip + d * 0.35, v(0.34, 0.34, 0.5), rot(20.0, 30.0, 0.0)), 0.05));
    ops
}

fn tray_ops(cfg: &Cfg) -> Vec<Op> {
    let mm = rot(0.0, 0.0, 14.0);
    let q = |x: f64, y: f64, z: f64| TRAY + mm * v(x, y, z);
    let mut ops = vec![
        add(Cuboid(q(0.0, 0.0, 2.35), v(2.55, 2.05, 0.42), 0.08, mm), 0.0),
        sub(Cuboid(q(0.0, 0.0, 3.05), v(cfg.pick(1.93, 1.75), cfg.pick(1.43, 1.25), 0.42), 0.08, mm), 0.03),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Cuboid(q(sx * 2.0, 0.0, 1.05), v(cfg.pick(0.42, 0.52), 1.75, 1.15), 0.08, mm), 0.04));
        ops.push(sub(Cuboid(q(sx * 2.0, 0.0, 0.4), v(0.9, 0.95, 0.95), 0.4, mm), 0.04));
    }
    ops.extend(onigiri(cfg, q(0.95, 0.5, 3.36), mm * rot(0.0, 0.0, 12.0), 0.92, 3));
    ops.extend(onigiri(cfg, q(-0.95, 0.5, 3.36), mm * rot(0.0, 0.0, -14.0), 0.92, 4));
    // pickles on a leaf dish
    ops.push(add(Ellipsoid(q(0.1, -0.85, 2.82), v(1.4, 0.55, 0.3), mm), 0.05));
    for (i, x) in [-0.75, 0.05, 0.85].into_iter().enumerate() {
        ops.push(add(Ellipsoid(q(x, -0.85, 3.12), v(0.42, 0.42, 0.22), mm * rot(20.0, 25.0 - 20.0 * i as f64, 0.0)), 0.03));
    }
    ops
}

fn tub_ops(cfg: &Cfg) -> Vec<Op> {
    let c = TUB;
    let tub = move |p: V3| {
        let V3([xx, yy, zz]) = p - c;
        let (r, g) = (xx.hypot(yy), yy.atan2(xx));
        let mut rr = 2.35 + 0.06 * zz - 0.12 * (-((modulo(g * 14.0 / (2.0 * PI), 1.0) - 0.5) / 0.07).powi(2)).exp();
        for z in [0.65, 2.1] {
            rr = rr + 0.2 * (-((zz - z) / 0.2).powi(4)).exp() * (1.0 + 0.25 * (g * 30.0 + 6.0 * zz).sin());
        }
        let o = ((r - rr) * 0.85).max(zz - 3.0).max(-0.3 - zz);
        o.max(-(r - 1.85).max(2.2 - zz))
    };
    let mut ops = vec![
        add(Func(tub, c - v(2.8, 2.8, 0.4), c + v(2.8, 2.8, 3.2)), 0.0),
        add(Ellipsoid(c + v(0.0, 0.0, 2.6), v(1.8, 1.8, 1.25), M3::ID), 0.05),
    ];
    ops.extend(grains(cfg, c + v(0.0, 0.0, 2.6), v(1.75, 1.75, 1.22), 150.0, 11, 0.12));
    // lid leaning on the tub
    let l = c + v(-2.2, -2.75, 1.45);
    let ax = v(-0.62, -0.72, 0.42).unit();
    let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let ff = M3([u, ax.cross(u), ax]);
    let g = *cfg;
    let lid = move |p: V3| {
        let V3([x, y, z]) = ff.inv(p - l);
        let r = x.hypot(y);
        let o = (r - 1.75).max(
            z.abs() - g.pick(0.4, 0.5)
                + (if z > 0.0 { if (modulo(x + 0.6, 1.2) - 0.6).abs() < 0.06 { 0.08 } else { 0.0 } } else { 0.0 }),
        );
        0.9 * o.min((x.abs() - 1.3).max(y.abs() - 0.32).max((z - 0.45).abs() - 0.35))
    };
    ops.push(add(Func(lid, l - V3::splat(2.1), l + V3::splat(2.1)), 0.03));
    ops
}

fn flask_ops() -> Vec<Op> {
    let c = FLASK;
    vec![
        add(
            loft::Loft::new(
                &[[0.3, 1.15], [1.3, 1.4], [2.4, 1.2], [3.3, 0.62], [4.2, 0.55], [4.7, 0.85]]
                    .into_iter()
                    .map(|[z, r]| (c + v(0.0, 0.0, z), r, r, r))
                    .collect::<Vec<_>>(),
                v(0.0, 1.0, 0.0),
                22,
            )
            .cap(0.3),
            0.05,
        ),
        sub(Sphere(c + v(0.0, 0.0, 5.15), 0.5), 0.05),
    ]
}

fn litter_ops(cfg: &Cfg) -> Vec<Op> {
    let mut ops = Vec::new();
    // a picked fish: head, spine, ribs and tail
    let mm = rot(0.0, 0.0, 14.0);
    let c = v(-0.6, -8.7, FLOOR + 0.2);
    let q = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    ops.push(add(
        loft::Loft::new(
            &[(q(-2.6, 0.0, 0.0), 0.5, 0.3, 0.45), (q(-1.7, 0.0, 0.0), 0.85, 0.42, 0.45), (q(-1.2, 0.0, 0.0), 0.6, 0.36, 0.45)],
            v(0.0, 0.0, 1.0),
            9,
        ),
        0.0,
    ));
    ops.push(sub(Sphere(q(-1.95, -0.3, 0.52), 0.19), 0.03));
    ops.push(add(loft::cord(&[q(-1.4, 0.0, 0.0), q(0.4, 0.08, 0.0), q(2.2, 0.0, 0.0)], &[0.34, 0.32, 0.3]), 0.05));
    for i in 0..cfg.choose(5, 3) {
        let x = -0.75 + i as f64 * cfg.pick(0.6, 0.95);
        let h = 0.95 - 0.1 * i as f64;
        for s in [-1.0, 1.0] {
            ops.push(add(
                loft::cord(&[q(x, 0.0, 0.0), q(x + 0.18, s * h * 0.6, 0.02), q(x + 0.5, s * h, -0.12)], &[0.24, 0.24, 0.22]),
                0.04,
            ));
        }
    }
    for s in [-1.0, 1.0] {
        ops.push(add(loft::cord(&[q(2.1, 0.0, 0.0), q(2.6, s * 0.35, 0.0), q(3.0, s * 0.7, -0.05)], &[0.3, 0.32, 0.26]), 0.06));
    }
    let mut rng = Rng::new(4);
    for k in 0..cfg.choose(46, 22) {
        // spilled rice
        let [g, r] = if k % 3 > 0 {
            [rng.normal(-0.95, 0.42), rng.uniform(5.6, 10.6)]
        } else {
            [rng.normal(-2.4, 0.5), rng.uniform(7.0, 10.6)]
        };
        ops.push(add(
            Ellipsoid(
                v(r * g.cos(), r * g.sin(), FLOOR + 0.12),
                v(cfg.pick(0.44, 0.55), cfg.pick(0.29, 0.38), cfg.pick(0.3, 0.38)),
                rot(0.0, 0.0, rng.uniform(0.0, 180.0)),
            ),
            0.03,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 71;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-rr - 0.2, -rr - 0.2, -0.8), v(rr + 0.2, rr + 0.2, 31.0), cfg.vox(0.08));
    // parts that must not melt into what is already there
    let merge = |f: &mut Field, ops: Vec<Op>| {
        let mut q = f.like();
        q.apply_ops(&ops);
        f.merge(&q);
    };
    f.add(plank_floor(seed, r_top - 0.2), 0.0);
    merge(&mut f, [litter_ops(cfg), tray_ops(cfg), tub_ops(cfg), flask_ops()].into_iter().flatten().collect());
    merge(&mut f, [robe_ops(cfg), arm_ops(cfg, -1.0), arm_ops(cfg, 1.0)].into_iter().flatten().collect());
    let mut q = f.like();
    let [mut mass, features] = face_ops(cfg);
    let [m2, maw] = maw_ops(cfg);
    mass.extend(m2);
    mass.extend(cap_ops(cfg));
    q.apply_ops(&mass);
    q.map(|_, d| d.min(1.5));
    q.blur(0.05 / f.h);
    q.map(|_, d| if d > 1.3 { 9.0 } else { d });
    q.apply_ops(&[pins_ops(cfg), hair_ops(cfg), features, maw].into_iter().flatten().collect::<Vec<_>>());
    f.merge(&q);
    let mut rice = onigiri(cfg, *FEED, HEAD.r, 1.2, 8);
    rice.extend(onigiri(cfg, STOLEN, rot(-12.0, 10.0, 25.0), 1.2, 9));
    let hand = |s: f64, d: V3, palm: V3, thumb: V3, fan: f64, curl: [f64; 4]| long_hand(cfg, WR[s], d, palm, thumb, fan, curl);
    let mut right = sticks_ops(cfg);
    right.extend(hand(-1.0, v(0.42, -0.4, 0.75), v(0.8, 0.1, -0.5), v(0.3, -1.0, 0.3), 5.0, [38.0, 42.0, 48.0, 52.0]));
    let left = hand(1.0, v(-0.8, -0.62, 0.08), v(0.0, 0.0, 1.0), v(0.3, -1.0, 0.2), 13.0, [14.0, 12.0, 14.0, 20.0]);
    for ops in [rice, fish_ops(cfg), bowl_ops(cfg), right, left] {
        merge(&mut f, ops);
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.12);
    }
    f.floor(-0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < 2.0 { r_top - 0.2 } else { rr - 0.15 })));
    f.fill_voids();
    f.map(|_, d| if d.abs() < 1e-3 { 1e-3 } else { d }); // no surface exactly through a grid point
    let top = HEAD.p(v(0.0, 0.35, 3.4))[2];
    let mut m = f.to_solid()?.translate(0.0, 0.0, hh);
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008);
    }
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(largest(base.union(&m)), &[("top", top)])
}
