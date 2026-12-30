//! Squonk (#2582), Small, 25 mm base: the saddest animal of the hemlock forests of northern Pennsylvania. Its skin does not fit and is covered
//! with warts and moles; it hides, weeps without end, and dissolves in tears when it is cornered. Here the dissolving has begun: it sits in its
//! own puddle with a handkerchief, the bucket has run over, and a fish has moved in.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::folk::{at, curve, Local};
use crate::kits::folklore::fish;
use crate::kits::legends::{eye, floor, hide, water};
use crate::kits::lumberwoods::{paw, sitter};
use crate::kits::sculpt;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEAT: V3 = at(0.2, 1.9, 0.3);
const BUCKET: V3 = at(-6.9, -4.4, 0.2);

fn body(cfg: &Cfg) -> Vec<Op> {
    let l = Local(SEAT, rot(4.0, 0.0, 0.0), 1.0);
    let mut o = sitter(&l);
    // too much skin: rolls that hang over one another
    for (z, w, y) in [(1.5, 3.3, 0.1), (3.2, 3.2, 0.2), (4.9, 2.75, 0.0), (6.4, 2.2, -0.3)] {
        let line: Vec<[f64; 3]> = linspace(-150.0, 150.0, 15)
            .map(|a: f64| {
                let (s, c) = a.to_radians().sin_cos();
                [0.94 * w * s, y - 0.9 * w * c, z - 0.5 * c]
            })
            .collect();
        o.push(add(l.tube(&line, &[0.3, 0.55, 0.65, 0.55, 0.3]), 0.35));
    }
    // warts and moles
    let mut rng = Rng::new(2610);
    for _ in 0..cfg.choose(26, 12) {
        let (a, z) = (rng.uniform(-2.9, 2.9), rng.uniform(1.2, 7.0));
        let w = 3.15 - 0.2 * (z - 3.0).max(0.0);
        let p = l.p(0.95 * w * f64::sin(a), 0.2 - 0.95 * w * f64::cos(a), z);
        o.push(add(Sphere(p, cfg.pick(rng.uniform(0.32, 0.5), 0.55)), 0.12));
    }
    for s in [-1.0, 1.0] {
        paw(cfg, &mut o, SEAT + v(2.8 * s, -3.1, 0.35), v(0.35 * s, -1.0, 0.0), 1.1, 0.0);
    }
    // webbed toes on the left foot
    o.push(add(Ellipsoid(SEAT + v(3.2, -4.3, 0.05), v(1.0, 1.0, cfg.pick(0.32, 0.5)), rot(0.0, 0.0, 19.0)), 0.1));
    o
}

/// Head hanging, jowls and ears hanging, the handkerchief at its snout.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(SEAT + v(0.0, -2.0, 9.4), rot(12.0, 6.0, 8.0), 1.0);
    let mut o = vec![
        add(Cone(SEAT + v(0.0, -0.4, 6.4), l.p(0.0, 0.6, -0.4), 1.9, 1.8), 0.5),
        add(hide(l.ell([0.0, 0.0, 0.0], [2.6, 2.4, 2.2]), 1.0, 0.12, 2611), 0.6),
        add(l.ell([0.0, -2.1, -0.6], [1.35, 1.3, 1.0]), 0.4),
        add(l.ell([0.0, -3.25, -0.5], [1.05, 0.4, 0.8]), 0.1), // flat snout
        add(l.sphere([0.75, 0.3, 2.1], cfg.pick(0.42, 0.55)), 0.1), // a wart with its hair
        add(l.sphere([-1.5, -1.6, 1.0], cfg.pick(0.36, 0.5)), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.6, -1.2, -1.7], [0.95, 1.1, 1.35]), 0.35));
        o.push(add(l.tube(&[[s * 2.0, 0.4, 1.1], [s * 3.4, 0.2, 0.7], [s * 3.8, -0.1, -1.6], [s * 3.5, -0.4, -2.8]], &[0.65, 0.75, 0.85, 0.5]), 0.25));
        o.push(sub(l.sphere([s * 0.42, -3.7, -0.45], cfg.pick(0.24, 0.28)), 0.05));
        o.extend(eye(cfg, &l, [s * 1.05, -1.95, 0.75], 0.68, [0.15 * s, -1.0, 0.45], [0.42, 0.42]));
        // lids that slope down to the outside, bags below
        o.push(add(l.tube(&[[s * 0.35, -2.25, 1.6], [s * 1.1, -2.5, 1.35], [s * 1.95, -1.85, 0.7]], &[cfg.pick(0.34, 0.45)]), 0.1));
        o.push(add(l.tube(&[[s * 0.55, -2.5, 0.15], [s * 1.2, -2.4, 0.0], [s * 1.8, -1.85, 0.25]], &[cfg.pick(0.28, 0.42)]), 0.1));
        // tears, down the jowls and on to the belly
        let t = [[s * 1.5, -2.25, 0.2], [s * 1.75, -2.35, -1.2], [s * 1.8, -2.3, -2.6]];
        o.push(add(l.tube(&t, &[0.34, 0.42, 0.55]), 0.12));
        o.push(add(l.sphere([s * 1.8, -2.35, -2.9], 0.62), 0.15));
    }
    // a hand for each thing it still has: the handkerchief, and its knee
    let nose = l.p(0.35, -3.3, -1.5);
    let cloth = Ellipsoid(nose + v(0.2, -0.1, -1.0), v(1.5, 0.75, 1.7), rot(0.0, 12.0, 0.0));
    o.push(add(Displace(cloth, |p: V3| 0.22 * (2.6 * p[0] + 1.3 * p[2]).sin(), 0.25), 0.12));
    for (s, e, h) in [(1.0, v(4.0, -2.4, 5.2), nose + v(1.0, -0.2, -0.5)), (-1.0, v(-4.0, -1.6, 4.4), SEAT + v(-2.7, -2.9, 3.3))] {
        let sh = SEAT + v(1.9 * s, -0.6, 6.6);
        let e = SEAT + e;
        o.push(add(curve(&[sh, e, h], &[1.05, 0.9, 0.75]), 0.3));
        o.push(add(Sphere(h, 0.85), 0.15));
        for a in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.4, 0.4]) {
            let d = (h - e).unit();
            let side = d.cross(UP).unit();
            o.push(add(Cone(h, h + d * 1.0 + side * a - UP * 0.35, 0.42, cfg.pick(0.32, 0.5)), 0.1));
        }
    }
    o
}

fn bucket(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.4);
    let mut o = vec![
        add(sculpt::disc(BUCKET, BUCKET + UP * 4.0, 1.9, 2.4, 0.1), 0.1),
        sub(sculpt::disc(BUCKET + UP * 3.6, BUCKET + UP * 5.0, 1.9, 1.95, 0.05), 0.03),
        add(Ellipsoid(BUCKET + UP * 3.6, v(1.95, 1.95, 0.5), crate::geom::M3::ID), 0.03), // full to the brim
    ];
    for z in [0.9, 3.0] {
        o.push(add(Ring(BUCKET + UP * z, UP, 1.95 + 0.125 * z, r * 0.9), 0.05));
    }
    // what runs over
    let p = |x: f64, z: f64| BUCKET + v(x, -0.75 * x, z);
    o.push(add(curve(&[p(1.3, 3.9), p(1.95, 3.7), p(1.85, 1.6), p(2.1, 0.2)], &[0.5, 0.6, 0.55, 0.8]), 0.15));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, water(2612, vec![[0.2, -0.5, 9.0], [5.8, -7.0, 4.0]]))];
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(bucket(cfg));
    // the fish, half out of the water
    let f = Local(at(5.8, -7.0, 0.8), basis(v(0.2, 0.75, 0.65), v(0.6, 0.45, -0.75)), 0.62);
    ops.extend(fish(cfg, &f, 0.6));
    ops.push(add(union![0.4; Sphere(at(7.6, 5.4, 0.3), 1.1), Sphere(at(8.4, 4.2, 0.2), 0.8)], 0.3)); // moss on a stone
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", 12.1)])
}
