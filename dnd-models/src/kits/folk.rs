//! Parts of people and animals: local frames, limbs, hands, a face, garments, fur, and the last step from parts to a
//! figure on its base. Ported as needed from `detailed/human.py`, `bandit_kit.py` and `ferryman.py`.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
pub use crate::kits::place::{Local, two_bone};
use crate::kits::place::{union_at, union_box};
pub use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// Height of the top of a base up to 30 mm wide.
pub const H: f64 = 3.2;

/// Point with z counted from the base top.
pub const fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, z + H)
}

pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Piecewise linear value of a table [(x, y)] with rising x.
pub fn interp(x: f64, t: &[(f64, f64)]) -> f64 {
    let i = t.iter().position(|q| q.0 >= x).unwrap_or(t.len() - 1).max(1);
    let (a, b) = (t[i - 1], t[i]);
    a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// `Local::new`: the frame of a head, a prop or an animal (origin, rotation, scale), whose parts take local coordinates
/// and sizes.
#[allow(non_snake_case)]
pub fn Local(c: V3, r: M3, s: f64) -> Local {
    Local::new(c, r, s)
}

/// Smooth tube through points; the radii are spread evenly along it.
pub fn curve(p: &[V3], r: &[f64]) -> Tube {
    let q = if p.len() > 2 { spline(p, 5) } else { p.to_vec() };
    let table: Vec<(f64, f64)> = r.iter().enumerate().map(|(i, &r)| (i as f64, r)).collect();
    let n = q.len();
    let rs: Vec<f64> = if r.len() == 1 { vec![r[0]; n] } else { linspace(0.0, (r.len() - 1) as f64, n).map(|x| interp(x, &table)).collect() };
    Tube::new(&q, &rs, true)
}

/// Smooth union of parts as one part, so that it blends with the rest by a radius of its own.
pub struct Union(pub Vec<Box<dyn Prim>>, pub f64);

#[macro_export]
macro_rules! union {
    ($k:expr; $($p:expr),+ $(,)?) => { $crate::kits::folk::Union(vec![$(Box::new($p) as Box<dyn $crate::sdf::Prim>),+], $k) };
}

impl Prim for Union {
    fn bbox(&self) -> (V3, V3) {
        union_box(&self.0, 0.25 * self.1)
    }
    fn at(&self, p: V3) -> f64 {
        union_at(&self.0, self.1, p)
    }
}

/// Part of A inside B, with a rounded edge.
pub struct Clip<A, B>(pub A, pub B, pub f64);

impl<A: Prim, B: Prim> Prim for Clip<A, B> {
    fn bbox(&self) -> (V3, V3) {
        let (a, b) = (self.0.bbox(), self.1.bbox());
        (a.0.max(b.0), a.1.min(b.1))
    }
    fn at(&self, p: V3) -> f64 {
        smax(self.0.at(p), self.1.at(p), self.2)
    }
}

/// Cylinder with flat ends from a to b, edges rounded by `ease`.
pub struct Disc(pub V3, pub V3, pub f64, pub f64);

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        Cone(self.0, self.1, self.2, self.2).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        let (ax, l) = ((self.1 - self.0).unit(), (self.1 - self.0).len() / 2.0);
        let q = p - (self.0 + self.1) * 0.5;
        let t = q.dot(ax);
        let (a, b) = ((q - ax * t).len() - self.2 + self.3, t.abs() - l + self.3);
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - self.3
    }
}

/// Garment round an upright axis: rows (z, half width, half depth, axis x, axis y) with rising z, and folds: a change
/// of the radius by angle and height. Angle 0 is the front (-Y), 90 degrees the left side (+X). `frame` places it.
pub struct Gown<F> {
    pub rows: Vec<[f64; 5]>,
    pub folds: F,
    pub frame: Local,
}

impl<F: Fn(f64, f64) -> f64 + Send + Sync> Gown<F> {
    fn row(&self, z: f64) -> [f64; 5] {
        let r = &self.rows;
        let i = r.iter().position(|q| q[0] >= z).unwrap_or(r.len() - 1).max(1);
        let (a, b) = (r[i - 1], r[i]);
        let t = ((z - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
        // Catmull-Rom in each column: no creases at the rows
        let (p, q) = (r[i.saturating_sub(2)], r[(i + 1).min(r.len() - 1)]);
        std::array::from_fn(|k| {
            let slope = |u: [f64; 5], w: [f64; 5]| (w[k] - u[k]) / (w[0] - u[0]) * (b[0] - a[0]);
            let (m0, m1, t2, t3) = (slope(p, b), slope(a, q), t * t, t * t * t);
            a[k] * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + b[k] * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2)
        })
    }
    /// Point on the cloth at an angle in degrees and a height, `out` mm above it, and the outward direction.
    pub fn on(&self, deg: f64, z: f64, out: f64) -> (V3, V3) {
        let (r, a) = (self.row(z), deg.to_radians());
        let (s, c) = a.sin_cos();
        let q = 1.0 / (s / r[1]).hypot(c / r[2]) + (self.folds)(a, z);
        let n = v(s / r[1].powi(2), -c / r[2].powi(2), 0.0).unit();
        (self.frame.p(r[3] + s * q, r[4] - c * q, z) + self.frame.r * n * out, self.frame.r * n)
    }
    /// Line on the cloth through (angle, height) points.
    pub fn line(&self, pts: &[(f64, f64)], out: f64) -> Vec<V3> {
        pts.iter().map(|&(a, z)| self.on(a, z, out).0).collect()
    }
    /// Closed or open band round it at height z.
    pub fn band(&self, a0: f64, a1: f64, z: f64, out: f64, r: f64) -> Tube {
        Tube::new(&linspace(a0, a1, 33).map(|a| self.on(a, z, out).0).collect::<Vec<_>>(), &[r; 33], true)
    }
}

impl<F: Fn(f64, f64) -> f64 + Send + Sync> Prim for Gown<F> {
    fn bbox(&self) -> (V3, V3) {
        let big = |k: usize, c: usize| self.rows.iter().map(|r| r[k] + r[c].abs()).fold(0.0, f64::max) + 0.6;
        let (z0, z1) = (self.rows[0][0], self.rows[self.rows.len() - 1][0]);
        let c = self.frame.p(0.0, 0.0, (z0 + z1) / 2.0);
        let e = self.frame.r.extent(v(big(1, 3), big(2, 4), (z1 - z0) / 2.0) * self.frame.s);
        (c - e, c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.frame.r.inv(p - self.frame.c) / self.frame.s;
        let (z0, z1) = (self.rows[0][0], self.rows[self.rows.len() - 1][0]);
        let r = self.row(q[2].clamp(z0, z1));
        let (x, y) = (q[0] - r[3], q[1] - r[4]);
        let l = x.hypot(y);
        let edge = if l < 1e-6 { r[1].min(r[2]) } else { l / (x / r[1]).hypot(y / r[2]) } + (self.folds)(x.atan2(-y), q[2]);
        smax((l - edge) * 0.85, (q[2] - z1).max(z0 - q[2]), 0.3) * self.frame.s
    }
}

/// Garment or plate of even thickness, open at the hem and the neck: the outside of a `Gown`, `wall` thick (in the units of its
/// frame). What lies where `cut(local point)` is positive is left out, in mm for a frame of scale 1.
pub fn shell<F: Fn(f64, f64) -> f64 + Send + Sync + 'static>(g: Gown<F>, wall: f64, cut: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim {
    let (lo, hi) = g.bbox();
    let (z0, z1) = (g.rows[0][0] + 2.0 * wall, g.rows[g.rows.len() - 1][0] - 2.0 * wall);
    let round = 0.4 * wall;
    Func(move |p: V3| {
        let l = g.frame;
        let q = l.r.inv(p - l.c) / l.s;
        // inside: the same cloth farther in, without its flat ends
        let inner = g.at(l.p(q[0], q[1], q[2].clamp(z0, z1))) + wall * l.s;
        smax(smax(g.at(p), -inner, round), cut(q) * l.s, round)
    }, lo, hi)
}

/// Closed hand round a haft of radius rh at c: the back of the hand toward `out`, the thumb at the +1 or -1 end.
pub fn grip(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, thumb: f64) -> Vec<Op> {
    let m = basis(axis, out);
    let [u, o, w] = m.0;
    let nf = if cfg.fdm { 3 } else { 4 };
    let half = (nf - 1) as f64 / 2.0;
    let rf = cfg.pick(0.29, 0.5) * s.max(0.9);
    let sp = cfg.pick(0.54, 0.92) * s;
    let span = nf as f64 * sp * 0.55;
    let mut ops = vec![
        add(Ellipsoid(c + o * (rh + 0.42 * s), v(0.72 * s, 0.42 * s, span + 0.15 * s), m), 0.25 * s),
        add(Ellipsoid(c + o * (rh + 0.2 * s) - w * (thumb * 0.1 * s) + u * (0.35 * s), v(0.55, 0.5, 0.85) * s, m), 0.25 * s),
    ];
    let rr = rh + rf * 0.92;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (o * a.to_radians().cos() + u * a.to_radians().sin()) * r;
    for k in 0..nf {
        let z = (k as f64 - half) * sp;
        let end = 245.0 * (1.0 - 0.08 * (k as f64 - half + 0.5 * thumb).abs());
        ops.push(add(Sphere(ring(z, -35.0, rr + 0.1 * s), rf * 1.18), 0.08 * s));
        for (a, b) in [(-35.0, 55.0), (55.0, 140.0), (140.0, end)] {
            ops.push(add(Cone(ring(z, a, rr), ring(z, b, rr), rf, rf), 0.05 * s));
        }
        for a in [55.0, 140.0] {
            ops.push(add(Sphere(ring(z, a, rr + 0.03 * s), rf * 1.08), 0.04 * s));
        }
    }
    let zt = thumb * (half * sp + 0.25 * s);
    let t0 = c + o * (rh + 0.3 * s) + u * (rh + 0.35 * s) + w * (zt - thumb * 0.4 * s);
    let t1 = c + o * (0.05 * s) - u * (rh + 0.35 * s) + w * (zt + thumb * 0.1 * s);
    ops.push(add(Ellipsoid(c + o * (rh + 0.15 * s) + u * (rh + 0.35 * s) + w * (zt - thumb * 0.85 * s), v(0.42, 0.38, 0.6) * s, m), 0.15 * s));
    ops.push(add(Cone(t0, t1, cfg.r_feature(0.3 * s), cfg.r_feature(0.27 * s)), 0.1 * s));
    ops
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mouth {
    /// Clenched teeth, corners pulled back.
    Grit,
    /// Lips pushed forward: "shh".
    Purse,
    /// Lips pressed together, corners down.
    Shut,
}

/// Man's face and skull in the frame of the head: about 4 units wide and 4.6 high, the origin between the ears.
/// look: where the pupils point (left, up), 0.2 at most. nose: (length, half width) of its tip.
pub fn face(cfg: &Cfg, l: &Local, mouth: Mouth, look: (f64, f64), nose: (f64, f64), gaunt: f64) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.35], [1.85, 2.05, 2.05]), 0.1),
        add(l.ell([0.0, -0.7, -0.8], [1.5 - 0.15 * gaunt, 1.35, 1.45]), 0.5),
        add(l.ell([0.0, -1.5, -1.85], [0.75 - 0.1 * gaunt, 0.55, 0.45]), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.72, -2.2, 0.05], [0.52, 0.38, 0.42]), 0.2));
        o.push(add(l.ell([s * 1.02, -1.5, -0.6], [0.55, 0.5, 0.36]), 0.25)); // cheekbone
        if gaunt > 0.0 {
            o.push(sub(l.ell([s * 1.42, -1.5, -1.35], [0.3, 0.5, 0.42]), 0.3));
        }
        o.push(add(l.ell([s * 0.72, -1.76, 0.05], [0.42, 0.33, 0.4]), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.7 + look.0, -2.13, 0.03 + look.1], 0.17), 0.02));
            for (h, r) in [(0.4, 0.13), (-0.36, 0.1)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7).map(|a: f64| { let (n, c) = a.to_radians().sin_cos(); [s * (0.72 + 0.47 * n), -2.02 + 0.2 * n.abs(), 0.04 + h * c] }).collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
        }
        // ears
        o.push(add(l.ell_r([s * 1.95, 0.15, -0.1], [cfg.pick(0.3, 0.45), 0.5, 0.75], rot(-12.0, 0.0, s * 18.0)), 0.12));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 2.24, 0.0, -0.02], [0.18, 0.25, 0.42]), 0.06));
        }
        o.push(add(l.sphere([s * (0.3 + nose.1 * 0.5), -2.12 - nose.0 * 0.45, -0.62], 0.24), 0.1)); // nostrils
    }
    o.push(add(l.cone([0.0, -1.9, 0.25], [0.0, -2.1 - nose.0 * 0.6, -0.5], 0.24, 0.3), 0.14));
    o.push(add(l.ell([0.0, -2.15 - nose.0 * 0.6, -0.56], [nose.1, 0.36, 0.33]), 0.1));
    match mouth {
        Mouth::Grit => {
            o.push(add(l.ell([0.0, -1.75, -1.25], [0.8, 0.4, 0.45]), 0.2));
            o.push(sub(l.ell([0.0, -2.2, -1.25], [0.62, 0.42, 0.21]), 0.05));
            if !cfg.fdm {
                o.push(add(l.ell([0.0, -1.72, -1.24], [0.6, 0.32, 0.2]), 0.02));
                for x in [-0.36, -0.12, 0.12, 0.36] {
                    o.push(sub(l.cone([x, -2.08, -1.0], [x, -2.08, -1.5], 0.05, 0.05), 0.02));
                }
                o.push(sub(l.cone([-0.5, -2.06, -1.25], [0.5, -2.06, -1.25], 0.05, 0.05), 0.02));
            }
        }
        Mouth::Purse => {
            o.push(add(l.ell([0.0, -1.85, -1.28], [0.55, 0.45, 0.4]), 0.2));
            for z in [-1.13, -1.42] {
                o.push(add(l.ell([0.0, -2.22, z], [0.4, 0.22, 0.17]), 0.05));
            }
            o.push(sub(l.sphere([0.0, -2.48, -1.28], 0.13), 0.04));
        }
        Mouth::Shut => {
            o.push(add(l.ell([0.0, -1.7, -1.3], [0.72, 0.42, 0.42]), 0.2));
            for (z, w) in [(-1.17, 0.52), (-1.45, 0.44)] {
                o.push(add(l.ell([0.0, -1.98, z], [w, 0.22, 0.15]), 0.08));
            }
            o.push(sub(l.tube(&[[-0.62, -1.98, -1.42], [-0.25, -2.17, -1.29], [0.25, -2.17, -1.29], [0.62, -1.98, -1.42]], &[cfg.pick(0.08, 0.13)]), 0.03));
        }
    }
    o
}

/// Woman's head in the frame l: face, a wave of hair and a kerchief knotted under the chin; a hat goes on top.
/// look: where the pupils point (left, up), 0.2 at most. brows: height and arch of the right and the left eyebrow.
/// mouth: the line between the lips.
pub fn kerchief_head(cfg: &Cfg, l: &Local, look: (f64, f64), brows: [(f64, f64); 2], mouth: &[[f64; 3]]) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.78, 2.12, 2.1]), 0.2),
        add(l.ell([0.0, -0.72, -0.75], [1.45, 1.35, 1.55]), 0.6),
        add(l.sphere([0.0, -1.56, -1.95], 0.45), 0.45),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.95, -1.45, -0.68], 0.55), 0.35));
        o.push(sub(l.ell([s * 0.68, -2.2, 0.04], [0.5, 0.36, 0.36]), 0.2));
        o.push(add(l.ell([s * 0.68, -1.74, 0.03], [0.43, 0.32, 0.37]), 0.04));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.68 + look.0, -2.08, look.1], 0.16), 0.02));
            for (h, r) in [(0.33, 0.14), (-0.32, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7)
                    .map(|a: f64| {
                        let (n, c) = a.to_radians().sin_cos();
                        [s * (0.68 + 0.46 * n), -2.0 + 0.2 * n.abs(), 0.03 + h * c]
                    })
                    .collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
            let (lift, arch) = if s > 0.0 { brows[1] } else { brows[0] };
            let brow: Vec<[f64; 3]> = linspace(0.25, 1.2, 6)
                .map(|x: f64| [s * x, -2.0 + 0.27 * x * x, lift + arch * (PI * x / 1.3).sin()])
                .collect();
            o.push(add(l.tube(&brow, &[0.11, 0.13, 0.09]), 0.08));
        }
        o.push(add(l.sphere([s * 0.19, -2.17, -0.66], 0.19), 0.1));
        // hair that shows in front of the kerchief
        let wave = [[0.0, -1.55, 1.6], [s * 0.85, -1.62, 1.25], [s * 1.5, -1.2, 0.5], [s * 1.68, -0.8, -0.4]];
        o.push(add(l.tube(&wave, &[cfg.pick(0.34, 0.45), 0.44, 0.44, cfg.pick(0.32, 0.45)]), 0.15));
        // rolled edge of the kerchief, down to the knot under the chin
        let edge = [[s * 1.2, -0.95, 1.6], [s * 1.85, -0.62, 0.5], [s * 1.88, -0.5, -0.8], [s * 1.3, -0.95, -2.0], [s * 0.2, -1.6, -2.55]];
        o.push(add(l.tube(&edge, &[cfg.pick(0.34, 0.46)]), 0.12));
        let end = [[s * 0.1, -1.75, -2.6], [s * 0.45, -1.95, -3.0], [s * 0.75, -1.9, -3.6]];
        o.push(add(l.tube(&end, &[cfg.pick(0.32, 0.46), 0.42, cfg.pick(0.36, 0.48)]), 0.1));
    }
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, -2.36, -0.54], 0.19, 0.21), 0.16));
    o.push(add(l.sphere([0.0, -2.38, -0.56], 0.25), 0.1));
    o.push(add(l.ell([0.05, -1.87, -1.22], [0.48, 0.24, 0.14]), 0.08));
    o.push(add(l.ell([0.05, -1.84, -1.48], [0.42, 0.27, 0.17]), 0.08));
    let w = cfg.pick(0.08, 0.13);
    o.push(sub(l.tube(mouth, &[w]), 0.03));
    o.push(add(l.ell([0.0, 0.75, -0.05], [2.0, 1.85, 2.15]), 0.15)); // kerchief
    o.push(add(l.sphere([0.0, -1.75, -2.6], cfg.pick(0.42, 0.52)), 0.06));
    o
}

/// Lock of hair, beard or fur through local points: `n` strands side by side that wave and meet at the tip.
/// side: the direction across the lock, w: half width at the root.
pub fn lock(cfg: &Cfg, l: &Local, pts: &[[f64; 3]], side: [f64; 3], w: f64, n: usize, r: (f64, f64), k: f64) -> Vec<Op> {
    let p = spline(&pts.iter().map(|q| l.p(q[0], q[1], q[2])).collect::<Vec<_>>(), 5);
    let s = l.dir(side[0], side[1], side[2]);
    let n = if cfg.fdm { n.div_ceil(2) } else { n };
    let m = p.len();
    let mut o = Vec::new();
    for i in 0..n {
        let u = if n == 1 { 0.0 } else { 2.0 * i as f64 / (n - 1) as f64 - 1.0 };
        let q: Vec<V3> = p
            .iter()
            .enumerate()
            .map(|(j, &q)| {
                let t = j as f64 / (m - 1) as f64;
                q + s * ((u * w * (1.0 - 0.75 * t) + 0.1 * (t * 9.0 + i as f64 * 1.9).sin()) * l.s)
            })
            .collect();
        let rs: Vec<f64> = linspace(cfg.fdm_min(r.0, 0.55), cfg.pick(r.1.max(0.27), 0.5), m).collect();
        o.push(add(Tube::new(&q, &rs, true), k));
    }
    o
}

/// Plait along a line: two rows of lobes leaning together, a tie and a tuft.
pub fn plait(cfg: &Cfg, p: &[V3], out: V3, w: f64) -> Vec<Op> {
    let q = spline(p, 8);
    let n = q.len();
    let mut o = Vec::new();
    let step = w * 0.95;
    let mut run = step;
    for i in 1..n - 5 {
        run += (q[i] - q[i - 1]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        let k = w * (1.0 - 0.22 * i as f64 / n as f64);
        let d = (q[i] - q[i - 1]).unit();
        let m = basis(d, out);
        for s in [-1.0, 1.0] {
            let lean = (d + m.0[0] * (s * 0.62)).unit();
            o.push(add(Ellipsoid(q[i] - m.0[0] * (s * k * 0.45), v(k * 0.62, k * 0.75, k * 0.95), basis(lean, out)), cfg.pick(0.04, 0.12)));
        }
    }
    let (a, e) = (q[n - 6], q[n - 1]);
    let d = (e - a).unit();
    o.push(add(hoop(a, d, w * 0.52, cfg.pick(0.27, 0.4)), 0.04));
    o.push(add(curve(&[a, mix(a, e, 0.5), e], &[w * 0.5, w * 0.68, cfg.pick(0.28, 0.5)]), 0.05));
    o
}

/// Boot or shoe: ankle, direction of the toes, scale.
pub fn shoe(a: V3, fwd: V3, s: f64) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let m = M3([f.cross(UP), f, UP]);
    let q = |y: f64, z: f64| a + f * (y * s) + UP * (z * s);
    vec![
        add(union![0.35 * s; Ellipsoid(q(-0.1, -0.1), v(0.95, 1.05, 1.0) * s, m), Cone(q(0.6, -0.25), q(2.0, -0.5), 0.88 * s, 0.75 * s)], 0.1),
        add(Cuboid(q(0.85, -0.98), v(0.98, 2.15, 0.24) * s, 0.22 * s, m), 0.04),
    ]
}

/// Arm with the sleeve tied up above the elbow, the forearm bare: shoulder, elbow, wrist, scale.
pub fn sleeved(cfg: &Cfg, sh: V3, e: V3, w: V3, s: f64) -> Vec<Op> {
    let d = (e - sh).unit();
    let c = mix(sh, e, 0.72);
    let mut o = vec![
        add(union![0.6 * s; Sphere(sh, 1.42 * s), Cone(sh, c, 1.4 * s, 1.55 * s)], 0.3 * s),
        add(Cone(c, e, 0.95 * s, 0.88 * s), 0.1),
        add(union![0.4 * s; Cone(e, w, 0.86 * s, 0.62 * s), Ellipsoid(mix(e, w, 0.3), v(0.95, 0.95, 1.5) * s, basis(w - e, UP))], 0.2 * s),
        add(hoop(c + d * (0.12 * s), d, 1.32 * s, cfg.pick(0.34, 0.45)), 0.08),
    ];
    // the bunched cloth hangs a little and falls in rolls
    let m = basis(d, UP * -1.0);
    o.push(add(Ellipsoid(c + m.0[1] * (0.75 * s) - d * (0.5 * s), v(1.0, 1.1, 1.1) * s, m), 0.4 * s));
    for (t, tilt) in [(0.18, 0.35), (0.42, -0.35)] {
        let line: Vec<V3> = linspace(-130.0, 130.0, 8).map(|x: f64| {
            let (n, c) = x.to_radians().sin_cos();
            mix(sh, e, t) + (m.0[0] * n - m.0[1] * c) * (1.4 * s) + d * (tilt * n * s)
        }).collect();
        o.push(add(curve(&line, &[0.2, cfg.pick(0.34, 0.42), 0.2]), 0.22 * s));
    }
    o
}

/// Wide sleeve from the shoulder over the elbow to `cut` of the forearm, open at the end with radius `mouth`, its cloth
/// `wall` thick there; then the bare arm to the hand. Returns the parts, the elbow and the wrist.
#[allow(clippy::too_many_arguments)]
pub fn wide_sleeve(cfg: &Cfg, sh: V3, wrist: V3, pole: V3, cut: f64, hand: V3, mouth: f64, wall: f64) -> (Vec<Op>, V3, V3) {
    let (e, w) = two_bone(sh, wrist, 4.1, 3.9, pole);
    (wide_sleeve_on(cfg, [sh, e, w], cut, hand, mouth, wall), e, w)
}

/// `wide_sleeve` on an arm whose shoulder, elbow and wrist are known.
pub fn wide_sleeve_on(cfg: &Cfg, [sh, e, w]: [V3; 3], cut: f64, hand: V3, mouth: f64, wall: f64) -> Vec<Op> {
    let (d1, d2) = ((e - sh).unit(), (w - e).unit());
    let end = mix(e, w, cut);
    let sag = (UP * -1.0 - d2 * -d2[2]) * 0.45;
    let arm = union![0.6; Sphere(sh, 1.6), Cone(sh, e, 1.55, 1.5), Cone(e, end + sag, 1.5, mouth)];
    let (lo, hi) = arm.bbox();
    let along = (d1 + d2).unit();
    let cloth = move |p: V3| {
        let q = p - e;
        // cut square at the opening, creased round the elbow
        smax(arm.at(p) * 0.9 + 0.13 * (-q.dot(q) / 7.0).exp() * (4.4 * q.dot(along)).cos(), (p - end).dot(d2), 0.15)
    };
    vec![
        add(Func(cloth, lo, hi), 0.35),
        sub(Cone(end + sag + d2 * 0.5, end + sag * 0.8 - d2 * 1.0, mouth - wall, mouth - wall - 0.25), 0.1),
        add(hoop(end + sag - d2 * 0.18, d2, mouth - 0.13, cfg.pick(0.3, 0.42)), 0.08),
        add(Cone(e, w, 1.0, 0.7), 0.08),
        add(Cone(w, hand, 0.7, 0.62), 0.2),
    ]
}

/// Tongue of flame, water or leaf: a curve that thins to its tip.
pub fn tongue(cfg: &Cfg, a: V3, lean: V3, h: f64, r: f64) -> Op {
    let p = [a, a + UP * (h * 0.4) - lean * 0.3, a + UP * (h * 0.75) + lean * 0.35, a + UP * h + lean];
    add(curve(&p, &[r, r * 1.05, r * 0.65, cfg.pick(0.28, 0.5)]), 0.15)
}

/// Mouse sitting up with a crumb in its paws, in the frame l (feet at the origin, facing -Y, 2.4 units high). `tail`: points
/// from the rump to the tip.
pub fn mouse(cfg: &Cfg, l: &Local, tail: &[[f64; 3]]) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.15, 0.55], [0.72, 0.75, 0.85]), 0.1),
        add(l.ell([0.0, -0.05, 1.45], [0.55, 0.62, 0.52]), 0.18),
        add(l.cone([0.0, -0.3, 1.4], [0.0, -0.85, 1.28], 0.36, cfg.pick(0.17, 0.3)), 0.12),
        add(l.sphere([0.0, -0.72, 0.72], cfg.pick(0.32, 0.42)), 0.04), // crumb
        add(l.tube(tail, &[cfg.pick(0.33, 0.48), cfg.pick(0.32, 0.48)]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.52, 0.12, 1.98], [0.5, cfg.pick(0.27, 0.38), 0.5], rot(0.0, 0.0, s * 14.0)), 0.06));
        o.push(add(l.cone([s * 0.5, -0.25, 0.85], [s * 0.2, -0.68, 0.8], cfg.pick(0.22, 0.38), cfg.pick(0.2, 0.36)), 0.06));
        o.push(add(l.ell([s * 0.42, -0.5, 0.05], [0.24, 0.45, 0.2]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 0.52, -0.1, 2.02], [0.25, 0.14, 0.25]), 0.04));
            o.push(add(l.sphere([s * 0.3, -0.48, 1.6], 0.13), 0.02));
        }
    }
    o
}

/// A marmot sitting up, 5 mm tall at scale 1, without its arms. `g` stands on the ground and holds the feet, `k` is the
/// same frame leaned over and holds the body. `step`: how far the left foot is ahead of the right one. `turn`: the head
/// against the body.
pub fn marmot(cfg: &Cfg, g: &Local, k: &Local, step: f64, turn: M3) -> Vec<Op> {
    let mm = 1.0 / k.s;
    let mut o = vec![
        add(k.ell([0.0, 0.2, 1.8], [1.4, 1.3, 1.85]), 0.0),
        add(k.ell([0.0, 0.0, 3.2], [1.08, 0.98, 1.15]), 0.3),
        add(g.vine(&[[0.0, 1.0, 0.6], [0.35, 2.0, 0.5], [0.9, 2.7, 0.5]], &[0.6, 0.72, 0.5]), 0.12), // tail
    ];
    for s in [-1.0, 1.0] {
        let y = -0.5 * step * s;
        o.push(add(g.ell([0.95 * s, y - 0.1, 0.95], [0.68, 1.05, 0.95]), 0.15)); // haunch
        o.push(add(g.ell([0.9 * s, y - 1.15, 0.25], [0.48, 0.85, 0.45]), 0.06));
    }

    let h = marmot_head(k, turn);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.05, 1.1, 0.95]), 0.15));
    o.push(add(h.ell([0.0, -0.95, -0.3], [0.64, 0.66, 0.5]), 0.12)); // muzzle
    o.push(add(h.sphere([0.0, -1.52, -0.12], cfg.pick(0.3, 0.5 * mm)), 0.03)); // nose
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.82 * s, 0.3, 0.7], cfg.pick(0.38, 0.5 * mm)), 0.05)); // ear
        o.push(add(h.sphere([0.58 * s, -0.72, 0.32], cfg.pick(0.3, 0.42 * mm)), 0.02)); // eye
        if !cfg.fdm {
            o.push(sub(h.sphere([0.68 * s, -1.0, 0.36], 0.12), 0.02));
        }
    }
    if !cfg.fdm {
        o.push(add(h.cuboid([0.0, -1.3, -0.82], [0.28, 0.24, 0.32], 0.06), 0.03)); // front teeth
    }
    o
}

/// Frame of the head of `marmot`, for a hat: the origin in its middle, 1 to each side.
pub fn marmot_head(k: &Local, turn: M3) -> Local {
    Local::new(k.p(0.0, -0.2, 4.55), k.r * turn, k.s)
}

/// Arm of a `marmot` on side s: shoulder, elbow, paw.
pub fn marmot_arm(cfg: &Cfg, k: &Local, s: f64, elbow: [f64; 3], paw: [f64; 3]) -> Vec<Op> {
    let r = cfg.pick(0.45, 0.52 / k.s);
    vec![
        add(k.cone([0.9 * s, -0.25, 3.1], elbow, 0.56, r), 0.1),
        add(k.cone(elbow, paw, r, r), 0.05),
        add(k.sphere(paw, 0.56), 0.05),
    ]
}

/// Cat asleep in a curl, head on its paws at the front right; lies on z = 0 of l, 6.5 units long.
pub fn sleeping_cat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let arc = |a0: f64, a1: f64, r: f64, z: f64, n: usize| -> Vec<[f64; 3]> {
        linspace(a0, a1, n).map(|a| { let (s, c) = a.to_radians().sin_cos(); [r * 1.2 * c, r * s, z] }).collect()
    };
    let mut o = vec![
        add(union![0.6; l.tube(&arc(200.0, -20.0, 1.45, 1.15, 9), &[1.05, 1.3, 1.45, 1.5, 1.35]), l.ell([0.1, 0.2, 0.8], [2.0, 1.5, 1.1])], 0.1),
        add(l.ell([1.75, -0.75, 1.0], [1.15, 1.2, 1.05]), 0.35), // haunch
        // tail along the front, its tip under the chin
        add(l.tube(&[[2.5, -0.6, 0.55], [2.0, -1.9, 0.5], [0.6, -2.35, 0.5], [-0.7, -2.4, 0.5]], &[cfg.pick(0.5, 0.58), 0.55, cfg.pick(0.52, 0.58), cfg.pick(0.4, 0.5)]), 0.08),
    ];
    // head on its paws, cheek down
    let h = Local(l.p(-1.35, -1.15, 1.35), l.r * rot(12.0, 14.0, -22.0), 0.95);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.3, 1.08, 1.02]), 0.2));
    o.push(add(h.ell([0.0, -0.9, -0.35], [0.64, 0.48, 0.4]), 0.14));
    o.push(add(h.sphere([0.0, -1.36, -0.16], cfg.pick(0.16, 0.26)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([s * 0.75, 0.1, 0.6], [s * 1.12, 0.2, 1.5], 0.55, cfg.pick(0.24, 0.48)), 0.12));
        o.push(sub(h.cone([s * 0.86, -0.38, 0.85], [s * 1.08, -0.12, 1.35], 0.2, 0.1), 0.05));
        if !cfg.fdm {
            // shut eyes
            o.push(sub(h.tube(&[[s * 0.25, -1.08, 0.2], [s * 0.52, -1.02, 0.04], [s * 0.82, -0.82, 0.2]], &[0.1]), 0.03));
        }
        let x = -1.6 + s * 0.5;
        o.push(add(l.cone([x, -1.3, 0.45], [x - 0.15, -2.25, 0.4], 0.48, 0.5), 0.08)); // forepaws
    }
    if !cfg.fdm {
        for a in [150.0, 125.0, 100.0, 75.0, 50.0, 25.0f64] {
            // tabby stripes over the back
            let (s, c) = a.to_radians().sin_cos();
            o.push(sub(l.tube(&[[0.75 * c, 0.75 * s, 2.42], [1.75 * c, 1.5 * s, 2.62], [2.9 * c, 2.45 * s, 2.05], [3.35 * c, 2.85 * s, 1.2]], &[0.1, 0.15, 0.1]), 0.08));
        }
    }
    o
}

/// Gull that has settled on something, head up. Origin at its feet, it faces -y. The beak is wide open, or shut with its tip
/// at (0, -3.05, 2.2).
pub fn gull(cfg: &Cfg, l: &Local, open: bool) -> Vec<Op> {
    let mut o = vec![
        add(union![0.5; l.ell_r([0.0, 0.1, 0.55], [1.1, 1.75, 1.0], rot(-10.0, 0.0, 0.0)), l.cone([0.0, -0.95, 0.95], [0.0, -1.3, 2.1], 0.72, 0.6)], 0.12),
        add(l.ell([0.0, -1.45, 2.4], [0.68, 0.8, 0.66]), 0.12),
        // tail
        add(l.ell_r([0.0, 2.2, 0.75], [0.62, 1.1, cfg.pick(0.3, 0.45)], rot(8.0, 0.0, 0.0)), 0.15),
    ];
    if open {
        o.push(add(l.cone([0.0, -1.95, 2.55], [0.0, -3.0, 3.0], 0.36, cfg.pick(0.25, 0.42)), 0.06));
        o.push(add(l.sphere([0.0, -3.08, 2.86], cfg.pick(0.24, 0.42)), 0.05));
        o.push(add(l.cone([0.0, -1.95, 2.2], [0.0, -2.75, 1.85], 0.33, cfg.pick(0.25, 0.42)), 0.06));
    } else {
        o.push(add(l.cone([0.0, -1.95, 2.4], [0.0, -2.95, 2.3], 0.4, cfg.pick(0.28, 0.42)), 0.06));
        o.push(add(l.sphere([0.0, -3.0, 2.15], cfg.pick(0.24, 0.42)), 0.05));
    }
    for s in [-1.0, 1.0] {
        // folded wings, tips crossed over the tail
        o.push(add(l.ell_r([s * 0.92, 0.35, 0.8], [0.42, 1.55, 0.72], rot(-6.0, 0.0, s * 9.0)), 0.06));
        o.push(add(l.cone([s * 0.75, 1.2, 1.05], [s * 0.28, 2.9, 1.2], 0.42, cfg.pick(0.27, 0.45)), 0.08));
        if !cfg.fdm {
            for z in [0.45, 0.85] {
                o.push(sub(l.tube(&[[s * 1.33, -0.2, z], [s * 1.36, 0.6, z + 0.05], [s * 1.05, 1.5, z + 0.25]], &[0.09]), 0.04));
            }
        }
        o.push(add(l.sphere([s * 0.56, -1.72, 2.6], cfg.pick(0.17, 0.26)), 0.02));
    }
    o
}

/// Closed book: frame with x across, y along the spine side (spine at -x), z through the pages; half sizes.
pub fn book(cfg: &Cfg, l: &Local, e: [f64; 3]) -> Vec<Op> {
    let t = cfg.pick(0.2, 0.34);
    let inset = cfg.pick(1.0, 0.2);
    let mut o = vec![add(l.cuboid([0.08 * inset, 0.0, 0.0], [e[0] - 0.12 * inset, e[1] - 0.18 * inset, e[2] - 0.05], 0.05), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([0.0, 0.0, s * (e[2] - t)], [e[0], e[1], t], 0.1), 0.02));
    }
    o.push(add(l.cuboid([-e[0] + 0.1, 0.0, 0.0], [0.2, e[1], e[2]], 0.15), 0.04));
    for y in [-0.6, 0.0, 0.6] {
        let y = y * e[1];
        o.push(add(l.cone([-e[0] - 0.05, y, -e[2] + 0.2], [-e[0] - 0.05, y, e[2] - 0.2], cfg.pick(0.17, 0.27), cfg.pick(0.17, 0.27)), 0.04));
    }
    if !cfg.fdm {
        let mut z = -e[2] + 2.0 * t + 0.12;
        while z < e[2] - 2.0 * t - 0.05 {
            // page edges
            let (x, y) = (e[0] - 0.02, e[1] - 0.16);
            o.push(sub(l.tube(&[[-x + 0.4, -y, z], [x, -y, z]], &[0.05]), 0.02));
            o.push(sub(l.tube(&[[x, -y, z], [x, y, z]], &[0.05]), 0.02));
            o.push(sub(l.tube(&[[x, y, z], [-x + 0.4, y, z]], &[0.05]), 0.02));
            z += 0.34;
        }
    }
    o
}

/// Ground over the base top: `relief(x, y)` mm above it, level with the bevel at the edge.
pub fn ground(r_top: f64, max: f64, relief: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> Op {
    let f = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let e = ((r_top - 0.15 - r) / 1.2).clamp(0.0, 1.0);
        let t = relief(p[0], p[1]) * e * (2.0 - e);
        (0.75 * (p[2] - H - t)).max(r - r_top)
    };
    add(Func(f, v(-r_top, -r_top, H - 0.8), v(r_top, r_top, H + max)), 0.0)
}

/// Field round the parts, cut off below the base top.
pub fn field(cfg: &Cfg, ops: &[Op], vox: f64) -> Field {
    let (lo, hi) = ops_bounds(ops);
    let mut f = Field::new(v(lo[0] - 0.6, lo[1] - 0.6, H - 0.7), hi + V3::splat(0.6), cfg.vox(vox));
    f.apply_ops(ops);
    f
}

/// The figure on its beveled base. An error if a part floats.
pub fn finish(cfg: &Cfg, mut f: Field, diam: f64) -> Result<Manifold> {
    let r = base_dims(diam).0 - 0.1;
    let grow = cfg.pick(0.02, 0.03);
    f.map(|p, d| (d - grow).max(H - 0.6 - p[2]).max(p[0].hypot(p[1]) - r));
    f.fill_voids();
    let mut parts = Manifold::batch_union(&[f.to_solid()?, bevel_base(diam, cfg)]).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    for p in parts.iter().skip(1).filter(|p| p.volume() > 0.15) {
        let b = p.bounding_box().ok_or("empty part")?;
        return Err(format!("loose part of {:.2} mm3 at {:?} to {:?}", p.volume(), b.min(), b.max()).into());
    }
    Ok(parts.swap_remove(0))
}

/// Tufts of fur over a finished body. Rays leave the points `axis` at right angles to it; where they meet the surface
/// a tuft lies down along `flow(point, outward)`. `keep` leaves out places. size: (radius, length).
pub fn pelt(cfg: &Cfg, f: &Field, axis: &[V3], step: f64, size: (f64, f64), seed: u64, flow: impl Fn(V3, V3) -> V3, keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let step = step * cfg.pick(1.0, 1.7);
    let p = spline(axis, 8);
    let mut o = Vec::new();
    let mut run = 0.0;
    let mut row = 0;
    for i in 1..p.len() {
        run += (p[i] - p[i - 1]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        row += 1;
        let b = basis(p[i] - p[i - 1], v(0.01, 0.02, 1.0));
        let r0 = f.surface_point(p[i], b.0[1], 7.0).map_or(2.0, |q| (q - p[i]).len());
        let n = ((TAU * r0 / step) as usize).max(5);
        for k in 0..n {
            let a = TAU * (k as f64 + 0.5 * (row % 2) as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
            let out = b.0[1] * a.cos() + b.0[0] * a.sin();
            let Some(q) = f.surface_point(p[i] + (p[i] - p[i - 1]).unit() * rng.uniform(-0.25, 0.25), out, 7.0) else { continue };
            if !keep(q) {
                continue;
            }
            let d = flow(q, out).unit();
            let (r, l) = (size.0 * cfg.pick(1.0, 1.55), size.1 * rng.uniform(0.8, 1.2));
            let e = q + d * l + out * (0.12 * l);
            o.push(add(Tube::new(&[q - out * (0.4 * r), mix(q, e, 0.5) + out * 0.05, e], &[r, r, cfg.pick(r * 0.93, 0.5)], true), cfg.pick(0.1, 0.22)));
        }
    }
    o
}

/// Boulder with flat, slightly worn faces: about an ellipsoid of the given radii, its top level at full height.
pub fn boulder(c: V3, r: V3, m: M3, seed: u64) -> impl Prim {
    let mut rng = Rng::new(seed);
    let mut planes = vec![(UP, 1.0)];
    for i in 0..16 {
        // spread evenly over the sphere, then shaken
        let z = 1.0 - (i as f64 + 0.5) / 8.0;
        let (a, q) = (2.4 * i as f64 + rng.uniform(-0.35, 0.35), (1.0 - z * z).sqrt());
        planes.push((v(q * a.cos(), q * a.sin(), z + rng.uniform(-0.15, 0.15)).unit(), rng.uniform(0.8, 0.95)));
    }
    let planes: Vec<(V3, f64)> = planes.into_iter().map(|(n, k)| (n, k * n.zip(r, |a, r| a * r).len())).collect();
    let worn = Noise3::new(0.9, seed);
    let e = m.extent(r * 1.35);
    Func(move |p: V3| {
        let q = m.inv(p - c);
        planes.iter().map(|(n, k)| n.dot(q) - k).fold(-1e3, |a, b| smax(a, b, 0.25)) + 0.09 * worn.at(p)
    }, c - e, c + e)
}

/// Ring of iron or rope lying in any direction.
pub fn hoop(c: V3, axis: V3, r: f64, t: f64) -> Ring {
    Ring(c, axis.unit(), r, t)
}

/// Angles of n items round a circle, the first at `a0` (radians).
pub fn round(n: usize, a0: f64) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| a0 + 2.0 * PI * i as f64 / n as f64)
}
