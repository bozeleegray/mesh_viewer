//! Kobold (spear), baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, FORWARD_LOW, Hair, Held, Person, Race, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::KOBOLD,
        dress: Dress::Rags,
        hair: Hair::None,
        arms: [STAFF, FORWARD_LOW],
        held: [Held::Spear, Held::Fist],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
