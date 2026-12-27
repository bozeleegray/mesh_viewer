//! Kamaitachi, Small, 25 mm base: the sickle-weasel of Japanese folklore, bursting out of its whirlwind with both
//! sickles drawn. In the tale three come together: the first trips the traveller, the second cuts, the third salves the
//! wound so it never bleeds.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::common::{gradient, nearest, smoothstep};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{interp3, resample, stretch, Cells};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 1890;

/// The box round points, m larger on every side.
fn around(pts: &[V3], m: f64) -> (V3, V3) {
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
    (lo - V3::splat(m), hi + V3::splat(m))
}

// ---- fur

/// Overlapping pointed locks of fur, n round the body.
struct Locks {
    n: f64,
    pitch: f64,
    /// Offset and length of each lock, for both layers.
    layers: [(Vec<f64>, Vec<f64>); 2],
}

impl Locks {
    fn new(n: usize, pitch: f64, seed: u64) -> Locks {
        let mut rng = Rng::new(seed);
        let layers = std::array::from_fn(|_| (rng.uniforms(0.0, 1.0, n), rng.uniforms(0.85, 1.2, n)));
        Locks { n: n as f64, pitch, layers }
    }
    /// Height (0..1): s (mm) runs from root to tip.
    fn at(&self, s: f64, phi: f64) -> f64 {
        self.layers.iter().zip([0.0, 1.0]).fold(0.0, |out, ((off, len), fam)| {
            let c = phi * self.n / TAU + 0.5 * fam + 0.22 * (1.1 * s + 2.0 * phi + fam).sin();
            let f = c - c.floor() - 0.5;
            let i = modulo(c.floor(), self.n) as usize;
            let w = modulo(s / (self.pitch * len[i]) + off[i], 1.0);
            let half = 0.62 * (1.0 - w.powf(2.2)).clamp(0.02, 1.0).sqrt();
            let body = (1.0 - (f / half).powi(2)).clamp(0.0, 1.0).powf(0.6);
            let strand = 0.86 + 0.14 * (TAU * f * 2.6).cos();
            f64::max(out, (0.25 + 0.75 * w) * smoothstep(1.0, 0.86, w) * body * strand)
        })
    }
}

/// Round body swept through points and covered in locks. Its frame is carried along the spine without twisting, so it may
/// point any way.
struct Pelt {
    p: Vec<V3>,
    r: Vec<f64>,
    /// Along the spine, to the back and to the side.
    axes: Vec<[V3; 3]>,
    s: Vec<f64>,
    locks: Locks,
    /// Height of the locks at the start and the end.
    amp: (f64, f64),
}

impl Pelt {
    fn new(pts: &[V3], radii: &[f64], n: usize, pitch: f64, amp: (f64, f64), seed: u64) -> Pelt {
        let line = spline(pts, 14);
        let len: f64 = line.windows(2).map(|w| (w[1] - w[0]).len()).sum();
        let (p, u) = resample(&line, ((len / 0.1) as usize).max(10));
        let s: Vec<f64> = u.iter().map(|u| u * len).collect();
        // radii given at even steps of the curve, smoothed with a Hann window
        let at = crate::kits::common::arclen(&line);
        let rs = stretch(radii, line.len());
        let rough: Vec<f64> = s.iter().map(|&s| interp(s, &at, &rs)).collect();
        let window: Vec<f64> = (0..17).map(|i| 0.5 - 0.5 * (TAU * i as f64 / 16.0).cos()).collect();
        let sum: f64 = window.iter().sum();
        let last = rough.len() as i64 - 1;
        let r = (0..=last)
            .map(|i| (0..17).map(|j| window[j as usize] / sum * rough[(i + j - 8).clamp(0, last) as usize]).sum())
            .collect();
        let mut back = v(0.13, 0.61, 0.78);
        let axes = gradient(&p)
            .into_iter()
            .map(|t| {
                let t = t.unit();
                back = (back - t * back.dot(t)).unit();
                [t, back, t.cross(back)]
            })
            .collect();
        Pelt { p, r, axes, s, locks: Locks::new(n, pitch, seed), amp }
    }
}

impl Prim for Pelt {
    fn bbox(&self) -> (V3, V3) {
        around(&self.p, self.r.iter().fold(0.0, |a: f64, &b| a.max(b)) + 0.8)
    }
    fn at(&self, p: V3) -> f64 {
        let (i, d) = nearest(&self.p, p);
        let mut d = d - self.r[i];
        if d.abs() < 0.9 {
            let [t, back, side] = self.axes[i].map(|a| a.dot(p - self.p[i]));
            let s = self.s[i] + t;
            let along = (s / self.s[self.s.len() - 1]).clamp(0.0, 1.0);
            let amp = (self.amp.0 + (self.amp.1 - self.amp.0) * along) * (self.r[i] / 1.1).clamp(0.35, 1.0);
            d -= amp * (self.locks.at(s, side.atan2(back)) - 0.4);
        }
        d * 0.82
    }
}

// ---- sickle, wind

/// Crescent blade from p along the direction d, curling towards q. The back is outside, the edge inside.
fn sickle(cfg: &Cfg, p: V3, d: V3, q: V3, rad: f64, sweep: f64, width: f64) -> impl Prim {
    let d = d.unit();
    let q = (q - d * d.dot(q)).unit();
    let (c, m) = (p + q * (rad - width * 0.5), [-q, d, (-q).cross(d)]);
    let line: Vec<V3> = linspace(-0.1, sweep, 40).map(|a| c + (d * a.sin() - q * a.cos()) * rad).collect();
    let (lo, hi) = around(&line, width + 0.6);
    let tip = cfg.pick(0.3, 0.85);
    let (edge, back) = (cfg.pick(0.32, 0.58), cfg.pick(0.5, 0.7));
    let blade = move |p: V3| {
        let [x, y, z] = m.map(|a| a.dot(p - c));
        let (r, a) = (x.hypot(y), y.atan2(x));
        let t = (a / sweep).clamp(0.0, 1.0);
        let w = tip + (width - tip) * (1.0 - t * t) * (0.72 + 0.28 * (PI * (t * 1.5 + 0.1).min(1.0)).sin());
        let k = ((rad - r) / w).clamp(0.0, 1.0); // 0 at the back, 1 at the edge
        let fuller = 0.1 * (-((k - 0.27) / 0.09).powi(2)).exp();
        let th = back + (edge - back) * smoothstep(0.45, 0.6, k) - fuller;
        let ends = ((a - sweep) * r).max((-0.12 - a) * r);
        let heel = 0.55 * smoothstep(0.3, -0.12, a); // the back runs into the paw
        let e = 0.2; // rounding of the edges
        let q = (r - rad + heel).max(rad - w - r).max(ends) + e;
        let z = z.abs() - th + e;
        (q.max(0.0).hypot(z.max(0.0)) + q.max(z).min(0.0) - e) * 0.9
    };
    Func(blade, lo, hi)
}

/// Column of air twisting up round a bending axis: n lapped sheets whose lips stand off the one beneath.
fn funnel(axis: Vec<V3>, rs: Vec<f64>, n: f64, twist: f64, seed: u64) -> impl Prim {
    let zs: Vec<f64> = axis.iter().map(|p| p[2]).collect();
    let nz = Noise3::new(2.2, seed);
    let m = rs.iter().fold(0.0, |a: f64, &b| a.max(b)) + 1.0;
    let (lo, hi) = around(&axis, 0.0);
    let (z0, z1) = (zs[0], zs[zs.len() - 1]);
    let column = move |p: V3| {
        let q = p - interp3(p[2], &zs, &axis);
        let a = q[1].atan2(q[0]);
        let c = n * (a / TAU) - twist * (p[2] - z0) + 0.16 * nz.at(p);
        let w = modulo(c, 1.0);
        let lap = w.powf(1.8) - smoothstep(0.8, 1.0, w); // rises to a lip, then drops to the next sheet
        let fine = 0.06 * (TAU * c * 4.0).cos();
        let d = q[0].hypot(q[1]) - (interp(p[2], &zs, &rs) + 0.72 * lap + fine - 0.25);
        (d * 0.72).max(p[2] - z1).max(z0 - p[2])
    };
    Func(column, lo - v(m, m, 0.0), hi + v(m, m, 0.4))
}

/// Flat streamer along pts, wide towards `across`, tapering to a point, with a groove down its length.
fn ribbon(pts: &[V3], width: f64, th: f64, across: V3) -> impl Prim {
    let line = spline(pts, 24);
    let ts = linspace(0.0, 1.0, line.len());
    let (mut sheet, mut thick) = (Vec::new(), Vec::new());
    for ((&p, t), u) in line.iter().zip(gradient(&line)).zip(ts) {
        let w = across - t * (t.dot(across) / t.dot(t));
        let w = w / (w.len() + 1e-9);
        let half = width * 0.5 * (PI * (0.22 + 0.78 * u)).sin().clamp(0.0, 1.0).powf(0.7);
        for x in linspace(-1.0, 1.0, 15) {
            sheet.push(p + w * half * x);
            thick.push(th * (0.95 + 0.25 * x * x));
        }
    }
    let (lo, hi) = around(&sheet, 0.7);
    let cells = Cells::new(&sheet, 0.3);
    let at = move |p: V3| {
        let [(i, d)] = cells.nearest_within::<1>(p, 2.0);
        if d < 2.0 {
            d - thick[i]
        } else {
            2.0 - thick[0]
        }
    };
    Func(at, lo, hi)
}

// ---- parts of the weasel

/// Head at c looking along fwd. Returns the height of its ears.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Op>, c: V3, fwd: V3) -> f64 {
    let f = fwd.unit();
    let x = f.cross(UP).unit();
    let x = if x[0] > 0.0 { x } else { -x };
    let m = M3([x, -f, x.cross(-f)]);
    let at = Local { c, r: m, s: 1.0 };
    let l = |a, b, d| at.p(v(a, b, d));
    let bent = |p: [[f64; 3]; 3], r: [f64; 3]| limb(&p.map(|q| at.p(V3(q))), &r, 5);
    // fur that begins behind the face
    let pelt = |prim: Ellipsoid, amp: f64| {
        let locks = Locks::new(13, 1.5, SEED + 9);
        let fur = move |p: V3| {
            let q = m.inv(p - c);
            -amp * (locks.at(q[1] + 6.0, q[0].atan2(q[2])) - 0.3) * smoothstep(-1.6, -0.2, q[1])
        };
        Displace(prim, fur, amp)
    };
    ops.push(add(pelt(at.ball(v(0.0, 0.5, 0.0), v(1.62, 1.95, 1.22)), 0.27), 0.4));
    ops.push(add(bent([[0.0, -0.6, 0.12], [0.0, -1.7, 0.02], [0.0, -2.5, -0.06]], [1.1, 0.84, 0.62]), 0.4)); // muzzle
    ops.push(add(at.ball(v(0.0, -2.98, 0.18), v(0.4, 0.3, 0.3)), 0.06)); // nose
    ops.push(add(bent([[0.0, -0.1, -0.95], [0.0, -1.1, -1.5], [0.0, -2.0, -1.78]], [0.8, 0.6, 0.46]), 0.2)); // dropped jaw
    for s in [-1.0, 1.0] {
        // whisker pads, cheek ruff, brow
        ops.push(add(at.ball(v(s * 0.42, -2.42, -0.12), v(0.46, 0.6, 0.42)), 0.12));
        let ruff = at.ell(v(s * 1.12, 0.4, -0.35), v(0.85, 1.5, 1.05), rot(12.0, 0.0, s * 14.0));
        ops.push(add(pelt(ruff, 0.42), 0.2));
        ops.push(add(bent([[s * 0.35, -1.45, 0.8], [s * 0.95, -0.85, 0.98], [s * 1.4, 0.0, 0.8]], [0.24, 0.34, 0.26]), 0.12));
        // socket, eye, lid
        det.push(sub(at.ball(v(s * 1.25, -1.3, 0.34), v(0.42, 0.62, 0.4)), 0.08));
        det.push(add(at.sphere(v(s * 0.98, -1.12, 0.36), 0.43), 0.02));
        det.push(add(bent([[s * 0.62, -1.62, 0.55], [s * 1.05, -1.3, 0.84], [s * 1.4, -0.7, 0.78]], [0.16, 0.2, 0.18]), 0.05));
        // ear, nostril, canines
        let r = rot(-18.0, s * 24.0, s * 28.0);
        ops.push(add(at.ell(v(s * 1.3, 0.95, 1.2), v(0.8, cfg.pick(0.46, 0.68), 0.86), r), 0.14));
        det.push(sub(at.ell(v(s * 1.36, 0.56, 1.3), v(0.48, 0.34, 0.54), r), 0.06));
        det.push(sub(at.sphere(v(s * 0.19, -3.24, 0.16), 0.12), 0.03));
        let tooth = cfg.pick(0.3, 0.56);
        det.push(add(Cone(l(s * 0.4, -2.55, -0.3), l(s * 0.42, -2.6, -1.12), tooth, tooth * 0.62), 0.04));
        det.push(add(Cone(l(s * 0.3, -2.0, -1.55), l(s * 0.32, -2.1, -0.98), tooth, tooth * 0.7), 0.04));
    }
    det.push(sub(at.ell(v(0.0, -1.75, -0.74), v(0.62, 1.3, 0.34), rot(16.0, 0.0, 0.0)), 0.08)); // mouth
    det.push(add(bent([[0.0, -0.7, -1.0], [0.0, -1.5, -1.12], [0.0, -2.1, -1.3]], [0.36, 0.33, 0.24]), 0.05)); // tongue
    l(0.0, 0.95, 2.0)[2]
}

/// Clawed paw at c pointing along d.
fn paw(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, d: V3, up: V3) {
    let d = d.unit();
    let s = d.cross(up).unit();
    ops.push(add(Ellipsoid(c, v(0.72, 0.82, 0.6), M3([s, d, s.cross(d)])), 0.2));
    for k in [-1.0, 0.0, 1.0] {
        let a = c + s * k * 0.42 + d * 0.5;
        let claw = [a, a + d * 0.5 + s * k * 0.1, a + d * 1.15 - up * 0.3 + s * k * 0.15];
        ops.push(add(limb(&claw, &[0.36, 0.33, cfg.pick(0.3, 0.5)], 3), 0.05));
    }
}

// ---- base

/// Straw hat (kasa) lying on the ground, sliced clean through; the smaller half has slid away.
fn hat(cfg: &Cfg, h: f64, x: f64, y: f64) -> impl Prim {
    let n = v(-0.25, -0.35, 1.0).unit();
    let us = v(0.8, 0.6, 0.0).cross(n).unit();
    let vs = n.cross(us);
    let c = v(x, y, h + 0.5);
    let deep = cfg.pick(1.1, 2.0);
    let shell = move |p: V3, side: f64| {
        let [a, b, w] = [us, vs, n].map(|e| e.dot(p - c));
        let r = a.hypot(b);
        let top = 2.35 - 0.7 * r;
        let weave = 0.08 * (22.0 * b.atan2(a)).cos() - 0.12 * (-((r % 0.95 - 0.47) / 0.12).powi(2)).exp();
        ((w - top - weave) * 0.8).max(r - 3.1).max((top - deep - w) * 0.8).max(side * (a - 1.1))
    };
    let slid = us * 1.05 + vs * 0.6 - n * 0.35;
    Func(move |p: V3| shell(p, 1.0).min(shell(p - slid, -1.0)), c - v(4.4, 4.4, 1.5), c + v(4.4, 4.4, 2.6))
}

/// Earth, with dust drawn in towards the foot of the whirlwind.
fn ground(h: f64, r_top: f64) -> impl Prim {
    let (nz, fine) = (Noise3::new(2.8, SEED + 5), Noise3::new(0.55, SEED + 6));
    let earth = move |p: V3| {
        let (x, y) = (p[0] - 0.4, p[1] - 1.2);
        let r = x.hypot(y);
        let swirl = (3.0 * y.atan2(x) - 1.15 * r).cos() * smoothstep(10.5, 4.0, r);
        let q = v(p[0], p[1], 0.0);
        let top = 0.42 + 0.16 * nz.at(q) + 0.07 * fine.at(q) + 0.2 * swirl;
        (p[2] - h - top * ((r_top - 0.25 - p[0].hypot(p[1])) / 1.1).clamp(0.0, 1.0).powf(0.6)) * 0.75
    };
    Func(earth, v(-r_top, -r_top, h - 0.5), v(r_top, r_top, h + 1.5))
}

fn leaf(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Op>, c: V3, r: M3) {
    let ax = r * v(1.0, 0.0, 0.0);
    ops.push(add(Ellipsoid(c, v(1.2, 0.75, cfg.pick(0.34, 0.52)), r), 0.06));
    ops.push(add(limb(&[c + ax * 0.7, c + ax * 1.5], &[0.32, cfg.pick(0.3, 0.5)], 2), 0.05));
    let up = r * v(0.0, 0.0, cfg.pick(0.36, 0.55));
    det.push(sub(limb(&[c + up - ax * 0.9, c + up * 1.12, c + up + ax * 0.8], &[0.08, 0.1, 0.08], 3), 0.03));
}

fn props(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Op>, h: f64) {
    let mut rng = Rng::new(SEED);
    ops.push(add(hat(cfg, h, -4.7, -5.5), 0.04));
    // salve jar with a cloth tied over its mouth
    let j = v(5.6, -6.6, h);
    ops.push(add(Ellipsoid(j + UP * 1.25, v(1.35, 1.35, 1.15), M3::ID), 0.05));
    ops.push(add(Cone(j + UP * 2.05, j + UP * 2.45, 0.85, 0.82), 0.08));
    ops.push(add(Ellipsoid(j + UP * 2.75, v(1.0, 1.0, 0.42), M3::ID), 0.05));
    let around = |a: f64| v(a.cos(), a.sin(), 0.0);
    for i in 0..9 {
        let e = around(i as f64 * TAU / 9.0);
        ops.push(add(limb(&[j + e * 0.8 + UP * 2.75, j + e * 1.12 + UP * 2.2], &[0.3, 0.3], 2), 0.08));
    }
    for i in 0..24 {
        let on = |i: i32| j + around(f64::from(i) * PI / 12.0) * 1.38 + UP * 1.4;
        det.push(sub(rod(on(i), on(i + 1), 0.1), 0.03));
    }
    // walking staff, cut through at a slant
    let (a, b) = (v(8.6, -2.6, h + 0.75), v(7.4, 5.6, h + 0.75));
    let r = cfg.r_haft(0.5);
    ops.push(add(limb(&[a, (a + b) / 2.0 + v(0.2, 0.0, 0.0), b], &[r, r * 1.1, r * 1.15], 6), 0.04));
    for k in [0.3, 0.62, 0.85] {
        ops.push(add(Sphere(a + (b - a) * k + v(0.12, 0.0, 0.05), r * 1.32), 0.12));
    }
    let m = a + (b - a) * 0.45;
    det.push(sub(Cuboid(m + UP * 0.55, v(1.6, 0.36, 1.0), 0.0, rot(0.0, 0.0, 38.0)), 0.0));
    // grass laid over by the wind, some of it mown off
    for (bx, by, cut) in [
        (-9.0, 1.0, false),
        (-7.6, 5.4, true),
        (-3.4, 8.8, false),
        (2.8, 9.0, true),
        (9.3, 1.6, true),
        (0.6, -9.6, false),
        (-9.4, -2.0, true),
    ] {
        let q = v(bx, by, 0.0).unit();
        let w = UP.cross(q);
        for _ in 0..7 {
            let p = v(bx + rng.normal(0.0, 0.55), by + rng.normal(0.0, 0.55), h + 0.2);
            let z = if cut { rng.uniform(1.0, 1.7) } else { rng.uniform(2.2, 3.4) };
            let tip = cfg.pick(if cut { 0.38 } else { 0.26 }, 0.5);
            let e = p + w * z * rng.uniform(0.45, 0.8) - q * rng.uniform(0.2, 0.8) + UP * z;
            let end = if cut { e } else { e + w * 0.3 * z };
            let blade = [p, (p + e) / 2.0 + UP * 0.12 * z, end];
            ops.push(add(limb(&blade, &[cfg.pick(0.38, 0.5), cfg.pick(0.35, 0.5), tip], 4), 0.04));
        }
    }
    for (x, y, a) in [(2.2, -8.6, 30.0), (-6.4, 8.0, 100.0), (6.6, 7.6, 200.0), (-1.2, -7.4, 160.0)] {
        leaf(cfg, ops, det, v(x, y, h + 0.68), rot(8.0, -9.0, a));
    }
}

/// The whirlwind: the column, and streamers that leave it and end in a rolled curl.
fn wind(cfg: &Cfg, ops: &mut Vec<Op>, h: f64) {
    let axis = [
        [0.4, 1.2, 0.0],
        [0.4, 1.2, 0.7],
        [0.2, 1.2, 2.2],
        [-0.2, 1.4, 4.6],
        [-0.4, 1.5, 7.0],
        [-0.5, 1.4, 8.3],
        [-0.5, 1.4, 9.3],
    ];
    let axis = axis.map(|[x, y, z]| v(x, y, h + z)).to_vec();
    ops.push(add(funnel(axis, vec![5.0, 3.6, 2.3, 2.1, 2.9, 3.3, 1.9], 3.0, 0.46, SEED + 3), 0.1));
    let curl = 1.5;
    // angle, radius and height at both ends
    for (a, r, z) in
        [((-2.7, -0.4), (2.2, 5.6), (1.4, 4.2)), ((-0.4, 2.2), (2.2, 6.0), (2.6, 5.4)), ((1.6, 4.0), (2.2, 6.2), (1.2, 4.0))]
    {
        let to = |(a, b): (f64, f64), t: f64| a + (b - a) * t;
        let mut p: Vec<V3> = linspace(0.0, 1.0, 9)
            .map(|t| {
                let (a, r) = (to(a, t), to(r, t));
                v(0.1 + r * a.cos(), 1.3 + r * a.sin(), h + to(z, t.powf(1.3)))
            })
            .collect();
        let end = p[8];
        let (out, tan) = ((end - v(0.1, 1.3, end[2])).unit(), (end - p[7]).unit());
        let c = end + UP * curl;
        p.extend(linspace(0.5, 4.6, 9).map(|g| {
            let q = curl * (1.0 - 0.13 * g);
            c + tan * q * g.sin() - UP * q * g.cos()
        }));
        ops.push(add(ribbon(&p, 2.5, cfg.pick(0.34, 0.62), out * 0.9 + UP * 0.45), 0.12));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r + 0.1, -r + 0.1, h - 0.7), v(r - 0.1, r - 0.1, h + 23.0), cfg.vox(cfg.pick(0.105, 0.11)));
    let at = |x, y, z| v(x, y, h + z);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    wind(cfg, &mut ops, h);
    let fur = cfg.pick(0.36, 0.24);
    let even = |a: f64| (a, a);
    // nape, shoulders, chest, waist over the whirlwind, hips
    let spine = [
        at(0.1, -3.0, 17.0),
        at(0.5, -2.5, 15.2),
        at(0.7, -2.9, 13.0),
        at(-0.3, -2.4, 10.9),
        at(-1.7, -0.2, 9.8),
        at(-1.2, 2.6, 9.9),
        at(1.0, 4.4, 9.6),
        at(2.9, 4.9, 9.0),
    ];
    let girth = [1.3, 1.55, 1.95, 1.65, 1.5, 1.6, 1.9, 1.5];
    ops.push(add(Pelt::new(&spine, &girth, 13, 2.0, even(fur), SEED), 0.25));
    let tail = [
        at(2.4, 4.9, 9.2),
        at(4.6, 5.6, 9.2),
        at(6.7, 5.3, 11.0),
        at(7.0, 4.6, 13.6),
        at(5.6, 4.6, 16.0),
        at(5.4, 5.6, 18.4),
        at(6.6, 6.2, 20.0),
    ];
    let brush = [1.0, 0.95, 1.35, 1.75, 1.75, 1.2, 0.4];
    ops.push(add(Pelt::new(&tail, &brush, 11, 2.6, (fur, fur * 1.5), SEED + 1), 0.25));
    // arms: right raised to strike, left sweeping out low
    let right = [at(-0.7, -3.2, 14.0), at(-3.4, -3.3, 14.3), at(-5.2, -4.2, 16.9)];
    let left = [at(1.7, -3.4, 13.4), at(4.1, -4.0, 11.9), at(5.4, -5.3, 12.5)];
    for (pts, d, q, rad, sweep) in [
        (right, v(-0.35, -0.25, 1.0), v(0.93, -0.42, 0.2), 4.3, 1.8),
        (left, v(0.85, -0.3, 0.35), v(-0.25, -0.2, -0.95), 3.3, 1.9),
    ] {
        ops.push(add(Pelt::new(&pts, &[1.15, 0.85, 0.72], 8, 1.7, even(fur * 0.75), SEED + 2), 0.3));
        let d = d.unit();
        paw(cfg, &mut ops, pts[2], d, -q.unit());
        ops.push(add(sickle(cfg, pts[2] + d * 0.3, d, q, rad, sweep, 2.2), 0.06));
    }
    // hind legs: one braced on the whirlwind, one kicking out behind
    let braced = [at(1.6, 3.8, 9.2), at(3.6, 1.8, 8.4), at(3.4, 1.9, 5.8), at(2.9, 0.4, 5.2)];
    let kicking = [at(0.6, 4.9, 9.2), at(-1.4, 6.9, 8.2), at(-0.6, 8.3, 6.0), at(-1.6, 9.5, 5.2)];
    for (leg, seed, foot, d, up) in [
        (braced, SEED + 3, at(2.7, -0.1, 5.1), v(-0.25, -1.0, -0.15), v(0.3, 0.0, 1.0)),
        (kicking, SEED + 4, at(-1.9, 9.8, 5.0), v(-0.75, 0.6, -0.5), v(0.0, 0.3, 1.0)),
    ] {
        ops.push(add(Pelt::new(&leg, &[1.45, 1.0, 0.65, 0.55], 9, 1.7, even(fur * 0.75), seed), 0.3));
        paw(cfg, &mut ops, foot, d, up);
    }
    let ruff = [at(0.1, -3.9, 16.4), at(0.5, -4.0, 14.6), at(0.6, -3.9, 12.8), at(0.2, -3.3, 11.4)];
    ops.push(add(Pelt::new(&ruff, &[0.8, 1.25, 1.2, 0.8], 9, 1.7, even(fur * 1.3), SEED + 5), 0.2));
    let head_top = head(cfg, &mut ops, &mut det, at(-0.1, -4.0, 18.0), v(-0.12, -1.0, -0.22)) - h;
    ops.push(add(ground(h, r_top), 0.1));
    props(cfg, &mut ops, &mut det, h);
    ops.extend(det);
    f.apply_ops(&ops);
    // grow thin edges over the minimum feature, then keep the figure on its base
    let grow = cfg.pick(0.03, 0.1);
    f.map(|p, d| (d - grow).max(p[0].hypot(p[1]) - if p[2] < h + 1.0 { r_top - 0.2 } else { r - 0.05 }));
    f.floor(h - 0.5);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(base.union(&f.to_solid()?), &[("head_top", head_top)])
}
