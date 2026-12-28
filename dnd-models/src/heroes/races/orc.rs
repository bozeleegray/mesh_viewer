//! Orc: tall and powerful: the orc's head, with a heavy bossed brow, a massive jaw and two tusks splaying out past the
//! upper lip, long notched ears with iron rings in the left one, and a crest of locks swept back when the head is bare.
use super::beasthead::fixed_skull;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{biped, orc};
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};

const BODY: Body = Body { scale: 1.1, head_scale: 1.1, bulk: 1.16, chest_mul: 1.12, span_mul: 1.04, hand_mul: 1.06, ..Body::HUMAN };

pub const RACE: Race = Race {
    body: BODY,
    flags: &["muzzle"],
    skull: fixed_skull(&BODY, orc::CRANIUM, [0.0, 0.1 / (1.1 * 1.1), -0.05 / (1.1 * 1.1)]),
    ..Race::new("orc", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    /// The iron rings of the left ear.
    rings: Vec<Vec<V3>>,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = Local { c: hero.ph(v(0.0, 0.1, -0.05)), r: hero.rh, s: 1.0 };
        let (body, mut det, ears, rings, hair) = orc::head_ops(cfg, l.c, l.r);
        if !["helm", "hood"].contains(&cover) {
            det.extend(ears);
            self.rings = rings;
        }
        if ["none", "circlet", "goggles"].contains(&cover) && !hero.has("bald") {
            det.extend(hair);
        }
        (body, det, l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, _hero: &Hero, _p: Local, _cover: &str) -> Result<()> {
        for ring in &self.rings {
            biped::tube_even(f, ring, cfg.r_feature(0.25), 0.03, false);
        }
        Ok(())
    }
}
