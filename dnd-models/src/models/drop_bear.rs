//! Drop bear (#174), Medium, 25 mm base: the predatory cousin of the koala that Australians warn their visitors about. It has coarse
//! orange fur with dark mottling, strong forearms to climb and to hold on with, and broad premolars instead of canines; it drops out of a tree
//! onto its prey. Forks in the hair are said to keep it off. This one has eaten, and has found a use for the fork.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::claws;
use crate::kits::common::leaf;
use crate::kits::folk::*;
use crate::kits::folklore::{coat, earth, fork};
use crate::kits::place;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.92;
/// Axis, radius and height of the broken trunk.
const TREE: [f64; 2] = [0.0, 3.0];
const THICK: f64 = 4.1;
const TALL: f64 = 12.6;
const HAT: V3 = v(-2.4, -6.9, H + 0.25);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 2.6, TALL + 1.9),
        pelvis_rot: v(14.0, 0.0, 0.0),
        chest_rot: v(26.0, 0.0, -6.0),
        head_rot: v(-22.0, 10.0, -10.0),
        head_scale: 1.5,
        torso_mul: 0.88,
        leg_mul: 0.7,
        arm_mul: 1.02,
        ankle: Sides(at(-3.9, -1.1, TALL - 2.6), at(4.0, -0.9, TALL - 3.6)),
        knee_pole: Sides(v(-1.0, -0.6, 0.5), v(1.0, -0.6, 0.5)),
        hand: Sides(at(-4.6, -6.6, TALL + 7.0), at(3.3, -2.6, TALL + 0.6)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.5), v(1.0, -0.2, 0.3)),
        ..Pose::default()
    }
    .solve()
}

/// Smooth gum trunk with strips of bark hanging from it, snapped off on top.
fn tree(cfg: &Cfg) -> Vec<Op> {
    let (big, small) = (Noise3::new(2.8, 1771), Noise3::new(0.8, 1772));
    let fine = cfg.pick(0.12, 0.05);
    let [tx, ty] = TREE;
    let trunk = move |p: V3| {
        let (x, y, z) = (p[0] - tx, p[1] - ty, p[2] - H);
        let a = x.atan2(-y);
        // roots at the foot
        let r = THICK + 2.6 * (-z / 1.7).exp() * (0.6 + 0.4 * (5.0 * a + 0.6).cos()) + 0.18 * (7.0 * a + 0.25 * z).sin() + 0.3 * big.at(p) + fine * small.at(v(p[0], p[1], 0.3 * p[2]));
        // splinters, higher at the back
        let e = TALL - 0.6 + (0.75 * y).max(-0.6) + 0.55 * (4.7 * a).sin() * (0.4 + 0.15 * x.hypot(y));
        (0.8 * (x.hypot(y) - r)).max(0.6 * (z - e))
    };
    let mut o = vec![add(Func(trunk, v(-9.0, -5.0, H - 0.6), v(9.0, 11.6, H + TALL + 4.6)), 0.25)];
    for (i, a) in [-2.3_f64, -1.15, 0.35, 1.5, 2.5].into_iter().enumerate() {
        let p = |r: f64, z: f64, b: f64| at(tx + r * (a + b).sin(), ty - r * (a + b).cos(), z);
        let z = 8.6 - 1.1 * (i % 3) as f64;
        let line = [p(THICK - 0.1, z, 0.0), p(THICK + 0.25, z - 2.4, 0.05), p(THICK + 0.7, z - 4.6, 0.12), p(THICK + 0.45, z - 6.4, 0.2)];
        for b in [-0.09, 0.0, 0.09] {
            let q: Vec<V3> = line.iter().map(|q| *q + v(a.cos(), a.sin(), 0.0) * (b * 5.0)).collect();
            o.push(add(curve(&q, &[0.34, 0.42, 0.4, cfg.pick(0.28, 0.45)]), 0.15));
        }
    }
    // scratches of its claws
    for (x, z) in [(-1.6, 7.6), (0.9, 5.2)] {
        for k in 0..3 {
            let q = x + 0.6 * k as f64;
            let y = |x: f64| ty - (THICK * THICK - x * x).sqrt() - 0.05;
            o.push(sub(Cone(at(q, y(q), z), at(q - 0.5, y(q - 0.5), z - 2.2), 0.2, 0.12), 0.06));
        }
    }
    // a side shoot with leaves
    let s = [at(3.4, 5.0, 8.0), at(6.0, 5.8, 9.6), at(7.6, 5.6, 12.0)];
    o.push(add(curve(&s, &[0.75, 0.6, 0.46]), 0.25));
    for (t, d) in [(0.55, v(0.8, -0.7, -0.5)), (0.8, v(0.9, 0.6, -0.3)), (1.0, v(0.1, -0.5, 1.0)), (1.0, v(0.8, 0.1, 0.6))] {
        let c = if t < 1.0 { mix(s[1], s[2], 2.0 * t - 1.0) } else { s[2] };
        let d = d.unit();
        o.extend(leaf(cfg, c + d * 1.2, v(0.2, -0.6, 0.8).perp(d).unit(), d, 1.55));
    }
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 1.7, 1.1);
    let r = |x: f64| x * S;
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.hip[s], j.knee[s], r(1.95), r(1.45)), 0.6));
        o.push(add(Cone(j.knee[s], j.ankle[s], r(1.4), r(1.05)), 0.4));
        // the hind feet grip the trunk
        let a = j.ankle[s];
        let inward = v(-0.75 * s, -0.75, -0.25);
        claws::hand(cfg, &mut o, a, inward, v(-0.6 * s, 0.8, 0.0), 1.05, 22.0, 24.0, 1.1, 30.0);
        o.push(add(Ellipsoid(a, v(r(1.1), r(1.1), r(1.0)), M3::ID), 0.3));
        // forearms like a wrestler's
        let (sh, e, w) = (j.sh[s], j.elbow[s], j.wrist[s]);
        o.push(add(Cone(sh, e, r(1.6), r(1.25)), 0.5));
        o.push(add(union![0.4; Cone(e, w, r(1.35), r(0.92)), Sphere(mix(e, w, 0.35), r(1.5))], 0.4));
    }
    // left: claws over the edge of the wood; right: closed round the fork
    let w = j.hand[1.0];
    o.push(add(Cone(j.wrist[1.0], w, r(0.95), r(0.9)), 0.2));
    claws::hand(cfg, &mut o, w, v(0.1, -1.0, -0.35), v(0.0, -0.35, -1.0), 1.15, 22.0, 34.0, 1.3, 25.0);
    let h = j.hand[-1.0];
    let tooth = muzzle(j).p(-0.55, -2.35, -1.2);
    let d = (tooth - h).unit();
    grip_paw(cfg, &mut o, j, h, d);
    // the prongs end at the tooth
    let k = 0.72;
    let m = M3([d.cross(v(0.3, -1.0, 0.2)).unit(), d.cross(d.cross(v(0.3, -1.0, 0.2)).unit()), d]);
    o.extend(fork(cfg, &Local(tooth - d * (7.7 * k), m, k)));
    o
}

/// Paw round the handle of the fork, whose direction is d.
fn grip_paw(cfg: &Cfg, o: &mut Vec<Op>, j: &Joints, h: V3, d: V3) {
    let back = (j.wrist[-1.0] - h).perp(d).unit();
    let side = d.cross(back);
    o.push(add(Cone(j.wrist[-1.0], h + back * 0.6, 0.85, 0.82), 0.2));
    o.push(add(Ellipsoid(h + back * 0.45, v(0.85, 0.75, 1.05), M3([side, back, d])), 0.2));
    let r = cfg.pick(0.36, 0.48);
    for t in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.55, 0.05, 0.65]) {
        let q = |x: f64, y: f64| h + side * x + back * y + d * t;
        o.push(add(curve(&[q(0.85, 0.5), q(0.75, -0.5), q(-0.15, -0.8), q(-0.7, -0.3)], &[r, r, r, cfg.pick(0.24, 0.45)]), 0.06));
    }
}

fn muzzle(j: &Joints) -> Local {
    Local(j.head, j.rh, j.hs * 0.86)
}

/// The face of a koala with the mouth of something else.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = muzzle(j);
    let mut o = vec![
        add(Cone(j.chest + j.rc * v(0.0, 0.3, 1.8), l.p(0.0, 0.4, -0.6), 1.9, 1.7), 0.7),
        add(l.ell([0.0, 0.1, 0.3], [2.35, 2.05, 2.05]), 0.4),
        add(l.ell([0.0, -1.35, -0.5], [1.5, 1.15, 1.05]), 0.35),
        add(l.ell([0.0, -1.0, -1.55], [1.25, 1.25, 0.6]), 0.2), // lower jaw
        sub(l.ell([0.0, -2.05, -1.05], [1.05, 1.05, 0.42]), 0.08),
        // the large bare nose
        add(l.ell([0.0, -2.25, 0.35], [0.62, 0.45, 0.98]), 0.06),
        add(l.ell([0.0, -1.7, -1.32], [0.6, 0.7, 0.2]), 0.05), // tongue
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.34, -2.62, -0.02], cfg.pick(0.17, 0.2)), 0.04));
        o.push(sub(l.sphere([s * 1.18, -1.72, 0.75], 0.42), 0.12));
        o.push(add(l.sphere([s * 1.14, -1.52, 0.75], 0.42), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 1.18 - 0.06, -1.93, 0.72], 0.13), 0.02));
        }
        o.push(add(l.tube(&[[s * 0.6, -2.0, 1.05], [s * 1.15, -1.9, 1.3], [s * 1.75, -1.35, 1.3]], &[0.26]), 0.12)); // low brow
        // premolars like chisels, above and below
        let t = cfg.pick(0.24, 0.32);
        for (x, z0, z1) in [(0.55, -0.7, -1.12), (0.3, -1.5, -1.12)] {
            o.push(add(union![0.03; l.cone([s * x, -2.2, z0], [s * x, -2.35, z1], t, 0.8 * t), l.cone([s * (x + 0.2), -2.1, z0], [s * (x + 0.2), -2.25, z1], t, 0.8 * t)], 0.03));
        }
        // round ears, with long hair in them
        let c = [s * 2.45, 0.35, 1.75];
        let m = rot(0.0, 0.0, s * 24.0);
        o.push(add(l.ell_r(c, [1.35, 0.55, 1.35], m), 0.25));
        o.push(sub(l.ell_r([c[0] + 0.12 * s, c[1] - 0.55, c[2]], [0.9, 0.35, 0.9], m), 0.12));
        for a in linspace(0.0, TAU * 0.86, cfg.choose(10, 6)) {
            let (n, k) = (a - 0.6).sin_cos();
            let q = |r: f64, y: f64| [c[0] + s * r * k, c[1] + y + 0.44 * r * k * 0.5, c[2] + r * n];
            o.push(add(l.tube(&[q(0.95, -0.15), q(1.45, -0.25), q(1.9, -0.05)], &[0.3, 0.27, cfg.pick(0.2, 0.32)]), 0.08));
        }
        // whiskers of coarse fur on the cheeks
        for (z, y) in cfg.choose(vec![(0.1, -0.9), (-0.4, -0.95), (-0.9, -0.8)], vec![(-0.1, -0.9), (-0.8, -0.8)]) {
            o.push(add(l.tube(&[[s * 1.7, y, z], [s * 2.25, y + 0.25, z - 0.35], [s * 2.6, y + 0.5, z - 0.9]], &[0.36, 0.3, cfg.pick(0.2, 0.32)]), 0.1));
        }
    }
    o
}

/// What is left of the visitor: a hat with forks in it, which did not help, and a camera.
fn leftovers(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2;
    let mut o = vec![ground(r_top, 1.2, earth(cfg, 1773))];
    // brim, turned up on one side; crown with a dent, a band
    let brim = move |p: V3| {
        let q = p - HAT;
        let r = q[0].hypot(1.12 * q[1]);
        let rise = 0.35 + 0.05 * r * r * (0.35 + 0.65 * ((q[0] / 3.0).max(0.0))) ;
        (0.75 * ((q[2] - rise).abs() - cfg_t(r))).max(r - 3.5)
    };
    o.push(add(Func(brim, HAT + v(-3.6, -3.3, -0.4), HAT + v(3.6, 3.3, 2.2)), 0.05));
    o.push(add(union![0.3; place::Disc { a: HAT, b: HAT + UP * 2.5, ra: 1.95, rb: 1.6, ease: 0.45 }], 0.2));
    o.push(add(place::Disc { a: HAT - UP * 0.4, b: HAT + UP * 0.5, ra: 2.5, rb: 2.6, ease: 0.1 }, 0.05)); // nothing hollow under it
    o.push(sub(Ellipsoid(HAT + UP * 2.85, v(0.6, 1.5, 0.65), M3::ID), 0.25));
    o.push(add(hoop(HAT + UP * 0.95, UP, 1.95, cfg.pick(0.3, 0.42)), 0.05));
    for (x, y, lx, ly) in [(-1.15, -0.2, -0.24, -0.1), (0.1, 0.95, 0.04, 0.22), (1.15, -0.45, 0.26, -0.14)] {
        let d = v(lx, ly, 1.0).unit();
        let a = v(1.0, 0.0, 0.0).perp(d).unit();
        // handles up, as they were stuck into the hair
        o.extend(fork(cfg, &Local(HAT + v(x, y, 1.7) + d * 3.4, M3([a, -d.cross(a), -d]), 0.58)));
    }
    // camera on its back edge, with its strap
    let l = Local(at(5.6, -5.6, 1.35), rot(-12.0, 0.0, 24.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.75, 0.75, 1.1], 0.15), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 1.2], [0.65, 0.6, 0.4], 0.12), 0.05));
    o.push(add(l.disc([0.0, -0.6, 0.0], [0.0, -1.55, 0.0], 0.85, 0.75, 0.06), 0.03));
    o.push(sub(l.ell([0.0, -1.65, 0.0], [0.5, 0.3, 0.5]), 0.04));
    o.push(add(l.sphere([1.15, 0.0, 1.15], 0.36), 0.04));
    let strap: Vec<V3> = [[1.75, 0.0, 0.7], [2.5, -0.9, -0.6], [2.2, -2.4, -0.95], [0.2, -3.0, -0.95], [-1.9, -2.2, -0.95], [-2.4, -0.7, -0.5], [-1.75, 0.0, 0.7]].iter().map(|q| l.p(q[0], q[1], q[2])).collect();
    o.push(add(curve(&strap, &[cfg.pick(0.32, 0.48)]), 0.1));
    for (x, y, a) in [(8.6, -1.6, 30.0), (-8.2, -1.8, 160.0), (0.9, -10.4, 80.0), (-7.8, 6.6, 250.0)] {
        let d = rot(0.0, 0.0, a) * v(1.0, 0.0, 0.0);
        o.extend(leaf(cfg, at(x, y, 0.65), UP, d, 1.5));
    }
    o
}

/// Half the thickness of the brim at the distance r from its middle.
fn cfg_t(r: f64) -> f64 {
    0.38 - 0.02 * r
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = leftovers(cfg);
    ops.extend(tree(cfg));
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    let mut f = field(cfg, &ops, 0.1);
    let mut limbs = vec![(j.pelvis, j.chest + j.rc * v(0.0, 0.0, 2.4))];
    for s in [-1.0, 1.0] {
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s])]);
    }
    let (l, h) = (muzzle(&j), j.hand[-1.0]);
    coat(cfg, &mut f, &limbs, 1.0, (0.33, 1.35), 1774, |p| p[2] > H + TALL + 0.8 && (p - h).len() > 1.9 && (p - l.c).len() > 3.4);
    figure(finish(cfg, f, DIAM)?, &[("top", l.p(0.0, 0.1, 2.35)[2] - H)])
}
