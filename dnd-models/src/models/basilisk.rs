//! Basilisk, Medium, 25 mm base: it eats what it has turned to stone.
use crate::bases::{Style, base_dims};
use crate::geom::M3;
use crate::geom::{V3, interp, linspace, modulo, rot, v};
use crate::kits::common::{Sites, gradient};
use crate::kits::limbs::limb;
use crate::kits::monster;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::kits::prims::Tri;
use crate::kits::prims::{Inter, Plane};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::bounds;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

/// Ankle, direction of the toes, size, and which way is up for a foot in the air. They are added after the hide, so that toes
/// and claws stay clean.
type Foot = (V3, V3, f64, Option<V3>);
const SPINE: [[f64; 5]; 13] = [
    [0.3, -4.0, 17.3, 2.2, 2.1],
    [0.4, -1.6, 16.4, 2.25, 2.2],
    [0.2, 0.9, 14.4, 2.8, 2.6],
    [-0.4, 3.2, 11.9, 3.3, 2.9],
    [-1.0, 5.3, 9.0, 3.4, 2.9],
    [-0.9, 7.2, 6.2, 3.2, 2.7],
    [0.9, 8.3, 4.2, 2.7, 2.3],
    [4.2, 8.0, 2.9, 1.95, 1.75],
    [7.6, 5.7, 1.9, 1.45, 1.35],
    [9.8, 2.2, 1.4, 1.1, 1.05],
    [10.4, -1.6, 1.15, 0.85, 0.8],
    [9.9, -4.6, 1.2, 0.62, 0.6],
    [8.4, -5.6, 2.2, 0.42, 0.42],
];
static HR: LazyLock<M3> = LazyLock::new(|| rot(9.0, 0.0, 9.0));
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.3, -4.2, 17.3), r: *HR, s: 1.0 });
static UP: LazyLock<Local> = LazyLock::new(|| Local { c: HEAD.c, r: *HR * rot(-9.0, 0.0, 0.0), s: 1.0 });
static LO: LazyLock<Local> = LazyLock::new(|| Local { c: HEAD.c, r: *HR * rot(21.0, 0.0, 0.0), s: 1.0 });
static KN_Z: LazyLock<V3> = LazyLock::new(|| v(-0.62, 0.28, 0.74).unit());
static KN_Y: LazyLock<V3> = LazyLock::new(|| -(v(-0.05, -0.92, 0.36) - *KN_Z * v(-0.05, -0.92, 0.36).dot(*KN_Z)).unit());
static KN: LazyLock<Local> = LazyLock::new(|| Local { c: v(2.7, -6.0, 2.2), r: M3([KN_Y.cross(*KN_Z), *KN_Y, *KN_Z]), s: 0.94 });
/// The body as a tube with scales: coordinates along and round the spine for every point near it.
struct Spine {
    c: Vec<V3>,
    /// Half width and half height.
    r: Vec<[f64; 2]>,
    /// Along the spine, up the back, sideways.
    t: Vec<V3>,
    u: Vec<V3>,
    s: Vec<V3>,
    ds: Vec<f64>,
    sites: Sites,
    /// Scales round the body, and the rows of them up to each point.
    around: f64,
    row: Vec<f64>,
    arc: Vec<f64>,
    plate: f64,
}

/// Values along the spine at the fractional index i.
fn along(a: &[f64], i: f64) -> f64 {
    let k = (i as usize).min(a.len() - 2);
    a[k] + (a[k + 1] - a[k]) * (i - k as f64)
}

fn running(a: impl Iterator<Item = f64>) -> Vec<f64> {
    a.scan(0.0, |sum, x| {
        *sum += x;
        Some(*sum)
    })
    .collect()
}

impl Spine {
    fn new(cfg: &Cfg) -> Spine {
        let n = 900;
        let thin = cfg.pick(0.3, 0.55);
        let rows = monster::loft::curve(&SPINE, n);
        let c: Vec<V3> = rows.iter().map(|q| v(q[0], q[1], q[2])).collect();
        let r: Vec<[f64; 2]> = rows.iter().map(|q| [q[3].max(thin), q[4].max(thin)]).collect();
        let grad = gradient(&c);
        let ds: Vec<f64> = grad.iter().map(|g| g.len()).collect();
        let t: Vec<V3> = grad.iter().map(|g| g.unit()).collect();
        // what "up the back" means along the line: behind the neck, on top of the tail
        let back = |q: f64| v(0.0, interp(q, &[0.0, 0.1, 0.45, 0.6], &[0.2, 0.7, 0.8, 0.0]), 1.0);
        let u: Vec<V3> = linspace(0.0, 1.0, n).zip(&t).map(|(q, t)| (back(q) - *t * back(q).dot(*t)).unit()).collect();
        let s = t.iter().zip(&u).map(|(t, u)| t.cross(*u)).collect();
        let around = cfg.pick(24.0, 16.0);
        let row = running(ds.iter().zip(&r).map(|(ds, r)| ds * around / (PI * (r[0] + r[1])) / 1.05));
        let arc = running(ds.iter().copied());
        Spine { sites: Sites::new(c.clone(), 0.5), c, r, t, u, s, ds, around, row, arc, plate: cfg.pick(1.05, 1.5) }
    }

    /// Distance to the smooth tube, angle from the back (+ on its left), index along the spine; far points give 9.
    fn coords(&self, p: V3) -> (f64, f64, f64) {
        let [(i, near)] = self.sites.nearest::<1>(p, 4.6);
        if near > 4.6 {
            return (9.0, 0.0, 0.0);
        }
        let (w, r, last) = (p - self.c[i], self.r[i], self.c.len() - 1);
        let (ax, u, s) = (w.dot(self.t[i]), w.dot(self.u[i]), w.dot(self.s[i]));
        let k = (s / r[0]).hypot(u / r[1]);
        let g = (s / r[0].powi(2)).hypot(u / r[1].powi(2)) + 1e-6;
        let thin = r[0].min(r[1]);
        let mut d = if k < 0.3 { (k - 1.0) * thin } else { k * (k - 1.0) / g };
        if (i == 0 || i == last) && ax != 0.0 {
            d = (d + thin).max(0.0).hypot(ax) - thin;
        }
        (d, (-s).atan2(u), (i as f64 + (ax / self.ds[i]).clamp(-1.0, 1.0)).clamp(0.0, last as f64))
    }

    /// Height of the scales at p (mm, outward), and the distance to the smooth tube.
    fn relief(&self, p: V3) -> (f64, f64) {
        let (d, a, i) = self.coords(p);
        let row = along(&self.row, i);
        let (j, w) = (row.floor(), row - row.floor());
        let q = modulo(a / (2.0 * PI) * self.around + 0.5 * modulo(j, 2.0), 1.0);
        let e = (2.0 * q - 1.0).abs();
        let clip = |x: f64| x.clamp(0.0, 1.0);
        let tip = clip(1.0 - e.powf(2.2)); // scale: domed across, rising toward the tail
        let scale = tip * (0.35 + 0.65 * w) * clip((1.0 - w) / 0.16) + 0.3 * clip(1.0 - e / 0.22) * clip((1.0 - w) / 0.25);
        let b = modulo(along(&self.arc, i) / self.plate, 1.0);
        let plate = (0.25 + 0.75 * b) * clip((1.0 - b) / 0.15);
        let m = clip((a.abs() - 2.1) / 0.12);
        (scale * (1.0 - m) + plate * m, d)
    }
}

/// Broken boulder: a convex block of `planes` random faces, bedded and pitted.
fn crag(c: V3, size: V3, planes: usize, seed: u64) -> impl Prim {
    let mut rng = Rng::new(seed);
    let faces: Vec<V3> = (0..planes).map(|_| rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.7), |a, b| a * b).unit()).collect();
    let faces: Vec<(V3, f64)> =
        faces.into_iter().map(|n| (n, n.zip(size, |a, b| a * b).len() * rng.uniform(0.78, 0.95))).collect();
    let (n1, n2) = (Noise3::new(1.7, seed + 1), Noise3::new(0.6, seed + 2));
    let fn_ = move |p: V3| {
        let d = faces.iter().map(|(n, q)| n.dot(p - c) - q).reduce(|a, b| smax(a, b, 0.25)).unwrap();
        let a = n1.at(p);
        let bed = (modulo((p[2] + 0.25 * p[0] + 0.5 * a) / 1.5, 1.0) - 0.5).abs() * 2.0;
        d + 0.3 * a + 0.1 * n2.at(p) + 0.3 * (1.0 - bed / 0.25).clamp(0.0, 1.0)
    };
    Func(fn_, c - size * 1.15 - V3::splat(0.4), c + size * 1.15 + V3::splat(0.4))
}

fn ground(f: &mut Field, rr: f64, rng: &mut Rng, seed: u64) {
    f.add(yokai::ground(rr, Style::Rocky, seed, 0.15, 1.0), 0.0);
    f.add(crag(v(-0.6, 3.9, 1.8), v(7.4, 6.0, 7.6), 26, seed + 3), 0.15);
    f.add(crag(v(-5.9, 1.6, 1.6), v(4.2, 4.0, 5.6), 18, seed + 8), 0.15);
    f.add(crag(v(5.0, 1.6, 1.4), v(3.7, 4.0, 5.4), 18, seed + 13), 0.15);
    for (x, y, r) in [(-10.6_f64, -1.2, 0.95_f64), (-0.9, 10.6, 0.7), (11.2, 4.6, 0.55), (5.6, -10.6, 0.5), (-9.9, 3.4, 0.7)] {
        let g = lay(f, x, y, 0.0, 9.0);
        f.add(crag(g + v(0.0, 0.0, r * 0.3), v(r * 1.25, r, r * 0.95), 10, rng.integers(0, 1000000) as u64), 0.08);
    }
}

/// Snaps a limb off at p, square to d, with a rough face; everything beyond within r goes.
fn snap(cfg: &Cfg, f: &mut Field, p: V3, d: V3, r: f64, seed: u64) {
    let n1 = Noise3::new(0.85, seed);
    let d = d.unit();
    let rough = cfg.pick(0.42, 0.252);
    let fn_ = move |at: V3| {
        let h = (at - p).dot(d);
        let q = ((at - p).dot(at - p) - h * h).max(0.0).sqrt();
        (0.45 - at[2]).max(-h + rough * n1.at(at)).max((q - r).max(h - 3.0))
    };
    let b = r.hypot(3.0) + 0.3;
    f.sub(Func(fn_, p - V3::splat(b), p + V3::splat(b)), 0.06);
}

/// Jagged crack in the surface seen from direction d (both in the frame L).
fn crack(cfg: &Cfg, f: &mut Field, ll: &Local, pts: &[V3], d: V3, r: f64) {
    if cfg.fdm {
        return;
    }
    let mut rng = Rng::new((pts[0][0].abs() * 100.0) as u64 + 5);
    let mut qq = Vec::new();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        for t in [0.0, 0.33, 0.66] {
            qq.push(a * (1.0 - t) + b * t + V3(std::array::from_fn(|_| rng.uniform(-0.16, 0.16))));
        }
    }
    qq.push(pts[pts.len() - 1]);
    let ww = qq.iter().copied().map(|q| f.surface_point(ll.p(q), ll.r * d.unit(), 5.0)).collect::<Vec<_>>();
    let ww = ww.into_iter().flatten().collect::<Vec<_>>();
    for (a, b) in ww.windows(2).map(|w| (w[0], w[1])) {
        if (a - b).len() < 1.6 {
            f.sub(Cone(a, b, r, r), 0.03);
        }
    }
}

/// Open or clenched human hand in a gauntlet; the palm faces fwd x side.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, fwd: V3, side: V3, curl: f64, s: f64, spread: f64) {
    let fwd = fwd.unit();
    let side = (side - fwd * side.dot(fwd)).unit();
    let pn = fwd.cross(side);
    let mm = M3([side, fwd, pn]);
    let c = wr + fwd * 1.1 * s;
    f.add(Ellipsoid(c, v(1.05, 1.15, 0.6) * s, mm), 0.2);
    let r = cfg.pick(0.36, 0.52);
    for (i, x) in [-0.78, -0.27, 0.27, 0.78].into_iter().enumerate() {
        let a = 0.28 * x * spread;
        let b = c + side * x * s + fwd * 0.75 * s;
        let q = (fwd * a.cos() + side * a.sin() * 1.8).unit();
        let ln = [1.0, 1.2, 1.15, 0.9][i] * s;
        let m = b + q * ln;
        let e = m + (q * (1.0 - curl) + pn * curl).unit() * ln * 0.95;
        f.add(limb(&[b, m, e], &[r * 1.12, r * 1.05, r * 0.95], 3), 0.05);
    }
    let b = c - side * 0.85 * s - fwd * 0.2 * s;
    f.add(
        limb(
            &[b, b - side * 0.75 * s + fwd * 0.5 * s + pn * 0.2, b - side * 0.95 * s + fwd * 1.3 * s + pn * 0.4],
            &[r * 1.25, r * 1.1, r],
            4,
        ),
        0.08,
    );
}

/// Elbow cop, vambrace and cuff.
fn plate_arm(cfg: &Cfg, f: &mut Field, el: V3, wr: V3, s: f64) {
    let d = (wr - el).unit();
    f.add(limb(&[el, el * 0.6 + wr * 0.4, wr], &[1.0 * s, 1.18 * s, 0.82 * s], 5), 0.1);
    f.add(Sphere(el, 1.22 * s), 0.06);
    f.add(Ring(el, d.cross(v(0.2, 0.9, 0.3)).unit(), 1.15 * s, cfg.pick(0.3, 0.4)), 0.06);
    f.add(Cone(el * 0.25 + wr * 0.75, wr + d * 0.1, 0.92 * s, 1.18 * s), 0.05); // flared cuff
    f.add(Ring(wr + d * 0.1, d.unit(), 1.05 * s, cfg.pick(0.26, 0.36)), 0.05);
}

fn knight(cfg: &Cfg, f: &mut Field) {
    let kk = &KN;
    let lm = |f: &mut Field, q: &[V3], r: &[f64], n: usize, k: f64| {
        f.add(
            limb(
                &q.iter().copied().map(|x| kk.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x * kk.s).collect::<Vec<_>>(),
                n,
            ),
            /*k*/ k,
        )
    };
    // breastplate with a medial ridge, over a waist of lames
    f.add(kk.ell(v(0.0, 0.0, 0.2), v(2.35, 1.9, 1.7), M3::ID), 0.1);
    f.add(kk.ell(v(0.0, 0.0, 2.0), v(2.15, 1.75, 2.2), M3::ID), 0.3);
    f.add(kk.ell(v(0.0, -0.15, 4.3), v(2.95, 2.25, 2.5), M3::ID), 0.25);
    lm(f, &[v(0.0, -1.75, 1.9), v(0.0, -2.55, 3.7), v(0.0, -2.1, 5.8)], &[0.25, 0.4, 0.25], 5, 0.4);
    for (z, a, b) in [(1.75, 2.15, 1.85), (0.9, 2.35, 2.0), (0.05, 2.6, 2.2), (-0.85, 2.85, 2.45)] {
        // fauld
        let pts = linspace(-1.75, 1.75, 11).map(|t| v(a * t.sin(), -b * t.cos(), z - 0.25 * t.cos())).collect::<Vec<_>>();
        lm(f, &pts, &[0.5, 0.55, 0.5], 2, 0.06);
    }
    // neck roll
    lm(
        f,
        &linspace(-1.6, 1.6, 9).map(|t| v(1.75 * t.sin(), -1.75 * t.cos() - 0.1, 6.2 - 0.35 * t.cos())).collect::<Vec<_>>(),
        &vec![cfg.pick(0.33, 0.45); 2],
        2,
        0.08,
    );
    f.add(kk.cone(v(0.0, 0.1, 5.8), v(0.0, -0.05, 7.6), 1.35, 1.2), 0.15); // gorget
    // sword belt, thrown up askew
    lm(
        f,
        &linspace(-1.4, 1.4, 9).map(|t| v(2.5 * t.sin(), -2.35 * t.cos(), -0.5 + 0.55 * t.sin())).collect::<Vec<_>>(),
        &[0.32, 0.36, 0.32],
        2,
        0.05,
    );
    f.add(kk.cuboid(v(0.3, -2.75, -0.45), v(0.6, 0.3, 0.5), 0.12, M3::ID), 0.04);
    // left arm up before his eyes
    let (sh, el, wr) = (kk.p(v(2.9, -0.1, 5.4)), v(5.0, -7.0, 7.6), v(4.7, -9.0, 9.9));
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.2, 1.12, 0.98], 5), 0.15);
    plate_arm(cfg, f, el, wr, 0.94);
    let fwd = v(0.12, -0.3, 1.0).unit();
    hand(cfg, f, wr + fwd * 0.15, fwd, v(-0.95, -0.35, 0.0), 0.22, 1.0, 1.35);
    for s in [-1.0, 1.0] {
        // pauldrons of three lames
        for (i, V3([x, z, r])) in [v(2.75, 5.85, 1.55), v(3.15, 5.25, 1.45), v(3.4, 4.65, 1.3)].into_iter().enumerate() {
            if s < 0.0 && i == 2 {
                continue;
            }
            f.add(kk.ell(v(s * x, 0.0, z), v(r, 1.62 - 0.1 * i as f64, r * 0.72), rot(0.0, s * 40.0, 0.0)), 0.05);
        }
    }
    snap(cfg, f, kk.p(v(-3.55, -0.1, 4.7)), kk.r * v(-0.85, -0.25, -0.35), 2.3, 71);
    f.add(kk.ell(v(-3.0, -0.1, 4.9), v(0.8, 0.8, 0.8), M3::ID), 0.1);
    // legs: the left knee drawn up, the right snapped at the knee
    let (hp, kn, an) = (kk.p(v(1.3, -0.4, -0.6)), v(6.8, -7.8, 5.4), v(7.1, -6.7, 1.5));
    f.add(limb(&[hp, hp * 0.5 + kn * 0.5, kn], &[1.6, 1.5, 1.15], 5), 0.2);
    f.add(limb(&[hp * 0.55 + kn * 0.45, kn * 0.9 + hp * 0.1], &[1.66, 1.36], 3), 0.05); // cuisse
    greave(cfg, f, kn, an, v(0.1, -1.0, 0.0).unit());
    let (hp, kn) = (kk.p(v(-1.2, -0.6, -0.9)), v(3.6, -10.0, 1.6));
    f.add(limb(&[hp, hp * 0.4 + kn * 0.6, kn * 1.1 - hp * 0.1], &[1.6, 1.5, 1.35], 5), 0.2);
    let d = (kn - hp).unit();
    f.add(Ring(kn - d * 1.1, d.unit(), 1.42, cfg.pick(0.28, 0.38)), 0.05);
    snap(cfg, f, kn, d, 2.4, 72);
    knight_head(cfg, f);
    crack(
        cfg,
        f,
        kk,
        &[v(-2.2, 0.0, 5.2), v(-1.0, 0.0, 4.4), v(-0.5, 0.0, 3.2), v(0.9, 0.0, 2.6), v(1.4, 0.0, 1.4)],
        v(0.0, -1.0, 0.0),
        0.17,
    );
    crack(cfg, f, kk, &[v(-1.0, 0.0, 4.4), v(-1.9, 0.0, 3.4), v(-1.6, 0.0, 2.4)], v(0.0, -1.0, 0.0), 0.17);
    crack(cfg, f, kk, &[v(1.9, 0.0, 5.6), v(1.2, 0.0, 4.7), v(1.6, 0.0, 3.9)], v(0.0, -1.0, 0.0), 0.17);
}

fn greave(cfg: &Cfg, f: &mut Field, kn: V3, an: V3, toe: V3) {
    let d = (an - kn).unit();
    f.add(limb(&[kn, kn * 0.6 + an * 0.4, an], &[1.15, 1.28, 0.92], 5), 0.08);
    f.add(Sphere(kn, 1.42), 0.06);
    let side = d.cross(toe).unit();
    let front = (toe - d * toe.dot(d)).unit();
    f.add(Ring(kn, side.unit(), 1.35, cfg.pick(0.28, 0.38)), 0.06);
    f.add(limb(&[kn + front * 0.9 + d * 0.8, an + front * 0.72 - d * 0.4], &[0.42, 0.34], 3), 0.15); // ridge of the greave
    f.add(Ring(kn * 0.72 + an * 0.28, d.unit(), 1.22, cfg.pick(0.24, 0.34)), 0.05);
    let b = an + d * 0.55;
    let mm = M3([front.cross(-d).unit(), front, -d]);
    f.add(Ellipsoid(b + front * 0.95, v(1.0, 2.05, 0.85), mm), 0.12); // sabaton
    for i in 0..3 {
        f.add(
            Ellipsoid(b + front * (0.9 + 0.65 * i as f64) - d * 0.05, v(1.05 - 0.1 * i as f64, 0.4, 0.93 - 0.14 * i as f64), mm),
            0.05,
        );
    }
}

fn knight_head(cfg: &Cfg, f: &mut Field) {
    let gg = Local { c: KN.p(v(0.0, -0.25, 9.0)), r: KN.r * rot(4.0, 32.0, -8.0), s: 1.0 };
    let lm = |f: &mut Field, q: &[V3], r: &[f64], n: usize, k: f64| {
        f.add(
            limb(
                &q.iter().copied().map(|x| gg.p(x)).collect::<Vec<_>>(),
                &r.iter().copied().map(|x| x.max(cfg.pick(0.0, 0.42))).collect::<Vec<_>>(),
                n,
            ),
            /*k*/ k,
        )
    };
    f.add(gg.ell(v(0.0, 0.25, 0.5), v(1.6, 1.85, 1.75), M3::ID), 0.15);
    f.add(gg.ell(v(0.0, -0.55, -0.7), v(1.2, 1.15, 1.5), M3::ID), 0.3); // jaw dropped
    for s in [-1.0, 1.0] {
        f.sub(gg.ell(v(s * 0.65, -1.62, 0.35), v(0.5, 0.42, 0.42), M3::ID), 0.15);
        f.add(gg.sphere(v(s * 0.64, -1.32, 0.35), cfg.pick(0.4, 0.46)), 0.04);
        // brows up
        lm(f, &[v(s * 0.15, -1.68, 0.95), v(s * 0.7, -1.72, 1.18), v(s * 1.3, -1.25, 0.85)], &[0.24, 0.3, 0.22], 4, 0.1);
        f.add(gg.ell(v(s * 0.95, -1.15, -0.2), v(0.45, 0.5, 0.4), M3::ID), 0.2);
        f.add(gg.ell(v(s * 1.6, 0.15, 0.15), v(0.28, 0.45, 0.6), M3::ID), 0.08);
        lm(f, &[v(s * 0.35, -1.6, -0.35), v(s * 0.8, -1.45, -0.8), v(s * 0.72, -1.25, -1.6)], &[0.2, 0.22, 0.18], 4, 0.12);
    }
    lm(f, &[v(0.0, -1.6, 0.8), v(0.0, -1.95, 0.2), v(0.0, -2.1, -0.12)], &[0.24, 0.3, 0.38], 4, 0.12);
    f.sub(gg.ell(v(0.0, -1.7, -1.05), v(0.5, 0.75, 0.68), M3::ID), 0.1);
    let mut rng = Rng::new(4);
    for a in linspace(-150.0, 150.0, cfg.choose(17, 11)) {
        // hair, blown back
        let t = a.to_radians();
        let o = v(t.sin(), -t.cos(), 0.0);
        let y = 0.25 + 0.45 * rng.uniform(-1.0, 1.0);
        lm(
            f,
            &[
                v(0.5 * o[0], 0.3 + 0.5 * o[1], 2.2),
                v(1.35 * o[0], 0.3 + 1.45 * o[1], 1.75),
                v(1.72 * o[0], 0.7 + 1.6 * o[1] + 0.3, 0.95 + 0.2 * y),
                v(1.8 * o[0] + 0.2 * y, 1.3 + 1.35 * o[1] + 0.4, 0.1 + 0.5 * y),
            ],
            &[0.35, 0.42, 0.42, 0.24],
            4,
            0.06,
        );
    }
    crack(cfg, f, &gg, &[v(0.9, 0.0, 1.4), v(0.75, 0.0, 0.6), v(1.05, 0.0, -0.5), v(0.7, 0.0, -1.4)], v(0.1, -1.0, 0.0), 0.15);
}

/// His shield and shin, and the head of somebody who was here long before him.
fn relics(cfg: &Cfg, f: &mut Field) {
    let n = v(-0.62, -0.62, 0.48).unit();
    let mm = axes(n, v(0.0, 0.0, 1.0));
    let ll = Local { c: v(-7.9, -4.9, 3.1), r: mm, s: 1.0 };
    let rr = 3.25;
    let (half, l) = (cfg.pick(0.42, 0.62), ll);
    let board = move |p: V3| {
        let V3([x, y, z]) = l.r.inv(p - l.c);
        let r = (x * x + y * y).sqrt();
        ((z + 0.07 * r * r - 0.3).abs() - half).max(r - rr) * 0.8
    };
    f.add(Func(board, ll.c - V3::splat(3.8), ll.c + V3::splat(3.8)), 0.06);
    f.add(Ring(ll.p(v(0.0, 0.0, -0.4)), n.unit(), rr - 0.1, cfg.pick(0.42, 0.56)), 0.06);
    f.add(ll.ell(v(0.0, 0.0, 0.45), v(0.95, 0.95, 0.75), M3::ID), 0.08);
    f.add(Ring(ll.p(v(0.0, 0.0, 0.5)), n.unit(), 1.1, cfg.pick(0.26, 0.36)), 0.05);
    for i in 0..8 {
        let a = 2.0 * PI * i as f64 / 8.0 + 0.2;
        f.add(ll.sphere(v(2.55 * a.cos(), 2.55 * a.sin(), 0.2), cfg.pick(0.3, 0.42)), 0.04);
    }
    if !cfg.fdm {
        crack(cfg, f, &ll, &[v(0.8, 0.4, -0.4), v(1.6, 0.9, -0.4), v(2.2, 2.0, -0.4)], v(0.0, 0.0, 1.0), 0.2);
        crack(cfg, f, &ll, &[v(-0.7, -0.7, -0.4), v(-1.4, -1.0, -0.4), v(-1.8, -2.4, -0.4)], v(0.0, 0.0, 1.0), 0.2);
    }
    // shin and foot, on its side
    let g = lay(f, -4.3, -9.6, 0.0, 9.0);
    let (a, b) = (v(-1.2, -9.9, 1.35), v(-5.0, -9.5, 1.15));
    greave(cfg, f, a, b, v(-0.1, -0.5, 0.75).unit());
    snap(cfg, f, a, (a - b).unit(), 2.2, 74);
    f.add(Ellipsoid(g, v(2.2, 0.9, 0.5), M3::ID), 0.3);
    // the older head, worn nearly smooth
    let gg = Local { c: lay(f, -8.5, 5.3, 0.0, 9.0) + v(0.0, 0.0, 0.5), r: rot(-8.0, 10.0, -125.0), s: 1.0 };
    f.add(gg.ell(v(0.0, 0.2, 0.3), v(1.45, 1.7, 1.7), M3::ID), 0.15);
    f.add(gg.ell(v(0.0, -0.5, -0.8), v(1.05, 1.0, 1.1), M3::ID), 0.25);
    for s in [-1.0, 1.0] {
        f.sub(gg.ell(v(s * 0.6, -1.5, 0.25), v(0.42, 0.4, 0.32), M3::ID), 0.15);
        f.add(limb(&[gg.p(v(s * 0.15, -1.45, 0.7)), gg.p(v(s * 1.2, -1.05, 0.65))], &[0.26, 0.24], 3), 0.15);
    }
    f.add(limb(&[gg.p(v(0.0, -1.45, 0.5)), gg.p(v(0.0, -1.75, -0.1))], &[0.25, 0.34], 3), 0.15);
    f.sub(gg.ell(v(0.0, -1.45, -0.85), v(0.5, 0.45, 0.25), M3::ID), 0.1);
    f.add(Ring(gg.p(v(0.0, 0.2, 0.95)), gg.r.0[2].unit(), 1.5, cfg.pick(0.26, 0.4)), 0.1);
}

/// Four clawed toes and a spur. They lie on whatever is in f below them; with `up` the foot is in the air.
fn foot(cfg: &Cfg, g: &mut Field, f: &Field, (an, fwd, r, up): Foot) {
    let fwd = fwd.unit();
    let n = up.map_or(v(0.0, 0.0, 1.0), |up| up.unit());
    let fwd = up.map_or(v(fwd[0], fwd[1], 0.0).unit(), |_up| (fwd - n * fwd.dot(n)).unit());
    let sd = n.cross(fwd);
    let drop = |p: V3, lift: f64| {
        if up.is_some() {
            return p;
        }
        let z = lay(f, p[0], p[1], 0.0, 9.0)[2];
        v(p[0], p[1], z.max(an[2] - 2.0 * r - 0.2).min(an[2] + 0.4) + lift)
    };
    let pc = drop(an + fwd * 0.9 * r, r * 0.55);
    g.add(Cone(an, pc, r * 0.95, r * 0.9), 0.3);
    let lo = cfg.pick(0.4, 0.56);
    for (a, mut ln) in [(-52.0_f64, 1.7_f64), (-18.0, 2.15), (15.0, 2.15), (50.0, 1.75), (155.0, 1.1)] {
        let t = a.to_radians();
        let d = fwd * t.cos() + sd * t.sin();
        ln *= r / 0.85;
        let mut q = vec![pc + d * r * 0.4, drop(pc + d * ln * 0.55, r * 0.5) + n * 0.28, drop(pc + d * ln, r * 0.38)];
        if up.is_some() {
            q = vec![q[0], q[1] + n * 0.2, q[2] - n * 0.35];
        }
        g.add(limb(&q, &[(r * 0.62).max(lo), (r * 0.58).max(lo), (r * 0.52).max(lo)], 5), 0.12);
        let e = up.map_or(drop(pc + d * (ln + 0.95), 0.12), |_| q[2] + d * 0.75 - n * 0.75);
        let m = q[2] * 0.5 + e * 0.5 + n * 0.28;
        g.add(limb(&[q[2] + n * 0.1, m, e], &[r * 0.42, (r * 0.34).max(0.3), cfg.pick(0.29, 0.5)], 4), 0.04);
    }
}

/// One leg; the ankle is put on what lies under it. Returns the foot.
fn leg(cfg: &Cfg, g: &mut Field, hip: V3, kn: V3, an: V3, fwd: V3, r: f64, air: Option<V3>) -> Foot {
    let s = hip[0].signum();
    let d = (kn - hip).unit();
    g.add(limb(&[hip, (hip + kn) / 2.0, kn], &[1.95 * r, 1.65 * r, 1.12 * r], 6), 0.7);
    g.add(Ellipsoid(hip * 0.55 + kn * 0.45 + v(0.0, 0.0, 0.35), v(1.35, 1.35, 1.9) * r, axes(d, SKEW)), 0.4);
    g.add(Sphere(kn, 1.18 * r), 0.25);
    g.add(limb(&[kn, kn * 0.62 + an * 0.38 + v(s * 0.15, 0.2, 0.0), an], &[1.08 * r, 1.2 * r, 0.8 * r], 6), 0.25);
    let e = (kn * 2.0 - hip - an).unit();
    for k in [-0.5, 0.35] {
        // spurs on the elbow
        let p = kn + d * k * 0.9;
        g.add(limb(&[p + e * 0.7 * r, p + e * (1.95 + 0.3 * k) * r], &[0.55 * r, cfg.pick(0.29, 0.5)], 3), 0.12);
    }
    (an, fwd, r * 0.9, air)
}

fn legs(cfg: &Cfg, g: &mut Field, f: &Field) -> Vec<Foot> {
    let p = KN.p(v(2.4, 0.2, 7.0));
    let mut feet = vec![leg(
        cfg,
        g,
        v(-1.7, 0.2, 14.0),
        v(-5.6, -0.6, 14.4),
        v(-6.9, -5.0, 15.4),
        v(-0.35, -1.0, 0.25),
        0.92,
        Some(v(-0.2, 0.45, 1.0)),
    )];
    for (hip, kn, [x, y], fwd, r) in [
        (v(2.2, 0.0, 14.0), v(5.3, -0.4, 12.6), [p[0] + 0.3, p[1]], v(0.25, -1.0, 0.0), 0.92),
        (v(-2.6, 2.9, 11.4), v(-6.2, 1.8, 11.0), [-5.5, -0.4], v(-0.35, -1.0, 0.0), 0.95),
        (v(2.3, 2.7, 11.2), v(5.9, 2.6, 10.8), [5.6, 0.6], v(0.5, -1.0, 0.0), 0.95),
        (v(-3.2, 5.6, 8.0), v(-7.0, 5.8, 8.0), [-7.0, 3.4], v(-0.9, -0.7, 0.0), 0.98),
        (v(1.6, 5.6, 8.2), v(5.4, 6.0, 8.6), [5.7, 3.8], v(0.9, -0.5, 0.0), 0.98),
        (v(-2.6, 8.0, 5.2), v(-6.0, 8.6, 5.6), [-4.7, 7.3], v(0.2, 1.0, 0.0), 1.0),
        (v(1.6, 9.0, 4.2), v(3.6, 10.4, 4.8), [3.7, 9.3], v(0.75, 0.3, 0.0), 0.95),
    ] {
        let an = lay(f, x, y, 0.0, 9.0) + v(0.0, 0.0, 1.25 * r);
        feet.push(leg(cfg, g, hip, kn, an, fwd, r, None));
    }
    feet
}

fn skull(cfg: &Cfg, g: &mut Field) {
    let (uu, jt, hh) = (&UP, &LO, &HEAD);
    // the part of prim above (side 1) or below (-1) the middle plane of l
    let half = |l: &Local, side: f64, c: V3, r: V3, k: f64| Inter(l.ell(c, r, M3::ID), Plane(l.c, l.r.0[2] * -side), k);
    g.add(half(uu, 1.0, v(0.0, -0.4, 0.5), v(3.0, 3.4, 2.7), 0.35), 0.6);
    g.add(half(uu, 1.0, v(0.0, -3.6, 0.35), v(2.35, 4.4, 1.85), 0.35), 0.7);
    g.add(half(uu, 1.0, v(0.0, -6.4, 0.35), v(1.8, 1.6, 1.6), 0.35), 0.6);
    g.add(half(jt, -1.0, v(0.0, -2.6, -0.1), v(2.35, 4.9, 1.45), 0.3), 0.35);
    g.add(half(jt, -1.0, v(0.0, -5.8, -0.1), v(1.6, 1.5, 1.3), 0.3), 0.4);
    for s in [-1.0, 1.0] {
        g.add(hh.ell(v(s * 2.45, 0.2, -0.5), v(1.15, 1.9, 1.9), M3::ID), 0.5); // jaw muscle
        g.add(uu.ell(v(s * 1.75, -2.3, 1.75), v(1.15, 1.4, 1.0), M3::ID), 0.4);
    }
    g.add(hh.ell(v(0.0, 0.6, -0.8), v(2.2, 2.4, 2.3), M3::ID), 0.6);
    // inside of the mouth
    g.sub(uu.ell(v(0.0, -3.6, -0.15), v(1.65, 3.7, 0.85), M3::ID), 0.15);
    g.sub(jt.ell(v(0.0, -3.4, 0.15), v(1.6, 3.6, 0.65), M3::ID), 0.15);
    g.sub(hh.ell(v(0.0, -1.3, -0.25), v(1.6, 1.6, 0.9), M3::ID), 0.2);
    if !cfg.fdm {
        for y in [-5.6, -4.6, -3.6, -2.6] {
            g.add(limb(&[uu.p(v(-1.3, y + 0.25, 0.1)), uu.p(v(0.0, y, 0.6)), uu.p(v(1.3, y + 0.25, 0.1))], &[0.2, 0.2], 4), 0.1);
        }
    }
    // keel of the muzzle, lips
    g.add(limb(&[uu.p(v(0.0, -6.9, 1.65)), uu.p(v(0.0, -4.8, 2.1)), uu.p(v(0.0, -2.6, 2.75))], &[0.3, 0.42, 0.4], 4), 0.3);
    for (ll, w, y0, l, z) in [(uu, 2.3, -2.6, 5.15, 0.12), (jt, 2.15, -2.4, 4.75, -0.12)] {
        let pts = linspace(-1.5, 1.5, 15)
            .map(|t| ll.p(v(w * t.sin().abs().powf(0.8).copysign(t), y0 - l * t.cos(), z)))
            .collect::<Vec<_>>();
        g.add(limb(&pts, &vec![cfg.pick(0.36, 0.5); 2], 3), 0.12);
    }
}

/// Teeth, eyes and horns: after the skin, so that they stay smooth.
fn face(cfg: &Cfg, g: &mut Field) {
    let (uu, jt, hh) = (&UP, &LO, &HEAD);
    let mut rng = Rng::new(12);
    let n = cfg.choose(12, 7);
    for (ll, w, y0, l, sg) in [(uu, 2.12, -2.6, 4.95, -1.0), (jt, 1.95, -2.4, 4.55, 1.0)] {
        for j in 0..n {
            let t = -1.25 + 2.5 * (j as f64 + (if sg > 0.0 { 0.5 } else { 0.0 })) / (n as f64 - 1.0);
            if t > 1.26 {
                continue;
            }
            let q = v(w * t.sin().abs().powf(0.8).copysign(t), y0 - l * t.cos(), 0.0);
            let ln = (if j % 4 == 1 { 1.55 } else { rng.uniform(0.6, 1.05) }) * cfg.pick(1.0, 0.85);
            let o = v(0.1 * t.sin(), 0.15, sg);
            g.add(
                limb(
                    &[ll.p(q), ll.p(q + o * ln * 0.6), ll.p(q + o * ln + v(0.0, 0.12, 0.0))],
                    &[cfg.pick(0.44, 0.58), cfg.pick(0.34, 0.5), cfg.pick(0.2, 0.42)],
                    3,
                ),
                0.05,
            );
        }
    }
    for s in [-1.0, 1.0] {
        // eye: set forward, wide open, slit pupil
        let e = v(s * 1.75, -3.05, 1.95);
        let look = v(s * 0.62, -1.0, 0.12).unit();
        let sx = look.cross(v(0.0, 0.0, 1.0)).unit();
        let mm = uu.r * M3([sx, sx.cross(look), look]);
        let c = uu.p(e);
        g.sub(Sphere(c + mm.0[2] * 0.45, 1.16), 0.12);
        g.add(Sphere(c, 1.05), 0.03);
        g.sub(Ellipsoid(c + mm.0[2] * 1.08, v(cfg.pick(0.2, 0.26), 0.68, 0.36), mm), 0.04);
        for up in [1.0, -1.0] {
            let mut pts = Vec::new();
            for t in linspace(-1.0, 1.0, 9) {
                let mut p = v(1.15 * t, up * 0.88 * (1.0 - t * t).max(0.0).sqrt(), 0.0);
                p[2] = (1.2_f64.powi(2) - p[0].powi(2) - p[1].powi(2)).max(0.04).sqrt();
                pts.push(c + mm * p);
            }
            g.add(limb(&pts, &[cfg.pick(0.24, 0.4), cfg.pick(0.33, 0.44), cfg.pick(0.24, 0.4)], 3), 0.07);
        }
        // ridged brow, ending in the first horn of the crown
        g.add(
            limb(
                &[
                    uu.p(v(s * 0.75, -4.7, 2.0)),
                    uu.p(v(s * 1.25, -3.7, 3.1)),
                    uu.p(v(s * 2.35, -2.4, 3.35)),
                    uu.p(v(s * 3.05, -0.9, 3.3)),
                    uu.p(v(s * 3.7, 0.9, 3.9)),
                ],
                &[0.4, 0.55, 0.62, 0.55, cfg.pick(0.29, 0.5)],
                5,
            ),
            0.15,
        );
        for i in 0..3 {
            // bumps on the brow
            g.add(
                uu.sphere(v(s * (1.45 + 0.6 * i as f64), -3.5 + 0.75 * i as f64, 3.75 + 0.05 * i as f64), cfg.pick(0.3, 0.42)),
                0.08,
            );
        }
        // nostril
        g.add(uu.ell(v(s * 0.8, -7.0, 1.45), v(0.55, 0.7, 0.45), M3::ID), 0.15);
        g.sub(uu.ell(v(s * 0.95, -7.45, 1.5), v(0.25, 0.35, 0.22), rot(0.0, 0.0, s * 30.0)), 0.05);
        // cheek and chin spikes
        for [a, b] in [
            [v(2.9, -0.6, -0.3), v(4.6, 0.8, -0.2)],
            [v(3.0, 0.4, -1.4), v(4.6, 2.0, -1.8)],
            [v(2.5, 0.3, 1.4), v(4.6, 1.8, 1.9)],
        ] {
            let (a, b) = (a.zip(v(s, 1.0, 1.0), |a, b| a * b), b.zip(v(s, 1.0, 1.0), |a, b| a * b));
            g.add(
                limb(&[hh.p(a), hh.p((a + b) / 2.0 + v(0.0, -0.12, 0.0)), hh.p(b)], &[0.68, 0.48, cfg.pick(0.29, 0.5)], 4),
                0.15,
            );
        }
        for (y, ln) in [(-5.6, 1.0), (-4.0, 1.25), (-2.3, 1.4)] {
            g.add(
                limb(
                    &[
                        jt.p(v(s * 0.85, y, -1.1)),
                        jt.p(v(s * 1.05, y + 0.35, -1.5 - ln * 0.5)),
                        jt.p(v(s * 1.1, y + 0.9, -1.3 - ln)),
                    ],
                    &[0.5, 0.38, cfg.pick(0.29, 0.5)],
                    4,
                ),
                0.12,
            );
        }
        // the crown
        for (x0, x1, z1, y1) in [(0.75, 1.0, 7.0, 1.7), (1.65, 2.7, 6.2, 2.1)] {
            g.add(
                limb(
                    &[uu.p(v(s * x0, -0.6, 2.7)), uu.p(v(s * (x0 * 0.5 + x1 * 0.5), 0.0, 4.6)), uu.p(v(s * x1, y1, z1))],
                    &[0.78, 0.58, cfg.pick(0.27, 0.44)],
                    6,
                ),
                0.18,
            );
            if !cfg.fdm {
                for t in [0.25, 0.42, 0.58] {
                    let p = uu.p(v(s * (x0 * (1.0 - t) + x1 * t), -0.6 + 0.6 * t * 1.4, 2.7 + 3.4 * t));
                    g.add(Ring(p, (uu.r * v(s * 0.15, 0.4, 1.0).unit()).unit(), 0.62 - 0.4 * t, 0.17), 0.12);
                }
            }
        }
    }
    g.add(
        limb(
            &[uu.p(v(0.0, -1.7, 2.8)), uu.p(v(0.0, -1.3, 4.2)), uu.p(v(0.0, -0.2, 5.6))],
            &[0.62, 0.46, cfg.pick(0.27, 0.44)],
            5,
        ),
        0.18,
    );
}

/// Scales on the trunk and tail, pebbles on the limbs and head.
fn hide(cfg: &Cfg, g: &mut Field, sp: &Spine, seed: u64) {
    let (amp, peb) = (cfg.pick(0.3, 0.2), cfg.pick(0.17, 0.12));
    let cell = cfg.pick(0.72, 1.05);
    let mut rng = Rng::new(seed);
    let lo = v(-13.0, -13.0, 0.0);
    let (n, high) = ((26.0 / cell) as usize, (27.0 / cell) as usize);
    let mut pts = Vec::with_capacity(n * n * high);
    for i in 0..n * n * high {
        let q = [i / high / n, i / high % n, i % high];
        pts.push(lo + V3(q.map(|k| k as f64 + rng.uniform(0.12, 0.88))) * cell);
    }
    let pebbles = Sites::new(pts, cell);
    g.map(|p, d| {
        if d.abs() >= 0.8 {
            return d;
        }
        let (rel, tube) = sp.relief(p);
        let mut m = ((0.85 - tube.abs()) / 0.35).clamp(0.0, 1.0); // on the tube itself
        m *= (((p - HEAD.c).len() - 3.2) / 0.8).clamp(0.0, 1.0);
        let mut h = 0.0;
        if m > 0.0 {
            let r = sp.r[sp.sites.nearest::<1>(p, 4.6)[0].0];
            h += m * amp * ((r[0] + r[1]) / 5.2).clamp(0.45, 1.0) * rel;
        }
        if m < 1.0 {
            let near = pebbles.nearest::<2>(p, 3.0 * cell);
            h += (1.0 - m) * peb * ((near[1].1 - near[0].1) / (0.45 * cell)).clamp(0.0, 1.0);
        }
        d - h
    });
}

fn crest(cfg: &Cfg, g: &mut Field, sp: &Spine) {
    let n = sp.c.len();
    let mut t = 40;
    while (t as f64) < 0.93 * n as f64 {
        let q = sp.c[t];
        let r = sp.r[t];
        let (d, tt) = (sp.u[t], sp.t[t]);
        let k = r[1] / 2.9;
        let h = interp(t as f64 / n as f64, &[0.0, 0.2, 0.5, 0.9], &[1.7, 2.5, 1.7, 0.55]);
        let s = q + d * (r[1] - 0.15);
        let w = 0.35 + 0.62 * k;
        g.add(Tri(s - tt * w - d * 0.2, s + tt * w - d * 0.2, s + d * h + tt * (w + 0.35), cfg.pick(0.27, 0.5)), 0.1);
        g.add(
            limb(
                &[s - tt * w * 0.4, s + d * h * 0.5 + tt * 0.1, s + d * h + tt * (w + 0.35)],
                &[0.46 * k.max(0.7), 0.38, cfg.pick(0.3, 0.52)],
                4,
            ),
            0.1,
        );
        if k > 0.42 && !cfg.fdm {
            for sd in [-1.0, 1.0] {
                for (a, hh) in [(0.72_f64, 0.62_f64), (1.3, 0.45)] {
                    let o = d * a.cos() * r[1] + sp.s[t] * sd * a.sin() * r[0];
                    let u = o.unit();
                    let p = q + o + tt * w * 0.8;
                    g.add(limb(&[p - u * 0.2, p + u * hh + tt * 0.5], &[0.52 * k.max(0.6), cfg.pick(0.3, 0.5)], 3), 0.12);
                }
            }
        }
        let step = f64::max(1.75 * w + 0.35, 1.0);
        let a0 = sp.arc[t];
        while t < n - 1 && sp.arc[t] < a0 + step {
            t += 1;
        }
    }
}

/// The knight's right arm, crosswise in the jaws, with what is left of his sword.
fn bitten_arm(cfg: &Cfg, f: &mut Field) {
    let hh = &HEAD;
    let (a, b) = (hh.p(v(-4.6, -4.7, -1.0)), hh.p(v(3.7, -4.9, -0.75)));
    f.add(limb(&[a, (a + b) / 2.0, b], &[1.12, 1.12, 1.0], 5), 0.08);
    f.add(limb(&[a + (b - a) * 0.06, a + (b - a) * 0.2], &[1.36, 1.3], 3), 0.05);
    f.add(Ring(a + (b - a) * 0.22, (b - a).unit(), 1.2, cfg.pick(0.26, 0.38)), 0.05);
    snap(cfg, f, a + (b - a) * 0.03, a - b, 2.0, 75);
    let wr = b + v(2.6, 0.8, 1.3);
    plate_arm(cfg, f, b, wr, 0.92);
    let d = (wr - b).unit();
    let s = (v(0.0, 0.3, 0.95) - d * v(0.0, 0.3, 0.95).dot(d)).unit(); // the blade
    let c = wr + d * 1.15;
    let n = d.cross(s);
    let mm = M3([d, n, s]);
    f.add(Ellipsoid(c, v(0.95, 0.85, 1.12), mm), 0.12);
    for i in 0..4 {
        let z = 0.8 - 0.53 * i as f64;
        f.add(
            limb(
                &[c + mm * v(-0.35, 0.75, z), c + mm * v(0.8, 0.7, z), c + mm * v(0.95, -0.5, z), c + mm * v(0.1, -0.85, z)],
                &vec![cfg.pick(0.33, 0.42); 2],
                4,
            ),
            0.04,
        );
    }
    f.add(Cone(c - s * 2.0, c + s * 1.5, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05);
    f.add(Sphere(c - s * 2.1, 0.72), 0.06);
    f.add(
        limb(
            &[c + s * 1.5 - n * 1.9 + s * 0.25, c + s * 1.45, c + s * 1.5 + n * 1.9 + s * 0.25],
            &[cfg.pick(0.42, 0.52), cfg.pick(0.4, 0.52), cfg.pick(0.42, 0.52)],
            4,
        ),
        0.05,
    );
    let ll = Local { c: c + s * 4.0, r: mm, s: 1.0 };
    let (t, w) = (cfg.pick(0.42, 0.56), 0.92_f64);
    let ridge = cfg.pick(0.1, 0.0);
    let blade = move |p: V3| {
        // a flat diamond, snapped off on the slant
        let V3([x, y, z]) = ll.r.inv(p - ll.c);
        let fuller = if z < 1.5 { ridge * (1.0 - y.abs() / 0.22).clamp(0.0, 1.0) } else { 0.0 };
        let e = (x.abs() - t * (1.0 - 0.35 * y.abs() / w) + fuller).max(y.abs() - w);
        e.max(-2.6 - z).max(z - 2.6 - 0.55 * y - 0.18 * (6.0 * y).sin()) * 0.85
    };
    f.add(Func(blade, ll.c - V3::splat(3.9), ll.c + V3::splat(3.9)), 0.06);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1312;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, 25.0, 28.5, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 28.5, 0.088);
    let rr = base_dims(25.0).2;
    ground(&mut f, rr, &mut rng, seed);
    knight(cfg, &mut f);
    relics(cfg, &mut f);
    let sp = Arc::new(Spine::new(cfg));
    let (lo, hi) = bounds(sp.c.iter().map(|c| (*c - V3::splat(3.5), *c + V3::splat(3.5))));
    let body = sp.clone();
    g.add(Func(move |p| body.coords(p).0 * 0.9, lo, hi), 0.0);
    let feet = legs(cfg, &mut g, &f);
    skull(cfg, &mut g);
    hide(cfg, &mut g, &sp, seed);
    for q in feet {
        foot(cfg, &mut g, &f, q);
    }
    crest(cfg, &mut g, &sp);
    face(cfg, &mut g);
    let top = g.surface_point(UP.p(v(0.9, -1.5, 1.0)), v(0.0, 0.0, 1.0), 3.2).ok_or("no crown")?[2];
    yokai::merge(&mut f, &g, 0.05);
    bitten_arm(cfg, &mut f);
    f.map(|_, d| d - cfg.pick(0.02, 0.09)); // a hair of thickness for every tip and edge
    figure(yokai::finish(cfg, &mut f, 25.0, cfg.pick(0.011, 0.014))?, &[("top", top)])
}
