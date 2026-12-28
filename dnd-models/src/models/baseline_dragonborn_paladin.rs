//! Dragonborn Paladin, baseline figure (`catalog.py`).
use crate::geom::v;
use crate::kits::held::Blade;
use crate::kits::humanoid::{CHEST, Dress, FORWARD_LOW, Hair, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::DRAGONBORN,
        dress: Dress::Mail,
        hair: Hair::None,
        arms: [CHEST, FORWARD_LOW],
        held: [Held::Weapon(Blade::Longsword), Held::HeaterShield],
        aim: Some(v(0.0, -0.1, 1.0)),
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
