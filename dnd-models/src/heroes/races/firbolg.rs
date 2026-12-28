//! Firbolg: gentle giant-kin of the forest, tall and heavy (35 mm to the crown, a round belly). A broad face
//! with a wide, bovine nose (a flat bridge widening to a broad muzzle with big nostrils), a heavy brow, and
//! large drooping ears pointing out and down; long hair and a braided beard.
use crate::geom::{V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::models::blacksmith;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.12, head_scale: 1.12, bulk: 1.12, belly: 0.6, chest_mul: 1.06, hand_mul: 1.05, ..Body::HUMAN },
    ..Race::new("firbolg", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 1.1, 0.4, false, 60, (2.0, 3.0), 14);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![
                add(e(v(0.0, -1.98, 0.5), v(1.35, 0.42, 0.34)), 0.25),
                add(e(v(0.0, -2.45, -0.85), v(0.95, 0.6, 0.55)), 0.3),
                add(Cone(p.p(v(0.0, -2.25, 0.25)), p.p(v(0.0, -2.6, -0.6)), 0.32 * hs, 0.5 * hs), 0.2),
            ]);
            all
        }; // broad bovine muzzle
        for sx in [-1.0, 1.0] {
            hd.push(sub(Sphere(p.p(v(sx * 0.42, -3.0, -1.0)), 0.18 * hs), 0.05)); // big nostrils
            if !["helm", "hood"].contains(&cover) {
                let root = p.p(v(sx * 1.9, 0.2, -0.3));
                let tip = root + rh * v(sx * 1.6, 0.25, -0.55) * hs; // out and down
                let nr = (rh * v(sx * 0.3, -1.0, 0.3)).unit();
                hd.push(add(
                    Ellipsoid(root.lerp(tip, 0.45), v(0.62 * hs, cfg.pick(0.36, 0.5), 1.05 * hs), basis(tip - root, nr)),
                    0.12,
                ));
                hd.push(add(Cone(root.lerp(tip, 0.5), tip, cfg.r_feature(0.32 * hs), cfg.r_feature(0.22)), 0.1));
            }
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        f.add(e(v(0.0, -1.55, -1.95), v(1.65, 0.95, 1.0)), 0.4); // beard over the jaw
        for sx in [-1.0, 1.0] {
            f.add(e(v(sx * 1.3, -1.05, -1.35), v(0.55, 0.8, 1.0)), 0.35);
        }
        let a = p.p(v(0.0, -1.95, -2.5));
        let fwd = hero.fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let mut pts = vec![a];
        for t in linspace(0.3, 1.0, 4) {
            let o = a + v(0.0, 0.0, -2.6 * hero.s * t);
            let below = f.surface_point(o - fwd * 2.0 * hero.s, fwd, 6.0 * hero.s).filter(|q| q[2] < pts[pts.len() - 1][2]);
            pts.push(below.map_or(o + fwd * 0.3, |q| q + fwd * 0.45));
        }
        blacksmith::plait(cfg, f, &pts, cfg.pick(0.6, 0.8), fwd);
        Ok(())
    }
}
