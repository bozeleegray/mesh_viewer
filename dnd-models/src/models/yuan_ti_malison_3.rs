//! Yuan-ti Malison (Type 3) (#1085), Medium, 25 mm base: a person to the waist, a serpent below it. It has wound itself round a column with the
//! last hero of the province and now gives the speech with the skull. The skull is his friend's; the applause is a cloud of poison.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, neck};
use crate::kits::bones::plain_skull;
use crate::kits::folk::{at, face, lock, Local, Mouth, H};
use crate::kits::harness::sword;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::temple_folk::paved;
use crate::kits::yuan_ti::{poison, tail, Coils};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const PELVIS: V3 = at(0.0, 0.6, 17.4);
const COLUMN: V3 = at(0.0, 1.6, 0.0);
const R: f64 = 2.7;
const SKULL: V3 = at(-6.2, -6.0, 28.6);
const CLOUD: V3 = at(6.8, -4.0, 26.4);

fn coils() -> Coils {
    Coils { c: COLUMN + UP * 0.4, wide: [8.6, 4.5], turn: [200.0, 2.5], climb: [8.6, 0.3], r: [0.5, 1.95], hips: PELVIS, s: 1.0 }
}

fn joints() -> Joints {
    Pose {
        pelvis: PELVIS,
        pelvis_rot: v(-3.0, 0.0, 0.0),
        chest_rot: v(4.0, 2.0, 8.0),
        head_rot: v(-4.0, 6.0, -26.0),
        ankle: Sides(at(-1.6, 0.6, 5.0), at(1.6, 0.6, 5.0)),
        hand: Sides(SKULL, CLOUD),
        elbow_pole: Sides(v(-0.8, 0.0, -1.0), v(0.9, 0.2, -1.0)),
        ..Pose::default()
    }
    .solve()
}

/// The column, broken above the coils, and what the coils hold against it: a breastplate, a helmet, a sword that did not help.
fn column(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![paved(cfg, DIAM, 5.0, 10855)];
    o.push(add(disc(COLUMN - UP * 0.3, COLUMN + UP * 1.3, R + 1.2, R + 0.9, 0.2), 0.08));
    o.push(add(disc(COLUMN, COLUMN + UP * 11.6, R, 0.92 * R, 0.4), 0.05));
    for i in 0..12 {
        let (s, k) = (TAU * f64::from(i) / 12.0).sin_cos();
        o.push(sub(Cone(COLUMN + v(R * s, R * k, 1.6), COLUMN + v(0.94 * R * s, 0.94 * R * k, 12.5), cfg.pick(0.34, 0.3), cfg.pick(0.34, 0.3)), 0.08)); // flutes
    }
    let l = Local(COLUMN + v(0.3, -4.0, 6.3), rot(-10.0, 9.0, 10.0), 0.95);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.7, 1.9, 2.9]), 0.1));
    o.push(add(Cone(COLUMN + UP * 6.0, l.p(0.0, 0.0, 0.0), 1.4, 1.4), 0.1));
    for x in [-1.0, 1.0] {
        o.push(add(l.tube(&[[x * 1.9, -0.9, 2.2], [x * 1.0, -1.6, 2.0], [0.0, -1.85, 1.6]], &[cfg.pick(0.32, 0.45)]), 0.06));
        o.push(sub(l.sphere([x * 2.9, -0.2, 1.3], 0.9), 0.08)); // arm holes, empty
    }
    o.push(sub(l.sphere([0.0, 0.0, 3.0], 1.05), 0.08));
    let m = Local(at(4.7, -8.6, 1.9), rot(-10.0, 16.0, 24.0), 0.95);
    o.push(add(m.ell([0.0, 0.0, 0.3], [1.95, 2.1, 2.1]), 0.05));
    o.push(add(m.disc([0.0, 0.0, -1.7], [0.0, 0.0, 0.3], 2.05, 1.95, 0.2), 0.06));
    o.push(sub(m.cuboid([0.0, -2.0, 0.3], [1.35, 0.75, 0.27], 0.08), 0.04));
    o.push(sub(m.cuboid([0.0, -2.1, -0.9], [0.24, 0.7, 0.9], 0.08), 0.04));
    o.push(add(m.tube(&[[0.0, -1.9, 1.3], [0.0, 0.2, 2.5], [0.0, 2.1, 1.2]], &[cfg.pick(0.32, 0.45)]), 0.08));
    o.extend(sword(cfg, at(-6.4, -7.8, 1.0), v(1.0, 0.18, -0.03), UP, 1.3, [7.2, 0.95], 1.9));
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 1.02);
    let (c, p) = (Local(j.chest, j.rc, 1.0), Local(j.pelvis, j.rp, 1.0));
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.0, true));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.66, 0.68), 0.2));
        for i in 0..3 {
            o.push(add(c.ell([s * 0.72, -1.95 + 0.12 * f64::from(i), -0.9 - f64::from(i)], [0.7, 0.45, 0.48]), 0.4)); // belly
        }
        o.push(band(cfg, j.sh[s], j.elbow[s], 0.55, 1.12));
        o.push(band(cfg, j.sh[s], j.elbow[s], 0.68, 1.08));
        for t in [0.62, 0.78, 0.94] {
            o.push(band(cfg, j.elbow[s], j.wrist[s], t, 1.12 - 0.35 * t));
        }
        // straps that cross on the breast
        o.push(add(c.tube(&[[s * 2.7, 0.4, 3.0], [s * 1.9, -2.0, 2.2], [0.0, -2.75, 0.2], [s * -2.2, -1.7, -1.9]], &[cfg.pick(0.36, 0.5)]), 0.06));
    }
    o.push(add(c.ell([0.0, -2.75, 0.2], [0.75, 0.45, 0.75]), 0.06));
    o.push(neck(j, [1.2, 1.05]));
    // girdle where the scales begin, with a cloth in front
    for z in [1.4, 0.6] {
        let ring: Vec<[f64; 3]> = (0..=28).map(|i| { let (s, k) = (f64::from(i) * TAU / 28.0).sin_cos(); [2.95 * s, 0.05 - 2.3 * k, z] }).collect();
        o.push(add(p.tube(&ring, &[cfg.pick(0.4, 0.5)]), 0.1));
    }
    for i in 0..13 {
        let (s, k) = (-126.0 + 21.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(p.cone([2.95 * s, -2.3 * k, 0.4], [3.1 * s, -2.55 * k, -1.7 - 0.7 * k.abs()], 0.58, cfg.pick(0.24, 0.34)), 0.1));
    }
    o
}

/// Head tilted to the skull, brows drawn together for effect, hair to the shoulders under a circlet with a serpent.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, 0.05), (0.35, 0.32), 0.7);
    o.push(add(l.ell([0.0, 0.7, 0.8], [2.0, 1.95, 1.95]), 0.15));
    for i in 0..9 {
        let a = (55.0 + 31.25 * f64::from(i)).to_radians();
        let (x, y) = (a.sin(), -a.cos());
        let q = [[1.2 * x, 0.5 + 1.2 * y, 2.2], [2.0 * x, 0.45 + 2.1 * y, 0.6], [2.1 * x, 0.6 + 2.15 * y, -1.6], [2.5 * x, 0.7 + 2.4 * y, -3.6]];
        o.extend(lock(cfg, &l, &q, [y, -x, 0.0], 0.4, 3, (0.42, 0.28), 0.08));
    }
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| { let (s, k) = (12.0 * f64::from(i)).to_radians().sin_cos(); [2.08 * s, 0.35 - 2.38 * k, 1.05] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.32, 0.45)]), 0.06));
    o.push(add(l.tube(&[[0.0, -2.0, 1.0], [0.0, -2.5, 1.7], [0.0, -2.2, 2.3], [0.0, -2.8, 2.7]], &[0.4, 0.36, 0.34, cfg.pick(0.24, 0.34)]), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.25, -1.92, 0.42], [s * 0.8, -1.86, 0.72], [s * 1.4, -1.45, 0.5]], &[cfg.pick(0.17, 0.27)]), 0.07));
        if !cfg.fdm {
            for (x, z) in [(1.45, -0.7), (1.3, -1.0), (1.6, -0.4)] {
                o.push(sub(l.sphere([s * x, -1.55, z], 0.13), 0.04)); // scales
            }
        }
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = column(cfg);
    let (p, r) = coils().way();
    o.push(tail(cfg, p, r, COLUMN, 26));
    o.extend(body(cfg, j));
    o.extend(head(cfg, j));
    // the skull on the palm; both look at each other
    let h = j.hand[-1.0];
    o.extend(pose::open_hand(cfg, h, v(-0.2, -0.9, 0.2), UP, 1.05, 0.8));
    let c = h + v(-0.1, -0.5, 2.3);
    o.extend(plain_skull(cfg, c, rot(-6.0, 0.0, 0.0) * basis(UP, -(j.head - c).with_z(0.0).unit()), 0.92, None));
    o.push(add(Cone(h, c, 0.75, 0.9), 0.1));
    // the cloud over the other hand
    let h = j.hand[1.0];
    o.extend(pose::open_hand(cfg, h, v(0.35, -0.9, 0.15), v(-0.1, 0.0, 1.0), 1.05, 1.0));
    let q = h + v(0.0, -0.4, 3.0);
    o.push(add(Cone(h, q, 0.8, 0.9), 0.2));
    o.extend(poison(cfg, q, 2.0, 10856));
    for i in 0..5 {
        // it creeps outward
        let (s, k) = (72.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(Ellipsoid(q + v(2.1 * s, 2.1 * k, 0.2 * f64::from(i % 2)), v(1.0, 1.0, 0.75), M3::ID), 0.2));
    }
    o.push(add(Ring(q, UP, 2.3, cfg.pick(0.36, 0.5)), 0.2));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], SKULL), (j.hand[1.0], CLOUD)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn tail_runs_smoothly() {
        crate::kits::yuan_ti::assert_smooth(&coils().way().0);
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
