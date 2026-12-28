//! Changeling: shapechangers in their true form: slender, with a smooth, pale, almost featureless face (a
//! faint ridge of a nose without nostril wings, shallow eye sockets with large blank eyes, thin lips), and
//! fine, straight white hair falling to the shoulders.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Local, Op, add};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.1, bulk: 0.9, chest_mul: 0.92, ..Body::HUMAN },
    ..Race::new("changeling", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let j = hero.j;
        let (hb, mut hd) = bandit::head_ops(cfg, &j, false, false, 0.86, 0.0, !["helm", "hood"].contains(&cover));
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        // a smooth face: no nostrils, nostril wings and tip of the nose
        hd.retain(|o| {
            let (lo, hi) = o.prim.bbox();
            let q = p.inv(lo.lerp(hi, 0.5));
            !(q[1] < -2.2 && -1.1 < q[2] && q[2] < -0.7)
        });
        for sx in [-1.0, 1.0] {
            hd.push(add(e(v(sx * 0.62, -1.95, -0.03), v(0.4, 0.3, 0.33)), 0.06)); // large blank eyes
        }
        hd.push(add(e(v(0.0, -1.9, -0.9), v(1.2, 0.5, 0.7)), 0.4)); // smooth midface
        if ["none", "circlet", "goggles", "hat", "cap", "skullcap"].contains(&cover) && !hero.has("bald") {
            let mut rng = Rng::new(hero.seed + 707);
            hd.extend(townsfolk::hair_clumps(
                cfg,
                &|q| p.p(q),
                hs,
                &mut rng,
                44,
                v(0.0, 0.3, 2.4),
                false,
                (2.4, 3.2),
                0.3,
                0.03,
                human_race::CRANIUM,
            ));
            hd.push(add(Ellipsoid(p.p(v(0.0, 1.0, -1.4)), v(1.9, 1.3, 1.9) * hs, rh), 0.5));
        }
        (hb, hd, p)
    }
}
