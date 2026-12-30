//! Jackalope (#2582), Small, 25 mm base: the jackrabbit with the horns of an antelope from the tall tales of Wyoming, often shown with
//! antlers. The town of Douglas, Wyoming, issues licenses to hunt it. This one has taken a hunter's license and his hat, and shows the
//! paper to whoever asks.
use crate::geom::{rot, v, V3, UP};
use crate::kits::folk::{at, curve, Local};
use crate::kits::legends::{blades, eye, floor, fur, hat, soil};
use crate::kits::lumberwoods::sitter;
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEAT: V3 = at(0.0, 2.2, 0.4);
const HEAD: V3 = at(0.0, 0.6, 10.2);
const PAPER: V3 = at(0.0, -3.6, 6.0);

fn body(cfg: &Cfg) -> Vec<Op> {
    let l = Local(SEAT, rot(0.0, 0.0, 0.0), 0.95);
    let mut o = sitter(&l);
    o.push(add(Cone(l.p(0.0, -0.4, 6.6), HEAD + v(0.0, 0.4, -0.4), 1.7, 1.45), 0.5));
    // the scut
    o.push(add(l.ell([0.0, 3.6, 1.7], [1.1, 1.0, 1.3]), 0.25));
    let limbs = [(l.p(0.0, 0.0, 7.4), l.p(0.0, 0.5, 1.4))];
    let coat = fur(cfg, &o, &limbs, 1.15, (0.32, 1.3), 2620, |p| p[2] > at(0.0, 0.0, 1.8)[2] && !(p[1] < -0.6 && p[0].abs() < 2.4 && p[2] > 6.5));
    o.extend(coat);
    for s in [-1.0, 1.0] {
        // the long hind feet of a hare
        let f = l.p(2.7 * s, -2.7, 0.35);
        o.push(add(Ellipsoid(f, v(0.9, 2.3, 0.65), rot(0.0, 0.0, 10.0 * s)), 0.25));
        for x in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.4, 0.4]) {
            o.push(add(Sphere(f + rot(0.0, 0.0, 10.0 * s) * v(x, -2.0, 0.0), 0.45), 0.08));
        }
        // the paws hold the paper at its edges
        let h = PAPER + v(2.35 * s, 0.05, -0.3);
        o.push(add(curve(&[l.p(1.5 * s, -0.8, 6.4), l.p(3.1 * s, -2.4, 5.0), h], &[1.0, 0.8, 0.65]), 0.3));
        o.push(add(Ellipsoid(h, v(0.7, 0.75, 0.85), rot(0.0, 0.0, 0.0)), 0.12));
        for z in cfg.choose(vec![-0.45, 0.0, 0.45], vec![-0.35, 0.35]) {
            o.push(add(Cone(h + v(0.1 * s, -0.5, z), h + v(-0.75 * s, -0.62, z), 0.3, cfg.pick(0.3, 0.45)), 0.05));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(4.0, 0.0, 6.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.75, 2.1, 1.75]), 0.4),
        add(l.ell([0.0, -1.7, -0.45], [1.15, 1.05, 0.95]), 0.35),
        add(l.ell([0.0, -2.65, 0.0], [0.42, 0.26, 0.28]), 0.05),
        sub(l.cone([0.0, -2.85, -0.3], [0.0, -2.75, -0.75], cfg.pick(0.1, 0.15), cfg.pick(0.1, 0.15)), 0.03),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.5, -2.2, -0.5], [0.6, 0.55, 0.5]), 0.1));
        o.push(add(l.cone([s * 0.2, -2.45, -0.85], [s * 0.2, -2.5, -1.55], cfg.pick(0.24, 0.36), cfg.pick(0.22, 0.34)), 0.04)); // teeth
        o.extend(eye(cfg, &l, [s * 1.2, -1.05, 0.45], 0.62, [0.45 * s, -1.0, 0.1], [0.5, 0.5]));
        o.push(add(l.tube(&[[s * 0.75, -1.85, 0.95], [s * 1.35, -1.6, 1.15], [s * 1.85, -0.8, 0.95]], &[cfg.pick(0.28, 0.4)]), 0.1));
        // ears, turned a little outward, hollow in front
        o.push(add(l.tube(&[[s * 0.8, 0.9, 1.2], [s * 1.2, 1.6, 3.8], [s * 1.5, 2.0, 6.2], [s * 1.5, 2.0, 7.8]], &[0.6, 1.0, 0.85, cfg.pick(0.35, 0.5)]), 0.2));
        o.push(sub(l.tube(&[[s * 1.1, 0.6, 2.8], [s * 1.45, 1.1, 4.8], [s * 1.55, 1.35, 6.6]], &[0.3, 0.42, 0.22]), 0.08));
        // antlers with two tines each
        let r = |x: f64| cfg.r_haft(x);
        o.push(add(l.tube(&[[s * 0.9, -0.3, 1.3], [s * 2.4, -0.4, 2.8], [s * 3.6, -0.7, 5.0], [s * 3.2, -1.3, 7.4]], &[r(0.6), r(0.55), r(0.48), cfg.pick(0.34, 0.5)]), 0.15));
        o.push(add(l.cone([s * 2.4, -0.4, 2.9], [s * 2.0, -1.7, 4.6], r(0.45), cfg.pick(0.32, 0.5)), 0.12));
        o.push(add(l.cone([s * 3.55, -0.7, 4.9], [s * 5.0, -0.8, 6.6], r(0.45), cfg.pick(0.32, 0.5)), 0.12));
    }
    o
}

/// The license: heading, a picture of a rabbit's head with antlers, lines, a seal.
fn license(cfg: &Cfg) -> Vec<Op> {
    let l = Local(PAPER, rot(-8.0, 0.0, 0.0), 1.0);
    let t = cfg.pick(0.34, 0.5);
    let w = cfg.pick(0.13, 0.2);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.0], [2.5, t, 1.9], 0.08), 0.05)];
    let mut line = |a: [f64; 2], b: [f64; 2]| o.push(sub(l.cone([a[0], -t, a[1]], [b[0], -t, b[1]], w, w), 0.03));
    line([-1.6, 1.35], [1.6, 1.35]);
    line([0.1, 0.5], [1.7, 0.5]);
    line([0.1, -0.2], [1.7, -0.2]);
    if !cfg.fdm {
        line([-1.4, 0.0], [-1.7, 0.8]);
        line([-0.9, 0.0], [-0.6, 0.8]);
    }
    o.push(sub(l.sphere([-1.15, -t - 0.1, -0.2], 0.42), 0.04));
    o.push(add(l.disc([1.3, -t + 0.1, -1.1], [1.3, -t - 0.3, -1.1], 0.55, 0.5, 0.05), 0.03));
    // it leans on the belly
    o.push(add(l.cone([0.0, 0.2, -0.4], [0.0, 3.0, -0.8], 0.8, 1.2), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, soil(cfg, 2621))];
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(license(cfg));
    ops.extend(hat(cfg, &Local(at(7.2, -4.8, 0.75), rot(6.0, -4.0, 20.0), 1.0), 2.7));
    ops.extend(blades(cfg, at(-7.6, -4.4, 0.3), 3.4, cfg.choose(8, 5), 2622));
    ops.extend(blades(cfg, at(6.6, 6.4, 0.3), 4.0, cfg.choose(8, 5), 2623));
    ops.push(add(crate::kits::folk::boulder(at(-7.0, 5.0, 0.4), v(2.0, 1.6, 1.4), rot(0.0, 0.0, 25.0), 2624), 0.15));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", (HEAD + UP * 1.75 - at(0.0, 0.0, 0.0))[2])])
}
