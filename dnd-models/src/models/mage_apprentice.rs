//! Mage Apprentice (#1065), Medium, 25 mm base: the first Mage Hand works, but it does not obey. It has risen from the open book, taken the
//! apprentice's hat by the tip, and holds it just out of reach. Standing on tiptoe on a thick tome does not help.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::cult::{belt, hem, robe, wild_hair};
use crate::kits::folk::{at, book, curve, face, grip, spline, wide_sleeve_on, Local, Mouth, H};
use crate::kits::gith;
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::props::open_book;
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{self, add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the tome that he stands on.
const TOME: f64 = 2.1;
const FEET: [V3; 2] = [at(-1.5, 1.7, TOME + 1.8), at(1.5, 1.3, TOME + 1.8)];
const REACH: V3 = at(-4.9, -2.3, 32.4);
const PAGE: V3 = at(5.1, -4.2, 20.4);
/// The hat: middle of its brim, and its tip in the grip of the hand of force.
const BRIM: V3 = at(-4.3, -2.7, 36.6);
const TIP: V3 = at(-2.6, -1.9, 42.4);

fn joints() -> Joints {
    Pose {
        scale: 0.9,
        pelvis: at(0.0, 0.7, 16.8),
        pelvis_rot: v(-2.0, 0.0, 0.0),
        chest_rot: v(-4.0, 6.0, 0.0),
        head_rot: v(-26.0, 0.0, -14.0),
        head_scale: 1.16,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(REACH, PAGE),
        elbow_pole: Sides(v(-1.0, 0.3, 0.2), v(1.0, 0.3, -0.8)),
        ..Pose::default()
    }
    .solve()
}

/// Shoe with its heel raised: ankle, direction of the toes, scale.
fn slipper(cfg: &Cfg, a: V3, fwd: V3, s: f64) -> Vec<Op> {
    let f = fwd.unit();
    let m = basis(UP, f);
    let u = UP.perp(f).unit();
    let ball = a + f * (2.05 * s) - u * (0.55 * s);
    vec![
        add(Ellipsoid(a - f * (0.1 * s), v(0.95, 1.05, 1.0) * s, m), 0.25),
        add(Cone(a + f * (0.5 * s) - u * (0.2 * s), ball, 0.88 * s, 0.72 * s), 0.3),
        // the toes lie flat
        add(Ellipsoid(ball + v(f[0], f[1], 0.0).unit() * (0.7 * s) - UP * (0.12 * s), v(0.8, 1.15, 0.6) * s, basis(UP, v(f[0], f[1], 0.0))), 0.25),
        add(Cone(a - f * (0.7 * s) - u * (0.85 * s), ball - u * (0.45 * s), cfg.r_feature(0.4 * s), cfg.r_feature(0.4 * s)), 0.1),
    ]
}

/// Floor boards, the tome, an inkwell that has been knocked over, its quill, and a sheet of failed attempts.
fn study(cfg: &Cfg) -> Vec<Op> {
    let grain = Noise3::new(0.8, 1651);
    let boards = move |x: f64, y: f64| {
        let w = 3.3;
        let i = (x / w + 0.5).floor();
        let side = 0.5 * w - (x - i * w).abs();
        let end = (y - 7.0 * (1.7 * i).sin()).abs();
        0.12 + 0.3 * (side.min(end) / 0.3).clamp(0.0, 1.0) + 0.06 * grain.at(v(2.0 * x, 0.3 * y, i))
    };
    let mut o = vec![floor(DIAM, boards)];
    o.extend(book(cfg, &Local(at(0.0, 0.2, 0.5 * TOME), rot(0.0, 0.0, 9.0), 1.0), [4.7, 3.9, 0.5 * TOME]));
    // inkwell on its side, with the puddle that ran out
    let (a, d) = (at(-5.4, -7.0, 1.25), v(0.75, -0.66, -0.05).unit());
    o.push(add(sculpt::disc(a - d * 1.1, a + d * 0.8, 1.15, 1.05, 0.25), 0.05));
    o.push(add(sculpt::disc(a + d * 0.6, a + d * 1.7, 0.65, 0.8, 0.12), 0.08));
    o.push(sub(Cone(a + d * 1.0, a + d * 2.2, 0.36, 0.45), 0.05));
    let pool = a + d * 2.4;
    for (q, r) in [(v(0.0, 0.0, 0.0), v(1.7, 1.3, 0.35)), (v(1.5, -0.2, 0.0), v(1.3, 0.9, 0.32)), (v(0.4, 1.1, 0.0), v(1.0, 0.8, 0.32))] {
        o.push(add(Ellipsoid(pool.with_z(H + 0.35) + q, r, M3::ID), 0.25));
    }
    // quill beside it
    let q = [at(7.6, -5.4, 0.6), at(6.6, -7.0, 0.75), at(4.6, -8.8, 0.9)];
    o.push(add(curve(&q, &[cfg.r_haft(0.3), 0.55, 0.62, cfg.r_feature(0.3)]), 0.08));
    // crumpled sheets
    for (i, (x, y, r)) in [(8.3, 2.6, 1.25), (-8.6, 3.4, 1.4), (-6.6, 6.4, 1.1)].into_iter().enumerate() {
        o.push(add(sculpt::Boulder::new(at(x, y, 0.8 * r), v(r, 0.95 * r, 0.9 * r), rot(20.0, 0.0, 30.0), 1652 + i as u64, 14, 0.12), 0.06));
    }
    o
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.1, 0.92);
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 0.95));
        o.extend(slipper(cfg, j.ankle[s], v(0.12 * s, -0.8, -0.58), 0.9));
    }
    let g = robe(j, H + TOME + 3.6, 0.0, [4.2, 3.7], 7.0);
    o.push(hem(cfg, &g));
    o.extend(belt(cfg, &g, -28.0, 5.0));
    // border down the front
    o.push(add(curve(&g.line(&[(0.0, 5.6), (0.0, 0.0), (2.0, -9.0)], 0.12), &[cfg.pick(0.42, 0.52)]), 0.1));
    // component pouch at the left hip, with its flap and a button
    let (p, n) = g.on(66.0, -0.6, 0.55);
    let m = basis(UP, n);
    o.push(add(Ellipsoid(p, v(1.35, 0.95, 1.5), m), 0.12));
    o.push(add(Ellipsoid(p + n * 0.25 + UP * 0.65, v(1.45, 0.95, 0.85), m), 0.05));
    o.push(add(Sphere(p + n * 1.2 + UP * 0.2, cfg.pick(0.34, 0.46)), 0.04));
    // a patch, sewn on
    let (p, n) = g.on(-24.0, -8.2, 0.0);
    o.push(add(sdf::Cuboid(p, v(1.1, 1.2, cfg.pick(0.3, 0.42)), 0.2, basis(n, UP)), 0.05));
    o.push(add(g, 0.3));
    for (s, cut) in [(-1.0, 0.12), (1.0, 0.72)] {
        o.extend(wide_sleeve_on(cfg, [j.sh[s], j.elbow[s], j.wrist[s]], cut, j.hand[s], 1.85, cfg.pick(0.6, 0.8)));
    }
    // the right hand stretches for the hat
    o.extend(pose::open_hand(cfg, j.hand[-1.0], v(0.05, -0.1, 1.0), v(0.3, -1.0, 0.1), 0.95, 1.2));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP * 0.9, j.on_head(v(0.0, 0.3, -0.8)), 1.05, 0.98), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (-0.1, 0.16), (0.28, 0.32), 0.0));
    for s in [-1.0, 1.0] {
        // eyebrows, up in alarm
        o.push(add(l.tube(&[[s * 0.25, -1.9, 0.85], [s * 0.75, -1.68, 1.08], [s * 1.25, -1.38, 0.85]], &[cfg.pick(0.17, 0.26)]), 0.06));
    }
    o.extend(wild_hair(cfg, &l, 0.85));
    o
}

/// The book on his palm, and what has come out of it.
fn magic(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let mut o = pose::open_hand(cfg, h, v(0.2, -1.0, 0.1), UP, 0.95, 0.8);
    let z = v(-0.1, 0.35, 1.0).unit();
    let y = v(0.0, -1.0, 0.0).perp(z).unit();
    let b = sdf::Local { c: h + z * 0.75, r: M3([y.cross(z), y, z]), s: 1.0 };
    o.extend(open_book(cfg, &b, 2.4, 1.9, 0.5));

    // the arm: two strands of force wound round each other
    let axis = (TIP - BRIM).unit();
    let back = v(1.0, 0.45, 0.35).perp(axis).unit();
    let wrist = TIP + back * 1.5;
    let line = spline(&[b.c, b.c + z * 1.8, at(7.8, -2.8, 27.0), at(7.3, 0.2, 33.5), at(3.8, 0.4, 40.0), wrist], 8);
    let n = line.len();
    for k in 0..2 {
        let strand: Vec<V3> = (0..n)
            .map(|i| {
                let d = (line[(i + 1).min(n - 1)] - line[i.max(1) - 1]).unit();
                let m = basis(d, v(0.3, 1.0, 0.2));
                let t = i as f64 / (n - 1) as f64;
                let (s, c) = (PI * (f64::from(k) + 5.0 * t)).sin_cos();
                line[i] + (m.0[0] * c + m.0[1] * s) * (0.5 * (PI * t).sin().powf(0.5))
            })
            .collect();
        o.push(add(sdf::Tube::new(&strand, &linspace(0.62, 0.78, n).map(|r| cfg.r_haft(r)).collect::<Vec<_>>(), true), 0.2));
    }
    // sparks where it leaves the page
    for a in linspace(0.0, 300.0, 6) {
        let (s, c) = a.to_radians().sin_cos();
        let e = v(c, s, 0.9).unit();
        o.push(add(Cone(b.c + z * 0.9 + e * 0.3, b.c + z * 0.9 + e * 1.9, 0.45, cfg.pick(0.22, 0.45)), 0.1));
    }

    // the hat
    let l = Local(BRIM, basis(axis, v(0.0, 1.0, 0.0)), 1.0);
    let t = cfg.pick(0.4, 0.55);
    let len = (TIP - BRIM).len();
    o.push(add(l.disc([0.0, 0.0, -t], [0.0, 0.0, t], 3.2, 3.1, 0.6 * t), 0.05));
    o.push(add(l.tube(&[[0.0, 0.0, 0.0], [0.0, 0.0, 2.0], [0.35, 0.0, 3.9], [0.0, 0.0, len - 0.4], [0.0, 0.0, len + 1.6]], &[2.15, 1.6, 1.05, 0.62, 0.55]), 0.15));
    o.push(sub(l.cone([0.0, 0.0, -1.2], [0.0, 0.0, 1.2], 1.8, 1.0), 0.15));
    o.push(add(sdf::Ring(l.p(0.0, 0.0, 0.75), axis, 2.0, cfg.pick(0.34, 0.46)), 0.06));
    for (a, z, r) in [(20.0f64, 1.9, 1.62), (140.0, 2.3, 1.5), (260.0, 1.8, 1.65), (75.0, 3.4, 1.18), (200.0, 3.5, 1.15)] {
        // stars, as spots with four points
        let (s, c) = a.to_radians().sin_cos();
        let q = l.p(r * c, r * s, z);
        let n = l.dir(c, s, 0.3);
        let m = basis(n, axis);
        for d in [m.0[0], m.0[1]] {
            o.push(add(Cone(q - d * 0.55, q + d * 0.55, cfg.pick(0.22, 0.32), cfg.pick(0.22, 0.32)), 0.05));
        }
    }
    // the hand: closed round the tip, larger than his own
    o.extend(grip(cfg, TIP, axis, back, 0.58, 1.12, 1.0));
    o.push(add(gith::cord(cfg, &[wrist, TIP + back * 1.0], 0.85), 0.3));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = study(cfg);
    o.extend(clothes(cfg, j));
    o.extend(head(cfg, j));
    o.extend(magic(cfg, j));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limbs reach, and the fingertips stay below the hat.
    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], REACH), (j.hand[1.0], PAGE), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        for o in pose::open_hand(&Cfg::default(), j.hand[-1.0], v(0.05, -0.1, 1.0), v(0.3, -1.0, 0.1), 0.95, 1.2) {
            let top = o.prim.bbox().1;
            assert!(top[2] < BRIM[2] - 1.6, "{top:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}
