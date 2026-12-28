//! Nopperabo, Medium, 25 mm base: the faceless ghost of Japanese folklore, who appears to a lone night traveller as
//! an ordinary person. In Lafcadio Hearn's telling a man flees one to the lantern of a soba seller, who asks "was it
//! anything like this?", wipes his own face, and it is as smooth as an egg.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, smoothstep, v, Pair, M3, V3};
use crate::kits::human::Pchip;
use crate::kits::monster::loft::{row, Loft};
use crate::kits::thin_arms::sleeve;
use crate::kits::{loft, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const HEAD: V3 = v(0.15, -2.75, 19.0);
static HROT: LazyLock<M3> = LazyLock::new(|| rot(9.0, 9.0, 8.0));
const HS: f64 = 1.16;
const SH: Pair<V3> = Pair([v(-2.35, -0.6, 15.9), v(2.3, -0.75, 16.2)]);
const EL: Pair<V3> = Pair([v(-5.0, -1.9, 13.6), v(5.2, -1.7, 14.2)]);
const WR: Pair<V3> = Pair([v(-4.5, -5.2, 15.3), v(5.0, -3.9, 17.4)]);
const HEM: f64 = 2.7;
/// `cord`, never thinner than 1.05 mm on FDM.
fn tube(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    let cfg = *cfg;
    loft::cord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.53))).collect::<Vec<_>>())
}

/// Wrapped skirt from the sash to the shins: the left panel lies over the right one, and its edge swings open over the
/// leading right leg. Folds run from the left hip toward the hem.
fn skirt(hh: f64) -> impl Prim {
    let zs = [2.7, 4.2, 6.2, 8.4, 10.0, 11.2];
    let n1 = Noise3::new(1.7, 31);
    let at = move |zz: f64, vv: &[f64]| Pchip::new(zs.to_vec(), vv.to_vec()).at(zz.clamp(2.7, 11.2));
    let fn_ = move |p: V3| {
        let (xx, yy, zz) = (p[0], p[1], p[2] - hh);
        let x = xx - at(zz, &[-0.1, -0.1, -0.05, 0.0, 0.0, 0.0]);
        let y = yy - at(zz, &[0.75, 0.75, 0.85, 1.0, 1.0, 0.75]);
        let th = x.atan2(-y);
        let (a, b) = (at(zz, &[3.0, 2.85, 2.75, 2.7, 2.35, 2.05]), at(zz, &[2.95, 2.6, 2.25, 2.05, 1.85, 1.6]));
        let rr = 1.0 / ((th.sin() / a).powi(2) + (th.cos() / b).powi(2)).sqrt();
        let lead = (-((th + 0.62) / 0.5).powi(2)).exp(); // leading thigh, knee and shin
        let rr = rr + lead * at(zz, &[1.0, 1.05, 1.0, 0.6, 0.15, 0.0]);
        let trail = (-((th - 2.5) / 0.5).powi(2)).exp();
        let rr = rr + trail * at(zz, &[0.9, 0.7, 0.4, 0.15, 0.1, 0.0]);
        let edge = at(zz, &[0.12, -0.12, -0.34, -0.42, -0.4, -0.35]); // where the upper panel ends
        let g = th - edge;
        let over = smoothstep(-0.05, 0.05, g) * smoothstep(2.6, 0.6, g);
        let rr = rr + 0.42 * over;
        // its hemmed border
        let rr = rr + 0.16 * (-((g - 0.13) / 0.09).powi(2)).exp() - 0.12 * (-((g - 0.3) / 0.06).powi(2)).exp();
        let f = 7.0 * th + 0.55 * (zz - 2.7) + 1.1 * (2.0 * th).sin() + 0.6 * n1.at(v(xx, yy, zz * 0.4));
        let amp = at(zz, &[0.52, 0.48, 0.38, 0.27, 0.18, 0.1]) * (1.0 - 0.75 * lead) * smoothstep(0.35, 0.7, g.abs());
        let rr = rr + amp * (1.1 - 2.0 * ((0.5 * f).sin().powi(2) + 0.07).sqrt());
        let hem = HEM + 0.45 * (th * 2.0 + 0.6).sin() + 0.5 * (-(g / 0.35).powi(2)).exp();
        0.72 * (x.hypot(y) - rr).max((zz - 11.1).max(hem - zz))
    };
    Func(fn_, v(-4.9, -4.4, hh + 1.6), v(4.9, 5.4, hh + 11.3))
}

fn body_ops(hh: f64) -> Vec<Op> {
    let n1 = Noise3::new(0.9, 5);
    let drape = move |p: V3| {
        // blousing over the sash, pulled toward the raised arm
        let z = p[2] - hh;
        let th = p[0].atan2(-(p[1] - 0.2));
        let g = interp(z, &[11.0, 12.2, 14.0, 16.0], &[0.3, 0.27, 0.17, 0.03]);
        g * (2.0
            * ((4.5 * th + 0.8 * (2.0 * th).sin() + 0.35 * (z - 11.0) * th.sin() + 0.5 * n1.at(v(p[0], p[1], p[2] * 0.4)))
                .sin()
                .powi(2)
                + 0.05)
                .sqrt()
            - 1.0)
            + 0.05 * n1.at(v(p[0], p[1], p[2] * 0.6))
    };
    let t = Loft::new(
        &[
            row(v(0.0, 0.75, 10.4) + v(0.0, 0.0, hh), 2.05, 1.65, 1.6),
            row(v(0.0, 0.65, 11.7) + v(0.0, 0.0, hh), 2.15, 1.75, 1.7),
            row(v(0.0, 0.25, 13.3) + v(0.0, 0.0, hh), 2.3, 1.7, 1.75),
            row(v(0.0, -0.35, 14.9) + v(0.0, 0.0, hh), 2.4, 1.55, 1.6),
            row(v(0.0, -0.75, 16.0) + v(0.0, 0.0, hh), 1.95, 1.15, 1.15),
            row(v(0.0, -1.0, 16.6) + v(0.0, 0.0, hh), 1.1, 0.85, 0.85),
        ],
        Some(v(0.0, -1.0, 0.0)),
        20,
    );
    let mut ops = vec![add(skirt(hh), 0.0), add(Displace(t, drape, 0.4), 0.12)];
    for s in [-1.0, 1.0] {
        ops.push(add(
            loft::cord(
                &[v(s * 0.6, -0.55, 16.5) + v(0.0, 0.0, hh), v(s * 1.6, -0.6, 16.3) + v(0.0, 0.0, hh), SH[s] + v(0.0, 0.0, hh)],
                &[0.85, 0.95, 0.95],
            ),
            0.5,
        ));
    }
    // craned neck, its two cords
    ops.push(add(
        loft::cord(
            &[
                v(0.0, -0.8, 15.9) + v(0.0, 0.0, hh),
                v(0.02, -1.45, 17.0) + v(0.0, 0.0, hh),
                v(0.08, -2.1, 18.1) + v(0.0, 0.0, hh),
            ],
            &[1.0, 0.82, 0.85],
        ),
        0.3,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(
            loft::cord(
                &[
                    v(s * 0.2, -1.95, 16.0) + v(0.0, 0.0, hh),
                    v(s * 0.55, -2.15, 17.0) + v(0.0, 0.0, hh),
                    v(s * 0.95, -2.2, 18.1) + v(0.0, 0.0, hh),
                ],
                &[0.15, 0.2, 0.18],
            ),
            0.15,
        ));
    }
    ops
}

/// Sash over the wrapped kimono, knotted behind.
fn sash_ops(hh: f64) -> Vec<Op> {
    let sash = move |p: V3| {
        // flat band, two turns showing as steps
        let z = p[2] - hh - 10.9 - 0.06 * p[0] - 0.1 * p[0].atan2(-(p[1] - 0.82)).cos();
        let (x, y) = (p[0] / 2.42, (p[1] - 0.76) / 2.2);
        let k = x.hypot(y);
        let d = (k - 1.0) * 2.2
            + 0.13 * (-((z + 0.28) / 0.09).powi(2)).exp()
            + 0.13 * (-((z - 0.42) / 0.09).powi(2)).exp()
            + 0.05 * (5.0 * x.atan2(-y) + 2.0 * z).sin();
        let q = z.abs() - 0.95;
        d.max(q).min(0.0) + (d + 0.15).max(0.0).hypot((q + 0.15).max(0.0))
            - 0.15 * (if d.max(q) + 0.15 > 0.0 { 1.0 } else { 0.0 })
    };
    let mut ops = vec![add(Func(sash, v(-2.7, -1.5, hh + 9.5), v(2.7, 3.2, hh + 12.3)), 0.04)];
    let k = v(0.35, 2.95, 11.0) + v(0.0, 0.0, hh); // shell knot behind, one end up, one hanging
    ops.push(add(Ellipsoid(k, v(0.75, 0.5, 0.62), rot(0.0, 25.0, 0.0)), 0.1));
    ops.push(add(
        Loft::new(
            &[
                row(k, 0.36, 0.45, 0.45),
                row(k + v(0.95, 0.25, 0.75), 0.38, 0.75, 0.75),
                row(k + v(1.7, 0.3, 1.0), 0.38, 0.8, 0.8),
            ],
            Some(v(-0.4, 0.0, 1.0)),
            8,
        )
        .blade(0.0),
        0.08,
    ));
    ops.push(add(
        Loft::new(
            &[
                row(k, 0.36, 0.4, 0.4),
                row(k + v(-0.5, 0.35, -1.0), 0.38, 0.6, 0.6),
                row(k + v(-0.75, 0.4, -2.6), 0.38, 0.75, 0.75),
            ],
            Some(v(1.0, 0.0, 0.0)),
            8,
        )
        .blade(0.0),
        0.08,
    ));
    ops
}

/// V of bare chest between two crossing collar bands laid on the torso; f holds the body.
fn collar(cfg: &Cfg, f: &Field, hh: f64) -> Vec<Op> {
    let mut out = Vec::new();
    let on = |x: f64, z: f64, off: f64| {
        // point on the front of the chest
        let o = v(x, 0.2 - 0.045 * (z - 11.0).powf(1.5), z) + v(0.0, 0.0, hh);
        let p = f.surface_point(o, v(0.12 * x, -1.0, 0.1), 40.0);
        p.map_or(o + v(0.0, -1.6, 0.0), |p| p) + v(0.0, -off, 0.0)
    };
    for [s, off] in [[-1.0, 0.0], [1.0, 0.16]] {
        // his left band lies on top
        let mut pts = vec![
            v(-s * 0.15, 0.3, 16.95) + v(0.0, 0.0, hh),
            v(s * 0.65, 0.2, 17.05) + v(0.0, 0.0, hh),
            v(s * 1.05, -0.35, 17.1) + v(0.0, 0.0, hh),
            v(s * 1.35, -1.35, 16.45) + v(0.0, 0.0, hh),
        ];
        // sinks behind the sash
        let run = [v(1.12, 15.4, 0.0), v(0.62, 14.2, 0.0), v(0.0, 13.1, 0.0), v(-0.7, 12.0, -0.25), v(-1.05, 11.2, -0.55)];
        // the lower one ends under the upper panel
        pts.extend(
            (if s > 0.0 { &run[..] } else { &run[..3] })
                .iter()
                .copied()
                .map(|V3([x, z, o])| on(s * x, z, off + o))
                .collect::<Vec<_>>(),
        );
        out.push(add(
            Loft::new(
                &pts.iter().copied().map(|p| row(p, cfg.pick(0.24, 0.36), 0.5, 0.5)).collect::<Vec<_>>(),
                Some(v(s * 0.8, 0.0, 0.6)),
                26,
            )
            .blade(0.0),
            0.03,
        ));
    }
    let chest = vec![sub(
        Loft::new(
            &[
                row(on(0.0, 16.0, 0.35), 0.5, 0.45, 0.45),
                row(on(0.0, 15.0, 0.3), 0.42, 0.4, 0.4),
                row(on(0.0, 14.1, 0.25), 0.1, 0.3, 0.3),
            ],
            Some(v(0.0, -1.0, 0.0)),
            8,
        ),
        0.15,
    )];
    [chest, out].into_iter().flatten().collect::<Vec<_>>()
}

/// Bare shins and feet on geta: the right one leads, the left heel is lifted.
fn leg_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for (s, an, yaw, pitch) in [(-1.0, v(-1.75, -1.75, 2.6), -8.0, 0.0), (1.0, v(1.25, 2.1, 2.95), 14.0, 10.0)] {
        let mm = rot(pitch, 0.0, yaw);
        let ll = Local { c: v(an[0], an[1], an[2] - 1.1) + v(0.0, 0.0, hh), r: mm, s: 1.0 };
        ops.push(add(
            tube(
                cfg,
                &[
                    an + v(0.15 * -s, if s < 0.0 { 0.9 } else { -0.6 }, 3.4) + v(0.0, 0.0, hh),
                    an + v(0.0, 0.35, 1.4) + v(0.0, 0.0, hh),
                    ll.p(v(0.0, 0.35, 0.8)),
                ],
                &[0.7, 0.66, 0.55],
            ),
            0.1,
        ));
        ops.push(add(ll.ell(v(0.0, 0.45, 0.35), v(0.58, 0.7, 0.5), M3::ID), 0.3));
        ops.push(add(ll.ell(v(0.0, -0.75, 0.3), v(0.62, 1.25, 0.42), M3::ID), 0.3));
        ops.push(add(ll.cone(v(0.0, 0.3, 0.75), v(0.0, -0.9, 0.42), 0.45, 0.36), 0.3));
        for i in 0..5 {
            // toes, the big one inside
            let x = -s * (0.52 - 0.27 * i as f64);
            ops.push(add(
                ll.ell(v(x, -1.75 + 0.1 * i as f64, 0.22), v(if i > 0 { 0.21 } else { 0.27 }, 0.34, 0.25), M3::ID),
                0.04,
            ));
        }
        // geta: sole and two teeth
        ops.push(add(ll.cuboid(v(0.0, -0.45, -0.28), v(0.98, 2.05, cfg.pick(0.34, 0.5)), 0.12, M3::ID), 0.04));
        for y in [-1.15, 0.65] {
            ops.push(add(ll.cuboid(v(0.0, y, -0.95), v(0.9, cfg.pick(0.42, 0.56), 0.75), 0.06, M3::ID), 0.03));
        }
        for x in [-1.0, 1.0] {
            // thong
            ops.push(add(
                ll.cone(v(-s * 0.26, -1.55, 0.42), v(x * 0.72, -0.1, 0.22), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)),
                0.04,
            ));
        }
    }
    ops
}

fn finger(q: &[V3], r: f64) -> impl Prim {
    loft::cord(q, &[[vec![r + 0.05], vec![r + 0.03; q.len() - 2]].concat(), vec![r]].concat())
}

/// Sleeved arm with the square kimono sleeve hanging from it. Returns ops.
fn arm_ops(cfg: &Cfg, hh: f64, s: f64) -> Vec<Op> {
    let (sh, el, wr) = (SH[s] + v(0.0, 0.0, hh), EL[s] + v(0.0, 0.0, hh), WR[s] + v(0.0, 0.0, hh));
    let d = (wr - el).unit();
    let fold = Noise3::new(0.8, if s > 0.0 { 91 } else { 89 });
    let mut ops = vec![
        add(sleeve(sh, el, 1.12, 1.0, 0.14, 1.2, 1.0 + s), 0.4),
        add(Sphere(el, 0.95), 0.25),
        add(tube(cfg, &[el, el * 0.5 + wr * 0.5, wr], &[0.75, 0.7, 0.5]), 0.1),
    ];
    if s < 0.0 {
        // forearm held out: the sleeve hangs from its whole length
        let rows = vec![[-0.05, 0.85, 0.95, 1.3], [0.2, 0.95, 0.95, 3.3], [0.5, 1.0, 0.95, 3.9], [0.72, 1.0, 0.95, 4.0]];
        let pt = |u: f64, z: f64| el * (1.0 - u) + wr * u - v(0.0, 0.0, z);
        let ww = cfg.pick(0.85, 0.5);
        let ll = Loft::new(
            &rows.iter().copied().map(|[u, a, b, c]| row(pt(u, 0.0), a, b, c)).collect::<Vec<_>>(),
            Some(v(0.0, 0.0, 1.0)),
            16,
        )
        .cap(0.22);
        let mouth = Loft::new(
            &[[0.5, 0.25, 0.3, 1.6], [0.72, 0.42, 0.4, 2.9], [1.05, 0.46, 0.45, 3.1]]
                .into_iter()
                .map(|[u, a, b, c]| row(pt(u, 0.1), a * ww, b * ww, c * (0.4 + 0.6 * ww)))
                .collect::<Vec<_>>(),
            Some(v(0.0, 0.0, 1.0)),
            12,
        )
        .cap(0.3);
        let w = move |p: V3| {
            0.17 * (4.3 * ((p[0] - el[0]) * d[0] + (p[1] - el[1]) * d[1])
                + 0.3 * (p[2] - el[2])
                + 1.3 * fold.at(v(p[0], p[1], p[2] * 0.6)))
            .sin()
                * smoothstep(el[2] + 0.4, el[2] - 1.2, p[2])
        };
        ops.push(add(Displace(ll, w, 0.2), 0.15));
        ops.push(sub(mouth, 0.1));
        ops.push(add(tube(cfg, &[el + d * 0.4, wr], &[0.66, 0.5]), 0.05));
    } else {
        // forearm raised: the sleeve has slid to the elbow and hangs from there
        let a = el * 0.5 + wr * 0.5;
        let ll = Loft::new(
            &[
                row(a, 0.85, 0.82, 0.85),
                row(el, 1.1, 1.0, 1.05),
                row(el + v(0.15, 0.2, -1.5), 1.45, 0.95, 0.95),
                row(el + v(0.2, 0.4, -3.1), 1.7, 0.85, 0.85),
                row(el + v(0.2, 0.5, -4.1), 1.75, 0.8, 0.8),
            ],
            Some(v(1.0, 0.25, 0.1)),
            18,
        )
        .cap(0.6);
        let w = move |p: V3| {
            0.19 * (4.0 * (p[1] * 0.95 - p[0] * 0.3) + 0.35 * (p[2] - el[2]) + 1.2 * fold.at(v(p[0], p[1], p[2] * 0.5))).sin()
                * smoothstep(el[2] + 0.4, el[2] - 1.0, p[2])
        };
        ops.push(add(Displace(ll, w, 0.22), 0.2));
        ops.push(add(Ring(a + d * 0.05, d.unit(), 0.74, 0.17), 0.3)); // rolled cuff
    }
    ops
}

/// Paper lantern on a short stick in his raised left fist.
fn lantern_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let wr = WR[1.0] + v(0.0, 0.0, hh);
    let c = wr + (wr - (EL[1.0] + v(0.0, 0.0, hh))).unit() * 0.95;
    let ax = v(0.12, -1.0, 0.16).unit();
    let (body, det) = pose::fist(cfg, c, ax, v(0.75, 0.1, 0.5), 0.86);
    let r = cfg.r_feature(0.34);
    let tip = c + ax * 2.9;
    let mut ops = [body, vec![add(Cone(c - ax * 1.4, tip, r, r), 0.05)], det].into_iter().flatten().collect::<Vec<_>>();
    let lc = tip + v(0.0, 0.0, -3.4);
    ops.push(add(Cone(tip, lc + v(0.0, 0.0, 2.0), r, 1.3 * r), 0.15));
    ops.push(add(Sphere(tip, r * 1.25), 0.05));
    let paper = {
        let cfg = *cfg;
        move |at: V3| {
            // bellied paper over bamboo hoops
            let t = (at[2] - lc[2]) / 1.9;
            let rr = (at[0] - lc[0]).hypot(at[1] - lc[1]);
            let p = cfg.pick(0.56, 0.95);
            // paper drawn in between the hoops
            let hoop = -0.13 * (-((modulo((at[2] - lc[2]) / p, 1.0) - 0.5) / 0.17).powi(2)).exp();
            0.8 * (rr - 1.62 * (1.0 - 0.42 * t.abs().min(1.1).powf(2.6)) - hoop).max((at[2] - lc[2]).abs() - 1.95)
        }
    };
    ops.push(add(Func(paper, lc - v(1.9, 1.9, 2.0), lc + v(1.9, 1.9, 2.0)), 0.0));
    for z in [-2.05, 2.05] {
        // lacquered rims
        ops.push(add(
            Func(
                move |p: V3| ((p[0] - lc[0]).hypot(p[1] - lc[1]) - 1.08).max((p[2] - lc[2] - z).abs() - 0.27),
                lc + v(-1.1, -1.1, z - 0.3),
                lc + v(1.1, 1.1, z + 0.3),
            ),
            0.03,
        ));
    }
    ops
}

/// Right hand drawn down off the head, the wiped-off face hanging from its fingers. Returns (hand, face).
fn face_hand_ops(cfg: &Cfg, hh: f64) -> [Vec<Op>; 2] {
    let wr = WR[-1.0] + v(0.0, 0.0, hh);
    let d = v(0.22, -1.0, -0.1).unit();
    let sd = v(0.0, 0.0, 1.0).cross(d).unit(); // toward his left: the thumb side
    let up = d.cross(sd);
    let r = cfg.pick(0.31, 0.5);
    let mut hand = vec![
        add(Ellipsoid(wr + d * 0.75, v(0.72, 0.42, 0.95), M3([sd, up, d])), 0.2),
        add(tube(cfg, &[wr - d * 0.4, wr + d * 0.4], &[0.5, 0.5]), 0.2),
    ];
    for (i, ll) in [0.95, 1.05, 1.0, 0.84].into_iter().enumerate() {
        let x = 0.4 * (1.5 - i as f64);
        let q = vec![
            wr + d * 0.8 + sd * x * 0.8 + up * 0.05,
            wr + d * 1.55 + sd * x + up * 0.2,
            wr + d * (1.6 + 0.75 * ll) + sd * x * 1.1 - up * 0.12,
            wr + d * (1.65 + 0.85 * ll) + sd * x * 1.1 - up * (0.4 + 0.5 * ll),
        ];
        hand.push(add(finger(&q, r), 0.05));
    }
    hand.push(add(
        finger(
            &[
                wr + d * 0.35 + sd * 0.4,
                wr + d * 0.9 + sd * 0.95 - up * 0.2,
                wr + d * 1.55 + sd * 0.95 - up * 0.5,
                wr + d * 2.0 + sd * 0.65 - up * 0.75,
            ],
            r + 0.02,
        ),
        0.12,
    ));
    // the face: a slack mask, stretched long, bunched where the fingers pinch it
    let mm = rot(-4.0, 5.0, 10.0);
    let c = wr + d * 1.95 - up * 2.95 + sd * 0.05;
    let pp = Local { c: c, r: mm, s: 1.12 };
    let mut face = vec![
        add(pp.ell(v(0.0, 0.1, 0.0), v(1.3, 0.72, 1.85), M3::ID), 0.0),
        sub(pp.ell(v(0.0, 0.85, -0.1), v(1.0, cfg.pick(0.72, 0.5), 1.5), M3::ID), 0.1),
        add(pp.ell(v(0.0, 0.05, 1.7), v(0.85, 0.42, 0.75), M3::ID), 0.4),
    ];
    for x in [-0.5, 0.0, 0.5] {
        // pinched folds
        face.push(add(pp.cone(v(x * 0.7, -0.15, 2.35), v(x * 1.3, -0.5, 1.2), 0.2, 0.13), 0.12));
    }
    for s in [-1.0, 1.0] {
        // sagging brow bag under the eye
        face.push(add(pp.cone(v(s * 0.18, -0.62, 0.98), v(s * 0.95, -0.36, 0.72), 0.17, 0.13), 0.14));
        face.push(sub(pp.ell(v(s * 0.53, -0.62, 0.42), v(0.33, 0.55, 0.2), rot(0.0, s * 16.0, 0.0)), 0.06));
        face.push(add(pp.cone(v(s * 0.62, -0.5, -0.02), v(s * 0.66, -0.42, -0.6), 0.16, 0.1), 0.15));
        face.push(sub(pp.cone(v(s * 0.34, -0.72, -0.35), v(s * 0.66, -0.5, -0.95), 0.07, 0.08), 0.1));
    }
    face.push(add(pp.cone(v(0.0, -0.62, 0.65), v(0.0, -0.82, -0.12), 0.15, 0.22), 0.14));
    face.push(add(pp.ell(v(0.0, -0.76, -0.2), v(0.36, 0.22, 0.15), M3::ID), 0.1));
    face.push(add(pp.ell(v(0.02, -0.42, -0.95), v(0.56, 0.3, 0.52), M3::ID), 0.12));
    face.push(sub(pp.ell(v(0.02, -0.75, -0.95), v(0.32, 0.6, 0.31), M3::ID), 0.07));
    if !cfg.fdm {
        face.push(add(pp.cone(v(-0.45, 0.05, -1.55), v(-0.5, 0.05, -2.2), 0.32, 0.29), 0.2));
        // it runs like wax
    }
    face.push(add(pp.cone(v(0.3, 0.05, -1.6), v(0.32, 0.05, -2.6), cfg.pick(0.36, 0.48), cfg.pick(0.3, 0.46)), 0.25));
    [hand, face]
}

/// A head with everything but a face. Local frame: faces -Y, z up, origin in the middle of the skull.
fn head_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let ll = Local { c: HEAD + v(0.0, 0.0, hh), r: *HROT, s: HS };
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.2, 0.45), v(1.36, 1.58, 1.45), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.4, -0.65), v(1.1, 1.12, 1.4), M3::ID), 0.6),
        add(ll.ell(v(0.0, -0.85, -1.7), v(0.6, 0.55, 0.42), M3::ID), 0.6),
    ];
    for s in [-1.0, 1.0] {
        // the dent where an eye should be
        ops.push(sub(ll.ell(v(s * 0.55, -1.95, 0.05), v(0.5, 0.55, 0.42), M3::ID), 0.45));
        ops.push(add(ll.ell(v(s * 1.44, 0.05, -0.2), v(cfg.pick(0.34, 0.38), 0.5, 0.72), rot(14.0, 0.0, s * 24.0)), 0.08));
        ops.push(sub(ll.ell(v(s * 1.7, -0.14, -0.1), v(0.16, 0.2, 0.36), rot(14.0, 0.0, s * 24.0)), 0.06));
        ops.push(add(ll.ell(v(s * 1.38, -0.12, -0.8), v(0.19, 0.24, 0.24), M3::ID), 0.2));
    }
    let e = v(0.0, 0.75, 1.55).unit(); // where the hair is gathered, from the middle of the skull
    let hair = move |p: V3| {
        let V3([x, y, z]) = HROT.inv(p - ll.c) / HS;
        let k0 = ((x / 1.52).powi(2) + ((y - 0.3) / 1.68).powi(2) + ((z - 0.42) / 1.58).powi(2)).sqrt();
        let (py, pz) = (y - 0.3, z - 0.42);
        let ph = x.atan2(e[1] * pz - e[2] * py); // strands run round the skull from the knot
        let off = x.hypot(e[1] * pz - e[2] * py);
        let comb = 0.08 * (18.0 * ph).sin() * smoothstep(0.35, 0.8, off);
        let d = (k0 - 1.0) * 1.5 + comb;
        let pate = 0.86 - (x.powi(2) + ((y - -0.2).max(0.0) * 0.85).powi(2)).sqrt(); // shaved from the brow to the knot
        let pate = if z > 0.2 { pate } else { -1.0 };
        let brow = -(y + 0.62 - 1.15 * smoothstep(0.75, 0.3, z)); // temple line, running back over and behind the ear
        let nape = -1.25 - z;
        HS * 0.8 * d.max(pate).max(brow.max(nape))
    };
    ops.push(add(Func(hair, ll.c - V3::splat(2.6), ll.c + V3::splat(2.6)), 0.04));
    ops.push(add(
        loft::cord(
            &[v(0.0, 1.05, 1.5), v(0.0, 1.3, 2.1), v(0.0, 1.05, 2.5), v(0.0, 0.4, 2.3), v(0.0, -0.35, 1.93)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[0.42, 0.36, 0.42, 0.45, 0.33].into_iter().map(|r| r * HS).collect::<Vec<_>>(),
        ),
        0.1,
    ));
    ops.push(add(
        loft::cord(
            &linspace(0.0, 2.0 * PI, 9)
                .map(|q| ll.p(v(0.44 * q.cos(), 1.27 + 0.42 * q.sin(), 2.02 + 0.1 * q.sin())))
                .collect::<Vec<_>>(),
            &vec![0.17; 9],
        ),
        0.03,
    ));
    ops
}

fn stall_ops(cfg: &Cfg, hhh: f64) -> Vec<Op> {
    let ll = Local { c: v(-5.3, 5.6, hhh), r: rot(0.0, 0.0, -24.0), s: 1.0 };
    let mut ops = vec![
        add(ll.cuboid(v(0.0, 0.0, 0.1), v(2.75, 1.9, 0.55), 0.08, M3::ID), 0.0),
        add(ll.cuboid(v(0.0, 0.0, 3.4), v(2.5, 1.65, 3.3), 0.08, M3::ID), 0.0),
        add(ll.cuboid(v(0.0, 0.0, 6.75), v(2.8, 1.95, 0.36), 0.08, M3::ID), 0.03),
    ];
    for side in [-1.0, 1.0] {
        // drawers front and back
        for [z, hh] in [[1.7, cfg.pick(0.68, 0.6)], [3.65, cfg.pick(0.68, 0.6)], [5.45, cfg.pick(0.6, 0.55)]] {
            for x in (if z < 5.0 { &[-1.17, 1.17][..] } else { &[0.0][..] }).iter().copied() {
                let w = if z < 5.0 { cfg.pick(0.88, 0.8) } else { 2.05 };
                ops.push(sub(ll.cuboid(v(x, side * 1.75, z), v(w, 0.3, hh), 0.05, M3::ID), 0.02));
                ops.push(add(
                    ll.cuboid(v(x, side * 1.45, z), v(w - cfg.pick(0.2, 0.0), 0.3, hh - cfg.pick(0.2, 0.0)), 0.08, M3::ID),
                    0.02,
                ));
                ops.push(add(ll.ell(v(x, side * 1.8, z), v(0.32, 0.28, 0.28), M3::ID), 0.05));
            }
        }
    }
    let p = cfg.pick(0.36, 0.55);
    for x in [-1.0, 1.0] {
        ops.push(add(ll.cuboid(v(x * 2.3, 0.0, 9.6), v(p, p, 3.2), 0.06, M3::ID), 0.03));
        ops.push(add(ll.cuboid(v(x * 2.3, 0.0, 12.5), v(p, 1.7, p), 0.05, M3::ID), 0.04));
        ops.push(add(ll.cone(v(x * 2.3, 1.1, 7.0), v(x * 2.3, 0.1, 9.0), cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    }
    let rr = Local { c: ll.p(v(0.0, 0.0, 13.1)), r: ll.r * rot(12.0, 0.0, 0.0), s: 1.0 }; // plank roof, sloping forward
    for i in 0..5 {
        ops.push(add(rr.cuboid(v(-2.56 + 1.28 * i as f64, 0.0, 0.04 * (i % 2) as f64), v(0.66, 2.5, 0.38), 0.07, M3::ID), 0.0));
    }
    for y in [-1.6, 1.6] {
        ops.push(add(rr.cuboid(v(0.0, y, 0.45), v(3.3, 0.3, 0.28), 0.08, M3::ID), 0.03));
    }
    let n = Noise3::new(0.9, 77);
    for (i, x) in [-1.15, 1.15].into_iter().enumerate() {
        // split curtain under the front of the roof
        let value = n.clone();
        let w = move |p: V3| 0.16 * (3.4 * (p[0] - ll.c[0]) + 0.8 * value.at(p)).sin();
        ops.push(add(
            Displace(ll.cuboid(v(x, -1.25, 11.4 - 0.12 * i as f64), v(1.02, cfg.pick(0.44, 0.64), 1.35), 0.12, M3::ID), w, 0.2),
            0.04,
        ));
    }
    ops.push(add(ll.cuboid(v(0.0, -1.25, 12.55), v(2.7, 0.42, 0.36), 0.1, M3::ID), 0.05));
    // pot with its lid ajar on the counter, bowls stacked beside it
    ops.push(add(ll.ell(v(0.95, 0.1, 7.75), v(1.05, 1.05, 0.85), M3::ID), 0.05));
    ops.push(add(ll.cone(v(0.95, 0.1, 8.42), v(0.95, 0.1, 8.5), 0.85, 0.8), 0.05));
    ops.push(add(ll.sphere(v(0.95, 0.1, 9.35), 0.36), 0.1));
    for i in 0..3 {
        ops.push(add(ll.ell(v(-1.05, -0.1, 7.35 + 0.42 * i as f64), v(0.82, 0.82, 0.32), M3::ID), 0.02));
    }
    ops
}

/// Hollow soba bowl on its foot: outer, foot, hollow. Local z is the open side.
fn bowl(cfg: &Cfg, c: V3, rr: M3, r: f64) -> Vec<Op> {
    let ll = Local { c: c, r: rr, s: 1.0 };
    let t = cfg.pick(0.34, 0.55);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = rr.inv(p - c);
        let rho = (x * x + y * y + z * z).sqrt();
        (rho - r).max(r - 2.0 * t - rho).max(z)
    };
    vec![
        add(Func(fn_, c - V3::splat(r), c + V3::splat(r)), 0.0),
        add(ll.cone(v(0.0, 0.0, -r + 0.05), v(0.0, 0.0, -r - 0.12), 0.75, 0.7), 0.05),
    ]
}

fn dropped_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let g = hh + 0.3;
    let c = v(5.3, -5.6, hh + 1.45);
    let mut ops = bowl(cfg, c, rot(68.0, 0.0, -41.0), 1.75);
    let o = v(-0.62, -0.72, 0.0).unit();
    let mut rng = Rng::new(8);
    let sd = v(-o[1], o[0], 0.0);
    let r = cfg.pick(0.31, 0.5);
    ops.push(add(Ellipsoid(c + o * 0.5 + v(0.0, 0.0, -1.0), v(1.2, 0.9, 0.55), M3::ID), 0.1));
    let n = cfg.pick(8.0, 5.0);
    for i in 0..n as usize {
        // noodles sliding out over the stones in loose waves
        let x = 2.0 * i as f64 / (n - 1.0) - 1.0;
        let mut q = vec![
            c + sd * x * 0.7 + v(0.0, 0.0, -0.55 + 0.5 * (1.0 - x * x)) - o * 0.5,
            c + sd * x * 0.95 + o * 0.7 + v(0.0, 0.0, -0.75),
        ];
        let (ph, ll) = (rng.uniform(0.0, 6.28), rng.uniform(3.0, 4.6));
        for u in linspace(0.0, 1.0, 6) {
            let p = c + o * (1.4 + ll * u) + sd * (x * (1.25 + 1.0 * u) + 0.42 * (ph + 5.5 * u).sin());
            q.push(v(p[0], p[1], g + 0.1 + 0.2 * (i % 2) as f64 * (1.0 - u)));
        }
        ops.push(add(loft::cord(&q, &vec![r; q.len()]), 0.02));
    }
    for [a, b] in [[[7.6, -5.4], [9.9, -2.6]], [[8.2, -6.0], [10.3, -3.7]]] {
        // chopsticks
        ops.push(add(Cone(v(a[0], a[1], g + 0.2), v(b[0], b[1], g + 0.2), cfg.pick(0.3, 0.52), cfg.pick(0.34, 0.52)), 0.02));
    }
    let ll = Local { c: v(-6.0, -6.7, g + 0.25), r: rot(6.0, 0.0, -38.0), s: 1.0 }; // sandal the traveller ran out of
    ops.push(add(ll.ell(v(0.0, 0.75, 0.0), v(0.85, 1.25, 0.36), M3::ID), 0.0));
    ops.push(add(ll.ell(v(0.0, -0.7, 0.0), v(0.98, 1.3, 0.36), M3::ID), 0.35));
    for x in [-1.0, 1.0] {
        ops.push(add(
            loft::cord(
                &[ll.p(v(0.0, -1.2, 0.28)), ll.p(v(x * 0.45, -0.5, 0.62)), ll.p(v(x * 0.8, 0.35, 0.2))],
                &vec![cfg.pick(0.33, 0.55); 3],
            ),
            0.05,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1212;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-rr - 0.2, -rr - 0.2, hh - 0.8), v(rr + 0.2, rr + 0.2, hh + 23.2), cfg.vox(0.08));
    f.apply_ops(&stall_ops(cfg, hh));
    f.apply_ops(&dropped_ops(cfg, hh));
    let mut g = f.like(); // the man
    g.apply_ops(&body_ops(hh));
    g.apply_ops(&collar(cfg, &g, hh));
    g.apply_ops(&sash_ops(hh));
    f.merge(&g);
    let [hand, face] = face_hand_ops(cfg, hh);
    for ops in [leg_ops(cfg, hh), head_ops(cfg, hh), face] {
        let mut g = f.like();
        g.apply_ops(&ops);
        f.merge(&g);
    }
    f.apply_ops(&arm_ops(cfg, hh, -1.0));
    f.apply_ops(&arm_ops(cfg, hh, 1.0));
    f.apply_ops(&hand);
    f.apply_ops(&lantern_ops(cfg, hh));
    if cfg.fdm {
        f.map(|_, d| d - 0.08); // thicker all over
    }
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 0.6 { r_top - 0.25 } else { rr - 0.15 })));
    f.fill_voids();
    f.map(|_, d| if d.abs() < 1e-3 { 1e-3 } else { d }); // no surface exactly through a grid point
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.006); // merge the flat runs of voxel facets, far below print resolution
    }
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let top = HEAD[2] + 2.75 * HS;
    figure(largest(base.union(&m)), &[("top", top)])
}
