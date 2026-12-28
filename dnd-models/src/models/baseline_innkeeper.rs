//! Innkeeper, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, CHEST, HIP, Hair, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        hair: Hair::None,
        beard: Beard::Short,
        arms: [CHEST, HIP],
        held: [Held::Tankard, Held::Fist],
        belly: true,
        apron: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
