//! Lofted bodies, cords, muscles and hair locks (`detailed/loft.py`), and the gripping fist, ground relief and finish of
//! figures built from them (`detailed/figkit.py`).
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, basis, linspace, tangents, v};
use crate::mesh::largest;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, add};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

/// A row of a loft: center, half width, height above the line, depth below it.
pub type Row = (V3, f64, f64, f64);

/// Row of a round section.
pub fn round(c: V3, r: f64) -> Row {
    (c, r, r, r)
}

/// What a loft can be given as a row: a `Row`, or x, y, z, half width, height above the line, depth below it.
pub trait LoftRow: Copy {
    fn row(self) -> Row;
}

impl LoftRow for Row {
    fn row(self) -> Row {
        self
    }
}

impl LoftRow for [f64; 6] {
    fn row(self) -> Row {
        let [x, y, z, w, above, below] = self;
        (v(x, y, z), w, above, below)
    }
}

/// A place on the center line of a `Loft`: center, side, up, tangent, and the radii (half width, above, below).
pub struct Station {
    pub c: V3,
    pub s: V3,
    pub u: V3,
    pub t: V3,
    pub r: V3,
}

/// Tube round a smooth center line with an egg-shaped section, closed by round caps. At each sample of the line: center,
/// tangent, up, side, and the radii (half width, height above the line, depth below it).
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

impl Loft {
    /// The curve through the rows in n samples; `up` says which way 'above' points. Without it a frame is carried along the
    /// line (`free`).
    pub fn new<R: LoftRow>(rows: &[R], up: impl Into<Option<V3>>, n: usize) -> Loft {
        let up = up.into();
        let q: Vec<[V3; 2]> = rows.iter().map(|q| q.row()).map(|(c, a, b, d)| [c, v(a, b, d)]).collect();
        let m = q.len();
        let row = |i: usize, k: usize| match i {
            0 => q[0][k] * 2.0 - q[1][k],
            i if i > m => q[m - 1][k] * 2.0 - q[m - 2][k],
            i => q[i - 1][k],
        };
        let at = |u: f64, k: usize| {
            let (i, t) = (u as usize, u.fract());
            let [a, b, c, d] = [0, 1, 2, 3].map(|j| row(i + j, k));
            (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t))
                * 0.5
        };
        let u: Vec<f64> = linspace(0.0, (m - 1) as f64 - 1e-9, n).collect();
        let c: Vec<V3> = u.iter().map(|&u| at(u, 0)).collect();
        let r = u.iter().map(|&u| at(u, 1).max(V3::splat(0.05))).collect();
        let t = tangents(&c);
        let mut carried = v(0.31, 0.2, 0.9);
        let above = |&t: &V3| {
            let a = up.unwrap_or(carried);
            carried = (a - t * a.dot(t)).unit();
            carried
        };
        let u: Vec<V3> = t.iter().map(above).collect();
        let s = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        Loft { c, t, u, s, r, cap: 0.6, blade: None }
    }
    /// With a frame carried along the line, for round tubes.
    pub fn free<R: LoftRow>(rows: &[R], n: usize) -> Loft {
        Loft::new(rows, None, n)
    }
    /// Length of the caps, as a fraction of the section (0.6 unless given).
    pub fn cap(self, cap: f64) -> Loft {
        Loft { cap, ..self }
    }
    /// A flat section with round edges, its half width the half thickness; strand: depth of the lengthwise strands on
    /// it, as a fraction of the thickness.
    pub fn blade(self, strand: f64) -> Loft {
        Loft { blade: Some(strand), ..self }
    }
    /// The loft in runs of m segments, so that each one's box holds only the points near it.
    pub fn pieces(self, m: usize) -> Vec<Op> {
        let n = self.c.len();
        let run = |i: usize| {
            let j = (i + m + 1).min(n);
            let part = |a: &[V3]| a[i..j].to_vec();
            let [c, t, u, s, r] = [&self.c, &self.t, &self.u, &self.s, &self.r].map(|a| part(a));
            add(Loft { c, t, u, s, r, ..self }, 0.0)
        };
        (0..n - 1).step_by(m).map(run).collect()
    }
    /// The same line with its 'above' turned to `up(i, above at i - 1)` at sample i.
    pub fn roll(mut self, up: impl Fn(usize, V3) -> V3) -> Loft {
        let mut last = V3::default();
        for i in 0..self.c.len() {
            let (w, t) = (up(i, last), self.t[i]);
            last = (w - t * w.dot(t)).unit();
            (self.s[i], self.u[i]) = (t.cross(last), last);
        }
        self
    }
    /// The section at sample i + w: center, tangent, up, side and radii.
    fn mix(&self, i: usize, w: f64) -> (V3, V3, V3, V3, V3) {
        let m = |a: &[V3]| a[i].lerp(a[i + 1], w);
        (m(&self.c), m(&self.t), m(&self.u), m(&self.s), m(&self.r))
    }
    /// Center, tangent, up, side and radii at t in 0..1.
    pub fn at_t(&self, t: f64) -> (V3, V3, V3, V3, V3) {
        let q = t.clamp(0.0, 1.0) * (self.c.len() - 1) as f64;
        let i = (q as usize).min(self.c.len() - 2);
        self.mix(i, q - i as f64)
    }
    /// The station at t in 0..1.
    pub fn station(&self, t: f64) -> Station {
        let (c, t, u, s, r) = self.at_t(t);
        Station { c, s, u, t, r }
    }
    /// Point `out` beyond the surface at t, `ang` degrees round from the top on the side whose x has the sign of sx.
    pub fn surf(&self, t: f64, ang: f64, sx: f64, out: f64) -> V3 {
        let q = self.station(t);
        let (sin, cos) = ang.to_radians().sin_cos();
        let s = if q.s[0] * sx < 0.0 { -q.s } else { q.s };
        let h = if ang <= 90.0 { q.r[1] } else { q.r[2] };
        let n = (s * (sin / q.r[0]) + q.u * (cos / h)).unit();
        q.c + s * (sin * q.r[0]) + q.u * (cos * h) + n * out
    }
    /// The point of the line nearest to p: its segment, and how far along that it lies (0..1).
    fn nearest(&self, p: V3) -> (usize, f64) {
        let (mut best, mut i, mut w) = (f64::INFINITY, 0, 0.0);
        for (j, l) in self.c.windows(2).enumerate() {
            let ba = l[1] - l[0];
            let t = ((p - l[0]).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
            let d = p - l[0] - ba * t;
            if d.dot(d) < best {
                (best, i, w) = (d.dot(d), j, t);
            }
        }
        (i, w)
    }
    /// Position along the samples of the point of the line nearest to p.
    pub fn locate(&self, p: V3) -> f64 {
        let (i, w) = self.nearest(p);
        i as f64 + w
    }
}

impl Prim for Loft {
    fn bbox(&self) -> (V3, V3) {
        let ends = self.c.iter().zip(&self.r).map(|(&c, r)| {
            let m = V3::splat(r[0].max(r[1]).max(r[2]));
            (c - m, c + m)
        });
        ends.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("a loft has rows")
    }
    fn at(&self, p: V3) -> f64 {
        let (i, w) = self.nearest(p);
        let (c, t, up, side, r) = self.mix(i, w);
        let d = p - c;
        let (s, u, q) = (d.dot(side), d.dot(up), d.dot(t));
        let (ra, rb) = (r[0], if u > 0.0 { r[1] } else { r[2] });
        if let Some(strand) = self.blade {
            let strands = strand * (u * 2.0 * PI / 0.72).cos() * (rb - 0.4).clamp(0.0, 0.4) / 0.4;
            let half = ra * (1.0 + 0.4 * (1.0 - (u / rb).powi(2)).clamp(0.0, 1.0) + strands);
            return v((u.abs() - (rb - ra).max(0.0)).max(0.0), s, q).len() - half;
        }
        let rc = (self.cap * ra.min(rb)).max(0.05);
        let k0 = v(s / ra, u / rb, q / rc).len();
        let k1 = v(s / (ra * ra), u / (rb * rb), q / (rc * rc)).len() + 1e-6;
        // on the axis k0 (k0 - 1) / k1 tends to 0: use the smaller radius there
        if k0 < 0.25 { -0.75 * ra.min(rb) } else { k0 * (k0 - 1.0) / k1 }
    }
}

/// One smooth round tube through points with a radius each (no beads at the joints).
pub fn cord(pts: &[V3], rs: &[f64]) -> Loft {
    assert_eq!(pts.len(), rs.len());
    let rows: Vec<Row> = pts.iter().zip(rs).map(|(&p, &r)| round(p, r)).collect();
    Loft::free(&rows, 2 * pts.len()).cap(1.0)
}

/// `cord`, never thinner than 1.05 mm on FDM.
pub fn tube(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    let cfg = *cfg;
    cord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.53))).collect::<Vec<_>>())
}

/// Flat strip of cloth, half thickness t, through rows of (x, y, z, half width).
pub fn band(cfg: &Cfg, rows: &[(V3, f64)], side: V3, t: f64) -> Loft {
    let t = cfg.pick(t, 0.4);
    Loft::new(&rows.iter().map(|&(q, w)| (q, t, w.max(t), w.max(t))).collect::<Vec<_>>(), side, 4 * rows.len()).blade(0.0)
}

/// Catmull-Rom curve through the points in n samples.
pub fn curve(pts: &[V3], n: usize) -> Vec<V3> {
    let m = pts.len();
    let p = [&[pts[0] * 2.0 - pts[1]], pts, &[pts[m - 1] * 2.0 - pts[m - 2]]].concat();
    let at = |u: f64| {
        let (i, t) = (u as usize, u.fract());
        let [a, b, c, d] = [0, 1, 2, 3].map(|k| p[i + k]);
        (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t.powi(3)) * 0.5
    };
    linspace(0.0, (m - 1) as f64 - 1e-9, n).map(at).collect()
}

/// Flat vane of a feather from p0 to p1, half width w across `side`, half thickness th, bowed by sag along nrm.
#[allow(clippy::too_many_arguments)]
pub fn vane(p0: V3, p1: V3, w: f64, side: V3, th: f64, sag: f64, nrm: V3, tip: f64, n: usize) -> Loft {
    let row = |t: f64| {
        let end = if t < 0.75 { 1.0 } else { 1.0 - (1.0 - tip) * ((t - 0.75) / 0.25).powi(2) };
        let q = (w * (0.6 + 0.4 * (t / 0.3).min(1.0)) * end).max(th);
        (p0 + (p1 - p0) * t + nrm * (sag * 4.0 * t * (1.0 - t)), th * (1.0 - 0.15 * t), q, q)
    };
    Loft::new(&linspace(0.0, 1.0, 7).map(row).collect::<Vec<_>>(), side, n).blade(0.0)
}

/// Muscle belly between two points: an ellipsoid along a-b, ra wide and rb deep, its half length `k0` of the distance.
pub fn muscle(a: V3, b: V3, ra: f64, rb: f64, k0: f64) -> Ellipsoid {
    let w = (b - a).unit();
    let s = (v(1.0, 0.0, 0.0) - w * w[0]).unit();
    Ellipsoid((a + b) / 2.0, v(ra, rb, (b - a).len() * k0), M3([s, w.cross(s), w]))
}

/// A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, `len` long, w its half width near
/// the root, t its half thickness. `side` is the direction it is broad in, `wob` how far it waves.
#[allow(clippy::too_many_arguments)]
pub fn lock(cfg: &Cfg, p0: V3, d0: V3, len: f64, w: f64, side: V3, bend: V3, t: f64, wob: f64) -> Loft {
    lock_n(cfg, p0, d0, len, w, side, bend, t, 11, wob)
}

/// `lock` with n points along it.
#[allow(clippy::too_many_arguments)]
pub fn lock_n(cfg: &Cfg, p0: V3, d0: V3, len: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> Loft {
    lock_of(cfg, (t.max(cfg.pick(0.4, 0.48)), cfg.pick(0.27, 0.47)), p0, d0, len, w, side, bend, n, wob)
}

/// A thinner lock with a blunter tip, as `lock`; n: points along it.
#[allow(clippy::too_many_arguments)]
pub fn thin_lock(cfg: &Cfg, p0: V3, d0: V3, len: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> Loft {
    lock_of(cfg, (t.max(cfg.pick(0.32, 0.5)), cfg.pick(0.29, 0.48)), p0, d0, len, w, side, bend, n, wob)
}

#[allow(clippy::too_many_arguments)]
fn lock_of(cfg: &Cfg, (t, tip): (f64, f64), p0: V3, d0: V3, len: f64, w: f64, side: V3, bend: V3, n: usize, wob: f64) -> Loft {
    let (d0, bend, side) = (d0.unit(), bend.unit(), side.unit());
    let row = |u: f64| {
        let p = p0 + (d0 * (u - 0.45 * u * u) + bend * (0.6 * u * u) + side * (wob * (1.9 * PI * u).sin())) * len;
        let wide = if u < 0.35 { 0.75 + 0.75 * u } else { 1.0 - ((u - 0.35) / 0.65).powf(1.5) };
        let hw = tip.max(w * wide);
        (p, tip.max(t * (1.0 - 0.45 * u * u)), hw, hw)
    };
    Loft::new(&linspace(0.0, 1.0, 8).map(row).collect::<Vec<_>>(), side, n).blade(cfg.pick(0.17, 0.0))
}

/// Fist round a bar of radius rh through c. back: from the bar to the back of the hand; turn: side the fingers come round
/// from; the thumb is on the `axis` end; nails > 0 adds claws of that length. Returns the wrist.
#[allow(clippy::too_many_arguments)]
pub fn grip(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, back: V3, rh: f64, s: f64, turn: f64, nails: f64) -> V3 {
    let m = basis(axis, back);
    let [u, back, w] = m.0;
    let u = u * turn;
    let (r, fr) = (rh + 0.5 * s, 0.62 * s);
    let pt = |a: f64, z: f64, q: f64| c + (back * a.to_radians().cos() + u * a.to_radians().sin()) * q + w * z;
    f.add(Ellipsoid(c + back * (rh + 0.75 * s), v(1.35, 0.95, 2.0) * s, m), 0.3);
    for (i, q) in [0.93, 1.0, 1.0, 0.93].into_iter().enumerate() {
        let (z, q) = ((i as f64 - 1.5) * 1.02 * s, fr * q);
        let line = [15.0, 50.0, 110.0, 170.0, 225.0].map(|a| pt(a, z, if a == 50.0 { r + 0.18 * s } else { r }));
        f.add(cord(&line, &[q * 1.05, q * 1.08, q, q, q * 0.95]), 0.08);
        if nails > 0.0 {
            f.add(Cone(pt(225.0, z, r), pt(262.0, z, r + 0.1 * s), q * 0.8, cfg.pick(0.2, 0.46)), 0.05);
        }
    }
    let z = 1.75 * s;
    let thumb =
        [pt(-20.0, z * 0.6, r + 0.2 * s), pt(-75.0, z * 0.95, r), pt(-135.0, z * 0.85, r), pt(-180.0, z * 0.7, r + 0.35 * s)];
    f.add(cord(&thumb, &[0.8 * s, 0.75 * s, 0.68 * s, 0.6 * s]), 0.12);
    c + back * (rh + s)
}

/// Relief over the whole base top (z = 0): height(x, y) in mm, faded out at the bevel.
pub fn ground(f: &mut Field, r_top: f64, height: impl Fn(f64, f64) -> f64 + Send + Sync) {
    let at = |p: V3| {
        let fade = ((r_top - 0.2 - p[0].hypot(p[1])) / 0.8).clamp(0.0, 1.0);
        (p[2] - (height(p[0], p[1]) * fade - 0.12)) * 0.8
    };
    f.add(Func(at, v(-r_top, -r_top, -0.6), v(r_top, r_top, 2.0)), 0.0);
}

/// The figure and its ground, fields on one grid with the base top at z = 0, as one solid on the beveled base.
pub fn finish(cfg: &Cfg, mut f: Field, ground: &Field, diam: f64) -> Result<Manifold> {
    let (r_base, h, r_top) = base_dims(diam);
    assert_eq!(f.n, ground.n);
    f.d.iter_mut().zip(&ground.d).for_each(|(a, b)| *a = a.min(*b));
    f.map(|p, d| {
        let rim = p[0].hypot(p[1]) - if p[2] < 0.4 { r_top } else { r_base } + 0.15;
        (d - cfg.pick(0.02, 0.08)).max(-0.55 - p[2]).max(rim)
    });
    f.d.iter_mut().filter(|d| **d == 0.0).for_each(|d| *d = 1e-4);
    f.fill_voids();
    let all = Manifold::batch_union(&[bevel_base(diam, cfg), f.to_solid()?.translate(0.0, 0.0, h)]);
    if !cfg.draft && all.decompose().iter().filter(|p| p.volume() > 0.1).count() > 1 {
        return Err("detached piece".into());
    }
    Ok(largest(all).simplify(cfg.vox(0.004)))
}

/// Frame whose z axis is `axis`, for flat parts.
pub fn facing(axis: V3) -> M3 {
    basis(axis, UP)
}
