//! Bean-nighe, Medium, 25 mm base: the washer at the ford of Scottish Highland folklore, a small, stooped
//! crone who kneels at a lonely stream washing the grave-clothes of those about to die. She has one nostril, one
//! long front tooth and the webbed feet of a duck. She looks up here from her wringing, at whoever has come to ask
//! whose shroud it is.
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
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::human::Pchip;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord;
use crate::kits::parts::Boulder;
use crate::kits::parts::TwistSleeve;
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// top of the rock she kneels on, above the base top
const BANK: f64 = 2.2;
/// washing stone: middle and top
const STONE: V3 = v(-5.3, -6.0, 2.3);
const HEAD: V3 = v(-0.1, -2.2, 14.3);
const HROT: M3 = M3([
    v(0.9702957262759965, -0.24192189559966773, 0.0),
    v(0.23894343561846598, 0.958349775772093, -0.15643446504023087),
    v(0.037844922319652606, 0.1517876928708078, 0.9876883405951378),
]);
const HS: f64 = 1.16;
const SH: Pair<V3> = Pair([v(-2.6, 0.5, 11.6), v(2.6, 0.4, 11.4)]);
const EL: Pair<V3> = Pair([v(-5.0, -1.2, 8.6), v(5.0, -1.4, 7.9)]);
const FIST: Pair<V3> = Pair([v(-2.9, -5.2, 9.5), v(2.9, -5.3, 8.5)]);
fn lift(q: V3, h: f64) -> V3 {
    q + v(0.0, 0.0, h)
}

/// `cord`, never thinner than 1.05 mm on FDM.
fn tube(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    cord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.53))).collect::<Vec<_>>())
}

/// Uneven cloth folds round an axis, -1..1: broad rounded ridges with narrower valleys.
fn folds(th: f64, n: f64, p: [f64; 3], warp: f64) -> f64 {
    let q = n * th + warp * n * 0.3 * (2.0 * th + p[0]).sin() + 0.55 * (3.0 * th + p[1]).sin();
    (1.0 - 2.0 * (q / 2.0 + p[2]).sin().abs().powf(1.5)) * -(0.75 + 0.25 * (2.0 * th + p[1]).sin())
}

/// The three phases of the folds of one seed.
fn phases(seed: u64) -> [f64; 3] {
    let mut rng = Rng::new(seed);
    std::array::from_fn(|_| rng.uniform(0.0, 2.0 * PI))
}

fn rocks(h: f64) -> (Op, Vec<Op>) {
    let r = |x: f64, y: f64, a: f64, b: f64, top: f64, seed: u64| {
        add(Boulder::faceted(v(x, y, h + 0.4), v(a, b, 12.0), h + top, seed, 15), 0.12)
    };
    (
        r(0.3, 4.4, 10.5, 8.6, BANK, 6),
        vec![
            r(STONE[0], STONE[1], 3.9, 3.3, STONE[2], 11),
            r(7.6, -3.2, 1.8, 1.5, 1.75, 23),
            r(6.5, -7.8, 1.2, 1.0, 1.35, 31),
            r(-9.3, -1.6, 1.6, 1.6, 1.9, 41),
        ],
    )
}

/// Current running from her left to her right, bunching up on the stones, with rings under the drip.
fn water(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let k = ((h + 1.0 - f.lo[2]) / f.h).round_ties_even() as usize;
    let (n1, n2) = (Noise2::new(2.6, seed), Noise2::new(0.8, seed + 1));
    let [nx, ny, nz] = f.n;
    let (lo, hh) = (f.lo, f.h);
    let level: Vec<f64> = (0..nx * ny)
        .map(|i| {
            let dr = f64::from(f.d[i * nz + k]).max(0.0);
            let (x, y) = (lo[0] + hh * (i / ny) as f64, lo[1] + hh * (i % ny) as f64);
            let s = y + 0.75 * n1.at(x * 0.55, y) + 0.35 * (x * 0.55).sin();
            let w = 0.95 + 0.13 * (s * 4.6).sin() * (0.6 + 0.4 * n1.at(x * 0.4 + 9.0, y)) + 0.1 * n1.at(x * 0.8, y * 1.6);
            let q = (x - 0.1).hypot(y + 6.0);
            let ring = (-(q / 2.3).powi(4)).exp();
            let w = w * (1.0 - ring) + ring * (0.95 + 0.17 * (q * 2.0 * PI / 1.05).cos());
            let lace = (1.0 - (n2.at(x, y) / 0.5).powi(2)).clamp(0.0, 1.0).powi(2);
            let w = w + (-(dr / 0.6).powi(2)).exp() * (0.22 + cfg.pick(0.22, 0.1) * lace);
            w * (1.0 - 0.6 * smoothstep(9.6, 11.6, x.hypot(y)))
        })
        .collect();
    f.map(|p, d| {
        let [i, j] = [0, 1].map(|a| ((p[a] - lo[a]) / hh).round() as usize);
        d.min(0.8 * (p[2] - h - level[i * ny + j]))
    });
}

/// Rushes out of a cleft at the back of the bank, two of them in flower.
fn rush_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let mut rng = Rng::new(5);
    let mut ops: Vec<Op> = Vec::new();
    for (c, n, hh) in [((-7.6, 5.2), 7, 6.4), ((7.4, 6.6), 6, 5.2)] {
        let foot = lift(v(c.0, c.1, BANK), h);
        ops.push(add(Ellipsoid(foot, v(1.3, 1.2, 0.7), M3::ID), 0.4));
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.3, 0.3);
            let o = v(a.cos(), a.sin(), 0.0);
            let l = hh * rng.uniform(0.7, 1.0);
            let b = foot + o * 0.6;
            let p =
                vec![b, b + o * 0.25 + v(0.0, 0.0, l * 0.5), b + o * (0.55 + 0.12 * l * rng.uniform(0.3, 1.0)) + v(0.0, 0.0, l)];
            ops.push(add(tube(cfg, &p, &[0.42, 0.36, 0.31]), 0.15));
            if i % 3 == 0 {
                // seed head
                ops.push(add(Cone(p[1] * 0.4 + p[2] * 0.6, p[1] * 0.1 + p[2] * 0.9, 0.52, 0.5), 0.05));
            }
        }
    }
    ops
}

/// Gaussian blur of an nx by ny sheet, sigma in cells, cut at 4 sigma and mirrored at the edges.
fn blur_sheet(a: &[f64], [nx, ny]: [usize; 2], sigma: f64) -> Vec<f64> {
    let radius = (4.0 * sigma + 0.5) as isize;
    let w: Vec<f64> = (-radius..=radius).map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp()).collect();
    let total: f64 = w.iter().sum();
    let mirror = |i: isize, n: usize| {
        let i = i.rem_euclid(2 * n as isize) as usize;
        if i < n { i } else { 2 * n - 1 - i }
    };
    let pass = |a: &[f64], along_x: bool| -> Vec<f64> {
        (0..nx * ny)
            .map(|at| {
                let (i, j) = (at / ny, at % ny);
                let sum: f64 = (-radius..=radius)
                    .zip(&w)
                    .map(|(o, w)| {
                        let q = if along_x { mirror(i as isize + o, nx) * ny + j } else { i * ny + mirror(j as isize + o, ny) };
                        w * a[q]
                    })
                    .sum();
                sum / total
            })
            .collect()
    };
    pass(&pass(a, true), false)
}

/// A dead man's shirt spread on the washing stone, following its top and hanging over the front edge.
fn shirt(cfg: &Cfg, f: &mut Field, h: f64) {
    let lo = [STONE[0] - 4.6, STONE[1] - 4.6];
    let i0: [usize; 2] = std::array::from_fn(|a| ((lo[a] - f.lo[a]) / f.h).max(0.0) as usize);
    let i1: [usize; 2] = std::array::from_fn(|a| (i0[a] + (9.2 / f.h) as usize).min(f.n[a]));
    let k1 = ((h + 4.0 - f.lo[2]) / f.h) as usize;
    let [nx, ny] = [i1[0] - i0[0], i1[1] - i0[1]];
    let (flo, fh) = (f.lo, f.h);
    let [_, fy, fz] = f.n;
    let top: Vec<f64> = (0..nx * ny)
        .map(|at| {
            let base = ((i0[0] + at / ny) * fy + i0[1] + at % ny) * fz;
            let down = (0..k1).position(|j| f.d[base + k1 - 1 - j] < 0.0).unwrap_or(0);
            flo[2] + fh * (k1 - 1 - down) as f64
        })
        .collect();
    let top = blur_sheet(&top, [nx, ny], 0.35 / fh);
    let m = rot(0.0, 0.0, 32.0);
    let (wob_noise, wr_noise) = (Noise2::new(0.9, 71), Noise2::new(0.8, 72));
    let slope = |at: usize, step: usize, i: usize, n: usize| {
        let (a, b) = (if i == 0 { at } else { at - step }, if i == n - 1 { at } else { at + step });
        (top[b] - top[a]) / (fh * ((b - a) / step) as f64)
    };
    // outline, half thickness and slope of each column
    let columns: Vec<(f64, f64, f64)> = (0..nx * ny)
        .map(|at| {
            let (i, j) = (at / ny, at % ny);
            let (x, y) = (flo[0] + fh * (i0[0] + i) as f64, flo[1] + fh * (i0[1] + j) as f64);
            let V3([u, vv, _]) = m.inv(v(x - STONE[0], y - STONE[1], 0.0));
            let bx = |cu: f64, cv: f64, a: f64, b: f64, t: f64| {
                (((u - cu) * t.cos() + (vv - cv) * t.sin()).abs() - a).max((-(u - cu) * t.sin() + (vv - cv) * t.cos()).abs() - b)
            };
            let wob = 0.12 * wob_noise.at(u, vv);
            let mut out = bx(0.0, -0.5, 1.45, 2.6, 0.0); // body, tails toward the water
            for s in [-1.0, 1.0] {
                out = out.min(bx(s * 2.1, 1.0, 1.5, 0.68, s * -0.45));
            }
            let out = out.max(0.62 - u.hypot((vv - 2.15) * 1.1)) + wob; // neck
            let wr = 0.1 * (4.2 * u + 1.6 * (1.1 * vv).sin() + 0.7 * vv).sin() + 0.05 * wr_noise.at(u, vv);
            let cut = (-((u - 0.55 + 0.45 * (vv - 0.3)) / 0.16).powi(2)).exp() * f64::from((vv - 0.3).abs() < 0.75); // the wound
            let seam = (-((u.abs() - 1.42).abs() / 0.09).powi(2)).exp() * f64::from(vv > 0.3) * f64::from(vv < 1.7)
                + (-((vv + 2.7) / 0.09).powi(2)).exp() * f64::from(u.abs() < 1.5);
            let t = cfg.pick(0.5, 0.6) + wr - 0.4 * cut - cfg.pick(0.12, 0.0) * seam;
            let steep = slope(at, ny, i, nx).hypot(slope(at, 1, j, ny)).clamp(0.0, 2.2);
            let steep = (1.0 + steep.powi(2)).sqrt(); // as thick where it hangs as where it lies
            let hem = (0.55_f64.powi(2) - (out + 0.5).clamp(0.0, 0.55).powi(2)).max(0.0).sqrt();
            (out, (t * steep).min(hem * steep), steep) // rounded hem
        })
        .collect();
    f.map(|p, d| {
        let [i, j, k] = [0, 1, 2].map(|a| ((p[a] - flo[a]) / fh).round() as usize);
        if i < i0[0] || i >= i1[0] || j < i0[1] || j >= i1[1] || k >= k1 {
            return d;
        }
        let at = (i - i0[0]) * ny + j - i0[1];
        let (out, th, steep) = columns[at];
        d.min(0.7 * (((p[2] - top[at]).abs() - th) / steep).max(out))
    });
}

/// Coopered tub: staves, two withy hoops, two lugs, heaped with wet linen.
fn tub_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let c = lift(v(6.5, 1.6, BANK - 0.1), h);
    let (hh, n) = (2.9, 14.0);
    let cfg_ = *cfg;
    let staves = move |p: V3| {
        let V3([x, y, z]) = p - c;
        let (r, th) = (x.hypot(y), y.atan2(x));
        let rr = 1.95 + 0.12 * z - cfg_.pick(0.13, 0.1) * (-((n * th / 2.0).sin() / 0.22).powi(2)).exp();
        let d = (r - rr).max(z - hh).max(-0.4 - z);
        0.9 * d.max(-(r - (1.95 + 0.12 * z - cfg_.pick(0.62, 0.95))).max(hh - 1.0 - z))
    };
    let mut ops = vec![add(Func(staves, c + v(-2.5, -2.5, -0.5), c + v(2.5, 2.5, hh + 0.1)), 0.04)];
    for z in [0.75, 2.05] {
        for dz in [-0.17, 0.17] {
            ops.push(add(Ring(c + v(0.0, 0.0, z + dz), v(0.0, 0.0, 1.0).unit(), 1.95 + 0.12 * z, cfg.pick(0.2, 0.28)), 0.04));
        }
    }
    for a in [70.0_f64, 250.0] {
        let o = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        ops.push(add(Cuboid(c + o * 1.95 + v(0.0, 0.0, hh + 0.2), v(0.36, 0.62, 0.75), 0.25, rot(0.0, 0.0, a)), 0.06));
    }
    let t = c + v(0.0, 0.0, hh);
    ops.push(add(Ellipsoid(t + v(0.0, 0.0, -0.5), v(1.6, 1.6, 1.2), M3::ID), 0.1));
    let mut rng = Rng::new(9);
    for i in 0..7 {
        // heaped folds
        let a = 2.4 * i as f64;
        let p = t + v(0.75 * a.cos() * f64::from(i > 0), 0.75 * a.sin() * f64::from(i > 0), 0.35 - 0.05 * i as f64);
        let b = rng.uniform(0.0, PI);
        let e = v(b.cos(), b.sin(), 0.0) * 1.0;
        ops.push(add(
            tube(
                cfg,
                &[p - e - v(0.0, 0.0, 0.3), p + v(0.2 * e[1], -0.2 * e[0], 0.35), p + e - v(0.0, 0.0, 0.3)],
                &[0.4, 0.55, 0.4],
            ),
            0.12,
        ));
    }
    for (j, a) in [262.0_f64, 280.0, 298.0].into_iter().enumerate() {
        // a sleeve hanging over the rim, in front
        let o = v((a - 25.0).to_radians().cos(), (a - 25.0).to_radians().sin(), 0.0);
        ops.push(add(
            tube(
                cfg,
                &[
                    t + o * 0.9 + v(0.0, 0.0, 0.4),
                    t + o * 2.25 + v(0.0, 0.0, 0.25),
                    t + o * 2.45 - v(0.0, 0.0, 1.0),
                    t + o * 2.4 - v(0.0, 0.0, 1.9 + 0.25 * j as f64),
                ],
                &[0.45, 0.48, 0.46, 0.44],
            ),
            0.2,
        ));
    }
    ops
}

/// Washing beetle: a ribbed bat propped on the edge of the bank at her right.
fn beetle_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (a, b) = (lift(v(-6.6, 0.6, BANK + 0.35), h), lift(v(-5.6, -3.6, STONE[2] + 0.75), h));
    let t = (b - a).unit();
    let s = t.cross(v(0.0, 0.0, 1.0)).unit();
    let n = s.cross(t);
    let mm = M3([s, t, n]);
    let m = a + t * 2.9;
    let mut ops = vec![
        add(Cuboid(m, v(0.95, 1.6, 0.42), 0.22, mm), 0.0),
        add(tube(cfg, &[m - t * 1.3, a + t * 0.7, a - t * 0.8], &[0.52, 0.46, 0.5]), 0.25),
        add(Sphere(a - t * 0.9, 0.58), 0.08),
    ];
    for i in 0..5 {
        let c = m + t * (0.55 * (i as f64 - 2.0)) + n * 0.46;
        ops.push(sub(Cone(c - s * 1.1, c + s * 1.1, 0.13, 0.13), 0.04));
    }
    ops
}

/// Crone's head, local frame: faces -Y, z up, origin in the middle of the skull.
fn head_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let c = lift(HEAD, h);
    let pp = |q: V3| c + HROT * q * HS;
    let e = |q: V3, rad: V3, rr: Option<M3>| {
        Ellipsoid(
            pp(q),
            rad * HS,
            match rr {
                Some(rr) => HROT * rr,
                None => HROT,
            },
        )
    };
    let t = |pts: &[V3], rs: &[f64]| {
        cord(&pts.iter().copied().map(|p| pp(p)).collect::<Vec<_>>(), &rs.iter().copied().map(|r| r * HS).collect::<Vec<_>>())
    };
    let mut ops = vec![
        add(e(v(0.0, 0.2, 0.5), v(1.42, 1.7, 1.6), None), 0.0),
        add(e(v(0.0, -0.5, -0.95), v(0.98, 1.15, 1.0), None), 0.5),
        add(e(v(0.0, -1.65, -1.72), v(0.48, 0.5, 0.42), None), 0.35),
        add(e(v(0.0, -1.3, -1.0), v(0.7, 0.5, 0.45), None), 0.3),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(e(v(s * 0.88, -0.98, -0.2), v(0.5, 0.45, 0.34), None), 0.25));
        ops.push(sub(e(v(s * 1.12, -1.2, -0.95), v(0.36, 0.45, 0.5), None), 0.25));
        ops.push(sub(e(v(s * 0.6, -1.62, 0.34), v(0.48, 0.42, 0.36), Some(rot(0.0, s * 12.0, 0.0))), 0.1));
        ops.push(add(e(v(s * 0.58, -1.2, 0.34), v(0.42, 0.42, 0.4), None), 0.02));
        ops.push(sub(e(v(s * 0.58 - 0.02, -1.62, 0.32), v(0.15, 0.15, 0.15), None), 0.02));
        ops.push(add(
            t(
                &[v(s * 0.14, -1.68, 0.62), v(s * 0.55, -1.66, 0.86), v(s * 1.0, -1.3, 0.85), v(s * 1.3, -0.8, 0.6)],
                &[0.2, 0.25, 0.25, 0.2],
            ),
            0.16,
        )); // brow
        ops.push(add(t(&[v(s * 0.22, -1.55, 0.6), v(s * 0.58, -1.58, 0.62), v(s * 0.98, -1.25, 0.42)], &[0.1, 0.13, 0.1]), 0.05)); // upper lid
        ops.push(add(
            t(&[v(s * 0.24, -1.52, 0.14), v(s * 0.6, -1.58, -0.02), v(s * 1.0, -1.25, 0.16)], &[0.12, 0.17, 0.12]),
            0.07,
        )); // bag under the eye
        ops.push(sub(
            t(&[v(s * 0.42, -1.85, -0.3), v(s * 0.72, -1.62, -0.75), v(s * 0.82, -1.35, -1.3)], &[0.08, 0.11, 0.08]),
            0.08,
        )); // nose to mouth
    }
    // hooked nose, one nostril
    ops.push(add(
        t(
            &[v(0.0, -1.45, 0.6), v(0.0, -1.95, 0.3), v(0.0, -2.45, 0.02), v(0.0, -2.7, -0.3), v(0.0, -2.62, -0.56)],
            &[0.26, 0.34, 0.36, 0.36, 0.31],
        ),
        0.14,
    ));
    ops.push(add(e(v(0.0, -2.1, -0.42), v(0.5, 0.42, 0.28), None), 0.15));
    ops.push(sub(e(v(0.0, -2.2, -0.72), v(0.25, 0.17, 0.24), None), 0.03));
    ops.push(add(Sphere(pp(v(0.32, -2.32, 0.05)), cfg.pick(0.24, 0.3)), 0.05));
    // mouth and its tooth
    ops.push(sub(
        t(
            &[v(-0.78, -1.35, -1.28), v(-0.4, -1.72, -1.14), v(0.0, -1.88, -1.1), v(0.4, -1.72, -1.14), v(0.78, -1.35, -1.28)],
            &[0.09, 0.16, 0.2, 0.16, 0.09],
        ),
        0.05,
    ));
    ops.push(add(t(&[v(-0.62, -1.5, -1.42), v(0.0, -1.86, -1.36), v(0.62, -1.5, -1.42)], &[0.12, 0.17, 0.12]), 0.08));
    ops.push(add(t(&[v(-0.6, -1.52, -0.98), v(0.0, -1.82, -0.86), v(0.6, -1.52, -0.98)], &[0.12, 0.15, 0.12]), 0.08));
    ops.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = pp(v(0.14, -1.8, -0.92));
                    [q0[0], q0[1], q0[2], cfg.pick(0.32, 0.45), 0.32, 0.32]
                },
                {
                    let q0 = pp(v(0.16, -2.04, -1.3));
                    [q0[0], q0[1], q0[2], cfg.pick(0.33, 0.48), cfg.pick(0.3, 0.45), 0.4]
                },
                {
                    let q0 = pp(v(0.17, -2.06, -1.66));
                    [q0[0], q0[1], q0[2], cfg.pick(0.29, 0.45), cfg.pick(0.28, 0.42), cfg.pick(0.3, 0.42)]
                },
            ],
            Some(HROT * v(0.0, -1.0, 0.0)),
            8,
        )
        .cap(0.5),
        0.02,
    ));
    ops.push(add(Sphere(pp(v(-0.3, -2.02, -1.72)), cfg.pick(0.2, 0.3)), 0.05));
    for z in [1.15, 1.42] {
        // forehead
        ops.push(sub(
            t(&[v(-0.8, -1.22, z - 0.05), v(0.0, -1.62 + 0.35 * (z - 1.15), z), v(0.8, -1.22, z - 0.05)], &[0.05, 0.09, 0.05]),
            0.05,
        ));
    }
    // neck
    ops.push(add(tube(cfg, &[lift(v(0.0, 0.8, 11.8), h), pp(v(0.0, 0.4, -1.4))], &[1.2, 0.95]), 0.4));
    ops
}

fn hood_ops(h: f64) -> Vec<Op> {
    let c = lift(HEAD, h);
    let pp = |q: V3| c + HROT * q * HS;
    let vv = |q: V3| HROT * q;
    let ee = |q: V3, rad: V3, rr: Option<M3>| {
        Ellipsoid(
            pp(q),
            rad * HS,
            match rr {
                Some(rr) => HROT * rr,
                None => HROT,
            },
        )
    };
    let rim = |a: f64| v(1.9 * a.sin(), -1.0 - 0.45 * a.cos() + 0.1 * (5.0 * a).sin(), 0.3 + 2.15 * a.cos());
    let mut ops = vec![
        add(ee(v(0.0, 0.75, 0.55), v(2.05, 2.25, 2.2), None), 0.0),
        add(ee(v(0.0, 1.9, 1.35), v(1.1, 1.5, 1.1), Some(rot(-20.0, 0.0, 0.0))), 0.8),
        add(ee(v(0.0, 0.6, -1.3), v(1.95, 1.9, 1.5), None), 0.6),
        add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(v(0.0, 1.5, 0.9));
                        [q0[0], q0[1], q0[2], 1.7, 1.5, 1.5]
                    },
                    {
                        let q0 = pp(v(0.0, 2.2, -0.9));
                        [q0[0], q0[1], q0[2], 1.95, 1.4, 1.6]
                    },
                    {
                        let q0 = lift(v(0.0, 2.2, 11.6), h);
                        [q0[0], q0[1], q0[2], 2.5, 1.5, 1.8]
                    },
                ],
                Some(v(0.0, 1.0, 0.0)),
                14,
            ),
            0.8,
        ),
        add(
            Loft::new(
                &vec![
                    {
                        let q0 = pp(v(0.0, 1.2, 0.35));
                        [q0[0], q0[1], q0[2], 2.1 * HS, 2.4 * HS, 2.4 * HS]
                    },
                    {
                        let q0 = pp(v(0.0, 0.0, 0.33));
                        [q0[0], q0[1], q0[2], 2.16 * HS, 2.4 * HS, 2.4 * HS]
                    },
                    {
                        let q0 = pp(v(0.0, -1.15, 0.3));
                        [q0[0], q0[1], q0[2], 2.12 * HS, 2.42 * HS, 2.42 * HS]
                    },
                ],
                Some(vv(v(0.0, 0.0, 1.0))),
                10,
            )
            .cap(0.12),
            0.5,
        ),
        add(
            Loft::new(
                &linspace(-2.15, 2.15, 13)
                    .map(|a| {
                        let q0 = pp(rim(a));
                        [q0[0], q0[1], q0[2], 0.33, 0.33, 0.33]
                    })
                    .collect::<Vec<_>>(),
                None,
                40,
            ),
            0.55,
        ),
    ]; // brim
    // folds from the rim back to the peak and down to the shoulders
    for s in [-1.0, 1.0] {
        for (a, y1, z1, r) in [(0.45, 1.6, 2.35, 0.24), (0.95, 2.6, 1.5, 0.27), (1.5, 2.7, 0.3, 0.27), (2.05, 2.5, -1.0, 0.3)] {
            let p = rim(a).zip(v(s, 1.0, 1.0), |a, b| a * b);
            let e = v(s * 0.55, y1, z1);
            let m = (p + e) / 2.0;
            let m = v(0.0, 0.75, 0.4)
                + (m - v(0.0, 0.75, 0.4)).zip(v(2.05, 2.25, 2.2), |a, b| a / b).unit().zip(v(2.05, 2.25, 2.2), |a, b| a * b);
            ops.push(add(cord(&[pp(p), pp(m), pp(e)], &[r * 1.1, r, r * 0.7]), 0.3));
        }
    }
    for (j, (y, z, sag)) in [(2.75, 0.9, 0.5), (3.3, -0.3, 0.7), (3.65, -1.4, 0.8)].into_iter().enumerate() {
        // cloth sagging behind the head
        let pts = [-1.0_f64, -0.5, 0.0, 0.5, 1.0]
            .into_iter()
            .map(|sx| {
                if sx.abs() == 1.0 {
                    pp(v(sx * (1.75 + 0.15 * j as f64), y - 1.5 - 0.1 * j as f64, z + 0.5))
                } else {
                    pp(v(sx * 1.9, y - 0.12 * f64::from(sx != 0.0) - 0.45 * sx.abs(), z - sag * (1.0 - sx.abs())))
                }
            })
            .collect::<Vec<_>>();
        ops.push(add(cord(&pts, &[0.16, 0.3, 0.36, 0.3, 0.16]), 0.35));
    }
    ops.push(sub(ee(v(0.0, -1.5, 0.05), v(1.66, 2.1, 2.08), None), 0.12));
    ops
}

/// Wet hair hanging out of the hood on both sides of the face, down over the breast.
fn hair_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let c = lift(HEAD, h);
    let pp = |q: V3| c + HROT * q * HS;
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        for (j, (x, y, z, l, w)) in [
            (1.0, -1.3, 0.9, 3.7, 0.3),
            (1.25, -1.15, 0.9, 5.2, 0.32),
            (1.42, -1.2, 0.2, 4.3, 0.33),
            (1.55, -0.95, 0.2, 5.0, 0.3),
        ]
        .into_iter()
        .enumerate()
        {
            let p = pp(v(s * x, y, z));
            let e = v(s * (1.15 + 0.42 * j as f64), -3.0 + 0.2 * j as f64 - 0.25 * (j % 2) as f64, 0.0) + v(0.0, 0.0, p[2] - l);
            ops.push(add(
                Loft::new(
                    &vec![
                        [p[0], p[1], p[2], 0.3, w * 0.8, w * 0.8],
                        {
                            let q0 = p * 0.6 + e * 0.4 + v(s * 0.18, -0.25, 0.0);
                            [q0[0], q0[1], q0[2], 0.33, w, w]
                        },
                        {
                            let q0 = p * 0.25 + e * 0.75 + v(-s * 0.12, -0.2, 0.0);
                            [q0[0], q0[1], q0[2], 0.33, w * 0.9, w * 0.9]
                        },
                        [e[0], e[1], e[2], cfg.pick(0.3, 0.5), 0.3, 0.3],
                    ],
                    Some(v(1.0, 0.0, 0.0)),
                    14,
                )
                .blade(0.0),
                0.03,
            ));
        }
    }
    for (x, l) in [(-0.65, 1.3), (-0.1, 0.9), (0.5, 1.5)] {
        // wisps over the forehead
        ops.push(add(
            cord(
                &[pp(v(x, -0.75, 1.9)), pp(v(x * 1.2, -1.28, 1.35)), pp(v(x * 1.7, -1.42, 1.6 - l * 0.7))],
                &vec![cfg.pick(0.31, 0.45); 3],
            ),
            0.05,
        ));
    }
    ops
}

/// Hooded plaid over shoulders and back: folds fanning out from the neck, woven check, torn hem.
fn plaid(cfg: &Cfg, h: f64, seed: u64) -> impl Prim + 'static {
    let (o, w) = (lift(v(0.0, -0.7, 13.6), h), v(0.0, 0.5, -1.0).unit());
    let (u, mut vv) = (v(1.0, 0.0, 0.0), w.cross(v(1.0, 0.0, 0.0))); // v points ahead
    if vv[1] > 0.0 {
        vv = -vv;
    }
    let n1 = Noise3::new(0.8, seed);
    let (cfg, p3) = (*cfg, phases(seed));
    let cloth = move |p: V3| {
        let d_ = p - o;
        let (t, a, b) = (d_.dot(w), d_.dot(u), d_.dot(vv));
        let q = t.clamp(0.0, 7.5);
        let knots = [0.0, 1.0, 2.2, 3.8, 7.5];
        let rx = interp(q, &knots, &[1.7, 2.7, 3.75, 4.1, 4.3]);
        let ry =
            if b > 0.0 { interp(q, &knots, &[1.3, 1.9, 2.2, 2.3, 2.4]) } else { interp(q, &knots, &[1.7, 2.5, 3.0, 3.0, 2.7]) };
        let th = (a / rx).atan2(b / ry); // 0 ahead, +-pi behind
        let k = ((a / rx).powi(2) + (b / ry).powi(2)).sqrt();
        let r = a.hypot(b) + 1e-6;
        let rr = r / k.max(1e-3);
        let amp = interp(q, &[0.0, 1.5, 4.0, 7.0], &[0.05, 0.16, 0.36, 0.42]);
        let mut d = r - rr - amp * folds(th, 10.0, p3, 0.2) - 0.05 * n1.at(d_);
        if !cfg.fdm {
            // check: pairs of shallow lines both ways
            let line = |c: f64, p: f64| (-((modulo(c / p + 0.5, 1.0) - 0.5) * p / 0.085).powi(2)).exp();
            let g = line(t, 1.25).max(line(t + 0.34, 1.25)).max(line(th * 3.4, 1.25).max(line(th * 3.4 + 0.34, 1.25)));
            d += 0.1 * g * smoothstep(1.6, 2.3, t + 1.2 * f64::from(th.abs() > 1.2));
        }
        let hem = 5.0 + 1.5 * smoothstep(1.7, 3.1, th.abs()) - 0.9 * smoothstep(1.0, 0.3, th.abs())
            + 0.4 * (5.0 * th + 1.0).sin()
            + 0.3 * (9.0 * th).sin();
        0.8 * d.max((t - hem) * 0.85).max(-t - 0.6)
    };
    Func(cloth, v(-4.9, -5.0, 4.8 + h), v(4.9, 7.0, 14.8 + h))
}

/// Heavy skirt over the knees, spread on the rock in deep folds.
fn skirt(h: f64, seed: u64) -> impl Prim + 'static {
    let zs = [-0.5, 0.0, 0.5, 1.3, 2.3, 3.3, 4.4, 6.5];
    let cy = [1.2, 1.2, 1.3, 1.5, 1.75, 2.4, 2.8, 2.6];
    let ry = [4.95, 4.9, 4.65, 4.3, 3.95, 3.15, 2.4, 1.8];
    let rx = [4.4, 4.35, 4.05, 3.65, 3.35, 3.0, 2.5, 2.1];
    let z0 = h + BANK;
    let [center, a_, b_] = [cy, rx, ry].map(|q| Pchip::new(zs.to_vec(), q.to_vec()));
    let n1 = Noise3::new(0.9, seed + 3);
    let p3 = phases(seed);
    let cloth = move |p: V3| {
        let z = p[2] - z0;
        let zc = z.clamp(zs[0], zs[zs.len() - 1]);
        let (c, a, b) = (center.at(zc), a_.at(zc), b_.at(zc));
        let (x, y) = (p[0], p[1] - c);
        let th = (x / a).atan2(-y / b);
        let r = x.hypot(y) + 1e-6;
        let k = ((x / a).powi(2) + (y / b).powi(2)).sqrt();
        let amp = interp(z, &[0.0, 1.0, 3.0, 5.5], &[0.55, 0.48, 0.32, 0.15]);
        let d =
            r - r / k.max(1e-3) - amp * folds(th + 0.05 * z * (3.0 * th).sin(), 12.0, p3, 0.12) - 0.05 * n1.at(v(p[0], p[1], z));
        let d = d + 0.1 * (-((z - 0.75 - 0.15 * (4.0 * th).sin()) / 0.1).powi(2)).exp(); // stitched hem
        0.75 * d.max(z - 6.4).max(-0.5 - z)
    };
    Func(cloth, v(-5.0, -4.6, z0 - 0.5), v(5.0, 7.0, z0 + 6.5))
}

fn arm_ops(cfg: &Cfg, h: f64, s: f64) -> Vec<Op> {
    let (sh, el, fi) = (lift(SH[s], h), lift(EL[s], h), lift(FIST[s], h));
    let d = (fi - el).unit();
    let wr = fi - d * 1.25;
    let cuff = el * 0.62 + wr * 0.38;
    let mut ops = vec![
        add(TwistSleeve::new(sh, el, 1.45, 1.22, 0.24, 1.25, s), 0.4),
        add(Sphere(el, 1.15), 0.3),
        add(TwistSleeve::new(el, cuff, 1.15, 1.05, 0.17, 0.95, 2.0 + s), 0.25),
    ];
    for (q, r) in [(0.0, 1.05), (-0.42, 1.12)] {
        // sleeve pushed up in rolls
        ops.push(add(Ring(cuff + d * q, (d + v(0.0, 0.15 * f64::from(q < 0.0), 0.1)).unit(), r - 0.12, 0.27), 0.1));
    }
    let u = (sh - el).unit();
    let side = d.cross(u);
    let side = (if side[0] * s > 0.0 { side } else { -side }).unit();
    for (g, k) in [(0.35_f64, 0.95), (0.95, 1.05), (1.55, 0.95)] {
        // creases at the elbow
        let m = (-u * g.cos() + d * -g.sin()).unit();
        ops.push(add(
            cord(
                &[
                    el + u * (0.9 * g) + side * 0.6 - d * 0.6,
                    el + m * k * 0.3 + side * 1.06 + u * 0.4 * g,
                    el + d * (1.7 - 0.5 * g) + side * 0.75,
                ],
                &[0.14, 0.24, 0.14],
            ),
            0.22,
        ));
    }
    // bony forearm with its two tendons
    ops.push(add(tube(cfg, &[cuff - d * 0.4, cuff * 0.5 + wr * 0.5, wr, fi - d * 0.5], &[0.8, 0.68, 0.52, 0.6]), 0.05));
    let up = (v(0.0, 0.0, 1.0) - d * d[2]).unit();
    for g in [-0.5, 0.5] {
        let c = d.cross(up) * g;
        ops.push(add(cord(&[cuff + up * 0.6 + c, wr + up * 0.42 + c * 0.6, fi + up * 0.5 + c], &[0.17, 0.17, 0.2]), 0.12));
    }
    ops.push(add(Sphere(wr + d.cross(up) * s * -0.42, 0.3), 0.15));
    ops
}

/// Bony fist over the wrung cloth: knuckles on top, fingers down the front, thumb under.
fn fist_ops(h: f64, s: f64) -> Vec<Op> {
    let p = lift(FIST[s], h);
    let w = (lift(FIST[1.0], h) - lift(FIST[-1.0], h)).unit();
    let e = lift(EL[s], h) - p;
    let n = (e - w * e.dot(w)).unit();
    let b = w.cross(n);
    let b = if b[2] < 0.0 { -b } else { b };
    let m = M3([w, b, n]);
    let mut ops = vec![add(Ellipsoid(p + n * 0.72 + b * 0.25, v(1.12, 0.72, 0.68), m), 0.2)];
    let q: f64 = 0.98;
    for i in 0..4 {
        let c = p + w * (0.6 * (i as f64 - 1.5));
        let pts = [(30.0_f64, 1.0), (78.0, 1.12), (130.0, 1.03), (180.0, 1.1), (222.0, 0.95)]
            .map(|(t, k)| c + (n * t.to_radians().cos() + b * t.to_radians().sin()) * q * k);
        ops.push(add(cord(&pts, &[0.33, 0.37, 0.29, 0.33, 0.27]), 0.04));
        ops.push(add(Sphere(pts[1], 0.4), 0.06)); // knuckle
    }
    let c = p - w * s * 1.15; // thumb along the inside of the fist
    ops.push(add(
        cord(&[p + n * 0.8 - b * 0.3 - w * s * 0.5, c + n * 0.35 - b * 0.75, c - n * 0.6 - b * 0.75], &[0.4, 0.36, 0.3]),
        0.08,
    ));
    ops
}

/// Duck's foot behind the hem, sole up: heel, three long toes and the web scalloped between them.
fn foot_ops(cfg: &Cfg, hh: f64, s: f64) -> Vec<Op> {
    let rr = rot(0.0, 0.0, s * -13.0);
    let h = lift(v(s * 1.75, 5.6, BANK + 1.05), hh);
    let p = |q: V3| h + rr * q;
    let mut ops = vec![
        add(tube(cfg, &[p(v(0.0, -1.4, 0.35)), p(v(0.0, 0.0, 0.25)), p(v(0.0, 0.9, -0.1))], &[0.75, 0.68, 0.62]), 0.0),
        add(Sphere(p(v(0.0, -0.1, 0.55)), 0.62), 0.25),
    ];
    let tips =
        [-0.62_f64, 0.0, 0.62].into_iter().map(|a| p(v(1.65 * a.sin() * 1.35, 0.8 + 2.5 * a.cos(), -0.55))).collect::<Vec<_>>();
    let k = p(v(0.0, 0.7, -0.05));
    let web = move |q: V3| {
        let d = q - h;
        let V3([x, y, _]) = rr.inv(v(d[0], d[1], 0.0));
        let y = y - 0.7;
        let (a, r) = (x.atan2(y), x.hypot(y));
        let lim = 2.6 - 0.45 * ((a.abs() / 0.72).clamp(0.0, 1.0) * PI).sin().powi(2);
        let z0 = 0.0 - 0.17 * r + 0.1 * (a * 2.0 * PI / 0.72).cos();
        0.8 * (r - lim).max((a.abs() - 0.74) * r).max((d[2] - z0 - 0.12).max(-1.3 - d[2]))
    };
    ops.push(add(Func(web, h + v(-2.4, -0.2, -1.4), h + v(2.4, 3.6, 0.3)), 0.1));
    for t in tips.iter().copied() {
        let m = (k + t) / 2.0;
        ops.push(add(tube(cfg, &[k, m + v(0.0, 0.0, 0.18), t], &[0.42, 0.33, 0.3]), 0.06));
        ops.push(add(Sphere(m + v(0.0, 0.0, 0.2), 0.37), 0.08));
        ops.push(add(tube(cfg, &[t, t + (t - k).unit() * 0.55 - v(0.0, 0.0, 0.1)], &[0.3, cfg.pick(0.3, 0.5)]), 0.03));
    }
    ops
}

/// The shroud: a rope of wrung linen between the fists, one end bunched, the other falling into the stream.
fn shroud_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (a, b) = (lift(FIST[-1.0], h), lift(FIST[1.0], h));
    let w = (b - a).unit();
    let pts = vec![a - w * 1.5, a, (a + b) / 2.0 - v(0.0, 0.0, 0.35), b, b + w * 1.3];
    let core = Loft::new(
        &pts.iter().copied().map(|p| [p[0], p[1], p[2], 0.55, 0.55, 0.55]).collect::<Vec<_>>(),
        Some(v(0.0, 0.0, 1.0)),
        24,
    );
    let mut ops = vec![add(core.clone(), 0.0)];
    let n = 90;
    for ph in 0..3 {
        // three strands of twist, tight in the middle
        let mut rows: Vec<[f64; 6]> = Vec::new();
        for q in linspace(0.0, 1.0, n) {
            let (c, _, u, s, _) = core.at_t(q);
            let g = 2.0 * PI * (ph as f64 / 3.0 + 1.55 * q);
            let bulge = 0.4 + 0.06 * (2.0 * PI * q).cos();
            rows.push({
                let q0 = c + (u * g.cos() + s * g.sin()) * bulge;
                [q0[0], q0[1], q0[2], 0.42, 0.42, 0.42]
            });
        }
        ops.push(add(Loft::new(&rows.iter().copied().step_by(3).collect::<Vec<_>>(), None, n), 0.05));
    }
    // bunched end past the right fist
    let e = a - w * 1.35;
    for (dx, dy, l) in [(-0.5, -0.45, 2.6), (-0.95, 0.05, 3.3), (-0.45, 0.45, 2.5), (-0.15, -0.05, 2.0)] {
        ops.push(add(
            tube(
                cfg,
                &[e, e + v(dx * 0.9, dy * 0.6, -0.5), e + v(dx * 1.1, dy * 1.2, -0.55 * l), e + v(dx * 0.9, dy * 1.5, -l)],
                &[0.55, 0.52, 0.52, 0.4],
            ),
            0.14,
        ));
    }
    // pleats from the left fist down into the water, then away on the current
    let e = b + w * 1.2;
    for i in 0..6 {
        let t = (i as f64 - 2.5) / 2.5;
        let f0 = v(e[0] + 0.4 + 0.55 * t, e[1] - 0.25 * t, e[2] - 0.8);
        let f1 = v(e[0] + 0.45 + 0.95 * t, e[1] - 0.75 - 0.5 * t + 0.45 * (i % 2) as f64, h + 4.4);
        let f2 = v(e[0] + 0.1 + 1.35 * t, e[1] - 1.1 - 0.75 * t + 0.6 * (i % 2) as f64, h + 1.55);
        let ln = 3.2 + 1.2 * (1.3 * i as f64).sin();
        let f3 = f2 + v(-0.9, -0.55 - 0.1 * t, -0.55);
        let f4 = f3 + v(-ln * 0.6, -0.35 - 0.3 * t, -0.1);
        let f5 = f3 + v(-ln, 0.1 - 0.35 * t, -0.35);
        ops.push(add(
            Loft::new(
                &[e, f0, f1, f2, f3, f4, f5]
                    .into_iter()
                    .zip([0.55, 0.46, 0.46, 0.5, 0.5, 0.46, 0.35])
                    .map(|(p, r)| [p[0], p[1], p[2], r, r, r])
                    .collect::<Vec<_>>(),
                None,
                26,
            )
            .cap(1.0),
            0.1,
        ));
    }
    // water wrung out of it
    let m = (a + b) / 2.0 - v(0.0, 0.0, 0.9);
    let z = linspace(m[2], h + 0.8, 9).collect::<Vec<_>>();
    let r = cfg.pick(0.33, 0.53);
    let rows: Vec<[f64; 6]> = z
        .iter()
        .enumerate()
        .map(|(i, &q)| {
            let u = i as f64;
            let w = r * (1.0 + 0.3 * (i % 2) as f64 + if i == 0 || i == 8 { 0.6 } else { 0.0 });
            [m[0] + 0.05 * (3.0 * u).sin(), -6.0 * u / 8.0 + m[1] * (1.0 - u / 8.0), q, w, w, w]
        })
        .collect();
    ops.push(add(Loft::new(&rows, None, 33).cap(1.0), 0.15));
    for i in 0..8 {
        // splash
        let g = 2.0 * PI * i as f64 / 8.0 + 0.2;
        let o = v(g.cos(), g.sin(), 0.0);
        let q = v(m[0], -6.0, h + 0.8) + o * 0.55;
        ops.push(add(
            tube(
                cfg,
                &[q, q + o * 0.3 + v(0.0, 0.0, 0.55), q + o * 0.7 + v(0.0, 0.0, 0.75 + 0.25 * (i % 2) as f64)],
                &[0.42, 0.34, 0.33],
            ),
            0.15,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1745;
    let d = DIAM;
    let (rr, h, r_top) = base_dims(d);
    let mut f = Field::new(v(-rr - 0.2, -rr - 0.2, h - 0.8), v(rr + 0.2, rr + 0.2, h + 18.6), cfg.vox(0.08));
    let (bank, stones) = rocks(h);
    f.apply_ops(&[bank]);
    f.map(|p, dist| dist.max(-(p[1] + 3.9 + 0.3 * (p[0] * 0.9).sin() + 0.25 * (p[2] * 5.0).sin() - 0.02 * p[0] * p[0]))); // water's edge
    f.apply_ops(&stones);
    let noise = Noise3::new(1.3, seed + 9);
    f.map(|p, dist| {
        let edge = p[0].hypot(p[1]) - (r_top - 0.8) + 0.35 * noise.at(v(p[0], p[1], p[2] * 1.6));
        dist.max(edge)
    });
    water(cfg, &mut f, h, seed);
    shirt(cfg, &mut f, h);
    f.apply_ops(&{
        let mut all: Vec<Op> = rush_ops(cfg, h);
        all.extend(tub_ops(cfg, h));
        all.extend(beetle_ops(cfg, h));
        all
    });
    let mut g = f.like(); // clothes
    g.add(skirt(h, seed), 0.0);
    for s in [-1.0, 1.0] {
        g.apply_ops(&arm_ops(cfg, h, s));
    }
    g.add(Ellipsoid(lift(v(0.0, 1.4, 11.0), h), v(2.6, 2.3, 3.0), rot(28.0, 0.0, 0.0)), 0.3);
    g.add(
        Loft::new(
            &vec![
                {
                    let q0 = lift(v(0.0, 2.65, 7.4), h);
                    [q0[0], q0[1], q0[2], 1.9, 1.6, 1.7]
                },
                {
                    let q0 = lift(v(0.0, 2.6, 8.8), h);
                    [q0[0], q0[1], q0[2], 2.0, 1.6, 1.8]
                },
                {
                    let q0 = lift(v(0.0, 2.0, 10.4), h);
                    [q0[0], q0[1], q0[2], 2.2, 1.7, 1.9]
                },
            ],
            Some(v(0.0, -1.0, 0.0)),
            10,
        ),
        0.3,
    ); // waist
    let mut c = f.like();
    c.apply_ops(&hood_ops(h));
    if !cfg.fdm {
        // the check of the plaid carries on over the hood
        let head = lift(HEAD, h);
        let line = |q: f64, p: f64| (-((modulo(q / p + 0.5, 1.0) - 0.5) * p / 0.085).powi(2)).exp();
        c.ripple(0.4, |p| {
            let V3([x, y, z]) = HROT.inv(p - head);
            if !(y > -0.95 && z > -1.7) {
                return 0.0;
            }
            let q = x.atan2(z + 1.5) * 3.2;
            let gr = line(y, 1.25).max(line(y + 0.34, 1.25)).max(line(q, 1.25).max(line(q + 0.34, 1.25)));
            0.1 * gr
        });
    }
    c.add(plaid(cfg, h, seed), 0.35);
    g.merge(&c);
    let mut b = f.like();
    b.apply_ops(&head_ops(cfg, h));
    g.merge(&b);
    g.apply_ops(&{
        let mut all: Vec<Op> = hair_ops(cfg, h);
        all.extend(foot_ops(cfg, h, -1.0));
        all.extend(foot_ops(cfg, h, 1.0));
        all
    });
    g.apply_ops(&shroud_ops(cfg, h));
    g.apply_ops(&{
        let mut all: Vec<Op> = fist_ops(h, -1.0);
        all.extend(fist_ops(h, 1.0));
        all
    });
    f.merge(&g);
    if cfg.fdm {
        f.map(|_, dist| dist - 0.09); // thicker all over
    }
    f.map(|p, dist| dist.max(h - 0.6 - p[2]));
    f.map(|p, dist| {
        let r = p[0].hypot(p[1]);
        dist.max(r - (if p[2] < h + 2.0 { r_top - 0.2 } else { rr - 0.15 }))
    });
    f.fill_voids();
    f.map(|_, dist| if dist.abs() < 0.001 { 0.001 } else { dist }); // no surface exactly through a grid point
    let top = HEAD[2] + 2.75 * HS;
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
