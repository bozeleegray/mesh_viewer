//! Hunter, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, DOWN, Dress, FORWARD_LOW, Hair, Hat, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Leather,
        hat: Hat::Hood,
        hair: Hair::None,
        beard: Beard::Short,
        arms: [DOWN, FORWARD_LOW],
        held: [Held::Open, Held::Bow],
        quiver: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
