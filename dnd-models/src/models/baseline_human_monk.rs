//! Human Monk, baseline figure (`catalog.py`): bald, barefoot, in a gi, fists in guard.
use crate::kits::humanoid::{CHEST, Dress, FORWARD, Hair, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Gi,
        hair: Hair::None,
        arms: [FORWARD, CHEST],
        held: [Held::Fist; 2],
        stance: 1.3,
        barefoot: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
