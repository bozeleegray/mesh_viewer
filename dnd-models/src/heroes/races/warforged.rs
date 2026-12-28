//! Warforged: living constructs of wood, stone and metal: a helmeted head of plates (a smooth face plate
//! with a brow ridge, deep eye slits and a mouth grille, cheek plates, a raised crest down the crown), and a
//! body of plates over fibrous bundles: segmented plates on the shoulders, ridged cable bundles on the bare
//! forearms, a plated sternum and rivets at the joints.
use crate::geom::{V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{biped, human};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Sphere, add, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.06, head_scale: 1.06, bulk: 1.08, chest_mul: 1.06, hand_mul: 1.05, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "hood", "skullcap", "none"],
    skull: (v(0.0, 0.3, 0.2), v(1.8, 2.15, 2.1)),
    ..Race::new("warforged", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let b = hero.body.bulk;
        let bare_fore = ["barbarian", "monk", "druid", "artificer"].contains(&hero.class.key);
        for sx in [-1.0, 1.0] {
            let (el, wr) = (j.elbow[sx], j.wrist[sx]);
            if bare_fore {
                // ridged cable bundles along the forearm
                let ax = (wr - el).unit();
                let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
                let vv = ax.cross(u);
                for k in 0..6 {
                    let a = 2.0 * PI * k as f64 / 6.0;
                    let d = u * a.cos() + vv * a.sin();
                    let pts = linspace(0.15, 0.85, 5)
                        .filter_map(|t| f.surface_point(el.lerp(wr, t), d, 2.5 * s * b))
                        .collect::<Vec<_>>();
                    if pts.len() > 2 {
                        biped::tube(f, &pts, &vec![cfg.r_feature(0.2); pts.len()], 0.1, false);
                    }
                }
            }
            let Some(q) = f.surface_point(el, (el - j.sh[sx].lerp(wr, 0.5)).unit(), 2.5 * s * b) else { continue };
            f.add(Sphere(q, cfg.r_feature(0.28).max(0.3)), 0.04);
        }
        if ["barbarian", "monk"].contains(&hero.class.key) {
            // plated sternum
            if let Some(q) = f.surface_point(j.chest, hero.fwd_c, 5.0 * s * b) {
                let nq = human::grad(f, q);
                f.add(Cuboid(q + nq * 0.1, v(0.9, 2.2, 0.3).zip(v(s, s, 1.0), |a, b| a * b), 0.25, basis(nq, hero.up_c)), 0.1);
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
            add(e(v(0.0, 0.3, 0.2), v(1.8, 2.15, 2.1)), 0.0),
            add(e(v(0.0, -1.0, -0.8), v(1.45, 1.35, 1.45)), 0.4),
            add(Cuboid(p.p(v(0.0, -1.9, -0.4)), v(1.05, 0.45, 1.45) * hs, 0.35 * hs, rh), 0.25),
        ]; // face plate
        let mut det = vec![add(Cuboid(p.p(v(0.0, -2.2, 0.55)), v(1.15, 0.28, 0.2) * hs, 0.12 * hs, rh), 0.08)]; // brow ridge
        for sx in [-1.0, 1.0] {
            det.push(sub(Cuboid(p.p(v(sx * 0.55, -2.35, 0.15)), v(0.4, 0.3, 0.1) * hs, 0.05, rh), 0.03)); // eye slit
            det.push(add(Cuboid(p.p(v(sx * 1.35, -1.2, -0.7)), v(0.3, 0.9, 0.9) * hs, 0.2 * hs, rh), 0.15)); // cheek plate
        }
        for z in [-1.15, -1.4, -1.65] {
            det.push(sub(Cuboid(p.p(v(0.0, -2.35, z)), v(0.5, 0.3, 0.05) * hs, 0.03, rh), 0.02)); // mouth grille
        }
        if ["none", "circlet", "goggles"].contains(&cover) {
            let pts =
                linspace(0.0, 1.0, 7).map(|u| p.p(v(0.0, -1.8 + 3.2 * u, 1.55 + 0.9 * (PI * u * 0.9).sin()))).collect::<Vec<_>>();
            det.extend(
                pts.windows(2)
                    .map(|q| (q[0], q[1]))
                    .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.3 * hs), cfg.r_feature(0.26 * hs)), 0.1)),
            ); // crest
        }
        (body, det, p)
    }
}
