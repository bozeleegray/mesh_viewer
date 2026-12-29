//! Anansi (#174), Medium, 25 mm base: the spider of the Akan of West Africa, who owns all stories. He has gathered all the wisdom of the
//! world in a pot, and sits on it, so that nobody else gets any, a string figure between two of his hands and one finger raised to explain it.
//! His son Ntikuma stands at the bottom and has just told him how he should have tied it.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::drow_folk::young;
use crate::kits::folk::*;
use crate::kits::folklore::{bar, earth};
use crate::kits::place;
use crate::kits::spider::jointed_leg;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
/// Middle of the pot, its radii, and the height of its lid.
const POT: V3 = v(0.0, 1.2, H + 5.0);
const ROUND: V3 = v(5.7, 5.7, 5.0);
const LID: f64 = 11.4;
const CHEST: V3 = v(0.0, 0.0, H + LID + 2.6);
const HEAD: V3 = v(0.0, -1.5, H + LID + 7.6);
/// The hands that hold the string figure.
const LOOP: [V3; 2] = [v(-3.1, -6.3, H + LID + 2.4), v(3.1, -6.3, H + LID + 2.4)];

/// Point of the pot's side at the angle a from the front, at the height z over its middle.
fn side(a: f64, z: f64) -> V3 {
    let r = ROUND[0] * (1.0 - (z / ROUND[2]).powi(2)).max(0.0).sqrt();
    POT + v(r * a.sin(), -r * a.cos(), z)
}

fn pot(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| v(POT[0], POT[1], H + z);
    let mut o = vec![
        ground(base_dims(DIAM).2, 1.2, earth(cfg, 1801)),
        add(Ellipsoid(POT, ROUND, M3::ID), 0.1),
        add(place::Disc { a: c(-0.4), b: c(1.3), ra: 3.4, rb: 3.2, ease: 0.2 }, 0.4),
        add(place::Disc { a: c(8.6), b: c(10.2), ra: 3.0, rb: 3.5, ease: 0.2 }, 0.4),
        add(hoop(c(10.1), UP, 3.45, cfg.pick(0.42, 0.52)), 0.08),
        add(place::Disc { a: c(10.0), b: c(LID), ra: 3.9, rb: 2.6, ease: 0.25 }, 0.05),
    ];
    // web all round the shoulder of the pot
    let r = cfg.pick(0.24, 0.38);
    let n = cfg.choose(16, 10);
    for a in round(n, 0.0) {
        o.push(add(curve(&[side(a, 3.4), side(a, 2.2), side(a, 0.9)], &[r]), 0.05));
    }
    for (z, dip) in cfg.choose(vec![(2.9, 0.25), (2.0, 0.35), (1.0, 0.45)], vec![(2.6, 0.3), (1.1, 0.4)]) {
        let m = 6 * n;
        let p: Vec<V3> = linspace(0.0, TAU, m + 1).map(|a| side(a, z - dip * (0.5 * n as f64 * a).sin().abs())).collect();
        o.push(add(curve(&p, &[r]), 0.05));
    }
    // rows of dots and a zigzag below it
    for a in round(cfg.choose(26, 16), 0.1) {
        o.push(add(Sphere(side(a, -0.5), cfg.pick(0.34, 0.45)), 0.05));
    }
    let k = cfg.choose(16, 10);
    let p: Vec<V3> = (0..=2 * k).map(|i| side(TAU * i as f64 / (2 * k) as f64, if i % 2 == 0 { -1.3 } else { -2.7 })).collect();
    for q in p.windows(2) {
        o.push(add(Cone(q[0], q[1], r, r), 0.04));
    }
    // the rope he carried it with
    let twist = cfg.pick(0.3, 0.45);
    for s in [0.0, 0.5] {
        let line: Vec<V3> = linspace(0.0, 1.0, 73).map(|t| {
            let a = TAU * t;
            let b = TAU * (22.0 * t + s);
            v(POT[0] + (3.35 + 0.22 * b.cos()) * a.sin(), POT[1] - (3.35 + 0.22 * b.cos()) * a.cos(), H + 9.35 + 0.22 * b.sin())
        }).collect();
        o.push(add(curve(&line, &[twist]), 0.04));
    }
    let a = -0.55;
    let end = [side(a, 4.15) + UP * 0.3, side(a, 2.6) * 1.0 + v(-0.2, -0.45, 0.0), side(a - 0.12, 0.2) + v(-0.25, -0.4, 0.0), side(a + 0.1, -2.6) + v(-0.2, -0.3, 0.0), at(-3.9, -5.4, 0.7), at(-6.6, -6.6, 0.6)];
    o.push(add(curve(&end, &[cfg.pick(0.42, 0.5)]), 0.08));
    o.push(add(Sphere(end[5], 0.72), 0.1));
    o
}

/// Joints of a thin arm with one elbow, the hand last.
fn arm(o: &mut Vec<Op>, noise: &Arc<Noise3>, pts: [V3; 4]) {
    jointed_leg(o, &pts, &[0.85, 0.7, 0.62, 0.5], &[(0.85, 0.5), (0.78, 0.4), (0.68, 0.35)], noise, 0.08, 0.86, 0.35);
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let noise = Arc::new(Noise3::new(0.55, 1802));
    let belly = CHEST + v(0.0, 5.2, 0.9);
    let mut o = vec![
        add(Ellipsoid(CHEST, v(2.3, 2.4, 2.7), rot(10.0, 0.0, 0.0)), 0.2),
        add(Cone(CHEST + v(0.0, 1.4, -0.4), belly, 1.1, 1.3), 0.4),
        add(Ellipsoid(belly, v(3.3, 3.7, 3.1), rot(-16.0, 0.0, 0.0)), 0.4),
        add(Cone(belly + v(0.0, 3.0, -0.6), belly + v(0.0, 4.2, -1.1), 0.7, 0.45), 0.2),
        add(Cone(CHEST + UP * 2.0, HEAD - UP * 1.6, 1.0, 1.0), 0.4),
        // he sits: nothing hollow between him and the lid
        add(Cone(CHEST - UP * 1.6, v(0.0, 0.6, H + LID - 0.5), 1.9, 2.3), 0.5),
        add(Cone(belly - UP * 1.8, v(0.0, 4.2, H + LID - 1.2), 1.6, 0.9), 0.5),
    ];
    // bands and dots on the abdomen
    for (y, r) in [(-1.6, 2.9), (0.2, 3.3), (1.9, 2.75)] {
        let line: Vec<V3> = linspace(-100.0, 100.0, 17).map(|a| {
            let (n, c) = f64::to_radians(a).sin_cos();
            belly + rot(-16.0, 0.0, 0.0) * v(r * n, y + 0.35 * (4.0 * f64::to_radians(a)).cos(), 0.94 * r * c)
        }).collect();
        o.push(add(curve(&line, &[cfg.pick(0.27, 0.42)]), 0.08));
    }
    // cloth over one shoulder, in folds
    let q = |x: f64, y: f64, z: f64| CHEST + v(x, y, z);
    for k in cfg.choose(vec![0.0, 0.62, 1.24, 1.86], vec![0.0, 0.9, 1.8]) {
        o.push(add(curve(&[q(1.7 - k * 0.55, 0.9, 2.35), q(0.9 - 0.75 * k, -1.75 - 0.1 * k, 1.75 - 0.35 * k), q(-0.7 - 0.55 * k, -2.35, 0.1 - 0.5 * k), q(-2.1, -1.2, -1.3 - 0.35 * k)], &[0.42, 0.46, 0.46, 0.4]), 0.12));
    }
    for s in [-1.0, 1.0] {
        // two walking legs on each side hold the pot
        for (a, y, z) in [(0.95, -0.4, -0.6), (1.95, 1.5, -1.0)] {
            let foot = side(a * s, z);
            let d = v((a * s).sin(), -a.cos(), 0.0);
            let root = CHEST + v(1.5 * s, y, -0.9);
            let knee = v(POT[0], POT[1], H + LID + 4.2) + d * 7.3;
            let shin = v(POT[0], POT[1], H + 7.0) + d * 8.7;
            jointed_leg(&mut o, &[root, knee, shin, foot], &[0.95, 0.75, 0.62, cfg.pick(0.42, 0.5)], &[(0.98, 0.5), (0.84, 0.35), (0.66, 0.3)], &noise, 0.1, 0.84, 0.4);
            o.push(add(Sphere(foot, 0.62), 0.15));
        }
        // hands with the string figure
        let h = LOOP[(s > 0.0) as usize];
        arm(&mut o, &noise, [CHEST + v(1.5 * s, -0.7, 0.2), CHEST + v(4.3 * s, -2.0, -1.4), CHEST + v(4.6 * s, -4.9, -1.0), h + v(0.35 * s, 0.4, -0.2)]);
        o.push(add(Ellipsoid(h + v(0.3 * s, 0.2, 0.0), v(0.55, 0.6, 0.8), M3::ID), 0.15));
        for z in [0.75, 0.0, -0.75] {
            o.push(add(bar(cfg, h + v(0.3 * s, 0.0, 0.6 * z), h + v(-0.1 * s, -0.7, 1.3 * z), 0.3), 0.08));
        }
    }
    web(cfg, &mut o);
    // the finger that explains
    let h = at(-5.6, -3.0, LID + 9.4);
    arm(&mut o, &noise, [CHEST + v(-1.6, -0.2, 1.6), CHEST + v(-4.9, 0.0, 1.0), CHEST + v(-6.0, -1.6, 3.6), h]);
    o.push(add(Ellipsoid(h + UP * 0.3, v(0.75, 0.65, 0.8), M3::ID), 0.15));
    let r = cfg.pick(0.32, 0.48);
    o.push(add(curve(&[h + v(0.15, 0.0, 0.7), h + v(0.1, -0.1, 1.7), h + v(0.2, -0.15, 2.7)], &[r + 0.04, r, r]), 0.08));
    for x in cfg.choose(vec![-0.45, -0.05, 0.35], vec![-0.3, 0.3]) {
        o.push(add(curve(&[h + v(x, -0.45, 0.8), h + v(x, -0.95, 0.4), h + v(x, -0.6, 0.0)], &[r * 0.95]), 0.05));
    }
    // and the hand on his heart
    let h = CHEST + v(1.5, -2.5, 1.2);
    arm(&mut o, &noise, [CHEST + v(1.6, -0.2, 1.6), CHEST + v(4.9, -0.2, 1.9), CHEST + v(4.3, -2.2, 0.7), h]);
    for z in cfg.choose(vec![-0.45, 0.0, 0.45], vec![-0.3, 0.3]) {
        o.push(add(curve(&[h + v(0.2, -0.1, 0.5 * z), h + v(-0.6, -0.2, z), h + v(-1.4, 0.0, 1.25 * z)], &[r]), 0.06));
    }
    o
}

/// Threads between the two hands: a star with rings.
fn web(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = mix(LOOP[0], LOOP[1], 0.5) + v(0.0, -0.45, 0.0);
    let p = |a: f64, r: f64| c + v(2.75 * r * a.sin(), 0.0, 2.0 * r * a.cos());
    let t = cfg.pick(0.27, 0.42);
    let n = cfg.choose(10, 6);
    let spokes: Vec<f64> = round(n, TAU / (2 * n) as f64).collect();
    for (i, &a) in spokes.iter().enumerate() {
        o.push(add(Cone(c, p(a, 1.0), t, t), 0.03));
        for r in cfg.choose(vec![0.4, 0.7, 1.0], vec![0.55, 1.0]) {
            o.push(add(Cone(p(a, r), p(spokes[(i + 1) % n], r), t, t), 0.03));
        }
    }
    // to the fingers
    for (h, s) in LOOP.into_iter().zip([-1.0, 1.0]) {
        for z in [0.75, 0.0, -0.75] {
            o.push(add(Cone(h + v(-0.1 * s, -0.6, 1.3 * z), p(s * (TAU / 4.0 - 0.62 * z), 0.98), t, t), 0.03));
        }
    }
}

/// Human face, very pleased with itself, and a round cap with a pattern.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(-2.0, -7.0, -8.0), 1.18);
    let mut o = face(cfg, &l, Mouth::Shut, (-0.06, 0.02), (0.3, 0.68), 0.0);
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.25, -2.05, 0.68], [s * 0.8, -2.0, 0.95], [s * 1.4, -1.55, 0.72]], &[cfg.pick(0.22, 0.32)]), 0.1));
        // the corners of a smile
        o.push(add(l.tube(&[[s * 0.5, -1.98, -1.32], [s * 0.95, -1.8, -1.05]], &[cfg.pick(0.17, 0.28)]), 0.08));
        // two more eyes on the forehead: he is a spider
        o.push(add(l.sphere([s * 0.42, -1.86, 1.28], cfg.pick(0.27, 0.36)), 0.04));
    }
    // short beard on the chin
    for x in cfg.choose(vec![-0.5, -0.17, 0.17, 0.5], vec![-0.35, 0.35]) {
        o.push(add(l.tube(&[[x, -1.75, -1.95], [0.8 * x, -2.0, -2.6], [0.4 * x, -1.95, -3.15]], &[0.3, 0.3, cfg.pick(0.22, 0.38)]), 0.08));
    }
    let r = |z: f64| 2.12 - 0.05 * z;
    o.push(add(l.disc([0.0, 0.2, 1.5], [0.0, 0.35, 3.1], r(0.0), r(1.6), 0.35), 0.05));
    let k = cfg.choose(12, 8);
    for i in 0..2 * k {
        let p = |i: usize| {
            let a = TAU * i as f64 / (2 * k) as f64;
            let z = if i % 2 == 0 { 1.85 } else { 2.75 };
            l.p(2.1 * a.sin(), 0.27 - 2.1 * a.cos(), z)
        };
        let t = cfg.pick(0.22, 0.34);
        o.push(add(Cone(p(i), p(i + 1), t, t), 0.04));
    }
    o.push(add(hoop(l.p(0.0, 0.2, 1.55), l.dir(0.0, 0.08, 1.0), 2.1 * l.s, cfg.pick(0.3, 0.42)), 0.06));
    o.push(add(l.sphere([0.0, 0.35, 3.2], 0.42), 0.12));
    o
}

/// Ntikuma: a little spider with a face, laughing, one leg pointing up at the pot.
fn son(cfg: &Cfg) -> Vec<Op> {
    let c = at(4.6, -7.4, 0.55);
    let d = v(-0.35, 0.95, 0.0).unit();
    let mut o = young(cfg, c, UP, d, 1.75);
    // the young spider walks toward the pot; his head turns to the viewer
    let l = Local(c + d * 0.7 + UP * 1.75, rot(-16.0, 0.0, 10.0), 0.62);
    o.push(add(Cone(c + UP * 0.6, l.c, 0.72, 0.72), 0.25));
    o.push(add(l.ell([0.0, 0.0, 0.3], [1.75, 1.7, 1.75]), 0.1));
    o.push(add(l.ell([0.0, -1.2, -0.75], [1.05, 0.6, 0.75]), 0.12));
    o.push(sub(l.ell([0.0, -1.95, -0.75], [0.68, 0.55, 0.42]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.68, -1.35, 0.5], 0.46), 0.04));
        o.push(add(l.sphere([s * 1.7, 0.1, 0.0], 0.52), 0.08));
    }
    o.push(add(l.disc([0.0, 0.1, 1.4], [0.0, 0.15, 2.3], 1.35, 1.2, 0.2), 0.05));
    let r = cfg.pick(0.32, 0.48);
    o.push(add(curve(&[c + v(-0.4, 0.4, 0.8), c + v(-1.8, 0.4, 1.7), c + v(-2.1, 1.0, 3.6)], &[r + 0.06, r, r]), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = pot(cfg);
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(son(cfg));
    for (i, (x, y, r)) in [(-8.6, 0.6, 1.1), (8.8, 2.4, 0.9), (-6.8, 7.6, 1.0), (7.0, 8.2, 0.8), (-0.6, -10.4, 0.7)].into_iter().enumerate() {
        ops.push(add(boulder(at(x, y, 0.4), v(r, 0.9 * r, 0.7 * r), rot(0.0, 0.0, 40.0 * i as f64), 1810 + i as u64), 0.12));
    }
    let top = HEAD[2] + 1.18 * 2.4 - H;
    figure(finish(cfg, field(cfg, &ops, 0.1), DIAM)?, &[("top", top)])
}
