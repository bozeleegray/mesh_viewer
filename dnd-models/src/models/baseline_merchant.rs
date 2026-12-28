//! Merchant, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, HIP, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::HALFLING,
        hat: Hat::Cap,
        arms: [CHEST, HIP],
        held: [Held::Purse, Held::Fist],
        belly: true,
        backpack: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
