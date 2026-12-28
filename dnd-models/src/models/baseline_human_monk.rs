//! Human Monk, baseline figure (`catalog.py`): bald, barefoot, in a gi, fists in guard.
use crate::kits::baseline::without_base;
use crate::kits::humanoid::{Dress, Person, person};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        build: [1.0; 3],
        orc: false,
        wild_hair: false,
        belly: false,
        rotten: false,
        dress: Dress::Gi,
        stance: 1.3,
        arms: [[0.0, 3.0, 78.0, 5.0], [-19.0, -40.0, 111.0, 5.0]],
        open_hands: false,
        club: None,
        head_forward: 0.0,
        head_tilt: 0.0,
    };
    without_base(person(cfg, &who, false)?)
}
