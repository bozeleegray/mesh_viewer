//! Ghost, baseline figure (`creatures.py`): a hooded skull over a body that tapers into a twisted wisp, arms reaching
//! forward.
use crate::geom::{V3, linspace, v};
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::skull::skull;
use crate::kits::village::{at, hull, union};
use crate::{Built, Cfg, Manifold, Result};

/// The lower body, rising from a twisting point on the base, with two side wisps.
fn tail(k: &Shapes) -> Vec<Manifold> {
    let rings: Vec<Manifold> = linspace(0.0, 1.0, 7)
        .map(|t| {
            let r = 0.9 + t * 3.2;
            k.ell(v(1.6 * (t * 4.0).sin(), 1.2 * (t * 3.0).cos() + 0.8, 1.0 + t * 13.0), v(r, r * 0.8, 1.2))
        })
        .collect();
    let mut p: Vec<Manifold> = rings.windows(2).map(hull).collect();
    p.push(k.chain(&[v(0.0, 1.2, 8.0), v(3.4, 3.4, 5.0), v(5.0, 5.4, 1.0)], &[1.0, 0.6, 0.3]));
    p.push(k.chain(&[v(-0.6, 1.6, 9.0), v(-3.8, 3.8, 6.0), v(-5.0, 3.0, 2.4)], &[1.0, 0.6, 0.3]));
    p
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let mut p = tail(&k);
    p.push(k.body(v(0.0, 0.0, 14.0), v(3.2, 2.3, 2.2), v(0.0, 0.1, 20.0), v(3.9, 2.5, 2.4)));
    for s in SIDES {
        let (shoulder, elbow, hand) = (v(s * 3.8, 0.2, 21.0), v(s * 5.0, -3.6, 19.6), v(s * 3.6, -8.2, 19.8));
        p.extend([k.cap(shoulder, elbow, 1.4, 1.3), k.cap(elbow, hand, 1.3, 1.5), k.ball(hand, 0.9)]);
        p.extend([-0.7, 0.0, 0.7].map(|dx| k.cap(hand, hand + v(s * dx, -1.8, -0.6), 0.35, 0.12)));
        // hanging sleeve
        let drop: [V3; 2] = [elbow + v(0.0, 0.4, -0.6), elbow + v(s * 0.6, 1.4, -5.0)];
        p.push(hull(&[k.ball(drop[0], 1.2), k.dot(drop[1], 0.3, 8)]));
    }
    p.push(at(&skull(cfg, true, 1.15)?, v(0.0, -0.4, 26.0)));
    without_base(union(&p))
}
