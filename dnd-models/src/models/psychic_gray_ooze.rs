//! Psychic Gray Ooze, Medium, 25 mm base: the Gray Ooze's stone-gray slime sheet welling out of a split in the
//! cobbles, rearing a pseudopod whose tip has swollen into a knot of lobes, with rings of psionic force
//! rippling up the column. Its victims are the same: a corroded breastplate and a skull half dissolved in the slick.
//!
//! Variant of the Gray Ooze sculpt (detailed/gray_ooze.py), with the psionic changes below:
//! - Pseudopod tip: a brain-like knot of two lobes and a groove, in place of the plain hooked bulb.
//! - Psionic rings: two flat rings clamped round the column, the ripples of a Psychic Crush.
//! - Slick, body, blisters, craters, breastplate, skull, sword and cobblestone base as the Gray Ooze.
//!
//! Engraved HP 37 (2024 Monster Manual Psychic Gray Ooze, Medium, CR 1, Psychic Crush 3d8 psychic).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::kits::slime;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    slime::gray_ooze(cfg, 2531, true)
}
