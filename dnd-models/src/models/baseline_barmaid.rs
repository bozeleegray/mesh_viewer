//! Tavern Server, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, DOWN, Dress, Hair, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Gown,
        hair: Hair::Bun,
        arms: [CHEST, DOWN],
        held: [Held::Tray, Held::Open],
        bust: true,
        apron: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
