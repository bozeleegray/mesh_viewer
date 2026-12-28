//! Deep Gnome (svirfneblin): Small and wiry, a big hairless head with a craggy, stone-like skin, a large
//! hooked nose, deep-set eyes under a heavy brow, broad pointed ears swept back and a sharp chin.
use crate::geom::{V3, basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, townsfolk};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 0.7, head_scale: 1.42, bulk: 0.94, ankle: 1.3, ..Body::HUMAN },
    flags: &["bald"],
    ..Race::new("deep_gnome", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let j = hero.j;
        let (hs, rh) = (hero.hs, hero.rh);
        let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 0.9, 0.7, false);
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        // heavy brow
        // large hooked nose
        // sharp chin
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![
                add(e(v(0.0, -1.95, 0.5), v(1.4, 0.45, 0.38)), 0.25),
                add(Cone(p.p(v(0.0, -2.2, 0.25)), p.p(v(0.0, -2.95, -0.55)), 0.3 * hs, 0.4 * hs), 0.15),
                add(Cone(p.p(v(0.0, -2.95, -0.55)), p.p(v(0.0, -2.7, -1.0)), 0.4 * hs, 0.28 * hs), 0.12),
                add(Sphere(p.p(v(0.0, -1.9, -2.15)), 0.35 * hs), 0.25),
            ]);
            all
        };
        for sx in [-1.0, 1.0] {
            hd.push(sub(Sphere(p.p(v(sx * 0.6, -2.3, -0.08)), 0.34 * hs), 0.1));
            hd.push(sub(e(v(sx * 0.95, -1.9, -1.05), v(0.35, 0.2, 0.4)), 0.25));
            if !["helm", "hood"].contains(&cover) {
                let root = p.p(v(sx * 1.9, 0.25, -0.2));
                let tip = root + rh * v(sx * 1.4, 1.0, 0.35) * hs;
                let nr = (rh * v(sx * 0.5, -1.0, 0.2)).unit();
                hd.push(add(
                    Ellipsoid(root.lerp(tip, 0.42), v(0.6 * hs, cfg.pick(0.36, 0.5), 1.0 * hs), basis(tip - root, nr)),
                    0.12,
                ));
                hd.push(add(Cone(root.lerp(tip, 0.5), tip, cfg.r_feature(0.32), cfg.r_feature(0.2)), 0.1));
            }
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local, cover: &str) -> Result<()> {
        if cfg.fdm || cover == "helm" {
            return Ok(());
        }
        let (cc, rh, hs) = (hero.j.head, hero.rh, hero.hs);
        let where_ = |x: V3| {
            let ql = rh.inv(x - cc) / hs;
            (ql - v(0.0, 0.2, 0.1)).len() < 3.2
        };
        townsfolk::texture(f, where_, 0.07, 0.35, hero.seed + 9, v(1.0, 1.0, 1.0), 0.3); // craggy, stone-like skin
        Ok(())
    }
}
