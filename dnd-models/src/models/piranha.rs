//! Piranha (#1093), Tiny, 25 mm base: a visit to the dentist. The fish lies back on a mossy river stone, its fins clutching the
//! edges, its mouth as wide open as it goes. On its tongue stands a shrimp with a mirror and scrubs a tooth. The next patient
//! waits with a cloth round its jaw; in the sand behind lies what is left of the last dentist.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::insect::polygon;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{bump, finish, ground, spline, step, vine, Profile};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1093;
/// Millimeters to one unit of the fish, which is about 11 units long.
const S: f64 = 1.65;
/// Hinge of the jaws, in units.
const HINGE: V3 = v(2.5, 0.0, -1.2);
/// Degrees of the two jaws above and below the axis of the body.
const JAWS: (f64, f64) = (35.0, -50.0);
/// Outlines of the back fin, the belly fin and the tail fin in the plane of symmetry, in units.
const FINS: [&[[f64; 2]]; 3] = [
    &[[1.0, 2.2], [0.5, 3.6], [0.0, 4.3], [-0.5, 4.3], [-1.3, 3.5], [-2.0, 2.4], [-2.0, 0.9]],
    &[[-0.1, -2.0], [-0.6, -3.7], [-1.1, -3.8], [-2.0, -2.6], [-3.1, -1.4], [-3.1, -0.3], [-1.2, -1.0]],
    &[[-3.1, 0.55], [-4.4, 2.2], [-5.3, 2.9], [-5.9, 2.6], [-5.4, 1.2], [-5.2, 0.0], [-5.4, -1.2], [-5.9, -2.6], [-5.3, -2.9], [-4.4, -2.2], [-3.1, -0.55]],
];

/// Sideways swing of the tail at x, in units.
fn swing(x: f64) -> f64 {
    0.9 * ((1.0 - x) / 6.5).clamp(0.0, 1.2).powi(2)
}

/// Frame of a jaw in millimeters: x from the hinge to the lip, y to the left, z up the back.
fn jaw(f: &Local, deg: f64) -> Local {
    let (s, c) = deg.to_radians().sin_cos();
    Local { c: f.p(HINGE), r: f.r * M3([v(c, 0.0, s), v(0.0, 1.0, 0.0), v(-s, 0.0, c)]), s: 1.0 }
}

/// Trunk, head without the lower jaw, and the upright fins.
fn trunk(o: &mut Vec<Op>, f: &Local, cfg: &Cfg) {
    // x, half width, top, bottom
    let rows = [
        [-4.0, 0.44, 0.62, -0.6],
        [-3.3, 0.5, 0.7, -0.65],
        [-2.4, 0.74, 1.2, -1.1],
        [-1.0, 1.22, 2.25, -2.2],
        [0.7, 1.62, 2.85, -2.9],
        [2.2, 1.76, 2.85, -3.0],
        [3.4, 1.66, 2.62, -2.7],
        [4.2, 1.42, 2.32, -2.0],
        [4.8, 1.12, 1.98, -1.1],
        [5.2, 0.8, 1.5, -0.2],
    ];
    let shape = Profile(rows.iter().map(|r| [r[0], r[1], (r[2] - r[3]) / 2.0, (r[2] + r[3]) / 2.0, 0.0]).collect());
    let edge = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        [HINGE[0] + 7.0 * c, HINGE[2] + 7.0 * s]
    };
    let gape = [[HINGE[0], HINGE[2]], edge(JAWS.0), [9.0, -1.0], edge(JAWS.1)];
    let (f, relief) = (*f, cfg.pick(0.085, 0.11));
    let thick = cfg.pick(0.85, 1.35) / S;
    let (round, ray) = (cfg.pick(0.2, 0.36), cfg.pick(0.055, 0.04));
    let size = cfg.pick(0.52, 0.9);
    let body = move |p: V3| {
        let q = f.inv(p);
        let (x, y, z) = (q[0], q[1] - swing(q[0]), q[2]);
        let u = x.clamp(-4.0, 5.2);
        let [w, h, m, _] = shape.at(u);
        let e = z - m;
        let k0 = (y / w).hypot(e / h);
        let k1 = (y / (w * w)).hypot(e / (h * h)) + 1e-6;
        let mut d = (k0 * (k0 - 1.0) / k1).max(-w.min(h));
        let past = (x - u).abs();
        if past > 0.0 {
            d = d.max(0.0).hypot(past);
        }
        // scales behind the gill cover, a line of pores along them
        let scaled = step(-3.8, -3.2, x) * step(1.35, 0.95, x);
        let (a, b) = (x / size, z / (0.75 * size));
        d += scaled * relief * (0.5 - (((a + b) * PI).sin() * ((a - b) * PI).sin()).abs().sqrt());
        // the gill cover: a raised rim with a groove behind it, and a second plate in front
        if x < 3.0 {
            let rho = (x - 3.4).hypot(z + 0.3);
            let low = step(-2.7, -2.0, z);
            d += low * (0.16 * bump(rho - 2.2, 0.22) - 0.08 * bump(rho - 1.9, 0.3) + 0.07 * bump(rho - 1.35, 0.16));
        }
        d = d.max(-polygon([x, z], &gape));
        for (i, tab) in FINS.iter().enumerate() {
            let rays = if i < 2 { ((x + z * 0.3) * 6.5).sin() } else { (19.0 * z.atan2(-x - 1.6)).sin() };
            let (a, b) = (polygon([x, z], tab) + round, y.abs() - thick / 2.0 - ray * rays + round);
            let plate = a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - round;
            d = smin(d, plate, 0.35);
        }
        0.8 * S * d
    };
    let e = V3::splat(6.9 * S);
    o.push(add(Func(body, f.c - e, f.c + e), 0.3));
}

/// Triangular teeth along a gum line (points in the frame of the jaw); `side`: +1 up from the lower jaw, -1 down.
/// Returns the middle of each tooth.
fn teeth(o: &mut Vec<Op>, j: &Local, gum: &[V3], side: f64, n: usize, cfg: &Cfg) -> Vec<V3> {
    let line = spline(gum, 14);
    let mut run = vec![0.0];
    line.windows(2).for_each(|w| run.push(run[run.len() - 1] + (w[1] - w[0]).len()));
    let len = run[run.len() - 1];
    let up = j.r.0[2] * side;
    linspace(0.12, 0.88, n)
        .map(|t| {
            let i = run.partition_point(|&a| a < t * len).clamp(1, line.len() - 1);
            let (a, b) = (j.p(line[i - 1]), j.p(line[i]));
            let tall = cfg.pick(1.75, 1.65) - 0.35 * (2.0 * t - 1.0).abs();
            let tooth = FlatCone::new(a + up * 0.15, a + up * tall, cfg.pick(0.6, 0.72), cfg.pick(0.17, 0.42), cfg.pick(0.72, 1.05), b - a);
            o.push(add(tooth, 0.06));
            a + up * (0.62 * tall)
        })
        .collect()
}

/// Jaws, gums, teeth, eyes, nostrils. Returns the teeth of the upper jaw.
fn head(o: &mut Vec<Op>, f: &Local, cfg: &Cfg) -> Vec<V3> {
    let (up, low) = (jaw(f, JAWS.0), jaw(f, JAWS.1));
    // throat, cut before the lower jaw comes on
    o.push(sub(f.ball(v(2.55, 0.0, -1.0), v(1.5, 0.98, 0.95)), 0.2));
    o.push(add(low.ball(v(2.6, 0.0, -1.0), v(3.6, 2.5, 1.5)), 0.5));
    o.push(sub(low.ball(v(2.9, 0.0, 0.7), v(2.9, 1.75, 1.1)), 0.15));
    o.push(add(low.ball(v(2.2, 0.0, -0.3), v(2.5, 1.25, 0.62)), 0.12)); // tongue
    let gum = cfg.pick(0.48, 0.56);
    let arch = |w: [f64; 3], x: [f64; 4], z: f64| {
        let mut p: Vec<V3> = (0..3).map(|i| v(x[i], -w[i], z)).collect();
        p.push(v(x[3], 0.0, z));
        p.extend((0..3).rev().map(|i| v(x[i], w[i], z)));
        p
    };
    let upper = arch([2.3, 2.1, 1.4], [0.7, 2.6, 4.3, 5.0], 0.05);
    let lower = arch([2.2, 2.0, 1.3], [0.4, 2.8, 4.7, 5.5], 0.05);
    for (j, line) in [(&up, &upper), (&low, &lower)] {
        let p: Vec<V3> = spline(line, 8).into_iter().map(|q| j.p(q)).collect();
        o.push(add(Tube::new(&p, &vec![gum; p.len()], true), 0.2));
    }
    for s in [-1.0, 1.0] {
        // skin stretched in the corner of the mouth
        let corner = [up.p(v(1.7, 2.25 * s, 0.1)), f.p(HINGE + v(0.55, 1.32 * s, -0.05)), low.p(v(1.7, 2.1 * s, -0.1))];
        o.push(add(vine(&corner, &[0.42, 0.55, 0.42]), 0.25));
    }
    let n = cfg.choose(9, 7);
    let work = teeth(o, &up, &upper, -1.0, n, cfg);
    teeth(o, &low, &lower, 1.0, n + 1, cfg);
    // eyes wide open, turned to the dentist
    let target = low.p(v(4.2, 0.0, 4.0));
    for s in [-1.0, 1.0] {
        let c = f.p(v(3.15, 1.12 * s, 1.1));
        let out = f.r.0[1] * s;
        let look = ((target - c).unit() * 0.55 + out * 0.85).unit();
        let r = 0.76 * S;
        o.push(add(Sphere(c, r), 0.05));
        o.push(add(Ring(c + out * (0.3 * r), out, r * 0.98, cfg.pick(0.3, 0.4)), 0.12));
        o.push(sub(Sphere(c + look * (r + 0.12), cfg.pick(0.48, 0.55)), 0.03));
        // a worried brow, high in front
        let brow = [f.p(v(4.1, 0.7 * s, 2.05)), f.p(v(3.3, 1.1 * s, 1.98)), f.p(v(2.3, 1.4 * s, 1.68))];
        o.push(add(vine(&brow, &[0.42, 0.52, 0.36]), 0.2));
        o.push(sub(Sphere(f.p(v(4.72, 0.66 * s, 1.75)), 0.34), 0.06)); // nostril
    }
    work
}

/// Overlapping plates of a shrimp's tail along a line, ending in the fan. `side`: across the body.
fn abdomen(o: &mut Vec<Op>, pts: &[V3], r: (f64, f64), side: V3, cfg: &Cfg) {
    let line = spline(pts, 3);
    let n = line.len() - 1;
    for i in 0..n {
        let r = r.0 + (r.1 - r.0) * i as f64 / n as f64;
        o.push(add(Cone(line[i], line[i + 1], r * 0.8, r), 0.03));
    }
    let end = line[n];
    let d = (end - line[n - 1]).unit();
    for a in [-0.75, 0.0, 0.75f64] {
        let d = d * a.cos() + side * a.sin();
        let across = side * a.cos() - (end - line[n - 1]).unit() * a.sin();
        o.push(add(FlatCone::new(end, end + d * 1.3, 0.32, cfg.pick(0.48, 0.56), cfg.pick(0.68, 1.05), across).rounded(0.2), 0.08));
    }
}

/// Toothbrush from the end of its handle to the middle of its head, bristles toward `out`.
fn brush(o: &mut Vec<Op>, a: V3, b: V3, out: V3, cfg: &Cfg) {
    let m = basis(b - a, out);
    let (d, out) = (m.0[2], m.0[1]);
    o.push(add(rod(a, b, cfg.pick(0.36, 0.52)), 0.06));
    o.push(add(Cuboid(b, v(0.46, 0.34, 0.95), 0.15, m), 0.06));
    o.push(add(Cuboid(b + out * 0.55, v(0.42, 0.45, 0.82), 0.05, m), 0.0));
    if !cfg.fdm {
        for t in [-0.28, 0.28] {
            o.push(sub(Cuboid(b + out * 1.0 + d * t, v(0.6, 0.22, 0.08), 0.0, m), 0.0));
        }
    }
}

/// The dentist. `foot`: between its feet, `g`: the way it faces, `tooth`: the tooth it works on.
fn shrimp(o: &mut Vec<Op>, foot: V3, g: V3, tooth: V3, cfg: &Cfg) {
    let w = UP.cross(g).unit();
    // 0.84: its head stays below the upper front teeth
    let p = |a: f64, b: f64, z: f64| foot + (g * a + w * b + UP * z) * 0.84;
    // tail, curled up behind it
    abdomen(o, &[p(-0.1, 0.0, 1.5), p(-1.0, 0.0, 1.05), p(-2.0, 0.0, 1.35), p(-2.55, 0.0, 2.3)], (0.88, 0.52), w, cfg);
    // shield of the breast and head with its keel
    o.push(add(Tube::new(&[p(-0.1, 0.0, 1.5), p(0.0, 0.0, 2.6), p(0.3, 0.0, 3.7)], &[0.84, 0.95, 0.8], true), 0.06));
    o.push(add(vine(&[p(-0.95, 0.0, 2.3), p(-0.72, 0.0, 3.4), p(0.1, 0.0, 4.45), p(1.35, 0.0, 4.75)], &[0.3, 0.36, 0.42, cfg.pick(0.32, 0.5)]), 0.12));
    for s in [-1.0, 1.0] {
        for (a, z) in [(0.55, 1.7), (-0.15, 1.35)] {
            let knee = p(a + 0.5, 0.95 * s, z * 0.75);
            let r = cfg.pick(0.36, 0.5);
            o.push(add(Tube::new(&[p(a * 0.6, 0.4 * s, z), knee, p(a + 0.35, 0.85 * s, -0.35)], &[r * 1.1, r, r], true), 0.06));
        }
        // eyes on stalks
        let e = p(0.85, 0.8 * s, 4.45);
        o.push(add(Cone(p(0.4, 0.35 * s, 3.9), e, 0.4, 0.36), 0.08));
        o.push(add(Sphere(e, 0.48), 0.03));
        o.push(sub(Sphere(e + (g * 0.8 + w * (0.5 * s) + UP * 0.1).unit() * 0.58, 0.24), 0.02));
        // feelers, swept back over the shoulders
        let feeler = [p(0.75, 0.35 * s, 4.1), p(0.45, 1.1 * s, 4.95), p(-0.6, 1.4 * s, 5.0), p(-1.5, 1.4 * s, 4.3)];
        o.push(add(vine(&feeler, &[0.36, cfg.pick(0.32, 0.5), cfg.pick(0.31, 0.5), cfg.pick(0.31, 0.5)]), 0.06));
    }
    let arm = cfg.pick(0.38, 0.52);
    // the left hand, next to the palate, holds the brush, the right one the mirror out in front of the mouth
    let toward = ((p(0.3, 0.0, 3.4) - tooth).with_z(0.0)).unit();
    let b = tooth + toward * 0.95;
    let shoulder = p(0.5, 0.75, 2.9);
    let hand = shoulder.lerp(b, 0.45) + g * 0.35 - UP * 0.75;
    let elbow = shoulder.lerp(hand, 0.5) + w * 0.55 - UP * 0.35;
    o.push(add(Tube::new(&[shoulder, elbow, hand], &[arm, arm, arm * 1.15], true), 0.08));
    o.push(add(Sphere(hand, arm * 1.55), 0.06));
    brush(o, hand - (b - hand).unit() * 1.1, b, tooth - b, cfg);
    let (shoulder, elbow, hand) = (p(0.4, -0.75, 2.8), p(0.75, -1.65, 2.45), p(1.0, -1.85, 3.4));
    o.push(add(Tube::new(&[shoulder, elbow, hand], &[arm, arm, arm * 1.15], true), 0.08));
    o.push(add(Sphere(hand, arm * 1.5), 0.06));
    let (c, n) = (hand + (UP + g * 0.12).unit() * 2.0, (g * 0.5 - w * 0.75 + UP * 0.1).unit());
    o.push(add(rod(hand - UP * 0.8, c - UP * 0.6, cfg.pick(0.33, 0.5)), 0.05));
    let m = basis(n, UP);
    o.push(add(Ellipsoid(c, v(0.98, 0.98, cfg.pick(0.4, 0.56)), m), 0.05));
    o.push(add(Ring(c, n, 0.88, cfg.pick(0.33, 0.45)), 0.04));
    // a lamp on the forehead
    let (c, n) = (p(0.95, 0.0, 4.2), (g + UP * 0.15).unit());
    o.push(add(Cone(c - n * 0.6, c, 0.5, 0.58), 0.05));
    o.push(sub(Sphere(c + n * 0.75, 0.42), 0.04));
}

/// The next patient: a small fish with a swollen cheek, a cloth tied round its jaw. `c`: its middle, `d`: the way it faces.
fn patient(o: &mut Vec<Op>, c: V3, d: V3, cfg: &Cfg) {
    let m = basis(d, UP);
    let (left, up, d) = (m.0[0], m.0[1], m.0[2]);
    let p = |x: f64, y: f64, z: f64| c + d * x + left * y + up * z;
    let body = Ellipsoid(c, v(1.45, 1.9, 2.75), m);
    let thick = cfg.pick(0.75, 1.1);
    let relief = cfg.pick(0.05, 0.0);
    let scales = move |q: V3| {
        let q = m.inv(q - c);
        let (a, b) = (q[2] / 0.85, q[1] / 0.65);
        relief * step(0.3, -0.2, q[2]) * (0.5 - (((a + b) * PI).sin() * ((a - b) * PI).sin()).abs().sqrt())
    };
    o.push(add(Displace(body, scales, 0.1), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(p(-2.2, 0.0, 0.1 * s), p(-4.0, 0.25, 1.35 * s), 0.55, 0.6, thick, up).rounded(0.25), 0.2)); // tail
        o.push(add(FlatCone::new(p(0.1, 1.2 * s, -0.5), p(-0.9, 2.15 * s, -1.0), 0.45, 0.6, thick, up).rounded(0.25), 0.15));
        // eyes turned up in pain
        let e = p(1.65, 0.85 * s, 0.75);
        o.push(add(Sphere(e, 0.62), 0.05));
        o.push(sub(Sphere(e + (d * 0.55 + left * (0.65 * s) + up * 0.55).unit() * 0.72, 0.3), 0.02));
        o.push(add(vine(&[p(2.2, 0.42 * s, 1.45), p(1.35, 1.05 * s, 1.35)], &[0.32, 0.32]), 0.1));
    }
    o.push(add(FlatCone::new(p(0.2, 0.0, 1.5), p(-1.5, 0.0, 2.35), 0.8, 0.5, thick, d).rounded(0.25), 0.2)); // back fin
    // the sore cheek, and a mouth with the corners down
    o.push(add(Sphere(p(1.35, 0.95, -0.7), 0.95), 0.3));
    o.push(add(Ellipsoid(p(2.5, 0.0, -0.35), v(0.75, 0.42, 0.45), m), 0.12));
    o.push(sub(vine(&[p(2.6, -0.75, -0.75), p(3.0, 0.0, -0.35), p(2.6, 0.75, -0.75)], &[0.16, 0.2, 0.16]), 0.03));
    // the cloth: a band of the skin made thicker, behind the eyes and under the jaw
    let half = cfg.pick(0.42, 0.55);
    let swollen = Sphere(p(1.35, 0.95, -0.7), 0.95);
    let band = move |q: V3| {
        let x = (q - c).dot(d) - 0.68;
        let skin = smin(body.at(q), swollen.at(q), 0.3) - 0.36;
        (skin.max(x.abs() - half)) * 0.85
    };
    o.push(add(Func(band, c - V3::splat(3.0), c + V3::splat(3.0)), 0.04));
    let k = p(0.68, 0.0, 2.25);
    o.push(add(Sphere(k, 0.6), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(k, k + left * (1.35 * s) + up * 0.95, 0.34, 0.55, cfg.pick(0.7, 1.05), up.perp((left * (1.35 * s) + up * 0.95).unit())).rounded(0.22), 0.06));
    }
}

/// Height of the river sand over the base.
fn sand(x: f64, y: f64) -> f64 {
    let a = 0.35 * x + 0.94 * y + 0.8 * (0.42 * x - 0.3 * y).sin();
    0.34 + 0.15 * (2.4 * a).sin() + 0.12 * (0.6 * x + 1.4).sin() * (0.5 * y).cos()
}

/// Stones, water plants, the remains of the last dentist, two pulled teeth.
fn river(o: &mut Vec<Op>, h: f64, ahead: V3, cfg: &Cfg) {
    let (_, _, r_top) = base_dims(DIAM);
    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut g = Rng::new(SEED);
    o.push(ground(h, r_top, 1.2, sand));
    // the chair: a boulder, moss hanging over its top
    let (rough, moss) = (Noise3::new(1.9, SEED), Noise3::new(0.7, SEED + 1));
    let c = (ahead * 2.7).with_z(h + 2.2);
    let deep = cfg.pick(0.16, 0.1);
    let skin = move |p: V3| {
        let q = p - c;
        let hem = 1.5 + 0.8 * (3.0 * q[1].atan2(q[0])).sin() + 0.4 * (7.0 * q[1].atan2(q[0]) + 1.0).sin();
        0.28 * rough.at(p) - step(hem - 0.25, hem + 0.25, q[2]) * (0.2 + deep * moss.at(p))
    };
    o.push(add(Displace(Ellipsoid(c, v(4.7, 3.9, 3.9), M3([ahead, UP.cross(ahead), UP])), skin, 0.7), 0.3));
    // the bench of the waiting patient, and pebbles
    let rough = Noise3::new(1.3, SEED + 2);
    o.push(add(Displace(Ellipsoid(z(7.0, -4.4, 0.6), v(2.7, 2.5, 1.7), M3::ID), move |p: V3| 0.2 * rough.at(p), 0.3), 0.2));
    for (x, y, r) in [(3.4, -9.6, 0.95), (4.9, -9.0, 0.7), (-9.6, -3.4, 0.9), (-8.6, -4.6, 0.65), (9.9, 1.1, 0.8), (-1.2, 9.9, 0.85), (-9.8, 0.2, 0.6)] {
        o.push(add(Ellipsoid(z(x, y, 0.4 + 0.2 * r), v(r * g.uniform(1.0, 1.3), r, r * 0.8), crate::geom::rot(0.0, 0.0, g.uniform(0.0, 180.0))), 0.12));
    }
    // tape grass in two tufts
    for (x, y, tall) in [(-3.6, 8.0, 9.4), (-2.4, 8.9, 7.0), (-4.9, 8.4, 6.0), (8.4, 4.6, 8.2), (9.3, 3.4, 5.8), (8.9, 5.6, 6.6)] {
        let turn = g.uniform(0.0, TAU);
        let lean = v(turn.cos(), turn.sin(), 0.0) * 0.9;
        let inward = -v(x, y, 0.0).unit() * 0.6;
        let line = spline(&[z(x, y, -0.2), z(x, y, tall * 0.35) + lean * 0.6, z(x, y, tall * 0.7) - lean * 0.4 + inward, z(x, y, tall) + lean * 0.7 + inward], 5);
        let side = UP.cross(lean).unit();
        let n = line.len() - 1;
        for (i, w) in line.windows(2).enumerate() {
            let wide = |i: usize| 0.78 - 0.36 * (i as f64 / n as f64).powi(3);
            o.push(add(FlatCone::new(w[0], w[1], wide(i), wide(i + 1), cfg.pick(0.72, 1.1), side).rounded(0.25), 0.05));
        }
    }
    // what is left of the last dentist: the tail and a bitten toothbrush
    let side = v(0.45, 0.89, 0.0).unit();
    abdomen(o, &[z(-5.6, 2.6, 0.7), z(-6.5, 3.1, 1.35), z(-7.6, 3.6, 1.2), z(-8.5, 4.1, 0.75)], (1.0, 0.62), side, cfg);
    o.push(sub(Sphere(z(-5.1, 2.3, 0.95), 0.75), 0.08));
    brush(o, z(-9.4, 0.9, 0.5), z(-6.9, -0.9, 0.55), v(0.1, 0.1, 1.0), cfg);
    for (a, b, w) in [(z(-6.6, 6.3, 0.2), z(-6.9, 6.1, 1.8), v(0.9, 0.3, 0.0)), (z(-8.0, -2.0, 0.2), z(-7.6, -2.4, 1.5), v(0.5, 0.8, 0.0))] {
        o.push(add(FlatCone::new(a, b, 0.72, cfg.pick(0.2, 0.45), cfg.pick(0.75, 1.1), w.unit()), 0.1));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, _) = base_dims(DIAM);
    // it faces the front, turned a little to its right, and lies back by 30 degrees
    let ahead = v(-0.5, -0.866, 0.0).unit();
    let left = UP.cross(ahead);
    let nose = ahead * 0.866 + UP * 0.5;
    let f = Local { c: (ahead * -0.3).with_z(h + 8.6), r: M3([nose, left, nose.cross(left)]), s: S };
    let mut o = Vec::new();
    river(&mut o, h, ahead, cfg);
    trunk(&mut o, &f, cfg);
    let work = head(&mut o, &f, cfg);
    // the breast fins clutch the edges of the stone
    for s in [-1.0, 1.0] {
        let root = f.p(v(1.15, 1.35 * s, -1.2));
        for (along, out, z) in [(1.2, 3.45, 3.6), (2.6, 3.65, 3.2), (4.0, 3.4, 3.5)] {
            let knee = ahead * (along * 0.8 + 0.5) + left * (3.5 * s) + UP * (h + 5.6);
            let tip = ahead * along + left * (out * s) + UP * (h + z);
            let t = cfg.pick(0.8, 1.15);
            o.push(add(FlatCone::new(root, knee, 0.7, 0.75, t, ahead).rounded(0.25), 0.2));
            o.push(add(FlatCone::new(knee, tip, 0.72, cfg.pick(0.5, 0.6), t, ahead).rounded(0.25), 0.15));
        }
    }
    // the shrimp stands on the tongue and works on the third upper tooth from the left
    let low = jaw(&f, JAWS.1);
    let foot = low.p(v(4.2, -0.45, 0.1));
    let tooth = work[work.len() - 3];
    shrimp(&mut o, foot, (left * 0.8 - ahead * 0.6).unit(), tooth, cfg);
    patient(&mut o, v(7.0, -4.5, h + 3.7), v(-0.42, -0.88, 0.16).unit(), cfg);
    let top = f.p(v(4.2, 0.0, 2.32))[2] - h;
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.03, 0.08), &o)?, &[("top", top)])
}
