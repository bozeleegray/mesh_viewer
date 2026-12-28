//! Magmin, Small, 25 mm base: a fire imp of living magma that has found the powder store.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::common::{arange, grain};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::num::{Cells, FieldExt};
use crate::kits::monster::yokai;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static KEG: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, 2.3, 4.35), r: rot(0.0, 0.0, -10.0), s: 1.0 });
const HALF: f64 = 4.7;
const R_END: f64 = 2.95;
const R_MID: f64 = 3.55;
const FUSE: V3 = v(-1.75, -4.1, 11.3);
static LICKS: LazyLock<Noise3> = LazyLock::new(|| Noise3::new(1.0, 501));
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.25, 1.0, 16.9), r: rot(6.0, 7.0, -9.0), s: 1.0 });
fn local(ll: &Local, p: V3) -> [f64; 3] {
    (ll.r.inv(p - ll.c) / ll.s).0
}

/// Lengthwise ribs in a flame, deeper on a thick one.
fn lick(cfg: &Cfg, p: V3, w: f64) -> f64 {
    let n = LICKS.at(v(1.5 * p[0], 1.5 * p[1] - 0.35 * p[2], 0.3 * p[2]));
    cfg.pick(0.27, 0.0) * (w - 0.6).clamp(0.0, 0.5) * (1.0 - 2.6 * n.abs().min(0.5))
}

/// A tongue of flame: swells from its root, sways and thins to a point that licks toward `bend`.
fn flame(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ln: f64, w: f64, bend: V3, ph: f64, k: f64, fork: f64, sway: f64) -> Vec<V3> {
    let (d, b) = (d.unit(), bend.unit());
    let s = d.cross(v(0.3, 1.0, 0.25)).unit();
    let s = s * ph.cos() + d.cross(s) * ph.sin();
    let pp = linspace(0.0, 1.0, 7)
        .map(|t| p + d * ln * (t - 0.4 * t * t) + b * ln * 0.55 * t * t + s * ln * sway * (5.6 * t).sin() * (0.5 + 0.8 * t))
        .collect::<Vec<_>>();
    let tip = cfg.pick(0.33, 0.57);
    f.add(
        Displace(
            limb(&pp, &[0.88, 1.02, 0.98, 0.84, 0.62, 0.38, 0.1].into_iter().map(|q| (w * q).max(tip)).collect::<Vec<_>>(), 5),
            |p: V3| lick(cfg, p, w),
            0.25,
        ),
        k,
    );
    if fork != 0.0 {
        let q = pp[3];
        let e = (pp[4] - pp[2]).unit() + s * fork;
        let qq = vec![q, q + e * ln * 0.16 + b * ln * 0.02, q + e * ln * 0.25 + b * ln * 0.12, q + e * ln * 0.27 + b * ln * 0.24];
        f.add(limb(&qq, &[0.6, 0.5, 0.32, 0.1].into_iter().map(|vv| (w * vv).max(tip)).collect::<Vec<_>>(), 5), 0.12);
    }
    pp
}

fn keg(cfg: &Cfg, f: &mut Field) {
    let ll = *KEG;
    let k = cfg.choose(15, 11);
    let rad = |y: f64| R_MID - (R_MID - R_END) * (y / HALF).powi(2);
    let grain = Noise3::new(1.0, 31);
    let value = grain.clone();
    let fn_ = move |p: V3| {
        let [x, y, z] = local(&ll, p);
        let (a, r) = (z.atan2(x), (x * x + z * z).sqrt());
        let rr = rad(y.clamp(-HALF, HALF));
        let w = 2.0 * PI * rr / k as f64;
        let j = (modulo(a * k as f64 / (2.0 * PI), 1.0) - 0.5).abs() * w;
        let mut joint = cfg.pick(0.24, 0.2) * (-((w / 2.0 - j) / cfg.pick(0.15, 0.24)).powi(2)).exp();
        if cfg.fdm {
            joint = (((HALF - 0.7) - y.abs()) / 0.3).clamp(0.0, 1.0) * joint; // whole rim
        }
        let g = cfg.pick(0.05, 0.0) * value.at(v(3.2 * a * 1.4, y * 0.35, r * 3.0));
        let d = smax(r - rr + joint + g, y.abs() - HALF, 0.15);
        // sunk heads
        let head = smax(r - (rr - cfg.pick(0.65, 1.25)), (HALF - cfg.pick(0.55, 0.45)) - y.abs(), 0.12);
        let plank =
            if r < rr - 0.7 { (-((modulo(x + 0.75, 1.5) - 0.75) / 0.09).powi(2)).exp() * cfg.pick(0.12, 0.0) } else { 0.0 };
        (d.max(-head) * 0.9) + plank
    };
    f.add(Func(fn_, ll.c - V3::splat(6.2), ll.c + V3::splat(6.2)), 0.0);
    for y0 in [-3.95, -1.9, 1.9, 3.95] {
        let rr = rad(y0);
        let hoop = move |p: V3| {
            let [x, y, z] = local(&ll, p);
            let r = (x * x + z * z).sqrt();
            smax((r - rad(y)).abs() - cfg.pick(0.27, 0.34), (y - y0).abs() - cfg.pick(0.42, 0.5), 0.12) * 0.95
        };
        f.add(Func(hoop, ll.c - V3::splat(6.2), ll.c + V3::splat(6.2)), 0.02);
        for a in [0.35_f64, 0.62, 2.6, 3.9, 5.2] {
            f.add(Sphere(ll.p(v((rr + 0.25) * a.cos(), y0, (rr + 0.25) * a.sin())), cfg.pick(0.24, 0.34)), 0.03);
        }
    }
    // skull and crossbones on the head
    let y = -HALF + cfg.pick(0.5, 0.42);
    let e = |x: f64, z: f64, rx: f64, rz: f64, d: f64, dy: f64| ll.ell(v(x, y + dy, z), v(rx, d, rz), M3::ID);
    for s in [-1.0, 1.0] {
        let (a, b) = (v(s * 1.55, y, -1.65), v(-s * 1.55, y, 0.15));
        f.add(ll.cone(a, b, cfg.pick(0.27, 0.34), cfg.pick(0.27, 0.34)), 0.03);
        for (q, dx, dz) in [(a, s * 0.2, 0.26), (a, -s * 0.12, -0.24), (b, -s * 0.2, -0.24), (b, s * 0.1, 0.26)] {
            f.add(ll.sphere(q + v(dx, 0.0, dz), cfg.pick(0.33, 0.4)), 0.04);
        }
    }
    f.add(e(0.0, 0.65, 1.2, 1.1, 0.62, 0.0), 0.03);
    f.add(e(0.0, -0.35, 0.72, 0.6, 0.56, 0.0), 0.12);
    for s in [-1.0, 1.0] {
        f.sub(e(s * 0.5, 0.52, 0.34, 0.38, 0.5, -0.6), 0.05);
        f.sub(ll.cone(v(s * 0.17, y - 0.62, -0.5), v(s * 0.17, y - 0.62, -0.95), cfg.pick(0.1, 0.12), cfg.pick(0.1, 0.12)), 0.03);
    }
    f.sub(ll.cone(v(0.0, y - 0.66, -0.02), v(0.0, y - 0.62, -0.18), 0.17, 0.17), 0.03);
    // chocks
    for y0 in [-2.9, 2.9] {
        for s in [-1.0, 1.0] {
            let mut c = ll.p(v(s * 2.55, y0, 0.0));
            c[2] = 0.75;
            f.add(
                Displace(
                    Cuboid(c, v(1.35, 0.62, 0.95), 0.1, ll.r * rot(0.0, s * -24.0, 0.0)),
                    |p: V3| 0.05 * grain.at(v(0.6 * p[0], 2.0 * p[1], 3.0 * p[2])),
                    0.06,
                ),
                0.04,
            );
        }
    }
    // bung, fuse and its fire
    let b = ll.p(v(0.0, -3.0, rad(-3.0)));
    f.add(Cone(b - v(0.0, 0.0, 0.3), b + v(0.0, 0.0, 0.45), 0.85, 0.7), 0.05);
    let pts = vec![
        b + v(0.0, 0.0, 0.3),
        b + v(0.35, -0.3, 1.3),
        b + v(0.9, -1.1, 1.9),
        b + v(0.5, -2.1, 2.3),
        b + v(-0.7, -2.0, 2.7),
        FUSE + v(0.35, 0.35, -0.5),
        FUSE,
    ];
    f.add(yokai::rod(cfg, &pts, &vec![0.42; 7], 6), 0.06);
    f.add(Sphere(FUSE, 0.55), 0.05);
    flame(cfg, f, FUSE, v(0.35, -0.5, 1.0), 2.6, 0.6, v(0.0, 0.2, 1.0), 0.4, 0.08, 0.0, 0.11);
    for o in
        [v(1.0, -0.4, -0.25), v(0.2, -1.0, -0.5), v(-0.75, -0.75, 0.15), v(0.85, 0.35, 0.5)][..cfg.choose(4, 2)].iter().copied()
    {
        // sparks
        let o = o.unit();
        f.add(Cone(FUSE + o * 0.3, FUSE + o * 1.15, 0.36, cfg.pick(0.3, 0.5)), 0.05);
    }
}

/// Black powder run out of the sprung stave, a grainy heap with a trail to the bombs.
fn powder(cfg: &Cfg, g: &mut Field, seed: u64) {
    let n = Arc::new(Noise3::new(0.42, seed + 3));
    let grit = grain([(cfg.pick(0.17, 0.08), &n)]);
    g.add(Displace(Cone(v(-1.9, -3.5, -0.5), v(-1.9, -3.4, 0.85), 2.1, 0.35), grit.clone(), 0.2), 0.4);
    let pp = vec![v(-1.9, -4.0, 0.1), v(-1.2, -6.2, 0.1), v(-2.4, -8.0, 0.1), v(-4.2, -8.0, 0.1), v(-5.6, -6.4, 0.1)];
    g.add(Displace(limb(&pp, &[1.0, 0.75, 0.6, 0.65, 0.8], 6), grit.clone(), 0.2), 0.3);
}

/// Three thick fingers and a thumb from the wrist along d; `side` points to the thumb.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, side: V3, spread: f64, s: f64, curl: f64, r: f64) -> Vec<V3> {
    let d = d.unit();
    let side = (side - d * side.dot(d)).unit();
    let pn = d.cross(side);
    f.add(Ellipsoid(wr + d * 0.65 * s, v(0.95, 0.95, 0.62) * s, M3([side, d, pn])), 0.25);
    let mut tips = Vec::new();
    let r = (r * s).max(cfg.pick(0.31, 0.66));
    for i in [-1.0, 0.0, 1.0] {
        let b = wr + d * 1.15 * s + side * i * 0.62 * s;
        let e = (d + side * i * spread).unit();
        let m = b + e * 0.95 * s;
        let t = m + (e + pn * curl).unit() * 0.95 * s;
        f.add(limb(&[b, m, t], &[r * 1.1, r * 1.08, r * 0.8], 5), 0.08);
        tips.push(t);
    }
    let b = wr + d * 0.4 * s + side * 0.7 * s;
    f.add(
        limb(
            &[b, b + (side * 0.75 + d * 0.3) * s, b + (side * 0.95 + d * 1.05 + pn * curl * 0.5) * s],
            &[r * 1.15, r * 1.05, r * 0.8],
            5,
        ),
        0.12,
    );
    tips
}

/// Crust: every plate a cell of a random 3-D Voronoi pattern, slightly domed, with a molten seam round it.
fn plates(cfg: &Cfg, m: &mut Field, seed: u64) {
    let mut rng = Rng::new(seed);
    let (lo, hi) = (v(-8.0, -7.0, 3.0), v(8.0, 8.0, 22.0));
    let s = cfg.pick(1.75, 2.2);
    let mut seeds = Vec::new();
    for x in arange(lo[0], hi[0], s) {
        for y in arange(lo[1], hi[1], s) {
            seeds.extend(arange(lo[2], hi[2], s).map(|z| v(x, y, z)));
        }
    }
    let seeds = seeds.into_iter().map(|g| g + V3([0; 3].map(|_| rng.uniform(-0.42, 0.42))) * s).collect::<Vec<_>>();
    let lift = rng.uniforms(-0.09, 0.07, seeds.len());
    let cells = Cells::new(&seeds, s);
    let n1 = Noise3::new(0.9, seed + 2);
    let mut soft = m.clone();
    soft.map(|_, d| d.clamp(-3.0, 3.0));
    soft.blur(2.0);
    let calm = HD.c[2] - 1.9;
    m.map(|p, d| {
        if d.abs() >= 1.0 {
            return d;
        }
        // take the pattern at the nearest surface point, so the seams cut straight in and leave no flakes
        let n = soft.grad(p, soft.h);
        let p = p - n * (d / n.dot(n).max(0.3));
        let w = p + V3([0.0, 11.0, 23.0].map(|o| n1.at(v(p[0] + o, p[1], p[2])))) * 0.22;
        let [(i, d0), (j, d1)] = cells.nearest::<2>(w);
        let gap = 0.5 * (d1 * d1 - d0 * d0) / (seeds[i] - seeds[j]).len(); // distance to the seam
        let q = (gap / cfg.pick(0.34, 0.42)).clamp(0.0, 1.0);
        // calmer round the face
        let fade = 1.0 - ((p[2] - calm) / 1.2).clamp(0.0, 1.0) * (0.5 - p[1]).clamp(0.0, 1.0) * 0.8;
        let seam = cfg.pick(0.4, 0.3) * (1.0 - (1.0 - (1.0 - q).powi(2)).max(0.0).sqrt()) * 1.25;
        d + fade * (seam - 0.14 - lift[i]) + 0.04 * n1.at(p * 3.0)
    });
    m.map(|_, d| d.clamp(-3.0, 3.0));
    m.blur(0.7);
    m.map(|_, d| if d >= 2.9 { 1e3 } else { d });
}

fn magmin(cfg: &Cfg, f: &mut Field, m: &mut Field, rng: &mut Rng, seed: u64) {
    // body: a pot belly sat down on the keg
    m.add(Ellipsoid(v(0.0, 2.7, 9.6), v(2.9, 2.5, 1.9), M3::ID), 0.0);
    m.add(Ellipsoid(v(0.05, 1.7, 10.7), v(2.95, 2.85, 2.5), M3::ID), 0.8);
    m.add(Ellipsoid(v(0.0, 2.4, 13.0), v(2.75, 2.0, 1.75), M3::ID), 1.0);
    for s in [-1.0, 1.0] {
        m.add(Ellipsoid(v(s * 2.2, 2.2, 13.6), v(1.35, 1.25, 1.2), M3::ID), 0.4);
    }
    // legs
    let legs = [
        (-1.0, v(-1.7, 1.9, 9.2), v(-4.55, -0.2, 9.1), v(-4.75, 0.5, 5.7), v(-0.25, -1.0, -0.12)),
        (1.0, v(1.7, 1.9, 9.3), v(4.7, -0.6, 10.2), v(6.3, -3.5, 8.6), v(0.35, -0.35, 1.0)),
    ];
    let mut toes = Vec::new();
    for (_, hip, kn, an, toe) in legs.iter().copied() {
        m.add(limb(&[hip, (hip + kn) / 2.0 + v(0.0, 0.0, 0.2), kn], &[1.75, 1.6, 1.2], 6), 0.5);
        m.add(limb(&[kn, kn * 0.5 + an * 0.5, an], &[1.2, 1.2, 0.95], 6), 0.25);
        let toe = toe.unit();
        let sole = (an - kn).unit();
        let sd = toe.cross(sole).unit();
        let c = an + toe * 0.7 + sole * 0.35;
        m.add(Ellipsoid(c, v(1.15, 1.6, 0.8), M3([sd, toe, sd.cross(toe)])), 0.35);
        toes.push([c, toe, sd]);
    }
    // arms
    let la = vec![v(2.5, 2.2, 13.8), v(5.0, 2.1, 14.3), v(5.9, 1.2, 17.0)];
    let ra = vec![v(-2.5, 2.0, 13.6), v(-5.0, 0.0, 12.9), v(-3.9, -2.4, 12.8)];
    for pp in [la.clone(), ra.clone()] {
        m.add(limb(&[pp[0], (pp[0] + pp[1]) / 2.0, pp[1]], &[1.2, 1.1, 0.98], 6), 0.4);
        m.add(limb(&[pp[1], pp[1] * 0.45 + pp[2] * 0.55, pp[2]], &[0.98, 1.1, 0.78], 6), 0.2);
    }
    // head
    let hh = *HD;
    m.add(hh.ell(v(0.0, 0.2, 0.5), v(2.85, 2.6, 2.3), M3::ID), 0.35);
    m.add(hh.ell(v(0.0, -0.35, -1.0), v(2.75, 2.25, 1.6), M3::ID), 0.5);
    plates(cfg, m, seed);
    for [c, toe, sd] in toes.iter().copied() {
        for i in [-1.0, 0.0, 1.0] {
            let p = c + toe * 1.0 + sd * i * 0.78;
            m.add(Cone(p, p + (toe + sd * i * 0.35).unit() * 0.95, 0.6, cfg.pick(0.45, 0.52)), 0.12);
        }
    }
    // hands, smooth and hot
    hand(cfg, m, la[2], la[2] - la[1], v(-1.0, -0.5, 0.0), 0.55, 1.05, 0.25, 0.42);
    let wr = ra[2];
    let d = (FUSE - wr + v(0.0, 0.2, 0.1)).unit();
    m.add(Ellipsoid(wr + d * 0.5, v(0.85, 0.85, 0.8), M3::ID), 0.25);
    let tip = FUSE + v(-0.35, 0.2, 0.35);
    // pointing finger
    m.add(limb(&[wr + d * 0.7, wr * 0.45 + tip * 0.55 + v(0.0, 0.0, 0.3), tip], &[0.52, 0.46, cfg.pick(0.38, 0.5)], 5), 0.08);
    for (_, o) in [v(-0.45, -0.45, -0.35), v(-0.55, 0.1, -0.7)].into_iter().enumerate() {
        // the others curled
        let b = wr + d * 0.9 + o;
        m.add(
            limb(&[b, b + d * 0.5 + v(0.0, 0.0, -0.35), b + d * 0.05 + v(0.2, 0.1, -0.7)], &[0.46, 0.45, cfg.pick(0.38, 0.5)], 5),
            0.06,
        );
    }
    let b = wr + d * 0.5 + v(0.35, 0.45, -0.35);
    m.add(limb(&[b, b + d * 0.6 + v(0.1, 0.1, -0.35)], &[0.48, 0.42], 3), 0.08);
    // the face
    m.add(hh.ell(v(0.0, -2.0, 1.15), v(2.0, 0.7, 0.55), M3::ID), 0.3);
    for s in [-1.0, 1.0] {
        m.add(hh.ell(v(s * 1.75, -1.55, -0.35), v(0.85, 0.75, 0.65), M3::ID), 0.3); // bunched cheek
        m.sub(hh.ell(v(s * 1.08, -2.65, 0.68), v(0.98, 1.0, 0.84), rot(0.0, s * 18.0, 0.0)), 0.1);
        m.add(hh.sphere(v(s * 1.05, -1.98, 0.6), 0.68), 0.03); // ember of an eye
        m.sub(hh.sphere(v(s * 0.9, -2.72, 0.55), 0.24), 0.03);
        let a = [v(s * 0.32, -2.5, 1.2), v(s * 1.0, -2.45, 1.78), v(s * 1.8, -1.95, 2.2), v(s * 2.4, -1.45, 2.8)]
            .into_iter()
            .map(|q| hh.p(q))
            .collect::<Vec<_>>();
        m.add(limb(&a, &[0.36, 0.42, 0.42, cfg.pick(0.32, 0.52)], 5), 0.12); // brow, licking up like a flame
        m.sub(hh.sphere(v(s * 0.22, -2.75, 0.1), 0.16), 0.05); // nostril slits
    }
    let mouth = [v(-2.05, -1.65, -0.2), v(-1.35, -2.25, -0.95), v(0.0, -2.55, -1.3), v(1.35, -2.25, -0.95), v(2.05, -1.65, -0.2)]
        .into_iter()
        .map(|q| hh.p(q))
        .collect::<Vec<_>>();
    m.sub(limb(&mouth, &cfg.choose(vec![0.2, 0.62, 0.85, 0.62, 0.2], vec![0.2, 0.55, 0.7, 0.55, 0.2]), 6), 0.08);
    let lip = |q: &[V3], dz: &[f64], r: &[f64]| {
        limb(&q.iter().copied().zip(dz.iter().copied()).map(|(x, z)| hh.p(x + v(0.0, 0.05, z))).collect::<Vec<_>>(), &r, 6)
    };
    let arc = [v(-2.1, -1.6, -0.15), v(-1.35, -2.15, -0.95), v(0.0, -2.45, -1.3), v(1.35, -2.15, -0.95), v(2.1, -1.6, -0.15)];
    m.add(
        lip(&arc, &[0.1, -0.7, -0.98, -0.7, 0.1], &cfg.choose([0.25, 0.32, 0.36, 0.32, 0.25], [0.45, 0.56, 0.62, 0.56, 0.45])),
        cfg.pick(0.08, 0.2),
    );
    for (i, x) in [-1.35, -0.72, -0.05, 0.62, 1.28].into_iter().enumerate() {
        // teeth of slag, uneven
        let (y, z) = (-2.3 + 0.2 * x * x, -1.25 + 0.2 * x * x);
        if cfg.fdm && [1, 3].contains(&i) {
            // room for the mouth to stay open
            continue;
        }
        let up = i % 2 == 0;
        let (a, b) = (v(x, y, z + 0.8), v(x + 0.05, y - 0.02, z + 0.12));
        let (c, e) = (v(x, y, z - 0.85), v(x, y, z - 0.18));
        let [p, q] = if up { [a, b] } else { [c, e] };
        m.add(hh.cone(p, q, cfg.pick(0.55, 0.68), cfg.pick(0.32, 0.58)), 0.03);
    }
    // mane of flames, blown back
    m.add(hh.ell(v(0.0, 0.7, 1.7), v(2.2, 2.1, 1.3), M3::ID), 0.3);
    let mut ff = Vec::new();
    for (ring, [n, r, z, ln, w]) in
        [[4.0, 0.75, 2.4, 6.6, 1.35], [8.0, 1.85, 1.8, 4.7, 1.12], [cfg.pick(8.0, 6.0), 2.45, 0.7, 3.2, 0.9]]
            .into_iter()
            .enumerate()
    {
        for i in 0..n as usize {
            let a = 2.0 * PI * (i as f64 + 0.5 * (ring % 2) as f64) / n + rng.uniform(-0.15, 0.15) - PI / 2.0;
            if ring == 2 && a.sin() < 0.1 {
                continue;
            }
            let p = hh.p(v(r * a.cos(), 0.5 + r * 0.85 * a.sin(), z));
            let out = hh.r * v(a.cos(), a.sin() + 0.35, 0.0);
            let q = 1.0 - 0.28 * (-a.sin()).max(0.0);
            ff.push((
                p,
                out * (0.35 + 0.25 * ring as f64) + v(0.0, 0.0, 1.0 - 0.2 * ring as f64),
                ln * q * rng.uniform(0.85, 1.15),
                w,
                rng.uniform(0.0, 6.28),
                i == 1 && ring < 2,
            ));
        }
    }
    for (p, d, ln, w, ph, fk) in ff.iter().copied() {
        flame(cfg, m, p, d, ln, w, v(0.12, 0.55, 1.0), ph, 0.2, if fk { 0.6 } else { 0.0 }, 0.11);
    }
    // fire in the raised hand, and licks from the shoulders, elbow, knee and back
    let pm = la[2] + (la[2] - la[1]).unit() * 1.6;
    m.add(Ellipsoid(pm + v(0.0, 0.0, 0.9), v(1.25, 1.25, 1.4), M3::ID), 0.25);
    for i in 0..5 {
        // a ball of fire: one tall tongue with the others wrapped round it
        let a = 2.0 * PI * i as f64 / 5.0 + 0.3;
        let o = v(a.cos(), a.sin(), 0.0);
        flame(
            cfg,
            m,
            pm + o * 0.7 + v(0.0, 0.0, 0.9),
            o * 0.35 + v(0.0, 0.0, 1.0),
            [3.0, 2.3, 3.2, 2.5, 2.8][i],
            0.72,
            v(0.0, 0.4, 1.0) - o * 0.5,
            a,
            0.15,
            0.0,
            0.11,
        );
    }
    flame(cfg, m, pm + v(0.0, 0.0, 1.4), v(0.0, 0.0, 1.0), 4.6, 1.0, v(0.0, 0.5, 1.0), 0.5, 0.2, 0.0, 0.11);
    for (p, d, ln, w) in [
        (v(2.6, 2.9, 14.4), v(0.4, 0.6, 1.0), 2.3, 0.6),
        (v(-2.7, 2.7, 14.3), v(-0.4, 0.6, 1.0), 2.6, 0.62),
        (v(-5.4, 0.3, 13.2), v(-0.8, 0.4, 0.8), 2.1, 0.55),
        (v(5.0, -0.3, 10.9), v(0.4, 0.5, 1.0), 2.2, 0.58),
        (v(0.5, 4.2, 13.2), v(0.1, 1.0, 0.6), 2.6, 0.7),
        (v(-0.9, 4.7, 11.0), v(-0.2, 1.0, 0.4), 2.3, 0.65),
        (v(1.1, 4.8, 9.8), v(0.2, 1.0, 0.3), 1.9, 0.6),
    ] {
        flame(cfg, m, p, d, ln, w, v(0.0, 0.4, 1.0), 1.0, 0.25, 0.0, 0.11);
    }
    // drips of melt down the sides of the keg
    for (x, y, ln) in [(-2.4_f64, 2.4_f64, 2.6_f64), (2.5, 1.6, 2.9), (-2.4, 0.9, 1.5)] {
        let s = if x > 0.0 { 1.0 } else { -1.0 };
        let a0 = (x.abs() / 3.6).min(1.0).acos();
        let pp = linspace(0.0, 1.0, 5)
            .map(|t| {
                KEG.p(v(s * (R_MID + 0.12) * (a0 - t * ln / R_MID).cos(), y - 0.2, (R_MID + 0.12) * (a0 - t * ln / R_MID).sin()))
            })
            .collect::<Vec<_>>();
        m.add(limb(&pp, &[0.75, 0.55, 0.42, 0.42, 0.56], 5), 0.4);
    }
    f.merge(&m);
}

/// A sapper down on knees and elbows with its back to the keg.
fn goblin(cfg: &Cfg, f: &mut Field, seed: u64) {
    let gg = Local { c: v(4.7, -6.2, 0.15), r: rot(0.0, 0.0, 14.0), s: 1.0 };

    let n1 = Arc::new(Noise3::new(0.9, seed + 40));
    let lm = |q: &[V3], r: &[f64], n: f64| limb(&q.iter().copied().map(|x| gg.p(x)).collect::<Vec<_>>(), &r, n as usize);
    let fold = grain([(cfg.pick(0.12, 0.06), &n1)]);
    // humped back
    f.add(
        Displace(lm(&[v(0.0, 2.6, 2.7), v(0.0, 1.3, 3.2), v(0.0, -0.2, 2.8)], &[1.65, 1.6, 1.35], 6.0), fold.clone(), 0.15),
        0.15,
    );
    for s in [-1.0, 1.0] {
        f.add(
            Displace(
                lm(&[v(s * 1.0, 2.7, 2.3), v(s * 1.85, 1.2, 1.1), v(s * 1.75, 0.9, 0.85)], &[1.2, 1.0, 0.9], 5.0),
                fold.clone(),
                0.15,
            ),
            0.2,
        );
        // shin along the ground
        f.add(lm(&[v(s * 1.75, 0.9, 0.8), v(s * 1.6, 2.4, 0.6), v(s * 1.5, 3.3, 0.7)], &[0.85, 0.7, 0.62], 5.0), 0.12);
        f.add(gg.ell(v(s * 1.5, 3.6, 0.75), v(0.6, 0.6, 0.85), M3::ID), 0.12); // boot
        f.add(Ring(gg.p(v(s * 1.52, 3.0, 0.68)), (gg.r * v(0.0, 1.0, 0.0)).unit(), 0.68, cfg.pick(0.22, 0.32)), 0.05);
    }
    f.add(Ring(gg.p(v(0.0, 1.95, 2.95)), (gg.r * v(0.0, 1.0, -0.35)).unit(), 1.68, cfg.pick(0.34, 0.45)), 0.05); // belt
    for s in [-1.0, 1.0] {
        // braces, buttoned to the belt
        f.add(
            lm(
                &[v(s * 1.0, -0.6, 3.75), v(s * 0.55, 0.4, 4.55), v(-s * 0.2, 1.3, 4.75), v(-s * 0.75, 2.1, 4.35)],
                &[cfg.pick(0.3, 0.42); 2],
                6.0,
            ),
            0.05,
        );
    }
    f.add(gg.cuboid(v(-1.35, 1.7, 3.95), v(0.62, 0.5, 0.5), 0.15, rot(0.0, -35.0, 0.0)), 0.05); // pouch
    f.add(gg.cuboid(v(-1.4, 1.7, 4.25), v(0.68, 0.56, 0.22), 0.1, rot(0.0, -35.0, 0.0)), 0.03);
    // mallet across its back
    f.add(lm(&[v(0.7, 2.4, 4.3), v(1.0, 1.3, 4.75), v(1.3, 0.2, 4.6)], &[0.36, 0.36, 0.36], 4.0), 0.05);
    f.add(gg.cuboid(v(1.32, 0.1, 4.55), v(0.55, 0.62, 0.95), 0.12, rot(0.0, 20.0, 0.0)), 0.04);
    // head, up just far enough to show the face
    let hh = Local { c: gg.p(v(0.0, -1.8, 2.95)), r: gg.r * rot(-15.0, 0.0, 0.0), s: 1.06 };
    f.add(hh.ell(v(0.0, 0.1, 0.35), v(1.75, 1.6, 1.45), M3::ID), 0.2);
    f.add(hh.ell(v(0.0, -0.5, -0.7), v(1.3, 1.15, 0.85), M3::ID), 0.3);
    // nose
    f.add(
        limb(
            &[hh.p(v(0.0, -1.35, 0.4)), hh.p(v(0.0, -2.0, 0.1)), hh.p(v(0.0, -2.25, -0.12))],
            &[0.3, 0.38, cfg.pick(0.4, 0.5)],
            5,
        ),
        0.12,
    );
    f.sub(hh.ell(v(0.0, -1.75, -0.86), v(1.08, 0.62, 0.52), M3::ID), 0.06);
    f.add(hh.cuboid(v(0.0, -1.3, -0.86), v(0.92, 0.25, 0.4), 0.08, M3::ID), 0.03); // gritted teeth
    if !cfg.fdm {
        f.sub(hh.cone(v(-0.95, -1.6, -0.86), v(0.95, -1.6, -0.86), 0.12, 0.12), 0.02);
        for x in [-0.56, -0.18, 0.18, 0.56] {
            f.sub(hh.cone(v(x, -1.6, -0.45), v(x, -1.6, -1.25), 0.11, 0.11), 0.02);
        }
    }
    for s in [-1.0, 1.0] {
        f.add(hh.ell(v(s * 0.75, -1.25, 0.3), v(0.55, 0.45, 0.45), M3::ID), 0.08); // eye screwed shut
        f.sub(
            limb(
                &[hh.p(v(s * 0.3, -1.72, 0.12)), hh.p(v(s * 0.75, -1.78, 0.3)), hh.p(v(s * 1.25, -1.45, 0.2))],
                &[0.12, 0.14, 0.1],
                4,
            ),
            0.04,
        );
        // brow
        f.add(
            limb(
                &[hh.p(v(s * 0.36, -1.5, 1.02)), hh.p(v(s * 0.85, -1.5, 0.92)), hh.p(v(s * 1.42, -1.1, 0.6))],
                &[0.24, 0.27, cfg.pick(0.24, 0.4)],
                5,
            ),
            0.08,
        );
        f.add(hh.ell(v(s * 1.0, -1.15, -0.35), v(0.5, 0.45, 0.42), M3::ID), 0.12);
        // goggles on the forehead
        let c = hh.p(v(s * 0.72, -0.95, 1.5));
        let o = (hh.r * v(s * 0.25, -1.0, 0.85)).unit();
        f.add(Cone(c - o * 0.3, c + o * 0.2, 0.62, 0.62), 0.04);
        f.add(Ring(c + o * 0.62, o.unit(), cfg.pick(0.5, 0.42), cfg.pick(0.24, 0.5)), 0.03);
        f.add(
            limb(
                &[
                    hh.p(v(s * 1.2, -0.75, 1.35)),
                    hh.p(v(s * 1.72, 0.1, 0.95)),
                    hh.p(v(s * 1.2, 1.3, 0.8)),
                    hh.p(v(0.0, 1.72, 0.7)),
                ],
                &[0.3, 0.33, 0.33, 0.33],
                5,
            ),
            0.05,
        );
        // long ear, bent down under the hand
        let ee = hh.p(v(s * 1.5, 0.0, 0.3));
        f.add(
            FlatCone::new(
                ee,
                hh.p(v(s * 4.0, 0.75, 0.95)),
                0.85,
                cfg.pick(0.36, 0.62),
                cfg.pick(0.74, 1.25),
                hh.r * v(0.0, 0.35, 1.0),
            )
            .rounded(0.25),
            0.15,
        );
        // arm: elbow on the ground, hand clamped on the ear
        let el = v(s * 2.55, -1.9, 0.75);
        let hp = v(s * 2.15, -2.0, 2.85);
        f.add(
            Displace(lm(&[v(s * 1.2, 0.1, 2.9), v(s * 2.2, -0.7, 1.7), el], &[0.95, 0.85, 0.75], 5.0), fold.clone(), 0.15),
            0.2,
        );
        f.add(lm(&[el, hp], &[0.72, 0.52], 4.0), 0.12);
        f.add(Ring(gg.p(el * 0.35 + hp * 0.65), (gg.p(hp) - gg.p(el)).unit(), 0.55, cfg.pick(0.25, 0.34)), 0.05);
        f.add(gg.ell(v(s * 2.05, -2.0, 3.25), v(0.5, 0.75, 0.72), M3::ID), 0.12);
        for j in 0..3 {
            let y = -2.45 + 0.52 * j as f64;
            f.add(
                lm(
                    &[v(s * 2.15, y, 3.5), v(s * 2.05, y + 0.12, 4.1), v(s * 1.65, y + 0.25, 4.4)],
                    &[cfg.pick(0.32, 0.52); 3],
                    4.0,
                ),
                cfg.pick(0.04, 0.12),
            );
        }
    }
}

fn bomb(cfg: &Cfg, g: &mut Field, c: V3, r: f64, d: V3, lit: f64) {
    let d = d.unit();
    g.add(Sphere(c, r), 0.04);
    g.add(Cone(c + d * r * 0.85, c + d * (r + 0.22), 0.52, 0.52), 0.03);
    g.add(
        yokai::rod(
            cfg,
            &[
                c + d * r,
                c + d * (r + 0.75),
                c + d * (r + 1.1) + v(0.35, 0.1, 0.0) * lit,
                c + d * (r + 1.0) + v(0.95, 0.2, 0.0) * lit,
            ],
            &vec![cfg.pick(0.33, 0.57); 4],
            4,
        ),
        0.04,
    );
    if !cfg.fdm {
        g.add(Ring(c, d.cross(v(0.2, 0.5, 0.8)).unit(), r - 0.03, 0.14), 0.05); // casting seam
    }
}

fn floor(cfg: &Cfg, g: &mut Field, rng: &mut Rng, seed: u64) {
    g.add(yokai::ground(base_dims(25.0).2, Style::Flagstone, seed, 0.12, cfg.pick(1.3, 1.0)), 0.0);
    powder(cfg, g, seed);
    let r = 1.3;
    for [x, y] in [[-8.0, -4.9], [-6.0, -6.9], [-5.4, -4.2]] {
        bomb(
            cfg,
            g,
            v(x, y, r),
            r,
            if y < -6.0 {
                v(-0.3, -0.8, 0.45)
            } else {
                if x < -7.0 {
                    v(-0.9, -0.1, 0.4)
                } else {
                    v(0.3, 0.5, 0.8)
                }
            },
            1.0,
        );
    }
    bomb(cfg, g, v(-6.5, -5.35, 3.2), r, v(0.1, -0.35, 1.0), 1.0);
    // crate of bombs in straw
    let ll = Local { c: v(-7.6, 3.0, 1.75), r: rot(0.0, 0.0, 24.0), s: 1.0 };
    let (w, d, h) = (1.95, 2.4, 1.75);
    let n2 = Noise3::new(0.8, seed + 8);
    let crate_ = move |p: V3| {
        let [x, y, z] = local(&ll, p);
        let q = (x.abs() - w).max(y.abs() - d).max(z.abs() - h);
        let gap = (modulo(z + h, 1.17) - 0.02).abs();
        let q =
            q + (-(gap.min(1.17 - gap) / 0.13).powi(2)).exp() * cfg.pick(0.2, 0.12) + (0.05 * n2.at(v(p[0], p[1], 4.0 * p[2])));
        let inner = (x.abs() - w + cfg.pick(0.65, 1.1)).max(y.abs() - d + cfg.pick(0.65, 1.1)).max((h - 1.0) - z);
        smax(q, -inner, 0.08) * 0.9
    };
    g.add(Func(crate_, ll.c - V3::splat(3.6), ll.c + V3::splat(3.6)), 0.03);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            g.add(ll.cuboid(v(sx * w, sy * d, 0.0), v(0.42, 0.42, h + 0.08), 0.08, M3::ID), 0.02);
        }
    }
    bomb(cfg, g, ll.p(v(-0.2, 0.75, 1.55)), 1.1, v(-0.3, 0.2, 1.0), 0.6);
    bomb(cfg, g, ll.p(v(0.2, -1.15, 1.35)), 1.05, v(0.5, -0.4, 0.8), 0.6);
    for _ in 0..cfg.choose(14, 6) {
        // straw
        let a = rng.uniform(0.0, 6.28);
        let c = ll.p(v(rng.uniform(-1.2, 1.2), rng.uniform(-1.8, 1.8), 0.95));
        let o = v(a.cos(), a.sin(), rng.uniform(0.0, 0.5));
        g.add(
            yokai::rod(
                cfg,
                &[c - o * 0.9, c + o * 0.6 + v(0.0, 0.0, 0.35), c + o * 1.6 + v(0.0, 0.0, -0.1)],
                &[0.31, 0.31, 0.31],
                4,
            ),
            0.05,
        );
    }
    // footprints melted into the stone
    for (_, V3([x, y, yaw])) in [v(7.9, 6.6, 60.0), v(5.9, 4.9, 48.0), v(8.3, 2.9, 40.0)].into_iter().enumerate() {
        let mm = Local { c: v(x, y, 0.45), r: rot(0.0, 0.0, yaw), s: 1.0 };
        g.add(mm.ell(v(0.0, 0.0, -0.15), v(1.35, 1.75, 0.6), M3::ID), 0.5);
        for j in [-1.0_f64, 0.0, 1.0] {
            g.add(mm.ell(v(j * 0.85, -1.7 + 0.2 * j.abs(), -0.15), v(0.65, 0.75, 0.55), M3::ID), 0.3);
        }
        g.sub(mm.ell(v(0.0, 0.1, 0.45), v(0.85, 1.25, 0.6), M3::ID), 0.15);
        for j in (if cfg.fdm { &[][..] } else { &[-1.0_f64, 0.0, 1.0] }).iter().copied() {
            g.sub(mm.sphere(v(j * 0.85, -1.75 + 0.2 * j.abs(), 0.32), 0.34), 0.12);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1009;
    let mut rng = Rng::new(seed);
    let mut g = yokai::new_field(cfg, 25.0, 7.0, cfg.pick(0.085, 0.088));
    let mut f = yokai::new_field(cfg, 25.0, 28.5, cfg.pick(0.085, 0.088));
    let mut m = yokai::new_field(cfg, 25.0, 28.5, cfg.pick(0.085, 0.088));
    keg(cfg, &mut f);
    magmin(cfg, &mut f, &mut m, &mut rng, seed);

    goblin(cfg, &mut f, seed);
    floor(cfg, &mut g, &mut rng, seed);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HD.p(v(0.0, 0.2, 2.8))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
