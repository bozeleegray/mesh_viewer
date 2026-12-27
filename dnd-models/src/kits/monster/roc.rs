//! Plumage and feet of the roc, which the giant axe beak shares: single vanes, shingled rows and gripping toes.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::monster::num::FieldExt;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cone, Field, Op, Prim, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// A vane from the quill p along d (length L, half width w, thickness 2 t), facing n. `bend` curves it along n and
/// `sweep` sideways, both as a fraction of the length reached at the tip; `point` 0 is a round tip, 1 a lance.
pub struct Feather {
    pub p: V3,
    pub f: V3,
    pub nn: V3,
    pub s: V3,
    pub l: f64,
    pub w: f64,
    pub t: f64,
    pub bend: f64,
    pub sweep: f64,
    pub point: f64,
    pub barbs: f64,
}

impl Feather {
    pub fn new(p: V3, d: V3, n: V3, l: f64, w: f64, t: f64, bend: f64, sweep: f64, point: f64, barbs: f64) -> Feather {
        let f = d.unit();
        let nn = (n - f * n.dot(f)).unit();
        let s = f.cross(nn);
        Feather { p, f, nn, s, l, w, t, bend, sweep, point, barbs }
    }
}

impl Prim for Feather {
    fn bbox(&self) -> (V3, V3) {
        let on = |u: f64| self.p + (self.f * u + (self.nn * self.bend + self.s * self.sweep) * (u * u)) * self.l;
        let (lo, hi) =
            linspace(0.0, 1.0, 9).map(on).fold((V3::splat(f64::INFINITY), V3::splat(-f64::INFINITY)), |b, q| (b.0.min(q), b.1.max(q)));
        let e = V3::splat(self.w + self.t + 0.25);
        (lo - e, hi + e)
    }
    fn at(&self, p: V3) -> f64 {
        let (x, y, z) = (p[0] - self.p[0], p[1] - self.p[1], p[2] - self.p[2]);
        let a = x * self.f[0] + y * self.f[1] + z * self.f[2];
        let b = x * self.s[0] + y * self.s[1] + z * self.s[2];
        let c = x * self.nn[0] + y * self.nn[1] + z * self.nn[2];
        let u = (a / self.l).clamp(0.0, 1.0);
        let b = (b - self.sweep * u * u * self.l).abs();
        let c = (c - self.bend * u * u * self.l).abs();
        let m = 0.72 - 0.4 * self.point; // where the vane starts to narrow
        let tip = (1.0 - ((u - m).clamp(0.0, 1.0) / (1.0 - m)).powi(2)).clamp(0.0, 1.0).sqrt();
        let hw = self.w * (0.55 + 0.45 * (u / 0.4).clamp(0.0, 1.0)) * tip.powf(1.0 + 0.8 * self.point);
        let edge = ((b - hw) * 0.8).max((-a).max(a - self.l));
        let mut th = self.t + 0.14 * (-(b / 0.24).powi(2)).exp();
        if self.barbs != 0.0 {
            th = th - self.barbs * (0.5 + 0.5 * (2.0 * PI * (a - 0.9 * b) / 0.62).sin()) * ((b - 0.2) / 0.2).clamp(0.0, 1.0);
        }
        smax(edge, c - th, 0.12)
    }
}

pub fn normal(f: &Field, q: V3) -> V3 {
    f.grad(q, f.h * 1.5).unit()
}

/// Height of the topmost surface in the column at (x, y), below zmax.
pub fn ground(f: &Field, x: f64, y: f64, zmax: f64) -> f64 {
    let i = ((x - f.lo[0]) / f.h).round_ties_even() as usize;
    let j = ((y - f.lo[1]) / f.h).round_ties_even() as usize;
    let top = ((zmax - f.lo[2]) / f.h) as usize;
    let nz = f.n[2];
    match f.d[(i * f.n[1] + j) * nz..][..top.min(nz)].iter().rposition(|&d| d < 0.0) {
        Some(k) => f.lo[2] + f.h * k as f64,
        None => f.lo[2] + 0.7,
    }
}

/// Shingles along a body axis. rows: (u along the axis, count, length, half width, point, lift).
pub fn plumage(cfg: &Cfg, f: &mut Field, axis: &[V3], rows: &[[f64; 6]], seed: u64, t_max: f64) {
    let mut rng = Rng::new(seed);
    let aa = axis;
    let (mut out, t) = (Vec::new(), cfg.pick(0.3, 0.42));
    for (r, [u, n, l, w, point, lift]) in rows.iter().copied().enumerate() {
        let x = u * (aa.len() as f64 - 1.0);
        let i = (x as usize).min(aa.len() - 2);
        let (c, ax) = (aa[i] + (aa[i + 1] - aa[i]) * (x - i as f64), (aa[i + 1] - aa[i]).unit()); // the axis runs head to tail
        let e1 = ax.cross(v(1.0, 0.0, 0.0)).unit();
        let e2 = ax.cross(e1);
        for k in 0..n as usize {
            let a = 2.0 * PI * (k as f64 + 0.5 * (r % 2) as f64 + rng.uniform(-0.12, 0.12)) / n;
            let Some(q) = f.surface_point(c, e1 * a.cos() + e2 * a.sin(), t_max) else {
                continue;
            };
            let nr = normal(f, q);
            let d = (ax - nr * ax.dot(nr)).unit();
            let j = rng.uniform(0.9, 1.12);
            out.push(Feather::new(q - nr * 0.05 - d * l * 0.2, d + nr * lift, nr, l * j, w, t, -0.02, 0.0, point, 0.0));
        }
    }
    for p in &out {
        f.add(p, 0.1);
    }
}

/// Four knuckled toes from the ankle that follow the ground below them, each with a long hooked talon.
pub fn foot(cfg: &Cfg, f: &mut Field, ankle: V3, yaw: f64, reach: f64, zmax: f64) -> Vec<Op> {
    let mut ops = vec![add(Sphere(ankle, 1.25), 0.4)];
    for (deg, l) in [(-38.0, 0.92), (0.0, 1.0), (38.0, 0.92), (180.0, 0.7)] {
        let d = rot(0.0, 0.0, yaw + deg) * v(0.0, -1.0, 0.0);
        let mut pp = vec![ankle];
        for (q, up) in [(0.45, 0.95), (0.8, 0.8), (1.0, 0.55)] {
            let p = ankle + d * reach * l * q;
            let g = ground(f, p[0], p[1], zmax).max(ankle[2] - 3.4);
            pp.push(v(p[0], p[1], (g + up).min(ankle[2] + 0.2)));
        }
        for (i, r) in [0.85, 0.75, 0.7].into_iter().enumerate() {
            ops.push(add(Cone(pp[i], pp[i + 1], r, r * 0.88), 0.2));
            ops.push(add(Sphere(pp[i + 1] + v(0.0, 0.0, 0.1), r * 1.08), 0.15));
        }
        let e = pp[pp.len() - 1];
        let tal =
            spline(&[e - d * 0.2, e + d * 0.95 + v(0.0, 0.0, 0.45), e + d * 1.8 - v(0.0, 0.0, 0.15), e + d * 2.1 - v(0.0, 0.0, 1.15)], 6);
        ops.push(add(Tube::new(&tal, &linspace(0.62, cfg.tip(cfg.pick(0.3, 0.45)), tal.len()).collect::<Vec<_>>(), false), 0.06));
    }
    ops
}
