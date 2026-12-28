//! Shifter: humanoids with a bestial heritage: human proportions, a little rangier; a feral face (a heavier
//! brow, a broad flat nose, prominent canines over the lower lip), tufted pointed ears swept back, thick
//! sideburns flaring down the jaw into a ruff, and a wild mane of hair.
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::beast as beast_race;
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.05, head_scale: 1.12, bulk: 1.0, arm_mul: 1.03, ..Body::HUMAN },
    hand_detail: hand_detail,
    ..Race::new("shifter", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 1.1, 0.3, false, 70, (1.8, 2.8), 27);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![
                add(e(v(0.0, -1.98, 0.5), v(1.4, 0.45, 0.36)), 0.25),
                add(e(v(0.0, -2.45, -0.6), v(0.62, 0.38, 0.36)), 0.2),
            ]);
            all
        };
        for sx in [-1.0, 1.0] {
            hd.push(add(
                Cone(
                    p.p(v(sx * 0.38, -2.25, -1.38)),
                    p.p(v(sx * 0.4, -2.28, -1.85)),
                    cfg.r_feature(0.15 * hs),
                    cfg.r_feature(0.07),
                ),
                0.03,
            )); // canine
            if !["helm"].contains(&cover) {
                hd.push(add(e(v(sx * 1.45, -0.9, -1.4), v(0.5, 0.75, 1.1)), 0.35)); // sideburn
                hd.push(add(e(v(sx * 1.2, -0.6, -2.4), v(0.6, 0.7, 0.7)), 0.35)); // ruff
            }
        }
        if !["helm", "hood"].contains(&cover) {
            hd.extend(variants_race::pointed_ear_ops(cfg, hero, p, 0.9, 0.5, 0.75, 0.55));
            for sx in [-1.0, 1.0] {
                let tip = p.p(v(sx * 1.92, 0.25, -0.3)) + rh * v(sx * 0.95 * 0.9, 0.75 * 0.9, 0.5 * 0.9) * hs;
                hd.push(add(Cone(tip, tip + rh * v(sx * 0.1, 0.2, 0.45) * hs, cfg.r_feature(0.18), cfg.r_feature(0.1)), 0.04)); // ear tuft
            }
        }
        (hb, hd, p)
    }
}

pub fn hand_detail(cfg: &Cfg, f: &mut Field, hero: &Hero, c: V3, axis: V3, back: V3) -> Result<()> {
    beast_race::claws(cfg, f, hero, c, axis, back, 0.35);
    Ok(())
}
