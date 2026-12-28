//! Twig Blight, Small, 25 mm base: a hateful little tree-man tearing its roots out of the forest floor, one twig claw
//! raised to strike and the other reaching out.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::foliage::{Bark, bowed_leaf};
use crate::kits::limbs::limb;
use crate::kits::parts::HardUnion;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::sync::Arc;

/// Crooked twig from a along d, kinked at its nodes and drawn to a point; fork: how often it branches.
fn twig(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, d: V3, ln: f64, r: f64, rng: &mut Rng, fork: usize, k: f64) {
    let rt = cfg.pick(0.29, 0.54);
    let r = r.max(rt);
    let d = d.unit();
    let (mut pts, mut p, mut e) = (vec![a], a, d);
    let n = 3;
    for _ in 0..n {
        e = (e + rng.normal3(0.0, 0.175)).unit();
        p = p + e * ln / n as f64;
        pts.push(p);
    }
    ops.push(add(limb(&pts, &[r, r * 0.86, (r * 0.68).max(rt), rt], 4), k));
    ops.push(add(Sphere(pts[1], r * 1.06), 0.08));
    for at in &pts[1..][..fork] {
        let side = d.cross(rng.normal3(0.0, 1.0)).unit();
        twig(cfg, ops, *at, (d + side * 0.95).unit(), ln * 0.52, r * 0.74, rng, 0, 0.08);
    }
}

/// Parts joined with sharp seams.
fn hard<P: Prim + 'static>(parts: impl IntoIterator<Item = P>) -> HardUnion {
    HardUnion(parts.into_iter().map(|p| Box::new(p) as Box<dyn Prim>).collect())
}

/// Hand of four long jointed twig fingers and a thumb, spread from a knotted wrist.
fn claw(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm: V3, rng: &mut Rng, curl: f64) {
    let fwd = fwd.unit();
    let palm = (palm - fwd * palm.dot(fwd)).unit();
    let side = palm.cross(fwd);
    ops.push(add(Ellipsoid(wrist + fwd * 0.35, v(0.8, 0.8, 0.8), M3::ID), 0.15));
    let rt = cfg.pick(0.28, 0.54);
    for [a, ln] in [[-0.62_f64, 3.6_f64], [-0.2, 4.4], [0.22, 4.4], [0.64, 3.6], [1.45, 2.6]] {
        let d = (fwd * a.cos() + side * a.sin() - palm * (if a < 1.0 { 0.12 } else { -0.35 })).unit();
        let p0 = wrist + fwd * 0.4 + side * a * 0.55;
        let p1 = p0 + d * ln * 0.42 - palm * 0.12;
        let d2 = (d + palm * curl * 0.75 + rng.normal3(0.0, 0.08)).unit();
        let p2 = p1 + d2 * ln * 0.34;
        let d3 = (d2 + palm * curl).unit();
        let p3 = p2 + d3 * ln * 0.34;
        let r = cfg.pick(0.42, 0.56);
        let bones = [
            limb(&[p0, p1], &[r * 1.05, r * 0.9], 2),
            limb(&[p1, p2], &[r * 0.92, r * 0.74], 2),
            limb(&[p2, (p2 + p3) / 2.0 + d2 * 0.08, p3], &[r * 0.76, r * 0.62, rt], 3),
        ];
        ops.push(add(hard(bones), 0.1));
        ops.push(add(Sphere(p1, r * 1.16), 0.06));
        ops.push(add(Sphere(p2, r * 0.95), 0.06));
    }
}

/// Foot: the leg flares into five roots that arch, fork and dive into the soil.
fn roots(cfg: &Cfg, ops: &mut Vec<Op>, ankle: V3, out: V3, rng: &mut Rng, hh: f64, seed: u64) {
    for (i, a) in [-72.0_f64, -34.0, 4.0, 44.0, 96.0, 178.0].into_iter().enumerate() {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let d = v(out[0] * c - out[1] * s, out[0] * s + out[1] * c, 0.0);
        let ln = (if a.abs() < 80.0 { 4.3 } else { 3.2 }) * rng.uniform(0.85, 1.1);
        let w = v(-d[1], d[0], 0.0) * rng.uniform(-0.5, 0.5);
        let end = ankle + d * ln + w;
        let k = (10.7 / end[0].hypot(end[1])).min(1.0);
        let end = v(end[0] * k, end[1] * k, hh - 0.05);
        let mut mid = ankle + d * ln * 0.52 + w * 0.2;
        mid[2] = hh + 1.35;
        ops.push(add(
            Bark::new(
                cfg,
                &[ankle + v(0.0, 0.0, 0.15), ankle + d + v(0.0, 0.0, 0.25), mid, end],
                &[0.85, 0.72, 0.55, 0.36],
                seed + i as u64,
                4,
                0.12,
            ),
            0.18,
        ));
        let mut e2 = mid + (d + v(-d[1], d[0], 0.0) * (if i % 2 == 1 { 0.9 } else { -0.9 })).unit() * ln * 0.45;
        e2[2] = hh - 0.05;
        ops.push(add(limb(&[mid, (mid + e2) / 2.0 + v(0.0, 0.0, 0.12), e2], &[0.42, 0.38, cfg.pick(0.33, 0.54)], 4), 0.1));
    }
}

fn head(cfg: &Cfg, f: &mut Field, c: V3, rng: &mut Rng, seed: u64) {
    let mm = rot(-9.0, -5.0, -5.0);
    let ll = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    let ee = |x: f64, y: f64, z: f64, r: V3| Ellipsoid(ll(x, y, z), r, mm);
    let mut ops = Vec::new();
    ops.push(add(
        Bark::new(
            cfg,
            &[ll(0.0, 0.7, -2.1), ll(0.0, 0.35, -0.9), ll(0.0, 0.1, 0.4), ll(0.0, 0.35, 1.7), ll(0.1, 0.6, 2.4)],
            &[1.05, 1.6, 1.85, 1.45, 0.8],
            seed + 40,
            9,
            0.24,
        )
        .twisted(0.05),
        0.3,
    ));
    ops.push(add(ee(0.0, -0.85, -2.05, v(1.05, 1.0, 0.62)), 0.3)); // chin
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(sx * 1.05, -0.95, -0.55, v(0.72, 0.7, 0.62)), 0.25)); // cheeks
    }
    f.apply_ops(&ops);
    // brow: two short, knotted ridges that meet in a scowl, then cheekbones
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Bark::new(
                cfg,
                &[ll(sx * 0.1, -1.75, 0.62), ll(sx * 0.85, -1.72, 1.12), ll(sx * 1.6, -1.15, 1.7), ll(sx * 2.05, -0.75, 2.35)],
                &[0.42, 0.52, 0.42, 0.32],
                seed + if sx < 0.0 { 49 } else { 51 },
                4,
                0.1,
            ),
            0.12,
        ));
        ops.push(add(
            limb(&[ll(sx * 0.5, -1.72, -0.42), ll(sx * 1.15, -1.5, -0.3), ll(sx * 1.7, -0.9, 0.1)], &[0.36, 0.5, 0.42], 5),
            0.25,
        ));
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // eyes: slanted hollows, narrow at the nose
        ops.push(sub(
            hard(
                [v(0.48, 0.12, 0.2), v(0.78, 0.26, 0.32), v(1.08, 0.44, 0.36), v(1.32, 0.62, 0.26)]
                    .into_iter()
                    .map(|V3([x, z, h])| ee(sx * x, -1.95, z, v(0.34, 1.05, h))),
            ),
            0.05,
        ));
    }
    // maw: a split from cheek to cheek, turned up at the corners
    ops.push(sub(
        hard(linspace(-1.2, 1.2, 9).map(|x| ee(x, -2.0, -1.32 + 0.36 * x * x, v(0.36, 1.45, 0.68 - 0.26 * x * x)))),
        0.05,
    ));
    let rt = cfg.pick(0.17, 0.4);
    for [x, up] in [[-0.8, 1.0], [-0.38, -1.0], [0.32, 1.0], [0.85, 1.0]] {
        // splinters, some up, some down
        let (z, y) = (-1.32 + 0.36 * x * x, -1.55 + 0.28 * x * x);
        ops.push(add(limb(&[ll(x, y, z + 0.8 * up), ll(x * 0.96, y - 0.1, z + 0.02 * up)], &[0.3, rt], 2), 0.04));
    }
    for [x, ln] in [[-0.8, 0.9], [-0.1, 1.5], [0.7, 1.2]] {
        // beard of rootlets
        ops.push(add(
            limb(
                &[ll(x, -1.1, -2.55), ll(x * 1.2, -1.35, -2.65 - ln * 0.5), ll(x * 1.1 + 0.15, -1.3, -2.4 - ln)],
                &[0.38, 0.34, cfg.pick(0.29, 0.52)],
                4,
            ),
            0.1,
        ));
    }
    // crown
    for (x, y, d, ln, r, fk) in [
        (-0.85, 0.2, v(-0.75, 0.15, 1.0), 4.9, 0.6, 2),
        (0.85, 0.3, v(0.55, 0.3, 1.0), 5.2, 0.62, 2),
        (0.1, 0.5, v(-0.05, 0.35, 1.0), 4.6, 0.62, 1),
        (-1.2, 0.9, v(-1.0, 0.7, 0.45), 4.0, 0.48, 1),
        (1.25, 0.9, v(1.0, 0.75, 0.4), 3.8, 0.48, 1),
    ] {
        twig(cfg, &mut ops, ll(x, y, 1.3), mm * d, ln, r, rng, fk, 0.2);
    }
    f.apply_ops(&ops);
}

/// Bracket fungus: a half disc with a rolled rim and a growth ring.
fn shelf(cfg: &Cfg, ops: &mut Vec<Op>, p: V3, out: V3, r: f64) {
    let out = v(out[0], out[1], 0.0).unit();
    let q = p + out * r * 0.35;
    ops.push(add(Ellipsoid(q, v(r, r, cfg.pick(0.36, 0.52)), M3::ID), 0.08));
    ops.push(sub(Ellipsoid(q + v(0.0, 0.0, 0.62), v(r * 0.78, r * 0.78, 0.38), M3::ID), 0.1));
    ops.push(add(Ellipsoid(q - out * 0.2 + v(0.0, 0.0, 0.12), v(r * 0.5, r * 0.5, 0.26), M3::ID), 0.06));
}

fn soil(hh: f64, r_top: f64, seed: u64, feet: [[f64; 2]; 2]) -> impl Prim + 'static {
    let (nz, fine, clod) = (Noise3::new(2.4, seed + 5), Noise3::new(0.5, seed + 6), Noise3::new(1.0, seed + 7));
    let fn_ = move |p: V3| {
        let mut h = 0.36 + 0.18 * nz.at(v(p[0], p[1], p[2] * 0.0)) + 0.05 * fine.at(v(p[0], p[1], p[2] * 0.0));
        for [x, y] in feet {
            // earth heaved up in a broken ring round each foot
            let r = ((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt();
            h = h
                + (0.05 + 0.6 * (clod.at(v(p[0], p[1], p[2] * 0.0)) + 0.1).clamp(0.0, 1.0)) * (-((r - 2.9) / 0.9).powi(2)).exp();
        }
        (p[2] - hh - h * ((r_top - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.1).clamp(0.0, 1.0).powf(0.6)) * 0.7
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.5), v(r_top, r_top, hh + 2.2))
}

/// Stump, toadstools, fallen leaves and stones.
fn forest(cfg: &Cfg, ops: &mut Vec<Op>, hh: f64, seed: u64) {
    // broken stump with rings and a splintered edge
    let c = v(-5.6, 6.0, hh);
    let nz = Noise3::new(0.9, seed + 11);
    let stump = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let n = nz.at(v(p[0], p[1], p[2] * 0.5));
        let flare = 1.0 * (-z / 0.8).exp() * (0.55 + 0.45 * (5.0 * a + 0.6).cos());
        let side = r - 2.0 - flare + 0.22 * (1.0 - (6.5 * a + 0.8 * n).sin().abs()).powf(1.5);
        let top = 2.3
            + 0.55 * x
            + 0.12 * n
            + 0.07 * (9.0 * r).sin()
            + 0.9 * ((r - 0.95) / 0.35).clamp(0.0, 1.0) * ((5.0 * a + 1.0).sin() - 0.1).clamp(0.0, 1.0);
        smax(side, z - top, 0.08) * 0.65
    };
    ops.push(add(Func(stump, c - v(3.6, 3.6, 0.4), c + v(3.6, 3.6, 5.2)), 0.08));
    for [x, y, h, r, t] in [[6.9, -5.6, 2.3, 1.15, 0.12], [8.2, -4.1, 1.5, 0.8, -0.1], [5.7, -7.2, 1.3, 0.72, 0.2]] {
        // toadstools
        let (a, b) = (v(x, y, hh + 0.1), v(x + t * 2.0, y + t, hh + h));
        ops.push(add(limb(&[a, (a + b) / 2.0 + v(t, 0.0, 0.0), b], &[0.52, 0.4, 0.42], 4), 0.12));
        let mm = rot(6.0, 22.0 * t * 5.0, 0.0);
        ops.push(add(Ellipsoid(b + v(0.0, 0.0, 0.1), v(r, r, r * 0.62), mm), 0.05));
        ops.push(sub(Ellipsoid(b + v(0.0, 0.0, -r * 0.66), v(r * 0.9, r * 0.9, r * 0.58), mm), 0.06));
        ops.push(add(limb(&[a, b], &[0.5, 0.42], 2), 0.06));
        for k in 0..6 {
            let vv = mm * v((k as f64 * 1.9).cos(), (k as f64 * 1.9).sin(), 0.75 + 0.5 * (k % 2) as f64).unit();
            ops.push(add(
                Sphere(b + v(0.0, 0.0, 0.1) + vv.zip(v(r, r, r * 0.62), |a, b| a * b) * 1.0, cfg.pick(0.16, 0.4)),
                0.05,
            ));
        }
    }
    for [x, y, yaw, ln] in [
        [-1.0_f64, -8.8_f64, 20.0_f64, 2.0_f64],
        [-4.2, -7.6, 140.0, 1.8],
        [1.6, -6.6, 250.0, 1.8],
        [8.4, 1.2, 60.0, 1.9],
        [1.2, 8.6, 200.0, 2.0],
        [-9.4, 0.6, 100.0, 1.7],
    ] {
        let a = yaw.to_radians();
        ops.push(add(bowed_leaf(cfg, v(x, y, hh + 0.5), v(a.cos(), a.sin(), 0.05), v(0.15, 0.1, 1.0), ln * 1.45), 0.05));
    }
    for (x, y, q) in [(-7.4, -5.6, 0.8), (-8.3, -4.5, 0.5), (4.6, 8.2, 0.75), (6.9, 6.6, 0.5)] {
        ops.push(add(Ellipsoid(v(x, y, hh + 0.55), v(q * 1.25, q, q * 0.8), rot(6.0, 0.0, x * 25.0)), 0.06));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 71;
    let diam = 25.0;
    let (rrr, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-rrr - 0.2, -rrr - 0.2, hh - 0.7), v(rrr + 0.2, rrr + 0.2, hh + 26.5), cfg.vox(0.093));
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut ops = Vec::new();
    // trunk: broad hips, pinched waist, barrel chest, bent forward
    ops.push(add(
        Bark::new(
            cfg,
            &[
                vv(0.1, 1.0, 5.9),
                vv(0.0, 0.9, 7.4),
                vv(0.0, 0.8, 9.2),
                vv(0.0, 0.0, 11.4),
                vv(0.0, -0.9, 13.2),
                vv(0.0, -1.9, 14.6),
            ],
            &[1.2, 1.65, 1.25, 1.95, 1.75, 1.0],
            seed,
            10,
            0.27,
        )
        .twisted(0.16)
        .knots(&[(0.62, 2.0, 0.75), (0.3, -1.0, 0.55)]),
        0.0,
    ));
    ops.push(add(Sphere(vv(0.05, 0.95, 6.5), 1.45), 0.3)); // a sound core where the bark ends
    let mut leg = |pts: [V3; 3], rs: [f64; 3], s: u64, knots: &[(f64, f64, f64)], k: f64| {
        ops.push(add(Bark::new(cfg, &pts, &rs, seed + s, 6, 0.2).knots(knots), k));
    };
    leg([vv(-0.8, 0.9, 6.9), vv(-2.2, -0.9, 6.2), vv(-3.2, -2.5, 4.9)], [1.2, 1.1, 0.95], 2, &[], 0.45);
    leg([vv(-3.2, -2.5, 4.9), vv(-3.5, -2.3, 3.1), vv(-3.4, -1.5, 1.1)], [0.95, 0.75, 0.9], 3, &[(0.1, 0.4, 0.5)], 0.25);
    leg([vv(0.8, 1.0, 6.9), vv(2.3, 0.7, 6.0), vv(3.5, 0.6, 4.6)], [1.2, 1.1, 0.92], 4, &[], 0.45);
    leg([vv(3.5, 0.6, 4.6), vv(3.8, 1.8, 3.0), vv(4.2, 3.2, 1.1)], [0.92, 0.74, 0.9], 5, &[], 0.25);
    // arms
    ops.push(add(
        Bark::new(
            cfg,
            &[vv(-1.2, -0.7, 12.9), vv(-3.2, -1.2, 12.5), vv(-5.1, -1.9, 10.9)],
            &[1.05, 0.88, 0.76],
            seed + 6,
            6,
            0.18,
        ),
        0.4,
    ));
    ops.push(add(
        Bark::new(
            cfg,
            &[vv(-5.1, -1.9, 10.9), vv(-5.5, -3.4, 10.5), vv(-5.0, -4.9, 11.0)],
            &[0.78, 0.68, 0.7],
            seed + 7,
            5,
            0.16,
        ),
        0.22,
    ));
    ops.push(add(
        Bark::new(cfg, &[vv(1.2, -0.5, 13.0), vv(3.4, -0.2, 13.2), vv(5.4, 0.6, 14.0)], &[1.05, 0.88, 0.76], seed + 8, 6, 0.18),
        0.4,
    ));
    ops.push(add(
        Bark::new(cfg, &[vv(5.4, 0.6, 14.0), vv(6.3, 0.2, 15.8), vv(6.4, -0.9, 17.6)], &[0.78, 0.68, 0.7], seed + 9, 5, 0.16),
        0.22,
    ));
    let gnarl = Arc::new(Noise3::new(0.7, seed + 12));
    for (p, r) in
        [(vv(-3.2, -2.6, 5.0), 1.05), (vv(3.6, 0.6, 4.7), 1.02), (vv(-5.2, -1.9, 10.8), 0.88), (vv(5.5, 0.65, 14.0), 0.88)]
    {
        // knotted joints
        ops.push(add(Displace(Sphere(p, r), grain([(0.16, &gnarl)]), 0.18), 0.2));
    }
    roots(cfg, &mut ops, vv(-3.4, -1.5, 1.0), v(-0.45, -0.9, 0.0).unit(), &mut rng, hh, seed + 20);
    roots(cfg, &mut ops, vv(4.2, 3.2, 1.0), v(0.8, 0.35, 0.0).unit(), &mut rng, hh, seed + 30);
    claw(cfg, &mut ops, vv(-5.0, -4.9, 11.0), v(-0.05, -1.0, 0.22), v(0.1, -0.2, -1.0), &mut rng, 0.62);
    claw(cfg, &mut ops, vv(6.4, -0.9, 17.6), v(-0.1, -0.5, 1.0), v(-0.25, -1.0, -0.2), &mut rng, 0.62);
    // side twigs: snapped and living, at the shoulders, elbows, hips and knees
    for (p, d, ln, r, fk) in [
        (vv(-1.9, 0.2, 13.6), v(-0.7, 0.7, 0.9), 3.4, 0.46, 1),
        (vv(1.8, 0.4, 13.8), v(0.4, 0.9, 0.8), 3.4, 0.46, 1),
        (vv(-5.3, -1.6, 11.0), v(-0.9, 0.9, 0.2), 2.3, 0.4, 0),
        (vv(5.7, 0.8, 13.8), v(0.8, 0.8, -0.3), 2.2, 0.4, 0),
        (vv(-3.6, -2.7, 5.1), v(-0.8, -0.7, 0.45), 1.7, 0.4, 0),
        (vv(3.9, 0.3, 4.9), v(0.9, -0.7, 0.4), 1.8, 0.4, 0),
        (vv(0.3, 2.2, 8.2), v(0.2, 1.0, 0.45), 2.4, 0.44, 1),
        (vv(0.2, 1.6, 11.6), v(-0.3, 1.0, 0.6), 2.6, 0.46, 1),
    ] {
        twig(cfg, &mut ops, p - d.unit() * 0.5, d, ln, r, &mut rng, fk, 0.18);
    }
    // creeper winding up the trunk
    let mut cr = Vec::new();
    for t in linspace(0.0, 1.0, 15) {
        let z = 6.6 + 7.0 * t;
        let cy = interp(z, &[6.0, 9.0, 11.4, 13.4], &[1.0, 0.8, 0.0, -1.1]);
        let rr = interp(z, &[6.0, 7.4, 9.2, 11.4, 13.2], &[1.6, 1.85, 1.5, 2.12, 1.95]);
        let a = -1.2 + 7.2 * t;
        cr.push(vv(rr * a.cos(), cy + rr * a.sin(), z));
    }
    ops.push(add(limb(&cr, &[0.36, 0.38, 0.34, cfg.pick(0.3, 0.5)], 4), 0.06));
    f.apply_ops(&ops);
    head(cfg, &mut f, vv(0.0, -2.9, 16.5), &mut rng, seed);
    let mut ops = Vec::new();
    for (o, z, r) in [(v(-0.9, 0.55, 0.0), 11.2, 0.95), (v(-0.75, 0.75, 0.0), 9.9, 0.7), (v(0.95, 0.6, 0.0), 7.3, 0.85)] {
        // shelf fungi
        if let Some(hit) = f.surface_point(vv(0.0, 0.4, z), o.unit(), 4.0) {
            shelf(cfg, &mut ops, hit, o, r);
        }
    }
    ops.push(add(soil(hh, r_top, seed, [[-3.6, -1.7], [4.4, 3.4]]), 0.1));
    forest(cfg, &mut ops, hh, seed);
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.05, 0.12)); // grow thin edges over the minimum feature
    f.floor(hh - 0.5);
    f.map(|p, d| if p[2] < hh + 1.0 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(rrr - 0.05);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let top = out.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    figure(out, &[("fig_top", top)])
}
