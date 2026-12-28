//! Hobgoblin: disciplined goblinoids of human height, broad in the shoulders: the hobgoblin's head, with a heavy brow, a
//! flat broad nose, a strong jaw with small lower tusks, and pointed ears swept back.
use crate::Cfg;
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::models::hobgoblin;
use crate::sdf::{Local, Op};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.1, bulk: 1.05, chest_mul: 1.05, ..Body::HUMAN },
    ..Race::new("hobgoblin", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (body, mut det, ears) = hobgoblin::head_ops(cfg, &hero.j);
        if !["helm", "hood"].contains(&cover) {
            det.extend(ears);
        }
        (body, det, Local { c: hero.j.head, r: hero.rh, s: hero.hs })
    }
}
