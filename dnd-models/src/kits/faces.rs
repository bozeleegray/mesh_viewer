//! A woman's face for Rust figures (Dairymaid, Toll Collector; no Python original), and the pointed ears of elves and
//! tieflings.
use crate::geom::linspace;
use crate::kits::folk::Local;
use crate::sdf::{add, sub, Op};
use crate::Cfg;
use std::f64::consts::PI;

/// What makes one face differ from another. The lengths are those of the head's frame.
pub struct Woman {
    /// Where the pupils point: toward her left, and up; 0.2 at most.
    pub look: (f64, f64),
    /// How high the right and the left eyebrow are drawn (0 to 0.3).
    pub brows: [f64; 2],
    /// Length of the nose (0.45 is small) and radius of its tip.
    pub nose: (f64, f64),
    /// Width of jaw and cheeks, 1 for a human.
    pub broad: f64,
    /// Line of the mouth, from her right to her left.
    pub mouth: [[f64; 3]; 4],
}

/// Skull, face and hair parted in the middle, in the frame of the head (as in `folk::face`, the origin between the ears).
pub fn woman(cfg: &Cfg, l: &Local, w: &Woman) -> Vec<Op> {
    let b = w.broad;
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.78, 2.12, 2.1]), 0.2),
        add(l.ell([0.0, -0.72, -0.75], [1.45 * b, 1.35, 1.55]), 0.6),
        add(l.sphere([0.0, -1.56, -1.95], 0.44 * b), 0.45),
    ];
    for (s, lift) in [(-1.0, w.brows[0]), (1.0, w.brows[1])] {
        o.push(add(l.sphere([s * 0.94 * b, -1.46, -0.74], 0.55 * b), 0.35));
        o.push(sub(l.ell([s * 0.68, -2.2, 0.04], [0.5, 0.36, 0.36]), 0.2));
        o.push(add(l.ell([s * 0.68, -1.74, 0.03], [0.43, 0.32, 0.37]), 0.04));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.68 + w.look.0, -2.08, 0.02 + w.look.1], 0.16), 0.02));
            for (h, r) in [(0.35, 0.13), (-0.32, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7)
                    .map(|a: f64| {
                        let (n, c) = a.to_radians().sin_cos();
                        [s * (0.68 + 0.46 * n), -2.0 + 0.2 * n.abs(), 0.03 + h * c]
                    })
                    .collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
            let brow: Vec<[f64; 3]> = linspace(0.25, 1.2, 6)
                .map(|x: f64| [s * x, -2.0 + 0.27 * x * x, 0.52 + 0.7 * lift + (0.1 + 0.6 * lift) * (PI * x / 1.3).sin()])
                .collect();
            o.push(add(l.tube(&brow, &[0.11, 0.13, 0.09]), 0.08));
        }
        o.push(add(l.sphere([s * (0.02 + 0.7 * w.nose.1), -2.17, -0.66], 0.76 * w.nose.1), 0.1)); // nostril
        let wave = [[0.0, -1.5, 1.72], [s * 0.85, -1.62, 1.35], [s * 1.5, -1.2, 0.55], [s * 1.72, -0.6, -0.5], [s * 1.55, 0.3, -1.4]];
        o.push(add(l.tube(&wave, &[cfg.pick(0.34, 0.45), 0.46, 0.5, 0.45]), 0.15));
        if !cfg.fdm {
            let comb = wave.map(|p| [p[0] * 1.12, p[1] - 0.36, p[2] + 0.18]);
            o.push(sub(l.tube(&comb, &[0.1]), 0.04));
        }
    }
    let tip = -1.89 - w.nose.0;
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, tip, -0.54], 0.76 * w.nose.1, 0.84 * w.nose.1), 0.16));
    o.push(add(l.sphere([0.0, tip - 0.02, -0.56], w.nose.1), 0.1));
    o.push(add(l.ell([0.0, -1.87, -1.2], [0.5, 0.24, 0.14]), 0.08));
    o.push(add(l.ell([0.0, -1.84, -1.48], [0.42, 0.26, 0.17]), 0.08));
    o.push(sub(l.tube(&w.mouth, &[cfg.pick(0.08, 0.13)]), 0.03));
    o.push(add(l.ell([0.0, 0.8, 0.0], [1.95, 1.75, 2.0]), 0.2)); // hair at the back
    o
}

/// Two pointed ears for the heads of `folk::face` and `woman`: how far they stand out to the side, back and up from the root.
pub fn pointed_ears(cfg: &Cfg, l: &Local, tip: [f64; 3]) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let root = [s * 1.8, 0.1, -0.15];
        let q = |t: f64| [root[0] + s * tip[0] * t, root[1] + tip[1] * t, root[2] + tip[2] * t];
        o.push(add(l.tube(&[root, q(0.45), q(1.0)], &[0.52, 0.46, cfg.pick(0.24, 0.42)]), 0.12));
        if !cfg.fdm {
            // hollow of the ear, open to the front
            let hollow = [0.12, 0.45, 0.75].map(|t| { let p = q(t); [p[0] + s * 0.12, p[1] - 0.5 + 0.12 * t, p[2]] });
            o.push(sub(l.tube(&hollow, &[0.22, 0.2, 0.1]), 0.06));
        }
    }
    o
}
