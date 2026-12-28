//! Curtain Wall (#212), 3x1: the wall run and a loose clip.
use crate::kits::capital::{dogbone, wall_run, Z_WALK};
use crate::kits::village::bx;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(212);
    let wall = wall_run(cfg, -37.95, 37.95, 0.0, &mut rng, [true, true], &[-24.0, 0.0, 24.0], true);
    let wall = &wall ^ &bx(-38.1, 38.1, -12.7, 12.7, -1.0, 100.0);
    Ok(Built { pieces: vec![("wall", wall), ("clip", dogbone(cfg, 0.0, 1.0, Z_WALK + 0.01))], info: Vec::new() })
}
