//! Grung: small, poisonous frog-folk: Small (14 mm to the crown) with a big, wide, flat frog head (a broad
//! mouth line from cheek to cheek, bulging eyes high on the head with lids, nostril bumps, a throat pouch),
//! smooth skin with a few glands, long thin limbs, sticky toe pads on the fingers' backs, and long webbed frog
//! feet.
use crate::geom::{V3, basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body {
        scale: 0.56,
        head_scale: 1.7,
        torso_mul: 0.9,
        leg_mul: 1.05,
        arm_mul: 1.05,
        bulk: 0.9,
        ankle: 1.3,
        hand_mul: 1.1,
        ..Body::HUMAN
    },
    flags: &["muzzle"],
    feet: "bare",
    headgear: &["circlet", "goggles", "none"],
    skull: (v(0.0, -0.2, -0.6), v(2.1, 2.0, 1.3)),
    ..Race::new("grung", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, g, s) = (hero.j, hero.g, hero.s);
        for sx in [-1.0, 1.0] {
            let an = jj.ankle[sx];
            let fw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
            let side = fw.cross(v(0.0, 0.0, 1.0));
            let base = v(an[0], an[1], g + 0.35 * s);
            f.add(Cone(an, base, 0.55 * s, 0.6 * s), 0.3);
            let mut tips: Vec<V3> = Vec::new();
            for j in [-1.0, -0.35, 0.35, 1.0] {
                let d = (fw + side * j * 0.45).unit();
                let tip = base + d * 2.6 * s;
                f.add(Cone(base, tip, cfg.r_feature(0.32 * s), cfg.r_feature(0.22 * s)), 0.15);
                f.add(Sphere(tip, cfg.r_feature(0.36 * s)), 0.08); // toe pad
                tips.push(tip);
            }
            let web = (0..3).map(|i| (tips[i] + tips[i + 1]) / 2.0 * 0.6 + base * 0.4).collect::<Vec<_>>();
            for w in web.iter().copied() {
                f.add(Ellipsoid(w, v(0.9 * s, 0.9 * s, cfg.pick(0.3, 0.5)), basis(v(0.0, 0.0, 1.0), fw)), 0.15); // webbing
            }
        }
        Ok(())
    }

    fn head(&mut self, _cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head + rh * v(0.0, -0.2, -0.6) * hs;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        // wide flat head
        // throat pouch
        let body = vec![
            add(e(v(0.0, 0.0, 0.0), v(2.1, 2.0, 1.3)), 0.0),
            add(e(v(0.0, -0.8, -0.6), v(1.9, 1.6, 0.85)), 0.5),
            add(e(v(0.0, 0.2, -1.1), v(1.4, 1.2, 0.8)), 0.5),
        ];
        let mut det = vec![
            sub(Cone(p.p(v(-1.9, -0.6, -0.55)), p.p(v(0.0, -2.25, -0.55)), 0.08 * hs, 0.08 * hs), 0.03),
            sub(Cone(p.p(v(0.0, -2.25, -0.55)), p.p(v(1.9, -0.6, -0.55)), 0.08 * hs, 0.08 * hs), 0.03),
        ]; // wide mouth line
        for sx in [-1.0, 1.0] {
            det.push(add(Sphere(p.p(v(sx * 0.95, -0.7, 1.0)), 0.62 * hs), 0.2)); // bulging eye
            det.push(add(e(v(sx * 0.95, -0.75, 1.35), v(0.6, 0.55, 0.22)), 0.06)); // lid
            det.push(add(Sphere(p.p(v(sx * 0.3, -2.05, 0.2)), 0.16 * hs), 0.05)); // nostril bump
            for g in 0..2 {
                det.push(add(Sphere(p.p(v(sx * (1.2 + 0.4 * g as f64), 0.4 + 0.5 * g as f64, 0.7)), 0.18 * hs), 0.06)); // glands
            }
        }
        (body, det, p)
    }
}
