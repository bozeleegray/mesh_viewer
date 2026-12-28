//! Ice Wall Segment (1x1). Piece: base.
use crate::kits::arctic_walls::{H, ice_wall};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2041;
    let mut rng = Rng::new(seed);
    Ok(Built { pieces: vec![("base", ice_wall(cfg, -H + 0.15, H - 0.15, &mut rng, false))], info: Vec::new() })
}
