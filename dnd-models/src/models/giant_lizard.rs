//! Giant Lizard, Large, 50 mm base: a goblin tried to saddle it by the tail, and the tail came off. The goblin sits on
//! the paving with the thrashing tail in its arms; the lizard comes back for it, head first down a broken column.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, smoothstep, tangents, v, M3, UP, V3};
use crate::kits::common::arclen;
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::place::{two_bone, Disc, Local};
use crate::kits::prims::Stone;
use crate::kits::undead::{spline, taper};
use crate::noise::{hide, Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 58;
/// Top of the base.
const H: f64 = 3.6;
/// Axis and radius of the column.
const COL: V3 = v(4.6, 6.4, 0.0);
const COL_R: f64 = 6.0;

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Point beside the column: degrees from its front toward +x, height over the base, distance from its axis.
fn col(deg: f64, z: f64, r: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    a(COL[0] + r * s, COL[1] - r * c, z)
}
/// Away from the column's axis.
fn out(p: V3) -> V3 {
    v(p[0] - COL[0], p[1] - COL[1], 0.0).unit()
}
/// The point at the same height, r from the axis.
fn onto(p: V3, r: f64) -> V3 {
    let n = out(p);
    v(COL[0] + n[0] * r, COL[1] + n[1] * r, p[2])
}

// ------------------------------------------------------------------ a body swept along a line

/// Center line with a frame and an elliptical section at every point.
#[derive(Clone)]
struct Sweep {
    line: Vec<V3>,
    /// Columns: left, back (dorsal), along the line.
    m: Vec<M3>,
    /// Half width and half depth.
    r: Vec<[f64; 2]>,
    run: Vec<f64>,
    /// How far the two ends bulge.
    cap: [f64; 2],
}

impl Sweep {
    /// `pts`: points with the direction of the back there. `sec`: (share of the length, half width, half depth).
    fn new(pts: &[(V3, V3)], sec: &[[f64; 3]], cap: [f64; 2]) -> Sweep {
        let line = spline(&pts.iter().map(|p| p.0).collect::<Vec<_>>(), 10);
        let back = spline(&pts.iter().map(|p| p.1).collect::<Vec<_>>(), 10);
        let run = arclen(&line);
        let len = run[run.len() - 1];
        let m = tangents(&line).iter().zip(&back).map(|(t, b)| basis(*t, *b)).collect();
        let [u, w, h] = [0, 1, 2].map(|k| sec.iter().map(|s| s[k]).collect::<Vec<_>>());
        let r = run.iter().map(|s| [interp(s / len, &u, &w), interp(s / len, &u, &h)]).collect();
        Sweep { line, m, r, run, cap }
    }
    fn len(&self) -> f64 {
        self.run[self.run.len() - 1]
    }
    /// Index of the segment and the share of it at a distance along the line.
    fn seg(&self, s: f64) -> (usize, f64) {
        let i = self.run.partition_point(|&x| x < s).clamp(1, self.line.len() - 1) - 1;
        (i, ((s - self.run[i]) / (self.run[i + 1] - self.run[i])).clamp(0.0, 1.0))
    }
    /// Center, frame and section at a distance along the line.
    fn at(&self, s: f64) -> (V3, M3, [f64; 2]) {
        let (i, t) = self.seg(s);
        self.mix(i, t)
    }
    fn mix(&self, i: usize, t: f64) -> (V3, M3, [f64; 2]) {
        let (p, q) = (self.m[i], self.m[i + 1]);
        let m = basis(p.0[2].lerp(q.0[2], t), p.0[1].lerp(q.0[1], t));
        let r = [0, 1].map(|k| self.r[i][k] + (self.r[i + 1][k] - self.r[i][k]) * t);
        (self.line[i].lerp(self.line[i + 1], t), m, r)
    }
    /// Nearest segment and share of it.
    fn near(&self, p: V3) -> (usize, f64) {
        let mut best = (f64::INFINITY, 0, 0.0);
        for i in 0..self.line.len() - 1 {
            let d = self.line[i + 1] - self.line[i];
            let t = ((p - self.line[i]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = p - self.line[i] - d * t;
            let e = e.dot(e);
            if e < best.0 {
                best = (e, i, t);
            }
        }
        (best.1, best.2)
    }
    /// Distance along the line, and left and dorsal offset over the section.
    fn coords(&self, p: V3) -> (f64, f64, f64) {
        let (i, t) = self.near(p);
        let (c, m, r) = self.mix(i, t);
        let q = m.inv(p - c);
        (self.run[i] + t * (self.run[i + 1] - self.run[i]), q[0] / r[0], q[1] / r[1])
    }
}

/// Rows of domed scales round a body, each row set half a scale off the last: 1 on a dome, 0 in the grooves.
/// (s, x, y): `Sweep::coords`; `n` scales in a ring, rows `pitch` apart.
fn scales((s, x, y): (f64, f64, f64), n: f64, pitch: f64) -> f64 {
    let row = (s / pitch).floor();
    let a = s / pitch - row - 0.5;
    let b = (x.atan2(y) / TAU * n + 0.5 * row.rem_euclid(2.0)).rem_euclid(1.0) - 0.5;
    (1.0 - 3.4 * (a * a + b * b)).max(0.0).sqrt()
}

impl Prim for Sweep {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r.iter().map(|r| r[0].max(r[1])).fold(0.0, f64::max));
        let ends = self.line.iter().fold((self.line[0], self.line[0]), |b, p| (b.0.min(*p), b.1.max(*p)));
        (ends.0 - r, ends.1 + r)
    }
    fn at(&self, p: V3) -> f64 {
        let (i, t) = self.near(p);
        let (c, m, r) = self.mix(i, t);
        let q = m.inv(p - c);
        let last = i + 2 == self.line.len() && t >= 1.0;
        let cap = if last { self.cap[1] } else { self.cap[0] };
        let r = v(r[0], r[1], cap.max(0.05));
        let q = v(q[0], q[1], if last || (i == 0 && t <= 0.0) { q[2] } else { 0.0 });
        let (k0, k1) = (q.zip(r, |a, b| a / b).len(), q.zip(r, |a, b| a / (b * b)).len());
        if k1 < 1e-9 { -r[0].min(r[1]) } else { k0 * (k0 - 1.0) / k1 }
    }
}

// ------------------------------------------------------------------ the ruin

/// Height of the break at the top of the column: low in front, a jagged stump behind.
fn broken(nz: &Noise2, x: f64, y: f64) -> f64 {
    let (x, y) = (x - COL[0], y - COL[1]);
    let chip = |a: f64, b: f64, c: f64| a * x + b * y + c;
    let up = chip(0.9, 0.3, 1.2).min(chip(-0.5, 0.75, 1.5));
    let down = chip(-0.8, -0.2, 0.9).min(chip(0.6, -0.7, 1.3));
    H + 24.4 + 0.45 * y + 0.18 * x + up.max(down).clamp(-0.9, 2.6) + 0.25 * nz.at(x * 1.6, y * 1.6)
}

fn fluted(x: f64, y: f64, r: f64, deep: f64) -> f64 {
    let t = x.atan2(y);
    let u = (t * 18.0 / TAU).rem_euclid(1.0) - 0.5; // 0 in the middle of a flute
    x.hypot(y) - r + deep * (1.0 - (2.0 * u).powi(2))
}

fn column(cfg: &Cfg) -> Vec<Op> {
    let deep = cfg.pick(0.5, 0.42);
    let (nz, worn) = (Noise2::new(2.4, SEED), Noise3::new(1.3, SEED + 1));
    let chip = Noise3::new(2.6, SEED + 2);
    let shaft = move |p: V3| {
        let (x, y) = (p[0] - COL[0], p[1] - COL[1]);
        // chips along the joints of the drums
        let joint = [8.4, 17.0].iter().map(|z| (p[2] - H - z).abs()).fold(9.0, f64::min);
        let c = 0.32 * smoothstep(0.32, 0.05, joint) + 0.7 * smoothstep(0.15, 0.45, chip.at(p)) * smoothstep(1.3, 0.1, joint);
        let d = fluted(x, y, COL_R - 0.012 * (p[2] - H), deep * smoothstep(0.0, 3.5, broken(&nz, p[0], p[1]) - p[2])) + c + 0.09 * worn.at(p);
        smax(d * 0.9, (p[2] - broken(&nz, p[0], p[1])) * 0.62, 0.15)
    };
    let c = |z: f64| a(COL[0], COL[1], z);
    let e = v(COL_R + 0.6, COL_R + 0.6, 0.0);
    let mut o = vec![
        add(Cuboid(c(0.7), v(7.7, 7.7, 1.3), 0.25, rot(0.0, 0.0, 9.0)), 0.0),
        add(Disc { a: c(1.8), b: c(2.6), ra: 7.2, rb: 7.2, ease: 0.2 }, 0.1),
        add(Ring(c(2.8), UP, 6.35, 0.85), 0.1),
        add(Func(shaft, c(0.5) - e, c(35.0) + e), 0.1),
    ];
    // a corner of the plinth is gone, and the slab is cracked
    let m = rot(0.0, 0.0, 9.0);
    o.push(sub(Stone::new(c(2.0) + m * v(7.8, -7.8, 0.0), v(2.4, 2.4, 1.7), rot(20.0, 10.0, 40.0), SEED + 3, 12, 0.2), 0.1));
    o.push(sub(Stone::new(c(2.2) + m * v(-8.2, 3.0, 0.0), v(1.2, 2.0, 1.2), rot(0.0, 30.0, 10.0), SEED + 4, 12, 0.2), 0.1));
    o
}

/// What fell off the column: a drum, the capital, rubble; weeds between the slabs.
fn rubble(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let deep = cfg.pick(0.45, 0.4);
    // drum on its side, half behind the column
    let (c, w) = (a(-10.6, 11.2, 3.7), v(0.75, 0.66, -0.06).unit());
    let m = basis(w, UP);
    let worn = Noise3::new(1.2, SEED + 5);
    let drum = move |p: V3| {
        let q = m.inv(p - c);
        let end = q[2].abs() - 4.0 + 0.25 * worn.at(p * 0.7);
        smax(fluted(q[0], q[1], 5.0, deep) + 0.1 * worn.at(p), end, 0.2) * 0.9
    };
    o.push(add(Func(drum, c - V3::splat(6.6), c + V3::splat(6.6)), 0.05));
    o.push(sub(rod(c - w * 5.0, c - w * 3.2, 0.95), 0.05)); // hole of the dowel
    // capital: abacus and echinus, tipped over
    let k = Local::new(a(17.0, 7.0, 2.2), rot(-28.0, 34.0, 20.0), 1.0);
    o.push(add(k.cuboid([0.0, 0.0, 1.6], [3.7, 3.7, 0.75], 0.18), 0.0));
    o.push(add(k.disc([0.0, 0.0, -0.9], [0.0, 0.0, 1.0], 2.3, 3.5, 0.4), 0.08));
    o.push(add(Ring(k.p(0.0, 0.0, -0.9), k.dir(0.0, 0.0, 1.0), 2.25, 0.3), 0.05));
    o.push(add(k.disc([0.0, 0.0, -2.8], [0.0, 0.0, -0.9], 2.2, 2.2, 0.2), 0.05));
    let mut rng = Rng::new(SEED + 6);
    for (i, (x, y, r)) in [(13.8, -3.4, 1.5), (15.9, -1.6, 0.95), (-4.6, 3.4, 1.3), (-6.4, 1.6, 0.85), (-18.8, 3.4, 1.4), (-20.6, 1.0, 0.8), (9.0, 18.6, 1.6), (12.2, 17.4, 1.0), (-2.6, 18.4, 1.2), (20.4, -1.8, 0.8), (1.2, -20.2, 1.0), (3.2, -19.4, 0.7)].into_iter().enumerate() {
        let m = rot(rng.uniform(0.0, 40.0), rng.uniform(0.0, 40.0), rng.uniform(0.0, 180.0));
        o.push(add(Stone::new(a(x, y, 0.35 * r), v(r, 0.85 * r, 0.75 * r), m, SEED + 10 + i as u64, 11, 0.08), 0.08));
    }
    // weeds in tufts
    for (x, y, n) in [(12.6, -4.8, 6), (-16.6, 5.0, 6), (-3.4, 14.8, 7), (13.4, 14.8, 7), (-20.6, -3.4, 5), (20.8, 1.6, 5), (4.4, -21.2, 4)] {
        for i in 0..cfg.choose(n, 3) {
            let t = TAU * f64::from(i) / f64::from(cfg.choose(n, 3)) + rng.uniform(-0.4, 0.4);
            let d = v(t.cos(), t.sin(), 0.0);
            let l = rng.uniform(1.8, 3.4);
            let p = a(x, y, -0.2) + d * 0.35;
            let line = spline(&[p, p + UP * (0.6 * l) + d * (0.2 * l), p + UP * l + d * (0.62 * l)], 5);
            o.push(add(taper(&line, cfg.pick(0.48, 0.62), cfg.pick(0.3, 0.52)), 0.12));
        }
    }
    o
}

/// The saddle, dumped on its side, girth trailing.
fn saddle(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(a(13.6, -13.0, 1.25), rot(0.0, 24.0, 28.0), 1.0);
    let t = cfg.pick(0.42, 0.68);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.9], [2.3, 3.5, 1.5]), 0.0),
        add(k.ell_r([1.9, 0.1, 0.0], [0.6, 2.7, 2.2], rot(0.0, -24.0, 0.0)), 0.35),
        add(k.ell_r([-1.9, 0.1, 0.0], [0.6, 2.7, 2.2], rot(0.0, 24.0, 0.0)), 0.35),
        sub(k.ell([0.0, 0.1, 3.5], [2.6, 2.3, 1.9]), 0.3),
        // cantle and pommel with its horn
        add(k.ell_r([0.0, 3.1, 2.1], [2.1, 0.6, 1.4], rot(-20.0, 0.0, 0.0)), 0.3),
        add(k.ell_r([0.0, -2.8, 1.8], [1.4, 0.6, 1.2], rot(18.0, 0.0, 0.0)), 0.3),
        add(k.cone([0.0, -3.0, 2.4], [0.0, -3.4, 3.7], 0.55, 0.5), 0.15),
        add(k.ell([0.0, -3.45, 3.8], [0.85, 0.75, 0.42]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        // seam round the flap
        let seam: Vec<[f64; 3]> = linspace(-2.6, 2.6, 9).map(|y| [s * (2.55 + 0.35 * (1.0 - (y / 2.6).powi(2))), 0.1 + y * 0.85, 0.2 - 1.3 * (1.0 - (y / 2.6).powi(2))]).collect();
        o.push(add(k.vine(&seam, &[cfg.pick(0.2, 0.3)]), 0.05));
    }
    // girth, flat on the paving, with a buckle
    let g = spline(&[a(11.6, -13.4, 0.6), a(9.4, -14.8, 0.55), a(7.4, -16.8, 0.55), a(8.4, -18.8, 0.55), a(10.8, -19.2, 0.55)], 6);
    for q in g.windows(2) {
        o.push(add(Cuboid((q[0] + q[1]) * 0.5, v(0.9, t, 0.5 * (q[1] - q[0]).len() + 0.15), 0.15, basis(q[1] - q[0], UP)), 0.06));
    }
    let b = g[g.len() - 1];
    for (p, q) in [((-0.3, -1.2), (-0.3, 1.2)), ((-0.3, 1.2), (1.5, 1.2)), ((1.5, 1.2), (1.5, -1.2)), ((1.5, -1.2), (-0.3, -1.2)), ((-0.3, 0.0), (1.6, 0.0))] {
        o.push(add(rod(b + v(p.0, p.1, 0.15), b + v(q.0, q.1, 0.15), cfg.pick(0.34, 0.6)), 0.05));
    }
    // stirrup on its strap
    let e = a(18.0, -12.6, 0.9);
    o.push(add(taper(&spline(&[k.p(2.3, 0.4, 0.6), a(16.6, -10.2, 1.0), a(17.6, -11.2, 0.7)], 6), t, t), 0.08));
    o.push(add(Ring(e, v(0.15, 0.1, 1.0).unit(), 1.45, cfg.pick(0.36, 0.5)), 0.06));
    o
}

// ------------------------------------------------------------------ the lizard

/// From the break of the tail over the hips, down the column, to the back of the head.
fn trunk() -> Sweep {
    let c = |deg: f64, z: f64, r: f64| (col(deg, z, r), out(col(deg, z, r)));
    let pts = [
        (col(-46.0, 31.6, 9.9), out(col(-46.0, 0.0, 9.0)) - UP * 0.2),
        c(-33.0, 28.6, 9.0),
        c(-17.0, 24.6, 7.9),
        c(2.0, 20.8, 8.0),
        c(12.0, 16.8, 8.2),
        c(7.0, 12.8, 8.3),
        (a(4.4, -4.6, 10.6), v(0.1, -0.75, 0.65)),
        (a(2.7, -7.8, 10.7), v(0.0, -0.15, 1.0)),
    ];
    let sec = [
        [0.0, 1.75, 1.7], [0.1, 1.95, 1.85], [0.24, 2.7, 2.1], [0.32, 2.75, 2.15], [0.42, 3.1, 2.3], [0.56, 3.5, 2.6],
        [0.68, 3.35, 2.6], [0.75, 2.9, 2.4], [0.85, 2.05, 2.0], [1.0, 1.95, 1.85],
    ];
    Sweep::new(&pts, &sec, [0.35, 1.2])
}

/// The head: snout along -y, z up.
fn head() -> Local {
    Local::new(a(1.9, -9.2, 11.0), rot(0.0, 0.0, -34.0) * rot(5.0, 0.0, 0.0) * rot(0.0, -8.0, 0.0), 1.12)
}
const EYE: V3 = v(1.62, -1.5, 0.95);

fn head_ops(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let k = head();
    // the lower jaw hangs from a hinge under the ear
    let hinge = v(0.0, 0.7, -0.55);
    let j = Local::new(k.at(hinge), k.r * rot(27.0, 0.0, 0.0), k.s);
    let mut o = vec![
        add(k.ell([0.0, 0.2, 0.3], [2.1, 2.7, 1.65]), 0.6),
        add(k.ell([0.0, -3.0, 0.3], [1.55, 3.0, 0.95]), 0.7),
        add(k.ell([0.0, -5.0, 0.2], [1.1, 1.1, 0.75]), 0.4),
        add(k.cone([0.0, -1.0, 1.2], [0.0, -5.0, 0.7], 0.75, 0.45), 0.5),
        add(j.ell([0.0, -2.6, -0.45], [1.55, 3.3, 0.72]), 0.35),
        add(j.ell([0.0, -5.0, -0.3], [0.95, 0.9, 0.62]), 0.3),
        // throat, blown up with the hiss
        add(k.ell_r([0.0, 0.9, -2.3], [1.35, 2.5, 1.7], rot(20.0, 0.0, 0.0)), 0.8),
    ];
    let mut det = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.75 * s, 0.9, -0.45], [1.0, 1.75, 1.5], rot(20.0, 0.0, 6.0 * s)), 0.4)); // jaw muscle
        o.push(add(k.vine(&[[1.5 * s, -1.9, 1.35], [1.25 * s, -3.4, 0.95], [0.75 * s, -5.0, 0.72]], &[0.5, 0.42, 0.36]), 0.3)); // ridge to the nostril
        o.push(add(k.vine(&[[1.95 * s, 0.1, -0.35], [1.75 * s, -2.0, -0.25], [1.3 * s, -4.2, -0.2], [0.55 * s, -5.6, -0.15]], &[0.42, 0.36, 0.33, 0.33]), 0.15)); // lips
        o.push(add(j.vine(&[[1.75 * s, -0.6, -0.1], [1.5 * s, -2.7, -0.1], [1.05 * s, -4.4, -0.05], [0.4 * s, -5.6, -0.05]], &[0.4, 0.36, 0.33, 0.33]), 0.15));
        // skin at the corner of the mouth
        o.push(add(Tube::new(&[k.p(1.75 * s, -0.2, -0.4), k.p(1.7 * s, 0.0, -0.9), j.p(1.65 * s, -0.7, -0.2)], &[0.45, 0.4, 0.45], false), 0.25));
        // eye: deep socket, bulb, slit, brow
        let e = v(s * EYE[0], EYE[1], EYE[2]);
        let look = k.dir(s * 1.0, -0.55, 0.12).unit();
        let c = k.at(e);
        det.push(sub(Sphere(c + look * 0.75, 0.95), 0.2));
        det.push(add(Sphere(c + look * 0.05, 0.98), 0.03));
        let m = basis(look, k.dir(0.0, 0.0, 1.0));
        det.push(sub(Cuboid(c + look * 1.05, v(cfg.pick(0.17, 0.2), 0.62, 0.35), 0.1, m), 0.03));
        let arc = |t0: f64, t1: f64, r: f64, z: f64| -> Vec<V3> { linspace(t0, t1, 9).map(|t: f64| c + m * v(r * t.cos(), r * t.sin(), z)).collect() };
        det.push(add(taper(&arc(0.0, PI, 1.0, 0.35), cfg.pick(0.32, 0.42), cfg.pick(0.32, 0.42)), 0.12));
        det.push(add(taper(&arc(PI, TAU, 0.98, 0.3), cfg.pick(0.26, 0.4), cfg.pick(0.26, 0.4)), 0.12));
        det.push(add(k.vine(&[[1.35 * s, -2.75, 1.25], [1.75 * s, -1.9, 1.95], [1.75 * s, -0.9, 2.05], [1.6 * s, 0.1, 1.65]], &[0.3, 0.46, 0.48, 0.34]), 0.2));
        // eardrum, and the big round scale of an iguana's cheek below it
        let ear = k.p(2.3 * s, 1.35, 0.35);
        let n = k.dir(s, 0.25, 0.1).unit();
        det.push(sub(Ellipsoid(ear + n * 0.25, v(0.75, 0.75, 0.55), basis(n, UP)), 0.1));
        det.push(add(k.ell([2.5 * s, 0.9, -1.15], [0.55, 0.8, 0.8]), 0.08));
        for (y, z, r) in [(-0.25, -0.95, 0.42), (2.0, -1.0, 0.45), (1.5, -1.95, 0.4)] {
            det.push(add(k.sphere([2.3 * s - 0.12 * f64::abs(z), y, z], r), 0.08));
        }
        // nostril
        let q = k.p(0.72 * s, -5.25, 0.72);
        let n = k.dir(0.75 * s, -0.45, 0.6).unit();
        det.push(add(Ring(q, n, 0.36, cfg.pick(0.17, 0.26)), 0.08));
        det.push(sub(Sphere(q + n * 0.1, cfg.pick(0.24, 0.22)), 0.04));
        // teeth
        for i in 0..cfg.choose(7, 4) {
            let u = f64::from(i) / f64::from(cfg.choose(7, 4) - 1);
            let (x, y) = (interp(u, &[0.0, 0.5, 1.0], &[1.6, 1.25, 0.45]), -1.6 - 3.8 * u);
            let l = 0.62 + 0.25 * (PI * u).sin();
            let (r0, r1) = (cfg.pick(0.3, 0.52), cfg.pick(0.2, 0.46));
            det.push(add(k.cone([x * s, y, -0.3], [x * s * 0.97, y + 0.12, -0.35 - l], r0, r1), 0.05));
            det.push(add(j.cone([x * s * 0.93, y + 0.25, -0.05], [x * s * 0.9, y + 0.35, 0.05 + 0.8 * l], r0, r1), 0.05));
        }
    }
    // the tongue: broad root, out over the lip, forked
    let line = spline(&[j.p(0.0, -0.8, 0.1), j.p(0.0, -3.2, 0.45), j.p(0.0, -5.6, 0.75), j.p(0.25, -7.2, 0.4), j.p(0.4, -8.2, -0.5)], 6);
    det.push(add(taper(&line, 0.72, cfg.pick(0.42, 0.55)), 0.08));
    for s in [-1.0, 1.0] {
        let f = spline(&[j.p(0.4, -8.0, -0.3), j.p(0.4 + 0.45 * s, -8.8, -1.2), j.p(0.4 + 1.0 * s, -9.3, -1.5)], 5);
        det.push(add(taper(&f, cfg.pick(0.38, 0.56), cfg.pick(0.29, 0.53)), 0.06));
    }
    (o, det)
}

struct Leg {
    root: V3,
    knee: V3,
    wrist: V3,
    r: f64,
    /// The way the middle toe points, along the stone.
    toes: V3,
    spread: f64,
    fore: bool,
}

fn legs(t: &Sweep) -> Vec<Leg> {
    let n = t.len();
    // share of the length, side, foot (degrees, height), pole along the column (up is positive), toes (across, up)
    [(0.71, -1.0, (-44.0, 8.6), 0.5, (-0.7, -0.75)), (0.70, 1.0, (58.0, 12.0), 0.7, (0.9, -0.35)), (0.29, -1.0, (-66.0, 18.6), -0.9, (-0.9, -0.1)), (0.31, 1.0, (45.0, 22.2), -1.0, (0.9, 0.35))]
        .into_iter()
        .enumerate()
        .map(|(i, (u, s, (deg, z), pole, (across, up)))| {
            let fore = i < 2;
            let (c, m, r) = t.at(u * n);
            let root = c + m.0[0] * (s * r[0] * 0.72) - m.0[1] * 0.25;
            let wrist = col(deg, z, COL_R + 0.6);
            let l = (wrist - root).len();
            let (l1, l2) = if fore { (0.6 * l, 0.62 * l) } else { (0.66 * l, 0.64 * l) };
            let (l1, l2) = (l1.max(3.4), l2.max(3.3));
            let side = v(-out(wrist)[1], out(wrist)[0], 0.0); // toward +x
            let (knee, _) = two_bone(root, wrist, l1, l2, out(wrist) * 0.75 + UP * pole + side * (0.15 * s));
            Leg { root, knee, wrist, r: if fore { 1.45 } else { 1.8 }, toes: (side * across + UP * up).unit(), spread: if fore { 128.0 } else { 118.0 }, fore }
        })
        .collect()
}

fn leg_ops(cfg: &Cfg, l: &Leg, o: &mut Vec<Op>, det: &mut Vec<Op>) {
    let (a, b, c) = (l.root, l.knee, l.wrist);
    let r = l.r;
    o.push(add(limb_swell(&[a, a.lerp(b, 0.5), b], &[r * 1.2, r, r * 0.66], 8, &[(0.4, 0.16 * r)]), 0.9));
    o.push(add(limb_swell(&[b, b.lerp(c, 0.5), c], &[r * 0.62, r * 0.56, r * 0.4], 8, &[(0.3, 0.24 * r)]), 0.3));
    let bend = (b - a.lerp(c, 0.5)).unit();
    o.push(add(Sphere(b + bend * (0.2 * r), 0.5 * r), 0.35)); // the point of the joint
    let n = out(c);
    let side = l.toes.cross(n).unit();
    o.push(add(Ellipsoid(c - n * 0.25 + l.toes * 0.35, v(1.0, 0.62, 1.15) * if l.fore { 1.0 } else { 1.12 }, basis(l.toes, n)), 0.35));
    // five toes: arched to the knuckle, then down, the claw in a flute
    let long = if l.fore { [1.9, 2.6, 2.9, 2.7, 1.9] } else { [1.8, 2.6, 3.3, 3.7, 2.2] };
    for (i, ln) in long.into_iter().enumerate() {
        let t = ((i as f64 / 4.0 - 0.5) * l.spread).to_radians();
        let d = l.toes * t.cos() + side * t.sin();
        let q = |s: f64, lift: f64| onto(c + d * s, COL_R + lift);
        let (r0, r1) = (cfg.pick(0.47, 0.58), cfg.pick(0.38, 0.55));
        o.push(add(Tube::new(&[q(0.3, 0.4), q(0.55 * ln, 0.62), q(0.85 * ln, 0.26), q(ln + 0.35, 0.02)], &[r0 * 1.1, r0, r1 * 1.02, r1], false), 0.16));
        det.push(add(Sphere(q(0.55 * ln, 0.7), r0 * 1.08), 0.1));
        let claw = [q(ln + 0.3, 0.2), q(ln + 0.85, 0.27), q(ln + 1.35, -0.4)];
        det.push(add(taper(&spline(&claw, 4), cfg.pick(0.35, 0.54), cfg.pick(0.22, 0.48)), 0.05));
    }
}

/// The wound where a tail breaks off by itself: a ring of flesh points round the stub of the spine.
fn wound(cfg: &Cfg, c: V3, w: V3, r: f64, o: &mut Vec<Op>) {
    let m = basis(w, v(0.3, -1.0, 0.2));
    o.push(sub(Ellipsoid(c + w * 0.45, v(r * 0.72, r * 0.72, 0.75), m), 0.12));
    o.push(add(Cone(c - w * 1.0, c + w * 0.55, 0.55, 0.45), 0.12));
    let n = cfg.choose(8, 6);
    for i in 0..n {
        let t = TAU * f64::from(i) / f64::from(n);
        let d = m.0[0] * t.cos() + m.0[1] * t.sin();
        let l = 0.75 + 0.35 * (f64::from(i) * 2.4).sin();
        o.push(add(Cone(c + d * (r * 0.72) - w * 0.4, c + d * (r * 0.74) + w * l, cfg.pick(0.5, 0.62), cfg.pick(0.32, 0.52)), 0.12));
    }
}

/// Leaf-shaped spines along the back: tall on the nape, low on hips and tail.
fn crest(cfg: &Cfg, f: &mut Field, t: &Sweep, from: f64, to: f64, tall: impl Fn(f64) -> f64) {
    let mut s = from;
    while s < to {
        let (c, m, _) = t.at(s);
        let l = tall(s);
        if let Some(p) = f.surface_point(c, m.0[1], 5.0).filter(|_| l > 0.0) {
            // leaning toward the tail
            let lean = m.0[2] * if from < 4.0 && to > 30.0 { -0.45 } else { 0.45 };
            let d = (m.0[1] + lean).unit();
            let w = cfg.pick(0.34 + 0.16 * l, 0.5 + 0.12 * l);
            f.add(FlatCone::new(p - d * 0.4, p + d * l, w, cfg.pick(0.26, 0.5), cfg.pick(0.66, 1.15), m.0[2]).rounded(cfg.pick(0.14, 0.3)), 0.12);
        }
        s += cfg.pick(0.62 + 0.24 * l, 1.05 + 0.3 * l);
    }
}

// ------------------------------------------------------------------ the goblin and the tail

/// The goblin's frame: it sits at the origin, facing -y.
fn seat() -> Local {
    Local::new(a(-9.8, -11.2, 0.35), rot(0.0, 0.0, 14.0), 1.05)
}

/// The shed tail: the break up at the goblin's left shoulder, down across its chest, round behind and over its head.
fn tail() -> Sweep {
    let k = seat();
    let q = |x: f64, y: f64, z: f64, b: V3| (k.p(x, y, z), k.dir(b[0], b[1], b[2]));
    let f = v(0.0, -1.0, 0.3);
    let pts = [
        q(4.9, -3.6, 7.0, v(0.0, -0.7, 0.8)),
        q(2.4, -3.1, 5.6, f),
        q(-0.6, -2.7, 4.6, f),
        q(-3.8, -1.8, 3.2, f),
        q(-6.2, 0.6, 2.6, v(-0.8, -0.6, 0.3)),
        q(-6.6, 3.6, 4.4, v(-1.0, 0.3, 0.0)),
        q(-5.8, 5.0, 8.0, v(-1.0, 0.5, 0.0)),
        q(-4.2, 4.6, 11.8, v(-0.7, 0.4, 0.6)),
        q(-1.6, 3.4, 14.4, v(0.0, 0.3, 1.0)),
        q(1.6, 1.8, 14.6, v(0.6, 0.0, 1.0)),
        q(3.6, 0.6, 12.8, v(1.0, 0.0, 0.4)),
    ];
    let sec = [[0.0, 1.75, 1.7], [0.2, 1.7, 1.7], [0.5, 1.25, 1.35], [0.8, 0.85, 0.95], [1.0, 0.68, 0.68]];
    Sweep::new(&pts, &sec, [0.35, 0.6])
}

/// A hand laid round the tail at a distance along it: back of the hand on the side `n`, fingers toward `to`.
fn grip(cfg: &Cfg, t: &Sweep, s: f64, n: V3, to: V3, o: &mut Vec<Op>) -> V3 {
    let (c, m, r) = t.at(s);
    let w = m.0[2];
    let n = n.perp(w).unit();
    let e = to.perp(w).perp(n).unit();
    let r = r[0].max(r[1]) + 0.25;
    let on = |along: f64, t: f64, lift: f64| c + w * along + (n * t.cos() + e * t.sin()) * (r + lift);
    o.push(add(Ellipsoid(on(0.0, 0.05, 0.2), v(1.0, 0.9, 0.55), basis(n, w)), 0.2));
    let k = cfg.choose(4, 3);
    for i in 0..k {
        let x = (f64::from(i) / f64::from(k - 1) - 0.5) * 2.1;
        let line: Vec<V3> = linspace(0.25, 1.5 - 0.12 * x.abs(), 6).map(|t| on(x * (0.75 + 0.35 * t), t, 0.15)).collect();
        o.push(add(taper(&line, cfg.pick(0.4, 0.55), cfg.pick(0.32, 0.5)), 0.08));
    }
    o.push(add(Tube::new(&[on(0.7, -0.1, 0.1), on(1.35, -0.45, 0.15), on(1.6, -0.9, 0.05)], &[0.42, 0.4, 0.34].map(|x| f64::max(x, cfg.pick(0.0, 0.5))), false), 0.1));
    on(0.0, -0.25, 0.35)
}

fn goblin(cfg: &Cfg, t: &Sweep) -> Vec<Op> {
    let k = seat();
    let cloth = Noise3::new(1.1, SEED + 30);
    let mut o = vec![
        // breeches and body, leaning back from the thing in its arms
        add(k.ell([0.0, 0.0, 1.55], [2.1, 1.8, 1.55]), 0.0),
        add(k.ell([0.0, 0.7, 3.6], [1.75, 1.45, 1.9]), 0.7),
        add(k.ell([0.0, 1.3, 5.7], [2.15, 1.45, 1.7]), 0.7),
        add(k.cone([0.0, 1.3, 6.8], [0.0, 0.6, 8.6], 0.95, 0.85), 0.4),
    ];
    for s in [-1.0, 1.0] {
        let (hip, knee, foot) = (v(1.2 * s, -0.3, 1.5), v((2.9 + 0.3 * s) * s, -3.9, 4.0 + 0.5 * s), v((3.6 + 0.4 * s) * s, -6.6, 1.0 + 0.9 * (1.0 + s)));
        let [h, n, f] = [hip, knee, foot].map(|p| k.at(p));
        o.push(add(limb(&[h, h.lerp(n, 0.5), n], &[1.35, 1.2, 0.95], 6), 0.4));
        o.push(add(limb(&[n, n.lerp(f, 0.4), f], &[0.95, 0.85, 0.6], 6), 0.25));
        // torn cuff, bare foot with splayed toes in the air
        let d = (f - n).unit();
        o.push(add(Ring(n.lerp(f, 0.55), d, 0.72, cfg.pick(0.32, 0.45)), 0.08));
        let up = k.dir(0.12 * s, -0.25, 1.0).unit();
        let sole = k.dir(0.1 * s, -1.0, -0.1).unit();
        o.push(add(Ellipsoid(f + up * 0.9 + sole * 0.2, v(0.95, 0.62, 1.7), basis(up, sole)), 0.25));
        o.push(add(Sphere(f - up * 0.45 + sole * 0.1, 0.72), 0.2));
        let across = up.cross(sole).unit();
        for i in 0..4 {
            let x = f64::from(i) - 1.5;
            let p = f + up * 2.2 + across * (0.52 * x) + sole * 0.2;
            let q = p + up * 0.85 + across * (0.3 * x) - sole * 0.15;
            o.push(add(Cone(p, q, cfg.pick(0.4, 0.52), cfg.pick(0.34, 0.5)), 0.12));
        }
    }
    let wrinkle = move |p: V3| 0.12 * cloth.at(p.zip(v(1.0, 1.0, 1.7), |a, b| a * b));
    let legs = std::mem::take(&mut o);
    let (lo, hi) = crate::sdf::ops_bounds(&legs);
    let whole = Field::from_ops(&legs, cfg.vox(0.15), 0.8);
    o.push(add(Func(move |p| if whole.sample(p).abs() < 0.7 { whole.sample(p) + wrinkle(p) } else { whole.sample(p) }, lo, hi), 0.0));

    // belt, open vest with a fur collar
    o.push(add(Tube::new(&linspace(0.0, TAU, 25).map(|t| k.p(1.95 * t.sin(), 0.35 - 1.72 * t.cos(), 2.65 + 0.1 * t.cos())).collect::<Vec<_>>(), &[cfg.pick(0.34, 0.45); 25], false), 0.06));
    for i in 0..cfg.choose(13, 9) {
        let t = -2.4 + 4.8 * f64::from(i) / f64::from(cfg.choose(12, 8));
        let p = k.p(1.45 * t.sin(), 1.15 + 1.1 * t.cos(), 7.1);
        let q = p + k.dir(0.75 * t.sin(), 0.75 * t.cos(), -0.65);
        o.push(add(Cone(p, q, 0.55, cfg.pick(0.24, 0.45)), 0.12));
    }

    // arms: the left one over the thick end, the right one under and round the tail at the hip
    let up = k.dir(0.0, -1.0, 0.35);
    let l = grip(cfg, t, 2.6, up, k.dir(0.7, 0.0, -1.0), &mut o);
    let r = grip(cfg, t, 9.4, up, k.dir(0.1, 0.1, -1.0), &mut o);
    for (s, hand, pole) in [(1.0, l, k.dir(1.0, 0.2, 0.0)), (-1.0, r, k.dir(-1.0, -0.2, 0.5))] {
        let sh = k.p(2.1 * s, 1.1, 6.5);
        let d = (hand - sh).len();
        let (el, _) = two_bone(sh, hand, (0.56 * d).max(2.9), (0.56 * d).max(2.9), pole);
        o.push(add(Sphere(sh, 1.0), 0.35));
        o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.85, 0.8, 0.62], 6, &[(0.45, 0.14)]), 0.25));
        o.push(add(limb_swell(&[el, el.lerp(hand, 0.5), hand], &[0.62, 0.62, 0.45], 6, &[(0.3, 0.16)]), 0.12));
        o.push(add(Ring(el.lerp(hand, 0.72), (hand - el).unit(), 0.55, cfg.pick(0.24, 0.42)), 0.06)); // bracer
    }
    o
}

/// The goblin's head, turned to the lizard, screaming.
fn face(cfg: &Cfg) -> Vec<Op> {
    let b = seat();
    let k = Local::new(b.p(0.0, 0.0, 10.0), b.r * rot(0.0, 0.0, 22.0) * rot(-10.0, 0.0, 0.0) * rot(0.0, -8.0, 0.0), 1.12);
    let mut o = vec![
        add(k.ell([0.0, 0.25, 0.3], [2.0, 2.05, 1.75]), 0.0),
        add(k.ell([0.0, -0.75, -0.9], [1.55, 1.35, 1.15]), 0.45),
        add(k.ell([0.0, -1.0, -2.2], [1.2, 1.1, 0.8]), 0.4), // jaw dropped
        add(k.ell([0.0, -1.45, 0.75], [1.45, 0.7, 0.45]), 0.3), // brow
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.15 * s, -1.3, -0.35], [0.6, 0.55, 0.45]), 0.25)); // cheek
        o.push(sub(k.sphere([0.82 * s, -2.0, 0.42], 0.62), 0.12));
        o.push(add(k.sphere([0.84 * s, -1.5, 0.45], 0.74), 0.03));
        o.push(sub(k.sphere([0.78 * s, -2.3, 0.42], cfg.pick(0.27, 0.28)), 0.03));
        // brows up in the middle
        o.push(add(k.vine(&[[0.3 * s, -1.95, 1.75], [0.95 * s, -1.85, 1.5], [1.65 * s, -1.3, 0.95]], &[0.27, 0.32, 0.26].map(|r| f64::max(r, cfg.pick(0.0, 0.42)))), 0.1));
        // ears: long, drooping with fright, hollow in front
        let (p, q) = (k.p(1.7 * s, 0.3, 0.3), k.p(5.1 * s, 1.5, 0.1));
        o.push(add(FlatCone::new(p, q, 1.25, cfg.pick(0.3, 0.5), cfg.pick(0.85, 1.15), k.dir(0.0, 0.25, 1.0)).rounded(0.25), 0.3));
        o.push(sub(Ellipsoid(k.p(2.9 * s, 0.1, 0.35), v(0.3, 0.55, 1.35) * k.s, basis(q - p, k.dir(0.0, 0.25, 1.0))), 0.12));
    }
    // nose
    o.push(add(k.vine(&[[0.0, -1.7, 0.55], [0.0, -2.5, 0.3], [0.0, -3.3, 0.1]], &[0.42, 0.52, 0.42]), 0.15));
    o.push(add(k.sphere([0.0, -2.8, 0.12], 0.52), 0.2));
    // mouth wide open, tongue, four odd teeth
    o.push(sub(k.ell([0.0, -2.05, -1.65], [1.0, 1.15, 1.0]), 0.1));
    o.push(add(k.ell([0.0, -1.5, -2.3], [0.55, 0.7, 0.3]), 0.08));
    for (x, z, d) in [(-0.5, -0.85, -1.0), (0.45, -0.85, -1.0), (0.55, -2.55, 1.0), (-0.35, -2.6, 1.0)] {
        o.push(add(k.cone([x, -1.85, z], [x, -1.95, z + 0.5 * d], cfg.pick(0.24, 0.45), cfg.pick(0.16, 0.4)), 0.05));
    }
    // topknot, on end
    o.push(add(Ring(k.p(0.0, 0.6, 2.0), k.dir(0.0, 0.1, 1.0), 0.45, 0.32), 0.1));
    for i in 0..cfg.choose(6, 4) {
        let t = TAU * f64::from(i) / f64::from(cfg.choose(6, 4));
        let l = spline(&[k.p(0.0, 0.6, 1.7), k.p(0.4 * t.cos(), 0.6 + 0.4 * t.sin(), 3.0), k.p(1.5 * t.cos(), 0.6 + 1.5 * t.sin(), 4.0)], 5);
        o.push(add(taper(&l, cfg.pick(0.45, 0.6), cfg.pick(0.32, 0.54)), 0.1));
    }
    o
}

/// The halter it slipped: a noose round the neck, the torn end flapping down the shoulder.
fn halter(cfg: &Cfg, f: &mut Field, t: &Sweep) {
    let r = cfg.pick(0.44, 0.58);
    let (c, m, _) = t.at(0.9 * t.len());
    let mut noose = Vec::new();
    for u in linspace(0.0, TAU, 33).take(32) {
        let d = m.0[0] * u.cos() + m.0[1] * u.sin();
        if let Some(p) = f.surface_point(c, d, 4.5) {
            noose.push(p + d * (0.45 * r));
        }
    }
    // drawn tight: no dents where it crosses a groove
    for _ in 0..6 {
        let old = noose.clone();
        let n = old.len();
        for i in 0..n {
            noose[i] = old[i] * 0.5 + (old[(i + n - 1) % n] + old[(i + 1) % n]) * 0.25;
        }
    }
    noose.push(noose[0]);
    f.add(Tube::new(&noose, &vec![r; noose.len()], false), 0.03);
    // the knot and the torn end, hanging from the throat
    let p = noose[(noose.len() * 29) / 32];
    f.add(Sphere(p + m.0[0] * 0.2, 1.6 * r), 0.1);
    let end = spline(&[p, p + v(1.0, -0.6, -1.0), p + v(1.6, -0.5, -2.8), p + v(1.3, -0.9, -4.6)], 6);
    f.add(taper(&end, r, r), 0.08);
    for (x, y) in [(-0.5, 0.0), (0.45, -0.35), (0.3, 0.45)] {
        let q = end[end.len() - 1];
        f.add(Cone(q + UP * 0.3, q + v(x, y, -0.9), cfg.pick(0.28, 0.5), cfg.pick(0.18, 0.45)), 0.08);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.14);

    // stone and leather
    let mut o = column(cfg);
    o.extend(rubble(cfg));
    o.extend(saddle(cfg));
    let mut scene = Field::new(v(-24.6, -24.6, H - 0.7), v(24.6, 24.6, H + 38.0), vox);
    scene.apply_ops(&o);

    // the lizard on its own grid, so that skin does not melt into stone
    let t = trunk();
    let (n, k) = (t.len(), head());
    let (mut o, mut det) = (vec![add(t.clone(), 0.0)], Vec::new());
    let (h, hd) = head_ops(cfg);
    o.extend(h);
    let legs = legs(&t);
    for l in &legs {
        leg_ops(cfg, l, &mut o, &mut det);
    }
    // shoulder blades and hip bones under the skin
    for (u, x, r) in [(0.67, 0.5, v(1.1, 0.7, 1.9)), (0.31, 0.45, v(0.75, 0.6, 1.6))] {
        let (c, m, w) = t.at(u * n);
        for s in [-1.0, 1.0] {
            o.push(add(Ellipsoid(c + m.0[0] * (s * x * w[0]) + m.0[1] * (0.72 * w[1]), r, m * rot(0.0, 14.0 * s, 0.0)), 0.6));
        }
    }
    let mut beast = Field::new(v(-9.0, -21.0, H + 2.0), v(16.0, 12.0, H + 36.5), vox);
    beast.apply_ops(&o);
    let (big, fine) = (hide(cfg.pick(0.9, 1.1), SEED), hide(0.68, SEED + 1));
    let band = Noise3::new(3.0, SEED + 2);
    let hp = k.p(0.0, -2.0, 0.0);
    let deep = cfg.pick(0.075, 0.08);
    beast.ripple(1.0, |p| {
        let (s, x, y) = t.coords(p);
        let hull = smoothstep(1.5, 1.05, x.hypot(y)) * smoothstep(n + 0.5, n - 2.0, s);
        // loose skin in folds behind the shoulder and across the flank
        let fold = 0.1 * (s * 2.3 + 1.4 * band.at(p)).sin() * smoothstep(0.35, 0.8, x.abs()) * hull;
        let head = smoothstep(6.5, 4.5, (p - hp).len());
        if cfg.fdm {
            return fold * 0.8 + deep * hull * big(p);
        }
        fold + hull * (0.07 - 0.17 * scales((s, x, y), 24.0, 0.82)) + deep * (1.0 - hull) * (1.0 - 0.5 * head) * fine(p)
    });
    beast.apply_ops(&hd);
    beast.apply_each(&det);
    // bigger scales scattered in bands across the back
    let mut rng = Rng::new(SEED + 7);
    for i in 0..9 {
        let s = n * (0.2 + 0.066 * f64::from(i));
        for j in 0..cfg.choose(7, 5) {
            let u = (f64::from(j) - f64::from(cfg.choose(6, 4)) / 2.0) * cfg.pick(0.36, 0.5);
            if u.abs() < 0.2 {
                continue;
            }
            let (c, m, _) = t.at(s + 0.5 * u.abs() + rng.uniform(-0.15, 0.15));
            if let Some(p) = beast.surface_point(c, m.0[0] * u.sin() + m.0[1] * u.cos(), 5.0) {
                let d = beast.normal(p);
                let r = rng.uniform(0.38, 0.52) + cfg.pick(0.0, 0.12);
                beast.add(Cone(p - d * 0.25, p + d * (0.2 * r) - m.0[2] * 0.1, r, 0.6 * r), 0.12);
            }
        }
    }
    let tall = |s: f64| {
        let u = s / n;
        interp(u, &[0.03, 0.15, 0.4, 0.62, 0.76, 0.86, 0.92, 1.0], &[0.8, 1.0, 1.4, 1.9, 1.0, 1.0, 2.8, 2.0])
    };
    crest(cfg, &mut beast, &t, 0.05 * n, 0.985 * n, tall);
    let (c, m, r) = t.at(0.0);
    let mut o = Vec::new();
    wound(cfg, c, m.0[2] * -1.0, r[0], &mut o);
    beast.apply_each(&o);
    halter(cfg, &mut beast, &t);
    scene.map_box(beast.lo + V3::splat(0.3), v(15.7, 11.7, H + 36.2), |p, d| d.min(beast.sample(p)));
    let height = t.at(0.0).0[2] - H;
    drop(beast);

    // the goblin and what it is left with
    let t = tail();
    let n = t.len();
    let mut thief = Field::new(v(-24.0, -24.0, H - 0.7), v(3.0, 1.0, H + 19.0), vox);
    let mut o = goblin(cfg, &t);
    o.extend(face(cfg));
    thief.apply_ops(&o);
    let mut f = Field::new(v(-24.0, -24.0, H - 0.7), v(3.0, 1.0, H + 19.0), vox);
    f.apply_ops(&[add(t.clone(), 0.0)]);
    f.ripple(0.8, |p| if cfg.fdm { 0.0 } else { 0.06 - 0.15 * scales(t.coords(p), 14.0, 0.72) * smoothstep(1.1 * n, 0.6 * n, t.coords(p).0) });
    crest(cfg, &mut f, &t, 1.2, 0.93 * n, |s| if (s - 2.6).abs() < 1.5 || (s - 9.4).abs() < 1.5 { 0.0 } else { 1.15 - 0.55 * s / n });
    let (c, m, r) = t.at(0.0);
    let mut o = Vec::new();
    wound(cfg, c, m.0[2] * -1.0, r[0], &mut o);
    f.apply_each(&o);
    thief.d.iter_mut().zip(&f.d).for_each(|(a, b)| *a = a.min(*b));
    scene.map_box(thief.lo, v(2.7, 0.7, H + 18.7), |p, d| d.min(thief.sample(p)));
    drop((f, thief));

    scene.map(|p, d| {
        let low = if p[2] < H + 0.45 { p[0].hypot(p[1]) - (r_top - 0.2) } else { f64::NEG_INFINITY };
        d.max(H - 0.6 - p[2]).max(low)
    });
    scene.fill_voids();
    let solid = textured_base(DIAM, Style::Flagstone, SEED, cfg)?.union(&scene.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", height)] })
}
