//! Dwarf Cleric, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, Dress, FORWARD, FORWARD_LOW, Hair, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::DWARF,
        dress: Dress::Mail,
        hat: Hat::Helm,
        hair: Hair::None,
        beard: Beard::Plaits,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::Mace, Held::HeaterShield],
        symbol: Some(18.0),
        helm_horns: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
