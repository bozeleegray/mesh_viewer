//! Hidebehind (#2582), Large, 50 mm base: the night creature that the loggers of American folklore blamed when one of them did not come
//! back to camp. It hides behind something, or behind whoever looks for it, so nobody has seen it. The smell of alcohol keeps it off.
//! The logger with the lantern looks in the wrong direction; the bottle in his coat pocket is why it holds its nose.
use crate::geom::{rot, v, V3, UP};
use crate::kits::claws;
use crate::kits::folk::{curve, grip, Local, Mouth};
use crate::kits::legends::{blades, eye, floor, fur, hat, on, person, soil, toes, trunk, TOP, WIDE};
use crate::kits::lumberwoods::stump;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, union, Built, Cfg, Result};

/// Feet of the logger, and the hand with the lantern.
const FEET: [V3; 2] = [on(-3.6, -9.0, 1.4), on(1.8, -10.6, 1.4)];
const LAMP: V3 = on(-9.2, -13.4, 18.6);
/// Its head, over his.
const HEAD: V3 = on(1.0, 0.4, 41.0);

fn logger() -> Pose {
    Pose {
        pelvis: on(-1.0, -9.4, 14.9),
        chest_rot: v(4.0, 0.0, -10.0),
        head_rot: v(6.0, 0.0, -22.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(LAMP, on(5.4, -13.6, 17.4)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
}

/// Lantern under the fist, the bottle in the pocket, suspenders and a hat.
fn outfit(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let r = cfg.r_haft(0.45);
    let h = j.hand[-1.0];
    let axis = v(1.0, 0.1, 0.0).unit();
    let mut o = grip(cfg, h, axis, (h - j.elbow[-1.0]).perp(axis).unit() * -1.0, 0.5, 0.95, 1.0);
    let c = h - UP * 4.2;
    o.push(add(Cone(h - axis * 1.2, h + axis * 1.2, r, r), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[h + axis * (1.2 * s), h + axis * (1.75 * s) - UP * 1.4, h + axis * (1.5 * s) - UP * 2.6], &[r]), 0.05));
    }
    o.push(add(sculpt::disc(c + UP * 1.0, c + UP * 1.9, 1.75, 1.2, 0.12), 0.05));
    o.push(add(sculpt::disc(c - UP * 1.6, c + UP * 1.2, 1.15, 1.15, 0.1), 0.05));
    o.push(add(sculpt::disc(c - UP * 2.4, c - UP * 1.5, 1.7, 1.7, 0.12), 0.05));
    for a in [0.4_f64, 1.97, 3.54, 5.11] {
        let d = v(a.cos(), a.sin(), 0.0) * 1.4;
        o.push(add(Cone(c + d - UP * 1.8, c + d + UP * 1.2, r, r), 0.05));
    }
    let l = Local(j.pelvis, j.rp, 1.0);
    // coat pocket on the left hip, the neck of the bottle looks out
    o.push(add(l.cuboid_r([3.1, -0.6, -0.4], [0.7, 1.3, 1.5], 0.3, rot(0.0, 0.0, -10.0)), 0.15));
    o.push(add(l.disc([3.4, -0.6, -0.4], [3.6, -0.6, 2.2], 0.75, 0.75, 0.15), 0.05));
    o.push(add(l.cone([3.6, -0.6, 2.0], [3.75, -0.6, 3.6], cfg.pick(0.5, 0.55), cfg.pick(0.42, 0.52)), 0.15));
    o.push(add(l.sphere([3.77, -0.6, 3.8], cfg.pick(0.5, 0.58)), 0.03));
    // suspenders
    let k = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(k.tube(&[[1.6 * s, -2.45, -2.6], [1.7 * s, -2.75, 0.4], [1.9 * s, -1.6, 2.9], [1.9 * s, 0.4, 3.4]], &[cfg.pick(0.36, 0.5)]), 0.08));
    }
    o.extend(hat(cfg, &Local(j.head + j.rh * v(0.0, 0.2, 1.9), j.rh * rot(-6.0, 0.0, 0.0), 1.0), 3.5));
    o
}

/// The part of it that carries fur: long and thin, bent over him.
fn frame() -> (Vec<Op>, Vec<(V3, V3)>) {
    let back = [on(1.6, 6.6, 18.0), on(2.0, 8.2, 25.0), on(1.8, 7.0, 32.5), on(1.2, 3.2, 38.4)];
    let mut o = vec![add(curve(&back, &[2.9, 3.4, 3.5, 2.1]), 0.0)];
    let mut limbs = vec![(back[3], back[2]), (back[2], back[1]), (back[1], back[0])];
    for s in [-1.0, 1.0] {
        let (hip, knee, heel) = (on(1.6 + 1.9 * s, 6.8, 18.0), on(1.6 + 3.2 * s, 3.4, 9.8), on(1.6 + 3.4 * s, 8.4, 2.0));
        o.push(add(union![0.7; Cone(hip, knee, 2.3, 1.6), Cone(knee, heel, 1.6, 1.15)], 0.8));
        limbs.extend([(hip, knee), (knee, heel)]);
        let [sh, e, w] = arm(s);
        o.push(add(union![0.7; Cone(sh, e, 1.8, 1.3), Cone(e, w, 1.3, 0.9)], 0.8));
        limbs.extend([(sh, e), (e, w)]);
    }
    (o, limbs)
}

/// Shoulder, elbow and wrist. The right hand hangs over the logger's hat, the left one is at its nose.
fn arm(s: f64) -> [V3; 3] {
    if s < 0.0 {
        [on(-1.4, 5.2, 34.4), on(-10.4, 2.6, 36.4), on(-9.4, -5.6, 36.4)]
    } else {
        [on(4.6, 5.0, 34.6), on(10.6, -0.6, 34.2), on(4.4, -5.6, 38.0)]
    }
}

fn face(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(16.0, 0.0, -6.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.2], [2.7, 2.9, 2.6]), 1.0),
        add(l.cone([0.0, -1.4, -0.3], [0.0, -5.0, -0.9], 1.6, 0.95), 0.5),
        add(l.ell([0.0, -5.7, -0.6], [0.75, 0.5, 0.55]), 0.06),
        add(l.cone([0.0, -1.0, -1.7], [0.0, -4.0, -2.3], 1.2, 0.7), 0.3),
        sub(l.tube(&[[-1.45, -2.6, -1.35], [-0.8, -4.7, -1.65], [0.8, -4.7, -1.65], [1.45, -2.6, -1.35]], &[cfg.pick(0.16, 0.22)]), 0.06),
    ];
    for s in [-1.0, 1.0] {
        // one eye pressed shut, the other one watches him
        if s > 0.0 {
            o.push(add(l.ell([s * 1.35, -2.0, 1.1], [0.95, 0.7, 0.6]), 0.2));
            o.push(sub(l.tube(&[[s * 0.6, -2.75, 1.25], [s * 1.4, -2.75, 0.95], [s * 2.15, -2.1, 1.15]], &[cfg.pick(0.14, 0.2)]), 0.04));
        } else {
            o.extend(eye(cfg, &l, [s * 1.35, -2.1, 1.1], 0.85, [0.1, -1.0, -0.6], [0.3, 0.3]));
        }
        o.push(add(l.tube(&[[s * 0.5, -2.9, 1.7], [s * 1.5, -2.8, 2.1], [s * 2.5, -1.7, 1.6]], &[0.45]), 0.2));
        o.push(add(l.ell_r([s * 2.3, 0.5, 2.0], [0.95, 0.5, 1.15], rot(0.0, s * 28.0, 0.0)), 0.25));
        for (x, y) in cfg.choose(vec![(0.55, -4.4), (0.95, -3.5)], vec![(0.7, -4.2)]) {
            o.push(add(l.cone([s * x, y, -1.2], [s * x, y - 0.1, -2.1], cfg.pick(0.27, 0.42), cfg.tip(0.12)), 0.04));
        }
    }
    // thumb and finger press the nose
    let [_, e, w] = arm(1.0);
    let tip = l.p(0.0, -5.6, -0.4);
    let palm = w.lerp(tip, 0.35);
    o.push(add(Cone(w, palm, 0.95, 0.95), 0.25));
    let d = (tip - palm).unit();
    let side = d.cross((w - e).cross(d)).unit();
    let up = side.cross(d).unit();
    for (k, a) in [(1.0, 0.9), (-1.0, 0.7)] {
        o.push(add(curve(&[palm, palm.lerp(tip, 0.55) + up * (1.3 * k), tip + up * (0.85 * k)], &[0.6, 0.5, cfg.pick(0.42, 0.5)]), 0.15));
        // the other fingers are spread, as one does
        o.push(add(curve(&[palm, palm + side * (1.0 * k) - d * 0.3 + up * 1.4, palm + side * (1.8 * k) + up * (3.2 * a)], &[0.55, 0.5, cfg.pick(0.34, 0.5)]), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(WIDE, soil(cfg, 2630))];
    let (j, man) = person(cfg, &logger(), Mouth::Purse, (-0.18, 0.05), true);
    ops.extend(man);
    ops.extend(outfit(cfg, &j));
    let (bare, limbs) = frame();
    let coat = fur(cfg, &bare, &limbs, 1.6, (0.5, 2.6), 2631, |p| p[2] > TOP + 3.4 && (p - HEAD).len() > 3.0 && [-1.0, 1.0].iter().all(|&s| (p - arm(s)[2]).len() > 1.8));
    ops.extend(bare);
    ops.extend(coat);
    ops.extend(face(cfg));
    let [_, e, w] = arm(-1.0);
    claws::hand(cfg, &mut ops, w, v(0.75, -0.75, -0.35), v(0.2, 0.1, -1.0), 1.45, 24.0, 26.0, 2.2, 25.0);
    ops.push(add(Sphere(w.lerp(e, 0.1), 1.0), 0.2));
    for s in [-1.0, 1.0] {
        let a = on(1.6 + 3.4 * s, 8.0, 1.5);
        ops.push(add(Cone(a + UP * 0.4, a - UP * 0.4 + v(0.4 * s, -1.6, 0.0), 1.2, 0.95), 0.3));
        toes(cfg, &mut ops, a - UP * 0.5 + v(0.3 * s, -1.2, 0.0), v(0.25 * s, -1.0, 0.0), &[-36.0, 0.0, 36.0], 2.4, 0.65, 1.6);
    }
    // the tree it stood behind before, much too thin
    ops.push(trunk(cfg, on(15.6, 10.4, 0.0), on(15.0, 11.0, 27.0), [2.5, 1.9], 2632));
    let r = cfg.r_haft(0.6);
    ops.push(add(curve(&[on(15.2, 10.6, 18.0), on(18.0, 9.0, 20.4), on(19.4, 8.4, 23.4)], &[0.95, 0.75, r]), 0.25));
    ops.push(add(Ring(on(15.3, 10.6, 13.0), UP, 1.9, cfg.pick(0.5, 0.6)), 0.3));
    ops.push(stump(cfg, on(-14.6, 6.4, 0.2), 3.6, 4.6, 2633));
    for (i, (x, y)) in [(12.4, -14.6), (-18.0, -7.6), (-6.4, 18.6), (19.0, -2.4)].into_iter().enumerate() {
        ops.extend(blades(cfg, on(x, y, 0.3), 4.4, cfg.choose(9, 6), 2634 + i as u64));
    }
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", HEAD[2] + 2.8 - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The logger stands on the ground and holds the lantern: no limb is stretched past its length.
    #[test]
    fn limbs_reach() {
        let (p, j) = (logger(), logger().solve());
        for s in [-1.0, 1.0] {
            assert!((j.ankle[s] - p.ankle[s]).len() < 0.05, "ankle {s}: {:?}", j.ankle[s]);
            assert!((j.hand[s] - p.hand[s]).len() < 0.05, "hand {s}: {:?}", j.hand[s]);
        }
        // its claws hang above the hat
        assert!(arm(-1.0)[2][2] > j.crown[2] + 3.0, "{:?}", j.crown);
    }
}
