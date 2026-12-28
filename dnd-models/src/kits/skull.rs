//! Bones of the baseline figures: the skull with or without a hood, the skeleton, and what it holds (`humanoid.py`,
//! `props.py`).
use super::baseline::{SIDES, Shapes};
use super::held;
use super::humanoid::voxel;
use super::humanoid_head::hood;
use super::node::*;
use super::village::{at, diff, union};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

fn skull_node() -> Node {
    let pair = |f: &dyn Fn(f64) -> Node| SIDES.map(f).to_vec();
    let mut p = vec![ellipsoid(v(0.0, 0.1, 0.35), v(2.6, 2.85, 2.8)), ellipsoid(v(0.0, -1.3, -1.35), v(1.9, 1.7, 1.35))];
    p.extend(pair(&|s| ellipsoid(v(s * 1.6, -1.8, -0.6), v(0.6, 0.9, 0.5))));
    let nose = prism(&[[-0.35, 0.0], [0.35, 0.0], [0.0, 0.85]], 2.0, turn(v(1.0, 0.0, 0.0), 90.0), v(0.0, -2.7, -1.35), 0.0);
    let cranium = join(p, 0.5)
        .minus(pair(&|s| ellipsoid(v(s, -2.5, 0.15), v(0.72, 0.85, 0.72))), 0.15)
        .minus(vec![nose], 0.0)
        .minus(pair(&|s| ellipsoid(v(s * 2.35, -0.7, -0.3), v(0.35, 0.9, 0.7))), 0.2);
    let mut jaw = pair(&|s| capsule(v(s * 1.5, -0.6, -2.0), v(0.0, -2.1, -2.75), 0.45, 0.6));
    jaw.extend(pair(&|s| capsule(v(s * 1.6, -0.5, -2.0), v(s * 1.7, -0.3, -0.6), 0.4, 0.35)));
    let mut p = vec![cranium, join(jaw, 0.2)];
    for x in linspace(-0.95, 0.95, 7) {
        let y = -2.35 + 0.25 * (x / 0.95_f64).powi(2);
        p.push(block(v(x, y, -1.95), v(0.12, 0.13, 0.28), 0.06));
        p.push(block(v(x, y + 0.05, -2.45), v(0.12, 0.13, 0.26), 0.06));
    }
    join(p, 0.05)
}

/// Skull at the origin, about 6 mm high, scaled by s. A tiny shift keeps its surface off the faces of other solids.
pub fn skull(cfg: &Cfg, hooded: bool, s: f64) -> Result<Manifold> {
    let mut p = vec![skull_node()];
    if hooded {
        p.push(hood(false));
    }
    let m = join(p, 0.05).solid(cfg, voxel(cfg, false))?;
    Ok(at(&m, v(0.00041, 0.00023, 0.00031)).scale(s, s, s))
}

/// Meshed item at the hand h.
fn held(cfg: &Cfg, n: Node, m: M3, h: V3) -> Result<Manifold> {
    Ok(at(&n.placed(m, h).solid(cfg, voxel(cfg, false))?, v(0.00037, 0.00053, 0.00029)))
}

/// Direction of the forearm for held items.
const FORE: V3 = v(0.0, -1.0, 0.1);

/// Sword held at h along d.
pub fn sword(cfg: &Cfg, h: V3, d: V3) -> Result<Manifold> {
    held(cfg, held::sword(cfg, held::Blade::Sword).0, axes_to(d, FORE), h)
}

/// Bow held upright at h.
pub fn bow(cfg: &Cfg, h: V3) -> Result<Manifold> {
    held(cfg, held::bow(cfg).0, axes_to(UP, FORE), h)
}

/// Round wooden shield in front of the hand h, on side s.
pub fn round_shield(cfg: &Cfg, h: V3, s: f64) -> Result<Manifold> {
    let n = v(s * 0.15, -1.0, 0.0).unit();
    let center = h + n * 2.05 + v(0.0, 0.0, 0.4);
    let back = center - n * 0.3;
    let (elbow, wrist) = (h + v(0.0, 3.0, 1.0), h + v(0.0, 0.8, 0.0));
    let arm = (elbow + wrist) / 2.0;
    let strap = vec![capsule(arm, arm + n * 0.4, 0.9, 0.9), capsule(arm + n * 0.3, back + (arm - h) * 0.8, 0.45, 0.5)];
    let shield = held::round_shield(cfg).placed(M3([UP.cross(n), -n, UP]), center);
    let all = join(vec![shield, capsule(h + n * 0.2, back, 0.5, 0.65), join(strap, 0.0)], 0.0);
    held(cfg, all, M3::ID, V3::default())
}

/// The hands of `skeleton`, right and left.
pub const HANDS: [V3; 2] = [v(-4.6, -4.2, 15.0), v(4.6, -3.6, 13.6)];

/// Standing skeleton with its hands at `HANDS`.
pub fn skeleton(cfg: &Cfg) -> Result<Manifold> {
    let k = Shapes(cfg);
    let bone = 0.85;
    let pelvis = k.ell(v(0.0, 0.0, 13.4), v(2.9, 1.8, 1.5));
    let mut p = vec![
        diff(&pelvis, &[k.ell(v(0.0, -1.6, 13.0), v(1.5, 1.2, 1.3))]),
        k.chain(&[v(0.0, 0.7, 13.6), v(0.0, 1.0, 17.0), v(0.0, 0.6, 21.5), v(0.0, 0.3, 24.0)], &[0.75; 4]), // spine
        k.cap(v(0.0, -1.7, 16.4), v(0.0, -1.8, 20.6), 0.75, 0.75),                                          // sternum
        k.cap(v(-3.9, 0.3, 21.6), v(3.9, 0.3, 21.6), 0.65, 0.65),                                           // collarbones
        at(&skull(cfg, false, 1.1)?, v(0.0, -0.2, 26.4)),
    ];
    // ribs, open at the sternum
    for (i, z) in [16.0, 17.6, 19.2, 20.6].into_iter().enumerate() {
        let w = 3.1 + 0.25 * i as f64;
        let rib: Vec<V3> =
            linspace(0.3, 2.0 * PI - 0.3, 14).map(|t| v(w * t.sin(), 0.05 - 2.0 * t.cos(), z - 0.35 * t.cos())).collect();
        p.push(k.chain(&rib, &[cfg.fdm_min(0.42, 0.56); 14]));
    }
    for (s, hand) in SIDES.into_iter().zip(HANDS) {
        let (hip, knee, ankle) = (v(s * 1.6, 0.0, 12.6), v(s * 1.8, -0.4, 6.6), v(s * 1.9, 0.0, 1.4));
        p.extend([k.cap(hip, knee, bone, bone), k.cap(knee, ankle, bone * 0.9, bone * 0.9)]);
        p.extend([k.ball(knee, 1.2), k.ball(hip, 1.15)]);
        p.push(k.horn(v(s * 1.9, -0.7, 0.8), v(1.0, 1.9, 0.75), ankle, 0.9, 28));
        let (shoulder, elbow) = (v(s * 4.0, 0.3, 21.4), v(s * 5.4, 1.6, 17.0));
        p.extend([k.cap(shoulder, elbow, bone * 0.9, bone * 0.9), k.cap(elbow, hand, bone * 0.8, bone * 0.8)]);
        p.extend([k.ball(elbow, 1.0), k.ball(shoulder, 1.2), k.ball(hand, 0.95)]);
    }
    Ok(union(&p))
}
