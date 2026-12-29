//! Giant Shark (#1093), Huge, on the 50 mm base of the other Huge figures: fetch. A merfolk child threw a stick; the shark
//! brought a fishing boat instead, with the fisherman and his cat still in it. It begs with drooping fins and wags its tail,
//! while the child points at it: drop it. The stick floats in front, forgotten.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::insect::polygon;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{boulder, bump, finish, ground, ramp, spline, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, smin, sub, Cone, Ellipsoid, Func, Local, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 10933;
/// Backbone from below the water to the nose, in the plane of symmetry: y, z over the base top, half width, half depth.
const SPINE: [[f64; 4]; 10] = [
    [8.5, -1.5, 9.2, 8.8],
    [8.0, 5.0, 9.3, 9.0],
    [6.5, 12.0, 9.0, 8.8],
    [4.5, 19.0, 8.4, 8.0],
    [1.5, 25.5, 7.7, 6.8],
    [-3.0, 30.5, 7.2, 5.2],
    [-8.0, 32.8, 6.6, 4.0],
    [-13.0, 33.2, 5.4, 3.2],
    [-17.5, 32.6, 3.6, 2.2],
    [-20.0, 32.0, 1.8, 1.3],
];
/// Outline of the back fin (y, z), its tip toward the water, with old notches in the rear edge.
const BACK_FIN: [[f64; 2]; 11] = [
    [7.0, 28.0], [13.5, 26.6], [18.8, 22.8], [22.0, 17.8], [22.3, 16.0], [20.6, 15.8], [19.0, 17.6], [17.6, 16.4], [15.6, 15.4], [12.0, 14.0], [7.0, 14.0],
];
/// Middle of the keel over the base top.
const BOAT: V3 = v(0.0, -11.8, 24.4);
/// Height of the gunwale over the keel, amidships.
const DEPTH: f64 = 5.4;
/// Head of the merfolk child.
const CHILD: V3 = v(-12.8, -14.4, 13.0);
/// The stick: its two ends.
const STICK: [V3; 2] = [v(3.6, -20.2, 0.95), v(14.4, -16.2, 1.15)];
/// Root of the tail fin, out of the water.
const TAIL: V3 = v(18.0, 6.2, 5.6);

/// Trunk and head, with the back fin.
fn body(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let col = |c: usize| SPINE.map(|r| r[c]);
    let line = spline(&SPINE.map(|r| v(0.0, r[0], h + r[1])), 3);
    let (wide, deep) = (ramp(&col(2), line.len()), ramp(&col(3), line.len()));
    let (rough, thick) = (Noise3::new(0.6, SEED), cfg.pick(0.8, 0.95));
    let (grain, slit) = (cfg.pick(0.05, 0.0), cfg.pick(0.36, 0.45));
    let f = move |p: V3| {
        // the nearest piece of the backbone, as an elliptical tube; e: toward the back of the animal
        let (mut d, mut back, mut at) = (f64::INFINITY, 0.0, 0.0);
        for i in 1..line.len() {
            let (a, b) = (line[i - 1], line[i]);
            let (l, q) = (b - a, p - a);
            let len = l.len();
            let u = q.dot(l) / len;
            let t = (u / len).clamp(0.0, 1.0);
            let e = (q[1] * l[2] - q[2] * l[1]) / len;
            let (w, k) = (wide[i - 1] + (wide[i] - wide[i - 1]) * t, deep[i - 1] + (deep[i] - deep[i - 1]) * t);
            let past = u - t * len;
            let k0 = (p[0] / w).hypot(e / k).hypot(past / k);
            let k1 = (p[0] / (w * w)).hypot(e / (k * k)).hypot(past / (k * k)) + 1e-6;
            let near = (k0 * (k0 - 1.0) / k1).max(-w.min(k));
            if near < d {
                (d, back, at) = (near, e / k, i as f64 - 1.0 + t);
            }
        }
        // denticles on the back; a crease along the side where the dark skin ends
        d += grain * step(0.0, 0.35, back) * rough.at(p);
        d += 0.1 * bump(back + 0.05, 0.08) * step(24.0, 20.0, at);
        // five gill slits on each side, above the collar
        if at > 9.8 && at < 15.0 {
            let row = step(-0.7, -0.5, back) * step(0.45, 0.25, back);
            d += row * (0..5).map(|i| slit * bump(at - 10.8 - 0.62 * f64::from(i) - 0.3 * back, 0.17)).sum::<f64>();
        }
        let q = [p[1], p[2] - h];
        let fin = (polygon(q, &BACK_FIN) + 0.3).max(p[0].abs() - thick - 0.07 * (17.0 - q[0]).max(0.0) + 0.3) - 0.3;
        0.85 * smin(d, fin, 1.2)
    };
    o.push(add(Func(f, v(-10.0, -22.0, h - 0.8), v(10.0, 23.0, h + 38.5)), 0.3));
    // the end of a harpoon in the back, with a scrap of its line: an old story
    let (a, b) = (v(-4.0, 8.0, 23.0) + UP * h, v(-7.6, 16.4, 29.6) + UP * h);
    let r = cfg.pick(0.6, 0.72);
    o.push(add(rod(a, b, r), 0.15));
    let run = (b - a).unit();
    o.push(add(Ring(b - run * 1.4, run, r + 0.2, cfg.pick(0.42, 0.52)), 0.05));
    // scars across the snout
    for (x, y) in [(1.2, -14.2), (2.4, -13.4)] {
        o.push(sub(vine(&[v(x - 1.6, y - 0.9, 36.0) + UP * h, v(x, y, 36.05) + UP * h, v(x + 1.6, y + 1.3, 35.85) + UP * h], &[0.2, 0.42, 0.2]), 0.08));
    }
}

/// Teeth on a gum line across the mouth. `side`: +1 up from the lower jaw, -1 down.
fn teeth(o: &mut Vec<Op>, line: &[V3], side: f64, n: usize, cfg: &Cfg) {
    o.push(add(Tube::new(line, &vec![cfg.pick(0.5, 0.58); line.len()], true), 0.2));
    for t in linspace(0.05, 0.95, n) {
        let x = t * (line.len() - 1) as f64;
        let i = (x as usize).min(line.len() - 2);
        let a = line[i].lerp(line[i + 1], x - i as f64);
        let tall = 2.0 - 0.5 * (2.0 * t - 1.0).abs();
        let tooth = FlatCone::new(a, a + UP * (side * tall), cfg.pick(0.62, 0.75), cfg.pick(0.18, 0.45), cfg.pick(0.75, 1.1), line[i + 1] - line[i]);
        o.push(add(tooth, 0.05));
    }
}

/// Jaws round the boat, and the look of a dog that waits for praise.
fn face(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    // lower jaw under the keel; the mouth behind the boat
    o.push(add(Ellipsoid(v(0.0, -7.2, 22.6) + up, v(5.6, 9.2, 2.1), M3::ID), 0.8));
    o.push(sub(Ellipsoid(v(0.0, -9.2, 26.9) + up, v(5.5, 5.2, 2.5), M3::ID), 0.2));
    let arch = |y: f64, long: f64, half: f64, z0: f64, z1: f64| {
        linspace(-1.25, 1.25, 17).map(|a: f64| v(half * a.sin(), y - long * a.cos(), h + z0 + (z1 - z0) * a.cos())).collect::<Vec<_>>()
    };
    teeth(o, &arch(-6.2, 10.6, 5.0, 30.5, 30.6), -1.0, cfg.choose(13, 8), cfg);
    teeth(o, &arch(-5.8, 8.8, 4.4, 23.9, 23.8), 1.0, cfg.choose(11, 7), cfg);
    let toy = CHILD + v(3.0, 0.0, 0.0) + up;
    for s in [-1.0, 1.0] {
        // corners of the mouth, drawn up round the sides of the boat
        o.push(add(vine(&[v(5.0 * s, -6.6, 24.2) + up, v(6.5 * s, -4.6, 25.6) + up, v(6.9 * s, -3.6, 28.4) + up], &[0.5, 0.8, 0.5]), 0.5));
        // big round eyes that look down at the child
        let e = v(5.3 * s, -9.6, 34.5) + up;
        let out = v(0.72 * s, -0.62, 0.32).unit();
        o.push(add(Sphere(e, 1.75), 0.12));
        let gaze = (out + (toy - e).unit() * 0.55).unit();
        o.push(sub(Sphere(e + gaze * 1.95, cfg.pick(0.72, 0.8)), 0.04));
        // brow, raised toward the middle
        o.push(add(vine(&[v(3.3 * s, -10.9, 36.5) + up, v(4.7 * s, -10.6, 36.1) + up, v(6.5 * s, -8.6, 35.2) + up], &[0.5, 0.62, 0.42]), 0.25));
        // lower lid
        o.push(add(vine(&[v(4.6 * s, -11.5, 33.6) + up, v(6.0 * s, -10.5, 33.2) + up, v(6.9 * s, -8.8, 33.6) + up], &[0.36, 0.42, 0.36]), 0.15));
        o.push(sub(Ellipsoid(v(2.1 * s, -18.5, 33.5) + up, v(0.7, 0.4, 0.42), rot(0.0, 0.0, 35.0 * s)), 0.1)); // nostril
    }
}

/// Breast fins held up like begging paws; the tail out of the water, wagging; a collar of rope with a tag.
fn fins(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let t = cfg.pick(1.6, 1.8);
    let x = v(1.0, 0.0, 0.0);
    for s in [-1.0, 1.0] {
        let (root, wrist, tip) = (v(6.9 * s, 2.0, 14.0) + up, v(7.6 * s, -6.6, 14.8) + up, v(6.3 * s, -9.8, 9.6) + up);
        o.push(add(FlatCone::new(root, wrist, 3.1, 2.3, t + 0.7, x).rounded(0.6), 1.0));
        o.push(add(FlatCone::new(wrist, tip, 2.3, 1.2, t, x).rounded(0.5), 0.6));
        for i in [-1.0, 1.0] {
            // rays on the bent end
            let (a, b) = (wrist + x * (0.95 * i), tip + x * (0.5 * i));
            let n = v(0.0, -(a[2] - b[2]), a[1] - b[1]).unit() * (0.5 * t);
            o.push(sub(rod(a.lerp(b, 0.25) + n, b + n, cfg.pick(0.22, 0.3)), 0.08));
        }
    }
    let tail = TAIL + up;
    o.push(add(Tube::new(&[v(15.4, 8.6, -0.7) + up, v(16.8, 7.4, 2.2) + up, tail], &[3.0, 2.3, 1.7], true), 0.6));
    o.push(add(FlatCone::new(tail - UP * 0.8, v(13.6, 9.6, 19.0) + up, 2.7, 0.7, t, x).rounded(0.45), 0.5));
    o.push(add(FlatCone::new(tail - UP * 0.8, v(22.4, 5.0, 14.2) + up, 2.4, 0.7, t, x).rounded(0.45), 0.5));
    // the collar lies on the trunk where it is 8.4 wide and 8.0 deep
    let (c, axis) = (v(0.0, 4.5, 19.0) + up, v(0.0, -5.0, 13.5).unit());
    let r = cfg.pick(0.85, 0.95);
    let m = basis(axis, v(0.0, -1.0, 0.0));
    let twist = cfg.pick(0.12, 0.08);
    let rope = move |p: V3| {
        let q = m.inv(p - c);
        let (a, away) = (q[1].atan2(q[0]), q[0].hypot(q[1]) - 8.25);
        away.hypot(q[2]) - r - twist * (a * 34.0 + 2.0 * q[2].atan2(away)).sin()
    };
    o.push(add(Func(move |p| 0.8 * rope(p), c - V3::splat(9.6), c + V3::splat(9.6)), 0.05));
    // knot and tag at the throat
    let knot = c + m.0[1] * 8.8;
    o.push(add(Sphere(knot, 1.35), 0.15));
    let (tag, face) = (knot + v(0.0, -0.55, -2.7), v(0.0, -1.0, 0.12).unit());
    let b = basis(face, UP);
    o.push(add(Ellipsoid(tag, v(2.1, 2.1, 0.85), b), 0.15));
    o.push(add(Ring(tag + face * 0.35, face, 1.6, cfg.pick(0.34, 0.45)), 0.04));
    o.push(add(rod(tag + v(0.0, 1.6, 0.6), tag, 1.2), 0.3)); // rests on the throat
}

/// Half width of the boat at x along the keel.
fn beam(x: f64) -> f64 {
    3.9 * (1.0 - (x.abs() / 19.0).min(1.0).powf(2.5)).powf(0.6)
}

/// Height of the gunwale over the keel at x.
fn sheer(x: f64) -> f64 {
    DEPTH + 1.3 * (x / 19.0).powi(2)
}

/// The fishing boat across the mouth. `b`: x to the fisherman's end, y to the back, z up.
fn boat(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    let wall = cfg.pick(0.9, 1.15);
    let lap = cfg.pick(0.1, 0.13);
    let hull = move |p: V3| {
        let q = b.inv(p);
        let (w, top) = (beam(q[0]).max(0.3), sheer(q[0]));
        let keel = 1.6 * (q[0].abs() / 19.0).powi(3); // the ends rise
        let k = top - keel;
        let below = (top - q[2]).max(0.0);
        let k0 = (q[1] / w).hypot(below / k);
        let k1 = (q[1] / (w * w)).hypot(below / (k * k)) + 1e-6;
        // lapped planks
        let row = below / 1.35;
        let side = (if k0 < 1e-3 { -w.min(k) } else { k0 * (k0 - 1.0) / k1 }) + lap * (row - row.floor() - 0.5);
        let hold = (side + wall).max(keel + 1.5 - q[2]);
        0.7 * smax(side, q[2] - top, 0.1).max(q[0].abs() - 19.0).max(-hold)
    };
    let e = b.r.extent(v(19.3, 4.3, 3.8));
    let mid = b.p(v(0.0, 0.0, 3.3));
    o.push(add(Func(hull, mid - e, mid + e), 0.05));
    let r = cfg.pick(0.5, 0.62);
    for s in [-1.0, 1.0] {
        let rail: Vec<V3> = linspace(-18.4, 18.4, 25).map(|x| b.p(v(x, s * (beam(x) - 0.3), sheer(x)))).collect();
        o.push(add(Tube::new(&rail, &vec![r; rail.len()], true), 0.08));
        // stem and stern post
        let post = [v(17.0 * s, 0.0, 1.5), v(18.7 * s, 0.0, 3.4), v(19.0 * s, 0.0, 8.0)].map(|q| b.p(q));
        o.push(add(vine(&post, &[0.75, 0.85, 0.75]), 0.15));
    }
    let along = [-17.0, -9.0, 0.0, 9.0, 17.0].map(|x: f64| b.p(v(x, 0.0, 1.5 * (x.abs() / 19.0).powi(3))));
    o.push(add(vine(&along, &[0.6, 0.65, 0.65, 0.65, 0.6]), 0.1));
    // thwarts, one for each passenger
    for x in [-12.4, 12.6] {
        o.push(add(b.cuboid(v(x, 0.0, 3.6), v(1.4, beam(x) - 0.3, cfg.pick(0.45, 0.6)), 0.12, M3::ID), 0.05));
    }
    // a plank that the teeth have sprung
    o.push(add(b.cuboid(v(7.6, -3.7, 3.2), v(2.1, 0.5, 0.75), 0.12, rot(0.0, 24.0, -12.0)), 0.05));
}

/// The fisherman, who holds on to his oar.
fn fisherman(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    let up = UP;
    let seat = b.p(v(12.6, 0.2, 4.4));
    let (chest, neck) = (seat + v(-0.1, -0.3, 4.4), seat + v(-0.2, -0.7, 6.4));
    o.push(add(Ellipsoid(seat + up * 0.4, v(2.1, 1.8, 1.4), M3::ID), 0.3));
    o.push(add(Cone(seat + up * 0.6, chest, 1.75, 2.0), 0.3));
    o.push(add(rod(chest, neck + up * 0.6, 1.05), 0.3));
    for z in [2.0, 3.6, 5.2] {
        o.push(add(Sphere(chest + v(-0.45, -1.95, z - 4.4), 0.42), 0.04)); // buttons of the oilskin
    }
    // knees drawn up
    for s in [-1.0, 1.0] {
        let knee = seat + v(-2.5, -0.3 + 1.1 * s, 2.2);
        o.push(add(Tube::new(&[seat + v(-0.4, 1.0 * s, 0.4), knee, b.p(v(9.3, 0.1 + 0.9 * s, 1.6))], &[1.15, 1.0, 0.85], true), 0.15));
    }
    // the oar in front of him, blade up
    let r = cfg.pick(0.6, 0.72);
    let (foot, top) = (b.p(v(10.7, -1.4, 1.8)), seat + v(-2.9, -3.0, 15.4));
    let run = (top - foot).unit();
    o.push(add(rod(foot, top, r), 0.1));
    o.push(add(FlatCone::new(top - run * 4.0, top + run * 1.4, 0.9, 1.35, cfg.pick(0.8, 1.1), v(1.0, -0.3, 0.0)).rounded(0.3), 0.15));
    // both arms round it
    let ra = cfg.pick(0.85, 0.92);
    for (s, z, bend) in [(1.0, 5.8, v(0.6, -2.6, 2.6)), (-1.0, 7.8, v(-2.9, 0.9, 2.2))] {
        let shoulder = chest + if s > 0.0 { v(1.9, -0.5, 1.0) } else { v(-1.7, 0.6, 1.0) };
        let grip = foot + run * (z + 0.3);
        o.push(add(Tube::new(&[shoulder, chest + bend - up * 2.6, grip], &[1.1, ra + 0.1, ra - 0.1], true), 0.2));
        o.push(add(Ellipsoid(grip, v(1.1, 1.1, 0.95), M3::ID), 0.12));
        for i in [-0.45, 0.45] {
            o.push(sub(Ring(grip + run * (0.55 * i), run, 1.2, 0.16), 0.04));
        }
    }
    // the head: mouth wide open, eyes on the snout next to him
    let gaze = v(-0.2, -0.98, 0.05).unit();
    let m = basis(gaze, UP);
    let c = neck + v(-0.1, -0.2, 2.4);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Ellipsoid(c, v(1.75, 2.1, 1.85), m), 0.12));
    // beard round the open mouth
    for (x, y, z, r) in [(-1.25, -1.0, 0.8, 0.75), (1.25, -1.0, 0.8, 0.75), (-0.75, -2.0, 1.0, 0.8), (0.75, -2.0, 1.0, 0.8), (0.0, -2.5, 1.0, 0.8)] {
        o.push(add(Sphere(p(x, y, z), r), 0.2));
    }
    o.push(sub(Ellipsoid(p(0.0, -1.0, 1.95), v(0.75, 0.68, 0.75), m), 0.06));
    o.push(add(Ellipsoid(p(0.0, 0.1, 1.95), v(0.45, 0.55, 0.55), m), 0.12));
    for s in [-1.0, 1.0] {
        let e = p(0.72 * s, 0.62, 1.5);
        o.push(add(Sphere(e, 0.52), 0.05));
        o.push(sub(Sphere(e + (gaze + v(-0.7, 0.0, 0.0)).unit() * 0.56, cfg.pick(0.22, 0.28)), 0.02));
        o.push(add(Ellipsoid(p(1.85 * s, 0.0, 0.0), v(0.4, 0.6, 0.45), m), 0.1));
    }
    // sou'wester, its brim longer behind
    let hat = p(0.0, 1.35, -0.2);
    let w = basis((UP + gaze * -0.2).unit(), gaze);
    o.push(add(Ellipsoid(hat, v(1.95, 2.0, 1.75), w), 0.05));
    o.push(add(Ellipsoid(hat - gaze * 0.55, v(2.7, 3.1, cfg.pick(0.45, 0.58)), w), 0.08));
}

/// The cat, which has saved the catch and sees no reason for a fuss.
fn cat(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    let seat = b.p(v(-12.6, 0.0, 4.0));
    let d = v(0.25, -0.97, 0.0).unit();
    let w = UP.cross(d);
    let p = |x: f64, y: f64, z: f64| seat + d * x + w * y + UP * z;
    o.push(add(Ellipsoid(p(-0.5, 0.0, 1.3), v(1.75, 1.75, 1.6), M3::ID), 0.2));
    o.push(add(Cone(p(-0.4, 0.0, 1.6), p(0.5, 0.0, 4.0), 1.55, 1.15), 0.4));
    let c = p(0.8, 0.0, 5.7);
    let m = basis((d + UP * 0.08).unit(), UP);
    let q = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Ellipsoid(c, v(1.65, 1.4, 1.4), m), 0.15));
    o.push(add(Ellipsoid(q(0.0, -0.45, 1.15), v(0.85, 0.6, 0.6), m), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(rod(p(0.8, 0.7 * s, 3.0), p(1.35, 0.65 * s, 0.4), cfg.pick(0.55, 0.65)), 0.2));
        o.push(add(Ellipsoid(p(1.6, 0.7 * s, 0.2), v(0.65, 0.75, 0.45), M3::ID), 0.1));
        o.push(add(FlatCone::new(q(0.95 * s, 0.8, -0.1), q(1.3 * s, 2.35, -0.1), 0.75, cfg.pick(0.2, 0.4), cfg.pick(0.7, 1.05), m.0[0]), 0.12));
        // eyes half shut
        let e = q(0.72 * s, 0.25, 1.05);
        o.push(add(Sphere(e, 0.48), 0.05));
        o.push(sub(rod(e + m * v(-0.3, 0.0, 0.5), e + m * v(0.3, 0.0, 0.5), cfg.pick(0.15, 0.2)), 0.03));
    }
    // a fish across its mouth
    let fish = [q(-2.7, -0.95, 1.5), q(-1.4, -0.8, 1.7), q(0.0, -0.75, 1.75), q(1.5, -0.95, 1.6), q(2.5, -1.35, 1.4)];
    o.push(add(vine(&fish, &[0.5, 0.85, 0.9, 0.65, 0.42]), 0.06));
    for y in [-0.5, 0.9] {
        let end = fish[4] + m * v(1.2, y, -0.1);
        o.push(add(FlatCone::new(fish[4], end, 0.42, 0.5, cfg.pick(0.7, 1.05), m.0[1]).rounded(0.2), 0.06));
    }
    // tail over the gunwale
    let r = cfg.pick(0.5, 0.62);
    o.push(add(vine(&[p(-0.8, -1.2, 0.7), b.p(v(-15.2, -1.2, 6.2)), b.p(v(-16.0, -2.2, 6.6)), b.p(v(-16.2, -2.6, 4.2)), b.p(v(-17.3, -3.0, 3.0))], &[r + 0.1, r, r, r, r]), 0.12));
}

/// The merfolk child on its rock: one hand on the hip, the other points at the shark.
fn child(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let mut g = Rng::new(SEED + 5);
    o.push(add(boulder(v(-13.2, -13.9, 0.9) + up, v(5.4, 5.0, 4.0), &mut g, 26), 0.1));
    o.push(add(boulder(v(-18.0, -9.8, 0.4) + up, v(2.8, 2.6, 2.2), &mut g, 20), 0.1));
    let (hip, chest, head) = (v(-13.2, -14.2, 5.6) + up, v(-13.4, -14.3, 9.0) + up, CHILD + up);
    o.push(add(Ellipsoid(hip, v(1.75, 2.0, 1.5), M3::ID), 0.25));
    o.push(add(Cone(hip, chest, 1.3, 1.45), 0.4));
    o.push(add(Ellipsoid(chest + UP * 0.4, v(1.25, 1.85, 1.2), M3::ID), 0.3));
    o.push(add(rod(chest, head, 0.8), 0.25));
    // fish tail over the rock and into the water, the fluke turned up
    let tail = spline(&[hip, v(-10.4, -15.6, 5.2) + up, v(-8.3, -16.9, 3.2) + up, v(-6.4, -18.0, 1.6) + up, v(-4.4, -19.0, 2.0) + up], 6);
    let girth = ramp(&[1.75, 1.7, 1.35, 1.0, 0.75], tail.len());
    let scale = cfg.pick(0.1, 0.12);
    let cell = cfg.pick(1.0, 1.4);
    let path = tail.clone();
    let skin = move |p: V3| {
        let (mut d, mut s) = (f64::INFINITY, 0.0);
        let mut run = 0.0;
        for i in 1..path.len() {
            let l = path[i] - path[i - 1];
            let t = ((p - path[i - 1]).dot(l) / l.dot(l)).clamp(0.0, 1.0);
            let e = (p - path[i - 1] - l * t).len() - girth[i - 1] - (girth[i] - girth[i - 1]) * t;
            if e < d {
                (d, s) = (e, run + t * l.len());
            }
            run += l.len();
        }
        // rows of scales, faded out at the waist
        let across = p[1] + 0.4 * p[0];
        0.85 * (d + scale * step(0.8, 2.0, s) * ((s / cell * 3.1).sin() * (across / cell * 3.1).cos()))
    };
    o.push(add(Func(skin, v(-15.3, -20.3, 0.3) + up, v(-3.2, -12.0, 7.6) + up), 0.2));
    let root = tail[tail.len() - 1];
    for d in [v(2.0, -0.7, 2.6), v(3.4, 0.7, 0.9)] {
        o.push(add(FlatCone::new(root, root + d, 0.75, 0.95, cfg.pick(0.8, 1.1), v(0.6, 0.2, -0.7)).rounded(0.3), 0.15));
    }
    // arms: -Y is the side toward the viewer
    let r = cfg.pick(0.62, 0.7);
    let hand = v(-8.6, -17.3, 12.4) + up;
    o.push(add(Tube::new(&[chest + v(0.1, -1.6, 0.7), v(-11.2, -17.3, 10.0) + up, hand], &[r + 0.15, r + 0.05, r - 0.05], true), 0.15));
    o.push(add(Sphere(hand, 0.85), 0.1));
    let to = v(0.62, 0.2, 0.76).unit();
    o.push(add(Cone(hand, hand + to * 2.3, cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.5)), 0.08));
    o.push(add(rod(hand, hand + v(-0.5, -0.2, 1.1), cfg.pick(0.38, 0.5)), 0.08)); // thumb
    let fist = v(-13.1, -12.5, 6.7) + up;
    o.push(add(Tube::new(&[chest + v(0.0, 1.6, 0.7), v(-13.9, -10.9, 7.8) + up, fist], &[r + 0.15, r + 0.05, r], true), 0.15));
    o.push(add(Sphere(fist, 0.85), 0.1));
    // face: chin up, brows down
    let gaze = v(0.72, -0.46, 0.42).unit();
    let m = basis(gaze, UP);
    let p = |x: f64, y: f64, z: f64| head + m * v(x, y, z);
    o.push(add(Ellipsoid(head, v(1.85, 1.95, 1.8), m), 0.12));
    o.push(add(Sphere(p(0.0, -0.15, 1.85), 0.38), 0.1));
    o.push(sub(vine(&[p(-0.65, -1.05, 1.62), p(0.0, -0.85, 1.72), p(0.65, -1.05, 1.62)], &[0.2, 0.26, 0.2]), 0.04));
    for s in [-1.0, 1.0] {
        let e = p(0.78 * s, 0.25, 1.42);
        o.push(add(Sphere(e, 0.5), 0.05));
        o.push(sub(Sphere(e + (gaze + UP * 0.35).unit() * 0.55, cfg.pick(0.24, 0.3)), 0.02));
        o.push(add(rod(p(0.3 * s, 0.72, 1.75), p(1.25 * s, 1.0, 1.05), cfg.pick(0.27, 0.34)), 0.06));
        // finned ears
        o.push(add(FlatCone::new(p(1.6 * s, 0.0, 0.0), p(3.0 * s, 0.9, -0.9), 0.65, 0.35, cfg.pick(0.7, 1.05), m.0[1]).rounded(0.2), 0.12));
    }
    // wet hair down the back, a starfish in it
    let back = m * v(0.0, 0.35, -1.0);
    o.push(add(Ellipsoid(head + m * v(0.0, 0.55, -0.45), v(2.05, 1.85, 1.9), m), 0.1));
    for i in -2..=2 {
        let x = f64::from(i);
        let a = head + m * v(0.75 * x, 1.6, -0.6);
        let b = head + back * 1.9 + m.0[0] * (0.85 * x);
        let c = v(-15.0 - 0.15 * x * x, -14.3 - 0.75 * x, 8.8 - 0.4 * x.abs()) + up;
        o.push(add(vine(&[a, b, c, c + v(-0.3, -0.2 * x, -1.7)], &[0.7, 0.85, 0.75, 0.5]), 0.15));
    }
    let star = head + m * v(-1.35, 1.55, 0.45);
    let b = basis((star - head).unit(), UP);
    for i in 0..5 {
        let a = 1.2566 * f64::from(i);
        o.push(add(Cone(star, star + b * v(1.1 * a.sin(), 1.1 * a.cos(), -0.15), 0.42, cfg.pick(0.28, 0.36)), 0.08));
    }
}

/// The stick that was meant, with a twig and a leaf.
fn stick(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let [a, b] = STICK.map(|q| q + UP * h);
    let at = |t: f64| a.lerp(b, t);
    o.push(add(vine(&[a, at(0.35) + v(0.2, -0.3, 0.15), at(0.7) + v(-0.1, 0.3, 0.0), b], &[0.85, 0.75, 0.8, 0.7]), 0.1));
    let (fork, twig) = (at(0.6), at(0.72) + v(0.2, -0.9, 2.0));
    o.push(add(Cone(fork, twig, 0.6, 0.48), 0.12));
    o.push(add(FlatCone::new(twig - UP * 0.2, twig + v(1.9, -0.3, 1.0), 0.5, 0.75, cfg.pick(0.7, 1.05), v(0.3, 0.9, -0.3)).rounded(0.3), 0.08));
    o.push(add(Sphere(at(0.3) + UP * 0.6, 0.5), 0.12)); // knot
}

/// Height of the water over the base: a swell, and rings round everything that stands in it.
fn water(x: f64, y: f64) -> f64 {
    let swell = 0.66 + 0.14 * (0.5 * x + 0.85 * y + 0.8 * (0.33 * x).sin()).sin() + 0.08 * (0.75 * x - 0.5 * y).sin();
    // the wagging tail stirs up more than the rest
    let rings = [(0.0, 8.0, 9.6, 0.22), (16.0, 8.0, 3.2, 0.4), (-13.2, -13.9, 5.2, 0.16), (9.0, -18.2, 3.5, 0.14)];
    rings.iter().fold(swell, |z, &(a, b, r, tall)| {
        let q = (x - a).hypot(y - b) - r;
        z + tall * (q * 2.9).cos() * step(4.0, 0.0, q) * step(-1.5, 0.0, q)
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    // the boat hangs a little lower at the fisherman's end
    let b = Local { c: BOAT + UP * h, r: rot(0.0, 4.0, 0.0), s: 1.0 };
    let mut o = vec![ground(h, r_top, 1.8, water)];
    body(&mut o, h, cfg);
    fins(&mut o, h, cfg);
    face(&mut o, h, cfg);
    boat(&mut o, b, cfg);
    fisherman(&mut o, b, cfg);
    cat(&mut o, b, cfg);
    child(&mut o, h, cfg);
    stick(&mut o, h, cfg);
    // the top of the shark's head, brows and passengers left out
    let top = SPINE[6][1] + SPINE[6][3];
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}
