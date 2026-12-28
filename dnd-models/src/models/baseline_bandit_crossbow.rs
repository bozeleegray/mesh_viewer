//! Bandit (crossbow), baseline figure (`catalog.py`).
use crate::kits::humanoid::{Dress, Hat, Held, Person, TWO_HANDED, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Leather,
        hat: Hat::Bandana,
        arms: [TWO_HANDED; 2],
        held: [Held::Crossbow, Held::Fist],
        mask: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
