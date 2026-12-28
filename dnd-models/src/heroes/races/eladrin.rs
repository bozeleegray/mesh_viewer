//! Eladrin: fey elves of the seasons. Elven build and fine features with long, high-swept ears; long hair
//! woven with the season: oak and maple leaves tucked through it and a pair of slender budding branches
//! rising from behind the temples.
use crate::geom::v;
use crate::heroes::classes::druid;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elf as elf_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Local, Op, Sphere};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.05, head_scale: 1.07, bulk: 0.92, leg_mul: 1.04, chest_mul: 0.94, ..Body::HUMAN },
    flags: &["ears_through_hood"],
    ..Race::new("eladrin", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        elf_race::elf_head(cfg, hero, cover, 0.82, 56, (2.2, 3.2), true)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if ["helm", "hood", "hat", "skullcap", "cap"].contains(&cover) || hero.has("bald") {
            return Ok(());
        }
        let (hs, rh) = (hero.hs, hero.rh);
        let mut rng = Rng::new(hero.seed + 404);
        let ctr = p.p(v(0.0, 0.3, 0.2));
        for _i in 0..9 {
            // leaves tucked into the hair
            let a = rng.uniform(-2.4, 2.4);
            let e = rng.uniform(0.1, 0.9);
            let d = (rh * v(a.sin() * e.cos(), a.cos() * e.cos() * 0.9 + 0.2, e.sin())).unit();
            let Some(q) = f.surface_point(ctr, d, 5.0 * hs) else { continue };
            let tg = (d.cross(rh * v(0.0, 0.0, 1.0)) + rng.normal3(0.0, 0.3)).unit();
            f.add(druid::long_ell(q + tg * 0.45 * hs, tg, d, 0.6 * hs, 0.32 * hs, cfg.pick(0.45, 1.0)), 0.06);
        }
        if cover == "circlet" {
            return Ok(());
        }
        for sx in [-1.0, 1.0] {
            // slender budding branches from behind the temples
            let root = p.p(v(sx * 1.45, 0.1, 1.45));
            let mid = p.p(v(sx * 1.95, 0.6, 2.55));
            let tip = p.p(v(sx * 2.05, 1.35, 3.35));
            biped::tube(
                f,
                &[root, mid, tip],
                &[cfg.r_feature(0.24 * hs), cfg.r_feature(0.19 * hs), cfg.r_feature(0.15 * hs)],
                0.08,
                false,
            );
            let br = root.lerp(mid, 0.7);
            f.add(Cone(br, br + rh * v(sx * 0.5, -0.4, 0.6) * hs, cfg.r_feature(0.17 * hs), cfg.r_feature(0.13 * hs)), 0.06);
            for q in [tip, br + rh * v(sx * 0.5, -0.4, 0.6) * hs] {
                f.add(Sphere(q, cfg.r_feature(0.24 * hs)), 0.05); // buds
            }
        }
        Ok(())
    }
}
