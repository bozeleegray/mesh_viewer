//! Bones, skulls and a sword, from `detailed/undead.py` and `parts.py`.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::common::Local;
use crate::kits::place::{self, frame, two_bone};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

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

// ---------------------------------------------------------------- skeletons in scenes, about 24 mm high

/// Radius of a long bone.
pub fn bone_r(cfg: &Cfg) -> f64 {
    cfg.pick(0.5, 0.62)
}

/// A flat hand at c with its fingers spread toward `dir`; `across` runs from the little finger to the thumb.
pub fn spread(cfg: &Cfg, o: &mut Vec<Op>, c: V3, dir: V3, across: V3, len: f64) {
    let across = (across - dir * across.dot(dir)).unit();
    let r = cfg.r_feature(0.32);
    o.push(add(Ellipsoid(c + dir * 0.3, v(0.45, 0.85, 0.95), basis(dir, across)), 0.1));
    for x in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.7, 0.0, 0.7]) {
        o.push(add(Cone(c + dir * 0.6 + across * (0.8 * x), c + dir * (0.6 + len) + across * (1.9 * x), r, r), 0.05));
    }
    o.push(add(Cone(c + across * 0.5, c + dir * 0.7 + across * 1.8, r, r), 0.05));
}

/// Hips, spine and ribs of a skeleton: the hips at the origin of t, collarbones at z = 7.2, end of the neck at z = 8.8.
pub fn torso(cfg: &Cfg, t: &place::Local) -> Vec<Op> {
    let b = bone_r(cfg);
    let mut o = vec![
        add(t.ell([0.0, 0.1, 0.0], [1.6, 0.95, 0.85]), 0.0),
        add(t.vine(&[[0.0, 0.3, -0.4], [0.0, 0.5, 1.6], [0.0, 1.1, 4.0], [0.0, 1.0, 6.4], [0.0, 0.3, 8.8]], &[0.75; 5]), 0.1),
        // the dark of the chest that carries the ribs, breastbone, collarbones
        add(t.ell([0.0, -0.1, 5.1], [1.45, 1.3, 2.1]), 0.1),
        add(t.cone([0.0, -1.75, 3.9], [0.0, -1.55, 6.8], b, b), 0.1),
        add(t.cone([-2.4, 0.0, 7.2], [2.4, 0.0, 7.2], b, b), 0.15),
    ];
    for (z, r) in [(3.6, 1.55), (4.7, 1.75), (5.8, 1.75), (6.8, 1.5)] {
        o.push(add(Ring(t.p(0.0, -0.15, z), t.dir(0.0, -0.2, 1.0), r * t.s, cfg.pick(0.32, 0.4)), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([1.15 * s, 0.25, 0.55], [0.75, 0.6, 0.95]), 0.15));
    }
    o
}

/// Two bones from `root` to `end`, with knobs at the joints.
pub fn limb(cfg: &Cfg, o: &mut Vec<Op>, root: V3, end: V3, [l1, l2]: [f64; 2], pole: V3) {
    let b = bone_r(cfg);
    let (joint, end) = two_bone(root, end, l1, l2, pole);
    o.push(add(Sphere(root, 0.8), 0.1));
    o.push(add(Cone(root, joint, b, b), 0.08));
    o.push(add(Sphere(joint, 0.75), 0.1));
    o.push(add(Cone(joint, end, b, b), 0.08));
    o.push(add(Sphere(end, 0.65), 0.1));
}

/// A leg from the hip to a foot that points to -Y of k. `sole`: under the ankle; the foot goes 0.45 mm into the stone.
pub fn leg(cfg: &Cfg, o: &mut Vec<Op>, k: &place::Local, hip: V3, sole: [f64; 3]) {
    let [x, y, z] = sole;
    limb(cfg, o, hip, k.p(x, y, z + 0.9), [4.6, 4.6], k.dir(0.0, -0.4, 1.0));
    o.push(add(k.ell([x, y + 0.2, z + 0.15], [0.6, 0.65, 0.6]), 0.2));
    o.push(add(k.ell([x, y - 0.8, z + 0.1], [0.72, 1.1, 0.55]), 0.2));
    let r = cfg.pick(0.32, 0.5);
    for q in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.42, 0.42]) {
        o.push(add(k.cone([x + 0.8 * q, y - 1.4, z + 0.2], [x + 1.2 * q, y - 2.0, z + 0.1], r, r), 0.05));
    }
}
