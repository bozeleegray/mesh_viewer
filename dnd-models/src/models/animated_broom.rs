//! Animated Broom, Small (on a 25 mm base): a besom that was told to fetch water and never told to stop.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::loft::{curve, curve3, row, Loft};
use crate::kits::monster::num::{arclen, gradient, Cells};
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::axes;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const WATER: f64 = 1.15;
const STEP1: f64 = 2.7;
const STEP2: f64 = 5.0;
const HIP: V3 = v(0.3, 3.9, 13.6);
const FALL: V3 = v(-2.9, -8.0, WATER);
const GNOME: V3 = v(4.6, -5.2, WATER);
static BK: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(-0.9, -4.3, 21.4), r: axes(v(-0.22, -0.82, -0.52).unit(), v(0.0, 0.0, 1.0)), s: 1.0 });
fn steps(cfg: &Cfg, g: &mut Field, seed: u64) {
    let cfg = *cfg;
    let stone = |y0: f64, top: f64, joints: [f64; 2]| {
        let (n1, n2) = (Noise3::new(2.6, seed), Noise3::new(0.7, seed + 1));
        let fn_ = move |p: V3| {
            // hollowed by feet
            let wear = 0.28 * (-((p[0] + 0.3) / 4.0).powi(2)).exp() * (1.6 - 0.4 * (p[1] - y0)).clamp(0.0, 1.0);
            let lump = 0.16 * n1.at(p) + cfg.pick(0.07, 0.03) * n2.at(p);
            let mut d = smax(p[2] - top + wear + lump, y0 + 0.12 * n1.at(v(p[0], 3.0, p[2])) - p[1] + lump, 0.45);
            for x in joints {
                let q = (p[0] - x - 0.25 * n1.at(v(3.0, p[1], p[2]))).abs();
                d = d + 0.3 * (1.0 - q / cfg.pick(0.2, 0.3)).clamp(0.0, 1.0);
            }
            d * 0.8
        };
        Func(fn_, v(-12.6, y0 - 0.6, -0.7), v(12.6, 12.6, top + 0.8))
    };
    g.add(stone(0.9, STEP1, [-5.6, 4.3]), 0.0);
    g.add(stone(6.0, STEP2, [-3.1, 6.2]), 0.0);
}

fn flood(g: &mut Field, seed: u64) {
    let n1 = Noise3::new(3.2, seed + 5);
    let fn_ = move |at: V3| {
        let mut h = WATER + 0.13 * n1.at(v(at[0], at[1], 0.0));
        for (c, a, p, s) in [(FALL, 0.26, 1.55, 6.5), (GNOME, 0.12, 1.2, 4.0)] {
            let r = (at[0] - c[0]).hypot(at[1] - c[1]);
            h += a * (2.0 * PI * r / p).cos() * (-r / s).exp();
        }
        h -= 0.75 * ((at[0].hypot(at[1]) - 10.7) / 1.3).clamp(0.0, 1.0).powi(2);
        (at[2] - h) * 0.8
    };
    g.add(Func(fn_, v(-12.6, -12.6, -0.7), v(12.6, 12.6, WATER + 0.7)), 0.0);
    // water running off the steps
    for [x, w] in [[-4.2, 0.9], [1.9, 1.1], [7.6, 0.8]] {
        g.add(
            Loft::new(
                &[
                    [x, 3.6, STEP1 - 0.12, w * 0.7, 0.22, 0.4],
                    [x + 0.2, 1.7, STEP1 - 0.1, w, 0.26, 0.4],
                    [x + 0.1, 0.75, STEP1 - 0.7, w, 0.3, 0.4],
                    [x, 0.45, 1.4, w * 1.2, 0.35, 0.4],
                    [x, -0.2, WATER - 0.1, w * 1.5, 0.25, 0.4],
                ],
                Some(v(0.0, -0.5, 1.0)),
                16,
            ),
            0.3,
        );
    }
}

/// Crown thrown up where the water lands.
fn splash(cfg: &Cfg, g: &mut Field, rng: &mut Rng) {
    let m = cfg.choose(11, 7);
    g.add(Ellipsoid(FALL, v(2.0, 1.9, 0.65), M3::ID), 0.5);
    for j in 0..m {
        let a = 2.0 * PI * (j as f64 + rng.uniform(-0.2, 0.2)) / m as f64;
        let o = v(a.cos(), a.sin(), 0.0);
        let mut ln = rng.uniform(1.2, 2.3);
        let p = FALL + o * 1.5 - v(0.0, 0.0, 0.2);
        if (p + o * 1.5)[0].hypot((p + o * 1.5)[1]) > 11.4 {
            ln = 1.0;
        }
        let q = p + o * 0.45 * ln + v(0.0, 0.0, ln);
        let t = q + o * 0.35 + v(0.0, 0.0, 0.15);
        g.add(limb(&[p, p + o * 0.15 * ln + v(0.0, 0.0, 0.55 * ln), q], &[0.75, 0.48, cfg.pick(0.32, 0.56)], 5), 0.35);
        g.add(Sphere(t, cfg.pick(0.42, 0.6)), 0.12);
    }
}

/// Pole round a curve with lengthwise grain, which parts round its knots (place along it, angle, size).
#[derive(Clone)]
struct Wood {
    c: Vec<V3>,
    r: Vec<f64>,
    /// Frames: front, side, along the pole.
    m: Vec<M3>,
    s: Vec<f64>,
    cells: Arc<Cells>,
    phase: Vec<f64>,
    grain: f64,
    lines: f64,
    knots: Vec<[f64; 3]>,
}

impl Wood {
    /// `pts`: x, y, z, radius of the pole.
    fn new(pts: &[[f64; 4]], n: usize, seed: u64, grain: f64, lines: f64, knots: &[[f64; 3]]) -> Wood {
        let q = curve(pts, n);
        let c: Vec<V3> = q.iter().map(|a| v(a[0], a[1], a[2])).collect();
        let mut u = v(0.0, -1.0, 0.0);
        let frame = |t: V3| {
            let t = t.unit();
            u = (u - t * u.dot(t)).unit();
            M3([u, t.cross(u), t])
        };
        Wood {
            m: gradient(&c).into_iter().map(frame).collect(),
            r: q.iter().map(|a| a[3]).collect(),
            s: arclen(&c),
            cells: Arc::new(Cells::new(&c, 0.6)),
            phase: Rng::new(seed).uniforms(0.0, 6.28, 6),
            c,
            grain,
            lines,
            knots: knots.to_vec(),
        }
    }
    fn index(&self, t: f64) -> usize {
        (t * (self.c.len() - 1) as f64).round_ties_even() as usize
    }
    fn wide(&self) -> V3 {
        V3::splat(self.r.iter().copied().fold(0.0, f64::max) + 1.2)
    }
}

impl Prim for Wood {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.c.iter().fold((self.c[0], self.c[0]), |(a, b), &p| (a.min(p), b.max(p)));
        (lo - self.wide(), hi + self.wide())
    }
    fn at(&self, p: V3) -> f64 {
        let [(i, _)] = self.cells.nearest::<1>(p);
        let q = p - self.c[i];
        let V3([x, y, t]) = self.m[i].inv(q);
        let a = y.atan2(x);
        let (r, ph, len) = (self.r[i], &self.phase, self.s[self.s.len() - 1]);
        let si = self.s[i] + t.clamp(-0.2, 0.2);
        let mut w = a + 0.18 * (0.8 * si + ph[0]).sin() + 0.1 * (1.9 * si + ph[1]).sin();
        let mut bump = 0.0;
        for [kt, ka, ks] in &self.knots {
            let da = modulo(a - ka + PI, 2.0 * PI) - PI;
            let (dx, dy) = (da * r, si - kt * len);
            let e = (-(dx * dx + 0.6 * dy * dy) / (ks * ks)).exp();
            w += 0.4 * (3.0 * da).tanh() * e;
            bump += 0.45 * ks * e;
        }
        let g = (0.5 * self.lines * w + 0.35 * (1.1 * si + ph[2]).sin()).sin().abs();
        let deep = 0.55 + 0.45 * (0.9 * si + 3.0 * a + ph[3]).sin();
        (q.len() - r - bump + self.grain * (1.0 - g).powi(2) * (0.6 + deep)) * 0.85
    }
}

fn over(p: V3, r: f64) -> [f64; 4] {
    [p[0], p[1], p[2], r]
}

/// A leg: a bundle of twigs along a curve, spreading at the foot. rs: bundle radius along it; toe: drift of the tips.
fn brush(cfg: &Cfg, f: &mut Field, rng: &mut Rng, pts: &[V3], rs: &[f64], n: usize, r_tw: f64, floor: f64, toe: f64, s: f64) {
    let m = 13;
    let cc = curve3(pts, m);
    let rr = linspace(0.0, 1.0, m).map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs)).collect::<Vec<_>>();
    f.add(
        limb(
            &(0..m - 1).step_by(2).map(|i| cc[i]).collect::<Vec<_>>(),
            &(0..m - 1).step_by(2).map(|i| (rr[i] * 0.72).max(0.3)).collect::<Vec<_>>(),
            4,
        ),
        0.1,
    );
    let tt = gradient(&cc);
    let ff = tt.iter().copied().map(|t| axes(t, v(0.0, 1.0, 0.0))).collect::<Vec<_>>();
    for j in 0..n {
        let rim = (j as f64) < 0.72 * n as f64;
        let q = if rim { rng.uniform(0.92, 1.02) } else { rng.uniform(0.05, 0.75).sqrt() };
        let a = if rim { 2.0 * PI * (j as f64 + rng.uniform(-0.25, 0.25)) / (0.72 * n as f64) } else { rng.uniform(0.0, 6.28) };
        let tw = rng.uniform(-0.25, 0.25);
        let mut pp = Vec::new();
        let end = rng.uniform(0.9, 1.0);
        for i in (0..m).step_by(2) {
            let t = i as f64 / (m as f64 - 1.0);
            let i2 = t * end * (m as f64 - 1.0);
            let k = (i2 as usize).min(m - 2);
            let w = i2 - k as f64;
            let (c, r) = (cc[k] * (1.0 - w) + cc[k + 1] * w, rr[k] * (1.0 - w) + rr[k + 1] * w);
            let mm = ff[k];
            let aa = a + tw * t;
            pp.push(c + (mm.0[0] * aa.cos() + mm.0[1] * aa.sin()) * r * q);
        }
        let o = (pp[pp.len() - 1] - cc[cc.len() - 1] + V3::splat(1e-6)).unit();
        let mut end =
            pp[pp.len() - 1] + v(o[0], o[1], 0.0) * rng.uniform(0.0, 0.7) * s + v(0.0, toe, 0.0) * rng.uniform(0.3, 1.0);
        end[2] = end[2].max(floor + 0.1);
        *pp.last_mut().unwrap() = end;
        let r0 = r_tw * rng.uniform(0.92, 1.2);
        f.add(limb(&pp, &[r0, r0, r0, r0 * 0.95, cfg.pick(if s >= 1.0 { 0.31 } else { 0.3 }, 0.52)], 3), 0.03);
    }
}

fn broom(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) -> Wood {
    // legs: the twigs have parted in two
    let (tw, n) = (cfg.pick(0.36, 0.56), cfg.choose(50, 22));
    brush(
        cfg,
        f,
        rng,
        &[HIP + v(-0.3, 0.0, 0.6), HIP + v(-0.95, -0.35, -2.0), v(-2.3, 1.9, 8.0), v(-3.0, 1.9, 5.4), v(-3.3, 2.5, STEP1 + 0.1)],
        &[1.15, 1.35, 1.4, 1.65, 2.5],
        n,
        tw,
        STEP1,
        -1.2,
        1.0,
    );
    brush(
        cfg,
        f,
        rng,
        &[HIP + v(0.3, 0.0, 0.6), HIP + v(0.95, 0.35, -2.0), v(2.7, 5.6, 9.6), v(3.4, 7.3, 7.2), v(3.7, 8.1, STEP2 + 0.1)],
        &[1.15, 1.35, 1.35, 1.55, 2.2],
        n,
        tw,
        STEP2,
        -0.8,
        1.0,
    );
    f.add(Ellipsoid(HIP + v(0.0, 0.0, -1.4), v(2.0, 1.5, 2.0), M3::ID), 0.3);
    for (sx, z, ln) in [(-1.0, -3.0, 2.0), (1.0, -2.4, 1.9), (1.0, -5.0, 1.5), (-1.0, -5.4, 1.6)] {
        // snapped twigs
        let p = HIP + v(sx * (1.3 - 0.1 * z), 0.2, z);
        let q = p + v(sx * ln * 0.6, -0.3, -ln * 0.3);
        f.add(yokai::rod(cfg, &[p, q, q + v(sx * 0.2, -0.2, -ln * 0.55)], &[0.34, 0.33, 0.31], 3), 0.08);
    }
    // binding: a rope wound four times round the hips, its ends hanging
    for (i, z) in [1.05, 0.4, -0.25, -0.9].into_iter().enumerate() {
        let r = 1.62 + 0.09 * i as f64;
        let pts = linspace(0.0, 2.0 * PI, 40)
            .map(|t| HIP + v(r * 1.12 * t.cos(), r * t.sin(), z + 0.12 * (t + i as f64).sin()))
            .collect::<Vec<_>>();
        f.add(limb(&pts, &vec![cfg.pick(0.4, 0.5); 2], 1), 0.03);
        if !cfg.fdm {
            for j in 0..39 {
                // lay of the rope
                let e = pts[j] - HIP - v(0.0, 0.0, z);
                let o = v(e[0], e[1], 0.0).unit();
                let tn = v(-o[1], o[0], 0.0);
                let c = pts[j] + o * 0.42;
                f.sub(Cone(c - v(0.0, 0.0, 0.3) - tn * 0.13, c + v(0.0, 0.0, 0.3) + tn * 0.13, 0.09, 0.09), 0.04);
            }
        }
    }
    f.add(Cone(HIP + v(0.0, 0.0, 0.2), HIP + v(0.0, 0.0, 1.3), 1.55, 1.25), 0.1);
    let kn = HIP + v(0.6, -1.95, -0.1);
    f.add(Ellipsoid(kn, v(0.85, 0.6, 0.7), rot(0.0, 25.0, 0.0)), 0.08);
    for [dx, ln] in [[-0.5, 2.6], [0.75, 3.4]] {
        f.add(
            yokai::rod(
                cfg,
                &[kn, kn + v(dx, -0.45, -0.9), kn + v(dx * 1.5, -0.3, -ln), kn + v(dx * 1.9, -0.5, -ln - 0.7)],
                &[0.38, 0.37, 0.36, 0.42],
                5,
            ),
            0.06,
        );
    }
    // handle
    let w = Wood::new(
        &[
            over(HIP + v(0.0, 0.0, -1.0), 1.1),
            over(HIP + v(0.1, 0.5, 2.2), 1.05),
            over(v(0.0, 5.0, 19.0), 1.2),
            over(v(0.75, 5.3, 22.0), 1.15),
            over(v(0.45, 4.6, 24.6), 1.45),
            over(v(-0.1, 3.7, 26.6), 1.85),
            over(v(-0.3, 3.0, 28.0), 1.3),
        ],
        160,
        seed,
        cfg.pick(0.13, 0.07),
        cfg.pick(11.0, 7.0),
        &[[0.3, 2.2, 0.6], [0.53, -1.2, 0.7]],
    );
    let cc = &w.c;
    f.add(w.clone(), 0.12);
    let at = w.index(0.53);
    let (c, M3([u, vv, t])) = (w.c[at], w.m[at]); // cut-off branch
    let d = (-vv * 1.2_f64.sin() + u * 1.2_f64.cos() + t * 0.6).unit();
    f.add(limb(&[c, c + d * 1.6, c + d * 2.3], &[0.75, 0.6, 0.55], 4), 0.25);
    // the face: two knotholes and a split in the burl
    let at = cc.len() - 26;
    let M3([front, _, t]) = w.m[at];
    let back = -front;
    let ff = Local { c: cc[at], r: M3([back.cross(t), back, t]), s: 1.0 };
    for s in [-1.0, 1.0] {
        let o = (ff.r * v(s * 0.42, -1.0, 0.0)).unit();
        let e = ff.c + ff.r * v(0.0, 0.0, 0.1) + o * 1.62;
        f.add(Ring(e, o.unit(), 0.66, cfg.pick(0.24, 0.32)), 0.15);
        f.sub(Sphere(e + o * 0.3, 0.62), 0.06);
        f.add(Sphere(e - o * 0.22, 0.3), 0.02);
        // brow
        f.add(
            limb(
                &[ff.p(v(s * 0.12, -2.0, 0.62)), ff.p(v(s * 0.85, -1.85, 1.05)), ff.p(v(s * 1.6, -1.05, 1.35))],
                &[cfg.pick(0.31, 0.5), cfg.pick(0.36, 0.55), cfg.pick(0.31, 0.5)],
                5,
            ),
            0.15,
        );
    }
    // stub of a nose
    f.add(
        limb(
            &[ff.p(v(0.0, -1.6, 0.1)), ff.p(v(0.05, -2.2, -0.35)), ff.p(v(0.12, -2.6, -0.45))],
            &[0.36, 0.36, cfg.pick(0.32, 0.5)],
            5,
        ),
        0.15,
    );
    f.sub(
        limb(
            &[ff.p(v(-1.05, -1.15, -1.45)), ff.p(v(-0.4, -1.55, -1.1)), ff.p(v(0.4, -1.55, -1.1)), ff.p(v(1.05, -1.15, -1.55))],
            &[0.16, 0.34, 0.32, 0.16],
            5,
        ),
        0.05,
    );
    // hanging loop at the top
    let e = cc[cc.len() - 1];
    f.add(
        yokai::rod(
            cfg,
            &[
                e + v(-0.5, 0.2, 0.0),
                e + v(-1.5, 0.9, -0.2),
                e + v(-1.7, 1.9, -1.6),
                e + v(-0.6, 2.2, -2.2),
                e + v(0.5, 1.7, -1.3),
                e + v(0.5, 0.5, 0.0),
            ],
            &vec![0.36; 3],
            7,
        ),
        0.08,
    );
    // split ends of the bark round the top
    for a in [0.6_f64, 2.2, 3.9, 5.3] {
        let o = v(a.cos(), a.sin(), 0.0);
        f.add(Cone(e + o * 0.7 - v(0.0, 0.0, 0.2), e + o * 0.8 + v(0.0, 0.0, 0.8), 0.45, cfg.pick(0.32, 0.5)), 0.12);
    }
    w
}

/// Stave bucket, bottom up, held at the sides. Local z runs to the mouth.
fn bucket(cfg: &Cfg, f: &mut Field) {
    let ll = *BK;
    let wall = cfg.pick(0.7, 1.0);
    let fn_ = move |p: V3| {
        let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = ll.r.inv(q).0;
        let (a, r) = (y.atan2(x), (x * x + y * y).sqrt());
        let rr = 2.35 + 0.16 * z;
        let k = 11;
        // distance from the middle of a stave
        let j = (modulo(a * k as f64 / (2.0 * PI), 1.0) - 0.5).abs() * 2.0 * (PI * rr / k as f64);
        let joint = cfg.pick(0.26, 0.2) * (-((PI * rr / k as f64 - j) / 0.17).powi(2)).exp();
        let d = smax(r - rr + joint, z.abs() - 2.4 - 0.12 * (3.0 * a + 1.0).cos(), 0.22);
        let d = smax(d, -(r - (rr - wall)).max(cfg.pick(-1.3, -0.6) - z), 0.18);
        smax(d, -(r - (rr - cfg.pick(0.7, 1.0))).max(z + cfg.pick(2.05, 2.15)), 0.18) * 0.9
        // recessed bottom
    };
    f.add(Func(fn_, ll.c - V3::splat(4.0), ll.c + V3::splat(4.0)), 0.0);
    for z in [-1.45, 1.35] {
        // hoops with their rivets
        let rr = 2.35 + 0.16 * z;
        let z0 = z;
        let hoop = move |p: V3| {
            let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
            let [x, y, zz] = ll.r.inv(q).0;
            let r = (x * x + y * y).sqrt();
            smax((r - rr - 0.02).abs() - cfg.pick(0.3, 0.36), (zz - z0).abs() - cfg.pick(0.42, 0.48), 0.16) * 0.95
        };
        f.add(Func(hoop, ll.c - V3::splat(4.0), ll.c + V3::splat(4.0)), 0.03);
        for a in [0.5_f64, 2.4, 4.0, 5.4] {
            f.add(Sphere(ll.p(v((rr + 0.3) * a.cos(), (rr + 0.3) * a.sin(), z)), cfg.pick(0.24, 0.34)), 0.03);
        }
    }
}

/// The water, sliding over the lower lip and falling.
fn pour(cfg: &Cfg, f: &mut Field) {
    let ll = *BK;
    let dn = (v(0.0, 0.0, -1.0) + ll.r.0[2] * ll.r.0[2][2]).unit();
    let lip = ll.p(v(0.0, 0.0, 2.35)) + dn * 2.1;
    let ax = ll.r.0[2];
    let n1 = Noise3::new(1.0, 77);
    let run = Loft::new(
        &[
            row(lip - ax * 3.2 - dn * 0.3, 1.0, 0.5, 0.6),
            row(lip - ax * 1.4 - dn * 0.45, 1.7, 0.5, 0.7),
            row(lip - dn * 0.35, 1.65, 0.5, 0.7),
            row(lip + ax * 0.9 + v(0.0, 0.0, -0.35), 1.4, 0.55, 0.6),
            row(lip + v(-0.6, -1.9, -2.6), 1.05, 0.6, 0.6),
            [-2.2, -7.5, 10.5, 0.85, 0.6, 0.6],
            [-2.7, -7.9, 5.5, 0.95, 0.65, 0.65],
            row(FALL + v(0.0, 0.0, 0.9), 1.35, 0.9, 0.9),
            row(FALL - v(0.0, 0.0, 0.4), 1.9, 1.2, 1.2),
        ],
        Some(v(0.0, -0.8, 0.6)),
        48,
    );
    let streak = move |p: V3| {
        // the water draws out into cords as it falls
        let q = ((17.5 - p[2]) / 3.0).clamp(0.0, 1.0);
        q * cfg.pick(0.42, 0.25) * (n1.at(v(1.35 * p[0] + 0.1 * p[2], 1.35 * p[1], 0.16 * p[2])).abs() - 0.2)
    };
    f.add(Displace(run, streak, 0.45), 0.12);
    // ropes of water that have come away from the sheet
    for (s, o, w) in [(-1.0, 0.0, 1.0), (1.0, 0.5, 0.8)] {
        let pp = vec![
            lip + ax * 0.5 + v(s * 1.3, 0.0, 0.0),
            lip + v(s * 1.35 - 0.6, -2.0, -3.0),
            v(-2.0 + s * 1.65 * w, -7.7 + o, 11.6),
            v(-2.45 + s * 1.7 * w, -7.9 + o, 8.4),
            v(-2.65 + s * 0.9, -8.0, 5.0),
            v(-2.7 + s * 0.6, -8.0, 3.0),
        ];
        f.add(yokai::rod(cfg, &pp, &[0.55, 0.4, 0.34, 0.42, 0.5, 0.4], 7), 0.2);
        let c = pp[3] + v(0.0, 0.0, 0.4);
        f.add(Ellipsoid(c, v(0.52, 0.52, 0.85), M3::ID), 0.25); // a drop gathering on it
    }
    // one wound across the front
    let pp = vec![v(-1.6, -7.0, 14.0), v(-2.3, -8.3, 10.5), v(-3.1, -8.7, 7.0), v(-2.6, -8.7, 3.6), v(-2.8, -8.4, 1.4)];
    f.add(yokai::rod(cfg, &pp, &[0.35, 0.45, 0.5, 0.45, 0.6], 7), 0.3);
}

/// Three twigs twisted round each other, ending in twig fingers.
fn arm(cfg: &Cfg, f: &mut Field, pts: &[V3], hand: &[Vec<V3>], s: f64) {
    let m = 34;
    let cc = curve3(pts, m);
    let tt = gradient(&cc);
    let mut u = tt[0].cross(v(0.2, 0.3, 1.0)).unit();
    let mut uu = Vec::new();
    for t in tt.iter().copied() {
        let t = t.unit();
        u = (u - t * u.dot(t)).unit();
        uu.push([u, t.cross(u)]);
    }
    f.add(limb(&cc.iter().copied().step_by(3).chain([cc[cc.len() - 1]]).collect::<Vec<_>>(), &[0.5, 0.45], 2), 0.05);
    for k in 0..3 {
        let pp = (0..m)
            .map(|i| {
                cc[i]
                    + (uu[i][0] * (2.1 * k as f64 + 0.36 * i as f64).cos() + uu[i][1] * (2.1 * k as f64 + 0.36 * i as f64).sin())
                        * interp(i as f64, &[0.0, m as f64], &[0.62, 0.42])
            })
            .collect::<Vec<_>>();
        f.add(limb(&pp, &[cfg.pick(0.5, 0.55), cfg.pick(0.36, 0.5)], 1), 0.04);
    }
    let i = 13; // elbow: a twig sticking out
    let p = cc[i];
    let d = v(s, 0.7, -0.3).unit();
    f.add(yokai::rod(cfg, &[p, p + d * 1.2, p + d * 1.7 + v(0.0, 0.3, 0.7)], &[0.4, 0.34, 0.31], 4), 0.1);
    f.add(Sphere(cc[cc.len() - 1], 0.62), 0.15);
    for pp in hand.iter() {
        f.add(yokai::rod(cfg, &[&[cc[cc.len() - 1]], &pp[..]].concat(), &[0.4, 0.37, 0.35, 0.33], 5), 0.05);
    }
}

fn arms(cfg: &Cfg, f: &mut Field, w: &Wood) {
    let ll = *BK;
    for [s, _] in [[-1.0, -1.0], [1.0, 1.0]] {
        let sh = w.c[60] + v(s * 0.5, -0.3, 0.2);
        let x = ll.r.0[0] * (if ll.r.0[0].dot(v(1.0, 0.0, 0.0)) > 0.0 { 1.0 } else { -1.0 }) * s;
        let (up, ax) = (ll.r.0[2].cross(ll.r.0[0]).unit(), ll.r.0[2]);
        let up = if up[2] > 0.0 { up } else { -up };
        let wr = ll.c + x * 2.95 - ax * 1.0 - up * 0.4;
        let el = v(s * 5.0, 2.4, if s < 0.0 { 17.2 } else { 18.6 });
        let at = |a: f64, z: f64, r: f64| ll.c + (x * a.cos() + up * a.sin()) * (r + 0.16 * z) + ax * z;
        let finger = |j: f64| {
            let z = j - 1.0;
            let (a, b) = (at(0.35 + 0.3 * j, 0.1 + 0.55 * z, 2.72), at(0.85 + 0.25 * j, 0.45 + 0.7 * z, 2.72));
            vec![a, b, at(1.25 + 0.2 * j, 0.5 + 0.8 * z, 2.55)]
        };
        let thumb = vec![at(-0.35, -0.6, 2.72), at(-0.75, -0.2, 2.72), at(-1.1, 0.1, 2.55)];
        let hand = [finger(0.0), finger(1.0), finger(2.0), thumb];
        arm(cfg, f, &[sh, sh + v(s * 1.9, -0.2, -0.3), el, el * 0.4 + wr * 0.6 + v(s * 0.5, 0.0, -0.5), wr], &hand, s);
    }
}

/// Stuck in the back of the handle, its haft sticking out.
fn hatchet(cfg: &Cfg, f: &mut Field, w: &Wood) {
    let at = w.index(0.44);
    let (c, r) = (w.c[at], w.r[at]);
    let d = v(0.75, 0.62, 0.12).unit(); // from the wood out through the head
    let hf = (v(0.35, -0.5, 0.85) - d * v(0.35, -0.5, 0.85).dot(d)).unit(); // haft, up and out
    let n = d.cross(hf);
    let ll = Local { c: c + d * (r - 0.35), r: M3([n, hf, d]), s: 1.0 }; // local z from the edge to the poll
    let head = move |p: V3| {
        let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = ll.r.inv(q).0;
        let half = interp(z, &[0.0, 1.6, 2.6, 3.4], &[1.5, 0.95, 0.75, 0.75]);
        let thick = interp(z, &[0.0, 1.6, 2.4, 3.4], &[cfg.pick(0.32, 0.5), 0.5, 0.72, 0.7]);
        let yc = interp(z, &[0.0, 1.6], &[-0.35, 0.0]);
        smax(smax(x.abs() - thick, (y - yc).abs() - half, 0.1), (-z - 0.3).max(z - 3.4), 0.12) * 0.85
    };
    f.add(Func(head, ll.c - V3::splat(4.2), ll.c + V3::splat(4.2)), 0.02);
    f.add(
        limb(
            &[ll.p(v(0.0, -1.15, 2.5)), ll.p(v(0.0, 1.5, 2.5)), ll.p(v(0.0, 3.6, 2.75)), ll.p(v(0.0, 5.3, 2.5))],
            &[0.52, 0.48, 0.5, 0.62],
            6,
        ),
        0.05,
    );
    for s in [-1.0, 1.0] {
        // chips standing up round the cut
        let p = c + d * (r - 0.1) + hf * s * 1.35;
        f.add(Cone(p, p + d * 0.8 + hf * s * 0.35, 0.42, cfg.pick(0.31, 0.5)), 0.1);
    }
}

/// The piece the hatchet struck off, on its way down the steps with a cup of its own.
fn chip(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) {
    let o = v(-8.2, 4.1, STEP1);
    let hip = o + v(0.1, 0.3, 3.5);
    let (n, tw) = (cfg.choose(17, 9), cfg.pick(0.31, 0.5));
    brush(
        cfg,
        f,
        rng,
        &[hip + v(-0.1, 0.0, 0.3), hip + v(-0.4, -0.5, -1.1), o + v(-0.9, -1.3, 0.1)],
        &[0.55, 0.65, 1.0],
        n,
        tw,
        STEP1,
        -0.4,
        0.5,
    );
    brush(
        cfg,
        f,
        rng,
        &[hip + v(0.1, 0.0, 0.3), hip + v(0.5, 0.5, -1.1), o + v(1.0, 1.0, 0.1)],
        &[0.55, 0.65, 0.95],
        n,
        tw,
        STEP1,
        -0.3,
        0.5,
    );
    for z in [0.5, 0.0] {
        f.add(Ring(hip + v(0.0, 0.0, z), v(0.0, 0.05, 1.0).unit(), 0.78, cfg.pick(0.32, 0.42)), 0.04);
    }
    let w = Wood::new(
        &[
            over(hip - v(0.0, 0.0, 0.4), 0.75),
            over(hip + v(0.1, 0.35, 1.8), 0.72),
            over(hip + v(-0.1, 0.2, 3.6), 0.78),
            over(hip + v(0.0, -0.3, 5.0), 0.95),
        ],
        60,
        seed + 9,
        cfg.pick(0.08, 0.04),
        7.0,
        &[],
    );
    let cc = w.c.clone();
    f.add(w, 0.06);
    let e = cc[cc.len() - 1];
    f.add(Cone(e + v(0.45, 0.2, 0.0), e + v(0.75, 0.4, 1.5), 0.55, cfg.pick(0.31, 0.5)), 0.12); // splintered top
    f.add(Cone(e + v(-0.4, 0.1, 0.0), e + v(-0.55, 0.3, 0.95), 0.5, cfg.pick(0.31, 0.5)), 0.12);
    for s in [-1.0, 1.0] {
        // eyes: round and surprised
        let q = e + v(s * 0.42, -0.84, 0.0);
        f.add(Ring(q, v(s * 0.35, -1.0, 0.1).unit(), 0.34, cfg.pick(0.17, 0.24)), 0.08);
        f.sub(Sphere(q + v(s * 0.05, -0.15, 0.0), 0.27), 0.04);
    }
    f.sub(Ellipsoid(e + v(0.0, -1.0, -0.85), v(0.24, 0.35, 0.3), M3::ID), 0.04);
    let cup = Local { c: hip + v(-0.1, -2.5, 2.6), r: rot(14.0, 0.0, 0.0), s: 1.0 };
    f.add(cup.cone(v(0.0, 0.0, -0.6), v(0.0, 0.0, 0.6), 0.8, 0.98), 0.0);
    f.sub(cup.cuboid(v(0.0, 0.0, 2.05), v(2.0, 2.0, 1.0), 0.0, M3::ID), 0.03);
    f.sub(cup.cone(v(0.0, 0.0, 0.75), v(0.0, 0.0, 1.6), cfg.pick(0.6, 0.45), cfg.pick(0.6, 0.45)), 0.05);
    f.add(Ring(cup.p(v(0.0, 0.0, 0.75)), cup.r.0[2].unit(), 0.78, cfg.pick(0.28, 0.36)), 0.05);
    for s in [-1.0, 1.0] {
        let a = hip + v(s * 0.5, 0.1, 2.3);
        f.add(
            yokai::rod(
                cfg,
                &[a, a + v(s * 1.0, -0.7, -0.5), cup.p(v(s * 0.95, 0.2, 0.1)), cup.p(v(s * 0.5, -0.9, 0.0))],
                &[0.36, 0.34, 0.34],
                5,
            ),
            0.08,
        );
    }
}

fn gnome(cfg: &Cfg, f: &mut Field, seed: u64) {
    let gg = Local { c: GNOME, r: rot(0.0, 0.0, -8.0), s: 1.0 };
    let n1 = Arc::new(Noise3::new(1.1, seed + 21));
    // wet robe, belling out where it floats
    let n2 = n1.clone();
    let fold = move |p: V3| 0.2 * (7.0 * (p[1] - GNOME[1]).atan2(p[0] - GNOME[0]) + 0.6 * p[2]).sin() + 0.08 * n2.at(p);
    f.add(Displace(gg.ell(v(0.0, 0.2, 2.0), v(1.8, 1.5, 2.7), M3::ID), fold.clone(), 0.3), 0.2);
    f.add(Displace(gg.ell(v(0.0, 0.1, 0.0), v(3.0, 2.6, 0.75), M3::ID), fold, 0.3), 0.6);
    f.add(gg.ell(v(0.0, 0.2, 3.7), v(2.1, 1.35, 1.0), M3::ID), 0.5);
    // collar
    f.add(
        limb(
            &[
                gg.p(v(-1.5, -0.6, 4.3)),
                gg.p(v(0.0, -1.35, 3.8)),
                gg.p(v(1.5, -0.6, 4.3)),
                gg.p(v(0.9, 1.0, 4.6)),
                gg.p(v(-0.9, 1.0, 4.6)),
                gg.p(v(-1.5, -0.6, 4.3)),
            ],
            &vec![0.42; 2],
            6,
        ),
        0.12,
    );
    // cord round his middle
    f.add(Ring(gg.p(v(0.0, 0.2, 1.75)), (gg.r * v(0.1, 0.05, 1.0)).unit(), 1.68, cfg.pick(0.32, 0.5)), 0.1);
    // head thrown back, shouting
    let hh = Local { c: gg.p(v(0.0, -0.35, 6.2)), r: gg.r * rot(-9.0, 5.0, 0.0), s: 1.12 };
    let lm = |q: &[V3], r: &[f64]| {
        limb(
            &q.iter().copied().map(|x| hh.p(x)).collect::<Vec<_>>(),
            &r.iter().copied().map(|x| (x * hh.s).max(cfg.pick(0.0, 0.52))).collect::<Vec<_>>(),
            5,
        )
    };
    f.add(hh.ell(v(0.0, 0.1, 0.35), v(1.65, 1.6, 1.5), M3::ID), 0.25);
    f.add(hh.ell(v(0.0, -0.45, -0.75), v(1.2, 1.1, 0.95), M3::ID), 0.35);
    f.sub(hh.ell(v(0.0, -1.6, -0.78), v(0.58, 0.75, 0.5), M3::ID), 0.1);
    f.add(hh.ell(v(0.0, -1.05, -1.05), v(0.36, 0.4, 0.18), M3::ID), 0.05); // tongue
    f.add(
        lm(&[v(-0.58, -1.3, -0.72), v(-0.3, -1.52, -1.24), v(0.3, -1.52, -1.24), v(0.58, -1.3, -0.72)], &[0.2, 0.24, 0.24, 0.2]),
        0.08,
    );
    for s in [-1.0, 1.0] {
        f.sub(hh.ell(v(s * 0.66, -1.42, 0.4), v(0.5, 0.4, 0.5), M3::ID), 0.1);
        f.add(hh.sphere(v(s * 0.66, -1.12, 0.4), 0.52), 0.03);
        f.sub(hh.sphere(v(s * 0.6, -1.7, 0.42), 0.2), 0.03); // pupil
                                                             // brows up
        f.add(lm(&[v(s * 0.2, -1.62, 1.08), v(s * 0.75, -1.5, 1.22), v(s * 1.3, -1.0, 0.85)], &[0.2, 0.26, 0.2]), 0.08);
        f.add(hh.ell(v(s * 1.0, -1.05, -0.3), v(0.5, 0.5, 0.45), M3::ID), 0.2); // cheek
        let ee = Local { c: hh.p(v(s * 1.5, 0.1, 0.2)), r: hh.r * rot(0.0, s * -22.0, s * 22.0), s: 1.0 };
        f.add(
            FlatCone::new(ee.c, ee.p(v(s * 2.1, 0.3, 0.35)), 0.72, cfg.pick(0.36, 0.55), cfg.pick(0.82, 1.2), ee.r.0[2])
                .rounded(0.25),
            0.15,
        );
        f.sub(limb(&[ee.p(v(s * 0.3, -0.42, 0.0)), ee.p(v(s * 1.3, -0.3, 0.2))], &[0.26, 0.12], 3), 0.06);
        for q in [
            [v(s * 1.35, -0.75, 1.0), v(s * 1.62, -0.85, 0.0), v(s * 1.5, -0.95, -1.1)],
            [v(s * 1.45, 0.6, 0.8), v(s * 1.75, 0.8, -0.5), v(s * 1.6, 0.9, -1.9)],
            [v(s * 0.6, 1.4, 0.6), v(s * 0.7, 1.75, -0.8), v(s * 0.75, 1.75, -2.0)],
        ] {
            f.add(lm(&q, &[0.36, 0.38, 0.28]), 0.1); // dripping hair
        }
    }
    f.add(hh.ell(v(0.0, -1.85, -0.05), v(0.42, 0.52, 0.42), M3::ID), 0.12); // nose
                                                                            // soaked hat, its point fallen over
    let bb = Local { c: hh.p(v(0.0, 0.25, 1.15)), r: hh.r * rot(-10.0, 0.0, 0.0), s: hh.s };
    let brim = move |p: V3| {
        let q = v(p[0] - bb.c[0], p[1] - bb.c[1], p[2] - bb.c[2]);
        let [x, y, z] = bb.r.inv(q).0;
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let k = ((r - 1.5) / 1.4).clamp(0.0, 1.2);
        let mid = -0.42 * k.powi(2) + 0.24 * k * (4.0 * a + 0.6).sin();
        smax((z - mid).abs() - cfg.pick(0.41, 0.68), r - 2.75 - 0.12 * (5.0 * a).sin(), 0.25) * 0.75
    };
    f.add(Func(brim, bb.c - V3::splat(3.6), bb.c + V3::splat(3.6)), 0.05);
    let cone = [v(0.0, 0.0, 0.0), v(0.0, 0.15, 1.1), v(0.15, 0.6, 2.4), v(0.6, 1.5, 3.1), v(1.2, 2.5, 2.7), v(1.5, 3.0, 1.7)]
        .into_iter()
        .map(|q| bb.p(q))
        .collect::<Vec<_>>();
    f.add(
        Displace(
            limb(&cone, &[1.75, 1.6, 1.15, 0.8, 0.55, cfg.pick(0.4, 0.55)], 6),
            move |p: V3| 0.14 * (4.2 * p[2] + 1.5 * p[0]).sin() * n1.at(p).abs(),
            0.2,
        ),
        0.2,
    );
    f.add(Ring(bb.p(v(0.0, 0.05, 0.62)), (bb.r * v(0.0, 0.12, 1.0)).unit(), 1.74 * hh.s, cfg.pick(0.26, 0.36)), 0.06);
    f.add(Cuboid(bb.p(v(0.0, -1.75, 0.6)), v(0.55, 0.3, 0.5), 0.08, bb.r), 0.03);
    if !cfg.fdm {
        f.sub(Cuboid(bb.p(v(0.0, -2.1, 0.6)), v(0.27, 0.2, 0.24), 0.05, bb.r), 0.02);
    }
    // his right arm, up against the water
    for (sh, el, wr, _) in [
        (gg.p(v(-1.7, 0.1, 3.8)), gg.p(v(-3.3, -0.7, 3.5)), gg.p(v(-3.6, -1.2, 5.9)), 0.95),
        (gg.p(v(1.7, 0.1, 3.8)), gg.p(v(3.2, -0.6, 2.4)), gg.p(v(3.4, -2.5, 3.3)), 0.95),
    ] {
        f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.0, 0.95, 0.85], 5), 0.3);
        let cf = el * 0.35 + wr * 0.65;
        f.add(limb(&[el, cf], &[0.85, 1.05], 5), 0.15); // sleeve
        let d = (wr - el).unit();
        f.add(Ring(cf + d * 0.25, d.unit(), 0.78, cfg.pick(0.34, 0.42)), 0.1);
        f.add(limb(&[cf, wr], &[0.55, 0.48], 3), 0.05);
        let t = cf + v(0.0, 0.4, -0.7);
        f.add(limb(&[cf, t, t + v(0.0, 0.2, -1.0)], &[0.7, 0.55, cfg.pick(0.34, 0.5)], 4), 0.2);
        // wet cuff hanging
    }
    let wr = gg.p(v(-3.6, -1.2, 5.9)); // open hand
    let hd = (gg.r * v(-0.12, -0.15, 1.0)).unit();
    let sd = (gg.r * v(0.9, -0.45, 0.05)).unit();
    let pn = hd.cross(sd);
    f.add(Ellipsoid(wr + hd * 0.65, v(0.82, 0.8, 0.45), M3([sd, hd, pn])), 0.15);
    for i in 0..4 {
        let q = i as f64 - 1.5;
        let b = wr + hd * 1.05 + sd * q * 0.42;
        let e = (hd + sd * q * 0.32).unit();
        f.add(yokai::rod(cfg, &[b, b + e * 0.8, b + e * (1.55 - 0.12 * q.abs())], &[0.33, 0.32, 0.31], 3), 0.04);
    }
    let b = wr + hd * 0.4 + sd * 0.6;
    f.add(yokai::rod(cfg, &[b, b + sd * 0.7 + hd * 0.35, b + sd * 0.9 + hd * 0.9], &[0.36, 0.34, 0.31], 3), 0.06);
    // the book, held out open on the other hand
    let kk = Local { c: gg.p(v(3.4, -3.3, 3.95)), r: gg.r * rot(48.0, 0.0, 6.0), s: 1.0 };
    let th = cfg.pick(0.46, 0.75);
    for s in [-1.0, 1.0] {
        let rr = rot(0.0, s * -14.0, 0.0);
        let c = rr * v(s * 1.35, 0.0, 0.0);
        f.add(kk.cuboid(c + v(0.0, 0.0, -0.35), v(1.42, 1.85, cfg.pick(0.3, 0.5)), 0.08, rr), 0.03); // cover
        let mm = kk.r * rr;
        let c = kk.p(c);
        let leaf = move |p: V3| {
            let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let [x, y, z] = mm.inv(q).0;
            let top = 0.18 + 0.3 * (((x * s + 1.35) / 2.7).clamp(0.0, 1.0) * PI).sin().powf(0.7);
            let row = (modulo((y + 1.3) / 0.62, 1.0) - 0.5).abs() * 0.62; // lines of writing
            let ink = if y.abs() < 1.4 {
                if x.abs() < 0.95 {
                    cfg.pick(0.13, 0.0) * (1.0 - row / 0.13).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            (z - top + ink).max(-z - th).max((x.abs() - 1.3).max(y.abs() - 1.68)) * 0.85
        };
        f.add(Func(leaf, c - V3::splat(2.6), c + V3::splat(2.6)), 0.02);
    }
    let hnd = gg.p(v(3.4, -2.6, 3.0));
    f.add(Ellipsoid(hnd + kk.r * v(0.0, -0.2, -0.1), v(1.0, 0.95, 0.5), kk.r), 0.15);
    let b = kk.p(v(0.2, -1.95, -0.3));
    // thumb over the edge
    f.add(
        yokai::rod(
            cfg,
            &[hnd, kk.p(v(0.1, -1.2, -0.8)), b, kk.p(v(0.1, -1.7, 0.4)), kk.p(v(0.05, -1.1, 0.5))],
            &[0.42, 0.4, 0.36, 0.34, 0.33],
            5,
        ),
        0.05,
    );
}

fn mouse(cfg: &Cfg, g: &mut Field) {
    let ll = Local { c: v(-8.2, -2.7, WATER + 0.65), r: rot(-7.0, 8.0, 0.0), s: 1.0 };
    g.add(ll.ell(v(0.0, 0.0, 0.1), v(2.15, 2.15, 1.25), M3::ID), 0.0);
    g.sub(ll.cuboid(v(0.0, 0.0, 1.75), v(3.0, 3.0, 1.2), 0.0, M3::ID), 0.04);
    g.sub(ll.ell(v(0.0, 0.0, 0.75), v(cfg.pick(1.5, 1.4), cfg.pick(1.5, 1.4), cfg.pick(0.75, 0.55)), M3::ID), 0.06);
    g.add(Ring(ll.p(v(0.0, 0.0, 0.55)), ll.r.0[2].unit(), 1.9, cfg.pick(0.33, 0.52)), 0.06);
    let mm = Local { c: ll.p(v(0.1, 0.35, 0.9)), r: rot(0.0, 0.0, 28.0), s: 1.15 };
    g.add(mm.ell(v(0.0, 0.2, 0.2), v(0.8, 0.85, 1.0), M3::ID), 0.08);
    g.add(mm.ell(v(0.0, -0.25, 1.3), v(0.58, 0.68, 0.55), M3::ID), 0.15);
    g.add(mm.cone(v(0.0, -0.6, 1.25), v(0.0, -1.15, 1.15), 0.4, 0.27), 0.12);
    g.add(mm.sphere(v(0.0, -1.32, 1.18), 0.18), 0.03);
    for s in [-1.0, 1.0] {
        g.add(mm.ell(v(s * 0.58, 0.0, 1.85), v(0.5, cfg.pick(0.31, 0.52), 0.52), rot(0.0, 0.0, s * 15.0)), 0.05);
        if !cfg.fdm {
            g.sub(mm.ell(v(s * 0.58, -0.36, 1.88), v(0.27, 0.16, 0.3), M3::ID), 0.03);
        }
        g.sub(mm.sphere(v(s * 0.34, -0.83, 1.45), 0.12), 0.02);
        // paws on the rim
        g.add(
            yokai::rod(
                cfg,
                &[mm.p(v(s * 0.5, -0.3, 0.7)), mm.p(v(s * 0.75, -0.9, 0.55)), mm.p(v(s * 0.95, -1.35, 0.2))],
                &[0.3, 0.3, 0.3],
                4,
            ),
            0.05,
        );
    }
    g.add(
        yokai::rod(
            cfg,
            &[mm.p(v(0.0, 0.9, -0.2)), mm.p(v(0.6, 1.5, 0.3)), mm.p(v(1.2, 1.5, 0.2)), mm.p(v(1.8, 1.1, -0.7))],
            &[0.36, 0.32, 0.31],
            6,
        ),
        0.06,
    );
}

fn flask(cfg: &Cfg, g: &mut Field) {
    let ll = Local { c: v(9.0, -1.5, WATER + 0.35), r: rot(0.0, -24.0, 0.0) * rot(18.0, 0.0, 0.0), s: 1.0 };
    g.add(ll.sphere(v(0.0, 0.0, 0.0), 1.2), 0.05);
    g.add(ll.cone(v(0.0, 0.0, 0.9), v(0.0, 0.0, 2.2), 0.5, 0.48), 0.25);
    g.add(Ring(ll.p(v(0.0, 0.0, 2.15)), ll.r.0[2].unit(), 0.45, cfg.pick(0.24, 0.34)), 0.05);
    g.add(ll.cone(v(0.0, 0.0, 2.2), v(0.0, 0.0, 2.75), 0.42, 0.46), 0.02);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1097;
    let mut rng = Rng::new(seed);
    let (mut f, mut g) = (yokai::new_field(cfg, 25.0, 31.5, 0.088), yokai::new_field(cfg, 25.0, 9.0, 0.088));
    steps(cfg, &mut g, seed);
    flood(&mut g, seed);
    splash(cfg, &mut g, &mut rng);
    mouse(cfg, &mut g);
    flask(cfg, &mut g);
    let w = broom(cfg, &mut f, &mut rng, seed);
    hatchet(cfg, &mut f, &w);
    bucket(cfg, &mut f);
    pour(cfg, &mut f);
    arms(cfg, &mut f, &w);
    chip(cfg, &mut f, &mut rng, seed);
    gnome(cfg, &mut f, seed);
    // the steps and the flood stop at the bevel instead of overhanging it
    let r_top = base_dims(25.0).2;
    g.map(|p, d| smax(d, p[0].hypot(p[1]) - (r_top - 0.2 - 0.05 * p[2].clamp(0.0, 6.0)), 0.25));
    yokai::merge(&mut f, &g, 0.08);
    let head_top = w.c[w.c.len() - 1][2] + 1.1;
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    figure(largest(m), &[("head_top", head_top)]) // simplifying can pinch off a sliver of a few microns
}
