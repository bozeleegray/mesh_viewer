//! Verdan: goblinoid-descended folk changed by chaos magic: a lean build, a smooth, hairless, rounded head
//! with large, wide-set eyes, a small nose, a wide thin mouth, and very large, long ears swept out and back.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::bandit;
use crate::sdf::{Ellipsoid, Local, Op, add};

pub const RACE: Race = Race {
    body: Body { scale: 0.86, head_scale: 1.28, bulk: 0.9, ankle: 1.3, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["hat", "cap", "skullcap", "circlet", "goggles", "none"],
    ..Race::new("verdan", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let (hb, mut hd) = bandit::head_ops(cfg, &j, false, false, 0.85, 0.0, false);
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        for sx in [-1.0, 1.0] {
            hd.push(add(e(v(sx * 0.7, -1.88, 0.0), v(0.46, 0.34, 0.42)), 0.06)); // large eyes
        }
        if !["helm", "hood"].contains(&cover) {
            hd.extend(variants_race::pointed_ear_ops(cfg, hero, p, 1.7, 0.35, 0.6, 0.6));
        }
        (hb, hd, p)
    }
}
