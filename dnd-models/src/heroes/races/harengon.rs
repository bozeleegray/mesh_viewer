//! Harengon: rabbit-folk of the Feywild: a rounded rabbit head (a short, soft muzzle with a split upper lip,
//! a small nose, puffed cheeks, big eyes set to the sides) with long upright ears cupped in front, fur over the
//! head, a round tail, and long bare rabbit feet.
use crate::geom::{M3, V3, basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur;
use crate::kits::fur::FurRegion;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 0.98, head_scale: 1.14, bulk: 0.95, leg_mul: 1.03, foot_mul: 1.3, ..Body::HUMAN },
    flags: &["muzzle"],
    feet: "bare",
    headgear: &["circlet", "goggles", "none"],
    skull: (v(0.0, 0.2, 0.3), v(1.65, 1.9, 1.7)),
    ..Race::new("harengon", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    p: Local,
}

impl RaceKit for Kit {
    fn extras(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        f.add(Sphere(hero.pp(v(0.0, 2.4, 0.4)), 0.95 * hero.s), 0.4); // round tail
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, g, s) = (hero.j, hero.g, hero.s);
        for sx in [-1.0, 1.0] {
            let an = jj.ankle[sx];
            let fw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
            let m = basis(v(0.0, 0.0, 1.0), fw);
            let c = v(an[0], an[1], g + 0.55 * s) + fw * 1.4 * s;
            f.add(Cone(an, c - fw * 1.2 * s, 0.7 * s, 0.75 * s), 0.4);
            f.add(Ellipsoid(c, v(0.85, 2.4, 0.6) * s, m), 0.4); // long foot
            for j in [-1.0, 0.0, 1.0] {
                let t = c + fw * 2.0 * s + fw.cross(v(0.0, 0.0, 1.0)) * j * 0.45 * s;
                f.add(Sphere(t - v(0.0, 0.0, 0.12 * s), cfg.r_feature(0.34 * s)), 0.15); // toes
            }
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let body = vec![
            add(e(v(0.0, 0.2, 0.3), v(1.65, 1.9, 1.7)), 0.0),
            add(e(v(0.0, -1.45, -0.6), v(1.05, 1.0, 0.85)), 0.6),
            add(e(v(0.0, -0.3, -1.1), v(1.3, 1.2, 0.9)), 0.6),
        ]; // soft muzzle
        // nose
        // split lip
        let mut det = vec![
            add(Sphere(p.p(v(0.0, -2.35, -0.35)), 0.26 * hs), 0.1),
            sub(Cone(p.p(v(0.0, -2.4, -0.6)), p.p(v(0.0, -2.25, -1.1)), 0.07 * hs, 0.07 * hs), 0.03),
        ];
        for sx in [-1.0, 1.0] {
            det.push(add(e(v(sx * 0.55, -1.95, -0.85), v(0.5, 0.45, 0.42)), 0.2)); // puffed cheek
            det.push(sub(Sphere(p.p(v(sx * 1.1, -1.15, 0.35)), 0.42 * hs), 0.1));
            det.push(add(Sphere(p.p(v(sx * 1.05, -1.0, 0.33)), 0.38 * hs), 0.04)); // big side eye
            if !["helm", "hood"].contains(&cover) {
                let root = p.p(v(sx * 0.6, 0.5, 1.55));
                let tip = p.p(v(sx * 1.0, 1.3, 5.2));
                let nr = (rh * v(sx * 0.2, -1.0, 0.1)).unit();
                let m = basis(nr, tip - root);
                det.push(add(
                    Ellipsoid(
                        root.lerp(tip, 0.5),
                        v(0.7 * hs, if !cfg.fdm { 0.42 } else { 0.55 }, 1.95 * hs),
                        M3([m.0[0], m.0[2], m.0[1]]),
                    ),
                    0.2,
                ));
                if !cfg.fdm {
                    det.push(sub(
                        Ellipsoid(root.lerp(tip, 0.55) + nr * 0.3, v(0.4 * hs, 0.2, 1.4 * hs), M3([m.0[0], m.0[2], m.0[1]])),
                        0.1,
                    )); // cupped inner ear
                }
            }
        }
        self.p = p;
        (body, det, p)
    }

    fn head_detail(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let hs = hero.hs;
        fur::fur_pass(
            f,
            &[FurRegion::new(
                &[(p.p(v(0.0, 0.6, 0.6)), p.p(v(0.0, -1.6, -0.6)), 2.4 * hs)],
                hero.rh * v(0.0, 1.0, 0.2),
                0.34,
                2.2,
                0.08,
                hero.seed,
            )],
            &FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.4, 2.4, 0.0, hero.seed + 1),
            &[],
            0.9,
        );
        Ok(())
    }
}
