//! Habergeiß (#2805), Large, 50 mm base: the ghostly bird of Alpine folklore (Bavaria, Austria) with three legs and the head of a goat. It
//! bleats at night, and whoever imitates its cry is punished for it.
//! Here a villager has dressed up as the Habergeiß for the winter parade: a bed sheet with goose feathers, and a wooden goat's head with
//! a snapping jaw on a pole, which is the third leg. The real one has heard the bleating, takes the wooden head for one of its own, and has
//! brought it a gingerbread heart.
//! The bird stands right of the middle (x > 0) and looks at the wooden head on the left, in front.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::deer;
use crate::kits::folk::{curve, Mouth};
use crate::kits::legends::{eye, floor, fur, hide, on, person, TOP as H, WIDE};
use crate::kits::person::open_hand;
use crate::kits::place::{facing, Local};
use crate::kits::plumage::Plume;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, boulder, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const SEED: u64 = 2805;
/// Middle of the bird's trunk, and the way it faces.
const TRUNK: V3 = on(6.5, 5.0, 15.5);
const AHEAD: V3 = v(-0.4, -0.917, 0.0);
/// Half axes of the trunk (across, to the back, along), and its axis from the tail to the breast.
const GIRTH: V3 = v(5.3, 5.1, 8.5);
const AXIS: V3 = v(0.0, -0.66, 0.75);
/// Middle of the skull in the frame of the trunk, scale of the head, and where the muzzle points.
const SKULL: [f64; 3] = [0.0, -7.6, 12.2];
const HEAD_S: f64 = 0.95;
const GAZE: V3 = v(-0.7, -0.66, -0.26);
/// Feet in the frame of the trunk: right, left, and the third one in front. They stand on the snow.
const FEET: [[f64; 2]; 3] = [[-5.6, 1.4], [5.4, 1.2], [1.5, -6.0]];
/// Line of the left horn in the frame of the head.
const HORN: [[f64; 3]; 5] = [[0.8, 0.2, 1.1], [1.3, 0.6, 3.4], [2.1, 2.2, 5.3], [3.0, 4.4, 5.6], [3.7, 5.9, 4.4]];
const HORN_R: [f64; 5] = [1.0, 0.92, 0.75, 0.6, 0.5];
/// Depth of the snow where someone stands.
const SNOW: f64 = 0.45;
/// The pole: its foot, and its upper end in the wooden head.
const POLE: [V3; 2] = [on(-9.0, -11.6, 0.3), on(-10.0, -9.6, 22.0)];
/// Middle of the villager's right palm, held up.
const PALM: V3 = on(-18.3, -8.0, 14.6);
const LANTERN: V3 = on(13.2, -13.4, 0.2);
/// Triplets of tracks by which the bird came: middle and direction in degrees.
const TRACKS: [[f64; 3]; 3] = [[-1.0, 18.0, 55.0], [-9.0, 13.4, 35.0], [17.6, -5.5, 80.0]];

/// Frame of the bird: -y ahead, x to its left, the origin in the middle of the trunk.
fn bird() -> Local {
    Local::new(TRUNK, facing(AHEAD, UP), 1.0)
}

fn head_frame() -> Local {
    Local::new(bird().p(SKULL[0], SKULL[1], SKULL[2]), facing(GAZE, UP), HEAD_S)
}

fn wooden() -> Local {
    Local::new(POLE[1] + UP * 0.6, facing(v(0.3, -1.0, -0.05), UP + v(-0.12, 0.0, 0.0)), 0.95)
}

/// The heart hangs from both corners of the mouth.
fn heart_frame() -> Local {
    let c = head_frame().p(0.0, -5.6, -1.0);
    Local::new(c - UP * 6.6, facing(v(-0.12, -1.0, 0.15), UP), 1.0)
}

fn foot(i: usize) -> V3 {
    let [x, y] = FEET[i];
    bird().p(x, y, 0.0).with_z(H + SNOW + 0.65)
}

fn villager() -> Pose {
    Pose {
        scale: 0.6,
        pelvis: on(-13.0, -5.2, 8.7),
        pelvis_rot: v(3.0, 0.0, 14.0),
        chest_rot: v(2.0, 0.0, 4.0),
        head_rot: v(-4.0, -6.0, 2.0),
        head_scale: 1.5,
        arm_mul: 1.12,
        ankle: Sides(on(-15.0, -5.4, 1.3), on(-11.4, -5.0, 1.3)),
        hand: Sides(PALM - UP * 0.2, POLE[0].lerp(POLE[1], 0.52)),
        knee_pole: Sides(v(0.5, -1.0, 0.0), v(-0.4, -1.0, 0.0)), // knocking knees
        elbow_pole: Sides(v(-0.6, 0.2, -1.0), v(0.7, 0.2, -1.0)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
}

/// Height of the snow over (x, y): drifts, a trodden ring under each foot, three-toed tracks.
fn snow(cfg: &Cfg) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (drift, grain) = (Noise3::new(4.6, SEED), Noise3::new(1.1, SEED + 1));
    let fine = cfg.pick(0.06, 0.03);
    let a = villager().ankle;
    let level: Vec<V3> = (0..3).map(foot).chain([a.0, a.1, POLE[0], LANTERN]).collect();
    let mut toes = Vec::new();
    for [x, y, deg] in TRACKS {
        let m = rot(0.0, 0.0, deg);
        for (dx, dy) in [(-1.9, 0.6), (1.9, 0.6), (0.0, -1.5)] {
            let c = v(x, y, 0.0) + m * v(dx, dy, 0.0);
            for t in [-38.0, 0.0, 38.0, 180.0] {
                let d = m * rot(0.0, 0.0, t) * v(0.0, -1.0, 0.0);
                toes.push((c, c + d * if t == 180.0 { 0.9 } else { 1.7 }));
            }
        }
    }
    move |x, y| {
        let p = v(x, y, 0.0);
        let mut h = 0.65 + 0.3 * drift.at(v(x, 1.5 * y, 0.0)) + fine * grain.at(v(x, y, 4.0));
        for q in &level {
            let r = (p - q.with_z(0.0)).len();
            h = SNOW + (h - SNOW) * step(1.6, 3.2, r);
        }
        for (a, b) in &toes {
            let d = *b - *a;
            let t = ((p - *a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            h -= 0.5 * (1.0 - (p - *a - d * t).len() / 0.55).max(0.0);
        }
        h.clamp(0.08, 1.0)
    }
}

/// Small feather that lies along `flow` on a surface with the normal n.
fn small(cfg: &Cfg, p: V3, flow: V3, n: V3, len: f64, w: f64) -> Op {
    let mut q = Plume::new(p - flow * (0.25 * len), flow + n * 0.16, n, len, w, cfg.pick(0.4, 0.52));
    (q.cup, q.shaft, q.taper) = (0.3 * w, (cfg.pick(0.15, 0.0), 0.24), 1.3);
    add(q, 0.12)
}

/// Trunk in rows of feathers, tail, and a folded wing on each side.
fn plumage(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = bird();
    let axis = l.r * AXIS.unit();
    let m = basis(axis, l.dir(0.0, 0.75, 0.66));
    o.push(add(Ellipsoid(TRUNK, GIRTH, m), 0.8));
    for i in 0..7 {
        let a = (f64::from(i) - 3.0) / 3.0;
        let way = l.dir(0.3 * a, 0.68, -0.7);
        let root = l.p(1.6 * a, 4.4, -4.0 - 0.3 * a * a);
        let mut q = Plume::new(root, way, l.dir(0.5 * a, 0.7, 0.68), 8.8 - 1.0 * a * a, 1.2, cfg.pick(0.44, 0.58));
        (q.sag, q.barbs, q.bars) = (0.3, cfg.pick(0.05, 0.0), (cfg.pick(0.12, 0.0), 2.0));
        o.push(add(q.rolled(0.18), 0.12));
    }
    let mut g = Rng::new(SEED + 2);
    // rows from the tail to the breast; each feather covers the roots of the row behind it
    for row in 0..9 {
        let t = -0.8 + 0.2 * f64::from(row);
        let wide = (1.0 - t * t).max(0.05).sqrt();
        let n = (6.0 + 8.0 * wide) as i32;
        for i in 0..n {
            let a = TAU * (f64::from(i) + 0.5 * f64::from(row % 2)) / f64::from(n);
            let s = v(wide * a.sin(), wide * a.cos(), t);
            let normal = (m * s.zip(GIRTH, |x, y| x / y)).unit();
            o.push(small(cfg, TRUNK + m * s.zip(GIRTH, |x, y| x * y), (-axis).perp(normal).unit(), normal, 3.7 * g.uniform(0.9, 1.12), 1.15));
        }
    }
    for s in [-1.0, 1.0] {
        let at = |x: f64, y: f64, z: f64| l.p(s * x, y, z);
        let way = l.dir(-0.13 * s, 0.72, -0.68);
        let face = l.dir(s, 0.1, 0.12);
        o.push(add(Ellipsoid(at(4.8, -0.2, -0.8), v(1.7, 4.4, 7.4), basis(way, UP)), 0.6));
        o.push(add(curve(&[at(3.8, -4.9, 4.3), at(5.2, -5.3, 2.6), at(5.6, -4.7, 0.2)], &[2.2, 1.9, 1.5]), 0.8));
        // rows: roots at the lower and upper end, how far out, how many, length, half width
        let rows = [
            (at(5.6, -3.9, -3.3), at(5.5, 0.5, 2.3), 0.0, 8, 12.4, 1.1),
            (at(5.7, -4.3, -2.6), at(5.4, -0.5, 3.3), 0.5, 8, 6.8, 1.05),
            (at(5.6, -4.8, -1.4), at(5.1, -1.8, 4.1), 0.9, 7, 4.5, 1.0),
            (at(5.4, -5.5, -0.1), at(4.8, -3.4, 4.8), 1.25, 6, 3.2, 0.95),
        ];
        for (k, (low, high, out, n, len, wide)) in rows.into_iter().enumerate() {
            for i in 0..n {
                let t = f64::from(i) / f64::from(n - 1);
                let len = if k == 0 { len * (1.0 - 0.16 * t) } else { len };
                let way = l.dir(-0.13 * s, 0.67 + 0.1 * t, -0.68);
                let mut q = Plume::new(low.lerp(high, t) + face * out, way, face, len, wide, cfg.pick(0.42, 0.55));
                (q.sag, q.barbs) = (0.22, cfg.pick(0.05, 0.0));
                o.push(add(q.rolled(-0.2 * s), 0.12));
            }
        }
    }
}

/// Three feathered thighs, scaly shanks, and toes with claws.
fn legs(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = bird();
    let hips = [[-2.6, 0.2, -4.6], [2.6, 0.2, -4.6], [0.5, -2.6, -3.2]];
    let knees = [[-4.4, -1.4, -8.2], [4.3, -1.6, -8.2], [1.3, -5.4, -7.6]];
    for i in 0..3 {
        let [hip, knee] = [hips[i], knees[i]].map(|q| l.p(q[0], q[1], q[2]));
        let c = foot(i);
        o.push(add(Cone(hip, knee, 2.7, 1.4), 0.7));
        let down = (knee - hip).unit();
        for (row, t) in [0.95, 0.68, 0.42].into_iter().enumerate() {
            for k in 0..8 {
                let (s, e) = (TAU * (k as f64 + 0.5 * (row % 2) as f64) / 8.0).sin_cos();
                let n = v(s, -e, 0.0).perp(down).unit();
                o.push(small(cfg, hip.lerp(knee, t) + n * (2.6 - 1.3 * t), down, n, 2.9, 0.9));
            }
        }
        o.push(add(Cone(knee, c, cfg.pick(0.95, 1.05), cfg.pick(0.85, 0.95)), 0.3));
        for t in linspace(0.45, 0.88, 4) {
            o.push(add(Ring(knee.lerp(c, t), (c - knee).unit(), 0.8, cfg.pick(0.3, 0.38)), 0.1));
        }
        o.push(add(Sphere(c, 1.1), 0.3));
        let turn = [-16.0, 14.0, 4.0][i];
        for (deg, len) in [(-36.0, 3.1), (0.0, 3.7), (36.0, 3.1), (180.0, 2.1)] {
            let d = rot(0.0, 0.0, deg + turn) * AHEAD;
            let toe = [c, c + d * (0.5 * len) + UP * 0.15, c + d * len - UP * 0.15];
            o.push(add(vine(&toe, &[0.95, 0.8, 0.72]), 0.2));
            o.push(add(Sphere(toe[1], 0.92), 0.15));
            let claw = [toe[2] + UP * 0.1, toe[2] + d + UP * 0.1, toe[2] + d * 1.7 - UP * 0.6];
            o.push(add(vine(&claw, &[0.62, 0.5, cfg.pick(0.28, 0.45)]), 0.08));
        }
    }
}

/// Shaggy neck and the goat's head, in love: heavy lids, ears forward, the ribbon between its lips.
fn goat(o: &mut Vec<Op>, cfg: &Cfg) {
    let (b, l) = (bird(), head_frame());
    let neck = [b.p(0.0, -3.6, 4.6), b.p(0.0, -5.6, 7.6), l.p(0.0, 1.5, -2.6), l.p(0.0, 0.3, -0.3)];
    let throat = vec![add(vine(&neck, &[3.7, 2.8, 2.1, 1.7]), 0.8)];
    let keep = move |p: V3| l.local(p)[1] > 0.2;
    let coat = fur(cfg, &throat, &[(l.p(0.0, 1.0, -1.2), neck[1]), (neck[1], neck[0])], 1.35, (0.46, 2.3), SEED + 4, keep);
    o.extend(throat);
    // where hair turns into feathers
    let axis = (neck[0] - neck[1]).unit();
    let m = basis(axis, b.dir(0.0, 1.0, 0.0));
    for (up, n, len, r) in [(0.9, 15, 3.8, 3.0), (-0.5, 13, 3.3, 2.6)] {
        for i in 0..n {
            let (s, c) = (TAU * (f64::from(i) + if up > 0.0 { 0.5 } else { 0.0 }) / f64::from(n)).sin_cos();
            let d = m * v(s, c, 0.0);
            let mut q = Plume::new(neck[0].lerp(neck[1], 0.35) + axis * up + d * r, axis + d * 0.35, d - axis * 0.3, len, 0.9, cfg.pick(0.42, 0.55));
            q.sag = 0.3;
            o.push(add(q, 0.15));
        }
    }
    o.extend(coat);

    o.extend(deer::head(&l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.15], [0.0, -5.7, -1.15]]));
    let line = cfg.pick(0.16, 0.23) / l.s;
    let thin = cfg.pick(0.32, 0.48) / l.s;
    for s in [-1.0, 1.0] {
        o.push(sub(l.vine(&[[0.3 * s, -7.1, -0.65], [0.85 * s, -5.9, -0.8], [1.1 * s, -4.3, -0.7], [1.45 * s, -3.0, -0.05]], &[line]), 0.04));
        o.push(sub(l.vine(&[[0.35 * s, -7.05, 0.15], [0.62 * s, -6.8, 0.45], [0.85 * s, -6.3, 0.4]], &[1.2 * line]), 0.05));
        // the pupils of a goat lie flat; the lid hangs over half of the eye
        o.extend(eye(cfg, &l, [1.1 * s, -1.75, 0.7], 0.8, [0.75 * s, -0.75, -0.15], [0.55, 0.26]));
        o.push(add(l.ell_r([1.18 * s, -1.75, 1.12], [0.88, 0.98, 0.42], rot(0.0, 14.0 * s, 0.0)), 0.05));
        for k in 0..cfg.choose(3, 0) {
            // lashes
            let y = -2.5 + 0.6 * f64::from(k);
            o.push(add(l.cone([1.7 * s, y, 0.95], [2.45 * s, y - 0.35, 1.3], 0.8 * thin, 0.7 * thin), 0.05));
        }
        o.push(add(l.vine(&[[1.3 * s, 0.4, 0.7], [2.8 * s, 0.2, 0.9], [4.3 * s, -0.3, 0.1]], &[0.7, 0.95, thin]), 0.2));
        o.push(sub(l.vine(&[[2.0 * s, -0.55, 0.8], [2.9 * s, -0.7, 0.75], [3.7 * s, -0.7, 0.3]], &[0.32, 0.4, 0.2]), 0.08));
        let horn = HORN.map(|q| [q[0] * s, q[1], q[2]]);
        o.push(add(l.vine(&horn, &HORN_R), 0.12));
        let ring = sculpt::spline(&horn.map(|q| l.p(q[0], q[1], q[2])), 6);
        for i in (2..ring.len() - 7).step_by(cfg.choose(2, 3)) {
            let t = i as f64 / (ring.len() - 1) as f64;
            o.push(add(Ring(ring[i], (ring[i + 1] - ring[i - 1]).unit(), (0.98 - 0.55 * t) * l.s, cfg.pick(0.2, 0.28)), 0.06));
        }
    }
    // beard, blown a little to the side, and a forelock
    for (x, y, z) in [(-0.75, -4.6, -3.8), (-0.3, -5.1, -4.5), (0.2, -4.7, -4.9), (0.65, -4.4, -4.0)] {
        o.push(add(l.vine(&[[0.6 * x, -4.9, -1.4], [x, 0.5 * y - 2.5, 0.5 * z - 0.9], [x + 0.35, y + 0.4, z]], &[0.6, 0.5, thin]), 0.12));
    }
    for x in [-0.55, 0.0, 0.55] {
        o.push(add(l.vine(&[[0.5 * x, 0.2, 1.4], [0.9 * x, -1.2, 1.95], [1.3 * x, -2.4, 1.45]], &[0.55, 0.48, thin]), 0.12));
    }
}

/// Gingerbread heart with a rim of icing and a small heart on it, on a ribbon out of the bird's mouth.
fn heart(o: &mut Vec<Op>, cfg: &Cfg) {
    let (l, h) = (heart_frame(), head_frame());
    let half = cfg.pick(0.62, 0.75);
    let f = move |p: V3| {
        let q = l.local(p);
        let (x, z) = (q[0].abs(), q[2]);
        // a lobe on each upper side, below them a wedge that touches both
        let lobe = (x - 1.0).hypot(z - 0.75) - 1.5;
        let wedge = ((x - z) * 0.7071 - 1.68).max(z - 1.1).max(x - 2.45);
        let edge = lobe.min(wedge);
        smax(edge, q[1].abs() - half, 0.3)
    };
    let e = V3::splat(3.6);
    o.push(add(Func(f, l.c - e, l.c + e), 0.05));
    let line = |k: f64, y: f64| -> Vec<V3> {
        [[0.0, 1.25], [0.75, 2.05], [1.6, 2.0], [2.3, 1.2], [2.15, 0.1], [1.1, -1.05], [0.0, -2.05], [-1.1, -1.05], [-2.15, 0.1], [-2.3, 1.2], [-1.6, 2.0], [-0.75, 2.05], [0.0, 1.25]]
            .map(|q| l.p(k * q[0], y, k * q[1]))
            .to_vec()
    };
    o.push(add(curve(&line(0.92, -half), &[cfg.pick(0.3, 0.42)]), 0.05));
    o.push(add(curve(&line(0.42, -half), &[cfg.pick(0.24, 0.36)]), 0.05));
    let r = cfg.pick(0.38, 0.52);
    for s in [-1.0, 1.0] {
        let (a, b) = (h.p(0.75 * s, -5.9, -0.95), l.p(1.1 * s, 0.0, 1.6));
        o.push(add(vine(&[a, a.lerp(b, 0.5) + UP * 0.1, b], &[r]), 0.06));
        o.push(add(Sphere(a, r + 0.15), 0.08));
    }
}

/// The man under the sheet: he has seen it.
fn man(o: &mut Vec<Op>, cfg: &Cfg) -> Joints {
    let (j, body) = person(cfg, &villager(), Mouth::Grit, (0.17, 0.12), true);
    o.extend(body);
    let l = Local::new(j.head, j.rh, j.hs);
    let b = cfg.pick(0.24, 0.36);
    for s in [-1.0, 1.0] {
        // brows raised high
        o.push(add(l.vine(&[[0.3 * s, -1.85, 1.05], [0.8 * s, -1.75, 1.2], [1.35 * s, -1.4, 0.85]], &[b]), 0.08));
    }
    o.push(add(l.vine(&[[-1.0, -2.3, -0.95], [0.0, -2.6, -0.88], [1.0, -2.3, -0.95]], &[0.24, 0.34, 0.24]), 0.08)); // moustache
    o.extend(open_hand(cfg, PALM, UP * 1.0 + v(-0.25, 0.0, 0.0), v(0.1, -1.0, 0.0), 1.05, 0.12, 0.5, false));
    j
}

/// Radius of the sheet at a height over the base top.
fn sheet_radius(z: f64) -> f64 {
    let t = ((14.4 - z) / 12.0).clamp(0.0, 1.0);
    3.1 + 2.6 * t.powf(0.8)
}

/// Where the sheet hangs from.
const SHEET: V3 = on(-13.0, -5.0, 0.0);

/// The bed sheet: a hood and a cloak open in front, patched with goose feathers.
fn sheet(o: &mut Vec<Op>, cfg: &Cfg, j: &Joints) {
    let l = Local::new(j.head, j.rh, j.hs);
    let half = cfg.pick(0.5, 0.6);
    let fold = |a: f64, z: f64| 0.32 * (7.0 * a + 0.12 * z).sin() * step(14.0, 7.0, z);
    let f = move |p: V3| {
        let q = p - SHEET;
        let a = q[0].atan2(q[1]); // 0 behind him
        let z = q[2];
        let side = (q[0].hypot(q[1]) - sheet_radius(z) - fold(a, z)).abs() - half;
        let ends = (z - 14.6).max(2.0 + 0.5 * (3.0 * a).sin() - z);
        let gap = (a.abs() - 2.0) * 3.4;
        0.8 * smax(side, ends.max(gap), 0.4)
    };
    o.push(add(Func(f, SHEET + v(-6.9, -6.9, 1.2), SHEET + v(6.9, 6.9, 15.2)), 0.25));
    // it lies on the shoulders and is pulled over the head
    let c = Local::new(j.neck, j.rc, j.s);
    o.push(add(c.ell([0.0, 0.9, -0.9], [4.6, 2.7, 1.9]), 0.5));
    o.push(add(hide(l.ell([0.0, 0.75, 0.4], [2.3, 2.15, 2.45]), 1.2, 0.1, SEED + 5), 0.15));
    let rim: Vec<[f64; 3]> = linspace(-2.45, 2.45, 13).map(|a| [2.12 * a.sin(), -0.75 - 0.35 * a.cos(), 0.15 + 2.3 * a.cos()]).collect();
    o.push(add(l.vine(&rim, &[0.42]), 0.12));
    let mut g = Rng::new(SEED + 6);
    for row in 0..cfg.choose(4, 3) {
        let z = 12.4 - 2.7 * f64::from(row);
        for i in 0..7 {
            let a = -1.75 + 0.58 * (f64::from(i) + 0.5 * f64::from(row % 2)) + g.uniform(-0.1, 0.1);
            let n = v(a.sin(), a.cos(), 0.0);
            let p = SHEET + n * (sheet_radius(z) + fold(a, z) + 0.35) + UP * z;
            let way = v(g.uniform(-0.35, 0.35), g.uniform(-0.2, 0.2), -1.0) + n * 0.2;
            o.push(small(cfg, p, way.unit(), n, g.uniform(2.5, 3.2), 0.8));
        }
    }
}

/// The carnival head: a block of wood, a jaw on a hinge, painted eyes that do not match, sticks for horns, a beard of straw. Its pole ends
/// in a carved bird's foot.
fn puppet(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = wooden();
    let r = cfg.r_haft(0.55);
    o.push(add(Cone(POLE[0], l.p(0.0, 0.0, 0.0), r, r), 0.1));
    for deg in [-40.0, 0.0, 40.0] {
        let d = rot(0.0, 0.0, deg) * v(0.1, -1.0, 0.0);
        let c = POLE[0] + UP * 0.6;
        o.push(add(Cone(c, c + d * 2.7 - UP * 0.35, 0.75, 0.55), 0.06));
    }
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.55, 1.75, 1.5], 0.25), 0.05));
    o.push(add(l.cuboid_r([0.0, -3.2, -0.1], [1.1, 2.3, 0.75], 0.2, rot(6.0, 0.0, 0.0)), 0.05));
    // the jaw has dropped, too
    o.push(add(l.cuboid_r([0.0, -2.75, -1.95], [0.95, 2.2, 0.42], 0.15, rot(20.0, 0.0, 0.0)), 0.05));
    o.push(add(l.cone([-1.35, -0.9, -1.2], [1.35, -0.9, -1.2], 0.5, 0.5), 0.05));
    let groove = cfg.pick(0.13, 0.2);
    let n = cfg.choose(3, 2);
    for i in 0..n {
        // grain
        let x = 1.6 * ((f64::from(i) + 0.5) / f64::from(n) - 0.5);
        o.push(sub(l.vine(&[[x, -1.9, 0.85], [x + 0.12, -3.4, 0.8], [x, -5.4, 0.92]], &[groove]), 0.03));
    }
    for (s, r) in [(-1.0, 0.72), (1.0, 0.55)] {
        let c = l.p(0.85 * s, -1.75, 1.1);
        o.push(add(Sphere(c, 0.45 * r), 0.03));
        o.push(add(Ring(c, l.dir(0.0, 1.0, 0.0), r, cfg.pick(0.2, 0.28)), 0.04));
        o.push(sub(l.sphere([0.5 * s, -5.55, 0.25], cfg.pick(0.22, 0.28)), 0.03));
        // teeth: pegs in the upper jaw
        for y in cfg.choose(vec![-3.4, -4.3, -5.1], vec![-3.6, -4.9]) {
            o.push(add(l.cone([0.75 * s, y, -0.6], [0.75 * s, y, -1.2], cfg.pick(0.26, 0.36), cfg.pick(0.22, 0.34)), 0.03));
        }
        // horn: a crooked stick; ear: a flap of leather
        let w = cfg.pick(0.5, 0.6);
        o.push(add(l.vine(&[[0.85 * s, 0.4, 1.2], [1.3 * s, 0.6, 2.9], [1.2 * s + 0.4, 1.5, 4.2], [2.0 * s, 2.3, 5.0]], &[1.25 * w, 1.1 * w, w, 0.8 * w]), 0.08));
        o.push(add(l.cone([1.2 * s + 0.1, 0.8, 3.4], [1.9 * s, 0.4, 4.3], 0.8 * w, 0.7 * w), 0.08));
        o.push(add(l.ell_r([2.2 * s, 0.5, -0.1], [1.35, cfg.pick(0.32, 0.45), 0.7], rot(0.0, 32.0 * s, 0.0)), 0.06));
    }
    let straw = cfg.pick(0.3, 0.42);
    for i in 0..cfg.choose(6, 4) {
        let (s, c) = (TAU * f64::from(i) / f64::from(cfg.choose(6, 4))).sin_cos();
        o.push(add(l.vine(&[[0.2 * s, -4.1 + 0.2 * c, -2.5], [0.45 * s, -4.1 + 0.4 * c, -3.6], [0.95 * s, -4.1 + 0.8 * c, -4.6]], &[straw]), 0.06));
    }
}

/// Lantern that the man has put down: the light of the scene.
fn lantern(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = Local::new(LANTERN, rot(0.0, 0.0, 20.0), 1.0);
    let post = cfg.pick(0.36, 0.5);
    o.push(add(l.cuboid([0.0, 0.0, 0.5], [1.75, 1.75, 0.6], 0.15), 0.05));
    for (x, y) in [(-1.3, -1.3), (1.3, -1.3), (1.3, 1.3), (-1.3, 1.3)] {
        o.push(add(l.cone([x, y, 0.6], [x, y, 5.0], post, post), 0.06));
    }
    o.push(add(l.disc([0.0, 0.0, 0.9], [0.0, 0.0, 2.6], 0.75, 0.7, 0.12), 0.05));
    o.push(add(l.vine(&[[0.0, 0.0, 2.4], [0.0, 0.0, 3.3], [0.12, 0.0, 4.9]], &[0.4, 0.62, cfg.pick(0.3, 0.45)]), 0.05));
    o.push(add(l.cuboid([0.0, 0.0, 4.95], [1.8, 1.8, 0.35], 0.12), 0.05));
    o.push(add(l.disc([0.0, 0.0, 5.0], [0.0, 0.0, 6.6], 1.9, 0.6, 0.12), 0.1));
    o.push(add(Ring(l.p(0.0, 0.0, 7.2), l.dir(0.0, 1.0, 0.0), 0.85, cfg.pick(0.32, 0.46)), 0.08));
    o.push(add(l.ell([0.0, 0.0, 5.75], [1.45, 1.4, 0.75]), 0.1)); // snow on its roof
}

fn stones(o: &mut Vec<Op>, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 7);
    for (x, y, r) in [(-19.4, 5.0, 2.0), (-17.6, 8.6, 1.4), (20.4, 5.4, 1.5)] {
        o.push(add(boulder(on(x, y, 0.5), v(r, 0.85 * r, 0.75 * r), &mut g, 16), 0.1));
        // cap of snow
        o.push(add(Ellipsoid(on(x, y, 0.5 + 0.62 * r), v(0.85 * r, 0.72 * r, 0.42 * r), M3::ID), cfg.pick(0.12, 0.2)));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    // what is cut out of the faces must not cut what comes near them later
    let mut o = vec![floor(WIDE, snow(cfg))];
    stones(&mut o, cfg);
    lantern(&mut o, cfg);
    let j = man(&mut o, cfg);
    sheet(&mut o, cfg, &j);
    puppet(&mut o, cfg);
    plumage(&mut o, cfg);
    legs(&mut o, cfg);
    goat(&mut o, cfg);
    heart(&mut o, cfg);
    o
}

/// Top of the bird's horns over the base top, from their line.
fn horn_top() -> f64 {
    let l = head_frame();
    let mut top: f64 = 0.0;
    for s in [-1.0, 1.0] {
        let line = sculpt::spline(&HORN.map(|q| l.p(q[0] * s, q[1], q[2])), 6);
        let r = sculpt::ramp(&HORN_R, line.len());
        top = line.iter().zip(r).map(|(p, r)| p[2] - H + r * l.s).fold(top, f64::max);
    }
    top
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", horn_top())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdf::Prim;

    /// Height in the Python file.
    const TOP: f64 = 34.5;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    fn boxed(o: Vec<Op>) -> Vec<(Op, V3, V3)> {
        o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect()
    }

    /// Distance to the parts, added and cut in order without the blends. Far from the box of a part, the distance to the box will do.
    fn distance(o: &[(Op, V3, V3)], p: V3) -> f64 {
        o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
            let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
            let near = if far > 1.5 { far } else { a.prim.at(p) };
            if a.cut { d.max(-near) } else { d.min(near) }
        })
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(WIDE, parts);
    }

    #[test]
    fn hands_and_feet_are_within_reach() {
        let (p, j) = (villager(), villager().solve());
        for (name, a, b) in [
            ("right hand", j.hand[-1.0], p.hand[-1.0]),
            ("left hand", j.hand[1.0], p.hand[1.0]),
            ("right foot", j.ankle[-1.0], p.ankle[-1.0]),
            ("left foot", j.ankle[1.0], p.ankle[1.0]),
        ] {
            assert!((a - b).len() < 0.05, "{name} is {:.2} mm short", (a - b).len());
        }
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.94, 0.34).unit();
        let front = v(0.0, -1.0, 0.0);
        let (l, w, h) = (head_frame(), wooden(), heart_frame());
        let j = villager().solve();
        let k = Local::new(j.head, j.rh, j.hs);
        let points = [
            ("goat's left eye", l.p(1.75, -2.3, 0.45)),
            ("goat's muzzle", l.p(0.5, -7.3, 0.0)),
            ("heart", h.p(0.0, -1.3, 0.3)),
            ("wooden eye", w.p(-0.85, -2.3, 1.1)),
            ("wooden jaw", w.p(0.0, -5.2, -2.9)),
            ("man's right eye", k.p(-0.72, -2.5, 0.05)),
            ("man's left eye", k.p(0.72, -2.5, 0.05)),
            ("teeth", k.p(0.0, -2.5, -1.3)),
            ("open hand", PALM + front * 1.2),
            ("right foot", foot(0) + AHEAD * 3.0 + UP * 1.1),
            ("left foot", foot(1) + AHEAD * 3.0 + UP * 1.1),
            ("third foot", foot(2) + AHEAD * 3.0 + UP * 1.1),
            ("lantern", LANTERN + front * 2.6 + UP * 3.0),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 40.0, 240).map(|t| (t, distance(&o, *q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    #[test]
    fn bird_and_villager_are_apart() {
        for cfg in both() {
            let (mut a, mut b) = (vec![], vec![]);
            let j = man(&mut a, &cfg);
            sheet(&mut a, &cfg, &j);
            puppet(&mut a, &cfg);
            plumage(&mut b, &cfg);
            legs(&mut b, &cfg);
            goat(&mut b, &cfg);
            heart(&mut b, &cfg);
            let (a, b) = (boxed(a), boxed(b));
            let mut least = (f64::INFINITY, V3::default());
            for x in linspace(-12.0, 6.0, 31) {
                for y in linspace(-17.0, 6.0, 39) {
                    for z in linspace(H + 1.8, H + 29.0, 46) {
                        let p = v(x, y, z);
                        let d = distance(&a, p).max(0.0) + distance(&b, p).max(0.0);
                        if d < least.0 {
                            least = (d, p);
                        }
                    }
                }
            }
            assert!(least.0 > 0.8, "fdm {}: {:.2} mm at {:?}", cfg.fdm, least.0, least.1 - UP * H);
        }
    }

    #[test]
    fn height_and_outline() {
        assert!((horn_top() - TOP).abs() < 0.1, "the horns end at {:.2}", horn_top());
        let mut wrong = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for x in linspace(-24.0, 24.0, 65) {
                for y in linspace(-24.0, 24.0, 65) {
                    if distance(&o, on(x, y, TOP + 0.3)) < 0.0 {
                        wrong.push(format!("fdm {}: higher than the horns at {x:.1}, {y:.1}", cfg.fdm));
                    }
                }
            }
            for a in linspace(0.0, 360.0, 241) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 34.0, 80) {
                    if distance(&o, on(24.6 * k, 24.6 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
