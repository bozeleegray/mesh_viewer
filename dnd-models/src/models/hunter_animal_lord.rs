//! Hunter Animal Lord (#1044), Medium, 25 mm base: the cat among the lords of the beasts. A panther's head, tail and claws on a man
//! who crouches on a rock, one arm drawn back to strike. A butterfly has settled on a claw of the other hand, and the lord of all hunters does
//! not dare to move. The mouse beside his foot looks at the butterfly too.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, body, butterfly, fangs, glory, neck, torc};
use crate::kits::claws;
use crate::kits::folk::{at, boulder, curve, mouse, Local, H};
use crate::kits::garb::Drape;
use crate::kits::legends::{blades, floor, fur, soil, toes};
use crate::kits::lion;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the rock.
const ROCK: f64 = 5.4;
const FEET: [V3; 2] = [at(-4.0, 5.6, 2.0), at(3.0, -3.6, ROCK + 1.3)];
const STILL: V3 = at(4.2, -6.6, 20.8);
const DRAWN: V3 = at(-7.8, 1.6, 15.6);
/// Size of the cat's head.
const HEAD: f64 = 1.32;

fn joints() -> Joints {
    Pose {
        scale: 1.0,
        pelvis: at(0.0, 3.0, 13.0),
        pelvis_rot: v(26.0, 0.0, 6.0),
        chest_rot: v(16.0, 0.0, 6.0),
        head_rot: v(-26.0, 0.0, 6.0),
        ankle: Sides(FEET[0], FEET[1]),
        knee_pole: Sides(v(-0.6, -1.0, 0.1), v(0.5, -0.8, 0.7)),
        hand: Sides(DRAWN, STILL),
        elbow_pole: Sides(v(-0.6, 1.0, 0.2), v(1.0, 0.2, -0.8)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn rock(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2201))];
    o.push(add(boulder(at(1.0, -4.0, 1.7), v(6.2, 4.7, ROCK - 1.7), rot(0.0, 0.0, 18.0), 2202), 0.25));
    o.push(add(boulder(at(7.2, 2.0, 0.6), v(2.4, 2.0, 1.9), rot(0.0, 8.0, 50.0), 2203), 0.2));
    o.push(add(boulder(at(-6.8, -3.4, 0.4), v(1.8, 1.5, 1.4), rot(6.0, 0.0, 10.0), 2204), 0.2));
    for (i, (x, y)) in [(-8.6, -1.0), (4.4, 7.8), (-1.6, 9.2), (-7.4, 7.2)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 4.4, cfg.choose(8, 5), 2205 + i as u64));
    }
    o
}

fn hands(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    // the one drawn back: spread and hooked
    claws::hand(cfg, &mut o, j.wrist[-1.0], v(-0.35, -0.75, 0.75), v(0.35, -0.8, -0.55), 1.15, 18.0, 26.0, 1.2, 30.0);
    // the one that holds still: the middle finger is out for the butterfly
    let (w, d) = (j.wrist[1.0], v(0.0, -0.9, 0.42).unit());
    claws::hand(cfg, &mut o, w, d, v(0.0, -0.42, -0.9), 1.1, 12.0, 30.0, 1.0, 30.0);
    let a = j.hand[1.0] + d * 0.3 + UP * 0.35;
    let tip = a + v(0.1, -2.0, 1.5);
    o.push(add(curve(&[a, a + v(0.05, -1.1, 0.7), tip], &[cfg.tip(0.42), cfg.tip(0.42), cfg.pick(0.34, 0.5)]), 0.12));
    o.extend(butterfly(cfg, tip - UP * 0.05, v(0.2, 1.0, 0.0), v(0.0, -0.25, 1.0), 2.1));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (c, r) = (j.on_head(v(0.0, 0.0, 0.0)), j.rh);
    let (mut o, det, ears) = lion::head_ops(cfg, c, r, HEAD, 12.0);
    // it is the first part of its own list and takes no blend there; here it has to grow out of the neck
    o[0].k = 0.8;
    o.extend(ears);
    o.extend(det);
    let l = Local(c, r, HEAD);
    o.extend(glory(cfg, &l, [0.0, 0.9, 0.5], [1.0, 3.1, 4.7], 11, [-128.0, 128.0]));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut skin = body(&j, 1.12);
    skin.push(neck(&j, [2.2, 1.7]));
    // tail, up in an S: the only thing that still moves
    let root = j.pelvis + j.rp * v(0.0, 1.5, -0.6);
    let tail = [root, at(-0.4, 7.2, 12.0), at(1.2, 9.6, 14.0), at(3.4, 9.2, 18.2), at(2.6, 8.4, 22.4), at(0.6, 8.8, 24.2)];
    skin.push(add(curve(&tail, &[1.0, 0.85, 0.8, 0.75, 0.75, 0.6]), 0.5));
    let l = Local(j.head, j.rh, HEAD);
    let mut limbs = vec![(j.chest + j.rc * v(0.0, 0.4, 2.4), j.on_head(v(0.0, 0.6, -0.4)))];
    for s in [-1.0, 1.0] {
        limbs.push((j.elbow[s], j.wrist[s]));
        limbs.push((j.knee[s], j.ankle[s]));
    }
    let coat = fur(cfg, &skin, &limbs, 0.95, (0.3, 1.25), 2210, |p| {
        let q = l.local(p);
        !(q[1] < -0.3 && q[2] > -1.1) && [-1.0, 1.0].iter().all(|&s| (p - j.hand[s]).len() > 1.7 && (p - j.ankle[s]).len() > 1.0)
    });
    let mut ops = rock(cfg);
    ops.extend(skin);
    ops.extend(coat);
    // end of the tail
    ops.push(add(Ellipsoid(at(0.6, 8.8, 24.2), v(0.95, 0.85, 1.3), rot(0.0, -50.0, 0.0)), 0.3));
    for s in [-1.0, 1.0] {
        let (a, f) = (j.ankle[s], j.toe[s].with_z(0.0).unit());
        let ground = if s < 0.0 { H + 0.4 } else { H + ROCK - 0.4 };
        let ball = (a + f * 1.5).with_z(ground + 0.65);
        ops.push(add(Cone(a, ball, 0.95, 0.95), 0.4));
        ops.push(add(Ellipsoid((a - f * 0.3).with_z(ground + 0.7), v(0.9, 0.9, 0.85), M3::ID), 0.4));
        toes(cfg, &mut ops, ball, f, &[-30.0, -10.0, 10.0, 30.0], 1.4, 0.5, 0.9);
        ops.push(band(cfg, j.sh[s], j.elbow[s], 0.7, 1.2));
        ops.push(band(cfg, j.elbow[s], j.wrist[s], 0.86, 0.92));
    }
    // loincloth on a cord
    let (p, q) = (j.pelvis, j.rp);
    for (y0, y1, z1, seed) in [(-2.1, -3.4, 7.6, 2211), (2.0, 3.0, 7.0, 2212)] {
        let c = p + q * v(0.0, y0, 0.2);
        ops.push(add(Drape::new(c[0], (1.7, 2.1), (c[1], c[1] + y1 - y0), (c[2], H + z1), cfg.pick(0.75, 1.1), seed, (1.5, 0.25, 0.4)), 0.15));
    }
    let l = Local(p + q * v(0.0, 0.1, 0.3), q, 1.0);
    let belt: Vec<[f64; 3]> = (0..=30).map(|i| { let (s, c) = (12.0 * f64::from(i)).to_radians().sin_cos(); [3.05 * s, -2.2 * c, 0.0] }).collect();
    ops.push(add(l.tube(&belt, &[cfg.pick(0.42, 0.52)]), 0.1));
    ops.push(add(Ring(l.p(0.0, -2.45, 0.0), l.dir(0.0, -1.0, 0.0), 0.7, cfg.pick(0.32, 0.45)), 0.08));
    ops.extend(torc(cfg, &j, 2.45));
    ops.extend(fangs(cfg, &j, 2.45, 6));
    ops.extend(hands(cfg, &j));
    ops.extend(head(cfg, &j));
    let l = Local(at(-1.6, -4.8, ROCK - 0.6), rot(0.0, 0.0, 40.0), 0.95);
    ops.extend(mouse(cfg, &l, &[[0.0, 0.7, 0.35], [0.7, 1.7, 0.3], [0.1, 2.6, 0.3]]));
    // the pale line of a scar on the shoulder of the hunter
    let a = j.sh[1.0] + v(0.2, -1.35, 0.6);
    ops.push(sub(curve(&[a, a + v(0.35, -0.05, -0.9), a + v(0.2, 0.05, -1.8)], &[0.12, 0.17, 0.1]), 0.05));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.on_head(v(0.0, 0.2, 1.5))[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], DRAWN), (j.hand[1.0], STILL), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
