//! Goliath: giant-kin, tall and massive (36 mm to the crown, broad shoulders, heavy limbs). A bald head with
//! a jutting brow ridge, a strong square jaw and a broad flat nose; the skin marked with lithoderms: raised,
//! stone-like plates in irregular patches over the crown, the brow, the shoulders and the forearms, each with
//! a sunken rim.
use crate::geom::{M3, V3, basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::human;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.17, head_scale: 1.06, bulk: 1.16, chest_mul: 1.1, span_mul: 1.06, hand_mul: 1.08, ..Body::HUMAN },
    flags: &["bald"],
    ..Race::new("goliath", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let j = hero.j;
        let mut pts: Vec<(V3, f64)> = Vec::new();
        for sx in [-1.0, 1.0] {
            if ["barbarian", "monk", "druid", "artificer"].contains(&hero.class.key) {
                // bare forearms
                pts.push(((j.elbow[sx] + j.wrist[sx]) * 0.5, 0.8 * hero.s));
            }
        }
        if ["barbarian"].contains(&hero.class.key) {
            pts.extend([-1.0, 1.0].into_iter().map(|sx| (j.sh[sx], 0.9 * hero.s)));
        }
        if !pts.is_empty() {
            lithoderm_patches(cfg, f, hero, &pts, hero.seed + 22, 5, (0.35, 0.7));
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, hd, p) = human_race::natural_head(cfg, hero, cover, 1.25, 0.3, true, 0, (1.4, 2.2), 13);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        // jutting brow ridge
        // square jaw
        // broad flat nose
        let hd = {
            let mut all: Vec<Op> = hd;
            all.extend(vec![
                add(e(v(0.0, -1.95, 0.5), v(1.45, 0.5, 0.42)), 0.25),
                add(e(v(0.0, -1.3, -1.7), v(1.75, 1.2, 0.95)), 0.4),
                add(Sphere(p.p(v(0.0, -2.6, -0.75)), 0.36 * hs), 0.12),
            ]);
            all
        };
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if ["helm"].contains(&cover) {
            return Ok(());
        }
        lithoderm_patches(
            cfg,
            f,
            hero,
            &[(p.p(v(0.6, 0.0, 1.0)), 0.9 * hero.hs), (p.p(v(-0.9, -1.0, 0.6)), 0.5 * hero.hs)],
            hero.seed + 21,
            6,
            (0.3, 0.55),
        );
        Ok(())
    }
}

/// Raised plates on the surface near the given points, each a flattened ellipsoid with a sunken rim.
pub fn lithoderm_patches(cfg: &Cfg, f: &mut Field, hero: &Hero, centres: &[(V3, f64)], seed: u64, n: usize, r: (f64, f64)) {
    let mut rng = Rng::new(seed);
    for (c, spread) in centres.iter().copied() {
        for _ in 0..n {
            let o = c + rng.normal3(0.0, spread);
            let d = if (o - c).len() > 0.001 { (o - c).unit() } else { v(0.0, 0.0, 1.0) };
            let q = f.surface_point(c, d, 4.0 * hero.s);
            let Some(q) = q else {
                continue;
            };
            let nq = human::grad(f, q);
            let rr2 = rng.uniform(r.0, r.1) * hero.s;
            let m = basis(nq, v(0.0, 0.0, 1.0));
            let ang = rng.uniform(0.0, PI);
            let mr = m * M3([v(ang.cos(), ang.sin(), 0.0), v(-ang.sin(), ang.cos(), 0.0), v(0.0, 0.0, 1.0)]);
            f.add(Ellipsoid(q + nq * 0.02, v(rr2, rr2 * rng.uniform(0.55, 0.9), cfg.pick(0.12, 0.25)), mr), 0.04);
            if !cfg.fdm {
                f.sub(Ring(q + nq * 0.03, nq.unit(), rr2 * 0.95, 0.06), 0.02);
            }
        }
    }
}
