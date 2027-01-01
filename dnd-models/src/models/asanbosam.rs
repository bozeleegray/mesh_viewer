//! Asanbosam or Sasabonsam (#174), Medium, 25 mm base: the forest monster of the Akan in Ghana and Côte d'Ivoire. It is covered with long
//! hair, has bloodshot eyes, teeth of iron, long legs and feet that point both ways, sits on the high branches and lets its legs dangle so that a hunter who
//! walks below is caught in them. Today they have caught his gun and his hat; the hunter is still running.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::claws;
use crate::kits::common::leaf;
use crate::kits::folk::{at, curve, face, lock, Local, Mouth, H};
use crate::kits::legends::{blades, floor, fur, hat, hide, soil, trunk};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.94;
/// Height of the top of the branch.
const SEAT: f64 = 21.0;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.0, SEAT + 1.6),
        pelvis_rot: v(-6.0, 0.0, 0.0),
        chest_rot: v(26.0, 0.0, 0.0),
        head_rot: v(8.0, -8.0, 8.0),
        head_scale: 1.24,
        leg_mul: 1.3,
        arm_mul: 1.05,
        ankle: Sides(at(-3.3, -5.0, 7.0), at(3.6, -5.6, 6.2)),
        knee_pole: Sides(v(-0.5, -1.0, 0.7), v(0.5, -1.0, 0.7)),
        hand: Sides(at(-6.6, -1.4, SEAT + 0.7), at(6.8, -1.2, SEAT + 0.9)),
        elbow_pole: Sides(v(-1.0, 0.5, 0.2), v(1.0, 0.5, 0.2)),
        ..Pose::default()
    }
    .solve()
}

/// Forest tree with the branch it sits on, creepers and leaves.
fn tree(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 1901)), trunk(cfg, at(0.0, 6.6, -0.2), at(0.4, 6.8, 35.0), [3.2, 2.1], 1902)];
    let z = SEAT - 1.5;
    o.push(add(hide(curve(&[at(-10.8, -1.2, z + 1.4), at(-5.6, -0.4, z), at(0.2, 0.6, z - 0.3), at(5.6, -0.2, z), at(11.0, -1.4, z + 0.9)], &[0.8, 1.35, 1.75, 1.4, 0.8]), 1.1, 0.14, 1903), 0.4));
    o.push(add(hide(curve(&[at(0.2, 6.0, z - 5.0), at(0.2, 3.0, z - 2.0), at(0.2, 0.6, z - 0.4)], &[1.6, 1.6, 1.7]), 1.1, 0.14, 1904), 0.8));
    for (s, y) in [(-1.0, 4.6), (1.0, 5.2)] {
        let e = at(7.6 * s, y, 35.4 + s);
        let line = [at(0.3, 6.7, 28.0), at(3.6 * s, 6.0, 32.4), e];
        o.push(add(curve(&line, &[1.2, 0.8, 0.5]), 0.4));
        for (t, d) in [(0.3, v(0.2 * s, -0.9, 0.5)), (0.55, v(0.6 * s, 0.7, 0.4)), (0.8, v(0.6 * s, -0.8, 0.1)), (1.0, v(s, 0.0, 0.3)), (1.0, v(0.2 * s, -0.2, 1.0))] {
            let d = d.unit();
            o.extend(leaf(cfg, line[1].lerp(e, t) + d * 1.4, v(0.0, -0.4, 1.0).perp(d).unit(), d, 2.0));
        }
    }
    // creeper round the trunk
    let turn = |a: f64, z: f64| { let t = z / 35.0; let r = 3.3 - 1.1 * t; let (s, c) = (a as f64).to_radians().sin_cos(); at(0.4 * t + r * s, 6.6 - r * c, z) };
    let vine: Vec<V3> = linspace(0.0, 1.0, 13).map(|t| turn(-100.0 + 560.0 * t, 1.4 + 31.0 * t)).collect();
    o.push(add(curve(&vine, &[0.6, 0.5, 0.45]), 0.15));
    for (i, x) in [-9.4, 9.0].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, -2.6 + 5.0 * i as f64, 0.3), 4.2, cfg.choose(8, 5), 1905 + i as u64));
        // liana from the end of the branch to the ground
        let a = at(1.02 * x, -0.9, z + 0.7);
        o.push(add(curve(&[a, a + v(0.3, 0.4, -7.0), at(1.05 * x, 0.6, 7.0), at(0.98 * x, 0.2, 0.2)], &[cfg.r_haft(0.45)]), 0.25));
    }
    o
}

/// Foot like a hook at either end: toes in front, the same toes where the heel should be. d: forward.
fn hook(cfg: &Cfg, o: &mut Vec<Op>, a: V3, d: V3) {
    let f = d.unit();
    let side = f.cross(UP);
    o.push(add(Ellipsoid(a - UP * 0.5, v(0.95, 0.95, 0.85), M3::ID), 0.3));
    for s in [1.0, -1.0] {
        for k in [-1.0, 0.0, 1.0] {
            let q = |y: f64, z: f64| a + f * (s * y) + side * (0.5 * k * (1.0 + 0.12 * y)) + UP * z;
            o.push(add(curve(&[q(0.2, -0.5), q(1.6, -1.5), q(2.9, -1.4), q(3.5, -0.3)], &[0.62, 0.56, 0.5, 0.42]), 0.2));
            o.extend(crate::kits::true_dragon::claw(cfg, q(3.5, -0.4), (UP + f * (0.35 * s)).unit(), -f * s, 1.5, 0.4));
        }
    }
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, -0.12), (0.2, 0.62), 0.7);
    // jaws with teeth of iron: straight, square, riveted into a strap
    o.push(add(l.ell([0.0, -1.5, -1.5], [1.35, 0.95, 0.8]), 0.25));
    o.push(sub(l.ell([0.0, -2.35, -1.45], [1.15, 0.6, 0.5]), 0.06));
    let n = cfg.choose(6, 4);
    for i in 0..n {
        let x = (i as f64 - 0.5 * (n - 1) as f64) * 1.9 / n as f64;
        let y = -2.2 + 0.32 * x * x;
        let w = 0.78 / n as f64;
        for (z, h) in [(-1.2, 0.26), (-1.72, 0.24)] {
            o.push(add(l.cuboid([x, y, z], [w, 0.26, h], 0.03), 0.02));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.3, -2.3, 0.6], [s * 0.9, -2.05, 0.75], [s * 1.6, -1.3, 0.8]], &[0.36]), 0.15)); // brow
        o.push(add(l.cone([s * 1.9, 0.1, 0.0], [s * 3.1, 0.7, 0.9], 0.5, cfg.pick(0.22, 0.36)), 0.15));
    }
    // long hair, parted, down to the elbows
    o.push(add(l.ell([0.0, 0.55, 0.7], [2.05, 2.05, 2.1]), 0.1));
    let count = cfg.choose(13, 9);
    for i in 0..count {
        let a = -2.55 + 5.1 * i as f64 / (count - 1) as f64;
        let (s, c) = a.sin_cos();
        let back = 0.5 * (1.0 + (a.abs() - 1.3).max(-1.0).min(1.0));
        // a runs round the back of the head from the right temple to the left one
        let p = |r: f64, z: f64| [r * s, 0.5 + r * c, z];
        let long = 5.6 + 1.6 * (3.7 * i as f64).sin() - 1.2 * back;
        o.extend(lock(cfg, &l, &[p(1.0, 2.5), p(2.15, 1.2), p(2.5, -1.4), p(2.7, -long)], [c, -s, 0.0], 0.62, 2, (0.42, cfg.pick(0.26, 0.4)), 0.08));
    }
    for x in [-0.7, 0.0, 0.7] {
        o.push(add(l.tube(&[[x, -1.7, -2.2], [1.1 * x, -1.9, -3.4], [0.8 * x, -1.4, -4.6 + 0.8 * x.abs()]], &[0.45, 0.42, cfg.pick(0.25, 0.38)]), 0.2));
    }
    o
}

/// The hunter's flintlock and his hat in the hooks, his powder horn and his footprints on the ground.
fn booty(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (a, b) = (j.ankle[-1.0] + v(-0.2, -1.9, -0.6), j.ankle[1.0] + v(0.2, -1.9, -0.4));
    let d = (b - a).unit();
    let r = cfg.r_haft(0.42);
    let (butt, muzzle) = (a - d * 3.6, b + d * 4.4);
    let mut o = vec![
        add(Cone(a - d * 0.6, muzzle, r * 1.1, r), 0.05),
        add(Cone(a - d * 1.4 - UP * 0.45, b + d * 1.0 - UP * 0.4, 0.55, cfg.tip(0.42)), 0.1),
        add(curve(&[a - d * 1.2 - UP * 0.4, butt + d * 1.2 - UP * 0.9, butt - UP * 1.4], &[0.62, 0.8, 1.05]), 0.15),
        add(Ring(a + d * 0.4 - UP * 1.1, d.cross(UP), cfg.pick(0.6, 0.85), cfg.tip(0.24)), 0.08),
        add(Cone(a + d * 0.2 + UP * 0.3, a - d * 0.5 + UP * 1.2, cfg.tip(0.36), cfg.tip(0.34)), 0.08),
    ];
    // the hat hangs from the hind toes of the left foot
    let h = j.ankle[1.0] + v(0.9, 2.4, -1.7);
    o.extend(hat(cfg, &Local(h, rot(-58.0, 20.0, 0.0), 1.0), 2.1));
    // powder horn with its strap
    let c = at(4.6, -7.4, 1.1);
    o.push(add(curve(&[c, c + v(-1.6, -0.9, 0.0), c + v(-3.2, -0.5, 0.2)], &[0.95, 0.7, 0.4]), 0.1));
    o.push(add(curve(&[c + v(0.4, 0.3, -0.4), c + v(1.6, 1.8, -0.5), c + v(-0.6, 2.8, -0.5), c + v(-2.6, 1.2, -0.5), c + v(-2.9, -0.3, -0.2)], &[cfg.pick(0.3, 0.45)]), 0.1));
    for (i, (x, y)) in [(-5.4, -2.8), (-2.6, -6.0), (-6.2, -7.6)].into_iter().enumerate() {
        let l = Local(at(x, y, 0.75), rot(0.0, 0.0, -34.0 - 8.0 * i as f64), 1.0);
        o.push(sub(l.ell([0.0, -0.5, 0.0], [0.72, 1.05, 0.4]), 0.12));
        o.push(sub(l.ell([0.0, 1.05, 0.0], [0.58, 0.6, 0.4]), 0.12));
    }
    o.push(add(Cuboid(at(-9.0, 4.0, 0.5), v(1.4, 1.0, 0.7), 0.3, rot(4.0, 8.0, 30.0)), 0.2));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut body = pose::torso(&j, 0.4, 1.05);
    let mut limbs = vec![(j.chest + j.rc * v(0.0, 0.0, 3.0), j.pelvis - UP * 0.8)];
    for s in [-1.0, 1.0] {
        body.extend(pose::arm(&j, s, 1.02, true));
        body.extend(pose::leg(&j, s, 0.92));
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s]), (j.knee[s], j.ankle[s])]);
    }
    let l = Local(j.head, j.rh, j.hs);
    let coat = fur(cfg, &body, &limbs, 0.95, (0.32, 1.7), 1910, |p| {
        (p - l.c).len() > 2.6 && [-1.0, 1.0].iter().all(|&s| (p - j.hand[s]).len() > 1.8 && (p - j.ankle[s]).len() > 1.2)
    });
    body.extend(coat);
    let mut ops = tree(cfg);
    ops.extend(body);
    for s in [-1.0, 1.0] {
        hook(cfg, &mut ops, j.ankle[s], v(0.12 * s, -1.0, 0.0));
        claws::hand(cfg, &mut ops, j.wrist[s], v(0.45 * s, -0.8, -0.35), v(0.0, -0.3, -1.0), 1.1, 15.0, 34.0, 1.0, 30.0);
    }
    ops.extend(head(cfg, &j));
    ops.extend(booty(cfg, &j));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The legs must be long enough for the gun to hang where the hunter's head was, and the hands must reach the branch.
    #[test]
    fn limbs_reach() {
        let j = joints();
        assert!((j.ankle[1.0] - at(3.6, -5.6, 6.2)).len() < 0.05, "{:?}", j.ankle);
        assert!((j.hand[-1.0] - at(-6.6, -1.4, SEAT + 0.7)).len() < 0.05, "{:?}", j.hand);
    }
}
