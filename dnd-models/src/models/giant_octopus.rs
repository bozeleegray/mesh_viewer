//! Giant Octopus, Large, 50 mm base: sprawled over a sunken ship's cannon, it feels down the muzzle for its supper and
//! holds up the ball it has already pulled out. The crab it is after sits on top of its head.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, smoothstep, tangents, v, M3, UP, V3};
use crate::kits::common::arclen;
use crate::kits::place::{Disc, Local};
use crate::kits::undead::{spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
const SEED: u64 = 2049;
/// Top of the base.
const H: f64 = 3.6;
/// Ends of the barrel: base ring and muzzle face.
const BREECH: V3 = v(-12.0, 5.2, H + 3.0);
const MUZZLE: V3 = v(12.4, -8.6, H + 6.3);
const BORE: f64 = 1.75;
/// The cannonball it holds up.
const BALL: V3 = v(-12.4, -7.6, H + 18.6);
const BALL_R: f64 = 2.6;

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Outer radius of the barrel, t = 0 at the base ring and 1 at the muzzle face.
fn barrel_r(t: f64) -> f64 {
    let l = (MUZZLE - BREECH).len();
    let body = interp(t, &[0.0, 0.3, 0.32, 0.55, 0.57, 0.88, 0.96, 1.0], &[3.75, 3.5, 3.3, 3.05, 2.85, 2.45, 3.05, 2.85]);
    let ring = |at: f64, w: f64, e: f64| e * (1.0 - (((t - at) * l).abs() / w).powi(4)).max(0.0);
    body + ring(0.02, 0.55, 0.4) + ring(0.31, 0.4, 0.28) + ring(0.56, 0.4, 0.28) + ring(0.85, 0.35, 0.25) + ring(0.985, 0.3, 0.2)
}

/// (position along the barrel 0..1, distance from its axis, direction away from the axis).
fn on_barrel(p: V3) -> (f64, f64, V3) {
    let d = MUZZLE - BREECH;
    let t = (p - BREECH).dot(d) / d.dot(d);
    let q = p - BREECH - d * t;
    (t, q.len(), q * (1.0 / (q.len() + 1e-9)))
}

fn cannon(cfg: &Cfg) -> Vec<Op> {
    let l = (MUZZLE - BREECH).len();
    let w = (MUZZLE - BREECH).unit();
    let rust = Noise3::new(1.1, SEED + 1);
    let turned = move |p: V3| {
        let (t, r, _) = on_barrel(p);
        let e = (r - barrel_r(t.clamp(0.0, 1.0))) * 0.9;
        smax(e, ((t - 1.0) * l).max(-t * l), 0.25) + 0.07 * rust.at(p)
    };
    let e = V3::splat(4.6);
    let mut o = vec![
        add(Func(turned, BREECH.min(MUZZLE) - e, BREECH.max(MUZZLE) + e), 0.0),
        // rounded breech with neck and knob
        add(Ellipsoid(BREECH, v(3.4, 3.4, 2.0), basis(w, UP)), 0.2),
        add(Cone(BREECH - w * 1.5, BREECH - w * 3.0, 1.0, 0.9), 0.3),
        add(Sphere(BREECH - w * 3.7, 1.35), 0.2),
        sub(rod(MUZZLE - w * 7.0, MUZZLE + w * 2.0, BORE), 0.12),
    ];
    // trunnion on the near side, on what is left of the carriage
    let side = UP.cross(w).unit() * -1.0;
    let q = BREECH + (MUZZLE - BREECH) * 0.6;
    o.push(add(Disc::new(q, q + side * 4.6, 1.15, 1.15), 0.1));
    // carriage cheek under the chase: three steps, leaning
    let c = BREECH + (MUZZLE - BREECH) * 0.66;
    let m = basis(UP, w);
    for (y, z, hy, hz) in [(0.0, 1.4, 3.4, 2.4), (-1.0, 3.2, 1.7, 1.6)] {
        let k = Cuboid(v(c[0], c[1], H) + m * v(0.0, y, z - 1.0), v(1.5, hy, hz), 0.15, m);
        let (g, amp) = (Noise3::new(0.55, SEED + 3), cfg.pick(0.13, 0.0)); // wood grain
        let f = move |p: V3| {
            let q = m.inv(p);
            k.at(p) + amp * g.at(v(q[0] * 1.6, q[1] * 0.25, q[2] * 1.6))
        };
        o.push(add(Func(f, v(c[0] - 5.5, c[1] - 5.5, H - 1.5), v(c[0] + 5.5, c[1] + 5.5, H + 5.0)), 0.05));
    }
    o
}

/// One arm: center line, radii and the direction its suckers face at every point.
struct Arm {
    line: Vec<V3>,
    r: Vec<f64>,
    run: Vec<f64>,
    oral: Vec<V3>,
    /// Suckers from this length on.
    from: f64,
    to: f64,
}

impl Arm {
    /// `pts`: from the root on. The line is laid on the sand and round the barrel, except where it is free (`hug` false).
    /// Suckers face `down` where the arm is straight and the inside of the bend where it curls.
    fn new(cfg: &Cfg, pts: &[V3], ra: f64, down: V3, hug: bool, suckers: (f64, f64)) -> Arm {
        let rb = cfg.pick(0.5, 0.62);
        let mut line = spline(pts, 9);
        let total = arclen(&line);
        let len = total[total.len() - 1];
        let r: Vec<f64> = total.iter().map(|s| rb + (ra - rb) * (1.0 - s / len).max(0.0).powf(0.95)).collect();
        for _ in 0..3 {
            for i in 0..line.len() {
                let (t, d, n) = on_barrel(line[i]);
                let keep = barrel_r(t.clamp(0.0, 1.0)) + 0.72 * r[i];
                if hug && t > -0.02 && t < 1.02 && d < keep {
                    line[i] = line[i] + n * (keep - d);
                }
                line[i].0[2] = line[i][2].max(H + 0.35 + 0.7 * r[i]);
            }
            let old = line.clone();
            for i in 1..line.len() - 1 {
                line[i] = old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25;
            }
        }
        let run = arclen(&line);
        let tg = tangents(&line);
        let n = line.len();
        let bend: Vec<V3> = (0..n)
            .map(|i| {
                let (p, q) = (i.saturating_sub(2), (i + 2).min(n - 1));
                (tg[q] - tg[p]) * (1.0 / (run[q] - run[p]).max(1e-6))
            })
            .collect();
        let oral = (0..n).map(|i| (down.unit() * 0.16 + bend[i]).perp(tg[i]).unit()).collect();
        let len = run[n - 1];
        Arm { line, r, run, oral, from: suckers.0 * len, to: suckers.1 * len }
    }

    fn at(&self, s: f64) -> (V3, V3, V3, f64) {
        let i = self.run.partition_point(|&x| x < s).clamp(1, self.line.len() - 1);
        let t = ((s - self.run[i - 1]) / (self.run[i] - self.run[i - 1])).clamp(0.0, 1.0);
        let w = (self.line[i] - self.line[i - 1]).unit();
        let n = self.oral[i - 1].lerp(self.oral[i], t).perp(w).unit();
        (self.line[i - 1].lerp(self.line[i], t), w, n, self.r[i - 1] + (self.r[i] - self.r[i - 1]) * t)
    }

    /// Two rows of cups, staggered, shrinking with the arm.
    fn cups(&self, cfg: &Cfg, f: &mut Field) {
        let mut s = self.from;
        let mut row = 1.0;
        while s < self.to {
            let (q, w, n, r) = self.at(s);
            let c = (0.46 * r).max(cfg.pick(0.34, 0.56));
            let side = w.cross(n).unit();
            let dir = (n + side * (0.62 * row)).unit();
            let p = q + dir * (r * 0.98);
            if p[2] > H + 0.5 {
                f.add(Disc { a: p - dir * 0.5 * c, b: p + dir * 0.42 * c, ra: 0.8 * c, rb: c, ease: 0.3 * c }, 0.06);
                f.sub(Sphere(p + dir * (0.95 * c), c * cfg.pick(0.78, 0.7)), 0.05);
            }
            row = -row;
            s += c * 1.12;
        }
    }
}

/// Pebbled hide: a low dome round each of a set of scattered points, with furrows between them.
fn hide(cell: f64, seed: u64) -> impl Fn(V3) -> f64 + Send + Sync {
    let hash = move |i: i64, j: i64, k: i64, c: u64| {
        let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        x ^= (k as u64).wrapping_mul(0x1656_67B1_9E37_79F9) ^ (seed + 101 * c).wrapping_mul(0x27D4_EB2F_1656_67C5);
        x = (x ^ (x >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 29)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((x ^ (x >> 32)) >> 11) as f64 / (1u64 << 53) as f64
    };
    move |p| {
        let q = p * (1.0 / cell);
        let b = [q[0].floor() as i64, q[1].floor() as i64, q[2].floor() as i64];
        let (mut d1, mut d2) = (9.0f64, 9.0f64);
        for i in b[0] - 1..=b[0] + 1 {
            for j in b[1] - 1..=b[1] + 1 {
                for k in b[2] - 1..=b[2] + 1 {
                    let at = |a: i64, c: u64| a as f64 + 0.15 + 0.7 * hash(i, j, k, c);
                    let d = (q - v(at(i, 0), at(j, 1), at(k, 2))).len();
                    if d < d1 {
                        (d1, d2) = (d, d1);
                    } else {
                        d2 = d2.min(d);
                    }
                }
            }
        }
        // -1 on a dome, up to +1 in a furrow
        1.0 - 1.5 * smoothstep(-0.12, 0.5, d2 - d1) - 0.9 * (0.55 - d1).max(0.0)
    }
}

/// The head's frame: the face looks along -y, a little down at the muzzle.
fn head() -> Local {
    Local::new(a(0.6, -1.6, 13.6), rot(0.0, 0.0, 12.0) * rot(8.0, 0.0, 0.0), 1.0)
}
const EYE: V3 = v(3.7, -3.1, 1.2);
/// The mantle: center, radii, rotation.
fn mantle() -> (V3, V3, M3) {
    (a(-0.2, 4.6, 19.6), v(6.9, 6.7, 9.0), rot(-33.0, 0.0, 0.0) * rot(0.0, -7.0, 0.0))
}

fn body() -> Vec<Op> {
    let k = head();
    let (c, r, m) = mantle();
    vec![
        add(Ellipsoid(c, r, m), 0.0),
        add(Ellipsoid(c + m * v(0.0, 1.6, 3.6), v(6.5, 6.6, 5.6), m), 1.5), // full, sagging end
        add(k.ell([0.0, 0.3, 0.2], [4.8, 4.8, 4.8]), 3.2),
        add(k.ell([0.0, 0.6, -4.2], [6.2, 5.6, 2.8]), 2.4), // crown of the arms
        add(k.ell_r([3.4, -2.2, 0.9], [2.5, 2.7, 2.7], rot(0.0, 0.0, 30.0)), 1.1),
        add(k.ell_r([-3.4, -2.2, 0.9], [2.5, 2.7, 2.7], rot(0.0, 0.0, -30.0)), 1.1),
    ]
}

fn arms(cfg: &Cfg) -> Vec<Arm> {
    let root = |deg: f64| {
        let (y, x) = f64::to_radians(deg).sin_cos();
        [a(0.6 + 2.6 * x, -1.0 + 2.6 * y, 9.6), a(0.6 + 5.4 * x, -1.0 + 5.2 * y, 8.9)]
    };
    let make = |deg: f64, pts: &[V3], ra: f64, down: V3, hug: bool, s: (f64, f64)| {
        let mut p = root(deg).to_vec();
        p.extend(pts);
        Arm::new(cfg, &p, ra, down, hug, s)
    };
    let w = (MUZZLE - BREECH).unit();
    let mut out = Vec::new();
    // down the muzzle
    out.push(make(-22.0, &[a(9.6, -4.6, 11.4), a(13.6, -7.8, 13.4), a(17.4, -11.4, 12.6), a(18.6, -12.9, 9.4), a(16.4, -11.1, 7.0), MUZZLE + w * 0.4, MUZZLE - w * 5.5], 2.2, v(0.0, -0.4, -1.0), false, (0.18, 0.86)));
    // round the ball it holds up
    let mut p = vec![a(-7.0, -4.2, 10.0), a(-11.4, -6.4, 10.4), a(-15.4, -7.6, 13.6)];
    p.extend(linspace(0.0, 1.0, 13).map(|u| {
        let t = PI * 1.02 - TAU * 1.08 * u;
        BALL + v(t.cos(), 0.0, t.sin()) * (BALL_R + 0.8 - 0.45 * u) + v(0.0, 0.7 - 2.2 * u, 0.0)
    }));
    out.push(make(-160.0, &p, 2.2, v(0.3, -1.0, 0.2), false, (0.16, 0.97)));
    // two over the barrel to the sand in front
    out.push(make(-112.0, &[a(-3.4, -8.4, 6.0), a(-5.6, -12.0, 2.4), a(-6.8, -15.6, 1.2), a(-5.4, -19.0, 1.1), a(-2.0, -20.0, 1.1), a(0.4, -18.2, 1.1), a(0.0, -15.8, 1.2), a(-2.0, -15.4, 1.4), a(-2.6, -16.8, 1.5)], 2.2, v(0.8, -0.5, 0.2), true, (0.2, 0.98)));
    out.push(make(-68.0, &[a(3.6, -8.6, 6.4), a(5.0, -11.6, 3.0), a(7.4, -15.0, 1.3), a(10.8, -17.0, 1.1), a(14.0, -16.8, 1.6), a(16.0, -15.4, 3.4), a(15.6, -14.6, 5.2), a(13.9, -14.8, 5.2), a(13.6, -15.4, 3.9)], 2.2, v(-0.3, -1.0, 0.3), true, (0.2, 0.98)));
    // over the breech
    out.push(make(172.0, &[a(-7.6, -0.6, 8.6), a(-10.4, -1.2, 6.0), a(-13.0, -3.0, 2.4), a(-16.6, -5.0, 1.2), a(-19.8, -3.6, 1.1), a(-20.4, -0.4, 1.1), a(-18.2, 1.0, 1.2), a(-16.6, -0.6, 1.4), a(-17.6, -1.8, 1.6)], 2.2, v(-0.2, -1.0, 0.1), true, (0.22, 0.98)));
    // round the chase
    let m = basis(w, UP);
    let mut p = Vec::new();
    p.extend(linspace(0.0, 1.0, 14).map(|u| {
        let t = 2.3 - TAU * 1.62 * u;
        let s = 0.67 + 0.22 * u;
        BREECH + (MUZZLE - BREECH) * s + (m.0[0] * -t.cos() + m.0[1] * t.sin()) * (barrel_r(s) + 1.0 + 1.6 * (1.0 - 5.0 * u).max(0.0))
    }));
    out.push(make(15.0, &p, 2.0, v(0.0, 0.0, -1.0), true, (2.0, 2.0)));
    // behind, to the sand
    out.push(make(48.0, &[a(7.4, 5.4, 6.6), a(10.6, 8.6, 2.6), a(14.2, 11.0, 1.2), a(18.0, 10.0, 1.1), a(19.6, 6.6, 1.1), a(17.8, 4.2, 1.1), a(15.6, 5.2, 1.3), a(16.0, 6.9, 1.5)], 2.2, v(0.6, -0.8, 0.3), true, (0.2, 0.98)));
    // up behind the mantle, to feel for whatever is walking about up there
    out.push(make(140.0, &[a(-6.4, 5.4, 8.6), a(-10.0, 8.0, 10.0), a(-12.0, 9.0, 15.0), a(-11.6, 8.8, 21.0), a(-9.4, 8.6, 26.4), a(-6.8, 8.4, 29.2), a(-4.6, 8.0, 29.6), a(-3.4, 7.6, 28.8)], 2.2, v(1.0, -0.6, 0.0), false, (0.2, 0.9)));
    out
}

/// Skin between neighboring arms.
fn web(arms: &[Arm], o: &mut Vec<Op>) {
    // round the ring of roots, in order
    let ring = [0usize, 5, 6, 7, 4, 1, 2, 3];
    for i in 0..ring.len() {
        let (p, q) = (&arms[ring[i]], &arms[ring[(i + 1) % ring.len()]]);
        for s in [3.0, 4.6, 6.2] {
            let (a, b) = (p.at(s).0, q.at(s).0);
            if (a - b).len() < 9.0 {
                let mid = (a + b) * 0.5;
                let mid = mid + (head().p(0.0, 0.0, -4.0) - mid) * (0.05 * s);
                o.push(add(Tube::new(&[a, mid, b], &[1.0, 0.75, 1.0], false), 1.0));
            }
        }
    }
}

/// Eyes, siphon, the ridge round the mantle opening, horns and warts.
fn features(cfg: &Cfg, f: &mut Field) {
    let k = head();
    for s in [-1.0, 1.0] {
        let e = v(s * EYE[0], EYE[1], EYE[2]);
        let c = k.at(e);
        let look = k.dir(s * 0.5, -1.0, 0.02).unit();
        let m = basis(look, k.dir(0.0, 0.0, 1.0)); // columns: across, up, out
        f.sub(Sphere(c + look * 1.0, 1.75), 0.3);
        f.add(Sphere(c, 2.15), 0.03);
        // slit pupil: a bar with rounded ends, sunk into the bulb
        let slit = Cuboid(c + look * 2.15, v(1.4, 0.5, 1.0), 0.45, m);
        f.sub(slit, 0.05);
        // lids: a heavy upper one, slanting to the middle, and a thin lower one
        let arc = |t0: f64, t1: f64, r: f64, out: f64| -> Vec<V3> {
            linspace(t0, t1, 13).map(|t: f64| c + m * v(r * t.cos(), r * t.sin(), out)).collect()
        };
        let tilt = -0.2 * s;
        f.add(taper(&arc(tilt - 0.1, PI + tilt + 0.1, 2.1, 0.75), 0.45, 0.45), 0.12);
        f.add(taper(&arc(tilt - 0.3, PI + tilt + 0.3, 2.5, 0.4), 0.55, 0.55), 0.3);
        f.add(taper(&arc(PI - 0.2, TAU + 0.2, 2.0, 0.8), cfg.pick(0.34, 0.45), cfg.pick(0.34, 0.45)), 0.12);
        f.add(taper(&arc(PI - 0.2, TAU + 0.2, 2.6, 0.1), 0.42, 0.42), 0.25);
        // horn over the eye, with two small ones behind it
        for (x, y, z, ln, r) in [(0.1, 0.2, 2.6, 2.6, 0.95), (0.9, 1.5, 2.6, 1.4, 0.75), (-0.9, 1.0, 2.9, 1.2, 0.7)] {
            let q = k.at(e + v(s * x, y, z - 1.0));
            let d = k.dir(s * (0.25 + 0.3 * x), 0.25, 1.0).unit();
            f.add(taper(&spline(&[q, q + d * (0.5 * ln + 0.6), q + d * (ln + 0.8) + k.dir(-s * 0.35, 0.3, 0.0)], 5), r, cfg.pick(0.3, 0.5)), 0.4);
        }
    }
    // siphon on its right side, blowing
    let (q0, q1) = (k.p(-4.4, 1.6, -1.2), k.p(-8.0, 0.4, -0.4));
    let d = (q1 - q0).unit();
    f.add(Cone(q0, q1, 1.7, 1.15), 0.7);
    f.add(Ring(q1 + d * 0.7, d, 0.95, 0.42), 0.15);
    f.sub(Cone(q1 - d * 0.6, q1 + d * 1.8, 0.45, 0.85), 0.08);
    // edge of the mantle: a fold round the back of the head
    let (c, _, _) = mantle();
    let base = k.p(0.0, 2.4, 2.2);
    let ax = (c - base).unit();
    let m = basis(ax, v(0.0, -1.0, 0.0));
    let mut fold: Vec<V3> = Vec::new();
    for t in linspace(1.6, TAU - 1.6, 36) {
        let d = m.0[1] * t.cos() + m.0[0] * t.sin() - ax * 0.12;
        if let Some(p) = f.surface_point(base, d, 7.5) {
            if fold.last().is_none_or(|q| (*q - p).len() < 2.0) {
                fold.push(p - d.unit() * 0.1);
            }
        }
    }
    if fold.len() > 2 {
        f.add(Tube::new(&fold, &vec![0.62; fold.len()], false), 0.5);
    }
    // warts on the mantle
    let mut rng = Rng::new(SEED + 9);
    let (c, _, m) = mantle();
    for _ in 0..cfg.choose(46, 26) {
        let (t, z) = (rng.uniform(0.0, TAU), rng.uniform(-0.45, 0.95));
        let d = m * v(t.cos() * (1.0f64 - z * z).sqrt(), t.sin() * (1.0f64 - z * z).sqrt(), z);
        let r = rng.uniform(0.6, 1.05);
        if let Some(p) = f.surface_point(c, d, 14.0) {
            if (p - k.c).len() > 6.2 && (p - c).len() < 10.8 {
                let n = f.normal(p);
                f.add(Cone(p - n * 0.4, p + n * (0.75 * r), r, cfg.pick(0.32, 0.5) * r.max(1.0)), 0.35);
            }
        }
    }
}

/// The crab, claws up, its feet dug into the mantle.
fn crab(cfg: &Cfg, l: &Local, beast: &Field) -> Vec<Op> {
    let r = cfg.pick(0.42, 0.55);
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [2.7, 2.0, 1.1]), 0.0), add(l.ell([0.0, 0.25, 0.45], [2.1, 1.5, 1.0]), 0.3)];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.7, -1.5, 0.4], [s * 0.85, -1.95, 1.65], cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.5)), 0.08));
        o.push(add(l.sphere([s * 0.86, -1.98, 1.8], cfg.pick(0.46, 0.58)), 0.03));
        for (y, x1, y1) in [(-0.6, 4.2, -1.3), (0.2, 4.5, 0.4), (0.95, 4.0, 2.0)] {
            let knee = [s * 3.2, (y + y1) * 0.5, 0.75];
            let (c, foot) = (mantle().0, l.p(s * x1, y1, -1.6));
            let foot = beast.surface_point(c, foot - c, 11.0).map_or(foot, |q| q - (q - c).unit() * 0.35);
            let foot = l.local(foot).0;
            o.push(add(l.vine(&[[s * 2.0, y, -0.1], knee, foot], &[r * 1.15, r * 1.1, r * 0.9]), 0.1));
        }
        // spines on the edge of the shell
        for i in 0..3 {
            let t = 0.25 + 0.38 * f64::from(i);
            o.push(add(l.cone([s * 2.4 * t.cos(), -1.75 * t.sin(), 0.1], [s * 3.05 * t.cos(), -2.3 * t.sin(), 0.25], 0.42, cfg.pick(0.24, 0.5)), 0.08));
        }
        // raised claw: arm, palm, two fingers apart
        let (e, w) = (v(s * 3.7, -1.9, 0.9), v(s * 3.5, -2.1, 2.5));
        o.push(add(l.vine(&[[s * 1.9, -1.2, 0.0], e.0, w.0], &[0.55, 0.62, 0.55]), 0.1));
        let big = if s > 0.0 { 1.35 } else { 1.1 };
        let p = |x: f64, z: f64| [w[0] - s * x * big, w[1] - 0.1, w[2] + z * big];
        o.push(add(l.ell_r(p(0.05, 0.85), [0.95 * big, 0.72 * big, 1.05 * big], rot(0.0, -s * 10.0, 0.0)), 0.15));
        o.push(add(l.vine(&[p(-0.5, 1.3), p(-0.75, 2.2), p(-0.2, 3.1)], &[0.5 * big, 0.46 * big, cfg.pick(0.26, 0.5)]), 0.08));
        o.push(add(l.vine(&[p(0.55, 1.3), p(1.0, 2.0), p(0.75, 2.8)], &[0.42 * big, 0.4 * big, cfg.pick(0.26, 0.5)]), 0.08));
    }
    if !cfg.fdm {
        for (x, y) in [(-0.8, -0.1), (0.8, -0.1), (0.0, 0.6), (-1.35, 0.7), (1.35, 0.7), (0.0, -0.8)] {
            o.push(add(l.sphere([x, y, 1.4 - 0.13 * (x * x + y * y)], 0.27), 0.08));
        }
    }
    // mouth: a short groove
    o.push(sub(l.vine(&[[-0.55, -2.0, 0.05], [0.0, -2.1, -0.08], [0.55, -2.0, 0.05]], &[cfg.pick(0.16, 0.2)]), 0.03));
    o
}

fn sand(x: f64, y: f64) -> f64 {
    let bend = 1.5 * (0.17 * x + 0.6).sin() + 0.7 * (0.41 * x + 0.1 * y).sin() + 0.35 * (0.83 * x - 0.3 * y).sin();
    // crests narrower than troughs; every third or so fades out for a stretch
    let crest = 0.5 + 0.5 * (TAU * (y + 0.25 * x + bend) / 2.7).sin();
    let ripple = crest.powf(1.5) * (0.75 + 0.35 * (0.31 * x - 0.47 * y).sin());
    let heap = |cx: f64, cy: f64, r: f64, e: f64| e * (-((x - cx).powi(2) + (y - cy).powi(2)) / (r * r)).exp();
    0.34 + 0.5 * ripple + heap(-13.0, 5.5, 5.5, 2.0) + heap(7.0, -4.0, 4.5, 0.9) + heap(3.0, 15.0, 5.0, 0.8)
}

/// Sea floor: rippled sand, shot, a truck of the carriage, starfish, shell, kelp and barnacles.
fn floor(cfg: &Cfg, r_top: f64) -> Vec<Op> {
    let mut o = vec![add(
        Func(
            move |p: V3| {
                let e = r_top - 0.25 - p[0].hypot(p[1]);
                let top = H - 0.3 + (sand(p[0], p[1]) + 0.3) * smoothstep(0.0, 1.6, e);
                ((p[2] - top) * 0.8).max(-e)
            },
            v(-r_top, -r_top, H - 0.6),
            v(r_top, r_top, H + 3.5),
        ),
        0.0,
    )];
    // shot it has dropped behind it
    for (x, y, z) in [(4.6, 14.4, 1.7), (8.6, 15.6, 1.4), (6.0, 18.4, 1.3), (6.4, 16.0, 4.4)] {
        o.push(add(Sphere(a(x, y, z), BALL_R), 0.15));
    }
    // wooden truck, half sunk, leaning on the breech
    let (c, w) = (a(-14.6, 12.8, 2.4), v(0.55, -0.75, 0.55).unit());
    let m = basis(w, UP);
    o.push(add(Disc { a: c - w * 0.95, b: c + w * 0.95, ra: 3.7, rb: 3.7, ease: 0.25 }, 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(Ring(c + w * (0.95 * s), w, 3.2, cfg.pick(0.32, 0.4)), 0.05));
        o.push(sub(rod(c + w * (0.75 * s), c + w * (2.0 * s), 0.95), 0.05));
        for i in 0..cfg.choose(6, 0) {
            let x = -2.5 + f64::from(i);
            o.push(sub(rod(c + m * v(x, -3.4, 1.02 * s), c + m * v(x + 0.15, 3.4, 1.02 * s), 0.14), 0.03));
        }
    }
    // starfish climbing on the sand in front
    let c = a(-14.4, -13.0, 1.15);
    for i in 0..5 {
        let t = 0.4 + TAU * f64::from(i) / 5.0;
        let d = v(t.cos(), t.sin(), 0.0);
        let s = v(-t.sin(), t.cos(), 0.0);
        let line = spline(&[c, c + d * 1.7 + UP * 0.05, c + d * 3.3 + s * 0.6 - UP * 0.25], 5);
        o.push(add(taper(&line, 1.05, cfg.pick(0.42, 0.55)), 0.35));
        for j in 1..cfg.choose(6, 1) {
            let q = line[(j as usize * 2).min(line.len() - 1)];
            o.push(add(Sphere(q + UP * (0.98 - 0.115 * f64::from(j)), 0.24), 0.05));
        }
    }
    // scallop
    let (c, m) = (a(8.0, -20.6, 1.1), rot(38.0, 8.0, 12.0));
    let ribs = cfg.pick(0.16, 0.12);
    let fan = move |p: V3| {
        let q = m.inv(p - c);
        let t = q[0].atan2(q[1] + 2.0);
        let e = Ellipsoid(V3::default(), v(2.2, 1.9, 0.85), M3::ID).at(q);
        e - ribs * (t * 13.0).cos() * smoothstep(0.4, 1.4, q[0].hypot(q[1] + 2.0))
    };
    o.push(add(Func(fan, c - V3::splat(2.8), c + V3::splat(2.8)), 0.08));
    // kelp behind: broad wavy ribbons
    for (x, y, ht, lean, ph) in [(-3.6, 17.6, 15.0, -2.0, 0.0), (-6.6, 18.6, 11.0, -1.0, 1.7), (-1.2, 19.4, 9.0, 1.6, 3.0), (18.4, 13.4, 9.0, 1.0, 1.0), (20.4, 10.8, 6.5, 0.6, 2.4)] {
        let n = 26;
        let pts: Vec<V3> = linspace(0.0, 1.0, n).map(|u| a(x + lean * u * u + 1.1 * (5.0 * u + ph).sin() * u, y + 0.7 * (4.0 * u + 2.0 * ph).cos() * u, ht * u)).collect();
        let t = cfg.pick(0.42, 0.55);
        for i in 1..n {
            let u = i as f64 / (n - 1) as f64;
            let wd = 1.35 * (PI * (0.12 + 0.83 * u)).sin().powf(0.6) * (1.0 + 0.18 * (17.0 * u + ph).sin());
            let d = (pts[i] - pts[i - 1]).unit();
            let m = basis(d, v((3.0 * u + ph).sin() * 0.5, -1.0, 0.0));
            o.push(add(Ellipsoid((pts[i] + pts[i - 1]) * 0.5, v(wd.max(t), t, 0.75 * ht / n as f64 + 0.5), m), 0.12));
        }
        o.push(add(Sphere(a(x, y, 0.3), 1.0), 0.5));
    }
    // stones
    let mut rng = Rng::new(SEED + 3);
    for (x, y, r) in [(20.6, -6.0, 1.3), (19.2, -8.0, 0.8), (-20.6, 8.4, 1.2), (-9.4, -19.8, 1.0), (-19.6, -9.6, 0.8), (12.6, 19.0, 1.1), (21.4, 3.0, 0.8)] {
        o.push(add(Ellipsoid(a(x, y, 0.3), v(r, r * 0.8, r * 0.7), rot(rng.uniform(-15.0, 15.0), 0.0, rng.uniform(0.0, 180.0))), 0.2));
    }
    o
}

/// Barnacles on the iron: cones with a hollow top.
fn barnacles(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(SEED + 4);
    let w = (MUZZLE - BREECH).unit();
    let m = basis(w, UP);
    for (t0, ang, n) in [(0.12, -1.9, 6), (0.44, -2.2, 6), (0.93, -2.3, 5), (0.2, 1.2, 6), (0.75, 1.6, 5), (0.5, 1.5, 4)] {
        for _ in 0..cfg.choose(n, n / 2) {
            let t = t0 + rng.uniform(-0.07, 0.07);
            let b: f64 = ang + rng.uniform(-0.5, 0.5);
            let d = m.0[1] * b.cos() - m.0[0] * b.sin();
            let r = rng.uniform(cfg.pick(0.5, 0.75), 0.95);
            let p = BREECH + (MUZZLE - BREECH) * t + d * (barrel_r(t) - 0.15);
            f.add(Disc { a: p - d * 0.2, b: p + d * (0.95 * r), ra: r, rb: 0.6 * r, ease: 0.1 }, 0.1);
            f.sub(Sphere(p + d * (1.1 * r), 0.38 * r), 0.04);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let vox = cfg.vox(0.15);
    let (lo, hi) = (v(-24.6, -24.6, H - 0.7), v(24.6, 24.6, H + 40.0));

    let mut scene = Field::new(lo, hi, vox);
    let mut o = floor(cfg, r_top);
    let cannon = cannon(cfg);
    scene.apply_ops(&o);
    let mut iron = Field::new(lo, v(24.6, 24.6, H + 14.0), vox);
    iron.apply_ops(&cannon);
    barnacles(cfg, &mut iron);
    scene.map(|p, d| if p[2] < H + 13.8 { d.min(iron.sample(p)) } else { d });
    drop(iron);
    o.clear();

    // the octopus on its own grid, so that skin does not melt into iron
    let arms = arms(cfg);
    let mut beast = Field::new(lo, hi, vox);
    let mut o = body();
    web(&arms, &mut o);
    for t in &arms {
        let n = t.run.partition_point(|&s| s < 7.0);
        o.push(add(Tube::new(&t.line[..=n], &t.r[..=n], true), 1.3));
        o.push(add(Tube::new(&t.line[n..], &t.r[n..], true), 0.05));
    }
    beast.apply_ops(&o);
    let (skin, fine) = (hide(1.75, SEED), hide(1.05, SEED + 1));
    let k = head();
    let deep = cfg.pick(0.15, 0.17);
    beast.ripple(1.2, |p| {
        let face = smoothstep(3.2, 5.0, (p - k.p(EYE[0], EYE[1], EYE[2])).len().min((p - k.p(-EYE[0], EYE[1], EYE[2])).len()));
        let up = smoothstep(9.0, 13.0, p[2] - H) * smoothstep(12.0, 9.0, p[0].abs());
        let arm = if cfg.fdm { 0.0 } else { 0.07 * (1.0 - up) * fine(p) };
        deep * up * (0.25 + 0.75 * face) * skin(p) + arm
    });
    features(cfg, &mut beast);
    for t in &arms {
        t.cups(cfg, &mut beast);
    }
    // the ball in its coil
    beast.map(|p, d| d.min((p - BALL).len() - BALL_R));
    // the crab on the crown
    let (c, _, _) = mantle();
    let top = beast.surface_point(c + v(0.6, 0.6, 0.0), UP, 16.0).ok_or("no crown")?;
    let l = Local::new(top + UP * 0.9, rot(24.0, 0.0, 10.0), 1.15);
    let mut shell = Field::new(top - V3::splat(7.5), top + V3::splat(9.5), vox);
    shell.apply_ops(&crab(cfg, &l, &beast));
    let edge = top + V3::splat(9.3);
    beast.map(|p, d| if (0..3).all(|i| p[i] < edge[i] && p[i] > top[i] - 7.4) { d.min(shell.sample(p)) } else { d });

    scene.d.iter_mut().zip(&beast.d).for_each(|(s, b)| *s = s.min(*b));
    drop(beast);
    scene.map(|p, d| {
        let low = if p[2] < H + 0.45 { p[0].hypot(p[1]) - (r_top - 0.2) } else { f64::NEG_INFINITY };
        d.max(H - 0.6 - p[2]).max(low)
    });
    scene.fill_voids();
    let solid = textured_base(DIAM, Style::Rocky, SEED, cfg)?.union(&scene.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", top[2] - H)] })
}
