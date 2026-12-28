//! Awakened Shrub, Small, 25 mm base: a rose bush that has had enough of being pruned, climbing out of its burst garden urn with the
//! gardener's own shears in its fist.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, Pair, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arclen;
use crate::kits::human::Pchip;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai::{self, SKEW, axes, lay, on};
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const POT: V3 = v(1.2, 4.3, 0.0);
const CROWN: V3 = v(0.3, 0.5, 14.0);
const HAND_R: V3 = v(-7.2, -2.6, 13.6);
const HAND_L: V3 = v(5.7, -5.6, 9.2);
/// Centre line of the leaning trunk.
fn axis(z: f64) -> [f64; 2] {
    let t = (z - 4.5) / 8.0;
    [0.7 - 0.6 * t, 2.6 - 3.0 * t]
}

fn trunk(f: &mut Field, seed: u64) {
    let (n1, n2) = (Noise3::new(1.7, seed), Noise3::new(1.0, seed + 1));
    let rad = Arc::new(Pchip::new(vec![4.0, 5.2, 6.8, 9.2, 11.4, 13.5], vec![3.0, 2.5, 2.3, 2.85, 2.7, 1.9]));
    let girth = rad.clone();
    let fn_ = move |p: V3| {
        let z = p[2].clamp(4.0, 13.5);
        let [cx, cy] = axis(z);
        let (x, y) = (p[0] - cx, p[1] - cy);
        let a = y.atan2(x);
        let r = girth.at(z);
        let g = n1.at(v(p[0], p[1], p[2] * 0.45));
        let w = ((5.5 * a + 0.32 * p[2] + 1.3 * g).sin().powi(2) + 0.03).sqrt();
        // plates of bark
        let w = w - (if n2.at(p) > 0.05 { 0.55 * (-((2.1 * p[2] + 5.0 * a + 4.0 * g).sin() / 0.16).powi(2)).exp() } else { 0.0 });
        ((x * x + y * y).sqrt() - r - 0.5 * w.max(0.0).powf(0.7) + 0.28).max((4.0 - p[2]).max(p[2] - 13.5)) * 0.72
    };
    f.add(Func(fn_, v(-3.8, -5.0, 3.9), v(4.6, 6.4, 13.6)), 0.3);
    for [a0, da, z0, z1, q] in [
        [60.0, 70.0, 4.6, 12.6, 0.62],
        [128.0, -60.0, 4.6, 12.4, 0.55],
        [20.0, 95.0, 5.0, 11.0, 0.45],
        [170.0, 60.0, 4.8, 12.0, 0.5],
    ] {
        // stems grown into it
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 8) {
            let (z, a) = (z0 + (z1 - z0) * t, (a0 + da * t).to_radians());
            let [cx, cy] = axis(z);
            pp.push(v(cx, cy, z) + v(a.cos(), a.sin(), 0.0) * (rad.at(z) + 0.15));
        }
        f.add(limb(&pp, &[q * 1.2, q, q * 0.95, q * 0.9, q], 3), 0.12);
    }
    for [a, z] in [[85.0_f64, 9.6_f64], [15.0, 8.0]] {
        // pruned stubs
        let [cx, cy] = axis(z);
        let (o, u) = (v(cx, cy, z), v(a.to_radians().cos(), a.to_radians().sin(), 0.35));
        f.add(limb(&[o + u * 2.0, o + u * 3.7], &[0.85, 0.72], 2), 0.2);
        f.sub(Sphere(o + u * 4.75, 0.72), 0.05);
    }
}

/// Root or branch of n strands wound round each other along P.
fn root(f: &mut Field, pp: &[V3], r0: f64, r1: f64, n: usize, twist: f64, k: f64) {
    let s = arclen(pp);
    let ss = Cubic::new(&s.iter().map(|q| q / s[s.len() - 1]).collect::<Vec<_>>(), pp);
    let ts = linspace(0.0, 1.0, 14).collect::<Vec<_>>();
    let core = || ts.iter().copied().step_by(2).chain([1.0]);
    let rs = core().map(|t| (r0 + (r1 - r0) * t) * 0.9).collect::<Vec<_>>();
    f.add(limb(&core().map(|t| ss.at(t)).collect::<Vec<_>>(), &rs, 4), 0.25);
    for i in 0..n {
        let mut qq = Vec::new();
        for t in ts.iter().copied() {
            let (at, along) = (ss.at(t), ss.slope(t));
            let mm = axes(along, SKEW);
            let w = 2.0 * PI * i as f64 / n as f64 + twist * t;
            qq.push(at + (mm.0[0] * w.cos() + mm.0[1] * w.sin()) * (r0 + (r1 - r0) * t) * 0.62);
        }
        f.add(limb(&qq, &ts.iter().copied().map(|t| (r0 + (r1 - r0) * t) * 0.58).collect::<Vec<_>>(), 2), k);
    }
}

/// Rose thorn, hooked down.
fn spike(cfg: &Cfg, f: &mut Field, c: V3, d: V3, ll: f64, r: f64, k: f64) {
    let d = d.unit();
    let r1 = cfg.pick(0.25, 0.42);
    f.add(
        limb(&[c - d * 0.3, c + d * ll * 0.55, c + d * ll + v(0.0, 0.0, -0.22 * ll)], &[r.max(r1), (r * 0.65).max(r1), r1], 3),
        k,
    );
}

fn urn(cfg: &Cfg, f: &mut Field, seed: u64, rng: &mut Rng) {
    let (cx, cy) = (POT[0], POT[1]);
    let prof =
        Arc::new(Pchip::new(vec![-1.0, 0.55, 0.95, 1.5, 3.0, 4.4, 5.3, 9.0], vec![3.25, 3.25, 2.6, 2.95, 4.0, 4.3, 4.1, 4.1]));
    let wall = prof.clone();
    let body = move |p: V3| {
        let r = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
        let d = (r - wall.at(p[2])).max((-0.5 - p[2]).max(p[2] - 5.2)) * 0.8;
        let rim = ((r - 4.2).abs() - 0.75).max((p[2] - 5.6).abs() - 0.62);
        let d = d.min(rim + 0.0);
        let inner = (r - wall.at(p[2]).min(4.2) + cfg.pick(1.0, 1.7)).max(0.9 - p[2]);
        d.max(-inner * 0.8)
    };
    let n = Noise3::new(1.1, seed + 5);
    let breach = move |p: V3| {
        // jagged V in the front, down to a stub of wall
        let a = (p[0] - cx - 0.4).atan2(-(p[1] - cy));
        let zig = 0.1 * (modulo(p[2] * 1.25, 2.0) - 1.0).abs() + 0.03 * n.at(p);
        let half = 0.16 + 0.11 * p[2] + zig;
        ((a.abs() - half) * 3.6).max(1.1 - p[2]).max(p[1] - cy) * 0.7
    };
    let breach = Arc::new(breach);
    let gap = breach.clone();
    let gap = move |p: V3| gap(p);
    let urn = Func(move |p: V3| body(p).max(-breach(p)), POT + v(-5.1, -5.1, -0.5), POT + v(5.1, 5.1, 6.4));
    f.add(urn, 0.05);
    f.add(Ring(POT + v(0.0, 0.0, 6.15), UP, 4.45, 0.3), 0.08);
    f.sub(Func(gap, POT + v(-5.4, -5.4, 0.9), POT + v(5.4, 0.2, 7.0)), 0.05);
    let r = cfg.pick(0.27, 0.42);
    let m = 7;
    for i in 0..m {
        // swags hung from rosettes
        let [a0, a1] = [0.0, 1.0].map(|e| (-28.0 + 236.0 * (i as f64 + e) / m as f64).to_radians());
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 7) {
            let a = a0 + (a1 - a0) * t;
            let z = 4.3 - 1.35 * (PI * t).sin();
            let q = prof.at(z) + 0.06;
            pp.push(POT + v(q * a.cos(), q * a.sin(), z));
        }
        f.add(limb(&pp, &[r, r * 1.2, r * 1.5, r * 1.7, r * 1.5, r * 1.2, r], 3), 0.06);
        let c = POT + v(4.25 * a0.cos(), 4.25 * a0.sin(), 4.3);
        f.add(Sphere(c, cfg.pick(0.52, 0.62)), 0.05);
    }
    for w0 in [-30.0_f64, 212.0] {
        // cracks running back from the breach
        let (mut a, mut z, mut pp) = (w0.to_radians(), 5.8_f64, Vec::new());
        let s = if w0 < 0.0 { 1 } else { -1 };
        for _ in 0..6 {
            let q = prof.at(z.min(4.8)) + (if z > 5.0 { 0.9 } else { 0.06 });
            pp.push(POT + v(q * a.cos(), q * a.sin(), z));
            a += s as f64 * rng.uniform(0.02, 0.24);
            z -= rng.uniform(0.6, 1.0);
        }
        f.sub(limb(&pp, &[0.3, 0.26, 0.24, 0.22, 0.18, 0.1], 2), 0.04);
    }
    // soil inside and pouring from the breach
    let n2 = Noise3::new(0.9, seed + 6);
    let wall = prof.clone();
    let soil = move |p: V3| {
        let r = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
        let top = 5.3 - 0.05 * r * r - (-(p[1] - cy) - 2.0).clamp(0.0, 9.0) * 1.45;
        let fan = (p[0] - cx - 0.5).abs() - 1.7 - 0.42 * (-(p[1] - cy) - 2.2).clamp(0.0, 9.0);
        let side = (r - wall.at(p[2]) + 0.35).min(fan.max(p[1] - cy));
        (p[2] - top + 0.32 * n2.at(p)).max(side) * 0.55
    };
    f.add(Func(soil, v(cx - 6.0, cy - 7.5, -0.5), v(cx + 6.0, cy + 4.0, 6.2)), 0.12);
    for _ in 0..cfg.choose(26, 13) {
        // clods rolling out
        let (x, y) = (cx + 0.5 + rng.uniform(-3.0, 3.0), cy - rng.uniform(3.4, 8.0));
        let q = cfg.choose((0.28, 0.6), (0.45, 0.7));
        let q = rng.uniform(q.0, q.1);
        f.add(
            Ellipsoid(
                lay(f, x, y, 0.1, 5.0),
                v(q, q * 0.85, q * 0.8),
                rot(rng.uniform(0.0, 180.0), rng.uniform(0.0, 180.0), rng.uniform(0.0, 180.0)),
            ),
            0.08,
        );
    }
}

fn shards(cfg: &Cfg, f: &mut Field) {
    for [x, y, yaw, tilt, s] in [
        [-0.6, -5.4, 20.0, 26.0, 1.25],
        [1.9, -7.4, 100.0, -18.0, 1.05],
        [-1.4, -9.0, 60.0, 20.0, 0.85],
        [6.6, -5.6, -40.0, 24.0, 1.05],
    ] {
        let ll = Local { c: lay(f, x, y, 0.35, 9.0), r: rot(tilt, 8.0, yaw), s: s };
        let t = cfg.pick(0.42, 0.6) / s;
        let vv = [[-1.3, -0.7], [0.2, -1.2], [1.35, -0.2], [0.6, 1.0], [-0.9, 0.8]];
        let fn_ = move |p: V3| {
            let q = V3([0, 1, 2].map(|i| ll.r.0[i].dot(p - ll.c) / ll.s));
            let mut d = (q[2] + q[0].powi(2) * 0.13).abs() - t;
            for i in 0..5 {
                let next: [f64; 2] = vv[(i + 1) % 5];
                let e = [next[0] - vv[i][0], next[1] - vv[i][1]];
                let (nx, ny) = (e[1], -e[0]);
                let k = nx.hypot(ny);
                d = d.max(((q[0] - vv[i][0]) * nx + (q[1] - vv[i][1]) * ny) / k);
            }
            d * ll.s * 0.9
        };
        f.add(Func(fn_, ll.c - V3::splat(1.9 * s), ll.c + V3::splat(1.9 * s)), 0.06);
    }
}

/// Root toes that grip whatever is under them.
fn foot(cfg: &Cfg, f: &mut Field, c: V3, yaw: f64, s: f64, toes: usize) {
    for i in 0..toes {
        let a = (yaw + (i as f64 - (toes as f64 - 1.0) / 2.0) * 46.0).to_radians();
        let (u, vv) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0) * (if i % 2 == 1 { 0.3 } else { -0.3 }));
        let mut pp = vec![c + v(0.0, 0.0, 0.5), c + u * 0.9 * s + v(0.0, 0.0, 0.35)];
        for [t, w] in [[1.8, 1.0], [2.8, -0.4]] {
            let q = c + u * t * s + vv * w;
            pp.push(lay(f, q[0], q[1], 0.12, 2.0));
        }
        f.add(limb(&pp, &[0.72 * s, 0.6 * s, 0.46 * s, cfg.pick(0.3, 0.42)], 6), 0.12);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    // over the rim, onto the hat
    root(
        f,
        &[v(-0.6, 1.6, 6.4), v(-2.6, 0.2, 7.9), v(-4.3, -1.9, 7.3), v(-4.9, -3.2, 4.6), v(-4.4, -3.7, 1.7)],
        1.25,
        0.8,
        3,
        5.0,
        0.14,
    );
    f.add(Ellipsoid(v(-4.45, -2.6, 7.1), v(0.95, 1.0, 0.9), M3::ID), 0.3); // knee burl
    f.sub(Sphere(v(-4.9, -3.4, 7.5), 0.3), 0.15);
    foot(cfg, f, v(-4.4, -3.8, 1.05), -22.0, 1.0, 5);
    // through the breach
    root(
        f,
        &[v(1.6, 1.4, 5.6), v(2.6, -0.9, 5.0), v(3.4, -2.6, 3.6), v(3.4, -3.6, 1.6), v(3.4, -3.9, 0.6)],
        1.25,
        0.85,
        3,
        -5.0,
        0.14,
    );
    foot(cfg, f, v(3.4, -4.0, 0.5), 14.0, 1.0, 5);
    // roots still trailing over the rim
    for (a, ll, s) in [(35.0, 4.6, 1.0), (78.0, 3.0, -1.0), (118.0, 5.0, 1.0), (160.0, 3.6, -1.0), (8.0, 3.2, 1.0)] {
        let mut pp = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            let w = (a + s * 16.0 * t * t + 5.0 * (7.0 * t).sin()).to_radians();
            let z = 6.5 - ll * (t - 0.3).max(0.0) / 0.7;
            let q = 2.4 + 2.75 * (t / 0.35).min(1.0) - 0.75 * (t - 0.45).max(0.0) / 0.55;
            pp.push(POT + v(q * w.cos(), q * w.sin(), z - (if t == 0.0 { 0.4 } else { 0.0 })));
        }
        f.add(limb(&pp, &[0.62, 0.58, 0.55, 0.5, 0.42, cfg.pick(0.3, 0.42)], 5), 0.15);
    }
}

/// The point of the trunk's front at x and height z.
fn front(f: &Field, x: f64, z: f64, lift: f64) -> V3 {
    let [cx, cy] = axis(z);
    on(f, v(cx, cy, z), v(x * 0.36 - 0.03, -1.0, 0.0), lift, 5.0)
}

fn face(cfg: &Cfg, f: &mut Field) {
    // smooth the ridges under the face a little
    for (x, z, r) in [(0.0, 9.6, 1.9), (0.0, 8.2, 1.5)] {
        f.add(Ellipsoid(front(f, x, z, -1.0), v(r, 1.05, r * 0.8), M3::ID), 0.5);
    }
    let mut pp = Pair([V3::default(); 2]);
    for s in [-1.0, 1.0] {
        pp[s] = front(f, s * 1.12, 10.0, 0.0);
    }
    let chin = [[-1.75, 8.55], [-1.1, 7.75], [-0.45, 8.1], [0.2, 7.55], [0.85, 8.05], [1.6, 8.65]]
        .into_iter()
        .map(|[x, z]| front(f, x, z, 0.0))
        .collect::<Vec<_>>();
    let lip = chin.iter().copied().map(|p| p + v(0.0, 0.0, 0.62)).collect::<Vec<_>>();
    let nose = front(f, 0.05, 9.2, 0.0);
    for s in [-1.0, 1.0] {
        // knothole rims, brow
        let d = v(s * 0.3, -1.0, -0.05).unit();
        f.add(Ring(pp[s] - d * 0.05, d.unit(), cfg.pick(0.74, 0.8), 0.3), 0.12);
        f.sub(Ellipsoid(pp[s] + d * 0.1, cfg.choose(v(0.62, 0.85, 0.58), v(0.66, 0.9, 0.62)), M3::ID), 0.08);
        f.add(Sphere(pp[s] - d * 0.35 + v(-s * 0.08, 0.0, -0.08), cfg.pick(0.29, 0.31)), 0.04); // ember of an eye
        let b = vec![
            front(f, s * 0.22, 10.25, 0.25),
            front(f, s * 1.0, 10.85, 0.42),
            front(f, s * 1.9, 11.4, 0.3),
            front(f, s * 2.5, 11.55, 0.5),
        ];
        f.add(limb(&b, &[0.42, 0.55, 0.48, cfg.pick(0.3, 0.42)], 6), 0.14);
        // cheek
        f.add(
            limb(
                &[front(f, s * 1.6, 9.2, 0.0), front(f, s * 2.0, 8.7, 0.05), front(f, s * 2.05, 8.0, 0.0)],
                &[cfg.pick(0.3, 0.45), cfg.pick(0.42, 0.55), cfg.pick(0.3, 0.45)],
                4,
            ),
            cfg.pick(0.15, 0.3),
        );
    }
    // broken-off twig
    f.add(
        limb(&[nose - v(0.0, -0.4, -0.3), nose + v(0.1, -0.7, -0.1), nose + v(0.18, -1.35, -0.25)], &[0.52, 0.46, 0.4], 4),
        0.15,
    );
    f.sub(Sphere(nose + v(0.2, -1.85, -0.25), 0.3), 0.05);
    let mid = chin.iter().copied().zip(lip.iter().copied()).map(|(a, b)| (a + b) / 2.0 + v(0.0, -0.15, 0.0)).collect::<Vec<_>>();
    f.add(
        limb(
            &mid.iter().copied().map(|p| p + v(0.0, 0.15, cfg.pick(0.62, 0.9))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.32, 0.5); 6],
            3,
        ),
        0.15,
    );
    f.add(
        limb(
            &mid.iter().copied().map(|p| p + v(0.0, 0.1, -cfg.pick(0.68, 0.98))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.34, 0.5); 6],
            3,
        ),
        0.15,
    );
    f.sub(
        limb(&mid, &[0.25, 0.48, 0.57, 0.59, 0.48, 0.23].into_iter().map(|q| q * cfg.pick(1.0, 1.15)).collect::<Vec<_>>(), 3),
        cfg.pick(0.06, 0.25),
    );
    for (i, x) in cfg.choose(&[0.7, 1.6, 2.5, 3.4, 4.3][..], &[1.5, 3.4]).iter().copied().enumerate() {
        // splinter teeth, up and down in turn
        let j = (x as usize).min(4);
        let p = mid[j] + (mid[j + 1] - mid[j]) * (x - j as f64) + v(0.0, 0.12, 0.0);
        let s = if i % 2 == 1 { 1 } else { -1 };
        f.add(
            Cone(
                p + v(0.0, 0.1, s as f64 * 0.6),
                p + v(0.0, -0.1, -(s as f64) * 0.12),
                cfg.pick(0.32, 0.42),
                cfg.pick(0.2, 0.32),
            ),
            0.03,
        );
    }
}

/// Open hedge shears: c the grip, d the way the blades point, side across them.
fn shears(cfg: &Cfg, f: &mut Field, c: V3, d: V3, side: V3) {
    let d = d.unit();
    let s = (side - d * side.dot(d)).unit();
    let n = s.cross(d);
    let piv = c + d * 2.9;
    let t = cfg.pick(0.62, 1.1);
    for q in [-1.0, 1.0] {
        let o = n * q * cfg.pick(0.16, 0.2);
        let tip = piv + d * 5.6 + s * q * 1.75;
        f.add(FlatCone::new(piv - d * 0.4 - s * q * 0.15 + o, tip + o, 1.0, cfg.pick(0.3, 0.42), t, s).rounded(0.12), 0.04);
        f.add(
            limb(
                &[piv - s * q * 0.1 + o, c + d * 1.2 - s * q * 0.62, c - d * 0.4 - s * q * 0.62],
                &vec![cfg.pick(0.4, 0.55); 3],
                4,
            ),
            0.08,
        );
        f.add(
            limb(&[c + d * 0.7 - s * q * 0.62, c - d * 1.0 - s * q * 0.66, c - d * 2.0 - s * q * 0.72], &[0.52, 0.62, 0.58], 4),
            0.05,
        );
    }
    f.add(Ellipsoid(piv, v(0.62, 0.62, 0.62), M3::ID), 0.05);
    let mm = M3([s, n, d]);
    for (i, z) in [-0.75, 0.0, 0.75].into_iter().enumerate() {
        // twigs wound round both handles
        let pp = linspace(0.3 * i as f64, 0.3 * i as f64 + 5.6, 12)
            .map(|w| c + mm * v(1.45 * w.cos(), 0.86 * w.sin(), z + 0.12 * w - 0.35))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &[vec![0.46; 9], vec![0.42, 0.38, cfg.pick(0.28, 0.4)]].concat(), 3), 0.08);
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let (d, side) = (v(-0.22, -0.18, 1.0), v(1.0, -0.35, 0.0));
    root(
        f,
        &[v(-1.4, 0.0, 10.9), v(-3.8, -0.4, 10.6), v(-6.4, -0.9, 10.9), v(-7.4, -1.4, 12.2), HAND_R + v(0.2, 0.7, -0.2)],
        1.0,
        0.72,
        3,
        5.0,
        0.14,
    );
    shears(cfg, f, HAND_R, d, side);
    root(f, &[v(1.6, -0.4, 10.6), v(3.9, -1.2, 10.2), v(5.7, -2.4, 9.4), v(6.0, -4.2, 9.1), HAND_L], 1.0, 0.75, 3, -5.0, 0.14);
    f.add(Ellipsoid(HAND_L, v(1.0, 0.95, 0.75), M3::ID), 0.25);
    for (a, ll, z) in [(-52.0, 2.6, 0.15), (-18.0, 3.4, 0.45), (14.0, 3.5, 0.45), (46.0, 2.9, 0.1)] {
        // long thorn claws
        let u = rot(0.0, 0.0, a - 6.0) * v(0.0, -1.0, 0.0);
        let pp = vec![
            HAND_L + u * 0.3,
            HAND_L + u * ll * 0.42 + v(0.0, 0.0, z),
            HAND_L + u * ll * 0.8 + v(0.0, 0.0, z - 0.7),
            HAND_L + u * ll * 0.95 + v(0.0, 0.0, z - 2.0),
        ];
        f.add(limb(&pp, &[0.55, 0.52, 0.42, cfg.pick(0.27, 0.42)], 6), 0.1);
        f.add(Sphere(pp[1], 0.6), 0.1);
    }
    let pp = vec![HAND_L + v(-0.6, 0.2, 0.0), HAND_L + v(-1.7, -0.6, -0.5), HAND_L + v(-1.8, -1.5, -1.5)];
    f.add(limb(&pp, &[0.5, 0.46, cfg.pick(0.27, 0.42)], 5), 0.1);
    for [c, u] in [
        [v(-5.0, -0.7, 10.7), v(0.0, -0.3, -1.0)],
        [v(-3.6, -0.5, 10.6), v(0.0, -1.0, 0.2)],
        [v(-7.2, -1.2, 11.8), v(-1.0, 0.2, 0.0)],
        [v(-6.0, -0.8, 10.8), v(0.0, 0.8, 0.7)],
        [v(4.6, -1.7, 9.9), v(0.7, 0.6, 0.5)],
        [v(5.9, -3.2, 9.2), v(1.0, 0.2, 0.2)],
        [v(3.6, -1.1, 10.2), v(0.2, -0.8, -0.7)],
        [v(5.95, -4.0, 9.1), v(-0.8, 0.0, 0.7)],
    ] {
        spike(cfg, f, on(f, c, u, 0.0, 2.0), u, 0.95, 0.42, 0.12);
    }
}

/// Pointed leaf from its stalk at c: a fold along the midrib, side veins, the tip curling down. t: half thickness; under: depth below the fold
/// where the leaf is backed by the bush.
fn leaf(cfg: &Cfg, c: V3, along: V3, nrm: V3, ll: f64, ww: f64, t: f64, droop: f64, under: Option<f64>) -> impl Prim + 'static {
    let cfg = *cfg;
    let under = under.unwrap_or(t);
    let y = along.unit();
    let z = (nrm - y * nrm.dot(y)).unit();
    let x = y.cross(z);
    let (uu, vv) = ([0.0, 0.12, 0.3, 0.45, 0.65, 0.85, 1.0], [0.25, 0.68, 0.97, 1.0, 0.8, 0.5, cfg.pick(0.22, 0.4)]);
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, b, e] = [x, y, z].map(|vvv| vvv[0] * q[0] + vvv[1] * q[1] + vvv[2] * q[2]);
        let u = (b / ll).clamp(0.0, 1.0);
        let w = ww * interp(u, &uu, &vv);
        let ab = a.abs();
        let mut mid = 0.3 * ab - droop * ll * u * u;
        if !cfg.fdm {
            mid = mid + 0.045 * ((b - 0.9 * ab) * 2.0 * PI / (0.24 * ll)).cos() * ((w - ab) / 0.25).clamp(0.0, 1.0);
        }
        let top = mid - cfg.pick(0.15, 0.2) * (-(ab / 0.13).powi(2)).exp();
        smax((ab - w).max((-b).max(b - ll)) * 0.8, (e - top - t).max(mid - under - e) * 0.85, cfg.pick(0.2, 0.35))
    };
    let m = c + y * ll * 0.5;
    let r = 0.5 * ll + ww * 0.6 + 0.4 + under - t;
    Func(fn_, m - V3::splat(r), m + V3::splat(r))
}

fn grad(f: &mut Field, p: V3, e: f64) -> V3 {
    let pp = (0..3).flat_map(|i| [-1.0, 1.0].into_iter().map(move |s| p + M3::ID.0[i] * (s * e))).collect::<Vec<_>>();
    let vv = pp.into_iter().map(|p| f.sample(p)).collect::<Vec<_>>();
    v(vv[1] - vv[0], vv[3] - vv[2], vv[5] - vv[4]).unit()
}

/// Open rose: a bud wrapped in rings of petals.
fn rose(cfg: &Cfg, f: &mut Field, p: V3, n: V3, r: f64) {
    let mm = axes(n, SKEW);
    f.add(Ellipsoid(p, v(r * 0.95, r * 0.95, r * 0.6), mm), 0.08);
    let t = cfg.pick(0.33, 0.44);
    let rings = if !cfg.fdm { &[(5, 0.86, 0.1, 0.62), (4, 0.5, 0.42, 0.44)][..] } else { &[(5, 0.84, 0.12, 0.62)] };
    for &(m, q, h, w) in rings {
        for i in 0..m {
            let a = 2.0 * PI * i as f64 / m as f64 + 9.0 * q;
            let (u, vv) = (mm.0[0] * a.cos() + mm.0[1] * a.sin(), -mm.0[0] * a.sin() + mm.0[1] * a.cos());
            let tl = (mm.0[2] + u * (if q > 0.7 { 0.85 } else { 0.3 })).unit();
            let rr = M3([vv.cross(tl), vv, tl]);
            f.add(Ellipsoid(p + u * r * q + mm.0[2] * r * h, v(t, r * w, r * 0.62), rr), 0.03);
        }
    }
    f.add(Sphere(p + mm.0[2] * r * 0.55, r * 0.36), 0.05);
}

fn foliage(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let clumps = vec![
        [v(0.0, 0.4, 0.2), v(3.7, 3.5, 2.7)],
        [v(-2.9, -0.2, 0.2), v(2.2, 2.2, 1.9)],
        [v(3.0, 0.0, 0.0), v(2.2, 2.3, 1.9)],
        [v(-1.5, -1.5, 1.4), v(2.1, 1.8, 1.7)],
        [v(1.7, -1.6, 1.2), v(2.0, 1.8, 1.7)],
        [v(-1.9, 2.7, 0.9), v(2.4, 2.4, 2.1)],
        [v(2.2, 2.9, 0.3), v(2.4, 2.4, 2.1)],
        [v(0.2, 1.4, 2.6), v(2.4, 2.4, 1.7)],
        [v(0.1, 4.2, -1.0), v(2.2, 2.0, 2.0)],
        [v(-3.3, 2.4, -1.2), v(1.7, 1.8, 1.6)],
        [v(3.8, 2.0, -1.4), v(1.6, 1.8, 1.5)],
    ];
    f.apply_ops(&clumps.iter().copied().map(|[c, e]| add(Ellipsoid(CROWN + c, e, M3::ID), 0.35)).collect::<Vec<_>>());
    // single leaves, laid from the lowest upward and swept back
    let mut pts = Vec::new();
    let n = cfg.choose(3000, 1500);
    let gap = cfg.pick(1.12, 1.55);
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.39996 + rng.uniform(-0.1, 0.1);
        let q = (1.0 - z * z).sqrt();
        let d = v(q * a.cos(), q * a.sin(), z);
        if z < -0.62 || (d[1] < -0.35 && z < -0.12) {
            continue;
        }
        let Some(p) = f.surface_point(CROWN, d, 8.5) else { continue };
        if p[2] < 10.4 || (p - CROWN).len() > 7.0 || p[0] < -5.6 {
            continue;
        }
        pts.push(p);
    }
    let order = rng.permutation(pts.len());
    let mut keep: Vec<V3> = Vec::new();
    for p in order.into_iter().map(|i| pts[i]) {
        if keep.iter().all(|&q| (p - q).len() > gap) {
            keep.push(p);
        }
    }
    keep.sort_by(|p, q| (p[2] - 0.35 * p[1]).total_cmp(&(q[2] - 0.35 * q[1])));
    let mut leaves = Vec::new();
    for p in keep.iter().copied() {
        let g = grad(f, p, 0.5);
        let mut flow =
            v(p[0] - CROWN[0], (p[1] - CROWN[1]) * 0.9 + 1.2, 0.0) * 0.35 + v(0.0, 0.3, -0.75) + rng.normal3(0.0, 1.0) * 0.32;
        if p[1] < CROWN[1] - 1.5 && p[2] < 14.2 {
            // fringe over the brow parts to the sides
            flow = v((p[0] - 0.2).signum() * 0.9, -0.5, -0.35);
        }
        let y = (flow - g * flow.dot(g)).unit() + g * (rng.uniform(0.08, 0.36) - cfg.pick(0.0, 0.1));
        let ll = rng.uniform(2.0, 2.7) * cfg.pick(1.0, 1.2);
        leaves.push(leaf(
            cfg,
            p - g * cfg.pick(0.2, 0.05) - y.unit() * 0.5,
            y,
            g,
            ll,
            ll * cfg.pick(0.33, 0.36),
            cfg.pick(0.32, 0.42),
            0.25,
            Some(cfg.pick(0.75, 1.3)),
        ));
    }
    for q in leaves {
        f.add(q, cfg.pick(0.04, 0.1));
    }
    // canes springing out of the crown, with thorns and leaves of their own
    for pp in [
        vec![v(1.0, 2.6, 15.6), v(1.8, 4.6, 18.0), v(3.0, 6.2, 18.8), v(4.2, 7.4, 18.0)],
        vec![v(-1.4, 2.6, 15.6), v(-2.4, 3.8, 18.2), v(-4.0, 4.6, 19.4), v(-5.4, 5.2, 18.9)],
        vec![v(3.0, 1.4, 14.0), v(5.6, 2.2, 15.4), v(7.2, 2.6, 15.2), v(8.2, 2.6, 13.9)],
    ] {
        let pp = pp;
        let r = cfg.pick(0.48, 0.6);
        f.add(limb(&pp, &[0.65, r, r, cfg.pick(0.4, 0.55)], 8), 0.12);
        let t = (pp[3] - pp[2]).unit();
        let up = t.cross(UP).cross(t).unit();
        let up = (up + t.cross(up) * 0.35 - v(0.0, 0.55, 0.0)).unit();
        let up = (up - t * up.dot(t)).unit();
        let side = t.cross(up);
        let t0 = cfg.pick(0.42, 0.6);
        f.add(leaf(cfg, pp[3] - t * 0.5, t + v(0.0, 0.0, -0.15), up, 2.3, 0.85, t0, 0.15, None), 0.12);
        for s in [-1.0, 1.0] {
            f.add(leaf(cfg, pp[2] + t * 0.15, side * s + t * 0.6, up, 2.0, 0.78, t0, 0.2, None), 0.12);
        }
        for (i, u) in [(1, -up), (1, side), (2, -up)] {
            spike(cfg, f, pp[i] * 0.75 + pp[i + 1] * 0.25 + u.unit() * 0.3, u, 0.85, 0.36, 0.12);
        }
    }
    // roses
    for (d, r) in [
        (v(-0.62, -0.75, 0.42), 1.3),
        (v(0.75, -0.6, 0.55), 1.2),
        (v(0.1, -0.35, 1.0), 1.15),
        (v(-0.95, 0.5, 0.25), 1.2),
        (v(0.35, 0.95, 0.35), 1.35),
        (v(-0.35, 0.8, 0.8), 1.15),
        (v(1.0, 0.35, 0.05), 1.05),
    ] {
        if let Some(p) = f.surface_point(CROWN, d.unit(), 8.0) {
            rose(cfg, f, p + d.unit() * 0.1, d.unit(), r);
        }
    }
}

/// The gardener's straw hat, trodden flat on one side.
fn hat(cfg: &Cfg, f: &mut Field) {
    let c = v(-5.4, -6.2, 0.25);
    let rr = rot(4.0, -5.0, 0.0);
    let ll = Local { c: c, r: rr, s: 1.0 };
    let fn_ = move |p: V3| {
        let [x, y, z] = [0, 1, 2].map(|i| rr.0[i].dot(p - c));
        let (r, a) = (x.hypot(y), y.atan2(x));
        let weave = (r * (2.0 * PI) / cfg.pick(0.62, 0.9)).cos() * cfg.pick(0.09, 0.07)
            + if r > 1.2 { cfg.pick(0.05, 0.0) * (26.0 * a).cos() } else { 0.0 };
        let rim = 3.1 + 0.18 * (3.0 * a + 1.0).sin() + 0.12 * (8.0 * a).sin();
        let h = 0.32 + ((r - 1.9) / 1.5).clamp(0.0, 1.0) * (0.3 * (2.0 * a + 0.6).sin());
        let brim = (r - rim).max((z - h * 0.5).abs() - h * 0.5 - 0.3);
        let dome = smax(
            ((x / 1.75).powi(2) + (y / 1.75).powi(2) + (z / 2.5).powi(2)).sqrt() * 1.75 - 1.75,
            1.3 - ((x - 0.3).powi(2) + (y / 1.4).powi(2) + (z - 3.0).powi(2)).sqrt(),
            0.3,
        );
        (brim.min(dome) - weave) * 0.75
    };
    f.add(Func(fn_, c - v(4.0, 4.0, 1.2), c + v(4.0, 4.0, 3.2)), 0.08);
    f.add(Ring(ll.p(0.0, 0.0, 0.8), rr.0[2].unit(), 1.7, cfg.pick(0.32, 0.45)), 0.05); // ribbon
}

fn trowel(cfg: &Cfg, f: &mut Field) {
    let c = lay(f, 5.0, -8.2, 0.4, 9.0);
    let d = v(1.0, 0.42, 0.02).unit();
    f.add(FlatCone::new(c - d * 0.2, c - d * 2.6, 0.95, 0.35, cfg.pick(0.65, 1.0), d.cross(UP)).rounded(0.15), 0.05);
    f.add(
        limb(
            &[c - d * 0.4 + v(0.0, 0.0, 0.2), c + d * 0.5 + v(0.0, 0.0, 0.45), c + d * 1.2 + v(0.0, 0.0, 0.25)],
            &[0.4, 0.4, 0.42],
            4,
        ),
        0.08,
    );
    f.add(
        limb(
            &[c + d * 1.1 + v(0.0, 0.0, 0.25), c + d * 2.0 + v(0.0, 0.0, 0.22), c + d * 2.9 + v(0.0, 0.0, 0.15)],
            &[0.5, 0.62, 0.55],
            4,
        ),
        0.05,
    );
}

/// A small pot whose sprout has woken up too.
fn seedling(cfg: &Cfg, f: &mut Field) {
    let c = v(8.3, -1.6, 0.0);
    f.add(Cone(c + v(0.0, 0.0, 0.4), c + v(0.0, 0.0, 1.5), 1.0, 1.3), 0.05);
    f.add(Ring(c + v(0.0, 0.0, 1.95), UP, 1.2, 0.36), 0.05);
    f.add(limb(&[c + v(0.0, 0.0, 1.6), c + v(0.0, -0.1, 2.8), c + v(0.0, -0.2, 3.7)], &[0.7, 0.6, 0.85], 5), 0.12);
    let h = c + v(0.0, -0.2, 3.8);
    f.add(Sphere(h, 0.95), 0.1);
    for s in [-1.0, 1.0] {
        f.sub(Sphere(h + v(s * 0.38, -0.88, 0.12), cfg.pick(0.24, 0.3)), 0.04);
        f.add(
            leaf(
                cfg,
                h + v(s * 0.1, 0.1, 0.6),
                v(s * 0.8, 0.2, 0.75),
                v(-s * 0.7, -0.1, 0.7),
                2.1,
                0.85,
                cfg.pick(0.42, 0.6),
                0.2,
                None,
            ),
            0.15,
        );
    }
    f.sub(Ellipsoid(h + v(0.0, -0.95, -0.38), v(0.24, 0.25, 0.16), M3::ID), 0.04);
}

fn snail(cfg: &Cfg, f: &mut Field) {
    let a = 172.0_f64.to_radians();
    let (t, o) = (v(-a.sin(), a.cos(), 0.0) * -1.0, v(a.cos(), a.sin(), 0.0));
    let c = POT + o * 4.3 + v(0.0, 0.0, 6.4);
    f.add(
        limb(&[c - t * 1.3, c, c + t * 1.1 + v(0.0, 0.0, 0.15), c + t * 1.6 + v(0.0, 0.0, 0.7)], &[0.3, 0.45, 0.42, 0.42], 5),
        0.1,
    );
    let s = c - t * 0.1 + v(0.0, 0.0, 1.15);
    f.add(Ellipsoid(s, v(0.72, 1.15, 1.15), M3([o, t, UP])), 0.05);
    f.sub(
        limb(
            &[1.0]
                .into_iter()
                .flat_map(|q| {
                    linspace(0.0, 9.0, 16)
                        .zip(linspace(0.85, 0.1, 16))
                        .map(move |(w, r)| s + o * q * 0.68 + t * r * w.cos() + v(0.0, 0.0, r * w.sin()))
                })
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.2, 0.26); 16],
            2,
        ),
        0.04,
    );
    for q in [-1.0, 1.0] {
        f.add(
            limb(
                &[c + t * 1.6 + v(0.0, 0.0, 0.8), c + t * 1.95 + o * q * 0.3 + v(0.0, 0.0, 1.45)],
                &vec![cfg.pick(0.3, 0.42); 2],
                2,
            ),
            0.06,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1811;
    let diam = 25.0;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 23.5, 0.083);
    f.add(yokai::ground(base_dims(diam).0, Style::Earth, seed, 0.0, 1.0), 0.0);
    urn(cfg, &mut f, seed, &mut rng);
    hat(cfg, &mut f);
    shards(cfg, &mut f);
    trunk(&mut f, seed);
    legs(cfg, &mut f);
    arms(cfg, &mut f);
    face(cfg, &mut f);
    foliage(cfg, &mut f, &mut rng);
    trowel(cfg, &mut f);
    seedling(cfg, &mut f);
    snail(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.055, 0.1)); // a little thicker all over: leaf edges, petals, thorns
    let p = f.surface_point(CROWN, UP, 6.0).ok_or("no skin where p belongs")?;
    let head_top = p[2];
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.007))?, &[("head_top", head_top)])
}
