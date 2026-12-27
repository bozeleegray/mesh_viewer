//! Wendigo, Medium, 25 mm base: the starved winter hunter of Algonquian folklore, leaning out from behind a dead tree
//! over the snow where its last victim went under.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::monster::num::{arange, arclen, largest, smoothstep};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const TRACKS: [V3; 2] = [v(-3.3, -7.2, 0.15), v(0.2, 9.0, -0.1)];
const TREE: [f64; 2] = [7.0, 6.0];

/// Seamless tapered tube along a spline; on FDM no part of it is thinner than the minimum feature.
fn limb(cfg: &Cfg, pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let cfg = *cfg;
    let q = spline(pts, n);
    let r = linspace(0.0, 1.0, q.len()).map(|a| interp(a, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs)).collect::<Vec<_>>();
    Tube::new(&q, &(if cfg.fdm { r.iter().map(|&a| a.max(0.52)).collect::<Vec<_>>() } else { r }), true)
}

/// A lock of matted hair from p along d: broad at the root, its pointed end carried by `bend`.
fn lock(cfg: &Cfg, p: V3, d: V3, bend: V3, ln: f64, r: f64) -> impl Prim {
    let (p, d, bend) = (p, d.unit(), bend);
    limb(
        cfg,
        &[p - d * 0.5, p + d * ln * 0.3 + bend * 0.08, p + d * ln * 0.65 + bend * 0.42, p + d * ln * 0.88 + bend * 0.78, p + d * ln + bend],
        &[r, r * 1.15, r * 0.98, r * 0.8, 0.27],
        4,
    )
}

/// Height of the snow above the base top as a function of (x, y).
fn snow(r_top: f64, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync {
    let (n1, n2, n3) = (Arc::new(Noise2::new(4.2, seed)), Arc::new(Noise2::new(1.3, seed + 1)), Arc::new(Noise2::new(0.45, seed + 2)));
    let lim = r_top - 0.25;
    move |x: f64, y: f64| {
        let r = (x * x + y * y).sqrt();
        let z = 0.75 + 0.35 * n1.at(x, y) + 0.09 * n2.at(x, y) + 0.025 * n3.at(x, y);
        let mut z = z + 0.13 * (2.6 * (0.8 * y - 0.45 * x) + 1.6 * n1.at(x + 7.0, y)).sin() * smoothstep(-0.3, 0.5, n1.at(x, y + 5.0)); // sastrugi
        for (cx, cy, a, sx, sy) in
            [(TREE[0], TREE[1], 1.5, 2.6, 2.4), (-7.6, 4.6, 1.3, 2.4, 2.2), (6.0, -6.4, 0.9, 2.0, 1.8), (-8.0, -4.0, 0.6, 2.4, 2.8)]
        {
            z = z + a * (-((x - cx) / sx).powi(2) - ((y - cy) / sy).powi(2)).exp();
        }
        for V3([cx, cy, a]) in TRACKS {
            // cloven tracks with a pushed-up rim
            let (u, vv) = (a.cos() * (x - cx) + a.sin() * (y - cy), -a.sin() * (x - cx) + a.cos() * (y - cy));
            let e = (((u.abs() - 0.62) / 0.42).powi(2) + ((vv + 0.3 * u.abs()) / 1.15).powi(2)).sqrt() - 1.0;
            z = z - 0.55 * smoothstep(0.3, -0.5, e) + 0.1 * (-((e - 0.9) / 0.4).powi(2)).exp();
        }
        z.max(0.12) * smoothstep(lim + 0.2, lim - 1.8, r).powf(0.6)
    }
}

/// Hooked claw from p along d, its point carried by `down`.
fn claw(cfg: &Cfg, f: &mut Field, p: V3, d: V3, down: V3, ln: f64, r: f64) {
    f.add(
        limb(
            cfg,
            &[
                p - d * 0.25,
                p + d * ln * 0.4 + down * 0.05 * ln,
                p + d * ln * 0.75 + down * 0.25 * ln,
                p + d * ln * 0.92 + down * 0.62 * ln,
            ],
            &[r, r * 0.98, r * 0.94, 0.25],
            5,
        ),
        0.05,
    );
}

/// Spread, long-fingered hand. W: wrist; fwd: towards the knuckles; palm: palm normal; thumb: side of the thumb.
fn open_hand(cfg: &Cfg, f: &mut Field, w: V3, fwd: V3, palm: V3, s: f64, thumb: f64) {
    let fwd = fwd.unit();
    let side = fwd.cross(palm).unit() * thumb;
    let palm = (palm - fwd * palm.dot(fwd)).unit();
    let c = w + fwd * 1.15 * s;
    f.add(Ellipsoid(c, v(0.95, 1.35, 0.5) * s, M3([side, fwd, palm])), 0.35);
    for (i, a) in [0.42, 0.13, -0.16, -0.48].into_iter().enumerate() {
        let d = (fwd * f64::cos(a) + side * f64::sin(a) * 1.25).unit();
        let k0 = w + (fwd * (1.95 - 0.12 * (i as f64 - 1.3).abs()) + side * (0.78 - 0.52 * i as f64)) * s;
        let ln = [1.0, 1.12, 1.06, 0.88][i] * s;
        let b = 0.12 + 0.1 * i as f64;
        let k1 = k0 + (d - palm * 0.28).unit() * 1.55 * ln;
        let k2 = k1 + (d + palm * (0.55 + b)).unit() * 1.3 * ln;
        let k3 = k2 + (d + palm * (1.25 + b)).unit() * 0.8 * ln;
        f.add(
            limb(cfg, &[w + fwd * 0.5 * s + side * (0.3 - 0.2 * i as f64) * s - palm * 0.2 * s, k0 - palm * 0.12], &[0.3, 0.38], 3),
            0.15,
        ); // tendon
        f.add(limb(cfg, &[k0, (k0 + k1) / 2.0, k1], &[0.46, 0.36, 0.42], 2), 0.12);
        f.add(limb(cfg, &[k1, (k1 + k2) / 2.0, k2], &[0.42, 0.34, 0.4], 2), 0.06);
        f.add(limb(cfg, &[k2, k3], &[0.4, 0.38], 2), 0.06);
        for (q, r) in [(k0 - palm * 0.12, 0.5), (k1 - palm * 0.08, 0.47), (k2, 0.43)] {
            f.add(Sphere(q, r), 0.1);
        }
        claw(cfg, f, k3, (k3 - k2).unit(), (palm - fwd * 0.5).unit(), 1.75 * ln, cfg.r_feature(0.45));
    }
    let t0 = w + (fwd * 0.7 + side * 0.65) * s;
    let t1 = t0 + (fwd * 0.6 + side + palm * 0.35).unit() * 1.4 * s;
    let t2 = t1 + (fwd * 0.9 + side * 0.4 + palm * 0.6).unit() * 1.05 * s;
    f.add(limb(cfg, &[t0, t1, t2], &[0.48, 0.44, 0.38], 3), 0.15);
    f.add(Sphere(t1, 0.48), 0.08);
    claw(cfg, f, t2, (t2 - t1).unit(), palm, 1.5 * s, cfg.r_feature(0.42));
}

/// Hand laid on a trunk (axis point, axis direction, radius), long fingers wrapped round it, claws in the bark.
fn grip_hand(cfg: &Cfg, f: &mut Field, w: V3, axis_pt: V3, axis: V3, rad: f64) {
    let ax = axis.unit();
    let o = w - axis_pt;
    let o = (o - ax * o.dot(ax)).unit(); // from the trunk out to the wrist
    let tg = ax.cross(o);
    let p = |a: f64, z: f64, lift: f64| {
        let c = axis_pt + ax * ((w - axis_pt).dot(ax) + z);
        c + (o * a.cos() + tg * a.sin()) * (rad + lift)
    };
    f.add(limb(cfg, &[w, p(0.15, 0.5, 0.5), p(0.5, 0.75, 0.42)], &[0.72, 0.85, 0.75], 4), 0.3);
    for i in 0..4 {
        let (z0, z1) = (1.35 - 0.62 * i as f64, 2.1 - 1.12 * i as f64);
        let reach = [2.6, 2.85, 2.7, 2.35][i];
        let an = linspace(0.45, reach, 7).collect::<Vec<_>>();
        let zs = linspace(0.0, 1.0, 7).map(|a| a.powf(0.7)).map(|a| (z1 - z0) * a).map(|a| z0 + a).collect::<Vec<_>>();
        let lift = vec![0.5, 0.72, 0.42, 0.52, 0.36, 0.42, 0.3];
        let pts = an.iter().copied().zip(zs.iter().copied()).zip(lift.iter().copied()).map(|((a, z), q)| p(a, z, q)).collect::<Vec<_>>();
        f.add(limb(cfg, &pts, &[0.44, 0.48, 0.37, 0.45, 0.36, 0.42, 0.37], 3), 0.08);
        let d = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
        let inw = (axis_pt + ax * (pts[pts.len() - 1] - axis_pt).dot(ax) - pts[pts.len() - 1]).unit();
        claw(cfg, f, pts[pts.len() - 1], (d + inw * 0.15).unit(), inw, 1.35, cfg.r_feature(0.42));
    }
    let pts = vec![p(0.0, 0.7, 0.55), p(-0.6, 1.6, 0.6), p(-1.2, 2.1, 0.42), p(-1.6, 2.35, 0.3)];
    f.add(limb(cfg, &pts, &[0.5, 0.48, 0.42, 0.37], 4), 0.12);
    claw(
        cfg,
        f,
        pts[pts.len() - 1],
        (pts[pts.len() - 1] - pts[pts.len() - 2]).unit(),
        -(o * 1.6f64.cos() - tg * 1.6f64.sin()).unit(),
        1.2,
        cfg.r_feature(0.42),
    );
}

/// One antler in the skull frame: pedicle, burr, a beam sweeping back, out and up, and curved tines.
fn antler(cfg: &Cfg, f: &mut Field, p: impl Fn(f64, f64, f64) -> V3, sx: f64) {
    let k = if sx > 0.0 { 1.0 } else { 0.94 };
    let beam = vec![v(0.72, 0.35, 0.85), v(1.15, 0.95, 2.0), v(2.5, 2.0, 3.5), v(4.0, 2.5, 5.2), v(4.7, 1.9, 7.1), v(4.4, 0.9, 8.9 * k)];
    let b = beam.iter().copied().map(|V3([x, y, z])| p(sx * x, y, z)).collect::<Vec<_>>();
    f.add(limb(cfg, &b, &[0.62, 0.6, 0.56, 0.52, 0.45, 0.28], 6), 0.15);
    let d = (b[1] - b[0]).unit();
    for j in 0..9 {
        // burr: a knobbed ring at the root
        let mm = basis(d, v(0.0, 1.0, 0.0));
        let q = 2.0 * PI * j as f64 / 9.0;
        f.add(Sphere(b[0] + d * 0.55 + (mm.0[0] * q.cos() + mm.0[1] * q.sin()) * 0.58, cfg.pick(0.31, 0.45)), 0.12);
    }
    let mut tines = vec![
        (1.0, v(1.5, -0.9, 2.4), v(1.75, -2.1, 3.5), 0.44),
        (2.0, v(3.0, 0.9, 4.5), v(2.8, 0.1, 6.2), 0.42),
        (3.0, v(5.2, 2.9, 6.1), v(5.7, 2.7, 7.6), 0.4),
        (4.0, v(4.2, 2.6, 8.2), v(3.7, 2.9, 9.5), 0.38),
        (3.0, v(3.4, 1.9, 6.3), v(2.9, 1.9, 7.5), 0.38),
    ];
    if sx < 0.0 {
        tines.truncate(4);
        tines[2] = (3.0, v(4.7, 2.8, 5.7), v(5.0, 2.9, 6.3), 0.42); // snapped short
    }
    for (i, m, e, r) in tines.iter().copied() {
        f.add(
            limb(
                cfg,
                &[b[i as usize], p(sx * m[0], m[1], m[2]), p(sx * e[0], e[1], e[2])],
                &[r + 0.05, r + 0.02, if m[2] != 5.7 { 0.28 } else { 0.38 }],
                5,
            ),
            0.18,
        );
    }
}

/// Bare deer skull with a hanging lower jaw. Local frame: -y forward, z up, millimetres.
fn skull(cfg: &Cfg, f: &mut Field, c: V3, m: M3) -> impl Fn(f64, f64, f64) -> V3 {
    let p = move |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let e = |q: V3, r: V3, rm: Option<M3>| Ellipsoid(p(q[0], q[1], q[2]), r, rm.map_or(m, |rm| m * rm));
    let mut ops = vec![
        add(e(v(0.0, 0.75, 0.1), v(1.3, 1.6, 1.2), None), 0.0),
        add(e(v(0.0, -0.5, 0.35), v(1.25, 1.2, 0.85), None), 0.5),
        add(limb(cfg, &[p(0.0, -0.8, 0.42), p(0.0, -2.6, 0.0), p(0.0, -4.6, -0.62)], &[0.8, 0.66, 0.48], 4), 0.4),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(
            limb(
                cfg,
                &[p(sx * 0.62, -0.9, -0.35), p(sx * 0.55, -2.4, -0.6), p(sx * 0.36, -4.0, -0.95), p(sx * 0.24, -5.3, -1.1)],
                &[0.64, 0.58, 0.5, 0.42],
                4,
            ),
            0.25,
        ));
    }
    f.apply_ops(&ops);
    f.sub(e(v(0.0, -4.35, -0.12), v(0.28, 0.95, 0.3), Some(rot(16.0, 0.0, 0.0))), 0.12); // nasal opening
    f.sub(e(v(0.0, -2.9, -1.35), v(0.3, 1.8, 0.3), Some(rot(12.0, 0.0, 0.0))), 0.15); // palate
    f.sub(limb(cfg, &[p(0.0, 1.6, 1.25), p(0.0, 0.4, 1.36), p(0.0, -0.7, 1.22), p(0.0, -2.6, 0.7)], &vec![0.1; 4], 4), 0.12); // suture
    let (j0, a) = (v(0.0, 0.55, -0.75), 0.42);
    let rj = rot(f64::to_degrees(a), 0.0, 0.0);
    let j =
        |x: f64, y: f64, z: f64| p((j0 + rj * (v(x, y, z) - j0))[0], (j0 + rj * (v(x, y, z) - j0))[1], (j0 + rj * (v(x, y, z) - j0))[2]);
    for sx in [-1.0, 1.0] {
        let oc = v(sx * 1.02, -0.75, 0.3);
        let out = (m * v(sx * 0.88, -0.45, 0.12)).unit();
        f.add(
            Ring(
                p((oc + v(sx * 0.12, -0.02, 0.0))[0], (oc + v(sx * 0.12, -0.02, 0.0))[1], (oc + v(sx * 0.12, -0.02, 0.0))[2]),
                out.unit(),
                0.74,
                cfg.pick(0.29, 0.42),
            ),
            0.16,
        ); // orbital ring
        f.sub(Ellipsoid(p(oc[0], oc[1], oc[2]) + out * 0.3, v(0.56, 0.56, 0.86), basis(out, m.0[2])), 0.08);
        f.add(
            limb(
                cfg,
                &[p(sx * 0.95, -1.6, -0.35), p(sx * 1.38, -0.6, -0.62), p(sx * 1.42, 0.4, -0.42), p(sx * 1.15, 1.1, -0.15)],
                &[0.36, 0.38, 0.36, 0.38],
                4,
            ),
            0.15,
        ); // cheekbone
        f.sub(e(v(sx * 0.92, -2.15, 0.02), v(0.2, 0.55, 0.22), Some(rot(12.0, 0.0, 0.0))), 0.12); // pit before the eye
        f.add(e(v(sx * 0.55, 1.85, -0.5), v(0.42, 0.42, 0.5), None), 0.2); // occipital knob
        for i in 0..5 {
            // upper grinders
            let y = -1.25 - 0.47 * i as f64;
            f.add(
                limb(
                    cfg,
                    &[
                        p(sx * (0.66 - 0.03 * i as f64), y, -0.8 - 0.06 * i as f64),
                        p(sx * (0.66 - 0.03 * i as f64), y, -1.28 - 0.06 * i as f64),
                    ],
                    &[0.3, 0.27],
                    2,
                ),
                0.05,
            );
        }
        // lower jaw: ramus up to the joint, blade, grinders and front teeth
        f.add(
            limb(
                cfg,
                &[
                    j(sx * 1.05, 0.5, -0.6),
                    j(sx * 0.98, 0.45, -1.7),
                    j(sx * 0.7, -1.6, -1.75),
                    j(sx * 0.4, -3.6, -1.7),
                    j(sx * 0.18, -4.9, -1.55),
                ],
                &[0.42, 0.52, 0.45, 0.37, 0.4],
                5,
            ),
            0.15,
        );
        for i in 0..4 {
            let y = -1.35 - 0.5 * i as f64;
            f.add(limb(cfg, &[j(sx * (0.7 - 0.06 * i as f64), y, -1.6), j(sx * (0.7 - 0.06 * i as f64), y, -1.12)], &[0.3, 0.27], 2), 0.05);
        }
        for i in 0..2 {
            f.add(
                limb(cfg, &[j(sx * (0.15 + 0.26 * i as f64), -5.0, -1.5), j(sx * (0.17 + 0.33 * i as f64), -5.45, -1.1)], &[0.31, 0.29], 2),
                0.08,
            );
        }
        f.add(limb(cfg, &[p(sx * 0.3, -4.9, -1.2), p(sx * 0.36, -5.1, -1.85)], &[0.34, 0.28], 2), 0.08); // fang
        antler(cfg, f, &p, sx);
    }
    p
}

/// Dead tree: leaning, twisted trunk with bark ridges, broken top, boughs and roots.
fn tree(cfg: &Cfg, f: &mut Field, h: f64, hz: f64, seed: u64) -> [V3; 2] {
    let b = v(TREE[0], TREE[1], h);
    let pts = vec![b + v(0.1, 0.1, -0.4), b + v(0.0, -0.1, 6.0), b + v(0.35, 0.05, 13.0), b + v(0.15, 0.1, 19.5), b + v(0.4, 0.2, 24.5)];
    let (n1, n2) = (Arc::new(Noise3::new(1.1, seed)), Arc::new(Noise3::new(0.5, seed + 1)));
    let trunk = limb(cfg, &pts, &[1.75, 1.3, 1.12, 0.98, 0.8], 6);
    let bark = |p: V3| {
        let t = (p[1] - b[1]).atan2(p[0] - b[0]);
        let w = (7.0 * t + 0.35 * (p[2] - h) + 1.6 * n1.at(v(p[0], p[1], p[2] * 0.35))).sin();
        trunk.at(p) * 0.9 + 0.13 * (-w * 1.6).clamp(-0.4, 1.0) + 0.06 * n2.at(v(p[0], p[1], p[2] * 0.5))
    };
    let (lo, hi) = trunk.bbox();
    f.add(Func(bark, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.0);
    let top = pts[pts.len() - 1];
    for (_, (a, l)) in [(0.3, 2.4), (1.7, 1.2), (3.0, 1.9), (4.6, 0.9)].into_iter().enumerate() {
        // splintered top
        let d = v(f64::cos(a), f64::sin(a), 0.0) * 0.42;
        f.add(limb(cfg, &[top + d * 0.8 - v(0.0, 0.0, 0.8), top + d * 1.1 + v(0.0, 0.0, l)], &[0.5, cfg.r_feature(0.31)], 3), 0.08);
    }
    for (z, d, l, r) in [(22.0, v(-0.75, 0.6, 0.5), 2.9, 0.5), (9.6, v(0.75, -0.75, 0.6), 2.3, 0.5), (14.2, v(-0.8, 0.5, 0.45), 2.7, 0.48)]
    {
        // boughs
        let (c, d) = (b + v(0.2, 0.0, z), d.unit());
        let e = c + d * (l + 0.9);
        f.add(limb(cfg, &[c, c + d * l * 0.6, e + v(0.0, 0.0, 0.5)], &[r + 0.2, r, 0.42], 4), 0.35);
        f.add(limb(cfg, &[c + d * l * 0.75, c + d * l * 0.9 + v(-0.5, 0.0, 1.5)], &[0.42, cfg.r_feature(0.32)], 3), 0.1);
        f.add(Ellipsoid(c + d * l * 0.62 + v(0.0, 0.0, r + 0.1), v(0.7, 0.75, 0.32), M3::ID), 0.3);
        // snow lying on it
    }
    for a in [-0.75, 2.35, 3.5, 4.6] {
        // roots running under the drift
        let d = v(f64::cos(a), f64::sin(a), 0.0);
        f.add(
            limb(
                cfg,
                &[b + d * 0.9 + v(0.0, 0.0, 2.6), b + d * 2.0 + v(0.0, 0.0, 1.6), b + d * 3.0 + v(0.0, 0.0, 0.5)],
                &[0.75, 0.62, 0.45],
                4,
            ),
            0.45,
        );
    }
    let k = (hz - 13.0) / 6.5;
    [pts[2] + (pts[3] - pts[2]) * k, (pts[3] - pts[2]).unit()]
}

/// A snowshoe standing in the drift and a frozen hand reaching out of the snow.
fn relics(cfg: &Cfg, f: &mut Field, h: f64, snow: &(impl Fn(f64, f64) -> f64 + Send + Sync)) {
    let at = |x: f64, y: f64| h + snow(x, y);
    // snowshoe: bent-wood frame, two crossbars, laced webbing
    let m = rot(-14.0, 12.0, 38.0);
    let c = v(-7.7, 4.7, at(-7.7, 4.7) - 0.6);
    let s = |u: f64, w: f64| c + m * v(u, 0.0, w);
    let half =
        |w: f64| if w > 4.6 { 1.95 * 0.0f64.max(1.0 - ((w - 4.6) / 3.3).powi(2)).sqrt() } else { 1.95 * 0.0f64.max(w / 4.6).powf(0.75) };
    let ws =
        [linspace(0.0, 4.6, 7).collect::<Vec<_>>(), linspace(0.25, PI / 2.0, 6).map(|q| 4.6 + 3.3 * q.sin()).collect::<Vec<_>>()].concat();
    let rim = [
        ws.iter().copied().map(|w| s(half(w), w)).collect::<Vec<_>>(),
        ws.iter().rev().skip(1).copied().map(|w| s(-half(w), w)).collect::<Vec<_>>(),
    ]
    .concat();
    f.add(limb(cfg, &rim, &vec![0.4; rim.len()], 2), 0.08);
    for w in [3.1, 5.9] {
        f.add(limb(cfg, &[s(-half(w), w), s(half(w), w)], &[0.36, 0.36], 2), 0.08);
    }
    let (pitch, wl, tl) = (cfg.pick(1.0, 1.7), cfg.pick(0.16, 0.26), cfg.pick(0.3, 0.52));
    let web = |p: V3| {
        let d = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let u = m.0[0][0] * d[0] + m.0[0][1] * d[1] + m.0[0][2] * d[2];
        let vv = m.0[1][0] * d[0] + m.0[1][1] * d[1] + m.0[1][2] * d[2];
        let w = m.0[2][0] * d[0] + m.0[2][1] * d[1] + m.0[2][2] * d[2];
        let hw = if w > 4.6 {
            1.95 * (1.0 - ((w - 4.6) / 3.3).powi(2)).clamp(0.0, 1.0).sqrt()
        } else {
            1.95 * (w / 4.6).clamp(0.0, 1.0).powf(0.75)
        };
        let tri = |q: f64| (modulo(q / pitch + 0.5, 1.0) - 0.5).abs() * pitch;
        let lace = tri(u * 0.707 + w * 0.707).min(tri(u * 0.707 - w * 0.707)) - wl;
        let relief = tl + 0.14 * smoothstep(0.1, -0.1, lace); // laces in relief on a thin membrane: printable
        (vv.abs() - relief).max(u.abs() - hw).max((-w).max(w - 7.9)) * 0.7
    };
    f.add(Func(web, c - V3::splat(9.0), c + V3::splat(9.0)), 0.0);
    // frozen hand: wrist, palm, crooked fingers
    let b = v(5.8, -7.0, at(5.8, -7.0) - 0.5);
    let w = b + v(-0.15, 0.3, 1.5);
    f.add(limb(cfg, &[b, w], &[0.72, 0.6], 3), 0.35);
    f.add(Ring(b + v(0.0, 0.1, 0.75), v(-0.1, 0.2, 1.0).unit(), 0.72, 0.3), 0.1); // cuff
    let pm = w + v(-0.1, 0.1, 0.85);
    f.add(Ellipsoid(pm, v(0.85, 0.48, 0.95), rot(-6.0, 0.0, 20.0)), 0.25);
    let (side, up) = (v(0.35f64.cos(), 0.35f64.sin(), 0.0), v(-0.05, 0.1, 1.0));
    let cu = v(-0.34, 0.94, 0.0);
    for (i, l) in [0.9, 1.05, 1.0, 0.8].into_iter().enumerate() {
        let k0 = pm + side * (0.62 - 0.42 * i as f64) + up * 0.75;
        let k1 = k0 + (up + side * (0.35 - 0.25 * i as f64) - cu * 0.1).unit() * l * 1.05;
        let k2 = k1 + (up * (0.75 - 0.25 * (i % 2) as f64) + cu * (0.7 + 0.2 * i as f64)).unit() * l * 0.9;
        f.add(limb(cfg, &[k0, k1, k2], &[0.36, 0.35, cfg.r_feature(0.32)], 3), 0.06);
    }
    let t0 = pm + side * 0.6 - up * 0.2;
    f.add(
        limb(cfg, &[t0, t0 + side * 0.75 + up * 0.5, t0 + side * 0.95 + up * 1.15 + cu * 0.2], &[0.4, 0.36, cfg.r_feature(0.32)], 3),
        0.1,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3301;
    let dd = DIAM;
    let (rm, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let pt = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-rm + 0.1, -rm + 0.1, h - 0.7), v(rm - 0.1, rm - 0.1, h + 37.5), cfg.vox(cfg.pick(0.106, 0.111)));
    let snow = snow(r_top, seed);
    // ---- trunk: spine, rib core, sunken belly, pelvis
    let spine =
        vec![pt(0.0, 4.3, 13.6), pt(0.1, 4.5, 16.0), pt(0.0, 3.7, 18.8), pt(-0.2, 1.9, 21.6), pt(-0.4, -0.4, 23.4), pt(-0.6, -2.6, 24.4)];
    let tm = rot(30.0, 0.0, 4.0);
    let tc = pt(-0.1, 1.2, 20.3);
    let rad = v(2.75, 2.35, 3.7);
    let mut ops = vec![
        add(limb(cfg, &[spine[0], spine[1], spine[2]], &[1.25, 1.0, 1.3], 5), 0.0),
        add(Ellipsoid(tc, rad, tm), 0.9),
        add(Ellipsoid(pt(0.0, 3.5, 13.9), v(2.0, 1.35, 1.35), rot(18.0, 0.0, 0.0)), 0.7),
        add(limb(cfg, &[spine[3], spine[4], spine[5]], &[1.5, 1.35, 1.1], 5), 0.8),
    ];
    // ---- legs: digitigrade, bony at the joints
    let legs = vec![
        (1.0, pt(1.75, 3.3, 13.6), pt(3.5, -2.2, 10.6), pt(2.9, 1.9, 5.4), pt(2.9, -1.5, 1.3)),
        (-1.0, pt(-1.75, 3.7, 13.6), pt(-4.0, 0.9, 8.6), pt(-3.2, 6.9, 5.9), pt(-3.4, 6.2, 1.4)),
    ];
    for (_, hp, kn, hk, ho) in legs.iter().copied() {
        let vv = (kn - hp).unit();
        ops.push(add(limb(cfg, &[hp, hp + (kn - hp) * 0.45, kn - vv * 0.8], &[1.25, 1.02, 0.66], 4), 0.6));
        ops.push(add(
            limb(cfg, &[hp + v(0.0, 1.0, -0.3), hp + (kn - hp) * 0.5 + v(0.0, 0.5, -0.7), kn + v(0.0, 0.7, -0.5)], &[0.75, 0.6, 0.34], 4),
            0.3,
        )); // hamstring
        ops.push(add(Ellipsoid(kn, v(0.92, 0.95, 1.05), M3::ID), 0.25));
        ops.push(add(limb(cfg, &[kn, kn + (hk - kn) * 0.35 + v(0.0, 0.35, 0.1), hk], &[0.72, 0.8, 0.52], 5), 0.3));
        ops.push(add(limb(cfg, &[kn + v(0.0, -0.25, -0.6), hk + v(0.0, -0.35, 0.2)], &[0.42, 0.36], 3), 0.15)); // shin edge
        ops.push(add(limb(cfg, &[kn + (hk - kn) * 0.45 + v(0.0, 0.75, 0.55), hk + v(0.0, 0.75, 0.55)], &[0.42, 0.36], 3), 0.15)); // heel tendon
        ops.push(add(Ellipsoid(hk + v(0.0, 0.3, 0.1), v(0.66, 0.85, 0.75), M3::ID), 0.2));
        ops.push(add(limb(cfg, &[hk, (hk + ho) / 2.0, ho], &[0.6, 0.5, 0.62], 4), 0.2));
    }
    // ---- arms
    let [axp, axd] = tree(cfg, &mut f, h, 18.3, seed + 5);
    let trunk_r = 1.05;
    let lw = axp + v(0.6, -1.0, 0.0) / 0.6f64.hypot(1.0) * (trunk_r + 0.75);
    let arms =
        vec![(-1.0, pt(-3.2, 0.2, 22.2), pt(-7.3, 2.0, 18.3), pt(-7.0, -3.7, 16.3)), (1.0, pt(3.1, 0.4, 22.6), pt(7.9, -1.7, 21.3), lw)];
    for (sx, sh, el, wr) in arms.iter().copied() {
        let (vv, w) = ((el - sh).unit(), (wr - el).unit());
        ops.push(add(Ellipsoid(sh, v(1.05, 1.1, 1.0), M3::ID), 0.5));
        ops.push(add(limb(cfg, &[pt(-0.3, -0.9, 22.9) + v(sx * 0.5, 0.0, 0.0), sh + v(0.0, -0.6, 0.35)], &[0.42, 0.4], 3), 0.18)); // collarbone
        ops.push(add(limb(cfg, &[sh, sh + vv * 2.0 + v(0.0, 0.0, 0.12), el - vv * 0.6], &[0.85, 0.78, 0.55], 4), 0.35));
        ops.push(add(limb(cfg, &[sh + vv * 0.7 - v(0.0, 0.0, 0.55), sh + vv * 2.6 - v(0.0, 0.0, 0.5), el], &[0.5, 0.52, 0.34], 4), 0.15)); // triceps
        ops.push(add(Ellipsoid(el, v(0.78, 0.78, 0.78), M3::ID), 0.2));
        ops.push(add(limb(cfg, &[el - w * 0.75, el + w * 0.8], &[0.42, 0.5], 2), 0.15)); // point of the elbow
        ops.push(add(limb(cfg, &[el, el + w * 1.7, wr], &[0.66, 0.74, 0.5], 4), 0.25));
        ops.push(add(
            limb(cfg, &[el + v(0.0, 0.0, 0.3), el + w * 2.2 + v(0.0, 0.0, 0.5), wr + v(0.0, 0.0, 0.25)], &[0.36, 0.42, 0.34], 4),
            0.12,
        ));
    }
    f.apply_ops(&ops);
    // ---- hollow under the ribs, and the ribs themselves
    let l = |x: f64, y: f64, z: f64| tc + tm * v(x, y, z);
    f.sub(Ellipsoid(pt(0.0, 0.9, 15.9), v(2.2, 1.9, 1.9), rot(24.0, 0.0, 0.0)), 0.8);
    let nr = 7;
    for i in 0..nr {
        let z = 2.35 - 0.88 * i as f64;
        for sx in [-1.0, 1.0] {
            let end = 0.14 + 0.09 * 0.0f64.max(i as f64 - 3.0).powf(1.35);
            let mut pts = Vec::new();
            for a in linspace(PI - 0.12, end, 13) {
                // from the spine round to the breastbone
                let q = (PI - a) / PI;
                let zz = z - 1.5 * (PI * (q * 0.72).min(0.5)).sin() + (if i > 2 { 0.9 } else { 0.3 }) * 0.0f64.max(q - 0.7) / 0.3;
                let g = 0.06f64.max(1.0 - (zz / (rad[2] + 0.5)).powi(2)).sqrt();
                pts.push(l(sx * (rad[0] + 0.12) * g * a.sin(), -(rad[1] + 0.12) * g * a.cos(), zz));
            }
            f.add(limb(cfg, &pts, &[vec![0.33; 11], vec![0.36, 0.34]].concat(), 3), 0.1);
        }
    }
    f.add(limb(cfg, &[l(0.0, -1.95, 2.4), l(0.0, -2.38, 0.8), l(0.0, -2.3, -1.2)], &[0.42, 0.4, 0.34], 4), 0.15);
    // vertebrae, shoulder blades, hip bones
    let sp = spline(&spine, 24);
    let s = arclen(&sp);
    for q in arange(0.4, s[s.len() - 1] - 1.0, 0.98) {
        let j = (s.partition_point(|&a| a < q)).min(sp.len() - 2);
        let t = (sp[j + 1] - sp[if j != 0 { j - 1 } else { 0 }]).unit();
        let b = v(1.0, 0.0, 0.0).cross(t).unit();
        let b = if b[1] > 0.0 || b[2] > 0.8 { b } else { -b };
        let p0 = f.surface_point(sp[j], b, 4.5);
        if let Some(p0) = p0 {
            f.add(limb(cfg, &[p0 - b * 0.35, p0 + b * 0.38 - t * 0.15], &[0.44, cfg.r_feature(0.33)], 2), 0.12);
        }
    }
    for (sx, sh, ..) in arms.iter().copied() {
        let (a, b, c) = (sh + v(sx * -0.3, 1.1, 0.4), pt(sx * 1.2 - 0.2, 3.0, 22.2), pt(sx * 1.9 - 0.1, 4.7, 18.9));
        f.add(limb(cfg, &[a, b], &[0.42, 0.34], 3), 0.15);
        f.add(limb(cfg, &[b, c], &[0.34, 0.42], 3), 0.2);
        f.add(limb(cfg, &[a, c], &[0.4, 0.42], 3), 0.2);
        f.add(
            limb(
                cfg,
                &[pt(sx * 0.7, 4.9, 14.9), pt(sx * 1.8, 4.0, 15.3), pt(sx * 2.25, 2.7, 14.7), pt(sx * 2.0, 2.2, 13.9)],
                &[0.4, 0.42, 0.44, 0.36],
                4,
            ),
            0.2,
        );
    }
    // ---- leathery, stringy skin
    let mut regs = Vec::new();
    for (_, sh, el, wr) in arms.iter().copied() {
        regs.push(Pelt::locks(cfg, &[(sh, el, 1.6)], el - sh, 0.5, 3.4, 0.12, seed + 1));
        regs.push(Pelt::locks(cfg, &[(el, wr, 1.4)], wr - el, 0.45, 3.4, 0.11, seed + 2));
    }
    for (_, hp, kn, hk, _) in legs.iter().copied() {
        regs.push(Pelt::locks(cfg, &[(hp, kn, 2.0)], kn - hp, 0.55, 3.6, 0.13, seed + 3));
        regs.push(Pelt::locks(cfg, &[(kn, hk, 1.5)], hk - kn, 0.5, 3.4, 0.12, seed + 4));
    }
    let quiet = vec![(axp - axd * 20.0, axp + axd * 12.0, 1.9), (tc - v(0.0, 0.0, 2.5), tc + v(0.0, 0.0, 2.0), 3.6)];
    fur_pass(&mut f, &regs, &Pelt::locks(cfg, &[], v(0.0, 0.3, -1.0), 0.6, 2.6, 0.05, seed + 6), &quiet, 0.4);
    // ---- hooves
    for (sx, _, _, _, ho) in legs.iter().copied() {
        let z0 = h + snow(ho[0], ho[1]);
        let fw = v(0.08 * sx, -1.0, 0.0);
        for sg in [-1.0, 1.0] {
            let sd = v(sg * 0.42, 0.0, 0.0);
            let (a, b) = (v(ho[0], ho[1] - 0.1, z0 + 0.65) + sd * 0.8, v(ho[0], ho[1], z0 + 0.12) + sd * 1.15 + fw * 1.15);
            f.add(limb(cfg, &[a, (a + b) / 2.0, b], &[0.52, 0.5, 0.34], 3), 0.06);
        }
        f.add(limb(cfg, &[ho, ho + v(0.0, -0.1, -0.5)], &[0.6, 0.5], 2), 0.12);
        for sg in [-1.0, 1.0] {
            f.add(limb(cfg, &[ho + v(sg * 0.35, 0.45, 0.35), ho + v(sg * 0.42, 0.85, -0.05)], &[0.3, 0.3], 2), 0.06);
            // dew claws
        }
    }
    // ---- hands
    let (_, _, _, wr) = arms[0];
    open_hand(cfg, &mut f, wr, v(0.22, -1.0, -0.12).unit(), v(0.25, -0.2, -1.0).unit(), 1.0, 1.0);
    grip_hand(cfg, &mut f, lw, axp, axd, trunk_r);
    // ---- neck and skull
    let hm = rot(14.0, -7.0, 10.0);
    let hc = pt(-0.7, -4.6, 26.6);
    f.add(limb(cfg, &[spine[4], spine[5], hc + hm * v(0.0, 1.4, -0.4)], &[1.45, 1.15, 0.95], 5), 0.5);
    // ---- mane: rings of locks from the shoulders forward, the front ones on top
    let nk = spline(&[pt(-0.1, 2.6, 21.6), spine[4], spine[5], hc + hm * v(0.0, 1.7, -0.3)], 10);
    let rings = 8;
    for i in 0..rings {
        let q = i as f64 / (rings as f64 - 1.0);
        let j = (q * (nk.len() as f64 - 2.0)) as usize;
        let ax = (nk[j + 1] - nk[j]).unit();
        let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
        let vv = u.cross(ax);
        let n = (15.0 - 4.0 * q).round_ties_even() as usize;
        for m in 0..n {
            let a = 2.0 * PI * (m as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.12, 0.12);
            if q < 0.45 && a.sin() < -0.15 {
                continue; // bare chest: the ribs stay in sight
            }
            let d = u * a.cos() + vv * a.sin();
            let Some(p0) = f.surface_point(nk[j], d, 3.4) else {
                continue;
            };
            let ln = rng.uniform(1.7, 2.5) * (1.15 - 0.25 * q);
            f.add(lock(cfg, p0 - d * 0.12, -ax * 0.9 + d * 0.5, v(0.0, 0.1, -0.75) * ln * 0.45, ln, 0.42), 0.1);
        }
    }
    // ragged locks: beard under the throat, elbows, hips, hocks
    let tuft = |c: V3, d: V3, n: usize, ln: f64, spread: f64, fall: f64, f: &mut Field, rng: &mut Rng| {
        let d = d.unit();
        let mm = basis(d, v(0.0, 0.2, 1.0));
        for _ in 0..n {
            let e = mm.0[0] * rng.uniform(-1.0, 1.0) * spread + mm.0[1] * rng.uniform(-1.0, 1.0) * spread;
            let g = ln * rng.uniform(0.75, 1.15);
            f.add(lock(cfg, c + e * 0.8, d + e * 0.35, v(0.0, 0.0, -fall * g), g, 0.42), 0.1);
        }
    };
    for (_, sh, el, wr) in arms.iter().copied() {
        tuft(el, (el - wr).unit() + (el - sh).unit() * 0.4 + v(0.0, 0.0, -0.5), 6, 1.9, 0.45, 0.5, &mut f, &mut rng);
    }
    for (_, _, _, hk, _) in legs.iter().copied() {
        tuft(hk + v(0.0, 0.5, 0.0), v(0.0, 0.8, -0.8), 5, 1.6, 0.35, 0.5, &mut f, &mut rng);
    }
    for m in 0..26 {
        // matted hair hanging off the hip bones, longest behind and before
        let a = 2.0 * PI * m as f64 / 26.0 + rng.uniform(-0.1, 0.1);
        let d = v(a.cos(), a.sin(), 0.0);
        let p0 = f.surface_point(pt(0.0, 3.6, 13.6 + 0.9 * (m % 2) as f64), d, 3.4);
        if let Some(p0) = p0 {
            let ln = rng.uniform(1.5, 2.8) * (if a.cos().abs() < 0.4 { 1.45 } else { 0.75 });
            let sw = v(-d[1], d[0], 0.0) * rng.uniform(-0.5, 0.5);
            f.add(lock(cfg, p0 - d * 0.15, d * 0.45 + sw * 0.5 - v(0.0, 0.0, 1.0), sw - d * 0.25, ln, rng.uniform(0.45, 0.62)), 0.22);
        }
    }
    let ss = skull(cfg, &mut f, hc, hm);
    let head_top = ss(0.0, 0.7, 1.3)[2] - h; // -> info

    // ---- snow and relics
    relics(cfg, &mut f, h, &snow);
    f.add(Func(|p: V3| (p[2] - h - snow(p[0], p[1])) * 0.8, v(-rm, -rm, h - 0.7), v(rm, rm, h + 3.6)), 0.18);
    f.map(|p, d| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let low = if p[2] < h + 0.05 { r - (r_top - 0.25) } else { r - (rm - 0.15) };
        d.max((h - 0.55 - p[2]).max(low))
    });
    // fill air pockets sealed between touching locks and fingers
    f.fill_voids();
    let m = largest(f.to_solid()?);
    let solid = bevel_base(dd, cfg).union(&m);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}
