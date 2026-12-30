//! Githyanki Knight (#1056), Medium, 25 mm base: end of the line. In plate armor, the silver sword drawn back over her head, she has picked up a
//! silver cord in the mist of the Astral Plane and follows it with her fingers. It runs between her feet, round a rock, and into the back of a
//! dreaming wizard in a nightcap, who hopes that the rock is large enough.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::Blade;
use crate::kits::folk::{at, boulder, curve, face, grip, lock, Gown, Local, Mouth, H};
use crate::kits::gith;
use crate::kits::legends::{floor, water};
use crate::kits::plate;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-3.4, 3.4, 1.6), at(3.4, -2.0, 1.6)];
const HILT: V3 = at(-6.8, -0.4, 26.6);
const CORD: V3 = at(4.4, -6.8, 21.0);
/// Along the sword.
const EDGE: V3 = v(0.75, 0.42, 0.5);
const WIZARD: V3 = at(-6.4, -3.6, 0.2);

fn joints() -> Joints {
    Pose {
        scale: 1.0,
        pelvis: at(0.0, 0.9, 15.2),
        pelvis_rot: v(2.0, 0.0, -6.0),
        chest_rot: v(3.0, 0.0, -10.0),
        head_rot: v(9.0, 0.0, 34.0),
        head_scale: 1.1,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HILT, CORD),
        elbow_pole: Sides(v(-1.0, 0.8, 0.1), v(1.0, 0.0, -0.7)),
        toe: Sides(v(-0.6, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Cuirass, gorget, tassets, and plates on every limb.
fn armor(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 1.0);
    let c = Local(j.chest, j.rc, 1.0);
    let p = Local(j.pelvis, j.rp, 1.0);
    let front = v(0.0, -1.0, 0.0);
    let edge = cfg.pick(0.28, 0.42);
    // breastplate: a keel down the middle, two borders that meet in a point
    let rows = [[0.0, 2.95, 2.3, 2.2], [0.3, 3.2, 2.55, 2.4], [0.7, 3.6, 2.75, 2.5], [1.0, 3.3, 2.3, 2.3]];
    o.push(add(plate::shell(c.p(0.0, 0.1, -2.7), c.p(0.0, 0.1, 2.9), j.rc * front, &rows, [0.35, 0.3], 0.15, |_, _, _| 0.0), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(c.tube(&[[s * 2.6, -1.7, 2.2], [s * 1.6, -2.75, 1.2], [0.0, -3.2, -0.6]], &[edge]), 0.06));
        o.push(add(c.tube(&[[s * 2.6, -1.6, 0.0], [s * 1.4, -2.7, -1.0], [0.0, -2.95, -2.2]], &[edge]), 0.06));
    }
    o.push(add(Cone(c.p(0.0, 0.2, 2.6), c.p(0.0, 0.1, 4.5), 1.95, 1.5), 0.1));
    o.push(add(Ring(c.p(0.0, 0.1, 4.45), c.dir(0.0, 0.0, 1.0), 1.4, edge), 0.06));
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 0.96, false));
        o.extend(pose::leg(j, s, 0.98));
        let (sh, e, w, h) = (j.sh[s], j.elbow[s], j.wrist[s], j.hand[s]);
        let (k, a) = (j.knee[s], j.ankle[s]);
        // pauldron with three swept points
        let up = (c.dir(0.75 * s, 0.0, 1.0) + (sh - e).unit() * 0.4).unit();
        o.push(add(plate::dome(sh - up * 0.1, up, front, v(2.05, 2.15, 1.8), cfg.pick(3.0, 2.0), 0.26, [0.5, 1.7], 0.2), 0.05));
        for (y, len) in [(-0.8, 1.6), (0.0, 2.1), (0.8, 1.6)] {
            let q = sh + up * 1.2 + j.rc * v(0.55 * s, y, 0.0);
            o.push(add(Cone(q, q + (c.dir(0.8 * s, 0.35, 1.0)) * len, 0.55, cfg.pick(0.24, 0.45)), 0.1));
        }
        // vambrace, elbow cop with a point, cuff of the gauntlet
        o.push(add(Cone(e.lerp(w, 0.2), e.lerp(w, 0.85), 1.12, 0.92), 0.05));
        o.push(add(Ring(e.lerp(w, 0.22), (w - e).unit(), 1.02, edge), 0.05));
        let out = (e - (sh + h) * 0.5).unit();
        o.push(add(Sphere(e, 1.22), 0.05));
        o.push(add(Cone(e + out * 0.7, e + out * 2.3, 0.62, cfg.pick(0.24, 0.45)), 0.1));
        o.push(add(Cone(e.lerp(w, 0.8), w, 1.02, 0.8), 0.05));
        o.push(add(Ring(e.lerp(w, 0.8), (w - e).unit(), 1.0, edge), 0.05));
        // cuisse, knee cop, greave
        o.push(add(Cone(j.hip[s].lerp(k, 0.35), j.hip[s].lerp(k, 0.88), 1.72, 1.35), 0.08));
        o.push(add(Ring(j.hip[s].lerp(k, 0.86), (k - j.hip[s]).unit(), 1.3, edge), 0.05));
        o.push(add(Sphere(k + front * 0.15, 1.42), 0.05));
        o.push(add(Cone(k + front * 1.0, k + front * 2.0 + UP * 1.1, 0.7, cfg.pick(0.26, 0.45)), 0.1));
        let toe = j.toe[s];
        o.push(add(plate::shell(k, a, toe, &[[0.14, 1.2, 1.35, 1.2], [0.4, 1.25, 1.4, 1.45], [0.95, 0.95, 1.1, 0.95]], [0.25, 0.3], 0.12, |_, _, _| 0.0), 0.05));
        // sabaton: a sole and four lapped plates to a pointed toe
        let g = a.with_z(H + 0.15);
        o.push(add(sculpt::disc(g + toe * 0.2, g + toe * 0.2 + UP * 0.5, 1.05, 1.0, 0.1), 0.2));
        for (i, (d, r)) in [(0.3, 1.12), (1.1, 1.02), (1.9, 0.9), (2.7, 0.72)].into_iter().enumerate() {
            let m = M3([toe.cross(UP), toe, UP]);
            o.push(add(Ellipsoid(g + toe * d + UP * (0.55 - 0.08 * i as f64), v(r, 0.85, 1.05 * r), m), 0.04));
        }
        o.push(add(Cone(g + toe * 2.8 + UP * 0.35, g + toe * 3.9 + UP * 0.5, 0.55, cfg.pick(0.3, 0.45)), 0.1));
    }
    // belt and tassets
    let g = Gown {
        rows: vec![[-4.2, 3.95, 3.35, 0.0, 0.0], [-1.0, 3.5, 2.75, 0.0, 0.0], [2.2, 2.85, 2.2, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.18 * (3.5 * z).sin() - 0.45 * (1.0 - ((3.0 * a).cos().abs() / 0.18).min(1.0)) * ((0.8 - z) / 1.5).clamp(0.0, 1.0),
        frame: p,
    };
    o.push(add(g.band(-180.0, 180.0, 1.5, 0.15, cfg.pick(0.5, 0.6)), 0.08));
    o.push(add(Sphere(g.on(0.0, 1.5, 0.45).0, 0.75), 0.08));
    o.push(add(g, 0.25));
    // scabbard on the left hip, too large for a gentle walk
    let (a, b) = (at(3.3, 1.4, 16.4), at(8.6, 6.6, 6.0));
    o.push(add(Blade::new(&[a, b], &[0.95, 0.75], cfg.pick(0.9, 1.2), v(1.0, -1.0, 0.0)), 0.1));
    for t in [0.03, 0.3, 0.97] {
        o.push(add(Sphere(a.lerp(b, t), 0.98 - 0.15 * t), 0.08));
    }
    o
}

/// Topknot in a ring, its tail blown back.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = gith::head(cfg, &l, Mouth::Shut, (0.1, -0.1), true);
    o.push(add(l.ell([0.0, 0.6, 0.85], [1.88, 1.95, 1.85]), 0.12)); // hair drawn back
    if !cfg.fdm {
        for x in [-1.2, -0.75, -0.25, 0.25, 0.75, 1.2] {
            let z = |y: f64| 0.85 + 1.85 * (1.0 - (x / 1.88f64).powi(2) - ((y - 0.6) / 1.95f64).powi(2)).max(0.0).sqrt();
            o.push(sub(l.tube(&[[x, -0.7, z(-0.7)], [0.8 * x, 0.3, z(0.3)], [0.4 * x, 1.0, z(1.0) + 0.1]], &[0.09, 0.12, 0.09]), 0.04));
        }
    }
    o.push(add(l.cone([0.0, 0.9, 2.2], [0.0, 1.3, 3.5], 0.75, 0.6), 0.1));
    o.push(add(Ring(l.p(0.0, 1.15, 3.0), l.dir(0.0, 0.3, 1.0), 0.66, cfg.pick(0.27, 0.42)), 0.05));
    o.extend(lock(cfg, &l, &[[0.0, 1.2, 3.3], [0.3, 2.4, 4.2], [1.0, 4.0, 3.2], [1.6, 5.2, 0.9]], [0.0, -0.4, 1.0], 0.6, 4, (0.5, 0.3), 0.12));
    o
}

/// The silver sword: a wide blade with a notched back, a guard like two wings, a gem in the pommel.
fn sword(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = EDGE.unit();
    let cut = v(0.0, -1.0, 0.7).perp(d).unit();
    let n = d.cross(cut);
    let r = cfg.r_haft(0.44);
    let mut o = vec![add(Cone(h - d * 2.0, h + d * 1.6, r, r), 0.04), add(Sphere(h - d * 2.3, 0.82), 0.08)];
    let g = h + d * 1.5;
    let p = |a: f64, b: f64| g + d * a + cut * b;
    let blade = [p(0.0, 0.0), p(4.0, 0.0), p(8.5, 0.15), p(11.5, 0.5), p(13.6, 1.1)];
    o.push(add(Blade::new(&blade, &[1.0, 1.15, 1.2, 0.95, 0.35], cfg.pick(0.75, 1.1), n), 0.05));
    for (a, len) in [(2.2, 1.0), (4.6, 1.2), (7.0, 1.4)] {
        // teeth of the back, leaning to the hilt
        o.push(add(Blade::new(&[p(a + 0.6, -0.6), p(a - 0.5, -1.0 - len)], &[0.8, 0.28], cfg.pick(0.6, 0.95), n), 0.05));
    }
    for s in [-1.0, 1.0] {
        let wing = [g, p(0.3, 1.2 * s), p(1.3, 2.3 * s), p(2.5, 2.7 * s)];
        o.push(add(curve(&wing, &[0.62, 0.5, 0.42, cfg.pick(0.26, 0.45)]), 0.08));
        if !cfg.fdm {
            // fuller with runes
            let f = n * (0.42 * s);
            o.push(sub(Cone(p(1.0, 0.0) + f, p(9.0, 0.1) + f, 0.2, 0.2), 0.04));
            for a in [2.0, 3.6, 5.2, 6.8] {
                o.push(sub(Cone(p(a, 0.35) + f, p(a + 0.5, 0.75) + f, 0.1, 0.1), 0.02));
            }
        }
    }
    o.push(add(Sphere(g, 0.72), 0.06));
    o.extend(grip(cfg, h, d, v(-1.0, 0.2, 0.4).perp(d).unit(), r, 1.0, 1.0));
    o
}

/// The cord, from the wizard to her hand and on.
fn cord(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let line = [
        WIZARD + v(0.6, 0.8, 2.6),
        at(-3.6, -0.6, 1.4),
        at(-0.4, 0.6, 0.55),
        at(3.0, 2.4, 0.7),
        at(7.2, 0.4, 2.4),
        at(8.0, -5.0, 8.0),
        at(5.6, -7.6, 14.5),
        h,
        h + v(-0.6, -0.2, 2.6),
        h + v(-2.2, -0.6, 3.6),
        h + v(-3.0, -0.8, 2.2),
    ];
    let mut o = vec![add(gith::cord(cfg, &line, 0.46), 0.05)];
    let axis = (line[8] - line[6]).unit();
    o.extend(grip(cfg, h, axis, v(1.0, 0.3, 0.0).perp(axis).unit(), cfg.r_haft(0.46), 0.98, 1.0));
    o
}

/// The rock, and the wizard on his knees behind it, only fingers, eyes and nightcap over the edge.
fn dreamer(cfg: &Cfg) -> Vec<Op> {
    let rock = at(-6.0, -7.2, 1.2);
    let mut o = vec![add(boulder(rock, v(3.6, 2.2, 3.3), rot(0.0, 0.0, -38.0), 2901), 0.2)];
    let turn = rot(0.0, 0.0, 2.0);
    let l = Local(WIZARD, turn, 0.62);
    o.push(add(l.cone([0.0, 0.3, 0.6], [0.0, -0.4, 6.0], 3.0, 1.9), 0.2)); // nightshirt
    o.push(add(l.ell([0.0, 1.6, 0.8], [3.0, 2.4, 1.3]), 0.4));
    let h = Local(l.p(0.0, -1.0, 9.0), turn * rot(-4.0, 0.0, 24.0), 0.68);
    o.push(add(Cone(l.p(0.0, -0.4, 6.0), h.p(0.0, 0.2, -0.8), 0.75, 0.75), 0.2));
    o.extend(face(cfg, &h, Mouth::Purse, (0.1, 0.12), (0.5, 0.45), 0.0));
    // nightcap: rolled brim, the tip with its bobble falls to the side
    let brim: Vec<[f64; 3]> = (0..=20).map(|i| { let (a, b) = (18.0 * f64::from(i)).to_radians().sin_cos(); [2.0 * a, 0.2 - 2.1 * b, 1.1 + 0.25 * b] }).collect();
    o.push(add(h.tube(&brim, &[cfg.pick(0.4, 0.5)]), 0.08));
    o.push(add(h.tube(&[[0.0, 0.2, 1.2], [-0.5, 0.4, 3.0], [-2.0, 0.6, 3.7], [-3.2, 0.5, 2.2]], &[1.35, 0.95, 0.6, cfg.pick(0.36, 0.5)]), 0.1));
    o.push(add(h.sphere([-3.3, 0.5, 1.6], 0.9), 0.05));
    for s in [-1.0, 1.0] {
        let hand = l.p(s * 2.3, -3.3, 6.4);
        o.push(add(curve(&[l.p(s * 1.6, -0.3, 5.4), l.p(s * 2.7, -1.6, 4.9), hand], &[0.7, 0.62, 0.5]), 0.1));
        for x in [-0.4, 0.0, 0.4] {
            o.push(add(Cone(hand + v(x, 0.0, 0.1), hand + v(x, -0.85, -0.1), cfg.r_feature(0.24), cfg.r_feature(0.22)), 0.05));
        }
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    // silver mist
    let mut ops = vec![floor(DIAM, water(2902, vec![[-3.4, 3.4, 5.0], [3.4, -2.0, 5.0]]))];
    ops.extend(armor(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(sword(cfg, j));
    ops.extend(cord(cfg, j));
    ops.extend(dreamer(cfg));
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
        for (a, b) in [(j.hand[-1.0], HILT), (j.hand[1.0], CORD), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // the sword passes over the head
        let (d, q) = (EDGE.unit(), j.head - HILT);
        assert!((q - d * q.dot(d)).len() > 2.4 * j.hs + 1.2, "sword in the head");
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
