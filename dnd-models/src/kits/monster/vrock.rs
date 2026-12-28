//! Parts of `detailed/vrock.py` that other figures use.
use crate::geom::V3;
use crate::sdf::{Op, Prim};

/// Scale ops built around the origin by k and move them to c.
pub fn scaled(ops: Vec<Op>, c: V3, k: f64) -> Vec<Op> {
    ops.into_iter().map(|o| Op { cut: o.cut, prim: Box::new(Scaled { p: o.prim, k, c }), k: o.k * k }).collect()
}

struct Scaled {
    p: Box<dyn Prim>,
    k: f64,
    c: V3,
}

impl Prim for Scaled {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.p.bbox();
        (self.c + lo * self.k, self.c + hi * self.k)
    }
    fn at(&self, p: V3) -> f64 {
        self.p.at((p - self.c) / self.k) * self.k
    }
    fn pad(&self) -> f64 {
        self.p.pad() * self.k
    }
}
