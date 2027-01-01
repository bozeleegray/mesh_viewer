//! Performer Legend (#1069), Medium, 25 mm base: she has sung before kings. Tonight she conducts three frogs with her jeweled baton, and
//! they have never been so good.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::courtly::Sheet;
use crate::kits::cult;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{at, curve, grip, Local, H};
use crate::kits::forest_folk::frog;
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::troupe::{boards, studs};
use crate::sdf::{add, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
/// Height of the podium.
const STEP: f64 = 1.5;
const RIGHT: V3 = at(-5.9, -1.6, 24.6);
const LEFT: V3 = at(6.6, -2.6, 20.4);
const FEET: [V3; 2] = [at(-1.8, 3.0, STEP + 1.4), at(1.9, 2.2, STEP + 1.4)];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 2.8, STEP + 14.4),
        pelvis_rot: v(0.0, -3.0, 0.0),
        chest_rot: v(2.0, 6.0, -6.0),
        head_rot: v(12.0, 0.0, 8.0),
        head_scale: 1.16,
        span_mul: 0.92,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, LEFT),
        elbow_pole: Sides(v(-1.0, 0.2, -0.5), v(0.8, 0.3, -0.9)),
        ..Pose::default()
    }
    .solve()
}

/// Gown with stars, a sash, sleeves open at the elbow, a standing collar like a fan.
fn gown(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let g = cult::robe(j, H + STEP - 0.2, 0.0, [6.3, 5.6], 9.0);
    let (z0, z1) = (g.rows[0][0], -1.5);
    let mut o = vec![cult::hem(cfg, &g)];
    let mut stars = Vec::new();
    for (row, z) in linspace(z0 + 2.0, z1, 5).enumerate() {
        for i in 0..9 {
            stars.push((40.0 * f64::from(i) + 20.0 * (row % 2) as f64, z, 0.42 - 0.02 * row as f64));
        }
    }
    o.extend(studs(cfg, &g, &stars));
    for z in [1.5, 2.2] {
        o.push(add(g.band(-180.0, 180.0, z, 0.1, cfg.pick(0.45, 0.54)), 0.08));
    }
    let b = g.on(0.0, 1.85, 0.4).0;
    o.push(add(Ellipsoid(b, v(1.0, 0.6, 1.0), rot(0.0, 45.0, 0.0)), 0.05));
    o.push(add(g, 0.25));
    o.extend(pose::torso(j, -0.3, 0.94));
    for s in [-1.0, 1.0] {
        o.extend(cult::sleeve(cfg, j, s, 0.28));
    }
    // the collar: from the nape over the shoulders, its edge set with pearls
    let mut p = Vec::new();
    let c = j.neck - UP * 0.4;
    let edge = |a: f64, t: f64| {
        let (s, k) = a.to_radians().sin_cos();
        let r = 2.0 + 2.9 * t + 0.25 * t * (a.to_radians() * 12.0).cos();
        c + v(r * s, 0.35 + r * k, 6.6 * t * (0.62 + 0.38 * k.max(0.0)))
    };
    for a in linspace(-102.0, 102.0, 110) {
        p.extend(linspace(0.0, 1.0, 60).map(|t| edge(a, t)));
    }
    o.push(add(Sheet::new(p, cfg.pick(0.95, 1.2)), 0.2));
    for a in linspace(-100.0, 100.0, cfg.choose(15, 11)) {
        o.push(add(Sphere(edge(a, 1.0), cfg.pick(0.62, 0.72)), 0.05));
    }
    // three strings of pearls
    let l = Local(j.chest, j.rc, S);
    for (w, z) in [(1.5, 1.7), (1.9, 0.7)] {
        let q = curve(&[l.p(-w, -1.7, 2.6), l.p(-0.5 * w, -2.75, z + 0.4), l.p(0.0, -2.95, z), l.p(0.5 * w, -2.75, z + 0.4), l.p(w, -1.7, 2.6)], &[cfg.pick(0.34, 0.46)]);
        o.push(add(q, 0.06));
    }
    o
}

/// Eyes shut for the high note, hair piled up in three storeys with a star on top.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, 0.97 * j.hs);
    let w = Woman {
        look: (0.05, -0.14),
        brows: [0.3, 0.3],
        nose: (0.5, 0.23),
        broad: 1.02,
        mouth: [[-0.55, -1.92, -1.24], [-0.2, -2.16, -1.4], [0.2, -2.16, -1.4], [0.55, -1.92, -1.24]],
    };
    let mut o = woman(cfg, &l, &w);
    o.push(add(l.ell([0.0, 0.6, 0.4], [1.98, 2.0, 2.1]), 0.12));
    for (z, r, n, b) in [(1.5, 1.6, 9, 0.85), (2.75, 1.25, 7, 0.8), (3.85, 0.8, 5, 0.72)] {
        o.push(add(l.sphere([0.0, 0.5, z], r), 0.1));
        for i in 0..n {
            let (s, c) = (TAU * (f64::from(i) + 0.5) / f64::from(n)).sin_cos();
            let m = rot(0.0, 0.0, 360.0 * (f64::from(i) + 0.5) / f64::from(n));
            o.push(add(l.ell_r([r * s, 0.5 - r * c, z], [0.8 * b, 0.7 * b, b], m * rot(0.0, 24.0, 0.0)), 0.06));
        }
    }
    for s in [-1.0, 1.0] {
        // ringlets beside the neck, earrings
        o.push(add(l.tube(&[[1.75 * s, 0.4, -0.2], [2.05 * s, 0.6, -1.2], [1.8 * s, 0.7, -2.2], [2.1 * s, 0.6, -3.0]], &[0.55, 0.48, 0.5, cfg.pick(0.36, 0.48)]), 0.1));
        o.push(add(l.cone([1.8 * s, -0.4, -0.7], [1.85 * s, -0.5, -1.5], 0.28, 0.42), 0.05));
    }
    o.extend(crate::kits::pixie::star(cfg, l.p(0.0, 0.4, 5.3), 1.35));
    o
}

/// The baton: rings on the shaft, a cut jewel in claws at its end.
fn baton(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(-0.12, -0.3, 1.0).unit();
    let r = cfg.r_haft(0.46);
    let e = h + d * 7.4;
    let mut o = vec![add(Cone(h - d * 2.4, e, 1.2 * r, r), 0.05), add(Sphere(h - d * 2.6, 0.85), 0.06)];
    for t in [1.6, 3.6, 5.6] {
        o.push(add(Ring(h + d * t, d, 1.1 * r, cfg.pick(0.32, 0.44)), 0.05));
    }
    o.extend(grip(cfg, h, d, v(-1.0, 0.3, 0.0), 1.1 * r, 0.9, 1.0));
    o.push(add(sculpt::brilliant(e + d * 1.3, crate::geom::basis(d, v(0.0, -1.0, 0.0)), 1.75, 8), 0.03));
    let m = crate::geom::basis(d, v(1.0, 0.0, 0.0));
    for i in 0..4 {
        let (s, c) = (TAU * f64::from(i) / 4.0).sin_cos();
        let x = m.0[0] * c + m.0[1] * s;
        o.push(add(curve(&[e - d * 0.4, e + x * 1.25 + d * 0.3, e + x * 1.65 + d * 1.5], &[cfg.tip(0.42), cfg.tip(0.36), cfg.pick(0.32, 0.48)]), 0.06));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = vec![floor(DIAM, boards(6902, 3.2))];
    let c = at(0.0, 2.6, 0.0);
    o.push(add(disc(c - UP * 0.4, c + UP * STEP, 8.4, 8.1, 0.25), 0.05));
    o.push(add(Ring(c + UP * (STEP - 0.35), UP, 8.05, cfg.pick(0.36, 0.48)), 0.06));
    o.extend(gown(cfg, &j));
    o.extend(head(cfg, &j));
    o.extend(baton(cfg, &j));
    // the left hand asks the middle frog for a little more
    let h = j.hand[1.0];
    o.extend(crate::kits::arctic::hand(cfg, h, v(0.35, -0.75, 0.6), v(-0.1, 0.5, 0.8), 0.95, true, [(8.0, 1.0), (22.0, 1.0), (28.0, 1.0), (10.0, 1.0)], 0.0));
    o.push(add(Ellipsoid(j.wrist[1.0].lerp(h, 0.5), V3::splat(0.6), crate::geom::M3::ID), 0.2));
    // the choir, each on a book of its own
    for (x, y, a, s) in [(-6.6, -6.6, 122.0, 1.0), (0.0, -8.6, 180.0, 1.12), (6.6, -6.6, -122.0, 0.94)] {
        let l = Local(at(x, y, 0.9), rot(0.0, 0.0, a), 1.0);
        o.extend(crate::kits::folk::book(cfg, &l, [1.75, 2.0, 0.65]));
        o.extend(frog(cfg, &Local(at(x, y, 1.4), l.r, s)));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", joints().crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], RIGHT), (j.hand[1.0], LEFT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}
