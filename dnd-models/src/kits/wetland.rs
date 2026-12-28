//! Parts that the figures of the wet places share: the scaled serpent body of `detailed/lindworm.py` (`Hide`, `Part`).
use crate::Cfg;
use crate::geom::{V3, smoothstep, v};
use crate::kits::monster::mushhushshu::{Swept, scale_height};
use crate::sdf::Prim;
use std::sync::Arc;

/// The body with lapped scales and belly scutes in its surface.
pub struct Hide {
    pub body: Swept,
    cfg: Cfg,
    n_round: f64,
    scutes: bool,
}

impl Hide {
    /// rows: x, y, z, half width, height above, depth below; `hint` says which way the back faces at a point of the line.
    pub fn new(cfg: &Cfg, rows: &[[f64; 6]], hint: impl Fn(V3) -> V3, n_round: f64, scutes: bool) -> Hide {
        let mut body = Swept::new(rows, Some(v(0.0, 0.0, 1.0)));
        for (i, &c) in body.c.iter().enumerate() {
            let t = body.t[i];
            let u = hint(c);
            body.u[i] = (u - t * u.dot(t)).unit();
            body.s[i] = t.cross(body.u[i]);
        }
        Hide { body, cfg: *cfg, n_round, scutes }
    }
    /// The sample `s` mm along the line.
    pub fn index(&self, s: f64) -> usize {
        let len = &self.body.len;
        (1..len.len()).fold(0, |best, i| if (len[i] - s).abs() < (len[best] - s).abs() { i } else { best })
    }
    /// Surface point and normal at sample i, a degrees round from the back.
    pub fn skin(&self, i: usize, a: f64, out: f64) -> (V3, V3) {
        let b = &self.body;
        let a = a.to_radians();
        let o = b.s[i] * a.sin() + b.u[i] * a.cos();
        (b.c[i] + o * (b.r[i][0] + out), o)
    }
}

impl Prim for Hide {
    fn bbox(&self) -> (V3, V3) {
        self.body.bbox()
    }
    fn pad(&self) -> f64 {
        0.4
    }
    fn at(&self, p: V3) -> f64 {
        let b = &self.body;
        let (d, j, th) = b.coords(p);
        if d.abs() >= 1.2 {
            return d;
        }
        let r = (b.r[j][0] + b.r[j][1] + b.r[j][2]) / 3.0;
        let t = b.turns[j] + (p - b.c[j]).dot(b.t[j]) / r;
        let belly = if self.scutes { smoothstep(122.0_f64.to_radians(), 134.0_f64.to_radians(), th.abs()) } else { 0.0 };
        let amp = (0.115 * r).clamp(0.16, 0.34) * self.cfg.pick(1.0, 1.1);
        d - amp * (scale_height(t, th, self.n_round, belly) - 0.4)
    }
}

/// A stretch of a `Hide`, so that each window holds only the points near it.
pub struct Part(pub Arc<Hide>, pub usize, pub usize);

impl Prim for Part {
    fn bbox(&self) -> (V3, V3) {
        let Part(p, i0, i1) = self;
        let far = V3::splat(f64::INFINITY);
        p.body.c[*i0..*i1].iter().zip(&p.body.r[*i0..*i1]).fold((far, -far), |(lo, hi), (&c, r)| {
            let m = V3::splat(r[0].max(r[1]).max(r[2]));
            (lo.min(c - m), hi.max(c + m))
        })
    }
    fn pad(&self) -> f64 {
        0.5
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(p)
    }
}
