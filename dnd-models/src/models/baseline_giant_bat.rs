//! Giant Bat, baseline figure (`creatures.py`): in flight on a stand, wings spread.
use crate::geom::{M3, UP, v};
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::{diff, prism_on, union};
use crate::{Built, Cfg, Result};

const WING: [[f64; 2]; 11] = [
    [1.2, 2.2],
    [5.0, 4.6],
    [9.6, 5.8],
    [14.0, 3.2],
    [12.2, 0.6],
    [13.0, -2.6],
    [9.4, -1.6],
    [8.4, -4.2],
    [5.6, -1.9],
    [3.6, -3.4],
    [1.6, -1.6],
];

/// Axes of a profile in x and z that is extruded along -y.
const XZ: M3 = M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    // the figure is scaled to about 80 % to fit its base, so its smallest radii on FDM are larger by 1 / 0.8
    let r = |x: f64| cfg.fdm_min(x, 0.75);
    let t = cfg.fdm_min(0.9, 1.5) / 2.0;
    let mut p = vec![
        k.ell(v(0.0, 0.0, 0.0), v(2.4, 2.2, 3.0)),
        k.ell(v(0.0, -0.4, 3.4), v(1.9, 1.8, 1.7)),
        k.horn(v(0.0, -1.6, 3.1), v(0.9, 0.8, 0.7), v(0.0, -2.6, 2.9), 0.4, 10),
    ];
    for s in SIDES {
        p.push(k.horn(v(s * 1.0, -0.2, 4.8), v(0.7, r(0.4), 0.6), v(s * 1.8, 0.0, 7.8), r(0.2), 8));
        let wing = prism_on(&WING.map(|[x, z]| [s * x, z]), -t, t, XZ, v(0.0, 0.0, 0.0));
        p.push(wing.rotate(-12.0, 0.0, s * 12.0).translate(0.0, 0.6, 0.0));
        let arm = [v(s * 1.4, 0.6, 2.0), v(s * 5.0, 1.2, 4.6), v(s * 9.6, 2.4, 5.8), v(s * 14.0, 3.6, 3.0)];
        p.push(k.chain(&arm, &[0.7, 0.55, 0.45, 0.3].map(r)));
        p.push(k.cap(v(s * 1.0, 0.4, -2.6), v(s * 1.0, 0.6, -4.0), r(0.5), r(0.35))); // leg
    }
    let bat = diff(&union(&p), &SIDES.map(|s| k.dot(v(s * 0.85, -1.85, 4.1), 0.3, 10)));
    let post = k.rod(v(0.0, 0.9, 0.0), v(0.0, 0.9, 18.5), 1.3);
    let foot = k.cyl(v(0.0, 0.9, 0.0), 3.0, 1.3, 1.0, 24);
    without_base(union(&[bat.translate(0.0, 0.0, 20.0), post, foot]))
}
