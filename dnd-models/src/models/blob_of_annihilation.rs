//! Blob of Annihilation (#1106), 50 mm base (Gargantuan, at the library's usual reduced scale): a tide of slime that
//! carries the skull of a dead god, rolling through a town.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const JAW: f64 = 24.0;
const UP: V3 = v(0.0, 0.0, 1.0);

fn limb(pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let q = spline(pts, n);
    Tube::new(
        &q,
        &linspace(0.0, 1.0, q.len()).map(|a| interp(a, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs)).collect::<Vec<_>>(),
        true,
    )
}

/// A solid sheet of slime with a lobed, rounded edge.
fn slick(h: f64, seed: u64) -> impl Prim {
    let nz = Arc::new(Noise3::new(4.0, seed));
    let func_ = {
        let nz = nz.clone();
        move |p: V3| {
            let (a, r) = ((p[1] - 2.0).atan2(p[0]), (p[0] * p[0] + (p[1] - 2.0).powi(2)).sqrt());
            let edge = 18.6 + 1.3 * (3.0 * a + 0.4).sin() + 1.1 * (5.0 * a + 1.4).sin() + 0.7 * (9.0 * a + 0.3).sin();
            let q = (1.0 - r / edge).clamp(0.0, 1.0);
            let top = h + 0.4 + 2.4 * q.powf(0.45) + 0.35 * nz.at(v(p[0], p[1], p[2] * 0.0)) * (q * 5.0).min(1.0);
            smax((p[2] - top) * 0.7, (r - edge) * 0.7, 0.7)
        }
    };
    Func(func_, v(-23.5, -23.5, h - 0.8), v(23.5, 23.5, h + 4.4))
}

/// fn(u, v, w) in the frame M (columns) at c, inside a cube of half edge e.
fn local(func_: impl Fn(f64, f64, f64) -> f64 + Send + Sync + 'static, c: V3, m: M3, e: f64) -> impl Prim {
    let g = move |p: V3| {
        let V3([u, v, w]) = m.inv(p - c);
        func_(u, v, w)
    };
    Func(g, c - V3::splat(e), c + V3::splat(e))
}

/// Broken sun disc in the plane u, w: a ring with a bead moulding and rays, a bite out of the upper left.
fn halo(cfg: &Cfg, c: V3, m: M3, seed: u64) -> impl Prim {
    let cfg = *cfg;
    let nz = Arc::new(Noise3::new(1.5, seed));
    let n = 16.0;
    let func = move |u: f64, vv: f64, w: f64| {
        let (r, a) = (u.hypot(w), w.atan2(u));
        let s = modulo(a / (2.0 * PI) * n, 1.0) - 0.5;
        let k = modulo((a / (2.0 * PI) * n).floor(), 2.0);
        let ramp = |x: f64| (x / 0.3 + 0.5).clamp(0.0, 1.0);
        let e = (r - 13.0).abs();
        let ring = (e - 1.6).max(
            vv.abs() - cfg.pick(0.75, 0.9) - cfg.pick(0.35, 0.2) * ramp(e - 0.95)
                + cfg.pick(0.25, 0.15) * ramp(0.5 - e) * ramp((0.3 - s.abs()) * 5.1),
        );
        let ln = 3.0 + 1.8 * k;
        let q = ((r - 14.0) / ln).clamp(0.0, 1.0);
        let ray = (s.abs() * 2.0 * PI / n * r - 1.5 * (1.0 - q) - 0.42)
            .max(r - 14.0 - ln)
            .max(f64::max(14.0 - r, vv.abs() - cfg.pick(0.7, 0.85) + 0.12 * q));
        let mut d = ring.min(ray);
        for (ca, half) in [(2.2, 0.27), (0.72, 0.06)] {
            // the bite, and a crack nearly through one side
            let mut gap = ((a - ca).abs() - half) * 13.0 + 0.8 * nz.at(v(u, vv, w));
            if half < 0.1 {
                gap = gap.max(12.6 - r);
            }
            d = smax(d, -gap, 0.1);
        }
        d * 0.75
    };
    local(func, c, m, 20.5)
}

/// Top of a round watchtower: parapet with merlons, corbels, coursed stone, windows, a ragged break below.
fn tower(c: V3, m: M3) -> impl Prim {
    let nz = Arc::new(Noise3::new(1.3, 77));
    let func = move |u: f64, vv: f64, w: f64| {
        let (r, a) = (u.hypot(vv), vv.atan2(u));
        let row = (w / 1.15).floor();
        let joint = ((w / 1.15 - row - 0.5).abs() * -1.0 + 0.5).min(0.5) * 1.15;
        let vert = (modulo(a / (2.0 * PI) * 11.0 + 0.5 * modulo(row, 2.0), 1.0) - 0.5).abs();
        let vert = (0.5 - vert) * 2.0 * PI / 11.0 * 3.4;
        let groove = 0.16 * f64::clamp(1.0 - joint.min(vert) / 0.17, 0.0, 1.0);
        let shaft = (r - 3.4 + groove).max((w - 5.4).max(-4.6 - w + 1.1 * nz.at(v(u, vv, w * 0.0))));
        let corb = (r - 3.4 - 0.95 * ((w - 3.4) / 1.2).clamp(0.0, 1.0)).max((3.4 - w).max(w - 5.6));
        let corb = corb.max(if w < 4.5 { ((modulo(a / (2.0 * PI) * 12.0, 1.0) - 0.5).abs() - 0.27) * 1.8 } else { -9.0 });
        let mer = ((modulo(a / (2.0 * PI) * 7.0, 1.0) - 0.5).abs() - 0.3) * 3.6;
        let par = (r - 4.35).max(3.15 - r).max((5.0 - w).max((w - 8.0).max((w - 6.5).min(mer))));
        let mut d = shaft.min(corb).min(par);
        for k in 0..3 {
            // arched windows
            let b = 2.0 * PI * k as f64 / 3.0 - 1.75;
            let (x, y) = (u * b.cos() + vv * b.sin(), -u * b.sin() + vv * b.cos());
            let win = (if w > 1.0 { y.hypot(w - 1.0) - 0.62 } else { (y.abs() - 0.62).max(-1.1 - w) }).max(2.5 - x);
            d = d.max(-win);
        }
        d * 0.8
    };
    local(func, c, m, 9.6)
}

/// Timber-framed cottage with a shingled roof, sinking at a tilt. Local x along the ridge, front at -y.
fn cottage(cfg: &Cfg, o: &mut Vec<Op>, c: V3, m: M3) {
    let cfg = *cfg;
    let l = Local::new(c, m, 1.0);
    let (ex, ey, hw, hr) = (4.0, 3.1, 4.6, 4.0);
    let body = move |u: f64, vv: f64, w: f64| {
        let gable = w - hw + vv.abs() * hr / ey;
        (u.abs() - ex).max(vv.abs() - ey).max((gable * 0.62).max(-2.5 - w))
    };
    let roof = move |u: f64, vv: f64, w: f64| {
        let n = hr / (ey + 0.7);
        let t = (w - hw - hr - 0.35 + vv.abs() * n) / f64::sqrt(1.0 + n * n);
        let s = vv.abs() / 0.95;
        let t = t
            + cfg.pick(0.32, 0.2) * (1.0 - modulo(s, 1.0))
            + cfg.pick(0.12, 0.0) * f64::from((modulo(u / 0.95 + 0.5 * modulo(s.floor(), 2.0), 1.0) - 0.5).abs() > 0.4);
        t.max(-t - 1.15).max((u.abs() - ex - 0.6).max(vv.abs() - ey - 0.75)) * 0.8
    };
    o.push(add(local(body, c, m, 11.0), 0.0));
    o.push(add(local(roof, c, m, 11.0), 0.0));
    let r = 0.33;
    for x in [-ex, -1.2, 1.3, ex] {
        o.push(add(l.cuboid([x, -ey, 1.2], [r, r, 3.4], 0.05), 0.0));
    }
    for z in [0.1, 2.5, hw - 0.2] {
        o.push(add(l.cuboid([if z > 2.0 { 0.0 } else { 2.4 }, -ey, z], [if z > 2.0 { ex } else { 1.5 }, r, r * 0.9], 0.05), 0.0));
    }
    for sx in [-1.0, 1.0] {
        // gable ends
        o.push(add(l.cuboid([sx * ex, 0.0, hw - 0.2], [r, ey, r], 0.05), 0.0));
        o.push(add(l.cuboid([sx * ex, 0.0, 3.5], [r, r, 4.4], 0.05), 0.0));
        o.push(sub(l.cuboid([sx * ex, -1.6, 2.6], [0.5, 0.7, 0.8], 0.05), 0.0));
    }
    o.push(sub(l.cuboid([0.05, -ey, 1.2], [0.85, 0.5, 2.3], 0.1), 0.0)); // door
    o.push(sub(l.cuboid([2.65, -ey, 3.4], [0.75, 0.5, 0.55], 0.05), 0.0));
    o.push(sub(l.cuboid([-2.6, -ey, 3.4], [0.75, 0.5, 0.55], 0.05), 0.0));
    o.push(add(l.cuboid([2.4, 1.0, 8.2], [0.8, 0.8, 2.6], 0.1), 0.0));
    o.push(add(l.cuboid([2.4, 1.0, 10.4], [1.05, 1.05, 0.35], 0.1), 0.0));
    o.push(sub(l.cuboid([2.4, 1.0, 11.0], [0.45, 0.45, 0.6], 0.05), 0.0));
}

/// Townsman, 5.5 mm, running with both arms thrown up.
fn runner(cfg: &Cfg, o: &mut Vec<Op>, g: V3, yaw: f64) {
    let l = Local::new(g, rot(0.0, 0.0, yaw), 1.0);
    let r = cfg.pick(0.45, 0.58);
    o.push(add(l.cone([0.0, 0.0, 2.5], [0.0, -0.55, 4.0], 0.62, 0.8), 0.0));
    o.push(add(l.sphere([0.0, -0.8, 5.35], 0.78), 0.1));
    for (a, b, c) in [
        (v(0.35, 0.0, 2.5), v(0.5, -1.2, 1.7), v(0.5, -1.1, 0.2)),
        (v(-0.35, 0.0, 2.5), v(-0.45, 0.4, 1.3), v(-0.45, 1.6, 0.6)),
        (v(0.75, -0.5, 4.1), v(1.6, -0.6, 4.6), v(1.75, -0.8, 6.0)),
        (v(-0.75, -0.5, 4.1), v(-1.6, -0.6, 4.6), v(-1.85, -0.5, 5.9)),
    ] {
        o.push(add(l.cone(a.0, b.0, r, r), 0.12));
        o.push(add(l.cone(b.0, c.0, r, r), 0.08));
    }
    o.push(add(l.cone([0.0, 0.1, 2.9], [0.0, 0.5, 1.8], 0.75, 1.0), 0.1)); // tunic skirt
    o.push(add(l.ell([-0.45, 1.6, 0.3], [0.5, 0.6, 0.6]), 0.1));
}

/// Colossal bone hand from the wrist W, palm along f, back of the hand along u, fingertips on the ground.
fn bone_hand(o: &mut Vec<Op>, h: f64, w: V3, f: V3, u: V3) {
    let f = f.unit();
    let u = (u - f * f.dot(u)).unit();
    let s = f.cross(u);
    for (a, b) in [(-0.7, 0.0), (0.7, 0.0), (0.0, 0.9), (-0.9, 1.0), (0.95, 1.0)] {
        // carpals
        o.push(add(Ellipsoid(w + s * a + f * b, v(0.95, 0.8, 0.95), M3::ID), 0.15));
    }
    for (i, x) in [-1.95, -0.65, 0.65, 1.95].into_iter().enumerate() {
        let k = w + f * (4.6 - 0.25 * (i as f64 - 1.4).abs()) + s * x * 1.12 + u * 0.4;
        let d = (f + s * x * 0.17).unit();
        let m = k + d * (2.9 - 0.3 * (i as f64 - 1.4).abs()) + u * 0.7;
        let t = m + d * 2.0 - u * 1.7;
        let e = v(t[0] + d[0] * 0.5, t[1] + d[1] * 0.5, h + 0.15);
        for (a, b, ra) in [(w + f * 1.0 + s * x * 0.6, k, 0.6), (k, m, 0.56), (m, t, 0.52)] {
            o.push(add(
                Tube::new(&[a, a * 0.7 + b * 0.3, a * 0.3 + b * 0.7, b], &[ra * 1.2, ra * 0.88, ra * 0.88, ra * 1.25], false),
                0.08,
            ));
            o.push(add(Sphere(b, ra * 1.42), 0.12));
        }
        o.push(add(Cone(t, e, 0.58, 0.45), 0.08));
    }
    let k = w + f * 1.6 - s * 2.6;
    let t = k + f * 2.2 - s * 1.0;
    o.push(add(Tube::new(&[w - s * 0.8 + f * 0.4, k], &[0.7, 0.62], false), 0.1));
    o.push(add(Sphere(k, 0.85), 0.12));
    o.push(add(Tube::new(&[k, t], &[0.6, 0.6], false), 0.08));
    o.push(add(Sphere(t, 0.78), 0.1));
    o.push(add(Cone(t, v(t[0], t[1], h + 0.15) + f * 0.7, 0.58, 0.46), 0.08));
}

/// A point of the closed mandible, turned down JAW degrees about the jaw joints (skull units).
fn jaw(q: V3) -> V3 {
    let (c, s_) = (JAW.to_radians().cos(), JAW.to_radians().sin());
    let h = v(0.0, -0.05, -1.1);
    h + M3([v(1.0, 0.0, 0.0), v(0.0, c, s_), v(0.0, -s_, c)]) * (q - h)
}

/// The god's skull, facing local -Y, cranium half width 1.85 units. Built for this size: `undead.skull_ops` is
/// proportioned for a 4 mm skull, with a jaw at the minimum feature size.
fn skull(cfg: &Cfg, c: V3, rm: M3, s: f64, seed: u64) -> (Vec<Op>, Local) {
    let (mut ops, l) = (Vec::new(), Local::new(c, rm, s));
    ops.push(add(l.ell([0.0, 0.3, 0.3], [1.85, 2.2, 1.9]), 0.0 * s));
    ops.push(add(l.ell([0.0, -1.1, 0.55], [1.55, 1.1, 1.3]), 0.12 * s));
    ops.push(add(l.ell([0.0, -1.45, -1.35], [0.98, 0.98, 0.72]), 0.1 * s)); // maxilla
    for sx in [-1.0, 1.0] {
        ops.push(add(l.cone([sx * 0.98, -1.9, -1.12], [sx * 1.62, -1.2, -0.82], 0.3, 0.27), 0.12 * s)); // cheekbone and arch
        ops.push(add(l.cone([sx * 1.4, -1.5, -0.9], [sx * 1.5, -1.5, 0.25], 0.27, 0.24), 0.12 * s)); // outer rim of the socket
        ops.push(add(l.cone([sx * 1.62, -1.2, -0.82], [sx * 1.85, 0.1, -0.6], 0.22, 0.2), 0.04 * s));
        ops.push(sub(l.ell([sx * 1.95, -0.7, -0.15], [0.35, 0.75, 0.6]), 0.08 * s)); // temple
        ops.push(sub(l.ell_r([sx * 0.82, -2.15, -0.5], [0.56, 1.0, 0.5], rot(0.0, sx * 16.0, 0.0)), 0.03 * s)); // socket
        ops.push(sub(l.ell([sx * 0.95, -2.3, -1.42], [0.22, 0.32, 0.2]), 0.08 * s)); // under the cheekbone
        ops.push(add(l.cone([sx * 0.2, -2.12, -0.02], [sx * 1.42, -1.66, 0.34], 0.25, 0.22), 0.1 * s));
        // scowling brow
    }
    ops.push(add(l.cone([0.0, -2.05, -0.05], [0.0, -2.3, -0.58], 0.22, 0.15), 0.06 * s)); // nasal bones
    let w = cfg.pick(0.0, 0.055); // the FDM build grows the bone
    for sx in [-1.0, 1.0] {
        // nasal aperture: a tall inverted heart
        ops.push(sub(l.cone([sx * 0.05, -2.55, -0.82], [sx * 0.19, -2.5, -1.2], 0.12 + w, 0.17 + w), 0.015 * s));
        ops.push(sub(l.cone([sx * 0.05, -2.2, -0.9], [sx * 0.17, -2.2, -1.2], 0.1 + w, 0.15 + w), 0.015 * s));
    }
    // mandible: a deep plate, two stacked tubes
    let half = vec![
        v(1.6, 0.0, -1.0),
        v(1.56, -0.2, -1.7),
        v(1.46, -0.45, -2.4),
        v(1.12, -1.35, -2.72),
        v(0.62, -2.05, -2.8),
        v(0.0, -2.32, -2.82),
    ];
    let u = [half.clone(), half.iter().rev().skip(1).copied().map(|V3([x, y, z])| v(-x, y, z)).collect::<Vec<_>>()].concat();
    let rr = vec![0.2, 0.25, 0.3, 0.27, 0.28, 0.34];
    ops.push(add(
        limb(
            &u.iter().copied().map(|q| l.at(jaw(q))).collect::<Vec<_>>(),
            &[rr.clone(), rr.iter().rev().skip(1).copied().collect::<Vec<_>>()].concat().iter().copied().map(|r| r * s).collect::<Vec<_>>(),
            4,
        ),
        0.05 * s,
    ));
    let u2 = u[3..u.len() - 3].iter().copied().map(|V3([x, y, z])| v(x * 0.96, y + 0.04, z + 0.3)).collect::<Vec<_>>();
    ops.push(add(limb(&u2.iter().copied().map(|q| l.at(jaw(q))).collect::<Vec<_>>(), &vec![0.2 * s; u2.len()], 4), 0.05 * s));
    for i in 0..8 {
        // teeth
        let a = (-70.0 + i as f64 * 20.0).to_radians();
        let eye = [2, 5].contains(&i);
        let q = v(0.86 * a.sin(), -1.55 - 0.8 * a.cos(), -1.82);
        ops.push(add(
            l.cone(q.0, (q + v(0.0, -0.03, -(if eye { 0.6 } else { 0.36 }))).0, 0.175, if eye { 0.09 } else { 0.135 }),
            0.015 * s,
        ));
        let q = v(0.88 * a.sin(), -1.42 - 0.84 * a.cos(), -2.4);
        ops.push(add(
            l.cone(jaw(q).0, jaw(q + v(0.0, 0.0, if eye { 0.5 } else { 0.32 })).0, 0.17, if eye { 0.09 } else { 0.13 }),
            0.015 * s,
        ));
    }
    for sx in [-1.0, 1.0] {
        let horn = vec![v(1.3, -0.75, 1.2), v(2.2, -0.95, 1.75), v(2.75, -1.5, 2.6), v(2.5, -2.0, 3.6)];
        let mut qq = spline(&horn.iter().copied().map(|V3([x, y, z])| l.p(sx * x, y, z)).collect::<Vec<_>>(), 14);
        let mut t = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
        if sx < 0.0 {
            // the right one is snapped off
            qq.truncate(24);
            t.truncate(24);
        }
        let r = (t.iter().map(|&a| 1.0 - a).map(|a| a.powf(0.8)).map(|a| 0.44 * a).map(|a| a + 0.11).map(|a| s * a).collect::<Vec<_>>())
            .iter()
            .zip(&t.iter().map(|&a| a * 60.0).map(|a| a.sin()).map(|a| 0.06 * a).map(|a| 1.0 + a).collect::<Vec<_>>())
            .map(|(a, b)| a * b)
            .collect::<Vec<_>>();
        ops.push(add(Tube::new(&qq, &r, false), 0.06 * s));
        if sx < 0.0 {
            ops.push(sub(
                Sphere(qq[qq.len() - 1] + (qq[qq.len() - 1] - qq[qq.len() - 3]).unit() * r[r.len() - 1] * 0.9, r[r.len() - 1] * 0.95),
                0.02 * s,
            ));
        }
    }
    let mut rng = Rng::new(seed);
    for (st, d) in [([0.5, 0.9], [0.25, -1.0]), ([-0.7, 1.3], [-0.5, -0.8])] {
        // cracks over the forehead
        let (mut q, mut pts) = (st, Vec::new());
        for _ in 0..6 {
            pts.push(q);
            let e = [d[0] + rng.normal(0.0, 0.75), d[1] + rng.normal(0.0, 0.75)];
            let k = 0.3 / f64::hypot(e[0], e[1]);
            q = [q[0] + e[0] * k, q[1] + e[1] * k];
        }
        let mut pp = Vec::new();
        for [x, z] in pts.iter().copied() {
            let y = -1.12 - 1.1 * 0.05f64.max(1.0 - f64::powi(x / 1.55, 2) - f64::powi((z - 0.55) / 1.3, 2)).sqrt();
            pp.push(l.p(x, y, z));
        }
        ops.push(sub(Tube::new(&pp, &linspace(0.42, 0.22, pp.len()).collect::<Vec<_>>(), false), 0.01 * s));
    }
    (ops, l)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1106;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let p0 = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (sc, s_r, ss) = (p0(0.0, -3.4, 20.0), rot(-6.0, 5.0, 8.0), 4.0);
    let (skull, l) = skull(cfg, sc, s_r, ss, seed);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 36.0), cfg.vox(cfg.pick(0.165, 0.175)));
    // ---- slime: slick, mound and the wave that carries the skull
    let mut ops = vec![
        add(slick(h, seed), 0.0),
        add(Ellipsoid(p0(0.0, 5.0, 3.0), v(15.5, 13.0, 8.5), M3::ID), 3.0),
        add(Ellipsoid(p0(0.5, 6.0, 11.0), v(12.0, 9.5, 11.0), M3::ID), 3.0),
        add(Ellipsoid(p0(0.0, 5.4, 20.5), v(9.4, 7.8, 8.6), M3::ID), 3.0),
        add(Ellipsoid(p0(-9.5, 9.0, 7.5), v(6.0, 6.0, 7.0), M3::ID), 2.5),
        add(Ellipsoid(p0(9.6, 7.5, 8.5), v(6.0, 6.5, 7.0), M3::ID), 2.5),
    ];
    // collar of slime climbing round the cheeks
    for sx in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[p0(sx * 9.0, 0.0, 6.0), p0(sx * 9.8, -2.2, 12.0), p0(sx * 8.9, -1.6, 18.0), p0(sx * 7.6, 0.8, 25.0)],
                &[4.6, 3.0, 2.3, 2.6],
                6,
            ),
            2.2,
        ));
    }
    // pseudopods
    ops.push(add(
        limb(&[p0(-10.0, 5.0, 9.0), p0(-15.6, 3.4, 13.0), p0(-18.0, 0.0, 18.5), p0(-16.6, -2.4, 23.5)], &[4.6, 3.1, 2.4, 2.3], 6),
        2.2,
    ));
    ops.push(add(
        limb(
            &[p0(9.0, 11.0, 11.0), p0(13.6, 13.0, 16.0), p0(15.6, 12.0, 21.5), p0(13.6, 9.6, 25.6), p0(10.8, 9.6, 25.4)],
            &[4.2, 2.8, 2.0, 1.5, 1.2],
            6,
        ),
        2.2,
    ));
    ops.push(add(limb(&[p0(8.0, 1.0, 6.0), p0(12.5, -3.5, 7.0), p0(11.7, -7.0, 4.2)], &[4.4, 3.3, 2.5], 6), 2.0));
    f.apply_ops(&ops);
    let (n1, n2, wp) = (
        Arc::new(Noise3::with_size(1.0, seed + 1, 64)),
        Arc::new(Noise3::with_size(1.0, seed + 2, 64)),
        Arc::new(Noise3::new(7.0, seed + 3)),
    );
    f.map(|p, d| {
        if d.abs() >= 1.2 {
            return d;
        }
        let w = wp.at(p);
        let r1 = 0.5 - n1.at(v((p[0] + 1.6 * w) / 2.6, (p[1] + 1.6 * w) / 2.6, p[2] / 11.0)).abs();
        let r2 = 0.5 - n2.at(v((p[0] + w) / 1.2, (p[1] + w) / 1.2, p[2] / 6.0)).abs();
        d - ((p[2] - h - 1.0) / 2.5).clamp(0.1, 1.0) * (0.95 * (r1 - 0.28) + 0.3 * (r2 - 0.28))
    });
    // ---- over the skull: runs down the forehead, the flood from the mouth, drips
    let mut o = Vec::new();
    // a sheet over the vault, torn into runs of different lengths
    o.push(add(Ellipsoid(l.p(0.0, 1.0, 0.75), v(7.9, 7.6, 7.2), s_r), 2.0));
    for (x, ys, zs, w0) in [
        (-1.25, v(-0.3, -1.05, -1.4), v(1.6, 1.2, 0.85), 1.5),
        (-0.62, v(-0.4, -1.6, -2.02), v(2.0, 1.35, 0.35), 1.6),
        (0.02, v(-0.4, -1.45, -1.72), v(2.05, 1.55, 1.2), 1.7),
        (0.55, v(-0.4, -1.55, -1.92), v(2.0, 1.45, 0.75), 1.4),
        (1.2, v(-0.3, -0.95, -1.3), v(1.65, 1.35, 1.05), 1.5),
    ] {
        let q = [vec![l.p(x * 0.9, 0.7, 2.0)], ys.0.into_iter().zip(zs.0).map(|(y, z)| l.p(x, y, z)).collect::<Vec<_>>()].concat();
        o.push(add(limb(&q, &[2.4, w0, w0 * 0.62, w0 * 0.55], 6), 1.5));
        o.push(add(Ellipsoid(q[q.len() - 1], v(w0 * 0.62, w0 * 0.62, w0 * 0.85), M3::ID), 0.5));
    }
    let lip = l.at(jaw(v(0.1, -2.2, -2.25)));
    o.push(add(
        limb(
            &[
                l.p(0.0, 0.6, -1.9),
                l.at(jaw(v(0.0, -1.2, -2.2))),
                lip,
                lip + v(0.2, -2.0, -1.2),
                lip + v(0.3, -2.9, -4.2),
                p0(0.6, -14.6, 0.4),
            ],
            &[2.6, 2.3, 1.45, 1.3, 1.5, 3.0],
            6,
        ),
        0.6,
    ));
    for sx in [-1.0, 1.0] {
        let q = l.at(jaw(v(sx * 0.75, -1.9, -2.5)));
        o.push(add(
            limb(
                &[q + v(0.0, 1.0, 0.6), q + v(0.0, -1.1, 0.2), q + v(0.0, -1.5, -2.2), v(q[0], q[1] - 1.6, h + 2.0)],
                &[1.0, 0.8, 0.62, 1.1],
                6,
            ),
            0.6,
        ));
        let (up, dn) = (l.p(sx * 0.55, -1.75, -1.75), l.at(jaw(v(sx * 0.6, -1.5, -2.5)))); // strings across the mouth
        o.push(add(limb(&[up + v(0.0, 1.0, 0.8), (up + dn) / 2.0, dn], &[1.2, 0.55, 0.9], 6), 0.5));
    }
    o.push(add(Ellipsoid(p0(0.6, -14.8, 0.4), v(5.6, 4.6, 1.8), M3::ID), 1.2));
    o.push(add(Ellipsoid(p0(0.0, -9.5, 1.5), v(7.5, 7.0, 3.6), M3::ID), 2.0));
    for (x, y, z, ln) in
        [(-16.4, 1.6, 13.5, 4.2), (-18.4, -0.8, 17.6, 4.6), (15.8, 11.6, 20.5, 4.6), (12.4, 9.4, 24.8, 4.4), (14.6, 13.0, 16.2, 3.4)]
    {
        let q = p0(x, y, z);
        o.push(add(limb(&[q, q - UP * ln * 0.45, q - UP * ln * 0.8], &[1.3, 0.66, 0.6], 6), 0.8));
        o.push(add(Ellipsoid(q - UP * ln * 0.95, v(0.9, 0.9, 1.2), M3::ID), 0.4));
    }
    f.apply_ops(&o);
    let mut rng = Rng::new(seed);
    for i in 0..60 {
        // blisters and burst craters, clear of the skull
        let a = rng.uniform(-0.35, PI + 0.35);
        let d = v(a.cos(), a.sin(), rng.uniform(-0.3, 0.6)).unit();
        let tp = f.surface_point(p0(0.0, 5.0, 10.0), d, 17.0);
        let Some(tp) = tp else {
            continue;
        };
        if tp[2] < h + 1.8 {
            continue;
        }
        let r = rng.uniform(0.5, 1.4);
        if i % 5 == 0 {
            let r = r.max(1.0);
            f.add(Ring(tp - d * 0.1, d.unit(), r, 0.48), 0.5);
            f.sub(Ellipsoid(tp + d * 0.3, V3::splat(r * 0.75), M3::ID), 0.25);
        } else {
            f.add(Sphere(tp - d * r * 0.35, r), 0.4);
        }
    }
    // ---- bone, stone and timber
    let mut g = Field::new(v(-r_top, -r_top, h - 0.4), v(r_top, r_top, h + 43.0), cfg.vox(cfg.pick(0.15, 0.16)));
    g.apply_ops(&skull);
    let hm = rot(-8.0, 8.0, 6.0);
    let mut o = Vec::new();
    let hc = p0(0.0, 4.6, 22.5);
    o.push(add(halo(cfg, hc, hm, seed + 5), 0.0));
    let tc = p0(-15.4, -3.0, 27.0);
    o.push(add(tower(tc, rot(14.0, 13.0, 20.0)), 0.0));
    bone_hand(&mut o, h, p0(11.6, -8.4, 3.7), v(0.12, -1.0, -0.1), v(0.0, 0.0, 1.0));
    cottage(cfg, &mut o, p0(-13.2, -11.6, 0.2), rot(-3.0, 9.0, -24.0));
    runner(cfg, &mut o, p0(-4.6, -20.6, 0.2), 62.0);
    g.apply_ops(&o);
    if cfg.fdm {
        g.map(|_, d| d - 0.17);
    }
    // ---- slime taking hold of them
    let mut o = Vec::new();
    let t = Local::new(tc, rot(14.0, 13.0, 20.0), 1.0);
    o.push(add(
        limb(
            &linspace(0.4, 6.0, 11).map(|a| t.p(4.0 * a.cos(), 4.0 * a.sin(), -2.7 + 0.42 * a)).collect::<Vec<_>>(),
            &[2.0, 1.7, 1.5, 1.2, 0.8],
            6,
        ),
        0.4,
    ));
    o.push(add(Ellipsoid(t.p(0.0, 0.0, -4.0), v(3.3, 3.3, 2.4), M3::ID), 1.0));
    o.push(add(
        limb(
            &[p0(-9.0, -2.0, 5.0), p0(-10.6, -7.0, 7.6), p0(-11.4, -9.8, 9.2), p0(-12.4, -12.4, 7.2), p0(-13.0, -14.2, 5.8)],
            &[4.2, 3.0, 1.9, 1.3, 1.0],
            6,
        ),
        1.0,
    ));
    o.push(add(
        limb(&[p0(-13.0, -2.0, 2.0), p0(-17.2, -7.0, 4.6), p0(-18.2, -9.8, 4.0), p0(-18.6, -12.4, 1.2)], &[3.6, 2.2, 1.5, 1.3], 6),
        1.0,
    ));
    o.push(add(Ellipsoid(p0(-13.4, -8.6, 0.8), v(7.2, 5.4, 2.4), M3::ID), 1.2));
    f.apply_ops(&o);
    for q in [&mut f, &mut g] {
        q.map(|p, d| {
            d.max((h - 0.5 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2) - 1.0 * ((p[2] - h - 1.0) / 3.0).clamp(0.0, 1.0)))
        });
        q.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    }
    let filled = (0..g.d.len()).filter(|&i| g.d[i] < 0.0).map(|i| i % g.n[2]).max().unwrap_or(0);
    let top = g.lo[2] + g.h * filled as f64 - h; // -> info
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    let mut pits = Field::new(v(-r_top, -r_top, h - 0.35), v(r_top, r_top, h + 1.2), cfg.vox(0.16));
    for (x, y, a, s) in [(6.5, -20.6, 20.0, 1.0), (20.6, -7.0, 70.0, 1.0), (19.0, 11.5, 40.0, 1.0), (-20.8, 6.0, 80.0, 0.9)] {
        pits.add(Ellipsoid(p0(x, y, 0.45), v(1.9, 1.3, 0.75) * s, rot(0.0, 0.0, a)), 0.3);
        for j in 0..3 {
            pits.add(
                Ellipsoid(
                    p0(x + 1.6 * (a + 2.0 * j as f64).cos(), y + 1.6 * (a + 2.0 * j as f64).sin(), 0.45),
                    v(0.8, 0.7, 0.6) * s,
                    M3::ID,
                ),
                0.3,
            );
        }
    }
    let m = base.difference(&pits.to_solid()?).union(&f.to_solid()?).union(&g.to_solid()?);
    let mut parts = m.decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    // only crumbs may be dropped
    if !cfg.draft && parts[1..].iter().any(|q| q.volume() > 0.05) {
        return Err("a loose piece of slime".into());
    }
    let solid = parts.remove(0);
    Ok(Built { pieces: vec![("", solid)], info: vec![("top", top)] })
}
