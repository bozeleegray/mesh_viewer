//! Blacksmith, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, HIP, Hair, Held, OUTWARD, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::DWARF,
        hair: Hair::None,
        beard: Beard::Plaits,
        arms: [OUTWARD, HIP],
        held: [Held::SmithHammer, Held::Fist],
        arm_bulk: 1.2,
        apron: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
