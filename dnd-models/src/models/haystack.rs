//! `haystack` (1x1): a goblin has stolen a hen from its nest and hides in the haystack. Its head looks out from under the
//! cap of the stack, one hand holds the hen's beak shut, and its feet stick out at the bottom. The farmer's fork has just
//! missed its ear. The hen's chick has followed the feathers and calls for its mother; the goblin lays a finger on its lips.
//! The stack is built round a pole, with a cap of combed straw in three courses under ropes with stones. Behind it: a rake,
//! the farmer's jug, loose hay.
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::coast::egg;
use crate::kits::goblin::{Mood, foot_ops, head_ears};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, frame};
use crate::kits::village::{at, bx, chain, hull, jar, relief_slab, rod, rope, solid, sphere, torus, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, add};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

/// Axis of the stack: behind the middle of the plate, which leaves room in front.
const C: V3 = v(0.8, 1.6, PH);
/// Radius of the stack at heights over the plate: a body that swells, and the cap.
const HEIGHTS: [f64; 13] = [0.0, 2.0, 4.0, 6.0, 8.0, 9.3, 11.0, 13.0, 15.0, 17.0, 19.0, 21.0, 22.8];
const RADII: [f64; 13] = [7.2, 7.6, 8.0, 8.2, 8.2, 8.1, 7.4, 6.4, 5.4, 4.3, 3.2, 2.1, 1.1];
/// Lower edge of the cap and height of one of its courses.
const EAVE: f64 = 9.3;
const COURSE: f64 = 4.4;
/// Height of the point where the middle tine enters the hay.
const FORK: f64 = 10.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2336);
    let hay = Hay::new();
    let mut parts = vec![plate(S, S), ground(), hay.solid(cfg), actors(cfg)];
    parts.extend(straws(cfg, &hay, &mut rng));
    parts.extend(pole_and_ropes(cfg, &hay));
    parts.push(fork(cfg, &hay));
    parts.extend(nest_and_feathers(cfg));
    parts.push(rake(cfg));
    let jug = jar(cfg, 0.0, 0.0, 0.0, 1.45, 3.7, true).rotate(0.0, 0.0, -125.0);
    parts.push(at(&jug, v(9.3, 9.2, PH - 0.1)));
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

/// Point at the angle `deg` round the stack (0 = +X, -90 = front), at the distance r from its axis and the height h.
fn polar(deg: f64, r: f64, h: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    C + v(r * c, r * s, h)
}

/// Trodden earth on the plate.
fn ground() -> Manifold {
    let n = Noise2::new(2.4, 11);
    let xs: Vec<f64> = linspace(-11.1, 11.1, 60).collect();
    relief_slab(&xs, &xs, PH - 0.5, |x, y| PH + 0.1 + (0.2 * n.at(x, y)).clamp(-0.25, 0.25))
}

/// The surface of the stack.
#[derive(Clone)]
struct Hay {
    lumps: Arc<Noise3>,
    strands: Arc<Noise3>,
}

impl Hay {
    fn new() -> Hay {
        Hay { lumps: Arc::new(Noise3::new(2.6, 4)), strands: Arc::new(Noise3::new(1.0, 3)) }
    }

    /// Radius at an angle (radians) and a height, without the strands.
    fn radius(&self, a: f64, h: f64) -> f64 {
        let (s, c) = a.sin_cos();
        let r = interp(h, &HEIGHTS, &RADII) + 0.3 * self.lumps.at(v(8.0 * c, 8.0 * s, h));
        // each course of the cap stands proud at its ragged lower edge
        let u = (h - EAVE + 0.35 * self.strands.at(v(9.0 * c, 9.0 * s, 0.0))) / COURSE;
        if u > 0.0 && h < 21.5 { r + 0.55 * (1.0 - u.fract()) } else { r }
    }

    /// Point `out` proud of the surface.
    fn on(&self, deg: f64, h: f64, out: f64) -> V3 {
        polar(deg, self.radius(deg.to_radians(), h) + out, h)
    }

    fn solid(&self, cfg: &Cfg) -> Manifold {
        // FDM keeps the lumps and the courses, but not the thin crevices between the strands
        let amp = cfg.pick(0.26, 0.1);
        let hay = self.clone();
        let stack = move |p: V3| {
            let q = p - C;
            let (rho, a, h) = (q[0].hypot(q[1]), q[1].atan2(q[0]), q[2]);
            let strand = amp * (rho / 5.0).min(1.0) * hay.strands.at(v(16.0 * a.cos(), 16.0 * a.sin(), 0.3 * h));
            (0.8 * (rho - hay.radius(a, h)) + strand).max(h - HEIGHTS[12]).max(-0.5 - h)
        };
        let mut ops = vec![add(Func(stack, C - v(9.6, 9.6, 0.5), C + v(9.6, 9.6, HEIGHTS[12])), 0.0)];
        // loose hay that has slid down, not in front
        for (deg, r, long, high) in [(5.0, 8.0, 2.3, 1.7), (52.0, 8.2, 2.8, 2.0), (98.0, 7.9, 2.4, 1.5), (178.0, 8.0, 2.6, 1.9)] {
            let n = self.strands.clone();
            let along = rot(0.0, 0.0, deg + 90.0);
            let tangle = move |p: V3| {
                let q = along.inv(p);
                amp * n.at(v(0.5 * q[0], 1.8 * q[1], 1.8 * q[2]))
            };
            let heap = Ellipsoid(polar(deg, r, 0.0), v(long, 1.9, high), along);
            ops.push(add(Displace(heap, tangle, 0.6), 0.7));
        }
        &solid(Field::from_ops(&ops, cfg.vox(0.13), 0.6)) ^ &bx(-11.6, 11.6, -11.6, 11.6, PH - 0.4, 60.0)
    }
}

/// Whether the goblin or the hen comes out of the hay here.
fn occupied(deg: f64, h: f64) -> bool {
    (-138.0..-36.0).contains(&deg) && h < EAVE + 0.8
}

/// Single straws: on the body, on the cap with their ends over the course below, and on the ground.
fn straws(cfg: &Cfg, hay: &Hay, rng: &mut Rng) -> Vec<Manifold> {
    let r = cfg.pick(0.3, 0.5);
    let seg = cfg.seg(8);
    let mut out = Vec::new();
    for _ in 0..cfg.choose(110, 26) {
        let (deg, h) = (rng.uniform(-180.0, 180.0), rng.uniform(2.6, 8.8));
        let (drop, turn, lift) = (rng.uniform(1.6, 3.4), rng.uniform(-16.0, 16.0), rng.uniform(0.0, 0.35));
        if occupied(deg, h) || occupied(deg + turn, h) {
            continue;
        }
        let low = (h - drop).max(0.1);
        let mid = hay.on(deg + 0.5 * turn, 0.5 * (h + low), 0.02);
        out.push(chain(&[hay.on(deg, h, -0.1), mid, hay.on(deg + turn, low, lift)], &[r], seg));
    }
    for _ in 0..cfg.choose(120, 30) {
        let k = f64::from(rng.integers(0, 3) as i32);
        let deg = rng.uniform(-180.0, 180.0);
        // from the middle of a course to its edge; the end hangs over it
        let edge = EAVE + k * COURSE;
        let (top, end) = (edge + rng.uniform(1.6, 3.2), edge - rng.uniform(0.1, 0.8));
        let turn = rng.uniform(-7.0, 7.0);
        let lip = hay.on(deg + 0.6 * turn, edge + 0.6, 0.05);
        let foot = polar(deg + turn, (lip - C).with_z(0.0).len() + rng.uniform(0.0, 0.25), end);
        out.push(chain(&[hay.on(deg, top, -0.05), lip, foot], &[r], seg));
    }
    for _ in 0..cfg.choose(46, 14) {
        let p = v(rng.uniform(-10.2, 10.2), rng.uniform(-10.4, 10.2), PH + 0.22);
        let d = rng.uniform(0.0, 180.0_f64).to_radians();
        let half = v(d.cos(), d.sin(), 0.0) * rng.uniform(0.7, 1.5);
        let ends = [p - half, p + half].map(|q| v(q[0].clamp(-10.8, 10.8), q[1].clamp(-10.8, 10.8), q[2]));
        out.push(chain(&ends, &[r], seg));
    }
    out
}

/// The pole the stack is built round, and four ropes tied to it, each with a stone that holds the cap down.
fn pole_and_ropes(cfg: &Cfg, hay: &Hay) -> Vec<Manifold> {
    let (seg, rr) = (cfg.seg(16), cfg.pick(0.42, 0.55));
    let top = polar(40.0, 0.5, 27.0);
    let mut out = vec![chain(&[polar(0.0, 0.0, 18.0), polar(0.0, 0.0, 23.0), top], &[0.85, 0.8, 0.7], seg)];
    out.extend([22.4, 23.1].map(|h| at(&torus(1.0, rr, 8, cfg.seg(32)), polar(0.0, 0.0, h))));
    for (i, deg) in [-12.0, 60.0, 118.0, 205.0].into_iter().enumerate() {
        let mut line = vec![polar(deg, 0.9, 22.6)];
        line.extend([20.8, 18.6, 16.4, 14.2, 12.0, 9.9].map(|h| hay.on(deg, h, 0.12)));
        let h = 6.2 - 0.5 * i as f64;
        let hang = (line[6] - C).with_z(0.0).len();
        let stone = polar(deg, hang - 0.2, h);
        line.push(stone + v(0.0, 0.0, 0.8));
        out.push(rope(&line, rr));
        let tilt = 12.0 * i as f64 - 15.0;
        let shape = sphere(1.0, cfg.seg(28)).scale(1.0, 1.3, 1.5).rotate(tilt, 0.0, deg);
        // the rope goes round the stone
        let band = torus(1.0, rr, 8, cfg.seg(28)).scale(1.0, 1.5, 1.0).rotate(90.0 + tilt, 0.0, deg);
        out.extend([at(&shape, stone), at(&band, stone)]);
    }
    out
}

/// Hayfork with three tines, thrust into the hay from the front right just over the goblin's ear.
fn fork(cfg: &Cfg, hay: &Hay) -> Manifold {
    let entry = hay.on(-50.0, FORK, 0.0);
    let out = v(0.36, -0.36, 0.86).unit();
    let wide = v(1.0, 1.0, 0.0).unit();
    let (seg, tine) = (cfg.seg(16), cfg.r_feature(0.36));
    let neck = entry + out * 3.6;
    let mut parts = vec![
        rod(neck, entry + out * 14.0, cfg.r_haft(0.55), seg),
        at(&sphere(cfg.r_haft(0.55), seg), entry + out * 14.0),
        // socket
        chain(&[neck - out * 0.2, neck + out * 1.5], &[0.8, 0.7], seg),
    ];
    for s in [-1.0, 0.0, 1.0] {
        let side = wide * (1.15 * s);
        let line = [neck, neck + side * 0.8 - out * 0.35, neck + side - out * 1.1, entry + side - out * 1.5];
        parts.push(chain(&line, &[tine * 1.15, tine * 1.15, tine, tine], seg));
    }
    union(&parts)
}

/// Wooden rake that leans on the back of the stack, its teeth in the cap.
fn rake(cfg: &Cfg) -> Manifold {
    let (foot, head) = (v(-10.2, 7.0, PH - 0.1), v(-5.3, 4.5, 16.2));
    let inward = v(C[0] - head[0], C[1] - head[1], 0.0).unit();
    let along = v(-inward[1], inward[0], 0.0);
    let (seg, r) = (cfg.seg(16), cfg.r_haft(0.5));
    let mut parts = vec![rod(foot, head, r, seg), chain(&[head - along * 2.5, head + along * 2.5], &[0.6], seg)];
    for t in linspace(-2.1, 2.1, cfg.choose(5, 4)) {
        let p = head + along * t;
        parts.push(chain(&[p, p + inward * 1.9 - v(0.0, 0.0, 0.3)], &[cfg.r_feature(0.36)], cfg.seg(12)));
    }
    union(&parts)
}

/// The nest the hen was taken from, with two eggs, and the feathers that lead from it to the goblin.
fn nest_and_feathers(cfg: &Cfg) -> Vec<Manifold> {
    let nest = v(-8.7, -8.8, PH + 0.35);
    let (r, seg) = (cfg.pick(0.32, 0.5), cfg.seg(10));
    let mut out = vec![at(&torus(1.45, 0.62, 12, cfg.seg(40)), nest), at(&sphere(1.0, cfg.seg(24)).scale(1.5, 1.5, 0.35), nest)];
    // straws laid round it, each a chord that rises over the next one
    for i in 0..cfg.choose(16, 8) {
        let a = 360.0 / cfg.pick(16.0, 8.0) * i as f64;
        let p = |deg: f64, r: f64, z: f64| nest + v(r * deg.to_radians().cos(), r * deg.to_radians().sin(), z);
        let z = 0.25 + 0.15 * (i % 3) as f64;
        out.push(chain(&[p(a, 1.75, z - 0.2), p(a + 28.0, 1.55, z + 0.15), p(a + 56.0, 1.85, z)], &[r], seg));
    }
    for (x, y, turn) in [(-0.55, 0.1, 20.0), (0.55, -0.15, -50.0)] {
        let e = sphere(1.0, cfg.seg(24)).scale(0.62, 0.8, 0.62).rotate(12.0, 0.0, turn);
        out.push(at(&e, nest + v(x, y, 0.72)));
    }
    for (x, y, turn) in [(-5.6, -9.9, 15.0), (-3.0, -10.3, -20.0), (0.2, -10.2, 38.0)] {
        // vane, thicker along the quill, and the bare end of the quill
        let vane = hull(&[
            egg(cfg, v(0.9, 0.0, 0.0), v(0.35, 0.25, 0.3)),
            egg(cfg, v(-0.1, 0.0, 0.0), v(0.7, 0.55, 0.3)),
            egg(cfg, v(-0.7, 0.0, 0.0), v(0.3, 0.35, 0.3)),
        ]);
        let quill = chain(&[v(1.0, 0.0, 0.15), v(-0.4, 0.0, 0.15), v(-1.5, 0.1, 0.1)], &[cfg.r_feature(0.3)], seg);
        out.push(at(&union(&[vane, quill]).rotate(0.0, 0.0, turn), v(x, y, PH + 0.25)));
    }
    out
}

/// Goblin, hen and chick.
fn actors(cfg: &Cfg) -> Manifold {
    let mut ops = goblin(cfg);
    ops.extend(hen(cfg));
    ops.extend(chick(cfg));
    let body = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.5));
    &body ^ &bx(-11.6, 11.6, -11.6, 11.6, PH - 0.4, 60.0)
}

/// Middle of the hand that holds the beak, and the direction of the beak.
const GRIP: V3 = v(-1.0, -9.1, 7.2);
const BEAK: V3 = v(0.745, -0.596, -0.298);

fn goblin(cfg: &Cfg) -> Vec<Op> {
    // it looks down at the chick
    let k = Local::new(v(1.8, -6.6, 9.2), rot(10.0, 0.0, 10.0), 1.15);
    // the ear beside the fork is laid back, the other one listens; both lie against the hay
    let mut o = head_ears(cfg, &k, Mood::Stare, [[4.0, 1.7, 2.3], [4.0, 0.6, -1.2]]);
    // straw for hair: on the skull from the crown to the brows
    let skull = |x: f64, y: f64| {
        let z = 1.0 - (x / 2.1).powi(2) - ((y - 0.25) / 2.15).powi(2);
        [x, y, 0.45 + 1.85 * z.max(0.0).sqrt()]
    };
    let hair = cfg.pick(0.27, 0.45);
    for (x, lean, y) in cfg.choose(
        vec![(-1.2, -0.25, -0.9), (-0.7, 0.2, -1.45), (-0.2, -0.3, -1.3), (0.35, 0.15, -1.5), (0.9, 0.3, -1.15), (1.35, 0.1, -0.8)],
        vec![(-0.9, -0.2, -1.1), (0.0, 0.2, -1.4), (0.95, 0.2, -1.1)],
    ) {
        let line = [skull(x, 0.9), skull(x + 0.4 * lean, 0.2), skull(x + lean, y)];
        o.push(add(k.vine(&line, &[hair, hair, hair]), 0.03));
    }

    // left hand: a finger on its lips
    let (finger, hand) = (cfg.pick(0.3, 0.42), v(1.0, -2.1, -2.9));
    let wrist = k.p(1.2, -1.9, -3.4);
    o.push(add(k.ell([hand[0], hand[1], hand[2]], [0.85, 0.5, 0.75]), 0.2));
    o.push(add(k.vine(&[[0.4, -2.35, -2.6], [0.3, -2.55, -1.8], [0.1, -2.35, -0.75]], &[finger * 1.1, finger * 1.1, finger]), 0.08));
    for i in 0..cfg.choose(3, 2) {
        let x = 0.85 + cfg.pick(0.44, 0.7) * f64::from(i);
        let z = -2.35 - 0.08 * f64::from(i);
        o.push(add(k.vine(&[[x, -2.2, z], [x, -2.7, z - 0.15], [x - 0.05, -2.65, z - 0.75]], &[finger; 3]), 0.05));
    }
    o.push(add(k.cone([0.4, -2.2, -3.1], [1.05, -2.85, -2.85], finger, finger), 0.06)); // thumb over them
    let elbow = v(5.4, -7.4, 4.1);
    o.extend(arm(v(5.5, -3.6, 4.0), elbow, wrist));

    // right hand: round the beak
    let elbow = v(0.2, -7.6, 4.7);
    let to_arm = v(0.9, 0.7, -1.7);
    let m = frame(BEAK, to_arm); // third axis along the beak, second one towards the arm
    let (side, back) = (m.0[0], m.0[1]);
    let palm = GRIP + back * 0.8;
    let n = cfg.choose(4, 3);
    o.push(add(Ellipsoid(palm, v(0.7, 0.45, 1.0), m), 0.15));
    for i in 0..n {
        let z = (f64::from(i) - 0.5 * f64::from(n - 1)) * cfg.pick(0.5, 0.75);
        let ring = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            GRIP + BEAK * z + (back * c + side * s) * 0.72
        };
        let line = [-30.0, 20.0, 70.0, 120.0, 165.0].map(ring);
        for w in line.windows(2) {
            o.push(add(Cone(w[0], w[1], finger, finger), 0.05));
        }
        o.push(add(Sphere(ring(20.0), finger * 1.2), 0.05)); // knuckle
    }
    let thumb = [palm - side * 0.5, GRIP - side * 0.8 - back * 0.1 + BEAK * 0.3, GRIP - side * 0.35 - back * 0.7 + BEAK * 0.45];
    for w in thumb.windows(2) {
        o.push(add(Cone(w[0], w[1], finger * 1.1, finger), 0.08));
    }
    o.extend(arm(v(0.8, -4.9, 4.2), elbow, palm + to_arm.unit() * 0.4));

    // its feet at the bottom of the stack
    for (side, ankle, fwd) in [(-1.0, v(0.7, -5.2, PH + 1.15), v(-0.25, -1.0, 0.0)), (1.0, v(4.5, -4.7, PH + 1.15), v(0.4, -1.0, 0.0))] {
        let (body, toes) = foot_ops(cfg, ankle, fwd, PH, side, 0.0, 1.05, v(0.0, 0.5, 1.0));
        o.extend(body);
        o.extend(toes);
        o.push(add(Cone(ankle, ankle + v(0.0, 1.4, 1.6), 0.6, 0.7), 0.3)); // shin, into the hay
    }
    o
}

/// Thin arm in a rolled-up sleeve, from inside the hay.
fn arm(root: V3, elbow: V3, wrist: V3) -> Vec<Op> {
    let cuff = elbow.lerp(wrist, 0.35);
    vec![
        add(Cone(elbow, wrist, 0.62, 0.5), 0.12),
        add(Cone(root, elbow, 0.95, 0.85), 0.05),
        add(Cone(elbow, cuff, 0.85, 0.8), 0.1),
        add(Ring(cuff, (wrist - elbow).unit(), 0.66, 0.32), 0.06),
    ]
}

/// The hen: it sits half in the hay, wings out, and struggles.
fn hen(cfg: &Cfg) -> Vec<Op> {
    let e = |c: V3, r: V3| Ellipsoid(c, r, M3::ID);
    let body = v(-4.6, -5.7, 4.8);
    let amp = cfg.pick(0.2, 0.0);
    // rows of feathers, each with its round edge over the next one
    let feathers = move |p: V3| {
        let q = p - body;
        let around = q[1].atan2(q[2]) * 2.1;
        let row = q[0] / 0.95;
        let shift = if row.floor().rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let round = (std::f64::consts::PI * (around + shift)).sin().abs();
        -amp * (1.0 - (row - 0.35 * round).rem_euclid(1.0))
    };
    let mut o = vec![
        add(Displace(e(body, v(2.35, 1.75, 1.8)), feathers, 0.25), 0.0),
        add(Displace(e(v(-3.3, -6.5, 5.2), v(1.5, 1.45, 1.5)), feathers, 0.25), 0.5),
    ];
    // neck, stretched towards the hand
    let head = v(-2.5, -8.0, 7.75);
    o.push(add(Cone(v(-3.2, -6.9, 5.9), v(-2.7, -7.8, 7.4), 1.1, 0.7), 0.4));
    o.push(add(Sphere(head, 0.88), 0.2));
    // the beak runs through the fist and comes out at its front
    let point = cfg.pick(0.26, 0.5);
    o.push(add(Cone(head + BEAK * 0.6, GRIP + BEAK * 1.5, 0.45, point), 0.1));
    for (x, z, r) in [(0.45, 0.95, 0.36_f64), (-0.1, 1.12, 0.42), (-0.65, 0.9, 0.36)] {
        o.push(add(Sphere(head + v(0.8 * x, -0.65 * x, z), r.max(cfg.pick(0.3, 0.5))), 0.08)); // comb
    }
    // eye wide open, on the side seen from the front
    let eye = head + v(-0.25, -0.78, 0.22);
    o.push(add(Sphere(eye, cfg.pick(0.34, 0.42)), 0.03));
    o.push(crate::sdf::sub(Sphere(eye + v(0.0, -0.36, 0.0), cfg.pick(0.14, 0.2)), 0.02));
    // tail
    let t = cfg.pick(0.7, 1.0);
    for (x, y, z) in [(-7.9, -6.9, 7.3), (-7.5, -6.5, 8.3), (-6.7, -6.0, 8.9)] {
        o.push(add(FlatCone::new(v(-6.0, -5.9, 5.3), v(x, y, z), 0.7, 0.55, t, v(1.0, 0.0, 0.6)), 0.2));
    }
    // the free wing beats: arm and a fan of flight feathers
    let shoulder = v(-3.9, -7.7, 5.5);
    let fan: Vec<V3> = cfg.choose(
        vec![v(-7.1, -9.0, 4.4), v(-7.4, -9.6, 5.6), v(-7.1, -10.0, 6.8), v(-6.3, -10.1, 7.8)],
        vec![v(-7.1, -9.1, 4.6), v(-7.3, -9.8, 6.1), v(-6.5, -10.1, 7.6)],
    );
    o.push(add(Cone(shoulder, v(-5.2, -8.9, 6.4), 0.75, 0.5), 0.35));
    for tip in fan {
        let blade = FlatCone::new(shoulder.lerp(tip, 0.15), tip, 0.6, 0.45, cfg.pick(0.62, 1.0), v(0.3, -0.3, 1.0));
        o.push(add(blade, 0.12));
    }
    // legs braced on the ground
    let toe = cfg.r_haft(0.42);
    for (hip, foot) in [(v(-3.7, -7.2, 3.7), v(-3.1, -8.2, PH + 0.3)), (v(-5.2, -7.0, 3.6), v(-5.9, -7.7, PH + 0.3))] {
        let knee = hip.lerp(foot, 0.45) + v(0.0, 0.45, 0.1);
        o.push(add(Cone(hip, knee, 0.8, 0.5), 0.3));
        o.push(add(Cone(knee, foot, 0.48, 0.45), 0.1));
        for (x, y) in [(-0.85, -0.9), (0.0, -1.25), (0.85, -0.9), (0.0, 0.8)] {
            o.push(add(Cone(foot, foot + v(x, y, -0.05), toe, toe * 0.9), 0.08));
        }
    }
    o
}

/// The chick in front of the goblin, its beak wide open.
fn chick(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(7.6, -9.2, PH), rot(0.0, 0.0, -96.0), cfg.pick(1.0, 1.25));
    let mut o = vec![
        add(k.ell([0.0, 0.25, 1.2], [0.88, 1.05, 0.85]), 0.0),
        add(k.cone([0.0, 1.0, 1.4], [0.0, 1.45, 1.75], 0.42, 0.32), 0.2), // tail
        add(k.sphere([0.0, -0.5, 2.3], 0.7), 0.2),
    ];
    let point = cfg.pick(0.2, 0.4);
    o.push(add(k.cone([0.0, -0.95, 2.5], [0.0, -1.7, 3.0], 0.32, point), 0.06));
    o.push(add(k.cone([0.0, -0.9, 2.15], [0.0, -1.65, 2.05], 0.3, point), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.7 * s, 0.1, 1.45], [1.35 * s, 0.6, 1.85], 0.42, 0.32), 0.12)); // stubs of wings, spread
        o.push(add(k.sphere([0.5 * s, -0.8, 2.6], cfg.pick(0.24, 0.32)), 0.03)); // eye
        o.push(add(k.cone([0.4 * s, 0.1, 0.6], [0.42 * s, 0.0, 0.2], 0.45, 0.42), 0.1));
        o.push(add(k.cone([0.42 * s, 0.1, 0.22], [0.5 * s, -0.75, 0.2], 0.42, 0.34), 0.1)); // foot
    }
    o
}
