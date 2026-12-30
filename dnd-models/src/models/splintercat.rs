//! Splintercat (#2582), Medium, 25 mm base: the cat of American lumber camp tales that breaks trees with its hard forehead in stormy
//! nights, looking for raccoons and honey. It has found the raccoon: the tree is in splinters, some of them are in the cat, and the tenant
//! leans out of the window to complain.
use crate::geom::{linspace, rot, v, M3, V3, UP};
use crate::kits::common::leaf;
use crate::kits::folk::{at, curve, Local};
use crate::kits::legends::{eye, floor, fur, soil, trunk};
use crate::kits::lumberwoods::{cat_head, paw, sitter};
use crate::kits::sculpt;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEAT: V3 = at(3.2, -0.6, 0.4);
const HEAD: V3 = at(3.0, -2.4, 10.0);
const TREE: V3 = at(-4.6, 4.2, 0.0);
/// Window of the raccoon, on the front of the trunk.
const HOLE: V3 = at(-4.6, 1.5, 11.6);

fn body(cfg: &Cfg) -> Vec<Op> {
    let l = Local(SEAT, rot(0.0, 0.0, -10.0), 0.95);
    let mut o = sitter(&l);
    o.push(add(Cone(l.p(0.0, -0.5, 6.8), HEAD + v(0.0, 0.5, -0.4), 1.75, 1.6), 0.5));
    // the forelegs: one props it up, the other one feels the bump
    let (sh, prop) = (l.p(1.6, -1.2, 6.2), l.p(1.4, -3.9, 0.55));
    let up = [l.p(-1.6, -1.0, 6.4), l.p(-3.9, -2.4, 6.6), HEAD + v(-2.2, -1.0, 2.0)];
    o.push(add(curve(&[sh, l.p(1.9, -2.6, 3.6), prop], &[1.25, 0.95, 0.8]), 0.4));
    o.push(add(curve(&up, &[1.25, 1.0, 0.8]), 0.4));
    let limbs = [(l.p(0.0, 0.0, 7.4), l.p(0.0, 0.5, 1.4))];
    let coat = fur(cfg, &o, &limbs, 1.2, (0.33, 1.35), 2640, |p| p[2] > at(0.0, 0.0, 1.8)[2]);
    o.extend(coat);
    paw(cfg, &mut o, prop, l.dir(0.1, -1.0, 0.0), 0.95, 0.6);
    for s in [-1.0, 1.0] {
        paw(cfg, &mut o, l.p(2.7 * s, -2.7, 0.5), l.dir(0.4 * s, -1.0, 0.0), 1.05, 0.7);
    }
    o.push(add(Ellipsoid(up[2], v(0.95, 0.8, 0.8), M3::ID), 0.2));
    for a in cfg.choose(vec![-0.6, 0.0, 0.6], vec![-0.45, 0.45]) {
        o.push(add(Cone(up[2], up[2] + v(0.75, 0.8 * a - 0.2, 0.55), 0.42, cfg.pick(0.32, 0.48)), 0.1));
    }
    // tail with a bristling end
    let t = [l.p(0.3, 3.0, 1.2), l.p(2.6, 4.6, 0.9), l.p(4.6, 3.6, 0.8), l.p(5.4, 1.4, 0.8)];
    o.push(add(curve(&t, &[0.9, 0.9, 1.15, 0.5]), 0.3));
    o
}

/// Flat hard forehead with a bump, a plaster, and what is left of the last tree; the eyes no longer agree.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(-6.0, -9.0, -8.0), 1.05);
    let mut o = cat_head(cfg, &l, 1.8);
    o.push(add(l.ell([0.0, -1.15, 1.0], [1.6, 0.9, 0.85]), 0.3));
    o.push(add(l.sphere([-0.25, -1.5, 2.0], 0.85), 0.15));
    for k in [-1.0, 1.0] {
        let m = l.r * rot(0.0, 45.0 * k, 0.0);
        o.push(add(Cuboid(l.p(0.95, -2.0, 1.35), v(0.95, cfg.pick(0.32, 0.45), 0.34), 0.1, m), 0.03));
    }
    for (x, z, d) in [(-1.35, 1.2, [-0.8, -1.0, 0.5]), (0.35, 1.5, [0.35, -1.0, 0.9]), (-0.75, 0.95, [-0.35, -1.2, 0.0])] {
        let r = cfg.pick(0.3, 0.48);
        o.push(add(l.cone([x, -1.5, z], [x + 1.7 * d[0], -1.5 + 1.7 * d[1], z + 1.7 * d[2]], r, cfg.pick(0.22, 0.44)), 0.05));
    }
    for (s, look, r) in [(-1.0, [0.55, -1.0, 0.45], 0.68), (1.0, [0.5, -1.0, -0.5], 0.56)] {
        o.extend(eye(cfg, &l, [s * 0.85, -1.5, 0.25], r, look, [0.34, 0.34]));
    }
    // the tongue hangs out at the side
    o.push(add(l.tube(&[[0.4, -1.9, -1.15], [0.65, -2.55, -1.3], [0.75, -2.7, -2.1]], &[0.42, 0.42, 0.4]), 0.06));
    o
}

/// Raccoon to its elbows in the hole, one fist raised.
fn tenant(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HOLE + v(0.3, -1.0, 0.2), rot(10.0, 0.0, 22.0), 0.85);
    let mut o = vec![
        sub(Ellipsoid(HOLE - v(0.0, 0.2, 0.0), v(1.9, 1.6, 2.4), M3::ID), 0.25),
        add(Cone(HOLE + v(0.0, 1.6, -0.9), l.p(0.0, 0.4, -0.6), 1.35, 1.2), 0.1),
        add(l.ell([0.0, 0.0, 0.0], [1.7, 1.5, 1.35]), 0.2),
        add(l.cone([0.0, -0.9, -0.3], [0.0, -2.2, -0.5], 0.8, cfg.pick(0.38, 0.5)), 0.2),
        add(l.sphere([0.0, -2.45, -0.35], cfg.pick(0.32, 0.42)), 0.03),
        sub(l.ell([0.0, -1.75, -1.05], [0.42, 0.5, 0.3]), 0.05), // it shouts
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.2, 0.2, 1.25], [0.6, cfg.pick(0.32, 0.5), 0.65], rot(0.0, 0.0, s * 14.0)), 0.1));
        o.push(add(l.cone([s * 1.2, -0.5, -0.4], [s * 2.0, -0.4, -0.9], 0.5, cfg.pick(0.26, 0.45)), 0.12));
        // the mask lies in a groove, the eyes in the mask
        o.push(sub(l.ell_r([s * 0.75, -1.3, 0.2], [0.62, 0.4, 0.36], rot(0.0, s * 20.0, 0.0)), 0.06));
        o.push(add(l.sphere([s * 0.62, -1.05, 0.22], cfg.pick(0.34, 0.42)), 0.03));
    }
    let fist = HOLE + v(2.4, -2.6, 0.6);
    o.push(add(curve(&[HOLE + v(0.9, 0.4, -1.1), HOLE + v(2.4, -1.4, -1.6), fist], &[0.8, 0.65, 0.6]), 0.15));
    o.push(add(Sphere(fist, 0.8), 0.1));
    o.push(add(curve(&[HOLE + v(-0.9, 0.4, -1.4), HOLE + v(-1.5, -0.9, -1.7), HOLE + v(-1.4, -1.6, -2.4)], &[0.75, 0.6, 0.55]), 0.15));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, soil(cfg, 2641)), trunk(cfg, TREE, TREE + UP * 17.4, [3.4, 2.9], 2642)];
    // the splinters that still stand, and the crack from the blow
    for (i, a) in linspace(0.3, 5.6, cfg.choose(9, 6)).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let h = 2.2 + 1.5 * (2.7 * i as f64).sin().abs();
        ops.push(add(Cone(TREE + d * 2.1 + UP * 16.4, TREE + d * 2.6 + UP * (17.4 + h), 0.8, cfg.pick(0.24, 0.45)), 0.2));
    }
    let (x, y) = (TREE[0] + 1.6, TREE[1] - 2.5);
    let crack = [v(x, y, HOLE[2] - 2.6), v(x + 0.4, y + 0.3, HOLE[2] - 4.6), v(x - 0.2, y - 0.1, HOLE[2] - 6.4), v(x + 0.3, y + 0.1, HOLE[2] - 8.2)];
    ops.push(sub(curve(&crack, &[0.5, 0.42, 0.34, 0.2]), 0.08));
    ops.extend(tenant(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    // wood all over the ground
    let mut rng = Rng::new(2643);
    for (x, y) in [(-7.4, -5.6), (-3.0, -8.4), (-9.6, -1.8), (7.6, 6.0), (3.0, 8.6), (8.6, -6.0)] {
        let m = rot(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), rng.uniform(0.0, 180.0));
        let k = rng.uniform(1.3, 2.1);
        ops.push(add(Cuboid(at(x, y, 0.75), v(k, 0.5, 0.42), 0.15, m), 0.08));
    }
    ops.extend(leaf(cfg, at(-5.6, -8.2, 0.75), UP, v(0.8, 0.6, 0.0), 1.5));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", (HEAD + UP * 1.95 - at(0.0, 0.0, 0.0))[2])])
}
