//! Giant Crocodile (#1092), Huge, on the 50 mm base of the other Huge figures: crocodile tears. It sits at the grave of an
//! adventurer, hat in hand, a handkerchief at one eye, and sobs. The deceased looks out between its jaws and objects: he is
//! not dead yet. A plover, the bird that picks crocodiles' teeth, reads the eulogy from his helmet.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{boulder, bump, disc, finish, ground, ramp, spline, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, bounds, rod, smin, sub, Cone, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 10922;
/// Backbone from the seat to the tip of the snout, in the plane of symmetry: y, z over the base top, half width, half depth.
const SPINE: [[f64; 4]; 12] = [
    [9.0, -1.5, 8.6, 8.2],
    [9.0, 5.0, 9.2, 8.6],
    [8.6, 11.0, 9.0, 8.4],
    [7.6, 17.0, 8.2, 7.5],
    [6.4, 22.5, 6.9, 6.1],
    [5.2, 27.2, 5.9, 5.2],
    [3.0, 31.2, 5.5, 4.4],
    [-0.5, 33.2, 5.1, 3.1],
    [-5.0, 33.4, 4.2, 2.3],
    [-9.5, 32.9, 3.3, 1.8],
    [-14.0, 32.7, 3.0, 1.6],
    [-17.3, 33.0, 3.2, 1.8],
];
/// The lower jaw, from the hinge to the chin.
const JAW: [[f64; 4]; 5] =
    [[2.5, 29.0, 4.8, 2.6], [-2.0, 27.2, 4.6, 1.9], [-7.0, 25.0, 3.6, 1.5], [-12.0, 22.8, 2.9, 1.3], [-15.5, 21.4, 2.4, 1.2]];
/// Socket of the left eye over the base top, and its radius: the top of the head.
const ORBIT: V3 = v(2.9, -0.6, 36.0);
const SOCKET: f64 = 1.6;
/// Top of the helmet the plover stands on.
const PULPIT: V3 = v(-15.8, -12.6, 4.7);

/// Where a point lies on a body swept along a line in the plane x = 0: distance to the skin, share of the half width to
/// its left, share of the half depth toward the back, distance along the line.
struct Place {
    d: f64,
    side: f64,
    back: f64,
    s: f64,
}

/// Elliptical sections along a smooth line in the plane x = 0.
struct Swept {
    line: Vec<V3>,
    wide: Vec<f64>,
    deep: Vec<f64>,
}

impl Swept {
    fn new(rows: &[[f64; 4]], h: f64) -> Swept {
        let col = |c: usize| rows.iter().map(|r| r[c]).collect::<Vec<_>>();
        let line = spline(&rows.iter().map(|r| v(0.0, r[0], h + r[1])).collect::<Vec<_>>(), 3);
        let n = line.len();
        Swept { line, wide: ramp(&col(2), n), deep: ramp(&col(3), n) }
    }

    fn place(&self, p: V3) -> Place {
        let mut best = Place { d: f64::INFINITY, side: 0.0, back: 0.0, s: 0.0 };
        let mut run = 0.0;
        for i in 1..self.line.len() {
            let (l, q) = (self.line[i] - self.line[i - 1], p - self.line[i - 1]);
            let len = l.len();
            let u = q.dot(l) / len;
            let t = (u / len).clamp(0.0, 1.0);
            let e = (q[1] * l[2] - q[2] * l[1]) / len;
            let w = self.wide[i - 1] + (self.wide[i] - self.wide[i - 1]) * t;
            let k = self.deep[i - 1] + (self.deep[i] - self.deep[i - 1]) * t;
            let past = u - t * len;
            let k0 = (p[0] / w).hypot(e / k).hypot(past / k);
            let k1 = (p[0] / (w * w)).hypot(e / (k * k)).hypot(past / (k * k)) + 1e-6;
            let d = (k0 * (k0 - 1.0) / k1).max(-w.min(k));
            if d < best.d {
                best = Place { d, side: p[0] / w, back: e / k, s: run + t * len };
            }
            run += len;
        }
        best
    }
}

/// Parts blended into one skin with small pebbled scales.
fn hide(parts: Vec<Box<dyn Prim>>, k: f64, seed: u64, cfg: &Cfg) -> Op {
    let (lo, hi) = bounds(parts.iter().map(|p| p.bbox()));
    let (scale, amp) = (Noise3::new(cfg.pick(0.7, 1.1), seed), cfg.pick(0.11, 0.13));
    let f = move |p: V3| {
        let d = parts.iter().map(|q| q.at(p)).reduce(|a, b| smin(a, b, k)).unwrap_or(f64::INFINITY);
        if d.abs() > 1.0 {
            return 0.85 * d;
        }
        0.85 * (d + amp * scale.at(p))
    };
    add(Func(f, lo - V3::splat(0.6), hi + V3::splat(0.6)), 0.6)
}

/// Trunk, head and lower jaw: rows of keeled plates down the back, broad bands across the belly.
fn body(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let (trunk, jaw) = (Swept::new(&SPINE, h), Swept::new(&JAW, h));
    let scale = Noise3::new(cfg.pick(0.7, 1.1), SEED);
    let (pebble, plate, groove) = (cfg.pick(0.09, 0.1), cfg.pick(0.6, 0.65), cfg.pick(0.3, 0.36));
    let f = move |p: V3| {
        let (a, b) = (trunk.place(p), jaw.place(p));
        let mut d = a.d;
        if d.abs() < 2.0 {
            let on_trunk = step(31.0, 27.0, a.s);
            // angle round the body: 0 on the back, half a turn on the belly
            let round = a.side.atan2(a.back);
            // plates, in columns to both sides of the backbone; each has a keel along it
            let (row, col) = (a.s / 2.5, round / 0.4);
            let (u, w) = (row - row.floor() - 0.5, col - col.floor() - 0.5);
            let hump = (1.0 - (2.05 * u).powi(2) - (2.05 * w).powi(2)).max(0.0);
            let back = step(1.5, 1.1, round.abs());
            d -= plate * on_trunk * back * hump * (0.65 + 0.35 * bump(w, 0.22));
            // bands of the belly, with a seam to each side of the middle
            let belly = step(2.0, 2.3, round.abs()) * on_trunk;
            let band = a.s / 2.1;
            let seams = bump(band - band.round(), 0.16).max(bump(a.side.abs() - 0.27, 0.045));
            d += groove * belly * seams;
            d += pebble * scale.at(p) * (1.0 - belly) * (1.0 - 0.6 * hump * back * on_trunk);
        }
        let low = b.d + pebble * scale.at(p) * step(0.4, 0.0, b.back);
        0.75 * smin(d, low, 0.9)
    };
    o.push(add(Func(f, v(-10.0, -19.8, h - 0.8), v(10.0, 18.8, h + 37.2)), 0.3));
}

/// Teeth along both jaws, longer and shorter in turn. They stand clear of the passenger in the middle.
fn teeth(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let at = |rows: &[[f64; 4]], y: f64| {
        let i = (1..rows.len() - 1).find(|&i| y > rows[i][0]).unwrap_or(rows.len() - 1);
        let (a, b) = (rows[i - 1], rows[i]);
        let t = ((a[0] - y) / (a[0] - b[0])).clamp(0.0, 1.0);
        [1, 2, 3].map(|c| a[c] + (b[c] - a[c]) * t)
    };
    let tip = cfg.pick(0.2, 0.45);
    for s in [-1.0, 1.0] {
        for (i, y) in linspace(-3.6, -17.2, cfg.choose(9, 6)).enumerate() {
            let [z, w, k] = at(&SPINE, y);
            let long = if i % 2 == 0 { 1.9 } else { 1.3 };
            let a = v((w - 0.55) * s, y, h + z - 0.55 * k);
            o.push(add(Cone(a, v(a[0] + 0.12 * s, y - 0.15, h + z - 0.75 * k - long), cfg.pick(0.62, 0.72), tip), 0.08));
        }
        for (i, y) in linspace(-4.6, -15.2, cfg.choose(7, 5)).enumerate() {
            let [z, w, k] = at(&JAW, y);
            let long = if i % 2 == 0 { 1.3 } else { 1.8 };
            let a = v((w - 0.5) * s, y, h + z + 0.45 * k);
            o.push(add(Cone(a, v(a[0] + 0.15 * s, y - 0.3, h + z + 0.65 * k + long), cfg.pick(0.6, 0.72), tip), 0.08));
        }
        // front teeth
        o.push(add(Cone(v(1.0 * s, -18.0, h + 32.3), v(1.1 * s, -18.4, h + 30.0), cfg.pick(0.6, 0.7), tip), 0.08));
        o.push(add(Cone(v(0.75 * s, -16.0, h + 21.7), v(0.8 * s, -16.7, h + 23.8), cfg.pick(0.58, 0.68), tip), 0.08));
    }
}

/// Eyes full of tears, brows drawn up in the middle, streams down the cheeks.
fn face(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    for s in [-1.0, 1.0] {
        let m = |q: V3| v(q[0] * s, q[1], q[2]) + up;
        // muscle at the corner of the jaws
        o.push(add(Ellipsoid(m(v(4.5, 0.9, 30.2)), v(1.4, 2.5, 2.3), M3::ID), 0.6));
        o.push(add(Sphere(m(ORBIT), SOCKET), 0.6));
        let look = v(0.5 * s, -0.8, 0.12).unit();
        let e = m(ORBIT) + look * 0.75;
        o.push(add(Sphere(e, 1.3), 0.08));
        let slit = e + look * 1.3;
        let r = cfg.pick(0.22, 0.32);
        o.push(sub(Cone(slit - UP * 0.65, slit + UP * 0.65, r, r), 0.03));
        // brow and lower lid
        o.push(add(vine(&[v(1.5, -1.9, 37.5), v(2.7, -2.1, 37.2), v(4.7, -1.0, 36.3)].map(m), &[0.5, 0.65, 0.45]), 0.2));
        let across = UP.cross(look);
        let lid = [-1.0, 0.0, 1.0].map(|x: f64| e + (look * (0.9 - 0.3 * x.abs()) + across * (0.75 * x) - UP * (0.65 - 0.2 * x.abs())).unit() * 1.3);
        o.push(add(vine(&lid, &[0.35, 0.5, 0.35]), 0.12));
        // tears down the cheek, a drop at the end of each stream
        let run = [v(4.2, -2.0, 35.0), v(4.9, -1.9, 32.9), v(5.3, -0.9, 31.0), v(5.6, -0.4, 28.8), v(5.3, -0.4, 26.8)].map(m);
        o.push(add(vine(&run, &[0.55, 0.6, 0.55, 0.65, 0.8]), 0.08));
        o.push(add(Sphere(run[4] - UP * 0.2, 1.0), 0.1));
        let run = [v(3.0, -2.8, 35.4), v(3.4, -4.3, 34.8), v(3.9, -5.6, 33.6), v(3.8, -6.6, 32.5)].map(m);
        o.push(add(vine(&run, &[0.45, 0.5, 0.55, 0.8]), 0.08));
    }
    // nostrils on their dome, wrinkles behind it
    o.push(add(Ellipsoid(v(0.0, -16.8, 34.6) + up, v(2.1, 1.7, 0.95), M3::ID), 0.4));
    for s in [-1.0, 1.0] {
        o.push(sub(Ellipsoid(v(0.85 * s, -17.3, 35.4) + up, v(0.36, 0.62, 0.6), rot(0.0, 0.0, 25.0 * s)), 0.08));
    }
    for (y, z) in [(-13.4, 34.5), (-11.8, 34.7), (-10.2, 34.85)] {
        let fold = [v(-1.7, y + 0.5, z - 0.3) + up, v(0.0, y, z) + up, v(1.7, y + 0.5, z - 0.3) + up];
        o.push(add(vine(&fold, &[0.3, 0.45, 0.3]), 0.2));
    }
}

/// Hand or foot with clawed toes. `d`: where the toes point, `back`: the way its back faces.
fn paw(o: &mut Vec<Op>, c: V3, d: V3, back: V3, s: f64, n: usize, cfg: &Cfg) {
    let m = basis(d, back);
    o.push(add(Ellipsoid(c, v(1.7, 1.05, 1.8) * s, m), 0.4));
    for a in linspace(-36.0, 36.0, n) {
        let (x, z) = a.to_radians().sin_cos();
        let at = |r: f64, y: f64| c + m * v(r * x, y, r * z) * s;
        let r = cfg.pick(0.55, 0.62);
        o.push(add(Tube::new(&[at(0.8, 0.1), at(2.3, 0.3), at(3.2, -0.15)], &[r + 0.15, r + 0.05, r], true), 0.15));
        o.push(add(Cone(at(3.1, 0.05), at(4.3, -0.45), cfg.pick(0.42, 0.52), cfg.pick(0.2, 0.42)), 0.05));
    }
}

/// Hind legs, arms and the tail round its left side.
fn limbs(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let mut parts: Vec<Box<dyn Prim>> = Vec::new();
    for s in [-1.0, 1.0] {
        let leg = [v(6.6 * s, 7.0, 4.6), v(10.4 * s, -1.2, 7.6), v(9.5 * s, -4.2, 1.9)].map(|q| q + up);
        parts.push(Box::new(Cone(leg[0], leg[1], 4.0, 2.7)));
        parts.push(Box::new(Cone(leg[1], leg[2], 2.6, 1.6)));
    }
    // the right arm holds the hat to the breast, the left one the handkerchief to the eye
    for (arm, r) in [
        ([v(-6.0, 4.2, 21.5), v(-10.8, 0.8, 16.0), v(-5.6, -2.0, 14.0)], [2.5, 1.7, 1.2]),
        ([v(6.0, 4.2, 22.5), v(10.6, -0.6, 23.6), v(7.6, -2.4, 31.6)], [2.5, 1.7, 1.15]),
    ] {
        parts.push(Box::new(Tube::new(&arm.map(|q| q + up), &r, true)));
    }
    let tail = [v(1.5, 14.0, 4.2), v(9.0, 17.0, 3.1), v(15.8, 13.2, 2.3), v(19.4, 6.4, 1.7), v(19.8, -1.0, 1.3), v(17.4, -7.6, 1.0)].map(|q| q + up);
    parts.push(Box::new(vine(&tail, &[4.6, 3.6, 2.6, 1.9, 1.35, 0.8])));
    o.push(hide(parts, 0.7, SEED + 1, cfg));
    for s in [-1.0, 1.0] {
        paw(o, v(9.6 * s, -5.0, 1.0) + up, v(0.12 * s, -1.0, 0.0), UP, 1.0, 4, cfg);
    }
    paw(o, v(-5.1, -2.5, 13.8) + up, v(0.5, -0.84, 0.05), v(-0.84, -0.5, 0.15), 0.8, 4, cfg);
    paw(o, v(7.1, -2.7, 32.4) + up, v(-0.6, -0.1, 0.8), v(0.5, -0.8, 0.3), 0.75, 4, cfg);
    // band of mourning on the right arm
    let (c, axis) = (v(-8.5, 2.45, 18.65) + up, v(-4.8, -3.4, -5.5).unit());
    o.push(add(disc(c - axis * 0.9, c + axis * 0.9, 2.45, 2.3, 0.2), 0.05));
    // crest of the tail: two rows of plates that run together
    let line = spline(&tail, 6);
    let girth = ramp(&[4.6, 3.6, 2.6, 1.9, 1.35, 0.8], line.len());
    let t = cfg.pick(0.85, 1.1);
    for i in (3..line.len() - 2).step_by(2) {
        let along = (line[i + 1] - line[i - 1]).unit();
        let across = UP.cross(along).unit();
        let k = i as f64 / line.len() as f64;
        let rows = if k < 0.5 { vec![-0.42, 0.42] } else { vec![0.0] };
        for x in rows {
            let out = (UP + across * x).unit();
            let root = line[i] + out * (girth[i] - 0.45);
            let plate = FlatCone::new(root, root + out * (2.4 - 0.9 * k) + along * 0.5, 1.05 - 0.2 * k, cfg.pick(0.3, 0.5), t, along);
            o.push(add(plate.rounded(0.25), 0.15));
        }
    }
}

/// The top hat at its breast and the handkerchief at its eye.
fn mourning(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let b = Local { c: v(-1.4, 0.6, 14.0) + UP * h, r: basis(v(0.05, -1.0, 0.1), UP), s: 1.0 };
    let turned = |z0: f64, z1: f64, r0: f64, r1: f64| disc(b.p(v(0.0, 0.0, z0)), b.p(v(0.0, 0.0, z1)), r0, r1, 0.2);
    o.push(add(turned(-1.0, 1.1, 4.0, 4.1), 0.1));
    o.push(add(turned(0.6, 6.4, 2.45, 2.85), 0.15));
    o.push(add(turned(1.0, 2.4, 2.8, 2.85), 0.04)); // ribbon
    o.push(sub(turned(6.1, 7.0, 2.1, 2.15), 0.1)); // sunken top
    // cloth bunched up in the fingers
    let folds = Noise3::new(1.5, SEED + 2);
    let c = v(5.0, -2.7, 34.6) + UP * h;
    let knot = Ellipsoid(c, v(2.0, 1.5, 1.9), M3::ID);
    let f = move |p: V3| 0.75 * (knot.at(p) + 0.35 * folds.at(p));
    o.push(add(Func(f, c - V3::splat(2.6), c + V3::splat(2.6)), 0.15));
    // its lower end hangs from the hand in waves, down to the forearm
    let (top, thick) = (v(8.0, -3.5, 32.6) + UP * h, cfg.pick(0.45, 0.58));
    let sheet = move |p: V3| {
        let q = p - top;
        let fall = (-q[2] / 7.0).clamp(0.0, 1.0);
        let half = 1.1 + 1.6 * fall;
        let y = q[1] - (0.35 + 0.35 * fall) * (2.3 * q[0]).sin() - 0.9 * fall;
        let hem = thick + 0.18 * step(0.84, 0.92, fall);
        0.65 * (y.abs() - hem).max(q[0].abs() - half).max(-q[2] - 7.0).max(q[2] - 0.6)
    };
    o.push(add(Func(sheet, top + v(-2.9, -1.4, -7.2), top + v(2.9, 2.4, 0.8)), 0.12));
}

/// The deceased, who sees it differently. He lies on the tongue with his head between the jaws.
fn deceased(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    o.push(add(Ellipsoid(v(0.0, -6.4, 26.2) + up, v(2.3, 5.0, 0.9), rot(24.0, 0.0, 0.0)), 0.2));
    o.push(add(Cone(v(0.0, -2.0, 28.7) + up, v(0.0, -7.8, 27.1) + up, 1.7, 1.65), 0.15));
    o.push(add(Ellipsoid(v(0.0, -7.8, 27.1) + up, v(2.2, 1.2, 1.35), M3::ID), 0.3));
    let head = v(0.0, -10.8, 28.1) + up;
    o.push(add(rod(v(0.0, -7.8, 27.3) + up, head, 0.85), 0.15));
    let r = cfg.pick(0.7, 0.8);
    // one arm leans on the jaw, the other raises a point of order beside the snout
    let rest = [v(-1.8, -7.8, 27.1), v(-3.2, -9.7, 25.6), v(-1.8, -12.3, 24.4)].map(|q| q + up);
    o.push(add(Tube::new(&rest, &[r + 0.2, r + 0.05, r], true), 0.12));
    o.push(add(Ellipsoid(rest[2], v(0.95, 1.0, 0.75), M3::ID), 0.1));
    let point = [v(1.8, -7.8, 27.1), v(4.0, -9.9, 25.8), v(5.3, -11.6, 28.4)].map(|q| q + up);
    o.push(add(Tube::new(&point, &[r + 0.2, r + 0.05, r], true), 0.12));
    o.push(add(Sphere(point[2], 0.95), 0.1));
    let f = cfg.pick(0.38, 0.52);
    o.push(add(Cone(point[2], point[2] + v(0.15, -0.1, 2.7), f + 0.06, f), 0.08));
    o.push(add(rod(point[2], point[2] + v(-0.6, -0.9, 0.6), f), 0.08)); // thumb
    // face: brows down, mouth open under a moustache
    let gaze = v(0.05, -1.0, 0.12).unit();
    let m = basis(gaze, UP);
    let p = |x: f64, y: f64, z: f64| head + m * v(x, y, z);
    o.push(add(Ellipsoid(head, v(1.65, 1.8, 1.75), m), 0.1));
    o.push(add(Ellipsoid(p(0.0, -0.05, 1.85), v(0.38, 0.5, 0.45), m), 0.1));
    o.push(sub(Ellipsoid(p(0.0, -1.1, 1.5), v(0.62, 0.42, 0.6), m), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(vine(&[p(0.1 * s, -0.55, 1.75), p(0.8 * s, -0.65, 1.55), p(1.5 * s, -0.25, 1.15)], &[0.34, 0.36, 0.3]), 0.06));
        let e = p(0.65 * s, 0.4, 1.4);
        o.push(add(Sphere(e, 0.48), 0.04));
        o.push(sub(Sphere(e + (gaze + UP * 0.3).unit() * 0.52, cfg.pick(0.22, 0.28)), 0.02));
        o.push(add(rod(p(0.3 * s, 0.75, 1.65), p(1.2 * s, 1.1, 1.05), cfg.pick(0.27, 0.34)), 0.05));
        o.push(add(Ellipsoid(p(1.65 * s, -0.05, 0.0), v(0.4, 0.6, 0.45), m), 0.08));
        o.push(add(Sphere(p(1.15 * s, 0.9, -0.3), 0.75), 0.15)); // hair round the bald crown
    }
}

/// The headstone (knife and fork for an epitaph) and the mound with its flowers.
fn grave(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let b = Local { c: v(0.3, -9.4, 0.0) + up, r: rot(-2.0, 0.0, 3.0), s: 1.0 };
    let half = 1.0;
    let stone = move |p: V3| {
        let q = b.inv(p);
        // straight sides under a round top, with a chamfer
        let e = if q[2] > 5.4 { q[0].hypot(q[2] - 5.4) - 3.9 } else { q[0].abs() - 3.9 };
        let t = q[1].abs() - half;
        0.95 * e.max(t).max((e + t + 0.35) * 0.7071).max(-1.0 - q[2])
    };
    o.push(add(Func(stone, b.c - v(4.5, 2.2, 1.2), b.c + v(4.5, 2.2, 9.8)), 0.1));
    let r = cfg.pick(0.27, 0.34);
    let mut carve = |pts: &[[f64; 2]], r: f64| {
        let line: Vec<V3> = pts.iter().map(|q| b.p(v(q[0], -half, q[1]))).collect();
        o.push(sub(Tube::new(&line, &vec![r; line.len()], true), 0.03));
    };
    let bowl = |x: f64| [[x, 7.6], [x + 0.75, 7.55], [x + 1.05, 7.15], [x + 0.75, 6.75], [x, 6.7]];
    carve(&[[-2.4, 5.8], [-2.4, 7.6]], r);
    carve(&bowl(-2.4), r);
    carve(&[[-2.0, 6.7], [-1.35, 5.8]], r);
    carve(&[[0.0, 5.8], [0.0, 7.6]], r);
    carve(&[[1.3, 5.8], [1.3, 7.6]], r);
    carve(&bowl(1.3), r);
    // knife from the lower left, fork from the lower right
    carve(&[[-1.9, 1.7], [-0.6, 2.9]], r + 0.08);
    carve(&[[-0.3, 3.2], [1.9, 5.1]], r + 0.14);
    carve(&[[1.9, 1.7], [-0.9, 4.1]], r);
    carve(&[[-1.35, 3.6], [-0.45, 4.65]], r);
    for q in cfg.choose(vec![[-1.35, 3.6], [-0.9, 4.12], [-0.45, 4.65]], vec![[-1.35, 3.6], [-0.45, 4.65]]) {
        carve(&[q, [q[0] - 0.85, q[1] + 0.72]], r);
    }
    // the mound, of clods
    let clods = Noise3::new(1.3, SEED + 4);
    let mound = Ellipsoid(v(0.2, -15.4, -0.2) + up, v(4.6, 5.2, 2.1), M3::ID);
    let f = move |p: V3| 0.8 * (mound.at(p) + 0.28 * clods.at(p));
    o.push(add(Func(f, v(-5.0, -21.2, -0.6) + up, v(5.4, -9.6, 2.6) + up), 0.3));
    for (x, y, tall, lean) in [(-1.9, -16.4, 2.2, -0.5), (2.1, -16.0, 2.4, 0.5), (0.3, -18.4, 1.9, 0.1)] {
        let (root, top) = (v(x, y, 1.0) + up, v(x + lean, y - 0.4, 1.0 + tall) + up);
        o.push(add(Cone(root, top, cfg.pick(0.5, 0.62), cfg.pick(0.42, 0.55)), 0.15));
        let m = basis(v(0.4 * lean, -0.75, 0.6), UP);
        for i in 0..5 {
            let (c, s) = (std::f64::consts::TAU * f64::from(i) / 5.0).sin_cos();
            o.push(add(Ellipsoid(top + m * v(0.85 * c, 0.85 * s, 0.0), v(0.6, 0.6, cfg.pick(0.42, 0.52)), m), 0.05));
        }
        o.push(add(Sphere(top + m * v(0.0, 0.0, 0.35), 0.5), 0.03));
    }
}

/// The helmet of the deceased, bitten, and the plover on it with the eulogy.
fn plover(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let turn = rot(0.0, 0.0, 28.0);
    let b = Local { c: PULPIT.with_z(0.3) + UP * h, r: turn, s: 1.0 };
    o.push(add(b.ball(v(0.0, 0.0, 0.7), v(2.9, 3.2, 3.8)), 0.1));
    o.push(add(Ring(b.p(v(0.0, 0.0, 0.8)), UP, 3.0, cfg.pick(0.5, 0.58)), 0.08));
    o.push(add(vine(&[v(0.0, -3.3, 0.9), v(0.0, -2.95, 2.5), v(0.0, -1.7, 3.95), v(0.0, 0.0, 4.4), v(0.0, 2.0, 3.8)].map(|q| b.p(q)), &[0.5, 0.5, 0.45, 0.42, 0.4]), 0.08));
    for s in [-1.0, 1.0] {
        // eye slit; the marks of two teeth
        o.push(sub(b.cone(v(0.75 * s, -3.0, 2.2), v(1.9 * s, -2.4, 2.2), cfg.pick(0.34, 0.4), cfg.pick(0.34, 0.4)), 0.04));
        o.push(sub(b.sphere(v(2.75, 0.9 * s + 0.4, 2.2), 0.62), 0.06));
    }
    let b = Local { c: PULPIT + UP * h, r: turn, s: 1.0 };
    o.push(add(b.ell(v(0.0, 0.5, 3.3), v(1.75, 2.5, 1.85), rot(-24.0, 0.0, 0.0)), 0.1));
    o.push(add(b.cone(v(0.0, -0.4, 4.0), v(0.0, -0.9, 6.3), 1.35, 1.0), 0.3));
    o.push(add(b.ball(v(0.0, -1.0, 6.8), v(1.4, 1.55, 1.35)), 0.15));
    let r = cfg.pick(0.45, 0.58);
    // the bill, open: it reads aloud
    o.push(add(b.cone(v(0.0, -2.2, 6.9), v(0.0, -4.2, 7.15), 0.6, cfg.pick(0.3, 0.45)), 0.1));
    o.push(add(b.cone(v(0.0, -2.1, 6.5), v(0.0, -3.6, 5.75), 0.5, cfg.pick(0.3, 0.45)), 0.1));
    // clerical collar with its two bands
    o.push(add(Ring(b.p(v(0.0, -0.75, 5.35)), (turn * v(0.0, -0.2, 1.0)).unit(), 1.15, cfg.pick(0.42, 0.52)), 0.05));
    let tail = FlatCone::new(b.p(v(0.0, 2.0, 2.7)), b.p(v(0.0, 4.9, 2.0)), 1.0, 1.1, cfg.pick(0.8, 1.1), b.r * v(1.0, 0.0, 0.0));
    o.push(add(tail.rounded(0.3), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(b.cone(v(0.35 * s, -1.9, 4.9), v(0.6 * s, -1.75, 3.6), r, r), 0.05));
        let e = v(0.85 * s, -1.75, 7.2);
        o.push(add(b.sphere(e, 0.5), 0.05));
        o.push(sub(b.sphere(e + v(0.35 * s, -0.4, -0.05), cfg.pick(0.24, 0.3)), 0.02));
        // the stripe over the eye
        o.push(add(b.cone(v(0.6 * s, -2.0, 7.85), v(1.35 * s, -0.6, 7.6), cfg.pick(0.28, 0.36), cfg.pick(0.28, 0.36)), 0.06));
        o.push(add(b.cone(v(0.8 * s, 0.4, 2.2), v(0.8 * s, 0.0, 0.0), r + 0.1, r), 0.12));
        for x in [-0.6, 0.0, 0.6] {
            o.push(add(b.cone(v(0.8 * s, 0.0, 0.0), v(0.8 * s + x, -1.3, -0.1), r, r - 0.05), 0.08));
        }
        // a wing under each half of the book
        let (shoulder, tip) = (b.p(v(1.6 * s, 0.1, 4.0)), b.p(v(1.5 * s, -3.3, 2.7)));
        o.push(add(FlatCone::new(shoulder, tip, 1.25, 0.75, cfg.pick(0.9, 1.15), b.r * v(0.0, 0.35, 1.0)).rounded(0.3), 0.15));
        let leaf = rot(-38.0, 0.0, 0.0) * rot(0.0, -14.0 * s, 0.0);
        o.push(add(b.cuboid(v(0.0, -3.6, 3.0) + leaf * v(1.05 * s, 0.0, 0.0), v(1.15, 1.35, cfg.pick(0.42, 0.55)), 0.1, leaf), 0.05));
    }
}

/// A wreath against a stone, reeds, grass.
fn bank(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let mut g = Rng::new(SEED + 7);
    o.push(add(boulder(v(13.6, -14.2, 1.0) + up, v(3.0, 2.6, 4.2), &mut g, 24), 0.1));
    let (c, m) = (v(12.8, -16.5, 3.1) + up, basis(v(0.12, -0.92, 0.36), UP));
    o.push(add(Ring(c, m.0[2], 2.3, 0.7), 0.1));
    let n = cfg.choose(15, 11);
    for i in 0..n {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        let (out, along) = (m * v(a.cos(), a.sin(), 0.0), m * v(-a.sin(), a.cos(), 0.0));
        for x in [-0.6, 0.6] {
            let leaf = basis(along + out * (0.9 * x), m.0[2]);
            o.push(add(Ellipsoid(c + out * (2.3 + x) + m.0[2] * 0.35, v(0.52, 0.5, 1.05), leaf), 0.05));
        }
    }
    // bow and ends of its ribbon
    let knot = c + m * v(0.0, -2.2, 0.9);
    o.push(add(Sphere(knot, 0.65), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(knot + m * v(1.1 * s, 0.35, 0.0), v(1.05, 0.65, 0.55), m * rot(0.0, 0.0, 18.0 * s)), 0.08));
        let end = FlatCone::new(knot, knot + v(0.9 * s, -0.7, -1.3), 0.45, 0.6, cfg.pick(0.8, 1.1), v(1.0, 0.0, 0.0));
        o.push(add(end.rounded(0.2), 0.08));
    }
    // reeds behind its right side
    for (x, y, tall, lean, head) in [(-15.0, 13.4, 15.5, -0.9, true), (-17.2, 11.0, 12.0, -1.4, true), (-13.6, 15.4, 9.5, 0.5, false)] {
        let at = |t: f64| v(x + lean * t * t, y + 0.6 * t * t, tall * t) + up;
        let r = cfg.pick(0.55, 0.68);
        o.push(add(vine(&[at(0.0) - UP * 0.3, at(0.35), at(0.7), at(1.0)], &[r + 0.25, r + 0.1, r, r - 0.08]), 0.15));
        if head {
            o.push(add(rod(at(0.72), at(0.9), 1.05), 0.1));
        }
    }
    for (x, y, dx, dy, tall) in [(-14.2, 13.2, 2.0, -1.2, 6.5), (-16.4, 12.6, -1.6, -1.0, 7.5), (-15.4, 14.4, -0.6, 1.4, 5.5)] {
        let blade = [v(x, y, -0.2) + up, v(x + 0.35 * dx, y + 0.35 * dy, 0.6 * tall) + up, v(x + dx, y + dy, tall) + up];
        o.push(add(vine(&blade, &[0.8, 0.68, cfg.pick(0.35, 0.48)]), 0.12));
    }
    o.push(add(Ellipsoid(v(-15.2, 13.2, 0.0) + up, v(3.4, 3.0, 1.1), M3::ID), 0.4));
    for (x, y, s) in [(-20.4, -4.0, 1.6), (-19.4, 3.4, 1.2), (6.8, -18.6, 1.1), (20.6, -9.8, 1.0)] {
        o.push(add(boulder(v(x, y, 0.2) + up, v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y) in [(-4.3, -9.4), (4.9, -9.6), (-18.6, -1.2), (-8.4, -17.4), (16.6, -9.6), (-6.4, 19.8)] {
        for _ in 0..cfg.choose(6, 4) {
            let a = g.uniform(0.0, 6.28);
            let root = v(x + 0.6 * a.cos(), y + 0.6 * a.sin(), 0.0) + up;
            let tip = root + v(1.0 * a.cos(), 1.0 * a.sin(), g.uniform(1.6, 2.7));
            o.push(add(Cone(root, tip, cfg.pick(0.46, 0.6), cfg.pick(0.28, 0.45)), 0.1));
        }
    }
}

/// Soft mud of the bank, with a puddle of tears beside the grave.
fn mud(x: f64, y: f64) -> f64 {
    let soil = 0.42 + 0.14 * (0.5 * x + 0.9 * (0.38 * y).sin()).sin() + 0.1 * (0.65 * y - 0.4 * x).sin() + 0.05 * (1.8 * x + 1.4 * y).sin();
    let q = ((x + 7.8) / 2.6).hypot((y + 13.6) / 2.4);
    // the water is level but for its rings
    let pool = 0.2 + 0.09 * (7.0 * q).cos() * step(1.0, 0.7, q);
    soil + (pool - soil) * step(1.1, 0.9, q) + 0.2 * bump(q - 1.15, 0.25)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![ground(h, r_top, 1.3, mud)];
    body(&mut o, h, cfg);
    limbs(&mut o, h, cfg);
    teeth(&mut o, h, cfg);
    face(&mut o, h, cfg);
    mourning(&mut o, h, cfg);
    deceased(&mut o, h, cfg);
    grave(&mut o, h, cfg);
    plover(&mut o, h, cfg);
    bank(&mut o, h, cfg);
    // the top of the eye sockets, brows left out
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", ORBIT[2] + SOCKET)])
}
