//! Village Priestess, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, Dress, Hat, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Robe,
        hat: Hat::Kerchief,
        arms: [CHEST; 2],
        held: [Held::Book, Held::Fist],
        symbol: Some(18.0),
        bust: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
