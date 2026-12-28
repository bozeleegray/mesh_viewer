//! Yuan-ti: serpent-blooded humanoids: human proportions and the naturalistic head with serpentine traits:
//! a smooth, hairless scalp covered in fine scales that also run down the cheeks, the jaw and the neck, narrow
//! slit-pupilled eyes under a hooded brow, a flat nose with slit nostrils, and a cobra-like hood of scales
//! flaring behind the neck.
use crate::geom::{M3, V3, basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::beast as beast_race;
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::prims::{Inter, Plane};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.1, bulk: 0.94, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "hood", "skullcap", "none"],
    ..Race::new("yuan_ti", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 0.95, 0.0, true, 0, (1.4, 2.2), 39);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![add(e(v(0.0, -1.95, 0.45), v(1.3, 0.4, 0.32)), 0.25)]);
            all
        }; // hooded brow
        for sx in [-1.0, 1.0] {
            if !cfg.fdm {
                hd.push(sub(Cone(p.p(v(sx * 0.62, -2.22, 0.18)), p.p(v(sx * 0.62, -2.22, -0.22)), 0.045 * hs, 0.045 * hs), 0.02)); // slit pupil
                hd.push(sub(Cone(p.p(v(sx * 0.25, -2.55, -0.75)), p.p(v(sx * 0.35, -2.45, -0.9)), 0.05 * hs, 0.05 * hs), 0.02)); // slit nostril
            }
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        let (hs, s) = (hero.hs, hero.s);
        let j = hero.j;
        if ["none", "circlet", "goggles"].contains(&cover) {
            beast_race::scales(
                cfg,
                f,
                hero,
                &[],
                &[(p.p(v(0.0, 0.4, 0.8)), p.p(v(0.0, -0.4, 0.4)), 2.2 * hs), (p.p(v(0.0, -1.0, -1.2)), j.neck, 1.6 * hs)],
                hero.seed,
            );
        }
        if !["hood", "helm"].contains(&cover) {
            // cobra hood behind the neck
            let back = -hero.fwd_c;
            let c = j.neck + back * 1.1 * s + hero.up_c * 0.6 * s;
            let hood = Ellipsoid(c, v(2.6, 0.7, 2.2) * s, M3([0, 1, 2].map(|i| basis(back, hero.up_c).0[[0, 2, 1][i]])));
            f.add(Inter(hood, Plane(j.neck + back * 0.2 * s, (-back).unit()), 0.2), 0.4);
        }
        Ok(())
    }
}
