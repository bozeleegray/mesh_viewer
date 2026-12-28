//! Elf Wizard, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, Dress, Hair, Hat, Held, Person, Race, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::ELF,
        dress: Dress::Robe,
        hat: Hat::Wizard,
        hair: Hair::Long,
        arms: [STAFF, CHEST],
        held: [Held::Staff, Held::Orb],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
