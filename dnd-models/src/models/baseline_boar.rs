//! Boar, baseline figure (`creatures.py`), with a mane ridge and tusks.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::{diff, union};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let mut p = vec![
        k.body(v(0.0, -3.0, 7.6), v(3.6, 3.8, 3.8), v(0.0, 4.0, 7.0), v(3.0, 3.4, 3.1)),
        k.body(v(0.0, -6.2, 8.0), v(2.5, 2.2, 2.4), v(0.0, -10.0, 6.8), v(1.3, 1.0, 1.2)),
        k.cyl(v(0.0, 0.0, 0.0), 1.35, 1.35, 0.6, 20).rotate(90.0, 0.0, 0.0).translate(0.0, -10.4, 6.8), // snout
        k.chain(&[v(0.0, -6.8, 10.6), v(0.0, -2.0, 11.6), v(0.0, 3.0, 10.4)], &[0.7, 0.9, 0.6]),        // mane ridge
        k.cap(v(0.0, 7.1, 8.0), v(0.5, 8.0, 6.0), 0.4, 0.25),
    ];
    for s in SIDES {
        p.push(k.chain(&[v(s * 1.1, -9.6, 6.1), v(s * 1.9, -9.9, 7.4), v(s * 1.8, -9.4, 8.6)], &[0.42, 0.33, 0.12]));
        p.push(k.horn(v(s * 1.7, -5.6, 10.0), v(0.7, 0.4, 0.6), v(s * 2.4, -5.0, 11.8), 0.2, 8));
        p.push(k.cap(v(s * 2.0, -3.6, 5.0), v(s * 2.0, -4.0, 0.6), 1.1, 0.8));
        p.push(k.cap(v(s * 2.0, 4.0, 5.0), v(s * 2.0, 4.4, 0.6), 1.2, 0.8));
    }
    without_base(diff(&union(&p), &SIDES.map(|s| k.dot(v(s * 1.35, -7.6, 8.7), 0.33, 10))))
}
