//! Halfling Rogue, baseline figure (`catalog.py`).
use crate::kits::held::Blade;
use crate::kits::humanoid::{Dress, FORWARD, FORWARD_LOW, Hair, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::HALFLING,
        dress: Dress::Leather,
        hat: Hat::Hood,
        hair: Hair::None,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::Weapon(Blade::Dagger); 2],
        cloak: true,
        pouches: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
