//! Giant Rat, baseline figure (`creatures.py`): its tail curls round it.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::{diff, union};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let tail = [v(0.0, 6.0, 3.8), v(0.6, 8.2, 1.4), v(2.6, 9.6, 0.6), v(5.4, 9.0, 0.6), v(7.6, 6.6, 0.6), v(8.6, 3.6, 0.6)];
    let mut p = vec![
        k.body(v(0.0, -2.6, 4.4), v(2.3, 2.8, 2.4), v(0.0, 3.0, 4.8), v(2.9, 3.6, 3.1)),
        k.body(v(0.0, -4.4, 5.6), v(1.8, 1.9, 1.7), v(0.0, -8.2, 4.8), v(0.55, 0.7, 0.55)),
        k.dot(v(0.0, -8.7, 4.9), 0.4, 10),
        k.chain(&tail, &k.thin([0.85, 0.7, 0.6, 0.5, 0.42, 0.35], 0.62)),
    ];
    for s in SIDES {
        let ear = k.cyl(v(0.0, 0.0, 0.0), 1.25, 1.25, cfg.fdm_min(0.45, 1.25), 20);
        p.push(ear.rotate(70.0, 0.0, s * -15.0).translate(s * 1.5, -3.7, 7.2));
        let fore = [v(s * 1.5, -2.8, 3.4), v(s * 1.8, -3.6, 1.6), v(s * 1.8, -4.2, 0.4)];
        p.push(k.chain(&fore, &k.thin([0.75, 0.5, 0.45], 0.62)));
        let hind = [v(s * 2.0, 3.4, 3.6), v(s * 2.3, 4.2, 1.5), v(s * 2.2, 2.8, 0.4)];
        p.push(k.chain(&hind, &k.thin([1.2, 0.7, 0.5], 0.62)));
        // whiskers of 0.2 mm cannot be printed on FDM at any thickness that still reads as whiskers
        if !cfg.fdm {
            p.push(k.chain_n(&[v(s * 0.4, -8.4, 4.8), v(s * 2.6, -8.8, 4.9)], &[0.12, 0.08], 6));
        }
    }
    without_base(diff(&union(&p), &SIDES.map(|s| k.dot(v(s * 1.0, -5.9, 6.0), 0.32, 10))))
}
