//! Linen wrappings: bands wound round a limb and loose strips (`wrap_ops`, `strip_ops`, `tilt` and `curve` in mummy.py).
use crate::Cfg;
use crate::geom::{M3, V3, linspace, v};
use crate::kits::common::arclen;
use crate::kits::parts::Band;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Op, add};

/// Rotate unit vector n by deg degrees about the axis `about`.
pub fn tilt(n: V3, deg: f64, about: V3) -> V3 {
    let k = about.unit();
    let a = deg.to_radians();
    n * a.cos() + k.cross(n) * a.sin() + k * k.dot(n) * (1.0 - a.cos())
}

/// Overlapping linen bands along a polyline `path` with cross-section radii [(a, b)] per point.
pub fn wrap(
    cfg: &Cfg,
    path: &[V3],
    radii: &[[f64; 2]],
    rng: &mut Rng,
    side: V3,
    w: f64,
    step: f64,
    lift: f64,
    tilt_deg: f64,
    t0: f64,
    t1: f64,
) -> Vec<Op> {
    let pp = path;
    let cum = arclen(pp);
    let ll = cum[cum.len() - 1];
    let mut ops = Vec::new();
    let n_b = ((ll * (t1 - t0) / step) as usize).max(2);
    for i in 0..n_b + 1 {
        let s = ll * (t0 + (t1 - t0) * i as f64 / n_b as f64);
        let j = (cum.partition_point(|&q| q <= s) - 1).min(pp.len() - 2);
        let u = (s - cum[j]) / (cum[j + 1] - cum[j]).max(1e-06);
        let c = pp[j] + (pp[j + 1] - pp[j]) * u;
        let ax = (pp[j + 1] - pp[j]).unit();
        let a = radii[j][0] + (radii[j + 1][0] - radii[j][0]) * u + lift;
        let b = radii[j][1] + (radii[j + 1][1] - radii[j][1]) * u + lift;
        let about = ax.cross(rng.normal3(0.0, 1.0)).unit();
        let n = tilt(ax, (if i % 2 == 1 { tilt_deg } else { -tilt_deg }) + rng.uniform(-4.0, 4.0), about);
        // turns of uneven width
        ops.push(add(Band::new(c, n, a, b, w / 2.0 * rng.uniform(0.75, 1.3) * cfg.pick(1.0, 1.35), Some(side)), 0.04));
    }
    ops
}

/// A loose strip of linen along a polyline: thin boxes, slightly overlapping.
pub fn strip(pts: &[V3], width: f64, thick: f64, normal_hint: V3, k: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        let d = b - a;
        let ll = d.len();
        let t = d.unit();
        let nh = normal_hint;
        let nn = (nh - t * nh.dot(t)).unit();
        let sd = t.cross(nn);
        let rr = M3([sd, nn, t]);
        ops.push(add(Cuboid((a + b) / 2.0, v(width / 2.0, thick / 2.0, ll / 2.0 + 0.12), 0.05, rr), k));
    }
    ops
}

/// Points along a quadratic curve.
pub fn curve(p0: V3, p1: V3, p2: V3, n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)).collect::<Vec<_>>()
}
