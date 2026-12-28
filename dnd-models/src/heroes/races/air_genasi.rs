//! Air Genasi: born of the Elemental Plane of Air: slender human proportions, the naturalistic head with
//! fine features, and hair of streaming wind: long locks swept up and back as if in a gale, curling into
//! cloud-like swirls at their ends.
use crate::geom::{linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::sdf::{Field, Local, Op, Sphere};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.1, bulk: 0.92, chest_mul: 0.94, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("air_genasi", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        human_race::natural_head(cfg, hero, cover, 0.9, 0.0, true, 0, (1.4, 2.2), 30)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        f.add(Sphere(p.p(v(0.0, 0.45, 0.55)), 2.05 * hs), 0.4); // hair mass over the scalp
        for i in 0..9 {
            // streaming locks, swept up and back, curling at the ends
            let a = -1.1 + 2.2 * i as f64 / 8.0;
            let root = p.p(v(1.6 * a.sin(), 0.6 + 1.4 * a.cos() * 0.4, 1.6));
            let up = rh * v(a.sin() * 0.5, 1.0, 0.9).unit();
            let curl = rh * v(a.cos(), 0.0, 0.0) * (if i % 2 != 0 { 1.0 } else { -1.0 });
            let mut pts = vec![root];
            for t in linspace(0.25, 1.0, 5) {
                let ang = t * 3.4;
                pts.push(root + up * (1.6 * t) * hs * 1.6 + (curl * ang.sin() + up * (1.0 - ang.cos()) * 0.2) * 0.7 * hs * t);
            }
            biped::tube(
                f,
                &pts,
                &[0.42 * hs, 0.38 * hs, 0.34 * hs, cfg.r_feature(0.26 * hs).max(0.32), cfg.r_feature(0.22 * hs).max(0.32), 0.32],
                0.15,
                false,
            );
            f.add(Sphere(pts[pts.len() - 1], 0.42 * hs), 0.12); // cloud swirl at the tip
        }
        Ok(())
    }
}
