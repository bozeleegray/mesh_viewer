//! Zombie, baseline figure (`creatures.py`): in rags, arms stretched out, head hanging to the front.
use crate::kits::humanoid::{Dress, Hair, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race { build: [1.0, 0.98, 1.0], ..Race::HUMAN },
        dress: Dress::Rags,
        hair: Hair::Wild,
        arms: [[42.0, -4.0, 52.0, 0.0]; 2],
        barefoot: true,
        rotten: true,
        head_forward: 1.2,
        head_tilt: 12.0,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
