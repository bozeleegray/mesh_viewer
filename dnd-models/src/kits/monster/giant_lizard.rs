//! Parts of `detailed/giant_lizard.py` that other figures use.
use crate::geom::{v, M3, V3};

pub fn frame_at(t: V3) -> M3 {
    let t = t.unit();
    let x = t.cross(v(0.0, 0.0, 1.0)).unit();
    let z = x.cross(t);
    M3([x, t, z])
}
