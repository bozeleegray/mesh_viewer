//! Helpers of the carpenter's yard (`village/carpenter.py`) that the Rustic palisade uses: a scaled sphere, and the
//! packed-earth top of a base slab.
use crate::geom::{v, V3};
use crate::kits::village::{at, sphere};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// A sphere of radii `r` on the centre `c`, with `seg` segments for resin (`carpenter._ell`).
pub fn ell(cfg: &Cfg, c: V3, r: V3, seg: usize) -> Manifold {
    at(&sphere(1.0, cfg.seg(seg)).scale(r.0[0], r.0[1], r.0[2]), c)
}

/// Packed-earth top: shallow scuffs (returned to cut) and a scatter of pebbles (returned to add). Resin only; FDM
/// gets nothing and draws no random numbers (`carpenter._earth` without holes).
pub fn earth(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> (Vec<Manifold>, Vec<Manifold>) {
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    if cfg.fdm {
        return (cuts, adds);
    }
    for _ in 0..60 {
        let x = rng.uniform(x0 + 1.0, x1 - 1.0);
        let y = rng.uniform(y0 + 1.0, y1 - 1.0);
        if rng.unit() < 0.6 {
            let rx = rng.uniform(0.8, 1.8);
            let ry = rng.uniform(0.6, 1.4);
            cuts.push(ell(cfg, v(x, y, z), v(rx, ry, 0.22), 16));
        } else {
            let rx = rng.uniform(0.4, 0.75);
            let ry = rng.uniform(0.35, 0.6);
            adds.push(ell(cfg, v(x, y, z - 0.1), v(rx, ry, 0.35), 12));
        }
    }
    (cuts, adds)
}
