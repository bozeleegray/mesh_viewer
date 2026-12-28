//! Satori, Medium, 25 mm base: the mind-reading ape of the mountains of Hida and Mino in Japanese folklore. It comes to a
//! woodcutter's fire, says each of his thoughts aloud before he can, and mocks him for them, until something nobody had
//! thought of happens: the branch he is bending over the fire slips and whips it in the face, and it runs from people whose
//! hands do things their minds never planned.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::barlgura::{coat, lock};
use crate::kits::monster::yokai;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const LOG_A: V3 = v(-10.6, 3.2, 3.0);
const LOG_B: V3 = v(10.4, 4.6, 3.2);
const LOG_R: f64 = 3.15;
static LOG_D: LazyLock<V3> = LazyLock::new(|| (LOG_B - LOG_A).unit());
const PELVIS: V3 = v(0.0, 5.0, 9.3);
const BELLY: V3 = v(0.0, 3.2, 11.6);
const CHEST: V3 = v(0.0, 1.2, 15.2);
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.2, -2.5, 19.4), r: rot(6.0, 7.0, -9.0), s: 1.06 });
const FIRE: V3 = v(4.6, -6.6, 0.3);
static TAP_D: LazyLock<V3> = LazyLock::new(|| v(-0.93, -0.12, 0.3).unit());
const TAP_N: V3 = v(-0.3, 0.15, -1.0);
const TAP_C: f64 = 0.5;
/// Point on top of the log at x.
fn on_log(x: f64, out: f64) -> V3 {
    let t = (x - LOG_A[0]) / (LOG_B[0] - LOG_A[0]);
    LOG_A + (LOG_B - LOG_A) * t + UP * (LOG_R + out)
}

/// Long ape's hand. d: finger direction, n: palm side, side: +1 if the thumb lies toward cross(d, n).
/// curls: bend per joint (radians) of the index, middle, ring and little finger.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, n: V3, side: f64, curls: &[f64], spread: f64, thumb: &[f64; 2]) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let w = d.cross(n) * side;
    let mm = M3([n.cross(d), n, d]);
    f.add(Ellipsoid(wr + d * 1.0, v(1.12, 0.62, 1.35), mm), 0.3);
    let r = cfg.pick(0.42, 0.54);
    for (i, c) in curls.iter().copied().enumerate() {
        let x = (1.5 - i as f64) * cfg.pick(0.62, 0.7);
        let e = (d + w * spread * (1.5 - i as f64)).unit();
        let mut p = wr + d * (1.95 - 0.12 * (i as f64 - 1.0).abs()) + w * x;
        let (mut pp, mut a) = (vec![p - e * 0.5, p], 0.0);
        for (q, ln) in [1.25, 0.95, 0.75].into_iter().enumerate() {
            a += c * v(0.8, 1.1, 0.8)[q];
            p = p + (e * a.cos() + n * a.sin()) * ln * [1.1, 1.05, 1.0, 0.82][i];
            pp.push(p);
        }
        f.add(limb(&pp, &[r, r * 1.05, r, r * 0.95, cfg.pick(0.33, 0.52)], 4), 0.04);
        f.add(Sphere(pp[1] - n * 0.12, r * 1.18), 0.08);
        f.add(Sphere(pp[2] - (n * c.cos() - e * c.sin()) * 0.06, r * 1.1), 0.06);
    }
    let p = wr + d * 0.5 + w * 0.75;
    let &[a, b] = thumb;
    let u = (d * a.cos() + w * a.sin() + n * 0.35).unit();
    let vv = (u + n * b + d * 0.4).unit();
    f.add(limb(&[p, p + u * 1.0, p + u * 1.0 + vv * 1.0], &[0.55, cfg.pick(0.46, 0.55), cfg.pick(0.35, 0.53)], 5), 0.08);
}

/// Grasping foot on the log: four long toes hooked over its front edge and a thumb-like big toe.
fn foot(cfg: &Cfg, f: &mut Field, s: f64, an: V3, yaw: f64) {
    let ll = Local { c: an, r: rot(0.0, 0.0, yaw), s: 1.0 };
    f.add(limb(&[an + UP * 0.3, ll.p(v(0.0, 0.7, -0.75))], &[0.95, 0.85], 6), 0.3);
    f.add(ll.ell(v(0.0, -0.7, -0.75), v(1.15, 2.0, 0.62), rot(6.0, 0.0, 0.0)), 0.3);
    for i in 0..4 {
        let x = s * (-0.75 + 0.62 * i as f64);
        let ln = [1.0, 1.05, 0.95, 0.8][i];
        let pp = vec![
            ll.p(v(x * 0.9, -1.9, -0.75)),
            ll.p(v(x * 1.1, -1.9 - 1.25 * ln, -0.65)),
            ll.p(v(x * 1.2, -1.9 - 2.1 * ln, -1.35)),
            ll.p(v(x * 1.22, -1.9 - 2.25 * ln, -2.35)),
        ];
        f.add(limb(&pp, &[0.5, cfg.pick(0.46, 0.54), cfg.pick(0.43, 0.54), cfg.pick(0.33, 0.52)], 5), 0.05);
        f.add(Sphere(pp[1] + UP * 0.08, cfg.pick(0.5, 0.56)), 0.06);
    }
    let pp = vec![ll.p(v(-s * 0.7, -0.4, -0.8)), ll.p(v(-s * 1.6, -1.4, -0.65)), ll.p(v(-s * 1.9, -2.4, -1.1))];
    f.add(limb(&pp, &[0.6, 0.5, cfg.pick(0.38, 0.54)], 5), 0.1);
}

/// Wrist of the tapping hand, solved so that the tip of its index finger lands on the temple (lengths as in _hand).
fn tap_wrist(cfg: &Cfg) -> V3 {
    let n = (TAP_N - *TAP_D * TAP_N.dot(*TAP_D)).unit();
    let w = TAP_D.cross(n);
    let e = (*TAP_D + w * 0.2 * 1.5).unit();
    let (mut q, mut a) = (*TAP_D * 1.83 + w * 1.5 * cfg.pick(0.62, 0.7), 0.0);
    for [k, ln] in [[0.8, 1.25], [1.1, 0.95], [0.8, 0.75]] {
        a += TAP_C * k;
        q = q + (e * a.cos() + n * a.sin()) * ln * 1.1;
    }
    HEAD.p(v(2.35, -0.9, 1.75)) - q
}

type Limbs = Pair<[V3; 3]>;

fn pose(cfg: &Cfg) -> (Limbs, Limbs) {
    let legs = Pair(
        [-1.0, 1.0].map(|s| [PELVIS + v(s * 1.7, -0.4, 0.2), v(s * 5.3, -1.3, 12.4), on_log(s * 3.7, 1.35) - v(0.0, 0.7, 0.0)]),
    );
    let arms = Pair([
        [CHEST + v(-3.3, 0.2, 1.4), v(-7.3, -0.6, 14.9), v(-5.6, -5.0, 15.7)],
        [CHEST + v(3.3, 0.3, 1.5), v(7.3, -2.2, 14.6), tap_wrist(cfg)],
    ]);
    (legs, arms)
}

fn body(cfg: &Cfg, f: &mut Field, legs: &Limbs, arms: &Limbs) {
    f.add(Ellipsoid(PELVIS, v(2.9, 2.3, 2.1), M3::ID), 0.0);
    f.add(Ellipsoid(BELLY, v(2.75, 2.5, 2.7), rot(28.0, 0.0, 0.0)), 0.7);
    f.add(Ellipsoid(CHEST, v(3.35, 2.5, 3.0), rot(24.0, 0.0, 0.0)), 0.8);
    f.add(limb(&[CHEST + v(0.0, 0.6, 1.6), CHEST + v(0.0, -1.2, 3.0), HEAD.p(v(0.0, 0.9, 0.0))], &[2.3, 1.95, 1.8], 6), 0.8);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(CHEST + v(s * 1.35, -1.95, 0.1), v(1.5, 0.8, 1.15), rot(20.0, 0.0, s * 18.0)), 0.3); // breast
        f.add(Sphere(CHEST + v(s * 1.6, -2.72, -0.25), 0.3), 0.1);
        let [hip, kn, an] = legs[s];
        f.add(limb(&[hip, hip * 0.5 + kn * 0.5 + v(0.0, 0.0, 0.3), kn], &[1.85, 1.75, 1.25], 6), 0.6);
        f.add(limb(&[kn, kn * 0.55 + an * 0.45 + v(0.0, 0.5, 0.0), an], &[1.2, 1.15, 0.8], 6), 0.3);
        f.add(Sphere(kn + v(0.0, -0.3, 0.2), 1.2), 0.3);
        let [sh, el, wr] = arms[s];
        f.add(Sphere(sh, 1.65), 0.7);
        f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[1.5, 1.3, 1.05], 6), 0.4);
        f.add(limb(&[el, el * 0.6 + wr * 0.4, wr], &[1.05, 1.1, 0.72], 6), 0.3);
    }
    for i in 0..cfg.choose(3, 0) {
        // creases of the squeezed belly
        let z = 12.6 - 0.95 * i as f64;
        if let Some(y) = f.surface_point(v(0.0, 3.0, z), v(0.0, -1.0, 0.0), 6.0) {
            f.sub(limb(&[y + v(-1.7, 0.75, 0.3), y + v(0.0, 0.02, 0.0), y + v(1.7, 0.75, 0.3)], &[0.1, 0.2, 0.1], 6), 0.18);
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let kk = *HEAD;
    let tube = |pp: &[V3], r: &[f64], k: f64| add(limb(&pp.iter().copied().map(|q| kk.p(q)).collect::<Vec<_>>(), &r, 6), k);
    let mut ops = vec![
        add(kk.ell(v(0.0, 0.4, 0.6), v(2.5, 2.6, 2.45), M3::ID), 0.3),
        add(kk.ell(v(0.0, -1.2, -0.1), v(2.2, 1.35, 2.2), M3::ID), 0.4),
        add(kk.ell(v(0.0, -1.95, -1.3), v(1.95, 1.5, 1.3), M3::ID), 0.4),
        add(kk.ell(v(0.0, -1.6, -2.25), v(1.45, 1.35, 0.8), M3::ID), 0.35),
    ];
    for s in [-1.0, 1.0] {
        // cheekbones
        ops.push(add(kk.ell(v(s * 1.6, -1.9, -0.45), v(0.75, 0.75, 0.6), M3::ID), 0.3));
        ops.push(sub(kk.ell(v(s * 0.98, -2.75, 0.5), v(0.85, 0.7, 0.72), M3::ID), 0.15));
        ops.push(add(kk.sphere(v(s * 0.98, -2.0, 0.48), 0.78), 0.02));
        ops.push(sub(kk.sphere(v(s * 0.93, -2.86, 0.48), cfg.pick(0.29, 0.31)), 0.02));
        let lift = if s > 0.0 { 0.45 } else { 0.0 }; // one brow cocked
        ops.push(tube(
            &[v(s * 0.15, -2.75, 0.95), v(s * 0.95, -2.7, 1.5 + lift), v(s * 1.75, -2.05, 1.35 + lift), v(s * 2.05, -1.35, 0.75)],
            &[0.42, 0.44, 0.42, 0.36],
            0.32,
        ));
        ops.push(tube(
            &[v(s * 0.35, -2.55, 0.05), v(s * 1.0, -2.7, -0.32), v(s * 1.7, -2.15, 0.05)],
            &[cfg.pick(0.22, 0.42), cfg.pick(0.26, 0.44), cfg.pick(0.22, 0.42)],
            0.1,
        ));
        if !cfg.fdm {
            ops.push(tube(
                &[v(s * 0.35, -2.55, 0.85), v(s * 0.98, -2.66, 1.17), v(s * 1.7, -2.1, 0.85)],
                &[0.2, 0.23, 0.2],
                0.06,
            ));
        }
        // ears
        ops.push(add(kk.ell(v(s * 3.15, -0.35, 0.45), v(0.85, 0.7, 1.3), rot(0.0, s * 12.0, s * 25.0)), 0.12));
        ops.push(sub(kk.ell(v(s * 3.3, -0.98, 0.45), v(0.5, 0.5, 0.85), rot(0.0, s * 12.0, s * 25.0)), 0.12));
    }
    ops.push(add(kk.ell(v(0.0, -2.75, 0.1), v(0.42, 0.5, 0.8), M3::ID), 0.2));
    ops.push(add(kk.ell(v(0.0, -3.25, -0.42), v(0.72, 0.42, 0.36), M3::ID), 0.12));
    for s in [-1.0, 1.0] {
        ops.push(sub(kk.ell(v(s * 0.34, -3.62, -0.5), v(cfg.pick(0.2, 0.24), 0.3, 0.17), rot(0.0, s * 20.0, 0.0)), 0.05));
    }
    // the grin: a wide crescent cut in the muzzle, two rows of teeth, lips
    let arc = |dz: f64, dy: f64, x: f64| {
        vec![
            v(x * -1.95, -2.2 + dy, -0.62 + dz * 0.2),
            v(x * -1.3, -3.0 + dy, -1.3 + dz * 0.8),
            v(0.0, -3.42 + dy, -1.62 + dz),
            v(x * 1.3, -3.0 + dy, -1.3 + dz * 0.8),
            v(x * 1.95, -2.2 + dy, -0.62 + dz * 0.2),
        ]
    };
    ops.push(sub(
        limb(&arc(0.0, 0.0, 1.0).into_iter().map(|q| kk.p(q)).collect::<Vec<_>>(), &[0.24, 0.6, 0.72, 0.6, 0.24], 6),
        0.05,
    ));
    ops.push(tube(&arc(0.0, 0.62, 1.0), &[0.3, 0.55, 0.62, 0.55, 0.3], 0.02));
    let n = cfg.choose(8, 6);
    for i in 0..n {
        let x = (i as f64 / (n as f64 - 1.0) - 0.5) * 2.7;
        let y = -2.98 + 0.27 * x * x * 0.85;
        for [dz, r] in [[0.3, 0.36], [-0.34, 0.33]] {
            ops.push(add(
                kk.ell(
                    v(x, y - 0.14, -1.6 + 0.24 * x * x + dz * (1.0 - 0.12 * x * x)),
                    v(cfg.pick(0.215, 0.28), 0.32, r),
                    M3::ID,
                ),
                0.02,
            ));
        }
    }
    ops.push(tube(
        &arc(0.82, 0.12, 1.0),
        &[cfg.pick(0.22, 0.34), cfg.pick(0.29, 0.38), cfg.pick(0.3, 0.38), cfg.pick(0.29, 0.38), cfg.pick(0.22, 0.34)],
        0.1,
    ));
    ops.push(tube(
        &arc(-0.84, 0.18, 1.0),
        &[cfg.pick(0.22, 0.34), cfg.pick(0.29, 0.38), cfg.pick(0.33, 0.4), cfg.pick(0.29, 0.38), cfg.pick(0.22, 0.34)],
        0.1,
    ));
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(2, 0) {
            // folds the grin pushes up the cheeks
            let q = 0.36 * i as f64;
            ops.push(tube(
                &[
                    v(s * (0.9 + q), -2.95 + 0.3 * i as f64, -0.55 + 0.05 * i as f64),
                    v(s * (1.75 + q * 0.8), -2.45 + 0.35 * i as f64, -0.65),
                    v(s * (2.15 + 0.3 * q), -1.85 + 0.35 * i as f64, -1.25),
                ],
                &[0.2, 0.27, 0.2],
                0.12,
            ));
        }
        if !cfg.fdm {
            // wrinkles over the nose
            for i in 0..2 {
                ops.push(sub(
                    limb(
                        &[kk.p(v(s * 0.12, -3.0, 0.35 + 0.3 * i as f64)), kk.p(v(s * 0.5, -2.75, 0.5 + 0.3 * i as f64))],
                        &[0.08, 0.06],
                        6,
                    ),
                    0.06,
                ));
            }
        }
    }
    f.apply_ops(&ops);
    // hair: rows of locks from the brow over the crown to the nape, then the ruff and the beard
    let (c0, rad) = (v(0.0, 0.4, 0.6), v(2.5, 2.6, 2.45));
    let (l0, l1, w) = (2.3, 3.0, cfg.pick(0.6, 0.76));
    let mut tuft = |q: V3, t: V3, ln: f64, bend: V3, lift: f64, rng: &mut Rng| {
        let nr = q.unit();
        let p = c0 + rad.zip(nr, |a, b| a * b) * 0.93;
        let t = (t - nr * t.dot(nr)).unit();
        f.add(
            lock(
                cfg,
                kk.p(p),
                kk.r * (t + nr * lift),
                ln,
                w * rng.uniform(0.9, 1.15),
                kk.r * nr.cross(t),
                kk.r * bend.unit(),
                0.45,
                11,
                rng.uniform(-0.08, 0.08),
            ),
            0.06,
        );
    };
    for (i, el) in cfg
        .choose(&[33.0, 50.0, 68.0, 88.0, 108.0, 130.0, 152.0][..], &[36.0, 60.0, 86.0, 114.0, 144.0][..])
        .iter()
        .copied()
        .enumerate()
    {
        // angle from the front, over the top
        let n = cfg.choose(9, 6);
        for j in 0..n {
            let b = ((j as f64 / (n as f64 - 1.0) - 0.5) * 168.0 + 8.0 * (-1.0_f64).powf(i as f64)).to_radians();
            let e = f64::to_radians(el);
            let q = v(b.sin(), -e.cos() * b.cos(), e.sin() * b.cos());
            if q[2] < 0.36 && q[1] < 0.0 {
                continue;
            }
            tuft(q, v(0.5 * q[0], e.sin() + 0.15, e.cos() - 0.1), rng.uniform(l0, l1), v(0.25 * q[0], 0.7, -0.6), 0.45, rng);
        }
    }
    for s in [-1.0, 1.0] {
        let n = cfg.choose(8, 5);
        for i in 0..n {
            // ruff round the face
            let t = i as f64 / (n as f64 - 1.0);
            for b in 0..2 {
                let a = (38.0 - 118.0 * t).to_radians();
                let p = v(
                    s * (2.1 + 0.2 * b as f64) * a.cos().powf(0.6),
                    -0.75 + 0.75 * b as f64,
                    -0.1 + 2.3 * a.sin() + 0.2 * b as f64,
                );
                if -0.7 < p[2] && p[2] < 1.7 {
                    continue; // the ear shows
                }
                let o = v(s * a.cos() * 0.9, 0.35, a.sin() * 0.6 - 0.35).unit();
                f.add(
                    lock(
                        cfg,
                        kk.p(p),
                        kk.r * o,
                        rng.uniform(2.1, 2.8),
                        w,
                        kk.r * v(0.1, 1.0, 0.0),
                        kk.r * v(s * 0.25, 0.3, -1.0).unit(),
                        0.45,
                        11,
                        0.0,
                    ),
                    0.08,
                );
            }
        }
    }
    for j in -2..3 {
        f.add(
            lock(
                cfg,
                kk.p(v(j as f64 * 0.55, -1.75 + 0.18 * (j as f64).abs(), -2.6)),
                kk.r * v(j as f64 * 0.18, -0.35, -1.0),
                2.7 - 0.3 * (j as f64).abs(),
                w,
                kk.r * v(1.0, 0.0, 0.0),
                kk.r * v(0.0, 0.3, -1.0),
                0.45,
                11,
                0.1,
            ),
            0.08,
        );
    }
}

fn log(cfg: &Cfg, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let e1 = UP.cross(*LOG_D).unit();
    let e2 = LOG_D.cross(e1);
    let ll = (LOG_B - LOG_A).len();
    let (nz, fine) = (Noise3::new(2.2, seed), Noise3::new(0.8, seed + 1));
    let amp = cfg.pick(0.34, 0.16);
    let fn_ = move |p: V3| {
        let q = v(p[0] - LOG_A[0], p[1] - LOG_A[1], p[2] - LOG_A[2]);
        let [a, x, y] = [*LOG_D, e1, e2].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2]);
        let (r, th) = ((x * x + y * y).sqrt(), y.atan2(x));
        let n = nz.at(p);
        let w = (9.0 * th + 1.5 * n + 0.35 * (0.9 * a).sin()).sin().abs(); // lengthwise furrows, broken across
        let bark = amp * (w.sqrt() - 0.75) - 0.12 * ((1.6 * a + 5.0 * n + 3.0 * (3.0 * th).sin()).sin() - 0.6).clamp(0.0, 1.0)
            + 0.08 * fine.at(p);
        let side = r - LOG_R + 0.12 * n - bark - 0.35 * (-a / 1.5).exp();
        let rr = r + 0.18 * n;
        let rings = if r < LOG_R - 0.45 { cfg.pick(0.1, 0.07) * (2.0 * PI * rr / cfg.pick(0.62, 0.95)).cos() } else { 0.0 };
        let crack = if r > 0.3 {
            if (th - 0.7).cos() > 0.0 {
                0.28 * (-((th - 0.7).sin() * r / 0.16).powi(2)).exp()
            } else {
                0.0
            }
        } else {
            0.0
        };
        let ends = (-a + 0.12 * x).max(a - ll - 0.12 * x) + crack - rings;
        smax(side * 0.75, ends * 0.8, 0.12)
    };
    let m = LOG_R + 1.2;
    Func(fn_, LOG_A.min(LOG_B) - V3::splat(m), LOG_A.max(LOG_B) + V3::splat(m))
}

/// Bitten into the log, its haft standing up and back.
fn hatchet(cfg: &Cfg, f: &mut Field) -> f64 {
    let p = on_log(8.3, 0.0);
    let d = v(0.12, 0.62, 0.8).unit(); // along the haft
    let x = d.cross(*LOG_D).unit(); // from poll to edge, down into the wood
    let x = if x[2] < 0.0 { x } else { -x };
    let rr = M3([x, d.cross(x), d]);
    let c = p - x * 1.05;
    f.add(Cuboid(c + x * 0.4, v(0.95, cfg.pick(0.42, 0.55), 0.8), 0.1, rr), 0.0);
    let blade = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [u, vv, w] = rr.inv(q).0;
        let t = ((u - 0.6) / 1.8).clamp(0.0, 1.0);
        smax(
            smax(vv.abs() - (cfg.pick(0.46, 0.55) - cfg.pick(0.14, 0.03) * t), (w + 0.25 * t).abs() - 0.75 - 0.65 * t * t, 0.1),
            smax(u - 2.5, -u, 0.1),
            0.1,
        ) * 0.85
    };
    f.add(Func(blade, c - V3::splat(3.2), c + V3::splat(3.2)), 0.04);
    let r = cfg.r_haft(0.44);
    f.add(limb(&[c - d * 1.2, c + d * 2.2, c + d * 4.6 - x * 0.25, c + d * 6.6 + x * 0.1], &[r, r, r, r + 0.12], 6), 0.04);
    r
}

fn fire(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for i in 0..8 {
        // ring of stones
        let a = 2.0 * PI * i as f64 / 8.0 + 0.2;
        f.add(yokai::rock(FIRE + v(2.75 * a.cos(), 2.6 * a.sin(), 0.1), v(0.95, 0.85, 0.75), 60 + i, 10), 0.05);
    }
    f.add(Ellipsoid(FIRE + v(0.0, 0.0, 0.0), v(2.3, 2.2, 0.7), M3::ID), 0.1);
    for i in 0..5 {
        // billets leaning together
        let a = 2.0 * PI * i as f64 / 5.0 + 0.5;
        let o = v(a.cos(), a.sin(), 0.0);
        f.add(Cone(FIRE + o * 1.9 + UP * 0.35, FIRE + o * 0.25 + UP * 2.0, 0.5, 0.46), 0.04);
    }
    f.add(Cone(FIRE + UP * 0.6, FIRE + UP * 2.6, 1.15, 0.7), 0.2);
    let n = cfg.choose(7, 5);
    for i in 0..n {
        // tongues of flame: they swell, lean out and flick back to a point
        let a = 2.0 * PI * i as f64 / n as f64 + 0.3;
        let (o, t) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let h = if i % 2 == 1 { rng.uniform(2.4, 3.2) } else { rng.uniform(3.6, 4.6) };
        let pp = vec![
            FIRE + o * 0.8 + UP * 0.8,
            FIRE + o * 1.45 + t * 0.2 + UP * (0.8 + h * 0.35),
            FIRE + o * 1.35 + t * 0.6 + UP * (0.8 + h * 0.7),
            FIRE + o * 1.95 + t * 0.5 + UP * (0.8 + h),
        ];
        f.add(limb(&pp, &[0.6, 0.7, 0.5, cfg.pick(0.31, 0.52)], 6), 0.06);
    }
    let pp = vec![FIRE + UP * 2.0, FIRE + v(0.45, 0.1, 3.8), FIRE + v(-0.4, 0.2, 5.6), FIRE + v(0.35, 0.0, 7.4)];
    f.add(limb(&pp, &[1.0, 0.95, 0.62, cfg.pick(0.31, 0.52)], 6), 0.1);
}

/// The green branch he was bending over the fire: one end wedged under a stone, the other just slipped and springing up.
fn branch(cfg: &Cfg, f: &mut Field) {
    let r = cfg.r_haft(0.47);
    let pp =
        [v(10.0, -3.4, 0.2), v(9.9, -5.0, 3.0), v(7.8, -8.0, 6.0), v(4.2, -9.6, 8.2), v(1.4, -8.9, 10.6), v(0.2, -7.4, 12.6)];
    f.add(limb(&pp, &[r + 0.12, r + 0.08, r, r, r, cfg.pick(0.45, 0.52)], 8), 0.05);
    f.add(yokai::rock(v(9.6, -3.0, 0.4), v(1.5, 1.2, 1.0), 81, 11), 0.06);
    for [q, d] in [[pp[2], v(0.5, -0.4, 1.0)], [pp[3], v(-0.2, -0.5, 1.0)]] {
        // trimmed side twigs
        f.add(Cone(q, q + d.unit() * 1.15, cfg.pick(0.42, 0.54), cfg.pick(0.36, 0.53)), 0.1);
    }
    let e = pp[pp.len() - 1];
    for d in [v(-0.5, 0.3, 1.0), v(0.35, 0.65, 0.7)] {
        // split end
        f.add(Cone(e - d.unit() * 0.2, e + d.unit() * 1.2, cfg.pick(0.38, 0.53), cfg.pick(0.31, 0.52)), 0.05);
    }
}

/// A finished kanjiki: a hoop of two bent branches lashed at the sides, cross ropes, leaning on the log.
fn snowshoe(cfg: &Cfg, f: &mut Field) {
    let c = v(-6.4, -1.9, 3.0);
    let up = v(0.12, 0.62, 1.0).unit();
    let x = v(0.15, 1.0, 0.0).cross(up).unit();
    let n = x.cross(up);
    let r = cfg.pick(0.42, 0.56);
    let at = |a: f64, k: f64| c + x * 2.1 * k * a.cos() + up * 3.1 * k * a.sin();
    f.add(limb(&linspace(0.0, 2.0 * PI, 29).map(|a| at(a, 1.0)).collect::<Vec<_>>(), &vec![r; 29], 2), 0.03);
    for s in [0.0, PI] {
        // lashings
        for i in 0..cfg.choose(5, 3) {
            let a = s + (i as f64 - cfg.pick(2.0, 1.0)) * cfg.pick(0.17, 0.3);
            f.add(Ring(at(a, 1.0), (at(a + 0.05, 1.0) - at(a - 0.05, 1.0)).unit(), r + 0.06, cfg.pick(0.2, 0.3)), 0.03);
        }
    }
    let q = cfg.pick(0.32, 0.52);
    for [a0, a1] in [[0.75, PI - 0.75], [-0.75, PI + 0.75]] {
        // cross ropes
        f.add(limb(&[at(a0, 1.0), (at(a0, 1.0) + at(a1, 1.0)) / 2.0 + n * 0.1, at(a1, 1.0)], &vec![q; 3], 4), 0.04);
    }
    for [a0, a1] in [[1.25, -1.25], [PI - 1.25, PI + 1.25]] {
        f.add(limb(&[at(a0, 1.0), (at(a0, 1.0) + at(a1, 1.0)) / 2.0 - n * 0.1, at(a1, 1.0)], &vec![q; 3], 4), 0.04);
    }
}

/// Split wood tied with rope, behind the log.
fn bundle(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = v(-1.6, 9.2, 0.2);
    let d = v(1.0, -0.12, 0.0).unit();
    let s = UP.cross(d);
    let mut k = 0.0;
    for (_, (m, z)) in [(3, 0.75), (2, 1.95), (1, 3.05)].into_iter().enumerate() {
        for i in 0..m {
            let o = (i as f64 - (m as f64 - 1.0) / 2.0) * 1.55;
            let ll = rng.uniform(3.6, 4.3);
            let rr = M3([d, s, UP]) * rot(rng.uniform(-25.0, 25.0) + 60.0 * k, 0.0, 0.0);
            let q = c + s * o + UP * z + d * rng.uniform(-0.5, 0.5);
            let wedge = move |p: V3| {
                let vv = v(p[0] - q[0], p[1] - q[1], p[2] - q[2]);
                let V3([a, y, z]) = V3([0, 1, 2].map(|j| rr.0[j][0] * vv[0] + rr.0[j][1] * vv[1] + rr.0[j][2] * vv[2]));
                // rounded bark side
                let mut g = (y * y + (z + 0.6).powi(2)).sqrt() - 1.5;
                for t in [0.62_f64, PI - 0.62] {
                    // two split faces
                    g = smax(
                        g,
                        -(z + 0.62) * t.sin() * 0.0
                            + (-(z + 0.75) * t.cos() * (if t < 1.5 { 1.0 } else { -1.0 })
                                + y * (if t < 1.5 { 1.0 } else { -1.0 }) * 0.75)
                                * 0.8,
                        0.08,
                    );
                }
                let g = g + (y * 7.0 + (a + k).sin() * 0.4).sin() * cfg.pick(0.05, 0.0);
                smax(g, a.abs() - ll, 0.08) * 0.85
            };
            f.add(Func(wedge, q - V3::splat(ll) - V3::splat(0.6), q + V3::splat(ll) + V3::splat(0.6)), 0.03);
            k += 1.0;
        }
    }
    for t in [-2.0, 2.0] {
        // two ropes
        let mut pp = Vec::new();
        for a in linspace(-0.35, PI + 0.35, 13) {
            let o = s * a.cos() + UP * a.sin();
            if let Some(p) = f.surface_point(c + d * t + UP * 1.2, o, 3.3) {
                pp.push(p + o * 0.05);
            }
        }
        f.add(limb(&pp, &vec![cfg.pick(0.36, 0.52); pp.len()], 4), 0.04);
        f.add(Sphere(pp[pp.len() / 2] + UP * 0.2, 0.6), 0.08);
    }
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
    /* `f64` value */
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7171;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(0.1);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 25.5), h);
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 15.5), h);
    // the camp
    g.add(yokai::rocky_ground(r_top, seed), 0.0);
    for (i, V3([x, y, r])) in
        [v(-8.7, -3.9, 1.2), v(6.6, 7.7, 1.5), v(-7.0, 7.4, 1.4), v(4.4, 9.4, 1.0), v(-0.6, -10.0, 0.9)].into_iter().enumerate()
    {
        g.add(yokai::rock(v(x, y, 0.3), v(r, r * 0.85, r * 0.7), seed + 10 + i as u64, 11), 0.06);
    }
    g.add(log(cfg, seed), 0.12);
    hatchet(cfg, &mut g);
    fire(cfg, &mut g, &mut rng);
    bundle(cfg, &mut g, &mut rng);
    branch(cfg, &mut g);
    snowshoe(cfg, &mut g);
    for [x, y, a, r] in [
        [-3.4, -7.6, 30.0, 1.35],
        [-7.4, -7.6, 100.0, 1.2],
        [-1.4, -4.2, 200.0, 1.2],
        [8.6, 7.3, 60.0, 1.2],
        [0.6, -1.4, 330.0, 1.1],
        [-9.0, 3.2, 140.0, 1.15],
    ] {
        if let Some(q) = g.surface_point(v(x, y, -0.4), UP, 8.0) {
            yokai::maple_leaf(cfg, &mut g, q + UP * 0.14, v(0.15, -0.15, 1.0), a, r);
        }
    }
    // the ape
    let (legs, arms) = pose(cfg);
    body(cfg, &mut f, &legs, &arms);
    let snap = Field { d: f.d.clone(), ..f };
    let lw = cfg.pick(0.58, 0.76);
    let mut hair = |f: &mut Field,
                    line: [V3; 2],
                    rows: f64,
                    n: f64,
                    flow: V3,
                    ll: f64,
                    rmax: f64,
                    droop: f64,
                    skip: &dyn Fn(f64, V3) -> bool| {
        let rows = cfg.pick(rows, (rows * 0.7).round_ties_even().max(2.0)) as usize;
        let n = cfg.pick(n, (n * 0.68).round_ties_even()) as usize;
        coat(cfg, f, &snap, &mut rng, line[0], line[1], rows, n, flow, ll, lw, rmax, skip, droop, 0.3);
    };
    hair(&mut f, [CHEST + v(0.0, 1.0, 2.4), BELLY + v(0.0, 0.8, 0.8)], 6.0, 20.0, v(0.0, 0.35, -1.0), 3.0, 6.0, 0.6, &|_, d| {
        d[1] < -0.35
    });
    hair(&mut f, [BELLY + v(0.0, 0.8, 0.8), PELVIS + v(0.0, 0.0, -0.7)], 5.0, 20.0, v(0.0, 0.2, -1.0), 2.9, 6.0, 0.6, &|_, d| {
        d[1] < 0.0
    });
    hair(&mut f, [HEAD.p(v(0.0, 1.0, -0.6)), CHEST + v(0.0, 1.2, 1.6)], 4.0, 18.0, v(0.0, 1.0, -0.6), 3.0, 6.0, 0.5, &|_, d| {
        d[1] < 0.0 && d[2] < 0.5
    });
    for s in [-1.0, 1.0] {
        // over the shoulders
        hair(
            &mut f,
            [CHEST + v(s * 1.2, 0.9, 1.9), arms[s][0] + v(s * 0.9, 0.2, 0.0)],
            4.0,
            12.0,
            v(s * 0.7, 0.5, -0.7),
            2.9,
            5.0,
            0.6,
            &|_, d| d[2] < -0.2 || d[1] < -0.8,
        );
        let [hip, kn, an] = legs[s];
        hair(&mut f, [hip + (kn - hip) * 0.2, kn], 5.0, 12.0, (kn - hip).unit() * 0.25 - UP * 0.9, 2.6, 3.5, 0.5, &|_, d| {
            (d[0] * s) < -0.6
        });
        hair(&mut f, [kn, an + (kn - an) * 0.25], 5.0, 11.0, an - kn, 2.4, 3.0, 0.5, &|t, _| t < 0.12);
        let [sh, el, wr] = arms[s];
        hair(&mut f, [sh - (el - sh).unit() * 0.8, el], 6.0, 12.0, (el - sh).unit() * 0.7 - UP * 0.5, 2.9, 3.5, 0.7, &|_, d| {
            (d[0] * s) < -0.75
        });
        hair(
            &mut f,
            [el, wr - (wr - el).unit() * 0.6],
            6.0,
            11.0,
            if s > 0.0 { -UP * 0.9 } else { (wr - el).unit() * 0.3 - UP * 0.8 },
            2.9,
            3.0,
            0.8,
            &|_, _| false,
        );
        foot(cfg, &mut f, s, an, s * 9.0);
    }
    // tapping hand: the index finger on the temple; pointing hand
    hand(cfg, &mut f, arms[1.0][2], *TAP_D, TAP_N, 1.0, &[TAP_C, 0.75, 0.9, 1.0], 0.2, &[0.9, 0.5]);
    let wr = arms[-1.0][2];
    hand(cfg, &mut f, wr, v(0.12, -1.0, 0.0).unit(), v(0.25, 0.0, -1.0), -1.0, &[0.02, 1.35, 1.4, 1.45], 0.05, &[0.35, 0.9]);
    head(cfg, &mut f, &mut rng);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 0.4, 3.2))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
