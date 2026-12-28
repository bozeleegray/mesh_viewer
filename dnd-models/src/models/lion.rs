//! Lion, Large, 50 mm base: a maned male stalking low over a rocky ledge, a forepaw raised, snarling. The animal is
//! `kits::lion::stalking` with the lion's own head.
use crate::bases::{Style, on_base};
use crate::geom::rot;
use crate::kits::lion;
use crate::{Built, Cfg, Result, figure};

const SEED: u64 = 13;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (fig, top) = lion::stalking(cfg, SEED, rot(-8.0, 0.0, 10.0), |cfg, c, r| {
        let (body, mut det, ears) = lion::head_ops(cfg, c, r, 1.0, 30.0);
        det.extend(ears);
        (body, det)
    })?;
    figure(on_base(cfg, 50.0, Style::Rocky, SEED, &[fig])?, &[("top", top)])
}
