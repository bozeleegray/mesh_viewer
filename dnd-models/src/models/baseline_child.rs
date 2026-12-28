//! Village Child, baseline figure (`catalog.py`).
use crate::kits::humanoid::{DOWN, Hair, Held, OUTWARD, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::CHILD,
        hair: Hair::Wild,
        arms: [OUTWARD, DOWN],
        held: [Held::Fist, Held::Open],
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
