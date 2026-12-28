//! Kithkin: the small hobbit-like folk of Lorwyn: Small (19 mm to the crown) and round-faced, with soft
//! cheeks, a small upturned nose, small pointed ears, and short curly hair; they go barefoot.
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::halfling as halfling_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Local, Op, Sphere, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body {
        scale: 0.76,
        head_scale: 1.36,
        torso_mul: 0.95,
        leg_mul: 0.9,
        arm_mul: 0.95,
        span_mul: 0.96,
        bulk: 1.04,
        belly: 0.35,
        ankle: 1.25,
        ..Body::HUMAN
    },
    feet: "bare",
    ..Race::new("kithkin", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        halfling_race::hairy_feet(cfg, f, hero, hero.s * 1.2, hero.seed);
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd) = bandit::head_ops(cfg, &hero.j, false, false, 0.95, 0.0, false);
        let p = Local { c: hero.j.head, r: hero.j.rh, s: hero.j.hs };
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![add(Sphere(p.p(v(0.0, -2.55, -0.65)), 0.3 * hs), 0.12)]);
            all
        }; // small upturned nose
        for sx in [-1.0, 1.0] {
            hd.push(add(e(v(sx * 1.0, -1.7, -0.8), v(0.58, 0.48, 0.48)), 0.35)); // soft cheeks
        }
        if !["helm", "hood"].contains(&cover) {
            hd.extend(variants_race::pointed_ear_ops(cfg, hero, p, 0.6, 0.6, 0.45, 0.42));
            let mut rng = Rng::new(hero.seed + 909);
            let n = if ["none", "circlet", "goggles"].contains(&cover) { 260 } else { 80 };
            hd.extend(
                townsfolk::hair_clumps(
                    cfg,
                    &|q| p.p(q),
                    hs,
                    &mut rng,
                    n,
                    v(0.35, 0.7, 2.2),
                    true,
                    (0.55, 0.9),
                    0.3,
                    0.22,
                    (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25)),
                )
                .into_iter()
                .skip(1),
            );
            hd.push(add(Ellipsoid(p.p(v(0.0, 0.4, 0.55)), v(1.95, 2.25, 1.95) * hs, rh), 0.3));
        }
        (hb, hd, p)
    }
}
