//! Cynocephalus (#2639), Medium, 25 mm base: the dog-headed people of Ctesias, Pliny and the medieval travel books. This one,
//! in gown and square cap, lectures that it is no dog. Behind its back it hides a bone, its tail wags out of the gown, and a
//! small dog has seen the bone. The audience is one cat, which has a question.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::sculpt::{courses, disc, finish, ground, vine};
use crate::sdf::{add, sub, Cone, Ellipsoid, Local, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Middle of the head over the base top, and where the face looks: at the cat's side of the room, nose in the air.
const HEAD: V3 = v(0.0, -0.5, 20.3);
const FACE: V3 = v(-0.15, -0.96, 0.2);
/// The hands: one lectures, one is behind the back with the bone.
const LECTURE: V3 = v(-6.4, -4.6, 19.4);
const BONE: V3 = v(1.6, 5.4, 10.8);
/// Top of the cap over the base top.
const TOP: f64 = 24.4;

/// Radius of the gown at a height.
fn gown_r(z: f64) -> f64 {
    5.0 - 0.127 * (z - 0.5)
}

/// Line through points given in a local frame.
fn line(l: &Local, q: &[V3], r: &[f64]) -> crate::sdf::Tube {
    vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r)
}

/// Long gown with folds and a facing down the front, girdle with a purse, shoulder cape, shoes.
fn gown(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(p(1.9 * s, -4.9, 0.9), v(1.1, 1.8, 0.85), rot(0.0, 0.0, 12.0 * s)), 0.1));
    }
    o.push(add(disc(p(0.0, 0.0, 0.3), p(0.0, 0.0, 15.5), gown_r(0.3), gown_r(15.5), 0.4), 0.1));
    let on = |a: f64, z: f64| p((gown_r(z) + 0.05) * a.sin(), -(gown_r(z) + 0.05) * a.cos(), z);
    // folds, not where the facing runs down the front
    let w = cfg.pick(0.32, 0.38);
    for i in 0..11 {
        let i = f64::from(i);
        let a = (40.0 + 28.0 * i).to_radians();
        let top = 7.6 + 0.9 * (2.3 * i).sin();
        o.push(sub(vine(&[on(a, 0.8), on(a + 0.05, 4.0), on(a, top)], &[w, w, 0.14]), 0.25));
    }
    for s in [-1.0, 1.0] {
        o.push(add(vine(&[on(0.2 * s, 1.0), on(0.17 * s, 7.0), on(0.2 * s, 13.0)], &[0.42]), 0.1));
    }
    o.push(add(Ring(p(0.0, 0.0, 9.5), UP, gown_r(9.5), 0.45), 0.08));
    o.push(add(Cone(p(-2.7, -3.0, 9.4), p(-2.7, -3.15, 8.4), 0.45, 0.5), 0.08));
    o.push(add(Ellipsoid(p(-2.7, -3.2, 7.5), v(1.05, 0.85, 1.2), M3::ID), 0.12));
    // cape with a rolled edge
    o.push(add(Ellipsoid(p(0.0, 0.0, 14.8), v(4.1, 2.9, 2.3), M3::ID), 0.6));
    o.push(add(Ring(p(0.0, 0.0, 12.9), UP, 3.45, 0.6), 0.2));
    // neck and, all the same, a dog collar with its tag
    o.push(add(Cone(p(0.0, 0.0, 15.5), p(0.0, -0.3, 18.6), 1.75, 1.6), 0.3));
    o.push(add(Ring(p(0.0, -0.1, 17.2), UP, 1.75, 0.5), 0.06));
    o.push(add(Ellipsoid(p(0.0, -2.45, 16.3), v(0.8, 0.4, 0.8), M3::ID), 0.04));
}

/// Dignified hound: x to its left, y toward the crown, z forward. The eyes slide toward the hidden bone.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + HEAD, r: basis(FACE, UP), s: 1.0 };
    o.push(add(l.ball(V3::default(), v(2.5, 2.4, 2.6)), 0.3));
    o.push(add(l.cone(v(0.0, -0.5, 1.6), v(0.0, -0.7, 4.6), 1.5, 0.95), 0.4));
    o.push(add(l.ball(v(0.0, 0.05, 5.3), v(0.75, 0.55, 0.5)), 0.05));
    // smug mouth, and the groove under the nose
    let w = cfg.pick(0.2, 0.26);
    for s in [-1.0, 1.0] {
        let mouth = [v(0.0, -1.1, 5.46), v(0.81 * s, -1.19, 4.7), v(1.05 * s, -1.25, 3.4), v(1.45 * s, -0.85, 2.3)];
        o.push(sub(line(&l, &mouth, &[w]), 0.03));
        let c = v(1.15 * s, 0.7, 1.85);
        o.push(sub(l.sphere(c, 0.82), 0.12));
        o.push(add(l.sphere(c, 0.7), 0.03));
        let look = v(0.55, -0.08, 0.83).unit();
        o.push(sub(l.sphere(c + look * 0.75, cfg.pick(0.28, 0.34)), 0.02));
        // upper lid, half shut
        o.push(add(l.ball(c + v(0.0, 0.64, 0.02), v(0.9, 0.42, 0.78)), 0.05));
    }
    o.push(sub(line(&l, &[v(0.0, -0.4, 5.55), v(0.0, -1.1, 5.46)], &[0.8 * w]), 0.03));
    // one brow raised
    for brow in [[v(0.4, 1.75, 1.75), v(1.2, 1.95, 1.05), v(1.9, 1.5, 0.75)], [v(-0.4, 1.5, 1.95), v(-1.1, 1.65, 1.5), v(-1.9, 1.2, 1.05)]] {
        o.push(add(line(&l, &brow, &[0.32, 0.4, 0.32]), 0.1));
    }
    // hanging ears
    for s in [-1.0, 1.0] {
        o.push(add(l.ball(v(2.35 * s, 1.0, -0.1), v(1.0, 0.8, 1.1)), 0.3));
        o.push(add(l.ell(v(3.05 * s, -0.9, 0.0), v(0.6, 2.3, 1.35), rot(0.0, 0.0, 6.0 * s)), 0.2));
    }
}

/// Square cap on the back of the head; the tassel hangs over its left corner.
fn cap(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + HEAD, r: basis(FACE, UP), s: 1.0 };
    o.push(add(disc(l.p(v(0.0, 1.5, -0.8)), l.p(v(0.0, 3.1, -1.1)), 2.05, 2.1, 0.2), 0.06));
    o.push(add(l.cuboid(v(0.0, 3.25, -1.1), v(2.7, 0.42, 2.7), 0.2, rot(0.0, 45.0, 0.0)), 0.06));
    o.push(add(l.sphere(v(0.0, 3.65, -1.1), 0.45), 0.05));
    let r = cfg.r_haft(0.4);
    let cord = [v(0.0, 3.65, -1.1), v(2.2, 3.7, -1.1), v(3.75, 3.5, -1.1), v(4.15, 2.3, -1.1), v(4.1, 1.0, -1.1)];
    o.push(add(line(&l, &cord, &[r]), 0.05));
    o.push(add(l.cone(v(4.1, 1.2, -1.1), v(4.1, -0.5, -1.1), 0.55, 0.8), 0.06));
}

/// The right arm, sleeve falling back, one finger raised.
fn lecturing_arm(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let (elbow, hand) = (at + v(-6.6, -2.6, 13.6), at + LECTURE);
    o.push(add(Cone(at + v(-3.1, -0.3, 15.0), elbow, 1.6, 1.4), 0.4));
    let cuff = elbow.lerp(hand, 0.5);
    let up = (hand - elbow).unit();
    o.push(add(Cone(elbow, cuff, 1.4, 1.7), 0.25));
    o.push(add(Cone(elbow, at + v(-7.1, -2.2, 10.9), 1.3, 0.75), 0.4));
    o.push(add(Ring(cuff + up * 1.1, up, 1.45, 0.45), 0.1));
    o.push(sub(Sphere(cuff + up * 1.7, 1.15), 0.1));
    o.push(add(Cone(cuff, hand, 0.8, 0.75), 0.1));
    // palm to the front: x toward the thumb, y back, z along the hand
    let l = Local { c: hand, r: rot(0.0, 0.0, -10.0), s: 1.0 };
    o.push(add(l.ball(v(-0.1, 0.0, 0.2), v(1.15, 0.7, 1.15)), 0.2));
    let r = cfg.r_haft(0.46);
    o.push(add(line(&l, &[v(0.6, 0.0, 0.7), v(0.65, -0.05, 2.1), v(0.6, -0.1, 3.4)], &[0.52, r, r]), 0.08));
    for x in [0.0, -0.5, -0.98] {
        o.push(add(line(&l, &[v(x, 0.0, 0.9), v(x, -0.65, 1.25), v(x, -0.85, 0.55)], &[0.42, 0.4, 0.36]), 0.03));
    }
    o.push(add(line(&l, &[v(0.8, -0.1, -0.3), v(0.75, -0.95, 0.15), v(0.05, -1.2, 0.4)], &[0.45, 0.42, 0.38]), 0.04));
}

/// The left arm behind the back, and the bone in its hand.
fn hidden_bone(o: &mut Vec<Op>, at: V3) {
    let (elbow, hand) = (at + v(6.0, 2.6, 11.4), at + BONE);
    o.push(add(Cone(at + v(3.1, 0.1, 15.0), elbow, 1.6, 1.4), 0.4));
    let cuff = elbow.lerp(hand, 0.55);
    let dir = (hand - elbow).unit();
    o.push(add(Cone(elbow, cuff, 1.4, 1.5), 0.25));
    o.push(add(Ring(cuff + dir * 0.5, dir, 1.2, 0.42), 0.08));
    o.push(add(Cone(cuff, hand, 0.85, 0.85), 0.1));
    o.push(add(Sphere(hand, 1.05), 0.2));
    let l = Local { c: hand, r: basis(v(-0.35, 0.2, 0.91), v(0.0, 1.0, 0.0)), s: 1.0 };
    o.push(add(l.cone(v(0.0, 0.35, -2.7), v(0.0, 0.35, 2.7), 0.72, 0.72), 0.06));
    for z in [-3.0, 3.0] {
        for x in [-0.68, 0.68] {
            o.push(add(l.sphere(v(x, 0.35, z), 0.92), 0.15));
        }
    }
    for z in [-0.75, 0.0, 0.75] {
        o.push(add(line(&l, &[v(1.0, 0.0, z), v(0.7, 1.2, z), v(-0.5, 1.3, z)], &[0.42, 0.42, 0.38]), 0.05));
    }
}

/// The tail, out of a slit in the gown, high and wagging.
fn tail(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let q = [v(-0.8, 3.4, 6.6), v(-2.0, 5.9, 5.8), v(-3.7, 7.4, 7.4), v(-3.9, 8.0, 10.6)];
    o.push(add(vine(&q.map(|q| at + q), &[0.85, 0.95, 1.15, cfg.tip(0.3)]), 0.15));
    // feathering underneath
    for (a, b) in [(v(-2.9, 6.8, 6.4), v(-3.7, 8.4, 5.5)), (v(-3.7, 7.4, 7.5), v(-4.9, 8.6, 7.4)), (v(-3.8, 7.7, 8.8), v(-4.8, 8.7, 9.5))] {
        o.push(add(Cone(at + a, at + b, 0.75, cfg.tip(0.3)), 0.25));
    }
}

/// A small dog behind it, nose up to the bone.
fn dog(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + v(3.7, 7.6, 0.4), r: rot(0.0, 0.0, -20.0), s: 1.0 };
    o.push(add(l.ball(v(0.0, 0.8, 1.2), v(1.6, 1.6, 1.35)), 0.15));
    o.push(add(l.cone(v(0.0, 0.5, 1.4), v(0.0, -0.5, 3.2), 1.35, 1.0), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone(v(0.6 * s, -0.8, 2.6), v(0.65 * s, -1.2, 0.1), 0.5, 0.48), 0.1));
        o.push(add(l.ball(v(1.15 * s, -0.3, 0.2), v(0.5, 0.95, 0.45)), 0.1));
        o.push(add(l.cone(v(0.75 * s, -0.4, 5.1), v(1.35 * s, 0.4, 4.6), 0.5, 0.42), 0.08));
    }
    o.push(add(l.ball(v(0.0, -0.7, 4.4), v(1.15, 1.15, 1.15)), 0.2));
    o.push(add(l.cone(v(0.0, -1.2, 4.7), v(0.0, -2.1, 5.4), 0.72, 0.48), 0.12));
    o.push(add(l.sphere(v(0.0, -2.35, 5.75), 0.36), 0.03));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere(v(0.55 * s, -1.2, 5.35), cfg.pick(0.24, 0.3)), 0.02));
    }
    o.push(add(line(&l, &[v(0.0, 2.1, 0.7), v(1.3, 2.2, 0.6), v(2.1, 1.2, 0.9)], &[0.55, 0.5, cfg.r_haft(0.45)]), 0.1));
}

/// The cat sits with its back to the viewer and raises a paw.
fn cat(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + v(-5.0, -6.5, 0.4), r: rot(0.0, 0.0, 142.0), s: 1.0 };
    o.push(add(l.ball(v(0.0, 0.8, 1.2), v(1.55, 1.6, 1.4)), 0.15));
    o.push(add(l.cone(v(0.0, 0.5, 1.5), v(0.0, -0.3, 3.3), 1.3, 0.85), 0.3));
    o.push(add(l.ball(v(0.0, -0.5, 4.4), v(1.15, 1.05, 1.0)), 0.12));
    o.push(add(l.ball(v(0.0, -1.3, 4.3), v(0.55, 0.5, 0.42)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone(v(0.62 * s, -0.4, 4.9), v(0.9 * s, -0.3, 6.1), 0.55, cfg.tip(0.2)), 0.08));
        o.push(add(l.ball(v(1.1 * s, -0.3, 0.2), v(0.5, 0.95, 0.45)), 0.1));
        o.push(sub(l.sphere(v(0.48 * s, -1.35, 4.75), cfg.pick(0.22, 0.28)), 0.02));
    }
    o.push(add(l.cone(v(-0.55, -0.7, 2.7), v(-0.6, -1.1, 0.1), 0.48, 0.46), 0.1));
    let r = cfg.r_haft(0.45);
    o.push(add(line(&l, &[v(0.6, -0.5, 2.8), v(1.7, -0.9, 3.4), v(2.0, -0.9, 5.6)], &[0.55, r, r]), 0.1));
    o.push(add(l.sphere(v(2.0, -0.9, 5.8), 0.6), 0.1));
    o.push(add(line(&l, &[v(0.0, 2.1, 0.5), v(-1.7, 2.0, 0.45), v(-2.3, 0.3, 0.4), v(-1.7, -1.1, 0.4)], &[0.55, r]), 0.1));
}

/// Reading desk with the open book; its front has a paw print carved on it.
fn lectern(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let c = at + v(6.2, -5.5, 0.0);
    let away = v(0.75, -0.66, 0.0).unit();
    o.push(add(disc(c + UP * 0.1, c + UP * 1.1, 2.0, 1.4, 0.25), 0.08));
    o.push(add(Cone(c + UP * 0.8, c + UP * 9.6, 0.75, 0.65), 0.2));
    for z in [2.4, 7.6] {
        o.push(add(Ring(c + UP * z, UP, 0.65, 0.42), 0.1));
    }
    // x along the desk, y up the slope, z out of it, toward the reader
    let l = Local { c: c + UP * 9.9, r: basis(UP * 0.86 - away * 0.5, away), s: 1.0 };
    o.push(add(l.cuboid(V3::default(), v(2.6, 1.95, 0.42), 0.12, M3::ID), 0.12));
    o.push(add(l.cone(v(-2.3, -1.85, 0.5), v(2.3, -1.85, 0.5), 0.42, 0.42), 0.05));
    let w = cfg.pick(0.13, 0.18);
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid(v(1.1 * s, 0.1, 0.68), v(1.12, 1.5, 0.35), 0.1, rot(0.0, 7.0 * s, 0.0)), 0.03));
        for i in 0..cfg.choose(4, 3) {
            let y = 1.1 - cfg.pick(0.6, 0.85) * f64::from(i);
            o.push(sub(l.cone(v(0.45 * s, y, 1.12), v(1.8 * s, y, 0.96), w, w), 0.02));
        }
    }
    o.push(add(l.ball(v(0.0, -0.75, -0.42), v(0.62, 0.48, 0.3)), 0.03));
    for (x, y) in [(-0.95, 0.0), (-0.36, 0.45), (0.36, 0.45), (0.95, 0.0)] {
        o.push(add(l.ball(v(x, y, -0.42), v(0.3, 0.36, 0.28)), 0.03));
    }
}

/// Two books, the upper one chewed, and a ball that has nothing to do with anybody here.
fn clutter(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let w = cfg.pick(0.2, 0.26);
    for (i, turn) in [(0.0, 65.0), (1.0, 88.0)] {
        let l = Local { c: at + v(8.4, 1.8, 0.95 + 1.45 * i), r: rot(0.0, 0.0, turn), s: 1.0 - 0.08 * i };
        // pages between the boards, round spine
        o.push(add(l.cuboid(V3::default(), v(2.1, 1.4, 0.6), 0.08, M3::ID), 0.02));
        for z in [-0.6, 0.6] {
            o.push(add(l.cuboid(v(0.0, 0.0, z), v(2.3, 1.6, 0.26), 0.08, M3::ID), 0.02));
        }
        o.push(add(l.cone(v(-2.0, 1.45, 0.0), v(2.0, 1.45, 0.0), 0.72, 0.72), 0.05));
        for x in [-1.1, 1.1] {
            o.push(sub(l.cone(v(x, 2.2, -0.5), v(x, 2.2, 0.5), w, w), 0.04));
        }
        if i > 0.0 {
            for (x, y) in [(2.3, -1.5), (1.5, -1.75), (2.45, -0.7)] {
                o.push(sub(l.cone(v(x, y, -0.35), v(x, y, 1.5), 0.55, 0.6), 0.04));
            }
        }
    }
    let c = at + v(-8.6, 2.2, 1.5);
    o.push(add(Sphere(c, 1.4), 0.08));
    for s in [-1.0, 1.0] {
        o.push(sub(Ring(c + v(1.0, -0.4, 0.3).unit() * (0.75 * s), v(1.0, -0.4, 0.3).unit(), 1.2, w), 0.04));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    // stone floor of the lecture hall
    let mut o = vec![ground(h, r_top, 0.8, |x, y| 0.45 + 0.8 * courses(x, y, 3.8, 4.6))];
    gown(&mut o, at, cfg);
    head(&mut o, at, cfg);
    cap(&mut o, at, cfg);
    lecturing_arm(&mut o, at, cfg);
    hidden_bone(&mut o, at);
    tail(&mut o, at, cfg);
    dog(&mut o, at, cfg);
    cat(&mut o, at, cfg);
    lectern(&mut o, at, cfg);
    clutter(&mut o, at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.0, 0.05), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
