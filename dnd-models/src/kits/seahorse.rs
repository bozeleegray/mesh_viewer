//! What the seahorses share (Giant Seahorse, Seahorse): the body of bony rings, seven-sided on the trunk and square on the
//! tail, and the rayed fins.
use crate::geom::{modulo, v, V3};
use crate::kits::sculpt::{bump, lerp, spline, step, Local};
use crate::noise::Noise3;
use crate::sdf::{bounds, smax, Func, Prim};
use std::f64::consts::PI;

/// The body as a chain of cross-sections with raised rings and ridges.
#[derive(Clone)]
pub struct Body {
    p: Vec<V3>,
    r: Vec<f64>,
    flat: Vec<f64>,  // half width over half depth
    tail: Vec<f64>,  // 0 on the trunk, 1 on the tail
    side: Vec<V3>,   // its left
    front: Vec<V3>,  // toward the belly
    phase: Vec<f64>, // rings from the nape
    relief: f64,
    /// Rings on the trunk and on the tail.
    rings: (f64, f64),
}

/// Radius of a cross-section with corners at the given angles, 1 at the corners and flat between them.
fn polygon(a: f64, corners: &[f64]) -> f64 {
    let n = corners.len();
    let i = (0..n).find(|&i| a < corners[i]).unwrap_or(0);
    let hi = corners[i] + if a < corners[i] { 0.0 } else { 360.0 };
    let lo = if i == 0 { corners[n - 1] - if a < corners[0] { 360.0 } else { 0.0 } } else { corners[i - 1] };
    let (half, mid) = ((hi - lo) / 2.0, (hi + lo) / 2.0);
    half.to_radians().cos() / (a - mid).to_radians().cos()
}

/// Angles of the ridges from the belly, in degrees, on the trunk and on the tail.
pub const TRUNK: [f64; 7] = [-152.0, -106.0, -54.0, 0.0, 54.0, 106.0, 152.0];
pub const TAIL: [f64; 4] = [-135.0, -45.0, 45.0, 135.0];

impl Body {
    /// keys: center, half depth, half width over half depth, tail share. `side`: its right at the first key, so that
    /// `side` x (down the body) points to the belly. `relief`: height of the rings and ridges, 1 on the Giant Seahorse.
    pub fn new(keys: &[(V3, f64, f64, f64)], n: usize, side: V3, relief: f64, rings: (f64, f64)) -> Body {
        let p = spline(&keys.iter().map(|k| k.0).collect::<Vec<_>>(), n);
        let q = spline(&keys.iter().map(|k| v(k.1, k.2, k.3)).collect::<Vec<_>>(), n);
        let m = p.len();
        let (mut sides, mut fronts, mut phase) = (Vec::new(), Vec::new(), vec![0.0]);
        let mut s = side;
        for i in 0..m {
            let t = (p[(i + 1).min(m - 1)] - p[i.saturating_sub(1)]).unit();
            s = (s - t * s.dot(t)).unit();
            sides.push(s);
            fronts.push(s.cross(t)); // down the body x its left = belly side, see `side`
            if i > 0 {
                phase.push(phase[i - 1] + (p[i] - p[i - 1]).len() / (0.38 * q[i][0] + 1.1));
            }
        }
        // whole numbers of rings on the trunk and on the tail
        let k = (0..m).find(|&i| q[i][2] > 0.5).unwrap_or(m - 1);
        let (a, b) = (phase[k], phase[m - 1] - phase[k]);
        for x in &mut phase {
            *x = if *x <= a { *x / a * rings.0 } else { rings.0 + (*x - a) / b * rings.1 };
        }
        let get = |c: usize| q.iter().map(|x| x[c]).collect::<Vec<_>>();
        Body { r: get(0), flat: get(1), tail: get(2).iter().map(|x| x.clamp(0.0, 1.0)).collect(), p, side: sides, front: fronts, phase, relief, rings }
    }
    /// Direction down the chain at a point.
    fn down(&self, i: usize) -> V3 {
        self.front[i].cross(self.side[i])
    }
    /// Radius toward an angle from the belly (degrees), at a place on the chain.
    fn radius(&self, i: usize, t: f64, a: f64) -> f64 {
        let g = |x: &[f64]| lerp(x[i], x[i + 1], t);
        let (r, tail) = (g(&self.r), g(&self.tail));
        let corner = lerp(polygon(a, &TRUNK), polygon(a, &TAIL), step(0.3, 0.8, tail));
        let ring = modulo(g(&self.phase) + 0.5, 1.0) - 0.5;
        let near = |c: &[f64]| c.iter().map(|x| (modulo(a - x + 180.0, 360.0) - 180.0).abs()).fold(f64::INFINITY, f64::min);
        let ridge = lerp(bump(near(&TRUNK), 15.0), bump(near(&TAIL), 22.0), step(0.3, 0.8, tail));
        let k = self.relief * lerp(0.07 * r + 0.12, 0.05 * r + 0.13, tail);
        r * lerp(1.0, corner, 0.72) + k * (1.5 * (PI * ring).cos().powi(2) + 0.75 * ridge - 0.55)
    }
    /// Ring number at the end of the tail.
    pub fn end(&self) -> f64 {
        self.rings.0 + self.rings.1
    }
    /// Point on the skin and the direction outward and the half depth of the body, at a ring number and an angle from the belly.
    pub fn at(&self, phase: f64, a: f64) -> (V3, V3, f64) {
        let i = (0..self.p.len() - 1).find(|&i| self.phase[i + 1] >= phase).unwrap_or(self.p.len() - 2);
        let t = ((phase - self.phase[i]) / (self.phase[i + 1] - self.phase[i])).clamp(0.0, 1.0);
        let (sn, cs) = a.to_radians().sin_cos();
        let mix = |x: &[V3]| x[i] * (1.0 - t) + x[i + 1] * t;
        let d = mix(&self.front) * cs + mix(&self.side) * (sn * lerp(self.flat[i], self.flat[i + 1], t));
        let r = self.radius(i, t, a);
        (mix(&self.p) + d * r, d.unit(), lerp(self.r[i], self.r[i + 1], t))
    }
}

/// The body with pitted plates between its rings: `body` was made in units of `s` mm with its origin at `c`.
pub struct Skin {
    pub body: Body,
    pub pits: Noise3,
    pub c: V3,
    pub s: f64,
}

impl Prim for Skin {
    fn bbox(&self) -> (V3, V3) {
        let b = &self.body;
        let e = |i: usize| V3::splat(b.r[i] * 1.12 + 0.3 + 1.2 * (b.relief - 1.0).max(0.0));
        let (lo, hi) = bounds((0..b.p.len()).map(|i| (b.p[i] - e(i), b.p[i] + e(i))));
        (self.c + lo * self.s, self.c + hi * self.s)
    }
    fn at(&self, p: V3) -> f64 {
        let (b, p) = (&self.body, (p - self.c) / self.s);
        let (mut best, mut at) = (f64::INFINITY, (0, 0.0));
        for i in 0..b.p.len() - 1 {
            let (d, q) = (b.p[i + 1] - b.p[i], p - b.p[i]);
            let t = (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = (q - d * t).len() - lerp(b.r[i], b.r[i + 1], t);
            if e < best {
                (best, at) = (e, (i, t));
            }
        }
        if best > 3.0 {
            return (best - 0.6) * self.s;
        }
        // slide to the cross-section whose plane holds p: the planes turn evenly along the chain, so rings run through bends
        let (mut i, mut t) = at;
        for _ in 0..6 {
            let (f0, f1) = ((p - b.p[i]).dot(b.down(i)), (p - b.p[i + 1]).dot(b.down(i + 1)));
            if f0 < 0.0 && i > 0 && (p - b.p[i - 1]).dot(b.down(i - 1)) < -f0 * 8.0 {
                i -= 1;
            } else if f1 > 0.0 && i + 2 < b.p.len() {
                i += 1;
            } else {
                t = if f0 - f1 > 1e-9 { (f0 / (f0 - f1)).clamp(0.0, 1.0) } else { t };
                break;
            }
        }
        let c = b.p[i] * (1.0 - t) + b.p[i + 1] * t;
        let q = p - c;
        let mix = |x: &[V3]| x[i] * (1.0 - t) + x[i + 1] * t;
        let flat = lerp(b.flat[i], b.flat[i + 1], t);
        let (x, y) = (q.dot(mix(&b.side)) / flat, q.dot(mix(&b.front)));
        let l = x.hypot(y);
        let r = b.radius(i, t, x.atan2(y).to_degrees());
        // past the ends of the chain the rest of q counts too
        let along = (q.dot(q) - q.dot(mix(&b.side)).powi(2) - y * y).max(0.0).sqrt();
        let pits = 0.075 * b.relief * self.pits.at(p) * step(1.4, 2.6, b.r[i]);
        (l.hypot(along) - r - pits) * lerp(0.72, 0.85, flat) * self.s
    }
}

/// Membrane fin on bony rays. Frame: x across, y outward, z along its foot of half length b; `height`: height of the rays.
#[allow(clippy::too_many_arguments)]
pub fn fin(l: Local, b: f64, len: f64, rays: f64, half: f64, fan: f64, wave: f64, height: f64) -> impl Prim {
    let e = b * (1.0 + fan) + 0.6;
    let c = l.p(0.0, len / 2.0, 0.0);
    let ext = l.r.extent(v(half + wave + 0.6, len / 2.0 + 1.6, e)) * l.s;
    let f = move |p: V3| {
        let q = l.local(p);
        let y = q[1].max(0.0) / len;
        let u = q[2] / (b * (1.0 + fan * y));
        let ray = (u * rays * PI).cos();
        let top = len * (1.0 - u * u).max(0.0).powf(0.42) * (1.0 + 0.05 * ray);
        let x = q[0] - wave * (2.4 * u + 2.0 * y).sin() * y;
        let t = half * lerp(1.12, 0.9, y) + height * ray;
        smax(x.abs() - t, ((q[1] - top) * 0.7).max(-q[1] - 1.1).max((u.abs() - 1.0) * b * 0.8), 0.16) * 0.85 * l.s
    };
    Func(f, c - ext, c + ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The skin passes through the points that `Body::at` gives, at any size and place.
    #[test]
    fn skin_follows_its_body() {
        let keys = [(v(0.0, 0.0, 30.0), 3.0, 0.8, 0.0), (v(0.0, 0.0, 20.0), 5.0, 0.8, 0.0), (v(0.0, 0.0, 10.0), 3.0, 0.9, 1.0), (v(0.0, 0.0, 0.0), 1.5, 1.0, 1.0)];
        let body = Body::new(&keys, 10, v(-1.0, 0.0, 0.0), 1.0, (8.0, 12.0));
        for (c, s) in [(v(0.0, 0.0, 0.0), 1.0), (v(1.0, -2.0, 4.0), 0.4)] {
            let skin = Skin { body: body.clone(), pits: Noise3::new(1.0, 5), c, s };
            for (ring, a) in [(2.0, 0.0), (4.5, 106.0), (6.0, -152.0), (12.0, 45.0), (17.0, -135.0)] {
                let (p, d, r) = body.at(ring, a);
                let q = c + p * s;
                assert!(skin.at(q).abs() < 0.2 * s, "{ring} {a}: {}", skin.at(q));
                assert!(skin.at(q - d * (0.3 * r * s)) < 0.0 && skin.at(q + d * (0.3 * r * s)) > 0.0);
                let (lo, hi) = skin.bbox();
                assert!((0..3).all(|i| lo[i] < q[i] && q[i] < hi[i]));
            }
        }
        assert!(body.at(3.0, 0.0).1[1] < -0.9); // this one's belly faces -y
    }
}
