//! Parts of `detailed/faerie_dragon.py` that other figures use.
use crate::geom::{M3, V3};
use crate::sdf::Prim;

/// Flat elliptical plate of even half-thickness t in the plane (u, v) through c, normal n.
pub struct FlatEllipse {
    c: V3,
    m: M3,
    a: f64,
    b: f64,
    t: f64,
}

impl FlatEllipse {
    pub fn new(c: V3, u: V3, w: V3, n: V3, a: f64, b: f64, t: f64) -> FlatEllipse {
        FlatEllipse { c, m: M3([u, w, n]), a, b, t }
    }
}

impl Prim for FlatEllipse {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.a.max(self.b) + self.t + 0.2);
        (self.c - m, self.c + m)
    }
    fn at(&self, p: V3) -> f64 {
        let [u, w, n] = self.m.inv(p - self.c).0;
        let e = ((u / self.a).hypot(w / self.b) - 1.0) * self.a.min(self.b);
        e.max(n.abs() - self.t)
    }
}
