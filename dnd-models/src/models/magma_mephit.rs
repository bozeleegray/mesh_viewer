//! Magma Mephit, Small, 25 mm base: the glutton among the mephits. It squats on a blacksmith's anvil with a sword
//! between its teeth and pulls the red-hot blade out like taffy; the end droops into the quench bucket. A shield with a
//! hole melted through it leans on the stump, and a fire newt gnaws a horseshoe on the smithy floor.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::mephit::{bones, claw, wing};
use crate::kits::undead::{spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 2003;

/// Stump: center, radius, height over the base. The anvil stands on it.
const STUMP: (f64, f64, f64, f64) = (0.0, 1.0, 4.1, 3.3);
/// Face of the anvil: height over the base, half width.
const FACE: (f64, f64) = (7.7, 1.9);
/// Quench bucket: center, height of its rim over the base.
const BUCKET: (f64, f64, f64) = (7.3, -4.9, 3.9);

/// Repeatable value from 0 to 1 for a cell.
fn chance(i: f64, j: f64, k: f64) -> f64 {
    ((i * 12.9898 + j * 78.233 + k * 37.719 + 3.1).sin() * 43758.5453).rem_euclid(1.0)
}

/// Slabs of cooled rock on a surface: points spread over it, and the distance to the border between the two nearest.
struct Slabs {
    cell: f64,
    at: HashMap<[i32; 3], Vec<V3>>,
}

impl Slabs {
    fn key(p: V3, cell: f64) -> [i32; 3] {
        [0, 1, 2].map(|i| (p[i] / cell).floor() as i32)
    }
    fn near(&self, p: V3) -> impl Iterator<Item = V3> + '_ {
        let k = Slabs::key(p, self.cell);
        (0..27).filter_map(move |n| self.at.get(&[k[0] + n % 3 - 1, k[1] + n / 3 % 3 - 1, k[2] + n / 9 - 1])).flatten().copied()
    }
    /// `nodes` lie at the surface; the points keep 0.8 cells apart.
    fn new(nodes: &[V3], cell: f64, seed: u64) -> Slabs {
        let mut s = Slabs { cell, at: HashMap::new() };
        let mut g = Rng::new(seed);
        for _ in 0..30_000 {
            let p = nodes[g.integers(0, nodes.len() as i64) as usize];
            if s.near(p).all(|q| (p - q).len() > 0.8 * cell) {
                s.at.entry(Slabs::key(p, cell)).or_default().push(p);
            }
        }
        s
    }
    fn border(&self, p: V3) -> f64 {
        let (mut a, mut b) = ((9.0f64, p), (9.0f64, p));
        for q in self.near(p) {
            let d = (p - q).len();
            if d < a.0 {
                (a, b) = ((d, q), a);
            } else if d < b.0 {
                b = (d, q);
            }
        }
        if b.0 > 8.0 { 1.0 } else { (b.0 * b.0 - a.0 * a.0) / (2.0 * (a.1 - b.1).len()) }
    }
}

// ---------------------------------------------------------------- the smithy

/// Flagstones with sunk joints.
fn floor(h: f64, r_top: f64, cfg: &Cfg) -> Op {
    let (gap, deep) = (cfg.pick(0.12, 0.2), cfg.pick(0.32, 0.28));
    let nz = Noise3::new(1.1, SEED + 1);
    let at = move |p: V3| {
        let row = ((p[1] + 0.7) / 3.1).floor();
        let y = (p[1] + 0.7) / 3.1 - row;
        let x = p[0] / 4.1 + 0.45 * row + 0.2 * chance(row, 1.0, 0.0);
        let col = x.floor();
        let e = ((x - col).min(1.0 - x + col) * 4.1).min(y.min(1.0 - y) * 3.1);
        let top = 0.45 + 0.16 * (chance(row, col, 2.0) - 0.5) - deep * smoothstep(gap + 0.2, gap, e) + 0.07 * nz.at(p);
        smax((p[2] - h - top) * 0.85, p[0].hypot(p[1]) - r_top + 0.2, 0.2)
    };
    let e = v(r_top, r_top, 0.0);
    add(Func(at, -e + UP * (h - 0.6), e + UP * (h + 1.0)), 0.0)
}

fn stump(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(STUMP.0, STUMP.1, h);
    let deep = cfg.pick(0.2, 0.14);
    let at = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let flare = 0.7 * smoothstep(1.8, 0.0, q[2]) * (0.6 + 0.4 * (5.0 * a + 0.6).cos());
        let bark = deep * (1.0 - (13.0 * a + 0.9 * (q[2] * 1.3 + 2.0 * a).sin()).sin().abs());
        let rings = 0.09 * smoothstep(0.5, 0.95, (r * 7.5 + 0.8 * (3.0 * a).sin()).sin());
        smax((r - STUMP.2 - flare + bark) * 0.8, q[2] - STUMP.3 + rings, 0.25)
    };
    let e = v(5.3, 5.3, 0.0);
    o.push(add(Func(at, c - e, c + e + UP * (STUMP.3 + 0.3)), 0.12));
    // iron hoop with a rivet
    o.push(add(Ring(c + UP * (STUMP.3 - 0.75), UP, STUMP.2 + 0.02, 0.36), 0.05));
    o.push(add(Sphere(c + v(-1.2, -STUMP.2 - 0.18, STUMP.3 - 0.75), cfg.pick(0.4, 0.58)), 0.03));
}

fn anvil(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(0.0, STUMP.1, h);
    let b = |x: f64, z: f64, e: V3, r: f64| add(Cuboid(c + v(x, 0.0, z), e, r, M3::ID), 0.35);
    o.push(add(Cuboid(c + UP * (STUMP.3 + 0.45), v(3.1, 2.3, 0.6), 0.2, M3::ID), 0.05));
    // waist, pinched on all sides
    let waist = move |p: V3| {
        let q = p - c;
        let u = ((q[2] - 5.2) / 1.9).powi(2);
        smax(smax(q[0].abs() - 1.75 - 0.95 * u, q[1].abs() - 1.25 - 0.6 * u, 0.3) * 0.8, (q[2] - 5.3).abs() - 1.8, 0.1)
    };
    o.push(add(Func(waist, c + v(-3.2, -2.3, 3.4), c + v(3.2, 2.3, 7.2)), 0.12));
    o.push(b(-0.55, FACE.0 - 0.75, v(4.0, FACE.1, 0.75), 0.16));
    // horn toward +x
    let z = FACE.0 - 0.75;
    let k = c + v(0.0, 0.0, z);
    let horn = move |p: V3| {
        let q = p - k;
        let t = ((q[0] - 3.2) / 4.0).clamp(0.0, 1.0);
        let r = 1.55 * (1.0 - t * t).max(0.0).sqrt() + 0.12;
        let (y, w) = (q[1] / 1.05, (q[2] - 0.15 - 0.45 * t * t) * 1.45);
        smax(smax((y.hypot(w) - r) * 0.65, q[0] - 7.1, 0.3), 3.0 - q[0], 0.0)
    };
    o.push(add(Func(horn, k + v(2.9, -1.8, -1.4), k + v(7.4, 1.8, 1.5)), 0.15));
    o.push(sub(Cuboid(c + v(-3.7, 0.7, FACE.0), v(0.36, 0.36, 0.7), 0.05, M3::ID), 0.03)); // hardy hole
    // nicks in the edge of the face
    for (x, r) in [(-3.4, 0.35), (1.1, 0.28), (2.7, 0.33)] {
        o.push(sub(Sphere(c + v(x, -FACE.1 - 0.12, FACE.0 + 0.1), cfg.pick(r, r + 0.1)), 0.05));
    }
}

/// Staves and two hoops, water inside.
fn bucket(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(BUCKET.0, BUCKET.1, h);
    let deep = cfg.pick(0.13, 0.12);
    let wall = cfg.pick(0.82, 1.1);
    let staves = move |p: V3| {
        let q = p - c;
        let a = q[1].atan2(q[0]);
        let x = (a / TAU * 14.0).rem_euclid(1.0);
        let r = q[0].hypot(q[1]);
        let out = 1.95 + 0.13 * q[2] - deep * smoothstep(0.14, 0.05, x.min(1.0 - x));
        let shell = smax((r - out) * 0.9, q[2] - BUCKET.2 + 0.12 * (chance((a / TAU * 14.0).floor(), 4.0, 1.0) - 0.5), 0.12);
        smax(shell, -smax(r - out + wall, BUCKET.2 - 0.95 - q[2], 0.1), 0.1)
    };
    let e = v(2.8, 2.8, 0.0);
    o.push(add(Func(staves, c - e, c + e + UP * (BUCKET.2 + 0.4)), 0.08));
    for z in [0.95, 2.95] {
        o.push(add(Ring(c + UP * z, UP, 1.98 + 0.13 * z, cfg.pick(0.3, 0.36)), 0.04));
    }
}

/// Heater shield, a hole melted through it, the rim of the hole run down in drops. Faces -y of `r`, c its middle.
fn shield(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let half = cfg.pick(0.5, 0.62);
    let hole = v(0.45, 0.0, 0.55);
    let edge = |q: V3| {
        let w = if q[2] > 0.4 { 2.35 } else { 2.35 * (1.0 - ((0.4 - q[2]) / 3.5).clamp(0.0, 1.0).powf(1.9)) };
        smax((q[0].abs() - w) * 0.78, q[2] - 2.6 - 0.05 * q[0] * q[0], 0.15)
    };
    let ragged = move |q: V3| {
        let d = q - hole;
        let a = d[2].atan2(d[0]);
        d[0].hypot(d[2]) - 0.92 - 0.16 * (3.0 * a + 0.5).sin() - 0.1 * (5.0 * a).cos()
    };
    let plate = move |p: V3| {
        let q = r.inv(p - c);
        let y = q[1] - 0.11 * q[0] * q[0]; // bowed
        let (e, g) = (edge(q), ragged(q));
        let rim = 0.2 * smoothstep(-0.65, -0.5, e);
        let lip = 0.26 * smoothstep(0.6, 0.25, g);
        let cross = 0.17 * smoothstep(0.5, 0.38, q[0].abs().min((q[2] - 0.75).abs()));
        smax(smax(-y - half - rim.max(lip).max(cross), y - half, 0.08) * 0.85, smax(e, -g, 0.25), 0.15)
    };
    let s = V3::splat(4.3);
    o.push(add(Func(plate, c - s, c + s), 0.04));
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    for (x, len, w) in [(-0.15, 1.75, 0.36), (0.55, 2.35, 0.42), (1.12, 1.2, 0.34)] {
        let w = f64::max(w, cfg.pick(0.0, 0.42));
        o.push(add(Tube::new(&[p(x, -0.55, -0.25), p(x + 0.04, -0.6, -0.25 - 0.7 * len), p(x, -0.62, -0.25 - len)], &[w * 0.95, w * 0.7, w * 1.15], true), 0.12));
    }
}

/// Lizard-like newt with embers down its back, its jaws on the iron of a horseshoe. `r`: nose along +x.
fn newt(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let back = spline(&[p(1.3, 0.0, 1.0), p(0.3, 0.1, 0.85), p(-0.9, 0.35, 0.72), p(-2.0, 0.1, 0.6), p(-2.9, -0.8, 0.5), p(-3.2, -1.9, 0.5), p(-2.6, -2.7, 0.55)], 5);
    let n = back.len();
    let w = |t: f64| 0.34 + 0.42 * (PI * (t * 1.55 + 0.12).min(1.0)).sin();
    o.push(add(Tube::new(&back, &(0..n).map(|i| w(i as f64 / (n - 1) as f64).max(cfg.pick(0.33, 0.52))).collect::<Vec<_>>(), true), 0.05));
    // blunt head, chin on the iron
    o.push(add(Ellipsoid(p(1.75, 0.0, 1.15), v(0.95, 0.8, 0.66), r * rot(0.0, 8.0, 0.0)), 0.15));
    if !cfg.fdm {
        o.push(sub(Ellipsoid(p(2.65, 0.0, 1.0), v(0.5, 0.95, 0.1), r), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(p(1.65, s * 0.52, 1.52), 0.3), 0.06));
        o.push(sub(Sphere(p(1.8, s * 0.74, 1.62), 0.11), 0.0));
        for (x, y, dx) in [(0.7, 0.45, 0.45), (-1.2, 0.6, -0.35)] {
            let (a, k, f) = (p(x, s * y * 0.7, 0.75), p(x + dx * 0.2, s * (y + 0.85), 0.9), p(x + dx, s * (y + 1.05), 0.2));
            let t = cfg.pick(0.34, 0.56);
            o.push(add(Tube::new(&[a, k, f], &[t * 1.25, t, t], true), 0.1));
            for q in cfg.choose([-0.48, 0.0, 0.48], [0.0; 3]) {
                o.push(add(Cone(f, f + r * v(0.5 * dx.signum() + 0.1, s * 0.3 + q, -0.05), t * 0.92, cfg.pick(0.29, 0.54)), 0.08));
            }
        }
    }
    for i in (3..n - 4).step_by(cfg.choose(3, 5)) {
        let q = back[i];
        o.push(add(Cone(q + UP * 0.45, q + UP * (0.95 + 0.1 * (i % 2) as f64) - (back[i - 1] - q).unit() * 0.25, cfg.pick(0.42, 0.58), cfg.pick(0.28, 0.55)), 0.08));
    }
}

fn horseshoe(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let (wide, high, groove) = cfg.choose((0.46, 0.38, 0.12), (0.6, 0.55, 0.0));
    let at = move |p: V3| {
        let q = r.inv(p - c);
        // an arc open toward -y, its ends drawn together
        let a = q[0].atan2(q[1]);
        let l = a.clamp(-2.15, 2.15);
        let k = v(1.5 * l.sin(), 1.75 * l.cos(), 0.0);
        let d = v(q[0], q[1], 0.0) - k;
        smax((d.len() - wide) * 0.85, q[2].abs() - high + groove * smoothstep(0.2, 0.08, d.len()), 0.1)
    };
    let s = v(2.4, 2.6, 2.0);
    o.push(add(Func(at, c - s, c + s), 0.04));
    if !cfg.fdm {
        for a in [-1.9, -1.2, 1.2, 1.9f64] {
            o.push(sub(Sphere(c + r * v(1.5 * a.sin(), 1.75 * a.cos(), 0.42), 0.17), 0.02));
        }
    }
}

/// The smith's hammer: foot of the handle, the head where it leans.
fn hammer(o: &mut Vec<Op>, foot: V3, top: V3, cfg: &Cfg) {
    let d = (top - foot).unit();
    let r = cfg.pick(0.4, 0.52);
    o.push(add(Tube::new(&[foot, foot.lerp(top, 0.3), top], &[r * 1.2, r * 1.05, r], true), 0.05));
    let m = basis(v(0.75, 0.65, 0.0).perp(d), d);
    let x = m.0[2];
    o.push(add(Cuboid(top + d * 0.1, v(0.68, 0.78, 1.1), 0.12, m), 0.04));
    o.push(add(Cuboid(top + d * 0.1 - x * 1.35, v(0.85, 0.92, 0.42), 0.15, m), 0.05));
    o.push(add(FlatCone::new(top + d * 0.1 + x * 1.0, top + d * 0.1 + x * 1.9, 0.68, 0.62, cfg.pick(0.7, 1.0), d).rounded(0.15), 0.25));
    o.push(add(Sphere(top + d * 0.95, 0.42), 0.05));
}

// ---------------------------------------------------------------- the mephit

/// A lick of fire: an S from a in the direction d, bent toward `n`.
fn lick(o: &mut Vec<Op>, a: V3, d: V3, n: V3, len: f64, r: f64, cfg: &Cfg) {
    let pts = spline(&[a, a + d * (0.35 * len) + n * (0.16 * len), a + d * (0.7 * len) - n * (0.02 * len), a + d * len + n * (0.2 * len)], 5);
    let m = pts.len() - 1;
    let end = cfg.pick(0.28, 0.54);
    let rs: Vec<f64> = (0..=m).map(|i| i as f64 / m as f64).map(|t| end + (r - end) * (1.0 - t).powf(0.95) * (0.8 + 0.35 * (PI * (t + 0.15).min(1.0)).sin())).collect();
    o.push(add(Tube::new(&pts, &rs, true), 0.12));
}

/// The head, -y of `r` to the front: a heavy jaw, lips drawn back from the clenched teeth.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, fire: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q, r * t);
    let id = M3::ID;
    o.push(add(e(0.0, 0.35, 0.75, v(1.9, 1.95, 1.45), id), 0.4));
    o.push(add(e(0.0, -0.85, -0.05, v(1.75, 1.35, 0.95), id), 0.35)); // upper jaw
    o.push(add(e(0.0, -0.75, -1.95, v(1.75, 1.6, 0.8), rot(8.0, 0.0, 0.0)), 0.35)); // lower jaw
    o.push(add(e(0.0, -2.05, -2.35, v(0.85, 0.55, 0.55), id), 0.25)); // chin
    late.push(sub(e(0.0, -2.0, -0.98, v(1.95, 1.75, 0.95), id), 0.12));
    // teeth: two rows that meet on the blade
    let n: i32 = cfg.choose(4, 2);
    let (w, tip, soft) = (cfg.pick(0.32, 0.55), cfg.pick(0.27, 0.55), cfg.pick(0.05, 0.2));
    for i in -n..=n {
        let a = f64::from(i) / f64::from(n) * 1.15;
        let (x, y) = (1.42 * a.sin(), -0.75 - 1.32 * a.cos());
        let long = if i.abs() == n / 2 { 0.18 } else { 0.0 };
        late.push(add(Cone(p(x, y, -0.18), p(x * 1.02, y - 0.14, -0.85 - long), w, tip), soft));
        let (x, y) = (1.42 * (a * 0.93).sin(), -0.7 - 1.32 * (a * 0.93).cos());
        late.push(add(Cone(p(x, y, -1.85), p(x * 1.02, y - 0.14, -1.18 + long), w, tip), soft));
    }
    // lips
    for (z, bow) in [(0.02, 0.18), (-1.98, -0.12)] {
        let lip: Vec<V3> = linspace(-1.35, 1.35, 13).map(|a| p(1.68 * a.sin(), -0.75 - 1.5 * a.cos(), z - bow * a * a + if z > 0.0 { 0.12 * (3.0 * a).cos().abs() } else { 0.0 })).collect();
        late.push(add(Tube::new(&lip, &[cfg.pick(0.32, 0.5); 13], true), 0.14));
    }
    // broad flat nose, wrinkled
    late.push(add(e(0.0, -2.1, 0.55, v(0.62, 0.5, 0.42), id), 0.2));
    for s in [-1.0, 1.0] {
        late.push(add(Sphere(p(s * 0.5, -2.1, 0.42), 0.34), 0.1));
        if !cfg.fdm {
            late.push(sub(Sphere(p(s * 0.36, -2.55, 0.32), 0.17), 0.05));
        }
        // cheek drawn up by the bite
        late.push(add(taper(&[p(s * 0.85, -1.95, 0.55), p(s * 1.55, -1.45, 0.1), p(s * 1.95, -0.65, -0.8)], 0.36, 0.4), 0.22));
        // eye: wide open under a slab of a brow
        let (q, look) = (p(s * 0.88, -1.3, 1.02), r * v(s * 0.16, -1.0, -0.05).unit());
        late.push(sub(Sphere(q + look * 0.25, cfg.pick(0.82, 0.76)), 0.1));
        late.push(add(Sphere(q, 0.74), 0.02));
        late.push(sub(Sphere(q + look * 0.76, 0.22), 0.03));
        let brow = spline(&[p(s * 0.2, -1.95, 1.4), p(s * 0.8, -1.75, 1.95), p(s * 1.55, -1.1, 2.15), p(s * 2.05, -0.3, 2.2)], 5);
        late.push(add(taper(&brow, 0.36, cfg.pick(0.36, 0.52)), cfg.pick(0.16, 0.3)));
        // horn: out, forward and up
        let horn = spline(&[p(s * 1.45, 0.0, 1.45), p(s * 2.6, 0.1, 1.95), p(s * 3.35, -0.45, 2.9), p(s * 3.15, -1.05, 3.95)], 6);
        let m = horn.len();
        let rr: Vec<f64> = (0..m).map(|i| 0.78 + (cfg.pick(0.29, 0.54) - 0.78) * (i as f64 / (m - 1) as f64).powf(1.3)).collect();
        late.push(add(Tube::new(&horn, &rr, true), 0.12));
        if !cfg.fdm {
            for i in (3..12).step_by(2) {
                late.push(sub(Ring(horn[i], (horn[i + 1] - horn[i - 1]).unit(), rr[i] + 0.06, 0.12), 0.05));
            }
        }
        // ear: a torn leaf
        let th = cfg.pick(0.8, 1.2);
        late.push(add(FlatCone::new(p(s * 1.6, 0.55, 0.3), p(s * 2.7, 1.2, 0.35), 0.62, 0.72, th, r * UP).rounded(0.25), 0.2));
        late.push(add(FlatCone::new(p(s * 2.7, 1.2, 0.35), p(s * 3.75, 1.9, 0.0), 0.72, cfg.pick(0.28, 0.5), th, r * UP).rounded(0.25), 0.1));
    }
    // mane of fire from the brow to the nape
    let up = |a: f64, b: f64, c: f64| r * v(a, b, c).unit();
    for (x, y, z, d, len, w) in [
        (0.0, -0.9, 1.75, up(0.0, 0.15, 1.0), 2.6, 0.62),
        (-0.75, -0.45, 1.8, up(-0.3, 0.3, 1.0), 3.3, 0.66),
        (0.75, -0.4, 1.8, up(0.35, 0.3, 1.0), 3.0, 0.66),
        (0.05, 0.3, 1.95, up(0.05, 0.45, 1.0), 4.4, 0.8),
        (-0.85, 0.95, 1.6, up(-0.35, 0.7, 0.85), 3.7, 0.7),
        (0.9, 1.0, 1.6, up(0.4, 0.75, 0.8), 3.9, 0.7),
        (0.0, 1.6, 1.3, up(-0.05, 1.0, 0.7), 4.0, 0.75),
        (-0.6, 1.85, 0.5, up(-0.25, 1.0, 0.15), 2.8, 0.6),
        (0.65, 1.85, 0.5, up(0.3, 1.0, 0.1), 2.7, 0.6),
    ] {
        lick(fire, p(x, y, z - 0.35), d, r * v(if x > 0.0 { 0.35 } else { -0.35 }, 0.95, 0.0).unit(), len, w, cfg);
    }
}

/// The body on the anvil. Returns skin, sharp parts, fire and metal, and the middle of the head.
fn mephit(cfg: &Cfg, h: f64) -> (Vec<Op>, Vec<Op>, Vec<Op>, V3) {
    let j = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (mut o, mut late, mut hot) = (Vec::new(), Vec::new(), Vec::new());
    // trunk: hunched forward, a full belly between the knees
    o.push(add(Ellipsoid(j(0.0, 1.8, 9.35), v(1.95, 1.7, 1.4), M3::ID), 0.1));
    o.push(add(Ellipsoid(j(0.0, 0.9, 10.7), v(2.0, 1.85, 1.75), rot(12.0, 0.0, 0.0)), 0.5));
    o.push(add(Ellipsoid(j(0.0, 0.85, 12.9), v(2.15, 1.45, 1.6), rot(14.0, 0.0, 0.0)), 0.6));
    late.push(sub(Sphere(j(0.0, -1.0, 10.35), 0.25), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(j(s * 0.95, -0.4, 13.0), v(0.98, 0.5, 0.66), rot(10.0, s * 14.0, 0.0)), 0.18));
        o.push(add(taper(&[j(s * 0.2, -0.45, 13.9), j(s * 1.1, -0.35, 14.1), j(s * 2.0, 0.4, 14.1)], 0.26, 0.24), 0.14));
    }
    // knobs of the spine
    for (y, z) in [(3.2, 9.6), (2.85, 10.7), (2.55, 11.8), (2.35, 12.9), (1.95, 13.9)] {
        o.push(add(Cone(j(0.0, y - 0.35, z), j(0.0, y + 0.35, z + 0.2), 0.55, cfg.pick(0.3, 0.5)), 0.12));
    }
    let hc = j(0.0, -1.15, 16.3);
    o.push(add(limb(&[j(0.0, 1.0, 13.7), j(0.0, 0.5, 14.8), hc + v(0.0, 0.6, -0.3)], &[1.3, 1.1, 1.15], 5), 0.35));

    // legs folded like a frog's, toes over the edge of the anvil
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = (j(s * 1.15, 1.6, 9.5), j(s * 4.1, -0.9, 11.6), j(s * 2.35, 0.75, 8.35));
        bones(&mut o, hip, knee, ankle, [1.25, 1.15, 0.8, 0.52], cfg);
        claw(&mut late, ankle + v(s * 0.1, -0.75, -0.3), v(s * 0.25, -1.0, -0.12), v(0.0, 0.1, -1.0), 0.95, 0.42, 0.45, 0.0, 1.0, cfg);
        late.push(add(Cone(ankle + v(0.0, 0.1, -0.1), ankle + v(s * 0.1, 0.95, -0.4), 0.48, cfg.pick(0.3, 0.52)), 0.1));
    }

    // the sword: grip in the right hand, blade in the teeth, drawn out by the left hand, down into the bucket
    let r = rot(-15.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0);
    let bite = hc + r * v(0.0, -1.4, -0.98);
    let right = j(-6.3, -3.4, 16.3);
    let left = j(5.9, -3.7, 15.9);
    let d = (bite - right).unit();
    let guard = right + d * 1.45;
    let flat = v(0.0, -0.35, 0.94).perp(d);
    let wide = d.cross(flat);
    late.push(add(Cone(right - d * 1.35, guard, cfg.pick(0.42, 0.55), cfg.pick(0.46, 0.55)), 0.04));
    late.push(add(Sphere(right - d * 1.75, 0.72), 0.05));
    late.push(add(Cone(guard - wide * 1.75 - d * 0.25, guard, 0.5, 0.46), 0.05));
    late.push(add(Cone(guard, guard + wide * 1.75 - d * 0.25, 0.46, 0.5), 0.05));
    let t = cfg.pick(0.8, 1.1);
    late.push(add(FlatCone::new(guard, bite + d * 0.9, 0.95, 0.8, t, wide).rounded(0.12), 0.04));
    if !cfg.fdm {
        for q in [-1.0, 1.0] {
            late.push(sub(Cone(guard + d * 0.6 + flat * (q * 0.5), bite - d * 1.9 + flat * (q * 0.5), 0.24, 0.2), 0.03));
        }
    }
    // taffy: a ribbon that sags, twists and hangs into the bucket
    let sag = spline(&[bite + d * 0.4, bite + v(1.9, -0.15, -0.35), bite + v(3.6, -1.0, -1.5), left - UP * 0.25, left + v(1.35, -0.45, 0.05), left + v(1.95, -1.0, -1.6), v(BUCKET.0 - 0.2, BUCKET.1 + 0.25, h + 9.6), v(BUCKET.0 + 0.55, BUCKET.1 - 0.2, h + 6.4), v(BUCKET.0, BUCKET.1, h + 2.6)], 7);
    let n = sag.len();
    let us: Vec<f64> = (0..n).map(|i| i as f64 / 7.0).collect(); // point of the spline
    let ws: Vec<f64> = us.iter().map(|&u| {
        let w = if u < 3.0 { 0.52 + 0.3 * ((u - 2.0) / 1.5).powi(2) } else { 0.75 - 0.2 * smoothstep(4.0, 7.0, u) + 0.3 * smoothstep(7.4, 8.0, u) };
        (w + 0.07 * (2.2 * u * PI).sin()).max(cfg.pick(0.42, 0.55))
    }).collect();
    let mut side = wide;
    for i in 0..n - 1 {
        let along = (sag[i + 1] - sag[i]).unit();
        let flat = side.perp(along);
        let a = if us[i] > 4.0 { 0.2 } else { 0.0 }; // twist from here on
        side = flat * f64::cos(a) + along.cross(flat) * f64::sin(a);
        let th = cfg.pick(0.66, 1.0) + 0.2 * smoothstep(2.6, 3.0, us[i]) * smoothstep(4.4, 4.0, us[i]);
        hot.push(add(FlatCone::new(sag[i], sag[i + 1], ws[i], ws[i + 1], th, side).rounded(0.28), 0.12));
    }
    for (i, len) in [(9, 0.9), (13, 1.5), (17, 0.8)] {
        let q = sag[i];
        let w = cfg.pick(0.33, 0.52);
        hot.push(add(Tube::new(&[q, q - UP * (0.3 + 0.6 * len), q - UP * (0.35 + len)], &[w * 1.2, w * 0.85, w * 1.3], true), 0.2));
    }
    // it splashes and boils in the bucket
    let b = v(BUCKET.0, BUCKET.1, h + BUCKET.2 - 0.9);
    hot.push(add(Ring(b + UP * 0.05, UP, 0.95, 0.24), 0.12));
    for i in 0..7 {
        let a = TAU * f64::from(i) / 7.0 + 0.3;
        hot.push(add(Sphere(b + v(1.3 * a.cos(), 1.3 * a.sin(), 0.05), 0.32 + 0.12 * chance(f64::from(i), 1.0, 5.0)), 0.05));
    }

    // arms: over the knees to the sword
    let (sh, el, wr) = (j(-2.0, 0.55, 13.7), j(-5.2, 0.6, 13.3), right + v(-0.15, 1.25, -0.75));
    o.push(add(Sphere(sh, 1.05), 0.3));
    bones(&mut o, sh, el, wr, [0.95, 0.9, 0.68, 0.48], cfg);
    let over = v(0.0, -0.45, 1.0).perp(d); // palm up under the grip, fingers over it
    let to = d.cross(over) * if d.cross(over)[1] < 0.0 { 1.0 } else { -1.0 };
    claw(&mut late, right - to * 0.72 - over * 0.72, to, over, 0.9, 1.1, 0.14, 0.0, 1.0, cfg);
    late.push(add(Tube::new(&[right - to * 0.8 - over * 0.4 + d * 0.6, right - to * 0.75 + over * 0.3 + d * 0.7, right - to * 0.1 + over * 0.72 + d * 0.65], &[0.45, 0.42, cfg.pick(0.3, 0.5)], true), 0.1));
    let (sh, el, wr) = (j(2.0, 0.55, 13.7), j(5.0, 0.7, 13.1), left + v(0.0, 1.35, -0.7));
    o.push(add(Sphere(sh, 1.05), 0.3));
    bones(&mut o, sh, el, wr, [0.95, 0.9, 0.68, 0.48], cfg);
    let x = v(1.0, -0.05, 0.1).unit();
    let over = v(0.0, -0.35, 1.0).perp(x);
    let to = v(0.0, -1.0, 0.0).perp(x).perp(over);
    claw(&mut late, left - to * 0.95 - over * 0.8, to, over, 0.98, 1.0, 0.2, 0.0, 1.0, cfg);
    late.push(add(Tube::new(&[left - to * 0.9 - over * 0.4 - x * 0.7, left - to * 0.8 + over * 0.4 - x * 0.75, left + over * 0.95 - x * 0.7], &[0.45, 0.42, cfg.pick(0.3, 0.5)], true), 0.1));

    head(&mut o, &mut late, &mut hot, hc, r, cfg);

    // melt running off the elbows, and from under the feet down the anvil
    let drop = |o: &mut Vec<Op>, a: V3, len: f64, w: f64| {
        let w = w.max(cfg.pick(0.33, 0.52));
        o.push(add(Tube::new(&[a, a - UP * (0.6 * len), a - UP * len], &[w * 1.25, w * cfg.pick(0.9, 1.05), w * 1.25], true), 0.2));
    };
    drop(&mut hot, j(-5.3, 0.7, 13.0), 1.5, 0.33);
    drop(&mut hot, j(5.1, 0.8, 12.8), 1.3, 0.33);
    let y = STUMP.1 - FACE.1;
    for (x, z, w) in [(-0.95, 5.9, 0.42), (-0.2, 4.7, 0.5), (0.75, 6.2, 0.4)] {
        let run = [j(x, y + 1.0, FACE.0 + 0.05), j(x, y + 0.15, FACE.0 + 0.05), j(x, y - 0.1, FACE.0 - 0.4), j(x, y - 0.05, z + 0.5), j(x, y - 0.1, z)];
        hot.push(add(Tube::new(&run, &[w * 1.3, w * 1.2, w, w * 0.9, w * 1.35], true), 0.18));
    }
    hot.push(add(Ellipsoid(j(-0.1, y + 1.0, FACE.0 + 0.02), v(1.6, 0.95, 0.24), M3::ID), 0.2));

    // tail: off the back of the anvil and up on its right, the tip on fire
    let tail = spline(&[j(0.0, 2.9, 9.0), j(-1.5, 4.3, 8.5), j(-4.2, 4.9, 7.4), j(-6.8, 3.6, 6.8), j(-8.0, 1.2, 7.6), j(-8.2, 0.0, 9.3)], 7);
    o.push(add(taper(&tail, 0.95, cfg.pick(0.48, 0.55)), 0.3));
    let tip = tail[tail.len() - 1];
    for (dx, dy, len, w) in [(0.0, 0.0, 5.2, 0.95), (-0.45, 0.2, 3.7, 0.7), (0.5, -0.1, 2.9, 0.62)] {
        lick(&mut hot, tip + v(dx * 0.7, dy, -0.4), v(dx * 0.22, dy * 0.2, 1.0).unit(), v(-0.8, 0.0, 0.0), len, w, cfg);
    }
    // wings, mantled over the meal: the left one spread, the right one drawn up
    wing(&mut late, j(1.2, 2.0, 13.4), j(4.9, 4.0, 16.0), j(6.9, 4.2, 19.9), [j(11.0, 2.4, 20.3), j(11.1, 3.6, 15.4), j(8.6, 5.5, 11.6)], j(1.6, 2.9, 10.6), cfg);
    wing(&mut late, j(-1.2, 2.0, 13.4), j(-4.4, 4.3, 16.8), j(-5.3, 4.5, 21.3), [j(-9.0, 3.0, 23.2), j(-10.8, 4.0, 18.6), j(-8.7, 5.4, 13.6)], j(-1.6, 2.9, 10.6), cfg);
    (o, late, hot, hc)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut set = vec![floor(h, r_top, cfg)];
    stump(&mut set, h, cfg);
    anvil(&mut set, h, cfg);
    bucket(&mut set, h, cfg);
    shield(&mut set, v(-4.35, -2.95, h + 3.15), rot(0.0, 0.0, -38.0) * rot(-16.0, 0.0, 0.0) * rot(0.0, 9.0, 0.0), cfg);
    let turn = rot(0.0, 0.0, -14.0);
    let c = v(-0.6, -7.6, h + 0.4);
    newt(&mut set, c, turn, cfg);
    horseshoe(&mut set, c + turn * v(3.4, 0.15, 0.62), turn * rot(0.0, 10.0, 0.0) * rot(0.0, 0.0, 200.0), cfg);
    hammer(&mut set, v(7.9, 4.0, h + 0.5), v(4.5, 4.3, h + 5.3), cfg);
    let (skin, late, hot, hc) = mephit(cfg, h);

    let (lo, hi) = (v(-r_top - 0.5, -r_top - 0.5, h - 1.2), v(r_top + 0.5, r_top + 0.5, h + 25.5));
    let mut f = Field::new(lo, hi, cfg.vox(0.115));
    f.apply_ops(&set);
    let mut b = Field::new(lo, hi, cfg.vox(0.115));
    b.apply_ops(&skin);
    // crust: slabs of cooled rock with cracks between
    let (deep, wide) = (cfg.pick(0.17, 0.1), cfg.pick(0.04, 0.12));
    let slabs = Slabs::new(&b.near_surface(0.1), cfg.pick(1.9, 2.2), SEED + 12);
    let nz = Noise3::new(0.5, SEED + 11);
    b.ripple(0.5, move |p| 0.04 * nz.at(p) + deep * smoothstep(wide + 0.17, wide, slabs.border(p)) - 0.04);
    b.apply_ops(&late);
    b.apply_ops(&hot);
    f.d.iter_mut().zip(&b.d).for_each(|(a, b)| *a = smin(f64::from(*a), f64::from(*b), 0.06) as f32);
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(if p[2] < h + 3.0 { p[0].hypot(p[1]) - (r_top - 0.15) } else { -1e3 }));
    f.fill_voids();
    let crown = f.surface_point(hc + v(0.0, 0.2, 0.0), UP, 8.0).map_or(0.0, |p| p[2] - h);
    let solid = bevel_base(DIAM, cfg).union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
        parts.retain(|p| p.volume() > 0.5);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}
