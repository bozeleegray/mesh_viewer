//! Taurs (#1320): the humanoid half stands on stub legs, hidden in the chest of an animal body made of a horse without
//! neck or head. The withers are the ground of the humanoid half, so robes, skirts and cloaks end over the animal's back.
use crate::Cfg;
use crate::geom::{M3, Pair, V3, v};
use crate::heroes::core::{Hero, Stance};
use crate::kits::horse;
use crate::kits::pose::Sides;
use crate::kits::townsfolk::tube_ops;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Op, add};

/// Height that the humanoid half stands on, over a base of height h; `sh` is the scale of the animal.
pub fn ground(h: f64, sh: f64, scale: f64) -> f64 {
    h + 19.0 * sh - 3.2 * scale
}

/// Shift of the animal along y.
pub fn y0(sh: f64) -> f64 {
    0.6 * sh
}

/// The stance of a class with the feet together over the animal's chest.
pub fn stance(w: Stance, sh: f64, scale: f64) -> Stance {
    let y = (y0(sh) - 8.6 * sh) / scale;
    Stance {
        pelvis_xy: (0.0, y),
        feet: Pair([(-1.0, y), (1.0, y)]),
        crouch: 0.99,
        pelvis_rot: v(0.0, 0.0, w.pelvis_rot[2] * 0.5),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        ..w
    }
}

/// The animal with the humanoid waist blended into its withers, and the root of its tail.
pub fn body_ops(hero: &Hero, sh: f64) -> (Vec<Op>, V3) {
    let (mut ops, dock) = horse::horse_ops(hero.h - 0.1, 0.0, sh, y0(sh));
    ops.push(add(Ellipsoid(hero.j.pelvis + v(0.0, 0.6, -2.0) * sh, v(3.4, 3.2, 3.4) * sh, M3::ID), 1.5));
    (ops, dock)
}

/// Hanging tail of five tapered locks that fan out a little.
pub fn hair_tail_ops(cfg: &Cfg, root: V3, sh: f64, length: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    for j in -2..=2 {
        let off = v(f64::from(j) * 0.35, 0.3 * rng.uniform(-1.0, 1.0), 0.0) * sh;
        let pts = [
            root + off * 0.3,
            root + off + v(0.0, 1.2, -1.6) * sh,
            root + off * 1.4 + v(0.0, 1.8, -length * 0.55) * sh,
            root + off * 1.6 + v(0.0, 1.6, -length) * sh,
        ];
        ops.extend(tube_ops(&pts, &[0.7 * sh, 0.6 * sh, 0.45 * sh, cfg.r_feature(0.3)], 0.15));
    }
    ops
}
