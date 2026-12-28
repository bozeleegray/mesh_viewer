//! Human: the reference proportions (31.5 mm to the crown at scale 1.04), the naturalistic head of the
//! bandit kit (open eyes under lids, nostril wings, lips, rolled-rim ears), tousled strand-clump hair when
//! the head is bare or wears a circlet, a short cropped cap of hair under a hat, and nothing under a helm
//! or hood.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Local, Op};

pub const RACE: Race = Race { body: Body { scale: 1.04, ..Body::HUMAN }, ..Race::new("human", || Box::new(Kit)) };

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        natural_head(cfg, hero, cover, 1.05, 0.2, true, 55, (1.4, 2.2), 0)
    }
}

pub const CRANIUM: (V3, V3) = (v(0.0, 0.3, 0.2), v(1.82, 2.2, 2.15));

pub fn natural_head(
    cfg: &Cfg,
    hero: &Hero,
    cover: &str,
    jaw: f64,
    age: f64,
    ears: bool,
    hair_n: usize,
    hair_len: (f64, f64),
    seed_off: u64,
) -> (Vec<Op>, Vec<Op>, Local) {
    let hair_n = hair_n;
    let j = hero.j;
    let covered = ["helm", "hood"].contains(&cover);
    let (hb, mut hd) = bandit::head_ops(cfg, &j, false, false, jaw, age, ears && !covered);
    let p = Local { c: j.head, r: j.rh, s: j.hs };
    let mut rng = Rng::new((hero.seed as f64 + 101.0 + seed_off as f64) as u64);
    if hero.has("bald") || hair_n <= 0 {
        return (hb, hd, p);
    }
    if ["none", "circlet", "goggles"].contains(&cover) {
        hd.extend(townsfolk::hair_clumps(
            cfg,
            &|q| p.p(q),
            hero.hs,
            &mut rng,
            hair_n,
            v(0.2, 0.6, 2.3),
            false,
            hair_len,
            0.36,
            0.12,
            CRANIUM,
        ));
    } else if ["hat", "cap", "skullcap"].contains(&cover) {
        hd.extend(townsfolk::hair_clumps(
            cfg,
            &|q| p.p(q),
            hero.hs,
            &mut rng,
            10.max(hair_n / 3),
            v(0.0, 0.2, 2.6),
            false,
            (0.9, 1.4),
            0.32,
            0.05,
            CRANIUM,
        ));
    }
    (hb, hd, p)
}
