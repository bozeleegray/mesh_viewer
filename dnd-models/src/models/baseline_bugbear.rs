//! Bugbear, baseline figure (`catalog.py`).
use crate::geom::v;
use crate::kits::humanoid::{Dress, Hair, Held, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::BUGBEAR,
        dress: Dress::Leather,
        hair: Hair::None,
        arms: [[5.0, 25.0, 105.0, -10.0], [-5.0, -14.0, 60.0, 13.0]],
        held: [Held::Mace, Held::RoundShield],
        aim: Some(v(0.0, 0.6, 1.0)),
        arm_bulk: 1.3,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
