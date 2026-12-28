//! Halfling: Small (20 mm to the crown), a big head, slightly short limbs. The naturalistic head given
//! halfling features: soft round cheeks, a rounded nose tip, leaf-pointed ear tips and a sly half-smile with a
//! crease and a dimple; a mop of short curls with tight ringlets at the brow and temples. Big bare feet with
//! hairy tufts on top (worn bare whatever the class).
use crate::geom::{M3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, human, townsfolk};
use crate::models::halfling_rogue;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Local, Op, Ring, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body {
        scale: 0.8,
        head_scale: 1.32,
        torso_mul: 0.95,
        leg_mul: 0.92,
        arm_mul: 0.95,
        span_mul: 0.95,
        bulk: 1.02,
        belly: 0.3,
        ankle: 1.25,
        ..Body::HUMAN
    },
    flags: &["ears_through_hood"],
    feet: "bare",
    ..Race::new("halfling", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        hairy_feet(cfg, f, hero, hero.s * 1.25, hero.seed);
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let j = hero.j;
        let (hb, hd) = bandit::head_ops(
            cfg,
            &j,
            false,
            false,
            0.95,
            0.0,
            !["helm"].contains(&cover) && !(cover == "hood" && hero.class.key != "rogue"),
        );
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        let mut face = halfling_rogue::face_ops(cfg, &j, |q| p.p(q), true);
        if ["helm"].contains(&cover) || cover == "hood" && hero.class.key != "rogue" {
            // under a closed helm or hood the ear tips would show through
            face = halfling_rogue::face_ops(cfg, &j, |q| p.p(q), false);
        }
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(face);
            all
        };
        if !hero.has("bald") && !["helm", "hood"].contains(&cover) {
            let mut rng = Rng::new(hero.seed + 505);
            let n = if ["none", "circlet", "goggles"].contains(&cover) { 300 } else { 90 };
            hd.extend(
                townsfolk::hair_clumps(
                    cfg,
                    &|q| p.p(q),
                    hero.hs,
                    &mut rng,
                    n,
                    v(0.35, 0.7, 2.2),
                    true,
                    (0.6, 1.0),
                    0.3,
                    0.2,
                    (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25)),
                )
                .into_iter()
                .skip(1),
            );
            hd.push(add(Ellipsoid(p.p(v(0.0, 0.4, 0.55)), v(1.95, 2.25, 1.95) * hero.hs, hero.rh), 0.3));
            let (_ch, hs, rh) = (j.head, hero.hs, hero.rh);
            for i in 0..14 {
                // ringlets at the brow and temples
                let a = -1.1 + 2.2 * i as f64 / 13.0;
                let tip = p.p(v(1.6 * a.sin(), -1.55 * a.cos() * 0.95, 0.95 - 0.25 * a.abs()));
                let ax = (rh * v(rng.uniform(-0.6, 0.6), -1.0, rng.uniform(-0.6, 0.6))).unit();
                hd.push(add(Ring(tip, ax.unit(), 0.17 * hs, cfg.pick(0.12, 0.3)), 0.04));
            }
        }
        (hb, hd, p)
    }
}

/// Bare feet with 16 flattened hair tufts per foot in three staggered rows, pointing forward-down.
pub fn hairy_feet(cfg: &Cfg, f: &mut Field, hero: &Hero, sf: f64, seed: u64) {
    let (jj, g) = (hero.j, hero.g);
    let mut rng = Rng::new(seed);
    let tuft = cfg.choose(v(0.12, 0.08, 0.35), v(0.55, 0.55, 0.9));
    for sx in [-1.0, 1.0] {
        let an = jj.ankle[sx];
        let fw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
        let (b, d) = human::bare_foot_ops(cfg, an, fw, g + 0.05, sf, 1.0);
        f.apply_each(&b);
        f.apply_each(&d);
        let sd = fw.cross(v(0.0, 0.0, 1.0));
        for (row, (n_r, lat)) in [(6, -0.3), (5, 0.0), (5, 0.3)].into_iter().enumerate() {
            for j in 0..n_r {
                let dd = -0.2 + 2.7 * (j as f64 + (if row == 1 { 0.5 } else { 0.0 }) + 0.25) / n_r as f64;
                let o = v(an[0], an[1], g + 0.3) + fw * dd * sf + sd * (lat + rng.uniform(-0.05, 0.05)) * sf;
                let q = f.surface_point(o, v(0.0, 0.0, 1.0), 3.0);
                let Some(q) = q else {
                    continue;
                };

                let nq = human::grad(f, q);
                let zd = (nq * 0.3 + fw * 0.8 + v(0.0, 0.0, -0.3)).unit();
                let xd = nq.cross(zd).unit();
                f.add(Ellipsoid(q + zd * 0.2 - nq * 0.03, tuft, M3([xd, zd.cross(xd), zd])), 0.04);
            }
        }
    }
}
