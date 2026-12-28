//! Farmer, baseline figure (`catalog.py`).
use crate::kits::humanoid::{DOWN, Hat, Held, Person, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        hat: Hat::Straw,
        arms: [STAFF, DOWN],
        held: [Held::Pitchfork, Held::Open],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
