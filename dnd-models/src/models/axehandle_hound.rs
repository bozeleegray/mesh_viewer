//! Axehandle hound (#2582), Medium, 25 mm base: the dog of the tales of Minnesota and Wisconsin with a head shaped like the blade of an axe
//! and a body shaped like its handle. It eats the axe handles that are left out at night, but not those of red oak. One is between its teeth; the
//! axe in the stump has a handle of red oak, and nobody has touched it.
use crate::geom::{basis, rot, v, V3, UP};
use crate::kits::folk::{at, curve, Local};
use crate::kits::legends::{blades, eye, floor, soil};
use crate::kits::lumberwoods::{axe, paw, stump};
use crate::kits::sculpt;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Func, Op};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Middle of the body, and where it looks (degrees from -y).
const BODY: V3 = at(-0.6, 2.6, 6.0);
const TURN: f64 = -52.0;
const STUMP: V3 = at(5.6, -5.4, 0.2);
const STUMP_H: f64 = 3.6;

fn dog(cfg: &Cfg) -> Vec<Op> {
    let l = Local(BODY, rot(0.0, 0.0, TURN), 1.0);
    // the helve: a knob behind, a slim grip, thicker toward the head
    let mut o = vec![add(l.tube(&[[0.0, 7.4, 0.5], [0.0, 6.0, 0.0], [0.0, 2.4, 0.2], [0.0, -1.4, -0.1], [0.0, -4.0, 1.4], [0.0, -5.4, 2.8]], &[1.35, 1.75, 1.35, 1.55, 1.7, 1.45]), 0.2)];
    // whip of a tail, wagging
    o.push(add(l.tube(&[[0.0, 7.6, 1.0], [0.4, 8.8, 2.8], [-0.4, 9.2, 4.8]], &[0.7, 0.55, cfg.r_haft(0.42)]), 0.3));
    for (y, k) in [(-1.4, 1.0), (5.4, 1.12)] {
        for s in [-1.0, 1.0] {
            let foot = l.p(1.7 * s, y - 0.5 - 0.6 * s, -5.2);
            o.push(add(l.cone([0.8 * s, y, -0.6], [1.6 * s, y + 0.5, -2.8], 1.25 * k, 0.85), 0.5));
            o.push(add(Cone(l.p(1.6 * s, y + 0.5, -2.8), foot, 0.85, 0.7), 0.3));
            paw(cfg, &mut o, foot, l.dir(0.1 * s, -1.0, 0.0), 0.9, 0.5);
        }
    }
    o.extend(head(cfg, &Local(l.p(0.0, -5.6, 3.6), l.r, 1.0)));
    o
}

/// The blade: 1 mm thick at the edge in front, 6 mm high there. The jaw below it holds the handle.
fn head(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let k = *l;
    let edge = cfg.pick(0.42, 0.52);
    let blade = move |p: V3| {
        let q = k.local(p);
        let t = ((-q[1] - 0.6) / 4.4).clamp(0.0, 1.0);
        let (wide, high) = (1.35 + (edge - 1.35) * t, 1.45 + 1.9 * t * t);
        let front = -q[1] - 5.0 + 0.07 * (q[2] - 0.2) * (q[2] - 0.2);
        0.8 * (q[0].abs() - wide).max((q[2] - 0.2).abs() - high).max(front).max(q[1] - 1.3)
    };
    let (c, e) = (l.p(0.0, -1.9, 0.2), V3::splat(5.0));
    let mut o = vec![
        add(Func(blade, c - e, c + e), 0.12),
        add(l.ell([0.0, 0.6, 0.2], [1.6, 1.5, 1.6]), 0.3),
        // poll at the back of the head
        add(l.cuboid([0.0, 1.5, 0.6], [1.0, 0.9, 1.0], 0.3), 0.15),
        add(l.cone([0.0, 0.2, -1.6], [0.0, -2.9, -2.9], 1.05, 0.62), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, l, [s * 0.95, -0.9, 0.9], 0.62, [0.8 * s, -0.7, -0.5], [0.42, 0.42]));
        o.push(add(l.tube(&[[s * 0.8, -1.7, 1.5], [s * 1.35, -1.1, 1.65], [s * 1.5, -0.1, 1.45]], &[cfg.pick(0.28, 0.42)]), 0.1));
        // long ears
        o.push(add(l.tube(&[[s * 1.2, 0.8, 1.3], [s * 2.2, 0.9, 0.7], [s * 2.35, 0.8, -1.2], [s * 2.0, 0.7, -2.2]], &[0.55, 0.65, 0.8, 0.5]), 0.15));
    }
    // the handle across its jaws, one end already gone
    let r = cfg.pick(0.62, 0.7);
    o.push(add(l.tube(&[[-4.6, -1.7, -1.9], [-1.5, -1.8, -1.8], [2.0, -1.8, -1.8], [3.6, -1.7, -1.95]], &[1.25 * r, r, r, r]), 0.04));
    for (y, z) in [(-1.3, -1.3), (-2.1, -1.4), (-1.7, -2.4)] {
        o.push(sub(l.sphere([3.75, y, z], 0.45), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.75, -1.8, -0.9], [s * 0.7, -1.85, -1.7], cfg.pick(0.32, 0.45), cfg.pick(0.24, 0.42)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, soil(cfg, 2650))];
    ops.push(stump(cfg, STUMP, 2.7, STUMP_H, 2651));
    ops.extend(dog(cfg));
    // the axe: its edge in the wood, the red oak handle up and to the left
    let top = STUMP + v(-0.3, 0.0, STUMP_H + 1.3);
    let knob = top + v(4.0, 3.4, 7.2);
    let d = (top - knob).unit();
    ops.extend(axe(cfg, &Local(knob, basis(d, d.cross(UP)), 1.0), (top - knob).len() + 0.9));
    // crumbs of its meal
    let mut rng = Rng::new(2652);
    for (x, y) in [(-8.6, -4.6), (-6.4, -7.6), (-3.2, -8.8), (-9.4, -1.2), (-4.8, -5.4)] {
        let m = rot(rng.uniform(-10.0, 10.0), rng.uniform(-10.0, 10.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(at(x, y, 0.7), v(rng.uniform(0.7, 1.2), 0.5, 0.4), 0.12, m), 0.06));
    }
    ops.extend(blades(cfg, at(-6.6, 7.6, 0.3), 3.4, cfg.choose(8, 5), 2653));
    ops.push(add(curve(&[at(0.8, -9.6, 0.5), at(2.0, -10.4, 0.6), at(3.4, -10.2, 0.4)], &[0.6]), 0.1));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", 13.0)])
}
