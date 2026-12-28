//! Goblin Boss, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, FORWARD_LOW, Hair, Hat, Held, OUTWARD, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::GOBLIN,
        size: 1.1,
        dress: Dress::Mail,
        hat: Hat::Helm,
        hair: Hair::None,
        arms: [OUTWARD, FORWARD_LOW],
        held: [Held::Scimitar, Held::RoundShield],
        helm_horns: true,
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
