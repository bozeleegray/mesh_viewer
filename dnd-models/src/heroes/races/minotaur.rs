//! Minotaur: tall, heavily built bull-folk: the minotaur's head with thick horns sweeping out and forward, a shaggy neck,
//! and cloven hooves under shaggy fetlocks.
use super::beasthead::Place;
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::models::minotaur;
use crate::sdf::{Field, Local, Op, add};
use crate::{Cfg, Result};

const HEAD: Place = Place { scale: 0.95, offset: [0.0, 0.1, -0.2], pitch: 0.0 };

pub const RACE: Race = Race {
    body: Body { scale: 1.12, head_scale: 1.08, bulk: 1.15, chest_mul: 1.12, span_mul: 1.05, hand_mul: 1.08, ..Body::HUMAN },
    flags: &["muzzle", "horns"],
    feet: "hoof",
    headgear: &["circlet", "none"],
    skull: HEAD.skull([0.0, 0.3, 0.3], [2.0, 2.2, 1.9]),
    ..Race::new("minotaur", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = HEAD.frame(hero);
        let (mut body, det, _) = minotaur::bull_head_ops(cfg, l.c, l.r, l.s, 4.0);
        body.push(add(l.ball(v(0.0, 1.0, -2.2), v(2.0, 1.7, 1.6)), 0.8)); // shaggy neck
        (body, det, l)
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        for sx in [-1.0, 1.0] {
            let toe = hero.j.toe[sx];
            let fw = v(toe[0], toe[1], 0.0).unit();
            for ops in minotaur::hoof_ops(cfg, hero.j.ankle[sx], fw, hero.g + 0.1, 1.05 * hero.s) {
                f.apply_each(&ops);
            }
        }
        Ok(())
    }
}
