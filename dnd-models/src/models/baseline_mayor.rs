//! Mayor, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, CHEST, HIP, Hat, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        hat: Hat::Cap,
        beard: Beard::Short,
        arms: [CHEST, HIP],
        held: [Held::Purse, Held::Fist],
        belly: true,
        cloak: true,
        necklace: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
