//! Haunted Gothic Town (#141), batch 6: Lamplit Street, inner corner (#158), 1x1: the inside of a bend. The footpath is only
//! the back left corner, with a stone post against the wheels of the carts. Joins `gothic_lamp_street` on the left and,
//! turned by a quarter, at the back.
//!
//! Units mm, Z up, front = -Y. One piece.
use crate::kits::gothic::ZG;
use crate::kits::gothic_outskirts::{Turn, street};
use crate::kits::underdark::filled;
use crate::kits::village::{cone, cyl, diff, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let tile = street(cfg, Turn::Inner, &mut Rng::new(1582), &[[5.6, -2.0, 3.0]], 5, None);
    filled(vec![("inner", union(&[tile, post(cfg).translate(-10.2, 10.2, ZG)]))])
}

/// Stone post, worn at the height of the hubs, with an iron band.
fn post(cfg: &Cfg) -> Manifold {
    let shaft = union(&[cone(0.0, 0.0, -0.5, 1.6, 1.2, 6.6, cfg.seg(24)), sphere(1.2, 20).translate(0.0, 0.0, 6.0)]);
    union(&[diff(&shaft, &[sphere(1.2, 16).translate(1.5, -1.5, 3.2)]), cyl(0.0, 0.0, 4.6, 1.55, 0.9, 24)])
}
