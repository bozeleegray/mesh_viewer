//! Death Knight, Medium, 25 mm base: a fallen knight risen in blackened plate. It has broken out of its own
//! tomb and stands with one boot on the broken slab, a rune-cut greatsword planted point-down in its right hand
//! and a globe of hellfire gathering over its raised left.
use crate::bases::Style;
use crate::bases::heightfield;
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, frame, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::parts;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Op;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

const HIP: Pair<V3> = Pair([v(-1.6, 0.7, 12.0), v(1.6, 0.6, 12.1)]);
const KNEE: Pair<V3> = Pair([v(-2.75, -0.35, 6.7), v(3.35, -3.3, 8.5)]);
const ANK: Pair<V3> = Pair([v(-2.9, 1.5, 1.35), v(3.75, -2.9, 3.55)]);
static TOE: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-0.42, -1.0, 0.0).unit(), v(0.3, -1.0, 0.0).unit()]));
const SH: Pair<V3> = Pair([v(-3.85, 0.55, 18.5), v(3.95, 0.5, 18.7)]);
const EL: Pair<V3> = Pair([v(-6.5, 0.9, 15.1), v(7.0, -0.9, 15.5)]);
const HAND: Pair<V3> = Pair([v(-6.0, -3.2, 13.2), v(7.7, -5.0, 17.3)]);
const TIP: V3 = v(-8.3, -6.0, -0.1);
const HC: V3 = v(-0.1, -0.75, 22.35);
static HR: LazyLock<M3> = LazyLock::new(|| rot(0.0, 0.0, -10.0) * rot(10.0, 0.0, 0.0));
const SLAB: f64 = 2.35;
static CX: LazyLock<Pchip> = LazyLock::new(|| Pchip::points(&[[10.0, 0.0], [13.0, 0.0], [16.0, 0.0], [20.0, 0.0]]));
static CY: LazyLock<Pchip> = LazyLock::new(|| Pchip::points(&[[9.0, 0.5], [13.0, 0.45], [15.0, 0.3], [17.5, 0.2], [20.5, 0.15]]));
static BX: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[[13.6, 2.3], [14.6, 2.4], [16.0, 3.0], [17.4, 3.35], [18.6, 3.0], [19.4, 2.1], [20.0, 1.5]])
});
static BF: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[[13.6, 1.75], [14.6, 1.95], [16.0, 2.65], [17.0, 2.75], [18.2, 2.3], [19.3, 1.55], [20.0, 1.3]])
});
static BB: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::points(&[[13.6, 1.6], [14.6, 1.7], [16.0, 2.0], [17.6, 2.25], [18.8, 1.9], [19.4, 1.5], [20.0, 1.3]])
});
static FX: LazyLock<Pchip> = LazyLock::new(|| Pchip::points(&[[9.6, 4.0], [11.0, 3.6], [12.5, 3.05], [13.7, 2.5], [14.2, 2.4]]));
static FF: LazyLock<Pchip> = LazyLock::new(|| Pchip::points(&[[9.6, 2.9], [11.0, 2.6], [12.5, 2.25], [13.7, 1.95], [14.2, 1.9]]));
static FB: LazyLock<Pchip> = LazyLock::new(|| Pchip::points(&[[9.6, 3.0], [11.0, 2.75], [12.5, 2.3], [13.7, 1.8], [14.2, 1.7]]));
const HEM: [[f64; 2]; 17] = [
    [-6.0, 3.2],
    [-4.9, 2.9],
    [-4.4, 4.8],
    [-3.9, 4.8],
    [-3.3, 1.0],
    [-2.2, 0.8],
    [-1.75, 3.4],
    [-1.3, 3.4],
    [-0.8, 0.2],
    [0.5, 0.0],
    [1.7, -0.3],
    [2.9, -0.3],
    [3.3, 2.7],
    [3.7, 2.7],
    [4.1, 0.4],
    [5.4, 0.7],
    [6.0, 1.6],
];
/// Frame (side, front, along) for a limb running along w with its outer face toward `front`.
fn axes(w: V3, front: V3) -> M3 {
    let w = w.unit();
    let vv = (front - w * front.dot(w)).unit();
    M3([vv.cross(w), vv, w])
}

/// Plate turned round the line a-b. rows: (t, half width, front depth, back depth), t in 0..1 from a to b.
/// keel raises a ridge down the front; relief(t, angle, mm from a) adds to the radius.
fn shell(
    a: V3,
    b: V3,
    front: V3,
    rows: &[[f64; 4]],
    relief: impl Fn(f64, f64, f64) -> f64 + Send + Sync + 'static,
    [keel, keel_w]: [f64; 2],
    edge: f64,
) -> impl Prim {
    let ll = (b - a).len();
    let rr = axes(b - a, front);
    let col = |k: usize| rows.iter().map(|q| q[k]).collect::<Vec<_>>();
    let [rx, rf, rb] = [1, 2, 3].map(|k| Pchip::new(col(0), col(k)));
    let (t0, t1) = (rows[0][0], rows[rows.len() - 1][0]);
    let m = rows.iter().flat_map(|q| &q[1..]).copied().fold(0.0, f64::max) + keel + 0.5;
    let fn_ = move |p: V3| {
        let V3([u, vv, w]) = rr.inv(p - a);
        let t = (w / ll).clamp(t0, t1);
        let (g, r) = (u.atan2(vv), u.hypot(vv));
        let rad = 1.0 / ((g.sin() / rx.at(t)).powi(2) + (g.cos() / (if vv > 0.0 { rf.at(t) } else { rb.at(t) })).powi(2)).sqrt();
        let rad = rad + keel * (-(g / keel_w).powi(2)).exp() + relief(t, g, w);
        smax((r - rad) * 0.8, (t0 * ll - w).max(w - t1 * ll), edge)
    };
    let (e0, e1) = (a + (b - a) * t0, a + (b - a) * t1);
    Func(fn_, e0.min(e1) - V3::splat(m), e0.max(e1) + V3::splat(m))
}

/// Rolled edge: a round bead of width w and height h at t0.
fn rim(t: f64, t0: f64, w: f64, h: f64) -> f64 {
    h * (1.0 - ((t - t0) / w).powi(2)).clamp(0.0, 1.0).sqrt()
}

/// Profile of overlapping plates over one plate, fr 0..1: rises to the lower edge, then a steep sloped return
/// (an undercut lip would print as a knife edge).
fn lap(fr: f64) -> f64 {
    if fr < 0.66 { fr / 0.66 - 0.5 } else { 0.5 - (fr - 0.66) / 0.34 }
}

/// Laminated dome (pauldron, couter): a cap round the axis w, then `lames` overlapping plates down to the
/// polar angle th1. radii: side, front, height along w.
fn dome(c: V3, w: V3, front: V3, radii: V3, lames: f64, step: f64, th0: f64, th1: f64, ridge: f64) -> impl Prim {
    let rr = axes(w, front);
    let fn_ = move |p: V3| {
        let V3([u, vv, q]) = rr.inv(p - c);
        let k = ((u / radii[0]).powi(2) + (vv / radii[1]).powi(2) + (q / radii[2]).powi(2)).sqrt();
        let (th, g) = ((u / radii[0]).hypot(vv / radii[1]).atan2(q / radii[2]), u.atan2(vv));
        let s = ((th - th0) / (th1 - th0) * lames).clamp(0.0, lames);
        let fr = s - s.floor();
        let rel = if s > 0.0 { step * lap(fr) } else { 0.0 }; // each plate rises to its lower edge
        let rel = rel + (if th < th0 { 0.5 * step * smoothstep(th0 - 0.3, th0 - 0.06, th) } else { 0.0 });
        let rel = rel + ridge * (-((g.abs() - PI / 2.0) * th.clamp(0.2, 9.0) / 0.22).powi(2)).exp();
        let mr = radii.0.into_iter().fold(f64::MAX, f64::min);
        smax((k - 1.0) * mr * 0.85 - rel, (th - th1) * mr * 0.8, 0.12)
    };
    let m = radii.0.into_iter().fold(f64::MIN, f64::max) + step + ridge + 0.2;
    Func(fn_, c - V3::splat(m), c + V3::splat(m))
}

/// The trunk plates at p: height within z0..z1, bearing (0 in front), distance from the axis, radius there.
fn polar(p: V3, z0: f64, z1: f64, [rx, rf, rb]: [&Pchip; 3]) -> [f64; 4] {
    let zz = p[2].clamp(z0, z1);
    let (dx, dy) = (p[0] - CX.at(zz), p[1] - CY.at(zz));
    let a = dx.atan2(-dy);
    [zz, a, dx.hypot(dy), radius(a, zz, [rx, rf, rb])]
}

fn radius(a: f64, z: f64, [rx, rf, rb]: [&Pchip; 3]) -> f64 {
    let depth = if a.cos() > 0.0 { rf } else { rb };
    1.0 / ((a.sin() / rx.at(z)).powi(2) + (a.cos() / depth.at(z)).powi(2)).sqrt()
}

/// Point on the breastplate and back plate.
fn bsurf(a: f64, z: f64, lift: f64) -> V3 {
    let r = radius(a, z, [&BX, &BF, &BB]) + lift;
    v(CX.at(z) + r * a.sin(), CY.at(z) - r * a.cos(), z)
}

/// Point on the fauld.
fn fsurf(a: f64, z: f64, lift: f64) -> V3 {
    let r = radius(a, z, [&FX, &FF, &FB]) + lift;
    v(CX.at(z) + r * a.sin(), CY.at(z) - r * a.cos(), z)
}

fn cuirass(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let [zz, a, r, rad] = polar(p, 13.6, 20.0, [&BX, &BF, &BB]);
        let fr = a.cos() > 0.0;
        let rel = cfg.pick(0.42, 0.36) * (-(a * rad / 0.42).powi(2)).exp() * smoothstep(19.4, 18.4, zz); // medial ridge
        // flutes fanning up from the waist over the breast, and down the back plate
        let fan = (4.6 * a * (1.0 + 0.05 * (zz - 15.0))).sin().abs().powf(0.7);
        let rel = rel
            - (if a.abs() > 0.3 {
                cfg.pick(0.2, 0.12) * (1.0 - fan) * smoothstep(14.9, 15.9, zz) * smoothstep(18.5, 17.6, zz)
            } else {
                0.0
            });
        // plackart: a second plate rising to a cusp at the middle, lapped over the breastplate
        let top = 15.35 + 1.0 * (-(a / 0.42).powi(2)).exp();
        let rel = rel + (if fr { 0.24 * smoothstep(0.08, -0.08, zz - top) } else { 0.0 });
        // rolled edge at the neck
        let nz = 18.95 - 0.35 * a.cos();
        let rel = rel + cfg.pick(0.3, 0.3) * (1.0 - ((zz - nz) / 0.32).powi(2)).clamp(0.0, 1.0).sqrt();
        smax((r - rad - rel) * 0.8, (13.6 - p[2]).max(p[2] - 19.9), 0.15)
    };
    Func(fn_, v(-4.2, -3.6, 13.4), v(4.2, 3.4, 20.1))
}

/// Four lames below the waist, each lapping out over the next, cut up in an arch in front.
fn fauld(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let [zz, a, r, rad] = polar(p, 9.6, 14.2, [&FX, &FF, &FB]);
        let s = (14.0 - zz + 0.25 * (2.0 * a).cos()) / 0.92;
        let fr = s - s.floor();
        let rel = cfg.pick(0.3, 0.26) * lap(fr);
        let rel = rel + 0.16 * (-(a * rad / 0.3).powi(2)).exp();
        let low = 10.35 + 0.75 * (-(a / 0.5).powi(2)).exp();
        smax((r - rad - rel) * 0.75, (low - p[2]).max(p[2] - 14.1), 0.28)
    };
    Func(fn_, v(-4.6, -3.4, 9.6), v(4.6, 4.2, 14.3))
}

/// Rows of mail: staggered studs.
fn mail(cfg: &Cfg, z: f64, a: f64, rad: f64) -> f64 {
    let p = cfg.pick(0.62, 0.95);
    let row = (z / (p * 0.8)).floor();
    let u = a * rad / p + 0.5 * modulo(row, 2.0);
    cfg.pick(0.15, 0.08) * (PI * (u - u.round_ties_even())).cos() * (PI * (z / (p * 0.8) - row - 0.5)).cos()
}

/// Mail skirt under the fauld, ending in a ragged edge.
fn skirt(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let [_, a, r, rad] = polar(p, 9.6, 14.2, [&FX, &FF, &FB]);
        let rad = rad * 0.93 - 0.05;
        let low = 8.7 + 0.5 * (3.0 * a + 1.0).sin();
        smax((r - rad - mail(&cfg, p[2], a, rad)) * 0.75, (low - p[2]).max(p[2] - 12.0), 0.5)
    };
    Func(fn_, v(-4.4, -3.4, 7.6), v(4.4, 4.2, 12.2))
}

fn legs(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    for s in [-1.0, 1.0] {
        let (h, k, a, t) = (HIP[s], KNEE[s], ANK[s], TOE[s]);
        let fr = (t + v(0.0, 0.0, 0.15)).unit();
        // cuisse, fluted, with a stop-rib above the knee
        let cu = move |q: f64, g: f64, _w: f64| {
            rim(q, 0.72, 0.045, 0.24) - cfg.pick(0.12, 0.06) * (1.0 - (3.0 * g).sin().abs()) * smoothstep(0.75, 0.65, q)
        };
        f.add(
            shell(
                h,
                k,
                fr,
                &[[0.0, 1.75, 1.7, 1.9], [0.35, 1.6, 1.6, 1.7], [0.7, 1.28, 1.3, 1.3], [1.0, 1.12, 1.15, 1.1]],
                cu,
                [0.22, 0.28],
                0.12,
            ),
            0.12,
        );
        // greave: calf swell behind, sharp shin ridge
        let gr = move |q: f64, g: f64, _w: f64| {
            rim(q, 0.2, 0.045, 0.2) + rim(q, 0.92, 0.05, 0.22) - 0.14 * (-((g.abs() - 1.6) / 0.09).powi(2)).exp()
        };
        f.add(
            shell(
                k,
                a,
                fr,
                &[
                    [0.0, 1.05, 1.05, 1.05],
                    [0.2, 1.22, 1.15, 1.35],
                    [0.42, 1.28, 1.15, 1.55],
                    [0.75, 0.98, 0.95, 1.05],
                    [1.0, 1.02, 1.0, 0.98],
                ],
                gr,
                [0.34, 0.22],
                0.12,
            ),
            0.08,
        );
        // poleyn: pointed cap with two lames and a fluted wing on the outer side
        let d = if s > 0.0 { ((k - h).unit() - (a - k).unit()).unit() } else { (fr + v(0.0, 0.0, 0.1)).unit() };
        let ax = (fr + d * 0.5).unit();
        f.add(dome(k + ax * 0.2, ax, v(0.0, 0.0, 1.0), v(1.35, 1.6, 1.45), 2.0, 0.26, 0.7, 1.7, 0.1), 0.06);
        f.add(Cone(k + ax * 1.2, k + ax * 2.15, 0.55, cfg.pick(0.31, 0.53)), 0.2);
        let o = v(0.0, 0.0, 1.0).cross(fr).unit() * (if v(0.0, 0.0, 1.0).cross(fr)[0] * s > 0.0 { 1.0 } else { -1.0 });
        for g in [-0.75_f64, 0.0, 0.75] {
            let p = k + o * 1.15 - fr * 0.1;
            let e = (-fr * g.cos() + v(0.0, 0.0, g.sin())).unit();
            f.add(Cone(p, p + e * 1.45 + o * 0.3, cfg.pick(0.42, 0.52), cfg.pick(0.31, 0.53)), 0.22);
        }
        // sabaton: lapped plates along the foot to a pointed toe
        let g0 = if s > 0.0 { SLAB } else { 0.0 };
        let sd = v(t[1], -t[0], 0.0);
        let sab = move |p: V3| {
            let (xx, yy, zz) = (p[0] - a[0], p[1] - a[1], p[2] - g0);
            let (q, u) = (xx * t[0] + yy * t[1], xx * sd[0] + yy * sd[1]);
            let w = interp(q, &[-1.3, -0.6, 0.6, 1.9, 2.9, 3.9], &[0.6, 0.95, 1.0, 1.12, 0.8, 0.12]);
            let hh = interp(q, &[-1.3, -0.4, 0.8, 1.8, 2.8, 3.9], &[1.2, 1.55, 1.45, 0.98, 0.72, 0.42]);
            let saw = modulo(q / 0.62, 1.0);
            let hh = hh + cfg.pick(0.18, 0.14) * lap(1.0 - saw) * smoothstep(0.3, 0.7, q) * smoothstep(3.4, 3.1, q);
            let kk = ((u / w.max(0.1)).powi(2) + zz.max(0.0).powi(2) / hh.powi(2)).sqrt();
            let dd = (kk - 1.0) * w.min(hh) * 0.8;
            smax(smax(dd, -1.35 - q, 0.3), -0.35 - zz, 0.1)
        };
        f.add(Func(sab, a + v(-4.4, -4.4, -a[2] + g0 - 0.4), a + v(4.4, 3.0, -a[2] + g0 + 2.0)), 0.08);
    }
}

/// Two hinged plates hanging from the fauld over the thighs.
fn tassets(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    for s in [-1.0, 1.0] {
        let n = (KNEE[s] - HIP[s]).unit();
        for j in 0..4 {
            let top = if s < 0.0 { fsurf(s * 0.86, 10.9, 0.05) } else { HIP[s] + n * 0.9 + v(0.55, -0.6, 0.75).unit() * 1.75 };
            let dn = if s < 0.0 { (n + v(s * 0.12, -0.12, 0.0)).unit() } else { (n + v(0.05, 0.0, -0.08)).unit() };
            // the raised thigh carries its tasset on top
            let o = if s < 0.0 { v(s * 0.75, -1.0, 0.0) } else { v(0.6, -0.6, 0.8) };
            let fr = (o - dn * o.dot(dn)).unit();
            let sd = dn.cross(fr);
            let c = top
                + dn * (0.35 + 0.88 * j as f64)
                + fr * (0.25 - 0.02 * j as f64)
                + v(if s < 0.0 { -0.25 } else { 0.0 }, 0.0, 0.0);
            let rr = M3([sd, fr, dn]) * rot(-7.0, 0.0, 0.0);
            let w = (if s < 0.0 { 1.3 } else { 1.55 }) - 0.05 * j as f64 - (if j == 3 { 0.25 } else { 0.0 });
            let j = j as f64;
            let plate = move |p: V3| {
                let V3([u, vv, q]) = rr.inv(p - c);
                let bow = vv + 0.16 * u * u - 0.2 * (-(u / 0.3).powi(2)).exp(); // wraps the thigh, with a crease
                let lo = 0.58 - (if j == 3.0 { 0.24 * u * u } else { 0.0 });
                let d = smax(bow.abs() * 0.93 - cfg.pick(0.42, 0.56), smax(u.abs() - w, q.abs() - lo, 0.25), 0.12);
                let rv = (u.abs() - w + 0.45).hypot(q - 0.1) - cfg.pick(0.34, 0.36);
                cfg.choose(smin(d * 0.85, rv.max(bow - 0.56), 0.05), d * 0.85)
            };
            f.add(Func(plate, c - V3::splat(2.3), c + V3::splat(2.3)), 0.05);
        }
    }
}

fn belt(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let [_, a, r, rad] = polar(p, 9.6, 14.2, [&FX, &FF, &FB]);
        let z0 = 13.75 - 0.12 * a.cos();
        let st = if (p[2] - z0).abs() < 0.3 {
            0.1 * (1.0 - ((modulo(a * 7.0 / PI, 1.0) - 0.5) / 0.22).powi(2)).clamp(0.0, 1.0).sqrt()
        } else {
            0.0
        };
        smax((r - rad - 0.42 - st) * 0.8, (p[2] - z0).abs() - 0.48, 0.14)
    };
    f.add(Func(fn_, v(-3.4, -3.0, 13.0), v(3.4, 2.9, 14.6)), 0.04);
    f.apply_ops(
        &parts::small_skull(&cfg, fsurf(0.0, 13.75, 0.45), 0.0, 6.0, 0.0, 0.46, false, None)
            .into_iter()
            .map(|o| Op { k: o.k * 0.3, ..o })
            .collect::<Vec<_>>(),
    );
    // torn tabard strip under the buckle
    let ty = |x: f64, z: f64| {
        let z = z.clamp(4.0, 13.4);
        let (u, g) = (x - 0.12 * (13.2 - z) - 0.25 * (0.55 * z).sin(), (13.4 - z) / 9.0);
        v(
            interp(z, &[4.0, 7.0, 10.0, 11.5, 13.4], &[-3.5, -3.35, -3.1, -2.75, -2.15]) - 0.32 * g * (3.0 * u + 0.6 * z).cos(),
            u,
            g,
        )
    };
    let tab = move |p: V3| {
        let y = ty(p[0], p[2])[0];
        let gx = (ty(p[0] + 0.05, p[2])[0] - y) / 0.05;
        let n2: f64 = 1.0 / (1.0 + gx * gx);
        let V3([_, u, g]) = ty(p[0] + gx * (p[1] - y).clamp(-2.0, 2.0) * n2, p[2]); // edges cut square to the cloth
        let w = 1.15 + 0.35 * g;
        // torn up the middle
        let low = 5.1 + cfg.pick(1.7, 0.0) * smoothstep(0.42, 0.18, (u - 0.1).abs()) + (if u > 0.1 { 0.6 } else { 0.0 });
        smax((p[1] - y).abs() * n2.sqrt() - cfg.pick(0.44, 0.66), (u.abs() - w).max((low - p[2]) * 0.6), cfg.pick(0.2, 0.3))
    };
    f.add(Func(tab, v(-2.4, -4.6, 4.4), v(3.8, -1.4, 13.5)), 0.08);
}

/// The death wound: the breastplate split over the heart side, ribs showing in it.
fn rent(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let c = bsurf(0.72, 17.3, 0.0);
    let nrm = (c - v(0.0, 0.2, 17.3)).unit();
    let (u, vv, w) = frame(nrm, UP);
    let d = (-u * 0.55 + vv * 0.85).unit();
    let e = w.cross(d);
    let rr = M3([e, w, d]);
    let ln = cfg.pick(2.05, 1.8);
    f.sub(Ellipsoid(c + w * 0.35, v(0.78, 1.0, ln), rr), 0.04);
    for q in cfg.choose(vec![-1.05, -0.35, 0.35, 1.05], vec![-0.7, 0.55]) {
        // ribs, sunk below the plate
        let p = c + d * q - w * 0.42;
        f.add(
            limb(
                &[p - e * 0.95 + d * 0.25 - w * 0.1, p + w * 0.1, p + e * 0.95 - d * 0.25 - w * 0.1],
                &vec![cfg.pick(0.24, 0.36); 3],
                4,
            ),
            0.02,
        );
    }
    for s in [-1.0, 1.0] {
        // torn lips, turned outward in jags
        let mut pts = Vec::new();
        for (i, t) in linspace(-1.0, 1.0, 9).enumerate() {
            let q = c + d * t * (ln + 0.05) + e * s * (0.86 * (1.0 - t * t).max(0.0).sqrt() + 0.12 * (i % 2) as f64);
            let nq = (q - v(0.0, 0.2, q[2])).unit();
            let a = nq[0].atan2(-nq[1]);
            pts.push(bsurf(a, q[2], 0.2 * (i % 2) as f64 * (1.0 - t * t)));
        }
        f.add(limb(&pts, &vec![cfg.pick(0.4, 0.58); 9], 3), 0.06);
    }
}

fn pauldrons(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let up = if s < 0.0 { v(s * 0.75, -0.12, 0.8).unit() } else { v(s * 0.7, -0.15, 0.85).unit() };
        let c = SH[s] + v(s * 0.15, -0.05, 0.1);
        f.add(dome(c, up, v(0.0, -1.0, 0.0), v(2.1, 2.25, 1.75), cfg.pick(3.0, 2.0), 0.25, 0.55, 1.95, 0.2), 0.05);
        // haute-piece: an upstanding guard beside the neck, scalloped and spiked
        let q = [-1.5_f64, -0.8, 0.0, 0.8, 1.5]
            .into_iter()
            .map(|y| c + up * 1.25 + v(-s * 0.55, y, 0.25 + 0.25 * y.cos()))
            .collect::<Vec<_>>();
        f.add(limb(&q, &vec![cfg.pick(0.38, 0.5); 5], 5), 0.12);
        for [g, ln] in [[-0.75_f64, 1.5_f64], [0.0, 2.2], [0.75, 1.6]] {
            // spikes along the crest
            let d = (up + v(s * 0.35, g.sin() * 0.9, 0.1)).unit();
            let p = c + (up + v(s * 0.25, g.sin() * 1.1, 0.0)).unit() * 1.6;
            f.add(Cone(p, p + d * 0.35, 0.72, 0.62), 0.08);
            f.add(limb(&[p, p + d * ln * 0.6, p + d * ln + v(0.0, 0.0, 0.35)], &[0.55, 0.45, cfg.pick(0.31, 0.53)], 4), 0.05);
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    for s in [-1.0, 1.0] {
        let (sh, e, h) = (SH[s], EL[s], HAND[s]);
        let wr = e + (h - e) * 0.8;
        let out = v(s, -0.2, 0.1).unit();
        f.add(Cone(sh, e, 1.15, 1.0), 0.2);
        let mail = move |_q: f64, g: f64, w: f64| {
            let p = cfg.pick(0.62, 0.95);
            cfg.pick(0.13, 0.08) * (2.0 * PI * w / p).cos() * ((7.5 / p).round_ties_even() * g + PI * (w / p).floor()).cos()
        };
        f.add(shell(sh, e, out, &[[0.2, 1.2, 1.2, 1.2], [1.0, 1.05, 1.05, 1.05]], mail, [0.0, 0.28], 0.12), 0.05);
        f.add(
            shell(
                sh,
                e,
                out,
                &[[0.5, 1.3, 1.3, 1.3], [0.8, 1.16, 1.16, 1.16]],
                |q: f64, _g: f64, _w: f64| rim(q, 0.55, 0.05, 0.16) + rim(q, 0.76, 0.05, 0.16),
                [0.15, 0.28],
                0.12,
            ),
            0.04,
        );
        // couter: a pointed cup at the elbow with a shell-shaped wing over the inner bend
        let bk = ((e - sh).unit() - (h - e).unit()).unit();
        f.add(dome(e + bk * 0.1, bk, v(0.0, 0.0, 1.0), v(1.3, 1.3, 1.35), 1.0, 0.18, 0.85, 1.75, 0.12), 0.06);
        f.add(Cone(e + bk * 1.0, e + bk * 2.1, 0.55, cfg.pick(0.31, 0.53)), 0.15);
        // vambrace, then the flared cuff of the gauntlet
        let va = move |q: f64, g: f64, _w: f64| rim(q, 0.3, 0.05, 0.18) - cfg.pick(0.1, 0.05) * (1.0 - (2.5 * g).sin().abs());
        f.add(
            shell(e, wr, out, &[[0.1, 1.0, 1.0, 1.0], [0.4, 1.08, 1.08, 1.05], [1.0, 0.75, 0.75, 0.75]], va, [0.2, 0.28], 0.12),
            0.06,
        );
        let cuff = move |q: f64, g: f64, _w: f64| {
            rim(q, 0.54, 0.06, 0.14) - cfg.pick(0.12, 0.06) * (1.0 - (4.0 * g).sin().abs()) * smoothstep(1.0, 0.8, q)
        };
        f.add(
            shell(
                e,
                wr,
                out,
                &[[0.48, 1.38, 1.38, 1.3], [0.75, 1.0, 1.0, 0.98], [1.0, 0.82, 0.82, 0.82]],
                cuff,
                [0.12, 0.28],
                0.3,
            ),
            0.04,
        );
    }
}

/// Armoured finger: lapped plates, one over each bone.
fn finger(pp: &[V3], r: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    for i in 0..pp.len() - 1 {
        ops.push(add(Cone(pp[i], pp[i + 1], r * 1.08, r * 0.92), 0.03));
        ops.push(add(Sphere(pp[i], r * 1.17), 0.04));
    }
    ops
}

fn sword(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let h = HAND[-1.0];
    let w = (h - TIP).unit(); // up the sword
    let ll = (h - TIP).len();
    let e = (v(1.0, -0.25, 0.0) - w * v(1.0, -0.25, 0.0).dot(w)).unit(); // broad direction
    let n = w.cross(e);
    let rr = M3([e, n, w]);
    let g0 = ll - 1.75; // guard
    let pp = |u: f64, vv: f64, q: f64| TIP + rr * v(u, vv, q);
    let mut rng = Rng::new(8);
    let nick = [-1.0, 1.0, -1.0, 1.0, 1.0]
        .into_iter()
        .map(|s| v(s, rng.uniform(2.2, g0 - 2.5), rng.uniform(0.18, 0.32)))
        .collect::<Vec<_>>();
    let blade = move |p: V3| {
        let V3([u, vv, q]) = rr.inv(p - TIP);
        let au = u.abs();
        let ww = interp(q, &[0.0, 1.6, 2.6, g0 - 1.2, g0], &[0.25, 0.92, 1.02, 1.2, 1.2]);
        let tt = interp(q, &[0.0, 1.6, g0], &cfg.choose([0.45, 0.6, 0.66], [0.6, 0.72, 0.76]));
        let th = tt * (1.0 - 0.48 * ((au / ww - 0.35) / 0.65).clamp(0.0, 1.2));
        let ful = cfg.pick(0.2, 0.14) * smoothstep(0.4, 0.3, au) * smoothstep(3.6, 4.2, q);
        let mut d = smax((vv.abs() - th + ful) * 0.9, (au - ww) * 0.95, 0.1);
        for V3([s, z0, r]) in nick.iter().copied() {
            d = d.max(r * 1.3 - (u - s * (ww + 0.35 * r)).hypot((q - z0) * 0.8));
        }
        d.max(q - g0)
    };
    let (lo, hi) = (TIP.min(pp(0.0, 0.0, g0)) - V3::splat(1.5), TIP.max(pp(0.0, 0.0, g0)) + V3::splat(1.5));
    f.add(Func(blade, lo, hi), 0.02);
    // runes, raised in the fuller
    if !cfg.fdm {
        let marks: [&[[f64; 4]]; 5] = [
            &[[-0.3, -0.45, -0.3, 0.45], [-0.3, 0.45, 0.3, 0.1]],
            &[[0.0, -0.45, 0.0, 0.45], [0.0, 0.1, 0.3, 0.45], [0.0, 0.1, -0.3, 0.45]],
            &[[-0.3, -0.45, 0.3, 0.45], [-0.3, 0.45, 0.3, -0.45]],
            &[[0.3, -0.45, 0.3, 0.45], [0.3, 0.0, -0.3, -0.4]],
            &[[-0.3, 0.0, 0.0, 0.45], [0.3, 0.0, 0.0, 0.45], [0.0, 0.45, 0.0, -0.45]],
        ];
        for (i, m) in marks.into_iter().enumerate() {
            let z0 = 4.9 + 1.32 * i as f64;
            for s in [-1.0, 1.0] {
                for &[x0, a0, x1, a1] in m {
                    f.sub(Cone(pp(x0 * 0.9, s * 0.55, z0 + a0), pp(x1 * 0.9, s * 0.55, z0 + a1), 0.13, 0.13), 0.02);
                }
            }
        }
    }
    // guard: arms drooping toward the blade, ending in claws; a boss in the middle
    let r = cfg.pick(0.42, 0.55);
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[pp(0.0, 0.0, g0), pp(s * 1.3, 0.0, g0 + 0.1), pp(s * 2.3, 0.0, g0 - 0.25), pp(s * 2.9, 0.0, g0 - 1.05)],
                &[0.55, r, r, cfg.pick(0.31, 0.53)],
                6,
            ),
            0.08,
        );
        f.add(Sphere(pp(s * 2.3, 0.0, g0 - 0.2), cfg.pick(0.56, 0.66)), 0.08);
    }
    f.add(Ellipsoid(pp(0.0, 0.0, g0 - 0.1), v(0.8, 0.75, 0.8), rr), 0.1);
    // grip with turns of wire, spiked wheel pommel
    let top = g0 + 4.3;
    f.add(
        shell(
            pp(0.0, 0.0, g0),
            pp(0.0, 0.0, top),
            n,
            &[[0.0, 0.45, 0.45, 0.45], [0.5, 0.52, 0.52, 0.52], [1.0, 0.45, 0.45, 0.45]],
            move |_q: f64, g: f64, w: f64| cfg.pick(0.07, 0.04) * (2.0 * PI * w / 0.6 + g).cos(),
            [0.0, 0.28],
            0.12,
        ),
        0.03,
    );
    f.add(Ellipsoid(pp(0.0, 0.0, top + 0.35), v(0.85, 0.7, 0.72), rr), 0.06);
    f.add(Cone(pp(0.0, 0.0, top + 0.6), pp(0.0, 0.0, top + 1.7), 0.5, cfg.pick(0.31, 0.53)), 0.1);
    // right gauntlet: knuckles outward and forward, fingers wrapped round the grip
    let fo = (h - EL[-1.0]).unit();
    let bk = (v(-1.0, -0.25, 0.1) - w * v(-1.0, -0.25, 0.1).dot(w)).unit(); // back of the hand
    let ft = w.cross(bk);
    let ft = if ft.dot(fo) > 0.0 { ft } else { -ft };
    let c = h + bk * 0.35;
    f.add(Ellipsoid(c + bk * 0.45 - ft * 0.45, v(0.55, 1.05, 1.15), M3([bk, ft, w])), 0.15);
    f.add(Cone(EL[-1.0] + (h - EL[-1.0]) * 0.75, c + bk * 0.4 - ft * 0.6, 0.72, 0.7), 0.2);
    for i in 0..4 {
        let z = 0.95 - 0.6 * i as f64;
        let q = [0.35_f64, 1.3, 2.3, 3.2]
            .into_iter()
            .map(|g| h + w * z + bk * (0.85 * g.cos()) + ft * (0.92 * g.sin()))
            .collect::<Vec<_>>();
        f.apply_ops(&finger(&q, cfg.pick(0.33, 0.42)));
    }
    f.apply_ops(&finger(
        &[h + w * 0.9 - ft * 0.7 + bk * 0.3, h + w * 1.0 - ft * 0.85 - bk * 0.5, h + w * 0.6 + ft * 0.0 - bk * 1.05],
        cfg.pick(0.36, 0.52),
    ));
}

fn fire_hand(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let h = HAND[1.0];
    let fo = (h - EL[1.0]).unit();
    let up = (v(0.05, -0.1, 1.0) - fo * 0.35).unit();
    let sd = fo.cross(up).unit(); // toward the figure's right
    let fo = up.cross(sd);
    f.add(Ellipsoid(h, v(0.95, 1.05, 0.5), M3([sd, fo, up])), 0.15);
    f.add(Cone(EL[1.0] + (h - EL[1.0]) * 0.75, h - fo * 0.5, 0.74, 0.66), 0.2);
    let r = cfg.pick(0.34, 0.52);
    for (i, x) in [-0.95_f64, -0.33, 0.33, 0.95].into_iter().enumerate() {
        let b = h + sd * x * 0.85 + fo * (0.75 - 0.12 * x.abs());
        let d = (fo + sd * x * 0.45).unit();
        let ln = [0.95, 1.1, 1.05, 0.85][i];
        f.apply_ops(&finger(&[b, b + d * 0.75 * ln + up * 0.12, b + d * 1.25 * ln + up * 0.65, b + d * 1.25 * ln + up * 1.3], r));
    }
    f.apply_ops(&finger(
        &[h + sd * 0.8 - fo * 0.3, h + sd * 1.45 + fo * 0.05 + up * 0.35, h + sd * 1.55 + fo * 0.35 + up * 1.05],
        r * 1.05,
    ));
    // hellfire: a rolling globe, tongues spiralling up off it to a point
    let c = h + fo * 0.35 + up * 2.05;
    f.add(Sphere(c, 1.38), 0.12);
    f.add(Cone(h, c, 0.75, 0.9), 0.3);
    let n = cfg.choose(7, 5);
    for i in 0..n {
        let a0 = 2.0 * PI * i as f64 / n as f64;
        let top = 3.3 + 0.9 * (2.4 * i as f64).sin();
        let (mut pp, mut r) = (Vec::new(), Vec::new());
        for t in linspace(0.0, 1.0, 8) {
            let g = a0 + 2.1 * t;
            let z = -1.0 + top * t;
            let rr = 1.42 * (PI * (0.2 + 0.62 * t).min(1.0)).sin().powf(0.8) * (1.0 - 0.42 * t * t)
                + 0.35 * t.powi(4) * (i % 2) as f64;
            pp.push(c + v(rr * g.cos(), rr * g.sin(), z) + v(0.25 * t, 0.7 * t * t, 0.0));
            r.push(cfg.pick(0.31, 0.53).max(cfg.pick(0.5, 0.56) * (PI * (0.22 + 0.72 * t)).sin()));
        }
        f.add(limb(&pp, &r, 5), 0.08);
    }
}

fn head(cfg: &Cfg, f: &mut Field) -> Local {
    let cfg = *cfg;
    let ll = Local { c: HC, r: *HR, s: 1.0 };
    // skull: narrow, brow scowling, open jaw
    let mut sk = vec![
        add(ll.ell(v(0.0, 0.2, 0.1), v(1.45, 1.75, 1.6), M3::ID), 0.0),
        add(ll.ell(v(0.0, -1.15, -0.7), v(0.98, 0.8, 0.95), M3::ID), 0.35),
    ];
    for s in [-1.0, 1.0] {
        // cheekbone scowling brow
        sk.push(add(ll.ell(v(s * 1.0, -1.05, -0.42), v(0.42, 0.55, 0.28), M3::ID), 0.15));
        sk.push(add(ll.cone(v(s * 0.12, -1.62, 0.2), v(s * 1.1, -1.25, 0.52), 0.26, 0.24), 0.12));
    }
    for s in [-1.0, 1.0] {
        sk.push(sub(ll.ell(v(s * 0.55, -1.72, -0.12), v(0.42, 0.55, 0.34), rot(0.0, -s * 16.0, 0.0)), 0.05));
    }
    // jaw
    sk.push(sub(ll.cone(v(0.0, -1.98, -0.5), v(0.0, -1.98, -0.85), 0.1, 0.2), 0.05));
    sk.push(add(ll.ell(v(0.0, -1.0, -2.0), v(0.82, 0.78, 0.42), M3::ID), 0.12));
    sk.push(sub(ll.ell(v(0.0, -1.8, -1.55), v(0.62, 0.55, 0.13), M3::ID), 0.04));
    if !cfg.fdm {
        for i in 0..6 {
            let g = (i as f64 - 2.5) * 0.3;
            for (z, zz) in [(-1.18_f64, -1.48), (-1.95, -1.66)] {
                sk.push(add(
                    ll.cone(
                        v(0.88 * g.sin(), -1.05 - 0.82 * g.cos(), z),
                        v(0.88 * g.sin(), -1.08 - 0.82 * g.cos(), zz),
                        0.13,
                        0.1,
                    ),
                    0.02,
                ));
            }
        }
    }
    for s in [-1.0, 1.0] {
        // embers
        sk.push(add(ll.sphere(v(s * 0.55, -1.42, -0.12), 0.23), 0.02));
    }
    f.apply_ops(&sk);
    // helm: a bowl with comb and brow peak, open over the face, cheek pieces running down to points
    let helm = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c);
        let zz = z.clamp(-3.2, 3.0);
        let rx = interp(zz, &[-3.2, -2.2, -0.8, 0.4], &[2.25, 1.95, 1.85, 1.95]);
        let ryb = interp(zz, &[-3.2, -2.2, -0.8, 0.4], &[2.9, 2.35, 2.1, 2.25]);
        let up = (z - 0.4).max(0.0) / 1.85;
        let ry = if y < 0.0 { 1.95 } else { ryb };
        let k = ((x / rx).powi(2) + (y / ry).powi(2) + up.powi(2)).sqrt();
        let d = (k - 1.0) * 1.8;
        let d = d - 0.36 * (-(x / 0.26).powi(2)).exp() * smoothstep(0.2, 0.9, z); // comb
        let d = d + cfg.pick(0.1, 0.05) * (-((x.abs() - 0.85) / 0.12).powi(2)).exp() * smoothstep(0.9, 1.3, z);
        let saw = lap(modulo((-z - 0.9) / 0.7, 1.0));
        let d = d - 0.2 * saw * smoothstep(-0.9, -1.1, z) * smoothstep(0.1, 0.7, y); // neck lames
        let ax = 1.9 * x.abs().atan2(-y); // measured round the bowl, so that the edges are cut square to it
        // opening: Y-shaped, brow edge dipping to the nose, cheek edges closing toward the chin
        let side =
            interp(z, &[-2.6, -1.5, -0.6, 0.2, 0.7], &cfg.choose([0.64, 0.75, 1.06, 1.46, 1.44], [0.55, 0.66, 0.95, 1.4, 1.4]));
        let brow = 0.32 + 0.38 * ax;
        let op = smax(ax - side, z - brow, 0.1);
        let edge = if y < -0.2 { (-((op - 0.16).abs() / 0.17).powi(2)).exp() } else { 0.0 };
        let d = d - cfg.pick(0.17, 0.1) * edge;
        let d = d.max(-op.max(y + 0.1));
        let low = if y < -0.2 { -2.35 - cfg.pick(0.7, 0.45) * (-((ax - 1.15) / 0.55).powi(2)).exp() } else { -2.75 - 0.15 * y };
        smax(d * 0.8, low - z, 0.22)
    };
    f.add(Func(helm, ll.c - V3::splat(3.9), ll.c + V3::splat(3.9)), 0.03);
    // crown: a jewelled band with spikes, tallest at the sides
    let band = move |p: V3| {
        let V3([x, y, z]) = ll.r.inv(p - ll.c);
        let g = x.atan2(-y);
        let z0 = 0.98 + 0.12 * (2.0 * g).cos();
        let up = (z - 0.4).max(0.0) / 1.85;
        let d = (((x / 1.95).powi(2) + (y / (if y < 0.0 { 1.95 } else { 2.25 })).powi(2) + up.powi(2)).sqrt() - 1.0) * 1.8;
        smax(d - 0.36, (z - z0).abs() - 0.36, 0.1) * 0.85
    };
    f.add(Func(band, ll.c - V3::splat(2.9), ll.c + V3::splat(2.9)), 0.03);
    let n = 9;
    for i in 0..n {
        let g = 2.0 * PI * i as f64 / n as f64;
        let ln = 0.95 + 1.3 * g.sin().abs().powi(3) + (if i == 0 { 0.75 } else { 0.0 });
        let ry = if g.cos() > 0.0 { 1.95 } else { 2.25 };
        let p = v(1.98 * g.sin(), -(ry + 0.03) * g.cos(), 1.05);
        let o = v(g.sin(), -g.cos(), 0.0);
        f.add(
            limb(
                &[ll.p(p), ll.p(p + o * 0.5 + v(0.0, 0.0, ln * 0.55)), ll.p(p + o * 0.75 + v(0.0, 0.0, ln + 0.3))],
                &[cfg.pick(0.46, 0.58), cfg.pick(0.36, 0.52), cfg.pick(0.31, 0.53)],
                5,
            ),
            0.05,
        );
        if !cfg.fdm {
            f.add(Sphere(ll.p(p + o * 0.3), 0.26), 0.03);
        }
    }
    ll
}

/// A sheet y = S(u, z), u the coordinate across the cloth, blown toward +x as it falls.
fn cape(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    let (hx, hz) = (HEM.map(|q| q[0]), HEM.map(|q| q[1]));
    let ss = move |x: f64, z: f64| {
        let g = ((18.8 - z) / 18.0).clamp(0.0, 1.0);
        let u = x - 3.0 * g.powf(1.6) + 0.9 * (3.2 * g).sin();
        let half = 3.0 + 2.9 * g;
        let y = 2.35 + 4.1 * g.powf(1.25) + 0.5 * (2.8 * g + 0.4).sin();
        let y = y - cfg.pick(0.055, 0.04) * (1.0 - 0.5 * g) * u * u;
        let am = cfg.pick(0.95, 0.85) * (g * 2.2).clamp(0.12, 1.0);
        let y = y
            + am * cfg.pick(0.85, 0.62) * (1.75 * u * (3.7 / half) + 0.9 * (2.2 * g).sin() + 0.5).sin()
            + cfg.pick(0.14, 0.0) * am * (4.1 * u * 3.7 / half + 2.0 * g + 1.0).sin();
        v(y, u, half)
    };
    let fn_ = move |p: V3| {
        // nearest point (x, z) of the sheet, by projecting on its tangent plane: edges, holes and tears are then cut square to the cloth, and it keeps its thickness in the folds
        let (mut x, mut z, mut dist) = (p[0], p[2], 0.0);
        let e = 0.05;
        for _ in 0..cfg.choose(1, 3) {
            // the thicker FDM sheet needs more than the first-order step
            let y0 = ss(x, z)[0];
            let (gx, gz) = ((ss(x + e, z)[0] - y0) / e, (ss(x, z + e)[0] - y0) / e);
            let nf = 1.0 / (1.0 + gx * gx + gz * gz).sqrt();
            dist = (p[1] - y0 - gx * (p[0] - x) - gz * (p[2] - z)) * nf; // signed, positive behind
            let dl = dist.clamp(-2.5, 2.5) * nf;
            (x, z) = (p[0] + gx * dl, p[2] + gz * dl);
        }
        let V3([_, u, half]) = ss(x, z);
        let vv = u * 6.0 / half; // -6..6 across the cloth
        let t = cfg.pick(0.45, 0.68) + 0.08 * smoothstep(6.0, 16.0, z);
        let hem = interp(vv, &hx, &hz);
        let ed = ((u.abs() - half) * 0.9).max((hem - z) * 0.42);
        let slit = 0.05 + 0.12 * (8.5 - z) - (vv - 1.0 - 0.1 * z).abs(); // long tear
        let mut ed = ed.max(if z < 8.5 { slit * 0.8 } else { -9.0 });
        for [v0, z0, a, b] in
            [[-3.0, 7.2, 0.55_f64, 1.05], [3.6, 6.0, 0.5, 0.95], [-1.3, 5.4, 0.4, 0.7]].into_iter().take(cfg.choose(3, 2))
        {
            ed = ed.max((1.0 - ((vv - v0) / a).hypot((z - z0 - 0.3 * (vv - v0)) / b)) * a * 0.9);
        }
        let d = dist.abs() - t;
        // raised on the outer face: a border down each side and a black sun, the knight's old arms
        let rel = cfg.pick(0.14, 0.0) * smoothstep(0.1, 0.0, (half - 0.62 - u.abs()).abs() - 0.13);
        let (a, b) = (u - 0.1, z - 13.2);
        let (q, g) = (a.hypot(b), a.atan2(b));
        let ray = (modulo(g / (2.0 * PI) * 10.0, 1.0) - 0.5).abs() * 2.0 * PI * q / 10.0;
        let sun = ((q - 1.2).abs() - 0.19).min((ray - 0.42 * ((2.35 - q) / 1.0).clamp(0.0, 1.0)).max((1.15 - q).max(q - 2.35)));
        let rel = rel.max(cfg.pick(0.26, 0.24) * smoothstep(0.09, -0.05, sun));
        let wear = cfg.pick(0.07, 0.0) * (9.0 * u * 3.7 / half + 3.0 * (0.8 * z).sin()).sin() * smoothstep(9.5, 6.0, z);
        let d = d - (if dist > 0.0 { rel + wear } else { 0.0 });
        smax(d, ed, 0.2) * 0.9
    };
    f.add(Func(fn_, v(-7.6, 0.6, -0.4), v(10.4, 10.9, 19.0)), 0.05);
    // rolled collar of the cape across the shoulders
    f.add(
        limb(
            &[SH[-1.0] + v(0.2, 1.2, 0.8), v(-1.9, 2.3, 18.9), v(0.0, 2.5, 18.9), v(1.9, 2.3, 18.9), SH[1.0] + v(-0.2, 1.2, 0.8)],
            &[0.6, 0.72, 0.75, 0.72, 0.6],
            6,
        ),
        0.25,
    );
}

fn ground(cfg: &Cfg, f: &mut Field, seed: u64) {
    let cfg = *cfg;
    let relief = heightfield(Style::Flagstone, seed);
    let fl = move |p: V3| {
        let r = p[0].hypot(p[1]);
        p[2] - relief(p[0], p[1]) * ((11.3 - r) / 0.9).clamp(0.0, 1.0)
    };
    f.add(Func(fl, v(-12.0, -12.0, -0.7), v(12.0, 12.0, 0.8)), 0.06);
    // tomb slab, split across: the near half under the boot, the far half slipped and tilted
    let ns = Arc::new(Noise3::new(1.3, seed));
    let r1 = rot(0.0, 0.0, 14.0);
    let c1 = v(4.6, -4.6, 1.0);
    let half = v(3.3, 4.3, 1.32);
    let grain = ns.clone();
    let slab = move |p: V3| {
        let V3([u, vv, w]) = r1.inv(p - c1);
        let (su, sv) = (u.abs() - half[0], vv.abs() - half[1]);
        let d = smax(su.max(sv), w.abs() - half[2], 0.12);
        let top = smoothstep(half[2] - 0.35, half[2] - 0.1, w);
        let d = d + cfg.pick(0.13, 0.0) * (-((su.max(sv) + 0.5) / 0.12).powi(2)).exp() * top; // sunk border
        let split = vv - 2.9 - 0.45 * (2.2 * u).sin() - 0.25 * (5.0 * u).sin();
        (d + 0.05 * grain.at(p)).max(split) * 0.85
    };
    let m = V3::splat(half.len() + 0.2);
    f.add(Func(slab, c1 - m, c1 + m), 0.06);
    // cross carved on the near half
    let pp = |u: f64, vv: f64, z: f64| c1 + r1 * v(u, vv, z);
    for [a, b] in [[[1.75_f64, -3.2_f64], [1.75, 1.6]], [[0.75, -2.0], [2.6, -2.0]]] {
        f.add(
            Cuboid(
                (pp(a[0], a[1], 1.36) + pp(b[0], b[1], 1.36)) / 2.0,
                v(
                    (a[0] - b[0]).abs() / 2.0 + cfg.pick(0.36, 0.55),
                    (a[1] - b[1]).abs() / 2.0 + cfg.pick(0.36, 0.7),
                    cfg.pick(0.3, 0.22),
                ),
                0.08,
                r1,
            ),
            cfg.pick(0.03, 0.2),
        );
    }
    // headstone: gothic arch, leaning
    let r2 = rot(-9.0, 7.0, 24.0);
    let c2 = v(-7.6, 5.0, 0.0);
    let stone = move |p: V3| {
        let V3([u, vv, w]) = r2.inv(p - c2);
        let au = u.abs();
        let arch = (au + 2.1).hypot((w - 3.9).max(0.0)) - 4.1; // two arcs meeting in a point
        let d = smax(if w > 3.9 { arch } else { au - 2.0 }, vv.abs() - 0.72, 0.12);
        let fr = (if w > 1.0 { smoothstep(-0.45, -0.62, if w > 3.9 { arch } else { au - 2.0 }) } else { 0.0 })
            * smoothstep(0.5, 0.62, vv.abs());
        let d = d + cfg.pick(0.2, 0.0) * fr;
        let d = d.max(0.75 - (u - 2.0).hypot(w - 5.0)); // broken shoulder
        let ck = (u + 0.5 - 0.35 * (1.7 * w).sin() + 0.3 * (w - 3.0)).abs() - 0.1;
        let d = d + (if w > 0.8 { if w < 4.4 { 0.18 * smoothstep(0.08, 0.0, ck) } else { 0.0 } } else { 0.0 });
        (d + cfg.pick(0.05, 0.03) * ns.at(p)).max(-0.8 - w) * 0.85
    };
    f.add(Func(stone, c2 - v(3.6, 3.2, 0.7), c2 + v(3.6, 3.4, 8.2)), 0.1);
    for [a, b] in [[[0.0, 2.6], [0.0, 5.2]], [[-0.75, 4.3], [0.75, 4.3]]] {
        f.add(
            Cone(c2 + r2 * v(a[0], -0.62, a[1]), c2 + r2 * v(b[0], -0.62, b[1]), cfg.pick(0.33, 0.6), cfg.pick(0.33, 0.6)),
            0.05,
        );
    }
    // rubble
    for (x, y, r) in [
        (-4.8_f64, 3.3, 0.7),
        (-10.0, 2.6, 0.6),
        (0.2, -8.7, 0.7),
        (-0.3, -7.6, 0.5),
        (9.3, 1.6, 0.8),
        (8.2, 2.4, 0.55),
        (-9.6, -1.2, 0.6),
    ] {
        f.add(Cuboid(v(x, y, r * 0.45), v(r, r * 0.8, r * 0.7), 0.12, rot(12.0 * x, 9.0 * y, 40.0 * x)), 0.06);
    }
    // skull by the slab, and a dead hand clawing out of a broken flagstone
    f.apply_ops(
        &parts::small_skull(&cfg, v(-9.0, 0.8, 1.0), -35.0, -14.0, 0.0, 0.74, false, None)
            .into_iter()
            .map(|o| Op { k: o.k * cfg.pick(0.5, 1.0), ..o })
            .collect::<Vec<_>>(),
    );
    let b = v(-3.0, -7.6, 0.0);
    f.add(Ellipsoid(b, v(1.9, 1.7, 0.75), M3::ID), 0.3);
    for i in 0..6 {
        let g = i as f64 * 1.05 + 0.3;
        f.add(
            Cuboid(
                b + v(1.6 * g.cos(), 1.5 * g.sin(), 0.45),
                v(0.62, 0.5, 0.4),
                0.1,
                rot(25.0 * g.sin(), -25.0 * g.cos(), 57.0 * g),
            ),
            0.05,
        );
    }
    let r = cfg.pick(0.34, 0.5);
    let w0 = b + v(0.1, 0.1, 2.5);
    for s in [-1.0, 1.0] {
        f.add(Cone(b + v(s * 0.42, 0.0, 0.0), w0 + v(s * 0.3, 0.0, 0.0), r, r), 0.05);
    }
    f.add(Ellipsoid(w0 + v(0.0, -0.05, 0.1), v(0.62, 0.42, 0.42), M3::ID), 0.1); // wrist bones
    let bones = |f: &mut Field, pp: &[V3], r: f64| {
        for i in 0..pp.len() - 1 {
            f.add(Cone(pp[i], pp[i + 1], r, r), 0.03);
            f.add(Sphere(pp[i + 1], r * (if i < pp.len() - 2 { 1.18 } else { 1.0 })), 0.04);
        }
    };
    for x in [-1.0_f64, -0.36, 0.36, 1.0] {
        // hand bones fanned with gaps between them
        let p0 = w0 + v(x * 0.4, -0.05, 0.2);
        let p1 = p0 + v(x * 0.75, -0.2, 1.15 - 0.15 * x.abs());
        let p2 = p1 + v(x * 0.4, -0.35, 1.05 - 0.2 * x.abs());
        let p3 = p2 + v(x * 0.05, -0.85, 0.15);
        bones(f, &[p0, p1, p2, p3, p3 + v(0.0, -0.4, -0.7)], cfg.pick(0.31, 0.53));
    }
    let p0 = w0 + v(0.4, -0.2, 0.1);
    bones(f, &[p0, p0 + v(1.0, -0.4, 0.25), p0 + v(1.45, -1.1, 0.75), p0 + v(1.3, -1.6, 0.9)], cfg.pick(0.31, 0.53));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4013;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 27.6), cfg.vox(0.08));
    ground(cfg, &mut f, seed);
    f.add(Ellipsoid(v(0.0, 0.6, 12.0), v(2.9, 2.1, 2.4), M3::ID), 0.0);
    legs(cfg, &mut f);
    f.add(skirt(cfg), 0.05);
    f.add(fauld(cfg), 0.03);
    tassets(cfg, &mut f);
    f.add(cuirass(cfg), 0.04);
    belt(cfg, &mut f);
    rent(cfg, &mut f);
    cape(cfg, &mut f);
    arms(cfg, &mut f);
    pauldrons(cfg, &mut f);
    f.add(Cone(v(0.0, 0.2, 19.2), HC - v(0.0, -0.2, 1.4), 1.15, 1.1), 0.2);
    // gorget
    f.add(
        shell(
            v(0.0, 0.25, 19.2),
            v(0.0, 0.0, 21.0),
            v(0.0, -1.0, 0.0),
            &[[0.0, 1.75, 1.6, 1.75], [1.0, 1.35, 1.3, 1.4]],
            |_q: f64, _g: f64, w: f64| 0.18 * lap(1.0 - modulo(w / 0.6, 1.0)),
            [0.0, 0.28],
            0.12,
        ),
        0.05,
    );
    let ll = head(cfg, &mut f);
    sword(cfg, &mut f);
    fire_hand(cfg, &mut f);
    if cfg.fdm {
        f.map(|_, d| d - 0.07); // grow every surface a little, as the roster's FDM_GROW does
    }
    f.floor(-0.55);
    f.within(r_top - 0.12);
    f.fill_voids();
    let head_top = ll.p(v(0.0, 0.0, 2.3))[2];
    let m = largest(bevel_base(25.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh)));
    figure(largest(m.simplify(cfg.vox(0.004))), &[("head_top", head_top)])
}
