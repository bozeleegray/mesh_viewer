//! A body along a curved center line, every point near it measured in the line's own frame: snakes, centipedes
//! (`_Coils` of `detailed/giant_snake.py`, `_Spine` of `detailed/giant_centipede.py`).
use crate::geom::{V3, interp, linspace};
use crate::kits::common::{arclen, gradient};
use crate::kits::monster::num::Cells;
use crate::kits::undead::spline;
use crate::sdf::Field;

/// Points `step` mm apart along a center line, with the directions along it, up and to the side there.
pub struct Spine {
    pub p: Vec<V3>,
    pub t: Vec<V3>,
    pub u: Vec<V3>,
    pub s: Vec<V3>,
    pub len: f64,
    step: f64,
    cells: Cells,
}

/// A place in the frame of the nearest point of the line.
pub struct Place {
    /// In the world.
    pub p: V3,
    /// Length along the line, the sideways offset and the height over it.
    pub s: f64,
    pub side: f64,
    pub up: f64,
    /// How far it lies past the start or the end of the line; negative between them.
    pub past: f64,
}

impl Spine {
    /// Line through the control points (point, rough up direction), `per` points to a section before it is resampled.
    pub fn new(path: &[(V3, V3)], per: usize, step: f64) -> Spine {
        let raw = spline(&path.iter().map(|q| q.0).collect::<Vec<_>>(), per);
        let length = arclen(&raw);
        let len = length[length.len() - 1];
        let knots: Vec<f64> = (0..path.len()).map(|i| i as f64).collect();
        let ups = [0, 1, 2].map(|a| {
            let up: Vec<f64> = path.iter().map(|q| q.1[a]).collect();
            linspace(0.0, knots[knots.len() - 1], raw.len()).map(|k| interp(k, &knots, &up)).collect::<Vec<_>>()
        });
        let points = [0, 1, 2].map(|a| raw.iter().map(|q| q[a]).collect::<Vec<_>>());
        let at = |rows: &[Vec<f64>; 3], s: f64| V3([0, 1, 2].map(|a| interp(s, &length, &rows[a])));
        let along = |i: usize| i as f64 * step;
        let n = (len / step).ceil() as usize;
        let p: Vec<V3> = (0..n).map(|i| at(&points, along(i))).collect();
        let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
        let u: Vec<V3> = (0..n).map(|i| at(&ups, along(i)).perp(t[i])).collect();
        let s = t.iter().zip(&u).map(|(t, u)| t.cross(*u)).collect();
        Spine { cells: Cells::new(&p, step.max(0.5)), p, t, u, s, len, step }
    }
    /// Point and directions (along, up, side) at length s.
    pub fn at(&self, s: f64) -> [V3; 4] {
        let i = ((s / self.step).round().max(0.0) as usize).min(self.p.len() - 1);
        [self.p[i], self.t[i], self.u[i], self.s[i]]
    }
    /// Lays a body along the line into the field: `d` is its distance, asked for the places within `reach` of the line.
    pub fn lay(&self, f: &mut Field, reach: f64, d: impl Fn(Place) -> f64 + Sync) {
        f.map(|p, old| {
            let [(j, far)] = self.cells.nearest_within::<1>(p, reach);
            if far > reach {
                return old;
            }
            let q = p - self.p[j];
            let along = q.dot(self.t[j]);
            let past = match j {
                0 => -along,
                _ if j + 1 == self.p.len() => along,
                _ => f64::NEG_INFINITY,
            };
            old.min(d(Place { p, s: j as f64 * self.step + along, side: q.dot(self.s[j]), up: q.dot(self.u[j]), past }))
        });
    }
}
