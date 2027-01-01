//! Bear cub, about 13 mm high when it sits: body, head and forelegs. The hind legs belong to the pose and stay in the model.
//! (Smokehouse, Fish Weir)
use crate::Cfg;
use crate::geom::{V3, v};
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::sdf::{Displace, Op, add, sub};

/// A sitting body with its coat, neck and stub tail. The seat is at z = -1 of the frame.
pub fn cub_body(cfg: &Cfg, k: &Local, seed: u64) -> Vec<Op> {
    let n = Noise3::new(1.0, seed);
    let amp = cfg.pick(0.18, 0.1);
    let coat = move |p: V3| amp * n.at(v(1.7 * p[0], 1.7 * p[1], 0.5 * p[2]));
    vec![
        add(Displace(k.ell([0.0, 0.0, 2.0], [3.6, 3.4, 3.0]), coat.clone(), 0.2), 0.0),
        add(Displace(k.ell([0.0, -0.3, 3.8], [2.9, 2.7, 2.7]), coat.clone(), 0.2), 0.8),
        add(Displace(k.cone([0.0, -0.2, 4.6], [0.0, -0.5, 6.9], 2.3, 1.95), coat.clone(), 0.2), 0.7),
        add(Displace(k.cone([0.0, -0.5, 7.0], [0.0, -0.8, 8.8], 1.65, 1.45), coat, 0.2), 0.6),
        add(k.sphere([0.0, 3.4, 2.3], 0.85), 0.3),
    ]
}

/// Head of a cub, face toward -y: round ears, short muzzle; `content` shuts the eyes and the mouth, or else it calls out.
pub fn cub_head(cfg: &Cfg, h: &Local, content: bool) -> Vec<Op> {
    let g = cfg.pick(0.16, 0.24);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [2.05, 1.95, 1.8]), 0.4),
        add(h.cone([0.0, -1.2, -0.35], [0.0, -2.6, -0.55], 1.15, 0.85), 0.3),
        add(h.ell([0.0, -3.35, -0.25], [0.52, 0.36, 0.4]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.05 * s, -0.5, -0.6], [0.9, 1.0, 0.85]), 0.25));
        o.push(add(h.ell([1.5 * s, 0.3, 1.5], [0.7, cfg.pick(0.45, 0.55), 0.7]), 0.12));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.55 * s, -0.25, 1.65], 0.36), 0.05));
        }
        if content {
            o.push(sub(h.vine(&[[0.45 * s, -1.86, 0.35], [0.85 * s, -1.68, 0.62], [1.25 * s, -1.5, 0.35]], &[g; 3]), 0.03));
        } else {
            o.push(add(h.sphere([0.85 * s, -1.5, 0.5], cfg.pick(0.38, 0.45)), 0.03));
            // brow, raised in the middle
            o.push(add(h.cone([0.4 * s, -1.6, 1.15], [1.2 * s, -1.25, 0.85], 0.3, 0.3), 0.1));
        }
    }
    if content {
        let smile = [[-0.95, -1.9, -0.95], [-0.6, -2.9, -1.0], [0.0, -3.3, -0.95], [0.6, -2.9, -1.0], [0.95, -1.9, -0.95]];
        o.push(sub(h.vine(&smile, &[g; 5]), 0.04));
    } else {
        o.push(sub(h.ell([0.0, -3.0, -1.2], [0.52, 0.65, 0.42]), 0.05));
    }
    o
}

/// Foreleg of a cub with the toes of its paw; the toes lie toward `front`.
pub fn cub_arm(cfg: &Cfg, k: &Local, [shoulder, elbow, paw]: [[f64; 3]; 3], front: [f64; 3]) -> Vec<Op> {
    let mut o = vec![
        add(k.cone(shoulder, elbow, 1.3, 1.0), 0.4),
        add(k.cone(elbow, paw, 1.0, 0.8), 0.25),
        add(k.sphere(paw, 0.95), 0.2),
    ];
    let (f, side) = (V3(front).unit(), V3(front).cross(v(0.3, 0.2, 1.0)).unit());
    for d in [-0.55, 0.0, 0.55] {
        o.push(add(k.sphere((V3(paw) + f * 0.75 + side * d).0, cfg.pick(0.36, 0.42)), 0.06));
    }
    o
}
