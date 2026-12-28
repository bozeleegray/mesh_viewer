//! Tiefling Warlock, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, Dress, Hair, Held, OUTWARD, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::TIEFLING,
        dress: Dress::Leather,
        hair: Hair::Long,
        arms: [OUTWARD, CHEST],
        held: [Held::Orb, Held::Book],
        horns: true,
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
