//! Tongues of flame and of water: the fire of the Will-o'-Wisp, the crests and splashes of the Water Weird.
use crate::geom::{interp, tangents, v, V3};
use crate::kits::sculpt::{bump, spline, step};
use crate::sdf::Prim;
use crate::Cfg;

/// Tongue of flame along a curve: flat, widest near the root, ending in a point, with a crease on either side of its
/// middle.
pub struct Flame {
    pub line: Vec<V3>,
    /// Direction at each point.
    pub dirs: Vec<V3>,
    pub side: V3,
    pub wide: f64,
    pub thick: f64,
    pub tip: f64,
    pub crease: f64,
}

impl Flame {
    pub fn new(cfg: &Cfg, pts: &[V3], side: V3, wide: f64, thick: f64) -> Flame {
        let line = spline(pts, 13);
        Flame { dirs: tangents(&line), line, side, wide, thick: thick.max(cfg.pick(0.4, 0.6)), tip: cfg.pick(0.22, 0.5), crease: cfg.pick(0.17, 0.0) }
    }
    /// Half width and half thickness a fraction t of the way.
    pub fn size(&self, t: f64) -> (f64, f64) {
        let w = interp(t, &[0.0, 0.25, 0.5, 0.75, 1.0], &[0.5, 1.0, 0.85, 0.48, 0.0]);
        (self.tip + (self.wide - self.tip) * w, self.tip + (self.thick - self.tip) * (1.0 - t).powf(0.7))
    }
}

impl Prim for Flame {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.line.iter().fold((self.line[0], self.line[0]), |(l, h), &p| (l.min(p), h.max(p)));
        let r = V3::splat(self.wide.max(self.thick) + 0.1);
        (lo - r, hi + r)
    }
    fn at(&self, p: V3) -> f64 {
        let n = self.line.len() - 1;
        let foot = |i: usize| {
            let (a, d) = (self.line[i], self.line[i + 1] - self.line[i]);
            let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let q = p - a - d * t;
            (q.dot(q), t, q)
        };
        // the least over all pieces, not the nearest piece alone: that would jump inside a tight bend
        let piece = |best: f64, i: usize| {
            let (l2, t, q) = foot(i);
            if l2 > (best + self.wide.max(self.thick)).max(0.0).powi(2) {
                return best;
            }
            // the axis turns evenly from joint to joint, so the faces show no steps
            let axis = self.dirs[i].lerp(self.dirs[i + 1], t).unit();
            let x = self.side.perp(axis);
            let (w, h) = self.size((i as f64 + t) / n as f64);
            let u = v(q.dot(x), q.dot(axis.cross(x)), q.dot(axis));
            let r = v(w, h, h);
            let k = u.zip(r, |a, b| a / b);
            let k0 = k.len();
            let d = k0 * (k0 - 1.0) / (k.zip(r, |a, b| a / b).len() + 1e-9);
            best.min(d + self.crease * bump(u[0].abs() / w - 0.45, 0.28) * step(0.7, 1.2, w))
        };
        let near = (0..n).map(|i| (foot(i).0, i)).fold((f64::INFINITY, 0), |a, b| if b.0 < a.0 { b } else { a }).1;
        (0..n).fold(piece(1e6, near), piece)
    }
}
