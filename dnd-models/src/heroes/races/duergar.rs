//! Duergar: gray dwarves of the Underdark: dwarven build and features, gaunter: a bald, ridged skull, hollow cheeks,
//! slightly pointed ears drawn back, and the beard of a dwarf.
use super::dwarf;
use super::human::natural_head;
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::townsfolk::tube_ops;
use crate::sdf::{Cone, Field, Local, Op, add, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { bulk: 1.05, chest_mul: 1.02, belly: 0.1, ..dwarf::BODY },
    flags: &["bald"],
    ..Race::new("duergar", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (body, mut det, l) = natural_head(cfg, hero, cover, 1.1, 1.0, true, 0, (1.4, 2.2), 12);
        let hs = hero.hs;
        for sx in [-1.0, 1.0] {
            det.push(sub(l.ball(v(sx * 0.95, -1.9, -1.05), v(0.36, 0.22, 0.4)), 0.25)); // hollow cheeks
            if !["helm", "hood"].contains(&cover) {
                let (root, tip) = (l.p(v(sx * 1.9, 0.35, 0.1)), l.p(v(sx * 2.25, 0.85, 0.75)));
                det.push(add(Cone(root, tip, 0.26 * hs, cfg.r_feature(0.12)), 0.1)); // point of the ear
            }
        }
        if ["none", "circlet", "goggles"].contains(&cover) {
            for x in [-0.6, 0.0, 0.6] {
                // ridges over the bald skull
                let at = |t: f64| l.p(v(x * (1.0 - 0.2 * t), -1.2 + 2.6 * t, 1.9 + 0.35 * (PI * t).sin()));
                let pts: Vec<V3> = linspace(0.0, 1.0, 6).map(at).collect();
                det.extend(tube_ops(&pts, &[cfg.r_feature(0.18 * hs)], 0.12));
            }
        }
        (body, det, l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        dwarf::face_and_beard(cfg, f, hero, p);
        Ok(())
    }
}
