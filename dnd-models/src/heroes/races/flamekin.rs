//! Flamekin: elemental folk of Lorwyn whose bodies burn with living fire: a gaunt head of cracked, rocky
//! skin crowned by a towering mane of flame, and flames licking up from the shoulders and wrists.
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elemental as elemental_race;
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::rng::Rng;
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.1, bulk: 0.92, chest_mul: 0.94, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("flamekin", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let j = hero.j;
        for sx in [-1.0, 1.0] {
            let Some(q) = f.surface_point(j.sh[sx], hero.up_c + hero.side_c * sx * 0.4, 5.0 * hero.s) else { continue };
            flame_tongues(cfg, f, hero, q, hero.up_c + hero.side_c * sx * 0.3, 3, 1.6, (hero.seed as f64 + sx) as u64);
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        human_race::natural_head(cfg, hero, cover, 0.86, 0.8, true, 0, (1.4, 2.2), 35)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        elemental_race::crack_texture(cfg, f, hero, elemental_race::head_zone(hero, 3.0), hero.seed + 7, 0.1, 0.4);
        elemental_race::flame_crown(cfg, f, hero, p, 13, 3.3, hero.seed + 1, 1.05);
        Ok(())
    }
}

pub fn flame_tongues(_cfg: &Cfg, f: &mut Field, hero: &Hero, c: V3, up: V3, n: usize, h: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    for _j in 0..n {
        let d = (up + rng.normal3(0.0, 0.3)).unit();
        let side = d.cross(v(1.0, 0.2, 0.1)).unit();
        let l = h * (0.7 + 0.5 * rng.unit()) * hero.s;
        let pts = vec![
            c,
            c + d * l * 0.4 + side * 0.25 * hero.s,
            c + d * l * 0.75 - side * 0.2 * hero.s,
            c + d * l + side * 0.15 * hero.s,
        ];
        biped::tube(f, &pts, &[0.45 * hero.s, 0.36 * hero.s, 0.32, 0.3], 0.12, false);
    }
}
