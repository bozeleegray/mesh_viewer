//! Killer Whale, baseline figure (`creatures.py`): Large, surfacing, head toward -Y, belly on the base.
//! A tapered spindle, widest a third of the way back from a rounded melon, with a squared snout and a lower jaw of its
//! own. The tail thins into a peduncle with two broad flukes; a tall swept fin stands on the back and two paddles hang
//! from the flanks. Scaled 1.2 times so that it fills the base.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, scaled, without_base};
use crate::kits::village::{diff, union};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let spine = [
        [-13.0, 3.2, 2.2],
        [-10.0, 4.2, 3.1],
        [-6.0, 4.6, 3.5],
        [-1.0, 4.4, 3.4],
        [4.5, 3.6, 2.7],
        [9.5, 2.5, 1.9],
        [13.0, 1.9, 1.3],
        [16.0, 1.9, 1.2],
    ];
    let fin = [v(0.0, -2.0, 7.2), v(0.0, 0.8, 9.6), v(0.0, 3.4, 9.0), v(0.0, 4.4, 7.8)];
    let mut p = vec![
        k.chain_n(&spine.map(|[y, z, _]| v(0.0, y, z)), &spine.map(|q| q[2]), 36),
        k.oval(v(0.0, -10.5, 3.6), v(3.3, 3.4, 3.2), 40), // melon
        k.oval(v(0.0, -14.4, 3.7), v(2.3, 1.4, 1.8), 40), // snout
        k.oval(v(0.0, -13.4, 1.9), v(2.0, 2.4, 0.9), 40), // lower jaw
        k.chain_n(&fin, &k.thin([1.2, 0.9, 0.5, 0.3], 0.62), 24),
    ];
    for s in SIDES {
        // turned about the root of the fluke, so that it stays on the peduncle
        let fluke = k.oval(v(0.0, 0.0, 0.0), v(3.6, 1.7, cfg.fdm_min(0.34, 0.55)), 48).rotate(-12.0 * s, 0.0, 0.0);
        p.push(fluke.rotate(0.0, 0.0, s * 14.0).translate(s * 3.6, 16.2, 2.9));
        let paddle = [v(s * 3.2, -5.5, 3.0), v(s * 4.3, -5.9, 2.1), v(s * 4.8, -5.4, 1.0)];
        p.push(k.chain(&paddle, &k.thin([1.0, 0.8, 0.45], 0.62)));
        p.push(k.ell(v(s * 4.9, -5.2, 0.9), v(1.0, 1.1, cfg.fdm_min(0.3, 0.5))));
    }
    let mut cuts = SIDES.map(|s| k.dot(v(s * 3.2, -8.8, 5.5), 0.45, 10)).to_vec(); // eyes
    cuts.push(k.dot(v(0.0, 17.6, 2.8), 1.1, 12)); // notch between the flukes
    without_base(scaled(&diff(&union(&p), &cuts), 1.2))
}
