//! Noble Prodigy (#1146), Medium, 25 mm base: a young aristocrat for whom magic has always been easy, one boot up on a
//! stack of the family's tomes, chin raised, conjuring a ringed star on one palm without a glance at the book in the other.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::courtly::Sheet;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::Skirt;
use crate::kits::{bandit, common, figure as hands, undead};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 31.0;
/// height of the stack of books under the right boot
const STEP: f64 = 2.75;
fn pose(h: f64) -> (Pose, Pair<f64>) {
    let s: f64 = 1.05;
    let za = h + 1.25 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.2, 0.7, 0.0),
        pelvis_rot: v(-3.0, 3.0, -8.0),
        chest_rot: v(-7.0, -4.0, -4.0),
        head_rot: v(-4.0, 3.0, -16.0),
        ankle: Sides(v(-2.7, -3.7, za + STEP), v(2.7, 1.9, za + 0.1)),
        toe: Sides(v(-0.22, -1.0, 0.0), v(0.6, -0.8, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.1), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-7.7, -3.6, h + 21.6), v(4.7, -4.7, h + 18.4)),
        elbow_pole: Sides(v(-0.6, 0.6, -0.8), v(0.9, 0.35, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.2, 0.7, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, Pair([h + STEP, h + 0.1]))
}

/// Hair combed back over the scalp to the nape, circlet over it, ribbon bow and tail, two loose locks.
fn hair(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let p = |q: V3| j.on_head(q);
    let hs = j.hs;
    let rh = j.rh;
    let (cc, cr) = (v(0.0, 0.42, 0.38), v(1.9, 2.2, 2.08));
    f.add(Ellipsoid(p(cc), cr * hs, rh), 0.25);
    let gather = v(0.0, 0.93, -0.42).unit();
    let n = cfg.choose(19, 11);
    for i in 0..n {
        let phi = (-108.0 + 216.0 * i as f64 / (n as f64 - 1.0)).to_radians();
        let el = (38.0 - 21.0 * 1.0_f64.min(phi.abs() / 1.6).powf(1.5)).to_radians();
        let u0 = v(phi.sin() * el.cos(), -phi.cos() * el.cos(), el.sin());
        let om = u0.dot(gather).clamp(-1.0, 1.0).acos();
        let (mut pts, mut rs) = (vec![], vec![]);
        for t in linspace(0.0, 1.0, 13) {
            let u = (u0 * ((1.0 - t) * om).sin() + gather * (t * om).sin()) / om.sin();
            let quiff = cfg.pick(0.15, 0.08) * (-((t - 0.16) / 0.16).powi(2)).exp() * 0.0_f64.max(phi.cos()).powf(1.5);
            pts.push(p(cc + u.zip(cr, |a, b| a * b) * (0.985 + quiff + 0.03 * (i % 2) as f64 * (PI * t).sin())));
            rs.push(cfg.pick(0.36, 0.55) * (0.75 + 0.35 * (PI * 1.0_f64.min(t * 1.2)).sin()));
        }
        f.add(Tube::new(&pts, &rs, false), cfg.pick(0.08, 0.3));
    }
    let g = p(cc + gather.zip(cr, |a, b| a * b) * 1.08);
    let back = rh * v(0.0, 1.0, 0.0);
    for (o, ln) in [(-0.42, 4.5), (0.42, 4.9), (0.0, 5.5)] {
        // tail, blown a little to the left
        let a = g + rh * v(o * 0.8, 0.0, 0.0);
        let q = undead::spline(
            &[
                a,
                a + back * 0.75 - UP * 1.2 + v(o * 0.5, 0.0, 0.0),
                a + back * 0.95 - UP * ln * 0.6 + v(0.5 + o * 0.7, 0.0, 0.0),
                a + back * 1.5 - UP * ln + v(1.5 + o, 0.0, 0.0),
            ],
            5,
        );
        let r = linspace(0.0, 1.0, q.len())
            .map(|w| interp(w, &[0.0, 0.4, 1.0], &[0.5, 0.68, cfg.pick(0.26, 0.5)]))
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &r, false), 0.1);
    }
    f.add(Ring(g + back * 0.35 - UP * 0.25, (back - UP).unit(), 0.62, cfg.pick(0.28, 0.42)), 0.05);
    for sx in [-1.0, 1.0] {
        // ribbon bow
        let c = g + back * 0.55 + rh * v(sx * 1.05, 0.0, 0.2);
        f.add(Ellipsoid(c, v(0.95, 0.42, 0.62), rh * rot(0.0, sx * -18.0, 0.0)), 0.08);
        if !cfg.fdm {
            f.sub(Ellipsoid(c + back * 0.42 + rh * v(sx * 0.15, 0.0, 0.0), v(0.5, 0.2, 0.28), rh), 0.05);
        }
    }
    f.add(Sphere(g + back * 0.75, 0.5), 0.05);
    for sx in [-1.0, 1.0] {
        // loose locks lying on the temples
        let mut q: Vec<V3> = Vec::new();
        for (y, z) in [(-0.75, 1.0), (-0.95, 0.45), (-0.85, -0.15), (-0.8, -0.75), (-0.95, -1.35)] {
            let d = rh * v(sx, -0.5, 0.0).unit();
            if let Some(a) = f.surface_point(p(v(0.0, y + 0.6, z)), d, 3.2) {
                q.push(a + d * 0.12);
            }
        }
        let q = undead::spline(&q, 5);
        f.add(Tube::new(&q, &linspace(cfg.pick(0.36, 0.5), cfg.pick(0.22, 0.42), q.len()).collect::<Vec<_>>(), false), 0.08);
    }
}

fn circlet(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let p = |q: V3| j.on_head(q);
    let rh = j.rh;
    let (c, ax) = (p(v(0.0, 0.3, 1.0)), rh * v(0.0, 0.2, 1.0).unit());
    let fw = rh * v(0.0, -1.0, 0.0);
    let ring = pose::surface_ring(f, c, ax, fw, 48, 0.05, 4.5, None);
    let mut all = ring.clone();
    all.push(ring[0]);
    f.add(Tube::new(&all, &vec![cfg.pick(0.3, 0.45); all.len()], false), 0.04);
    let q = ring[0];
    f.add(Ellipsoid(q + fw * 0.12 + ax * 0.22, v(0.4, 0.36, 0.62) * cfg.pick(1.0, 1.15), basis(ax, fw)), 0.04);
    for i in [5, 43] {
        f.add(Sphere(ring[i] + ax * 0.2, cfg.pick(0.33, 0.46)), 0.04);
    }
}

/// Open book at c. R's columns: across the spread, from the foot to the head of the page, out of the page.
fn grimoire_ops(cfg: &Cfg, c: V3, r: M3) -> Vec<Op> {
    let (w, l) = (2.45, 1.85);
    let ln = cfg.pick(0.42, 0.75);
    let cf = *cfg;
    let pages = move |p: V3| {
        let V3([x, y, z]) = r.inv(p - c);
        let t = (x.abs() / w).clamp(0.0, 1.0);
        let top = 0.34 + 0.95 * (t + 0.01).sqrt() * (1.0 - 0.52 * t);
        let q = y / ln;
        let row = (q - q.round_ties_even()).abs() * ln;
        let short = if modulo(q.round_ties_even(), 3.0) == 0.0 { 0.62 } else { 0.84 };
        let wr = cf.pick(0.09, 0.0)
            * (-(row / 0.1).powi(2)).exp()
            * f64::from(t > 0.2)
            * f64::from(t < short)
            * f64::from(y.abs() < l - 0.3);
        ((z - top + wr) * 0.8).max(-z - 0.05).max((x.abs() - w).max(y.abs() - l))
    };
    let e = r.extent(v(w + 0.2, l + 0.2, 1.5));
    let at = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let mut ops = vec![add(Func(pages, c - e, c + e), 0.0)];
    let t = cfg.pick(0.33, 0.5);
    for sx in [-1.0, 1.0] {
        ops.push(add(Cuboid(at(sx * 1.36, 0.0, -0.12), v(1.42, l + 0.22, t), 0.14, r), 0.05));
        for sy in [-1.0, 1.0] {
            ops.push(add(Cuboid(at(sx * 2.45, sy * 1.75, -0.16), v(0.42, 0.42, t + 0.12), 0.12, r), 0.05));
        }
        ops.push(add(Ellipsoid(at(sx * 1.45, 0.0, -0.12 - t), v(0.62, 0.85, 0.24), r), 0.05));
    }
    ops.push(add(Cone(at(0.0, -l - 0.15, -0.25), at(0.0, l + 0.15, -0.25), 0.5, 0.5), 0.1));
    let q = undead::spline(&[at(0.1, -l, 0.35), at(0.2, -l - 0.55, 0.1), at(0.35, -l - 0.75, -1.0), at(0.1, -l - 0.65, -2.2)], 4);
    ops.push(add(Tube::new(&q, &vec![cfg.pick(0.31, 0.5); q.len()], false), 0.06)); // ribbon marker
    ops
}

/// The conjured star: a sphere with a pierced, rune-studded ring in the plane normal to ax and flames above.
fn star(cfg: &Cfg, f: &mut Field, c: V3, ax: V3) {
    let ax = ax.unit();
    let m = basis(ax, v(0.0, -1.0, 0.0));
    let (r0, ri, ro, th) = (1.72, cfg.pick(2.22, 2.2), 3.15, cfg.pick(0.36, 0.55));
    let ring = {
        let cfg = *cfg;
        move |p: V3| {
            let V3([x, y, z]) = m.inv(p - c);
            let r = (x * x + y * y).sqrt();
            let a = y.atan2(x) * 4.0 / (2.0 * PI);
            let spoke = (a - a.round_ties_even()).abs() * 2.0 * PI / 4.0 * r - cfg.pick(0.36, 0.55);
            let w = (r - 0.5 * (ri + ro)).abs() - 0.5 * (ro - ri);
            let flat = w.min(spoke.max(r - ro));
            let (u, vv) = (flat + 0.2, z.abs() - th + 0.2);
            (u.max(0.0).powi(2) + vv.max(0.0).powi(2)).sqrt() + u.max(vv).min(0.0) - 0.2
        }
    };
    f.add(Sphere(c, r0), 0.12);
    f.add(Func(ring, c - V3::splat(ro) - V3::splat(0.2), c + V3::splat(ro) + V3::splat(0.2)), 0.08);
    let n = cfg.choose(12, 8);
    for i in 0..n {
        // runes: raised studs and bars, alternating
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let o = m.0[0] * a.cos() + m.0[1] * a.sin();
        let t = ax.cross(o);
        for sg in [-1.0, 1.0] {
            let q = c + o * 0.5 * (ri + ro) + ax * sg * th;
            if i % 2 != 0 {
                f.add(Ellipsoid(q, v(0.27, 0.27, 0.2) * cfg.pick(1.0, 1.5), m), 0.03);
            } else {
                f.add(Cuboid(q, v(cfg.pick(0.15, 0.3), 0.36, 0.17), 0.05, M3([t, o, ax])), 0.03);
            }
        }
    }
    for j in 0..5 {
        // flames
        let a = 2.0 * PI * j as f64 / 5.0 + 0.4;
        let o = v(a.cos(), a.sin(), 0.0);
        let s = v(-o[1], o[0], 0.0);
        let h: f64 = [3.3, 2.3, 2.8, 2.1, 2.6][j];
        let q = undead::spline(
            &[
                c + o * 1.0 + UP * 0.9,
                c + o * 1.15 + UP * 1.7 + s * 0.3,
                c + o * 0.75 + UP * (1.5 + 0.5 * h) + s * 0.5,
                c + o * 0.95 + UP * (1.5 + h) + s * 0.15,
            ],
            4,
        );
        f.add(Tube::new(&q, &linspace(0.62, cfg.pick(0.27, 0.52), q.len()).collect::<Vec<_>>(), false), 0.15);
    }
}

/// Polished tiles laid on the diagonal inside a magic circle: a plain band of twelve large glyphs between two rings.
fn floor(cfg: &Cfg, h: f64, rw: f64) -> impl Prim + 'static {
    let (r0, r1) = (7.9, 10.45);
    let cfg = *cfg;
    let tiled = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let (a, b) = ((x + y) / 5.6, (x - y) / 5.6);
        let (ia, ib) = (a.floor(), b.floor());
        let e = (0.5 - (a - ia - 0.5).abs()).min(0.5 - (b - ib - 0.5).abs()) * 3.96;
        let r = (x * x + y * y).sqrt();
        let tiles = 0.3 - 0.13 * modulo(ia + ib, 2.0) - 0.24 * (1.4 - e / cfg.pick(0.2, 0.28)).clamp(0.0, 1.0);
        let top = h + if r < r0 { tiles } else { 0.3 };
        let m = y.atan2(x) * 12.0 / (2.0 * PI);
        let k = m.floor();
        let (u, vv) = ((m - k - 0.5) * 2.0 * PI / 12.0 * 9.18, r - 9.18);
        let seg = |x0: f64, y0: f64, x1: f64, y1: f64| seg2(u, vv, x0, y0, x1, y1);
        let disc = ((u * u + vv * vv).sqrt() - 0.62).abs();
        let kind = modulo(k, 4.0);
        let g = if kind == 0.0 {
            disc.min(seg(-1.3, 0.0, -0.62, 0.0))
        } else if kind == 1.0 {
            seg(-0.85, -0.7, 0.85, -0.7).min(seg(0.85, -0.7, 0.0, 0.8)).min(seg(0.0, 0.8, -0.85, -0.7))
        } else if kind == 2.0 {
            seg(-0.6, 0.8, 0.5, 0.25).min(seg(0.5, 0.25, -0.5, -0.25)).min(seg(-0.5, -0.25, 0.6, -0.8))
        } else {
            seg(0.0, -0.8, 0.0, 0.8).min(seg(0.0, 0.0, 0.8, 0.75)).min(seg(0.0, 0.0, -0.8, 0.75))
        };
        let w = cfg.pick(0.22, 0.28);
        let g = g.min((r - r0).abs()).min((r - r1).abs());
        ((p[2] - top + cfg.pick(0.3, 0.2) * (1.6 - g / w).clamp(0.0, 1.0)) * 0.8).max(r - rw)
    };
    Func(tiled, v(-rw, -rw, h - 0.7), v(rw, rw, h + 0.5))
}

/// Distance in the plane to the segment (x0, y0)-(x1, y1).
fn seg2(u: f64, vv: f64, x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let t = (((u - x0) * dx + (vv - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((u - x0 - dx * t).powi(2) + (vv - y0 - dy * t).powi(2)).sqrt()
}

/// Closed book lying flat: centre c, half sizes e, spine on its -x side.
fn tome_ops(cfg: &Cfg, c: V3, yaw: f64, e: V3) -> Vec<Op> {
    let r = rot(0.0, 0.0, yaw);
    let at = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let t = cfg.pick(0.22, 0.3);
    let mut ops = vec![add(Cuboid(at(0.05, 0.0, 0.0), v(e[0] - 0.18, e[1] - 0.2, e[2] - 0.1), 0.05, r), 0.0)];
    for sg in [-1.0, 1.0] {
        ops.push(add(Cuboid(at(0.0, 0.0, sg * (e[2] - t)), v(e[0], e[1], t), 0.1, r), 0.03));
        ops.push(add(Cuboid(at(e[0] - 0.1, sg * e[1] * 0.5, 0.0), v(0.26, 0.36, e[2] + 0.04), 0.1, r), 0.04)); // clasps
    }
    ops.push(add(Cuboid(at(-e[0], 0.0, 0.0), v(0.55, e[1], e[2]), 0.42, r), 0.05)); // rounded spine and its raised bands
    for y in [-0.6, -0.2, 0.2, 0.6] {
        ops.push(add(Cuboid(at(-e[0], y * e[1], 0.0), v(0.68, 0.17, e[2] + 0.06), 0.16, r), 0.05));
    }
    if !cfg.fdm {
        for z in [-0.16, 0.12] {
            ops.push(sub(Cone(at(-e[0] * 0.8, -e[1] + 0.2, z), at(e[0] - 0.4, -e[1] + 0.2, z), 0.07, 0.07), 0.02));
            ops.push(sub(Cone(at(-e[0] * 0.8, e[1] - 0.2, z), at(e[0] - 0.4, e[1] - 0.2, z), 0.07, 0.07), 0.02));
        }
    }
    ops
}

/// The tutor's pointed hat, dropped on the floor with its tip folded over.
fn tutor_hat(cfg: &Cfg, f: &mut Field, c: [f64; 2], g: f64) {
    let brim = {
        let cfg = *cfg;
        move |p: V3| {
            let (x, y) = (p[0] - c[0], p[1] - c[1]);
            let r = (x * x + y * y).sqrt();
            let a = y.atan2(x);
            let z0 = g + 0.2 + 0.34 * (r / 2.9).powi(2) * (1.0 + (3.0 * a + 0.6).sin());
            let (u, w) = ((p[2] - z0).abs() * 0.85 - cfg.pick(0.32, 0.5) + 0.25, r - 2.85 - 0.1 * (5.0 * a).sin() + 0.25);
            (u.max(0.0).powi(2) + w.max(0.0).powi(2)).sqrt() + u.max(w).min(0.0) - 0.25
        }
    };
    f.add(Func(brim, v(c[0] - 3.1, c[1] - 3.1, g - 0.5), v(c[0] + 3.1, c[1] + 3.1, g + 1.6)), 0.05);
    let b = v(c[0], c[1], g + 0.4);
    let q = undead::spline(
        &[b, b + v(0.15, 0.1, 1.5), b + v(0.0, 0.5, 2.9), b + v(0.75, 0.9, 3.9), b + v(1.9, 0.7, 3.7), b + v(2.5, 0.4, 2.9)],
        5,
    );
    let r = linspace(0.0, 1.0, q.len())
        .map(|t| interp(t, &[0.0, 0.2, 0.42, 0.7, 1.0], &[1.72, 1.42, 1.08, 0.72, cfg.pick(0.36, 0.5)]))
        .collect::<Vec<_>>();
    f.add(Tube::new(&q, &r, false), 0.2);
    f.add(Ring(b + v(0.03, 0.02, 0.55), v(0.1, 0.06, 1.0).unit(), 1.6, cfg.pick(0.26, 0.36)), 0.05);
    for ((a0, z), rr) in [(-1.9_f64, 1.7), (-0.6, 2.3), (-2.9, 2.6)].into_iter().zip([0.42, 0.34, 0.32]) {
        // stars sewn on
        let o = v(a0.cos(), a0.sin(), 0.2);
        if let Some(p) = f.surface_point(b + UP * z + v(0.0, 0.25 * f64::from(z > 2.0), 0.0), o, 3.0) {
            let m = basis(o, UP);
            for k in 0..5 {
                let a = 2.0 * PI * k as f64 / 5.0;
                f.add(Cone(p, p + (m.0[1] * a.cos() + m.0[0] * a.sin()) * rr * 1.5, 0.22, 0.14), 0.03);
            }
        }
    }
}

/// Half-cape from behind the neck over the left shoulder, streaming back and to the left.
fn cape(cfg: &Cfg, f: &mut Field, j: &Joints, h: f64) {
    let (s, rc) = (j.s, j.rc);
    let (nu, nv) = (160, 210);
    let pick_along = |line: Vec<V3>| linspace(0.0, line.len() as f64 - 1.0, nu).map(|i| line[i as usize]).collect::<Vec<_>>();
    let top = pick_along(undead::spline(
        &[v(-1.9, 1.75, 2.75), v(0.4, 2.1, 2.95), v(2.8, 1.75, 3.0), v(4.7, 0.95, 3.15), v(5.6, -0.35, 2.7)],
        40,
    ));
    let top: Vec<V3> = top.iter().map(|t| j.chest + rc * (*t * s)).collect();
    let hem = pick_along(undead::spline(
        &[v(-1.3, 7.6, h + 4.4), v(1.6, 9.2, h + 3.9), v(4.8, 8.8, h + 4.9), v(7.8, 6.4, h + 6.8), v(8.8, 3.4, h + 9.6)],
        40,
    ));
    let mut ss: Vec<Vec<V3>> = Vec::new();
    for (i, u) in linspace(0.0, 1.0, nu).enumerate() {
        let out = v(0.75 * u, 1.1 - 0.8 * u, 0.0);
        let mid = (top[i] + hem[i]) * 0.5 + out * 1.5 + UP * 0.6;
        let nrm = out / out.len();
        ss.push(
            linspace(0.0, 1.0, nv)
                .map(|vv| {
                    let q = top[i] * (1.0 - vv).powi(2) + mid * (2.0 * vv * (1.0 - vv)) + hem[i] * vv.powi(2);
                    let fold = vv.powf(1.1) * (0.95 * (15.0 * u + 1.8 * vv + 0.5).sin() + 0.3 * (29.0 * u - 1.5 * vv).sin());
                    q + nrm * fold
                })
                .collect(),
        );
    }
    f.add(Sheet::new(ss.concat(), cfg.pick(0.8, 1.3)), 0.2);
    let edges: [Vec<V3>; 3] = [
        ss[0].iter().copied().step_by(10).collect(),
        ss[nu - 1].iter().copied().step_by(10).collect(),
        ss.iter().step_by(6).map(|row| row[nv - 1]).collect(),
    ];
    for e in edges {
        // corded edges
        f.add(Tube::new(&e, &vec![cfg.pick(0.45, 0.6); e.len()], false), 0.08);
    }
    let second: Vec<V3> = ss.iter().step_by(8).map(|row| row[1]).collect();
    f.add(Tube::new(&second, &vec![0.6; second.len()], false), 0.35);
}

/// The surface point of the chest at (x, z), pushed out.
fn on_chest(f: &Field, j: &Joints, x: f64, z: f64, out: f64) -> Option<V3> {
    let d = (j.rc * v(x * 0.22, -1.0, 0.0)).unit();
    let a = f.surface_point(j.chest + j.rc * (v(x, 0.2, z) * j.s), d, 6.0)?;
    Some(a + d * out)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let dd = DIAM;
    let (r, h, r_top) = base_dims(dd);
    let fdm = cfg.fdm;
    let (p, ground) = pose(h);
    let j = p.solve();
    let (s, hs, rc, rp, rh) = (j.s, j.hs, j.rc, j.rp, j.rh);
    let crown = j.crown[2] - h;
    let pc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| j.pelvis + rp * (q * s);
    let (up_c, up_p) = (rc * UP, rp * UP);
    let (fwd_c, fwd_p) = (rc * v(0.0, -1.0, 0.0), rp * v(0.0, -1.0, 0.0));
    let mut f = Field::new(v(-r - 0.3, -r - 0.3, h - 0.7), v(r + 0.3, r + 0.3, h + 33.5), cfg.vox(cfg.pick(0.121, 0.123)));
    // body, boots, head
    let mut ops = pose::torso(&j, 0.0, 0.96);
    ops.extend(bandit::torso_extra_ops(&j));
    ops.extend(bandit::garment_ops(&j, 0.95));
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::leg_ops(&j, sx, 1.06));
        ops.extend(bandit::arm_ops(&j, sx, 1.14, false));
        let (b, d) = bandit::boot_ops(cfg, &j, sx, ground[sx], 0.66, true, 0.3);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 0.9, 0.0, true);
    let pp2 = |q: V3| j.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    // frock coat: full skirts to the knee, open over the raised leg
    let pz = j.pelvis[2];
    f.add(
        Skirt {
            c: v(j.pelvis[0], j.pelvis[1] + 0.1, 0.0),
            rx: 2.95 * s,
            ry: 2.35 * s,
            z_top: pz + 1.3,
            z_bot: pz - 7.2 * s,
            t: cfg.pick(0.85, 1.3),
            flare: 0.27,
            open: (0.04, 0.85),
            folds: (0.36, 11.0),
            hem_amp: 0.25,
            vent: 0.0,
            yaw: -8.0,
        },
        0.25,
    );
    det.extend(hd);
    f.apply_ops(&det);
    for (sx, dz) in [(-1.0, 0.0), (1.0, 0.2)] {
        // eyebrows, the left one raised
        let q = undead::spline(
            &[
                pp2(v(sx * 0.24, -2.2, 0.4 + 0.3 * dz)),
                pp2(v(sx * 0.6, -2.16, 0.52 + dz)),
                pp2(v(sx * 0.95, -1.98, 0.53 + dz)),
                pp2(v(sx * 1.22, -1.76, 0.4 + dz)),
            ],
            4,
        );
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|w| interp(w, &[0.0, 0.4, 1.0], &[cfg.pick(0.13, 0.28), cfg.pick(0.16, 0.32), cfg.pick(0.09, 0.26)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
    }
    f.add(Ellipsoid(pp2(v(0.0, -1.95, -1.86)), v(0.55, 0.28, 0.2) * hs, rh), 0.12); // fills the pits the kit leaves above the chin
    for sx in [-1.0, 1.0] {
        // flared boot cuffs, stripe and folds of the breeches
        let (an, kn, hp) = (j.ankle[sx], j.knee[sx], j.hip[sx]);
        let ax = (kn - an).unit();
        let tp = an + (kn - an) * 0.66;
        f.add(Cone(tp - ax * 0.75 * s, tp + ax * 0.15 * s, 1.16 * s, 1.36 * s), 0.04);
        for (o, rr) in [(-0.8, 1.14), (0.3, 1.36)] {
            f.add(Ring(tp + ax * o * s, ax.unit(), rr * s, cfg.pick(0.27, 0.42)), 0.05);
        }
        let out = v(sx, 0.1, 0.0);
        let line: Vec<V3> = linspace(0.25, 1.0, 9)
            .filter_map(|t2| f.surface_point(hp + (kn - hp) * t2, out, 2.0))
            .map(|q| q - out * 0.12)
            .collect();
        if sx < 0.0 {
            // the coat covers the left thigh
            f.add(Tube::new(&line, &vec![cfg.pick(0.27, 0.42); line.len()], false), 0.06);
        }
        pose::sleeve_folds(&mut f, kn, hp, 1.12 * s, cfg.choose(3, 1), s, an - kn);
    }
    // collar, cravat, lapels, buttons
    let nk = j.neck;
    let cb = nk - up_c * 0.95 * s + rc * v(0.0, 0.35, 0.0);
    let mut col: Vec<Vec<V3>> = Vec::new();
    for a in linspace(38.0, 322.0, 40).map(|w| w.to_radians()) {
        let o = rc * v(a.sin(), -a.cos(), 0.0);
        col.push(linspace(0.0, 1.0, 22).map(|t2| cb + o * (1.95 + 0.55 * t2) * s + up_c * (2.05 * t2) * s).collect::<Vec<_>>());
    }
    let fine: Vec<V3> = (0..22)
        .flat_map(|jj| {
            let along: [Vec<f64>; 3] = std::array::from_fn(|k| col.iter().map(|row| row[jj][k]).collect());
            let at: Vec<f64> = (0..40).map(f64::from).collect();
            linspace(0.0, 39.0, 160).map(|x| V3(std::array::from_fn(|k| interp(x, &at, &along[k])))).collect::<Vec<_>>()
        })
        .collect();
    f.add(Sheet::new(fine, cfg.pick(0.7, 1.1)), 0.12);
    let rim: Vec<V3> = col.iter().map(|row| row[row.len() - 1]).collect();
    f.add(Tube::new(&rim, &vec![cfg.pick(0.4, 0.58); rim.len()], false), 0.06);
    let q = f.surface_point(nk - up_c * 0.5 * s, fwd_c, 6.0).ok_or("no surface here")?;
    for z in [0.45, 0.0] {
        // wound cravat
        let rg = pose::surface_ring(&f, nk + up_c * (z - 0.55) * s, up_c, fwd_c, 13, 0.0, 3.2, Some((-0.75, 0.75)));
        f.add(Tube::new(&rg, &vec![cfg.pick(0.36, 0.5); rg.len()], false), 0.08);
    }
    f.add(Ellipsoid(q + fwd_c * 0.25, v(0.62, 0.52, 0.55), rc), 0.06);
    for (o, l) in [(-0.55, 2.2), (0.5, 2.6), (0.0, 1.9)] {
        // its ends, falling in folds
        let a = f.surface_point(pc(v(o * 0.5, 0.0, 2.1)), fwd_c, 6.0).ok_or("no surface here")?;
        let b = f.surface_point(pc(v(o, 0.0, 2.6 - l)), fwd_c, 6.0).ok_or("no surface here")?;
        f.add(Tube::new(&[q + fwd_c * 0.2, a + fwd_c * 0.25, b + fwd_c * 0.15], &[0.42, 0.52, cfg.pick(0.6, 0.65)], false), 0.12);
    }
    let zz = linspace(2.75, -1.9, 44).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        // lapels: a folded-back facing, widest at the chest, notched under the collar
        let out = zz
            .iter()
            .copied()
            .map(|g| interp(g, &[-1.9, 1.2, 1.55, 1.75, 2.75], &[0.62, 2.55, 2.1, 2.5, 1.75]))
            .collect::<Vec<_>>();
        let inn = zz.iter().copied().map(|g| interp(g, &[-1.9, 2.75], &[0.4, 0.95])).collect::<Vec<_>>();
        let mut ss: Vec<Vec<V3>> = Vec::new();
        for (z, a, b) in zz.iter().copied().zip(inn.iter().copied()).zip(out.iter().copied()).map(|((a, b), c)| (a, b, c)) {
            let row: Vec<Option<V3>> = linspace(a, b, 15).map(|x| on_chest(&f, &j, sx * x, z, 0.16)).collect();
            if let Some(row) = row.into_iter().collect::<Option<Vec<V3>>>() {
                ss.push(row);
            }
        }
        f.add(Sheet::new(ss.concat(), cfg.pick(0.62, 1.05)), 0.03);
        let edge: Vec<V3> = ss.iter().step_by(3).map(|row| row[row.len() - 1]).collect();
        f.add(Tube::new(&edge, &vec![cfg.pick(0.33, 0.52); edge.len()], false), 0.06);
    }
    let seam: Vec<V3> = linspace(-1.7, -3.6, 7).filter_map(|z| on_chest(&f, &j, 0.0, z, 0.0)).collect();
    if !fdm {
        for w in seam.windows(2) {
            f.sub(Cone(w[0], w[1], 0.12, 0.12), 0.05);
        }
    }
    for z in cfg.choose(vec![-0.2, -1.4, -2.55, -3.6], vec![-0.3, -1.9, -3.4]) {
        // two rows of buttons, closer at the waist
        for sx in [-1.0, 1.0] {
            if let Some(a) = on_chest(&f, &j, sx * (1.25 + 0.36 * (z + 3.6)), z, 0.08) {
                f.add(Sphere(a, cfg.pick(0.4, 0.54)), 0.03);
            }
        }
    }
    // sash belt and buckle
    let wc = pp(v(0.0, 0.0, 1.55));
    let ring = pose::surface_ring(&f, wc, up_p, fwd_p, 44, 0.1, 6.0, None);
    pose::add_strap(&mut f, &ring, wc, 1.35 * s, cfg.fdm_min(0.45, 1.0), true, 0.08, 2.5);
    let rr2 = ring.iter().copied().map(|a| a - up_p * 0.62).collect::<Vec<_>>();
    let mut all = rr2.clone();
    all.push(rr2[0]);
    f.add(Tube::new(&all, &vec![cfg.pick(0.3, 0.45); all.len()], false), 0.06);
    let fr = ring[0];
    let mb = M3([fwd_p.cross(up_p), fwd_p, up_p]);
    f.add(Ellipsoid(fr + fwd_p * 0.2, v(1.05, 0.5, 0.95), mb), 0.05);
    f.add(Ring(fr + fwd_p * 0.42, fwd_p.unit(), 0.72, cfg.pick(0.2, 0.28)), 0.04);
    // cuffs with lace, sleeve folds
    for sx in [-1.0, 1.0] {
        let (el, wr, hdhd) = (j.elbow[sx], j.wrist[sx], j.hand[sx]);
        let ax = (wr - el).unit();
        let (a, b) = (wr - ax * 2.2 * s, wr - ax * 0.35 * s);
        f.add(Cone(a, b, 1.0 * s, 1.12 * s), 0.08);
        f.add(Ring(a + ax * -0.4, ax.unit(), 1.12 * s, cfg.pick(0.3, 0.42)), 0.06);
        f.add(Ring(b + ax * 0.55, ax.unit(), 1.2 * s, cfg.pick(0.26, 0.4)), 0.06);
        let m = basis(ax, UP);
        for i in 0..cfg.choose(9, 6) {
            // lace: a scalloped frill
            let t2 = 2.0 * PI * i as f64 / cfg.choose(9, 6) as f64;
            let o = m.0[0] * t2.cos() + m.0[1] * t2.sin();
            f.add(
                Ellipsoid(
                    wr + ax * 0.55 * s + o * 0.82 * s,
                    v(0.4, 0.34, 0.62) * cfg.pick(1.0, 1.25),
                    basis((ax + o * 0.45).unit(), o),
                ),
                0.1,
            );
        }
        let side = ax.cross(UP).unit() * sx;
        for t2 in [0.35, 0.75] {
            let qq = f.surface_point(a + (b - a) * t2, side, 3.0).ok_or("no surface here")?;
            f.add(Sphere(qq, cfg.pick(0.32, 0.5)), 0.03);
        }
        f.add(Cone(wr, hdhd, 0.55 * s, 0.6 * s), 0.12);
        pose::sleeve_folds(&mut f, el, j.sh[sx], 1.0 * s, cfg.choose(3, 1), s, wr - el);
    }
    // cape, then epaulettes over it
    cape(cfg, &mut f, &j, h);
    for sx in [-1.0, 1.0] {
        let sh = j.sh[sx] + up_c * (1.15 + (if sx > 0.0 { 0.35 } else { 0.0 })) * s + rc * v(sx * 0.35, 0.0, 0.0);
        let m = rc * rot(0.0, sx * 22.0, 0.0);
        let c = sh;
        f.add(Ellipsoid(c, v(1.7, 1.5, 0.55) * s, m), 0.06);
        f.add(Cuboid(c - m.0[0] * sx * 1.5 * s + m.0[2] * 0.12, v(1.3, 0.62, 0.36) * s, 0.2, m), 0.08); // shoulder strap
        let n = cfg.choose(13, 8);
        for i in 0..n {
            let a = (-105.0 + 210.0 * i as f64 / (n as f64 - 1.0)).to_radians();
            let o = m * v(sx * a.cos() * 1.55, a.sin() * 1.38, 0.0) * s;
            let q0 = c + o;
            f.add(
                Tube::new(
                    &[q0, q0 + o.unit() * 0.22 - up_c * 0.75, q0 + o.unit() * 0.2 - up_c * 1.55],
                    &vec![cfg.pick(0.3, 0.5); 3],
                    false,
                ),
                0.05,
            );
        }
        let rim = linspace(0.0, 2.0 * PI, 25).map(|a| c + m * v(a.cos() * 1.62, a.sin() * 1.44, 0.05) * s).collect::<Vec<_>>();
        f.add(Tube::new(&rim, &vec![cfg.pick(0.3, 0.42); 25], false), 0.05);
    }
    for (o, rr) in [(v(2.75, 0.0, 2.05), 0.8)] {
        // brooch that pins the cape
        let q = f.surface_point(pc(o), fwd_c, 6.0).ok_or("no surface here")?;
        f.add(Ellipsoid(q + fwd_c * 0.1, v(rr, 0.5, rr), rc), 0.05);
        f.add(Ring(q + fwd_c * 0.4, fwd_c.unit(), rr * 0.72, cfg.pick(0.2, 0.28)), 0.04);
        f.add(Sphere(q + fwd_c * 0.5, cfg.pick(0.34, 0.5)), 0.04);
    }
    // hair, circlet
    hair(cfg, &mut f, &j);
    circlet(cfg, &mut f, &j);
    // right hand and the star; left hand and the grimoire
    let hr = j.hand[-1.0];
    let fw = (hr - j.wrist[-1.0]).unit().zip(v(1.0, 1.0, 0.3), |a, b| a * b).unit();
    let pr = (UP - fw * UP.dot(fw)).unit();
    let lo = cfg.pick(0.3, 0.54); // every finger at least as thick as the print target's minimum
    f.apply_ops(&hands::open_hand_least(cfg, hr, fw, pr, 1.08 * s, 0.55, 0.3, lo));
    let c = hr + pr * 2.0 + fw * 0.35;
    star(cfg, &mut f, c, v(0.42, -0.35, 1.0));
    let hl = j.hand[1.0];
    let fl = (hl - j.wrist[1.0]).unit().zip(v(1.0, 1.0, 0.3), |a, b| a * b).unit();
    let pl = v(-0.08, 0.42, 1.0).unit();
    f.apply_ops(&hands::open_hand_least(cfg, hl, fl, pl - fl * pl.dot(fl), 1.08 * s, 0.25, 0.25, lo));
    let head = (v(0.12, -1.0, 0.0) - pl * v(0.12, -1.0, 0.0).dot(pl)).unit();
    f.apply_ops(&grimoire_ops(cfg, hl + pl * 0.95 + fl * 0.35, M3([head.cross(pl), head, pl])));
    // floor and what lies on it
    f.add(floor(cfg, h, r_top - 0.05), 0.0);
    f.apply_ops(&tome_ops(cfg, v(-3.0, -5.1, h + 0.2 + 0.68), 12.0, v(2.55, 3.1, 0.72)));
    f.apply_ops(&tome_ops(cfg, v(-3.05, -5.0, h + STEP - 0.6), -9.0, v(2.2, 2.75, 0.68)));
    tutor_hat(cfg, &mut f, [5.7, -6.1], h + 0.2);
    let (c0, ax) = (v(-6.9, 4.0, h + 1.0), v(0.45, 1.0, 0.0).unit());
    f.add(Cone(c0 - ax * 2.1, c0 + ax * 2.1, 0.78, 0.78), 0.05);
    f.add(Ring(c0, ax.unit(), 0.8, cfg.pick(0.24, 0.4)), 0.05);
    for sg in [-1.0, 1.0] {
        f.add(Ring(c0 + ax * sg * 2.45, ax.unit(), cfg.pick(0.62, 0.5), cfg.pick(0.26, 0.45)), 0.06);
    }
    let side = UP.cross(ax);
    f.add(Ellipsoid(c0 + side * 0.95 - UP * 0.35, v(0.62, 0.62, 0.5), M3::ID), 0.06); // wax seal
    // clip and join
    f.map(|pt, dist| dist.max(h - 0.6 - pt[2]));
    f.map(|pt, dist| {
        let rr = (pt[0].powi(2) + pt[1].powi(2)).sqrt();
        dist.max(rr - (r_top - 0.05) - 0.8 * ((pt[2] - h - 1.0) / 3.0).clamp(0.0, 1.0))
    });
    f.map(|_, dist| if dist == 0.0 { 0.0001 } else { dist });
    f.fill_voids();
    let solid = common::largest(f.to_solid()?);
    figure(bevel_base(dd, cfg).union(&solid), &[("crown", crown)])
}
