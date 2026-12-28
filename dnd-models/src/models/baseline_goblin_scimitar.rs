//! Goblin (scimitar), baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, FORWARD, FORWARD_LOW, Hair, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::GOBLIN,
        dress: Dress::Leather,
        hair: Hair::None,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::Scimitar, Held::RoundShield],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
