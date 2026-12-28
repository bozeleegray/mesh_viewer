//! Water Genasi: born of the Elemental Plane of Water: lithe human proportions, smooth skin with fine ripple
//! lines over the cheeks and brow, and hair of flowing water: heavy, wave-crested locks falling over the back
//! and shoulders, with droplets beading along them.
use crate::geom::{linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::biped;
use crate::sdf::{Cone, Field, Local, Op, Sphere};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.1, bulk: 0.95, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("water_genasi", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        human_race::natural_head(cfg, hero, cover, 0.9, 0.0, true, 0, (1.4, 2.2), 34)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        f.add(Sphere(p.p(v(0.0, 0.45, 0.55)), 2.05 * hs), 0.4);
        for i in 0..9 {
            // wave-crested locks falling down the back
            let a = -1.2 + 2.4 * i as f64 / 8.0;
            let root = p.p(v(1.7 * a.sin(), 0.6 + 1.2 * a.cos() * 0.5, 1.2));
            let down = rh * v(a.sin() * 0.4, 0.8, -1.0).unit();
            let side = rh * v(a.cos(), 0.0, 0.0);
            let pts = linspace(0.0, 1.0, 7)
                .map(|t| root + down * (t * 4.2 * hs) + side * (t * 6.0 + i as f64).sin() * 0.35 * hs)
                .collect::<Vec<_>>();
            biped::tube(f, &pts, &[0.5 * hs, 0.48 * hs, 0.44 * hs, 0.4 * hs, 0.36 * hs, (0.3 * hs).max(0.32), 0.32], 0.18, false);
            f.add(Sphere(pts[pts.len() - 1] + down * 0.2 * hs, 0.36 * hs), 0.1); // droplet at the tip
        }
        if !cfg.fdm {
            // ripple lines over the cheeks and brow
            for z in [0.85, 1.1] {
                let pts = variants_race::head_line(
                    f,
                    hero,
                    p,
                    &linspace(-0.9, 0.9, 7).map(|x| v(x, -2.0, z + 0.08 * (x * 4.0).sin())).collect::<Vec<_>>(),
                    5.0,
                );
                for (aa, b) in pts.windows(2).map(|q| (q[0], q[1])) {
                    f.sub(Cone(aa, b, 0.05, 0.05), 0.02);
                }
            }
        }
        Ok(())
    }
}
