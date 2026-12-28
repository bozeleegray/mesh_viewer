//! Medusa, Medium, 25 mm base: she has caught the last hero by the chin and makes him look.
use crate::bases::{Style, base_dims};
use crate::geom::interp;
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::{Sites, arclen, gradient};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::loft;
use crate::kits::monster;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay, on};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Local, Ring, Sphere, smax};
use crate::sdf::{Prim, bounds, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const STEP: f64 = 1.7;
static EN: LazyLock<V3> = LazyLock::new(|| v(0.37, 0.93, 0.0).unit());
const EC: f64 = -1.1;
static G: LazyLock<Local> = LazyLock::new(|| Local {
    c: v(-0.9, -0.5, 26.9),
    r: rot(0.0, 0.0, -20.0) * rot(20.0, 0.0, 0.0) * rot(0.0, -5.0, 0.0),
    s: 1.12,
});
static FACE: LazyLock<V3> = LazyLock::new(|| v(0.86, -0.1, 0.52).unit());
static X: LazyLock<V3> = LazyLock::new(|| (-*FACE).cross(v(0.0, 0.0, 1.0)).unit());
static W: LazyLock<Local> = LazyLock::new(|| Local { c: v(-7.1, -4.7, 13.4), r: M3([*X, -*FACE, X.cross(-*FACE)]), s: 0.98 });
const STONE: f64 = 8.3;
static CX: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[[1.6, 3.6], [6.0, 3.3], [11.0, 2.9], [15.0, 2.6], [18.2, 1.7], [20.6, 1.05], [22.6, 0.55], [24.0, 0.2]])
});
static CY: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[[1.6, 5.0], [6.0, 4.6], [11.0, 3.9], [15.0, 3.35], [18.2, 2.6], [20.6, 1.9], [22.6, 1.45], [24.0, 1.1]])
});
static RX: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[
        [1.6, 4.5],
        [6.0, 3.75],
        [11.0, 3.15],
        [14.0, 3.0],
        [16.0, 2.6],
        [18.0, 1.95],
        [20.4, 2.4],
        [22.0, 2.7],
        [23.2, 1.9],
        [24.0, 1.0],
    ])
});
static RY: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[
        [1.6, 4.0],
        [6.0, 3.2],
        [11.0, 2.6],
        [14.0, 2.35],
        [16.0, 2.0],
        [18.0, 1.5],
        [20.4, 1.75],
        [22.0, 1.55],
        [23.2, 1.1],
        [24.0, 0.85],
    ])
});
const SH_R: V3 = v(-1.95, 0.75, 22.35);
const EL_R: V3 = v(-4.0, 1.6, 17.7);
const WR_R: V3 = v(-3.55, -2.75, 14.75);
const SH_L: V3 = v(3.15, 1.95, 22.5);
const EL_L: V3 = v(7.0, 4.3, 19.9);
const WR_L: V3 = v(9.0, 0.55, 17.0);
const HIP: V3 = v(4.0, 2.4, 14.2);
const KNEE: V3 = v(5.5, -1.5, 9.4);
const ANK: V3 = v(5.1, 0.35, STEP + 1.5);
const BOW: V3 = v(9.45, -0.45, 16.3);
static BACK: LazyLock<V3> = LazyLock::new(|| v(0.62, 0.78, 0.0).unit());

/// Tapering tube through pts with diamond scales, `amp` deep and `pitch` long. `rs`: radii along it.
struct Snake {
    c: Vec<V3>,
    r: Vec<f64>,
    u: Vec<V3>,
    v: Vec<V3>,
    s: Vec<f64>,
    amp: f64,
    pitch: f64,
    around: f64,
}

/// How far outside the tube its distance is exact.
const NEAR: f64 = 1.3;

impl Snake {
    fn new(cfg: &Cfg, pts: &[V3], rs: &[f64], n: usize, amp: f64, pitch: f64) -> Snake {
        let c = loft::curve(pts, n * pts.len());
        let at = linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>();
        let r = linspace(0.0, 1.0, c.len()).map(|t| interp(t, &at, rs)).collect::<Vec<_>>();
        let t = gradient(&c).into_iter().map(V3::unit).collect::<Vec<_>>();
        let mut side = v(0.31, 0.2, 0.9);
        let mut u = Vec::new();
        for &t in &t {
            side = (side - t * side.dot(t)).unit();
            u.push(side);
        }
        let v = t.iter().zip(&u).map(|(t, &u)| t.cross(u)).collect();
        let thick = r.iter().copied().fold(0.0, f64::max);
        let around = (2.0 * PI * thick / pitch).round_ties_even().max(4.0);
        Snake { s: arclen(&c), c, r, u, v, amp: cfg.pick(amp, 0.0), pitch, around }
    }
}

impl Prim for Snake {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r.iter().copied().fold(0.0, f64::max) + 0.1);
        let (lo, hi) = bounds(self.c.iter().map(|c| (*c, *c)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let (mut best, mut i, mut t) = (1e9, 0, 0.0);
        for k in 0..self.c.len() - 1 {
            let (a, b) = (self.c[k], self.c[k + 1] - self.c[k]);
            let e = p - (a + b / 2.0);
            if e[0].abs().max(e[1].abs()).max(e[2].abs()) >= self.r[k] + NEAR + b.len() / 2.0 {
                continue;
            }
            let w = ((p - a).dot(b) / (b.dot(b) + 1e-12)).clamp(0.0, 1.0);
            let d = (p - a - b * w).len() - (self.r[k] + (self.r[k + 1] - self.r[k]) * w);
            if d < best {
                (best, i, t) = (d, k, w);
            }
        }
        if best > 1e8 {
            return 1e3;
        }
        let e = p - self.c[i].lerp(self.c[i + 1], t);
        let a = e.dot(self.v[i].lerp(self.v[i + 1], t)).atan2(e.dot(self.u[i].lerp(self.u[i + 1], t)));
        let s = PI * (self.s[i] + t * (self.s[i + 1] - self.s[i])) / self.pitch / 1.25;
        let g = (0.5 * self.around * a + s).sin().abs().min((0.5 * self.around * a - s).sin().abs());
        best - self.amp * ((PI / 2.0 * (g / 0.7).min(1.0)).sin() - 0.5)
    }
}

/// Wedge head at p looking along d; r: radius of the neck; bite: how far the jaws are open.
fn snake_head(cfg: &Cfg, f: &mut Field, p: V3, d: V3, up: V3, r: f64, bite: f64) {
    let d = d.unit();
    let sd = d.cross(up).unit();
    let mm = M3([sd, d, sd.cross(d)]);
    let ll = Local { c: p, r: mm, s: r / 0.5 };
    let tt = if bite == 0.0 { ll } else { Local { c: ll.p(v(0.0, 0.15, 0.0)), r: mm * rot(bite, 0.0, 0.0), s: ll.s } };
    if bite != 0.0 {
        for (sg, ry, rz) in [(1.0, 0.95, 0.46), (-1.0, 0.85, 0.42)] {
            let jt = Local { c: ll.p(v(0.0, 0.15, 0.0)), r: mm * rot(sg * bite, 0.0, 0.0), s: ll.s };
            f.add(jt.ell(v(0.0, 0.55, sg * 0.16), v(0.62, ry, rz), M3::ID), 0.1);
            f.add(jt.ell(v(0.0, 1.15, sg * 0.14), v(0.44, 0.5, rz * 0.9), M3::ID), 0.14);
            if sg > 0.0 {
                for s in [-1.0, 1.0] {
                    let a = jt.p(v(s * 0.27, 1.25, 0.0));
                    f.add(limb(&[a, a - jt.r.0[2] * 0.5 * ll.s - d * 0.08], &[0.27, 0.2], 4), 0.08);
                }
            }
        }
    } else {
        f.add(ll.ell(v(0.0, 0.45, 0.0), v(0.72, 0.9, cfg.pick(0.48, 0.58)), M3::ID), 0.12);
        f.add(ll.ell(v(0.0, 1.1, -0.02), v(cfg.pick(0.46, 0.55), 0.6, cfg.pick(0.4, 0.52)), M3::ID), 0.2);
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                // the line of the mouth
                f.sub(
                    limb(
                        &[ll.p(v(s * 0.78, 0.45, -0.1)), ll.p(v(s * 0.5, 1.25, -0.08)), ll.p(v(s * 0.1, 1.82, -0.06))],
                        &[0.07, 0.07, 0.06],
                        4,
                    ),
                    0.03,
                );
            }
        }
    }
    for s in [-1.0, 1.0] {
        if !cfg.fdm {
            f.add(tt.sphere(v(s * 0.45, 0.74, 0.32), 0.2), 0.03);
        }
        // brow
        f.add(
            limb(
                &[tt.p(v(s * 0.46, 0.25, 0.36)), tt.p(v(s * 0.4, 0.7, 0.44)), tt.p(v(s * 0.22, 1.05, 0.34))],
                &vec![cfg.pick(0.16, 0.24); 2],
                4,
            ),
            cfg.pick(0.08, 0.15),
        );
    }
}

fn snake(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, up: V3, bite: f64, k: f64) {
    let r = cfg.pick(r, r.max(0.56));
    f.add(Snake::new(cfg, pts, &[r * 1.15, r * 1.12, r * 1.05, r * 0.92, cfg.pick(r * 0.76, r * 0.95)], 8, 0.07, 0.62), k);
    let d = pts[pts.len() - 1] - pts[pts.len() - 2];
    snake_head(cfg, f, pts[pts.len() - 1], d, up, r * 0.95, cfg.pick(bite, 0.0)); // FDM: jaws shut, open ones would be too thin
}

/// Skirt with deep wind-swept folds that gather at the girdle, and the finer folds of the bodice.
fn dress(cfg: &Cfg, V3([xx, yy, zz]): V3) -> f64 {
    let z = zz.clamp(1.6, 24.0);
    let (x, y) = (xx - CX.at(z), yy - CY.at(z));
    let (rx, ry) = (RX.at(z), RY.at(z));
    let a = (y / ry).atan2(x / rx);
    let r = ((x / rx).powi(2) + (y / ry).powi(2)).sqrt();
    let g = ((17.6 - z) / 15.0).clamp(0.0, 1.0);
    // swept back
    let b = a + 0.055 * (17.6 - z) * (0.6 + 0.4 * a.sin()) + 0.16 * (2.0 * a + 0.8).sin() + 0.07 * (0.5 * z + 3.0 * a).sin();
    let big = ((5.5 * b).sin().powi(2) + cfg.pick(0.03, 0.1)).sqrt(); // round ridges, sharp valleys
    let small = ((11.5 * b + 0.9 * (0.45 * z).sin()).sin().powi(2) + 0.04).sqrt();
    let rel =
        if z < 17.6 { g.powf(0.7) * (cfg.pick(1.1, 0.9) * (big - 0.7) + cfg.pick(0.34, 0.12) * (small - 0.65)) } else { 0.0 };
    let up = ((z - 17.8) / 0.8).clamp(0.0, 1.0) * ((22.6 - z) / 1.0).clamp(0.0, 1.0);
    let rel = rel + cfg.pick(0.1, 0.05) * up * (17.0 * a + 0.8 * (z * 1.3).sin()).sin();
    let d = (r - 1.0) * rx.min(ry) - rel;
    let hem = 1.45 + 0.3 * (5.5 * b + 1.0).sin(); // trailing on the step
    smax(smax(d, hem - zz, 0.3), zz - 23.6, 0.5) * 0.72
}

/// Scales that come through the skin along a limb, on its outer side.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64, a: V3, b: V3, r0: f64, r1: f64, p: f64, amp: f64) {
    if cfg.fdm {
        return;
    }
    let n = (b - a).unit();
    let mm = axes(n, SKEW);
    let nn = Noise3::new(1.5, seed);
    let (lo, hi) = (a.min(b) - V3::splat(r0.max(r1)) - V3::splat(0.3), a.max(b) + V3::splat(r0.max(r1)) + V3::splat(0.3));
    let ll = (b - a).len();
    let k = (2.0 * PI * (r0 + r1) / 2.0 / p).round_ties_even().max(6.0);
    f.map_box(lo, hi, |x, d| {
        let e = x - a;
        let (s, u, w) = (e.dot(n), e.dot(mm.0[0]), e.dot(mm.0[1]));
        if d.abs() >= 0.5 || u.hypot(w) >= r0 + (r1 - r0) * (s / ll).clamp(0.0, 1.0) + 0.35 {
            return d;
        }
        let (ang, turn) = (0.5 * k * w.atan2(u), PI * s / p / 1.2);
        let g = (ang + turn).sin().abs().min((ang - turn).sin().abs());
        let on = ((nn.at(x) + 0.15) / 0.25).clamp(0.0, 1.0) * (s.min(ll - s) / 0.5).clamp(0.0, 1.0);
        d - amp * on * ((g / 0.6).min(1.0) - 0.4)
    });
}

fn body(cfg: &Cfg, f: &mut Field, _seed: u64) {
    let own = *cfg;
    f.add(Func(move |p| dress(&own, p), v(-4.5, -2.5, 1.0), v(10.5, 11.5, 24.0)), 0.0);
    // left leg, out through the slit
    f.add(limb(&[HIP, HIP * 0.5 + KNEE * 0.5 + v(0.15, -0.3, 0.2), KNEE], &[2.0, 1.75, 1.15], 8), 0.35);
    f.add(Ellipsoid(KNEE + v(0.0, -0.35, 0.05), v(0.8, 0.75, 0.95), M3::ID), 0.25);
    f.add(
        limb(&[KNEE, KNEE * 0.62 + ANK * 0.38 + v(0.05, 0.35, 0.0), KNEE * 0.25 + ANK * 0.75, ANK], &[1.08, 1.2, 0.8, 0.66], 7),
        0.25,
    );
    f.add(limb(&[KNEE + v(0.0, -0.6, -1.0), ANK + v(0.0, -0.4, 1.0)], &[0.42, 0.34], 3), 0.25);
    f.add(limb(&[v(4.4, 3.6, 15.0), v(5.8, 4.2, 9.0), v(6.9, 5.2, 1.9)], &[1.3, 1.5, 1.6], 6), 0.6); // cloth behind the leg
    // the cloth edges of the slit, falling either side of the thigh
    for (p, dx, dy) in [
        (vec![v(3.0, 0.9, 16.4), v(3.0, -0.6, 13.6), v(3.1, -0.8, 10.4), v(2.5, 0.0, 6.4), v(1.9, 0.6, 2.1)], -0.3, 0.8),
        (vec![v(5.0, 2.0, 16.4), v(6.2, 1.4, 13.6), v(7.2, 1.9, 10.2), v(7.9, 2.8, 6.2), v(8.4, 3.7, 2.1)], -0.55, 0.85),
    ] {
        for j in 0..4 {
            // the turned edge, and folds behind it that join the skirt
            let q = p
                .iter()
                .copied()
                .enumerate()
                .map(|(i, vv)| {
                    vv + v(dx, dy, 0.0) * j as f64 * (0.45 + 0.75 * i as f64 / 4.0)
                        + v(0.0, 0.0, if i == 4 { 0.25 * j as f64 } else { 0.0 })
                })
                .collect::<Vec<_>>();
            let w = if j == 0 { cfg.pick(0.46, 0.6) } else { 0.55 };
            f.add(limb(&q, &[w * 0.9, w, w * 1.15, w * 1.35, w * 1.2], 6), if j == 0 { cfg.pick(0.25, 0.4) } else { 0.8 });
        }
    }
    // foot in a sandal
    let (fw, sd) = (v(0.12, -1.0, 0.0).unit(), v(1.0, 0.12, 0.0).unit());
    let mm = M3([sd, fw, v(0.0, 0.0, 1.0)]);
    let z = STEP + 0.35;
    f.add(Cuboid(v(5.2, -0.95, z), v(0.95, 2.35, 0.32), 0.3, mm), 0.05); // sole
    let ff = Local { c: v(5.12, 0.15, z + 0.2), r: mm, s: 1.0 };
    f.add(ff.ell(v(0.0, 0.0, 0.5), v(0.72, 0.9, 0.7), M3::ID), 0.3);
    f.add(ff.ell(v(0.0, 1.2, 0.42), v(0.75, 1.5, 0.58), rot(-9.0, 0.0, 0.0)), 0.35);
    for (i, x) in [-0.58, -0.18, 0.2, 0.55].into_iter().enumerate() {
        f.add(
            ff.cone(
                v(x, 2.1, 0.28),
                v(x * 1.08, 2.85 - 0.16 * i as f64, 0.2),
                if i > 0 { 0.27 } else { 0.33 },
                if i > 0 { 0.27 } else { 0.33 },
            ),
            0.06,
        );
    }
    for (y, r) in [(0.5, 0.92), (1.5, 0.85)] {
        f.add(
            limb(
                &[
                    ff.p(v(-r, y, 0.1)),
                    ff.p(v(-0.45, y - 0.15, 1.05 - 0.22 * y)),
                    ff.p(v(0.45, y - 0.15, 1.05 - 0.22 * y)),
                    ff.p(v(r, y, 0.1)),
                ],
                &vec![cfg.pick(0.2, 0.3); 2],
                5,
            ),
            0.05,
        );
    }
    for (i, t) in [0.12, 0.34, 0.58].into_iter().enumerate() {
        // lacing up the shin
        let c = ANK + (KNEE - ANK) * t;
        f.add(
            Ring(
                c + v(0.0, 0.1 * i as f64, 0.0),
                (KNEE - ANK + v(1.6, 0.0, 0.0) * (if i % 2 == 0 { 1.0 } else { -1.0 })).unit(),
                v(0.68, 0.88, 1.13)[i],
                cfg.pick(0.19, 0.3),
            ),
            0.05,
        );
    }
    // bust, shoulders, neck
    for (_, c) in [(-1.0, v(-0.35, -0.1, 20.5)), (1.0, v(2.0, 0.5, 20.7))] {
        f.add(Ellipsoid(c, v(1.12, 1.05, 1.1), M3::ID), 0.35);
    }
    f.add(limb(&[SH_R, v(0.55, 1.35, 23.0), SH_L], &[0.95, 0.95, 0.95], 6), 0.6);
    f.add(limb(&[v(0.55, 1.4, 22.7), v(0.0, 0.75, 24.2), G.p(v(0.0, 0.5, -0.8))], &[1.15, 0.88, 0.92], 6), 0.45);
    for (s, q) in [(-1.0, v(-0.2, 0.3, 22.4)), (1.0, v(0.75, 0.45, 22.5))] {
        // neck tendons, collar bones
        f.add(limb(&[q, G.p(v(s * 1.2, 0.3, -0.9))], &[0.33, 0.33], 3), 0.25);
    }
    f.add(limb(&[v(-0.1, 0.15, 22.5), v(-1.7, 0.1, 22.85)], &[0.33, 0.33], 3), 0.25);
    f.add(limb(&[v(0.8, 0.35, 22.6), v(2.9, 1.2, 23.0)], &[0.33, 0.33], 3), 0.25);
}

fn arms(cfg: &Cfg, f: &mut Field, seed: u64) {
    for (sh, el, wr) in [(SH_R, EL_R, WR_R), (SH_L, EL_L, WR_L)] {
        f.add(Sphere(sh, 1.12), 0.4);
        f.add(limb(&[sh, sh * 0.55 + el * 0.45, el], &[1.05, 0.93, 0.7], 7), 0.3);
        f.add(Sphere(el, 0.74), 0.15);
        f.add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[0.74, 0.86, 0.52], 7), 0.15);
        skin(cfg, f, seed + u64::from(sh[0] > 0.0), sh, el, 1.0, 0.75, 0.62, 0.075);
        skin(cfg, f, seed + 4, el, wr, 0.85, 0.55, 0.62, 0.075);
        let d = (wr - el).unit();
        for t in [0.82, 0.93] {
            // bangles
            f.add(Ring(el + (wr - el) * t, d.unit(), 0.62, cfg.pick(0.2, 0.32)), 0.04);
        }
    }
    // asp round the left upper arm
    let mm = axes(EL_L - SH_L, SKEW);
    let pts = linspace(1.0, 0.0, 10)
        .map(|t| {
            SH_L + (EL_L - SH_L) * (0.3 + 0.5 * t) + (mm.0[0] * (9.5 * t).cos() + mm.0[1] * (9.5 * t).sin()) * (1.18 - 0.2 * t)
        })
        .collect::<Vec<_>>();
    if !cfg.fdm {
        f.add(Snake::new(cfg, &pts, &[0.24, 0.34, 0.36, 0.33], 8, 0.05, 0.5), 0.05);
        snake_head(cfg, f, pts[pts.len() - 1], pts[pts.len() - 1] - pts[pts.len() - 2], pts[pts.len() - 1] - SH_L, 0.33, 0.0);
    }
}

fn cords(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.24, 0.34);
    let ax = |z: f64| v(CX.at(z), CY.at(z), z);
    for s in [-1.0, 1.0] {
        // crossed between the breasts
        let pts = [v(22.6, 0.7, -0.5), v(21.6, 0.36, -1.0), v(20.3, 0.0, -1.0), v(19.0, -0.5, -0.9), v(18.1, -1.0, -0.3)]
            .into_iter()
            .map(|V3([z, x, y])| on(f, ax(z), v(s * x, y, 0.0), 0.02, 9.0))
            .collect::<Vec<_>>();
        f.add(limb(&pts, &[r, r], 5), 0.05);
    }
    f.add(Ring(on(f, ax(20.4), v(-0.12, -1.0, 0.0), 0.0, 9.0), v(-0.12, -1.0, 0.1).unit(), 0.5, cfg.pick(0.24, 0.32)), 0.05);
    f.add(Sphere(on(f, ax(20.4), v(-0.12, -1.0, 0.0), 0.0, 9.0), 0.4), 0.05);
    // neckline, pinned on the shoulders
    let pts = [[-1.5_f64, 23.1_f64], [-0.8, 22.35], [-0.1, 21.85], [0.7, 22.4], [1.45, 23.1]]
        .into_iter()
        .map(|[a, z]| on(f, ax(z), v(a.sin(), -a.cos(), 0.0), 0.0, 9.0))
        .collect::<Vec<_>>();
    f.add(limb(&pts, &[cfg.pick(0.27, 0.4), cfg.pick(0.31, 0.42), cfg.pick(0.27, 0.4)], 6), cfg.pick(0.1, 0.3));
    for p in [pts[0], pts[pts.len() - 1]] {
        f.add(Sphere(p + v(0.0, 0.0, 0.3), 0.5), 0.08);
    }
    // overfold of the dress above the girdle, then the girdle: a snake
    let q = linspace(0.0, 2.0 * PI, 30)
        .map(|t| on(f, ax(18.55), v(t.cos(), t.sin(), 0.0), 0.05, 9.0) + v(0.0, 0.0, 0.12 * (6.0 * t).sin()))
        .collect::<Vec<_>>();
    f.add(limb(&q, &vec![0.42; 2], 2), 0.2);
    let mut q =
        linspace(-1.75, 2.0 * PI - 1.5, 18).map(|t| on(f, ax(17.6), v(t.cos(), t.sin(), 0.0), 0.12, 9.0)).collect::<Vec<_>>();
    let tail = q[q.len() - 1];
    q.push(tail + v(0.3, -0.55, -0.7));
    q.push(tail + v(-0.1, -0.75, -1.7));
    q.push(tail + v(0.45, -0.6, -2.7));
    f.add(
        Snake::new(
            cfg,
            &q.iter().rev().copied().collect::<Vec<_>>(),
            &[cfg.pick(0.31, 0.52), cfg.pick(0.43, 0.54), cfg.pick(0.46, 0.54), cfg.pick(0.46, 0.54), cfg.pick(0.42, 0.54)],
            5,
            0.07,
            0.62,
        ),
        0.08,
    );
    snake_head(cfg, f, q[0] + v(0.0, -0.25, 0.1), v(-0.8, -0.35, -0.35), v(0.0, -1.0, 0.2), 0.42, 0.0);
}

/// Finger through pts ending in a claw.
fn claws(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, nail: bool) {
    let r = cfg.pick(r, 0.46);
    let pts = pts.iter().copied().map(|p| p).collect::<Vec<_>>();
    f.add(limb(&pts, &[r * 1.08, r * 0.95, r * 1.02, r * 0.92], 5), cfg.pick(0.08, 0.2));
    let d = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
    if nail && !cfg.fdm {
        f.add(
            limb(&[pts[pts.len() - 1], pts[pts.len() - 1] + d * 0.5, pts[pts.len() - 1] + d * 0.8], &[r * 0.8, r * 0.7, 0.24], 4),
            0.05,
        );
    }
}

/// Right hand under the hoplite's jaw, left round the grip of the bow.
fn hands(cfg: &Cfg, f: &mut Field) {
    let hh = &W;
    let palm = hh.p(v(-0.15, -2.35, -2.75));
    f.add(limb(&[WR_R, palm * 0.6 + WR_R * 0.4, palm], &[0.54, 0.7, 0.72], 5), 0.2);
    f.add(hh.ell(v(-0.1, -1.95, -2.75), v(1.05, 1.0, 0.55), rot(20.0, 0.0, 0.0)), 0.25);
    // thumb on the near cheek
    claws(
        cfg,
        f,
        &[v(-0.8, -2.2, -2.6), v(-1.65, -1.95, -2.0), v(-1.95, -1.65, -0.95), v(-1.75, -1.5, -0.25)]
            .into_iter()
            .map(|q| hh.p(q))
            .collect::<Vec<_>>(),
        0.42,
        true,
    );
    for (y, z) in [(-2.0, 0.0_f64), (-1.35, 0.15), (-0.7, 0.0), (-0.1, -0.35)] {
        claws(
            cfg,
            f,
            &[v(0.7, y - 0.1, -2.6), v(1.5, y, -2.0), v(1.75, y, -1.2 + z), v(1.5, y, -0.7 + z)]
                .into_iter()
                .map(|q| hh.p(q))
                .collect::<Vec<_>>(),
            0.42,
            false,
        );
    }
}

fn bow(cfg: &Cfg, f: &mut Field) {
    let c = BOW;
    let off = |z: f64| 2.6 * (z.abs() / 13.5).powf(1.4) * (1.0 + 0.45 * (z.abs() * 0.42).sin());
    let at = |z: f64| c + *BACK * off(z) + v(0.0, 0.0, z);
    let zs = linspace(-14.0, -2.0, 7).chain([0.0]).chain(linspace(2.0, 11.2, 6));
    let pts = zs.map(at).collect::<Vec<_>>();
    f.add(limb(&pts, &[cfg.pick(0.36, 0.55), 0.46, 0.56, 0.6, 0.5, 0.6, 0.56, 0.46, cfg.pick(0.36, 0.55)], 5), 0.05);
    for z in linspace(-1.5, 1.9, 7) {
        // wrapped grip
        f.add(Ring(at(z), v(0.0, 0.25, 1.0).unit(), 0.42, 0.24), 0.04);
    }
    for z in [-10.0, -6.2, 5.4, 8.6] {
        // sinew bindings
        for o in [-0.24, 0.24] {
            f.add(Ring(at(z + o), (at(z + 0.1) - at(z - 0.1)).unit(), 0.45, cfg.pick(0.2, 0.3)), 0.05);
        }
    }
    let top = pts[pts.len() - 1];
    f.add(
        limb(
            &[
                top,
                top + *BACK * 0.5 + v(0.0, 0.0, 0.8),
                top + *BACK * 0.25 + v(0.0, 0.0, 1.7),
                top - *BACK * 0.6 + v(0.0, 0.0, 2.0),
            ],
            &[cfg.pick(0.4, 0.55), cfg.pick(0.44, 0.56), cfg.pick(0.44, 0.56), cfg.pick(0.46, 0.56)],
            5,
        ),
        0.1,
    );
    snake_head(cfg, f, top - *BACK * 0.55 + v(0.0, 0.0, 2.0), -*BACK - v(0.0, 0.0, 0.12), v(0.0, 0.0, 1.0), 0.44, 0.0);
    // string, tight behind the grip
    f.add(
        yokai::rod(cfg, &[top + *BACK * 0.65 + v(0.0, 0.0, 0.8), pts[0] + *BACK * 0.3 + v(0.0, 0.0, 1.0)], &[0.31, 0.31], 2),
        0.05,
    );
    // fist
    f.add(limb(&[WR_L, c + v(-0.25, 0.75, 0.05)], &[0.54, 0.72], 4), 0.2);
    f.add(Ellipsoid(c + v(-0.1, 0.15, 0.05), v(0.8, 0.9, 1.1), M3::ID), 0.2);
    for i in 0..4 {
        let z = 0.95 - 0.6 * i as f64;
        claws(
            cfg,
            f,
            &[c + v(-0.75, 0.35, z), c + v(-0.65, -0.6, z), c + v(0.3, -0.8, z - 0.03), c + v(0.62, -0.2, z - 0.05)],
            0.42,
            false,
        );
    }
    claws(cfg, f, &[c + v(-0.5, 0.8, 0.9), c + v(0.3, 0.7, 1.2), c + v(0.6, 0.0, 1.1)], 0.42, false);
}

fn face(cfg: &Cfg, f: &mut Field) {
    let lm = |f: &mut Field, q: &[V3], r: &[f64], n: usize, k: f64| {
        f.add(
            limb(
                &q.iter().copied().map(|x| G.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x * G.s).collect::<Vec<_>>(),
                n,
            ),
            /*k*/ k,
        )
    };
    f.add(G.ell(v(0.0, 0.45, 0.75), v(1.9, 2.15, 2.0), M3::ID), 0.3);
    f.add(G.ell(v(0.0, -0.55, -0.35), v(1.55, 1.45, 2.0), M3::ID), 0.35);
    lm(
        f,
        &[v(-1.25, -0.1, -1.1), v(-0.65, -1.15, -2.0), v(0.0, -1.5, -2.25), v(0.65, -1.15, -2.0), v(1.25, -0.1, -1.1)],
        &[0.5, 0.45, 0.5, 0.45, 0.5],
        5,
        0.35,
    );
    for s in [-1.0, 1.0] {
        f.add(G.ell(v(s * 1.02, -1.35, -0.35), v(0.55, 0.5, 0.4), rot(0.0, s * 25.0, 0.0)), 0.25); // cheekbone
        f.sub(G.ell(v(s * 1.2, -1.45, -1.15), v(0.32, 0.45, 0.6), M3::ID), 0.35); // hollow under it
        f.sub(G.ell(v(s * 0.76, -2.05, 0.32), v(0.62, 0.5, 0.42), rot(0.0, s * -10.0, 0.0)), 0.18);
        f.add(G.sphere(v(s * 0.76, -1.52, 0.3), 0.52), 0.03);
        // pupil
        if !cfg.fdm {
            f.sub(G.ell(v(s * 0.7, -2.08, 0.27), v(cfg.pick(0.13, 0.17), 0.22, 0.2), M3::ID), 0.03);
        }
        // upper lid
        lm(
            f,
            &[v(s * 0.2, -1.92, 0.36), v(s * 0.7, -2.12, 0.62), v(s * 1.35, -1.55, 0.62)],
            &[cfg.pick(0.17, 0.22), cfg.pick(0.2, 0.25), 0.15],
            5,
            cfg.pick(0.12, 0.3),
        );
        if !cfg.fdm {
            lm(f, &[v(s * 0.25, -1.85, 0.06), v(s * 0.75, -1.96, -0.08), v(s * 1.3, -1.5, 0.24)], &[0.14, 0.16, 0.14], 5, 0.12);
        }
        // angry brow
        lm(
            f,
            &[v(s * 0.14, -2.12, 0.72), v(s * 0.75, -2.0, 1.06), v(s * 1.35, -1.38, 1.14)],
            &[0.24, 0.25, 0.16],
            5,
            cfg.pick(0.26, 0.4),
        );
    }
    // nose
    lm(
        f,
        &[v(0.0, -1.8, 0.95), v(0.0, -2.1, 0.45), v(0.0, -2.4, -0.15), v(0.0, -2.5, -0.42)],
        &[0.27, cfg.pick(0.25, 0.32), cfg.pick(0.28, 0.38), cfg.pick(0.3, 0.42)],
        5,
        cfg.pick(0.18, 0.35),
    );
    for s in cfg.choose(&[-1.0, 1.0][..], &[]).iter().copied() {
        f.add(G.sphere(v(s * 0.25, -2.15, -0.45), 0.22), 0.14);
    }
    // open mouth with fangs
    f.sub(G.ell(v(0.0, -2.0, -1.32), v(0.68, cfg.pick(0.75, 0.5), cfg.pick(0.36, 0.3)), M3::ID), cfg.pick(0.07, 0.2));
    let up = vec![v(-0.78, -1.62, -1.3), v(-0.36, -2.0, -0.98), v(0.0, -2.08, -1.04), v(0.36, -2.0, -0.98), v(0.78, -1.62, -1.3)];
    let lo = vec![v(-0.78, -1.62, -1.3), v(-0.4, -1.95, -1.66), v(0.0, -2.02, -1.72), v(0.4, -1.95, -1.66), v(0.78, -1.62, -1.3)];
    lm(f, &up, &[0.12, 0.17, 0.18, 0.17, 0.12], 5, cfg.pick(0.14, 0.4));
    lm(f, &lo, &[0.15, 0.22, 0.25, 0.22, 0.15], 5, cfg.pick(0.12, 0.4));
    for s in cfg.choose(&[-1.0, 1.0][..], &[]).iter().copied() {
        lm(f, &[v(s * 0.34, -1.88, -1.0), v(s * 0.33, -1.88, -1.42)], &[0.22, 0.16], 3, 0.06);
    }
    if !cfg.fdm {
        // scales over the forehead and cheeks
        for [x, z] in [
            [0.0_f64, 1.3_f64],
            [-0.42, 1.55],
            [0.42, 1.55],
            [0.0, 1.8],
            [-0.85, 1.75],
            [0.85, 1.75],
            [1.45, -0.1],
            [-1.45, -0.1],
            [1.5, 0.35],
            [-1.5, 0.35],
            [1.55, -0.6],
            [-1.55, -0.6],
        ] {
            if let Some(p) = f.surface_point(
                G.p(v(x * 0.5, 0.0, z * 0.6)),
                G.r * v(x * 0.5, if x.abs() < 1.0 { -1.6 } else { -0.7 }, z * 0.4).unit(),
                4.0,
            ) {
                f.add(Sphere(p - G.r * v(0.0, -0.12, 0.0), 0.26), 0.03);
            }
        }
    }
}

/// Scalp of scales, long snakes down the back and over the shoulders, a rearing crown, and the strikers.
fn hair(cfg: &Cfg, f: &mut Field) {
    let g = |q: V3| G.p(q);
    let cap = G.ell(v(0.0, 0.75, 1.15), v(2.0, 2.1, 1.95), M3::ID);
    f.add(cap, 0.15);
    // points in the frame of the head, radius, bite, up strikers: at the hoplite, and past her cheek crown framing the face down the back
    let mut hh = vec![
        (vec![v(-1.3, -0.4, 1.9), v(-2.6, -1.0, 2.7), v(-3.7, -1.9, 1.8), v(-3.6, -3.1, 0.5), v(-3.9, -4.3, -0.3)], 0.6, 26.0),
        (vec![v(-1.7, 0.3, 0.8), v(-3.1, 0.2, 0.7), v(-4.0, -0.6, -0.8), v(-3.5, -1.7, -2.0), v(-3.7, -2.8, -2.9)], 0.56, 22.0),
        (vec![v(1.3, -0.4, 1.9), v(2.6, -0.8, 2.9), v(4.0, -1.0, 2.4), v(4.6, -1.9, 1.5), v(5.6, -2.7, 1.8)], 0.58, 24.0),
        (vec![v(-0.6, -0.8, 2.4), v(-1.0, -1.6, 3.5), v(-0.4, -1.4, 4.8), v(-0.9, -2.0, 5.8), v(-1.2, -3.1, 5.9)], 0.58, 0.0),
        (vec![v(0.6, -0.8, 2.4), v(1.1, -1.3, 3.7), v(1.9, -0.8, 4.7), v(1.7, -1.4, 5.9), v(2.2, -2.5, 6.2)], 0.58, 24.0),
        (vec![v(-1.2, 0.2, 2.6), v(-2.4, 0.0, 3.6), v(-3.0, -0.4, 4.9), v(-4.0, -0.7, 5.0), v(-4.7, -1.4, 4.4)], 0.56, 0.0),
        (vec![v(1.3, 0.3, 2.5), v(2.6, 0.4, 3.3), v(3.4, 0.0, 4.4), v(4.4, -0.3, 4.3), v(5.0, -1.1, 3.8)], 0.56, 0.0),
        (vec![v(0.0, 0.6, 2.9), v(0.4, 0.4, 4.4), v(-0.5, 0.5, 5.4), v(0.1, 0.1, 6.4), v(0.3, -1.0, 6.7)], 0.62, 22.0),
        (vec![v(-0.8, 1.2, 2.7), v(-1.9, 1.5, 4.0), v(-1.7, 1.3, 5.5), v(-2.7, 1.0, 6.2), v(-3.3, 0.1, 6.3)], 0.56, 0.0),
        (vec![v(0.9, 1.3, 2.6), v(1.9, 1.8, 3.9), v(2.8, 1.5, 5.2), v(3.5, 1.1, 5.9), v(4.0, 0.1, 6.0)], 0.56, 0.0),
        (vec![v(0.0, 1.9, 2.4), v(-0.4, 3.0, 3.8), v(0.5, 3.2, 5.1), v(0.3, 2.9, 6.4), v(0.9, 3.4, 7.3)], 0.54, 0.0),
        (vec![v(-1.8, -0.2, 0.9), v(-2.4, -0.3, -0.4), v(-2.0, -0.2, -1.9), v(-2.5, -0.9, -3.0), v(-2.2, -2.0, -3.4)], 0.55, 0.0),
        (vec![v(1.8, -0.2, 0.9), v(2.5, -0.3, -0.3), v(2.0, -0.2, -1.8), v(2.6, -0.8, -2.9), v(2.1, -1.9, -3.4)], 0.55, 0.0),
        (vec![v(1.9, 0.6, 0.8), v(3.2, 0.6, 0.5), v(3.9, 0.7, -0.9), v(3.4, 0.4, -2.2), v(4.3, -0.2, -2.9)], 0.55, 0.0),
        (
            vec![
                v(-1.5, 1.6, 1.2),
                v(-2.7, 2.4, 0.2),
                v(-2.2, 2.9, -1.8),
                v(-3.0, 3.4, -3.6),
                v(-2.3, 4.4, -5.0),
                v(-3.2, 5.2, -5.2),
            ],
            0.6,
            0.0,
        ),
        (
            vec![v(1.5, 1.6, 1.2), v(2.8, 2.3, 0.2), v(2.3, 2.9, -1.7), v(3.2, 3.3, -3.4), v(2.6, 4.2, -4.9), v(3.5, 5.0, -5.0)],
            0.6,
            0.0,
        ),
        (
            vec![
                v(-0.6, 2.4, 1.2),
                v(-1.0, 3.4, -0.4),
                v(-0.3, 3.2, -2.4),
                v(-1.2, 3.5, -4.5),
                v(-0.6, 4.2, -6.6),
                v(-1.4, 5.1, -7.2),
            ],
            0.64,
            0.0,
        ),
        (
            vec![v(0.6, 2.4, 1.2), v(1.1, 3.4, -0.4), v(0.4, 3.4, -2.4), v(1.4, 3.7, -4.4), v(0.9, 4.2, -6.0), v(1.7, 5.3, -6.4)],
            0.64,
            24.0,
        ),
        (
            vec![v(0.0, 2.6, 1.9), v(0.0, 4.1, 0.9), v(0.4, 4.3, -1.0), v(-0.3, 4.5, -2.6), v(0.2, 5.4, -3.6), v(0.0, 6.4, -3.2)],
            0.58,
            0.0,
        ),
    ];
    if cfg.fdm {
        hh = hh.into_iter().enumerate().filter(|(i, _)| ![5, 9, 13].contains(i)).map(|q| q.1).collect();
    }
    for (q, r, bite) in hh {
        snake(cfg, f, &q.iter().copied().map(|p| g(p)).collect::<Vec<_>>(), r, G.r * v(0.0, 0.25, 1.0), bite, 0.04);
    }
    // short ones that fill the scalp
    for [a, z] in [[-150.0_f64, 2.2_f64], [-100.0, 2.3], [100.0, 2.3], [150.0, 2.2], [180.0, 0.2], [130.0, -0.1], [-130.0, -0.1]]
    {
        let t = a.to_radians();
        let o = v(t.sin(), -t.cos(), 0.0);
        let p = v(0.0, 0.8, 0.0) + o * 1.5 + v(0.0, 0.0, z);
        let s = v(-o[1], o[0], 0.0);
        let q = [p, p + o * 0.8 + s * 0.3, p + o * 1.1 + s * 1.2 - v(0.0, 0.0, 0.4), p + o * 1.0 + s * 2.0 - v(0.0, 0.0, 0.1)];
        f.add(Snake::new(cfg, &q.map(g), &[0.62, 0.62, 0.58, 0.5], 8, 0.07, 0.62), 0.08);
    }
}

/// Built in a field of his own: what is below STONE gets cracks and a worn surface before he joins the scene.
fn hoplite(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut h = Field::new(v(-12.4, -12.4, -0.6), v(0.6, 2.6, 18.6), cfg.vox(0.088));
    let fw = v(0.93, -0.3, 0.0).unit();
    let sd = v(-fw[1], fw[0], 0.0); // his left
    let up = (v(0.0, 0.0, 1.0) - fw * 0.22).unit();
    let f0 = (fw + v(0.0, 0.0, 0.22)).unit();
    // pelvis; local -y is his front, +x his left
    let tt = Local { c: v(-7.75, -4.35, 5.0), r: M3([sd, -f0, up]), s: 0.95 };
    let lm = |h: &mut Field, q: &[V3], r: &[f64], n: usize, k: f64| {
        h.add(
            limb(
                &q.iter().copied().map(|x| tt.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x * tt.s).collect::<Vec<_>>(),
                n,
            ),
            k,
        )
    };
    // legs: left knee down, right knee up
    h.add(tt.ell(v(0.0, 0.0, 0.0), v(1.9, 1.6, 1.4), M3::ID), 0.0);
    let (kl, al) = (v(-3.7, -2.7, 1.15), v(-7.6, -1.7, 0.95));
    let (kr, ar) = (v(-3.5, -6.6, 6.0), v(-3.1, -6.9, 1.35));
    for (s, kk, an, bk) in [(1.0, kl, al, v(0.0, 0.0, 0.3)), (-1.0, kr, ar, v(-0.4, 0.0, 0.0))] {
        let hp = tt.p(v(s * 1.0, 0.0, -0.2));
        h.add(limb(&[hp, (hp + kk) / 2.0 + v(0.0, 0.0, 0.1), kk], &[1.45, 1.3, 1.0], 6), 0.4);
        h.add(limb(&[kk, kk * 0.6 + an * 0.4 + bk, an], &[0.98, 1.05, 0.66], 6), 0.2);
        let d = (an - kk).unit();
        let q = kk + (if s < 0.0 { v(0.45, 0.0, 0.1) } else { v(0.2, 0.0, -0.1) });
        h.add(Ellipsoid(q, v(0.85, 0.85, 0.95), M3::ID), 0.1); // kneecap of the greave
        h.add(Ring(kk + d * 0.95, d.unit(), 1.0, cfg.pick(0.24, 0.34)), 0.06);
        h.add(Ring(an - d * 0.25, d.unit(), 0.68, cfg.pick(0.24, 0.34)), 0.06);
    }
    let ft = v(1.0, -0.12, 0.0).unit();
    h.add(
        limb(
            &[ar + v(-0.35, 0.0, -0.75), ar + ft * 1.0 - v(0.0, 0.0, 0.85), ar + ft * 2.0 - v(0.0, 0.0, 0.95)],
            &[0.72, 0.68, 0.52],
            5,
        ),
        0.25,
    );
    h.add(limb(&[al, al + v(-1.1, 0.25, -0.1), al + v(-1.6, 0.3, -0.75)], &[0.66, 0.6, 0.45], 5), 0.2);
    // cuirass: muscled, with a waist band
    h.add(tt.ell(v(0.0, 0.05, 2.0), v(1.85, 1.5, 2.0), M3::ID), 0.5);
    h.add(tt.ell(v(0.0, 0.05, 4.5), v(2.35, 1.65, 2.1), M3::ID), 0.6);
    for s in [-1.0, 1.0] {
        h.add(tt.ell(v(s * 1.0, -1.25, 4.7), v(1.05, 0.6, 0.8), M3::ID), 0.15);
        for z in [3.45, 2.6] {
            h.add(tt.ell(v(s * 0.5, -1.42, z), v(0.5, 0.35, 0.42), M3::ID), 0.1);
        }
        h.add(tt.ell(v(s * 0.95, 1.2, 4.6), v(0.95, 0.6, 1.1), M3::ID), 0.15); // blades
        // shoulder strap
        lm(
            &mut h,
            &[v(s * 1.55, 1.0, 5.8), v(s * 1.5, 0.0, 6.35), v(s * 1.25, -1.35, 5.65)],
            &[0.52, 0.58, 0.5],
            5,
            cfg.pick(0.12, 0.35),
        );
        h.add(tt.sphere(v(s * 1.2, -1.7, 5.5), cfg.pick(0.32, 0.42)), cfg.pick(0.06, 0.25));
    }
    for t in linspace(0.0, 2.0 * PI, 14 + 1).take(14) {
        // leather strips over the hips
        let o = v(1.95 * t.cos(), 1.65 * t.sin(), 0.0);
        let e = v(2.65 * t.cos(), 2.3 * t.sin(), 0.0);
        let front = t.sin() < -0.2;
        let zz = if front { -0.5 } else { -1.35 };
        lm(
            &mut h,
            &[o + v(0.0, 0.0, 0.9), e + v(0.0, 0.0, zz + 0.4) - v(0.0, if front { 0.3 } else { 0.0 }, 0.0)],
            &[0.46, 0.5],
            3,
            0.04,
        );
        h.add(tt.sphere(e + v(0.0, if front { -0.3 } else { 0.0 }, zz + 0.5), cfg.pick(0.36, 0.42)), 0.03);
    }
    h.add(tt.ell(v(0.0, 0.0, 1.0), v(2.05, 1.72, 0.5), M3::ID), 0.08);
    // left arm: free, hauling at her wrist
    let (sh, el, wr) = (tt.p(v(2.5, -0.1, 5.4)), v(-6.6, 0.55, 10.4), v(-4.75, -0.75, 14.0));
    h.add(Sphere(sh, 1.05), 0.3);
    h.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.02, 1.0, 0.78], 6), 0.25);
    h.add(limb(&[el, el * 0.65 + wr * 0.35, wr], &[0.8, 0.9, 0.58], 6), 0.15);
    let ax = (WR_R - EL_R).unit();
    let c = EL_R + (WR_R - EL_R) * 0.62;
    h.add(limb(&[wr, c + (wr - c).unit() * 0.75], &[0.56, 0.62], 4), 0.15);
    let b = (wr - c - ax * (wr - c).dot(ax)).unit();
    let e = ax.cross(b);
    for i in 0..4 {
        let o = c + ax * (0.8 - 0.52 * i as f64);
        h.add(
            limb(
                &[o + b * 0.95, o + e * 0.95 + b * 0.35, o + e * 0.75 - b * 0.65],
                &[cfg.pick(0.38, 0.5), cfg.pick(0.37, 0.5), cfg.pick(0.35, 0.5)],
                5,
            ),
            cfg.pick(0.08, 0.25),
        );
    }
    h.add(
        limb(
            &[c + b * 0.95 + ax * 0.7, c - e * 0.9 + b * 0.3 + ax * 0.9, c - e * 0.7 - b * 0.5 + ax * 0.9],
            &[cfg.pick(0.38, 0.46), cfg.pick(0.37, 0.46), cfg.pick(0.33, 0.45)],
            5,
        ),
        0.07,
    );
    // right arm: a stone stump, snapped above the elbow
    let sr = tt.p(v(-2.25, -0.1, 5.2));
    let er = sr + v(1.3, -0.45, -2.0);
    h.add(Sphere(sr, 1.08), 0.3);
    h.add(limb(&[sr, er], &[1.08, 1.05], 4), 0.2);
    let d = (er - sr).unit();
    let nz = Noise3::new(0.75, seed + 3);
    let snap = move |p: V3| {
        let (x, y, z) = (p[0] - er[0], p[1] - er[1], p[2] - er[2]);
        let s = x * d[0] + y * d[1] + z * d[2];
        (0.1 - s - cfg.pick(0.36, 0.2) * nz.at(p)).max((x * x + y * y + z * z - s * s).max(0.0).sqrt() - 1.35)
    };
    h.sub(Func(snap, er - V3::splat(1.6), er + V3::splat(1.6)), 0.03);
    // neck
    h.add(limb(&[tt.p(v(0.0, 0.0, 6.0)), W.p(v(0.0, 0.4, -1.2))], &[1.0, 0.95], 4), 0.3);
    petrify(cfg, &mut h, seed);
    hoplite_head(cfg, &mut h);
    merge_at(f, &h, 0.1);
}

/// Union of the smaller field h with f.
fn merge_at(f: &mut Field, h: &Field, k: f64) {
    let [nx, ny, nz] = h.n.map(|n| h.h * (n as f64 - 3.0));
    f.map_box(h.lo + V3::splat(2.0 * h.h), h.lo + v(nx, ny, nz), |p, d| smin(d, h.sample(p).min(3.0), k));
}

/// Cracks along Voronoi edges and spalled skin below STONE; its border is torn and stands proud.
fn petrify(cfg: &Cfg, h: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    let (n1, n2) = (Noise3::new(1.8, seed + 1), Noise3::new(0.55, seed + 2));
    let spot = |_| V3([(-13.0, 1.0), (-13.0, 3.0), (-1.0, 19.0)].map(|(lo, hi)| rng.uniform(lo, hi)));
    let pts = (0..560).map(spot).collect::<Vec<_>>();
    let tree = Sites::new(pts, 2.0);
    let (width, depth, grit) = (cfg.pick(0.34, 0.3), cfg.pick(0.34, 0.14), cfg.pick(0.07, 0.0));
    h.ripple(0.6, |p: V3| {
        let V3([x, y, z]) = p;
        let n = n1.at(p);
        let mut edge = STONE + 0.9 * n - z;
        if y < -6.4 && z > 7.0 && x < -5.5 {
            edge = edge.max(0.35 * (10.9 - z) + 0.4); // the snapped arm is stone up to the shoulder
        }
        if edge <= 0.0 {
            return 0.0;
        }
        let [(_, a), (_, b)] = tree.nearest::<2>(p, 40.0);
        let crack = (1.0 - (b - a) / width).clamp(0.0, 1.0);
        let deep = ((n1.at(v(y, z, x)) + 0.75) / 0.4).clamp(0.15, 1.0);
        (edge / 0.12).min(1.0) * (depth * crack * deep - 0.1 + grit * n2.at(p))
    });
}

/// Corinthian helmet pushed back on the crown, his face bare: eyes wide, mouth open.
fn hoplite_head(cfg: &Cfg, h: &mut Field) {
    let lm = |h: &mut Field, q: &[V3], r: &[f64], n: usize, k: f64| {
        h.add(
            limb(
                &q.iter().copied().map(|x| W.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x * W.s).collect::<Vec<_>>(),
                n,
            ),
            k,
        )
    };
    h.add(W.ell(v(0.0, 0.25, 0.5), v(1.72, 1.95, 1.8), M3::ID), 0.2);
    h.add(W.ell(v(0.0, -0.6, -0.6), v(1.45, 1.3, 1.55), M3::ID), 0.3);
    for s in [-1.0, 1.0] {
        h.sub(W.ell(v(s * 0.72, -1.9, 0.12), v(0.55, cfg.pick(0.5, 0.4), 0.45), M3::ID), cfg.pick(0.15, 0.3));
        h.add(W.sphere(v(s * 0.72, -1.4, 0.1), 0.48), cfg.pick(0.03, 0.15));
        if !cfg.fdm {
            h.sub(W.sphere(v(s * 0.68, -1.93, 0.14), 0.17), 0.03);
        }
        lm(
            h,
            &[v(s * 0.18, -1.95, 0.62), v(s * 0.72, -2.0, 0.85), v(s * 1.35, -1.45, 0.5)],
            &[0.28, 0.34, 0.28],
            5,
            cfg.pick(0.28, 0.4),
        );
        h.add(W.ell(v(s * 0.95, -1.35, -0.55), v(0.5, 0.45, 0.4), M3::ID), 0.2);
    }
    lm(
        h,
        &[v(0.0, -1.75, 0.55), v(0.0, -2.2 + cfg.pick(0.0, 0.2), -0.1), v(0.0, -2.4 + cfg.pick(0.0, 0.3), -0.45)],
        &[cfg.pick(0.28, 0.4), cfg.pick(0.3, 0.45), cfg.pick(0.34, 0.5)],
        5,
        cfg.pick(0.14, 0.3),
    );
    h.sub(W.ell(v(0.0, -1.85, -1.3), v(0.5, cfg.pick(0.6, 0.45), 0.42), M3::ID), cfg.pick(0.08, 0.25));
    // short beard
    if cfg.fdm {
        h.add(W.ell(v(0.0, -1.1, -1.75), v(1.25, 1.0, 1.0), M3::ID), 0.35);
    }
    for x in (if !cfg.fdm { linspace(-1.35, 1.35, 8).collect::<Vec<_>>() } else { vec![] }).iter().copied() {
        let y = -1.75 + 0.45 * x * x;
        lm(
            h,
            &[
                v(x, y + 0.3, -1.2 - (if x.abs() < 0.7 { 0.45 } else { 0.0 })),
                v(x * 0.92, y - 0.05, -2.05),
                v(x * 0.75, y - 0.1, -2.55),
            ],
            &[cfg.pick(0.34, 0.45), cfg.pick(0.38, 0.48), cfg.pick(0.28, 0.42)],
            4,
            0.1,
        );
    }
    lm(
        h,
        &[v(-0.95, -1.5, -1.25), v(-0.4, -1.95, -0.85), v(0.4, -1.95, -0.85), v(0.95, -1.5, -1.25)],
        &[0.24, 0.3, 0.3, 0.24],
        5,
        cfg.pick(0.14, 0.3),
    );
    // helmet: bowl, brow band, cheek pieces lifted off the face, crest
    h.add(W.ell(v(0.0, 0.65, 0.95), v(2.05, 2.2, 1.9), M3::ID), 0.05);
    lm(
        h,
        &[
            v(-1.95, 0.2, -0.3),
            v(-1.75, -0.75, 1.0),
            v(-0.9, -1.4, 1.65),
            v(0.0, -1.6, 1.5),
            v(0.9, -1.4, 1.65),
            v(1.75, -0.75, 1.0),
            v(1.95, 0.2, -0.3),
        ],
        &vec![cfg.pick(0.3, 0.42); 2],
        5,
        cfg.pick(0.08, 0.2),
    );
    for s in [-1.0, 1.0] {
        lm(
            h,
            &[v(s * 1.85, 0.3, 0.2), v(s * 1.95, 0.55, -0.9), v(s * 1.6, 0.9, -1.7)],
            &[0.55, cfg.pick(0.58, 0.66), cfg.pick(0.46, 0.6)],
            5,
            cfg.pick(0.12, 0.5),
        );
    }
    lm(h, &[v(-1.6, 1.7, -0.6), v(0.0, 2.85, -0.9), v(1.6, 1.7, -0.6)], &[0.4, 0.45, 0.4], 5, 0.1); // neck guard
    let cc = monster::loft::curve3(
        &[v(0.0, -1.5, 2.55), v(0.0, -0.4, 3.45), v(0.0, 1.2, 3.55), v(0.0, 2.7, 2.5), v(0.0, 3.5, 0.8), v(0.0, 3.6, -0.9)],
        26,
    );
    for i in 0..25 {
        let o = (cc[i + 1] - cc[i]).cross(v(1.0, 0.0, 0.0)).unit();
        let o = if o.dot(cc[i] - v(0.0, 0.6, 0.6)) > 0.0 { o } else { -o };
        let w = cfg.pick(0.44, 0.66);
        let ll = 0.75 + 0.35 * (PI * i as f64 / 24.0).sin();
        h.add(
            limb(&[W.p(cc[i] - o * 0.75), W.p(cc[i] + o * ll * (1.0 + 0.1 * (if i % 2 == 0 { 1.0 } else { -1.0 })))], &[w, w], 2),
            cfg.pick(0.03, 0.12),
        );
    }
    lm(h, &cc.iter().copied().step_by(5).map(|c| c * 0.82 + v(0.0, 0.12, 0.12)).collect::<Vec<_>>(), &[0.4, 0.4], 5, 0.05);
}

/// The sword arm, stone, broken off and lying on the flags; the fist still grips a leaf-bladed sword.
fn lost_arm(cfg: &Cfg, f: &mut Field, seed: u64) {
    let z = 1.05;
    let (a, e, w) = (v(-7.2, -8.7, z + 0.05), v(-4.8, -9.7, z + 0.1), v(-2.1, -9.6, z));
    f.add(limb(&[a, e], &[0.98, 0.82], 4), 0.08);
    f.add(limb(&[e, e * 0.6 + w * 0.4, w], &[0.84, 0.92, 0.62], 6), 0.15);
    let d = (a - e).unit();
    let nz = Noise3::new(0.75, seed + 5);
    f.sub(
        Func(
            |p: V3| smax(-((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) + 0.1 - 0.45 * nz.at(p), 0.45 - p[2], 0.1),
            a - V3::splat(1.7),
            a + V3::splat(1.7),
        ),
        0.03,
    );
    let vv = (w - e).unit();
    let c = w + vv * 0.75;
    f.add(Ellipsoid(c, v(0.95, 0.85, 0.8), M3::ID), 0.15);
    let b = v(0.94, 0.3, 0.0).unit();
    let q = v(0.0, 0.0, 1.0).cross(b);
    for i in 0..4 {
        let o = c + b * (0.75 - 0.5 * i as f64);
        f.add(
            limb(
                &[o - q * 0.2 + v(0.0, 0.0, 0.75), o - q * 0.95 + v(0.0, 0.0, 0.45), o - q * 0.95 - v(0.0, 0.0, 0.4)],
                &[cfg.pick(0.36, 0.46), cfg.pick(0.37, 0.46), cfg.pick(0.34, 0.45)],
                4,
            ),
            0.06,
        );
    }
    f.add(limb(&[c - b * 1.7, c + b * 1.2], &[0.42, 0.42], 2), 0.04);
    f.add(Sphere(c - b * 1.9, 0.62), 0.05);
    f.add(Cuboid(c + b * 1.45, v(1.25, 0.36, 0.42), 0.15, M3([q, b, v(0.0, 0.0, 1.0)])), 0.05); // guard
    let ll = 5.2;
    let blade = move |p: V3| {
        let s = (p[0] - c[0]) * b[0] + (p[1] - c[1]) * b[1] - 1.6;
        let t = ((p[0] - c[0]) * q[0] + (p[1] - c[1]) * q[1]).abs();
        let u = (s / ll).clamp(0.0, 1.0);
        let hw = (0.72 + 0.32 * (PI * ((u - 0.15) / 0.85).clamp(0.0, 1.0)).sin())
            * (1.0 - ((u - 0.55) / 0.45).clamp(0.0, 1.0).powf(1.7)).clamp(0.0, 1.0).sqrt();
        let th = 0.42 - 0.22 * t / 0.9 + 0.12 * (1.0 - t / 0.16).clamp(0.0, 1.0);
        let zc = z - 0.05;
        smax(smax(t - hw, (-s).max(s - ll), 0.1) * 0.8, (p[2] - zc - th).max(zc - 1.0 - p[2]), 0.08)
    };
    f.add(Func(blade, c + v(-1.5, -1.5, -1.6), c + v(8.0, 4.0, 1.0)), 0.05);
}

fn temple(cfg: &Cfg, f: &mut Field, rr: f64, seed: u64) {
    let (n1, n2) = (Noise3::new(2.2, seed + 7), Noise3::new(0.6, seed + 8));
    f.add(yokai::ground(rr, Style::Flagstone, seed, 0.12, cfg.pick(1.1, 0.9)), 0.0);
    let t = v(EN[1], -EN[0], 0.0).unit();
    let step = move |p: V3| {
        let e = p[0] * EN[0] + p[1] * EN[1] - EC;
        let s = p[0] * t[0] + p[1] * t[1];
        let z0 = 0.0 * p[2];
        let chip = 0.3 * n1.at(p) + 0.1 * n2.at(p);
        let joint = (modulo(s + 2.4, 6.2) - 3.1).abs().min((e - 5.6).abs() + (if e < 1.0 { 9.0 } else { 0.0 }));
        let top = STEP + 0.1 * n1.at(v(p[0], p[1], z0)) + 0.04 * n2.at(v(p[0], p[1], z0))
            - 0.28 * (1.0 - joint / 0.35).clamp(0.0, 1.0)
            - 0.25 * (-((s - 3.5) / 2.2).powi(2) - (e / 1.6).powi(2)).exp();
        let nose = if p[2] > 1.0 { 0.0 } else { 0.3 }; // moulding under the tread
        let front = -(e - nose) + 0.28 * (1.0 - (modulo(s + 2.4, 6.2) - 3.1).abs() / 0.25).clamp(0.0, 1.0) + chip * 0.8;
        let rim = (p[0] * p[0] + p[1] * p[1]).sqrt() - (rr - 0.45) + chip * 0.4;
        smax(smax(front, p[2] - top, cfg.pick(0.5, 0.9)), rim, 0.35) * 0.7
    };
    f.add(Func(step, v(-rr, -rr, -0.7), v(rr, rr, 2.6)), 0.05);
}

/// Stump of a fluted column, snapped, on its base mouldings.
fn column(cfg: &Cfg, f: &mut Field, seed: u64) {
    let c = v(-6.3, 6.6, STEP);
    let top = v(0.22, -0.26, 1.0).unit();
    let (n1, n2) = (Noise3::new(1.7, seed + 11), Noise3::new(0.6, seed + 12));
    let shaft = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let a = y.atan2(x);
        let r = (x * x + y * y).sqrt();
        let fl = cfg.pick(0.34, 0.3) * (1.5 * (4.0 * a).cos().abs() - 0.75).clamp(0.0, 1.0).powf(0.7);
        let lost = 0.4 * (n1.at(p) - 0.55).clamp(0.0, 1.0) + 0.05 * n2.at(p);
        let br = x * top[0] + y * top[1] + z * top[2] - 9.0
            + cfg.pick(0.7, 0.5) * n1.at(v(p[0], p[1], 0.0 * p[2]))
            + cfg.pick(0.14, 0.05) * n2.at(v(p[0], p[1], 0.0 * p[2]));
        smax(r - 2.55 + 0.035 * z + fl + lost, br * 0.7, cfg.pick(0.25, 0.4)) * 0.75
    };
    f.add(Func(shaft, c + v(-3.0, -3.0, -0.3), c + v(3.0, 3.0, 13.0)), 0.05);
    f.add(Ring(c + v(0.0, 0.0, 0.55), UP, 2.45, 0.6), 0.05);
    f.add(Ring(c + v(0.0, 0.0, 1.45), UP, 2.35, 0.36), 0.05);
}

/// His bronze shield, propped on the step: wide rim, and an owl in relief.
fn shield(cfg: &Cfg, f: &mut Field) {
    let ll = Local { c: v(6.7, -5.3, 3.15), r: rot(50.0, 0.0, 24.0), s: 1.0 };
    let rr = 2.8;
    let bowl = move |p: V3| {
        let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = [0, 1, 2].map(|i| ll.r.0[i][0] * q[0] + ll.r.0[i][1] * q[1] + ll.r.0[i][2] * q[2]);
        let r = (x * x + y * y).sqrt();
        let s = z - 0.85 * (1.0 - (r / rr).powi(2)).clamp(0.0, 1.0).sqrt();
        let dent = 0.25 * (-((x - 1.5).powi(2) + (y + 1.3).powi(2)) / 0.5).exp();
        smax((s + dent).max(-(s + cfg.pick(1.05, 1.4))), r - rr, 0.1) * 0.8
    };
    f.add(Func(bowl, ll.c - V3::splat(4.0), ll.c + V3::splat(4.0)), 0.06);
    f.add(Ring(ll.p(v(0.0, 0.0, -0.1)), ll.r.0[2].unit(), rr - 0.1, cfg.pick(0.5, 0.64)), 0.1);
    if !cfg.fdm {
        for i in 0..22 {
            let a = 2.0 * PI * i as f64 / 22.0;
            f.add(ll.sphere(v((rr - 0.75) * a.cos(), (rr - 0.75) * a.sin(), 0.45), 0.22), 0.06);
        }
    }
    f.add(ll.ell(v(0.0, -0.2, -0.95), v(2.7, 2.7, cfg.pick(1.0, 1.3)), M3::ID), 0.5); // the block it leans on
    // owl of Athena
    f.add(ll.ell(v(0.0, -0.35, 0.8), v(0.95, 1.35, 0.45), M3::ID), 0.05);
    f.add(ll.ell(v(0.0, 1.05, 0.8), v(1.0, 0.75, 0.45), M3::ID), 0.08);
    for s in [-1.0, 1.0] {
        if !cfg.fdm {
            f.add(Ring(ll.p(v(s * 0.46, 1.1, 1.12)), ll.r.0[2].unit(), 0.36, cfg.pick(0.15, 0.22)), /*k*/ 0.06)
        } else {
            f.sub(ll.sphere(v(s * 0.46, 1.15, 1.35), 0.24), /*k*/ 0.1)
        };
        f.add(ll.cone(v(s * 0.75, 1.5, 0.9), v(s * 0.95, 1.95, 0.75), 0.3, 0.26), cfg.pick(0.1, 0.25));
        f.add(
            limb(
                &[ll.p(v(s * 0.85, 0.3, 1.0)), ll.p(v(s * 1.25, -0.6, 0.85)), ll.p(v(s * 0.75, -1.7, 0.75))],
                &[0.28, 0.38, 0.28],
                5,
            ),
            cfg.pick(0.12, 0.3),
        );
    }
    f.add(ll.cone(v(0.0, 0.95, 1.2), v(0.0, 0.65, 1.2), 0.22, 0.15), 0.03);
}

/// An older victim's stone head, broken off at the neck, and rubble.
fn relics(cfg: &Cfg, f: &mut Field, seed: u64) {
    let hh = Local { c: v(8.2, 7.0, STEP + 1.25), r: rot(0.0, 0.0, 60.0) * rot(-62.0, 0.0, 0.0) * rot(0.0, 25.0, 0.0), s: 0.92 };
    f.add(hh.ell(v(0.0, 0.2, 0.4), v(1.7, 1.9, 1.75), M3::ID), 0.1);
    f.add(hh.ell(v(0.0, -0.5, -0.7), v(1.35, 1.2, 1.4), M3::ID), 0.3);
    f.add(
        limb(&[hh.p(v(0.0, -1.65, 0.4)), hh.p(v(0.0, -2.1, -0.4))], &[cfg.pick(0.24, 0.45), cfg.pick(0.32, 0.55)], 4),
        cfg.pick(0.1, 0.35),
    );
    for s in [-1.0, 1.0] {
        f.sub(hh.ell(v(s * 0.65, -1.75, 0.15), v(0.42, cfg.pick(0.4, 0.3), 0.28), M3::ID), cfg.pick(0.12, 0.3));
        f.add(hh.ell(v(s * 1.65, 0.1, 0.0), v(0.25, 0.4, 0.55), M3::ID), cfg.pick(0.08, 0.4));
    }
    f.sub(hh.ell(v(0.0, -1.65, -1.2), v(0.42, cfg.pick(0.45, 0.3), 0.3), M3::ID), cfg.pick(0.08, 0.3));
    for i in 0..9 {
        // curls
        let a = (-100.0 + 25.0 * i as f64).to_radians();
        f.add(hh.sphere(v(1.55 * a.sin(), -1.0 * a.cos() - 0.1, 1.45), cfg.pick(0.5, 0.62)), cfg.pick(0.08, 0.2));
    }
    let mut rng = Rng::new(seed + 20);
    for (x, y, r) in [
        (-9.3, 2.6, 0.8),
        (-2.8, 8.9, 0.9),
        (-1.2, 10.4, 0.6),
        (-10.6, 4.0, 0.55),
        (-8.4, -9.0 + 1.6, 0.55),
        (1.5, -5.4, 0.7),
        (2.6, -4.6, 0.5),
        (3.4, 10.6, 0.7),
    ] {
        let p = lay(f, x, y, 0.0, 3.5);
        f.add(
            Cuboid(
                p + v(0.0, 0.0, r * 0.35),
                v(r * cfg.pick(1.0, 1.15), r * cfg.pick(0.8, 1.0), r * cfg.pick(0.7, 0.9)),
                0.12,
                {
                    let r = rng.uniforms(-30.0, 30.0, 2);
                    rot(r[0], r[1], rng.uniform(0.0, 90.0))
                },
            ),
            0.06,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 451;
    let mut f = yokai::new_field(cfg, 25.0, 38.0, 0.088);
    let rr = base_dims(25.0).2;
    body(cfg, &mut f, seed);
    skin(cfg, &mut f, seed + 2, HIP, KNEE, 1.9, 1.3, 0.7, 0.075);
    cords(cfg, &mut f); // before the arms: it probes the surface of the trunk
    arms(cfg, &mut f, seed);
    face(cfg, &mut f);
    let head_top = G.p(v(0.0, 0.75, 3.1))[2];
    hair(cfg, &mut f);
    temple(cfg, &mut f, rr, seed);
    column(cfg, &mut f, seed);
    shield(cfg, &mut f);
    relics(cfg, &mut f, seed);
    lost_arm(cfg, &mut f, seed);
    hoplite(cfg, &mut f, seed);
    hands(cfg, &mut f);
    bow(cfg, &mut f);
    figure(yokai::finish(cfg, &mut f, 25.0, 0.012)?, &[("head_top", head_top)])
}
