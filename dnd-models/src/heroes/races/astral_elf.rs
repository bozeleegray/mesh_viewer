//! Astral Elf: elves of the Astral Sea. Elven build and features; a faceted star-gem set in the brow; lines
//! of engraved starlight points (constellations) running from the temples down over the cheekbones; long hair
//! held back by a flat band.
use crate::geom::{linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elf as elf_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::wizard::Crystal;
use crate::sdf::{Field, Local, Op, Sphere};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.05, head_scale: 1.08, bulk: 0.92, leg_mul: 1.04, chest_mul: 0.94, ..Body::HUMAN },
    flags: &["ears_through_hood"],
    ..Race::new("astral_elf", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        elf_race::elf_head(cfg, hero, cover, 0.82, 50, (2.0, 3.0), true)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        let fwd = rh * v(0.0, -1.0, 0.0);
        if !["helm", "skullcap"].contains(&cover) {
            if let Some(q) = f.surface_point(p.p(v(0.0, -1.0, 0.95)), fwd, 3.0 * hs) {
                f.add(
                    Crystal::new(q - fwd * 0.1, fwd, cfg.pick(0.48, 0.6) * 1.0_f64.max(hs), (0.3 * hs, 0.5 * hs), 40.0, 0.0),
                    0.05,
                );
            }
        }
        if cover == "helm" {
            return Ok(());
        }
        for sx in [-1.0, 1.0] {
            for t in linspace(0.0, 1.0, 5) {
                // constellation beads from temple to cheekbone
                let loc = v(sx * (1.55 - 0.45 * t), -1.35 - 0.35 * t, 0.55 - 1.0 * t + 0.12 * (7.0 * t).sin());
                let d = (rh * (loc / loc.len())).unit();
                let Some(q) = f.surface_point(p.p(v(0.0, 0.0, 0.0)), d, 4.0 * hs) else { continue };
                f.sub(Sphere(q, 0.15 * 1.0_f64.max(hs)), 0.02);
            }
        }
        Ok(())
    }
}
