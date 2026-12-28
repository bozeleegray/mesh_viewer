//! Githyanki: tall, slender and gaunt (5e: speckled skin in yellow, green or brown shades), a lean face with
//! pronounced cheekbones, a small flattened nose with slit nostrils, and pointed ears swept back whose rear
//! edge is serrated; hair drawn back into a knot at the crown.
//! Sources (#1320): dnd5e.wikidot.com/lineage:githyanki; greyhawkonline.com/greyhawkwiki/Gith_(race).
use crate::Cfg;
use crate::geom::{basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Local, Op, Sphere, add, sub};

pub const RACE: Race = Race {
    body: Body { scale: 1.05, head_scale: 1.04, bulk: 0.84, leg_mul: 1.04, arm_mul: 1.04, chest_mul: 0.9, ..Body::HUMAN },
    ..Race::new("githyanki", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 0.84, 0.15, false, 36, (0.9, 1.4), 23);
        let hs = hero.hs;
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(gith_face(hero, p));
            all
        };
        if !["helm", "hood"].contains(&cover) {
            hd.extend(gith_ears(cfg, hero, p, true));
        }
        if ["none", "circlet", "goggles"].contains(&cover) {
            hd.push(add(Ellipsoid(p.p(v(0.0, 0.9, 1.75)), v(0.62, 0.62, 0.55) * hs, hero.rh), 0.2)); // crown knot
            hd.push(add(Sphere(p.p(v(0.0, 1.0, 2.25)), 0.42 * hs), 0.15));
        }
        (hb, hd, p)
    }
}

/// Shared gith face: cheekbone ridges, a small flattened nose with slit nostrils, a narrow mouth line.
pub fn gith_face(hero: &Hero, p: Local) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let mut ops: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p.p(v(sx * 0.95, -1.62, -0.3)), v(0.55, 0.38, 0.3) * hs, rh), 0.2));
    }
    ops.push(add(Ellipsoid(p.p(v(0.0, -2.08, -0.45)), v(0.42, 0.3, 0.36) * hs, rh), 0.18)); // flat nose
    for sx in [-1.0, 1.0] {
        ops.push(sub(Cone(p.p(v(sx * 0.17, -2.36, -0.66)), p.p(v(sx * 0.27, -2.26, -0.6)), 0.09 * hs, 0.09 * hs), 0.04));
    }
    ops
}

/// Pointed ears swept back; a serrated ear carries three blunt points along its rear edge.
pub fn gith_ears(cfg: &Cfg, hero: &Hero, p: Local, serrated: bool) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let mut ops: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = p.p(v(sx * 1.9, 0.3, -0.25));
        let tip = root + rh * v(sx * 0.7, 1.25, 0.75) * hs;
        let nr = (rh * v(sx * 0.5, -1.0, 0.1)).unit();
        ops.push(add(Ellipsoid(root.lerp(tip, 0.42), v(0.5 * hs, cfg.pick(0.6, 0.7), 0.78 * hs), basis(tip - root, nr)), 0.12));
        ops.push(add(Cone(root.lerp(tip, 0.5), tip, cfg.r_feature(0.32), cfg.r_feature(0.24)), 0.1));
        if serrated {
            let back = (rh * v(0.0, 0.6, -1.0)).unit();
            for t in [0.3, 0.52, 0.74] {
                let c = root.lerp(tip, t) + back * 0.42 * hs;
                ops.push(add(Cone(c - back * 0.3 * hs, c + back * 0.2 * hs, cfg.r_feature(0.3), cfg.r_feature(0.27)), 0.06));
            }
        }
    }
    ops
}
