//! Centaur: a humanoid torso rising from the chest of a horse's body, with a long hair tail and long hair. Large, on a
//! 50 mm base.
use super::human::natural_head;
use super::taur;
use crate::geom::V3;
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};

const SCALE: f64 = 1.12;

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.12, leg_mul: 0.15, bulk: 1.04, diam: 50.0, ..Body::HUMAN },
    flags: &["taur"],
    feet: "hoof",
    taur: Some(SCALE),
    ..Race::new("centaur", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    dock: V3,
}

impl RaceKit for Kit {
    fn body_ops(&mut self, _cfg: &Cfg, hero: &Hero) -> Vec<Op> {
        let (ops, dock) = taur::body_ops(hero, SCALE);
        self.dock = dock;
        ops
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        natural_head(cfg, hero, cover, 1.05, 0.3, true, 64, (2.0, 3.2), 25)
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        f.apply_each(&taur::hair_tail_ops(cfg, self.dock, SCALE, 7.5, hero.seed));
        Ok(())
    }
}
