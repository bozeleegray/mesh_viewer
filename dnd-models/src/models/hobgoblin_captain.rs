//! Hobgoblin Captain (#1060), Medium, 25 mm base: no plan survives contact. The plan of the battle lies on a war drum, her blocks of troops in
//! perfect lines. A mouse sits at the ford with a crumb of the rations, where no troops were foreseen, and she has just ordered it to withdraw.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, grip, lock, mouse, Disc, Local, H};
use crate::kits::harness;
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::models::hobgoblin;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-5.0, 2.6, 2.05), at(0.6, 0.4, 2.05)];
/// Right hand on the greatsword that stands on its point, left hand over the plan.
const HILT: V3 = at(-8.0, -3.6, 18.4);
const FINGER: V3 = at(4.0, -3.4, 15.6);
const DRUM: V3 = at(5.3, -5.6, 0.0);
const TOP: f64 = 8.0;

fn joints() -> Joints {
    Pose {
        scale: 1.08,
        pelvis: at(-2.4, 2.4, 16.4),
        pelvis_rot: v(4.0, 0.0, 14.0),
        chest_rot: v(10.0, 0.0, 6.0),
        head_rot: v(26.0, 0.0, 22.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HILT, FINGER),
        elbow_pole: Sides(v(-1.0, 0.6, -0.3), v(1.0, 0.7, -0.2)),
        toe: Sides(v(-0.6, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Half-plate: cuirass, shoulders, arms and knees; the shins are in boots.
fn armor(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, c) = harness::cuirass(cfg, j);
    let (t, belt) = harness::tassets(cfg, j);
    o.extend(t);
    for s in [-1.0, 1.0] {
        o.extend(harness::arm(cfg, j, s, false));
        o.extend(pose::leg(j, s, 1.06));
        o.push(add(Sphere(j.knee[s] + j.toe[s] * 0.2, 1.5 * j.s), 0.06));
        let (a, b) = pose::boot_ops(j, s, true, 0.72, j.ankle[s][2] - 1.5);
        o.extend(a);
        o.extend(b);
    }
    // sign of the legion on the breast: a ring with fangs for rays
    let q = c.p(0.0, -2.95, 0.5);
    let n = c.dir(0.0, -1.0, 0.1);
    let m = basis(n, UP);
    o.push(add(Ring(q, n, 0.95, cfg.pick(0.28, 0.42)), 0.05));
    for i in 0..cfg.choose(8, 6) {
        let (s, k) = (TAU * f64::from(i) / f64::from(cfg.choose(8, 6))).sin_cos();
        let u = m.0[0] * s + m.0[1] * k;
        o.push(add(Cone(q + u * 0.95, q + u * 1.95 - n * 0.15, 0.34, cfg.pick(0.24, 0.42)), 0.05));
    }
    // pouch and rolled orders on the belt
    let (p, out) = belt.on(62.0, 0.6, 0.6);
    o.push(add(Ellipsoid(p, v(1.2, 0.85, 1.3), basis(UP, out)), 0.12));
    let (p, _) = belt.on(-60.0, 0.9, 0.55);
    o.push(add(Cone(p - UP * 1.9, p + UP * 1.6, 0.6, 0.6), 0.08));
    // longbow and quiver on the back
    let l = Local(j.chest, j.rc, j.s);
    o.extend(harness::bow(cfg, l.p(-3.6, 3.0, -7.0), l.p(4.0, 3.2, 8.0), l.dir(0.0, 1.0, 0.0)));
    let (a, b) = (l.p(2.2, 3.0, -3.8), l.p(-1.8, 3.3, 3.2));
    o.push(add(Disc(a, b, 1.35, 0.2), 0.15));
    let d = (b - a).unit();
    for x in [-0.6, 0.1, 0.75] {
        o.extend(harness::shaft(cfg, b + l.r * v(x, 0.25 * x, 0.0) - d * 1.5, d + l.r * v(0.1 * x, 0.0, 0.0), 5.4 + 0.5 * x, true));
    }
    o
}

/// Hobgoblin with hair drawn back into a tail through a ring.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let (mut o, det, ears) = hobgoblin::head_ops(cfg, j);
    o.push(add(l.ell([0.0, 0.75, 0.85], [2.0, 2.05, 1.9]), 0.15));
    o.extend(det);
    o.extend(ears);
    o.push(add(l.cone([0.0, 1.6, 2.0], [0.0, 2.6, 2.9], 0.85, 0.7), 0.12));
    o.push(add(Ring(l.p(0.0, 2.3, 2.6), l.dir(0.0, 1.0, 0.9), 0.75, cfg.pick(0.3, 0.44)), 0.05));
    o.extend(lock(cfg, &l, &[[0.0, 2.3, 2.6], [0.3, 3.8, 3.2], [0.8, 4.6, 1.6], [0.9, 4.4, -1.2]], [1.0, 0.0, 0.0], 0.7, 4, (0.52, 0.32), 0.12));
    if !cfg.fdm {
        // a scar over the left brow
        o.push(sub(l.tube(&[[0.7, -2.25, 1.3], [1.0, -2.3, 0.5], [1.35, -1.9, -0.7]], &[0.1, 0.13, 0.09]), 0.04));
    }
    o
}

/// The greatsword on its point, her fist round the grip.
fn sword(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let tip = at(-8.6, -5.4, 0.2);
    let d = (tip - h).unit();
    let half = 2.2;
    let len = (tip - h).len() - half;
    let mut o = harness::sword(cfg, h, d, v(0.35, -1.0, 0.0), half, [len, 1.15], 2.7);
    o.extend(grip(cfg, h, d, (j.elbow[-1.0] - h).perp(d).unit(), cfg.r_haft(0.44), 1.08, -1.0));
    o
}

/// The left hand: a fist with the forefinger down at the mouse.
fn finger(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (h, w) = (j.hand[1.0], j.wrist[1.0]);
    let d = (h - w).unit();
    let p = (mouse_at().c + UP * 3.4 - h).unit();
    let side = d.cross(UP).unit();
    let mut o = vec![add(Cone(w, h, 0.85, 1.0), 0.15), add(Ellipsoid(h + d * 0.4, v(1.1, 0.85, 1.1), basis(d, UP)), 0.2)];
    let a = h + d * 0.8 - side * 0.65;
    o.push(add(Cone(a, a + p * 2.6, cfg.r_feature(0.42), cfg.r_feature(0.36)), 0.1));
    for x in [-0.1, 0.4, 0.9] {
        let q = h + d * 0.95 + side * x;
        o.push(add(Cone(q, q - UP * 0.75 - d * 0.5, cfg.r_feature(0.38), cfg.r_feature(0.36)), 0.06));
    }
    o
}

/// The mouse's frame: on the plan, looking up at her.
fn mouse_at() -> Local {
    Local(DRUM + v(0.2, 0.9, TOP + 0.35), rot(0.0, 0.0, -145.0), 0.88)
}

fn plan(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Disc(DRUM - UP * 0.2, DRUM + UP * TOP, 3.7, 0.25), 0.15),
        add(Ellipsoid(DRUM + UP * (0.5 * TOP), v(4.05, 4.05, 3.2), M3::ID), 0.6),
    ];
    let e = cfg.pick(0.42, 0.52);
    for z in [0.9, TOP - 0.5] {
        o.push(add(Ring(DRUM + UP * z, UP, 3.85, e), 0.08));
    }
    // cords of the drum in a zigzag
    let n = 8;
    for i in 0..2 * n {
        let q = |i: usize| {
            let (s, c) = (TAU * i as f64 / (2 * n) as f64).sin_cos();
            DRUM + v(s, c, 0.0) * 4.0 + UP * if i % 2 == 0 { 1.1 } else { TOP - 0.7 }
        };
        let (a, b) = (q(i), q(i + 1));
        let m = a.lerp(b, 0.5) + (a.lerp(b, 0.5) - DRUM).with_z(0.0).unit() * 0.28;
        o.push(add(crate::kits::folk::curve(&[a, m, b], &[cfg.pick(0.3, 0.45)]), 0.06));
    }
    // the sheet, its near edge rolled over the rim
    let turn = rot(0.0, 0.0, 35.0);
    let l = Local(DRUM + UP * (TOP + 0.1), turn, 1.0);
    o.push(add(Cuboid(l.c, v(3.1, 2.3, cfg.pick(0.32, 0.42)), 0.15, turn), 0.05));
    for x in [-3.1, 3.1] {
        o.push(add(l.cone([x, -2.2, 0.35], [x, 2.2, 0.35], 0.5, 0.5), 0.08));
    }
    if !cfg.fdm {
        // the river
        o.push(sub(l.tube(&[[-2.5, 0.2, 0.36], [-1.0, 0.7, 0.36], [0.6, 0.0, 0.36], [2.5, 0.6, 0.36]], &[0.17]), 0.05));
    }
    // her troops
    for x in [-2.0, -0.7, 0.6, 1.9] {
        o.push(add(l.cuboid([x, -1.4, 0.65], [0.42, 0.42, 0.6], 0.08), 0.04));
    }
    o.extend(mouse(cfg, &mouse_at(), &[[0.0, 0.8, 0.35], [0.6, 1.5, 0.35], [1.5, 1.4, 0.35]]));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = vec![floor(DIAM, soil(cfg, 6001))];
    ops.extend(armor(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(sword(cfg, j));
    ops.extend(finger(cfg, j));
    ops.extend(plan(cfg));
    // stones
    for (x, y, r) in linspace(0.0, 3.0, 4).map(|i| (-7.0 + 2.2 * i, 8.6 + 0.5 * i - 0.3 * i * i, 0.9 - 0.12 * i)) {
        ops.push(add(crate::kits::folk::boulder(at(x, y, 0.5), v(1.3 * r, r, 0.9 * r), M3::ID, 6002 + (10.0 * r) as u64), 0.1));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], HILT), (j.hand[1.0], FINGER), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // she looks at the mouse
        let d = (mouse_at().p(0.0, 0.0, 1.4) - j.head).unit();
        assert!(d.dot(j.rh * v(0.0, -1.0, 0.0)) > 0.8, "{}", d.dot(j.rh * v(0.0, -1.0, 0.0)));
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }

}
