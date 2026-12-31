//! Parts of `detailed/lion.py` that other figures use.
use crate::geom::{rot, v, M3, V3};
pub use crate::kits::lion::head_of as head_ops;

/// Head center and frame, and the joints of the legs. Front: point of shoulder, elbow, carpus, paw; hind: hip, stifle,
/// hock, paw.
pub struct Skeleton {
    pub head_c: V3,
    pub head_r: M3,
    pub rf: [V3; 4],
    pub lf: [V3; 4],
    pub lh: [V3; 4],
    pub rh: [V3; 4],
}

impl Skeleton {
    /// Joints of a leg by its key: rf, lf, lh or rh.
    pub fn leg(&self, key: &str) -> &[V3; 4] {
        match key {
            "rf" => &self.rf,
            "lf" => &self.lf,
            "lh" => &self.lh,
            _ => &self.rh,
        }
    }
}

pub fn skeleton(g: f64) -> Skeleton {
    Skeleton {
        head_c: v(0.3, -7.2, g + 8.2),
        head_r: rot(-8.0, 0.0, 10.0), // muzzle a little down, head turned to its left
        rf: [v(-1.7, -3.9, g + 8.0), v(-2.0, -2.5, g + 4.8), v(-1.9, -4.3, g + 1.9), v(-1.9, -4.8, g + 0.85)],
        lf: [v(1.7, -3.9, g + 8.0), v(2.0, -2.4, g + 5.2), v(2.0, -4.3, g + 3.9), v(2.0, -5.0, g + 3.2)],
        lh: [v(1.65, 5.4, g + 8.4), v(2.0, 2.6, g + 5.0), v(1.9, 7.2, g + 2.9), v(1.9, 6.5, g + 0.85)],
        rh: [v(-1.65, 5.4, g + 8.4), v(-2.0, 3.2, g + 4.8), v(-1.9, 7.8, g + 2.7), v(-1.9, 7.2, g + 0.85)],
    }
}
