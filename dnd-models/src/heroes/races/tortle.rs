//! Tortle: turtle-folk: a domed carapace on the back (raised scutes with grooved seams, a rim of marginal
//! scutes, a flared lower edge), a beaked turtle head (a rounded skull, a hooked horny beak, heavy-lidded eyes)
//! on a thick neck, scaly skin on the head and neck, thick limbs, and stubby bare clawed feet.
use crate::geom::{M3, V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::beast as beast_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::human;
use crate::kits::prims::{Inter, Plane};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Ring, Sphere, add, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.0, head_scale: 1.08, bulk: 1.15, chest_mul: 1.12, belly: 0.6, leg_mul: 0.92, ..Body::HUMAN },
    flags: &["muzzle", "shell", "no_cloak"],
    feet: "bare",
    headgear: &["circlet", "goggles", "none"],
    skull: (v(0.0, -0.1, -0.1), v(1.6, 2.0, 1.55)),
    ..Race::new("tortle", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    c: V3,
}

impl RaceKit for Kit {
    /// Carapace: a dome on the back (shell thickness 1.2 mm), raised scutes and a marginal rim.
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (_j, s) = (hero.j, hero.s);
        let (up, back, side) = (hero.up_c, -hero.fwd_c, hero.side_c);
        let c = hero.pc(v(0.0, 1.2, -1.2));
        let rr = M3([side, back, up]);
        let dome = Ellipsoid(c, v(4.0, 2.9, 4.8) * s * hero.girth, rr);
        f.add(Inter(dome, Plane(c - back * 0.6 * s, (-back).unit()), 0.3), 0.6);
        let mut rim: Vec<V3> = Vec::new();
        for a in linspace(-PI, PI, 41) {
            let o = c + (side * a.cos() * 3.6 + up * a.sin() * 4.4) * s * hero.girth;
            let q = f.surface_point(o + back * 3.5 * s, -back, 8.0 * s);
            if let Some(q) = q {
                rim.push(q);
            }
        }
        for (aa, b) in rim.windows(2).map(|q| (q[0], q[1])) {
            if (b - aa).len() < 2.0 {
                f.add(Cone(aa, b, cfg.pick(0.45, 0.6) * 1.0_f64.max(s), cfg.pick(0.45, 0.6) * 1.0_f64.max(s)), 0.2);
            }
        }
        for (_i, (x2, z)) in [
            (0.0, 2.4),
            (0.0, 0.6),
            (0.0, -1.2),
            (0.0, -3.0),
            (-2.0, 1.5),
            (2.0, 1.5),
            (-2.1, -0.6),
            (2.1, -0.6),
            (-1.8, -2.6),
            (1.8, -2.6),
        ]
        .into_iter()
        .enumerate()
        {
            let o = c + (side * x2 + up * z) * s * hero.girth;
            let q = f.surface_point(o + back * 4.0 * s, -back, 8.0 * s);
            let Some(q) = q else {
                continue;
            };
            let nq = human::grad(f, q);
            f.add(Ellipsoid(q - nq * 0.05, v(1.0, 1.0, 0.32).zip(v(s, s, 1.0), |a, b| a * b), basis(nq, up)), 0.25); // scute
            if !cfg.fdm {
                f.sub(Ring(q + nq * 0.12, nq.unit(), 1.05 * s, 0.08), 0.03); // seam
            }
        }
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        beast_race::clawed_feet(cfg, f, hero, 1.2, 3);
        Ok(())
    }

    fn head(&mut self, _cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head + rh * v(0.0, -0.3, -0.3) * hs;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let body = vec![
            add(e(v(0.0, 0.2, 0.2), v(1.6, 2.0, 1.55)), 0.0),
            add(e(v(0.0, -1.2, -0.4), v(1.2, 1.2, 1.05)), 0.5),
            add(Cone(j.neck - hero.up_c * 1.0 * hero.s, p.p(v(0.0, 0.8, -0.9)), 1.35 * hero.s, 1.3 * hs), 0.6),
        ];
        let mut det = vec![
            add(Cone(p.p(v(0.0, -2.0, 0.1)), p.p(v(0.0, -2.55, -0.55)), 0.5 * hs, 0.22 * hs), 0.12),
            sub(Cone(p.p(v(-0.9, -1.8, -0.75)), p.p(v(0.9, -1.8, -0.75)), 0.07 * hs, 0.07 * hs), 0.03),
        ]; // hooked beak
        for sx in [-1.0, 1.0] {
            det.push(sub(Sphere(p.p(v(sx * 0.85, -1.4, 0.35)), 0.36 * hs), 0.1));
            det.push(add(Sphere(p.p(v(sx * 0.82, -1.28, 0.33)), 0.3 * hs), 0.04));
            det.push(add(e(v(sx * 0.82, -1.4, 0.55), v(0.42, 0.25, 0.14)), 0.06)); // heavy lid
        }
        self.c = cc;
        (body, det, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        beast_race::scales(
            cfg,
            f,
            hero,
            &[(hero.j.neck - hero.up_c * 1.0 * hero.s, p.p(v(0.0, 0.8, -0.9)), 1.6 * hero.s)],
            &[(p.p(v(0.0, 0.2, 0.2)), p.p(v(0.0, -1.4, -0.4)), 1.9 * hero.hs)],
            hero.seed,
        );
        Ok(())
    }
}
