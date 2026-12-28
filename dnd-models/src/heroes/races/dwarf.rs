//! Dwarf: stout and broad: short legs and arms, a long torso, wide shoulders, a deep chest and a big head with a broad
//! fleshy nose, a heavy brow and bushy brows. The beard flows down the chest into two plaits bound with rings; casters and
//! musicians, whose hands work in front of the chest, wear it shorter and forked.
use super::human::natural_head;
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::dwarf::{belt_top, face_features};
use crate::kits::townsfolk;
use crate::models::dwarf_cleric::beard_and_plaits;
use crate::sdf::{Cone, Field, Local, Op};
use crate::{Cfg, Result};

pub const BODY: Body = Body {
    head_scale: 1.16,
    torso_mul: 0.84,
    leg_mul: 0.58,
    arm_mul: 0.8,
    span_mul: 1.22,
    bulk: 1.12,
    chest_mul: 1.08,
    belly: 0.3,
    hand_mul: 1.05,
    ..Body::HUMAN
};

const SHORT_BEARD: [&str; 5] = ["bard", "artificer", "sorcerer", "warlock", "monk"];

pub const RACE: Race = Race { body: BODY, ..Race::new("dwarf", || Box::new(Kit)) };

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        natural_head(cfg, hero, cover, 1.15, 0.8, true, 50, (1.0, 1.6), 11)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        face_and_beard(cfg, f, hero, p);
        Ok(())
    }
}

/// Dwarven features and the beard that suits the class.
pub fn face_and_beard(cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local) {
    face_features(cfg, f, &hero.j);
    if SHORT_BEARD.contains(&hero.class.key) {
        short_beard(cfg, f, hero, p);
    } else {
        let end = belt_top(&hero.j, cfg.fdm_min(1.15, 1.5)) + 0.15;
        beard_and_plaits(cfg, f, &hero.j, &|q| p.p(q), end, 2.25 * hero.s, hero.seed);
    }
}

/// Beard over the cheeks and the jaw with a forked point, a parted moustache, strand grooves and a combed texture.
fn short_beard(cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local) {
    let (hs, rh) = (hero.hs, hero.rh);
    let p = |x: f64, y: f64, z: f64| l.p(v(x, y, z));
    f.add(l.ball(v(0.0, -1.55, -1.95), v(1.75, 0.98, 1.05)), 0.4);
    f.add(l.ball(v(0.0, -1.75, -2.75), v(1.35, 0.85, 1.0)), 0.4);
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 1.32, -1.05, -1.35), v(0.56, 0.82, 1.08)), 0.35);
        f.add(l.ball(v(sx * 1.62, -0.2, -0.6), v(0.36, 0.56, 0.86)), 0.3);
        f.add(l.ball(v(sx * 0.45, -1.85, -3.4), v(0.5, 0.55, 0.7)), 0.3); // forked point
        let (a0, a1, a2) = (p(sx * 0.08, -2.64, -1.2), p(sx * 0.78, -2.5, -1.45), p(sx * 1.05, -2.32, -2.25));
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), 0.1);
        f.add(Cone(a1, a2, 0.27 * hs, cfg.r_feature(0.15 * hs)), 0.08);
    }
    if cfg.fdm {
        return;
    }
    f.sub(Cone(p(0.0, -2.6, -3.0), p(0.0, -2.3, -3.9), 0.07 * hs, 0.07 * hs), 0.04);
    for x in linspace(-1.6, 1.6, 15) {
        let dir = rh * v(x * 0.35, -1.0, 0.0).unit();
        let from = |z: f64| p(x * (1.0 - 0.3 * (-1.5 - z) / 2.3), -0.6, z);
        let pts: Vec<V3> = linspace(-1.5, -3.8, 8).filter_map(|z| f.surface_point(from(z), dir, 5.0 * hs)).collect();
        for w in pts.windows(2).filter(|w| (w[1] - w[0]).len() < 0.9) {
            f.sub(Cone(w[0], w[1], 0.06, 0.06), 0.03);
        }
    }
    let beard = |q: V3| {
        let q = l.inv(q);
        q[1] < -0.3 && q[2] < -1.7 && q[2] > -4.0 && q[0].abs() < 1.9
    };
    townsfolk::texture(f, beard, 0.05, 0.12, hero.seed + 6, v(1.4, 1.4, 0.4), 0.25);
}
