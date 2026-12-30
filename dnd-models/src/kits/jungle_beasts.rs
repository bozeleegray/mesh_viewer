//! Heads of the jungle animals that several buildings share. Each takes a frame with its origin in the skull and the face
//! toward -Y.
use crate::Cfg;
use crate::geom::rot;
use crate::kits::place::Local;
use crate::sdf::{Op, add, sub};

/// Head of a capuchin monkey: dark cap in relief, pale face. The mouth is wide open (`shout`) or shows clenched teeth. From
/// `jungle_canoe_landing`.
pub fn monkey_head(cfg: &Cfg, h: &Local, shout: bool) -> Vec<Op> {
    let mouth = if shout {
        sub(h.ell([0.0, -1.95, -0.85], [0.42, 0.6, 0.34]), 0.05)
    } else {
        let r = cfg.pick(0.13, 0.2);
        sub(h.vine(&[[-0.72, -1.5, -0.7], [-0.4, -1.95, -0.88], [0.4, -1.95, -0.88], [0.72, -1.5, -0.7]], &[r; 4]), 0.03)
    };
    let mut o = Vec::new();
    o.extend([
        add(h.ell([0.0, 0.1, 0.1], [1.45, 1.5, 1.4]), 0.15),
        add(h.ell([0.0, -1.2, -0.55], [0.85, 0.85, 0.75]), 0.15),
        add(h.ell([0.0, -0.95, -1.15], [0.65, 0.75, 0.45]), 0.12),
        mouth,
        add(h.ell([0.0, 0.05, 1.15], [1.05, 1.2, 0.5]), 0.08),
        add(h.cone([0.0, -0.9, 1.05], [0.0, -1.3, 0.55], 0.4, cfg.pick(0.3, 0.5)), 0.1),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.5 * s, 0.2, 0.05], [cfg.pick(0.36, 0.5), 0.55, 0.65]), 0.08));
        o.push(add(h.sphere([0.52 * s, -1.28, 0.2], cfg.pick(0.27, 0.36)), 0.03));
        if !cfg.fdm {
            o.push(sub(h.ell([0.2 * s, -2.05, -0.3], [0.1, 0.15, 0.09]), 0.03));
        }
    }
    o
}

/// Head of a sloth: round and flat-faced, smiling, or asleep with its mouth open. From `jungle_sun_altar`.
pub fn sloth_head(cfg: &Cfg, h: &Local, asleep: bool) -> Vec<Op> {
    let mut o = Vec::new();
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.95, 1.7, 1.75]), 0.3));
    o.push(add(h.ell([0.0, -1.15, -0.35], [1.15, 0.75, 0.85]), 0.25)); // muzzle
    o.push(add(h.ell([0.0, -1.85, -0.05], [cfg.pick(0.45, 0.55), 0.35, cfg.pick(0.32, 0.45)]), 0.05)); // nose
    for s in [-1.0, 1.0] {
        // the dark stripe through the eye, drooping outward, and the eye in it
        o.push(add(h.ell_r([0.92 * s, -1.2, 0.18], [0.75, 0.38, 0.42], rot(0.0, 22.0 * s, 28.0 * s)), 0.05));
        if !cfg.fdm && asleep {
            // closed lid
            let path = [[0.45 * s, -1.62, 0.3], [0.8 * s, -1.6, 0.08], [1.15 * s, -1.42, 0.2]];
            o.push(sub(h.vine(&path, &[0.13; 3]), 0.02));
        } else if !cfg.fdm {
            o.push(sub(h.sphere([0.78 * s, -1.62, 0.22], 0.2), 0.02));
            // the smile
            let path = [[0.0, -1.9, -0.62], [0.5 * s, -1.82, -0.6], [0.85 * s, -1.68, -0.35], [1.15 * s, -1.46, -0.05]];
            o.push(sub(h.vine(&path, &[0.13, 0.13, 0.12, 0.1]), 0.02));
        }
    }
    if asleep {
        o.push(sub(h.ell([0.0, -1.95, -0.78], [0.45, 0.55, 0.32]), 0.05)); // it snores
    }
    // tuft of the crown
    for (x, l) in [(-0.55, 0.45), (0.0, 0.7), (0.55, 0.45)] {
        let r = cfg.pick(0.35, 0.5);
        o.push(add(h.cone([x, 0.0, 1.4], [1.3 * x, -0.35, 1.6 + l], r, 0.8 * r), 0.12));
    }
    o
}
