//! Human Fighter, baseline figure (`catalog.py`).
use crate::kits::held::Blade;
use crate::kits::humanoid::{Dress, FORWARD, FORWARD_LOW, Hair, Hat, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Mail,
        hat: Hat::Helm,
        hair: Hair::None,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::Weapon(Blade::Sword), Held::RoundShield],
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
