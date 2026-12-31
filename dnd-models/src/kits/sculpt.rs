//! For figures made of many parts and built as one field with their scene: curves, cut stones, a body profile, points on
//! a surface, the floor, and `finish`, which joins everything with the base. Also hands on what it needs of `place` and
//! `undead`, so that a model can take all of it with `sculpt::*`.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{linspace, v, M3, V3};
use crate::kits::human::grad;
pub use crate::kits::place::{two_bone, Disc, Local, Union};
pub use crate::kits::undead::{relief, spline};
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Op, Prim, Tube, add, ops_bounds};
use crate::{Cfg, Manifold, Result};

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// 0 below a, 1 above b, smooth between.
pub fn step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Bump of height 1 at 0 that falls to 0 at |x| = w.
pub fn bump(x: f64, w: f64) -> f64 {
    let t = (1.0 - x.abs() / w).max(0.0);
    t * t * (3.0 - 2.0 * t)
}

/// n values that run through the keys in equal steps.
pub fn ramp(keys: &[f64], n: usize) -> Vec<f64> {
    linspace(0.0, (keys.len() - 1) as f64, n)
        .map(|t| {
            let i = (t as usize).min(keys.len().saturating_sub(2));
            lerp(keys[i], keys[(i + 1).min(keys.len() - 1)], t - i as f64)
        })
        .collect()
}

/// Smooth tube through the points whose radius runs through the keys.
pub fn vine(pts: &[V3], radii: &[f64]) -> Tube {
    let p = spline(pts, 6);
    let r = ramp(radii, p.len());
    Tube::new(&p, &r, false)
}

pub fn disc(a: V3, b: V3, ra: f64, rb: f64, ease: f64) -> Disc {
    Disc { a, b, ra, rb, ease }
}

/// Convex solid: the common part of half-spaces (unit normal, distance from c), inside a ball of radius `reach`.
pub struct Facets(pub V3, pub Vec<(V3, f64)>, pub f64);

impl Prim for Facets {
    fn bbox(&self) -> (V3, V3) {
        (self.0 - V3::splat(self.2), self.0 + V3::splat(self.2))
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.0;
        self.1.iter().map(|(n, d)| q.dot(*n) - d).fold(f64::NEG_INFINITY, f64::max)
    }
}

/// Faceted boulder: random tangent planes of an ellipsoid with radii rad.
pub fn boulder(c: V3, rad: V3, rng: &mut Rng, n: usize) -> Facets {
    let mut planes = Vec::new();
    for i in 0..n {
        // Fibonacci directions with jitter, so that the facets stay even
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let d = (v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z) + rng.normal3(0.0, 1.0) * 0.16).unit();
        planes.push((d, d.zip(rad, |a, b| a * b).len() * rng.uniform(0.86, 1.0)));
    }
    Facets(c, planes, rad[0].max(rad[1]).max(rad[2]) * 1.5)
}

/// `Facets` from normals of any length and their distances from c.
pub fn hull(c: V3, normals: &[V3], dists: &[f64], reach: f64) -> Facets {
    Facets(c, normals.iter().map(|n| n.unit()).zip(dists.iter().copied()).collect(), reach)
}

/// Six-sided ice crystal from `root` along d with an off-center point; blunt on FDM (`_crystal` of the Frost Giant).
pub fn ice_crystal(cfg: &Cfg, root: V3, d: V3, len: f64, r: f64, spin: f64) -> Facets {
    let d = d.unit();
    let u = d.cross(v(0.3, 1.0, 0.1)).unit();
    let w = d.cross(u);
    let mut faces = vec![(-d, 1.0), (d, len * cfg.pick(0.985, 0.95))];
    for i in 0..6 {
        let i = f64::from(i);
        let a = spin + i * std::f64::consts::PI / 3.0;
        let e = u * a.cos() + w * a.sin();
        faces.push(((e + d * 0.06).unit(), r * (1.0 + 0.12 * (3.1 * i + spin).sin())));
        let q = (e + d * (0.62 + 0.18 * (2.3 * i + spin).sin())).unit();
        faces.push((q, q.dot(d) * len));
    }
    Facets(root, faces, len + r + 1.0)
}

/// Brilliant-cut stone of girdle radius r, its table along the third axis of m.
pub fn brilliant(c: V3, m: M3, r: f64, sides: usize) -> Facets {
    let mut f = vec![(m.0[2], 0.42 * r)];
    for i in 0..sides {
        let a = std::f64::consts::TAU * i as f64 / sides as f64;
        let side = |tilt: f64, off: f64, turn: f64| {
            let n = m * v((a + turn).cos() * tilt.cos(), (a + turn).sin() * tilt.cos(), tilt.sin());
            (n, off * r)
        };
        let half = std::f64::consts::PI / sides as f64;
        f.push(side(0.0, 0.97, 0.0));
        f.push(side(0.75, 0.84, 0.0)); // crown
        f.push(side(-0.72, 0.8, half)); // pavilion
    }
    Facets(c, f, 1.25 * r)
}

/// Point and normal of the outermost surface met from a point inside along a direction.
pub fn on(f: &Field, from: V3, dir: V3, reach: f64) -> Option<(V3, V3)> {
    f.surface_point(from, dir, reach).map(|p| (p, grad(f, p)))
}

/// Floor of the scene as one part: `top(x, y)` is the height over the base top h.
pub fn ground(h: f64, r_top: f64, max: f64, top: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) -> Op {
    let f = move |p: V3| {
        let q = p[0].hypot(p[1]);
        let edge = step(0.0, 1.1, r_top - 0.2 - q);
        (0.75 * (p[2] - h - lerp(-0.05, top(p[0], p[1]), edge))).max(q - r_top + 0.1)
    };
    add(Func(f, v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + max)), 0.0)
}

/// How far (mm) `finish` may move the surface to save triangles where it is flat.
const TOLERANCE: f64 = 0.01;

/// All parts as one field, made `grow` mm fatter, cut to the outline of the base and joined with it.
pub fn finish(cfg: &Cfg, diam: f64, vox: f64, grow: f64, ops: &[Op]) -> Result<Manifold> {
    finish_within(cfg, diam, vox, grow, TOLERANCE, ops)
}

/// `finish` with another tolerance (mm): a smaller one keeps more triangles, for a figure below the range of its size. A finer
/// voxel edge adds few, as most of them are saved again.
pub fn finish_within(cfg: &Cfg, diam: f64, vox: f64, grow: f64, tolerance: f64, ops: &[Op]) -> Result<Manifold> {
    let (_, h, r_top) = base_dims(diam);
    let (lo, hi) = ops_bounds(ops);
    let r = diam / 2.0;
    let (lo, hi) = (lo.max(v(-r, -r, h - 0.8)) - V3::splat(0.5), hi.min(v(r, r, hi[2])) + V3::splat(0.5));
    let mut f = Field::new(v(lo[0], lo[1], h - 0.8), hi, cfg.vox(vox));
    f.apply_ops(ops);
    f.map(|p, d| {
        let q = p[0].hypot(p[1]);
        // not where the floor runs out: it has to stay flush with the rim
        let grow = grow * (1.0 - step(r_top - 1.3, r_top - 0.3, q) * step(h + 0.6, h + 0.1, p[2]));
        let d = (d - grow).max(h - 0.6 - p[2]).max(q - (if p[2] < h + 1.0 { r_top } else { r - 0.15 }));
        if d == 0.0 { 1e-4 } else { d }
    });
    f.fill_voids();
    let mut parts = bevel_base(diam, cfg).union(&f.to_solid()?.simplify(tolerance)).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    if let Some(p) = parts.iter().skip(1).find(|p| p.volume() > 0.5) {
        let b = p.bounding_box().ok_or("empty part")?;
        return Err(format!("loose part of {:.2} mm3 at {:?}..{:?}", p.volume(), b.min(), b.max()).into());
    }
    Ok(parts.swap_remove(0))
}

/// Elliptical body swept up a leaning center line. Rows: height, half width, half depth, center x, center y.
#[derive(Clone)]
pub struct Profile(pub Vec<[f64; 5]>);

impl Profile {
    /// Half width, half depth and center at a height (held constant past the ends).
    pub fn at(&self, z: f64) -> [f64; 4] {
        let k = &self.0;
        let n = k.len();
        let z = z.clamp(k[0][0], k[n - 1][0]);
        let i = (0..n - 2).find(|&i| z < k[i + 1][0]).unwrap_or(n - 2);
        let w = k[i + 1][0] - k[i][0];
        let t = (z - k[i][0]) / w;
        let slope = |j: usize, c: usize| {
            let (a, b) = (j.saturating_sub(1), (j + 1).min(n - 1));
            (k[b][c] - k[a][c]) / (k[b][0] - k[a][0])
        };
        std::array::from_fn(|c| {
            let c = c + 1;
            let (t2, t3) = (t * t, t * t * t);
            (2.0 * t3 - 3.0 * t2 + 1.0) * k[i][c]
                + (t3 - 2.0 * t2 + t) * w * slope(i, c)
                + (3.0 * t2 - 2.0 * t3) * k[i + 1][c]
                + (t3 - t2) * w * slope(i + 1, c)
        })
    }
    /// Angle from the front (-Y, positive toward +X), distance from the center line, radius of the body there.
    pub fn polar(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) {
        let [rx, ry, cx, cy] = self.at(z);
        let (x, y) = (x - cx, y - cy);
        let a = x.atan2(-y);
        (a, x.hypot(y), 1.0 / (a.sin() / rx).hypot(a.cos() / ry))
    }
    /// Point on the center line, and the horizontal direction at an angle (degrees) from the front.
    pub fn ray(&self, deg: f64, z: f64) -> (V3, V3) {
        let [_, _, cx, cy] = self.at(z);
        let a = deg.to_radians();
        (v(cx, cy, z), v(a.sin(), -a.cos(), 0.0))
    }
    pub fn bbox(&self, pad: f64) -> (V3, V3) {
        let lo = self.0.iter().map(|k| v(k[3] - k[1], k[4] - k[2], k[0])).reduce(V3::min).expect("no rows");
        let hi = self.0.iter().map(|k| v(k[3] + k[1], k[4] + k[2], k[0])).reduce(V3::max).expect("no rows");
        (lo - V3::splat(pad), hi + V3::splat(pad))
    }
}

/// Faceted stone: the smooth intersection of n random planes set round an ellipsoid (`Facet` of `galeb_duhr.py`).
pub struct Boulder {
    core: Ellipsoid,
    planes: Vec<(V3, f64)>,
    k: f64,
}

impl Boulder {
    pub fn new(c: V3, radii: V3, turn: M3, seed: u64, n: usize, k: f64) -> Boulder {
        let mut rng = crate::rng::Rng::new(seed);
        // spread the planes evenly, then shake them
        let start = rng.uniform(0.0, 6.28);
        let normal = |i: usize, rng: &mut crate::rng::Rng| {
            let i = i as f64 + 0.5;
            let z = 1.0 - 2.0 * i / n as f64;
            let (r, a) = ((1.0 - z * z).sqrt(), std::f64::consts::PI * (1.0 + 5.0_f64.sqrt()) * i + start);
            (v(r * a.cos(), r * a.sin(), z) + rng.normal3(0.0, 0.22)).unit()
        };
        let normals: Vec<V3> = (0..n).map(|i| normal(i, &mut rng)).collect();
        let planes = normals.iter().map(|q| (turn * *q, q.zip(radii, |a, b| a * b).len() * rng.uniform(0.8, 0.95))).collect();
        Boulder { core: Ellipsoid(c, radii * 1.04, turn), planes, k: 0.45 * k }
    }
}

impl Prim for Boulder {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.core.bbox();
        (lo - V3::splat(0.3), hi + V3::splat(0.3))
    }
    fn at(&self, p: V3) -> f64 {
        self.planes.iter().fold(self.core.at(p), |d, (n, o)| crate::sdf::smax(d, n.dot(p - self.core.0) - o, self.k))
    }
}

/// f of the coordinates in the frame m at c (`_local` of the Mezzoloth).
pub fn in_frame(c: V3, m: M3, f: impl Fn(V3) -> f64) -> impl Fn(V3) -> f64 {
    move |p: V3| f(m.inv(p - c))
}

/// Moving average with the given weights, of which the sum is 1; `weights.len() - 1` values shorter than `x`
/// (`np.convolve(x, weights, "valid")` with symmetric weights).
pub fn averaged(x: &[f64], weights: &[f64]) -> Vec<f64> {
    x.windows(weights.len()).map(|w| w.iter().zip(weights).map(|(a, b)| a * b).sum()).collect()
}

/// Relief of a dry-stone wall, to be subtracted from the distance to its face: u along the wall, z up, courses `h` high and
/// stones about `w` long. Joints are up to 0.35 deep, stones stand out by up to 0.1.
pub fn courses(u: f64, z: f64, h: f64, w: f64) -> f64 {
    let row = (z / h).floor();
    let x = u / w + 0.5 * row + 0.21 * (2.3 * row).sin();
    let i = x.floor();
    let edge = ((x - i).min(i + 1.0 - x) * w).min((z / h - row).min(row + 1.0 - z / h) * h);
    0.1 * (3.1 * i + 1.7 * row).sin() - 0.35 * (1.0 - (edge / 0.36).min(1.0)).powi(2)
}
