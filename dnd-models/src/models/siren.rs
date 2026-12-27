//! Siren, Medium, 25 mm base: the singer of Greek myth, a woman to the waist and a bird below, as the sirens of Attic
//! grave monuments show her. She stands on a reef over the ship that her song has just wrecked, head thrown back,
//! playing a tortoiseshell lyre.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{interp3, sign, sorted};
use crate::kits::monster::{parts, thunderbird};
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const ARM: [&[f64]; 2] = [&[0.0, 0.12, 0.32, 0.5, 0.66, 0.82, 1.0], &[1.05, 0.95, 0.75, 0.72, 0.7, 0.56, 0.42]];
const D_L: &[f64] = &[4.0, 5.4, 6.4, 6.0, 5.2, 5.0, 4.9];
const D_S: &[f64] = &[0.0, 0.2, 0.42, 0.66, 0.78, 0.9, 1.0];
const D_V: &[V3] = &[
    v(0.12, 0.35, -1.0),
    v(0.22, 0.25, -1.0),
    v(0.38, 0.15, -0.92),
    v(0.68, 0.1, -0.7),
    v(0.9, 0.1, -0.15),
    v(0.8, 0.1, 0.5),
    v(0.5, 0.1, 0.9),
];
const REEF: [[f64; 6]; 7] = [
    [-0.2, 0.6, 3.9, 5.7, 0.0, 0.0],
    [3.6, 2.6, 2.8, 4.0, -5.0, 8.0],
    [-3.6, 3.4, 2.6, 3.6, -6.0, -8.0],
    [0.3, 6.9, 2.9, 5.5, -5.0, 2.0],
    [3.9, -2.6, 2.9, 2.7, 8.0, 4.0],
    [-2.6, -3.0, 1.7, 2.2, 12.0, -8.0],
    [6.8, 5.6, 1.5, 1.9, -8.0, 12.0],
];
const W_P: &[V3] = &[v(1.2, 0.7, 15.6), v(3.9, 2.6, 17.0), v(6.0, 1.9, 20.6), v(7.6, 2.3, 23.4)];
const W_S: &[f64] = &[0.0, 0.32, 0.66, 1.0];

/// Swell that runs in from the front left, and foam piled round the reef.
fn sea(f: &mut Field, top: f64, rm: f64, seed: u64) {
    let (n1, n2) = (Arc::new(Noise2::new(2.6, seed)), Arc::new(Noise2::new(0.95, seed + 1)));
    let func_ = |p: V3| {
        let s = (0.75 * p[0] + 0.66 * p[1]) / 3.1 + 0.33 * n1.at(p[0], p[1]);
        let s = s - s.floor();
        let crest = (if s < 0.72 { (s / 0.72).powf(2.2) } else { ((1.0 - s) / 0.28).powf(1.0) }) * 0.9; // slow rise, steep lee
        let d = REEF.iter().map(|c| (p[0] - c[0]).hypot(p[1] - c[1]) - c[2]).fold(f64::INFINITY, f64::min);
        let foam = (-((d - 0.55) / 0.75).powi(2)).exp();
        let h =
            0.3 + 0.75 * crest * (1.0 - 0.6 * foam) + foam * (0.65 + 0.5 * n2.at(p[0] * 1.3, p[1] * 1.3).abs()) + 0.12 * n2.at(p[0], p[1]);
        let r = p[0].hypot(p[1]);
        let t = ((rm - 1.15 - r) / 2.0).clamp(0.0, 1.0);
        let h = -0.12 + (h + 0.12) * t * t * (3.0 - 2.0 * t);
        (p[2] - top - h) * 0.7
    };
    f.add(Func(func_, v(-rm, -rm, top - 0.6), v(rm, rm, top + 2.4)), 0.12);
}

/// The bow of a galley, going down stern first: lapped planks, a wale, a painted eye, and a curled stem post.
fn bow(f: &mut Field, h: f64, cfg: &Cfg) {
    let m = rot(0.0, 0.0, 28.0) * rot(-24.0, 0.0, 0.0) * rot(0.0, -14.0, 0.0);
    let o = v(-6.5, -3.9, h + 0.9);
    let (b, hh, l) = (2.45, 3.9, 5.6); // half beam, depth of side, length to the stem
    let th = cfg.pick(0.5, 0.68);
    let func_ = |p: V3| {
        let (dx, dy, dz) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let u = dx * m.0[0][0] + dy * m.0[0][1] + dz * m.0[0][2];
        let vv = dx * m.0[1][0] + dy * m.0[1][1] + dz * m.0[1][2];
        let z = dx * m.0[2][0] + dy * m.0[2][1] + dz * m.0[2][2];
        let vv = -vv + 1.6; // forward along -Y
        let q = (vv / l).clamp(0.0, 1.0);
        let up = ((z + 1.2) / hh).clamp(0.0, 1.0);
        let w = b * (1.0 - q.powf(1.9)).clamp(0.0, 1.0).sqrt() * (0.35 + 0.65 * up.sqrt());
        let s = (z + 1.2) / 0.82;
        let s = s - s.floor();
        let lap =
            0.17 * (if s < 0.75 { 1.0 - s / 0.75 } else { (s - 0.75) / 0.25 }) + 0.2 * (1.0 - (z - hh + 1.45).abs() / 0.26).clamp(0.0, 1.0);
        let au = u.abs();
        let d = au - w - lap;
        let shell = d.max(w - 2.0 * th - au);
        let solid = if z < -0.1 { d } else { shell };
        let torn = 0.55 * (z * 4.1).sin() + 0.35 * (z * 9.3 + 1.0 + 2.0 * sign(u)).sin(); // the break
        solid.max(vv - l).max((-(vv + torn)).max((z - (hh - 1.2) - 0.35 * q).max(-z - 1.3))) * 0.62
    };
    let ww = |u: f64, vv: f64, z: f64| o + m * v(u, 1.6 - vv, z);
    f.add(Func(func_, o - V3::splat(6.2), o + V3::splat(6.2)), 0.05);
    f.add(
        limb(
            &[
                ww(0.0, 4.4, -1.4),
                ww(0.0, 5.1, 0.2),
                ww(0.0, 5.3, 2.0),
                ww(0.0, 5.5, 3.3),
                ww(0.0, 5.1, 4.5),
                ww(0.0, 4.2, 4.9),
                ww(0.0, 3.5, 4.3),
                ww(0.0, 3.9, 3.7),
            ],
            &[0.5, 0.52, 0.5, 0.48, 0.46, 0.44, 0.42, 0.46],
            6,
        ),
        0.12,
    ); // stem post curling back over the deck
    f.add(limb(&[ww(-1.5, 2.4, 1.75), ww(1.5, 2.4, 1.75)], &[0.42, 0.42], 2), 0.08); // deck beam
    for sg in [-1.0, 1.0] {
        // eye
        let (q, z) = (3.1 / l, 1.0);
        let w = b * (1.0 - q.powf(1.9)).sqrt() * (0.35 + 0.65 * ((z + 1.2) / hh).sqrt()) + 0.1;
        let e = ww(sg * w, 3.1, z);
        let a = (m * v(0.0, -1.0, 0.0) + m * v(-sg * 0.45, 0.0, 0.0)).unit();
        let c = m * v(0.0, 0.0, 1.0);
        f.add(limb(&[e - a * 1.0, e - a * 0.3 + c * 0.55, e + a * 0.5 + c * 0.45, e + a * 1.05], &vec![0.26; 4], 6), 0.04);
        f.add(limb(&[e - a * 1.0, e - a * 0.3 - c * 0.5, e + a * 0.5 - c * 0.4, e + a * 1.05], &vec![0.26; 4], 6), 0.04);
        f.add(Sphere(e, 0.36), 0.03);
    }
}

fn wing(cfg: &Cfg, f: &mut Field, sx: f64, h: f64, rng: &mut Rng, turn: f64) {
    let m = v(sx, 1.0, 1.0);
    let t = rot(0.0, turn, 0.0);
    let piv = W_P[0];
    let line = spline(W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|a| interp(a, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], W_S)).collect::<Vec<_>>();
    let at = |s: f64| {
        let p = interp3(s, &ls, &line);
        let nn = (v(-0.25, -0.95, -0.2) * (1.0 - s) + v(-0.45, -0.9, 0.05) * s).unit();
        let d = interp3(s, D_S, D_V);
        let d = (d - nn * d.dot(nn)).unit();
        (
            (piv + t * (p - piv) + v(0.0, 0.0, h)).zip(m, |a, b| a * b),
            (t * d).zip(m, |a, b| a * b),
            (t * nn).zip(m, |a, b| a * b),
            interp(s, D_S, D_L),
        )
    };
    let mut ops = vec![add(
        limb(
            &linspace(0.0, 1.0, 12).map(|s| at(s).0).collect::<Vec<_>>(),
            &linspace(0.0, 1.0, 12).map(|a| interp(a, &ARM[0], &ARM[1])).collect::<Vec<_>>(),
            4,
        ),
        0.4,
    )];
    for (i, s) in
        [linspace(0.08, 0.62, 9).collect::<Vec<_>>(), linspace(0.69, 1.0, 8).collect::<Vec<_>>()].concat().iter().copied().enumerate()
    {
        // flight feathers
        let (p, d, nn, l) = at(s);
        let side = d.cross(nn) * sx;
        let prim = i >= 9;
        ops.push(add(
            thunderbird::feather(
                cfg,
                p,
                d - nn * 0.03,
                nn + side * 0.2,
                l * rng.uniform(0.96, 1.04),
                if prim { 0.72 } else { 0.86 },
                cfg.pick(0.4, 0.55),
                0.3,
                0.35 * sx * (if prim { 1.0 } else { 0.3 }),
                0.11,
                5.0,
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        for (frac, off, n, w) in [(0.58, 0.32, 13, 0.72), (0.34, 0.55, 15, 0.6)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + 0.4 * f64::from(n == 15)) / n as f64;
                let (p, d, nn, l) = at(s);
                let side = d.cross(nn) * sx;
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + nn * face * off * (1.0 - 0.2 * s),
                        d - nn * face * 0.04,
                        nn * face + side * 0.15 * face,
                        l * frac * rng.uniform(0.93, 1.07),
                        w,
                        cfg.pick(0.32, 0.4),
                        0.1,
                        0.0,
                        0.08,
                        3.2,
                    ),
                    0.04,
                ));
            }
        }
        for j in 0..16 {
            // marginal coverts over the leading edge
            let s = 0.05 + 0.93 * j as f64 / 16.0;
            let (p, d, nn, _) = at(s);
            let r = interp(s, &ARM[0], &ARM[1]);
            for (u, l_) in [(0.62, 1.1), (-0.25, 1.15)] {
                let q = (nn * face * f64::sqrt(1.0 - u * u) - d * u).unit();
                ops.push(add(thunderbird::feather(cfg, p + q * (r + 0.02), d + q * 0.04, q, l_, 0.5, 0.28, 0.05, 0.0, 0.0, 3.0), 0.05));
            }
        }
    }
    f.apply_ops(&ops);
}

/// Singing head with a diadem, and the hair down her back. g: the fine field.
fn head(g: &mut Field, hc: V3, hm: M3, cfg: &Cfg) {
    let l = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z);
    let e = |q: V3, r: V3, rm: Option<M3>| Ellipsoid(l(q[0], q[1], q[2]), r, rm.map_or(hm, |rm| hm * rm));
    let mut ops = vec![
        add(e(v(0.0, 0.2, 0.4), v(1.28, 1.45, 1.32), None), 0.0),
        add(e(v(0.0, -0.5, -0.3), v(1.05, 1.0, 1.35), None), 0.3),
        add(e(v(0.0, -0.85, -1.62), v(0.5, 0.45, 0.34), None), 0.35),
    ]; // chin, dropped
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 0.62, -1.05, -0.45), v(0.42, 0.4, 0.36), None), 0.25)); // cheeks
        ops.push(sub(e(v(sx * 0.5, -1.62, 0.08), v(0.42, 0.3, 0.25), None), 0.12));
        ops.push(add(e(v(sx * 0.5, -1.17, 0.05), v(0.36, 0.26, 0.24), None), 0.03)); // closed lid
        ops.push(sub(
            limb(&[l(sx * 0.17, -1.55, -0.02), l(sx * 0.5, -1.56, -0.13), l(sx * 0.85, -1.36, -0.02)], &[0.07, 0.1, 0.08], 4),
            0.02,
        )); // lash line
        ops.push(add(limb(&[l(sx * 0.17, -1.45, 0.38), l(sx * 0.5, -1.45, 0.52), l(sx * 0.92, -1.12, 0.38)], &[0.12, 0.13, 0.1], 6), 0.08));
        // brow
    }
    ops.push(add(limb(&[l(0.0, -1.4, 0.35), l(0.0, -1.62, -0.05), l(0.0, -1.84, -0.42)], &[0.15, 0.17, 0.2], 6), 0.1));
    ops.push(add(e(v(-0.19, -1.6, -0.47), v(0.16, 0.2, 0.13), None), 0.06));
    ops.push(add(e(v(0.19, -1.6, -0.47), v(0.16, 0.2, 0.13), None), 0.06));
    ops.push(add(e(v(0.0, -1.35, -1.02), v(0.5, 0.28, 0.42), None), 0.1)); // lips
    ops.push(sub(e(v(0.0, -1.62, -1.02), v(0.29, 0.6, 0.25), None), 0.05)); // open mouth

    // hair cap, then locks from the parting
    ops.push(add(e(v(0.0, 0.45, 0.55), v(1.34, 1.34, 1.3), None), 0.05));
    let sway = |t: f64, p: f64| 0.38 * (5.2 * t + p).sin();
    let r = cfg.pick(0.31, 0.46);
    for sx in [-1.0, 1.0] {
        let n = cfg.pick(6.0, 4.0);
        for i in 0..n as usize {
            let y0 = -0.75 + 2.2 * i as f64 / (n - 1.0);
            let side = 1.0 - 0.75 * i as f64 / (n - 1.0);
            let mut q = vec![
                l(sx * 0.1, y0 * 0.95, 1.85 - 0.3 * (y0 - 0.3).abs().powf(1.7)),
                l(sx * (0.5 + 0.6 * side), y0 * 0.95 + 0.2, 1.45 - 0.15 * (1.0 - side)),
                l(sx * (0.35 + 1.15 * side), 0.55 + 0.5 * y0 + 0.75 * (1.0 - side), 0.35),
                l(sx * (0.0 + 1.5 * side), 1.1 + 0.75 * (1.0 - side), -0.7),
            ];
            let end = q[q.len() - 1];
            for m in 1..5 {
                // falls behind the shoulders
                let t = m as f64 / 4.0;
                let x = sx * (0.02 + 1.4 * side) * (1.0 - 0.15 * t) + sway(t, i as f64 * 0.9 + sx) + 0.3 * t;
                q.push(v(hc[0] + x, end[1] + 0.3 * t + 0.35 * (4.4 * t + i as f64).sin(), end[2] - 1.25 * m as f64));
            }
            ops.push(add(limb(&q, &[r * 0.85, r, r * 1.1, r * 1.15, r * 1.15, r * 1.1, r, cfg.r_feature(0.34)], 6), 0.06));
        }
        // loose lock in front of the ear
        ops.push(add(
            limb(
                &[
                    l(sx * 1.05, -0.7, 0.7),
                    l(sx * 1.25, -0.6, -0.3),
                    l(sx * 1.2, -0.75, -1.2),
                    hc + v(sx * 1.35, -0.35, -2.6),
                    hc + v(sx * 1.15, -0.65, -3.6),
                ],
                &[0.3, 0.36, 0.37, 0.37, cfg.r_feature(0.34)],
                6,
            ),
            0.05,
        ));
    }
    let back = vec![l(0.0, 0.75, -0.2), hc + v(0.1, 0.95, -2.0), hc + v(0.3, 1.2, -3.8), hc + v(0.4, 1.5, -4.9)];
    ops.push(add(limb(&back, &[0.95, 0.8, 0.7, 0.5], 6), 0.12)); // mass that ties the locks together
    for x in if cfg.fdm { vec![-0.4, 0.4] } else { vec![-0.52, 0.0, 0.52] } {
        // locks from the crown down the middle
        let mut q = vec![l(x * 0.5, 1.0, 1.55), l(x, 1.62, 0.9), l(x * 1.1, 1.85, 0.0), l(x * 1.1, 1.75, -0.9)];
        for m in [1.0, 2.0, 3.0] {
            q.push(v(hc[0] + x * 1.1 + sway(m / 4.0, 2.0 * x) + 0.08 * m, q[3][1] + 0.05 * m, q[3][2] - 1.2 * m));
        }
        ops.push(add(limb(&q, &[r * 0.9, r * 1.1, r * 1.2, r * 1.2, r * 1.15, r * 1.05, cfg.r_feature(0.3)], 6), 0.06));
    }
    // diadem
    let band = linspace(-1.9, 1.9, 13).map(|a| l(1.46 * a.sin(), 0.32 - 1.42 * a.cos(), 1.02 + 0.12 * a.cos())).collect::<Vec<_>>();
    ops.push(add(limb(&band, &vec![cfg.pick(0.3, 0.34); 13], 3), 0.03));
    for (a, h) in [(-0.95, 0.5), (-0.48, 0.7), (0.0, 1.0), (0.48, 0.7), (0.95, 0.5)] {
        let p = l(1.46 * f64::sin(a), 0.32 - 1.42 * f64::cos(a), 1.05 + 0.12 * f64::cos(a));
        ops.push(add(limb(&[p, p + hm * v(0.18 * f64::sin(a), -0.05, h)], &[0.4, cfg.pick(0.32, 0.4)], 2), 0.04));
    }
    g.apply_ops(&ops);
}

/// A hand: d along the fingers, palm the way the palm faces, thumb the side the thumb is on.
fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, d: V3, palm: V3, thumb: V3, curl: f64, spread: f64, s: f64) -> V3 {
    let d = d.unit();
    let palm = (palm - d * palm.dot(d)).unit();
    let t = d.cross(palm);
    let t = if t.dot(thumb) > 0.0 { t } else { -t };
    let c = wrist + d * 0.75 * s;
    ops.push(add(Ellipsoid(c, v(0.72, 0.42, 0.9) * s, M3([t, palm, d])), 0.2));
    let r = cfg.r_feature(0.3);
    let ls = if cfg.fdm { &[1.25, 1.45, 1.15][..] } else { &[1.25, 1.4, 1.3, 1.05] }; // room for a gap between thicker fingers
    for (i, l_) in ls.iter().enumerate() {
        let k = 0.6 - 1.2 * i as f64 / (ls.len() as f64 - 1.0);
        let a = c + (d * 0.55 + t * k) * s;
        let b = a + (d * *l_ * 0.55 + t * k * 0.5 * spread + palm * curl * 0.35) * s;
        let e = b + (d * *l_ * 0.5 * (1.0 - 0.5 * curl) + t * k * 0.45 * spread + palm * curl * 0.7) * s;
        ops.push(add(limb(&[a, b, e], &[r * 1.05, r, r * 0.95], 4), 0.06));
    }
    let a = c + (t * 0.45 - d * 0.4) * s;
    ops.push(add(
        limb(&[a, a + (t * 0.6 + d * 0.45 + palm * 0.3) * s, a + (t * 0.75 + d * 1.0 + palm * 0.6) * s], &[r * 1.15, r * 1.05, r], 4),
        0.08,
    ));
    c
}

/// Chelys lyre; M columns: across, toward the listener, up.
fn lyre(cfg: &Cfg, _g: &Field, c: V3, m: M3) -> Vec<Op> {
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let shell = Ellipsoid(c, v(1.72, 1.0, 1.5), m);
    let (lo, hi) = shell.bbox();
    let seeds = vec![
        [0.0, 0.0],
        [0.0, 0.95],
        [0.0, -0.95],
        [0.95, 0.5],
        [0.95, -0.5],
        [-0.95, 0.5],
        [-0.95, -0.5],
        [0.0, 1.9],
        [0.0, -1.9],
        [1.75, 0.0],
        [-1.75, 0.0],
        [1.5, 1.3],
        [-1.5, 1.3],
        [1.5, -1.3],
        [-1.5, -1.3],
    ];
    let func_ = {
        let seeds = seeds.clone();
        move |p: V3| {
            let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let x = dx * m.0[0][0] + dy * m.0[0][1] + dz * m.0[0][2];
            let y = dx * m.0[1][0] + dy * m.0[1][1] + dz * m.0[1][2];
            let z = dx * m.0[2][0] + dy * m.0[2][1] + dz * m.0[2][2];
            let dd = sorted(&seeds.iter().map(|q| (x - q[0]).hypot(z - q[1])).collect::<Vec<_>>());
            let scute = 0.16 * (1.0 - (dd[1] - dd[0]) / 0.22).clamp(0.0, 1.0);
            let d = shell.at(p);
            let rim = -0.16 * (1.0 - ((x / 1.72).hypot(z / 1.5) - 0.93).abs() / 0.1).clamp(0.0, 1.0);
            return smax(d + (if y < 0.0 { scute } else { rim }), y - 0.42, 0.1) * 0.8;
            // flat skin toward the strings
        }
    };
    let mut ops = vec![add(Func(func_, lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.0)];
    for sx in [-1.0, 1.0] {
        // horn arms
        ops.push(add(
            limb(
                &[l(sx * 0.95, 0.1, 0.8), l(sx * 1.55, 0.05, 1.9), l(sx * 1.75, 0.0, 3.2), l(sx * 1.35, 0.0, 4.4), l(sx * 1.6, -0.1, 5.3)],
                &[0.5, 0.46, 0.4, 0.36, cfg.r_feature(0.3)],
                6,
            ),
            0.1,
        ));
    }
    ops.push(add(limb(&[l(-1.95, 0.1, 4.3), l(1.95, 0.1, 4.3)], &vec![cfg.r_feature(0.34); 2], 2), 0.05));
    ops.push(add(Cuboid(l(0.0, 0.55, -0.35), v(0.95, 0.24, 0.24), 0.1, m), 0.05)); // bridge
    if cfg.fdm {
        ops.push(add(Cuboid(l(0.0, 0.35, 2.1), v(0.95, 0.5, 2.3), 0.1, m), 0.05));
        for x in [-0.48, 0.0, 0.48] {
            ops.push(sub(limb(&[l(x, 0.95, 0.3), l(x, 0.95, 3.9)], &[0.2, 0.2], 2), 0.02));
        }
    } else {
        for x in [-0.78, 0.0, 0.78] {
            ops.push(add(limb(&[l(x, 0.55, -0.35), l(x, 0.2, 4.3)], &[0.32, 0.32], 2), 0.03));
            ops.push(add(Sphere(l(x, 0.1, 4.45), 0.4), 0.05));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 480;
    let dd = DIAM;
    let (rm, top_, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let p0 = |x: f64, y: f64, z: f64| v(x, y, top_ + z);
    let mut f = Field::new(v(-12.6, -12.6, top_ - 0.6), v(12.6, 12.6, top_ + 31.0), cfg.vox(cfg.pick(0.125, 0.13)));
    for (i, [x, y, r, h, lx, ly]) in REEF.into_iter().enumerate() {
        f.add(
            thunderbird::shard(&[x, y], top_, r, h, &[lx, ly], seed + (11 * i) as u64, 5 + i % 3, if i == 0 { 0.05 } else { 0.28 }),
            0.08,
        );
    }
    let top = |f: &Field, x: f64, y: f64| f.surface_point(p0(x, y, -0.3), v(0.0, 0.0, 1.0), 9.0).unwrap()[2] - top_;
    let ft = [[-1.55, -0.9], [1.55, -1.3]];
    let fz = ft.map(|[x, y]| top(&f, x, y));
    sea(&mut f, top_, rm, seed + 90);
    bow(&mut f, top_, cfg);
    // ---- body, also kept alone as the form that the feathers follow
    let mut b = Field::new(v(-5.5, -6.0, top_ + 6.0), v(5.5, 7.0, top_ + 20.0), cfg.vox(0.14));
    let root = p0(0.0, 3.3, 10.0);
    let mut ops = vec![
        add(Ellipsoid(p0(0.0, 1.2, 10.9), v(1.95, 2.7, 1.75), rot(20.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(root, v(1.25, 1.6, 0.95), rot(28.0, 0.0, 0.0)), 0.7),
        add(limb(&[p0(0.0, 0.6, 11.2), p0(0.0, -0.1, 12.6), p0(0.0, -0.3, 14.0), p0(0.0, -0.1, 15.6)], &[1.75, 1.32, 1.5, 1.35], 6), 0.7),
        add(Ellipsoid(p0(0.0, -0.25, 14.9), v(1.85, 1.3, 1.5), M3::ID), 0.5),
        add(limb(&[p0(-1.9, 0.05, 16.0), p0(0.0, 0.05, 16.4), p0(1.9, 0.05, 16.0)], &[0.78, 0.8, 0.78], 6), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p0(sx * 0.82, -1.15, 14.55), v(0.86, 0.72, 0.82), M3::ID), 0.4));
    }
    let mut legs = Vec::new();
    for sx in [-1.0, 1.0] {
        let [fx, fy] = ft[usize::from(sx > 0.0)];
        let z = fz[usize::from(sx > 0.0)];
        legs.push([p0(sx * 1.0, 0.9, 10.6), p0(sx * 1.75, -1.3, 9.9), p0(fx * 1.02, fy + 1.5, z + 2.3), p0(fx, fy, z + 0.55)]);
        let [hp, kn, an, _] = legs[usize::from(sx > 0.0)];
        ops.push(add(limb(&[hp, (hp + kn) / 2.0, kn], &[1.45, 1.35, 1.0], 6), 0.5));
        ops.push(add(limb(&[kn, (kn + an) / 2.0, an], &[1.0, 0.72, 0.5], 6), 0.3));
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    // ---- tail fan, down on the rock behind
    let down = v(0.0, 0.78, -0.62).unit();
    let up = v(1.0, 0.0, 0.0).cross(down).unit();
    for (n, l__, sp, off, w) in [(9, 7.6, 46.0, 0.0, 0.85), (8, 4.7, 40.0, 0.38, 0.75), (7, 2.9, 38.0, 0.68, 0.66)] {
        for a in linspace(-sp, sp, n) {
            let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
            let d = down * c + v(s, 0.0, 0.0);
            f.add(
                thunderbird::feather(
                    cfg,
                    root + v(s * 0.9, 0.0, 0.0) + up * (off + 0.1),
                    d,
                    up + v(s * 0.5, 0.0, 0.0),
                    l__ * (1.0 - 0.08 * s.abs()),
                    w,
                    cfg.pick(0.42, 0.55),
                    0.3,
                    0.0,
                    0.11,
                    5.0,
                ),
                0.05,
            );
        }
    }
    for (sx, turn) in [(-1.0, 7.0), (1.0, -3.0)] {
        wing(cfg, &mut f, sx, top_, &mut rng, turn);
    }
    // ---- contour feathers
    let mut shingle = |a0: V3,
                       a1: V3,
                       rad: f64,
                       flow: V3,
                       pitch: f64,
                       l: f64,
                       w: f64,
                       lift: f64,
                       skip: Option<&dyn Fn(V3) -> bool>,
                       t_max: f64,
                       f: &mut Field,
                       rng: &mut Rng| {
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = 1usize.max(((a1 - a0).len() / pitch) as usize);
        for i in 0..n + 1 {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            let m = 6usize.max((2.0 * PI * rad / (w * 1.55)) as usize);
            for j in 0..m {
                let an = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.08, 0.08)) / m as f64;
                let tp = b.surface_point(o, u * an.cos() + vv * an.sin(), t_max);
                let Some(tp) = tp else {
                    continue;
                };
                if skip.is_some_and(|f| f(tp)) {
                    continue;
                }
                let q = thunderbird::grad(&mut b, tp, 0.2);
                let fl = flow - q * flow.dot(q);
                if fl.len() > 0.2 {
                    f.add(
                        thunderbird::feather(
                            cfg,
                            tp - q * 0.15,
                            fl.unit() + q * 0.08,
                            q,
                            l * rng.uniform(0.92, 1.1),
                            w,
                            0.27,
                            lift,
                            0.0,
                            0.0,
                            2.6,
                        ),
                        0.04,
                    );
                }
            }
        }
    };
    let fall = v(0.0, 0.12, -1.0);
    shingle(root, p0(0.0, 0.4, 11.6), 2.0, v(0.0, 0.9, -0.5).unit(), 0.75, 1.45, 0.52, 0.12, None, 3.6, &mut f, &mut rng);
    shingle(
        p0(0.0, 0.1, 12.0),
        p0(0.0, 0.0, 15.9),
        1.7,
        fall,
        0.62,
        1.2,
        0.42,
        0.1,
        Some(&|q: V3| q[0].abs() > 1.95 && q[2] > top_ + 15.0),
        3.6,
        &mut f,
        &mut rng,
    );
    for (sx, [hp, kn, an, foot]) in [-1.0, 1.0].into_iter().zip(legs.iter().copied()) {
        shingle(
            hp,
            kn,
            1.35,
            (kn - hp).unit() * 0.6 + (an - kn).unit(),
            0.72,
            1.35,
            0.48,
            0.12,
            Some(&|q: V3| q[0] * sx < 0.5),
            3.6,
            &mut f,
            &mut rng,
        );
        shingle(kn, kn + (an - kn) * 0.75, 0.95, (an - kn).unit(), 0.55, 1.25, 0.4, 0.18, None, 3.6, &mut f, &mut rng);
        f.add(limb(&[an, (an + foot) / 2.0, foot], &[0.5, 0.46, 0.55], 6), 0.12);
        for i in 0..4 {
            // scutes down the front of the shank
            let q = an + (foot - an) * (0.2 + 0.2 * i as f64);
            f.add(Ellipsoid(q + v(0.0, -0.32, 0.1), v(0.42, 0.3, 0.24), rot(20.0, 0.0, 0.0)), 0.04);
        }
        for (a, l_) in [(-125.0, 2.0), (-90.0, 2.35), (-55.0, 2.0), (90.0, 1.3)] {
            // toes laid over the rock
            let mut pts = vec![foot];
            for t in [0.4, 0.75, 1.0] {
                let (x, y) = (foot[0] + l_ * t * f64::to_radians(a).cos(), foot[1] + l_ * t * f64::to_radians(a).sin());
                let tp = f.surface_point(v(x, y, top_ - 0.2), v(0.0, 0.0, 1.0), foot[2] - top_ + 0.5);
                let zz = tp.map_or(foot[2] - 1.0 * t, |tp| tp[2].max(foot[2] - 1.0 * t - 0.4));
                pts.push(v(x, y, zz.min(foot[2]) + (if t < 1.0 { 0.42 } else { -0.1 })));
            }
            f.add(limb(&pts, &[0.5, 0.44, 0.42, cfg.pick(0.31, 0.45)], 4), 0.08);
        }
    }
    // ---- head, arms and lyre in a finer field
    let mut g = Field::new(v(-5.4, -6.4, top_ + 10.4), v(5.6, 3.9, top_ + 23.0), cfg.vox(cfg.pick(0.085, 0.1)));
    let hc = p0(0.0, -0.75, 19.4);
    let hm = rot(-17.0, 5.0, 12.0);
    let mut ops = vec![
        add(limb(&[p0(0.0, 0.05, 16.2), p0(0.0, -0.15, 17.2), hc + v(0.0, 0.25, -0.6)], &[0.85, 0.72, 0.78], 6), 0.0),
        add(limb(&[p0(-1.2, -0.2, 16.35), p0(0.0, -0.35, 16.45), p0(1.2, -0.2, 16.35)], &[0.62, 0.66, 0.62], 6), 0.35),
    ];
    for i in 0..9 {
        // necklace
        let a = (-100.0 + 25.0 * i as f64).to_radians();
        ops.push(add(Sphere(p0(0.93 * a.sin(), -0.15 - 0.9 * a.cos(), 16.95 - 0.32 * a.cos()), cfg.r_feature(0.37)), 0.05));
    }
    let (across, up) = (v(0.93, -0.36, -0.1).unit(), v(0.1, -0.16, 1.0).unit());
    let out = -up.cross(across).unit();
    let lm = M3([out.cross(up), out, up]);
    let lc = p0(2.3, -3.0, 12.9);
    ops.extend(lyre(cfg, &mut g, lc, lm));
    let ll = |x: f64, y: f64, z: f64| lc + lm * v(x, y, z);
    let arm_l = [p0(2.1, 0.0, 16.0), p0(3.9, 0.1, 13.7), ll(0.4, -1.15, 1.6)];
    let arm_r = [p0(-2.1, 0.0, 16.0), p0(-3.5, -1.5, 12.9), ll(-2.1, 1.3, 1.95)];
    for [sh, el, wr] in [arm_l, arm_r] {
        ops.push(add(limb(&[sh, (sh + el) / 2.0 + v(0.0, -0.1, 0.05), el], &[0.86, 0.68, 0.5], 6), 0.2));
        ops.push(add(limb(&[el, el + (wr - el) * 0.3 + v(0.0, -0.12, 0.06), el + (wr - el) * 0.7, wr], &[0.5, 0.67, 0.47, 0.38], 6), 0.12));
        let a = (wr - el).unit();
        let e1 = a.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = a.cross(e1);
        let q = el + (wr - el) * 0.78;
        ops.push(add(
            limb(&linspace(0.0, 2.0 * PI, 13).map(|t| q + (e1 * t.cos() + e2 * t.sin()) * 0.44).collect::<Vec<_>>(), &vec![0.2; 13], 2),
            0.03,
        ));
    }
    hand(cfg, &mut ops, arm_l[2], lm.0[2] - lm.0[0] * 0.25, lm.0[1], -lm.0[0], 0.35, 0.9, 0.9);
    let c = hand(cfg, &mut ops, arm_r[2], lm.0[0] - lm.0[2] * 0.05, -lm.0[1], lm.0[2], 0.45, 0.4, 0.9);
    ops.push(add(
        limb(&[c + lm.0[0] * 0.9 - lm.0[1] * 0.5 + lm.0[2] * 0.7, ll(0.1, 0.65, 0.9)], &[cfg.r_feature(0.32), cfg.r_feature(0.32)], 2),
        0.05,
    )); // plectrum
    g.apply_ops(&ops);
    head(&mut g, hc, hm, cfg);
    let head_top = hc[2] + 1.8 - top_; // -> info

    // ---- the drowning: a hand out of the water, a skull on the ledge, a broken oar
    let mut ops = Vec::new();
    let wr = p0(6.9, -5.3, 3.3);
    ops.push(add(limb(&[p0(8.1, -6.1, -0.3), p0(7.6, -5.9, 1.4), wr], &[0.85, 0.72, 0.5], 6), 0.25));
    hand(cfg, &mut ops, wr, v(-0.45, 0.35, 1.0), v(-0.7, 0.6, -0.2), v(0.4, 0.9, 0.2), 0.3, cfg.pick(1.3, 1.9), 1.05);
    ops.extend(parts::skull_ops(cfg, p0(3.6, -3.4, top(&f, 3.6, -3.4) + 0.95), 24.0, -6.0, 0.0, 0.55, false, None));
    let (oa, ob) = (p0(-1.6, -8.7, 0.9), p0(4.6, -8.6, 1.15));
    ops.push(add(limb(&[oa, ob], &[0.44, 0.44], 2), 0.1));
    let ax = (ob - oa).unit();
    ops.push(add(
        Cuboid(ob + ax * 1.3, v(1.7, 0.8, cfg.pick(0.36, 0.5)), 0.25, M3([ax, v(0.0, 0.0, 1.0).cross(ax), v(0.0, 0.0, 1.0)])),
        0.15,
    ));
    f.apply_ops(&ops);
    for i in 0..14 {
        // barnacles
        let a = 2.0 * PI * i as f64 / 14.0 + rng.uniform(-0.2, 0.2);
        let d = v(a.cos(), a.sin(), 0.0);
        let o = p0(-0.2 + 2.5 * d[0], 1.2 + 2.5 * d[1], rng.uniform(1.6, 3.6));
        let tp = f.surface_point(o, d, 6.5);
        if let Some(tp) = tp {
            if tp[0].hypot(tp[1]) < 9.0 {
                f.add(limb(&[tp - d * 0.2, tp + d * 0.32], &[0.52, 0.38], 2), 0.04);
                f.sub(Sphere(tp + d * 0.68, 0.24), 0.03);
            }
        }
    }
    if cfg.fdm {
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.9);
        f.map(|_, d| d - 0.13);
        g.map(|_, d| d.clamp(-1.0, 1.0));
        g.blur(0.6);
        g.map(|_, d| d - 0.06); // lighter, to keep the face
    }
    f.map(|p, d| d.max(top_ - 0.5 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (if p[2] < top_ + 0.4 { r_top - 0.2 } else { rm - 0.1 })));
    let mut out = bevel_base(dd, cfg);
    for q in [&mut f, &mut g] {
        q.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    }
    let m = f.to_solid()?.union(&g.to_solid()?);
    for q in &m.decompose() {
        if q.bounding_box().map_or(0.0, |b| b.min()[2]) < top_ - 0.05 {
            out = out.union(q);
        } else if q.volume() > 0.02 {
        }
    }
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}
