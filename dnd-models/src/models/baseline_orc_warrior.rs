//! Orc Warrior, baseline figure (`catalog.py`).
use crate::geom::v;
use crate::kits::humanoid::{Dress, FORWARD, FORWARD_LOW, Hair, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::ORC,
        dress: Dress::Leather,
        hair: Hair::Mohawk,
        arms: [FORWARD, FORWARD_LOW],
        held: [Held::GreatAxe, Held::Fist],
        aim: Some(v(0.0, 0.3, 1.0)),
        arm_bulk: 1.2,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
