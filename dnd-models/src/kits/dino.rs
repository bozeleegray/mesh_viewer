//! Parts of the dinosaurs (`triceratops.py`): pillar legs, scaly hide, and the ground they stand on.
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, tube_chunks};
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::num::Cells;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim};
use crate::Cfg;
use std::f64::consts::PI;

/// Points `a` mm apart over the grid of the field, each moved by up to `jit` of that: the centers of scales.
pub fn lattice(f: &Field, a: f64, jit: f64, rng: &mut Rng) -> Cells {
    let g = [0, 1, 2].map(|k| arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] as f64 + a, a).collect::<Vec<_>>());
    let mut pts = Vec::with_capacity(g[0].len() * g[1].len() * g[2].len());
    for &x in &g[0] {
        for &y in &g[1] {
            for &z in &g[2] {
                pts.push(v(x, y, z) + V3([0; 3].map(|_| rng.uniform(-jit, jit) * a)));
            }
        }
    }
    Cells::new(&pts, a)
}

/// Height of the scales at p, up to `amp`: domes on the cells around the points, with a groove of width `w` between them.
pub fn scale(cells: &Cells, p: V3, amp: f64, w: f64) -> f64 {
    let [d0, d1] = cells.nearest::<2>(p);
    let gap = ((d1.1 - d0.1) / w).clamp(0.0, 1.0);
    amp * (gap * (2.0 - gap))
}

/// Pillar leg through joints J with radii r; belly: muscle mass at the top; toes: nail angles (degrees).
pub fn leg(jt: &[V3], r: &[f64], toe: f64, belly: impl Prim + 'static, toes: &[f64]) -> (Vec<Op>, Vec<Op>) {
    let jt = jt.iter().copied().map(|p| p).collect::<Vec<_>>();
    let mut mm = vec![add(belly, 1.6)];
    for i in 0..jt.len() - 1 {
        mm.push(add(Cone(jt[i], jt[i + 1], r[i], r[i + 1]), 0.9));
    }
    let f = jt[jt.len() - 1];
    mm.push(add(Ellipsoid(f + v(0.0, 0.0, -0.1), v(r[r.len() - 1] * 1.22, r[r.len() - 1] * 1.22, 1.25), M3::ID), 0.6));
    let mut hh = Vec::new();
    for t in toes.iter().copied() {
        let t = (t + toe).to_radians();
        let d = v(t.sin(), -t.cos(), 0.0);
        let (u, vv, w) = frame(d, UP);
        hh.push(add(Ellipsoid(f + d * r[r.len() - 1] * 1.12 + v(0.0, 0.0, -0.35), v(0.72, 0.62, 0.85), M3([u, vv, w])), 0.15));
    }
    (mm, hh)
}

/// Rosette of arching fronds with paired leaflets.
pub fn fern(cfg: &Cfg, c: [f64; 2], hh: f64, n: usize, ln: f64, yaw: f64, rng: &mut Rng) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(v(c[0], c[1], hh + 0.2), v(1.1, 1.1, 0.8), M3::ID), 0.2)];
    let lo = cfg.pick(0.33, 0.52);
    for i in 0..n {
        let t = yaw + i as f64 * 2.0 * PI / n as f64 + rng.uniform(-0.2, 0.2);
        let (o, s) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let k = ln * rng.uniform(0.85, 1.1);
        let b = v(c[0], c[1], hh + 0.4);
        let ww = catmull(
            &[
                b,
                b + o * 0.3 * k + v(0.0, 0.0, 0.62 * k),
                b + o * 0.72 * k + v(0.0, 0.0, 0.72 * k),
                b + o * k + v(0.0, 0.0, 0.42 * k),
            ],
            5,
        );
        for q in tube_chunks(&ww, &linspace(0.5, lo, ww.len()).collect::<Vec<_>>(), 15, true) {
            ops.push(add(q, 0.08));
        }
        for j in (4..ww.len() - 1).step_by(cfg.choose(2, 3)) {
            let w = 1.45 * (1.0 - 0.6 * (j as f64 - 4.0) / (ww.len() as f64 - 5.0));
            let tg = (ww[j + 1] - ww[j]).unit();
            for sg in [-1.0, 1.0] {
                ops.push(add(Cone(ww[j], ww[j] + (s * sg + tg * 0.55) * w - v(0.0, 0.0, 0.2), lo + 0.1, lo), 0.12));
            }
        }
    }
    ops
}

/// Fallen trunk with furrowed bark, broken ends and a branch stub.
pub fn log(a: V3, b: V3, r: f64, seed: u64) -> Vec<Op> {
    let (a, b) = (a, b);
    let (u, vv, w) = frame(b - a, UP);
    let nz = Noise3::new(1.8, seed);
    let bark = move |at: V3| {
        let (dx, dy, dz) = (at[0] - a[0], at[1] - a[1], at[2] - a[2]);
        let [p, q, s] = [u, vv, w].map(|k| dx * k[0] + dy * k[1] + dz * k[2]);
        let t = q.atan2(p);
        0.26 * (5.0 * t + 1.6 * nz.at(v(0.5 * at[0], 0.5 * at[1], 0.5 * at[2])) + 0.35 * s).sin().abs().powf(0.6) - 0.1
            + 0.12 * nz.at(at)
    };
    let mut ops = vec![add(Displace(Cone(a, b, r, r * 0.88), bark, 0.4), 0.2)];
    for [p, d] in [[a, -w], [b, w]] {
        // hollow, ragged ends
        ops.push(sub(Ellipsoid(p + d * r * 1.1, v(r * 0.62, r * 0.62, r * 0.75), M3([u, vv, w])), 0.2));
    }
    let m = a + (b - a) * 0.22;
    ops.push(add(Cone(m, m + v(-0.5, -0.45, 0.8).unit() * (r + 1.9), 0.95, 0.65), 0.3));
    ops
}

/// Low, uneven patch of mud along the line a-b, deep enough to take the tracks.
pub fn mud(a: [f64; 2], b: [f64; 2], r: f64, hh: f64) -> Vec<Op> {
    let nz = Noise3::new(2.6, 23);
    let fn_ = move |p: V3| {
        let t = (((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1]))
            / ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)))
        .clamp(0.0, 1.0);
        let q = (p[0] - a[0] - t * (b[0] - a[0])).hypot(p[1] - a[1] - t * (b[1] - a[1])) + 1.3 * nz.at(v(p[0], p[1], 0.0 * p[0]));
        let top = 0.95 * ((r - q) / 2.2).clamp(0.0, 1.0).powf(0.7) + 0.07 * nz.at(v(2.5 * p[0], 2.5 * p[1], 0.0 * p[0]));
        (p[2] - hh - top) * 0.8
    };
    let (lo, hi) = ([0, 1].map(|i| a[i].min(b[i]) - r - 1.4), [0, 1].map(|i| a[i].max(b[i]) + r + 1.4));
    vec![add(Func(fn_, v(lo[0], lo[1], hh - 0.7), v(hi[0], hi[1], hh + 1.1)), 0.15)]
}

/// Three-toed footprint pressed into the mud.
pub fn track(c: [f64; 2], yaw: f64, hh: f64) -> Vec<Op> {
    let rz = rot(0.0, 0.0, yaw);
    let c = v(c[0], c[1], hh + 0.8);
    let mut ops = vec![sub(Ellipsoid(c + rz * v(0.0, 0.8, 0.35), v(0.85, 0.95, 0.75), M3::ID), 0.15)];
    for t in [-34.0_f64, 0.0, 34.0] {
        let d = rz * v(t.to_radians().sin(), -t.to_radians().cos(), 0.0);
        ops.push(sub(
            Cone(c + d * 0.2 + v(0.0, 0.0, 0.3), c + d * (if t == 0.0 { 2.7 } else { 2.3 }) + v(0.0, 0.0, 0.35), 0.7, 0.42),
            0.12,
        ));
    }
    ops
}

/// Swept wing from root to tip: a thick leading edge, a thin trailing one, five rows of finger bones.
pub struct Flipper {
    root: V3,
    len: f64,
    /// Along the wing, across it (leading to trailing) and up.
    axes: M3,
    w: f64,
    droop: f64,
    sweep: f64,
    edge: f64,
    bbox: (V3, V3),
}

impl Flipper {
    /// line: root and tip; w: width at the root; droop and sweep of the tip.
    pub fn new(cfg: &Cfg, line: [V3; 2], chord: V3, normal: V3, w: f64, droop: f64, sweep: f64) -> Flipper {
        let [root, tip] = line;
        let len = (tip - root).len();
        let e = (tip - root) / len;
        let n = (normal - e * normal.dot(e)).unit();
        let c = n.cross(e);
        let c = if c.dot(chord) < 0.0 { -c } else { c };
        let q = V3::splat(w * 1.5 + sweep + droop + 1.2);
        Flipper {
            root,
            len,
            axes: M3([e, c, n]),
            w,
            droop,
            sweep,
            edge: cfg.pick(0.36, 0.52),
            bbox: (root.min(tip) - q, root.max(tip) + q),
        }
    }
    fn half(&self, t: f64) -> f64 {
        self.w * (0.6 + 1.9 * t * (1.0 - t)) * (1.0 - t.powi(4)).clamp(0.02, 1.0).sqrt()
    }
    /// Point at t along the length and y (-1 leading .. 1 trailing) across, z above it.
    pub fn p(&self, t: f64, y: f64, z: f64) -> V3 {
        self.root + self.axes * v(t * self.len, y * self.half(t) + self.sweep * t * t, z - self.droop * t * t)
    }
}

impl Prim for Flipper {
    fn bbox(&self) -> (V3, V3) {
        self.bbox
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.axes.inv(p - self.root);
        let t = (x / self.len).clamp(0.0, 1.0);
        let half = self.half(t);
        let (y, z) = (y - self.sweep * t * t, z + self.droop * t * t);
        let u = (y / half).clamp(-1.3, 1.3);
        let a = u.abs();
        let foil = (1.0 - a.powf(2.2)).clamp(0.0, 1.0) * (0.62 - 0.3 * u) * (1.55 - 0.75 * t)
            + 1.5 * (1.0 - t).powi(3) * (1.0 - a * a).clamp(0.0, 1.0);
        let bones = if a < 1.0 {
            let k = ((t - 0.2) / 0.15).clamp(0.0, 1.0) * ((0.96 - t) / 0.12).clamp(0.0, 1.0);
            let row = ((u + 0.05) * PI * 2.5).cos().clamp(0.0, 1.0).powf(1.5);
            0.4 * k * row * (0.55 + 0.45 * (x * 1.55 + 0.8 * (u * 2.5).round_ties_even()).cos().abs())
        } else {
            0.0
        };
        let ragged = 0.2 * (2.9 * x).sin() * (1.3 * x + 1.0).sin() * (u * 2.0).clamp(0.0, 1.0);
        let plan = (y.abs() - half + ragged).max((x - self.len).max(-x - 1.5));
        smax(z.abs() - self.edge - foil - bones, plan, 0.4) * 0.68
    }
}
