//! Parts of `detailed/kobold.py` that other figures use.
use crate::geom::V3;

/// Catmull-Rom curve through the points, n_per steps a span.
pub fn catmull(pts: &[V3], n_per: usize) -> Vec<V3> {
    let n = pts.len();
    let p = [&[pts[0] * 2.0 - pts[1]], pts, &[pts[n - 1] * 2.0 - pts[n - 2]]].concat();
    let mut out = Vec::new();
    for i in 1..p.len() - 2 {
        let (p0, p1, p2, p3) = (p[i - 1], p[i], p[i + 1], p[i + 2]);
        for t in (0..n_per).map(|i| i as f64 / n_per as f64) {
            out.push(
                (p1 * 2.0 + (-p0 + p2) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t * t + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t.powi(3))
                    * 0.5,
            );
        }
    }
    out.push(p[p.len() - 2]);
    out
}
