//! What the Tough, the Tough Boss and the Spy Master (#1080, #1081; no Python original) have in common: a crossbow in any position,
//! buttons and seams of a waistcoat, a belt.
use crate::geom::V3;
use crate::kits::folk::{curve, Local};
use crate::kits::pose::Joints;
use crate::sdf::{add, sub, Op, Ring};
use crate::Cfg;
use std::f64::consts::TAU;

/// Crossbow in the frame l, the string slack: the bolt would leave along z, -y is its upper side. 9 units long, 8 wide.
pub fn crossbow(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.45, 0.52);
    let bow = [[-3.9, 0.0, 1.5], [-2.3, 0.0, 2.7], [0.0, 0.0, 3.2], [2.3, 0.0, 2.7], [3.9, 0.0, 1.5]];
    let e = cfg.r_haft(0.45);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, -0.3], [0.62, 0.68, 3.9], 0.2), 0.05),
        add(l.cuboid([0.0, 0.3, -4.3], [0.58, 1.1, 0.95], 0.3), 0.2),
        add(l.tube(&bow, &[e, 1.2 * r, 1.45 * r, 1.2 * r, e]), 0.08),
        add(l.tube(&[[-3.9, 0.0, 1.5], [3.9, 0.0, 1.5]], &[e]), 0.05),
        add(Ring(l.p(0.0, 0.0, 4.2), l.dir(0.0, 1.0, 0.0), 0.8 * l.s, r), 0.08), // stirrup
        add(l.tube(&[[0.0, 0.5, -0.6], [0.0, 1.25, -1.2], [0.0, 1.3, -2.6]], &[r]), 0.08), // lever
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([3.9 * s, 0.0, 1.5], 0.62), 0.06));
        // bridle of cord that holds the bow
        o.push(add(l.cone([0.75 * s, 0.0, 3.6], [-0.75 * s, 0.0, 2.4], 0.42, 0.42), 0.06));
    }
    if !cfg.fdm {
        o.push(sub(l.cone([0.0, -0.75, -1.0], [0.0, -0.75, 4.0], 0.2, 0.2), 0.03)); // groove of the bolt
    }
    o
}

/// Belt round the hips with a square buckle: its height over the pelvis.
pub fn belt(cfg: &Cfg, j: &Joints, z: f64, [x, y]: [f64; 2]) -> Vec<Op> {
    let l = Local(j.pelvis, j.rp, j.s);
    let mut o = Vec::new();
    for d in [-0.35, 0.35] {
        let q: Vec<V3> = (0..=30).map(|i| { let (s, c) = (TAU * f64::from(i) / 30.0).sin_cos(); l.p(x * s, -y * c, z + d) }).collect();
        o.push(add(curve(&q, &[cfg.pick(0.46, 0.54)]), 0.1));
    }
    o.push(add(l.cuboid([0.0, -y - 0.35, z], [1.0, 0.4, 0.85], 0.15), 0.05));
    if !cfg.fdm {
        o.push(sub(l.cuboid([0.0, -y - 0.85, z], [0.6, 0.3, 0.45], 0.08), 0.04));
    }
    o
}
