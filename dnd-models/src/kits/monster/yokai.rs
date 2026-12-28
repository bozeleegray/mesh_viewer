//! Shared parts of the Japanese demons and of the figures built like them: ground, rocks, cloth, a fist, and the trim to
//! the base (`detailed/yokai_kit.py`, `yokaikit.py`, `tengu.py`). z = 0 is the base top while they are modeled.
use crate::bases::{base_dims, bevel_base, heightfield, Style};
use crate::geom::{linspace, modulo, v, M3, UP, V3};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::num::{largest, sign, Cells, Cubic};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Ellipsoid, Field, Func, Prim, Sphere};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

/// A direction few parts lie along: the usual `up` of `axes`.
pub const SKEW: V3 = v(0.31, 0.9, 0.2);

/// Rotation whose third column is d.
pub fn axes(d: V3, up: V3) -> M3 {
    let d = d.unit();
    let u = d.cross(up).unit();
    M3([u, d.cross(u), d])
}

/// Free-standing cord, stem or lock: a limb with its radii kept printable.
pub fn rod(cfg: &Cfg, pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    limb(pts, &rs.iter().map(|r| r.max(cfg.pick(0.31, 0.57))).collect::<Vec<_>>(), n)
}

/// Cloth: a surface of half thickness `half`, from points of it 0.07 mm or less apart.
pub struct Cloth {
    pts: Cells,
    /// How far the relief rises at each point; empty for smooth cloth.
    relief: Vec<f64>,
    half: f64,
    lo: V3,
    hi: V3,
}

impl Cloth {
    /// f: the surface, both parameters in 0..1; size: its length (mm).
    pub fn new(f: impl Fn(f64, f64) -> V3, half: f64, size: f64) -> Cloth {
        let n = (size / 0.07) as usize;
        Cloth::from_points(&grid(n, n).map(|(u, w)| f(u, w)).collect::<Vec<_>>(), Vec::new(), half, half)
    }

    /// Cloth of u length size.0 and w length size.1 with holes and torn edges: it is left out where `keep` is false.
    /// relief(u, w): how far the pattern of the weave rises (mm).
    pub fn torn(
        f: impl Fn(f64, f64) -> V3,
        half: f64,
        size: (f64, f64),
        relief: impl Fn(f64, f64) -> f64,
        keep: impl Fn(f64, f64) -> bool,
    ) -> Cloth {
        let (pts, relief): (Vec<_>, Vec<_>) = grid((size.0 / 0.07) as usize, (size.1 / 0.07) as usize)
            .filter(|&(u, w)| keep(u, w))
            .map(|(u, w)| (f(u, w), relief(u, w)))
            .unzip();
        Cloth::from_points(&pts, relief, half, half + 0.1)
    }

    fn from_points(pts: &[V3], relief: Vec<f64>, half: f64, pad: f64) -> Cloth {
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
        Cloth { pts: Cells::new(pts, 0.3), relief, half, lo: lo - V3::splat(pad), hi: hi + V3::splat(pad) }
    }
}

/// Points (u, w) of the unit square, n x m of them.
fn grid(n: usize, m: usize) -> impl Iterator<Item = (f64, f64)> {
    linspace(0.0, 1.0, n).flat_map(move |u| linspace(0.0, 1.0, m).map(move |w| (u, w)))
}

impl Prim for Cloth {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let far = self.half + 1.2;
        let [(i, d)] = self.pts.nearest_within(p, far);
        let relief = if d < far { self.relief.get(i).copied().unwrap_or(0.0) } else { 0.0 };
        d.min(far) - relief - self.half
    }
}

/// Strap of kelp along the curve p, blade across `side` and w wide to each side, with a ruffled edge.
pub fn kelp(p: &[V3], side: V3, w: f64, ruffle: f64, half: f64, phase: f64) -> Cloth {
    let side = side.unit();
    let c = Cubic::even(p);
    let surface = |u: f64, t: f64| {
        let (p, d) = (c.at(u), c.slope(u));
        let n = d.unit().cross(side);
        let n = n / (n.len() + 1e-9);
        let b = (t - 0.5) * 2.0;
        let w = w * (PI * (0.18 + 0.8 * u).clamp(0.0, 1.0)).sin().powf(0.6);
        p + side * (b * w) + n * (ruffle * b.abs().powf(1.5) * (15.0 * u + phase + 1.5 * sign(b)).sin())
    };
    Cloth::new(surface, half, p.windows(2).map(|q| (q[1] - q[0]).len()).sum::<f64>() * 1.2)
}

/// How a hanging or flying panel moves.
pub struct Drape {
    /// Depth and number of the waves.
    pub wave: f64,
    pub n: f64,
    /// How torn the lower edge is.
    pub rag: f64,
    pub seed: f64,
    /// Billow of the middle.
    pub belly: f64,
    /// Direction of the waves and the billow.
    pub out: V3,
    pub size: f64,
    pub half: Option<f64>,
}

impl Default for Drape {
    fn default() -> Drape {
        Drape { wave: 0.35, n: 4.0, rag: 0.5, seed: 0.0, belly: 0.0, out: v(0.0, 1.0, 0.0), size: 12.0, half: None }
    }
}

/// Panel between the polylines top and bot.
pub fn cloth(cfg: &Cfg, top: &[V3], bot: &[V3], g: &Drape) -> Cloth {
    let line = |p: &[V3]| [0, 1, 2].map(|a| Pchip::new(linspace(0.0, 1.0, p.len()).collect(), p.iter().map(|q| q[a]).collect()));
    let (t, b) = (line(top), line(bot));
    let o = g.out.unit();
    let surface = |u: f64, w: f64| {
        let w = w * (1.0 - g.rag * 0.16 * (1.0 + (17.0 * u + g.seed).sin() * (7.0 * u + 2.0 * g.seed).sin()));
        let p = V3([0, 1, 2].map(|a| t[a].at(u) * (1.0 - w) + b[a].at(u) * w));
        let q = g.wave * w * (2.0 * PI * g.n * u + g.seed + 1.2 * w).sin() + g.belly * (PI * w).sin();
        p + o * q
    };
    Cloth::new(surface, g.half.unwrap_or(cfg.pick(0.38, 0.58)), g.size)
}

/// Split block of stone: a convex polyhedron of n planes with a level top, bedding planes and a rough skin.
pub fn rock(c: V3, rad: V3, seed: u64, n: usize) -> impl Prim {
    let mut rng = Rng::new(seed);
    let by = |a: V3, b: V3| V3(std::array::from_fn(|i| a[i] * b[i]));
    let dirs: Vec<V3> = (0..n).map(|_| by(rng.normal3(0.0, 1.0), v(1.0, 1.0, 0.45)).unit()).collect();
    let planes: Vec<(V3, f64)> = dirs.iter().map(|&d| (d, by(d, rad).len() * rng.uniform(0.8, 0.98))).collect();
    let (noise, fine) = (Noise3::new(1.7, seed), Noise3::new(0.6, seed + 1));
    let f = move |p: V3| {
        let q = p - c;
        let g = planes.iter().fold(q[2] - rad[2], |g, &(d, o)| smax(g, d.dot(q) - o, 0.12));
        let side = ((rad[2] - 0.35 - q[2]) / 0.4).clamp(0.0, 1.0);
        let nz = noise.at(p);
        let bed = (-((modulo((q[2] + 0.18 * q[0] + 0.35 * nz) / 1.15, 1.0) - 0.5) / 0.1).powi(2)).exp();
        (g + side * (0.2 * bed + 0.13 * nz) + 0.05 * fine.at(p)) * 0.85
    };
    Func(f, c - rad - V3::splat(0.3), c + rad + V3::splat(0.3))
}

/// Slender fist round a pole of radius rp through c along axis; turn: +1 or -1, the way the fingers close.
pub fn grip(cfg: &Cfg, f: &mut Field, wr: V3, axis: V3, c: V3, rp: f64, turn: f64) {
    let ax = axis.unit();
    let u = wr - c;
    let u = (u - ax * u.dot(ax)).unit();
    let vv = ax.cross(u) * turn;
    let r = cfg.pick(0.5, 0.58);
    f.add(limb(&[wr, wr * 0.4 + (c + u * (rp + 0.6)) * 0.6], &[0.95, 1.05], 6), 0.3);
    f.add(Ellipsoid(c + u * (rp + 0.6) + vv * 0.25, v(1.35, 0.8, 0.75), M3([ax, u.cross(ax), u])), 0.3);
    let mut arc = |z: f64, a0: f64, a1: f64, rr: f64, rad: [f64; 6]| {
        let pp = linspace(a0.to_radians(), a1.to_radians(), 6)
            .map(|a| c + ax * z + (u * a.cos() + vv * a.sin()) * rr)
            .collect::<Vec<_>>();
        f.add(limb(&pp, &rad, 3), 0.05);
        for q in [1, 3] {
            f.add(Sphere(pp[q], (rad[q] * 1.14).max(0.3)), 0.05); // knuckles
        }
    };
    for i in 0..4 {
        let z = (1.5 - i as f64) * cfg.pick(0.86, 0.95);
        arc(z, 30.0, [255.0, 270.0, 262.0, 240.0][i], rp + r * 0.75, [r, r * 1.08, r, r, r * 0.94, r * 0.8]);
    }
    arc(1.5 * 0.86 + 0.75, -10.0, -165.0, rp + r * 0.8, [r * 1.1, r * 1.15, r * 1.05, r, r, r * 0.85]);
}

/// Hand closed round a shaft of radius rh along ax; out points from the shaft to the back of the hand; thumb: 1 or -1, the
/// side of it along ax.
pub fn fist(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, out: V3, rh: f64, thumb: f64) {
    let ax = ax.unit();
    let out = (out - ax * out.dot(ax)).unit();
    let t = ax.cross(out);
    f.add(Ellipsoid(c + out * (rh + 0.42), v(0.55, 0.85, 1.0), M3([out, t, ax])), 0.12);
    let r = cfg.pick(0.3, 0.4);
    let end = cfg.pick(0.27, 0.4);
    let round = |z: f64, b: f64, q: f64| c + ax * z + (out * b.cos() + t * b.sin()) * (rh + q);
    for i in 0..if cfg.fdm { 3 } else { 4 } {
        let z = (i as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.5, 0.66);
        let p = [(0.4, 0.5), (1.3, 0.42), (2.3, 0.28), (3.2, 0.24), (3.9, 0.2)].map(|(b, q)| round(z, b, q));
        f.add(limb(&p, &[r, r * 1.08, r, r * 0.95, end], 4), 0.03);
    }
    let p = [(-0.4, 0.45), (-1.4, 0.38), (-2.4, 0.26)].map(|(b, q)| round(0.75 * thumb, b, q));
    f.add(limb(&p, &[r * 1.2, r * 1.15, end], 4), 0.05);
}

/// Conical straw hat, solid: m turns the local frame (z = the hat's point).
pub fn straw_hat(cfg: &Cfg, f: &mut Field, c: V3, m: M3, r: f64, h: f64, k: f64) {
    let fdm = cfg.fdm;
    let hat = move |p: V3| {
        let [x, y, z] = m.inv(p - c).0;
        let (q, a) = (x.hypot(y), y.atan2(x));
        let top = h * (1.0 - (q / r).powf(1.15));
        let g = if fdm { 0.0 } else { 0.07 * (2.0 * PI * q / 0.48).cos() + 0.05 * (22.0 * a).cos() * (q / r).clamp(0.0, 1.0) };
        smax(smax((z - top - g) * 0.8, q - r - 0.06 * (11.0 * a).cos(), 0.12), -z - 0.7, 0.1)
    };
    f.add(Func(hat, c - V3::splat(r + 0.6), c + V3::splat(r + 0.6)), k);
    f.add(Sphere(c + m * v(0.0, 0.0, h), 0.42), 0.12);
}

/// Middle joint of a two-bone limb from a to b, bent toward hint. The bones stretch if b is out of reach.
pub fn ik(a: V3, b: V3, l1: f64, l2: f64, hint: V3) -> V3 {
    let len = (b - a).len();
    let d = (b - a) / len;
    let s = (len / (0.985 * (l1 + l2))).max(1.0);
    let (l1, l2) = (l1 * s, l2 * s);
    let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    a + d * x + (hint - d * hint.dot(d)).unit() * (l1 * l1 - x * x).max(0.0).sqrt()
}

/// Outermost surface point of the field from c along d, raised by lift; c itself if there is none within reach.
pub fn on(f: &Field, c: V3, d: V3, lift: f64, reach: f64) -> V3 {
    let d = d.unit();
    f.surface_point(c, d, reach).unwrap_or(c) + d * lift
}

/// Topmost point of the ground at (x, y), raised by lift.
pub fn lay(f: &Field, x: f64, y: f64, lift: f64, top: f64) -> V3 {
    f.surface_point(v(x, y, -0.5), UP, top).unwrap_or(v(x, y, 0.2)) + UP * lift
}

/// Relief of the base top.
pub fn ground(r: f64, style: Style, seed: u64, h: f64, relief: f64) -> impl Prim {
    let height = heightfield(style, seed);
    let f = move |p: V3| {
        let q = ((r - 0.2 - p[0].hypot(p[1])) / 0.9).clamp(0.0, 1.0);
        (p[2] - (height(p[0], p[1]) * relief + h) * q) * 0.7
    };
    Func(f, v(-r, -r, -0.7), v(r, r, 1.4 + h))
}

/// Feather of the great wings (`tengu._feather`): half width w, half thickness t, face toward nrm; the tip bends toward nrm.
pub struct Feather {
    root: V3,
    m: [V3; 3],
    len: f64,
    w: f64,
    t: f64,
    bend: f64,
    ridge: f64,
    barb: f64,
}

impl Feather {
    /// From root along d. ridge: height of the quill; barb: depth of the slanting grooves (resin only).
    #[allow(clippy::too_many_arguments)]
    pub fn new(cfg: &Cfg, root: V3, d: V3, nrm: V3, len: f64, w: f64, t: f64, bend: f64, ridge: f64, barb: f64) -> Feather {
        let d = d.unit();
        let n = (nrm - d * nrm.dot(d)).unit();
        Feather { root, m: [d, n.cross(d), n], len, w, t, bend, ridge, barb: if cfg.fdm { 0.0 } else { barb } }
    }
}

impl Prim for Feather {
    fn bbox(&self) -> (V3, V3) {
        let (e, n, m) = (self.root + self.m[0] * self.len, self.m[2] * self.bend, V3::splat(self.w + self.t + 0.3));
        let (lo, hi) = (self.root.min(e), self.root.max(e));
        (lo.min(lo + n) - m, hi.max(hi + n) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let [a, b, c] = self.m.map(|e| e.dot(p - self.root));
        let u = (a / self.len).clamp(0.0, 1.0);
        let c = c - self.bend * u * u;
        let w = self.w
            * (0.6 + 0.4 * (PI / 2.0 * (u / 0.45).clamp(0.0, 1.0)).sin())
            * (1.0 - 0.92 * ((u - 0.68) / 0.32).clamp(0.0, 1.0).powi(2)).sqrt();
        let half = self.t + self.ridge * (-(b / 0.17).powi(2)).exp() + self.barb * (2.0 * PI * (a - 1.1 * b.abs()) / 0.75).sin();
        let g = smax(b.abs() - w, (a - self.len).max(-a - 0.2), 0.2);
        smax(g * 0.8, (c.abs() - half) * 0.85, 0.1)
    }
}

/// Bare rocky ground out to radius r (`tengu.py`).
pub fn rocky_ground(r: f64, seed: u64) -> impl Prim {
    let height = heightfield(Style::Rocky, seed);
    let f = move |p: V3| {
        let q = ((r - 0.25 - p[0].hypot(p[1])) / 0.8).clamp(0.0, 1.0);
        (p[2] - 0.05 - height(p[0], p[1]) * q) * 0.8
    };
    Func(f, v(-r, -r, -0.7), v(r, r, 1.0))
}

/// Five-lobed maple leaf, slightly cupped, lying on whatever is below it: n its upper side, ang its turn, r its size.
pub fn maple_leaf(cfg: &Cfg, f: &mut Field, c: V3, n: V3, ang: f64, r: f64) {
    let n = n.unit();
    let u = v(0.0, 1.0, 0.1).cross(n).unit();
    let w = n.cross(u);
    let toward = |deg: f64| u * (deg + ang).to_radians().cos() + w * (deg + ang).to_radians().sin();
    let vein = cfg.pick(0.36, 0.55);
    for (a, l) in [(0.0, 1.0), (52.0, 0.88), (-52.0, 0.88), (108.0, 0.6), (-108.0, 0.6)] {
        let d = toward(a) * (r * l);
        f.add(limb(&[c, c + d * 0.55 + n * 0.05, c + d + n * 0.16], &[vein, vein, cfg.pick(0.29, 0.52)], 3), 0.05);
    }
    f.add(limb(&[c, c + toward(180.0) * (r * 0.8) + n * 0.12], &[0.3, cfg.pick(0.3, 0.52)], 3), 0.03);
}

/// Blend in a field of the same floor plan that may be lower than f.
pub fn merge(f: &mut Field, g: &Field, k: f64) {
    for (a, b) in f.d.chunks_exact_mut(f.n[2]).zip(g.d.chunks_exact(g.n[2])) {
        a.iter_mut().zip(b).for_each(|(a, b)| *a = -smax(-f64::from(*a), -f64::from(*b), k) as f32);
    }
}

pub fn new_field(cfg: &Cfg, diam: f64, top: f64, h: f64) -> Field {
    let r = base_dims(diam).0;
    Field::new(v(-r, -r, -0.7), v(r, r, top), cfg.vox(h))
}

/// Trim to the base, close voids and mesh; the solid still stands at z = 0.
fn trimmed(f: &mut Field, diam: f64) -> Result<Manifold> {
    let (r, _, r_top) = base_dims(diam);
    f.map(|p, d| {
        let rim = r_top - 0.12 + (r - r_top) * ((p[2] - 0.4) / 2.0).clamp(0.0, 1.0);
        smax(d.max(-0.55 - p[2]), p[0].hypot(p[1]) - rim, 0.12)
    });
    f.fill_voids();
    f.to_solid()
}

/// The largest part of the figure on its beveled base. tol: how far the mesh of the figure may be simplified (mm).
pub fn finish(cfg: &Cfg, f: &mut Field, diam: f64, tol: f64) -> Result<Manifold> {
    let mut m = trimmed(f, diam)?;
    if tol > 0.0 {
        m = m.simplify(tol);
    }
    let m = bevel_base(diam, cfg).union(&m.translate(0.0, 0.0, base_dims(diam).1));
    Ok(largest(m).simplify(cfg.vox(0.006)))
}

/// `finish` that simplifies the figure together with its base, within tol mm.
pub fn finish_whole(cfg: &Cfg, f: &mut Field, diam: f64, tol: f64) -> Result<Manifold> {
    let m = trimmed(f, diam)?;
    let m = bevel_base(diam, cfg).union(&m.translate(0.0, 0.0, base_dims(diam).1));
    // simplifying can move the underside by a micron
    Ok(largest(m).simplify(tol).trim_by_plane([0.0, 0.0, 1.0], 0.0))
}
