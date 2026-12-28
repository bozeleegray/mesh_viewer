//! Town Guard (spear), baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, FORWARD_LOW, Hair, Hat, Held, Person, STAFF, Tabard, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Mail,
        hat: Hat::Helm,
        hair: Hair::None,
        arms: [STAFF, FORWARD_LOW],
        held: [Held::Spear, Held::RoundShield],
        tabard: Tabard::Plain,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
