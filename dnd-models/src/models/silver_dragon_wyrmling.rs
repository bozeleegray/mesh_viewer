//! Silver Dragon Wyrmling: a color of `kits::true_dragon`.
use crate::kits::{dragon_heads::Color, true_dragon};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    true_dragon::wyrmling(cfg, Color::Silver, 7510)
}
