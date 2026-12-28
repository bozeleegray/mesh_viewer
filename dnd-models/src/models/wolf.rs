//! Wolf, Medium, 25 mm base: a lean grey wolf stalking forward and snarling, one forepaw raised. The animal is
//! `kits::wolf::figure`; here it gets its base with grass tufts.
use crate::bases::{Style, base_dims, on_base};
use crate::geom::{UP, v};
use crate::kits::{bones, wolf};
use crate::rng::Rng;
use crate::sdf::Field;
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SEED: u64 = 21;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, _) = base_dims(25.0);
    let (animal, top) = wolf::figure(cfg, SEED, 1.0, 1.0)?;
    let mut ops = Vec::new();
    let mut rng = Rng::new(SEED);
    for (cx, cy) in [(-7.5, 4.0), (6.5, -6.5), (-4.0, -9.0), (7.8, 3.5)] {
        for _ in 0..10 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.9));
            let p = v(cx + r * a.cos(), cy + r * a.sin(), h - 0.2);
            let lean = rng.uniform(20.0, 45.0).to_radians();
            let l = rng.uniform(1.2, 2.0);
            let d = v(a.cos() * lean.sin(), a.sin() * lean.sin(), lean.cos());
            let mid = p + UP * (l * 0.55) + d * l * 0.15;
            ops.extend(bones::bezier_tube(p, mid, p + d * l, cfg.r_feature(0.32), cfg.r_feature(0.22), 4, 0.05));
        }
    }
    let grass = Field::from_ops(&ops, cfg.vox(0.08), 0.6).to_solid()?;
    let head_top = top.ok_or("no crown of the head")?;
    figure(on_base(cfg, 25.0, Style::Earth, SEED, &[grass, animal])?, &[("head_top", head_top)])
}
