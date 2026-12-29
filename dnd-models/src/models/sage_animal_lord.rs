//! Sage Animal Lord (#1044), Medium, 25 mm base: the owl among the lords of the beasts. An owl in a robe of feathers, with spectacles, lectures from
//! an open book, a finger raised. His pupils are four mice. They sit in the front row and trust that the lesson is not about them.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::animal_lord::{cord, glory, neck};
use crate::kits::avian::feather;
use crate::kits::folk::{at, mouse, wide_sleeve_on, Gown, Local, H};
use crate::kits::legends::{blades, eye, floor, shingles, soil, toes};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.96;
const RAISED: V3 = at(-6.6, -3.8, 24.6);
const BOOK: V3 = at(3.4, -5.6, 17.6);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.2, 14.8),
        chest_rot: v(4.0, 0.0, 0.0),
        head_rot: v(8.0, 0.0, -10.0),
        head_scale: 1.2,
        ankle: Sides(at(-2.0, 0.6, 1.4), at(2.0, 0.6, 1.4)),
        hand: Sides(RAISED, BOOK),
        elbow_pole: Sides(v(-1.0, 0.2, -0.6), v(1.0, 0.3, -0.7)),
        ..Pose::default()
    }
    .solve()
}

fn robe() -> Gown<impl Fn(f64, f64) -> f64> {
    Gown {
        rows: vec![[0.7, 5.6, 5.0, 0.0, 0.8], [4.0, 4.7, 4.1, 0.0, 0.9], [10.0, 3.7, 3.0, 0.0, 1.1], [15.0, 3.2, 2.4, 0.0, 1.2], [18.0, 3.3, 2.4, 0.0, 1.1]],
        folds: |a: f64, z: f64| 0.34 * ((15.0 - z) / 14.0).clamp(0.0, 1.0) * (9.0 * a).cos(),
        frame: Local(at(0.0, 0.0, 0.0), M3::ID, 1.0),
    }
}

/// The robe with its girdle and stole, the feet under its hem, and the folded wings down the back.
fn dress(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let g = robe();
    let mut o = Vec::new();
    // two bands of a stole down the front, with a star at the end of each
    for s in [-1.0, 1.0] {
        let line = g.line(&[(13.0 * s, 17.6), (14.0 * s, 13.0), (15.0 * s, 8.0), (16.0 * s, 4.0)], 0.12);
        for w in [-0.75, 0.75] {
            let q: Vec<V3> = line.iter().map(|&p| p + v(w, 0.0, 0.0)).collect();
            o.push(cord(cfg, &q, 0.34));
        }
        let (p, n) = g.on(16.0 * s, 5.4, 0.1);
        for k in 0..3 {
            let d = basis(n, UP) * (rot(0.0, 0.0, 60.0 * f64::from(k)) * v(0.0, 0.7, 0.0));
            o.push(add(Cone(p - d, p + d, cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.05));
        }
    }
    o.push(add(g.band(-180.0, 180.0, 14.6, 0.15, cfg.pick(0.5, 0.6)), 0.08));
    let (a, b) = (g.on(4.0, 14.5, 0.4).0, g.on(-3.0, 8.4, 0.35).0);
    o.push(cord(cfg, &[a, a.lerp(b, 0.5), b], 0.42));
    o.push(add(Cone(b + UP * 0.3, b - UP * 1.4, 0.5, 0.75), 0.05));
    // flight feathers of the folded wings, the outer ones shorter
    for (i, x) in [-3.4, -2.3, -1.15, 0.0, 1.15, 2.3, 3.4].into_iter().enumerate() {
        let far = (i as f64 - 3.0).abs();
        let (p, q) = (at(0.75 * x, 3.5 - 0.09 * x * x, 21.0), at(1.05 * x, 4.9 - 0.12 * x * x, 5.4 + 1.5 * far));
        let n = v(0.22 * x, 1.0, 0.1).unit();
        feather(cfg, &mut o, p + n * (0.12 * (3.0 - far)), q - p, (q - p).len(), 0.95, n, cfg.pick(0.8, 1.1), 0.12);
    }
    for s in [-1.0, 1.0] {
        let c = at(1.7 * s, -4.1, 1.1);
        o.push(add(Cone(c + v(0.0, 2.4, 0.6), c, 0.9, 0.75), 0.2));
        toes(cfg, &mut o, c, v(0.2 * s, -1.0, 0.0), &[-34.0, 0.0, 34.0], 1.7, 0.5, 1.0);
    }
    // mantle of feathers
    let (c, r) = (j.chest + j.rc * v(0.0, 0.5, 1.0), v(4.7, 2.7, 3.2));
    o.push(add(Ellipsoid(c, r, j.rc), 0.4));
    o.extend(shingles(cfg, (c, r + v(0.05, 0.05, 0.05), j.rc), (0.72, 1.2), 2301, |p| p[2] > c[2] - 1.7));
    o.insert(0, add(g, 0.0));
    o
}

/// Round head with a mask of rays about each eye, spectacles, beak and tufts.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let r = [2.45, 2.2, 2.3];
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], r), 0.6)];
    let scaled = v(r[0], r[1], r[2]) * l.s;
    o.extend(shingles(cfg, (l.c, scaled, l.r), (0.55, 0.85), 2302, |p| {
        let q = l.local(p);
        q[1] > -0.9 || q[2] < -1.9
    }));
    for s in [-1.0, 1.0] {
        let m = rot(0.0, 0.0, 14.0 * s);
        let c = [s * 1.02, -1.75, 0.1];
        o.push(add(l.ell_r(c, [1.3, 0.55, 1.5], m), 0.15));
        o.push(sub(l.ell_r([s * 1.1, -2.42, 0.15], [0.98, 0.45, 1.05], m), 0.1));
        if !cfg.fdm {
            // the mask is made of narrow feathers
            for i in 0..12 {
                let (a, b) = (30.0 * f64::from(i) + 15.0f64).to_radians().sin_cos();
                let p = |k: f64| { let q = v(s * 1.06, -2.12, 0.12) + m * v(k * a, 0.16 * (k - 0.8), k * b); [q[0], q[1], q[2]] };
                o.push(sub(l.cone(p(0.75), p(1.4), 0.07, 0.09), 0.03));
            }
        }
        o.extend(eye(cfg, &l, [s * 1.0, -1.85, 0.2], 0.62, [s * 0.12, -1.0, -0.2], [0.45, 0.45]));
        // spectacles: the rim, the arm back to the side of the head
        let axis = l.dir(s * 0.24, -1.0, 0.0);
        o.push(add(Ring(l.p(s * 1.08, -2.5, 0.1), axis, 0.95 * l.s, cfg.pick(0.3, 0.5)), 0.05));
        o.push(add(l.tube(&[[s * 1.98, -2.3, 0.2], [s * 2.35, -1.2, 0.25], [s * 2.4, 0.2, 0.2]], &[cfg.pick(0.26, 0.45)]), 0.05));
        // ear tufts
        for (x, z) in [(1.25, 0.0), (1.75, -0.35)] {
            o.push(add(l.tube(&[[s * x, -0.9, 1.7 + z], [s * (x + 0.6), -0.75, 3.2 + z], [s * (x + 1.3), -0.3, 4.3 + z]], &[0.62, 0.5, cfg.pick(0.24, 0.42)]), 0.15));
        }
    }
    o.push(add(l.cone([-0.3, -2.62, 0.35], [0.3, -2.62, 0.35], cfg.pick(0.26, 0.42), cfg.pick(0.26, 0.42)), 0.05)); // bridge
    o.push(add(l.tube(&[[0.0, -2.0, 0.2], [0.0, -2.75, -0.35], [0.0, -2.75, -1.25]], &[0.45, 0.48, cfg.pick(0.24, 0.42)]), 0.1)); // beak
    o.extend(glory(cfg, &l, [0.0, 1.0, 0.0], [1.4, 3.3, 5.0], 13, [-140.0, 140.0]));
    o
}

/// The open book on the left palm, one page about to turn, and the raised finger.
fn lesson(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = wide_sleeve_on(cfg, [j.sh[-1.0], j.elbow[-1.0], j.wrist[-1.0]], 0.78, j.hand[-1.0], 2.0, cfg.pick(0.7, 1.0));
    o.extend(wide_sleeve_on(cfg, [j.sh[1.0], j.elbow[1.0], j.wrist[1.0]], 0.78, j.hand[1.0], 2.0, cfg.pick(0.7, 1.0)));
    let (c, up) = (j.hand[-1.0], v(0.08, -0.1, 1.0).unit());
    let m = basis(up, v(0.0, 1.0, 0.0)); // y: the back of the hand
    o.push(add(Ellipsoid(c, v(0.9, 0.6, 1.0), m), 0.2));
    let q = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Cone(q(-0.4, 0.0, 0.7), q(-0.45, 0.05, 3.1), cfg.pick(0.38, 0.5), cfg.pick(0.32, 0.5)), 0.1)); // the finger
    for x in [0.0, 0.4, 0.75] {
        o.push(add(Cone(q(x, 0.05, 0.75), q(x, -0.75, 0.6), cfg.pick(0.34, 0.5), cfg.pick(0.32, 0.5)), 0.08));
    }
    o.push(add(Cone(q(-0.8, -0.2, -0.1), q(0.2, -0.95, 0.35), 0.36, cfg.pick(0.32, 0.5)), 0.1));
    let c = j.hand[1.0];
    o.extend(pose::open_hand(cfg, c, v(0.1, -1.0, 0.1), v(0.0, 0.15, 1.0), 1.0, 0.4));
    let b = Local(c + UP * 0.75, rot(28.0, 0.0, 8.0), 1.0);
    let t = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        let lean = rot(0.0, -10.0 * s, 0.0);
        o.push(add(b.cuboid_r([s * 1.75, 0.0, 0.3], [1.85, 2.3, t], 0.12, lean), 0.05)); // cover
        o.push(add(b.cuboid_r([s * 1.65, 0.0, 0.85], [1.65, 2.05, 0.4], 0.2, lean), 0.03)); // pages
        if !cfg.fdm {
            for y in [-1.2, -0.6, 0.0, 0.6, 1.2] {
                o.push(sub(b.cone([s * 0.6, y, 1.12], [s * 2.8, y, 1.5], 0.09, 0.09), 0.03));
            }
        }
    }
    o.push(add(b.cone([0.0, -2.3, 0.2], [0.0, 2.3, 0.2], 0.45, 0.45), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = vec![floor(DIAM, soil(cfg, 2303))];
    for (i, (x, y)) in [(-8.4, 3.8), (8.6, 3.0), (-3.6, 9.4), (4.8, 8.8)].into_iter().enumerate() {
        ops.extend(blades(cfg, at(x, y, 0.3), 3.2, cfg.choose(8, 5), 2304 + i as u64));
    }
    ops.extend(pose::torso(&j, 0.3, 1.0));
    ops.extend(dress(cfg, &j));
    ops.push(neck(&j, [2.3, 2.0]));
    ops.extend(lesson(cfg, &j));
    ops.extend(head(cfg, &j));
    let tail = [[0.0, 0.7, 0.35], [0.6, 1.6, 0.3], [1.5, 1.8, 0.3]];
    for (x, y, s) in [(-7.6, -6.4, 1.0), (-3.6, -9.0, 1.1), (0.8, -9.6, 0.95), (5.4, -8.0, 1.1)] {
        // they look up at him, from the front and from the side
        let turn = f64::atan2(-x, 1.0 - y).to_degrees();
        let l = Local(at(x, y, 0.3), rot(0.0, 0.0, 180.0 - turn), s);
        ops.extend(mouse(cfg, &l, &tail));
    }
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.on_head(v(0.0, 0.0, 2.3))[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], RAISED), (j.hand[1.0], BOOK)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}
