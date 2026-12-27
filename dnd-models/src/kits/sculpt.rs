//! General helpers for sculpting a figure from many parts: curves, a local frame to place parts in, flat-ended and
//! blended primitives, points on a finished surface, and joining the parts with the base.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{linspace, v, M3, V3};
use crate::sdf::{add, ops_bounds, smin, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
pub use crate::kits::undead::{relief, spline};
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

/// Middle joint and end of a two-bone limb from root to target (as far as it reaches), bent toward `pole`.
pub fn two_bone(root: V3, target: V3, l1: f64, l2: f64, pole: V3) -> (V3, V3) {
    let d = (target - root).unit();
    let l = (target - root).len().min(0.999 * (l1 + l2));
    let a = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
    let p = (pole - d * pole.dot(d)).unit();
    (root + d * a + p * (l1 * l1 - a * a).max(0.0).sqrt(), root + d * l)
}

/// Local frame: world = c + s * r * local.
#[derive(Clone, Copy)]
pub struct Place {
    pub c: V3,
    pub r: M3,
    pub s: f64,
}

impl Place {
    pub fn new(c: V3, r: M3, s: f64) -> Place {
        Place { c, r, s }
    }
    pub fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.r * (v(x, y, z) * self.s)
    }
    pub fn dir(&self, x: f64, y: f64, z: f64) -> V3 {
        (self.r * v(x, y, z)).unit()
    }
    pub fn local(&self, p: V3) -> V3 {
        self.r.inv(p - self.c) / self.s
    }
    pub fn ball(&self, q: [f64; 3], r: f64) -> Sphere {
        Sphere(self.p(q[0], q[1], q[2]), r * self.s)
    }
    pub fn ell(&self, q: [f64; 3], r: [f64; 3], m: M3) -> Ellipsoid {
        Ellipsoid(self.p(q[0], q[1], q[2]), V3(r) * self.s, self.r * m)
    }
    pub fn cone(&self, a: [f64; 3], b: [f64; 3], ra: f64, rb: f64) -> Cone {
        Cone(self.p(a[0], a[1], a[2]), self.p(b[0], b[1], b[2]), ra * self.s, rb * self.s)
    }
    pub fn cuboid(&self, q: [f64; 3], e: [f64; 3], round: f64, m: M3) -> Cuboid {
        Cuboid(self.p(q[0], q[1], q[2]), V3(e) * self.s, round * self.s, self.r * m)
    }
    pub fn disc(&self, a: [f64; 3], b: [f64; 3], ra: f64, rb: f64, round: f64) -> Disc {
        Disc(self.p(a[0], a[1], a[2]), self.p(b[0], b[1], b[2]), ra * self.s, rb * self.s, round * self.s)
    }
    pub fn vine(&self, pts: &[[f64; 3]], radii: &[f64]) -> Tube {
        let p: Vec<V3> = pts.iter().map(|q| self.p(q[0], q[1], q[2])).collect();
        vine(&p, &radii.iter().map(|r| r * self.s).collect::<Vec<_>>())
    }
}

/// Cylinder or frustum with flat ends and a rounded edge: ends, radii at the ends, rounding.
pub struct Disc(pub V3, pub V3, pub f64, pub f64, pub f64);

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.2.max(self.3));
        (self.0.min(self.1) - r, self.0.max(self.1) + r)
    }
    fn at(&self, p: V3) -> f64 {
        let d = self.1 - self.0;
        let l = d.len();
        let w = d / l;
        let q = p - self.0;
        let t = q.dot(w);
        let rho = (q - w * t).len();
        let slope = (self.3 - self.2) / l;
        let r = self.2 + slope * t.clamp(0.0, l);
        let a = (rho - r) / (1.0 + slope * slope).sqrt() + self.4;
        let b = (-t).max(t - l) + self.4;
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - self.4
    }
}

/// Smooth union of several parts as one part.
pub struct Blend(pub Vec<Box<dyn Prim>>, pub f64);

impl Prim for Blend {
    fn bbox(&self) -> (V3, V3) {
        self.0.iter().map(|p| p.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("empty blend")
    }
    fn at(&self, p: V3) -> f64 {
        self.0.iter().map(|s| s.at(p)).reduce(|a, b| smin(a, b, self.1)).unwrap_or(f64::INFINITY)
    }
    fn pad(&self) -> f64 {
        0.25 * self.1
    }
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

/// Outward normal of a field at a point.
pub fn normal(f: &Field, p: V3) -> V3 {
    let e = f.h;
    let g = |d: V3| f.sample(p + d) - f.sample(p - d);
    v(g(v(e, 0.0, 0.0)), g(v(0.0, e, 0.0)), g(v(0.0, 0.0, e))).unit()
}

/// Point and normal of the outermost surface met from a point inside along a direction.
pub fn on(f: &Field, from: V3, dir: V3, reach: f64) -> Option<(V3, V3)> {
    f.surface_point(from, dir, reach).map(|p| (p, normal(f, p)))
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
    let mut parts = bevel_base(diam, cfg).union(&f.to_solid()?.simplify(TOLERANCE)).decompose();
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
