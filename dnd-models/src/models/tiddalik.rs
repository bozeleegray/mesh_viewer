//! Tiddalik (#174), Large, 50 mm base: the frog of the Gunaikurnai of South Gippsland, Australia, that drank all the fresh water
//! of the land. The other animals had to make him laugh to get it back. Nabunum the eel has tied himself in a knot, the wise owl looks on, and
//! the first drops already run from the corners of his mouth onto the cracked ground.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{boulder, curve, Local};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const TOP: f64 = 3.6;
/// Middle and radii of his belly.
const BELLY: V3 = up(0.0, 4.0, 12.6);
const WIDE: V3 = v(15.4, 13.6, 12.8);
const HEAD: V3 = up(0.0, -0.6, 24.2);
const EEL: V3 = up(-1.0, -17.4, 4.7);
const STUMP: V3 = up(16.6, -10.4, 0.3);

const fn up(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + TOP)
}

/// Point of the belly in the direction d from its middle.
fn on_belly(d: V3) -> V3 {
    let q = v(d[0] / WIDE[0], d[1] / WIDE[1], d[2] / WIDE[2]).len();
    BELLY + d * (1.0 / q)
}

/// Dry ground in plates with cracks between them, wet where the water drips.
fn drought(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2;
    let mut rng = Rng::new(1781);
    let step = cfg.pick(4.4, 6.0);
    let mut seeds = Vec::new();
    let n = (25.0 / step) as i32 + 1;
    for i in -n..=n {
        for k in -n..=n {
            seeds.push([step * (i as f64 + rng.uniform(-0.36, 0.36)), step * (k as f64 + rng.uniform(-0.36, 0.36)), rng.uniform(-0.12, 0.12)]);
        }
    }
    let grain = Noise3::new(1.0, 1782);
    let (w, fine) = (cfg.pick(0.24, 0.36), cfg.pick(0.07, 0.03));
    let floor = move |x: f64, y: f64| {
        let (mut a, mut b, mut lift) = (1e9, 1e9, 0.0);
        for [sx, sy, h] in &seeds {
            let d = (x - sx).hypot(y - sy);
            if d < a {
                (b, a, lift) = (a, d, *h);
            } else if d < b {
                b = d;
            }
        }
        let gap = 0.5 * (b - a);
        // the plates curl up at their edges
        let plate = 0.75 + lift + 0.16 * (1.0 - ((gap - w) / 1.1).clamp(0.0, 1.0)) + fine * grain.at(v(x, y, 0.0));
        let dry = plate - 0.7 * (1.0 - sculpt::step(0.4 * w, 1.6 * w, gap));
        // puddle under his chin
        let wet = sculpt::step(7.4, 5.4, (x / 1.5).hypot(y + 11.0) + 0.5 * grain.at(v(0.2 * x, 0.2 * y, 3.0)));
        dry * (1.0 - wet) + 0.55 * wet
    };
    let mut o = vec![sculpt::ground(TOP, r_top, 1.3, floor)];
    for (i, (x, y, r)) in [(-19.4, -8.0, 1.9), (-17.4, -11.6, 1.3), (19.8, 6.4, 1.7), (-9.0, 20.2, 1.6), (9.6, 19.8, 1.3), (6.6, -20.2, 1.1)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.8), v(r, 0.85 * r, 0.75 * r), rot(0.0, 0.0, 50.0 * i as f64), 1790 + i as u64), 0.2));
    }
    // a withered shrub behind him
    let root = up(-16.6, 13.2, 0.4);
    let r = |x: f64| cfg.r_haft(x);
    for (d, h) in [(v(-0.18, 0.1, 1.0), 13.0), (v(0.05, 0.3, 1.0), 10.5), (v(-0.3, -0.35, 1.0), 9.0)] {
        let tip = root + d * h;
        let mid = root.lerp(tip, 0.5) + v(0.7, -0.4, 0.0);
        o.push(add(curve(&[root, mid, tip], &[1.05, r(0.7), r(0.46)]), 0.4));
        for (t, e) in [(0.45, v(-1.0, 0.2, 0.9)), (0.62, v(0.8, 0.5, 1.0)), (0.8, v(-0.6, -0.8, 1.0))] {
            let a = root.lerp(tip, t) + v(0.7, -0.4, 0.0) * (1.0 - (2.0 * t - 1.0).powi(2));
            o.push(add(Cone(a, a + e.unit() * (3.4 - 1.4 * t), r(0.5), r(0.42)), 0.15));
        }
    }
    o
}

/// Body like a full water skin, with warts, on folded hind legs.
fn frog(cfg: &Cfg) -> Vec<Op> {
    let skin = Noise3::new(2.6, 1783);
    let fine = Noise3::new(0.8, 1784);
    let f = cfg.pick(0.1, 0.05);
    let tight = Displace(Ellipsoid(BELLY, WIDE, M3::ID), move |p: V3| 0.35 * skin.at(p) + f * fine.at(p), 0.55);
    let mut o = vec![
        add(union![3.0; tight, Ellipsoid(BELLY + v(0.0, 1.6, 6.4), v(10.8, 10.0, 7.0), M3::ID)], 0.3),
        add(Ellipsoid(HEAD, v(9.6, 7.8, 5.6), rot(-6.0, 0.0, 0.0)), 2.2),
    ];
    for s in [-1.0, 1.0] {
        // hind leg: thigh along the flank, shin back to the foot, long toes
        let (hip, knee, heel) = (up(11.0 * s, 11.0, 6.4), up(18.4 * s, -1.4, 9.2), up(16.6 * s, 9.6, 2.6));
        o.push(add(union![1.0; Cone(hip, knee, 4.4, 2.6), Ellipsoid(hip.lerp(knee, 0.4), v(3.4, 5.6, 4.6), rot(0.0, 0.0, 30.0 * s))], 1.0));
        o.push(add(Cone(knee, heel, 2.5, 1.5), 0.5));
        let ball = up(16.4 * s, -1.2, 1.3);
        o.push(add(Cone(heel, ball, 1.55, 1.25), 0.4));
        toes(cfg, &mut o, ball, v(0.18 * s, -1.0, 0.0), &[-34.0, -12.0, 10.0, 32.0], 4.6, 0.85);
    }
    // right hand flat on the belly, where it hurts; left hand at the mouth
    let (sh, el, w) = (up(-9.2, -4.2, 18.4), up(-14.6, -8.0, 13.4), on_belly(v(-7.8, -10.6, 0.6)) + v(-0.4, -0.9, 0.0));
    o.push(add(curve(&[sh, el, w], &[2.7, 2.0, 1.5]), 0.8));
    toes(cfg, &mut o, w, v(0.95, -0.42, -0.25), &[-36.0, -12.0, 12.0, 36.0], 3.9, 0.8);
    let (sh, el, w) = (up(9.2, -4.2, 18.4), up(14.4, -8.4, 14.8), up(10.2, -9.6, 19.6));
    o.push(add(curve(&[sh, el, w], &[2.7, 2.0, 1.45]), 0.8));
    toes(cfg, &mut o, w, v(-0.75, 0.1, 0.72), &[-30.0, -8.0, 14.0, 36.0], 3.7, 0.8);
    // warts on the back and the flanks
    let mut rng = Rng::new(1785);
    for _ in 0..cfg.choose(120, 60) {
        let (a, z) = (rng.uniform(-2.3, 2.3), rng.uniform(-0.25, 0.75));
        let c = (1.0_f64 - z * z).sqrt();
        let p = on_belly(v(c * a.sin(), c * a.cos(), z));
        let r = rng.uniform(cfg.pick(0.35, 0.55), 0.95);
        // only where the skin is not under a leg or the head
        if p[1] > -5.0 {
            o.push(add(Ellipsoid(p + (p - BELLY).unit() * (0.15 * r), v(r, r, 0.75 * r), M3::ID), 0.3));
        }
    }
    o
}

/// Fingers with round pads that spread by the angles about the direction d and lie against what is behind them.
fn toes(cfg: &Cfg, o: &mut Vec<Op>, c: V3, d: V3, angles: &[f64], len: f64, r: f64) {
    let d = d.unit();
    // level hands spread on the ground, upright ones across the view
    let n = if d[2].abs() < 0.05 { UP } else { v(0.0, -1.0, 0.0).perp(d).unit() };
    let n = if d[0].abs() > 0.9 { v(0.35 * d[0].signum() * -1.0, -1.0, 0.0).perp(d).unit() } else { n };
    let side = d.cross(n);
    o.push(add(Sphere(c + d * 0.4, 1.7 * r), 0.4));
    for a in angles {
        let (s, k) = a.to_radians().sin_cos();
        let e = d * k + side * s;
        let r = r * cfg.pick(0.8, 0.9);
        o.push(add(curve(&[c + e * 0.8, c + e * (0.55 * len) + n * 0.35, c + e * len - n * 0.1], &[r * 1.1, r * 0.85, r * 0.85]), 0.25));
        o.push(add(Ellipsoid(c + e * len, v(1.35 * r, 1.35 * r, 1.15 * r), M3::ID), 0.15));
    }
}

/// The face: cheeks like drums, lips pressed together in a wave, one eye shut tight, the other on the eel.
fn face(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(-4.0, 0.0, 0.0), 1.0);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 6.9, -2.6, -2.0], [4.0, 4.3, 3.9]), 0.8));
        o.push(add(l.ell([s * 4.9, -1.6, 4.2], [2.9, 2.9, 2.8]), 0.7));
        o.push(sub(l.sphere([s * 1.1, -7.9, 1.0], 0.36), 0.12));
        // drops from the corner of the mouth, down the chin to the belly
        let a = l.p(s * 5.6, -7.0, -3.0);
        let line = [a, a + v(0.0, -0.5, -2.2), on_belly(v(5.0 * s, -11.6, 2.4)) + v(0.0, -0.2, 0.0), on_belly(v(4.4 * s, -11.6, -4.0)) + v(0.0, -0.2, 0.0), up(4.8 * s, -9.6, 0.5)];
        o.push(add(curve(&line, &[0.7, 0.85, 0.75, 0.75, 1.0]), 0.3));
        o.push(add(Sphere(line[1] + v(0.0, -0.3, -0.4), 1.05), 0.3));
        o.push(add(Sphere(line[3] + v(0.0, -0.2, 0.6), 1.0), 0.3));
    }
    // right eye: wide open; the pupil is a level slit
    let c = [-4.9, -3.0, 4.4];
    o.push(add(l.sphere(c, 2.25), 0.05));
    o.push(sub(l.ell([c[0] + 0.5, c[1] - 2.25, c[2] - 0.55], [0.95, 0.4, 0.45]), 0.06));
    let ring = |r: f64, lo: f64, hi: f64| -> Vec<[f64; 3]> { linspace(lo, hi, 11).map(|a: f64| { let (n, k) = a.to_radians().sin_cos(); [c[0] + r * k, c[1] - 1.05, c[2] + r * n] }).collect() };
    o.push(add(l.tube(&ring(2.15, -10.0, 190.0), &[0.5]), 0.15));
    o.push(add(l.tube(&ring(2.1, 200.0, 340.0), &[0.4]), 0.15));
    // left eye: squeezed shut, wrinkles run together at its corner
    let c = [4.9, -4.2, 4.0];
    for (z, bow) in [(0.0, -0.55), (0.95, -0.15), (-0.95, -0.75)] {
        let q = |x: f64, y: f64| [c[0] + x, c[1] + y, c[2] + z * (1.0 - 0.28 * x) + bow * (1.0 - (x / 2.4).powi(2))];
        o.push(add(l.tube(&[q(-2.2, 0.7), q(-0.8, -0.25), q(0.8, -0.15), q(2.3, 1.0)], &[0.36, 0.52, 0.5, 0.32]), 0.12));
    }
    // mouth: a groove from cheek to cheek with a rolled lip above and below it
    let y = |x: f64| -7.75 + 0.052 * x * x;
    let wave = |x: f64| -2.2 + 0.35 * (1.5 * x).sin() + 0.02 * x * x;
    let lip = |dz: f64, dy: f64| -> Vec<[f64; 3]> { linspace(-6.4, 6.4, 25).map(|x| [x, y(x) + dy, wave(x) + dz]).collect() };
    o.push(add(l.ell([0.0, -4.6, -2.4], [6.6, 3.4, 2.4]), 0.8));
    o.push(add(l.tube(&lip(0.62, 0.0), &[0.62]), 0.35));
    o.push(add(l.tube(&lip(-0.62, 0.05), &[0.66]), 0.35));
    o.push(sub(l.tube(&lip(0.0, -0.6), &[cfg.pick(0.2, 0.3)]), 0.12));
    o
}

/// Nabunum in a trefoil knot, standing on the lower loop, his head up, his tail behind him.
fn eel(cfg: &Cfg) -> Vec<Op> {
    let l = Local(EEL, rot(-14.0, 0.0, 8.0), 1.0);
    let k = 1.32;
    // the knot lies in the plane of x and z; its third loop is at the bottom
    let knot = |t: f64| {
        let (x, z, y) = (t.sin() + 2.0 * (2.0 * t).sin(), t.cos() - 2.0 * (2.0 * t).cos(), -(3.0 * t).sin());
        [k * x, 1.35 * y, k * z]
    };
    let mut p: Vec<[f64; 3]> = linspace(0.42, TAU - 0.42, cfg.choose(64, 44)).map(|t| knot(t + std::f64::consts::PI)).collect();
    // both ends leave the knot upward
    let (a, b) = (p[0], p[p.len() - 1]);
    p.insert(0, [a[0] * 1.25, a[1] - 0.5, a[2] + 1.5]);
    p.insert(0, [a[0] * 1.1, a[1] - 1.1, a[2] + 3.0]);
    p.push([b[0] * 1.3, b[1] + 0.4, b[2] + 1.6]);
    p.push([b[0] * 1.9, b[1] + 0.7, b[2] + 3.4]);
    let n = p.len();
    let r: Vec<f64> = (0..n).map(|i| { let t = i as f64 / (n - 1) as f64; 1.0 - 0.45 * t.powi(3) }).collect();
    let mut o = vec![add(l.tube(&p, &r), 0.05)];
    let (head, neck) = (l.p(p[0][0], p[0][1], p[0][2]), l.p(p[1][0], p[1][1], p[1][2]));
    let h = Local(head + (head - neck) * 0.25, rot(-8.0, 0.0, 14.0), 1.0);
    o.push(add(Cone(neck, h.c, 0.98, 1.0), 0.2));
    o.push(add(h.ell([0.0, -0.6, 0.0], [1.05, 1.7, 0.95]), 0.3));
    o.push(sub(h.tube(&[[-0.95, -1.1, 0.05], [-0.55, -2.15, -0.35], [0.55, -2.15, -0.35], [0.95, -1.1, 0.05]], &[cfg.pick(0.14, 0.22)]), 0.05)); // his grin
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([s * 0.62, -1.15, 0.65], 0.42), 0.04));
        o.push(sub(h.sphere([s * 0.72, -1.52, 0.75], cfg.pick(0.14, 0.18)), 0.03));
        o.push(add(h.tube(&[[s * 0.8, 0.5, -0.1], [s * 1.5, 1.0, 0.1], [s * 1.75, 1.6, 0.6]], &[0.4, 0.42, 0.34]), 0.1));
    }
    // fin along the tail
    let tail = &p[n - 4..];
    let edge: Vec<[f64; 3]> = tail.iter().map(|q| [q[0] + 0.55, q[1], q[2] - 0.35]).collect();
    o.push(add(l.tube(&edge, &[0.4, 0.42, 0.45, 0.4]), 0.25));
    // he stands in the mud
    o.push(add(Ellipsoid(up(EEL[0] + 0.3, EEL[1] - 0.1, 0.6), v(2.9, 2.0, 1.0), M3::ID), 0.5));
    o
}

/// The owl, whose idea it was, on a dead stump.
fn owl(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(sculpt::disc(STUMP - UP * 0.6, STUMP + UP * 4.6, 2.9, 2.2, 0.3), 0.3),
        sub(sculpt::disc(STUMP + UP * 4.45, STUMP + UP * 5.2, 1.5, 1.5, 0.05), 0.05),
        add(sculpt::disc(STUMP + UP * 4.0, STUMP + UP * 4.55, 1.05, 1.05, 0.05), 0.05),
    ];
    for i in 0..6 {
        let a = TAU * i as f64 / 6.0 + 0.4;
        let q = |r: f64, z: f64| STUMP + v(r * a.cos(), r * a.sin(), z);
        o.push(add(curve(&[q(2.1, 3.6), q(2.6, 1.6), q(3.5, 0.3)], &[0.45, 0.6, 0.55]), 0.25));
    }
    let l = Local(STUMP + UP * 7.4, rot(4.0, 0.0, 28.0), 1.0);
    o.push(add(union![0.8; l.ell([0.0, 0.0, 0.0], [2.2, 2.0, 3.1]), l.ell([0.0, -0.2, 3.3], [2.1, 1.85, 1.75])], 0.1));
    o.push(add(l.cone([0.0, 1.2, -1.6], [0.0, 2.0, -3.6], 1.0, 0.6), 0.4)); // tail
    for s in [-1.0, 1.0] {
        // the disk of the face, the eye, the tuft
        let c = [s * 0.85, -1.75, 3.45];
        o.push(add(l.ell(c, [1.0, 0.4, 1.05]), 0.08));
        o.push(sub(l.ell([c[0], c[1] - 0.45, c[2]], [0.66, 0.25, 0.7]), 0.08));
        o.push(add(l.sphere([c[0], c[1] - 0.15, c[2]], 0.42), 0.03));
        o.push(add(l.tube(&[[s * 0.4, -1.9, 4.3], [s * 1.2, -1.4, 4.9], [s * 1.75, -0.8, 5.8]], &[0.42, 0.5, cfg.pick(0.26, 0.42)]), 0.12));
        // folded wing with three rows of feathers
        o.push(add(l.ell_r([s * 1.9, 0.3, -0.3], [0.65, 1.55, 2.7], rot(10.0, 0.0, 0.0)), 0.15));
        for (i, z) in [0.9, -0.3, -1.5].into_iter().enumerate() {
            for y in cfg.choose(vec![-0.6, 0.2, 1.0], vec![-0.4, 0.7]) {
                o.push(add(l.ell_r([s * (2.4 - 0.12 * i as f64), y + 0.25 * i as f64, z], [0.34, 0.5, 0.95], rot(16.0, 0.0, 0.0)), 0.06));
            }
        }
        for x in [0.35, 0.95] {
            o.push(add(l.cone([s * x, -1.0, -2.9], [s * x, -1.7, -3.15], 0.42, 0.36), 0.08));
        }
    }
    o.push(add(l.cone([0.0, -1.95, 3.35], [0.0, -2.55, 2.75], 0.42, cfg.pick(0.22, 0.4)), 0.05));
    if !cfg.fdm {
        for (z, n) in [(1.3, 3), (0.5, 4), (-0.3, 3), (-1.1, 4)] {
            for x in linspace(-0.42 * (n - 1) as f64, 0.42 * (n - 1) as f64, n) {
                o.push(add(l.ell([x, -1.95 + 0.25 * x * x + 0.06 * z * z, z], [0.32, 0.24, 0.45]), 0.05));
            }
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = drought(cfg);
    ops.extend(frog(cfg));
    ops.extend(face(cfg));
    ops.extend(eel(cfg));
    ops.extend(owl(cfg));
    let top = HEAD[2] + 7.0 - TOP;
    figure(sculpt::finish(cfg, DIAM, 0.14, 0.0, &ops)?, &[("top", top)])
}
