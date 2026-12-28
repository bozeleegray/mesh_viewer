//! Tabaxi: feline humanoids, tall and lithe. The tabaxi rogue's cat head (a rounded cranium, a short muzzle
//! with whisker pads, a nose leather and a split upper lip, big eyes with slit pupils, tall ears with tufts and
//! inner fur) held level on a slim neck, fur over the head, the hands and a long curling tail, and claws at the
//! fingertips.
use super::beast;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit, apply_wide};
use crate::kits::fur::{self, Cap, FurRegion};
use crate::models::tabaxi_rogue::{CRANIUM, HEAD_SC, cat_head_ops};
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.08, head_scale: 1.12, bulk: 0.9, leg_mul: 1.04, chest_mul: 0.88, ..Body::HUMAN },
    flags: &["muzzle", "tail"],
    headgear: &["circlet", "goggles", "none"],
    skull: (v(0.0, -0.1, -0.45), v(CRANIUM.0[0] * HEAD_SC, CRANIUM.0[1] * HEAD_SC, CRANIUM.0[2] * HEAD_SC)),
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.5);
        Ok(())
    },
    ..Race::new("tabaxi", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones: the tail as capsules, and the face, which goes on over the fur.
#[derive(Default)]
struct Kit {
    tail: Vec<Cap>,
    face: Vec<Op>,
    eyes: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = Local { c: hero.ph(v(0.0, -0.1, -0.45)), r: hero.rh, s: hero.hs * HEAD_SC };
        let ([body, detail, ears], eyes, _) = cat_head_ops(cfg, l.c, l.r, l.s);
        self.face = detail.into_iter().chain(ears).collect();
        self.eyes = eyes;
        (body, Vec::new(), l)
    }

    fn head_detail(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let head = [
            (l.p(v(0.0, 1.0, 0.2)), l.p(v(0.0, -1.8, -0.5)), 2.9 * l.s),
            (l.p(v(0.0, -1.9, -0.7)), l.p(v(0.0, -2.3, -0.8)), 1.4 * l.s),
        ];
        let along = self.tail[self.tail.len() - 1].1 - self.tail[0].0;
        let hands = [-1.0, 1.0].map(|sx| (hero.j.hand[sx], hero.j.wrist[sx], hero.s));
        let coats = [
            FurRegion::new(&head, hero.rh * v(0.0, 1.0, 0.3), 0.36, 2.4, 0.1, hero.seed),
            FurRegion::new(&self.tail, along, 0.4, 2.6, 0.14, hero.seed + 2),
            FurRegion::new(&hands, v(0.0, 0.2, -1.0), 0.38, 2.4, 0.1, hero.seed + 1),
        ];
        let nose = l.p(v(0.0, -2.5, -0.42));
        let quiet: Vec<Cap> = self.eyes.iter().map(|&e| (e, e, 0.8 * l.s)).chain([(nose, nose, 0.7 * l.s)]).collect();
        fur::fur_pass(f, &coats, &FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), &quiet, 0.9);
        apply_wide(f, &self.face, 1.0);
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let pts = beast::tail_path(hero, 13.0, 1.0, 0.7);
        let (r0, r1) = (cfg.r_haft(0.75 * hero.s), cfg.r_haft(0.5));
        f.apply_each(&beast::tail_ops(cfg, &pts, r0, r1));
        let radii = beast::tail_radii(cfg, pts.len(), r0, r1);
        self.tail = pts.windows(2).zip(radii).map(|(w, r)| (w[0], w[1], r + 0.6)).collect();
        Ok(())
    }
}
