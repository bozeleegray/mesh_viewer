//! Shapes of the baseline creatures (`dnd-minis/src/creatures.py`): balls, ellipsoids and tapered tubes that are joined
//! as solids. `catalog.py` scales such a figure to its base and puts it on.
use super::village::{at, hull};
use crate::geom::V3;
use crate::{Built, Cfg, Manifold, Result};

/// The sides on which a paired part stands.
pub const SIDES: [f64; 2] = [-1.0, 1.0];

/// Circular segments: n in a draft, four times as many in print quality.
pub fn segments(cfg: &Cfg, n: usize) -> usize {
    if cfg.draft { n } else { (4 * n).max(48) }
}

/// A figure without its base; the name says so to the tests of the crate.
pub fn without_base(m: Manifold) -> Result<Built> {
    Ok(Built { pieces: vec![("figure", m)], info: Vec::new() })
}

pub struct Shapes<'a>(pub &'a Cfg);

impl Shapes<'_> {
    /// Ball with n segments.
    pub fn dot(&self, p: V3, r: f64, n: usize) -> Manifold {
        at(&Manifold::sphere(r, segments(self.0, n) as i32), p)
    }
    pub fn ball(&self, p: V3, r: f64) -> Manifold {
        self.dot(p, r, 28)
    }
    /// Ellipsoid with n segments.
    pub fn oval(&self, p: V3, r: V3, n: usize) -> Manifold {
        at(&Manifold::sphere(1.0, segments(self.0, n) as i32).scale(r[0], r[1], r[2]), p)
    }
    pub fn ell(&self, p: V3, r: V3) -> Manifold {
        self.oval(p, r, 28)
    }
    /// Hull of two ellipsoids.
    pub fn body(&self, a: V3, ra: V3, b: V3, rb: V3) -> Manifold {
        hull(&[self.ell(a, ra), self.ell(b, rb)])
    }
    /// Ellipsoid drawn out to a point: ear, beak or tuft.
    pub fn horn(&self, a: V3, ra: V3, b: V3, rb: f64, n: usize) -> Manifold {
        hull(&[self.ell(a, ra), self.dot(b, rb, n)])
    }
    /// Hull of two balls.
    pub fn cap(&self, a: V3, b: V3, ra: f64, rb: f64) -> Manifold {
        self.chain(&[a, b], &[ra, rb])
    }
    /// Tube through the points with one radius for each.
    pub fn chain(&self, pts: &[V3], rs: &[f64]) -> Manifold {
        self.chain_n(pts, rs, 20)
    }
    pub fn chain_n(&self, pts: &[V3], rs: &[f64], n: usize) -> Manifold {
        super::village::chain(pts, rs, segments(self.0, n))
    }
    /// Upright cylinder or cone.
    pub fn cyl(&self, p: V3, r: f64, r2: f64, h: f64, n: usize) -> Manifold {
        super::village::cone(p[0], p[1], p[2], r, r2, h, segments(self.0, n))
    }
    pub fn rod(&self, a: V3, b: V3, r: f64) -> Manifold {
        super::village::rod(a, b, r, segments(self.0, 16))
    }
    /// Radii of a thin round part, at least `min` on FDM.
    pub fn thin<const N: usize>(&self, r: [f64; N], min: f64) -> [f64; N] {
        r.map(|r| self.0.fdm_min(r, min))
    }
}

/// `m` scaled by s about the origin.
pub fn scaled(m: &Manifold, s: f64) -> Manifold {
    m.scale(s, s, s)
}
