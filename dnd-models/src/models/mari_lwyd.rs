//! Mari Lwyd, Medium, 25 mm base: the "grey mare" of the Welsh midwinter wassailing custom, a horse's skull on a
//! pole carried by a bearer hidden under a white sheet, going from door to door at night to trade insults in verse.
//! Here it is the monster of the tale: what holds the lantern under the sheet has no flesh on its hand.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::{arclen, gradient};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::num::Cells;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const ZS: [f64; 10] = [0.0, 3.0, 7.0, 10.5, 13.0, 14.6, 16.0, 17.6, 19.5, 21.5];
static RX: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(ZS.to_vec(), vec![6.0, 5.4, 4.7, 4.35, 4.0, 3.3, 2.35, 1.85, 1.75, 1.6]));
static RY: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(ZS.to_vec(), vec![5.7, 5.0, 4.2, 3.7, 3.2, 2.7, 2.1, 1.8, 1.75, 1.6]));
static CX: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(ZS.to_vec(), vec![0.75, 0.45, 0.15, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));
static CY: LazyLock<Pchip> = LazyLock::new(|| Pchip::new(ZS.to_vec(), vec![2.3, 2.1, 1.9, 1.8, 1.7, 1.5, 1.2, 0.8, 0.3, -0.3]));
const Z_COLLAR: f64 = 16.6;
static TOP: LazyLock<Pchip> = LazyLock::new(|| {
    pc(&[
        [0.0, 0.55],
        [1.2, 1.2],
        [2.8, 1.5],
        [4.2, 1.25],
        [5.6, 0.85],
        [7.0, 0.5],
        [8.0, 0.22],
        [8.5, -0.5],
        [9.4, -0.95],
        [10.5, -1.45],
    ])
});
static BOT: LazyLock<Pchip> = LazyLock::new(|| {
    pc(&[[0.0, -1.0], [1.6, -1.1], [2.7, -1.7], [3.6, -2.3], [5.6, -2.3], [6.9, -2.1], [8.3, -1.95], [9.7, -2.15], [10.5, -2.15]])
});
static WID: LazyLock<Pchip> = LazyLock::new(|| {
    pc(&[
        [0.0, 0.95],
        [1.2, 1.35],
        [2.4, 1.6],
        [3.3, 1.75],
        [4.4, 1.5],
        [5.8, 1.2],
        [7.2, 0.98],
        [8.4, 0.88],
        [9.6, 0.98],
        [10.5, 0.88],
    ])
});
static JT: LazyLock<Pchip> = LazyLock::new(|| {
    pc(&[[0.8, -0.35], [1.6, -0.3], [2.4, -1.2], [3.4, -2.75], [4.2, -2.95], [6.6, -2.85], [8.0, -2.65], [10.1, -2.7]])
});
static JB: LazyLock<Pchip> = LazyLock::new(|| {
    pc(&[[0.8, -1.3], [1.5, -3.1], [2.4, -4.35], [3.6, -4.55], [5.0, -4.2], [7.0, -3.65], [8.6, -3.55], [10.1, -3.4]])
});
static JX: LazyLock<Pchip> = LazyLock::new(|| pc(&[[0.8, 1.35], [3.0, 1.3], [5.0, 1.05], [7.0, 0.72], [8.4, 0.5], [10.1, 0.42]]));

/// Outward relief of the folds at azimuth a (0 = front, positive toward its left) and height z.
fn relief(cfg: &Cfg, a: f64, z: f64) -> f64 {
    let g = ((Z_COLLAR - 0.4 - z) / 13.0).clamp(0.0, 1.0); // 0 at the collar, 1 near the hem
    let aw = a + 0.16 * (2.0 * a + 0.8).sin() + 0.1 * (5.0 * a + 2.0).sin() + 0.07 * (0.42 * z + 2.0 * a).sin();
    // nine deep folds: soft crests, wide hollows
    let main = 1.12 - ((4.5 * aw + 0.4 + 0.05 * z).sin().powi(2) + cfg.pick(0.07, 0.22)).sqrt();
    let fine = 0.5 + 0.5 * (17.0 * aw + 1.3 * (0.3 * z).sin()).cos();
    let amp = (0.32 + 1.65 * g.powf(0.8)) * cfg.pick(1.0, 0.72);
    let lee = 1.0 + 0.3 * a.sin();
    let neck = ((z - Z_COLLAR - 0.2) / 0.8).clamp(0.0, 1.0);
    let gather = 0.16 * (13.0 * a).cos() * (-((z - Z_COLLAR) / 1.5).powi(2)).exp();
    (1.0 - neck) * (amp * lee * (main - 0.35) + cfg.pick(0.22, 0.06) * fine * (0.3 + g)) + gather
}

fn hem(a: f64) -> f64 {
    1.0 + 0.4 * (2.0 * a + 2.2).sin() + 0.28 * (5.0 * a + 0.5).sin() + 0.45 * ((11.0 * a + 1.0).sin() - 0.45).clamp(0.0, 1.0)
}

fn rad(a: f64, z: f64) -> f64 {
    let (rx, ry) = (RX.at(z), RY.at(z));
    1.0 / ((a.sin() / rx).powi(2) + (a.cos() / ry).powi(2)).sqrt()
}

fn sheet(cfg: &Cfg, hh: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let zz = (p[2] - hh).clamp(0.0, 21.5);
        let (cx, cy) = (CX.at(zz), CY.at(zz));
        let a = (p[0] - cx).atan2(-(p[1] - cy));
        let r = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
        let d = (r - rad(a, zz) - relief(&cfg, a, zz)) * 0.72;
        let d = smax(d, p[2] - hh - 20.6, 0.8);
        smax(d, hem(a) - (p[2] - hh), 0.3)
    };
    Func(fn_, v(-9.5, -7.5, hh), v(10.5, 10.8, hh + 21.0))
}

/// The sheet hanging from the raised arm: a pleated wall under the line shoulder-elbow-wrist.
fn curtain(cfg: &Cfg, hh: f64, sh: V3, el: V3, wr: V3) -> impl Prim + 'static {
    let cfg = *cfg;
    let pp = [sh, el, wr];
    let flat = |p: &V3| v(p[0], p[1], 0.0);
    let ll = arclen(&pp.each_ref().map(flat));
    let pts = pchip3(&ll, &pp, 900);
    let line: Vec<V3> = pts.iter().map(flat).collect();
    let tn: Vec<V3> = gradient(&line).into_iter().map(V3::unit).collect();
    let near = Cells::new(&line, 0.3);
    let fn_ = move |p: V3| {
        let [(i, _)] = near.nearest::<1>(v(p[0], p[1], 0.0));
        let (q, t) = (pts[i], tn[i]);
        let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
        let side = dy * t[0] - dx * t[1];
        let end = (dx * t[0] + dy * t[1]).abs();
        let (s, top) = (i as f64 / 899.0, q[2]);
        let low = hh + 3.0 + 5.2 * s.powf(1.6) + 0.35 * (14.0 * s).sin();
        let drop = ((top - p[2]) / 6.0).clamp(0.0, 1.0);
        let wave = drop * 0.55 * (15.0 * s + 0.25 * p[2]).sin();
        let half = cfg.pick(0.5, 0.62) + 0.22 * drop;
        let d = (((side - wave).abs() - half).max(0.0).powi(2) + end.powi(2)).sqrt() + ((side - wave).abs() - half).min(0.0);
        smax(smax(d * 0.75, p[2] - top, 0.3), low - p[2], 0.3)
    };
    let (lo, hi) = (sh.min(el).min(wr) - V3::splat(1.6), sh.max(el).max(wr) + V3::splat(1.6));
    Func(fn_, v(lo[0], lo[1], hh + 2.0), v(hi[0], hi[1], hi[2]))
}

/// n points of the monotone cubic through `pts` at the parameters s (`PchipInterpolator`).
fn pchip3(s: &[f64], pts: &[V3], n: usize) -> Vec<V3> {
    let c = [0, 1, 2].map(|k| Pchip::new(s.to_vec(), pts.iter().map(|p| p[k]).collect()));
    linspace(0.0, s[s.len() - 1], n).map(|t| v(c[0].at(t), c[1].at(t), c[2].at(t))).collect()
}

fn smooth(pts: &[V3]) -> Vec<V3> {
    pchip3(&arclen(pts), pts, 140)
}

/// Flat ribbon of half width w and half thickness t along a smooth line; nrm are its face normals.
fn strip(pts: Vec<V3>, nrm: &[V3], w: Vec<f64>, t: f64) -> impl Prim + 'static {
    let along: Vec<V3> = gradient(&pts).into_iter().map(V3::unit).collect();
    let nrm: Vec<V3> = nrm.iter().zip(&along).map(|(n, t)| (*n - *t * n.dot(*t)).unit()).collect();
    let e = V3::splat(w.iter().copied().fold(0.0, f64::max) + t);
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), q| (a.min(*q), b.max(*q)));
    let near = Cells::new(&pts, 0.3);
    let at = move |p: V3| {
        let [(i, _)] = near.nearest::<1>(p);
        let d = p - pts[i];
        let r = t * 0.6;
        let qb = d.dot(along[i].cross(nrm[i])).abs() - (w[i] - r);
        let qn = d.dot(nrm[i]).abs() - (t - r);
        let qt = d.dot(along[i]).abs();
        let out = (qb.max(0.0).powi(2) + qn.max(0.0).powi(2) + (qt - 0.15).max(0.0).powi(2)).sqrt();
        out + qb.max(qn).min(0.0) - r
    };
    Func(at, lo - e, hi + e)
}

/// A ribbon lying down the sheet from azimuth a0 to a1, rippling.
fn ribbon(cfg: &Cfg, hh: f64, a0: f64, a1: f64, z0: f64, z1: f64, ph: f64) -> impl Prim + 'static {
    let t = cfg.pick(0.34, 0.66);
    let w = cfg.pick(0.55, 0.8);
    let n = 26;
    let zs = linspace(z0, z1, n).collect::<Vec<_>>();
    let (mut pp, mut nn) = (Vec::new(), Vec::new());
    for (i, z) in zs.iter().copied().enumerate() {
        let s = i as f64 / (n as f64 - 1.0);
        let a = a0 + (a1 - a0) * s + 0.1 * (6.0 * s + ph).sin();
        // it bridges narrow hollows
        let mut r = [-0.12, 0.0, 0.12].into_iter().map(|d| relief(cfg, a + d, z)).fold(f64::MIN, f64::max);
        r += rad(a, z) + 0.16 + 0.22 * s * (1.0 + (11.0 * s + ph).sin());
        pp.push(v(CX.at(z) + r * a.sin(), CY.at(z) - r * a.cos(), hh + z));
        let tw = 0.5 * s * (7.0 * s + ph).sin();
        nn.push(v((a + tw).sin(), -(a + tw).cos(), 0.2));
    }
    let mut line = pp.clone();
    for i in 1..n - 1 {
        line[i] = (pp[i - 1] + pp[i] * 2.0 + pp[i + 1]) / 4.0;
    }
    let mm: Vec<V3> = nn.iter().zip(linspace(0.0, 0.001, n)).map(|(q, e)| *q + V3::splat(e)).collect();
    strip(smooth(&line), &smooth(&mm), linspace(0.8, 1.15, 140).map(|k| w * k).collect(), t)
}

/// Monotone cubic through the points (x, y) (`_pc`).
fn pc(kv: &[[f64; 2]]) -> Pchip {
    Pchip::new(kv.iter().map(|q| q[0]).collect(), kv.iter().map(|q| q[1]).collect())
}

/// Horse skull in the frame L (x left, y back, z up; the poll at the origin, muzzle toward -y) and its lower
/// jaw in the frame L2 (L turned about the hinge).
fn skull_ops(cfg: &Cfg, ll: &Local, l2: &Local) -> Vec<Op> {
    let fdm = cfg.fdm;
    let loc = |fr: &Local, p: V3| (fr.r.inv(p - fr.c) / fr.s).0;
    let (cfg_, la, lb) = (*cfg, *ll, *l2);
    let cranium = move |at: V3| {
        let [x, y, z] = loc(&la, at);
        let u = (-y).clamp(0.0, 10.5);
        let (t, b, w) = (TOP.at(u), BOT.at(u), WID.at(u));
        let (m, hh) = ((t + b) / 2.0, (t - b) / 2.0);
        let vv = ((z - m) / hh).clamp(-1.0, 1.0);
        let w = w * (1.0 - 0.16 * (-vv).clamp(0.0, 1.0) - 0.12 * vv.clamp(0.0, 1.0));
        let p = 2.7;
        let k = ((x / w).abs().powf(p) + ((z - m) / hh).abs().powf(p) + 1e-09).powf(1.0 / p);
        let d = (k - 1.0) * w.min(hh);
        smax(d * 0.8, (y + 5.25).abs() - 5.25, 0.5) * la.s
    };
    let jaw = move |p: V3| {
        let [x, y, z] = loc(&lb, p);
        let u = (-y).clamp(0.8, 10.1);
        let (t, b) = (JT.at(u), JB.at(u));
        let th = cfg_.pick(0.36, 0.6) + 0.1 * ((u - 3.0) / 4.0).clamp(0.0, 1.0);
        let d = smax((x.abs() - JX.at(u)).abs() - th, (z - (t + b) / 2.0).abs() - (t - b) / 2.0, 0.35);
        let d = smax(d, x.abs() - JX.at(u) - th, 0.1);
        smax(d * 0.7, (y + 5.45).abs() - 4.65, 0.4) * lb.s
    };
    let corners = |fr: &Local| {
        let c = [-2.2, 2.2].into_iter().flat_map(|x| [-10.8, 0.4].into_iter().flat_map(move |y| [-4.9, 1.8].map(|z| v(x, y, z))));
        let q: Vec<V3> = c.map(|q| fr.p(q)).collect();
        q.iter().fold((q[0], q[0]), |(a, b), q| (a.min(*q), b.max(*q)))
    };
    let (lo, hi) = corners(ll);
    let mut ops = vec![add(Func(cranium, lo, hi), 0.5)];
    for s in [-1.0, 1.0] {
        // temple hollow, open nose, hollow under the nasal bone, facial crest, cheek arch
        ops.push(sub(ll.ell(v(s * 1.75, -1.75, 0.35), v(0.62, 0.95, 0.75), M3::ID), 0.25));
        ops.push(sub(ll.ell(v(s * 1.0, -8.0, -0.72), v(0.9, 1.45, 0.55), rot(16.0, 0.0, 0.0)), 0.08));
        ops.push(sub(ll.ell(v(s * 1.5, -5.6, 0.0), v(0.45, 1.5, 0.45), rot(8.0, 0.0, s * 14.0)), 0.4));
        ops.push(add(ll.cone(v(s * 1.72, -3.9, -0.62), v(s * 1.3, -6.0, -1.0), 0.3, 0.2), 0.2));
        ops.push(add(ll.cone(v(s * 1.85, -3.5, -0.35), v(s * 1.98, -2.2, -0.35), 0.34, 0.33), 0.12));
        ops.push(add(ll.cone(v(s * 1.98, -2.2, -0.35), v(s * 1.6, -0.9, -0.4), 0.33, 0.36), 0.12));
        // bar behind the orbit, orbit, bauble eye
        ops.push(add(ll.cone(v(s * 1.35, -2.2, 1.0), v(s * 1.95, -2.15, 0.35), 0.34, 0.33), 0.12));
        ops.push(add(ll.cone(v(s * 1.95, -2.15, 0.35), v(s * 1.98, -2.2, -0.35), 0.33, 0.33), 0.1));
        ops.push(sub(ll.sphere(v(s * 1.95, -3.1, 0.42), 0.82), 0.08));
        ops.push(add(
            Ring(
                ll.p(v(s * 1.62, -3.1, 0.42)),
                (ll.r * v(s, -0.22, 0.12).unit()).unit(),
                0.93 * ll.s,
                cfg.r_feature(cfg.pick(0.3, 0.42)),
            ),
            0.08,
        ));
        ops.push(add(ll.sphere(v(s * 1.42, -3.1, 0.42), 0.78), 0.0));
        ops.push(sub(ll.sphere(v(s * 2.2, -3.27, 0.5), cfg.pick(0.34, 0.4)), 0.03));
    }
    ops.push(sub(ll.cone(v(0.0, -8.6, 0.0), v(0.0, -10.4, -0.75), 0.22, 0.2), 0.12)); // split between the front bones
    let (lo, hi) = corners(l2);
    ops.push(add(Func(jaw, lo, hi), 0.12));
    ops.push(add(l2.ell(v(0.0, -9.2, -3.1), v(0.72, 1.05, 0.5), M3::ID), 0.25)); // the chin
    for s in [-1.0, 1.0] {
        ops.push(add(ll.sphere(v(s * 1.45, -1.25, -0.65), 0.5), 0.2)); // hinge
        let ux = 1.18;
        if fdm {
            ops.push(add(ll.cuboid(v(s * (ux - 0.18), -5.0, -2.1), v(0.55, 1.8, 0.65), 0.15, rot(0.0, 0.0, s * 11.0)), 0.05));
        }
        for i in 0..5 {
            let y = -3.75 - 0.72 * i as f64;
            if fdm {
                if i > 0 {
                    ops.push(sub(ll.cone(v(s * 2.0, y + 0.36, -2.75), v(s * 1.3, y + 0.36, -2.75), 0.14, 0.14), 0.02));
                }
                continue;
            }
            let x = interp(-y, &[3.7, 6.7], &[ux - 0.02, ux - 0.32]);
            ops.push(add(ll.cuboid(v(s * x, y, -2.2), v(0.36, 0.33, 0.55), 0.12, M3::ID), 0.03));
            let x = JX.at(-y);
            ops.push(add(l2.cuboid(v(s * x, y, JT.at(-y) - 0.05), v(0.38, 0.33, 0.5), 0.12, M3::ID), 0.03));
        }
    }
    for i in 0..4 {
        // incisors
        let a = (-54.0 + 36.0 * i as f64).to_radians();
        for (fr, z, tilt) in [(ll, -2.2, 14.0), (l2, -2.6, -14.0)] {
            let q = v(cfg.pick(0.72, 0.6) * a.sin(), -9.85 - cfg.pick(0.55, 0.35) * a.cos(), z);
            let e = v(cfg.pick(0.27, 0.4), cfg.pick(0.3, 0.5), cfg.pick(0.62, 0.55));
            ops.push(add(fr.cuboid(q, e, 0.12, rot(tilt, 0.0, 0.0) * rot(0.0, 0.0, a.to_degrees())), 0.03));
        }
    }
    ops
}

/// Holly leaf: a pointed blade with three spines a side and a midrib.
fn leaf(cfg: &Cfg, c: V3, d: V3, up: V3, s: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let d = d.unit();
    let side = up.cross(d).unit();
    let n = d.cross(side);
    let mm = M3([side, d, n]);
    let t = cfg.pick(0.32, 0.6);
    let fn_ = move |p: V3| {
        let [x, y, z] = mm.inv(p - c).0;
        let q = (y / (2.5 * s)).clamp(0.0, 1.0);
        let w = s * (0.85 * (PI * q.powf(0.8)).sin().powf(0.7) * (0.9 + 0.24 * (6.0 * PI * q + PI).cos()) + 0.08);
        let z = z - 0.25 * x.abs() + 0.1 * y * q; // folded along the midrib, tip drooping
        let rib = 0.13 * (1.0 - x.abs() / 0.16).clamp(0.0, 1.0);
        smax(smax(x.abs() - w, z.abs() - t - rib, 0.12) * 0.75, (y - 1.25 * s).abs() - 1.25 * s, 0.1)
    };
    let e = 2.6 * s + 0.4;
    Func(fn_, c - V3::splat(e), c + V3::splat(e))
}

/// Like surf, but on the mean surface: straps bridge the folds.
fn ring_pt(a: f64, z: f64, lift: f64) -> V3 {
    let r = rad(a, z) + lift;
    v(CX.at(z) + r * a.sin(), CY.at(z) - r * a.cos(), z)
}

fn rosette(cfg: &Cfg, c: V3, n: V3, s: f64) -> Vec<Op> {
    let (u, vv, w) = frame(n, UP);
    let mut ops = Vec::new();
    let r = cfg.r_feature(0.33 * s);
    for i in 0..7 {
        let a = 2.0 * PI * i as f64 / 7.0;
        ops.push(add(Sphere(c + (u * a.cos() + vv * a.sin()) * 0.62 * s, r * 1.05), 0.05));
    }
    ops.push(add(Sphere(c + w * 0.18, 0.42 * s), 0.03));
    ops
}

/// A horn lantern hanging from the point ring: loop, domed top, four posts round a candle, a foot.
fn lantern(cfg: &Cfg, ring: V3) -> Vec<Op> {
    let p = ring;
    let r = cfg.r_feature(cfg.pick(0.33, 0.52));
    let mut ops = vec![add(Ring(p + v(0.0, 0.0, -0.75), v(0.0, 1.0, 0.0).unit(), 0.75, r), 0.0)];
    let t = p + v(0.0, 0.0, -1.75);
    ops.push(add(Cone(t + v(0.0, 0.0, 0.2), t + v(0.0, 0.0, -0.25), 0.42, 0.5), 0.05));
    ops.push(add(Cone(t + v(0.0, 0.0, -0.2), t + v(0.0, 0.0, -0.85), 0.5, 1.0), 0.05));
    ops.push(add(Cuboid(t + v(0.0, 0.0, -1.35), v(1.3, 1.3, cfg.pick(0.3, 0.4)), 0.12, M3::ID), 0.05));
    let b = t + v(0.0, 0.0, -4.3);
    ops.push(add(Cuboid(b, v(1.3, 1.3, cfg.pick(0.34, 0.42)), 0.12, M3::ID), 0.0));
    ops.push(add(Cuboid((t + b) / 2.0 + v(0.0, 0.0, -0.65), v(0.74, 0.74, 1.5), 0.1, M3::ID), 0.0)); // the panes, glowing solid
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let q = v(sx * 0.95, sy * 0.95, 0.0);
            ops.push(add(
                Cone(t + q + v(0.0, 0.0, -1.3), b + q, cfg.r_feature(cfg.pick(0.3, 0.45)), cfg.r_feature(cfg.pick(0.3, 0.45))),
                0.0,
            ));
        }
    }
    for a in 0..4 {
        // a candle flame in relief on each pane
        let d = v((a as f64 * PI / 2.0).cos(), (a as f64 * PI / 2.0).sin(), 0.0) * 0.74;
        let m = (t + b) / 2.0 + d;
        ops.push(add(Ellipsoid(m + v(0.0, 0.0, -0.65), v(0.3, 0.3, 0.62), M3::ID), 0.08));
    }
    ops
}

/// A fleshless fist closed over the lantern's loop at bar: wrist bones, knuckles and four curled fingers.
fn hand(cfg: &Cfg, wr: V3, d: V3, bar: V3) -> Vec<Op> {
    let d = d.unit();
    let r = cfg.r_feature(cfg.pick(0.31, 0.56));
    let mut ops = vec![
        add(Cone(wr - d * 1.6 + v(0.0, 0.0, 0.32), bar - d * 1.0 + v(0.0, 0.0, 0.45), r * 1.15, r * 1.15), 0.05),
        add(Cone(wr - d * 1.6 - v(0.0, 0.0, 0.32), bar - d * 1.0 + v(0.0, 0.0, 0.05), r * 1.15, r * 1.15), 0.05),
        add(Ellipsoid(bar - d * 0.85 + v(0.0, 0.0, 0.35), v(0.72, 0.72, 0.6), M3::ID), 0.15),
    ];
    let side = v(0.0, 0.0, 1.0).cross(d).unit();
    for i in 0..4 {
        let o = side * (i as f64 - 1.5) * 0.52;
        let k = bar + o + d * 0.15 + v(0.0, 0.0, 0.75);
        ops.push(add(Cone(bar + o * 0.8 - d * 0.75 + v(0.0, 0.0, 0.5), k, r, r), 0.05));
        ops.push(add(Sphere(k, r * 1.22), 0.04));
        ops.push(add(Cone(k, k + d * 0.62 - v(0.0, 0.0, 0.6), r, r), 0.04));
        ops.push(add(Cone(k + d * 0.62 - v(0.0, 0.0, 0.6), k + d * 0.1 - v(0.0, 0.0, 1.3), r, r * 0.95), 0.04));
    }
    ops
}

/// Two worn slate slabs at the front, a wassail bowl on its side, apples and drifted snow.
fn doorstep(cfg: &Cfg, f: &mut Field, hh: f64, seed: u64) {
    let slab = |c: V3, e: V3, rz: f64| {
        let b = Cuboid(c, e, 0.2, rot(0.0, 0.0, rz));
        let nz = Noise3::new(1.1, seed);
        let (lo, hi) = b.bbox();
        let lam = move |p: V3| b.at(p) + 0.09 * nz.at(v(p[0], p[1], p[2] * 2.2));
        Func(lam, lo - V3::splat(0.2), hi + V3::splat(0.2))
    };
    f.add(slab(v(3.6, -7.3, hh + 0.5), v(4.6, 2.6, 0.75), 24.0), 0.0);
    f.add(slab(v(4.5, -8.3, hh + 1.5), v(3.6, 1.8, 0.62), 24.0), 0.03);
    // the bowl, tipped over, two-handled, on the ground at its right
    let ax = v(-0.55, -0.72, 0.28).unit();
    let c = v(-3.4, -7.0, hh + 1.45);
    f.add(Ellipsoid(c, v(1.75, 1.75, 1.75), M3::ID), 0.0);
    let (u, vv, w) = frame(ax, UP);
    let mm = M3([u, vv, w]);
    f.sub(Cuboid(c + ax * 2.3, v(2.6, 2.6, 1.6), 0.0, mm), 0.0);
    f.sub(Ellipsoid(c + ax * 0.75, v(cfg.pick(1.15, 0.8), cfg.pick(1.15, 0.8), cfg.pick(1.4, 1.2)), mm), 0.06);
    f.add(Ring(c + ax * 0.68, ax.unit(), cfg.pick(1.52, 1.35), cfg.pick(0.34, 0.62)), 0.05);
    f.add(Ring(c - ax * 1.6, ax.unit(), 0.62, cfg.pick(0.36, 0.5)), 0.08);
    f.add(Ring(c + u * 1.75 + ax * 0.1, vv.unit(), 0.58, cfg.pick(0.33, 0.52)), 0.06);
    f.add(Ellipsoid(c + ax * 2.0 + v(0.0, 0.0, -1.45), v(1.7, 1.2, cfg.pick(0.35, 0.5)), M3::ID), 0.3); // spilt ale
    for (x, y, r) in [(-5.6, -8.0, 0.72), (-2.2, -9.7, 0.7), (-0.8, -8.5, 0.66)] {
        let p = v(x, y, hh + 0.25 + r);
        f.add(Sphere(p, r), 0.08);
        f.sub(Sphere(p + v(0.1, -0.1, r + 0.08), 0.24), 0.12);
    }
    let n2 = Noise2::new(2.6, seed + 3);
    let snow = move |p: V3| {
        let a = (p[0] - 0.7).atan2(-(p[1] - 2.2));
        let r = ((p[0] - 0.7).powi(2) + (p[1] - 2.2).powi(2)).sqrt();
        let r0 = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let back = (((a - 2.5).cos() + 0.75) / 1.2).clamp(0.0, 1.0);
        let hgt = back * (1.35 * (-((r - 6.3) / 2.1).powi(2)).exp() + 0.3) * (1.0 + 0.45 * n2.at(p[0], p[1]));
        let hgt = hgt
            + 0.95 * (-(((p[0] - 8.0) / 1.7).powi(2) + ((p[1] + 3.6) / 1.6).powi(2))).exp()
            + 0.7 * (-(((p[0] + 8.6) / 1.8).powi(2) + ((p[1] + 2.2) / 2.0).powi(2))).exp();
        let hgt = hgt * ((11.1 - r0) / 1.2).clamp(0.0, 1.0) - 0.12;
        (p[2] - hh - 0.15 - hgt) * 0.8
    };
    f.add(Func(snow, v(-11.3, -11.3, hh - 0.7), v(11.3, 11.3, hh + 2.4)), 0.25);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2053;
    let (_, hhh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hhh - 0.7), v(r_top, r_top, hhh + 27.5), cfg.vox(0.082));
    let up = v(0.0, 0.0, hhh);
    // the sheet and the bearer
    f.add(sheet(cfg, hhh), 0.0);
    f.sub(Ellipsoid(v(0.7, 2.2, hhh - 0.3), v(4.6, 4.4, 2.0), M3::ID), 0.3); // hollow under the hem
    for [sx, y] in [[-1.0, -2.2], [1.0, -3.3]] {
        // boots
        let x = 0.5 + sx * 1.75;
        f.add(Ellipsoid(v(x + sx * 0.1, y - 1.0, hhh + 0.75), v(0.85, 1.5, 0.62), M3::ID), 0.0);
        f.add(Ellipsoid(v(x + sx * 0.05, y + 0.1, hhh + 1.1), v(0.88, 0.95, 0.9), M3::ID), 0.3);
        f.add(Cuboid(v(x + sx * 0.1, y - 0.8, hhh + 0.28), v(0.9, 1.6, 0.25), 0.2, M3::ID), 0.05);
        f.add(Cone(v(x, y + 0.6, hhh + 1.0), v(x * 0.8, y + 3.4, hhh + 3.6), 0.85, 0.85), 0.3);
    }
    let (sh, el, wr) = (v(-2.6, 0.9, 14.3), v(-5.6, -0.8, 13.5), v(-7.1, -3.6, 14.4));
    f.add(curtain(cfg, hhh, sh + up, el + up, wr + up), 0.8);
    f.add(limb(&[sh + up, el + up, wr + up], &[1.35, 1.1, 1.05], 6), 0.7);
    let dv = (wr - el).unit();
    f.sub(Ellipsoid(wr + up + dv * 1.15, v(0.62, 0.62, 0.62), M3::ID), 0.1);
    let bar = wr + up + dv * 2.1;
    f.apply_ops(&hand(cfg, wr + up, dv, bar));
    f.apply_ops(&lantern(cfg, bar + v(0.0, 0.0, 0.35)));
    // ribbons down the back and sides
    for [a0, a1, z0, z1, ph] in
        [[2.75, 2.45, 19.4, 4.6, 0.0], [3.35, 3.6, 19.2, 6.4, 2.0], [2.1, 1.75, 18.6, 7.4, 4.0], [4.0, 4.35, 18.6, 8.2, 1.0]]
    {
        f.add(ribbon(cfg, hhh, a0, a1, z0, z1, ph), 0.04);
    }
    for (a, z, s) in [(PI - 0.09_f64, 19.5_f64, 1.25_f64), (2.1, 18.7, 0.85), (4.0, 18.7, 0.85)] {
        f.apply_ops(&rosette(cfg, ring_pt(a, z, 0.35) + up, v(a.sin(), -a.cos(), 0.15), s));
    }
    // the skull
    let head = Local { c: v(0.0, 0.7, 20.9) + up, r: rot(0.0, 0.0, 12.0) * rot(17.0, 0.0, 0.0), s: 1.0 };
    let hinge = v(0.0, -1.25, -0.65);
    let rj = rot(20.0, 0.0, 0.0);
    let jaw = Local { c: head.p(hinge - rj * hinge), r: head.r * rj, s: 1.0 };
    f.add(Ellipsoid(head.p(v(0.0, 0.35, -1.0)), v(1.6, 1.25, 1.9), M3::ID), 0.8); // the sheet drawn up behind the skull
    f.apply_ops(&skull_ops(cfg, &head, &jaw));
    // bridle: a strap over the nose and one over the brow, with rosettes at the cheeks
    let r = cfg.r_feature(cfg.pick(0.24, 0.5));
    for u in [4.75, 1.15] {
        let (t, b, w) = (TOP.at(u), BOT.at(u), WID.at(u));
        let (m, hh) = ((t + b) / 2.0, (t - b) / 2.0);
        let mut pts = Vec::new();
        for g in linspace(-1.0, 1.0, 25) {
            let th = g * PI * 0.62;
            let ex = 2.0 / 2.7;
            let x = w * th.sin().abs().powf(ex).copysign(th);
            let z = m + hh * th.cos().abs().powf(ex).copysign(th.cos());
            pts.push(head.p(v(x, -u, z)));
        }
        f.add(limb(&pts, &vec![r; 25], 2), 0.05);
    }
    for s in [-1.0, 1.0] {
        f.apply_ops(&rosette(cfg, head.p(v(s * 1.72, -4.75, -0.85)), head.r * v(s, -0.15, 0.0).unit(), 0.85));
        f.apply_ops(&rosette(cfg, head.p(v(s * 1.62, -0.6, 0.35)), head.r * v(s, 0.2, 0.2).unit(), 1.0));
        // ears: stuffed cloth, cupped, turned a little outward
        let (e0, e1) = (head.p(v(s * 0.95, -0.35, 0.75)), head.p(v(s * 1.75, 0.25, 4.5)));
        let d = (e1 - e0).unit();
        let side = d.cross(head.r * v(s * 0.35, -1.0, 0.2)).unit();
        let mm = M3([side, d.cross(side), d]);
        let fr = if mm.0[1].dot(head.r * v(0.0, -1.0, 0.0)) > 0.0 { mm.0[1] } else { -mm.0[1] };
        let mid = e0 + (e1 - e0) * 0.42;
        f.add(Ellipsoid(mid, v(1.0, 0.68, 2.0), mm), 0.2);
        f.add(Cone(mid, e1, 0.72, cfg.r_feature(cfg.pick(0.32, 0.6))), 0.35);
        f.sub(Ellipsoid(mid + fr * 0.62 + d * 0.1, v(0.56, cfg.pick(0.5, 0.36), 1.5), mm), 0.12);
    }
    // holly between the ears
    let hc = head.p(v(0.0, -1.75, 1.45));
    for [x, y, z, s] in [
        [-1.0, -0.55, 0.25, 0.95],
        [1.0, -0.5, 0.25, 0.95],
        [0.15, -1.0, 0.12, 0.9],
        [-0.45, 0.75, 0.75, 0.85],
        [0.55, 0.7, 0.75, 0.85],
    ] {
        f.add(leaf(cfg, hc + head.r * v(x, y, 0.0) * 0.2, head.r * v(x, y, z), head.r * v(0.0, 0.0, 1.0), s), 0.05);
    }
    for [x, y] in [[-0.38, 0.05], [0.38, 0.0], [0.0, -0.42], [0.02, 0.42]] {
        f.add(Sphere(hc + head.r * v(x, y, 0.5), cfg.pick(0.4, 0.5)), 0.03);
    }
    // collar of bells
    let zc = Z_COLLAR;
    let ring = linspace(0.0, 2.0 * PI, 49).map(|a| ring_pt(a, zc, 0.12) + up).collect::<Vec<_>>();
    f.add(limb(&ring, &vec![cfg.pick(0.42, 0.55); 49], 2), 0.05);
    for a in linspace(-2.2, 2.2, 7) {
        let p = ring_pt(a, zc, 0.5) + up + v(0.0, 0.0, -0.75);
        let o = v(a.sin(), -a.cos(), 0.0);
        let rb = cfg.pick(0.68, 0.75);
        f.add(Sphere(p, rb), 0.06);
        f.add(Ring(p, UP, rb, 0.16), 0.05);
        if !cfg.fdm {
            f.sub(Cone(p + o * rb - v(0.0, 0.0, 0.15), p + o * 0.3 - v(0.0, 0.0, rb), 0.13, 0.13), 0.02);
        }
    }
    doorstep(cfg, &mut f, hhh, seed);
    f.floor(hhh - 0.6);
    f.within(r_top - 0.15);
    let m = f.to_solid()?;
    let head_top = m.bounding_box().ok_or("empty figure")?.max()[2] - hhh;
    let base = textured_base(25.0, Style::Cobblestone, seed, cfg)?;
    let m = base.union(&m);
    let m = largest(m);
    figure(m.simplify(cfg.vox(0.004)), &[("head_top", head_top)]) // merges the triangles of flat areas
}
