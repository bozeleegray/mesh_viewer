//! What the figures built straight into one field over their base have in common, and small parts from the figures that
//! first used them: `_FlatEllipse` (`faerie_dragon.py`), `tube_chunks` (`undead.py`), `Blade` (`human.py`), `Local` (`sdf.py`).
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, v};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, sub};
use crate::{Cfg, Manifold, Result};
use std::sync::Arc;

/// Cut the field to the base: nothing below 0.6 mm under its top (h), nothing farther than r from its axis.
pub fn clip(f: &mut Field, h: f64, r: f64) {
    f.map(|p, d| {
        let d = d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - r);
        if d == 0.0 { 1e-4 } else { d }
    });
}

/// `clip`, for a field that goes on into the mesher.
pub fn clipped(mut f: Field, h: f64, r: f64) -> Field {
    clip(&mut f, h, r);
    f
}

/// The solid without its parts of at most `least` mm3.
pub fn parts_over(m: Manifold, least: f64) -> Manifold {
    let mut all = m.decompose();
    if all.len() > 1 {
        all.retain(|p| p.volume() > least);
    }
    Manifold::batch_union(&all)
}

/// The solid without crumbs: its parts of more than 1 mm3.
pub fn whole(m: Manifold) -> Manifold {
    parts_over(m, 1.0)
}

/// The figure in the field, clipped, without crumbs, joined with a textured base.
pub fn on_base(cfg: &Cfg, f: Field, diam: f64, style: Style, seed: u64) -> Result<Manifold> {
    let (_, h, r_top) = base_dims(diam);
    let mut all = clipped(f, h, r_top - 0.3).to_solid()?.decompose();
    if all.len() > 1 {
        all.retain(|p| p.volume() > 1.0);
    }
    all.push(textured_base(diam, style, seed, cfg)?);
    Ok(Manifold::batch_union(&all))
}

/// Without the crumbs: only the parts of more than `min` mm3, unless there is just one.
pub fn over(m: Manifold, min: f64) -> Manifold {
    let mut all = m.decompose();
    if all.len() < 2 {
        return m;
    }
    all.retain(|p| p.volume() > min);
    Manifold::batch_union(&all)
}

/// The largest connected part. An error if another one has more than `crumb` mm3: something has come loose.
pub fn one_piece(m: Manifold, crumb: f64) -> Result<Manifold> {
    let mut all = m.decompose();
    all.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    match all.get(1) {
        Some(p) if p.volume() > crumb => Err(format!("detached piece of {:.2} mm3 at {:?}", p.volume(), p.bounding_box()).into()),
        _ => Ok(all.swap_remove(0)),
    }
}

/// The parts with blend radius k for all but the first one.
pub fn soft_rest(mut ops: Vec<Op>, k: f64) -> Vec<Op> {
    ops.iter_mut().skip(1).for_each(|o| o.k = k);
    ops
}

/// Height of the highest grid node inside the field.
pub fn top_of(f: &Field) -> f64 {
    let nz = f.n[2];
    f.lo[2] + f.h * (0..nz).rev().find(|k| f.d[*k..].iter().step_by(nz).any(|d| *d < 0.0)).unwrap_or(0) as f64
}

/// The largest connected part.
pub fn largest(m: Manifold) -> Manifold {
    m.decompose().into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).unwrap_or(m)
}

/// a, a + step, ... below (or, for a negative step, above) b (`np.arange`).
pub fn arange(a: f64, b: f64, step: f64) -> impl Iterator<Item = f64> + Clone {
    (0..((b - a) / step).ceil().max(0.0) as usize).map(move |i| a + step * i as f64)
}

/// Flat elliptical plate in the plane (u, v) through c with normal n: half axes a and b, half thickness t.
pub fn flat_ellipse(c: V3, u: V3, v: V3, n: V3, a: f64, b: f64, t: f64) -> impl Prim {
    let m = V3::splat(a.max(b) + t + 0.2);
    let plate = move |p: V3| {
        let q = p - c;
        let e = (q.dot(u) / a).hypot(q.dot(v) / b) - 1.0;
        (e * a.min(b)).max(q.dot(n).abs() - t)
    };
    Func(plate, c - m, c + m)
}

/// A long tube as several tubes of at most n segments, so each is evaluated only near itself. Blend them with a small k.
pub fn tube_chunks(pts: &[V3], rs: &[f64], n: usize, exact: bool) -> Vec<Tube> {
    (0..pts.len() - 1)
        .step_by(n)
        .map(|i| {
            let j = (i + n).min(pts.len() - 1);
            Tube::new(&pts[i..=j], &rs[i..=j], exact)
        })
        .collect()
}

/// Flat blade along the line pts in the plane with normal n: half width hw[i] at pts[i], thickness t, rounded edges.
pub struct Blade {
    pts: Vec<V3>,
    hw: Vec<f64>,
    t: f64,
    n: V3,
    round: f64,
}

impl Blade {
    pub fn new(pts: &[V3], hw: &[f64], t: f64, n: V3) -> Blade {
        let round = 0.8 * (0.5 * t).min(0.25);
        Blade { pts: pts.to_vec(), hw: hw.iter().map(|w| w.max(round + 0.02)).collect(), t, n: n.unit(), round }
    }
}

impl Prim for Blade {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.hw.iter().fold(self.t, |a, b| a.max(*b)) + 0.05);
        let (lo, hi) = self.pts.iter().fold((self.pts[0], self.pts[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let flat = |q: V3| q - self.n * q.dot(self.n);
        let thick = (p - self.pts[0]).dot(self.n).abs() - (0.5 * self.t - self.round);
        let wide = (1..self.pts.len()).fold(1.0e3f64, |d, i| {
            let (a, ab) = (self.pts[i - 1], flat(self.pts[i] - self.pts[i - 1]));
            let u = ((p - a).dot(ab) / (ab.dot(ab) + 1e-12)).clamp(0.0, 1.0);
            let w = self.hw[i - 1] + (self.hw[i] - self.hw[i - 1]) * u - self.round;
            d.min(flat(p - a - ab * u).len() - w)
        });
        wide.max(0.0).hypot(thick.max(0.0)) + wide.max(thick).min(0.0) - self.round
    }
}

/// Mushroom of size s standing on base (`mushroom_ops` in `folk.py`): a stem with a skirt ring, a domed cap with gills.
pub fn mushroom(cfg: &Cfg, base: V3, up: V3, s: f64) -> Vec<Op> {
    mushroom_sized(cfg, base, up, s, 0.9, 1.0)
}

/// `mushroom` with the radius of its cap and the length of its stem.
pub fn mushroom_sized(cfg: &Cfg, base: V3, up: V3, s: f64, cap: f64, stem: f64) -> Vec<Op> {
    let u = up.unit();
    let (top, m, rf) = (base + u * stem * s, basis(u, v(1.0, 0.0, 0.0)), |r: f64| cfg.r_feature(r * s));
    vec![
        add(Cone(base, top, rf(0.32), rf(0.26)), 0.05),
        add(Ellipsoid(top + u * 0.12 * s, v(cap, cap, (0.48 * cap).max(0.42)) * s, m), 0.1),
        sub(Ellipsoid(top - u * 0.32 * s, v(cap * 0.62, cap * 0.62, 0.16 * cap) * s, m), 0.05),
        add(Cone(top - u * 0.35 * s, top + u * 0.05 * s, rf(0.26), rf(0.26)), 0.05),
    ]
}

/// Places parts given in a local frame: world = c + r * local * s.
#[derive(Clone, Copy)]
pub struct Local {
    pub c: V3,
    pub r: M3,
    pub s: f64,
}

impl Local {
    pub fn p(&self, q: V3) -> V3 {
        self.c + self.r * q * self.s
    }
    pub fn sphere(&self, q: V3, r: f64) -> Sphere {
        Sphere(self.p(q), r * self.s)
    }
    pub fn ell(&self, q: V3, radii: V3, m: M3) -> Ellipsoid {
        Ellipsoid(self.p(q), radii * self.s, self.r * m)
    }
    pub fn cone(&self, a: V3, b: V3, ra: f64, rb: f64) -> Cone {
        Cone(self.p(a), self.p(b), ra * self.s, rb * self.s)
    }
    pub fn cuboid(&self, q: V3, e: V3, round: f64, m: M3) -> Cuboid {
        Cuboid(self.p(q), e * self.s, round * self.s, self.r * m)
    }
}

/// Length of the line up to each of its points (`arclen`).
pub fn arclen(pts: &[V3]) -> Vec<f64> {
    let mut s = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        s[i] = s[i - 1] + (pts[i] - pts[i - 1]).len();
    }
    s
}

/// Change from point to point, central inside and one-sided at the ends (`np.gradient(pts, axis=0)`).
pub fn gradient(pts: &[V3]) -> Vec<V3> {
    let n = pts.len() - 1;
    (0..=n).map(|i| (pts[(i + 1).min(n)] - pts[i.saturating_sub(1)]) / if i == 0 || i == n { 1.0 } else { 2.0 }).collect()
}

/// Tangents and a rotation-minimizing pair of normals along the line (`frames` in `candy.py`).
pub fn frames(pts: &[V3]) -> (Vec<V3>, Vec<V3>, Vec<V3>) {
    let t: Vec<V3> = gradient(pts).into_iter().map(V3::unit).collect();
    let mut n = t[0].cross(v(0.31, 0.52, 0.8)).unit();
    let ns: Vec<V3> = t
        .iter()
        .map(|&t| {
            n = (n - t * n.dot(t)).unit();
            n
        })
        .collect();
    let bs = t.iter().zip(&ns).map(|(t, n)| t.cross(*n)).collect();
    (t, ns, bs)
}

/// The point nearest to p: its index and distance (`cKDTree.query`; the first one on a tie).
pub fn nearest(pts: &[V3], p: V3) -> (usize, f64) {
    let near = pts.iter().enumerate().fold((0, f64::INFINITY), |(j, b), (i, q)| {
        let d = (p - *q).dot(p - *q);
        if d < b { (i, d) } else { (j, b) }
    });
    (near.0, near.1.sqrt())
}

/// 0 at a, 1 at b, eased between them; a may be the larger one.
pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 1 inside the capsules (a, b, r), 0 from 0.8 mm outside them (`capsule_weight` in `canine.py`).
pub fn capsule_weight(p: V3, caps: &[(V3, V3, f64)]) -> f64 {
    caps.iter().fold(0.0, |w, &(a, b, r)| w.max(smoothstep(r + 0.8, r - 0.2, Cone(a, b, 0.0, 0.0).at(p))))
}

/// Relief of a cracked crust: slabby lumps, and fissures where a second noise crosses zero (`crust_fn` in `magma_mephit.py`).
pub fn crust(seed: u64, amp: f64, crack: f64, cell: f64) -> impl Fn(V3) -> f64 + Send + Sync + Clone + 'static {
    let n = Arc::new([Noise3::new(cell, seed), Noise3::new(cell * 0.55, seed + 1), Noise3::new(0.3, seed + 2)]);
    move |p| {
        let lump = amp * (n[0].at(p) * 1.6).clamp(-1.0, 1.0) * 0.5 + 0.02 * n[2].at(p);
        lump + crack * (1.0 - n[1].at(p).abs() / 0.09).clamp(0.0, 1.0)
    }
}

/// Leaf lying at c with normal nrm, pointing along ax: a flat blade with a midrib and a tip (`_leaf` in `vine_blight.py`).
pub fn leaf(cfg: &Cfg, c: V3, nrm: V3, ax: V3, size: f64) -> [Op; 2] {
    let (n, sd) = (nrm.unit(), nrm.unit().cross(ax.unit()).unit());
    let ax = sd.cross(n);
    let t = cfg.pick(0.36, 0.5);
    [
        add(Ellipsoid(c + ax * size * 0.8, v(size * 0.55, size, t), M3([sd, ax, n])), 0.06),
        add(Cone(c, c + ax * size * 1.8, t * 0.9, cfg.r_feature(0.2)), 0.04),
    ]
}

/// Sum of noises, each times its amplitude, as a function that parts can keep: `Displace(p, grain([(0.05, &nz)]), 0.05)`.
pub fn grain<const N: usize>(parts: [(f64, &Arc<Noise3>); N]) -> impl Fn(V3) -> f64 + Send + Sync + Clone + 'static {
    let parts = parts.map(|(a, n)| (a, n.clone()));
    move |p| parts.iter().map(|(a, n)| a * n.at(p)).sum()
}

/// Without the loose parts: only those of more than `min` mm3 that reach below z, unless there is just one.
pub fn grounded(m: Manifold, min: f64, z: f64) -> Manifold {
    let all = m.decompose();
    if all.len() < 2 {
        return m;
    }
    Manifold::batch_union(
        &all.into_iter().filter(|q| q.volume() > min && q.bounding_box().is_some_and(|b| b.min()[2] < z)).collect::<Vec<_>>(),
    )
}

/// Coefficients, constant term first, of the polynomial of degree N - 1 that fits the points (x, y) best (`np.polyfit`).
pub fn polyfit<const N: usize>(points: impl Iterator<Item = (f64, f64)>) -> [f64; N] {
    let mut a = [[0.0; N]; N];
    let mut b = [0.0; N];
    for (x, y) in points {
        for i in 0..N {
            b[i] += y * x.powi(i as i32);
            (0..N).for_each(|j| a[i][j] += x.powi((i + j) as i32));
        }
    }
    for i in 0..N {
        let p = (i..N).max_by(|&p, &q| a[p][i].abs().total_cmp(&a[q][i].abs())).unwrap_or(i);
        a.swap(i, p);
        b.swap(i, p);
        for r in 0..N {
            if r != i {
                let f = a[r][i] / a[i][i];
                (i..N).for_each(|c| a[r][c] -= f * a[i][c]);
                b[r] -= f * b[i];
            }
        }
    }
    std::array::from_fn(|i| b[i] / a[i][i])
}

/// Value at x of a polynomial, constant term first.
pub fn polyval(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |s, c| s * x + c)
}

/// Smooth line through samples: the cubic that fits them best, at n points.
pub fn cubic_line(pts: &[V3], n: usize) -> Vec<V3> {
    let last = (pts.len() - 1) as f64;
    let co: [[f64; 4]; 3] = std::array::from_fn(|k| polyfit(pts.iter().enumerate().map(|(i, p)| (i as f64 / last, p[k]))));
    (0..n).map(|i| V3(co.map(|c| polyval(&c, i as f64 / (n - 1) as f64)))).collect()
}

/// Closed line with each point moved to the mean of itself and its `n` neighbors on each side.
pub fn smooth_loop(ring: &[V3], n: usize) -> Vec<V3> {
    let m = ring.len();
    (0..m)
        .map(|i| (0..=2 * n).map(|k| ring[(i + m + k - n) % m]).fold(V3::default(), |a, b| a + b) / (2 * n + 1) as f64)
        .collect()
}

/// Scattered points for lookups of the nearest ones (`cKDTree`).
pub struct Sites {
    pub pts: Vec<V3>,
    cell: f64,
    lo: V3,
    n: [i64; 3],
    /// The points of cell i are `order[start[i]..start[i + 1]]`.
    start: Vec<usize>,
    order: Vec<usize>,
}

impl Sites {
    /// cell: about the distance between neighboring points.
    pub fn new(pts: Vec<V3>, cell: f64) -> Sites {
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), q| (a.min(*q), b.max(*q)));
        let n = std::array::from_fn(|k| ((hi[k] - lo[k]) / cell) as i64 + 1);
        let at = |q: &V3| (0..3).fold(0, |i, k| i * n[k] as usize + ((q[k] - lo[k]) / cell) as usize);
        let mut order: Vec<usize> = (0..pts.len()).collect();
        order.sort_by_key(|&i| at(&pts[i]));
        let mut start = vec![0; (n[0] * n[1] * n[2]) as usize + 1];
        pts.iter().for_each(|q| start[at(q) + 1] += 1);
        (1..start.len()).for_each(|i| start[i] += start[i - 1]);
        Sites { pts, cell, lo, n, start, order }
    }
    /// The K nearest points, nearest first: index and distance. Points beyond `reach` may be missed (infinitely far then).
    pub fn nearest<const K: usize>(&self, p: V3, reach: f64) -> [(usize, f64); K] {
        let c: [i64; 3] = std::array::from_fn(|k| ((p[k] - self.lo[k]) / self.cell).floor() as i64);
        let mut best = [(0, f64::INFINITY); K];
        for ring in 0..=(reach / self.cell).ceil() as i64 {
            let span = |k: usize| (c[k] - ring).max(0)..=(c[k] + ring).min(self.n[k] - 1);
            for i in span(0) {
                for j in span(1) {
                    let side = (i - c[0]).abs() == ring || (j - c[1]).abs() == ring;
                    let row = span(2).filter(|k| side || (k - c[2]).abs() == ring);
                    for k in row {
                        let q = ((i * self.n[1] + j) * self.n[2] + k) as usize;
                        for &o in &self.order[self.start[q]..self.start[q + 1]] {
                            let d = (p - self.pts[o]).dot(p - self.pts[o]);
                            if d < best[K - 1].1 {
                                let at = best.partition_point(|b| b.1 <= d);
                                best[at..].rotate_right(1);
                                best[at] = (o, d);
                            }
                        }
                    }
                }
            }
            // whatever is in the next ring is at least this far
            if best[K - 1].1 <= (ring as f64 * self.cell).powi(2) {
                break;
            }
        }
        best.map(|(i, d)| (i, d.sqrt()))
    }
}

/// A dense set of points as a solid: everything nearer than `half` to one of them. The distance is exact up to `reach` from
/// the points, constant beyond.
pub struct Cloud {
    pts: Vec<V3>,
    half: f64,
    reach: f64,
    lo: V3,
    n: [usize; 3],
    /// The points of cell i are `pts[start[i]..start[i + 1]]`.
    start: Vec<usize>,
}

impl Cloud {
    pub fn new(mut pts: Vec<V3>, half: f64, reach: f64) -> Cloud {
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), q| (a.min(*q), b.max(*q)));
        let n = std::array::from_fn(|k| ((hi[k] - lo[k]) / Self::CELL) as usize + 1);
        let mut cloud = Cloud { pts: Vec::new(), half, reach, lo, n, start: vec![0; n[0] * n[1] * n[2] + 1] };
        pts.sort_by_cached_key(|q| cloud.cell(*q));
        pts.iter().for_each(|q| {
            let i = cloud.cell(*q);
            cloud.start[i + 1] += 1;
        });
        (1..cloud.start.len()).for_each(|i| cloud.start[i] += cloud.start[i - 1]);
        cloud.pts = pts;
        cloud
    }
    const CELL: f64 = 0.7;
    fn cell(&self, p: V3) -> usize {
        let [i, j, k] = std::array::from_fn(|a| ((p[a] - self.lo[a]) / Self::CELL) as usize);
        (i * self.n[1] + j) * self.n[2] + k
    }
}

impl Prim for Cloud {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.pts.iter().fold((self.pts[0], self.pts[0]), |(a, b), q| (a.min(*q), b.max(*q)));
        (lo - V3::splat(self.half), hi + V3::splat(self.half))
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = self.reach;
        // a small box first, then the box that can still hold a nearer point
        for reach in [Self::CELL, self.reach] {
            let r = best.min(reach);
            let side = |a: usize| {
                let at = |x: f64| ((x - self.lo[a]) / Self::CELL).floor().clamp(-1.0, self.n[a] as f64);
                (at(p[a] - r).max(0.0) as usize, (at(p[a] + r) + 1.0).clamp(0.0, self.n[a] as f64) as usize)
            };
            let ((i0, i1), (j0, j1), (k0, k1)) = (side(0), side(1), side(2));
            for i in i0..i1 {
                for j in j0..j1.max(j0) {
                    if k0 < k1 {
                        let row = (i * self.n[1] + j) * self.n[2];
                        let near = &self.pts[self.start[row + k0]..self.start[row + k1]];
                        best = near.iter().fold(best * best, |b, q| b.min((p - *q).dot(p - *q))).sqrt();
                    }
                }
            }
            if best <= Self::CELL {
                break;
            }
        }
        best - self.half
    }
}

/// The columns of m in another order.
pub fn reorder(m: M3, order: [usize; 3]) -> M3 {
    M3(order.map(|i| m.0[i]))
}
