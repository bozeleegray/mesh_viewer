//! Parts of `detailed/otyugh.py` that other figures use.
use super::yokai::axes;
use crate::Cfg;
use crate::geom::{V3, linspace, v};
use crate::kits::limbs::limb;
use crate::sdf::{Field, Sphere};
use std::f64::consts::PI;

/// Point of a Bezier curve (also used by other figures).
pub fn bezier(ctrl: &[V3], t: f64) -> V3 {
    let mut pp = ctrl.iter().copied().collect::<Vec<_>>();
    while pp.len() > 1 {
        pp = pp.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| a + (b - a) * t).collect::<Vec<_>>();
    }
    pp[0]
}

/// Eye of radius r standing out of its socket at c, looking along d under two lids, the upper one heavy.
pub fn eye(cfg: &Cfg, f: &mut Field, c: V3, d: V3, r: f64) {
    let d = d.unit();
    let m = axes(d, v(0.05, 0.1, 1.0));
    let b = c + d * r * 0.55;
    f.add(Sphere(c, r * 1.25), 0.35);
    f.add(Sphere(b, r), 0.0);
    for (s, w, open) in [(-1.0, cfg.pick(0.36, 0.46), 0.55), (1.0, cfg.pick(0.3, 0.42), 0.8)] {
        let lid = linspace(0.0, PI, 9)
            .map(|a| b + (m.0[0] * a.cos() + m.0[1] * s * a.sin() * open + d * (0.25 + 0.5 * a.sin())).unit() * r);
        f.add(limb(&lid.collect::<Vec<_>>(), &[w, w], 2), 0.12);
    }
    let slit = [-0.42, 0.0, 0.42].map(|t| b + (d + m.0[1] * t).unit() * r * 1.03);
    f.sub(limb(&slit, &[0.14, cfg.pick(0.32, 0.36), 0.14], 4), 0.03);
}
