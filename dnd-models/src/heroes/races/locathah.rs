//! Locathah: fish-folk: a fish head (a broad, rounded skull flowing into the neck, a wide mouth with thick
//! lips, round lidless eyes on the sides, a dorsal fin from the crown down the back of the neck, fanned cheek
//! fins), fine scales over the head and neck, gill slits, webbed hands and bare webbed feet.
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::beast as beast_race;
use crate::heroes::races::sea_elf as sea_elf_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::prims::Plate;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.0, head_scale: 1.12, bulk: 1.02, chest_mul: 1.04, ..Body::HUMAN },
    flags: &["muzzle"],
    feet: "bare",
    headgear: &["circlet", "goggles", "none"],
    skull: (v(0.0, 0.3, 0.0), v(1.8, 2.2, 1.9)),
    hand_detail: sea_elf_race::hand_detail,
    ..Race::new("locathah", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    c: V3,
}

impl RaceKit for Kit {
    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        beast_race::clawed_feet(cfg, f, hero, 1.15, 3);
        Ok(())
    }

    fn head(&mut self, _cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head + rh * v(0.0, 0.1, -0.2) * hs;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let body = vec![
            add(e(v(0.0, 0.2, 0.2), v(1.8, 2.2, 1.9)), 0.0),
            add(e(v(0.0, -1.2, -0.5), v(1.55, 1.3, 1.35)), 0.6),
            add(e(v(0.0, 0.8, -1.6), v(1.7, 1.5, 1.3)), 0.8),
        ]; // flowing into the neck
        // thick upper lip
        // lower lip
        let mut det = vec![
            add(e(v(0.0, -2.35, -0.95), v(0.95, 0.38, 0.3)), 0.12),
            add(e(v(0.0, -2.25, -1.35), v(0.9, 0.38, 0.32)), 0.12),
            sub(Cone(p.p(v(-0.9, -2.55, -1.15)), p.p(v(0.9, -2.55, -1.15)), 0.08 * hs, 0.08 * hs), 0.03),
        ];
        for sx in [-1.0, 1.0] {
            det.push(add(Sphere(p.p(v(sx * 1.35, -1.25, 0.4)), 0.5 * hs), 0.08)); // round side eye
            det.push(sub(Sphere(p.p(v(sx * 1.72, -1.35, 0.45)), 0.14 * hs), 0.02)); // pupil
        }
        self.c = cc;
        (body, det, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        let t = cfg.pick(0.6, 0.9);
        beast_race::scales(
            cfg,
            f,
            hero,
            &[],
            &[(p.p(v(0.0, 0.2, 0.2)), p.p(v(0.0, -1.5, -0.6)), 2.2 * hs), (hero.j.neck, p.p(v(0.0, 0.8, -1.6)), 1.8 * hero.s)],
            hero.seed,
        );
        let pts = linspace(0.0, 1.0, 6).map(|u| p.p(v(0.0, -0.6 + 2.0 * u, 2.0 - 2.6 * u.powf(1.5)))).collect::<Vec<_>>();
        for (i, (a, b)) in pts.windows(2).map(|q| (q[0], q[1])).enumerate() {
            // dorsal fin
            let up = (a.lerp(b, 0.5) - p.p(v(0.0, 0.4, -0.4))).unit();
            let hgt = (0.9 - 0.12 * i as f64) * hs;
            let lg = (b - a).len();
            f.add(
                Plate::new(
                    a.lerp(b, 0.5),
                    (b - a).unit(),
                    up,
                    &[(-lg / 2.0 - 0.1, -0.3), (lg / 2.0 + 0.1, -0.3), (lg / 2.0, hgt * 0.7), (-lg / 2.0, hgt)],
                    t,
                )
                .rounded(0.12),
                0.08,
            );
        }
        for sx in [-1.0, 1.0] {
            // fanned cheek fins
            let root = p.p(v(sx * 1.6, -0.2, -0.6));
            for (_j, (dy, dz)) in [(0.9, 0.6), (1.2, 0.0), (0.9, -0.6)].into_iter().enumerate() {
                let tip = root + rh * v(sx * 0.6, dy, dz) * hs;
                f.add(Cone(root, tip, cfg.r_feature(0.2 * hs), cfg.r_feature(0.12)), 0.06);
            }
            f.add(Ellipsoid(root + rh * v(sx * 0.35, 0.7, 0.0) * hs, v(cfg.pick(0.16, 0.5), 0.8 * hs, 0.75 * hs), rh), 0.08);
        }
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        sea_elf_race::extras(cfg, f, hero)
    }
}
