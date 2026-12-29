//! Githzerai Psion (#1057), Medium, 25 mm base: tea time in Limbo. She floats cross-legged over her cushion on a twist of force, two fingers at
//! her temple. The teapot has come round on a ribbon of the same force and pours by itself into the cup on her palm; a stone and a book are still
//! on their way. Her slippers wait below.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::folk::{at, book, boulder, curve, plait, shoe, wide_sleeve_on, Gown, Local, Mouth, H};
use crate::kits::gith;
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(1.3, -3.6, 12.3), at(-1.3, -4.7, 13.4)];
const TEMPLE: V3 = at(-3.7, -1.9, 24.5);
const CUP: V3 = at(5.2, -5.6, 16.6);
const POT: V3 = at(7.5, -2.9, 22.4);
/// Radius of the ribbon that carries the things.
const RIBBON: f64 = 8.6;

fn joints() -> Joints {
    Pose {
        scale: 1.0,
        pelvis: at(0.0, 0.7, 13.0),
        pelvis_rot: v(-2.0, 0.0, 0.0),
        chest_rot: v(5.0, 0.0, 0.0),
        head_rot: v(5.0, 0.0, 6.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        knee_pole: Sides(v(-1.0, -0.4, 0.0), v(1.0, -0.4, 0.0)),
        hand: Sides(TEMPLE, CUP),
        elbow_pole: Sides(v(-1.0, -0.5, -0.7), v(1.0, 0.4, -0.5)),
        toe: Sides(v(1.0, -0.3, 0.0), v(-1.0, -0.3, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The ribbon: from the floor in front of her, round her right side and her back, up to the teapot.
fn ribbon() -> Vec<V3> {
    let end = POT[1].atan2(POT[0]).to_degrees();
    gith::coil(v(0.0, 0.0, 0.0), [RIBBON, POT[0].hypot(POT[1])], [H, POT[2] - 1.2], -0.79, end + 0.79 * 360.0)
}

/// Floor of a cell, the cushion, the slippers, and what lifts her.
fn below(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(0.9, 2801);
    // six-sided tiles
    let tiles = move |x: f64, y: f64| {
        let far = |ox: f64, oy: f64| {
            let (w, h) = (4.4, 4.4 * 3f64.sqrt());
            let (a, b) = ((x - ox + 0.5 * w).rem_euclid(w) - 0.5 * w, (y - oy + 0.5 * h).rem_euclid(h) - 0.5 * h);
            a.abs().max((0.5 * a.abs()) + 0.866 * b.abs())
        };
        let d = 2.2 - far(0.0, 0.0).min(far(2.2, 2.2 * 3f64.sqrt()));
        0.1 + 0.3 * (d / 0.3).clamp(0.0, 1.0) + 0.05 * n.at(v(x, y, 0.0))
    };
    let mut o = vec![floor(DIAM, tiles)];
    let c = at(0.0, 0.7, 1.2);
    o.push(add(Ellipsoid(c, v(4.6, 4.2, 1.35), rot(0.0, 0.0, 0.0)), 0.1));
    let seam: Vec<V3> = (0..=24).map(|i| { let (s, k) = (15.0 * f64::from(i)).to_radians().sin_cos(); c + v(4.6 * k, 4.2 * s, 0.0) }).collect();
    o.push(add(curve(&seam, &[cfg.pick(0.32, 0.46)]), 0.08));
    for a in [40.0, 140.0, 220.0, 320.0f64] {
        // tassels
        let (s, k) = a.to_radians().sin_cos();
        let p = c + v(4.6 * k, 4.2 * s, 0.0);
        o.push(add(Cone(p, p + v(1.1 * k, 1.1 * s, -0.7), cfg.pick(0.4, 0.5), cfg.pick(0.55, 0.62)), 0.08));
    }
    o.extend(gith::strands(cfg, at(0.0, 0.7, 0.0), [2.5, 1.5], [H + 1.4, H + 11.6], 0.8, 3, [0.95, 0.8]));
    for s in [-1.0, 1.0] {
        let a = at(s * 1.35, -7.7, 1.2);
        o.extend(shoe(a, v(0.18 * s, -1.0, 0.0), 0.86));
        o.push(sub(Ellipsoid(a + v(0.0, 0.1, 0.75), v(0.55, 0.65, 0.7), rot(0.0, 0.0, 0.0)), 0.08));
    }
    o
}

/// Robe with wide sleeves; its skirt narrows to a tail over the twist of force.
fn robe(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 0.9);
    let c = Local(j.chest, j.rc, j.s);
    let p = Local(j.pelvis, j.rp, j.s);
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 1.2));
        o.extend(gith::bare_foot(cfg, j.ankle[s], j.toe[s], v(0.0, -0.5, -1.0), 0.92));
        o.extend(wide_sleeve_on(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], 0.72, j.hand[s], 1.9, cfg.pick(0.6, 0.75)));
        // border of the robe, crossed on the breast
        let hem = [c.p(s * 1.2, 0.8, 3.4), c.p(s * 1.15, -1.5, 2.6), c.p(-s * 0.1, -2.35, 0.6), c.p(-s * 1.6, -1.9, -2.0)];
        o.push(add(curve(&hem, &[cfg.pick(0.46, 0.55)]), 0.1));
        // folds over the thigh
        let (h, k) = (j.hip[s], j.knee[s]);
        for t in [0.35, 0.6, 0.85] {
            let q = h.lerp(k, t);
            o.push(add(curve(&[q + v(0.0, -1.3, -0.9), q + v(0.0, -0.2, 1.7 - 0.6 * t), q + v(s * 0.7, 1.4, 0.3)], &[0.2, cfg.pick(0.32, 0.45), 0.2]), 0.25));
        }
    }
    let g = Gown {
        rows: vec![[-6.4, 1.3, 1.2, 0.0, 0.3], [-3.4, 2.7, 2.3, 0.0, 0.1], [0.0, 3.4, 2.7, 0.0, 0.0], [2.7, 2.7, 2.05, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.3 * ((1.0 - z) / 6.0).clamp(0.0, 1.0) * (6.0 * a + 0.5 * z).cos(),
        frame: p,
    };
    for z in [1.7, 2.5] {
        o.push(add(g.band(-180.0, 180.0, z, 0.15, cfg.pick(0.5, 0.6)), 0.08));
    }
    o.push(add(g, 0.35));
    // beads
    let beads = cfg.choose(15, 9);
    for i in 0..beads {
        let a = -115.0 + 230.0 * i as f64 / (beads - 1) as f64;
        let (s, k) = f64::to_radians(a).sin_cos();
        o.push(add(c.sphere([2.0 * s, -0.7 - 1.7 * k, 2.3 - 1.7 * k.max(-0.2)], cfg.pick(0.38, 0.6)), 0.05));
    }
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = gith::head(cfg, &l, Mouth::Shut, (0.1, -0.08), false);
    // jewel on the brow, on a thin circlet
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| { let (a, b) = (12.0 * f64::from(i)).to_radians().sin_cos(); [1.82 * a, 0.1 - 2.02 * b, 1.1] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.24, 0.4)]), 0.06));
    o.push(add(l.sphere([0.0, -1.95, 1.2], cfg.pick(0.42, 0.55)), 0.04));
    // the braid floats, too
    let a = l.p(0.0, 1.7, 1.5);
    o.push(add(Sphere(a, 0.65), 0.2));
    let braid = [a, a + v(-0.6, 1.5, 0.7), a + v(0.2, 2.9, 2.2), a + v(-0.8, 3.3, 4.6)];
    o.push(add(gith::cord(cfg, &braid, 0.42), 0.05));
    o.extend(plait(cfg, &braid, v(1.0, 0.0, 0.0), 0.74));
    // two fingers point at the temple
    let h = j.hand[-1.0];
    let to = (l.p(-1.75, -0.5, 0.75) - h).unit();
    let m = basis(to, UP);
    o.push(add(Ellipsoid(h, v(0.8, 0.8, 0.9), m), 0.2));
    for (x, long) in [(-0.45, false), (-0.15, true), (0.3, true), (0.62, false)] {
        let r = cfg.r_feature(0.29);
        let p = h + m * v(0.3 * x, x, 0.6);
        o.push(add(Cone(p, if long { p + to * 1.45 } else { p + to * 0.25 - m.0[0] * 0.7 }, r, r), 0.08));
    }
    o.push(add(Cone(h + m * v(-0.5, 0.0, 0.0), h + m * v(-0.9, 0.5, 1.0), cfg.r_feature(0.3), cfg.r_feature(0.27)), 0.1));
    o
}

/// The cup on her palm, the teapot, the tea between them, and the other things on the ribbon.
fn tea(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let mut o = pose::open_hand(cfg, h, v(0.35, -1.0, 0.1), UP, 1.0, 0.8);
    let k = h + v(0.0, -0.3, 0.3);
    let brim = k + UP * 1.75;
    o.push(add(Cone(k, k + UP * 0.35, 0.65, 0.62), 0.06));
    o.push(add(sculpt::disc(k + UP * 0.2, brim, 0.75, 1.3, 0.12), 0.08));
    o.push(sub(Ellipsoid(brim + UP * 0.1, v(0.95, 0.95, 0.5), rot(0.0, 0.0, 0.0)), 0.05));
    // the pot leans toward the cup
    let d = (brim - POT).with_z(0.0).unit();
    let m = basis(UP + d * 0.5, -d);
    let l = Local(POT, m, 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.85, 1.85, 1.55]), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 1.2), l.dir(0.0, 0.0, 1.0), 1.0, cfg.pick(0.26, 0.4)), 0.06));
    o.push(add(l.ell([0.0, 0.0, 1.35], [0.95, 0.95, 0.45]), 0.05));
    o.push(add(l.sphere([0.0, 0.0, 1.95], cfg.pick(0.36, 0.5)), 0.06));
    let spout = l.p(0.0, -2.75, 1.0);
    o.push(add(curve(&[l.p(0.0, -1.3, -0.4), l.p(0.0, -2.2, -0.1), spout], &[0.62, 0.48, cfg.pick(0.4, 0.5)]), 0.12));
    o.push(add(l.tube(&[[0.0, 1.5, 0.8], [0.0, 2.7, 0.9], [0.0, 2.8, -0.4], [0.0, 1.5, -0.8]], &[cfg.r_haft(0.34)]), 0.1));
    let fall = [spout, spout.lerp(brim, 0.25) + UP * 0.3, spout.lerp(brim, 0.75) + d * 0.2, brim - UP * 0.4];
    o.push(add(curve(&fall, &[cfg.pick(0.4, 0.5)]), 0.06));
    // the ribbon with its passengers
    let r = ribbon();
    o.push(add(curve(&r, &[0.85, cfg.r_haft(0.58), cfg.r_haft(0.52)]), 0.15));
    let along = |t: f64| { let i = (t * (r.len() - 1) as f64) as usize; (r[i], (r[i + 1] - r[i]).unit()) };
    let (p, _) = along(0.36);
    o.push(add(boulder(p + UP * 0.9, v(1.35, 1.15, 1.2), rot(20.0, 10.0, 30.0), 2802), 0.08));
    let (p, t) = along(0.66);
    o.extend(book(cfg, &Local(p + UP * 0.8, basis(v(0.25, 0.1, 1.0), t), 1.0), [1.35, 1.8, 0.75]));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = below(cfg);
    ops.extend(robe(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(tea(cfg, j));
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
        for (a, b) in [(j.hand[-1.0], TEMPLE), (j.hand[1.0], CUP), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
