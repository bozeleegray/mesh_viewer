//! Death Knight Aspirant (#1118), Medium, 25 mm base: a knight in the hour of the black oath, no longer alive and not
//! yet a death knight.
use crate::bases::{Style, base_dims, bevel_base, heightfield};
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::bandit::head_at;
use crate::kits::common::{Cloud, arange, arclen, gradient};
use crate::kits::monster::undead::{ik, skull_ops};
use crate::kits::plate::{self, finger, lap, rim};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, Tube, rod, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;

// The rig. Waist; the trunk leans a little over the sword.
const O: V3 = v(0.0, 0.7, 7.9);
static RT: LazyLock<M3> = LazyLock::new(|| rot(7.0, 0.0, 0.0));
const HIP: Pair<V3> = Pair([v(-1.6, 0.9, 6.7), v(1.7, 0.5, 6.8)]);
const KNEE: Pair<V3> = Pair([v(-2.5, -0.3, 1.45), v(3.5, -4.4, 7.3)]);
const ANK: Pair<V3> = Pair([v(-2.7, 5.2, 2.0), v(3.7, -3.7, 1.35)]);
static TOE: LazyLock<V3> = LazyLock::new(|| v(0.16, -1.0, 0.0).unit());
static SH: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([-1.0, 1.0].map(|s| at(s * 3.75, 0.15, 5.1))));
/// Where the blade enters the floor.
const TIP: V3 = v(-0.7, -6.6, -0.3);
/// Up the sword.
static AX: LazyLock<V3> = LazyLock::new(|| v(0.0, 0.05, 1.0).unit());
/// Height of the guard above TIP.
const GUARD: f64 = 7.7;
static HAND: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([TIP + *AX * (GUARD + 4.25), TIP + *AX * (GUARD + 1.4)]));
static EL: LazyLock<Pair<V3>> = LazyLock::new(|| {
    Pair([ik(SH[-1.0], HAND[-1.0], 4.5, 4.7, v(-1.0, 0.25, -0.5)), ik(SH[1.0], HAND[1.0], 4.5, 4.8, v(1.0, 0.2, -0.25))])
});
static HC: LazyLock<V3> = LazyLock::new(|| at(0.05, -0.75, 9.0));
const HS: f64 = 0.9;
static RH: LazyLock<M3> = LazyLock::new(|| rot(-9.0, 0.0, 10.0));

/// Point of the trunk, from the waist.
fn at(x: f64, y: f64, z: f64) -> V3 {
    O + *RT * v(x, y, z)
}

/// Point of the head.
fn at_head(x: f64, y: f64, z: f64) -> V3 {
    *HC + *RH * (v(x, y, z) * HS)
}

fn trunk(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 0.8, 6.9), v(2.9, 2.0, 2.0), M3::ID), 0.0);
    let front = *RT * v(0.0, -1.0, 0.0);
    // mail skirt, spread over the thighs, then the fauld in three lames
    let skirt = vec![[0.0, 2.5, 1.95, 1.9], [0.45, 3.2, 2.45, 2.5], [1.0, 3.75, 2.9, 3.2]];
    let mail = |_q: f64, g: f64, w: f64| {
        let p = cfg.pick(0.62, 0.95);
        let n = (18.0 / p).round_ties_even();
        cfg.pick(0.1, 0.07) * (2.0 * PI * w / (1.6 * p)).cos() * (n * g + PI * (w / (0.8 * p)).floor()).cos()
    };
    f.add(plate::shell(v(0.0, 0.75, 8.0), v(0.0, 1.0, 3.9), v(0.0, -1.0, 0.0), &skirt, [0.0, 0.28], 0.4, mail), 0.15);
    let lames = |_q: f64, g: f64, w: f64| cfg.pick(0.23, 0.22) * lap(modulo(w / 0.98, 1.0)) + 0.12 * (-(g / 0.12).powi(2)).exp();
    f.add(
        plate::shell(
            v(0.0, 0.7, 8.3),
            v(0.0, 0.9, 5.4),
            v(0.0, -1.0, 0.0),
            &[[0.0, 2.5, 1.95, 1.85], [0.5, 3.15, 2.45, 2.4], [1.0, 3.6, 2.8, 2.95]],
            [0.0, 0.28],
            0.3,
            lames,
        ),
        0.05,
    );
    // breastplate embossed with a ribcage: ribs falling away from a raised sternum, over a plain plackart
    let hh = 6.5;
    let rows = vec![
        [0.0, 2.35, 1.85, 1.7],
        [0.16, 2.45, 2.05, 1.8],
        [0.4, 3.05, 2.65, 2.1],
        [0.6, 3.35, 2.7, 2.25],
        [0.78, 3.0, 2.25, 1.95],
        [0.9, 2.2, 1.6, 1.55],
        [1.0, 1.6, 1.3, 1.3],
    ];
    let cage = |q: f64, g: f64, w: f64| {
        let a = g.abs();
        let z = w + 1.05 * (a - 0.12).clamp(0.0, 1.4).powf(1.15); // ribs run down and outward
        let r = (modulo((z - 2.15) / 0.82, 1.0) - 0.5).abs();
        let ribs = cfg.pick(0.3, 0.2) * (1.0 - (r / 0.34).powi(2)).clamp(0.0, 1.0).sqrt();
        let zone = smoothstep(1.35, 1.2, a) * smoothstep(1.85, 2.05, w + 0.5 * a) * smoothstep(5.35, 5.2, z);
        let st = 0.34 * (-(a / 0.13).powi(4)).exp() * smoothstep(1.7, 2.1, w) * smoothstep(5.5, 5.2, w);
        let plack = 0.22 * smoothstep(0.1, -0.1, w - 1.45 - 0.55 * (-(a / 0.35).powi(2)).exp());
        let back = (if a > 1.7 { cfg.pick(0.16, 0.1) * (3.2 * g).sin().abs() } else { 0.0 }) * smoothstep(5.0, 4.4, w);
        (ribs * zone).max(st) + plack + back + rim(q, 0.83 - 0.03 * g.cos(), 0.045, 0.28)
    };
    f.add(plate::shell(at(0.0, 0.0, 0.0), at(0.0, 0.0, hh), front, &rows, [0.0, 0.28], 0.15, cage), 0.05);
    // belt with a plain ring buckle and a pouch
    f.add(
        plate::shell(
            at(0.0, 0.0, -0.35),
            at(0.0, 0.0, 0.6),
            front,
            &[[0.0, 2.85, 2.3, 2.2], [1.0, 2.8, 2.25, 2.15]],
            [0.0, 0.28],
            0.14,
            |_q: f64, g: f64, _w: f64| 0.1 * (1.0 - ((modulo(g * 8.0 / PI, 1.0) - 0.5) / 0.22).powi(2)).clamp(0.0, 1.0).sqrt(),
        ),
        0.04,
    );
    let c = at(0.0, -2.4, 0.12);
    f.add(Ring(c, front.unit(), 0.72, cfg.pick(0.3, 0.42)), 0.04);
    f.add(Cuboid(at(-2.2, -1.75, -0.75), v(0.8, 0.5, 0.85), 0.25, rot(6.0, 0.0, -42.0)), 0.08);
    f.add(Cuboid(at(-2.28, -1.85, -0.4), v(0.88, 0.55, 0.42), 0.2, rot(6.0, 0.0, -42.0)), 0.03);
    // gorget: three lapped rings
    f.add(Cone(at(0.0, 0.1, 5.6), *HC + v(0.0, 0.4, -1.2), 1.05, 1.0), 0.2);
    f.add(
        plate::shell(
            at(0.0, 0.1, 5.5),
            at(0.0, -0.15, 7.15),
            front,
            &[[0.0, 1.9, 1.7, 1.8], [1.0, 1.42, 1.35, 1.45]],
            [0.0, 0.28],
            0.12,
            |_q: f64, _g: f64, w: f64| 0.18 * lap(1.0 - modulo(w / 0.55, 1.0)),
        ),
        0.06,
    );
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let (h, k, a) = (HIP[s], KNEE[s], ANK[s]);
        let fr = if s < 0.0 { v(-0.1, -1.0, 0.1) } else { v(0.1, -0.35, 1.0) }; // outer face of the thigh
        let cu = |q: f64, g: f64, _w: f64| {
            rim(q, 0.72, 0.05, 0.24) - cfg.pick(0.12, 0.06) * (1.0 - (3.0 * g).sin().abs()) * smoothstep(0.75, 0.65, q)
        };
        f.add(
            plate::shell(
                h,
                k,
                fr,
                &[[0.0, 1.75, 1.7, 1.85], [0.35, 1.65, 1.6, 1.7], [0.7, 1.3, 1.3, 1.3], [1.0, 1.12, 1.15, 1.1]],
                [0.22, 0.28],
                0.12,
                cu,
            ),
            0.12,
        );
        // the shin of the kneeling leg faces the floor
        let sf = if s < 0.0 { v(0.0, 0.0, -1.0) } else { v(TOE[0], TOE[1], 0.0) };
        let gr = |q: f64, g: f64, _w: f64| {
            rim(q, 0.2, 0.045, 0.2) + rim(q, 0.92, 0.05, 0.2) - 0.14 * (-((g.abs() - 1.6) / 0.09).powi(2)).exp()
        };
        f.add(
            plate::shell(
                k,
                a,
                sf,
                &[
                    [0.0, 1.05, 1.05, 1.05],
                    [0.2, 1.22, 1.15, 1.35],
                    [0.42, 1.28, 1.15, 1.55],
                    [0.75, 0.98, 0.95, 1.05],
                    [1.0, 1.0, 1.0, 0.98],
                ],
                [0.3, 0.22],
                0.12,
                gr,
            ),
            0.08,
        );
        // poleyn: pointed cap, with a fluted wing on the outer side
        let ax = if s > 0.0 { ((k - h) / (k - h).len() - (a - k).unit() * 0.9).unit() } else { v(-0.12, -1.0, 0.15).unit() };
        f.add(
            plate::dome(
                k + ax * 0.2,
                ax,
                if s < 0.0 { v(0.0, 0.0, 1.0) } else { v(0.0, -0.3, 1.0) },
                v(1.4, 1.5, 1.45),
                2.0,
                0.26,
                [0.7, 1.7],
                0.1,
            ),
            0.06,
        );
        f.add(Cone(k + ax * 1.2, k + ax * 2.05, 0.6, cfg.pick(0.34, 0.54)), 0.2);
        let o = v(s, 0.0, 0.0);
        for g in [-0.8_f64, 0.0, 0.8] {
            let e = (-ax * g.cos() + ax.cross(o) * g.sin()).unit();
            let p = k + o * 1.1 - ax * 0.1;
            f.add(Cone(p, p + e * 1.4 + o * 0.35, cfg.pick(0.44, 0.54), cfg.pick(0.33, 0.53)), 0.22);
        }
    }
    // planted foot: sabaton lapped along the foot to a pointed toe
    let (a, t) = (ANK[1.0], *TOE);
    let sab = move |p: V3| {
        let (xx, yy, zz) = (p[0] - a[0], p[1] - a[1], p[2]);
        let (q, u) = (xx * t[0] + yy * t[1], xx * t[1] - yy * t[0]);
        let w = interp(q, &[-1.3, -0.6, 0.6, 1.9, 2.9, 3.9], &[0.6, 0.95, 1.0, 1.12, 0.8, 0.12]);
        let hh = interp(q, &[-1.3, -0.4, 0.8, 1.8, 2.8, 3.9], &[1.2, 1.55, 1.45, 0.98, 0.72, 0.42]);
        let hh = hh + cfg.pick(0.18, 0.14) * lap(1.0 - modulo(q / 0.62, 1.0)) * smoothstep(0.3, 0.7, q) * smoothstep(3.4, 3.1, q);
        let kk = ((u / w.max(0.1)).powi(2) + zz.max(0.0).powi(2) / hh.powi(2)).sqrt();
        smax(smax((kk - 1.0) * w.min(hh) * 0.8, -1.35 - q, 0.3), -0.35 - zz, 0.1)
    };
    f.add(Func(sab, a + v(-4.4, -4.4, -a[2] - 0.4), a + v(4.4, 3.0, -a[2] + 2.0)), 0.08);
    // trailing foot: up on its toes behind, heel in the air
    let a = ANK[-1.0];
    f.add(Ellipsoid(a + v(0.0, 0.55, 0.25), v(1.05, 0.95, 1.2), M3::ID), 0.25);
    f.add(Cone(a + v(0.0, 1.0, 0.5), a + v(-0.05, 1.35, -1.2), 0.85, 0.95), 0.2);
    f.add(Cone(a + v(-0.05, 1.2, -1.3), a + v(-0.1, -0.1, -1.55), 0.8, 0.5), 0.15);
}

/// Plate hinged to the fauld, lying along the raised thigh.
fn tasset(cfg: &Cfg, f: &mut Field) {
    let n = (KNEE[1.0] - HIP[1.0]).unit();
    let up = (UP - n * n[2]).unit();
    let sd = n.cross(up);
    for j in 0..3 {
        let c = HIP[1.0] + n * (1.35 + 0.92 * j as f64) + up * (1.72 - 0.06 * j as f64);
        let rr = M3([sd, up, n]) * rot(-7.0, 0.0, 0.0);
        let plate = move |p: V3| {
            let [u, vv, q] = rr.inv(p - c).0;
            let bow = vv + 0.17 * u * u - 0.2 * (-(u / 0.3).powi(2)).exp();
            let d = smax(
                bow.abs() * 0.93 - cfg.pick(0.42, 0.56),
                smax(u.abs() - 1.6 + 0.06 * j as f64, q.abs() - 0.62 + (if j == 2 { 0.2 * u * u } else { 0.0 }), 0.25),
                0.12,
            );
            (d * 0.85).min(((u.abs() - 1.1).hypot(q - 0.05) - 0.32).max(bow - 0.58))
        };
        f.add(Func(plate, c - V3::splat(2.3), c + V3::splat(2.3)), 0.05);
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let (sh, e, h) = (SH[s], EL[s], HAND[s]);
        let wr = e + (h - e) * 0.78;
        let out = v(s, -0.2, 0.3).unit();
        f.add(Cone(sh, e, 1.15, 1.0), 0.2);
        let mail = |_q: f64, g: f64, w: f64| {
            let p = cfg.pick(0.62, 0.95);
            cfg.pick(0.09, 0.07) * (2.0 * PI * w / p).cos() * ((7.5 / p).round_ties_even() * g + PI * (w / p).floor()).cos()
        };
        f.add(plate::shell(sh, e, out, &[[0.2, 1.2, 1.2, 1.2], [1.0, 1.05, 1.05, 1.05]], [0.0, 0.28], 0.12, mail), 0.05);
        f.add(
            plate::shell(
                sh,
                e,
                out,
                &[[0.5, 1.32, 1.32, 1.32], [0.8, 1.18, 1.18, 1.18]],
                [0.15, 0.28],
                0.12,
                |q: f64, _g: f64, _w: f64| rim(q, 0.55, 0.05, 0.16) + rim(q, 0.76, 0.05, 0.16),
            ),
            0.04,
        );
        let bd = ((e - sh).unit() - (h - e).unit()).unit();
        f.add(plate::dome(e + bd * 0.1, bd, v(0.0, 0.0, 1.0), v(1.3, 1.3, 1.35), 1.0, 0.18, [0.85, 1.75], 0.12), 0.06);
        f.add(Cone(e + bd * 1.0, e + bd * 1.95, 0.58, cfg.pick(0.34, 0.54)), 0.15);
        f.add(
            plate::shell(
                e,
                wr,
                out,
                &[[0.1, 1.0, 1.0, 1.0], [0.4, 1.08, 1.08, 1.05], [1.0, 0.78, 0.78, 0.78]],
                [0.2, 0.28],
                0.12,
                |q: f64, g: f64, _w: f64| rim(q, 0.3, 0.05, 0.18) - cfg.pick(0.1, 0.05) * (1.0 - (2.5 * g).sin().abs()),
            ),
            0.06,
        );
        f.add(
            plate::shell(
                e,
                wr,
                out,
                &[[0.5, 1.36, 1.36, 1.3], [0.76, 1.0, 1.0, 0.98], [1.0, 0.84, 0.84, 0.84]],
                [0.12, 0.28],
                0.3,
                |q: f64, g: f64, _w: f64| {
                    rim(q, 0.56, 0.06, 0.14) - cfg.pick(0.12, 0.06) * (1.0 - (4.0 * g).sin().abs()) * smoothstep(1.0, 0.8, q)
                },
            ),
            0.04,
        );
    }
}

fn pauldrons(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let up = v(s * 0.75, -0.12, 0.8).unit();
        let c = SH[s] + v(s * 0.1, -0.05, 0.1);
        f.add(plate::dome(c, up, v(0.0, -1.0, 0.0), v(2.05, 2.2, 1.75), cfg.pick(3.0, 2.0), 0.25, [0.55, 1.95], 0.2), 0.05);
        if s < 0.0 {
            // the old rosette, still whole
            f.add(Ellipsoid(c + up * 1.75, v(0.62, 0.62, 0.42), basis(up, v(0.0, -1.0, 0.0))), 0.08);
            for g in (0..6).map(|i| f64::from(i) * PI / 3.0) {
                f.add(
                    Sphere(
                        c + up * 1.62 + basis(up, v(0.0, -1.0, 0.0)) * v(0.72 * g.cos(), 0.72 * g.sin(), 0.0),
                        cfg.pick(0.34, 0.44),
                    ),
                    0.05,
                );
            }
            continue;
        }
        // thorns of iron grown through the plate, the metal lifted round the root of each
        for [x, y, ln, r] in [
            [-0.35, 0.1, 3.1, 0.85],
            [0.6, -1.25, 1.9, 0.7],
            [0.35, 1.35, 2.2, 0.72],
            [1.5, 0.45, 1.5, 0.66],
            [1.2, -0.75, 1.0, 0.6],
        ] {
            let d = (up + v(0.6 * x, 0.65 * y, 0.05)).unit();
            let p = c + d * 1.3;
            f.add(Cone(p, p + d * ln * 0.45, r, 0.62 * r), 0.14);
            f.add(Cone(p + d * ln * 0.4, p + d * (ln + 0.3) + v(0.0, 0.0, 0.12 * ln), 0.62 * r, cfg.pick(0.3, 0.53)), 0.06);
        }
    }
}

/// The sword, and the hands on its grip.
fn sword(cfg: &Cfg, f: &mut Field) {
    let e = v(1.0, 0.0, 0.0);
    let n = AX.cross(e);
    let rr = M3([e, n, *AX]);
    let pp = |u: f64, vv: f64, q: f64| TIP + rr * v(u, vv, q);
    let blade = move |p: V3| {
        let [u, vv, q] = rr.inv(p - TIP).0;
        let au = u.abs();
        let wd = interp(q, &[0.0, GUARD], &[1.02, 1.2]);
        let th = cfg.pick(0.62, 0.76) * (1.0 - 0.48 * ((au / wd - 0.35) / 0.65).clamp(0.0, 1.2));
        let ful = cfg.pick(0.2, 0.14) * smoothstep(0.42, 0.3, au) * smoothstep(2.2, 2.7, q);
        let mut d = smax((vv.abs() - th + ful) * 0.9, (au - wd) * 0.95, 0.1);
        for (s, z0, r) in [(-1.0, 3.1, 0.28), (1.0, 4.6, 0.22), (1.0, 6.4, 0.3)] {
            // nicks
            d = d.max(r * 1.3 - (u - s * (wd + 0.35 * r)).hypot((q - z0) * 0.8));
        }
        d.max((q - GUARD).max(-0.4 - q))
    };
    f.add(Func(blade, pp(-1.5, -1.0, -0.4), pp(1.5, 1.0, GUARD) + v(0.0, 0.2, 0.1)), 0.02);
    // guard: two arms with finger-bone ends, a small skull at the crossing
    for s in [-1.0, 1.0] {
        let q = spline(&[pp(0.0, 0.0, GUARD), pp(s * 1.4, 0.0, GUARD + 0.05), pp(s * 2.6, 0.0, GUARD - 0.35)], 5);
        f.add(Tube::new(&q, &linspace(0.6, cfg.pick(0.42, 0.56), q.len()).collect::<Vec<_>>(), false), 0.08);
        f.add(Sphere(q[q.len() - 1], cfg.pick(0.56, 0.66)), 0.06);
        f.add(Sphere(pp(s * 1.45, 0.0, GUARD + 0.05), cfg.pick(0.56, 0.64)), 0.06);
    }
    let c = pp(0.0, -0.45, GUARD - 0.05);
    f.add(Ellipsoid(c + v(0.0, 0.0, 0.12), v(0.85, 0.75, 0.75), M3::ID), 0.08);
    f.add(Ellipsoid(c + v(0.0, -0.2, -0.5), v(0.52, 0.52, 0.45), M3::ID), 0.12);
    for s in [-1.0, 1.0] {
        f.sub(Sphere(c + v(s * 0.34, -0.72, 0.05), 0.24), 0.05);
    }
    let top = GUARD + 5.35;
    f.add(Cone(pp(0.0, 0.0, GUARD), pp(0.0, 0.0, top), cfg.pick(0.52, 0.56), cfg.pick(0.52, 0.56)), 0.03);
    f.add(Ring(pp(0.0, 0.0, top + 0.05), AX.unit(), 0.42, 0.32), 0.05);
    f.add(Ellipsoid(pp(0.0, 0.0, top + 0.8), v(0.95, 0.72, 0.85), rr), 0.06);
    f.add(Ring(pp(0.0, -0.55, top + 0.8), v(0.0, -1.0, 0.0).unit(), 0.45, cfg.pick(0.2, 0.3)), 0.04);
    for s in [-1.0, 1.0] {
        // gauntlets: back of the hand outward and forward, plated fingers round the grip
        let (h, el) = (HAND[s], EL[s]);
        let fo = (h - el).unit();
        let b = v(s * 1.0, -0.3, 0.0);
        let bck = (b - *AX * b.dot(*AX)).unit();
        let ft = AX.cross(bck);
        let ft = if ft.dot(fo) > 0.0 { ft } else { -ft };
        f.add(Ellipsoid(h + bck * 0.8 - ft * 0.4, v(0.58, 1.05, 1.1), M3([bck, ft, *AX])), 0.15);
        f.add(Cone(el + (h - el) * 0.74, h + bck * 0.7 - ft * 0.55, 0.78, 0.72), 0.2);
        for i in 0..4 {
            let z = 0.88 - 0.58 * i as f64;
            let q = [0.3_f64, 1.25, 2.25, 3.2]
                .into_iter()
                .map(|g| h + *AX * z + bck * (0.88 * g.cos()) + ft * (0.95 * g.sin()))
                .collect::<Vec<_>>();
            f.apply_ops(&finger(&q, cfg.pick(0.33, 0.42)));
        }
        f.apply_ops(&finger(
            &[h + *AX * 0.85 - ft * 0.7 + bck * 0.3, h + *AX * 0.95 - ft * 0.88 - bck * 0.45, h + *AX * 0.55 - bck * 1.0],
            cfg.pick(0.36, 0.5),
        ));
    }
}

/// Links along a spline, each a stretched ring turned a quarter turn from the one before.
fn chain(cfg: &Cfg, f: &mut Field, pts: &[V3], pitch: f64) {
    let qq = spline(pts, 30);
    let s = arclen(&qq);
    let n = ((s[s.len() - 1] / pitch).round_ties_even() as usize).max(2);
    let q = |x: f64| V3([0, 1, 2].map(|i| interp(x, &s, &qq.iter().map(|q| q[i]).collect::<Vec<_>>())));
    let pp: Vec<V3> = linspace(0.0, s[s.len() - 1], n + 1).map(q).collect();
    let r = cfg.pick(0.3, 0.5);
    for i in 0..n {
        let (a, b) = (pp[i], pp[i + 1]);
        let d = (b - a).unit();
        let side = d.cross(v(0.3, 0.9, 0.2)).unit();
        let side = if i % 2 == 1 { side } else { d.cross(side) };
        let (m, ln) = ((a + b) / 2.0, (b - a).len() * 0.5 + 0.12);
        let g = linspace(0.0, 2.0 * PI, 17).collect::<Vec<_>>();
        let q = g.iter().copied().map(|x| m + d * ln * x.cos() + side * cfg.pick(0.42, 0.3) * x.sin()).collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![r; 17], false), 0.03);
    }
}

fn oath(cfg: &Cfg, f: &mut Field) {
    let (e, h) = (EL[-1.0], HAND[-1.0]);
    let d = (h - e).unit();
    let w = e + (h - e) * 0.72;
    let u = d.cross(UP).unit();
    let vv = u.cross(d);
    let ring =
        linspace(0.0, 2.0 * PI, 14).map(|g| w + (u * g.cos() + vv * g.sin()) * 1.12 + d * 0.12 * g.sin()).collect::<Vec<_>>();
    chain(cfg, f, &ring, 0.95);
    let lo = w - vv * 1.12 * (if vv[2] > 0.0 { 1.0 } else { -1.0 });
    chain(cfg, f, &[lo, lo + v(-0.25, -0.1, -2.6), v(-4.6, -6.2, 3.0), v(-5.0, -7.0, 0.75), v(-5.4, -8.2, 0.55)], 1.02);
    let c = v(-5.5, -8.7, 0.35); // ring bolted to the floor
    f.add(Cuboid(c + v(0.0, 0.0, 0.0), v(0.95, 0.8, 0.45), 0.15, rot(0.0, 0.0, 25.0)), 0.05);
    f.add(Ring(c + v(0.0, 0.0, 0.75), v(0.5, -1.0, 0.2).unit(), 0.62, cfg.pick(0.32, 0.46)), 0.05);
}

/// Two souls winding up the blade from the cracked floor: a thin tail, a swelling body, a wailing face in a ragged hood.
fn souls(cfg: &Cfg, f: &mut Field) {
    let c = TIP + v(0.0, 0.0, 0.2);
    for [turn, end, top, s] in [[7.6_f64, -1.75_f64, 4.9_f64, 1.0_f64], [4.4, -0.45, 2.7, 0.9]] {
        let radii = [cfg.pick(0.36, 0.54), cfg.pick(0.42, 0.56), 0.62 * s, 0.8 * s];
        let (mut q, mut rs) = (Vec::new(), Vec::new());
        for t in linspace(0.0, 1.0, 60) {
            let (a, r) = (end - turn * (1.0 - t), 1.75 - 0.15 * t);
            q.push(c + v(r * a.cos(), 0.9 * r * a.sin(), -0.1 + top * t.powf(1.1)));
            rs.push(interp(t, &[0.0, 0.5, 0.85, 1.0], &radii));
        }
        f.add(Tube::new(&q, &rs, false), 0.12);
        for i in [14, 28, 42, 54] {
            // held to the blade
            f.add(rod(q[i], v(c[0] + (q[i][0] - c[0]).clamp(-0.7, 0.7), c[1], q[i][2]), cfg.pick(0.4, 0.55)), 0.15);
        }
        let (p, d) = (q[q.len() - 1], (q[q.len() - 1] - q[q.len() - 3]).unit());
        let out = v(end.cos(), end.sin() - 0.4, 0.12).unit();
        let rrr = basis((UP + d * 0.25).unit(), out);
        let o = p + v(0.0, 0.0, 0.45) + out * 0.25;
        let ee = |x: f64, y: f64, z: f64, r: V3| Ellipsoid(o + rrr * v(x, y, z) * s, r * s, rrr);
        f.add(ee(0.0, 0.0, 0.0, v(0.98, 0.92, 1.25)), 0.15);
        let q = spline(
            &[v(0.0, -0.1, 0.5), v(0.1, -0.6, 1.35), v(0.45, -1.3, 1.75), v(0.6, -2.0, 1.6)]
                .into_iter()
                .map(|w| o + rrr * w * s)
                .collect::<Vec<_>>(),
            5,
        );
        // hood blown back to a point
        f.add(Tube::new(&q, &linspace(0.8 * s, cfg.pick(0.31, 0.53), q.len()).collect::<Vec<_>>(), false), 0.2);
        for x in [-1.0_f64, 1.0] {
            f.sub(ee(x * 0.4, 0.92, 0.3, v(0.27, 0.42, 0.32)), 0.04);
        }
        f.sub(ee(0.0, 0.92, -0.55, v(0.27, 0.45, 0.46)), 0.04);
    }
}

/// Hair lying close to the skull on the living side and over the back of the head.
fn scalp(p: V3) -> f64 {
    let [x, y, z] = (RH.inv(p - *HC) / HS).0;
    let d = ((x / 2.08).powi(2) + ((y - 0.32) / 2.46).powi(2) + ((z - 0.2) / 2.34).powi(2)).sqrt() - 1.0;
    let line = (x - 0.45 - 0.12 * (4.0 * y).sin()).max(0.85 - 1.15 * (y + 1.45) - z); // hairline: parting, temple, nape
    smax(d * 1.9, (line * 0.7).max(-1.5 - z), 0.2) * HS
}

fn head(cfg: &Cfg, f: &mut Field) -> f64 {
    let (lo, hi) = (*HC - V3::splat(3.9), *HC + V3::splat(3.9));
    let (mut flesh, mut bone) = (Field::new(lo, hi, f.h), Field::new(lo, hi, f.h));
    let (mut body, det) = head_at(cfg, (*HC, *RH, HS), false, false, 0.95, 1.0, true);
    body.extend(det);
    flesh.apply_ops(&body);
    flesh.sub(Ellipsoid(at_head(-1.45, -1.75, -1.15), v(0.42, 0.5, 0.6) * HS, *RH), 0.3); // hollow cheek
    let (ops, _) = skull_ops(cfg, at_head(0.0, 0.08, 0.12), *RH, HS * 0.95, 0.0, false);
    bone.apply_ops(&ops);
    // the closed rows of teeth, cut apart below
    bone.add(Ellipsoid(at_head(0.0, -1.42, -1.75), v(0.92, 0.86, 0.62) * HS, *RH), 0.15);
    let arc = |g: f64, z: f64, e: f64| at_head((0.92 + e) * g.sin(), -1.42 - (0.86 + e) * g.cos(), z);
    bone.sub(
        Tube::new(&linspace(-0.2, 1.5, 9).map(|g| arc(g, -1.72, 0.0)).collect::<Vec<_>>(), &vec![cfg.pick(0.12, 0.17); 9], false),
        0.03,
    );
    for g in arange(0.12, 1.4, 0.3).filter(|_| !cfg.fdm) {
        bone.sub(rod(arc(g, -1.38, 0.02), arc(g, -2.08, 0.02), 0.085), 0.03);
    }
    bone.add(Sphere(at_head(0.8, -1.55, -0.24), 0.3 * HS), 0.03); // ember in the socket
    flesh.map(|p, d| {
        let [x, _, z] = RH.inv(p - *HC).0;
        let edge = 0.08 + 0.2 * (3.1 * z + 0.6).sin() + 0.1 * (7.3 * z).sin(); // the torn border
        smax(d, x - edge * HS, 0.12)
    });
    flesh.merge(&bone);
    let far = std::array::from_fn(|i| flesh.lo[i] + flesh.h * (flesh.n[i] - 1) as f64 - 0.4);
    f.add(Func(|p: V3| flesh.sample(p), flesh.lo + V3::splat(0.4), V3(far)), 0.08);
    // lank hair: from the hairline over the crown and down the back, thinning out on the dead side
    let mut rng = Rng::new(11);
    f.add(Func(scalp, *HC - V3::splat(2.6), *HC + V3::splat(2.6)), 0.08);
    let n = cfg.choose(15, 8);
    for (i, s) in linspace(-1.0, 0.3, n).enumerate() {
        let j = rng.uniforms(-1.0, 1.0, 4);
        let side = (-s * 1.7 - 0.4).clamp(0.0, 1.0); // 0 on the crown, 1 at the temple
        let up = 0.13 * (i % 2) as f64; // every other lock lies over its neighbours
        let q = spline(
            &[
                v(1.55 * s, -1.6 + 0.8 * side, 1.35 - 0.55 * side),
                v(1.85 * s, 0.2 + 0.2 * side, 2.1 + 0.6 * up - 0.25 * s * s - 0.9 * side),
                v(1.95 * s - up, 2.0 - 0.6 * side + up, 1.0 - 1.1 * side),
                v(1.85 * s + 0.12 * j[0] - up, 2.35 - 0.75 * side + up, -0.9 - 0.5 * side),
                v(2.1 * s + 0.3 * j[1], 2.6 - 0.9 * side + 0.25 * j[2], -2.5 - 0.5 * side - 0.5 * j[3]),
            ]
            .into_iter()
            .map(|p| at_head(p[0], p[1], p[2]))
            .collect::<Vec<_>>(),
            6,
        );
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|t| {
                        interp(
                            t,
                            &[0.0, 0.25, 0.75, 1.0],
                            &[cfg.pick(0.2, 0.5), cfg.pick(0.33, 0.55), cfg.pick(0.36, 0.56), cfg.pick(0.31, 0.54)],
                        )
                    })
                    .collect::<Vec<_>>(),
                false,
            ),
            0.04,
        );
    }
    at_head(0.0, 0.4, 2.4)[2]
}

fn cape(cfg: &Cfg, f: &mut Field) {
    // length of the cloth across its width, in tatters
    let hem = [
        [-1.0, 0.72],
        [-0.86, 0.9],
        [-0.74, 0.88],
        [-0.62, 0.64],
        [-0.55, 0.64],
        [-0.45, 0.94],
        [-0.25, 1.0],
        [-0.14, 0.8],
        [-0.06, 0.8],
        [0.04, 0.98],
        [0.24, 0.96],
        [0.36, 0.56],
        [0.42, 0.56],
        [0.5, 0.92],
        [0.68, 0.94],
        [0.78, 0.7],
        [0.84, 0.7],
        [0.92, 0.88],
        [1.0, 0.76],
    ];
    let (hx, hv) = (hem.map(|h| h[0]), hem.map(|h| h[1]));
    // the middle of the back in profile (y, z)
    let profile = [[2.0, 13.75], [3.1, 12.3], [4.2, 9.6], [5.5, 6.3], [6.9, 3.4], [8.1, 1.5], [9.3, 0.8], [10.7, 0.62]];
    let line = spline(&profile.map(|[y, z]| v(y, z, 0.0)), 30);
    let s = arclen(&line);
    let s: Vec<f64> = s.iter().map(|q| q / s[s.len() - 1]).collect();
    let dir: Vec<V3> = gradient(&line).into_iter().map(V3::unit).collect();
    let [ys, zs] = [0, 1].map(|i| line.iter().map(|q| q[i]).collect::<Vec<_>>());
    let [dy, dz] = [0, 1].map(|i| dir.iter().map(|q| q[i]).collect::<Vec<_>>());
    let mut cloth = Vec::new();
    for u in linspace(-1.0, 1.0, 150) {
        let long = interp(u, &hx, &hv);
        for w in linspace(0.0, 1.0, 230).map(|w| w * long) {
            let (y, z) = (interp(w, &s, &ys), interp(w, &s, &zs));
            let (ny, nz) = (-interp(w, &s, &dz), interp(w, &s, &dy)); // outward: back and up
            let half = 3.3 + 2.7 * w.powf(0.8);
            let x = u * half + 0.9 * (2.6 * w).sin() * w - 0.35 * (6.0 * w).sin();
            let amp = cfg.pick(0.72, 0.6) * (2.2 * w).clamp(0.1, 1.0) * (1.0 - 0.55 * smoothstep(0.7, 0.92, w));
            let fold = amp
                * ((9.0 * u + 2.2 * u * u + 1.7 * (3.2 * w).sin() + 0.6).sin()
                    + cfg.pick(0.32, 0.0) * (21.0 * u + 5.0 * w + 1.5 * (4.0 * u).sin()).sin());
            let fold = fold + 0.3 * smoothstep(0.7, 0.9, w);
            cloth.push(v(x, y + ny * fold - (0.115 - 0.05 * w) * x * x, (z + nz * fold).max(0.45)));
        }
    }
    let half = cfg.pick(0.86, 1.3) / 2.0;
    f.add(Cloud::new(cloth, half, half + 1.2), 0.06);
    let q = spline(
        &[
            SH[-1.0] + v(0.3, -0.7, 1.35),
            SH[-1.0] + v(0.7, 1.4, 0.9),
            v(-1.5, 2.15, 14.0),
            v(1.5, 2.15, 14.0),
            SH[1.0] + v(-0.7, 1.4, 0.9),
            SH[1.0] + v(-0.3, -0.7, 1.35),
        ],
        6,
    );
    f.add(Tube::new(&q, &vec![0.62; q.len()], false), 0.2); // rolled collar
    for ss in [-1.0, 1.0] {
        let dir = v(0.1 * ss, -1.0, 0.25);
        if let Some(c) = f.surface_point(at(ss * 1.9, 0.0, 4.9), dir, 6.0) {
            let c = c + dir.unit() * 0.05; // clasps
            f.add(Ellipsoid(c, v(0.62, 0.42, 0.62), M3::ID), 0.06);
        }
    }
}

fn candle(cfg: &Cfg, f: &mut Field, x: f64, y: f64, h: f64, r: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    f.add(
        plate::shell(
            v(x, y, -0.3),
            v(x, y, h),
            v(0.0, -1.0, 0.0),
            &[[0.0, r * 1.05, r * 1.05, r * 1.05], [1.0, r, r, r]],
            [0.0, 0.28],
            0.15,
            |_q: f64, _g: f64, w: f64| 0.12 * (-((w - h - 0.15) / 0.2).powi(2)).exp(),
        ),
        0.12,
    );
    f.add(Ellipsoid(v(x, y, 0.2), v(r * 1.6, r * 1.5, 0.38), M3::ID), 0.15); // wax run over the floor
    let turn = rng.uniform(0.0, 2.0);
    for g in (0..3).map(|i| f64::from(i) * 2.1 + turn) {
        let o = v(g.cos(), g.sin(), 0.0) * r;
        f.add(
            Tube::new(&[v(x, y, h - 0.2) + o * 0.9, v(x, y, h * rng.uniform(0.3, 0.7)) + o], &[0.22, cfg.pick(0.3, 0.45)], false),
            0.08,
        );
    }
    let q = vec![
        v(x, y, h - 0.1),
        v(x, y, h + 0.35),
        v(x + 0.03, y, h + 0.85),
        v(x - 0.05, y + 0.05, h + 1.35),
        v(x + 0.06, y + 0.1, h + 2.0),
    ];
    f.add(Tube::new(&q, &if !cfg.fdm { [0.32, 0.42, 0.56, 0.44, 0.3] } else { [0.55, 0.56, 0.62, 0.56, 0.52] }, false), 0.03);
}

/// The great helm he has taken off, set down beside him.
fn helm(cfg: &Cfg, f: &mut Field, c: V3, rr: M3) {
    let (ax, fr) = (rr * UP, rr * v(0.0, -1.0, 0.0));
    f.add(
        plate::shell(
            c - ax * 1.7,
            c + ax * 2.0,
            fr,
            &[
                [0.0, 1.65, 1.95, 1.8],
                [0.25, 1.75, 2.0, 1.85],
                [0.62, 1.75, 1.85, 1.85],
                [0.85, 1.35, 1.35, 1.45],
                [1.0, 0.55, 0.55, 0.6],
            ],
            [0.3, 0.18],
            0.3,
            |q: f64, _g: f64, _w: f64| rim(q, 0.045, 0.05, 0.2) + rim(q, 0.62, 0.035, 0.16),
        ),
        0.05,
    );
    let p = |x: f64, y: f64, z: f64| c + rr * v(x, y, z);
    for s in [-1.0, 1.0] {
        // sights, breaths
        f.sub(Cuboid(p(s * 0.92, -1.75, 0.2), v(0.66, 0.75, cfg.pick(0.24, 0.28)), 0.05, rr * rot(0.0, 0.0, s * 28.0)), 0.05);
        for i in 0..cfg.choose(3, 0) {
            f.sub(
                Cone(
                    p(s * (0.75 + 0.05 * i as f64), -2.3, -0.45 - 0.42 * i as f64),
                    p(s * 0.6, -1.5, -0.45 - 0.42 * i as f64),
                    0.13,
                    0.13,
                ),
                0.03,
            );
        }
    }
    f.add(Cuboid(p(0.0, -1.95, 0.0), v(0.24, 0.3, 1.6), 0.1, rr), 0.05);
    f.sub(Ellipsoid(p(0.0, 0.0, -1.95), v(0.95, 1.1, 0.6), rr), 0.15); // open at the neck
    f.add(Ellipsoid(p(0.0, 0.0, 2.0), v(0.42, 0.42, 0.6), rr), 0.1);
}

fn ground(cfg: &Cfg, f: &mut Field, seed: u64) {
    let mut ray = Rng::new(seed).uniforms(0.0, 2.0 * PI, 7);
    ray.sort_by(f64::total_cmp);
    let mut runes = Vec::new();
    if !cfg.fdm {
        let mut rng = Rng::new(3);
        for i in 0..20 {
            let g = 2.0 * PI * (i as f64 + 0.5) / 20.0;
            let (o, t) = (v(g.cos(), g.sin(), 0.0), v(-g.sin(), g.cos(), 0.0));
            for _ in 0..3 {
                let (mut a, mut b) =
                    ([0.0; 2].map(|_| rng.choice(&[-0.5, 0.0, 0.5])), [0.0; 2].map(|_| rng.choice(&[-0.55, 0.0, 0.55])));
                if a[0] == a[1] && b[0] == b[1] {
                    a = [0.0, 0.0];
                    b = [-0.55, 0.55];
                }
                runes.push((o * (9.05 + b[0]) + t * a[0], o * (9.05 + b[1]) + t * a[1]));
            }
        }
    }
    let stones = heightfield(Style::Flagstone, seed);
    let floor = |p: V3| {
        let r = p[0].hypot(p[1]);
        let mut h = stones(p[0], p[1]) + 0.12;
        for r0 in [8.0, 10.1] {
            h = h - cfg.pick(0.34, 0.28) * smoothstep(cfg.pick(0.26, 0.42), cfg.pick(0.1, 0.2), (r - r0).abs());
        }
        for &(a, b) in &runes {
            let d = b - a;
            let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / d.dot(d)).clamp(0.0, 1.0);
            h = h - 0.28 * smoothstep(0.2, 0.08, (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1]));
        }
        let (dx, dy) = (p[0] - TIP[0], p[1] - TIP[1]);
        let (q, g) = (dx.hypot(dy), dy.atan2(dx) + 0.16 * (2.3 * dx.hypot(dy)).sin());
        for a in &ray {
            // cracks running out from the blade
            let off = (modulo(g - a + PI, 2.0 * PI) - PI).abs() * q;
            h = h - 0.3 * smoothstep(cfg.pick(0.2, 0.3), 0.06, off) * smoothstep(5.2, 3.2, q);
        }
        p[2] - h.max(0.02) * ((11.4 - r) / 0.8).clamp(0.0, 1.0)
    };
    f.add(Func(floor, v(-12.0, -12.0, -0.7), v(12.0, 12.0, 1.0)), 0.05);
    for a in ray {
        // stones heaved up round the blade
        let c = TIP + v(1.75 * (a + 0.35).cos(), 1.55 * (a + 0.35).sin(), 0.55);
        f.add(Cuboid(c, v(0.75, 0.6, 0.42), 0.1, rot(24.0 * a.sin(), -24.0 * a.cos(), 50.0 * a)), 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1118;
    let (_, hh, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 21.6), cfg.vox(cfg.pick(0.082, 0.085)));
    ground(cfg, &mut f, seed);
    trunk(cfg, &mut f);
    legs(cfg, &mut f);
    tasset(cfg, &mut f);
    cape(cfg, &mut f);
    arms(cfg, &mut f);
    pauldrons(cfg, &mut f);
    let crown = head(cfg, &mut f);
    souls(cfg, &mut f);
    sword(cfg, &mut f);
    oath(cfg, &mut f);
    for (i, [x, y, h, r]) in
        [[8.7, 1.2, 3.3, 0.85], [7.6, 3.4, 2.1, 0.8], [9.6, -1.2, 1.5, 0.75], [-9.0, 2.3, 2.7, 0.85], [-7.7, 4.0, 1.6, 0.75]]
            .into_iter()
            .enumerate()
    {
        candle(cfg, &mut f, x, y, h, r, i as u64);
    }
    helm(cfg, &mut f, v(-7.3, -2.4, 1.85), rot(0.0, 0.0, 30.0) * rot(-24.0, 16.0, 0.0));
    let (ops, _) = skull_ops(cfg, v(7.7, -5.3, 1.6), rot(0.0, 0.0, 24.0) * rot(-10.0, 8.0, 0.0), cfg.pick(0.8, 0.86), 0.0, false);
    f.apply_ops(&ops);
    if cfg.fdm {
        f.map(|_, d| d - 0.06); // grow every surface a little, as the roster's FDM_GROW does
    }
    f.floor(-0.55);
    f.within(r_top - 0.12);
    f.map(|_, d| if d == 0.0 { 1e-4 } else { d });
    f.fill_voids();
    let m = largest(bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh)));
    figure(m.simplify(cfg.vox(0.004)), &[("head_top", crown)])
}
