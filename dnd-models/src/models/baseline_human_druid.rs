//! Human Druid, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, Dress, Hair, Held, Person, STAFF, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Robe,
        hair: Hair::Plaits,
        arms: [STAFF, CHEST],
        held: [Held::DruidStaff, Held::Fist],
        bust: true,
        necklace: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
