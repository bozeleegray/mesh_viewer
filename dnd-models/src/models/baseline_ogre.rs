//! Ogre, baseline figure (`creatures.py`): Large, in a loincloth, a great club in the right hand, the left on the hip.
use crate::geom::v;
use crate::kits::baseline::without_base;
use crate::kits::humanoid::{Dress, Face, HIP, Hair, Held, OUTWARD, Person, Race, person};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race { build: [1.75, 1.55, 1.45], face: Face::Orc, ..Race::HUMAN },
        dress: Dress::Loincloth,
        hair: Hair::Wild,
        arms: [OUTWARD, HIP],
        held: [Held::GreatClub, Held::Fist],
        aim: Some(v(0.2, -0.3, 1.0)),
        stance: 1.2,
        barefoot: true,
        belly: true,
        ..Person::PLAIN
    };
    without_base(person(cfg, &who, true)?)
}
