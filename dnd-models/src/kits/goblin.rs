//! Head of a goblin that takes part in another monster's scene: big ears, long nose, a mood on its face.
use crate::geom::{basis, linspace, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::Local;
use crate::sdf::{add, sub, Ellipsoid, Op};
use crate::Cfg;

#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    /// Eyes squeezed shut, teeth clenched.
    Wince,
    /// Eyes wide open, a small round mouth.
    Stare,
}

/// The head faces -Y of k, its middle at the origin, about 4 units wide. `ears`: where the ear tips are, (out, back, up).
pub fn head(cfg: &Cfg, k: &Local, mood: Mood, ears: [f64; 3]) -> Vec<Op> {
    let fat = |r: f64| r.max(cfg.pick(0.0, 0.42));
    let mut o = vec![
        add(k.ell([0.0, 0.25, 0.4], [2.1, 2.15, 1.85]), 0.0),
        add(k.ell([0.0, -0.7, -0.9], [1.65, 1.45, 1.15]), 0.45),
        add(k.ell([0.0, -1.1, -1.8], [1.1, 0.95, 0.65]), 0.35), // chin
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.2 * s, -1.4, -0.45], [0.68, 0.6, 0.5]), 0.25)); // cheek
        let root = [1.75 * s, 0.35, 0.3];
        let (p, q) = (k.p(root[0], root[1], root[2]), k.p(ears[0] * s, ears[1], ears[2]));
        let wide = k.dir(-0.25 * s * ears[2], 0.1, 1.0);
        o.push(add(FlatCone::new(p, q, 1.25 * k.s, cfg.pick(0.32, 0.5), cfg.pick(0.85, 1.1), wide).rounded(0.25), 0.3));
        let hollow = p.lerp(q, 0.36) + k.dir(0.0, -1.0, 0.0) * 0.42;
        o.push(sub(Ellipsoid(hollow, v(0.62, 0.36, 1.5) * k.s, basis(q - p, k.dir(0.0, -1.0, 0.0))), 0.12));
    }
    match mood {
        Mood::Wince => {
            for s in [-1.0, 1.0] {
                // the lids pressed together: two pads with a deep fold between them, crow's feet
                o.push(add(k.ell([0.85 * s, -1.75, 0.55], [0.72, 0.42, 0.42]), 0.1));
                o.push(sub(k.vine(&[[0.3 * s, -2.3, 0.2], [0.9 * s, -2.25, 0.36], [1.65 * s, -1.75, 0.18]], &[0.17, 0.2, 0.15]), 0.05));
                if !cfg.fdm {
                    for z in [0.55, -0.12] {
                        o.push(sub(k.cone([1.45 * s, -1.85, 0.25], [2.0 * s, -1.2, z], 0.13, 0.1), 0.04));
                    }
                }
                o.push(add(k.vine(&[[0.3 * s, -1.95, 1.6], [0.95 * s, -2.0, 1.25], [1.8 * s, -1.3, 0.85]], &[0.3, 0.38, 0.28].map(fat)), 0.12));
            }
            // clenched teeth between drawn lips
            o.push(sub(k.ell([0.0, -2.1, -1.5], [1.3, 0.85, 0.56]), 0.08));
            let n = cfg.choose(6, 4);
            for (x, up) in linspace(-0.85, 0.85, n).flat_map(|x| [(x, true), (x, false)]) {
                if up || !cfg.fdm {
                    let z = if cfg.fdm { -1.5 } else if up { -1.24 } else { -1.76 };
                    let w = cfg.pick(0.155, 0.24);
                    o.push(add(k.cuboid([x, -1.5 + 0.3 * x * x, z], [w, 0.32, cfg.pick(0.23, 0.45)], 0.06), 0.02));
                }
            }
        }
        Mood::Stare => {
            for s in [-1.0, 1.0] {
                o.push(sub(k.ell([0.95 * s, -2.0, 0.55], [0.98, 0.7, 1.0]), 0.12));
                o.push(add(k.sphere([0.95 * s, -1.5, 0.55], 0.92), 0.03));
                o.push(sub(k.sphere([0.85 * s, -2.42, 0.7], cfg.pick(0.27, 0.32)), 0.03));
                o.push(add(k.vine(&[[0.35 * s, -1.6, 1.95], [1.05 * s, -1.45, 1.8], [1.85 * s, -0.9, 1.2]], &[0.26, 0.32, 0.24].map(fat)), 0.12));
            }
            o.push(sub(k.ell([0.0, -2.05, -1.5], [0.5, 0.6, 0.42]), 0.08));
        }
    }
    // nose
    let long = if mood == Mood::Wince { 1.0 } else { 0.6 };
    o.push(add(k.vine(&[[0.0, -1.7, 0.4], [0.0, -1.8 - 0.8 * long, 0.1], [0.0, -1.9 - 1.5 * long, -0.1]], &[0.4, 0.46, 0.42]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.4 * s, -1.75 - 0.7 * long, -0.15], [0.34, 0.42, 0.3], rot(20.0, 0.0, 0.0)), 0.1));
    }
    o
}
