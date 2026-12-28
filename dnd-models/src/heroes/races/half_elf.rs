//! Half-Elf (with the Khoravar of Eberron): human proportions and the naturalistic head with softened elven
//! traits: straight brows, defined cheekbones, a narrower chin and short pointed ears whose tops extend up and
//! back; medium strand-clump hair over the brow.
use crate::Cfg;
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Local, Op, add};

pub const RACE: Race =
    Race { body: Body { scale: 1.04, head_scale: 1.12, bulk: 0.97, ..Body::HUMAN }, ..Race::new("half_elf", || Box::new(Kit)) };

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 0.9, 0.2, true, 48, (1.2, 1.9), 7);
        (
            hb,
            {
                let mut all: Vec<Op> = hd;
                all.extend(half_elf_features(cfg, hero, p, cover));
                all
            },
            p,
        )
    }
}

pub fn half_elf_features(cfg: &Cfg, hero: &Hero, p: Local, cover: &str) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let up_h = rh * v(0.0, 0.0, 1.0);
    let mut ops: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Cone(
                p.p(v(sx * 0.22, -2.1, 0.44)),
                p.p(v(sx * 1.02, -2.02, 0.5)),
                cfg.r_feature(0.15 * hs),
                cfg.r_feature(0.13 * hs),
            ),
            0.06,
        )); // straight brows
        ops.push(add(Ellipsoid(p.p(v(sx * 1.0, -1.6, -0.4)), v(0.5, 0.42, 0.28) * hs, rh), 0.22)); // cheekbones
        if !["helm", "hood"].contains(&cover) {
            let top = p.p(v(sx * 1.99, 0.2, 0.28));
            let tip = top + rh * v(sx * 0.15, 0.3, 0.0) * hs + up_h * 0.6 * hs;
            ops.push(add(Cone(top - up_h * 0.25 * hs, tip, cfg.r_feature(0.3 * hs), cfg.r_feature(0.2)), 0.1)); // short pointed ear top
        }
    }
    ops
}
