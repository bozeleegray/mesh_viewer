//! Scarecrow, Medium, 25 mm base: a field guardian that has woken up and is tearing itself off its cross.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::{arange, arclen, gradient};
use crate::kits::limbs::limb;
use crate::kits::monster::num::interp3;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.15, -2.9, 20.9), r: rot(4.0, 9.0, 12.0), s: 1.0 });
static HAT: LazyLock<Local> = LazyLock::new(|| Local { c: HEAD.p(v(0.0, 0.2, 1.3)), r: HEAD.r * rot(-21.0, -5.0, 0.0), s: 1.0 });
const BAR: (V3, V3) = (v(-9.6, 4.25, 19.8), v(10.2, 3.2, 17.4));
const POST: (V3, V3) = (v(1.0, 6.0, -0.5), v(-0.2, 3.7, 22.6));
const SHO: Pair<V3> = Pair([v(-2.7, -0.9, 18.0), v(2.7, -0.3, 17.9)]);
const ELB: Pair<V3> = Pair([v(-6.5, -1.6, 17.0), v(5.2, 0.9, 17.5)]);
const WRI: Pair<V3> = Pair([v(-7.1, -3.3, 21.0), v(7.7, 1.75, 17.4)]);
const HIP: Pair<V3> = Pair([v(-1.35, 0.2, 10.8), v(1.35, 0.7, 10.8)]);
const KNE: Pair<V3> = Pair([v(-2.4, -3.8, 8.1), v(2.6, -0.6, 6.6)]);
const ANK: Pair<V3> = Pair([v(-2.7, -3.9, 2.7), v(3.0, 2.3, 3.0)]);
const BELT_Z: f64 = 11.6;
fn rx(z: f64) -> f64 {
    interp(z, &[3.0, 5.0, 8.0, 10.4, 11.6, 13.2, 15.5, 17.3, 18.5, 19.4], &[5.0, 4.4, 3.5, 2.75, 2.4, 2.55, 3.0, 3.1, 2.5, 1.3])
}
fn ry(z: f64) -> f64 {
    interp(z, &[3.0, 5.0, 8.0, 10.4, 11.6, 13.2, 15.5, 17.3, 18.5, 19.4], &[4.0, 3.5, 2.8, 2.15, 1.8, 1.9, 2.1, 2.0, 1.75, 1.2])
}
fn cy(z: f64) -> f64 {
    interp(z, &[3.0, 5.0, 8.0, 11.6, 15.0, 17.3, 19.4], &[1.7, 1.35, 0.85, 0.35, -0.25, -0.85, -1.9])
}
const PUMP: V3 = v(6.2, -6.2, 1.55);
/// Columns (x, y, z): z along d, y as near to u as it can be.
fn frame_part(d: V3, u: V3) -> M3 {
    let d = d.unit();
    let mut u = u;
    if u.unit().dot(d).abs() > 0.97 {
        u = v(0.3, 1.0, 0.1);
    }
    let y = (u - d * u.dot(d)).unit();
    M3([y.cross(d), y, d])
}

/// Points pulled in to radius r round the base axis, so that nothing is cut off at the rim.
fn inside(pp: &[V3], r: f64) -> Vec<V3> {
    pp.iter()
        .map(|p| {
            let s = (r / p[0].hypot(p[1]).max(1e-6)).min(1.0);
            v(p[0] * s, p[1] * s, p[2])
        })
        .collect()
}

/// Flat strip through the points P: half-widths W, half-thickness t, its face turned to `up`.
fn ribbon(f: &mut Field, pp: &[V3], ww: &[f64], t: f64, up: V3, n: usize) {
    let cc = inside(&spline(pp, n), 10.9);
    let knots = linspace(0.0, 1.0, ww.len()).collect::<Vec<_>>();
    let w = linspace(0.0, 1.0, cc.len()).map(|t| interp(t, &knots, ww)).collect::<Vec<_>>();
    for i in 0..cc.len() - 1 {
        let d = cc[i + 1] - cc[i];
        let ll = d.len();
        f.add(
            Ellipsoid((cc[i] + cc[i + 1]) / 2.0, v(((w[i] + w[i + 1]) / 2.0).max(t), t, ll * 0.5 + 0.3), frame_part(d, up)),
            0.12,
        );
    }
}

/// Two-strand rope of outer radius about r along the polyline C.
fn rope(cfg: &Cfg, f: &mut Field, cc: &[V3], r: f64, pitch: f64) {
    let ll = arclen(cc);
    if cfg.fdm {
        for (a, b) in cc.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(a, b, r.max(0.57), r.max(0.57)), 0.03);
        }
        return;
    }
    let n = ((ll[ll.len() - 1] / 0.2) as usize).max(6);
    let s = linspace(0.0, ll[ll.len() - 1], n).collect::<Vec<_>>();
    let pp = s.iter().map(|&s| interp3(s, &ll, cc)).collect::<Vec<_>>();
    let tt = gradient(&pp);
    let mut y = frame_part(tt[0], v(0.0, 0.0, 1.0)).0[1];
    let mut ss = [Vec::new(), Vec::new()];
    for i in 0..n {
        let t = tt[i].unit();
        y = (y - t * y.dot(t)).unit();
        let x = y.cross(t);
        let a = 2.0 * PI * s[i] / pitch;
        for (j, q) in ss.iter_mut().enumerate() {
            let a = a + j as f64 * PI;
            q.push(pp[i] + (x * a.cos() + y * a.sin()) * r * 0.45);
        }
    }
    for qq in ss.iter() {
        for (a, b) in qq.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(a, b, r * 0.62, r * 0.62), 0.02);
        }
    }
}

/// Burst of straw out of c along d: bent stalks that share their roots.
fn tuft(cfg: &Cfg, f: &mut Field, c: V3, d: V3, n: usize, ll: f64, spread: f64, rng: &mut Rng, r0: f64, droop: f64) {
    let r = cfg.pick(0.35, 0.58);
    let n = cfg.choose(n, (n / 3).max(3));
    let rr = frame_part(d, v(0.0, 0.0, 1.0));
    for i in 0..n {
        let a = i as f64 * 2.399 + rng.uniform(-0.3, 0.3);
        let q = ((i as f64 + 0.4) / n as f64).sqrt();
        let o = rr.0[0] * a.cos() + rr.0[1] * a.sin();
        let e = (rr.0[2] + o * spread * q).unit();
        let ln = ll * rng.uniform(0.7, 1.15);
        let p = c + o * r0 * q;
        f.add(
            limb(
                &inside(
                    &[
                        p - rr.0[2] * 0.7,
                        p + e * ln * 0.5,
                        p + e * ln + v(0.0, 0.0, -droop * ln * q) + rng.normal3(0.0, 1.0) * 0.12,
                    ],
                    11.1,
                ),
                &[r, r, r * 0.97],
                4,
            ),
            0.03,
        );
    }
}

/// Cloth patch sewn on the surface at p (normal n): a raised square with a frayed edge and stitches over it.
fn patch(cfg: &Cfg, f: &mut Field, p: V3, n: V3, w: f64, hh: f64, ang: f64, up: V3) {
    let rr = frame_part(n, up) * rot(0.0, 0.0, ang);
    let ext = w.max(hh) + 0.5;
    let e = V3::splat(ext * 1.2);
    let raise = cfg.pick(0.17, 0.24);
    f.map_box(p - e, p + e, |at, d| {
        let q = rr.inv(at - p);
        let e = (q[0].abs() - w - 0.05 * (9.0 * q[1]).sin()).max(q[1].abs() - hh - 0.05 * (8.0 * q[0]).sin());
        let m = (-e / 0.12 + 0.5).clamp(0.0, 1.0) * ((0.95 - q[2].abs()) / 0.3).clamp(0.0, 1.0);
        d - raise * m
    });
    if cfg.fdm {
        return;
    }
    for (sx, sy, ln) in [(1.0, 0.0, hh), (-1.0, 0.0, hh), (0.0, 1.0, w), (0.0, -1.0, w)] {
        for t in arange(-ln + 0.3, ln - 0.1, 0.72).collect::<Vec<_>>() {
            let c = v(sx * w, sy * hh, 0.0) + v(sy, sx, 0.0) * t;
            let o = v(sx, sy, 0.0) * 0.27;
            let on = |u: V3| f.surface_point(p + rr * (u - v(0.0, 0.0, 0.9)), rr.0[2], 1.8);
            if let (Some(a), Some(b)) = (on(c - o), on(c + o)) {
                f.add(Cone(a, b, 0.15, 0.15), 0.03);
            }
        }
    }
}

fn cross(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let pole = |f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, seed: u64| {
        let d = b - a;
        let ll = d.len();
        let rrr = frame_part(d, v(0.0, -1.0, 0.0));
        let n1 = Noise2::new(0.55, seed);
        let seed = seed as f64;
        let fn_ = move |at: V3| {
            let p = rrr.inv(at - a);
            let th = p[0].atan2(p[1]);
            let rr = ra + (rb - ra) * p[2] / ll;
            let g = cfg.pick(0.06, 0.02) * n1.at(th * 1.6, p[2] * 0.16) + 0.06 * (p[2] * 0.7 + seed).sin();
            let end = 0.1 * (3.0 * th + seed).sin(); // sawn, splintered ends
            smax((p[0].powi(2) + p[1].powi(2)).sqrt() - rr - g, (p[2] - ll - end).max(-p[2] + end), 0.08) * 0.85
        };
        let e = ra.max(rb) + 0.4;
        f.add(Func(fn_, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e)), 0.06);
    };
    pole(f, POST.0, POST.1, 0.95, 0.78, 3);
    pole(f, BAR.0, BAR.1, 0.72, 0.66, 5);
    // crossed lashing where they meet
    let c = v(0.05, 3.72, 18.6);
    for s in [-1.0, 1.0] {
        for o in cfg.choose(&[-0.35, 0.35][..], &[0.0]).iter().copied() {
            let pp = linspace(0.0, 2.0 * PI, 25)
                .map(|t| c + v(s * 1.15 * t.cos() + o * 0.6, -1.0 * t.sin(), 1.15 * t.cos() - s * o * 0.6))
                .collect::<Vec<_>>();
            rope(&cfg, f, &pp, 0.42, 1.3);
        }
    }
}

/// Rope that still ties the left arm to the bar, and the snapped one on the other side.
fn lashings(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let bar = |x: f64| BAR.0 + (BAR.1 - BAR.0) * (x - BAR.0[0]) / (BAR.1[0] - BAR.0[0]);
    for x in cfg.choose(&[5.0, 5.65, 6.3][..], &[5.0, 6.3]).iter().copied() {
        let b = bar(x);
        let u = (x - ELB.0[1][0]) / (WRI.0[1][0] - ELB.0[1][0]);
        let a = ELB.0[1] + (WRI.0[1] - ELB.0[1]) * u;
        let (m, half) = ((a + b) / 2.0, (b - a) / 2.0);
        let d = half.unit();
        let z = (BAR.1 - BAR.0).cross(d).unit();
        let (r1, r2) = (half.len() + 1.0, 1.28);
        let pp = linspace(0.0, 2.0 * PI, 29)
            .map(|t| m + d * r1 * t.cos() + z * r2 * t.sin() + v(0.25 * (t + x).sin(), 0.0, 0.0))
            .collect::<Vec<_>>();
        rope(cfg, f, &pp, 0.36, 1.3);
    }
    for x in cfg.choose(&[-4.9, -4.2][..], &[-4.6]).iter().copied() {
        let b = bar(x);
        rope(
            cfg,
            f,
            &linspace(0.0, 2.0 * PI, 21).map(|t| b + v(0.12 * t, 0.85 * t.cos(), 0.85 * t.sin())).collect::<Vec<_>>(),
            0.42,
            1.3,
        );
    }
    let b = bar(-4.5);
    let ee = vec![b + v(0.0, -0.85, 0.0), b + v(0.1, -1.1, -1.3), b + v(-0.3, -0.9, -2.7), b + v(0.15, -1.15, -3.9)];
    rope(cfg, f, &spline(&ee, 8), 0.43, 1.3);
    tuft(cfg, f, ee[3], v(0.1, -0.1, -1.0), 5, 0.8, 0.7, rng, 0.15, 0.0);
}

fn coat(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let n1 = Noise2::new(0.9, 11);
    let shape = move |p: V3| {
        let y = p[1] - cy(p[2]);
        let a = p[0].atan2(-y); // 0 = front, positive to its left
        let (wx, wy) = (rx(p[2]), ry(p[2]));
        let rr = 1.0 / ((a.sin() / wx).powi(2) + (a.cos() / wy).powi(2)).sqrt();
        (p[0].hypot(y), a, rr)
    };
    let shirt = move |p: V3| {
        let (r, a, rr) = shape(p);
        let weave = cfg.choose(0.05 * (a * 26.0).sin() * (p[2] * 11.0).sin(), 0.0);
        let fold = 0.1 * (5.0 * a + 1.3 * p[2]).sin();
        (r - (rr - 0.45 + fold + weave)).max(p[2] - 19.4).max(9.7 - p[2]) * 0.75
    };
    let skirts = move |p: V3| {
        let (r, a, rr) = shape(p);
        let g = ((BELT_Z - p[2]) / 7.0).clamp(0.0, 1.0); // 0 at the belt, 1 at the hem
        let w = a + 0.12 * (2.0 * a + 0.6).sin() + 0.12 * (0.6 * p[2]).sin();
        let fold = (0.1 + cfg.pick(0.5, 0.4) * g)
            * ((6.0 * w + 0.5).sin() + 0.2 * (11.0 * w + 1.0).sin())
            * (if p[2] < BELT_Z { 1.0 } else { 0.0 });
        let up = ((p[2] - BELT_Z) / 1.5).clamp(0.0, 1.0);
        let fold = fold + up * 0.13 * (4.0 * a - 1.5 * p[2] + 1.0).sin() + 0.05 * n1.at(a * 2.5, p[2]);
        let cinch = -0.3 * (-((p[2] - BELT_Z) / 0.55).powi(2)).exp();
        let out = r - (rr + fold + cinch);
        let t = cfg.pick(1.35, 2.0);
        let cav = (r - (rr + 0.6 * fold) + t).max(p[2] - 9.6); // hollow under the skirts
        // ragged hem: long and short tatters
        let k = a * cfg.pick(10.0, 8.0) / (2.0 * PI);
        let tooth = (modulo(k, 1.0) - 0.5).abs() * 2.0;
        let hem = 4.6 + 1.0 * (2.3 * a + 0.7).sin() + 0.6 * (5.0 * a).sin() + cfg.pick(1.5, 0.7) * tooth;
        // front opening: a V over the chest, closed at the belt, wide open at the hem
        let op = if p[2] > BELT_Z { 0.1 + 0.62 * ((p[2] - BELT_Z) / 6.0).clamp(0.0, 1.0) } else { 0.1 + 1.15 * g.powf(0.75) };
        let edge = (op - (a + 0.06).abs()) * r;
        smax(smax(smax(out, -cav, 0.1), (hem - p[2]) * 0.6, 0.12), edge.max(p[2] - 19.2), 0.12) * 0.6
    };
    let (lo, hi) = (v(-6.4, -5.4, 2.6), v(6.4, 6.6, 19.8));
    f.add(Func(shirt, lo, hi), 0.1);
    f.add(Func(skirts, lo, hi), 0.03);
    let at = |a: f64, z: f64, o: f64| {
        let (wx, wy) = (rx(z), ry(z));
        let rr = 1.0 / ((a.sin() / wx).powi(2) + (a.cos() / wy).powi(2)).sqrt() + o;
        v(rr * a.sin(), cy(z) - rr * a.cos(), z)
    };
    for s in [-1.0, 1.0] {
        // lapels, turned back
        let pp = vec![
            at(s * 0.2 - 0.06, 12.6, 0.12),
            at(s * 0.42 - 0.06, 14.4, 0.2),
            at(s * 0.68 - 0.06, 16.2, 0.25),
            at(s * 0.95, 17.5, 0.2),
            at(s * 1.5, 18.5, 0.25),
            at(s * 2.4, 18.9, 0.3),
        ];
        ribbon(f, &pp, &[0.35, 0.62, 0.95, 0.85, 0.7, 0.7], cfg.pick(0.36, 0.57), v(0.0, -1.0, 0.35), 6);
        for z in cfg.choose(&[13.0][..], &[]).iter().copied() {
            f.add(Sphere(at(0.32, z, 0.15), 0.36), 0.03);
        }
    }
    // rope belt, knot and ends
    rope(&cfg, f, &linspace(0.0, 2.0 * PI, 49).map(|t| at(t, BELT_Z + 0.2 * t.cos(), 0.12)).collect::<Vec<_>>(), 0.42, 1.3);
    let k = at(-0.25, BELT_Z, 0.35);
    f.add(Sphere(k, 0.72), 0.08);
    for (s, ll) in [(-1.0, 3.4), (1.0, 2.6)] {
        let cc = spline(&[k, k + v(s * 0.45, -0.5, -0.8), k + v(s * 0.5, -0.45, -ll * 0.6), k + v(s * 0.75, -0.25, -ll)], 7);
        rope(&cfg, f, &cc, 0.42, 1.3);
        f.add(Sphere(cc[cc.len() - 1], cfg.pick(0.45, 0.6)), 0.05);
    }
}

fn arms(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for s in [-1.0, 1.0] {
        let (sh, el, wr) = (SHO[s], ELB[s], WRI[s]);
        let d = (wr - el).unit();
        f.add(Sphere(sh, 1.45), 0.6);
        f.add(
            limb(
                &[sh, (sh + el) / 2.0 + v(0.0, 0.0, -0.25), el, (el + wr) / 2.0 + v(0.0, 0.0, -0.1 * s), wr],
                &[1.4, 1.2, 1.15, 1.2, 1.4],
                7,
            ),
            0.35,
        );
        // wrinkles bunched at the elbow and the shoulder
        for (c, t, r) in [
            (el - (el - sh).unit() * 0.75, el - sh, 1.1),
            (el - (el - sh).unit() * 0.1, wr - sh, 1.1),
            (el + d * 0.7, d, 1.12),
            (sh + (el - sh).unit() * 1.3, el - sh, 1.18),
        ] {
            f.add(Ring(c, (t.unit() + rng.normal3(0.0, 1.0) * 0.22).unit(), r, 0.2), 0.25);
        }
        // ragged cuff: tatters round a hollow filled with straw
        let rr = frame_part(d, v(0.0, 0.0, 1.0));
        let n = cfg.choose(8, 6);
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            let o = rr.0[0] * a.cos() + rr.0[1] * a.sin();
            let ll = (if i % 2 == 1 { 1.3 } else { 0.75 }) * rng.uniform(0.85, 1.2);
            f.add(Cone(wr + o * 1.05 - d * 0.3, wr + o * 1.35 + d * ll, 0.42, cfg.pick(0.36, 0.57)), 0.15);
        }
        f.sub(Ellipsoid(wr + d * 1.3, v(0.95, 0.95, 1.0), rr), 0.1);
        f.add(Cone(wr - d * 0.4, wr + d * 0.8, 0.75, 0.6), 0.05);
        tuft(cfg, f, wr + d * 0.7, d, 16, 2.3, 1.15, rng, 0.6, 0.25);
    }
}

/// Sickle blade from o: sets off along d and hooks over to `bend`; back thick, inner edge thinner.
fn blade(cfg: &Cfg, f: &mut Field, o: V3, d: V3, bend: V3, ll: f64, w: f64) {
    let d = d.unit();
    let bend = (bend - d * bend.dot(d)).unit();
    let nn = d.cross(bend);
    let t = cfg.pick(0.36, 0.57);
    let sweep = 1.95;
    let rm = ll / sweep;
    let n = 26;
    let (mut pp, mut ww) = (Vec::new(), Vec::new());
    for i in 0..n {
        let u = i as f64 / (n as f64 - 1.0);
        let a = sweep * u;
        pp.push(o + d * rm * a.sin() + bend * rm * (1.0 - a.cos()));
        ww.push((if u < 0.3 { w * (0.45 + 1.83 * u) } else { w * (1.0 - ((u - 0.3) / 0.7).powf(1.6)) }).max(t));
    }
    for i in 0..n - 1 {
        let tt = (pp[i + 1] - pp[i]).unit();
        let r = M3([nn.cross(tt), nn, tt]);
        f.add(
            Ellipsoid(
                (pp[i] + pp[i + 1]) / 2.0,
                v((ww[i] + ww[i + 1]) / 2.0, t * 1.04, (pp[i + 1] - pp[i]).len() * 0.5 + 0.32),
                r,
            ),
            0.05,
        );
        f.add(Cone(pp[i], pp[i + 1], t, t), 0.05);
    }
    f.add(Cone(o - d * 1.5, o + d * 0.4, cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.05); // tang
}

fn claws(cfg: &Cfg, f: &mut Field) {
    // raised hand: three hooked blades, broad side to the front
    let wr = WRI.0[0];
    let d = (wr - ELB.0[0]).unit();
    let out = (v(0.8, -0.72, 0.0) - d * v(0.8, -0.72, 0.0).dot(d)).unit();
    let side = d.cross(out);
    for (j, ll) in [-1.0, 0.0, 1.0].into_iter().zip([5.6, 6.3, 5.6].into_iter()) {
        let o = wr + d * 1.3 + side * j * 0.55 + v(0.65 * j + 0.35, 0.0, 0.0);
        blade(cfg, f, o, v(-0.42, 0.05, 1.0) + side * j * 0.3 + v(0.3 * j + 0.1, 0.0, 0.0), out, ll, 1.0);
    }
    // tied hand: blades hanging, clawing at the air
    let wr = WRI.0[1];
    let d = (wr - ELB.0[1]).unit();
    for (j, ll) in [(-1.0, 3.9), (0.0, 4.4), (1.0, 3.7)] {
        let o = wr + d * 0.7 + v(0.15 * j, j * 0.8 - 0.2, -0.3);
        blade(cfg, f, o, d * 0.5 + v(0.0, j * 0.35 - 0.15, -0.75), v(-0.8, -0.1, -0.5), ll, 0.85);
    }
}

fn legs(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for s in [-1.0, 1.0] {
        let (hp, kn, an) = (HIP[s], KNE[s], ANK[s]);
        f.add(
            limb(
                &[
                    hp,
                    (hp + kn) / 2.0 + v(s * 0.1, 0.0, -0.1),
                    kn,
                    (kn + an) / 2.0 + v(0.0, 0.15 * s, 0.0),
                    an + v(0.0, 0.0, 0.5),
                ],
                &[1.5, 1.42, 1.3, 1.35, 1.2],
                7,
            ),
            0.3,
        );
        for (c, t, r) in [
            (kn - (kn - hp).unit() * 0.8, kn - hp, 1.28),
            (kn + (an - kn).unit() * 0.8, an - kn, 1.25),
            (an - (an - kn).unit() * 0.75, an - kn, 1.22),
            (an - (an - kn).unit() * 1.5, an - kn, 1.26),
        ] {
            f.add(Ring(c, (t.unit() + rng.normal3(0.0, 1.0) * 0.2).unit(), r, 0.22), 0.28);
        }
        let t = (an - kn).unit();
        for o in cfg.choose(&[0.0, 0.5][..], &[0.2]).iter().copied() {
            // twine
            let rr = frame_part(t, v(0.0, 0.0, 1.0));
            rope(
                cfg,
                f,
                &linspace(0.0, 2.0 * PI, 21)
                    .map(|q| an + t * o + (rr.0[0] * q.cos() + rr.0[1] * q.sin()) * 1.12)
                    .collect::<Vec<_>>(),
                0.3,
                1.3,
            );
        }
    }
    // right: a worn-out boot, its sole gaping, straw for toes
    let an = ANK.0[0];
    let bb = Local { c: v(an[0], an[1], 0.35), r: rot(0.0, 0.0, -12.0), s: 1.0 };
    f.add(bb.cone(v(0.0, 0.1, 2.6), v(0.0, 0.2, 0.9), 1.05, 0.98), 0.12);
    f.add(bb.ell(v(0.0, -1.0, 0.95), v(1.0, 1.7, 0.78), M3::ID), 0.35);
    f.add(bb.cuboid(v(0.0, -0.75, 0.15), v(1.02, 2.0, 0.27), 0.25, M3::ID), 0.03);
    f.add(bb.cuboid(v(0.0, 0.75, -0.05), v(0.95, 0.55, 0.42), 0.15, M3::ID), 0.03);
    f.sub(bb.ell(v(0.0, -2.75, 0.62), v(1.2, 0.85, 0.24), M3::ID), 0.05);
    tuft(cfg, f, bb.p(v(0.0, -2.2, 0.62)), bb.r * v(0.0, -1.0, 0.08), 7, 1.1, 0.8, rng, 0.45, 0.0);
    if !cfg.fdm {
        for i in 0..3 {
            // laces
            f.add(
                bb.cone(
                    v(-0.4, -0.95 - 0.45 * i as f64, 1.85 - 0.17 * i as f64),
                    v(0.4, -1.1 - 0.45 * i as f64, 1.83 - 0.17 * i as f64),
                    0.2,
                    0.2,
                ),
                0.03,
            );
        }
    }
    // left: no foot, only the bound end of a sheaf
    let an = ANK.0[1];
    let d = v(0.12, 0.35, -1.0).unit();
    f.add(Cone(an, an + d * 1.6, 0.95, 0.8), 0.1);
    f.add(Cone(an + d * 1.2, an + d * 3.0, 0.8, 1.2), 0.1);
    tuft(cfg, f, an + d * 0.9, d, 26, 2.8, 0.75, rng, 0.9, 0.0);
    tuft(cfg, f, an, -d, 9, 1.0, 1.8, rng, 1.0, 0.0);
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let cfg = *cfg;
    let hh = &HEAD;
    f.add(Cone(v(0.0, -1.0, 17.8), hh.p(v(0.0, 0.4, -1.8)), 1.2, 0.95), 0.3);
    let sack = move |at: V3| {
        let p = hh.r.inv(at - hh.c);
        let a = p[0].atan2(-p[1]);
        let z = p[2];
        let rr =
            interp(z, &[-3.3, -2.7, -2.2, -1.7, -1.0, 0.0, 1.0, 1.8, 2.4], &[1.75, 1.35, 1.0, 1.35, 1.85, 2.15, 2.1, 1.75, 1.0]);
        let g = ((-0.7 - z) / 1.3).clamp(0.0, 1.0);
        let fold = cfg.pick(0.13, 0.08) * g * (a * 9.0 + 0.5 * (3.0 * a).sin()).cos();
        let lump = 0.1 * (2.0 * a + 1.5).sin() * z.cos() + 0.09 * (3.1 * z + 2.0 * a).sin();
        let weave = cfg.choose(0.05 * (a * 2.1 * 5.6).sin() * (z * 11.5).sin() * (1.0 - g), 0.0);
        smax(p[0].hypot(p[1] * 1.04) - rr - fold - lump - weave, (z + 0.15).abs() - 2.5, 0.35) * 0.65
    };
    f.add(Func(sack, hh.c - V3::splat(3.9), hh.c + V3::splat(3.9)), 0.08);
    rope(
        &cfg,
        f,
        &linspace(0.0, 2.0 * PI, 29).map(|t| hh.p(v(1.13 * t.sin(), -1.13 * t.cos(), -2.2 + 0.1 * t.sin()))).collect::<Vec<_>>(),
        cfg.pick(0.45, 0.58),
        1.3,
    );
    let k = hh.p(v(0.75, -1.05, -2.2));
    f.add(Sphere(k, 0.52), 0.06);
    let on = |f: &Field, x: f64, z: f64, o: f64| {
        // a point of the face
        let s = f.surface_point(hh.p(v(x, 0.0, z)), hh.r * v(0.0, -1.0, 0.0), 3.2);
        s.unwrap_or(hh.p(v(x, -2.0, z))) + hh.r * v(0.0, -o, 0.0)
    };
    // scowling folds over the eyes, a pinched fold for a nose
    for s in [-1.0, 1.0] {
        let pp =
            vec![on(f, s * 0.12, -0.02, 0.0), on(f, s * 0.5, 0.42, 0.0), on(f, s * 1.05, 0.95, 0.0), on(f, s * 1.6, 1.15, 0.0)];
        f.add(limb(&pp, &[0.3, 0.42, 0.42, 0.3], 6), 0.2);
        let pp = vec![on(f, s * 0.65, -0.55, 0.0), on(f, s * 1.2, -0.35, 0.0), on(f, s * 1.65, 0.0, 0.0)];
        f.add(limb(&pp, &[0.2, 0.3, 0.2], 5), 0.25);
    }
    f.add(limb(&[on(f, 0.0, 0.35, 0.0), on(f, 0.02, -0.25, 0.12), on(f, 0.0, -0.65, 0.05)], &[0.3, 0.36, 0.25], 5), 0.2);
    for s in [-1.0, 1.0] {
        let q = on(f, s * 0.92, 0.2, 0.0);
        let rr = rot(0.0, -s * 27.0, s * 20.0);
        f.sub(Ellipsoid(q + hh.r * v(0.0, 0.1, 0.0), v(cfg.pick(0.66, 0.6), 0.8, cfg.pick(0.36, 0.38)), hh.r * rr), 0.06);
    }
    // mouth: jagged gash, corners up, sewn with coarse stitches
    let xx = linspace(-1.5, 1.5, cfg.choose(9, 7)).collect::<Vec<_>>();
    let zz = xx
        .iter()
        .copied()
        .enumerate()
        .map(|(i, x)| -1.25 + 0.27 * x * x + (if i % 2 == 1 { 0.17 } else { -0.17 }))
        .collect::<Vec<_>>();
    let mm = xx.iter().copied().zip(zz.iter().copied()).map(|(x, z)| on(f, x, z, 0.0)).collect::<Vec<_>>();
    for (i, (a, b)) in mm.windows(2).map(|w| (w[0], w[1])).enumerate() {
        let r = if 0 < i && i < mm.len() - 2 { cfg.pick(0.27, 0.32) } else { cfg.pick(0.2, 0.27) };
        f.sub(Cone(a, b, r, r), 0.04);
    }
    for i in (1..mm.len() - 1).step_by(cfg.choose(1, 2)) {
        let (x, z) = (xx[i], -1.25 + 0.27 * xx[i].powi(2));
        let o = v(rng.uniform(-0.08, 0.08), 0.0, cfg.pick(0.52, 0.6));
        let (a, b) = (hh.p(v(x, 0.0, z)) - hh.r * o, hh.p(v(x, 0.0, z)) + hh.r * o);
        let y = (-hh.r.inv(mm[i] - hh.c)[1]).max(0.3) + 0.06;
        let pp = vec![
            a - hh.r * v(0.0, y - 0.18, 0.0),
            (a + b) / 2.0 - hh.r * v(0.0, y + 0.05, 0.0),
            b - hh.r * v(0.0, y - 0.14, 0.0),
        ];
        f.add(limb(&pp, &vec![cfg.pick(0.2, 0.44); 3], 4), 0.03);
    }
}

fn hat(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let cfg = *cfg;
    let tt = &HAT;
    let n1 = Noise2::new(1.4, 21);
    let nt = cfg.pick(0.42, 0.7);
    let fn_ = move |at: V3| {
        let p = tt.r.inv(at - tt.c);
        let r = (p[0].powi(2) + p[1].powi(2)).sqrt();
        let a = p[0].atan2(-p[1]);
        let q = ((r - 1.9) / 2.8).clamp(0.0, 1.3);
        let sag = q.powf(1.5)
            * (-0.95 * a.sin().powi(2) - (if a.cos() < 0.0 { 0.55 } else { 0.0 }) * a.cos().powi(2)
                + 0.28 * (3.0 * a + 0.8).sin())
            + 0.05 * n1.at(p[0], p[1]);
        let k = a * 17.0 / (2.0 * PI);
        let mut edge = 4.65 - 0.3 * (modulo(k, 1.0) - 0.5).abs() - 0.25 * (4.0 * a + 1.0).sin();
        for (ac, dp, wd) in [(0.95, 1.7, 0.17), (-2.2, 1.3, 0.2)] {
            // tears in the brim
            let da = (modulo(a - ac + PI, 2.0 * PI) - PI).abs();
            edge = edge - cfg.pick(1.0, 0.7) * dp * (1.0 - da / wd).clamp(0.0, 1.0);
        }
        smax((p[2] - sag).abs() - nt, r - edge, 0.15) * 0.7
    };
    f.add(Func(fn_, tt.c - V3::splat(5.3), tt.c + V3::splat(5.3)), 0.06);
    f.add(tt.cone(v(0.0, 0.0, 0.1), v(0.0, 0.1, 1.5), 2.05, 1.75), 0.2);
    f.add(
        limb(
            &[v(0.0, 0.1, 1.3), v(0.05, 0.3, 2.6), v(0.35, 0.9, 3.8), v(1.0, 1.9, 4.3), v(1.6, 2.9, 3.9)]
                .into_iter()
                .map(|p| tt.p(p))
                .collect::<Vec<_>>(),
            &[1.75, 1.45, 1.05, 0.75, 0.45],
            7,
        ),
        0.3,
    );
    for (z, y, r, tx) in [(1.9, 0.15, 1.62, 12.0), (2.75, 0.4, 1.36, -14.0), (3.55, 0.85, 1.08, -30.0)] {
        // creases of the slouch
        f.add(Ring(tt.p(v(0.1 * z - 0.1, y, z)), (tt.r * rot(tx, 8.0, 0.0) * v(0.0, 0.0, 1.0)).unit(), r, 0.2), 0.25);
    }
    rope(
        &cfg,
        f,
        &linspace(0.0, 2.0 * PI, 41).map(|t| tt.p(v(2.03 * t.sin(), -2.03 * t.cos(), 0.62))).collect::<Vec<_>>(),
        cfg.pick(0.38, 0.5),
        1.3,
    );
    let p = f.surface_point(tt.p(v(0.0, 0.2, 1.75)), tt.r * v(0.75, -1.0, 0.15), 3.0).expect("the hat's crown");
    patch(&cfg, f, p, tt.r * v(0.75, -1.0, 0.3).unit(), 0.72, 0.62, 12.0, v(0.0, 0.0, 1.0));
    // crow feather and straw in the band
    ribbon(
        f,
        &[v(-1.85, -0.5, 0.5), v(-2.3, 0.0, 1.8), v(-2.7, 0.8, 3.0), v(-2.8, 1.7, 3.9)]
            .into_iter()
            .map(|p| tt.p(p))
            .collect::<Vec<_>>(),
        &[0.3, 0.6, 0.62, 0.25],
        cfg.pick(0.36, 0.57),
        tt.r * v(-1.0, -0.5, 0.2),
        6,
    );
    for a in [-2.6_f64, -1.9, 1.9, 2.6] {
        // straw hair under the brim at the back and sides
        tuft(
            &cfg,
            f,
            HEAD.p(v(1.75 * a.sin(), -1.75 * a.cos(), 0.7)),
            HEAD.r * v(a.sin(), -a.cos(), -0.9),
            6,
            2.2,
            0.8,
            rng,
            0.5,
            0.5,
        );
    }
}

fn crow(cfg: &Cfg, f: &mut Field) {
    let x = 8.3;
    let b = BAR.0 + (BAR.1 - BAR.0) * (x - BAR.0[0]) / (BAR.1[0] - BAR.0[0]);
    let cc = Local { c: b + v(0.0, 0.0, 1.75), r: rot(0.0, 0.0, 38.0), s: 1.0 };
    f.add(cc.ell(v(0.0, 0.1, 0.35), v(0.95, 1.65, 1.0), rot(-32.0, 0.0, 0.0)), 0.1);
    f.add(cc.cone(v(0.0, -0.75, 1.0), v(0.0, -1.5, 1.95), 0.75, 0.62), 0.3);
    f.add(cc.sphere(v(0.0, -1.6, 2.05), 0.68), 0.15);
    f.add(cc.cone(v(0.0, -2.0, 2.2), v(0.0, -3.3, 2.6), 0.42, cfg.pick(0.35, 0.57)), 0.06); // open beak
    f.add(cc.cone(v(0.0, -1.95, 1.8), v(0.0, -2.95, 1.4), 0.36, cfg.pick(0.35, 0.57)), 0.06);
    for s in [-1.0, 1.0] {
        if !cfg.fdm {
            f.sub(cc.sphere(v(s * 0.62, -1.85, 2.25), 0.17), 0.03);
        }
        f.add(cc.cone(v(s * 0.42, 0.05, -0.3), v(s * 0.45, -0.1, -1.2), cfg.pick(0.36, 0.57), cfg.pick(0.36, 0.57)), 0.1);
        for t in [-0.3, 0.3] {
            f.add(
                cc.cone(v(s * 0.45, -0.1, -1.05), v(s * 0.45 + t, -0.75, -1.15), cfg.pick(0.35, 0.57), cfg.pick(0.35, 0.57)),
                0.05,
            );
        }
        // raised wing: overlapping flight feathers fanned from the wrist
        let (sh, wr) = (v(s * 0.75, -0.3, 0.9), v(s * 2.0, -0.2, 2.5));
        f.add(cc.cone(sh, wr, 0.55, 0.42), 0.2);
        let n = cfg.choose(6, 5);
        for i in 0..n {
            let u = i as f64 / (n as f64 - 1.0);
            let o = sh + (wr - sh) * (1.0 - 0.75 * u);
            let d = v(s * (0.55 - 0.15 * u), 0.15 + 1.1 * u, 1.0 - 0.95 * u).unit();
            let ll = 3.0 - 0.9 * u;
            ribbon(
                f,
                &[cc.p(o), cc.p(o + d * ll * 0.55), cc.p(o + d * ll + v(0.0, 0.25, 0.0))],
                &[0.45, 0.55, 0.32],
                cfg.pick(0.36, 0.57),
                cc.r * v(s * 0.75, -0.75, -0.3),
                4,
            );
        }
    }
    for t in [-0.5_f64, 0.0, 0.5] {
        // tail
        ribbon(
            f,
            &[cc.p(v(t * 0.5, 1.1, -0.1)), cc.p(v(t, 2.3, -0.55)), cc.p(v(t * 1.5, 3.3, -0.8 - t.abs() * 0.1))],
            &[0.4, 0.5, 0.42],
            cfg.pick(0.36, 0.57),
            cc.r * v(0.0, 0.2, 1.0),
            4,
        );
    }
}

fn ground(seed: u64, rt: f64) -> impl Prim {
    let (n1, n2, n3) = (Noise2::new(3.0, seed), Noise2::new(0.95, seed + 1), Noise2::new(0.42, seed + 2));
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = (x * x + y * y).sqrt();
        let u = x * 0.45_f64.cos() - y * 0.45_f64.sin() + 0.35 * n1.at(x, y);
        let row = 0.5 + 0.5 * (2.0 * PI * (u - 0.3) / 3.7).cos();
        let t = 0.08 + 0.75 * row.powf(0.8) + (0.13 + 0.12 * row) * n2.at(x, y) + 0.06 * n3.at(x, y);
        let q = ((x - 1.0).powi(2) + (y - 6.0).powi(2)).sqrt();
        let t = t + 0.7 * (-(q / 1.9).powi(2)).exp(); // soil heaved up round the post
        let flat = (-(((x - ANK.0[0][0]) / 1.8).powi(2) + ((y - ANK.0[0][1] + 0.8) / 2.6).powi(2)).powi(2)).exp();
        let t = t * (1.0 - flat) + 0.4 * flat;
        let t = t.max(0.06) * ((rt - r) / 1.1).clamp(0.0, 1.0).powf(0.5);
        (p[2] - t).max(-0.6 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - rt) * 0.75
    };
    Func(fn_, v(-rt, -rt, -0.7), v(rt, rt, 2.4))
}

/// Dead maize: jointed stalk, papery leaves arching over, a ragged or snapped top.
fn corn(
    cfg: &Cfg,
    f: &mut Field,
    x: f64,
    y: f64,
    z1: f64,
    lean: [f64; 2],
    leaves: &[[f64; 3]],
    rng: &mut Rng,
    broken: Option<f64>,
    cob: Option<[f64; 2]>,
) {
    let (b, t) = (v(x, y, -0.2), v(x + lean[0], y + lean[1], z1));
    let cc = spline(&[b, (b + t) / 2.0 + v(lean[1], -lean[0], 0.0) * 0.12, t], 10);
    let r = cfg.pick(0.48, 0.58);
    for (p, q) in cc.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(p, q, r, r), 0.03);
    }
    let zs = cc.iter().map(|p| p[2]).collect::<Vec<_>>();
    let at = |z: f64| interp3(z, &zs, &cc);
    for z in arange(1.6, z1 - 0.3, 2.1).collect::<Vec<_>>() {
        f.add(Ring(at(z), (t - b).unit(), r, 0.2), 0.12);
    }
    for [z, a, ll] in leaves.iter().copied() {
        let a = a.to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        let p = at(z);
        let tw = v(-o[1], o[0], 0.0) * rng.uniform(-0.6, 0.6);
        let pp = vec![
            p - v(0.0, 0.0, 0.7),
            p + o * 0.55 + v(0.0, 0.0, 0.7),
            p + o * ll * 0.5 + v(0.0, 0.0, 1.0),
            p + o * ll * 0.82 + tw * 0.6 + v(0.0, 0.0, -0.3),
            p + o * ll + tw - v(0.0, 0.0, ll * 0.6),
        ];
        ribbon(f, &pp, &[0.5, 0.66, 0.72, 0.55, 0.31], cfg.pick(0.36, 0.57), o * 0.4 + v(0.0, 0.0, 1.0), 6);
    }
    if let Some(broken) = broken {
        // snapped over, still hanging by its fibres
        let a = broken.to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        f.add(Sphere(t, r * 1.25), 0.1);
        f.add(Cone(t, t + o * 1.8 - v(0.0, 0.0, 2.7), r, cfg.pick(0.42, 0.58)), 0.08);
        ribbon(
            f,
            &[t + o * 0.8 - v(0.0, 0.0, 1.2), t + o * 2.1 - v(0.0, 0.0, 1.5), t + o * 2.9 - v(0.0, 0.0, 3.0)],
            &[0.5, 0.6, 0.31],
            cfg.pick(0.36, 0.57),
            o + v(0.0, 0.0, 1.0),
            6,
        );
    } else {
        tuft(cfg, f, t, t - b, 7, 1.9, 0.8, rng, 0.2, 0.3);
    }
    if let Some(cob) = cob {
        let [z, a] = cob;
        let a = a.to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        let p = at(z);
        let d = (o * 0.75 + v(0.0, 0.0, 1.0)).unit();
        let rr = frame_part(d, v(0.0, 0.0, 1.0));
        let c = p + o * 0.5 + d * 1.5;
        f.add(Ellipsoid(c, v(0.72, 0.72, 1.7), rr), 0.1);
        if !cfg.fdm {
            for i in 0..6 {
                // rows of kernels
                for j in 0..9 {
                    let vv = (j as f64 - 4.0) / 5.0;
                    let an = 2.0 * PI * i as f64 / 6.0 + (j % 2) as f64 * PI / 6.0;
                    let q = 0.72 * (1.0 - vv * vv).sqrt();
                    f.add(Sphere(c + rr * v(q * an.cos(), q * an.sin(), 1.7 * vv), 0.23), 0.03);
                }
            }
        }
        for an in [0.4_f64, 2.4, 4.4] {
            // husk peeled back
            let q = rr * v(an.cos(), an.sin(), 0.0);
            ribbon(
                f,
                &[c - d * 1.7, c - d * 0.7 + q * 0.8, c + d * 0.4 + q * 1.15, c + d * 0.9 + q * 1.9],
                &[0.4, 0.6, 0.5, 0.31],
                cfg.pick(0.36, 0.57),
                q,
                4,
            );
        }
    }
}

fn pumpkin(cfg: &Cfg, f: &mut Field) {
    let c = PUMP;
    let rr = rot(-14.0, 12.0, 0.0);
    let fn_ = move |at: V3| {
        let p = rr.inv(at - c);
        let r = (p[0].powi(2) + p[1].powi(2)).sqrt();
        let a = p[0].atan2(p[1]);
        let rib = 0.24 * (1.0 - (a * 5.5).cos().abs().powf(0.7)) * (r / 1.2).clamp(0.0, 1.0);
        let dimple = if p[2] > 0.0 { 0.55 * (-(r / 0.75).powi(2)).exp() } else { 0.0 };
        let k = ((r / 2.3).powi(2) + (p[2] / 1.85).powi(2)).sqrt();
        ((k - 1.0) * 1.85 + rib + dimple) * 0.8
    };
    f.add(Func(fn_, c - V3::splat(2.6), c + V3::splat(2.6)), 0.12);
    let top = c + rr * v(0.0, 0.0, 1.2);
    f.add(
        limb(&[top, top + v(0.1, 0.1, 0.9), top + v(-0.45, 0.35, 1.5)], &[0.62, cfg.pick(0.46, 0.62), cfg.pick(0.5, 0.64)], 5),
        0.15,
    );
    // vine over the furrows, two leaves
    let vv = spline(
        &[
            top + v(-0.45, 0.35, 1.4),
            c + v(-1.6, 1.4, 1.3),
            c + v(-2.5, 2.4, -0.6),
            c + v(-1.6, 4.6, -0.8),
            c + v(0.6, 6.4, -0.8),
            c + v(2.9, 7.6, -0.9),
        ],
        9,
    );
    for (a, b) in vv.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a, b, cfg.pick(0.36, 0.57), cfg.pick(0.36, 0.57)), 0.05);
    }
    for (q, a, s) in [(c + v(-0.9_f64, 5.2_f64, -0.5_f64), 150.0_f64, 1.0_f64), (c + v(1.6, 5.6, -0.5), -20.0, 0.85)] {
        let a = a.to_radians();
        for (da, ll) in [(0.0, 1.5), (0.8, 1.25), (-0.8, 1.25), (1.7, 0.9), (-1.7, 0.9)] {
            let o = v((a + da).cos(), (a + da).sin(), 0.12);
            f.add(
                Ellipsoid(
                    q + o * ll * 0.5 * s,
                    v(0.62 * s, cfg.pick(0.36, 0.57), ll * 0.75 * s),
                    frame_part(o, v(0.0, 0.0, 1.0)),
                ),
                0.12,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1036;
    let diam = 25.0;
    let (_, hhh, r_top) = base_dims(25.0);
    let h = cfg.vox(cfg.pick(0.085, 0.09));
    let mut rng = Rng::new(seed);
    let rt = r_top - 0.2;
    let mut f = Field::new(v(-11.7, -11.7, -0.7), v(11.7, 11.7, 28.5), h);
    legs(cfg, &mut f, &mut rng);
    coat(cfg, &mut f);
    arms(cfg, &mut f, &mut rng);
    if !cfg.fdm {
        // coarse cloth
        let n = Noise3::new(0.5, seed + 7);
        f.ripple(0.3, |p| 0.045 * n.at(p));
    }
    for (o, d, w, hh, an) in [
        (v(1.4, 0.0, 14.6), v(0.75, -1.0, 0.0), 0.8, 0.95, 10.0),
        (v(-1.6, 0.5, 15.2), v(-0.7, 1.0, 0.1), 1.2, 1.1, -12.0),
        (KNE.0[0], v(-0.35, -0.8, 0.5), 0.95, 0.9, 8.0),
        ((KNE.0[1] + ANK.0[1]) / 2.0, v(0.9, -0.5, 0.0), 0.75, 0.8, 5.0),
    ] {
        let d = d.unit();
        if let Some(p) = f.surface_point(o, d, 4.0) {
            patch(cfg, &mut f, p, d, w, hh, an, v(0.0, 0.0, 1.0));
        }
    }
    // straw through the torn seams: chest, collar, shoulder, knee
    tuft(cfg, &mut f, v(-0.55, -2.0, 15.2), v(-0.35, -1.0, -0.15), 12, 2.5, 1.1, &mut rng, 0.75, 0.5);
    for a in [-1.4_f64, -0.7, 0.9, 1.7] {
        tuft(
            cfg,
            &mut f,
            v(1.3 * a.sin(), -1.5 - 1.0 * a.cos(), 18.6),
            v(a.sin(), -a.cos(), 0.05),
            5,
            1.7,
            0.8,
            &mut rng,
            0.45,
            0.5,
        );
    }
    tuft(cfg, &mut f, SHO.0[0] + v(-0.5, 0.3, 1.0), v(-0.5, 0.2, 1.0), 8, 1.4, 1.2, &mut rng, 0.45, 0.25);
    tuft(cfg, &mut f, KNE.0[1] + v(0.3, -1.0, 0.1), v(0.3, -1.0, 0.0), 9, 1.4, 1.2, &mut rng, 0.45, 0.4);
    cross(cfg, &mut f);
    lashings(cfg, &mut f, &mut rng);
    claws(cfg, &mut f);
    head(cfg, &mut f, &mut rng);
    hat(cfg, &mut f, &mut rng);
    crow(cfg, &mut f);
    f.add(ground(seed, rt), 0.0);
    corn(
        cfg,
        &mut f,
        -7.0,
        6.4,
        11.5,
        [-0.6, 0.5],
        &[[3.2, 185.0, 3.0], [5.4, 20.0, 3.4], [7.6, 215.0, 3.2], [9.6, 60.0, 2.6]],
        &mut rng,
        None,
        Some([6.2, 275.0]),
    );
    corn(
        cfg,
        &mut f,
        6.6,
        6.6,
        9.6,
        [0.5, 0.2],
        &[[2.8, 30.0, 2.6], [5.0, 235.0, 3.2], [7.2, 100.0, 2.8]],
        &mut rng,
        Some(-10.0),
        None,
    );
    corn(cfg, &mut f, -7.8, -2.6, 5.4, [-0.5, 0.4], &[[2.0, 250.0, 3.0], [3.6, 100.0, 2.8]], &mut rng, Some(205.0), None);
    pumpkin(cfg, &mut f);
    let head_top = HEAD.p(v(0.0, 0.0, 2.3))[2];
    f.fill_voids();
    f.map(|p, d| d.max((p[0].hypot(p[1]) - (r_top - 0.05)).max(-0.6 - p[2])));
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.01);
    }
    let m = bevel_base(diam, cfg).union(&m.translate(0.0, 0.0, hhh));
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
