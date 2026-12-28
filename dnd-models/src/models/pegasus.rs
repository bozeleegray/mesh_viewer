//! Pegasus, Large, 50 mm base: the winged horse of Greek myth on Mount Helicon, rearing over the spring its hoof has
//! just struck from the rock. The Hippocrene, the "horse's spring" of the Muses, leaps after the striking hoof.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::kits::monster;
use crate::kits::monster::num::interp3;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const LEDGE: f64 = 3.0;
const W_P: [V3; 4] = [v(2.6, -2.6, 28.6), v(7.4, 1.4, 32.6), v(12.0, -0.6, 39.6), v(15.2, 1.8, 45.0)];
const W_S: [f64; 4] = [0.0, 0.3, 0.64, 1.0];
const D_S: [f64; 8] = [0.0, 0.16, 0.3, 0.48, 0.64, 0.8, 0.92, 1.0];
const D_V: [V3; 8] = [
    v(0.3, 0.8, -0.52),
    v(0.42, 0.8, -0.42),
    v(0.55, 0.78, -0.3),
    v(0.68, 0.72, -0.1),
    v(0.72, 0.66, 0.2),
    v(0.62, 0.55, 0.56),
    v(0.48, 0.42, 0.77),
    v(0.34, 0.28, 0.9),
];
const D_L: [f64; 8] = [6.5, 8.0, 9.4, 10.2, 10.8, 11.6, 11.8, 11.0];
const R_SX: [f64; 7] = [0.0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0];
const R_V: [f64; 7] = [2.3, 1.85, 1.3, 1.45, 1.15, 0.9, 0.55];
const SPRING: [f64; 2] = [-1.6, -12.6];
/// One raised wing. The feathers of both faces are laid on a blade that runs back and out from the arm.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, g: f64, rng: &mut Rng) {
    let turn = if sx > 0.0 { rot(0.0, 0.0, 0.0) } else { rot(0.0, 5.0, -4.0) }; // the wings are not a mirrored pair
    let mm = v(sx, 1.0, 1.0);
    let root = W_P[0];
    let line = spline(&W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|t| interp(t, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &W_S)).collect::<Vec<_>>();
    let at = |tt: &[V3], s: f64, ss: &[f64]| interp3(s, &ss, &tt);
    let frame_at = |s: f64| {
        let p = root + turn * (at(&line, s, &ls) - root);
        let nn = (v(0.72, -0.62, -0.3) * (1.0 - s) + v(0.52, -0.84, 0.02) * s).unit(); // outer (ventral) face
        let d = at(&D_V, s, &D_S);
        let d = (d - nn * d.dot(nn)).unit();
        (
            (p + v(0.0, 0.0, g)).zip(mm, |a, b| a * b),
            (turn * d).zip(mm, |a, b| a * b),
            (turn * nn).zip(mm, |a, b| a * b),
            interp(s, &D_S, &D_L),
        )
    };
    let fine = linspace(0.0, 1.0, 60).collect::<Vec<_>>();
    let mut ops = vec![add(
        Tube::new(
            &fine.iter().copied().map(|s| frame_at(s).0).collect::<Vec<_>>(),
            &fine.iter().map(|&s| interp(s, &R_SX, &R_V)).collect::<Vec<_>>(),
            true,
        ),
        0.7,
    )];
    let t = cfg.pick(0.42, 0.84);
    for (i, s) in [linspace(0.05, 0.62, 15).collect::<Vec<_>>(), linspace(0.66, 1.0, 10).collect::<Vec<_>>()]
        .concat()
        .iter()
        .copied()
        .enumerate()
    {
        let (p, d, nn, mut ll) = frame_at(s);
        let prim = i >= 15;
        ll *= 1.0 + rng.uniform(-0.03, 0.03);
        let side = d.cross(nn) * sx;
        ops.push(add(
            monster::thunderbird::feather(
                cfg,
                p,
                d,
                nn + side * 0.16,
                ll,
                if prim { 1.02 } else { 1.14 },
                t,
                if prim { 0.9 } else { 0.5 },
                (if prim { -0.5 } else { 0.25 }) * sx,
                0.13,
                if prim { 3.2 } else { 6.0 },
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        for (frac, off, n, w) in [(0.54, 0.42, 22, 1.0), (0.36, 0.74, 24, 0.88), (0.21, 1.0, 26, 0.78)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + (if n == 24 { 0.5 } else { 0.0 })) / n as f64;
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
                        cfg.pick(0.36, 0.57),
                        0.12,
                        0.0,
                        0.09,
                        5.0,
                    ),
                    0.04,
                ));
            }
        }
        for j in 0..30 {
            // marginal coverts rolling over the leading edge
            let s = 0.02 + 0.96 * j as f64 / 30.0;
            let (p, d, nn, _ll) = frame_at(s);
            let r = interp(s, &R_SX, &R_V);
            for [u, l] in [[0.93_f64, 1.6], [0.62, 1.7], [0.2, 1.8], [-0.25, 1.8]] {
                let o = (nn * face * (1.0 - u * u).sqrt() - d * u).unit();
                ops.push(add(
                    monster::thunderbird::feather(
                        cfg,
                        p + o * (r + 0.02) - d * 0.3,
                        d + o * 0.12,
                        o,
                        l,
                        0.78,
                        cfg.pick(0.32, 0.55),
                        cfg.pick(0.1, 0.0),
                        0.0,
                        0.06,
                        3.5,
                    ),
                    0.03,
                ));
            }
        }
    }
    f.apply_ops(&ops);
}

/// Hoof with its sole centre at `sole`; ax points up the pastern, front to the toe.
fn hoof(sole: V3, ax: V3, front: V3, r: f64) -> (impl Prim, M3) {
    let ax = ax.unit();
    let front = (front - ax * front.dot(ax)).unit();
    let mm = M3([front.cross(ax), front, ax]);
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - sole[0], p[1] - sole[1], p[2] - sole[2]);
        let V3([x, y, z]) = mm.inv(v(dx, dy, dz));
        let q = (z / (1.75 * r)).clamp(0.0, 1.0);
        let y = y + q * (0.42 * r); // the wall slopes back from the toe
        let rad = (1.18 - q * 0.32) * r + (1.0 - (q - 0.93).abs() / 0.12).clamp(0.0, 1.0) * (0.09 * r);
        smax((x * (x) + (y * 0.94).powi(2)).sqrt() - rad, (-z).max(z - (1.75 * r)), 0.16) * 0.9
    };
    (Func(fn_, sole - V3::splat(2.2 * r), sole + V3::splat(2.2 * r)), mm)
}

/// Where the hair and the spring meet the horse.
struct Horse {
    /// Frame of the head.
    poll: V3,
    side: V3,
    fwd: V3,
    up: V3,
    crest: Vec<V3>,
    /// Fetlock and direction down the pastern of each leg.
    hooves: Vec<(V3, V3)>,
    dock: V3,
    strike: V3,
}

/// The horse without its hair. Returns the points the hair hangs from.
fn horse(cfg: &Cfg, f: &mut Field, g: f64) -> Horse {
    let ss = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let mut ops = Vec::new();
    let ee = |ops: &mut Vec<Op>, c: V3, r: V3, rr: M3, k: f64| ops.push(add(Ellipsoid(c, r, rr), k));
    let (hip, sh) = (ss(0.0, 5.6, 16.4), ss(0.0, -4.2, 26.8));
    let ax = (sh - hip).unit();
    let xx = v(1.0, 0.0, 0.0);
    let dor = xx.cross(ax);
    let dor = if dor[2] > 0.0 { dor } else { -dor };
    let bm = M3([xx, dor, ax]);
    let mid = (hip + sh) / 2.0;
    let bb = |x: f64, d: f64, a: f64| mid + xx * x + dor * d + ax * a;
    // trunk
    ee(&mut ops, bb(0.0, -0.1, 0.8), v(4.35, 4.7, 7.6), bm, 0.0);
    ee(&mut ops, bb(0.0, -0.5, 6.0), v(3.9, 4.9, 4.4), bm, 1.6); // chest
    ee(&mut ops, bb(0.0, 0.5, -6.0), v(4.3, 4.5, 4.9), bm, 1.6); // quarters
    ee(&mut ops, bb(0.0, 3.6, -7.0), v(2.9, 1.7, 3.4), bm, 1.0); // croup
    ee(&mut ops, bb(0.0, 4.0, 5.2), v(1.7, 1.7, 3.8), bm, 1.4); // withers
    for sx in [-1.0, 1.0] {
        ee(&mut ops, bb(sx * 1.35, -2.2, 8.6), v(1.75, 3.0, 1.9), bm, 0.8); // breast, parted down the middle
        // shoulder blade
        ops.push(add(limb(&[bb(sx * 2.0, 3.4, 5.0), bb(sx * 3.5, 0.6, 6.6), bb(sx * 3.0, -2.6, 8.4)], &[1.4, 1.9, 1.5], 6), 0.7));
        ee(&mut ops, bb(sx * 3.3, -2.4, 5.4), v(1.35, 2.5, 1.9), bm * rot(0.0, 0.0, 0.0), 0.6); // triceps
        ee(&mut ops, bb(sx * 2.6, 2.4, -2.6), v(1.5, 1.7, 3.6), bm, 0.9); // loin
        ee(&mut ops, bb(sx * 3.5, 1.4, -5.6), v(1.6, 2.4, 2.6), bm, 0.7); // gluteal
    }
    for sx in [-1.0, 1.0] {
        // a trace of ribs behind the girth
        for a in [2.4, 1.0, -0.4, -1.8] {
            ops.push(sub(
                limb(&[bb(sx * 4.45, 1.6, a), bb(sx * 4.75, -0.6, a - 0.3), bb(sx * 4.2, -2.8, a - 1.0)], &[0.22, 0.3, 0.2], 6),
                0.5,
            ));
        }
    }
    // hind legs: both planted, the right one half a step ahead
    let (mut hooves, mut horn) = (Vec::new(), Vec::new());
    for [sx, dy] in [[1.0, 0.9], [-1.0, -0.9]] {
        let x = sx * 2.9;
        let (hj, st, hk) = (ss(x * 1.0, 5.6, 16.0), ss(sx * 3.5, 2.3 + dy * 0.4, 12.6), ss(x, 7.6 + dy, 7.9));
        let (fl, so) = (ss(x, 6.0 + dy, 2.5), ss(x, 5.0 + dy, 0.0));
        // thigh fold of the flank hamstrings gaskin Achilles tendon flexor tendon
        ops.push(add(limb(&[hj, (hj + st) / 2.0 + v(sx * 0.3, 0.6, 0.0), st], &[3.4, 2.7, 1.65], 6), 1.1));
        ops.push(add(
            limb(&[st + v(0.0, 0.2, 0.3), ss(sx * 3.0, 0.4, 15.6), ss(sx * 2.4, -1.0, 18.6)], &[1.3, 1.2, 1.0], 6),
            1.3,
        ));
        ops.push(add(limb(&[hj + v(0.0, 2.0, -0.4), ss(x, 7.2, 12.6), ss(x, 6.6 + dy * 0.7, 9.8)], &[2.2, 1.8, 0.95], 6), 0.6));
        ops.push(add(limb(&[st, st * 0.6 + hk * 0.4, hk], &[1.6, 1.6, 0.95], 6), 0.6));
        ops.push(add(limb(&[ss(x, 7.0 + dy * 0.7, 10.6), hk + v(0.0, 1.05, 0.55)], &[0.7, 0.62], 6), 0.25));
        ops.push(add(Ellipsoid(hk + v(0.0, 0.25, 0.1), v(1.0, 1.3, 1.2), M3::ID), 0.3));
        ops.push(add(limb(&[hk, fl], &[0.86, 0.72], 6), 0.3));
        ops.push(add(limb(&[hk + v(0.0, 0.9, -0.6), fl + v(0.0, 0.7, 0.6)], &[0.45, 0.42], 6), 0.15));
        ops.push(add(Sphere(fl, 0.98), 0.25));
        ops.push(add(limb(&[fl, so + v(0.0, 0.35, 1.3)], &[0.82, 0.86], 6), 0.2));
        let (hf, _) = hoof(so, v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), 1.25);
        horn.push(hf);
        hooves.push((fl, v(0.0, 0.15, -1.0)));
        ee(&mut ops, st + v(sx * 0.1, -0.5, 0.2), v(0.95, 0.9, 1.2), M3::ID, 0.6); // kneecap
    }
    // forelegs: left folded, right striking down at the spring
    let legs = Pair([
        [v(-2.6, -13.2, 22.6), v(-2.5, -15.7, 18.6), v(-2.4, -16.4, 16.1), v(0.0, -1.0, 0.1)],
        [v(2.6, -13.4, 26.8), v(2.5, -12.3, 22.0), v(2.5, -10.7, 20.3), v(0.0, -0.55, -0.85)],
    ]);
    for sx in [1.0, -1.0] {
        let [kn, fl, so, fr] = legs[sx];
        let (el, kn, fl, so) =
            (bb(sx * 2.7, -4.2, 5.4), ss(kn[0], kn[1], kn[2]), ss(fl[0], fl[1], fl[2]), ss(so[0], so[1], so[2]));
        let d = (kn - el).unit();
        let out = v(sx * 1.0, 0.0, 0.0);
        // forearm extensor
        ops.push(add(limb(&[el, el + (kn - el) * 0.35, kn], &[1.75, 1.6, 0.98], 6), 0.7));
        ops.push(add(
            limb(&[el + out * 0.5, el + (kn - el) * 0.4 + out * 0.45, el + (kn - el) * 0.8], &[0.9, 0.95, 0.6], 6),
            0.3,
        ));
        ops.push(add(Ellipsoid(kn, v(1.02, 1.08, 1.12), M3::ID), 0.25));
        ops.push(add(limb(&[kn, fl], &[0.82, 0.7], 6), 0.25));
        ops.push(add(Sphere(fl, 0.95), 0.25));
        ops.push(add(limb(&[fl, fl + (so - fl) * 0.45], &[0.8, 0.86], 6), 0.2));
        let back = -xx.cross((fl - kn).unit());
        let back = if back.dot(d) < 0.0 { back } else { -back };
        ops.push(add(limb(&[kn + back * 0.7 + (fl - kn) * 0.12, fl + back * 0.65 - (fl - kn) * 0.1], &[0.42, 0.42], 6), 0.15));
        let (hf, _) = hoof(so, fl - so, fr, 1.2);
        horn.push(hf);
        hooves.push((fl, (so - fl).unit()));
    }
    // neck, arched and turning to its left
    let poll = ss(1.0, -9.6, 39.2);
    let crest = vec![bb(0.0, 4.6, 6.0), ss(0.0, -4.6, 34.2), ss(0.4, -6.2, 38.0), poll + v(0.0, 1.0, 1.0)];
    let under = vec![bb(0.0, -2.4, 9.0), ss(0.0, -10.4, 30.6), ss(0.5, -10.6, 34.0), poll + v(0.1, -0.9, -2.8)];
    let (cc, uu) = (spline(&crest, 7), spline(&under, 7));
    let tt = linspace(0.0, 1.0, cc.len()).collect::<Vec<_>>();
    for i in (0..cc.len()).step_by(2) {
        let (c, a) = ((cc[i] + uu[i]) / 2.0, cc[i] - uu[i]);
        let r = a.len() / 2.0;
        let a = a.unit();
        ee(&mut ops, c, v(2.5 - 0.95 * tt[i], r, 1.9), M3([a.cross(xx.cross(a)).unit(), a, xx.cross(a).unit()]), 0.9);
    }
    for sx in [-1.0, 1.0] {
        // the strap muscle down the side of the neck
        ops.push(add(
            limb(
                &[
                    poll + v(sx * 1.1, 0.4, -1.8),
                    ss(sx * 1.6 + 0.3, -8.6, 33.8),
                    ss(sx * 1.9, -8.8, 30.0),
                    bb(sx * 1.6, -1.6, 9.4),
                ],
                &[0.8, 0.85, 0.95, 0.9],
                6,
            ),
            0.45,
        ));
    }
    // head
    let ll = 9.0;
    let fwd = v(0.32, -0.62, -0.74).unit();
    let side = fwd.cross(v(0.0, 0.0, 1.0)).unit();
    let side = if side[0] > 0.0 { side } else { -side };
    let up = fwd.cross(side);
    let up = if up[1] < 0.0 || up[2] > 0.0 { up } else { -up };
    let h_r = M3([side, -fwd, up]);
    let pp = |t: f64, x: f64, z: f64| poll + fwd * ll * t + side * x + up * z;
    let jaw = rot(7.0, 0.0, 0.0); // the lower jaw drops about the cheek
    let jt = |t: f64, x: f64, z: f64| pp(0.2, 0.0, -1.2) + h_r * (jaw * v(x, -(t - 0.2) * ll, z + 1.2));
    ee(&mut ops, pp(0.12, 0.0, 0.0), v(1.75, 1.95, 1.65), h_r, 0.7);
    // the mouth ends in front of the cheek
    ops.push(add(
        limb(&[pp(0.12, 0.0, 0.55), pp(0.45, 0.0, 0.55), pp(0.74, 0.0, 0.18), pp(0.92, 0.0, -0.05)], &[1.55, 1.3, 1.12, 1.12], 6),
        0.5,
    ));
    ops.push(add(limb(&[jt(0.3, 0.0, -1.6), jt(0.6, 0.0, -1.4), jt(0.86, 0.0, -1.2)], &[1.25, 0.95, 0.82], 6), 0.35));
    ops.push(add(Ellipsoid(jt(0.92, 0.0, -1.2), v(0.92, 0.85, 0.76), h_r), 0.2));
    ops.push(add(limb(&[pp(0.3, 0.0, -0.6), pp(0.6, 0.0, -0.75)], &[1.2, 0.72], 6), 0.3));
    for sx in [-1.0, 1.0] {
        // cheek facial crest brow eye nostril
        ops.push(add(Ellipsoid(pp(0.25, sx * 0.95, -1.05), v(0.85, 1.9, 1.75), h_r), 0.3));
        ops.push(add(limb(&[pp(0.28, sx * 1.25, 0.05), pp(0.55, sx * 0.98, -0.1)], &[0.42, 0.28], 6), 0.2));
        ops.push(add(
            limb(&[pp(0.13, sx * 1.35, 1.15), pp(0.21, sx * 1.5, 1.2), pp(0.31, sx * 1.35, 0.85)], &[0.38, 0.4, 0.3], 6),
            0.15,
        ));
        ops.push(add(Ellipsoid(pp(0.225, sx * 1.56, 0.42), v(0.46, 0.64, 0.52), h_r), 0.05));
        ops.push(add(Ellipsoid(pp(0.9, sx * 0.62, 0.2), v(0.55, 0.75, 0.7), h_r), 0.2));
        ops.push(sub(Ellipsoid(pp(0.92, sx * 1.12, 0.3), v(0.36, 0.42, 0.34), h_r * rot(25.0, 0.0, 0.0)), 0.1));
        let er = h_r * rot(-34.0, sx * 12.0, sx * 24.0); // ears pricked and cupped
        let (ec, t) = (pp(-0.13, sx * 1.0, 2.1), cfg.pick(0.46, 0.62));
        ops.push(add(Ellipsoid(ec, v(0.78, t, 1.9), er), 0.25));
        ops.push(sub(Ellipsoid(ec + er * v(0.0, -t, 0.15), v(0.42, t * 0.75, 1.15), er), 0.08));
    }
    f.apply_ops(&ops);
    for hf in horn {
        f.add(hf, 0.06);
    }
    Horse { poll, side, fwd, up, crest: cc, hooves, dock: bb(0.0, 3.2, -10.0), strike: legs[-1.0][2] + v(0.0, 0.0, g) }
}

fn lock(cfg: &Cfg, pts: &[V3], r: f64, tip: f64, belly: f64, n: usize) -> impl Prim + 'static {
    let cfg = *cfg;
    let qq = spline(pts, n);
    let t = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    let rr = t
        .iter()
        .copied()
        .map(|tt| (r * (0.85 + belly * (PI * tt).sin()) * (1.0 - tt.powi(3)) + tip * tt.powi(3)).max(cfg.pick(0.31, 0.6)))
        .collect::<Vec<_>>();
    Tube::new(&qq, &rr, true)
}

fn hair(cfg: &Cfg, f: &mut Field, info: &Horse, _g: f64, rng: &mut Rng) {
    let crest = &info.crest;
    let on = |t: f64, x: f64, z: f64| info.poll + info.fwd * 9.0 * t + info.side * x + info.up * z;
    // mane: locks rise off the crest and stream back and to either side
    let n = crest.len();
    for j in 0..22 {
        let t = j as f64 / 21.0;
        let q = t * (n as f64 - 1.0);
        let i = (q as usize).min(n - 2);
        let root = crest[i] + (crest[i + 1] - crest[i]) * (q - i as f64);
        let tt = (crest[i + 1] - crest[i]).unit();
        let out = v(1.0, 0.0, 0.0).cross(tt).unit();
        let out = if out[1] > 0.0 { out } else { -out };
        for (m, sx) in [-1.0, 0.0, 1.0].into_iter().enumerate() {
            let ln =
                (4.4 + 2.8 * (PI * (0.15 + 0.7 * t)).sin()) * rng.uniform(0.85, 1.12) * (if sx == 0.0 { 1.12 } else { 0.95 });
            let w = rng.uniform(0.35, 0.8) * (if (j + m) % 2 == 1 { 1.0 } else { -1.0 });
            let flow = v(sx * 0.38, 1.0, -0.42 + 0.35 * t).unit();
            let wav = flow.cross(v(1.0, 0.0, 0.0)).unit();
            let a = root + v(sx * 0.55, 0.0, 0.0) - out * 0.5;
            f.add(
                lock(
                    cfg,
                    &[
                        a,
                        a + out * 1.3 + flow * 0.5,
                        a + out * 1.5 + flow * ln * 0.45 + wav * w,
                        a + out * 1.2 + flow * ln * 0.75 - wav * w * 0.8,
                        a + out * 1.3 + flow * ln + wav * w * 0.9,
                    ],
                    0.62,
                    0.3,
                    0.25,
                    6,
                ),
                0.14,
            );
        }
    }
    for (j, x) in [-0.8, -0.3, 0.3, 0.8].into_iter().enumerate() {
        // forelock blown back between the ears and over the brow
        let a = on(-0.02, x * 0.8, 1.5);
        f.add(
            lock(
                cfg,
                &[a, on(0.1, x, 2.2), on(0.24, x * 1.3, 1.9), on(0.36 + 0.05 * (j % 2) as f64, x * 1.5 + 0.2, 2.0)],
                0.52,
                0.3,
                0.25,
                6,
            ),
            0.15,
        );
    }
    // tail: carried high, then falling in a long plume to the rock
    let dock = info.dock;
    for j in 0..26 {
        let a = 2.0 * PI * j as f64 * 0.382;
        let r = ((j as f64 + 0.5) / 26.0).sqrt();
        let (u, vv) = (r * a.cos(), r * a.sin()); // place in the plume's section
        let w = 0.5 * (2.1 * j as f64).sin();
        let ll = if j % 4 > 0 { rng.uniform(0.9, 1.0) } else { 1.0 };
        let pts = vec![
            dock + v(u * 0.5, -0.8, vv * 0.5),
            dock + v(u * 0.9, 1.7, 1.2 + vv * 0.8),
            dock + v(u * 1.7 + 0.2, 4.6 + vv * 1.3, 0.0 + vv * 0.7),
            dock + v(u * 2.4 + 0.9 + w, 6.4 + vv * 1.9, -4.4),
            dock + v(u * 2.4 + 0.4 - w, 6.0 + vv * 2.0, -9.0),
            dock + v(u * 2.5 + 1.2 + w, 5.6 + vv * 1.8, -13.6 * ll),
            dock + v(u * 3.0 + 2.6, 6.4 + vv * 2.0, -19.6 * ll),
        ];
        f.add(lock(cfg, &pts, 0.8, 0.3, 0.3, 10), 0.16);
    }
    // solid core, so no hollows are sealed between the locks
    f.add(
        limb(
            &[
                dock + v(0.0, 1.5, 0.8),
                dock + v(0.2, 4.6, -0.4),
                dock + v(0.9, 6.4, -4.4),
                dock + v(0.5, 6.0, -9.0),
                dock + v(1.4, 5.8, -14.0),
                dock + v(2.4, 6.3, -18.6),
            ],
            &[1.0, 1.5, 1.9, 1.9, 1.7, 1.5],
            6,
        ),
        0.2,
    );
    // feathering at the fetlocks
    for &(fl, dn) in &info.hooves {
        let s = v(1.0, 0.0, 0.0);
        let bk = s.cross(dn).unit();
        let bk = if bk[1] > 0.0 { bk } else { -bk };
        for j in 0..7 {
            let a = (-96.0 + 32.0 * j as f64).to_radians();
            let o = bk * a.cos() + s * a.sin();
            f.add(
                lock(
                    cfg,
                    &[fl + o * 0.55 - dn * 0.6, fl + o * 0.95 + dn * 0.4, fl + o * 1.12 + dn * (1.35 + 0.3 * (j % 2) as f64)],
                    0.44,
                    0.3,
                    0.25,
                    4,
                ),
                0.14,
            );
        }
    }
}

fn rock(f: &mut Field, hh: f64, seed: u64) -> Result<()> {
    let mut rng = Rng::new(seed);
    for (i, [x, y, r, h, lx, ly]) in [
        [0.0, 6.4, 6.6, LEDGE + 0.2, 0.0, 0.0],
        [7.6, 9.2, 4.0, 2.6, -5.0, 8.0],
        [-7.6, 8.4, 4.2, 3.4, -4.0, -7.0],
        [0.5, 14.6, 5.0, 2.4, -6.0, 0.0],
        [-3.4, 0.4, 3.6, 2.4, 5.0, -4.0],
        [4.0, -0.4, 3.6, 2.0, 6.0, 5.0],
        [-5.6, -9.6, 2.6, 4.2, -5.0, -12.0],
        [2.6, -9.4, 2.4, 3.4, -6.0, 12.0],
        [-1.6, -8.2, 2.4, 4.4, -8.0, 0.0],
        [-13.4, 4.4, 2.8, 2.0, 2.0, -10.0],
        [13.6, 5.0, 2.6, 1.6, 0.0, 10.0],
        [15.6, -1.4, 2.5, 3.6, 4.0, 0.0],
    ]
    .into_iter()
    .enumerate()
    {
        f.add(
            monster::thunderbird::shard(
                &[x, y],
                hh,
                r,
                h,
                &[lx, ly],
                seed + (7 * i) as u64,
                5 + i % 3,
                if i == 0 { 0.02 } else { 0.22 },
            ),
            0.08,
        );
    }
    f.add(monster::thunderbird::shard(&[-13.0, -4.2], hh, 4.0, 2.3, &[0.0, 0.0], seed + 91, 7, 0.02), 0.05);
    let top = f.surface_point(v(-13.0, -4.2, hh - 0.3), v(0.0, 0.0, 1.0), 6.0).ok_or("no slab under the print")?[2];
    let shoe = move |p: V3| {
        // the print of a hoof: a crescent sunk in the slab, open behind
        let (x, y) = (p[0] + 13.0, p[1] + 4.4);
        let a = x.abs().atan2(-y);
        let ring = (x.hypot(y * 0.9) - 1.75).abs() - (0.62 - 0.22 * (a / 2.4).clamp(0.0, 1.0));
        smax(smax(ring, (a - 2.35) * 1.6, 0.2), top - 0.75 - p[2], 0.1) * 0.85
    };
    f.sub(Func(shoe, v(-16.0, -7.4, top - 1.0), v(-10.0, -1.4, top + 1.0)), 0.12);
    for _ in 0..18 {
        let (a, rr) = (rng.uniform(-0.3, PI + 0.3), rng.uniform(13.5, 21.5));
        let s = rng.uniform(0.5, 1.2);
        f.add(
            monster::thunderbird::shard(
                &[rr * a.cos(), rr * a.sin()],
                hh - 0.1,
                s,
                s * rng.uniform(0.8, 1.2),
                &[rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0)],
                rng.integers(0, 1000000) as u64,
                5,
                0.25,
            ),
            0.05,
        );
    }
    Ok(())
}

fn water(cfg: &Cfg, f: &mut Field, hh: f64, r_top: f64, hoof: V3, _rng: &mut Rng, seed: u64) {
    let n2 = Noise2::new(3.4, seed);
    let c = SPRING;
    let pool = move |p: V3| {
        // rippled sheet round the spring, running out to the front rim
        let r = (p[0] - c[0]).hypot(p[1] - c[1]);
        let edge = ((p[0] - 0.5) * 0.8).hypot(p[1] + 15.0) - 11.6 + 1.3 * n2.at(p[0], p[1]);
        let top = hh + 0.75 + 0.2 * (2.5 * r).sin() * (1.25 - r / 16.0).clamp(0.25, 1.0) + 0.05 * n2.at(p[0] * 2.0, p[1] * 2.0);
        smax(smax(p[2] - top, edge * 0.8, 0.5), p[0].hypot(p[1]) - (r_top - 0.25), 0.3) * 0.85
    };
    f.add(Func(pool, v(-20.0, -24.0, hh - 1.0), v(20.0, 0.0, hh + 1.4)), 0.12);
    let (a, b) = (v(c[0], c[1], hh + 0.2), hoof + v(0.0, 0.1, 0.3));
    let w = b - a;
    let span = w[2];
    let surge = move |p: V3| {
        // one body of water, wide where it breaks out, drawn thin, swelling under the hoof
        let t = ((p[2] - a[2]) / span).clamp(0.0, 1.0);
        let (x, y) = (p[0] - a[0] - w[0] * t.powf(1.4), p[1] - a[1] - w[1] * t.powf(1.4));
        let (r, an) = (x.hypot(y), y.atan2(x));
        let rad = 1.15 + 2.9 * (1.0 - t).powf(3.2) + 0.55 * ((t - 0.7) / 0.3).clamp(0.0, 1.0).powi(2);
        // sharp furrows between rounded cords
        let flute = (2.5 * an + 5.0 * t + 0.6 * (2.0 * an + 9.0 * t).sin()).sin().abs();
        smax(r - rad * (0.76 + 0.34 * flute.powf(0.7)), (a[2] - 1.0 - p[2]).max(p[2] - b[2]), 0.3) * 0.7
    };
    f.add(Func(surge, v(a[0] - 5.0, b[1] - 3.0, hh - 0.5), v(a[0] + 5.0, a[1] + 5.0, b[2] + 0.3)), 0.35);
    let th = cfg.pick(0.36, 0.66);
    let mut crown = |o: V3, r0: f64, flare: f64, hgt: f64, n: f64, ph: f64, amp: f64| {
        let lobe = |an: f64| 0.5 + 0.5 * (n * an + ph + 0.5 * (2.0 * an + ph).sin()).cos();
        let rim = |an: f64| hgt * (1.0 + 0.16 * (an + ph).sin()) + amp * lobe(an).powf(1.6);
        let fn_ = move |p: V3| {
            let (x, y, z) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
            let an = y.atan2(x);
            let q = (z / hgt).clamp(0.0, 2.0);
            let wall = (x.hypot(y) - (r0 + flare * q.powf(1.5)) - 0.12 * (n * an + ph).cos()).abs() * 0.8
                - th * (1.35 - 0.3 * q.min(1.0));
            smax(wall, (-z - 0.6).max(z - rim(an)), 0.3) * 0.8
        };
        let e = r0 + flare * 2.9 + 1.0;
        f.add(Func(fn_, o - v(e, e, 0.6), o + v(e, e, (hgt + amp) * 1.2 + 0.3)), 0.3);
        for an in linspace(0.0, 2.0 * PI, 720 + 1).take(720) {
            let (l0, l1, l2) = (lobe(an - 0.0088), lobe(an), lobe(an + 0.0088));
            if l1 > l0 && l1 >= l2 {
                let z = rim(an);
                let rr = r0 + flare * (z / hgt).powf(1.5) + 0.12;
                f.add(Sphere(o + v(an.cos() * rr, an.sin() * rr, z - 0.1), cfg.pick(0.56, 0.68)), 0.25);
            }
        }
    };
    crown(a + v(0.0, 0.0, 0.3), 4.5, 1.0, 1.7, 9.0, 0.4, 1.5);
    crown(a + v(0.0, 0.0, 0.4), 2.7, 0.8, 3.4, 6.0, 1.9, 1.7);
    crown(b - v(0.0, 0.0, 2.0), 1.15, 1.15, 1.7, 7.0, 0.9, 1.1);
}

/// The Muses' lyre: tortoiseshell body, horn arms, crossbar and strings.
fn lyre(cfg: &Cfg, f: &mut Field, _hh: f64, o: V3, rr: M3) {
    let ww = |x: f64, y: f64, z: f64| o + rr * v(x, y, z);
    f.add(Ellipsoid(ww(0.0, 0.1, 1.7), v(1.95, 0.95, 1.75), rr), 0.1);
    for sx in [-1.0, 1.0] {
        f.add(
            limb(
                &[
                    ww(sx * 1.2, 0.0, 2.6),
                    ww(sx * 2.15, 0.0, 4.3),
                    ww(sx * 1.75, 0.0, 6.0),
                    ww(sx * 1.45, 0.0, 7.0),
                    ww(sx * 1.9, 0.0, 7.9),
                ],
                &[0.62, 0.58, 0.5, 0.5, cfg.pick(0.45, 0.55)],
                6,
            ),
            0.1,
        );
    }
    f.add(limb(&[ww(-2.2, 0.0, 6.7), ww(2.2, 0.0, 6.7)], &[0.46, 0.46], 6), 0.05);
    let n = cfg.pick(4.0, 3.0);
    for j in 0..n as usize {
        // strings
        let x = (j as f64 - (n as f64 - 1.0) / 2.0) * cfg.pick(0.55, 0.8);
        f.add(limb(&[ww(x, -0.55, 1.7), ww(x * 1.05, 0.0, 6.7)], &vec![cfg.r_feature(0.25); 2], 2), 0.02);
    }
    f.add(Cuboid(ww(0.0, -0.85, 1.7), v(1.1, 0.35, 0.3), 0.1, rr), 0.05); // bridge
}

fn laurel(cfg: &Cfg, f: &mut Field, pts: &[V3], _rng: &mut Rng) {
    let qq = spline(pts, 5);
    f.add(Tube::new(&qq, &vec![cfg.r_feature(0.34); qq.len()], true), 0.05);
    for i in (1..qq.len()).step_by(3) {
        let tt = (qq[i] - qq[i - 1]).unit();
        for sx in [-1.0, 1.0] {
            let s = tt.cross(v(0.0, 0.0, 1.0)).unit() * sx;
            f.add(
                monster::thunderbird::feather(
                    cfg,
                    qq[i],
                    tt * 1.0 + s * 0.75 + v(0.0, 0.0, 0.3),
                    v(0.0, 0.0, 1.0),
                    2.7,
                    0.72,
                    cfg.pick(0.32, 0.62),
                    0.15,
                    0.0,
                    0.0,
                    2.2,
                ),
                0.05,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1543;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let g = hh + LEDGE;
    let mut f = Field::new(v(-24.6, -24.6, hh - 0.6), v(24.6, 24.6, hh + 62.0), cfg.vox(0.155));
    rock(&mut f, hh, seed)?;
    let info = horse(cfg, &mut f, g);
    wing(cfg, &mut f, 1.0, g, &mut rng);
    wing(cfg, &mut f, -1.0, g, &mut rng);
    hair(cfg, &mut f, &info, g, &mut rng);
    water(cfg, &mut f, hh, r_top, info.strike, &mut rng, seed);
    lyre(cfg, &mut f, hh, v(14.0, -4.6, hh + 0.2), rot(-14.0, 6.0, 38.0));
    laurel(
        cfg,
        &mut f,
        &[v(9.6, -7.4, hh + 0.9), v(12.4, -8.6, hh + 1.1), v(15.4, -8.8, hh + 1.0), v(18.2, -7.6, hh + 0.9)],
        &mut rng,
    );
    f.floor(hh - 0.55);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 1.6 { r_top - 0.2 } else { rr - 0.35 })));
    f.fill_voids();
    let head_top = info.poll[2] + 1.6 - hh;
    let m = f.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let m = base.union(&m);
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
