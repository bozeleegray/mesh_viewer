//! Gnome: Small (19 mm to the crown) with a very big head. The naturalistic head given gnomish features: a
//! big round nose with nostril wings, round rosy cheeks, raised arched brows, laugh lines at the eyes, a wide
//! upturned smile and small pointed ears; a short rounded beard with a curled, upturned moustache (some
//! characters are clean-shaven); short tousled hair when the head is bare.
use crate::Cfg;
use crate::geom::{V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Local, Op, Sphere, add, sub};

pub const RACE: Race = Race {
    body: Body { scale: 0.68, head_scale: 1.5, bulk: 1.04, belly: 0.35, ankle: 1.3, ..Body::HUMAN },
    ..Race::new("gnome", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let j = hero.j;
        let (hb, mut hd) = bandit::head_ops(cfg, &j, false, false, 1.05, 0.0, false);
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        hd.extend(gnome_face(cfg, hero, p, cover, BEARDED.contains(&hero.class.key), 0.62));
        if !hero.has("bald") && ["none", "circlet", "goggles", "hat", "cap", "skullcap"].contains(&cover) {
            let mut rng = Rng::new(hero.seed + 606);
            let full = ["none", "circlet", "goggles"].contains(&cover);
            hd.extend(townsfolk::hair_clumps(
                cfg,
                &|q| p.p(q),
                hero.hs,
                &mut rng,
                if full { 60 } else { 24 },
                v(0.2, 0.6, 2.3),
                false,
                if full { (1.2, 1.9) } else { (0.9, 1.3) },
                0.36,
                if full { 0.25 } else { 0.05 },
                human_race::CRANIUM,
            ));
        }
        (hb, hd, p)
    }
}

pub const BEARDED: [&str; 7] = ["artificer", "cleric", "druid", "wizard", "fighter", "barbarian", "bard"];

pub fn gnome_face(cfg: &Cfg, hero: &Hero, p: Local, cover: &str, beard: bool, nose: f64) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
    let mut face =
        vec![add(Sphere(p.p(v(0.0, -2.62, -0.62)), nose * hs), 0.2), add(e(v(0.0, -2.3, -0.1), v(0.36, 0.4, 0.5)), 0.2)];
    for sx in [-1.0, 1.0] {
        face.push(add(Sphere(p.p(v(sx * 0.38, -2.5, -0.92)), 0.3 * hs), 0.1));
        face.push(add(e(v(sx * 1.1, -1.78, -0.68), v(0.7, 0.55, 0.6)), 0.25));
        face.push(add(
            Cone(
                p.p(v(sx * 0.25, -2.2, 0.62)),
                p.p(v(sx * 0.65, -2.17, 0.9)),
                cfg.r_feature(0.13 * hs),
                cfg.r_feature(0.12 * hs),
            ),
            0.06,
        ));
        face.push(add(
            Cone(
                p.p(v(sx * 0.65, -2.17, 0.9)),
                p.p(v(sx * 1.08, -1.95, 0.72)),
                cfg.r_feature(0.12 * hs),
                cfg.r_feature(0.1 * hs),
            ),
            0.06,
        ));
        face.push(sub(Cone(p.p(v(sx * 0.98, -2.0, -0.12)), p.p(v(sx * 1.25, -1.8, 0.05)), 0.06 * hs, 0.06 * hs), 0.03));
        if !["helm", "hood"].contains(&cover) {
            let root = p.p(v(sx * 1.95, 0.2, -0.3));
            let tip = root + rh * v(sx * 0.95, 0.55, 0.55) * hs;
            let nr = (rh * v(sx * 0.4, -1.0, 0.1)).unit();
            face.push(add(
                Ellipsoid(root.lerp(tip, 0.4), v(0.5 * hs, cfg.pick(0.34, 0.5), 0.72 * hs), basis(tip - root, nr)),
                0.12,
            ));
            face.push(add(Cone(root.lerp(tip, 0.5), tip, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.1));
        }
    }
    if beard {
        face.push(add(e(v(0.0, -1.25, -1.85), v(1.6, 0.95, 1.0)), 0.35));
        face.push(add(e(v(0.0, -1.75, -2.35), v(0.95, 0.6, 0.62)), 0.3));
        for sx in [-1.0, 1.0] {
            face.push(add(
                Cone(
                    p.p(v(sx * 0.15, -2.55, -1.2)),
                    p.p(v(sx * 0.85, -2.3, -1.35)),
                    cfg.r_feature(0.24 * hs),
                    cfg.r_feature(0.18 * hs),
                ),
                0.08,
            ));
            face.push(add(
                Cone(
                    p.p(v(sx * 0.85, -2.3, -1.35)),
                    p.p(v(sx * 1.15, -2.05, -1.0)),
                    cfg.r_feature(0.18 * hs),
                    cfg.r_feature(0.13 * hs),
                ),
                0.06,
            ));
        }
    } else {
        let smile = linspace(-0.8, 0.8, 9)
            .map(|x| p.p(v(x, -2.3 - 0.18 * (1.0 - (x / 0.8).powi(2)), -1.72 + 0.32 * (x / 0.8).powi(2))))
            .collect::<Vec<_>>();
        face.extend(smile.windows(2).map(|q| (q[0], q[1])).map(|(a, b)| sub(Cone(a, b, 0.08 * hs, 0.08 * hs), 0.04)));
    }
    face
}
