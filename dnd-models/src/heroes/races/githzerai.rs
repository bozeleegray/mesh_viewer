//! Githzerai: slender and ascetic (5e: speckled skin in yellow, green or brown shades), the gith face with
//! pronounced cheekbones and a small flattened nose, plain pointed ears, and a head shaved but for a single
//! braid at the back of the crown.
//! Sources (#1320): dnd5e.wikidot.com/lineage:githzerai; greyhawkonline.com/greyhawkwiki/Githzerai.
use crate::Cfg;
use crate::geom::{linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::githyanki as githyanki_race;
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Local, Op, Sphere, add};

pub const RACE: Race = Race {
    body: Body { scale: 1.03, head_scale: 1.04, bulk: 0.82, leg_mul: 1.03, arm_mul: 1.03, chest_mul: 0.88, ..Body::HUMAN },
    flags: &["bald"],
    ..Race::new("githzerai", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 0.84, 0.15, false, 0, (1.4, 2.2), 29);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(githyanki_race::gith_face(hero, p));
            all
        };
        if !["helm", "hood"].contains(&cover) {
            hd.extend(githyanki_race::gith_ears(cfg, hero, p, false));
        }
        if ["none", "circlet", "goggles"].contains(&cover) {
            let hs = hero.hs;
            let pts = linspace(0.0, 1.0, 9).map(|t| p.p(v(0.0, 1.55 + 0.35 * t, 1.6 - 3.4 * t))).collect::<Vec<_>>();
            let r = cfg.r_haft(0.36 * hs);
            for (i, p2) in pts.iter().copied().enumerate() {
                // braid: alternating plaits along the hanging strand
                hd.push(add(
                    Sphere(p2 + hero.rh * v(0.12 * (-1.0_f64).powf(i as f64), 0.0, 0.0) * hs, r * (1.15 - 0.25 * i as f64 / 8.0)),
                    0.12,
                ));
            }
            hd.push(add(Sphere(p.p(v(0.0, 1.5, 1.85)), 0.5 * hs), 0.2)); // braid root
        }
        (hb, hd, p)
    }
}
