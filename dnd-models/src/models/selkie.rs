//! Selkie, Medium, 25 mm base: the seal-woman of Scottish and Irish folklore, who sheds her sealskin to come ashore
//! as a woman and must go back to the sea if she ever finds it again. She is caught here halfway out of it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, rot, smoothstep, v};
use crate::kits::loft::{Loft, cord, round};
use crate::kits::parts::Boulder;
use crate::kits::thin_arms::sleeve;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::{PI, TAU};
use std::sync::{Arc, LazyLock};

/// Top of the skerry above the base top.
const ROCK: f64 = 2.7;
/// Axis of her waist.
const AX: V3 = v(-1.5, 0.7, 0.0);
/// The live seal.
const WATCH: V3 = v(6.0, -7.7, 0.0);
const HEAD: V3 = v(-1.2, -0.45, 16.75);
const HS: f64 = 1.12;
static HROT: LazyLock<M3> = LazyLock::new(|| rot(4.0, 7.0, 24.0));
const SH: Pair<V3> = Pair([v(-3.6, 0.45, 12.75), v(0.75, 0.35, 12.75)]);
const EL: Pair<V3> = Pair([v(-5.7, 1.3, 9.2), v(3.3, -0.9, 10.1)]);
const HAND: Pair<V3> = Pair([v(-6.4, -0.5, 5.75), v(1.0, -3.0, 12.1)]);

/// A relief shared by the parts it covers.
type Coat = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

/// q above the base top.
fn a(q: V3, h: f64) -> V3 {
    q + v(0.0, 0.0, h)
}

/// `cord`, never thinner than 1.05 mm on FDM.
fn tube(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> Loft {
    cord(pts, &rs.iter().map(|&r| cfg.pick(r, r.max(0.53))).collect::<Vec<_>>())
}

fn rock_ops(h: f64) -> Vec<Op> {
    [
        (0.2, 1.4, 9.6, 5.6, ROCK, 6),
        (-6.9, -0.9, 3.0, 3.7, 5.1, 8),
        (-3.9, -3.9, 3.7, 3.2, 2.2, 11),
        (3.0, 5.6, 4.4, 3.4, 3.7, 21),
        (8.6, -4.6, 1.5, 1.3, 1.6, 31),
        (-1.2, -9.4, 1.3, 1.0, 1.4, 41),
    ]
    .map(|(x, y, rx, ry, top, seed)| add(Boulder::faceted(v(x, y, h + 0.4), v(rx, ry, 12.0), h + top, seed, 15), 0.15))
    .into()
}

/// Swell running in from the front, foam laced round everything that breaks it.
fn sea(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let (n1, n2) = (Noise2::new(2.8, seed), Noise2::new(0.75, seed + 1));
    let level = f.lo[2] + ((h + 1.0 - f.lo[2]) / f.h).round_ties_even() * f.h;
    let (lo, step, nx) = (f.lo, f.h, f.n[0]);
    let height = |i: usize, j: usize| {
        let (x, y) = (lo[0] + i as f64 * step, lo[1] + j as f64 * step);
        let near = f.sample(v(x, y, level)).max(0.0);
        let s = y + 0.35 * x + 0.9 * n1.at(x * 0.6, y);
        let w = 0.85
            + 0.2 * (1.0 - 2.0 * (s * 1.25).sin().abs().powf(0.8))
            + 0.07 * (s * 5.5 + 2.0 * n1.at(x, y)).sin()
            + 0.1 * n1.at(x * 1.2, y * 1.2 + 7.0);
        let q = (x - WATCH[0]).hypot(y - WATCH[1]);
        let w = w + 0.13 * (q * TAU / 1.1).cos() * (-(q / 2.6).powi(4)).exp();
        let lace = (1.0 - (n2.at(x, y) / 0.5).powi(2)).clamp(0.0, 1.0).powi(2);
        let w = w + (-(near / 0.7).powi(2)).exp() * (0.25 + cfg.pick(0.25, 0.1) * lace);
        w * (1.0 - 0.6 * smoothstep(9.8, 11.6, x.hypot(y)))
    };
    let swell: Vec<f64> = (0..f.n[1]).flat_map(|j| (0..nx).map(move |i| (i, j))).map(|(i, j)| height(i, j)).collect();
    f.map(|p, d| {
        let at = |k: usize| ((p[k] - lo[k]) / step).round() as usize;
        d.min(0.8 * (p[2] - h - swell[at(1) * nx + at(0)]))
    });
}

/// Height of the top of field f at (x, y).
fn ground_z(f: &Field, x: f64, y: f64) -> f64 {
    let n = 2 * (f.n[2] - 1);
    (0..n).rev().map(|i| f.lo[2] + i as f64 * f.h * 0.5).find(|&z| f.sample(v(x, y, z)) < 0.0).unwrap_or(f.lo[2])
}

/// Kelp straps, limpets, barnacles and a starfish, all laid on the rock as built so far.
fn shore_ops(cfg: &Cfg, f: &Field, h: f64) -> Vec<Op> {
    let mut rng = Rng::new(12);
    let mut ops = Vec::new();
    for (x, y, deg, len, w) in [
        (3.6_f64, -2.6, -75.0_f64, 3.8, 0.5),
        (4.5, -2.4, -52.0, 4.0, 0.55),
        (5.3, -2.0, -28.0, 3.6, 0.5),
        (-7.6, 3.4, 128.0, 3.0, 0.5),
        (-6.8, 4.0, 104.0, 3.4, 0.55),
        (-5.9, 4.4, 80.0, 3.0, 0.5),
        (5.2, 5.9, 52.0, 2.7, 0.8),
        (3.5, 6.4, 86.0, 2.9, 0.85),
    ] {
        let row = |u: f64| {
            let b = (deg + 16.0 * (5.0 * u + x).sin()).to_radians();
            let (px, py) = (x + len * u * b.cos(), y + len * u * b.sin());
            let t = cfg.pick(0.24, 0.4);
            let half = t.max(w * (0.8 + 0.8 * (PI * (u + 0.15).min(1.0)).sin()));
            (v(px, py, ground_z(f, px, py).max(h + 0.7) + 0.12 + 0.08 * (9.0 * u).sin()), t, half, half)
        };
        let rows = linspace(0.0, 1.0, 9).map(row).collect::<Vec<_>>();
        let (s, c) = deg.to_radians().sin_cos();
        ops.push(add(Loft::new(&rows, v(-s, c, 0.0), 20).blade(0.0), 0.05));
        ops.push(add(Sphere(rows[0].0, 0.5), 0.12)); // holdfast
    }
    // limpets
    for (x, y, r) in [
        (-8.4, -0.9, 0.62),
        (-7.9, -2.0, 0.5),
        (0.9, 6.0, 0.62),
        (2.2, 6.7, 0.5),
        (3.4, 5.2, 0.6),
        (-1.4, 5.9, 0.5),
        (-6.5, -4.6, 0.5),
    ] {
        let z = ground_z(f, x, y);
        ops.push(add(Cone(v(x, y, z - 0.1), v(x, y, z + 0.3), r, 0.34), 0.04));
    }
    // barnacles, in two drifts
    for i in 0..26 {
        let (cx, cy) = [(-3.2, 5.2), (4.9, 4.4)][i % 2];
        let (x, y) = (cx + rng.normal(0.0, 0.95), cy + rng.normal(0.0, 0.95));
        let z = ground_z(f, x, y);
        if z > h + 1.5 {
            ops.push(add(Cone(v(x, y, z - 0.1), v(x, y, z + 0.2), 0.36, 0.27), 0.04));
            ops.push(sub(Sphere(v(x, y, z + 0.52), 0.17), 0.02));
        }
    }
    // starfish on the ledge in front of her
    for j in 0..5 {
        let p = [0.0, 0.7, 1.35].map(|k: f64| {
            let b = 1.257 * j as f64 + 0.3 + 0.2 * k;
            let (x, y) = (0.4 + k * b.cos(), -3.35 + k * b.sin());
            v(x, y, ground_z(f, x, y).max(h + 0.8) + 0.12)
        });
        ops.push(add(tube(cfg, &p, &[0.42, 0.36, 0.3]), 0.12));
    }
    ops
}

/// Wet pelt: blotches standing a little proud of the coat.
fn pelt(cfg: &Cfg, seed: u64) -> Coat {
    let (n, m) = (Noise3::new(1.35, seed), Noise3::new(0.7, seed + 1));
    let deep = cfg.pick(0.17, 0.12);
    // softer than the voxels: a steep edge reads as a crack
    Arc::new(move |p| -deep * smoothstep(-0.05, 0.55, n.at(p) + 0.2 * m.at(p)))
}

fn on(prim: impl Prim + 'static, coat: &Coat) -> impl Prim + 'static {
    let coat = coat.clone();
    Displace(prim, move |p: V3| coat(p), 0.18)
}

/// Webbed flipper: five digits fanned from root along ax, broad along side, claws at the tips, web between them.
#[allow(clippy::too_many_arguments)]
fn flipper(cfg: &Cfg, root: V3, ax: V3, side: V3, len: f64, spread: f64, lens: [f64; 5], r0: f64, bend: V3) -> Vec<Op> {
    let (ax, side) = (ax.unit(), side.unit());
    let mut ops = Vec::new();
    let mut digits = Vec::new();
    for (i, l) in lens.into_iter().enumerate() {
        let i = i as f64 - 2.0;
        let g = spread * i / 2.0;
        let d = ax * g.cos() + side * g.sin();
        let o = root + side * 0.28 * r0 * i;
        let (m, t) = (o + d * len * l * 0.55, o + d * len * l + bend);
        ops.push(add(tube(cfg, &[o, m, t], &[r0 * 0.75, cfg.pick(0.4, 0.55), cfg.pick(0.33, 0.52)]), 0.18));
        digits.push([o, m, t]);
    }
    // web, stopping short of the tips
    for w in digits.windows(2) {
        for u in [0.3, 0.6] {
            let [o, m, t] = [w[0][0].lerp(w[1][0], 0.5), w[0][1].lerp(w[1][1], u), w[0][2].lerp(w[1][2], u)];
            ops.push(add(tube(cfg, &[o, m, t * 0.84 + m * 0.16], &[0.4, 0.33, 0.31]), 0.15));
        }
    }
    ops
}

/// Grey seal's head facing local -Y. empty: the hollow-eyed face of the shed skin.
fn seal_head(cfg: &Cfg, c: V3, m: M3, s: f64, coat: &Coat, empty: bool) -> Vec<Op> {
    let p = |q: V3| c + m * q * s;
    let e = |q: V3, rad: V3, r: M3| Ellipsoid(p(q), rad * s, m * r);
    let groove = |pts: &[V3], rs: &[f64]| {
        cord(&pts.iter().map(|&q| p(q)).collect::<Vec<_>>(), &rs.iter().map(|r| r * s).collect::<Vec<_>>())
    };
    let mut ops = vec![
        add(on(e(v(0.0, 0.2, 0.1), v(1.6, 1.8, 1.4), M3::ID), coat), 0.3),
        add(e(v(0.0, -1.35, -0.25), v(0.95, 1.05, 0.78), M3::ID), 0.4),
        add(e(v(0.0, -1.5, -0.8), v(0.66, 0.8, 0.36), M3::ID), 0.15),
        add(e(v(0.0, -2.18, 0.08), v(0.36, 0.36, 0.28), M3::ID), 0.15),
    ];
    for k in [-1.0, 1.0] {
        ops.push(add(e(v(k * 0.45, -2.05, -0.3), v(0.6, 0.55, 0.5), M3::ID), 0.12)); // whisker pads
        if empty {
            ops.push(add(e(v(k * 0.84, -1.05, 0.5), v(0.66, 0.5, 0.62), rot(0.0, 0.0, k * 38.0)), 0.15));
            ops.push(sub(e(v(k * 0.92, -1.45, 0.48), v(0.42, 0.62, 0.4), rot(0.0, k * 20.0, k * 38.0)), 0.05));
        } else {
            ops.push(sub(e(v(k * 0.86, -1.4, 0.42), v(0.52, 0.34, 0.48), rot(0.0, 0.0, k * 38.0)), 0.1));
            ops.push(add(e(v(k * 0.78, -1.02, 0.42), v(0.52, 0.5, 0.5), M3::ID), 0.02));
        }
        // nostrils, a V
        ops.push(sub(groove(&[v(k * 0.12, -2.62, 0.2), v(k * 0.3, -2.5, 0.42)], &[0.13, 0.13]), 0.03));
        let mouth = [v(0.0, -2.62, -0.45), v(k * 0.45, -2.5, -0.72), v(k * 0.95, -1.7, -0.62)];
        ops.push(sub(groove(&mouth, &[0.12, 0.12, 0.1]), 0.05));
        ops.push(sub(Sphere(p(v(k * 1.42, 0.05, 0.42)), 0.17 * s), 0.05)); // ear
        if !cfg.fdm {
            // whisker pits
            for (x, z) in [(0.42, -0.12), (0.72, -0.2), (0.5, -0.42), (0.82, -0.45)] {
                ops.push(sub(Sphere(p(v(k * x, -2.62 + 0.62 * (x - 0.3), z)), 0.1 * s), 0.02));
            }
        }
    }
    ops
}

/// Creases across the loft at t: (t, radius) each; `wave(angle)` moves the line along it.
fn creases(ops: &mut Vec<Op>, l: &Loft, at: &[(f64, f64)], first: f64, wave: impl Fn(f64) -> f64, out: f64, k: f64) {
    for &(t, r) in at {
        let pts = [(-1.0, first), (-1.0, 40.0), (1.0, 5.0), (1.0, 45.0), (1.0, 85.0)]
            .map(|(side, deg)| l.surf(t + wave(deg), deg, side, out));
        ops.push(sub(cord(&pts, &[0.05, r, r, r, 0.05]), k));
    }
}

fn pelt_ops(cfg: &Cfg, h: f64, coat: &Coat) -> Vec<Op> {
    const TAIL: [(V3, f64); 8] = [
        (v(-1.5, 0.7, 8.1), 2.0),
        (v(-1.5, 0.8, 6.8), 2.5),
        (v(-0.9, 0.8, 5.4), 2.85),
        (v(1.2, 0.7, 4.8), 2.75),
        (v(3.9, 0.3, 4.5), 2.25),
        (v(6.2, -0.4, 4.6), 1.6),
        (v(7.9, -1.1, 5.3), 1.1),
        (v(8.8, -1.5, 6.5), 0.85),
    ];
    let tail = Loft::free(&TAIL.map(|(c, r)| round(a(c, h), r)), 26);
    let mut ops = vec![add(on(tail.clone(), coat), 0.0)];
    let e = a(TAIL[7].0, h) - v(0.0, 0.0, 0.4);
    let lens = [1.0, 0.86, 0.76, 0.84, 0.97]; // the outer toes are the long ones
    let bend = v(0.25, 0.0, 0.0);
    ops.extend(flipper(cfg, e, v(0.25, -0.62, 1.0), v(0.35, 0.8, 0.45), 4.0, 0.55, lens, 0.75, bend));
    ops.extend(flipper(cfg, e, v(0.15, 0.62, 1.0), v(-0.3, 0.8, -0.5), 4.1, 0.55, lens, 0.75, bend));
    // the pelt creases where the tail lifts and where she turns out of it
    let at = [(0.66, 0.1), (0.72, 0.12), (0.78, 0.12), (0.84, 0.1)];
    creases(&mut ops, &tail, &at, 80.0, |deg| 0.012 * (deg / 25.0).sin(), 0.03, 0.12);
    ops
}

/// The skin peeled down round her waist: a rolled lip, then a sagging flap in folds with an uneven edge.
fn collar(h: f64, coat: &Coat) -> impl Prim + 'static {
    let n1 = Noise3::new(0.9, 77);
    let coat = coat.clone();
    let dist = move |p: V3| {
        let p = p - a(AX, h);
        let [x, y, z] = p.0;
        let (th, r) = (x.atan2(-y), x.hypot(y * 1.04));
        let lip = 8.25 + 0.3 * (2.0 * th + 0.8).sin() + 0.16 * (5.0 * th).sin();
        let hem = 5.75 + 0.45 * (3.0 * th + 0.5).sin() + 0.25 * (7.0 * th + 1.0).sin();
        let q = (lip - z).clamp(0.0, 4.0);
        let fold = 1.0 - 2.0 * (4.5 * th + 0.5 * (2.0 * th).sin() + 0.3 * q).sin().abs().powf(1.4);
        let wide = interp(q, &[0.0, 0.45, 1.0, 1.8, 3.0], &[2.3, 2.75, 2.75, 3.05, 3.35])
            - interp(q, &[0.0, 0.8, 2.5], &[0.05, 0.1, 0.3]) * fold
            + 0.05 * n1.at(p);
        let k = 0.35; // rounded lip and hem
        let (out, end) = (r - wide, (z - lip).max(hem - z));
        let d = if out + k > 0.0 && end + k > 0.0 { (out + k).hypot(end + k) - k } else { out.max(end) };
        0.75 * (d + coat(p))
    };
    Func(dist, a(AX, h) + v(-3.9, -3.9, 4.6), a(AX, h) + v(3.9, 3.9, 9.0))
}

/// Face and fore-flippers of the shed skin, hanging over the front of the rock.
fn skin_ops(cfg: &Cfg, h: f64, coat: &Coat) -> Vec<Op> {
    let m = rot(6.0, 0.0, -24.0);
    let c = a(v(-4.5, -4.35, 3.45), h);
    let rows = [
        (a(v(-2.6, -1.2, 7.0), h), 1.7, 0.9, 1.0),
        (a(v(-3.2, -2.3, 5.7), h), 1.75, 0.8, 1.2),
        (a(v(-3.7, -2.9, 4.4), h), 1.6, 0.9, 1.5),
        (c + m.0[1] * 0.2, 1.5, 1.2, 1.2),
    ];
    let neck = Loft::new(&rows, v(-0.3, -0.75, 0.6), 14);
    let mut ops = vec![add(on(neck.clone(), coat), 0.35)];
    // slack skin
    let at = [(0.2, 0.13), (0.38, 0.15), (0.56, 0.15)];
    creases(&mut ops, &neck, &at, 85.0, |deg| 0.03 * (deg / 30.0).cos(), 0.04, 0.15);
    ops.extend(seal_head(cfg, c, m, 1.0, coat, true));
    let lens = [1.0, 0.98, 0.9, 0.8, 0.68];
    let mut limb = |pts: [V3; 3], root: V3, ax: V3, side: V3, len: f64, bend: V3| {
        ops.push(add(on(tube(cfg, &pts.map(|q| a(q, h)), &[0.8, 0.95, 0.8]), coat), 0.3));
        ops.extend(flipper(cfg, a(root, h), ax, side, len, 0.4, lens, 0.8, bend));
    };
    let pts = [v(0.5, -1.4, 7.2), v(1.0, -2.0, 6.4), v(1.7, -2.9, 5.0)];
    limb(pts, v(1.6, -2.75, 5.2), v(0.25, -0.42, -1.0), v(1.0, 0.1, 0.2), 3.0, v(0.0, -0.2, 0.0));
    let pts = [v(-3.2, 2.3, 7.2), v(-3.8, 3.2, 6.2), v(-4.2, 3.7, 5.0)];
    limb(pts, v(-4.1, 3.6, 5.2), v(-0.2, 0.35, -1.0), v(-1.0, -0.35, 0.1), 2.9, v(0.0, 0.2, 0.0));
    ops
}

fn watcher_ops(cfg: &Cfg, h: f64, coat: &Coat) -> Vec<Op> {
    let c = a(WATCH + v(0.0, 0.0, 2.5), h);
    let neck = [a(WATCH + v(0.35, 0.45, 0.2), h), c + v(0.2, 0.25, -0.5)];
    let mut ops = vec![add(tube(cfg, &neck, &[1.5, 1.1]), 0.0)];
    ops.extend(seal_head(cfg, c, rot(-14.0, 0.0, -38.0), 0.82, coat, false));
    ops
}

fn body_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let n1 = Noise3::new(0.8, 5);
    // clinging linen, gathered at the waist
    let wet = move |p: V3| {
        let th = (p[0] - AX[0]).atan2(-(p[1] - AX[1]));
        let z = p[2] - h;
        let g = interp(z, &[7.5, 9.5, 11.5, 13.0], &[0.17, 0.12, 0.06, 0.02]);
        let weave = if z < 13.2 { 0.07 * n1.at(v(p[0], p[1], p[2] * 0.6)) } else { 0.0 };
        g * (9.0 * th + 0.9 * (3.0 * th + z).sin() + 0.25 * z).sin() + weave
    };
    let rows = [
        (v(-1.5, 0.75, 7.4), 1.85, 1.5, 1.4),
        (v(-1.5, 0.7, 8.9), 1.7, 1.35, 1.25),
        (v(-1.5, 0.45, 10.7), 2.0, 1.55, 1.45),
        (v(-1.45, 0.35, 12.1), 2.3, 1.45, 1.5),
        (v(-1.42, 0.4, 13.1), 2.0, 1.05, 1.15),
        (v(-1.4, 0.35, 13.7), 1.1, 0.8, 0.85),
    ]
    .map(|(c, w, u, d)| (a(c, h), w, u, d));
    let mut ops = vec![add(Displace(Loft::new(&rows, v(0.0, -1.0, 0.0), 18), wet, 0.25), 0.0)];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(a(v(-1.45 + s * 0.88, -0.62, 11.2), h), v(0.95, 0.75, 0.95), M3::ID), 0.5));
    }
    // neck, neckline of the shift, collar bones
    let neck = [v(-1.4, 0.45, 13.0), v(-1.3, 0.1, 14.6), v(-1.2, -0.1, 15.8)].map(|q| a(q, h));
    ops.push(add(tube(cfg, &neck, &[0.95, 0.78, 0.8]), 0.35));
    let line = [v(-3.1, 0.2, 13.55), v(-2.5, -0.62, 13.0), v(-1.45, -1.12, 12.5), v(-0.4, -0.65, 13.0), v(0.25, 0.15, 13.5)]
        .map(|q| a(q, h));
    ops.push(add(cord(&line, &[0.16, 0.24, 0.26, 0.24, 0.16]), 0.08));
    for s in [-1.0, 1.0] {
        let bone = [v(-1.42 + s * 0.25, -0.55, 13.3), v(-1.42 + s * 1.5, -0.2, 13.62)].map(|q| a(q, h));
        ops.push(add(cord(&bone, &[0.16, 0.18]), 0.15));
    }
    ops
}

fn arm_ops(cfg: &Cfg, h: f64, s: f64) -> Vec<Op> {
    let [sh, el, ha] = [SH[s], EL[s], HAND[s]].map(|q| a(q, h));
    let (d, u) = ((ha - el).unit(), (el - sh).unit());
    let cuff = el + d * 0.75;
    let mut ops = vec![
        add(sleeve(sh, el, 1.02, 0.92, 0.17, 1.05, 1.0 + s), 0.45),
        add(Sphere(el, 0.86), 0.2),
        add(sleeve(el, cuff, 0.9, 0.98, 0.1, 0.8, 2.0), 0.2),
    ];
    let q = d.cross(u);
    let q = if q.len() > 1e-3 { q.unit() } else { v(1.0, 0.0, 0.0) };
    let p = q.cross(d);
    let ring = linspace(0.0, TAU, 11).map(|g| cuff + d * 0.12 + (q * g.cos() + p * g.sin()) * 0.86).collect::<Vec<_>>();
    ops.push(add(cord(&ring, &[0.24; 11]), 0.08)); // turned cuff
    let wr = ha - d * if s > 0.0 { 1.0 } else { 0.5 };
    ops.push(add(tube(cfg, &[cuff - d * 0.3, cuff * 0.6 + wr * 0.4, wr], &[0.74, 0.7, 0.5]), 0.06));
    ops
}

/// Right hand flat on the rock f, fingers spread toward the front and the edge.
fn braced_hand(cfg: &Cfg, f: &Field, h: f64) -> Vec<Op> {
    let zf = |p: V3| ground_z(f, p[0], p[1]);
    let up = |p: V3, z: f64| v(p[0], p[1], z);
    let w = a(HAND[-1.0], h) - (HAND[-1.0] - EL[-1.0]).unit() * 0.5;
    let c = v(-6.45, -1.05, 0.0);
    let kn = up(c, zf(c) + 0.45);
    let mut ops = vec![
        add(tube(cfg, &[w, (w + kn) / 2.0 + v(0.0, -0.1, 0.12), kn], &[0.52, 0.6, 0.55]), 0.15),
        add(Ellipsoid(kn, v(0.85, 0.75, 0.42), M3::ID), 0.2),
    ];
    for (i, (deg, len)) in [(-128.0_f64, 1.65), (-108.0, 1.95), (-88.0, 1.95), (-66.0, 1.75)].into_iter().enumerate() {
        let (sn, cs) = deg.to_radians().sin_cos();
        let o = v(cs, sn, 0.0);
        let b = c + v(0.42 * (i as f64 - 1.5), -0.35, 0.0);
        let (m, t) = (b + o * len * 0.5, b + o * len);
        let pts = [up(b, kn[2] + 0.05), up(m, zf(m).max(kn[2] - 0.6) + 0.4), up(t, zf(t).max(kn[2] - 0.8) + 0.2)];
        ops.push(add(tube(cfg, &pts, &[0.36, 0.34, 0.31]), 0.06));
    }
    let t = c + v(1.25, -0.35, 0.0);
    let thumb = [w + v(0.2, 0.0, -0.1), up(c + v(0.85, 0.15, 0.0), kn[2]), up(t, zf(t) + 0.25)];
    ops.push(add(tube(cfg, &thumb, &[0.4, 0.37, 0.32]), 0.1));
    ops
}

/// The rope of wrung hair, from her head through the left fist.
const TRESS: [(V3, f64); 7] = [
    (v(-0.35, -0.75, 18.0), 0.35),
    (v(0.55, -0.75, 16.4), 0.5),
    (v(0.95, -1.7, 14.2), 0.5),
    (v(1.0, -3.0, 12.1), 0.46),
    (v(0.8, -3.3, 10.2), 0.5),
    (v(0.55, -3.05, 8.6), 0.5),
    (v(0.35, -2.75, 7.3), 0.4),
];

/// Left fist closed round the rope of hair.
fn fist_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let p = a(HAND[1.0], h);
    let w = (TRESS[4].0 - TRESS[2].0).unit();
    let n = (EL[1.0] - HAND[1.0]).perp(w);
    let b = w.cross(n);
    let b = if b[1] > 0.0 { -b } else { b }; // knuckles to the front
    let mut ops = vec![
        add(Ellipsoid(p + n * 0.68 + b * 0.2, v(1.0, 0.62, 0.62), M3([w, b, n])), 0.2),
        add(tube(cfg, &[p + n * 1.3, p + n * 0.7], &[0.52, 0.6]), 0.2),
    ];
    for i in 0..4 {
        let c = p + w * (0.52 * (i as f64 - 1.5));
        let q = [(30.0_f64, 1.0), (78.0, 1.12), (130.0, 1.03), (180.0, 1.08), (222.0, 0.95)].map(|(deg, k)| {
            let (s, cs) = deg.to_radians().sin_cos();
            c + (n * cs + b * s) * 0.86 * k
        });
        ops.push(add(cord(&q, &[0.3, 0.34, 0.28, 0.31, 0.26]), 0.04));
    }
    let thumb = [p + n * 0.8 - w * 0.5, p + n * 0.4 - w * 1.05 + b * 0.55, p - n * 0.45 - w * 0.95 + b * 0.7];
    ops.push(add(cord(&thumb, &[0.38, 0.35, 0.3]), 0.08));
    ops
}

/// A point of her head: it faces -Y, z up, origin in the middle of the skull.
fn on_head(q: V3, h: f64) -> V3 {
    a(HEAD, h) + *HROT * q * HS
}

fn head_ops(h: f64) -> Vec<Op> {
    let e = |q: V3, rad: V3, r: M3| Ellipsoid(on_head(q, h), rad * HS, *HROT * r);
    let line = |pts: &[V3], rs: &[f64]| {
        cord(&pts.iter().map(|&q| on_head(q, h)).collect::<Vec<_>>(), &rs.iter().map(|r| r * HS).collect::<Vec<_>>())
    };
    let mut ops = vec![
        add(e(v(0.0, 0.15, 0.5), v(1.3, 1.55, 1.4), M3::ID), 0.0),
        add(e(v(0.0, -0.45, -0.55), v(1.02, 1.05, 1.15), M3::ID), 0.45),
        add(e(v(0.0, -1.12, -1.4), v(0.42, 0.4, 0.34), M3::ID), 0.4),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(e(v(s * 0.72, -0.95, -0.3), v(0.42, 0.4, 0.36), M3::ID), 0.3));
        ops.push(sub(e(v(s * 0.53, -1.52, 0.2), v(0.4, 0.32, 0.25), rot(0.0, s * 6.0, 0.0)), 0.14));
        ops.push(add(e(v(s * 0.52, -1.1, 0.16), v(0.34, 0.33, 0.28), M3::ID), 0.02));
        let lid = [v(s * 0.2, -1.3, 0.22), v(s * 0.52, -1.46, 0.38), v(s * 0.88, -1.14, 0.2)];
        ops.push(add(line(&lid, &[0.07, 0.11, 0.08]), 0.04));
        let brow = [v(s * 0.18, -1.38, 0.55), v(s * 0.55, -1.4, 0.68), v(s * 0.98, -1.06, 0.5)];
        ops.push(add(line(&brow, &[0.09, 0.12, 0.08]), 0.12));
        ops.push(sub(Sphere(on_head(v(s * 0.52 + 0.04, -1.5, 0.15), h), 0.12 * HS), 0.02));
    }
    let nose = [v(0.0, -1.36, 0.45), v(0.0, -1.56, 0.08), v(0.0, -1.78, -0.28)];
    ops.push(add(line(&nose, &[0.15, 0.17, 0.2]), 0.12));
    ops.push(add(e(v(0.0, -1.52, -0.38), v(0.31, 0.24, 0.15), M3::ID), 0.08));
    let lip = [v(-0.42, -1.24, -0.76), v(-0.14, -1.47, -0.7), v(0.0, -1.47, -0.73), v(0.14, -1.47, -0.7), v(0.42, -1.24, -0.76)];
    ops.push(add(line(&lip, &[0.06, 0.13, 0.12, 0.13, 0.06]), 0.04));
    let lip = [v(-0.36, -1.24, -0.94), v(0.0, -1.45, -0.98), v(0.36, -1.24, -0.94)];
    ops.push(add(line(&lip, &[0.07, 0.15, 0.07]), 0.04));
    let mouth = [v(-0.46, -1.32, -0.84), v(0.0, -1.6, -0.84), v(0.46, -1.32, -0.84)];
    ops.push(sub(line(&mouth, &[0.05, 0.08, 0.05]), 0.02));
    ops
}

fn hair_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| on_head(v(x, y, z), h);
    let w = |x: f64, y: f64, z: f64| a(v(x, y, z), h);
    let mass = [
        (p(0.0, 1.1, 0.4), 1.5, 1.0, 1.1),
        (p(0.0, 1.35, -1.2), 1.4, 0.9, 1.1),
        (w(-1.5, 1.9, 13.0), 1.5, 0.8, 0.9),
        (w(-1.6, 2.1, 10.8), 1.55, 0.6, 0.8),
        (w(-1.6, 2.2, 8.9), 1.3, 0.5, 0.75),
    ];
    let mut ops = vec![
        add(Ellipsoid(p(0.0, 0.45, 0.62), v(1.52, 1.62, 1.52) * HS, *HROT), 0.05),
        add(Loft::new(&mass, v(0.0, 1.0, 0.0), 16), 0.35),
    ];
    // locks combed back from the parting, then down the back
    for s in [-1.0_f64, 1.0] {
        for (j, y) in [-0.95_f64, -0.45, 0.1, 0.7].into_iter().enumerate() {
            let k = j as f64;
            let top = p(s * 0.1, y - 0.1, 2.02 - 0.32 * (-y).max(0.0) - 0.1 * y.max(0.0));
            let mut pts = vec![top, p(s * 1.2, y * 0.75 + 0.15, 1.45), p(s * 1.62, 0.1 + 0.42 * k, 0.1)];
            let x = -1.5 + s * (1.75 - 0.42 * k);
            if s < 0.0 || j > 0 {
                let end = 8.5 - 0.35 * ((j + usize::from(s > 0.0)) % 3) as f64;
                pts.push(p(s * 1.45, 0.75 + 0.3 * k, -1.5));
                pts.push(w(x, 1.75 + 0.22 * k, 13.2));
                pts.push(w(x * 1.02, 2.5 + 0.1 * k, 10.8));
                pts.push(w(x + 0.25 * (2.1 * k + s).sin(), 2.75 + 0.1 * k, end));
            }
            let rs = [0.24, 0.34, 0.4, 0.42, 0.45, 0.43, cfg.pick(0.32, 0.5)];
            ops.push(add(cord(&pts, &rs[..pts.len()]), 0.06));
        }
    }
    // the fall behind, from the crown
    for (j, short) in [0.0, 1.0, 0.3, 1.3, 0.6, 0.1, 0.9].into_iter().enumerate() {
        let j = j as f64;
        let q = (j - 3.0) / 3.0;
        let pts = [
            p(q * 0.25, 0.75, 1.98),
            p(q * 0.75, 1.75, 1.35),
            p(q, 2.2, 0.1),
            p(q * 1.15, 2.25, -1.4),
            w(-1.55 + q * 1.25, 2.75, 12.6),
            w(-1.6 + q * 1.3 + 0.3 * (2.6 * j + 1.0).sin(), 2.8 + 0.22 * (4.1 * j).sin(), 10.6),
            w(-1.6 + q * 1.15 + 0.35 * (2.3 * j).sin(), 2.95 + 0.25 * (3.3 * j).cos(), 9.0 - short),
        ];
        ops.push(add(cord(&pts, &[0.24, 0.32, 0.36, 0.38, 0.4, 0.38, cfg.pick(0.31, 0.5)]), 0.05));
    }
    // the rope through her fist: three strands wound together, dripping at the end
    let core = Loft::free(&TRESS.map(|(c, r)| round(a(c, h), r)), 28).cap(1.0);
    for ph in 0..3 {
        let row = |q: f64| {
            let s = core.station(q);
            let g = TAU * (ph as f64 / 3.0 + 2.1 * q);
            round(s.c + (s.u * g.cos() + s.s * g.sin()) * 0.36, 0.36)
        };
        let strand = Loft::free(&linspace(0.06, 1.0, 34).map(row).collect::<Vec<_>>(), 80).cap(1.0);
        ops.push(add(strand, 0.04));
    }
    ops.insert(ops.len() - 3, add(core, 0.1));
    // one loose lock down the right side of her face
    let pts = [
        p(-0.2, -1.0, 1.75),
        p(-1.12, -0.85, 1.0),
        p(-1.35, -0.7, -0.4),
        w(-2.75, -0.75, 14.0),
        w(-2.75, -1.25, 12.2),
        w(-2.6, -1.3, 10.8),
    ];
    ops.push(add(cord(&pts, &[0.24, 0.32, 0.36, 0.38, 0.36, cfg.pick(0.3, 0.5)]), 0.05));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 1861);
    let (r, h, r_top) = base_dims(diam);
    let coat = pelt(cfg, seed);
    let mut f = Field::new(v(-r - 0.2, -r - 0.2, h - 0.8), v(r + 0.2, r + 0.2, h + 20.0), cfg.vox(0.08));
    f.apply_ops(&rock_ops(h));
    let edge = Noise3::new(1.3, seed + 9);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.7) + 0.35 * edge.at(v(p[0], p[1], p[2] * 1.6))));
    sea(cfg, &mut f, h, seed);
    let hand = braced_hand(cfg, &f, h);
    let shore = shore_ops(cfg, &f, h);
    f.apply_ops(&shore);
    // the seal and its skin
    let mut g = f.like();
    g.apply_ops(&pelt_ops(cfg, h, &coat));
    g.add(collar(h, &coat), 0.12);
    g.apply_ops(&skin_ops(cfg, h, &coat));
    g.apply_ops(&watcher_ops(cfg, h, &coat));
    f.merge(&g);
    // the woman
    let mut g = f.like();
    g.apply_ops(&body_ops(cfg, h));
    g.apply_ops(&arm_ops(cfg, h, -1.0));
    g.apply_ops(&arm_ops(cfg, h, 1.0));
    let mut b = f.like();
    b.apply_ops(&head_ops(h));
    b.apply_ops(&hair_ops(cfg, h));
    g.merge(&b);
    g.apply_ops(&hand);
    g.apply_ops(&fist_ops(cfg, h));
    f.merge(&g);
    if cfg.fdm {
        f.map(|_, d| d - 0.09); // thicker all over
    }
    f.floor(h - 0.6);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - if p[2] < h + 2.0 { r_top - 0.2 } else { r - 0.15 }));
    f.fill_voids();
    f.map(|_, d| if d.abs() < 1e-3 { 1e-3 } else { d }); // no surface exactly through a grid point
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.008); // merge the flat runs of voxel facets, far below print resolution
    }
    let m = textured_base(diam, Style::Rocky, seed, cfg)?.union(&m);
    figure(largest(m), &[("top", HEAD[2] + 2.15 * HS)])
}
