//! Shared by the undead figures, from `detailed/undead.py`: so far the spline, and the ending of the figures built in
//! one field over their base.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::V3;
use crate::sdf::Field;
use crate::{Cfg, Manifold, Result};

/// Catmull-Rom spline through the points, n values per span and the last point.
pub fn spline(pts: &[V3], n: usize) -> Vec<V3> {
    let last = pts.len() - 1;
    let at = |i: isize| match i {
        -1 => pts[0] * 2.0 - pts[1],
        i if i as usize > last => pts[last] * 2.0 - pts[last - 1],
        i => pts[i as usize],
    };
    let mut out = Vec::with_capacity(last * n + 1);
    for i in 0..last as isize {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 0..n {
            let t = k as f64 / n as f64;
            out.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * t.powi(3)) * 0.5);
        }
    }
    out.push(pts[last]);
    out
}

/// The field cut off just below the base top and inside its rim, as a solid without the loose pieces that `keep` rejects.
pub fn clip_to_base(mut f: Field, diam: f64, keep: impl Fn(&Manifold) -> bool) -> Result<Manifold> {
    let (_, h, r_top) = base_dims(diam);
    f.map(|p, d| {
        let d = d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3));
        if d == 0.0 { 1e-4 } else { d }
    });
    let parts: Vec<Manifold> = f.to_solid()?.decompose().into_iter().filter(keep).collect();
    Ok(Manifold::batch_union(&parts))
}

/// `clip_to_base` without the pieces up to 1 mm3, on a textured base.
pub fn on_base(cfg: &Cfg, f: Field, diam: f64, style: Style, seed: u64) -> Result<Manifold> {
    Ok(textured_base(diam, style, seed, cfg)?.union(&clip_to_base(f, diam, |p| p.volume() > 1.0)?))
}
