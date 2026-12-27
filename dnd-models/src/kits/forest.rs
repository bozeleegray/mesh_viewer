//! Parts shared by the Forest Village.
use crate::geom::v;
use crate::kits::village::{cone, cyl, rod, sphere, union};
use crate::{Cfg, Manifold};

/// Hanging lantern from the hanging point lz (code block of forest_small.ranger_lookout): cord, body
/// cylinder, top cone and a bottom cone narrowing downwards.
pub fn lantern(cfg: &Cfg, x: f64, y: f64, lz: f64, r: f64, h: f64, cord: f64) -> Manifold {
    union(&[
        rod(v(x, y, lz), v(x, y, lz - cord), cfg.r_haft(0.4), cfg.seg(24)),
        cyl(x, y, lz - cord - h, r, h, cfg.seg(16)),
        cone(x, y, lz - cord - 0.1, r, 0.45, 0.9, cfg.seg(16)),
        cone(x, y, lz - cord - h - 0.6, 0.45, r, 0.65, cfg.seg(16)),
    ])
}

pub fn sack(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(24)).scale(2.0, 1.5, 1.25).translate(x, y, z + 1.0);
    let neck = cyl(x, y, z + 1.9, cfg.r_haft(0.7), 1.2, cfg.seg(16));
    let knot = sphere(0.95, cfg.seg(16)).translate(x, y, z + 3.2);
    union(&[body, neck, knot])
}
