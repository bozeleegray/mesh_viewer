//! Hobgoblin Warlord (#1060), Medium, 25 mm base: appearances matter. He points out the next country with his sword and takes three arrows on
//! the shield without a look. Nine javelins stand in the case on his back. A goblin on its knees goes on polishing his right boot,
//! because the last one stopped.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::{at, curve, grip, Disc, Local, Mouth, H};
use crate::kits::harness;
use crate::kits::legends::{floor, person, soil};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::models::hobgoblin;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-3.2, -0.6, 2.1), at(3.4, 2.6, 2.1)];
const HILT: V3 = at(-8.2, -3.0, 24.4);
/// Along the sword.
const EDGE: V3 = v(-0.05, -0.2, 0.98);
const STRAP: V3 = at(5.0, -3.8, 18.6);
/// Where the shield faces.
const FACE: V3 = v(0.5, -0.86, 0.08);
const SQUIRE: V3 = at(-5.6, -8.0, 2.9);

fn joints() -> Joints {
    Pose {
        scale: 1.12,
        pelvis: at(0.0, 1.8, 17.2),
        pelvis_rot: v(0.0, 0.0, -4.0),
        chest_rot: v(-2.0, 0.0, -6.0),
        head_rot: v(2.0, 0.0, -10.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HILT, STRAP),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.6, -0.5)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn armor(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, c) = harness::cuirass(cfg, j);
    o.extend(harness::tassets(cfg, j).0);
    for s in [-1.0, 1.0] {
        o.extend(harness::arm(cfg, j, s, true));
        o.extend(harness::leg(cfg, j, s));
    }
    // case with nine javelins, fanned out
    let (a, b) = (c.p(0.0, 3.5, -4.2), c.p(0.0, 3.9, 2.6));
    o.push(add(c.cone([0.0, 1.5, -0.5], [0.0, 3.4, -0.8], 1.6, 1.4), 0.2));
    let m = basis(b - a, c.dir(0.0, -1.0, 0.0));
    let up = m.0[2];
    o.push(add(Ellipsoid(a.lerp(b, 0.5), v(2.9, 1.6, 4.3), m), 0.1));
    for i in 0..9 {
        let x = f64::from(i) - 4.0;
        let q = b + m.0[0] * (0.52 * x) - up * 1.5 + m.0[1] * (0.45 * if i % 2 == 0 { 1.0 } else { -1.0 });
        let d = (up + m.0[0] * (0.085 * x) + c.dir(0.0, 1.0, 0.0) * 0.2).unit();
        let e = q + d * (9.0 - 0.09 * x * x);
        o.push(add(Cone(q, e, cfg.r_haft(0.36), cfg.r_haft(0.36)), 0.06));
        o.push(add(Cone(e - d * 0.2, e + d * 1.8, 0.62, cfg.pick(0.24, 0.45)), 0.06));
    }
    // strap of the case, chain of command round the neck
    o.push(add(c.tube(&[[-2.2, 2.2, 3.3], [-2.9, 0.0, 3.7], [-1.6, -2.9, 1.9], [1.0, -3.15, -0.7], [3.1, -1.3, -2.2], [2.2, 2.4, -2.6]], &[cfg.pick(0.45, 0.55)]), 0.08));
    o.push(add(c.ell([0.9, -3.2, 0.9], [0.95, 0.45, 0.95]), 0.06));
    o
}

/// Helmet: a bowl with a brow band, cheek plates, two horns forward and a brush of horsehair from front to back.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let (mut o, det, ears) = hobgoblin::head_ops(cfg, j);
    o.extend(det);
    o.extend(ears);
    o.push(add(l.ell([0.0, 0.35, 1.35], [2.3, 2.5, 1.75]), 0.05));
    let band: Vec<[f64; 3]> = (0..=20).map(|i| { let (s, c) = (TAU * f64::from(i) / 20.0).sin_cos(); [2.3 * s, 0.3 - 2.6 * c, 1.05 + 0.18 * c] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.42, 0.52)]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.8, -1.0, 1.7], [s * 2.9, -2.1, 2.6], [s * 2.7, -2.9, 4.3]], &[0.8, 0.62, cfg.pick(0.28, 0.48)]), 0.1));
        o.push(add(l.ell_r([s * 1.85, -0.75, -0.7], [cfg.pick(0.38, 0.5), 0.75, 1.75], rot(-8.0, 0.0, s * 16.0)), 0.06));
    }
    // brush
    let n = cfg.choose(13, 9);
    for i in 0..n {
        let a = (-52.0 + 146.0 * f64::from(i) / f64::from(n - 1)).to_radians();
        let (s, c) = a.sin_cos();
        let q = [0.0, 0.35 + 2.4 * s, 1.35 + 1.65 * c];
        let k = 2.5 + 0.8 * a.max(0.0);
        o.push(add(l.tube(&[q, [0.0, q[1] + 0.6 * k * s, q[2] + 0.6 * k * c], [0.0, q[1] + k * s + 0.5, q[2] + k * c]], &[0.62, 0.62, cfg.pick(0.42, 0.52)]), 0.15));
    }
    o
}

fn sword(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let mut o = harness::sword(cfg, h, EDGE, v(1.0, 0.3, 0.0), 1.35, [12.0, 1.0], 2.1);
    let d = EDGE.unit();
    o.extend(grip(cfg, h, d, (j.elbow[-1.0] - h).perp(d).unit(), cfg.r_haft(0.44), 1.12, 1.0));
    o
}

/// Round shield with the sign of the legion and three arrows.
fn shield(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let n = FACE.unit();
    let m = basis(n, UP);
    let t = cfg.pick(0.45, 0.55);
    let c = h + n * 1.7;
    let q = |x: f64, y: f64, z: f64| c + m.0[0] * x + m.0[1] * y + n * z;
    let mut o = vec![
        add(Sphere(h, 1.05 * j.s), 0.15),
        add(Cone(h, c, 0.8, 0.9), 0.15),
        add(sculpt::disc(q(0.0, 0.0, -t), q(0.0, 0.0, t), 4.7, 4.7, 0.2), 0.08),
        add(Ring(c, n, 4.6, cfg.pick(0.55, 0.62)), 0.06),
        add(Ellipsoid(q(0.0, 0.0, 0.4), v(1.5, 1.5, 1.15), m), 0.1),
        add(Ring(q(0.0, 0.0, t), n, 2.0, cfg.pick(0.3, 0.44)), 0.05),
    ];
    for i in 0..8 {
        let (s, k) = (TAU * f64::from(i) / 8.0).sin_cos();
        o.push(add(Cone(q(2.0 * s, 2.0 * k, t), q(3.7 * s, 3.7 * k, t), 0.45, cfg.pick(0.28, 0.44)), 0.05));
    }
    // the arrows came from the front left
    for (x, y, d) in [(-1.9, 2.4, v(0.1, -0.8, 0.9)), (1.0, 3.0, v(0.3, -0.7, 1.0)), (0.4, -2.8, v(0.1, -1.0, 0.7))] {
        o.extend(harness::shaft(cfg, q(x, y, -0.1), d, 4.2, true));
    }
    o
}

/// The goblin with its cloth on the toe of the boot, and the tin of polish.
fn squire(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let toe = j.ankle[-1.0] + j.toe[-1.0] * 2.6 - UP * 0.35;
    let to = (toe - SQUIRE).with_z(0.0).unit();
    let yaw = to[0].atan2(-to[1]).to_degrees();
    let side = to.cross(UP);
    let hand = |s: f64| toe - to * 0.5 + side * (0.7 * s) + UP * 0.9;
    let foot = |s: f64| (SQUIRE - to * 1.1 - side * (0.85 * s)).with_z(H + 0.95);
    // side is the goblin's right
    let p = Pose {
        scale: 0.5,
        pelvis: SQUIRE,
        pelvis_rot: v(16.0, 0.0, yaw),
        chest_rot: v(14.0, 0.0, 0.0),
        head_rot: v(-4.0, 0.0, 0.0),
        head_scale: 1.55,
        ankle: Sides(foot(-1.0), foot(1.0)),
        hand: Sides(hand(1.0), hand(-1.0)),
        knee_pole: Sides(to + side * 0.4, to - side * 0.4),
        elbow_pole: Sides(side - UP * 0.3, -side - UP * 0.3),
        toe: Sides(to, to),
        ..Pose::default()
    };
    let (g, mut o) = person(cfg, &p, Mouth::Purse, (0.0, 0.1), true);
    let l = Local(g.head, g.rh, g.hs);
    for s in [-1.0, 1.0] {
        // goblin ears
        o.push(add(l.tube(&[[s * 1.6, 0.2, 0.0], [s * 3.2, 0.7, 0.5], [s * 4.7, 1.2, 0.7]], &[0.62, 0.55, cfg.pick(0.3, 0.46)]), 0.12));
        o.push(add(l.tube(&[[s * 1.6, -0.1, -0.4], [s * 2.9, 0.4, -0.2]], &[0.5, 0.42]), 0.12));
    }
    o.push(add(l.cone([0.0, -1.9, 0.0], [0.0, -3.6, -0.7], 0.55, 0.45), 0.12)); // nose
    o.push(add(Ellipsoid(toe + UP * 0.7, v(1.35, 1.0, 0.55), basis(UP, to)), 0.12)); // cloth
    let tin = at(-1.4, -9.2, 0.2);
    o.push(add(Disc(tin, tin + UP * 1.35, 1.35, 0.12), 0.08));
    o.push(sub(Disc(tin + UP * 0.95, tin + UP * 1.8, 0.95, 0.08), 0.04));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = vec![floor(DIAM, soil(cfg, 6011))];
    ops.extend(armor(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(sword(cfg, j));
    ops.extend(shield(cfg, j));
    ops.extend(squire(cfg, j));
    // a trodden banner of the last country
    let p = [at(2.0, 9.6, 0.6), at(5.6, 7.4, 0.7), at(8.8, 4.0, 0.6)];
    ops.push(add(curve(&p, &[cfg.r_haft(0.5)]), 0.08));
    ops.push(add(Ellipsoid(at(7.4, 1.8, 0.5), v(2.6, 2.0, 0.55), M3::ID), 0.2));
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
        for (a, b) in [(j.hand[-1.0], HILT), (j.hand[1.0], STRAP), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // the shield does not touch the face
        assert!((j.head - STRAP).dot(FACE.unit()) < 1.0);
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }

}
