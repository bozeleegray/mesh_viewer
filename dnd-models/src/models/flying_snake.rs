//! Flying Snake, Tiny, 25 mm base: a winged snake that has robbed a courier. It has wound itself up a crooked signpost
//! and spreads its bat wings over it, hissing at whoever comes to take the scroll case back out of the loops of its
//! tail. The courier left a feathered hat and one letter behind. Base: a trodden roadside with grass and stones.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smin, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 1092;
/// Axis of the signpost and its radius.
const POST: (f64, f64, f64) = (0.0, 1.6, 1.45);
/// Foot and top of the scroll case.
const CASE: (V3, V3) = (v(7.3, -3.6, 0.6), v(4.7, -1.6, 7.2));

/// Value at x of a line through (x, y) points.
fn interp(x: f64, t: &[(f64, f64)]) -> f64 {
    let i = t.partition_point(|q| q.0 < x).clamp(1, t.len() - 1);
    let (a, b) = (t[i - 1], t[i]);
    a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// The snake's trunk: points of its axis, distance from the tail tip, radius and the direction its belly faces.
struct Trunk {
    p: Vec<V3>,
    s: Vec<f64>,
    r: Vec<f64>,
    belly: Vec<V3>,
}

impl Trunk {
    fn new(cfg: &Cfg) -> Trunk {
        let mut k = Vec::new();
        // the tail: loops round the scroll case, from its foot up
        let (a, b) = CASE;
        let m = basis(b - a, v(0.0, -1.0, 0.0));
        for i in 0..=14 {
            let t = i as f64 / 14.0;
            let ang = -PI * 0.55 + t * TAU * 1.75;
            k.push(a + (b - a) * (0.2 + 0.52 * t) + (m.0[0] * ang.cos() + m.0[1] * ang.sin()) * (1.72 + 0.2 * t));
        }
        // up the post: below the board in front, behind it, above it in front again
        for i in 0..=17 {
            let t = i as f64 / 17.0;
            let ang = 0.12 * PI + t * PI * 3.05; // from the front left, clockwise seen from above
            let z = interp(t, &[(0.0, 5.6), (0.15, 6.5), (0.4, 9.9), (0.6, 13.3), (1.0, 16.4)]);
            let r = POST.2 + interp(t, &[(0.0, 1.9), (0.12, 1.0), (1.0, 1.15)]);
            k.push(v(POST.0 + r * ang.sin(), POST.1 - r * ang.cos(), z));
        }
        // the free neck, an S over the top of the post
        k.extend([v(-0.6, 5.2, 18.4), v(0.0, 5.5, 20.4), v(0.35, 4.6, 22.6), v(0.3, 2.6, 24.2), v(0.0, 0.4, 24.7), v(-0.2, -1.4, 24.5)]);
        let p = spline(&k, 10);
        let mut s = vec![0.0];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + (w[1] - w[0]).len());
        }
        let l = s[s.len() - 1];
        let prof = [(0.0, cfg.r_haft(0.42)), (0.12, 0.62), (0.3, 0.85), (0.5, 1.12), (0.72, 1.3), (0.84, 1.28), (0.93, 1.02), (1.0, 0.95)];
        let r = s.iter().map(|x| interp(x / l, &prof)).collect();
        let belly = (0..p.len())
            .map(|i| {
                let t = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).unit();
                let c = p[i];
                let in_case = i < 145;
                let q = if in_case { a + (b - a) * ((c - a).dot(b - a) / (b - a).dot(b - a)) } else { v(POST.0, POST.1, c[2]) };
                let neck = ((c[2] - 16.0) / 3.0).clamp(0.0, 1.0);
                let d = (q - c).unit() * (1.0 - neck) + v(0.0, -0.75, -0.65) * neck;
                (d - t * d.dot(t)).unit()
            })
            .collect();
        Trunk { p, s, r, belly }
    }

    /// Relief of the skin, up to 0.13 mm outward: lapped scales on the back, broad plates on the belly.
    fn skin(cfg: &Cfg, s: f64, phi: f64, r: f64) -> f64 {
        let fade = ((r - 0.6) / 0.35).clamp(0.0, 1.0);
        let belly = ((0.85 - phi.abs()) / 0.12).clamp(0.0, 1.0);
        let q = s / 0.85;
        let plate = (q - q.floor()).powi(3);
        let n = cfg.pick(12.0, 9.0);
        let (u, w) = (s / cfg.pick(1.15, 1.5), phi / TAU * n);
        let cell = |o: f64| {
            let (a, b) = (u + o - (u + o).round(), w + o - (w + o).round());
            let d = ((a * 1.9).powi(2) + (b * 1.9).powi(2)).sqrt();
            (1.0 - d).clamp(0.0, 0.45) / 0.45 * (0.75 - 0.5 * a) // the rear edge of each scale stands up
        };
        let scale = cell(0.0).max(cell(0.5));
        fade * (0.15 * scale * (1.0 - belly) - 0.13 * plate * belly)
    }

    /// The trunk in short pieces, so that every point is compared with a few segments only.
    fn ops(self: &Arc<Self>, cfg: &Cfg) -> Vec<Op> {
        let step = 12;
        let n = self.p.len() - 1;
        (0..n.div_ceil(step))
            .map(|c| {
                let (i0, i1) = (c * step, ((c + 1) * step).min(n));
                let mut lo = V3::splat(1e9);
                let mut hi = V3::splat(-1e9);
                for i in i0..=i1 {
                    lo = lo.min(self.p[i] - V3::splat(self.r[i] + 0.2));
                    hi = hi.max(self.p[i] + V3::splat(self.r[i] + 0.2));
                }
                let (t, cfg) = (self.clone(), *cfg);
                let f = move |p: V3| {
                    let (mut best, mut at) = (f64::INFINITY, (i0, 0.0));
                    for i in i0..i1 {
                        let (d, q) = (t.p[i + 1] - t.p[i], p - t.p[i]);
                        let u = (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
                        let e = q - d * u;
                        if e.dot(e) < best {
                            best = e.dot(e);
                            at = (i, u);
                        }
                    }
                    let (i, u) = at;
                    let mix = |a: &[f64]| a[i] + (a[i + 1] - a[i]) * u;
                    let (r, dist) = (mix(&t.r), best.sqrt());
                    if dist - r > 0.8 {
                        return dist - r;
                    }
                    let axis = (t.p[i + 1] - t.p[i]).unit();
                    let b = t.belly[i] + (t.belly[i + 1] - t.belly[i]) * u;
                    let q = p - t.p[i] - (t.p[i + 1] - t.p[i]) * u;
                    let phi = q.dot(axis.cross(b)).atan2(q.dot(b));
                    dist - r - Trunk::skin(&cfg, mix(&t.s), phi, r)
                };
                add(Func(f, lo, hi), 0.0)
            })
            .collect()
    }
}

/// Smooth curve through the points, its radius running from r0 to r1.
fn taper(p: &[V3], r0: f64, r1: f64) -> Tube {
    let q = spline(p, 6);
    let rs: Vec<f64> = linspace(r0, r1, q.len()).collect();
    Tube::new(&q, &rs, true)
}

/// The head: arrow-shaped, jaws wide open. c: joint with the neck, m: its left, forward, up.
fn head(cfg: &Cfg, c: V3, m: M3, s: f64) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| c + m * (v(x, y, z) * s);
    let e = |x: f64, y: f64, z: f64, a: f64, b: f64, d: f64, tilt: f64| Ellipsoid(p(x, y, z), v(a, b, d) * s, m * rot(tilt, 0.0, 0.0));
    let mut ops = vec![
        add(e(0.0, 0.35, 0.1, 0.98, 1.15, 0.72, 0.0), 0.3),
        add(e(0.0, 1.75, 0.3, 0.74, 1.45, 0.48, 8.0), 0.35), // upper jaw, raised
        add(e(0.0, 2.75, 0.5, 0.52, 0.55, 0.4, 8.0), 0.25),
        add(e(0.0, 1.05, -0.92, 0.7, 1.4, cfg.pick(0.36, 0.42), -34.0), 0.3), // lower jaw
        add(e(0.0, 1.9, -1.5, 0.46, 0.62, cfg.pick(0.3, 0.38), -34.0), 0.2),
    ];
    for x in [-1.0, 1.0] {
        ops.push(add(e(x * 0.68, -0.05, -0.1, 0.5, 0.95, 0.52, 0.0), 0.3)); // venom glands
        ops.push(add(Tube::new(&[p(x * 0.64, 0.95, 0.0), p(x * 0.68, 0.5, -0.4), p(x * 0.54, 1.0, -0.86)], &[0.2 * s, 0.26 * s, 0.2 * s], true), 0.25)); // corner of the mouth
    }
    // the mouth: palate and tongue bed hollowed out
    if !cfg.fdm {
        ops.push(sub(e(0.0, 1.95, -0.2, 0.44, 1.0, 0.22, 8.0), 0.08));
        ops.push(sub(e(0.0, 1.4, -0.78, 0.4, 0.85, 0.18, -34.0), 0.08));
    }
    for x in [-1.0, 1.0] {
        ops.push(add(Sphere(p(x * 0.66, 1.0, 0.5), 0.36 * s), 0.06));
        ops.push(sub(Cuboid(p(x * 1.03, 1.12, 0.52), v(0.13, 0.085, 0.24) * s, 0.02, m), 0.02));
        ops.push(add(taper(&[p(x * 0.62, -0.1, 0.55), p(x * 0.76, 0.6, 0.77), p(x * 0.72, 1.15, 0.78), p(x * 0.46, 1.85, 0.58)], 0.2 * s, 0.17 * s), 0.2)); // brow
        ops.push(sub(Sphere(p(x * 0.3, 3.2, 0.68), 0.12 * s), 0.05)); // nostrils
        ops.push(sub(Sphere(p(x * 0.7, 1.95, 0.4), 0.17 * s), 0.08)); // heat pits
        let fang = [p(x * 0.36, 2.6, 0.26), p(x * 0.38, 2.72, -0.12), p(x * 0.37, 2.68, -0.5), p(x * 0.35, 2.45, -0.85)];
        ops.push(add(taper(&fang, cfg.pick(0.36, 0.56), cfg.pick(0.17, 0.42)), 0.1));
        // one pointed scale swept back from each cheek
        ops.push(add(Cone(p(x * 0.8, -0.45, 0.0), p(x * 1.12, -1.45, 0.12), 0.3 * s, cfg.tip(0.22)), 0.15));
    }
    // forked tongue
    let r = cfg.pick(0.36, 0.55);
    ops.push(add(taper(&[p(0.0, 0.7, -0.6), p(0.0, 1.7, -0.95), p(0.0, 2.6, -0.98), p(0.0, 3.3, -0.72)], r, r), 0.05));
    for x in [-1.0, 1.0] {
        ops.push(add(taper(&[p(0.0, 3.2, -0.76), p(x * 0.16, 3.6, -0.58), p(x * 0.42, 3.95, -0.55)], r, cfg.pick(0.29, 0.52)), 0.05));
    }
    ops
}

/// Thin skin between two ribs: triangles with a rounded thickness.
struct Sheet {
    tris: Vec<[V3; 3]>,
    r: f64,
    lo: V3,
    hi: V3,
}

impl Sheet {
    /// Between the curves a and b, which run outward; the free edge is cut back by `scallop` and the skin sags by `sag`.
    fn new(a: &[V3], b: &[V3], scallop: f64, sag: V3, r: f64) -> Sheet {
        const N: usize = 14;
        const M: usize = 12;
        let on = |c: &[V3], t: f64| {
            let x = t * (c.len() - 1) as f64;
            let i = (x as usize).min(c.len() - 2);
            c[i] + (c[i + 1] - c[i]) * (x - i as f64)
        };
        let g = |i: usize, j: usize| {
            let w = j as f64 / M as f64;
            let arch = 4.0 * w * (1.0 - w);
            let t = i as f64 / N as f64 * (1.0 - scallop * arch.sqrt().min(1.0));
            on(a, t) * (1.0 - w) + on(b, t) * w + sag * (arch * (t * PI * 0.8).sin())
        };
        let mut tris = Vec::new();
        for i in 0..N {
            for j in 0..M {
                let (p, q, s, t) = (g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1));
                tris.extend([[p, q, s], [p, s, t]]);
            }
        }
        tris.retain(|t| (t[1] - t[0]).cross(t[2] - t[0]).len() > 1e-6);
        let (mut lo, mut hi) = (V3::splat(1e9), V3::splat(-1e9));
        for p in tris.iter().flatten() {
            lo = lo.min(*p - V3::splat(r));
            hi = hi.max(*p + V3::splat(r));
        }
        Sheet { tris, r, lo, hi }
    }
}

/// Squared distance from a point to a triangle.
fn tri_dist2(p: V3, t: &[V3; 3]) -> f64 {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let (mut inside, mut best) = (true, f64::INFINITY);
    for i in 0..3 {
        let (a, d) = (t[i], t[(i + 1) % 3] - t[i]);
        let q = p - a;
        inside &= n.cross(d).dot(q) >= 0.0;
        let e = q - d * (q.dot(d) / (d.dot(d) + 1e-12)).clamp(0.0, 1.0);
        best = best.min(e.dot(e));
    }
    if inside { (p - t[0]).dot(n).powi(2) / n.dot(n) } else { best }
}

impl Prim for Sheet {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.tris.iter().map(|t| tri_dist2(p, t)).fold(f64::INFINITY, f64::min).sqrt() - self.r
    }
}

/// One bat wing. sx: side; lift: how much higher its tips stand.
fn wing(cfg: &Cfg, sx: f64, lift: f64) -> Vec<Op> {
    let q = |x: f64, y: f64, z: f64| v(sx * x, y, z + lift * (x / 11.0).powi(2));
    let (shoulder, elbow, wrist) = (q(0.5, 5.2, 19.9), q(3.7, 6.7, 21.7), q(5.0, 5.7, 26.6));
    let r = cfg.pick(0.4, 0.55); // half the thickness of the skin
    let bow = |a: V3, b: V3, out: V3| spline(&[a, a + (b - a) * 0.5 + out, b], 6);
    let fingers = [
        bow(wrist, q(8.0, 3.8, 33.6), v(sx * -0.5, 0.0, 0.7)),
        bow(wrist, q(10.7, 4.7, 29.9), v(0.0, 0.3, 1.0)),
        bow(wrist, q(10.7, 5.3, 23.7), v(sx * 0.5, 0.4, 0.8)),
        bow(wrist, q(8.5, 6.7, 18.2), v(sx * 0.9, 0.4, 0.2)),
    ];
    let strut = bow(elbow, q(4.9, 7.2, 15.8), v(sx * 0.4, 0.4, 0.0));
    let root = bow(shoulder, q(1.0, 4.8, 15.7), v(0.0, 0.4, 0.0));
    let mut ops = Vec::new();
    let sag = v(0.0, 0.9, 0.0);
    for f in fingers.windows(2) {
        ops.push(add(Sheet::new(&f[0], &f[1], 0.22, sag, r), 0.0));
    }
    ops.push(add(Sheet::new(&fingers[3], &strut, 0.2, sag, r), 0.0));
    ops.push(add(Sheet::new(&strut, &root, 0.2, sag, r), 0.0));
    // the leading edge skin between shoulder and wrist
    ops.push(add(Sheet::new(&bow(elbow, shoulder, v(0.0, 0.0, 0.0)), &bow(elbow, wrist, v(0.0, 0.0, 0.0)), 0.55, v(0.0, -0.2, 0.0), r), 0.0));
    let fr = |k: f64| cfg.pick(0.52, 0.62) * k;
    for f in fingers.iter() {
        let rs: Vec<f64> = linspace(1.25, 0.85, f.len()).map(fr).collect();
        ops.push(add(Tube::new(f, &rs, true), 0.12));
        ops.push(add(Sphere(f[f.len() / 2], fr(1.32)), 0.2)); // knuckle
    }
    let rs: Vec<f64> = linspace(1.2, 0.85, strut.len()).map(fr).collect();
    ops.push(add(Tube::new(&strut, &rs, true), 0.12));
    // arm: a fleshy upper arm, a slim forearm, a knobbed elbow and wrist
    ops.push(add(Tube::new(&bow(shoulder, elbow, v(0.0, 0.0, 0.35)), &[1.15, 1.12, 1.08, 1.02, 0.97, 0.92, 0.88, 0.84, 0.82, 0.8, 0.79, 0.78, 0.78], true), 0.3));
    ops.push(add(Cone(elbow, wrist, 0.78, 0.66), 0.2));
    ops.push(add(Sphere(elbow, 0.88), 0.15));
    ops.push(add(Sphere(wrist, 0.86), 0.15));
    // thumb claw
    let w = |x: f64, y: f64, z: f64| wrist + v(sx * x, y, z);
    ops.push(add(Tube::new(&[w(0.0, 0.0, 0.3), w(-0.6, -0.7, 1.5), w(-0.5, -1.7, 1.9)], &[0.55, 0.42, cfg.tip(0.2)], true), 0.12));
    ops
}

/// The signpost: a split, weathered post and an arrow board nailed across it.
fn signpost(cfg: &Cfg) -> Vec<Op> {
    let cfg = *cfg;
    let (x0, y0, r) = POST;
    let grain = Noise3::new(1.0, SEED + 1);
    let post = move |p: V3| {
        let (x, y) = (p[0] - x0, p[1] - y0);
        let a = y.atan2(x);
        let g = grain.at(v(a.cos() * 2.4, a.sin() * 2.4, p[2] * 0.16));
        let side = x.hypot(y) - r - 0.16 * g - 0.09 * (9.0 * a + 2.0 * g).sin();
        let top = 16.9 + cfg.pick(0.6, 0.3) * (2.0 * a).sin() + 0.4 * x; // snapped off
        side.max((p[2] - top) * 0.7)
    };
    let mut ops = vec![add(Func(post, v(x0 - 2.0, y0 - 2.0, -0.5), v(x0 + 2.0, y0 + 2.0, 18.6)), 0.0)];
    // the board: an arrow to its right (the viewer's left), a little askew
    let m = rot(0.0, 5.0, 0.0);
    let c = v(-0.3, y0 - r - 0.5, 9.75);
    let wood = Noise3::new(1.0, SEED + 2);
    let board = move |p: V3| {
        let q = m.inv(p - c);
        let g = wood.at(v(q[0] * 0.22, q[1] * 0.5, q[2] * 1.7));
        let half = if q[0] < -4.2 { (1.75 + (q[0] + 4.2) * 0.72).min(1.75) + 0.35 } else { 1.65 + 0.08 * g };
        let head = if q[0] < -4.2 { (q[2].abs() - half) * 0.81 } else { q[2].abs() - half };
        let end = q[0] - 5.6 - 0.35 * (3.1 * q[2]).sin();
        (q[1].abs() - 0.62 - 0.07 * g).max(head).max(end)
    };
    ops.push(add(Func(board, c - v(7.6, 1.0, 2.9), c + v(6.4, 1.0, 2.9)), 0.05));
    let on = |x: f64, z: f64, y: f64| c + m * v(x, -0.62 + y, z);
    // letters: INN
    let w = cfg.pick(0.2, 0.3);
    for (x, strokes) in [
        (-2.7, vec![((0.0, -0.85), (0.0, 0.85))]),
        (-1.6, vec![((0.0, -0.85), (0.0, 0.85)), ((0.0, 0.85), (1.2, -0.85)), ((1.2, -0.85), (1.2, 0.85))]),
        (0.8, vec![((0.0, -0.85), (0.0, 0.85)), ((0.0, 0.85), (1.2, -0.85)), ((1.2, -0.85), (1.2, 0.85))]),
    ] {
        for (a, b) in strokes {
            ops.push(sub(Cone(on(x + a.0, a.1, 0.0), on(x + b.0, b.1, 0.0), w, w), 0.03));
        }
    }
    for (x, z) in [(3.1, 0.8), (3.1, -0.8), (-4.0, 0.0)] {
        ops.push(add(Ellipsoid(on(x, z, 0.0), v(0.42, 0.28, 0.42), m), 0.03)); // nail heads
    }
    ops.push(sub(Cone(on(4.1, 0.35, -0.05), on(6.2, 0.15, -0.05), 0.12, 0.26), 0.03)); // a split in the end
    ops
}

/// The courier's scroll case with its caps, bands and seal.
fn scroll_case(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = CASE;
    let d = (b - a).unit();
    let l = (b - a).len();
    let m = basis(d, v(0.0, -1.0, 0.0));
    let tube = move |p: V3| {
        let q = m.inv(p - a);
        let r = q[0].hypot(q[1]);
        let t = q[2];
        let cap = if t < 1.0 || t > l - 1.3 { 1.36 } else { 1.1 };
        (r - cap).max(-t - 0.3).max(t - l)
    };
    let e = V3::splat(1.7);
    let mut ops = vec![add(Func(tube, a.min(b) - e, a.max(b) + e), 0.0)];
    ops.push(add(Ring(b - d * 0.15, d, 1.05, 0.3), 0.05));
    ops.push(add(Ellipsoid(b + d * 0.1, v(0.75, 0.75, 0.5), m), 0.1));
    ops.push(add(Sphere(b + d * 0.75, 0.42), 0.08)); // knob
    ops.push(add(Ring(b - d * 1.3, d, 1.22, cfg.r_feature(0.26)), 0.05));
    ops
}

/// What the courier dropped: a feathered hat and a letter.
fn hat(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let cfg = *cfg;
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let brim = move |w: V3| {
        let q = m.inv(w - c);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let up = 0.055 * r * r * (0.35 + 0.65 * (a * 2.0 + 0.6).cos().max(0.0)); // sides turned up
        let z = (q[2] - up).abs() - cfg.pick(0.38, 0.52);
        -smin(-(z * 0.85), -(r - 3.3 - 0.12 * (3.0 * a).sin()), 0.15)
    };
    let e = V3::splat(4.0);
    let mut ops = vec![add(Func(brim, c - e, c + e), 0.0)];
    ops.push(add(Tube::new(&[p(0.0, 0.0, 0.2), p(0.0, 0.05, 1.5)], &[1.75, 1.45], true), 0.25));
    ops.push(sub(Ellipsoid(p(0.0, -0.1, 3.15), v(0.55, 1.35, 0.6), m), 0.3)); // crease
    ops.push(add(Ring(p(0.0, 0.0, 0.62), m.0[2], 1.75, cfg.r_feature(0.28)), 0.05)); // hatband
    // the plume: a flat vane with barbs along a curved quill
    let quill = spline(&[p(1.5, -0.7, 0.8), p(2.2, 0.6, 1.9), p(2.1, 2.3, 2.6), p(1.3, 3.7, 2.4)], 6);
    let n = quill.len();
    let q2 = quill.clone();
    let side = m * v(0.75, 0.0, -0.65).unit();
    let vane = move |w: V3| {
        let mut best = f64::INFINITY;
        for i in 1..n {
            let (a, d) = (q2[i - 1], q2[i] - q2[i - 1]);
            let u = ((w - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let q = w - a - d * u;
            let t = (i as f64 - 1.0 + u) / (n - 1) as f64;
            let t_axis = d.unit();
            let nrm = side.cross(t_axis).unit();
            let (x, z) = (q.dot(side), q.dot(nrm));
            let wide = 0.25 + 0.75 * (PI * t.powf(0.8)).sin().max(0.0);
            let barb = 0.06 * (TAU * (t * 9.0 - x.abs() * 0.7)).sin();
            let along = q.dot(t_axis).abs();
            best = best.min((x.abs() - wide).max(z.abs() - cfg.pick(0.36, 0.5) - barb * cfg.pick(1.0, 0.0)).max(along - 0.05));
        }
        best * 0.8
    };
    let (mut lo, mut hi) = (V3::splat(1e9), V3::splat(-1e9));
    for k in &quill {
        lo = lo.min(*k - V3::splat(1.2));
        hi = hi.max(*k + V3::splat(1.2));
    }
    ops.push(add(Func(vane, lo, hi), 0.05));
    let r = cfg.r_haft(0.45);
    ops.push(add(Tube::new(&quill, &vec![r; n], true), 0.05));
    ops
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    // earth heaped round the foot of the post
    ops.push(add(Ellipsoid(v(POST.0, POST.1, -0.1), v(3.4, 3.2, 1.1), M3::ID), 0.3));
    // stones
    for (x, y, r) in [(2.6, 3.9, 1.25), (-2.9, 3.4, 1.0), (1.2, 5.2, 0.8), (-1.2, -9.6, 0.75), (0.2, -9.3, 0.5), (9.0, 2.8, 0.85), (-9.0, 4.4, 0.95), (-7.9, 5.6, 0.6)] {
        let m = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0));
        ops.push(add(Cuboid(v(x, y, 0.25 * r), v(r, r * 0.8, r * 0.75), 0.45 * r, m), 0.1));
    }
    // grass
    for (x, y, n, l) in [(-2.4, 0.2, 5, 2.9), (3.6, 1.8, 5, 2.7), (-0.6, 4.9, 5, 3.0), (-7.2, 2.2, 6, 2.5), (6.4, 6.4, 6, 2.8), (-4.6, 7.6, 5, 2.4), (9.6, -1.8, 4, 2.0), (3.2, -9.2, 5, 2.0)] {
        for i in 0..n {
            // blade 0 stands in the middle, the others arch away from it
            let a = TAU * (i as f64 + rng.uniform(-0.35, 0.35)) / (n - 1) as f64;
            let o = v(a.cos(), a.sin(), 0.0) * if i == 0 { 0.25 } else { 1.0 };
            let h = l * if i == 0 { 1.1 } else { rng.uniform(0.6, 1.0) };
            let c = v(x, y, 0.0) + o * 0.25;
            let blade = [c - UP * 0.3, c + o * (0.1 * h) + UP * (0.45 * h), c + o * (0.3 * h) + UP * (0.8 * h), c + o * (0.6 * h) + UP * h];
            ops.push(add(taper(&blade, cfg.pick(0.5, 0.65), cfg.pick(0.27, 0.5)), 0.08));
        }
    }
    // the letter: a sheet with a curled corner, lines of writing and a seal
    let m = rot(0.0, 0.0, 24.0);
    let c = v(1.7, -5.9, 0.45);
    let fdm = cfg.fdm;
    let sheet = move |p: V3| {
        let q = m.inv(p - c);
        let curl = 0.16 * ((q[0] + q[1]) - 1.7).max(0.0).powi(2) + 0.07 * ((-q[0] - q[1]) - 1.8).max(0.0).powi(2);
        let line = if !fdm && q[0].abs() < 1.35 && q[1] > -0.9 && q[1] < 1.6 { 0.13 * (0.5 + 0.5 * (TAU * q[1] / 0.75).sin()) } else { 0.0 };
        let top = q[2] - curl - 0.28 + line;
        (top.max(-(q[2] - curl) - 0.6) * 0.8).max(q[0].abs() - 1.8).max(q[1].abs() - 2.2)
    };
    ops.push(add(Func(sheet, c - v(3.2, 3.2, 1.0), c + v(3.2, 3.2, 1.9)), 0.0));
    ops.push(add(Ellipsoid(c + m * v(0.6, -1.45, 0.3), v(0.6, 0.6, 0.3), M3::ID), 0.05));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let trunk = Arc::new(Trunk::new(cfg));
    let n = trunk.p.len() - 1;
    let fwd = v(-0.12, -1.0, -0.12).unit();
    let m = basis(UP - fwd * UP.dot(fwd), fwd); // its left is -x of this frame; the head is symmetric

    let mut ops = signpost(cfg);
    ops.extend(scroll_case(cfg));
    ops.extend(ground(cfg));
    ops.extend(hat(cfg, v(-6.6, -4.4, 0.75), rot(-7.0, -8.0, 25.0)));
    let mut snake = trunk.ops(cfg);
    snake.extend(wing(cfg, 1.0, 0.0));
    snake.extend(wing(cfg, -1.0, -1.6));
    snake.extend(head(cfg, trunk.p[n] + fwd * 0.3, m, 1.72));

    let vox = cfg.vox(cfg.pick(0.11, 0.118));
    let mut all = vec![textured_base(DIAM, Style::Earth, SEED, cfg)?.translate(0.0, 0.0, -h)];
    let mut top: f64 = 0.0;
    for part in [ops, snake] {
        let mut f = Field::from_ops(&part, vox, 0.6);
        f.map(|p, d| d.max(-0.6 - p[2]).max(if p[2] < 3.0 { p[0].hypot(p[1]) - r_top } else { -9.0 }));
        let s = f.to_solid()?;
        top = top.max(s.bounding_box().ok_or("empty part")?.max()[2]);
        all.push(s);
    }
    let mut parts = Manifold::batch_union(&all).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 0.5 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
    }
    let mut built: Built = parts.swap_remove(0).translate(0.0, 0.0, h).into();
    built.info.push(("height", top));
    Ok(built)
}
