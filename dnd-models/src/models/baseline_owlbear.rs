//! Owlbear, baseline figure (`creatures.py`): Large, upright, claws raised in front.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::{diff, hull, union};
use crate::{Built, Cfg, Manifold, Result};

fn head(k: &Shapes) -> Manifold {
    let mut p = vec![
        k.ell(v(0.0, 0.0, 0.0), v(6.4, 5.4, 5.6)),
        k.ell(v(0.0, -2.4, 0.4), v(5.6, 3.0, 4.6)), // facial disk
        // beak
        hull(&[
            k.ell(v(0.0, -4.6, 0.4), v(1.5, 1.0, 1.6)),
            k.dot(v(0.0, -7.2, -1.4), 0.4, 10),
            k.ell(v(0.0, -5.0, -1.6), v(1.1, 1.0, 0.8)),
        ]),
    ];
    p.extend(SIDES.map(|s| k.horn(v(s * 3.8, -0.6, 4.0), v(1.4, 1.0, 1.2), v(s * 5.4, -0.2, 8.0), 0.35, 10)));
    let sockets = SIDES.map(|s| k.ball(v(s * 2.4, -5.0, 1.8), 1.0));
    let [a, b] = SIDES.map(|s| k.dot(v(s * 2.4, -4.3, 1.8), 0.8, 12));
    union(&[diff(&union(&p), &sockets), a, b])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let mut p = vec![
        k.body(v(0.0, 0.6, 14.0), v(8.0, 6.6, 8.0), v(0.0, 0.2, 25.0), v(8.4, 6.2, 6.4)),
        k.ell(v(0.0, -3.2, 18.0), v(6.0, 4.0, 7.0)), // chest feathers
        head(&k).translate(0.0, -0.8, 33.0),
    ];
    // tufts on the back
    let tufts = [[-3.0, 22.0], [3.0, 22.0], [0.0, 16.0], [-4.0, 12.0], [4.0, 12.0]];
    p.extend(tufts.map(|[x, z]| k.ell(v(x, 5.6, z), v(2.6, 1.4, 3.0))));
    for s in SIDES {
        p.push(k.chain(&[v(s * 5.0, 0.6, 8.0), v(s * 5.6, -0.6, 3.6), v(s * 5.4, -1.2, 1.2)], &[3.4, 2.8, 2.4]));
        p.push(k.ell(v(s * 5.4, -2.6, 1.0), v(2.6, 3.4, 1.4)));
        for x in [-1.2, 0.0, 1.2].map(|dx| s * (5.4 + dx)) {
            p.push(k.cap(v(x, -5.0, 1.0), v(x, -6.8, 0.4), 0.55, 0.2));
        }
        let (elbow, hand) = (v(s * 11.2, -2.0, 18.0), v(s * 9.0, -9.0, 20.0));
        p.push(k.cap(v(s * 8.0, 0.0, 25.0), elbow, 3.2, 2.6));
        p.push(k.cap(elbow, hand, 2.6, 2.2));
        p.push(k.ball(hand, 2.4));
        for dx in [-1.4, 0.0, 1.4] {
            p.push(k.cap(hand + v(0.0, -1.0, 0.0), hand + v(s * dx, -4.2, -1.4), 0.65, 0.2));
        }
    }
    without_base(union(&p))
}
