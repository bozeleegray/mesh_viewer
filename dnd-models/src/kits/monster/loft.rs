//! Tubes with an egg-shaped section along a curve (`detailed/loft.py`): the parts that `kits::loft` does not have, and those of
//! it that the figures of group 1 use under the names of this module.
use crate::kits::human::Pchip;
use crate::kits::monster::num::{Cells, arclen, interp3};
use crate::kits::undead::spline;
use crate::sdf::FAR;
use crate::geom::M3;
use crate::geom::{linspace, V3};
use crate::kits::monster::num::{gradient, units};
use crate::sdf::Prim;
pub use crate::kits::loft::{cord, curve as curve3, lock_n as lock, Loft};

/// Catmull-Rom curve through rows of any number of columns, n samples.
pub fn curve<const N: usize>(rows: &[[f64; N]], n: usize) -> Vec<[f64; N]> {
    let m = rows.len();
    let end = |a: [f64; N], b: [f64; N]| std::array::from_fn(|k| 2.0 * a[k] - b[k]);
    let mut p = vec![end(rows[0], rows[1])];
    p.extend(rows);
    p.push(end(rows[m - 1], rows[m - 2]));
    linspace(0.0, (m - 1) as f64 - 1e-9, n)
        .map(|u| {
            let i = u as usize;
            let t = u - i as f64;
            std::array::from_fn(|k| {
                let (a, b, c, d) = (p[i][k], p[i + 1][k], p[i + 2][k], p[i + 3][k]);
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t.powi(3))
            })
        })
        .collect()
}

/// Row of a section round `p`: half width, height above the line, depth below it.
pub fn row(p: V3, w: f64, above: f64, below: f64) -> [f64; 6] {
    [p[0], p[1], p[2], w, above, below]
}

/// Elliptic tube along a curve with a relief (`Skin` of `detailed/amabie.py`).
pub struct Skin<F> {
    line: Vec<V3>,
    /// Frames: along the curve, toward the front, to the side.
    frames: Vec<M3>,
    s: Vec<f64>,
    rx: Vec<f64>,
    ry: Vec<f64>,
    cells: Cells,
    reach: f64,
    relief: F,
}

impl<F: Fn(f64, f64) -> f64 + Send + Sync> Skin<F> {
    /// rx is the half width across `front`, ry the half depth along it, at even steps of the curve through `pts`.
    /// `relief(a, s)` is added to the radius at the angle a (0 toward `front`) and the arc length s.
    pub fn new(pts: &[V3], rx: &[f64], ry: &[f64], front: V3, relief: F) -> Skin<F> {
        let c = spline(pts, 24);
        let l = arclen(&c);
        let len = l[l.len() - 1];
        let n = ((len / 0.03) as usize).max(60);
        let line: Vec<V3> = linspace(0.0, len, n).map(|x| interp3(x, &l, &c)).collect();
        let radii = |r: &[f64]| {
            let r = Pchip::new(linspace(0.0, 1.0, r.len()).collect(), r.to_vec());
            linspace(0.0, 1.0, n).map(|u| r.at(u)).collect::<Vec<_>>()
        };
        let frames = units(&gradient(&line)).into_iter().map(|t| {
            let f = (front - t * front.dot(t)).unit();
            M3([t, f, t.cross(f)])
        });
        let (rx, ry) = (radii(rx), radii(ry));
        let reach = rx.iter().chain(&ry).copied().fold(0.0, f64::max);
        let s = linspace(0.0, len, n).collect();
        Skin { frames: frames.collect(), cells: Cells::new(&line, 0.5), line, s, rx, ry, reach, relief }
    }
}

impl<F: Fn(f64, f64) -> f64 + Send + Sync> Prim for Skin<F> {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.reach + 0.3);
        let (lo, hi) = self.line.iter().fold((self.line[0], self.line[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - r, hi + r)
    }
    fn at(&self, p: V3) -> f64 {
        let [(i, d)] = self.cells.nearest_within::<1>(p, self.reach + 1.6);
        if d > self.reach + 1.6 {
            return FAR.into();
        }
        let V3([_, f, s]) = self.frames[i].inv(p - self.line[i]);
        let a = s.atan2(f);
        let r = 1.0 / (a.sin() / self.rx[i]).hypot(a.cos() / self.ry[i]);
        (d - r - (self.relief)(a, self.s[i])) * 0.85
    }
}
