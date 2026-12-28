//! Wolf, baseline figure (`creatures.py`), about 24 mm long; the dire wolf is the same figure, larger.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::{diff, union};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let mut p = vec![
        k.body(v(0.0, -3.8, 8.6), v(3.0, 3.4, 3.3), v(0.0, 3.8, 8.6), v(2.6, 3.2, 2.8)),
        k.ell(v(0.0, -4.6, 10.2), v(3.2, 2.6, 3.0)), // ruff
        k.cap(v(0.0, -5.0, 10.0), v(0.0, -7.6, 12.0), 2.3, 2.0),
        k.ell(v(0.0, -8.6, 12.4), v(2.25, 2.6, 2.05)),
        k.body(v(0.0, -9.8, 12.0), v(1.45, 1.2, 1.15), v(0.0, -12.6, 11.3), v(0.9, 0.9, 0.75)),
        k.ell(v(0.0, -11.3, 10.7), v(1.0, 1.6, 0.5)), // lower jaw
        k.dot(v(0.0, -13.35, 11.55), 0.5, 12),        // nose
        // tail
        k.chain(&[v(0.0, 6.2, 9.4), v(0.0, 8.6, 7.6), v(0.0, 10.2, 4.2), v(0.8, 10.4, 1.4)], &[1.3, 1.5, 1.2, 0.7]),
    ];
    for s in SIDES {
        p.push(k.horn(v(s * 1.25, -8.0, 14.0), v(0.75, 0.45, 0.6), v(s * 1.5, -7.6, 16.3), 0.2, 8));
        p.push(k.chain(&[v(s * 1.7, -4.6, 7.4), v(s * 1.8, -5.0, 3.8), v(s * 1.8, -5.4, 0.8)], &[1.25, 0.9, 0.8]));
        p.push(k.ell(v(s * 1.8, -6.0, 0.6), v(0.9, 1.3, 0.6)));
        p.push(k.chain(&[v(s * 1.8, 3.8, 8.2), v(s * 2.0, 5.6, 4.6), v(s * 1.9, 4.6, 0.8)], &[1.6, 0.95, 0.8]));
        p.push(k.ell(v(s * 1.9, 4.0, 0.6), v(0.9, 1.3, 0.6)));
    }
    without_base(diff(&union(&p), &SIDES.map(|s| k.dot(v(s * 0.95, -10.0, 13.3), 0.35, 10))))
}
