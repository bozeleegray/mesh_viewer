//! Coordinates about a spine (`detailed/spinefur.py`) from its points and tangents; the rest is in `kits::spinefur`.
use crate::geom::{V3, UP};
pub use crate::kits::spinefur::SpineCoords;
use crate::kits::spinefur::Spines;

/// Coordinates of points about the spine pts with tangents tang.
pub fn spine_coords(pts: &[V3], tang: &[V3]) -> impl Fn(V3) -> SpineCoords + Send + Sync + 'static {
    spine_coords_up(pts, tang, UP)
}

/// `spine_coords` with another direction for the top of the body.
pub fn spine_coords_up(pts: &[V3], tang: &[V3], up: V3) -> impl Fn(V3) -> SpineCoords + Send + Sync + 'static {
    let mut line = Spines::default();
    pts.iter().zip(tang).for_each(|(&p, &t)| line.push(p, t, up));
    line.coords()
}
