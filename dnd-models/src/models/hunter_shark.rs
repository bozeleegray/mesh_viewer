//! Hunter Shark (#1093), Large, 50 mm base: gone fishing. The shark sits on the end of a jetty in a straw hat, its tail in the
//! water, and holds a rod in its breast fins. The bait is a tankard of ale, and an adventurer is about to take it. The bucket
//! next to the shark holds the last catch, boots up; a gull waits for the scraps and a small fish enjoys the change.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::insect::polygon;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{bump, finish, ground, ramp, spline, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 10932;
/// Top of the planks over the base top.
const DECK: f64 = 7.4;
/// Middle of the head over the base top; the snout points to -Y.
const HEAD: V3 = v(0.0, -4.0, 35.4);
/// Tip of the rod.
const TIP: V3 = v(-13.5, -16.8, 34.0);
/// Middle of the tankard on the line.
const MUG: V3 = v(-13.5, -16.8, 12.0);
/// Head of the swimmer.
const SWIMMER: V3 = v(-16.2, -8.8, 2.5);
/// Backbone from the root of the tail fin to the nose, in the plane of symmetry: y, z, half width, half depth.
const SPINE: [[f64; 4]; 14] = [
    [-11.6, 3.6, 1.5, 1.2],
    [-10.6, 6.2, 1.9, 1.7],
    [-8.2, 8.8, 2.7, 2.5],
    [-4.0, 10.8, 4.1, 4.0],
    [0.6, 12.2, 5.9, 5.6],
    [4.0, 15.0, 7.1, 6.6],
    [5.6, 19.5, 7.7, 7.3],
    [5.6, 25.0, 7.4, 7.1],
    [3.8, 30.2, 6.6, 6.3],
    [0.2, 34.0, 5.6, 5.3],
    [-4.0, 35.6, 4.9, 4.4],
    [-8.2, 35.7, 3.9, 3.2],
    [-11.2, 35.2, 2.6, 2.1],
    [-12.6, 34.9, 1.3, 1.1],
];
/// Outline of the back fin (y, z), swept down toward the tail, with an old bite out of its edge.
const BACK_FIN: [[f64; 2]; 11] = [
    [10.0, 29.6], [14.4, 26.9], [18.0, 22.6], [19.6, 18.9], [18.9, 18.2], [17.4, 19.2], [16.9, 20.7], [15.7, 20.6], [15.4, 19.0], [13.5, 18.6], [10.0, 18.0],
];

/// Head and trunk down to the root of the tail fin, with the back fin.
fn body(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let col = |c: usize| SPINE.map(|r| r[c]);
    let line = spline(&SPINE.map(|r| v(0.0, r[0], h + r[1])), 3);
    let (wide, deep) = (ramp(&col(2), line.len()), ramp(&col(3), line.len()));
    let (rough, thick) = (Noise3::new(0.55, SEED), cfg.pick(0.75, 0.9));
    let grain = cfg.pick(0.05, 0.0);
    let slit = cfg.pick(0.32, 0.42);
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
        d += 0.09 * bump(back + 0.12, 0.09) * step(4.0, 7.0, at) * step(31.0, 28.0, at);
        // five gill slits on each side of the throat
        if at > 21.0 && at < 28.5 {
            let row = step(-0.72, -0.5, back) * step(0.42, 0.2, back);
            d += row * (0..5).map(|i| slit * bump(at - 22.6 - 1.05 * f64::from(i) - 0.5 * back, 0.24)).sum::<f64>();
        }
        let q = [p[1], p[2] - h];
        let fin = (polygon(q, &BACK_FIN) + 0.3).max(p[0].abs() - thick - 0.06 * (13.0 - q[0]).max(0.0) + 0.3) - 0.3;
        0.85 * smin(d, fin, 1.0)
    };
    o.push(add(Func(f, v(-8.2, -14.2, h + 1.5), v(8.2, 20.2, h + 42.0)), 0.3));
}

/// Teeth on a gum line across the mouth. `side`: +1 up from the lower jaw, -1 down.
fn teeth(o: &mut Vec<Op>, line: &[V3], side: f64, n: usize, cfg: &Cfg) {
    let gum = cfg.pick(0.42, 0.5);
    o.push(add(Tube::new(line, &vec![gum; line.len()], true), 0.15));
    for t in linspace(0.06, 0.94, n) {
        let x = t * (line.len() - 1) as f64;
        let i = (x as usize).min(line.len() - 2);
        let a = line[i].lerp(line[i + 1], x - i as f64);
        let tall = cfg.pick(1.7, 1.5) - 0.4 * (2.0 * t - 1.0).abs();
        let tooth = FlatCone::new(a, a + UP * (side * tall), cfg.pick(0.55, 0.66), cfg.pick(0.16, 0.42), cfg.pick(0.7, 1.05), line[i + 1] - line[i]);
        o.push(add(tooth, 0.05));
    }
}

/// Grinning mouth, eyes with heavy lids, nostrils.
fn face(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = HEAD + UP * h;
    // x: ahead, y: to its left, z: up
    let m = M3([v(0.0, -1.0, 0.0), v(1.0, 0.0, 0.0), UP]);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let ball = |q: V3, r: V3| Ellipsoid(q, v(r[1], r[0], r[2]), M3::ID);
    o.push(add(ball(p(1.5, 0.0, -4.2), v(5.2, 3.9, 1.7)), 0.5));
    o.push(sub(ball(p(3.6, 0.0, -2.7), v(4.8, 4.7, 1.25)), 0.15));
    o.push(add(ball(p(1.6, 0.0, -3.7), v(2.9, 1.6, 0.6)), 0.1)); // tongue
    let arch = |x: f64, long: f64, half: f64, z: f64| linspace(-1.25, 1.25, 15).map(|a: f64| p(x + long * a.cos(), half * a.sin(), z)).collect::<Vec<_>>();
    teeth(o, &arch(0.3, 5.7, 3.6, -1.7), -1.0, cfg.choose(11, 7), cfg);
    teeth(o, &arch(0.0, 5.2, 3.1, -4.05), 1.0, cfg.choose(10, 6), cfg);
    for s in [-1.0, 1.0] {
        // the corner of the mouth, drawn up
        o.push(add(vine(&[p(0.3, 3.5 * s, -3.3), p(-0.9, 4.75 * s, -2.4), p(-1.3, 4.75 * s, -1.2)], &[0.4, 0.55, 0.35]), 0.3));
        let e = p(1.7, 3.95 * s, 1.3);
        let out = m * v(0.55, 0.83 * s, 0.0).unit();
        o.push(add(Sphere(e, 1.25), 0.1));
        o.push(sub(Sphere(e + (out - UP * 0.25).unit() * 1.38, cfg.pick(0.46, 0.55)), 0.03));
        // upper lid, half shut
        o.push(add(vine(&[p(2.9, 4.1 * s, 1.5), p(2.0, 5.1 * s, 1.95), p(0.6, 5.1 * s, 1.6)], &[0.4, 0.5, 0.4]), 0.12));
        o.push(add(vine(&[p(2.8, 4.05 * s, 0.4), p(1.9, 4.95 * s, 0.1), p(0.7, 5.0 * s, 0.5)], &[0.3, 0.34, 0.3]), 0.12));
        o.push(sub(Ellipsoid(p(7.7, 1.9 * s, 0.1), v(0.35, 0.6, 0.35), rot(0.0, 0.0, 35.0 * s)), 0.08)); // nostril
    }
}

/// Straw hat with a drooping brim, a band and two fishing flies.
fn hat(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(0.0, -2.9, h + 40.0);
    let m = rot(-7.0, 5.0, 0.0);
    let half = cfg.pick(0.5, 0.68);
    let weave = cfg.pick(0.07, 0.0);
    let brim = move |p: V3| {
        let q = m.inv(p - c);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let droop = -0.034 * r * r + 0.55 * (r / 7.0).powi(2) * (3.0 * a + 0.8).sin();
        // a frayed edge
        let edge = 7.0 + 0.12 * (17.0 * a).sin() + 0.1 * (29.0 * a).sin();
        0.8 * smax((q[2] - droop).abs() - half - weave * (r * TAU / 0.95).sin(), r - edge, 0.3)
    };
    o.push(add(Func(brim, c - v(7.8, 7.8, 3.8), c + v(7.8, 7.8, 2.4)), 0.2));
    let crown = Cone(c - UP * 0.4, c + m * v(0.0, 0.0, 2.0), 4.2, 3.6);
    let ribs = move |p: V3| -weave * (m.inv(p - c)[2] * TAU / 0.95).sin();
    // flat on top, with a dent
    o.push(add(Displace(crown, ribs, 0.1), 0.25));
    o.push(sub(Ellipsoid(c + m * v(0.0, 0.0, 6.2), v(2.4, 1.6, 1.3), m), 0.4));
    o.push(add(Ring(c + m * v(0.0, 0.0, 0.7), m.0[2], 4.05, 0.62), 0.05));
    // flies stuck in the band: a body with two feathers
    for (deg, up) in [(-125.0f64, 0.8), (-52.0, 0.9)] {
        let (s, k) = deg.to_radians().sin_cos();
        let (out, along) = (m * v(k, s, 0.0), m * v(-s, k, 0.0));
        let q = c + m * v(4.5 * k, 4.5 * s, up);
        o.push(add(Ellipsoid(q, v(0.6, 0.6, 1.0), basis(along, out)), 0.06));
        for t in [0.25, 1.0] {
            let d = (UP * t + along * 0.9).unit();
            o.push(add(FlatCone::new(q, q + d * 2.4 + out * 0.2, 0.3, 0.5, cfg.pick(0.65, 1.05), d.cross(out)).rounded(0.2), 0.06));
        }
    }
}

/// Breast fins round the rod, belly fins on the planks, tail fin in the water.
fn fins(o: &mut Vec<Op>, h: f64, pole: &[V3], cfg: &Cfg) {
    let up = UP * h;
    let t = cfg.pick(1.5, 1.7);
    for (root, bend, at, on) in [(v(6.0, 3.0, 24.5), v(9.0, -2.8, 20.0), 2, v(-1.0, -0.25, -0.35)), (v(-6.0, 3.0, 25.5), v(-9.0, -4.5, 23.2), 6, v(1.0, 0.05, 0.3))] {
        let (root, bend, grip) = (root + up, bend + up, pole[at]);
        let run = (pole[at + 1] - pole[at - 1]).unit();
        o.push(add(FlatCone::new(root, bend, 2.9, 2.4, t + 0.6, UP).rounded(0.5), 0.8));
        o.push(add(FlatCone::new(bend, grip, 2.3, 1.5, t, UP).rounded(0.45), 0.5));
        // the end is folded round the rod
        o.push(add(Cone(grip - run * 0.9, grip + run * 0.9, 1.35, 1.35), 0.35));
        o.push(add(FlatCone::new(grip, grip + on.unit() * 3.1, 1.3, 0.5, t, run).rounded(0.4), 0.3));
    }
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(v(4.6 * s, 0.8, 11.0) + up, v(8.0 * s, -0.8, DECK + 0.6) + up, 1.7, 0.8, t, v(0.0, 1.0, 0.0)).rounded(0.4), 0.5));
    }
    // the tail is twisted, so that its fin hangs broadside; the upper lobe, now the left one, is longer
    let (root, down) = (v(0.0, -11.3, 4.6) + up, v(0.0, -0.5, -0.87));
    o.push(add(FlatCone::new(root, v(8.8, -14.6, 0.5) + up, 2.1, 0.7, t, down).rounded(0.4), 0.4));
    o.push(add(FlatCone::new(root, v(-6.2, -13.8, 0.5) + up, 1.9, 0.7, t, down).rounded(0.4), 0.4));
}

/// Rod with reel, line, tankard and hook. `pole`: points along the rod.
fn tackle(o: &mut Vec<Op>, h: f64, pole: &[V3], cfg: &Cfg) {
    let up = UP * h;
    let r = ramp(&[0.85, 0.75, 0.65, cfg.pick(0.52, 0.62)], pole.len());
    o.push(add(Tube::new(pole, &r, true), 0.06));
    for i in [10, 15, 20] {
        o.push(add(Sphere(pole[i], r[i] + 0.25), 0.08)); // bindings
    }
    // the reel under the rod, between the fins
    let run = (pole[5] - pole[3]).unit();
    let side = run.cross(UP).unit();
    let c = pole[4] + run.cross(side).unit() * 1.6 * if run.cross(side)[2] > 0.0 { -1.0 } else { 1.0 };
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(c + side * (0.75 * s), v(1.55, 1.55, 0.45), basis(side, UP)), 0.05));
    }
    o.push(add(rod(c - side * 0.8, c + side * 0.8, 1.05), 0.05));
    o.push(add(rod(pole[4], c, 0.6), 0.1));
    // the line, down to the tankard
    let mug = MUG + up;
    let line = cfg.pick(0.4, 0.58);
    o.push(add(Sphere(TIP + up, line + 0.35), 0.1));
    o.push(add(rod(TIP + up, mug + UP * 1.5, line), 0.05));
    let lean = v(0.12, -0.12, 1.0).unit();
    let staves = move |p: V3| 0.08 * ((p[1] - mug[1]).atan2(p[0] - mug[0]) * 10.0).cos().abs() - 0.04;
    let m = basis(lean, v(0.0, 1.0, 0.0));
    o.push(add(Displace(Cone(mug - lean * 0.9, mug + lean * 1.1, 2.15, 1.95), staves, 0.05), 0.05));
    for z in [-1.7, 1.5] {
        o.push(add(Ring(mug + lean * z, lean, 2.0, 0.4), 0.04));
    }
    // the head of the ale, running over the rim toward the front
    for (x, y, z, r) in [(0.0, 0.0, 2.7, 1.5), (1.1, -0.7, 2.6, 1.0), (-1.1, -0.6, 2.6, 0.95), (0.4, 1.1, 2.6, 1.0), (0.6, -1.7, 1.9, 0.75), (0.75, -2.05, 0.9, 0.6)] {
        o.push(add(Sphere(mug + m * v(-x, y, z), r), 0.15));
    }
    // the hook that the drinker does not see
    let wire = cfg.pick(0.42, 0.55);
    let hook = [v(0.3, -0.4, -2.0), v(0.4, -0.5, -4.3), v(1.7, -0.6, -5.5), v(3.3, -0.6, -4.8), v(3.7, -0.6, -2.9)].map(|q| mug + q);
    o.push(add(vine(&hook, &[wire + 0.1, wire + 0.1, wire + 0.1, wire + 0.05, wire]), 0.1));
    let point = hook[4];
    o.push(add(Cone(point, point + v(0.05, 0.0, 1.1), wire, cfg.tip(0.18)), 0.03));
    o.push(add(Cone(point + UP * 0.2, point + v(-0.95, 0.0, -0.75), wire * 0.9, cfg.tip(0.2)), 0.04));
}

/// The adventurer in the water, one hand already on the handle of the tankard.
fn swimmer(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let (c, mug) = (SWIMMER + up, MUG + up);
    let away = (c - mug).with_z(0.0).unit(); // from the tankard to the swimmer
    let handle = mug + away * 2.3;
    let across = away.cross(UP);
    o.push(add(Ring(handle, across, 1.3, cfg.pick(0.42, 0.55)), 0.08));
    let hand = handle + away * 1.35;
    // looks up at the ale
    let look = (mug - c).unit();
    let gaze = (look + UP * -0.15 + v(0.25, -0.35, 0.0)).unit();
    let m = basis(gaze, UP);
    let p = |x: f64, y: f64, z: f64| c + m.0[0] * x + m.0[1] * y + m.0[2] * z;
    o.push(add(Ellipsoid(c - UP * 1.9, v(3.0, 2.1, 1.7), rot(0.0, 0.0, 20.0)), 0.3)); // shoulders at the water line
    o.push(add(rod(c - UP * 1.4, c, 1.05), 0.2));
    o.push(add(Ellipsoid(c, v(1.7, 2.05, 1.85), m), 0.1));
    o.push(add(Ellipsoid(p(0.0, -0.15, 1.95), v(0.42, 0.55, 0.5), m), 0.12)); // nose
    o.push(sub(Ellipsoid(p(0.0, -1.0, 1.85), v(0.72, 0.42, 0.6), m), 0.05)); // open mouth
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(p(0.68 * s, 0.38, 1.45), 0.42), 0.04));
    }
    // helmet: a dome with a rim, and a plume that hangs down wet
    let dome = m * v(0.0, 0.93, -0.36);
    let b = basis(dome, gaze);
    let rim = c + dome * 0.75;
    o.push(add(Ellipsoid(rim, v(2.15, 2.25, 2.05), b), 0.0));
    o.push(add(Ellipsoid(rim, v(2.75, 2.85, cfg.pick(0.42, 0.55)), b), 0.06));
    o.push(add(vine(&[rim + dome * 1.9, rim + dome * 2.7 - gaze * 1.1, rim + dome * 1.2 - gaze * 2.7, rim - dome * 0.8 - gaze * 2.9], &[0.6, 0.85, 0.75, 0.55]), 0.1));
    // the arm that reaches, and the one that treads water
    let r = cfg.pick(0.82, 0.88);
    o.push(add(Tube::new(&[c + v(0.9, -0.9, -1.5), c + v(1.1, -3.3, 2.4), hand - UP * 0.6], &[1.05, r + 0.08, r - 0.1], true), 0.1));
    o.push(add(Sphere(hand, 1.0), 0.12));
    for z in [-0.55, 0.0, 0.55] {
        let q = hand + UP * z;
        o.push(add(rod(q + across * 0.5, q - away * 0.7 + across * 0.75, cfg.pick(0.32, 0.45)), 0.05));
    }
    let paddle = [c + v(-1.8, -0.4, -1.6), c + v(-3.6, -2.0, -0.9), c + v(-2.3, -3.6, -1.1)];
    o.push(add(Tube::new(&paddle, &[1.0, r, r - 0.1], true), 0.1));
    o.push(add(Ellipsoid(paddle[2] + v(0.3, -0.9, 0.0), v(0.75, 1.2, 0.5), M3::ID), 0.1));
}

/// Planks on beams and piles.
fn jetty(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let mut g = Rng::new(SEED);
    o.push(add(Cuboid(v(0.0, 6.4, DECK - 1.1) + up, v(11.9, 10.1, 0.55), 0.1, M3::ID), 0.0));
    let (fine, grain) = (Noise3::new(0.9, SEED + 1), cfg.pick(0.09, 0.05));
    for i in 0..6 {
        let y = -2.25 + 3.5 * f64::from(i);
        let half = if i == 5 { 11.6 } else { 12.5 + g.uniform(-0.5, 0.4) };
        let c = v(g.uniform(-0.3, 0.3), y, DECK - 0.75 + g.uniform(-0.12, 0.08)) + up;
        let (turn, fine) = (rot(0.0, 0.0, g.uniform(-0.7, 0.7)), fine.clone());
        let lines = move |p: V3| grain * ((p[1] + 0.35 * (p[0] * 0.35).sin()) * 7.0 + 3.0 * fine.at(v(p[0] * 0.15, p[1], 0.0))).sin();
        o.push(add(Displace(Cuboid(c, v(half, 1.55, 0.75), 0.2, turn), lines, 0.1), 0.0));
        for s in [-1.0, 1.0] {
            o.push(add(Ellipsoid(v(8.5 * s, y + g.uniform(-0.4, 0.4), DECK) + up, v(0.5, 0.5, 0.3), M3::ID), 0.0)); // nails
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(Cuboid(v(8.5 * s, 6.4, DECK - 2.2) + up, v(1.0, 10.0, 1.0), 0.2, M3::ID), 0.05));
        for (y, top) in [(-1.5, 10.4), (14.4, 9.4)] {
            let c = v(10.7 * s, y, 0.0) + up;
            let lines = move |p: V3| 0.1 * ((p[1] - c[1]).atan2(p[0] - c[0]) * 9.0 + 0.6 * p[2]).sin();
            o.push(add(Displace(Cone(c - UP * 0.4, c + UP * (top - 1.6), 1.75, 1.6), lines, 0.1), 0.1));
            // weed and barnacles at the water line
            for i in 0..5 {
                let a = 1.257 * f64::from(i) + g.uniform(0.0, 0.8);
                o.push(add(Sphere(c + v(1.7 * a.cos(), 1.7 * a.sin(), g.uniform(1.2, 2.4)), g.uniform(0.45, 0.65)), 0.08));
            }
        }
    }
    // rope round the left front pile, its end over the planks
    let c = v(10.7, -1.5, 0.0) + up;
    let r = cfg.pick(0.5, 0.6);
    for (z, tilt) in [(8.2, 0.06), (9.0, -0.05)] {
        o.push(add(Ring(c + UP * z, v(tilt, 0.05, 1.0).unit(), 1.75, r), 0.04));
    }
    o.push(add(vine(&[v(10.3, 0.2, 8.3) + up, v(9.4, 1.4, 7.8) + up, v(11.2, 2.6, 7.7) + up, v(12.2, 1.2, 7.6) + up], &[r, r, r]), 0.05));
}

/// The last catch: a bucket with two boots sticking up. Behind it all: the helmet and the shield of an earlier one.
fn catch(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let c = v(10.6, 8.2, DECK) + up;
    let staves = move |p: V3| 0.12 * ((p[1] - c[1]).atan2(p[0] - c[0]) * 7.0).cos().abs() - 0.06;
    let pail = |p: V3| {
        let (r, z) = ((p[0]).hypot(p[1]), p[2]);
        let wall = r - (3.0 + 0.13 * z);
        smax(wall, (z - 3.2).abs() - 3.4, 0.15).max(-(wall + 1.0).max(5.4 - z)) * 0.95
    };
    let shape = Func(move |p: V3| pail(p - c), c - v(4.2, 4.2, 0.4), c + v(4.2, 4.2, 6.8));
    o.push(add(Displace(shape, staves, 0.1), 0.05));
    for z in [1.1, 5.0] {
        o.push(add(Ring(c + UP * z, UP, 3.05 + 0.13 * z, 0.42), 0.04));
    }
    // water to the brim, legs out of it
    o.push(add(Ellipsoid(c + UP * 5.4, v(2.9, 2.9, 0.4), M3::ID), 0.05));
    for (x, y, dx, dy, tall, toe) in [(-0.9, 0.5, -0.2, 1.0, 6.0, -80.0f64), (1.1, -0.5, 1.2, -0.5, 4.6, -35.0)] {
        let a = c + v(x, y, 5.0);
        let b = a + v(dx, dy, tall);
        let d = (b - a).unit();
        let (s, k) = toe.to_radians().sin_cos();
        let ahead = v(k, s, 0.0).perp(d).unit();
        o.push(add(Cone(a, b, 1.25, 0.98), 0.1));
        o.push(add(Ring(a + d * 1.5, d, 1.2, cfg.pick(0.4, 0.5)), 0.06)); // cuff
        let m = basis(d, ahead);
        o.push(add(Ellipsoid(b + d * 0.55 + ahead * 1.0, v(1.12, 2.3, 1.0), m), 0.2));
        o.push(add(Ellipsoid(b + d * 1.35 + ahead * 1.0, v(1.2, 2.45, cfg.pick(0.42, 0.52)), m), 0.04)); // sole, up in the air
        o.push(add(Ellipsoid(b + d * 1.75 - ahead * 0.55, v(1.0, 0.8, 0.45), m), 0.04)); // heel
    }
    // shield, leaning on the rear pile; helmet on the planks
    let c = v(-9.0, 11.6, DECK + 3.3) + up;
    let n = v(0.12, -0.9, 0.42).unit();
    let m = basis(n, UP);
    o.push(add(Ellipsoid(c, v(3.7, 3.7, 0.95), m), 0.1));
    o.push(add(Ring(c, n, 3.55, 0.52), 0.05));
    o.push(add(Sphere(c + n * 0.7, 1.1), 0.08));
    for i in 0..8 {
        let a = PI / 4.0 * f64::from(i);
        o.push(add(Sphere(c + m * v(2.4 * a.cos(), 2.4 * a.sin(), 0.72), 0.36), 0.03));
    }
    // two bites out of it
    o.push(sub(Sphere(c + m * v(2.9, 2.6, 0.0), 1.5), 0.05));
    o.push(sub(Sphere(c + m * v(1.3, 3.9, 0.0), 1.2), 0.05));
    let c = v(-10.2, 5.4, DECK) + up;
    let m = rot(12.0, -10.0, 60.0);
    o.push(add(Ellipsoid(c + UP * 0.9, v(2.0, 2.2, 2.2), m), 0.05));
    o.push(add(Ring(c + UP * 0.6, m.0[2], 2.15, 0.45), 0.05));
    o.push(add(vine(&[c + m * v(0.0, -2.2, 1.0), c + m * v(0.0, -1.2, 2.95), c + m * v(0.0, 0.8, 3.2), c + m * v(0.0, 2.2, 1.7)], &[0.42, 0.5, 0.42]), 0.08));
}

/// Gull on the right front pile, looking down at the swimmer.
fn gull(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let foot = v(-10.7, -1.5, 10.2) + UP * h;
    let d = v(-0.62, -0.78, 0.0).unit();
    let w = UP.cross(d);
    let p = |x: f64, y: f64, z: f64| foot + d * x + w * y + UP * z;
    let body = basis((d + UP * 0.3).unit(), UP);
    for s in [-1.0, 1.0] {
        o.push(add(rod(p(0.0, 0.7 * s, -0.3), p(-0.1, 0.6 * s, 2.2), cfg.pick(0.42, 0.55)), 0.12));
        o.push(add(Ellipsoid(p(0.4, 0.75 * s, 0.05), v(0.9, 0.9, 0.35), M3::ID), 0.06));
        // folded wing, its tip past the tail
        o.push(add(FlatCone::new(p(0.9, 1.25 * s, 3.4), p(-3.2, 0.6 * s, 2.7), 1.15, 0.45, cfg.pick(0.8, 1.1), UP).rounded(0.3), 0.1));
        let e = p(2.05, 0.72 * s, 5.5);
        o.push(add(Sphere(e, 0.4), 0.05));
    }
    o.push(add(Ellipsoid(p(-0.2, 0.0, 3.1), v(1.45, 1.4, 2.5), body), 0.1));
    o.push(add(FlatCone::new(p(-1.6, 0.0, 2.6), p(-3.6, 0.0, 2.1), 0.8, 1.0, cfg.pick(0.8, 1.1), w).rounded(0.25), 0.15));
    o.push(add(Cone(p(1.0, 0.0, 3.7), p(1.55, 0.0, 5.3), 1.1, 0.9), 0.25));
    o.push(add(Sphere(p(1.6, 0.0, 5.35), 1.15), 0.15));
    // beak pointed down at the water, hooked
    o.push(add(vine(&[p(2.3, 0.0, 5.2), p(3.4, 0.0, 4.7), p(3.9, 0.0, 4.1)], &[0.62, 0.52, cfg.pick(0.34, 0.5)]), 0.1));
}

/// A small fish with its head out of the water, delighted. For once it is not the one on the hook.
fn onlooker(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(14.6, -10.4, 2.6) + UP * h;
    let d = v(-0.42, -0.2, 0.88).unit(); // the nose, up toward the shark
    let m = basis(d, v(-0.6, -0.8, 0.0)); // second axis: its belly, to the front
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Ellipsoid(c - UP * 0.4, v(1.9, 2.4, 4.4), m), 0.2));
    o.push(sub(Ellipsoid(p(0.0, 0.95, 3.35), v(0.85, 0.75, 0.7), m), 0.08));
    for s in [-1.0, 1.0] {
        let e = p(1.45 * s, 0.35, 1.9);
        o.push(add(Sphere(e, 0.95), 0.06));
        o.push(sub(Sphere(e + (d * 0.35 + m.0[0] * s + m.0[1] * 0.7).unit() * 1.05, cfg.pick(0.38, 0.5)), 0.03));
        // fins clapped together in front
        o.push(add(FlatCone::new(p(1.4 * s, 0.7, -0.6), p(0.35 * s, 3.3, 0.7), 0.7, 0.85, cfg.pick(0.8, 1.1), d).rounded(0.3), 0.15));
    }
    o.push(add(FlatCone::new(p(0.0, -1.8, 0.8), p(0.0, -3.4, -1.6), 1.0, 0.7, cfg.pick(0.8, 1.1), d).rounded(0.3), 0.2));
}

/// Height of the water over the base: a swell, and rings round everything that stands in it.
fn water(x: f64, y: f64) -> f64 {
    let swell = 0.62 + 0.13 * (0.55 * x + 0.9 * y + 0.8 * (0.35 * x).sin()).sin() + 0.08 * (0.8 * x - 0.5 * y).sin();
    let rings = [(SWIMMER[0], SWIMMER[1], 3.4), (14.6, -10.4, 2.6), (8.0, -14.3, 1.2), (-5.8, -13.6, 1.2), (10.7, -1.5, 1.8), (-10.7, -1.5, 1.8)];
    rings.iter().fold(swell, |z, &(a, b, r)| {
        let q = (x - a).hypot(y - b) - r;
        z + 0.2 * (q * 3.2).cos() * step(3.6, 0.0, q)
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    // the butt in its lap, the tip bent by the weight
    let pole = spline(&[v(4.3, -3.6, 14.6), v(-4.5, -10.0, 27.0), v(-10.0, -14.2, 33.6), TIP].map(|q| q + UP * h), 8);
    let mut o = vec![ground(h, r_top, 1.6, water)];
    jetty(&mut o, h, cfg);
    body(&mut o, h, cfg);
    face(&mut o, h, cfg);
    fins(&mut o, h, &pole, cfg);
    hat(&mut o, h, cfg);
    tackle(&mut o, h, &pole, cfg);
    swimmer(&mut o, h, cfg);
    catch(&mut o, h, cfg);
    gull(&mut o, h, cfg);
    onlooker(&mut o, h, cfg);
    // the crown of the head under the hat
    let top = HEAD[2] + 4.5;
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}
