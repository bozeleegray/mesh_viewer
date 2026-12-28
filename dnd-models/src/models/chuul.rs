//! Chuul, Large, 50 mm base: it senses magic, and it has found some. Reared up in a drowned temple, it lifts a gnome wizard to
//! its feelers by the waist, his wand still in his hand.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::boned;
use crate::kits::common::{arange, arclen};
use crate::kits::human::Pchip;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::imp::Cyl;
use crate::kits::monster::num::Cubic;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay, on};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, bounds, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

static CAR: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 3.4, 19.4), r: rot(-60.0, 0.0, 0.0), s: 1.0 });
static HD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, -2.0, 28.6), r: rot(-4.0, 0.0, -7.0), s: 1.12 });
const GRIP: V3 = v(-10.6, -12.6, 29.0);
static GN: LazyLock<Local> = LazyLock::new(|| Local { c: GRIP, r: rot(-12.0, 13.0, -8.0), s: 1.0 });
static D_CUT: LazyLock<V3> = LazyLock::new(|| v(0.1, -0.97, 0.16).unit());
const S_CUT: f64 = 1.0;
static WR_R: LazyLock<V3> = LazyLock::new(|| GRIP - *D_CUT * 10.4 * S_CUT);
const EL_R: V3 = v(-15.4, 4.6, 21.0);
static D_CR: LazyLock<V3> = LazyLock::new(|| v(0.1, -0.46, 0.88).unit());
const S_CR: f64 = 1.14;
const WR_L: V3 = v(14.8, -3.4, 21.6);
const EL_L: V3 = v(14.4, 4.2, 16.4);
const COL_A: V3 = v(-0.4, -18.4, 2.7);
const COL_B: V3 = v(17.4, -10.6, 2.9);
const COL_R: f64 = 3.0;
const LEGS: [(f64, V3, V3, V3, V3); 6] = [
    (-1.0, v(-4.9, -2.8, -2.9), v(-9.6, -7.0, 16.4), v(-10.0, -12.0, 8.6), v(-8.0, -14.6, 0.3)),
    (1.0, v(4.9, -2.8, -2.9), v(10.2, -7.4, 16.8), v(10.4, -12.4, 11.4), v(8.6, -14.8, 5.4)),
    (-1.0, v(-5.2, 1.4, -2.6), v(-13.6, -1.0, 15.0), v(-19.0, -3.4, 8.0), v(-20.6, -5.0, 0.3)),
    (1.0, v(5.2, 1.4, -2.6), v(13.6, -0.6, 13.8), v(19.2, -2.2, 8.0), v(20.8, -3.4, 0.3)),
    (-1.0, v(-4.7, 5.4, -2.0), v(-12.4, 7.4, 13.2), v(-17.6, 8.6, 7.4), v(-19.4, 8.6, 0.3)),
    (1.0, v(4.7, 5.4, -2.0), v(12.2, 7.4, 12.0), v(17.6, 7.6, 7.4), v(20.0, 6.6, 0.3)),
];
static W: LazyLock<Pchip> = LazyLock::new(|| {
    Pchip::new(vec![-10.0, -8.5, -6.0, -2.0, 2.0, 6.0, 8.6, 10.0], vec![2.6, 3.9, 5.5, 7.0, 7.3, 6.5, 5.2, 4.2])
});
static H: LazyLock<Pchip> =
    LazyLock::new(|| Pchip::new(vec![-10.0, -8.5, -5.0, 0.0, 5.0, 8.6, 10.0], vec![2.0, 3.0, 4.7, 5.5, 5.0, 3.9, 3.2]));
/// Distance function given in the frame L (scale included), over the local box lo..hi.
fn in_part(l: &Local, f: impl Fn(V3) -> f64 + Sync + Send, lo: V3, hi: V3) -> impl Prim {
    let l = *l;
    let corners = [lo[0], hi[0]]
        .into_iter()
        .flat_map(|x| [lo[1], hi[1]].map(|y| (x, y)))
        .flat_map(|(x, y)| [lo[2], hi[2]].map(|z| l.p(v(x, y, z))));
    let (a, b) = bounds(corners.map(|p| (p, p)));
    Func(move |p: V3| f(l.r.inv(p - l.c) / l.s) * l.s, a, b)
}

/// Thorn standing on the surface point p.
fn spine(cfg: &Cfg, f: &mut Field, p: V3, d: V3, h: f64, r: f64, k: f64) {
    let d = d.unit();
    f.add(Cone(p - d * 0.4, p + d * h * cfg.pick(0.88, 0.75), (r * 1.1).max(cfg.pick(0.42, 0.62)), cfg.pick(0.2, 0.48)), k);
}

fn carapace(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let n1 = Noise3::new(1.5, 5);
    f.add(CAR.ell(v(0.0, 0.2, -1.6), v(5.2, 9.0, 4.4), M3::ID), 0.0); // the animal under the shell
    let shell = move |p: V3| {
        let yc = p[1].clamp(-10.0, 10.0);
        let (w, h) = (W.at(yc), H.at(yc));
        let ax = p[0].abs();
        let d = (((p[0] / w).powi(2) + ((p[2] + 1.0).max(0.0) / (h + 1.0)).powi(2)).sqrt() - 1.0) * w.min(h) * 0.9;
        let d = d - 0.55 * (-(p[0] / 0.7).powi(2)).exp() * ((p[1] + 9.0) / 3.0).clamp(0.0, 1.0); // keel
        let g = |t: f64, q: f64| (1.0 - (t / q).powi(2)).clamp(0.0, 1.0).powi(2);
        let d = d + 0.6 * g(p[1] + 3.4 - 0.055 * p[0] * p[0], 0.75) * ((ax - 0.2) / 0.6).clamp(0.35, 1.0); // neck groove
        // gill grooves
        let d = d + 0.42 * g(ax - 2.7 - 0.02 * (p[1] - 3.0).powi(2), 0.6) * ((p[1] + 2.2) / 1.2).clamp(0.0, 1.0);
        let d = d - 0.35 * (-((ax - 1.9) / 0.9).powi(2) - ((p[1] + 6.0) / 1.7).powi(2)).exp(); // swellings behind the eyes
        let d = d - 0.3 * (-((p[1] - 7.9) / 0.5).powi(2)).exp(); // rolled hind edge
        let d = d + 0.1 * n1.at(p);
        smax(smax(d, -1.3 - p[2], 0.5), p[1].abs() - 9.0, 0.6) * 0.8
    };
    f.add(in_part(&CAR, shell, v(-8.2, -9.6, -1.8), v(8.2, 9.6, 7.2)), 0.12);
    for s in [-1.0, 1.0] {
        // rolled rim, its spines growing toward the head
        let yy = linspace(-8.2, 8.0, 12).collect::<Vec<_>>();
        f.add(
            limb(&yy.iter().copied().map(|y| CAR.p(v(s * (W.at(y) - 0.1), y, -0.9))).collect::<Vec<_>>(), &vec![0.62; 12], 5),
            0.25,
        );
        for (i, y) in linspace(-6.4, 7.2, cfg.choose(8, 6)).enumerate() {
            let p = CAR.p(v(s * (W.at(y) + 0.25), y, -0.8));
            spine(cfg, f, p, CAR.r * v(s, -0.55, 0.25), if i % 2 == 0 { 2.3 } else { 1.5 }, 0.68, 0.25);
        }
    }
    for (i, y) in linspace(-6.6, 7.4, cfg.choose(8, 6)).enumerate() {
        // thorns on the keel
        spine(
            cfg,
            f,
            on(f, CAR.p(v(0.0, y, 0.0)), CAR.r.0[2], 0.0, 9.0),
            CAR.r * v(0.0, -0.35, 1.0),
            1.5 - 0.05 * i as f64,
            0.62,
            0.25,
        );
    }
    for _ in 0..cfg.choose(90, 34) {
        // warts, larger toward the head
        let (x, y) = (rng.uniform(-1.0, 1.0), rng.uniform(-7.6, 7.4));
        if let Some(p) = f.surface_point(CAR.p(v(x * W.at(y) * 0.9, y, -0.6)), CAR.r * v(x * 0.35, 0.0, 1.0), 9.0) {
            f.add(Sphere(p, (rng.uniform(0.24, 0.5) * (1.0 - 0.03 * y)).max(cfg.pick(0.2, 0.42))), 0.08);
        }
    }
    for (cx, cy, n) in [(-4.0, 4.4, 6), (3.6, 0.6, 5), (4.6, 5.6, 4)] {
        // barnacles
        for _ in 0..cfg.choose(n, 3) {
            let (x, y) = (cx + rng.uniform(-1.3, 1.3), cy + rng.uniform(-1.3, 1.3));
            let u = CAR.r * v(x * 0.16, 0.0, 1.0).unit();
            let Some(p) = f.surface_point(CAR.p(v(x, y, 0.0)), u, 9.0) else { continue };
            let r = rng.uniform(0.6, 0.85);
            f.add(Cone(p - u * 0.2, p + u * 0.55, r * 1.15, r * 0.75), 0.06);
            f.sub(Sphere(p + u * (0.75 + r * 0.6), r * 0.62), 0.05);
        }
    }
}

/// Plates of the underside, each pair wider toward the middle legs, with a seam between them.
fn breast(f: &mut Field) {
    for [y, w] in [[-6.2, 2.4], [-3.6, 3.2], [-0.9, 3.7], [1.9, 3.7], [4.6, 3.3], [7.0, 2.7]] {
        for s in [-1.0, 1.0] {
            f.add(CAR.ell(v(s * w * 0.52, y, -5.2 + 0.03 * y * y), v(w * 0.62, 1.55, 1.25), rot(10.0, s * 14.0, -s * 10.0)), 0.1);
        }
    }
}

/// Seven rings of shell, spined at their lower corners, and a fan of five blades.
fn tail(cfg: &Cfg, f: &mut Field) {
    let pp = vec![
        CAR.p(v(0.0, 7.2, -0.6)),
        v(0.0, 11.4, 9.6),
        v(0.6, 15.0, 6.2),
        v(3.4, 17.6, 3.7),
        v(7.6, 18.4, 2.7),
        v(11.6, 17.2, 2.1),
    ];
    let u = arclen(&pp);
    let ss = Cubic::new(&u, &pp);
    f.add(limb(&pp, &[3.6, 3.1, 2.7, 2.3, 1.9, 1.5], 7), 0.4);
    let n = 7;
    for i in 0..n {
        let q = i as f64 / (n as f64 - 1.0);
        let (c, t) = (ss.at(u[u.len() - 1] * (0.1 + 0.86 * q)), ss.slope(u[u.len() - 1] * (0.1 + 0.86 * q)).unit());
        let up = (v(0.0, 0.35, 1.0) - t * v(0.0, 0.35, 1.0).dot(t)).unit();
        let sd = t.cross(up);
        let mm = M3([sd, t, up]);
        let (w, h, ll) = (5.0 - 2.4 * q, 3.7 - 1.7 * q, 2.0 - 0.6 * q);
        f.add(Ellipsoid(c, v(w, ll * 1.15, h), mm), 0.08);
        let rim = linspace(-1.9, 1.9, 13)
            .map(|a| c + t * ll * 0.62 + sd * w * 1.0 * a.sin() + up * h * 0.98 * a.cos())
            .collect::<Vec<_>>();
        f.add(limb(&rim, &vec![cfg.pick(0.42, 0.6); 13], 3), 0.12);
        spine(cfg, f, c + up * h * 0.97 + t * ll * 0.4, up + t * 0.8, 1.7 - 0.7 * q, 0.75, 0.3);
        for s in [-1.0, 1.0] {
            f.add(
                FlatCone::new(
                    c + sd * s * w * 0.8 - up * 0.4,
                    c + sd * s * (w + 1.0) - up * h * 0.75 + t * 1.3,
                    1.25,
                    cfg.pick(0.28, 0.5),
                    cfg.pick(0.8, 1.15),
                    t,
                )
                .rounded(0.25),
                0.15,
            );
        }
    }
    let (e, t) = (ss.at(u[u.len() - 1]), ss.slope(u[u.len() - 1]).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit());
    let sd = t.cross(v(0.0, 0.0, 1.0));
    for (j, a) in [-66.0_f64, -34.0, 0.0, 34.0, 66.0].into_iter().enumerate() {
        let a = a.to_radians();
        let d = t * a.cos() + sd * a.sin();
        let ll = if j == 2 { 5.0 } else { 5.4 };
        let z = if j == 2 { 1.75 } else { if [1, 3].contains(&j) { 1.35 } else { 0.95 } };
        let b = v(e[0], e[1], z + 0.35);
        let q = b + d * ll - v(0.0, 0.0, 0.55);
        f.add(FlatCone::new(b + d * 0.6, q, 0.9, 1.75, cfg.pick(0.85, 1.15), d.cross(v(0.0, 0.0, 1.0))).rounded(0.3), 0.1);
        f.add(limb(&[b + v(0.0, 0.0, 0.4), q + v(0.0, 0.0, 0.42)], &[0.42, 0.3], 3), 0.15);
        if !cfg.fdm {
            for vv in [-0.75, -0.4, 0.4, 0.75] {
                // rays
                let sv = d.cross(v(0.0, 0.0, 1.0)) * vv;
                f.sub(
                    limb(
                        &[b + d * 2.6 + sv * 1.0 + v(0.0, 0.0, 0.42), q + d * 1.6 + sv * 1.7 + v(0.0, 0.0, 0.42)],
                        &[0.08, 0.16],
                        2,
                    ),
                    0.05,
                );
            }
        }
    }
}

/// One tube of shell: waisted at a, swollen to a collar at b, a crest of n spines along `crest`.
fn joint(cfg: &Cfg, f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, _rng: &mut Rng, crest: Option<V3>, n: usize, k: f64) {
    let d = (b - a).unit();
    let m = a + (b - a) * 0.55;
    f.add(limb(&[a, m, b], &[ra, 0.5 * (ra + rb), rb], 5), k);
    f.add(Ring(b - d * rb * 0.25, d.unit(), rb * 0.92, rb * 0.36), 0.08);
    f.add(Sphere(b + d * rb * 0.35, rb * 0.92), 0.06);
    if let Some(crest) = crest {
        let c = (crest - d * crest.dot(d)).unit();
        for i in 0..n {
            let t = (i as f64 + 0.7) / (n as f64 + 0.3);
            if let Some(p) = f.surface_point(a + (b - a) * t, c, ra.max(rb) + 1.4) {
                spine(cfg, f, p, c + d * 0.5, 1.25 * rb.powf(0.5), 0.42 * rb.powf(0.5), 0.12);
            }
        }
        for s in [-1.0, 1.0] {
            // furrow either side of the crest
            let vv = (c * 0.55 + c.cross(d) * s).unit();
            let pp =
                [0.2, 0.5, 0.8].into_iter().map(|t| f.surface_point(a + (b - a) * t, vv, ra.max(rb) + 1.2)).collect::<Vec<_>>();
            if let [Some(a), Some(b), Some(c)] = pp[..] {
                f.sub(limb(&[a, b, c], &[0.1, 0.24, 0.1], 3), 0.12);
            }
        }
    }
}

fn leg(cfg: &Cfg, f: &mut Field, hip: V3, kn: V3, an: V3, tip: V3, rng: &mut Rng) {
    let r = 1.62;
    let up = v(0.0, 0.0, 1.0);
    let cx = hip + (kn - hip) * 0.2;
    f.add(limb(&[hip, cx], &[2.15, 1.75], 3), 0.3);
    f.add(Ring(cx, (kn - hip).unit(), 1.45, 0.5), 0.1);
    joint(cfg, f, cx, kn, r * 0.92, r * 1.02, rng, Some(up), cfg.choose(5, 4), 0.15);
    joint(cfg, f, kn, kn + (an - kn) * 0.42, r * 0.8, r * 0.86, rng, Some(up), cfg.choose(2, 1), 0.15);
    joint(
        cfg,
        f,
        kn + (an - kn) * 0.42,
        an,
        r * 0.74,
        r * 0.74,
        rng,
        Some(up + (an - kn).zip(v(0.1, 0.1, 0.0), |a, b| a * b)),
        cfg.choose(3, 2),
        0.15,
    );
    let out = (an - hip).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let m = an * 0.45 + tip * 0.55 + out * 0.9;
    f.add(limb(&[an, m, tip], &[r * 0.7, r * 0.56, cfg.pick(0.42, 0.62)], 7), 0.12); // the pointed last joint
    for t in cfg.choose(&[0.3, 0.55][..], &[0.4]).iter().copied() {
        if let Some(p) = f.surface_point(an + (m - an) * t * 1.6, out + up * 0.2, 2.5) {
            spine(cfg, f, p, out + up * -0.3, 0.8, 0.36, 0.12);
        }
    }
}

/// Claw from the wrist along d; the movable finger opens toward -u by `gape` degrees.
fn pincer(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, u: V3, s: f64, gape: f64, crusher: bool, rng: &mut Rng) {
    let d = d.unit();
    let u = (u - d * u.dot(d)).unit();
    let ll = Local { c: wr, r: M3([u, d.cross(u), d]), s: s };
    let fat = if crusher { 1.22 } else { 1.0 };
    f.add(ll.sphere(v(0.0, 0.0, 0.3), 1.75), 0.2);
    f.add(ll.ell(v(0.3, 0.0, 3.9), v(3.25 * fat, 2.2 * fat, 3.9), M3::ID), 0.35);
    f.add(ll.ell(v(1.5, 0.0, 5.4), v(2.0 * fat, 1.8 * fat, 2.6), M3::ID), 0.5);
    for q in [-1.0, 1.0] {
        // moulding of the palm
        f.add(
            limb(
                &[v(-1.0, q * 1.7 * fat, 2.0), v(0.4, q * 2.1 * fat, 4.4), v(1.9, q * 1.55 * fat, 6.8)]
                    .into_iter()
                    .map(|vv| ll.p(vv))
                    .collect::<Vec<_>>(),
                &[0.5 * s, 0.75 * s, 0.6 * s],
                5,
            ),
            0.45,
        );
        f.sub(
            limb(
                &[v(-1.9, q * 1.75 * fat, 3.2), v(-0.8, q * 2.1 * fat, 5.4), v(0.2, q * 1.85 * fat, 7.0)]
                    .into_iter()
                    .map(|vv| ll.p(vv))
                    .collect::<Vec<_>>(),
                &[0.15 * s, 0.32 * s, 0.2 * s],
                5,
            ),
            0.3,
        );
    }
    let tip = cfg.pick(0.42, 0.62);
    let fix = vec![v(1.7, 0.0, 6.0), v(3.35, 0.0, 8.6), v(3.4, 0.0, 11.2), v(1.5, 0.0, 14.2)];
    let mov = vec![v(-1.7, 0.0, 6.2), v(-3.5, 0.0, 8.4), v(-3.7, 0.0, 11.2), v(-1.4, 0.0, 14.4)];
    let (h, a) = (v(-1.7, 0.0, 6.2), gape.to_radians());
    let turn =
        |q: V3| h + v((q[0] - h[0]) * a.cos() - (q[2] - h[2]) * a.sin(), q[1], (q[0] - h[0]) * a.sin() + (q[2] - h[2]) * a.cos());
    let mov = mov.iter().copied().map(|q| turn(q)).collect::<Vec<_>>();
    f.add(ll.ell(h, v(1.55 * fat, 1.9 * fat, 1.45), M3::ID), 0.12); // hinge
    for q in [-1.0, 1.0] {
        f.add(ll.sphere(h + v(0.0, q * 1.75 * fat, 0.0), 0.62), 0.1);
    }
    for (pp, inward, rr) in [(fix, -1.0, v(1.95, 1.6, 1.2)), (mov, 1.0, v(1.6, 1.5, 1.15))] {
        let ww = pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>();
        f.add(limb(&ww, &[rr[0] * s * fat, rr[1] * s * fat.powf(0.7), rr[2] * s, tip], 9), 0.25);
        let ss = Cubic::new(&[0.0, 1.0, 2.0, 3.0], &pp);
        let n = if crusher { cfg.choose(6, 4) } else { cfg.choose(9, 5) };
        for i in 0..n {
            let t = if crusher { 0.95 + 1.6 * i as f64 / n as f64 } else { 0.55 + 2.05 * (i as f64 + 0.3) / n as f64 };
            let (c, tg) = (ss.at(t), ss.slope(t).unit());
            let vv = (v(0.0, 1.0, 0.0).cross(tg) * -inward).unit();
            let mut w = ll.r * vv;
            if w.dot(ll.r * v(-inward * 4.0, 0.0, 0.0)) > 0.0 {
                w = -w;
            }
            let Some(p) = f.surface_point(ll.p(c), w, 3.2 * s) else { continue };
            if crusher {
                f.add(Ellipsoid(p - w * 0.25, v(0.85, 1.15, 0.72) * s * (1.1 - 0.1 * i as f64), ll.r), 0.1);
            } else {
                f.add(Cone(p - w * 0.3, p + w * cfg.pick(0.62, 0.5), cfg.pick(0.42, 0.6), cfg.pick(0.16, 0.45)), 0.06);
            }
        }
        for i in 0..cfg.choose(6, 4) {
            // knobs along the outer edge
            let t = 0.15 + 2.1 * i as f64 / cfg.pick(5.0, 3.0);
            let (c, tg) = (ss.at(t), ss.slope(t).unit());
            let mut w = ll.r * v(0.0, 1.0, 0.0).cross(tg).unit();
            if w.dot(ll.r * v(-inward * 1.0, 0.0, 0.0)) < 0.0 {
                w = -w;
            }
            if let Some(p) = f.surface_point(ll.p(c), w, 3.4 * s) {
                spine(cfg, f, p, w + ll.r * tg * 0.5, 0.95, 0.5, 0.12);
            }
        }
    }
    for _ in 0..cfg.choose(26, 12) {
        // warts on the palm
        let w = rng.uniform(0.0, 2.0 * PI);
        let vv = ll.r * v(w.cos(), w.sin(), rng.uniform(-0.5, 0.5)).unit();
        if let Some(p) = f.surface_point(ll.p(v(0.4, 0.0, rng.uniform(2.2, 6.0))), vv, 5.0 * s) {
            f.add(Sphere(p, rng.uniform(0.22, 0.42).max(cfg.pick(0.2, 0.42))), 0.08);
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for (s, el, wr) in [(-1.0, EL_R, *WR_R), (1.0, EL_L, WR_L)] {
        let sh = CAR.p(v(s * 4.6, -5.2, -2.4));
        let out = v(s * 0.7, 0.5, 0.5);
        let b = if s < 0.0 { 1.0 } else { 1.12 };
        let m = sh + (el - sh) * 0.3;
        f.add(limb(&[sh, m], &[2.4, 1.8 * b], 3), 0.4);
        f.add(Ring(m, (el - sh).unit(), 1.6 * b, 0.5), 0.1);
        joint(cfg, f, m, el, 1.4 * b, 2.15 * b, rng, Some(out), cfg.choose(4, 3), 0.15);
        let d = wr - el;
        joint(cfg, f, el, el + d * 0.8, 1.45 * b, 2.1 * b, rng, Some(out + v(0.0, 0.0, 0.3)), cfg.choose(3, 2), 0.15);
        let o = (el - (sh + wr) / 2.0).unit(); // elbow plate with three thorns
        f.add(Ellipsoid(el + o * 0.9, v(1.95 * b, 1.95 * b, 1.35), axes(o, SKEW)), 0.12);
        for i in 0..3 {
            let vv =
                (o + (axes(o, SKEW).0[0] * (2.1 * i as f64).cos() + axes(o, SKEW).0[1] * (2.1 * i as f64).sin()) * 0.7).unit();
            spine(cfg, f, on(f, el, vv, 0.0, 4.5), vv, 1.5, 0.7, 0.2);
        }
    }
    pincer(cfg, f, *WR_R, *D_CUT, v(-1.0, 0.0, 0.12), S_CUT, 0.0, false, rng);
    pincer(cfg, f, WR_L, *D_CR, v(1.0, 0.15, 0.0), S_CR, 26.0, true, rng);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &HD;
    f.add(limb(&[CAR.p(v(0.0, -5.5, 0.6)), ll.p(v(0.0, 2.2, 0.3))], &[4.7, 4.1], 3), 0.8);
    f.add(ll.ell(v(0.0, 0.3, -0.2), v(3.5, 3.0, 2.9), M3::ID), 0.5);
    f.add(ll.ell(v(0.0, 1.0, 1.5), v(4.3, 4.3, 1.9), rot(16.0, 0.0, 0.0)), 0.2); // brow shield, running back over the neck
    // beak
    f.add(
        limb(
            &[v(0.0, 3.6, 2.9), v(0.0, 0.6, 3.4), v(0.0, -2.2, 2.7), v(0.0, -4.0, 1.2), v(0.0, -4.7, -0.5)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[0.9, 1.05, 1.0, 0.8, cfg.pick(0.38, 0.6)],
            7,
        ),
        0.4,
    );
    for s in [-1.0, 1.0] {
        // horn of the shield
        f.add(
            limb(
                &[v(s * 2.8, 1.2, 1.6), v(s * 4.6, 0.6, 2.6), v(s * 5.6, -0.7, 3.9), v(s * 5.5, -2.2, 5.0)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[1.3, 1.05, 0.7, cfg.pick(0.28, 0.52)],
                7,
            ),
            0.35,
        );
        for (x, y, z, h) in [(1.7, -2.0, 2.7, 1.0), (1.9, 0.6, 3.4, 1.2), (2.1, 3.2, 3.2, 1.3), (3.9, 2.6, 2.2, 1.2)] {
            spine(cfg, f, ll.p(v(s * x, y, z)), ll.r * v(s * 0.5, -0.4, 0.8), h, 0.52, 0.2);
        }
        let e = ll.p(v(s * 2.45, -3.0, 0.35));
        f.sub(Sphere(e, 1.15), 0.25); // socket
        f.add(limb(&[ll.p(v(s * 1.8, -1.2, 0.2)), e], &[0.85, 0.7], 3), 0.1);
        f.add(Sphere(e, 0.92), 0.05);
        // heavy lid of shell, slanting down to the beak
        f.add(
            limb(
                &[
                    ll.p(v(s * 0.7, -3.4, 0.75)),
                    ll.p(v(s * 1.9, -3.75, 1.2)),
                    ll.p(v(s * 3.5, -2.7, 1.9)),
                    ll.p(v(s * 4.2, -0.8, 2.0)),
                ],
                &[0.55, 0.68, 0.7, 0.6],
                6,
            ),
            0.2,
        );
        // cheek ridge
        f.add(
            limb(
                &[ll.p(v(s * 3.7, -1.2, -0.4)), ll.p(v(s * 2.9, -2.7, -1.2)), ll.p(v(s * 1.5, -3.3, -1.1))],
                &[0.7, 0.62, 0.5],
                5,
            ),
            0.25,
        );
        for i in 0..cfg.choose(16, 7) {
            // warts over the crown and neck
            let t = i as f64 / cfg.pick(16.0, 7.0);
            if let Some(q) = f.surface_point(
                ll.p(v(0.0, 2.0 + 1.5 * t, 0.6 - 2.6 * t)),
                ll.r * v(
                    s * (2.4 * i as f64).sin().abs(),
                    0.25 + 0.6 * (2.4 * i as f64).cos().abs(),
                    0.15 + 0.5 * (5.1 * i as f64).sin(),
                ),
                8.0,
            ) {
                f.add(Sphere(q, cfg.pick(0.28, 0.44) + 0.16 * (3.7 * i as f64).sin().abs()), 0.1);
            }
        }
        // side-working jaws: upright sickles, their points meeting under the beak
        f.add(
            limb(
                &[v(s * 2.7, -1.6, -1.6), v(s * 2.6, -3.1, -2.7), v(s * 1.7, -4.1, -3.7), v(s * 0.45, -4.5, -3.9)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[1.2, 1.0, 0.7, cfg.pick(0.28, 0.5)],
                7,
            ),
            0.12,
        );
        for V3([x, y, z]) in cfg.choose(vec![v(1.75, -3.8, -3.0), v(1.1, -4.2, -3.35)], vec![v(1.5, -4.0, -3.1)]) {
            f.add(ll.cone(v(s * x, y, z), v(s * (x - 0.35), y - 0.25, z + 0.8), 0.36, cfg.pick(0.14, 0.4)), 0.06);
        }
    }
}

fn feelers(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let ank = GN.p(v(-1.5, -0.9, -7.7));
    let ax = (GN.r * v(-0.1, 0.2, -1.0)).unit();
    let mm = axes(ax, SKEW);
    let m = HD.p(v(-0.9, -1.9, -2.7));
    let wrap = linspace(0.6, 0.6 + 3.1 * PI, 14)
        .enumerate()
        .map(|(i, w)| ank + ax * (0.8 - 0.62 * i as f64 / 2.0) + (mm.0[0] * w.cos() + mm.0[1] * w.sin()) * 1.45)
        .collect::<Vec<_>>();
    let pp = [vec![m, v(-2.6, -7.8, 21.6), v(-5.4, -11.0, 18.4)], wrap].concat();
    f.add(yokai::rod(cfg, &pp, &[vec![1.05, 0.9, 0.78], linspace(0.72, 0.45, 14).collect::<Vec<_>>()].concat(), 8), 0.12);
    if !cfg.fdm {
        let (ss, _rr) = (
            Cubic::new(&(0..5).map(f64::from).collect::<Vec<_>>(), &pp[..5]),
            Pchip::new(vec![0.0, 1.0, 2.0, 3.0], vec![1.05, 0.9, 0.78, 0.72]),
        );
        for t in arange(0.5, 2.75, 0.17).collect::<Vec<_>>() {
            let (vv, tg) = (v(0.1, -1.0, 0.35), ss.slope(t).unit());
            let vv = (vv - tg * vv.dot(tg)).unit();
            let c = on(f, ss.at(t), vv, -0.05, 2.0);
            f.add(Sphere(c, 0.42), 0.04);
            f.sub(Sphere(c + vv * 0.38, 0.24), 0.03);
        }
    }
    let mut lines = vec![
        (
            v(-2.0, -2.0, -2.2),
            vec![
                v(-4.6, -7.0, 24.0),
                v(-6.0, -8.8, 20.6),
                v(-5.0, -8.6, 17.0),
                v(-6.6, -9.8, 14.2),
                v(-8.0, -11.4, 15.0),
                v(-7.4, -12.0, 16.6),
            ],
        ),
        (
            v(-0.3, -2.1, -2.9),
            vec![
                v(-1.2, -8.0, 21.8),
                v(-2.6, -8.6, 17.4),
                v(-1.4, -9.8, 13.4),
                v(-2.8, -11.4, 10.8),
                v(-4.4, -12.4, 11.6),
                v(-4.2, -12.2, 13.0),
            ],
        ),
        (
            v(0.5, -2.1, -2.9),
            vec![
                v(1.0, -8.2, 22.2),
                v(0.4, -10.0, 18.0),
                v(1.8, -10.6, 14.4),
                v(1.4, -12.6, 11.6),
                v(2.8, -14.2, 11.4),
                v(3.8, -13.6, 12.8),
            ],
        ),
        (
            v(1.2, -1.9, -2.8),
            vec![v(3.2, -7.6, 22.2), v(3.6, -8.2, 18.0), v(5.4, -9.8, 15.0), v(4.8, -11.6, 13.0), v(5.8, -12.8, 14.2)],
        ),
        (
            v(2.0, -2.0, -2.2),
            vec![v(5.2, -7.2, 24.4), v(7.4, -9.4, 22.0), v(8.0, -11.0, 18.6), v(9.8, -12.2, 18.6), v(10.0, -11.6, 20.4)],
        ),
        (
            v(1.2, -1.6, -2.8),
            vec![v(2.0, -5.4, 20.6), v(1.0, -6.8, 16.0), v(2.2, -7.2, 12.4), v(0.8, -8.4, 9.6), v(-0.6, -9.6, 10.0)],
        ),
        (
            v(-1.2, -1.6, -2.8),
            vec![v(-2.4, -5.6, 20.2), v(-3.6, -6.8, 16.0), v(-2.2, -7.4, 12.0), v(-3.6, -8.4, 9.2), v(-5.2, -9.4, 9.8)],
        ),
    ];
    if cfg.fdm {
        lines.truncate(5);
    }
    for (a, qq) in lines {
        let pp = [vec![HD.p(a)], qq].concat();
        let n = pp.len();
        let rs = linspace(cfg.pick(0.92, 1.0), cfg.pick(0.4, 0.6), n).collect::<Vec<_>>();
        f.add(yokai::rod(cfg, &pp, &rs, 8), 0.12);
        if !cfg.fdm {
            // suckers on the side turned to the viewer
            let at = (0..n).map(|i| i as f64).collect::<Vec<_>>();
            let (ss, rr) = (Cubic::new(&at, &pp), Pchip::new(at, rs));
            for t in arange(1.0, n as f64 - 1.25, 0.21).collect::<Vec<_>>() {
                let vv = v(0.25, -1.0, -0.1);
                let tg = ss.slope(t).unit();
                let vv = (vv - tg * vv.dot(tg)).unit();
                let c = ss.at(t) + vv * rr.at(t) * 0.92;
                f.add(Sphere(c, rr.at(t) * 0.46), 0.04);
                f.sub(Sphere(c + vv * rr.at(t) * 0.42, rr.at(t) * 0.26), 0.03);
            }
        }
    }
}

fn gnome(cfg: &Cfg, f: &mut Field) {
    let ll = &GN;
    let lb = |pp: &[V3], r: &[f64], n: usize| {
        limb(
            &pp.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &r.iter().copied().map(|vv| vv.max(cfg.pick(0.3, 0.5))).collect::<Vec<_>>(),
            n,
        )
    };
    f.add(lb(&[v(0.0, 0.1, -2.2), v(0.0, 0.0, 0.0), v(0.0, -0.1, 2.4), v(0.0, 0.0, 4.0)], &[2.15, 2.0, 2.2, 1.6], 6), 0.1);
    let skirt = move |p: V3| {
        // robe blown open below the belt
        let a = p[1].atan2(p[0]);
        let r = 2.1 + 0.36 * (-p[2] - 0.8).max(0.0) + 0.24 * (8.0 * a + 0.4 * p[2]).sin() * (-p[2] / 3.0).clamp(0.0, 1.0);
        let q = (p[0] * p[0] + (p[1] * 1.08).powi(2)).sqrt();
        let d = smax(q - r, (p[2] + 0.6).max(-5.3 - 0.35 * (3.0 * a + 1.0).sin() - p[2]), 0.3);
        smax(d, -(q - r + cfg.pick(0.75, 1.15)).max(p[2] + 3.9), 0.15) * 0.8
    };
    f.add(in_part(ll, skirt, v(-4.4, -4.4, -6.0), v(4.4, 4.4, 0.0)), 0.15);
    for (s, kn, an, toe) in [
        (-1.0, v(-1.7, -1.5, -5.4), v(-1.5, -0.9, -8.4), v(-1.9, -3.4, -9.4)),
        (1.0, v(1.5, -2.6, -4.9), v(2.6, -3.0, -7.6), v(3.2, -5.4, -7.6)),
    ] {
        f.add(lb(&[v(s * 1.0, 0.0, -2.6), kn, an], &[1.15, 0.95, 0.75], 6), 0.15);
        let a = an;
        f.add(lb(&[a + v(0.0, 0.0, 0.7), a + v(0.0, 0.1, -0.6)], &[1.12, 1.05], 3), 0.08); // boot top
        f.add(
            lb(
                &[a + v(0.0, 0.3, -0.7), (a + toe) / 2.0 + v(0.0, 0.0, -0.35), toe, toe + v(0.0, -0.2, 0.95)],
                &[1.0, 0.85, 0.6, 0.42],
                7,
            ),
            0.15,
        );
    }
    // arms: one shoves at the pincer, one still has the wand
    f.add(lb(&[v(1.7, 0.0, 3.4), v(3.9, -0.4, 2.9), v(4.0, -2.3, 1.2)], &[1.0, 0.95, 1.1], 6), 0.2);
    f.add(ll.sphere(v(4.0, -2.8, 0.7), 0.78), 0.08);
    for i in 0..3 {
        f.add(
            lb(
                &[v(3.6 + 0.45 * i as f64, -3.0, 0.7), v(3.5 + 0.5 * i as f64, -3.6, 0.0), v(3.4 + 0.5 * i as f64, -3.5, -0.6)],
                &[0.3, 0.29, 0.27],
                4,
            ),
            0.05,
        );
    }
    f.add(lb(&[v(-1.7, 0.0, 3.4), v(-3.9, -0.6, 3.8), v(-4.6, -1.7, 6.4)], &[1.0, 0.95, 1.2], 6), 0.2);
    f.add(ll.sphere(v(-4.75, -1.95, 7.3), 0.82), 0.08);
    let (w0, w1) = (v(-4.3, -1.5, 5.9), v(-5.6, -3.0, 11.4));
    f.add(ll.cone(w0, w1, cfg.pick(0.42, 0.58), cfg.pick(0.36, 0.55)), 0.05);
    for i in 0..3 {
        // fingers round the wand
        let c = w0 + (w1 - w0) * (0.2 + 0.085 * i as f64);
        f.add(Ring(ll.p(c), (ll.r * (w1 - w0).unit()).unit(), cfg.pick(0.5, 0.6), cfg.pick(0.27, 0.34)), 0.06);
    }
    f.add(ll.sphere(w1 + v(-0.1, -0.2, 0.7), 0.95), 0.1); // lit tip in a ring of sparks
    for i in 0..cfg.choose(6, 5) {
        let a = 2.0 * PI * i as f64 / cfg.pick(6.0, 5.0);
        let u = v(a.cos(), 0.25, a.sin()).unit();
        let b = w1 + v(-0.1, -0.2, 0.7);
        f.add(ll.cone(b + u * 0.6, b + u * 1.95, 0.45, cfg.pick(0.2, 0.48)), 0.08);
    }
    // head
    let hh = Local { c: ll.p(v(0.0, -0.5, 6.1)), r: ll.r * rot(-8.0, 0.0, 14.0), s: 1.08 };
    f.add(hh.ell(v(0.0, 0.1, 0.2), v(2.0, 1.95, 2.0), M3::ID), 0.2);
    f.add(hh.ell(v(0.0, -0.7, -0.9), v(1.55, 1.2, 1.1), M3::ID), 0.3);
    for s in [-1.0, 1.0] {
        f.sub(hh.sphere(v(s * 0.78, -1.95, 0.42), 0.55), 0.15);
        f.add(hh.sphere(v(s * 0.78, -1.5, 0.4), 0.52), 0.03);
        // brows flying up
        f.add(
            limb(
                &[v(s * 0.3, -2.05, 1.0), v(s * 0.95, -1.98, 1.42), v(s * 1.6, -1.35, 1.15)]
                    .into_iter()
                    .map(|q| hh.p(q))
                    .collect::<Vec<_>>(),
                &[0.34, 0.4, 0.28],
                5,
            ),
            0.08,
        );
        f.add(hh.ell(v(s * 1.0, -1.45, -0.35), v(0.62, 0.5, 0.5), M3::ID), 0.2);
        f.add(
            FlatCone::new(
                hh.p(v(s * 1.7, 0.0, 0.2)),
                hh.p(v(s * 3.7, 0.7, 1.1)),
                0.8,
                cfg.pick(0.25, 0.45),
                cfg.pick(0.65, 1.0),
                hh.r * v(0.0, 0.0, 1.0),
            )
            .rounded(0.2),
            0.12,
        );
        // moustache
        f.add(
            limb(
                &[v(s * 0.2, -2.05, -0.75), v(s * 1.1, -1.9, -0.8), v(s * 2.0, -1.5, -1.6), v(s * 2.5, -1.7, -2.3)]
                    .into_iter()
                    .map(|q| hh.p(q))
                    .collect::<Vec<_>>(),
                &[0.42, 0.42, 0.34, cfg.pick(0.2, 0.42)],
                6,
            ),
            0.06,
        );
    }
    f.add(hh.ell(v(0.0, -2.35, -0.05), v(0.62, 0.8, 0.58), M3::ID), 0.12); // nose
    let bb = vec![
        v(-1.7, -0.5, -0.9),
        v(-1.2, -1.2, -1.4),
        v(-0.5, -1.55, -1.8),
        v(0.5, -1.55, -1.8),
        v(1.2, -1.2, -1.4),
        v(1.7, -0.5, -0.9),
    ];
    for (_, b) in bb.iter().copied().enumerate() {
        // beard in locks
        let x = b[0];
        f.add(
            limb(
                &[hh.p(b), hh.p(v(x * 0.85 + 0.3, b[1] - 0.6, b[2] - 1.5)), hh.p(v(x * 0.45 + 0.6, -2.0, -5.0 + 0.55 * x.abs()))],
                &[0.85, 0.75, cfg.pick(0.28, 0.45)],
                6,
            ),
            0.1,
        );
    }
    f.sub(hh.ell(v(0.0, -2.1, -1.35), v(0.62, 0.75, 0.55), M3::ID), 0.08); // shouting
    // hat
    f.add(hh.ell(v(0.0, 0.35, 1.35), v(3.35, 3.2, 0.5), rot(14.0, 0.0, 0.0)), 0.1);
    f.add(
        limb(
            &[v(0.0, 0.3, 1.4), v(0.1, 0.8, 3.4), v(0.7, 1.6, 5.4), v(2.0, 2.5, 6.7), v(3.5, 2.7, 6.3)]
                .into_iter()
                .map(|q| hh.p(q))
                .collect::<Vec<_>>(),
            &[2.15, 1.65, 1.15, 0.75, cfg.pick(0.35, 0.5)],
            8,
        ),
        0.12,
    );
    f.add(Ring(hh.p(v(0.02, 0.5, 2.05)), (hh.r * v(0.05, 0.25, 1.0)).unit(), 2.0, cfg.pick(0.32, 0.5)), 0.06);
    f.add(hh.cuboid(v(0.0, -1.65, 2.6), v(0.55, 0.3, 0.5), 0.1, rot(12.0, 0.0, 0.0)), 0.05); // buckle
    f.add(Ring(ll.p(v(0.0, 0.0, -0.55)), ll.r.0[2].unit(), 2.0, cfg.pick(0.36, 0.5)), 0.06); // belt
}

/// Fluted column from a to b, its faces broken off unevenly.
fn fluted(a: V3, b: V3, r: f64, n: f64) -> impl Prim {
    let mm = axes(b - a, if (b - a).unit()[2].abs() < 0.9 { v(0.2, 0.1, 1.0) } else { v(0.3, 0.9, 0.1) });
    let hh = (b - a).len();
    let n1 = Noise3::new(2.2, 11);
    let fn_ = move |p: V3| {
        let q = v(p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let [x, y, z] = (mm.inv(q)).0;
        let w = y.atan2(x);
        let rad = (x * x + y * y).sqrt();
        let fl = (0.5 * n * w).sin().abs();
        let mut d = rad - r + 0.42 * fl.powf(1.5);
        for j in [0.36, 0.72] {
            // joints of the drums
            d = d + 0.35 * (1.0 - (z - j * hh).abs() / 0.28).clamp(0.0, 1.0);
        }
        let e = 0.9 * n1.at(p);
        smax(d, (-z + e * 0.7).max(z - hh + e), 0.12) * 0.75
    };
    let m = r + 1.0;
    Func(fn_, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

fn floor(f: &mut Field, rr: f64) {
    f.add(yokai::ground(rr, Style::Flagstone, 9393, 0.0, 1.0), 0.0);
    let tips = LEGS.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, t)| t.4).collect::<Vec<_>>();
    let n1 = Noise3::new(7.0, 21);
    let water = move |p: V3| {
        // shallow water over the lower flags, ringed round every foot
        let mut h = 0.3 + 0.0 * p[0];
        for t in tips.iter().copied() {
            let r = ((p[0] - t[0]).powi(2) + (p[1] - t[1]).powi(2)).sqrt();
            h = h + 0.26 * (2.0 * PI * (r - 0.5) / 1.55).cos() * (-(r / 4.2).powi(2)).exp();
        }
        let h = h + 0.05 * (1.1 * p[0] + 0.5 * (0.9 * p[1]).sin()).sin() * (0.8 * p[1]).cos();
        let h = h - 0.55 * ((n1.at(v(p[0], p[1], 0.0 * p[0])) - 0.22) / 0.25).clamp(0.0, 1.0);
        let q = ((rr - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - h * q) * 0.75
    };
    f.add(Func(water, v(-rr, -rr, -0.7), v(rr, rr, 1.2)), 0.08);
}

fn ruin(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    f.add(fluted(COL_A, COL_B, COL_R, 14.0), 0.1);
    f.add(fluted(v(-11.6, 16.6, 1.4), v(-11.2, 16.4, 8.6), 3.1, 14.0), 0.1);
    f.add(Cuboid(v(-11.6, 16.6, 0.7), v(4.1, 4.1, 0.8), 0.2, rot(0.0, 0.0, 32.0)), 0.05);
    f.add(Ring(v(-11.6, 16.6, 1.75), UP, 3.2, 0.55), 0.08);
    for [x, y, r, a] in [
        [-16.4, 13.0, 1.5, 20.0],
        [-6.6, 19.4, 1.7, 50.0],
        [19.6, -7.4, 1.4, 35.0],
        [-4.0, 13.4, 1.3, 10.0],
        [15.6, 1.4, 1.2, 60.0],
    ] {
        f.add(
            Cuboid(v(x, y, r * 0.35), v(r, r * 0.8, r * 0.7), 0.25, rot(rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0), a)),
            0.08,
        );
    }
    boned::skull(cfg, f, &Local { c: lay(f, -17.6, -10.6, 1.5, 9.0), r: rot(-8.0, 14.0, -52.0), s: 1.0 });
    // under the body: a drum that rolled free, the last visitor's helmet and sword, coins
    f.add(fluted(v(-3.4, 2.0, 1.5), v(1.4, 4.6, 1.7), 2.5, 14.0), 0.1);
    let c = v(3.4, -5.6, 0.0);
    f.add(Ellipsoid(c + v(0.0, 0.0, 0.7), v(2.1, 2.4, 2.0), rot(14.0, -10.0, 25.0)), 0.05);
    f.add(Ring(c + v(0.0, 0.0, 0.75), v(0.2, 0.2, 1.0).unit(), 2.25, cfg.pick(0.42, 0.55)), 0.08);
    f.add(
        limb(
            &[v(0.9, -2.2, 1.1), v(0.35, -0.9, 2.7), v(-0.3, 0.7, 2.8), v(-0.9, 2.2, 1.1)]
                .into_iter()
                .map(|q| c + q)
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.4, 0.55); 4],
            5,
        ),
        0.08,
    );
    let (a, d) = (v(-3.6, -4.2, 0.75), v(0.8, -0.62, 0.0).unit());
    let vv = d.cross(v(0.0, 0.0, 1.0));
    f.add(FlatCone::new(a, a + d * 8.6, 0.8, 0.4, cfg.pick(0.75, 1.0), vv).rounded(0.2), 0.05);
    f.add(limb(&[a - vv * 1.9, a, a + vv * 1.9], &[0.48, 0.52, 0.48], 3), 0.06);
    f.add(Cone(a, a - d * 2.2, 0.48, 0.48), 0.05);
    f.add(Sphere(a - d * 2.6, 0.75), 0.06);
    for _ in 0..cfg.choose(16, 9) {
        let (x, y) = (-8.6 + rng.normal(0.0, 1.0) * 1.7, -5.0 + rng.normal(0.0, 1.0) * 1.9);
        let up = v(rng.normal(0.0, 1.0) * 0.2, rng.normal(0.0, 1.0) * 0.2, 1.0).unit();
        f.add(Cyl::new(lay(f, x, y, -0.15, 9.0) + up * 0.21, up, 0.72, 0.21, 0.0), 0.03);
    }
    // spellbook, open on its back
    let bb = Local { c: v(-4.4, -20.2, 1.0), r: rot(16.0, 0.0, 9.0), s: 1.0 };
    f.add(Ellipsoid(bb.c + v(0.0, 0.9, -0.5), v(3.2, 1.6, 0.9), M3::ID), 0.2);
    f.add(bb.cuboid(v(0.0, 0.0, 0.0), v(3.7, 2.5, cfg.pick(0.35, 0.5)), 0.12, M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        f.add(bb.ell(v(s * 1.75, 0.0, 0.35), v(1.8, 2.6, 0.62), M3::ID), 0.03);
        f.add(bb.cuboid(v(s * 1.75, 0.0, 0.3), v(1.65, 2.25, 0.5), 0.15, M3::ID), 0.12);
        if !cfg.fdm {
            for j in 0..5 {
                f.sub(
                    limb(
                        &[
                            bb.p(v(s * 0.6, 1.5 - 0.7 * j as f64, 0.95)),
                            bb.p(v(s * (if j % 3 > 0 { 2.9 } else { 2.3 }), 1.5 - 0.7 * j as f64, 0.88)),
                        ],
                        &[0.13, 0.13],
                        2,
                    ),
                    0.04,
                );
            }
        }
    }
    f.sub(limb(&[bb.p(v(0.0, -2.4, 0.95)), bb.p(v(0.0, 2.4, 0.95))], &[0.25, 0.25], 2), 0.05);
    // weed over stone and stump
    let stumps: [&[[f64; 2]]; 2] = [
        &[[-14.4, 13.4], [-13.0, 14.8], [-11.4, 15.6], [-9.0, 15.4], [-7.0, 14.4], [-5.4, 15.6]],
        &[[-13.0, 19.6], [-12.4, 17.6], [-13.6, 15.6], [-15.6, 15.0], [-17.4, 15.4]],
    ];
    let mut weeds = Vec::new();
    for at in stumps {
        weeds.push((at, 0.0));
    }
    weeds.extend([(&[][..], 0.3), (&[][..], 0.74)]);
    for (pp, along) in weeds {
        let mut qq = Vec::new();
        if pp.is_empty() {
            // over the fallen column, from its back to the floor in front
            let side = axes(COL_B - COL_A, UP).0[2].cross(UP).unit();
            for (i, w) in linspace(-1.9, 1.75, 15).enumerate() {
                let c = COL_A + (COL_B - COL_A) * (along + 0.035 * (1.7 * i as f64).sin());
                qq.extend(f.surface_point(c, v(0.0, 0.0, w.cos()) + side * w.sin(), 4.0));
            }
        }
        for w in pp.windows(2) {
            for t in [0.0, 0.34, 0.67] {
                let [x, y] = [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * t);
                qq.push(lay(f, x, y, 0.05, 11.0));
            }
        }
        let r = cfg.pick(0.5, 0.62);
        for i in 0..qq.len() - 1 {
            let d = qq[i + 1] - qq[i];
            f.add(Cone(qq[i], qq[i + 1], r, r), 0.15);
            let vv = d.cross(v(0.0, 0.0, 1.0)).unit() * (if i % 2 == 1 { 1.0 } else { -1.0 });
            let e = if pp.is_empty() {
                qq[i] + vv * 1.4 + d * 0.5
            } else {
                let e = qq[i] + vv * 1.5 + d * 0.5;
                lay(f, e[0], e[1], 0.05, 11.0)
            };
            if (e - qq[i]).len() < 2.6 {
                f.add(Cone(qq[i], e, r * 1.1, r * 0.8), 0.2);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9393;
    let diam = 50.0;
    let (rr, _, _) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 47.0, cfg.pick(0.115, 0.13));
    floor(&mut f, rr);
    ruin(cfg, &mut f, &mut rng);
    let mut fig = yokai::new_field(cfg, diam, 47.0, cfg.pick(0.115, 0.13));
    carapace(cfg, &mut fig, &mut rng);
    breast(&mut fig);
    tail(cfg, &mut fig);
    for (_, h, kn, an, tip) in LEGS.iter().copied() {
        leg(cfg, &mut fig, CAR.p(h), kn, an, tip, &mut rng);
    }
    head(cfg, &mut fig);
    let head_top = on(&fig, HD.p(v(0.0, 0.4, 1.0)), v(0.0, 0.0, 1.0), 0.0, 9.0)[2];
    arms(cfg, &mut fig, &mut rng);
    gnome(cfg, &mut fig);
    feelers(cfg, &mut fig, &mut rng);
    f.merge(&fig);
    f.map(|_, d| d - cfg.pick(0.03, 0.07));
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.0155))?, &[("head_top", head_top)])
}
