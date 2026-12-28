//! Jetty Segment (1x1). Piece: base.
use crate::kits::arctic_shore::{H, JY0, JY1, ZT, bent, deck, ice};
use crate::kits::arctic_village::drift;
use crate::kits::village::{bx, union};
use crate::kits::village_terrain::SNOW;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 209;
    let mut rng = Rng::new(seed);
    let keep = bx(-H, H, JY0 - 1.5, JY1 + 1.5, 0.0, 40.0);
    let mut parts = vec![
        ice(cfg, H, &mut rng, &keep),
        bent(cfg, -6.35, &mut rng),
        bent(cfg, 6.35, &mut rng),
        deck(cfg, -H + 0.15, H - 0.15, &mut rng),
    ];
    parts.extend([
        drift(cfg, -4.0, -8.4, SNOW - 0.1, 3.4, 1.5, cfg.pick(0.9, 1.1), 15.0),
        drift(cfg, 5.0, 10.0, SNOW - 0.1, 3.0, 1.2, 0.9, 0.0),
        drift(cfg, 3.0, JY0 + 1.2, ZT - 0.1, 2.6, 0.9, 0.7, 0.0),
    ]);
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 200.0))], info: Vec::new() })
}
