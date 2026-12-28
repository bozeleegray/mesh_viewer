//! Jiangshi, Medium, 25 mm base: the hopping corpse of Chinese folklore, a stiff revenant in the robes and
//! hat of a dead Qing official. It has thrown the lid off its coffin and comes down on it in one hop, feet together,
//! arms rigid before it, long nails reaching for the breath of the living. The paper talisman that held it still
//! has torn loose at the foot and curls away from its face.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{arange, arclen, gradient};
use crate::kits::loft::{self, Loft, Station};
use crate::kits::parts::Drum;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SLOPE: f64 = 32.0;
const YAW: f64 = 6.0;
/// Height, half width, half depth, y of the center.
const UNDER: [[f64; 4]; 5] =
    [[0.4, 3.75, 3.5, 1.5], [2.0, 3.6, 3.2, 1.15], [4.5, 3.3, 2.8, 0.75], [8.0, 2.95, 2.4, 0.3], [11.0, 2.7, 2.1, 0.1]];
const COAT: [[f64; 4]; 9] = [
    [6.4, 3.95, 3.35, 0.65],
    [8.5, 3.55, 2.95, 0.4],
    [11.0, 3.15, 2.5, 0.15],
    [13.5, 3.0, 2.3, 0.0],
    [16.0, 3.3, 2.3, 0.0],
    [17.8, 3.3, 2.05, 0.1],
    [18.9, 2.3, 1.6, 0.1],
    [19.7, 1.3, 1.25, 0.0],
    [20.1, 1.15, 1.15, -0.05],
];
/// `loft::cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> Loft {
    loft::cord(pts, &rs.iter().map(|&r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

/// Distance in the plane from (x, y) to a polyline.
fn seg_dist(x: f64, y: f64, path: &[[f64; 2]]) -> f64 {
    path.windows(2).fold(9.0, |d, w| {
        let (p, e) = (w[0], [w[1][0] - w[0][0], w[1][1] - w[0][1]]);
        let t = (((x - p[0]) * e[0] + (y - p[1]) * e[1]) / (e[0] * e[0] + e[1] * e[1] + 1e-9)).clamp(0.0, 1.0);
        d.min((x - p[0] - e[0] * t).hypot(y - p[1] - e[1] * t))
    })
}

fn line(cfg: &Cfg, x: f64, y: f64, path: &[[f64; 2]], w: f64) -> f64 {
    let w = cfg.pick(w, w * 1.45);
    1.0 - smoothstep(w, w + 0.12, seg_dist(x, y, path))
}

/// Rank badge, relief 0..1 on (u, v) in -1.65..1.65: a crane over waves under the sun, in a frame.
fn badge(cfg: &Cfg, u: f64, vv: f64) -> f64 {
    let m = u.abs().max(vv.abs());
    let h = 0.4 * (1.0 - smoothstep(1.62, 1.74, m));
    let h = h.max(smoothstep(1.28, 1.36, m) * (1.0 - smoothstep(1.62, 1.74, m)));
    let art = line(cfg, u, vv, &[[-0.75, 0.05], [-0.1, -0.2], [0.35, -0.05], [0.5, 0.45], [0.3, 0.8], [0.75, 0.75]], 0.15)
        .max(line(cfg, u, vv, &[[-0.1, -0.15], [-0.55, 0.85]], 0.2));
    let art = art.max(line(cfg, u, vv, &[[0.1, -0.1], [-0.95, 0.5]], 0.16));
    let art = art.max(line(cfg, u, vv, &[[0.0, -0.2], [0.1, -0.75]], 0.1));
    let art = art.max(1.0 - smoothstep(0.2, 0.3, (u - 0.85).hypot(vv - 0.15)));
    let art = art.max(1.0 - smoothstep(0.1, 0.22, (vv + 0.95 - 0.13 * (u * 6.5).cos()).abs()));
    if m < 1.3 { h.max(art) } else { h }
}

/// Hanging garment in a local frame: an elliptical section by height (rows as in `UNDER`), with folds that deepen toward
/// a ragged hem. The coat has the badge and the closing, the robe under it the wave hem.
struct Robe {
    at: Local,
    coat: bool,
    hem: f64,
    cfg: Cfg,
    /// Heights, half widths, half depths, centers.
    q: [Vec<f64>; 4],
    /// Azimuth, amplitude, start, drift.
    folds: Vec<[f64; 4]>,
    jag: Noise3,
}

impl Robe {
    fn new(cfg: &Cfg, at: &Local, rows: &[[f64; 4]], coat: bool, seed: u64, hem: f64) -> Robe {
        let half = |i: usize| loft::curve(&rows.iter().map(|r| v(r[i], r[i + 1], 0.0)).collect::<Vec<_>>(), 80);
        let (a, b) = (half(0), half(2));
        let column = |c: &[V3], k: usize| c.iter().map(|p| p[k]).collect::<Vec<f64>>();
        let mut rng = Rng::new(seed);
        let n = if coat { cfg.choose(11, 8) } else { cfg.choose(13, 10) };
        let fold = |i| {
            let t = (i as f64 + rng.uniform(-0.3, 0.3)) * 2.0 * PI / n as f64;
            [t, rng.uniform(0.65, 1.15), rng.uniform(0.0, 0.45), rng.uniform(-0.35, 0.35)]
        };
        let folds = (0..n).map(fold).collect();
        let q = [column(&a, 0), column(&a, 1), column(&b, 0), column(&b, 1)];
        Robe { at: *at, coat, hem, cfg: *cfg, q, folds, jag: Noise3::new(0.75, seed + 1) }
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        let r = self.q[1].iter().chain(&self.q[2]).fold(0.0, |a: f64, b| a.max(b.abs())) + 0.8;
        let mut box_ = (V3::splat(f64::MAX), V3::splat(f64::MIN));
        for x in [-r, r] {
            for y in [-r, r + 1.6] {
                for z in [self.q[0][0] - 0.4, self.q[0][79]] {
                    let p = self.at.p(v(x, y, z));
                    box_ = (box_.0.min(p), box_.1.max(p));
                }
            }
        }
        box_
    }
    fn pad(&self) -> f64 {
        0.6
    }
    fn at(&self, p: V3) -> f64 {
        let (cfg, q) = (&self.cfg, &self.q);
        let [x, y, z] = self.at.r.inv(p - self.at.c).0;
        let [a, b, cy] = [1, 2, 3].map(|k| interp(z, &q[0], &q[k]));
        let y0 = y - cy;
        let k0 = (x / a).hypot(y0 / b);
        let k1 = (x / (a * a)).hypot(y0 / (b * b)) + 1e-6;
        let d = if k0 < 0.3 { -0.7 * a.min(b) } else { k0 * (k0 - 1.0) / k1 };
        let th = (x / a).atan2(-y0 / b); // 0 in front
        let (z0, z1) = (q[0][0], q[0][79]);
        let down = ((z1 - z) / (z1 - z0)).clamp(0.0, 1.0); // 1 at the hem
        let mut h = 0.0;
        for &[t0, amp, start, drift] in &self.folds {
            let w = modulo(th - t0 - drift * (1.0 - down) + PI, 2.0 * PI) - PI;
            let wide = 0.13 + 0.05 * down;
            let crest = (-(w / wide).powi(2)).exp() - 0.35 * (-((w.abs() - 0.27) / 0.1).powi(2)).exp();
            h += amp * smoothstep(start, 1.0, down) * crest;
        }
        h *= if self.coat { 0.55 } else { 0.62 };
        let (front, back) = (th.abs() < 1.2, th.abs() > 1.9);
        let rel = if self.coat {
            let zb = z - 14.7;
            if front || back {
                h *= 1.0 - (1.0 - smoothstep(1.7, 2.3, x.abs())) * (1.0 - smoothstep(1.7, 2.3, zb.abs()));
            }
            let badged = x.abs() < 1.8 && zb.abs() < 1.8 && (front || back) && d.abs() < 1.4;
            let mut rel = if badged { 0.27 * badge(cfg, if back { -x } else { x }, zb) } else { 0.0 };
            if front && (x + 0.12).abs() < 0.35 && z < 12.9 {
                rel = -0.2 * (1.0 - smoothstep(0.05, 0.2, (x + 0.12).abs()));
            }
            rel + 0.15 * smoothstep(0.0, 0.1, z - z0) * (1.0 - smoothstep(0.55, 0.7, z - z0))
        } else {
            let (u, up) = (th * 3.4, z - z0);
            let stripes = 0.5 + 0.5 * ((u + 0.75 * up) * 2.0 * PI / cfg.pick(0.85, 1.3)).cos();
            let swell = (u * 1.7).sin().abs();
            let wave = 2.5 + 0.35 * swell;
            let cord = |q: f64| 0.2 * (1.0 - smoothstep(0.14, 0.27, q.abs()));
            let rel = if up < wave { 0.16 * smoothstep(0.35, 0.65, stripes) } else { 0.0 };
            rel.max(cord(up - wave)).max(if swell > 0.45 { cord(up - wave - 0.62) } else { 0.0 })
        };
        let rise = if self.coat { 0.0 } else { (-(th / 0.75).powi(2)).exp() };
        let hem = z0 + self.hem * (0.5 + 0.9 * self.jag.at(v(p[0], p[1], 0.0))) + rise;
        smax(0.93 * (d - h - rel), hem - z, cfg.pick(0.5, 0.9)).max(z - z1)
    }
}

/// Face, hat, talisman and feather, in the head's frame.
fn head_ops(cfg: &Cfg, at: &Local) -> Vec<Op> {
    let ee = |q: V3, rad: V3, rr: Option<M3>| at.ell(q, rad, rr.unwrap_or(M3::ID));
    let mut ops = vec![
        add(ee(v(0.0, 0.1, 0.55), v(1.6, 1.85, 1.7), None), 0.0),
        add(ee(v(0.0, -0.65, -0.75), v(1.2, 1.15, 1.35), None), 0.5),
        add(ee(v(0.0, -1.15, -1.75), v(0.72, 0.68, 0.5), None), 0.3),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(ee(v(s * 0.98, -1.2, -0.25), v(0.5, 0.5, 0.34), Some(rot(0.0, s * 20.0, 0.0))), 0.2));
        ops.push(sub(ee(v(s * 1.18, -1.15, -1.05), v(0.36, 0.55, 0.5), None), 0.25));
        ops.push(sub(ee(v(s * 0.62, -1.78, 0.28), v(0.56, 0.55, 0.48), None), 0.12));
        ops.push(add(Sphere(at.p(v(s * 0.62, -1.45, 0.26)), 0.4), 0.02));
        ops.push(add(
            loft::cord(
                &[at.p(v(s * 0.18, -1.82, 0.5)), at.p(v(s * 0.7, -1.82, 0.88)), at.p(v(s * 1.3, -1.3, 0.8))],
                &[0.22, 0.27, 0.2],
            ),
            0.1,
        ));
        ops.push(add(ee(v(s * 1.62, 0.1, 0.0), v(0.27, 0.5, 0.72), Some(rot(12.0, 0.0, s * 20.0))), 0.1));
        ops.push(sub(ee(v(s * 1.86, -0.05, 0.05), v(0.14, 0.25, 0.4), None), 0.05));
    }
    ops.push(add(Cone(at.p(v(0.0, -1.65, 0.5)), at.p(v(0.0, -2.1, -0.3)), cfg.pick(0.25, 0.42), cfg.pick(0.36, 0.5)), 0.12));
    ops.push(sub(ee(v(0.0, -1.8, -1.22), v(0.82, 0.8, 0.5), None), 0.08));
    for x in cfg.choose(&[-0.18, 0.18][..], &[]).iter().copied() {
        ops.push(add(Cone(at.p(v(x, -1.72, -0.75)), at.p(v(x, -1.75, -1.12)), 0.2, 0.17), 0.02));
    }
    for x in cfg.choose(&[-0.4, 0.0, 0.4][..], &[]).iter().copied() {
        ops.push(add(Cone(at.p(v(x, -1.55, -1.75)), at.p(v(x, -1.6, -1.42)), 0.2, 0.16), 0.02));
    }
    for s in [-1.0, 1.0] {
        ops.push(add(
            Cone(at.p(v(s * 0.46, -1.62, -0.8)), at.p(v(s * 0.44, -1.72, -1.6)), cfg.pick(0.28, 0.45), cfg.pick(0.22, 0.4)),
            0.03,
        ));
    }
    // winter hat, set back on the skull
    let hat = Local { c: at.p(v(0.0, 0.05, 1.05)), r: at.r * rot(-6.0, 0.0, 0.0), s: 1.0 };
    ops.push(add(Drum::new(hat.p(v(0.0, 0.0, 0.0)), hat.p(v(0.0, 0.0, 0.5)), 1.95, 2.05), 0.05));
    ops.push(add(Drum::new(hat.p(v(0.0, 0.0, 0.3)), hat.p(v(0.0, 0.0, 1.75)), 2.0, 2.62), 0.1));
    ops.push(sub(Drum::new(hat.p(v(0.0, 0.0, 1.15)), hat.p(v(0.0, 0.0, 2.3)), cfg.pick(1.72, 1.35), cfg.pick(1.9, 1.45)), 0.05));
    ops.push(add(Ring(hat.p(v(0.0, 0.0, 1.75)), hat.r.0[2].unit(), cfg.pick(2.4, 2.3), cfg.pick(0.3, 0.5)), 0.05));
    ops.push(add(Ellipsoid(hat.p(v(0.0, 0.0, 0.8)), v(1.95, 1.95, 1.65), hat.r), 0.05));
    let n = cfg.pick(16.0, 10.0);
    for i in 0..n as usize {
        // fur nap round the brim, silk fringe over the crown
        let mut a = 2.0 * PI * i as f64 / n;
        let o = v(a.sin(), -a.cos(), 0.0);
        ops.push(add(
            loft::cord(
                &[hat.p(o * 0.35 + v(0.0, 0.0, 2.5)), hat.p(o * 1.2 + v(0.0, 0.0, 2.25)), hat.p(o * 1.85 + v(0.0, 0.0, 1.4))],
                &[cfg.pick(0.2, 0.3), cfg.pick(0.24, 0.34), cfg.pick(0.2, 0.3)],
            ),
            0.05,
        ));
        a += PI / n;
        let o = v(a.sin(), -a.cos(), 0.0);
        ops.push(sub(
            loft::cord(&[hat.p(o * 2.28 + v(0.0, 0.0, 0.45)), hat.p(o * 2.78 + v(0.0, 0.0, 1.5))], &[0.13, 0.15]),
            0.08,
        ));
    }
    ops.push(add(Drum::new(hat.p(v(0.0, 0.0, 2.3)), hat.p(v(0.0, 0.0, 2.75)), 0.7, 0.55), 0.08));
    ops.push(add(Sphere(hat.p(v(0.0, 0.0, 3.1)), 0.55), 0.06));
    ops.push(add(Cone(hat.p(v(0.0, 0.0, 3.4)), hat.p(v(0.0, 0.0, 4.1)), 0.4, cfg.r_feature(0.28)), 0.05));
    // peacock feather from the finial, out over the brim and down behind
    let ff = cfg.pick(0.34, 0.5);
    let ft = Loft::new(
        &[
            (hat.p(v(0.1, 0.3, 2.45)), ff, 0.45, 0.45),
            (hat.p(v(0.5, 2.0, 2.5)), ff, 0.5, 0.5),
            (hat.p(v(0.9, 3.6, 1.8)), ff, 0.66, 0.66),
            (hat.p(v(1.2, 4.7, 0.6)), ff, 0.95, 0.95),
            (hat.p(v(1.35, 5.2, -0.6)), ff, 0.55, 0.55),
        ],
        hat.r.0[0],
        14,
    )
    .blade(cfg.pick(0.2, 0.0));
    let Station { c, s: ss, .. } = ft.station(0.74);
    ops.push(add(ft, 0.08));
    for s in [-1.0, 1.0] {
        ops.push(add(Ring(c + ss * s * (ff + 0.05), ss.unit(), 0.42, cfg.pick(0.13, 0.2)), 0.03));
    }
    // talisman, pasted on the brim, torn loose below
    let tal = Loft::new(
        &[
            (at.p(v(-0.62, -2.62, 2.75)), cfg.pick(0.31, 0.48), 0.78, 0.78),
            (at.p(v(-0.62, -2.68, 1.6)), cfg.pick(0.31, 0.48), 0.78, 0.78),
            (at.p(v(-0.68, -2.62, 0.5)), cfg.pick(0.31, 0.48), 0.78, 0.78),
            (at.p(v(-0.95, -2.95, -0.7)), cfg.pick(0.31, 0.48), 0.78, 0.78),
            (at.p(v(-1.45, -3.7, -1.6)), cfg.pick(0.31, 0.48), 0.76, 0.76),
            (at.p(v(-2.0, -4.6, -1.8)), cfg.pick(0.29, 0.45), 0.7, 0.7),
        ],
        at.r * v(1.0, 0.0, 0.0),
        14,
    )
    .blade(0.0);
    let g = cfg.pick(0.13, 0.19);
    let mut signs = Vec::new();
    let on = |[t, u]: [f64; 2]| {
        let Station { c, s: ss, u: uu, r, .. } = tal.station(t);
        let ss = if ss.dot(at.r * v(0.0, -1.0, 0.0)) > 0.0 { ss } else { -ss };
        c + uu * u + ss * (r[0] * 1.4 - 0.02)
    };
    for path in [
        vec![[0.07, -0.42], [0.07, 0.42]],
        vec![[0.16, -0.42], [0.21, 0.0], [0.16, 0.42]],
        vec![[0.07, 0.0], [0.36, 0.0]],
        vec![[0.36, 0.42], [0.36, -0.42], [0.47, -0.42], [0.47, 0.42], [0.36, 0.42]],
        vec![[0.47, 0.0], [0.56, 0.42], [0.64, -0.42], [0.72, 0.42], [0.8, -0.35]],
    ] {
        for (p0, p1) in path.windows(2).map(|w| (w[0], w[1])) {
            signs.push(add(Cone(on(p0), on(p1), g, g), 0.02));
        }
    }
    ops.push(add(tal, 0.03));
    ops.extend(signs);
    ops
}

/// Rigid arm: surcoat sleeve, court-robe sleeve, horse-hoof cuff, hand with long nails.
fn arm_ops(cfg: &Cfg, at: &Local, s: f64) -> Vec<Op> {
    let up = at.r * v(0.0, 0.0, 1.0);
    let lift = if s > 0.0 { 0.35 } else { 0.0 };
    let (sh, el, wr) = (v(s * 2.95, 0.2, 17.35), v(s * 3.3, -3.3, 17.7 + lift), v(s * 2.95, -5.65, 18.1 + lift));
    let mut ops = vec![add(Ellipsoid(at.p(sh), v(1.4, 1.5, 1.45), at.r), 1.0)];
    let m = (sh + el) / 2.0;
    ops.push(add(
        Loft::new(
            &[
                (at.p(sh + v(0.0, 0.3, 0.0)), 1.35, 1.35, 1.5),
                (at.p(m + v(0.0, 0.0, 0.05)), 1.35, 1.3, 1.9),
                (at.p(el), 1.45, 1.3, 2.7),
                (at.p(el + v(0.0, -1.0, 0.15)), 1.5, 1.3, 3.1),
            ],
            up,
            14,
        )
        .cap(0.15),
        0.4,
    ));
    let f = (wr - el).unit();
    let e2 = el + f * 1.2;
    ops.push(sub(
        Loft::new(
            &[
                (at.p(e2 - f * 1.4 - v(0.0, 0.0, 0.5)), 0.5, 0.5, 1.2),
                (at.p(e2 + f * 0.9 - v(0.0, 0.0, 0.3)), cfg.pick(0.88, 0.6), 0.85, cfg.pick(2.25, 1.95)),
            ],
            up,
            14,
        )
        .cap(0.2),
        0.08,
    ));
    for o in [-1.0, 1.0] {
        // folds hanging from the top of the arm, with grooves between them
        for (i, y) in [-0.7, 0.35, 1.4, 2.45].into_iter().enumerate() {
            let q = [
                at.p(el + v(o * 0.95, y + 0.2, 0.65)),
                at.p(el + v(o * 1.42, y, -0.3)),
                at.p(el + v(o * 1.3, y - 0.45, -1.75 + 0.33 * i as f64)),
            ];
            ops.push(add(loft::cord(&q, &[0.16, 0.34, 0.26]), 0.4));
            ops.push(sub(loft::cord(&q.map(|p| p + at.r * v(o * 0.12, 0.52, 0.0)), &[0.1, 0.24, 0.16]), 0.3));
        }
    }
    ops.push(add(cord(cfg, &[at.p(el - f * 1.0), at.p((el + wr) / 2.0), at.p(wr)], &[1.0, 1.02, 0.92]), 0.05));
    let (_, _, w) = frame(at.r * f, UP);
    for t in arange(1.6, 2.4, cfg.pick(0.5, 0.75)).collect::<Vec<_>>() {
        ops.push(add(Ring(at.p(el + f * t), w.unit(), 0.9, cfg.pick(0.17, 0.24)), 0.1));
    }
    // cuff flared over the back of the hand
    ops.push(add(
        Loft::new(
            &[
                (at.p(wr - f * 0.6 + v(0.0, 0.0, 0.25)), 1.0, 0.85, 1.0),
                (at.p(wr + f * 0.4 + v(0.0, 0.0, 0.35)), 1.2, 0.85, 0.75),
                (at.p(wr + f * 1.05 + v(0.0, 0.0, 0.55)), 1.12, 0.6, 0.35),
            ],
            up,
            14,
        )
        .cap(0.3),
        0.1,
    ));
    ops.push(add(Ring(at.p(wr - f * 0.55), w.unit(), 1.02, cfg.pick(0.2, 0.28)), 0.06));
    // hand
    let hh = wr + f * 1.35 - v(0.0, 0.0, 0.12);
    let side = v(1.0, 0.0, 0.0);
    ops.push(add(Ellipsoid(at.p(hh), v(0.95, 1.1, 0.48), at.r), 0.12));
    for (i, k) in [-1.5, -0.5, 0.5, 1.5].into_iter().enumerate() {
        let ll = [1.5, 1.85, 1.8, 1.35][if s > 0.0 { i } else { 3 - i }];
        let a = hh + f * 0.75 + side * k * cfg.pick(0.47, 0.6);
        let d = (f + side * k * cfg.pick(0.17, 0.21)).unit();
        let b = a + d * ll * 0.55 + v(0.0, 0.0, 0.28);
        let c = a + d * ll * 1.05 + v(0.0, 0.0, 0.02);
        ops.push(add(cord(cfg, &[at.p(a), at.p(b), at.p(c)], &[0.36, 0.36, 0.33]), 0.06));
        ops.push(add(Sphere(at.p(b), cfg.pick(0.4, 0.6)), 0.05));
        ops.push(add(
            loft::cord(
                &[
                    at.p(c + d * 0.05 + v(0.0, 0.0, 0.08)),
                    at.p(c + d * 0.85 + v(0.0, 0.0, -0.12)),
                    at.p(c + d * 1.4 + v(0.0, 0.0, -0.7)),
                ],
                &[cfg.pick(0.31, 0.5), cfg.pick(0.31, 0.5), cfg.pick(0.3, 0.48)],
            ),
            0.03,
        ));
    }
    let a = hh - side * s * 0.8 - f * 0.1;
    let b = a + v(-s * 0.45, -0.85, -0.45);
    ops.push(add(cord(cfg, &[at.p(a), at.p(b)], &[0.4, 0.34]), 0.1));
    ops.push(add(
        cord(cfg, &[at.p(b), at.p(b + v(-s * 0.1, -0.7, -0.35)), at.p(b + v(0.0, -1.1, -0.9))], &[0.3, 0.3, cfg.r_feature(0.22)]),
        0.03,
    ));
    ops
}

/// Queue flying up behind: three strands plaited along a curve, a tie and a tassel.
fn braid_ops(cfg: &Cfg, at: &Local) -> Vec<Op> {
    let q = loft::curve(
        &[
            at.p(v(0.0, 1.5, 20.2)),
            at.p(v(-0.4, 2.6, 18.9)),
            at.p(v(-1.0, 4.3, 18.3)),
            at.p(v(-1.7, 6.0, 19.0)),
            at.p(v(-2.0, 6.9, 20.9)),
            at.p(v(-1.7, 6.7, 22.9)),
        ],
        90,
    );
    let tt: Vec<V3> = gradient(&q).into_iter().map(V3::unit).collect();
    let s = arclen(&q);
    let ss: Vec<V3> = tt.iter().map(|t| t.cross(v(0.25, 0.7, 0.7)).unit()).collect();
    let uu: Vec<V3> = ss.iter().zip(&tt).map(|(s, t)| s.cross(*t)).collect();
    let taper = |i: usize| 1.0 - 0.3 * s[i] / s[89];
    let core: Vec<V3> = q.iter().step_by(9).copied().collect();
    let mut ops = vec![add(loft::cord(&core, &vec![cfg.pick(0.4, 0.46); core.len()]), 0.0)];
    for k in 0..3 {
        let strand = |i: usize| {
            let ph = 2.0 * PI * (s[i] / 2.3 + k as f64 / 3.0);
            q[i] + ss[i] * (cfg.pick(0.45, 0.52) * taper(i) * ph.cos()) + uu[i] * (0.27 * (2.0 * ph).sin())
        };
        let c: Vec<V3> = (0..90).step_by(3).map(strand).collect();
        let r: Vec<f64> = (0..90).step_by(3).map(|i| cfg.pick(0.36, 0.44) * taper(i)).collect();
        ops.push(add(loft::cord(&c, &r), 0.04));
    }
    let (e, t, side, above) = (q[89], tt[89], ss[89], uu[89]);
    ops.push(add(Ring(e, t, 0.36, cfg.pick(0.22, 0.3)), 0.05));
    let tip = e + t * 2.3 + above * 0.7;
    ops.push(add(loft::cord(&[e, e + t * 0.9, e + t * 1.7 + above * 0.25, tip], &[0.36, 0.62, 0.55, cfg.pick(0.32, 0.5)]), 0.08));
    for a in linspace(0.0, 2.0 * PI, 7).take(cfg.choose(6, 0)) {
        let o = side * a.cos() + above * a.sin();
        ops.push(sub(
            loft::cord(
                &[e + t * 0.45 + o * 0.62, e + t * 1.1 + o * 0.72, e + t * 1.7 + above * 0.25 + o * 0.66],
                &[0.1, 0.14, 0.1],
            ),
            0.06,
        ));
    }
    ops
}

/// Thick-soled court boots, toes down the slope of the lid; L maps the lid's frame (z = 0 on top) to the world.
fn boots_ops(cfg: &Cfg, at: &Local) -> Vec<Op> {
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * 1.12;
        ops.push(add(
            Loft::new(
                &[
                    (at.p(v(x, 1.5, 0.35)), 0.85, 0.35, 0.5),
                    (at.p(v(x, 0.0, 0.35)), 0.85, 0.35, 0.5),
                    (at.p(v(x * 1.05, -1.7, 0.35)), 0.98, 0.35, 0.5),
                    (at.p(v(x * 1.05, -2.8, 0.5)), 0.6, 0.3, 0.5),
                ],
                at.r.0[2],
                14,
            )
            .cap(0.6),
            0.0,
        ));
        ops.push(add(
            Loft::new(
                &[
                    (at.p(v(x, 1.4, 0.9)), 0.8, 0.9, 0.5),
                    (at.p(v(x, 0.0, 0.9)), 0.8, 0.95, 0.5),
                    (at.p(v(x * 1.05, -1.5, 0.85)), 0.88, 0.6, 0.4),
                    (at.p(v(x * 1.05, -2.6, 0.95)), 0.5, 0.35, 0.3),
                ],
                at.r.0[2],
                14,
            )
            .cap(0.6),
            0.06,
        ));
        ops.push(add(cord(cfg, &[at.p(v(x, 0.7, 1.0)), at.p(v(x, 0.9 + 1.4, 3.6))], &[0.95, 1.1]), 0.35));
        ops.push(add(
            loft::cord(&[at.p(v(x, -2.7, 1.25)), at.p(v(x, -1.6, 1.5)), at.p(v(x, -0.7, 2.0))], &[0.16, 0.2, 0.16]),
            0.08,
        ));
    }
    ops
}

/// Round longevity character on a plane: `at` maps (u, v).
fn shou_ops(cfg: &Cfg, at: impl Fn(f64, f64) -> V3, r0: f64) -> Vec<Op> {
    let g = cfg.pick(0.17, 0.26);
    let ring = linspace(0.0, 2.0 * PI, 25).map(|a| at(r0 * a.cos(), r0 * a.sin())).collect::<Vec<_>>();
    let mut ops = vec![add(loft::cord(&ring, &[g * 1.15; 25]), 0.02)];
    let k = r0 * 0.72;
    let paths = [
        vec![[0.0, k], [0.0, -k]],
        vec![[-k * 0.6, k * 0.62], [k * 0.6, k * 0.62]],
        vec![[-k, 0.12 * k], [k, 0.12 * k]],
        vec![[-k * 0.85, 0.12 * k], [-k * 0.85, -0.45 * k], [-0.35 * k, -0.45 * k], [-0.35 * k, -0.85 * k]],
        vec![[k * 0.85, 0.12 * k], [k * 0.85, -0.45 * k], [0.35 * k, -0.45 * k], [0.35 * k, -0.85 * k]],
    ];
    for p in &paths {
        ops.extend(p.windows(2).map(|w| add(Cone(at(w[0][0], w[0][1]), at(w[1][0], w[1][1]), g, g), 0.02)));
    }
    ops
}

/// Open coffin behind the figure and its lid sliding down in front, with the earth thrown up round them.
fn coffin_ops(cfg: &Cfg, hh: f64, lid: &Local, seed: u64) -> Vec<Op> {
    let mm = rot(0.0, 0.0, YAW);
    let at = Local { c: v(0.0, 5.7, hh), r: mm, s: 1.0 };
    let n = Noise3::new(1.1, seed);
    let mut ops = vec![
        add(Cuboid(at.p(v(0.0, 0.0, 1.9)), v(7.0, 2.65, 2.3), 0.25, mm), 0.0),
        add(Cuboid(at.p(v(0.0, 0.0, 0.5)), v(7.3, 2.95, 0.75), 0.2, mm), 0.1),
        add(Cuboid(at.p(v(0.0, 0.0, 3.85)), v(7.25, 2.9, 0.35), 0.15, mm), 0.08),
    ];
    for s in [-1.0, 1.0] {
        // raised end boards
        ops.push(add(Cuboid(at.p(v(s * 7.05, 0.0, 2.2)), v(0.5, 3.05, 2.65), 0.25, mm), 0.05));
        ops.push(add(Drum::new(at.p(v(s * 6.6, 0.0, 4.0)), at.p(v(s * 7.5, 0.0, 4.0)), 1.9, 1.9), 0.15));
        let nn = mm * rot(0.0, 0.0, 90.0 * s);
        ops.extend(shou_ops(cfg, |x, y| at.p(v(s * 7.58, 0.0, 2.9)) + nn * v(x, 0.0, y), 1.55));
    }
    ops.push(sub(Cuboid(at.p(v(0.0, 0.0, 4.4)), v(6.2, cfg.pick(1.9, 1.62), 2.9), 0.3, mm), 0.1));
    for y in [-0.95, 0.35, 1.45] {
        // burial quilt, dented where it lay
        ops.push(add(
            cord(
                cfg,
                &linspace(-5.4, 5.4, 9)
                    .map(|x| at.p(v(x, y + 0.35 * (x * 1.1 + y).sin(), 1.55 + 0.25 * (x * 0.9 + 2.0 * y).cos())))
                    .collect::<Vec<_>>(),
                &[0.85, 0.75, 0.6, 0.7, 0.55, 0.65, 0.75, 0.6, 0.8],
            ),
            0.35,
        ));
    }
    ops.push(add(Ellipsoid(at.p(v(-5.0, 0.0, 1.9)), v(0.95, 1.7, 0.8), mm), 0.15));
    for x in linspace(-5.4, 5.4, 5) {
        // panels and studs on the far side
        ops.push(add(Cuboid(at.p(v(x, 2.72, 2.2)), v(cfg.pick(0.22, 0.35), 0.2, 1.3), 0.08, mm), 0.05));
    }
    for x in linspace(-4.05, 4.05, 4) {
        ops.push(add(Ring(at.p(v(x, 2.65, 2.2)), mm.0[1].unit(), 0.62, cfg.pick(0.2, 0.28)), 0.03));
    }
    ops.push(add(Cuboid(lid.p(v(0.0, 0.0, -0.75)), v(7.3, 3.2, 0.65), 0.15, lid.r), 0.05));
    ops.push(add(
        Loft::new(
            &[
                (lid.p(v(-7.0, 0.0, -0.5)), 2.7, 0.5, 0.5),
                (lid.p(v(0.0, 0.0, -0.5)), 2.7, 0.5, 0.5),
                (lid.p(v(7.0, 0.0, -0.5)), 2.7, 0.5, 0.5),
            ],
            lid.r.0[2],
            14,
        )
        .cap(0.2),
        0.2,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(Cuboid(lid.p(v(s * 6.6, 0.0, -0.45)), v(0.5, 3.25, 0.65), 0.15, lid.r), 0.05));
        ops.extend(shou_ops(cfg, |x, y| lid.p(v(s * 4.35 + x, y - 0.1, 0.0)), 1.45));
        for y in [-2.4, 0.0, 2.4] {
            ops.push(add(Sphere(lid.p(v(s * 6.6, y, 0.15)), cfg.pick(0.36, 0.5)), 0.03));
        }
    }
    for (y, x0, x1) in [(-1.9, -6.0, 6.0), (1.7, -6.0, 6.0)] {
        // board joints, and splits where it landed
        ops.push(sub(loft::cord(&linspace(x0, x1, 7).map(|x| lid.p(v(x, y, 0.42))).collect::<Vec<_>>(), &[0.16; 7]), 0.05));
    }
    for pts in [
        vec![[-1.9, -1.0], [-2.5, -1.7], [-2.3, -2.4], [-2.9, -3.3]],
        vec![[1.9, -0.6], [2.5, -1.4], [2.2, -2.3], [2.7, -3.3]],
        vec![[0.0, -2.6], [0.2, -3.3]],
    ] {
        ops.push(sub(
            loft::cord(&pts.iter().map(|&[x, y]| lid.p(v(x, y, 0.1))).collect::<Vec<_>>(), &[0.2, 0.27, 0.27, 0.33][..pts.len()]),
            0.04,
        ));
    }
    let mut rng = Rng::new(seed + 9);
    for _ in 0..14 {
        // grain of the lid
        let (x, y) = (rng.uniform(-5.6, 2.0), rng.uniform(-2.8, 2.8));
        ops.push(sub(
            loft::cord(
                &linspace(0.0, rng.uniform(1.8, 3.8), 5)
                    .map(|u| lid.p(v(x + u, y + 0.1 * (2.0 * u + x).sin(), 0.22 + 0.1 * (1.0 - (y / 3.0).powi(2)))))
                    .collect::<Vec<_>>(),
                &[0.06, 0.12, 0.12, 0.12, 0.06],
            ),
            0.03,
        ));
    }
    // thrown earth, also filling the wedge under the lid
    for [x, y, a, b, h] in [
        [-7.6, 1.0, 2.2, 2.6, 1.6],
        [7.8, 1.4, 2.0, 2.4, 1.7],
        [-4.0, 0.8, 3.2, 1.8, 1.9],
        [0.0, 0.8, 3.6, 1.8, 1.9],
        [4.2, 0.9, 3.2, 1.8, 1.9],
        [-5.2, -3.4, 2.6, 1.2, 0.9],
        [3.6, -3.0, 2.6, 1.1, 0.8],
        [-3.4, 9.2, 3.4, 1.0, 0.9],
        [3.0, 9.6, 3.6, 0.9, 1.0],
    ] {
        ops.push(add(heap(cfg, v(x, y, hh), v(a, b, h), &n), 0.25));
    }
    let mut rng = Rng::new(seed);
    for _ in 0..16 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.8, 10.9));
        let k = rng.uniform(0.4, 0.75);
        ops.push(add(
            Cuboid(v(r * a.cos(), r * a.sin(), hh + 0.15), v(k, k * 0.8, k * 0.7), 0.15, {
                let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                rot(r[0], r[1], r[2])
            }),
            0.1,
        ));
    }
    ops
}

/// Heap of earth, roughened by noise.
struct Heap {
    body: Ellipsoid,
    n: Noise3,
    fine: f64,
}

impl Prim for Heap {
    fn bbox(&self) -> (V3, V3) {
        self.body.bbox()
    }
    fn pad(&self) -> f64 {
        0.5
    }
    fn at(&self, p: V3) -> f64 {
        self.body.at(p) - 0.28 * self.n.at(p) - self.fine * self.n.at(p * 2.7)
    }
}

fn heap(cfg: &Cfg, c: V3, r: V3, n: &Noise3) -> Heap {
    Heap { body: Ellipsoid(c, r, M3::ID), n: n.clone(), fine: cfg.pick(0.2, 0.1) }
}

/// Cash coin with a square hole.
fn coin(cfg: &Cfg, c: V3, n: V3, r: f64, t: f64) -> Vec<Op> {
    let (u, vv, w) = frame(n, UP);
    let mm = M3([u, vv, w]);
    vec![
        add(Drum::new(c - w * 0.75, c + w * t, r, r), 0.0),
        add(Ring(c + w * t * 0.8, w.unit(), r - 0.14, cfg.pick(0.15, 0.24)), 0.02),
        sub(Cuboid(c + w * t, v(0.2, 0.2, t * 0.8), 0.0, mm), 0.0),
    ]
}

/// Gravestone, censer, lantern, and the priest's bell and coin sword.
fn props(cfg: &Cfg, hh: f64) -> Vec<Op> {
    // gravestone, leaning, carved with two columns of writing
    let at = Local { c: v(8.1, -4.7, hh), r: rot(6.0, 7.0, 24.0), s: 1.0 };
    let mut ops = vec![
        add(Cuboid(at.p(v(0.0, 0.0, 0.3)), v(2.2, 1.15, 0.85), 0.2, at.r), 0.0),
        add(Cuboid(at.p(v(0.0, 0.0, 3.7)), v(1.65, cfg.pick(0.6, 0.7), 3.5), 0.15, at.r), 0.05),
        add(Drum::new(at.p(v(0.0, -0.6, 7.0)), at.p(v(0.0, 0.6, 7.0)), 1.65, 1.65), 0.05),
    ];
    ops.push(add(heap(cfg, v(8.2, -4.4, hh), v(2.7, 1.9, 0.8), &Noise3::new(1.0, 5)), 0.2));
    for s in [-1.0, 1.0] {
        ops.push(add(
            loft::cord(
                &[1.4, 4.2, 7.0].into_iter().map(|z| at.p(v(s * 1.4, -0.62, z))).collect::<Vec<_>>(),
                &[cfg.pick(0.16, 0.24); 3],
            ),
            0.03,
        ));
    }
    ops.push(add(
        loft::cord(
            &linspace(0.0, PI, 13).map(|a| at.p(v(1.4 * a.cos(), -0.62, 7.0 + 1.4 * a.sin()))).collect::<Vec<_>>(),
            &[cfg.pick(0.16, 0.24); 13],
        ),
        0.03,
    ));
    ops.extend(shou_ops(cfg, |x, y| at.p(v(x, -0.62, 7.05 + y)), 0.82));
    let glyphs = [
        vec![[-1.0, 0.9, 1.0, 0.9], [0.0, 1.0, 0.0, -1.0], [-1.0, 0.0, 1.0, 0.0], [-0.9, -1.0, 0.9, -1.0]],
        vec![
            [-1.0, 1.0, -1.0, -1.0],
            [-1.0, 1.0, 1.0, 1.0],
            [1.0, 1.0, 1.0, -1.0],
            [-1.0, 0.0, 1.0, 0.0],
            [-1.0, -1.0, 1.0, -1.0],
        ],
        vec![[0.0, 1.0, 0.0, 0.0], [-1.0, 0.4, 1.0, 0.4], [0.0, 0.3, -1.0, -1.0], [0.0, 0.3, 1.0, -1.0]],
    ];
    for (i, g) in glyphs.iter().enumerate() {
        let k = cfg.pick(0.62, 0.75);
        let z = 5.35 - i as f64 * 1.65;
        for [a, b, e, d] in g.iter() {
            ops.push(sub(
                Cone(
                    at.p(v(a * k, -0.68, z + b * k)),
                    at.p(v(e * k, -0.68, z + d * k)),
                    cfg.pick(0.18, 0.31),
                    cfg.pick(0.18, 0.31),
                ),
                0.02,
            ));
        }
    }
    ops.push(sub(
        loft::cord(
            &[
                at.p(v(-1.8, 0.66, 6.2)),
                at.p(v(-0.6, 0.68, 5.2)),
                at.p(v(-0.2, 0.68, 4.0)),
                at.p(v(0.9, 0.68, 3.2)),
                at.p(v(1.8, 0.66, 3.0)),
            ],
            &[0.22, 0.18, 0.2, 0.17, 0.2],
        ),
        0.03,
    ));
    for [x, y, h, k] in [[-1.6, 0.5, 2.6, 0.5], [1.5, 0.6, 7.7, 0.55], [-1.5, -0.6, 7.9, 0.4], [0.5, 0.75, 6.6, 0.45]] {
        ops.push(sub(Sphere(at.p(v(x, y, h)), k), 0.1));
    }
    // censer with three joss sticks
    let c = v(-3.6, -8.3, hh);
    let z = |h: f64| c + v(0.0, 0.0, h);
    ops.push(add(Ellipsoid(z(1.65), v(1.6, 1.6, 1.15), M3::ID), 0.0));
    ops.push(add(Drum::new(z(1.9), z(2.6), 1.3, 1.5), 0.15));
    ops.push(add(Ring(z(2.6), UP, 1.35, 0.28), 0.05));
    ops.push(sub(Drum::new(z(2.35), z(3.2), cfg.pick(0.92, 0.6), cfg.pick(0.92, 0.6)), 0.04));
    ops.push(add(Ring(z(1.65), UP, 1.58, cfg.pick(0.16, 0.24)), 0.05));
    for i in 0..3 {
        let a = 2.0 * PI * i as f64 / 3.0 - PI / 2.0;
        let o = v(a.cos(), a.sin(), 0.0);
        ops.push(add(cord(cfg, &[z(1.0) + o * 1.0, z(0.5) + o * 1.45, z(-0.2) + o * 1.4], &[0.55, 0.45, 0.42]), 0.12));
    }
    for s in [-1.0, 1.0] {
        ops.push(add(
            cord(
                cfg,
                &[z(2.4) + v(s * 1.35, 0.0, 0.0), z(2.9) + v(s * 2.0, 0.0, 0.0), z(3.4) + v(s * 1.75, 0.0, 0.0)],
                &[0.36, 0.36, 0.33],
            ),
            0.08,
        ));
    }
    for [x, y, h, tx, ty] in [[-0.5, 0.2, 5.2, -0.5, 0.1], [0.1, -0.3, 5.7, 0.05, -0.2], [0.5, 0.35, 4.4, 0.55, 0.2]] {
        ops.push(add(
            Cone(z(2.0) + v(x, y, 0.0), z(h) + v(x + tx, y + ty, 0.0), cfg.pick(0.38, 0.52), cfg.pick(0.38, 0.52)),
            0.08,
        ));
        ops.push(add(Sphere(z(h) + v(x + tx, y + ty, 0.0), cfg.pick(0.45, 0.55)), 0.05));
    }
    // paper lantern on its side, ribbed
    let (c, ax) = (v(-8.4, -4.4, hh + 1.75), v(0.45, 0.9, 0.08).unit());
    let (u, vv, w) = frame(ax, UP);
    let mm = M3([u, vv, w]);
    ops.push(add(Ellipsoid(c, v(1.95, 1.95, 1.9), mm), 0.0));
    for t in arange(-1.35, 1.4, cfg.pick(0.45, 0.68)).collect::<Vec<_>>() {
        ops.push(add(Ring(c + w * t, w.unit(), 1.93 * (1.0 - (t / 1.92).powi(2)).sqrt(), cfg.pick(0.15, 0.24)), 0.04));
    }
    for s in [-1.0, 1.0] {
        ops.push(add(Drum::new(c + w * s * 1.6, c + w * s * 2.15, 0.95, 0.85), 0.05));
    }
    ops.push(add(
        cord(cfg, &[c - w * 2.1, c - w * 2.7 - v(0.0, 0.0, 0.8), c - w * 3.4 + v(0.5, 0.0, -1.45)], &[0.4, 0.42, 0.55]),
        0.08,
    ));
    // coin sword: cash strung edge over edge on a grip
    let (a, b) = (v(-0.6, -6.0, hh + 0.55), v(6.0, -9.0, hh + 0.55));
    let d = (b - a).unit();
    let n = v(-d[1], d[0], 0.0);
    ops.push(add(Cone(a, b, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.0));
    for i in 0..6 {
        ops.extend(coin(
            cfg,
            a + d * (0.3 + 0.82 * i as f64) + v(0.0, 0.0, 0.18 + 0.07 * (i % 2) as f64),
            v(d[0] * -0.12, d[1] * -0.12, 1.0).unit(),
            cfg.pick(0.72, 0.85),
            cfg.pick(0.32, 0.5),
        ));
    }
    let g = a + d * 5.3;
    ops.push(add(cord(cfg, &[g - n * 1.35, g + v(0.0, 0.0, 0.15), g + n * 1.35], &[0.45, 0.42, 0.45]), 0.06));
    for t in [5.8, 6.25, 6.7] {
        ops.push(add(Ring(a + d * t, d.unit(), 0.42, 0.2), 0.04));
    }
    ops.push(add(Sphere(b, 0.6), 0.05));
    // hand bell, dropped mouth down on its side
    let (c, ax) = (v(1.2, -9.7, hh + 0.95), v(-0.75, 0.25, 0.22).unit());
    ops.push(add(Cone(c - ax * 0.9, c + ax * 0.6, 1.15, 0.75), 0.0));
    ops.push(sub(Cone(c - ax * 2.6, c - ax * 0.7, cfg.pick(0.85, 0.6), cfg.pick(0.35, 0.25)), 0.04));
    ops.push(add(Ring(c - ax * 1.1, ax.unit(), 1.08, cfg.pick(0.2, 0.3)), 0.04));
    ops.push(add(Cone(c + ax * 1.2, c + ax * 2.6, cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.08));
    ops.push(add(Sphere(c + ax * 2.7, 0.55), 0.05));
    // grave money and cash strewn about
    for [x, y, nx, ny] in [
        [-6.4, -7.6, 0.2, 0.1],
        [3.0, -5.2, -0.1, 0.2],
        [4.4, -4.6, 0.1, -0.2],
        [-1.6, -5.0, 0.15, 0.1],
        [-5.0, -5.6, -0.2, 0.1],
        [7.2, -8.0, 0.1, 0.1],
        [-9.6, 3.4, 0.2, 0.2],
        [0.4, -7.6, -0.2, 0.1],
    ] {
        ops.extend(coin(cfg, v(x, y, hh + 0.32), v(nx, ny, 1.0).unit(), cfg.pick(0.8, 0.95), cfg.pick(0.34, 0.5)));
    }
    ops
}

/// String of court beads laid on the surcoat, swung to its left by the hop.
fn bead_ops(cfg: &Cfg, f: &Field, at: &Local) -> Vec<Op> {
    let out = at.r * v(0.0, -1.0, 0.0);
    let gap = cfg.pick(0.72, 0.95);
    let (mut ops, mut last): (Vec<Op>, Option<V3>) = (Vec::new(), None);
    for u in linspace(0.0, 1.0, 200) {
        let (sin, cos) = (2.0 * PI * u).sin_cos();
        let x = 2.3 * sin.signum() * sin.abs().powf(0.8) + 0.2 * (1.0 - cos);
        let Some(q) = f.surface_point(at.p(v(x, 0.0, 15.4 + 3.7 * cos)), out, 4.2) else { continue };
        if last.is_none_or(|p| (q - p).len() >= gap) {
            let r = cfg.pick(0.36, 0.46) + if ops.len() % 9 == 4 { 0.17 } else { 0.0 };
            ops.push(add(Sphere(q + out * 0.1, r), 0.04));
            last = Some(q);
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2828;
    let diam = 25.0;
    let (_, hh, _) = base_dims(25.0);
    let mut f = Field::new(v(-12.3, -12.6, hh - 0.9), v(12.3, 12.3, hh + 32.0), cfg.vox(0.085));
    let lid = Local { c: v(0.0, -0.1, hh + 2.95), r: rot(SLOPE, 0.0, YAW), s: 1.0 };
    let mut ops = coffin_ops(cfg, hh, &lid, seed);
    ops.extend(props(cfg, hh));
    f.apply_ops(&ops);
    f.within(11.9);
    // the figure, leaning into its leap
    let at = Local { c: v(0.0, 0.55, hh + 3.1), r: rot(3.5, 0.0, 0.0), s: 1.0 };
    let mut ops = boots_ops(cfg, &lid);
    ops.push(add(Robe::new(cfg, &at, &UNDER, false, seed + 1, 0.55), 0.05));
    ops.push(add(Robe::new(cfg, &at, &COAT, true, seed + 2, 0.3), cfg.pick(0.3, 0.6)));
    for s in [-1.0, 1.0] {
        ops.extend(arm_ops(cfg, &at, s));
    }
    for z in [12.2, 10.6, 9.0] {
        // toggles
        ops.push(add(
            loft::cord(
                &[at.p(v(-0.75, -2.45 - (12.2 - z) * 0.12, z)), at.p(v(0.5, -2.45 - (12.2 - z) * 0.12, z))],
                &[cfg.pick(0.27, 0.36), cfg.pick(0.3, 0.4)],
            ),
            0.05,
        ));
    }
    ops.push(add(Cone(at.p(v(0.0, 0.0, 19.4)), at.p(v(0.0, -0.3, 21.4)), 1.0, 0.95), 0.1));
    ops.push(add(Ring(at.p(v(0.0, -0.05, 20.05)), at.r.0[2], 1.1, 0.3), 0.06));
    f.apply_ops(&ops);
    let beads = bead_ops(cfg, &f, &at);
    f.apply_ops(&beads);
    let head = Local { c: at.p(v(0.0, -0.75, 22.3)), r: at.r * rot(-4.0, 0.0, 7.0), s: 1.0 };
    let mut ops = head_ops(cfg, &head);
    ops.extend(braid_ops(cfg, &at));
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    f.map(|_, d| d - cfg.pick(0.03, 0.125)); // grow the thin parts to the print minimum
    f.fill_voids();
    let head_top = head.p(v(0.0, 0.1, 2.25))[2] - hh;
    // merge the flat runs of voxel facets, far below print resolution
    let m = if cfg.draft { f.to_solid()? } else { f.to_solid()?.simplify(0.006) };
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    // without the pocket sealed between the earth and the base
    figure(largest(base.union(&m)), &[("head_top", head_top)])
}
