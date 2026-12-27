//! Pteranodon (#2047), Medium, 25 mm base: a tug-of-war over a fish. The pteranodon has landed on a sea stack with its
//! catch, wings thrown open, braced against the rock. An octopus in the surf below has one arm wound round its beak and
//! another round the fish's tail. Base: layered rock with barnacles, mussels and a starfish, waves, a crab looking on.
use crate::bases::{base_dims, bevel_base, one_body};
use crate::geom::{interp, linspace, rot, smoothstep, tangents, v, M3, UP, V3};
use crate::kits::foliage::scatter;
use crate::kits::fur::{catmull, patch, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::membrane::Sheet;
use crate::kits::parts::{tapered, trim};
use crate::kits::place::Local;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 2047;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Middle of the skull, and the way the beak points.
const SKULL: V3 = v(-0.6, -2.5, H + 19.0);
const BEAK: V3 = v(-0.46, -0.56, -0.69);
/// Angle between the jaws in degrees.
const GAPE: f64 = 20.0;
/// Where the octopus sits.
const OCTOPUS: V3 = v(-4.3, -6.6, H + 2.3);

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Axes of a head or foot: -y along `toes`, z toward `back` (its upper side).
fn facing(toes: V3, back: V3) -> M3 {
    let y = -toes.unit();
    let z = back.perp(y);
    M3([y.cross(z), y, z])
}

/// Distance to an ellipse or ellipsoid with radii r, to first order.
fn oval(q: V3, r: V3) -> f64 {
    let a = q.zip(r, |x, r| x / r);
    let b = a.zip(r, |x, r| x / r);
    let (k, g) = (a.len(), b.len());
    if g < 1e-6 { -r[0].min(r[1]).min(r[2]) } else { k * (k - 1.0) / g }
}

/// An oval section swept along a line: half width w across, half height h along `up`.
struct Sweep {
    pts: Vec<V3>,
    up: V3,
    w: Vec<f64>,
    h: Vec<f64>,
}

impl Sweep {
    /// Through the control points; w and h are given at even steps along the line.
    fn new(ctrl: &[V3], up: V3, w: &[f64], h: &[f64]) -> Sweep {
        let (pts, u) = catmull(ctrl, 22);
        let along = |r: &[f64]| {
            let at: Vec<f64> = linspace(0.0, 1.0, r.len()).collect();
            u.iter().map(|&t| interp(t, &at, r)).collect()
        };
        Sweep { pts, up, w: along(w), h: along(h) }
    }
}

impl Prim for Sweep {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.w.iter().chain(&self.h).fold(0.0, |a: f64, b| a.max(*b)) + 0.1);
        let (lo, hi) = self.pts.iter().fold((self.pts[0], self.pts[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        (lo - r, hi + r)
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = (f64::INFINITY, 0, 0.0);
        for i in 0..self.pts.len() - 1 {
            let (a, d) = (self.pts[i], self.pts[i + 1] - self.pts[i]);
            let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = (p - a - d * t).len();
            if e < best.0 {
                best = (e, i, t);
            }
        }
        let (_, i, t) = best;
        let axis = (self.pts[i + 1] - self.pts[i]).unit();
        let up = self.up.perp(axis);
        let q = p - self.pts[i].lerp(self.pts[i + 1], t);
        let (w, h) = (self.w[i] + (self.w[i + 1] - self.w[i]) * t, self.h[i] + (self.h[i + 1] - self.h[i]) * t);
        oval(v(q.dot(axis.cross(up)), q.dot(axis), q.dot(up)), v(w, w.min(h), h))
    }
}

fn head_frame() -> Local {
    Local::new(SKULL, facing(BEAK, UP), 1.0)
}

/// Frame of the lower jaw, swung down about its hinge.
fn jaw_frame() -> Local {
    let l = head_frame();
    Local::new(l.p(0.0, 0.1, -0.62), l.r * rot(GAPE, 0.0, 0.0), 1.0)
}

/// Joints of one wing: shoulder, elbow, wrist, knuckle, then three points down the wing finger to its tip.
fn wing_joints(x: f64) -> [V3; 7] {
    if x > 0.0 {
        [above(1.9, 0.7, 13.3), above(5.2, 2.7, 14.6), above(7.3, 0.7, 19.8), above(8.7, 0.9, 24.4), above(10.3, 3.2, 20.4), above(9.9, 5.7, 14.2), above(8.0, 8.0, 7.6)]
    } else {
        [above(-1.9, 0.7, 13.3), above(-5.2, 3.0, 13.8), above(-7.9, 1.4, 18.4), above(-9.4, 1.8, 22.6), above(-10.6, 3.9, 18.4), above(-9.8, 6.0, 12.6), above(-7.8, 8.1, 6.6)]
    }
}

/// Hip, knee, ankle and middle of the foot of one leg; the foot lies on the rock.
fn leg_joints(rock: &Field, x: f64) -> [V3; 4] {
    let (fx, fy) = if x > 0.0 { (3.7, 0.6) } else { (-3.4, -0.9) };
    let foot = v(fx, fy, ground(rock, fx, fy) + 0.35);
    [above(x * 1.3, 3.6, 9.4), v(x * 3.7, fy + 0.6, H + 9.1), v(x * 3.3, fy + 2.4, foot[2] + 1.3), foot]
}

/// Height of the rock at (x, y).
fn ground(rock: &Field, x: f64, y: f64) -> f64 {
    rock.surface_point(above(x, y, -0.3), UP, 9.0).map_or(H + 0.4, |p| p[2])
}

fn pteranodon(cfg: &Cfg, f: &mut Field, rock: &Field) -> f64 {
    let (l, j) = (head_frame(), jaw_frame());
    let rf = |r: f64| cfg.r_feature(r);
    let mut ops: Vec<Op> = Vec::new();
    // trunk from the tail to the chest, neck in an S up to the skull
    let trunk = [above(0.0, 5.4, 7.6), above(0.0, 4.3, 8.9), above(0.0, 2.7, 10.7), above(0.0, 1.0, 12.6), above(0.0, -0.1, 14.0)];
    ops.push(add(Sweep::new(&trunk, v(0.0, 1.0, 0.6), &[0.6, 1.6, 2.0, 2.6, 2.7, 1.7], &[0.5, 1.4, 1.9, 2.4, 2.4, 1.6]), 0.0));
    let neck = [above(0.0, 0.5, 13.4), above(0.1, 0.4, 15.4), above(0.1, 0.3, 17.0), l.p(0.0, 1.3, -1.1), l.p(0.0, 0.2, -0.3)];
    ops.push(add(limb(&neck, &[2.0, 1.25, 1.0, 0.98, 1.05], 9), 0.9));
    // keeled breast and its two muscles
    ops.push(add(Sweep::new(&[above(0.0, -1.7, 13.6), above(0.0, -1.75, 12.0), above(0.0, -0.4, 10.0)], v(0.0, -1.0, 0.0), &[0.4, 0.5, 0.35], &[0.7, 0.9, 0.5]), 0.7));
    for x in SIDES {
        ops.push(add(Ellipsoid(above(x * 1.5, -0.3, 12.9), v(1.1, 1.2, 1.7), rot(-24.0, x * 30.0, 0.0)), 1.0));
        ops.push(add(Ellipsoid(above(x * 1.6, 1.9, 13.0), v(1.1, 1.0, 1.4), rot(-30.0, x * 30.0, 0.0)), 0.6));
    }
    // skull, beak and crest
    ops.push(add(l.ell([0.0, 0.0, 0.0], [1.12, 1.7, 1.3]), 0.5));
    let tip = cfg.pick(0.3, 0.5);
    ops.push(add(Sweep::new(&[l.p(0.0, -0.4, 0.1), l.p(0.0, -3.0, 0.12), l.p(0.0, -6.0, 0.05), l.p(0.0, -9.6, 0.25)], l.r.0[2], &[1.0, 0.8, 0.6, 0.45, tip], &[1.15, 0.92, 0.7, 0.5, tip]), 0.4));
    ops.push(add(Sweep::new(&[j.p(0.0, 0.0, -0.1), j.p(0.0, -3.0, -0.12), j.p(0.0, -6.0, 0.0), j.p(0.0, -8.9, 0.2)], j.r.0[2], &[0.85, 0.66, 0.52, 0.42, tip], &[0.62, 0.6, 0.5, 0.42, tip]), 0.25));
    ops.push(add(Sweep::new(&[l.p(0.0, -1.6, 0.85), l.p(0.0, 0.4, 1.1), l.p(0.0, 3.2, 1.75), l.p(0.0, 6.6, 2.0)], l.r.0[2], &[0.36, cfg.pick(0.55, 0.62), cfg.pick(0.5, 0.62), cfg.pick(0.42, 0.62), cfg.pick(0.34, 0.55)], &[0.4, 0.95, 1.25, 1.0, 0.45]), 0.4));
    // legs
    let mut fur: Vec<Cap> = vec![(trunk[1], trunk[3], 2.4), (trunk[3], neck[1], 2.4), (neck[1], neck[2], 1.4), (neck[2], neck[3], 1.2), (above(0.0, -0.4, 10.6), above(0.0, -0.9, 13.8), 2.3)];
    let mut feet: Vec<Op> = Vec::new();
    for x in SIDES {
        let q = leg_joints(rock, x);
        ops.push(add(limb(&q, &[1.75, 1.05, 0.68, 0.6], 9), 0.7));
        ops.push(add(Ellipsoid(q[1].lerp(q[2], 0.32) + v(0.0, 0.35, 0.0), v(0.75, 0.75, 1.2), M3::ID), 0.4));
        fur.push((q[0], q[1], 1.5));
        let out = v(x * 0.12, -1.0, 0.0);
        for k in 0..4 {
            let a = (f64::from(k) - 1.5) * 0.36;
            let d = v(out[0] * a.cos() - out[1] * a.sin(), out[1] * a.cos() + out[0] * a.sin(), 0.0).unit();
            let at = |r: f64, up: f64| {
                let p = q[3] + d * r;
                v(p[0], p[1], ground(rock, p[0], p[1]).max(q[3][2] - 1.6) + up)
            };
            feet.push(add(tapered(&[q[3], at(0.8, 0.5), at(1.55, 0.3)], &[0.5, 0.46, 0.4], 6), 0.12));
            feet.push(add(Sphere(at(1.5, 0.32), 0.46), 0.1));
            feet.push(add(tapered(&[at(1.6, 0.42), at(2.1, 0.45), at(2.45, -0.05)], &[rf(0.34), rf(0.3), cfg.tip(0.16)], 5), 0.05));
        }
    }
    // arms and wing fingers
    for x in SIDES {
        let w = wing_joints(x);
        ops.push(add(limb(&w[..4], &[1.5, 0.92, 0.78, 0.7], 12), 0.6));
        ops.push(add(Ellipsoid(w[0].lerp(w[1], 0.4) + UP * 0.25, v(1.9, 1.0, 1.05), rot(0.0, -x * 20.0, x * 32.0)), 0.5));
        let m = w[1].lerp(w[2], 0.3);
        ops.push(add(Cone(m, w[1].lerp(w[2], 0.62), 0.98, 0.72), 0.4));
        fur.push((w[0], w[1], 1.2));
        for (i, r) in [(1, 0.95), (2, 0.88), (3, 0.78)] {
            ops.push(add(Sphere(w[i], r), 0.25));
        }
    }
    f.apply_ops(&ops);

    // pelt of short fibers on trunk, neck and thighs
    let mut coat: Vec<LockFur> = Vec::new();
    for (i, &(a, b, r)) in fur.iter().enumerate() {
        let flow = if i < 5 { a - b } else { b - a };
        coat.push(LockFur::new(cfg, vec![(a, b, r)], (flow.unit() - UP * 0.2).unit(), 0.55, 1.25, 0.2, SEED + i as u64).strands(cfg, SEED + 40, 0.8, 0.26));
    }
    for c in &coat {
        patch(f, c, &[(l.p(0.0, -0.6, 0.2), l.p(0.0, -9.0, 0.0), 1.5)], 0.7);
    }

    // wings: skin from the arm and the wing finger to the flank and the ankle
    let t = cfg.pick(0.33, 0.53);
    let mut skin: Vec<Op> = Vec::new();
    for x in SIDES {
        let w = wing_joints(x);
        let leg = leg_joints(rock, x);
        let (lead, _) = catmull(&w[..], 60);
        let (flank, _) = catmull(&[above(x * 1.7, 1.6, 12.8), above(x * 1.9, 2.6, 10.9), above(x * 2.4, 3.4, 9.4), leg[1].lerp(leg[2], 0.35) + v(0.0, 0.3, 0.0), leg[2]], 30);
        let sag = v(-x * 0.2, 1.7, 0.3);
        skin.push(add(Sheet::new(&lead, &flank, 0.2, sag, t), 0.15));
        skin.push(add(Sheet::new(&[w[0] + UP * 0.6, w[2]], &[w[0], w[1], w[2]], 0.0, V3::splat(0.0), t), 0.2));
        // stiffening fibers, fanning out to the free edge
        let on = |c: &[V3], s: f64| {
            let q = s * (c.len() - 1) as f64;
            let i = (q as usize).min(c.len() - 2);
            c[i].lerp(c[i + 1], q - i as f64)
        };
        for k in 1..9 {
            let b = f64::from(k) / 9.0;
            let arch = 4.0 * b * (1.0 - b);
            let line: Vec<V3> = linspace(0.32 + 0.06 * f64::from(k % 2), 0.985, 16)
                .map(|s| {
                    let s = s * (1.0 - 0.2 * arch.sqrt());
                    on(&lead, s).lerp(on(&flank, s), b) + sag * (arch * (s * PI * 0.8).sin())
                })
                .collect();
            let r = t + cfg.pick(0.12, 0.14);
            let rs: Vec<f64> = linspace(0.0, 1.0, 16).map(|s| t - 0.05 + (r - t + 0.05) * smoothstep(0.0, 0.2, s)).collect();
            skin.push(add(Tube::new(&line, &rs, false), 0.12));
        }
        // the wing finger: four long bones with knuckles
        let (finger, _) = catmull(&w[2..], 60);
        let from = (0..finger.len()).min_by(|&a, &b| (finger[a] - w[3]).len().total_cmp(&(finger[b] - w[3]).len())).unwrap_or(0);
        let bones = &finger[from..];
        let n = bones.len() - 1;
        let r: Vec<f64> = (0..=n)
            .map(|i| {
                let s = i as f64 / n as f64;
                let knuckle = [0.32, 0.6, 0.83].iter().map(|c| (-((s - c) / 0.022).powi(2)).exp()).fold(0.0, f64::max);
                0.78 - 0.32 * s + 0.2 * knuckle
            })
            .collect();
        skin.push(add(Tube::new(bones, &r, true), 0.12));
        // three small clawed fingers in front of the knuckle
        for k in 0..3 {
            let a = w[3].lerp(w[2], 0.1 + 0.13 * f64::from(k)) + v(0.0, -0.5, 0.0);
            let d = v(x * (0.5 - 0.55 * f64::from(k)), -1.0, 0.25 - 0.3 * f64::from(k)).unit();
            skin.push(add(tapered(&[a, a + d * 0.9, a + d * 1.5 - UP * 0.15], &[cfg.pick(0.44, 0.55), cfg.pick(0.38, 0.54), cfg.pick(0.36, 0.53)], 5), 0.12));
            skin.push(add(tapered(&[a + d * 1.4 - UP * 0.1, a + d * 1.95 - UP * 0.35, a + d * 2.1 - UP * 0.95], &[rf(0.33), rf(0.3), cfg.tip(0.15)], 5), 0.05));
        }
    }
    f.apply_ops(&skin);
    f.apply_ops(&feet);
    face(cfg, f, &l, &j);
    f.surface_point(l.p(0.0, 6.0, 2.0), UP, 5.0).map_or(26.0, |p| p[2] - H)
}

/// Eyes, the opening before them, the horny edges of the beak and the grooves of the crest.
fn face(cfg: &Cfg, f: &mut Field, l: &Local, j: &Local) {
    let mut ops: Vec<Op> = Vec::new();
    for x in SIDES {
        // eye in its socket under a scowling lid
        let e = l.p(x * 0.84, -0.35, 0.28);
        ops.push(sub(Ellipsoid(l.p(x * 1.12, -0.35, 0.28), v(0.42, 0.74, 0.6), l.r), 0.12));
        ops.push(add(Sphere(e, 0.46), 0.03));
        ops.push(add(tapered(&[l.p(x * 0.86, -1.35, 0.42), l.p(x * 1.16, -0.45, 0.76), l.p(x * 0.98, 0.55, 0.68)], &[0.22, 0.27, 0.22], 6), 0.12));
        ops.push(add(tapered(&[l.p(x * 0.86, -1.1, 0.0), l.p(x * 1.02, -0.35, -0.24), l.p(x * 0.96, 0.4, 0.05)], &[0.15, 0.17, 0.15], 6), 0.1));
        if !cfg.fdm {
            ops.push(sub(l.sphere([x * 1.32, -0.42, 0.24], 0.17), 0.02));
        }
        // skin sunk into the opening of the skull
        ops.push(sub(Ellipsoid(l.p(x * 1.06, -2.35, 0.12), v(0.36, 1.05, 0.38), l.r * rot(6.0, 0.0, 0.0)), 0.15));
        // cutting edges of the horn
        ops.push(add(tapered(&[l.p(x * 0.72, -1.6, -0.58), l.p(x * 0.54, -4.2, -0.48), l.p(x * 0.34, -6.8, -0.3), l.p(x * 0.12, -9.2, 0.05)], &[0.18, 0.17, 0.16, 0.16], 7), 0.08));
        ops.push(add(tapered(&[j.p(x * 0.55, -1.4, 0.36), j.p(x * 0.42, -4.0, 0.36), j.p(x * 0.28, -6.6, 0.38), j.p(x * 0.1, -8.6, 0.38)], &[0.17, 0.16, 0.16, 0.16], 7), 0.08));
        // corner of the mouth
        ops.push(sub(tapered(&[l.p(x * 1.0, -1.5, -0.72), l.p(x * 1.08, -0.4, -0.6), l.p(x * 1.05, 0.3, -0.35)], &[0.15, 0.14, 0.1], 5), 0.05));
        for k in 0..3 {
            let k = f64::from(k);
            ops.push(sub(tapered(&[l.p(x * 0.66, 1.0 + 0.4 * k, 0.75 + 0.5 * k), l.p(x * 0.63, 3.0, 1.15 + 0.52 * k), l.p(x * 0.56, 5.4 - 0.3 * k, 1.55 + 0.42 * k)], &[0.12, 0.15, 0.1], 6), 0.06));
        }
    }
    f.apply_ops(&ops);
}

/// The fish, crosswise in the beak. Returns the root of its tail and the way that points.
fn fish(cfg: &Cfg, f: &mut Field) -> (V3, V3) {
    let (l, j) = (head_frame(), jaw_frame());
    let c = l.p(0.0, -5.0, -0.5).lerp(j.p(0.0, -4.9, 0.5), 0.5);
    let side = l.r.0[0] * if l.r.0[0][1] < 0.0 { 1.0 } else { -1.0 }; // the way to the viewer
    let line = [c - side * 3.7 - UP * 0.7, c - side * 1.8 + UP * 0.05, c, c + side * 2.1 - UP * 0.2, c + side * 3.6 - UP * 1.4, c + side * 4.1 - UP * 2.6];
    let up = UP + side * 0.5;
    let body = Sweep::new(&line, up, &[0.35, 0.8, 0.95, 0.9, 0.75, 0.52, 0.42], &[0.4, 1.0, 1.35, 1.35, 1.05, 0.65, 0.5]);
    let (pts, tang) = (body.pts.clone(), tangents(&body.pts));
    let n = pts.len() - 1;
    let scales = {
        let (pts, tang) = (pts.clone(), tang.clone());
        let deep = cfg.pick(0.08, 0.0);
        move |p: V3| {
            let i = (0..=n).min_by(|&a, &b| (p - pts[a]).len().total_cmp(&(p - pts[b]).len())).unwrap_or(0);
            if i < 6 || i > n - 2 {
                return 0.0;
            }
            let q = p - pts[i];
            let s = i as f64 * 0.42 + q.dot(tang[i]);
            let z = q.dot(up.perp(tang[i]));
            let saw = |x: f64| (x - x.floor() - 0.5).abs() * 2.0;
            deep * saw((s + z) / 0.62).max(saw((s - z) / 0.62)).powi(4)
        }
    };
    let mut ops = vec![add(Displace(body, scales, 0.1), 0.0)];
    let across = |i: usize| tang[i].cross(up.perp(tang[i]));
    let thin = cfg.pick(0.32, 0.52);
    for s in SIDES {
        // eye and gill cover
        ops.push(add(Sphere(pts[2] + across(2) * s * 0.5 + up.perp(tang[2]) * 0.2, 0.36), 0.03));
        if !cfg.fdm {
            ops.push(sub(Sphere(pts[2] + across(2) * s * 0.86 + up.perp(tang[2]) * 0.2, 0.14), 0.02));
        }
        let g = |z: f64, i: usize| pts[i] + across(i) * s * (0.98 - 0.3 * z.abs()) + up.perp(tang[i]) * z;
        ops.push(sub(tapered(&[g(0.75, 4), g(0.0, 5), g(-0.75, 4)], &[0.12, 0.14, 0.12], 5), 0.04));
        // lobes of the tail fin
        let (root, d) = (pts[n], (tang[n] + up.perp(tang[n]) * 0.85 * s).unit());
        ops.push(add(Sweep::new(&[root - tang[n] * 0.3, root + d * 1.1, root + d * 2.1], d.cross(across(n)), &[thin; 3], &[0.5, 0.6, 0.36]), 0.15));
    }
    // back fin
    let (a, b) = (8, 13);
    let top = |i: usize, h: f64| pts[i] + up.perp(tang[i]) * h;
    ops.push(add(Sweep::new(&[top(a + 4, 1.2), top(b + 1, 1.5), top(b + 3, 1.5)], up, &[thin; 3], &[0.4, 0.6, 0.36]), 0.12));
    ops.push(sub(Cone(pts[0] - tang[0] * 0.6, pts[0] + tang[0] * 0.25, 0.2, 0.16), 0.05));
    f.apply_ops(&ops);
    (pts[n - 1], tang[n - 1])
}

/// One arm of the octopus along pts, thick at the root, with two rows of suckers on the side `under` points to.
fn arm(cfg: &Cfg, pts: &[V3], r0: f64, under: impl Fn(V3) -> V3) -> Vec<Op> {
    let (line, u) = catmull(pts, 70);
    let r: Vec<f64> = u.iter().map(|t| (r0 * (1.0 - t).powf(0.8)).max(cfg.r_haft(0.45))).collect();
    let tang = tangents(&line);
    let mut ops = vec![add(Tube::new(&line, &r, true), 0.45)];
    let mut next = 0.0;
    let mut gone = 0.0;
    for i in 1..line.len() - 1 {
        gone += (line[i] - line[i - 1]).len();
        if gone < next || i < 5 {
            continue;
        }
        let size = (r[i] * 0.48).max(cfg.pick(0.24, 0.32));
        next = gone + size * 2.1;
        let d = under(line[i]).perp(tang[i]);
        let e = tang[i].cross(d);
        for s in SIDES {
            let o = (d + e * 0.62 * s).unit();
            let c = line[i] + o * r[i] * 0.94 + tang[i] * 0.3 * size * s;
            ops.push(add(Ellipsoid(c, v(size, size, size * 0.75), facing(tang[i], o)), 0.05));
            if !cfg.fdm {
                ops.push(sub(Sphere(c + o * size * 0.85, size * 0.5), 0.03));
            }
        }
    }
    ops
}

/// The octopus: braced on the rocks, hauling on the beak and on the fish.
fn octopus(cfg: &Cfg, f: &mut Field, tail: (V3, V3)) {
    let (l, j) = (head_frame(), jaw_frame());
    let o = OCTOPUS;
    let m = rot(-30.0, 10.0, -8.0); // mantle thrown back from the pull
    let k = Local::new(o, m, 1.12);
    let wart = Arc::new(Noise3::new(0.75, SEED + 21));
    let skin = move |p: V3| -0.2 * wart.at(p);
    let mut ops = vec![
        add(Displace(k.ell([0.0, 0.0, 0.7], [1.75, 1.7, 1.5]), skin.clone(), 0.35), 0.0),
        add(Displace(k.ell([0.0, 1.5, 2.5], [1.95, 2.0, 2.2]), skin, 0.35), 0.9),
        add(Cone(o - UP * 0.3, o - UP * 2.0, 2.0, 2.6), 0.8),
    ];
    // up to the beak: two and a half turns round both jaws
    let wrap = |t: f64| {
        let a = PI - t * 1.8 * TAU;
        let y = -7.4 - 1.3 * t;
        let mid = l.p(0.0, y, 0.0).lerp(j.p(0.0, y + 0.1, 0.0), 0.5);
        let gap = (l.p(0.0, y, 0.0) - j.p(0.0, y + 0.1, 0.0)).len();
        mid + l.r.0[0] * (0.92 * a.cos()) + l.r.0[2] * ((0.5 * gap + 0.85) * a.sin())
    };
    let mut to_beak = vec![o + v(-1.0, -0.3, -0.8), o + v(-2.6, -0.8, -0.3), o + v(-3.5, -1.0, 2.0), o + v(-3.0, -1.5, 5.2)];
    to_beak.extend((0..=16).map(|i| wrap(f64::from(i) / 16.0)));
    ops.extend(arm(cfg, &to_beak, 0.95, |p| l.p(0.0, -7.2, -0.8) - p));
    // up to the tail of the fish, round it once and a half
    let (c, d) = tail;
    let turn = |t: f64| {
        let e = v(0.0, -1.0, 0.0).perp(d);
        let g = d.cross(e);
        let a = -0.6 + t * 1.25 * TAU;
        c + d * (0.1 - 0.95 * t) + (e * a.cos() + g * a.sin()) * (0.92 + 0.12 * t)
    };
    let mut to_fish = vec![o + v(1.0, -0.5, -0.8), o + v(2.8, -1.3, -0.4), o + v(4.4, -1.8, 1.6), o + v(4.9, -1.8, 4.4)];
    to_fish.extend((0..=12).map(|i| turn(f64::from(i) / 12.0)));
    ops.extend(arm(cfg, &to_fish, 0.95, |p| c - p));
    // the others hold on to rock and sea floor, tips curled
    let low: [&[(f64, f64, f64)]; 6] = [
        &[(-1.0, -0.9, -0.6), (-2.4, -1.8, -1.1), (-3.6, -0.8, -1.2), (-4.3, 0.7, -1.2), (-3.6, 1.7, -1.1), (-2.8, 1.2, -0.9)],
        &[(-0.2, -1.2, -0.7), (-0.8, -2.8, -1.3), (0.8, -3.6, -1.3), (2.2, -3.2, -1.2), (2.2, -2.3, -1.0), (1.4, -2.2, -0.7)],
        &[(1.0, -0.8, -0.6), (3.0, -1.5, -1.2), (5.0, -2.6, -1.2), (6.7, -3.0, -1.2), (7.6, -2.0, -1.0), (6.9, -1.3, -0.6)],
        &[(1.2, 0.2, -0.3), (2.9, 0.8, 0.1), (4.4, 2.6, 0.9), (4.9, 4.0, 1.9), (4.2, 4.7, 2.4)],
        &[(-1.2, 0.3, -0.3), (-2.6, 1.4, 0.2), (-3.2, 3.4, 0.2), (-3.4, 5.4, -0.1), (-4.4, 6.0, -0.3)],
        &[(0.5, 1.0, -0.2), (1.6, 2.8, 0.9), (1.4, 4.2, 1.9), (0.2, 4.9, 1.7)],
    ];
    for path in low {
        let pts: Vec<V3> = path.iter().map(|&(x, y, z)| o + v(x, y, z)).collect();
        ops.extend(arm(cfg, &pts, 0.95, |p| v(p[0] - o[0], p[1] - o[1], 0.0) * 0.6 - UP * 0.4));
    }
    f.apply_ops(&ops);
    let mut ops: Vec<Op> = Vec::new();
    // warts, largest on the mantle
    let mut rng = Rng::new(SEED + 22);
    for (p, n) in scatter(f, cfg.pick(0.8, 1.1), &mut rng, |p| {
        let q = k.local(p);
        q[2] > 1.2 && (p - o).len() < 5.6 && q[0].abs() < 2.4 && (q[1] > 0.4 || q[0].abs() < 0.5)
    }) {
        ops.push(add(Sphere(p, rng.uniform(0.24, 0.42)), 0.1));
        ops.push(add(Cone(p, p + n * 0.25, 0.28, 0.2), 0.1));
    }
    // eyes on their humps, glaring at the thief under slanted lids, with slit pupils
    for x in SIDES {
        let e = k.p(x * 1.05, -1.0, 1.35);
        let out = (k.dir(x * 0.5, -0.85, 0.0) + UP * 0.35).unit();
        let across = UP.cross(out).unit(); // to its left
        let top = out.cross(across);
        ops.push(add(Sphere(e, 0.95), 0.35));
        ops.push(sub(Sphere(e + out * 0.85, 0.7), 0.08));
        ops.push(add(Sphere(e + out * 0.45, 0.66), 0.03));
        if !cfg.fdm {
            ops.push(sub(Cone(e + out * 1.14 - across * 0.3, e + out * 1.14 + across * 0.3, 0.15, 0.15), 0.02));
        }
        let (inner, outer) = (e + out * 0.72 + top * 0.3 - across * 0.72 * x, e + out * 0.66 + top * 0.62 + across * 0.7 * x);
        ops.push(add(tapered(&[inner, inner.lerp(outer, 0.5) + (out + top) * 0.14, outer], &[0.28, 0.34, 0.28], 6), 0.12));
    }
    f.apply_ops(&ops);
}

/// The sea stack: slabs of layered stone.
fn stack(rock: &mut Field) {
    let n = Arc::new([Noise3::new(2.6, SEED), Noise3::new(0.9, SEED + 1), Noise3::new(0.4, SEED + 2)]);
    let rough = move |p: V3| {
        let z = p[2] + 0.16 * p[0] + 0.5 * n[0].at(p);
        let bed = (z / 1.15 - (z / 1.15).floor() - 0.5).abs() * 2.0; // 1 at the seams between beds
        0.3 * n[0].at(p) + 0.14 * n[1].at(p) + 0.05 * n[2].at(p) + 0.24 * smoothstep(0.3, 1.0, bed)
    };
    let mut ops = Vec::new();
    for (c, e, r) in [
        ((1.2, 3.6, 1.4), (6.4, 5.4, 2.4), (3.0, -5.0, 14.0)),
        ((-2.4, 2.2, 2.4), (4.0, 4.3, 2.0), (-6.0, 6.0, -20.0)),
        ((3.0, 2.6, 3.2), (3.4, 3.4, 1.7), (4.0, -4.0, 32.0)),
        ((1.0, 7.0, 0.8), (4.6, 3.4, 1.7), (-4.0, 0.0, 6.0)),
        ((6.6, -0.6, 0.6), (2.6, 2.6, 1.5), (0.0, 9.0, 40.0)),
        ((-7.0, 0.8, 0.3), (2.4, 2.4, 1.3), (0.0, -8.0, 15.0)),
    ] {
        let (c, e) = (above(c.0, c.1, c.2), v(e.0, e.1, e.2));
        ops.push(add(Displace(Cuboid(c, e, 0.7, rot(r.0, r.1, r.2)), rough.clone(), 0.75), 0.25));
    }
    rock.apply_ops(&ops);
    let edge = Noise3::new(1.6, SEED + 3);
    let r_top = base_dims(DIAM).2;
    rock.map(|p, d| d.max(p[0].hypot(p[1]) - r_top + 0.5 + 0.3 * edge.at(p)));
    rock.map(|_, d| d.clamp(-3.0, 3.0));
    rock.blur(0.17 / rock.h); // closes the hairline cracks between beds
}

/// The sea round the stack, with what lives on the rocks.
fn shore(cfg: &Cfg, f: &mut Field, rock: &Field) {
    let r_top = base_dims(DIAM).2;
    let (swell, chop) = (Noise2::new(3.2, SEED + 5), Noise2::new(1.1, SEED + 6));
    let sea = {
        let near = Field { lo: rock.lo, h: rock.h, n: rock.n, d: rock.d.clone() };
        move |p: V3| {
            let [x, y, z] = p.0;
            let d = near.sample(v(x, y, H + 0.5)).max(0.0);
            // waves run against the rock and pile up there in foam
            let away = (x - 0.4).hypot(y - 3.0) - 6.0;
            let wave = (TAU * away / 2.1 + 0.9 * swell.at(x, y)).cos();
            let mut top = 0.72 + 0.25 * swell.at(x, y) + 0.36 * wave + 0.16 * chop.at(x, y);
            top += 0.4 * smoothstep(0.8, 0.0, d);
            top *= smoothstep(r_top, r_top - 1.0, x.hypot(y));
            0.75 * (z - H - top)
        }
    };
    f.add(Func(sea, above(-r_top, -r_top, -0.7), above(r_top, r_top, 2.0)), 0.0);
    let mut rng = Rng::new(SEED + 9);
    let mut ops: Vec<Op> = Vec::new();
    // foam: beads of water along the foot of the rock
    for (p, _) in scatter(rock, cfg.pick(0.62, 0.95), &mut rng, |p| p[2] > H + 0.55 && p[2] < H + 1.15 && p[0].hypot(p[1]) < r_top - 0.7) {
        ops.push(add(Sphere(p, cfg.pick(0.34, 0.45) * rng.uniform(0.8, 1.35)), 0.2));
    }
    // barnacles in patches, mussels in the seams
    let patches = Noise3::new(2.2, SEED + 7);
    let clear = |p: V3| SIDES.iter().all(|&x| (p - leg_joints(rock, x)[3]).len() > 2.9);
    let spots = scatter(rock, cfg.pick(0.95, 1.35), &mut rng, |p| p[2] > H + 1.2 && p[2] < H + 4.0 && patches.at(p) > 0.3 && clear(p));
    for (p, n) in spots {
        let s = rng.uniform(0.75, 1.15) * cfg.pick(1.0, 1.25);
        ops.push(add(Cone(p - n * 0.2, p + n * 0.42 * s, 0.6 * s, 0.42 * s), 0.15));
        if !cfg.fdm {
            ops.push(sub(Sphere(p + n * 0.78 * s, 0.24 * s), 0.05));
        }
    }
    let spots = scatter(rock, cfg.pick(1.0, 1.4), &mut rng, |p| p[2] > H + 0.9 && p[2] < H + 3.2 && patches.at(p) < -0.36 && clear(p));
    for (p, n) in spots {
        let d = (UP + v(rng.uniform(-0.7, 0.7), rng.uniform(-0.7, 0.7), 0.0)).perp(n);
        ops.push(add(Ellipsoid(p + n * 0.12, v(0.45, 0.85, 0.42), facing(d, n)), 0.15));
        if !cfg.fdm {
            ops.push(sub(Cone(p + n * 0.6 - d * 0.6, p + n * 0.6 + d * 0.6, 0.09, 0.09), 0.02));
        }
    }
    f.apply_ops(&ops);

    // starfish clinging to the front of the stack
    let from = above(3.4, 1.4, 2.4);
    if let Some(c) = rock.surface_point(from, v(0.25, -1.0, 0.1).unit(), 8.0) {
        let n = rock.normal(c);
        let (a, b) = (UP.perp(n), n.cross(UP.perp(n)));
        let mut star = vec![add(Ellipsoid(c, v(0.8, 0.8, 0.55), facing(a, n)), 0.1)];
        for k in 0..5 {
            let t = TAU * (f64::from(k) + 0.12) / 5.0;
            let d = a * t.cos() + b * t.sin();
            let on = |r: f64| {
                let p = c + d * r;
                p - rock.normal(p) * (rock.sample(p) - 0.12)
            };
            star.push(add(tapered(&[on(0.2), on(1.1), on(2.0)], &[0.6, 0.48, 0.32], 6), 0.15));
            for i in 1..5 {
                let p = on(0.42 * f64::from(i));
                star.push(add(Sphere(p + rock.normal(p) * (0.56 - 0.07 * f64::from(i)), 0.17), 0.05));
            }
        }
        f.apply_ops(&star);
    }
    crab(cfg, f);
}

/// A shore crab in the surf, claws up.
fn crab(cfg: &Cfg, f: &mut Field) {
    let leg = cfg.pick(0.34, 0.55);
    let k = Local::new(above(5.2, -6.2, 1.7), rot(-10.0, 0.0, 38.0), 1.0);
    let mut ops = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.55, 1.15, 0.72]), 0.0),
        add(k.cone([0.0, 0.1, -0.3], [0.0, 0.1, -1.6], 0.95, 1.1), 0.2),
    ];
    for x in SIDES {
        ops.push(add(k.cone([x * 0.42, -0.95, 0.2], [x * 0.46, -1.15, 0.85], leg, leg), 0.06));
        ops.push(add(k.sphere([x * 0.46, -1.15, 0.92], leg + 0.04), 0.03));
        for i in 0..3 {
            let y = -0.35 + 0.55 * f64::from(i);
            ops.push(add(k.vine(&[[x * 1.1, y, 0.0], [x * 2.1, y * 1.5 + 0.1, 0.35], [x * 2.7, y * 1.9 + 0.2, -0.9]], &[leg; 3]), 0.06));
        }
        let up = if x > 0.0 { 0.7 } else { 0.0 };
        ops.push(add(k.vine(&[[x * 1.0, -0.7, 0.0], [x * 1.9, -1.3, 0.4], [x * 1.7, -1.9, 1.2 + up]], &[leg + 0.06; 3]), 0.08));
        let c = [x * 1.6, -1.95, 1.7 + up];
        ops.push(add(k.ell(c, [0.55, cfg.pick(0.45, 0.6), 0.72]), 0.1));
        for s in SIDES {
            ops.push(add(k.vine(&[[c[0] + s * 0.25, c[1], c[2] + 0.35], [c[0] + s * 0.66, c[1] - 0.05, c[2] + 0.9], [c[0] + s * 0.6, c[1] - 0.1, c[2] + 1.5]], &[leg, leg, cfg.pick(0.28, 0.52)]), 0.05));
        }
        ops.push(sub(k.ell([x * 0.5, 0.1, 0.78], [0.12, 0.6, 0.12]), 0.05));
    }
    f.add(Ring(above(5.2, -6.2, 0.85), UP, 2.0, 0.24), 0.2);
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = DIAM / 2.0;
    let h = cfg.vox(cfg.pick(0.09, 0.1));
    let new = |top: f64| Field::new(above(-r, -r, -0.7), above(r, r, top), h);
    let mut rock = new(8.0);
    stack(&mut rock);
    let mut f = new(29.0);
    let top = pteranodon(cfg, &mut f, &rock);
    let mut prey = new(29.0);
    let tail = fish(cfg, &mut prey);
    octopus(cfg, &mut prey, tail);
    let mut scene = rock;
    let bare = Field { lo: scene.lo, h: scene.h, n: scene.n, d: scene.d.clone() };
    shore(cfg, &mut scene, &bare);
    // melt the hairline gaps where parts only just touch, most of all between the shells on the rock
    for (g, sigma) in [(&mut scene, cfg.pick(0.075, 0.12)), (&mut prey, cfg.pick(0.04, 0.1)), (&mut f, cfg.pick(0.035, 0.1))] {
        g.map(|_, d| d.clamp(-2.0, 2.0));
        g.blur(sigma / g.h);
    }
    // the grids share x, y and the floor; the scene's is lower
    let (nz, low) = (f.n[2], scene.n[2]);
    f.d.iter_mut().zip(&prey.d).for_each(|(a, b)| *a = a.min(*b));
    for (a, b) in f.d.chunks_mut(nz).zip(scene.d.chunks(low)) {
        a.iter_mut().zip(b).for_each(|(a, b)| *a = a.min(*b));
    }
    trim(&mut f, DIAM);
    f.fill_voids();
    let mut built: Built = one_body(&[bevel_base(DIAM, cfg), f.to_solid()?.simplify(0.006)])?.into();
    built.info.push(("top", top));
    Ok(built)
}
