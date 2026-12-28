//! Cultist, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, Dress, FORWARD, Hair, Hat, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Robe,
        hat: Hat::Cowl,
        hair: Hair::None,
        arms: [FORWARD, CHEST],
        held: [Held::Sickle, Held::Book],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
