//! Leonin: lion-folk of Theros, tall and powerful: the lion's broad head framed by a thick mane that falls over the neck
//! and the shoulders, a tufted tail, and claws.
use super::beast;
use super::beasthead::Place;
use crate::geom::{M3, V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur::{self, FurRegion};
use crate::kits::lion;
use crate::sdf::{Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

const HEAD: Place = Place { scale: 1.0, offset: [0.0, -0.35, -0.15], pitch: 0.0 };

pub const RACE: Race = Race {
    body: Body { scale: 1.1, head_scale: 1.1, bulk: 1.08, chest_mul: 1.06, hand_mul: 1.06, ..Body::HUMAN },
    flags: &["muzzle", "tail"],
    headgear: &["circlet", "goggles", "none"],
    skull: HEAD.skull([0.0, 0.4, 0.4], [2.2, 2.3, 2.0]),
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.55);
        Ok(())
    },
    ..Race::new("leonin", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    tail: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = HEAD.frame(hero);
        let (mut body, mut det, ears) = lion::head_ops(cfg, l.c, l.r, l.s, 4.0);
        body.push(add(l.ball(v(0.0, 2.1, -0.4), v(2.7, 1.8, 2.7)), 0.8)); // mane behind the face
        body.push(add(l.ball(v(0.0, 1.2, -2.6), v(2.4, 2.0, 2.0)), 0.8));
        det.extend(ears);
        (body, det, l)
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        self.tail = beast::tail_path(hero, 12.0, 1.0, 0.8);
        f.apply_each(&beast::tail_ops(cfg, &self.tail, cfg.r_haft(0.55 * hero.s), cfg.r_haft(0.45)));
        f.add(Ellipsoid(self.tail[self.tail.len() - 1], V3::splat(0.9 * hero.s), M3::ID), 0.3); // tuft
        Ok(())
    }

    fn head_detail(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let mane = (l.p(v(0.0, 1.3, 0.4)), l.p(v(0.0, 0.6, -3.4)), 3.2 * l.s);
        let (a, b) = (self.tail[self.tail.len() - 3], self.tail[self.tail.len() - 1]);
        let coats = [
            FurRegion::new(&[mane], v(0.0, 0.3, -1.0), 0.5, 3.0, 0.16, hero.seed),
            FurRegion::new(&[(a, b, 1.2 * hero.s)], b - a, 0.4, 2.6, 0.14, hero.seed + 2),
        ];
        fur::fur_pass(f, &coats, &FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), &[], 0.9);
        Ok(())
    }
}
