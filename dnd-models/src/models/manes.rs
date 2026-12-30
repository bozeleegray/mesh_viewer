//! Manes (#1066), Small, 25 mm base: manes attack whatever looks weaker than they are. This one has found a mouse. The mouse has a darning
//! needle and has not run away, and that was not part of the plan: one claw is still raised, the other hand is no longer sure.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::folk::{at, curve, mouse, Local, H};
use crate::kits::folklore::bare_foot;
use crate::kits::fungi::veil;
use crate::kits::legends::{floor, hide};
use crate::kits::manes::{hand, head, limb, sores};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-3.0, 0.6, 1.25), at(3.1, 1.9, 1.25)];
const LOW: V3 = at(-5.0, -5.4, 10.4);
const HIGH: V3 = at(6.6, -3.6, 18.4);
const MOUSE: V3 = at(-0.6, -8.3, 0.45);

fn joints() -> Joints {
    Pose {
        scale: 0.8,
        pelvis: at(0.0, 2.2, 8.8),
        chest_rot: v(30.0, 6.0, 0.0),
        head_rot: v(-12.0, 0.0, -4.0),
        head_scale: 1.38,
        torso_mul: 0.95,
        leg_mul: 0.8,
        arm_mul: 1.2,
        span_mul: 1.05,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(LOW, HIGH),
        knee_pole: Sides(v(-0.7, -1.0, 0.0), v(0.7, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(1.0, 0.6, -0.5)),
        ..Pose::default()
    }
    .solve()
}

/// Cracked waste of the Abyss with bones in it, and the mouse with its needle.
fn below(cfg: &Cfg) -> Vec<Op> {
    let (big, fine) = (Noise3::new(3.4, 1661), Noise3::new(0.7, 1662));
    let grit = cfg.pick(0.07, 0.03);
    let ground = move |x: f64, y: f64| {
        let q = v(x, y, 0.0);
        // cracks run where the slow noise changes its sign
        let crack = (1.0 - (big.at(q) / 0.14).abs()).max(0.0);
        (0.5 + grit * fine.at(q) - 0.4 * crack).clamp(0.05, 0.9)
    };
    let mut o = vec![floor(DIAM, ground)];
    let r = cfg.r_haft(0.46);
    for (a, b) in [(at(6.0, -7.4, 0.7), at(9.4, -3.8, 0.75)), (at(-9.8, 1.0, 0.7), at(-7.4, 5.6, 0.8))] {
        // long bones with two knobs at each end
        o.push(add(Cone(a, b, r, r), 0.1));
        let side = (b - a).cross(UP).unit();
        for e in [a, b] {
            for s in [-0.5, 0.5] {
                o.push(add(Sphere(e + side * s, 0.72), 0.15));
            }
        }
    }
    // half-buried ribs
    for i in 0..3 {
        let x = 2.6 + 1.9 * f64::from(i);
        o.push(add(curve(&[at(x, 8.6 - 0.5 * f64::from(i), 0.0), at(x + 0.4, 8.0 - 0.6 * f64::from(i), 2.6), at(x + 1.2, 6.4 - 0.7 * f64::from(i), 3.4)], &[0.6, r, cfg.pick(0.32, 0.5)]), 0.1));
    }
    let l = Local(MOUSE, rot(-6.0, 0.0, 174.0), 1.3);
    o.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.35], [0.7, 1.4, 0.2], [1.7, 1.2, 0.2]]));
    // needle, held up like a sword, its eye at the lower end
    let (a, b) = (l.p(0.12, -0.55, 0.45), l.p(-0.35, -1.35, 3.1));
    o.push(add(Cone(a, b, cfg.r_haft(0.3), cfg.pick(0.24, 0.45)), 0.05));
    o.push(add(crate::sdf::Ring(a - (b - a).unit() * 0.35, v(1.0, 0.0, 0.0), 0.42, cfg.pick(0.24, 0.36)), 0.05));
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let p = Local(j.pelvis, j.rp, 0.8);
    let c = Local(j.chest, j.rc, 0.8);
    let mut o = vec![
        add(hide(p.ell([0.0, 0.0, 0.3], [3.4, 2.7, 2.5]), 1.6, 0.14, 1663), 0.2),
        add(hide(p.ell([0.0, -1.7, 2.3], [3.8, 3.5, 3.4]), 1.6, 0.16, 1664), 0.8), // bloated belly
        add(hide(c.ell([0.0, 0.3, 0.6], [3.6, 2.5, 3.0]), 1.6, 0.14, 1665), 0.8),
        add(c.ell([0.0, 0.7, 2.2], [4.0, 2.0, 1.5]), 0.7),
        add(Cone(c.p(0.0, 0.4, 2.2), j.on_head(v(0.0, 0.5, -0.5)), 1.5, 1.4), 0.5),
    ];
    // navel, turned out
    let q = p.p(0.0, -5.1, 2.1);
    o.push(add(Sphere(q, 0.55), 0.15));
    // ribs show on the flanks, the spine on the back
    for s in [-1.0, 1.0] {
        for z in [-0.9, 0.3, 1.5] {
            let line = [[s * 1.0, -2.1, z - 0.3], [s * 2.7, -1.45, z], [s * 3.6, 0.2, z + 0.5]];
            o.push(add(c.tube(&line, &[0.26, 0.38, 0.3]), 0.3));
        }
    }
    for t in linspace(0.0, 1.0, 7) {
        let q = p.p(0.0, 2.55, 0.2).lerp(c.p(0.0, 2.75, 2.6), t);
        o.push(add(Ellipsoid(q, v(0.55, 0.62, 0.5), j.rc), 0.2));
    }
    for (s, foot, raise) in [(-1.0, FEET[0], 1.5), (1.0, FEET[1], 1.5)] {
        o.extend(limb(&[j.hip[s], j.knee[s], j.ankle[s]], &[1.6, 1.15, 0.85], 1666 + (s + 1.0) as u64 * 4));
        bare_foot(cfg, &mut o, foot, v(0.35 * s, -1.0, 0.0), UP, s, 1.1, 0.75);
        o.extend(limb(&[j.sh[s], j.elbow[s], j.hand[s]], &[raise, 1.05, 0.72], 1680 + (s + 1.0) as u64 * 4));
    }
    // the rag it died in
    o.push(add(veil(j.pelvis + UP * 0.4, 2.9, 0.8, 3.6, cfg.pick(0.7, 1.1), 1669, 0.0), 0.25));
    let (l, n) = (p.p(2.6, -3.9, 3.4), p.dir(0.6, -0.8, 0.3));
    let (l2, n2) = (p.p(-3.35, -2.9, 1.2), p.dir(-0.9, -0.4, -0.25));
    o.extend(sores(cfg, &[(l, n, 0.8), (l2, n2, 0.6)]));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = below(cfg);
    o.extend(body(cfg, j));
    o.extend(head(cfg, &Local(j.head, j.rh, j.hs), 0.55, 1667));
    // raised to strike; the other one has stopped halfway
    o.extend(hand(cfg, 1.0, j.hand[1.0], v(0.15, -0.55, 1.0), v(-0.25, -1.0, -0.4), 0.95));
    o.extend(hand(cfg, -1.0, j.hand[-1.0], v(0.35, -1.0, -0.1), v(0.2, 0.0, -1.0), 0.95));
    o.push(sub(Sphere(at(-9.0, -4.6, 0.6), 0.5), 0.2));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], LOW), (j.hand[1.0], HIGH), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
