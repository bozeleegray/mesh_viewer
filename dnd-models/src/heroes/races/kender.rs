//! Kender: Small, wiry folk of Krynn (21 mm to the crown) with a youthful face, slightly pointed ears and a
//! long topknot: the hair drawn up through a band on the crown and falling down the back as a tail.
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, biped};
use crate::sdf::{Field, Local, Op, Ring};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body {
        scale: 0.8,
        head_scale: 1.3,
        torso_mul: 0.95,
        leg_mul: 0.95,
        arm_mul: 0.95,
        span_mul: 0.92,
        bulk: 0.92,
        ankle: 1.25,
        ..Body::HUMAN
    },
    flags: &["ears_through_hood"],
    ..Race::new("kender", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd) =
            bandit::head_ops(cfg, &hero.j, false, ["none", "circlet", "goggles"].contains(&cover), 0.88, 0.0, false);
        let p = Local { c: hero.j.head, r: hero.j.rh, s: hero.j.hs };
        if !["helm"].contains(&cover) && !(cover == "hood" && hero.class.key != "rogue") {
            hd = {
                let mut all: Vec<Op> = hd;
                all.extend(variants_race::pointed_ear_ops(cfg, hero, p, 0.75, 0.6, 0.5, 0.42));
                all
            };
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if !["none", "circlet", "goggles"].contains(&cover) {
            return Ok(());
        }
        let (hs, rh) = (hero.hs, hero.rh);
        let root = p.p(v(0.0, 0.4, 2.15));
        let up = rh * v(0.0, 0.2, 1.0);
        f.add(Ring(root + up * 0.3 * hs, up.unit(), 0.45 * hs, cfg.r_feature(0.16 * hs)), 0.05); // band
        let tail = vec![
            root + up * 0.2 * hs,
            root + up * 1.0 * hs + rh * v(0.0, 0.4, 0.0) * hs,
            root + rh * v(0.0, 1.6, 0.2) * hs,
            root + rh * v(0.0, 2.3, -1.6) * hs,
            root + rh * v(0.0, 2.4, -3.6) * hs,
        ];
        biped::tube(f, &tail, &[0.5 * hs, 0.48 * hs, 0.45 * hs, 0.38 * hs, cfg.r_feature(0.24 * hs)], 0.15, false);
        Ok(())
    }
}
