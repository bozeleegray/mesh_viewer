//! Parts of `detailed/giant_octopus.py` that other figures use.
use crate::geom::V3;

pub fn catmull(ctrl: &[V3], per: usize) -> Vec<V3> {
    let c = ctrl;
    let cc = [vec![c[0] * 2.0 - c[1]], c.to_vec(), vec![c[c.len() - 1] * 2.0 - c[c.len() - 2]]].concat();
    let mut out = Vec::new();
    for i in 1..cc.len() - 2 {
        let (p0, p1, p2, p3) = (cc[i - 1], cc[i], cc[i + 1], cc[i + 2]);
        for t in (0..per).map(|i| i as f64 / per as f64) {
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                (p1 * 2.0 + (-p0 + p2) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2 + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3) * 0.5,
            );
        }
    }
    out.push(c[c.len() - 1]);
    out
}
