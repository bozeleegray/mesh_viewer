//! Small parts that many figures share: bones and skulls, Bezier tubes, membranes and feathers' slabs, bands, stone
//! relief. From `detailed/parts.py`, `membrane.py`, `undead.py` (`HardUnion`), `magma_mephit.py` (`crust_fn`), `mummy.py`
//! (`Band`), `bugbear.py` (`_seg_ell`), `canine.py` (`surface_groove`, `paw_frame`) and `swarm_of_bats.py` (`stalagmite`).
use crate::Cfg;
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, basis, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::{Blade, arclen};
use crate::kits::place::{Local, frame};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, rod, sub};
use std::f64::consts::PI;

/// Human skull facing local -Y; c is the center of the cranium (`skull_ops`). `decay`: seed of dissolved pits.
pub fn small_skull(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, roll: f64, s: f64, jaw: bool, decay: Option<u64>) -> Vec<Op> {
    let l = Local::new(c, rot(pitch, roll, yaw), s);
    let mut ops = vec![
        add(l.ell([0.0, 0.2, 0.0], [1.95, 2.3, 2.0]), 0.0),
        add(l.ell([0.0, -1.55, -1.05], [1.35, 1.0, 1.25]), 0.55),
        add(l.ell([0.0, -1.9, 0.25], [1.6, 0.6, 0.55]), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell([sx * 1.35, -1.25, -0.65], [0.6, 0.75, 0.42]), 0.3)); // cheekbones
        ops.push(add(l.ell([sx * 1.85, 0.2, -0.9], [0.35, 0.7, 0.6]), 0.3)); // temporal / ear
    }
    for sx in [-1.0, 1.0] {
        ops.push(sub(l.sphere([sx * 0.72, -2.15, -0.3], 0.62), 0.12)); // orbits
        ops.push(sub(l.sphere([sx * 1.0, 0.6, -1.95], 0.45), 0.2));
    }
    ops.push(sub(l.cone([0.0, -2.55, -0.7], [0.0, -2.55, -1.35], 0.12, 0.32), 0.08)); // nasal cavity
    let (t, tz) = (cfg.r_feature(0.2) / s, cfg.r_feature(0.32) / s);
    for i in 0..8 {
        // upper teeth
        let a = (-58.0 + i as f64 * (116.0 / 7.0)).to_radians();
        ops.push(add(l.ell([0.95 * a.sin(), -1.55 - 0.9 * a.cos(), -2.05], [t, t, tz]), 0.04));
    }
    if jaw {
        ops.push(add(l.ell([0.0, -1.3, -2.6], [1.25, 1.0, 0.45]), 0.2));
    }
    if let Some(seed) = decay {
        let mut rng = Rng::new(seed);
        for _ in 0..7 {
            let (th, ph) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(-0.2, 1.2));
            let q = v(2.0 * th.cos() * ph.cos(), 0.3 + 2.3 * th.sin() * ph.cos(), 2.0 * ph.sin());
            if q[1] >= -0.8 {
                ops.push(sub(l.sphere((q * 1.02).0, rng.uniform(0.35, 0.6)), 0.15));
            }
        }
    }
    ops
}

/// Point at t of the quadratic Bezier curve.
pub fn bez(p0: V3, p1: V3, p2: V3, t: f64) -> V3 {
    p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)
}

/// Hard union of parts as one part, for a chain that is blended into the field once and not joint by joint.
pub struct HardUnion(pub Vec<Box<dyn Prim>>);

impl Prim for HardUnion {
    fn bbox(&self) -> (V3, V3) {
        self.0.iter().map(|p| p.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("no parts")
    }
    fn at(&self, p: V3) -> f64 {
        self.0.iter().map(|q| q.at(p)).fold(f64::INFINITY, f64::min)
    }
}

/// Triangle thickened to t: flat faces, rounded rims.
pub struct Slab(pub [V3; 3], pub f64);

impl Prim for Slab {
    fn bbox(&self) -> (V3, V3) {
        let ([a, b, c], t) = (self.0, V3::splat(self.1));
        (a.min(b).min(c) - t, a.max(b).max(c) + t)
    }
    fn at(&self, p: V3) -> f64 {
        let [a, b, c] = self.0;
        let edges = [(b - a, p - a), (c - b, p - b), (a - c, p - c)];
        let nor = edges[0].0.cross(edges[2].0);
        let sign = |x: f64| if x == 0.0 { 0.0 } else { x.signum() };
        let s: f64 = edges.iter().map(|(e, q)| sign(e.cross(nor).dot(*q))).sum();
        let d2 = if s < 2.0 {
            let near = |(e, q): &(V3, V3)| {
                let r = *e * (e.dot(*q) / e.dot(*e)).clamp(0.0, 1.0) - *q;
                r.dot(r)
            };
            edges.iter().map(near).fold(f64::INFINITY, f64::min)
        } else {
            nor.dot(p - a).powi(2) / nor.dot(nor)
        };
        d2.sqrt() - self.1 / 2.0
    }
}

/// The quadratic Bezier curve as a function of u, 0 to 1.
pub fn bezier(p0: V3, p1: V3, p2: V3) -> impl Fn(f64) -> V3 + Clone + Send + Sync + 'static {
    move |u| bez(p0, p1, p2, u)
}

/// The line through points as a function of its length, 0 to 1 (`polyline`).
pub fn polyline(pts: &[V3]) -> impl Fn(f64) -> V3 + Clone + Send + Sync + 'static {
    let pts = pts.to_vec();
    let mut l = vec![0.0];
    for w in pts.windows(2) {
        l.push(l[l.len() - 1] + (w[1] - w[0]).len());
    }
    let end = l[l.len() - 1];
    l.iter_mut().for_each(|x| *x /= end);
    move |u| V3(std::array::from_fn(|k| interp(u, &l, &pts.iter().map(|p| p[k]).collect::<Vec<_>>())))
}

/// Shape of a panel for `membrane`. `Default` has the default values of `membrane_ops`.
#[derive(Clone, Copy)]
pub struct Panel {
    pub t: f64,
    pub nu: usize,
    pub nv: usize,
    /// Inward depth of the free edge u = 1 at its middle, as a fraction of u.
    pub scallop: f64,
    /// Billow (mm) along the panel normal, oriented toward `hint`.
    pub sag: f64,
    pub hint: V3,
    /// Both edges also meet at u = 1 (a lens-shaped panel such as a propatagium).
    pub closed: bool,
    /// The billow is full at u = 1 / ramp.
    pub ramp: f64,
    pub k: f64,
}

impl Default for Panel {
    fn default() -> Panel {
        Panel { t: 0.6, nu: 4, nv: 4, scallop: 0.0, sag: 0.0, hint: UP, closed: false, ramp: 1.3, k: 0.04 }
    }
}

/// Slabs of the panel between the edge curves a and b (`membrane_ops`).
pub fn membrane(a: impl Fn(f64) -> V3, b: impl Fn(f64) -> V3, o: Panel) -> Vec<Op> {
    let n = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0));
    let n = if n.len() > 1e-9 { n.unit() } else { UP };
    let n = if n.dot(o.hint) < 0.0 { -n } else { n };
    let q: Vec<Vec<V3>> = (0..=o.nu)
        .map(|i| {
            let point = |j: usize| {
                let w = j as f64 / o.nv as f64;
                let u = (1.0 - o.scallop * (PI * w).sin()) * i as f64 / o.nu as f64;
                let prof = if o.closed { (PI * u).sin() } else { (0.5 * PI * (u * o.ramp).min(1.0)).sin() };
                a(u) * (1.0 - w) + b(u) * w + n * (o.sag * (PI * w).sin() * prof)
            };
            (0..=o.nv).map(point).collect()
        })
        .collect();
    sheet(&q, o.t, o.k)
}

/// Slabs `t` thick over a net of points, given as its columns.
pub fn sheet(q: &[Vec<V3>], t: f64, k: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for w in q.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for j in 0..a.len() - 1 {
            for tri in [[a[j], b[j], b[j + 1]], [a[j], b[j + 1], a[j + 1]]] {
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).len() > 1e-4 {
                    ops.push(add(Slab(tri, t), k));
                }
            }
        }
    }
    ops
}

/// Columns (side, toe direction, dorsal) for a paw.
pub fn paw_frame(f: V3, u: V3) -> M3 {
    let (f, u) = (f.unit(), u.unit());
    let u = (u - f * u.dot(f)).unit();
    M3([f.cross(u), f, u])
}

/// Groove along the surface: points met from o along directions swept from d0 to d1, joined by cones of radius r whose
/// axis lies `depth` below the surface (`surface_groove`).
pub fn surface_groove(f: &mut Field, o: V3, d0: V3, d1: V3, r: f64, k: f64, n: usize, depth: f64) {
    let (d0, d1) = (d0.unit(), d1.unit());
    let point = |t: f64| {
        let d = (d0 * (1.0 - t) + d1 * t).unit();
        f.surface_point(o, d, 40.0).map(|p| p - d * depth)
    };
    let pts: Vec<V3> = linspace(0.0, 1.0, n).filter_map(point).collect();
    pts.windows(2).for_each(|w| f.sub(Cone(w[0], w[1], r, r), k));
}

/// Slab of an elliptic cylinder: center c, unit axis n, half height hh, radii (a, b) toward `side` and across it, with
/// a small rounding of its edges (`Band`).
pub struct Band {
    c: V3,
    m: M3,
    a: f64,
    b: f64,
    hh: f64,
    round: f64,
}

impl Band {
    pub fn new(c: V3, n: V3, a: f64, b: f64, hh: f64, side: Option<V3>) -> Band {
        let n = n.unit();
        let s = side.unwrap_or_else(|| frame(n, UP).0[0]);
        let u = (s - n * s.dot(n)).unit();
        Band { c, m: M3([u, n.cross(u), n]), a, b, hh, round: 0.06 }
    }
    pub fn rounded(self, round: f64) -> Band {
        Band { round, ..self }
    }
}

impl Prim for Band {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.a.max(self.b).max(self.hh) + 0.2);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.c);
        let wide = ((q[0] / self.a).hypot(q[1] / self.b) - 1.0) * self.a.min(self.b) + self.round;
        let high = q[2].abs() - self.hh + self.round;
        wide.max(0.0).hypot(high.max(0.0)) + wide.max(high).min(0.0) - self.round
    }
}

/// Radius of a `stalagmite` of height hh at the height z.
pub fn stone_r(z: f64, hh: f64) -> f64 {
    0.75 + 2.0 * (1.0 - z / hh).clamp(0.0, 1.0).powf(0.8) + 2.2 * (-z.max(0.0) / 1.3).exp()
}

/// Flowstone column of height hh on the ground h: rounded tiers, each lipping over the next, cut by drip flutes.
pub fn stalagmite(x: f64, y: f64, h: f64, hh: f64, s: f64, seed: u64) -> impl Prim {
    let nz = Noise3::new(1.6, seed);
    let lean = if s == 1.0 { 1.0 } else { 0.0 };
    let tier = 2.5 * (0.6 + 0.4 * s);
    let at = move |p: V3| {
        let z = p[2] - h;
        let ax = x + lean * 0.35 * (z * 0.3).sin();
        let ay = y + lean * (0.4 * (z * 0.22 + 0.6).sin() - 0.2);
        let (dx, dy) = (p[0] - ax, p[1] - ay);
        let (rho, th) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
        let n = nz.at(p);
        let ph = modulo((z + 0.45 * n + 0.35 * (3.0 * th + seed as f64).sin()) / tier, 1.0);
        let lip = if ph < 0.22 { ph / 0.22 } else { (1.0 - ph) / 0.78 }; // swells down each tier, then tucks under
        let lip = (0.5 * PI * lip.clamp(0.0, 1.0)).sin();
        let flute = (5.5 * th + 1.2 * n + 0.8 * (z * 0.5).sin()).sin().abs();
        let r = s * stone_r(z, hh) + s * 0.42 * lip * ((hh - z) / 3.0).clamp(0.2, 1.0) + 0.24 * s * flute + 0.12 * n;
        let top = z - hh;
        0.7 * (if top > 0.0 { rho.hypot(top) - r } else { rho - r })
    };
    let m = 6.5 * s;
    Func(at, v(x - m, y - m, h - 0.7), v(x + m, y + m, h + hh + 1.6))
}

/// Trim the field to its base: nothing below 0.6 mm under the top; the foot within the top face, what is higher within
/// the outline of the base.
pub fn trim(f: &mut Field, diam: f64) {
    let (r, h, r_top) = base_dims(diam);
    f.map(|p, d| {
        let q = p[0].hypot(p[1]);
        let d = d.max(h - 0.6 - p[2]).max(q - (r - 0.05));
        if p[2] < h + 0.4 { d.max(q - (r_top - 0.2)) } else { d }
    });
}

/// Round tube along the spline through pts, n points per span, its radius interpolated between rs over the whole length.
pub fn tapered(pts: &[V3], rs: &[f64], n: usize) -> Tube {
    let q = spline(pts, n);
    let at: Vec<f64> = linspace(0.0, 1.0, rs.len()).collect();
    Tube::new(&q, &linspace(0.0, 1.0, q.len()).map(|t| interp(t, &at, rs)).collect::<Vec<_>>(), true)
}

/// Scimitar gripped at c, its blade along `ax`, bending away from the edge side n x ax (n: normal of its flat faces).
pub fn scimitar(cfg: &Cfg, c: V3, ax: V3, flat: V3, length: f64, s: f64) -> Vec<Op> {
    let ax = ax.unit();
    let n = (flat - ax * flat.dot(ax)).unit();
    let e = n.cross(ax);
    let (rh, t, rq) = (cfg.r_haft(0.45), cfg.pick(0.68, 1.15), cfg.r_feature(0.34) * s);
    let g = c + ax * 1.15 * s;
    let pts: Vec<V3> = linspace(0.0, 1.0, 10).map(|u| g + ax * length * u * s - e * 1.3 * u * u * s).collect();
    let width = |u: f64| (0.45 + 0.25 * (PI * (u / 0.8).min(1.0) * 0.85).sin()) * (1.0 - u.powi(6));
    let hw: Vec<f64> = linspace(0.0, 1.0, 10).map(|u| width(u).max(cfg.pick(0.34, 0.55)) * s).collect();
    let mut ops = vec![add(Cone(c - ax * 1.1 * s, g, rh * 0.95, rh), 0.0), add(Blade::new(&pts, &hw, t, n), 0.05)];
    let guard = [g + e * 1.3 * s - ax * 0.35 * s, g + e * 0.6 * s, g - e * 0.6 * s, g - e * 1.2 * s - ax * 0.4 * s];
    ops.extend(guard.windows(2).map(|q| add(Cone(q[0], q[1], rq, rq), 0.06)));
    ops.push(add(Ellipsoid(c - ax * 1.25 * s, v(0.48, 0.48, 0.62) * s, basis(ax, e)), 0.08)); // pommel
    for sg in [-1.0, 1.0] {
        // a line along the back
        let o = n * sg * (0.5 * t - 0.05);
        ops.push(add(Cone(pts[1] + o - e * 0.1 * s, pts[6] + o - e * 0.15 * s, 0.08 * s, 0.08 * s), 0.04));
    }
    ops
}

/// A flat-ended frustum from a (radius ra) to b (radius rb); `Cone` has round ends.
pub struct Drum {
    a: V3,
    n: V3,
    len: f64,
    ra: f64,
    rb: f64,
    lo: V3,
    hi: V3,
}

impl Drum {
    pub fn new(a: V3, b: V3, ra: f64, rb: f64) -> Drum {
        let (lo, hi) = Cone(a, b, ra, rb).bbox();
        Drum { a, n: (b - a).unit(), len: (b - a).len(), ra, rb, lo, hi }
    }
}

impl Prim for Drum {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.a;
        let t = q.dot(self.n);
        let radial = (q.dot(q) - t * t).max(0.0).sqrt();
        let dr = radial - (self.ra + (self.rb - self.ra) * (t / self.len).clamp(0.0, 1.0));
        let dz = (t - 0.5 * self.len).abs() - 0.5 * self.len;
        dr.max(dz).min(0.0) + dr.max(0.0).hypot(dz.max(0.0))
    }
}

/// Two-strand twisted rope of thickness r along a line (`rope_ops` of `biped.py`).
pub fn rope(pts: &[V3], r: f64) -> Vec<Op> {
    let l = arclen(pts);
    let total = l[l.len() - 1];
    let n = ((total / (r * 0.55)) as usize).max(4);
    let mut ops = Vec::new();
    for i in 0..=n {
        let t = total * i as f64 / n as f64;
        let j = (l.partition_point(|x| *x <= t) - 1).min(pts.len() - 2);
        let d = pts[j + 1] - pts[j];
        let q = pts[j] + d * ((t - l[j]) / d.len().max(1e-9));
        let m = frame(d, UP);
        let a = 2.0 * PI * t / (6.4 * r);
        for s in [0.0, PI] {
            ops.push(add(Sphere(q + m * v((a + s).cos(), (a + s).sin(), 0.0) * (0.62 * r), r * 0.78), 0.05));
        }
    }
    ops
}

/// Arming sword from its blade tip along direction (toward the pommel).
/// Blade with a fuller on both faces, cross-guard with knobbed ends, wrapped grip, wheel pommel.
pub fn sword_ops(cfg: &Cfg, tip: V3, direction: V3, blade_len: f64, spin: f64) -> Vec<Op> {
    let (u, vv, w) = crate::geom::frame(direction, UP);
    let r = M3([u, vv, w]) * rot(0.0, 0.0, spin);
    let l = crate::sdf::Local { c: tip, r, s: 1.0 };
    let tt = (cfg.min_feature() / 2.0 + 0.2).max(0.5); // half thickness of the blade
    let mut ops = Vec::new();
    ops.push(add(l.cuboid(v(0.0, 0.0, blade_len / 2.0), v(0.95, tt, blade_len / 2.0), 0.25, M3::ID), 0.0));
    // rounded point
    ops.push(add(l.cone(v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.2), 0.3, 0.9), 0.3));
    // fuller grooves
    for s in [-1.0, 1.0] {
        ops.push(sub(l.cone(v(0.0, s * (tt + 0.13), 1.6), v(0.0, s * (tt + 0.13), blade_len - 0.6), 0.25, 0.25), 0.05));
    }
    let g = blade_len;
    ops.push(add(l.cuboid(v(0.0, 0.0, g + 0.35), v(2.5, 0.42, 0.35), 0.15, M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 2.55, 0.0, g + 0.45), 0.5), 0.15));
    }
    let (grip0, grip1) = (g + 0.7, g + 3.7);
    let rg = cfg.r_haft(0.45);
    ops.push(add(l.cone(v(0.0, 0.0, grip0), v(0.0, 0.0, grip1), rg, rg * 0.95), 0.0));
    let n = 90; // leather wrap: continuous helical cord, 0.15-0.2 mm relief
    for i in 0..n {
        let t = i as f64 / (n - 1) as f64;
        let a = t * 2.0 * PI * 6.0;
        ops.push(add(l.sphere(v(rg * a.cos(), rg * a.sin(), grip0 + 0.15 + t * 2.7), 0.19), 0.06));
    }
    ops.push(add(l.ball(v(0.0, 0.0, grip1 + 0.75), v(0.95, 0.55, 0.95)), 0.2));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(0.0, s * 0.45, grip1 + 0.75), 0.4), 0.1));
    }
    ops
}

/// Long bone with double-knob ends.
pub fn bone_ops(cfg: &Cfg, a: V3, b: V3, r: f64, knob: f64) -> Vec<Op> {
    let d = (b - a) / (b - a).len();
    let (u, _, _) = crate::geom::frame(d, UP);
    let r = cfg.r_haft(r);
    let mut ops = vec![add(Cone(a, b, r, r * 0.9), 0.0)];
    for (end, sgn) in [(a, 1.0), (b, -1.0)] {
        for s in [-1.0, 1.0] {
            ops.push(add(rod(end + d * sgn * 0.4, end + u * s * knob * 0.55, knob * 0.62), 0.3));
        }
    }
    ops
}

/// Tapered tube along a quadratic Bezier curve.
pub fn bezier_tube_ops(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64) -> Vec<Op> {
    let at = |t: f64| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
    let r = |t: f64| r0 + (r1 - r0) * t;
    let ts: Vec<f64> = linspace(0.0, 1.0, n).collect();
    ts.windows(2).map(|w| add(Cone(at(w[0]), at(w[1]), r(w[0]), r(w[1])), k)).collect()
}

/// Broken block: flat faces at the ellipsoid (c, half axes), a level top, tilted beds that weather in and out
/// (`wulver.Rock`).
pub struct Boulder {
    c: V3,
    half: V3,
    top: f64,
    faces: Vec<(V3, f64)>,
    beds: Noise3,
    grain: Noise3,
}

impl Boulder {
    pub fn new(c: V3, half: V3, top: f64, seed: u64) -> Boulder {
        Boulder::faceted(c, half, top, seed, 13)
    }
    /// With n faces round it.
    pub fn faceted(c: V3, half: V3, top: f64, seed: u64, n: usize) -> Boulder {
        let mut rng = Rng::new(seed);
        let faces: Vec<V3> = (0..n)
            .map(|i| {
                let a = 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
                v(a.cos(), a.sin(), rng.uniform(-0.05, 0.5)).unit()
            })
            .collect();
        let faces =
            faces.into_iter().map(|n| (n, v(n[0] * half[0], n[1] * half[1], n[2] * half[2]).len() * rng.uniform(0.82, 1.0)));
        let faces = faces.collect();
        Boulder { c, half, top, faces, beds: Noise3::new(1.5, seed + 1), grain: Noise3::new(0.5, seed + 2) }
    }
}

impl Prim for Boulder {
    fn bbox(&self) -> (V3, V3) {
        let e = self.half * 1.15;
        (self.c - e, v(self.c[0] + e[0], self.c[1] + e[1], self.top + 0.3))
    }
    fn pad(&self) -> f64 {
        0.4
    }
    fn at(&self, p: V3) -> f64 {
        let d = self.faces.iter().fold(-9.0, |d: f64, (n, o)| d.max((p - self.c).dot(*n) - o));
        let big = self.beds.at(p);
        let t = (p[2] + 0.16 * p[0] - 0.1 * p[1] + 0.3 * big) / 1.15;
        let t = t - t.floor();
        let bed = 0.27 * smoothstep(0.0, 0.3, t) * (1.0 - 0.5 * smoothstep(0.55, 1.0, t)); // undercut joint, then a rounded face
        let cap = smoothstep(self.top - 1.3, self.top - 0.7, p[2]); // no joint so near the top that it leaves a thin slab
        let d = d + 0.16 - bed * (1.0 - cap) - 0.2 * cap;
        d.max(p[2] - self.top - 0.1 * big) + 0.1 * big + 0.05 * self.grain.at(p)
    }
}

/// Tapered sleeve from a to b with folds that wind round it, deepest toward b (`bean_nighe.Sleeve`).
pub struct TwistSleeve {
    a: V3,
    b: V3,
    ra: f64,
    rb: f64,
    amp: f64,
    pitch: f64,
    ph: f64,
    axes: [V3; 3],
}

impl TwistSleeve {
    pub fn new(a: V3, b: V3, ra: f64, rb: f64, amp: f64, pitch: f64, ph: f64) -> TwistSleeve {
        TwistSleeve { a, b, ra, rb, amp, pitch, ph, axes: crate::geom::frame(b - a, UP).into() }
    }
}

impl Prim for TwistSleeve {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.ra.max(self.rb) + self.amp);
        (self.a.min(self.b) - m, self.a.max(self.b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let l = (self.b - self.a).len();
        let [x, y, z] = self.axes.map(|q| (p - self.a).dot(q));
        let t = (z / l).clamp(0.0, 1.0);
        let g = y.atan2(x);
        let wave = (2.0 * PI * z / self.pitch + 1.7 * (g + self.ph).sin() + 0.6 * (2.0 * g + z).sin()).sin();
        let fold = smoothstep(0.0, 0.3, z / l) * smoothstep(1.0, 0.75, z / l) * wave;
        let depth = self.amp * (0.35 + 0.65 * t) * fold * (0.65 + 0.35 * (g * 2.0 + self.ph + 2.0 * z).sin());
        0.8 * (v(x, y, z - t * l).len() - (self.ra + (self.rb - self.ra) * t + depth))
    }
}

/// Convex hull of a few points, grown by r, for folded paper.
pub fn hull(pts: &[V3], r: f64) -> impl Prim + 'static {
    let round = |x: f64| (x * 1e6).round_ties_even() / 1e6;
    let mut faces = Vec::new();
    for (i, &a) in pts.iter().enumerate() {
        for (j, &b) in pts.iter().enumerate().skip(i + 1) {
            for &c in &pts[j + 1..] {
                let n = (b - a).cross(c - a);
                if n.len() < 1e-9 {
                    continue;
                }
                for n in [n.unit(), -n.unit()] {
                    if pts.iter().all(|p| (*p - a).dot(n) < 1e-9) {
                        faces.push((v(round(n[0]), round(n[1]), round(n[2])), round(-n.dot(a))));
                    }
                }
            }
        }
    }
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), p| (a.min(*p), b.max(*p)));
    let at = move |p: V3| faces.iter().map(|(n, e)| p.dot(*n) + e).fold(f64::NEG_INFINITY, f64::max) - r;
    Func(at, lo - V3::splat(r), hi + V3::splat(r))
}

/// Floor of worn planks with nail heads, top about 0.4 mm above z = 0, out to radius rt.
pub fn plank_floor(seed: u64, rt: f64) -> impl Prim {
    let (n1, n2) = (Noise2::new(2.6, seed), Noise2::new(0.5, seed + 1));
    let mut rng = Rng::new(seed);
    let w = 3.1;
    let off = rng.uniforms(-0.05, 0.07, 32);
    let cut = rng.uniforms(-6.0, 6.0, 32);
    let (sn, cs) = 14f64.to_radians().sin_cos();
    let height = move |x: f64, y: f64| {
        let (u, along) = (x * cs + y * sn, -x * sn + y * cs);
        let j = (u / w + 0.4).floor();
        let across = (u / w + 0.4 - j - 0.5) * w;
        let c = cut[(j + 12.0) as usize];
        let edge = (w / 2.0 - across.abs()).min((along - c).abs());
        let grain = ((u + 0.35 * n1.at(x * 0.6, y * 0.6)) * 9.0 + 1.2 * n1.at(x + 9.0, y)).sin();
        let mut t = 0.4 + off[(j + 12.0) as usize] + 0.045 * grain + 0.03 * n2.at(x, y) - 0.34 * (-(edge / 0.16).powi(2)).exp();
        for sv in [-0.45, 0.45] {
            for su in [-0.8, 0.8] {
                t += 0.14 * ((0.3 - (along - c + sv).hypot(across - su)) / 0.08).clamp(0.0, 1.0);
            }
        }
        t * ((rt - x.hypot(y)) / 0.5).clamp(0.0, 1.0).sqrt()
    };
    let floor = move |p: V3| (p[2] - height(p[0], p[1])).max(-0.6 - p[2]).max(p[0].hypot(p[1]) - rt) * 0.8;
    Func(floor, v(-rt, -rt, -0.7), v(rt, rt, 1.2))
}
