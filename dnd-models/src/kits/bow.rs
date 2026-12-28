//! The strung bow of `detailed/folk.py`.
use super::limbs::chain;
use crate::geom::{linspace, V3};
use crate::sdf::{add, Cone, Op, Ring, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Shortbow with recurved tips, gripped at `grip`, its limbs along `up`, `back` toward the string, which is drawn to
/// `string_to`.
pub fn bow_ops(cfg: &Cfg, grip: V3, up: V3, back: V3, length: f64, s: f64, string_to: V3) -> Vec<Op> {
    let u = up.unit();
    let bk = (back - u * back.dot(u)).unit();
    let mut ops = vec![add(Cone(grip - u * 1.3 * s, grip + u * 1.3 * s, 0.62 * s, 0.62 * s), 0.1)];
    for i in (0..5).map(f64::from) {
        ops.push(add(Ring(grip + u * ((-1.0 + 0.5 * i) * s), u, 0.58 * s, cfg.r_feature(0.12 * s)), 0.04));
        // grip wrap
    }
    let mut tips = Vec::new();
    for sg in [1.0, -1.0] {
        let ts = linspace(0.0, 1.0, 9);
        let pts: Vec<V3> = ts
            .clone()
            .map(|t| {
                let z = sg * (1.1 * s + (length / 2.0 - 1.1 * s) * t);
                // the belly bends away from the string, the tips back toward it
                let off =
                    -1.2 * s * (PI * 0.85 * t).sin() * (1.0 - t) - s * t * t + 1.6 * s * (t - 0.82).max(0.0).powf(1.2) * 3.0;
                grip + u * z + bk * off
            })
            .collect();
        let rs: Vec<f64> = ts.map(|t| cfg.r_haft(0.62 * s * (1.0 - 0.4 * t))).collect();
        ops.extend(chain(&pts, &rs, 0.1));
        ops.push(add(Sphere(pts[8], cfg.r_feature(0.38 * s)), 0.06)); // horn nock
        tips.push(pts[8]);
    }
    let r = cfg.pick(0.34, 0.54);
    ops.extend(tips.into_iter().map(|t| add(Cone(t, string_to, r, r), 0.04)));
    ops
}
