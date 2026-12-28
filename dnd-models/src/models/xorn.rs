//! Xorn, Medium, 25 mm base: up through the floor of a treasury, emptying the strongbox into its mouth.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::bones;
use crate::kits::common::grain;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::kits::monster::{num::Cells, otyugh, yokai};
use crate::kits::sculpt::Facets;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static BODY: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 2.3, 3.6), r: rot(12.0, 0.0, 0.0), s: 1.0 });
const LEN: f64 = 15.2;
const RW: [f64; 9] = [-1.0, 0.0, 2.0, 5.0, 8.0, 11.0, 13.0, 15.2, 17.0];
const RR: [f64; 9] = [2.6, 3.6, 4.9, 5.75, 6.0, 5.6, 5.0, 4.55, 4.5];
static MOUTH: LazyLock<V3> = LazyLock::new(|| BODY.p(v(0.0, 0.0, LEN)));
const SUNK: V3 = v(-6.9, 5.6, 0.0);
/// Right, left and rear arm: where it leaves the body (angle, height), elbow, wrist.
const ARMS: [([f64; 2], V3, V3); 3] = [
    ([208.0, 10.2], v(-9.5, -1.6, 16.6), v(-7.9, -1.6, 22.8)),
    ([-28.0, 10.2], v(9.6, -2.2, 16.8), v(8.5, -4.0, 22.8)),
    ([90.0, 10.2], v(1.6, 9.9, 17.4), v(4.6, 8.0, 23.2)),
];
const RIGHT: usize = 0;
const LEFT: usize = 1;
const REAR: usize = 2;
const LEGS: [[V3; 3]; 3] = [
    [v(0.0, -1.6, 7.2), v(0.2, -5.6, 5.8), v(0.2, -6.9, 1.3)],
    [v(3.0, 4.2, 6.6), v(6.0, 5.0, 5.2), v(6.0, 4.9, 1.3)],
    [v(-3.0, 4.2, 6.6), v(-6.3, 5.2, 5.2), v(-6.9, 5.6, -0.6)],
];
static BOX: LazyLock<Local> = LazyLock::new(|| {
    // its z points out of its mouth, y to the back
    let d = v(0.5, -0.12, -0.86).unit();
    let x = v(0.86, 0.05, 0.5).perp(d);
    Local { c: *MOUTH + v(-2.7, 0.9, 8.2), r: M3([x, d.cross(x), d]), s: 1.0 }
});
const GRIP: V3 = v(6.4, -6.5, 23.0);
/// Coin: a flat round disc with a raised rim (resin).
struct Coin {
    c: V3,
    n: V3,
    r: f64,
    t: f64,
    dish: f64,
}

impl Prim for Coin {
    fn bbox(&self) -> (V3, V3) {
        (self.c - V3::splat(self.r + 0.1), self.c + V3::splat(self.r + 0.1))
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.c;
        let z = q.dot(self.n);
        let rr = (q.dot(q) - z * z).max(0.0).sqrt();
        let dish = if z > 0.0 { self.dish * ((self.r * 0.74 - rr) / 0.08).clamp(0.0, 1.0) } else { 0.0 };
        smax(z.abs() - self.t + dish, rr - self.r, 0.08)
    }
}

/// Convex cut stone: the half spaces n . p < d in the frame at c whose z points along `axis`.
fn cut_stone(c: V3, axis: V3, planes: &[(V3, f64)], reach: f64) -> Facets {
    let m = axes(axis.unit(), SKEW);
    Facets(c, planes.iter().map(|&(n, d)| (m * n.unit(), d)).collect(), reach)
}

/// Six-sided crystal with a skewed point, from c along d.
fn crystal(cfg: &Cfg, c: V3, d: V3, r: f64, ln: f64, spin: f64) -> Facets {
    let mut pp = Vec::new();
    for j in 0..6 {
        let a = spin + j as f64 * PI / 3.0;
        let w = 1.0 + 0.16 * (3.0 * a + spin).sin();
        pp.push((v(a.cos(), a.sin(), 0.0), r * w));
        pp.push((v(a.cos(), a.sin(), 0.75), (r * (0.15 + 0.12 * a.sin()) + ln * 0.75) / 1.25));
    }
    pp.push((UP, ln - cfg.pick(0.12, 0.3)));
    pp.push((v(0.0, 0.0, -1.0), 1.0));
    cut_stone(c, d, &pp, ln + r + 1.0)
}

/// Cut gem, table towards `up`.
fn brilliant(c: V3, up: V3, r: f64) -> Facets {
    let mut pp = vec![(UP, 0.55 * r), (v(0.0, 0.0, -1.0), 1.0 * r)];
    for j in 0..8 {
        let a = j as f64 * PI / 4.0;
        let o = [a.cos(), a.sin()];
        pp.push((v(o[0], o[1], 0.0), r));
        pp.push((v(o[0], o[1], 1.0), 1.02 * r));
        pp.push((v(o[0], o[1], -0.9), 0.86 * r));
    }
    cut_stone(c, up, &pp, 1.6 * r)
}

fn floor(cfg: &Cfg, g: &mut Field, seed: u64) {
    let (n1, n2, n3) = (Arc::new(Noise3::new(2.6, seed)), Noise3::new(0.7, seed + 1), Noise3::new(3.0, seed + 2));
    let (jw, fine) = (cfg.pick(0.24, 0.36), cfg.pick(0.05, 0.0));
    let fn_ = move |p: V3| {
        let (xx, yy) = (p[0], p[1]);
        let (dx, dy) = (xx - SUNK[0], yy - SUNK[1]);
        let r = (dx * dx + dy * dy).sqrt() + 1e-06;
        let fall = (-(r - 2.4).clamp(0.0, 9.0) / 4.0).exp();
        let wave = (2.0 * PI * (r - 2.6) / 1.75).cos();
        let k = 0.45 * fall * (2.0 * PI * (r - 2.6) / 1.75).sin() / r; // the joints ripple too
        let (x, y) = (xx + dx * k + 0.12 * n3.at(v(xx, yy, 0.0)), yy + dy * k + 0.12 * n3.at(v(xx, yy, 5.0)));
        let (x, y) = (0.94 * x + 0.34 * y, -0.34 * x + 0.94 * y);
        let row = ((y + 1.2) / 4.3).floor();
        let vv = ((y + 1.2) / 4.3 - row - 0.5) * 4.3;
        let u = (modulo((x + 2.3 * row.rem_euclid(2.0)) / 5.2, 1.0) - 0.5) * 5.2;
        let e = (2.15 - vv.abs()).min(2.6 - u.abs());
        let h =
            0.55 - 0.34 * (1.0 - e / jw).clamp(0.0, 1.0).powf(1.3) + 0.07 * n1.at(v(xx, yy, 0.0)) + fine * n2.at(v(xx, yy, 0.0));
        let h = h + 0.46 * wave * fall + 0.25 * fall.powi(2);
        let rr = (xx * xx + yy * yy).sqrt();
        (p[2] - h * ((11.4 - rr) / 0.9).clamp(0.0, 1.0)) * 0.75
    };
    g.add(Func(fn_, v(-12.5, -12.5, -0.7), v(12.5, 12.5, 1.9)), 0.0);
}

fn coin(cfg: &Cfg, f: &mut Field, c: V3, n: V3, rng: &mut Rng, k: f64) {
    f.add(
        Coin {
            c,
            n: n.unit(),
            r: rng.uniform(0.78, 0.98) * cfg.pick(1.0, 1.12),
            t: cfg.pick(0.35, 0.52),
            dish: cfg.pick(0.07, 0.0),
        },
        k,
    );
}

/// Heap of coins on the floor.
fn heap(cfg: &Cfg, g: &mut Field, c: V3, rad: V3, n: usize, rng: &mut Rng) {
    g.add(Ellipsoid(c, rad - v(0.3, 0.3, 0.25), M3::ID), 0.3);
    for _ in 0..n {
        let (a, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.0).powf(0.55));
        let (x, y) = (q * a.cos(), q * a.sin());
        let p = c + v(x * rad[0], y * rad[1], rad[2] * (1.0 - q * q).max(0.0).sqrt());
        if p[0].hypot(p[1]) > 10.7 {
            continue;
        }
        let nn = (v(x / rad[0], y / rad[1], 0.65 / rad[2]) + rng.normal3(0.0, 0.16)).unit();
        let p = lay(g, p[0], p[1], 0.12, 9.0);
        coin(cfg, g, p, nn, rng, 0.04);
    }
}

fn hoard(cfg: &Cfg, g: &mut Field, rng: &mut Rng, seed: u64) {
    heap(cfg, g, v(-6.3, -5.6, 0.3), v(3.9, 3.5, 2.1), cfg.choose(75, 50), rng);
    heap(cfg, g, v(5.0, -8.6, 0.2), v(2.6, 1.7, 0.9), cfg.choose(22, 14), rng);
    // sword stuck in the heap
    g.apply_ops(&bones::sword(cfg, v(-7.6, -4.4, 0.2), v(0.06, -0.24, 1.0), 6.6, 12.0));
    if cfg.fdm {
        let (t, d) = (v(-7.6, -4.4, 0.2), v(0.06, -0.24, 1.0).unit());
        g.add(limb(&[t + d * 7.0, t + d * 10.6], &[0.72, 0.66], 3), 0.1);
        g.add(limb(&[t, t + d * 6.8], &[0.82, 0.82], 3), 0.05);
    }
    // goblet on its side
    let ll = Local { c: v(-4.3, -8.3, 1.75), r: axes(v(0.45, -0.85, 0.32).unit(), SKEW), s: 1.0 };
    g.add(ll.ell(v(0.0, 0.0, 0.9), v(1.15, 1.15, 1.35), M3::ID), 0.1);
    g.sub(ll.ell(v(0.0, 0.0, 2.3), v(cfg.pick(0.68, 0.45), cfg.pick(0.68, 0.45), cfg.pick(1.4, 0.8)), M3::ID), 0.06);
    g.sub(Cuboid(ll.p(v(0.0, 0.0, 2.9)), v(1.6, 1.6, 1.0), 0.0, ll.r), 0.06);
    g.add(ll.cone(v(0.0, 0.0, -0.3), v(0.0, 0.0, -1.6), 0.4, 0.4), 0.2);
    g.add(ll.sphere(v(0.0, 0.0, -0.85), 0.55), 0.1);
    g.add(Coin { c: ll.p(v(0.0, 0.0, -1.8)), n: ll.r.0[2], r: 0.95, t: cfg.pick(0.32, 0.5), dish: cfg.pick(0.07, 0.0) }, 0.15);
    if !cfg.fdm {
        for j in 0..8 {
            // gadroons
            let a = j as f64 * PI / 4.0;
            g.sub(ll.cone(v(1.2 * a.cos(), 1.2 * a.sin(), 0.1), v(1.24 * a.cos(), 1.24 * a.sin(), 1.2), 0.17, 0.17), 0.08);
        }
    }
    // the kobold's sack
    let n1 = Arc::new(Noise3::new(1.2, seed + 7));
    let s = v(8.3, -4.4, 1.5);
    let d = v(-0.55, -0.8, -0.05).unit();
    let pleat = move |p: V3| 0.16 * n1.at(p) + 0.1 * (3.2 * (p[0] - p[1]) + 2.0 * n1.at(p)).sin();
    g.add(Displace(Ellipsoid(s, v(1.9, 1.75, 1.5), rot(0.0, 8.0, 40.0)), pleat, 0.3), 0.2);
    g.add(limb(&[s + d * 1.2, s + d * 1.9, s + d * 2.7], &[1.0, 0.62, 0.95], 4), 0.2);
    g.add(Ring(s + d * 1.95, d.unit(), 0.68, cfg.pick(0.24, 0.36)), 0.05);
    // a jar
    let jt = Local { c: v(1.4, 9.0, 1.0), r: axes(v(0.12, 0.05, 1.0).unit(), SKEW), s: 1.0 };
    g.add(jt.ell(UP, v(1.45, 1.45, 1.6), M3::ID), 0.1);
    g.add(jt.cone(v(0.0, 0.0, 2.3), v(0.0, 0.0, 3.1), 0.75, 0.75), 0.2);
    g.add(Ring(jt.p(v(0.0, 0.0, 3.4)), jt.r.0[2].unit(), 0.72, cfg.pick(0.32, 0.42)), 0.08);
    if !cfg.fdm {
        g.sub(jt.cone(v(0.0, 0.0, 3.2), v(0.0, 0.0, 4.4), 0.38, 0.38), 0.05);
    }
    for z in [0.7, 1.5] {
        g.sub(Ring(jt.p(v(0.0, 0.0, z)), jt.r.0[2].unit(), 1.5, cfg.pick(0.13, 0.2)), 0.06);
    }
    // strays
    for [x, y] in [
        [-2.2, -10.3],
        [2.0, -10.0],
        [10.3, -0.6],
        [9.6, 1.5],
        [3.8, 9.7],
        [-1.3, 10.1],
        [-10.3, -0.8],
        [10.2, 0.6],
        [-3.4, 9.6],
        [4.0, 7.4],
        [-9.9, -2.6],
    ] {
        let p = lay(g, x, y, 0.2, 9.0);
        coin(cfg, g, p, v(rng.normal(0.0, 0.16), rng.normal(0.0, 0.16), 1.0), rng, 0.04);
    }
}

/// p in the frame of l.
fn loc(l: &Local, p: V3) -> [f64; 3] {
    l.r.0.map(|e| (p - l.c).dot(e))
}
fn shoulder(k: usize) -> V3 {
    let [a, w] = ARMS[k].0;
    let a = a.to_radians();
    BODY.p(v(4.3 * a.cos(), 4.3 * a.sin(), w))
}

fn palm(k: usize) -> V3 {
    let w = ARMS[k].2;
    match k {
        RIGHT => BOX.p(v(-3.9, 0.0, 0.2)),
        LEFT => w + v(-0.3, -0.7, 0.9),
        _ => w + v(0.2, -0.7, 1.0),
    }
}
fn mass(f: &mut Field) {
    let fn_ = move |p: V3| {
        let [x, y, w] = loc(&BODY, p);
        let a = y.atan2(x);
        let r = interp(w, &RW, &RR) * (1.0 + 0.055 * (3.0 * a + PI / 2.0).cos());
        let rim = LEN + 0.9 * (3.0 * a - PI / 2.0).cos(); // the lips come to a point above each eye
        smax(smax(x.hypot(y) - r, w - rim, 0.9), -w, 1.6) * 0.8
    };
    f.add(Func(fn_, BODY.p(v(0.0, 0.0, 8.0)) - V3::splat(11.5), BODY.p(v(0.0, 0.0, 8.0)) + V3::splat(11.5)), 0.0);
    for (k, &(_, e, w)) in ARMS.iter().enumerate() {
        let s = shoulder(k);
        f.add(limb(&[s, s * 0.45 + e * 0.55, e], &[2.5, 1.95, 1.7], 5), 1.0);
        f.add(limb(&[e, e * 0.6 + w * 0.4, w], &[1.65, 1.85, 1.3], 5), 0.35);
        f.add(limb(&[w, palm(k)], &[1.3, 1.4], 4), 0.4);
    }
    for [h, kn, ft] in LEGS {
        f.add(limb(&[h, kn, ft], &[3.0, 2.45, 2.0], 7), 0.9);
    }
}

/// Break the surface into tilted facets of rock.
fn crust(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let near = f.near_surface(0.8);
    let (lo, hi) = near.iter().fold((near[0], near[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let (lo, hi) = (lo - V3::splat(1.0), hi + V3::splat(1.0));
    let mut layers = Vec::new();
    for (size, amp) in [(cfg.pick(2.7, 3.0), cfg.pick(0.56, 0.5)), (1.15, 0.07)].into_iter().take(cfg.choose(2, 1)) {
        let e = hi - lo;
        let n = (e[0] * e[1] * e[2] / f64::powi(size, 3)) as usize;
        let pts = (0..n)
            .map(|_| v(rng.uniform(lo[0], hi[0]), rng.uniform(lo[1], hi[1]), rng.uniform(lo[2], hi[2])))
            .collect::<Vec<_>>();
        let tilt = pts.iter().map(|_| rng.normal3(0.0, 0.28)).collect::<Vec<_>>();
        let off = rng.uniforms(-0.45, 0.45, n);
        layers.push((size, amp, Cells::new(&pts, size), pts, tilt, off));
    }
    f.ripple(0.8, |p| {
        let facet = |(size, amp, cells, pts, tilt, off): &(f64, f64, Cells, Vec<V3>, Vec<V3>, Vec<f64>)| {
            let [(j, d0), (_, d1)] = cells.nearest::<2>(p);
            let e = ((d1 - d0) / (0.34 * size)).clamp(0.0, 1.0);
            let q = ((p - pts[j]).dot(tilt[j]) / (0.6 * size)).clamp(-0.55, 0.55);
            amp * (e.powf(0.7) * (0.75 + 0.3 * off[j] + q) - 0.55)
        };
        -layers.iter().map(facet).sum::<f64>()
    });
}
/// Clusters grown out of the shoulders, knees and back: one large crystal and a few round its foot.
fn crystals(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let outward = |p: V3| v(p[0], p[1], 0.0).unit();
    let mut spots = [(RIGHT, 0.1, 1.25), (LEFT, 0.3, 1.15), (REAR, -0.2, 1.15)]
        .map(|(k, t, s)| (shoulder(k) * 0.6 + ARMS[k].1 * 0.4, (UP + outward(ARMS[k].1) * t).unit(), s))
        .to_vec();
    spots.extend(LEGS.iter().zip([1.3, 0.8, 0.8]).map(|(l, t)| (l[1], (outward(l[1]) * t + UP).unit(), 1.0)));
    spots.extend(
        [(1.75_f64, 5.6, 1.35), (-2.35, 5.6, 1.2), (0.0, 5.0, 1.1)]
            .map(|(a, w, s)| (BODY.p(v(0.0, 0.0, w)), BODY.r * v(a.cos(), a.sin(), 0.7).unit(), s)),
    );
    for (c, d, s) in spots {
        let Some(p) = f.surface_point(c, d, 9.0) else { continue };
        let mm = axes(d, SKEW);
        let a0 = rng.uniform(0.0, 6.0);
        for j in 0..5 {
            let o = if j == 0 { V3::default() } else { mm * v((a0 + 1.57 * j as f64).cos(), (a0 + 1.57 * j as f64).sin(), 0.0) };
            let vv = (d + o * 0.62).unit();
            let q = p + o * 0.7 * s - vv * 0.9;
            let ln = s * (if j == 0 { 3.3 } else { rng.uniform(1.7, 2.5) }) + 0.6;
            f.add(
                crystal(cfg, q, vv, cfg.pick(0.48, 0.72).max(s * (if j == 0 { 0.56 } else { 0.4 })), ln, rng.uniform(0.0, 1.0)),
                0.03,
            );
        }
    }
}

fn foot(cfg: &Cfg, f: &mut Field, ft: V3, out: [f64; 2]) {
    let a0 = out[1].atan2(out[0]);
    for t in [-0.72, 0.0, 0.72] {
        let o = v((a0 + t).cos(), (a0 + t).sin(), 0.0);
        let b = v(ft[0], ft[1], 1.45) + o * 1.0;
        f.add(limb(&[b, b + o * 1.3 + v(0.0, 0.0, 0.1), b + o * 2.0 - v(0.0, 0.0, 0.45)], &[1.15, 0.98, 0.72], 5), 0.25);
        f.add(
            limb(
                &[b + o * 1.75 - v(0.0, 0.0, 0.1), b + o * 2.7 - v(0.0, 0.0, 0.2), b + o * 3.35 - v(0.0, 0.0, 0.75)],
                &[0.66, 0.52, cfg.pick(0.32, 0.56)],
                5,
            ),
            0.04,
        );
    }
}

/// Finger of rock, two joints, and a hooked claw ending at tip.
fn talon(cfg: &Cfg, f: &mut Field, base: V3, tip: V3, bulge: V3, s: f64) {
    let m1 = base * 0.66 + tip * 0.34 + bulge * 0.85;
    let m2 = base * 0.36 + tip * 0.64 + bulge;
    f.add(limb(&[base, m1], &[0.95 * s, 0.76 * s], 3), 0.2);
    f.add(Sphere(m1, 0.84 * s), 0.08);
    f.add(limb(&[m1, m2], &[0.7 * s, 0.6 * s], 3), 0.05);
    f.add(limb(&[m2, m2 * 0.45 + tip * 0.55 + bulge * 0.18, tip], &[0.66 * s, 0.5 * s, cfg.pick(0.31, 0.56)], 5), 0.05);
}

fn mouth(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) {
    let n1 = Arc::new(Noise3::new(1.4, seed + 30));
    let ll = Local { c: *MOUTH, r: BODY.r, s: 1.0 };
    let lip = |a: f64| 0.9 * (3.0 * a - PI / 2.0).cos();
    let at = Local { c: *MOUTH, r: BODY.r, s: 1.0 };
    let hole = move |p: V3| {
        let [x, y, w] = loc(&at, p);
        let rr = interp(w, &[-6.0, -3.0, -0.5, 1.6], &[1.6, 2.6, 3.25, 3.7]) + (w * 4.2 + n1.at(p)).sin() * 0.16;
        smax(x.hypot(y) - rr, -5.0 - w, 0.8) * 0.8
    };
    f.sub(Func(hole, ll.c - V3::splat(6.2), ll.c + V3::splat(6.2)), 0.35);
    let nn = 36;
    let pp = linspace(0.0, 2.0 * PI, nn + 1).map(|a| ll.p(v(3.85 * a.cos(), 3.85 * a.sin(), lip(a) + 0.1))).collect::<Vec<_>>();
    f.add(
        limb(
            &pp,
            &linspace(0.0, 2.0 * PI, 145).map(|t| 0.78 + 0.2 * (9.0 * t + 0.6 * (4.0 * t).sin()).sin().abs()).collect::<Vec<_>>(),
            4,
        ),
        0.3,
    );
    for j in 0..23 {
        // creases across the lips
        let a = 2.0 * PI * (j as f64 + rng.uniform(-0.25, 0.25)) / 23.0;
        let (c, o) = (ll.p(v(3.85 * a.cos(), 3.85 * a.sin(), lip(a) + 0.1)), ll.r * v(a.cos(), a.sin(), 0.0));
        f.sub(
            limb(
                &[c + o * 1.05 - ll.r.0[2] * 0.5, c + o * 0.75 + ll.r.0[2] * 0.75, c - o * 0.3 + ll.r.0[2] * 1.0],
                &[0.12, cfg.pick(0.26, 0.3), 0.12],
                4,
            ),
            0.2,
        );
    }
    for (m, rr, ln, r, dz, up) in [(18, 3.45_f64, 1.75_f64, 0.46_f64, 0.35_f64, 0.95_f64), (13, 3.0, 1.35, 0.42, -1.05, 0.55)] {
        let m = cfg.choose(m, m * 2 / 3);
        for j in 0..m {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.15, 0.15)) / m as f64;
            let o = ll.r * v(a.cos(), a.sin(), 0.0);
            let p = ll.p(v(rr * a.cos(), rr * a.sin(), lip(a) * (if dz > 0.0 { 1.0 } else { 0.6 }) + dz));
            let d = (ll.r.0[2] * up - o * 0.75).unit();
            let n = ln * rng.uniform(0.8, 1.2);
            f.add(
                limb(
                    &[p - d * 0.5, p + d * n * 0.5, p + d * n * 0.95 + ll.r.0[2] * 0.15],
                    &[r.max(cfg.pick(0.0, 0.6)), (r * 0.85).max(cfg.pick(0.0, 0.55)), cfg.pick(0.29, 0.54)],
                    4,
                ),
                0.08,
            );
        }
    }
}

/// Three, each in a brow of rock.
fn eyes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let aim = [(-90.0, v(0.5, -1.0, 0.1).unit()), (30.0, v(0.8, 0.45, 0.15).unit()), (150.0, v(-0.7, 0.75, 0.1).unit())];
    for (ang, look) in aim {
        let a = f64::to_radians(ang);
        let o = BODY.r * v(a.cos(), a.sin(), 0.0);
        let c = BODY.p(v(0.0, 0.0, 9.6));
        let p = f.surface_point(c, o, 9.0).ok_or("no skin where p belongs")?;
        f.add(Ellipsoid(p - o * 0.7, v(2.6, 2.3, 1.4), axes(o, UP)), 0.5);
        otyugh::eye(cfg, f, p - o * 0.35, (o + look * 0.8).unit(), 1.75);
        let ss = o.cross(BODY.r.0[2]);
        for t in [-1.0, -0.33, 0.33, 1.0] {
            // brow: four slabs
            let q = p + ss * t * 2.05 + BODY.r.0[2] * (2.3 - 0.6 * t * t) + o * (0.3 - 0.35 * t * t);
            f.add(Cuboid(q, v(0.82, 0.6, 0.95), 0.12, M3([ss, BODY.r.0[2], -o]) * rot(18.0, 0.0, 16.0 * t)), 0.08);
        }
    }
    Ok(())
}

fn strongbox(cfg: &Cfg, f: &mut Field) {
    let ll = &*BOX;
    let e = v(3.2, 2.1, 1.75);
    f.add(ll.cuboid(v(0.0, 0.0, 0.0), e, 0.15, M3::ID), 0.05);
    f.sub(ll.cuboid(v(0.0, 0.0, 1.2), v(e[0] - cfg.pick(0.75, 1.1), e[1] - cfg.pick(0.75, 1.1), 1.7), 0.1, M3::ID), 0.04);
    for z in [-0.6, 0.55] {
        // planks
        for s in [-1.0, 1.0] {
            f.sub(ll.cone(v(-3.2, s * (e[1] + 0.06), z), v(3.2, s * (e[1] + 0.06), z), 0.15, 0.15), 0.04);
            f.sub(ll.cone(v(s * (e[0] + 0.06), -2.1, z), v(s * (e[0] + 0.06), 2.1, z), 0.15, 0.15), 0.04);
        }
    }
    for y in [-0.7, 0.7] {
        f.sub(ll.cone(v(-3.2, y, -e[2] - 0.06), v(3.2, y, -e[2] - 0.06), 0.15, 0.15), 0.04);
    }
    // lid, hanging open from the back edge
    let mm = ll.r * rot(-14.0, 0.0, 0.0);
    let sy = ll.r.0[1][1].signum();
    let hh = Local { c: ll.p(v(0.0, e[1] * sy, e[2])), r: mm, s: 1.0 };
    f.add(hh.cuboid(v(0.0, sy * 0.25, 2.0), v(3.2, cfg.pick(0.42, 0.6), 2.0), 0.15, M3::ID), 0.12);
    for x in [-2.1, 2.1] {
        // iron straps with studs
        f.add(ll.cuboid(v(x, 0.0, 0.0), v(0.42, e[1] + 0.22, e[2] + 0.02), 0.1, M3::ID), 0.03);
        f.sub(ll.cuboid(v(x, 0.0, 1.4), v(0.6, e[1] - cfg.pick(0.75, 1.1), 1.6), 0.1, M3::ID), 0.02);
        f.add(ll.cuboid(v(x, 0.0, -0.2), v(0.42, e[1] - 0.1, e[2]), 0.1, M3::ID), 0.03);
        f.add(hh.cuboid(v(x, sy * 0.25, 2.0), v(0.42, cfg.pick(0.62, 0.8), 2.02), 0.1, M3::ID), 0.03);
        for z in [-1.1, 0.0, 1.1] {
            f.add(ll.sphere(v(x, -sy * (e[1] + 0.24), z), 0.23), 0.03);
            f.add(ll.sphere(v(x, z, -e[2] - 0.05), 0.25), 0.03);
        }
    }
    f.add(ll.cuboid(v(0.0, -sy * (e[1] + 0.1), 0.95), v(0.62, 0.3, 0.72), 0.12, M3::ID), 0.03);
    f.sub(ll.sphere(v(0.0, -sy * (e[1] + 0.42), 0.85), 0.24), 0.03);
}

/// The stream of coins, and the gullet full of them.
fn pour(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (a, b) = (BOX.p(v(0.7, 0.0, 0.9)), *MOUTH + BODY.r * v(-0.1, 0.1, -2.6));
    let pts = vec![a, a * 0.7 + b * 0.3 + v(0.55, 0.0, 0.6), a * 0.35 + b * 0.65 + v(0.45, 0.0, 0.3), b];
    f.add(limb(&pts, &[1.05, 0.72, 0.66, 1.1], 6), 0.1);
    f.add(BOX.ell(v(0.4, 0.0, 0.9), v(2.3, 1.35, 0.9), M3::ID), 0.1);
    f.add(Ellipsoid(*MOUTH - BODY.r.0[2] * 3.4, v(2.9, 2.9, 1.9), BODY.r), 0.1);
    let q = |t: f64| {
        V3(std::array::from_fn(|k| interp(t, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &pts.iter().map(|p| p[k]).collect::<Vec<_>>())))
    };
    for i in 0..72 {
        let c = q((i as f64 * 59.0 / 71.0).floor() / 59.0);
        let o = rng.normal3(0.0, 1.0).cross(b - a).unit();
        let w = 0.72 + 0.55 * (i as f64 / 72.0 - 0.45).abs();
        coin(cfg, f, c + o * w * rng.uniform(0.8, 1.25), (o + rng.normal3(0.0, 0.38)).unit(), rng, 0.04);
    }
    for _ in 0..24 {
        let (x, y) = (rng.uniform(-2.2, 2.2), rng.uniform(-2.2, 2.2));
        if x.hypot(y) < 2.4 {
            coin(
                cfg,
                f,
                *MOUTH + BODY.r * v(x, y, -1.5 - 0.1 * (x * x + y * y)),
                BODY.r * (v(x * 0.2, y * 0.2, 1.0) + rng.normal3(0.0, 0.3)).unit(),
                rng,
                0.04,
            );
        }
    }
    for _ in 0..20 {
        let (x, y) = (rng.uniform(-2.2, 2.2), rng.uniform(-1.2, 1.2));
        coin(cfg, f, BOX.p(v(x, y, 1.55 - 0.12 * x * x)), BOX.r * (UP + rng.normal3(0.0, 0.4)).unit(), rng, 0.04);
    }
}

fn crown(cfg: &Cfg, f: &mut Field, c: V3, up: V3) {
    let ll = Local { c: c, r: axes(up.unit(), v(0.0, 1.0, 0.0)), s: 1.0 };
    let rr = 1.85;
    let wall = cfg.pick(0.35, 0.6);
    let at = Local { c: ll.c, r: ll.r, s: 1.0 };
    let band = move |p: V3| {
        let [x, y, w] = loc(&at, p);
        let a = y.atan2(x);
        let top = 0.75 + 1.5 * (1.0 - (modulo(a / (2.0 * PI) * 7.0, 1.0) - 0.5).abs() * 2.0).powf(1.2);
        smax((x.hypot(y) - rr - w * 0.1).abs() - wall, (w - top).max(-0.7 - w), 0.12) * 0.7
    };
    f.add(Func(band, ll.c - V3::splat(3.2), ll.c + V3::splat(3.2)), 0.04);
    f.add(Ring(ll.p(v(0.0, 0.0, -0.5)), ll.r.0[2].unit(), rr, cfg.pick(0.46, 0.6)), 0.04);
    for j in 0..7 {
        let a = 2.0 * PI * (j as f64 + 0.5) / 7.0;
        f.add(ll.sphere(v((rr + 0.22) * a.cos(), (rr + 0.22) * a.sin(), 2.15), cfg.pick(0.4, 0.52)), 0.08);
        if !cfg.fdm {
            f.add(ll.sphere(v((rr + 0.35) * a.cos(), (rr + 0.35) * a.sin(), 0.35), 0.26), 0.03);
        }
    }
}

/// Upside down, both arms round the gem, kicking.
fn kobold(cfg: &Cfg, f: &mut Field, seed: u64) {
    let n1 = Arc::new(Noise3::new(0.45, seed + 60));
    let skin = grain([(cfg.pick(0.09, 0.0), &n1)]);
    let (hip, ch, nk) = (v(6.2, -7.2, 17.0), v(5.9, -7.4, 14.3), v(5.7, -7.7, 12.9));
    f.add(
        limb(
            &[GRIP + v(0.5, 0.2, 2.0), GRIP + v(0.1, 0.0, 0.9), GRIP, v(7.1, -6.7, 20.9), v(6.0, -6.5, 19.0), hip],
            &[cfg.pick(0.33, 0.54), cfg.pick(0.45, 0.54), 0.54, 0.6, 0.72, 1.0],
            7,
        ),
        0.1,
    );
    f.add(Displace(limb(&[hip, hip * 0.5 + ch * 0.5, ch], &[1.12, 1.02, 1.3], 5), skin.clone(), 0.1), 0.25);
    f.add(limb(&[ch, nk], &[0.95, 0.72], 3), 0.25);
    for j in 0..5 {
        // belly scutes are on the far side; spines down the back
        let q = hip * (1.0 - j as f64 / 4.0) + ch * (j as f64 / 4.0);
        f.add(limb(&[q + v(0.0, 0.7, 0.0), q + v(0.0, 1.55, -0.25)], &[0.45, cfg.pick(0.3, 0.48)], 2), 0.08);
    }
    // belt and loincloth fallen the wrong way
    f.add(Ring(hip + v(0.0, 0.0, -0.5), (ch - hip).unit(), 1.08, cfg.pick(0.27, 0.36)), 0.04);
    f.add(
        limb(
            &[hip + v(-0.1, -1.05, -0.4), hip + v(-0.2, -1.4, -1.2), hip + v(-0.4, -1.3, -2.0)],
            &[0.55, 0.6, cfg.pick(0.42, 0.5)],
            4,
        ),
        0.06,
    );
    // head: crown down, snout to the viewer
    let fw = v(-0.35, -0.9, 0.22).unit();
    let up = (v(0.0, 0.12, -1.0) - fw * v(0.0, 0.12, -1.0).dot(fw)).unit();
    // local -y ahead, z the crown
    let hh = Local { c: nk + v(-0.1, -0.35, -1.35), r: M3([(-fw).cross(up), -fw, up]), s: 1.16 };
    f.add(hh.ell(v(0.0, 0.1, 0.1), v(1.12, 1.25, 1.0), M3::ID), 0.3);
    f.add(hh.cuboid(v(0.0, -1.35, -0.12), v(0.62, 0.95, 0.34), 0.28, M3::ID), 0.35);
    f.add(hh.cuboid(v(0.0, -1.05, -0.82), v(0.5, 0.85, cfg.pick(0.28, 0.5)), 0.24, rot(12.0, 0.0, 0.0)), 0.15);
    if !cfg.fdm {
        f.sub(hh.cone(v(-0.75, -2.0, -0.5), v(0.75, -2.0, -0.5), 0.13, 0.13), 0.05);
    }
    for s in [-1.0, 1.0] {
        f.add(hh.sphere(v(s * 0.4, -2.1, 0.12), 0.24), 0.12);
        f.add(hh.sphere(v(s * 0.68, -0.72, 0.42), 0.44), 0.04);
        f.sub(hh.sphere(v(s * 0.86, -1.1, 0.46), 0.17), 0.03);
        f.add(
            limb(
                &[hh.p(v(s * 0.35, -1.05, 0.8)), hh.p(v(s * 0.95, -0.55, 0.88))],
                &[cfg.pick(0.27, 0.42), cfg.pick(0.3, 0.42)],
                3,
            ),
            0.08,
        );
        f.add(
            limb(
                &[hh.p(v(s * 0.6, 0.55, 0.65)), hh.p(v(s * 0.85, 1.35, 1.2)), hh.p(v(s * 0.85, 2.0, 1.95))],
                &[0.48, cfg.pick(0.42, 0.5), cfg.pick(0.3, 0.52)],
                5,
            ),
            0.1,
        );
        f.add(limb(&[hh.p(v(s * 0.9, 0.35, -0.1)), hh.p(v(s * 1.65, 0.9, 0.05))], &[0.5, cfg.pick(0.32, 0.52)], 3), 0.12);
    }
    // the gem and the arms
    let gem = ch + v(-0.35, -2.05, 0.2);
    f.add(brilliant(gem, v(-0.25, -0.9, 0.4), 1.6), 0.02);
    for (s, el) in [(-1.0, v(-2.0, -0.9, 0.9)), (1.0, v(1.9, -1.0, 0.5))] {
        let sh = ch + v(s * 1.05, -0.25, -0.35);
        let e = ch + el;
        let w = gem + v(s * 1.45, -0.35, if s < 0.0 { 0.5 } else { -0.5 });
        f.add(limb(&[sh, e], &[0.62, cfg.pick(0.48, 0.54)], 4), 0.2);
        f.add(limb(&[e, w], &[cfg.pick(0.5, 0.54), cfg.pick(0.4, 0.54)], 4), 0.1);
        for j in [-1.0, 0.0, 1.0] {
            let q = w + v(0.0, 0.0, j * cfg.pick(0.42, 0.5));
            f.add(
                limb(
                    &[w, q + v(-s * 0.2, -0.35, 0.0), q + v(-s * 0.75, -0.5, 0.0)],
                    &[cfg.pick(0.32, 0.5), cfg.pick(0.31, 0.5), cfg.pick(0.29, 0.5)],
                    4,
                ),
                0.04,
            );
        }
    }
    // legs
    for [hp, kn, an, toe] in [
        [v(0.75, 0.0, 0.2), v(2.6, -0.6, 1.2), v(3.1, 0.3, 3.1), v(0.2, -0.75, 0.7)],
        [v(-0.75, -0.1, 0.1), v(-2.4, -1.1, 1.5), v(-2.9, -0.2, 3.2), v(-0.45, -0.7, 0.6)],
    ] {
        let (hp, kn, an, toe) = (hip + hp, hip + kn, hip + an, toe.unit());
        f.add(limb(&[hp, hp * 0.5 + kn * 0.5, kn], &[0.85, 0.8, 0.56], 4), 0.2);
        f.add(limb(&[kn, kn * 0.6 + an * 0.4, an], &[0.54, 0.56, cfg.pick(0.4, 0.54)], 4), 0.1);
        let ss = toe.cross(an - kn).unit();
        f.add(limb(&[an, an + toe * 0.9], &[0.5, 0.55], 3), 0.15);
        for j in [-1.0, 0.0, 1.0] {
            let b = an + toe * 0.8;
            f.add(
                limb(
                    &[b, b + toe * 0.7 + ss * j * 0.5, b + toe * 1.25 + ss * j * 0.62 - (an - kn).unit() * 0.15],
                    &[cfg.pick(0.42, 0.54), cfg.pick(0.36, 0.54), cfg.pick(0.28, 0.54)],
                    4,
                ),
                0.06,
            );
        }
    }
}

fn hands(cfg: &Cfg, f: &mut Field) {
    // right: round the end of the strongbox
    let sy = BOX.r.0[1][1].signum();
    let hand = palm(RIGHT);
    talon(cfg, f, hand, BOX.p(v(-0.5, -sy * 2.35, -0.6)), BOX.r * v(-0.7, -sy * 1.5, 0.0), 0.95);
    talon(cfg, f, hand, BOX.p(v(-0.2, 0.3, -2.15)), BOX.r * v(-0.7, 0.0, -1.2), 0.95);
    talon(cfg, f, hand, BOX.p(v(-0.7, sy * 2.35, -0.3)), BOX.r * v(-0.7, sy * 1.5, 0.0), 0.95);
    // left: pinching the tail
    let hand = palm(LEFT);
    talon(cfg, f, hand, GRIP + v(-0.5, -0.45, -0.1), v(0.5, -0.9, 0.95), 0.9);
    talon(cfg, f, hand, GRIP + v(-0.75, 0.3, 0.6), v(-0.4, 0.5, 1.3), 0.9);
    talon(cfg, f, hand, GRIP + v(0.45, -0.25, -0.6), v(0.9, -0.7, -0.6), 0.9);
    // rear: the crown hangs on its talons
    let hand = palm(REAR);
    let (c, up) = (v(5.0, 3.6, 26.2), v(0.3, -0.35, 1.0).unit());
    crown(cfg, f, c, up);
    let back = (hand - c).unit();
    talon(cfg, f, hand, c + back * 1.0 + v(0.0, 0.0, -0.9), v(0.0, 0.2, 2.6), 0.9);
    talon(cfg, f, hand, c + v(-1.7, 0.5, -0.5), v(-1.0, 0.2, 0.0), 0.9);
    talon(cfg, f, hand, c + v(1.6, 0.8, -1.1), v(1.0, 0.2, -0.2), 0.9);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1973;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (mut f, mut g) = (yokai::new_field(cfg, diam, 33.0, 0.09), yokai::new_field(cfg, diam, 14.0, 0.09));
    floor(cfg, &mut g, seed);
    hoard(cfg, &mut g, &mut rng, seed);
    mass(&mut f);
    crust(cfg, &mut f, &mut rng);
    crystals(cfg, &mut f, &mut rng);
    for (leg, out) in LEGS.iter().zip([[0.05, -1.0], [0.75, 0.65]]) {
        foot(cfg, &mut f, leg[2], out);
    }
    eyes(cfg, &mut f)?;
    mouth(cfg, &mut f, &mut rng, seed);
    let head_top = MOUTH[2] + 1.3;
    strongbox(cfg, &mut f);
    pour(cfg, &mut f, &mut rng);
    hands(cfg, &mut f);
    kobold(cfg, &mut f, seed);
    let r_top = base_dims(25.0).2;
    g.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.15 + 0.1 * p[2].clamp(0.0, 6.0)), 0.2));
    yokai::merge(&mut f, &g, 0.1);
    figure(yokai::finish(cfg, &mut f, diam, 0.011)?, &[("head_top", head_top)])
}
