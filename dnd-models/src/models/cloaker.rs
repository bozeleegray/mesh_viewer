//! Cloaker, Large, 50 mm base: a lurker of the deep caves that hangs like a discarded cloak until someone walks
//! beneath it. It has just dropped open: reared upright, its mantle spread and curling forward to wrap its prey, the
//! fanged face glaring out of the lining, over the bones of the last traveller who mistook it for a cloak.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, Pair, M3, V3};
use crate::kits::anatomy::pelvis_ops;
use crate::kits::common::grain;
use crate::kits::litter::{lantern, shortsword};
use crate::kits::monster::num::arclen;
use crate::kits::monster::undead;
use crate::kits::parts::stalagmite;
use crate::kits::skeleton::{arm_ops, long_bone_ops, ribcage_ops, shoulder, spine_ops, thorax_spine};
use crate::kits::undead::spline;
use crate::mesh::{fill_voids, largest};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Field, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use rayon::prelude::*;
use std::f64::consts::PI;
use std::sync::Arc;

const ARC: f64 = 1.35;
const RAD: f64 = 20.4 / 0.975_723_357_826_659_1;
const HEM: [[f64; 2]; 6] = [[0.0, 5.0], [0.22, 1.6], [0.43, -0.3], [0.63, 1.4], [0.82, 6.5], [1.0, 15.0]];
const CROWN: [[f64; 2]; 3] = [[0.0, 32.5], [0.74, 39.5], [1.0, 26.5]];
const SHOULDER: [f64; 2] = [3.2, 31.0];
fn smooth(a: f64, b: f64, t: f64) -> f64 {
    let q = ((t - a) / (b - a)).clamp(0.0, 1.0);
    q * q * (3.0 - 2.0 * q)
}

/// Outline through the points pts, bowed by depth[i] in the middle of span i.
fn scallop(s: f64, pts: &[[f64; 2]], depth: &[f64]) -> f64 {
    let i = (pts.partition_point(|p| p[0] <= s).max(1) - 1).min(pts.len() - 2);
    let ([x0, z0], [x1, z1]) = (pts[i], pts[i + 1]);
    let t = (s - x0) / (x1 - x0);
    z0 + (z1 - z0) * t + depth[i] * 4.0 * t * (1.0 - t)
}

/// Distance to a finger ray from p to q, bowed outward, and the place along it (flattened coordinates).
fn ray_distance(a: f64, z: f64, p: [f64; 2], q: [f64; 2]) -> (f64, f64) {
    let e = [q[0] - p[0], q[1] - p[1]];
    let l = e[0].hypot(e[1]);
    let t = (((a - p[0]) * e[0] + (z - p[1]) * e[1]) / (l * l)).clamp(0.0, 1.0);
    let bow = 1.3 * (PI * t).sin();
    ((a - p[0] - e[0] * t + e[1] / l * bow).hypot(z - p[1] - e[1] * t - e[0] / l * bow), t)
}

/// A sample of the sheet: point, unit normal (toward the lining), half-thickness in front and behind, and the spacing
/// inside which the distance is to the tangent plane (0 at the border, which is rounded off).
#[derive(Clone, Copy, Default)]
struct Skin {
    p: V3,
    n: V3,
    front: f64,
    back: f64,
    gap: f64,
}

/// The sheet of hide, sampled on a grid of nu by nv, and for each cell of 1 mm the sample to start a search from.
struct Sheet {
    nu: usize,
    nv: usize,
    skin: Vec<Skin>,
    lo: V3,
    hi: V3,
    cells: [usize; 3],
    start: Vec<u32>,
}

const PAD: f64 = 5.0;
const FAR: f64 = 5.0;

impl Sheet {
    fn new(cfg: &Cfg, hh: f64, seed: u64) -> Sheet {
        let fine = if cfg.draft { 2 } else { 1 };
        let (nu, nv) = (721 / fine, 451 / fine);
        let uv = |k: usize| (2.0 * (k / nv) as f64 / (nu - 1) as f64 - 1.0, (k % nv) as f64 / (nv - 1) as f64);
        let sheet = |k: usize| {
            let (u, v1) = uv(k);
            let (s, side) = (u.abs(), if u < 0.0 { -1.0 } else { 1.0 });
            let top = scallop(s, &CROWN, &[-3.0, -1.6]);
            let mut hem = scallop(s, &HEM, &[0.6, 2.0, 2.4, 2.8, 3.0]);
            for (c, w, deep, sd) in
                [(0.34, 0.045, 3.4, 1.0), (0.72, 0.05, 4.0, -1.0), (0.53, 0.04, 2.6, -1.0), (0.9, 0.05, 3.0, 1.0)]
            {
                if side == sd {
                    hem += deep * (1.0 - (s - c).abs() / w).clamp(0.0, 1.0); // tears in the hem
                }
            }
            let z = top + (hem - top) * v1;
            // folds fan out from the shoulders
            let (da, dz) = ((RAD * ARC * u).abs() - SHOULDER[0], SHOULDER[1] + 5.0 - z);
            let psi = da.atan2(dz.max(0.5));
            let fan = smooth(0.22, 0.42, s) * smooth(0.98, 0.65, s) * smooth(0.1, 0.6, v1);
            let fold = 0.034 * da.hypot(dz) * fan * (31.0 * psi + 0.9 * side + 0.8 * (5.0 * psi).sin()).sin();
            let phi = ARC * u;
            let r = RAD - 7.5 + fold; // flattened arc: less deep than a true circle
            let y = 4.5 - r * (1.0 - phi.cos()) - 4.2 * (1.0 - v1).powi(2) * (1.0 - 0.6 * s * s) + 4.5 * v1 * v1
                - fold * phi.cos() * 0.6;
            v((RAD + 0.6 * fold) * phi.sin(), y, hh + z)
        };
        let at: Vec<V3> = (0..nu * nv).into_par_iter().map(sheet).collect();
        let slope = |k: usize, i: usize, n: usize, step: usize| {
            let (a, b) = (if i > 0 { k - step } else { k }, if i + 1 < n { k + step } else { k });
            (at[b] - at[a]) / ((b - a) / step) as f64
        };
        let normal = |k: usize| slope(k, k / nv, nu, nv).cross(slope(k, k % nv, nv, 1)).unit();
        let sign = if normal(nu / 2 * nv + nv / 2)[1] > 0.0 { -1.0 } else { 1.0 };
        // finger rays in flattened coordinates
        let mut rays = vec![([CROWN[1][0], CROWN[1][1]], 0.75), ([1.0, CROWN[2][1]], 0.65)];
        rays.extend(HEM[2..].iter().map(|&q| (q, 0.55)));
        // eye-spots down the back, and one great one on each wing
        let mut spots: Vec<_> = (0..6).map(|i| i as f64).map(|i| (4.6 + 0.4 * i, 28.0 - 4.0 * i, 1.45 - 0.13 * i)).collect();
        spots.push((15.5, 25.0, 2.6));
        let nz = Noise3::new(0.7, seed);
        let thick = cfg.pick(0.56, 0.66);
        let skin = |k: usize| {
            let (u, v1) = uv(k);
            let (s, p) = (u.abs(), at[k]);
            let (aa, z) = (RAD * ARC * s, p[2] - hh);
            let edge = smooth(0.0, 0.05, 1.0 - s) * smooth(0.0, 0.04, v1) * smooth(0.0, 0.04, 1.0 - v1);
            let mut both = thick;
            for &(q, w) in &rays {
                let (d, t) = ray_distance(aa, z, SHOULDER, [q[0] * RAD * ARC, q[1]]);
                both += w * (1.0 - 0.45 * t) * (-(d / 0.62).powi(2)).exp() * smooth(0.0, 0.12, t);
                for tk in [0.42, 0.74] {
                    both += 0.4 * w * (-(d / 0.8).powi(2) - ((t - tk) / 0.03).powi(2)).exp();
                    // knuckles
                }
            }
            let core = (-(aa / 4.3).powi(2)).exp() * smooth(0.0, 0.16, v1) * (1.0 - 0.55 * smooth(0.55, 1.0, v1));
            let grit = 0.05 * nz.at(v(p[0], p[1], z)) * edge;
            let plate = modulo((z + 0.10 * aa * aa) / 1.55, 1.0); // belly plates, each lapping the one below
            let plates = 0.34 * smooth(0.0, 0.25, plate) * (1.0 - 0.8 * plate) * smooth(5.2, 3.6, aa) * smooth(18.0, 16.0, z);
            let knob = modulo(z / 2.1, 1.0) - 0.5;
            let mut back = both + 2.5 * core + grit;
            back += 0.85 * (-(aa / 0.85).powi(2) - (knob / 0.24).powi(2)).exp() * smooth(31.0, 28.0, z) * smooth(4.0, 7.0, z);
            for &(sa, sz, sr) in &spots {
                let d = (aa - sa).hypot(z - sz) / sr;
                back += 0.42 * (-((d - 1.0) / 0.2).powi(2)).exp() + 0.55 * (1.0 - (d / 0.62).powi(2)).max(0.0).sqrt();
            }
            let border = k / nv == 0 || k / nv == nu - 1 || k % nv == 0 || k % nv == nv - 1;
            let gap = if border { 0.0 } else { 0.12 * fine as f64 };
            Skin { p, n: normal(k) * sign, front: both + 2.9 * core + grit + plates, back, gap }
        };
        let skin: Vec<Skin> = (0..nu * nv).into_par_iter().map(skin).collect();
        let lo = at.iter().fold(at[0], |a, &p| a.min(p)) - V3::splat(PAD);
        let hi = at.iter().fold(at[0], |a, &p| a.max(p)) + V3::splat(PAD);
        let cells = [0, 1, 2].map(|i| (hi[i] - lo[i]).ceil() as usize + 1);
        let sparse: Vec<usize> =
            (0..nu).step_by(8 / fine).flat_map(|i| (0..nv).step_by(8 / fine).map(move |j| i * nv + j)).collect();
        let nearest = |c: usize| {
            let (i, j, k) = (c / (cells[1] * cells[2]), c / cells[2] % cells[1], c % cells[2]);
            let p = lo + v(i as f64 + 0.5, j as f64 + 0.5, k as f64 + 0.5);
            sparse.iter().copied().min_by(|&a, &b| (at[a] - p).len().total_cmp(&(at[b] - p).len())).unwrap_or(0) as u32
        };
        let start = (0..cells.iter().product()).into_par_iter().map(nearest).collect();
        Sheet { nu, nv, skin, lo, hi, cells, start }
    }

    /// The sample at u in -1..1, v in 0..1.
    fn at(&self, u: f64, v: f64) -> Skin {
        let i = ((u + 1.0) / 2.0 * (self.nu - 1) as f64).round() as usize;
        self.skin[i * self.nv + (v * (self.nv - 1) as f64).round() as usize]
    }
}

/// `Sheet` as a shape.
struct Mantle(Arc<Sheet>);

impl Prim for Mantle {
    fn bbox(&self) -> (V3, V3) {
        (self.0.lo, self.0.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let m = &*self.0;
        let c = [0, 1, 2].map(|i| ((p[i] - m.lo[i]).max(0.0) as usize).min(m.cells[i] - 1));
        let first = m.start[(c[0] * m.cells[1] + c[1]) * m.cells[2] + c[2]] as usize;
        let far = |k: usize| {
            let d = p - m.skin[k].p;
            d.dot(d)
        };
        let mut best = (far(first), first);
        if best.0.sqrt() - m.skin[first].front.max(m.skin[first].back) > 5.0 {
            return FAR;
        }
        let around = |k: usize, reach: usize, step: usize| {
            let (i, j) = (k / m.nv, k % m.nv);
            let span = move |i: usize, n: usize| (i - (i / step).min(reach) * step..=(i + reach * step).min(n - 1)).step_by(step);
            span(i, m.nu).flat_map(move |i| span(j, m.nv).map(move |j| i * m.nv + j))
        };
        // a wide look first: between two folds the nearest sample can lie on the other side
        let closer = |best: (f64, usize), reach: usize, step: usize| {
            around(best.1, reach, step).map(|k| (far(k), k)).fold(best, |a, b| if b.0 < a.0 { b } else { a })
        };
        best = closer(closer(best, 4, 8), 2, 4);
        for step in [8, 4, 2, 1] {
            loop {
                let near = closer(best, 1, step);
                if near.1 == best.1 {
                    break;
                }
                best = near;
            }
        }
        // the four nearest samples
        let mut four = [(f64::INFINITY, 0); 4];
        for k in around(best.1, 2, 1) {
            let d = (far(k), k);
            if d.0 < four[3].0 {
                four[3] = d;
                (1..4).rev().for_each(|i| {
                    if four[i].0 < four[i - 1].0 {
                        four.swap(i, i - 1)
                    }
                });
            }
        }
        let s = m.skin[four[0].1];
        let h = (p - s.p).dot(s.n);
        let (mut sum, mut t) = (0.0, 0.0);
        for (d, k) in four {
            let w = 1.0 / (d.sqrt() + 0.02).powi(2);
            sum += w;
            t += w * if h > 0.0 { m.skin[k].front } else { m.skin[k].back };
        }
        let lat = (four[0].0 - h * h).max(0.0).sqrt(); // past the edge of the sheet: round it off
        h.hypot((lat - s.gap).max(0.0)) - t / sum
    }
}

/// Eyes, brows, nostrils, maw, tongue and head lobes on the upper lining.
fn face(cfg: &Cfg, f: &mut Field, mm: &Sheet) {
    let Skin { p: c, n: ff, .. } = mm.at(0.0, 0.27);
    let ff = v(0.0, ff[1], ff[2]).unit();
    let xx = v(1.0, 0.0, 0.0);
    let uu = ff.cross(xx).unit();
    let uu = if uu[2] > 0.0 { uu } else { -uu };
    let pp = |x: f64, d: f64, u: f64| c + xx * x + ff * d + uu * u;
    let rf = M3([xx, ff, uu]);
    f.add(Ellipsoid(pp(0.0, 0.6, 0.0), v(6.6, 4.0, 7.4), rf), 1.6); // the head swelling out of the lining
    f.add(Ellipsoid(pp(0.0, 2.6, -3.2), v(4.9, 2.6, 3.8), rf), 1.2); // muzzle
    let on = |f: &Field, x: f64, u: f64, off: f64| {
        let p = f.surface_point(pp(x, 0.5, u), ff, 9.0);
        p.map_or(pp(x, 3.0, u), |p| p) + ff * off
    };
    let nz = Noise3::new(0.8, 91);
    let leathery = |p: V3, d: f64| {
        let face = d.abs() < 0.6 && (p[0] / 6.5).powi(2) + (p[2] - c[2]).powi(2) / 75.0 < 1.0;
        if face {
            d + 0.09 * nz.at(p)
        } else {
            d
        }
    };
    f.map(leathery);
    let mu = |t: f64, k: f64| [4.0 * k * t.cos(), -3.4 + 2.5 * k * t.sin() + 0.05 * (4.0 * t.cos()).powi(2)];
    let lip = linspace(0.0, 2.0 * PI, 49).map(|t| mu(t, 1.0)).map(|[x, u]| on(f, x, u, 0.0)).collect::<Vec<_>>();
    let deep = lip.iter().map(|&p| (p - c).dot(ff)).sum::<f64>() / lip.len() as f64;
    let mut eyes = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        eyes[sx] = on(f, sx * 2.95, 2.6, 0.0);
    }
    f.sub(Ellipsoid(pp(0.0, deep, -3.1), v(3.9, 3.4, 2.45), rf), 0.35);
    f.add(Tube::new(&lip, &vec![cfg.pick(0.42, 0.55); 49], false), 0.4);
    for (j, u0) in [5.6, 6.8, 7.9].into_iter().enumerate() {
        // furrows across the forehead
        let q = linspace(-2.9 + 0.3 * j as f64, 2.9 - 0.3 * j as f64, 15)
            .map(|x| on(f, x, u0 - 0.12 * x.abs().powf(1.6) + 0.15 * (2.3 * x + j as f64).sin(), 0.0))
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &linspace(-1.0, 1.0, 15).map(|tt| 0.34 - 0.2 * tt.powi(2)).collect::<Vec<_>>(), false), 0.35);
    }
    // tongue
    let tq = spline(
        &[
            pp(0.2, deep - 2.6, -4.2),
            pp(0.1, deep - 0.6, -4.3),
            pp(-0.5, deep + 0.9, -5.0),
            pp(-0.9, deep + 1.7, -6.6),
            pp(-0.3, deep + 2.5, -7.6),
        ],
        6,
    );
    f.add(Tube::new(&tq, &linspace(0.95, cfg.pick(0.42, 0.55), tq.len()).collect::<Vec<_>>(), false), 0.15);
    // interlocking fangs
    for (up, n) in [(true, 8), (false, 7)] {
        for j in 0..n {
            let t = (24.0_f64.to_radians() + 132.0_f64.to_radians() * j as f64 / (n - 1) as f64) * (if up { 1.0 } else { -1.0 });
            let [x, u] = mu(t, 0.93);
            let i = (modulo(t, 2.0 * PI) / (2.0 * PI) * 48.0).round() as usize;
            let dd = (lip[i] - c).dot(ff);
            let big = if (up && [2, 5].contains(&j)) || (!up && [1, 5].contains(&j)) { 1.0 } else { 0.0 };
            let ln = (1.25 + 0.95 * big) * (if up { 1.0 } else { 0.95 });
            let a = pp(x, dd - 0.1, u);
            let b = pp(x * 0.93, dd + 0.05, u - (if up { ln } else { -ln }));
            f.add(Cone(a, b, cfg.pick(0.36, 0.5) + 0.1 * big, cfg.tip(0.12)), 0.06);
        }
    }
    for sx in [-1.0, 1.0] {
        let e = eyes[sx];
        let tilt = rf * rot(0.0, -sx * 24.0, 0.0);
        f.sub(Ellipsoid(e + ff * 0.1, v(2.15, 1.1, 1.45), tilt), 0.2);
        let ball = e - ff * 0.7;
        f.add(Sphere(ball, 1.55), 0.04);
        if !cfg.fdm {
            f.sub(Ellipsoid(ball + ff * 1.55 - xx * 0.1 * sx, v(0.2, 0.32, 1.0), rf), 0.03);
            // slit pupil
        }
        // brow above, a bag of skin below
        let bq = spline(
            &[
                on(f, sx * 0.75, 1.7, 0.1),
                on(f, sx * 1.8, 3.5, 0.35),
                on(f, sx * 3.5, 4.9, 0.3),
                on(f, sx * 5.2, 5.0, 0.0),
                on(f, sx * 6.0, 4.1, -0.3),
            ],
            6,
        );
        f.add(
            Tube::new(
                &bq,
                &linspace(0.0, 1.0, bq.len()).map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.42, 0.7, 0.32])).collect::<Vec<_>>(),
                false,
            ),
            0.5,
        );
        let lq = spline(&[on(f, sx * 1.5, 1.0, -0.05), on(f, sx * 3.0, 0.85, 0.0), on(f, sx * 4.7, 2.1, -0.1)], 6);
        f.add(Tube::new(&lq, &vec![0.36; lq.len()], false), 0.25);
        f.sub(Ellipsoid(on(f, sx * 0.62, 0.1, 0.0), v(0.22, 0.5, 0.55), rf * rot(0.0, sx * 25.0, 0.0)), 0.08); // nostril
                                                                                                               // wrinkles running
                                                                                                               // from the nose
                                                                                                               // round the maw
        let wq = spline(
            &[
                on(f, sx * 1.2, 0.0, -0.05),
                on(f, sx * 3.4, -0.3, 0.0),
                on(f, sx * 5.1, -1.7, -0.05),
                on(f, sx * 5.4, -4.0, -0.15),
            ],
            6,
        );
        f.add(Tube::new(&wq, &vec![0.42; wq.len()], false), 0.3);
        // head lobe: a flattened horn of flesh curling forward, like a manta ray's
        let hq = spline(&[pp(sx * 3.6, 0.0, 6.0), pp(sx * 4.6, 1.8, 8.6), pp(sx * 4.4, 4.4, 9.8), pp(sx * 3.5, 6.6, 8.8)], 7);
        for off in [-0.45, 0.45] {
            f.add(
                Tube::new(
                    &hq.iter().map(|&p| p + xx * off).collect::<Vec<_>>(),
                    &linspace(0.0, 1.0, hq.len())
                        .map(|t| interp(t, &[0.0, 0.35, 1.0], &[1.3, 1.0, cfg.pick(0.45, 0.55)]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.35,
            );
        }
    }
}

fn claws(cfg: &Cfg, f: &mut Field, mm: &Sheet) {
    for sx in [-1.0, 1.0] {
        for (s, vv, d, ln, r) in [
            (0.74, 0.0, v(sx * 0.15, -0.55, 0.85), 3.6, 0.75),
            (1.0, 0.0, v(-sx * 0.1, -0.9, 0.35), 2.6, 0.62),
            (1.0, 1.0, v(-sx * 0.3, -0.9, -0.45), 2.6, 0.62),
            (0.82, 1.0, v(0.0, -0.75, -0.65), 2.2, 0.58),
        ] {
            let p = mm.at(sx * s, vv).p;
            let d = d.unit();
            let hook = v(0.0, -0.8, -0.6).unit();
            let q = spline(
                &[
                    p - d * 0.8,
                    p + d * (0.45 * ln),
                    p + d * (0.8 * ln) + hook * (0.22 * ln),
                    p + d * (0.95 * ln) + hook * (0.5 * ln),
                ],
                5,
            );
            f.add(Sphere(p, r * 1.25), 0.4); // knuckle
            f.add(
                Tube::new(
                    &q,
                    &linspace(0.0, 1.0, q.len())
                        .map(|t| interp(t, &[0.0, 0.5, 1.0], &[r, 0.75 * r, cfg.pick(0.16, 0.5)]))
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.1,
            );
        }
    }
}

fn tail(cfg: &Cfg, f: &mut Field, hh: f64) {
    let zz = |z: f64| hh + z;
    let qq = spline(
        &[
            v(0.0, 5.6, zz(20.0)),
            v(0.0, 7.4, zz(14.0)),
            v(0.0, 10.4, zz(8.2)),
            v(1.2, 14.0, zz(3.4)),
            v(5.5, 18.0, zz(1.5)),
            v(12.0, 17.2, zz(1.3)),
            v(17.6, 12.0, zz(1.2)),
            v(20.3, 5.0, zz(1.2)),
            v(20.2, -2.5, zz(1.8)),
            v(18.6, -7.5, zz(4.6)),
            v(17.4, -9.6, zz(8.4)),
            v(16.0, -12.0, zz(11.2)),
        ],
        26,
    );
    let s = arclen(&qq);
    let r: Vec<f64> = s
        .iter()
        .map(|s1| s1 / s[s.len() - 1])
        .map(|t| {
            let r = (2.5 * (1.0 - t).max(0.0).powf(0.9) + 0.62) * (0.3 + 0.7 * smooth(0.0, 0.2, t)); // it grows out of the spine
            r * (1.0 + 0.2 * (PI * modulo(38.0 * t.powf(0.85), 1.0)).sin().powf(0.6) - 0.1)
        })
        .collect();
    let mut first = true;
    for p in undead::tube_chunks(&qq, &r, 60, false) {
        f.add(p, if first { 0.9 } else { 0.02 });
        first = false;
    }
    let d = (qq[qq.len() - 1] - qq[qq.len() - 8]).unit();
    let e = qq[qq.len() - 1];
    f.add(Ellipsoid(e + d * 0.2, v(1.15, 1.15, 1.15), M3::ID), 0.3); // venom bulb
    f.add(Cone(e + d * 0.4, e + d * 4.2 + v(0.0, 0.0, -0.9), 0.85, cfg.tip(0.14)), 0.2);
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    for g in [-1.0, 1.0] {
        // barbs swept back
        f.add(Cone(e + d * 1.0, e - d * 0.9 + sd * (g * 1.9), cfg.pick(0.5, 0.58), cfg.tip(0.14)), 0.12);
    }
}

/// The last victim: a skeleton on its back, head to the cloaker's right, one arm flung out to its sword.
fn remains(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let gg = hh + 0.25;
    let (xx, zv) = (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    // body frame: local z (towards the head) -> along, local -y (front) -> up
    let yaw = 10.0;
    let mut rbb = rot(0.0, 0.0, yaw) * M3([v(0.0, -1.0, 0.0), -zv, -xx]);
    if rbb.0[0].cross(rbb.0[1]).dot(rbb.0[2]) < 0.0 {
        rbb.0[0] = -rbb.0[0];
    }
    let al = rbb.0[2]; // towards the head
    let lat = rbb.0[0];
    let ch = v(-3.0, -14.6, gg + 1.9);
    let mut ops = ribcage_ops(cfg, ch, rbb, 0.95, 0.34, 0.0);
    let pc = ch - al * 6.9 + v(0.0, 0.0, -0.9);
    let (pv, pelvis) = pelvis_ops(cfg, pc, rbb, 0.95);
    let mut back = vec![pelvis.sacrum_top];
    back.extend(thorax_spine(ch, rbb, 0.95));
    back.push(ch + al * 4.4 - zv * 0.9);
    ops.extend(spine_ops(cfg, &back, -zv, 0.72, 0.42, 0.62));
    ops.extend(pv);
    let sk = ch + al * 6.6 + v(0.0, -0.3, 0.2);
    let rs = rbb * rot(0.0, 0.0, -38.0) * rot(-10.0, 0.0, 0.0);
    ops.extend(undead::skull_ops(cfg, sk, rs, 0.98, 24.0, true).0);
    for sx in [-1.0, 1.0] {
        let hp = pelvis.hips[sx];
        let front = (lat * sx)[1] < 0.0;
        let an;
        let kn;
        if front {
            kn = v(hp[0] + 6.0, hp[1] - 1.6, gg + 4.6);
            an = v(hp[0] + 10.0, hp[1] - 0.6, gg + 0.6);
        } else {
            kn = v(hp[0] + 6.8, hp[1] + 1.4, gg + 0.7);
            an = v(hp[0] + 13.0, hp[1] + 1.6, gg + 0.6);
        }
        let side = lat * sx;
        ops.extend(long_bone_ops(cfg, hp, kn, 0.6, side, "head", "condyle"));
        ops.extend(long_bone_ops(cfg, kn, an, 0.52, side, "plateau", "knob"));
        ops.extend(long_bone_ops(cfg, kn + side * 0.7, an + side * 0.5, 0.36, side, "knob", "knob"));
        let up = if front { 0.35 } else { 1.0 }; // the bent leg's foot is planted, the other falls open
        let fo = v(1.0 - 0.8 * up, if front { -0.55 } else { 0.35 }, up).unit();
        ops.push(add(Ellipsoid(an + fo * 0.25, v(0.75, 0.6, 0.6), M3::ID), 0.2));
        for j in 0..5 {
            let o = side * (0.32 * (j as f64 - 2.0));
            let k = an + fo * 0.3 + o;
            ops.push(add(
                Tube::new(&[k, k + fo * 1.5 + o * 0.5, k + fo * 2.5 + o * 0.7], &vec![undead::rf(cfg, 0.27); 3], false),
                0.06,
            ));
        }
        let ss = shoulder(ch, rbb, 0.95, sx);
        // reaching out along the floor
        let ee;
        let ww;
        if front {
            (ee, ww) = (v(ss[0] - 2.2, ss[1] - 3.2, gg + 0.7), v(ss[0] + 1.6, ss[1] - 5.6, gg + 0.55));
        } else {
            // thrown up over the chest
            (ee, ww) = (v(ss[0] + 2.4, ss[1] + 3.4, gg + 0.8), v(ss[0] + 7.2, ss[1] + 3.6, gg + 0.6));
        }
        ops.extend(arm_ops(cfg, ss, ee, ww, side, 0.48));
        let fd = (ww - ee).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let sd = zv.cross(fd);
        ops.push(add(Ellipsoid(ww + fd * 0.6, v(0.75, 0.75, 0.45), M3::ID), 0.15));
        for j in 0..5 {
            let a = (-38.0 + 19.0 * j as f64).to_radians();
            let dd = fd * a.cos() + sd * a.sin();
            let k = ww + fd * 0.8 + dd * 1.5;
            ops.push(add(
                Tube::new(&[ww + fd * 0.7, k + zv * 0.15, k + dd * 1.5 - zv * 0.15], &vec![undead::rf(cfg, 0.27); 3], false),
                0.05,
            ));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7878;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.16, 0.163));
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 45.0), h);
    let mm = Arc::new(Sheet::new(cfg, hh, seed));
    f.add(Mantle(mm.clone()), 0.0);
    face(cfg, &mut f, &mm);
    claws(cfg, &mut f, &mm);
    tail(cfg, &mut f, hh);
    let clip = |g: &mut Field| {
        g.floor(hh - 0.6);
        g.within(r_top - 0.3);
    };
    clip(&mut f);
    let head_top = CROWN[0][1];
    let fig = f.to_solid()?;
    // cave floor
    let mut rng = Rng::new(seed);
    let nz = Arc::new(Noise3::new(0.9, seed + 5));
    let mut gops = vec![
        add(stalagmite(-13.0, 15.6, hh, 11.0, 0.62, seed), 0.0),
        add(stalagmite(-18.6, 9.6, hh, 5.0, 0.45, seed + 1), 0.3),
        add(stalagmite(-6.6, 19.2, hh, 4.6, 0.42, seed + 2), 0.3),
    ];
    for _ in 0..46 {
        let (a, d, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(16.5, 22.5), rng.uniform(0.4, 1.15));
        if (a.sin() * d) < -9.0 && (a.cos() * d).abs() < 18.0 {
            // keep the remains clear
            continue;
        }
        gops.push(add(
            Displace(
                Ellipsoid(
                    v(d * a.cos(), d * a.sin(), hh + 0.15),
                    v(q * 1.25, q, q * 0.8),
                    rot(0.0, 0.0, rng.uniform(0.0, 180.0)),
                ),
                grain([(0.16, &nz)]),
                0.16,
            ),
            0.12,
        ));
    }
    gops.extend(shortsword(cfg, v(-4.6, -20.9, hh + 0.62), v(8.6, -20.2, hh + 0.5)));
    gops.extend(lantern(cfg, v(-16.6, -6.0, hh + 1.75), 62.0));
    gops.extend(remains(cfg, hh));
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 15.0), cfg.vox(0.12));
    g.apply_ops(&gops);
    clip(&mut g);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let m = base.union(&g.to_solid()?).union(&fig);
    let m = largest(m).simplify(cfg.vox(0.004));
    figure(fill_voids(&m)?, &[("head_top", head_top)])
}
