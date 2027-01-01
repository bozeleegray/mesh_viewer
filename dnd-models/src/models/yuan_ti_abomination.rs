//! Yuan-ti Abomination (#1085), Large, 50 mm base: for eleven years it sat at court behind a gold mask of a kindly minister. Now it holds the
//! mask by the stick and lets the court see. The pillar of the state is the one in its coils.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, neck};
use crate::kits::cult::pauldron;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{boulder, grip, Local};
use crate::kits::legends::{floor, on, TOP, WIDE};
use crate::kits::manes;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::temple_folk::paving;
use crate::kits::yuan_ti::{head, hood, tail, Coils};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const S: f64 = 1.72;
const PELVIS: V3 = on(0.0, 0.6, 21.5);
const PILLAR: V3 = on(0.0, 1.6, 0.0);
const R: f64 = 4.8;
/// Middle of the grip on the stick of the mask, and the way the stick goes.
const STICK: V3 = on(-11.6, -9.6, 32.5);
const CLAW: V3 = on(12.4, -9.0, 37.0);

fn coils() -> Coils {
    Coils { c: PILLAR + UP * 0.4, wide: [19.4, 8.4], turn: [250.0, 2.38], climb: [9.6, 0.42], r: [0.8, 3.7], hips: PELVIS, s: S }
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: PELVIS,
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(6.0, 0.0, -6.0),
        head_rot: v(8.0, 0.0, 6.0),
        span_mul: 1.08,
        ankle: Sides(on(-3.0, 1.0, 5.0), on(3.0, 1.0, 5.0)),
        hand: Sides(STICK, CLAW),
        elbow_pole: Sides(v(-1.0, 0.2, -0.9), v(1.0, 0.2, -0.9)),
        ..Pose::default()
    }
    .solve()
}

/// Paved hall, the pillar cracked by the coils, the pieces that fell.
fn hall(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, paving(cfg, 7.0, 10857))];
    o.push(add(disc(PILLAR - UP * 0.3, PILLAR + UP * 1.6, R + 1.6, R + 1.2, 0.3), 0.1));
    o.push(add(disc(PILLAR, PILLAR + UP * 13.6, R, 0.94 * R, 0.6), 0.05));
    for i in 0..14 {
        let (s, k) = (TAU * f64::from(i) / 14.0).sin_cos();
        o.push(sub(Cone(PILLAR + v(R * s, R * k, 2.0), PILLAR + v(0.96 * R * s, 0.96 * R * k, 14.0), 0.55, 0.55), 0.1)); // flutes
    }
    let w = cfg.pick(0.3, 0.42);
    for (a, h) in [(-20.0, 11.0), (25.0, 8.0), (-60.0, 6.5f64)] {
        let q = |da: f64, z: f64| { let (s, k) = (a + da).to_radians().sin_cos(); PILLAR + v(R * s, -R * k, z) };
        o.push(sub(crate::kits::folk::curve(&[q(0.0, h + 2.6), q(9.0, h + 1.0), q(-6.0, h - 0.6), q(6.0, h - 2.6)], &[w, 1.4 * w, 1.2 * w, 0.7 * w]), 0.05));
    }
    for (i, (x, y, r)) in [(-13.4, -14.6, 2.0), (-9.8, -18.6, 1.3), (15.6, -13.0, 1.7), (19.6, -5.6, 1.2), (-20.4, 4.6, 1.3)].into_iter().enumerate() {
        let i = i as f64;
        o.push(add(Cuboid(on(x, y, 0.4 + 0.6 * r), v(1.2 * r, r, 0.85 * r), 0.2, rot(12.0 * i, 14.0, 40.0 * i)), 0.08));
    }
    o.push(add(boulder(on(3.0, -18.4, 0.6), v(2.4, 1.5, 1.2), rot(0.0, 0.0, 12.0), 10858), 0.1));
    // a crown rolled here
    let l = Local(on(8.6, -17.4, 1.9), rot(-68.0, 0.0, 20.0), 1.35);
    o.extend(crate::kits::great_dragon::crown(cfg, &l, 2.0));
    o.push(add(Ellipsoid(on(8.6, -16.8, 0.6), v(2.4, 1.8, 0.9), M3::ID), 0.1));
    o
}

/// The kindly minister: brow, cheeks, a small smile, hollow behind, on a stick with a ribbon.
fn mask(cfg: &Cfg) -> Vec<Op> {
    let d = v(-0.12, -0.16, 1.0).unit();
    let l = Local(STICK + d * 9.6, rot(-6.0, 0.0, -14.0), 1.55);
    let look = Woman { look: (0.0, 0.0), brows: [0.35, 0.35], nose: (0.35, 0.3), broad: 1.08, mouth: [[-0.8, -1.8, -1.14], [-0.3, -2.1, -1.36], [0.3, -2.1, -1.36], [0.8, -1.8, -1.14]] };
    let mut o = woman(cfg, &l, &look);
    // only the front of the head
    o.push(sub(l.cuboid([0.0, 2.35, 0.0], [3.4, 2.7, 4.0], 0.1), 0.05));
    o.push(add(l.disc([0.0, -0.75, 0.1], [0.0, -0.2, 0.1], 1.95, 1.9, 0.15), 0.1));
    // rays round the edge
    for i in 0..13 {
        let (s, k) = (-120.0 + 20.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(l.cone([1.75 * s, -0.45, 0.1 + 1.9 * k], [2.6 * s, -0.4, 0.1 + 2.75 * k], 0.42, cfg.pick(0.17, 0.3)), 0.08));
    }
    let r = cfg.r_haft(0.62);
    o.push(add(Cone(STICK - d * 4.6, STICK + d * 7.6, r, r), 0.1));
    o.push(add(Cone(STICK + d * 6.0, l.p(0.0, -0.6, -1.0), 0.95, 0.95), 0.1));
    o.push(add(crate::sdf::Sphere(STICK - d * 4.8, 1.15), 0.08));
    for s in [-1.0, 1.0] {
        let a = STICK - d * 4.4;
        o.push(add(crate::kits::folk::curve(&[a, a + v(1.0 * s, -0.5, -2.0), a + v(0.4 * s, -0.2, -3.8), a + v(1.3 * s, -0.4, -5.6)], &[0.5, cfg.tip(0.45), cfg.tip(0.42)]), 0.1));
    }
    o.extend(grip(cfg, STICK, d, v(0.2, 1.0, 0.0), r, S, 1.0));
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 1.1);
    let (c, p) = (Local(j.chest, j.rc, S), Local(j.pelvis, j.rp, S));
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.08, true));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.68 * S, 0.72 * S), 0.2));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.45), e.lerp(w, 0.95), 1.05 * S, 0.88 * S), 0.08));
        for t in [0.45, 0.7, 0.95] {
            o.push(band(cfg, e, w, t, (1.16 - 0.3 * t) * S));
        }
        o.push(pauldron(cfg, j, s, 2.0 * S, 4.0));
        // scales along the outside of the upper arm
        for i in 0..4 {
            let q = j.sh[s].lerp(e, 0.4 + 0.15 * f64::from(i));
            let out = (v(s, 0.0, 0.2)).perp(e - j.sh[s]).unit();
            o.push(add(Ellipsoid(q + out * (0.95 * S), v(0.9, 0.9, 1.1), M3::ID), 0.15));
        }
    }
    // broad plates of a serpent's belly from the throat to the girdle
    for i in 0..5 {
        let z = 1.9 - 0.95 * f64::from(i);
        let y = [-2.05, -2.35, -2.42, -2.32, -2.15][i as usize];
        o.push(add(c.tube(&[[-1.5, y + 0.55, z + 0.2], [0.0, y, z - 0.1], [1.5, y + 0.55, z + 0.2]], &[0.42]), 0.15));
    }
    o.push(neck(j, [1.6 * S, 1.45 * S]));
    // collar with pendants
    let n = Local(j.neck - j.rc * v(0.0, 0.0, 0.6 * S), j.rc * rot(12.0, 0.0, 0.0), S);
    let ring: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, k) = (15.0 * f64::from(i)).to_radians().sin_cos(); [2.5 * s, -2.15 * k, 0.1] }).collect();
    o.push(add(n.tube(&ring, &[0.42]), 0.1));
    for i in 0..9 {
        let (s, k) = (-100.0 + 25.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(n.ell([2.75 * s, -2.4 * k, -0.7 - 0.6 * k.max(0.0)], [0.48, 0.45, 0.8]), 0.1));
    }
    for z in [1.4, 0.5] {
        let r: Vec<[f64; 3]> = (0..=28).map(|i| { let (s, k) = (f64::from(i) * TAU / 28.0).sin_cos(); [3.0 * s, 0.05 - 2.35 * k, z] }).collect();
        o.push(add(p.tube(&r, &[0.42]), 0.12));
    }
    for i in 0..13 {
        let (s, k) = (-126.0 + 21.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(p.cone([3.0 * s, -2.35 * k, 0.4], [3.15 * s, -2.6 * k, -2.0 - 0.7 * k.abs()], 0.62, cfg.pick(0.24, 0.32)), 0.1));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = mask(cfg);
    o.extend(hall(cfg));
    let (p, r) = coils().way();
    o.push(tail(cfg, p, r, PILLAR, 26));
    o.extend(body(cfg, j));
    let l = Local(j.head + UP * 0.6, j.rh, 1.2 * S);
    o.extend(hood(cfg, &l, 3.9));
    o.extend(head(cfg, &l, 34.0));
    for s in [-1.0, 1.0] {
        // horned brow, rings in the edge of the hood
        o.push(add(l.tube(&[[s * 1.05, -0.8, 1.0], [s * 1.6, 0.0, 1.9], [s * 1.7, 1.2, 2.5]], &[0.42, 0.32, cfg.pick(0.12, 0.2)]), 0.1));
        o.push(add(Ring(l.p(s * 3.55, 1.0, -3.0), l.dir(0.2, 1.0, 0.0), 1.05, cfg.pick(0.36, 0.48)), 0.08));
    }
    o.extend(manes::hand(cfg, 1.0, j.hand[1.0], v(0.3, -0.5, 0.9), v(-0.35, -1.0, 0.0), S));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let top = j.on_head(v(0.0, 0.2, 2.0))[2] + 0.6 - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg, &j))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], STICK), (j.hand[1.0], CLAW)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn tail_runs_smoothly() {
        crate::kits::yuan_ti::assert_smooth(&coils().way().0);
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }
}
