//! Boggart: the small, squat goblinfolk of Lorwyn-Shadowmoor: Small and stocky, with short bowed legs, big bare feet and
//! a goblin's head with big ears, one torn and one drooping.
use super::goblin;
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::human;
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};

const BODY: Body = Body {
    scale: 0.64,
    head_scale: 1.55,
    torso_mul: 0.9,
    leg_mul: 0.8,
    arm_mul: 1.05,
    span_mul: 1.1,
    bulk: 1.1,
    belly: 0.6,
    hand_mul: 1.15,
    foot_mul: 1.3,
    ankle: 1.3,
    ..Body::HUMAN
};

pub const RACE: Race = Race { feet: "bare", ..goblin::race("boggart", BODY, || Box::new(Kit)) };

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        goblin::head_ops(cfg, hero, 1.0, 0.6)
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        for sx in [-1.0, 1.0] {
            let toe = hero.j.toe[sx];
            let fw = v(toe[0], toe[1], 0.0).unit();
            let (body, detail) = human::bare_foot_ops(cfg, hero.j.ankle[sx], fw, hero.g + 0.05, hero.s * 1.35, 1.3);
            f.apply_each(&body);
            f.apply_each(&detail);
        }
        Ok(())
    }
}
