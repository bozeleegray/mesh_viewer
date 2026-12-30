//! Adult and ancient dragons of any color (#1033; no Python original), on the parts of `true_dragon` and the heads of
//! `dragon_heads`. An adult stands on all fours, its neck in an S, one forefoot raised on something, its tail round its feet. An
//! ancient one sits on a broken tower with its tail wound round it. Both are modeled in units of the young dragon's head and
//! then enlarged, so that they fill the 50 mm base to its rim and grow upward.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::arclen;
use crate::kits::dragon::{eyes, scale_pass};
use crate::kits::dragon_heads::{head, Color};
use crate::kits::limbs::{limb, limb_swell};
use crate::kits::place::{Disc, Local};
use crate::kits::true_dragon::{claw, dorsal_spines, tail_spade, wing_posed, Spine, WingPose};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, sub, Cone, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// How much an adult and an ancient dragon are enlarged.
pub const ADULT: f64 = 1.2;
pub const ANCIENT: f64 = 1.4;
/// The tower of the ancient dragon: its radius and the height of its top.
pub const TOWER: [f64; 2] = [6.6, 12.0];
/// Height of a level thing on which the raised forefoot of an adult lies flat (`Pose::flat`).
pub const REST: f64 = 5.5;

/// Height of the base top, in the units of the dragon: `up(x, y, z)` counts z from there.
pub fn up(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + base_dims(50.0).1)
}

/// Greatest distance from the axis at this scale; what lies farther out is cut off.
pub fn reach(scale: f64) -> f64 {
    24.8 / scale
}

/// A leg of the left side (x > 0): shoulder or hip, elbow or knee, wrist or hock, ball of the foot; z over the base top.
pub struct Leg {
    pub joints: [V3; 4],
    pub radii: [f64; 4],
    /// Where the toes point, and how far they bend down over an edge: 0 on level ground, 1 over the rim of a tower.
    pub toes: V3,
    pub curl: f64,
}

pub struct Pose {
    pub scale: f64,
    /// From the back of the head to the tip of the tail: point and radius.
    pub spine: Vec<(V3, f64)>,
    /// Where the back faces, roughly, at a point of the spine.
    pub back: fn(V3) -> V3,
    /// Trunk: center, radii, pitch.
    pub trunk: [(V3, V3, f64); 3],
    /// Middle of the skull, its pitch and yaw, and how far the jaws are open.
    pub head: (V3, [f64; 2], f64),
    /// Right leg, left leg.
    pub hind: [Leg; 2],
    pub fore: [Leg; 2],
    /// Right wing, left wing.
    pub wings: [WingPose; 2],
    /// Holes in the wings: side, finger in front of the hole, distance along it, radius.
    pub holes: Vec<(f64, usize, f64, f64)>,
}

impl Pose {
    /// Bends the neck sideways, so that the head goes x to its left, and turns the head.
    pub fn look(mut self, x: f64, pitch: f64, yaw: f64, jaws: f64) -> Pose {
        for (q, w) in self.spine.iter_mut().zip([1.0, 0.8, 0.4]) {
            q.0 = q.0 + v(w * x, 0.0, 0.0);
        }
        self.head = (self.head.0 + v(1.15 * x, 0.0, 0.0), [pitch, yaw], jaws);
        self
    }
    /// The raised forefoot lies flat on something `REST` high, instead of bending its toes over an edge.
    pub fn flat(mut self) -> Pose {
        self.fore[0].curl = 0.0;
        self
    }
}

fn walking_back(p: V3) -> V3 {
    // neck: up and back; body and tail: up
    let w = ((p[1] + 4.2) / 4.0).clamp(0.0, 1.0);
    v(0.0, 0.75, 0.66).unit() * (1.0 - w) + UP * w
}

/// On all fours; the right forefoot is raised, its ball at (-5.4, -8.6, 6.3).
pub fn adult_pose() -> Pose {
    let hind = |dy: f64| Leg {
        joints: [v(3.0, 6.4, 11.4), v(5.9, 2.0 + dy, 8.2), v(5.9, 7.4 + dy, 3.9), v(6.3, 4.6 + dy, 1.05)],
        radii: [2.5, 1.5, 1.0, 1.0],
        toes: v(0.15, -1.0, 0.0),
        curl: 0.0,
    };
    let wing = |k: f64| WingPose {
        shoulder: v(2.3, -1.2, 16.2),
        elbow: v(6.4, 2.8, 20.6),
        wrist: v(8.6 + 0.5 * k, 1.4, 28.4 - 1.2 * k),
        tips: [v(10.4 + 2.0 * k, -1.6 - k, 41.0 - 2.4 * k), v(15.4 + 0.6 * k, 2.4 - k, 37.0 - 2.6 * k), v(17.0, 7.4 - k, 29.0 - 2.0 * k), v(13.2, 12.2, 20.4)],
        hint: v(0.0, 1.0, -0.25),
        thumb: None,
        flank: [v(3.0, 2.4, 14.4), v(3.1, 6.0, 12.4)],
    };
    Pose {
        scale: ADULT,
        spine: vec![
            (v(0.0, -7.2, 25.2), 1.75),
            (v(0.0, -5.6, 23.6), 1.95),
            (v(0.0, -4.5, 21.0), 2.2),
            (v(0.0, -4.4, 18.0), 2.8),
            (v(0.0, -2.6, 15.2), 3.6),
            (v(0.0, 2.0, 13.8), 3.8),
            (v(0.0, 7.0, 12.2), 3.3),
            (v(0.2, 11.4, 9.0), 2.5),
            (v(2.2, 14.8, 5.0), 1.95),
            (v(6.4, 16.0, 2.4), 1.6),
            (v(11.4, 13.8, 1.6), 1.4),
            (v(15.4, 9.2, 1.4), 1.2),
            (v(17.2, 3.0, 1.2), 1.0),
            (v(16.8, -3.2, 1.0), 0.8),
            (v(14.6, -8.6, 0.9), 0.55),
        ],
        back: walking_back,
        trunk: [
            (v(0.0, -2.4, 14.4), v(3.9, 3.8, 4.1), 14.0),
            (v(0.0, 2.4, 12.6), v(3.8, 4.8, 3.7), 6.0),
            (v(0.0, 6.8, 11.8), v(3.6, 3.5, 3.2), 14.0),
        ],
        head: (v(0.0, -9.4, 27.4), [16.0, -12.0], 27.0),
        hind: [hind(1.0), hind(-0.8)],
        fore: [
            Leg { joints: [v(3.1, -2.6, 14.0), v(6.1, -2.0, 10.6), v(5.4, -6.4, 8.8), v(5.4, -8.6, 6.3)], radii: [2.0, 1.25, 0.9, 0.95], toes: v(0.0, -1.0, 0.0), curl: 0.75 },
            Leg { joints: [v(3.1, -2.6, 14.0), v(5.8, 0.0, 9.4), v(5.4, -4.2, 4.6), v(5.6, -6.2, 1.05)], radii: [2.0, 1.25, 0.95, 0.95], toes: v(0.15, -1.0, 0.0), curl: 0.0 },
        ],
        wings: [wing(1.0), wing(0.0)],
        holes: vec![],
    }
}

fn perched_back(p: V3) -> V3 {
    // the tail turns its back away from the tower
    let w = ((base_dims(50.0).1 + 14.6 - p[2]) / 3.0).clamp(0.0, 1.0);
    let out = (v(p[0], p[1], 0.0).unit() * 0.75 + UP * 0.66).unit();
    v(0.0, 0.75, 0.66).unit() * (1.0 - w) + out * w
}

/// On the `TOWER`, all four feet at its rim, the head thrust forward, the tail one and a quarter times round it.
pub fn ancient_pose() -> Pose {
    let mut spine = vec![
        (v(0.0, -6.4, 32.6), 1.85),
        (v(0.0, -4.2, 32.0), 2.0),
        (v(0.0, -2.5, 29.8), 2.25),
        (v(0.0, -1.8, 26.6), 2.9),
        (v(0.0, -1.6, 23.0), 3.8),
        (v(0.0, 0.4, 19.2), 4.2),
        (v(0.0, 3.4, 16.2), 3.8),
        (v(0.0, 6.8, 13.8), 2.8),
    ];
    for i in 0..13 {
        let t = i as f64 / 12.0;
        let a = (22.0 + 432.0 * t).to_radians();
        let r = 2.3 - 1.75 * t;
        // it leaves the wall near the ground
        let out = TOWER[0] + 0.75 * r + 5.2 * ((t - 0.66) / 0.34).max(0.0).powf(1.2);
        let z = (11.6 * (1.0 - t / 0.72)).max(0.0) + r.max(0.6) * 0.85;
        spine.push((v(out * a.sin(), out * a.cos(), z), r));
    }
    let hind = |dz: f64| Leg {
        joints: [v(3.1, 3.4, 16.4), v(7.0, 0.6, 18.0 + dz), v(6.6, 4.4, 14.9), v(5.2, 1.2, 13.0)],
        radii: [2.7, 1.6, 1.05, 1.0],
        toes: v(0.62, -0.78, 0.0),
        curl: 1.0,
    };
    let fore = |y: f64| Leg {
        joints: [v(3.3, -2.0, 22.6), v(5.6, -3.4, 18.0), v(4.0, -4.6, 15.4), v(3.4, y, 12.95)],
        radii: [2.0, 1.3, 0.95, 1.0],
        toes: v(0.2, -1.0, 0.0),
        curl: 1.0,
    };
    let wing = |k: f64| WingPose {
        shoulder: v(2.4, 0.4, 24.6),
        elbow: v(6.6, 3.8, 28.0),
        wrist: v(8.4 + 1.0 * k, 1.8 - 1.4 * k, 35.2 - 2.0 * k),
        tips: [v(9.4 + 3.4 * k, -2.0 - 2.2 * k, 47.0 - 4.4 * k), v(13.6 + 1.6 * k, 1.6 - 1.0 * k, 43.0 - 4.6 * k), v(15.2, 6.4 - 0.4 * k, 34.6 - 3.6 * k), v(12.2, 11.2, 25.0 - 2.0 * k)],
        hint: v(0.0, 1.0, -0.25),
        thumb: None,
        flank: [v(3.2, 2.0, 20.6), v(3.4, 4.6, 17.0)],
    };
    Pose {
        scale: ANCIENT,
        spine,
        back: perched_back,
        trunk: [
            (v(0.0, -1.7, 22.4), v(4.3, 3.7, 4.5), 14.0),
            (v(0.0, 0.8, 18.4), v(4.3, 3.9, 4.4), 28.0),
            (v(0.0, 3.6, 15.2), v(4.1, 3.6, 3.3), 30.0),
        ],
        head: (v(0.0, -9.0, 32.6), [22.0, 10.0], 30.0),
        hind: [hind(0.0), hind(0.5)],
        fore: [fore(-5.2), fore(-5.0)],
        wings: [wing(1.0), wing(0.0)],
        holes: vec![(-1.0, 0, 0.62, 1.0), (-1.0, 1, 0.5, 1.3), (-1.0, 2, 0.72, 0.9), (1.0, 0, 0.7, 1.2), (1.0, 1, 0.45, 0.9), (1.0, 2, 0.66, 1.2)],
    }
}

/// Heap of n coins: a mound about c with these radii, its surface covered with coins that lie on it at all angles.
pub fn hoard(cfg: &Cfg, c: V3, r: V3, n: usize, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut o = vec![add(Ellipsoid(c, r, M3::ID), 0.3)];
    let (rad, t) = (cfg.pick(0.8, 1.0), cfg.pick(0.26, 0.38));
    for i in 0..n {
        // spread evenly over the upper half, then shaken
        let z = 1.0 - 0.95 * (i as f64 + 0.5) / n as f64;
        let (a, q) = (2.39996 * i as f64 + rng.uniform(-0.25, 0.25), (1.0 - z * z).sqrt());
        let e = v(q * a.cos(), q * a.sin(), z);
        let p = c + e.zip(r, |a, b| a * b);
        let axis = (e.zip(r, |a, b| a / b).unit() + v(rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), 0.25)).unit();
        o.push(add(Disc { a: p - axis * t, b: p + axis * t, ra: rad, rb: rad, ease: 0.1 }, 0.05));
    }
    o
}

/// Crown of radius r with blunt, beaded points, the lower edge of its band at the origin of l.
pub fn crown(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let t = cfg.r_feature(0.34);
    let axis = l.dir(0.0, 0.0, 1.0);
    let mut o: Vec<Op> = [0.1, 0.55].map(|z| add(Ring(l.p(0.0, 0.0, z), axis, r * l.s, t), 0.12)).into();
    for i in 0..8 {
        let (s, c) = (TAU * i as f64 / 8.0).sin_cos();
        let (a, b) = (l.p(r * s, r * c, 0.5), l.p(1.12 * r * s, 1.12 * r * c, 1.7));
        o.push(add(Cone(a, b, 1.25 * t, 0.9 * t), 0.12));
        o.push(add(Sphere(b, 1.3 * t), 0.06));
    }
    o
}

/// Foot with three toes in front and one behind; the ball of the foot is one toe's thickness over what it stands on.
fn foot(cfg: &Cfg, sx: f64, l: &Leg, s: f64, ops: &mut Vec<Op>, det: &mut Vec<Op>) {
    let q = l.joints[3];
    let ball = up(sx * q[0], q[1], q[2]);
    let fwd = v(sx * l.toes[0], l.toes[1], 0.0).unit();
    let side = fwd.cross(UP);
    let more = cfg.pick(0.0, 0.08);
    ops.push(add(Ellipsoid(ball - UP * 0.1, v(1.25, 1.55, 0.8) * s, M3([side, -fwd, UP])), 0.45));
    for a in [-30.0f64, 0.0, 30.0].map(f64::to_radians) {
        let d = fwd * a.cos() + side * a.sin();
        // over an edge the toes bend after the first joint
        let drop = |k: f64| -UP * (k * l.curl);
        let r = [0.64, 0.54, 0.47].map(|r| (r + more) * s);
        let ground = UP * (r[2] - 0.95 * s) * (1.0 - l.curl);
        let t0 = ball + d * (0.6 * s) - UP * (0.15 * s);
        let t1 = ball + d * ((2.4 - 0.5 * l.curl) * s) + drop(0.35 * s) + UP * (0.05 * s);
        let t2 = t1 + d * ((1.3 - 0.75 * l.curl) * s) + drop(1.3 * s) + ground;
        ops.push(add(limb_swell(&[t0, t1, t2], &r, 6, &[(0.5, 0.06)]), 0.25));
        let e = (t2 - t1).unit();
        det.extend(claw(cfg, t2 + e * 0.15, e, (-UP - fwd * (0.35 * l.curl)).unit(), 1.7 * s, 0.44 * s));
    }
    let a = ball - fwd * (0.9 * s) + UP * 0.2;
    let b = a - fwd * s - UP * (0.5 * s);
    ops.push(add(Tube::new(&[a, b], &[0.5 * s, 0.42 * s], true), 0.25));
    det.extend(claw(cfg, b, (b - a).unit(), -UP, s, 0.38 * s));
}

fn leg(cfg: &Cfg, sx: f64, l: &Leg, s: f64, ops: &mut Vec<Op>, det: &mut Vec<Op>) {
    let [a, b, c, d] = l.joints.map(|q| up(sx * q[0], q[1], q[2]));
    ops.push(add(limb_swell(&[a, b, c, d], &l.radii, 8, &[(0.34, 0.08), (0.67, 0.06)]), 0.6));
    // muscles of the upper and the lower leg, deeper than wide
    for (p, q, t, k, r) in [(a, b, 0.3, 0.62, l.radii[0]), (b, c, 0.36, 0.42, 0.9 * l.radii[1])] {
        let z = (q - p).unit();
        let x = v(1.0, 0.0, 0.0).perp(z).unit();
        ops.push(add(Ellipsoid(p.lerp(q, t), v(0.95 * r, 1.25 * r, k * (q - p).len()), M3([x, z.cross(x), z])), 0.8));
    }
    foot(cfg, sx, l, s, ops, det);
}

/// The dragon in this pose with its scene, on a textured 50 mm base. `scene`: parts in the units of the dragon (`up`) that
/// get no scales; `last`: parts on the finished hide, such as spears stuck in it.
pub fn build(cfg: &Cfg, color: Color, seed: u64, pose: &Pose, style: Style, scene: &[Op], last: &[Op]) -> Result<Built> {
    let h = base_dims(50.0).1;
    let k = pose.scale;
    let (body, top) = solid(cfg, color, seed, pose, scene, last, 1.0, 0.0)?;
    let body = body.scale(k, k, k).translate(0.0, 0.0, h - k * h);
    figure(on_base(cfg, 50.0, style, seed, &[body])?, &[("head_top", top * k)])
}

/// The same at half the size on a 25 mm base, for a Medium dragon: every surface is moved outward by 0.3 mm, as in
/// `true_dragon::wyrmling`, so that skin, teeth and claws stay printable.
pub fn build_small(cfg: &Cfg, color: Color, seed: u64, pose: &Pose, style: Style, scene: &[Op], last: &[Op]) -> Result<Built> {
    let k = 0.5 * pose.scale;
    let (body, top) = solid(cfg, color, seed, pose, scene, last, 1.42, 0.3 / k)?;
    let body = body.scale(k, k, k).translate(0.0, 0.0, base_dims(25.0).1 - k * base_dims(50.0).1);
    figure(on_base(cfg, 25.0, style, seed, &[body])?, &[("head_top", top * k)])
}

/// Dragon and scene in the units of the dragon, without a base, and the height of the crown over the base top. coarser: voxel edge as
/// a multiple of the usual one; grow: how far every surface is moved outward.
#[allow(clippy::too_many_arguments)]
fn solid(cfg: &Cfg, color: Color, seed: u64, pose: &Pose, scene: &[Op], last: &[Op], coarser: f64, grow: f64) -> Result<(Manifold, f64)> {
    let (_, h, _) = base_dims(50.0);
    let t_fin = cfg.pick(0.7, 1.0);
    let ctrl: Vec<V3> = pose.spine.iter().map(|q| up(q.0[0], q.0[1], q.0[2])).collect();
    let line = spline(&ctrl, 8);
    // the radii belong to the control points, which are every eighth point of the line
    let s = arclen(&line);
    let knots: Vec<f64> = (0..ctrl.len()).map(|i| s[8 * i]).collect();
    let radii: Vec<f64> = pose.spine.iter().map(|q| q.1).collect();
    let b = Spine::along(line, &knots, &radii, cfg.pick(0.0, 0.1), cfg.r_haft(0.5), |p, _| (pose.back)(p));

    let mut ops = b.tubes(0.1);
    for (c, r, pitch) in pose.trunk {
        ops.push(add(Ellipsoid(up(c[0], c[1], c[2]), r, rot(pitch, 0.0, 0.0)), 1.4));
    }
    let (c, [pitch, yaw], jaws) = pose.head;
    let (hc, hr) = (up(c[0], c[1], c[2]), rot(pitch, 0.0, yaw));
    let skull = head(cfg, color, hc, hr, jaws);
    let (marks, mut det) = (skull.marks, skull.det);
    ops.extend(skull.body);
    ops.push(add(limb(&[b.p[0], hc + hr * v(0.0, 1.4, -0.4)], &[b.r[0], 1.75], 4), 0.7));
    let mut wings = Vec::new();
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        leg(cfg, sx, &pose.hind[i], 1.0, &mut ops, &mut det);
        leg(cfg, sx, &pose.fore[i], 0.88, &mut ops, &mut det);
        // muscle that carries the wing
        let q = pose.wings[i].shoulder;
        ops.push(add(Ellipsoid(up(sx * (q[0] + 0.4), q[1], q[2] - 0.6), v(1.7, 2.3, 2.2), M3::ID), 1.0));
        wings.extend(wing_posed(cfg, sx, h, &pose.wings[i]));
    }
    for &(sx, i, t, r) in &pose.holes {
        let w = &pose.wings[if sx < 0.0 { 0 } else { 1 }];
        let q = w.wrist.lerp((w.tips[i] + w.tips[i + 1]) * 0.5, t);
        wings.push(sub(Sphere(up(sx * q[0], q[1], q[2]), r), 0.1));
    }

    let mut boxes = vec![ops_bounds(&ops), ops_bounds(&det), ops_bounds(&wings), ops_bounds(scene)];
    if !last.is_empty() {
        boxes.push(ops_bounds(last));
    }
    let (lo, hi) = boxes.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).ok_or("no parts")?;
    let far = reach(pose.scale) + 0.5;
    let lo = (lo - V3::splat(1.0)).max(v(-far, -far, h - 1.0));
    let hi = (hi + V3::splat(1.0)).min(v(far, far, f64::INFINITY));
    let mut f = Field::new(lo, hi, cfg.vox(cfg.pick(0.14, 0.145)) * coarser);
    f.apply_ops(&ops);
    scale_pass(&mut f, &b.trunk(), &[(marks.mouth.0, marks.mouth.1, 0.9)], 0.6, seed);
    f.apply_ops(scene);
    f.apply_each(&det);
    f.apply_each(&dorsal_spines(cfg, &b, t_fin));
    f.apply_each(&tail_spade(cfg, b.p[b.p.len() - 1], b.t[b.t.len() - 1], t_fin));
    f.apply_each(&wings);
    eyes(&mut f, &marks);
    f.apply_each(last);
    if grow != 0.0 {
        f.map(|_, d| d - grow);
    }
    f.floor(h - 0.6);
    f.within(reach(pose.scale));
    let top = f.surface_point(marks.top, UP, 4.0).ok_or("no crown")?;
    Ok((f.to_solid()?, top[2] - h))
}

/// What an ancient dragon perches on: a surface that is negative inside, given by the distance from the axis, the angle (0 at
/// the front, positive on its left) and the height over the base top. It should keep close to the `TOWER`, round which the tail
/// is wound, and be level at the rim, where the feet are.
pub fn pillar(wall: impl Fn(f64, f64, f64) -> f64 + Send + Sync + 'static, r_max: f64) -> Op {
    let h = base_dims(50.0).1;
    let f = move |p: V3| wall(p[0].hypot(p[1]), p[0].atan2(-p[1]), p[2] - h);
    add(crate::sdf::Func(f, up(-r_max, -r_max, -0.6), up(r_max, r_max, TOWER[1] + 0.2)), 0.0)
}

/// Point on the wall of the tower at an angle in degrees, 0 at the front, 90 on its left.
pub fn on_tower(deg: f64, out: f64, z: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    let r = TOWER[0] + 0.06 * (TOWER[1] - z) + out;
    up(r * s, -r * c, z)
}

/// The broken tower under an ancient dragon: courses of stone, joints set off from course to course, an edge that is broken away
/// at the back.
pub fn tower() -> Vec<Op> {
    let [r0, top] = TOWER;
    let wall = move |r: f64, a: f64, z: f64| {
        let course = (z / 1.9).floor();
        let up = z / 1.9 - course;
        let n = 13.0;
        let u = (a / TAU + 0.5) * n + 0.5 * course.rem_euclid(2.0) + 0.2 * (3.1 * course).sin();
        let across = u - u.floor();
        let joint = (up.min(1.0 - up) * 1.9).min(across.min(1.0 - across) * TAU * r0 / n);
        let stone = 0.18 * (12.9 * u.floor() + 7.7 * course).sin();
        let edge = r0 + 0.1 * (top - z).max(0.0) * 0.6 + stone - 0.34 * (1.0 - (joint / 0.32).min(1.0)).powi(2);
        // steps where blocks are missing, only behind the hips
        let broken = if a.abs() > 2.0 { 1.3 * (0.5 + 0.5 * (u.floor() * 2.4).sin()) } else { 0.0 };
        (0.85 * (r - edge)).max(z - top + broken)
    };
    vec![pillar(wall, r0 + 1.4)]
}
