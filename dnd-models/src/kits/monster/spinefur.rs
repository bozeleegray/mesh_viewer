//! Parts of `detailed/spinefur.py` that other figures use.
use crate::geom::{v, V3};
use crate::kits::monster::num::{arclen, nearest};

/// Coordinates of a point near a spine.
pub struct SpineCoords {
    /// Nearest spine point.
    pub j: usize,
    /// Distance round the body, from the top.
    pub arc: f64,
    pub along: f64,
    /// 0 on the spine top, +/- pi along the belly.
    pub ang: f64,
    pub r: f64,
}

/// Coordinates of points about the spine pts with tangents tang.
pub fn spine_coords(pts: &[V3], tang: &[V3]) -> impl Fn(V3) -> SpineCoords + Send + Sync + 'static {
    spine_coords_up(pts, tang, v(0.0, 0.0, 1.0))
}

/// `spine_coords` with another direction for the top of the body.
pub fn spine_coords_up(pts: &[V3], tang: &[V3], up: V3) -> impl Fn(V3) -> SpineCoords + Send + Sync + 'static {
    let s = arclen(pts);
    let frames = tang
        .iter()
        .map(|t| {
            let t = t.unit();
            let x = t.cross(up);
            let x = x / x.len().max(1e-9);
            (t, x, x.cross(t))
        })
        .collect::<Vec<_>>();
    let pts = pts.to_vec();
    move |p| {
        let j = nearest(&pts, p).0;
        let (t, x, z) = frames[j];
        let q = p - pts[j];
        let (vx, vz) = (q.dot(x), q.dot(z));
        let (ang, r) = (vx.atan2(vz), vx.hypot(vz));
        SpineCoords { j, arc: ang * r, along: s[j] + q.dot(t), ang, r }
    }
}
