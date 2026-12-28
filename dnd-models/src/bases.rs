//! Beveled round bases with textured tops, as `detailkit/bases.py`.
use crate::geom::v;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Field;
use crate::{Cfg, Manifold, Result};
use manifold_csg::CrossSection;

pub const BEVEL: f64 = 0.9;

/// (radius, height, radius of the top face) of a base.
pub fn base_dims(diam: f64) -> (f64, f64, f64) {
    (diam / 2.0, if diam <= 30.0 { 3.2 } else { 3.6 }, diam / 2.0 - BEVEL)
}

/// Plain base from z = 0 to its height.
pub fn bevel_base(diam: f64, cfg: &Cfg) -> Manifold {
    let (r, h, top) = base_dims(diam);
    let prof = vec![[0.0, 0.0], [r - 0.3, 0.0], [r, 0.3], [r, h - BEVEL], [top, h], [0.0, h]];
    Manifold::revolve(&CrossSection::from_polygons(&[prof]), cfg.seg(if diam > 30.0 { 256 } else { 192 }) as i32, 360.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Flagstone,
    Cobblestone,
    Rocky,
    Earth,
}

/// Uneven stones with sunken joints.
pub struct Stones {
    spacing: f64,
    joint: f64,
    relief: f64,
    side: usize,
    pts: Vec<[f64; 2]>,
    tilt: Vec<f64>,
    off: Vec<f64>,
}

impl Stones {
    pub fn new(spacing: f64, seed: u64, joint: f64, relief: f64) -> Stones {
        let side = ((80.0 + spacing) / spacing).ceil() as usize;
        let mut rng = Rng::new(seed);
        let g = |i: usize| -40.0 + spacing * i as f64;
        let pts = (0..side * side)
            .map(|i| [g(i / side) + rng.uniform(-0.35, 0.35) * spacing, g(i % side) + rng.uniform(-0.35, 0.35) * spacing])
            .collect::<Vec<_>>();
        let tilt = rng.uniforms(-0.03, 0.03, 2 * pts.len());
        let off = rng.uniforms(-0.06, 0.06, pts.len());
        Stones { spacing, joint, relief, side, pts, tilt, off }
    }
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let cell = |a: f64| ((a + 40.0) / self.spacing).round() as i64;
        let (mut best, mut second) = ((f64::INFINITY, 0), f64::INFINITY);
        // A point lies at most 0.35 spacings from its node: the two nearest are within two nodes.
        for i in cell(x) - 2..=cell(x) + 2 {
            for j in cell(y) - 2..=cell(y) + 2 {
                let n = self.side as i64;
                if !(0..n).contains(&i) || !(0..n).contains(&j) {
                    continue;
                }
                let k = (i * n + j) as usize;
                let d = (x - self.pts[k][0]).hypot(y - self.pts[k][1]);
                if d < best.0 {
                    second = best.0;
                    best = (d, k);
                } else {
                    second = second.min(d);
                }
            }
        }
        let k = best.1;
        let plane = self.off[k] + self.tilt[2 * k] * (x - self.pts[k][0]) + self.tilt[2 * k + 1] * (y - self.pts[k][1]);
        let e = ((second - best.0 - self.joint * 0.4) / self.joint).clamp(0.0, 1.0);
        (self.relief + plane) * e * e * (3.0 - 2.0 * e)
    }
}

/// Height of uneven stones over (x, y), a stone every `spacing`, the joints `joint` wide and `relief` deep.
pub fn stones(spacing: f64, seed: u64, joint: f64, relief: f64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let s = Stones::new(spacing, seed, joint, relief);
    move |x, y| s.at(x, y)
}

/// Height of the top's relief over (x, y).
pub fn heightfield(style: Style, seed: u64) -> Box<dyn Fn(f64, f64) -> f64 + Send + Sync> {
    let noise = |cell, i| Noise2::new(cell, seed + i);
    match style {
        Style::Flagstone => {
            let (s, a, b) = (Stones::new(6.0, seed, 0.55, 0.38), noise(0.8, 1), noise(2.5, 2));
            Box::new(move |x, y| s.at(x, y) + 0.05 * a.at(x, y) + 0.04 * b.at(x, y))
        }
        Style::Cobblestone => {
            let (s, a) = (Stones::new(3.2, seed, 0.7, 0.4), noise(0.6, 1));
            Box::new(move |x, y| s.at(x, y) + 0.04 * a.at(x, y))
        }
        Style::Rocky => {
            let (a, b, c, d) = (noise(4.0, 0), noise(1.6, 1), noise(0.5, 2), noise(5.0, 3));
            Box::new(move |x, y| {
                let crack = 0.18 * (1.0 - d.at(x, y).abs() / 0.06).clamp(0.0, 1.0);
                0.22 + 0.16 * a.at(x, y) + 0.08 * b.at(x, y) + 0.04 * c.at(x, y) - crack
            })
        }
        Style::Earth => {
            let (a, b, keep, root) = (noise(2.4, 0), noise(0.7, 1), noise(3.2, 5), noise(6.0, 6));
            let pebbles = Stones::new(1.7, seed + 4, 0.8, 0.28);
            Box::new(move |x, y| {
                let keep = ((keep.at(x, y) - 0.15) / 0.2).clamp(0.0, 1.0);
                let peb = if keep > 0.0 { pebbles.at(x, y) * keep } else { 0.0 };
                0.2 + 0.12 * a.at(x, y) + 0.05 * b.at(x, y) + peb + 0.18 * (1.0 - root.at(x, y).abs() / 0.05).clamp(0.0, 1.0)
            })
        }
    }
}

/// Base with relief on its top face. Its nominal top is at `base_dims(diam).1`.
pub fn textured_base(diam: f64, style: Style, seed: u64, cfg: &Cfg) -> Result<Manifold> {
    let (_, h, r_top) = base_dims(diam);
    let rp = r_top - 0.15;
    let mut f = Field::new(v(-rp - 0.3, -rp - 0.3, h - 0.6), v(rp + 0.3, rp + 0.3, h + 0.8), cfg.vox(0.14));
    let relief = heightfield(style, seed);
    let ([_, ny, nz], lo, e) = (f.n, f.lo, f.h);
    for (i, col) in f.d.chunks_mut(nz).enumerate() {
        let (x, y) = (lo[0] + e * (i / ny) as f64, lo[1] + e * (i % ny) as f64);
        let r = x.hypot(y);
        let top = h - 0.15 + (relief(x, y) + 0.15) * ((rp - r) / 0.9).clamp(0.0, 1.0);
        for (k, d) in col.iter_mut().enumerate() {
            let z = lo[2] + e * k as f64;
            *d = (z - top).max(h - 0.5 - z).max(r - rp) as f32;
        }
    }
    Ok(bevel_base(diam, cfg).union(&f.to_solid()?))
}

/// A textured base with the solids that stand on it, as one solid.
pub fn on_base(cfg: &Cfg, diam: f64, style: Style, seed: u64, parts: &[Manifold]) -> Result<Manifold> {
    let mut all = vec![textured_base(diam, style, seed, cfg)?];
    all.extend(parts.iter().cloned());
    Ok(Manifold::batch_union(&all))
}

/// The union of a figure's solids. Crumbs are dropped; a loose part of more than 1 mm3 is an error (a floating limb).
pub fn one_body(solids: &[Manifold]) -> Result<Manifold> {
    let mut parts = Manifold::batch_union(solids).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 1.0 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
    }
    Ok(parts.swap_remove(0))
}
