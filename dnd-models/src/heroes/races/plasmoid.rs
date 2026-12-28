//! Plasmoid: amorphous ooze-folk holding a humanoid shape: a smooth, featureless, gently drooping head
//! with two eye-spots and a faint mouth, a body surface rippled and dripping: drips running down from the jaw
//! and the hands, and the feet spreading into puddles on the base.
use crate::geom::{M3, V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::townsfolk;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.0, head_scale: 1.14, bulk: 1.05, chest_mul: 1.02, belly: 0.4, ..Body::HUMAN },
    flags: &["bald"],
    feet: "bare",
    headgear: &["circlet", "goggles", "hat", "cap", "hood", "none"],
    hand_detail: hand_detail,
    ..Race::new("plasmoid", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn feet(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, g, s) = (hero.j, hero.g, hero.s);
        for sx in [-1.0, 1.0] {
            let an = j.ankle[sx];
            f.add(Cone(an + v(0.0, 0.0, 0.4 * s), v(an[0], an[1], g + 0.3), 0.85 * s, 1.0 * s), 0.4);
            f.add(Ellipsoid(v(an[0], an[1] - 0.6 * s, g + 0.2), v(1.6, 2.0, 0.4) * s, M3::ID), 0.5); // puddle
        }
        Ok(())
    }

    fn head(&mut self, _cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let body = vec![add(e(v(0.0, 0.1, 0.2), v(1.9, 2.1, 2.2)), 0.0), add(e(v(0.0, -0.4, -1.1), v(1.85, 1.8, 1.6)), 0.8)]; // drooping
        let mut det = vec![sub(Cone(p.p(v(-0.4, -2.05, -1.0)), p.p(v(0.4, -2.05, -1.0)), 0.06 * hs, 0.06 * hs), 0.03)];
        for sx in [-1.0, 1.0] {
            det.push(sub(Sphere(p.p(v(sx * 0.6, -2.0, 0.1)), 0.3 * hs), 0.15)); // eye-spot
            det.push(add(Sphere(p.p(v(sx * 0.6, -1.85, 0.1)), 0.22 * hs), 0.06));
        }
        (body, det, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        if !cfg.fdm {
            let cc = hero.j.head;
            let where_ = |x: V3| (rh.inv(x - cc) / hs).len() < 2.8;
            townsfolk::texture(f, where_, 0.05, 0.7, hero.seed, v(1.0, 1.0, 1.0), 0.3); // gentle ripples
        }
        for x in [-1.0, 0.2, 0.9] {
            // drips from the jaw
            let q = f.surface_point(p.p(v(x, -0.6, -1.8)), rh * v(0.0, -0.3, -1.0), 4.0 * hs);
            if let Some(q) = q {
                f.add(Cone(q, q - v(0.0, 0.0, 0.8 * hs), 0.36 * hs, 0.3), 0.2);
                f.add(Sphere(q - v(0.0, 0.0, 0.85 * hs), 0.34 * hs), 0.1);
            }
        }
        Ok(())
    }
}

pub fn hand_detail(_cfg: &Cfg, f: &mut Field, hero: &Hero, c: V3, _axis: V3, _back: V3) -> Result<()> {
    f.add(Cone(c, c - v(0.0, 0.0, 1.0 * hero.s), 0.4 * hero.s, 0.3), 0.2);
    f.add(Sphere(c - v(0.0, 0.0, 1.05 * hero.s), 0.34 * hero.s), 0.1);
    Ok(())
}
