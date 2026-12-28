//! Ogre, baseline figure (`creatures.py`): Large, in a loincloth, a great club in the right hand, the left on the hip.
use crate::geom::v;
use crate::kits::baseline::without_base;
use crate::kits::humanoid::{Dress, Person, person};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        build: [1.75, 1.55, 1.45],
        orc: true,
        wild_hair: true,
        belly: true,
        rotten: false,
        dress: Dress::Loincloth,
        stance: 1.2,
        arms: [[25.0, 42.0, 100.0, -15.0], [-22.0, 55.0, 88.0, -63.0]],
        open_hands: false,
        club: Some(v(0.2, -0.3, 1.0)),
        head_forward: 0.0,
        head_tilt: 0.0,
    };
    without_base(person(cfg, &who, true)?)
}
