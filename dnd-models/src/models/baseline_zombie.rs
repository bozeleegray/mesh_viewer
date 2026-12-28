//! Zombie, baseline figure (`creatures.py`): in rags, arms stretched out, head hanging to the front.
use crate::kits::baseline::without_base;
use crate::kits::humanoid::{Dress, Person, person};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        build: [1.0, 0.98, 1.0],
        orc: false,
        wild_hair: true,
        belly: false,
        rotten: true,
        dress: Dress::Rags,
        stance: 1.0,
        arms: [[42.0, -4.0, 52.0, 0.0]; 2],
        open_hands: true,
        club: None,
        head_forward: 1.2,
        head_tilt: 12.0,
    };
    without_base(person(cfg, &who, false)?)
}
