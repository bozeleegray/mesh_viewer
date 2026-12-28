//! Kobold (dagger), baseline figure (`catalog.py`).
use crate::kits::held::Blade;
use crate::kits::humanoid::{Dress, FORWARD, FORWARD_LOW, Hair, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::KOBOLD,
        dress: Dress::Loincloth,
        hair: Hair::None,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::Weapon(Blade::Dagger); 2],
        barefoot: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
