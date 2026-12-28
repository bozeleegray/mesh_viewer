//! Distance functions as values that are combined before they are meshed: the kernel of the baseline figures
//! (`dnd-minis/src/sdf.py`) with the relief of `surface.py`.
use crate::Result;
use crate::geom::{M3, UP, V3, interp, linspace, v};
use crate::sdf::{Field, smax, smin};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;
use std::sync::Arc;

/// Distance beyond which a part has no effect.
const BAND: f64 = 4.0;

type Fun = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

/// A distance function with the box round its solid.
#[derive(Clone)]
pub struct Node {
    f: Fun,
    lo: V3,
    hi: V3,
}

impl Node {
    pub fn new(lo: V3, hi: V3, f: impl Fn(V3) -> f64 + Send + Sync + 'static) -> Node {
        Node { f: Arc::new(f), lo, hi }
    }
    pub fn at(&self, p: V3) -> f64 {
        (self.f)(p)
    }
    fn near(&self, p: V3, m: f64) -> bool {
        (0..3).all(|i| p[i] >= self.lo[i] - m && p[i] <= self.hi[i] + m)
    }
    /// Moved and turned: from local axes m at the origin to m at t.
    pub fn placed(self, m: M3, t: V3) -> Node {
        let (mid, half) = ((self.lo + self.hi) / 2.0, (self.hi - self.lo) / 2.0);
        let (c, e) = (m * mid + t, m.extent(half));
        Node::new(c - e, c + e, move |p| self.at(m.inv(p - t)))
    }
    pub fn scaled(self, s: f64) -> Node {
        Node::new(self.lo * s, self.hi * s, move |p| self.at(p / s) * s)
    }
    /// Grown by r.
    pub fn grown(self, r: f64) -> Node {
        let m = V3::splat(r.max(0.0));
        Node::new(self.lo - m, self.hi + m, move |p| self.at(p) - r)
    }
    /// A skin of thickness t on the surface.
    pub fn shell(self, t: f64) -> Node {
        let m = V3::splat(t);
        Node::new(self.lo - m, self.hi + m, move |p| self.at(p).abs() - t / 2.0)
    }
    /// The surface moved outward by g, which is at most amp.
    pub fn relief(self, amp: f64, g: impl Fn(V3) -> f64 + Send + Sync + 'static) -> Node {
        let m = V3::splat(amp);
        Node::new(self.lo - m, self.hi + m, move |p| {
            let d = self.at(p);
            if d.abs() < amp * 2.0 + 0.05 { d - g(p) } else { d }
        })
    }
    /// Bent: the point p of the result is the point g(p) of this solid, at most m away.
    pub fn bent(self, m: f64, g: impl Fn(V3) -> V3 + Send + Sync + 'static) -> Node {
        let m = V3::splat(m);
        Node::new(self.lo - m, self.hi + m, move |p| self.at(g(p)))
    }
    pub fn moved(self, t: V3) -> Node {
        Node::new(self.lo + t, self.hi + t, move |p| self.at(p - t))
    }
    /// The mirror image in x.
    pub fn mirrored(self) -> Node {
        let flip = |p: V3| v(-p[0], p[1], p[2]);
        let (a, b) = (flip(self.lo), flip(self.hi));
        Node::new(a.min(b), a.max(b), move |p| self.at(flip(p)))
    }
    pub fn and(self, o: Node) -> Node {
        Node::new(self.lo.max(o.lo), self.hi.min(o.hi), move |p| self.at(p).max(o.at(p)))
    }
    /// Without the cutters; k rounds the edges.
    pub fn minus(self, cutters: Vec<Node>, k: f64) -> Node {
        let cut = join(cutters, 0.0);
        Node::new(self.lo, self.hi, move |p| {
            let d = self.at(p);
            if cut.near(p, BAND + k) { smax(d, -cut.at(p), k) } else { d }
        })
    }
    /// The solid, meshed with voxels of this size; on FDM all surfaces are 0.2 mm farther out.
    pub fn solid(self, cfg: &Cfg, voxel: f64) -> Result<Manifold> {
        let n = if cfg.fdm { self.grown(0.2) } else { self };
        let m = V3::splat(3.0 * voxel);
        let mut f = Field::new(n.lo - m, n.hi + m, voxel);
        f.map(|p, _| n.at(p));
        f.to_solid()
    }
}

/// Smooth union with the blend k. More than eight parts are split along their longest extent, as in the original.
pub fn join(mut nodes: Vec<Node>, k: f64) -> Node {
    if nodes.len() == 1 {
        return nodes.remove(0);
    }
    if nodes.len() > 8 {
        let mid = |n: &Node| (n.lo + n.hi) / 2.0;
        let far = V3::splat(f64::INFINITY);
        let (lo, hi) = nodes.iter().fold((far, -far), |(lo, hi), n| (lo.min(mid(n)), hi.max(mid(n))));
        let e = hi - lo;
        let axis = (0..3).fold(0, |a, i| if e[i] > e[a] { i } else { a });
        nodes.sort_by(|a, b| mid(a)[axis].total_cmp(&mid(b)[axis]));
        let rest = nodes.split_off(nodes.len() / 2);
        nodes = vec![join(nodes, k), join(rest, k)];
    }
    let far = V3::splat(f64::INFINITY);
    let (lo, hi) = nodes.iter().fold((far, -far), |(lo, hi), n| (lo.min(n.lo), hi.max(n.hi)));
    Node::new(lo, hi, move |p| nodes.iter().filter(|n| n.near(p, BAND + k)).fold(BAND, |d, n| smin(d, n.at(p), k)))
}

pub fn sphere(c: V3, r: f64) -> Node {
    Node::new(c - V3::splat(r), c + V3::splat(r), move |p| (p - c).len() - r)
}

pub fn ellipsoid(c: V3, r: V3) -> Node {
    Node::new(c - r, c + r, move |p| {
        let q = (p - c).zip(r, |a, b| a / b);
        let k0 = q.len();
        k0 * (k0 - 1.0) / (q.zip(r, |a, b| a / b).len() + 1e-12)
    })
}

pub fn ellipsoid_on(c: V3, r: V3, m: M3) -> Node {
    ellipsoid(V3::default(), r).placed(m, c)
}

/// The hull of two balls.
pub fn capsule(a: V3, b: V3, ra: f64, rb: f64) -> Node {
    let ba = b - a;
    let l2 = ba.dot(ba);
    if l2 < 1e-12 {
        return sphere(a, ra.max(rb));
    }
    if (ra - rb).abs() >= l2.sqrt() * 0.999 {
        return if ra > rb { sphere(a, ra) } else { sphere(b, rb) };
    }
    let rr = ra - rb;
    let (a2, il2) = (l2 - rr * rr, 1.0 / l2);
    let lo = (a - V3::splat(ra)).min(b - V3::splat(rb));
    let hi = (a + V3::splat(ra)).max(b + V3::splat(rb));
    Node::new(lo, hi, move |p| {
        let pa = p - a;
        let y = pa.dot(ba);
        let z = y - l2;
        let q = pa * l2 - ba * y;
        let x2 = q.dot(q);
        let (y2, z2) = (y * y * l2, z * z * l2);
        let k = rr.signum() * rr * rr * x2;
        if z.signum() * a2 * z2 > k {
            (x2 + z2).sqrt() * il2 - rb
        } else if y.signum() * a2 * y2 < k {
            (x2 + y2).sqrt() * il2 - ra
        } else {
            ((x2 * a2 * il2).max(0.0).sqrt() + y * rr) * il2 - ra
        }
    })
}

/// A smooth curve through the points, n steps from one to the next.
pub fn curve(p: &[V3], n: usize) -> Vec<V3> {
    let last = p.len() - 1;
    if p.len() < 3 {
        return linspace(0.0, 1.0, n + 1).map(|t| p[0] + (p[last] - p[0]) * t).collect();
    }
    let ext = [&[p[0] * 2.0 - p[1]], p, &[p[last] * 2.0 - p[last - 1]]].concat();
    let mut out = Vec::new();
    for w in ext.windows(4) {
        for i in 0..n {
            let t = i as f64 / n as f64;
            let (a, b) = (w[0] * 2.0 - w[1] * 5.0 + w[2] * 4.0 - w[3], w[1] * 3.0 - w[0] - w[2] * 3.0 + w[3]);
            out.push((w[1] * 2.0 + (w[2] - w[0]) * t + a * (t * t) + b * (t * t * t)) * 0.5);
        }
    }
    out.push(p[last]);
    out
}

/// Tube along a smooth curve through the points; r is the radius at 0..1 of its samples.
pub fn tube_by(pts: &[V3], n: usize, r: impl Fn(f64) -> f64) -> Node {
    let p = curve(pts, n);
    let m = (p.len() - 1) as f64;
    join(p.windows(2).enumerate().map(|(i, w)| capsule(w[0], w[1], r(i as f64 / m), r((i + 1) as f64 / m))).collect(), 0.0)
}

/// Tube with straight pieces from point to point and one radius for each.
pub fn bent_rod(pts: &[V3], rs: &[f64]) -> Node {
    join((1..pts.len()).map(|i| capsule(pts[i - 1], pts[i], rs[i - 1], rs[i])).collect(), 0.0)
}

/// `tube_by` with one radius for each point.
pub fn tube(pts: &[V3], rs: &[f64], n: usize) -> Node {
    let at: Vec<f64> = linspace(0.0, 1.0, rs.len()).collect();
    tube_by(pts, n, |t| interp(t, &at, rs))
}

/// Box of half size e with rounded edges.
pub fn block(c: V3, e: V3, round: f64) -> Node {
    Node::new(c - e, c + e, move |p| {
        let q = (p - c).abs() - (e - V3::splat(round));
        q.max(V3::default()).len() + q[0].max(q[1]).max(q[2]).min(0.0) - round
    })
}

pub fn block_on(c: V3, e: V3, m: M3, round: f64) -> Node {
    block(V3::default(), e, round).placed(m, c)
}

fn edge(a: f64, b: f64) -> f64 {
    a.max(b).min(0.0) + a.max(0.0).hypot(b.max(0.0))
}

/// Cylinder with flat ends from a to b.
pub fn cylinder(a: V3, b: V3, r: f64, round: f64) -> Node {
    let hh = (b - a).len() / 2.0;
    let e = v(r, r, hh);
    Node::new(-e, e, move |p| edge(p[0].hypot(p[1]) - (r - round), p[2].abs() - (hh - round)) - round)
        .placed(axes(b - a), (a + b) / 2.0)
}

/// Upright cone with flat ends from a (radius ra) up to b (radius rb).
pub fn frustum(a: V3, b: V3, ra: f64, rb: f64) -> Node {
    let h = (b - a).len();
    let m = ra.max(rb);
    let outline = [[0.0, 0.0], [ra, 0.0], [rb, h], [0.0, h]];
    Node::new(v(-m, -m, 0.0), v(m, m, h), move |p| polygon([p[0].hypot(p[1]), p[2]], &outline)).placed(axes(b - a), a)
}

pub fn torus(c: V3, big: f64, small: f64, axis: V3) -> Node {
    let e = v(big + small, big + small, small);
    Node::new(-e, e, move |p| (p[0].hypot(p[1]) - big).hypot(p[2]) - small).placed(axes(axis), c)
}

/// Everything near the figure between two heights.
pub fn slab(z0: f64, z1: f64) -> Node {
    block(v(0.0, 0.0, (z0 + z1) / 2.0), v(40.0, 40.0, (z1 - z0) / 2.0), 0.0)
}

/// What lies behind the plane.
pub fn plane(c: V3, n: V3) -> Node {
    let n = n.unit();
    Node::new(V3::splat(-1e3), V3::splat(1e3), move |p| (p - c).dot(n))
}

/// Signed distance from a polygon.
fn polygon(q: [f64; 2], poly: &[[f64; 2]]) -> f64 {
    let mut d = (q[0] - poly[0][0]).powi(2) + (q[1] - poly[0][1]).powi(2);
    let mut s = 1.0;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let e = [poly[j][0] - poly[i][0], poly[j][1] - poly[i][1]];
        let w = [q[0] - poly[i][0], q[1] - poly[i][1]];
        let t = ((w[0] * e[0] + w[1] * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0.0, 1.0);
        d = d.min((w[0] - e[0] * t).powi(2) + (w[1] - e[1] * t).powi(2));
        let c = [q[1] >= poly[i][1], q[1] < poly[j][1], e[0] * w[1] > e[1] * w[0]];
        if c == [true; 3] || c == [false; 3] {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// Polygon (x, y of the axes m) of the thickness t along their z, edges rounded.
pub fn prism(poly: &[[f64; 2]], t: f64, m: M3, c: V3, round: f64) -> Node {
    let poly = poly.to_vec();
    let far = f64::INFINITY;
    let (lo, hi) = poly
        .iter()
        .fold(([far; 2], [-far; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let hz = t / 2.0 - round;
    Node::new(v(lo[0], lo[1], -t / 2.0), v(hi[0], hi[1], t / 2.0), move |p| {
        edge(polygon([p[0], p[1]], &poly) + round, p[2].abs() - hz) - round
    })
    .placed(m, c)
}

/// Axes of a polygon that is drawn in x and z and thick along y.
pub const UPRIGHT: M3 = M3([v(1.0, 0.0, 0.0), UP, v(0.0, 1.0, 0.0)]);

/// Polygon in x and z of the thickness t round the plane at y.
pub fn plate(poly: &[[f64; 2]], t: f64, y: f64, round: f64) -> Node {
    prism(poly, t, UPRIGHT, v(0.0, y, 0.0), round)
}

/// Solid that a closed outline (radius, height) sweeps round the vertical through c.
pub fn turned(outline: &[[f64; 2]], c: V3) -> Node {
    let poly = outline.to_vec();
    let r = poly.iter().fold(0.0, |r: f64, p| r.max(p[0]));
    let (lo, hi) = poly.iter().fold((f64::INFINITY, -f64::INFINITY), |(lo, hi), p| (p[1].min(lo), p[1].max(hi)));
    Node::new(v(-r, -r, lo), v(r, r, hi), move |p| polygon([p[0].hypot(p[1]), p[2]], &poly)).moved(c)
}

/// Rotation about an axis through the origin.
pub fn turn(axis: V3, deg: f64) -> M3 {
    let a = axis.unit();
    let (s, c) = deg.to_radians().sin_cos();
    M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), UP].map(|e| e * c + a.cross(e) * s + a * (a.dot(e) * (1.0 - c))))
}

/// Axes with z along `z` and x as close as possible to `hint`.
pub fn axes_to(z: V3, hint: V3) -> M3 {
    let z = z.unit();
    let square = |x: V3| x - z * x.dot(z);
    let x = [hint, v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0)].into_iter().map(square).find(|x| x.len() >= 1e-6).unwrap_or(hint).unit();
    M3([x, z.cross(x), z])
}

pub fn axes(z: V3) -> M3 {
    axes_to(z, v(1.0, 0.0, 0.0))
}

fn hash(x: i64, y: i64, z: i64, seed: i64) -> f64 {
    const LOW: i64 = 0xFFFF_FFFF;
    let mix = |h: i64, by: i64| h.wrapping_mul(by) & LOW;
    let mut h =
        (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791) ^ seed.wrapping_mul(2_654_435_761))
            & LOW;
    h = mix(h ^ (h >> 15), 2_246_822_519);
    h = mix(h ^ (h >> 13), 3_266_489_917);
    h ^= h >> 16;
    (h & 0xFF_FFFF) as f64 / 0xFF_FFFF as f64
}

/// Smooth value noise from 0 to 1 on a grid of 1 mm.
pub fn value_noise(p: V3, seed: i64) -> f64 {
    let i = p.0.map(|a| a.floor() as i64);
    let u = p.0.map(|a| {
        let f = a - a.floor();
        f * f * (3.0 - 2.0 * f)
    });
    let w = |a: usize, d: i64| if d == 1 { u[a] } else { 1.0 - u[a] };
    let mut sum = 0.0;
    for c in 0..8 {
        let [x, y, z] = [c >> 2 & 1, c >> 1 & 1, c & 1];
        sum += w(0, x) * w(1, y) * w(2, z) * hash(i[0] + x, i[1] + y, i[2] + z, seed);
    }
    sum
}

/// Octaves of `value_noise`, from 0 to 1.
pub fn fractal(p: V3, octaves: i64, seed: i64) -> f64 {
    let (mut sum, mut amp, mut norm) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += amp * value_noise(p * f64::from(1 << o), seed + o * 17);
        norm += amp;
        amp *= 0.5;
    }
    sum / norm
}

/// Coordinates round an axis: the angle from `front`, the distance down the axis.
pub fn round_axis(o: V3, axis: V3, front: V3) -> impl Fn(V3) -> (f64, f64) + Copy {
    let a = axis.unit();
    let r = front - a * front.dot(a);
    let e1 = if r.len() < 1e-6 { v(1.0, 0.0, 0.0) - a * a[0] } else { r }.unit();
    let e2 = a.cross(e1);
    move |p| {
        let q = p - o;
        (q.dot(e2).atan2(q.dot(e1)), -q.dot(a))
    }
}

/// n hanging folds round an axis that start `top` below o and are deepest `length` farther down.
pub fn folds(o: V3, axis: V3, n: f64, amp: f64, top: f64, length: f64) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    blown_folds(o, axis, n, amp, top, length, 0.0)
}

/// `folds` that turn round the axis by `wind` for each mm down.
pub fn blown_folds(
    o: V3,
    axis: V3,
    n: f64,
    amp: f64,
    top: f64,
    length: f64,
    wind: f64,
) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    let uv = round_axis(o, axis, v(0.0, -1.0, 0.0));
    move |p| {
        let (th, down) = uv(p);
        let th = th + wind * down;
        let s = ((down - top) / length).clamp(0.0, 1.0);
        let wob = 1.2 * (value_noise(v(th * 1.5, down * 0.25, 0.0), 5) - 0.5);
        let f = 0.5 + 0.5 * (n * th + wob * 3.0 + 0.7 * (down * 0.4).sin()).sin();
        amp * (0.25 + 0.75 * s.powf(0.8)) * f.powf(1.4)
    }
}

/// Grain lines along the wood from a to b.
pub fn wood(a: V3, b: V3, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let ax = (b - a).unit();
    move |p| {
        let q = p - a;
        let t = q.dot(ax);
        let across = (q - ax * t) * 6.0;
        // the original adds the place along the wood as a fourth coordinate, which its noise does not read
        amp * (0.5 + 0.5 * (fractal(across, 2, 7) * 30.0).sin())
    }
}

/// Leather wound round a grip that starts at a.
pub fn wrap(a: V3, b: V3, pitch: f64, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let uv = round_axis(a, b - a, v(1.0, 0.0, 0.0));
    move |p| {
        let (th, down) = uv(p);
        amp * (PI * (-down / pitch + th / (2.0 * PI))).sin().abs().sqrt()
    }
}
