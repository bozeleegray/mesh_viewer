//! Bariaur: celestials of Ysgard: from the waist up a humanoid with a pair of curling ram horns, from the waist down a
//! sheep with a dense, curly fleece, slender legs with cloven hooves and a short tail. 40 mm base.
use super::human::natural_head;
use super::taur;
use crate::geom::{M3, V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::townsfolk;
use crate::models::tiefling_warlock::{horn_field, horn_spine};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

const SCALE: f64 = 0.86;

pub const RACE: Race = Race {
    body: Body { scale: 0.98, head_scale: 1.12, leg_mul: 0.15, bulk: 1.04, diam: 40.0, ..Body::HUMAN },
    flags: &["taur", "horns"],
    feet: "hoof",
    headgear: &["circlet", "goggles", "none"],
    taur: Some(SCALE),
    ..Race::new("bariaur", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    dock: V3,
}

/// A point of the animal, whose own units start on the base.
fn on_animal(z0: f64, x: f64, y: f64, z: f64) -> V3 {
    v(x * SCALE, taur::y0(SCALE) + y * SCALE, z0 + z * SCALE)
}

impl RaceKit for Kit {
    fn body_ops(&mut self, _cfg: &Cfg, hero: &Hero) -> Vec<Op> {
        let (mut ops, dock) = taur::body_ops(hero, SCALE);
        self.dock = dock;
        // fleece over the barrel
        ops.push(add(Ellipsoid(on_animal(hero.h, 0.0, 0.8, 15.4), v(4.8, 9.4, 4.9) * SCALE, M3::ID), 1.0));
        ops
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        natural_head(cfg, hero, cover, 1.0, 0.3, true, 50, (1.4, 2.2), 26)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        for (sx, seed) in [(-1.0, hero.seed - 1), (1.0, hero.seed + 1)] {
            let (pts, radii) = horn_spine(cfg, |q| p.p(q), sx, hero.hs);
            f.add(horn_field(cfg, &pts, &radii, hero.rh * v(sx, 0.0, 0.0), seed, true), 0.12);
        }
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        if !cfg.fdm {
            // curly fleece: the animal above its legs and behind the humanoid waist
            let (lo, hi, y) = (hero.h + 10.0 * SCALE, hero.h + 22.0 * SCALE, hero.j.pelvis[1] + 1.5);
            let fleece = |p: V3| p[2] > lo && p[2] < hi && p[1] > y && p[0].abs() < 6.0 * SCALE;
            townsfolk::texture(f, fleece, 0.16, 0.35, hero.seed + 3, V3::splat(1.0), 0.4);
        }
        f.add(Cone(self.dock, self.dock + v(0.0, 0.9, -1.6) * SCALE, 0.8 * SCALE, 0.5 * SCALE), 0.2); // short tail
        if !cfg.fdm {
            // clefts of the hooves
            for (x, y) in [(-2.3, -8.7), (-2.5, 9.0), (2.3, -8.7), (2.5, 9.0)] {
                let c = on_animal(hero.h - 0.1, x, y, 0.0);
                f.sub(Cone(c + v(0.0, -1.2 * SCALE, -0.1), c + v(0.0, -0.2, 1.0) * SCALE, 0.1, 0.1), 0.03);
            }
        }
        Ok(())
    }
}
