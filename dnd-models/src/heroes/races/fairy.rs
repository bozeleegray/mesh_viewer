//! Fairy: Small fey of the Feywild (16 mm to the crown) with two pairs of veined insect wings rising from the
//! shoulder blades (the upper pair long and pointed, the lower pair rounded, each a stiff membrane with raised
//! veins and a rim), pointed ears and long hair.
use crate::geom::{linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::kits::prims::Plate;
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 0.62, head_scale: 1.42, bulk: 0.9, ankle: 1.3, leg_mul: 1.02, ..Body::HUMAN },
    flags: &["wings", "no_cloak", "no_raven", "ears_through_hood"],
    ..Race::new("fairy", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let s = hero.s;
        let (up, back, side) = (hero.up_c, -hero.fwd_c, hero.side_c);
        let t = cfg.pick(0.68, 1.05);
        for sx in [-1.0, 1.0] {
            let root = hero.pc(v(sx * 0.7, 2.0, 1.0));
            for (j, (mut l, ww, ang, tilt)) in [(9.0, 2.6, 30.0_f64, 0.35), (6.0, 2.4, -20.0, 0.45)].into_iter().enumerate() {
                let a = ang.to_radians();
                let mut d = (up * (a + 0.9).sin() + side * sx * (a + 0.9).cos() * 0.9 + back * tilt).unit();
                let mut tip = root + d * l * s;
                let rr2 = tip[0].hypot(tip[1]);
                if rr2 > hero.r_top - 0.6 {
                    let k = (hero.r_top - 0.6) / rr2;
                    tip = v(tip[0] * k, tip[1] * k, tip[2]);
                    d = (tip - root).unit();
                    l = (tip - root).len() / s;
                }
                let mut nrm = (if j == 0 { d.cross(side * sx) } else { d.cross(up) }).unit();
                if nrm.dot(back) < 0.0 {
                    nrm = -nrm;
                }
                let w = nrm.cross(d).unit();
                let poly = {
                    let mut all: Vec<(f64, f64)> = vec![(0.0, -0.25 * s)];
                    all.extend(
                        linspace(0.1, 1.0, 8)
                            .map(|u| (l * s * u, ww * s * (PI * u).sin().powf(if j != 0 { 0.7 } else { 0.9 }) * (1.0 - 0.3 * u)))
                            .collect::<Vec<_>>(),
                    );
                    all.extend(
                        linspace(0.95, 0.1, 7)
                            .map(|u| (l * s * u, -0.45 * ww * s * (PI * u).sin().powf(0.8)))
                            .collect::<Vec<_>>(),
                    );
                    all
                };
                f.add(Plate::new(root, d, w, &poly, t).rounded(0.15), 0.08); // membrane
                for vv in [0.0, 0.35, -0.2] {
                    // raised veins
                    let pts = linspace(0.05, 0.9, 6)
                        .map(|u| root + d * (l * s * u) + w * (vv * ww * s * (PI * u).sin()) + nrm * t * 0.45)
                        .collect::<Vec<_>>();
                    biped::tube(f, &pts, &vec![cfg.r_feature(0.15); pts.len()], 0.04, false);
                }
            }
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 0.86, 0.0, false, 56, (2.0, 3.0), 37);
        if !["helm"].contains(&cover) && !(cover == "hood" && hero.class.key != "rogue") {
            hd = {
                let mut all: Vec<Op> = hd;
                all.extend(variants_race::pointed_ear_ops(cfg, hero, p, 1.0, 0.7, 0.5, 0.48));
                all
            };
        }
        (hb, hd, p)
    }
}
