//! Village Elder, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, CHEST, Dress, Hair, Held, Person, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Robe,
        hair: Hair::None,
        beard: Beard::Long,
        arms: [STAFF, CHEST],
        held: [Held::Crook, Held::Fist],
        hunch: 0.6,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
