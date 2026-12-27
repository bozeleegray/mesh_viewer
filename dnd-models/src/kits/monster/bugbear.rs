//! Parts of `detailed/bugbear.py` that other figures use.
use crate::geom::V3;
use crate::kits::monster::num::arange;
use crate::kits::place::frame;
use crate::sdf::{Ellipsoid, Field, Prim};

/// Unit component of d perpendicular to axis.
fn perp(d: V3, axis: V3) -> V3 {
    let a = axis.unit();
    (d - a * d.dot(a)).unit()
}

/// Ellipsoid along segment a-b at fraction t (radii: side, `up`-ward, along the segment).
pub fn seg_ell(a: V3, b: V3, t: f64, radii: V3, off: V3, up: V3) -> impl Prim {
    Ellipsoid(a + (b - a) * t + off, radii, frame(b - a, perp(up, b - a)))
}

/// First zero crossing walking out from o (inside) along d, or None (Field.surface_point returns
/// the last one, which can be on a neighbouring limb).
pub fn first_hit(f: &Field, o: V3, d: V3, t_max: f64) -> Option<V3> {
    let d = d.unit();
    let ts = arange(0.0, t_max, f.h * 0.5).collect::<Vec<_>>();
    let vals = ts.iter().map(|&t| f.sample(o + d * t)).collect::<Vec<_>>();
    let i = (1..ts.len()).find(|&i| vals[i - 1] < 0.0 && vals[i] >= 0.0)?;
    Some(o + d * (ts[i - 1] + (ts[i] - ts[i - 1]) * vals[i - 1] / (vals[i - 1] - vals[i])))
}
