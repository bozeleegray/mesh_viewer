//! Katawaguruma, Medium, 25 mm base: the one-wheeled cart of Japanese (Omi) folklore, a burning ox-cart wheel ridden by
//! a wailing woman, that rolls through the village at night. Whoever peeps out at it finds their child gone.
use crate::bases::base_dims;
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const WR: f64 = 8.6;
static RW: LazyLock<M3> = LazyLock::new(|| rot(-5.0, 0.0, 24.0));
static WHEEL: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.7, 2.2, 9.0), r: *RW, s: 1.0 });
static TORSO: LazyLock<Local> =
    LazyLock::new(|| Local { c: WHEEL.p(v(-0.5, -4.0, 5.9)), r: *RW * rot(20.0, -12.0, -14.0), s: 1.0 });
static HEAD: LazyLock<Local> =
    LazyLock::new(|| Local { c: WHEEL.p(v(-1.5, -5.7, 10.7)), r: *RW * rot(14.0, -10.0, -36.0), s: 1.08 });
static RUT: LazyLock<V3> = LazyLock::new(|| v(RW.0[0][0], RW.0[0][1], 0.0).unit());
/// Packed earth with the wheel's rut burnt along it.
fn lane(cfg: &Cfg, f: &mut Field, r_top: f64, seed: u64) {
    let (n1, n2, n3) = (Noise2::new(3.2, seed), Noise2::new(0.8, seed + 1), Noise2::new(1.5, seed + 2));
    let c = WHEEL.p(v(0.0, 0.0, 0.0));
    let fn_ = move |p: V3| {
        let s = (p[0] - c[0]) * RUT[0] + (p[1] - c[1]) * RUT[1];
        let t = -(p[0] - c[0]) * RUT[1] + (p[1] - c[1]) * RUT[0] + 0.15 * n3.at(p[0], p[1]);
        let h = 0.32 + 0.2 * n1.at(p[0], p[1]) + cfg.pick(0.07, 0.03) * n2.at(p[0], p[1]);
        let w = ((s + 1.0) / 2.0).clamp(0.0, 1.0);
        let h = h + w * (0.38 * (-((t.abs() - 1.55) / 0.45).powi(2)).exp() - 0.42 * (-(t / 0.95).powi(4)).exp());
        ((p[2] - h) * 0.8).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r_top)
    };
    f.add(Func(fn_, v(-r_top, -r_top, -0.7), v(r_top, r_top, 1.4)), 0.0);
    let mut rng = Rng::new(seed);
    for _ in 0..cfg.choose(34, 18) {
        // pebbles
        let (a, r) = (rng.uniform(0.0, 6.28), 11.2 * rng.uniform(0.05, 1.0).sqrt());
        let e = V3(std::array::from_fn(|_| rng.uniform(0.35, 0.75))) * cfg.pick(1.0, 1.25);
        f.add(
            Ellipsoid(v(r * a.cos(), r * a.sin(), 0.3), v(e[0], e[1], 0.5 * e[2] + 0.15), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
            0.08,
        );
    }
    for (s, h, q) in [(2.6, 2.0, 0.3), (4.2, 3.2, -0.2), (5.7, 1.9, 0.35), (7.2, 2.5, -0.3), (8.7, 1.6, 0.1)] {
        // the track still burns
        let p = v(c[0] + RUT[0] * s - RUT[1] * q, c[1] + RUT[1] * s + RUT[0] * q, 0.0);
        let d = v(RUT[0], RUT[1], 0.0);
        for [o, m] in [[0.0, 1.0], [0.55, 0.6]] {
            let b = p + d * o + v(-RUT[1], RUT[0], 0.0) * (if o != 0.0 { 0.5 } else { 0.0 });
            f.add(
                limb(
                    &[
                        b,
                        b + d * 0.05 + v(0.0, 0.0, 0.45 * h * m),
                        b + d * 0.55 * m + v(0.0, 0.0, 0.75 * h * m),
                        b + d * 0.6 * m + v(0.0, 0.0, h * m + 0.3),
                    ],
                    &[0.75, 0.62, 0.45, cfg.pick(0.31, 0.53)],
                    5,
                ),
                0.3,
            );
        }
    }
}

/// Piece of a sliding lattice shutter; `brk` is the side (+1 or -1, along x) with the splintered edge.
fn shutter(cfg: &Cfg, f: &mut Field, ll: Local, hx: f64, hy: f64, brk: f64, seed: u64) -> [f64; 2] {
    let nz = Noise2::new(0.55, seed);
    let board = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let edge = hx + 0.55 * (modulo(y / 0.62, 2.0) - 1.0).abs() * (1.0 + 0.8 * nz.at(y, 0.0 * y)) - 0.3;
        let e = if x * brk > 0.0 { x * brk - edge } else { -x * brk - hx };
        let grain = cfg.pick(0.05, 0.0) * (9.0 * y + 1.5 * (0.9 * x).sin()).sin();
        let seam = cfg.pick(0.12, 0.0) * (-((modulo(y / 1.5, 1.0) - 0.5).abs() * 1.5 / 0.1).powi(2)).exp();
        smax((y.abs() - hy).max(e), z.abs() - cfg.pick(0.36, 0.52) + seam + grain, 0.06) * 0.85
    };
    f.add(
        Func(board, ll.c - V3::splat(hx) - V3::splat(hy) - V3::splat(1.0), ll.c + V3::splat(hx) + V3::splat(hy) + V3::splat(1.0)),
        0.03,
    );
    let r = cfg.pick(0.3, 0.45);
    let zt = cfg.pick(0.5, 0.65);
    for s in [-1.0, 1.0] {
        f.add(ll.cuboid(v(0.0, s * (hy - 0.3), 0.1), v(hx, cfg.pick(0.4, 0.55), zt), 0.08, M3::ID), 0.03);
    }
    f.add(ll.cuboid(v(-brk * (hx - 0.3), 0.0, 0.1), v(cfg.pick(0.4, 0.55), hy, zt), 0.08, M3::ID), 0.03);
    [r, zt]
}

fn props(cfg: &Cfg, f: &mut Field, seed: u64) {
    // front half of the shutter, thrown down in front of the wheel, with the poem on it
    let ss = Local { c: v(-6.1, -4.3, 0.95), r: rot(-7.0, -9.0, 33.0), s: 1.0 };
    let [r, zt] = shutter(cfg, f, ss, 3.0, 3.3, 1.0, seed + 3);
    for y in [-1.75, 1.75] {
        f.add(ss.cuboid(v(0.2, y, 0.12), v(2.9, r, zt - 0.1), 0.05, M3::ID), 0.03);
    }
    let pp = Local { c: ss.p(v(-0.2, 0.0, 0.62)), r: ss.r * rot(0.0, 0.0, 7.0), s: 1.0 };
    let ink = Noise2::new(0.42, seed + 9);
    let slip = move |p: V3| {
        // paper slip, one corner curling, with columns of brush writing
        let V3([x, y, z]) = pp.inv(p);
        let z = z - 0.7 * ((x * 0.6 + y * 0.8 - 1.2) / 1.4).clamp(0.0, 1.0).powi(2);
        let col = (modulo((y + 0.93) / 0.62, 1.0) - 0.5).abs() * 0.62;
        let mark = if ink.at(x + 40.0, y) > -0.35 {
            if y.abs() < 0.95 {
                if x.abs() < 1.75 {
                    cfg.pick(0.13, 0.0) * ((0.17 + 0.09 * ink.at(3.0 * x, y) - (col - 0.0).abs()) / 0.05).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            } else {
                0.0
            }
        } else {
            0.0
        };
        smax((x.abs() - 2.15).max(y.abs() - 1.2), z.abs() - cfg.pick(0.32, 0.5) + mark, 0.06) * 0.8
    };
    f.add(Func(slip, pp.c - V3::splat(2.8), pp.c + V3::splat(2.8)), 0.02);
    // the other half, flat behind the rim
    let ss = Local { c: v(-4.0, 6.0, 0.95), r: rot(7.0, -6.0, 14.0), s: 1.0 };
    let [r, zt] = shutter(cfg, f, ss, 2.7, 3.0, 1.0, seed + 4);
    for y in [-1.0, 1.0] {
        f.add(ss.cuboid(v(0.0, y, 0.12), v(2.6, r, zt - 0.1), 0.05, M3::ID), 0.03);
    }
    f.add(ss.cuboid(v(-0.4, 0.0, 0.12), v(r, 2.8, zt - 0.1), 0.05, M3::ID), 0.03);
    for [x, y, z, a, b, ln] in [
        [-1.9, -2.4, 0.75, 20.0, 24.0, 1.7],
        [-0.6, -6.3, 0.5, 8.0, -50.0, 1.5],
        [-9.0, 0.6, 0.55, 6.0, 70.0, 1.4],
        [-0.2, 6.6, 0.55, 10.0, 10.0, 1.6],
    ] {
        // splinters
        f.add(Cuboid(v(x, y, z), v(ln, cfg.pick(0.33, 0.5), cfg.pick(0.32, 0.5)), 0.06, rot(12.0, -a, b)), 0.05);
    }
    // temari ball: bands of thread wound over the poles
    let bb = Local { c: v(4.3, -8.6, 1.75), r: rot(28.0, 18.0, 10.0), s: 1.0 };
    let ball = move |p: V3| {
        let V3([x, y, z]) = bb.inv(p);
        let q = (x * x + y * y + z * z).sqrt() + 1e-06;
        let (a, la) = (y.atan2(x), (z / q).clamp(-1.0, 1.0).asin());
        let star = la.abs() - 0.62 * (modulo(a / (PI / 4.0), 2.0) - 1.0).abs() - 0.12;
        let d = cfg.pick(0.13, 0.1) * (-(star / 0.1).powi(2)).exp() + cfg.pick(0.12, 0.1) * (-(la / 0.07).powi(2)).exp();
        let d = d + (if star > 0.2 { cfg.pick(0.045, 0.0) * (34.0 * star).cos() } else { 0.0 });
        (q - 1.6 + d) * 0.85
    };
    f.add(Func(ball, bb.c - V3::splat(1.75), bb.c + V3::splat(1.75)), 0.06);
    // child's straw sandal
    let qq = Local { c: v(8.7, -4.6, 0.85), r: rot(4.0, -5.0, -38.0), s: 1.0 };
    let sole = move |p: V3| {
        let V3([x, y, z]) = qq.inv(p);
        let e = ((x / (1.0 + 0.1 * y)).powi(2) + (y.abs() / 1.75).powf(2.6) + 1e-09).sqrt() - 1.0;
        smax(e * 0.9, z.abs() - cfg.pick(0.4, 0.56) + cfg.pick(0.09, 0.0) * (0.5 + 0.5 * (2.0 * PI * y / 0.55).cos()), 0.12)
            * 0.85
    };
    f.add(Func(sole, qq.c - V3::splat(2.2), qq.c + V3::splat(2.2)), 0.04);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[qq.p(v(0.0, -1.0, 0.25)), qq.p(v(s * 0.5, -0.4, 0.75)), qq.p(v(s * 0.85, 0.5, 0.3))],
                &vec![cfg.pick(0.32, 0.52); 3],
                5,
            ),
            0.05,
        );
    }
}

fn wheel(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (nz, nf) = (Noise3::new(1.0, seed), Noise3::new(0.45, seed + 1));
    let (rc, half, th) = (WR - 0.75, 0.75, 0.78);
    let n = cfg.choose(14, 10);
    for i in 0..n {
        // squared spokes, waisted toward the rim
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let (d, t) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
        let rr = *RW * M3([d, v(0.0, 1.0, 0.0), t]);
        f.add(Cuboid(WHEEL.p(d * 4.4), v(3.2, cfg.pick(0.4, 0.52), cfg.pick(0.36, 0.52)), 0.12, rr), 0.05);
        f.add(Cuboid(WHEEL.p(d * 2.45), v(0.6, cfg.pick(0.52, 0.6), cfg.pick(0.48, 0.58)), 0.12, rr), 0.1);
        f.add(Cuboid(WHEEL.p(d * (WR - 1.65)), v(0.35, cfg.pick(0.52, 0.6), cfg.pick(0.5, 0.6)), 0.12, rr), 0.08);
    }
    let rim = move |p: V3| {
        let V3([x, y, z]) = WHEEL.inv(p);
        let (r, a) = ((x * x + z * z).sqrt(), z.atan2(x));
        let g = smax((r - rc).abs() - half, y.abs() - th, 0.2);
        let j = (modulo(a / (2.0 * PI / 7.0) + 0.3, 1.0) - 0.5).abs() * (2.0 * PI / 7.0) * r; // felloe joints
        let g = g + cfg.pick(0.24, 0.25) * (-(j / cfg.pick(0.13, 0.2)).powi(2)).exp();
        // chamfer line inside the face, grain, charring
        let g = g + cfg.pick(0.1, 0.0) * (-((r - rc - 0.42) / 0.09).powi(2)).exp();
        let g = g + cfg.pick(0.045, 0.0) * (13.0 * r + 2.0 * nz.at(v(x, y, z))).sin();
        let crack = nz.at(v(x * 0.9, y * 0.9, z * 0.9)).abs();
        let g = g + cfg.pick(0.1, 0.0) * (1.0 - crack / 0.05).clamp(0.0, 1.0) + cfg.pick(0.05, 0.0) * nf.at(v(x, y, z));
        g * 0.8
    };
    f.add(Func(rim, WHEEL.c - V3::splat(WR) - V3::splat(0.3), WHEEL.c + V3::splat(WR) + V3::splat(0.3)), 0.04);
    for i in 0..7 {
        // iron cramps across the joints, on both faces, and tread nails
        let a = 2.0 * PI / 7.0 * (i as f64 + 0.2);
        let (d, t) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
        let rr = *RW * M3([t, v(0.0, 1.0, 0.0), d]);
        for s in [-1.0, 1.0] {
            f.add(
                Cuboid(WHEEL.p(d * (rc - 0.1) + v(0.0, s * (th + 0.02), 0.0)), v(0.95, 0.2, cfg.pick(0.3, 0.45)), 0.06, rr),
                0.02,
            );
            for q in [-1.0, 1.0] {
                f.add(Sphere(WHEEL.p(d * (rc - 0.1) + t * q * 0.68 + v(0.0, s * (th + 0.18), 0.0)), cfg.pick(0.22, 0.32)), 0.02);
            }
        }
        for q in [0.25, 0.5, 0.75] {
            let b = a + 2.0 * PI / 7.0 * q;
            f.add(Ellipsoid(WHEEL.p(v(WR * b.cos(), 0.0, WR * b.sin())), v(0.4, 0.4, 0.4), M3::ID), 0.03);
        }
    }
    let nave = move |p: V3| {
        // turned hub, iron bands, an axle hole at the face
        let V3([x, y, z]) = WHEEL.inv(p);
        let (r, a) = ((x * x + z * z).sqrt(), z.atan2(x));
        let u = (y + 0.55).abs();
        let mut prof = 2.05 - 0.55 * ((u - 0.9) / 2.2).clamp(0.0, 1.0).powf(1.3);
        for [c, w] in [[1.35, 0.26], [2.75, 0.3]] {
            prof = prof + 0.2 * ((w - (u - c).abs()) / 0.07).clamp(0.0, 1.0);
        }
        let prof = prof
            - cfg.pick(0.05, 0.0) * (9.0 * a + 0.6 * (3.0 * y).sin()).sin().abs()
            - cfg.pick(0.12, 0.0) * (-((u - 0.85) / 0.1).powi(2)).exp();
        let g = smax(r - prof, u - 3.2, 0.15);
        smax(g, -smax(r - 0.85, y + 2.9, 0.05), 0.08) * 0.85
    };
    f.add(Func(nave, WHEEL.c - V3::splat(4.4), WHEEL.c + V3::splat(4.4)), 0.1);
    // snapped axle: a stump that ends in splinters
    f.add(Cone(WHEEL.p(v(0.0, 0.0, 0.0)), WHEEL.p(v(0.0, 3.7, 0.0)), 0.95, 0.9), 0.05);
    f.add(Ring(WHEEL.p(v(0.0, 3.0, 0.0)), RW.0[1].unit(), 0.9, 0.24), 0.05);
    for [a, ln] in [[0.3_f64, 1.5_f64], [1.7, 0.9], [2.9, 1.9], [4.1, 1.1], [5.3, 0.7]] {
        let o = v(0.5 * a.cos(), 0.0, 0.5 * a.sin());
        f.add(
            Cone(
                WHEEL.p(o + v(0.0, 3.3, 0.0)),
                WHEEL.p(o * 1.1 + v(0.0, 3.8 + ln, 0.0)),
                cfg.pick(0.5, 0.58),
                cfg.pick(0.32, 0.54),
            ),
            0.05,
        );
    }
}

/// Tongues that follow the turn of the rim (its top runs toward -x), short at the front, long where they trail.
fn fire(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed + 7);
    let n = cfg.choose(23, 15);
    let fits = |pp: &[V3]| {
        pp.iter().all(|&p| {
            let q = WHEEL.p(p);
            q[0].hypot(q[1]) < 11.6
        })
    };
    for i in 0..n {
        let th = (-52.0 + 257.0 * i as f64 / (n as f64 - 1.0)).to_radians();
        let o = v(th.cos(), 0.0, th.sin());
        let tau = v(th.sin(), 0.0, -th.cos()); // back over the top, against the turn
        let w = ((th - 0.5) / 1.1).clamp(0.0, 1.0);
        let tr = (tau * w + v(-0.05, 0.0, 1.0) * (1.0 - w)).unit();
        let trail = ((2.9 - th) / 2.2).clamp(0.0, 1.0);
        let mut ln = (2.0 + 2.1 * trail) * v(1.0, 0.62, 0.85)[i % 3] * rng.uniform(0.9, 1.12);
        let y = v(0.1, 0.5, -0.2)[i % 3];
        let b = o * (WR - 0.15) + v(0.0, y, 0.0);
        let s = [1.0, -1.0][i % 2];
        let c = tr.cross(v(0.0, 1.0, 0.0));
        let path = |ln: f64| {
            vec![
                b,
                b + o * 0.32 * ln + tr * 0.22 * ln,
                b + o * 0.45 * ln + tr * 0.62 * ln + c * 0.1 * s * ln,
                b + o * 0.58 * ln + tr * 0.98 * ln - c * 0.06 * s * ln + v(0.0, 0.3 * s, 0.0),
                b + o * 0.8 * ln + tr * 1.3 * ln + c * 0.1 * s * ln,
            ]
        };
        while !fits(&path(ln)) && ln > 1.0 {
            // stay inside the base
            ln *= 0.94;
        }
        let pp = path(ln);
        let r = cfg.pick(0.52, 0.58) + 0.16 * trail;
        f.add(
            limb(
                &pp.iter().copied().map(|p| WHEEL.p(p)).collect::<Vec<_>>(),
                &[r, r, r * 0.85, (r * 0.6).max(cfg.pick(0.34, 0.54)), cfg.pick(0.31, 0.53)],
                6,
            ),
            0.22,
        );
        if i % 2 == 0 && trail > 0.2 {
            // a lick that parts from the side of the tongue
            let q = pp[1] * 0.4 + pp[2] * 0.6;
            let g = (o - tr * 0.35).unit();
            f.add(
                limb(
                    &[WHEEL.p(q), WHEEL.p(q + g * 0.32 * ln + tr * 0.1 * ln), WHEEL.p(q + g * 0.42 * ln + tr * 0.5 * ln)],
                    &[r * 0.7, (r * 0.55).max(cfg.pick(0.34, 0.54)), cfg.pick(0.31, 0.53)],
                    5,
                ),
                0.2,
            );
        }
    }
    for [a, ln] in (if !cfg.fdm {
        &[[62.0_f64, 2.2], [28.0, 2.6], [-8.0, 2.4], [-38.0, 2.0], [105.0, 1.8]][..]
    } else {
        &[[28.0, 2.4], [-20.0, 2.2]]
    })
    .iter()
    .copied()
    {
        // fire running in along the spokes
        let t = a.to_radians();
        let b = v(t.cos(), 0.0, t.sin()) * (WR - 1.4);
        f.add(
            limb(
                &[
                    WHEEL.p(b),
                    WHEEL.p(b + v(-0.25, -0.35, 0.4 * ln)),
                    WHEEL.p(b + v(0.15, -0.3, 0.72 * ln)),
                    WHEEL.p(b + v(-0.05, -0.2, ln)),
                ],
                &[0.7, 0.62, 0.42, cfg.pick(0.31, 0.53)],
                5,
            ),
            0.3,
        );
    }
}

fn body(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    let pel = WHEEL.p(v(0.1, -2.9, 2.9));
    f.add(Ellipsoid(pel, v(2.15, 1.75, 1.6), *RW), 0.25);
    f.add(limb(&[pel, tt.p(v(0.0, 0.1, -1.6)), tt.p(v(0.0, 0.0, 0.0))], &[1.7, 1.6, 1.75], 5), 0.4);
    f.add(tt.ell(v(0.0, 0.05, 1.2), v(2.25, 1.35, 1.35), M3::ID), 0.45);
    for s in [-1.0, 1.0] {
        // folds pulled into the obi
        for [x, r] in [[1.5, 0.34], [0.9, 0.28]] {
            f.add(
                limb(
                    &[tt.p(v(s * (x + 0.45), -0.85, 1.7)), tt.p(v(s * x, -1.45, 0.5)), tt.p(v(s * x * 0.7, -1.55, -0.9))],
                    &[r * 0.8, r, r * 0.7],
                    5,
                ),
                0.22,
            );
        }
    }
    let (n0, n1) = (tt.p(v(0.0, 0.1, 1.9)), HEAD.p(v(0.0, 0.4, -1.1)));
    f.add(limb(&[n0, n0 * 0.5 + n1 * 0.5 + WHEEL.r * v(0.0, 0.1, 0.0), n1], &[1.0, 0.74, 0.8], 5), 0.3);
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            // neck cords
            f.add(limb(&[HEAD.p(v(s * 0.95, 0.1, -1.0)), tt.p(v(s * 0.28, -0.95, 1.8))], &[0.27, 0.27], 4), 0.15);
        }
    }
    for (q, r, zz) in [(1.0, cfg.pick(0.42, 0.55), 0.0), (0.72, cfg.pick(0.31, 0.46), 0.12)] {
        // collars, left over right
        for s in [-1.0, 1.0] {
            let y = if s > 0.0 { -0.12 } else { 0.08 };
            f.add(
                limb(
                    &[
                        tt.p(v(0.0, 1.35 * q + 0.1, 2.55 + zz)),
                        tt.p(v(s * 1.0 * q, 0.85 * q, 2.65 + zz)),
                        tt.p(v(s * 1.35 * q, -0.2, 2.3 + zz)),
                        tt.p(v(s * 0.95 * q, -1.25 + y, 1.4 + zz)),
                        tt.p(v(-s * 0.1, -1.66 + y, 0.2 + 1.2 * (1.0 - q))),
                        tt.p(v(-s * 0.8 * q, -1.62 + y, -0.8 + 2.0 * (1.0 - q))),
                    ],
                    &vec![r; 6],
                    6,
                ),
                0.05,
            );
        }
    }
    // obi with its cord, and the knot and tails behind
    let ll = Local { c: tt.p(v(0.0, 0.05, -1.75)), r: tt.r * rot(-6.0, 4.0, 0.0), s: 1.0 };
    let obi = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let e = ((x / 2.08).powi(2) + (y / 1.92).powi(2)).sqrt();
        let a = x.atan2(-y);
        let band = cfg.pick(0.09, 0.0) * (11.0 * a + 2.0 * (modulo(z / 0.55, 2.0) - 1.0).abs()).cos();
        smax((e - 1.0) * 1.9 + band, z.abs() - 1.1, 0.2) * 0.85
    };
    f.add(Func(obi, ll.c - V3::splat(2.6), ll.c + V3::splat(2.6)), 0.06);
    for [z, r] in [[0.0, cfg.pick(0.32, 0.46)], [1.05, cfg.pick(0.3, 0.46)], [-1.05, cfg.pick(0.3, 0.46)]] {
        f.add(
            limb(
                &linspace(0.0, 2.0 * PI, 29).map(|a| ll.p(v(2.13 * a.sin(), -1.97 * a.cos(), z))).collect::<Vec<_>>(),
                &vec![r; 29],
                2,
            ),
            0.06,
        );
    }
    f.add(ll.ell(v(0.3, -2.1, 0.0), v(0.5, 0.36, 0.42), M3::ID), 0.05);
    f.add(ll.cuboid(v(0.3, 2.1, 0.5), v(0.8, 0.7, 0.85), 0.3, M3::ID), 0.1);
    for s in [-1.0, 1.0] {
        // obi tails blown back along the wheel
        let p0 = WHEEL.p(v(1.6, -2.4, 4.3 + 0.5 * s));
        let tail = |u: f64, vv: f64| {
            let b = (2.0 * vv - 1.0) * (0.55 + 0.6 * u);
            let x = 4.7 * u;
            let y = -0.2 + 0.45 * (5.0 * u + s).sin() + 0.18 * (5.0 * (2.0 * vv - 1.0)).sin() * u;
            let z = 0.4 * s * u + 0.7 * (4.5 * u + 0.9 * s).sin() + b;
            p0 + RW.0[0] * x + RW.0[1] * y + RW.0[2] * z
        };
        f.add(Cloth::new(tail, cfg.pick(0.36, 0.54), 6.0), 0.1);
    }
}

/// Bare foot from the ankle along d, sole facing -n.
fn foot(cfg: &Cfg, f: &mut Field, an: V3, d: V3, n: V3) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = d.cross(n);
    f.add(limb(&[an - d * 0.35 - n * 0.2, an + d * 0.9 - n * 0.2, an + d * 1.75 - n * 0.45], &[0.55, 0.52, 0.5], 5), 0.15);
    let m = cfg.choose(5, 3);
    for i in 0..m {
        let q = (i as f64 / (m as f64 - 1.0) - 0.5) * 2.0;
        let b = an + d * 1.7 - n * 0.45 + s * q * 0.55;
        f.add(
            limb(
                &[b, b + d * (0.6 - 0.12 * q) + n * 0.12, b + d * (0.95 - 0.2 * q) - n * 0.12],
                &[cfg.pick(0.32, 0.54), cfg.pick(0.32, 0.54), cfg.pick(0.31, 0.53)],
                4,
            ),
            0.04,
        );
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    // (hip, knee, ankle) in the wheel frame
    let (h1, k1, a1) = (WHEEL.p(v(-0.9, -3.4, 2.7)), WHEEL.p(v(-4.1, -5.7, 2.9)), WHEEL.p(v(-4.7, -2.7, -1.9)));
    let (h2, k2, a2) = (WHEEL.p(v(1.0, -3.4, 2.4)), WHEEL.p(v(2.9, -6.0, 0.7)), WHEEL.p(v(4.6, -2.7, -3.0)));
    for (h, k, a, sd) in [(h1, k1, a1, 1.0), (h2, k2, a2, 4.0)] {
        let e = k + (a - k) * 0.72;
        f.add(
            robed::folded(
                &[h, h * 0.5 + k * 0.5 + v(0.0, 0.0, 0.35), k],
                &[1.6, 1.5, 1.3],
                &[0.06, 0.14, 0.05],
                8,
                Folds { n: 8.0, twist: 1.0, seed: sd, soft: 0.0 },
            ),
            0.45,
        );
        f.add(
            robed::folded(
                &[k, k * 0.5 + e * 0.5 + v(0.0, -0.1, 0.0), e],
                &[1.3, 1.25, 1.35],
                &[0.05, 0.2, 0.3],
                8,
                Folds { n: 8.0, twist: -0.8, seed: sd + 1.0, soft: 0.0 },
            ),
            0.35,
        );
        f.add(limb(&[k * 0.3 + a * 0.7, a], &[0.72, 0.52], 4), 0.1);
        f.add(Sphere(a, cfg.pick(0.55, 0.6)), 0.1);
    }
    foot(cfg, f, a1, *RW * v(-0.55, 0.25, -0.8), *RW * v(-0.75, -0.55, 0.35));
    foot(cfg, f, a2, *RW * v(0.6, 0.15, -0.8), *RW * v(0.4, -0.85, 0.3));
    let n = cfg.pick(3.5, 2.5);
    // lap cloth stretched between the shins
    let (c0, c1) = (k1 * 0.95 + h1 * 0.05, k2);
    let lap = |u: f64, vv: f64| {
        let g = 0.55 * (2.0 * PI * n * u + 1.2 * vv).sin() * vv.powf(0.8);
        let sag = (PI * u).sin();
        let (e1, e2) = (k1 + (a1 - k1) * 0.75, k2 + (a2 - k2) * 0.75);
        let (y, z) = (RW.0[1], RW.0[2]);
        let top = c0 + (c1 - c0) * u + (y * 1.6 - z * 0.3) * sag;
        let bot = e1 + (e2 - e1) * u + (y * -0.6 - z * 0.5) * sag - z * (0.55 * (2.5 * PI * u).sin().abs());
        top + (bot - top) * vv + y * g
    };
    f.add(Cloth::new(lap, cfg.pick(0.45, 0.58), 9.5), 0.3);
    // the torn train of the skirt, blown back between the spokes and the fire
    let (q0, q1) = (WHEEL.p(v(1.6, -3.0, 3.6)), WHEEL.p(v(3.6, -4.2, -1.2)));
    let train = |u: f64, vv: f64| {
        let ln = 4.9 * (0.62 + 0.38 * (PI * 2.5 * vv + 0.5).sin().abs()) - 0.8 * vv;
        let y = 0.55 * (6.0 * vv + 3.2 * u).sin() * (0.35 + 0.65 * u) + 1.7 * u;
        q0 + (q1 - q0) * vv + RW.0[0] * ln * u + RW.0[1] * y + RW.0[2] * (1.1 * u + 0.4 * (4.0 * u).sin())
    };
    f.add(Cloth::new(train, cfg.pick(0.44, 0.58), 8.5), 0.3);
}

/// Bony finger through P with a long nail: the last point is the nail's tip.
fn finger(cfg: &Cfg, f: &mut Field, pp: &[V3], r: f64) {
    f.add(limb(&pp[..pp.len() - 1], &vec![r * 1.12, r, r * 0.97, r * 0.95][..pp.len() - 1], 5), 0.05);
    if !cfg.fdm {
        for p in pp[1..pp.len() - 2].iter().copied() {
            f.add(Sphere(p, r * 1.2), 0.1);
        }
    }
    f.add(limb(&[pp[pp.len() - 2], pp[pp.len() - 1]], &[r * 0.95, cfg.pick(0.3, 0.52)], 4), 0.02);
}

/// Long sleeve hanging from the forearm top-cuff, blown along `blow`, its hem torn into tongues.
fn sleeve(cfg: &Cfg, f: &mut Field, top: V3, cuff: V3, ln: f64, blow: V3, seed: f64) {
    let d = (cuff - top).unit();
    let side = d.cross(v(0.0, 0.0, -1.0)).unit();
    let n = cfg.pick(3.5, 2.5);
    let fn_ = |u: f64, vv: f64| {
        let h = ln * vv * (0.72 + 0.28 * (PI * n * u + 0.7).sin().abs() * vv + 0.12 * u);
        let w = (0.5 * (7.0 * u + 1.8 * vv + seed).sin() + 0.13 * (15.0 * u + seed).sin()) * vv.powf(0.7);
        (top + (cuff - top) * u + blow * vv.powf(1.4) + side * w) - v(0.0, 0.0, h)
    };
    f.add(Cloth::new(fn_, cfg.pick(0.44, 0.58), 8.0), 0.25);
    let ee = linspace(0.0, 1.0, 6).map(|vv| fn_(1.0, vv)).collect::<Vec<_>>();
    f.add(limb(&ee, &vec![cfg.pick(0.52, 0.62); 6], 5), 0.1);
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    let r = cfg.pick(0.35, 0.55);
    // right: thrown out at the viewer, claws spread
    let (sh, el, wr) = (tt.p(v(-2.2, 0.0, 1.3)), WHEEL.p(v(-6.1, -5.6, 6.0)), WHEEL.p(v(-7.8, -8.2, 7.3)));
    let d = (wr - el).unit();
    let cuff = el + d * 2.0;
    f.add(
        robed::folded(
            &[sh, sh * 0.5 + el * 0.5 + v(0.0, 0.0, 0.3), el],
            &[1.25, 1.2, 1.15],
            &[0.05, 0.16, 0.2],
            8,
            Folds { n: 7.0, twist: 1.0, seed: 1.0, soft: 0.0 },
        ),
        0.4,
    );
    f.add(robed::folded(&[el, cuff], &[1.15, 1.35], &[0.2, 0.1], 8, Folds { n: 7.0, twist: -0.8, seed: 2.0, soft: 0.0 }), 0.3);
    sleeve(cfg, f, el + v(0.2, 0.7, -0.1), cuff, 5.6, *RW * v(2.0, 2.0, 0.6), 0.4);
    f.sub(Cone(cuff - d * 0.2, cuff + d * 1.5, cfg.pick(0.6, 0.45), cfg.pick(0.66, 0.5)), 0.15);
    f.add(limb(&[el, el * 0.4 + wr * 0.6, wr], &[0.75, cfg.pick(0.58, 0.68), cfg.pick(0.46, 0.6)], 6), 0.1);
    let x = d.cross(v(0.0, 0.0, 1.0)).unit();
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            // tendons
            f.add(limb(&[el + x * s * 0.3 + v(0.0, 0.0, 0.3), wr + x * s * 0.28 + v(0.0, 0.0, 0.12)], &[0.28, 0.27], 4), 0.12);
        }
    }
    let up = (d * 0.5 + v(0.0, 0.0, 1.0)).unit(); // hand bent back at the wrist, palm to the viewer
    let pn = (d - up * d.dot(up)).unit();
    let mut s = up.cross(pn).unit();
    if s[0] > 0.0 {
        s = -s; // s points to the little finger (her right hand, outer side)
    }
    let hand = wr + up * 0.75 + pn * 0.15;
    f.add(Ellipsoid(hand, v(0.95, 0.44, 0.95), M3([s, pn, up])), 0.15);
    let m = cfg.choose(4, 3);
    for i in 0..m {
        let q = (i as f64 / (m as f64 - 1.0) - 0.5) * 2.0;
        let o = (up + s * q * 0.6).unit();
        let ln = 1.05 - 0.13 * q * q;
        let k0 = hand + up * 0.45 + s * q * 0.62;
        let a = k0 + (o * 1.2 - pn * 0.15) * ln;
        let b = a + (o * 0.8 + pn * 0.6) * ln;
        let c = b + (o * 0.25 + pn * 0.7) * ln;
        finger(cfg, f, &[k0, a, b, c, c + pn * 0.75 - o * 0.1], r);
    }
    let k0 = hand - s * 0.65 - up * 0.2;
    let a = k0 - s * 1.0 + up * 0.3 + pn * 0.3;
    let b = a - s * 0.4 + up * 0.55 + pn * 0.5;
    finger(cfg, f, &[k0, a, b, b + up * 0.3 + pn * 0.8], r * 1.05);
    // left: round the child
    let (sh, el, wr) = (tt.p(v(2.2, 0.0, 1.3)), WHEEL.p(v(4.3, -5.0, 4.6)), WHEEL.p(v(1.9, -7.3, 4.2)));
    let d = (wr - el).unit();
    let cuff = el + d * 1.9;
    f.add(
        robed::folded(
            &[sh, sh * 0.5 + el * 0.5 + *RW * v(0.4, 0.0, 0.3), el],
            &[1.25, 1.2, 1.15],
            &[0.05, 0.16, 0.2],
            8,
            Folds { n: 7.0, twist: 1.2, seed: 4.0, soft: 0.0 },
        ),
        0.35,
    );
    f.add(robed::folded(&[el, cuff], &[1.15, 1.25], &[0.2, 0.1], 8, Folds { n: 7.0, twist: -0.8, seed: 5.0, soft: 0.0 }), 0.3);
    sleeve(cfg, f, el + *RW * v(0.3, 0.5, 0.0), cuff, 4.6, *RW * v(2.6, 0.5, 0.5), 2.1);
    f.add(limb(&[el, wr], &[0.75, cfg.pick(0.48, 0.6)], 5), 0.1);
    f.add(Ellipsoid(wr + *RW * v(-0.65, 0.0, 0.1), v(0.95, 0.5, 0.8), *RW), 0.15);
    for i in 0..m {
        // nails dug into the swaddling
        let k0 = wr + *RW * v(-1.1, -0.1, 0.65 - 0.5 * i as f64 * (3.0 / (m as f64 - 1.0)));
        finger(
            cfg,
            f,
            &[k0, k0 + *RW * v(-0.95, -0.3, 0.12), k0 + *RW * v(-1.65, 0.05, 0.05), k0 + *RW * v(-2.15, 0.55, 0.0)],
            r,
        );
    }
}

/// Swaddled infant, crying, held against her front.
fn child(cfg: &Cfg, f: &mut Field) {
    let (c, h) = (WHEEL.p(v(-0.6, -6.5, 3.5)), WHEEL.p(v(2.3, -7.0, 6.2)));
    let ax = (h - c).unit();
    f.add(limb(&[c - ax * 0.7, c * 0.5 + h * 0.5, h - ax * 0.4], &[0.85, 1.3, 1.1], 6), 0.12);
    let y = (*RW * v(0.05, -1.0, 0.25)).unit();
    let y = (y - ax * y.dot(ax)).unit();
    let x = (-y).cross(ax);
    let bb = Local { c: h + ax * 0.45, r: M3([x, -y, ax]), s: 1.0 };
    for z in cfg.choose(&[-3.4, -2.55, -1.7][..], &[-3.2, -1.8]).iter().copied() {
        // bands of the swaddling, crossed
        let ctr = bb.p(v(0.0, 0.15, z));
        f.add(Ring(ctr, (ax + x * 0.35).unit(), 1.13 + 0.16 * ((z + 3.6) / 1.2).min(1.0), cfg.pick(0.31, 0.46)), 0.06);
    }
    f.add(bb.ell(v(0.0, 0.0, 0.1), v(1.2, 1.15, 1.25), M3::ID), 0.08);
    // hood
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 17).map(|a| bb.p(v(1.02 * a.sin(), -0.5, 0.1 + 1.12 * a.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.32, 0.46); 17],
            2,
        ),
        0.06,
    );
    f.add(bb.ell(v(0.0, -0.55, 0.02), v(0.82, 0.72, 0.9), M3::ID), 0.03);
    for s in [-1.0, 1.0] {
        f.add(bb.ell(v(s * 0.42, -1.0, -0.2), v(0.32, 0.27, 0.28), M3::ID), 0.08); // cheeks
        // eyes screwed shut
        f.sub(limb(&[bb.p(v(s * 0.16, -1.28, 0.2)), bb.p(v(s * 0.5, -1.15, 0.12))], &vec![cfg.pick(0.1, 0.14); 2], 3), 0.03);
    }
    f.add(bb.sphere(v(0.0, -1.26, 0.0), 0.16), 0.06);
    f.sub(bb.ell(v(0.0, -1.25, -0.42), v(0.26, 0.3, 0.22), M3::ID), 0.03);
}

fn face(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.2, 0.55), v(1.6, 1.8, 1.6), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.5, -0.45), v(1.25, 1.2, 1.5), M3::ID), 0.35),
        add(ll.ell(v(0.0, -1.05, -2.15), v(0.58, 0.6, 0.5), M3::ID), 0.35),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.72, -1.5, -0.42)), ll.p(v(s * 1.18, -1.0, -0.25)), ll.p(v(s * 1.48, -0.2, 0.0))],
                &[0.38, 0.4, 0.36],
                5,
            ),
            0.2,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 1.33, -0.1, -0.9)), ll.p(v(s * 1.02, -0.6, -1.75)), ll.p(v(s * 0.38, -1.15, -2.3))],
                &[0.4, 0.42, 0.42],
                5,
            ),
            0.25,
        ));
        ops.push(sub(ll.ell(v(s * 1.18, -1.15, -1.05), v(0.3, 0.45, 0.46), M3::ID), 0.3));
        ops.push(sub(ll.ell(v(s * 0.64, -1.78, 0.16), v(0.5, 0.55, 0.4), rot(0.0, s * 18.0, 0.0)), 0.08));
        if !cfg.fdm {
            ops.push(add(ll.sphere(v(s * 0.62, -1.3, 0.14), 0.36), 0.02));
            ops.push(sub(ll.sphere(v(s * 0.58, -1.72, 0.08), 0.14), 0.02));
        }
        ops.push(add(
            limb(
                &[
                    ll.p(v(s * 0.2, -1.7, 0.92)),
                    ll.p(v(s * 0.62, -1.68, 0.76)),
                    ll.p(v(s * 1.12, -1.34, 0.42)),
                    ll.p(v(s * 1.4, -0.95, 0.15)),
                ],
                &[cfg.pick(0.28, 0.38), cfg.pick(0.28, 0.38), cfg.pick(0.26, 0.36), 0.26],
                5,
            ),
            0.12,
        ));
        ops.push(add(ll.sphere(v(s * 0.22, -1.84, -0.36), 0.23), 0.1));
    }
    ops.push(add(
        limb(&[ll.p(v(0.0, -1.62, 0.5)), ll.p(v(0.0, -1.83, 0.1)), ll.p(v(0.0, -2.02, -0.34))], &[0.23, 0.23, 0.29], 5),
        0.12,
    ));
    // the wail: a tall mouth with its corners dragged down
    for [x, z, a, h] in [
        [0.0, -1.34, cfg.pick(0.68, 0.62), 0.7],
        [0.46, -1.5, cfg.pick(0.38, 0.3), 0.42],
        [-0.46, -1.5, cfg.pick(0.38, 0.3), 0.42],
    ] {
        ops.push(sub(ll.ell(v(x, -1.5, z), v(a, cfg.pick(0.85, 0.6), h), rot(0.0, 16.0 * x.signum(), 0.0)), 0.04));
    }
    let m = cfg.choose(4, 3);
    let w = cfg.pick(0.15, 0.26);
    for i in 0..m {
        let b = (i as f64 - (m as f64 - 1.0) / 2.0) * cfg.pick(0.295, 0.48);
        let (y, zz) = (cfg.pick(-1.36, -1.4) + 0.45 * b * b, -0.25 * b * b);
        ops.push(add(ll.cuboid(v(b, y, -0.82 + zz), v(w, 0.28, 0.22), 0.05, M3::ID), cfg.pick(0.015, 0.1)));
        ops.push(add(ll.cuboid(v(b * 0.9, y + 0.08, -1.98 - 0.2 * zz), v(w, 0.28, 0.2), 0.05, M3::ID), cfg.pick(0.015, 0.1)));
    }
    let lip = linspace(0.0, 2.0 * PI, 17)
        .map(|a| ll.p(v(0.82 * a.cos(), -1.62 + 0.42 * a.cos().powi(2), -1.36 + 0.8 * a.sin() - 0.12 * a.cos().powi(2))))
        .collect::<Vec<_>>();
    ops.push(add(limb(&lip, &vec![cfg.pick(0.19, 0.24); 17], 2), 0.1));
    if !cfg.fdm {
        ops.push(add(ll.ell(v(0.0, -1.0, -1.78), v(0.36, 0.45, 0.2), M3::ID), 0.05)); // tongue
    }
    f.apply_ops(&ops);
}

/// Combed back from the parting, then torn away along the lane in twisted locks that run into the fire.
fn hair(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HEAD;
    let r = cfg.pick(0.32, 0.5);
    let lock = |f: &mut Field, rng: &mut Rng, pp: &[V3], w: f64, m: usize| {
        let ax = (pp[pp.len() - 1] - pp[0]).unit();
        let u = ax.cross(v(0.3, 0.2, 1.0)).unit();
        let vv = ax.cross(u);
        let n = pp.len() - 1;
        f.add(limb(pp, &[[vec![w * 0.8, w * 0.95], vec![w * 0.6; pp.len() - 3]].concat(), vec![r]].concat(), 6), 0.12);
        let a0 = rng.uniform(0.0, 6.3);
        let end = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
        for i in 0..m {
            let mut ss = pp
                .iter()
                .zip(linspace(0.0, 1.0, pp.len()))
                .map(|(&p, tt)| {
                    let b = a0 + 2.0 * PI * i as f64 / m as f64 + 1.6 * tt;
                    p + (u * b.cos() + vv * b.sin()) * w * interp(tt, &[0.0, 0.35, 1.0], &[0.8, 1.0, 0.3])
                })
                .collect::<Vec<_>>();
            ss[n] = ss[n] + end * rng.uniform(-1.8, 0.5);
            f.add(
                limb(
                    &ss,
                    &[[vec![r * 1.1, r * 1.15], vec![r * 1.05; pp.len() - 3]].concat(), vec![cfg.pick(0.31, 0.53)]].concat(),
                    6,
                ),
                0.05,
            );
        }
    };
    f.add(ll.ell(v(0.0, 0.65, 0.95), v(1.75, 1.7, 1.45), M3::ID), 0.1);
    let n = cfg.choose(13, 7);
    for i in 0..n {
        let b = -1.0 + 2.0 * i as f64 / (n as f64 - 1.0);
        let (x, z) = (1.68 * (1.35 * b).sin(), 0.6 + 1.35 * (1.35 * b).cos());
        f.add(
            limb(
                &[
                    ll.p(v(x * 0.92, -0.95 + 0.7 * b * b, z * 0.95)),
                    ll.p(v(x * 1.12, -0.2, z * 1.12 + 0.05)),
                    ll.p(v(x * 1.15, 1.0, z * 1.1 + 0.1)),
                    ll.p(v(x * 0.9, 2.2, z * 0.8 + 0.3)),
                ],
                &[r * 0.9, r, r, r],
                5,
            ),
            0.05,
        );
    }
    f.add(ll.ell(v(0.2, 1.6, 0.1), v(1.4, 1.1, 1.5), M3::ID), 0.3);
    let m = cfg.choose(5, 3);
    for (h, pp, q) in [
        (v(0.3, 1.0, 1.9), [v(1.5, -4.2, 13.1), v(4.2, -3.0, 12.7), v(7.0, -2.0, 14.0)], 0.8),
        (v(0.9, 1.4, 1.4), [v(2.1, -4.1, 11.9), v(4.8, -2.8, 10.9), v(8.0, -1.6, 11.8)], 0.9),
        (v(1.2, 1.2, 0.6), [v(2.2, -4.4, 10.5), v(4.9, -3.2, 9.0), v(8.2, -1.8, 9.6)], 0.85),
        (v(0.9, 1.6, -0.2), [v(2.0, -4.0, 9.2), v(4.4, -2.7, 7.6), v(7.6, -1.6, 7.4)], 0.8),
        (v(-0.5, 1.6, 1.4), [v(0.6, -3.2, 12.6), v(2.7, -1.6, 13.0), v(4.8, -0.5, 15.0)], 0.85),
        (v(-0.7, 1.7, 0.4), [v(0.6, -2.6, 10.8), v(2.6, -1.2, 10.4), v(5.6, -0.6, 12.0)], 0.9),
        (v(-0.4, 1.7, -0.6), [v(0.8, -2.5, 9.2), v(3.0, -1.6, 8.2), v(5.4, -0.8, 8.8)], 0.8),
    ] {
        lock(f, rng, &[vec![ll.p(h)], pp.iter().copied().map(|p| WHEEL.p(p)).collect::<Vec<_>>()].concat(), q, m);
    }
    for s in [-1.0, 1.0] {
        // locks that frame the face, dragged the same way
        lock(
            f,
            rng,
            &[
                ll.p(v(s * 1.45, -0.35, 1.1)),
                ll.p(v(s * 1.9 + 0.1, -0.5, -0.5)),
                ll.p(v(s * 1.75 + 0.5, -0.2, -2.1)),
                ll.p(v(s * 1.7 + 1.5, 0.3, -3.4)),
            ],
            0.4,
            cfg.choose(3, 2),
        );
        f.add(
            limb(
                &[
                    ll.p(v(s * 0.8, -1.0, 1.75)),
                    ll.p(v(s * 1.62, -1.2, 1.0)),
                    ll.p(v(s * 1.85, -1.2, -0.3)),
                    ll.p(v(s * 1.75 + 0.3, -1.1, -1.4)),
                ],
                &[r, r, r, cfg.pick(0.31, 0.53)],
                6,
            ),
            0.05,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6767;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 27.0), cfg.vox(0.088));
    lane(cfg, &mut f, r_top, seed);
    props(cfg, &mut f, seed);
    wheel(cfg, &mut f, seed);
    fire(cfg, &mut f, seed);
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 27.0), f.h); // the rider keeps a crease where she meets the wheel
    body(cfg, &mut g);
    legs(cfg, &mut g);
    arms(cfg, &mut g);
    child(cfg, &mut g);
    hair(cfg, &mut g, &mut rng);
    face(cfg, &mut g);
    yokai::merge(&mut f, &g, 0.1);
    let head_top = HEAD.p(v(0.0, 0.5, 2.55))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
