//! Tubes with an egg-shaped section along a curve: bodies, cords, muscles, locks of hair (`detailed/loft.py`).
use crate::kits::human::Pchip;
use crate::kits::monster::num::{Cells, arclen, interp3};
use crate::kits::undead::spline;
use crate::sdf::FAR;
use crate::geom::M3;
use crate::geom::{linspace, v, V3};
use crate::kits::monster::num::{gradient, units};
use crate::sdf::{Ellipsoid, Prim};
use crate::Cfg;
use std::f64::consts::PI;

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

/// `curve` through points.
pub fn curve3(pts: &[V3], n: usize) -> Vec<V3> {
    curve(&pts.iter().map(|p| p.0).collect::<Vec<_>>(), n).into_iter().map(V3).collect()
}

/// A line with a frame and an egg-shaped section at each sample: center, tangent, up, side, (half width, height above
/// the line, depth below it).
#[derive(Clone)]
pub struct Loft {
    pub c: Vec<V3>,
    pub t: Vec<V3>,
    pub u: Vec<V3>,
    pub s: Vec<V3>,
    pub r: Vec<V3>,
    cap: f64,
    blade: Option<f64>,
}

/// Center, tangent, up, side and radii of a `Loft` at one place.
pub type Section = (V3, V3, V3, V3, V3);

impl Loft {
    /// rows: x, y, z, half width, height above the line, depth below it. `up` fixes which way "above" points; None
    /// carries a frame along the line (round tubes). The ends are closed by round caps.
    pub fn new(rows: &[[f64; 6]], up: Option<V3>, n: usize) -> Loft {
        let q = curve(rows, n);
        let c: Vec<V3> = q.iter().map(|a| v(a[0], a[1], a[2])).collect();
        let r = q.iter().map(|a| v(a[3], a[4], a[5]).max(V3::splat(0.05))).collect();
        let t = units(&gradient(&c));
        let mut carried = v(0.31, 0.2, 0.9);
        let u: Vec<V3> = t
            .iter()
            .map(|&t| {
                let a = up.unwrap_or_else(|| {
                    carried = (carried - t * carried.dot(t)).unit();
                    carried
                });
                (a - t * a.dot(t)).unit()
            })
            .collect();
        let s = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        Loft { c, t, u, s, r, cap: 0.6, blade: None }
    }
    /// Length of the end caps, as a fraction of the section (0.6 by default).
    pub fn cap(self, cap: f64) -> Loft {
        Loft { cap, ..self }
    }
    /// A flat section with round edges, half width = half thickness; `strand`: depth of the lengthwise strands on it,
    /// as a fraction of the thickness.
    pub fn blade(self, strand: f64) -> Loft {
        Loft { blade: Some(strand), ..self }
    }
    fn mix(&self, q: f64) -> Section {
        let i = (q as usize).min(self.c.len() - 2);
        let w = q - i as f64;
        let m = |a: &[V3]| a[i] * (1.0 - w) + a[i + 1] * w;
        (m(&self.c), m(&self.t), m(&self.u), m(&self.s), m(&self.r))
    }
    /// Interpolated section at t in 0..1.
    pub fn at_t(&self, t: f64) -> Section {
        self.mix(t.clamp(0.0, 1.0) * (self.c.len() - 1) as f64)
    }
    /// Surface point at t, `ang` degrees round from the top on the side whose x has the sign sx.
    pub fn surf(&self, t: f64, ang: f64, sx: f64, out: f64) -> V3 {
        let (c, _, u, s, r) = self.at_t(t);
        let a = ang.to_radians();
        let s = if s[0] * sx < 0.0 { -s } else { s };
        let h = if ang <= 90.0 { r[1] } else { r[2] };
        let nrm = (s * a.sin() / r[0] + u * a.cos() / h).unit();
        c + s * a.sin() * r[0] + u * a.cos() * h + nrm * out
    }
    /// Position along the samples of the point of the line nearest to p.
    pub fn locate(&self, p: V3) -> f64 {
        let (mut best, mut at) = (1e9, 0.0);
        for i in 0..self.c.len() - 1 {
            let (a, ba) = (self.c[i], self.c[i + 1] - self.c[i]);
            let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
            let q = p - a - ba * t;
            let d2 = q.dot(q);
            if d2 < best {
                (best, at) = (d2, i as f64 + t);
            }
        }
        at
    }
}

impl Prim for Loft {
    fn bbox(&self) -> (V3, V3) {
        let far = V3::splat(f64::INFINITY);
        self.c.iter().zip(&self.r).fold((far, -far), |(lo, hi), (&c, r)| {
            let m = V3::splat(r[0].max(r[1]).max(r[2]));
            (lo.min(c - m), hi.max(c + m))
        })
    }
    fn at(&self, p: V3) -> f64 {
        let (c, t, up, side, r) = self.mix(self.locate(p));
        let d = p - c;
        let (u, s, q) = (d.dot(up), d.dot(side), d.dot(t));
        let ra = r[0];
        let rb = if u > 0.0 { r[1] } else { r[2] };
        if let Some(strand) = self.blade {
            let grain = strand * (u * 2.0 * PI / 0.72).cos() * (rb - 0.4).clamp(0.0, 0.4) / 0.4;
            let th = ra * (1.0 + 0.4 * (1.0 - (u / rb).powi(2)).clamp(0.0, 1.0) + grain);
            return ((u.abs() - (rb - ra).max(0.0)).max(0.0).powi(2) + s * s + q * q).sqrt() - th;
        }
        let rc = (self.cap * ra.min(rb)).max(0.05);
        let k0 = v(s / ra, u / rb, q / rc).len();
        let k1 = v(s / (ra * ra), u / (rb * rb), q / (rc * rc)).len() + 1e-6;
        // on the axis k0 (k0 - 1) / k1 tends to 0: use the smaller radius there
        if k0 < 0.25 {
            -0.75 * ra.min(rb)
        } else {
            k0 * (k0 - 1.0) / k1
        }
    }
}

/// One smooth round tube through the points (no beads at the joints).
pub fn cord(pts: &[V3], rs: &[f64]) -> Loft {
    let rows: Vec<[f64; 6]> = pts.iter().zip(rs).map(|(p, &a)| [p[0], p[1], p[2], a, a, a]).collect();
    Loft::new(&rows, None, 2 * rows.len()).cap(1.0)
}

/// Muscle belly between two points: an ellipsoid along a-b, ra wide and rb deep.
pub fn muscle(a: V3, b: V3, ra: f64, rb: f64, k0: f64) -> Ellipsoid {
    let w = (b - a).unit();
    let s = (v(1.0, 0.0, 0.0) - w * w[0]).unit();
    Ellipsoid((a + b) / 2.0, v(ra, rb, (b - a).len() * k0), M3([s, w.cross(s), w]))
}

/// A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, l long, w its half width near the
/// root, t its half thickness, n samples, `wob` its sway. `side` is the direction it is broad in.
#[allow(clippy::too_many_arguments)]
pub fn lock(cfg: &Cfg, p0: V3, d0: V3, l: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> Loft {
    let (d0, bend, side) = (d0.unit(), bend.unit(), side.unit());
    let t = t.max(cfg.pick(0.4, 0.48));
    let tip = cfg.pick(0.27, 0.47);
    let rows: Vec<[f64; 6]> = linspace(0.0, 1.0, 8)
        .map(|u| {
            let p = p0 + (d0 * (u - 0.45 * u * u) + bend * (0.6 * u * u)) * l + side * (l * wob * (2.0 * PI * u * 0.95).sin());
            let prof = if u < 0.35 { 0.75 + 0.75 * u } else { 1.0 - ((u - 0.35) / 0.65).powf(1.5) };
            let hw = tip.max(w * prof);
            [p[0], p[1], p[2], tip.max(t * (1.0 - 0.45 * u * u)), hw, hw]
        })
        .collect();
    Loft::new(&rows, Some(side), n).blade(cfg.pick(0.17, 0.0))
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
