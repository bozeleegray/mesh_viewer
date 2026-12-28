//! Duskling: nomadic fey of the forests, of Feywild descent: human-height and lithe, with pointed ears and
//! long hair; the face fine-boned with large eyes.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Ellipsoid, Local, Op, add};

pub const RACE: Race = Race {
    body: Body { scale: 1.03, head_scale: 1.1, bulk: 0.93, leg_mul: 1.03, chest_mul: 0.94, ..Body::HUMAN },
    flags: &["ears_through_hood"],
    ..Race::new("duskling", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 0.86, 0.0, false, 56, (2.0, 2.9), 23);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        for sx in [-1.0, 1.0] {
            hd.push(add(e(v(sx * 0.64, -1.94, -0.02), v(0.38, 0.3, 0.35)), 0.05)); // large eyes
        }
        if !["helm"].contains(&cover) && !(cover == "hood" && hero.class.key != "rogue") {
            hd.extend(variants_race::pointed_ear_ops(cfg, hero, p, 1.15, 0.75, 0.5, 0.5));
        }
        (hb, hd, p)
    }
}
