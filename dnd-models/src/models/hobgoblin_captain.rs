//! Hobgoblin Captain (#1060), Medium, 25 mm base: the battle, an hour before it starts. A tree stump is the table, a map lies on it, pebbles
//! are the enemy and acorns the legion; the captain points with the greatsword and thinks. A mouse is making off with the cavalry.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bow::bow_ops;
use crate::kits::folk::{at, boulder, curve, grip, mouse, Local, H};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::legion::{cuirass, pauldron, quiver, skirt, soldier, sword, topknot, vambrace};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::models::hobgoblin;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.9, 3.2, 1.4), at(3.5, -1.6, 1.4)];
const SWORD: V3 = at(-5.4, -3.6, 20.0);
/// Middle of the stump, and the height of the map on it.
const TABLE: (f64, f64) = (-3.4, -6.7);
const MAP: f64 = 6.9;
/// Where the captain wants to attack.
const POINT: V3 = at(TABLE.0 - 0.3, TABLE.1 + 0.2, MAP);

/// The joints; the left fist holds up the chin.
fn joints() -> (Joints, V3) {
    let mut p = Pose {
        scale: 1.02,
        pelvis: at(0.3, 1.5, 15.2),
        pelvis_rot: v(6.0, 0.0, -8.0),
        chest_rot: v(8.0, 0.0, -8.0),
        head_rot: v(8.0, 0.0, -14.0),
        head_scale: 1.14,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(SWORD, SWORD),
        elbow_pole: Sides(v(-1.0, 0.7, -0.5), v(0.8, -0.3, -1.0)),
        toe: Sides(v(-0.55, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    };
    let chin = p.solve().on_head(v(0.55, -2.35, -2.75));
    p.hand = Sides(SWORD, chin);
    (p.solve(), chin)
}

fn camp(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 3001))];
    o.push(add(boulder(at(7.6, 3.4, 0.4), v(2.2, 1.8, 1.6), rot(0.0, 6.0, 25.0), 3002), 0.2));
    o.push(add(boulder(at(6.4, -6.4, 0.3), v(1.4, 1.2, 1.1), rot(5.0, 0.0, 70.0), 3003), 0.2));
    for (i, (x, y)) in [(-8.8, 1.6), (4.0, 8.0), (8.6, -2.6), (-4.6, 8.2)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.6, cfg.choose(8, 5), 3004 + i as u64));
    }
    // the stump: roots, bark, a shoot that will be a tree again
    let l = Local(at(TABLE.0, TABLE.1, 0.0), M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, MAP - 0.4], 3.65, 3.35, 0.2), 0.3));
    for (a, len) in [(-160.0, 1.6), (-95.0, 1.3), (-40.0, 1.6), (25.0, 1.9), (160.0, 1.5)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let p = |r: f64, z: f64| [r * c, r * s, z];
        o.push(add(l.tube(&[p(2.9, 2.6), p(3.6, 1.2), p(3.6 + len, 0.3)], &[0.7, 0.85, 0.6]), 0.5));
    }
    let n = cfg.choose(26, 13);
    for i in 0..n {
        let a = 360.0 * f64::from(i) / f64::from(n);
        let p = |da: f64, z: f64, r: f64| { let (s, c) = (a + da).to_radians().sin_cos(); [r * c, r * s, z] };
        let w = 4.0 * (1.7 * f64::from(i)).sin();
        let line = [p(0.0, 0.8, 3.72), p(w, 2.6, 3.62), p(-w, 4.4, 3.5), p(0.4 * w, 6.0, 3.42)];
        o.push(sub(l.tube(&line, &[cfg.pick(0.2, 0.3)]), 0.12));
    }
    o.push(add(l.tube(&[[3.3, 1.2, 2.4], [4.4, 1.3, 3.2], [4.6, 1.4, 4.6]], &[0.42, 0.36, cfg.pick(0.28, 0.48)]), 0.1));
    for (y, r) in [(-0.6, -30.0), (0.7, 35.0)] {
        o.push(add(l.ell_r([4.6, 1.4 + y, 4.7], [cfg.pick(0.28, 0.42), 0.85, 0.5], rot(r, 0.0, 0.0)), 0.08));
    }
    o
}

/// Map, tower, armies.
fn plan(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(TABLE.0, TABLE.1, MAP), rot(0.0, 0.0, -8.0), 1.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, -0.3], [2.75, 2.35, 0.3], 0.1), 0.04)];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([2.8 * s, -2.35, 0.05], [2.8 * s, 2.35, 0.05], 0.42, 0.42), 0.06)); // it wants to roll up again
    }
    let w = cfg.pick(0.14, 0.22);
    o.push(sub(l.tube(&[[-2.2, -1.9, 0.02], [-1.1, -1.2, 0.02], [0.2, -1.4, 0.02], [0.9, -0.3, 0.02], [0.8, 1.0, 0.02], [1.6, 2.2, 0.02]], &[w]), 0.03)); // the river
    // the tower that is to fall
    let t = Local(l.p(-1.55, 1.05, 0.0), l.r, 1.0);
    o.push(add(t.disc([0.0, 0.0, -0.3], [0.0, 0.0, 1.9], 0.78, 0.68, 0.06), 0.05));
    o.push(add(t.disc([0.0, 0.0, 1.5], [0.0, 0.0, 2.05], 0.9, 0.92, 0.06), 0.05));
    o.push(sub(t.disc([0.0, 0.0, 1.8], [0.0, 0.0, 2.8], 0.5, 0.5, 0.03), 0.02));
    for i in 0..4 {
        let (s, c) = (90.0 * f64::from(i) + 45.0).to_radians().sin_cos();
        o.push(add(t.sphere([0.7 * c, 0.7 * s, 2.2], cfg.pick(0.3, 0.36)), 0.03));
    }
    o.push(sub(t.ell([0.0, -0.8, 0.35], [0.26, 0.3, 0.45]), 0.03));
    // pebbles against acorns
    for (x, y) in [(-2.0, -0.4), (-1.3, -0.75), (-0.35, 1.5)] {
        o.push(add(l.ell_r([x, y, 0.15], [0.46, 0.38, 0.36], rot(0.0, 0.0, 50.0 * x)), 0.04));
    }
    for (x, y) in [(1.7, -1.6), (0.75, -1.9), (1.75, -0.6)] {
        o.extend(acorn(cfg, &Local(l.p(x, y, 0.45), l.r, 1.0)));
    }
    // the cavalry leaves the field
    let m = Local(l.p(2.0, 1.1, -0.05), rot(0.0, 0.0, 62.0), 0.95);
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.35], [0.6, 1.5, 0.3], [-0.1, 2.3, 0.3]]));
    o.extend(acorn(cfg, &Local(m.p(0.0, -0.95, 0.95), m.r * rot(60.0, 0.0, 0.0), 1.0)));
    o
}

/// Acorn standing on its tip, its cap up; its middle at the origin of l.
fn acorn(cfg: &Cfg, l: &Local) -> Vec<Op> {
    vec![
        add(l.ell([0.0, 0.0, 0.0], [0.42, 0.42, 0.55]), 0.04),
        add(l.ell([0.0, 0.0, 0.32], [0.52, 0.52, 0.32]), 0.02),
        add(l.cone([0.0, 0.0, 0.5], [0.08, 0.0, 0.85], cfg.pick(0.24, 0.36), cfg.pick(0.22, 0.36)), 0.05),
    ]
}

/// Bow and quiver, crossed on the back.
fn archery(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, j.s);
    let mut o = quiver(cfg, c.p(-2.0, 3.6, -4.6), c.p(2.1, 4.0, 3.2), cfg.choose(6, 4));
    let back = c.dir(0.0, -1.0, 0.0);
    let hold = c.p(-0.2, 5.6, -0.6);
    o.extend(bow_ops(cfg, hold, c.dir(-0.55, 0.05, 1.0), back, 17.0, 0.92, hold + back * 1.0));
    o.push(add(Cone(c.p(-0.1, 2.0, -0.6), hold, 0.75, 0.62), 0.12)); // the hook it hangs on
    let strap = [c.p(-3.2, 1.6, -3.0), c.p(-2.6, -2.2, -2.2), c.p(0.0, -3.1, 0.2), c.p(2.3, -2.4, 2.4), c.p(2.8, 0.3, 3.4), c.p(2.2, 2.6, 2.9)];
    o.push(add(curve(&strap, &[cfg.pick(0.46, 0.56)]), 0.08));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, det, ears) = hobgoblin::head_ops(cfg, j);
    // it is the first part of its own list and takes no blend there
    o[0].k = 0.4;
    let l = Local(j.head, j.rh, j.hs);
    o.extend(topknot(cfg, &l, &[[0.0, 0.7, 3.2], [0.1, 1.9, 3.9], [0.3, 3.3, 2.6], [0.5, 3.7, 0.2]]));
    o.extend(ears);
    o.extend(det);
    // rings in the left ear, a scar across the brow
    o.push(add(Ring(l.p(2.75, 1.25, -0.15), l.dir(0.5, 1.0, 0.0), 0.42, cfg.pick(0.24, 0.36)), 0.05));
    o.push(sub(l.tube(&[[-0.55, -2.4, 1.25], [-0.9, -2.35, 0.6], [-1.15, -2.1, -0.5]], &[0.1, 0.14, 0.1]), 0.04));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (j, chin) = joints();
    let mut ops = camp(cfg);
    ops.extend(plan(cfg));
    ops.extend(soldier(&j, [H + 0.15; 2]));
    ops.extend(cuirass(cfg, &j));
    ops.extend(skirt(cfg, &j, 4.2));
    for s in [-1.0, 1.0] {
        ops.extend(vambrace(cfg, &j, s));
        ops.extend(pauldron(cfg, &j, s, 0.98));
        ops.push(add(Ellipsoid(j.knee[s] - UP * 0.1, v(1.32, 1.3, 1.2), M3::ID), 0.15)); // padded knees
        for t in [0.18, 0.34] {
            let (a, k) = (j.ankle[s], j.knee[s]);
            ops.push(add(Ring(a.lerp(k, t), (k - a).unit(), 1.08, cfg.pick(0.26, 0.4)), 0.06)); // boot straps
        }
    }
    ops.extend(archery(cfg, &j));
    ops.extend(head(cfg, &j));
    // the fist under the chin
    let up = (chin - j.elbow[1.0]).unit();
    let across = v(-1.0, 0.25, 0.0).perp(up);
    ops.extend(grip(cfg, chin - up * 0.35, across, v(0.1, -1.0, 0.1), 0.42, 0.95, -1.0));
    ops.push(add(Sphere(chin - up * 0.35, 0.62), 0.1));
    let d = POINT - SWORD;
    let reach = 1.5;
    ops.extend(sword(cfg, j.hand[-1.0], d, v(0.45, -1.0, 0.0), [d.len() - reach + 0.3, 0.95], [4.4, 2.5], reach, v(-1.0, -0.1, 0.0)));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let (j, chin) = joints();
        for (a, b) in [(j.hand[-1.0], SWORD), (j.hand[1.0], chin), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
