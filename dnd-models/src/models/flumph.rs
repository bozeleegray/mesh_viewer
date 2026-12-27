//! Flumph, Small, 25 mm base: a gentle floating saucer of flesh that has found a miner's lantern and lights the way with
//! it, a little one held close in the crook of another tentacle. A flowstone pillar carries the print; two tentacles
//! wind round it, the others trail behind in the drift. Base: rocky, with the miner's pickaxe.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::place::Disc;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 1128;

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Distance along a circle of radius r from azimuth a to the nearest of n joints, the first at azimuth `at`.
fn joint(a: f64, n: f64, at: f64, r: f64) -> f64 {
    let u = (a - at) * n / TAU;
    (u - u.round()).abs() * TAU / n * r
}

/// The body: a domed shell of plates round the mouth, and a soft frill that ripples and droops. Unit: the body of the
/// grown one, whose frill has a radius of 7.6 mm.
#[derive(Clone, Copy)]
struct Body {
    c: V3,
    r: M3,
    s: f64,
    fdm: bool,
}

impl Body {
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.r * v(x, y, z) * self.s
    }
    fn dir(&self, x: f64, y: f64, z: f64) -> V3 {
        self.r * v(x, y, z)
    }
    /// Height of the shell over the plane of the body.
    fn crown(r: f64) -> f64 {
        3.3 * (1.0 - (r / 6.1).powi(2)).max(0.0).powf(0.8)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.r.inv(p - self.c) / self.s;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let small = self.s < 0.7;
        // shell: a ring of eight plates, then a ring of sixteen, each a rounded swelling
        let mut dome = Self::crown(r);
        if r > 1.7 {
            let g = if small { 0.5 } else if self.fdm { 0.36 } else { 0.26 };
            let deep = if small { 0.45 } else { 0.34 };
            let (n, at, r0, r1) = if r < 3.95 || small { (8.0, PI / 8.0, 1.9, if small { 5.4 } else { 3.95 }) } else { (16.0, 0.0, 3.95, 5.75) };
            let e = smin(joint(a, n, at, r), (r - r0).abs().min((r - r1).abs()), 0.5).max(0.0);
            let fade = 1.0 - smooth(5.7, 6.0, r);
            let swell = 0.4 * (1.0 - (1.0 - (e / 1.0).min(1.0)).powi(2));
            dome += fade * (swell - deep * (1.0 - smooth(0.4 * g, g, e)));
        }
        let belly = 1.5 * (1.0 - (r / 6.0).powi(2)).max(0.0).powf(0.7);
        let shell = smax(q[2] - dome, -q[2] - belly, 0.3).max(r - 6.2) * 0.8;
        // frill: one sheet of even thickness, its waves growing toward the edge
        let n = if small { 6.0 } else { 9.0 };
        let grow = smooth(4.6, 7.4, r);
        let wave = (n * a + 0.5).sin() + 0.35 * (2.0 * a + 1.0).sin();
        let amp = if self.fdm { 0.4 } else { 0.62 } * grow; // FDM: flatter waves keep the sheet thick
        let mid = amp * wave - 1.5 * smooth(5.0, 8.4, r);
        let slope = (amp * n * (n * a + 0.5).cos() / r.max(2.0)).hypot(0.55 * grow);
        let half = if small { if self.fdm { 2.0 } else { 1.12 } } else if self.fdm { 0.88 } else { 0.47 };
        let edge = r - 7.45 - 0.28 * (n * a + 0.5).cos();
        let pleat = if small || self.fdm { 0.0 } else { 0.07 * (36.0 * a).cos() * smooth(6.0, 6.6, r) * (1.0 - smooth(7.0, 7.4, r)) };
        let sheet = smax(((q[2] - mid).abs() - half - pleat) / (1.0 + slope * slope).sqrt(), edge, if self.fdm { 1.7 * half } else { 0.35 });
        self.s * smin(shell, sheet, 0.45)
    }
    fn prim(self) -> impl Prim + 'static {
        let e = V3::splat(8.4 * self.s);
        Func(move |p| self.at(p), self.c - e, self.c + e)
    }
}

/// Tentacle or eyestalk along a smooth curve: tapering, with or without rings of skin across it.
struct Arm {
    line: Vec<V3>,
    run: Vec<f64>,
    ra: f64,
    rb: f64,
    /// Depth of the rings.
    fold: f64,
}

impl Arm {
    fn new(pts: &[V3], ra: f64, rb: f64, fold: f64) -> Arm {
        let line = spline(pts, 9);
        let mut run = vec![0.0];
        for w in line.windows(2) {
            run.push(run[run.len() - 1] + (w[1] - w[0]).len());
        }
        Arm { line, run, ra, rb, fold }
    }
    fn radius(&self, s: f64) -> f64 {
        let t = s / self.run[self.run.len() - 1];
        self.rb + (self.ra - self.rb) * (1.0 - t).powf(1.35)
    }
}

impl Prim for Arm {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.line.iter().fold((self.line[0], self.line[0]), |(l, h), &p| (l.min(p), h.max(p)));
        (lo - V3::splat(self.ra + 0.1), hi + V3::splat(self.ra + 0.1))
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = (f64::INFINITY, 0.0);
        for (i, w) in self.line.windows(2).enumerate() {
            let d = w[1] - w[0];
            let t = ((p - w[0]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let r = (p - w[0] - d * t).len();
            let s = self.run[i] + (self.run[i + 1] - self.run[i]) * t;
            let e = r - self.radius(s);
            if e < best.0 {
                best = (e, s);
            }
        }
        best.0 + self.fold * (TAU * best.1 / 0.7).cos()
    }
}

/// Suckers along the inner side of a tentacle (toward the axis through `mid`), over its lower part.
fn suckers(o: &mut Vec<Op>, arm: &Arm, mid: V3) {
    let total = arm.run[arm.run.len() - 1];
    let mut s = 0.34 * total;
    while s < total - 1.6 {
        let i = arm.run.partition_point(|&x| x < s).clamp(1, arm.line.len() - 1);
        let (q, w) = (arm.line[i], (arm.line[i] - arm.line[i - 1]).unit());
        let d = mid - q;
        let d = v(d[0], d[1], 0.0) + UP * 0.2;
        let d = (d - w * d.dot(w)).unit();
        let r = arm.radius(s);
        o.push(add(Ellipsoid(q + d * r, v(0.34, 0.34, 0.2), basis(d, w)), 0.04));
        s += 0.95;
    }
}

/// The spines round the end of a tentacle.
fn spines(o: &mut Vec<Op>, pts: &[V3], r: f64, cfg: &Cfg) {
    let line = spline(pts, 9);
    let n = line.len() - 1;
    if cfg.fdm {
        return;
    }
    for (i, back) in [2usize, 7].into_iter().enumerate() {
        let (q, w) = (line[n - back], (line[n - back + 1] - line[n - back]).unit());
        let f = basis(w, UP + v(0.3, 0.2, 0.0));
        for k in 0..3 {
            let th = TAU * k as f64 / 3.0 + i as f64 * 1.05;
            let d = (f.0[0] * th.cos() + f.0[1] * th.sin() + w * 0.5).unit();
            o.push(add(Cone(q + d * r * 0.4, q + d * (r + 0.6), 0.46, 0.22), 0.06));
        }
    }
}

/// Eye on its stalk: a ball in a hood of skin that leaves an almond open; ringed iris, drilled pupil.
fn eye(o: &mut Vec<Op>, c: V3, look: V3, r: f64, tilt: f64, cfg: &Cfg) {
    let g = look.unit();
    let m = basis(g, UP); // local x: across, y: up, z: the gaze
    let m = M3([m.0[0] * tilt.cos() + m.0[1] * tilt.sin(), m.0[1] * tilt.cos() - m.0[0] * tilt.sin(), m.0[2]]);
    let skin = cfg.pick(0.3, 0.42) * r / 1.55;
    let lid = move |p: V3| {
        let q = m.inv(p - c);
        let u = q / (q.len() + 1e-9);
        let open = if q[2] > 0.0 { 1.0 - (u[0] / 0.86).hypot(u[1] / 0.7) } else { -0.5 };
        let brow = 0.12 * r * (1.0 - ((q[1] - 0.72 * r).abs() / (0.3 * r)).min(1.0)) * smooth(0.0, 0.5 * r, q[2]);
        smax(q.len() - r - skin - brow, open * 0.7 * r, 0.15)
    };
    o.push(add(Sphere(c, r), 0.0));
    let e = V3::splat(1.5 * r);
    o.push(add(Func(lid, c - e, c + e), 0.03));
    let f = c + g * r;
    o.push(sub(Ring(f - g * (0.12 * r), g, 0.5 * r, 0.075 * r), 0.03));
    o.push(sub(Sphere(f + g * (0.1 * r), 0.31 * r), 0.03));
}

/// Mouth in the middle of the crown: pursed lips with folds.
fn mouth(o: &mut Vec<Op>, b: &Body, cfg: &Cfg) {
    let (s, up) = (b.s, b.dir(0.0, 0.0, 1.0));
    o.push(add(Ring(b.p(0.0, 0.0, 3.45), up, 1.2 * s, 0.62 * s), 0.12 * s));
    o.push(sub(Ellipsoid(b.p(0.0, 0.0, 3.9), v(0.62, 0.62, 1.5) * s, b.r), 0.15 * s));
    if s < 0.7 {
        return;
    }
    let n = cfg.pick(11.0, 7.0) as usize;
    for i in 0..n {
        let (y, x) = (TAU * i as f64 / n as f64).sin_cos();
        o.push(sub(Cone(b.p(0.4 * x, 0.4 * y, 4.1), b.p(1.7 * x, 1.7 * y, 3.98), cfg.pick(0.13, 0.2), cfg.pick(0.1, 0.16)), 0.1));
    }
}

/// Mushroom with a gilled cap; `lean` moves the cap.
fn mushroom(o: &mut Vec<Op>, x: f64, y: f64, h: f64, tall: f64, r: f64, lean: (f64, f64), cfg: &Cfg) {
    let top = v(x + lean.0, y + lean.1, h + tall);
    let stalk = spline(&[v(x, y, h - 0.3), v(x + 0.15 * lean.0, y + 0.15 * lean.1, h + 0.5 * tall), top], 5);
    let rs: Vec<f64> = linspace(0.0, 1.0, stalk.len()).map(|t| cfg.r_haft(0.34 * r) * (1.25 - 0.25 * smooth(0.0, 0.4, t))).collect();
    o.push(add(Tube::new(&stalk, &rs, false), 0.2));
    let fr = basis(v(lean.0 * 0.5, lean.1 * 0.5, tall), v(0.0, 1.0, 0.0));
    let gills = cfg.pick(0.08, 0.0);
    let cap = move |p: V3| {
        let q = fr.inv(p - top);
        let (a, d) = (q[1].atan2(q[0]), q[0].hypot(q[1]));
        let dome = (d / r).hypot(q[2].max(0.0) / (0.85 * r)) - 1.0;
        let under = -q[2] - 0.3 * r - gills * (18.0 * a).cos() * smooth(0.3 * r, 0.6 * r, d);
        let nub = v(d, 0.0, q[2] - 0.72 * r).len() - 0.32 * r;
        smax(smin(dome * 0.8 * r, nub, 0.2 * r), under, 0.12)
    };
    let e = V3::splat(1.3 * r);
    o.push(add(Func(cap, top - e, top + e), 0.05));
    if !cfg.fdm {
        for (i, a) in [0.4f64, 1.7, 2.9, 4.0, 5.3].into_iter().enumerate() {
            let t = if i % 2 == 0 { 0.65f64 } else { 0.4 };
            let q = top + fr * v(r * t.sin() * a.cos() * 1.05, r * t.sin() * a.sin() * 1.05, 0.85 * r * t.cos());
            o.push(add(Sphere(q, 0.15 * r), 0.03));
        }
    }
}

/// Dripstone: stacked skirts of flowstone with flutes, along an axis from a to b.
fn dripstone(a: V3, b: V3, rs: [f64; 5], step: f64, seed: u64) -> impl Prim + 'static {
    let nz = Noise3::new(2.4, seed);
    let ax = b - a;
    let at = move |p: V3| {
        let t = ((p[2] - a[2]) / ax[2]).clamp(0.0, 1.0);
        let c = a + ax * t;
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let phi = y.atan2(x);
        let r = interp(t, &[0.0, 0.2, 0.5, 0.8, 1.0], &rs);
        let w = (p[2] - a[2] + 0.35 * nz.at(p) + 0.14 * (5.0 * phi).sin()) / step;
        let w = w - w.floor();
        let skirt = 0.17 * r.min(2.2) * (1.0 - w).powi(2) * smooth(0.0, 0.12, w);
        let flute = 0.055 * r.min(3.0) * (9.0 * phi + 2.0 * nz.at(p)).sin();
        let side = (x.hypot(y) - r - skirt - flute - 0.12 * nz.at(p * 1.7)) * 0.75;
        smax(side, p[2] - b[2], 0.5)
    };
    let e = v(rs[0] * 1.35 + 0.3, rs[0] * 1.35 + 0.3, 0.0);
    Func(at, a.min(b) - e, a.max(b) + e)
}

/// Miner's lantern hanging from `top`: ring, hipped roof, four posts, a flame behind the panes, foot.
fn lantern(o: &mut Vec<Op>, top: V3, turn: f64, cfg: &Cfg) {
    let m = rot(4.0, -5.0, turn);
    let p = |x: f64, y: f64, z: f64| top + m * v(x, y, z);
    let post = cfg.pick(0.32, 0.5);
    o.push(add(Ring(p(0.0, 0.0, -0.75), m.0[0], 0.8, cfg.r_haft(0.4)), 0.05));
    o.push(add(Disc::new(p(0.0, 0.0, -1.9), p(0.0, 0.0, -1.3), 0.75, 0.55), 0.05));
    let roof = move |q: V3| {
        let l = m.inv(q - top);
        let z = (-1.75 - l[2]) / 0.85; // 0 at the top of the roof, 1 at the eaves
        let half = 0.55 + 1.25 * z.clamp(0.0, 1.0).powf(1.3);
        smax((l[0].abs().max(l[1].abs()) - half) * 0.7, (l[2] + 1.75).max(-3.25 - l[2]), 0.12)
    };
    o.push(add(Func(roof, top - V3::splat(3.4), top + V3::splat(2.0)), 0.03));
    o.push(add(Cuboid(p(0.0, 0.0, -4.3), v(1.0, 1.0, 1.5), 0.1, m), 0.0)); // panes
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        o.push(add(Cuboid(p(1.08 * x, 1.08 * y, -4.3), v(post, post, 1.5), 0.08, m), 0.02));
    }
    for r in [m, m * rot(0.0, 0.0, 90.0)] {
        let q = |s: f64, z: f64| top + m * v(0.0, 0.0, z) + r.0[1] * (s * 1.02);
        for s in [-1.0, 1.0] {
            o.push(add(Ellipsoid(q(s, -4.65), v(0.42, 0.28, 0.55), r), 0.05)); // flame seen through each pane
            o.push(add(Cone(q(s, -4.4), q(s, -3.6), 0.3, 0.16), 0.08));
        }
    }
    o.push(add(Cuboid(p(0.0, 0.0, -5.75), v(1.6, 1.6, 0.35), 0.12, m), 0.03));
    o.push(add(Cuboid(p(0.0, 0.0, -6.1), v(1.25, 1.25, 0.25), 0.1, m), 0.03));
}

fn scenery(cfg: &Cfg, h: f64, seat: V3, little: V3) -> Vec<Op> {
    let mut o = vec![add(dripstone(v(0.6, 1.9, h - 0.3), seat, [4.1, 2.7, 1.9, 1.5, 1.7], 1.75, SEED), 0.0)];
    o.push(add(dripstone(v(little[0] - 0.3, little[1] + 0.4, h - 0.3), little, [2.2, 1.5, 1.1, 0.85, 0.8], 1.2, SEED + 1), 0.5));
    o.push(add(dripstone(v(5.6, 6.6, h - 0.3), v(5.9, 6.9, h + 5.2), [2.3, 1.7, 1.2, 0.8, 0.5], 1.2, SEED + 2), 0.5));
    o.push(add(dripstone(v(-2.6, 8.6, h - 0.3), v(-2.7, 8.8, h + 2.9), [1.8, 1.3, 1.0, 0.7, 0.5], 0.95, SEED + 3), 0.5));
    for (x, y, t, r, l) in [(9.0, 0.4, 3.1, 1.5, (0.4, -0.2)), (9.6, 3.0, 1.9, 1.05, (0.3, 0.3)), (7.4, -1.6, 1.6, 0.95, (-0.1, -0.4)), (-8.6, 4.2, 3.4, 1.55, (-0.3, 0.3)), (-9.6, 1.9, 1.8, 1.0, (-0.3, -0.2)), (-6.5, 6.7, 1.9, 1.05, (-0.1, 0.4))] {
        mushroom(&mut o, x, y, h, t, r, l, cfg);
    }
    // the miner's pickaxe, dropped in front: haft, eye, curved head
    let (a, b) = (v(-2.9, -10.0, h + 0.55), v(3.0, -7.3, h + 0.75));
    let d = (b - a).unit();
    let n = v(-d[1], d[0], 0.0);
    o.push(add(Tube::new(&[a, (a + b) / 2.0, b], &[0.55, 0.47, 0.5], false), 0.08));
    o.push(add(Cuboid(b - d * 0.35, v(0.7, 0.75, 0.6), 0.12, basis(UP, n)), 0.05));
    let head = spline(&[b - d * 1.75 + n * 2.9, b - d * 0.6 + n * 1.6, b - d * 0.3, b - d * 0.6 - n * 1.6, b - d * 1.75 - n * 2.6], 5);
    let rs: Vec<f64> = linspace(-1.0, 1.0, head.len()).map(|t: f64| 0.62 - 0.36 * t.abs().powf(1.5)).map(|r| cfg.r_feature(r)).collect();
    o.push(add(Tube::new(&head, &rs, true), 0.05));
    let nz = Arc::new(Noise3::new(1.1, SEED + 5));
    for (x, y, r) in [(-8.9, -4.4, 1.2), (-7.4, -7.0, 0.8), (8.3, -5.6, 1.1), (6.7, -8.0, 0.7), (1.5, 9.9, 0.9), (9.0, 5.9, 0.8), (-4.6, -9.2, 0.6)] {
        let nz = nz.clone();
        o.push(add(Displace(Ellipsoid(v(x, y, h), v(r, 0.8 * r, 0.75 * r), rot(0.0, 0.0, 50.0 * x)), move |p: V3| 0.3 * nz.at(p), 0.3), 0.15));
    }
    o
}

/// A tentacle that hangs from the body, swings with the drift and curls up at the end.
fn trailing(root: V3, out: V3, low: f64, reach: f64, turn: f64) -> Vec<V3> {
    let side = v(-out[1], out[0], 0.0) * turn;
    let drop = root[2] - low;
    let at = |o: f64, s: f64, z: f64| v(root[0], root[1], low + drop * z) + out * o + side * s;
    let end = at(reach, 0.9, 0.0);
    let curl = |a: f64, r: f64| end + (out * a.sin() + side * (0.35 * a.sin())) * r + UP * (r - r * a.cos());
    let mut p = vec![root, at(0.25 * reach, -0.6, 0.72), at(0.3 * reach, 0.8, 0.38), at(0.62 * reach, 1.3, 0.1)];
    p.extend([curl(0.0, 1.35), curl(1.4, 1.35), curl(2.7, 1.15), curl(4.0, 0.75)]);
    p
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (radius, h, _) = base_dims(DIAM);
    let big = Body { c: v(0.2, 1.2, h + 13.2), r: rot(20.0, 6.0, 0.0), s: 1.0, fdm: cfg.fdm };
    let tiny = Body { c: v(-6.4, -5.3, h + 6.2), r: rot(4.0, -14.0, 0.0), s: 0.42, fdm: cfg.fdm };
    let g = scenery(cfg, h, big.p(0.0, 0.0, -0.6), tiny.p(0.0, 0.0, -0.3));

    let mut o = g;
    let mut late = Vec::new(); // spines, eyes and mouths: after the skin has been blended
    let (ra, rb) = (cfg.pick(0.92, 0.95), cfg.pick(0.47, 0.63));
    let mut arm = |pts: &[V3], a: f64, b: f64, spiny: bool| {
        let one = Arm::new(pts, a, b, 0.0);
        if spiny {
            if !cfg.fdm {
                suckers(&mut late, &one, big.c);
            }
            spines(&mut late, pts, b, cfg);
        }
        o.push(add(one, 0.1));
    };
    let root = |a: f64, r: f64| big.p(r * a.to_radians().cos(), r * a.to_radians().sin(), -0.9);

    // the arm with the lantern: out under the frill, up, and a hook at the end for the ring
    let hang = v(6.3, -7.6, h + 9.3);
    let r0 = root(-48.0, 4.4);
    arm(&[r0, v(4.7, -4.2, h + 6.9), v(6.3, -6.2, h + 5.7), v(8.6, -7.6, h + 7.0), v(8.5, -7.9, h + 9.2), hang + v(0.9, -0.1, 0.55), hang + v(-0.2, 0.0, -0.15), hang + v(-1.1, 0.1, 0.4), hang + v(-1.4, 0.2, 1.3)], ra + 0.08, rb + 0.08, false);
    // the arm round the little one: behind it, then across its front below the frill
    let t = tiny.c;
    arm(&[root(-140.0, 4.4), v(-4.0, -2.6, h + 6.6), v(-6.0, -2.7, h + 4.3), v(-8.2, -3.8, h + 3.5), v(-8.5, -5.9, h + 3.2), v(-7.0, -7.2, h + 3.1), v(-5.2, -6.8, h + 3.5), v(-4.6, -5.9, h + 4.0)], ra + 0.05, rb, true);
    // two wound round the pillar
    for (a0, turn, low, n) in [(-95.0, 1.0, 1.2, 10), (75.0, 1.0, 2.9, 9)] {
        let mut pts = vec![root(a0, 3.2)];
        for i in 0..n {
            let u = i as f64 / (n - 1) as f64;
            let z = 9.4 + (low - 9.4) * u;
            let k = (z + 0.3) / (big.c[2] - 0.6 - h);
            let c = v(0.6, 1.9, 0.0) * (1.0 - k) + v(big.c[0], big.c[1], 0.0) * k;
            let a = f64::to_radians(a0 + turn * (20.0 + 400.0 * u));
            let r = interp(k, &[0.0, 0.2, 0.5, 0.8, 1.0], &[4.1, 2.7, 1.9, 1.5, 1.7]) + 0.55;
            pts.push(v(c[0] + r * a.cos(), c[1] + r * a.sin(), h + z));
        }
        arm(&pts, ra - 0.12, rb, false);
    }
    // the rest trail in the drift
    let rest: &[(f64, f64, f64, f64, f64)] = &[(-75.0, 4.6, 1.3, 1.0, 1.0), (-12.0, 4.6, 3.0, 2.0, -1.0), (25.0, 4.7, 1.3, 2.2, 1.0), (58.0, 4.6, 4.4, 3.0, -1.0), (95.0, 4.7, 1.5, 3.2, 1.0), (128.0, 4.6, 4.0, 3.0, 1.0), (160.0, 4.7, 1.4, 2.2, -1.0), (195.0, 4.6, 3.8, 1.6, 1.0)];
    for &(a, r, low, reach, turn) in rest {
        let q = root(a, r);
        let out = (v(q[0] - big.c[0], q[1] - big.c[1], 0.0).unit() + v(0.0, 0.35, 0.0)).unit();
        arm(&trailing(q, out, h + low, reach, turn), ra, rb, true);
    }
    // the little one's own, short and thin
    let thin = cfg.pick(0.46, 0.62);
    for a in [-100.0, -40.0, 20.0, 80.0, 140.0, 200.0] {
        let (y, x) = f64::to_radians(a).sin_cos();
        let q = tiny.p(3.6 * x, 3.6 * y, -0.6);
        arm(&[q, q + v(0.35 * x, 0.35 * y, -1.1), q + v(-0.1 * x, -0.1 * y, -2.1), q + v(0.8 * x, 0.8 * y, -2.9)], thin + 0.08, thin, false);
    }
    // jets under the frill: the nozzles it drifts on (resin)
    for i in 0..cfg.pick(7.0, 0.0) as usize {
        let a = TAU * (i as f64 + 0.35) / 7.0;
        let (a0, a1) = (big.p(5.6 * a.cos(), 5.6 * a.sin(), -0.8), big.p(6.0 * a.cos(), 6.0 * a.sin(), -2.3));
        o.push(add(Disc::new(a0, a1, 0.7, 0.95), 0.2));
        o.push(sub(Sphere(a1 + (a1 - a0) * 0.12, 0.5), 0.08));
    }
    o.push(add(big.prim(), 0.25));
    o.push(add(tiny.prim(), 0.15));

    // eyestalks: the grown one watches the way ahead and the little one; the little one looks up at it
    let mut crown = 0.0f64;
    let stalk = |o: &mut Vec<Op>, b: &Body, x: f64, tip: V3, look: V3, r: f64, w: (f64, f64)| {
        let r2 = x.abs().hypot(1.6);
        let foot = b.p(x, -1.6, Body::crown(r2) - 0.3);
        let up = b.dir(0.25 * x.signum(), 0.1, 1.0);
        let l = (tip - foot).len();
        let pts = [foot, foot + up * (0.35 * l), tip - UP * (0.35 * l) - look.unit() * (0.22 * l), tip - look.unit() * (0.3 * r) - UP * (0.5 * r)];
        o.push(add(Ring(foot + up * (0.45 * b.s), up.unit(), w.0 * 1.02, 0.36 * b.s.max(0.75)), 0.12));
        o.push(add(Arm::new(&pts, w.0, w.1, cfg.pick(0.04, 0.0)), 0.22 * b.s));
    };
    for (x, tip, look, r, tilt) in [(3.0, v(4.0, -2.9, h + 21.6), v(0.12, -1.0, -0.12), 1.6, 0.12), (-3.0, v(-4.1, -3.4, h + 20.6), v(-0.12, -1.0, -0.42), 1.6, -0.14)] {
        stalk(&mut o, &big, x, tip, look, r, (0.95, 0.6));
        eye(&mut late, tip, look, r, tilt, cfg);
        crown = crown.max(tip[2] + r + cfg.pick(0.3, 0.42) - h); // with the hood of skin
    }
    for (x, tip, look, tilt) in [(2.7, t + v(1.45, -1.15, 3.5), v(0.45, -1.0, 0.45), 0.1), (-2.7, t + v(-1.35, -1.0, 3.9), v(0.25, -1.0, 0.4), -0.1)] {
        stalk(&mut o, &tiny, x, tip, look, 0.92, (0.56, cfg.pick(0.47, 0.54)));
        eye(&mut late, tip, look, 0.92, tilt, cfg);
    }
    mouth(&mut late, &big, cfg);
    mouth(&mut late, &tiny, cfg);
    lantern(&mut late, hang, 24.0, cfg);
    o.extend(late);

    let mut f = Field::from_ops(&o, cfg.vox(0.122), 0.6);
    f.map(|p, d| {
        let low = if p[2] < h + 0.5 { p[0].hypot(p[1]) - (radius - 1.2) } else { f64::NEG_INFINITY };
        d.max(h - 0.6 - p[2]).max(low)
    });
    f.fill_voids();
    let solid = textured_base(DIAM, Style::Rocky, SEED, cfg)?.union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}
