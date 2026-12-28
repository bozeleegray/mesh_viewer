//! Helpers of the undead figures built as one field over their base: `spline` and `Tube` radii from
//! `detailed/undead.py`, and the clipping and joining that ends each of those builders.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::limbs::limb;
use crate::noise::Noise3;
use crate::sdf::{Field, Local, Op, Prim, Tube, add, smax, smin, sub};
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

/// Skull facing -y in the frame l, 3.4 wide and 4.9 tall, its jaw dropped in speech (`skeleton_mage._skull`).
pub fn speaking_skull(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let big = l.s > 0.9;
    let ell = |c: V3, r: V3, m: M3| l.ell(c, r, m);
    // all of it lies against solid bone
    let least = cfg.pick(0.33, if big { 0.4 } else { 0.32 });
    let bar = |p: &[V3], r: &[f64]| {
        limb(&p.iter().map(|&q| l.p(q)).collect::<Vec<_>>(), &r.iter().map(|r| (r * l.s).max(least)).collect::<Vec<_>>(), 5)
    };
    let mut o = vec![
        add(ell(v(0.0, 0.4, 0.7), v(1.62, 1.9, 1.6), M3::ID), 0.0),
        add(ell(v(0.0, -0.6, 0.35), v(1.3, 1.05, 1.15), M3::ID), 0.3),
        add(ell(v(0.0, -1.05, -0.75), v(0.86, 0.75, 0.78), M3::ID), 0.25), // upper jaw
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(ell(v(s * 1.75, -0.65, 0.35), v(0.42, 0.65, 0.75), M3::ID), 0.2)); // temple
        o.push(add(ell(v(s * 0.7, -1.22, 0.66), v(0.72, 0.42, 0.25), rot(0.0, -s * 10.0, s * 20.0)), 0.15)); // brow
        let cheek = [v(s * 0.75, -1.4, -0.42), v(s * 1.22, -1.05, -0.4), v(s * 1.52, -0.3, -0.25), v(s * 1.5, 0.5, -0.2)];
        o.push(add(bar(&cheek, &[0.27, 0.32, 0.26, 0.26]), cfg.pick(0.1, 0.35)));
        let jaw = [v(s * 1.28, 0.1, -0.7), v(s * 1.22, -0.1, -1.75), v(s * 0.8, -1.05, -2.45), v(0.0, -1.55, -2.65)];
        o.push(add(bar(&jaw, &[0.33, 0.4, 0.4, 0.44]), cfg.pick(0.12, 0.35)));
    }
    o.push(add(ell(v(0.0, -0.4, -1.6), v(1.05, 0.95, 1.1), M3::ID), 0.15)); // solid behind the teeth
    if big && !cfg.fdm {
        o.push(sub(ell(v(0.0, -1.1, -1.72), v(0.8, 0.8, 0.3), M3::ID), 0.08));
    } else {
        // gums filling the gap, with a groove for the mouth
        o.push(add(ell(v(0.0, -1.0, -1.7), v(0.85, cfg.pick(0.55, 0.72), 0.9), M3::ID), 0.2));
    }
    for s in [-1.0, 1.0] {
        let eye = v(cfg.pick(0.45, 0.42), cfg.pick(0.7, 0.6), 0.5);
        o.push(sub(ell(v(s * cfg.pick(0.69, 0.76), -1.5, 0.12), eye, rot(0.0, -s * 14.0, 0.0)), 0.08));
        if !cfg.fdm {
            o.push(sub(l.cone(v(s * 0.68, -1.3, 0.12), v(s * 0.62, if big { -0.2 } else { -1.0 }, 0.1), 0.38, 0.28), 0.05));
        }
        // nose
        let nose = l.cone(v(s * 0.17, -1.95, -0.68), v(s * 0.02, cfg.pick(-1.35, -1.6), -0.2), cfg.pick(0.17, 0.2), 0.12);
        o.push(sub(nose, 0.04));
    }
    if cfg.fdm {
        // teeth as grooves in the solid jaw
        let g = 0.13 / l.s.sqrt();
        let line = [v(-0.8, -1.4, -1.72), v(0.0, -1.8, -1.76), v(0.8, -1.4, -1.72)].map(|q| l.p(q));
        o.push(sub(limb(&line, &[g * l.s; 3], 5), 0.05));
        for x in [-0.36, 0.0, 0.36] {
            let y = -1.76 + 0.4 * x * x;
            o.push(sub(l.cone(v(x, y, -1.3), v(x, y, -2.15), g * 0.85, g * 0.85), 0.05));
        }
    } else {
        let n = if big { 6 } else { 5 };
        let r = (0.17 / l.s).max(0.19);
        for i in 0..n {
            let b = (f64::from(i) - f64::from(n - 1) / 2.0) * 0.32;
            let y = -1.62 + 0.42 * b * b;
            o.push(add(l.cone(v(b, y, -1.1), v(b, y - 0.02, -1.5), r, r), 0.02));
            o.push(add(l.cone(v(b * 0.95, y + 0.12, -2.4), v(b * 0.95, y + 0.06, -2.0), r * 1.15, r * 1.15), 0.02));
        }
    }
    if big && !cfg.fdm {
        // a crack over the brow
        let front = |(x, z): (f64, f64)| {
            let y = 0.4 - 1.9 * (1.0 - (x / 1.62_f64).powi(2) - ((z - 0.7) / 1.6).powi(2)).max(0.0).sqrt();
            l.p(v(x, y, z))
        };
        let crack = [(0.35, 1.2), (0.6, 1.45), (0.5, 1.75), (0.85, 2.0)].map(front);
        o.push(sub(limb(&crack, &[0.05, 0.1, 0.09, 0.05], 3), 0.03));
    }
    o
}
