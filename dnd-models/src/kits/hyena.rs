//! What the demonic gnolls (#1058; no Python original) have in common: a hunched body on digitigrade legs, a hyena's head on a neck
//! that comes forward, round ears, a mane, a tail, and the bones they make their weapons of. Arms and hands are those of `gnoll`.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, spline, Local};
use crate::kits::gnoll::lean_arm_ops;
use crate::kits::legends::{eye, fur, toes};
use crate::kits::monster::canine;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// Size of the skull.
const SKULL: f64 = 0.96;

/// A gnoll in its pose. ball: the balls of the feet, 1.1 mm over the base.
pub struct Gnoll {
    pub j: Joints,
    pub head: Local,
    pub ball: Sides,
}

/// p gives the pelvis, the turns, the hands and the toes; the legs follow from the balls of the feet. head: how the head is turned,
/// in the world; reach: where it is, from the root of the neck.
pub fn stand(p: Pose, ball: Sides, head: V3, reach: V3) -> Gnoll {
    let hock = |s: f64| ball[s] - p.toe[s].unit() * 2.6 + UP * 3.7;
    let j = Pose { scale: 1.15, leg_mul: 0.74, arm_mul: 1.05, ankle: Sides(hock(-1.0), hock(1.0)), ..p }.solve();
    Gnoll { head: Local(j.neck + reach, rot(head[0], head[1], head[2]), SKULL), j, ball }
}

/// The bare body with its fur, without head and hands. keep: where the fur is.
pub fn body(cfg: &Cfg, g: &Gnoll, seed: u64, keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let j = &g.j;
    let c = Local(j.chest, j.rc, j.s);
    let mut o = pose::torso(j, -0.6, 1.0);
    // withers higher than the head, a deep chest, a thick neck
    o.push(add(c.ell([0.0, 1.0, 2.7], [2.9, 1.9, 1.7]), 1.0));
    o.push(add(c.ell([0.0, -0.9, 0.2], [2.7, 1.9, 2.7]), 1.0));
    let nape = g.head.p(0.0, 1.0, -0.2);
    o.push(add(Cone(c.p(0.0, 0.2, 2.3), nape, 2.5, 1.75), 0.9));
    for s in [-1.0, 1.0] {
        o.extend(lean_arm_ops(&[j.sh[s], j.elbow[s], j.wrist[s]], 0.76));
        o.extend(leg(cfg, g, s));
    }
    // tail root, so that the fur runs over it
    let p = Local(j.pelvis, j.rp, j.s);
    o.push(add(p.cone([0.0, 1.6, 0.4], [0.0, 3.0, -0.6], 0.95, 0.75), 0.5));
    let mut limbs = vec![(nape, c.p(0.0, 0.0, 1.6)), (c.p(0.0, 0.0, 1.6), j.pelvis - UP)];
    for s in [-1.0, 1.0] {
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.elbow[s].lerp(j.wrist[s], 0.75)), (j.hip[s], j.knee[s]), (j.knee[s], j.knee[s].lerp(j.ankle[s], 0.7))]);
    }
    let coat = fur(cfg, &o, &limbs, 1.6, (0.33, 1.25), seed, keep);
    o.extend(coat);
    o
}

fn leg(cfg: &Cfg, g: &Gnoll, s: f64) -> Vec<Op> {
    let j = &g.j;
    let (h, k, a, c, toe) = (j.hip[s], j.knee[s], j.ankle[s], g.ball[s], j.toe[s]);
    let mut o = vec![
        add(Cone(h, k, 2.05, 1.35), 0.7),
        add(Ellipsoid(h.lerp(k, 0.4), v(1.9, 2.1, 2.9), basis(k - h, toe)), 0.8),
        add(Cone(k, a, 1.3, 0.78), 0.5),
        add(Ellipsoid(k.lerp(a, 0.3) - toe * 0.35, v(1.15, 1.3, 1.9), basis(a - k, UP)), 0.5),
        add(Sphere(a - toe * 0.25, 0.88), 0.3),
        add(Cone(a, c, 0.84, 0.92), 0.4),
        add(Ellipsoid(c + toe * 0.3, v(1.3, 1.45, 0.85), M3([toe.cross(UP), toe, UP])), 0.4),
    ];
    toes(cfg, &mut o, c + toe * 0.9 - UP * 0.35, toe, &[-32.0, -11.0, 11.0, 32.0], 1.5, 0.42, 0.75);
    o
}

/// Head of a hyena in the frame l, its nose 5 units before the origin. jaw: how far the mouth is open, in degrees; look: where the
/// eyes point, mirrored for the right one.
pub fn head(cfg: &Cfg, l: &Local, jaw: f64, look: [f64; 3]) -> Vec<Op> {
    let (mut o, det, _) = canine::head_ops(cfg, l.c, l.r, l.s, 1.04, jaw, 1.2);
    o.push(add(l.ell([0.0, 0.9, 1.35], [0.45, 1.3, 0.5]), 0.45));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.3, -0.3, -0.6], [0.55, 1.1, 0.85], rot(30.0, 0.0, 0.0)), 0.5));
    }
    o.extend(det);
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 1.12, -2.3, 0.5], [0.5, 0.42, 0.4]), 0.15));
        o.extend(eye(cfg, l, [s * 1.0, -1.95, 0.46], 0.44, [s * look[0], look[1], look[2]], [0.34, 0.34]));
        // upper lid: a glare
        o.push(add(l.tube(&[[s * 0.6, -2.4, 0.62], [s * 1.02, -2.38, 0.86], [s * 1.45, -1.95, 0.95]], &[cfg.pick(0.24, 0.36)]), 0.1));
        // round ear: a thick leaf, hollowed in front
        let turn = rot(-8.0, s * 24.0, s * 24.0);
        let c = [s * 1.6, 0.6, 2.2];
        o.push(add(l.ell_r(c, [0.95, cfg.pick(0.38, 0.52), 1.4], turn), 0.2));
        let front = turn * v(0.0, -0.42, 0.1);
        o.push(sub(l.ell_r([c[0] + front[0], c[1] + front[1], c[2] + front[2]], [0.62, cfg.pick(0.3, 0.2), 1.0], turn), 0.08));
    }
    o
}

/// Mane from the crown down the back: tufts that stand up, `len` long at the withers.
pub fn mane(cfg: &Cfg, g: &Gnoll, len: f64) -> Vec<Op> {
    let (c, p) = (Local(g.j.chest, g.j.rc, g.j.s), Local(g.j.pelvis, g.j.rp, g.j.s));
    let line = spline(&[g.head.p(0.0, 0.7, 1.45), g.head.p(0.0, 2.1, 0.6), c.p(0.0, 1.9, 3.5), c.p(0.0, 2.5, 1.0), p.p(0.0, 1.9, 1.9)], 5);
    let n = line.len();
    let side = g.j.rc * v(1.0, 0.0, 0.0);
    let mut o = vec![add(curve(&line, &[0.8, 0.95, 0.85, 0.5]), 0.5)];
    for i in 1..n - 1 {
        let t = (line[i + 1] - line[i - 1]).unit();
        let out = side.cross(t).unit();
        let out = if out[2] + out[1] < 0.0 { -out } else { out };
        let u = i as f64 / (n - 1) as f64;
        let tall = len * (0.55 + 0.6 * (std::f64::consts::PI * u.powf(0.8)).sin());
        for x in [-0.62, 0.0, 0.62] {
            let a = line[i] + side * x + t * (0.5 * x.abs());
            let b = a + (out + side * (0.45 * x) + t * 0.55).unit() * (tall * (1.0 - 0.3 * x.abs()) + 0.6);
            o.push(add(curve(&[a, a.lerp(b, 0.5) - t * 0.15, b], &[0.5, 0.46, cfg.pick(0.26, 0.48)]), 0.12));
        }
    }
    o
}

/// Tail from the root on along these points, with a brush at its end.
pub fn tail(cfg: &Cfg, g: &Gnoll, on: &[V3]) -> Vec<Op> {
    let p = Local(g.j.pelvis, g.j.rp, g.j.s);
    let mut line = vec![p.p(0.0, 1.9, 0.2), p.p(0.0, 3.0, -0.6)];
    line.extend(on);
    let e = line[line.len() - 1];
    let d = (e - line[line.len() - 2]).unit();
    let m = basis(d, UP + v(0.0, 0.1, 0.0));
    let mut o = vec![add(curve(&line, &[0.85, 0.7, 0.62, 0.8]), 0.3), add(Ellipsoid(e - d * 0.4, v(1.0, 1.0, 1.7), m), 0.3)];
    for i in 0..cfg.choose(7, 4) {
        let (s, c) = (TAU * i as f64 / cfg.choose(7, 4) as f64).sin_cos();
        let q = e - d * 0.3 + m.0[0] * (0.6 * s) + m.0[1] * (0.6 * c);
        o.push(add(Cone(q, q + d * 2.0 + (m.0[0] * s + m.0[1] * c) * 0.45, 0.45, cfg.pick(0.26, 0.48)), 0.12));
    }
    o
}

/// Belt round the hips and a hide that hangs from it in front and behind.
pub fn loincloth(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let l = Local(g.j.pelvis, g.j.rp, g.j.s);
    let ring: Vec<[f64; 3]> = (0..=18).map(|i| { let (s, c) = (TAU * i as f64 / 18.0).sin_cos(); [3.0 * s, -2.2 * c + 0.05, 1.0] }).collect();
    let mut o = vec![add(l.tube(&ring, &[cfg.pick(0.5, 0.58)]), 0.1), add(l.ell([0.0, -2.35, 1.0], [0.9, 0.6, 0.75]), 0.08)];
    for (y, x) in [(-1.0, -0.8), (-1.0, 0.75), (1.0, 0.0)] {
        let w = if y < 0.0 { 0.95 } else { 1.7 };
        let p = [l.p(x, 2.2 * y, 1.0), l.p(1.1 * x, 2.75 * y, -1.4), l.p(1.3 * x, 2.85 * y, -4.2 + 0.4 * x)];
        o.push(add(crate::kits::common::Blade::new(&p, &[w, 1.1 * w, 0.8 * w], cfg.pick(0.75, 1.0), l.dir(0.2 * x, y, 0.0)), 0.15));
    }
    o
}

/// Vertebrae on a cord along these points, their size from r[0] to r[1]. back: where their spines point.
pub fn vertebrae(cfg: &Cfg, pts: &[V3], r: [f64; 2], back: V3) -> Vec<Op> {
    let line = spline(pts, 12);
    let total: f64 = line.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    let size = |t: f64| r[0] + (r[1] - r[0]) * t;
    let mut o = vec![add(curve(pts, &[cfg.r_haft(0.62 * r[0]), cfg.r_haft(0.62 * r[1])]), 0.05)];
    let (mut run, mut next) = (0.0, 0.5 * r[0]);
    for w in line.windows(2) {
        run += (w[1] - w[0]).len();
        if run < next {
            continue;
        }
        let k = size(run / total);
        next += 1.75 * k;
        let d = (w[1] - w[0]).unit();
        let m = basis(d, back);
        o.push(add(Ellipsoid(w[1], v(k, k, 0.62 * k), m), 0.05));
        let s = m.0[1];
        o.push(add(Cone(w[1] + s * (0.5 * k), w[1] + s * (1.75 * k) + d * (0.4 * k), cfg.r_feature(0.42 * k), cfg.r_feature(0.28 * k)), 0.06));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::folk::at;

    /// Feet under the hocks, knees in front, and the neck reaches the head.
    #[test]
    fn stands_like_a_hyena() {
        let p = Pose { pelvis: at(0.0, 1.8, 15.0), pelvis_rot: v(12.0, 0.0, 0.0), chest_rot: v(18.0, 0.0, 0.0), hand: Sides(at(-8.0, -5.0, 18.0), at(8.0, -5.0, 18.0)), ..Pose::default() };
        let g = stand(p, Sides(at(-4.0, 1.0, 1.1), at(4.0, -1.5, 1.1)), v(0.0, 0.0, 0.0), v(0.0, -2.8, 1.6));
        for s in [-1.0, 1.0] {
            let hock = g.ball[s] - g.j.toe[s] * 2.6 + UP * 3.7;
            assert!((g.j.ankle[s] - hock).len() < 1e-6, "{:?}", g.j.ankle[s]);
            assert!(g.j.knee[s][1] < g.j.ankle[s][1] && g.j.knee[s][1] < g.j.hip[s][1]);
        }
        assert!(g.head.c[1] < g.j.chest[1] - 2.0);
    }
}
