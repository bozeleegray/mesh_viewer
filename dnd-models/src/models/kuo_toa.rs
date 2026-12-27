//! Kuo-toa, Medium, 25 mm base: a fish-folk zealot with the god it has made. The god is a driftwood post with an
//! upturned cooking pot for a head, scallop shells for eyes and crab claws for arms; the kuo-toa lays a webbed hand on
//! its crown and keeps the other on a barbed bone spear. Candles, coins and a fish lie before the idol. Base: wet rock.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::membrane::Sheet;
use crate::kits::undead::{flat, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1062;
/// Where the kuo-toa stands.
const BODY: V3 = v(-2.7, 0.9, 0.0);
/// Foot of the idol's post.
const IDOL: V3 = v(5.6, -0.9, 0.0);
/// Spear: butt and tip.
const SPEAR: (V3, V3) = (v(-8.6, -4.0, -0.4), v(-7.5, -2.2, 26.6));

/// Scaly skin swept along a curve with an oval section.
struct Swept {
    p: Vec<V3>,
    s: Vec<f64>,
    /// Half width and half depth at each point.
    r: Vec<(f64, f64)>,
    /// The way the belly faces.
    front: V3,
    /// Scale length, scales round the section, half angle of the belly plates (0: none), relief.
    scale: (f64, f64, f64, f64),
}

impl Swept {
    fn new(joints: &[V3], r: &[(f64, f64)], front: V3, scale: (f64, f64, f64, f64)) -> Swept {
        assert_eq!(joints.len(), r.len());
        let p = spline(joints, 6);
        let mut s = vec![0.0];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + (w[1] - w[0]).len());
        }
        let knots: Vec<f64> = (0..r.len()).map(|i| i as f64 * 6.0).collect();
        let (a, b): (Vec<f64>, Vec<f64>) = r.iter().copied().unzip();
        let r = (0..p.len()).map(|i| (interp(i as f64, &knots, &a), interp(i as f64, &knots, &b))).collect();
        Swept { p, s, r, front, scale }
    }

    /// Point of the surface seen from the axis at height z, phi radians from the front to its left, pushed out by `off`.
    fn on(&self, z: f64, phi: f64, off: f64) -> V3 {
        let i = self.p.partition_point(|q| q[2] < z).clamp(1, self.p.len() - 1);
        let (a, b) = (self.p[i - 1], self.p[i]);
        let c = a + (b - a) * ((z - a[2]) / (b[2] - a[2])).clamp(0.0, 1.0);
        let d = flat(phi - PI / 2.0);
        let mut t = 0.0;
        while self.at(c + d * t) < 0.0 {
            t += 0.03;
        }
        c + d * (t + off)
    }
}

impl Prim for Swept {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r.iter().fold(0.0f64, |m, r| m.max(r.0).max(r.1)) + self.scale.3);
        let lo = self.p.iter().fold(V3::splat(1e9), |m, p| m.min(*p));
        let hi = self.p.iter().fold(V3::splat(-1e9), |m, p| m.max(*p));
        (lo - r, hi + r)
    }
    fn at(&self, w: V3) -> f64 {
        let (mut best, mut at) = (f64::INFINITY, (0, 0.0));
        for i in 0..self.p.len() - 1 {
            let (d, q) = (self.p[i + 1] - self.p[i], w - self.p[i]);
            let u = (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = q - d * u;
            if e.dot(e) < best {
                best = e.dot(e);
                at = (i, u);
            }
        }
        let (i, u) = at;
        let mix = |a: f64, b: f64| a + (b - a) * u;
        let m = basis(self.p[i + 1] - self.p[i], self.front); // side, front, axis
        let q = m.inv(w - self.p[i] - (self.p[i + 1] - self.p[i]) * u);
        let (rw, rd) = (mix(self.r[i].0, self.r[i + 1].0), mix(self.r[i].1, self.r[i + 1].1));
        let rad = v(rw, rd, rw.min(rd));
        let k = q.zip(rad, |a, r| a / r);
        let n = k.len();
        let d = if n < 1e-3 { -rw.min(rd) } else { n * (n - 1.0) / k.zip(rad, |a, r| a / r).len() };
        if d.abs() > 0.8 {
            return d;
        }
        let (len, count, plates, amp) = self.scale;
        let (s, phi) = (mix(self.s[i], self.s[i + 1]), q[0].atan2(q[1]));
        let (a, b) = (s / len, phi / TAU * count);
        let cell = |o: f64| {
            let (x, y) = (a + o - (a + o).round(), b + o - (b + o).round());
            (1.0 - ((x * 1.9).powi(2) + (y * 1.9).powi(2)).sqrt()).clamp(0.0, 0.45) / 0.45 * (0.75 + 0.5 * x)
        };
        let belly = ((plates - phi.abs()) / 0.12).clamp(0.0, 1.0);
        let g = s / 1.25;
        let groove = (1.0 - ((g - g.round()).abs() * 1.25 / 0.2)).clamp(0.0, 1.0);
        d - amp * (cell(0.0).max(cell(0.5)) * (1.0 - belly) - 0.9 * groove * belly)
    }
}

/// Smooth curve through the points, its radius running from r0 to r1.
fn taper(p: &[V3], r0: f64, r1: f64) -> Tube {
    let q = spline(p, 6);
    let rs: Vec<f64> = linspace(r0, r1, q.len()).collect();
    Tube::new(&q, &rs, true)
}

/// A fin: rays from their roots to their tips, skin between them.
fn fin(cfg: &Cfg, rays: &[(V3, V3)], scallop: f64, k: f64) -> Vec<Op> {
    let line = |r: &(V3, V3)| [r.0, r.0 + (r.1 - r.0) * 0.5, r.1];
    let mut ops: Vec<Op> = rays.windows(2).map(|w| add(Sheet::new(&line(&w[0]), &line(&w[1]), scallop, V3::splat(0.0), cfg.pick(0.38, 0.56)), k)).collect();
    ops.extend(rays.iter().map(|r| add(Cone(r.0, r.1, cfg.pick(0.52, 0.62), cfg.pick(0.38, 0.55)), 0.08)));
    ops
}

/// Webbed foot: heel, three toes with claws, skin between them. a: ankle, yaw: degrees outward.
fn foot(cfg: &Cfg, a: V3, yaw: f64) -> Vec<Op> {
    let m = rot(0.0, 0.0, yaw);
    let g = 0.55;
    let c = v(a[0], a[1], 0.0) + UP * g;
    let mut ops = vec![add(Ellipsoid(c + m * v(0.0, 0.3, 0.1), v(0.85, 1.05, 0.7), m), 0.4)];
    let tips = [v(-1.75, -3.1, 0.0), v(0.0, -3.9, 0.0), v(1.75, -3.1, 0.0)].map(|p| c + m * p);
    let rays = tips.map(|t| spline(&[c + m * v(0.0, -0.3, 0.35), c + (t - c) * 0.55 + UP * 0.28, t - UP * 0.05], 4));
    for w in rays.windows(2) {
        ops.push(add(Sheet::new(&w[0], &w[1], 0.25, -UP * 0.2, cfg.pick(0.36, 0.56)), 0.1));
    }
    for r in &rays {
        let rs: Vec<f64> = linspace(0.68, 0.46, r.len()).collect();
        ops.push(add(Tube::new(r, &rs, true), 0.12));
        ops.push(add(Sphere(r[4], 0.68), 0.12)); // toe joint
        let (t, d) = (r[r.len() - 1], (r[r.len() - 1] - c).unit());
        ops.push(add(Cone(t + UP * 0.1, t + d * 0.75 - UP * 0.15, 0.36, cfg.tip(0.18)), 0.05)); // claw
    }
    ops
}

/// The head. c: its middle, m: left, back, up.
fn head(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, a: f64, b: f64, d: f64, tilt: f64| Ellipsoid(p(x, y, z), v(a, b, d), m * rot(tilt, 0.0, 0.0));
    // the skull carries smaller scales, fading out toward the face
    let n = cfg.pick(1.0, 0.7);
    let scales = move |w: V3| {
        let q = m.inv(w - c);
        let (lon, lat) = (q[0].atan2(q[2]) * 2.9 * n, q[1] * 1.15 * n);
        let cell = |o: f64| {
            let (x, y) = (lat + o - (lat + o).round(), lon + o - (lon + o).round());
            (1.0 - 1.9 * x.hypot(y)).clamp(0.0, 0.45) / 0.45 * (0.75 + 0.5 * x)
        };
        -0.15 * cell(0.0).max(cell(0.5)) * ((q[1] + 0.3) / 1.2).clamp(0.0, 1.0)
    };
    let mut ops = vec![
        add(Displace(e(0.0, 0.7, 0.2, 2.6, 2.9, 2.5, 0.0), scales, 0.16), 0.8),
        add(e(0.0, -1.7, 0.35, 2.05, 2.1, 1.45, 12.0), 0.8),  // snout
        add(e(0.0, -1.35, -1.75, 2.3, 2.5, 1.3, -8.0), 0.6), // heavy lower jaw, jutting out
    ];
    // the mouth: wide, the corners drawn down
    let gape = move |w: V3| {
        let q = m.inv(w - c);
        let mid = -0.72 - 0.13 * q[0] * q[0] + 0.05 * (q[1] + 3.0);
        ((q[2] - mid).abs() - 0.36 - 0.05 * (-q[1] - 1.0).max(0.0)).max(q[1] + 0.9).max(q[0].abs() - 2.5) * 0.85
    };
    let b = V3::splat(4.6);
    ops.push(sub(Func(gape, c - b, c + b), 0.12));
    ops.push(add(e(0.0, -1.0, -0.8, 1.7, 1.75, 0.9, 0.0), 0.05)); // the dark of the throat, closed off
    let lip = |wide: f64, z: f64, y: f64, r: f64| {
        let q: Vec<V3> = (0..=16)
            .map(|i| {
                let a = -1.35 + 2.7 * i as f64 / 16.0;
                let x = wide * a.sin();
                p(x, y - 2.25 * a.cos(), z - 0.13 * x * x)
            })
            .collect();
        Tube::new(&q, &vec![r; q.len()], true)
    };
    ops.push(add(lip(1.88, -0.22, -1.15, 0.29), 0.25));
    ops.push(add(lip(2.12, -1.32, -1.4, 0.33), 0.3));
    // needle teeth in the lower jaw
    for x in if cfg.fdm { &[-1.2, 0.0, 1.2][..] } else { &[-1.6, -0.95, -0.32, 0.32, 0.95, 1.6] } {
        let y = -1.25 - 2.25 * (1.0 - (x / 2.12f64).powi(2)).sqrt();
        ops.push(add(Cone(p(*x, y, -1.2 - 0.13 * x * x), p(*x, y + 0.05, -0.45 - 0.13 * x * x), cfg.pick(0.31, 0.5), cfg.pick(0.2, 0.42)), 0.04));
    }
    for sx in [-1.0, 1.0] {
        // bulging eyes set wide, each in a fleshy ring, with a slit pupil
        let o = p(sx * 2.0, -0.95, 1.35);
        let d = m * v(sx * 0.8, -0.58, 0.16).unit();
        ops.push(add(Sphere(o, 1.42), 0.35));
        ops.push(add(Ring(o + d * 0.55, d, 1.24, 0.3), 0.12));
        ops.push(add(Sphere(o + d * 0.22, 1.24), 0.03));
        ops.push(sub(Ellipsoid(o + d * 1.48, v(0.24, 0.62, 0.3), basis(d, m.0[2])), 0.04));
        ops.push(sub(Sphere(p(sx * 0.55, -3.45, 1.2), 0.2), 0.08)); // nostril
        // gill cover: a plate whose rear edge stands off, slits behind it
        for (i, y) in [0.75, 1.45, 2.15].into_iter().enumerate() {
            let i = i as f64;
            let slit = [p(sx * (2.72 - 0.12 * i), y, 0.1), p(sx * (2.68 - 0.13 * i), y + 0.35, -0.7), p(sx * (2.25 - 0.13 * i), y + 0.1, -1.6)];
            ops.push(sub(taper(&slit, 0.3, 0.26), 0.1));
        }
        // cheek fin
        let root = |z: f64| p(sx * 2.0, 1.9, z + 0.4);
        let rays = [(root(1.0), p(sx * 4.0, 3.1, 2.8)), (root(0.3), p(sx * 4.6, 3.4, 1.1)), (root(-0.5), p(sx * 4.2, 3.2, -0.8))];
        ops.extend(fin(cfg, &rays, 0.28, 0.12));
        // barbels
        let r = cfg.pick(0.34, 0.52);
        ops.push(add(taper(&[p(sx * 1.35, -3.0, -1.75), p(sx * 1.75, -3.4, -2.7), p(sx * 1.6, -3.0, -3.7), p(sx * 2.0, -3.1, -4.4)], r + 0.06, r), 0.12));
    }
    ops
}

/// Barbed bone spear, planted upright.
fn spear(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = SPEAR;
    let d = (b - a).unit();
    let at = |t: f64| a + d * t;
    let l = (b - a).len();
    let side = v(1.0, -0.25, 0.0).unit();
    let r = cfg.r_haft(0.55);
    let pts: Vec<V3> = (0..=10).map(|i| at((l - 5.0) * i as f64 / 10.0) + side * (0.09 * (i as f64 * 2.1).sin())).collect();
    let mut ops = vec![add(Tube::new(&pts, &vec![r; 11], true), 0.0)];
    let t = cfg.pick(0.85, 1.1);
    ops.push(add(FlatCone::new(at(l - 5.4), at(l - 3.0), 0.55, 0.95, t, side), 0.1));
    ops.push(add(FlatCone::new(at(l - 3.0), at(l), 0.95, cfg.pick(0.32, 0.5), t, side), 0.1));
    for (h, s) in [(2.9, 1.0), (4.1, 1.0), (3.4, -1.0), (4.6, -1.0)] {
        let c = at(l - h) + side * (s * 0.6);
        ops.push(add(Cone(c, c + side * (s * 1.05) - d * 0.95, 0.56, cfg.pick(0.32, 0.56)), 0.08)); // barb
    }
    for i in 0..4 {
        ops.push(add(Ring(at(l - 6.6 + 0.48 * i as f64), d, r + 0.08, cfg.pick(0.29, 0.4)), 0.04)); // lashing
    }
    // a scallop and a fish skull hang from it
    for (h, x, len) in [(6.7, 1.15, 1.0), (6.6, -1.1, 1.9)] {
        let c = at(l - h) + side * x;
        ops.push(add(Tube::new(&[at(l - h), c, c - UP * len], &[cfg.pick(0.3, 0.6); 3], true), 0.05));
        ops.push(add(Ellipsoid(c - UP * (len + 0.5), v(0.72, 0.42, 0.85), M3::ID), 0.08));
    }
    ops
}

/// A scallop shell: center, frame (its face looks along the third axis, the hinge is at -second), radius.
fn scallop(cfg: &Cfg, c: V3, m: M3, r: f64) -> Op {
    let ribs = cfg.pick(13.0, 9.0);
    let lift = cfg.pick(0.0, 0.25);
    let f = move |w: V3| {
        let q = m.inv(w - c);
        let (x, y) = (q[0], q[1] + r * 0.8);
        let (rad, a) = (x.hypot(y), x.atan2(y));
        let edge = r * 1.75 * (1.0 - 0.13 * a * a) + 0.05 * (a * ribs).cos();
        let dome = 0.5 * (1.0 - (rad / (r * 1.75) - 0.45).powi(2) * 1.9) + 0.1 * (a * ribs).cos() * (rad / r - 0.25).clamp(0.0, 1.0) + lift;
        ((rad - edge).max(a.abs() * rad - 1.05 * rad).max(q[2] - dome).max(-q[2] - 0.9)) * 0.75
    };
    let e = V3::splat(r * 1.5 + 0.6);
    add(Func(f, c - e, c + e), 0.04)
}

/// The god.
fn idol(cfg: &Cfg) -> Vec<Op> {
    let at = |x: f64, y: f64, z: f64| IDOL + v(x, y, z);
    let grain = Noise3::new(1.0, SEED + 1);
    let post = move |p: V3| {
        let (x, y) = (p[0] - IDOL[0], p[1] - IDOL[1]);
        let a = y.atan2(x);
        let g = grain.at(v(a.cos() * 2.2, a.sin() * 2.2, p[2] * 0.2));
        (x.hypot(y) - 1.35 + 0.03 * p[2] - 0.14 * g - 0.1 * (8.0 * a + 2.5 * g).sin()).max(p[2] - 9.0)
    };
    let mut ops = vec![add(Func(post, at(-1.8, -1.8, -0.4), at(1.8, 1.8, 9.0)), 0.0)];
    // cairn round its foot
    let mut rng = Rng::new(SEED + 2);
    for i in 0..9 {
        let a = TAU * i as f64 / 9.0 + rng.uniform(-0.12, 0.12);
        let r = rng.uniform(0.75, 1.1);
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(IDOL + flat(a) * 1.95 + UP * 0.45, v(r, r * 0.8, r * 0.72), 0.4 * r, m), 0.08));
    }
    // arms: a crooked branch lashed across, crab claws at its ends
    let y = -1.05;
    let arm = [at(-2.5, y - 0.1, 6.3), at(-1.0, y, 5.35), at(1.0, y, 5.45), at(2.9, y - 0.2, 6.7)];
    ops.push(add(taper(&arm, 0.55, 0.55), 0.05));
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(at(-0.85, y - 0.42, 5.4 - 0.8 * s), at(0.85, y - 0.42, 5.4 + 0.8 * s), 0.33, 0.33), 0.05));
        let c = if s < 0.0 { arm[0] } else { arm[3] };
        ops.push(add(Ellipsoid(c + v(s * 0.15, 0.0, 0.65), v(0.85, 0.62, 1.1), rot(0.0, s * 12.0, 0.0)), 0.12));
        ops.push(add(taper(&[c + v(s * 0.6, 0.0, 1.2), c + v(s * 0.95, -0.1, 2.1), c + v(s * 0.5, -0.15, 2.85)], 0.56, cfg.tip(0.32)), 0.1));
        ops.push(add(taper(&[c + v(-s * 0.35, 0.0, 1.3), c + v(-s * 0.55, -0.1, 2.0), c + v(-s * 0.2, -0.15, 2.5)], 0.46, cfg.tip(0.32)), 0.08));
    }
    // kelp skirt
    for i in 0..cfg.pick(11.0, 8.0) as usize {
        let a = TAU * i as f64 / cfg.pick(11.0, 8.0) + 0.2;
        let (o, l) = (flat(a), rng.uniform(2.2, 3.1));
        let s = flat(a + PI / 2.0) * 0.3;
        let b = IDOL + UP * 4.3;
        ops.push(add(taper(&[b + o * 1.2, b + o * 1.55 + s - UP * (l * 0.4), b + o * 1.6 - s - UP * (l * 0.75), b + o * 1.85 + s - UP * l], 0.46, cfg.pick(0.34, 0.52)), 0.06));
    }
    ops.push(add(Ring(IDOL + UP * 4.35, UP, 1.32, 0.38), 0.06));
    // the head: a dented cooking pot, upside down, its rim at the chin
    let brim = cfg.pick(7.7, 8.2);
    let pot = move |p: V3| {
        let q = p - IDOL;
        let r = q[0].hypot(q[1]);
        let bulge = 2.5 * (1.0 - ((q[2] - 9.2) / 2.75).powi(2)).max(0.05).sqrt();
        let prof = bulge.max(2.65 - 2.0 * (q[2] - brim).max(0.0));
        let dent = 0.35 * (1.0 - (q - v(1.7, -1.3, 10.6)).len() / 1.3).max(0.0);
        ((r - prof) * 0.8 + dent).max(q[2] - 11.45).max(7.2 - q[2])
    };
    ops.push(add(Func(pot, at(-2.8, -2.8, 7.1), at(2.8, 2.8, 11.6)), 0.0));
    let hollow = move |p: V3| {
        let r = (p[0] - IDOL[0]).hypot(p[1] - IDOL[1]);
        (r - 1.95).max(1.3 - r).max(p[2] - 7.75)
    };
    if !cfg.fdm {
        ops.push(sub(Func(hollow, at(-2.0, -2.0, 6.9), at(2.0, 2.0, 7.8)), 0.08)); // under the rim
    }
    for s in [-1.0, 1.0] {
        let m = basis(v(s * 0.42, -1.0, 0.1), UP);
        ops.push(scallop(cfg, at(s * 1.1, -2.3, 9.5), m, 0.95)); // eyes
        ops.push(add(Sphere(at(s * 1.25, -2.75, 9.55), 0.45), 0.04)); // pearls in them
        ops.push(add(Ring(at(s * 2.6, 0.0, 9.4), v(0.0, 1.0, 0.0), 0.72, cfg.pick(0.32, 0.46)), 0.08)); // pot lugs
    }
    // a grin scratched into the soot
    let grin: Vec<V3> = (0..=8).map(|i| { let a = -0.62 + 1.24 * i as f64 / 8.0; at(2.42 * a.sin(), -2.42 * a.cos(), 8.32 + 0.9 * a * a) }).collect();
    ops.push(sub(Tube::new(&grin, &[0.23; 9], true), 0.05));
    if !cfg.fdm {
        for g in &grin[1..8] {
            ops.push(sub(Cone(*g - UP * 0.32, *g + UP * 0.32, 0.12, 0.12), 0.03));
        }
    }
    ops
}

/// Offerings and rubble.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(SEED + 3);
    let mut ops = Vec::new();
    // a fish on a flat stone before the idol
    let c = v(4.6, -6.6, 0.0);
    let m = rot(0.0, 0.0, 14.0);
    ops.push(add(Cuboid(c + UP * 0.35, v(2.7, 1.45, 0.45), 0.25, m), 0.1));
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    ops.push(add(Ellipsoid(p(-0.3, 0.0, 1.05), v(1.75, 0.78, 0.55), m), 0.05));
    ops.push(add(FlatCone::new(p(1.1, 0.0, 1.05), p(2.2, 0.0, 1.1), 0.3, 0.85, cfg.pick(0.75, 1.0), m.0[1]), 0.12));
    ops.push(sub(Sphere(p(-1.35, -0.12, 1.55), 0.18), 0.04));
    ops.push(sub(Tube::new(&[p(-0.85, 0.55, 1.45), p(-0.7, 0.0, 1.72), p(-0.85, -0.55, 1.45)], &[0.13; 3], true), 0.04));
    ops.push(add(Cone(p(-0.4, 0.6, 1.1), p(0.5, 0.95, 1.1), 0.36, 0.3), 0.1)); // back fin
    // candles, guttering
    for (x, y, h) in [(8.6, -4.5, 2.5), (9.3, -2.9, 1.7), (1.0, -6.2, 2.0)] {
        let b = v(x, y, 0.0);
        ops.push(add(Ellipsoid(b + UP * 0.1, v(1.05, 1.0, 0.45), M3::ID), 0.1)); // melted wax
        ops.push(add(Cone(b, b + UP * h, 0.7, 0.62), 0.15));
        for i in 0..cfg.pick(4.0, 0.0) as usize {
            let o = flat(TAU * i as f64 / 4.0 + x) * 0.62;
            ops.push(add(Cone(b + o + UP * (h * 0.92), b + o * 1.08 + UP * (h * rng.uniform(0.3, 0.65)), 0.2, 0.26), 0.06)); // drips
        }
        ops.push(add(taper(&[b + UP * (h + 0.4), b + UP * (h + 0.95), b + v(0.12, 0.0, h + 1.8)], 0.46, cfg.pick(0.3, 0.53)), 0.08)); // flame
    }
    // coins
    for (x, y, t) in [(1.4, -8.6, 6.0), (2.3, -9.3, -8.0), (8.2, -6.9, 10.0), (-0.4, -8.4, 0.0)] {
        let m = rot(t, -t, 0.0);
        let c = v(x, y, 0.42);
        let coin = move |p: V3| {
            let q = m.inv(p - c);
            let r = q[0].hypot(q[1]);
            (r - 0.85).max(q[2] - if r < 0.45 { 0.14 } else { 0.26 }).max(-q[2] - 0.6)
        };
        ops.push(add(Func(coin, c - V3::splat(1.0), c + V3::splat(1.0)), 0.03));
    }
    // stones and barnacles
    for (x, y, r) in [(2.6, 5.6, 1.5), (4.6, 6.4, 1.0), (1.0, 7.3, 0.8), (7.6, 3.6, 0.9), (-8.6, 3.9, 1.1), (-9.3, 2.2, 0.7), (-4.7, -8.6, 0.8), (8.8, 1.6, 0.6)] {
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(v(x, y, 0.3 * r), v(r, r * 0.8, r * 0.75), 0.4 * r, m), 0.15));
    }
    for (x, y, z, r) in [(2.2, 5.2, 1.3, 0.6), (3.3, 5.7, 1.2, 0.5), (1.9, 6.3, 1.1, 0.45), (-8.4, 3.8, 1.0, 0.5), (4.7, 6.2, 0.95, 0.45)] {
        let c = v(x, y, z);
        ops.push(add(Cone(c - UP * 0.4, c + UP * 0.35, r * 1.3, r * 0.75), 0.06));
        if cfg.fdm {
            continue; // solid cones
        }
        ops.push(sub(Sphere(c + UP * (0.45 + r * 0.7), r * 0.72), 0.04));
    }
    // starfish
    let c = v(-1.6, -6.9, 0.45);
    for i in 0..5 {
        let d = flat(TAU * i as f64 / 5.0 + 0.4);
        ops.push(add(Cone(c + UP * 0.1, c + d * 1.45 - UP * 0.08, cfg.pick(0.5, 0.6), cfg.pick(0.33, 0.56)), 0.15));
    }
    ops
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let b = |x: f64, y: f64, z: f64| BODY + v(x, y, z);
    let amp = cfg.pick(0.17, 0.2);
    let len = cfg.pick(1.15, 1.6);
    let front = v(0.0, -1.0, 0.0);
    let trunk = Swept::new(
        &[b(0.0, 0.9, 5.7), b(0.0, 0.6, 7.0), b(0.0, -0.1, 9.2), b(0.0, 0.1, 11.6), b(0.0, 0.1, 13.4), b(0.1, -0.7, 15.0), b(0.2, -1.4, 16.4)],
        &[(1.9, 1.6), (2.65, 2.15), (3.0, 2.85), (2.95, 2.5), (2.9, 2.15), (2.3, 2.0), (2.1, 2.0)],
        front,
        (len, cfg.pick(18.0, 13.0), 0.8, amp),
    );
    // straps and belt follow the trunk; the points are taken before it moves into the list
    let strap: Vec<V3> = (0..=40).map(|i| { let a = TAU * i as f64 / 40.0; trunk.on(10.6 + 2.6 * (a + 0.75 * PI).cos(), a, 0.12) }).collect();
    let belt: Vec<V3> = (0..=40).map(|i| trunk.on(7.5, TAU * i as f64 / 40.0, 0.1)).collect();
    let shells: Vec<V3> = [-1.15, -0.62, 0.62, 1.15].iter().map(|a| trunk.on(7.3, *a, 0.65)).collect();
    let spine: Vec<V3> = [6.8, 8.6, 10.4, 12.2, 13.9].iter().map(|z| trunk.on(*z, PI, -0.3)).collect();
    let pouch = trunk.on(7.0, -PI * 0.55, 0.5);
    let mut ops = vec![add(trunk, 0.0)];

    // legs: bent, on long webbed feet
    for (sx, ankle, yaw) in [(-1.0, b(-3.1, 0.2, 1.3), -22.0), (1.0, b(2.5, 1.0, 1.3), 14.0)] {
        let (hip, knee) = (b(sx * 1.5, 0.7, 6.4), v(ankle[0] - sx * 0.05, ankle[1] - 2.2, 4.6));
        let q = [hip, (hip + knee) * 0.5 + v(sx * 0.35, 0.1, 0.25), knee, (knee + ankle) * 0.5 + v(0.0, 0.35, 0.0), ankle];
        let r = [(1.65, 1.75), (1.6, 1.65), (1.12, 1.15), (1.05, 1.15), (0.72, 0.78)];
        ops.push(add(Swept::new(&q, &r, v(0.0, -1.0, 0.3), (len * 0.9, cfg.pick(9.0, 7.0), 0.0, amp * 0.9)), 0.45));
        ops.push(add(Ellipsoid(knee + v(0.0, -0.55, 0.1), v(0.75, 0.6, 0.8), M3::ID), 0.3));
        ops.extend(foot(cfg, ankle, yaw));
        // fin on the calf
        let c = |t: f64| knee + (ankle - knee) * t + v(0.0, 0.75, 0.2);
        ops.extend(fin(cfg, &[(c(0.2), c(0.2) + v(sx * 0.3, 1.5, 1.1)), (c(0.5), c(0.5) + v(sx * 0.4, 1.8, 0.5)), (c(0.8), c(0.8) + v(sx * 0.2, 1.1, 0.0))], 0.25, 0.12));
    }

    // arms
    let (sa, sb) = SPEAR;
    let grip = sa + (sb - sa) * 0.44;
    let crown = IDOL + v(-0.4, 0.45, 11.75);
    let arms = [
        [b(-2.6, 0.1, 13.2), b(-4.7, 0.9, 10.2), grip + v(0.75, 0.95, -0.15)],
        [b(2.6, 0.1, 13.2), b(4.7, 0.5, 11.0), crown + v(-0.75, 0.25, 0.35)],
    ];
    for (i, [sh, el, wr]) in arms.into_iter().enumerate() {
        let sx = if i == 0 { -1.0 } else { 1.0 };
        let q = [sh, (sh + el) * 0.5 + v(sx * 0.15, 0.0, 0.1), el, (el + wr) * 0.5, wr];
        let r = [(1.35, 1.35), (1.1, 1.1), (0.88, 0.88), (0.92, 0.88), (0.64, 0.64)];
        ops.push(add(Swept::new(&q, &r, v(0.0, -1.0, 0.2), (len * 0.85, cfg.pick(7.0, 5.0), 0.0, amp * 0.85)), 0.4));
        // elbow fin
        let c = |t: f64| el + (wr - el) * t + v(0.0, 0.5, -0.1);
        let out = v(sx * 0.5, 1.0, -0.15).unit();
        ops.extend(fin(cfg, &[(c(0.0), c(0.0) + out * 2.3 + UP * 0.5), (c(0.25), c(0.25) + out * 2.1), (c(0.5), c(0.5) + out * 1.3)], 0.25, 0.12));
    }
    // hand on the spear
    let d = (sb - sa).unit();
    let m = basis(d, v(0.6, 0.8, 0.0)); // second axis: toward the palm
    ops.push(add(Ellipsoid(grip + m.0[1] * 0.85, v(0.95, 0.7, 1.3), m), 0.3));
    for i in 0..4 {
        let c = grip + d * (0.95 - 0.68 * i as f64);
        let arc: Vec<V3> = (0..=8).map(|j| { let a = PI * (0.5 - 1.3 * j as f64 / 8.0); c + (m.0[0] * a.cos() + m.0[1] * a.sin()) * 0.92 - d * (0.03 * j as f64) }).collect();
        if i < 3 {
            ops.push(add(Tube::new(&arc, &[0.42, 0.42, 0.42, 0.41, 0.4, 0.39, 0.38, 0.37, 0.35].map(|r: f64| cfg.fdm_min(r, 0.54)), true), 0.06));
        } else {
            let arc: Vec<V3> = (0..=5).map(|j| { let a = PI * (0.5 + 0.8 * j as f64 / 5.0); grip + d * (0.55 + 0.08 * j as f64) + (m.0[0] * a.cos() + m.0[1] * a.sin()) * 0.95 }).collect();
            ops.push(add(Tube::new(&arc, &[0.48, 0.46, 0.44, 0.42, 0.4, 0.37], true), 0.06)); // thumb
        }
    }
    // hand on the idol's crown, fingers spread down over the pot
    ops.push(add(Ellipsoid(crown + v(-0.1, 0.0, 0.15), v(1.05, 0.95, 0.55), rot(0.0, 8.0, 0.0)), 0.25));
    let rays: Vec<Vec<V3>> = [(-1.75, 1.0), (-1.05, 1.12), (-0.35, 1.15), (0.4, 1.0)]
        .iter()
        .map(|(a, l)| { let o = flat(*a); spline(&[crown + o * 0.4 + UP * 0.2, crown + o * (1.15 * l) + UP * 0.1, crown + o * (1.75 * l) - UP * 0.25, crown + o * (2.15 * l) - UP * 0.85], 4) })
        .collect();
    for w in rays.windows(2) {
        let n = 9;
        ops.push(add(Sheet::new(&w[0][..n], &w[1][..n], 0.3, V3::splat(0.0), cfg.pick(0.34, 0.5)), 0.08));
    }
    for r in &rays {
        let rs: Vec<f64> = linspace(cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.54), r.len()).collect();
        ops.push(add(Tube::new(r, &rs, true), 0.08));
    }

    // harness, belt, pouch, loincloth
    let rope = |q: &[V3], r: f64| Tube::new(q, &vec![r; q.len()], true);
    ops.push(add(rope(&strap, cfg.pick(0.42, 0.6)), 0.06));
    ops.push(add(rope(&belt, cfg.pick(0.46, 0.58)), 0.06));
    ops.push(add(Ellipsoid(pouch, v(0.7, 1.0, 1.1), M3::ID), 0.12));
    let cfg = *cfg;
    let front_y = belt[0][1];
    let back_y = belt[20][1];
    for (y0, sy, bottom) in [(front_y, -1.0, 2.7), (back_y, 1.0, 3.2)] {
        let cloth = move |p: V3| {
            let (x, t) = (p[0] - BODY[0], (7.6 - p[2]) / 4.5);
            let y = y0 + sy * (0.1 + 0.25 * t) + (cfg.pick(0.08, 0.05) + 0.13 * t) * (x * 3.9 + 0.4).sin();
            let hem = bottom + 0.3 * (x * 2.9 + sy).sin();
            ((p[1] - y).abs() - cfg.pick(0.47, 0.66)).max(x.abs() - 1.45 - 0.25 * t).max(hem - p[2]).max(p[2] - 7.5) * 0.8
        };
        ops.push(add(Func(cloth, v(BODY[0] - 2.0, y0 - 1.2, 2.2), v(BODY[0] + 2.0, y0 + 1.2, 7.6)), 0.25));
    }
    for c in &shells {
        // cowries, each with its slit
        let o = v(c[0] - BODY[0], c[1] - BODY[1] - 0.3, 0.0).unit();
        ops.push(add(Ellipsoid(*c - UP * 0.35, v(0.62, 0.95, cfg.pick(0.6, 0.75)), basis(o, UP)), 0.05));
        if !cfg.fdm {
            ops.push(sub(Cone(*c + o * 0.62 + UP * 0.15, *c + o * 0.62 - UP * 0.85, 0.15, 0.15), 0.04));
        }
    }

    // head, then the crest from the brow down the back
    let hc = b(0.35, -1.9, 17.6);
    let hm = rot(4.0, 0.0, 20.0);
    ops.extend(head(&cfg, hc, hm));
    let h = |y: f64, z: f64| hc + hm * v(0.0, y, z);
    let mut rays = vec![(h(-1.2, 1.7), h(-0.7, 3.5)), (h(0.0, 2.2), h(1.1, 5.0)), (h(1.3, 2.2), h(3.1, 5.2)), (h(2.4, 1.5), h(4.8, 3.9))];
    for (i, s) in spine.iter().rev().enumerate() {
        let l = [2.5, 2.3, 2.0, 1.6, 1.1][i];
        rays.push((*s, *s + v(0.0, 1.0, 0.55).unit() * (l + 0.3)));
    }
    ops.extend(fin(&cfg, &rays, 0.25, 0.12));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut ops = ground(cfg);
    ops.extend(idol(cfg));
    ops.extend(spear(cfg));
    ops.extend(body(cfg));
    let mut f = Field::from_ops(&ops, cfg.vox(0.1), 0.6);
    f.map(|p, d| d.max(-0.6 - p[2]).max(if p[2] < 3.0 { p[0].hypot(p[1]) - r_top } else { -9.0 }));
    f.fill_voids();
    let s = f.to_solid()?;
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?.translate(0.0, 0.0, -h);
    let mut parts = Manifold::batch_union(&[base, s]).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 0.5 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
    }
    Ok(parts.swap_remove(0).translate(0.0, 0.0, h).into())
}
