//! Guard Captain, baseline figure (`catalog.py`).
use crate::kits::held::Blade;
use crate::kits::humanoid::{Beard, Dress, FORWARD, HIP, Hair, Hat, Held, Person, figure};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let who = Person {
        dress: Dress::Mail,
        hat: Hat::Helm,
        hair: Hair::None,
        beard: Beard::Short,
        arms: [FORWARD, HIP],
        held: [Held::Weapon(Blade::Longsword), Held::Fist],
        helm_crest: true,
        cloak: true,
        ..Person::PLAIN
    };
    figure(cfg, &who)
}
