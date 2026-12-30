//! Queensland tiger (#174), Medium, 25 mm base: the yarri of the Aboriginal traditions of Queensland and a cryptid since 1871: a cat as large as
//! a dog, with stripes, a long tail, prominent front teeth and a bad temper. Every modern sighting that was looked into turned out to be a
//! feral cat. This is how it does it: it holds a mask of a house cat before its face, with a saucer of milk to go with it.
use crate::geom::{rot, v, V3, UP};
use crate::kits::common::leaf;
use crate::kits::folk::{at, curve, grip, Local};
use crate::kits::legends::{eye, floor, fur, soil};
use crate::kits::lumberwoods::{cat_head, paw, sitter, stripes};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Op};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEAT: V3 = at(1.6, 2.0, 0.4);
const HEAD: V3 = at(1.4, 0.2, 10.4);
/// Paw at the stick of the mask, and the middle of the mask.
const PAW: V3 = at(-4.0, -3.4, 6.2);
const MASK: V3 = at(-3.6, -4.0, 11.4);

fn body(cfg: &Cfg) -> Vec<Op> {
    let l = Local(SEAT, rot(0.0, 0.0, -6.0), 1.0);
    let mut o = sitter(&l);
    o.push(add(Cone(l.p(0.0, -0.5, 6.8), HEAD + v(0.0, 0.5, -0.4), 1.9, 1.7), 0.5));
    let (a, b) = (l.p(0.0, 0.0, 7.2), l.p(0.0, 0.6, 1.8));
    let marks = stripes(cfg, &o, a, b, 6, v(0.0, -1.0, 0.0), 62.0, 0.3);
    // short hair on the chest only: the stripes stay clear
    let coat = fur(cfg, &o, &[(a, l.p(0.0, 0.0, 3.6))], 1.0, (0.3, 1.1), 2670, |p| {
        let q = l.local(p);
        q[1] < -1.2 && q[0].abs() < 1.5
    });
    o.extend(marks);
    o.extend(coat);
    // forelegs: the left one on the ground, the right one with the stick
    let foot = l.p(1.6, -4.0, 0.55);
    o.push(add(curve(&[l.p(1.7, -1.0, 6.4), l.p(2.0, -2.6, 3.8), foot], &[1.3, 1.05, 0.9]), 0.4));
    paw(cfg, &mut o, foot, l.dir(0.1, -1.0, 0.0), 1.05, 0.9);
    let e = at(-3.6, -0.6, 5.0);
    o.push(add(curve(&[l.p(-1.7, -0.8, 6.4), e, PAW + v(0.2, 0.7, -0.2)], &[1.3, 1.0, 0.75]), 0.4));
    for s in [-1.0, 1.0] {
        paw(cfg, &mut o, l.p(2.75 * s, -2.7, 0.5), l.dir(0.4 * s, -1.0, 0.0), 1.15, 0.9);
    }
    // long tail with rings
    let t = [l.p(0.4, 3.0, 1.3), l.p(3.4, 4.0, 1.0), l.p(5.9, 1.6, 0.9), l.p(6.3, -2.4, 0.9), l.p(5.0, -5.4, 0.9)];
    o.push(add(curve(&t, &[1.0, 0.95, 0.9, 0.85, 0.7]), 0.3));
    let line = crate::kits::folk::spline(&t, 5);
    for i in (5..line.len() - 1).step_by(3) {
        o.push(sub(crate::kits::folk::hoop(line[i], line[i + 1] - line[i - 1], 1.0, cfg.pick(0.24, 0.32)), 0.06));
    }
    o
}

/// Its own face looks past the mask: low brow, and the two front teeth.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(2.0, 0.0, -14.0), 1.15);
    let mut o = cat_head(cfg, &l, 1.2);
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [s * 0.85, -1.5, 0.35], 0.52, [-0.35, -1.0, 0.0], [0.26, 0.5]));
        o.push(add(l.tube(&[[s * 0.3, -2.0, 0.6], [s * 0.95, -1.95, 1.0], [s * 1.75, -1.2, 1.1]], &[cfg.pick(0.32, 0.45)]), 0.1));
        // front teeth like a wombat's
        let r = cfg.pick(0.27, 0.42);
        o.push(add(l.cone([s * 0.24, -2.3, -0.9], [s * 0.22, -2.4, -2.0], r, 0.85 * r), 0.03));
        // stripes on the forehead and the cheeks
        o.push(sub(l.tube(&[[s * 0.35, -1.45, 1.55], [s * 0.4, -0.7, 1.95], [s * 0.35, 0.2, 2.0]], &[cfg.pick(0.17, 0.24)]), 0.05));
        o.push(sub(l.tube(&[[s * 1.75, -1.15, 0.0], [s * 2.15, -0.4, -0.2], [s * 2.2, 0.3, -0.1]], &[cfg.pick(0.17, 0.24)]), 0.05));
    }
    o
}

/// House cat, cut from a board and smiling, on a stick that ends in the ground.
fn mask(cfg: &Cfg) -> Vec<Op> {
    let l = Local(MASK, rot(0.0, 0.0, -12.0), 1.0);
    let (t, w) = (cfg.pick(0.42, 0.55), cfg.pick(0.15, 0.22));
    let r = cfg.r_haft(0.5);
    let axis = (MASK - PAW).unit();
    let foot = PAW - axis * (PAW[2] - at(0.0, 0.0, 0.2)[2]);
    let mut o = vec![add(Cone(foot, MASK, r, r), 0.05), add(l.disc([0.0, t, 0.0], [0.0, -t, 0.0], 2.5, 2.5, 0.12), 0.05)];
    o.extend(grip(cfg, PAW, axis, v(0.2, 1.0, 0.0).perp(axis).unit(), 0.5, 1.0, 1.0));
    for s in [-1.0, 1.0] {
        for k in [0.0, 0.33, 0.66] {
            o.push(add(l.cone([s * (1.0 + 0.3 * k), 0.0, 1.6 + 2.0 * k], [s * (2.0 - 0.15 * k), 0.0, 1.2 + 2.4 * k], t, t), 0.05));
        }
        o.push(sub(l.sphere([s * 0.9, -t - 0.15, 0.55], 0.42), 0.04)); // eyes to look through
        o.push(sub(l.tube(&[[0.0, -t, -0.55], [s * 0.6, -t, -1.1], [s * 1.2, -t, -0.6]], &[w]), 0.03));
        for z in cfg.choose(vec![-0.25, 0.1], vec![]) {
            o.push(sub(l.cone([s * 1.3, -t, z * 1.2 - 0.1], [s * 2.2, -t, z * 2.4], 0.12, 0.12), 0.03));
        }
    }
    o.push(add(l.sphere([0.0, -t, -0.2], cfg.pick(0.32, 0.42)), 0.03));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, soil(cfg, 2671))];
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(mask(cfg));
    // saucer
    let c = at(-1.2, -8.6, 0.4);
    ops.push(add(sculpt::disc(c, c + UP * 0.9, 1.4, 2.3, 0.12), 0.08));
    ops.push(sub(sculpt::disc(c + UP * 0.65, c + UP * 1.6, 1.75, 1.9, 0.05), 0.03));
    for (x, y, a) in [(-8.4, 1.0, 30.0), (-6.0, 6.8, 200.0), (4.0, 9.4, 110.0), (-7.4, -6.4, 70.0)] {
        ops.extend(leaf(cfg, at(x, y, 0.7), UP, rot(0.0, 0.0, a) * v(1.0, 0.0, 0.0), 1.6));
    }
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", (HEAD + UP * 2.1 - at(0.0, 0.0, 0.0))[2])])
}
