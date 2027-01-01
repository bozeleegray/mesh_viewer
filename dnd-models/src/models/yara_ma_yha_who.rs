//! Yara-ma-yha-who (#174), Small, 25 mm base: the little red man like a frog of southeastern Aboriginal Australia, as David Unaipon
//! told of him. He waits in a fig tree, drops on travelers who rest under it, holds on with the suckers of his hands and feet, and swallows
//! them whole with his toothless mouth; after a nap he brings them up again, a little shorter and redder. This one has got as far as the boots.
use crate::geom::{linspace, rot, v, M3, UP};
use crate::kits::common::leaf;
use crate::kits::folk::{at, curve, Local};
use crate::kits::legends::{eye, floor, hat, hide, soil, suckers, trunk};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;

/// Fig tree behind him, a root as his seat, leaves and figs.
fn tree(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        floor(DIAM, soil(cfg, 1741)),
        trunk(cfg, at(0.0, 7.2, -0.2), at(0.6, 7.6, 21.0), [3.3, 2.5], 1742),
        add(hide(curve(&[at(-9.6, 2.6, 0.4), at(-5.0, 3.4, 2.4), at(0.0, 3.2, 3.2), at(5.0, 4.0, 2.2), at(9.4, 4.8, 0.3)], &[1.0, 2.0, 2.6, 2.0, 0.9]), 1.0, 0.14, 1743), 0.5),
    ];
    // roots in the air, grown together with the trunk
    for (x0, x1, y1) in [(-2.2, -4.6, 8.4), (2.6, 5.0, 8.8), (-0.6, -2.6, 10.8), (1.2, 2.8, 11.2)] {
        o.push(add(curve(&[at(x0, 7.0, 19.0), at(0.6 * x0 + 0.5 * x1, 0.5 * (7.0 + y1) - 0.4, 10.0), at(x1, y1, 0.2)], &[0.6, 0.62, 0.95]), 0.3));
    }
    // two limbs with leaves and fruit
    for (s, y, z) in [(-1.0, 4.6, 24.0), (1.0, 5.4, 25.0)] {
        let e = at(8.2 * s, y, z);
        let line = [at(0.4, 7.4, 17.6), at(4.2 * s, 6.6, 21.0), e];
        o.push(add(curve(&line, &[1.3, 0.9, 0.55]), 0.4));
        for (t, d) in [(0.35, v(0.3 * s, -0.9, 0.5)), (0.6, v(0.7 * s, 0.6, 0.6)), (0.85, v(0.5 * s, -0.8, -0.2)), (1.0, v(s, -0.1, 0.4)), (1.0, v(0.2 * s, 0.3, 1.0))] {
            let c = line[1].lerp(e, t);
            let d = d.unit();
            o.extend(leaf(cfg, c + d * 1.3, v(0.0, -0.5, 1.0).perp(d).unit(), d, 1.9));
        }
        for t in [0.15, 0.55] {
            let c = line[1].lerp(e, t) - UP * 1.1;
            o.push(add(union![0.3; Sphere(c, 0.72), Cone(c, c + UP * 1.1, 0.5, cfg.tip(0.42))], 0.08));
        }
    }
    o
}

/// Round body, thin limbs, hands and feet with suckers.
fn body(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(hide(Ellipsoid(at(0.0, 1.0, 8.6), v(4.3, 3.9, 4.7), M3::ID), 1.6, 0.12, 1744), 0.2),
        // someone's knees and elbows show from inside
        add(Ellipsoid(at(-2.2, -1.9, 9.8), v(1.1, 0.9, 1.0), M3::ID), 0.7),
        add(Ellipsoid(at(1.6, -2.4, 7.0), v(1.2, 0.8, 1.0), M3::ID), 0.7),
        sub(Sphere(at(0.0, -2.95, 8.4), 0.36), 0.12),
    ];
    for s in [-1.0, 1.0] {
        let (hip, knee, heel) = (at(2.6 * s, 1.0, 6.2), at(6.3 * s, -3.4, 8.0), at(5.4 * s, -4.2, 1.6));
        o.push(add(curve(&[hip, hip.lerp(knee, 0.5) + UP * 0.6, knee], &[1.7, 1.45, 1.15]), 0.6));
        o.push(add(Cone(knee, heel, 1.15, 0.8), 0.3));
        suckers(cfg, &mut o, at(5.4 * s, -5.2, 1.2), v(0.15 * s, -1.0, 0.0), UP, &[-38.0, -13.0, 13.0, 38.0], 2.9, 0.55);
    }
    // right hand raised in greeting, left one on the belly
    let (sh, el, w) = (at(-3.3, 0.4, 12.0), at(-7.4, -1.6, 11.4), at(-7.8, -3.6, 15.4));
    o.push(add(curve(&[sh, el, w], &[1.15, 0.95, 0.72]), 0.5));
    suckers(cfg, &mut o, w + v(0.0, -0.1, 0.9), v(-0.12, -0.1, 1.0), v(0.0, -1.0, 0.0), &[-52.0, -18.0, 14.0, 46.0], 2.7, 0.52);
    let (sh, el, w) = (at(3.3, 0.4, 12.0), at(6.9, -1.4, 10.0), at(4.4, -3.5, 8.8));
    o.push(add(curve(&[sh, el, w], &[1.15, 0.95, 0.72]), 0.5));
    suckers(cfg, &mut o, w + v(-0.7, -0.3, 0.0), v(-1.0, -0.12, -0.1), v(0.25, 1.0, 0.0), &[-40.0, -14.0, 12.0, 38.0], 2.4, 0.52);
    o
}

/// The very big head, its mouth full of boots.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(0.0, -0.6, 16.4), rot(-10.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(union![1.4; l.ell([0.0, 0.2, 0.6], [4.7, 4.1, 3.5]), l.ell([0.0, -0.8, -1.3], [5.0, 3.7, 2.5])], 0.7),
        sub(l.ell([0.0, -4.4, -0.9], [3.5, 2.4, 1.6]), 0.25),
    ];
    let rim: Vec<[f64; 3]> = linspace(0.0, 360.0, 25).map(|a| { let (s, c) = a.to_radians().sin_cos(); [3.75 * c, -4.05 + 0.105 * (3.75 * c) * (3.75 * c), -0.9 + 1.75 * s] }).collect();
    o.push(add(l.tube(&rim, &[0.55]), 0.2)); // lips, and no tooth behind them
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 2.6, -1.5, 3.4], [1.75, 1.7, 1.6]), 0.4));
        o.extend(eye(cfg, &l, [s * 2.65, -2.1, 3.5], 1.35, [0.1 * s, -1.0, 0.1], [0.42, 0.42]));
        o.push(add(l.tube(&[[s * 1.4, -3.1, 4.1], [s * 2.7, -3.0, 4.75], [s * 3.9, -2.2, 4.1]], &[0.42]), 0.2)); // lid
        o.push(sub(l.sphere([s * 0.55, -4.15, 1.7], 0.26), 0.1));
        // boot: shin, sole across it, heel, laces
        let (a, b) = ([s * 1.15, -2.6, -1.0], [s * 1.45, -6.7, 0.1]);
        o.push(add(l.cone(a, b, 1.0, 0.95), 0.05));
        o.push(add(l.cone([a[0], -4.6, -0.5], [s * 1.33, -5.0, -0.4], 1.12, 1.12), 0.08));
        let toe = [s * 2.0, -7.3, 2.7];
        o.push(add(l.cone([b[0], -6.8, 0.2], toe, 0.95, 0.85), 0.2));
        o.push(add(l.cone([b[0], -7.55, -0.5], [toe[0], -8.0, 2.8], 0.72, 0.78), 0.1));
        for t in [0.35, 0.7] {
            let z = 0.2 + 2.5 * t;
            o.push(add(l.cone([b[0] - 0.6 + 0.5 * s * t, -6.05 - 0.4 * t, z], [b[0] + 0.6 + 0.5 * s * t, -6.05 - 0.4 * t, z], cfg.pick(0.17, 0.26), cfg.pick(0.17, 0.26)), 0.05));
        }
    }
    o
}

/// What the traveler had with him: a hat, a rolled blanket with two straps.
fn luggage(cfg: &Cfg) -> Vec<Op> {
    let mut o = hat(cfg, &Local(at(0.2, -8.8, 1.0), rot(10.0, 6.0, 0.0), 1.0), 2.5);
    o.push(add(Cone(at(0.2, -8.6, -0.2), at(0.2, -8.8, 1.0), 1.9, 1.9), 0.1)); // nothing hollow under it
    let (a, b) = (at(-9.8, -1.6, 1.5), at(-8.4, 3.4, 1.5));
    o.push(add(sculpt::disc(a, b, 1.45, 1.45, 0.25), 0.05));
    for t in [0.22, 0.78] {
        let c = a.lerp(b, t);
        o.push(add(sculpt::disc(c - (b - a) * 0.05, c + (b - a) * 0.05, 1.62, 1.62, 0.08), 0.03));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = tree(cfg);
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(luggage(cfg));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", 21.0)])
}
