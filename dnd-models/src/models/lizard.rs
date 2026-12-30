//! Lizard (#1092), Tiny beast on a 25 mm base: it plays dragon. Two holly leaves tied to its back are the wings, a burning
//! match between its teeth is the fire, a lost finger ring is the crown, and it lies on a hoard of small change. The captive
//! princess, a snail in a pointed hat, is escaping under its chin at full speed. Lizard and snail are over life size next
//! to the coins so that they print.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::sculpt::{brilliant, bump, disc, finish, ground, ramp, spline, step, vine};
use crate::rng::Rng;
use crate::sdf::{add, bounds, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Local, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 10927;
/// Middle of the hoard, its radius and height.
const HEAP: [f64; 4] = [0.0, 2.2, 8.5, 3.2];
/// The way the trunk points, and its left side.
const AHEAD: V3 = v(-0.6, -0.8, 0.0);
const LEFT: V3 = v(0.8, -0.6, 0.0);
/// Backbone from the nape to the tip of the tail: x, y, height over the base top (over the hoard from the sixth row on), radius.
const SPINE: [[f64; 4]; 11] = [
    [-2.5, -2.3, 8.8, 1.3],
    [-1.9, -1.4, 7.1, 1.35],
    [-0.8, 0.2, 5.7, 1.75],
    [0.7, 2.3, 5.1, 2.0],
    [2.3, 4.4, 4.2, 1.65],
    [4.4, 5.9, 1.05, 1.15],
    [6.8, 5.7, 0.85, 0.95],
    [8.6, 3.4, 0.7, 0.8],
    [9.4, 0.4, 0.55, 0.65],
    [9.4, -2.4, 0.45, 0.55],
    [8.4, -4.6, 0.75, 0.45],
];
/// Middle of the skull, over the base top.
const HEAD: V3 = v(-2.9, -2.8, 9.7);
/// The way it looks: past the viewer, chin up.
const GAZE: V3 = v(-0.8, -0.58, 0.13);
/// The four coins under its feet: x, y. Fore left, fore right, hind left, hind right.
const STEPS: [[f64; 2]; 4] = [[0.6, -2.4], [-3.6, 0.9], [5.0, 2.7], [-0.1, 6.7]];

fn over(q: V3) -> V3 {
    q + UP * base_dims(DIAM).1
}

/// Height of the hoard over the base top.
fn hoard(x: f64, y: f64) -> f64 {
    let q = (x - HEAP[0]).hypot(y - HEAP[1]) / HEAP[2];
    0.3 + HEAP[3] * (1.0 - (q * q).min(1.0)).powi(2)
}

/// Point on the hoard, `lift` above it.
fn on_hoard(x: f64, y: f64, lift: f64) -> V3 {
    over(v(x, y, hoard(x, y) + lift))
}

/// The direction that leaves the hoard there.
fn slope(x: f64, y: f64) -> V3 {
    let e = 0.1;
    v(hoard(x - e, y) - hoard(x + e, y), hoard(x, y - e) - hoard(x, y + e), 2.0 * e).unit()
}

// ------------------------------------------------------------------ the hoard
/// A coin round c, its face along the third axis of m: a raised rim, and a star or a square hole.
fn coin(o: &mut Vec<Op>, c: V3, m: M3, r: f64, holed: bool, cfg: &Cfg) {
    let (n, t) = (m.0[2], cfg.pick(0.32, 0.5));
    o.push(add(disc(c - n * t, c + n * t, r, r, 0.08), 0.03));
    o.push(add(Ring(c + n * t, n, r - 0.24, cfg.pick(0.17, 0.26)), 0.03));
    if holed {
        o.push(sub(Cuboid(c + n * t, v(0.36 * r, 0.36 * r, 0.3), 0.05, m), 0.03));
        return;
    }
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0;
        let q = c + n * t;
        o.push(add(Cone(q, q + m * v(a.sin(), a.cos(), 0.0) * (0.52 * r), cfg.pick(0.24, 0.32), cfg.pick(0.12, 0.24)), 0.03));
    }
}

fn treasure(o: &mut Vec<Op>, cfg: &Cfg) {
    let mut g = Rng::new(SEED);
    let mut laid = 0;
    for _ in 0..400 {
        if laid == cfg.choose(26, 18) {
            break;
        }
        let (a, q) = (g.uniform(0.0, TAU), 8.9 * g.unit().sqrt());
        let (x, y) = (HEAP[0] + q * a.cos(), HEAP[1] + q * a.sin());
        let r = g.uniform(1.25, 1.8);
        let tilt = g.normal3(0.0, 0.16);
        // not through the coins it stands on, not over the edge, not in the way of the snail, the button and the leaning coin
        let taken = STEPS.iter().any(|s| (s[0] - x).hypot(s[1] - y) < 3.1);
        let front = y - r < -6.4 && x > -5.5 || [(-4.4, -4.6), (-0.7, -5.3)].iter().any(|s: &(f64, f64)| (s.0 - x).hypot(s.1 - y) < 2.4);
        if taken || front || x.hypot(y) + r > 11.2 {
            continue;
        }
        coin(o, on_hoard(x, y, 0.12), basis((slope(x, y) + tilt).unit(), v(a.sin(), a.cos(), 0.1)), r, laid % 4 == 1, cfg);
        laid += 1;
    }
    // one leans on the heap and shows its face
    coin(o, on_hoard(-4.4, -4.6, 1.0), basis(v(-0.35, -0.82, 0.5), UP), 1.9, false, cfg);
    // a button that it takes for a coin
    let n = v(0.12, -0.72, 0.68).unit();
    let (c, m) = (on_hoard(-0.7, -5.3, 0.75), basis(n, UP));
    let t = cfg.pick(0.36, 0.5);
    o.push(add(disc(c - n * t, c + n * t, 1.7, 1.7, 0.12), 0.05));
    o.push(add(Ring(c + n * t, n, 1.38, cfg.pick(0.26, 0.32)), 0.05));
    for (x, y) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
        let q = c + m * v(x, y, 0.0);
        o.push(sub(rod(q + n * 0.05, q + n * 1.2, cfg.pick(0.2, 0.26)), 0.03));
    }
    // the key to somebody's drawer
    let r = cfg.pick(0.42, 0.55);
    let (a, b) = (on_hoard(-8.6, -2.2, 0.3), on_hoard(-6.4, 3.4, 0.4));
    let run = (b - a).unit();
    let flat = UP.perp(run);
    o.push(add(rod(a, b, r), 0.08));
    o.push(add(Ring(a - run * 1.2, flat, 1.15, r), 0.1));
    o.push(add(Ring(a + run * 0.5, run, r + 0.05, cfg.pick(0.24, 0.3)), 0.03));
    for (at, long) in [(0.1, 1.35), (1.2, 1.05)] {
        let q = b - run * at;
        o.push(add(FlatCone::new(q, q + run.cross(flat) * long, 0.42, 0.42, 2.0 * r, run).rounded(0.1), 0.04));
    }
}

// ------------------------------------------------------------------ the lizard
/// The backbone as a smooth line with its radii.
fn backbone() -> (Vec<V3>, Vec<f64>) {
    let pts: Vec<V3> = SPINE.iter().enumerate().map(|(i, r)| if i < 5 { over(v(r[0], r[1], r[2])) } else { on_hoard(r[0], r[1], r[2]) }).collect();
    let line = spline(&pts, 6);
    let girth = ramp(&SPINE.map(|r| r[3]), line.len());
    (line, girth)
}

/// Neck, trunk and tail under rows of scales, with a crest.
fn trunk(o: &mut Vec<Op>, cfg: &Cfg) {
    let (line, girth) = backbone();
    let deep = cfg.pick(0.09, 0.1);
    let (path, r) = (line.clone(), girth.clone());
    let skin = move |p: V3| {
        let (mut d, mut s, mut run, mut near) = (f64::INFINITY, 0.0, 0.0, 1);
        for i in 1..path.len() {
            let l = path[i] - path[i - 1];
            let t = ((p - path[i - 1]).dot(l) / l.dot(l)).clamp(0.0, 1.0);
            let e = (p - path[i - 1] - l * t).len() - r[i - 1] - (r[i] - r[i - 1]) * t;
            if e < d {
                (d, s, near) = (e, run + t * l.len(), i);
            }
            run += l.len();
        }
        // scales: rows across, broken up around the trunk; only rings on the thin end of the tail
        let along = (path[near] - path[near - 1]).unit();
        let (q, up) = (p - path[near], UP.perp(along));
        let a = q.dot(along.cross(up)).atan2(q.dot(up));
        let thick = step(0.6, 1.3, r[near]);
        let row = (s * TAU / 0.95).sin();
        let scales = row * ((1.0 - thick) * 0.8 + thick * (10.0 * a).cos());
        // a pale stripe along each flank
        let stripe = 0.12 * bump(a.abs() - 1.25, 0.2) * thick;
        0.8 * (d + deep * scales * step(0.0, 1.5, s) + stripe)
    };
    let reach = |i: usize| (line[i] - V3::splat(girth[i] + 0.2), line[i] + V3::splat(girth[i] + 0.2));
    let (lo, hi) = bounds((0..line.len()).map(reach));
    o.push(add(Func(skin, lo, hi), 0.15));
    // crest; none where the leaves are tied on
    for i in (2..line.len() - 6).step_by(cfg.choose(2, 3)) {
        if (11..22).contains(&i) {
            continue;
        }
        let run = (line[i + 1] - line[i - 1]).unit();
        let up = UP.perp(run);
        let (root, tall) = (line[i] + up * (girth[i] - 0.25), 0.55 + 0.45 * girth[i]);
        o.push(add(Cone(root, root + up * tall + run * 0.35, 0.48, cfg.pick(0.16, 0.38)), 0.12));
    }
}

/// A leg from the trunk to the coin under its foot, with spread toes.
fn leg(o: &mut Vec<Op>, coin_at: usize, joints: [V3; 2], radii: [f64; 3], cfg: &Cfg) {
    let [x, y] = STEPS[coin_at];
    let (c, m) = (on_hoard(x, y, 0.2), basis(slope(x, y), AHEAD));
    coin(o, c, m, 2.3, false, cfg);
    let top = cfg.pick(0.32, 0.5);
    let palm = c + m * v(0.0, -0.5, top + 0.42);
    let [hip, knee] = joints;
    o.push(add(limb(&[hip, knee, palm], &[radii[0], radii[1], radii[2]], 6), 0.4));
    o.push(add(Ellipsoid(palm, v(0.75, 0.8, 0.5), m), 0.2));
    let r = cfg.pick(0.32, 0.5);
    let fan: &[f64] = cfg.choose(&[-62.0, -30.0, 0.0, 30.0, 62.0], &[-48.0, 0.0, 48.0]);
    for deg in fan {
        let a = deg.to_radians();
        let long = 2.1 - 0.5 * a.abs();
        let at = |t: f64, z: f64| palm + m * v(a.sin() * long * t, a.cos() * long * t, z);
        o.push(add(vine(&[palm, at(0.5, 0.22), at(1.0, -0.12)], &[r + 0.08, r + 0.03, r]), 0.12));
        o.push(add(Cone(at(1.0, -0.1), at(1.32, -0.28), r - 0.06, cfg.pick(0.14, 0.36)), 0.04)); // claw
    }
}

fn legs(o: &mut Vec<Op>, cfg: &Cfg) {
    let at = |i: usize| over(v(SPINE[i][0], SPINE[i][1], SPINE[i][2]));
    let (chest, hip) = (at(2), at(4));
    for (i, s) in [(0, 1.0), (1, -1.0)] {
        let elbow = chest + LEFT * (2.75 * s) - AHEAD * 0.7 - UP * 1.0;
        leg(o, i, [chest + LEFT * (1.1 * s) - UP * 0.2, elbow], [0.95, 0.75, 0.55], cfg);
    }
    for (i, s) in [(2, 1.0), (3, -1.0)] {
        let knee = hip + LEFT * (2.9 * s) + AHEAD * 1.7 + UP * 0.3;
        leg(o, i, [hip + LEFT * (0.9 * s), knee], [1.15, 0.85, 0.58], cfg);
    }
}

/// The head: x to its left, y up, z along its gaze.
fn head_frame() -> Local {
    Local { c: over(HEAD), r: basis(GAZE, UP), s: 1.0 }
}

fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    let nape = l.inv(over(v(SPINE[0][0], SPINE[0][1], SPINE[0][2])));
    o.push(add(l.cone(nape, v(0.0, -0.1, -0.4), 1.3, 1.25), 0.4));
    o.push(add(l.ball(v(0.0, 0.0, 0.0), v(1.65, 1.35, 1.9)), 0.4));
    // the snout, and a lower jaw of its own: the crease between them is the mouth
    o.push(add(l.ball(v(0.0, 0.05, 1.7), v(1.1, 0.75, 1.75)), 0.35));
    o.push(add(l.ball(v(0.0, -0.98, 1.35), v(1.05, 0.44, 1.8)), 0.06));
    o.push(add(l.ball(v(0.0, -1.05, -0.1), v(1.2, 0.7, 1.2)), 0.35)); // throat
    for s in [-1.0, 1.0] {
        // the corner of the mouth, drawn up: very pleased with itself
        let smile = [v(0.98 * s, -0.62, 1.9), v(1.22 * s, -0.6, 1.0), v(1.5 * s, -0.25, 0.45)].map(|q| l.p(q));
        o.push(sub(vine(&smile, &[cfg.pick(0.15, 0.22), cfg.pick(0.19, 0.27), cfg.pick(0.13, 0.2)]), 0.05));
        o.push(sub(l.sphere(v(0.42 * s, 0.42, 3.1), cfg.pick(0.17, 0.25)), 0.05)); // nostril
        // eyes half shut under a heavy brow
        let e = l.p(v(1.2 * s, 0.4, 0.8));
        let out = (l.r * v(0.78 * s, 0.1, 0.62)).unit();
        let side = UP.cross(out).unit();
        o.push(add(Sphere(e, 0.74), 0.06));
        o.push(sub(rod(e + out * 0.78 - UP * 0.4, e + out * 0.78 + UP * 0.12, cfg.pick(0.17, 0.25)), 0.03));
        let lid = basis(out, UP);
        o.push(add(Ellipsoid(e + UP * 0.42 + out * 0.12, v(0.86, 0.42, 0.78), lid), 0.05));
        o.push(add(rod(e + out * 0.5 + UP * 0.5 - side * 0.65, e + out * 0.5 + UP * 0.5 + side * 0.65, cfg.pick(0.24, 0.32)), 0.12));
        o.push(add(Ring(l.p(v(1.42 * s, -0.05, -0.75)), (l.r * v(s, 0.1, -0.3)).unit(), 0.42, cfg.pick(0.15, 0.24)), 0.08)); // ear
    }
    // the crown: a ring somebody has lost, its stone in front
    let axis = l.r * v(0.08, 0.95, -0.32).unit();
    let c = l.p(v(0.1, 1.12, -0.6));
    let r = cfg.pick(0.36, 0.5);
    o.push(add(Ring(c, axis, 1.2, r), 0.05));
    let front = (l.r * v(0.0, 0.0, 1.0)).perp(axis);
    let stone = c + front * 1.35 + axis * 0.75;
    let m = basis((front + axis * 0.8).unit(), axis);
    o.push(add(Cone(c + front * 1.2, stone, 0.45, 0.62), 0.08));
    o.push(add(brilliant(stone + m.0[2] * 0.25, m, 0.98, 8), 0.02));
}

/// The match between its teeth, burning.
fn fire(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    let (a, b) = (l.p(v(0.0, -0.6, 1.2)), l.p(v(0.0, -0.45, 5.9)));
    let m = basis(b - a, UP);
    let half = cfg.pick(0.44, 0.55);
    o.push(add(Cuboid((a + b) / 2.0, v(half, half, (b - a).len() / 2.0), 0.06, m), 0.04));
    o.push(add(Ellipsoid(b, v(0.74, 0.74, 0.95), m), 0.05));
    // the flame blows away from it and up
    let out = v(GAZE[0], GAZE[1], 0.0).unit();
    let side = UP.cross(out);
    let at = |x: f64, y: f64, z: f64| b + out * x + side * y + UP * z;
    let tip = cfg.pick(0.2, 0.42);
    o.push(add(limb(&[at(0.1, 0.0, 0.2), at(0.65, 0.0, 1.2), at(0.6, 0.1, 2.5), at(1.15, 0.0, 4.4)], &[0.85, 1.15, 0.75, tip], 6), 0.1));
    for (y, z) in [(1.0, 2.9), (-0.95, 2.4)] {
        o.push(add(limb(&[at(0.4, 0.3 * y, 0.7), at(0.45, 0.95 * y, 1.5), at(0.1, 1.05 * y, z)], &[0.6, 0.5, tip], 6), 0.12));
    }
    // lines that rise through it, on the side toward the viewer and on the other
    for s in [-1.0, 1.0] {
        let face = side * s;
        let w = cfg.pick(0.13, 0.2);
        o.push(sub(vine(&[at(0.5, 0.0, 0.5) + face * 1.1, at(0.95, 0.0, 1.4) + face * 1.05, at(0.6, 0.1, 2.6) + face * 0.7], &[w, w + 0.05, w]), 0.05));
    }
}

/// The wings: two holly leaves, tied on with thread.
fn wings(o: &mut Vec<Op>, cfg: &Cfg) {
    let (line, girth) = backbone();
    let i = 15; // between the shoulders and the middle of the trunk
    let (c, r) = (line[i], girth[i]);
    let run = (line[i + 1] - line[i - 1]).unit();
    let up = UP.perp(run);
    let thread = cfg.pick(0.3, 0.42);
    for (d, lean) in [(-0.75, 0.16), (0.0, 0.0), (0.75, -0.16)] {
        o.push(add(Ring(c + run * d, (run + up * lean).unit(), r + 0.05, thread), 0.03));
    }
    // knot and bow behind the leaves
    let knot = c + run * 1.0 + up * (r + 0.3);
    o.push(add(Sphere(knot, 0.55), 0.08));
    for s in [-1.0, 1.0] {
        let e = knot + LEFT * (0.95 * s) + up * 0.15;
        o.push(add(Ring(e, (up + run * 0.7).unit(), 0.62, thread), 0.05));
        o.push(add(vine(&[knot, knot + LEFT * (0.7 * s) + run * 0.7 - up * 0.1, knot + LEFT * (1.3 * s) + run * 1.3 - up * 0.75], &[thread; 3]), 0.05));
    }
    let (long, wide, thick) = (9.2, 3.3, cfg.pick(0.8, 1.1));
    for s in [-1.0, 1.0] {
        let a = if s > 0.0 { v(0.72, -0.24, 0.68) } else { v(-0.68, 0.36, 0.68) }.unit();
        let root = c + up * (r - 0.35) + LEFT * (0.6 * s);
        let m = basis(a, (AHEAD + UP * 0.25).unit()); // y: the upper face, turned to the viewer
        o.push(add(Cone(root - a * 0.5, root + a * 2.4, cfg.pick(0.55, 0.65), 0.45), 0.12));
        let leaf = move |p: V3| {
            let q = m.inv(p - root);
            let (u, t, x) = (q[2], (q[2] / long).clamp(0.0, 1.0), q[0].abs());
            // spines where the sine is 0, hollows between them
            let edge = wide * (PI * t.powf(0.7)).sin().max(0.0).powf(0.6) * (1.0 - 0.36 * (4.0 * PI * t).sin().abs().powf(0.7)) + 0.3;
            // the blade: folded along the rib, its end bent back, its edges wavy
            let mid = 0.24 * x - 1.5 * t * t + 0.22 * (x / wide) * (8.0 * PI * t).cos();
            let side_rib = modulo(u - 0.6 * x + 1.7 + 0.5, long / 4.0) - 0.5;
            let rib = 0.2 * bump(x, 0.5) + 0.13 * bump(side_rib, 0.34);
            let flat = (q[1] - mid).abs() - 0.5 * thick - rib;
            0.68 * smax(smax(flat, 0.7 * (x - edge), 0.25), (u - long).max(-u), 0.2)
        };
        let e = m.extent(v(wide + 0.5, 2.6, long / 2.0 + 0.2));
        let mid = root + a * (long / 2.0);
        o.push(add(Func(leaf, mid - e, mid + e), 0.06));
    }
}

// ------------------------------------------------------------------ the princess
/// The snail, on her way out. Her frame: x ahead, y to her left, the origin on the ground under the shell.
fn snail(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local { c: over(v(1.6, -8.3, 0.3)), r: rot(0.0, 0.0, 3.0), s: 1.0 };
    // the foot, and the trail behind it
    o.push(add(Tube::new(&[v(-3.0, 0.0, 0.15), v(-1.2, 0.0, 0.45), v(1.6, 0.0, 0.5), v(2.9, 0.0, 0.55)].map(|q| l.p(q)), &[0.45, 0.9, 1.05, 0.85], true), 0.2));
    o.push(add(l.ball(v(0.2, 0.0, 0.05), v(3.3, 1.35, 0.42)), 0.15));
    o.push(add(vine(&[v(-2.8, 0.0, -0.55), v(-4.6, 0.3, -0.55), v(-6.4, 1.3, -0.55)].map(|q| l.p(q)), &[0.85, 0.8, 0.7]), 0.1));
    let face = l.p(v(3.7, 0.0, 2.5));
    o.push(add(limb(&[l.p(v(2.2, 0.0, 0.7)), l.p(v(3.3, 0.0, 1.3)), face], &[0.95, 0.85, 0.9], 6), 0.25));
    o.push(add(l.ball(v(3.85, 0.0, 2.55), v(1.0, 0.92, 0.88)), 0.2));
    // out of breath
    o.push(sub(l.ball(v(4.85, 0.0, 2.3), v(0.4, cfg.pick(0.3, 0.36), cfg.pick(0.26, 0.34))), 0.05));
    for s in [-1.0, 1.0] {
        let (root, eye) = (l.p(v(4.2, 0.45 * s, 3.0)), l.p(v(4.85, 0.95 * s, 4.5)));
        o.push(add(rod(root, eye, cfg.pick(0.32, 0.5)), 0.12));
        o.push(add(Sphere(eye, cfg.pick(0.55, 0.66)), 0.05));
        // she looks back over her shoulder
        let back = l.r * v(-0.6, -0.6, 0.5).unit();
        o.push(sub(Sphere(eye + back * cfg.pick(0.56, 0.68), cfg.pick(0.24, 0.3)), 0.02));
        o.push(add(rod(l.p(v(4.55, 0.4 * s, 2.0)), l.p(v(5.15, 0.6 * s, 1.75)), cfg.pick(0.3, 0.5)), 0.1)); // feeler
    }
    // the shell: a spiral whose turns just touch, a third of the size after each turn
    let turns = 2.0;
    let whorl = |a: f64| 1.8 * (-0.175 * a).exp();
    let hub = v(-0.3, 0.0, 3.1);
    let coil: Vec<V3> = linspace(0.0, TAU * turns, 61)
        .map(|a| {
            let (q, b) = (whorl(a), a - 0.9);
            l.p(hub + v(q * b.cos(), 0.0, q * b.sin()))
        })
        .collect();
    let thick: Vec<f64> = linspace(0.0, TAU * turns, 61).map(|a| 0.53 * whorl(a) + 0.05).collect();
    o.push(add(Tube::new(&coil, &thick, true), 0.05));
    o.push(add(l.ball(hub, v(1.5, 0.66, 1.5)), 0.05)); // no holes between the turns
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere(hub + v(0.0, 0.42 * s, 0.0), 0.42), 0.08));
    }
    o.push(add(l.cone(v(-0.3, 0.0, 0.6), v(-0.3, 0.0, 1.3), 0.95, 0.8), 0.2)); // it sits on her back
    // pointed hat, its veil caught on the shell
    let (brim, lean) = (l.p(v(3.55, 0.0, 3.15)), l.r * v(-0.38, 0.0, 0.92).unit());
    let tip = brim + lean * 3.5;
    o.push(add(Cone(brim, tip, 0.86, cfg.pick(0.3, 0.45)), 0.05));
    o.push(add(Ring(brim + lean * 0.25, lean, 0.82, cfg.pick(0.24, 0.32)), 0.03));
    let fall = [tip - lean * 0.15, l.p(v(1.3, 0.1, 6.0)), l.p(v(0.2, 0.0, 5.1)), l.p(v(-1.1, 0.0, 4.5))];
    let across = l.r * v(0.0, 1.0, 0.0);
    for (i, (r0, r1)) in [(0.35, 0.6), (0.6, 0.85), (0.85, 1.05)].into_iter().enumerate() {
        o.push(add(FlatCone::new(fall[i], fall[i + 1], r0, r1, cfg.pick(0.7, 1.05), across).rounded(0.25), 0.15));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let soil = heightfield(Style::Earth, SEED);
    let mut o = vec![ground(h, r_top, HEAP[3] + 1.2, move |x, y| hoard(x, y) - 0.15 + 0.6 * soil(x, y))];
    treasure(&mut o, cfg);
    trunk(&mut o, cfg);
    legs(&mut o, cfg);
    head(&mut o, cfg);
    wings(&mut o, cfg);
    fire(&mut o, cfg);
    snail(&mut o, cfg);
    // the top of the skull: crown, wings and flame left out
    figure(finish(cfg, DIAM, 0.09, cfg.pick(0.02, 0.06), &o)?, &[("top", HEAD[2] + 1.35)])
}
