//!
use crate::kits::japan::gate;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 234;
    Ok(Built { pieces: gate(cfg, seed, true), info: Vec::new() })
}
