//! Parts of the frogs and toads (Python: `detailed/giant_frog.py`).
use crate::geom::{M3, UP, V3, frame, v};
use crate::sdf::{Ellipsoid, Func, Prim};

/// Rotation whose local z runs along axis (local x horizontal where possible).
pub fn along(axis: V3) -> M3 {
    let (u, vv, w) = frame(axis, UP);
    M3([u, vv, w])
}

/// Muscle belly: ellipsoid on segment a-b at parameter t, long axis along the segment.
pub fn spindle(a: V3, b: V3, t: f64, ru: f64, rv: f64, frac: f64, off: V3) -> impl Prim + use<> {
    let ll = (b - a).len();
    Ellipsoid(a + (b - a) * t + off, v(ru, rv, frac * ll), along(b - a))
}

/// Flat webbing slab: convex polygon pts (counter-clockwise, seen from above) at height zc, half thickness t,
/// with circular notches (center, radius) cut into the free edge.
pub fn web(pts: &[V3], zc: f64, t: f64, notches: Vec<(V3, f64)>) -> impl Prim + use<> {
    let edges: Vec<(V3, V3)> = (0..pts.len())
        .map(|i| {
            let d = pts[(i + 1) % pts.len()] - pts[i];
            (pts[i], v(d[1], -d[0], 0.0) / d.len()) // outward for counter-clockwise
        })
        .collect();
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let dist = move |p: V3| {
        let q = v(p[0], p[1], 0.0);
        let d = edges.iter().map(|&(a, n)| (q - a).dot(n)).fold(f64::NEG_INFINITY, f64::max);
        let d = notches.iter().fold(d, |d, &(c, r)| d.max(r - (q - c).len()));
        let dz = (p[2] - zc).abs() - t;
        d.max(0.0).hypot(dz.max(0.0)) + d.max(dz).min(0.0)
    };
    Func(dist, v(lo[0] - 0.3, lo[1] - 0.3, zc - t - 0.3), v(hi[0] + 0.3, hi[1] + 0.3, zc + t + 0.3))
}
