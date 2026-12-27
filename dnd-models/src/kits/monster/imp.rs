//! Parts of `detailed/imp.py` that other figures use.
use crate::geom::V3;
use crate::sdf::Prim;

/// Cylinder of radius r centred at c along unit axis a, half length hl, edges rounded by rr.
pub struct Cyl {
    c: V3,
    a: V3,
    r: f64,
    hl: f64,
    rr: f64,
}

impl Cyl {
    pub fn new(c: V3, a: V3, r: f64, hl: f64, rr: f64) -> Cyl {
        Cyl { c, a: a.unit(), r, hl, rr }
    }
}

impl Prim for Cyl {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r + self.hl);
        (self.c - m, self.c + m)
    }
    fn at(&self, p: V3) -> f64 {
        let d = p - self.c;
        let t = d.dot(self.a);
        let rad = (d.dot(d) - t * t).max(0.0).sqrt();
        let (q0, q1) = (rad - self.r + self.rr, t.abs() - self.hl + self.rr);
        q0.max(0.0).hypot(q1.max(0.0)) + q0.max(q1).min(0.0) - self.rr
    }
}
