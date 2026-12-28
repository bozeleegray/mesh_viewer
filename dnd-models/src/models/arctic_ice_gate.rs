//! Ice Wall Gate (3x1). Piece: base.
use crate::kits::arctic_walls::{G, ice_wall};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 204;
    let mut rng = Rng::new(seed);
    Ok(Built { pieces: vec![("base", ice_wall(cfg, -G * 1.5 + 0.15, G * 1.5 - 0.15, &mut rng, true))], info: Vec::new() })
}
