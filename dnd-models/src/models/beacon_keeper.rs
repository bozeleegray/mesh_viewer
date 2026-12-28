//! Beacon Keeper (#1776), Medium NPC, 25 mm base: a mountain watchman lighting the signal fire.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common;
use crate::kits::courtly::{cyl, hand, ring};
use crate::kits::monster::loft::{Loft, cord, lock};
use crate::mesh::no_specks;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const WAIST: f64 = 11.6;
const FIRE: [f64; 2] = [-6.2, -6.0];

// ---- the cloak: radius and center by height
const CZ: [f64; 7] = [2.0, 6.0, 11.0, 14.5, 16.6, 18.2, 19.4];
const CX: [f64; 7] = [3.0, 2.9, 2.6, 2.1, 1.9, 1.7, 1.6];
const CY: [f64; 7] = [2.6, 2.6, 2.5, 1.9, 1.6, 1.3, 1.1];
const CR: [f64; 7] = [5.9, 5.4, 4.9, 4.9, 4.5, 3.2, 2.2];
const OPEN: f64 = -112.0 * PI / 180.0;

fn local(c: V3, r: M3) -> Local {
    Local { c, r, s: 1.0 }
}

/// Weathered face, eyes narrowed at the fire; the beard and cap go on afterwards.
fn head(f: &mut Field, k: &Local) {
    let e = |q: V3, radii: V3| k.ball(q, radii);
    f.add(e(v(0.0, 0.25, 0.5), v(2.0, 2.25, 2.35)), 0.5);
    f.add(e(v(0.0, -0.65, -1.3), v(1.55, 1.4, 1.4)), 0.5);
    for x in [-1.0, 1.0] {
        f.add(e(v(x * 1.15, -1.4, -0.3), v(0.65, 0.6, 0.5)), 0.25);
        f.sub(e(v(x * 0.84, -2.15, 0.4), v(0.56, 0.45, 0.33)), 0.12);
        f.add(k.sphere(v(x * 0.8, -1.75, 0.38), 0.42), 0.02);
        let brow = [v(x * 0.28, -2.2, 0.68), v(x * 0.85, -2.25, 0.95), v(x * 1.5, -1.7, 0.82)].map(|p| k.p(p));
        f.add(cord(&brow, &[0.28, 0.34, 0.24].map(|r| r * k.s)), 0.1);
        let lid = [v(x * 0.45, -2.0, 0.1), v(x * 0.85, -1.98, 0.0), v(x * 1.25, -1.65, 0.14)].map(|p| k.p(p));
        f.add(cord(&lid, &[0.12, 0.15, 0.12].map(|r| r * k.s)), 0.08);
        f.add(e(v(x * 2.02, 0.2, 0.0), v(0.32, 0.5, 0.75)), 0.12);
    }
    f.add(k.cone(v(0.0, -2.05, 0.65), v(0.0, -2.75, -0.3), 0.3, 0.46), 0.15);
    f.add(e(v(0.0, -2.3, -0.42), v(0.66, 0.45, 0.3)), 0.12);
}

fn beard(cfg: &Cfg, f: &mut Field, k: &Local, rng: &mut Rng) {
    for (row, (z, y, l, w, n)) in
        [(-2.3, -1.0, 2.7, 0.62, 7), (-1.7, -1.5, 2.4, 0.6, 7), (-1.0, -1.75, 1.8, 0.5, 6)].into_iter().enumerate()
    {
        for u in linspace(-1.0, 1.0, n) {
            let a: f64 = u * if row < 2 { 1.35 } else { 1.5 };
            let p = k.p(v(1.6 * a.sin(), 0.5 + (y - 0.5) * a.cos(), z + 0.75 * u * u));
            let d = k.r * v(0.35 * a.sin(), -0.55 * a.cos(), -1.0).unit();
            let len = l * (1.0 - 0.3 * u * u) * rng.uniform(0.85, 1.1);
            let side = k.r * v(a.cos(), a.sin(), 0.0);
            let wob = rng.uniform(0.04, 0.1);
            f.add(lock(cfg, p, d, len, w, side, v(0.25, 0.05, -1.0), 0.36, 11, wob), 0.12);
        }
    }
    for x in [-1.0, 1.0] {
        // moustache
        let p = k.p(v(x * 0.2, -2.3, -0.85));
        let d = k.r * v(x * 0.9, -0.2, -0.35).unit();
        let (side, bend) = (k.r * v(0.3 * x, 0.0, 1.0), k.r * v(x * 0.4, 0.3, -1.0));
        f.add(lock(cfg, p, d, 2.0, 0.46, side, bend, 0.4, 11, 0.05), 0.1);
    }
    f.add(k.ball(v(0.0, -2.05, -1.42), v(0.5, 0.35, 0.2)), 0.06);
    let r = cfg.pick(0.33, 0.5);
    for (x, l) in [(-1.0_f64, 1.0), (-0.35, 1.5), (0.35, 1.25), (0.95, 0.9)] {
        // ice in the beard
        let p = k.p(v(x, -2.05 + 0.25 * x.abs(), -3.4 + 0.4 * x.abs()));
        f.add(Cone(p, p + v(0.0, 0.0, -l), r + 0.12, r), 0.12);
    }
}

/// Leather crown with four seams and a thick fur band. Returns the height of the crown.
fn cap(cfg: &Cfg, f: &mut Field, k: &Local) -> f64 {
    let m = Local { c: k.p(v(0.0, 0.35, 1.25)), r: k.r * rot(-9.0, 0.0, 0.0), s: k.s };
    f.add(m.ball(v(0.0, 0.0, 0.1), v(2.3, 2.5, 2.15)), 0.05);
    for i in 0..4 {
        let a = PI * (i as f64 + 0.5) / 2.0;
        let seam: Vec<V3> = linspace(0.15, 1.3, 6)
            .map(|b| m.p(v(2.3 * b.sin() * a.cos(), 2.5 * b.sin() * a.sin(), 0.1 + 2.15 * b.cos())))
            .collect();
        f.sub(cord(&seam, &[0.12; 6]), 0.1);
    }
    f.add(m.sphere(v(0.0, 0.0, 2.2), 0.42), 0.1);
    f.add(ring(&m, 0.15, 2.2, 0.62, 0.0, 0.0, 1.08), 0.05);
    for (j, z) in [0.5, 0.05].into_iter().enumerate() {
        for i in 0..16 {
            let a = 2.0 * PI * (i as f64 + 0.5 * j as f64) / 16.0;
            let d = v(a.cos(), 1.08 * a.sin(), 0.0);
            let p = m.p(d * 2.55 + v(0.0, 0.0, z + 0.25));
            let d0 = m.r * (d * 0.6 + v(0.0, 0.0, -0.5)).unit();
            let side = m.r * v(-d[1], d[0], 0.0);
            let bend = m.r * v(-0.4 * d[1], 0.4 * d[0], -1.0).unit();
            f.add(lock(cfg, p, d0, 1.15, 0.44, side, bend, 0.34, 11, 0.05), 0.1);
        }
    }
    m.p(v(0.0, 0.0, 2.25))[2]
}

fn cloak_r(a: f64, z: f64) -> f64 {
    let fold = (8.0 * a + 1.3 * (2.0 * a).sin()).cos() * ((15.0 - z) / 9.0).clamp(0.0, 1.0);
    interp(z, &CZ, &CR) * (1.0 + 0.06 * (2.0 * a).cos()) + 0.4 * fold
}

/// Half angle of the front opening.
fn half(z: f64) -> f64 {
    interp(z, &[2.0, 12.0, 17.0, 18.4, 19.4], &[1.12, 1.02, 0.95, 0.35, 0.2])
}

fn cloak(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let th = cfg.pick(1.25, 1.7);
    let shell = move |p: V3| {
        let (x, y) = (p[0] - interp(p[2], &CZ, &CX), p[1] - interp(p[2], &CZ, &CY));
        let (q, a) = (x.hypot(y), y.atan2(x));
        let r = cloak_r(a, p[2]);
        let d = ((q - r) * 0.8).max(((r - th - q) * 0.8).min((16.8 - p[2]) * 0.8));
        let da = (modulo(a - OPEN + PI, 2.0 * PI) - PI).abs();
        let d = smax(d, (half(p[2]) - da) * q.max(0.5) * 0.9, 0.35);
        smax(smax(d, 2.3 + 0.3 * (5.0 * a).cos() - p[2], 0.3), p[2] - 19.3, 0.3)
    };
    f.add(Func(shell, v(-5.0, -6.0, 1.6), v(10.5, 10.0, 19.6)), 0.15);
    let mut rows: Vec<f64> = linspace(4.2, 15.8, 8).collect();
    rows.extend([17.1, 18.3]);
    for (i, &z) in rows.iter().enumerate() {
        // pelt, laid from the hem upwards
        let r0 = interp(z, &CZ, &CR);
        let w = if z < 17.0 { 0.82 } else { 0.7 };
        let n = (2.0 * (PI - half(z)) * r0 / (1.62 * w)) as usize;
        for j in 0..n + 1 {
            let a =
                OPEN + half(z) + 0.1 + (2.0 * PI - 2.0 * half(z) - 0.2) * (j as f64 + 0.5 * (i % 2) as f64) / (n as f64 + 0.5);
            let r = cloak_r(a, z);
            let d = v(a.cos(), a.sin(), 0.0);
            let p = v(interp(z, &CZ, &CX), interp(z, &CZ, &CY), z) + d * (r - 0.15);
            let out = if z < 16.5 { 0.38 } else { 0.75 };
            let j0 = v(rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12));
            let d0 = (d * out + v(0.0, 0.0, -1.0) + j0).unit();
            let len = rng.uniform(2.5, 3.1);
            let j1 = v(rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12));
            let bend = (v(0.0, 0.0, -1.0) + d * 0.02 + j1).unit();
            let wob = rng.uniform(0.04, 0.1) * rng.choice(&[-1.0, 1.0]);
            f.add(lock(cfg, p, d0, len, w, v(-d[1], d[0], 0.0), bend, 0.38, 11, wob), 0.14);
        }
    }
}

/// One tongue of fire: a flat, twisting S-curve drawn out to a point.
fn tongue(f: &mut Field, p: V3, h: f64, r: f64, lean: (f64, f64), ph: f64, tip: f64) -> Vec<[f64; 6]> {
    let mut rows: Vec<[f64; 6]> = Vec::new();
    for t in linspace(0.0, 1.0, 9) {
        let w = 0.55 * r * (4.4 * t + ph).sin() * t.powf(0.8);
        let q = p + v(lean.0 * t * t + w * ph.cos(), lean.1 * t * t + w * ph.sin(), h * t);
        let b = 1.35 * r * (if t < 0.25 { 0.8 + 0.8 * t } else { ((t - 0.25) / 0.75 * PI / 2.0).cos().powf(0.9) });
        rows.push([q[0], q[1], q[2], tip.max(0.7 * b), tip.max(1.15 * b), tip.max(1.15 * b)]);
    }
    f.add(Loft::new(&rows, Some(v(ph.cos(), ph.sin(), 0.0)), 20).cap(1.0), 0.3);
    rows
}

/// A tongue of fire with a smaller tongue licking off its side.
fn flame(f: &mut Field, p: V3, h: f64, r: f64, lean: (f64, f64), ph: f64, tip: f64) {
    let m = tongue(f, p, h, r, lean, ph, tip);
    if h > 3.3 {
        let q = v(m[3][0], m[3][1], m[3][2]);
        tongue(
            f,
            q - v(ph.cos(), ph.sin(), 0.0) * 0.7 * r - v(0.0, 0.0, 0.8),
            h * 0.42,
            r * 0.6,
            (lean.0 * 0.4 - 0.9 * ph.cos(), lean.1 * 0.4 - 0.9 * ph.sin()),
            ph + 2.6,
            tip,
        );
    }
}

/// Iron fire basket on a tripod: bars, hoops, logs, and flames climbing on the torch side.
fn basket(cfg: &Cfg, f: &mut Field) {
    let k = local(v(FIRE[0], FIRE[1], 0.0), M3::ID);
    let r = cfg.pick(0.42, 0.54);
    f.add(cyl(&k, 0.2, 6.2, 0.75, 0.75, 0.12), 0.1);
    f.add(cyl(&k, 2.6, 3.4, 1.1, 1.1, 0.12), 0.08);
    for i in 0..3 {
        let a = (40.0 + 120.0 * i as f64).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let leg = [k.p(d * 0.5 + v(0.0, 0.0, 3.0)), k.p(d * 1.6 + v(0.0, 0.0, 2.2)), k.p(d * 2.5 + v(0.0, 0.0, 0.5))];
        f.add(cord(&leg, &[0.55, 0.52, 0.6]), 0.1);
    }
    f.add(cyl(&k, 5.8, 6.7, 1.3, 1.9, 0.12), 0.1);
    f.add(ring(&k, 8.6, 2.55, r, 0.0, 0.0, 1.0), 0.05);
    f.add(ring(&k, 10.6, 2.95, cfg.pick(0.5, 0.58), 0.0, 0.0, 1.0), 0.05);
    for i in 0..9 {
        let a = 2.0 * PI * i as f64 / 9.0 + 0.2;
        let d = v(a.cos(), a.sin(), 0.0);
        let bar = [(1.75, 6.3), (2.5, 8.4), (2.95, 10.6), (3.15, 11.5)].map(|(q, z)| k.p(d * q + v(0.0, 0.0, z)));
        f.add(cord(&bar, &[r, r, r, r * 1.1]), 0.08);
    }
    f.add(cyl(&k, 6.3, 9.4, 1.5, 2.1, 0.12), 0.1); // embers
    for (a, t, z) in [(10.0, 24.0, 9.0), (75.0, -20.0, 9.4), (130.0, 28.0, 9.9), (45.0, -26.0, 10.3)] {
        let rr = rot(0.0, 0.0, a) * rot(0.0, 90.0 + t, 0.0);
        log(f, k.p(v(0.0, 0.0, z)), rr, 2.5, 0.78);
    }
    for (x, y, h, q, ph) in [
        (0.3, 0.4, 6.8, 1.15, 0.4),
        (-1.1, 0.4, 5.2, 0.95, 2.0),
        (1.2, -0.5, 4.8, 0.9, 3.3),
        (-0.2, -1.2, 5.4, 1.0, 5.0),
        (0.6, 1.5, 4.3, 0.85, 1.2),
        (-1.5, -0.9, 3.6, 0.75, 4.1),
        (1.8, 0.8, 3.2, 0.7, 0.0),
    ] {
        flame(f, k.p(v(x, y, 10.0)), h, q, (-0.7 + 0.25 * x, -0.3 + 0.2 * y), ph, cfg.pick(0.3, 0.48));
    }
}

/// Split log along the local z axis: round bark side, flat split face, rings on the ends.
fn log(f: &mut Field, c: V3, rm: M3, half: f64, r: f64) {
    let at = move |p: V3| {
        let q = rm.inv(p - c);
        let (a, rr) = (q[1].atan2(q[0]), q[0].hypot(q[1]));
        let d = rr - r - 0.05 * (9.0 * a + 0.8 * q[2]).cos();
        let d = smax(d, -0.35 * r - q[0], 0.12);
        let cap = q[2].abs() - half + 0.05 * (rr * 14.0).cos();
        smax(d, cap, 0.12) * 0.9
    };
    let m = V3::splat(half + r + 0.2);
    f.add(Func(at, c - m, c + m), 0.05);
}

/// Curved wall of squared blocks behind him, three merlons, snow on every ledge.
fn parapet(f: &mut Field, rng: &mut Rng) {
    let (r, w) = (10.45, 1.2);
    for (c, (z, h, step, off)) in [(1.1, 1.15, 26.0_f64, 0.0), (3.2, 1.05, 26.0, 13.0)].into_iter().enumerate() {
        for a in common::arange(18.0 + off, 172.0 - off + 1.0, step) {
            if c != 0 && !(25.0 < a && a < 165.0) {
                continue;
            }
            let q = a.to_radians();
            let e = v(w + rng.uniform(-0.1, 0.1), r * step.to_radians() / 2.0 - 0.1, h);
            let (tx, ty) = (rng.uniform(-2.0, 2.0), rng.uniform(-2.0, 2.0));
            let turn = rot(0.0, 0.0, a) * rot(tx, ty, 0.0);
            f.add(Cuboid(v(r * q.cos(), r * q.sin(), z), e, 0.28, turn), 0.03);
        }
    }
    for a in linspace(8.0, 178.0, 60) {
        // mortar core
        let q = a.to_radians();
        let e = v(w - 0.35, 0.5, if 22.0 < a && a < 166.0 { 2.3 } else { 0.6 });
        f.add(Cuboid(v(r * q.cos(), r * q.sin(), 1.6), e, 0.1, rot(0.0, 0.0, a)), 0.02);
    }
    for a in [34.0_f64, 93.0, 152.0] {
        let q = a.to_radians();
        let c = v(r * q.cos(), r * q.sin(), 5.4);
        let m = local(c, rot(0.0, 0.0, a));
        f.add(m.cuboid(v(0.0, 0.0, 0.0), v(w, 2.0, 1.4), 0.28, M3::ID), 0.03);
        f.add(m.ball(v(0.0, 0.0, 1.45), v(1.25, 2.05, 0.75)), 0.3);
        f.add(m.ball(v(-0.8, 0.7, 1.1), v(0.75, 0.9, 0.75)), 0.3);
    }
    for a in common::arange(30.0, 162.0, 5.5) {
        // snow in the embrasures and at the foot of the wall
        if [34.0_f64, 93.0, 152.0].into_iter().map(|b| (a - b).abs()).fold(f64::INFINITY, f64::min) > 10.0 {
            let q = a.to_radians();
            f.add(Ellipsoid(v(r * q.cos(), r * q.sin(), 4.2), v(1.25, 1.25, 0.55 + 0.2 * rng.unit()), M3::ID), 0.4);
        }
    }
    for a in common::arange(12.0, 176.0, 9.0) {
        let q = a.to_radians();
        let s = rng.uniform(1.1, 1.8);
        f.add(Ellipsoid(v(9.0 * q.cos(), 9.0 * q.sin(), 0.3), v(s, s, 0.7 * s), M3::ID), 0.6);
    }
}

/// Flagstones with wind-packed snow lying over part of them.
fn floor(f: &mut Field, r_top: f64, seed: u64) {
    let (n1, n2, n3) = (Noise2::new(0.9, seed), Noise2::new(3.4, seed + 1), Noise2::new(1.3, seed + 2));
    let mut rng = Rng::new(seed);
    let off = rng.uniforms(-0.12, 0.12, 64);
    let flags = move |p: V3| {
        let (px, py) = (p[0], p[1]);
        let (x, y) = (0.94 * px + 0.34 * py, -0.34 * px + 0.94 * py);
        let row = (y / 4.2).floor();
        let b = x / 5.4 + 0.5 * modulo(row, 2.0) + 0.13 * row;
        let (fx, fy) = (b - b.floor(), y / 4.2 - row);
        let e = ((((fx.min(1.0 - fx) * 5.4).min(fy.min(1.0 - fy) * 4.2)) - 0.16) / 0.4).clamp(0.0, 1.0);
        let e = e * e * (3.0 - 2.0 * e);
        let idx = modulo(row * 11.0 + b.floor(), 64.0) as usize;
        let h = 0.12 + (0.42 + off[idx] + 0.05 * n1.at(px, py)) * e;
        let hot = (-(((px - FIRE[0]).powi(2) + (py - FIRE[1]).powi(2)) / 22.0)).exp(); // melted clear round the basket
        let snow = 0.42 + 0.75 * n2.at(px, py) + 0.1 * n3.at(px, py) - 1.3 * hot;
        let h = -smin(-h, -snow, 0.15);
        let fade = ((r_top - 0.2 - px.hypot(py)) / 0.8).clamp(0.0, 1.0);
        (p[2] - (h * fade - 0.12)) * 0.8
    };
    f.add(Func(flags, v(-r_top, -r_top, -0.6), v(r_top, r_top, 1.8)), 0.0);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1776;
    let mut rng = Rng::new(seed);
    let (r_b, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_b, -r_b, -0.6), v(r_b, r_b, 29.5), cfg.vox(0.092));
    // ---- legs, boots with fur tops
    for (hp, kn, an, yaw) in [
        (v(1.4, 1.8, 10.6), v(-0.7, -2.2, 6.9), v(-0.9, -1.7, 1.9), -26.0),
        (v(4.0, 2.6, 10.4), v(4.9, 2.6, 6.0), v(5.4, 4.6, 1.9), 22.0),
    ] {
        f.add(Cone(hp, kn, 2.0, 1.6), 0.3);
        let ax = (an - kn).unit();
        f.add(Cone(kn, an, 1.6, 1.25), 0.3);
        f.add(Cone(kn + ax * 1.4, an, 1.7, 1.3), 0.1);
        let u = ax.cross(v(0.0, 1.0, 0.0)).unit();
        let bb = M3([u, ax.cross(u), ax]);
        for i in 0..11 {
            // fur turned over the boot tops
            let a = 2.0 * PI * i as f64 / 11.0;
            let d = bb * v(a.cos(), a.sin(), 0.0);
            let p = kn + ax * 1.1 + d * 1.5;
            f.add(lock(cfg, p, (d * 0.6 + ax).unit(), 1.6, 0.52, ax.cross(d), ax, 0.36, 11, 0.05), 0.1);
        }
        f.add(ring(&local(kn + ax * 3.1, bb), 0.0, 1.35, 0.26, 0.0, 0.0, 1.0), 0.1);
        let s = local(v(an[0], an[1], 0.45), rot(0.0, 0.0, yaw));
        f.add(s.ball(v(0.0, -1.4, 0.85), v(1.25, 2.2, 1.0)), 0.4);
        f.add(s.ball(v(0.0, 0.35, 0.8), v(1.15, 1.2, 1.1)), 0.4);
        f.add(s.cuboid(v(0.0, -1.0, 0.1), v(1.25, 2.6, 0.32), 0.3, M3::ID), 0.05);
        f.add(s.cuboid(v(0.0, 0.7, 0.2), v(1.15, 0.85, 0.5), 0.2, M3::ID), 0.05);
    }
    // ---- tunic
    let skirt = [[2.7, 1.8, 7.4, 4.0, 3.5, 3.0], [2.7, 2.0, 9.6, 3.7, 3.1, 2.8], [2.6, 2.1, WAIST, 3.3, 2.7, 2.6]];
    f.add(Loft::new(&skirt, Some(v(0.0, -1.0, 0.0)), 14).cap(0.12), 0.2);
    let chest = [
        [2.6, 2.1, WAIST - 0.6, 3.3, 2.7, 2.6],
        [2.3, 1.8, 13.5, 3.5, 2.8, 2.7],
        [1.9, 1.4, 15.6, 3.8, 3.0, 2.8],
        [1.6, 1.0, 17.2, 3.4, 2.5, 2.5],
        [1.4, 0.6, 18.8, 1.8, 1.6, 1.7],
    ];
    f.add(Loft::new(&chest, Some(v(0.0, -1.0, 0.0)), 22), 0.2);
    let noise = Noise3::new(1.5, seed);
    let (pleat, grain) = (cfg.pick(0.24, 0.18), cfg.pick(0.15, 0.1));
    f.map(|p, d| {
        if d.abs() < 0.9 && p[2] > 7.0 {
            let a = (p[1] - 1.9).atan2(p[0] - 2.7);
            d - (pleat * (11.0 * a).cos() * ((WAIST - p[2]) / 3.0).clamp(0.0, 1.0)
                + grain * noise.at(v(p[0] * 0.5, p[1] * 0.6, p[2])) * f64::from(p[2] > WAIST))
        } else {
            d
        }
    });
    let c = v(2.6, 2.1, WAIST);
    let belt =
        move |p: V3| ((((p[0] - c[0]) / 3.62).hypot((p[1] - c[1]) / 3.02) - 1.0) * 3.0).max((p[2] - WAIST).abs() - 0.62) * 0.9;
    f.add(Func(belt, c - v(4.0, 3.4, 0.8), c + v(4.0, 3.4, 0.8)), 0.05);
    let sf = |f: &Field, x: f64, z: f64| f.surface_point(v(x, 1.5, z), v(-0.15, -1.0, 0.0), 7.0);
    let q = sf(&f, 1.9, WAIST).ok_or("no surface for the buckle")?;
    f.add(Cuboid(q, v(0.95, 0.3, 0.85), 0.1, M3::ID), 0.03);
    f.sub(Cuboid(q + v(0.0, -0.35, 0.0), v(0.55, 0.25, 0.45), 0.05, M3::ID), 0.03);
    let pts: Option<Vec<V3>> = [(0.75, 17.0), (0.42, 15.8), (0.05, 14.6), (-0.4, 13.4), (-0.95, 12.3)]
        .into_iter()
        .map(|(x, z)| f.surface_point(v(2.0, 1.5, z), v(x, -1.0, 0.0), 7.0))
        .collect();
    if let Some(pts) = pts {
        // strap from the left shoulder
        let w = cfg.pick(0.36, 0.5);
        let rows: Vec<[f64; 6]> = pts.iter().map(|p| [p[0], p[1], p[2], 0.75, w, w]).collect();
        f.add(Loft::new(&rows, Some(v(0.0, -1.0, 0.0)), 16), 0.05);
        for &p in &pts[1..4] {
            f.add(Sphere(p + v(0.0, -w, 0.0), 0.3), 0.04);
        }
    }
    cloak(cfg, &mut f, &mut rng);
    // ---- signal horn on the left of the belt
    let hn = [v(5.4, -2.5, 12.0), v(5.0, -2.8, 10.6), v(4.1, -2.5, 9.4), v(2.9, -2.4, 8.7), v(1.8, -2.2, 8.7)];
    f.add(cord(&hn, &[1.25, 1.05, 0.82, 0.62, cfg.pick(0.45, 0.52)]), 0.05);
    let ax = (hn[0] - hn[1]).unit();
    let side = ax.cross(v(0.0, 1.0, 0.0)).unit();
    let m = local(hn[0] + ax * 0.6, M3([side, ax.cross(side), ax]));
    f.add(cyl(&m, -0.9, 0.7, 1.25, 1.55, 0.12), 0.05);
    f.sub(cyl(&m, 0.1, 1.2, 0.6, 1.1, 0.12), 0.05);
    f.add(ring(&m, -0.7, 1.2, 0.3, 0.0, 0.0, 1.0), 0.04);
    f.add(Sphere(hn[3], 0.85), 0.05);
    f.add(cord(&[hn[3], v(3.0, -1.7, 10.2), v(3.2, -1.1, WAIST)], &[cfg.pick(0.36, 0.52); 3]), 0.1);
    // ---- arms
    let k = Local { c: v(1.0, -0.35, 21.9), r: rot(0.0, 0.0, -26.0) * rot(3.0, 5.0, 0.0), s: 1.05 };
    let hl = k.p(v(0.8, -3.3, 3.1));
    let tor = (v(FIRE[0] + 0.3, FIRE[1] + 0.4, 12.0) - v(-3.3, -3.4, 15.2)).unit();
    let grip = v(-3.3, -3.4, 15.2);
    let fw = v(0.2, -1.0, 0.2);
    let fw = (fw - tor * fw.dot(tor)).unit();
    let pn = tor.cross(fw);
    let pn = if pn[0] > 0.0 { pn } else { -pn };
    let hr = grip - fw * 0.55 - pn * 1.05;
    let arm = [
        (v(-1.4, 0.7, 16.7), v(-4.1, 0.9, 13.3), hr - fw * 1.3 - v(0.0, 0.0, 0.1)),
        (v(4.2, 0.6, 17.0), v(6.3, -1.7, 20.9), hl + v(1.7, 0.35, -0.8)),
    ];
    for (sh, el, wr) in arm {
        let ax = (wr - el).unit();
        f.add(Sphere(sh, 2.0), 0.6);
        f.add(Cone(sh, el, 1.9, 1.5), 0.4);
        f.add(Cone(el, wr - ax * 0.5, 1.5, 1.25), 0.25);
        let (side, inn) = (ax.cross((sh - el).unit()).unit(), ((sh - el).unit() + ax).unit());
        for j in [-1.0, 0.0, 1.0] {
            // creases in the elbow
            let m = el - inn * 0.2 + (ax - (sh - el).unit()) * 0.7 * j;
            let p: Option<Vec<V3>> =
                [-0.8, -0.4, 0.0, 0.4, 0.8].into_iter().map(|e| f.surface_point(m, (inn + side * e).unit(), 3.0)).collect();
            if let Some(p) = p {
                f.sub(cord(&p, &[0.08, 0.2, 0.27, 0.2, 0.08]), 0.2);
            }
        }
        let u = ax.cross(v(0.2, 0.3, 1.0)).unit();
        let bb = M3([u, ax.cross(u), ax]);
        let (cc, n3) = (local(wr - ax * 0.95, bb), Noise3::new(0.55, seed + 3)); // fur cuffs
        let g = ring(&cc, 0.0, 1.12, 0.72, 0.0, 0.0, 1.0);
        let (lo, hi) = g.bbox();
        f.add(Func(move |p: V3| g.at(p) + 0.26 * n3.at(p), lo, hi), 0.08);
    }
    // ---- torch
    let (b, t) = (grip - tor * 2.3, grip + tor * 4.4);
    f.add(Cone(b, t, 0.52, 0.6), 0.05);
    f.add(Sphere(b, 0.7), 0.08);
    let u = tor.cross(v(0.0, 0.0, 1.0)).unit();
    let m = local(t, M3([u, tor.cross(u), tor]));
    f.add(cyl(&m, -2.0, 0.6, 0.85, 1.15, 0.12), 0.08);
    for z in [-1.8, -1.0, -0.2] {
        f.add(ring(&m, z, 0.85 + 0.12 * (z + 2.0), 0.26, 0.0, 0.0, 1.0), 0.05);
    }
    for i in 0..3 {
        let a = 2.1 * i as f64;
        let p = t + v(0.6 * a.cos(), 0.6 * a.sin(), 0.1);
        flame(&mut f, p, 3.4 - 0.5 * i as f64, 0.8, (-0.9, -0.2), 1.7 * i as f64, cfg.pick(0.3, 0.48));
    }
    // ---- head
    f.add(Cone(v(1.4, 0.6, 18.0), v(1.1, 0.0, 20.8), 1.6, 1.45), 0.3);
    head(&mut f, &k);
    for a in linspace(-0.35, PI + 0.35, 11) {
        // hair at the neck
        let d = k.r * v(a.cos(), a.sin(), 0.0);
        let p = k.p(v(1.8 * a.cos(), 0.35 + 1.95 * a.sin(), 0.5));
        let d0 = (d * 0.25 + v(0.0, 0.0, -1.0)).unit();
        let bend = (d * 0.4 + v(0.0, 0.0, -1.0)).unit();
        f.add(lock(cfg, p, d0, 3.0, 0.62, v(0.0, 0.0, 1.0).cross(d), bend, 0.4, 11, 0.08), 0.12);
    }
    beard(cfg, &mut f, &k, &mut rng);
    let top = cap(cfg, &mut f, &k);
    let thumb = if pn.cross(fw).dot(tor) > 0.0 { 1.0 } else { -1.0 };
    hand(&mut f, arm[0].2, hr, fw, pn, 0.68, [25.0, 75.0, 75.0], 0.02, thumb, [45.0, 40.0]);
    let (fwd, palm) = (v(-1.0, -0.25, 0.3).unit(), v(-0.25, -0.8, -0.35));
    hand(&mut f, arm[1].2, hl, fwd, palm, 0.68, [4.0, 12.0, 14.0], 0.1, -1.0, [15.0, 15.0]);
    // ---- base
    let mut g = f.like();
    floor(&mut g, r_top, seed);
    parapet(&mut g, &mut rng);
    basket(cfg, &mut g);
    for (x, y, z, a, r) in
        [(6.6, -5.6, 1.1, 32.0, 1.05), (8.1, -3.5, 1.1, 38.0, 1.0), (7.3, -4.5, 2.5, 26.0, 1.0), (4.6, -7.6, 0.95, 60.0, 0.9)]
    {
        let turn = rot(0.0, 0.0, a) * rot(0.0, 90.0, 0.0) * rot(0.0, 0.0, 40.0 * x);
        log(&mut g, v(x, y, z), turn, 2.4, r);
    }
    let j = local(v(0.3, -8.3, 0.35), rot(0.0, 0.0, 20.0)); // oil jar
    g.add(j.ball(v(0.0, 0.0, 1.6), v(1.65, 1.65, 1.7)), 0.05);
    g.add(cyl(&j, 0.0, 0.6, 1.05, 1.05, 0.12), 0.15);
    g.add(cyl(&j, 2.8, 4.0, 0.75, 0.75, 0.12), 0.15);
    g.add(ring(&j, 3.9, 0.72, 0.32, 0.0, 0.0, 1.0), 0.05);
    g.add(cyl(&j, 3.8, 4.7, 0.55, 0.55, 0.12), 0.05);
    for x in [-1.0, 1.0] {
        let handle = [v(x * 0.7, 0.0, 3.5), v(x * 1.6, 0.0, 3.4), v(x * 1.55, 0.0, 2.2)].map(|p| j.p(p));
        g.add(cord(&handle, &[cfg.pick(0.34, 0.5); 3]), 0.1);
    }
    f.merge(&g);
    // ---- keep to the base
    let grow = cfg.pick(0.02, 0.08);
    f.map(|_, d| d - grow);
    f.map(|p, d| d.max(-0.55 - p[2]));
    f.map(|p, d| {
        let rad = (p[0].powi(2) + p[1].powi(2)).sqrt();
        d.max(if p[2] < 0.4 { rad - (r_top - 0.15) } else { rad - (r_b - 0.15) })
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(0.0, 0.0, h));
    let m = if cfg.draft { common::largest(m) } else { common::one_piece(m, 0.1)? };
    figure(no_specks(&m.simplify(cfg.vox(0.004)), 60)?, &[("top", top)])
}
