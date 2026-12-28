//! Aasimar: mortals touched by the Upper Planes: human proportions with a noble cast of features, wavy hair,
//! and a radiant crown, a ring of short rays standing out behind the head on four spokes from the nape.
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Field, Local, Op, Ring};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race =
    Race { body: Body { scale: 1.05, head_scale: 1.12, ..Body::HUMAN }, ..Race::new("aasimar", || Box::new(Kit)) };

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        human_race::natural_head(cfg, hero, cover, 0.98, 0.0, true, 58, (1.6, 2.4), 17)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if ["hat", "hood", "helm"].contains(&cover) {
            return Ok(());
        }
        let (hs, rh) = (hero.hs, hero.rh);
        let back = rh * v(0.0, 1.0, 0.15);
        let c = p.p(v(0.0, 0.4, 0.7)) + back.unit() * 2.6 * hs;
        let rr = 2.3 * hs;
        f.add(Ring(c, back.unit(), rr, cfg.r_feature(0.18 * hs).max(0.32)), 0.04);
        let u = (rh * v(1.0, 0.0, 0.0)).unit();
        let vv = back.unit().cross(u);
        for i in 0..8 {
            // short, blunt rays round the ring
            let a = 2.0 * PI * i as f64 / 8.0;
            let d = u * a.cos() + vv * a.sin();
            f.add(Cone(c + d * rr, c + d * (rr + (if i % 2 == 0 { 0.65 } else { 0.45 }) * hs), 0.38, 0.32), 0.04);
        }
        for a in [PI * 0.25, PI * 0.75, PI * 1.25, PI * 1.75] {
            // spokes to the back of the head
            let d = u * a.cos() + vv * a.sin();
            let Some(q) = f.surface_point(p.p(v(0.0, 0.4, 0.4)), (back + d * 0.5).unit(), 4.0 * hs) else { continue };
            f.add(
                Cone(q - back.unit() * 0.2, c + d * rr, cfg.r_feature(0.16 * hs).max(0.32), cfg.r_feature(0.16 * hs).max(0.32)),
                0.05,
            );
        }
        Ok(())
    }
}
