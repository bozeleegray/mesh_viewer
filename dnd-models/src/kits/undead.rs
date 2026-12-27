//! Helpers of the undead figures built as one field over their base: `spline` and `Tube` radii from
//! `detailed/undead.py`, and the clipping and joining that ends each of those builders.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, V3};
use crate::noise::Noise3;
use crate::sdf::{Field, Op, Prim, Tube, smax, smin};
use crate::{Cfg, Manifold, Result};
use std::sync::Arc;

/// Catmull-Rom spline through the points, n points per span and the last one.
pub fn spline(pts: &[V3], n: usize) -> Vec<V3> {
    let m = pts.len();
    let mut p = vec![pts[0] * 2.0 - pts[1]];
    p.extend(pts);
    p.push(pts[m - 1] * 2.0 - pts[m - 2]);
    let mut out = Vec::with_capacity((m - 1) * n + 1);
    for q in p.windows(4) {
        let (a, b, c, d) = (q[0], q[1], q[2], q[3]);
        for i in 0..n {
            let t = i as f64 / n as f64;
            let (s, e) = (a * 2.0 - b * 5.0 + c * 4.0 - d, b * 3.0 - a - c * 3.0 + d);
            out.push((b * 2.0 + (c - a) * t + s * (t * t) + e * t.powi(3)) * 0.5);
        }
    }
    out.push(pts[m - 1]);
    out
}

/// Tube of one radius.
pub fn even(pts: &[V3], r: f64) -> Tube {
    Tube::new(pts, &vec![r; pts.len()], false)
}

/// Tube whose radius runs from a to b in equal steps.
pub fn taper(pts: &[V3], a: f64, b: f64) -> Tube {
    Tube::new(pts, &linspace(a, b, pts.len()).collect::<Vec<_>>(), false)
}

/// Relief for `Displace`: amp times the noise at the point scaled by s.
pub fn relief(nz: &Arc<Noise3>, amp: f64, s: V3) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let nz = Arc::clone(nz);
    move |p| amp * nz.at(p.zip(s, |a, b| a * b))
}

/// Direction in the ground plane, a radians from +X.
pub fn flat(a: f64) -> V3 {
    v(a.cos(), a.sin(), 0.0)
}

/// The parts over the top of a round base (up to `height` above it), cut to the base's outline. Of loose pieces, only
/// those that `keep` accepts.
pub fn over_base(cfg: &Cfg, diam: f64, height: f64, vox: f64, ops: &[Op], keep: impl Fn(&Manifold) -> bool) -> Result<Vec<Manifold>> {
    let (_, h, r_top) = base_dims(diam);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + height), cfg.vox(vox));
    f.apply_ops(ops);
    f.map(|p, d| {
        let d = d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3));
        if d == 0.0 { 1e-4 } else { d }
    });
    let mut all = f.to_solid()?.decompose();
    if all.len() > 1 {
        all.retain(keep);
    }
    Ok(all)
}

/// The parts of `over_base` without crumbs, joined with a textured base.
pub fn finish(cfg: &Cfg, diam: f64, height: f64, vox: f64, ops: &[Op], style: Style, seed: u64) -> Result<Manifold> {
    let mut all = over_base(cfg, diam, height, vox, ops, |p| p.volume() > 1.0)?;
    all.push(textured_base(diam, style, seed, cfg)?);
    Ok(Manifold::batch_union(&all))
}

/// Cloth layer (`Garment` of `undead.py`): the smooth union of `parts` grown by t, kept where `keep` < 0, minus `holes`.
/// Edges and hole rims are bevelled by `edge`: a square step on a curved limb reads as a sliver to the wall check.
pub struct Garment {
    parts: Vec<Box<dyn Prim>>,
    t: f64,
    k: f64,
    keep: Option<Box<dyn Fn(V3) -> f64 + Send + Sync>>,
    holes: Vec<Box<dyn Prim>>,
    edge: f64,
}

impl Garment {
    pub fn new(cfg: &Cfg, parts: Vec<Box<dyn Prim>>, t: f64) -> Garment {
        Garment { parts, t, k: 0.6, keep: None, holes: Vec::new(), edge: cfg.pick(0.22, 0.35) }
    }
    pub fn blend(self, k: f64) -> Garment {
        Garment { k, ..self }
    }
    pub fn keep(self, keep: impl Fn(V3) -> f64 + Send + Sync + 'static) -> Garment {
        Garment { keep: Some(Box::new(keep)), ..self }
    }
    pub fn holes(self, holes: Vec<Box<dyn Prim>>) -> Garment {
        Garment { holes, ..self }
    }
    pub fn edge(self, edge: f64) -> Garment {
        Garment { edge, ..self }
    }
}

impl Prim for Garment {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.t + 0.2);
        let (lo, hi) = self.parts.iter().map(|p| p.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("a garment has parts");
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let mut d = self.parts.iter().map(|q| q.at(p)).reduce(|a, b| smin(a, b, self.k)).unwrap_or(f64::MAX) - self.t;
        if let Some(keep) = &self.keep {
            d = smax(d, keep(p), self.edge);
        }
        self.holes.iter().fold(d, |d, h| smax(d, -h.at(p), self.edge))
    }
}
