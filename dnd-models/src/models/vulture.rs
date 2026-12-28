//! Vulture (#1090), Medium, 25 mm base: a big carrion bird on a rock, wings half open, robbing a dead adventurer.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::loft::{self, cord, facing, lock, Loft};
use crate::kits::props::{cyl, ring};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const SEED: u64 = 1090;
/// Height of the boulder.
const TOP: f64 = 4.6;

/// Flat vane from p0 to p1, half width w across `side`, half thickness th, bowed by `bow`; its end narrows to the part
/// `tip` of the width.
fn feather(p0: V3, p1: V3, w: f64, side: V3, th: f64, bow: V3, tip: f64) -> Loft {
    let row = |t: f64| {
        let taper = if t < 0.75 { 1.0 } else { 1.0 - (1.0 - tip) * ((t - 0.75) / 0.25).powi(2) };
        let q = (w * (0.6 + 0.4 * (t / 0.3).min(1.0)) * taper).max(th);
        (p0 + (p1 - p0) * t + bow * (4.0 * t * (1.0 - t)), th * (1.0 - 0.15 * t), q, q)
    };
    Loft::new(&linspace(0.0, 1.0, 7).map(row).collect::<Vec<_>>(), side, 10).blade(0.0)
}

/// Half-open wing on side x: flight feathers, arm and three rows of coverts on both faces.
fn wing(cfg: &Cfg, f: &mut Field, x: f64, rng: &mut Rng) {
    let [s, e, w, t] =
        [v(2.0, 0.6, 14.6), v(5.0, 3.6, 17.4), v(8.6, 1.6, 19.6), v(10.3, 2.2, 17.2)].map(|q| v(x * q[0], q[1], q[2]));
    let th = cfg.pick(0.4, 0.55);
    // to the rear
    let out = |d: V3| {
        let n = d.cross((t - s).unit()).unit();
        n * if n[1] > 0.0 { 1.0 } else { -1.0 }
    };
    // secondaries from the forearm, tertials from the upper arm, primaries fanned from the hand
    for i in 0..9 {
        let (u, odd) = (i as f64 / 8.0, (i % 2) as f64);
        let root = e + (w - e) * u;
        let d = v(x * (0.02 + 0.06 * u), 0.24 - 0.05 * u, -1.0).unit();
        let o = v(0.0, 0.3 * odd, 0.0);
        let end = root + d * (7.6 + 1.6 * u + 0.5 * odd) + o;
        f.add(feather(root + d * 0.2 + o, end, 0.66, v(1.0, 0.2 * x, 0.0), th, out(d) * 0.35, 0.55), 0.03);
        let shaft = (root + d * 2.5 + o + v(0.0, 0.62, 0.0), end * 0.85 + root * 0.15 + v(0.0, 0.3, 0.0));
        f.add(Cone(shaft.0, shaft.1, 0.24, 0.2), 0.08);
    }
    for i in 0..4 {
        let u = i as f64 / 4.0;
        let root = s + (e - s) * (0.35 + 0.65 * u);
        let d = v(x * 0.05, 0.4 - 0.1 * u, -1.0).unit();
        f.add(feather(root, root + d * (5.6 + 1.7 * u), 0.85, v(1.0, 0.4 * x, 0.0), th, out(d) * 0.3, 0.55), 0.08);
    }
    for i in 0..7 {
        let (u, odd) = (i as f64 / 6.0, (i % 2) as f64);
        let root = w + (t - w) * u;
        let d = v(x * (0.05 + 0.02 * u), 0.5 - 0.95 * u, -1.0).unit();
        let mut end = root + d * (10.6 + 1.6 * (PI * (0.35 + 0.5 * u).min(1.0)).sin() - 3.2 * u * u);
        let q = end[0].hypot(end[1]);
        if q > 11.6 {
            end = v(end[0] * 11.6 / q, end[1] * 11.6 / q, end[2]);
        }
        let (a, b) = (root + v(x * 0.2 * odd, 0.0, 0.0), end - v(x * 0.25 * odd, 0.0, 0.0));
        f.add(feather(a, b, 0.72, v(0.25 * x, 1.0, 0.0), th * 1.05, v(x * 0.25, 0.0, 0.0), 0.4), 0.03);
    }
    let arm = [s, (s + e) * 0.5 + UP * 0.3, e, (e + w) * 0.5 + UP * 0.25, w, t];
    f.add(cord(&arm, &[1.5, 1.35, 1.15, 1.05, 0.95, 0.6]), 0.35);
    let path = [s, e, w, t];
    for (row, (off, l, wide, lift)) in
        [(1.0, 3.6, 0.85, 0.75), (0.35, 2.5, 0.75, 1.0), (-0.25, 1.7, 0.62, 1.15)].into_iter().enumerate()
    {
        for side in [1.0, -1.0] {
            for (j, n) in [5, 6, 4].into_iter().enumerate() {
                for i in 0..n {
                    let u = (i as f64 + 0.5 * (row % 2) as f64) / n as f64;
                    let p = path[j].lerp(path[j + 1], u);
                    let d = v(x * 0.08, 0.12 * side, -1.0).unit();
                    let nr = v(0.05 * x, side, 0.0);
                    let up = lift * if j < 2 { 0.62 } else { 0.42 } * if side > 0.0 { 1.45 } else { 1.0 };
                    let len = l * rng.uniform(0.9, 1.1);
                    let (from, bend) = (p + nr * up - UP * off, d - nr * 0.1);
                    f.add(lock(cfg, from, d + nr * 0.12, len, wide, v(1.0, 0.0, 0.0), bend, 0.36, 0.02), 0.12);
                }
            }
        }
    }
}

/// Trunk, tail and body feathers.
fn body(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let trunk = [
        (v(0.0, 7.0, 7.8), 1.0, 0.7, 0.7),
        (v(0.0, 5.0, 9.6), 2.1, 1.7, 1.7),
        (v(0.0, 2.6, 11.8), 2.9, 2.6, 2.6),
        (v(0.0, 0.4, 13.4), 2.9, 2.6, 2.7),
        (v(0.0, -1.6, 14.2), 2.0, 1.9, 2.0),
    ];
    f.add(Loft::new(&trunk, v(0.0, 0.6, 0.8), 22), 0.2);
    for i in 0..7 {
        let a = (i as f64 - 3.0) / 3.0;
        let (p, e) = (v(0.7 * a, 5.6, 8.9), v(3.0 * a, 9.2 - 0.6 * a * a, 3.4 + 0.5 * a * a));
        f.add(feather(p, e, 0.72, v(1.0, 0.0, 0.0), cfg.pick(0.4, 0.55), v(0.0, 0.3, 0.09), 0.55), 0.06);
    }
    // in rows, tail to breast
    let (c0, c1) = (v(0.0, 5.6, 9.2), v(0.0, -1.4, 14.0));
    let ax = (c1 - c0).unit();
    let b = basis(ax, v(0.0, 0.6, 0.8));
    for r in 0..9 {
        let o = c0.lerp(c1, 0.05 + 0.95 * r as f64 / 8.0);
        for j in 0..13 {
            let a = TAU * (j as f64 + 0.5 * (r % 2) as f64) / 13.0;
            let d = b * v(a.sin(), a.cos(), 0.0);
            let Some(p) = f.surface_point(o, d, 3.6) else { continue };
            let len = rng.uniform(1.7, 2.1);
            f.add(lock(cfg, p - d * 0.22, d * 0.3 - ax, len, 0.68, ax.cross(d), -ax - UP * 0.25, 0.34, 0.03), 0.1);
        }
    }
}

/// Feathered thighs, ringed shanks, toes and talons on the boulder.
fn legs(cfg: &Cfg, f: &mut Field) {
    for x in [-1.0, 1.0] {
        let (h, k, a) = (v(x * 1.5, 1.4, 11.2), v(x * 2.1, -0.3, 8.4), v(x * 2.2, 0.0, TOP + 0.9));
        f.add(Cone(h, k, 1.9, 1.05), 0.5);
        f.add(Cone(k, a, 0.8, 0.62), 0.2);
        for j in 0..3 {
            let l = Local { c: a.lerp(k, 0.12 + 0.2 * j as f64), r: facing(k - a), s: 1.0 };
            f.sub(ring(&l, 0.0, 0.82, cfg.pick(0.12, 0.1), 0.0, 0.0, 1.0), 0.08);
        }
        for r in 0..3 {
            for i in 0..8 {
                let q = TAU * (i as f64 + 0.5 * (r % 2) as f64) / 8.0;
                let d = v(q.cos(), q.sin(), 0.0);
                let p = h.lerp(k, 0.25 + 0.3 * r as f64) + d * (1.45 - 0.22 * r as f64);
                let bend = v(0.0, -0.1, -1.0) - d * 0.15;
                f.add(lock(cfg, p, d * 0.25 + (k - h) * 0.4, 2.0, 0.6, v(-d[1], d[0], 0.0), bend, 0.34, 0.04), 0.12);
            }
        }
        for (ang, l) in [(-28.0, 2.5), (0.0, 2.9), (28.0, 2.5), (180.0, 1.8)] {
            let q = f64::to_radians(ang + 8.0 * x);
            let d = v(q.sin(), -q.cos(), 0.0);
            let e = a + d * l;
            // on the boulder's domed top
            let b = v(e[0], e[1], TOP - 0.035 * (e[0].hypot(e[1] - 1.0) - 2.0).max(0.0).powi(2) + 0.5);
            let m = a + d * l * 0.5;
            f.add(cord(&[a, v(m[0], m[1], (a[2] + b[2]) / 2.0 + 0.25), b], &[0.62, 0.52, 0.48]), 0.12);
            f.add(cord(&[b, b + d * 0.6 + UP * 0.08, b + d * 1.05 - UP * 0.55], &[0.42, 0.36, cfg.pick(0.24, 0.42)]), 0.05);
        }
    }
}

/// Bare bent neck out of its ruff, and the hook-billed head, whose frame it returns (-y runs along the bill).
fn neck_head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) -> Local {
    let neck = [v(0.0, -0.8, 14.4), v(0.0, -2.4, 16.6), v(-0.2, -4.2, 17.9), v(-0.6, -6.0, 17.6), v(-1.0, -7.2, 16.3)];
    f.add(cord(&neck, &[1.7, 1.25, 1.1, 1.05, 1.1]), 0.4);
    // skin folds
    for i in 0..6 {
        let j = (0.36 + 0.09 * i as f64) * 4.0;
        let a = j as usize;
        let (p, d) = (neck[a].lerp(neck[a + 1], j.fract()), (neck[a + 1] - neck[a]).unit());
        let tilt = V3(std::array::from_fn(|_| rng.uniform(-0.2, 0.2)));
        let l = Local { c: p + UP * 0.08, r: facing(d + tilt), s: 1.0 };
        f.add(ring(&l, 0.0, 0.98, cfg.pick(0.3, 0.26), 0.0, 0.0, 1.0), 0.16);
    }
    // ruff
    let ax = v(0.0, -1.6, 2.2).unit();
    let b = basis(ax, v(0.0, 1.0, 0.4));
    for (r, (o, l, n)) in [(0.5, 2.7, 14), (1.1, 2.3, 13), (1.7, 1.8, 11)].into_iter().enumerate() {
        for i in 0..n {
            let a = TAU * (i as f64 + 0.5 * (r % 2) as f64) / n as f64;
            let d = b * v(a.sin(), a.cos(), 0.0);
            let p = v(0.0, -0.9, 14.5) + ax * o + d * (1.5 - 0.2 * r as f64);
            let len = l * rng.uniform(0.85, 1.15);
            f.add(lock(cfg, p, d + ax * 0.15, len, 0.52, ax.cross(d), d * 0.35 - ax - UP * 0.3, 0.38, 0.05), 0.12);
        }
    }
    let k = Local { c: v(-1.2, -7.6, 15.9), r: rot(0.0, 0.0, -14.0) * rot(34.0, 0.0, 0.0), s: 1.0 };
    let q = |x: f64, y: f64, z: f64| k.p(v(x, y, z));
    f.add(k.ball(v(0.0, 0.0, 0.1), v(1.35, 1.75, 1.35)), 0.35);
    f.add(k.ball(v(0.0, -1.2, -0.1), v(0.95, 1.1, 0.95)), 0.3);
    let bill =
        [(q(0.0, -1.3, 0.05), 0.85, 0.8, 0.8), (q(0.0, -2.4, 0.05), 0.7, 0.72, 0.72), (q(0.0, -3.4, -0.1), 0.56, 0.62, 0.62)];
    f.add(Loft::new(&bill, k.r.0[2], 12).cap(1.0), 0.1);
    let hook = [q(0.0, -3.3, -0.1), q(0.0, -3.85, -0.4), q(0.0, -4.1, -0.95), q(0.0, -4.05, -1.6)];
    for (w, (r, s)) in hook.windows(2).zip([(0.58, 0.52), (0.52, 0.42), (0.42, cfg.pick(0.27, 0.44))]) {
        f.add(Cone(w[0], w[1], r, s), 0.1);
    }
    let jaw =
        [(q(0.0, -1.2, -0.75), 0.62, 0.4, 0.4), (q(0.0, -2.4, -1.05), 0.5, 0.36, 0.36), (q(0.0, -3.2, -1.1), 0.42, 0.34, 0.34)];
    f.add(Loft::new(&jaw, k.r.0[2], 10).cap(1.0), 0.05);
    for x in [-1.0, 1.0] {
        // eye under its brow, nostril, gape
        f.sub(k.ball(v(x * 1.15, -0.7, 0.35), v(0.4, 0.55, 0.45)), 0.12);
        f.add(k.sphere(v(x * 0.98, -0.7, 0.32), 0.42), 0.02);
        f.add(cord(&[q(x * 0.72, -1.55, 0.6), q(x * 1.18, -0.8, 0.88), q(x * 1.2, 0.2, 0.8)], &[0.26, 0.32, 0.22]), 0.08);
        f.sub(k.ball(v(x * 0.72, -1.95, 0.32), v(0.2, 0.34, 0.14)), 0.03);
        if !cfg.fdm {
            f.sub(cord(&[q(x * 0.9, -0.6, -0.55), q(x * 0.78, -1.8, -0.52), q(x * 0.6, -3.0, -0.62)], &[0.1, 0.12, 0.08]), 0.04);
        }
    }
    k
}

/// The amulet: a chain over the bill and a disc hanging in front of the rock.
fn amulet(cfg: &Cfg, f: &mut Field, k: &Local) {
    let (a, b) = (k.p(v(0.55, -2.7, -0.75)), k.p(v(-0.55, -2.7, -0.75)));
    let c = (a + b) / 2.0 + v(0.0, -0.1, -4.6);
    for (p, s) in [(a, 1.0), (b, -1.0)] {
        let m = (p + c) / 2.0 + v(s * 0.55, 0.0, 0.0);
        // links as beads on a cord
        for t in linspace(0.0, 1.0, 9) {
            let q = p * (1.0 - t).powi(2) + m * (2.0 * t * (1.0 - t)) + c * (t * t);
            f.add(Sphere(q, cfg.pick(0.44, 0.52)), 0.05);
        }
        f.add(cord(&[p, p * 0.25 + m * 0.5 + c * 0.25, c], &[cfg.pick(0.33, 0.48); 3]), 0.05);
    }
    let d = Local { c: c - UP * 1.3, r: rot(90.0, 0.0, 0.0), s: 1.0 };
    f.add(cyl(&d, -0.4, 0.4, 1.45, 1.45, 0.12), 0.06);
    f.add(ring(&d, 0.35, 1.2, 0.26, 0.0, 0.0, 1.0), 0.05);
    f.add(d.ball(v(0.0, 0.0, 0.4), v(0.55, 0.55, 0.4)), 0.03);
}

fn skull(cfg: &Cfg, f: &mut Field, k: &Local) {
    f.add(k.ball(v(0.0, 0.4, 1.9), v(1.6, 1.95, 1.65)), 0.05);
    f.add(k.ball(v(0.0, -0.9, 1.0), v(1.2, 1.0, 1.0)), 0.3);
    f.add(k.cuboid(v(0.0, -1.15, 0.15), v(0.85, 0.7, 0.55), 0.25, M3::ID), 0.15);
    for x in [-1.0, 1.0] {
        f.sub(k.ball(v(x * 0.68, -1.75, 1.45), v(0.5, 0.7, 0.48)), 0.06);
        f.add(k.ball(v(x * 1.25, -0.9, 0.85), v(0.35, 0.7, 0.28)), 0.12);
        f.sub(k.ball(v(x * 1.5, 0.0, 1.3), v(0.35, 0.7, 0.5)), 0.2);
    }
    f.sub(k.cone(v(0.0, -2.0, 0.95), v(0.0, -1.9, 0.6), 0.18, 0.28), 0.04);
    if !cfg.fdm {
        for x in [-0.55, -0.2, 0.2, 0.55] {
            f.sub(k.cone(v(x, -1.9, 0.2), v(x, -1.9, -0.4), 0.09, 0.09), 0.03);
        }
    }
}

/// Sand with the boulder, a skull, ribs and a sword.
fn ground(cfg: &Cfg, g: &mut Field, r_top: f64, rng: &mut Rng) {
    let (n1, n2) = (Noise2::new(3.6, SEED), Noise2::new(0.7, SEED + 1));
    loft::ground(g, r_top, |x, y| {
        let ripples = (3.0 * (y + 0.35 * x + 1.2 * n1.at(x * 0.6, y * 0.6))).sin();
        0.45 + 0.3 * n1.at(x, y) + 0.09 * ripples + 0.03 * n2.at(x, y)
    });
    let n = Noise3::new(2.0, SEED);
    let boulder = |p: V3| {
        let (r, a) = (p[0].hypot((p[1] - 1.0) * 1.05), (p[1] - 1.0).atan2(p[0]));
        let wide = 5.6 - 0.32 * p[2].clamp(0.0, 9.0) + 0.5 * (3.0 * a + 0.8).cos() + 0.3 * (5.0 * a).cos();
        let top = p[2] - (TOP - 0.035 * (r - 2.0).clamp(0.0, 9.0).powi(2));
        let strata = 0.16 * (2.6 * p[2] + 1.5 * n.at(p)).cos();
        let (side, lid) = (r - wide + strata + 0.8, top + 0.8);
        let q = side.max(0.0).hypot(lid.max(0.0)) + side.max(lid).min(0.0) - 0.8;
        (q + 0.16 * n.at(p * 1.6) * (-top).clamp(0.0, 1.0)) * 0.8
    };
    g.add(Func(boulder, v(-7.6, -6.4, -0.6), v(7.6, 8.4, TOP + 0.6)), 0.1);
    // crack
    g.sub(cord(&[v(4.9, -4.2, 0.6), v(4.2, -2.8, 2.8), v(3.4, -1.8, 4.6)], &[0.3, 0.34, 0.26]), 0.1);
    for (x, y, r) in [(7.8, 3.4, 1.3), (-7.6, 5.0, 1.5), (-8.8, 2.6, 0.9), (3.4, 9.0, 0.9)] {
        let [a, b, c]: [f64; 3] = std::array::from_fn(|_| rng.uniform(-25.0, 25.0));
        g.add(Cuboid(v(x, y, 0.4), v(r, r * 0.9, r * 0.8), 0.25, rot(a, b, c)), 0.08);
    }
    skull(cfg, g, &Local { c: v(-4.0, -8.0, 0.35), r: rot(0.0, 0.0, -26.0) * rot(-6.0, 9.0, 0.0), s: 0.95 });
    // ribs out of the sand, the spine between them
    for i in (0..4).map(f64::from) {
        let o = v(1.0 + 1.75 * i, -7.9 + 0.12 * i * i, 0.0);
        let r = cfg.pick(0.42, 0.55);
        for (s, h) in [(-1.0, 3.0 - 0.3 * i), (1.0, 3.3 - 0.35 * i)] {
            let rib = [v(0.0, s * 0.2, 0.5), v(0.1, s * 1.5, 0.9 + 0.2 * h), v(0.2, s * 1.75, h * 0.75), v(0.3, s, h)];
            g.add(cord(&rib.map(|q| o + q), &[r * 1.1, r * 1.05, r, r * 0.95]), 0.08);
        }
        g.add(Ellipsoid(o + UP * 0.5, v(0.75, 0.6, 0.6), M3::ID), 0.1);
    }
    // sword driven into the sand on the left, leaning on the rock
    let s0 = v(8.8, -4.6, 0.0);
    let s = Local { c: s0, r: basis(v(7.0, -0.6, 7.0) - s0, v(0.9, 0.3, 0.0)), s: 1.0 };
    let blade = [(s.p(UP * -0.4), 0.42, 0.8, 0.8), (s.p(UP * 5.2), 0.44, 0.9, 0.9)];
    g.add(Loft::new(&blade, s.r.0[1], 8).cap(0.4), 0.04);
    g.add(s.cuboid(UP * 5.5, v(0.5, 2.0, 0.45), 0.18, M3::ID), 0.04);
    g.add(s.cone(UP * 5.8, UP * 7.6, 0.48, 0.48), 0.04);
    g.add(s.sphere(UP * 8.0, 0.72), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let mut rng = Rng::new(SEED);
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r, -r, -0.6), v(r, r, 22.6), cfg.vox(0.088));
    let mut g = f.clone();
    body(cfg, &mut f, &mut rng);
    for x in [-1.0, 1.0] {
        wing(cfg, &mut f, x, &mut rng);
    }
    legs(cfg, &mut f);
    let head = neck_head(cfg, &mut f, &mut rng);
    amulet(cfg, &mut f, &head);
    ground(cfg, &mut g, r_top, &mut rng);
    // the top of the bent neck, not of the wings
    figure(loft::finish(cfg, f, &g, DIAM)?, &[("top", 19.0)])
}
