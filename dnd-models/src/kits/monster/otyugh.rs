//! Parts of `detailed/otyugh.py` that other figures use.
use crate::geom::V3;

/// Point of a Bezier curve (also used by other figures).
pub fn bezier(ctrl: &[V3], t: f64) -> V3 {
    let mut pp = ctrl.iter().copied().collect::<Vec<_>>();
    while pp.len() > 1 {
        pp = pp.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| a + (b - a) * t).collect::<Vec<_>>();
    }
    pp[0]
}
