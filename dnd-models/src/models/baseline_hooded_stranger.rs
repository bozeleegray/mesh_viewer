//! Hooded Stranger, baseline figure (`catalog.py`).
use crate::kits::humanoid::{DOWN, Dress, Hair, Hat, Held, Person, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Leather,
        hat: Hat::Cowl,
        hair: Hair::None,
        arms: [STAFF, DOWN],
        held: [Held::Staff, Held::Open],
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
