//! Succubus, Medium, 25 mm base: the fiend at the end of the masquerade. She has just taken off the face she wore to it:
//! the left hand holds the mask, a mild mortal face on a stick, beside her own; the right hand beckons, palm up.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::claws;
use crate::kits::limbs::limb;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const STEP: [[f64; 4]; 2] = [[0.0, 0.9, 9.2, 0.85], [0.0, 1.5, 6.7, 1.7]];
/// Two round steps with a rolled nosing, worn hollow in the middle of the front edge.
fn steps(f: &mut Field, hh: f64) {
    for (i, [x, y, r, z]) in STEP.iter().copied().enumerate() {
        let i = i as f64;
        let fn_ = move |p: V3| {
            let (dx, dy) = (p[0] - x, p[1] - y);
            let (q, th) = (dx.hypot(dy), dx.atan2(-dy));
            let wear = 0.16 * (-(th / 0.5).powi(2)).exp() * ((q - r + 2.0) / 2.0).clamp(0.0, 1.0);
            let seam = (modulo(th * (4.0 + i) / PI + 0.5, 1.0) - 0.5).abs() * PI / (4.0 + i) * q;
            let nose = 0.22 * ((z - 0.42 - (p[2] - hh)) / 0.12).clamp(0.0, 1.0);
            smax(
                q - r + nose + 0.12 * (-(seam / 0.13).powi(2)).exp(),
                p[2] - hh - z + wear + 0.12 * (-(seam / 0.13).powi(2)).exp(),
                0.14,
            ) * 0.85
        };
        f.add(Func(fn_, v(x - r - 0.3, y - r - 0.3, hh - 0.6), v(x + r + 0.3, y + r + 0.3, hh + z + 0.2)), 0.04);
    }
}

/// Pleated skirt from the girdle to the steps. The centre line runs back to the train, which follows the steps down.
fn gown(hh: f64, waist: &[f64], z_hem: f64) -> impl Prim + use<'_> {
    let zt = hh + 16.4;
    let fn_ = move |p: V3| {
        let q = ((zt - p[2]) / (zt - hh - z_hem)).clamp(0.0, 1.35);
        let cy = waist[1] + 0.55 * q + 0.5 * q.powi(4);
        let cx = waist[0] * (1.0 - 0.6 * q.clamp(0.0, 1.0));
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (x.atan2(-y), x.hypot(y));
        let back = ((th.abs() - 1.1) / 1.6).clamp(0.0, 1.0);
        let hip = (-((q - 0.17) / 0.13).powi(2)).exp();
        let a = 1.5 + 0.75 * hip + 2.75 * q.powf(1.5);
        let b = 1.25 + 0.55 * hip + 2.35 * q.powf(1.6) + back * (0.45 * hip + 2.9 * q.clamp(0.0, 1.3).powi(5));
        let ro = 1.0 / ((th.sin() / a).powi(2) + (th.cos() / b).powi(2)).sqrt();
        let w = ((q - 0.12) * 1.8).clamp(0.0, 1.0);
        let n = 6.5;
        let pl = (n * th + 0.55 * (3.2 * q + th).sin()).sin().abs().powf(0.75) - 0.6;
        let ro = ro + (0.34 + 0.3 * q) * pl * w;
        let hem =
            if th.abs() < 2.2 { (-((p[2] - hh - z_hem - 0.55 - 0.15 * (13.0 * th).sin()) / 0.17).powi(2)).exp() } else { 0.0 };
        // overskirt: parted at the front, its edge a rolled border swept back to the train
        let part = 0.18 + 1.35 * q.clamp(0.0, 1.1).powf(1.3);
        let e = ((th + 0.12).abs() - part) * r.max(0.8);
        let ro = ro
            + (0.3 * (e / 0.25).clamp(0.0, 1.0) + 0.26 * (-((e - 0.3) / 0.28).powi(2)).exp())
                * ((q - 0.06) * 8.0).clamp(0.0, 1.0)
            + 0.12 * hem;
        smax((r - ro) * 0.72, p[2] - zt, 0.2)
    };
    Func(fn_, v(-7.6, -6.4, hh + 0.2), v(7.6, 9.6, zt + 0.1))
}

/// Raised bat wing, `up` lifts its hand. Returns ops.
fn wing(cfg: &Cfg, sx: f64, root: V3, up: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let (el, wr) = (vv(3.5, 2.5, 3.3 + 0.5 * up), vv(5.6, 2.2, 8.0 + up));
    let tips = vec![vv(9.7, 0.0, 8.2 + 1.2 * up), vv(10.6, 1.3, 1.4 + 0.8 * up), vv(8.8, 2.4, -4.3 + 0.4 * up)];
    let mut ops = Vec::new();
    let mut lines = Vec::new();
    for (i, tp) in tips.iter().copied().enumerate() {
        let mid = (wr + tp) / 2.0 + v(sx * (0.9 - 0.2 * i as f64), 0.7, 1.35 - 0.25 * i as f64);
        let pts = spline(&[wr, (wr + mid) / 2.0 + v(0.0, 0.15, 0.25), mid, (mid + tp) / 2.0 + v(sx * 0.2, 0.1, 0.12), tp], 5)
            .into_iter()
            .map(|p| p)
            .collect::<Vec<_>>();
        lines.push(pts);
    }
    let flank = spline(&[wr, el + v(sx * 0.1, 0.3, -0.7), vv(1.9, 1.7, -1.6), vv(2.7, 2.0, -5.0)], 6)
        .into_iter()
        .map(|p| p)
        .collect::<Vec<_>>();
    lines.push(flank);
    let t = cfg.pick(0.62, 1.1);
    for (a, sg) in (0..3).zip([0.55, 0.7, 0.75].into_iter()) {
        ops.extend(membrane(
            polyline(&lines[a]),
            polyline(&lines[a + 1]),
            Panel { t: t, nu: 13, nv: 7, scallop: 0.2, sag: sg, hint: v(0.0, 1.0, 0.0), k: 0.0, ..Panel::default() },
        ));
    }
    ops.extend(membrane(
        polyline(&[root + v(0.0, 0.2, 0.0), vv(1.9, 1.7, -1.6), vv(2.7, 2.0, -5.0)]),
        polyline(&[root + v(0.0, 0.2, 0.0), vv(0.4, 0.9, -2.4), vv(0.8, 0.9, -4.4)]),
        Panel { t: t, nu: 8, nv: 4, k: 0.0, ..Panel::default() },
    ));
    ops.extend(membrane(
        polyline(&[root, el, wr]),
        polyline(&[root, (root + wr) / 2.0 + v(-sx * 0.1, -0.7, 0.9), wr]),
        Panel { t: t, nu: 10, nv: 4, sag: 0.1, closed: true, k: 0.0, ..Panel::default() },
    ));
    ops.push(add(limb(&[root, (root + el) / 2.0 + v(0.0, 0.2, 0.4), el], &[0.95, 0.72, 0.62], 6), 0.35));
    ops.push(add(limb(&[el, (el + wr) / 2.0 + v(sx * 0.25, 0.1, 0.0), wr], &[0.62, 0.5, 0.5], 6), 0.15));
    ops.push(add(Sphere(el, 0.72), 0.15));
    ops.push(add(Sphere(wr, 0.62), 0.15));
    ops.push(add(
        limb(
            &[wr, wr + v(-sx * 0.1, -0.5, 0.9), wr + v(-sx * 0.55, -1.0, 1.7)],
            &[cfg.pick(0.42, 0.52), cfg.pick(0.38, 0.5), cfg.pick(0.3, 0.46)],
            4,
        ),
        0.08,
    ));
    for (_, pts) in lines[..3].iter().enumerate() {
        let rs = cfg.choose(vec![0.44, 0.4, 0.38, 0.36, 0.34], vec![0.5; 5]);
        ops.push(add(
            limb(&[pts.iter().copied().step_by(3).collect::<Vec<_>>(), vec![pts[pts.len() - 1]]].concat(), &rs, 3),
            0.08,
        ));
        for u in [0.36, 0.68] {
            ops.push(add(Sphere(pts[(u * (pts.len() as f64 - 1.0)) as usize], cfg.pick(0.5, 0.58)), 0.1));
        }
        let d = (pts[pts.len() - 1] - pts[pts.len() - 3]).unit();
        ops.push(add(
            limb(
                &[pts[pts.len() - 1], pts[pts.len() - 1] + d * 0.5, pts[pts.len() - 1] + d * 0.95 + v(0.0, -0.25, -0.15)],
                &[cfg.pick(0.36, 0.5), cfg.pick(0.34, 0.48), cfg.pick(0.3, 0.46)],
                3,
            ),
            0.05,
        ));
    }
    ops
}

/// Face on the frame L (y < 0 is the front). mask: the placid mortal face, with cut-out eyes.
fn face(cfg: &Cfg, ll: &Local, mask: bool) -> Vec<Op> {
    let lim = |pts: &[V3], rs: &[f64]| {
        limb(
            &pts.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * ll.s).collect::<Vec<_>>(),
            4,
        )
    };
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let k = if mask { 0.0 } else { 1.0 }; // slant of the eyes and brows
        // cheekbone
        ops.push(add(ll.ell(v(sx * 0.68, -1.02, -0.42), v(0.42, 0.4, 0.3 + (if !mask { 0.06 } else { 0.0 })), M3::ID), 0.22));
        ops.push(sub(ll.ell(v(sx * 0.5, -1.6, 0.05), v(0.42, 0.28, 0.25), rot(0.0, -sx * 14.0 * k, 0.0)), 0.1));
        if mask {
            ops.push(sub(ll.ell(v(sx * 0.5, -1.45, 0.02), v(0.3, cfg.pick(0.6, 0.3), 0.17), M3::ID), 0.04));
        } else {
            // hollow under it eyeball upper lid
            ops.push(sub(ll.ell(v(sx * 0.92, -0.98, -1.0), v(0.3, 0.42, 0.4), M3::ID), 0.2));
            ops.push(add(ll.ell(v(sx * 0.5, -1.2, 0.04), v(0.3, 0.22, 0.2), M3::ID), 0.03));
            ops.push(sub(ll.ell(v(sx * 0.47, -1.45, 0.03), v(0.09, 0.08, 0.12), M3::ID), 0.02));
            ops.push(add(
                lim(&[v(sx * 0.17, -1.42, -0.06), v(sx * 0.5, -1.47, 0.25), v(sx * 0.95, -1.13, 0.27)], &[0.1, 0.13, 0.09]),
                0.04,
            ));
            ops.push(add(
                lim(&[v(sx * 0.2, -1.4, -0.12), v(sx * 0.52, -1.4, -0.18), v(sx * 0.85, -1.18, 0.08)], &[0.08, 0.09, 0.08]),
                0.04,
            ));
        }
        ops.push(add(
            lim(
                &[
                    v(sx * 0.15, -1.46, 0.42 - 0.12 * k),
                    v(sx * 0.52, -1.44, 0.54 + 0.08 * k),
                    v(sx * 0.98, -1.06, 0.34 + 0.36 * k),
                ],
                &[0.13, 0.14, 0.09],
            ),
            0.07,
        ));
    }
    // lips
    ops.push(add(lim(&[v(0.0, -1.38, 0.35), v(0.0, -1.58, -0.05), v(0.0, -1.8, -0.42)], &[0.15, 0.16, 0.18]), 0.1));
    ops.push(add(ll.ell(v(-0.17, -1.58, -0.47), v(0.14, 0.18, 0.12), M3::ID), 0.06));
    ops.push(add(ll.ell(v(0.17, -1.58, -0.47), v(0.14, 0.18, 0.12), M3::ID), 0.06));
    ops.push(add(ll.ell(v(0.0, -1.42, -0.9), v(0.42, 0.22, 0.15), M3::ID), 0.08));
    ops.push(add(ll.ell(v(0.0, -1.4, -1.16), v(0.34, 0.24, 0.17), M3::ID), 0.08));
    ops.push(sub(
        lim(
            &[
                v(-0.56, -1.36, -0.9),
                v(-0.25, -1.63, -1.02),
                v(0.2, -1.64, -1.03),
                v(0.6, -1.34, -0.84 + (if mask { 0.02 } else { 0.0 })),
            ],
            &[0.05, 0.085, 0.085, 0.05],
        ),
        0.03,
    ));
    ops
}

fn head(cfg: &Cfg, g: &mut Field, ll: &Local, _hh: f64) {
    let mut ops = [
        vec![
            add(ll.ell(v(0.0, 0.2, 0.4), v(1.28, 1.45, 1.32), M3::ID), 0.0),
            add(ll.ell(v(0.0, -0.45, -0.35), v(1.02, 1.0, 1.25), M3::ID), 0.3),
            add(ll.ell(v(0.0, -0.98, -1.5), v(0.42, 0.4, 0.34), M3::ID), 0.35),
        ],
        face(cfg, ll, false),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        // pointed ears through the hair
        ops.push(add(
            limb(
                &[ll.p(v(sx * 1.15, 0.0, -0.35)), ll.p(v(sx * 1.6, 0.25, 0.2)), ll.p(v(sx * 2.05, 0.8, 1.0))],
                &[0.4, 0.42, cfg.pick(0.3, 0.46)],
                4,
            ),
            0.1,
        ));
        ops.push(sub(limb(&[ll.p(v(sx * 1.5, -0.2, -0.1)), ll.p(v(sx * 1.8, 0.1, 0.45))], &[0.16, 0.12], 3), 0.06));
    }
    g.apply_ops(&ops);
    // hair: a cap, then waves from the parting, combed behind the shoulders
    let mut ops = vec![add(ll.ell(v(0.0, 0.45, 0.55), v(1.36, 1.36, 1.32), M3::ID), 0.05)];
    let r = cfg.pick(0.31, 0.46);
    let hc = ll.p(v(0.0, 0.0, 0.0));
    for sx in [-1.0, 1.0] {
        let n = cfg.choose(6, 4);
        for i in 0..n {
            let u = i as f64 / (n - 1) as f64;
            let (y0, side) = (-0.8 + 2.2 * u, 1.0 - 0.75 * u);
            let mut q = vec![
                ll.p(v(sx * 0.1, y0 * 0.95, 1.9 - 0.3 * (y0 - 0.3).abs().powf(1.7))),
                ll.p(v(sx * (0.55 + 0.6 * side), y0 * 0.95 + 0.15, 1.5 - 0.15 * (1.0 - side))),
                ll.p(v(sx * (0.4 + 1.12 * side), 0.55 + 0.5 * y0 + 0.75 * (1.0 - side), 0.35)),
                ll.p(v(sx * 1.5 * side, 1.2 + 0.75 * (1.0 - side), -0.75)),
            ];
            let end = q[q.len() - 1];
            for m in 1..5 {
                let t = m as f64 / 4.0;
                let x = sx * (0.05 + 1.5 * side) * (1.0 + 0.12 * t) + 0.3 * (5.6 * t + 0.9 * i as f64 + sx).sin();
                q.push(v(hc[0] + x, end[1] + 0.12 * t + 0.32 * (4.4 * t + i as f64).sin(), end[2] - 1.15 * m as f64));
            }
            ops.push(add(limb(&q, &[r * 0.85, r, r * 1.1, r * 1.2, r * 1.25, r * 1.2, r * 1.1, cfg.r_feature(0.32)], 6), 0.06));
        }
    }
    ops.push(add(
        limb(
            &[ll.p(v(0.0, 0.75, -0.2)), hc + v(0.0, 1.35, -2.0), hc + v(0.0, 1.6, -3.6), hc + v(0.0, 1.7, -4.7)],
            &[1.0, 1.0, 0.9, 0.6],
            6,
        ),
        0.12,
    ));
    for x in cfg.choose(&[-0.55, 0.0, 0.55][..], &[-0.4, 0.4]) {
        let mut q =
            vec![ll.p(v(x * 0.5, 1.0, 1.6)), ll.p(v(*x, 1.66, 0.9)), ll.p(v(x * 1.1, 1.92, 0.0)), ll.p(v(x * 1.1, 1.95, -0.9))];
        q.extend(
            [1.0, 2.0, 3.0, 4.0]
                .into_iter()
                .map(|m| v(hc[0] + x * 1.15 + 0.3 * (1.4 * m + 2.0 * x).sin(), q[3][1] + 0.12 * m, q[3][2] - 1.15 * m))
                .collect::<Vec<_>>(),
        );
        ops.push(add(limb(&q, &[r * 0.9, r * 1.1, r * 1.2, r * 1.25, r * 1.25, r * 1.2, r * 1.05, cfg.r_feature(0.3)], 6), 0.06));
    }
    // a long wave over the right shoulder
    ops.push(add(
        limb(
            &[
                ll.p(v(-1.2, -0.35, 0.5)),
                hc + v(-1.45, -0.3, -1.2),
                hc + v(-1.75, -0.75, -2.6),
                hc + v(-1.45, -1.5, -3.9),
                hc + v(-1.65, -1.6, -5.2),
                hc + v(-1.35, -1.55, -6.3),
            ],
            &[0.36, 0.46, 0.5, 0.52, 0.46, cfg.r_feature(0.3)],
            6,
        ),
        0.06,
    ));
    // horns: out of the hairline, back, then up, ringed
    for sx in [-1.0, 1.0] {
        let pts = [
            v(sx * 0.72, -0.62, 1.35),
            v(sx * 1.1, -0.35, 2.2),
            v(sx * 1.62, 0.5, 2.75),
            v(sx * 1.85, 1.35, 3.3),
            v(sx * 1.6, 1.75, 4.25),
        ]
        .into_iter()
        .map(|p| ll.p(p))
        .collect::<Vec<_>>();
        let qq = spline(&pts, 8);
        let rs = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[0.52, 0.46, 0.36, cfg.pick(0.3, 0.46)]))
            .collect::<Vec<_>>();
        ops.push(add(limb(&pts, &[0.52, 0.5, cfg.pick(0.41, 0.5), cfg.pick(0.35, 0.48), cfg.pick(0.3, 0.46)], 8), 0.06));
        for j in (2..(qq.len() as f64 * 0.72) as usize).step_by(3) {
            let a = (qq[j + 1] - qq[j - 1]).unit();
            let e1 = a.cross(v(1.0, 0.1, 0.2)).unit();
            let e2 = a.cross(e1);
            ops.push(add(
                limb(
                    &linspace(0.0, 2.0 * PI, 9)
                        .map(|t| qq[j] + (e1 * t.cos() + e2 * t.sin()) * (rs[j] - 0.04))
                        .collect::<Vec<_>>(),
                    &vec![cfg.pick(0.13, 0.2); 9],
                    2,
                ),
                0.05,
            ));
        }
    }
    g.apply_ops(&ops);
    g.add(Sphere(ll.p(v(0.0, -1.18, 1.22)), cfg.r_feature(0.3)), 0.05); // jewel on the brow
}

/// Great helm lying on its side.
fn helm(cfg: &Cfg, f: &mut Field, c: V3, mm: M3) {
    let ll = Local { c: c, r: mm, s: 1.0 };
    let fn_ = move |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let V3([x, y, z]) = mm.inv(d);
        let r = ((x / 1.0).powi(2) + (y / 1.12).powi(2)).sqrt();
        let rr = 1.62 - 0.12 * z.clamp(0.0, 3.0) - 0.1 * (-z).clamp(0.0, 2.0);
        let th = x.atan2(-y);
        let rel = 0.13 * (-((z - 0.42) / 0.2).powi(2)).exp()
            + (if th.abs() < 1.2 { 0.13 * (-(th * r / 0.24).powi(2)).exp() } else { 0.0 });
        let d = smax(r - rr - rel, (z - 0.1).abs() - 1.85, 0.25);
        let slit = ((z - 0.42).abs() - 0.15).max((th.abs() - 0.55).abs() - 0.38).max(1.1 - r);
        let inside = (r - rr + cfg.pick(0.5, 0.75)).max(z - 1.0);
        d.max(-slit).max(-inside) * 0.8
    };
    f.add(Func(fn_, c - V3::splat(2.9), c + V3::splat(2.9)), 0.06);
    if !cfg.fdm {
        for x in [0.45_f64, 0.8, 1.15] {
            for z in [-0.55, -1.0] {
                f.sub(ll.sphere(v(x, -(1.0 - (x / 1.62).powi(2)).max(0.0).sqrt() * 1.84, z), 0.17), 0.02);
            }
        }
    }
}

/// Arming sword lying down: tip, direction toward the pommel, normal of the flat.
fn sword(cfg: &Cfg, f: &mut Field, tip: V3, d: V3, flat: V3, ll: f64) {
    let (d, flat) = (d.unit(), flat.unit());
    let s = d.cross(flat);
    let mm = M3([s, flat, d]);
    let t = cfg.pick(0.34, 0.48);
    f.add(Cuboid(tip + d * (ll / 2.0 + 0.4), v(0.62, t, ll / 2.0 - 0.4), 0.12, mm), 0.03);
    f.add(Cone(tip, tip + d * 0.9, 0.25, 0.5), 0.15);
    f.sub(Cone(tip + d * 1.4 + flat * (t + 0.08), tip + d * (ll - 0.4) + flat * (t + 0.08), 0.2, 0.2), 0.04);
    let g = tip + d * ll;
    f.add(
        limb(&[g - s * 1.75 - d * 0.25, g, g + s * 1.75 - d * 0.25], &[cfg.pick(0.36, 0.48), 0.5, cfg.pick(0.36, 0.48)], 4),
        0.06,
    );
    f.add(Cone(g, g + d * 2.3, cfg.r_haft(0.36), cfg.r_haft(0.36)), 0.05);
    for j in 0..5 {
        f.add(Ellipsoid(g + d * (0.5 + 0.38 * j as f64), v(0.44, 0.44, 0.14), mm), 0.05);
    }
    f.add(Ellipsoid(g + d * 2.65, v(0.62, 0.4, 0.62), mm), 0.08);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 71;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-12.4, -12.4, hh - 0.6), v(12.4, 12.4, hh + 33.0), cfg.vox(cfg.pick(0.12, 0.13)));
    steps(&mut f, hh);
    let zs = STEP[1][3];
    // gown and body; the weight is on the right leg, the left foot steps out
    let waist = vec![-0.35, 0.35];
    f.add(gown(hh, &waist, zs), 0.05);
    let mut ops = vec![
        add(
            limb(
                &[pp(-0.35, 0.35, 15.6), pp(-0.3, 0.2, 17.2), pp(-0.1, 0.0, 18.9), pp(0.0, 0.15, 20.6)],
                &[1.35, 1.22, 1.55, 1.35],
                6,
            ),
            0.5,
        ),
        add(Ellipsoid(pp(-0.05, 0.05, 19.6), v(1.95, 1.3, 1.75), rot(0.0, 4.0, 0.0)), 0.5),
        add(limb(&[pp(-2.05, 0.2, 20.95), pp(0.0, 0.2, 21.4), pp(2.05, 0.2, 21.25)], &[0.74, 0.8, 0.74], 6), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pp(sx * 0.82 - 0.05, -0.95, 19.35), v(0.84, 0.72, 0.8), M3::ID), 0.4));
    }
    f.apply_ops(&ops);
    // slipper under the hem
    f.apply_ops(&vec![
        add(
            limb(
                &[pp(1.25, -2.6, 2.75), pp(1.5, -4.0, 2.5), pp(1.75, -5.2, 2.1), pp(1.9, -6.0, 2.0)],
                &[0.85, 0.74, 0.52, 0.3],
                6,
            ),
            0.15,
        ),
        add(limb(&[pp(0.75, -3.95, 2.45), pp(1.45, -3.75, 3.2), pp(2.2, -3.85, 2.45)], &[0.24, 0.26, 0.24], 6), 0.06),
        add(Sphere(pp(1.5, -4.05, 3.2), cfg.r_feature(0.34)), 0.05),
    ]);
    // neckline and lacing of the bodice, boning, girdle with its pendant
    for sx in [-1.0, 1.0] {
        for [dx, r] in [[0.95, 0.13], [1.55, 0.12]] {
            let pts = [[0.55, 16.5], [0.6, 17.4], [0.85, 18.3]]
                .into_iter()
                .map(|[w, z]| f.surface_point(pp(sx * dx * w - 0.2, 0.2, z), v(0.0, -1.0, 0.0), 4.0))
                .collect::<Vec<_>>();
            let pts = pts.into_iter().flatten().collect::<Vec<_>>();
            if pts.len() == 3 {
                f.add(limb(&pts, &vec![cfg.pick(r, 0.2); 3], 4), 0.05);
            }
        }
    }
    let mut pts = Vec::new();
    for [x, z] in [[-2.15, 20.75], [-1.75, 20.2], [-1.0, 20.05], [-0.05, 19.65], [0.9, 20.1], [1.7, 20.35], [2.15, 20.95]] {
        // sweetheart neckline
        if let Some(p) = f.surface_point(pp(x, 0.2, z), v(0.0, -1.0, 0.0), 4.0) {
            pts.push(p);
        }
    }
    if pts.len() > 3 {
        f.add(limb(&pts, &vec![cfg.pick(0.24, 0.32); pts.len()], 5), 0.05);
    }
    for j in 0..4 {
        // lacing
        let z = 16.9 + 0.62 * j as f64;
        let c = [[-1.0, 0.0], [1.0, 1.0], [1.0, 0.0], [-1.0, 1.0]]
            .into_iter()
            .map(|[s, k]| f.surface_point(pp(-0.25 + s * 0.42, 0.2, z + 0.24 * k), v(0.0, -1.0, 0.0), 4.0))
            .collect::<Vec<_>>();
        if let (false, [Some(a), Some(b), Some(c), Some(d)]) = (cfg.fdm, &c[..]) {
            f.add(limb(&[*a, *b], &[0.13, 0.13], 2), 0.03);
            f.add(limb(&[*c, *d], &[0.13, 0.13], 2), 0.03);
        }
    }
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 25) {
        // girdle, dipping to a point at the front
        let o = pp(waist[0], waist[1], 15.95 - 0.75 * a.cos().max(0.0).powi(3));
        if let Some(p) = f.surface_point(o, v(a.sin(), -a.cos(), 0.0), 5.0) {
            ring.push(p);
        }
    }
    f.add(limb(&ring, &vec![cfg.pick(0.32, 0.38); ring.len()], 3), 0.05);
    for p in ring[1..ring.len() - 1].iter().copied().step_by(2).collect::<Vec<_>>().iter().copied() {
        f.add(
            Sphere(p + (p - pp(waist[0], waist[1], 15.8)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit() * 0.22, cfg.pick(0.3, 0.42)),
            0.04,
        );
    }
    let p = ring[0];
    f.add(Ellipsoid(p + v(0.0, -0.2, -0.2), v(0.5, 0.3, 0.62), M3::ID), 0.05);
    let drop = (0..5)
        .map(|j| f.surface_point(v(p[0] + 0.05 * j as f64, waist[1], p[2] - 0.8 - 0.55 * j as f64), v(0.0, -1.0, 0.0), 6.0))
        .collect::<Vec<_>>();
    for (j, q) in drop.into_iter().flatten().collect::<Vec<_>>().iter().copied().enumerate() {
        f.add(Sphere(q + v(0.0, -0.05, 0.0), cfg.r_feature(if j < 4 { 0.27 } else { 0.42 })), 0.06);
    }
    // wings, unevenly raised, and the tail
    for [sx, up] in [[-1.0, 0.0], [1.0, 1.4]] {
        f.apply_ops(&wing(cfg, sx, pp(sx * 0.85, 1.25, 19.8), up));
    }
    let tail = vec![
        pp(-1.0, 4.4, 4.6),
        pp(-3.6, 6.6, 2.9),
        pp(-7.2, 5.6, 1.6),
        pp(-9.4, 2.0, 1.5),
        pp(-9.3, -1.6, 2.4),
        pp(-8.0, -3.8, 4.4),
        pp(-7.9, -4.3, 6.8),
        pp(-8.9, -3.7, 8.6),
    ];
    f.add(limb(&tail, &[0.75, 0.68, 0.6, 0.54, 0.48, 0.44, 0.42, 0.42], 6), 0.2);
    let d = (tail[tail.len() - 1] - tail[tail.len() - 2]).unit();
    let s = (v(1.0, 0.25, 0.0) - d * v(1.0, 0.25, 0.0).dot(d)).unit();
    let e = tail[tail.len() - 1];
    let th = cfg.pick(0.3, 0.45);
    for sg in [-1.0, 1.0] {
        // spade
        f.apply_ops(
            &[
                limb(
                    &[e + d * 2.4, e + d * 1.3 + s * sg * 0.75, e + d * 0.2 + s * sg * 1.2, e - d * 0.45 + s * sg * 1.25],
                    &[cfg.pick(0.3, 0.46), th, th, cfg.pick(0.3, 0.46)],
                    5,
                ),
                limb(&[e + d * 1.6, e + d * 0.9 + s * sg * 0.45, e + d * 0.25 + s * sg * 0.6, e], &vec![th; 4], 4),
            ]
            .into_iter()
            .map(|o| add(o, 0.08))
            .collect::<Vec<_>>(),
        );
    }
    f.add(Cone(e - d * 0.2, e + d * 2.2, 0.42, cfg.pick(0.3, 0.46)), 0.1);
    // head, arms and mask in a finer field
    let mut g = Field::new(v(-6.4, -8.0, hh + 15.0), v(9.2, 4.8, hh + 30.4), cfg.vox(cfg.pick(0.085, 0.1)));
    let hc = pp(0.1, -0.25, 24.35);
    let ll = Local { c: hc, r: rot(0.0, 0.0, -12.0) * rot(5.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0), s: 1.0 };
    let mut ops = vec![
        add(limb(&[pp(0.0, 0.2, 21.2), pp(0.0, 0.05, 22.2), hc + v(0.0, 0.25, -0.6)], &[0.82, 0.68, 0.74], 6), 0.0),
        add(limb(&[pp(-1.4, 0.1, 21.35), pp(0.0, 0.0, 21.5), pp(1.4, 0.1, 21.55)], &[0.6, 0.66, 0.6], 6), 0.4),
    ];
    for i in 0..cfg.choose(9, 7) {
        // necklace
        let a = (-96.0 + 192.0 * i as f64 / cfg.pick(8.0, 6.0)).to_radians();
        ops.push(add(Sphere(pp(0.86 * a.sin(), 0.1 - 0.84 * a.cos(), 21.85 - 0.5 * a.cos()), cfg.pick(0.3, 0.42)), 0.05));
    }
    let arm_r = [pp(-2.15, 0.15, 21.0), pp(-3.7, -0.9, 17.4), pp(-3.5, -4.7, 18.9)];
    let arm_l = [pp(2.15, 0.15, 21.3), pp(4.6, 0.1, 18.2), pp(5.7, -2.9, 20.7)];
    for [sh, el, wr] in [arm_r, arm_l] {
        ops.push(add(limb(&[sh, (sh + el) / 2.0 + v(0.0, -0.05, 0.05), el], &[0.82, 0.66, 0.54], 6), 0.2));
        ops.push(add(limb(&[el, el + (wr - el) * 0.3, el + (wr - el) * 0.7, wr], &[0.54, 0.62, 0.48, 0.4], 6), 0.12));
        let a = (wr - el).unit();
        let e1 = a.cross(v(0.2, 0.3, 1.0)).unit();
        let e2 = a.cross(e1);
        for (u, r, w) in [(0.84, 0.47, 0.17), (0.76, 0.5, 0.14)] {
            // cuff
            let q = el + (wr - el) * u;
            ops.push(add(
                limb(
                    &linspace(0.0, 2.0 * PI, 13).map(|t| q + (e1 * t.cos() + e2 * t.sin()) * r).collect::<Vec<_>>(),
                    &vec![cfg.pick(w, 0.2); 13],
                    2,
                ),
                0.03,
            ));
        }
        for u in [0.22, 0.5, 0.78] {
            // folds at the elbow
            let q = sh + (el - sh) * (0.62 + 0.4 * u);
            let ax = (el - sh).unit();
            let c1 = ax.cross(v(0.1, 1.0, 0.2)).unit();
            let c2 = ax.cross(c1);
            ops.push(add(
                limb(
                    &linspace(0.3 + u, 3.6 + u, 8)
                        .map(|t| q + (c1 * t.cos() + c2 * t.sin()) * 0.56 + ax * 0.2 * t.sin())
                        .collect::<Vec<_>>(),
                    &[0.1, 0.16, 0.18, 0.18, 0.18, 0.18, 0.16, 0.1],
                    2,
                ),
                0.12,
            ));
        }
    }
    claws::slim_hand(cfg, &mut ops, arm_r[2], v(0.18, -1.0, 0.12), v(0.1, 0.1, 1.0), v(-1.0, 0.0, 0.0), 0.4, 1.0, 0.92);
    let grip = claws::slim_hand(
        cfg,
        &mut ops,
        arm_l[2],
        v(-0.1, -0.75, 0.62),
        v(-0.35, -0.55, -0.75),
        v(-1.0, 0.0, 0.1),
        1.0,
        0.35,
        0.92,
    );
    // nails on the beckoning hand are left to the fingertips; the mask stands on its stick above the left hand
    let sd = v(0.16, -0.12, 1.0).unit();
    let s0 = grip + v(-0.05, -0.62, -0.75);
    let mc = s0 + sd * 5.0;
    ops.push(add(Cone(s0 - sd * 0.9, mc - sd * 1.0, cfg.r_haft(0.32), cfg.r_haft(0.32)), 0.05));
    ops.push(add(Sphere(s0 - sd * 0.95, cfg.r_feature(0.42)), 0.05));
    g.apply_ops(&ops);
    let mr = rot(0.0, 0.0, 14.0) * rot(4.0, 0.0, 0.0) * rot(0.0, 12.0, 0.0);
    let ml = Local { c: mc + mr * v(0.0, 0.75, 0.2), r: mr, s: 0.98 };
    let mt = cfg.pick(0.95, 3.0); // solid behind for FDM
    let blank = [
        vec![
            add(ml.ell(v(0.0, 0.0, 0.15), v(1.22, 1.32, 1.62), M3::ID), 0.0),
            add(ml.ell(v(0.0, -0.35, -0.75), v(0.95, 0.95, 1.05), M3::ID), 0.3),
        ],
        face(cfg, &ml, true),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let mut q = Field::new(ml.c - V3::splat(2.6), ml.c + V3::splat(2.6), g.h);
    q.apply_ops(&blank);
    // a shell of the face only: the front of the form, hollow behind
    let mut back = Field::new(ml.c - V3::splat(2.6), ml.c + V3::splat(2.6), g.h);
    back.apply_ops(&vec![
        add(ml.ell(v(0.0, 0.0, 0.15), v(1.22, 1.32, 1.62), M3::ID), 0.0),
        add(ml.ell(v(0.0, -0.35, -0.75), v(0.95, 0.95, 1.05), M3::ID), 0.3),
    ]);
    q.map(|p, d| {
        d.max(-(back.sample(p) + mt))
            .max(mr.0[1][0] * (p[0] - ml.c[0]) + mr.0[1][1] * (p[1] - ml.c[1]) + mr.0[1][2] * (p[2] - ml.c[2]) + 0.35)
    });
    let shell = |p: V3| q.sample(p);
    g.add(Func(shell, ml.c - V3::splat(2.4), ml.c + V3::splat(2.4)), 0.0);
    // rim
    g.add(
        limb(
            &linspace(-2.0, 2.0, 15).map(|a| ml.p(v(1.2 * a.sin(), -0.32, 0.15 + 1.62 * a.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.24, 0.3); 15],
            3,
        ),
        0.04,
    );
    for a in [-0.7_f64, -0.35, 0.0, 0.35, 0.7] {
        // plumes along the top of the mask
        let o = ml.p(v(1.2 * a.sin(), -0.3, 0.15 + 1.62 * a.cos()));
        let vv = mr * v(a.sin(), 0.1, a.cos());
        let ln = 1.5 - 0.5 * a.abs();
        g.add(
            limb(
                &[o, o + vv * ln * 0.55, o + vv * ln + mr * v(0.35, 0.1, 0.0)],
                &[cfg.pick(0.3, 0.5), cfg.pick(0.38, 0.52), cfg.pick(0.27, 0.48)],
                4,
            ),
            0.05,
        );
    }
    head(cfg, &mut g, &ll, hh);
    // standing collar behind the head: a fan of points between ribs
    let cc = pp(0.0, 0.35, 21.3);
    let collar = |p: V3| {
        let (x, y, z) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let th = x.atan2(y); // 0 at the back
        let r = x.hypot(y * 1.08);
        let rs = 1.55 + 0.62 * z.clamp(-0.5, 4.0).powi(1) * 0.8;
        let tp = 2.55 + 0.45 * (3.0 * th).cos().abs() - 0.9 * (th.abs() - 1.2).clamp(0.0, 1.0);
        let rib = 0.14 * (-((3.0 * th + PI / 2.0).sin() * r / 3.0 / 0.16).powi(2)).exp();
        smax(
            smax(((r - rs).abs() - cfg.pick(0.32, 0.54) - rib) * 0.82, (th.abs() - 1.95) * r.max(0.6), 0.12),
            ((z - tp) * 0.85).max(-0.9 - z),
            0.12,
        )
    };
    g.add(Func(collar, cc - v(5.0, 5.0, 1.2), cc + v(5.0, 5.0, 3.6)), 0.08);
    let head_top = ll.p(v(0.0, 0.4, 1.85))[2] - hh;
    // on the steps: great helm, sword, goblet, rose petals
    helm(cfg, &mut f, pp(6.6, -6.4, 1.62), rot(0.0, 0.0, 38.0) * rot(-78.0, 0.0, 0.0) * rot(0.0, 0.0, 20.0));
    sword(cfg, &mut f, pp(3.6, -8.9, 0.6), v(-1.0, 0.2, 0.09), v(0.09, 0.0, 1.0), 6.2);
    let (a, b) = (pp(8.0, 2.0, 1.55), pp(8.4, 0.1, 1.6)); // empty goblet on its side
    let d = (b - a).unit();
    f.apply_ops(&vec![
        add(Ellipsoid(a, v(0.85, 0.85, 0.3), M3([d.cross(v(0.0, 0.0, 1.0)), d.cross(v(0.0, 0.0, 1.0)).cross(d), d])), 0.04),
        add(Cone(a, b, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.12),
        add(limb(&[b - d * 0.1, b + d * 0.5, b + d * 1.4], &[0.42, 0.85, 0.92], 5), 0.08),
        sub(Cone(b + d * 1.5, b + d * 3.2, 0.4, 0.55), 0.05),
    ]);
    for _ in 0..16 {
        // petals
        let a = rng.uniform(-2.3, 2.3);
        let r = rng.uniform(5.3, 8.9);
        let (x, y) = (r * a.sin(), 1.0 - r * a.cos());
        if x.hypot(y) > r_top - 1.0 || (x - 6.6).hypot(y + 6.4) < 2.6 || x > 6.2 || ((y + 8.4).abs() < 0.9 && x.abs() < 5.0) {
            continue;
        }
        if let Some(tp) = f.surface_point(pp(x, y, -0.4), v(0.0, 0.0, 1.0), 4.0) {
            if tp[2] < hh + 2.2 {
                f.add(
                    Ellipsoid(
                        tp + v(0.0, 0.0, 0.1),
                        v(cfg.pick(0.5, 0.6), 0.36, cfg.pick(0.17, 0.26)),
                        rot(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), rng.uniform(0.0, 180.0)),
                    ),
                    0.05,
                );
            }
        }
    }
    if cfg.fdm {
        for (q, sigma, grow) in [(&mut f, 0.7, 0.1), (&mut g, 0.6, 0.08)] {
            q.map(|_, d| d.clamp(-1.0, 1.0));
            q.blur(sigma);
            q.map(|_, d| d - grow);
        }
    }
    if !cfg.fdm {
        f.map(|_, d| d - 0.015);
        g.map(|_, d| d - 0.03);
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 0.6 { r_top - 0.25 } else { rr - 0.12 })));
    for q in [&mut f, &mut g] {
        q.map(|_, d| if d == 0.0 { 0.0001 } else { d });
        q.fill_voids();
    }
    let m = f.to_solid()?.union(&g.to_solid()?);
    let mut out = textured_base(diam, Style::Flagstone, seed, cfg)?;
    for q in m.decompose() {
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            out = out.union(&q); // without the crumbs that touch nothing
        }
    }
    figure(out, &[("head_top", head_top)])
}
