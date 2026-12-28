//! Ao-andon, Medium, 25 mm base: the blue lantern spirit of Japanese folklore. At a gathering for a hundred ghost
//! stories (hyakumonogatari) a light is put out after each tale; when the last one goes dark, she comes out of the andon.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::kits::robed;
use crate::kits::robed::Folds;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const MAT: f64 = 0.55;
const LAMP: [f64; 2] = [1.5, 3.6];
const LW: f64 = 2.55;
const LZ0: f64 = MAT + 1.3;
const LZ1: f64 = MAT + 8.3;
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -0.5, 18.4), r: rot(20.0, 4.0, -6.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.35, -3.0, 23.1), r: rot(13.0, -8.0, -8.0), s: 1.08 });
const CANDLE: [f64; 2] = [-4.3, -7.5];
const FLAME: V3 = v(CANDLE[0], CANDLE[1], 9.7);
const ZS: [f64; 6] = [7.0, 9.0, 11.0, 13.0, 15.0, 16.9];
/// Center line (x, y) at the heights ZS and radius of the flame-skirt.
static CENTER: LazyLock<[Pchip; 2]> = LazyLock::new(|| {
    [[1.5, 1.45, 1.15, 0.75, 0.3, 0.1], [3.6, 3.5, 3.0, 2.1, 1.0, 0.1]].map(|y| Pchip::new(ZS.to_vec(), y.to_vec()))
});
static RADIUS: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(vec![6.0, 9.0, 10.5, 12.5, 14.3, 15.6, 17.5], vec![2.1, 1.95, 2.15, 2.75, 2.95, 2.6, 2.2]));
/// Two tatami mats: cloth borders either side of the joint, woven grain that turns on the second mat.
fn floor(cfg: &Cfg, r_top: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let joint = -1.6;
    let (p, d) = (cfg.pick(0.62, 1.3), cfg.pick(0.1, 0.12));
    let fn_ = move |at: V3| {
        let q = (at[0] - joint).abs();
        let a = if at[0] < joint { at[1] } else { at[0] };
        let b = if at[0] < joint { at[0] } else { at[1] };
        let weave = 0.5 + 0.5 * (2.0 * PI * a / p).cos();
        let warp = cfg.pick(0.05, 0.0) * ((2.0 * PI * b / 2.4).cos() * 6.0 - 5.0).clamp(0.0, 1.0);
        let h = MAT - d * (1.0 - weave) - warp;
        let cloth = MAT
            + 0.16
            + cfg.pick(0.05, 0.0) * (2.0 * PI * at[1] / 1.5).sin().signum() * (1.0 - (q - 0.75).abs() / 0.3).clamp(0.0, 1.0);
        let h = if q < 1.35 { cloth } else { h };
        let h = h - 0.4 * (1.0 - q / cfg.pick(0.17, 0.25)).clamp(0.0, 1.0);
        ((at[2] - h) * 0.8).max((at[0].powi(2) + at[1].powi(2)).sqrt() - r_top)
    };
    Func(fn_, v(-r_top, -r_top, -0.7), v(r_top, r_top, MAT + 0.5))
}

/// Burnt-out candle in its dish: a stub with a dead wick, slumped wax.
fn stub(cfg: &Cfg, f: &mut Field, x: f64, y: f64, h: f64, lean: f64) {
    let b = v(x, y, MAT);
    f.add(Cone(b + v(0.0, 0.0, 0.1), b + v(0.0, 0.0, 0.3), 0.85, 0.95), 0.05);
    f.add(Ring(b + v(0.0, 0.0, 0.5), UP, 1.0, cfg.pick(0.31, 0.45)), 0.08);
    let t = b + v(lean, 0.1 * lean, h);
    f.add(Cone(b + v(0.0, 0.0, 0.3), t, 0.6, 0.52), 0.15);
    if !cfg.fdm {
        f.sub(Ellipsoid(t + v(0.0, 0.0, 0.55), v(0.36, 0.36, 0.25), M3::ID), 0.06);
        f.add(limb(&[t + v(0.0, 0.0, 0.1), t + v(0.02, 0.0, 0.7), t + v(0.2, 0.0, 1.0)], &[0.33, 0.32, 0.31], 4), 0.04);
        for [a, q] in [[0.6_f64, 0.5_f64], [2.6, 0.7], [4.4, 0.35]] {
            let o = v(a.cos(), a.sin(), 0.0) * 0.5;
            f.add(limb(&[t + o + v(0.0, 0.0, 0.3), t + o * 0.9 - v(0.0, 0.0, q * h * 0.5)], &[0.22, 0.26], 3), 0.08);
        }
    }
}

fn candlestick(cfg: &Cfg, f: &mut Field) {
    let c = v(CANDLE[0], CANDLE[1], 0.0);
    let z = |h: f64| c + v(0.0, 0.0, h);
    f.add(Cone(z(MAT), z(MAT + 0.35), 1.45, 1.3), 0.0);
    f.add(Cone(z(MAT + 0.7), z(MAT + 1.4), 0.75, 0.45), 0.35);
    f.add(Cone(z(1.0), z(5.4), cfg.pick(0.44, 0.6), cfg.pick(0.44, 0.6)), 0.15);
    for [h, r] in [[2.4_f64, 0.68_f64], [3.9, 0.62]] {
        f.add(Ellipsoid(z(h), v(r.max(cfg.pick(0.0, 0.8)), r.max(cfg.pick(0.0, 0.8)), 0.38), M3::ID), 0.1);
    }
    f.add(Cone(z(5.0), z(5.75), 0.5, 1.0), 0.1);
    f.add(Ring(z(5.95), UP, 1.12, cfg.pick(0.32, 0.48)), 0.08);
    f.add(Cone(z(5.7), z(8.4), 0.72, 0.62), 0.12);
    for (a, h, l) in [(0.4_f64, 8.3_f64, 1.4_f64), (1.9, 8.3, 0.8), (3.3, 8.3, 1.9), (4.9, 8.3, 1.1)] {
        // running wax
        let o = v(a.cos(), a.sin(), 0.0);
        f.add(limb(&[z(h) + o * 0.5, z(h - 0.4) + o * 0.6, z(h - l) + o * 0.62], &[0.24, 0.26, 0.31], 4), 0.08);
    }
    f.add(limb(&[z(8.4), z(9.3), FLAME, FLAME + v(0.1, 0.05, 0.85)], &[0.32, 0.45, 0.52, cfg.pick(0.28, 0.42)], 5), 0.08);
}

/// The fled storyteller's cushion with an open book on it.
fn cushion(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: v(5.6, -6.0, MAT + 0.45), r: rot(0.0, 0.0, 24.0), s: 1.0 };
    let pad = move |p: V3| {
        let V3([x, y, z]) = ll.inv(p);
        let e = (x.abs().max(y.abs()) / 2.9).clamp(0.0, 1.0);
        let h = 0.3 + 0.55 * (1.0 - e.powi(3)).clamp(0.0, 1.0).sqrt() + cfg.pick(0.09, 0.0) * (3.0 * x + 2.0 * y.sin()).sin() * e;
        let pinch = 0.28
            * (if y.abs() > x.abs() { (PI * x / 5.8).cos().powi(2) } else { 0.0 }
                + if x.abs() >= y.abs() { (PI * y / 5.8).cos().powi(2) } else { 0.0 });
        smax(z.abs() - h, smax(x.abs(), y.abs(), 0.5) - 2.95 + pinch, 0.35) * 0.75
    };
    f.add(Func(pad, ll.c - v(4.4, 4.4, 1.0), ll.c + v(4.4, 4.4, 1.0)), 0.05);
    for sx in [-1.0, 1.0] {
        // corner tassels
        for sy in [-1.0, 1.0] {
            let p = ll.p(v(sx * 2.75, sy * 2.75, 0.0));
            let o = ll.r * v(sx, sy, 0.0) * 0.7;
            f.add(limb(&[p, p + o * 0.3, p + o * 0.6 - v(0.0, 0.0, 0.25)], &[0.33, 0.3, cfg.pick(0.33, 0.5)], 3), 0.08);
        }
    }
    let bb = Local { c: ll.p(v(0.1, 0.15, 0.95)), r: ll.r * rot(6.0, -3.0, -14.0), s: 1.0 };
    for s in [-1.0, 1.0] {
        // two leaves that swell up from the gutter
        let leaf = move |p: V3| {
            let V3([x, y, z]) = bb.inv(p);
            let t = (x * s / 1.75).clamp(0.0, 1.0);
            let top = 0.22 + 0.34 * (PI * t.powf(0.6)).sin();
            let line = if t < 0.93 {
                if t > 0.12 {
                    if y.abs() < 0.95 + 0.25 * (5.0 * (x / 0.58).round_ties_even()).sin() {
                        if (2.0 * PI * x / 0.58).cos() > 0.45 { cfg.pick(0.09, 0.0) } else { 0.0 }
                    } else {
                        0.0
                    }
                } else {
                    0.0
                }
            } else {
                0.0
            };
            smax((z - top + line).max(-z - 0.45), ((x * s - 0.87).abs() - 0.88).max(y.abs() - 1.35), 0.08) * 0.85
        };
        f.add(Func(leaf, bb.c - V3::splat(2.4), bb.c + V3::splat(2.4)), 0.0);
    }
}

/// Andon: frame, lattice and paper, the front torn open on the burning oil dish.
fn lamp(cfg: &Cfg, f: &mut Field, seed: u64) {
    let c = v(LAMP[0], LAMP[1], 0.0);
    let ll = Local { c: c, r: rot(0.0, 0.0, 14.0), s: 1.0 };
    let (zc, hz) = ((LZ0 + LZ1) / 2.0, (LZ1 - LZ0) / 2.0);
    f.add(ll.cuboid(v(0.0, 0.0, zc), v(LW - 0.12, LW - 0.12, hz), 0.05, M3::ID), 0.0);
    // torn front panel: a ragged hollow with a lip of curled paper
    let nz = Noise3::new(0.8, seed);
    let dish = ll.p(v(0.1, -LW + 0.9, LZ0 + 2.0));
    let hollow = Ellipsoid(dish + v(0.0, 0.0, 0.9), v(1.65, 1.9, 2.1), ll.r);
    f.sub(Func(|p: V3| hollow.at(p) + cfg.pick(0.3, 0.12) * nz.at(p), dish - V3::splat(3.2), dish + V3::splat(3.6)), 0.05);
    f.add(ll.cone(v(0.1, -LW + 1.25, LZ0 + 0.3), v(0.1, -LW + 1.25, LZ0 + 0.95), 0.6, 1.0), 0.1);
    for (dx, h, r) in [(-0.35, 2.0, 0.5), (0.4, 2.7, 0.55), (0.05, 1.5, 0.6)] {
        let b = ll.p(v(0.1 + dx, -LW + 1.1, LZ0 + 1.1));
        f.add(limb(&[b, b + v(0.15 * dx, -0.2, h * 0.5), b + v(-0.5 * dx, 0.1, h)], &[r, r, cfg.pick(0.3, 0.45)], 5), 0.12);
    }
    let m = cfg.choose(9, 6);
    for i in 0..m {
        // torn flaps of paper blown outward round the hole
        let a = 2.0 * PI * (i as f64 + 0.3) / m as f64;
        let p = ll.p(v(0.1 + 1.55 * a.cos(), -LW + 0.12, LZ0 + 2.95 + 1.95 * a.sin()));
        let (o, t) = (ll.r * v(a.cos(), 0.0, a.sin()), ll.r * v(-a.sin(), 0.0, a.cos()));
        let (ln, w) = ([1.25, 0.85, 1.05][i % 3], cfg.pick(0.62, 0.75));
        let flap = |u: f64, vv: f64| {
            let b = (2.0 * vv - 1.0) * w * (1.0 - 0.92 * u);
            p + o * ln * 0.75 * u + ll.r.0[1] * -ln * (1.5 * u).sin() * 0.75 + t * (b + 0.25 * u * u)
        };
        f.add(Cloth::new(flap, cfg.pick(0.31, 0.5), 2.6), 0.06);
    }
    // lattice, posts, rails
    let r = cfg.pick(0.23, 0.36);
    for face in 0..4 {
        let ff = Local { c: c, r: ll.r * rot(0.0, 0.0, 90.0 * face as f64), s: 1.0 };
        for i in 1..cfg.choose(4, 3) {
            let x = -LW + 2.0 * LW * i as f64 / cfg.pick(4.0, 3.0);
            if face > 0 {
                f.add(ff.cuboid(v(x, -LW + 0.15, zc), v(r, 0.2, hz), 0.05, M3::ID), 0.03);
            }
        }
        for i in 1..cfg.choose(5, 4) {
            let z = LZ0 + 2.0 * hz * i as f64 / cfg.pick(5.0, 4.0);
            if face > 0 {
                f.add(ff.cuboid(v(0.0, -LW + 0.15, z), v(LW, 0.2, r), 0.05, M3::ID), 0.03);
            }
        }
        if !(face > 0) {
            // broken lattice ends at the front
            for (x0, x1, z) in [(-LW, -1.5, 0.72), (1.45, LW, 0.72), (-LW, -1.75, 0.3), (1.8, LW, 0.3)] {
                f.add(
                    ff.cuboid(
                        v((x0 + x1) / 2.0, -LW + 0.08, LZ0 + 2.0 * hz * z),
                        v((x1 - x0) / 2.0, 0.27, cfg.pick(0.24, 0.4)),
                        0.05,
                        rot(0.0, 6.0 * (z - 0.5), 0.0),
                    ),
                    0.03,
                );
            }
        }
        f.add(
            ff.cuboid(
                v(-LW, -LW, (LZ1 + MAT) / 2.0 + 0.2),
                v(cfg.pick(0.46, 0.56), cfg.pick(0.46, 0.56), (LZ1 - MAT) / 2.0 + 0.55),
                0.1,
                M3::ID,
            ),
            0.03,
        );
        for [z, e] in [[LZ0, cfg.pick(0.4, 0.56)], [LZ1 - 0.1, cfg.pick(0.42, 0.56)]] {
            f.add(ff.cuboid(v(0.0, -LW, z), v(LW, cfg.pick(0.4, 0.55), e), 0.08, M3::ID), 0.03);
        }
    }
    // fire at the mouth of the lamp: tongues that lap over the rails and climb round her
    let m = cfg.choose(11, 7);
    for i in 0..m {
        let a = 2.0 * PI * i as f64 / m as f64 + 0.3;
        let o = v(a.cos(), a.sin(), 0.0);
        let t = v(-o[1], o[0], 0.0);
        let h = v(4.2, 2.6, 3.4)[i % 3];
        let q = c + v(0.0, 0.0, LZ1);
        f.add(
            limb(
                &[
                    q + o * 1.5 - v(0.0, 0.0, 0.3),
                    q + o * 2.35 + t * 0.4 + v(0.0, 0.0, 0.25 * h),
                    q + o * 2.5 + t * 1.2 + v(0.0, 0.0, 0.6 * h),
                    q + o * 2.9 + t * 1.5 + v(0.0, 0.0, h),
                ],
                &[0.95, 0.8, 0.55, cfg.pick(0.29, 0.45)],
                6,
            ),
            0.35,
        );
    }
}

/// Centre line of the flame-skirt, from the lamp's mouth up to the waist.
fn axis(z: f64) -> [f64; 2] {
    [0, 1].map(|i| CENTER[i].at(z.clamp(7.0, 16.9)))
}

/// Flame that turns to cloth: folds winding up out of the lamp into the kimono.
fn skirt(cfg: &Cfg, f: &mut Field) {
    let fn_ = move |p: V3| {
        let [cx, cy] = axis(p[2]);
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (r, a) = ((x * x + y * y).sqrt(), x.atan2(-y));
        let rr = RADIUS.at(p[2].clamp(6.0, 17.5));
        let g = ((16.2 - p[2]) / 3.0).clamp(0.0, 1.0);
        let aw = a - 0.3 * (p[2] - 8.0) + 0.15 * (2.0 * a + 0.4 * p[2]).sin();
        let fold = ((3.5 * aw).sin().powi(2) + 0.02).sqrt() - 0.6;
        let fine = (14.0 * aw + (0.8 * p[2]).sin()).sin() * cfg.pick(0.07, 0.0);
        let w = ((r - 0.8) / 0.8).clamp(0.0, 1.0);
        smax((r - rr - (cfg.pick(0.8, 0.6) * fold + fine) * g * w) * 0.7, p[2] - 16.6, 0.2)
    };
    f.add(Func(fn_, v(-3.6, -4.0, 7.2), v(5.6, 7.8, 16.8)), 0.3);
    // tongues that peel off the skirt
    for [a, z, h, s] in [[1.9_f64, 11.2_f64, 3.6_f64, 1.0_f64], [-2.2, 11.8, 3.8, -1.0], [-1.35, 10.4, 3.0, -1.0]] {
        let [cx, cy] = axis(z);
        let o = v(a.sin(), -a.cos(), 0.0);
        let p = v(cx, cy, z) + o * 2.2;
        let t = v(o[1], -o[0], 0.0) * s;
        f.add(
            limb(
                &[
                    p - v(0.0, 0.0, 0.8),
                    p + o * 0.9 + v(0.0, 0.0, 0.3 * h),
                    p + o * 1.7 + t * 0.4 + v(0.0, 0.0, 0.65 * h),
                    p + o * 1.8 + t * 0.9 + v(0.0, 0.0, h),
                ],
                &[0.9, 0.8, 0.55, cfg.pick(0.29, 0.45)],
                6,
            ),
            0.4,
        );
    }
}

fn torso(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    f.add(tt.ell(v(0.0, 0.0, -0.4), v(1.95, 1.55, 2.6), M3::ID), 0.3);
    f.add(tt.ell(v(0.0, 0.1, 1.55), v(2.35, 1.35, 1.25), M3::ID), 0.5);
    for s in [-1.0, 1.0] {
        // folds of the bodice running into the obi
        for [x, r] in [[1.55, 0.36], [0.95, 0.3]] {
            f.add(
                limb(
                    &[tt.p(v(s * (x + 0.5), -0.9, 2.0)), tt.p(v(s * x, -1.45, 0.6)), tt.p(v(s * x * 0.7, -1.5, -1.2))],
                    &[r * 0.8, r, r * 0.7],
                    5,
                ),
                0.25,
            );
        }
    }
    // neck with tendons, collarbones
    let (n0, n1) = (tt.p(v(0.0, 0.2, 2.2)), HEAD.p(v(0.0, 0.45, -1.0)));
    f.add(limb(&[n0, n0 * 0.5 + n1 * 0.5 + v(0.0, 0.1, 0.0), n1], &[1.0, 0.72, 0.8], 5), 0.3);
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            f.add(limb(&[HEAD.p(v(s * 1.0, 0.1, -0.9)), tt.p(v(s * 0.3, -0.95, 2.0))], &[0.27, 0.27], 4), 0.15);
        }
    }
    // collars, left over right: the outer band and the under-collar inside it
    for (q, r, zz) in [(1.0, cfg.pick(0.42, 0.55), 0.0), (0.72, cfg.pick(0.31, 0.46), 0.12)] {
        for s in [-1.0, 1.0] {
            let y = if s > 0.0 { -0.12 } else { 0.08 };
            f.add(
                limb(
                    &[
                        tt.p(v(0.0, 1.35 * q + 0.1, 2.85 + zz)),
                        tt.p(v(s * 1.0 * q, 0.85 * q, 2.95 + zz)),
                        tt.p(v(s * 1.35 * q, -0.2, 2.6 + zz)),
                        tt.p(v(s * 0.95 * q, -1.2 + y, 1.6 + zz)),
                        tt.p(v(-s * 0.1, -1.62 + y, 0.3 + 1.2 * (1.0 - q))),
                        tt.p(v(-s * 0.9 * q, -1.6 + y, -0.9 + 2.2 * (1.0 - q))),
                    ],
                    &vec![r; 6],
                    6,
                ),
                0.05,
            );
        }
    }
}

fn obi(cfg: &Cfg, f: &mut Field) {
    let (c, rr) = (v(0.05, 0.0, 16.6), rot(14.0, 3.0, -3.0));
    let ll = Local { c: c, r: rr, s: 1.0 };
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = (rr.inv(q)).0;
        let e = ((x / 2.4).powi(2) + (y / 2.05).powi(2)).sqrt();
        let a = x.atan2(-y);
        let band = cfg.pick(0.09, 0.0) * (12.0 * a + 2.0 * (modulo(z / 0.6, 2.0) - 1.0).abs()).cos();
        smax((e - 1.0) * 2.1 + band, z.abs() - 1.25, 0.2) * 0.85
    };
    f.add(Func(fn_, c - V3::splat(2.9), c + V3::splat(2.9)), 0.06);
    for [z, r] in [[0.05, cfg.pick(0.33, 0.46)], [1.2, cfg.pick(0.3, 0.46)], [-1.2, cfg.pick(0.3, 0.46)]] {
        let ring = linspace(0.0, 2.0 * PI, 29).map(|a| ll.p(v(2.45 * a.sin(), -2.1 * a.cos(), z))).collect::<Vec<_>>();
        f.add(limb(&ring, &vec![r; 29], 2), 0.06);
    }
    f.add(ll.ell(v(-0.2, -2.25, 0.05), v(0.55, 0.4, 0.48), M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[ll.p(v(-0.2, -2.2, 0.0)), ll.p(v(-0.2 + s * 0.45, -2.5, -1.0)), ll.p(v(-0.2 + s * 0.4, -2.5, -2.3))],
                &[cfg.pick(0.31, 0.46), cfg.pick(0.31, 0.46), cfg.pick(0.42, 0.54)],
                4,
            ),
            0.05,
        );
    }
    // bow: two loops, a knot, and long ends that stream away from her
    for s in [-1.0, 1.0] {
        let kk = Local { c: ll.p(v(s * 1.75, 2.75, 0.75)), r: rr * rot(0.0, s * -16.0, s * 14.0), s: 1.0 };
        let loop_ = move |p: V3| {
            let q = v(p[0] - kk.c[0], p[1] - kk.c[1], p[2] - kk.c[2]);
            let [x, y, z] = (kk.r.inv(q)).0;
            let t = ((x * s + 1.8) / 3.6).clamp(0.0, 1.0);
            let h = 0.6 + 1.05 * (PI / 2.0 * t).sin();
            let pl = cfg.pick(0.13, 0.0) * (2.9 * z / (0.45 + 0.55 * t)).sin().abs();
            smax(smax(z.abs() - h, x.abs() - 1.8, 0.5), y.abs() - 0.5 - 0.4 * (PI * t.clamp(0.05, 1.0).powf(0.8)).sin() + pl, 0.3)
                * 0.8
        };
        f.add(Func(loop_, kk.c - V3::splat(2.6), kk.c + V3::splat(2.6)), 0.08);
        let p0 = ll.p(v(s * 0.4, 2.7, 0.2));
        let tail = |u: f64, vv: f64| {
            let b = (2.0 * vv - 1.0) * (0.6 + 0.75 * u);
            let ripple = 0.3 * (5.5 * (2.0 * vv - 1.0) + 2.0 * u).sin() * u.powf(0.5);
            v(
                p0[0] + s * (0.3 + 2.2 * u + 0.5 * (4.0 * u).sin()) + 0.85 * b,
                p0[1] + 0.3 + 3.9 * u.powf(0.8) + ripple,
                p0[2] - 3.6 * u
                    + 1.0 * (5.2 * u + 0.6 * s).sin()
                    + 0.5 * b * s
                    + 0.7 * ((2.0 * vv - 1.0).abs() - 0.5) * (u - 0.7).clamp(0.0, 1.0) * 3.0,
            )
        };
        f.add(Cloth::new(tail, cfg.pick(0.36, 0.54), 7.0), 0.1);
    }
    f.add(ll.cuboid(v(0.0, 2.75, 0.4), v(0.65, 0.65, 0.9), 0.3, M3::ID), 0.1);
}

/// Long sleeve hanging below the forearm top-cuff, its hem torn into tongues.
fn sleeve(cfg: &Cfg, f: &mut Field, top: V3, cuff: V3, ln: f64, blow: V3, seed: f64) {
    let d = (cuff - top).unit();
    let side = d.cross(v(0.0, 0.0, -1.0)).unit();
    let n = cfg.pick(3.5, 2.5);
    let fn_ = |u: f64, vv: f64| {
        let h = ln * vv * (0.72 + 0.28 * (PI * n * u + 0.7).sin().abs() * vv + 0.16 * u);
        let w = (0.62 * (7.0 * u + 1.8 * vv + seed).sin() + 0.15 * (15.0 * u + seed).sin()) * vv.powf(0.7);
        (top + (cuff - top) * u + blow * vv.powf(1.5) + side * w) - v(0.0, 0.0, h)
    };
    f.add(Cloth::new(fn_, cfg.pick(0.44, 0.58), 9.0), 0.25);
    let ee = linspace(0.0, 1.0, 6).map(|q| fn_(1.0, q)).collect::<Vec<_>>();
    f.add(limb(&ee, &vec![cfg.pick(0.55, 0.64); 6], 5), 0.1);
}

/// Bony finger through P with a long nail: the last point is the nail's tip.
fn finger(cfg: &Cfg, f: &mut Field, pp: &[V3], r: f64) {
    f.add(limb(&pp[..pp.len() - 1], &vec![r * 1.12, r, r * 0.97, r * 0.95][..pp.len() - 1], 5), 0.05);
    if !cfg.fdm {
        for p in pp[1..pp.len() - 2].iter().copied() {
            f.add(Sphere(p, r * 1.2), 0.1);
        }
    }
    f.add(limb(&[pp[pp.len() - 2], pp[pp.len() - 1]], &[r * 0.95, cfg.pick(0.27, 0.49)], 4), 0.02);
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let tt = *TORSO;
    let r = cfg.pick(0.34, 0.54);
    // right: down to the last candle, thumb and forefinger closing on the flame
    let (sh, el, wr) = (tt.p(v(-2.35, 0.1, 1.55)), v(-5.3, -1.3, 16.6), v(-5.0, -5.6, 13.2));
    let d = (wr - el).unit();
    let cuff = el + d * 2.0;
    f.add(
        robed::folded(
            &[sh, sh * 0.5 + el * 0.5 + v(-0.2, 0.0, 0.3), el],
            &[1.25, 1.2, 1.15],
            &[0.05, 0.18, 0.22],
            8,
            Folds { n: 7.0, twist: 1.0, seed: 1.0, soft: 0.0 },
        ),
        0.4,
    );
    f.add(robed::folded(&[el, cuff], &[1.15, 1.35], &[0.2, 0.1], 8, Folds { n: 7.0, twist: -0.8, seed: 2.0, soft: 0.0 }), 0.3);
    sleeve(cfg, f, el + v(0.2, 0.7, -0.2), cuff, 7.4, v(-0.4, 1.7, 0.0), 0.4);
    f.sub(Cone(cuff - d * 0.2, cuff + d * 1.5, cfg.pick(0.6, 0.45), cfg.pick(0.66, 0.5)), 0.15);
    f.add(limb(&[el, el * 0.4 + wr * 0.6, wr], &[0.75, cfg.pick(0.58, 0.68), cfg.pick(0.44, 0.6)], 6), 0.1);
    let x = d.cross(v(0.0, 0.0, 1.0)).unit();
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            f.add(limb(&[el + x * s * 0.3 + v(0.0, 0.0, 0.3), wr + x * s * 0.28 + v(0.0, 0.0, 0.12)], &[0.28, 0.27], 4), 0.12);
        }
    }
    f.add(Sphere(wr + v(-0.3, 0.0, 0.2), 0.4), 0.12);
    let hand = wr + v(0.15, -0.85, -0.6);
    f.add(Ellipsoid(hand, v(0.85, 0.95, 0.42), rot(38.0, 0.0, 0.0)), 0.15);
    finger(
        cfg,
        f,
        &[
            hand + v(0.25, -0.5, -0.1),
            hand + v(0.35, -1.9, 0.05),
            hand + v(0.5, -2.45, -1.0),
            FLAME + v(0.0, -0.8, 0.25),
            FLAME + v(-0.02, -0.5, -0.35),
        ],
        r,
    );
    finger(
        cfg,
        f,
        &[hand + v(0.5, 0.0, -0.1), hand + v(1.05, -0.4, -1.05), FLAME + v(0.75, 0.85, 0.55), FLAME + v(0.45, 0.5, -0.15)],
        r * 1.05,
    );
    let m = cfg.choose(3, 2);
    for i in 0..m {
        // the others fanned out, little finger highest
        let q = i as f64 / (m as f64 - 1.0);
        let k0 = hand + v(-0.1 - 0.55 * q, -0.5, 0.0);
        let k1 = k0 + v(-0.3 - 0.45 * q, -1.35, 0.35 + 0.3 * q);
        let k2 = k1 + v(-0.3 - 0.35 * q, -0.95, -0.35 + 0.4 * q);
        finger(
            cfg,
            f,
            &[k0, k1, k2, k2 + v(-0.15 - 0.2 * q, -0.65, -0.65 + 0.2 * q), k2 + v(-0.2 - 0.35 * q, -1.1, -1.45 + 0.35 * q)],
            r,
        );
    }
    // left: raised, claws spread
    let (sh, el, wr) = (tt.p(v(2.35, 0.1, 1.55)), v(5.5, -0.9, 17.9), v(7.1, -3.0, 21.3));
    let d = (wr - el).unit();
    let cuff = el + d * 1.6;
    f.add(
        robed::folded(
            &[sh, sh * 0.5 + el * 0.5 + v(0.1, 0.0, 0.3), el],
            &[1.25, 1.2, 1.15],
            &[0.05, 0.18, 0.22],
            8,
            Folds { n: 7.0, twist: 1.2, seed: 4.0, soft: 0.0 },
        ),
        0.4,
    );
    f.add(robed::folded(&[el, cuff], &[1.15, 1.35], &[0.2, 0.1], 8, Folds { n: 7.0, twist: -0.8, seed: 5.0, soft: 0.0 }), 0.3);
    sleeve(cfg, f, el + v(-0.7, 0.6, 0.0), cuff + v(0.1, 0.0, -0.3), 8.2, v(0.9, 1.6, 0.0), 2.1);
    f.sub(Cone(cuff - d * 0.2, cuff + d * 1.5, cfg.pick(0.6, 0.45), cfg.pick(0.66, 0.5)), 0.15);
    f.add(limb(&[el, el * 0.4 + wr * 0.6, wr], &[0.75, cfg.pick(0.58, 0.68), cfg.pick(0.44, 0.6)], 6), 0.1);
    let x = d.cross(v(0.0, -1.0, 0.2)).unit();
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            f.add(limb(&[el + x * s * 0.3, wr + x * s * 0.3], &[0.28, 0.27], 4), 0.12);
        }
    }
    let up = v(0.12, 0.05, 1.0).unit();
    let pn = v(-0.35, -1.0, 0.1).unit(); // the palm faces the viewer
    let mut s = up.cross(pn).unit(); // toward the little finger or thumb
    if s[0] < 0.0 {
        s = -s;
    }
    let pn = (pn - up * pn.dot(up)).unit();
    let hand = wr + up * 0.85;
    f.add(Ellipsoid(hand, v(0.9, 0.42, 0.95), M3([s, pn, up])), 0.15);
    let m = cfg.choose(4, 3);
    for i in 0..m {
        let q = (i as f64 / (m as f64 - 1.0) - 0.5) * 2.0;
        let o = (up + s * q * 0.55).unit();
        let ln = 1.0 - 0.12 * q * q;
        let k0 = hand + up * 0.45 + s * q * 0.6;
        let k1 = k0 + (o * 1.2 - pn * 0.2) * ln;
        let k2 = k1 + (o * 0.85 + pn * 0.55) * ln;
        let k3 = k2 + (o * 0.35 + pn * 0.65) * ln;
        finger(cfg, f, &[k0, k1, k2, k3, k3 + pn * 0.75 + o * 0.45], r);
    }
    let k0 = hand - s * 0.6 - up * 0.2;
    let k1 = k0 - s * 0.95 + up * 0.35 + pn * 0.25;
    let k2 = k1 - s * 0.45 + up * 0.7 + pn * 0.35;
    finger(cfg, f, &[k0, k1, k2, k2 + up * 0.55 + pn * 0.65], r * 1.05);
}

fn face(cfg: &Cfg, f: &mut Field) {
    let ll = *HEAD;
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.2, 0.55), v(1.6, 1.8, 1.6), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.5, -0.45), v(1.27, 1.2, 1.5), M3::ID), 0.35),
        add(ll.ell(v(0.0, -1.05, -2.0), v(0.62, 0.62, 0.5), M3::ID), 0.35),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.72, -1.5, -0.42)), ll.p(v(s * 1.2, -1.0, -0.25)), ll.p(v(s * 1.5, -0.2, 0.0))],
                &[0.4, 0.42, 0.36],
                5,
            ),
            0.2,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 1.35, -0.1, -0.9)), ll.p(v(s * 1.05, -0.6, -1.65)), ll.p(v(s * 0.4, -1.15, -2.15))],
                &[0.4, 0.42, 0.42],
                5,
            ),
            0.25,
        ));
        ops.push(sub(ll.ell(v(s * 1.2, -1.15, -1.0), v(0.3, 0.45, 0.42), M3::ID), 0.3));
        ops.push(sub(ll.ell(v(s * 0.64, -1.78, 0.2), v(0.52, 0.55, 0.36), rot(0.0, -s * 16.0, 0.0)), 0.08));
        if !cfg.fdm {
            ops.push(add(ll.sphere(v(s * 0.62, -1.32, 0.17), 0.36), 0.02));
            ops.push(sub(ll.sphere(v(s * 0.58, -1.74, 0.13), 0.14), 0.02));
            ops.push(add(ll.ell(v(s * 0.62, -1.42, 1.32), v(0.36, 0.24, 0.19), rot(18.0, s * 14.0, 0.0)), 0.06));
        }
        ops.push(add(
            limb(
                &[
                    ll.p(v(s * 0.14, -1.78, 0.36)),
                    ll.p(v(s * 0.6, -1.74, 0.62)),
                    ll.p(v(s * 1.15, -1.3, 0.92)),
                    ll.p(v(s * 1.45, -0.8, 0.85)),
                ],
                &[cfg.pick(0.27, 0.36), cfg.pick(0.3, 0.4), cfg.pick(0.28, 0.38), 0.27],
                5,
            ),
            0.12,
        ));
        ops.push(add(ll.sphere(v(s * 0.22, -1.86, -0.38), 0.24), 0.1));
    }
    ops.push(add(
        limb(&[ll.p(v(0.0, -1.62, 0.5)), ll.p(v(0.0, -1.85, 0.1)), ll.p(v(0.0, -2.05, -0.36))], &[0.24, 0.24, 0.3], 5),
        0.12,
    ));
    // the mouth, wide open with its corners drawn up
    for [x, z, a, h] in
        [[0.0, -1.25, 0.72, 0.5], [0.55, -1.08, cfg.pick(0.5, 0.36), 0.34], [-0.55, -1.08, cfg.pick(0.5, 0.36), 0.34]]
    {
        ops.push(sub(ll.ell(v(x, -1.5, z), v(a, cfg.pick(0.85, 0.6), h), rot(0.0, -22.0 * x.signum(), 0.0)), 0.04));
    }
    let m = cfg.choose(6, 4);
    let w = cfg.pick(0.155, 0.27);
    for i in 0..m {
        let b = (i as f64 - (m as f64 - 1.0) / 2.0) * cfg.pick(0.305, 0.5);
        let (y, zz) = (-1.5 + 0.45 * b * b, 0.17 * b * b);
        ops.push(add(ll.cuboid(v(b, y, -0.9 + zz), v(w, 0.28, 0.24), 0.05, M3::ID), cfg.pick(0.015, 0.1)));
        ops.push(add(ll.cuboid(v(b * 0.9, y + 0.05, -1.68 + 1.3 * zz), v(w, 0.28, 0.22), 0.05, M3::ID), cfg.pick(0.015, 0.1)));
    }
    f.apply_ops(&ops);
    for s in [-1.0, 1.0] {
        // horns with growth rings
        let pp = vec![
            ll.p(v(s * 0.75, -0.75, 1.75)),
            ll.p(v(s * 1.15, -1.0, 2.6)),
            ll.p(v(s * 1.55, -0.85, 3.4)),
            ll.p(v(s * 1.5, -0.4, 4.2)),
        ];
        let ra = [0.72, 0.62, 0.48, cfg.pick(0.3, 0.45)];
        f.add(limb(&pp, &ra, 8), 0.12);
        if !cfg.fdm {
            let qq = spline(&pp, 8);
            for j in [5, 8, 11, 14] {
                f.sub(
                    Ring(
                        qq[j],
                        (qq[j + 1] - qq[j - 1]).unit(),
                        interp(j as f64 / (qq.len() - 1) as f64, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &ra) + 0.07,
                        0.13,
                    ),
                    0.06,
                );
            }
        }
        f.add(ll.ell(v(s * 1.62, 0.05, -0.1), v(0.24, 0.5, 0.62), rot(-15.0, 0.0, 0.0)), 0.08);
    }
}

/// Hair streaming up and back like fire: locks of twisted strands that run together to a point.
fn hair(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HEAD;
    let r = cfg.pick(0.32, 0.5);
    let lock = |f: &mut Field, rng: &mut Rng, pp: &[V3], w: f64, m: usize| {
        let pp = pp.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>();
        let ax = (pp[pp.len() - 1] - pp[0]).unit();
        let u = ax.cross(v(0.3, 0.2, 1.0)).unit();
        let vv = ax.cross(u);
        let n = pp.len() - 1;
        f.add(limb(&pp, &[w * 0.8, w * 0.95, w * 0.6, r], 6), 0.12);
        let a0 = rng.uniform(0.0, 6.3);
        let end = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
        for i in 0..m {
            let mut ss = pp
                .iter()
                .zip(linspace(0.0, 1.0, pp.len()))
                .map(|(&p, tt)| {
                    let b = a0 + 2.0 * PI * i as f64 / m as f64 + 1.5 * tt;
                    p + (u * b.cos() + vv * b.sin()) * w * interp(tt, &[0.0, 0.35, 1.0], &[0.8, 1.0, 0.3])
                })
                .collect::<Vec<_>>();
            ss[n] = ss[n] + end * rng.uniform(-2.2, 0.6); // tips part at different lengths
            f.add(limb(&ss, &[r * 1.1, r * 1.15, r * 1.05, cfg.pick(0.28, 0.49)], 6), 0.05);
        }
    };
    f.add(ll.ell(v(0.0, 0.65, 0.95), v(1.75, 1.7, 1.45), M3::ID), 0.1);
    let n = cfg.choose(13, 7);
    for i in 0..n {
        // combed back from a centre parting
        let b = -1.0 + 2.0 * i as f64 / (n as f64 - 1.0);
        let x = 1.68 * (1.35 * b).sin();
        let z = 0.6 + 1.35 * (1.35 * b).cos();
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
    let m = cfg.choose(5, 3);
    f.add(ll.ell(v(0.0, 1.7, -0.3), v(1.4, 1.1, 1.6), M3::ID), 0.3);
    for (pp, w) in [
        (vec![v(0.3, 1.0, 1.9), v(0.7, 3.0, 2.9), v(1.9, 5.0, 3.0), v(2.5, 7.0, 4.2)], 0.85),
        (vec![v(-0.8, 1.0, 1.8), v(-1.5, 2.9, 2.6), v(-1.9, 4.8, 2.6), v(-3.3, 6.4, 3.8)], 0.85),
        (vec![v(1.2, 0.9, 1.3), v(2.5, 2.5, 1.7), v(3.8, 4.2, 1.2), v(5.6, 5.4, 2.0)], 0.8),
        (vec![v(-1.3, 0.8, 1.0), v(-2.6, 2.3, 1.1), v(-3.7, 3.9, 0.7), v(-5.6, 4.9, 1.4)], 0.8),
        (vec![v(0.0, 1.5, 1.2), v(-0.1, 3.6, 1.5), v(-0.6, 5.6, 1.0), v(-0.3, 8.0, 1.9)], 0.95),
        (vec![v(0.9, 1.5, 0.7), v(1.8, 3.2, 0.4), v(2.0, 5.2, -0.4), v(3.6, 7.2, -0.1)], 0.9),
        (vec![v(-0.9, 1.5, 0.5), v(-1.7, 3.1, 0.1), v(-2.2, 5.0, -0.8), v(-3.8, 6.8, -0.6)], 0.85),
        (vec![v(1.3, 0.9, 0.0), v(2.4, 2.2, -1.2), v(2.7, 3.8, -2.2), v(4.3, 5.4, -2.5)], 0.75),
        (vec![v(-1.3, 0.9, 0.0), v(-2.3, 2.1, -1.2), v(-2.6, 3.6, -2.4), v(-4.0, 5.2, -2.8)], 0.75),
        (vec![v(0.2, 1.8, 0.0), v(0.4, 3.4, -1.0), v(0.2, 4.8, -2.4), v(1.0, 6.8, -3.2)], 0.95),
        (vec![v(-0.6, 1.6, -0.6), v(-1.0, 2.6, -2.2), v(-1.0, 3.6, -3.8), v(-1.6, 5.4, -4.8)], 0.8),
        (vec![v(0.7, 1.6, -0.6), v(1.1, 2.5, -2.4), v(1.5, 3.3, -4.2), v(1.3, 5.0, -5.6)], 0.8),
    ] {
        lock(f, rng, &pp, w, m);
    }
    for s in [-1.0, 1.0] {
        // locks that frame the face and fall over the shoulders
        lock(
            f,
            rng,
            &[v(s * 1.45, -0.35, 1.1), v(s * 1.98, -0.55, -0.6), v(s * 1.75, -0.7, -2.4), v(s * 2.1, -1.5, -4.4)],
            0.42,
            cfg.choose(3, 2),
        );
        f.add(
            limb(
                &[
                    ll.p(v(s * 0.9, -1.0, 1.75)),
                    ll.p(v(s * 1.72, -1.15, 0.9)),
                    ll.p(v(s * 1.9, -1.25, -0.5)),
                    ll.p(v(s * 1.65, -1.6, -1.7)),
                ],
                &[r, r, r, cfg.pick(0.28, 0.49)],
                6,
            ),
            0.05,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1001;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 32.0), cfg.vox(0.088));
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 13.5), f.h);
    g.add(floor(cfg, r_top), 0.0);
    lamp(cfg, &mut g, seed);
    candlestick(cfg, &mut g);
    cushion(cfg, &mut g);
    for [x, y, h, q] in [
        [-8.6, -4.6, 1.7, 0.1],
        [-9.0, -1.4, 1.2, 0.0],
        [0.2, -9.6, 1.5, -0.1],
        [-0.6, -6.9, 2.2, 0.1],
        [-8.2, 2.0, 2.0, 0.15],
        [-5.9, 4.6, 1.2, 0.0],
        [-6.3, 7.8, 1.6, -0.1],
    ] {
        stub(cfg, &mut g, x, y, h, q);
    }
    skirt(cfg, &mut f);
    torso(cfg, &mut f);
    obi(cfg, &mut f);
    arms(cfg, &mut f);
    hair(cfg, &mut f, &mut rng);
    face(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.12);
    let head_top = HEAD.p(v(1.5, -0.4, 4.45))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
