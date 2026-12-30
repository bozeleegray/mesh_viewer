//! Sled dogs (Sled Driver; Sled Kennel and Shed): head and legs, about 7 mm at the shoulder. Bodies and coats are the model's own.
use crate::kits::folk::*;
use crate::sdf::{Op, add, sub};
use crate::{Cfg, union};

/// Head of a sled dog in the frame h: origin in the skull, the muzzle along -y, nose at -2.6. `pull`: the mouth is open and
/// the tongue flies.
pub fn dog_head(cfg: &Cfg, h: &Local, pull: bool) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.15, 1.2, 1.05]), 0.15),
        add(h.cone([0.0, -0.75, -0.12], [0.0, -2.2, -0.3], 0.62, 0.43), 0.16),
        add(h.ell([0.0, -2.6, -0.12], [0.33, 0.27, 0.27]), 0.05),
    ];
    if pull {
        o.push(add(h.cone([0.0, -0.5, -0.65], [0.0, -1.95, -1.3], 0.48, cfg.pick(0.32, 0.4)), 0.12));
        o.push(add(h.tube(&[[0.0, -1.2, -0.85], [0.15, -2.1, -0.98], [0.55, -2.35, -1.45], [0.75, -2.0, -2.0]], &[0.36, cfg.pick(0.34, 0.42), cfg.pick(0.36, 0.45)]), 0.06));
    } else {
        o.push(sub(h.tube(&[[-0.5, -1.4, -0.48], [-0.3, -2.45, -0.5], [0.3, -2.45, -0.5], [0.5, -1.4, -0.48]], &[cfg.pick(0.1, 0.15)]), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([s * 0.85, 0.05, -0.4], [0.5, 0.75, 0.6]), 0.15)); // cheek ruff
        let (root, tip) = if pull { ([s * 0.66, 0.35, 0.65], [s * 0.95, 1.15, 1.75]) } else { ([s * 0.62, 0.1, 0.7], [s * 0.8, 0.0, 1.95]) };
        o.push(add(h.cone(root, tip, 0.55, cfg.pick(0.26, 0.42) / h.s), 0.1));
        o.push(add(h.sphere([s * 0.5, -0.95, 0.3], cfg.pick(0.24, 0.32)), 0.03));
        if !cfg.fdm {
            // hollow of the ear, brow of the mask
            o.push(sub(h.cone([s * 0.68, root[1] - 0.42, 0.95], [s * 0.82, tip[1] - 0.3, tip[2] - 0.35], 0.22, 0.1), 0.05));
            o.push(sub(h.tube(&[[s * 0.15, -0.85, 0.75], [s * 0.6, -0.72, 0.85], [s * 1.0, -0.3, 0.5]], &[0.1]), 0.05));
        }
    }
    o
}

/// Leg through four joints with a paw.
pub fn dog_leg(cfg: &Cfg, l: &Local, j: [[f64; 3]; 4], r: [f64; 4]) -> Vec<Op> {
    let q = j[3];
    let mut o = vec![add(union![0.35; l.cone(j[0], j[1], r[0], r[1]), l.cone(j[1], j[2], r[1], r[2]), l.cone(j[2], j[3], r[2], r[3])], 0.25)];
    o.push(add(l.ell([q[0], q[1] - 0.3, 0.42], [0.55, 0.75, 0.42]), 0.12));
    if !cfg.fdm {
        for x in [-0.17, 0.17] {
            o.push(sub(l.cone([q[0] + x, q[1] - 1.08, 0.55], [q[0] + x, q[1] - 0.65, 0.8], 0.07, 0.07), 0.03));
        }
    }
    o
}
