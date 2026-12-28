//! Dwarf Fighter, baseline figure (`catalog.py`).
use crate::geom::v;
use crate::kits::humanoid::{Beard, Dress, FORWARD_LOW, Hair, Hat, Held, OUTWARD, Person, Race, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        race: Race::DWARF,
        dress: Dress::Mail,
        hat: Hat::Helm,
        hair: Hair::None,
        beard: Beard::Long,
        arms: [OUTWARD, FORWARD_LOW],
        held: [Held::Axe, Held::RoundShield],
        aim: Some(v(-0.05, 0.05, 1.0)),
        helm_crest: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
