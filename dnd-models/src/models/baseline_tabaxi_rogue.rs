//! Tabaxi Rogue, baseline figure (`catalog.py`).
use crate::kits::held::Blade;
use crate::kits::humanoid::{Dress, FORWARD, FORWARD_LOW, Hair, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::TABAXI,
        dress: Dress::Leather,
        hat: Hat::Bandana,
        hair: Hair::None,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::Scimitar, Held::Weapon(Blade::Dagger)],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
