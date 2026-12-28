//! Autognome: a mechanical gnome: Small (17 mm to the crown) with a big round metal head (riveted seams, two
//! round glass eyes in rimmed sockets, a grille mouth, a dome cap with a small exhaust stack and a tuning
//! key), riveted plates over the joints, and a winding key on the back.
use crate::geom::{M3, V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Ring, Sphere, add, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 0.66, head_scale: 1.5, bulk: 1.04, ankle: 1.3, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["goggles", "hat", "cap", "none"],
    skull: (v(0.0, 0.0, 0.0), v(2.1, 2.1, 2.1)),
    ..Race::new("autognome", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let q = f.surface_point(j.chest, -hero.fwd_c, 5.0 * s * hero.girth);
        if let Some(q) = q.filter(|_| !hero.has("pack_back")) {
            // winding key on the back
            let back = -hero.fwd_c;
            f.add(Cone(q, q + back * 1.2 * s, cfg.r_feature(0.25), cfg.r_feature(0.25)), 0.06);
            let m = basis(back, hero.up_c);
            for sg in [-1.0, 1.0] {
                f.add(
                    Ellipsoid(
                        q + back * 1.4 * s + m.0[0] * sg * 0.7 * s,
                        v(0.7 * s, 0.45 * s, cfg.pick(0.3, 0.5)),
                        M3([m.0[0], m.0[1], m.0[2]]),
                    ),
                    0.05,
                );
            }
        }
        for sx in [-1.0, 1.0] {
            for c in [j.elbow[sx], j.knee[sx]] {
                let Some(q) = f.surface_point(c, v(sx, -0.6, 0.0).unit(), 3.0 * s) else { continue };
                f.add(Sphere(q, cfg.r_feature(0.25).max(0.3)), 0.04); // joint rivet
            }
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let body = vec![add(e(v(0.0, 0.0, 0.0), v(2.1, 2.1, 2.1)), 0.0), add(e(v(0.0, -0.8, -1.2), v(1.7, 1.4, 1.1)), 0.4)];
        let mut det: Vec<Op> = Vec::new();
        let fwd = rh * v(0.0, -1.0, 0.0);
        for sx in [-1.0, 1.0] {
            let ec = p.p(v(sx * 0.8, -1.9, 0.2));
            det.push(add(Ring(ec, fwd.unit(), 0.5 * hs, cfg.r_feature(0.14 * hs).max(0.3)), 0.05)); // eye rim
            det.push(add(Sphere(ec - fwd * 0.05, 0.42 * hs), 0.04)); // glass eye
        }
        for z in [-1.0, -1.25, -1.5] {
            det.push(sub(Cuboid(p.p(v(0.0, -2.1, z)), v(0.65, 0.3, 0.05) * hs, 0.03, rh), 0.02)); // grille
        }
        for a in linspace(-PI * 0.85, PI * 0.85, 9) {
            // riveted seam over the crown
            det.push(add(Sphere(p.p(v(2.13 * a.sin(), -0.1, 2.13 * a.cos() * 0.98)), cfg.r_feature(0.14 * hs).max(0.3)), 0.03));
        }
        if ["none", "goggles"].contains(&cover) {
            let stack = p.p(v(0.9, 0.6, 1.8));
            det.push(add(Cone(stack, stack + rh * v(0.15, 0.2, 1.1) * hs, 0.32 * hs, 0.36 * hs), 0.08)); // exhaust stack
            let key = p.p(v(-0.8, 0.3, 2.0));
            det.push(add(Cone(key, key + rh * v(0.0, 0.0, 0.8) * hs, cfg.r_feature(0.16 * hs), cfg.r_feature(0.16 * hs)), 0.05));
            det.push(add(
                Ellipsoid(key + rh * v(0.0, 0.0, 1.0) * hs, v(0.55, if !cfg.fdm { 0.15 } else { 0.3 }, 0.35) * hs, rh),
                0.05,
            ));
        }
        (body, det, p)
    }
}
