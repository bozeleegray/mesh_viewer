//! Lamplighter, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, HIP, Hat, Held, Person, UPWARD, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        hat: Hat::Cap,
        beard: Beard::Short,
        arms: [UPWARD, HIP],
        held: [Held::Torch, Held::Lantern],
        pouches: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
