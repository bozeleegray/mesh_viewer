//! Shapes shared by the elementals (`detailed/elemental.py`): fluted columns, flames, boulders, crystals, cracks in the ground.
use crate::geom::{frame, linspace, v, M3, UP, V3};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// Fluted solid from z0 to z1 whose radius and axis depend on the height: `lobes` flutes of the relative depth
/// `amp(angle, z)`, turned by `twist` radians per mm, with noise of `namp` mm. `rmax`: largest distance from the z axis.
pub struct Vortex<R, A, D, N> {
    pub z: (f64, f64),
    pub radius: R,
    pub axis: A,
    pub lobes: f64,
    pub amp: D,
    pub twist: f64,
    pub noise: N,
    pub namp: f64,
    pub rmax: f64,
    /// Below 1, because the slope of the flutes and of the profile makes the value more than the distance.
    pub lip: f64,
}

impl<R, A, D, N> Prim for Vortex<R, A, D, N>
where
    R: Fn(f64) -> f64 + Send + Sync,
    A: Fn(f64) -> (f64, f64) + Send + Sync,
    D: Fn(f64, f64) -> f64 + Send + Sync,
    N: Fn(V3) -> f64 + Send + Sync,
{
    fn bbox(&self) -> (V3, V3) {
        let r = self.rmax + self.namp;
        (v(-r, -r, self.z.0 - self.namp), v(r, r, self.z.1 + self.namp))
    }
    fn at(&self, p: V3) -> f64 {
        let z = p[2];
        let (cx, cy) = (self.axis)(z);
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let th = dy.atan2(dx);
        let r = (self.radius)(z) * (1.0 + (self.amp)(th, z) * (self.lobes * (th - self.twist * z)).sin());
        let d = (dx.hypot(dy) - r) * self.lip;
        d.max(z - self.z.1).max(self.z.0 - z) + self.namp * (self.noise)(p)
    }
}

/// Points along a uniform Catmull-Rom spline, n per section, with the end points repeated.
pub fn catmull(pts: &[V3], n: usize) -> Vec<V3> {
    let at = |i: usize| pts[i.saturating_sub(1).min(pts.len() - 1)];
    let mut out = Vec::new();
    for i in 1..pts.len() {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for j in 0..n {
            let t = j as f64 / n as f64;
            let (b, c) = (p2 - p0, p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3);
            out.push((p1 * 2.0 + b * t + c * (t * t) + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * (t * t * t)) * 0.5);
        }
    }
    out.push(pts[pts.len() - 1]);
    out
}

/// Tube along the curve through pts, its radius from r0 to r1 as (1 - t) to the power `ease`.
pub fn tube_ops(pts: &[V3], r0: f64, r1: f64, n: usize, k: f64, ease: f64) -> Vec<Op> {
    let c = catmull(pts, n);
    let m = c.len() - 1;
    let r = |i: usize| r1 + (r0 - r1) * (1.0 - i as f64 / m as f64).powf(ease);
    (0..m).map(|i| add(Cone(c[i], c[i + 1], r(i), r(i + 1)), k)).collect()
}

/// The displacement of a cragged rock.
pub fn crag(seed: u64, cell: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let n = Noise3::new(cell, seed);
    move |p| 0.55 * n.at(p) - 0.25 * n.at(p * 1.8).abs()
}

/// A cragged boulder.
pub fn rock(c: V3, radii: V3, r: M3, seed: u64, amp: f64, cell: f64) -> impl Prim + 'static {
    Displace(Ellipsoid(c, radii, r), crag(seed, cell), amp)
}

/// Six-sided crystal from `base` along `d`: apothem r, length len, its point `tip` of that length.
pub fn crystal(base: V3, d: V3, len: f64, r: f64, tip: f64, spin: f64) -> impl Prim + 'static {
    let (a, b, w) = frame(d, UP);
    let e = r * 1.2;
    let ends = [-e, e].into_iter().flat_map(|s| [-e, e].map(|t| base + a * s + b * t)).flat_map(|p| [p, p + w * len]);
    let (lo, hi) = ends.fold((V3::splat(f64::MAX), V3::splat(f64::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let s = tip * len / r;
    let sides: [V3; 3] = std::array::from_fn(|i| {
        let (sin, cos) = (spin.to_radians() + i as f64 * PI / 3.0).sin_cos();
        a * cos + b * sin
    });
    let at = move |p: V3| {
        let q = p - base;
        let rad = sides.iter().map(|n| q.dot(*n).abs()).fold(0.0, f64::max);
        let lw = q.dot(w);
        (rad - r).max((lw - len + s * rad) / (1.0 + s * s).sqrt()).max(-lw)
    };
    Func(at, lo, hi)
}

/// n crystals that splay out from `base` around `normal`; lengths and apothems between the given limits.
pub fn crystal_cluster(cfg: &Cfg, base: V3, normal: V3, rng: &mut Rng, n: usize, len: (f64, f64), r: (f64, f64)) -> Vec<Op> {
    crystal_cluster_spread(cfg, base, normal, rng, n, len, r, 28.0)
}

/// `crystal_cluster` that leans out by up to `spread` degrees.
#[allow(clippy::too_many_arguments)]
pub fn crystal_cluster_spread(
    cfg: &Cfg,
    base: V3,
    normal: V3,
    rng: &mut Rng,
    n: usize,
    len: (f64, f64),
    r: (f64, f64),
    spread: f64,
) -> Vec<Op> {
    let nrm = normal.unit();
    let (a, b, _) = frame(nrm, UP);
    let mut ops = Vec::new();
    for i in 0..n {
        let turn = TAU * (i as f64 / n as f64) + rng.uniform(-0.4, 0.4);
        let tilt = (spread * if i == 0 { 0.3 } else { rng.uniform(0.6, 1.0) }).to_radians();
        let d = (nrm * tilt.cos() + (a * turn.cos() + b * turn.sin()) * tilt.sin()).unit();
        let ln = rng.uniform(len.0, len.1) * if i == 0 { 1.25 } else { 1.0 };
        let rr = rng.uniform(r.0, r.1).max(cfg.min_feature() * 0.8);
        ops.push(add(crystal(base - d * 0.8, d, ln + 0.8, rr, 0.28, rng.uniform(0.0, 60.0)), 0.15));
    }
    ops
}

/// Capsules (end, end, radius, radius) as one solid, to cut cracks into a base.
pub fn groove_cutter(segs: &[(V3, V3, f64, f64)]) -> Manifold {
    let ball = |p: V3, r: f64| Manifold::sphere(r, 24).translate(p[0], p[1], p[2]);
    let parts: Vec<Manifold> = segs.iter().map(|&(a, b, ra, rb)| Manifold::batch_hull(&[ball(a, ra), ball(b, rb)])).collect();
    Manifold::batch_union(&parts)
}

/// Spray and bubbles: spheres not smaller than the printer can make.
pub fn droplet(cfg: &Cfg, f: &mut Field, p: V3, r: f64, k: f64) {
    f.add(Sphere(p, r.max(cfg.min_feature() * 0.6)), k);
}

/// Things that lie on the ground, cut off below `floor`.
pub fn ground(ops: &[Op], h: f64, floor: f64) -> Result<Manifold> {
    let mut g = Field::from_ops(ops, h, 0.8);
    g.floor(floor);
    g.to_solid()
}

/// Columns along a segment, across it and along its thickness; `hint` is about the direction of the thickness.
pub fn seg_frame(a: V3, b: V3, hint: V3) -> M3 {
    let x = (b - a).unit();
    let mut z = hint - x * hint.dot(x);
    if z.len() < 1e-6 {
        z = x.cross(if x[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) });
    }
    let z = z.unit();
    M3([x, z.cross(x), z])
}

/// Flat ribbon along the curve through pts: half width w.0 to w.1, half thickness t.0 to t.1 along `hint`.
pub fn ribbon_ops(cfg: &Cfg, pts: &[V3], w: (f64, f64), t: (f64, f64), hint: V3, n: usize, k: f64) -> Vec<Op> {
    ribbon_ease(cfg, pts, w, t, hint, n, k, 1.0)
}

/// `ribbon_ops` with the taper eased: the width and thickness fall as (1 - s) to the power `ease`
/// (`ease` of `ribbon_ops` in `detailed/elemental.py`).
#[allow(clippy::too_many_arguments)]
pub fn ribbon_ease(cfg: &Cfg, pts: &[V3], w: (f64, f64), t: (f64, f64), hint: V3, n: usize, k: f64, ease: f64) -> Vec<Op> {
    let c = catmull(pts, n);
    let m = c.len() - 1;
    let part = |i: usize| {
        let f = (1.0 - (i as f64 + 0.5) / m as f64).powf(ease);
        let wide = w.1 + (w.0 - w.1) * f;
        let thick = (t.1 + (t.0 - t.1) * f).max(cfg.min_feature() / 2.0 + 0.05);
        let (a, b) = (c[i], c[i + 1]);
        let radii = v((b - a).len() / 2.0 * 1.25 + thick * 0.5, wide.max(thick), thick);
        add(Ellipsoid((a + b) / 2.0, radii, seg_frame(a, b, hint)), k)
    };
    (0..m).map(part).collect()
}

/// A flame like a blade: half width w0 at the root, `flat` times as thick, swaying by `sway` to a point; its flat side faces `face`.
#[allow(clippy::too_many_arguments)]
pub fn blade_ops(cfg: &Cfg, root: V3, d: V3, len: f64, w0: f64, sway: V3, face: V3, k: f64, n: usize, flat: f64) -> Vec<Op> {
    let d = d.unit() * len;
    let pts = [root, root + d * 0.3 + sway * 0.4, root + d * 0.65 - sway * 0.3, root + d + sway * 0.6];
    let tip = cfg.min_feature() / 2.0 + 0.08;
    ribbon_ops(cfg, &pts, (w0, tip), (w0 * flat, tip), face, n, k)
}

/// A sheet across x along a profile of (y, z, half thickness), as wide as `half(u)` at the part u of its length, sinking by
/// `sag` x² to its sides; `r` rounds its rim.
pub struct CurlSheet<W> {
    line: Vec<[f64; 3]>,
    u: Vec<f64>,
    half: W,
    widest: f64,
    sag: f64,
    x0: f64,
    r: f64,
}

impl<W: Fn(f64) -> f64> CurlSheet<W> {
    pub fn new(line: Vec<[f64; 3]>, half: W, sag: f64, x0: f64, r: f64) -> CurlSheet<W> {
        let mut u = vec![0.0];
        for w in line.windows(2) {
            u.push(u[u.len() - 1] + (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]));
        }
        let all = u[u.len() - 1];
        u.iter_mut().for_each(|x| *x /= all);
        let widest = linspace(0.0, 1.0, 41).map(&half).fold(0.0, f64::max);
        CurlSheet { line, u, half, widest, sag, x0, r }
    }
}

impl<W: Fn(f64) -> f64 + Send + Sync> Prim for CurlSheet<W> {
    fn bbox(&self) -> (V3, V3) {
        let ends = |i: usize| self.line.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[i]), b.max(q[i])));
        let (y, z, m, w) = (ends(0), ends(1), ends(2).1 + 1.0, self.widest);
        (v(self.x0 - w - 1.0, y.0 - m, z.0 - m - self.sag * w * w), v(self.x0 + w + 1.0, y.1 + m, z.1 + m))
    }
    fn at(&self, p: V3) -> f64 {
        let x = p[0] - self.x0;
        let z = p[2] + self.sag * x * x;
        let (mut best, mut u) = (1e9, 0.0);
        for (i, w) in self.line.windows(2).enumerate() {
            let ([ay, az, at], [by, bz, bt]) = (w[0], w[1]);
            let (ly, lz) = (by - ay, bz - az);
            let t = (((p[1] - ay) * ly + (z - az) * lz) / (ly * ly + lz * lz + 1e-12)).clamp(0.0, 1.0);
            let d = (p[1] - ay - ly * t).hypot(z - az - lz * t) - (at + (bt - at) * t);
            if d < best {
                (best, u) = (d, self.u[i] + (self.u[i + 1] - self.u[i]) * t);
            }
        }
        let (dx, r) = (x.abs() - (self.half)(u), self.r);
        0.9 * if best + r > 0.0 && dx + r > 0.0 { (best + r).hypot(dx + r) - r } else { best.max(dx) }
    }
}

/// A crack cut along the surface, through the points seen from `center` in the directions `dirs`.
pub fn crack(f: &mut Field, center: V3, dirs: &[V3], r: f64, k: f64) {
    let ways = dirs.windows(2).flat_map(|w| (0..7).map(|i| w[0].lerp(w[1], i as f64 / 7.0).unit()));
    let p: Vec<V3> = ways.filter_map(|d| f.surface_point(center, d, 14.0)).collect();
    for (i, w) in p.windows(2).enumerate() {
        if (w[1] - w[0]).len() < 2.0 {
            let s = (PI * (i as f64 + 0.6) / p.len() as f64).sin().sqrt();
            f.sub(Cone(w[0], w[1], r * s, r * s), k);
        }
    }
}

/// Eight-sided gem of radius r.
pub fn octa(c: V3, r: f64, m: M3) -> impl Prim + 'static {
    let at = move |p: V3| {
        let q = m.inv(p - c);
        (q[0].abs() + q[1].abs() + q[2].abs() - r) * 0.57735
    };
    Func(at, c - V3::splat(r * 1.2), c + V3::splat(r * 1.2))
}
