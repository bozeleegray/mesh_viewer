//! Old Wizard, baseline figure (`catalog.py`).
use crate::kits::humanoid::{Beard, CHEST, Dress, Hat, Held, Person, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Robe,
        hat: Hat::Wizard,
        beard: Beard::Long,
        arms: [STAFF, CHEST],
        held: [Held::Staff, Held::Book],
        hunch: 0.4,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
