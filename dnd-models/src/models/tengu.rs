//! Tengu, Medium, 25 mm base: the crow-headed mountain spirit (karasu-tengu) of Japanese folklore, in the dress of the
//! yamabushi, the ascetics of the mountains. It raises storms with a feather fan and humbles the proud.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::limbs;
use crate::kits::monster::num::Cells;
use crate::kits::monster::yokai::Cloth;
use crate::kits::monster::yokai::Feather;
use crate::kits::monster::yokai::finish;
use crate::kits::monster::yokai::fist;
use crate::kits::monster::yokai::maple_leaf;
use crate::kits::monster::yokai::merge;
use crate::kits::monster::yokai::rock;
use crate::kits::monster::yokai::rocky_ground;
use crate::kits::undead;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const PELVIS: V3 = v(-0.3, 1.3, 14.4);
const CHEST: V3 = v(-0.1, -0.3, 19.2);
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: CHEST, r: rot(16.0, 0.0, 10.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.1, -2.5, 24.4), r: rot(4.0, 0.0, -16.0), s: 1.12 });
const PILLAR: V3 = v(3.3, -3.2, 1.6);
/// rock under the left and the right clog
const TOP_L: f64 = 5.2;
/// rock under the left and the right clog
const TOP_R: f64 = 2.0;
const STAFF: (V3, V3) = (v(-7.0, -3.9, 0.3), v(-9.3, -2.4, 30.0));
const HAND_R: V3 = v(-8.38, -3.0, 18.12);
const HAND_L: V3 = v(5.5, -6.5, 16.0);
const FAN: V3 = v(0.549615403778952, -0.09993007341435492, 0.8294196093391457);
/// Baggy cloth over a limb: a tube of radii rs with n lengthwise folds of depth amp (a list along it). soft > 0
/// rounds the valleys.
#[allow(clippy::too_many_arguments)]
fn folded(pts: &[V3], rs: &[f64], amp: &[f64], n: f64, twist: f64, seed: f64, m: usize, soft: f64) -> impl Prim + 'static {
    let qq = undead::spline(pts, 80);
    let knots = linspace(0.0, 1.0, amp.len()).collect::<Vec<_>>();
    let am = linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &knots, amp)).collect::<Vec<_>>();
    let base = limbs::limb(pts, rs, m);
    let d0 = (qq[qq.len() - 1] - qq[0]).unit();
    let u = d0.cross(v(0.3, 1.0, 0.1)).unit();
    let vv = d0.cross(u);
    let tree = Cells::new(&qq, 0.3);
    let pad = rs.iter().copied().fold(f64::NEG_INFINITY, f64::max) + amp.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (lo, hi) = qq.iter().fold((qq[0], qq[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let fold = move |p: V3| {
        let g = base.at(p);
        let [(i, _)] = tree.nearest(p);
        let q = p - qq[i];
        let t = i as f64 / (qq.len() as f64 - 1.0);
        let a = q.dot(vv).atan2(q.dot(u)) + twist * t;
        let w = (0.5 * n * a + 0.6 * (2.0 * a + seed).sin() + 0.8 * (3.0 * t + seed).sin()).sin().hypot(soft);
        g + am[i] * (0.75 - 1.5 * w.sqrt())
    };
    Func(fold, lo - V3::splat(pad), hi + V3::splat(pad))
}

fn torso(cfg: &Cfg, f: &mut Field) {
    let t = *TORSO;
    f.add(Ellipsoid(PELVIS + v(0.0, 0.0, -0.1), v(2.35, 1.85, 1.6), M3::ID), 0.0);
    f.add(limbs::limb(&[PELVIS, PELVIS * 0.5 + CHEST * 0.5 + v(0.0, 0.35, 0.0), CHEST], &[2.05, 1.95, 2.2], 6), 0.5);
    f.add(t.ball(v(0.0, 0.1, 0.3), v(2.85, 1.95, 2.7)), 0.6);
    f.add(t.ball(v(0.0, 0.45, 2.1), v(2.9, 1.25, 1.05)), 0.6); // shoulders
    f.add(limbs::limb(&[t.p(v(0.0, 0.1, 2.2)), t.p(v(0.0, -0.5, 3.6)), HEAD.p(v(0.0, 0.5, -0.4))], &[1.45, 1.25, 1.3], 6), 0.5);
    for i in 0..cfg.choose(6, 0) {
        // wrinkles of the jacket pulled toward the sash
        let a = -1.2 + 0.48 * i as f64;
        f.sub(
            limbs::limb(
                &[
                    t.p(v(2.9 * a.sin(), -2.1 * a.cos(), 0.2)),
                    t.p(v(2.5 * (a * 0.9).sin(), -2.05 * a.cos(), -1.3)),
                    t.p(v(2.2 * (a * 0.75).sin(), -2.1 * a.cos(), -2.6)),
                ],
                &[0.08, 0.16, 0.1],
                6,
            ),
            0.12,
        );
    }
    // crossed collar, left side over right
    for s in [1.0, -1.0] {
        let pp = vec![
            t.p(v(s * 0.75, 1.35, 3.1)),
            t.p(v(s * 1.45, 0.1, 3.0)),
            t.p(v(s * 1.2, -1.5, 1.7)),
            t.p(v(s * 0.1, -2.05, 0.1)),
            t.p(v(-s * 1.25, -1.95, -1.9)),
        ];
        f.add(limbs::limb(&pp, &[0.4, 0.42, 0.44, 0.44, 0.4], 6), 0.08);
        f.add(
            limbs::limb(
                &pp[1..].iter().copied().map(|p| p + t.r * v(s * 0.45, -0.12, 0.1)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.3, 0.42); 4],
                6,
            ),
            0.05,
        );
    }
    // stole over the shoulders with its pompoms
    for s in [-1.0, 1.0] {
        let pp = vec![
            t.p(v(0.0, 2.0, -3.4)),
            t.p(v(s * 0.12, 2.15, -1.5)),
            t.p(v(s * 0.5, 1.95, 0.4)),
            t.p(v(s * 1.5, 1.7, 2.3)),
            t.p(v(s * 2.05, 0.4, 3.1)),
            t.p(v(s * 2.0, -1.4, 1.7)),
            t.p(v(s * 1.75, -1.95, 0.0)),
            t.p(v(s * 1.2, -2.15, -2.2)),
        ];
        f.add(limbs::limb(&pp, &vec![cfg.pick(0.36, 0.5); 8], 6), 0.05);
        for q in [(s * 1.98, -1.75, 1.15), (s * 1.62, -2.25, -0.75)] {
            pompom(cfg, f, t.p(v(q.0, q.1, q.2)), cfg.pick(0.78, 0.85));
        }
    }
    pompom(cfg, f, t.p(v(0.0, 2.3, -1.2)), cfg.pick(0.85, 0.95));
    for i in 0..cfg.choose(3, 0) {
        // creases down the back
        for s in [-1.0, 1.0] {
            f.sub(
                limbs::limb(
                    &[
                        t.p(v(s * (2.5 - 0.1 * i as f64), 1.0, 0.6 - 0.9 * i as f64)),
                        t.p(v(s * 1.6, 1.85, -0.6 - 0.8 * i as f64)),
                        t.p(v(s * 0.8, 2.05, -2.2 - 0.4 * i as f64)),
                    ],
                    &[0.08, 0.18, 0.1],
                    6,
                ),
                0.14,
            );
        }
    }
    // sash, knotted in front
    let r = rot(6.0, 0.0, 4.0);
    for z in [-0.38, 0.38] {
        let c = PELVIS + v(0.0, -0.05, 1.55 + z);
        let ring = linspace(0.0, 2.0 * PI, 41)
            .map(|a| c + r * v(2.3 * a.sin(), -2.02 * a.cos(), 0.07 * (4.0 * a + z).sin()))
            .collect::<Vec<_>>();
        f.add(limbs::limb(&ring, &vec![0.44; 41], 2), 0.06);
    }
}

fn pompom(cfg: &Cfg, f: &mut Field, c: V3, r: f64) {
    let n = cfg.choose(26, 0);
    f.add(Sphere(c, r * (if n != 0 { 0.86 } else { 1.0 })), 0.03);
    for i in 0..n {
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.39996;
        let q = (1.0 - z * z).sqrt();
        f.add(Sphere(c + v(q * a.cos(), q * a.sin(), z) * r * 0.82, 0.22), 0.03);
    }
}

/// Knot at the left front, and two long ends streaming back in the wind.
fn sash_ends(cfg: &Cfg, f: &mut Field) {
    let c = PELVIS + v(1.0, -2.15, 1.55);
    f.add(Ellipsoid(c, v(0.62, 0.45, 0.62), M3::ID), 0.05);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(c + v(s * 0.85, 0.05, 0.12), v(0.75, 0.36, 0.48), rot(0.0, s * 20.0, 0.0)), 0.04);
    }
    for (i, (x, dx, dz, w)) in [(-1.2, -2.6, -3.6, 0.8), (0.7, 1.4, -4.6, 0.8)].into_iter().enumerate() {
        let p0 = PELVIS + v(x, 1.75, 1.5);
        let fnfn = |u: f64, vv: f64| {
            let b = (vv - 0.5) * 2.0 * w * (0.7 + 0.5 * u);
            let y = 0.2 + 4.6 * u.powf(0.8) + 0.45 * (5.5 * u + 1.5 * i as f64).sin() * u;
            v(
                p0[0] + dx * u + b,
                p0[1] + y + 0.22 * (4.0 * b).cos(),
                p0[2] + dz * u.powf(1.1) + 0.55 * (6.5 * u + i as f64).sin() + 0.35 * b.abs() * u,
            )
        };
        f.add(Cloth::new(fnfn, cfg.pick(0.33, 0.54), 7.0), 0.12);
    }
}

/// Baggy breeches gathered under the knee, wrapped gaiter, clawed foot on a one-toothed clog.
fn leg(cfg: &Cfg, f: &mut Field, s: f64, hip: V3, kn: V3, an: V3, yaw: f64, top: f64) {
    let mid = hip * 0.5 + kn * 0.5;
    let d = (an - kn).unit();
    let g = kn + d * 1.7;
    f.add(
        folded(
            &[hip, mid + v(0.0, 0.0, -0.2), kn + v(0.0, 0.0, -0.1), g],
            &[1.75, 2.05, 2.05, 1.15],
            &[0.03, 0.26, 0.34, 0.2],
            11.0,
            0.8,
            s,
            10,
            0.0,
        ),
        0.45,
    );
    f.add(Ring(g + d * 0.05, d.unit(), cfg.pick(1.02, 1.0), cfg.pick(0.27, 0.36)), 0.06); // tie
    let e = d.cross(v(0.0, 1.0, 0.0));
    for q in [-1.0, 1.0] {
        // its bow
        f.add(
            limbs::limb(
                &[
                    g + v(0.0, -1.1, 0.0),
                    g + v(0.0, -1.35, 0.0) + e * q * 0.55 - d * 0.2,
                    g + v(0.0, -1.2, 0.0) + e * q * 0.65 + d * 0.65,
                ],
                &[0.28, cfg.pick(0.3, 0.42), cfg.pick(0.28, 0.42)],
                4,
            ),
            0.05,
        );
    }
    f.add(limbs::limb(&[g, kn * 0.35 + an * 0.65, an], &[0.98, 1.0, 0.72], 6), 0.1);
    let l = (an - g).len();
    if !cfg.fdm {
        for q in common::arange(0.75, l - 0.2, 0.62) {
            // wrapped cloth
            f.sub(
                Ring(
                    g + (an - g).unit() * q,
                    (an - g + v(0.35 * s, 0.0, 0.0) * l * 0.4).unit(),
                    1.13 - 0.26 * (q / l).powi(2),
                    0.1,
                ),
                0.08,
            );
        }
    }
    // clog
    let r = yaw.to_radians();
    let ff = Local { c: v(an[0] + 0.75 * r.sin(), an[1] - 0.75 * r.cos(), top), r: rot(0.0, 0.0, yaw), s: 1.0 };
    f.add(ff.cuboid(v(0.0, -0.1, 1.72), v(1.12, 2.15, cfg.pick(0.36, 0.5)), 0.2, M3::ID), 0.0);
    f.add(ff.cuboid(v(0.0, 0.1, 0.6), v(1.02, cfg.pick(0.42, 0.62), 1.15), 0.1, M3::ID), 0.12);
    // foot: three toes over the front edge and a spur behind
    f.add(limbs::limb(&[an, ff.p(v(0.0, 0.35, 2.75)), ff.p(v(0.0, -0.1, 2.45))], &[0.72, 0.72, 0.62], 4), 0.15);
    for (a, ln) in [(-0.62, 1.95), (0.0, 2.2), (0.62, 1.95)] {
        let p = vec![
            ff.p(v(0.0, 0.0, 2.45)),
            ff.p(v(a * 0.8, -ln * 0.55, 2.6)),
            ff.p(v(a * 1.15, -ln, 2.3)),
            ff.p(v(a * 1.2, -ln - 0.42, 1.75)),
        ];
        f.add(limbs::limb(&p, &[0.5, cfg.pick(0.42, 0.5), cfg.pick(0.38, 0.5), cfg.pick(0.27, 0.46)], 5), 0.05);
        f.add(Sphere(ff.p(v(a * 0.9, -ln * 0.62, 2.62)), cfg.pick(0.45, 0.5)), 0.05);
    }
    f.add(
        limbs::limb(
            &[ff.p(v(0.0, 0.3, 2.5)), ff.p(v(0.0, 1.35, 2.4)), ff.p(v(0.0, 1.95, 1.95))],
            &[0.5, 0.42, cfg.pick(0.3, 0.48)],
            4,
        ),
        0.06,
    );
    f.add(
        limbs::limb(
            &[ff.p(v(-0.95, 0.35, 2.05)), ff.p(v(-0.5, -0.1, 2.85)), ff.p(v(0.0, -1.0, 2.75))],
            &vec![cfg.pick(0.26, 0.4); 3],
            4,
        ),
        0.04,
    ); // thong
    f.add(
        limbs::limb(
            &[ff.p(v(0.95, 0.35, 2.05)), ff.p(v(0.5, -0.1, 2.85)), ff.p(v(0.0, -1.0, 2.75))],
            &vec![cfg.pick(0.26, 0.4); 3],
            4,
        ),
        0.04,
    );
}

/// Arm in a wide sleeve whose bag hangs from the forearm and streams with the wind (blow).
fn arm(cfg: &Cfg, f: &mut Field, s: f64, sh: V3, el: V3, hd: V3, blow: V3) {
    let d = (hd - el).unit();
    let wr = hd - d * 1.15;
    let cuff = hd - d * 1.75;
    f.add(folded(&[sh, sh * 0.5 + el * 0.5, el], &[1.45, 1.4, 1.35], &[0.05, 0.16, 0.2], 7.0, 1.0, s + 2.0, 8, 0.0), 0.5);
    f.add(folded(&[el, el * 0.5 + cuff * 0.5, cuff], &[1.35, 1.35, 1.3], &[0.2, 0.14, 0.06], 7.0, -0.8, s, 8, 0.0), 0.3);
    f.add(limbs::limb(&[el, wr, hd - d * 0.4], &[0.7, cfg.pick(0.55, 0.62), 0.6], 6), 0.1);
    // bag of the sleeve
    let dn = v(0.0, 0.0, -1.0);
    let fnfn = |u: f64, vv: f64| {
        let p = V3(std::array::from_fn(|k| el[k] * (1.0 - u) + (cuff[k] + d[k] * 0.1) * u));
        let h = (2.6 + 1.9 * u.powf(0.8) - 1.0 * (0.25 - u).clamp(0.0, 1.0) * 4.0 * 0.6) * vv;
        let w = 0.32 * vv * (9.0 * u + 2.0 * vv + s).sin();
        let side = d.cross(dn);
        p + dn * h + blow * vv.powf(1.5) + side * w + d * 0.35 * vv
    };
    f.add(Cloth::new(fnfn, cfg.pick(0.62, 0.72), 7.0), 0.3);
    f.add(
        limbs::limb(&linspace(0.05, 1.0, 6).map(|vv| fnfn(1.0, vv)).collect::<Vec<_>>(), &vec![cfg.pick(0.7, 0.74); 6], 4),
        0.08,
    ); // cuff band
    // opening
    f.sub(Cone(cuff + d * 0.75, cuff + d * 1.6, cfg.pick(0.72, 0.62), cfg.pick(0.95, 0.7)), 0.12);
    f.add(limbs::limb(&[el, wr, hd - d * 0.4], &[0.7, cfg.pick(0.55, 0.62), 0.6], 6), 0.05);
    if !cfg.fdm {
        // beads round the wrist
        let u = d.cross(v(0.2, 0.3, 1.0)).unit();
        for a in (0..10).map(|i| (2.0 * PI) * i as f64 / 10.0) {
            f.add(Sphere(wr + d * 0.1 + (u * a.cos() + d.cross(u) * a.sin()) * 0.6, 0.27), 0.02);
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let l = *HEAD;
    let mut ops =
        vec![add(l.ball(v(0.0, 0.25, 0.35), v(1.55, 1.95, 1.55)), 0.3), add(l.ball(v(0.0, -0.95, 0.0), v(1.2, 1.1, 1.05)), 0.35)];
    let up = [(0.0, -1.3, 0.3), (0.0, -2.6, 0.55), (0.0, -3.9, 0.3), (0.0, -4.9, -0.3), (0.0, -5.35, -1.0)]
        .into_iter()
        .map(|q| l.p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>();
    let lo = [(0.0, -1.0, -0.8), (0.0, -2.2, -1.5), (0.0, -3.3, -2.05), (0.0, -4.1, -2.35)]
        .into_iter()
        .map(|q| l.p(v(q.0, q.1, q.2)))
        .collect::<Vec<_>>();
    ops.push(add(limbs::limb(&up, &[1.0, 0.86, 0.68, 0.48, cfg.pick(0.32, 0.54)], 6), 0.15));
    ops.push(add(limbs::limb(&lo, &[0.8, 0.66, 0.52, cfg.pick(0.36, 0.55)], 6), 0.12));
    ops.push(add(
        limbs::limb(
            &up.iter().copied().zip([0.85, 0.8, 0.6, 0.35, 0.05]).map(|(q, z)| q + l.r * v(0.0, 0.0, z)).collect::<Vec<_>>(),
            &{
                let mut all: Vec<f64> = vec![cfg.pick(0.26, 0.38); 4];
                all.extend(vec![cfg.pick(0.2, 0.36)]);
                all
            },
            6,
        ),
        0.1,
    ));
    // gape, tongue
    ops.push(sub(
        limbs::limb(
            &[(0.0, -1.7, -0.5), (0.0, -2.9, -0.68), (0.0, -4.4, -1.35), (0.0, -5.6, -2.0)]
                .into_iter()
                .map(|q| l.p(v(q.0, q.1, q.2)))
                .collect::<Vec<_>>(),
            &[cfg.pick(0.3, 0.2), cfg.pick(0.42, 0.26), cfg.pick(0.5, 0.36), cfg.pick(0.6, 0.45)],
            6,
        ),
        0.06,
    ));
    ops.push(add(
        limbs::limb(
            &[(0.0, -1.6, -0.85), (0.0, -2.5, -1.05), (0.0, -3.4, -1.3), (0.0, -3.9, -1.2)]
                .into_iter()
                .map(|q| l.p(v(q.0, q.1, q.2)))
                .collect::<Vec<_>>(),
            &[0.4, cfg.pick(0.38, 0.52), cfg.pick(0.35, 0.54), cfg.pick(0.32, 0.54)],
            6,
        ),
        0.04,
    ));
    for s in [-1.0, 1.0] {
        ops.push(add(
            limbs::limb(
                &[
                    l.p(v(s * 0.9, -1.0, -0.2)),
                    l.p(v(s * 0.7, -2.5, -0.05)),
                    l.p(v(s * 0.42, -3.9, -0.28)),
                    l.p(v(s * 0.15, -4.9, -0.75)),
                ],
                &[0.27, 0.26, 0.24, 0.2],
                6,
            ),
            0.08,
        ));
        ops.push(sub(l.ball(v(s * 1.28, -0.85, 0.62), v(0.45, 0.62, 0.52)), 0.12));
        ops.push(add(l.sphere(v(s * 1.1, -0.82, 0.6), 0.56), 0.03));
        ops.push(sub(l.sphere(v(s * 1.6, -1.18, 0.6), cfg.pick(0.2, 0.24)), 0.03));
        ops.push(add(
            limbs::limb(
                &[
                    l.p(v(s * 0.5, -1.75, 0.8)),
                    l.p(v(s * 1.05, -1.35, 1.1)),
                    l.p(v(s * 1.6, -0.55, 1.35)),
                    l.p(v(s * 1.75, 0.5, 1.7)),
                ],
                &[cfg.pick(0.3, 0.42), cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.52), cfg.pick(0.31, 0.52)],
                6,
            ),
            0.08,
        ));
        ops.push(add(
            limbs::limb(
                &[l.p(v(s * 0.85, -1.4, 0.15)), l.p(v(s * 1.4, -0.95, -0.02)), l.p(v(s * 1.6, -0.2, 0.2))],
                &[cfg.pick(0.2, 0.34), cfg.pick(0.23, 0.36), cfg.pick(0.2, 0.34)],
                6,
            ),
            0.08,
        ));
        if !cfg.fdm {
            ops.push(sub(l.ell(v(s * 0.72, -2.35, 0.55), v(0.24, 0.4, 0.14), rot(-8.0, 0.0, 0.0)), 0.05));
        }
        for i in 0..cfg.choose(4, 2) {
            // bristles over the nostrils
            let z = 0.95 - 0.3 * i as f64;
            ops.push(add(
                limbs::limb(
                    &[
                        l.p(v(s * (0.45 + 0.13 * i as f64), -1.45, z)),
                        l.p(v(s * (0.5 + 0.14 * i as f64), -2.0, z + 0.03)),
                        l.p(v(s * (0.44 + 0.12 * i as f64), -2.5, z - 0.08)),
                    ],
                    &[0.28, cfg.pick(0.29, 0.42), cfg.pick(0.26, 0.42)],
                    3,
                ),
                0.04,
            ));
        }
    }
    f.apply_ops(&ops);
    // crest and nape: pointed locks blown back
    for (row, n) in [cfg.choose(7, 4) as f64, cfg.choose(9, 5) as f64, cfg.choose(9, 5) as f64, cfg.choose(8, 5) as f64]
        .into_iter()
        .enumerate()
    {
        for i in 0..n as usize {
            let b = (i as f64 / (n - 1.0) - 0.5) * [1.7, 2.7, 3.3, 3.2][row] + rng.uniform(-0.05, 0.05);
            let (sb, cb) = (b.sin(), b.cos());
            let y0 = [-0.1, 0.7, 1.3, 1.6][row];
            let ln = rng.uniform(
                [(2.4, 3.1), (2.7, 3.4), (2.6, 3.2), (2.2, 2.8)][row].0,
                [(2.4, 3.1), (2.7, 3.4), (2.6, 3.2), (2.2, 2.8)][row].1,
            );
            let p0 = v(1.35 * sb, y0, 0.35 + [1.4, 1.3, 0.9, 0.0][row] * cb);
            let u = v(0.6 * sb, 1.0, [0.75, 0.35, -0.1, -0.7][row]).unit();
            let p = vec![
                p0,
                p0 + u * ln * 0.5 + v(0.1 * sb, 0.0, 0.18),
                p0 + u * ln + v(0.0, 0.0, if row < 2 { 0.35 } else { -0.2 }),
            ];
            f.add(
                limbs::limb(
                    &p.iter().copied().map(|q| l.p(q)).collect::<Vec<_>>(),
                    &[0.42, cfg.pick(0.44, 0.58), cfg.pick(0.32, 0.54)],
                    5,
                ),
                0.05,
            );
        }
    }
    // cheeks and throat ruff
    for (row, (n, zz, rr, ln)) in
        [(cfg.choose(13, 8) as f64, -0.9, 1.35, 1.9), (cfg.choose(15, 9) as f64, -1.9, 1.45, 2.1)].into_iter().enumerate()
    {
        for i in 0..n as usize {
            let a = -2.75 + 5.5 * i as f64 / (n - 1.0) + 0.12 * row as f64;
            if row == 0 && a.abs() < 0.75 {
                continue; // clear of the open bill
            }
            let o = v(a.sin(), -a.cos() * 0.9, 0.0);
            let p0 = v(0.0, 0.35 + 0.25 * row as f64, zz) + o * rr * 0.85;
            let l1 = ln * rng.uniform(0.85, 1.15);
            let p = vec![p0, p0 + o * 0.5 + v(0.0, 0.25, -l1 * 0.5), p0 + o * 0.75 + v(0.0, 0.6, -l1)];
            f.add(
                limbs::limb(
                    &p.iter().copied().map(|q| l.p(q)).collect::<Vec<_>>(),
                    &[0.42, cfg.pick(0.44, 0.58), cfg.pick(0.32, 0.54)],
                    4,
                ),
                0.05,
            );
        }
    }
    // the cap: a small pleated box high on the forehead, with its cord
    let cc = Local { c: l.p(v(0.0, -0.75, 1.75)), r: l.r * rot(18.0, 0.0, 0.0), s: l.s };
    f.add(cc.cone(v(0.0, 0.0, -0.2), v(0.0, 0.0, 0.25), 0.95, 0.95), 0.05);
    let cap = {
        let cfg = *cfg;
        move |w: V3| {
            let q = v(w[0] - cc.c[0], w[1] - cc.c[1], w[2] - cc.c[2]);
            let [x, y, z]: [f64; 3] = std::array::from_fn(|i| cc.r.0[i][0] * q[0] + cc.r.0[i][1] * q[1] + cc.r.0[i][2] * q[2]);
            let a = x.atan2(y);
            let r = (x * x + y * y).sqrt() + cfg.pick(0.11, 0.0) * (3.0 * a).sin().abs();
            smax((r - 1.02 - 0.1 * z) * 0.9, smax(z - 1.25 + 0.25 * r, -z - 0.3, 0.05), 0.1)
        }
    };
    f.add(Func(cap, cc.c - V3::splat(1.7), cc.c + V3::splat(1.7)), 0.03);
    for s in [-1.0, 1.0] {
        f.add(
            limbs::limb(
                &[
                    cc.p(v(s * 0.95, 0.0, 0.0)),
                    l.p(v(s * 1.68, 0.05, 0.85)),
                    l.p(v(s * 1.72, -0.1, -0.3)),
                    l.p(v(s * 1.05, -0.75, -1.4)),
                ],
                &vec![cfg.pick(0.3, 0.42); 4],
                5,
            ),
            0.05,
        );
    }
}

/// Raised wing: laid out in a plane (a outward, z up) that is cupped forward toward its edge.
fn wing(cfg: &Cfg, f: &mut Field, s: f64) {
    let root = TORSO.p(v(s * 1.25, 1.75, 1.6));
    let ph = 17.0_f64.to_radians();
    let (e1, e2) = (v(s * ph.cos(), ph.sin(), 0.0), v(0.0, 0.16, 1.0).unit());
    let nb = e1.cross(e2).unit() * -s; // toward the back
    let nb = if nb[1] > 0.0 { nb } else { -nb };
    let ww = |a: f64, z: f64| root + e1 * a + e2 * z + nb * (0.6 * (a.min(9.0) / 9.0 * PI).sin());
    let (sh, el, wr, tip) = ((0.0, 0.0), (2.0, 1.1), (3.0, 7.0), (4.1, 9.6));
    f.add(
        limbs::limb(
            &[ww(sh.0, sh.1) - nb * 0.6, ww(sh.0, sh.1), ww(el.0, el.1), ww(2.3, 4.0), ww(wr.0, wr.1), ww(tip.0, tip.1)],
            &[1.15, 1.1, 0.95, 0.85, 0.8, cfg.pick(0.5, 0.6)],
            6,
        ),
        0.35,
    );
    let lerp = |p: (f64, f64), q: (f64, f64), t: f64| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
    let quill = |f: &mut Field, p: (f64, f64), ang: f64, l: f64, w: f64, t: f64, off: f64, tilt: f64, bend: f64, barb: f64| {
        let a = ang.to_radians();
        let r = ww(p.0, p.1);
        let d = (ww(p.0 + 0.7 * l * a.cos(), p.1 + 0.7 * l * a.sin()) - r).unit();
        let side = nb.cross(d);
        let n = nb * tilt.to_radians().cos() + side * tilt.to_radians().sin() * s;
        f.add(Feather::new(cfg, r + nb * off, d, n, l, w, t, bend, 0.13, barb), 0.02);
    };
    let t = cfg.pick(0.33, 0.52);
    let m = cfg.choose(8, 6);
    for i in 0..m {
        // primaries, from the leading edge out
        let q = i as f64 / (m as f64 - 1.0);
        quill(
            f,
            lerp(tip, wr, q),
            82.0 - 48.0 * q,
            [7.9, 8.6, 8.2, 7.4][((q * 3.99) as usize).min(3)] - 0.7 * q,
            cfg.pick(0.8, 0.95),
            t,
            -0.12,
            9.0,
            -0.5,
            0.0,
        );
    }
    let m = cfg.choose(9, 6);
    for i in 0..m {
        // secondaries
        let q = i as f64 / (m as f64 - 1.0);
        quill(f, lerp(wr, el, q), 28.0 - 68.0 * q, 6.7 - 1.3 * q, cfg.pick(0.85, 1.05), t, 0.0, 9.0, -0.35, 0.028);
    }
    let m = cfg.choose(4, 3);
    for i in 0..m {
        // tertials
        let q = i as f64 / (m as f64 - 1.0);
        quill(f, lerp(el, (0.5, 0.2), q), -50.0 - 32.0 * q, 5.0 - 0.8 * q, cfg.pick(0.85, 1.05), t, 0.1, 9.0, 0.0, 0.028);
    }
    for face in [-1.0, 1.0] {
        // coverts, two rows on either face
        for (row, (ln, o)) in [(3.7, 0.5), (2.2, 0.82)].into_iter().enumerate() {
            for (group, ((p, q0), a0, a1, m)) in [
                ((tip, wr), 78.0, 34.0, cfg.choose(6, 4) as f64),
                ((wr, el), 26.0, -42.0, cfg.choose(9, 6) as f64),
                ((el, sh), -48.0, -80.0, cfg.choose(3, 2) as f64),
            ]
            .into_iter()
            .enumerate()
            {
                for i in 0..m as usize {
                    let q = (i as f64 + 0.5 * (row % 2) as f64) / (m - 0.5);
                    let pt = lerp(p, q0, q);
                    let longer = if group == 0 { 1.12 } else { 1.0 };
                    let (w, t) = (cfg.pick(0.72, 0.95), cfg.pick(0.3, 0.45));
                    quill(f, pt, a0 + (a1 - a0) * q, ln * longer, w, t, face * o, 7.0, -face * 0.25, 0.0);
                }
            }
        }
    }
}

/// Shakujo: round shaft with bands, a lobed bronze loop holding a little stupa and four loose rings.
fn staff(cfg: &Cfg, f: &mut Field) {
    let (a, b) = STAFF;
    let r = cfg.r_haft(0.46);
    let d = (b - a).unit();
    f.add(Cone(a, b, r, r), 0.03);
    f.add(Cone(a, a + d * 1.4, r + 0.22, r + 0.14), 0.03);
    for q in [0.72, 0.9, 0.955] {
        let p = a + (b - a) * q;
        f.add(Cone(p, p + d * 0.35, r + 0.17, r + 0.17), 0.05);
    }
    let x = v(0.0, -1.0, 0.0).cross(d).unit();
    let pp =
        [(0.0, 0.0), (0.95, 0.45), (1.42, 1.5), (1.05, 2.6), (0.0, 3.5), (-1.05, 2.6), (-1.42, 1.5), (-0.95, 0.45), (0.0, 0.0)]
            .into_iter()
            .map(|(u, vv)| b + x * u + d * vv)
            .collect::<Vec<_>>();
    f.add(limbs::limb(&pp, &vec![cfg.pick(0.36, 0.6); 9], 6), 0.05);
    f.add(limbs::limb(&[b, b + d * 0.7, b + d * 1.25, b + d * 2.1], &[0.45, 0.32, 0.5, cfg.pick(0.3, 0.46)], 5), 0.05);
    f.add(limbs::limb(&[b + d * 3.3, b + d * 4.0, b + d * 4.7], &[0.42, 0.5, cfg.pick(0.28, 0.46)], 4), 0.05);
    let y = d.cross(x);
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(2, 1) {
            let c = b + x * s * (1.38 + 0.08 * i as f64) + d * (0.75 - 0.05 * i as f64 + 0.95 * i as f64);
            let n = (d * 0.35 + y * (0.9 - 0.5 * i as f64) + x * s * 0.35).unit();
            f.add(Ring(c + x * s * 0.42 - d * 0.35, n.unit(), cfg.pick(0.68, 0.9), cfg.pick(0.33, 0.6)), 0.02);
        }
    }
}

/// Hauchiwa: a wrapped handle and nine broad feathers spread from it, bound with a cord and tassel.
fn fan(cfg: &Cfg, f: &mut Field) {
    let d = FAN;
    let x = (v(0.86, 0.45, 0.0) - d * v(0.86, 0.45, 0.0).dot(d)).unit();
    let n = x.cross(d);
    let c = HAND_L;
    f.add(Cone(c - d * 1.7, c + d * 2.2, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.03);
    f.add(Sphere(c - d * 1.8, 0.58), 0.05);
    let hub = c + d * 1.7;
    let m = cfg.choose(9, 7);
    let half = (m as f64 - 1.0) / 2.0;
    let mut order = (0..m).collect::<Vec<_>>();
    order.sort_by(|&a, &b| (-(a as f64 - half).abs()).total_cmp(&-(b as f64 - half).abs()));
    for i in order {
        let q = 2.0 * i as f64 / (m as f64 - 1.0) - 1.0;
        let a = (64.0 * q).to_radians();
        let vv = d * a.cos() + x * a.sin();
        f.add(
            Feather::new(
                cfg,
                hub - vv * 0.1,
                vv,
                n * 0.14_f64.cos() + n.cross(vv) * 0.14,
                5.0 - 0.9 * q * q,
                cfg.pick(0.72, 0.85),
                cfg.pick(0.34, 0.5),
                0.25,
                0.13,
                0.028,
            ),
            0.03,
        );
    }
    f.add(Ellipsoid(hub + d * 0.15, v(1.15, 0.62, 0.7), M3([x, n, d])), 0.06);
    for i in 0..cfg.choose(5, 3) {
        // small feathers over the root of the fan
        let a = (-46.0 + 92.0 * i as f64 / (cfg.choose(5, 3) as f64 - 1.0)).to_radians();
        for face in [-1.0, 1.0] {
            let vv = d * a.cos() + x * a.sin();
            f.add(Feather::new(cfg, hub + n * face * 0.42, vv, n, 1.9, 0.52, cfg.pick(0.28, 0.42), 0.0, 0.13, 0.0), 0.03);
        }
    }
    let e = c - d * 1.9;
    f.add(limbs::limb(&[e, e + v(0.25, -0.2, -0.8), e + v(0.1, 0.25, -1.6)], &vec![cfg.pick(0.3, 0.46); 3], 4), 0.04);
    f.add(
        limbs::limb(
            &[e + v(0.1, 0.25, -1.5), e + v(0.0, 0.5, -2.2), e + v(-0.15, 0.95, -3.1)],
            &[0.38, 0.5, cfg.pick(0.48, 0.55)],
            4,
        ),
        0.04,
    );
}

/// Horagai: the shell trumpet, slung at the right hip in a cord net.
fn conch(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: PELVIS + v(-3.35, -1.1, -0.35), r: rot(0.0, 28.0, 28.0), s: 1.0 };
    f.add(l.ball(v(0.0, 0.0, 0.0), v(1.05, 1.0, 1.55)), 0.05);
    let (mut z, mut r) = (0.75, 0.98);
    for i in 0..5 {
        // whorls of the spire
        f.add(l.ball(v(0.04 * i as f64, 0.0, z), v(r, r, 0.42)), 0.05);
        z += 0.48 - 0.03 * i as f64;
        r *= 0.8;
    }
    f.add(l.cone(v(0.0, 0.0, z - 0.3), v(0.0, 0.0, z + 0.45), cfg.pick(0.36, 0.5), cfg.pick(0.42, 0.52)), 0.03); // mouthpiece
    for i in 0..6 {
        // knobs on the shoulder
        let a = 2.0 * PI * i as f64 / 6.0;
        f.add(l.sphere(v(0.98 * a.cos(), 0.94 * a.sin(), 0.55), 0.27), 0.08);
    }
    f.add(
        limbs::limb(
            &[(-0.3, -0.75, 0.6), (-0.75, -0.95, -0.3), (-0.45, -0.8, -1.3), (0.1, -0.5, -1.75)]
                .into_iter()
                .map(|q| l.p(v(q.0, q.1, q.2)))
                .collect::<Vec<_>>(),
            &[0.35, 0.42, 0.4, 0.3],
            5,
        ),
        0.05,
    ); // lip
    f.sub(l.ell(v(0.1, -1.05, -0.4), v(0.3, 0.45, 0.85), rot(0.0, 8.0, 0.0)), 0.08);
    f.add(limbs::limb(&[l.p(v(0.0, 0.2, 1.4)), PELVIS + v(-2.5, -0.6, 1.4)], &vec![cfg.pick(0.33, 0.5); 2], 6), 0.05);
}

/// Short sword thrust through the sash at the left hip, hilt forward.
fn sword(cfg: &Cfg, f: &mut Field) {
    let d = v(0.34, 0.88, -0.36).unit();
    let c = PELVIS + v(2.55, -0.6, 1.5);
    let mut r = M3([d.cross(v(0.0, 0.0, 1.0)).unit(), d.cross(v(0.0, 0.0, 1.0)).unit().cross(d) * -1.0, d]);
    r.0[1] = r.0[2].cross(r.0[0]);
    let l = Local { c, r, s: 1.0 };
    f.add(limbs::limb(&[l.p(v(0.0, 0.0, -1.6)), l.p(v(0.0, 0.12, 2.0)), l.p(v(0.0, -0.05, 6.3))], &[0.55, 0.55, 0.48], 6), 0.04);
    f.add(l.cone(v(0.0, 0.0, 6.0), v(0.0, -0.02, 6.5), 0.62, 0.58), 0.03);
    let guard = {
        let cfg = *cfg;
        move |p: V3| {
            let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let [x, y, z]: [f64; 3] = std::array::from_fn(|i| r.0[i][0] * q[0] + r.0[i][1] * q[1] + r.0[i][2] * q[2]);
            smax((x * x + y * y).sqrt() - 1.0, (z + 1.75).abs() - cfg.pick(0.32, 0.5), 0.08)
        }
    };
    f.add(Func(guard, l.p(v(0.0, 0.0, -1.75)) - V3::splat(1.4), l.p(v(0.0, 0.0, -1.75)) + V3::splat(1.4)), 0.02);
    f.add(limbs::limb(&[l.p(v(0.0, 0.0, -1.9)), l.p(v(0.0, -0.1, -4.6))], &[0.48, 0.5], 6), 0.03);
    for i in 0..cfg.choose(5, 0) {
        // hilt wrap
        for s in [-1.0, 1.0] {
            f.sub(l.sphere(v(s * 0.52, -0.05, -2.45 - 0.45 * i as f64), 0.15), 0.04);
        }
    }
    f.add(l.sphere(v(0.0, -0.1, -4.65), 0.57), 0.04);
}

/// Sacred rope twisted round the crag, with folded paper streamers.
fn rope(cfg: &Cfg, f: &mut Field) {
    let mut ring: Vec<V3> = Vec::new();
    for a in (0..40).map(|i| (2.0 * PI) * i as f64 / 40.0) {
        let o = v(a.cos(), a.sin(), 0.0);
        let z = 3.95 + 0.22 * (a * 2.0 + 1.2).sin();
        let p = f.surface_point(v(PILLAR[0], PILLAR[1], z), o, 6.0);
        ring.push(p.unwrap_or_else(|| PILLAR + o * 4.6 + v(0.0, 0.0, z - PILLAR[2])));
    }
    for _ in 0..3 {
        // pulled taut over the hollows
        let n = ring.len();
        ring = (0..n)
            .map(|i| {
                let p = (ring[(i + n - 1) % n] + ring[i] * 2.0 + ring[(i + 1) % n]) / 4.0;
                v(p[0], p[1], ring[i][2])
            })
            .collect();
    }
    ring.push(ring[0]);
    let qq = undead::spline(&ring, 5);
    let turns: f64 = 26.0;
    for ph in [0.0, PI] {
        let mut pts: Vec<V3> = Vec::new();
        for (i, p) in qq.iter().copied().enumerate() {
            let t = (qq[(i + 1) % (qq.len() - 1)] - qq[if i != 0 { i - 1 } else { qq.len() - 2 }]).unit();
            let o = t.cross(v(0.0, 0.0, 1.0)).unit();
            let w = 2.0 * PI * turns * i as f64 / (qq.len() as f64 - 1.0) + ph;
            pts.push(p + (o * w.cos() + v(0.0, 0.0, 1.0) * w.sin()) * 0.3);
        }
        f.add(limbs::limb(&pts, &vec![cfg.pick(0.4, 0.48); pts.len()], 1), 0.04);
    }
    for a in [-128.0_f64, -84.0, -42.0] {
        // streamers
        let r = a.to_radians();
        let o = v(r.cos(), r.sin(), 0.0);
        let x = v(-o[1], o[0], 0.0);
        let away = |q: V3| {
            let (x, y) = (q[0] - PILLAR[0], q[1] - PILLAR[1]);
            (o[0] - x / x.hypot(y)).hypot(o[1] - y / x.hypot(y))
        };
        let c = qq.iter().copied().min_by(|&a, &b| away(a).total_cmp(&away(b))).unwrap_or(PILLAR);
        let r3 = M3([x, o, v(0.0, 0.0, 1.0)]);
        for i in 0..3 {
            // zigzag of folded paper
            let q = c + x * 0.36 * (-1.0_f64).powf(i as f64) + v(0.0, 0.0, -0.75 - 0.82 * i as f64) + o * 0.6;
            f.add(Cuboid(q, v(0.68, cfg.pick(0.36, 0.52), 0.5), 0.04, r3 * rot(0.0, 14.0 * (-1.0_f64).powf(i as f64), 0.0)), 0.0);
            f.add(Cuboid(q - o * 0.8, v(0.5, 0.8, 0.45), 0.04, r3), 0.0); // backed by the stone
        }
    }
}

/// Old pine rooted in a cleft and bent by the wind, its needles in flat pads.
fn pine(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let pp = [(6.3, 6.0, 2.4), (7.6, 6.2, 4.4), (6.6, 7.4, 6.4), (8.0, 7.3, 8.4), (7.4, 7.6, 10.4)]
        .into_iter()
        .map(|q| v(q.0, q.1, q.2))
        .collect::<Vec<_>>();
    f.add(limbs::limb(&pp, &[1.05, 0.85, 0.75, 0.62, 0.5], 6), 0.15);
    for a in 0..5 {
        // roots
        let t = a as f64 * 1.26 + 0.3;
        f.add(
            limbs::limb(
                &[
                    pp[0] + v(0.0, 0.0, 0.6),
                    pp[0] + v(1.1 * t.cos(), 1.1 * t.sin(), 0.55),
                    pp[0] + v(2.2 * t.cos(), 2.2 * t.sin(), -0.4),
                ],
                &[0.55, 0.45, 0.4],
                4,
            ),
            0.12,
        );
    }
    for (b, c, r) in [
        (pp[1], v(9.4, 4.6, 5.3), 1.7),
        (pp[2], v(4.3, 9.2, 7.0), 1.9),
        (pp[3], v(9.5, 5.9, 9.0), 1.6),
        (pp[4], v(6.6, 8.0, 11.2), 2.1),
    ] {
        f.add(limbs::limb(&[b, b * 0.5 + c * 0.5 + v(0.0, 0.0, -0.1), c], &[0.55, 0.48, 0.45], 4), 0.1);
        f.add(Ellipsoid(c + v(0.0, 0.0, 0.25), v(r * 0.85, r * 0.75, 0.62), M3::ID), 0.1);
        let n = cfg.choose(26, 12);
        for i in 0..n {
            // tufts of needles
            let q = ((i as f64 + 0.5) / n as f64).sqrt();
            let a = i as f64 * 2.39996;
            let o = v(a.cos(), a.sin(), 0.0);
            let p = c + v(o[0] * r * 0.85 * q, o[1] * r * 0.75 * q, 0.35 + 0.35 * (1.0 - q * q));
            f.add(
                Cone(
                    p,
                    p + (o * q * 1.0 + v(0.0, 0.0, 1.15 - 0.6 * q)).unit() * rng.uniform(0.6, 0.85),
                    cfg.pick(0.42, 0.58),
                    cfg.pick(0.33, 0.54),
                ),
                0.04,
            );
        }
    }
}

/// The gust: tapering streams of air that climb off the rock and end in curls, as in the old prints.
fn gust(cfg: &Cfg, f: &mut Field) {
    for (z0, a0, a1, r0, dz, cr, w) in [
        (0.6, -178.0, -112.0_f64, 9.9, 0.7, 1.45, 0.5),
        (0.5, -160.0, -128.0, 8.6, 0.5, 1.0, 0.44),
        (0.6, -66.0, -10.0, 10.6, 1.5, 1.6, 0.5),
        (0.5, -52.0, -28.0, 9.7, 0.4, 1.05, 0.44),
    ] {
        let mut p: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 8) {
            let a = (a0 + (a1 - a0) * t).to_radians();
            p.push(v(r0 * a.cos(), r0 * a.sin(), z0 - 0.45 + dz * t.powf(1.5)));
        }
        let e = p[p.len() - 1];
        let a = a1.to_radians();
        let (tg, up) = (v(-a.sin(), a.cos(), 0.0), v(0.0, 0.0, 1.0));
        for q in linspace(0.08, 1.0, 14) {
            // curl, winding inward
            let b = 2.0 * PI * 1.35 * q;
            p.push(e + up * cr + (tg * b.sin() - up * b.cos()) * cr * (1.0 - 0.72 * q));
        }
        f.add(
            limbs::limb(
                &p,
                &[
                    cfg.pick(0.34, 0.55),
                    cfg.pick(w, 0.56),
                    cfg.pick(w, 0.56),
                    cfg.pick(w, 0.56),
                    cfg.pick(w, 0.55),
                    cfg.pick(0.36, 0.54),
                ],
                5,
            ),
            0.08,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4447;
    let (rr, _, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 40.5), cfg.vox(0.095));
    // the mountain
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 14.0), f.h);
    g.add(rocky_ground(r_top, seed), 0.0);
    g.add(rock(v(-0.6, 0.6, 0.2), v(7.6, 7.0, 1.1), seed + 1, 18), 0.1);
    g.add(rock(v(-4.6, 4.2, 0.4), v(4.4, 4.2, TOP_R - 0.4), seed + 2, 16), 0.08);
    g.add(rock(v(6.3, 6.0, 0.6), v(3.9, 3.7, 2.3), seed + 3, 16), 0.08);
    g.add(rock(v(0.2, 0.6, 1.0), v(3.4, 3.0, 2.6), seed + 5, 16), 0.08);
    g.add(rock(PILLAR, v(4.4, 4.0, TOP_L - PILLAR[2]), seed + 4, 14), 0.08);
    for (i, (x, y, r)) in [(-9.2, 0.2, 1.3), (-4.2, -8.6, 1.2), (-6.0, -1.8, 1.0), (0.2, 9.6, 1.3)].into_iter().enumerate() {
        g.add(rock(v(x, y, 0.3), v(r, r * 0.85, r * 0.6), seed + 10 + i as u64, 10), 0.06);
    }
    rope(cfg, &mut g);
    pine(cfg, &mut g, &mut rng);
    gust(cfg, &mut g);
    for (x, y, a, r) in [
        (-2.2, -9.4, 30.0, 1.35),
        (-8.6, -5.0, 100.0, 1.25),
        (-7.6, 1.6, 200.0, 1.2),
        (-1.6, 7.9, 60.0, 1.3),
        (-0.9, -5.6, 330.0, 1.2),
        (3.4, 9.4, 140.0, 1.1),
    ] {
        if let Some(q) = g.surface_point(v(x, y, -0.4), v(0.0, 0.0, 1.0), 6.0) {
            maple_leaf(cfg, &mut g, q + v(0.0, 0.0, 0.14), v(0.15, -0.15, 1.0), a, r);
        }
    }
    // the tengu
    torso(cfg, &mut f);
    leg(cfg, &mut f, 1.0, PELVIS + v(1.35, -0.2, -0.5), v(4.3, -4.0, 13.2), v(3.1, -2.5, 8.35), 12.0, TOP_L);
    leg(cfg, &mut f, -1.0, PELVIS + v(-1.35, 0.1, -0.5), v(-3.9, 1.9, 9.9), v(-4.4, 4.6, 5.2), -28.0, TOP_R);
    sash_ends(cfg, &mut f);
    wing(cfg, &mut f, -1.0);
    wing(cfg, &mut f, 1.0);
    conch(cfg, &mut f);
    sword(cfg, &mut f);
    arm(cfg, &mut f, -1.0, TORSO.p(v(-2.75, 0.3, 1.9)), v(-6.5, 1.7, 18.7), HAND_R, v(0.5, 1.7, 0.0));
    arm(cfg, &mut f, 1.0, TORSO.p(v(2.75, 0.3, 1.9)), v(6.0, -1.9, 17.9), HAND_L, v(0.3, 2.3, 0.5));
    head(cfg, &mut f, &mut rng);
    staff(cfg, &mut f);
    fan(cfg, &mut f);
    fist(cfg, &mut f, HAND_R, STAFF.1 - STAFF.0, v(-0.75, 0.75, 0.0), cfg.r_haft(0.46), 1.0);
    fist(cfg, &mut f, HAND_L, FAN, v(0.1, 1.0, -0.2), cfg.r_haft(0.42), 1.0);
    merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 0.25, 1.9))[2];
    figure(finish(cfg, &mut f, DIAM, 0.0)?, &[("head_top", head_top)])
}
