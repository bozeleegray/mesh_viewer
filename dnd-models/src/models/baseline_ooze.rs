//! Green Ooze, baseline figure (`creatures.py`): a mound of slime with two raised arms; a skull and a bone have half
//! sunk into it.
use crate::geom::v;
use crate::kits::baseline::{Shapes, without_base};
use crate::kits::skull::skull;
use crate::kits::village::{diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let mut rng = Rng::new(3);
    let mut p = vec![
        k.ell(v(0.0, 0.0, 2.6), v(9.5, 9.0, 4.0)),
        k.ell(v(0.8, -0.6, 6.0), v(6.4, 6.0, 4.4)),
        k.ell(v(0.0, 0.0, 9.4), v(3.6, 3.4, 3.4)),
        k.chain(&[v(4.0, -3.0, 6.0), v(7.0, -5.5, 10.0), v(8.0, -6.2, 13.0)], &[2.2, 1.4, 1.0]),
        k.cap(v(-4.0, -2.0, 6.0), v(-7.4, -4.0, 8.0), 2.0, 1.2),
    ];
    for _ in 0..9 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(4.0, 9.0));
        let z = rng.uniform(1.0, 3.6);
        p.push(k.ball(v(r * a.cos(), r * a.sin(), z), rng.uniform(1.6, 3.2)));
    }
    p.push(skull(cfg, false, 0.9)?.rotate(15.0, 0.0, 25.0).translate(-3.0, -6.4, 5.4));
    let bone = [v(2.0, -8.0, 2.0), v(6.5, -6.0, 3.2)];
    p.push(k.rod(bone[0], bone[1], 0.6));
    p.extend(bone.map(|q| k.ball(q, 0.9)));
    let pits = [v(1.5, -5.6, 8.4), v(-1.0, -3.0, 11.6), v(3.2, 5.0, 6.4)];
    without_base(diff(&union(&p), &pits.map(|q| k.ball(q, 0.9))))
}
