//! Giant Spider, baseline figure (`creatures.py`): eight arched legs and raised bands on the abdomen.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::union;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let mut p = vec![
        k.ell(v(0.0, -4.0, 7.0), v(4.2, 4.8, 3.4)),
        k.ell(v(0.0, 7.0, 10.0), v(7.0, 8.0, 6.4)),
        k.cap(v(0.0, -1.0, 7.4), v(0.0, 2.0, 8.6), 2.4, 2.4),
        k.ell(v(0.0, -8.2, 7.4), v(2.6, 1.8, 2.0)), // head
        k.ell(v(0.0, 7.0, 16.0), v(2.0, 4.5, 0.8)), // bands on the abdomen
    ];
    for s in SIDES {
        // fang and three eyes
        p.push(k.chain(&[v(s * 0.9, -9.4, 6.8), v(s * 1.1, -10.4, 4.6), v(s * 0.5, -10.0, 3.4)], &[0.75, 0.55, 0.2]));
        p.extend([(0.7, 8.6, 0.55), (1.6, 8.3, 0.4), (0.5, 9.4, 0.35)].map(|(x, z, r)| k.dot(v(s * x, -9.3, z), r, 10)));
        for (i, (angle, reach)) in [(-50.0_f64, 19.0), (-18.0, 20.0), (14.0, 20.0), (45.0, 19.0)].into_iter().enumerate() {
            let hip = v(s * 3.2, -5.5 + i as f64 * 1.8, 7.4);
            let (sin, cos) = angle.to_radians().sin_cos();
            let at = |part: f64, z: f64| hip + v(s * cos, sin, 0.0) * (reach * part) + v(0.0, 0.0, z);
            p.push(k.chain(&[hip, at(0.42, 8.5), at(0.82, 2.5), at(1.0, -6.8)], &[1.15, 0.95, 0.7, 0.5]));
        }
    }
    without_base(union(&p))
}
