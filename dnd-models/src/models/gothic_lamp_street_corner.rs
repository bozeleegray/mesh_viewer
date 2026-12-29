//! Haunted Gothic Town (#141), batch 6: Lamplit Street, corner (#158), 1x1: the outside of a bend. The footpath runs along
//! the back and right edges; a crow sits on the lamp. Joins `gothic_lamp_street` on the left and, turned by a quarter,
//! at the front.
//!
//! Units mm, Z up, front = -Y. One piece.
use crate::kits::gothic::ZG;
use crate::kits::gothic_outskirts::{LAMP, Turn, street, street_lamp};
use crate::kits::underdark::filled;
use crate::kits::village::union;
use crate::kits::village_props::crow;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let tile = street(cfg, Turn::Outer, &mut Rng::new(1581), &[[-5.0, -6.0, 2.8]], 4, None);
    // it looks along the street, its tail over the corner
    let lamp = union(&[street_lamp(cfg, false), crow(cfg, 0.0, 0.0, LAMP, -135.0)]);
    filled(vec![("corner", union(&[tile, lamp.rotate(1.5, -1.5, 0.0).translate(10.0, 10.0, ZG)]))])
}
