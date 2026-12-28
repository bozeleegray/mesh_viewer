//! Tabaxi Storm Cleric (calling lightning), baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, Hair, Held, Person, Race, Tabard, UPWARD, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::TABAXI,
        dress: Dress::ScaleMail,
        hair: Hair::None,
        arms: [UPWARD, [38.0, 6.0, 72.0, 22.0]],
        held: [Held::Lightning(9.0), Held::HolySymbol],
        tabard: Tabard::Storm,
        symbol: Some(20.2),
        weight: 1.0,
        fur: 1.4,
        head_tilt: -14.0,
        head_turn: -6.0,
        wind: 0.8,
        updraft: 0.6,
        toe_claws: true,
        mouth_open: true,
        cloak: true,
        bolts: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
