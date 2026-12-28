//! Bandit Captain, baseline figure (`catalog.py`).
use crate::kits::held::Blade;
use crate::kits::humanoid::{Beard, Dress, FORWARD_LOW, Hat, Held, OUTWARD, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Leather,
        hat: Hat::Cap,
        beard: Beard::Short,
        arms: [OUTWARD, FORWARD_LOW],
        held: [Held::Scimitar, Held::Weapon(Blade::Dagger)],
        cloak: true,
        pouches: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
