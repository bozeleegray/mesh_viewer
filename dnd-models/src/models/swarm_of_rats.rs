//! Swarm of Rats, Medium, 25 mm base: the rats have come up the cellar drain for the cheese. They pour out of the grate and
//! up a keg to the wheel on top of it, where the cellar cat makes its last stand, back arched, one paw raised.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::fur::{Coat, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::place::{Local, Union};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 2085;
/// Axis of the keg, its height, and the wheel of cheese on it: radius and thickness.
const KEG: V3 = v(0.0, 2.2, 0.0);
const TALL: f64 = 6.4;
const WHEEL: f64 = 5.0;
const THICK: f64 = 2.7;
/// Middle of the drain, and how far its frame is turned.
const DRAIN: V3 = v(5.35, -5.65, 0.0);
const DRAIN_TURN: f64 = 42.0;

/// Axes of an animal: its left, its back end, up.
fn facing(fwd: V3, up: V3) -> M3 {
    let up = up.unit();
    let back = -fwd.perp(up);
    let back = back.unit();
    M3([back.cross(up), back, up])
}

/// A furred body: parts blended into one and covered with locks that lie along `flow`; `bare` is 1 where no fur grows.
fn furred(parts: Vec<Box<dyn Prim>>, k: f64, flow: V3, lock: [f64; 3], seed: u64, bare: impl Fn(V3) -> f64 + Send + Sync) -> impl Prim {
    let coat = LockFur::plain(&[], flow, lock[0], lock[1], lock[2], seed);
    Displace(Union(parts, k), move |p| (1.0 - bare(p)) * coat.value(p), 0.3)
}

// ------------------------------------------------------------------ rats

/// One rat. In its own axes it faces -y and stands on z = 0; its body is about 6 long.
struct Rat {
    at: V3,
    fwd: V3,
    up: V3,
    s: f64,
    /// How far the forepart is raised over the hips, in degrees.
    rise: f64,
    /// Turn of the head to its left, and up.
    look: [f64; 2],
    /// Forepaws, right and left.
    paws: [V3; 2],
    /// The tail after its root.
    tail: Vec<V3>,
    snarl: bool,
    /// Only what shows over the water of the drain.
    front_only: bool,
}

impl Rat {
    /// On all fours.
    fn new(at: V3, fwd: V3, up: V3, s: f64, tail: &[V3]) -> Rat {
        let paws = [v(-0.85, -2.0, 0.2), v(0.85, -1.6, 0.2)];
        Rat { at, fwd, up, s, rise: 0.0, look: [0.0; 2], paws, tail: tail.to_vec(), snarl: false, front_only: false }
    }

    fn ops(&self, cfg: &Cfg, seed: u64) -> Vec<Op> {
        let l = Local::new(self.at, facing(self.fwd, self.up), self.s);
        // the forepart turns about the hips
        let hips = v(0.0, 1.6, 1.0);
        let lift = rot(-self.rise, 0.0, 0.0);
        let b = |x: f64, y: f64, z: f64| l.at(hips + lift * (v(x, y, z) - hips));
        let s = self.s;
        let mut ops = Vec::new();

        let hd = Local::new(b(0.0, -2.15, 1.75), l.r * lift * rot(-self.look[1], 0.0, 0.0) * rot(0.0, 0.0, self.look[0]), s);
        let mut body: Vec<Box<dyn Prim>> = vec![
            Box::new(limb(&[b(0.0, 2.5, 1.0), b(0.0, 1.5, 1.45), b(0.0, 0.1, 1.65), b(0.0, -1.2, 1.4), b(0.0, -2.0, 1.65)], &[0.75 * s, 1.3 * s, 1.35 * s, 1.0 * s, 0.75 * s], 5)),
            Box::new(hd.ell([0.0, -0.1, 0.05], [0.86, 1.05, 0.78])),
        ];
        for sx in [-1.0, 1.0] {
            body.push(Box::new(hd.ell([sx * 0.42, -0.55, -0.2], [0.5, 0.7, 0.5])));
            if !self.front_only {
                body.push(Box::new(l.ell_r([sx * 0.95, 1.5, 1.0], [0.62, 1.15, 0.98], rot(20.0, 0.0, 0.0))));
            }
        }
        let lock = [cfg.pick(0.42, 0.6), cfg.pick(1.0, 1.3), cfg.pick(0.17, 0.16)];
        let bare = move |p: V3| {
            let q = hd.local(p);
            if q.len() < 2.4 { smoothstep(-0.2, -0.9, q[1]) } else { 0.0 }
        };
        ops.push(add(furred(body, 0.35 * s, l.r * lift * v(0.0, 1.0, -0.25), lock, seed, bare), 0.0));

        // wedge of the muzzle, whisker pads, nose
        ops.push(add(hd.cone([0.0, -0.7, -0.08], [0.0, -1.95, -0.22], 0.62, 0.36), 0.2));
        for sx in [-1.0, 1.0] {
            ops.push(add(hd.ell([sx * 0.24, -1.72, -0.34], [0.32, 0.42, 0.28]), 0.1));
        }
        ops.push(add(hd.sphere([0.0, -2.25, -0.12], 0.24), 0.05));
        let tooth = cfg.pick(0.32, 0.53);
        if self.snarl {
            // the jaw dropped, the long incisors of both jaws bared
            let j = Local::new(hd.p(0.0, -0.5, -0.5), hd.r * rot(30.0, 0.0, 0.0), s);
            ops.push(add(j.ell([0.0, -0.55, 0.0], [0.42, 0.95, 0.3]), 0.08));
            ops.push(add(Cone(j.p(0.0, -1.2, 0.05), j.p(0.0, -1.4, 0.5), tooth, tooth), 0.02));
            ops.push(add(Cone(hd.p(0.0, -1.95, -0.4), hd.p(0.0, -1.95, -0.85), tooth, tooth), 0.02));
        } else {
            ops.push(add(hd.ell([0.0, -1.2, -0.5], [0.34, 0.75, 0.24]), 0.1));
            ops.push(add(Cone(hd.p(0.0, -1.95, -0.45), hd.p(0.0, -1.92, -0.72), tooth, tooth), 0.02));
        }
        for sx in [-1.0, 1.0] {
            // beady eye in a shallow socket
            ops.push(sub(hd.sphere([sx * 0.74, -0.86, 0.26], 0.3), 0.08));
            ops.push(add(hd.sphere([sx * 0.58, -0.86, 0.22], 0.27), 0.01));
            // cupped ear, open to the front and side
            let m = rot(0.0, 0.0, sx * 38.0) * rot(-14.0, sx * 24.0, 0.0);
            let ear = [sx * 0.82, 0.18, 0.95];
            let t = cfg.pick(0.35, 0.58) / s.min(1.0);
            ops.push(add(hd.ell_r(ear, [0.66, t, 0.76], m), 0.08));
            let c = hd.at(V3(ear) + m * v(0.0, -t - 0.13, 0.0));
            ops.push(sub(Ellipsoid(c, v(0.44, 0.26, 0.52) * s, hd.r * m), 0.04));
        }

        // forelegs
        let r = cfg.r_haft(0.36 * s);
        for (sx, paw) in [-1.0, 1.0].into_iter().zip(self.paws) {
            let (shoulder, paw) = (b(sx * 0.7, -1.1, 1.1), l.at(paw));
            let elbow = shoulder.lerp(paw, 0.45) + l.r * v(sx * 0.3, 0.35, 0.0) * s;
            ops.push(add(limb(&[shoulder, elbow, paw], &[0.55 * s, r + 0.06, r], 5), 0.15));
            self.toes(cfg, &mut ops, paw, (paw - elbow).lerp(l.r * v(0.0, -1.0, 0.0), 0.7).unit(), l.r.0[0]);
        }
        if self.front_only {
            return ops;
        }
        // long hind feet
        for sx in [-1.0, 1.0] {
            let (heel, ball) = (l.p(sx * 1.1, 2.2, 0.35), l.p(sx * 1.3, 0.55, 0.22));
            ops.push(add(Cone(heel, ball, r, r - 0.03), 0.12));
            self.toes(cfg, &mut ops, ball, (ball - heel).unit(), l.r.0[0]);
        }
        // the naked tail, ringed with scales
        let mut line = vec![l.p(0.0, 2.3, 1.0), l.p(0.0, 3.1, 0.75)];
        line.extend(self.tail.iter().map(|&q| l.at(q)));
        let pts = even_steps(&spline(&line, 12), cfg.pick(0.2, 0.35));
        let n = pts.len() as f64 - 1.0;
        let end = cfg.pick(0.34, 0.5);
        let rs: Vec<f64> = (0..pts.len())
            .map(|i| {
                let u = i as f64 / n;
                end + (0.62 * s - end).max(0.0) * (1.0 - u).powf(1.4) + if i % 2 == 0 { cfg.pick(0.07, 0.0) } else { 0.0 }
            })
            .collect();
        ops.push(add(Tube::new(&pts, &rs, false), 0.08));
        ops
    }

    /// Three toes spread from the end of a foot.
    fn toes(&self, cfg: &Cfg, ops: &mut Vec<Op>, from: V3, dir: V3, side: V3) {
        let r = cfg.pick(0.31, 0.53);
        for a in [-1.0, 0.0, 1.0] {
            let d = (dir + side * (0.55 * a)).unit();
            ops.push(add(Cone(from + side * (0.16 * a), from + d * (0.72 * self.s), r, r - 0.02), 0.04));
        }
    }
}

/// Points `step` apart along a line.
fn even_steps(line: &[V3], step: f64) -> Vec<V3> {
    let mut s = vec![0.0];
    for w in line.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let end = s[s.len() - 1];
    let axis: [Vec<f64>; 3] = std::array::from_fn(|k| line.iter().map(|p| p[k]).collect());
    linspace(0.0, end, (end / step).ceil() as usize + 1).map(|x| V3(std::array::from_fn(|k| interp(x, &s, &axis[k])))).collect()
}

// ------------------------------------------------------------------ the cat

/// The cellar cat, side on: back arched, ears flat, hissing, one paw drawn back to strike, tail like a bottle brush.
fn cat(cfg: &Cfg, at: V3, fwd: V3, s: f64) -> Vec<Op> {
    let l = Local::new(at, facing(fwd, UP), s);
    let hd = Local::new(l.p(0.15, -3.45, 3.65), l.r * rot(0.0, 0.0, 46.0) * rot(6.0, 0.0, 0.0), 1.18 * s);
    let mut ops = Vec::new();
    let arch = [l.p(0.0, -2.9, 3.5), l.p(0.0, -1.95, 3.35), l.p(0.0, -0.95, 4.3), l.p(0.0, 0.25, 4.75), l.p(0.0, 1.4, 4.1), l.p(0.0, 2.1, 3.0)];
    let mut body: Vec<Box<dyn Prim>> = vec![
        Box::new(limb(&arch, &[0.85 * s, 1.05 * s, 1.08 * s, 1.0 * s, 1.1 * s, 0.95 * s], 6)),
        Box::new(hd.ell([0.0, 0.0, 0.0], [1.2, 1.12, 1.05])),
    ];
    for sx in [-1.0, 1.0] {
        body.push(Box::new(hd.ell([sx * 0.72, -0.35, -0.32], [0.62, 0.62, 0.55])));
        body.push(Box::new(l.ell([sx * 0.62, 1.75, 2.75], [0.62, 0.95, 1.2])));
        // the fur of the cheeks stands out
        for (y, z) in [(0.1, -0.15), (0.05, -0.65)] {
            body.push(Box::new(hd.cone([sx * 0.8, y, z], [sx * 1.6, y + 0.4, z - 0.25], 0.42, 0.3)));
        }
    }
    let lock = [cfg.pick(0.5, 0.7), cfg.pick(1.1, 1.4), cfg.pick(0.18, 0.16)];
    let bare = move |p: V3| {
        let q = hd.local(p);
        if q.len() < 2.2 { smoothstep(0.1, -0.5, q[1]) } else { 0.0 }
    };
    ops.push(add(furred(body, 0.4 * s, l.r * v(0.0, 0.5, -0.85), lock, SEED + 50, bare), 0.0));
    // hackles
    let ridge = spline(&arch, 4);
    for (i, w) in ridge.windows(2).enumerate().skip(3).step_by(2) {
        let along = (w[1] - w[0]).unit();
        let up = l.r.0[0].cross(along).unit();
        let up = if up[2] < 0.0 && i < 16 { -up } else { up };
        ops.push(add(Cone(w[0] + up * 0.7 * s, w[0] + (up * 1.3 + along * 0.8) * s, 0.62 * s, cfg.pick(0.3, 0.5)), 0.2));
    }

    // face: muzzle, open mouth with fangs and tongue, slit eyes under a scowl
    for sx in [-1.0, 1.0] {
        ops.push(add(hd.ell([sx * 0.3, -1.12, -0.12], [0.44, 0.42, 0.34]), 0.1));
    }
    ops.push(add(hd.ell([0.0, -1.02, 0.2], [0.3, 0.5, 0.3]), 0.12));
    ops.push(add(hd.ell([0.0, -1.5, 0.12], [0.24, 0.16, 0.17]), 0.03));
    ops.push(sub(hd.ell([0.0, -1.2, -0.62], [0.5, 0.75, 0.42]), 0.06));
    ops.push(add(hd.ell_r([0.0, -0.95, -1.08], [0.5, 0.62, cfg.pick(0.32, 0.46)], rot(24.0, 0.0, 0.0)), 0.08));
    ops.push(add(hd.ell_r([0.0, -0.9, -0.8], [0.27, 0.55, 0.2], rot(18.0, 0.0, 0.0)), 0.03));
    for sx in [-1.0, 1.0] {
        let fang = cfg.pick(0.25, 0.48);
        ops.push(add(hd.cone([sx * 0.33, -1.22, -0.3], [sx * 0.3, -1.22, -0.6], fang, fang * 0.8), 0.02));
        let eye = V3([sx * 0.52, -0.88, 0.36]);
        ops.push(sub(hd.sphere([eye[0] * 1.05, -1.06, eye[2]], 0.36), 0.05));
        ops.push(add(hd.sphere(eye.0, 0.36), 0.01));
        ops.push(sub(hd.cone([eye[0] + sx * 0.06, -1.25, 0.16], [eye[0] + sx * 0.06, -1.25, 0.5], 0.08, 0.08), 0.01));
        ops.push(add(hd.cone([sx * 0.22, -1.0, 0.5], [sx * 0.8, -0.72, 0.82], 0.2, 0.24), 0.15));
        // ears laid flat to the sides
        let m = rot(0.0, sx * 58.0, 0.0) * rot(12.0, 0.0, 0.0);
        let ear = V3([sx * 0.7, 0.2, 0.65]);
        let tip = ear + m * v(0.0, 0.25, 1.2);
        let t = cfg.pick(0.66, 1.1);
        ops.push(add(FlatCone::new(hd.at(ear), hd.at(tip), 0.72 * s, 0.32 * s, t, hd.r * m * v(1.0, 0.0, 0.0)), 0.1));
        if !cfg.fdm {
            ops.push(sub(hd.cone((ear + m * v(0.0, -0.42, 0.45)).0, (ear + m * v(0.0, -0.3, 0.85)).0, 0.27, 0.14), 0.06));
        }
    }

    // legs: stiff, on tiptoe; the right forepaw up with its claws out
    let r = cfg.pick(0.46, 0.55);
    let paw = |ops: &mut Vec<Op>, c: V3, m: M3| {
        ops.push(add(Ellipsoid(c, v(0.55, 0.72, 0.42) * s, m), 0.12));
        for a in [-0.33, 0.0, 0.33] {
            ops.push(add(Ellipsoid(c + m * v(a, -0.55, -0.03) * s, v(0.24, 0.32, 0.3) * s, m), 0.03));
        }
    };
    for (hip, knee, foot) in [
        ([0.6, -1.9, 2.8], [0.6, -1.75, 1.5], [0.55, -1.75, 0.35]),
        ([-0.65, 1.7, 2.3], [-0.7, 2.25, 1.3], [-0.65, 1.55, 0.35]),
        ([0.65, 1.9, 2.3], [0.7, 2.5, 1.3], [0.65, 2.0, 0.35]),
    ] {
        ops.push(add(limb(&[hip, knee, foot].map(|q| l.at(V3(q))), &[0.75 * s, r + 0.08, r], 5), 0.2));
        paw(&mut ops, l.at(V3(foot) + v(0.0, -0.2, 0.0)), l.r);
    }
    let up = [[-0.65, -2.0, 2.9], [-1.0, -2.75, 2.05], [-1.15, -4.2, 2.45]].map(|q| l.at(V3(q)));
    ops.push(add(limb(&up, &[0.75 * s, r + 0.06, r], 5), 0.2));
    let m = l.r * rot(-55.0, 0.0, 0.0);
    paw(&mut ops, up[2], m);
    for a in [-0.36, 0.0, 0.36] {
        let c = up[2] + m * v(a, -0.72, 0.0) * s;
        ops.push(add(Cone(c, c + m * v(a * 0.5, -0.42, -0.4) * s, cfg.pick(0.3, 0.52), cfg.pick(0.24, 0.5)), 0.03));
    }

    // tail: every hair on end, in rings of tufts
    let line = even_steps(&spline(&[[0.0, 2.2, 3.4], [0.0, 3.3, 3.9], [0.0, 3.9, 5.2], [0.1, 3.6, 6.8], [0.2, 2.7, 7.9]].map(|q| l.at(V3(q))), 8), 0.7 * s);
    let n = line.len();
    let fat = |i: usize| interp(i as f64 / (n - 1) as f64, &[0.0, 0.25, 0.7, 1.0], &[0.5, 0.85, 1.0, 0.45]) * s;
    let fur = LockFur::plain(&[], line[n - 1] - line[2], 0.45, 1.0, cfg.pick(0.2, 0.16), SEED + 60);
    let brush = Tube::new(&line, &(0..n).map(fat).collect::<Vec<_>>(), true);
    ops.push(add(Displace(brush, move |p| fur.value(p), 0.3), 0.2));
    let tufts = cfg.choose(6, 4);
    for i in 1..n {
        let along = (line[i] - line[i - 1]).unit();
        let m = facing(along, l.r.0[0]);
        for k in 0..tufts {
            let a = (k as f64 + 0.5 * (i % 2) as f64) / tufts as f64 * TAU;
            let out = m * v(a.sin(), 0.0, a.cos());
            let point = line[i] + out * (fat(i) + 0.32 * s) + along * 0.85 * s;
            ops.push(add(Cone(line[i] + out * fat(i) * 0.55, point, cfg.pick(0.5, 0.8) * s, cfg.pick(0.29, 0.52)), cfg.pick(0.14, 0.3)));
        }
    }
    let tip = (line[n - 1] - line[n - 2]).unit();
    ops.push(add(Cone(line[n - 1], line[n - 1] + tip * 0.8 * s, 0.45 * s, cfg.pick(0.3, 0.5)), 0.1));
    ops
}

// ------------------------------------------------------------------ keg, cheese, drain

/// Radius of the keg at a height over the floor.
fn belly(z: f64) -> f64 {
    let u = (z / TALL * 2.0 - 1.0).clamp(-1.0, 1.0);
    4.5 - 0.7 * u * u
}

/// Staves and four hoops.
fn keg(g: f64) -> Op {
    let grain = Noise3::new(0.7, SEED + 1);
    let f = move |p: V3| {
        let q = p - KEG - UP * g;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let stave = a / TAU * 16.0;
        let joint = 0.22 * (1.0 - (stave - stave.round()).abs() * belly(q[2]) * TAU / 16.0 / 0.2).clamp(0.0, 1.0);
        let wood = 0.045 * (5.0 * (stave * 2.6 + 0.4 * grain.at(v(q[0], q[1], q[2] * 0.25)))).sin();
        let hoop = [0.6, 2.1, 4.3, 5.8].iter().any(|z| (q[2] - z).abs() < 0.36);
        smax(r - belly(q[2]) + if hoop { -0.24 } else { joint + wood }, q[2] - TALL, 0.15) * 0.8
    };
    add(Func(f, KEG + v(-5.0, -5.0, g - 0.6), KEG + v(5.0, 5.0, g + TALL + 0.2)), 0.05)
}

/// The wheel: a wedge cut out of the front, holes, a rind with the marks of the cloth, edges gnawed by many teeth.
fn cheese(cfg: &Cfg, z: f64) -> Vec<Op> {
    let c = KEG + UP * z;
    let f = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let cloth = 0.05 * (a * 36.0).sin() * (q[2] * 7.0).sin();
        let wheel = smax(r - WHEEL + cloth, (q[2] - THICK / 2.0).abs() - THICK / 2.0, 0.6);
        // the wedge opens to the front and a little to the right
        let (x, y) = (q[0] + 0.1 * q[1], -q[1] - 0.4);
        let wedge = (x.abs() - 0.62 * y) * 0.85;
        smax(wheel, -wedge, 0.12)
    };
    let mut ops = vec![add(Func(f, c + v(-5.4, -5.4, -0.3), c + v(5.4, 5.4, THICK + 0.3)), 0.0)];
    for (x, y, h, r) in [(-1.55, -3.5, 1.0, 0.5), (-1.05, -2.4, 1.8, 0.4), (1.35, -2.2, 0.9, 0.45), (2.35, -3.6, 1.6, 0.55), (3.4, -2.2, 2.75, 0.6), (-3.2, -1.2, 2.8, 0.7)] {
        ops.push(sub(Sphere(c + v(x, y, h), r), 0.06));
    }
    let mut rng = Rng::new(SEED + 2);
    for a in [-155.0, -30.0, 20.0, 95.0, 165.0_f64] {
        // bites: a row of small scoops on the edge
        for k in 0..4 {
            let t = (a + 8.0 * k as f64).to_radians();
            let q = c + v(t.cos(), t.sin(), 0.0) * (WHEEL + 0.1) + UP * (THICK - rng.uniform(0.0, 0.5));
            ops.push(sub(Sphere(q, cfg.pick(0.5, 0.6)), 0.03));
        }
    }
    ops
}

/// The iron frame round the drain, its bars broken out where the rats came through.
fn grate(cfg: &Cfg, g: f64) -> Vec<Op> {
    let m = rot(0.0, 0.0, DRAIN_TURN);
    let at = |x: f64, y: f64, z: f64| DRAIN + UP * g + m * v(x, y, z);
    let e = cfg.pick(0.45, 0.55);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(Cuboid(at(sx * 2.5, 0.0, 0.2), v(e, 2.9, 0.5), 0.12, m), 0.0));
        ops.push(add(Cuboid(at(0.0, sx * 2.45, 0.2), v(2.9, e, 0.5), 0.12, m), 0.0));
        for sy in [-1.0, 1.0] {
            ops.push(add(Sphere(at(sx * 2.5, sy * 2.45, 0.65), 0.38), 0.03));
        }
    }
    let r = cfg.pick(0.34, 0.52);
    ops.push(add(Cone(at(-1.55, -2.4, 0.25), at(-1.55, 2.4, 0.25), r, r), 0.05));
    // stumps, and a bar bent up out of the way
    for (x, y, y2) in [(-0.5, 2.4, 1.6), (0.55, 2.4, 1.3), (-0.5, -2.4, -1.9), (0.55, -2.4, -1.8)] {
        ops.push(add(Cone(at(x, y, 0.25), at(x, y2, 0.3), r, r), 0.05));
    }
    ops.push(add(limb(&[at(1.6, 2.4, 0.25), at(1.65, 1.0, 0.45), at(1.9, 0.0, 1.5), at(2.3, -0.4, 2.9)], &[r; 4], 5), 0.05));
    ops
}

// ------------------------------------------------------------------ the scene

/// Climbing the keg: `a` degrees round it from the front to its left, `heading` degrees from straight up.
fn climber(a: f64, z: f64, heading: f64, s: f64, g: f64, tail: &[V3]) -> Rat {
    let a = a.to_radians() - PI / 2.0;
    let (out, side) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
    let (sin, cos) = heading.to_radians().sin_cos();
    Rat::new(KEG + out * (belly(z) - 0.05) + UP * (g + z), side * sin + UP * cos, out, s, tail)
}

fn swarm(g: f64) -> Vec<Rat> {
    let top = g + TALL + THICK;
    let flat = |x: f64, y: f64| v(x, y, g);
    vec![
        // over the edge of the wheel, face to face with the cat
        Rat {
            look: [-10.0, 0.0],
            snarl: true,
            paws: [v(-0.9, -2.5, 1.1), v(0.9, -2.3, 1.1)],
            ..Rat::new(v(-5.2, 3.0, top - 1.5), v(0.45, 0.0, 1.0), v(-1.0, -0.1, 0.45), 1.05, &[v(0.3, 4.6, 0.2), v(0.9, 6.0, -0.4), v(0.3, 7.2, -0.7)])
        },
        // at table, in the gap of the wheel
        Rat {
            rise: 58.0,
            look: [12.0, -64.0],
            paws: [v(-0.5, -1.85, 3.3), v(0.5, -1.85, 3.3)],
            ..Rat::new(v(0.1, -1.0, g + TALL - 0.05), v(0.1, -1.0, 0.0), UP, 0.95, &[v(1.0, 3.3, 0.5), v(1.7, 2.2, 0.5), v(1.9, 0.6, 0.4)])
        },
        // up the staves
        Rat { look: [-18.0, 12.0], ..climber(-42.0, 2.9, 12.0, 1.0, g, &[v(0.2, 2.75, 1.9), v(-0.6, 2.6, 3.3), v(-2.0, 2.45, 4.0)]) },
        Rat { look: [15.0, 10.0], snarl: true, ..climber(62.0, 3.3, -14.0, 1.0, g, &[v(0.2, 2.9, 1.9), v(1.0, 2.8, 3.2), v(2.4, 2.8, 3.7)]) },
        climber(178.0, 3.0, 20.0, 0.95, g, &[v(0.3, 2.7, 1.9), v(1.3, 2.7, 3.0), v(2.9, 2.7, 3.2)]),
        // in front, daring the next cat to come
        Rat {
            rise: 12.0,
            look: [16.0, 0.0],
            snarl: true,
            ..Rat::new(flat(-2.6, -7.0), v(-0.15, -1.0, 0.0), UP, 1.15, &[v(0.6, 4.1, 0.4), v(2.0, 4.2, 0.4), v(3.0, 3.0, 0.4)])
        },
        // the ladder: one at the foot of the keg, one on its back
        Rat { look: [20.0, 0.0], ..Rat::new(flat(-7.7, -0.6), v(-0.35, -1.0, 0.0), UP, 1.1, &[v(-0.4, 4.0, 0.4), v(0.3, 5.3, 0.4), v(1.6, 5.8, 0.4)]) },
        Rat {
            look: [-10.0, 18.0],
            paws: [v(-0.7, -2.7, 0.5), v(0.8, -2.5, 0.9)],
            ..Rat::new(v(-7.1, 1.7, g + 2.2), v(0.62, 0.5, 0.75), v(-0.6, -0.3, 0.75), 0.95, &[v(-0.4, 4.0, 0.2), v(-1.4, 4.7, -0.6), v(-2.4, 4.4, -1.2)])
        },
        // out of the drain
        Rat {
            rise: 30.0,
            look: [-12.0, -14.0],
            snarl: true,
            front_only: true,
            paws: [v(-1.0, -2.0, 2.0), v(1.0, -2.0, 2.0)],
            ..Rat::new(DRAIN + v(0.35, 0.3, g - 1.4), v(0.25, -1.0, 0.0), UP, 1.1, &[])
        },
        // round the back with its share
        Rat { look: [10.0, 4.0], ..Rat::new(flat(6.9, 4.6), v(0.35, -1.0, 0.0), UP, 1.0, &[v(-0.5, 4.0, 0.4), v(-1.8, 4.8, 0.4), v(-3.3, 4.7, 0.4)]) },
    ]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r0, h, r_top) = base_dims(DIAM);
    let g = h + 0.2;
    let top = g + TALL + THICK;

    let mut ops = vec![keg(g)];
    ops.extend(cheese(cfg, g + TALL - 0.1));
    ops.extend(grate(cfg, g));
    for (i, rat) in swarm(g).iter().enumerate() {
        ops.extend(rat.ops(cfg, SEED + 10 * i as u64));
    }
    ops.extend(cat(cfg, v(1.35, 3.7, top - 0.15), v(-1.0, -0.12, 0.0), 0.95));

    // the crumb in the diner's paws, crumbs about, water in the drain
    ops.push(add(Cuboid(v(0.2, -3.15, g + TALL + 3.2), v(0.65, 0.45, 0.6), 0.1, rot(10.0, 25.0, 15.0)), 0.05));
    for (x, y, e, a) in [(-6.6, -7.2, 0.75, 20.0), (1.3, -9.8, 0.6, 50.0), (0.9, -5.0, 0.7, -15.0), (-10.0, 3.6, 0.6, 10.0), (3.0, 9.6, 0.8, 30.0)] {
        ops.push(add(Cuboid(v(x, y, g + 0.3), v(e, e * 0.75, 0.6), 0.12, rot(14.0, -10.0, a)), 0.08));
    }
    let mut f = Field::new(v(-r0, -r0, h - 0.7), v(r0, r0, top + 10.0), cfg.vox(cfg.pick(0.115, 0.125)));
    f.apply_ops(&ops);
    f.map(|p, d| {
        let edge = if p[2] < h + 1.0 { r_top - 0.2 } else { r0 - 0.05 };
        d.max(h - 0.5 - p[2]).max(p[0].hypot(p[1]) - edge)
    });
    f.fill_voids();

    // the shaft under the grate and the water in it, with a ring round the rat
    let m = rot(0.0, 0.0, DRAIN_TURN);
    let shaft = Field::from_ops(&[add(Cuboid(DRAIN + UP * g, v(2.15, 2.1, 1.5), 0.1, m), 0.0)], cfg.vox(0.12), 0.4);
    let mut water = vec![add(Cuboid(DRAIN + UP * (h - 1.6), v(2.4, 2.4, 0.5), 0.1, m), 0.0)];
    water.push(add(Ring(DRAIN + v(0.3, 0.0, h - 1.2), UP, 1.7, 0.3), 0.1));
    let floor = textured_base(DIAM, Style::Cobblestone, SEED, cfg)?.difference(&shaft.to_solid()?);
    // the rat in the shaft goes down to the water
    let mut diver = Field::from_ops(&[add(Cone(DRAIN + v(0.3, 1.0, h - 1.5), DRAIN + v(0.35, 0.6, h + 0.6), 1.25, 1.3), 0.0)], cfg.vox(0.12), 0.4);
    diver.floor(h - 1.7);
    let all = Manifold::batch_union(&[f.to_solid()?, floor, Field::from_ops(&water, cfg.vox(0.12), 0.4).to_solid()?, diver.to_solid()?]);
    let mut parts = all.decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 0.5 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
    }
    Ok(parts.swap_remove(0).into())
}
