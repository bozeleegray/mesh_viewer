//! Headgear on the skull of any race (once `dnd-minis/src/heroes/headgear.py`): the helms, hoods and hats were sized on the
//! human head.
use super::core::Hero;
use crate::geom::v;
use crate::kits::pose::Joints;
use crate::sdf::Local;

/// The joints and the frame of the head, moved and scaled to the race's skull.
pub fn fitted(hero: &Hero, grow: f64) -> (Joints, Local) {
    let (c, r) = hero.race.skull;
    let k = (r[0] / 1.82 + r[1] / 2.2 + r[2] / 2.15) / 3.0 * grow;
    let hs = hero.hs * k;
    let head = hero.ph(c - v(0.0, 0.3, 0.2) * k) + hero.race.skull_lift;
    let crown = head + hero.rh * v(0.0, 0.2, 2.35) * hs;
    (Joints { hs, head, crown, ..hero.j }, Local { c: head, r: hero.rh, s: hs })
}
