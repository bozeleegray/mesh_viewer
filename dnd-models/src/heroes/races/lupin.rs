//! Lupin: wolf-folk of the Mists, halfway between a humanoid and a werewolf: the wolf's long wedge of a head with short
//! ears laid back, a thick ruff on the cheeks and the neck, a bushy tail, and claws.
use super::beast;
use super::beasthead::Place;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur::{self, FurRegion};
use crate::kits::wolf;
use crate::sdf::{Field, Local, Op, add};
use crate::{Cfg, Result};

const HEAD: Place = Place { scale: 1.05, offset: [0.0, 0.2, -0.3], pitch: -8.0 };

pub const RACE: Race = Race {
    body: Body { scale: 1.06, head_scale: 1.1, bulk: 1.05, chest_mul: 1.04, hand_mul: 1.06, ..Body::HUMAN },
    flags: &["muzzle", "tail"],
    headgear: &["circlet", "goggles", "none"],
    skull: HEAD.skull([0.0, 0.3, 0.3], [1.9, 2.0, 1.8]),
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.55);
        Ok(())
    },
    ..Race::new("lupin", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    tail: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = HEAD.frame(hero);
        let (mut body, mut det, _) = wolf::head_ops(cfg, l.c, l.r, l.s, 0.9, 0.92, 6.0, 0.16);
        for sx in [-1.0, 1.0] {
            body.push(add(l.ball(v(sx * 1.5, 0.9, -0.9), v(1.1, 1.2, 1.3)), 0.8)); // ruff
        }
        body.push(add(l.ball(v(0.0, 1.0, -2.2), v(2.2, 1.9, 1.8)), 0.8));
        if !["helm", "hood"].contains(&cover) {
            det.extend(wolf::ear_ops(cfg, l.c, l.r, l.s));
        }
        (body, det, l)
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        self.tail = beast::tail_path(hero, 11.0, 1.0, 0.6);
        f.apply_each(&beast::tail_ops(cfg, &self.tail, cfg.r_haft(hero.s), cfg.r_haft(0.6 * hero.s)));
        Ok(())
    }

    fn head_detail(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let head = [
            (l.p(v(0.0, 1.0, 0.3)), l.p(v(0.0, -1.6, 0.3)), 2.4 * l.s),
            (l.p(v(0.0, 1.0, -1.0)), l.p(v(0.0, 0.8, -3.0)), 2.6 * l.s),
        ];
        let tail: Vec<_> = self.tail.windows(2).map(|w| (w[0], w[1], 1.6 * hero.s)).collect();
        let along = self.tail[self.tail.len() - 1] - self.tail[0];
        let coats = [
            FurRegion::new(&head, hero.rh * v(0.0, 1.0, 0.0), 0.4, 2.6, 0.13, hero.seed),
            FurRegion::new(&tail, along, 0.45, 2.6, 0.16, hero.seed + 2),
        ];
        fur::fur_pass(f, &coats, &FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), &[], 0.9);
        Ok(())
    }
}
