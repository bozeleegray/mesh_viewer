//! Hexblood: mortals marked by a hag's bargain. Human proportions with hag-touched features (a long, hooked
//! nose, a sharp chin, a sly mouth) and an eldercross: a living garland that rises from the temples and wraps
//! behind the head, twisted thorny vines with leaves, with long hair beneath it.
use crate::geom::{V3, linspace, v};
use crate::heroes::classes::druid;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::sdf::{Cone, Field, Local, Op, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race =
    Race { body: Body { scale: 1.03, head_scale: 1.12, bulk: 0.95, ..Body::HUMAN }, ..Race::new("hexblood", || Box::new(Kit)) };

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 0.9, 0.4, true, 54, (2.0, 3.0), 19);
        let hs = hero.hs;
        // long hooked nose
        // sharp chin
        let hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![
                add(Cone(p.p(v(0.0, -2.3, 0.1)), p.p(v(0.0, -2.95, -0.75)), 0.24 * hs, 0.3 * hs), 0.12),
                add(Cone(p.p(v(0.0, -2.95, -0.75)), p.p(v(0.0, -2.7, -1.05)), 0.3 * hs, 0.2 * hs), 0.1),
                add(Sphere(p.p(v(0.0, -1.95, -2.15)), 0.32 * hs), 0.25),
            ]);
            all
        };
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if ["helm", "hood"].contains(&cover) {
            return Ok(());
        }
        let (hs, rh) = (hero.hs, hero.rh);
        for sx in [-1.0, 1.0] {
            // two twisted vines from each temple, rising and wrapping behind the head
            for j in 0..2 {
                let mut pts: Vec<V3> = Vec::new();
                for t in linspace(0.0, 1.0, 12) {
                    let a = (-60.0 + 200.0 * t).to_radians(); // from the temple round the back
                    let z = 1.0 + 1.0 * (PI * t).sin() * (if j == 0 { 1.0 } else { 0.7 }) + 0.12 * (9.0 * t + j as f64).sin();
                    pts.push(p.p(v(sx * 2.05 * (a * 0.5).cos() * (1.0 + 0.08 * j as f64), -0.9 + 2.9 * t, z)));
                }
                biped::tube(f, &pts, &vec![cfg.r_feature(0.22 * hs); pts.len()], 0.08, false);
                for i in (1..11).step_by(2) {
                    // thorns
                    let d = (pts[i] - p.p(v(0.0, 0.3, 0.5))).unit();
                    f.add(
                        Cone(
                            pts[i],
                            pts[i] + d * 0.4 * hs + rh * v(0.0, 0.0, 0.2) * hs,
                            cfg.r_feature(0.16 * hs),
                            cfg.r_feature(0.08),
                        ),
                        0.03,
                    );
                }
            }
            for i in 0..3 {
                // leaves
                let q = p.p(v(sx * 1.95, -0.4 + 0.9 * i as f64, 1.7 + 0.2 * i as f64));
                let d = (rh * v(sx * 0.5, 0.4, 0.8)).unit();
                f.add(
                    druid::long_ell(
                        q + d * 0.4 * hs,
                        d,
                        (q - p.p(v(0.0, 0.3, 0.5))).unit(),
                        0.6 * hs,
                        0.3 * hs,
                        cfg.pick(0.45, 1.0),
                    ),
                    0.05,
                );
            }
        }
        Ok(())
    }
}
