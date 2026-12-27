//! Thin plates: elliptic bands and discs, and triangles with a thickness.
use crate::geom::V3;
use crate::kits::place::frame;
use crate::sdf::Prim;

/// Elliptic cylinder: center c, axis n, half height hh, radii a (toward `side`) and b, edges rounded by rr.
pub struct Band {
    c: V3,
    n: V3,
    u: V3,
    v: V3,
    a: f64,
    b: f64,
    hh: f64,
    rr: f64,
}

impl Band {
    pub fn new(c: V3, n: V3, a: f64, b: f64, hh: f64, side: Option<V3>, rr: f64) -> Band {
        let n = n.unit();
        let s = side.unwrap_or_else(|| frame(n, crate::geom::UP).0[0]);
        let u = (s - n * s.dot(n)).unit();
        Band { c, n, u, v: n.cross(u), a, b, hh, rr }
    }
}

impl Prim for Band {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.a.max(self.b).max(self.hh) + 0.2);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.c;
        let de = ((q.dot(self.u) / self.a).hypot(q.dot(self.v) / self.b) - 1.0) * self.a.min(self.b);
        let (q0, q1) = (de + self.rr, q.dot(self.n).abs() - self.hh + self.rr);
        q0.max(0.0).hypot(q1.max(0.0)) + q0.max(q1).min(0.0) - self.rr
    }
}

/// Triangle thickened to t: flat faces and rounded rims.
pub struct Slab(pub V3, pub V3, pub V3, pub f64);

impl Prim for Slab {
    fn bbox(&self) -> (V3, V3) {
        let t = V3::splat(self.3);
        (self.0.min(self.1).min(self.2) - t, self.0.max(self.1).max(self.2) + t)
    }
    fn at(&self, p: V3) -> f64 {
        let q = [self.0, self.1, self.2];
        let n = (q[1] - q[0]).cross(q[0] - q[2]);
        let (mut side, mut e2) = (0.0, f64::INFINITY);
        for i in 0..3 {
            let (e, w) = (q[(i + 1) % 3] - q[i], p - q[i]);
            side += super::num::sign(e.cross(n).dot(w));
            let r = e * (e.dot(w) / e.dot(e)).clamp(0.0, 1.0) - w;
            e2 = e2.min(r.dot(r));
        }
        let d2 = if side < 2.0 { e2 } else { n.dot(p - q[0]).powi(2) / n.dot(n) };
        d2.max(0.0).sqrt() - self.3 * 0.5
    }
}
