//! Baku, Medium, 25 mm base: the dream-eater of Japanese and Chinese legend, made from the pieces left over when the
//! other animals were finished: the trunk and tusks of an elephant, the eyes of a rhinoceros, the tail of an ox and the
//! legs and paws of a tiger. A sleeper who wakes from a bad dream calls it three times, and it comes and eats the dream.
//! Here it has come into the bedroom, set a paw on the quilt, and is drawing the nightmare out of the pillow.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::common::gradient;
use crate::kits::{loft, monster};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const MAT: f64 = 0.45;
const PILLOW: V3 = v(5.3, -6.9, 24.0);
/// Tatami: one mat along x < SX, others across; rush weave and patterned cloth borders.
fn floor() -> impl Fn(f64, f64) -> f64 + Copy + 'static {
    let (sx, sy) = (-3.9, 2.6);
    move |x: f64, y: f64| {
        let left = x < sx;
        let (u, vv) = (if left { y } else { x }, if left { x } else { y }); // u runs along the rushes' cross threads
        let (p, q) = (0.62, 0.95);
        let row = (vv / p).floor();
        let w = 0.5 + 0.5 * (2.0 * PI * (vv / p - row - 0.5)).cos();
        let b = 0.5 + 0.5 * (2.0 * PI * (u / q + 0.5 * modulo(row, 2.0))).cos();
        let mut z = MAT - 0.16 + 0.17 * w.sqrt() * (0.45 + 0.55 * b);
        // borders: both sides of the long seam and of the cross seam
        let d1 = (x - sx).abs();
        let d2 = if left { 9.0 } else { (y - sy).abs() };
        for (d, along) in [(d2, x), (d1, y)] {
            let m = (modulo(along, 1.5) - 0.75).abs() + (d - 0.72).abs();
            let hem = MAT + 0.1 - 0.13 * (-((m - 0.42) / 0.1).powi(2)).exp();
            z = if d < 1.35 { hem } else { z };
            z = z - 0.26 * (-(d / 0.18).powi(2)).exp();
        }
        z
    }
}

/// (signed distance to the outline, height) of the quilt.
fn quilt(x: f64, y: f64, n1: &Noise2) -> [f64; 2] {
    let a = 16.0_f64.to_radians();
    let (u, vv) = ((x - 1.1) * a.cos() + (y + 1.6) * a.sin(), -(x - 1.1) * a.sin() + (y + 1.6) * a.cos());
    let e = (-u).max(vv) + 0.22 * n1.at(x * 0.7, y * 0.7);
    let puff = ((PI * u / 2.5).sin() * (PI * vv / 2.5).sin()).abs().powf(0.5);
    let fold = (if vv < -2.6 { 0.32 * (-((u - 1.9 - 0.35 * (0.8 * vv).sin()) / 0.42).powi(2)).exp() } else { 0.0 })
        + 0.35 * (-((u + 0.6 * vv - 4.6) / 0.5).powi(2)).exp();
    [e, MAT + 0.42 + 0.3 * puff + fold + 0.12 * n1.at(x, y)]
}

/// First surface point walking from o (inside) along d.
fn skin(f: &Field, o: V3, d: V3, tmax: f64) -> V3 {
    let d = d.unit();
    o + d * arange(0.0, tmax, f.h * 0.5).find(|t| f.sample(o + d * *t) >= 0.0).unwrap_or(0.0)
}

/// Longest step between neighboring points.
fn step(pts: &[V3]) -> f64 {
    pts.windows(2).map(|w| (w[1] - w[0]).len()).fold(0.0, f64::max)
}

/// A free-standing cord: never thinner than the print target allows.
fn rod_part(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> loft::Loft {
    loft::cord(pts, &rs.iter().map(|r| r.max(cfg.pick(0.31, 0.51))).collect::<Vec<_>>())
}

/// A flame-shaped lock, as `loft.lock` but with the finer point that a figure of this size needs.
fn lock(cfg: &Cfg, p0: V3, d0: V3, ll: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> loft::Loft {
    let (p0, d0, bend, side) = (p0, d0.unit(), bend.unit(), side.unit());
    let (t, tip) = (t.max(cfg.pick(0.34, 0.5)), cfg.pick(0.31, 0.51));
    let mut rows = Vec::new();
    for u in linspace(0.0, 1.0, 8) {
        let p = p0 + (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) * ll + side * ll * wob * (2.0 * PI * u * 0.95).sin();
        let prof = if u < 0.33 { 0.8 + 0.6 * u } else { 1.0 - ((u - 0.33) / 0.67).powf(0.95) };
        rows.push((p, tip.max(t * (1.0 - 0.6 * u.powf(2.5))), tip.max(w * prof), tip.max(w * prof)));
    }
    loft::Loft::new(&rows, side, n).blade(0.0)
}

/// Tiger paw: c is the middle of the sole.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, yaw: f64, s: f64) {
    let a = yaw.to_radians();
    let (ff, ss) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
    f.add(Cone(wr, c + UP * 1.1 * s - ff * 0.3 * s, 1.15 * s, 1.35 * s), 0.4);
    f.add(Ellipsoid(c + UP * 0.85 * s, v(1.75 * s, 1.7 * s, 0.95 * s), rot(0.0, 0.0, yaw)), 0.35);
    for (k, spread, ll) in [(-1.5, -0.3, 1.2), (-0.5, -0.09, 1.65), (0.5, 0.09, 1.65), (1.5, 0.3, 1.2)] {
        let d = (ff + ss * spread).unit();
        let r = c + ss * k * 1.0 * s + ff * 0.4 * s;
        let (kn, tip) = (r + d * ll * 0.45 * s + UP * 1.3 * s, r + d * ll * s + UP * 0.66 * s);
        f.add(Cone(r + UP * s, kn, 0.8 * s, 0.86 * s), 0.12);
        f.add(Cone(kn, tip, 0.85 * s, 0.76 * s), 0.08);
        let cl = tip + d * 0.4 * s + UP * 0.2 * s;
        let rt = cfg.pick(0.3, 0.49);
        f.add(
            loft::cord(&[cl, cl + d * 0.7 * s + UP * 0.08, cl + d * 1.2 * s - UP * 0.6 * s], &[rt.max(0.36), rt.max(0.33), rt]),
            0.05,
        );
    }
}

/// Elephant head in the frame L (x its left, -y forward).
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let tr = cfg.pick(0.31, 0.51);
    f.add(ll.ell(v(0.0, 0.2, 0.2), v(1.75, 1.9, 1.75), M3::ID), 0.5);
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 0.72, -0.25, 1.05), v(0.95, 1.1, 1.0), M3::ID), 0.3); // the two domes of the forehead
        f.add(ll.ell(v(sx * 1.25, -0.2, -0.75), v(0.7, 1.15, 1.0), M3::ID), 0.4); // cheek
        f.add(ll.cone(v(sx * 1.45, -0.1, -0.1), v(sx * 1.0, -1.6, -0.55), 0.42, 0.42), 0.3);
    }
    // trunk: down from the brow, forward and up to the nightmare
    let tk = loft::Loft::new(
        &[
            (v(0.0, -1.0, 0.35), 1.12),
            (v(0.0, -1.95, -0.6), 1.05),
            (v(0.0, -2.65, -1.9), 0.94),
            (v(0.05, -3.25, -3.1), 0.84),
            (v(0.2, -4.25, -3.75), 0.74),
            (v(0.45, -5.25, -3.35), 0.66),
            (v(0.75, -5.65, -2.3), 0.6),
            (v(0.95, -5.6, -1.35), 0.62),
            (v(1.0, -5.65, -0.85), 0.72),
        ]
        .into_iter()
        .map(|(p, r)| (ll.p(p), r, r * 0.95, r))
        .collect::<Vec<_>>(),
        ll.r * v(0.0, -1.0, 0.45),
        54,
    )
    .cap(0.35);
    f.add(&tk, 0.45);
    let n = 25;
    for i in 0..n {
        // wrinkles, deepest on the outer face
        let t = 0.09 + 0.83 * i as f64 / (n as f64 - 1.0);
        let w = cfg.pick(0.12, 0.13);
        let pts = (-125..126)
            .step_by(14)
            .map(|a| {
                tk.surf(t + 0.006 * (a as f64 * 0.05 + i as f64).sin(), (a as f64).abs(), if a >= 0 { 1.0 } else { -1.0 }, 0.04)
            })
            .collect::<Vec<_>>();
        f.sub(
            loft::cord(
                &pts,
                &(-125..126).step_by(14).map(|a| w * (0.35 + 0.65 * (a as f64 * 0.68).to_radians().cos())).collect::<Vec<_>>(),
            ),
            0.1,
        );
    }
    let loft::Station { c, t: tt, u: uu, s: ss, .. } = tk.station(1.0);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(c + tt * 0.35 + ss * sx * 0.25, v(0.17, 0.27, 0.6), M3([ss, tt.cross(ss), tt])), 0.05); // nostrils
    }
    f.add(Cone(c + uu * 0.45 + tt * 0.1, c + uu * 0.62 + tt * 0.55, 0.34, tr), 0.12); // the finger at the tip
    // mouth, open under the trunk
    f.add(
        loft::Loft::new(
            &[
                (ll.p(v(0.0, 0.2, -1.5)), 1.15, 0.6, 0.7),
                (ll.p(v(0.0, -0.9, -2.1)), 0.95, 0.42, 0.6),
                (ll.p(v(0.0, -1.75, -2.75)), 0.62, 0.35, 0.45),
                (ll.p(v(0.0, -2.15, -3.15)), 0.35, 0.3, 0.32),
            ],
            ll.r.0[2],
            14,
        ),
        0.35,
    );
    f.sub(ll.ell(v(0.0, -1.2, -1.75), v(0.62, 0.95, 0.42), rot(32.0, 0.0, 0.0)), 0.12);
    f.add(ll.ell(v(0.0, -1.25, -2.05), v(0.4, 0.8, 0.26), rot(32.0, 0.0, 0.0)), 0.08); // tongue
    for sx in [-1.0, 1.0] {
        // lips and tusks
        f.add(
            loft::cord(
                &[v(sx * 1.05, -0.4, -1.75), v(sx * 0.92, -1.1, -2.15), v(sx * 0.62, -1.75, -2.6), v(sx * 0.2, -2.1, -2.95)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.2, 0.24, 0.24, 0.22],
            ),
            0.12,
        );
        f.add(
            loft::cord(
                &[
                    v(sx * 0.95, -1.1, -1.05),
                    v(sx * 1.2, -1.85, -1.6),
                    v(sx * 1.5, -2.8, -1.85),
                    v(sx * 1.65, -3.75, -1.45),
                    v(sx * 1.6, -4.35, -0.75),
                ]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
                &[0.44, 0.44, 0.4, 0.35, 0.0].into_iter().map(|q| tr.max(q)).collect::<Vec<_>>(),
            ),
            0.08,
        );
        // small eye under a wrinkled lid
        let e = v(sx * 1.28, -1.15, 0.22);
        let a = v(sx * 0.85, -0.75, 0.1).unit();
        f.sub(ll.ell(e + a * 0.35, v(0.55, 0.55, 0.42), M3::ID), 0.18);
        f.add(ll.sphere(e + a * 0.02, 0.4), 0.0);
        let w = UP.cross(a) * sx;
        let vv = a.cross(w) * sx;
        let q = |x: f64, y: f64, d: f64| ll.p(e + a * d + w * x * sx + vv * y);
        f.sub(ll.sphere(e + a * 0.47, 0.13), 0.03);
        for (y0, bow, rr, d) in [(0.12, 0.26, 0.17, 0.3), (-0.2, -0.16, 0.14, 0.28)] {
            f.add(
                loft::cord(
                    &[-0.55, -0.28, 0.0, 0.28, 0.55]
                        .into_iter()
                        .map(|x| q(x, y0 + bow * (1.0 - (x / 0.55).powi(2)), d - 0.35 * x * x))
                        .collect::<Vec<_>>(),
                    &[rr * 0.8, rr, rr, rr, rr * 0.8],
                ),
                0.05,
            );
        }
        for j in 0..2 {
            // bags under it
            f.sub(
                loft::cord(
                    &[-0.5, -0.2, 0.15, 0.5]
                        .into_iter()
                        .map(|x| q(x, -0.62 - 0.27 * j as f64 + 0.3 * x * x, 0.3))
                        .collect::<Vec<_>>(),
                    &[0.06, 0.13, 0.13, 0.06],
                ),
                0.08,
            );
        }
        // brow
        f.add(
            loft::cord(
                &[v(sx * 1.55, -0.45, 0.95), v(sx * 1.2, -1.15, 1.05), v(sx * 0.62, -1.62, 0.7)]
                    .into_iter()
                    .map(|p| ll.p(p))
                    .collect::<Vec<_>>(),
                &[0.26, 0.36, 0.28],
            ),
            0.25,
        );
        // fan ear, cupped, with a rolled rim, ribs and a scalloped edge
        let (b, ax) = (v(sx * 1.35, 0.55, 0.55), v(sx * 1.0, 0.62, -0.12).unit());
        let nr = v(sx * 0.45, -1.0, 0.0).unit();
        let nr = (nr - ax * nr.dot(ax)).unit();
        let wd = ax.cross(nr);
        let wd = wd * wd[2].signum();
        let th = cfg.pick(0.4, 0.62);
        let ee = |t: f64, h: f64, d: f64| ll.p(b + ax * t + wd * h + nr * (d + 0.32 * (h / 1.7).powi(2) + 0.1 * t));
        let edge = vec![
            [0.1, 1.05],
            [0.9, 1.65],
            [1.9, 1.7],
            [2.75, 1.15],
            [2.9, 0.3],
            [2.55, -0.55],
            [1.95, -1.35],
            [1.3, -2.05],
            [0.75, -1.75],
            [0.3, -1.0],
        ];
        for h0 in linspace(-0.95, 1.05, 7) {
            // overlapping ribs of membrane, from root to rim
            let i = ((1.05 - h0) / 2.0 * 8.0).round_ties_even() as usize + 1;
            let [t1, h1] = edge[i.min(9)];
            f.add(
                loft::cord(
                    &[ee(0.0, h0 * 0.55, 0.0), ee(t1 * 0.5, h0 * 0.3 + h1 * 0.5, 0.0), ee(t1, h1, 0.0)],
                    &[th + 0.08, th, th],
                ),
                0.28,
            );
        }
        // the outline, as its radius round a middle point against the angle
        let mut poly = [&[[-0.2, 0.7]], &edge[..], &[[-0.2, -0.7]]]
            .concat()
            .into_iter()
            .map(|[t, h]| (h.atan2(t - 0.9), h.hypot(t - 0.9)))
            .collect::<Vec<_>>();
        poly.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (first, last) = (poly[0], poly[poly.len() - 1]);
        poly.insert(0, (last.0 - 2.0 * PI, last.1));
        poly.push((first.0 + 2.0 * PI, first.1));
        let (pa, pr) = poly.into_iter().unzip::<f64, f64, Vec<f64>, Vec<f64>>();
        let (oo, aa, ww, nn) = (ll.p(b), ll.r * ax, ll.r * wd, ll.r * nr);
        let sheet = move |p: V3| {
            let d = vec![p[0] - oo[0], p[1] - oo[1], p[2] - oo[2]];
            let [t, h, z] = [aa, ww, nn].map(|a| (0..3).map(|i| d[i] * a[i]).sum::<f64>());
            let z = z - (0.32 * (h / 1.7).powi(2) + 0.1 * t);
            let (ang, rad) = (h.atan2(t - 0.9), h.hypot(t - 0.9));
            let rrr = interp(ang, &pa, &pr);
            smax((rad - rrr) * 0.8, z.abs() - th * 0.85, 0.12)
        };
        f.add(Func(sheet, oo - V3::splat(3.4), oo + V3::splat(3.4)), 0.12);
        let rim = edge.iter().copied().map(|[t, h]| ee(t, h, 0.1)).collect::<Vec<_>>();
        f.add(loft::cord(&rim, &vec![th * 0.95; rim.len()]), 0.1);
    }
}

/// The bad dream: smoke twisting up from the pillow, a horned face wailing in it, its crown drawn into the trunk.
fn nightmare(cfg: &Cfg, f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3 + Copy, tip: V3, dirn: V3) {
    let tr = cfg.pick(0.31, 0.51);
    let c = vv(6.3, -7.7, 6.9);
    let ll = Local { c: c, r: rot(0.0, 0.0, 22.0) * rot(-6.0, 8.0, 0.0), s: 1.22 };
    // tail of smoke
    let (a, b) = (vv(PILLOW[0] + 0.1, PILLOW[1] - 0.1, 2.0), ll.p(v(0.0, 0.3, -1.6)));
    let ts = linspace(0.0, 1.0, 9).collect::<Vec<_>>();
    for j in 0..3 {
        let ph = 2.0 * PI * j as f64 / 3.0;
        let pts = ts
            .iter()
            .copied()
            .map(|t| {
                a + (b - a) * t
                    + v((ph + 4.6 * t).cos(), (ph + 4.6 * t).sin(), 0.0)
                        * (0.62 * (0.45 + 0.75 * (PI * (t * 0.9 + 0.1).min(1.0)).sin()))
            })
            .collect::<Vec<_>>();
        f.add(rod_part(cfg, &pts, &ts.iter().copied().map(|t| 0.42 + 0.2 * t).collect::<Vec<_>>()), 0.16);
    }
    for sg in [-1.0, 1.0] {
        // curls thrown off it, over the pillow
        let d = v(PILLOW[2].to_radians().cos(), PILLOW[2].to_radians().sin(), 0.0) * sg;
        let o = a + UP * 0.1;
        f.add(
            rod_part(
                cfg,
                &[
                    o,
                    o + d * 0.9 + UP * 0.25,
                    o + d * 1.55 + UP * 0.75,
                    o + d * 1.4 + UP * 1.4,
                    o + d * 0.9 + UP * 1.3,
                    o + d * 0.95 + UP * 0.95,
                ],
                &[0.45, 0.42, 0.39, 0.36, 0.33, 0.31],
            ),
            0.15,
        );
    }
    // face
    f.add(ll.ell(v(0.0, 0.2, 0.2), v(1.35, 1.2, 1.55), M3::ID), 0.3);
    f.add(ll.ell(v(0.0, -0.25, -1.1), v(0.95, 0.9, 0.95), M3::ID), 0.35);
    for sx in [-1.0, 1.0] {
        f.add(ll.cone(v(sx * 1.05, -0.45, 0.55), v(sx * 0.3, -0.92, 0.98), 0.3, 0.3), 0.3); // brows, lifted in the middle
        f.add(ll.cone(v(sx * 1.0, -0.45, -0.3), v(sx * 0.62, -0.8, -0.42), 0.36, 0.3), 0.3); // cheekbones
        f.sub(ll.ell(v(sx * 1.15, -0.55, -1.05), v(0.35, 0.5, 0.5), M3::ID), 0.3); // sunken cheeks
    }
    f.add(ll.cone(v(0.0, -0.85, 0.55), v(0.0, -1.05, -0.15), 0.17, 0.23), 0.2); // nose
    f.sub(ll.ell(v(0.0, -1.0, -1.12), v(0.55, 0.8, 0.72), M3::ID), 0.08); // mouth, wailing
    for sx in [-1.0, 1.0] {
        f.sub(ll.ell(v(sx * 0.56, -1.05, 0.2), v(0.37, 0.6, 0.4), rot(0.0, sx * 32.0, 0.0)), 0.07); // empty eyes
        f.add(ll.cone(v(sx * 0.36, -0.72, -0.5), v(sx * 0.33, -0.78, -0.92), 0.21, 0.15), 0.03); // fangs
        f.add(
            rod_part(
                cfg,
                &[v(sx * 0.75, 0.0, 1.3), v(sx * 1.15, -0.25, 1.95), v(sx * 1.25, -0.55, 2.7), v(sx * 1.05, -0.8, 3.2)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.42, 0.37, 0.3, tr],
            ),
            0.1,
        );
        // an arm clutching back toward the pillow
        let h = ll.p(v(sx * 1.7, -0.6, -2.5));
        f.add(rod_part(cfg, &[ll.p(v(sx * 0.7, 0.3, -1.3)), ll.p(v(sx * 1.9, 0.1, -1.2)), h], &[0.42, 0.38, 0.36]), 0.2);
        for y in [-0.5, 0.0, 0.5] {
            f.add(
                rod_part(
                    cfg,
                    &[
                        h,
                        h + ll.r * v(sx * 0.15 + y * 0.4 * sx, y - 0.2, -0.45),
                        h + ll.r * v(y * 0.5 * sx, y * 1.2 - 0.25, -0.95),
                    ],
                    &[tr, tr, tr],
                ),
                0.05,
            );
        }
    }
    // the crown, drawn out thin and twisted, and into the trunk
    let e = tip + dirn * 0.05;
    let s0 = ll.p(v(0.0, 0.35, 0.8));
    let mid = s0 * 0.62 + e * 0.38;
    let mid = v(mid[0], mid[1], e[2].max(s0[2]) + 0.6);
    let axis = monster::loft::curve(
        &[
            (s0, 1.05),
            (s0 * 0.55 + mid * 0.45 + UP * 0.35, 0.78),
            (mid, 0.5),
            (e + dirn * 1.0 + (mid - e).zip(v(0.3, 0.3, 0.0), |a, b| a * b), 0.38),
            (e, 0.34),
            (e - dirn * 0.6, 0.3),
        ]
        .map(|(p, r)| [p[0], p[1], p[2], r]),
        26,
    );
    let (line, rs) = axis.into_iter().map(|[x, y, z, r]| (v(x, y, z), r)).unzip::<V3, f64, Vec<V3>, Vec<f64>>();
    f.add(rod_part(cfg, &line, &rs.iter().map(|r| (r * 0.8).max(0.3)).collect::<Vec<_>>()), 0.2);
    let tt = gradient(&line);
    for j in 0..4 {
        let mut pts = Vec::new();
        for (i, (&q, &t)) in line.iter().zip(&tt).enumerate() {
            let u = t.cross(v(0.3, 1.0, 0.1)).unit();
            let vvv = t.unit().cross(u);
            let ph = 2.0 * PI * j as f64 / 4.0 + 0.17 * i as f64;
            pts.push(q + (u * ph.cos() + vvv * ph.sin()) * rs[i] * 0.85);
        }
        let pts = pts.into_iter().step_by(3).collect::<Vec<_>>();
        let rs = (0..pts.len()).map(|i| 0.42 - 0.2 * i as f64 / 8.0).collect::<Vec<_>>();
        f.add(rod_part(cfg, &pts, &rs), 0.07);
    }
}

fn props(cfg: &Cfg, f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3 + Copy) {
    let n1 = Noise3::new(1.1, 21);
    // pillow: puffed, piped, with a tassel at each corner
    let mm = rot(0.0, 0.0, PILLOW[2]);
    let ll = Local { c: vv(PILLOW[0], PILLOW[1], 1.75), r: mm, s: 1.0 };
    let fn_ = move |p: V3| {
        let V3([u, vvv, w]) = mm.inv(p - ll.c);
        let (a, b) = (u.abs() / 2.45, vvv.abs() / 1.6);
        let th = 0.95 * ((1.0 - a.powf(3.2)).clamp(0.0, 1.0) * (1.0 - b.powf(3.2)).clamp(0.0, 1.0)).sqrt() + cfg.pick(0.05, 0.3)
            - (if w > 0.0 { 0.3 * (-(u * u + vvv * vvv) / 0.9).exp() } else { 0.0 });
        let crease = 0.09 * (9.0 * vvv.atan2(u)).sin() * (-((a.hypot(b) - 0.75) / 0.25).powi(2)).exp();
        ((w.abs() - th + crease) * 0.6).max((u.abs() - 2.45).max(vvv.abs() - 1.6)) + 0.03 * n1.at(p)
    };
    f.add(Func(fn_, ll.c - V3::splat(3.2), ll.c + V3::splat(3.2)), 0.12);
    let cs = vec![[-2.4, -1.55], [2.4, -1.55], [2.4, 1.55], [-2.4, 1.55]];
    let mut seam = Vec::new();
    for ([x0, y0], [x1, y1]) in cs.iter().copied().zip(cs.iter().copied().cycle().skip(1)) {
        for t in [0.0, 0.25, 0.5, 0.75] {
            let k = 1.0 - 0.09 * (PI * t).sin();
            seam.push(ll.p(v((x0 + (x1 - x0) * t) * k, (y0 + (y1 - y0) * t) * k, 0.0)));
        }
    }
    f.add(loft::cord(&[&seam[..], &seam[..1]].concat(), &vec![0.28; seam.len() + 1]), 0.06);
    for [x, y] in cs.iter().copied() {
        let d = v(x, y * 1.2, 0.0).unit();
        let o = v(x, y, 0.0) + d * 0.2;
        f.add(ll.sphere(o, 0.34), 0.06);
        for j in [-1.0, 0.0, 1.0] {
            let e = (d + v(-d[1], d[0], 0.0) * 0.42 * j).unit();
            f.add(ll.cone(o, o + e * 0.85 + v(0.0, 0.0, -0.5), cfg.pick(0.31, 0.5), cfg.pick(0.34, 0.52)), 0.04);
        }
    }
    // candle stand
    let c = vv(-7.0, -5.8, MAT);
    for j in 0..3 {
        let a = 2.0 * PI * j as f64 / 3.0 + 0.5;
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(
            rod_part(
                cfg,
                &[c + UP * 0.95, c + d * 0.75 + UP * 0.95, c + d * 1.25 + UP * 0.45, c + d * 1.6 + UP * 0.2],
                &[0.34, 0.32, 0.3, 0.36],
            ),
            0.08,
        );
    }
    let prof = if !cfg.fdm {
        vec![[0.4, 0.55], [0.9, 0.95], [1.25, 1.62], [2.15, 1.75]]
    } else {
        vec![[0.2, 0.7], [0.7, 1.2], [0.95, 1.7], [2.15, 1.78]]
    };
    let (z, r) = prof.into_iter().map(|[z, r]| (z, r)).unzip::<f64, f64, Vec<f64>, Vec<f64>>();
    f.add(
        Func(
            move |p: V3| {
                (((p[0] - c[0]).hypot(p[1] - c[1]) - interp(p[2] - c[2], &z, &r)) * 0.7)
                    .max(c[2] + 0.3 - p[2])
                    .max((p[2] - c[2] - 2.15).min((p[2] - c[2] - 1.9).max((p[0] - c[0]).hypot(p[1] - c[1]) - 1.35)))
            },
            c - V3::splat(2.2),
            c + v(2.2, 2.2, 2.4),
        ),
        0.06,
    );
    f.add(Cone(c + UP * 1.5, c + UP * 4.1, 0.66, 0.8), 0.05); // a Japanese candle, wider at the top
    f.sub(Ellipsoid(c + UP * 4.95, v(0.5, 0.5, 0.3), M3::ID), 0.08);
    for (a, l) in [(0.3_f64, 1.6_f64), (1.5, 0.9), (2.7, 2.0), (3.9, 1.1), (5.2, 1.5)] {
        // wax
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(Cone(c + d * 0.66 + UP * 4.4, c + d * 0.62 + UP * (4.4 - l), 0.2, 0.27), 0.08);
    }
    f.add(rod_part(cfg, &[c + UP * 4.5, c + UP * 4.95, c + UP * 5.25 + v(0.2, 0.0, 0.0)], &[0.3, 0.3, 0.3]), 0.05);
    // folding fan, open on the mat
    let (p, yaw) = (vv(-9.2, 2.6, 0.0), 38.0_f64.to_radians());
    let fan = move |at: V3| {
        let (x, y) = (at[0] - p[0], at[1] - p[1]);
        let (r, th) = (x.hypot(y), y.atan2(x) - yaw);
        let n = 8.0;
        let s = th / 1.15 * n / 2.0;
        let pleat = 0.5 + 0.5 * (2.0 * PI * s).cos();
        let leaf = ((th.abs() - 1.15).max(0.0) * r + (r - 5.0).max(1.9 - r)).max(-9.0);
        let rib = (((modulo(s, 1.0) - 0.5).abs() - 0.24) * r * 2.3 / n).max((th.abs() - 1.15) * r).max((r - 2.2).max(-r));
        let g = leaf.max(at[2] - p[2] - MAT - 0.26 - 0.2 * pleat);
        let q = rib.max(at[2] - p[2] - MAT - 0.28);
        g.min(q).max(p[2] - at[2]) * 0.75
    };
    f.add(Func(fan, p + v(-1.0, -5.5, 0.0), p + v(5.6, 5.6, 1.2)), 0.03);
    f.add(Cone(p, p + UP * (MAT + 0.3), 0.42, 0.42), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8181;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(25.0);
    let h = cfg.vox(cfg.pick(0.085, 0.09));
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 20.5), h);
    // body
    let barrel = loft::Loft::new(
        &[
            (vv(0.0, 8.9, 9.7), 1.3, 1.1, 1.5),
            (vv(0.0, 7.4, 10.1), 2.3, 1.8, 2.4),
            (vv(0.0, 4.8, 9.8), 2.35, 1.6, 2.5),
            (vv(0.0, 1.8, 9.5), 2.75, 1.75, 3.2),
            (vv(0.0, -1.2, 9.8), 2.85, 2.35, 3.4),
            (vv(0.0, -3.2, 10.2), 2.2, 2.2, 2.7),
        ],
        UP,
        34,
    );
    f.add(&barrel, 0.0);
    let neck = loft::Loft::new(
        &[(vv(0.0, -0.8, 10.6), 2.4, 2.3, 2.9), (vv(0.15, -2.9, 11.6), 2.05, 1.9, 2.3), (vv(0.4, -4.5, 12.6), 1.75, 1.5, 1.9)],
        UP,
        20,
    );
    f.add(&neck, 0.9);
    let zq = MAT + 0.45;
    let jt = |sx: f64, a: V3, b: V3, c: V3, d: V3| [a, b, c, d].map(|q| vv(sx * q[0], q[1], q[2]));
    let fore = Pair([
        jt(-1.0, v(1.9, -1.9, 8.8), v(2.75, 0.2, 6.2), v(2.75, -0.9, 3.0), v(2.8, -1.7, MAT - 0.1)),
        jt(1.0, v(1.9, -2.6, 9.0), v(2.75, -1.4, 6.3), v(2.8, -3.9, 3.4), v(2.7, -4.7, zq)),
    ]);
    let hind = Pair([
        jt(-1.0, v(1.7, 7.4, 9.6), v(2.75, 5.4, 6.0), v(2.6, 9.0, 4.2), v(2.6, 8.4, MAT - 0.1)),
        jt(1.0, v(1.7, 7.0, 9.6), v(2.75, 3.9, 6.5), v(2.6, 7.0, 4.0), v(2.7, 5.9, MAT - 0.1)),
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr, pa] = fore[sx];
        f.add(loft::muscle(barrel.surf(0.78, 25.0, sx, -0.6), sh + v(sx * 0.3, 0.0, -0.4), 0.9, 1.6, 0.62), 0.5);
        f.add(loft::muscle(sh + v(0.0, -0.5, 0.4), el, 1.15, 1.45, 0.75), 0.45);
        f.add(loft::muscle(barrel.surf(0.66, 82.0, sx, -0.4), el + v(0.0, 0.5, 0.2), 0.85, 1.15, 0.6), 0.45);
        f.add(Cone(el, wr, 1.08, 0.82), 0.35);
        f.add(loft::muscle(el, el + (wr - el) * 0.75, 1.15, 1.25, 0.55), 0.3);
        paw(cfg, &mut f, wr, pa, sx * 5.0 + 4.0, 0.74);
        let [hp, st, ho, pa] = hind[sx];
        f.add(loft::muscle(hp + v(0.0, 0.5, 0.9), st + v(0.0, 0.3, 0.1), 1.45, 2.1, 0.62), 0.6);
        f.add(loft::muscle(hp + v(0.0, 1.2, 0.0), st + (ho - st) * 0.45 + v(0.0, 0.5, 0.3), 1.0, 1.2, 0.6), 0.5);
        f.add(Sphere(st, 1.0), 0.4);
        f.add(loft::muscle(barrel.surf(0.42, 112.0, sx, -0.7), st + v(-sx * 0.5, 0.1, 0.3), 0.6, 1.0, 0.6), 0.7);
        f.add(Cone(st, ho, 1.05, 0.68), 0.35);
        f.add(loft::muscle(st, st + (ho - st) * 0.65, 1.0, 1.15, 0.6), 0.35);
        f.add(Ellipsoid(ho, v(0.7, 0.85, 0.85), M3::ID), 0.2);
        let w = pa + v(0.0, 0.4, 1.5);
        f.add(Cone(ho, w, 0.72, 0.74), 0.2);
        paw(cfg, &mut f, w, pa, sx * 5.0, 0.72);
    }
    // short coat
    let coat = Noise3::new(0.4, seed);
    f.ripple(0.3, |q| cfg.pick(0.07, 0.04) * coat.at(v(q[0], 0.2 * (0.8 * q[1] - 0.6 * q[2]), 0.6 * q[1] + 0.8 * q[2])));
    // tiger stripes: tapered grooves over the back and round the legs
    let g = cfg.pick(0.21, 0.22);
    let groove = |f: &mut Field, pts: &[V3], w: f64| {
        let n = pts.len();
        f.sub(
            loft::cord(
                pts,
                &(0..n).map(|i| w * (0.25 + 0.75 * (PI * (0.12 + 0.76 * i as f64 / (n as f64 - 1.0))).sin())).collect::<Vec<_>>(),
            ),
            0.1,
        );
    };
    for sx in [-1.0, 1.0] {
        for (i, t) in linspace(0.2, 0.62, 7).enumerate() {
            for (a0, a1, dt) in [(8.0, 62.0, 0.0), (48.0, 112.0, 0.028)] {
                let (a0, a1) = (a0 + rng.uniform(-3.0, 6.0), a1 + rng.uniform(-8.0, 8.0));
                let mut pts = Vec::new();
                for a in linspace(a0, a1, 8) {
                    let c = barrel.station(t + dt + 0.014 * (a * 0.07 + i as f64).sin()).c;
                    pts.push(skin(&f, c, v(sx * a.to_radians().sin(), 0.0, a.to_radians().cos()), 4.0));
                }
                let hc = hind[sx][0] * 0.62 + hind[sx][1] * 0.38;
                let pts =
                    pts.iter().copied().filter(|&q| (q[1] - hc[1]).hypot(q[2] - hc[2]) > 2.05).map(|q| q).collect::<Vec<_>>();
                if pts.len() > 3 && step(&pts) < 1.3 {
                    groove(&mut f, &pts, g);
                }
            }
        }
        let marks: [(V3, V3, &[f64]); 4] = [
            (fore[sx][0], fore[sx][1], &[0.45, 0.8]),
            (fore[sx][1], fore[sx][2], &[0.15, 0.4, 0.65, 0.9]),
            (hind[sx][0], hind[sx][1], &[0.68, 0.9]),
            (hind[sx][1], hind[sx][2], &[0.3, 0.55, 0.8]),
        ];
        for (a, b, ts) in marks {
            for t in ts.iter().copied() {
                for (q0, q1) in [(-75.0, 20.0), (45.0, 130.0)] {
                    let mut pts = Vec::new();
                    for q in linspace(q0, q1, 7) {
                        let qr = q.to_radians();
                        pts.push(skin(&f, a + (b - a) * (t + 0.05 * (qr * 2.0).sin()), v(sx * qr.cos(), qr.sin(), 0.15), 3.0));
                    }
                    if step(&pts) < 1.1 {
                        groove(&mut f, &pts, g);
                    }
                }
            }
        }
    }
    // spiral curls on shoulder and haunch, as the carvers cut them
    for sx in [-1.0, 1.0] {
        for (c, r0, sp) in
            [(barrel.station(0.74).c + v(0.0, -0.1, -0.7), 1.45, 1.0), (hind[sx][0] * 0.62 + hind[sx][1] * 0.38, 1.5, -1.0)]
        {
            let mut pts = Vec::new();
            for q in linspace(0.0, 3.3 * PI, 34) {
                let r = r0 * (1.0 - q / (3.3 * PI)).powf(0.8) + 0.12;
                let o = v(0.0, c[1] + sp * r * q.cos(), c[2] + r * q.sin());
                pts.push(skin(&f, o + v(sx * 1.2, 0.0, 0.0), v(sx * 1.0, 0.0, 0.0), 4.0) - v(sx * 0.02, 0.0, 0.0));
            }
            f.add(loft::cord(&pts, &vec![cfg.pick(0.22, 0.26); pts.len()]), 0.06);
        }
    }
    // mane, flame tufts, tail
    let tuft = |rng: &mut Rng,
                f: &mut Field,
                mut o: V3,
                nrm: V3,
                flow: V3,
                ll: f64,
                w: f64,
                lift: f64,
                k: f64,
                t: f64,
                bend: Option<V3>| {
        let nrm = nrm.unit();
        for _ in 0..3 {
            o = o - nrm * f.sample(o).clamp(-0.2, 0.8);
        }
        let flow = (flow - nrm * flow.dot(nrm)).unit();
        let d = (flow + nrm * lift + V3(std::array::from_fn(|_| rng.uniform(-0.08, 0.08)))).unit();
        let b = match bend {
            Some(b) => b.unit(),
            None => (flow - nrm * 0.1 + V3(std::array::from_fn(|_| rng.uniform(-0.1, 0.1)))).unit(),
        };
        f.add(
            lock(
                cfg,
                o - nrm * 0.2,
                d,
                ll * rng.uniform(0.88, 1.12),
                w,
                d.cross(nrm),
                b,
                t,
                9,
                rng.uniform(0.07, 0.13) * rng.choice(&[-1.0, 1.0]),
            ),
            k,
        );
    };
    for (i, t) in linspace(0.06, 0.93, 7).enumerate() {
        for sx in [-1.0, 1.0] {
            for j in 0..6 {
                let ang = 10.0 + (j as f64 + 0.5 * (i % 2) as f64) * 160.0 / 6.0;
                let o = neck.surf(t, ang, sx, 0.0);
                let (nr, tt) = ((neck.surf(t, ang, sx, 0.5) - o).unit(), neck.station(t).t);
                tuft(
                    &mut rng,
                    &mut f,
                    o,
                    nr,
                    -tt - UP * (0.2 + 0.6 * ang.to_radians().sin()),
                    2.1 + (if ang > 120.0 { 0.6 } else { 0.0 }),
                    0.6,
                    0.5,
                    0.09,
                    0.3,
                    None,
                );
            }
        }
    }
    for (i, t) in linspace(0.14, 0.72, 11).enumerate() {
        // crest down the back
        let o = barrel.surf(t, 0.0, 1.0, 0.0);
        tuft(&mut rng, &mut f, o, UP, v(0.12 * (if i % 2 == 0 { 1.0 } else { -1.0 }), 1.0, 0.0), 1.7, 0.45, 0.8, 0.09, 0.3, None);
    }
    for sx in [-1.0, 1.0] {
        // flames, swept back and curling up
        for (o, ll) in [(fore[sx][1], 2.3), (fore[sx][2], 1.6), (hind[sx][2], 2.0)] {
            for m in 0..4 {
                let p = o + v(sx * (0.75 - 0.5 * m as f64), 0.75, 0.75 - 0.45 * m as f64);
                tuft(
                    &mut rng,
                    &mut f,
                    p,
                    v(sx * (0.5 - 0.3 * m as f64), 1.0, 0.0),
                    v(sx * 0.15, 0.4, -0.5),
                    ll * (1.0 - 0.12 * m as f64),
                    0.55,
                    0.9,
                    0.09,
                    0.3,
                    Some(v(sx * 0.15, 1.0, 0.75 - 0.35 * m as f64)),
                );
            }
        }
        for m in 0..4 {
            // belly fringe
            let o = barrel.surf(0.36 + 0.09 * m as f64, 165.0, sx, 0.0);
            tuft(&mut rng, &mut f, o, v(sx * 0.3, 0.0, -1.0), v(0.0, 1.0, -0.3), 1.6, 0.5, 0.5, 0.09, 0.3, None);
        }
    }
    let tl = loft::Loft::free(
        &[
            (v(0.0, 8.3, 10.6), 1.0),
            (v(0.1, 9.6, 11.4), 0.8),
            (v(0.3, 10.2, 13.0), 0.68),
            (v(0.1, 9.6, 14.6), 0.55),
            (v(-0.3, 8.7, 15.7), 0.55),
            (v(-0.5, 8.4, 16.9), 0.5),
        ]
        .into_iter()
        .map(|(p, r)| {
            (
                {
                    let q = p;
                    vv(q[0], q[1], q[2])
                },
                r,
                r,
                r,
            )
        })
        .collect::<Vec<_>>(),
        22,
    );
    f.add(&tl, 0.4);
    for i in 0..5 {
        let loft::Station { c, u: uu, s: ss, r, .. } = tl.station(0.2 + 0.08 * i as f64);
        groove(&mut f, &linspace(0.0, 2.0 * PI, 9).map(|q| c + (uu * q.cos() + ss * q.sin()) * r[0]).collect::<Vec<_>>(), 0.08);
    }
    for i in 0..20 {
        let t = 0.58 + 0.42 * i as f64 / 19.0;
        let loft::Station { c, t: tt, u: uu, s: ss, .. } = tl.station(t);
        let a = 2.4 * i as f64;
        let e = uu * a.cos() + ss * a.sin();
        let d = (tt * 0.8 + e * (0.95 - 0.5 * (i as f64 / 19.0))).unit();
        f.add(
            lock(
                cfg,
                c + e * 0.25,
                d,
                2.1 + 0.9 * i as f64 / 19.0,
                0.6,
                d.cross(e),
                (tt + UP * 0.6 - e * 0.15).unit(),
                0.32,
                9,
                0.13 * (if i % 2 == 1 { 1.0 } else { -1.0 }),
            ),
            0.09,
        );
    }
    // head
    let hl = Local { c: vv(0.55, -4.9, 13.1), r: rot(0.0, 0.0, 20.0) * rot(-4.0, 0.0, 0.0), s: 1.0 };
    head(cfg, &mut f, &hl);
    for sx in [-1.0, 1.0] {
        // beard along the jaw, curls between the ears
        for j in 0..4 {
            let o = hl.p(v(sx * (1.35 - 0.15 * j as f64), 0.5 - 0.5 * j as f64, -1.3 - 0.3 * j as f64));
            tuft(
                &mut rng,
                &mut f,
                o,
                hl.r * v(sx * 0.8, 0.0, -0.6),
                hl.r * v(sx * 0.1, 0.8, -0.7),
                1.7,
                0.45,
                0.5,
                0.09,
                0.3,
                None,
            );
        }
    }
    for (i, y) in [-0.5, 0.2, 0.9, 1.5].into_iter().enumerate() {
        let xs: &[f64] = if i % 2 == 0 { &[-0.45, 0.45] } else { &[-0.85, 0.0, 0.85] };
        for &x in xs {
            tuft(
                &mut rng,
                &mut f,
                hl.p(v(x, y, 1.75 - 0.12 * y)),
                hl.r * v(x * 0.4, -0.2, 1.0),
                hl.r * v(x * 0.3, 1.0, 0.0),
                1.9,
                0.5,
                0.85,
                0.09,
                0.3,
                None,
            );
        }
    }
    // the nightmare, the room
    let tp = hl.p(v(1.0, -5.65, -0.75));
    nightmare(cfg, &mut f, vv, tp, (hl.r * v(0.1, -0.15, 1.0)).unit());
    let top = floor();
    f.add(Func(move |p: V3| (p[2] - hh - top(p[0], p[1])) * 0.7, v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 1.0)), 0.0);
    let n1 = Noise2::new(1.5, seed + 3);
    let cover = move |p: V3| {
        let [e, z] = quilt(p[0], p[1], &n1);
        smax(e, (p[2] - hh - z) * 0.75, 0.55)
    };
    f.add(Func(cover, vv(-1.0, -rr, -0.4), vv(rr, 4.0, 2.0)), 0.05);
    props(cfg, &mut f, vv);
    if cfg.fdm {
        f.map(|_, d| d - 0.03);
    }
    f.map(|p, d| {
        d.max((hh - 0.55 - p[2]).max(if p[2] < hh + 3.0 {
            p[0].hypot(p[1]) - (r_top - 0.12)
        } else {
            p[0].hypot(p[1]) - (rr - 0.15)
        }))
    });
    f.fill_voids(); // sealed air pockets between locks
    let head_top = hl.p(v(0.0, -0.2, 2.0))[2] - hh;
    let m = f.to_solid()?.simplify(cfg.vox(0.004));
    let m = largest(m);
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}
