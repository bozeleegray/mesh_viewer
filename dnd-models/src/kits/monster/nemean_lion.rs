//! Parts of `detailed/nemean_lion.py` that other figures use.
use crate::geom::V3;
use crate::kits::limbs::limb;
use crate::sdf::Prim;
use crate::Cfg;

/// A pointed lock of hair from p along d, its end carried by `bend`.
pub fn lock(cfg: &Cfg, p: V3, d: V3, bend: V3, ln: f64, r: f64, tip: Option<f64>) -> impl Prim {
    let (d, tip) = (d.unit(), tip.unwrap_or(cfg.pick(0.38, 0.56)));
    limb(
        &[p - d * 0.5, p + d * ln * 0.35 + bend * 0.1, p + d * ln * 0.72 + bend * 0.5, p + d * ln + bend],
        &[r, r * 1.05, r * 0.75, tip],
        3,
    )
}
