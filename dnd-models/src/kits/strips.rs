//! Flat strips and laid rope (`_ribbon`, `_rope` and `_inside` of `detailed/scarecrow.py`).
use crate::geom::{interp, linspace, v, M3, UP, V3};
use crate::kits::monster::num::{arclen, gradient, interp3};
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Field};
use crate::Cfg;
use std::f64::consts::PI;

/// Rotation whose third column is d and whose second is as near to u as it can be.
pub fn frame(d: V3, u: V3) -> M3 {
    let d = d.unit();
    let u = if u.unit().dot(d).abs() > 0.97 { v(0.3, 1.0, 0.1) } else { u };
    let y = (u - d * u.dot(d)).unit();
    M3([y.cross(d), y, d])
}

/// p pulled in to radius r round the axis of the base, so that nothing is cut off at the rim.
pub fn inside(p: V3, r: f64) -> V3 {
    let k = (r / p[0].hypot(p[1]).max(1e-6)).min(1.0);
    v(p[0] * k, p[1] * k, p[2])
}

/// Flat strip through the points: half widths w, half thickness t, its face turned to `up`.
pub fn ribbon(f: &mut Field, pts: &[V3], w: &[f64], t: f64, up: V3, n: usize) {
    let c: Vec<V3> = spline(pts, n).into_iter().map(|p| inside(p, 10.9)).collect();
    let knots: Vec<f64> = linspace(0.0, 1.0, w.len()).collect();
    let w: Vec<f64> = linspace(0.0, 1.0, c.len()).map(|x| interp(x, &knots, w)).collect();
    for i in 1..c.len() {
        let d = c[i] - c[i - 1];
        let radii = v(((w[i - 1] + w[i]) / 2.0).max(t), t, d.len() * 0.5 + 0.3);
        f.add(Ellipsoid((c[i - 1] + c[i]) / 2.0, radii, frame(d, up)), 0.12);
    }
}

/// Two-strand rope of outer radius about r along the polyline c; a plain cord in FDM.
pub fn rope(cfg: &Cfg, f: &mut Field, c: &[V3], r: f64) {
    if cfg.fdm {
        c.windows(2).for_each(|w| f.add(Cone(w[0], w[1], r.max(0.57), r.max(0.57)), 0.03));
        return;
    }
    let l = arclen(c);
    let total = l[l.len() - 1];
    let s: Vec<f64> = linspace(0.0, total, ((total / 0.2) as usize).max(6)).collect();
    let p: Vec<V3> = s.iter().map(|&s| interp3(s, &l, c)).collect();
    let along = gradient(&p);
    let mut y = frame(along[0], UP).0[1];
    let mut strands = [Vec::new(), Vec::new()];
    for i in 0..p.len() {
        let t = along[i].unit();
        y = (y - t * y.dot(t)).unit();
        let x = y.cross(t);
        for (j, q) in strands.iter_mut().enumerate() {
            let a = 2.0 * PI * s[i] / 1.3 + j as f64 * PI;
            q.push(p[i] + (x * a.cos() + y * a.sin()) * r * 0.45);
        }
    }
    strands.iter().flat_map(|q| q.windows(2)).for_each(|w| f.add(Cone(w[0], w[1], r * 0.62, r * 0.62), 0.02));
}
