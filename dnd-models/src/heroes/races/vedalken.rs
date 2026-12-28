//! Vedalken: tall, slender and hairless, with long limbs, an elongated, high-domed cranium with two shallow
//! ridges running back from the brow, a narrow face, a thin nose and small close-set ears.
use crate::Cfg;
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Local, Op, add};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.07, head_scale: 1.06, bulk: 0.88, leg_mul: 1.05, arm_mul: 1.05, chest_mul: 0.9, ..Body::HUMAN },
    flags: &["bald"],
    skull: (v(0.0, 0.5, 0.5), v(1.85, 2.4, 2.3)),
    ..Race::new("vedalken", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 0.82, 0.1, true, 0, (1.4, 2.2), 15);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let hb = {
            let mut all: Vec<Op> = hb;
            all.extend(vec![add(e(v(0.0, 0.75, 1.0), v(1.7, 2.3, 1.9)), 0.6)]);
            all
        }; // high, elongated dome
        if ["none", "circlet", "goggles"].contains(&cover) {
            for sx in [-1.0, 1.0] {
                let pts = linspace(0.0, 1.0, 7)
                    .map(|t| p.p(v(sx * 0.55, -1.75 + 2.9 * t, 1.25 + 1.3 * (PI * (t * 1.2).min(1.0)).sin() * 0.9)))
                    .collect::<Vec<_>>();
                hd.extend(
                    pts.windows(2)
                        .map(|q| (q[0], q[1]))
                        .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.16 * hs), cfg.r_feature(0.16 * hs)), 0.12)),
                );
            }
        }
        hd.push(add(Cone(p.p(v(0.0, -2.2, 0.25)), p.p(v(0.0, -2.5, -0.6)), 0.16 * hs, 0.19 * hs), 0.1)); // thin nose
        (hb, hd, p)
    }
}
