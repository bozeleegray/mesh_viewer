//! La Llorona, Medium, 25 mm base: the Weeping Woman of Hispanic American (Latin American) folklore, a vengeful
//! ghost who roams near bodies of water mourning the children she drowned in the river; whoever hears her crying
//! suffers misfortune or death. She is caught here in the middle of her wail, wading after them against the current.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::edt::edt;
use crate::kits::human::Pchip;
use crate::kits::loft::{self, Loft};
use crate::kits::monster::num::Cells;
use crate::kits::parts::{Boulder, TwistSleeve, hull};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const WATER: f64 = 0.85;
const HEAD: V3 = v(-0.1, -1.75, 20.0);
static HROT: LazyLock<M3> = LazyLock::new(|| rot(-13.0, -7.0, -10.0));
const HS: f64 = 1.14;
static SH: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-2.05, -0.35, 16.75), v(1.95, -0.6, 16.6)]));
static EL: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-5.1, -1.3, 16.2), v(4.5, -2.5, 14.5)]));
static WR: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-3.5, -2.55, 18.6), v(5.0, -5.9, 15.6)]));
const TRAIN: f64 = 118.0_f64.to_radians();
const BOAT: [f64; 2] = [4.9, -7.9];

fn lift(q: V3, hh: f64) -> V3 {
    q + v(0.0, 0.0, hh)
}

/// `cord`, never thinner than 1.05 mm on FDM.
fn tube(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    let cfg = *cfg;
    loft::cord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.53))).collect::<Vec<_>>())
}

/// Flat strip of wet cloth through rows of (x, y, z, half width).
fn band(cfg: &Cfg, rows: &[(V3, f64)], side: V3) -> Loft {
    let t = cfg.pick(0.27, 0.4);
    Loft::new(&rows.iter().map(|&(q, w)| (q, t, w.max(t), w.max(t))).collect::<Vec<_>>(), side, 4 * rows.len()).blade(0.0)
}

/// Water running off a hem: a short neck and a hanging drop.
fn drip(cfg: &Cfg, q: V3, l: f64) -> Loft {
    let r = cfg.pick(0.31, 0.5);
    Loft::free(&[[0.4, 0.45], [-0.35 * l, r], [-l, 1.15 * r]].map(|[z, a]| (q + v(0.0, 0.0, z), a, a, a)), 8).cap(1.0)
}

/// Angle round her, 0 at the front, positive toward her left.
fn bearing(x: f64, y: f64) -> f64 {
    x.atan2(-y)
}

/// Solid skirt from the sash to the river: a flaring section with folds that wind down it and deepen to the hem.
fn skirt(hh: f64) -> impl Prim + 'static {
    let zs = [0.0, 1.2, 3.0, 6.0, 9.0, 11.0, 12.4, 13.3];
    let n1 = Noise3::new(1.6, 31);
    let row = |y: [f64; 8]| Pchip::new(zs.to_vec(), y.to_vec());
    let center_x = row([0.5, 0.4, 0.25, 0.1, 0.1, 0.15, 0.1, 0.05]);
    let center_y = row([1.5, 1.45, 1.4, 1.35, 1.2, 0.9, 0.6, 0.4]);
    let radius = row([5.0, 4.45, 3.85, 3.1, 2.75, 2.35, 1.72, 1.62]);
    let train = row([3.6, 2.5, 1.35, 0.5, 0.12, 0.0, 0.0, 0.0]);
    let depth = row([0.5, 0.48, 0.42, 0.3, 0.17, 0.1, 0.1, 0.06]);
    let fn_ = move |p: V3| {
        let zz = p[2] - hh;
        let z = zz.clamp(0.0, 13.3);
        let cx = center_x.at(z);
        let cy = center_y.at(z);
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (bearing(x, y), x.hypot(y));
        let rr = radius.at(z);
        let dt = modulo(th - TRAIN + PI, 2.0 * PI) - PI;
        let rr = rr + train.at(z) * (-(dt / 0.62).powi(2)).exp();
        let rr = rr * (1.0 - (if zz > 0.0 { 0.1 * th.cos().powi(2) } else { 0.0 }));
        // the forward thigh and knee under the wet cloth
        let knee = (-((th + 0.42) / 0.55).powi(2)).exp() * (-((zz - 8.0) / 2.6).powi(2)).exp();
        let rr = rr + 0.95 * knee;
        let g = th + 0.05 * (12.5 - zz) + 0.12 * n1.at(v(p[0], p[1], zz * 0.45)); // the folds wind with the current
        let ridge = |k: f64, p: f64| 1.1 - 2.0 * ((0.5 * (k * g + p)).sin().powi(2) + 0.06).sqrt();
        let amp = depth.at(z);
        let amp = amp * (1.0 - 0.7 * knee); // drawn smooth over it
        let up = smoothstep(7.5, 3.5, zz); // more folds open out toward the hem
        let rr = rr
            + amp
                * (0.62 * ridge(11.0, 0.7 + 1.1 * (2.0 * th).sin())
                    + 0.32 * up * ridge(19.0, 2.0 + 1.3 * (3.0 * th + 1.0).sin()));
        0.72 * (r - rr).max((zz - 13.2).max(-0.9 - zz))
    };
    Func(fn_, v(-7.5, -6.0, hh - 0.8), v(9.6, 9.8, hh + 13.3))
}

fn body_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let n1 = Noise3::new(0.8, 5);
    let wet = move |p: V3| {
        // clinging linen, pulled up from the sash
        let (th, z) = (bearing(p[0], p[1]), p[2] - hh);
        let g = interp(z, &[12.5, 14.0, 15.5, 16.5], &[0.13, 0.1, 0.05, 0.01]);
        g * (10.0 * th + 0.9 * (3.0 * th + z).sin()).sin()
            + (if z < 16.3 { 0.05 * n1.at(v(p[0], p[1], p[2] * 0.6)) } else { 0.0 })
    };
    let t = Loft::new(
        &[
            (lift(v(0.05, 0.45, 12.2), hh), 1.75, 1.45, 1.45),
            (lift(v(0.05, 0.35, 13.2), hh), 1.62, 1.25, 1.3),
            (lift(v(0.0, 0.05, 14.7), hh), 1.9, 1.45, 1.45),
            (lift(v(-0.05, -0.3, 16.0), hh), 2.15, 1.3, 1.4),
            (lift(v(-0.05, -0.5, 16.95), hh), 1.85, 0.95, 0.95),
            (lift(v(-0.05, -0.65, 17.5), hh), 1.0, 0.75, 0.75),
        ],
        v(0.0, -1.0, 0.0),
        18,
    );
    let mut ops = vec![add(skirt(hh), 0.0), add(Displace(t, wet, 0.2), 0.25)];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(lift(v(-0.03 + s * 0.85, -1.15, 15.2), hh), v(0.9, 0.72, 0.9), M3::ID), 0.5));
    }
    let ring = |z: f64, a: f64, b: f64, cy: f64, r: f64| {
        loft::cord(
            &linspace(0.0, 2.0 * PI, 15).map(|q| lift(v(0.05 + a * q.sin(), cy - b * q.cos(), z), hh)).collect::<Vec<_>>(),
            &vec![r; 15],
        )
    };
    // sash, two turns
    ops.push(add(ring(13.05, 1.62, 1.35, 0.38, 0.3), 0.05));
    ops.push(add(ring(12.55, 1.72, 1.42, 0.45, 0.28), 0.05));
    let k = lift(v(1.35, -0.62, 12.75), hh); // its knot and tails
    ops.push(add(Ellipsoid(k, v(0.5, 0.42, 0.45), M3::ID), 0.08));
    ops.push(add(
        band(
            cfg,
            &[
                (k, 0.32),
                (lift(v(1.7, -1.35, 11.5), hh), 0.42),
                (lift(v(1.8, -1.95, 9.9), hh), 0.55),
                (lift(v(2.2, -2.45, 8.2), hh), 0.7),
            ],
            v(1.0, 0.4, 0.0),
        ),
        0.08,
    ));
    ops.push(add(
        band(
            cfg,
            &[
                (k, 0.32),
                (lift(v(2.15, -0.95, 11.6), hh), 0.42),
                (lift(v(2.6, -1.45, 10.2), hh), 0.52),
                (lift(v(3.0, -1.6, 9.2), hh), 0.62),
            ],
            v(0.6, 0.8, 0.0),
        ),
        0.08,
    ));
    // neck, strained; collar bones; the frill of the neckline
    ops.push(add(
        tube(
            cfg,
            &[lift(v(-0.05, -0.55, 16.8), hh), lift(v(-0.05, -0.95, 18.1), hh), lift(v(-0.1, -1.3, 19.2), hh)],
            &[0.95, 0.72, 0.78],
        ),
        0.35,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(
            loft::cord(
                &[
                    lift(v(-0.05 + s * 0.16, -1.42, 17.05), hh),
                    lift(v(-0.08 + s * 0.45, -1.62, 18.1), hh),
                    lift(v(-0.1 + s * 0.8, -1.35, 19.1), hh),
                ],
                &[0.13, 0.17, 0.15],
            ),
            0.12,
        ));
        ops.push(add(
            loft::cord(&[lift(v(-0.05 + s * 0.25, -1.4, 17.0), hh), lift(v(-0.05 + s * 1.5, -0.95, 17.3), hh)], &[0.16, 0.18]),
            0.15,
        ));
    }
    for q in linspace(-1.15, 1.15, 10) {
        ops.push(add(
            Sphere(lift(v(-0.05 + 1.75 * q.sin(), -0.3 - 1.52 * q.cos(), 16.25 + 0.55 * q.sin().abs().powf(1.5)), hh), 0.36),
            0.06,
        ));
    }
    ops
}

/// Thin, long-fingered hand from the wrist w along d. pn: palm side; thumb: side of the thumb; fan: degrees between
/// the fingers; curl: bend of each finger toward the palm, degrees per joint.
fn hand(cfg: &Cfg, w: V3, d: V3, pn: V3, thumb: V3, fan: f64, curl: [f64; 4]) -> Vec<Op> {
    let d = d.unit();
    let pn = (pn - d * pn.dot(d)).unit();
    let sd = pn.cross(d);
    let sd = if sd.dot(thumb) > 0.0 { sd } else { -sd };
    let mm = M3([sd, d.cross(sd), d]);
    let r = cfg.pick(0.29, 0.5);
    let mut ops = vec![
        add(Ellipsoid(w + d * 0.72, v(0.72, 0.4, 0.92), mm), 0.2),
        add(tube(cfg, &[w - d * 0.4, w + d * 0.4], &[0.47, 0.5]), 0.2),
    ];
    for (i, (ll, c)) in [0.94, 1.05, 1.0, 0.82].into_iter().zip(curl).enumerate() {
        let g = (fan * (1.5 - i as f64)).to_radians();
        let o = d * g.cos() + sd * g.sin();
        let mut q = vec![
            w + d * 0.7 + sd * 0.3 * (1.5 - i as f64),
            w + d * (1.35 - 0.07 * (i as f64 - 1.0).abs()) + sd * 0.38 * (1.5 - i as f64) - pn * 0.08,
        ];
        for (k, l) in [0.95, 0.72, 0.62].into_iter().enumerate() {
            let a = (c * (k as f64 + 0.5)).to_radians();
            q.push(q[q.len() - 1] + (o * a.cos() + pn * a.sin()) * (ll * l));
        }
        ops.push(add(loft::cord(&q, &[0.3, 0.35, r + 0.04, r + 0.02, r]), 0.05));
    }
    let q = [
        w + d * 0.3 + sd * 0.35,
        w + d * 0.75 + sd * 0.85 + pn * 0.2,
        w + d * 1.35 + sd * 1.2 + pn * 0.42,
        w + d * 1.95 + sd * 1.3 + pn * 0.6,
    ];
    ops.push(add(loft::cord(&q, &[0.36, 0.4, 0.34, r]), 0.12));
    ops
}

/// Upper sleeve, then a trumpet sleeve hanging open from the forearm, and the hand.
fn arm_ops(cfg: &Cfg, hh: f64, s: f64) -> [Vec<Op>; 2] {
    let (sh, el, wr) = (lift(SH[s], hh), lift(EL[s], hh), lift(WR[s], hh));
    let d = (wr - el).unit();
    let mut ops = vec![add(TwistSleeve::new(sh, el, 1.0, 0.85, 0.13, 1.15, 1.0 + s), 0.45), add(Sphere(el, 0.84), 0.25)];
    ops.push(add(tube(cfg, &[el, el * 0.5 + wr * 0.5, wr], &[0.72, 0.66, 0.48]), 0.1));
    let down = v(0.0, 0.0, -1.0);
    let fold = Noise3::new(0.8, if s > 0.0 { 91 } else { 89 });
    if s > 0.0 {
        // the arm is level: the sleeve hangs from its whole length
        let rows = [[0.0, 0.9, 0.85, 0.9], [0.3, 1.0, 0.85, 1.6], [0.6, 1.15, 0.9, 2.7], [0.8, 1.25, 0.95, 3.5]];
        let ll = Loft::new(&rows.map(|[u, a, b, c]| (el * (1.0 - u) + wr * u, a, b, c)), v(0.0, 0.0, 1.0), 16).cap(0.25);
        let ww = cfg.pick(1.0, 0.6); // a shallower, narrower hollow on FDM keeps its walls above 1 mm
        let mouth = Loft::new(
            &[[0.64, 0.32, 0.3, 1.3], [0.8, 0.45, 0.35, 2.35], [1.1, 0.5, 0.4, 2.6]]
                .map(|[u, a, b, c]| (el * (1.0 - u) + wr * u - v(0.0, 0.0, 0.1), a * ww, b * ww, c * (0.4 + 0.6 * ww))),
            v(0.0, 0.0, 1.0),
            12,
        )
        .cap(0.3);
        let w = move |p: V3| {
            0.14 * (5.2 * ((p[0] - el[0]) * d[0] + (p[1] - el[1]) * d[1]) + 0.35 * (p[2] - el[2]) + 1.2 * fold.at(p)).sin()
                * smoothstep(el[2] + 0.2, el[2] - 1.0, p[2])
        };
        ops.push(add(Displace(ll, w, 0.16), 0.15));
        ops.push(sub(mouth, 0.1));
        ops.push(add(tube(cfg, &[el + d * 0.5, wr], &[0.62, 0.48]), 0.05));
        for (u, z, l) in [(0.55, 2.4, 0.7), (0.76, 3.3, 1.0)] {
            // drips off the hem
            let q = el * (1.0 - u) + wr * u + down * z;
            ops.push(add(drip(cfg, q, l), 0.15));
        }
    } else {
        // the arm is raised: the sleeve has slid back to the elbow and hangs from there
        let a = el * 0.55 + wr * 0.45;
        let ll = Loft::new(
            &[
                (a, 0.85, 0.8, 0.85),
                (el, 1.0, 0.95, 1.0),
                (el + v(-0.35, 0.25, -1.6), 1.25, 0.95, 0.95),
                (el + v(-0.3, 0.45, -3.4), 1.55, 0.8, 0.8),
                (el + v(-0.1, 0.6, -4.6), 1.7, 0.7, 0.7),
            ],
            v(0.35, 1.0, 0.1),
            18,
        )
        .cap(0.7);
        let w = move |p: V3| {
            0.17 * (4.6 * (p[0] * 0.95 - p[1] * 0.3) + 0.3 * (p[2] - el[2]) + 1.1 * fold.at(v(p[0], p[1], p[2] * 0.5))).sin()
                * smoothstep(el[2] + 0.4, el[2] - 1.0, p[2])
        };
        ops.push(add(Displace(ll, w, 0.2), 0.2));
        for [dx, l] in [[-1.1, 0.6], [0.9, 0.9]] {
            let q = el + v(-0.1 + dx, 0.6 - 0.3 * dx * 0.35, -4.7);
            ops.push(add(drip(cfg, q, l), 0.15));
        }
    }
    if s > 0.0 {
        [ops, hand(cfg, wr, d + v(0.06, 0.0, 0.12), v(0.15, 0.0, -1.0), v(-1.0, 0.0, 0.0), 15.0, [16.0, 7.0, 10.0, 24.0])]
    } else {
        [ops, hand(cfg, wr, v(0.34, 0.12, 1.0), v(0.9, 0.5, -0.3), v(0.3, -1.0, 0.0), 9.0, [20.0, 24.0, 26.0, 24.0])]
    }
}

/// Gaunt, wailing face. Local frame: faces -Y, z up, origin in the middle of the skull.
fn head_ops(hh: f64) -> Vec<Op> {
    let at = Local { c: lift(HEAD, hh), r: *HROT, s: HS };
    let ee = |q: V3, rad: V3, rr: Option<M3>| at.ell(q, rad, rr.unwrap_or(M3::ID));
    let tt = |pts: &[V3], rs: &[f64]| {
        loft::cord(&pts.iter().map(|&p| at.p(p)).collect::<Vec<_>>(), &rs.iter().map(|r| r * HS).collect::<Vec<_>>())
    };
    let mut ops = vec![
        add(ee(v(0.0, 0.15, 0.5), v(1.3, 1.55, 1.4), None), 0.0),
        add(ee(v(0.0, -0.42, -0.7), v(1.0, 1.06, 1.3), None), 0.45),
        add(ee(v(0.0, -1.0, -1.98), v(0.5, 0.45, 0.34), None), 0.4),
        add(ee(v(0.0, -1.02, -1.0), v(0.66, 0.48, 0.8), None), 0.4),
    ];
    for s in [-1.0, 1.0] {
        // cheek bone over a sunken cheek, brows drawn up in the middle, heavy upper lid
        ops.push(add(ee(v(s * 0.66, -0.92, -0.2), v(0.42, 0.36, 0.3), Some(rot(0.0, s * 24.0, 0.0))), 0.45));
        ops.push(sub(ee(v(s * 1.02, -1.16, -1.0), v(0.26, 0.34, 0.6), None), 0.5));
        ops.push(add(
            tt(&[v(s * 0.14, -1.3, 0.86), v(s * 0.52, -1.32, 0.74), v(s * 1.0, -0.98, 0.36)], &[0.16, 0.2, 0.12]),
            0.25,
        ));
        ops.push(sub(ee(v(s * 0.53, -1.62, 0.24), v(0.43, 0.46, 0.33), Some(rot(0.0, s * 16.0, 0.0))), 0.14));
        ops.push(add(ee(v(s * 0.52, -1.02, 0.2), v(0.31, 0.27, 0.27), None), 0.04));
        ops.push(add(tt(&[v(s * 0.2, -1.2, 0.3), v(s * 0.5, -1.3, 0.43), v(s * 0.86, -1.04, 0.16)], &[0.07, 0.11, 0.08]), 0.05));
        ops.push(sub(Sphere(at.p(v(s * 0.5, -1.36, 0.17)), 0.13 * HS), 0.03));
    }
    ops.push(add(tt(&[v(0.0, -1.28, 0.55), v(0.0, -1.46, 0.14), v(0.0, -1.66, -0.2)], &[0.15, 0.15, 0.17]), 0.16));
    ops.push(add(ee(v(0.0, -1.44, -0.26), v(0.3, 0.22, 0.13), None), 0.1));
    ops.extend(
        [-1.0, 1.0].into_iter().map(|s| sub(ee(v(s * 0.13, -1.62, -0.38), v(0.09, 0.12, 0.09), None), 0.04)).collect::<Vec<_>>(),
    );
    // the wail: a ridge of stretched lip, the mouth, the upper teeth just inside it, and the creases beside it
    ops.push(add(ee(v(0.0, -1.3, -1.14), v(0.52, 0.26, 0.68), None), 0.16));
    ops.push(sub(ee(v(0.0, -1.55, -1.16), v(0.35, 0.8, 0.5), None), 0.12));
    ops.push(add(ee(v(0.0, -1.2, -0.72), v(0.28, 0.2, 0.13), None), 0.03));
    for s in [-1.0, 1.0] {
        ops.push(sub(
            tt(&[v(s * 0.34, -1.52, -0.32), v(s * 0.68, -1.38, -0.72), v(s * 0.74, -1.24, -1.35)], &[0.07, 0.11, 0.06]),
            0.12,
        ));
        // tears welling over the lid and running off the jaw
        for [a, b] in [[v(0.5, -1.27, -0.02), v(0.62, -1.3, -0.4)], [v(0.62, -1.3, -0.4), v(0.7, -1.16, -1.0)]] {
            ops.push(add(tt(&[v(s * a[0], a[1], a[2]), v(s * b[0], b[1], b[2])], &[0.09, 0.12]), 0.07));
        }
        ops.push(add(ee(v(s * 0.71, -1.13, -1.12), v(0.15, 0.16, 0.24), None), 0.07));
    }
    ops
}

fn hair_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let at = Local { c: lift(HEAD, hh), r: *HROT, s: HS };
    let mut ops = vec![
        add(Ellipsoid(at.p(v(0.0, 0.4, 0.62)), v(1.5, 1.6, 1.5) * HS, *HROT), 0.05),
        add(
            Loft::new(
                &[
                    (at.p(v(0.0, 1.0, 0.3)), 1.4, 1.0, 1.1),
                    (at.p(v(0.0, 1.1, -1.3)), 1.35, 0.9, 1.0),
                    (lift(v(0.0, 0.95, 16.4), hh), 1.6, 0.8, 0.9),
                    (lift(v(0.2, 1.7, 14.0), hh), 1.5, 0.6, 0.9),
                ],
                v(0.0, 1.0, 0.0),
                14,
            ),
            0.35,
        ),
    ];
    for s in [-1.0, 1.0] {
        // combed from the parting
        for (j, y) in [-0.95, -0.55, -0.15].into_iter().enumerate() {
            ops.push(add(
                loft::cord(
                    &[
                        at.p(v(s * 0.08, y, 1.98 - 0.3 * (-y).max(0.0))),
                        at.p(v(s * 0.85, y - 0.08 + 0.1 * j as f64, 1.72 - 0.25 * (-y).max(0.0))),
                        at.p(v(s * 1.36, y * 0.6 - 0.1 + 0.2 * j as f64, 0.7)),
                        at.p(v(s * 1.42, -0.15 + 0.3 * j as f64, -0.7)),
                    ],
                    &[0.2, 0.3, 0.33, 0.34],
                ),
                0.05,
            ));
        }
    }
    // wet locks: over her right breast, and caught by the wind on her left
    let (p1, p2) = (at.p(v(-1.38, -0.4, -0.2)), at.p(v(1.38, -0.4, -0.2)));
    for (j, V3([x, z, y])) in [v(-1.75, 11.6, -1.6), v(-1.15, 12.6, -2.1), v(-2.2, 12.9, -1.2)].into_iter().enumerate() {
        ops.push(add(
            loft::cord(
                &[
                    p1 + v(0.1 * j as f64, 0.1 * j as f64, 0.6),
                    p1 + v(0.05, 0.12 * j as f64, -1.2),
                    lift(v(-1.35 - 0.2 * (j as f64 - 1.0), -1.75 + 0.2 * j as f64, 17.0), hh),
                    lift(v(x * 0.95 - 0.15, y - 0.35, 15.0), hh),
                    lift(v(x + 0.2, y - 0.2, 13.5), hh),
                    lift(v(x, y, z), hh),
                ],
                &[0.3, 0.36, 0.38, 0.4, 0.38, cfg.pick(0.31, 0.5)],
            ),
            0.05,
        ));
    }
    for (j, V3([x, y, z])) in
        [v(2.0, -1.9, 12.3), v(3.0, 1.5, 12.8), v(3.4, 0.6, 14.0), v(1.4, -2.2, 13.6)].into_iter().enumerate()
    {
        let a = lift(
            v(1.5 + (if j < 3 { 0.12 * j as f64 } else { 0.0 }), -1.55 + (if j < 3 { 0.5 * j as f64 } else { 0.0 }), 17.3),
            hh,
        );
        ops.push(add(
            loft::cord(
                &[
                    p2 + v(0.0, 0.15 * j as f64, 0.6),
                    p2 + v(0.12, 0.15 * j as f64, -1.2),
                    a,
                    lift(v(x * 0.8 + 0.25, y * 0.75 - 0.35, (17.0 + z) / 2.0 + 0.3), hh),
                    lift(v(x, y, z), hh),
                ],
                &[0.3, 0.36, 0.4, 0.42, cfg.pick(0.31, 0.5)],
            ),
            0.05,
        ));
    }
    ops
}

/// Mantilla: over the crown, down the back of the head, then blown out to her left behind her.
fn veil(cfg: &Cfg, hh: f64) -> impl Prim + 'static {
    let c = lift(HEAD, hh);
    let r = v(1.66, 1.78, 1.68) * HS;
    let (mut pts, mut half) = (Vec::new(), Vec::new());
    for u in linspace(-1.0, 1.0, 330) {
        let phi = u * 128.0_f64.to_radians(); // 0 straight back
        for x in linspace(0.0, 1.0, 300) {
            // over the head: arcs from the parting down either side, u = across, x = front to back
            let el = 90.0_f64.to_radians() * (1.0 - (x / 0.36).clamp(0.0, 1.0)); // elevation on the skull: crown to equator
            let on = *HROT * v(phi.sin() * el.cos() * r[0], phi.cos() * el.cos() * r[1] + 0.35, el.sin() * r[2] + 0.55);
            let q = ((x - 0.36) / 0.64).clamp(0.0, 1.0); // below the equator: falls, spreads and drifts with the wind
            let e = ((x - 0.16) / 0.84).clamp(0.0, 1.0).powf(1.5); // the folds begin on the head
            let fall = 9.2 * q + 0.9 * q * (1.5 * phi).cos() - 0.7 * q * u;
            let fly = 4.3 * q.powf(1.7);
            let spread = 1.0 + 0.55 * q.powf(1.4);
            let fold =
                (5.2 * phi + 0.9 * (2.1 * phi).sin() + 1.4 * q).sin() * 0.72 * e + 0.2 * e * (11.3 * phi + 2.0 * q + 1.0).sin();
            let lace = 0.22 * (8.5 * phi).sin().abs() * smoothstep(0.9, 1.0, q);
            pts.push(
                c + v(on[0] * spread, on[1] * spread, on[2])
                    + v(phi.sin(), phi.cos(), 0.0) * fold
                    + v(fly * 0.75, fly * 0.95, -fall + 0.5 * q * (2.3 * phi + 1.0).sin() - lace),
            );
            let rim = 0.1 * smoothstep(0.955, 0.98, u.abs()) * smoothstep(0.1, 0.35, x);
            half.push(cfg.pick(0.36, 0.55) + 0.12 * smoothstep(0.94, 0.97, q) + rim);
        }
    }
    let m = V3::splat(half.iter().copied().fold(0.0, f64::max));
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), p| (a.min(*p), b.max(*p)));
    let near = Cells::new(&pts, 0.3);
    let cloth = move |p: V3| {
        let [(i, d)] = near.nearest_within::<1>(p, 1.6);
        if d < 1.6 { d - half[i] } else { 1.6 - half[0] }
    };
    Func(cloth, lo - m, hi + m)
}

fn bank_ops(hh: f64) -> Vec<Op> {
    let r = |x: f64, y: f64, a: f64, b: f64, top: f64, seed: u64| {
        add(Boulder::new(v(x, y, hh + 0.3), v(a, b, 12.0), hh + top, seed), 0.25)
    };
    vec![
        r(-8.0, 5.2, 4.2, 5.6, 2.3, 3),
        r(-9.3, 0.2, 2.6, 3.0, 1.9, 8),
        r(-4.2, 9.2, 4.0, 2.6, 2.0, 12),
        r(1.6, 10.4, 1.9, 1.2, 1.5, 21),
        r(-7.2, -5.6, 1.2, 1.0, 1.55, 33),
        r(-4.9, -8.6, 0.9, 0.8, 1.3, 41),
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
    let z = arange(f.lo[2], f.lo[2] + f.h * (f.n[2] - 1) as f64, f.h * 0.5);
    z.filter(|&z| f.sample(v(x, y, z)) < 0.0).last().unwrap_or(f.lo[2])
}

/// Arching blades with a flat section, and cattails on their stems.
fn reed_ops(cfg: &Cfg, f: &Field) -> Vec<Op> {
    let mut rng = Rng::new(4);
    let mut ops = Vec::new();
    for (x, y, n, hgt, cat) in [(-9.0, 5.6, 6, 7.5, 2), (-3.6, 9.6, 6, 6.6, 2), (-10.0, 0.2, 4, 4.8, 1), (1.9, 10.4, 4, 4.4, 0)] {
        let z = ground_z(f, x, y) - 0.3;
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
            let o = [a.cos(), a.sin()];
            let (hh, out) = (hgt * rng.uniform(0.7, 1.1), rng.uniform(0.7, 1.7));
            let mut rows = Vec::new();
            for u in linspace(0.0, 1.0, 7) {
                let r = 0.35 + out * u.powi(2);
                let p = [x + o[0] * r, y + o[1] * r];
                let k = (11.2 / p[0].hypot(p[1])).min(1.0);
                let hw = cfg.pick(0.31, 0.5).max(0.85 * (1.0 - 0.85 * u.powf(1.6)));
                rows.push((v(p[0] * k, p[1] * k, z + hh * (u - 0.12 * u.powi(4))), cfg.pick(0.32, 0.45), hw, hw));
            }
            ops.push(add(Loft::new(&rows, v(-o[1], o[0], 0.0), 12).blade(0.0), 0.08));
        }
        for i in 0..cat {
            let t = v(x + 0.7 * (i as f64 - 0.4), y - 0.5 * i as f64, z + hgt + 1.3 - 1.4 * i as f64);
            let b = v(x + 0.2 * i as f64, y, z);
            ops.push(add(tube(cfg, &[b, (b + t) / 2.0 + v(0.1, 0.1, 0.0), t], &[0.42, 0.36, 0.33]), 0.06));
            ops.push(add(
                tube(cfg, &[t - v(0.0, 0.0, 2.3), t - v(0.0, 0.0, 1.5), t - v(0.0, 0.0, 0.7)], &[0.55, 0.62, 0.55]),
                0.04,
            ));
        }
    }
    ops
}

/// What she left behind: two small shoes side by side, a candle in its wax, a paper boat.
fn keepsake_ops(cfg: &Cfg, f: &Field, hh: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let mm = rot(0.0, 0.0, 62.0);
    for k in [-1.0, 1.0] {
        let c = v(-7.6, 2.9, 0.0) + mm * v(k * 0.62, 0.12 * k, 0.0);
        let at = Local { c: v(c[0], c[1], ground_z(f, c[0], c[1])), r: mm, s: 1.0 };
        // sole, heel, opening, strap
        ops.push(add(
            Loft::new(
                &[
                    (at.p(v(0.0, 0.85, 0.25)), 0.44, 0.3, 0.4),
                    (at.p(v(0.0, 0.2, 0.22)), 0.42, 0.3, 0.4),
                    (at.p(v(0.0, -0.7, 0.2)), 0.5, 0.32, 0.4),
                    (at.p(v(0.0, -1.15, 0.18)), 0.42, 0.24, 0.35),
                ],
                v(0.0, 0.0, 1.0),
                12,
            ),
            0.0,
        ));
        ops.push(add(
            Loft::new(
                &[(at.p(v(0.0, 0.75, 0.3)), 0.43, 0.55, 0.3), (at.p(v(0.0, 0.2, 0.3)), 0.42, 0.42, 0.3)],
                v(0.0, 0.0, 1.0),
                6,
            ),
            0.12,
        ));
        ops.push(sub(Ellipsoid(at.p(v(0.0, 0.5, 0.92)), v(0.27, 0.52, 0.42), mm), 0.04));
        ops.push(add(
            loft::cord(&[at.p(v(-0.45, -0.12, 0.35)), at.p(v(0.0, -0.2, 0.62)), at.p(v(0.45, -0.12, 0.35))], &[0.14, 0.17, 0.14]),
            0.03,
        ));
    }
    let c = v(-5.6, 5.3, ground_z(f, -5.6, 5.3));
    let above = |z: f64| c + v(0.0, 0.0, z);
    ops.push(add(Ellipsoid(c, v(1.05, 0.95, 0.35), M3::ID), 0.15));
    ops.push(add(Cone(above(-0.2), above(2.0), 0.62, 0.58), 0.12));
    ops.push(sub(Ellipsoid(above(2.7), v(0.42, 0.42, 0.3), M3::ID), 0.05));
    ops.push(add(tube(cfg, &[above(2.2), above(3.0), above(3.7) + v(0.1, 0.05, 0.0)], &[0.33, 0.42, 0.3]), 0.05));
    for [a, l] in [[0.4_f64, 1.3_f64], [2.6, 0.9], [4.4, 1.6]] {
        // wax run down it
        let o = v(a.cos(), a.sin(), 0.0) * 0.52;
        ops.push(add(loft::cord(&[above(2.45) + o, above(2.45 - l) + o * 1.05], &[0.14, 0.2]), 0.06));
    }
    let bb = rot(6.0, -5.0, 38.0);
    let boat = Local { c: v(BOAT[0], BOAT[1], hh + WATER), r: bb, s: 1.12 };
    ops.push(add(
        hull(
            &[
                v(-1.0, 0.0, -0.5),
                v(1.0, 0.0, -0.5),
                v(-2.1, 0.0, 1.15),
                v(2.1, 0.0, 1.15),
                v(0.0, -0.95, 0.75),
                v(0.0, 0.95, 0.75),
                v(0.0, 0.5, -0.5),
                v(0.0, -0.5, -0.5),
            ]
            .map(|p| boat.p(p)),
            0.17,
        ),
        0.0,
    ));
    ops.push(sub(
        hull(
            &[v(-1.4, 0.0, 1.5), v(1.4, 0.0, 1.5), v(0.0, -0.55, 1.5), v(0.0, 0.55, 1.5), v(0.0, 0.0, cfg.pick(0.5, 0.85))]
                .map(|p| boat.p(p)),
            0.0,
        ),
        0.03,
    ));
    ops.push(add(
        hull(
            &[v(-1.15, 0.0, 0.3), v(1.15, 0.0, 0.3), v(0.0, -0.5, 0.3), v(0.0, 0.5, 0.3), v(0.0, 0.0, 2.3)].map(|p| boat.p(p)),
            cfg.pick(0.17, 0.3),
        ),
        0.03,
    ));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1550;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-rr - 0.2, -rr - 0.2, hh - 0.8), v(rr + 0.2, rr + 0.2, hh + 23.6), cfg.vox(0.08));
    f.apply_ops(&bank_ops(hh));
    let bank = Noise3::new(1.3, seed + 9);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.7) + 0.35 * bank.at(v(p[0], p[1], p[2] * 1.6))));
    let (keep, reeds) = (keepsake_ops(cfg, &f, hh), reed_ops(cfg, &f));
    f.apply_ops(&reeds);
    f.apply_ops(&keep);
    // the woman
    let [[right, right_hand], [left, left_hand]] = [-1.0, 1.0].map(|s| arm_ops(cfg, hh, s));
    let mut g = f.like();
    let mut ops = body_ops(cfg, hh);
    ops.extend(right);
    ops.extend(left);
    g.apply_ops(&ops);
    f.merge(&g);
    river(&mut f, hh, seed);
    let mut g = f.like();
    let mut ops = head_ops(hh);
    ops.extend(hair_ops(cfg, hh));
    g.apply_ops(&ops);
    let mut b = f.like();
    b.add(veil(cfg, hh), 0.0);
    b.map(|_, d| d.min(1.5));
    b.blur(0.11 / f.h); // soft creases
    for (g, &b) in g.d.iter_mut().zip(&b.d) {
        if b <= 1.3 {
            let (a, b) = (f64::from(*g), f64::from(b));
            let q = (0.5 + 0.5 * (b - a) / 0.2).clamp(0.0, 1.0);
            *g = (b * (1.0 - q) + a * q - 0.2 * q * (1.0 - q)) as f32;
        }
    }
    g.apply_ops(&right_hand);
    f.merge(&g);
    f.apply_ops(&left_hand);
    if cfg.fdm {
        f.map(|_, d| d - 0.09); // thicker all over
    }
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 2.0 { r_top - 0.2 } else { rr - 0.15 })));
    f.fill_voids();
    f.d.iter_mut().filter(|d| d.abs() < 1e-3).for_each(|d| *d = 1e-3); // no surface exactly through a grid point
    // merge the flat runs of voxel facets, far below print resolution
    let m = if cfg.draft { f.to_solid()? } else { f.to_solid()?.simplify(0.008) };
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(largest(base.union(&m)), &[("head_top", HEAD[2] + 2.23 * HS)])
}
