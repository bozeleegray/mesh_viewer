//! Saci, Small, 25 mm base: the one-legged trickster of Tupi and Guarani (Brazilian, Latin American) folklore, who
//! rides in dust devils, smokes a pipe, has a hole in each palm and owes his magic to his red cap. He is caught by throwing a sieve
//! over the whirlwind and corking him up in a bottle.
use crate::bases::base_dims;
use crate::bases::{Style, heightfield};
use crate::geom::{M3, V3, linspace, modulo, rot, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::Cloth;
use crate::kits::robed::{self, Folds};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const RIM: f64 = 8.3;
const FOOT: V3 = v(0.35, 0.2, 8.4);
const KNEE: V3 = v(1.5, -2.5, 12.3);
const HIP: V3 = v(0.75, 0.35, 15.2);
const PELVIS: V3 = v(-0.1, 0.5, 15.9);
static TORSO: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.45, 0.25, 19.6), r: rot(-6.0, 7.0, 14.0), s: 1.0 });
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.55, -0.75, 23.9), r: rot(2.0, -8.0, -8.0), s: 1.1 });
const ELB_R: V3 = v(-5.6, 0.3, 20.1);
const HAND_R: V3 = v(-6.6, -1.5, 24.0);
const ELB_L: V3 = v(4.4, 0.6, 18.7);
const HAND_L: V3 = v(6.5, -2.2, 20.4);
static SIEVE_N: LazyLock<V3> = LazyLock::new(|| v(0.12, -1.0, 0.22).unit());
/// Radius of the funnel by height.
static FUNNEL: LazyLock<Pchip> = LazyLock::new(|| {
    let z = [-1.0, 0.0, 0.8, 2.2, 4.5, 7.0, 9.0, 11.0];
    Pchip::new(z.to_vec(), [5.2, 4.4, 3.2, 2.5, 2.8, 3.8, 4.9, 5.6].to_vec())
});
const CAP: [V3; 7] = [
    v(0.0, 0.35, 1.2),
    v(0.05, 0.7, 2.5),
    v(0.6, 1.7, 3.6),
    v(1.7, 3.0, 3.75),
    v(3.0, 4.1, 3.0),
    v(4.2, 5.0, 3.1),
    v(5.2, 5.4, 3.9),
];
fn axis(z: f64) -> [f64; 2] {
    [0.35 + 0.8 * (0.42 * z - 0.4).sin(), 0.5 + 0.6 * (0.4 * z).cos()]
}

/// Overlapping sheets of wind climbing round a leaning funnel, each with a sharp lip.
fn funnel(cfg: &Cfg, f: &mut Field, seed: u64) {
    let noise = Noise3::new(1.8, seed);
    let fn_ = move |p: V3| {
        let z = p[2].clamp(-1.0, 11.0);
        let [cx, cy] = axis(z);
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let n = noise.at(p);
        let w = 4.0 * a / (2.0 * PI) - 0.44 * z + 0.07 * n;
        let q = modulo(w, 1.0);
        let lip = q.powf(1.4) * ((1.0 - q) / 0.3).clamp(0.0, 1.0);
        let g = r
            - FUNNEL.at(z)
            - cfg.pick(1.0, 0.85) * lip * (1.0 - 0.65 * ((z - 5.5) / 2.5).clamp(0.0, 1.0))
            - 0.1 * n
            - cfg.pick(0.06, 0.0) * (2.0 * PI * 4.0 * q).sin();
        let top = RIM - 0.7 + 0.5 * (3.0 * a + 0.5).sin() * (r / 4.0).clamp(0.0, 1.0) + 0.03 * r * r;
        smax(g * 0.55, (p[2] - top) * 0.7, 0.6)
    };
    f.add(Func(fn_, v(-8.0, -8.0, -0.7), v(8.0, 8.0, RIM + 2.6)), 0.0);
}

/// Ribbons of dust that peel off the funnel and end in curls.
fn streamers(cfg: &Cfg, f: &mut Field) {
    for [a0, z0, turn, dz, dr, w] in [
        [200.0_f64, 5.2_f64, 175.0_f64, 5.2_f64, 2.2_f64, 0.85_f64],
        [20.0, 4.6, 160.0, 4.6, 2.6, 0.85],
        [110.0, 6.2, 150.0, 5.4, 1.8, 0.75],
        [290.0, 3.0, 150.0, 3.0, 2.5, 0.75],
        [75.0, 1.6, 140.0, 2.4, 2.8, 0.7],
    ] {
        let fn_ = move |u: f64, t: f64| {
            let a = (a0 + turn * u).to_radians();
            let z = z0 + dz * u.powf(1.25);
            let [cx, cy] = axis(z0 + 0.3 * dz * u);
            let r = FUNNEL.at(z0.min(8.0)) + 0.25 + dr * u.powf(1.3);
            let b = (t - 0.5) * 2.0 * w * (1.0 - 0.8 * u.powf(2.2));
            v(cx + (r + 0.35 * b) * a.cos(), cy + (r + 0.35 * b) * a.sin(), z + b + 0.25 * (5.0 * u).sin())
        };
        f.add(Cloth::new(fn_, cfg.pick(0.36, 0.56), 12.0), 0.25);
        let e = [fn_(0.94, 0.5), fn_(1.0, 0.5)];
        let t = (e[1] - e[0]).unit();
        let up = (v(0.0, 0.0, 1.0) - t * t[2]).unit();
        let pp = [
            vec![e[0]],
            linspace(0.0, 4.4, 9)
                .map(|b| e[1] + up * 0.8 + (t * b.sin() - up * b.cos()) * 0.8 * (1.0 - 0.09 * b))
                .collect::<Vec<_>>(),
        ]
        .concat();
        f.add(limb(&pp, &[cfg.pick(0.38, 0.56), cfg.pick(0.36, 0.56), cfg.pick(0.34, 0.54)], 4), 0.1);
    }
}

/// Dust rolling outward at the foot of the funnel.
fn dust(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for i in 0..15 {
        let a = 2.0 * PI * i as f64 / 15.0 + rng.uniform(-0.12, 0.12);
        let r = rng.uniform(4.0, 4.9);
        let s = rng.uniform(0.75, 1.15);
        let c = v(0.3 + r * a.cos(), 0.9 + r * a.sin(), 0.35 * s);
        f.add(Ellipsoid(c, v(1.25 * s, 0.95 * s, 0.9 * s), rot(0.0, 0.0, a.to_degrees() + 60.0)), 0.18);
        let t = v(-a.sin(), a.cos(), 0.0);
        if !cfg.fdm {
            // its curl
            let o = v(a.cos(), a.sin(), 0.0);
            f.sub(
                limb(
                    &[
                        c + o * 0.95 * s + v(0.0, 0.0, 0.1) - t * 0.7 * s,
                        c + o * 0.8 * s + v(0.0, 0.0, 0.62 * s),
                        c + o * 0.2 * s + t * 0.4 * s + v(0.0, 0.0, 0.85 * s),
                    ],
                    &[0.1, 0.16, 0.08],
                    4,
                ),
                0.1,
            );
        }
    }
}

/// Pointed leaf with a midrib and a stalk, cupped, its blade across n.
fn leaf(cfg: &Cfg, f: &mut Field, c: V3, n: V3, ang: f64, ll: f64) {
    let n = n.unit();
    let u = n.cross(v(0.3, 0.7, 0.2)).unit();
    let vv = n.cross(u);
    let d = u * ang.cos() + vv * ang.sin();
    let s = n.cross(d);
    let c = c;
    let fn_ = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, b, w] = [d, s, n].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2]);
        let ww = 0.72 * (1.0 - (a / ll).powi(2)).max(0.0).sqrt() * (1.0 - 0.3 * a / ll);
        let w = w - 0.22 * b.abs() - 0.16 * (a / ll).powi(2);
        let half =
            cfg.pick(0.36, 0.57) + 0.1 * (-(b / 0.14).powi(2)).exp() - cfg.pick(0.06, 0.0) * (5.0 * (a - b.abs())).sin().abs();
        smax((b.abs() - ww).max(a.abs() - ll) * 0.7, (w.abs() - half) * 0.8, 0.15)
    };
    f.add(Func(fn_, c - V3::splat(ll) - V3::splat(0.4), c + V3::splat(ll) + V3::splat(0.4)), 0.06);
    f.add(limb(&[c - d * ll * 0.7, c - d * ll * 1.45 + s * 0.2 + n * 0.1], &vec![cfg.pick(0.3, 0.5); 2], 3), 0.05);
}

fn body(cfg: &Cfg, f: &mut Field) {
    let tt = &*TORSO;
    f.add(Ellipsoid(PELVIS, v(1.75, 1.35, 1.25), M3::ID), 0.0);
    f.add(limb(&[PELVIS, PELVIS * 0.5 + tt.p(v(0.0, 0.1, -0.5)) * 0.5, tt.p(v(0.0, 0.05, 0.0))], &[1.45, 1.3, 1.6], 6), 0.4);
    f.add(tt.ell(v(0.0, 0.05, 0.15), v(2.0, 1.4, 1.9), M3::ID), 0.5);
    f.add(tt.ell(v(0.0, 0.2, 1.35), v(2.15, 0.95, 0.8), M3::ID), 0.45);
    f.add(limb(&[tt.p(v(0.0, 0.15, 1.5)), HEAD.p(v(0.0, 0.35, -1.2))], &[0.98, 0.9], 6), 0.4);
    for s in [-1.0, 1.0] {
        f.add(tt.ell(v(s * 0.95, -0.72, 0.8), v(1.05, 0.5, 0.75), rot(0.0, s * 12.0, -s * 14.0)), 0.35); // chest
        f.add(limb(&[tt.p(v(s * 0.25, -0.75, 1.75)), tt.p(v(s * 1.9, -0.25, 1.85))], &[0.26, 0.28], 6), 0.15); // collarbone
        f.add(tt.ell(v(s * 1.0, 1.25, 0.7), v(0.7, 0.38, 0.95), rot(0.0, -s * 14.0, s * 10.0)), 0.2); // shoulder blade
        f.add(
            limb(
                &[tt.p(v(s * 0.5, 1.3, 0.0)), tt.p(v(s * 0.55, 1.2, -1.6)), PELVIS + v(s * 0.5, 1.1, 0.4)],
                &[0.4, 0.45, 0.4],
                6,
            ),
            0.25,
        );
        for i in 0..cfg.choose(4, 0) {
            // ribs
            let z = 0.0 - 0.42 * i as f64;
            f.sub(
                limb(
                    &[
                        tt.p(v(s * 0.75, -1.38 + 0.05 * i as f64, z - 0.25)),
                        tt.p(v(s * 1.5, -1.0, z - 0.12)),
                        tt.p(v(s * 1.9, -0.2, z + 0.12)),
                    ],
                    &[0.05, 0.09, 0.05],
                    6,
                ),
                0.12,
            );
        }
        f.sub(
            limb(
                &[tt.p(v(s * 0.72, -1.4, -0.7)), tt.p(v(s * 0.65, -1.5, -1.6)), PELVIS + v(s * 0.6, -1.4, 0.9)],
                &[0.05, 0.1, 0.06],
                6,
            ),
            0.12,
        );
    }
    f.sub(limb(&[tt.p(v(0.0, -1.6, 1.0)), tt.p(v(0.0, -1.5, -0.4)), tt.p(v(0.0, -1.45, -1.7))], &[0.1, 0.12, 0.08], 6), 0.14);
    f.sub(limb(&[tt.p(v(0.0, 1.6, 1.3)), tt.p(v(0.0, 1.55, 0.0)), tt.p(v(0.0, 1.4, -2.2))], &[0.12, 0.16, 0.14], 6), 0.16);
    if let Some(p) = f.surface_point(tt.p(v(0.0, 0.0, -2.15)), tt.r * v(0.0, -1.0, 0.0), 40.0) {
        f.sub(Sphere(p, 0.17), 0.06);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    // the leg he has: calf, shin, knee
    f.add(limb(&[HIP, HIP * 0.5 + KNEE * 0.5 + v(0.0, -0.15, 0.1), KNEE], &[1.35, 1.2, 0.85], 6), 0.4);
    f.add(Sphere(KNEE + v(0.05, -0.2, 0.05), 0.82), 0.2);
    let ank = FOOT + v(0.0, 0.45, 1.0);
    f.add(limb(&[KNEE, KNEE * 0.62 + ank * 0.38 + v(0.0, 0.25, 0.0), ank], &[0.82, 0.86, cfg.pick(0.5, 0.6)], 6), 0.2);
    f.add(Ellipsoid(KNEE * 0.62 + ank * 0.38 + v(0.05, 0.6, 0.1), v(0.68, 0.62, 1.25), rot(-34.0, 0.0, 0.0)), 0.3);
    for s in [-1.0, 1.0] {
        f.add(Sphere(ank + v(s * 0.4, 0.0, 0.0), 0.34), 0.12);
    }
    // foot up on its toes
    let ff = Local { c: FOOT, r: rot(0.0, 0.0, 10.0), s: 1.0 };
    f.add(ff.ell(v(0.0, 0.85, 1.0), v(0.6, 0.62, 0.62), M3::ID), 0.25); // heel
    f.add(limb(&[ff.p(v(0.0, 0.4, 1.0)), ff.p(v(0.0, -0.5, 0.45)), ff.p(v(0.0, -1.15, -0.1))], &[0.62, 0.72, 0.66], 6), 0.2);
    for i in 0..5 {
        let x = -0.72 + 0.36 * i as f64;
        let ll = [1.05, 0.95, 0.9, 0.8, 0.65][i];
        let r = cfg.pick([0.36, 0.29, 0.28, 0.27, 0.27][i], 0.44);
        f.add(
            limb(
                &[ff.p(v(x, -1.2, -0.05)), ff.p(v(x * 1.12, -1.35 - ll * 0.5, -0.02)), ff.p(v(x * 1.16, -1.35 - ll * 0.9, -0.3))],
                &[r, r * 1.05, r],
                4,
            ),
            0.04,
        );
    }
}

fn trousers(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(PELVIS + v(0.0, 0.05, -0.15), v(2.05, 1.65, 1.35), M3::ID), 0.15);
    let e = HIP * 0.42 + KNEE * 0.58;
    f.add(
        robed::folded(
            &[HIP + v(-0.1, 0.0, 0.3), HIP * 0.6 + KNEE * 0.4, e],
            &[1.7, 1.76, 1.56],
            &[0.03, 0.14, 0.24],
            10,
            Folds { n: 9.0, twist: 0.7, seed: 1.0, soft: 0.3 },
        ),
        0.3,
    );
    let d = (KNEE - HIP).unit();
    let u = d.cross(v(0.0, 0.0, 1.0)).unit();
    let vv = d.cross(u);
    for i in 0..cfg.choose(9, 6) {
        // ragged hem
        let a = 2.0 * PI * i as f64 / cfg.pick(9.0, 6.0);
        let o = u * a.cos() + vv * a.sin();
        let ll = if i % 2 == 1 { 0.75 } else { 0.45 };
        f.add(limb(&[e + o * 1.18 - d * 0.3, e + o * 1.22 + d * ll], &[0.42, cfg.pick(0.35, 0.48)], 3), 0.08);
    }
    // the empty leg: a short limp sleeve of cloth knotted at its end, two short ends flying from the knot
    let h = PELVIS + v(-0.95, -0.1, -0.35);
    let k = v(-1.75, -0.5, 13.95);
    f.add(
        robed::folded(
            &[h, h * 0.45 + k * 0.55 + v(-0.1, -0.1, 0.1), k],
            &[1.45, 1.2, 0.6],
            &[0.04, 0.2, 0.16],
            10,
            Folds { n: 8.0, twist: 0.8, seed: 2.0, soft: 0.3 },
        ),
        0.35,
    );
    let t = (k - h).unit();
    f.add(Ring(k, t.unit(), 0.5, cfg.pick(0.32, 0.42)), 0.05);
    f.add(Sphere(k + t * 0.35, 0.55), 0.08);
    for q in [v(-0.9, 0.5, -0.1), v(-0.35, 0.75, -0.8)] {
        let o = k + t * 0.45;
        f.add(
            limb(&[o, o + q * 0.8 + v(0.0, 0.0, 0.12), o + q * 1.5], &[0.34, cfg.pick(0.42, 0.52), cfg.pick(0.34, 0.5)], 4),
            0.06,
        );
    }
    // rope belt
    let rr = rot(-4.0, 4.0, 0.0);
    let c = PELVIS + v(0.0, 0.02, 0.85);
    let n = 56;
    for ph in [0.0, PI] {
        let mut pp = Vec::new();
        for i in 0..n + 1 {
            let a = 2.0 * PI * i as f64 / n as f64;
            let w = 9.0 * a + ph;
            let o = v(a.sin(), -a.cos(), 0.0);
            pp.push(c + rr * (o.zip(v(1.8, 1.48, 1.0), |a, b| a * b) + o * 0.17 * w.cos() + v(0.0, 0.0, 0.17 * w.sin())));
        }
        f.add(limb(&pp, &vec![cfg.pick(0.26, 0.38); n + 1], 1), 0.03);
    }
    let q = c + v(-0.5, -1.6, 0.0);
    f.add(Sphere(q, 0.46), 0.05);
    for [dx, ll] in [[-0.45, 1.7], [0.35, 1.3]] {
        f.add(
            limb(
                &[q, q + v(dx * 0.6, -0.25, -ll * 0.45), q + v(dx - 0.3, -0.1, -ll)],
                &[0.3, cfg.pick(0.3, 0.44), cfg.pick(0.33, 0.46)],
                4,
            ),
            0.05,
        );
    }
}

fn arm(cfg: &Cfg, f: &mut Field, sh: V3, el: V3, hd: V3) -> V3 {
    let d = (hd - el).unit();
    let wr = hd - d * 0.75;
    let u = (el - sh).unit();
    f.add(Sphere(sh, 0.98), 0.35);
    f.add(limb(&[sh, sh * 0.5 + el * 0.5, el], &[0.88, 0.76, 0.62], 6), 0.3);
    // biceps
    f.add(Ellipsoid(sh * 0.45 + el * 0.55 + u.cross(d).cross(u).unit() * 0.22, v(0.62, 0.62, 1.05), basis_part(u)), 0.2);
    f.add(limb(&[el, el * 0.68 + wr * 0.32, wr], &[0.62, 0.72, cfg.pick(0.47, 0.56)], 6), 0.2);
    wr
}

fn basis_part(d: V3) -> M3 {
    let d = d.unit();
    let u = d.cross(v(0.31, 0.9, 0.2)).unit();
    M3([u, d.cross(u), d])
}

/// Right hand held up open, with the hole right through its palm.
fn open_hand(cfg: &Cfg, f: &mut Field, wr: V3, up: V3, palm: V3) {
    let up = up.unit();
    let pn = (palm - up * palm.dot(up)).unit();
    let x = up.cross(pn); // toward the thumb for a right hand
    let hh = Local { c: wr, r: M3([x, -pn, up]), s: 1.0 };
    f.add(limb(&[hh.p(v(0.0, 0.0, -0.3)), hh.p(v(0.0, 0.0, 0.5))], &[cfg.pick(0.47, 0.55), 0.55], 6), 0.1);
    f.add(hh.ell(v(0.0, 0.02, 1.15), v(cfg.pick(1.1, 1.28), cfg.pick(0.52, 0.62), cfg.pick(1.12, 1.25)), M3::ID), 0.15);
    let r = cfg.pick(0.33, 0.5);
    for i in 0..4 {
        let q = -0.85 + i as f64 * 0.57;
        let a = cfg.pick(-24.0 + 15.0 * i as f64, -33.0 + 21.0 * i as f64).to_radians();
        let ll = [1.35, 1.75, 1.85, 1.6][i];
        let vv = v(a.sin(), 0.0, a.cos());
        let p0 = v(q, 0.0, 1.85 + (if [1, 2].contains(&i) { 0.12 } else { 0.0 }));
        f.add(
            limb(
                &[hh.p(p0 - vv * 0.5), hh.p(p0 + vv * ll * 0.5 + v(0.0, 0.08, 0.0)), hh.p(p0 + vv * ll + v(0.0, -0.18, 0.0))],
                &[r * 1.1, r * 1.05, r],
                4,
            ),
            0.05,
        );
    }
    f.add(
        limb(&[hh.p(v(0.55, -0.05, 0.6)), hh.p(v(1.35, -0.2, 1.05)), hh.p(v(1.85, -0.25, 1.75))], &[0.42, r * 1.15, r], 4),
        0.1,
    );
    let c = hh.p(v(0.0, 0.0, 1.12));
    f.add(Ring(c - hh.r.0[1] * 0.38, hh.r.0[1].unit(), 0.6, 0.2), 0.12); // puckered rim
    f.sub(Cone(c - pn * 1.5, c + pn * 1.5, cfg.pick(0.37, 0.38), cfg.pick(0.37, 0.38)), 0.06);
}

fn head(cfg: &Cfg, f: &mut Field) {
    let ll = &*HEAD;
    f.add(ll.ell(v(0.0, 0.2, 0.35), v(1.62, 1.8, 1.75), M3::ID), 0.2);
    f.add(ll.ell(v(0.0, -0.5, -0.65), v(1.32, 1.22, 1.25), M3::ID), 0.45);
    f.add(ll.ell(v(0.0, -1.2, -1.62), v(0.6, 0.5, 0.4), M3::ID), 0.3); // chin
    let mut ops = Vec::new();
    for s in [-1.0, 1.0] {
        // raised brow upper lid cheek raised by the grin nostril
        ops.push(sub(ll.ell(v(s * 0.7, -1.78, 0.2), v(0.5, 0.36, 0.36), M3::ID), 0.2));
        ops.push(add(ll.ell(v(s * 0.7, -1.33, 0.2), v(0.48, 0.42, 0.42), M3::ID), 0.03));
        ops.push(sub(ll.sphere(v(s * 0.62, -1.86, 0.2), cfg.pick(0.21, 0.23)), 0.03));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.3, -1.7, 0.66)), ll.p(v(s * 0.75, -1.68, 0.86)), ll.p(v(s * 1.25, -1.3, 0.66))],
                &[cfg.pick(0.17, 0.28), cfg.pick(0.22, 0.34), cfg.pick(0.16, 0.28)],
                5,
            ),
            cfg.pick(0.08, 0.15),
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.24, -1.55, 0.26)), ll.p(v(s * 0.7, -1.66, 0.52)), ll.p(v(s * 1.16, -1.3, 0.24))],
                &[cfg.pick(0.13, 0.2), cfg.pick(0.17, 0.24), cfg.pick(0.13, 0.2)],
                5,
            ),
            cfg.pick(0.04, 0.12),
        ));
        ops.push(add(ll.ell(v(s * 0.98, -1.22, -0.42), v(0.5, 0.42, 0.4), M3::ID), 0.3));
        ops.push(add(ll.ell(v(s * 0.3, -1.82, -0.3), v(0.23, 0.26, 0.2), M3::ID), 0.1));
        let ee = Local { c: ll.p(v(s * 1.62, 0.15, 0.0)), r: ll.r * rot(0.0, 0.0, s * 28.0), s: ll.s };
        ops.push(add(ee.ell(v(s * 0.12, 0.0, 0.0), v(cfg.pick(0.36, 0.52), cfg.pick(0.52, 0.6), 0.75), M3::ID), 0.12));
        ops.push(sub(ee.ell(v(s * 0.48, -0.12, 0.08), v(cfg.pick(0.18, 0.12), 0.27, 0.45), M3::ID), 0.08));
    }
    ops.push(add(
        limb(&[ll.p(v(0.0, -1.55, 0.4)), ll.p(v(0.0, -1.78, 0.05)), ll.p(v(0.0, -1.98, -0.25))], &[0.2, 0.22, 0.3], 5),
        0.12,
    ));
    let (lc, lr, ls) = (ll.c, ll.r, ll.s);
    // crescent of the open mouth, curved with the face; grow widens it, y0 is how deep it reaches, low and bend set its lower edge
    let grin = move |p: V3, grow: f64, y0: f64, low: f64, bend: f64| {
        let [x, y, z] = (lr.inv(p - lc) / ls).0;
        let top = z - (-0.78 + 0.25 * x * x);
        let bot = low + bend * x * x - z;
        smax(smax(top, bot, 0.08) - grow, y - (y0 + 0.36 * x * x), 0.05) * 0.75 * ls
    };
    let c = ll.p(v(0.0, -1.5, -1.0));
    let deep = cfg.pick(-0.95, -1.42);
    ops.push(sub(Func(move |p: V3| grin(p, 0.03, deep, -1.42, 1.2), c - V3::splat(1.7), c + V3::splat(1.7)), 0.08));
    let lower =
        [-0.8, -0.4, 0.0, 0.4, 0.8].into_iter().map(|x| ll.p(v(x, -1.6 + 0.4 * x * x, -1.5 + 1.15 * x * x))).collect::<Vec<_>>();
    ops.push(add(limb(&lower, &[0.15, 0.2, 0.23, 0.2, 0.15], 5), 0.08)); // lower lip
    let teeth = move |p: V3| {
        // the upper row
        let [x, y, _] = (lr.inv(p - lc) / ls).0;
        let front = -1.52 + 0.36 * x * x - y;
        smax(grin(p, 0.1, -0.6, -1.05, 0.55), front * ls, 0.05)
    };
    ops.push(add(Func(teeth, c - V3::splat(1.5), c + V3::splat(1.5)), 0.02));
    f.apply_ops(&ops);
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            // laugh lines
            f.sub(
                limb(
                    &[ll.p(v(s * 0.55, -1.72, -0.25)), ll.p(v(s * 1.0, -1.5, -0.62)), ll.p(v(s * 1.12, -1.25, -1.0))],
                    &[0.05, 0.1, 0.05],
                    5,
                ),
                0.1,
            );
        }
    }
    // nape: short curled hair under the cap
    for i in 0..cfg.choose(16, 0) {
        let a = (-105.0 + 210.0 * (i % 8) as f64 / 7.0).to_radians();
        let z = -0.35 - 0.5 * (i / 8) as f64;
        f.add(ll.sphere(v(1.55 * a.sin(), 0.2 + 1.55 * a.cos(), z), 0.33), 0.05);
    }
}

fn cap(cfg: &Cfg, f: &mut Field) {
    let ll = &*HEAD;
    f.add(ll.ell(v(0.0, 0.32, 1.25), v(1.8, 1.95, 1.35), M3::ID), 0.05);
    f.add(
        robed::folded(
            &CAP.iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
            &[1.75, 1.6, 1.25, 1.0, 0.8, 0.62, cfg.pick(0.42, 0.55)],
            &[0.0, 0.16, 0.24, 0.2, 0.14, 0.08, 0.0],
            9,
            Folds { n: 7.0, twist: 1.6, seed: 0.5, soft: 0.3 },
        ),
        0.2,
    );
    for [s, z] in [[-1.0, 0.0], [1.0, 0.25], [-1.0, 0.55]] {
        // creases where it folds over
        if !cfg.fdm {
            f.sub(
                limb(
                    &[ll.p(v(s * 1.5, 0.3 - z, 2.2 + z)), ll.p(v(s * 0.8, -0.9, 2.45 + z)), ll.p(v(-s * 0.3, -1.2, 2.2 + z))],
                    &[0.06, 0.13, 0.05],
                    5,
                ),
                0.12,
            );
        }
    }
    let n = 24;
    let pp = linspace(0.0, 2.0 * PI, n + 1)
        .map(|a| ll.p(v(1.86 * a.sin(), 0.22 - 1.98 * a.cos(), 1.42 - 0.8 * (1.0 - a.cos()) / 2.0 + 0.05 * (5.0 * a).sin())))
        .collect::<Vec<_>>();
    f.add(limb(&pp, &(0..n + 1).map(|i| 0.4 + 0.04 * (2.4 * i as f64).sin()).collect::<Vec<_>>(), 3), 0.06); // rolled edge
    f.add(Sphere(ll.p(CAP[CAP.len() - 1]), cfg.pick(0.55, 0.65)), 0.1);
}

fn pipe(cfg: &Cfg, f: &mut Field) {
    let ll = &*HEAD;
    let (a, b) = (ll.p(v(0.75, -1.2, -0.9)), ll.p(v(2.75, -3.0, -1.75)));
    f.add(
        limb(
            &[a, a * 0.5 + b * 0.5 + v(0.0, 0.0, -0.08), b],
            &[cfg.pick(0.36, 0.56), cfg.pick(0.37, 0.56), cfg.pick(0.42, 0.56)],
            5,
        ),
        0.04,
    );
    let u = ll.r * v(0.12, -0.18, 1.0).unit();
    f.add(limb(&[b - u * 0.15, b + u * 0.5, b + u * 1.15], &[0.52, 0.7, 0.66], 5), 0.08);
    f.add(Ring(b + u * 1.15, u.unit(), 0.54, 0.24), 0.04);
    f.sub(Cone(b + u * cfg.pick(1.05, 1.35), b + u * 2.2, cfg.pick(0.32, 0.25), cfg.pick(0.32, 0.25)), 0.05);
    // smoke, drawn away toward the tail of the cap
    let s0 = b + u * 0.9;
    let pp = vec![
        s0,
        s0 + v(0.3, 0.1, 1.3),
        s0 + v(1.0, 0.8, 2.4),
        s0 + v(0.5, 1.9, 3.6),
        s0 + v(1.2, 3.0, 4.8),
        s0 + v(0.9, 4.2, 5.5),
        ll.p(v(2.3, 3.5, 3.6)),
    ];
    f.add(
        limb(
            &pp,
            &[
                cfg.pick(0.36, 0.55),
                cfg.pick(0.42, 0.57),
                cfg.pick(0.5, 0.58),
                cfg.pick(0.46, 0.56),
                cfg.pick(0.5, 0.58),
                cfg.pick(0.42, 0.55),
                cfg.pick(0.4, 0.55),
            ],
            6,
        ),
        0.1,
    );
    let c = pp[4];
    f.add(
        limb(
            &[c, c + v(0.8, -0.3, 0.7), c + v(0.9, -0.5, 1.7), c + v(0.1, -0.4, 2.0), c + v(0.0, -0.4, 1.3)],
            &[cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55), cfg.pick(0.38, 0.55), cfg.pick(0.34, 0.54), cfg.pick(0.31, 0.54)],
            6,
        ),
        0.1,
    );
}

/// Peneira: a hoop of bent wood with a woven cane bottom, burst open from below.
fn sieve(cfg: &Cfg, f: &mut Field) -> [V3; 3] {
    let n = *SIEVE_N;
    let up = (v(0.0, 0.0, 1.0) - n * n[2]).unit();
    let x = up.cross(n);
    let r0 = 3.0;
    let c = HAND_L + x * -0.0 + (x * (if x[0] > 0.0 { 1.0 } else { -1.0 }) * 0.75 + up * 0.75).unit() * (r0 + 0.05);
    let x = x * (if x[0] > 0.0 { 1.0 } else { -1.0 });
    let loc = move |p: V3| {
        let q = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        [x, up, n].map(|e| e[0] * q[0] + e[1] * q[1] + e[2] * q[2])
    };
    let fn_ = move |p: V3| {
        let [a, b, w] = loc(p);
        let r = (a * a + b * b).sqrt();
        let t: f64 = b.atan2(a);
        let g = 0.78;
        let (uu, vv) = (a / g, b / g);
        let over = (uu.floor() + vv.floor()) % 2.0 == 0.0;
        let (fu, fv) = ((PI * uu).sin().abs(), (PI * vv).sin().abs());
        let rel = if over { fv.sqrt() * (2.5 * fu).min(1.0) } else { fu.sqrt() * (2.5 * fv).min(1.0) };
        let half = cfg.pick(0.31, 0.55) + cfg.pick(0.15, 0.0) * rel;
        let hole: f64 = 1.3 + 0.38 * (5.0 * t + 0.6).sin() + 0.22 * (9.0 * t).sin();
        let plate = smax(smax(w.abs() - half, hole - r, 0.08), r - r0, 0.05);
        let hoop = smax((r - r0).abs() - cfg.pick(0.34, 0.52), (w - 0.25).abs() - 0.85, 0.12);
        plate.min(hoop) * 0.7
    };
    f.add(Func(fn_, c - V3::splat(r0) - V3::splat(0.9), c + V3::splat(r0) + V3::splat(0.9)), 0.03);
    for i in 0..cfg.choose(9, 5) {
        // broken canes bent outward round the hole
        let t = 2.0 * PI * i as f64 / cfg.pick(9.0, 5.0) + 0.35;
        let o = x * t.cos() + up * t.sin();
        f.add(
            limb(
                &[
                    c + o * 2.0,
                    c + o * 1.35 + n * 0.2,
                    c + o * (0.95 + 0.12 * (i % 2) as f64) + n * (0.75 + 0.3 * (i % 3) as f64),
                ],
                &vec![cfg.pick(0.35, 0.55); 3],
                4,
            ),
            0.04,
        );
    }
    for t in [0.9_f64, 2.6, 5.2] {
        // bindings of the hoop
        let o = x * t.cos() + up * t.sin();
        f.add(Ellipsoid(c + o * r0 + n * 0.25, v(0.3, 0.56, 1.0), M3([n.cross(o), o, n])), 0.05);
    }
    [c, x, up]
}

fn ground(rr: f64, seed: u64) -> impl Prim {
    let relief = heightfield(Style::Earth, seed);
    let fn_ = move |p: V3| {
        let h = relief(p[0], p[1]);
        let q = ((rr - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.8).clamp(0.0, 1.0);
        let (r, a) = (((p[0] - 0.3).powi(2) + (p[1] - 0.9).powi(2)).sqrt(), (p[1] - 0.9).atan2(p[0] - 0.3));
        let sw = 0.17 * (5.0 * a - 1.5 * r).sin() * ((10.5 - r) / 3.0).clamp(0.0, 1.0); // swept by the wind
        (p[2] - 0.12 - (h + sw) * q) * 0.75
    };
    Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 1.3))
}

/// Split pole with grain; the end at b is torn into splinters when sharp > 0.
fn wood(cfg: &Cfg, a: V3, b: V3, ra: f64, rb: f64, seed: u64, sharp: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (a, b) = (a, b);
    let mm = basis_part(b - a);
    let ll = (b - a).len();
    let noise = Noise3::new(1.0, seed);
    let grain = cfg.pick(0.07, 0.0);
    let fn_ = move |p: V3| {
        let q = v(p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let [x, y, z] = mm.inv(q).0;
        let t = y.atan2(x);
        let r = (x * x + y * y).sqrt();
        let rr = ra + (rb - ra) * (z / ll).clamp(0.0, 1.0) - 0.07 * (2.0 * t + 0.5).sin().abs()
            + grain * (9.0 * t + 1.5 * noise.at(p)).sin();
        let end = ll + sharp * ((2.0 * x / ra * 1.6 + 1.0).sin() + 0.8 * (3.1 * y / ra + 2.0).sin()) * 0.5;
        smax(r - rr, (z - end).max(-z), 0.1) * 0.75
    };
    let m = ra.max(rb) + sharp + 0.3;
    Func(fn_, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

fn fence(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.56, 0.68);
    let pp = vec![
        [v(-7.7, 5.0, -0.3), v(-8.2, 5.4, 6.4)],
        [v(-1.6, 9.2, -0.3), v(-1.4, 9.9, 6.9)],
        [v(6.0, 7.6, -0.3), v(7.4, 8.6, 5.2)],
    ];
    for (i, [a, b]) in pp.iter().copied().enumerate() {
        f.add(wood(cfg, a, b, 0.92, 0.82, 40 + i as u64, 0.25), 0.08);
        f.add(Ellipsoid(v(a[0], a[1], 0.2), v(1.6, 1.5, 0.6), M3::ID), 0.3);
    }
    let at = |i: usize, t: f64| pp[i][0] * (1.0 - t) + pp[i][1] * t;
    let out = v(0.3, 0.55, 0.0);
    let d = at(1, 0.5) - at(0, 0.5);
    f.add(wood(cfg, at(0, 0.38) - d * 0.12 - out * 0.7, at(1, 0.4) + d * 0.1 - out * 0.7, r, r, 50, 0.0), 0.05);
    f.add(
        wood(cfg, at(0, 0.78) - d * 0.12 - out * 0.7, at(0, 0.78) + d * 0.55 - out * 0.7 + v(0.0, 0.0, 0.7), r, r, 51, 0.8),
        0.05,
    );
    let d = at(2, 0.5) - at(1, 0.5);
    f.add(wood(cfg, at(1, 0.78) - d * 0.12 - v(0.0, 0.9, 0.0), at(1, 0.74) + d * 0.42 - v(0.0, 0.9, 0.9), r, r, 52, 0.8), 0.05);
    f.add(wood(cfg, at(1, 0.4) - d * 0.1 - v(0.0, 0.8, 0.0), at(2, 0.42) + d * 0.12 - v(0.0, 0.8, 0.0), r, r, 54, 0.0), 0.05);
    f.add(wood(cfg, v(8.6, 1.4, 0.55), v(6.0, 6.4, 0.75), r, r, 53, 0.7), 0.08); // blown down
    for (i, t) in [(0, 0.38), (0, 0.78), (1, 0.4), (1, 0.78), (2, 0.42)] {
        // lashings
        let c = at(i, t);
        f.add(Ring(c + v(0.0, 0.0, 0.35), v(0.2, 0.2, 1.0).unit(), 0.86, cfg.pick(0.33, 0.4)), 0.06);
        f.add(Ring(c - v(0.0, 0.0, 0.35), v(-0.2, 0.1, 1.0).unit(), 0.88, cfg.pick(0.33, 0.4)), 0.06);
    }
}

/// Hen running for her life: neck out, beak open, wings and tail up.
fn hen(cfg: &Cfg, f: &mut Field) {
    let hh = Local { c: v(6.4, -6.0, 2.75), r: rot(0.0, 0.0, 38.0), s: 1.0 };
    f.add(hh.ell(v(0.0, 0.2, 0.0), v(1.15, 1.75, 1.2), rot(-14.0, 0.0, 0.0)), 0.0);
    f.add(hh.ell(v(0.0, -0.9, 0.15), v(0.92, 0.95, 0.95), M3::ID), 0.3);
    f.add(limb(&[hh.p(v(0.0, -1.1, 0.5)), hh.p(v(0.0, -2.0, 1.2)), hh.p(v(0.0, -2.6, 2.0))], &[0.85, 0.62, 0.55], 5), 0.3);
    f.add(hh.sphere(v(0.0, -2.7, 2.2), 0.64), 0.15);
    f.add(limb(&[hh.p(v(0.0, -3.1, 2.3)), hh.p(v(0.0, -3.95, 2.35))], &[0.34, cfg.pick(0.3, 0.52)], 6), 0.06);
    f.add(limb(&[hh.p(v(0.0, -3.0, 2.0)), hh.p(v(0.0, -3.65, 1.6))], &[0.32, cfg.pick(0.3, 0.52)], 6), 0.05);
    for [y, z] in [[-3.0, 2.8], [-2.6, 2.98], [-2.2, 2.85]] {
        // comb
        f.add(limb(&[hh.p(v(0.0, -2.65, 2.4)), hh.p(v(0.0, y, z))], &[cfg.pick(0.33, 0.5), cfg.pick(0.32, 0.52)], 3), 0.06);
    }
    f.add(hh.ell(v(0.0, -3.0, 1.45), v(0.29, 0.3, 0.42), M3::ID), 0.06); // wattle
    for s in [-1.0, 1.0] {
        f.add(hh.sphere(v(s * 0.52, -2.88, 2.35), cfg.pick(0.22, 0.26)), 0.03);
        for i in 0..cfg.choose(5, 4) {
            // wing
            let a = (-8.0 + cfg.pick(21.0, 28.0) * i as f64).to_radians();
            let vv = hh.r * v(s * 0.95 * a.cos(), a.sin() + 0.15, 0.75).unit();
            f.add(
                robed::feather(
                    cfg,
                    hh.p(v(s * 0.75, -0.55 + 0.25 * i as f64, 0.45)),
                    vv,
                    hh.r * v(0.0, -0.45, 0.9),
                    2.9 - 0.25 * (i as f64 - 1.0).abs(),
                    cfg.pick(0.5, 0.6),
                    cfg.pick(0.35, 0.61),
                    0.2,
                    0.13,
                    0.0,
                ),
                0.05,
            );
        }
        f.add(
            limb(
                &[hh.p(v(s * 0.7, -0.7, 0.4)), hh.p(v(s * 1.7, -0.65, 1.15)), hh.p(v(s * 2.5, -0.4, 1.75))],
                &[0.5, 0.42, cfg.pick(0.33, 0.48)],
                4,
            ),
            0.1,
        );
    }
    for i in 0..cfg.choose(5, 3) {
        // tail
        let q = i as f64 - (cfg.pick(5.0, 3.0) - 1.0) / 2.0;
        f.add(
            robed::feather(
                cfg,
                hh.p(v(0.14 * q, 1.3, 0.45)),
                hh.r * v(0.22 * q, 0.75, 1.0 - 0.06 * q.abs()).unit(),
                hh.r * v(0.35 * q, 1.0, -0.7),
                2.6,
                cfg.pick(0.5, 0.62),
                cfg.pick(0.35, 0.61),
                0.2,
                0.13,
                0.0,
            ),
            0.05,
        );
    }
    // legs at full stretch
    for (hip, kn, an, _) in [
        (v(0.5, -0.2, -0.8), v(0.55, -0.9, -1.5), v(0.55, -1.3, -2.3), 0.0),
        (v(-0.5, 0.5, -0.8), v(-0.55, 1.1, -1.5), v(-0.55, 1.6, -2.3), 0.0),
    ] {
        let r = cfg.pick(0.36, 0.52);
        f.add(limb(&[hh.p(hip), hh.p(kn)], &[0.55, 0.36], 6), 0.12);
        f.add(limb(&[hh.p(kn), hh.p(an)], &[r * 1.1, r], 6), 0.05);
        for [x, y] in [[-0.6, -0.8], [0.0, -1.05], [0.6, -0.8], [0.0, 0.6]] {
            f.add(limb(&[hh.p(an), hh.p(an + v(x, y, -0.12))], &[r, r], 6), 0.04);
        }
    }
}

fn bottle(cfg: &Cfg, f: &mut Field) {
    let d = v(0.82, -0.5, 0.0).unit();
    let c = v(-7.3, -5.0, 1.35);
    f.add(limb(&[c - d * 1.5, c + d * 0.9, c + d * 1.6, c + d * 2.1, c + d * 3.3], &[1.15, 1.15, 0.92, 0.64, 0.64], 4), 0.03);
    f.sub(Ellipsoid(c - d * 2.75, v(0.75, 0.75, 0.5), basis_part(d)), 0.1); // punt
    f.add(Ring(c + d * 3.35, d.unit(), 0.58, 0.3), 0.04);
    f.sub(Cone(c + d * cfg.pick(3.3, 3.65), c + d * 5.0, cfg.pick(0.3, 0.26), cfg.pick(0.3, 0.26)), 0.04);
    for q in [-1.0, 0.75] {
        f.add(Ring(c + d * q, d.unit(), 1.06, 0.2), 0.06);
    }
    f.add(Ring(c - d * 0.1 + v(0.0, 0.0, 0.98), v(0.1, 0.05, 1.0).unit(), 0.42, 0.2), 0.05); // seal
    // cork, with the cross cut in it that should have held him
    let k = v(-2.6, -9.0, 0.95);
    let u = v(0.35, -0.75, 0.55).unit();
    let cork = move |p: V3| {
        let q = v(p[0] - k[0], p[1] - k[1], p[2] - k[2]);
        let w = u[0] * q[0] + u[1] * q[1] + u[2] * q[2];
        let r = (q[0].powi(2) + q[1].powi(2) + q[2].powi(2) - w * w).max(0.0).sqrt();
        smax(r - 0.8 - 0.1 * w, w.abs() - 0.8, 0.12) * 0.9
    };
    f.add(Func(cork, k - V3::splat(1.4), k + V3::splat(1.4)), 0.03);
    let bb = basis_part(u);
    if !cfg.fdm {
        for e in [bb.0[0], bb.0[1]] {
            f.sub(Cone(k + u * 0.8 - e * 0.5, k + u * 0.8 + e * 0.5, 0.13, 0.13), 0.03);
        }
    }
}

fn maize(cfg: &Cfg, f: &mut Field) {
    let (c, d) = (v(1.3, -8.6, 0.85), v(0.9, 0.3, 0.08).unit());
    let mm = basis_part(d);
    f.add(limb(&[c - d * 1.3, c, c + d * 1.5], &[0.62, 0.72, 0.4], 6), 0.05);
    for i in 0..cfg.choose(9, 0) {
        for j in 0..7 {
            let a = 2.0 * PI * j as f64 / 7.0 + 0.4 * (i % 2) as f64;
            let r = 0.66 - 0.05 * (i as f64 - 5.0).max(0.0);
            f.add(Sphere(c + d * (-1.1 + 0.31 * i as f64) + (mm.0[0] * a.cos() + mm.0[1] * a.sin()) * r, 0.22), 0.02);
        }
    }
    for a in cfg.choose(&[0.6_f64, 2.4, 4.2][..], &[2.4]).iter().copied() {
        // husk
        let o = mm.0[0] * a.cos() + mm.0[1] * a.sin();
        f.add(robed::feather(cfg, c - d * 1.5, (-d * 0.3 + o).unit(), d, 1.9, 0.55, cfg.pick(0.36, 0.57), 0.5, 0.13, 0.0), 0.06);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1917;
    let (rr, _, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 30.5), cfg.vox(0.08));
    // farmyard and whirlwind
    let mut g = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 15.0), f.h);
    g.add(ground(r_top, seed), 0.0);
    fence(cfg, &mut g);
    bottle(cfg, &mut g);
    maize(cfg, &mut g);
    hen(cfg, &mut g);
    let mut w = Field::new(v(-rr, -rr, -0.7), v(rr, rr, 15.0), f.h);
    funnel(cfg, &mut w, seed);
    dust(cfg, &mut w, &mut rng);
    streamers(cfg, &mut w);
    for (a, z, _) in [
        (-60.0_f64, 5.0_f64, 0.5_f64),
        (-125.0, 6.6, 0.6),
        (-95.0, 2.6, 0.5),
        (15.0, 6.4, 0.5),
        (150.0, 4.6, 0.5),
        (75.0, 7.0, 0.5),
    ] {
        // leaves in the wind
        let t = a.to_radians();
        let d = v(t.cos(), t.sin(), 0.0);
        let [cx, cy] = axis(z);
        if let Some(p) = w.surface_point(v(cx, cy, z), d, 7.0) {
            leaf(cfg, &mut w, p + d * 0.2, d + v(0.0, 0.0, 0.5), rng.uniform(0.0, 6.3), 1.3);
        }
    }
    for [x, y] in cfg
        .choose(&[[-5.0, -9.0], [4.2, -9.8]][..], &[])
        .iter()
        .chain(&[[-9.6, -1.0], [10.0, -1.5], [-5.4, 8.6], [3.0, 10.0]])
        .copied()
    {
        let p = g.surface_point(v(x, y, -0.5), v(0.0, 0.0, 1.0), 4.0).ok_or("no skin where p belongs")?;
        leaf(
            cfg,
            &mut g,
            p + v(0.0, 0.0, -0.02),
            v(rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12), 1.0),
            rng.uniform(0.0, 6.3),
            1.3,
        );
    }
    // saci
    body(cfg, &mut f);
    legs(cfg, &mut f);
    let tt = &*TORSO;
    let wr = arm(cfg, &mut f, tt.p(v(-2.05, 0.15, 1.4)), ELB_R, HAND_R);
    arm(cfg, &mut f, tt.p(v(2.05, 0.15, 1.4)), ELB_L, HAND_L);
    trousers(cfg, &mut f);
    head(cfg, &mut f);
    cap(cfg, &mut f);
    pipe(cfg, &mut f);
    open_hand(cfg, &mut f, wr, (HAND_R - ELB_R).unit() + v(0.1, 0.15, 0.6), v(0.15, -1.0, 0.05));
    let [c, ..] = sieve(cfg, &mut f);
    let o = (HAND_L - c).unit();
    yokai::fist(cfg, &mut f, c + o * 3.0 + *SIEVE_N * 0.2, SIEVE_N.cross(o), o, cfg.pick(0.45, 0.55), 1.0);
    yokai::merge(&mut g, &w, 0.12);
    yokai::merge(&mut f, &g, 0.08);
    let head_top = HEAD.p(v(0.0, 0.2, 2.1))[2];
    figure(yokai::finish(cfg, &mut f, 25.0, 0.0)?, &[("head_top", head_top)])
}
