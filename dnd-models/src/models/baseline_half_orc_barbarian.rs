//! Half-Orc Barbarian, baseline figure (`catalog.py`).
use crate::geom::v;
use crate::kits::humanoid::{Dress, HIP, Hair, Held, OUTWARD, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::HALF_ORC,
        dress: Dress::Loincloth,
        hair: Hair::Mohawk,
        arms: [OUTWARD, HIP],
        held: [Held::GreatAxe, Held::Fist],
        aim: Some(v(-0.12, 0.12, 1.0)),
        arm_bulk: 1.25,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
