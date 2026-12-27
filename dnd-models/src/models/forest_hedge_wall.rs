//! Hedge Wall Segment (1x1). Pieces: segment.
use crate::kits::forest::{gate_plate, hedge, small_toadstool, PH};
use crate::kits::village::{bx, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(3301);
    let hedge_ = hedge(cfg, -12.7, 12.7, &mut rng, [true, true]);
    let shroom = small_toadstool(cfg, 7.0, -9.5, PH - 0.2, 2.4, 1.5);
    let plate = gate_plate(cfg, 12.65, 12.5, &mut rng, &[[0.0, 0.0, 8.0], [7.0, -9.5, 2.5]], 6.0, 0.0);
    let f = 12.65 - 0.05;
    Ok(Built { pieces: vec![("segment", &union(&[plate, hedge_, shroom]) ^ &bx(-f, f, -f, f, -1.0, 300.0))], info: Vec::new() })
}
