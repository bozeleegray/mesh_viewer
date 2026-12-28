//! Town Guard (halberd), baseline figure (`catalog.py`).
use crate::kits::humanoid::{DOWN, Dress, Hair, Hat, Held, Person, STAFF, Tabard, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Mail,
        hat: Hat::ClosedHelm,
        hair: Hair::None,
        arms: [STAFF, DOWN],
        held: [Held::Halberd, Held::Open],
        tabard: Tabard::Plain,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
