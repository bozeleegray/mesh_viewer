//! Half-Orc: human height, heavier build. The naturalistic head with orcish features: a heavy bossed brow
//! with frown furrows, a broad flat nose, a strong jutting jaw with a thick lower lip, two short lower tusks
//! rising past the upper lip, and slightly pointed ears; short hair.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::parts;
use crate::sdf::{Cone, Ellipsoid, Local, Op, add, sub};

pub const RACE: Race = Race {
    body: Body { scale: 1.06, head_scale: 1.12, bulk: 1.1, chest_mul: 1.08, ..Body::HUMAN },
    ..Race::new("half_orc", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 1.2, 0.4, false, 40, (0.9, 1.4), 24);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(orcish_face(cfg, hero, p, 0.8));
            all
        };
        if !["helm", "hood"].contains(&cover) {
            hd.extend(variants_race::pointed_ear_ops(cfg, hero, p, 0.8, 0.45, 0.6, 0.5));
        }
        (hb, hd, p)
    }
}

pub fn orcish_face(cfg: &Cfg, hero: &Hero, p: Local, tusk: f64) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
    let mut ops = vec![
        add(e(v(0.0, -1.95, 0.55), v(1.45, 0.52, 0.42)), 0.3),
        add(e(v(0.0, -2.4, -0.5), v(0.68, 0.42, 0.38)), 0.22),
        add(e(v(0.0, -1.3, -1.6), v(1.65, 1.2, 0.95)), 0.45),
        add(e(v(0.0, -2.3, -1.5), v(0.95, 0.38, 0.28)), 0.2),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 0.8, -2.05, 0.72), v(0.6, 0.45, 0.38)), 0.22));
        if !cfg.fdm {
            ops.push(sub(Cone(p.p(v(sx * 0.22, -2.4, 1.0)), p.p(v(sx * 0.14, -2.45, 0.55)), 0.07 * hs, 0.07 * hs), 0.04));
        }
        ops.extend(parts::bezier_tube_ops(
            p.p(v(sx * 0.62, -2.25, -1.55)),
            p.p(v(sx * 0.78, -2.6, -1.15)),
            p.p(v(sx * 0.92, -2.5, -0.6 - 0.2 * (1.0 - tusk))),
            cfg.r_feature(0.3 * hs * tusk),
            cfg.tip(0.12).max(cfg.r_feature(0.12)),
            7,
            0.06,
        ));
    }
    ops
}
