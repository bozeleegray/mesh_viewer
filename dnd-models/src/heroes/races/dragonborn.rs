//! Dragonborn: tall and broad, born of dragons. The lizardfolk kit's reptile head (a flat skull table, a long
//! scaled snout with a rostrum, a separate lower jaw under the lip line, rows of teeth, raised nostrils, brow
//! ridges over lidded eyes, tympana) raised on a thick dragon neck, two long horns swept back from the skull
//! table and a frill of three spines on each side behind the jaw; shingled scales on the neck, fine granules
//! on the head; clawed hands with talons.
use super::beast;
use crate::geom::{V3, rot, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::bones::bezier_tube;
use crate::kits::fur::Cap;
use crate::kits::lizard;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

/// Scales of the body and of the head.
const S: f64 = 1.08;
const HS: f64 = S * 1.12;
/// The neck raises the head by this much (mm).
const LIFT: V3 = v(0.0, -0.15, 1.7 * S);

pub const RACE: Race = Race {
    body: Body { scale: S, head_scale: 1.12, bulk: 1.1, chest_mul: 1.08, hand_mul: 1.08, ..Body::HUMAN },
    flags: &["muzzle", "horns"],
    headgear: &["circlet", "none"],
    skull: (v(0.0, 1.05 / HS, 0.6 / HS), v(1.7 / HS, 1.85 / HS, 1.3 / HS)),
    skull_lift: LIFT,
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.7);
        Ok(())
    },
    ..Race::new("dragonborn", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones: the capsule of the head and the top of the neck.
#[derive(Default)]
struct Kit {
    head: Cap,
    neck: V3,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let c = hero.j.head + hero.rh * v(0.0, 0.4, 0.3) + LIFT;
        let l = Local { c, r: hero.rh * rot(0.08_f64.to_degrees(), 0.0, 0.0), s: 1.0 };
        let (mut body, head) = lizard::head_ops(l.c, l.r);
        self.head = head;
        self.neck = l.p(v(0.0, 1.2, -0.7));
        body.push(add(Cone(hero.j.neck - hero.up_c * 0.6 * hero.s, self.neck, 1.75 * hero.s * hero.body.bulk, 1.5), 0.8));
        if cfg.fdm {
            body.push(add(Ellipsoid(l.p(v(0.0, -1.6, -0.95)), v(0.9, 2.4, 0.62), l.r), 0.2));
        }
        (body, Vec::new(), l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let neck = (hero.j.neck - hero.up_c * 1.2 * hero.s, self.neck, 2.3 * hero.s);
        beast::scales(cfg, f, hero, &[neck], &[self.head], hero.seed);
        lizard::head_details(cfg, f, l.c, l.r);
        for sx in [-1.0, 1.0] {
            let p = |x: f64, y: f64, z: f64| l.p(v(sx * x, y, z));
            let (r0, r1) = (cfg.r_feature(0.5), cfg.r_feature(0.3));
            f.apply_each(&bezier_tube(p(0.85, 1.2, 0.95), p(1.25, 2.6, 1.55), p(1.45, 3.9, 2.45), r0, r1, 10, 0.12));
            // frill behind the jaw
            for (a, b, r) in [
                (p(1.45, 1.0, -0.35), p(2.0, 2.7, -0.15), 0.36),
                (p(1.3, 1.2, -0.95), p(1.75, 2.75, -1.25), 0.32),
                (p(1.05, 1.3, -1.45), p(1.35, 2.6, -2.0), 0.3),
            ] {
                f.add(Cone(a, b, cfg.r_feature(r + 0.04), cfg.r_feature(0.28)), 0.1);
            }
        }
        Ok(())
    }
}
