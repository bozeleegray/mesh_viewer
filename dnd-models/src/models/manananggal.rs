//! Manananggal, Medium, 25 mm base: the self-segmenting night vampire of Philippine (Visayan) folklore. By night she
//! parts at the waist; the upper half grows bat wings and flies off to hunt, and the lower half is left standing where
//! it was, helpless until dawn.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{linspace, modulo, rot, v, Pair, M3, V3};
use crate::kits::common::arange;
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::num::{arclen, interp3};
use crate::kits::monster::yokai;
use crate::kits::parts::{membrane, polyline, sheet, Panel};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const HIP: [f64; 2] = [-0.6, 3.0];
const CUT: f64 = 10.3;
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.2, 1.6, 15.2), r: rot(34.0, 5.0, 6.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.35, -3.1, 22.7), r: rot(6.0, 6.0, 14.0), s: 1.08 });
static SX: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[[1.6, 3.05], [2.6, 2.95], [4.6, 2.65], [6.5, 2.75], [7.8, 2.75], [9.2, 2.05], [10.6, 1.75]])
});
static SY: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::points(&[[1.6, 2.75], [2.6, 2.6], [4.6, 2.25], [6.5, 2.2], [7.8, 2.1], [9.2, 1.55], [10.6, 1.35]]));
static TX: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[
        [-0.8, 1.3],
        [0.4, 1.6],
        [1.6, 1.75],
        [3.0, 2.15],
        [4.4, 2.45],
        [5.4, 2.2],
        [6.1, 1.35],
        [6.8, 0.85],
        [9.0, 0.8],
    ])
});
static TY: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[
        [-0.8, 1.05],
        [0.4, 1.25],
        [1.6, 1.4],
        [3.0, 1.65],
        [4.4, 1.7],
        [5.4, 1.4],
        [6.1, 1.05],
        [6.8, 0.85],
        [9.0, 0.8],
    ])
});
/// Radius of the skirt at azimuth a (0 = front, positive toward its left) and height z.
fn skirt_r(cfg: &Cfg, a: f64, z: f64) -> f64 {
    let r = 1.0 / ((a.sin() / SX.at(z)).powi(2) + (a.cos() / SY.at(z)).powi(2)).sqrt();
    let g = ((9.0 - z) / 6.5).clamp(0.0, 1.0);
    let aw = a + 0.12 * (2.0 * a + 0.6).sin() + 0.05 * (0.8 * z).sin();
    let r = r + g * cfg.pick(0.62, 0.5) * (0.6 - ((4.5 * aw + 0.4).sin().powi(2) + 0.05).sqrt());
    let r = r + 0.75 * (-((a + 0.5) / 0.42).powi(2) - ((z - 5.4) / 1.9).powi(2)).exp(); // the knee of the forward leg
    let edge = 0.62 - 0.1 * (z - 2.0); // the wrap's free edge, folded over toward the left
    let mut r = r + cfg.pick(0.3, 0.34) / (1.0 + (-(edge - a) * 14.0).exp()) * ((a + 1.6) / 1.2).clamp(0.0, 1.0);
    if !cfg.fdm {
        // woven check
        let ln = ((8.0 * a).sin().abs() / 8.0 * 2.5).min((PI * z / 1.25).sin().abs() / PI * 1.25);
        r = r - 0.08 * (-(ln / 0.1).powi(2)).exp();
    }
    r
}

fn skirt(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let zz = p[2].clamp(1.6, 10.6);
        let (dx, dy) = (p[0] - HIP[0], p[1] - HIP[1]);
        let a = dx.atan2(-dy);
        let d = ((dx * dx + dy * dy).sqrt() - skirt_r(&cfg, a, zz)) * 0.75;
        let hem = 2.15 + 0.18 * (3.0 * a + 1.0).sin() + 0.25 * a.cos();
        smax(smax(d, p[2] - CUT, 0.15), hem - p[2], 0.25)
    };
    Func(fn_, v(HIP[0] - 4.2, HIP[1] - 4.0, 1.5), v(HIP[0] + 4.2, HIP[1] + 4.0, CUT + 0.2))
}

fn on_skirt(cfg: &Cfg, a: f64, z: f64, lift: f64) -> V3 {
    let r = skirt_r(cfg, a, z) + lift;
    v(HIP[0] + r * a.sin(), HIP[1] - r * a.cos(), z)
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for [s, y, yaw, heel] in [[-1.0, 0.6, -10.0, 0.0], [1.0, 3.9, 14.0, 0.75]] {
        // right foot forward, left heel lifting
        let rr = rot(0.0, 0.0, yaw);
        let ll = Local { c: v(HIP[0] + s * 1.3, y, 0.25), r: rr, s: 1.0 };
        let an = ll.p(v(0.0, 0.9, 1.0 + heel));
        f.add(Cone(an, v(HIP[0] + s * 1.2, HIP[1] - (if s < 0.0 { 0.8 } else { 0.0 }), 3.6), 0.62, 0.95), 0.1);
        f.add(ll.ell(v(0.0, 0.95, 0.45 + heel), v(0.55, 0.62, 0.55), M3::ID), 0.3);
        f.add(ll.cone(v(0.0, 0.8, 0.6 + heel), v(0.0, -0.75, 0.42), 0.6, 0.62), 0.3);
        for e in [-1.0, 1.0] {
            f.add(Sphere(an + rr * v(e * 0.5, 0.05, 0.05), 0.26), 0.12);
        }
        for i in 0..5 {
            // toes, the big one on the inner side
            let o = -s * (0.58 - 0.29 * i as f64);
            f.add(
                ll.cone(
                    v(o * 0.9, -0.9, 0.36),
                    v(o * 1.12, -1.55 + 0.11 * i as f64, 0.26),
                    cfg.pick(0.3, 0.36) - 0.015 * i as f64,
                    cfg.pick(0.3, 0.36) - 0.015 * i as f64,
                ),
                0.05,
            );
        }
    }
}

fn torso(cloth: bool) -> impl Prim + 'static {
    let (c, rr) = (TORSO.c, TORSO.r);
    let fn_ = move |p: V3| {
        let (xx, yy, at_z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let V3([x, y, z]) = V3([0, 1, 2].map(|i| rr.0[i][0] * xx + rr.0[i][1] * yy + rr.0[i][2] * at_z));
        let zz = z.clamp(-0.8, 8.0);
        let a = x.atan2(-y);
        let r = x.hypot(y);
        let q = 1.0 / ((a.sin() / TX.at(zz)).powi(2) + (a.cos() / TY.at(zz)).powi(2)).sqrt();
        if !cloth {
            return smax(smax((r - q) * 0.8, -0.5 - z, 0.3), z - 7.4, 0.2);
        }
        let low = ((3.2 - zz) / 2.6).clamp(0.0, 1.0);
        let mut q = q + 0.2 + 0.42 * low.powf(1.5);
        q += (0.12 + 0.2 * low) * (8.0 * a + 0.9 * zz + 0.8 * (2.0 * a).sin()).sin() * ((5.8 - zz) / 2.0).clamp(0.0, 1.0);
        q += 0.09 * (2.6 * zz + 3.0 * a.sin()).sin() * (zz - 1.5).clamp(0.0, 1.0) * (5.4 - zz).clamp(0.0, 1.0);
        // torn points
        let rag = 0.95 + 0.6 * (modulo(a * 11.0 / (2.0 * PI), 1.0) * 2.0 - 1.0).abs() + 0.35 * (3.0 * a + 1.0).sin();
        let neck = 5.75 - 0.75 * a.cos(); // neckline, lower in front
        smax(smax((r - q) * 0.75, (rag - z) * 0.7, 0.12), z - neck, 0.12)
    };
    let e = 9.5;
    Func(fn_, c + v(-5.0, -7.5, -2.2), c + v(5.0, 3.5, e))
}

fn on_torso(a: f64, z: f64, lift: f64) -> V3 {
    let q = 1.0 / ((a.sin() / TX.at(z)).powi(2) + (a.cos() / TY.at(z)).powi(2)).sqrt() + lift;
    TORSO.p(v(q * a.sin(), -q * a.cos(), z))
}

fn head_ops(cfg: &Cfg) -> Vec<Op> {
    let ll = *HEAD;
    // dropped jaw
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.3, 0.45), v(1.5, 1.75, 1.55), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.5, -0.4), v(1.22, 1.15, 1.2), M3::ID), 0.4),
        add(ll.cone(v(-0.95, 0.0, -1.1), v(-0.5, -1.05, -2.45), 0.42, 0.4), 0.3),
        add(ll.cone(v(0.95, 0.0, -1.1), v(0.5, -1.05, -2.45), 0.42, 0.4), 0.3),
        add(ll.ell(v(0.0, -1.15, -2.55), v(0.62, 0.5, 0.42), M3::ID), 0.25),
        add(ll.ell(v(0.0, 0.1, -1.6), v(1.05, 0.9, 1.0), M3::ID), 0.3),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(ll.ell(v(s * 0.88, -1.08, -0.42), v(0.42, 0.4, 0.28), rot(0.0, s * 20.0, 0.0)), 0.2));
        ops.push(sub(ll.ell(v(s * 1.12, -0.95, -1.2), v(0.24, 0.5, 0.5), M3::ID), 0.3));
        ops.push(sub(ll.ell(v(s * 0.6, -1.66, 0.1), v(0.48, 0.42, 0.38), M3::ID), 0.12));
    }
    ops.push(sub(ll.ell(v(0.0, -1.5, -1.5), v(0.66, 0.95, 0.74), M3::ID), 0.12));
    ops.push(add(ll.cone(v(0.0, -1.45, 0.2), v(0.0, -1.78, -0.42), 0.2, 0.27), 0.14));
    for s in [-1.0, 1.0] {
        // scowl fangs ear
        ops.push(add(ll.sphere(v(s * 0.23, -1.68, -0.48), 0.2), 0.1));
        ops.push(sub(ll.sphere(v(s * 0.17, -1.9, -0.62), 0.1), 0.04));
        ops.push(add(ll.sphere(v(s * 0.6, -1.32, 0.06), 0.43), 0.0));
        ops.push(sub(ll.sphere(v(s * 0.56, -1.79, 0.02), cfg.pick(0.17, 0.19)), 0.02));
        ops.push(add(ll.cone(v(s * 0.2, -1.58, 0.42), v(s * 1.02, -1.2, 0.82), 0.25, 0.19), 0.18));
        ops.push(add(ll.cone(v(s * 0.32, -1.5, -0.26), v(s * 0.95, -1.25, -0.22), 0.15, 0.15), 0.08));
        ops.push(add(
            ll.cone(v(s * 0.42, -1.5, -0.85), v(s * 0.4, -1.58, -1.55), cfg.pick(0.25, 0.32), cfg.pick(0.15, 0.25)),
            0.05,
        ));
        ops.push(add(
            ll.cone(v(s * 0.36, -1.42, -2.3), v(s * 0.36, -1.52, -1.8), cfg.pick(0.23, 0.3), cfg.pick(0.15, 0.25)),
            0.05,
        ));
        ops.push(add(ll.cone(v(s * 1.4, 0.2, -0.15), v(s * 3.0, 0.5, 1.15), 0.52, cfg.pick(0.3, 0.46)), 0.12));
        ops.push(sub(ll.cone(v(s * 1.75, -0.32, 0.0), v(s * 2.3, -0.08, 0.5), 0.2, 0.12), 0.08));
    }
    ops.push(add(ll.cone(v(-0.5, -1.5, -0.84), v(0.5, -1.5, -0.84), 0.2, 0.2), 0.08));
    ops
}

/// Long gaunt hand with knuckles and talons. curl: total bend of the fingers in degrees; thumb: +1 if it lies on
/// the side cross(palm, d).
fn claw_hand(cfg: &Cfg, wr: V3, d: V3, palm: V3, curl: f64, spread: f64, s: f64, thumb: f64) -> Vec<Op> {
    let d = d.unit();
    let pn = (palm - d * palm.dot(d)).unit();
    let sd = pn.cross(d) * thumb;
    let r = cfg.pick(0.35, 0.57);
    let mm = M3([sd, pn, d]);
    let c = wr + d * 0.95 * s;
    let mut ops = vec![add(Ellipsoid(c, v(0.95 * s, cfg.pick(0.45, 0.6), 1.05 * s), mm), 0.25)];
    let mut finger = |p: V3, f: V3, ln: f64, bend: f64| {
        let mut pts = vec![p];
        for k in 0..3 {
            let b = bend.to_radians() * v(-0.1, 0.5, 1.0)[k];
            pts.push(pts[pts.len() - 1] + (f * b.cos() + pn * b.sin()) * ln * v(1.0, 0.8, 0.95)[k] * s);
        }
        for i in 0..2 {
            ops.push(add(Cone(pts[i], pts[i + 1], r, r * 0.95), 0.05));
            ops.push(add(Sphere(pts[i + 1], r * 1.2), 0.05));
        }
        ops.push(add(Cone(pts[2], pts[3], r * 1.05, cfg.pick(0.27, 0.48)), 0.05));
    };
    for i in 0..4 {
        let o = (0.72 - 0.48 * i as f64) * s;
        finger(
            c + sd * o + d * (0.7 - 0.07 * (i as f64 - 1.0).abs()) * s,
            (d + sd * spread * (1.5 - i as f64)).unit(),
            [0.98, 1.08, 1.0, 0.82][i],
            curl + 6.0 * i as f64,
        );
    }
    finger(wr + d * 0.5 * s + sd * 0.6 * s, (sd + d * 0.45 + pn * 0.25).unit(), 0.8, curl * 0.6);
    ops
}

/// Wing membrane over the surface `at(u, v)`; edge(v) is the u at which it ends, so the scallops and tears are part
/// of the outline and keep the full thickness.
fn sail(t: f64, edge: impl Fn(f64) -> f64, at: impl Fn(f64, f64) -> V3) -> Vec<Op> {
    let (nu, nv) = (14, 24);
    let row = |i: usize| (0..=nv).map(|j| j as f64 / nv as f64).map(|q| at(edge(q) * i as f64 / nu as f64, q)).collect();
    sheet(&(0..=nu).map(row).collect::<Vec<Vec<V3>>>(), t, 0.015)
}

fn every(pts: &[V3], step: usize) -> Vec<V3> {
    pts.iter().copied().step_by(step).collect()
}

/// Raised bat wing on side s: arm, wrist, thumb claw, three fingers, membranes with tension ridges and tears.
fn wing(cfg: &Cfg, s: f64, lift: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| v(s * x + 0.2, y, z + lift);
    let root = TORSO.p(v(s * 1.1, 1.0, 4.7));
    let (el, wr) = (vv(4.9, 3.2, 24.2), vv(6.3, 3.0, 28.6));
    let tips = vec![vv(11.0, 0.4, 25.8), vv(11.0, 2.0, 19.6), vv(8.5, 5.2, 14.9)];
    let low = TORSO.p(v(s * 1.25, 0.9, 1.6));
    let bow = vec![v(s * 0.9, 0.4, 1.3), v(s * 1.0, 1.0, 1.0), v(s * 0.6, 1.2, 0.4)];
    let fing =
        tips.iter().copied().zip(bow.iter().copied()).map(|(t, b)| spline(&[wr, (wr + t) / 2.0 + b, t], 8)).collect::<Vec<_>>();
    let arm = spline(&[wr, el, root, low], 6);
    let mut ops = vec![
        add(limb(&[root, (root + el) / 2.0 + v(0.0, 0.4, -0.3), el], &[0.95, 0.72, 0.6], 6), 0.3),
        add(limb(&[el, (el + wr) / 2.0 + v(s * 0.3, 0.2, 0.0), wr], &[0.6, 0.56, 0.5], 6), 0.1),
        add(Sphere(el, 0.68), 0.15),
        add(Sphere(wr, 0.66), 0.15),
        add(
            limb(
                &[wr, wr + v(-s * 0.1, -0.7, 0.8), wr + v(s * 0.2, -1.5, 0.8)],
                &[0.42, cfg.pick(0.38, 0.5), cfg.pick(0.3, 0.48)],
                6,
            ),
            0.1,
        ),
    ];
    for ff in fing.iter() {
        ops.push(add(limb(&every(ff, 4), &[0.48, 0.44, 0.42, cfg.pick(0.32, 0.5)], 4), 0.1));
        ops.push(add(Sphere(ff[ff.len() / 2], cfg.pick(0.52, 0.6)), 0.1));
    }
    let t = cfg.pick(0.74, 1.22);
    let ee: Vec<_> = fing.iter().chain([&arm]).map(|q| polyline(q)).collect();
    let tears = Pair([[[0.6, 0.3], [0.38, 0.26], [0.55, 0.32]], [[0.4, 0.26], [0.62, 0.3], [0.68, 0.28]]])[s];
    for i in 0..3 {
        let (depth, sag, [v0, dv]) = ([0.2, 0.22, 0.3][i], [0.8, 0.9, 1.0][i], tears[i]);
        let edge = |q: f64| 1.0 - depth * (PI * q).sin() - dv * (1.0 - (q - v0).abs() / 0.2).max(0.0);
        let (a, b) = (&ee[i], &ee[i + 1]);
        let n = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0)).unit();
        let n = if n[1] > 0.0 { n } else { -n };
        let at =
            |u: f64, q: f64| a(u) * (1.0 - q) + b(u) * q + n * (sag * (PI * q).sin() * (0.5 * PI * (u * 1.3).min(1.0)).sin());
        ops.extend(sail(t, edge, at));
        for q in if i < 2 { vec![0.33, 0.67] } else { vec![0.25, 0.5, 0.78] } {
            // tension ridges on both faces
            ops.push(add(
                limb(
                    &linspace(0.3, edge(q) - 0.02, 9).map(|u| at(u, q)).collect::<Vec<_>>(),
                    &[&[t * 0.5][..], &[t * 0.66; 7], &[t * 0.55]].concat(),
                    2,
                ),
                0.12,
            ));
        }
    }
    // skin in front of the elbow
    let sh = polyline(&[root, (root + wr) / 2.0 + v(-s * 0.1, -0.5, 0.2), wr]);
    ops.extend(membrane(
        sh,
        polyline(&[root, el, wr]),
        Panel { t: t, nu: 10, nv: 3, sag: 0.15, hint: v(0.0, 1.0, 0.0), closed: true, k: 0.03, ..Panel::default() },
    ));
    ops
}

fn hair(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let ll = *HEAD;
    f.add(ll.ell(v(0.0, 0.5, 0.5), v(1.6, 1.8, 1.55), M3::ID), 0.1);
    for (row, n) in [cfg.choose(13, 8), cfg.choose(12, 7), cfg.choose(9, 5)].into_iter().enumerate() {
        // over the crown, then two rows lower at the back
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64;
            let b = (t - 0.5) * v(2.9, 2.6, 2.3)[row] + rng.uniform(-0.06, 0.06);
            let (sb, cb) = (b.sin(), b.cos());
            let (l0, l1) = [(5.0, 7.4), (4.4, 6.4), (3.4, 5.2)][row];
            let (ph, ln) = (rng.uniform(0.0, 6.28), rng.uniform(l0, l1));
            let mut pp = if row == 0 {
                vec![
                    ll.p(v(1.4 * sb, -1.15 + 0.5 * b.abs(), 1.3 * cb + 0.42)),
                    ll.p(v(1.72 * sb, -0.2 + 0.2 * b.abs(), 1.72 * cb + 0.45)),
                    ll.p(v(1.85 * sb, 1.2, 1.6 * cb + 0.4)),
                ]
            } else {
                let q = [1.35, 0.8][row - 1];
                vec![ll.p(v(1.3 * sb, 0.7, q * cb + 0.2)), ll.p(v(1.55 * sb, 1.8, q * cb - 0.1 * row as f64))]
            };
            let (up, fan) = (v(1.7, 0.5, -0.6)[row] * (1.0 - 0.35 * b.abs()), v(1.1, 1.3, 1.2)[row]);
            let am = rng.uniform(0.35, 0.65);
            let e = pp[pp.len() - 1];
            for k in [0.3_f64, 0.6, 0.85, 1.0] {
                pp.push(
                    e + v(
                        fan * b * k + am * (5.0 * k + ph).sin() * k.powf(0.5),
                        ln * k,
                        up * k * 1.6 - 2.0 * k * k + am * (5.0 * k + ph).cos() * k.powf(0.5),
                    ),
                );
            }
            let rr = cfg.pick(rng.uniform(0.4, 0.52), 0.6);
            f.add(
                limb(
                    &pp,
                    &[&[cfg.pick(0.3, 0.45)][..], &vec![rr; pp.len() - 3], &[cfg.pick(0.38, 0.55), cfg.pick(0.32, 0.54)]]
                        .concat(),
                    5,
                ),
                0.05,
            );
        }
    }
    for s in [-1.0, 1.0] {
        // loose locks whipping past the cheeks
        let pp = vec![
            ll.p(v(s * 1.1, -0.7, 1.4)),
            ll.p(v(s * 1.72, -0.2, 0.3)),
            ll.p(v(s * 1.75, 0.5, -1.2)),
            ll.p(v(s * 2.3, 1.2, -2.6)),
            ll.p(v(s * 2.2, 0.9, -4.0)),
        ];
        f.add(limb(&pp, &[cfg.pick(0.36, 0.5), 0.48, 0.48, cfg.pick(0.4, 0.52), cfg.pick(0.33, 0.54)], 5), 0.08);
    }
}

/// Wound, trailing spine and gut between the two halves.
fn gore(cfg: &Cfg, f: &mut Field) {
    let w = TORSO.p(v(0.0, 0.0, -0.3));
    let st = v(HIP[0], HIP[1], CUT);
    f.add(Ring(TORSO.p(v(0.0, 0.0, -0.35)), TORSO.r.0[2].unit(), 1.05, 0.32), 0.12);
    let ss = spline(
        &[
            TORSO.p(v(0.0, 0.45, 0.6)),
            w + v(0.1, 0.9, -0.9),
            (w + st) / 2.0 + v(0.25, 0.8, 0.1),
            st + v(0.1, 0.3, 0.6),
            st + v(0.0, 0.3, -1.0),
        ],
        8,
    );
    f.add(limb(&every(&ss, 4), &[0.55; 9], 4), 0.1);
    let ll = arclen(&ss);
    for q in arange(0.8, ll[ll.len() - 1] - 0.5, 0.95) {
        // vertebrae with spinous and side processes
        let p = interp3(q, &ll, &ss);
        let t = (interp3(q + 0.1, &ll, &ss) - p).unit();
        let b = (v(0.0, 1.0, 0.0) - t * t[1]).unit();
        f.add(Ellipsoid(p, v(0.74, 0.7, 0.36), M3([b.cross(t), b, t])), 0.06);
        f.add(Cone(p, p + b * 1.15 + t * 0.3, 0.32, cfg.pick(0.33, 0.52)), 0.06);
        for s in [-1.0, 1.0] {
            f.add(Cone(p, p + b.cross(t) * s * 0.95, 0.32, cfg.pick(0.33, 0.52)), 0.06);
        }
    }
    let g = cfg.pick(0.46, 0.64);
    let top = |x: f64, y: f64| TORSO.p(v(x, y, -0.1));
    let guts = vec![
        vec![
            top(-0.6, -0.5),
            w + v(-1.2, -0.7, -1.4),
            w + v(-0.2, -1.1, -2.3),
            st + v(-1.0, -0.7, 1.2),
            st + v(-0.5, -0.4, -0.5),
        ],
        vec![
            top(0.7, -0.4),
            w + v(1.5, -0.3, -1.2),
            w + v(0.7, -0.8, -2.0),
            w + v(1.2, 0.2, -3.0),
            st + v(0.9, 0.0, 0.7),
            st + v(0.5, -0.2, -0.6),
        ],
        vec![top(0.1, -0.8), w + v(0.4, -1.5, -0.9), w + v(-0.5, -1.8, -1.9), w + v(-1.2, -1.0, -1.1), top(-0.8, 0.0)],
        vec![top(-0.7, 0.3), w + v(-1.4, 0.7, -1.5), w + v(-1.6, 0.6, -2.9), w + v(-0.7, 0.4, -3.3), st + v(-0.9, 0.4, -0.4)],
        vec![
            st + v(0.6, -0.5, -0.4),
            st + v(0.9, -1.0, 0.5),
            on_skirt(cfg, 0.35, 9.7, 0.35),
            on_skirt(cfg, 0.2, 8.5, 0.3),
            on_skirt(cfg, -0.1, 7.7, 0.3),
            on_skirt(cfg, -0.35, 8.4, 0.3),
            on_skirt(cfg, -0.45, 9.5, 0.3),
            st + v(-0.7, -0.8, 0.35),
            st + v(-0.4, -0.3, -0.5),
        ],
    ];
    for (i, pp) in guts.iter().enumerate() {
        let n = 13 * pp.len();
        let rs = (0..n).map(|k| g * (1.0 + 0.1 * (2.1 * k as f64 + i as f64).sin())).collect::<Vec<_>>();
        f.add(limb(&pp, &rs, 7), 0.05);
    }
}

fn ground(rr: f64, seed: u64) -> impl Prim {
    let (n1, n2) = (Noise2::new(3.0, seed), Noise2::new(0.9, seed + 1));
    let fn_ = move |p: V3| {
        let q = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let fade = ((rr - q) / 1.6).clamp(0.0, 1.0);
        let mut h = 0.12 + (0.28 * n1.at(p[0], p[1]) + 0.09 * n2.at(p[0], p[1])) * fade;
        for (x, y, a) in [(-1.6_f64, -3.4_f64, 10.0_f64), (1.5, -6.4, -14.0), (-2.2, -8.8, 4.0)] {
            // her footprints up to where she stopped
            let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
            let (u, w) = ((p[0] - x) * c + (p[1] - y) * s, -(p[0] - x) * s + (p[1] - y) * c);
            h = h - 0.28 * (-((u / 0.62).powi(2) + (w / 1.25).powi(2)).powi(2)).exp();
        }
        (p[2] - h.max(-0.25)) * 0.75
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.0))
}

/// Banana leaf: midrib p0-p1-p2 and two drooping blades, split along the side veins.
fn leaf(cfg: &Cfg, p0: V3, p1: V3, p2: V3, w: f64, slits: usize, rng: &mut Rng) -> Vec<Op> {
    let mid = spline(&[p0, p1, p2], 12);
    let t = cfg.pick(0.74, 1.2);
    let mut ops = Vec::new();
    let at = linspace(0.3, 0.82, slits).collect::<Vec<_>>();
    let uu = linspace(0.0, 1.0, 57).collect::<Vec<_>>();
    let m = polyline(&mid);
    for s in [-1.0, 1.0] {
        let cut: Vec<f64> = at.iter().map(|q| q + rng.uniform(-0.05, 0.05)).collect();
        let mut ee = Vec::new();
        for u in uu.iter().copied() {
            let (p, d) = (m(u), m((u + 0.03).min(1.0)) - m((u - 0.03).max(0.0)));
            let sd = d.cross(v(0.0, 0.0, 1.0)).unit() * s;
            let mut k = w * (PI * u.powf(0.75)).sin().max(0.0).powf(0.5);
            k *= 1.0 - 0.6 * cut.iter().map(|q| (1.0 - (u - q).abs() / 0.05).clamp(0.0, 1.0)).fold(0.0, f64::max);
            ee.push(p + sd * k + v(0.0, 0.0, 0.1 - 0.4 * k));
        }
        let panel = Panel { t, nu: 40, nv: 2, closed: true, k: 0.05, ..Panel::default() };
        ops.extend(membrane(&m, |u: f64| interp3(u, &uu, &ee), panel));
    }
    ops.push(add(limb(&every(&mid, 6), &[cfg.pick(0.5, 0.58), 0.46, 0.42, 0.4, cfg.pick(0.3, 0.5)], 4), 0.1));
    ops
}

fn banana(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let c = v(6.9, 5.2, 0.0);
    let mut ops =
        vec![add(limb(&[c - v(0.0, 0.0, 0.4), c + v(0.1, 0.0, 3.0), c + v(-0.1, 0.1, 6.4)], &[1.35, 1.0, 0.72], 6), 0.2)];
    for (i, a) in [0.3_f64, 2.3, 4.3].into_iter().enumerate() {
        // overlapping leaf sheaths
        let o = v(a.cos(), a.sin(), 0.0);
        ops.push(add(
            limb(
                &[
                    c + o * 0.75 - v(0.0, 0.0, 0.2),
                    c + o * 0.6 + v(0.0, 0.0, 2.4),
                    c + o * 0.35 + v(0.0, 0.0, 4.4 + i as f64 * 0.5),
                ],
                &[0.75, 0.55, 0.42],
                6,
            ),
            0.08,
        ));
    }
    let top = c + v(-0.1, 0.1, 6.0);
    for [a, r, z, dz, w] in [
        [-0.95_f64, 5.4_f64, 3.3_f64, -0.6_f64, 1.5_f64],
        [1.15, 3.3, 4.0, 1.2, 1.35],
        [2.75, 6.2, 3.8, 1.2, 1.55],
        [-2.2, 4.4, 2.4, -1.8, 1.35],
    ] {
        let o = v(a.cos(), a.sin(), 0.0);
        ops.extend(leaf(cfg, top, top + o * r * 0.45 + v(0.0, 0.0, z), top + o * r + v(0.0, 0.0, dz), w, 3, rng));
    }
    ops.push(add(Cone(top, top + v(0.1, -0.1, 3.6), 0.55, 0.36), 0.15)); // furled new leaf
    ops
}

/// Tipped clay pot with a flared rim, and the salt run out of it.
fn pot(cfg: &Cfg, seed: u64) -> Vec<Op> {
    // mouth down toward the front left
    let ll = Local { c: v(6.4, -5.0, 1.75), r: rot(68.0, 0.0, -38.0), s: 1.0 };
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.0, 0.0), v(2.05, 2.05, 1.8), M3::ID), 0.0),
        add(ll.cone(v(0.0, 0.0, 1.3), v(0.0, 0.0, 2.0), 1.35, 1.35), 0.25),
        add(Ring(ll.p(v(0.0, 0.0, 2.15)), ll.r.0[2].unit(), 1.25, cfg.pick(0.42, 0.55)), 0.12),
        sub(ll.cone(v(0.0, 0.0, 3.4), v(0.0, 0.0, cfg.pick(1.2, 1.7)), 0.82, cfg.pick(0.7, 0.55)), 0.1),
    ];
    for z in [0.45_f64, 0.85] {
        let r = 2.05 * (1.0 - (z / 1.8).powi(2)).sqrt();
        let line = Ring(ll.p(v(0.0, 0.0, z)), ll.r.0[2].unit(), r + 0.05, cfg.pick(0.1, 0.12));
        ops.push(if cfg.fdm { add(line, 0.05) } else { sub(line, 0.05) });
    }
    let m = ll.p(v(0.0, 0.0, 1.9));
    let fl = ll.r.0[2].zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let nz = Arc::new(Noise3::new(0.55, seed));
    for (q, rx, rz) in [(0.0, 1.0, 0.95), (1.3, 1.6, 0.75), (2.5, 1.35, 0.5)] {
        let e = Ellipsoid(v(m[0], m[1], 0.12) + fl * q, v(rx, rx * 0.85, rz), M3::ID);
        let (lo, hi) = e.bbox();
        let nz = nz.clone();
        ops.push(add(Func(move |p: V3| e.at(p) + 0.09 * nz.at(p), lo - V3::splat(0.1), hi + V3::splat(0.1)), 0.35));
    }
    ops
}

/// String of garlic: bulbs of fat cloves on a plaited stem.
fn garlic(cfg: &Cfg) -> Vec<Op> {
    let pp = spline(&[v(-9.4, -2.6, 0.5), v(-7.9, -4.4, 0.55), v(-6.6, -6.4, 0.5), v(-4.4, -7.7, 0.5)], 6);
    let mut ops = Vec::new();
    for h in [0.0, PI] {
        ops.push(add(
            limb(
                &pp.iter()
                    .copied()
                    .enumerate()
                    .map(|(i, p)| {
                        p + v((1.6 * i as f64 + h).cos(), 0.6 * (1.6 * i as f64 + h).cos(), (1.6 * i as f64 + h).sin()) * 0.22
                    })
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.3, 0.42); pp.len()],
                3,
            ),
            0.05,
        ));
    }
    for V3([x, y, a]) in [
        v(-8.6_f64, -4.9_f64, 200.0_f64),
        v(-7.7, -2.9, 40.0),
        v(-7.6, -6.6, 220.0),
        v(-5.7, -5.4, 50.0),
        v(-5.4, -8.3, 250.0),
        v(-3.6, -6.8, 60.0),
    ] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.25).unit();
        let c = v(x, y, 0.72);
        let u = d.cross(v(0.0, 0.0, 1.0)).unit();
        let w = d.cross(u);
        ops.push(add(Sphere(c, 0.66), 0.0));
        for j in 0..6 {
            let o = u * (j as f64 * PI / 3.0).cos() + w * (j as f64 * PI / 3.0).sin();
            ops.push(add(Ellipsoid(c + o * 0.42, v(0.46, 0.46, 0.74), M3([u, w, -d])), 0.04));
        }
        ops.push(add(Cone(c - d * 0.4, c - d * 1.25, 0.42, cfg.pick(0.3, 0.4)), 0.12));
    }
    ops
}

fn grass(cfg: &Cfg, rng: &mut Rng) -> Vec<Op> {
    let r = cfg.pick(0.38, 0.62);
    let mut ops = Vec::new();
    for [x, y] in [[-8.0, 5.4], [-6.2, 7.6], [3.8, 8.9], [9.7, 0.6], [-9.9, 1.4], [-1.6, 9.8]] {
        for j in 0..cfg.choose(6, 4) {
            let a = 2.0 * PI * j as f64 / 6.0 + rng.uniform(-0.3, 0.3);
            let o = v(a.cos(), a.sin(), 0.0);
            let z = rng.uniform(1.5, 2.9);
            let p = v(x, y, 0.0) + o * 0.3;
            ops.push(add(
                limb(
                    &[p, p + o * 0.25 + v(0.0, 0.0, z * 0.6), p + o * rng.uniform(0.6, 1.0) + v(0.0, 0.0, z)],
                    &[r * 1.25, r * 1.1, r * 0.8],
                    3,
                ),
                0.1,
            ));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2207;
    let (rrr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rrr, -rrr, -0.7), v(rrr, rrr, 32.0), cfg.vox(0.08));
    // lower half
    f.add(skirt(cfg), 0.0);
    legs(cfg, &mut f);
    f.sub(Ellipsoid(v(HIP[0], HIP[1], CUT + 0.15), v(1.2, 0.85, 0.75), M3::ID), 0.15);
    let ring = linspace(0.0, 2.0 * PI, 41)
        .map(|a| v(HIP[0] + 1.5 * a.sin(), HIP[1] - 1.12 * a.cos(), CUT + 0.05 + 0.2 * (5.0 * a).sin() + 0.12 * (8.0 * a).sin()))
        .collect::<Vec<_>>();
    f.add(limb(&ring, &vec![0.36; 41], 2), 0.12);
    for o in [0.0, 0.62] {
        // sash, two turns, and its knot and ends on her left hip
        f.add(
            limb(
                &linspace(-PI, PI, 49)
                    .map(|a| on_skirt(cfg, a, 8.95 + o + 0.1 * (4.0 * a + 3.0 * o).sin(), 0.05))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.36, 0.46); 49],
                2,
            ),
            0.05,
        );
    }
    let kn = on_skirt(cfg, 1.0, 9.2, 0.4);
    f.add(Ellipsoid(kn, v(0.6, 0.55, 0.58), M3::ID), 0.08);
    for [da, z1] in [[-0.12, 5.6], [0.3, 6.5]] {
        f.add(
            limb(
                &[
                    vec![kn],
                    [0.3, 0.65, 1.0]
                        .into_iter()
                        .map(|t| on_skirt(cfg, 1.0 + da * t, 9.2 + (z1 - 9.2) * t, 0.3))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
                &[0.36, 0.42, 0.46, cfg.pick(0.55, 0.6)],
                6,
            ),
            0.05,
        );
    }
    // upper half
    f.add(torso(false), 0.0);
    gore(cfg, &mut f);
    f.add(torso(true), 0.05);
    for s in [-1.0, 1.0] {
        f.add(TORSO.ell(v(s * 1.0, -1.15, 3.7), v(0.95, 0.8, 1.0), M3::ID), 0.6);
    }
    f.add(
        limb(
            &linspace(0.0, 2.0 * PI, 41).map(|a| on_torso(a, 5.75 - 0.75 * a.cos(), 0.2)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.32, 0.45); 41],
            2,
        ),
        0.06,
    );
    // arms: gaunt, with a puffed sleeve torn off above the elbow
    let sh = Pair([-1.0, 1.0].map(|s| TORSO.p(v(s * 2.3, 0.0, 5.0))));
    let el = Pair([v(-5.4, -2.2, 21.3), v(5.2, -2.2, 16.9)]);
    let wr = Pair([v(-5.9, -5.7, 23.9), v(4.9, -6.0, 15.3)]);
    for s in [-1.0, 1.0] {
        let (a, b) = (sh[s], el[s]);
        let ax = (b - a).unit();
        f.add(limb(&[a, a * 0.5 + b * 0.5, b], &[0.95, 0.82, 0.62], 6), 0.4);
        f.add(limb(&[b, b * 0.65 + wr[s] * 0.35, wr[s]], &[0.62, 0.74, 0.46], 6), 0.15);
        f.add(Sphere(b + (b - (a + wr[s]) / 2.0).unit() * 0.25, 0.5), 0.15);
        let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
        let vv = ax.cross(u);
        let c = a + ax * 0.75;
        let puff = move |at: V3| {
            let diam = v(at[0] - c[0], at[1] - c[1], at[2] - c[2]);
            let [p, q, w] = [u, vv, ax].map(|e| e[0] * diam[0] + e[1] * diam[1] + e[2] * diam[2]);
            let an = q.atan2(p);
            let r = (p * p + q * q).sqrt();
            let rr = 1.5 * (1.0 - (w / 1.9).powi(2)).clamp(0.02, 1.0).sqrt() + 0.12 * (9.0 * an + 0.6 * w).sin();
            smax((r - rr) * 0.7, w - 1.35 - 0.28 * (5.0 * an).sin(), 0.15)
        };
        f.add(Func(puff, c - V3::splat(2.1), c + V3::splat(2.1)), 0.25);
    }
    f.apply_ops(&claw_hand(cfg, wr[-1.0], v(0.1, -0.4, 0.9), v(0.2, -0.95, -0.35), 66.0, 0.32, 1.08, 1.0));
    f.apply_ops(&claw_hand(cfg, wr[1.0], v(-0.1, -0.95, -0.2), v(-0.15, 0.1, -1.0), 58.0, 0.3, 1.0, 1.0));
    // wings, then the head over them
    for [s, lift] in [[-1.0, 0.5], [1.0, 0.0]] {
        f.apply_ops(&wing(cfg, s, lift));
    }
    f.add(Cone(TORSO.p(v(0.0, 0.1, 5.6)), HEAD.p(v(0.0, 0.6, -0.7)), 0.95, 0.9), 0.35);
    hair(cfg, &mut f, &mut rng);
    let mut hf = Field::new(HEAD.c - V3::splat(3.9), HEAD.c + V3::splat(3.9), f.h);
    hf.apply_ops(&head_ops(cfg));
    f.add(Func(move |p: V3| hf.sample(p), HEAD.c - V3::splat(3.7), HEAD.c + V3::splat(3.7)), 0.08);
    let tt = vec![
        HEAD.p(v(0.0, -0.5, -1.75)),
        HEAD.p(v(0.0, -1.5, -1.75)),
        HEAD.p(v(0.1, -2.3, -2.6)),
        HEAD.p(v(0.35, -2.2, -4.0)),
        HEAD.p(v(-0.2, -2.0, -5.4)),
        HEAD.p(v(-0.7, -2.5, -6.7)),
        HEAD.p(v(-0.2, -3.2, -7.5)),
        HEAD.p(v(0.4, -3.6, -7.0)),
    ];
    f.add(
        limb(&tt, &if !cfg.fdm { vec![0.5, 0.48, 0.43, 0.4, 0.38, 0.37, 0.35, cfg.pick(0.28, 0.45)] } else { vec![0.55; 8] }, 6),
        0.08,
    );
    // base
    f.add(ground(r_top, seed), 0.1);
    for ops in [banana(cfg, &mut rng), pot(cfg, seed), garlic(cfg), grass(cfg, &mut rng)] {
        let mut g = Field::new(v(-rrr, -rrr, -0.7), v(rrr, rrr, 17.0), f.h);
        g.apply_ops(&ops);
        yokai::merge(&mut f, &g, 0.08);
    }
    f.floor(-0.55);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < 1.2 { r_top - 0.12 } else { rrr - 0.1 })));
    f.fill_voids();
    let m = f.to_solid()?;
    let head_top = HEAD.p(v(0.0, 0.0, 2.2))[2];
    let m = bevel_base(25.0, cfg).union(&m.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m.simplify(cfg.vox(0.004)), &[("head_top", head_top)])
}
