//! Earth Genasi: born of the Elemental Plane of Earth: sturdy and broad, with skin like weathered stone
//! (a cracked, pitted texture over the head), a heavy brow, and clusters of quartz crystals growing from the
//! crown and the shoulders.
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elemental as elemental_race;
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.06, head_scale: 1.12, bulk: 1.12, chest_mul: 1.08, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "skullcap", "none"],
    ..Race::new("earth_genasi", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        for sx in [-1.0, 1.0] {
            let Some(q) =
                f.surface_point(hero.j.sh[sx] + hero.up_c * 0.2 * hero.s, hero.up_c + hero.side_c * sx * 0.5, 5.0 * hero.s)
            else {
                continue;
            };
            elemental_race::crystal_cluster(
                f,
                q,
                hero.up_c + hero.side_c * sx * 0.6,
                hero.s * 0.8,
                3,
                (hero.seed as f64 + sx) as u64,
            );
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 1.15, 0.5, true, 0, (1.4, 2.2), 32);
        let hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![add(Ellipsoid(p.p(v(0.0, -1.95, 0.5)), v(1.4, 0.48, 0.4) * hero.hs, hero.rh), 0.25)]);
            all
        };
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        elemental_race::crack_texture(cfg, f, hero, elemental_race::head_zone(hero, 3.2), hero.seed + 5, 0.09, 0.45);
        if ["none", "circlet", "goggles"].contains(&cover) {
            elemental_race::crystal_cluster(f, p.p(v(0.5, 0.6, 2.0)), hero.rh * v(0.3, 0.3, 1.0), hero.hs * 0.9, 4, hero.seed);
        }
        Ok(())
    }
}
