//! Questing Knight (#1061), Medium, 25 mm base: the end of the quest. It took so long that the beard has reached the belt, but here is the
//! grail at last. A frog lives in it, and does not look as if it meant to move. Behind the knight the phantom steed has put its head out of the
//! mist and is eating the map.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::common::Blade;
use crate::kits::folk::{at, curve, face, grip, lock, Local, Mouth, H};
use crate::kits::harness;
use crate::kits::legends::{eye, floor, horse_head, water};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-3.6, 1.2, 1.9), at(2.4, -1.6, 1.9)];
const HILT: V3 = at(-7.6, -4.4, 17.6);
/// Along the sword, back over the right shoulder.
const EDGE: V3 = v(0.03, 0.52, 0.85);
const STEM: V3 = at(4.6, -7.4, 19.6);

fn joints() -> Joints {
    Pose {
        scale: 1.02,
        pelvis: at(-0.6, 0.8, 15.6),
        pelvis_rot: v(0.0, 0.0, 8.0),
        chest_rot: v(2.0, 0.0, 6.0),
        head_rot: v(14.0, 0.0, 16.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HILT, STEM),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.2, -1.0)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn armor(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, c) = harness::cuirass(cfg, j);
    let (t, belt) = harness::tassets(cfg, j);
    o.extend(t);
    for s in [-1.0, 1.0] {
        o.extend(harness::arm(cfg, j, s, false));
        o.extend(harness::leg(cfg, j, s));
    }
    // satchel on the left hip, a pilgrim's shell on it
    let (p, out) = belt.on(98.0, -0.4, 0.8);
    let m = basis(UP, out);
    o.push(add(Ellipsoid(p, v(1.6, 0.95, 1.7), m), 0.12));
    o.push(add(c.tube(&[[2.6, 1.0, -5.0], [1.0, 2.9, -1.0], [-2.4, 1.4, 3.4], [-2.6, -1.6, 2.6], [0.4, -3.05, -0.6], [2.7, -1.8, -4.0]], &[cfg.pick(0.42, 0.52)]), 0.08));
    for i in 0..5 {
        let a = -0.9 + 0.45 * f64::from(i);
        let q = p + out * 0.75 - UP * 0.6;
        o.push(add(Cone(q, q + m.0[0] * (1.05 * a.sin()) + UP * (1.25 * a.cos()), cfg.r_feature(0.24), cfg.r_feature(0.3)), 0.06));
    }
    // longbow on the back
    o.extend(harness::bow(cfg, c.p(-3.2, 2.9, -8.0), c.p(3.6, 3.0, 8.4), c.dir(0.0, 1.0, 0.0)));
    o
}

/// Helmet with the visor up, the face in it, and twenty years of beard.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.35], [2.4, 2.55, 2.55]), 0.1),
        add(l.cone([0.0, 0.4, -1.4], [0.0, 0.4, -2.6], 1.95, 1.75), 0.3),
        sub(l.ell([0.0, -2.3, -0.7], [1.65, 1.9, 1.95]), 0.12),
    ];
    o.extend(face(cfg, &l, Mouth::Shut, (0.05, -0.12), (0.55, 0.42), 0.0));
    // comb, visor pushed up with its slit, pivots
    o.push(add(l.tube(&[[0.0, -1.9, 2.2], [0.0, 0.2, 3.1], [0.0, 2.6, 1.6]], &[0.35, 0.5, 0.35]), 0.12));
    let arc = |r: f64, y: f64, z: f64| -> Vec<[f64; 3]> { (0..=12).map(|i| { let (s, c) = (-85.0 + 170.0 * f64::from(i) / 12.0).to_radians().sin_cos(); [r * s, y - r * c, z] }).collect() };
    for (z, r, t) in [(1.55, 2.62, 0.55), (2.3, 2.55, 0.55), (3.0, 2.3, 0.5)] {
        let mut a = arc(r, 0.2, z);
        a.iter_mut().for_each(|q| q[2] -= 0.35 * (q[1] + 2.4).max(0.0));
        o.push(add(l.tube(&a, &[t]), 0.12));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 2.45, 0.2, 0.55], 0.6), 0.08));
        // eyebrows and moustache
        o.push(add(l.tube(&[[s * 0.3, -2.15, 0.62], [s * 0.85, -2.2, 0.85], [s * 1.4, -1.75, 0.6]], &[0.26, 0.32, cfg.pick(0.24, 0.4)]), 0.08));
        o.push(add(l.tube(&[[s * 0.15, -2.4, -0.98], [s * 0.85, -2.3, -1.3], [s * 1.35, -1.9, -2.3]], &[0.4, 0.42, cfg.pick(0.27, 0.45)]), 0.1));
    }
    // the beard falls over the gorget and down the breastplate, its end stuck under the belt
    let c = Local(j.chest, j.rc, j.s);
    let p = Local(j.pelvis, j.rp, j.s);
    let end = c.local(p.p(0.2, -3.0, 1.0));
    let chin = c.local(l.p(0.0, -1.7, -1.9));
    let from = |x: f64| [chin[0] + x, chin[1] + 0.4 * x.abs(), chin[2] + 0.25 * x.abs()];
    for x in [-0.95, 0.0, 0.95f64] {
        let mid = [0.6 * x + 0.2, -3.75 + 0.2 * x.abs(), 1.3];
        let low = [0.75 * x + 0.1, -3.5 + 0.15 * x.abs(), -1.9];
        o.extend(lock(cfg, &c, &[from(x), mid, low, [end[0] + 0.3 * x, end[1], end[2]]], [1.0, 0.0, 0.0], 0.75, 4, (0.5, 0.36), 0.14));
    }
    o.push(add(c.ell([0.15, -3.0, 1.6], [1.3, 1.0, 2.2]), 0.3));
    o
}

fn sword(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = EDGE.unit();
    let mut o = harness::sword(cfg, h, d, v(0.0, 0.85, -0.52), 1.9, [14.0, 1.15], 2.6);
    // a sun on the guard
    let g = h + d * 1.9;
    let n = v(0.0, 0.85, -0.52).perp(d).unit();
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(g + n * (0.35 * s), 0.75), 0.06));
    }
    o.extend(grip(cfg, h, d, (j.elbow[-1.0] - h).perp(d).unit(), cfg.r_haft(0.44), 1.05, 1.0));
    o
}

/// The grail, and its tenant.
fn grail(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let r = cfg.r_haft(0.5);
    let cup = h + UP * 1.7;
    let mut o = vec![
        add(Cone(h - UP * 1.7, cup, r, r), 0.05),
        add(sculpt::disc(h - UP * 2.2, h - UP * 1.6, 1.6, 1.1, 0.15), 0.12),
        add(sculpt::disc(cup - UP * 0.2, cup + UP * 2.7, 1.1, 2.3, 0.3), 0.15),
        add(Ring(cup + UP * 2.6, UP, 2.2, cfg.pick(0.32, 0.45)), 0.06),
        sub(sculpt::disc(cup + UP * 1.5, cup + UP * 3.4, 1.5, 1.85, 0.1), 0.08),
    ];
    for i in 0..cfg.choose(8, 6) {
        let (s, c) = (TAU * f64::from(i) / f64::from(cfg.choose(8, 6))).sin_cos();
        o.push(add(Sphere(cup + v(s, c, 0.0) * 1.72 + UP * 1.25, cfg.pick(0.34, 0.46)), 0.06)); // stones
    }
    let out = (j.elbow[1.0] - h).perp(UP).unit();
    o.extend(grip(cfg, h, UP, out, r, 1.02, 1.0));
    // the frog looks at the knight
    let to = (j.head - cup).with_z(0.0).unit();
    let l = Local(cup + UP * 2.4, rot(0.0, 0.0, to[0].atan2(-to[1]).to_degrees()), 1.0);
    o.push(add(l.ell_r([0.0, 0.25, 0.1], [1.5, 1.6, 1.25], rot(-20.0, 0.0, 0.0)), 0.1));
    o.push(add(l.ell([0.0, -0.75, 0.95], [1.25, 1.0, 0.72]), 0.2));
    o.push(sub(l.tube(&[[-1.2, -0.9, 0.95], [-0.6, -1.6, 0.78], [0.6, -1.6, 0.78], [1.2, -0.9, 0.95]], &[cfg.pick(0.12, 0.2)]), 0.04));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [s * 0.72, -0.65, 1.55], 0.5, [s * 0.35, -1.0, 0.1], [0.55, 0.3]));
        // forefeet over the rim
        o.push(add(l.tube(&[[s * 1.1, -0.4, 0.4], [s * 1.45, -1.4, 0.7], [s * 1.2, -2.15, 0.35]], &[0.45, 0.4, 0.45]), 0.1));
    }
    o
}

/// The steed, head and neck out of the mist, and what is left of the map, from the satchel to its mouth.
fn steed(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(at(6.4, 5.8, 13.4), rot(18.0, 0.0, 4.0), 0.72);
    let mut o = vec![add(curve(&[at(2.4, 8.0, -0.2), at(4.8, 7.9, 4.0), at(6.0, 7.4, 9.0), l.p(0.0, 1.0, -0.4)], &[3.0, 2.3, 1.9, 1.6]), 0.6)];
    o.extend(horse_head(cfg, &l, 0.9, [1.0, -0.6, 0.0]));
    // mane like smoke
    for i in 0..6 {
        let t = f64::from(i) / 5.0;
        let q = l.p(0.0, 1.0, 1.6).lerp(at(4.2, 8.8, 4.0), t);
        o.push(add(curve(&[q, q + v(-0.5, 1.0, 0.9), q + v(-0.9, 1.2, 2.4)], &[0.85, 0.7, cfg.pick(0.35, 0.5)]), 0.2));
    }
    // wisps from the ground
    for (x, y, h) in [(-1.6, 9.8, 3.4), (8.6, 5.6, 3.8), (-3.8, 8.6, 2.6)] {
        o.push(crate::kits::folk::tongue(cfg, at(x, y, 0.3), v(0.7, 0.2, 0.0), h, 0.9));
    }
    let bag = Local(j.pelvis, j.rp, j.s).p(3.9, 0.1, 0.2);
    let mouth = l.p(0.0, -6.0, -2.0);
    let mid = bag.lerp(mouth, 0.5) - UP * 0.9;
    let n = (mouth - bag).cross(UP).cross(mouth - bag).unit();
    o.push(add(Blade::new(&[bag, mid, mouth, mouth + (mouth - mid).unit() * 0.8], &[1.1, 1.5, 1.35, 1.2], cfg.pick(0.75, 1.0), n), 0.08));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = vec![floor(DIAM, water(6101, vec![[4.6, 8.8, 5.0], [-3.6, 1.2, 3.5]]))];
    ops.extend(armor(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(sword(cfg, j));
    ops.extend(grail(cfg, j));
    ops.extend(steed(cfg, j));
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
        for (a, b) in [(j.hand[-1.0], HILT), (j.hand[1.0], STEM), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // the blade passes beside the helmet
        let (d, q) = (EDGE.unit(), j.head - HILT);
        assert!((q - d * q.dot(d)).len() > 2.6 * j.hs + 1.2, "sword in the helmet");
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }

}
