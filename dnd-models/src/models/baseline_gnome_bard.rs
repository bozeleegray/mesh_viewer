//! Gnome Bard, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, CHEST, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::GNOME,
        hat: Hat::Cap,
        beard: Beard::Short,
        arms: [CHEST; 2],
        held: [Held::Lute, Held::Fist],
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
