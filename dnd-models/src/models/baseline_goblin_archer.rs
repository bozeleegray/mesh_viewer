//! Goblin Archer, baseline figure (`catalog.py`).
use crate::kits::humanoid::{DOWN, Dress, FORWARD_LOW, Hair, Hat, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::GOBLIN,
        dress: Dress::Rags,
        hat: Hat::Kerchief,
        hair: Hair::None,
        arms: [DOWN, FORWARD_LOW],
        held: [Held::Open, Held::Bow],
        quiver: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
