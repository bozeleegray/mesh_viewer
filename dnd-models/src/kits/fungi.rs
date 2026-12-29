//! Parts of the giant fungi: caps with gills, toadstools, torn veils and bracket fungi (`shrieker.py`, `myconid_*.py`).
use crate::geom::{frame, linspace, modulo, v, M3, UP, V3};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::{PI, TAU};

/// f(u, v, w) in the frame m about c, valid within r of c.
pub fn local(c: V3, m: M3, r: f64, f: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim {
    Func(move |p| f(m.inv(p - c)), c - V3::splat(r), c + V3::splat(r))
}

/// Cap outline: relative radius at azimuth a, irregular with one deep lobe.
fn rim(a: f64) -> f64 {
    1.0 + 0.035 * (2.0 * a + 0.6).sin() + 0.03 * (5.0 * a + 1.9).sin() + 0.018 * (9.0 * a).sin()
}

/// Cap flesh: the upper part of an ellipsoid (radius rc, height hc), hollowed below into a shallow cone zu
/// deep at the rim, which leaves an inrolled lip round the edge.
pub fn shell(rc: f64, hc: f64, zu: f64, wob: f64) -> impl Fn(V3) -> f64 {
    move |V3([u, vs, w])| {
        let a = vs.atan2(u);
        let r = u.hypot(vs) / rim(a);
        // the rim rises and falls
        let w = w - wob * (r / rc).powi(2) * (3.0 * a + 0.8).sin();
        let k0 = (r / rc).hypot(w / hc);
        let k1 = (r / rc.powi(2)).hypot(w / hc.powi(2)) + 1e-6;
        let dome = k0 * (k0 - 1.0) / k1;
        let lip = (r - rc + 0.55).hypot(w + 0.1) - 0.75;
        let under = (zu * (1.0 - r / rc).clamp(0.0, 1.0) - w) * 0.95;
        smin(smax(dome, under, 0.25), lip, 0.4) * 0.92
    }
}

/// Radial gills hanging from the hollow, every other one short, their lower edges level with the lip.
pub fn gills(rc: f64, zu: f64, n: f64, w0: f64) -> impl Fn(V3) -> f64 {
    move |V3([u, vs, w])| {
        let a = vs.atan2(u);
        let r = u.hypot(vs) / rim(a);
        let w = w - 0.45 * (r / rc).powi(2) * (3.0 * a + 0.8).sin();
        let blade = |off: f64, r_in: f64| {
            let t = modulo(a + off + PI / n, TAU / n) - PI / n;
            (t.abs() * r - w0 / 2.0).max(r_in - r).max(r - rc + 0.6)
        };
        let d = blade(0.0, 0.0).min(blade(PI / n, 0.62 * rc));
        // bellied lower edge
        let low = -0.12 - 0.5 * ((r / rc).clamp(0.0, 1.0) * PI).sin() - w;
        d.max(low).max(w - zu * (1.0 - r / rc).clamp(0.0, 1.0) - 0.5) * 0.9
    }
}

/// A lesser toadstool: a bent stem swollen at the foot and a domed cap with a nipple, flat beneath.
pub fn toadstool(cfg: &Cfg, x: f64, y: f64, h: f64, hh: f64, rc: f64, lean: (f64, f64)) -> Vec<Op> {
    let q = v(x, y, h - 0.2);
    let d = v(lean.0, lean.1, 0.0);
    let st = cfg.r_haft(rc * 0.36);
    let top = q + d * 0.6 + v(0.0, 0.0, hh);
    let axis = (d * 0.5 + UP).unit();
    let stem = [q, q + d * 0.45 + v(0.0, 0.0, hh * 0.35), q + d * 0.7 + v(0.0, 0.0, hh * 0.7), top];
    let (a, b, c) = frame(axis, UP);
    let cap = move |V3([u, vs, w])| {
        let r = f64::hypot(u, vs);
        let k0 = (r / rc).hypot(w / (rc * 0.85));
        let k1 = (r / rc.powi(2)).hypot(w / (rc * 0.85).powi(2)) + 1e-6;
        smax(k0 * (k0 - 1.0) / k1, -0.12 * rc - w, 0.2)
    };
    vec![
        add(Tube::new(&stem, &[st * 1.5, st * 1.1, st, st], false), 0.2),
        add(local(top, M3([a, b, c]), rc * 1.1, cap), 0.1),
        add(Sphere(top + axis * rc * 0.78, rc * 0.24), 0.25),
    ]
}

/// f scaled up s times about the local origin.
pub fn scaled(f: impl Fn(V3) -> f64 + Send + Sync + 'static, s: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    move |p| f(p / s) * s
}

/// Torn skirt hung round the vertical axis through c: radius r0 at the top, r0 + flare at the hem, drop long.
/// front > 0 shortens it by that fraction at the front.
pub fn veil(c: V3, r0: f64, flare: f64, drop: f64, th: f64, seed: u64, front: f64) -> impl Prim + 'static {
    let p = Rng::new(seed).uniforms(0.0, 6.28, 4);
    let ext = r0 + flare + 1.6;
    let f = move |at: V3| {
        let [dx, dy, z] = (at - c).0;
        let (a, r) = (dx.atan2(dy), dx.hypot(dy));
        let t = (-z / drop).clamp(0.0, 1.0);
        let shell = (r - (r0 + flare * t.powf(1.3) + 0.4 * t * (13.0 * a + p[0]).sin())).abs() * 0.75 - th / 2.0;
        let ln = drop * (0.8 + 0.09 * (4.0 * a + p[1]).sin() + 0.08 * (9.0 * a + p[2]).sin() + 0.05 * (17.0 * a + p[3]).sin());
        let ln = ln * (1.0 - front * (1.0 - (PI - a.abs()) / 0.8).clamp(0.0, 1.0));
        smax(smax(shell, -ln - z, 0.4), z - 0.2, 0.3) * 0.8
    };
    Func(f, c - v(ext, ext, drop * 1.1), c + v(ext, ext, 0.6))
}

/// Bracket fungus: a thick half-disc shelf growing from p along `out`, with a growth step on top.
pub fn bracket(p: V3, out: V3, w: f64, th: f64) -> [Op; 2] {
    let out = out.unit();
    let u = UP.cross(out).unit();
    let m = M3([u, out, u.cross(out)]);
    [
        add(Ellipsoid(p + out * w * 0.25, v(w, w * 0.85, th), m), 0.25),
        add(Ellipsoid(p + out * w * 0.1 + UP * th * 0.62, v(w * 0.7, w * 0.6, th * 0.65), m), 0.12),
    ]
}

/// Signed distance to a closed polygon in the (r, w) half plane, tabulated every 0.05 mm (`_poly_table` in `myconid_adult.py`).
pub struct Outline {
    lo: [f64; 2],
    n: [usize; 2],
    d: Vec<f32>,
}

impl Outline {
    const STEP: f64 = 0.05;
    pub fn new(poly: &[[f64; 2]], lo: [f64; 2], hi: [f64; 2]) -> Outline {
        let n = [0, 1].map(|k| ((hi[k] - lo[k]) / Self::STEP).ceil() as usize);
        let mut d = Vec::with_capacity(n[0] * n[1]);
        for i in 0..n[0] {
            for j in 0..n[1] {
                let (r, w) = (lo[0] + i as f64 * Self::STEP, lo[1] + j as f64 * Self::STEP);
                let (mut best, mut inside) = (1e9_f64, false);
                for (q, a) in poly.iter().enumerate() {
                    let b = poly[(q + 1) % poly.len()];
                    let e = [b[0] - a[0], b[1] - a[1]];
                    let t = (((r - a[0]) * e[0] + (w - a[1]) * e[1]) / (e[0] * e[0] + e[1] * e[1] + 1e-12)).clamp(0.0, 1.0);
                    best = best.min((r - a[0] - t * e[0]).hypot(w - a[1] - t * e[1]));
                    inside ^= (a[1] > w) != (b[1] > w) && r < e[0] * (w - a[1]) / (b[1] - a[1]) + a[0];
                }
                d.push(if inside { -best } else { best } as f32);
            }
        }
        Outline { lo, n, d }
    }
    pub fn at(&self, r: f64, w: f64) -> f64 {
        let q = [r, w];
        let [x, y] = [0, 1].map(|k| ((q[k] - self.lo[k]) / Self::STEP).clamp(0.0, (self.n[k] - 1) as f64));
        let (i, j) = ((x as usize).min(self.n[0] - 2), (y as usize).min(self.n[1] - 2));
        let (fx, fy) = (x - i as f64, y - j as f64);
        let at = |i: usize, j: usize| f64::from(self.d[i * self.n[1] + j]);
        (at(i, j) * (1.0 - fy) + at(i, j + 1) * fy) * (1.0 - fx) + (at(i + 1, j) * (1.0 - fy) + at(i + 1, j + 1) * fy) * fx
    }
}

/// Section (radius, height) of the bell cap, outside and inside.
const OUTER: [[f64; 2]; 11] = [
    [8.55, 0.0],
    [8.95, 0.8],
    [8.6, 2.1],
    [7.6, 3.7],
    [6.1, 5.4],
    [4.6, 7.2],
    [3.3, 9.0],
    [2.2, 10.8],
    [1.45, 12.2],
    [0.98, 13.2],
    [0.55, 13.75],
];
const INNER: [[f64; 2]; 5] = [[7.7, 0.0], [7.35, 0.9], [6.7, 2.3], [5.3, 3.5], [3.6, 4.2]];
/// Bell cap with its rim plane through c: hollow, on radial gills. bend: local xy shift of the tip.
pub fn bell_cap(c: V3, mm: M3, s: f64, bend: [f64; 2], seed: u64, gills: f64, th: f64) -> impl Prim {
    let sp = |pp: &[[f64; 2]]| {
        spline(&pp.iter().map(|q| v(q[0], q[1], 0.0)).collect::<Vec<_>>(), 5).iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>()
    };
    let (top, inn) = (sp(&OUTER), sp(&INNER));
    let (lo, hi) = ([-1.0, -3.0], [13.0, 17.0]);
    let outline = [
        &[[-1.0, 13.95], [0.0, 13.95]][..],
        &top.iter().rev().copied().collect::<Vec<_>>(),
        &[[8.12, -0.3]],
        &inn,
        &[[-1.0, 4.3]],
    ]
    .concat();
    let shell = Outline::new(&outline, lo, hi);
    let lip = if th > 5.0 { v(-0.75, -0.75, -0.7) } else { v(1.5, 1.3, 1.2) }; // a small FDM cap is solid down to its rim
    let mut core = vec![[0.0, lip[0]], [6.9, lip[1]], [if th > 5.0 { 8.0 } else { 7.6 }, lip[2]]];
    core.extend(inn[4..].iter().map(|q| [q[0] + 0.35, q[1] + 0.35]));
    core.push([0.0, 4.7]);
    let fill = Outline::new(&core, lo, hi);
    let ph = Rng::new(seed).uniforms(0.0, 6.28, 4);
    let fn_ = move |p: V3| {
        let [x, y, w] = (mm.inv(p - c) / s).0;
        let q = ((w - 4.0) / 10.0).clamp(0.0, 1.3).powi(2);
        let (x, y) = (x - q * bend[0], y - q * bend[1]);
        let (a, r) = (y.atan2(x), x.hypot(y));
        let e = (r / 8.5).clamp(0.0, 1.2).powi(3);
        let w = w - e * (0.55 * (3.0 * a + ph[0]).sin() + 0.3 * (5.0 * a + ph[1]).sin());
        let r = r * (1.0 + 0.02 * (4.0 * a + ph[2]).sin() + 0.012 * (9.0 * a + ph[3]).sin() * e);
        let body = shell.at(r, w)
            + (if s > 0.6 {
                0.1 * (21.0 * a + 0.5 * (4.0 * a).sin()).sin().abs() * ((r - 5.2) / 2.5).clamp(0.0, 1.0)
            } else {
                0.0
            });
        let g = (modulo(a / (2.0 * PI) * gills, 1.0) - 0.5).abs() * 2.0 * PI / gills * r - th / s / 2.0;
        let g = if r < 3.9 { g.min(r - 3.8) } else { g };
        body.min(fill.at(r, w).max(g)) * s * 0.85
    };
    let e = 14.8 * s;
    let ctr = c + mm * v(0.0, 0.0, 5.5 * s);
    Func(fn_, ctr - V3::splat(e * 0.82), ctr + V3::splat(e * 0.82))
}

/// Fingers through the points of each list, knuckle and tip a little thicker.
pub fn fingers(o: &mut Vec<Op>, pts_list: &[Vec<V3>], r0: f64, r1: f64, k: f64) {
    for pts in pts_list {
        let sp = spline(&pts, 4);
        o.push(add(Tube::new(&sp, &linspace(r0, r1, sp.len()).collect::<Vec<_>>(), false), k));
        o.push(add(Sphere(pts[pts.len() - 1], r1 * 1.18), 0.15));
        o.push(add(Sphere(pts[1], (r0 + r1) / 2.0 * 1.14), 0.15));
    }
}
