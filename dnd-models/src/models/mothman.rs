//! Mothman, Large, 50 mm base: the winged cryptid of Point Pleasant, a tall, dark, man-shaped figure with
//! no neck, huge glowing red eyes set in its shoulders, and enormous moth wings. It crouches on the top chord
//! of a wrecked steel truss bridge and, like any moth, cannot leave the street lamp alone.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::edt::edt;
use crate::kits::monster::loft::curve;
use crate::kits::monster::loft::lock;
use crate::kits::monster::tsuchigumo::Furred;
use crate::kits::monster::tsuchigumo::Tiers;
use crate::kits::monster::tsuchigumo::cord;
use crate::mesh::no_specks;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cuboid;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
/// scale of the body about the middle of the beam's top
const S: f64 = 1.2;
/// top of the beam above the base top
const BEAM: f64 = 11.0;
/// center of the lamp's globe, z above the base top
const LAMP: V3 = v(-8.6, -14.4, 18.4);
const GLOBE: f64 = 2.1;
const POSTS: (f64, f64) = (-12.5, 12.5);
const FORE: [[f64; 2]; 13] = [
    [0.0, 1.6],
    [3.6, 7.0],
    [8.0, 12.6],
    [12.8, 16.8],
    [17.0, 19.2],
    [19.8, 19.3],
    [20.4, 16.0],
    [19.4, 11.6],
    [18.4, 7.4],
    [16.8, 3.4],
    [11.0, 1.0],
    [5.0, -0.6],
    [0.0, -1.6],
];
const HIND: [[f64; 2]; 15] = [
    [0.0, 1.0],
    [6.0, 2.2],
    [12.0, 2.6],
    [16.6, 1.2],
    [18.2, -2.8],
    [17.0, -7.2],
    [13.8, -10.6],
    [12.6, -13.8],
    [11.4, -16.6],
    [9.6, -16.4],
    [9.2, -13.2],
    [7.0, -10.6],
    [3.6, -7.4],
    [1.0, -3.4],
    [0.0, -1.4],
];
const FORE_VEINS: [&[(f64, f64)]; 6] = [
    &[(0.0, 0.6), (6.0, 7.6), (12.0, 13.6), (18.6, 18.6)],
    &[(3.0, 3.8), (8.0, 8.0), (13.0, 12.6), (20.2, 16.2)],
    &[(8.0, 8.0), (13.0, 9.8), (19.6, 12.6)],
    &[(6.0, 5.0), (12.0, 7.2), (19.0, 9.2)],
    &[(2.0, 1.6), (6.0, 5.0), (12.0, 4.8), (18.0, 5.8)],
    &[(0.0, 0.0), (5.0, 1.4), (11.0, 2.6), (16.6, 3.4)],
];
const HIND_VEINS: [&[(f64, f64)]; 6] = [
    &[(0.0, 0.2), (7.0, 0.9), (17.0, 0.4)],
    &[(2.0, 0.0), (8.0, -1.4), (18.0, -3.4)],
    &[(8.0, -1.4), (12.0, -4.2), (17.0, -7.2)],
    &[(1.0, -0.6), (6.0, -4.0), (11.0, -8.0), (13.8, -10.6)],
    &[(6.0, -4.0), (9.0, -9.6), (10.6, -16.0)],
    &[(0.5, -1.4), (3.4, -5.4), (7.0, -10.2)],
];
const SLAB_C: V3 = v(-8.4, -13.6, 0.9);

/// Flat cylinder with round edges: center c, axis n, radius r, half thickness t.
struct Disc {
    c: V3,
    n: V3,
    r: f64,
    t: f64,
}

impl Disc {
    fn new(c: V3, n: V3, r: f64, t: f64) -> Disc {
        Disc { c, n: n.unit(), r, t }
    }
}

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r + self.t);
        (self.c - m, self.c + m)
    }
    fn at(&self, p: V3) -> f64 {
        let d = p - self.c;
        let a = d.dot(self.n);
        let r = (d.dot(d) - a * a).max(0.0).sqrt();
        let e: f64 = 0.12;
        let (p, q) = (r - self.r + e, a.abs() - self.t + e);
        p.max(0.0).hypot(q.max(0.0)) + p.max(q).min(0.0) - e
    }
}

// wings and antennae: painted plates

/// Step of the drawing grid of a plate.
const G: f64 = 0.05;

/// The grid on which a plate is drawn: its corner (u, v) and size.
#[derive(Clone, Copy)]
struct Sheet {
    lo: [f64; 2],
    n: [usize; 2],
}

impl Sheet {
    fn len(&self) -> usize {
        self.n[0] * self.n[1]
    }
    /// (u, v) of the node with index i, the second index running fastest.
    fn uv(&self, i: usize) -> (f64, f64) {
        (self.lo[0] + G * (i / self.n[1]) as f64, self.lo[1] + G * (i % self.n[1]) as f64)
    }
    /// Distance (mm) from every node to the nearest node where `solid` is false.
    fn distance(&self, solid: &[bool]) -> Vec<f64> {
        edt(solid, [1, self.n[0], self.n[1]]).into_iter().map(|d| d * G).collect()
    }
    /// Distance map (mm) from every grid point to the drawn polylines.
    fn near(&self, lines: &[Vec<[f64; 2]>]) -> Vec<f64> {
        let mut m = vec![true; self.len()];
        for ln in lines {
            let q = ln
                .iter()
                .map(|p| [0, 1].map(|k| (((p[k] - self.lo[k]) / G).round_ties_even() as i64).clamp(0, self.n[k] as i64 - 1)))
                .collect::<Vec<_>>();
            for w in q.windows(2) {
                for (i, j) in line(w[0], w[1]) {
                    m[i as usize * self.n[1] + j as usize] = false;
                }
            }
        }
        self.distance(&m)
    }
    /// Which nodes lie inside the outline.
    fn inside(&self, outline: &[[f64; 2]]) -> Vec<bool> {
        let q = outline.iter().map(|p| [0, 1].map(|k| (p[k] - self.lo[k]) / G)).collect::<Vec<_>>();
        let mut mask = vec![false; self.len()];
        for i in 0..self.n[0] {
            let x = i as f64;
            // where the outline crosses this row
            let mut at = (0..q.len())
                .filter_map(|k| {
                    let (a, b) = (q[k], q[(k + 1) % q.len()]);
                    ((a[0] > x) != (b[0] > x)).then(|| a[1] + (x - a[0]) / (b[0] - a[0]) * (b[1] - a[1]))
                })
                .collect::<Vec<_>>();
            at.sort_by(f64::total_cmp);
            for span in at.chunks_exact(2) {
                for j in span[0].ceil().max(0.0) as usize..self.n[1] {
                    if j as f64 > span[1] {
                        break;
                    }
                    mask[i * self.n[1] + j] = true;
                }
            }
        }
        mask
    }
    /// `gaussian_filter` with sigma 1 node, mirrored at the edges.
    fn smoothed(&self, values: &[f64]) -> Vec<f64> {
        let mut w = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|i| (-0.5 * f64::from(i - 4).powi(2)).exp());
        let sum: f64 = w.iter().sum();
        w.iter_mut().for_each(|w| *w /= sum);
        let mirror = |i: i64, n: i64| if i < 0 { -i - 1 } else if i >= n { 2 * n - 1 - i } else { i } as usize;
        let [nu, nv] = [self.n[0] as i64, self.n[1] as i64];
        let pass = |a: &[f64], along_u: bool| {
            (0..self.len())
                .map(|at| {
                    let (i, j) = ((at / self.n[1]) as i64, (at % self.n[1]) as i64);
                    (0..9)
                        .map(|k| {
                            let o = k as i64 - 4;
                            let (i, j) = if along_u { (mirror(i + o, nu), j as usize) } else { (i as usize, mirror(j + o, nv)) };
                            w[k] * a[i * self.n[1] + j]
                        })
                        .sum::<f64>()
                })
                .collect::<Vec<_>>()
        };
        pass(&pass(values, true), false)
    }
    /// Value of a table at (u, v), linear between the nodes and the edge value outside.
    fn read(&self, table: &[f32], u: f64, v: f64) -> f64 {
        let at = |x: f64, lo: f64, n: usize| {
            let t = ((x - lo) / G).clamp(0.0, (n - 1) as f64);
            let i = (t as usize).min(n - 2);
            (i, t - i as f64)
        };
        let ((i, a), (j, b)) = (at(u, self.lo[0], self.n[0]), at(v, self.lo[1], self.n[1]));
        let row = |i: usize| f64::from(table[i * self.n[1] + j]) * (1.0 - b) + f64::from(table[i * self.n[1] + j + 1]) * b;
        row(i) * (1.0 - a) + row(i + 1) * a
    }
}

/// The pixels of a straight line from a to b (`skimage.draw.line`).
fn line(a: [i64; 2], b: [i64; 2]) -> Vec<(i64, i64)> {
    let (mut r, mut c) = (a[0], a[1]);
    let (mut dr, mut dc) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs());
    let mut sc = if b[1] - c > 0 { 1 } else { -1 };
    let mut sr = if b[0] - r > 0 { 1 } else { -1 };
    let steep = dr > dc;
    if steep {
        (c, r) = (r, c);
        (dc, dr) = (dr, dc);
        (sc, sr) = (sr, sc);
    }
    let mut e = 2 * dr - dc;
    let mut out = Vec::new();
    for _ in 0..dc {
        out.push(if steep { (c, r) } else { (r, c) });
        while e >= 0 {
            r += sr;
            e -= 2 * dc;
        }
        c += sc;
        e += 2 * dr;
    }
    out.push((b[0], b[1]));
    out
}

/// Curved plate with a drawn outline (rows of u, v) in the frame m (columns u, v, n) at o. bend(u, v) is the height of
/// its middle surface along n, half(grid, sd) its half thickness with the relief at every node of the grid; sd is the
/// distance to the outline, negative inside.
struct Plate<B> {
    o: V3,
    m: M3,
    bend: B,
    grid: Sheet,
    sd: Vec<f32>,
    h: Vec<f32>,
    lo: V3,
    hi: V3,
}

impl<B: Fn(f64, f64) -> f64 + Send + Sync> Plate<B> {
    fn new(o: V3, m: M3, outline: &[[f64; 2]], bend: B, half: impl Fn(Sheet) -> Vec<f64>) -> Plate<B> {
        let ends =
            [0, 1].map(|k| outline.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k]))));
        let lo = ends.map(|(a, _)| a - 1.5);
        let n = [0, 1].map(|k| ((ends[k].1 + 1.5 - lo[k]) / G).ceil() as usize + 1);
        let grid = Sheet { lo, n };
        let mask = grid.inside(outline);
        let not = mask.iter().map(|&s| !s).collect::<Vec<_>>();
        let sd = grid.distance(&not).into_iter().zip(grid.distance(&mask)).map(|(a, b)| (a - b) as f32).collect::<Vec<_>>();
        let h = grid.smoothed(&half(grid)).into_iter().map(|x| x as f32).collect::<Vec<_>>();
        let pts = outline.iter().map(|p| o + m * v(p[0], p[1], bend(p[0], p[1]))).collect::<Vec<_>>();
        let hm = f64::from(h.iter().copied().fold(f32::NEG_INFINITY, f32::max));
        let (a, b) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
        let pad = V3::splat(hm + 1.2);
        Plate { o, m, bend, grid, sd, h, lo: a - pad, hi: b + pad }
    }
}

impl<B: Fn(f64, f64) -> f64 + Send + Sync> Prim for Plate<B> {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let [u, v, n] = self.m.0.map(|axis| axis.dot(p - self.o));
        let a = self.grid.read(&self.sd, u, v);
        let hf = self.grid.read(&self.h, u, v);
        let r = 0.3;
        let (p, q) = (a + r, (n - (self.bend)(u, v)).abs() - hf + r);
        p.max(0.0).hypot(q.max(0.0)) + p.max(q).min(0.0) - r
    }
}

/// A torn notch: a point on the margin and a point inside.
type Tear = ([f64; 2], [f64; 2]);

/// Smooth outline with n_scallop bites between control rows i0 and i1 and V-shaped tears; also the bitten margin.
fn wing_outline(rows: &[[f64; 2]], i0: usize, i1: usize, n_scallop: f64, tears: &[Tear]) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let k = 40;
    let mut q = curve(rows, (rows.len() - 1) * k + 1);
    let (a, b) = (i0 * k, i1 * k);
    let last = q.len() - 1;
    let t = (0..q.len())
        .map(|i| {
            let (from, to) = (i.saturating_sub(1), (i + 1).min(last));
            [0, 1].map(|c| (q[to][c] - q[from][c]) / (to - from) as f64)
        })
        .collect::<Vec<_>>();
    // outward, rows run clockwise
    let nrm = t
        .iter()
        .map(|t| {
            let len = t[0].hypot(t[1]) + 1e-9;
            [-t[1] / len, t[0] / len]
        })
        .collect::<Vec<_>>();
    let mut s = vec![0.0];
    for i in a..b {
        s.push(s[s.len() - 1] + (q[i + 1][0] - q[i][0]).hypot(q[i + 1][1] - q[i][1]));
    }
    for i in a..=b {
        let x = s[i - a] / s[s.len() - 1] * n_scallop;
        let bite = 0.75 * (PI * x).sin().abs().powf(0.7) - 0.35;
        q[i] = [0, 1].map(|c| q[i][c] + nrm[i][c] * bite);
    }
    for &(m, inn) in tears {
        let far = |p: [f64; 2]| (p[0] - m[0]).powi(2) + (p[1] - m[1]).powi(2);
        let i = (0..q.len()).min_by(|&x, &y| far(q[x]).total_cmp(&far(q[y]))).unwrap_or(0) as i64;
        for j in -9_i64..10 {
            if 0 <= i + j && i + j < q.len() as i64 {
                let w = 1.0 - (j as f64).abs() / 9.5;
                let at = (i + j) as usize;
                q[at] = [0, 1].map(|c| q[at][c] * (1.0 - w.powf(1.3)) + inn[c] * w.powf(1.3));
            }
        }
    }
    let margin = q[a..=b].to_vec();
    (q, margin)
}

fn wing(cfg: &Cfg, root: V3, sx: f64, fore: bool) -> impl Prim + 'static {
    let (rows, i0, i1): (&[[f64; 2]], usize, usize) = if fore { (&FORE, 5, 9) } else { (&HIND, 3, 6) };
    let veins = if fore { FORE_VEINS } else { HIND_VEINS };
    let tears: &[Tear] = match (fore, sx < 0.0) {
        (true, true) => &[([20.6, 13.2], [17.4, 12.0])],
        (true, false) => &[([19.2, 8.6], [16.0, 8.4]), ([16.2, 19.6], [15.4, 17.0])],
        (false, true) => &[([18.0, -4.8], [14.8, -4.2])],
        (false, false) => &[([16.0, -9.0], [13.4, -7.4])],
    };
    let (out, margin) = wing_outline(rows, i0, i1, if fore { 6.0 } else { 5.0 }, tears);
    let phi = (if fore { 24.0_f64 } else { 19.0 }).to_radians();
    let mut m = M3([v(sx * phi.cos(), phi.sin(), 0.0), v(0.0, if fore { 0.12 } else { -0.1 }, 1.0).unit(), v(0.0, 0.0, 0.0)]);
    m.0[1] = (m.0[1] - m.0[0] * m.0[0].dot(m.0[1])).unit();
    m.0[2] = m.0[0].cross(m.0[1]);
    m.0[2] = m.0[2] * m.0[2][1].signum(); // n points to the back
    let (eye, er) = if fore { ([13.4, 10.4], 2.7) } else { ([12.0, -3.6], 2.3) };
    let curves = veins.iter().map(|l| curve(&l.iter().map(|&(a, b)| [a, b]).collect::<Vec<_>>(), 60)).collect::<Vec<_>>();
    // cupped forward, with a slow ripple running out to the margin
    let bend = |u: f64, v: f64| {
        let r = (u * u + v * v).sqrt();
        -0.0075 * r * r + 0.35 * (v.atan2(u + 2.0) * 9.0).sin() * (r / 20.0).clamp(0.0, 1.2).powf(1.5)
    };
    let cfg = *cfg;
    let half = move |grid: Sheet| {
        let lines = grid.near(&curves);
        (0..grid.len())
            .map(|i| {
                let (u, vv) = grid.uv(i);
                let r = (u.powi(2) + vv.powi(2)).sqrt();
                let base = cfg.pick(0.46, 0.6) + 0.55 * (1.0 - r / 9.0).clamp(0.0, 1.0);
                let w = cfg.pick(0.27, 0.36);
                let e = ((u - eye[0]).powi(2) + (vv - eye[1]).powi(2)).sqrt();
                let vein = 0.3 * (-(lines[i] / w).powi(2)).exp() * smoothstep(er + 0.1, er + 0.5, e);
                let (mut dm, mut j) = (f64::INFINITY, 0);
                for (k, p) in margin.iter().enumerate() {
                    let d = (u - p[0]).powi(2) + (vv - p[1]).powi(2);
                    if d < dm {
                        (dm, j) = (d, k);
                    }
                }
                let j = j as f64 / margin.len() as f64;
                let dm = dm.sqrt() + 0.35 * (j * 2.0 * PI * (if fore { 6.0 } else { 5.0 })).sin();
                let rings = [(0.2, 2.6, 0.26), (0.2, 3.7, 0.26), (0.16, 9.2, 0.5)]
                    .into_iter()
                    .map(|(a, c, wd)| a * (-((dm - c) / wd).powi(2)).exp())
                    .sum::<f64>();
                let band = -0.13 * smoothstep(2.7, 2.9, dm) * (1.0 - smoothstep(3.4, 3.6, dm));
                let off = smoothstep(er + 0.1, er + 0.7, e);
                let fringe = cfg.pick(0.11, 0.0)
                    * (j * 2.0 * PI * (if fore { 30.0 } else { 24.0 })).cos()
                    * (1.0 - smoothstep(1.2, 1.9, dm));
                let th = vv.atan2(u + 3.0);
                let dust = cfg.pick(0.045, 0.0) * (th * 90.0 + 2.0 * (r * 1.7).sin()).cos() * smoothstep(5.0, 8.0, r);
                let spot = 0.27 * (-((e - er) / 0.3).powi(2)).exp()
                    + 0.24 * (-((e - er * 0.58) / 0.28).powi(2)).exp()
                    + 0.36 * (1.0 - (e / (er * 0.34)).powi(2)).clamp(0.0, 1.0).sqrt()
                    - 0.1 * (1.0 - smoothstep(er * 0.9, er, e));
                (base + vein + (rings + band + fringe + dust) * off + spot).max(cfg.pick(0.36, 0.52))
            })
            .collect()
    };
    Plate::new(root + m.0[2] * (if fore { 0.0 } else { 0.75 }), m, &out, bend, half)
}

/// Feathered antenna: a plume with barbs in relief and a toothed edge.
fn antenna(cfg: &Cfg, p: V3, sx: f64, r: M3) -> impl Prim + 'static {
    let (l, w, n) = (9.6, 1.5, cfg.choose(12, 8) as f64);
    let u = linspace(0.0, 1.0, 241).collect::<Vec<_>>();
    let e = u
        .iter()
        .map(|&u| {
            let prof = 0.42 + (w - 0.42) * (PI * ((u - 0.06) / 0.98).clamp(0.0, 1.0).powf(0.75)).sin().powf(0.8);
            let tooth = 0.72 + 0.28 * modulo(u * n, 1.0);
            (prof * if u < 0.1 { 1.0 } else { tooth }).max(0.4)
        })
        .collect::<Vec<_>>();
    let mut out = u.iter().zip(&e).map(|(&u, &e)| [u * l, e]).collect::<Vec<_>>();
    out.extend(u.iter().zip(&e).rev().map(|(&u, &e)| [u * l, -e]));
    let uu = (r * v(sx * 0.52, 0.12, 0.85)).unit();
    let nn = (v(-sx * 0.35, 1.0, 0.0) - uu * v(-sx * 0.35, 1.0, 0.0).dot(uu)).unit();
    let m = M3([uu, nn.cross(uu), nn]);
    let cfg = *cfg;
    let half = move |grid: Sheet| {
        (0..grid.len())
            .map(|i| {
                let (a, b) = grid.uv(i);
                let x = modulo((a - b.abs() * 0.75) / l * n, 1.0);
                cfg.pick(0.34, 0.5) + 0.2 * (PI * x).sin().abs() + 0.32 * (-(b / 0.33).powi(2)).exp()
            })
            .collect()
    };
    Plate::new(p, m, &out, |a: f64, b: f64| 0.022 * a * a - 0.15 * a + 0.12 * b * b, half)
}

// body

/// Domed eye with raised facets.
fn faceted(cfg: &Cfg, c: V3, r: f64) -> impl Prim + 'static {
    let n = cfg.choose(120, 70);
    let dots = (0..n)
        .map(|i| {
            let i = i as f64 + 0.5;
            let (ph, th) = ((1.0 - 2.0 * i / n as f64).acos(), PI * (1.0 + 5.0_f64.sqrt()) * i);
            v(th.cos() * ph.sin(), th.sin() * ph.sin(), ph.cos())
        })
        .collect::<Vec<_>>();
    let facets = move |p: V3| {
        let p = p - c;
        let p = p / (p.len() + 1e-9);
        let (mut first, mut second) = (f64::INFINITY, f64::INFINITY);
        for &q in &dots {
            let d = (p - q).len();
            if d < first {
                (first, second) = (d, first);
            } else if d < second {
                second = d;
            }
        }
        -0.17 * smoothstep(0.0, 0.12, second - first)
    };
    Displace(Sphere(c, r), facets, 0.2)
}

/// Finger or toe: three joints with knuckles, then a hooked claw. pts: root, joint, joint, claw tip.
fn digit(cfg: &Cfg, pts: [V3; 4], r: f64, claw: f64) -> Vec<Op> {
    let [a, b, c, t] = pts;
    let mut ops = vec![
        add(cord(cfg, &[a, b, c], &[r, r * 0.92, r * 0.85]), 0.15),
        add(Sphere(b, r * 1.14), 0.12),
        add(Sphere(c, r * 1.08), 0.1),
    ];
    let m = (c + t) / 2.0 + ((c - b) + V3::splat(1e-6)).unit() * 0.22;
    ops.push(add(cord(cfg, &[c, m, t], &[r * 0.9, r * 0.72, cfg.r_feature(claw)]), 0.06));
    ops
}

fn body_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let bb = hh + BEAM;
    let pp = |x: f64, y: f64, z: f64| v(0.0, 0.0, bb) + v(x, y, z) * S;
    let row = |x: f64, y: f64, z: f64, a: f64, b: f64, c: f64| {
        let p = pp(x, y, z);
        [p[0], p[1], p[2], S * a, S * b, S * c]
    };
    let count = |resin: f64, fdm: f64| cfg.pick(resin, fdm);
    let plain: Tiers = |s, th| (s / 1.9 + 0.12 * th.cos(), 0.05);
    let back = v(0.0, 1.0, 0.25);
    let trunk = [
        row(0.0, -1.4, 13.6, 2.5, 1.9, 2.0),
        row(0.0, -1.1, 11.8, 3.5, 2.4, 2.6),
        row(0.0, -0.3, 9.6, 3.4, 2.3, 2.7),
        row(0.0, 1.0, 7.2, 2.5, 1.9, 2.1),
        row(0.0, 2.0, 5.0, 2.3, 1.9, 1.8),
        row(0.0, 2.4, 3.6, 1.7, 1.5, 1.4),
    ];
    // moth's abdomen, banded, hanging behind the beam
    let abdomen = [
        row(0.0, 2.6, 4.8, 1.7, 1.7, 1.6),
        row(0.0, 4.8, 4.0, 2.1, 1.9, 1.9),
        row(0.0, 6.9, 2.0, 2.0, 1.8, 1.8),
        row(0.0, 7.9, -0.8, 1.55, 1.4, 1.4),
        row(0.0, 7.8, -3.4, 0.75, 0.7, 0.7),
    ];
    let mut ops = vec![
        add(Furred::new(cfg, &trunk, back, count(15.0, 10.0), 0.36, |s, th| (s / 2.1 + 0.12 * th.cos(), 0.05)), 0.0),
        add(Ellipsoid(pp(0.0, 1.3, 11.6), v(2.0, 1.9, 2.5) * S, M3::ID), 0.6),
        add(Furred::new(cfg, &abdomen, v(0.0, 0.8, 0.6), count(13.0, 9.0), 0.36, |s, th| (s / 1.9 + 0.12 * th.cos(), 0.38)), 0.6),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pp(s * 3.3, -0.9, 11.7), v(1.75, 1.8, 1.9) * S, M3::ID), 0.6));
        let leg = |x: f64, y: f64, z: f64, r: f64| row(x * s, y, z, r, r, r);
        let side = v(s, 0.0, 0.2);
        let thigh = [leg(1.5, 2.0, 4.6, 1.6), leg(2.6, -0.2, 5.6, 1.85), leg(3.9, -2.8, 6.9, 1.45), leg(4.6, -4.3, 7.4, 1.05)];
        ops.push(add(Furred::new(cfg, &thigh, side, count(10.0, 7.0), 0.3, plain), 0.5));
        ops.push(add(Ellipsoid(pp(s * 4.6, -4.25, 7.2), v(0.85, 0.8, 0.95) * S, M3::ID), 0.35));
        for (i, (dx, dz)) in [(-0.75_f64, 0.3), (0.0, 0.75), (0.75, 0.3), (-0.4, -0.35), (0.4, -0.35)].into_iter().enumerate() {
            // fur over the knee
            let at = pp(s * 4.6 + dx * 0.8, -4.75 + 0.35 * dx.abs(), 7.3 + dz);
            let wob = 0.1 * if i % 2 == 0 { 1.0 } else { -1.0 };
            let (out, across, fall) = (v(dx * 0.4, -0.7, -0.5), v(1.0, 0.0, 0.0), v(0.0, 0.15, -1.0));
            ops.push(add(lock(cfg, at, out, 2.5, 0.6, across, fall, 0.42, 11, wob), 0.12));
        }
        let shin = [leg(4.65, -4.2, 7.2, 0.95), leg(4.3, -2.7, 5.6, 1.2), leg(3.8, -0.9, 3.6, 0.92), leg(3.4, 0.7, 1.9, 0.66)];
        let fine: Tiers = |s, th| (s / 1.7 + 0.12 * th.cos(), 0.05);
        ops.push(add(Furred::new(cfg, &shin, side, count(8.0, 6.0), 0.28, fine), 0.3));
        // foot: heel, ball, three talons hooked over the front flange and one behind
        let (heel, ball) = (pp(s * 3.4, 0.75, 1.75), v(s * 3.9, -0.55, bb + 0.75));
        ops.push(add(cord(cfg, &[heel, (heel + ball) / 2.0 + v(0.0, 0.0, 0.25), ball], &[0.8, 0.72, 0.8]), 0.25));
        for a in [-1.0, 0.0, 1.0] {
            let x = s * 3.9 + a * 1.25;
            let toe = [ball, v(x - a * 0.35, -1.5, bb + 0.85), v(x, -2.25, bb + 0.35), v(x + a * 0.15, -2.35, bb - 1.55)];
            ops.extend(digit(cfg, toe, 0.52, 0.28));
        }
        let spur = [ball + v(0.0, 0.4, 0.0), v(s * 4.1, 0.9, bb + 0.7), v(s * 4.2, 1.9, bb + 0.4), v(s * 4.2, 2.25, bb - 1.1)];
        ops.extend(digit(cfg, spur, 0.5, 0.28));
    }
    // arms: right one out to the lamp, left one braced on the beam
    let l = LAMP + v(0.0, 0.0, hh);
    let wr = l + v(0.7, 2.9, 2.5);
    let wl = v(8.6, 0.2, bb + 2.5);
    for (sh, el, w) in [(pp(-3.6, -1.2, 11.6), pp(-6.7, -4.0, 9.2), wr), (pp(3.6, -0.8, 11.6), pp(7.5, 1.2, 7.4), wl)] {
        let side = (el - sh).cross(w - el).unit();
        let (mid, m2) = ((sh + el) / 2.0, el + (w - el) * 0.35);
        let up = |p: V3, r: f64| [p[0], p[1], p[2], r, r, r];
        let upper = [up(sh, 1.75), up(mid, 1.5), up(el, 1.05)];
        ops.push(add(Furred::new(cfg, &upper, side, count(8.0, 6.0), 0.3, plain), 0.45));
        let fore = [up(el, 1.05), up(m2, 1.2), up(w, 0.72)];
        let close: Tiers = |s, th| (s / 1.8 + 0.12 * th.cos(), 0.05);
        ops.push(add(Furred::new(cfg, &fore, side, count(8.0, 6.0), 0.28, close), 0.3));
        ops.push(add(lock(cfg, el, (el - (sh + w) / 2.0).unit(), 2.6, 0.7, side, (w - sh).unit(), 0.4, 11, 0.1), 0.15));
    }
    // right hand closing over the globe
    let palm = l + v(0.15, 0.55, GLOBE + 0.75);
    ops.push(add(cord(cfg, &[wr, (wr + palm) / 2.0 + v(0.0, 0.0, 0.2), palm], &[0.8, 0.85, 0.95]), 0.25));
    let on = |az: f64, po: f64, h: f64| l + v(po.sin() * az.sin(), -po.sin() * az.cos(), po.cos()) * (GLOBE + h);
    for (az, r) in [(-62.0_f64, 0.5), (-22.0, 0.54), (18.0, 0.54), (58.0, 0.5)] {
        let a = az.to_radians();
        ops.extend(digit(cfg, [palm, on(a, 0.55, 0.75), on(a, 1.15, 0.55), on(a, 1.95, 0.3)], r, 0.28));
    }
    let a = 125.0_f64.to_radians();
    ops.extend(digit(cfg, [palm, on(a, 0.6, 0.7), on(a, 1.1, 0.5), on(a, 1.7, 0.3)], 0.54, 0.28));
    // left hand on the beam
    let palm = v(8.9, -0.5, bb + 0.75);
    ops.push(add(cord(cfg, &[wl, (wl + palm) / 2.0 + v(0.0, 0.1, 0.1), palm], &[0.75, 0.8, 0.85]), 0.25));
    for x in [7.5, 8.6, 9.7, 10.8] {
        let finger = [palm, v(x * 0.8 + 8.9 * 0.2, -1.45, bb + 0.95), v(x, -2.25, bb + 0.4), v(x + 0.1, -2.35, bb - 1.7)];
        ops.extend(digit(cfg, finger, 0.48, 0.28));
    }
    ops.extend(digit(cfg, [palm, v(7.6, 0.6, bb + 0.75), v(7.3, 1.7, bb + 0.55), v(7.3, 2.2, bb - 0.9)], 0.5, 0.28));
    ops
}

/// Rings of long locks from the crown down over the shoulders, chest and back.
fn ruff(cfg: &Cfg, h: f64, rng: &mut Rng) -> Vec<Op> {
    let bb = h + BEAM;
    let c = v(0.0, -1.2, 0.0);
    let mut ops: Vec<Op> = Vec::new();
    // z     rx   ry   length  n   outward  half width
    for (ring, (z, rx, ry, l, n, out, w)) in [
        (9.6, 3.0, 2.9, 3.2, cfg.choose(15, 12) as f64, 0.35, 0.7),
        (11.0, 4.3, 3.1, 3.6, cfg.choose(18, 14) as f64, 0.5, 0.75),
        (12.6, 4.4, 2.9, 3.8, cfg.choose(18, 14) as f64, 0.75, 0.75),
        (13.9, 3.4, 2.5, 3.8, cfg.choose(16, 12) as f64, 0.9, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n as usize {
            let a = 2.0 * PI * (i as f64 + 0.5 * (ring % 2) as f64) / n;
            let o = v(a.cos(), a.sin(), 0.0);
            if o[1] > 0.45 && ring < 2 {
                // wing roots
                continue;
            }
            let p = v(0.0, 0.0, bb) + (c + v(o[0] * rx * 0.9, o[1] * ry * 0.9, z)) * S;
            let side = v(-a.sin(), a.cos(), 0.0);
            ops.push(add(
                lock(
                    cfg,
                    p,
                    (o * out + v(0.0, 0.0, -0.35)).unit(),
                    l * rng.uniform(0.85, 1.2),
                    w,
                    side,
                    (o * 0.15 + v(0.0, 0.0, -1.0)).unit(),
                    0.42,
                    11,
                    rng.uniform(-0.12, 0.12),
                ),
                0.14,
            ));
        }
    }
    for (i, (x, z, l)) in (0..).zip([(-1.5, 9.4, 3.2), (0.0, 9.0, 4.0), (1.5, 9.4, 3.2), (-0.8, 10.6, 3.6), (0.8, 10.6, 3.6)]) {
        // chest tuft
        let p = v(0.0, 0.0, bb) + v(x, -3.0, z) * S;
        ops.push(add(
            lock(
                cfg,
                p,
                v(x * 0.1, -0.8, -0.8),
                l,
                0.75,
                v(1.0, 0.0, 0.0),
                v(0.0, -0.1, -1.0),
                0.42,
                11,
                0.1 * (-1.0_f64).powi(i),
            ),
            0.14,
        ));
    }
    ops
}

fn head_ops(cfg: &Cfg, h: f64, rng: &mut Rng) -> (Vec<Op>, Vec<Op>, f64) {
    let (c, rr) = (v(0.0, 0.0, h + BEAM) + v(0.0, -3.0, 14.7) * S, rot(13.0, 0.0, -13.0));
    let p = |q: V3| c + rr * q;
    let ee = |q: V3, rad: V3| Ellipsoid(p(q), rad, rr);
    let mut f = vec![add(ee(v(0.0, 0.2, 0.2), v(3.5, 2.9, 2.9)), 0.8), add(ee(v(0.0, -1.6, -1.5), v(1.5, 1.7, 1.5)), 0.6)];
    let mut d: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        let e = p(v(s * 1.95, -1.75, 0.35));
        f.push(sub(Sphere(e, 2.12), 0.15));
        d.push(add(faceted(cfg, e, 1.95), 0.0));
        d.push(add(
            lock(
                cfg,
                p(v(s * 0.55, -2.9, -1.5)),
                rr * v(s * 0.25, -1.0, -0.5),
                2.3,
                0.62,
                rr * v(1.0, 0.0, 0.0),
                rr * v(0.0, -0.2, -1.0),
                0.5,
                11,
                0.1,
            ),
            0.15,
        )); // palps
        d.push(add(Sphere(p(v(s * 0.95, -1.9, 2.6)), 0.62), 0.3)); // antenna socket
        d.push(add(antenna(cfg, p(v(s * 0.95, -1.9, 2.5)), s, rr), 0.12));
        for i in 0..6 {
            // lashes of fur round the outer rim of the eye
            let a = (-60.0 + 34.0 * i as f64).to_radians();
            let o = v(s * a.cos(), 0.0, a.sin());
            d.push(add(
                lock(
                    cfg,
                    p(v(s * 1.95, -0.7, 0.35) + o * 1.75),
                    rr * (o + v(0.0, 0.25, 0.0)),
                    2.1,
                    0.55,
                    rr * o.cross(v(0.0, 1.0, 0.0)),
                    rr * (o * 0.3 + v(0.0, 1.0, -0.4)),
                    0.42,
                    11,
                    0.1,
                ),
                0.12,
            ));
        }
        for i in 0..6 {
            // scowling brow: a ridge of locks swept up and out over the eyes
            let u = i as f64 / 5.0;
            d.push(add(
                lock(
                    cfg,
                    p(v(s * (0.3 + 3.0 * u), -3.0 + 1.5 * u * u, 1.55 + 1.05 * u)),
                    rr * v(s * (0.55 + 0.3 * u), -0.75 + 0.5 * u, 0.55),
                    2.3,
                    0.6,
                    rr * v(s * 0.6, 0.0, -0.8),
                    rr * v(s * 0.9, 0.6, 0.25),
                    0.5,
                    11,
                    0.1,
                ),
                0.14,
            ));
        }
    }
    for (ring, (z, rad, n)) in [(-0.6, 3.3, 11), (1.2, 3.2, 10), (2.5, 2.1, 7)].into_iter().enumerate() {
        // fur down the back of the head
        for i in 0..n {
            let b = (-12.0 + 204.0 * (i as f64 + 0.5 * (ring % 2) as f64) / (n as f64 - 0.5)).to_radians();
            let o = v(b.cos(), b.sin(), 0.0);
            d.push(add(
                lock(
                    cfg,
                    p(v(o[0] * rad, 0.2 + o[1] * rad * 0.82, z)),
                    rr * (o * 0.8 + v(0.0, 0.0, 0.1)),
                    3.3 * rng.uniform(0.85, 1.15),
                    0.68,
                    rr * v(-o[1], o[0], 0.0),
                    rr * (o * 0.3 + v(0.0, 0.0, -1.0)),
                    0.42,
                    11,
                    rng.uniform(-0.12, 0.12),
                ),
                0.13,
            ));
        }
    }
    let a = linspace(0.0, 2.0 * PI * 1.35, 16).collect::<Vec<_>>(); // coiled proboscis
    let rr2 = a.iter().copied().map(|t| 1.4 - 0.62 * t / a[a.len() - 1]).collect::<Vec<_>>();
    d.push(add(
        cord(
            cfg,
            &{
                let mut all: Vec<V3> = vec![p(v(0.0, -2.8, -1.9))];
                all.extend(
                    a.iter()
                        .copied()
                        .zip(rr2.iter().copied())
                        .map(|(t, r)| p(v(0.0, -5.0 - r * t.sin(), -3.2 + r * t.cos())))
                        .collect::<Vec<_>>(),
                );
                all
            },
            &{
                let mut all: Vec<f64> = vec![0.5];
                all.extend((0..16).map(|i| 0.44 - 0.004 * i as f64).collect::<Vec<_>>());
                all
            },
        ),
        0.05,
    ));
    for (i, x) in (0..).zip([-1.2_f64, -0.4, 0.4, 1.2]) {
        // crest between the antennae
        d.push(add(
            lock(
                cfg,
                p(v(x, -1.6 + 0.2 * x.abs(), 2.5)),
                rr * v(x * 0.2, -0.3, 1.0),
                2.9,
                0.55,
                rr * v(1.0, 0.0, 0.0),
                rr * v(x * 0.2, 1.0, 0.0),
                0.45,
                11,
                0.1 * (-1.0_f64).powi(i),
            ),
            0.12,
        ));
    }
    (f, d, p(v(0.0, 0.2, 3.1))[2])
}

fn rivet(cfg: &Cfg, p: V3) -> Op {
    add(Sphere(p, cfg.pick(0.34, 0.45)), 0.02)
}

/// Flat bar from a to b, half width w, half thickness t, broad side facing nrm.
fn strut(a: V3, b: V3, w: f64, t: f64, nrm: V3) -> impl Prim + 'static {
    let x = (b - a).unit();
    let n = (nrm - x * x.dot(nrm)).unit();
    Cuboid((a + b) / 2.0, v((b - a).len() / 2.0, w, t), 0.08, M3([x, n.cross(x), n]))
}

/// Small moth at rest on a surface with normal n, head toward `up`.
fn moth(cfg: &Cfg, p: V3, n: V3, up: V3, r: f64) -> Vec<Op> {
    let n = n.unit();
    let vv = (up - n * n.dot(up)).unit();
    let m = M3([vv.cross(n), vv, n]);
    let pp = |q: V3| p + m * q * r;
    let t = cfg.pick(0.32, 0.6); // half thickness of the wings
    let mut ops = vec![add(Ellipsoid(pp(v(0.0, 0.0, 0.35)), v(0.36, 1.1, 0.42) * r, m), 0.03)];
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pp(v(s * 0.85, -0.05, 0.12)), v(1.05, 0.62, t) * r, m * rot(0.0, s * 12.0, s * 24.0)), 0.05));
        ops.push(add(Ellipsoid(pp(v(s * 0.6, -0.75, 0.05)), v(0.75, 0.55, t) * r, m * rot(0.0, s * 10.0, -s * 25.0)), 0.05));
    }
    ops
}

fn bridge_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let bb = h + BEAM;
    let t = cfg.pick(0.42, 0.55);
    let (x0, x1) = (-16.4, 18.0);
    let (xm, xl) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
    let mut ops = vec![
        add(Cuboid(v(xm, 0.0, bb - t), v(xl, 1.75, t), 0.08, M3::ID), 0.0),
        add(Cuboid(v(xm, 0.0, bb - 3.4 + t), v(xl, 1.75, t), 0.08, M3::ID), 0.0),
        add(Cuboid(v(xm, 0.0, bb - 1.7), v(xl, 0.5, 1.6), 0.05, M3::ID), 0.08),
    ];
    for x in common::arange(x0 + 1.0, x1, 1.72) {
        // rivets along the flanges
        for y in [-1.25, 1.25] {
            if (x.abs() - 3.9).abs() > 2.2 && !(6.6 < x && x < 11.8) {
                ops.push(rivet(cfg, v(x, y, bb)));
            }
        }
        for y in [-1.75, 1.75] {
            ops.push(rivet(cfg, v(x, y * 0.72, bb - 3.4)));
        }
    }
    for x in [-8.3, -4.2, 4.2, 8.3] {
        // web stiffeners
        ops.push(add(Cuboid(v(x, 0.0, bb - 1.7), v(0.35, 1.45, 1.6), 0.05, M3::ID), 0.05));
    }
    // torn ends: jagged bites
    for (x, z, y, mut r) in [
        (x0, bb, -1.4, 0.9),
        (x0 - 0.2, bb - 1.6, 0.0, 1.3),
        (x0, bb - 3.2, 1.2, 1.0),
        (x0, bb, 1.6, 1.2),
        (x1, bb, 1.5, 1.2),
        (x1 + 0.2, bb - 0.2, -0.9, 0.7),
        (x1, bb - 3.3, 1.4, 0.9),
    ] {
        r *= cfg.pick(1.0, 0.6);
        ops.push(sub(Ellipsoid(v(x, y, z), v(r * 1.5, r * 0.7, r), M3::ID), 0.05));
    }
    let top = bb - 3.4;
    for px in [POSTS.0, POSTS.1] {
        // laced columns on concrete footings
        let rough = Noise3::new(1.3, 5);
        let footing = Cuboid(v(px, 0.0, h + 0.6), v(2.7, 2.7, 1.3), 0.25, M3::ID);
        ops.push(add(Displace(footing, move |p: V3| 0.14 * rough.at(p), 0.15), 0.1));
        let (zc, zh) = ((h + 1.6 + top) / 2.0, (top - h - 1.6) / 2.0 + 0.2);
        for s in [-1.0, 1.0] {
            ops.push(add(Cuboid(v(px + s * 1.35, 0.0, zc), v(t, 1.5, zh), 0.06, M3::ID), 0.0));
            let n = 4;
            let zs = linspace(h + 2.2, top - 0.2, n + 1).collect::<Vec<_>>();
            for i in 0..n {
                // zigzag lacing on both faces
                let a = if i % 2 != 0 { 1.0 } else { -1.0 };
                ops.push(add(
                    strut(
                        v(px + a * 1.35, s * 1.35, zs[i]),
                        v(px - a * 1.35, s * 1.35, zs[i + 1]),
                        cfg.pick(0.42, 0.55),
                        cfg.pick(0.34, 0.5),
                        v(0.0, 1.0, 0.0),
                    ),
                    0.03,
                ));
            }
            for i in 0..n + 1 {
                ops.push(rivet(cfg, v(px + (if i % 2 != 0 { 1.35 } else { -1.35 }), s * 1.66, zs[i])));
            }
        }
        ops.push(add(Cuboid(v(px, 0.0, h + 2.1), v(2.1, 2.1, t), 0.08, M3::ID), 0.0));
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                ops.push(add(Disc::new(v(px + a * 1.75, b * 1.75, h + 2.7), v(0.0, 0.0, 1.0), 0.4, 0.35), 0.0)); // anchor bolts
            }
        }
    }
    for s in [-1.0, 1.0] {
        // braces from the column feet to the middle of the beam, gusset plates
        let (a, b) = (v(s * 11.2, 0.0, h + 2.6), v(s * 1.6, 0.0, top + 0.2));
        ops.push(add(strut(a, b, 0.8, cfg.pick(0.4, 0.55), v(0.0, 1.0, 0.0)), 0.0));
        ops.push(add(strut(a + v(0.0, 0.0, -0.65), b + v(0.0, 0.0, -0.65), 0.75, t, v(0.0, 0.0, 1.0)), 0.0));
        for u in linspace(0.12, 0.88, 7) {
            for y in [-1.0, 1.0] {
                ops.push(rivet(cfg, a + (b - a) * u + v(0.0, y * 0.42, 0.15)));
            }
        }
        let g = v(s * 12.5, 0.0, bb - 3.6);
        for y in [-1.0, 1.0] {
            ops.push(add(Cuboid(g + v(0.0, y * 1.85, 0.0), v(2.5, cfg.pick(0.36, 0.5), 1.7), 0.2, M3::ID), 0.0));
            for dx in [-1.8, -0.6, 0.6, 1.8] {
                for dz in [-1.1, 1.1] {
                    ops.push(rivet(cfg, g + v(dx, y * 2.2, dz)));
                }
            }
        }
    }
    ops.push(add(Cuboid(v(0.0, 0.0, top - 0.6), v(3.0, 0.75, 1.0), 0.2, M3::ID), 0.0));
    for y in [-1.0, 1.0] {
        for x in [-2.2, -0.75, 0.75, 2.2] {
            ops.push(rivet(cfg, v(x, y * 0.75, top - 0.8)));
        }
    }
    // eyebar chain from the broken end down into the river
    let jj = vec![v(16.4, 0.0, bb - 1.7), v(17.2, -7.6, h + 6.0), v(12.4, -15.4, h + 1.4), v(6.6, -20.4, h - 0.4)];
    for (i, (a, b)) in jj[..jj.len() - 1].iter().copied().zip(jj[1..].iter().copied()).enumerate() {
        let n = (b - a).cross(v(0.0, 0.0, 1.0)).unit();
        for o in (if i % 2 == 0 { vec![-1.05, 1.05] } else { vec![0.0] }).into_iter() {
            let q = n * o;
            let th = if o != 0.0 { 0.46 } else { 0.6 };
            let th = cfg.pick(th, th.max(0.56));
            ops.push(add(strut(a + q, b + q, 0.66, th, n), 0.0));
            for e in [a, b] {
                ops.push(add(Disc::new(e + q, n, 1.45, th), 0.12));
            }
        }
    }
    for (i, j) in jj[..jj.len() - 1].iter().copied().enumerate() {
        let n = (jj[i + 1] - jj[i]).cross(v(0.0, 0.0, 1.0)).unit();
        ops.push(add(Disc::new(j, n, 0.72, 2.0), 0.0)); // pins
    }
    ops
}

/// Piece of the roadway: broken edges, kerb, lane marks, reinforcing bars; the lamp post stands on it.
fn slab_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (c, m) = (SLAB_C + v(0.0, 0.0, h), rot(5.0, 4.0, 14.0));
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let (n1, n2) = (Noise3::new(2.6, 11), Noise3::new(0.9, 12));
    let tall = Cuboid(p(0.0, 0.0, -1.4), v(8.8, 5.6, 6.0), 0.15, m); // broken on its sides only, then cut off flat at the top
    let slab = move |q: V3| {
        let w = (q - c).dot(m.0[2]);
        (tall.at(q) + 0.75 * n1.at(v(q[0], q[1], 0.35 * q[2]))).max(w - 1.2 + 0.05 * n2.at(q))
    };
    let mut ops = vec![add(Func(slab, c - v(11.5, 9.5, 3.0), c + v(11.5, 9.5, 4.0)), 0.0)];
    ops.push(add(Cuboid(p(-0.4, -4.1, 1.5), v(7.6, 0.9, 0.75), 0.18, m), 0.0)); // kerb
    for x in [-4.4, 0.0, 4.4] {
        ops.push(sub(Cuboid(p(x, -4.1, 2.1), v(0.16, 1.2, 0.6), 0.0, m), 0.05));
    }
    for x in [-5.4, -0.6, 4.4] {
        // lane marks
        ops.push(add(Cuboid(p(x, 3.4, 1.18), v(1.5, 0.5, 0.22), 0.06, m), 0.0));
    }
    let crack = [p(-1.2, -3.1, 1.25), p(1.0, -0.8, 1.25), p(0.8, 1.2, 1.25), p(2.8, 3.0, 1.25), p(3.0, 6.0, 1.25)];
    ops.push(sub(cord(cfg, &crack, &[0.3, 0.34, 0.24, 0.32, 0.36]), 0.05));
    ops.push(sub(cord(cfg, &[p(0.9, 0.6, 1.25), p(-2.2, 1.6, 1.25), p(-4.0, 1.2, 1.25)], &[0.28, 0.26, 0.2]), 0.05));
    let r = cfg.r_haft(0.45);
    for (y, dz) in [(-1.8, 0.5), (0.4, -0.1), (2.4, 0.7)] {
        // bent reinforcing bars
        let bar = [p(7.6, y, 0.1), p(9.4, y, 0.1), p(10.8, y + 0.3, 0.3 + dz), p(11.6, y + 0.6, 1.2 + dz)];
        ops.push(add(cord(cfg, &bar, &[r; 4]), 0.05));
    }
    ops
}

fn lamp_ops(cfg: &Cfg, h: f64) -> Vec<Op> {
    let V3([x, y, zg]) = LAMP + v(0.0, 0.0, h);
    let z0 = h + 1.6;
    let zt = zg - GLOBE - 0.5;
    let d = |z: f64, r: f64, t: f64| add(Disc::new(v(x, y, z), v(0.0, 0.0, 1.0), r, t), 0.05);
    let fluted = cfg.pick(1.0, 0.7);
    let shaft = move |p: V3| {
        let (dx, dy, z) = (p[0] - x, p[1] - y, p[2]);
        let t = ((z - z0) / (zt - z0)).clamp(0.0, 1.0);
        let r = 1.05 - 0.28 * t + 0.09 * (8.0 * dy.atan2(dx)).cos() * smoothstep(z0 + 3.2, z0 + 3.8, z) * fluted;
        ((dx * dx + dy * dy).sqrt() - r).max((z0 - 1.0 - z).max(z - zt))
    };
    let mut ops = vec![
        add(Func(shaft, v(x - 1.3, y - 1.3, z0 - 1.0), v(x + 1.3, y + 1.3, zt)), 0.0),
        d(z0 + 0.3, 2.0, 0.6),
        d(z0 + 1.3, 1.6, 0.6),
        d(z0 + 2.4, 1.3, 0.8),
        d(z0 + 3.5, 1.5, 0.32),
        d(z0 + 7.2, 1.2, 0.32),
        d(zt - 0.9, 1.15, 0.3),
        d(zt - 0.1, 1.5, 0.4),
        d(zt + 0.6, 1.85, 0.35),
    ];
    for i in 0..6 {
        let a = i as f64 * PI / 3.0;
        ops.push(rivet(cfg, v(x + 1.6 * a.cos(), y + 1.6 * a.sin(), z0 + 0.95)));
    }
    ops.push(add(Sphere(v(x, y, zg), GLOBE), 0.05));
    for i in 0..4 {
        // cage of the globe
        let a = (20.0 + 45.0 * i as f64).to_radians();
        ops.push(add(Ring(v(x, y, zg), v(a.cos(), a.sin(), 0.0).unit(), GLOBE + 0.05, cfg.pick(0.24, 0.36)), 0.03));
    }
    ops.push(add(Ring(v(x, y, zg), v(0.0, 0.0, 1.0), GLOBE + 0.05, cfg.pick(0.26, 0.38)), 0.03));
    ops
}

/// Running water, broken into rings and streaks round the footings and the slab.
fn river(h: f64, seed: u64) -> impl Prim + 'static {
    let (a, b) = (Noise2::new(3.4, seed), Noise2::new(1.3, seed + 1));
    let top = move |x: f64, y: f64| {
        let mut w = 0.25 * (0.95 * (y + 0.35 * x) + 2.2 * a.at(x * 0.5, y)).sin()
            + 0.1 * (2.3 * (y + 0.2 * x) + 2.5 * b.at(x * 0.6, y)).sin();
        for px in [POSTS.0, POSTS.1] {
            let d = ((x - px).abs().max(y.abs()) - 2.7).max(0.0) * 0.5 + ((x - px).hypot(y) - 3.0).max(0.0) * 0.5;
            let f = (-d / 2.2).exp();
            w = w * (1.0 - 0.8 * f) + 0.32 * (d * 3.4).cos() * f;
        }
        let q = (x - SLAB_C[0], y - SLAB_C[1]);
        let (c, s) = (14.0_f64.to_radians().cos(), 14.0_f64.to_radians().sin());
        let (u, v) = ((c * q.0 + s * q.1).abs() - 8.8, (-s * q.0 + c * q.1).abs() - 5.6);
        let d = u.max(0.0).hypot(v.max(0.0));
        let f = (-d / 1.8).exp();
        h + 0.4 + w * (1.0 - 0.8 * f) + 0.3 * (d * 3.6).cos() * f
    };
    let water = move |p: V3| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let t = top(p[0], p[1]);
        let t = t + (h - 0.3 - t) * smoothstep(22.4, 23.8, r);
        0.75 * (p[2] - t)
    };
    Func(water, v(-24.0, -24.0, h - 0.6), v(24.0, 24.0, h + 1.4))
}

fn sculpt(cfg: &Cfg, h: f64, seed: u64) -> Result<(Manifold, f64)> {
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-24.4, -24.4, h - 0.9), v(24.4, 24.4, h + 46.0), cfg.vox(cfg.pick(0.125, 0.13)));
    f.add(river(h, seed), 0.0);
    f.apply_ops(&slab_ops(cfg, h));
    let mut steel = bridge_ops(cfg, h);
    steel.extend(lamp_ops(cfg, h));
    f.apply_ops(&steel);
    let bb = h + BEAM;
    let root = v(0.0, 0.0, bb) + v(0.0, 2.6, 11.4) * S;
    let mut g = f.like(); // the figure, on the same grid
    let mut wings = Vec::new();
    for s in [-1.0, 1.0] {
        for (fore, dz) in [(false, -1.6), (true, 0.0)] {
            wings.push(add(wing(cfg, root + v(s * 0.4, 0.0, dz), s, fore), 0.25));
        }
    }
    g.apply_ops(&wings);
    for s in [-1.0, 1.0] {
        // fur over the wing roots
        for i in 0..5 {
            let p = root + v(s * (0.9 + 0.55 * i as f64), 0.2 + 0.2 * i as f64, 3.2 - 1.6 * i as f64);
            let (out, across, fall) = (v(s * 0.9, 0.75, 0.25), v(0.0, 0.3, 1.0), v(s * 0.8, 0.3, -0.6));
            g.add(lock(cfg, p, out, 3.4, 0.7, across, fall, 0.5, 11, 0.1), 0.2);
        }
    }
    // and down the seam between them
    let seam: [(f64, &[f64]); 4] =
        [(-3.4, &[-0.8, 0.8]), (-1.4, &[-1.5, 0.0, 1.5]), (0.6, &[-0.8, 0.8]), (2.4, &[-1.5, 0.0, 1.5])];
    for (z, xs) in seam {
        for &x in xs {
            let p = root + v(x, 1.0 + 0.25 * x.abs(), z + 0.8);
            let (out, fall) = (v(x * 0.25, 0.9, -0.2), v(x * 0.1, 0.25, -1.0));
            g.add(lock(cfg, p, out, 3.5, 0.75, v(1.0, 0.0, 0.0), fall, 0.5, 11, 0.08), 0.18);
        }
    }
    g.apply_ops(&body_ops(cfg, h));
    g.apply_ops(&ruff(cfg, h, &mut rng));
    let (flesh, det, mut top) = head_ops(cfg, h, &mut rng);
    top -= h;
    g.apply_ops(&flesh);
    g.apply_ops(&det);
    f.merge(&g);
    let V3([lx, ly, _]) = LAMP;
    let mut moths = moth(cfg, v(lx - 0.55, ly - 0.75, h + 11.6), v(-0.6, -0.8, 0.0), v(0.0, 0.0, 1.0), 0.95);
    moths.extend(moth(cfg, v(lx + 0.9, ly - 0.2, h + 8.0), v(0.97, -0.2, 0.0), v(0.3, 0.0, 1.0), 0.85));
    moths.extend(moth(cfg, v(-10.6, -0.3, bb), v(0.0, 0.0, 1.0), v(0.5, 1.0, 0.0), 1.15));
    moths.extend(moth(cfg, v(14.2, 0.2, bb), v(0.0, 0.0, 1.0), v(-0.8, 0.6, 0.0), 1.0));
    moths.extend(moth(cfg, v(-13.9, 0.2, h + 6.6), v(-1.0, 0.0, 0.0), v(0.0, 0.3, 1.0), 1.0));
    f.apply_ops(&moths);
    f.map(|q, d| d.max(h - 0.6 - q[2]));
    f.map(|q, d| d.max((q[0].powi(2) + q[1].powi(2)).sqrt() - 23.8));
    f.fill_voids();
    Ok((common::largest(f.to_solid()?), top))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1966;
    let (_, h, _) = base_dims(DIAM);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let (mut m, top) = sculpt(cfg, h, seed)?;
    if !cfg.draft {
        // merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01);
    }
    figure(no_specks(&base.union(&m), 400)?, &[("top", top)])
}
