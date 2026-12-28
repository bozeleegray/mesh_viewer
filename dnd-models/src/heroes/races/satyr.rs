//! Satyr: fey of the wild places, of human height: goat horns rising from the forehead, sweeping up and back and turning
//! out at the tips, a goat's ears, a short goatee, tousled hair, and shaggy shanks over cloven hooves.
use super::human::natural_head;
use super::variants::pointed_ear_ops;
use crate::geom::{M3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur::{self, FurRegion};
use crate::kits::satyr::hoof_ops;
use crate::models::satyr::horn;
use crate::sdf::{Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.02, head_scale: 1.12, bulk: 0.96, ..Body::HUMAN },
    flags: &["horns"],
    feet: "hoof",
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("satyr", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (body, mut det, l) = natural_head(cfg, hero, cover, 0.95, 0.2, false, 50, (1.2, 1.9), 28);
        det.extend(pointed_ear_ops(cfg, hero, l, 1.0, 0.1, 0.45, 0.5)); // a goat's ears, out to the sides
        det.push(add(l.ball(v(0.0, -1.9, -2.2), v(0.55, 0.5, 0.75)), 0.3)); // goatee
        (body, det, l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        for sx in [-1.0, 1.0] {
            horn(cfg, f, |q| l.p(q), sx, hero.hs / 1.19);
        }
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (&hero.j, hero.s);
        for sx in [-1.0, 1.0] {
            let (kn, an, toe) = (j.knee[sx], j.ankle[sx], j.toe[sx]);
            let fw = v(toe[0], toe[1], 0.0).unit();
            f.add(Ellipsoid(kn.lerp(an, 0.55), v(1.15, 1.15, 2.2) * s, M3::ID), 0.5); // shaggy shank
            let (ops, cleft) = hoof_ops(cfg, an + v(0.0, 0.0, 0.1), v(an[0], an[1], hero.g + 0.05) + fw * 0.3 * s, fw);
            f.apply_each(&ops);
            f.apply_op(&cleft);
        }
        let shanks = [-1.0, 1.0].map(|sx| (j.knee[sx].lerp(j.ankle[sx], 0.1), j.ankle[sx] + v(0.0, 0.0, 0.4), 1.5 * s));
        let coat = FurRegion::new(&shanks, v(0.0, 0.1, -1.0), 0.42, 2.6, 0.14, hero.seed);
        fur::fur_pass(f, &[coat], &FurRegion::new(&[], v(0.0, 0.0, -1.0), 0.4, 2.4, 0.0, hero.seed + 1), &[], 0.9);
        Ok(())
    }
}
