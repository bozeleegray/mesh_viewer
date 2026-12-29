//! Haunted Gothic Town (#141), batch 6: Lamplit Street (#158), 2x1, the straight module. Half of a street: cobbles, gutter
//! with a sewer grate, curb and footpath with an iron lamp that has begun to lean; a notice hangs on its post.
//!
//! Units mm, Z up, front = -Y. One piece; the bends are `gothic_lamp_street_corner` and `gothic_lamp_street_inner`.
use crate::kits::gothic::ZG;
use crate::kits::gothic_outskirts::{Turn, street, street_lamp};
use crate::kits::underdark::filled;
use crate::kits::village::{bx, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let tile = street(cfg, Turn::Straight, &mut Rng::new(158), &[[-15.0, -4.6, 3.6], [7.4, -9.0, 2.0]], 7, Some(14.0));
    // between the two squares, so that a 25 mm base has room on each
    let lamp = union(&[street_lamp(cfg, true), notice(cfg)]).rotate(2.0, -1.4, 0.0).translate(0.0, 9.6, ZG);
    filled(vec![("street", union(&[tile, lamp]))])
}

/// A sheet about someone who is missing, nailed to a board on the post: a face, and lines nobody has read.
fn notice(cfg: &Cfg) -> Manifold {
    let (y, z) = (-1.7, 9.0);
    let board = bx(-2.2, 2.2, y, -0.5, z, z + 6.0);
    let g = cfg.pick(0.2, 0.3);
    let mut cuts: Vec<Manifold> = [0.9, 1.8].map(|d| bx(-1.5, 1.5, y - 1.0, y + 0.3, z + d - g, z + d + g)).to_vec();
    cuts.push(&bx(-1.3, 1.3, y - 1.0, y + 0.3, z + 2.7, z + 5.3) - &bx(g * 2.0 - 1.3, 1.3 - g * 2.0, y - 2.0, y + 1.0, z + 2.7 + 2.0 * g, z + 5.3 - 2.0 * g));
    diff(&board, &cuts)
}
