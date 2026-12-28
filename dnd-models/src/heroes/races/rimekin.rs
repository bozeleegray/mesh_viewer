//! Rimekin: the ice-cold kin of Lorwyn's flamekin: gaunt and frost-bitten, a hollow-cheeked face of cracked
//! ice, a crown of jagged ice crystals rising from the scalp, frost crystals on the shoulders and short icicles
//! hanging from the brow and jaw.
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elemental as elemental_race;
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::wizard::Crystal;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.05, head_scale: 1.1, bulk: 0.88, chest_mul: 0.9, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("rimekin", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        for sx in [-1.0, 1.0] {
            let Some(q) = f.surface_point(hero.j.sh[sx], hero.up_c + hero.side_c * sx * 0.5, 5.0 * hero.s) else { continue };
            elemental_race::crystal_cluster(
                f,
                q,
                hero.up_c + hero.side_c * sx * 0.5,
                hero.s * 0.7,
                3,
                (hero.seed as f64 + 3.0 * sx) as u64,
            );
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 0.84, 1.0, true, 0, (1.4, 2.2), 36);
        let (hs, rh) = (hero.hs, hero.rh);
        for sx in [-1.0, 1.0] {
            hd.push(sub(Ellipsoid(p.p(v(sx * 0.95, -1.95, -1.0)), v(0.4, 0.24, 0.45) * hs, rh), 0.25));
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        elemental_race::crack_texture(cfg, f, hero, elemental_race::head_zone(hero, 3.0), hero.seed + 8, 0.07, 0.55);
        if ["none", "circlet", "goggles"].contains(&cover) {
            for i in 0..9 {
                // jagged crown of ice crystals
                let a = -PI * 0.8 + 1.6 * PI * i as f64 / 8.0;
                let root = p.p(v(1.6 * a.sin(), 0.3 + 1.6 * a.cos() * 0.8, 1.5));
                let d = (rh * v(a.sin() * 0.4, a.cos() * 0.3 + 0.2, 1.0)).unit();
                let l = (1.6 + 0.9 * (a * 0.5).cos()) * hs;
                f.add(Crystal::new(root, d, 0.5 * hs, (l * 0.7, l), 30.0, i as f64 * 17.0), 0.05);
            }
        }
        for x in [-0.6, 0.0, 0.6] {
            // icicles from the jaw
            let q = f.surface_point(p.p(v(x, -1.0, -1.4)), rh * v(0.0, -0.4, -1.0), 4.0 * hs);
            if let Some(q) = q {
                f.add(Cone(q, q + v(0.0, 0.0, -0.9 * hs), 0.34, 0.3), 0.08);
            }
        }
        Ok(())
    }
}
