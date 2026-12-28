//! Griffon, Large, 50 mm base: the eagle-headed, eagle-winged lion of Greek and Persian story, screaming from its crag
//! over a nest it guards. Griffins were said to line their nests with gold and to fight the one-eyed Arimaspians who came
//! to steal it (Herodotus, Pliny); this thief has left a helmet with a single eye-hole, a pickaxe and a sack behind.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::{arange, arclen};
use crate::kits::foliage::scatter;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster;
use crate::kits::monster::num::interp3;
use crate::kits::steed::Skin;
use crate::kits::undead::spline;
use crate::kits::wolf;
use crate::mesh::fill_voids;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const LEDGE: f64 = 2.4;
const PERCH: f64 = 6.4;
const W_P: [V3; 4] = [v(2.8, -2.4, 21.8), v(7.8, 1.8, 25.4), v(12.4, -0.8, 32.8), v(14.8, 1.0, 38.6)];
const W_S: [f64; 4] = [0.0, 0.3, 0.64, 1.0];
const D_S: [f64; 8] = [0.0, 0.16, 0.3, 0.48, 0.64, 0.8, 0.92, 1.0];
const D_V: [V3; 8] = [
    v(0.3, 0.8, -0.52),
    v(0.42, 0.8, -0.42),
    v(0.52, 0.78, -0.3),
    v(0.6, 0.74, -0.08),
    v(0.62, 0.68, 0.24),
    v(0.52, 0.55, 0.62),
    v(0.38, 0.4, 0.82),
    v(0.22, 0.24, 0.94),
];
const D_L: [f64; 8] = [7.0, 9.0, 10.4, 10.8, 11.0, 11.8, 12.2, 11.6];
const R_SX: [f64; 7] = [0.0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0];
const R_V: [f64; 7] = [2.5, 2.0, 1.4, 1.55, 1.25, 0.95, 0.6];
/// One raised wing. The feathers of both faces are laid on a blade that runs back and out from the arm.
/// arm_only: only the bare arm.
fn wing(cfg: &Cfg, sx: f64, hh: f64, rng: &mut Rng, arm_only: bool) -> Vec<Op> {
    let turn = if sx > 0.0 { rot(0.0, 0.0, 0.0) } else { rot(0.0, 3.0, 3.0) }; // the wings are not a mirrored pair
    let mm = v(sx, 1.0, 1.0);
    let root = W_P[0];
    let line = spline(&W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|t| interp(t, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &W_S)).collect::<Vec<_>>();
    let at = |tt: &[V3], s: f64, ss: &[f64]| interp3(s, &ss, &tt);
    let rad = |s: f64| interp(s, &R_SX, &R_V);
    let frame_at = |s: f64| {
        let p = root + turn * (at(&line, s, &ls) - root);
        let nn = (v(0.72, -0.62, -0.3) * (1.0 - s) + v(0.52, -0.84, 0.02) * s).unit(); // outer (ventral) face
        let d = at(&D_V, s, &D_S);
        let d = (d - nn * d.dot(nn)).unit();
        (
            (p + v(0.0, 0.0, hh)).zip(mm, |a, b| a * b),
            (turn * d).zip(mm, |a, b| a * b),
            (turn * nn).zip(mm, |a, b| a * b),
            interp(s, &D_S, &D_L),
        )
    };
    let fine = linspace(0.0, 1.0, 60).collect::<Vec<_>>();
    let mut ops = vec![add(
        Tube::new(
            &fine.iter().copied().map(|s| frame_at(s).0).collect::<Vec<_>>(),
            &fine.iter().copied().map(|s| rad(s)).collect::<Vec<_>>(),
            true,
        ),
        0.7,
    )];
    if arm_only {
        return ops;
    }
    let t = cfg.pick(0.45, 0.76);
    for (i, s) in [linspace(0.05, 0.62, 14).collect::<Vec<_>>(), linspace(0.67, 1.0, 8).collect::<Vec<_>>()]
        .concat()
        .iter()
        .copied()
        .enumerate()
    {
        let (p, d, nn, ll) = frame_at(s);
        let prim = i >= 14; // broad fingered primaries, an eagle's
        let side = d.cross(nn) * sx;
        ops.push(add(
            monster::thunderbird::feather(
                cfg,
                p,
                d,
                nn + side * 0.16,
                ll * (1.0 + rng.uniform(-0.03, 0.03)),
                if prim { 1.12 } else { 1.24 },
                t,
                if prim { 1.2 } else { 0.5 },
                (if prim { -0.8 } else { 0.25 }) * sx,
                0.13,
                if prim { 3.0 } else { 6.0 },
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        for (frac, off, n, w) in [(0.54, 0.42, 20, 1.08), (0.36, 0.74, 22, 0.95), (0.21, 1.0, 24, 0.84)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + (if n == 22 { 0.5 } else { 0.0 })) / n as f64;
                let (p, d, nn, ll) = frame_at(s);
                let k = interp(s, &[0.0, 0.8, 1.0], &[1.0, 1.0, 0.72]);
                let side = d.cross(nn) * sx;
                ops.push(add(
                    monster::thunderbird::feather(
                        cfg,
                        p + nn * face * off * k - d * 0.15,
                        d - nn * face * 0.05,
                        nn * face + side * 0.14 * face,
                        ll * frac * k * rng.uniform(0.94, 1.06),
                        w * (0.8 + 0.2 * k),
                        cfg.pick(0.39, 0.52),
                        0.12,
                        0.0,
                        0.09,
                        4.0,
                    ),
                    0.04,
                ));
            }
        }
        for j in 0..26 {
            // marginal coverts rolling over the leading edge
            let s = 0.02 + 0.96 * j as f64 / 26.0;
            let (p, d, nn, _ll) = frame_at(s);
            for (u, l) in [(0.93_f64, 1.7), (0.62, 1.8), (0.2, 1.9), (-0.25, 1.9)] {
                let o = (nn * face * (1.0 - u * u).sqrt() - d * u).unit();
                ops.push(add(
                    monster::thunderbird::feather(
                        cfg,
                        p + o * (rad(s) + 0.02) - d * 0.3,
                        d + o * 0.12,
                        o,
                        l,
                        0.86,
                        cfg.pick(0.32, 0.55),
                        cfg.pick(0.1, 0.0),
                        0.0,
                        0.06,
                        3.0,
                    ),
                    0.03,
                ));
            }
        }
    }
    ops
}

/// Ops of the bare body, and the limb joints. Everything here is later feathered or furred.
fn body(hh: f64) -> (Vec<Op>, Pair<V3>, Pair<[V3; 3]>) {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let up = v(0.0, 0.0, 1.0);
    let trunk = Skin::new(&[
        (pp(0.0, 12.4, 13.4), 1.7, 2.0, up),
        (pp(0.0, 10.4, 13.8), 3.1, 3.5, up),
        (pp(0.0, 6.8, 14.5), 3.6, 3.9, up),
        (pp(0.0, 2.8, 15.8), 3.25, 3.5, up),
        (pp(0.0, -0.8, 17.4), 3.95, 4.7, up),
        (pp(0.0, -4.0, 18.8), 4.0, 5.0, up),
        (pp(0.0, -6.4, 19.6), 3.0, 3.8, up),
        (pp(0.0, -7.8, 20.0), 1.6, 2.0, up),
    ]);
    let neck = Skin::new(&[
        (pp(0.0, -2.8, 20.6), 3.2, 4.3, v(0.0, 0.8, 1.0)),
        (pp(0.0, -4.6, 24.2), 2.85, 3.6, v(0.0, 1.0, 0.7)),
        (pp(0.2, -6.0, 27.6), 2.5, 2.9, v(0.0, 1.0, 0.5)),
        (pp(0.4, -7.2, 30.4), 2.3, 2.5, v(0.0, 1.0, 0.4)),
    ]);
    let mut ops = vec![add(trunk, 0.0), add(neck, 1.8)];
    let (mut paws, mut arms) = (Pair([V3::default(); 2]), Pair([[V3::default(); 3]; 2]));
    let ee = |c: V3, r: V3, tilt: f64| Ellipsoid(pp(c[0], c[1], c[2]), r, rot(tilt, 0.0, 0.0));
    for sx in [-1.0, 1.0] {
        // shoulder blade under the wing breast
        ops.push(add(ee(v(sx * 2.4, -2.6, 20.6), v(1.6, 3.0, 2.2), 20.0), 1.2));
        ops.push(add(ee(v(sx * 1.7, -6.6, 18.4), v(1.9, 1.9, 3.0), -14.0), 0.9));
        let dy = if sx > 0.0 { -1.1 } else { 0.9 };
        let (hip, kn) = (pp(sx * 2.5, 8.4, 13.4), pp(sx * 4.3, 3.7 + dy, 9.6));
        let (hk, so) = (pp(sx * 4.0, 11.0 + dy, 6.6), pp(sx * 4.1, 8.4 + dy, LEDGE));
        // hamstrings fold of the flank Achilles tendon
        ops.push(add(limb(&[hip, (hip + kn) / 2.0 + v(sx * 0.5, 0.5, 0.2), kn], &[3.3, 2.9, 1.75], 6), 1.0));
        ops.push(add(
            limb(
                &[hip + v(sx * 0.4, 2.0, -0.8), pp(sx * 3.8, 9.8 + dy * 0.5, 10.4), pp(sx * 4.1, 9.6 + dy, 8.4)],
                &[2.3, 1.7, 0.9],
                6,
            ),
            0.7,
        ));
        ops.push(add(limb(&[kn + v(0.0, 0.4, 0.8), pp(sx * 3.4, 2.6, 12.4), pp(sx * 2.4, 1.6, 14.4)], &[1.4, 1.2, 1.0], 6), 1.1));
        ops.push(add(Ellipsoid(kn + v(sx * 0.1, -0.5, 0.1), v(1.15, 1.0, 1.3), M3::ID), 0.5));
        ops.push(add(limb(&[kn, kn * 0.55 + hk * 0.45 + v(0.0, 0.2, 0.0), hk], &[1.75, 1.5, 0.95], 6), 0.6));
        ops.push(add(limb(&[kn * 0.4 + hk * 0.6 + v(0.0, 1.0, 1.1), hk + v(0.0, 0.7, 0.4)], &[0.7, 0.62], 3), 0.35));
        ops.push(add(Ellipsoid(hk + v(0.0, 0.35, 0.1), v(1.0, 1.15, 1.1), M3::ID), 0.3));
        ops.push(add(limb(&[hk, so + v(0.0, 1.1, 1.7)], &[0.95, 1.05], 3), 0.35));
        ops.push(add(Ellipsoid(so + v(0.0, 0.9, 1.0), v(1.2, 1.35, 1.0), M3::ID), 0.5));
        paws[sx] = so;
    }
    // forelegs: right planted on the perch, left struck out
    for (sx, el, ank) in [(-1.0, pp(-4.0, -2.8, 14.2), pp(-3.9, -6.6, 12.0)), (1.0, pp(4.3, -5.0, 15.2), pp(4.5, -9.6, 17.0))] {
        let sh = pp(sx * 2.9, -3.8, 18.2);
        ops.push(add(limb(&[sh, (sh + el) / 2.0 + v(sx * 0.4, 0.0, 0.0), el], &[2.7, 2.5, 1.9], 6), 0.9));
        ops.push(add(limb(&[el, (el + ank) / 2.0, ank], &[1.9, 1.65, 1.0], 6), 0.5));
        arms[sx] = [sh, el, ank];
    }
    (ops, paws, arms)
}

/// Eagle's foot: shank from ank to the pad c, three toes and a hind toe round the palm normal n, U the way the middle toe points.
fn foot(cfg: &Cfg, f: &mut Field, ank: V3, c: V3, n: V3, uu: V3, s: f64, spread: f64, grip: f64) {
    let n = n.unit();
    let uu = (uu - n * uu.dot(n)).unit();
    let ss = n.cross(uu);
    let (mut ops, mut cuts_) = (
        vec![
            add(limb(&[ank, (ank + c) / 2.0, c - n * 0.5 * s], &[1.0 * s, 0.86 * s, 1.0 * s], 6), 0.2),
            add(Sphere(c - n * 0.1 * s, 1.1 * s), 0.3),
        ],
        Vec::new(),
    );
    for (a, ln) in [(-spread, 0.94_f64), (0.0, 1.08), (spread, 0.94), (180.0, 0.74)] {
        let d = uu * a.to_radians().cos() + ss * a.to_radians().sin();
        let q = |u: f64, vv: f64| c + (d * u * ln + n * vv) * s;
        let tt = vec![q(0.3, 0.0), q(1.4, -0.5 + 0.1 * grip), q(2.5, -0.05 + 0.5 * grip), q(3.4, 0.2 + 1.0 * grip)];
        let r = vec![0.85, 0.72, 0.66, 0.62];
        ops.push(add(limb(&tt, &r.iter().copied().map(|x| x * s).collect::<Vec<_>>(), 5), 0.18));
        ops.push(add(Sphere(tt[1], 0.82 * s), 0.18));
        ops.push(add(Sphere(tt[2], 0.76 * s), 0.18));
        ops.push(add(Sphere(tt[3], 0.7 * s), 0.12));
        let e = (d + n * grip * 0.7).unit();
        let t = tt[3];
        ops.push(add(
            limb(
                &[t - n * 0.12 * s, t + (e * 0.9 - n * 0.28) * s, t + (e * 1.75 + n * 0.2) * s, t + (e * 2.15 + n * 1.25) * s],
                &[0.56 * s, 0.5 * s, cfg.pick(0.4, 0.52), cfg.pick(0.27, 0.5)],
                5,
            ),
            0.04,
        ));
        if !cfg.fdm {
            // scutes over the toe
            let qq = spline(&tt, 4);
            for i in (2..qq.len() - 1).step_by(2) {
                let dd = (qq[i + 1] - qq[i - 1]).unit();
                let g = (-n + dd * n.dot(dd)).unit();
                let lt = dd.cross(g);
                let rr = interp(i as f64 / (qq.len() as f64 - 1.0), &linspace(0.0, 1.0, 4).collect::<Vec<_>>(), &r) * s + 0.08;
                cuts_.push(sub(
                    limb(
                        &linspace(-1.1, 1.1, 5).map(|b| qq[i] + (g * b.cos() + lt * b.sin()) * rr).collect::<Vec<_>>(),
                        &vec![0.13; 5],
                        2,
                    ),
                    0.08,
                ));
            }
        }
    }
    if !cfg.fdm {
        // scutes round the front of the shank
        let ax = (c - ank).unit();
        let fr = if uu.dot(ax).abs() < 0.8 { (uu - ax * uu.dot(ax)).unit() } else { (-n + ax * n.dot(ax)).unit() };
        let lt = ax.cross(fr);
        let ll = (c - ank).len();
        for vv in arange(0.7, ll - 0.9, 0.62).collect::<Vec<_>>() {
            let rr = interp(vv / ll, &[0.0, 0.5, 1.0], &[1.0, 0.86, 1.0]) * s + 0.04;
            cuts_.push(sub(
                limb(
                    &linspace(-1.5, 1.5, 7)
                        .map(|b| ank + ax * (vv - 0.15 * b.cos()) + (fr * b.cos() + lt * b.sin()) * rr)
                        .collect::<Vec<_>>(),
                    &vec![0.12; 7],
                    2,
                ),
                0.06,
            ));
        }
    }
    f.apply_ops(&ops);
    f.apply_ops(&cuts_);
}

/// Feathers over neck, breast, shoulders and thighs, longest where they give way to the lion's coat.
fn plumage(cfg: &Cfg, f: &mut Field, b: &Field, arms: &Pair<[V3; 3]>, hh: f64, rng: &mut Rng) {
    let t = cfg.pick(0.36, 0.45);
    let flow = |p: V3| {
        // down the neck and breast, turning back along the ribs
        let w = ((p[1] + 5.6) / 4.5).clamp(0.0, 1.0) * ((hh + 25.0 - p[2]) / 4.0).clamp(0.25, 1.0);
        v(0.0, 0.28 + 0.72 * w, -1.0 + 0.72 * w)
    };
    let shingle = |f: &mut Field,
                   rng: &mut Rng,
                   axis: &[V3],
                   rad: f64,
                   pitch: f64,
                   ll: f64,
                   w: f64,
                   lift: f64,
                   fl: &dyn Fn(V3) -> V3,
                   skip: &dyn Fn(V3) -> bool,
                   t_max: f64| {
        let aa = spline(axis, 12);
        let s = arclen(&aa);
        let n = ((s[s.len() - 1] / pitch) as usize).max(2);
        for i in 0..n + 1 {
            let q = s[s.len() - 1] * i as f64 / n as f64;
            let o = interp3(q, &s, &aa);
            let tt = (interp3((q + 0.2).min(s[s.len() - 1]), &s, &aa) - interp3((q - 0.2).max(0.0), &s, &aa)).unit();
            let u = tt.cross(v(1.0, 0.05, 0.0)).unit();
            let vv = tt.cross(u);
            let m = ((2.0 * PI * rad / (w * 1.5)) as usize).max(6);
            for j in 0..m {
                let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.1, 0.1)) / m as f64;
                let Some(tp) = b.surface_point(o, u * a.cos() + vv * a.sin(), t_max) else { continue };
                if skip(tp) {
                    continue;
                }
                let g = monster::thunderbird::grad(b, tp, 0.35);
                let d = fl(tp);
                let d = d - g * d.dot(g);
                if d.len() < 0.2 {
                    continue;
                }
                f.add(
                    monster::thunderbird::feather(
                        cfg,
                        tp - g * 0.16,
                        d.unit() + g * 0.08,
                        g,
                        ll * rng.uniform(0.88, 1.12),
                        w,
                        t,
                        lift,
                        0.0,
                        cfg.pick(0.07, 0.0),
                        2.4,
                    ),
                    0.05,
                );
            }
        }
    };
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    // the ragged seam with the lion
    let edge = |q: V3| q[1] > 1.3 + 0.8 * (2.2 * q[2]).sin() || q[0].abs() > 5.6;
    shingle(
        f,
        rng,
        &[pp(0.0, 1.6, 16.6), pp(0.0, -1.0, 17.6), pp(0.0, -4.0, 18.8), pp(0.0, -6.0, 19.6)],
        4.4,
        1.25,
        2.7,
        0.92,
        0.2,
        &flow,
        &edge,
        7.0,
    );
    shingle(
        f,
        rng,
        &[pp(0.0, -4.4, 19.6), pp(0.0, -4.8, 23.0), pp(0.2, -6.0, 27.2), pp(0.4, -7.0, 30.0)],
        3.4,
        1.05,
        3.1,
        0.84,
        0.35,
        &flow,
        &|q: V3| q[0].abs() > 5.6,
        5.8,
    );
    for sx in [-1.0, 1.0] {
        // scapulars, over the root of the wing
        shingle(
            f,
            rng,
            &[pp(sx * 2.4, -2.6, 21.2), pp(sx * 5.4, -0.2, 23.6)],
            2.4,
            1.1,
            2.6,
            0.86,
            0.15,
            &|_| v(sx * 0.35, 1.0, -0.55),
            &|_| false,
            4.0,
        );
    }
    for sx in [-1.0, 1.0] {
        let [sh, el, ank] = arms[sx];
        shingle(
            f,
            rng,
            &[sh, el],
            2.4,
            1.2,
            2.6,
            0.86,
            0.2,
            &|_| (el - sh).unit() + (ank - el).unit() * 0.6,
            &|q: V3| q[0] * sx < 2.0,
            4.0,
        );
        shingle(
            f,
            rng,
            &[el, (el + ank) / 2.0, ank + (el - ank) * 0.12],
            1.6,
            0.95,
            2.4,
            0.7,
            0.25,
            &|_| (ank - el).unit(),
            &|_| false,
            3.4,
        );
    }
}

/// Distance between the strokes of the coat, and how many random numbers they once took.
const GAP: f64 = 0.775;
const DRAWS: usize = 2652;

/// Short strokes of lion's coat behind the feathers: back along the trunk, down the legs.
fn fur(cfg: &Cfg, f: &mut Field, b: &Field, hh: f64) {
    if cfg.fdm {
        return;
    }
    let rng = &mut Rng::new(5);
    let mut cuts_ = Vec::new();
    for (p, g) in scatter(b, GAP, rng, |p| p[1] >= 1.6 && p[2] >= hh + 5.4) {
        let low = ((hh + 13.0 - p[2]) / 4.0).clamp(0.0, 1.0);
        let d = v(0.0, 1.0 - 0.7 * low, -0.45 - 0.6 * low) + V3(std::array::from_fn(|_| rng.uniform(-0.18, 0.18)));
        let d = d - g * d.dot(g);
        if d.len() < 0.3 {
            continue;
        }
        let d = d.unit() * rng.uniform(0.6, 0.95);
        cuts_.push(sub(limb(&[p - d + g * 0.12, p + g * 0.03, p + d + g * 0.12], &[0.1, 0.17, 0.1], 2), 0.12));
    }
    f.apply_ops(&cuts_);
}

fn lock(pts: &[V3], r: f64, tip: f64) -> impl Prim {
    let qq = spline(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), 6);
    let t = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    Tube::new(
        &qq,
        &t.iter()
            .copied()
            .map(|tt| r * (0.8 + 0.35 * (PI * tt).sin()) * (1.0 - tt.powi(3)) + tip * tt.powi(3))
            .collect::<Vec<_>>(),
        true,
    )
}

fn tail(cfg: &Cfg, f: &mut Field, hh: f64, rng: &mut Rng) {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let cc = vec![
        pp(0.0, 11.4, 14.2),
        pp(0.4, 14.6, 13.6),
        pp(1.6, 17.6, 11.4),
        pp(4.2, 19.6, 10.8),
        pp(6.8, 19.4, 13.2),
        pp(7.4, 18.4, 16.4),
    ];
    f.add(limb(&cc, &[1.5, 1.05, 0.9, 0.82, 0.78, 0.8], 10), 0.6);
    let (e, d) = (cc[5], v(-0.15, -0.45, 1.0).unit());
    let u = d.cross(v(1.0, 0.0, 0.0)).unit();
    let vv = d.cross(u);
    f.add(Ellipsoid(e + d * 1.4, v(1.0, 1.0, 2.0), M3([u, vv, d])), 0.3);
    for i in 0..18 {
        // the tuft: a flame of locks, the outer ones shorter
        let a = 2.4 * i as f64;
        let o = u * a.cos() + vv * a.sin();
        let r = 0.25 + 0.75 * (i as f64 / 17.0);
        let ll = (5.4 - 2.0 * r) * rng.uniform(0.92, 1.08);
        let a0 = e - d * (0.9 * r) + o * 0.45 * r;
        f.add(
            lock(
                &[
                    a0,
                    a0 + d * ll * 0.35 + o * 1.15 * r,
                    a0 + d * ll * 0.7 + o * 1.3 * r,
                    a0 + d * ll + o * 1.35 * r + v(-0.6, -0.5, 0.0),
                ],
                0.58,
                cfg.pick(0.31, 0.5),
            ),
            0.1,
        );
    }
}

/// The screaming eagle's head; local -Y is forward.
fn head(cfg: &Cfg, f: &mut Field, hc: V3, hm: M3, s: f64, rng: &mut Rng) {
    let ll = |qq: V3| hc + hm * qq * s;
    let vv = |qq: V3| hm * qq;
    let ee = |q: V3, r: V3| Ellipsoid(ll(q), r * s, hm);
    let tilted = |q: V3, r: V3, tilt: f64| Ellipsoid(ll(q), r * s, hm * rot(tilt, 0.0, 0.0));
    let tt = |pts: &[V3], rr: &[f64], n: usize| {
        limb(&pts.iter().copied().map(|q| ll(q)).collect::<Vec<_>>(), &rr.iter().copied().map(|r| r * s).collect::<Vec<_>>(), n)
    };
    let bb = |rows: &[(V3, f64, f64, V3)]| {
        Skin::new(&rows.iter().map(|&(c, a, d, h)| (ll(c), a * s, d * s, vv(h))).collect::<Vec<_>>())
    };
    let mut ops = vec![add(ee(v(0.0, 0.35, 0.25), v(2.1, 2.7, 2.05)), 0.6), add(ee(v(0.0, -1.2, 0.55), v(1.65, 1.7, 1.45)), 0.6)];
    for x in [-1.0, 1.0] {
        ops.push(add(ee(v(x * 1.15, -0.5, -0.75), v(0.95, 1.6, 1.0)), 0.5)); // cheek
    }
    f.apply_ops(&ops);
    // feathers of crown, cheek and nape, all swept back
    let mut b = Field::new(hc - V3::splat(6.0 * s), hc + V3::splat(6.0 * s), cfg.vox(0.25));
    b.apply_ops(&ops);
    for (i, (pol, m)) in
        [(34.0_f64, 7), (52.0, 11), (70.0, 14), (88.0, 16), (106.0, 17), (124.0, 16), (142.0, 12)].into_iter().enumerate()
    {
        for j in 0..m {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64;
            let d0 = v(pol.to_radians().sin() * a.sin(), -pol.to_radians().cos(), pol.to_radians().sin() * a.cos());
            if pol < 60.0 && d0[2] < 0.35 {
                continue; // leave the face and gape bare
            }
            if pol < 80.0 && d0[2] < 0.1 {
                continue;
            }
            let Some(p) = b.surface_point(ll(v(0.0, -0.2, 0.2)), vv(d0), 5.0 * s) else { continue };
            let q = hm.inv(p - hc) / s;
            if q[1] < 0.15 && (-0.75 < q[2] && q[2] < 1.55) && q[0].abs() > 0.7 {
                continue; // the eye
            }
            let g = monster::thunderbird::grad(&b, p, 0.35);
            let fl = vv(v(0.0, 1.0, -0.12));
            let fl = fl - g * fl.dot(g);
            f.add(
                monster::thunderbird::feather(
                    cfg,
                    p - g * 0.15,
                    fl.unit() + g * 0.1,
                    g,
                    (1.7 + 0.45 * i as f64) * rng.uniform(0.9, 1.15),
                    0.68 + 0.03 * i as f64,
                    cfg.pick(0.36, 0.45),
                    0.25,
                    0.0,
                    cfg.pick(0.06, 0.0),
                    2.2,
                ),
                0.05,
            );
        }
    }
    // cere lower mandible, dropped wide, a scoop with a tongue in it
    let mut det = vec![
        add(
            bb(&[
                (v(0.0, -1.5, 0.45), 1.35, 1.2, v(0.0, 0.0, 1.0)),
                (v(0.0, -2.7, 0.55), 1.2, 1.12, v(0.0, 0.0, 1.0)),
                (v(0.0, -3.9, 0.35), 0.92, 1.0, v(0.0, -0.3, 1.0)),
                (v(0.0, -4.85, -0.3), 0.66, 0.8, v(0.0, -0.8, 0.7)),
                (v(0.0, -5.2, -1.25), 0.46, 0.52, v(0.0, -1.0, 0.1)),
                (v(0.0, -5.12, -2.1), cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42), v(0.0, -1.0, 0.0)),
            ]),
            0.2,
        ),
        add(tilted(v(0.0, -2.35, 0.65), v(1.28, 0.55, 1.18), -12.0), 0.12),
        add(
            bb(&[
                (v(0.0, -0.9, -1.35), 1.15, 0.75, v(0.0, 0.0, 1.0)),
                (v(0.0, -2.1, -2.15), 0.95, 0.6, v(0.0, -0.4, 1.0)),
                (v(0.0, -3.2, -2.85), 0.72, 0.5, v(0.0, -0.4, 1.0)),
                (v(0.0, -4.05, -3.2), cfg.pick(0.4, 0.5), cfg.pick(0.34, 0.46), v(0.0, -0.3, 1.0)),
            ]),
            0.3,
        ),
        sub(tt(&[v(0.0, -1.5, -0.95), v(0.0, -2.6, -1.55), v(0.0, -4.6, -2.0)], &[0.62, 0.72, 0.8], 5), 0.1),
        add(
            tt(
                &[v(0.0, -1.2, -1.35), v(0.0, -2.2, -1.85), v(0.0, -3.0, -2.1), v(0.0, -3.5, -1.75)],
                &[0.42, 0.42, 0.36, cfg.pick(0.26, 0.4)],
                5,
            ),
            0.08,
        ),
    ];
    for x in [-1.0, 1.0] {
        // nostril fleshy gape socket pupil brow shelf
        det.push(sub(tilted(v(x * 1.12, -2.45, 0.85), v(0.24, 0.32, 0.2), 25.0), 0.05));
        det.push(add(
            tt(
                &[
                    v(x * 1.02, -3.0, -0.42),
                    v(x * 1.18, -1.9, -0.5),
                    v(x * 1.28, -0.95, -0.95),
                    v(x * 1.12, -1.35, -1.55),
                    v(x * 0.92, -2.4, -2.1),
                ],
                &[0.2, 0.26, 0.3, 0.26, 0.2],
                5,
            ),
            0.1,
        ));
        det.push(sub(ee(v(x * 1.85, -1.4, 0.68), v(0.42, 0.95, 0.7)), 0.3));
        det.push(add(Sphere(ll(v(x * 1.38, -1.4, 0.62)), 0.68 * s), 0.03));
        det.push(sub(Sphere(ll(v(x * 2.06, -1.55, 0.6)), 0.22 * s), 0.04));
        det.push(add(
            tt(
                &[v(x * 0.72, -2.55, 1.18), v(x * 1.45, -1.95, 1.4), v(x * 2.0, -0.9, 1.7), v(x * 2.05, 0.2, 1.85)],
                &[0.32, 0.42, 0.4, 0.3],
                5,
            ),
            0.15,
        ));
        let (b0, tip) = (ll(v(x * 1.35, 0.8, 1.75)), ll(v(x * 2.5, 2.2, 5.0))); // pointed ears, cupped to the front
        let op = vv(v(x * 0.45, -0.85, 0.25)).unit();
        let th = cfg.pick(0.85, 1.15);
        det.push(add(FlatCone::new(b0, tip, 1.45 * s, cfg.pick(0.33, 0.52), th, op.cross(tip - b0)).rounded(0.28), 0.25));
        det.push(sub(
            limb(
                &[b0 + (tip - b0) * 0.15 + op * 0.62, b0 + (tip - b0) * 0.45 + op * 0.6, b0 + (tip - b0) * 0.82 + op * 0.52],
                &[0.85, 0.62, 0.2],
                3,
            ),
            0.1,
        ));
    }
    f.apply_ops(&det);
}

fn rock(f: &mut Field, hh: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    for (i, (x, y, r, h, lx, ly, sl)) in [
        (0.0, 9.0, 7.8, LEDGE + 0.1, 0.0, 0.0, 0.02),
        (-3.9, -8.2, 4.3, PERCH, 0.0, 0.0, 0.02),
        (-3.0, -2.6, 4.2, 4.2, 4.0, -4.0, 0.2),
        (2.6, -4.0, 3.8, 3.0, -4.0, 6.0, 0.2),
        (-8.6, -4.2, 3.4, 3.4, 0.0, -9.0, 0.25),
        (-9.6, 7.0, 4.0, 3.6, -4.0, -7.0, 0.25),
        (9.4, 7.4, 3.8, 3.0, -4.0, 9.0, 0.25),
        (1.6, 16.6, 4.6, 3.6, -8.0, 0.0, 0.25),
        (-14.6, 1.4, 2.8, 2.2, 2.0, -10.0, 0.25),
        (15.4, 3.2, 2.8, 2.0, 0.0, 10.0, 0.25),
        (-8.6, 14.6, 3.0, 2.0, -8.0, -6.0, 0.25),
        (9.6, 14.8, 2.8, 1.8, -8.0, 6.0, 0.25),
    ]
    .into_iter()
    .enumerate()
    {
        f.add(monster::thunderbird::shard(&[x, y], hh, r, h, &[lx, ly], seed + 7 * i as u64, 5 + i % 3, sl), 0.2);
    }
    for _ in 0..26 {
        let (a, rr) = (rng.uniform(-0.5, PI + 0.5), rng.uniform(14.5, 21.8));
        let s = rng.uniform(0.5, 1.2);
        let h = s * rng.uniform(0.7, 1.2);
        let lean = [0; 2].map(|_| rng.uniform(-14.0, 14.0));
        let seed = rng.integers(0, 1000000) as u64;
        f.add(monster::thunderbird::shard(&[rr * a.cos(), rr * a.sin()], hh - 0.1, s, h, &lean, seed, 5, 0.25), 0.15);
    }
}

fn coin(f: &mut Field, c: V3, rng: &mut Rng, r: f64) {
    let n = v(rng.uniform(-0.35, 0.35), rng.uniform(-0.35, 0.35), 1.0).unit();
    let mm = M3([n.cross(v(0.0, 1.0, 0.0)).unit(), n.cross(v(0.0, 1.0, 0.0)).cross(n).unit(), n]);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p - c);
        let q = x.hypot(y);
        smax(q - r, z.abs() - 0.5 + 0.12 * ((r - 0.26 - q) / 0.12).clamp(0.0, 1.0), 0.08) * 0.9
    };
    f.add(Func(fn_, c - V3::splat(r) - V3::splat(0.2), c + V3::splat(r) + V3::splat(0.2)), 0.03);
}

/// A bowl of crossed twigs with two eggs, a hatching chick and gold.
fn nest(cfg: &Cfg, f: &mut Field, hh: f64, c: &[f64], rng: &mut Rng) {
    let oo = v(c[0], c[1], hh);
    let bowl = move |p: V3| {
        let q = (p[0] - oo[0]).hypot(p[1] - oo[1]);
        let rim = (q - 4.1).hypot((p[2] - oo[2] - 0.8) * 0.8) - 1.15;
        rim.min((q - 4.4).max(p[2] - oo[2] - 0.85)) * 0.9
    };
    f.add(Func(bowl, oo - v(5.8, 5.8, 0.6), oo + v(5.8, 5.8, 2.6)), 0.2);
    for i in 0..110 {
        // twigs lie along the ring, every one tilted a little across its neighbours
        let a = 2.399 * i as f64;
        let lay = i as f64 / 110.0;
        let r = 4.3 + (if i % 3 > 0 { rng.uniform(0.7, 1.15) } else { rng.uniform(-0.9, 0.3) }) * (1.0 - 0.35 * lay);
        let z = 0.35 + 2.4 * lay;
        let m = oo + v(r * a.cos(), r * a.sin(), z);
        let t =
            (v(-a.sin(), a.cos(), 0.0) + v(a.cos(), a.sin(), 0.0) * rng.uniform(-0.3, 0.4) + v(0.0, 0.0, rng.uniform(-0.3, 0.3)))
                .unit();
        let ll = rng.uniform(1.7, 2.7);
        let bow = -v(a.cos(), a.sin(), 0.0) * 0.45;
        let w = cfg.pick(rng.uniform(0.31, 0.42), 0.54);
        f.add(limb(&[m - t * ll + bow, m, m + t * ll + bow], &[w, w * 1.1, w * 0.9], 3), 0.04);
    }
    for (x, y, tl, tw) in [(-1.9, 0.9, 22.0, 10.0), (0.6, 2.0, -18.0, -24.0)] {
        let mm = rot(tl, tw, 0.0);
        let p = oo + v(x, y, 2.0);
        let egg = move |at: V3| {
            let V3([u, vv, w]) = mm.inv(at - p);
            let k = 1.5 * (1.0 - 0.13 * (w / 1.95).clamp(-1.0, 1.0));
            (((u / k).powi(2) + (vv / k).powi(2) + (w / 1.95).powi(2)).sqrt() - 1.0) * 1.3
        };
        f.add(Func(egg, oo + v(x - 2.2, y - 2.2, -0.2), oo + v(x + 2.2, y + 2.2, 4.2)), 0.04);
    }
    // the chick: big head, open beak, out of a broken shell
    let e = oo + v(0.7, -1.2, 1.6);
    let shell = move |p: V3| {
        let (dx, dy, dz) = (p[0] - e[0], p[1] - e[1], p[2] - e[2]);
        let an = dy.atan2(dx);
        let jag = 0.75 + 0.4 * (2.0 * (modulo(an * 7.0 / (2.0 * PI), 1.0) - 0.5).abs() - 0.5) * 2.0;
        smax((((dx / 1.7).powi(2) + (dy / 1.7).powi(2) + (dz / 1.95).powi(2)).sqrt() - 1.0) * 1.6, dz - jag, 0.06) * 0.85
    };
    f.add(Func(shell, e - V3::splat(2.1), e + V3::splat(2.1)), 0.03);
    let h = e + v(0.0, -0.2, 2.5);
    let d = v(-0.3, -0.85, 0.3).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    let up = sd.cross(d);
    f.apply_ops(&vec![
        add(limb(&[e, h], &[1.2, 1.1], 3), 0.05),
        add(Sphere(h, 1.6), 0.25),
        add(
            limb(
                &[h + d * 1.1 + up * 0.25, h + d * 2.2 + up * 0.45, h + d * 2.9 - up * 0.15],
                &[0.8, 0.56, cfg.pick(0.32, 0.48)],
                3,
            ),
            0.1,
        ),
        add(limb(&[h + d * 0.9 - up * 0.6, h + d * 2.0 - up * 1.35], &[0.62, cfg.pick(0.36, 0.48)], 3), 0.1),
    ]);
    for x in [-1.0, 1.0] {
        f.add(Sphere(h + d * 0.95 + up * 0.45 + sd * x * 0.98, 0.52), 0.02);
        f.sub(Sphere(h + d * 1.3 + up * 0.5 + sd * x * 1.38, 0.2), 0.03);
        f.add(
            limb(
                &[h + up * 1.2 + sd * x * 0.8 - d * 0.4, h + up * 1.9 + sd * x * 1.15 - d * 1.0],
                &[0.5, cfg.pick(0.32, 0.48)],
                3,
            ),
            0.15,
        );
    }
    for (x, y, z) in [(2.4, 0.4, 1.5), (-0.8, -2.0, 1.4), (2.6, -1.2, 1.7), (-2.4, -1.0, 1.6)] {
        coin(f, oo + v(x, y, z), rng, 1.05);
    }
}

/// What the gold thief left: a helmet with one eye-hole, a pickaxe, a burst sack of coins.
fn thief(cfg: &Cfg, f: &mut Field, hh: f64, rng: &mut Rng) {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    // helmet, on the ground, facing the viewer
    let (c, mm) = (pp(-9.4, -15.6, 1.6), rot(8.0, -10.0, -14.0));
    let qq = |q: V3| c + mm * q;
    let ring = |z: f64, r: f64, w: f64| {
        add(
            limb(&linspace(0.0, 2.0 * PI, 17).map(|a| qq(v(r * a.sin(), -r * a.cos(), z))).collect::<Vec<_>>(), &vec![w; 17], 2),
            0.05,
        )
    };
    f.apply_ops(&vec![
        add(Ellipsoid(qq(v(0.0, 0.0, 0.0)), v(2.35, 2.5, 2.7), mm), 0.0),
        sub(Cuboid(qq(v(0.0, 0.0, -3.3)), v(4.0, 4.0, 2.0), 0.0, mm), 0.05),
        add(limb(&[qq(v(0.0, 0.0, 2.3)), qq(v(0.0, 0.0, 3.7))], &[0.75, cfg.pick(0.36, 0.5)], 3), 0.35),
        ring(-0.95, 2.36, 0.34),
        add(
            limb(
                &[qq(v(0.0, -2.1, 1.35)), qq(v(0.0, -1.4, 2.15)), qq(v(0.0, 0.0, 2.75)), qq(v(0.0, 2.3, 1.3))],
                &vec![0.36; 5],
                5,
            ),
            0.06,
        ),
        add(Ellipsoid(qq(v(0.0, -2.3, 0.45)), v(1.35, 0.6, 1.0), mm), 0.1),
        sub(Ellipsoid(qq(v(0.0, -2.85, 0.45)), v(0.95, 1.5, 0.6), mm), 0.05),
    ]);
    // pickaxe, leaning on the perch
    let (a, b) = (pp(-15.2, -9.2, 0.5), pp(-8.6, -7.0, 7.4));
    let d = (b - a).unit();
    let side = d.cross(v(0.35, -1.0, 0.0)).unit();
    f.add(limb(&[a, b + d * 0.8], &vec![cfg.r_haft(0.5); 2], 3), 0.05);
    f.add(Ellipsoid(b, v(0.85, 0.85, 0.85), M3::ID), 0.05);
    f.add(
        limb(
            &[b - side * 3.6 - d * 1.3, b - side * 1.8 - d * 0.35, b, b + side * 1.8 - d * 0.35, b + side * 3.6 - d * 1.3],
            &[cfg.pick(0.32, 0.52), 0.62, 0.78, 0.62, cfg.pick(0.32, 0.52)],
            5,
        ),
        0.08,
    );
    // sack, burst at the mouth
    let s = pp(-15.2, -4.6, 1.3);
    f.apply_ops(&vec![
        add(Ellipsoid(s, v(2.6, 2.4, 1.8), M3::ID), 0.0),
        add(Ellipsoid(s + v(0.8, 0.9, 0.7), v(1.7, 1.6, 1.6), M3::ID), 0.7),
        add(limb(&[s + v(-0.4, -1.6, 0.3), s + v(-0.7, -2.3, 0.0)], &[1.15, 0.95], 3), 0.4),
        add(Ellipsoid(s + v(-1.0, -3.3, -0.3), v(2.0, 1.3, 1.05), rot(0.0, 8.0, 14.0)), 0.25),
        sub(Ellipsoid(s + v(-1.2, -4.35, 0.0), v(1.25, 0.75, 0.4), rot(0.0, 8.0, 14.0)), 0.08),
    ]);
    for i in 0..6 {
        // creases running to the neck
        let t = (-65.0 + 26.0 * i as f64).to_radians();
        f.sub(
            limb(
                &[s + v(2.55 * t.sin(), -0.2, 1.95 * t.cos()), s + v(1.35 * t.sin() - 0.4, -1.7, 1.35 * t.cos() + 0.3)],
                &[0.18, 0.26],
                3,
            ),
            0.2,
        );
    }
    for (x, y, z) in [
        (-16.2, -8.0, 0.55),
        (-14.6, -7.8, 0.6),
        (-13.6, -11.4, 0.5),
        (-15.8, -11.6, 0.5),
        (-12.0, -12.6, 0.5),
        (-4.8, -17.6, 0.5),
        (-2.6, -15.6, 0.5),
        (0.2, -18.4, 0.5),
        (3.0, -15.2, 0.5),
    ] {
        coin(f, pp(x, y, z), rng, 1.05);
    }
    f.add(
        monster::thunderbird::feather(
            cfg,
            pp(-3.6, -20.2, 0.62),
            v(1.0, 0.18, 0.02),
            v(0.0, -0.1, 1.0),
            6.6,
            0.95,
            cfg.pick(0.46, 0.55),
            0.4,
            0.7,
            0.12,
            3.0,
        ),
        0.04,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1468;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-24.6, -24.6, hh - 0.6), v(24.6, 24.6, hh + 54.0), cfg.vox(0.155));
    rock(&mut f, hh, seed);
    f.map(|_, d| d.clamp(-1.5, 1.5));
    f.blur(0.8); // weathered: no knife edges on the ledges
    f.map(|_, d| if d > 1.4 { 1000.0 } else { d });
    let (mut ops, paws, arms) = body(hh);
    // the bare body, where feather roots are found
    let mut b = Field::new(v(-9.0, -14.0, hh + 3.0), v(9.0, 16.0, hh + 34.0), cfg.vox(0.25));
    ops.extend([-1.0, 1.0].into_iter().flat_map(|sx| wing(cfg, sx, hh, &mut rng, true)));
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    fur(cfg, &mut f, &b, hh);
    if !cfg.fdm {
        rng.uniforms(0.0, 1.0, DRAWS); // the strokes used to draw from this generator too: the rest stays as it was
    }
    tail(cfg, &mut f, hh, &mut rng);
    let mut late = Vec::new();
    for sx in [-1.0, 1.0] {
        let (mut body, det) =
            wolf::paw_ops(cfg, paws[sx] + v(0.0, 0.0, 0.05), v(sx * 0.12, -1.0, 0.0), UP, 1.95, false, sx, false);
        body[0].k = 0.35;
        f.apply_ops(&body);
        late.extend(det);
    }
    f.apply_ops(&late);
    plumage(cfg, &mut f, &b, &arms, hh, &mut rng);
    foot(cfg, &mut f, arms[-1.0][2], pp(-3.9, -8.0, PERCH + 0.75), v(0.0, 0.0, -1.0), v(-0.1, -1.0, 0.0), 1.12, 48.0, 0.0);
    foot(cfg, &mut f, arms[1.0][2], pp(4.8, -14.2, 16.4), v(0.1, -0.86, -0.5), v(0.1, -0.5, 0.86), 1.12, 52.0, 0.55);
    for sx in [1.0, -1.0] {
        f.apply_ops(&wing(cfg, sx, hh, &mut rng, false));
    }
    let hc = pp(0.5, -8.0, 31.6);
    head(cfg, &mut f, hc, rot(5.0, 0.0, 16.0), 1.12, &mut rng);
    nest(cfg, &mut f, hh, &[12.4, -11.2], &mut rng);
    thief(cfg, &mut f, hh, &mut rng);
    if cfg.fdm {
        // round the knife edges a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.8);
        f.map(|_, d| d - 0.1);
    }
    f.floor(hh - 0.55);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 5.0 { r_top - 0.3 } else { rr - 0.35 })));
    f.fill_voids();
    let head_top = hc[2] + 2.3 * 1.12 - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let mut out = base;
    for q in f.to_solid()?.decompose() {
        // scree stands on the plate by itself; anything else loose is a sliver
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            out = out.union(&q);
        }
    }
    figure(fill_voids(&out)?, &[("head_top", head_top)])
}
