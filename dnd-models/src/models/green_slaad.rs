//! Green Slaad (#1078), Large, 50 mm base: the clever one, with spectacles. Its Chaos Staff leaves a creature charmed, frightened, poisoned or
//! incapacitated, and which of the four is up to a four-sided die. The die sits in the head of the staff; three more roll about in its palm.
use crate::geom::{rot, v, UP, V3};
use crate::kits::folk::{curve, hoop, Local};
use crate::kits::gith;
use crate::kits::legends::{on, TOP, WIDE};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::slaad::{back_warts, body, die, drifting, foot, hand, head, limbo, Build, Look};
use crate::sdf::{add, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.4;
const FEET: [V3; 2] = [on(-5.4, 1.4, 2.5), on(6.0, 3.6, 2.5)];
/// Foot of the staff, the place of the hand on it, its head.
const STAFF: [V3; 3] = [on(-12.0, -8.0, 0.6), on(-11.6, -6.4, 22.0), on(-11.3, -5.2, 38.6)];
const PALM: V3 = on(9.0, -9.6, 21.0);
const BUILD: Build = Build { limbs: 0.92, chest: 0.94, paunch: 0.85 };

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(0.4, 4.0, 14.6),
        chest_rot: v(16.0, 0.0, -4.0),
        head_rot: v(-4.0, 6.0, 22.0),
        head_scale: 1.24,
        span_mul: 1.08,
        arm_mul: 1.2,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(STAFF[1] + v(0.9, 1.0, 0.0), PALM),
        knee_pole: Sides(v(-0.9, -1.0, 0.1), v(0.9, -1.0, 0.1)),
        elbow_pole: Sides(v(-0.8, 0.8, -0.8), v(0.8, 0.5, -1.0)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Twisted shaft; at its head three claws hold the die, four small stones of what it can do hang round it.
fn staff(cfg: &Cfg) -> Vec<Op> {
    let [a, m, b] = STAFF;
    let mut o = vec![add(curve(&[a, m, b], &[0.95, 0.85, 1.0]), 0.1)];
    // a vine of force winds round the shaft
    for z in [[4.0, 17.5], [26.0, 37.0]] {
        let turns = 0.16 * (z[1] - z[0]);
        let line: Vec<V3> = gith::coil(V3::default(), [1.05, 1.05], z, turns, 40.0)
            .into_iter()
            .map(|q| {
                let t = q[2] / 38.0;
                a.lerp(m, (t / 0.563).min(1.0)) + (b - m) * ((t - 0.563) / 0.437).max(0.0) + v(q[0], q[1], 0.0)
            })
            .collect();
        o.push(add(curve(&line, &[cfg.r_haft(0.42)]), 0.15));
    }
    let c = b + UP * 2.3;
    o.push(add(Sphere(b + UP * 0.2, 1.35), 0.2));
    for deg in [30.0, 150.0, 270.0f64] {
        let (s, k) = deg.to_radians().sin_cos();
        let d = v(k, s, 0.0);
        o.push(add(curve(&[b + d * 0.8, b + d * 2.9 + UP * 1.6, b + d * 2.7 + UP * 4.0, b + d * 1.25 + UP * 5.0], &[0.8, 0.68, 0.55, cfg.pick(0.3, 0.5)]), 0.15));
    }
    o.push(die(c, 3.3, rot(8.0, 0.0, 64.0)));
    // the ring that keeps the claws together
    o.push(add(hoop(b + UP * 1.6, UP, 2.75, cfg.r_haft(0.45)), 0.12));
    o
}

/// Two lenses in wire on the snout, held by a cord behind the head.
fn spectacles(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.r_haft(0.3);
    let n = l.dir(0.0, -1.0, 0.25);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let c = l.p(s * 1.3, -2.75, 1.05);
        o.push(add(hoop(c, n, 1.0 * l.s, r), 0.08));
        // the glass is a thin plate, so that it prints
        o.push(add(crate::kits::place::Disc::new(c - n * cfg.pick(0.3, 0.42), c + n * cfg.pick(0.3, 0.42), l.s, l.s), 0.05));
        o.push(add(curve(&[c, l.p(s * 1.5, -2.1, 0.6)], &[0.5 * l.s]), 0.2));
        o.push(add(l.tube(&[[s * 2.25, -2.6, 1.05], [s * 2.75, -1.2, 0.8], [s * 2.62, 0.5, 0.6]], &[r]), 0.1));
    }
    o.push(add(l.tube(&[[-0.4, -2.85, 1.2], [0.0, -2.95, 1.35], [0.4, -2.85, 1.2]], &[r]), 0.08));
    o
}

fn scene(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![limbo(cfg, WIDE, 1.2, 10801)];
    o.extend(drifting(cfg, on(14.6, 10.6, 0.0), on(15.6, 9.8, 13.0), 2.7, 10802));
    o.extend(drifting(cfg, on(-14.8, 9.4, 0.0), on(-16.0, 8.4, 7.8), 2.4, 10803));
    // dice that have rolled off, large as cobbles: one fell well
    for (x, y, r, a) in [(2.4, -14.6, 2.2, 20.0), (7.6, -16.2, 1.8, 75.0), (15.4, -6.4, 2.0, 40.0)] {
        o.push(die(on(x, y, 0.75 + 0.33 * r), r, rot(0.0, 0.0, a)));
    }
    o
}

/// Belt with a bag for the dice, a strap across the chest.
fn gear(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let p = Local(j.pelvis, j.rp, S);
    let r = cfg.pick(0.55, 0.65);
    let ring: Vec<[f64; 3]> = (0..=36).map(|i| { let (s, c) = (10.0 * f64::from(i)).to_radians().sin_cos(); [3.3 * s, -0.25 - 2.75 * c, 0.1] }).collect();
    let mut o = vec![add(p.tube(&ring, &[r]), 0.15)];
    o.push(add(p.ell([2.7, -2.0, -0.9], [1.0, 0.85, 1.2]), 0.15));
    o.push(add(p.ell([2.7, -2.05, 0.15], [0.6, 0.6, 0.35]), 0.1));
    // apron of torn cloth
    for (x, z) in [(-1.5, -3.6), (-0.75, -4.6), (0.0, -4.0), (0.75, -4.9), (1.5, -3.4)] {
        o.push(add(p.tube(&[[x, -2.7, 0.1], [1.1 * x, -3.0, 0.5 * z], [1.2 * x, -2.8, z]], &[0.75, 0.72, cfg.pick(0.4, 0.5)]), 0.35));
    }
    o.push(add(p.cone([0.0, -2.0, -0.2], [0.0, -2.6, -1.4], 1.2, 0.7), 0.5));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = scene(cfg);
    o.extend(body(j, &BUILD));
    let l = Local(j.head, j.rh, j.hs);
    o.extend(head(cfg, &l, &Look { open: 9.0, look: [0.25, -1.0, -0.2], teeth: 0.7 }));
    o.extend(spectacles(cfg, &l));
    o.extend(back_warts(cfg, j, &BUILD, 40, 10804));
    o.extend(gear(cfg, j));
    o.extend(staff(cfg));
    for s in [-1.0, 1.0] {
        o.extend(foot(cfg, j.ankle[s], j.toe[s], TOP + 0.6, S, 1.8));
    }
    // right hand round the staff, left hand flat
    let along = (STAFF[2] - STAFF[0]).unit();
    o.extend(hand(cfg, j.hand[-1.0], v(-0.9, -0.45, 0.1), v(-0.4, -0.9, 0.0).perp(along), 1.0, S, 0.9, 1.6));
    o.push(add(Cone(j.hand[-1.0], STAFF[1], 1.2, 1.0), 0.2));
    o.extend(hand(cfg, PALM, v(0.35, -1.0, 0.12), UP, -1.0, S, 0.35, 1.8));
    for (q, r, a) in [(v(-0.7, 0.4, 1.0), 1.25, 0.0), (v(1.1, 0.3, 1.0), 1.15, 50.0), (v(0.2, -1.5, 0.9), 1.15, 90.0)] {
        o.push(die(PALM + q + UP * 0.3, r, rot(10.0, 0.0, a)));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let l = Local(j.head, j.rh, j.hs);
    figure(sculpt::finish(cfg, WIDE, 0.13, 0.0, &parts(cfg, &j))?, &[("top", l.p(0.0, 0.0, 2.0)[2] - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[1.0], PALM), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        assert!((j.hand[-1.0] - STAFF[1]).len() < 1.5, "{:?}", j.hand[-1.0]);
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }
}
