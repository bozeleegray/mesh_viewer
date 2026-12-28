//! Skeleton Archer, baseline figure (`creatures.py`), with a bow and a quiver on the back.
use crate::geom::v;
use crate::kits::baseline::{Shapes, without_base};
use crate::kits::skull::{HANDS, bow, skeleton};
use crate::kits::village::union;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let quiver = Shapes(cfg).rod(v(-2.0, 2.3, 12.0), v(1.6, 2.6, 23.0), 0.9);
    without_base(union(&[skeleton(cfg)?, bow(cfg, HANDS[1])?, quiver]))
}
