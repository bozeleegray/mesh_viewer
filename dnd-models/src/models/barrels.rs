//! `barrels` (1x1): three barrels.
use crate::kits::village::{union};
use crate::kits::village_base::{PH, S, barrel, plate};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    Ok(Built {
        pieces: vec![(
            "prop",
            union(&[
                plate(S, S),
                barrel(cfg, -5.0, -4.2, PH, 4.2, 11.0),
                barrel(cfg, 5.0, -4.0, PH, 4.0, 10.0),
                barrel(cfg, 0.2, 5.0, PH, 4.3, 11.5),
            ]),
        )],
        info: Vec::new(),
    })
}
