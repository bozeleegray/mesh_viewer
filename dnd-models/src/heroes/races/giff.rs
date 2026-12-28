//! Giff: hippopotamus-folk of wildspace, huge and heavy: a hippo head (a massive, broad, squared muzzle with
//! nostrils raised on top, small eyes and small rounded ears set high, a wide mouth line with two short lower
//! tusks), a thick neck and a heavy body.
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Local, Op, Sphere, add, sub};

pub const RACE: Race = Race {
    body: Body {
        scale: 1.12,
        head_scale: 1.08,
        bulk: 1.25,
        chest_mul: 1.15,
        belly: 0.8,
        span_mul: 1.06,
        hand_mul: 1.12,
        ..Body::HUMAN
    },
    flags: &["muzzle"],
    headgear: &["circlet", "skullcap", "none"],
    skull: (v(0.0, 0.3, 0.4), v(1.8, 1.9, 1.6)),
    ..Race::new("giff", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        // massive muzzle
        // thick neck
        let body = vec![
            add(e(v(0.0, 0.3, 0.4), v(1.8, 1.9, 1.6)), 0.0),
            add(e(v(0.0, -1.7, -0.6), v(1.75, 1.6, 1.35)), 0.6),
            add(e(v(0.0, -2.4, -0.4), v(1.6, 0.9, 1.1)), 0.4),
            add(e(v(0.0, 0.6, -1.7), v(1.9, 1.6, 1.4)), 0.8),
        ];
        let mut det = vec![
            sub(Cone(p.p(v(-1.5, -2.0, -1.0)), p.p(v(0.0, -3.25, -1.0)), 0.08 * hs, 0.08 * hs), 0.03),
            sub(Cone(p.p(v(0.0, -3.25, -1.0)), p.p(v(1.5, -2.0, -1.0)), 0.08 * hs, 0.08 * hs), 0.03),
        ];
        for sx in [-1.0, 1.0] {
            det.push(add(Sphere(p.p(v(sx * 0.55, -2.6, 0.55)), 0.34 * hs), 0.12)); // raised nostril mound
            det.push(sub(Sphere(p.p(v(sx * 0.55, -2.8, 0.7)), 0.13 * hs), 0.02));
            det.push(add(Sphere(p.p(v(sx * 1.05, -0.9, 0.9)), 0.3 * hs), 0.06)); // small high eye
            if !["helm"].contains(&cover) {
                det.push(add(e(v(sx * 1.2, 0.7, 1.6), v(0.35, 0.3, 0.45)), 0.1)); // small ear
            }
            det.push(add(
                Cone(p.p(v(sx * 0.9, -2.75, -1.3)), p.p(v(sx * 1.0, -3.0, -0.75)), cfg.r_feature(0.24 * hs).max(0.34), 0.32),
                0.06,
            )); // tusk
        }
        (body, det, p)
    }
}
