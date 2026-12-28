//! Primitives that many figures use beyond those of "sdf.rs": boolean groups, blades, plates, discs, coat skirts,
//! hats and limb sections. From `detailed/human.py`, `membrane.py`, `imp.py`, `boar.py`, `goblin_boss.py`, `arms.py`,
//! `ghoul.py` and `kobold.py`.
use crate::geom::{M3, V3, interp, linspace, modulo, v};
use crate::kits::monster::num::Cells;
use crate::kits::monster::num::Cubic;
pub use crate::kits::parts::Slab;
use crate::rng::Rng;
use crate::sdf::Local;
use crate::sdf::{Ellipsoid, Func, Prim, smax};
use std::f64::consts::{PI, TAU};

const BIG: f64 = 1.0e3;

/// A 2-D distance d2 across and dz through a slab, as one distance with edges rounded by r (both already moved in by r).
pub fn round_edge(d2: f64, dz: f64, r: f64) -> f64 {
    d2.max(0.0).hypot(dz.max(0.0)) + d2.max(dz).min(0.0) - r
}

/// a without b (smooth, radius k); the box is a's.
pub struct Diff<A, B>(pub A, pub B, pub f64);

impl<A: Prim, B: Prim> Prim for Diff<A, B> {
    fn bbox(&self) -> (V3, V3) {
        self.0.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        smax(self.0.at(p), -self.1.at(p), self.2)
    }
}

/// a intersected with b (smooth, radius k); the box is a's.
pub struct Inter<A, B>(pub A, pub B, pub f64);

impl<A: Prim, B: Prim> Prim for Inter<A, B> {
    fn bbox(&self) -> (V3, V3) {
        self.0.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        smax(self.0.at(p), self.1.at(p), self.2)
    }
}

/// Half-space through a point, inside on the side opposite its unit normal. Only for use inside `Diff` and `Inter`.
pub struct Plane(pub V3, pub V3);

impl Prim for Plane {
    fn bbox(&self) -> (V3, V3) {
        (V3::splat(-BIG), V3::splat(BIG))
    }
    fn at(&self, p: V3) -> f64 {
        (p - self.0).dot(self.1)
    }
}

/// Triangular plate a, b, c of half thickness r with round edges (skin between toes, frills).
pub struct Tri(pub V3, pub V3, pub V3, pub f64);

impl Prim for Tri {
    fn bbox(&self) -> (V3, V3) {
        (self.0.min(self.1).min(self.2) - V3::splat(self.3), self.0.max(self.1).max(self.2) + V3::splat(self.3))
    }
    fn at(&self, p: V3) -> f64 {
        let Tri(a, b, c, r) = *self;
        let n = (b - a).cross(a - c);
        let (mut e2, mut inside) = (f64::INFINITY, 0.0);
        for (p0, p1) in [(a, b), (b, c), (c, a)] {
            let (e, w) = (p1 - p0, p - p0);
            let d = w - e * (w.dot(e) / e.dot(e)).clamp(0.0, 1.0);
            e2 = e2.min(d.dot(d));
            let side = w.dot(e.cross(n));
            inside += if side == 0.0 { 0.0 } else { side.signum() };
        }
        let d2 = if inside < 2.0 { e2 } else { (p - a).dot(n).powi(2) / n.dot(n) };
        d2.sqrt() - r
    }
}

/// Flat blade: a 2-D round shape round the center line `pts`, in the plane with normal `n`; half width hw[i] at pts[i],
/// thickness t, rounded edges.
pub struct Blade {
    p: Vec<V3>,
    hw: Vec<f64>,
    t: f64,
    n: V3,
    round: f64,
}

impl Blade {
    pub fn new(pts: &[V3], hw: &[f64], t: f64, normal: V3) -> Blade {
        Blade::rounded(pts, hw, t, normal, 0.8 * (0.5 * t).min(0.25))
    }
    pub fn rounded(pts: &[V3], hw: &[f64], t: f64, normal: V3, round: f64) -> Blade {
        assert_eq!(pts.len(), hw.len());
        Blade { p: pts.to_vec(), hw: hw.iter().map(|w| w.max(round + 0.02)).collect(), t, n: normal.unit(), round }
    }
}

impl Prim for Blade {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.hw.iter().copied().fold(self.t, f64::max) + 0.05);
        let (lo, hi) = self.p.iter().fold((self.p[0], self.p[0]), |b, &q| (b.0.min(q), b.1.max(q)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let (n, round) = (self.n, self.round);
        let dz = (p - self.p[0]).dot(n).abs() - (0.5 * self.t - round);
        let mut d2 = BIG;
        for i in 0..self.p.len() - 1 {
            let (a, b) = (self.p[i], self.p[i + 1]);
            let ab = (b - a) - n * (b - a).dot(n);
            let q = p - a;
            let t = (q.dot(ab) / (ab.dot(ab) + 1e-12)).clamp(0.0, 1.0);
            let q = q - ab * t;
            let q = q - n * q.dot(n);
            d2 = d2.min(q.len() - (self.hw[i] + (self.hw[i + 1] - self.hw[i]) * t - round));
        }
        round_edge(d2, dz, round)
    }
    fn thicken(&mut self, r: f64) {
        self.t = self.t.max(2.0 * r);
        self.hw.iter_mut().for_each(|w| *w = w.max(r));
    }
}

/// Flared coat skirt: a shell of thickness t round the vertical axis through c, from z_top down to a hem. Its radius
/// rx, ry at the top grows by `flare` per mm downward; open at the front over the half angles open.0 (top) to open.1
/// (hem); `folds` is the depth and number of the ripples.
#[derive(Clone)]
pub struct Skirt {
    pub c: V3,
    pub rx: f64,
    pub ry: f64,
    pub z_top: f64,
    pub z_bot: f64,
    pub t: f64,
    pub flare: f64,
    pub open: (f64, f64),
    pub folds: (f64, f64),
    pub hem_amp: f64,
    pub vent: f64,
    /// Degrees.
    pub yaw: f64,
}

impl Skirt {
    /// The usual flare, opening, folds, hem and back vent.
    pub fn new(c: V3, rx: f64, ry: f64, z_top: f64, z_bot: f64, t: f64) -> Skirt {
        Skirt {
            c,
            rx,
            ry,
            z_top,
            z_bot,
            t,
            flare: 0.25,
            open: (0.35, 0.9),
            folds: (0.22, 9.0),
            hem_amp: 0.35,
            vent: 0.12,
            yaw: 0.0,
        }
    }
}

impl Prim for Skirt {
    fn bbox(&self) -> (V3, V3) {
        let r = self.rx.max(self.ry) + self.flare * (self.z_top - self.z_bot) + self.folds.0 + self.t + 0.5;
        let c = self.c;
        (v(c[0] - r, c[1] - r, self.z_bot - self.hem_amp - self.t), v(c[0] + r, c[1] + r, self.z_top + self.t))
    }
    fn at(&self, p: V3) -> f64 {
        let (x, y) = (p[0] - self.c[0], p[1] - self.c[1]);
        let th = modulo(x.atan2(-y) - self.yaw.to_radians() + PI, TAU) - PI; // 0 at the front, positive toward +X
        let depth = (self.z_top - p[2]).max(0.0);
        let (amp, nf) = self.folds;
        let ripple = (nf * th + 0.7).sin() * (depth / 3.0).clamp(0.0, 1.0);
        let rc = 1.0 / (th.sin() / self.rx).hypot(th.cos() / self.ry) + self.flare * depth + amp * ripple;
        let r = x.hypot(y);
        let shell = (r - rc).abs() - 0.5 * self.t;
        let zb = self.z_bot + self.hem_amp * ((nf / 2.0).round_ties_even() * th + 1.3).sin(); // whole waves: no step at the back
        let dz = (p[2] - self.z_top).max(zb - p[2]);
        let frac = (depth / (self.z_top - self.z_bot).max(1e-6)).clamp(0.0, 1.0);
        let open = (self.open.0 + (self.open.1 - self.open.0) * frac - th.abs()) * rc; // arc length into the opening
        let vent = (self.vent * ((frac - 0.45) / 0.55).clamp(0.0, 1.0) - (PI - th.abs())) * rc;
        let d = shell.max(dz).max(open.max(vent));
        // a bead along the free edges: a bare edge is the thinnest part of a thin shell
        let rb = 0.62 * self.t;
        let hem = ((r - rc).hypot(p[2] - zb - 0.3 * self.t) - rb).max(open.max(vent));
        let facing = ((r - rc).hypot(open + 0.3 * self.t) - rb).max(dz);
        d.min(hem.min(facing))
    }
}

/// A `Skirt` worn as a cloak (`detailed/hooded_stranger.py`): folds of three frequencies that deepen toward a ragged hem,
/// fuller front edges that fall outward, no vent.
#[derive(Clone)]
pub struct Cloak(pub Skirt);

impl Cloak {
    /// Height of the hem at the angle th from the front.
    pub fn hem(&self, th: f64) -> f64 {
        self.0.z_bot + self.0.hem_amp * ((5.0 * th + 1.3).sin() + 0.4 * (13.0 * th + 0.4).sin())
    }
}

impl Prim for Cloak {
    fn bbox(&self) -> (V3, V3) {
        self.0.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        let k = &self.0;
        let (x, y) = (p[0] - k.c[0], p[1] - k.c[1]);
        let th = modulo(x.atan2(-y) - k.yaw.to_radians() + PI, 2.0 * PI) - PI;
        let depth = (k.z_top - p[2]).max(0.0);
        let (amp, n) = k.folds;
        let frac = (depth / (k.z_top - k.z_bot).max(1e-6)).clamp(0.0, 1.0);
        let half_open = k.open.0 + (k.open.1 - k.open.0) * frac;
        let edge = (1.0 - (th.abs() - half_open) / 0.7).clamp(0.0, 1.0);
        let fold = (n * th + 0.7).sin() + 0.55 * ((n - 4.0) * th + 2.3 + 0.8 * frac).sin() + 0.3 * ((n + 5.0) * th + 4.1).sin();
        let ripple = fold * (depth / 4.0).clamp(0.0, 1.0) * (0.55 + 0.45 * frac) * (1.0 + 0.6 * edge) / 1.3;
        let r0 = 1.0 / (th.sin() / k.rx).hypot(th.cos() / k.ry);
        let rc = r0 + k.flare * depth + amp * ripple + 0.9 * edge * edge * (depth / 5.0).clamp(0.0, 1.0);
        let r = x.hypot(y);
        let hem = self.hem(th);
        let d_z = (p[2] - k.z_top).max(hem - p[2]);
        let d_open = (half_open - th.abs()) * rc;
        let sheet = ((r - rc).abs() - 0.5 * k.t).max(d_z).max(d_open);
        let bead_hem = ((r - rc).hypot(p[2] - hem - 0.3 * k.t) - 0.62 * k.t).max(d_open);
        let bead_open = ((r - rc + 0.15 * k.t).hypot(d_open + 0.35 * k.t) - 0.75 * k.t).max(d_z);
        sheet.min(bead_hem).min(bead_open)
    }
}

/// Hat brim turned up on three sides, one corner at the front. Local z of m is the hat's axis, local -y its front. The
/// shell of thickness t rises from the crown radius rc outward to r_out (more by `corner` at the corners).
pub struct TricornBrim {
    pub c: V3,
    pub m: M3,
    pub rc: f64,
    pub r_out: f64,
    pub t: f64,
    pub rise: f64,
    pub corner: f64,
}

impl Prim for TricornBrim {
    fn bbox(&self) -> (V3, V3) {
        let r = self.r_out * (1.0 + self.corner) + self.t;
        let e = self.m.extent(v(r, r, self.rise + self.t + 0.5)) + V3::splat(0.2);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.c);
        let (r, th, t) = (q[0].hypot(q[1]), q[0].atan2(-q[1]), self.t);
        let rim = |a: f64| self.r_out * (1.0 + self.corner * (3.0 * a).cos().clamp(0.0, 1.0).powi(2));
        let height = |a: f64| self.rise * (0.18 + 0.82 * 0.5 * (1.0 - (3.0 * a).cos()));
        let z = |r: f64, a: f64| height(a) * ((r - self.rc) / (rim(a) - self.rc).max(1e-3)).clamp(0.0, 1.0).powf(1.6);
        let e = 0.02;
        let gr = (z(r + e, th) - z(r - e, th)) / (2.0 * e);
        let gt = (z(r, th + e) - z(r, th - e)) / (2.0 * e * r.max(0.5));
        let sheet = (q[2] - z(r, th)).abs() / (1.0 + gr * gr + gt * gt).sqrt() - 0.5 * t;
        // The rim is cut square to the sheet: a radial cut would slice the steep sides into slivers.
        let (ro, end) = (rim(th), height(th));
        let slope = end * 1.6 / (ro - self.rc).max(1e-3);
        let cut = ((r - ro) + (q[2] - end) * slope) / (1.0 + slope * slope).sqrt();
        let dr = cut.max(r - ro - 0.6 * t).max(self.rc - 0.4 - r);
        let round = 0.35 * t;
        let bead = (r - (ro - 0.25 * t)).hypot(q[2] - end) - 0.68 * t; // braid round the rim
        round_edge(sheet + round, dr + round, round).min(bead)
    }
}

/// Cylinder: center, axis (unit), radius, half length, rounding of the edges.
pub struct Disc(pub V3, pub V3, pub f64, pub f64, pub f64);

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.2 + self.3);
        (self.0 - e, self.0 + e)
    }
    fn at(&self, p: V3) -> f64 {
        let Disc(c, axis, r, half, round) = *self;
        let q = p - c;
        let t = q.dot(axis);
        round_edge((q.dot(q) - t * t).max(0.0).sqrt() - r + round, t.abs() - half + round, round)
    }
}

/// Polygon `pts` (in u, v coordinates) in the plane through c, t thick, thinning to `edge` thick over the distance
/// `bevel` from its cutting edges (`sharp`, one flag per side).
pub struct Plate {
    c: V3,
    m: M3,
    pts: Vec<(f64, f64)>,
    t: f64,
    edge: f64,
    bevel: f64,
    sharp: Vec<bool>,
    round: f64,
}

impl Plate {
    pub fn new(c: V3, u: V3, w: V3, pts: &[(f64, f64)], t: f64) -> Plate {
        let (u, w) = (u.unit(), w.unit());
        Plate {
            c,
            m: M3([u, w, u.cross(w)]),
            pts: pts.to_vec(),
            t,
            edge: t,
            bevel: 0.0,
            sharp: vec![true; pts.len()],
            round: 0.05,
        }
    }
    /// All at once, in the order of `Plate` in `detailed/arms.py`; None: edge as thick as the plate, every edge sharp.
    #[allow(clippy::too_many_arguments)]
    pub fn shaped(c: V3, u: V3, w: V3, pts: &[[f64; 2]], t: f64, edge: Option<f64>, bevel: f64, sharp: Option<&[bool]>, round: f64) -> Plate {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&[a, b]| (a, b)).collect();
        let sharp = sharp.map_or(vec![true; pts.len()], <[bool]>::to_vec);
        Plate::new(c, u, w, &pts, t).beveled(edge.unwrap_or(t), bevel, &sharp).rounded(round)
    }
    pub fn beveled(self, edge: f64, bevel: f64, sharp: &[bool]) -> Plate {
        assert_eq!(sharp.len(), self.pts.len());
        Plate { edge, bevel, sharp: sharp.to_vec(), ..self }
    }
    pub fn rounded(self, round: f64) -> Plate {
        Plate { round, ..self }
    }
}

impl Prim for Plate {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(0.5 * self.t + 0.1);
        let at = self.pts.iter().map(|&(a, b)| self.c + self.m.0[0] * a + self.m.0[1] * b);
        let (lo, hi) = at.fold((V3::splat(f64::INFINITY), V3::splat(-f64::INFINITY)), |b, q| (b.0.min(q), b.1.max(q)));
        (lo - e, hi + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.c);
        let (mut d2, mut to_edge, mut inside) = (BIG, BIG, false);
        for (i, &a) in self.pts.iter().enumerate() {
            let b = self.pts[(i + 1) % self.pts.len()];
            let (e, w) = ((b.0 - a.0, b.1 - a.1), (q[0] - a.0, q[1] - a.1));
            let t = ((w.0 * e.0 + w.1 * e.1) / (e.0 * e.0 + e.1 * e.1)).clamp(0.0, 1.0);
            let d = (w.0 - e.0 * t).hypot(w.1 - e.1 * t);
            d2 = d2.min(d);
            if self.sharp[i] {
                to_edge = to_edge.min(d);
            }
            let sides = [q[1] >= a.1, q[1] < b.1, e.0 * w.1 - e.1 * w.0 > 0.0];
            inside ^= sides == [true; 3] || sides == [false; 3];
        }
        let d2 = if inside { -d2 } else { d2 };
        let mut half = 0.5 * self.t;
        if self.bevel > 0.0 {
            half = half.min(0.5 * self.edge + 0.5 * (self.t - self.edge) * (to_edge / self.bevel).clamp(0.0, 1.0));
        }
        round_edge(d2 + self.round, q[2].abs() - half + self.round, self.round)
    }
}

/// Limb segment from a to b with an elliptical section that follows a profile of rows [t, half width, half depth, offset
/// toward `front`]; both ends close in a cap, so consecutive segments meet without a ball (`MuscleSeg`, `_Seg`).
#[derive(Clone)]
pub struct MuscleSeg {
    a: V3,
    b: V3,
    m: M3,
    len: f64,
    /// t, half width, half depth, offset
    rows: [Vec<f64>; 4],
    margin: f64,
}

impl MuscleSeg {
    pub fn new(a: V3, b: V3, front: V3, profile: &[[f64; 4]], r_min: f64) -> MuscleSeg {
        let len = (b - a).len();
        let e = (b - a) / len;
        let fr = front - e * front.dot(e);
        let fr = if fr.len() > 1e-6 { fr.unit() } else { e.cross(v(1.0, 0.0, 0.0)).unit() };
        let mut rows = spline_rows(profile, 6);
        rows.sort_by(|x, y| x[0].total_cmp(&y[0]));
        let col = |i: usize, least: f64| rows.iter().map(|r| r[i].max(least)).collect::<Vec<f64>>();
        let none = f64::NEG_INFINITY;
        let rows = [col(0, none), col(1, r_min), col(2, r_min), col(3, none)];
        let margin = (0..rows[0].len()).map(|i| rows[1][i].max(rows[2][i] + rows[3][i].abs())).fold(0.0, f64::max) + 0.1;
        MuscleSeg { a, b, m: M3([e.cross(fr), fr, e]), len, rows, margin }
    }
}

impl Prim for MuscleSeg {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.margin);
        (self.a.min(self.b) - m, self.a.max(self.b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.a);
        let t = (q[2] / self.len).clamp(0.0, 1.0);
        let [w, d, o] = [1, 2, 3].map(|i| interp(t, &self.rows[0], &self.rows[i]));
        let past = if q[2] < 0.0 { q[2] } else { (q[2] - self.len).max(0.0) };
        let r = w.min(d);
        (v(q[0] / w, (q[1] - o) / d, past / r).len() - 1.0) * r
    }
}

/// Catmull-Rom curve through rows of N columns, n rows per span and the last one (`catmull`).
pub fn spline_rows<const N: usize>(rows: &[[f64; N]], n: usize) -> Vec<[f64; N]> {
    let m = rows.len();
    let past = |a: [f64; N], b: [f64; N]| std::array::from_fn(|k| 2.0 * a[k] - b[k]);
    let mut p = vec![past(rows[0], rows[1])];
    p.extend(rows);
    p.push(past(rows[m - 1], rows[m - 2]));
    let mut out = Vec::new();
    for q in p.windows(4) {
        for i in 0..n {
            out.push(catmull_at(q, i as f64 / n as f64));
        }
    }
    out.push(rows[m - 1]);
    out
}

/// The curve between the middle two of four rows, at t in 0..1.
pub fn catmull_at<const N: usize>(q: &[[f64; N]], t: f64) -> [f64; N] {
    std::array::from_fn(|k| {
        let (a, b, c, d) = (q[0][k], q[1][k], q[2][k], q[3][k]);
        0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t.powi(3))
    })
}

/// Faceted stone: n random planes set evenly round an ellipsoid, then shaken, their edges rounded by k
/// (`Facet` of `detailed/galeb_duhr.py`).
pub struct Stone {
    c: V3,
    shell: Ellipsoid,
    /// Normal and distance from c.
    planes: Vec<(V3, f64)>,
    k: f64,
}

impl Stone {
    pub fn new(c: V3, radii: V3, m: M3, seed: u64, n: usize, k: f64) -> Stone {
        let mut rng = Rng::new(seed);
        let turn = rng.uniform(0.0, 6.28);
        let spread = |i: usize| {
            let i = i as f64 + 0.5;
            let z = 1.0 - 2.0 * i / n as f64;
            let (a, q) = (PI * (1.0 + 5.0_f64.sqrt()) * i + turn, (1.0 - z * z).sqrt());
            v(q * a.cos(), q * a.sin(), z)
        };
        let normals: Vec<V3> = (0..n).map(|i| (spread(i) + rng.normal3(0.0, 0.22)).unit()).collect();
        let planes = normals.into_iter().map(|q| (m * q, q.zip(radii, |a, r| a * r).len() * rng.uniform(0.80, 0.95))).collect();
        Stone { c, shell: Ellipsoid(c, radii * 1.04, m), planes, k: 0.45 * k }
    }
}

impl Prim for Stone {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.shell.bbox();
        (lo - V3::splat(0.3), hi + V3::splat(0.3))
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.c;
        self.planes.iter().fold(self.shell.at(p), |d, (n, o)| smax(d, n.dot(q) - o, self.k))
    }
}

/// Upright truncated cone from c (radius r.0) up by h (radius r.1), flat ends, edges rounded.
pub struct Frustum {
    pub c: V3,
    pub h: f64,
    pub r: (f64, f64),
    pub round: f64,
}

impl Prim for Frustum {
    fn bbox(&self) -> (V3, V3) {
        let e = self.r.0.max(self.r.1) + 0.5;
        (self.c - v(e, e, 0.5), self.c + v(e, e, self.h + 0.5))
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.c;
        let slope = (self.r.1 - self.r.0) / self.h;
        let side = (q[0].hypot(q[1]) - (self.r.0 + slope * q[2].clamp(0.0, self.h))) / (1.0 + slope * slope).sqrt();
        round_edge(side + self.round, (q[2] - self.h / 2.0).abs() - self.h / 2.0 + self.round, self.round)
    }
}

/// A part built round the origin, turned by the rotation and moved to the point.
pub struct Posed(pub Box<dyn Prim>, pub M3, pub V3);

impl Prim for Posed {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.0.bbox();
        let (m, e) = (self.2 + self.1 * ((lo + hi) / 2.0), (hi - lo) / 2.0);
        let e = V3([0, 1, 2].map(|k| (0..3).map(|i| self.1.0[i][k].abs() * e[i]).sum()));
        (m - e, m + e)
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(self.1.inv(p - self.2))
    }
}

/// f given in the local frame l (its scale is not used), inside the local box lo..hi (`_in` of `detailed/bulette.py`).
pub fn within(l: &Local, f: impl Fn(V3) -> f64 + Sync + Send, lo: V3, hi: V3) -> impl Prim {
    let (r, c) = (l.r, l.c);
    let (m, e) = (c + r * ((lo + hi) / 2.0), (hi - lo) / 2.0);
    let e = V3([0, 1, 2].map(|k| (0..3).map(|i| r.0[i][k].abs() * e[i]).sum()));
    Func(move |p: V3| f(r.inv(p - c)), m - e, m + e)
}

/// A part built round the origin, stretched along its axes by `scale`, then turned by the rotation and moved to the point
/// (`Flat` of `detailed/sobek.py`).
pub struct Stretched {
    prim: Box<dyn Prim>,
    c: V3,
    r: M3,
    scale: V3,
}

impl Stretched {
    pub fn new(prim: impl Prim + 'static, c: V3, r: M3, scale: V3) -> Stretched {
        Stretched { prim: Box::new(prim), c, r, scale }
    }
}

impl Prim for Stretched {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.prim.bbox();
        let (m, e) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
        let m = self.c + self.r * V3([0, 1, 2].map(|k| m[k] * self.scale[k]));
        let e = V3([0, 1, 2].map(|k| (0..3).map(|i| self.r.0[i][k].abs() * e[i] * self.scale[i]).sum()));
        (m - e, m + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.r.inv(p - self.c);
        let s = self.scale;
        self.prim.at(V3([0, 1, 2].map(|k| q[k] / s[k]))) * s[0].min(s[1]).min(s[2])
    }
}

/// Flat strap or tongue along points q with side vectors, half widths and half thicknesses; grooved down the middle.
pub struct Strap {
    cells: Cells,
    q: Vec<V3>,
    /// Along the strap, across it and out of it.
    axes: Vec<M3>,
    w: Vec<f64>,
    h: Vec<f64>,
    groove: f64,
}

impl Strap {
    pub fn new(q: &[V3], side: &[V3], w: &[f64], h: &[f64], groove: f64) -> Strap {
        const N: usize = 160;
        let (line, sides) = (Cubic::even(q), Cubic::even(side));
        let at = |t: f64| {
            let (p, d) = (line.at(t), line.slope(t).unit());
            let s = sides.at(t);
            let s = (s - d * s.dot(d)).unit();
            (p, M3([d, s, d.cross(s)]))
        };
        let (q, axes): (Vec<V3>, Vec<M3>) = linspace(0.0, 1.0, N).map(at).unzip();
        let spread = |x: &[f64]| {
            let knots = linspace(0.0, 1.0, x.len()).collect::<Vec<_>>();
            linspace(0.0, 1.0, N).map(|t| interp(t, &knots, x)).collect::<Vec<_>>()
        };
        Strap { cells: Cells::new(&q, 0.3), q, axes, w: spread(w), h: spread(h), groove }
    }
}

impl Prim for Strap {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.w.iter().copied().fold(0.0, f64::max));
        let (lo, hi) = self.q.iter().fold((self.q[0], self.q[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let [(i, _)] = self.cells.nearest::<1>(p);
        let V3([a, b, n]) = self.axes[i].inv(p - self.q[i]);
        let end = if i == 0 || i == self.q.len() - 1 { a } else { 0.0 };
        let n = n.abs() + if n > 0.0 { self.groove * (-(b / 0.22).powi(2)).exp() } else { 0.0 };
        // rounded slab: distance to a flat strip of half width w - h, less h
        let e = (b.abs() - (self.w[i] - self.h[i])).max(0.0);
        ((e * e + n * n + end * end).sqrt() - self.h[i]) * 0.85
    }
}
