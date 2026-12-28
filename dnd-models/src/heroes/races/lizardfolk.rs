//! Lizardfolk: reptilian humanoids, heavy and long-tailed. The lizardfolk kit's crocodilian head (a flat skull
//! table, a long snout with a bulbous rostrum, a separate lower jaw tucked under the overhanging upper jaw,
//! interlocking teeth, raised nostrils, brow ridges, slit-pupilled eyes with lids, tympana, jaw muscles and a
//! gular pouch) on a thick neck, a crest of dorsal spines from the crown down the neck, shingled scales on the
//! neck and tail and granules on the head, a thick tail lying round on the base, clawed hands and bare clawed
//! feet.
use super::beast;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur::Cap;
use crate::kits::lizard;
use crate::sdf::{Cone, Field, Local, Op, add};
use crate::{Cfg, Result};

/// Scales of the body and of the head.
const S: f64 = 1.06;
const HS: f64 = S * 1.1;
/// The neck raises the head by this much (mm).
const LIFT: V3 = v(0.0, 0.0, 0.6 * S);

pub const RACE: Race = Race {
    body: Body { scale: S, head_scale: 1.1, bulk: 1.06, chest_mul: 1.04, hand_mul: 1.06, ..Body::HUMAN },
    flags: &["muzzle", "tail"],
    feet: "bare",
    headgear: &["circlet", "none"],
    skull: (v(0.0, 1.15 / HS, 0.5 / HS), v(1.7 / HS, 1.85 / HS, 1.3 / HS)),
    skull_lift: LIFT,
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.6);
        Ok(())
    },
    ..Race::new("lizardfolk", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones: the capsule of the head, the top of the neck and the tail.
#[derive(Default)]
struct Kit {
    head: Cap,
    neck: V3,
    tail: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, _cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = Local { c: hero.j.head + hero.rh * v(0.0, 0.5, 0.2) + LIFT, r: hero.rh, s: 1.0 };
        let (mut body, head) = lizard::head_ops(l.c, l.r);
        self.head = head;
        self.neck = l.p(v(0.0, 1.2, -0.7));
        body.push(add(Cone(hero.j.neck - hero.up_c * 0.6 * hero.s, self.neck, 1.7 * hero.s * hero.body.bulk, 1.45), 0.8));
        (body, Vec::new(), l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let s = hero.s;
        let [root, middle, end] = [0, self.tail.len() / 2, self.tail.len() - 1].map(|i| self.tail[i]);
        let big = [(hero.j.neck - hero.up_c * 1.2 * s, self.neck, 2.2 * s), (root, middle, 1.8 * s)];
        beast::scales(cfg, f, hero, &big, &[self.head, (middle, end, 1.2 * s)], hero.seed);
        lizard::head_details(cfg, f, l.c, l.r);
        // dorsal spines from the crown down the neck
        for i in 0..6 {
            let t = i as f64 / 5.0;
            let q = l.p(v(0.0, 0.9 + 1.4 * t, 1.25 - 1.6 * t));
            let tip = q + l.r * v(0.0, 0.45, 0.7 - 0.3 * t);
            f.add(Cone(q - l.r * v(0.0, 0.0, 0.2), tip, cfg.r_feature(0.3 - 0.06 * t), cfg.r_feature(0.12)), 0.06);
        }
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        self.tail = beast::tail_path(hero, 14.0, 1.0, 0.9);
        f.apply_each(&beast::tail_ops(cfg, &self.tail, cfg.r_haft(1.4 * hero.s), cfg.r_haft(0.5)));
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        beast::clawed_feet(cfg, f, hero, 1.1, 3);
        Ok(())
    }
}
