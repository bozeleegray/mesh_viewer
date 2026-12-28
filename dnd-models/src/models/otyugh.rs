//! Otyugh, Large, 50 mm base: at home in the sewer, with the rat-catcher head first in its maw.
use crate::bases::base_dims;
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::grain;
use crate::kits::common::{Sites, arclen, gradient};
use crate::kits::limbs::limb;
use crate::kits::monster::loft::curve;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes};
use crate::kits::{bones, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, smax};
use crate::sdf::{bounds, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const WATER: f64 = 1.1;
const QUAY: f64 = 4.2;
const QY: f64 = 8.2;
const BODY: V3 = v(0.0, 2.2, 14.0);
static MAW: LazyLock<Local> = LazyLock::new(|| {
    let (x, out) = (v(1.0, 0.0, 0.0), v(0.0, -0.84, 0.54).unit());
    Local { c: v(0.0, -5.6, 16.6), r: M3([x, out.cross(x), out]), s: 1.0 }
});
const MA: f64 = 7.6;
const MB: f64 = 5.3;
const DROOP: f64 = 1.5;
const LEGS: [(V3, V3, V3, f64); 3] = [
    (v(-7.2, -1.8, 9.0), v(-10.0, -3.6, 5.4), v(-9.6, -5.0, 0.3), 1.0),
    (v(7.4, -1.2, 9.0), v(10.4, -2.6, 5.4), v(10.0, -4.0, 0.3), 1.0),
    (v(0.6, 9.0, 11.0), v(1.2, 13.4, 8.4), v(1.0, 13.2, QUAY), 0.96),
];
const STALK: [[f64; 4]; 6] = [
    [2.6, 6.8, 23.5, 2.7],
    [3.6, 9.6, 28.0, 2.0],
    [5.4, 9.0, 33.0, 1.65],
    [7.0, 4.2, 36.6, 1.5],
    [7.2, -1.6, 36.4, 1.55],
    [6.6, -5.4, 34.4, 1.8],
];
const LOOK: V3 = v(2.0, -24.0, 26.0);
static POLE: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(-16.6, -7.4, 27.0), r: axes(v(0.16, 0.1, 1.0).unit(), v(0.0, 1.0, 0.0)), s: 1.0 });
const P_LO: f64 = -10.5;
const P_HI: f64 = 12.0;
/// Point of the rim of the maw in its own frame, s times as far out.
fn gape(t: f64, s: f64) -> [f64; 2] {
    [MA * s * t.cos(), MB * s * t.sin() - DROOP * (s * t.cos()).powi(2)]
}

/// The same at height z of the frame, in the model.
fn rim(t: f64, s: f64, z: f64) -> V3 {
    let [x, y] = gape(t, s);
    MAW.p(v(x, y, z))
}

/// Round tube of skin along a curve, with ring wrinkles of uneven spacing and depth.
struct Hose {
    line: Sites,
    /// Tangent, radius and depth of the wrinkles at each point of the line.
    at: Vec<(V3, f64, f64)>,
    step: f64,
    r: f64,
}

impl Hose {
    /// Rows: x, y, z, radius. gap: distance between two wrinkles; none before `clear`.
    fn new(cfg: &Cfg, rows: &[[f64; 4]], seed: u64, ring: f64, gap: [f64; 2], n: usize, clear: f64) -> Hose {
        let q = curve(rows, 6 * n);
        let p: Vec<V3> = q.iter().map(|q| v(q[0], q[1], q[2])).collect();
        let u = arclen(&p);
        let even = |k: usize| {
            let y: Vec<f64> = q.iter().map(|q| q[k]).collect();
            linspace(0.0, u[u.len() - 1], n).map(|x| interp(x, &u, &y)).collect::<Vec<_>>()
        };
        let [x, y, z, r] = [0, 1, 2, 3].map(even);
        let c: Vec<V3> = (0..n).map(|i| v(x[i], y[i], z[i])).collect();
        let s = arclen(&c);
        let mut rng = Rng::new(seed);
        let (mut cut, mut x) = (vec![0.0_f64; n], clear + 0.5);
        while x < s[n - 1] {
            let w = rng.uniform(0.2, 0.32) * cfg.pick(1.0, 1.4);
            let deep = rng.uniform(0.45, 1.0);
            cut.iter_mut().zip(&s).for_each(|(c, s)| *c = c.max(deep * (-((s - x) / w).powi(2)).exp()));
            x += rng.uniform(gap[0], gap[1]) * interp(x, &s, &r).sqrt();
        }
        let ring = ring * cfg.pick(1.0, 0.6);
        let at = gradient(&c).into_iter().zip(r.iter().zip(&cut)).map(|(t, (r, c))| (t.unit(), *r, ring * c)).collect();
        Hose { line: Sites::new(c, 1.5), at, step: s[n - 1] / n as f64, r: r.iter().copied().fold(0.0, f64::max) }
    }
    /// Point, tangent and radius at t in 0..1.
    fn station(&self, t: f64) -> (V3, V3, f64) {
        let i = (t * (self.at.len() - 1) as f64).round_ties_even() as usize;
        (self.line.pts[i], self.at[i].0, self.at[i].1)
    }
}

impl Prim for Hose {
    fn bbox(&self) -> (V3, V3) {
        let p = &self.line.pts;
        let (lo, hi) = p.iter().fold((p[0], p[0]), |(a, b), q| (a.min(*q), b.max(*q)));
        (lo - V3::splat(self.r + 0.3), hi + V3::splat(self.r + 0.3))
    }
    fn at(&self, p: V3) -> f64 {
        let far = self.r + 3.5;
        let [(i, d)] = self.line.nearest(p, far);
        if d >= far {
            return far * 0.85;
        }
        let last = self.at.len() - 1;
        let j = (i as f64 + (p - self.line.pts[i]).dot(self.at[i].0) / self.step).clamp(0.0, last as f64);
        let (k, w) = ((j as usize).min(last - 1), j - (j as usize).min(last - 1) as f64);
        let (a, b) = (self.at[k], self.at[k + 1]);
        (d - (a.1 + (b.1 - a.1) * w) + a.2 + (b.2 - a.2) * w) * 0.85
    }
}

fn row(p: V3, r: f64) -> [f64; 4] {
    [p[0], p[1], p[2], r]
}

fn quay(cfg: &Cfg, g: &mut Field, seed: u64) {
    let (n1, n2) = (Arc::new(Noise3::new(3.0, seed)), Noise3::new(0.8, seed + 1));
    let jw = cfg.pick(0.2, 0.34);
    let groove = |q: f64| (1.0 - q.abs() / jw).clamp(0.0, 1.0);
    let fn_ = move |p: V3| {
        let lump = 0.14 * n1.at(p) + cfg.pick(0.09, 0.03) * n2.at(p);
        // the edge has fallen away at the right
        let edge = QY
            + 0.25 * n1.at(v(p[0], 3.0, p[2]))
            + 3.2 * ((p[0] - 9.5) / 4.0).clamp(0.0, 1.0) * ((p[2] - 1.2) / 2.5).clamp(0.0, 1.0);
        let d = smax(p[2] - QUAY + lump, edge - p[1] + lump, 0.4);
        let h = 1.35; // courses of brick on the face
        let c = (p[2] / h).floor();
        let face = (groove((p[2] / h - c - 0.5) * h - h / 2.0) + groove((p[2] / h - c - 0.5) * h + h / 2.0))
            .max(groove((modulo((p[0] + 1.5 * modulo(c, 2.0)) / 3.0, 1.0) - 0.5) * 3.0));
        let wy = if p[2] < QUAY - 0.35 { (1.4 - (p[1] - edge).abs()).clamp(0.0, 1.0) } else { 0.0 };
        let r = ((p[1] - QY) / 3.4).floor(); // flags on top
        let top = (groove((modulo((p[1] - QY) / 3.4, 1.0) - 0.5) * 3.4 - 1.7)
            + groove((modulo((p[1] - QY) / 3.4, 1.0) - 0.5) * 3.4 + 1.7))
        .max(groove((modulo((p[0] + 2.1 * modulo(r, 2.0) + 0.4) / 4.4, 1.0) - 0.5) * 4.4));
        (d + 0.3 * (if wy > 0.0 { face * wy } else { if p[2] > QUAY - 0.7 { top } else { 0.0 } })) * 0.8
    };
    g.add(Func(fn_, v(-25.0, QY - 0.7, -0.7), v(25.0, 25.0, QUAY + 0.5)), 0.0);
    // the drain: a ring of voussoirs round a dark hole, and what runs out of it
    let c = v(-15.2, QY - 0.1, 2.75);
    for j in 0..9 {
        let a = PI * (j as f64 / 8.0) * 1.3 - 0.15 * PI;
        let o = v(a.cos(), 0.0, a.sin());
        g.add(Cuboid(c + o * 2.15, v(0.48, 0.65, 0.5), 0.12, M3([o, v(0.0, 1.0, 0.0), o.cross(v(0.0, 1.0, 0.0))])), 0.05);
    }
    g.sub(Cone(c - v(0.0, 1.5, 0.0), c + v(0.0, 1.6, 0.0), 1.6, 1.6), 0.08);
    g.add(
        limb(
            &[c + v(0.0, 1.6, -1.1), c + v(0.0, 0.0, -1.05), c + v(0.0, -1.0, -1.35), c + v(0.1, -1.7, -2.0)],
            &[0.9, 0.95, 1.05, 1.4],
            6,
        ),
        0.3,
    );
}

fn sewage(g: &mut Field, seed: u64) {
    let (n1, n2) = (Arc::new(Noise3::new(3.6, seed + 5)), Noise3::new(1.1, seed + 6));
    let rings = vec![
        ([-9.6, -5.0], 0.2, 1.7, 4.5),
        ([10.0, -4.0], 0.2, 1.7, 4.5),
        ([-15.0, 6.0], 0.22, 1.4, 3.5),
        ([-8.0, -17.0], 0.14, 1.5, 4.0),
    ];
    let fn_ = move |at: V3| {
        let mut h = WATER + 0.16 * n1.at(v(at[0], at[1], 0.0)) + 0.2 * (n2.at(v(at[0], at[1], 0.0)) - 0.15).clamp(0.0, 0.35);
        for (c, a, p, s) in rings.iter().copied() {
            let r = ((at[0] - c[0]).powi(2) + (at[1] - c[1]).powi(2)).sqrt();
            h = h + a * (2.0 * PI * r / p).cos() * (-r / s).exp();
        }
        let h = h - 0.8 * (((at[0] * at[0] + at[1] * at[1]).sqrt() - 23.0) / 1.2).clamp(0.0, 1.0).powi(2);
        (at[2] - h) * 0.8
    };
    g.add(Func(fn_, v(-25.0, -25.0, -0.7), v(25.0, 25.0, WATER + 0.9)), 0.15);
}

/// Blocks fallen from the quay; the terrier stands on two of them.
fn blocks(cfg: &Cfg, g: &mut Field, seed: u64) {
    let n1 = Arc::new(Noise3::new(0.9, seed + 9));
    for (c, e, r) in [
        (v(11.4, -15.8, 1.2), v(3.3, 2.5, 1.35), v(3.0, -4.0, 38.0)),
        (v(15.6, -11.6, 1.0), v(2.6, 2.4, 1.25), v(-5.0, 4.0, 20.0)),
        (v(19.6, 5.4, 1.5), v(2.3, 1.9, 1.5), v(9.0, 6.0, -25.0)),
        (v(15.8, 5.9, 0.9), v(1.9, 1.5, 1.2), v(-12.0, 14.0, 40.0)),
        (v(18.6, 1.0, 0.7), v(1.6, 1.4, 1.0), v(6.0, -14.0, 10.0)),
    ] {
        g.add(
            Displace(
                Cuboid(c, e, 0.35, {
                    let r = r;
                    rot(r[0], r[1], r[2])
                }),
                grain([(cfg.pick(0.16, 0.08), &n1)]),
                0.2,
            ),
            0.08,
        );
    }
}

fn refuse(cfg: &Cfg, g: &mut Field, rng: &mut Rng, seed: u64) {
    let n1 = Arc::new(Noise3::new(1.3, seed + 12));
    let muck = grain([(0.4, &n1)]);
    g.add(Displace(Ellipsoid(v(-11.5, 15.0, QUAY), v(6.2, 4.2, 1.9), M3::ID), muck.clone(), 0.5), 0.6);
    g.add(Displace(Ellipsoid(v(11.5, 16.0, QUAY), v(5.4, 3.8, 1.5), M3::ID), muck.clone(), 0.5), 0.6);
    // a broken barrel, sunk in the heap
    let b = Local { c: v(-12.6, 14.8, QUAY + 1.6), r: rot(0.0, 62.0, 28.0), s: 1.0 };
    for j in 0..10 {
        let a = 2.0 * PI * j as f64 / 10.0;
        if [3, 4].contains(&j) {
            continue;
        }
        let ln = rng.uniform(2.3, 3.4);
        g.add(
            b.cuboid(
                v(2.35 * a.cos(), 2.35 * a.sin(), ln - 3.0),
                v(cfg.pick(0.4, 0.55), 0.8, ln),
                0.15,
                rot(0.0, 0.0, a.to_degrees()),
            ),
            0.03,
        );
    }
    for z in [-1.6, 1.4] {
        g.add(Ring(b.p(v(0.0, 0.0, z)), b.r.0[2].unit(), 2.72, cfg.pick(0.33, 0.5)), 0.04);
    }
    // bones, a skull, a fish's skeleton
    let mut ops = bones::bone(cfg, v(-7.5, 17.6, QUAY + 1.2), v(-3.0, 19.8, QUAY + 0.6), 0.55, 0.95);
    ops.extend(bones::bone(cfg, v(8.4, 15.2, QUAY + 1.4), v(14.2, 17.6, QUAY + 1.7), 0.55, 0.95));
    ops.extend(bones::bone(cfg, v(-20.2, -3.0, WATER + 0.3), v(-17.4, -8.0, WATER + 0.5), 0.55, 0.95));
    ops.extend(parts::small_skull(cfg, v(11.0, 13.0, QUAY + 1.9), 15.0, 10.0, 0.0, 1.15, false, None));
    g.apply_ops(&ops);
    let (fc, fa) = (v(2.6, 20.0, QUAY + 0.35), v(1.0, -0.25, 0.0).unit());
    let fs = v(-fa[1], fa[0], 0.0);
    g.add(Cone(fc - fa * 3.0, fc + fa * 2.4, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.05);
    for k in 0..cfg.choose(6, 4) {
        let q = fc + fa * (-2.0 + cfg.pick(0.8, 1.25) * k as f64);
        let ln = 1.7 - 0.22 * (k as f64 - cfg.pick(3.5, 2.0)).abs();
        g.add(limb(&[q - fs * ln - fa * 0.5, q, q + fs * ln - fa * 0.5], &vec![cfg.pick(0.33, 0.48); 2], 5), 0.05);
    }
    g.add(Ellipsoid(fc + fa * 3.3, v(1.3, 0.95, 0.75), M3([fa, fs, v(0.0, 0.0, 1.0)])), 0.15);
    g.sub(Sphere(fc + fa * 3.5 + v(0.0, 0.0, 0.75), 0.33), 0.04);
    for s in [-1.0, 1.0] {
        g.add(Cone(fc - fa * 2.8, fc - fa * 4.0 + fs * s * 1.1, cfg.pick(0.34, 0.5), cfg.pick(0.36, 0.5)), 0.08);
    }
    // a bottle, bobbing
    let ll = Local { c: v(-1.2, -20.6, WATER + 0.4), r: rot(0.0, 66.0, 12.0), s: 1.0 };
    g.add(ll.cone(v(0.0, 0.0, -1.0), v(0.0, 0.0, 0.9), 1.05, 1.05), 0.05);
    g.add(ll.cone(v(0.0, 0.0, 1.4), v(0.0, 0.0, 3.0), 0.55, 0.46), 0.35);
    g.add(Ring(ll.p(v(0.0, 0.0, 2.95)), ll.r.0[2].unit(), 0.42, cfg.pick(0.24, 0.34)), 0.05);
}

/// Rat in a local frame: nose toward -y, z up.
fn rat(cfg: &Cfg, f: &mut Field, ll: &Local, s: f64, tail: &[V3], dead: bool) {
    let ll = Local { c: ll.c, r: ll.r, s: ll.s * s };
    f.add(ll.ell(v(0.0, 0.7, 0.05), v(1.0, 1.45, 1.0), M3::ID), 0.1);
    f.add(ll.ell(v(0.0, -0.75, if dead { 0.0 } else { 0.25 }), v(0.75, 1.0, 0.75), M3::ID), 0.4);
    let h = if dead { v(0.0, -1.95, -0.1) } else { v(0.0, -1.75, 0.75) };
    f.add(ll.ell(h, v(0.62, 0.85, 0.58), M3::ID), 0.25);
    f.add(ll.cone(h + v(0.0, -0.4, -0.05), h + v(0.0, -1.15, -0.15), 0.42, 0.24), 0.15);
    for sx in [-1.0, 1.0] {
        f.add(
            ll.ell(
                h + v(sx * 0.55, 0.35, 0.45),
                v(cfg.pick(0.42, 0.5), cfg.pick(0.3, 0.42), cfg.pick(0.45, 0.5)),
                rot(0.0, sx * 28.0, 0.0),
            ),
            0.05,
        );
        if !cfg.fdm {
            f.sub(ll.sphere(h + v(sx * 0.6, 0.08, 0.5), 0.2), 0.05);
            f.sub(ll.sphere(h + v(sx * 0.42, -0.52, 0.3), 0.13), 0.03);
        }
        f.add(ll.ell(v(sx * 0.8, 1.2, -0.45), v(0.45, 0.8, 0.6), M3::ID), 0.15);
        let q = v(sx * 0.6, -1.1, -0.45);
        f.add(limb(&[ll.p(q), ll.p(q + v(sx * 0.12, -0.45, -0.45))], &vec![cfg.pick(0.34, 0.48); 2], 3), 0.1);
    }
    if !tail.is_empty() {
        f.add(yokai::rod(cfg, &[&[ll.p(v(0.0, 1.9, 0.0))], tail].concat(), &[0.42, 0.36, 0.32], 7), 0.12);
    }
}

/// The rat-catcher's hat, brim up, with a passenger.
fn hat(cfg: &Cfg, g: &mut Field) {
    let ll = Local { c: v(-9.6, -16.2, WATER + 0.55), r: rot(5.0, -6.0, 20.0), s: 1.0 };
    let brim = move |p: V3| {
        let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = ll.r.inv(q).0;
        let r = ((x / 1.08).powi(2) + y.powi(2)).sqrt();
        let a = y.atan2(x);
        let z0 = 0.085 * (r - 2.0).clamp(0.0, 9.0).powi(2) * (1.0 + 0.55 * (2.0 * a).cos()) + 0.12 * (3.0 * a + 1.0).sin();
        smax((z - z0).abs() - cfg.pick(0.36, 0.55), r - 4.7 - 0.15 * (5.0 * a).sin(), 0.3) * 0.75
    };
    g.add(Func(brim, ll.c - V3::splat(5.8), ll.c + V3::splat(5.8)), 0.12);
    g.add(Ring(ll.p(v(0.0, 0.0, 0.35)), ll.r.0[2].unit(), 2.5, 0.42), 0.15);
    g.sub(ll.ell(v(0.0, 0.0, 0.5), v(2.2, 2.2, 0.75), M3::ID), 0.12);
    rat(
        cfg,
        g,
        &Local { c: ll.p(v(0.1, 0.1, 1.15)), r: ll.r * rot(-6.0, 0.0, 24.0), s: 1.0 },
        1.2,
        &[ll.p(v(-0.3, 2.9, 0.9)), ll.p(v(-2.0, 3.6, 1.1)), ll.p(v(-3.3, 2.6, 1.25))],
        false,
    );
    // a feather in the band
    let p = ll.p(v(3.0, -1.6, 0.4));
    g.add(yokai::rod(cfg, &[p, p + v(1.4, -0.4, 0.7), p + v(2.8, -0.3, 0.6)], &[0.4, 0.55, 0.34], 6), 0.15);
}

/// Braced on the blocks, hauling back on the end of the tentacle. Local -y is the way it looks.
fn terrier(cfg: &Cfg, f: &mut Field) {
    let d = v(5.4, 5.4, 0.0).unit();
    let mut diam = Local { c: v(12.4, -15.0, 5.6), r: M3([-(-d).cross(v(0.0, 0.0, 1.0)) * -1.0, -d, v(0.0, 0.0, 1.0)]), s: 1.0 };
    diam.r.0[0] = diam.r.0[1].cross(diam.r.0[2]);
    let n1 = Arc::new(Noise3::new(0.55, 41));
    let fur = |p: V3| cfg.pick(0.22, 0.12) * n1.at(v(p[0], p[1], 0.45 * p[2]));
    f.add(Displace(diam.ell(v(0.0, -1.2, 0.35), v(1.55, 1.9, 1.75), M3::ID), fur, 0.2), 0.1); // chest
    f.add(Displace(diam.ell(v(0.0, 1.6, 0.0), v(1.3, 2.3, 1.35), M3::ID), fur, 0.2), 0.5);
    f.add(Displace(diam.ell(v(0.0, 3.3, -0.35), v(1.4, 1.3, 1.4), M3::ID), fur, 0.2), 0.4); // haunches, low
    f.add(
        Displace(
            limb(&[diam.p(v(0.0, -1.8, 0.9)), diam.p(v(0.0, -2.9, 1.7)), diam.p(v(0.0, -3.5, 1.9))], &[1.25, 1.05, 1.0], 4),
            fur,
            0.2,
        ),
        0.4,
    );
    let hh = Local { c: diam.p(v(0.0, -3.9, 2.0)), r: diam.r * rot(8.0, 0.0, 0.0), s: 1.0 };
    f.add(Displace(hh.ell(v(0.0, 0.0, 0.1), v(1.25, 1.2, 1.1), M3::ID), fur, 0.2), 0.2);
    f.add(hh.cuboid(v(0.0, -1.55, 0.12), v(0.72, 1.1, 0.46), 0.3, M3::ID), 0.25); // muzzle, over the tentacle
    f.add(hh.cuboid(v(0.0, -1.1, -0.95), v(0.6, 0.95, 0.36), 0.25, M3::ID), 0.2); // jaw, under it
    f.add(hh.ell(v(0.0, -2.6, 0.38), v(0.42, 0.35, 0.34), M3::ID), 0.06);
    for s in [-1.0, 1.0] {
        // folded ears
        f.add(
            limb(
                &[hh.p(v(s * 0.8, -0.2, 0.9)), hh.p(v(s * 1.15, 0.1, 1.6)), hh.p(v(s * 1.5, -0.45, 1.35))],
                &[0.55, 0.5, cfg.pick(0.32, 0.48)],
                4,
            ),
            0.1,
        );
        f.add(hh.ell(v(s * 0.55, -0.98, 0.62), v(0.48, 0.35, 0.24), rot(0.0, s * 25.0, 0.0)), 0.1); // bushy brow
        f.sub(hh.sphere(v(s * 0.62, -1.18, 0.35), 0.2), 0.04);
        // whiskers
        f.add(limb(&[hh.p(v(s * 0.55, -1.7, 0.0)), hh.p(v(s * 0.75, -1.75, -0.55))], &[0.42, cfg.pick(0.3, 0.45)], 3), 0.12);
        let fz = v(0.0, 0.0, 0.0);
        for (hip, kn, ft, r) in [
            (v(s * 0.95, -1.7, -0.6), v(s * 1.2, -2.0, -2.0), v(s * 1.3, -2.9, -3.05), 0.62),
            (v(s * 0.95, 3.0, -0.6), v(s * 1.45, 1.7, -1.7), v(s * 1.35, 2.3, -3.0), 0.8),
        ] {
            f.add(limb(&[diam.p(hip), diam.p(kn), diam.p(ft) + fz], &[r + 0.15, r * 0.8, cfg.pick(0.46, 0.55)], 6), 0.2);
            f.add(diam.ell(ft + v(0.0, -0.35, 0.0), v(0.55, 0.75, 0.42), M3::ID), 0.12);
        }
    }
    // tail straight up
    f.add(
        yokai::rod(cfg, &[diam.p(v(0.0, 4.3, 0.2)), diam.p(v(0.0, 5.0, 1.0)), diam.p(v(0.0, 5.0, 2.3))], &[0.55, 0.48, 0.38], 5),
        0.15,
    );
    // collar
    f.add(Ring(diam.p(v(0.0, -2.75, 1.45)), (diam.r * v(0.0, -1.0, 0.75).unit()).unit(), 1.13, cfg.pick(0.32, 0.42)), 0.04);
}

fn hide(p: V3, n1: &Noise3) -> f64 {
    let q = (p - MAW.c).len();
    let r = q + 1.2 * n1.at(p);
    let wrinkle = 0.34 * (2.0 * PI * r / 1.9).sin() * ((q - 7.2) / 2.0).clamp(0.0, 1.0) * ((15.0 - q) / 4.0).clamp(0.0, 1.0);
    let roll = 0.5 * (1.15 * p[2] + 1.3 * n1.at(v(p[0], p[1], 0.0)) + 0.25 * p[0]).sin() * ((13.5 - p[2]) / 4.0).clamp(0.0, 1.0);
    0.55 * n1.at(p) + wrinkle + roll
}

fn body(cfg: &Cfg, f: &mut Field, seed: u64) {
    let n1 = Arc::new(Noise3::new(4.2, seed + 20));
    let parts = [
        (v(0.0, 2.2, 14.6), v(11.0, 9.6, 9.4), 2.0),
        (v(0.0, 4.6, 19.2), v(8.4, 7.4, 7.0), 2.2),
        (v(0.0, -3.6, 13.6), v(9.8, 6.0, 7.0), 2.2),
        (v(-7.2, 3.4, 11.0), v(4.6, 5.8, 5.2), 2.0),
        (v(7.4, 3.8, 11.4), v(4.6, 5.8, 5.2), 2.0),
        (v(0.0, -3.2, 8.4), v(6.6, 5.0, 3.8), 1.8),
        (v(-2.6, 6.5, 7.6), v(4.2, 4.0, 3.0), 1.6),
        (v(-7.4, 1.4, 18.4), v(3.6, 3.6, 3.4), 1.6),
        (v(7.4, 1.2, 18.0), v(3.6, 3.6, 3.4), 1.6),
    ];
    let sack = parts.map(|(c, r, k)| (Ellipsoid(c, r, M3::ID), k));
    let (lo, hi) = bounds(sack.iter().map(|s| s.0.bbox()));
    // the lumps first, then the relief once over all of them
    let lumps = move |p: V3| sack.iter().fold(1e3, |d, (e, k)| smin(d, e.at(p), *k)) + hide(p, &n1);
    f.add(Func(lumps, lo - V3::splat(2.5), hi + V3::splat(2.5)), 2.0);
    for (i, (hip, kn, ft, s)) in LEGS.iter().copied().enumerate() {
        f.add(
            Hose::new(
                cfg,
                &[row(hip, 4.6 * s), row(kn, 3.9 * s), row(kn * 0.4 + ft * 0.6, 3.1 * s), row(ft + v(0.0, 0.0, 1.4), 3.3 * s)],
                seed + 30 + i as u64,
                0.42,
                [0.7, 1.15],
                220,
                0.0,
            ),
            1.3,
        );
        f.add(Ellipsoid(ft + v(0.0, 0.0, 0.9), v(3.9 * s, 3.9 * s, 1.5), M3::ID), 0.7);
    }
}

fn toes(f: &mut Field) {
    for ((_, _, ft, s), out) in LEGS.iter().copied().zip([[-0.45_f64, -1.0_f64], [0.45, -1.0], [0.1, 1.0]]) {
        let a0 = out[1].atan2(out[0]);
        for j in [-1.5, -0.5, 0.5, 1.5] {
            let a = a0 + 0.62 * j;
            let o = v(a.cos(), a.sin(), 0.0);
            let c = ft + o * 3.35 * s + v(0.0, 0.0, 0.85);
            let mm = M3([o, v(-o[1], o[0], 0.0), v(0.0, 0.0, 1.0)]);
            f.add(Ellipsoid(c, v(1.35, 1.05, 1.15), mm), 0.25);
            f.add(Ellipsoid(c + o * 0.85 + v(0.0, 0.0, -0.05), v(0.95, 0.72, 0.62), mm), 0.02); // nail
        }
    }
}

/// Crusted skin: plates split by cracks, over the whole creature except near the maw (and finer low down).
fn pebble(cfg: &Cfg, f: &mut Field, rng: &mut Rng, keep_out: V3) {
    if cfg.draft && cfg.fdm {
        return;
    }
    let (lo, hi) = bounds(f.near_surface(0.7).into_iter().map(|p| (p, p)));
    let (vol, reach) = ((hi - lo)[0] * (hi - lo)[1] * (hi - lo)[2], 20.0);
    // finer low down, coarser on the back
    let coats = [(cfg.pick(1.05, 1.7), cfg.pick(0.24, 0.2)), (cfg.pick(1.9, 2.6), cfg.pick(0.36, 0.26))].map(
        |(size, amp): (f64, f64)| {
            let n = (vol / size.powi(3)) as usize;
            let pts = (0..n).map(|_| V3(std::array::from_fn(|k| rng.uniform(lo[k], hi[k])))).collect();
            (Sites::new(pts, size), cfg.pick(0.5, 0.7) * size, amp)
        },
    );
    let softer = cfg.pick(0.35, 1.0);
    f.ripple(0.7, |p| {
        let top = ((p[2] - 11.0) / 7.0 + 0.12 * p[1].clamp(-4.0, 8.0)).clamp(0.0, 1.0);
        let mut out = 0.0;
        for ((sites, crack, amp), w) in coats.iter().zip([1.0 - top, top]) {
            if w > 0.0 {
                let [(_, a), (_, b)] = sites.nearest(p, reach);
                out += w * amp * (((b - a) / crack).clamp(0.0, 1.0).powf(0.6) - 0.75);
            }
        }
        let limb = ((p[0].hypot(p[1] - 3.0) - 12.0) / 2.5).clamp(0.0, 1.0); // softer on the tentacles
        -out * (1.0 - limb * softer) * (((p - keep_out).len() - 8.0) / 2.5).clamp(0.15, 1.0)
    });
}

fn warts(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for _ in 0..70 {
        let (a, el) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(-0.1, 1.5));
        let d = v(a.cos() * el.cos(), a.sin() * el.cos(), el.sin());
        let Some(p) = f.surface_point(BODY, d, 14.0) else { continue };
        if (p - MAW.c).len() < 9.5 {
            continue;
        }
        let r = rng.uniform(0.5, 1.25);
        f.add(Ellipsoid(p - d * 0.25 * r, v(r, r, 0.8 * r), axes(d, SKEW)), 0.25);
        if r > 0.85 && !cfg.fdm {
            // burst at the top
            f.sub(Sphere(p + d * r * 0.72, r * 0.42), 0.12);
        }
    }
}

fn maw(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) {
    let n1 = Arc::new(Noise3::new(1.7, seed + 50));
    let ll = *MAW;
    let nn = 46;
    let turn = |i: usize| 2.0 * PI * i as f64 / nn as f64;
    let z: Vec<f64> = (0..nn)
        .map(|i| f.surface_point(rim(turn(i), 1.0, -4.0), ll.r.0[2], 14.0).map_or(1.0, |q| (q - ll.c).dot(ll.r.0[2])))
        .collect();
    let z: Vec<f64> = (0..=nn).map(|i| (0..7).map(|j| z[(i + nn + j - 3) % nn]).sum::<f64>() / 7.0).collect();
    let round: Vec<f64> = linspace(0.0, 2.0 * PI, nn + 1).collect();
    let hole = move |p: V3| {
        let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, w] = ll.r.inv(q).0;
        let vv = y + DROOP * (x / MA).powi(2);
        let flare = 1.0 + 0.03 * w.clamp(-6.0, 4.0);
        let r = ((x / (MA * flare)).powi(2) + (vv / (MB * flare)).powi(2)).sqrt();
        let d = (r - 1.0) * MB * 0.8;
        let ridge = 0.3 * (2.1 * w + 1.5 * n1.at(p)).sin(); // ribbed gullet
        smax(d + ridge, -5.2 - w, 1.5) * 0.8
    };
    f.sub(Func(hole, ll.c - V3::splat(11.0), ll.c + V3::splat(11.0)), 0.7);
    // lips: two crumpled rolls
    for (s, r, dz) in [(1.04, 1.25, -0.1), (1.27, 0.95, -0.7)] {
        let (mut pp, mut rr) = (Vec::new(), Vec::new());
        for i in 0..=nn {
            let t = turn(i % nn);
            let fold = 0.5 + 0.5 * (9.0 * t + 2.0 * (3.0 * t + s).sin()).sin();
            let mut q = rim(t, s, z[i] + dz);
            if s > 1.1 {
                let hit = f.surface_point(rim(t, s, z[i] - 5.0), ll.r.0[2], 12.0);
                q = hit.map_or(q, |hit| hit - ll.r.0[2] * 0.25);
            }
            pp.push(q);
            rr.push(r * (0.78 + 0.36 * fold));
        }
        f.add(limb(&pp, &rr, 2), 0.45);
    }
    // fangs
    for (row, (s, n, ln, r, dz)) in [(0.95_f64, 25, 2.7_f64, 0.66, 0.35), (0.86, 20, 1.9, 0.52, -1.5)].into_iter().enumerate() {
        for j in 0..n {
            let t = 2.0 * PI * (j as f64 + 0.5 * row as f64 + rng.uniform(-0.22, 0.22)) / n as f64;
            let [x, y] = gape(t, s);
            let zz = interp(modulo(t, 2.0 * PI), &round, &z) + dz;
            let p = ll.p(v(x, y, zz));
            let inn = -(ll.r * v(x / MA, (y + DROOP) / MB, 0.0).unit());
            let side = ll.r * v(-t.sin(), t.cos(), 0.0).unit() * rng.uniform(-0.3, 0.3);
            let d = (inn + ll.r.0[2] * rng.uniform(0.25, 0.75) + side).unit();
            let n = ln * rng.uniform(0.7, 1.3) * (if t.sin() < 0.0 && row == 0 { 1.2 } else { 1.0 });
            let rrr = r * rng.uniform(0.85, 1.15);
            f.add(
                limb(
                    &[p - d * 0.7, p + d * 0.45 * n, p + d * n * 0.9 + ll.r.0[2] * 0.25 * n],
                    &[rrr.max(cfg.pick(0.0, 0.62)), (rrr * 0.8).max(cfg.pick(0.4, 0.55)), cfg.pick(0.3, 0.48)],
                    5,
                ),
                0.1,
            );
            f.add(Sphere(p - d * 0.3, rrr * 1.35), 0.3); // gum
        }
    }
}

fn eye(cfg: &Cfg, f: &mut Field, c: V3, d: V3, r: f64) {
    let d = d.unit();
    let mm = axes(d, v(0.05, 0.1, 1.0));
    let b = c + d * r * 0.55; // the ball stands well out of its socket
    f.add(Sphere(c, r * 1.25), 0.35);
    f.add(Sphere(b, r), 0.0);
    for s in [-1.0, 1.0] {
        // lids: the upper one heavy
        let w = if s < 0.0 { cfg.pick(0.36, 0.46) } else { cfg.pick(0.3, 0.42) };
        let mut q = Vec::new();
        for a in linspace(0.0, PI, 9) {
            let o = (mm.0[0] * a.cos() + mm.0[1] * s * a.sin() * (if s < 0.0 { 0.55 } else { 0.8 }) + d * (0.25 + 0.5 * a.sin()))
                .unit();
            q.push(b + o * r * 1.0);
        }
        f.add(limb(&q, &[w, w], 2), 0.12);
    }
    f.sub(
        limb(
            &[-0.42, 0.0, 0.42].into_iter().map(|vv| b + (d + mm.0[1] * vv).unit() * r * 1.03).collect::<Vec<_>>(),
            &[0.14, cfg.pick(0.32, 0.36), 0.14],
            4,
        ),
        0.03,
    );
}

fn stalk_head(cfg: &Cfg, f: &mut Field) {
    let c = v(6.3, -6.6, 33.6);
    let d = (LOOK - c).unit(); // at the kicking legs, and past them at the next one
    let mm = axes(d, v(0.0, 0.2, 1.0));
    f.add(Ellipsoid(c, v(3.3, 2.1, 2.3), mm), 0.7);
    for (x, y, r) in [(-2.25, 0.1, 1.1), (0.0, 0.55, 1.35), (2.25, 0.1, 1.1)] {
        eye(cfg, f, c + mm.0[0] * x + mm.0[1] * y + d * (if x == 0.0 { 1.55 } else { 1.05 }), (d + mm.0[0] * x * 0.14).unit(), r);
    }
    for j in 0..5 {
        // bristles of horn along the crown
        let t = -1.0 + 0.5 * j as f64;
        let o = (-d * 0.8 + v(0.0, 0.0, 1.0) + mm.0[0] * t * 0.7).unit();
        let p = c + mm.0[0] * t * 2.0 + o * 1.3;
        f.add(Cone(p, p + o * (1.9 - 0.5 * t.abs()), 0.6, cfg.pick(0.3, 0.48)), 0.2);
    }
}

/// Up from the shoulder, then twice round the pole.
fn right_tentacle(cfg: &Cfg, seed: u64) -> Hose {
    let a0 = 0.2;
    let mut hel = Vec::new();
    for j in 0..16 {
        let a = a0 + j as f64 * PI / 4.0;
        let o = POLE.r.0[0] * a.cos() + POLE.r.0[1] * a.sin();
        let r = 1.35 - 0.018 * j as f64;
        hel.push((POLE.c + o * (0.4 + r) + POLE.r.0[2] * (-2.6 + 0.36 * j as f64), r));
    }
    let p0 = hel[0].0;
    let t0 = (hel[1].0 - p0).unit();
    let mut pts = vec![
        [-7.0, 2.4, 18.4, 3.0],
        [-11.8, 3.6, 21.4, 2.3],
        [-15.0, 1.6, 23.6, 1.9],
        row(p0 - t0 * 2.4 + v(0.0, 0.6, -0.2), 1.5),
    ];
    pts.extend(hel.iter().map(|&(p, r)| row(p, r)));
    Hose::new(cfg, &pts, seed + 61, 0.24, [0.7, 1.3], 420, 2.0)
}

/// Leaf-shaped, thorny end of a tentacle, going on from the hose.
fn pad(cfg: &Cfg, f: &mut Field, h: &Hose, ll: f64, up: V3, w: f64) {
    let (c, t, r) = h.station(1.0);
    let t = (t * 0.5 + up.unit() * 0.8).unit();
    let mm = axes(t, v(0.0, 1.0, 0.3));
    let q = c + t * ll * 0.45;
    f.add(limb(&[c, q], &[r, r], 3), 0.3);
    f.add(Ellipsoid(q, v(w, 0.95, ll * 0.6), mm), 0.4);
    for s in [-1.0, 1.0] {
        f.sub(limb(&[q + mm.0[1] * s * 1.0 - t * ll * 0.4, q + mm.0[1] * s * 1.05 + t * ll * 0.45], &[0.22, 0.2], 3), 0.15);
        for j in 0..4 {
            let z = (-0.3 + 0.24 * j as f64) * ll;
            let x = w * 0.86 * (1.0 - (z / (ll * 0.6)).powi(2)).max(0.0).sqrt();
            let o = (mm.0[0] * s + t * 0.45).unit();
            f.add(
                Cone(
                    q + mm.0[0] * s * x * 0.85 + t * z,
                    q + mm.0[0] * s * x * 0.85 + t * z + o * 1.65,
                    0.6,
                    cfg.pick(0.29, 0.48),
                ),
                0.12,
            );
            for e in [-1.0, 1.0] {
                let b = q + mm.0[0] * s * x * 0.45 + mm.0[1] * e * 0.7 + t * z;
                f.add(Cone(b, b + (mm.0[1] * e + t * 0.3).unit() * 1.05, 0.55, cfg.pick(0.3, 0.48)), 0.12);
            }
        }
    }
    f.add(Cone(q + t * ll * 0.45, q + t * ll * 0.86, 0.75, cfg.pick(0.3, 0.48)), 0.2);
}

fn suckers(cfg: &Cfg, f: &mut Field, h: &Hose, side: V3, t0: f64, t1: f64, n: usize) {
    if cfg.fdm {
        return;
    }
    for i in 0..n {
        let (c, t, r) = h.station(t0 + (t1 - t0) * i as f64 / (n as f64 - 1.0));
        let o = (side - t * side.dot(t)).unit();
        let b = t.cross(o);
        for s in [-1.0, 1.0] {
            let d = (o + b * s * 0.55).unit();
            f.add(Ring(c + d * r * 0.93, d.unit(), 0.27 * r + 0.14, 0.26), 0.1);
        }
    }
}

fn catcher(cfg: &Cfg, f: &mut Field, seed: u64) {
    let n1 = Arc::new(Noise3::new(1.5, seed + 80));
    let crease = |p: V3| 0.22 * (2.6 * (p[1] + 0.5 * p[2]) + 2.2 * n1.at(p)).sin();
    let pel = v(0.2, -9.6, 18.4);
    // coat rucked up at the waist
    f.add(Displace(limb(&[v(0.1, -2.0, 15.2), v(0.2, -6.5, 17.2), pel], &[3.3, 2.9, 2.6], 5), crease, 0.3), 0.1);
    f.add(Displace(Ellipsoid(pel + v(0.0, -0.8, 0.1), v(2.75, 2.2, 2.1), M3::ID), crease, 0.3), 0.25);
    let bx = v(0.0, -1.0, 0.35).unit();
    f.add(Ring(pel + v(0.0, 0.75, -0.2), bx.unit(), 2.42, cfg.pick(0.42, 0.5)), 0.05); // belt
    let legs = [
        [pel + v(-1.45, -1.3, 0.1), v(-3.5, -16.4, 20.6), v(-4.6, -14.9, 27.6), v(-0.25, -1.0, 0.12).unit()],
        [pel + v(1.45, -1.3, 0.0), v(3.9, -16.6, 17.4), v(5.0, -21.0, 14.2), v(0.35, -0.55, -0.85).unit()],
    ];
    let mut out = Vec::new();
    for (_, [hip, kn, an, toe]) in legs.iter().copied().enumerate() {
        f.add(Displace(limb(&[hip, hip * 0.5 + kn * 0.5 + v(0.0, 0.0, 0.1), kn], &[2.0, 1.9, 1.55], 5), crease, 0.3), 0.35);
        let d = (an - kn).unit();
        f.add(limb(&[kn, kn + d * 1.6], &[1.55, 1.6], 3), 0.2);
        let top = kn + d * 2.1;
        f.add(limb(&[top, top * 0.6 + an * 0.4, an], &[1.6, 1.62, 1.2], 6), 0.05); // boot
        f.add(Ring(top, d.unit(), 1.55, cfg.pick(0.45, 0.55)), 0.05); // turned-down cuff
        f.add(Ring(top + d * 0.75, d.unit(), 1.5, cfg.pick(0.32, 0.45)), 0.12);
        for z in [0.55, 0.75] {
            f.sub(Ring(top * (1.0 - z) + an * z, (d + v(0.2, 0.2, 0.0)).unit(), 1.62, 0.2), 0.12);
        }
        let toe = (toe - d * toe.dot(d) * 0.75).unit();
        let ss = d.cross(toe).unit();
        let mut mm = M3([ss, d.cross(ss).unit() * -1.0, d]);
        mm.0[1] = mm.0[2].cross(mm.0[0]);
        let fw = if mm.0[1].dot(toe) > 0.0 { mm.0[1] } else { -mm.0[1] };
        let so = an + d * 0.95;
        f.add(Ellipsoid(so + fw * 1.35, v(1.25, 2.5, 1.0), mm), 0.35);
        f.add(Ellipsoid(so - fw * 0.35, v(1.12, 1.25, 1.15), mm), 0.2);
        // sole and heel
        f.add(Cuboid(so + fw * 1.25 + d * 0.85, v(1.15, 2.45, cfg.pick(0.33, 0.5)), 0.3, mm), 0.04);
        f.add(Cuboid(so - fw * 0.65 + d * 1.35, v(1.0, 0.75, 0.45), 0.15, mm), 0.04);
        if !cfg.fdm {
            for a in [-0.45, 0.45] {
                // hobnails
                for b in [0.6, 1.5, 2.4] {
                    f.add(Sphere(so + fw * b + ss * a + d * 1.2, 0.24), 0.03);
                }
            }
        }
        out.push((hip, kn));
    }
    // satchel strap and a patch on the seat
    f.add(Cuboid(pel + v(-0.9, -1.3, 2.0), v(0.75, 0.7, 0.3), 0.15, rot(20.0, -14.0, 10.0)), 0.05);
    // the tongue has him by the thigh
    let (hip, kn) = out[1];
    let a = (kn - hip).unit();
    let mm = axes(a, v(0.0, 0.0, 1.0));
    let mut pp = vec![MAW.p(v(3.4, -2.4, -2.5)), MAW.p(v(3.9, -2.7, 0.5))];
    for j in 0..13 {
        let q = -0.5 * PI + 0.62 * j as f64;
        pp.push(hip + a * (1.2 + 0.23 * j as f64) + (mm.0[0] * q.cos() + mm.0[1] * q.sin()) * 2.35);
    }
    pp.push(pp[pp.len() - 1] + a * 1.0 + v(0.4, 0.0, 0.9));
    pp.push(pp[pp.len() - 1] + v(0.7, -0.6, 1.0));
    f.add(limb(&pp, &[1.4, 1.2, 0.95, 0.85, 0.75, 0.7, cfg.pick(0.42, 0.55)], 3), 0.1);
    // one hand on the lip
    let [x, y] = gape(214.0_f64.to_radians(), 1.0);
    let w = MAW.p(v(x * 0.78, y * 0.72, 1.6));
    let e = MAW.p(v(x * 0.3, y * 0.35, -1.5));
    f.add(Displace(limb(&[e, e * 0.3 + w * 0.7], &[1.5, 1.3], 4), crease, 0.3), 0.15);
    f.add(limb(&[e, w], &[0.95, 0.75], 4), 0.1);
    let knn = MAW.p(v(x * 1.0, y * 0.95, 2.75));
    f.add(limb(&[w, knn], &[0.8, 0.95], 3), 0.25);
    let along = MAW.r * v(-y, x, 0.0).unit();
    for j in 0..4 {
        let b = knn + along * (j as f64 - 1.5) * cfg.pick(0.72, 0.85);
        let o = MAW.r * v(x, y, 0.0).unit();
        f.add(
            limb(
                &[b, b + o * 1.0 + MAW.r.0[2] * 0.1, b + o * 1.9 - MAW.r.0[2] * 0.75, b + o * 2.3 - MAW.r.0[2] * 1.4],
                &[cfg.pick(0.45, 0.52), cfg.pick(0.43, 0.5), cfg.pick(0.41, 0.5), cfg.pick(0.39, 0.5)],
                5,
            ),
            0.05,
        );
    }
}

fn pole(cfg: &Cfg, f: &mut Field) {
    let ll = *POLE;
    f.add(ll.cone(v(0.0, 0.0, P_LO), v(0.0, 0.0, P_HI), cfg.pick(0.55, 0.65), cfg.pick(0.55, 0.65)), 0.05);
    f.add(ll.cone(v(0.0, 0.0, P_LO), v(0.0, 0.0, P_LO + 1.0), 0.72, 0.72), 0.05);
    for z in [-7.4, 4.6, 8.0] {
        // joints of the cane
        f.add(Ring(ll.p(v(0.0, 0.0, z)), ll.r.0[2].unit(), 0.5, 0.26), 0.08);
    }
    let z = P_HI - 1.0;
    let bar = v(1.0, -0.35, 0.0).unit();
    let c = ll.p(v(0.0, 0.0, z));
    f.add(Cone(c - bar * 3.6, c + bar * 3.6, cfg.pick(0.45, 0.6), cfg.pick(0.45, 0.6)), 0.08);
    f.add(ll.sphere(v(0.0, 0.0, P_HI), 0.85), 0.1);
    f.add(limb(&[c + v(0.0, 0.0, 0.6) - bar * 0.6, c - v(0.0, 0.0, 0.6) + bar * 0.6], &[0.72, 0.72], 2), 0.1); // lashing
    // the bag: hung by the tails, noses down
    for (q, yaw, s, dz) in [(-2.4, 20.0, 1.15, 0.0), (2.5, 165.0, 1.25, -0.4)] {
        let b = c + bar * q;
        let rr = rot(0.0, 0.0, yaw) * M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
        let o = Local { c: b + v(0.0, 0.0, -4.4 + dz), r: rr, s: 1.0 };
        rat(cfg, f, &o, s, &[b + v(0.2, 0.0, -1.2), b + v(0.0, 0.0, 0.1)], true);
        f.add(Ring(b, bar.unit(), 0.62, cfg.pick(0.3, 0.45)), 0.08);
        if cfg.fdm {
            f.add(limb(&[b, o.p(v(0.0, 1.5, 0.0))], &[0.65, 0.8], 3), 0.2);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1140;
    let mut rng = Rng::new(seed);
    let diam = 50.0;
    let h = 0.13;
    let (mut f, mut g) = (yokai::new_field(cfg, diam, 43.0, h), yokai::new_field(cfg, diam, 13.0, h));
    quay(cfg, &mut g, seed);
    sewage(&mut g, seed);
    blocks(cfg, &mut g, seed);
    refuse(cfg, &mut g, &mut rng, seed);
    hat(cfg, &mut g);
    // the creature
    body(cfg, &mut f, seed);
    let st = Hose::new(cfg, &STALK, seed + 60, 0.26, [0.7, 1.2], 220, 1.5);
    f.add(st, 1.6);
    let rt = right_tentacle(cfg, seed);
    f.add(&rt, 1.0);
    let bite = v(15.75, -11.6, 7.45);
    let lt = Hose::new(
        cfg,
        &[
            [7.2, 2.2, 18.0, 3.0],
            [12.6, 3.6, 19.6, 2.3],
            [18.2, 1.4, 17.6, 1.95],
            [20.6, -3.4, 13.0, 1.6],
            [19.6, -8.2, 8.8, 1.25],
            row(bite + v(1.2, 0.6, 0.0), 0.95),
            row(bite + v(-1.4, 1.2, 0.5), 0.9),
            [12.6, -8.6, 10.6, 0.95],
        ],
        seed + 62,
        0.24,
        [0.7, 1.3],
        420,
        2.0,
    );
    f.add(&lt, 1.0);
    pebble(cfg, &mut f, &mut rng, MAW.c);
    warts(cfg, &mut f, &mut rng);
    toes(&mut f);
    suckers(cfg, &mut f, &rt, v(0.0, -0.3, -1.0), 0.14, 0.42, 9);
    suckers(cfg, &mut f, &lt, v(0.0, -0.5, -1.0), 0.14, 0.7, 14);
    let top = f.surface_point(BODY, v(0.0, 0.15, 1.0), 14.0).ok_or("no skin where top belongs")?;
    let head_top = top[2];
    maw(cfg, &mut f, &mut rng, seed);
    stalk_head(cfg, &mut f);
    pole(cfg, &mut f);
    pad(cfg, &mut f, &rt, 5.0, v(-0.6, -0.4, 0.9), 2.1);
    pad(cfg, &mut f, &lt, 5.0, v(-0.35, 0.0, 1.0), 1.9);
    catcher(cfg, &mut f, seed);
    terrier(cfg, &mut f);
    let r_top = base_dims(50.0).2;
    g.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.2 - 0.05 * p[2].clamp(0.0, 6.0)), 0.25));
    yokai::merge(&mut f, &g, 0.12);
    let m = yokai::finish(cfg, &mut f, diam, 0.004)?;
    figure(m, &[("head_top", head_top)])
}
