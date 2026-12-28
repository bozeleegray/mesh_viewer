//! Dhampir: living people with a vampiric curse: a gaunt, pale, sharp-featured face (hollow cheeks, high
//! cheekbones, a narrow pointed chin), two fangs showing below the upper lip, slightly pointed ears and long
//! swept-back hair with a widow's peak.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Local, Op, Sphere, add, sub};

pub const RACE: Race = Race {
    body: Body { scale: 1.05, head_scale: 1.1, bulk: 0.92, chest_mul: 0.94, ..Body::HUMAN },
    ..Race::new("dhampir", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 0.84, 0.3, false, 52, (1.8, 2.6), 18);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![add(Sphere(p.p(v(0.0, -1.95, -2.1)), 0.36 * hs), 0.3)]);
            all
        };
        for sx in [-1.0, 1.0] {
            hd.push(sub(e(v(sx * 0.95, -1.95, -1.0), v(0.36, 0.2, 0.42)), 0.25));
            hd.push(add(e(v(sx * 1.02, -1.62, -0.32), v(0.5, 0.42, 0.26)), 0.22));
            hd.push(add(
                Cone(p.p(v(sx * 0.3, -2.3, -1.38)), p.p(v(sx * 0.3, -2.3, -1.75)), cfg.r_feature(0.13 * hs), cfg.r_feature(0.06)),
                0.03,
            )); // fang
        }
        if !["helm", "hood"].contains(&cover) {
            hd.extend(variants_race::pointed_ear_ops(cfg, hero, p, 0.7, 0.5, 0.6, 0.45));
        }
        (hb, hd, p)
    }
}
