//! Bones, skulls and a sword, from `detailed/undead.py` and `parts.py`.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::Local;
use crate::kits::place::frame;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Op};
use crate::Cfg;
use std::f64::consts::PI;

/// Anatomical skull facing local -Y; c is the cranium center.
pub fn skull(cfg: &Cfg, c: V3, r: M3, s: f64, jaw_open: f64, teeth: bool) -> Vec<Op> {
    let l = Local { c, r, s };
    let rf = |r: f64| cfg.r_feature(r);
    let mut ops = Vec::new();
    ops.push(add(l.ell(v(0.0, 0.3, 0.1), v(1.9, 2.3, 2.05), M3::ID), 0.0)); // cranium
    ops.push(add(l.ell(v(0.0, -1.15, 0.5), v(1.7, 1.1, 1.45), M3::ID), 0.5)); // frontal bone
    ops.push(add(l.ell(v(0.0, 1.55, -0.75), v(1.45, 0.9, 1.0), M3::ID), 0.5)); // occiput
    ops.push(add(l.ell(v(0.0, -1.95, 0.0), v(1.55, 0.42, 0.4), M3::ID), 0.3)); // brow ridge
    ops.push(add(l.ell(v(0.0, -1.7, -1.45), v(1.05, 0.85, 0.72), M3::ID), 0.45)); // maxilla
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell(v(sx * 1.3, -1.6, -0.78), v(0.55, 0.55, 0.42), M3::ID), 0.25)); // cheekbones

        // zygomatic arches
        ops.push(add(l.cone(v(sx * 1.45, -1.3, -0.85), v(sx * 1.85, 0.05, -0.75), rf(0.3) / s, rf(0.26) / s), 0.15));
        // mastoid
        ops.push(add(l.ell(v(sx * 1.7, 0.45, -1.25), v(0.3, 0.42, 0.42), M3::ID), 0.2));
    }
    // mandible, hinged at the temporomandibular joints and opened by jaw_open degrees
    let hinge = v(0.0, -0.05, -1.2);
    let (ca, sa) = (jaw_open.to_radians().cos(), jaw_open.to_radians().sin());
    let rj = M3([v(1.0, 0.0, 0.0), v(0.0, ca, sa), v(0.0, -sa, ca)]);
    let j = |q: V3| hinge + rj * (q - hinge);
    ops.push(add(l.ell(j(v(0.0, -1.8, -2.68)), v(0.8, 0.55, 0.48), rj), 0.25)); // chin
    for sx in [-1.0, 1.0] {
        // mandible body
        ops.push(add(l.cone(j(v(sx * 0.55, -1.75, -2.68)), j(v(sx * 1.4, -0.5, -2.58)), rf(0.4) / s, rf(0.36) / s), 0.2));
        // ramus
        ops.push(add(l.cone(j(v(sx * 1.4, -0.5, -2.58)), j(v(sx * 1.6, -0.12, -1.35)), rf(0.36) / s, rf(0.3) / s), 0.15));
        // coronoid process
        ops.push(add(l.cone(j(v(sx * 1.42, -0.6, -2.0)), j(v(sx * 1.4, -0.95, -1.5)), rf(0.22) / s, rf(0.18) / s), 0.1));
    }
    for sx in [-1.0, 1.0] {
        // orbits, spaced so that the bridge of the nose between them stays thicker than the minimum feature
        ops.push(sub(l.sphere(v(sx * 0.85, -2.1, -0.35), cfg.pick(0.54, 0.44)), 0.12));
        ops.push(sub(l.sphere(v(sx * 0.8, -1.62, -0.42), cfg.pick(0.46, 0.38)), 0.15));
        // temporal fossa
        ops.push(sub(l.ell(v(sx * 2.05, -0.55, -0.25), v(0.35, 0.8, 0.7), M3::ID), 0.3));
    }
    // nasal aperture: an inverted heart (the two lobes overlap, so no paper-thin septum)
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.cone(v(sx * 0.1, -2.42, -0.82), v(sx * 0.2, -2.42, -1.3), 0.17, 0.24), 0.06));
    }
    if teeth {
        // upper teeth
        for i in (0..8).map(f64::from) {
            let a = (-60.0 + i * (120.0 / 7.0)).to_radians();
            ops.push(add(
                l.ell(v(0.92 * a.sin(), -1.62 - 0.88 * a.cos(), -2.08), v(rf(0.19) / s, rf(0.16) / s, rf(0.3) / s), M3::ID),
                0.03,
            ));
        }
        // lower teeth
        for i in (0..8).map(f64::from) {
            let a = (-58.0 + i * (116.0 / 7.0)).to_radians();
            ops.push(add(
                l.ell(j(v(0.82 * a.sin(), -1.55 - 0.8 * a.cos(), -2.2)), v(rf(0.18) / s, rf(0.15) / s, rf(0.27) / s), rj),
                0.03,
            ));
        }
    }
    ops
}

/// Arming sword from its blade tip along direction (toward the pommel).
/// Blade with a fuller on both faces, cross-guard with knobbed ends, wrapped grip, wheel pommel.
pub fn sword(cfg: &Cfg, tip: V3, direction: V3, blade_len: f64, spin: f64) -> Vec<Op> {
    let l = Local { c: tip, r: frame(direction, UP) * rot(0.0, 0.0, spin), s: 1.0 };
    let tt = (cfg.min_feature() / 2.0 + 0.2).max(0.5); // half thickness of the blade
    let mut ops = Vec::new();
    ops.push(add(l.cuboid(v(0.0, 0.0, blade_len / 2.0), v(0.95, tt, blade_len / 2.0), 0.25, M3::ID), 0.0));
    ops.push(add(l.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.2), 0.3, 0.9), 0.3)); // rounded point

    // fuller grooves
    for s in [-1.0, 1.0] {
        ops.push(sub(l.cone(v(0.0, s * (tt + 0.13), 1.6), v(0.0, s * (tt + 0.13), blade_len - 0.6), 0.25, 0.25), 0.05));
    }
    let g = blade_len;
    ops.push(add(l.cuboid(v(0.0, 0.0, g + 0.35), v(2.5, 0.42, 0.35), 0.15, M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 2.55, 0.0, g + 0.45), 0.5), 0.15));
    }
    let (grip0, grip1) = (g + 0.7, g + 3.7);
    let rg = cfg.r_haft(0.45);
    ops.push(add(l.cone(v(0.0, 0.0, grip0), v(0.0, 0.0, grip1), rg, rg * 0.95), 0.0));
    // leather wrap: continuous helical cord, 0.15-0.2 mm relief
    for i in 0..90 {
        let t = f64::from(i) / 89.0;
        let a = t * 2.0 * PI * 6.0;
        ops.push(add(l.sphere(v(rg * a.cos(), rg * a.sin(), grip0 + 0.15 + t * 2.7), 0.19), 0.06));
    }
    ops.push(add(l.ell(v(0.0, 0.0, grip1 + 0.75), v(0.95, 0.55, 0.95), M3::ID), 0.2));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(0.0, s * 0.45, grip1 + 0.75), 0.4), 0.1));
    }
    ops
}

/// Simpler skull facing local -Y without a lower jaw, with dissolved pits on request (`skull_ops` in `parts.py`).
pub fn plain_skull(cfg: &Cfg, c: V3, r: M3, s: f64, decay_seed: Option<u64>) -> Vec<Op> {
    let l = Local { c, r, s };
    let rf = |r| cfg.r_feature(r);
    // face / maxilla; brow ridge
    let mut ops = vec![
        add(l.ell(v(0.0, 0.2, 0.0), v(1.95, 2.3, 2.0), M3::ID), 0.0),
        add(l.ell(v(0.0, -1.55, -1.05), v(1.35, 1.0, 1.25), M3::ID), 0.55),
        add(l.ell(v(0.0, -1.9, 0.25), v(1.6, 0.6, 0.55), M3::ID), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell(v(sx * 1.35, -1.25, -0.65), v(0.6, 0.75, 0.42), M3::ID), 0.3)); // cheekbones

        // temporal / ear
        ops.push(add(l.ell(v(sx * 1.85, 0.2, -0.9), v(0.35, 0.7, 0.6), M3::ID), 0.3));
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.sphere(v(sx * 0.72, -2.15, -0.3), 0.62), 0.12)); // orbits
        ops.push(sub(l.sphere(v(sx * 1.0, 0.6, -1.95), 0.45), 0.2));
    }
    ops.push(sub(l.cone(v(0.0, -2.55, -0.7), v(0.0, -2.55, -1.35), 0.12, 0.32), 0.08)); // nasal cavity

    // upper teeth
    for i in (0..8).map(f64::from) {
        let a = (-58.0 + i * (116.0 / 7.0)).to_radians();
        ops.push(add(
            l.ell(v(0.95 * a.sin(), -1.55 - 0.9 * a.cos(), -2.05), v(rf(0.2) / s, rf(0.2) / s, rf(0.32) / s), M3::ID),
            0.04,
        ));
    }
    // dissolved pits
    if let Some(decay_seed) = decay_seed {
        let mut rng = Rng::new(decay_seed);
        for _ in 0..7 {
            let (th, ph) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(-0.2, 1.2));
            let q = v(2.0 * th.cos() * ph.cos(), 0.3 + 2.3 * th.sin() * ph.cos(), 2.0 * ph.sin());
            if q[1] < -0.8 {
                continue;
            }
            ops.push(sub(l.sphere(q * 1.02, rng.uniform(0.35, 0.6)), 0.15));
        }
    }
    ops
}

/// Long bone with double-knob ends.
pub fn bone(cfg: &Cfg, a: V3, b: V3, r: f64, knob: f64) -> Vec<Op> {
    let d = (b - a).unit();
    let u = frame(d, UP).0[0];
    let r = cfg.r_haft(r);
    let mut ops = vec![add(Cone(a, b, r, r * 0.9), 0.0)];
    for (end, sgn) in [(a, 1.0), (b, -1.0)] {
        for s in [-1.0, 1.0] {
            ops.push(add(Cone(end + d * sgn * 0.4, end + u * s * knob * 0.55, knob * 0.62, knob * 0.62), 0.3));
        }
    }
    ops
}

/// Curved rib: an arc of the given radius around c from angle a0 to a1, in the XY plane of the frame m.
pub fn rib(cfg: &Cfg, c: V3, m: M3, radius: f64, a0: f64, a1: f64, r: f64) -> Vec<Op> {
    const N: usize = 10;
    let r = cfg.r_feature(r);
    let pts: Vec<V3> = linspace(a0, a1, N).map(|t| c + m * v(radius * t.cos(), radius * t.sin(), 0.0)).collect();
    let rs = |i: usize| r * (1.0 - 0.25 * i as f64 / N as f64);
    (0..N - 1).map(|i| add(Cone(pts[i], pts[i + 1], rs(i), rs(i + 1)), 0.05)).collect()
}

/// Tapered tube along a quadratic Bezier curve.
pub fn bezier_tube(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64) -> Vec<Op> {
    let ts = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)).collect::<Vec<_>>();
    let rs = ts.iter().copied().map(|t| r0 + (r1 - r0) * t).collect::<Vec<_>>();
    (0..n - 1).map(|i| add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k)).collect::<Vec<_>>()
}
