//! Fire Genasi: born of the Elemental Plane of Fire: human proportions, sharp features, hair of living flame
//! (twisting tongues rising from the scalp, tallest at the crown) and fine ember cracks over the skin of the
//! head.
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elemental as elemental_race;
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.12, bulk: 0.98, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("fire_genasi", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        human_race::natural_head(cfg, hero, cover, 0.92, 0.1, true, 0, (1.4, 2.2), 33)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        elemental_race::crack_texture(cfg, f, hero, elemental_race::head_zone(hero, 2.6), hero.seed + 6, 0.05, 0.35);
        elemental_race::flame_crown(cfg, f, hero, p, 11, FLAME_H, hero.seed, 1.0);
        Ok(())
    }
}

pub const FLAME_H: f64 = 2.6;
