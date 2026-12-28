//! Herbalist, baseline figure (`catalog.py`).
use crate::kits::humanoid::{CHEST, DOWN, Dress, Hair, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::GNOME,
        dress: Dress::Gown,
        hat: Hat::Kerchief,
        hair: Hair::Bun,
        arms: [DOWN, CHEST],
        held: [Held::Basket, Held::Fist],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
