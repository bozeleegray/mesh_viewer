//! Rustic Town Palisade (#166, set #146): Palisade Segment, straight (`rustic_palisade_straight`, 2x1).
//!
//! A straight run of overlapping sharpened logs on a packed-earth slab, with a fire-step board along the inside
//! and four stakes braced to it on the inner side. Frame: the wall runs along x, the outside is -Y.
use crate::geom::v;
use crate::kits::palisade::{strip, wall_run, Run, BASE};
use crate::kits::village::{bx, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1661);
    let z0 = BASE;
    let mut parts: Vec<Manifold> = strip(cfg, -25.3, 25.3, -11.7, 11.7, &mut rng, &[]);
    parts.extend(wall_run(cfg, 'x', -23.7, 23.7, 0.0, z0 - 0.2, 30.2, &mut rng, Run::default()));
    parts.push(bx(-24.0, 24.0, 2.4, 6.4, z0 + 12.0, z0 + 13.4));
    for x in [-20.0, -7.0, 7.0, 20.0] {
        parts.push(rod(v(x, 5.6, z0 - 0.2), v(x, 5.6, z0 + 12.2), 0.9, cfg.seg(24)));
    }
    for x in [-12.0, 12.0] {
        parts.push(rod(v(x, 9.5, z0 - 0.2), v(x, 1.8, z0 + 20.0), 0.9, cfg.seg(24)));
    }
    Ok(Built { pieces: vec![("segment", union(&parts))], info: Vec::new() })
}
