//! Gray Ooze, Medium, 25 mm base: a low, slick sheet of stone-gray slime oozing up out of a split in the
//! cobbles, so like wet rock that only its movement gives it away, rearing one thick pseudopod to strike.
//! A corroded breastplate and a rust-eaten sword lie half dissolved in the slick, pitted through.
//!
//! Detail pass:
//! - Slick: one solid sheet with a rounded, lobed edge that runs down to the stones. The old one was a lens hovering
//!   at plate level, so it broke up into holes between the cobbles.
//! - Body: slow, sagging folds run down the mound and round its foot; the stone crust is kept to patches on top,
//!   as camouflage. Blisters, two burst craters.
//! - Pseudopod: a tapering column with a hooked, bulbous tip, trailing ropes of slime; a second, smaller one is
//!   just rising behind.
//! - Victims: a real breastplate (waisted, keeled, rolled rims, neck and arm openings), eaten into ragged holes and
//!   leaning on the mound; a skull half sunk in the front; a sword stuck upright in the slick, its blade notched.
//!
//! Base (cobblestone): cobbles split by a crack the ooze wells out of, with corroded, pitted cobbles around it.
//!
//! Engraved HP 22 (SRD 5.1 Gray Ooze).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::kits::slime;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    slime::gray_ooze(cfg, 2203, false)
}
