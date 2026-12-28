//! Kobold: Small draconic reptiles (15 mm to the crown, long tail): a reptilian head (a rounded braincase, a
//! long tapering snout with raised nostrils over a separate lower jaw, brow ridges over round eyes, a row of
//! small spines down the crown) with two horns swept back from the skull table; shingled scales on the head,
//! neck and tail; a long tapering tail lying on the base; clawed hands and bare clawed feet.
use super::beast;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::bones::bezier_tube;
use crate::sdf::{Cone, Field, Local, Op, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body {
        scale: 0.6,
        head_scale: 1.45,
        torso_mul: 0.95,
        leg_mul: 0.95,
        bulk: 0.92,
        ankle: 1.3,
        hand_mul: 1.1,
        ..Body::HUMAN
    },
    flags: &["muzzle", "horns", "tail"],
    feet: "bare",
    headgear: &["circlet", "goggles", "none"],
    skull: (v(0.0, 0.3, 0.3), v(1.4, 1.55, 1.3)),
    hand_detail: |cfg, f, hero, c, axis, back| {
        beast::claws(cfg, f, hero, c, axis, back, 0.55);
        Ok(())
    },
    ..Race::new("kobold", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    tail: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let hs = hero.hs;
        let l = Local { c: hero.j.head, r: hero.rh, s: hs };
        let body = vec![
            add(l.ball(v(0.0, 0.3, 0.3), v(1.4, 1.55, 1.3)), 0.0),
            add(l.ball(v(0.0, -1.55, -0.3), v(0.78, 1.7, 0.62)), 0.55), // snout
            add(l.ball(v(0.0, -3.0, -0.25), v(0.58, 0.55, 0.5)), 0.35), // rostrum
            add(l.ball(v(0.0, -1.3, -0.88), v(0.62, 1.55, 0.3)), 0.15), // lower jaw
            add(l.ball(v(0.0, 0.4, -0.8), v(1.2, 1.0, 0.8)), 0.5),      // jaw muscles
        ];
        let mut det = vec![sub(l.cone(v(-0.62, -2.2, -0.62), v(0.62, -2.2, -0.62), 0.06, 0.06), 0.03)];
        for sx in [-1.0, 1.0] {
            det.push(add(l.ball(v(sx * 0.62, -0.9, 0.55), v(0.48, 0.55, 0.28)), 0.15)); // brow ridge
            det.push(sub(l.sphere(v(sx * 0.75, -1.05, 0.25), 0.36), 0.1));
            det.push(add(l.sphere(v(sx * 0.75, -0.9, 0.22), 0.3), 0.04));
            det.push(add(l.sphere(v(sx * 0.28, -3.35, 0.1), 0.18), 0.06)); // raised nostril
            det.push(sub(l.sphere(v(sx * 0.28, -3.48, 0.12), 0.08), 0.02));
            let horn = [v(sx * 0.55, -0.1, 0.8), v(sx * 1.05, 1.9, 1.7), v(sx * 1.55, 3.5, 0.9)].map(|q| l.p(q));
            det.extend(bezier_tube(horn[0], horn[1], horn[2], cfg.r_feature(0.42 * hs), cfg.r_feature(0.17 * hs), 9, 0.08));
        }
        // crown spines
        for i in 0..4 {
            let q = v(0.0, 0.4 + 0.7 * i as f64, 1.45 - 0.25 * i as f64);
            let r = (cfg.r_feature(0.2 * hs), cfg.r_feature(0.12));
            det.push(add(Cone(l.p(q), l.p(q + v(0.0, 0.4, 0.5)), r.0, r.1), 0.05));
        }
        (body, det, l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let (s, neck) = (hero.s, hero.j.neck);
        let [root, middle, end] = [0, self.tail.len() / 2, self.tail.len() - 1].map(|i| self.tail[i]);
        let big = [(neck - hero.up_c * s, neck + hero.up_c * s, 1.6 * s), (root, middle, 1.4 * s)];
        let fine = [(l.p(v(0.0, 0.4, 0.3)), l.p(v(0.0, -2.9, -0.3)), 1.7 * l.s), (middle, end, s)];
        beast::scales(cfg, f, hero, &big, &fine, hero.seed);
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        self.tail = beast::tail_path(hero, 12.0, -1.0, 0.8);
        f.apply_each(&beast::tail_ops(cfg, &self.tail, cfg.r_haft(0.85 * hero.s), cfg.r_haft(0.4)));
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        beast::clawed_feet(cfg, f, hero, 1.15, 3);
        Ok(())
    }
}
