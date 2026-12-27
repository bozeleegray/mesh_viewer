//! Scout Captain (#1158), Medium, 25 mm base: the leader of a village scout company, stalking forward with the same
//! stance as the Hunter (`detailed/hunter.py`), a strung shortbow held low in the left hand, an arrow nocked and the
//! right hand at the string.
use crate::bases::base_dims;
use crate::kits::{bandit::tricorn_ops, hunter};
use crate::{figure, Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (solid, _) = hunter::build(cfg, 158, tricorn_ops, false)?;
    let top = solid.bounding_box().ok_or("empty figure")?.max()[2] - base_dims(25.0).1;
    figure(solid, &[("top", top)])
}
