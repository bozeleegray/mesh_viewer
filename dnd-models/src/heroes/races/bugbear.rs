//! Bugbear: big, hairy goblinoids: tall, long-armed and stooped, with a bearish head (a heavy brow ridge, a broad muzzle
//! with a big nose, small eyes, big rounded ears) and claws.
use super::beast;
use super::beasthead::fixed_skull;
use crate::Cfg;
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::monster::bugbear;
use crate::sdf::{Local, Op};

const BODY: Body =
    Body { scale: 1.12, head_scale: 1.1, bulk: 1.15, chest_mul: 1.1, arm_mul: 1.12, hand_mul: 1.12, span_mul: 1.04, ..Body::HUMAN };

pub const RACE: Race = Race {
    body: BODY,
    flags: &["muzzle"],
    headgear: &["skullcap", "circlet", "goggles", "none"],
    skull: fixed_skull(&BODY, bugbear::CRANIUM, [0.0, 0.1, -0.1]),
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.5);
        Ok(())
    },
    ..Race::new("bugbear", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = Local { c: hero.ph(v(0.0, 0.1, -0.1)), r: hero.rh, s: 1.0 };
        let mut head = bugbear::head_ops(cfg, l.c, l.r);
        head.det.extend(head.ears);
        (head.body, head.det, l)
    }
}
