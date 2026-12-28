//! Half-Elf Sorcerer, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, FORWARD_LOW, Hair, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::HALF_ELF,
        dress: Dress::Robe,
        hair: Hair::Long,
        arms: [[25.0, 35.0, 100.0, -15.0], FORWARD_LOW],
        held: [Held::Lightning(10.0), Held::Wand],
        bust: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
