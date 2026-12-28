//! Beggar, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, FORWARD_LOW, Hair, Hat, Held, Person, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Rags,
        hat: Hat::Hood,
        hair: Hair::None,
        arms: [STAFF, FORWARD_LOW],
        held: [Held::Crook, Held::Fist],
        barefoot: true,
        hunch: 0.9,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
