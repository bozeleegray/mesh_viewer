//! Signed-distance modeling, as `detailkit/sdf.py`: negative = inside. Parts are evaluated only inside their own box
//! plus a blend margin. Collect the parts in a list and apply them with `Field::apply_ops`, which widens each part's
//! window to the largest blend that later touches it (#99).
use crate::geom::{M3, V3};
use rayon::prelude::*;

pub const FAR: f32 = 1.0e3;

/// Smooth union with blend radius k.
pub fn smin(a: f64, b: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

pub fn smax(a: f64, b: f64, k: f64) -> f64 {
    -smin(-a, -b, k)
}

pub trait Prim: Send + Sync {
    fn bbox(&self) -> (V3, V3);
    fn at(&self, p: V3) -> f64;
    /// Extra margin of the window the part is evaluated in.
    fn pad(&self) -> f64 {
        0.0
    }
    /// Make a rod, blade or band at least `r` in radius; other parts stay as they are.
    fn thicken(&mut self, _r: f64) {}
}

impl<P: Prim + ?Sized> Prim for Box<P> {
    fn bbox(&self) -> (V3, V3) {
        (**self).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        (**self).at(p)
    }
    fn pad(&self) -> f64 {
        (**self).pad()
    }
    fn thicken(&mut self, r: f64) {
        (**self).thicken(r);
    }
}

/// A part that is used again after it was added.
impl<P: Prim + ?Sized> Prim for &P {
    fn bbox(&self) -> (V3, V3) {
        (**self).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        (**self).at(p)
    }
    fn pad(&self) -> f64 {
        (**self).pad()
    }
}

#[derive(Clone, Copy)]
pub struct Sphere(pub V3, pub f64);

impl Prim for Sphere {
    fn bbox(&self) -> (V3, V3) {
        (self.0 - V3::splat(self.1), self.0 + V3::splat(self.1))
    }
    fn at(&self, p: V3) -> f64 {
        (p - self.0).len() - self.1
    }
}

/// Ellipsoid: center, radii in its own frame, rotation.
#[derive(Clone, Copy)]
pub struct Ellipsoid(pub V3, pub V3, pub M3);

impl Prim for Ellipsoid {
    fn bbox(&self) -> (V3, V3) {
        let e = self.2.extent(self.1);
        (self.0 - e, self.0 + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.2.inv(p - self.0).zip(self.1, |a, r| a / r);
        let k0 = q.len();
        k0 * (k0 - 1.0) / (q.zip(self.1, |a, r| a / r).len() + 1e-9)
    }
}

/// Tapered capsule from a (radius ra) to b (radius rb); the radius runs along the projection.
#[derive(Clone, Copy)]
pub struct Cone(pub V3, pub V3, pub f64, pub f64);

/// Capsule of one radius (`Cone(a, b, r)` in Python).
pub fn rod(a: V3, b: V3, r: f64) -> Cone {
    Cone(a, b, r, r)
}

impl Prim for Cone {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.2.max(self.3));
        (self.0.min(self.1) - r, self.0.max(self.1) + r)
    }
    fn at(&self, p: V3) -> f64 {
        let (d, q) = (self.1 - self.0, p - self.0);
        let t = (q.dot(d) / (d.dot(d) + 1e-12)).clamp(0.0, 1.0);
        (q - d * t).len() - (self.2 + (self.3 - self.2) * t)
    }
    fn thicken(&mut self, r: f64) {
        (self.2, self.3) = (self.2.max(r), self.3.max(r));
    }
}

/// Exact round cone (the hull of the end spheres): chains of them have no ripples at the joints.
pub struct RoundCone(pub V3, pub V3, pub f64, pub f64);

impl Prim for RoundCone {
    fn bbox(&self) -> (V3, V3) {
        Cone(self.0, self.1, self.2, self.3).bbox()
    }
    fn at(&self, p: V3) -> f64 {
        let RoundCone(a, b, r1, r2) = *self;
        let d = b - a;
        let l2 = d.dot(d) + 1e-12;
        let rr = r1 - r2;
        if rr * rr >= l2 * 0.999 {
            return if r1 > r2 { (p - a).len() - r1 } else { (p - b).len() - r2 };
            // one sphere swallows the other
        }
        let (a2, q) = (l2 - rr * rr, p - a);
        let y = q.dot(d);
        let z = y - l2;
        let w = q * l2 - d * y;
        let (x2, y2, z2) = (w.dot(w), y * y * l2, z * z * l2);
        let k = sign(rr) * rr * rr * x2;
        if sign(z) * a2 * z2 > k {
            (x2 + z2).sqrt() / l2 - r2
        } else if sign(y) * a2 * y2 < k {
            (x2 + y2).sqrt() / l2 - r1
        } else {
            ((x2 * a2 / l2).sqrt() + y * rr) / l2 - r1
        }
    }
    fn thicken(&mut self, r: f64) {
        (self.2, self.3) = (self.2.max(r), self.3.max(r));
    }
}

fn sign(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x.signum()
    }
}

/// Rounded box: center, half extents, rounding, rotation.
#[derive(Clone, Copy)]
pub struct Cuboid(pub V3, pub V3, pub f64, pub M3);

impl Prim for Cuboid {
    fn bbox(&self) -> (V3, V3) {
        let e = self.3.extent(self.1);
        (self.0 - e, self.0 + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.3.inv(p - self.0).zip(self.1, |a, e| a.abs() - (e - self.2));
        q.max(V3::splat(0.0)).len() + q[0].max(q[1]).max(q[2]).min(0.0) - self.2
    }
}

/// Torus: center, unit axis, radius, tube radius.
pub struct Ring(pub V3, pub V3, pub f64, pub f64);

impl Prim for Ring {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.2 + self.3);
        (self.0 - r, self.0 + r)
    }
    fn at(&self, p: V3) -> f64 {
        let d = p - self.0;
        let a = d.dot(self.1);
        ((d.dot(d) - a * a).max(0.0).sqrt() - self.2).hypot(a) - self.3
    }
    fn thicken(&mut self, r: f64) {
        self.3 = self.3.max(0.9 * r);
    }
}

/// Round tube through points: the hard union of its segments as one part, so blending leaves no beads at the joints.
pub struct Tube {
    pub segs: Vec<Box<dyn Prim>>,
    lo: V3,
    hi: V3,
}

impl Tube {
    /// `exact` uses `RoundCone` segments: for chains of short, steeply tapered pieces.
    #[track_caller]
    pub fn new(pts: &[V3], rs: &[f64], exact: bool) -> Tube {
        assert!(pts.len() == rs.len() && pts.len() > 1, "a tube needs two or more points, each with a radius");
        let segs: Vec<Box<dyn Prim>> = (1..pts.len())
            .map(|i| {
                let (a, b, ra, rb) = (pts[i - 1], pts[i], rs[i - 1], rs[i]);
                if exact {
                    Box::new(RoundCone(a, b, ra, rb)) as Box<dyn Prim>
                } else {
                    Box::new(Cone(a, b, ra, rb))
                }
            })
            .collect();
        let (lo, hi) = bounds(segs.iter().map(|s| s.bbox()));
        Tube { segs, lo, hi }
    }
}

impl Prim for Tube {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.segs.iter().map(|s| s.at(p)).fold(f64::INFINITY, f64::min)
    }
    fn thicken(&mut self, r: f64) {
        self.segs.iter_mut().for_each(|s| s.thicken(r));
        (self.lo, self.hi) = bounds(self.segs.iter().map(|s| s.bbox()));
    }
}

/// Any distance function, valid inside the box (lo, hi).
pub struct Func<F>(pub F, pub V3, pub V3);

impl<F: Fn(V3) -> f64 + Send + Sync> Prim for Func<F> {
    fn bbox(&self) -> (V3, V3) {
        (self.1, self.2)
    }
    fn at(&self, p: V3) -> f64 {
        (self.0)(p)
    }
}

/// A part plus a relief function whose size is at most `amp`: Displace(part, relief, amp).
pub struct Displace<P, F>(pub P, pub F, pub f64);

impl<P: Prim, F: Fn(V3) -> f64 + Send + Sync> Prim for Displace<P, F> {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.0.bbox();
        (lo - V3::splat(self.2), hi + V3::splat(self.2))
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(p) + (self.1)(p)
    }
}

pub struct Op {
    pub cut: bool,
    pub prim: Box<dyn Prim>,
    pub k: f64,
}

/// Smooth union with blend radius k.
pub fn add(p: impl Prim + 'static, k: f64) -> Op {
    Op { cut: false, prim: Box::new(p), k }
}

/// Smooth subtraction with blend radius k.
pub fn sub(p: impl Prim + 'static, k: f64) -> Op {
    Op { cut: true, prim: Box::new(p), k }
}

/// The parts of a list, cut out instead of added.
pub fn cuts(ops: Vec<Op>) -> Vec<Op> {
    ops.into_iter().map(|o| Op { cut: true, ..o }).collect()
}

/// Parts given in a local frame: world = c + s * R * local (`Local`).
#[derive(Clone, Copy, Default)]
pub struct Local {
    pub c: V3,
    pub r: M3,
    pub s: f64,
}

impl Local {
    pub fn p(&self, q: V3) -> V3 {
        self.c + self.r * q * self.s
    }
    /// The point p in the coordinates of this frame.
    pub fn inv(&self, p: V3) -> V3 {
        self.r.inv(p - self.c) / self.s
    }
    pub fn sphere(&self, q: V3, r: f64) -> Sphere {
        Sphere(self.p(q), r * self.s)
    }
    pub fn ell(&self, q: V3, radii: V3, r: M3) -> Ellipsoid {
        Ellipsoid(self.p(q), radii * self.s, self.r * r)
    }
    /// Ellipsoid along the axes of the frame.
    pub fn ball(&self, q: V3, radii: V3) -> Ellipsoid {
        self.ell(q, radii, M3::ID)
    }
    pub fn cone(&self, a: V3, b: V3, ra: f64, rb: f64) -> Cone {
        Cone(self.p(a), self.p(b), ra * self.s, rb * self.s)
    }
    pub fn cuboid(&self, q: V3, e: V3, round: f64, r: M3) -> Cuboid {
        Cuboid(self.p(q), e * self.s, round * self.s, self.r * r)
    }
}

/// The box round several boxes.
pub fn bounds(b: impl IntoIterator<Item = (V3, V3)>) -> (V3, V3) {
    b.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("no parts")
}

/// The box round all added parts.
pub fn ops_bounds(ops: &[Op]) -> (V3, V3) {
    bounds(ops.iter().filter(|o| !o.cut).map(|o| o.prim.bbox()))
}

/// Distances on a grid with edge h; x is the slowest index.
#[derive(Clone)]
pub struct Field {
    pub lo: V3,
    pub h: f64,
    pub n: [usize; 3],
    pub d: Vec<f32>,
}

impl Field {
    pub fn new(lo: V3, hi: V3, h: f64) -> Field {
        let n: [usize; 3] = std::array::from_fn(|i| ((hi[i] - lo[i]) / h).ceil() as usize + 1);
        Field { lo, h, n, d: vec![FAR; n.iter().product()] }
    }

    /// Field round the added parts, with all parts applied.
    pub fn from_ops(ops: &[Op], h: f64, pad: f64) -> Field {
        let (lo, hi) = ops_bounds(ops);
        let mut f = Field::new(lo - V3::splat(pad), hi + V3::splat(pad), h);
        f.apply_ops(ops);
        f
    }

    /// d = f(point, d) for every node of the index box i0..i1, in parallel.
    fn update(&mut self, i0: [usize; 3], i1: [usize; 3], f: impl Fn(V3, f32) -> f32 + Sync) {
        let ([_, ny, nz], lo, h) = (self.n, self.lo, self.h);
        let at = |k: usize, i: usize| lo[k] + h * i as f64;
        self.d.par_chunks_mut(ny * nz).enumerate().skip(i0[0]).take(i1[0] - i0[0]).for_each(|(x, slab)| {
            for y in i0[1]..i1[1] {
                for z in i0[2]..i1[2] {
                    let d = &mut slab[y * nz + z];
                    *d = f(V3([at(0, x), at(1, y), at(2, z)]), *d);
                }
            }
        });
    }

    /// d = f(point, d) for every node (cuts to the base, offsets, passes over the whole surface).
    pub fn map(&mut self, f: impl Fn(V3, f64) -> f64 + Sync) {
        self.update([0; 3], self.n, |p, d| f(p, f64::from(d)) as f32);
    }

    /// The same for the nodes of the box lo..hi only (and the next node beyond each face).
    pub fn map_box(&mut self, lo: V3, hi: V3, f: impl Fn(V3, f64) -> f64 + Sync) {
        let at = |k: usize, x: f64| ((x - self.lo[k]) / self.h, self.n[k]);
        let i0 = std::array::from_fn(|k| at(k, lo[k]).0.floor().clamp(0.0, at(k, 0.0).1 as f64) as usize);
        let i1 = std::array::from_fn(|k| (at(k, hi[k]).0.ceil() + 1.0).clamp(0.0, at(k, 0.0).1 as f64) as usize);
        if (0..3).all(|k| i0[k] < i1[k]) {
            self.update(i0, i1, |p, d| f(p, f64::from(d)) as f32);
        }
    }

    /// d = d + f(point) where |d| < band: relief on the surface.
    pub fn ripple(&mut self, band: f64, f: impl Fn(V3) -> f64 + Sync) {
        self.map(|p, d| if d.abs() < band { d + f(p) } else { d });
    }

    /// The nodes with |d| < band: those a `ripple` moves.
    pub fn near_surface(&self, band: f64) -> Vec<V3> {
        let [_, ny, nz] = self.n;
        let node = |i: usize| self.lo + V3([i / (ny * nz), i / nz % ny, i % nz].map(|k| self.h * k as f64));
        self.d.par_iter().enumerate().filter(|(_, d)| f64::from(d.abs()) < band).map(|(i, _)| node(i)).collect()
    }

    /// An empty field on the same grid.
    pub fn like(&self) -> Field {
        Field { lo: self.lo, h: self.h, n: self.n, d: vec![FAR; self.d.len()] }
    }

    /// Join a field on the same grid (hard union).
    pub fn merge(&mut self, other: &Field) {
        assert!(self.n == other.n, "fields on different grids");
        self.d.iter_mut().zip(&other.d).for_each(|(a, b)| *a = a.min(*b));
    }

    /// Cut off everything below z.
    pub fn floor(&mut self, z: f64) {
        self.map(|p, d| d.max(z - p[2]));
    }

    /// Cut off everything farther than r from the Z axis.
    pub fn within(&mut self, r: f64) {
        self.map(|p, d| d.max(p[0].hypot(p[1]) - r));
    }

    pub(crate) fn apply(&mut self, prim: &dyn Prim, cut: bool, k: f64, reach: f64) {
        let (lo, hi) = prim.bbox();
        let m = 1.5 * k.max(reach) + 2.0 * self.h + prim.pad();
        let i0: [usize; 3] = std::array::from_fn(|i| (((lo[i] - m - self.lo[i]) / self.h).floor().max(0.0) as usize).min(self.n[i]));
        let i1: [usize; 3] = std::array::from_fn(|i| (((hi[i] + m - self.lo[i]) / self.h).ceil() + 1.0).max(0.0) as usize);
        let i1: [usize; 3] = std::array::from_fn(|i| i1[i].min(self.n[i]));
        if (0..3).any(|i| i1[i] <= i0[i]) {
            return;
        }
        if cut {
            self.update(i0, i1, |p, d| smax(f64::from(d), -prim.at(p), k) as f32);
        } else {
            self.update(i0, i1, |p, d| smin(f64::from(d), prim.at(p), k) as f32);
        }
    }

    /// Add one part now (`f.add(prim, k)` in Python). Its window ignores later blends: for a list, use `apply_ops`.
    pub fn add(&mut self, prim: impl Prim, k: f64) {
        self.apply(&prim, false, k, 0.0);
    }

    /// Cut one part now (`f.sub(prim, k)` in Python).
    pub fn sub(&mut self, prim: impl Prim, k: f64) {
        self.apply(&prim, true, k, 0.0);
    }

    /// Add or cut the parts one by one, as calls of `add` and `sub` (`for op, p, k in ops: f.apply(p, op, k)`).
    pub fn apply_each(&mut self, ops: &[Op]) {
        ops.iter().for_each(|o| self.apply(&*o.prim, o.cut, o.k, 0.0));
    }

    /// Apply the parts in order, each over a window wide enough for every later blend that touches it.
    pub fn apply_ops(&mut self, ops: &[Op]) {
        let boxes: Vec<_> = ops.iter().map(|o| o.prim.bbox()).collect();
        for (i, op) in ops.iter().enumerate() {
            let reach = (i + 1..ops.len()).filter(|&j| ops[j].k > 0.0).fold(0.0f64, |r, j| {
                let e = 1.5 * ops[j].k;
                let w = e + 2.0 * self.h + ops[j].prim.pad();
                let near = (0..3).all(|a| boxes[i].0[a] - e <= boxes[j].1[a] + w && boxes[i].1[a] + e >= boxes[j].0[a] - w);
                if near {
                    r.max(ops[j].k)
                } else {
                    r
                }
            });
            self.apply(&*op.prim, op.cut, op.k, reach);
        }
    }

    /// Apply one part of a list now, as `add` and `sub` do.
    pub fn apply_op(&mut self, op: &Op) {
        self.apply(&*op.prim, op.cut, op.k, 0.0);
    }

    /// Gaussian blur, sigma in voxels (`scipy.ndimage.gaussian_filter`: cut at 4 sigma, mirrored at the edges).
    pub fn blur(&mut self, sigma: f64) {
        self.blur_cut(sigma, 4.0);
    }

    /// `blur`, cut at another multiple of sigma (`truncate`).
    pub fn blur_cut(&mut self, sigma: f64, cut: f64) {
        let radius = (cut * sigma + 0.5) as usize;
        let mut w: Vec<f64> = (0..=2 * radius).map(|i| (-0.5 * ((i as f64 - radius as f64) / sigma).powi(2)).exp()).collect();
        let total: f64 = w.iter().sum();
        w.iter_mut().for_each(|x| *x /= total);
        let [_, ny, nz] = self.n;
        for (axis, stride) in [ny * nz, nz, 1].into_iter().enumerate() {
            let (len, src) = (self.n[axis], &self.d);
            let out: Vec<f32> = (0..src.len())
                .into_par_iter()
                .map(|i| {
                    let k = i / stride % len;
                    let start = i - k * stride;
                    let at = |j: usize| {
                        let m = (k as i64 + j as i64 - radius as i64).rem_euclid(2 * len as i64) as usize;
                        f64::from(src[start + m.min(2 * len - 1 - m) * stride])
                    };
                    w.iter().enumerate().map(|(j, w)| w * at(j)).sum::<f64>() as f32
                })
                .collect();
            self.d = out;
        }
    }

    /// Trilinear value at a point (clamped to the grid).
    pub fn sample(&self, p: V3) -> f64 {
        let c: [(usize, f64); 3] = std::array::from_fn(|i| {
            let q = ((p[i] - self.lo[i]) / self.h).clamp(0.0, (self.n[i] - 1) as f64);
            let j = (q as usize).min(self.n[i].saturating_sub(2));
            (j, q - j as f64)
        });
        let mut s = 0.0;
        for b in 0..8usize {
            let (mut w, mut at) = (1.0, 0);
            for (i, (j, t)) in c.iter().enumerate() {
                let o = b >> i & 1;
                w *= if o == 1 { *t } else { 1.0 - t };
                at = at * self.n[i] + (j + o).min(self.n[i] - 1);
            }
            s += w * f64::from(self.d[at]);
        }
        s
    }

    /// This field between lo and hi on a grid of spacing h, for detail finer than its own.
    pub fn refined(&self, lo: V3, hi: V3, h: f64) -> Field {
        let mut f = Field::new(lo, hi, h);
        f.map(|p, _| self.sample(p).min(5.0));
        f
    }

    /// Outward unit normal at p by central differences.
    pub fn normal(&self, p: V3) -> V3 {
        let g = V3(M3::ID.0.map(|o| self.sample(p + o * self.h) - self.sample(p - o * self.h)));
        if g.len() > 1e-9 {
            g.unit()
        } else {
            V3([0.0, -1.0, 0.0])
        }
    }

    /// The outermost surface met on the way from a point inside along a direction, at most `reach` mm away.
    pub fn surface_point(&self, from: V3, dir: V3, reach: f64) -> Option<V3> {
        let (d, step) = (dir.unit(), self.h * 0.5);
        let vals: Vec<f64> = (0..(reach / step).ceil() as usize).map(|i| self.sample(from + d * (i as f64 * step))).collect();
        let i = (0..vals.len().saturating_sub(1)).rev().find(|&i| vals[i] < 0.0 && vals[i + 1] >= 0.0)?;
        Some(from + d * ((i as f64 + vals[i] / (vals[i] - vals[i + 1])) * step))
    }

    /// Fill every hollow that does not reach the edge of the grid. Returns how many there were.
    pub fn fill_voids(&mut self) -> usize {
        let [nx, ny, nz] = self.n;
        let steps = [ny * nz, nz, 1];
        let mut seen: Vec<bool> = self.d.iter().map(|&d| d <= 0.0).collect();
        let (mut stack, mut hollow, mut count) = (Vec::new(), Vec::new(), 0);
        for start in 0..seen.len() {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            stack.push(start);
            hollow.clear();
            let mut open = false;
            while let Some(i) = stack.pop() {
                hollow.push(i);
                let c = [i / steps[0], i / nz % ny, i % nz];
                for a in 0..3 {
                    if c[a] == 0 || c[a] + 1 == [nx, ny, nz][a] {
                        open = true;
                    }
                    let up = if c[a] + 1 < self.n[a] { Some(i + steps[a]) } else { None };
                    let down = if c[a] > 0 { Some(i - steps[a]) } else { None };
                    for j in [up, down].into_iter().flatten() {
                        if !seen[j] {
                            seen[j] = true;
                            stack.push(j);
                        }
                    }
                }
            }
            if !open {
                count += 1;
                hollow.iter().for_each(|&i| self.d[i] = (-0.5 * self.h) as f32);
            }
        }
        count
    }
}
