//! Tabaxi Storm Cleric (hammer & shield), baseline figure (`catalog.py`).
use crate::geom::v;
use crate::kits::humanoid::{Dress, FORWARD_LOW, Hair, Held, Person, Race, Tabard, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::TABAXI,
        dress: Dress::ScaleMail,
        hair: Hair::None,
        arms: [[48.0, 22.0, 98.0, 10.0], FORWARD_LOW],
        held: [Held::Warhammer, Held::StormShield],
        aim: Some(v(0.1, -0.18, 1.0)),
        tabard: Tabard::Storm,
        symbol: Some(20.2),
        weight: 1.0,
        stride: 1.6,
        head_turn: -8.0,
        wind: 2.6,
        toe_claws: true,
        cloak: true,
        bolts: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
