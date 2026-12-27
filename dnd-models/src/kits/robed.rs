//! Robed, bony figures (yokai and hags): robes, folded sleeves, torn cloth ends, bare limbs and feathers.
use crate::Cfg;
use crate::geom::{M3, V3, interp, v};
use crate::kits::human::Pchip;
use crate::kits::human::bare_foot_ops;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai::{SKEW, axes};
use crate::kits::undead::spline;
use crate::sdf::{Ellipsoid, Field, Func, Prim, Sphere, smax};
use std::f64::consts::{FRAC_PI_2, PI};

/// Lengthwise folds of a cloth tube.
pub struct Folds {
    /// How many round the tube.
    pub n: f64,
    /// Turn of the folds from one end to the other, in radians.
    pub twist: f64,
    pub seed: f64,
    /// Above 0 rounds the valleys.
    pub soft: f64,
}

/// Baggy cloth over a limb: a tube through pts of radii rs with folds of depth amp (a list along it); m: steps of the tube
/// between two points.
pub fn folded(pts: &[V3], rs: &[f64], amp: &[f64], m: usize, folds: Folds) -> impl Prim + 'static {
    let Folds { n, twist, seed, soft } = folds;
    let q = spline(pts, 80);
    let last = (q.len() - 1) as f64;
    let even = |a: &[f64]| (0..a.len()).map(|i| i as f64 / (a.len() - 1) as f64).collect::<Vec<_>>();
    let at = even(amp);
    let am: Vec<f64> = (0..q.len()).map(|i| interp(i as f64 / last, &at, amp)).collect();
    let base = limb(pts, rs, m);
    let d0 = (q[q.len() - 1] - q[0]).unit();
    let u = d0.cross(v(0.3, 1.0, 0.1)).unit();
    let w = d0.cross(u);
    let most = |a: &[f64]| a.iter().copied().fold(0.0, f64::max);
    let pad = V3::splat(most(rs) + most(amp));
    let (lo, hi) = q.iter().fold((q[0], q[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let f = move |p: V3| {
        let far = |c: V3| (p - c).dot(p - c);
        let i = (1..q.len()).fold((0, far(q[0])), |b, i| if far(q[i]) < b.1 { (i, far(q[i])) } else { b }).0;
        let (o, t) = (p - q[i], i as f64 / last);
        let a = o.dot(w).atan2(o.dot(u)) + twist * t;
        let fold = (0.5 * n * a + 0.6 * (2.0 * a + seed).sin() + 0.8 * (3.0 * t + seed).sin()).sin().hypot(soft);
        base.at(p) + am[i] * (0.75 - 1.5 * fold.sqrt())
    };
    Func(f, lo - pad, hi + pad)
}

/// Cloth round a leaning trunk. st: stations [z, cx, cy, rx, ry], rising; n folds of the depth amp ([z, depth], rising); rag:
/// depth of the torn hem.
pub fn robe(st: &[[f64; 5]], n: f64, amp: &[[f64; 2]], rag: f64, seed: f64, twist: f64) -> impl Prim + 'static {
    let (z0, z1) = (st[0][0], st[st.len() - 1][0]);
    let col = |i: usize| st.iter().map(|s| s[i]).collect::<Vec<_>>();
    let [cx, cy, rx, ry] = [1, 2, 3, 4].map(|i| Pchip::new(col(0), col(i)));
    let (az, av): (Vec<f64>, Vec<f64>) = amp.iter().map(|a| (a[0], a[1])).unzip();
    let r = st.iter().map(|s| s[3].max(s[4])).fold(0.0, f64::max) + av.iter().copied().fold(0.0, f64::max);
    let ends = |i: usize| (col(i).into_iter().fold(f64::MAX, f64::min) - r, col(i).into_iter().fold(f64::MIN, f64::max) + r);
    let ((x0, x1), (y0, y1)) = (ends(1), ends(2));
    let f = move |p: V3| {
        let z = p[2].clamp(z0, z1);
        let (rx, ry) = (rx.at(z), ry.at(z));
        let (x, y) = ((p[0] - cx.at(z)) / rx, (p[1] - cy.at(z)) / ry);
        let a = y.atan2(x) + twist * (p[2] - z0);
        let w = (0.5 * n * a + 0.7 * (2.0 * a + seed).sin() + 0.25 * (0.6 * p[2] + seed).sin()).sin().abs();
        let d = (x.hypot(y) - 1.0) * rx.min(ry) + interp(z, &az, &av) * (0.8 - 1.5 * w.powf(0.8));
        let hem = z0 + rag * (0.5 + 0.5 * (7.0 * a + seed).sin() * (11.0 * a + 2.0 * seed).sin());
        smax(smax(d, hem - p[2], 0.25), p[2] - z1, 0.4) * 0.72
    };
    Func(f, v(x0, y0, z0 - 0.1), v(x1, y1, z1 + 0.1))
}

/// Cut the rounded end of a cloth tube off at p (torn) and, on resin, hollow its mouth. r: radius of the tube there; wall:
/// thickness of the cloth, 0 for the usual one.
#[allow(clippy::too_many_arguments)]
pub fn open_end(cfg: &Cfg, f: &mut Field, p: V3, d: V3, r: f64, depth: f64, rag: f64, seed: f64, wall: f64) {
    let m = axes(d.unit(), SKEW);
    let wall = if wall == 0.0 { cfg.pick(0.75, 1.15) } else { wall };
    let e = r + 1.6;
    let (rag, fringe) = (rag * cfg.pick(1.0, 0.45), cfg.pick(0.12, 0.0));
    let cut = move |q: V3| {
        let [x, y, z] = m.inv(q - p).0;
        let a = y.atan2(x);
        let edge = rag * (5.0 * a + seed).sin() * (3.0 * a + 2.0 * seed).sin() + fringe * (13.0 * a).sin();
        ((edge - z) * 0.75).max((x.hypot(y) - e).max(z - r - 2.0))
    };
    let hollow = move |q: V3| {
        let [x, y, z] = m.inv(q - p).0;
        (x.hypot(y) - (r - wall) + 0.25 * (-z).clamp(0.0, 3.0)).max(-z - depth) * 0.9
    };
    let b = V3::splat(e + 1.8);
    f.sub(Func(cut, p - b, p + b), cfg.pick(0.08, 0.3));
    if !cfg.fdm {
        f.sub(Func(hollow, p - b, p + b), 0.12);
    }
}

/// Bare, sinewy leg with a kneecap, shin, calf and toes; fwd: where the foot points; s: size of the foot; thin: of the leg.
pub fn leg(cfg: &Cfg, f: &mut Field, [hip, kn, an]: [V3; 3], fwd: V3, ground: f64, s: f64, thin: f64) {
    let d = (an - kn).unit();
    let ahead = v(fwd[0], fwd[1], 0.0).unit();
    let back = -ahead;
    f.add(limb(&[hip, (hip + kn) / 2.0, kn], &[1.5 * thin, 1.25 * thin, 0.92 * thin], 7), 0.4);
    f.add(Ellipsoid(kn - back * 0.3, v(0.72 * thin, 0.72 * thin, 0.85 * thin), M3::ID), 0.2);
    f.add(limb(&[kn, kn * 0.6 + an * 0.4 + back * 0.25, an], &[0.88 * thin, 0.95 * thin, 0.56], 7), 0.2);
    f.add(limb(&[kn - back * 0.55 + d * 0.8, an - back * 0.4 - d * 0.6], &[0.36, 0.3], 3), 0.2); // shin
    let (body, detail) = bare_foot_ops(cfg, an, fwd, ground, s, 1.0);
    f.apply_ops(&body);
    if !cfg.fdm {
        f.apply_ops(&detail);
        return;
    }
    let side = ahead.cross(v(0.0, 0.0, 1.0));
    for x in [-0.55, 0.1, 0.65] {
        let p = v(an[0], an[1], ground + 0.5 * s) + ahead * 2.4 * s + side * x * s;
        f.add(limb(&[p, p + ahead * s], &[0.5, 0.48], 3), 0.1);
    }
}

/// Bony arm: elbow knob, forearm with two tendons.
pub fn arm(f: &mut Field, sh: V3, el: V3, wr: V3, s: f64) {
    f.add(limb(&[sh, (sh + el) / 2.0, el], &[0.98 * s, 0.82 * s, 0.68 * s], 6), 0.3);
    f.add(Sphere(el, 0.74 * s), 0.15);
    f.add(limb(&[el, el * 0.65 + wr * 0.35, wr], &[0.7 * s, 0.84 * s, 0.52 * s], 6), 0.15);
    let across = axes(wr - el, SKEW).0[0];
    for side in [-0.42, 0.42] {
        let o = across * side * s;
        f.add(limb(&[el * 0.7 + wr * 0.3 + o, wr + o * 0.7], &[0.36 * s, 0.3 * s], 3), 0.12);
    }
}

/// Feather from root along d, blade normal n: length l, half width w, half thickness t, bent toward n by `bend` at the tip;
/// ridge: height of the shaft; barb: of the barbs (resin).
#[allow(clippy::too_many_arguments)]
pub fn feather(
    cfg: &Cfg,
    root: V3,
    d: V3,
    n: V3,
    l: f64,
    w: f64,
    t: f64,
    bend: f64,
    ridge: f64,
    barb: f64,
) -> impl Prim + 'static {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let s = n.cross(d);
    let barb = cfg.pick(barb, 0.0);
    let f = move |p: V3| {
        let q = p - root;
        let (a, b, c) = (q.dot(d), q.dot(s), q.dot(n));
        let u = (a / l).clamp(0.0, 1.0);
        let c = c - bend * u * u;
        let taper = (1.0 - 0.92 * ((u - 0.68) / 0.32).clamp(0.0, 1.0).powi(2)).sqrt();
        let wide = w * (0.6 + 0.4 * (FRAC_PI_2 * (u / 0.45).clamp(0.0, 1.0)).sin()) * taper;
        let half = t + ridge * (-(b / 0.17).powi(2)).exp() + barb * (2.0 * PI * (a - 1.1 * b.abs()) / 0.75).sin();
        smax(smax(b.abs() - wide, (a - l).max(-a - 0.2), 0.2) * 0.8, (c.abs() - half) * 0.85, 0.1)
    };
    let e = root + d * l;
    let m = V3::splat(w + t + 0.3);
    let (lo, hi) = (root.min(e), root.max(e));
    Func(f, lo.min(lo + n * bend) - m, hi.max(hi + n * bend) + m)
}
