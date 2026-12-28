//! Horses after `detailed/kelpie.py` and the head of `detailed/hippocampus.py`: a skin along a curve, and a neighing head.
use crate::Cfg;
use crate::geom::{M3, V3, interp, rot, v};
use crate::kits::monster::num::{Cells, gradient};
use crate::kits::prims::spline_rows;
use crate::sdf::{Cuboid, Ellipsoid, Local, Op, Prim, Sphere, Tube, add, sub};
use std::sync::Arc;

/// Elliptical skin along a smooth curve (`Loft` of `detailed/kelpie.py`).
#[derive(Clone)]
pub struct Skin(Arc<Curve>);

struct Curve {
    p: Vec<V3>,
    /// Half width and half depth.
    a: Vec<f64>,
    b: Vec<f64>,
    /// Tangent, dorsal direction and the side.
    t: Vec<V3>,
    d: Vec<V3>,
    u: Vec<V3>,
    ds: Vec<f64>,
    near: Cells,
}

impl Skin {
    /// rows: center, half width, half depth, hint of the dorsal direction.
    pub fn new(rows: &[(V3, f64, f64, V3)]) -> Skin {
        let n = 20;
        let c = spline_rows(&rows.iter().map(|(p, a, b, _)| [p[0], p[1], p[2], *a, *b]).collect::<Vec<_>>(), n);
        let p = c.iter().map(|q| v(q[0], q[1], q[2])).collect::<Vec<_>>();
        let g = gradient(&p);
        let t = g.iter().map(|q| q.unit()).collect::<Vec<_>>();
        let at = (0..rows.len()).map(|i| i as f64).collect::<Vec<_>>();
        let hint = [0, 1, 2].map(|j| rows.iter().map(|r| r.3[j]).collect::<Vec<_>>());
        let d = (0..p.len())
            .map(|i| {
                let h = V3([0, 1, 2].map(|j| interp(i as f64 / n as f64, &at, &hint[j])));
                (h - t[i] * h.dot(t[i])).unit()
            })
            .collect::<Vec<_>>();
        Skin(Arc::new(Curve {
            a: c.iter().map(|q| q[3]).collect(),
            b: c.iter().map(|q| q[4]).collect(),
            u: d.iter().zip(&t).map(|(d, &t)| d.cross(t)).collect(),
            ds: g.iter().map(|q| q.len()).collect(),
            near: Cells::new(&p, 0.5),
            p,
            t,
            d,
        }))
    }

    /// Side and dorsal direction at t in 0..1 along the curve.
    pub fn sides(&self, t: f64) -> (V3, V3) {
        let i = (t * (self.0.p.len() - 1) as f64) as usize;
        (self.0.u[i], self.0.d[i])
    }

    /// Point of the surface at t in 0..1 along the curve, th radians from the dorsal line toward the side, raised by out.
    pub fn on(&self, t: f64, th: f64, out: f64) -> V3 {
        let c = &self.0;
        let i = (t * (c.p.len() - 1) as f64).round_ties_even() as usize;
        c.p[i] + c.u[i] * ((c.a[i] + out) * th.sin()) + c.d[i] * ((c.b[i] + out) * th.cos())
    }
}

impl Prim for Skin {
    fn bbox(&self) -> (V3, V3) {
        let c = &self.0;
        let m = V3::splat(c.a.iter().chain(&c.b).fold(0.0, |m, &q| q.max(m)));
        let (lo, hi) = c.p.iter().fold((c.p[0], c.p[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - m, hi + m)
    }

    fn at(&self, p: V3) -> f64 {
        let c = &self.0;
        let [(i, _)] = c.near.nearest(p);
        let n = c.p.len() - 1;
        let k = (i as f64 + (p - c.p[i]).dot(c.t[i]) / c.ds[i]).clamp(0.0, n as f64); // between samples, or the skin steps
        let j = (k as usize).min(n - 1);
        let t = k - j as f64;
        let mix = |q: &[V3]| q[j] * (1.0 - t) + q[j + 1] * t;
        let q = p - mix(&c.p);
        let beyond = k <= 0.0 || k >= n as f64;
        let (x, y, z) = (q.dot(mix(&c.u)), q.dot(mix(&c.d)), if beyond { q.dot(mix(&c.t)) } else { 0.0 });
        let (a, b) = (c.a[j] * (1.0 - t) + c.a[j + 1] * t, c.b[j] * (1.0 - t) + c.b[j + 1] * t);
        let e = a.min(b);
        let k0 = v(x / a, y / b, z / e).len();
        let k1 = v(x / (a * a), y / (b * b), z / (e * e)).len() + 1e-6;
        k0 * (k0 - 1.0) / k1
    }
}

/// Neighing horse head at the poll, in the frame l: x left, y forward along the face, z up from the face
/// (`head_ops` of `detailed/hippocampus.py`).
pub fn neighing_head(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let e = |q: V3, r: V3| l.ell(q, r, M3::ID);
    let mut ops = vec![
        add(e(v(0.0, 0.8, 0.1), v(1.4, 1.8, 1.45)), 0.8),
        add(l.cone(v(0.0, 1.6, 0.45), v(0.0, 6.0, 0.1), 1.1, 0.8), 0.5),
        add(l.cone(v(0.0, 2.4, -0.3), v(0.0, 6.3, -0.3), 1.05, 0.85), 0.4),
        add(e(v(0.0, 6.8, -0.15), v(1.0, 1.05, 0.98)), 0.4),
        add(l.cone(v(0.0, 1.6, -1.6), v(0.0, 5.8, -3.1), 0.95, 0.6), 0.5),
        add(e(v(0.0, 5.9, -3.15), v(0.78, 0.85, 0.62)), 0.25),
    ];
    for x in [-1.0, 1.0] {
        let lid = [v(x * 1.12, 1.6, 0.6), v(x * 1.42, 2.1, 0.95), v(x * 1.38, 2.6, 0.92), v(x * 1.1, 3.1, 0.55)].map(|q| l.p(q));
        ops.extend([
            add(l.ell(v(x * 0.72, 1.8, -0.95), v(0.72, 1.6, 1.45), rot(-18.0, 0.0, 0.0)), 0.3), // cheek
            add(l.cone(v(x * 0.92, 2.9, -0.15), v(x * 0.72, 4.9, -0.2), 0.24, 0.16), 0.25),     // facial crest
            add(e(v(x * 0.98, 2.2, 0.55), v(0.45, 0.8, 0.6)), 0.3),                             // orbit
            sub(e(v(x * 1.45, 2.35, 0.5), v(0.3, 0.6, 0.42)), 0.1),
            add(Sphere(l.p(v(x * 1.16, 2.35, 0.5)), 0.4 * l.s), 0.03),
            add(Tube::new(&lid, &[cfg.r_feature(0.24); 4], false), 0.1), // upper lid
            add(e(v(x * 0.62, 7.35, 0.25), v(0.42, 0.6, 0.52)), 0.2),    // nostril
            sub(e(v(x * 0.92, 7.6, 0.28), v(0.32, 0.34, 0.3)), 0.08),
        ]);
        // ear: leaf, cupped forward and out
        let m = l.r * rot(28.0, x * 20.0, -x * 25.0);
        let c = l.p(v(x * 0.8, -0.1, 2.35));
        let t = cfg.pick(0.42, 0.62);
        ops.push(add(Ellipsoid(c, v(0.62, t, 1.6) * l.s, m), 0.25));
        ops.push(sub(Ellipsoid(c + m * v(0.0, t * 1.05, 0.15) * l.s, v(0.36, t * 0.7, 1.0) * l.s, m), 0.08));
    }
    let w = cfg.pick(0.0, 0.06);
    let tongue = [v(0.0, 3.2, -2.0), v(0.0, 4.8, -2.15), v(0.0, 6.0, -2.35)].map(|q| l.p(q));
    let block = |q: V3, r: V3, round: f64| Cuboid(l.p(q), r * l.s, round, l.r);
    ops.extend([
        add(Tube::new(&tongue, &[0.55 * l.s, 0.5 * l.s, 0.38 * l.s], false), 0.1),
        add(block(v(0.0, 7.15, -1.0), v(0.52 + w, 0.32 + w, 0.36), 0.1), 0.05), // incisors
        add(block(v(0.0, 6.45, -2.72), v(0.44 + w, 0.28 + w, 0.36), 0.1), 0.05),
    ]);
    ops.extend([-0.25, 0.0, 0.25].map(|x| sub(block(v(x, 7.6, -1.15), v(0.05, 0.3, 0.25), 0.0), 0.02)));
    ops
}
