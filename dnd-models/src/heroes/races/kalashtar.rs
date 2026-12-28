//! Kalashtar: humans joined to dream spirits; human proportions, a little taller and more slender, with fine,
//! symmetrical, serene features (calm brows, high smooth cheekbones), a shaved scalp with a long topknot
//! bound by two rings, and a small raised crystal set at the centre of the brow.
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::kits::wizard::Crystal;
use crate::sdf::{Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.06, head_scale: 1.1, bulk: 0.94, leg_mul: 1.02, ..Body::HUMAN },
    flags: &["bald"],
    ..Race::new("kalashtar", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 0.88, 0.0, true, 0, (1.4, 2.2), 16);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        for sx in [-1.0, 1.0] {
            hd.push(add(e(v(sx * 1.0, -1.6, -0.35), v(0.5, 0.42, 0.28)), 0.25));
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        let fwd = rh * v(0.0, -1.0, 0.0);
        if !["helm", "skullcap"].contains(&cover) {
            if let Some(q) = f.surface_point(p.p(v(0.0, -1.0, 0.85)), fwd, 3.0 * hs) {
                f.add(Crystal::new(q - fwd * 0.1, fwd, cfg.pick(0.48, 0.6), (0.3 * hs, 0.5 * hs), 40.0, 0.0), 0.05);
            }
        }
        if ["none", "circlet", "goggles"].contains(&cover) {
            let root = p.p(v(0.0, 0.9, 2.0));
            let up = rh * v(0.0, 0.25, 1.0);
            f.add(Sphere(root + up * 0.3 * hs, 0.62 * hs), 0.2); // gathered knot
            let tail = vec![
                root + up * 0.5 * hs,
                root + rh * v(0.0, 1.4, 0.4) * hs,
                root + rh * v(0.0, 2.0, -1.4) * hs,
                root + rh * v(0.0, 2.1, -3.0) * hs,
            ];
            biped::tube(f, &tail, &[0.45 * hs, 0.42 * hs, 0.36 * hs, cfg.r_feature(0.25 * hs)], 0.15, false);
            for t in [0.25, 0.55] {
                let c = if t < 0.4 { tail[1] } else { tail[2] };
                f.add(Ring(c, (tail[2] - tail[1]).unit(), 0.42 * hs, cfg.r_feature(0.12)), 0.03);
            }
        }
        Ok(())
    }
}
