//! Salamander Inferno Master (#1076), Large, 50 mm base: the lord of the forge on a throne of its own coils. The trident burns, a second fire
//! gathers over the open claw, and at the foot of the throne lie the arms of those who came before: they are for sale.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::animal_lord::{band, neck};
use crate::kits::cult::pauldron;
use crate::kits::fire_kin::{head, lava, lick, mane, spines};
use crate::kits::folk::{boulder, grip, spline, Local};
use crate::kits::harness::sword;
use crate::kits::legends::{floor, on, TOP, WIDE};
use crate::kits::manes;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::sea_devil::trident;
use crate::kits::serpent::Serpent;
use crate::kits::troupe::plate;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const S: f64 = 1.75;
const PELVIS: V3 = on(0.0, 1.0, 19.0);
/// Shaft of the trident, from the ground up.
const SHAFT: (V3, V3) = (on(-14.6, -7.6, 0.4), on(-13.4, -5.6, 45.0));
const CLAW: V3 = on(12.6, -9.4, 35.0);

fn hold() -> V3 {
    SHAFT.0.lerp(SHAFT.1, 0.7)
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: PELVIS,
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(4.0, 0.0, 6.0),
        head_rot: v(6.0, 0.0, -4.0),
        span_mul: 1.08,
        ankle: Sides(on(-3.0, 1.0, 4.0), on(3.0, 1.0, 4.0)),
        hand: Sides(hold(), CLAW),
        elbow_pole: Sides(v(-1.0, 0.8, -0.4), v(1.0, 0.2, -1.0)),
        ..Pose::default()
    }
    .solve()
}

/// The tail from its tip to the hips: round the base, over itself, up the throne.
fn coils() -> (Vec<V3>, Vec<f64>) {
    let (mut p, mut r) = (Vec::new(), Vec::new());
    for t in linspace(0.0, 1.0, 110) {
        let (s, c) = (0.15 * TAU + 1.92 * TAU * t).sin_cos();
        let rr = 0.9 + 3.1 * t.powf(0.6);
        let q = 19.6 - 1.2 * t - 11.0 * sculpt::step(0.42, 0.95, t);
        p.push(on(q * c, 0.6 + q * s, 0.4 + 0.9 * rr + 7.6 * sculpt::step(0.4, 0.95, t)));
        r.push(rr);
    }
    let e = p[p.len() - 1];
    let d = (e - p[p.len() - 2]).unit();
    let rise = spline(&[e, e + d * 4.4 + UP * 1.2, PELVIS + v(1.8, 4.4, -5.4), PELVIS + v(0.2, 2.4, -2.4), PELVIS + v(0.0, 0.3, 1.4)], 6);
    for (i, q) in rise.iter().enumerate().skip(1) {
        p.push(*q);
        r.push(4.0 + 0.7 * i as f64 / (rise.len() - 1) as f64);
    }
    (p, r)
}

fn throne(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        floor(WIDE, lava(4.2, 10771)),
        add(boulder(on(0.0, 1.0, 2.0), v(11.0, 10.4, 5.0), rot(0.0, 0.0, 15.0), 10772), 0.3),
        add(boulder(on(0.4, 1.6, 7.0), v(7.6, 7.2, 4.6), rot(0.0, 0.0, 55.0), 10773), 0.3),
    ];
    let (p, r) = coils();
    let n = p.len();
    // back of the tail: up and outward on the ground, to the rear where it carries the body
    let bends = |i: usize| {
        let out = v(p[i][0], p[i][1], 0.0).unit();
        let t = sculpt::step((n - 26) as f64, (n - 8) as f64, i as f64);
        (UP + out * 0.45).lerp(v(0.0, 1.0, 0.1), t)
    };
    let back: Vec<V3> = (0..n).map(bends).collect();
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let whole = s[n - 1];
    let up = move |t: f64| back[s.partition_point(|x| *x < t * whole).min(n - 1)];
    o.push(add(Serpent::new(cfg, p.clone(), r.clone(), cfg.pick(0.3, 0.34), up), 0.2));
    o.extend(spines(cfg, &p, &r, 4, bends));
    for i in (10..n - 14).step_by(11) {
        let b = bends(i).unit();
        o.push(lick(cfg, p[i] + b * (0.75 * r[i]), b + UP * 0.6, 2.6 + 0.9 * r[i], 0.35 + 0.24 * r[i]));
    }
    o.push(lick(cfg, p[0], v(p[0][0], p[0][1], 16.0), 4.4, 0.85));
    o
}

/// Trunk and arms, scales on the breast, a collar of plates, pauldrons, girdle.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 1.08);
    let c = Local(j.chest, j.rc, S);
    let p = Local(j.pelvis, j.rp, S);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.05, true));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.66 * S, 0.7 * S), 0.2));
        for i in 0..3 {
            o.push(add(c.ell([s * 0.72, -1.95 + 0.12 * f64::from(i), -0.9 - 1.0 * f64::from(i)], [0.7, 0.45, 0.48]), 0.4)); // belly
        }
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.45), e.lerp(w, 0.95), 1.05 * S, 0.88 * S), 0.08));
        for t in [0.45, 0.7, 0.95] {
            o.push(band(cfg, e, w, t, (1.16 - 0.3 * t) * S));
        }
        o.push(pauldron(cfg, j, s, 2.05 * S, 4.0));
        // horns on the pauldrons, on fire
        let q = j.sh[s] + j.rc * v(s * 1.3, 0.1, 1.5) * S;
        let d = j.rc * v(s * 0.9, 0.2, 1.0);
        o.push(add(Cone(q, q + d.unit() * 4.4, 1.15, cfg.pick(0.3, 0.5)), 0.15));
        o.push(lick(cfg, q + d.unit() * 1.2 + v(0.0, 0.7, 0.0), d + v(0.0, 0.7, 0.0), 5.0, 0.8));
        // spines beside the backbone
        for i in 0..4 {
            let z = 2.4 - 1.6 * f64::from(i);
            o.push(add(c.cone([s * 0.7, 2.0, z], [s * 1.0, 3.7 - 0.2 * f64::from(i), z + 0.9], 0.5, cfg.pick(0.14, 0.28)), 0.12));
        }
    }
    o.push(neck(j, [1.5 * S, 1.35 * S]));
    // collar: a ring of flame-shaped plates
    let n = Local(j.neck - j.rc * v(0.0, 0.0, 0.5 * S), j.rc * rot(12.0, 0.0, 0.0), S);
    let ring: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, k) = (15.0 * f64::from(i)).to_radians().sin_cos(); [2.3 * s, -2.0 * k, 0.1] }).collect();
    o.push(add(n.tube(&ring, &[0.42]), 0.1));
    for i in 0..9 {
        let (s, k) = (-100.0 + 25.0 * f64::from(i)).to_radians().sin_cos();
        let drop = 2.0 + 0.9 * k.max(0.0);
        o.push(add(n.cone([2.3 * s, -2.05 * k, 0.0], [3.0 * s, -2.35 * k - 0.15, -drop], 0.55, cfg.pick(0.2, 0.32)), 0.1));
    }
    // girdle where the scales begin
    for z in [1.4, 0.5] {
        let r: Vec<[f64; 3]> = (0..=28).map(|i| { let (s, k) = (f64::from(i) * TAU / 28.0).sin_cos(); [3.0 * s, 0.05 - 2.35 * k, z] }).collect();
        o.push(add(p.tube(&r, &[0.42]), 0.12));
    }
    o.push(add(p.ell([0.0, -2.4, 0.9], [1.0, 0.55, 1.1]), 0.1));
    for i in 0..13 {
        let (s, k) = (-126.0 + 21.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(p.cone([3.0 * s, -2.35 * k, 0.4], [3.15 * s, -2.6 * k, -2.0 - 0.7 * k.abs()], 0.62, cfg.pick(0.24, 0.32)), 0.1));
    }
    o
}

/// The fire over the open claw: a core, licks that turn round it.
fn blast(cfg: &Cfg, h: V3) -> Vec<Op> {
    let c = h + v(0.0, -0.4, 5.4);
    let mut o = vec![add(Cone(h, c, 1.0, 1.7), 0.4), add(Sphere(c, 3.0), 0.3)];
    let n = 9;
    for i in 0..n {
        let a = TAU * f64::from(i) / f64::from(n);
        let (s, k) = a.sin_cos();
        let z = -0.9 + 0.75 * f64::from(i % 3);
        o.push(lick(cfg, c + v(2.3 * s, 2.3 * k, z), v(0.45 * s + 0.8 * k, 0.45 * k - 0.8 * s, 0.7), 5.4, 0.95));
    }
    o.push(lick(cfg, c + UP * 2.0, UP, 6.0, 1.2));
    o
}

/// The stock: swords, a shield and a helmet at the foot of the throne.
fn spoils(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (h, d) in [(on(3.4, -12.6, 8.6), v(0.12, -0.1, -1.0)), (on(7.2, -12.2, 7.4), v(-0.14, -0.16, -1.0))] {
        o.extend(sword(cfg, h, d, v(0.2, -1.0, 0.1), 1.2, [7.4, 0.85], 1.9));
    }
    o.push(add(boulder(on(5.2, -12.6, 0.8), v(4.2, 2.6, 1.5), rot(0.0, 0.0, 8.0), 10774), 0.2));
    o.extend(plate(cfg, on(-4.6, -12.8, 2.7), v(-0.12, -0.7, 0.75), 3.4));
    o.push(add(Sphere(on(-4.65, -13.15, 3.1), 1.0), 0.1)); // boss
    o.push(add(boulder(on(-4.4, -10.8, 1.2), v(3.4, 2.4, 1.9), rot(0.0, 0.0, 30.0), 10775), 0.2));
    // helmet, the face slit toward the viewer
    let l = Local(on(0.2, -14.4, 1.9), rot(-8.0, 6.0, 14.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.2], [1.9, 2.1, 2.2]), 0.08));
    o.push(add(l.disc([0.0, 0.0, -1.7], [0.0, 0.0, 0.2], 1.95, 1.9, 0.2), 0.08));
    o.push(sub(l.cuboid([0.0, -2.0, 0.35], [1.35, 0.7, 0.26], 0.08), 0.04));
    o.push(sub(l.cuboid([0.0, -2.0, -0.8], [0.22, 0.7, 1.0], 0.08), 0.04));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = throne(cfg);
    o.extend(body(cfg, j));
    let l = Local(j.head + UP * 0.4, j.rh, 1.12 * S);
    o.extend(head(cfg, &l, 0.75));
    o.extend(mane(cfg, &l, cfg.choose(11, 8), 4.6));
    // horns swept back
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.0, 0.3, 1.2], [s * 2.1, 0.6, 2.5], [s * 2.5, 2.0, 3.6], [s * 1.9, 3.4, 4.0]], &[0.62, 0.5, 0.36, cfg.pick(0.13, 0.27)]), 0.12));
    }
    // trident with fire on its tines
    let (a, b) = SHAFT;
    let d = (b - a).unit();
    let size = 1.45;
    o.extend(trident(cfg, a, b, v(1.0, 0.15, 0.0), size));
    let w = v(1.0, 0.15, 0.0).perp(d);
    for (x, z) in [(-2.0, 2.4), (0.0, 3.2), (2.0, 2.4)] {
        o.push(lick(cfg, b + w * (x * size) + d * (z * size) + v(0.0, 0.4, 0.0), d + w * (0.25 * x) + v(0.0, 0.8, 0.0), 4.4, 0.75));
    }
    let r = cfg.r_haft(0.42 * size);
    o.push(add(Ring(a + d * 20.0, d, r + 0.15, 0.4), 0.05));
    o.extend(grip(cfg, j.hand[-1.0], d, v(0.0, 1.0, 0.0), r, S, 1.0));
    o.push(add(Ellipsoid(a, v(1.0, 1.0, 1.0), crate::geom::M3::ID), 0.1));
    let h = j.hand[1.0];
    o.extend(manes::hand(cfg, 1.0, h, v(0.35, -0.8, 0.45), v(-0.1, 0.3, 1.0), S));
    o.extend(blast(cfg, h));
    o.extend(spoils(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let top = j.on_head(v(0.0, 0.2, 2.0))[2] + 0.4 - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg, &j))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], hold()), (j.hand[1.0], CLAW)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }

    #[test]
    fn tail_runs_smoothly() {
        let (p, r) = coils();
        assert_eq!(p.len(), r.len());
        for w in p.windows(3) {
            let (a, b) = (w[1] - w[0], w[2] - w[1]);
            assert!(a.len() < 5.0 && a.unit().dot(b.unit()) > 0.75, "{w:?}");
        }
    }
}
