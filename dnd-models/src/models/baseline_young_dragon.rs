//! Young Dragon, baseline figure (`creatures.py`): Large, wings raised, tail swept round to the right.
use crate::geom::v;
use crate::kits::baseline::{SIDES, Shapes, without_base};
use crate::kits::village::{diff, hull, union};
use crate::{Built, Cfg, Manifold, Result};

/// Smallest radius of a thin part on FDM.
const MIN: f64 = 0.62;

fn head(k: &Shapes) -> Manifold {
    let mut p = vec![
        k.ell(v(0.0, 0.0, 0.0), v(2.8, 3.2, 2.6)),
        k.body(v(0.0, -2.0, -0.4), v(2.2, 2.0, 1.8), v(0.0, -6.6, -1.0), v(1.3, 1.2, 1.0)),
        k.ell(v(0.0, -4.0, -2.0), v(1.7, 3.0, 0.8)),
    ];
    for s in SIDES {
        let horn = [v(s * 1.6, 1.0, 1.6), v(s * 2.6, 3.6, 2.6), v(s * 2.8, 6.4, 2.2)];
        p.push(k.chain(&horn, &k.thin([0.9, 0.6, 0.15], MIN)));
        let spike = [v(s * 2.0, 0.6, 0.2), v(s * 3.2, 2.6, 0.0), v(s * 3.6, 4.2, -0.6)];
        p.push(k.chain(&spike, &k.thin([0.5, 0.35, 0.1], MIN)));
        p.push(k.ell(v(s * 1.5, -1.6, 1.2), v(0.7, 0.9, 0.6)));
    }
    diff(&union(&p), &SIDES.map(|s| k.dot(v(s * 0.9, -7.4, -0.7), 0.35, 10)))
}

/// Arm, fingers and membrane of the wing on side s.
fn wing(k: &Shapes, s: f64) -> Vec<Manifold> {
    let (root, elbow, wrist) = (v(s * 3.6, -3.0, 15.0), v(s * 10.0, -0.6, 25.0), v(s * 16.0, 2.4, 32.0));
    let tips = [v(s * 24.0, 6.0, 25.0), v(s * 22.0, 9.0, 16.0), v(s * 15.0, 10.0, 11.0)];
    let [r0, r1] = k.thin([0.7, 0.3], MIN);
    let mut p = vec![k.cap(root, elbow, 1.4, 1.1), k.cap(elbow, wrist, 1.1, 0.9)];
    p.extend(tips.map(|t| k.cap(wrist, t, r0, r1)));
    let edge = [root, elbow, wrist, tips[0], tips[1], tips[2], v(s * 6.0, 5.0, 13.0), root];
    let ball = |q| k.dot(q, k.0.fdm_min(0.9, 1.25) / 2.0, 8);
    p.extend(edge.windows(2).map(|w| hull(&[ball(wrist), ball(w[0]), ball(w[1])])));
    p
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let k = Shapes(cfg);
    let neck = [v(0.0, -8.0, 13.5), v(0.0, -11.5, 18.0), v(0.0, -12.4, 23.0), v(0.0, -14.0, 26.5)];
    let tail =
        [v(0.0, 11.0, 10.0), v(0.0, 16.0, 6.0), v(4.0, 19.5, 2.0), v(10.0, 19.0, 1.0), v(14.5, 14.0, 1.0), v(15.0, 9.0, 1.0)];
    let [r0, r1] = k.thin([0.6, 0.3], MIN);
    let mut p = vec![
        k.body(v(0.0, -5.0, 11.0), v(5.4, 6.0, 5.4), v(0.0, 6.0, 10.0), v(5.0, 6.4, 4.8)),
        k.ell(v(0.0, -4.0, 8.4), v(4.2, 5.6, 3.0)), // belly plates
        k.chain(&neck, &[3.6, 2.8, 2.4, 2.2]),
        head(&k).translate(0.0, -15.5, 27.6),
        k.chain(&tail, &k.thin([3.6, 2.6, 1.9, 1.4, 1.0, 0.6], MIN)),
        // blade at the end of the tail
        hull(&[k.dot(v(15.0, 9.0, 1.0), r0, 10), k.dot(v(16.5, 6.5, 1.0), r1, 8), k.dot(v(13.5, 7.0, 1.0), r1, 8)]),
    ];
    for s in SIDES {
        p.push(k.chain(&[v(s * 4.0, -6.0, 10.0), v(s * 5.4, -8.4, 5.0), v(s * 5.0, -9.4, 1.0)], &[2.4, 1.8, 1.4]));
        let [c0, c1] = k.thin([0.55, 0.2], MIN);
        for dx in [-0.9, 0.0, 0.9] {
            p.push(k.cap(v(s * (5.0 + dx), -10.0, 0.8), v(s * (5.0 + dx * 1.3), -12.0, 0.4), c0, c1));
        }
        p.push(k.chain(&[v(s * 4.2, 6.0, 10.0), v(s * 6.4, 8.0, 5.6), v(s * 5.4, 6.0, 1.0)], &[3.0, 2.0, 1.4]));
        p.push(k.ell(v(s * 5.4, 4.4, 0.8), v(1.6, 2.6, 0.8)));
        p.extend(wing(&k, s));
    }
    // spines along neck and back
    let spines = [[-11.0, 20.0], [-12.0, 24.0], [-6.0, 15.6], [-1.0, 15.4], [4.0, 15.0], [9.0, 14.0], [14.0, 9.6]];
    let [r0, r1] = k.thin([0.9, 0.12], MIN);
    p.extend(spines.map(|[y, z]| k.cap(v(0.0, y, z), v(0.0, y + 1.6, z + 2.4), r0, r1)));
    without_base(union(&p))
}
