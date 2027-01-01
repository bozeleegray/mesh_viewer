//! Pukwudgie (#2583), Small, 25 mm base: the knee-high, gray-skinned being of Wampanoag, Ojibwe and other Algonquian stories, with a very
//! large nose, ears and fingers. It can turn into a porcupine; it lures people, starts fires, shoots poisoned arrows and harms by staring.
//! It stares at whoever looks at it and tests the tip of an arrow. Half a porcupine still, its quills have not gone down yet.
use crate::geom::{basis, linspace, rot, v, V3, UP};
use crate::kits::common::mushroom;
use crate::kits::folk::{at, curve, grip, ground, hoop, Local};
use crate::kits::gith::bare_foot;
use crate::kits::legends::{blades, eye, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the bow over the base top.
const HEIGHT: f64 = 21.2;
/// Ends of the bow; its lower one stands on the ground.
const BOW: [V3; 2] = [at(7.0, -4.6, 0.9), at(6.4, -2.6, 20.6)];

fn pose() -> Pose {
    Pose {
        scale: 0.64,
        pelvis: at(-0.6, 0.6, 7.6),
        pelvis_rot: v(6.0, 0.0, 4.0),
        chest_rot: v(16.0, 0.0, -2.0),
        head_rot: v(-16.0, 0.0, -2.0),
        head_scale: 1.95,
        torso_mul: 0.9,
        leg_mul: 0.78,
        arm_mul: 1.2,
        ankle: Sides(at(-3.4, 0.6, 1.1), at(2.2, -0.6, 1.1)),
        hand: Sides(at(-5.4, -5.0, 11.0), at(5.3, -3.6, 9.6)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.7, -1.0, 0.0), v(0.7, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.9, 0.5, -0.6), v(0.9, 0.5, -0.6)),
        ..Pose::default()
    }
}

fn head(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let l = Local(j.head, j.rh, j.hs);
    o.extend([
        add(l.ell([0.0, 0.15, 0.3], [1.95, 1.95, 1.8]), 0.3),
        add(l.ell([0.0, -0.6, -0.9], [1.5, 1.35, 1.0]), 0.6),
        // the nose hangs over the mouth
        add(curve(&[l.p(0.0, -1.7, 0.45), l.p(0.0, -2.9, 0.1), l.p(0.0, -3.5, -0.65)], &[0.5, 0.75, 0.95]), 0.3),
        sub(l.tube(&[[-1.15, -1.45, -0.95], [-0.5, -1.95, -1.3], [0.5, -1.95, -1.3], [1.2, -1.45, -0.8]], &[cfg.pick(0.14, 0.2)]), 0.04),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.42, -3.05, -0.75], [0.3, 0.42, 0.34]), 0.15));
        o.push(sub(l.ell([s * 0.8, -1.95, 0.4], [0.62, 0.35, 0.58]), 0.15));
        // the stare: round eyes, small pupils
        o.extend(eye(cfg, &l, [s * 0.8, -1.5, 0.4], 0.52, [-0.08 * s, -1.0, 0.0], [0.24, 0.24]));
        o.push(add(l.tube(&[[s * 0.3, -2.0, 0.85], [s * 0.85, -1.9, 1.15], [s * 1.5, -1.4, 0.95]], &[cfg.pick(0.3, 0.45)]), 0.12));
        // ears like sails
        let m = rot(0.0, s * 22.0, s * 20.0);
        o.push(add(l.ell_r([s * 2.85, 0.35, 0.65], [1.25, cfg.pick(0.34, 0.42), 1.55], m), 0.25));
        o.push(add(l.cone([s * 3.0, 0.4, 1.4], [s * 4.1, 0.6, 2.5], 0.55, cfg.pick(0.26, 0.4)), 0.3));
        o.push(sub(l.ell_r([s * 2.95, -0.1, 0.7], [0.8, 0.25, 1.1], m), 0.12));
        o.push(add(l.cone([s * 0.75, -1.72, -1.2], [s * 0.78, -1.8, -0.72], cfg.pick(0.18, 0.28), cfg.pick(0.12, 0.24)), 0.03)); // tusk
    }
}

/// Quills from the crown down the back, longest between the shoulders. They lean back.
fn quills(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let (h, c, p) = (Local(j.head, j.rh, j.hs), Local(j.chest, j.rc, j.s), Local(j.pelvis, j.rp, j.s));
    let mut rng = Rng::new(2621);
    let r = [cfg.pick(0.34, 0.52), cfg.pick(0.24, 0.5)];
    o.push(add(c.ell([0.0, 1.0, 0.6], [3.0, 1.7, 3.4]), 0.4));
    let mut quill = |a: V3, d: V3, len: f64| {
        let d = (d.unit() + rng.normal3(0.0, 0.07)).unit();
        o.push(add(Cone(a - d * 0.6, a + d * (len * rng.uniform(0.85, 1.1)), r[0], r[1]), 0.06));
    };
    for (row, z) in linspace(0.0, 1.0, cfg.choose(4, 3)).enumerate() {
        let n = cfg.choose(6, 4) + row % 2;
        for u in linspace(-1.0, 1.0, n) {
            let a = (62.0 * u).to_radians();
            // over the skull
            let t = (20.0 + 62.0 * z).to_radians();
            let d = v(a.sin() * t.sin(), a.cos() * t.sin(), t.cos());
            quill(h.p(1.85 * d[0], 0.15 + 1.85 * d[1], 0.3 + 1.7 * d[2]), h.r * (d + v(0.0, 0.7, -0.1)), 2.5);
            // down the back
            let q = c.p(2.9 * a.sin(), 1.0 + 1.6 * a.cos(), 2.6 - 4.6 * z);
            quill(q, c.r * v(0.8 * a.sin(), a.cos(), 0.35 - 0.6 * z), 3.3 - 0.9 * z);
        }
    }
    for u in [-0.6, 0.0, 0.6] {
        quill(p.p(2.0 * u, 1.9, 0.2), p.r * v(0.5 * u, 1.0, -0.35), 2.2);
    }
}

fn gear(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    // bow in the left hand
    let (h, r) = (j.hand[1.0], cfg.r_haft(0.42));
    let d = (BOW[1] - BOW[0]).unit();
    o.extend(grip(cfg, h, d, (h - j.elbow[1.0]).perp(d).unit() * -1.0, r, 0.72, 1.0));
    let belly = (h - BOW[0]).perp(d);
    o.push(add(curve(&[BOW[0], BOW[0].lerp(h, 0.5) + belly * 0.35, h, h.lerp(BOW[1], 0.5) + belly * 0.35, BOW[1]], &[r, 1.1 * r, 1.25 * r, 1.1 * r, r]), 0.06));
    let s = cfg.pick(0.28, 0.5);
    let back = v(0.0, 1.0, 0.0) * 0.1;
    o.push(add(Cone(BOW[0] + back, BOW[1] + back, s, s), 0.03));
    o.push(add(Ellipsoid(BOW[0] - UP * 0.5, v(0.8, 0.8, 0.9), basis(UP, d)), 0.2));
    // arrow in the right one, its tip before the other fingers; a drop of poison hangs from it
    let a = j.hand[-1.0];
    let t = v(0.42, -0.25, 0.87).unit();
    o.extend(grip(cfg, a, t, (a - j.elbow[-1.0]).perp(t).unit() * -1.0, 0.3, 0.72, 1.0));
    let k = cfg.r_haft(0.3);
    let (e, tip) = (a - t * 5.6, a + t * 5.0);
    o.push(add(Cone(e, tip, k, k), 0.04));
    let flat = v(0.0, -1.0, 0.0).perp(t).unit();
    o.push(add(Ellipsoid(tip + t * 0.5, v(0.75, cfg.pick(0.32, 0.5), 1.35), basis(t, flat)), 0.05));
    o.push(add(Ellipsoid(tip + t * 0.4 - UP * 0.75, v(0.4, 0.4, 0.62), basis(UP, flat)), 0.2));
    for q in [-1.0, 1.0] {
        let side = t.cross(flat) * q;
        o.push(add(Ellipsoid(e + t * 1.0 + side * 0.5, v(0.62, cfg.pick(0.3, 0.5), 1.1), basis(t, flat)), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.elbow[s], j.hand[s], 0.5, 0.52), 0.2));
        o.extend(bare_foot(cfg, j.ankle[s], j.toe[s], -UP, 0.82));
    }
    // kilt of moss and bark with a cord
    let p = Local(j.pelvis, j.rp, j.s);
    o.push(add(hoop(p.p(0.0, 0.1, 1.0), p.dir(0.0, 0.0, 1.0), 2.55 * j.s, cfg.pick(0.34, 0.5)), 0.1));
    for a in linspace(0.0, 330.0, cfg.choose(12, 9)) {
        let (s, c) = f64::to_radians(a).sin_cos();
        o.push(add(p.cone([2.6 * s, 0.1 - 2.0 * c, 0.7], [3.3 * s, 0.1 - 2.7 * c, -2.4 - 0.5 * (3.0 * a).sin()], 1.05, 0.75), 0.15));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = pose().solve();
    let mut o = vec![ground(crate::bases::base_dims(DIAM).2, 0.9, soil(cfg, 2620))];
    o.extend(pose::torso(&j, 1.4, 1.0));
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(&j, s, 0.92, true));
        o.extend(pose::leg(&j, s, 0.95));
    }
    head(&mut o, cfg, &j);
    quills(&mut o, cfg, &j);
    gear(&mut o, cfg, &j);
    // pot of poison, toadstools, grass
    let pot = at(-6.0, -6.4, 0.3);
    o.push(add(Ellipsoid(pot + UP * 0.9, v(1.7, 1.7, 1.3), rot(0.0, 0.0, 0.0)), 0.1));
    o.push(add(hoop(pot + UP * 2.0, UP, 1.15, cfg.pick(0.35, 0.5)), 0.15));
    o.push(sub(Sphere(pot + UP * 2.5, 0.95), 0.08));
    o.extend(mushroom(cfg, at(-8.2, 2.6, 0.3), UP + v(-0.1, 0.0, 0.0), 2.4));
    o.extend(mushroom(cfg, at(-6.6, 5.6, 0.3), UP + v(0.1, 0.1, 0.0), 1.7));
    o.extend(blades(cfg, at(6.6, 6.0, 0.3), 3.4, cfg.choose(8, 5), 2622));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", HEIGHT)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith::{assert_seen, assert_top, assert_whole};

    #[test]
    fn parts_hang_together() {
        assert_whole(DIAM, parts);
        assert_top(parts, crate::kits::folk::H, HEIGHT);
    }

    #[test]
    fn limbs_reach() {
        let (p, j) = (pose(), pose().solve());
        for s in [-1.0, 1.0] {
            assert!((j.ankle[s] - p.ankle[s]).len() < 0.05 && (j.hand[s] - p.hand[s]).len() < 0.05, "side {s}");
        }
    }

    #[test]
    fn stare_is_in_view() {
        let j = pose().solve();
        let l = Local(j.head, j.rh, j.hs);
        assert_seen(parts, v(0.0, -0.94, 0.34), &[("right eye", l.p(-0.8, -2.25, 0.4)), ("left eye", l.p(0.8, -2.25, 0.4)), ("nose", l.p(0.0, -4.7, -0.4))]);
    }
}
