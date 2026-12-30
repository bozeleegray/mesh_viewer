//! Pixies (#1071; no Python original): the small body in a dress of petals, bare feet, butterfly wings, a head with pointed ears and a
//! wreath of flowers, and faerie dust.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::common::Blade;
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::{curve, Local};
use crate::kits::gith::bare_foot;
use crate::kits::pose::{self, Joints};
use crate::sdf::{add, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// Size of a pixie: less than two thirds of a human figure.
pub const S: f64 = 0.62;

/// Body, arms, legs and feet, without hands. down: where the sole of the right and the left foot points.
pub fn body(cfg: &Cfg, j: &Joints, down: [V3; 2]) -> Vec<Op> {
    let mut o = pose::torso(j, -0.7, 0.86);
    for (s, d) in [(-1.0, down[0]), (1.0, down[1])] {
        o.extend(pose::arm(j, s, 1.02, true));
        o.extend(pose::leg(j, s, 0.92));
        o.extend(bare_foot(cfg, j.ankle[s], j.toe[s], d, 0.8 * S));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.6 * S, cfg.r_haft(0.45)), 0.1));
    }
    o
}

/// Dress of two rows of petals that hang from the waist, a bodice of leaves. flare: how far the lower row stands out.
pub fn petals(cfg: &Cfg, j: &Joints, flare: f64) -> Vec<Op> {
    let l = Local(j.pelvis, j.rp, j.s);
    let mut o = vec![add(l.ell([0.0, 0.0, 1.9], [2.75, 2.05, 0.7]), 0.12), add(l.cone([0.0, 0.0, 1.6], [0.0, 0.0, -1.2], 2.4, 3.1), 0.2)];
    let t = cfg.pick(0.5, 0.68) / j.s;
    for (row, (z, r, len, n)) in [(-1.0, 3.0 + flare, 2.5, 8), (0.5, 2.6 + 0.6 * flare, 1.9, 7)].into_iter().enumerate() {
        for i in 0..n {
            let (s, c) = (TAU * (f64::from(i) + 0.5 * row as f64) / f64::from(n)).sin_cos();
            let out = v(s, -c, 0.0);
            let d = v(0.0, 0.0, -1.0) + out * (0.25 + 0.2 * flare);
            o.push(add(l.ell_r([r * s, -0.85 * r * c, z - 0.4 * len], [1.35, t, len], basis(d, out)), 0.08));
        }
    }
    let k = Local(j.chest, j.rc, j.s);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.15 * s, -1.75, 0.1], [1.3, 0.8, 2.3], rot(-6.0, -16.0 * s, 18.0 * s)), 0.1));
        o.push(add(k.ell_r([1.2 * s, 1.6, 0.0], [1.4, 0.75, 2.5], rot(6.0, -12.0 * s, -14.0 * s)), 0.1));
    }
    o
}

/// Two pairs of butterfly wings from between the shoulder blades. up, low: tip of the left upper and lower wing, seen from there, in mm.
pub fn wings(cfg: &Cfg, j: &Joints, up: V3, low: V3) -> Vec<Op> {
    let mut o = Vec::new();
    let t = cfg.pick(0.66, 1.05);
    for s in [-1.0, 1.0] {
        for (tip, w, z) in [(up, 2.9, 0.9), (low, 2.2, -0.5)] {
            let a = j.chest + j.rc * v(0.7 * s, 1.35, z) * j.s;
            let tip = v(tip[0] * s, tip[1], tip[2]);
            let (d, len) = (tip.unit(), tip.len());
            // the wing lies in the plane of its axis and the vertical
            let e = UP.perp(d);
            let n = d.cross(e).unit();
            let q = |x: f64, y: f64| a + d * (x * len) + e * (y * w);
            let line = [q(0.0, 0.0), q(0.25, -0.02), q(0.5, 0.05), q(0.75, 0.15), q(0.92, 0.2), q(1.0, 0.2)];
            o.push(add(Blade::new(&line, &[0.55, 0.55 * w, 0.95 * w, w, 0.7 * w, 0.3 * w], t, n), 0.1));
            o.push(add(Cone(a - d * 0.7, q(0.22, 0.0), 0.62, 0.48), 0.25));
            // veins, on both faces
            let r = cfg.pick(0.3, 0.42);
            let off = 0.5 * t - 0.12;
            for f in [-1.0, 1.0] {
                for y in cfg.choose(vec![-0.62, -0.1, 0.45, 0.85], vec![-0.4, 0.5]) {
                    o.push(add(curve(&[q(0.08, 0.0) + n * (f * off), q(0.45, 0.55 * y) + n * (f * off), q(0.82, y) + n * (f * off)], &[r, r, 0.8 * r]), 0.05));
                }
            }
        }
    }
    o
}

/// Head with pointed ears, short hair in tufts and a wreath of n flowers.
pub fn head(cfg: &Cfg, j: &Joints, w: &Woman, n: u32) -> Vec<Op> {
    let l = Local(j.head, j.rh, 0.98 * j.hs);
    let mut o = woman(cfg, &l, w);
    o.push(add(l.cone([0.0, -1.45, -0.1], [0.0, -2.05, -0.45], 0.32, 0.26), 0.12)); // a root for the short nose
    o.extend(pointed_ears(cfg, &l, [1.9, 0.9, 1.5]));
    o.push(add(l.ell([0.0, 0.5, 0.5], [1.98, 2.1, 2.1]), 0.12));
    for i in 0..9 {
        let a = (70.0 + 27.5 * f64::from(i)).to_radians();
        let (s, c) = a.sin_cos();
        let q = |r: f64, z: f64| [r * s, 0.4 - r * c, z];
        o.push(add(l.tube(&[q(1.7, 0.3), q(2.1, -0.8), q(2.55, -1.5 - 0.3 * f64::from(i % 2))], &[0.55, 0.5, cfg.pick(0.26, 0.45)]), 0.15));
    }
    for i in 0..n {
        let (s, c) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
        let p = [1.95 * s, 0.25 - 2.05 * c, 1.35];
        let m = basis(v(s, -c, 0.7), UP);
        for k in 0..5 {
            let (a, b) = (TAU * f64::from(k) / 5.0).sin_cos();
            let q = m * v(0.42 * b, 0.42 * a, 0.0);
            o.push(add(l.sphere([p[0] + q[0], p[1] + q[1], p[2] + q[2]], cfg.pick(0.32, 0.42)), 0.04));
        }
        o.push(add(l.sphere([p[0] + 0.25 * s, p[1] - 0.25 * c, p[2] + 0.2], 0.34), 0.03));
    }
    o
}

/// Stream of faerie dust along these points: a cord, grains on it, and a star of six rays at every place in `stars` (0 to 1).
pub fn dust(cfg: &Cfg, p: &[V3], r: [f64; 2], stars: &[f64]) -> Vec<Op> {
    let q = crate::kits::undead::spline(p, 8);
    let n = q.len() - 1;
    let r = r.map(|r| cfg.r_haft(r));
    let mut o = vec![add(curve(p, &r), 0.15)];
    for (i, c) in q.iter().enumerate().step_by(3) {
        let (s, k) = (2.4 * i as f64).sin_cos();
        let t = i as f64 / n as f64;
        let w = r[0] + (r[1] - r[0]) * t;
        o.push(add(Sphere(*c + v(s, k, 0.4 * (s + k)) * (0.8 * w), 0.75 * w), 0.05));
    }
    for t in stars {
        o.extend(star(cfg, q[(t * n as f64) as usize], 1.5));
    }
    o
}

/// Star of six rays with a round middle.
pub fn star(cfg: &Cfg, c: V3, r: f64) -> Vec<Op> {
    let mut o = vec![add(Ellipsoid(c, V3::splat(0.5 * r), crate::geom::M3::ID), 0.05)];
    for d in [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), UP] {
        for s in [-1.0, 1.0] {
            o.push(add(Cone(c, c + d * (s * r), 0.42 * r, cfg.pick(0.24, 0.46)), 0.08));
        }
    }
    o
}
