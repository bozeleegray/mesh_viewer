//! Killer Whale (#1093), Huge, on the 50 mm base of the other Huge figures: the ball act, one size up. A seal balances a ball
//! on its nose, the whale balances the seal, and three penguins on an ice floe hold up their scores: 10, 9 and 3.
use std::f64::consts::TAU;

use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::fiend::placed;
use crate::kits::insect::polygon;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{bump, disc, finish, ground, lerp, ramp, spline, step, vine};
use crate::noise::Noise3;
use crate::sdf::{add, rod, smax, smin, sub, Cone, Ellipsoid, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 10934;
/// The whale is modeled with its belly toward -Y and then turned by this angle, toward the jury; the viewer sees its right side.
const TURN: f64 = 50.0;
/// Backbone from below the water to the snout, in the plane of symmetry: y, z over the base top, half width, half depth.
const SPINE: [[f64; 4]; 9] = [
    [8.0, -1.5, 8.2, 8.4],
    [7.6, 5.0, 8.6, 8.8],
    [6.6, 12.0, 8.6, 8.8],
    [5.0, 19.0, 8.0, 8.0],
    [3.2, 25.0, 7.0, 6.9],
    [1.2, 30.0, 6.0, 5.8],
    [-0.9, 34.0, 4.9, 4.4],
    [-2.6, 37.0, 3.6, 3.0],
    [-3.6, 39.0, 2.2, 1.9],
];
/// Points of the smooth backbone from one row of `SPINE` to the next.
const FINE: usize = 3;
/// Outline of the tall back fin (y, z), its tip toward the water, with two old nicks in the rear edge.
const BACK_FIN: [[f64; 2]; 11] = [
    [9.0, 22.6], [15.0, 21.6], [19.8, 18.4], [23.0, 14.0], [23.9, 11.4], [22.6, 11.2], [20.6, 12.4], [19.9, 11.6], [17.4, 11.8], [16.6, 10.6], [9.0, 9.4],
];
/// Right half of the tail flukes: across, up from the root.
const FLUKE: [[f64; 2]; 7] = [[0.0, -1.8], [1.5, -1.2], [3.8, 0.8], [6.8, 4.6], [6.3, 5.0], [3.4, 4.0], [1.1, 3.6]];
/// Edge of the ice floe, counterclockwise.
const FLOE: [[f64; 2]; 10] = [
    [0.5, -14.5], [1.5, -19.5], [7.0, -20.5], [13.5, -17.0], [19.0, -11.0], [21.6, -4.5], [19.0, 0.0], [12.5, -2.0], [8.5, -7.0], [4.0, -10.5],
];
/// Top of the floe over the base top.
const ICE: f64 = 2.3;
/// Head of the seal and the direction of its nose, in the whale's frame.
const SEAL: V3 = v(0.0, -6.0, 49.4);
const NOSE: V3 = v(0.0, -0.45, 0.893);

/// The smooth backbone, with its half widths and half depths.
struct Trunk {
    line: Vec<V3>,
    wide: Vec<f64>,
    deep: Vec<f64>,
}

impl Trunk {
    fn new() -> Trunk {
        let line = spline(&SPINE.map(|r| v(0.0, r[0], r[1])), FINE);
        let (wide, deep) = (ramp(&SPINE.map(|r| r[2]), line.len()), ramp(&SPINE.map(|r| r[3]), line.len()));
        Trunk { line, wide, deep }
    }

    /// Point of the skin. `s`: row of `SPINE`; `back`: -1 belly to 1 back; `side`: -1 right flank to 1 left flank, and
    /// between them round the end of the snout; `out`: share of the radius over the skin.
    fn skin(&self, s: f64, back: f64, side: f64, out: f64) -> V3 {
        let x = s * FINE as f64;
        let i = (x as usize).min(self.line.len() - 2);
        let t = x - i as f64;
        let run = (self.line[i + 1] - self.line[i]).unit();
        let (w, k) = (lerp(self.wide[i], self.wide[i + 1], t), lerp(self.deep[i], self.deep[i + 1], t));
        let flat = (1.0 - back * back).sqrt();
        let ahead = run * (k * flat * (1.0 - side * side).max(0.0).sqrt());
        self.line[i].lerp(self.line[i + 1], t) + (v(flat * side * w, 0.0, 0.0) + v(0.0, run[2], -run[1]) * (k * back) + ahead) * (1.0 + out)
    }
}

/// Trunk and head with the back fin; the white patches stand out a little.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let Trunk { line, wide, deep } = Trunk::new();
    let thick = cfg.pick(0.8, 0.95);
    let white = cfg.pick(0.16, 0.2);
    let f = move |p: V3| {
        // the nearest piece of the backbone, as an elliptical tube; e: toward the back of the animal
        let (mut d, mut back, mut s) = (f64::INFINITY, 0.0, 0.0);
        for i in 1..line.len() {
            let (a, b) = (line[i - 1], line[i]);
            let (l, q) = (b - a, p - a);
            let len = l.len();
            let u = q.dot(l) / len;
            let t = (u / len).clamp(0.0, 1.0);
            let e = (q[1] * l[2] - q[2] * l[1]) / len;
            let (w, k) = (lerp(wide[i - 1], wide[i], t), lerp(deep[i - 1], deep[i], t));
            let past = u - t * len;
            let k0 = (p[0] / w).hypot(e / k).hypot(past / k);
            let k1 = (p[0] / (w * w)).hypot(e / (k * k)).hypot(past / (k * k)) + 1e-6;
            let near = (k0 * (k0 - 1.0) / k1).max(-w.min(k));
            if near < d {
                (d, back, s) = (near, e / k, (i as f64 - 1.0 + t) / FINE as f64);
            }
        }
        // white: the belly with a lobe up each flank, the chin up to the mouth, an oval behind each eye
        let edge = -0.5 + 0.8 * bump(s - 1.2, 1.1) + 0.2 * step(5.2, 7.0, s);
        let oval = ((s - 4.75) / 0.72).hypot((back - 0.3 + 0.12 * (s - 4.75)) / 0.2);
        d -= white * step(0.05, -0.05, back - edge).max(step(1.1, 0.9, oval));
        // the gray saddle behind the fin, as a shallow crease
        let saddle = ((s - 1.1) / 0.75).hypot((back - 1.0) / 0.42);
        d += 0.12 * bump(saddle - 1.0, 0.13);
        let q = [p[1], p[2]];
        let fin = (polygon(q, &BACK_FIN) + 0.3).max(p[0].abs() - thick - 0.07 * (19.0 - q[0]).max(0.0) + 0.3) - 0.3;
        0.8 * smin(d, fin, 1.2)
    };
    o.push(add(Func(f, v(-9.4, -7.5, -0.8), v(9.4, 24.6, 41.6)), 0.3));
}

/// The look of an artist at work: eyes on the seal, the tip of the tongue in the corner of the mouth.
fn face(o: &mut Vec<Op>, cfg: &Cfg) {
    let t = Trunk::new();
    // the mouth, from one corner round the snout to the other, both corners drawn up
    let half = |s: f64| [(5.9, -0.08), (6.3, -0.28), (6.9, -0.36), (7.5, -0.36)].map(|(at, back)| t.skin(at, back, s, 0.0));
    let mut mouth = half(-1.0).to_vec();
    mouth.extend(linspace(-1.0, 1.0, 7).map(|a: f64| t.skin(8.0, -0.36, (a * TAU / 4.0).sin(), 0.0)));
    mouth.extend(half(1.0).into_iter().rev());
    let line = spline(&mouth, 4);
    o.push(sub(Tube::new(&line, &vec![cfg.pick(0.34, 0.44); line.len()], false), 0.12));
    let (root, tip) = (t.skin(6.75, -0.36, -1.0, -0.25), t.skin(6.55, -0.5, -1.0, 0.42));
    o.push(add(FlatCone::new(root, tip, 1.0, 0.85, cfg.pick(0.8, 1.1), v(0.0, 0.3, 1.0)).rounded(0.35), 0.1));
    for s in [-1.0, 1.0] {
        let e = t.skin(5.55, 0.02, s, -0.09);
        o.push(add(Sphere(e, 1.2), 0.2));
        let out = v(s, -0.25, 0.1).unit();
        let gaze = (out + (SEAL - e).unit() * 0.6).unit();
        o.push(sub(Sphere(e + gaze * 1.35, cfg.pick(0.52, 0.6)), 0.04));
        // brow, raised toward the snout
        let brow = [t.skin(6.2, 0.14, s, 0.04), t.skin(5.75, 0.27, s, 0.06), t.skin(5.15, 0.2, s, 0.04)];
        o.push(add(vine(&brow, &[0.42, 0.58, 0.4]), 0.2));
    }
    o.push(sub(Ellipsoid(t.skin(5.4, 1.0, 0.0, 0.0), v(0.9, 0.5, 0.5), M3::ID), 0.15)); // blowhole, shut tight
}

/// Broad breast fins spread for balance.
fn fins(o: &mut Vec<Op>, cfg: &Cfg) {
    let t = cfg.pick(1.7, 1.9);
    for s in [-1.0, 1.0] {
        let (root, mid, tip) = (v(5.6 * s, 2.6, 20.4), v(11.2 * s, 1.0, 22.0), v(15.6 * s, 0.4, 24.6));
        let side = v(-0.3 * s, 0.0, 1.0);
        o.push(add(FlatCone::new(root, mid, 2.3, 3.0, t + 0.7, side).rounded(0.7), 1.0));
        o.push(add(FlatCone::new(mid, tip, 3.0, 1.6, t, side).rounded(0.6), 0.6));
    }
}

/// The seal lies on the snout, holds on with both flippers and keeps the ball up.
fn seal(o: &mut Vec<Op>, cfg: &Cfg) {
    let t = Trunk::new();
    let trunk = [v(0.0, 3.4, 40.6), v(0.0, 0.9, 40.1), v(0.0, -2.5, 41.8), v(0.0, -4.9, 44.0), v(0.0, -5.6, 46.8), SEAL];
    o.push(add(vine(&trunk, &[1.1, 1.9, 2.5, 2.4, 1.75, 1.6]), 0.5));
    let m = basis(NOSE, v(0.0, 1.0, 1.0)); // y: the crown of the head
    let p = |x: f64, y: f64, z: f64| SEAL + m * v(x, y, z);
    o.push(add(Ellipsoid(SEAL, v(2.05, 1.95, 2.1), m), 0.4));
    o.push(add(Ellipsoid(p(0.0, -0.3, 1.7), v(1.2, 1.0, 1.2), m), 0.3));
    o.push(add(Cone(p(0.0, 0.0, 2.0), p(0.0, 0.0, 3.3), 0.85, 0.75), 0.15)); // the nose carries the ball
    o.push(sub(vine(&[p(-0.8, -1.05, 1.9), p(0.0, -1.35, 2.2), p(0.8, -1.05, 1.9)], &[0.2, 0.26, 0.2]), 0.05));
    for s in [-1.0, 1.0] {
        // whisker pads, wide eyes on the ball, brows up
        o.push(add(Sphere(p(0.62 * s, -0.55, 2.45), 0.62), 0.12));
        let e = p(1.05 * s, 0.75, 1.25);
        o.push(add(Sphere(e, 0.72), 0.06));
        o.push(sub(Sphere(e + (NOSE + m * v(0.35 * s, 0.4, 0.0)).unit() * 0.8, cfg.pick(0.34, 0.4)), 0.03));
        o.push(add(vine(&[p(0.45 * s, 1.75, 1.0), p(1.15 * s, 1.65, 0.6), p(1.75 * s, 1.0, 0.4)], &[0.3, 0.36, 0.28]), 0.1));
        // front flippers clamped to the snout
        let (shoulder, palm) = (v(1.7 * s, -4.4, 43.4), t.skin(7.3, 0.0, s, 0.0));
        let elbow = v(3.9 * s, -3.6, 41.2);
        o.push(add(Cone(shoulder, elbow, 1.15, 0.95), 0.3));
        o.push(add(FlatCone::new(elbow, palm + v(0.0, 0.3, -1.0), 0.95, 1.35, cfg.pick(1.0, 1.2), v(0.0, 1.0, 0.45)).rounded(0.35), 0.25));
        // hind flippers in the air
        let heel = v(0.35 * s, 3.4, 40.8);
        o.push(add(FlatCone::new(heel, v(1.7 * s, 5.4, 43.8), 0.75, 1.1, cfg.pick(0.8, 1.1), v(1.0, 0.0, -0.4)).rounded(0.3), 0.25));
    }
    // the ball, with the seams of its panels
    let (c, r) = (p(0.0, 0.0, 5.9), 2.5);
    o.push(add(Sphere(c, r), 0.12));
    for i in 0..3 {
        let a = TAU / 6.0 * f64::from(i) + 0.3;
        o.push(sub(Ring(c, v(a.cos(), a.sin(), 0.25).unit(), r, cfg.pick(0.17, 0.24)), 0.05));
    }
}

/// The tail out of the water, front left; it beats time.
fn tail(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let root = v(-14.2, -12.0, 4.4) + up;
    o.push(add(vine(&[v(-13.4, -9.6, -0.7) + up, v(-13.8, -10.8, 2.0) + up, root], &[2.7, 2.1, 1.5]), 0.5));
    // x along the flukes, y up, z toward the viewer
    let m = basis(v(-0.76, -0.65, 0.12), UP);
    let edge: Vec<[f64; 2]> = FLUKE.into_iter().chain([[0.0, 2.7]]).chain(FLUKE.into_iter().skip(1).rev().map(|[x, y]| [-x, y])).collect();
    let (thick, ray) = (cfg.pick(0.62, 0.8), cfg.pick(0.1, 0.0));
    let f = move |p: V3| {
        let q = m.inv(p - root);
        // the lobes bend back toward their tips
        let z = q[2] + 0.03 * q[0] * q[0];
        let t = thick + 0.55 * step(4.5, 0.0, q[0].abs()) * step(4.0, 0.0, q[1]) - ray * (2.4 * q[0]).sin().powi(8);
        0.8 * ((polygon([q[0], q[1]], &edge) + 0.4).max(z.abs() - t + 0.4) - 0.4)
    };
    o.push(add(Func(f, root - v(7.6, 7.6, 3.0), root + v(7.6, 7.6, 6.6)), 0.4));
}

/// The strokes of a score, in the plane of the board: across, up.
fn digits(score: u8) -> Vec<Vec<[f64; 2]>> {
    let round = |x: f64, y: f64, a: f64, b: f64| linspace(0.0, TAU, 17).map(|t| [x + a * t.sin(), y + b * t.cos()]).collect::<Vec<_>>();
    match score {
        10 => vec![vec![[-1.35, 0.75], [-0.85, 1.2], [-0.85, -1.2]], round(0.55, 0.0, 0.62, 1.15)],
        9 => vec![round(0.0, 0.5, 0.68, 0.7), vec![[0.68, 0.5], [0.6, -0.4], [0.2, -1.25]]],
        _ => vec![vec![[-0.65, 0.95], [-0.1, 1.25], [0.55, 1.0], [0.55, 0.45], [-0.05, 0.08], [0.65, -0.3], [0.65, -0.9], [0.0, -1.25], [-0.7, -0.95]]],
    }
}

/// A penguin that faces -Y, its feet at z = 0, with its score on a stick.
fn penguin(score: u8, cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(v(0.0, 0.0, 3.0), v(2.1, 1.9, 3.1), M3::ID), 0.1),
        add(Cone(v(0.0, 0.0, 4.4), v(0.0, -0.2, 6.2), 1.55, 1.3), 0.4),
        add(Ellipsoid(v(0.0, -0.45, 2.85), v(1.6, 1.62, 2.55), M3::ID), 0.04), // white front
        add(Cone(v(0.0, 1.3, 1.0), v(0.0, 2.7, 0.4), 0.8, cfg.pick(0.4, 0.55)), 0.2),
    ];
    // the 10 is for the audience, the 9 looks up at the act, the 3 looks the audience in the eye
    let gaze = match score {
        10 => v(0.1, -1.0, 0.25),
        9 => v(-0.5, -0.75, 0.45),
        _ => v(0.0, -1.0, 0.0),
    };
    let m = basis(gaze, UP);
    let c = v(0.0, -0.2, 6.5);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Ellipsoid(c, v(1.55, 1.5, 1.6), m), 0.2));
    let r = cfg.pick(0.34, 0.48);
    if score == 10 {
        // cheering
        o.push(add(Cone(p(0.0, 0.1, 1.2), p(0.0, 0.5, 3.0), 0.6, r), 0.1));
        o.push(add(Cone(p(0.0, -0.35, 1.1), p(0.0, -1.0, 2.5), 0.55, r), 0.1));
    } else {
        o.push(add(Cone(p(0.0, -0.05, 1.2), p(0.0, -0.25, 3.0), 0.68, r), 0.1));
        o.push(sub(rod(p(-0.7, -0.15, 2.0), p(0.7, -0.15, 2.0), cfg.pick(0.12, 0.16)), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(v(0.95 * s, -1.1, 0.25), v(0.8, 1.25, 0.5), rot(0.0, 0.0, 14.0 * s)), 0.12));
        let e = p(0.68 * s, 0.5, 1.15);
        o.push(add(Sphere(e, 0.48), 0.05));
        o.push(sub(Sphere(e + (m.0[2] + m.0[0] * (0.3 * s)).unit() * 0.54, cfg.pick(0.22, 0.28)), 0.02));
        if score == 3 {
            o.push(add(rod(p(0.25 * s, 0.75, 1.5), p(1.15 * s, 1.15, 1.05), cfg.pick(0.27, 0.35)), 0.06)); // not amused
        }
    }
    // free flipper: up in the air, at the side, or on the hip
    let t = cfg.pick(0.85, 1.1);
    let wing = |a: V3, b: V3, ra: f64, rb: f64| FlatCone::new(a, b, ra, rb, t, v(0.0, 1.0, 0.0)).rounded(0.3);
    let shoulder = v(1.4, 0.0, 4.6);
    match score {
        10 => o.push(add(wing(shoulder, v(3.7, -0.3, 7.2), 0.9, 0.55), 0.25)),
        9 => o.push(add(wing(shoulder, v(2.6, -0.2, 1.9), 0.9, 0.6), 0.2)),
        _ => {
            o.push(add(wing(shoulder, v(3.3, 0.0, 3.5), 0.85, 0.75), 0.25));
            o.push(add(wing(v(3.3, 0.0, 3.5), v(1.8, -0.5, 2.3), 0.75, 0.55), 0.15));
        }
    }
    // the stick stands on the ice; the other flipper holds it
    let (foot, top) = (v(-3.1, -1.0, -0.4), v(-2.8, -1.0, 10.8));
    o.push(add(rod(foot, top, cfg.pick(0.5, 0.65)), 0.1));
    let grip = foot.lerp(top, 0.52);
    o.push(add(FlatCone::new(v(-1.3, 0.0, 4.6), grip, 0.9, 0.8, t, UP).rounded(0.3), 0.2));
    o.push(add(Sphere(grip, cfg.pick(0.85, 0.95)), 0.12));
    let (y, n) = (v(0.0, 0.55, 0.0), v(0.0, 1.0, 0.0));
    o.push(add(disc(top - y, top + y, 2.35, 2.35, 0.12), 0.05));
    o.push(add(Ring(top - y, n, 2.1, cfg.pick(0.26, 0.34)), 0.03));
    for stroke in digits(score) {
        let pts: Vec<V3> = stroke.iter().map(|&[a, b]| top - y + v(a, 0.0, b)).collect();
        o.push(add(Tube::new(&pts, &vec![cfg.pick(0.28, 0.36); pts.len()], true), 0.03));
    }
    o
}

/// The ice floe with the jury.
fn jury(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let rough = Noise3::new(2.6, SEED);
    let ice = move |p: V3| {
        let z = p[2] - h;
        // broken edge, undercut at the water; a crack across the top
        let side = polygon([p[0], p[1]], &FLOE) + 0.5 * rough.at(v(p[0], p[1], 0.8 * z)) + 0.3 * step(1.3, 0.5, z);
        let crack = 0.4 * bump(p[0] - 9.3 - 0.35 * (p[1] + 12.0) - 0.4 * (1.9 * p[1]).sin(), 0.35);
        0.75 * smax(side, z - ICE + crack - 0.12 * rough.at(v(p[0], p[1], 40.0)), 0.35)
    };
    o.push(add(Func(ice, v(-0.5, -21.5, h - 0.8), v(22.6, 1.0, h + ICE + 0.5)), 0.1));
    for (score, x, y, turn) in [(10, 5.6, -15.2, -5.0), (9, 11.2, -11.4, 15.0), (3, 16.2, -6.2, 35.0)] {
        o.extend(placed(penguin(score, cfg), 1.0, rot(0.0, 0.0, turn), v(x, y, h + ICE - 0.1), 0.0));
    }
}

/// The fee: a bucket of herring on a floe of its own, behind.
fn fee(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(13.2, 12.6, h);
    o.push(add(disc(c - UP * 0.8, c + UP * 1.7, 4.6, 4.1, 0.35), 0.1));
    let (a, b) = (c + UP * 1.5, c + UP * 6.0);
    o.push(add(disc(a, b, 2.2, 2.8, 0.1), 0.05));
    o.push(sub(disc(b - UP * 1.0, b + UP * 1.0, 1.75, 2.0, 0.1), 0.05));
    for (z, r) in [(1.0, 2.33), (3.6, 2.68)] {
        o.push(add(Ring(a + UP * z, UP, r, cfg.pick(0.3, 0.38)), 0.05));
    }
    for i in 0..4 {
        let t = TAU / 4.0 * f64::from(i) + 0.4;
        let d = v(t.cos(), t.sin(), 0.0);
        let (low, bend, end) = (b - UP * 1.6 + d * 0.6, b + UP * 0.7 + d * 1.0, b + UP * 1.9 + d * 1.5);
        o.push(add(vine(&[low, bend, end], &[0.95, 0.8, 0.5]), 0.06));
        let across = v(-t.sin(), t.cos(), 0.0);
        for s in [-1.0, 1.0] {
            let lobe = end + UP * 1.1 + d * 0.3 + across * (0.75 * s);
            o.push(add(FlatCone::new(end, lobe, 0.42, 0.5, cfg.pick(0.7, 1.05), across).rounded(0.2), 0.08));
        }
    }
}

/// Height of the water over the base: a swell, and rings round everything that stands in it.
fn water(x: f64, y: f64) -> f64 {
    let swell = 0.66 + 0.14 * (0.5 * x + 0.85 * y + 0.8 * (0.33 * x).sin()).sin() + 0.08 * (0.75 * x - 0.5 * y).sin();
    let rings = [(-6.1, 5.1, 9.0, 0.24), (-13.6, -10.2, 2.8, 0.42), (13.2, 12.6, 4.6, 0.14)];
    rings.iter().fold(swell, |z, &(a, b, r, tall)| {
        let q = (x - a).hypot(y - b) - r;
        z + tall * (q * 2.9).cos() * step(4.0, 0.0, q) * step(-1.5, 0.0, q)
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut act = Vec::new();
    body(&mut act, cfg);
    fins(&mut act, cfg);
    face(&mut act, cfg);
    seal(&mut act, cfg);
    let mut o = vec![ground(h, r_top, 1.8, water)];
    o.extend(placed(act, 1.0, rot(0.0, 0.0, TURN), UP * h, 0.0));
    tail(&mut o, h, cfg);
    jury(&mut o, h, cfg);
    fee(&mut o, h, cfg);
    // the end of the whale's snout, without seal and ball
    let top = SPINE[8][1] + 0.9 * SPINE[8][3];
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}
