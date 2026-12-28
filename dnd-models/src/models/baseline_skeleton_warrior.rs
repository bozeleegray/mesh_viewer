//! Skeleton Warrior, baseline figure (`creatures.py`), with sword and round shield.
use crate::geom::v;
use crate::kits::baseline::without_base;
use crate::kits::skull::{HANDS, round_shield, skeleton, sword};
use crate::kits::village::union;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let sword = sword(cfg, HANDS[0], v(0.0, -0.4, 1.0))?;
    without_base(union(&[skeleton(cfg)?, sword, round_shield(cfg, HANDS[1], 1.0)?]))
}
