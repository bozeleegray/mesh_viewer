//! Nue, Medium, 25 mm base: the chimera of Japanese legend and the Tale of the Heike. Night after night a black cloud settled on the roof
//! of the imperial palace and the emperor fell ill, until Minamoto no Yorimasa shot into it and brought this down: the face
//! of a monkey, the body of a tanuki, the legs of a tiger and a living snake for a tail. Here it comes over the roof ridge
//! out of its cloud, and Yorimasa's first arrow has missed.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::loft;
use crate::kits::loft::Loft;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Sphere, smax};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

const RIDGE: f64 = 4.35;
/// Height of the pan tiles above the base top: a slope that eases out toward the eaves.
fn roof(x: f64) -> f64 {
    let a = x.abs();
    3.05 - 0.36 * a + 0.0125 * a * a
}

/// A lock like loft.lock, at the smaller scale of a 25 mm figure: flat, S-curved, pointed.
fn hair(cfg: &Cfg, p0: V3, d0: V3, ll: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (p0, d0, bend, side) = (p0, d0.unit(), bend.unit(), side.unit());
    let t = t.max(cfg.pick(0.33, 0.46));
    let tip = cfg.pick(0.27, 0.48);
    let mut rows = Vec::new();
    for u in linspace(0.0, 1.0, 6) {
        let p = p0 + (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) * ll + side * ll * wob * (6.0 * u).sin();
        let prof = if u < 0.3 { 0.8 + 0.8 * u } else { 1.04 - 1.04 * ((u - 0.3) / 0.7).powf(1.25) };
        let hw = tip.max(w * prof);
        rows.push((p, tip.max(t * (1.0 - 0.42 * u.powi(3))), hw, hw));
    }
    Loft::new(&rows, side, n).blade(0.0)
}

/// Broad tiger paw: c is the middle of the sole, `curl` drops the toes over an edge.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, yaw: f64, s: f64, curl: f64) {
    let a = yaw.to_radians();
    let (ff, ss) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
    f.add(Cone(wr, c + UP * 1.15 * s - ff * 0.4 * s, 1.35 * s, 1.45 * s), 0.3);
    f.add(Ellipsoid(c + UP * 0.8 * s, v(1.85 * s, 1.8 * s, 1.0 * s), rot(0.0, 0.0, yaw)), 0.3);
    for (k, spread, ll) in [(-1.5, -0.32, 1.35), (-0.5, -0.1, 1.85), (0.5, 0.1, 1.85), (1.5, 0.32, 1.35)] {
        let d = (ff + ss * spread).unit();
        let r = c + ss * k * 1.0 * s + ff * 0.3 * s;
        let kn = r + d * ll * 0.45 * s + UP * 1.3 * s;
        let tip = r + d * ll * s + UP * (0.62 - curl) * s;
        f.add(Cone(r + UP * 0.95 * s, kn, 0.8 * s, 0.86 * s), 0.1);
        f.add(Cone(kn, tip, 0.86 * s, 0.76 * s), 0.06);
        let cl = tip + d * 0.4 * s + UP * 0.22 * s;
        let rt = cfg.pick(0.22, 0.4);
        f.add(
            loft::cord(&[cl, cl + d * 0.85 * s + UP * 0.05, cl + d * 1.4 * s - UP * 0.75 * s], &[0.36, rt.max(0.33), rt]),
            0.04,
        );
    }
}

/// Snarling macaque in the frame L (x its left, -y toward the nose).
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let tr = cfg.pick(0.18, 0.3);
    f.add(ll.ell(v(0.0, 0.5, 0.55), v(2.0, 2.0, 1.95), M3::ID), 0.5); // cranium
    f.add(ll.ell(v(0.0, -0.9, 0.0), v(1.62, 1.0, 1.65), M3::ID), 0.35); // bare face
    let up = ll.r.0[2];
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| (ll.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                row(-0.8, -0.35, 1.4, 0.95, 0.75),
                row(-2.0, -0.45, 1.24, 0.85, 0.6),
                row(-2.9, -0.55, 1.1, 0.72, 0.5),
                row(-3.3, -0.6, 0.85, 0.55, 0.42),
            ],
            up,
            12,
        ),
        0.35,
    );
    // lower jaw dropped wide
    let jt = Local { c: ll.p(v(0.0, -0.35, -0.95)), r: ll.r * rot(40.0, 0.0, 0.0), s: ll.s };
    let jp = |y: f64, z: f64, w: f64, a: f64, b: f64| (jt.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                jp(0.3, 0.0, 1.35, 0.4, 0.85),
                jp(-1.1, -0.15, 1.22, 0.36, 0.86),
                jp(-2.2, -0.15, 1.05, 0.36, 0.84),
                jp(-2.85, -0.1, 0.78, 0.32, 0.66),
            ],
            up,
            12,
        ),
        0.3,
    );
    f.sub(jt.ell(v(0.0, -1.4, 0.38), v(0.74, 1.15, 0.2), M3::ID), 0.08);
    f.sub(ll.ell(v(0.0, -1.9, -1.12), v(0.78, 1.15, 0.3), M3::ID), 0.08);
    f.sub(ll.cone(v(0.0, -0.7, -1.2), v(0.0, -2.1, -1.6), 0.5, 0.62), 0.12);
    f.add(
        Loft::new(
            &[(v(0.0, -0.4, 0.0), 0.42), (v(0.0, -1.3, 0.26), 0.54), (v(0.0, -2.1, 0.3), 0.52), (v(0.0, -2.5, 0.22), 0.36)]
                .into_iter()
                .map(|(q, w)| (jt.p(q), 0.33 * ll.s, w * ll.s, w * ll.s))
                .collect::<Vec<_>>(),
            ll.r.0[0],
            12,
        )
        .blade(0.0),
        0.04,
    );
    // brow: one heavy bar, drawn down to the root of the nose
    f.add(
        loft::cord(
            &[
                v(-1.62, -1.15, 0.95),
                v(-1.05, -1.8, 1.2),
                v(-0.4, -2.05, 0.98),
                v(0.0, -2.05, 0.8),
                v(0.4, -2.05, 0.98),
                v(1.05, -1.8, 1.2),
                v(1.62, -1.15, 0.95),
            ]
            .into_iter()
            .map(|q| ll.p(q))
            .collect::<Vec<_>>(),
            &[0.3, 0.4, 0.36, 0.28, 0.36, 0.4, 0.3],
        ),
        0.15,
    );
    f.add(ll.cone(v(0.0, -1.85, 0.6), v(0.0, -3.15, 0.12), 0.26, 0.34), 0.15); // bridge of the nose
    for x in [-0.24, 0.0, 0.24] {
        // frown
        f.sub(ll.cone(v(x, -2.42, 0.95), v(x * 1.4, -2.1, 1.35), 0.09, 0.05), 0.05);
    }
    for sx in [-1.0, 1.0] {
        // eye: socket, ball, pupil, lids and the pouch under it
        let e = v(sx * 0.74, -1.62, 0.46);
        let a = v(sx * 0.22, -1.0, 0.02).unit();
        f.sub(ll.ell(e + a * 0.34, v(0.58, 0.42, 0.5), M3::ID), 0.1);
        f.add(ll.sphere(e + a * 0.04, 0.52), 0.0);
        f.sub(ll.sphere(e + a * 0.6, 0.18), 0.03);
        f.add(
            loft::cord(
                &[v(-sx * 0.5, -0.33, 0.02), v(-sx * 0.1, -0.5, 0.4), v(sx * 0.34, -0.33, 0.36), v(sx * 0.55, 0.0, 0.0)]
                    .into_iter()
                    .map(|q| ll.p(e + q))
                    .collect::<Vec<_>>(),
                &[0.13, 0.17, 0.17, 0.13],
            ),
            0.04,
        );
        f.add(
            loft::cord(
                &[v(-sx * 0.46, -0.38, -0.12), v(0.0, -0.44, -0.44), v(sx * 0.47, -0.2, -0.32)]
                    .into_iter()
                    .map(|q| ll.p(e + q))
                    .collect::<Vec<_>>(),
                &[0.12, 0.15, 0.12],
            ),
            0.04,
        );
        // cheekbone and the snarl folds from nose to jaw
        f.add(ll.cone(v(sx * 1.35, -0.95, 0.1), v(sx * 0.9, -1.75, -0.12), 0.34, 0.26), 0.2);
        for j in 0..3 {
            let y = -2.95 + 0.42 * j as f64;
            f.sub(
                loft::cord(
                    &[v(0.34, 0.0, 0.2 - 0.03 * j as f64), v(0.78, 0.12, 0.02), v(1.06, 0.26, -0.32), v(1.2, 0.4, -0.68)]
                        .into_iter()
                        .map(|V3([x, dy, z])| ll.p(v(sx * x, y + dy, z)))
                        .collect::<Vec<_>>(),
                    &[0.07, 0.12, 0.12, 0.06],
                ),
                0.06,
            );
        }
        // lips curled back off the teeth
        f.add(
            loft::cord(
                &[
                    v(sx * 1.18, -0.8, -1.12),
                    v(sx * 1.2, -1.6, -0.9),
                    v(sx * 1.12, -2.5, -0.92),
                    v(sx * 0.75, -3.2, -0.86),
                    v(0.0, -3.42, -0.8),
                ]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
                &[0.2, 0.22, 0.22, 0.22, 0.2],
            ),
            0.08,
        );
        f.add(
            loft::cord(
                &[
                    vec![ll.p(v(sx * 1.18, -0.8, -1.12))],
                    [v(sx * 1.1, -1.2, 0.22), v(sx * 0.98, -2.1, 0.22), v(sx * 0.62, -2.78, 0.2), v(0.0, -2.98, 0.18)]
                        .into_iter()
                        .map(|q| jt.p(q))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
                &[0.25, 0.28, 0.28, 0.28, 0.28],
            ),
            0.08,
        );
        // nostril
        f.add(ll.ell(v(sx * 0.3, -3.2, 0.0), v(0.32, 0.28, 0.25), M3::ID), 0.08);
        f.sub(ll.ell(v(sx * 0.29, -3.5, 0.0), v(0.14, 0.2, 0.12), rot(0.0, sx * 25.0, 0.0)), 0.03);
        // teeth: long canines, incisors, cheek teeth
        f.add(
            loft::cord(
                &[ll.p(v(sx * 0.76, -2.92, -0.85)), ll.p(v(sx * 0.8, -3.02, -1.45)), ll.p(v(sx * 0.76, -2.85, -2.15))],
                &[0.33, 0.3, tr],
            ),
            0.03,
        );
        f.add(
            loft::cord(
                &[jt.p(v(sx * 0.58, -2.5, 0.15)), jt.p(v(sx * 0.62, -2.6, 0.7)), jt.p(v(sx * 0.6, -2.45, 1.2))],
                &[0.31, 0.29, tr],
            ),
            0.03,
        );
        for x in [0.15, 0.44] {
            f.add(ll.cone(v(sx * x, -3.16, -0.85), v(sx * x, -3.18, -1.28), 0.17, 0.14), 0.02);
            f.add(jt.cone(v(sx * x * 0.8, -2.68, 0.2), v(sx * x * 0.8, -2.7, 0.55), 0.15, 0.13), 0.02);
        }
        for y in [-2.3, -1.85, -1.4] {
            f.add(ll.cone(v(sx * 0.92, y, -0.9), v(sx * 0.9, y, -1.32), 0.2, 0.14), 0.03);
            f.add(jt.cone(v(sx * 0.82, y + 0.25, 0.15), v(sx * 0.82, y + 0.25, 0.55), 0.19, 0.14), 0.03);
        }
        // ear: a thick round shell with a rolled rim
        let ee = Local { c: ll.p(v(sx * 2.0, 0.0, 0.75)), r: ll.r * rot(0.0, 0.0, sx * 32.0), s: ll.s };
        f.add(ee.ell(v(sx * 0.35, 0.0, 0.1), v(0.72, 0.32, 0.86), M3::ID), 0.12);
        f.sub(ee.ell(v(sx * 0.42, -0.36, 0.1), v(0.42, 0.25, 0.55), M3::ID), 0.06);
        f.add(ee.ell(v(sx * 0.12, -0.2, -0.12), v(0.17, 0.2, 0.26), M3::ID), 0.06);
    }
}

/// Viper head, jaws open, in the frame L (-y forward).
fn snake_head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let tr = cfg.pick(0.18, 0.3);
    let up = ll.r.0[2];
    let row = |qq: &Local, y: f64, z: f64, w: f64, a: f64, b: f64| (qq.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                row(ll, 0.7, 0.0, 0.75, 0.6, 0.6),
                row(ll, -0.3, 0.05, 1.22, 0.7, 0.45),
                row(ll, -1.2, 0.05, 1.05, 0.66, 0.32),
                row(ll, -2.2, 0.0, 0.76, 0.5, 0.3),
                row(ll, -2.75, -0.05, 0.5, 0.36, 0.26),
            ],
            up,
            16,
        ),
        0.2,
    );
    let jt = Local { c: ll.p(v(0.0, 0.0, -0.3)), r: ll.r * rot(42.0, 0.0, 0.0), s: ll.s };
    f.add(
        Loft::new(
            &[
                row(&jt, 0.5, 0.0, 0.8, 0.34, 0.5),
                row(&jt, -0.8, -0.05, 0.92, 0.32, 0.52),
                row(&jt, -1.8, 0.0, 0.66, 0.32, 0.48),
                row(&jt, -2.4, 0.05, 0.44, 0.3, 0.38),
            ],
            up,
            14,
        ),
        0.12,
    );
    f.sub(jt.ell(v(0.0, -1.2, 0.3), v(0.5, 0.95, 0.12), M3::ID), 0.05);
    f.sub(ll.ell(v(0.0, -1.4, -0.36), v(0.55, 1.0, 0.14), M3::ID), 0.05);
    f.add(
        loft::cord(
            &[v(0.0, -0.6, 0.1), v(0.0, -1.6, 0.42), v(0.0, -2.6, 0.5), v(0.0, -3.1, 0.3)]
                .into_iter()
                .map(|q| jt.p(q))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.48); 4],
        ),
        0.04,
    );
    for sx in [-1.0, 1.0] {
        // brow
        f.add(
            loft::cord(
                &[v(sx * 0.42, -1.95, 0.38), v(sx * 0.7, -1.25, 0.62), v(sx * 0.95, -0.4, 0.5)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.18, 0.22, 0.18],
            ),
            0.08,
        );
        f.sub(ll.sphere(v(sx * 0.95, -1.3, 0.22), 0.36), 0.06);
        f.add(ll.sphere(v(sx * 0.78, -1.28, 0.22), 0.33), 0.0);
        f.sub(ll.ell(v(sx * 1.12, -1.32, 0.22), v(0.12, 0.06, 0.2), M3::ID), 0.02);
        f.sub(ll.sphere(v(sx * 0.3, -2.95, 0.12), 0.11), 0.03);
        f.add(
            loft::cord(
                &[ll.p(v(sx * 0.42, -2.2, -0.15)), ll.p(v(sx * 0.45, -2.35, -0.7)), ll.p(v(sx * 0.43, -2.12, -1.25))],
                &[0.3, 0.28, tr],
            ),
            0.03,
        );
        for j in 0..5 {
            // plates over the crown
            f.add(
                ll.ell(
                    v(sx * (0.24 + 0.05 * (j % 2) as f64), 0.3 - 0.52 * j as f64, 0.68 - 0.02 * j as f64 * j as f64),
                    v(0.25, 0.32, 0.1),
                    M3::ID,
                ),
                0.03,
            );
        }
    }
}

/// Demon end-tile of the ridge, facing -y.
fn onigawara(cfg: &Cfg, f: &mut Field, ll: &Local) {
    f.add(ll.cuboid(v(0.0, 0.1, -0.35), v(1.55, 0.42, 1.75), 0.35, M3::ID), 0.05);
    f.add(ll.ell(v(0.0, 0.1, 1.0), v(1.35, 0.5, 1.15), M3::ID), 0.15);
    f.add(ll.ell(v(0.0, -0.3, 0.1), v(1.12, 0.55, 1.15), M3::ID), 0.1);
    f.sub(ll.ell(v(0.0, -0.95, -0.62), v(0.68, 0.45, 0.3), M3::ID), 0.06); // mouth
    f.add(ll.ell(v(0.0, -0.95, 0.02), v(0.36, 0.32, 0.28), M3::ID), 0.06);
    for sx in [-1.0, 1.0] {
        f.add(ll.cone(v(sx * 0.15, -0.8, 0.45), v(sx * 0.85, -0.55, 0.85), 0.2, 0.24), 0.06);
        f.add(ll.sphere(v(sx * 0.46, -0.68, 0.36), 0.25), 0.02);
        f.add(
            loft::cord(
                &[v(sx * 0.55, -0.1, 1.2), v(sx * 0.95, -0.2, 1.75), v(sx * 0.8, -0.2, 2.35)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.36, 0.34, cfg.pick(0.33, 0.45)],
            ),
            0.08,
        );
        f.add(ll.cone(v(sx * 0.42, -0.72, -0.4), v(sx * 0.42, -0.85, -0.85), 0.2, 0.15), 0.02);
        f.add(
            loft::cord(
                &[v(sx * 0.9, -0.35, -0.8), v(sx * 1.45, -0.3, -1.1), v(sx * 1.75, -0.2, -0.65), v(sx * 1.4, -0.3, -0.45)]
                    .into_iter()
                    .map(|q| ll.p(q))
                    .collect::<Vec<_>>(),
                &[0.34, 0.34, 0.32, 0.32],
            ),
            0.05,
        );
    }
}

/// Both slopes of the roof: stepped pan tiles, rolls of round cover tiles, and the stacked ridge.
fn tiles(f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3 + Copy + Send + Sync + 'static, r_top: f64, seed: u64) {
    let n = Noise2::new(0.7, seed);
    let (p, c0) = (2.3, 1.75); // spacing of the rolls, exposed length of a tile
    let fn_ = move |at: V3| {
        let z = at[2] - vv(0.0, 0.0, 0.0)[2];
        let a = at[0].abs();
        let q = at[1] - p * (at[1] / p).round_ties_even();
        let s = (a - 0.4) / c0;
        let step = s - s.floor(); // each course is highest at its lower edge
        let pan = roof(a) + 0.2 * step - 0.13 + 0.12 * (q.abs() / (p / 2.0) - 1.0).powi(2);
        let r2 = (a + 0.55) / (c0 * 1.25);
        let joint = r2 - r2.floor();
        let rad = 0.56 + 0.07 * smoothstep(0.72, 0.84, joint) - 0.09 * (-((joint - 0.02) / 0.05).powi(2)).exp();
        let roll = q.hypot((z - roof(a) - 0.02) * 0.95) - rad;
        let d = ((z - pan) * 0.9).min(roll);
        let layers = if (modulo(z / 0.42, 1.0) - 0.5).abs() > 0.36 { 0.09 } else { 0.0 }; // courses of flat ridge tiles
        let ridge = (a - 0.98 + layers).max(z - RIDGE + 0.55).max(at[1].abs() - 9.6);
        let cy = modulo(at[1] + 0.6, 2.4);
        let cap = (at[0].hypot(z - RIDGE + 0.72) - 0.76 + 0.1 * (-((cy - 1.2) / 0.1).powi(2)).exp()).max(at[1].abs() - 9.6);
        let d = d.min(ridge.min(cap));
        let d = d.max(at[1].abs() - 9.7);
        smax(d + 0.025 * n.at(at[0], at[1]), at[0].hypot(at[1]) - (r_top - 0.6), 0.1)
    };
    f.add(Func(fn_, vv(-r_top, -r_top, -0.6), vv(r_top, r_top, RIDGE + 0.4)), 0.0);
}

/// Cloud head: a bossed puff with a spiral wound into its outer face.
fn scroll(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, r: f64, hand: f64, turn: f64, k: f64) {
    let nrm = nrm.unit();
    let e1 = UP.cross(nrm).unit();
    let e2 = nrm.cross(e1);
    let pitch = cfg.pick(0.95, 1.25);
    let fn_ = move |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let [u, vv, w] = [e1, e2, nrm].map(|a| (0..3).map(|i| d[i] * a[i]).sum::<f64>());
        let rr = (u * u + vv * vv).sqrt();
        let body = (((rr / r).powi(2) + (w / (0.72 * r)).powi(2) + 1e-06).sqrt() - 1.0) * 0.72 * r;
        let ph = rr / pitch - hand * vv.atan2(u) / (2.0 * PI) + turn;
        let g = (ph - ph.round_ties_even()).abs() * pitch;
        let cut = (-(g / cfg.pick(0.17, 0.22)).powi(2)).exp()
            * smoothstep(0.0, 0.3 * r, w)
            * smoothstep(r * 1.02, r * 0.86, rr)
            * smoothstep(0.1, 0.35, rr);
        (body + 0.24 * cut) * 0.85
    };
    f.add(Func(fn_, c - V3::splat(r * 1.05), c + V3::splat(r * 1.05)), k);
}

fn cloud(cfg: &Cfg, f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3 + Copy + Send + Sync + 'static, seed: u64) {
    let mut rng = Rng::new(seed);
    // low bank all the way round the eaves, open over the end-tile and where the tiles run out to the sides
    for (i, (deg, rad, z, r)) in [
        (-66.0_f64, 10.0_f64, 1.0_f64, 1.75_f64),
        (-48.0, 9.7, 1.5, 2.1),
        (-29.0, 10.2, 0.8, 1.5),
        (24.0, 10.3, 0.8, 1.45),
        (42.0, 9.9, 1.3, 1.95),
        (62.0, 9.9, 1.7, 2.1),
        (82.0, 10.1, 1.2, 1.8),
        (100.0, 10.0, 1.7, 1.95),
        (119.0, 9.7, 2.0, 2.3),
        (140.0, 9.8, 1.6, 2.1),
        (160.0, 10.3, 0.8, 1.5),
        (208.0, 10.3, 0.8, 1.5),
        (227.0, 9.9, 1.4, 2.0),
        (246.0, 10.0, 1.0, 1.75),
    ]
    .into_iter()
    .enumerate()
    {
        let a = deg.to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        scroll(
            cfg,
            f,
            vv(o[0] * rad, o[1] * rad, z),
            o + UP * 0.75,
            r,
            if i % 2 == 1 { 1.0 } else { -1.0 },
            rng.uniform(0.0, 1.0),
            0.12,
        );
    }
    // the arm of cloud it is stepping out of: up from behind on its right, along the flank
    for (pts, rs) in [
        (vec![vv(-6.6, 8.2, 1.2), vv(-7.0, 6.0, 3.2), vv(-6.4, 3.4, 4.6), vv(-6.6, 1.0, 5.0)], vec![1.5, 1.4, 1.25, 1.05]),
        (vec![vv(-4.6, 9.2, 2.0), vv(-5.2, 8.2, 4.2), vv(-5.8, 6.4, 5.6), vv(-6.8, 5.0, 6.2)], vec![1.4, 1.3, 1.15, 0.95]),
        (vec![vv(6.4, 8.0, 1.2), vv(7.0, 6.0, 2.8), vv(7.4, 3.8, 3.4), vv(7.6, 2.2, 3.2)], vec![1.4, 1.25, 1.05, 0.9]),
    ] {
        f.add(loft::cord(&pts, &rs), 0.35);
    }
    for (q, nrm, r, h) in [
        (v(-6.9, 1.0, 5.1), v(-1.0, -0.35, 0.3), 1.6, 1.0),
        (v(-7.1, 4.9, 6.5), v(-1.0, 0.1, 0.35), 1.65, -1.0),
        (v(-7.6, 5.6, 3.5), v(-1.0, 0.4, 0.2), 1.7, 1.0),
        (v(-5.3, 8.6, 4.3), v(-0.6, 1.0, 0.3), 1.75, -1.0),
        (v(-7.6, 2.9, 3.7), v(-1.0, 0.0, 0.2), 1.3, -1.0),
        (v(7.7, 2.3, 3.2), v(1.0, -0.25, 0.4), 1.5, -1.0),
        (v(7.7, 5.4, 3.0), v(1.0, 0.4, 0.4), 1.75, 1.0),
    ] {
        scroll(cfg, f, vv(q[0], q[1], q[2]), nrm, r, h, 0.3, 0.12);
    }
}

/// Yorimasa's arrow, driven through a tile on its left.
fn arrow(cfg: &Cfg, f: &mut Field, vv: impl Fn(f64, f64, f64) -> V3 + Copy + Send + Sync + 'static) {
    let (a, d) = (vv(6.3, -5.2, roof(6.3) - 0.3), v(0.1, -0.36, 1.0).unit());
    let r = cfg.pick(0.42, 0.55);
    f.add(Cone(a, a + d * 9.2, r, r), 0.05);
    f.add(Cone(a + d * 9.0, a + d * 9.5, r * 1.2, r * 1.2), 0.03); // nock
    f.sub(Cone(a + d * 9.85 - v(0.8, 0.0, 0.0), a + d * 9.85 + v(0.8, 0.0, 0.0), 0.17, 0.17), 0.02);
    let s = d.cross(v(0.3, 1.0, 0.0)).unit();
    for i in 0..3 {
        let q = 2.0 * PI * i as f64 / 3.0 + 0.4;
        let o = s * q.cos() + d.cross(s) * q.sin();
        let th = cfg.pick(0.23, 0.38);
        let w = d.cross(o);
        let ll = vec![[5.7, 0.2], [6.4, 0.42], [7.4, 0.62], [8.5, 0.66], [8.75, 0.5]];
        f.add(
            Loft::new(&ll.iter().copied().map(|[t, h]| (a + d * t + o * (r + 0.4 * h), th, h, h)).collect::<Vec<_>>(), o, 14)
                .blade(0.0),
            0.05,
        );
        for t in arange(6.5, 8.6, 0.5).collect::<Vec<_>>() {
            let c = a + d * t + o * (r + 0.1);
            for sg in [-1.0, 1.0] {
                f.sub(Cone(c + w * sg * (th + 0.13), c + o * 1.1 + d * 0.55 + w * sg * (th + 0.1), 0.1, 0.1), 0.03);
            }
        }
    }
    for t in [5.5, 8.95] {
        f.add(Cone(a + d * t, a + d * (t + 0.3), r + 0.12, r + 0.12), 0.03);
    }
}

/// Tapered tiger stripes cut across the legs. bones: (a, b, radius, spacing, phase).
fn stripes(f: &mut Field, bones: &[(V3, V3, f64, f64, f64)], amp: f64) {
    for &(a, b, rad, sp, ph) in bones {
        let (ax, ll) = ((b - a).unit(), (b - a).len());
        let s = ax.cross(v(0.0, -1.0, 0.2)).unit(); // sideways
        let front = s.cross(ax);
        let pad = V3::splat(rad + 0.4);
        f.map_box(a.min(b) - pad, a.max(b) + pad, |p, d| {
            if d.abs() >= 0.4 {
                return d;
            }
            let p = p - a;
            let t = p.dot(ax);
            let th = p.dot(front).atan2(p.dot(s).abs()); // 0 at the side, +-90 degrees front and back
            let q = (t + 0.2 * (2.6 * th + 1.1 * t + ph).sin() + 0.3 * th.abs()) / sp + ph;
            let i = q.round_ties_even();
            let odd = modulo(i, 2.0);
            let half = (0.23 - 0.05 * odd) * (1.25 - (th - 0.55 * (2.0 * odd - 1.0)).abs() / 1.35).clamp(0.0, 1.0);
            if half <= 0.04 {
                return d;
            }
            let along = smoothstep(-0.2, 0.3, t) * smoothstep(ll + 0.2, ll - 0.3, t);
            d + amp * smoothstep(half + 0.06, half - 0.1, (q - i).abs()) * smoothstep(rad + 0.3, rad, (p - ax * t).len()) * along
        });
    }
}

/// Round loft with overlapping keeled scales above and broad scutes below.
struct Snake {
    body: Loft,
    /// Center, side, up and distance from the root, along the line.
    line: Vec<(V3, V3, V3, f64)>,
    amp: f64,
}

impl Snake {
    fn new(cfg: &Cfg, rows: &[loft::Row], n: usize) -> Snake {
        let body = Loft::new(rows, v(1.0, 0.12, 0.0), n).cap(1.0);
        // carry the 'above' direction along the line, starting at the back of the root
        let (mut up, mut s) = (v(0.0, 0.95, -0.3), 0.0);
        let mut line: Vec<(V3, V3, V3, f64)> = Vec::new();
        for i in 0..n {
            let q = body.station(i as f64 / (n - 1) as f64);
            up = (up - q.t * up.dot(q.t)).unit();
            s += line.last().map_or(0.0, |l| (q.c - l.0).len());
            line.push((q.c, q.t.cross(up), up, s));
        }
        Snake { body, line, amp: cfg.pick(0.17, 0.12) }
    }
}

impl Prim for Snake {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.body.bbox();
        (lo - V3::splat(0.15), hi + V3::splat(0.15))
    }
    fn at(&self, p: V3) -> f64 {
        let d = self.body.at(p);
        if d.abs() >= 0.5 {
            return d;
        }
        let (mut best, mut s, mut a) = (f64::INFINITY, 0.0, 0.0);
        for w in self.line.windows(2) {
            let ba = w[1].0 - w[0].0;
            let t = ((p - w[0].0).dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
            let q = p - w[0].0 - ba * t;
            if q.dot(q) < best {
                (best, s, a) = (q.dot(q), w[0].3 + t * (w[1].3 - w[0].3), q.dot(w[0].1).atan2(q.dot(w[0].2)));
            }
        }
        let (around, pitch) = (13.0, 0.78);
        let mut h = 0.0_f64;
        for k in [0.0, 0.5] {
            // two staggered lattices; every scale is highest at its free, pointed end
            let u = a / (2.0 * PI) * around - k;
            let u = u - u.round_ties_even();
            let w = (s / pitch - k).rem_euclid(1.0);
            let edge = 0.62 * (1.0 - w).sqrt() * (w * 4.0 + 0.4).min(1.0);
            h = h.max((0.35 + 0.65 * w) * smoothstep(edge, edge - 0.17, u.abs()));
        }
        let scute = 0.35 + 0.65 * (s / (pitch * 1.05)).rem_euclid(1.0);
        let belly = smoothstep(2.25, 2.45, a.abs());
        d - (self.amp * (h * (1.0 - belly) + scute * belly) - 0.05)
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1153;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.095, 0.095));
    let mut rng = Rng::new(seed);
    let vv = move |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-rr - 0.1, -rr - 0.1, hh - 0.6), v(rr + 0.1, rr + 0.1, hh + 23.5), h);
    // a tanuki's barrel: round, deep in the belly, rump high
    let barrel = Loft::new(
        &[
            (vv(0.0, 6.3, 11.6), 1.4, 1.3, 1.6),
            (vv(0.0, 4.6, 12.1), 2.6, 2.1, 2.6),
            (vv(0.0, 1.8, 12.0), 3.0, 2.1, 3.2),
            (vv(0.0, -1.2, 11.7), 3.1, 2.2, 3.4),
            (vv(0.0, -3.7, 11.8), 2.75, 2.4, 3.1),
            (vv(0.0, -5.6, 12.1), 2.1, 2.0, 2.4),
        ],
        v(0.0, 0.0, 1.0),
        30,
    );
    f.add(&barrel, 0.0);
    let neck = Loft::new(
        &[(vv(0.0, -4.0, 12.4), 2.2, 2.0, 2.5), (vv(-0.1, -5.8, 12.8), 2.0, 1.8, 2.2), (vv(-0.2, -7.4, 13.0), 1.8, 1.6, 1.9)],
        v(0.0, 0.0, 1.0),
        12,
    );
    f.add(&neck, 0.8);
    // legs: one fore paw on the ridge, the rest on the tiles
    let foot = |x: f64| roof(x) + 0.25;
    let fore = Pair([
        [vv(-2.0, -4.6, 11.4), vv(-2.7, -4.7, 8.5), vv(-0.8, -6.0, 6.5), vv(-0.2, -6.9, RIDGE - 0.05)],
        [vv(2.0, -4.4, 11.3), vv(3.6, -2.9, 8.0), vv(3.7, -5.0, 4.7), vv(3.8, -6.0, foot(3.8))],
    ]);
    let hind = Pair([
        [vv(-1.8, 4.6, 11.5), vv(-3.5, 3.1, 7.6), vv(-3.5, 7.0, 5.4), vv(-3.7, 6.4, foot(3.7))],
        [vv(1.8, 4.2, 11.5), vv(3.7, 1.9, 7.8), vv(3.6, 5.5, 5.2), vv(3.8, 4.5, foot(3.8))],
    ]);
    let mut bones = Vec::new();
    for sx in [-1.0, 1.0] {
        let [sh, el, wr, pa] = fore[sx];
        f.add(loft::muscle(barrel.surf(0.8, 25.0, sx, -0.6), sh + v(sx * 0.3, 0.0, -0.4), 0.85, 1.6, 0.62), 0.45);
        f.add(loft::muscle(sh + v(0.0, -0.4, 0.4), el, 1.2, 1.45, 0.75), 0.4);
        f.add(loft::muscle(barrel.surf(0.66, 85.0, sx, -0.5), el + v(0.0, 0.5, 0.2), 0.85, 1.15, 0.6), 0.4);
        f.add(Sphere(el + v(0.0, 0.35, 0.1), 0.8), 0.3);
        f.add(Cone(el, wr, 1.1, 0.82), 0.3);
        f.add(loft::muscle(el, el + (wr - el) * 0.8, 1.15, 1.25, 0.58), 0.3);
        paw(cfg, &mut f, wr, pa, if sx > 0.0 { sx * 6.0 } else { 4.0 }, 0.63, 0.0);
        bones.push((sh, el, 1.9, 0.95, 0.2));
        bones.push((el, wr, 1.6, 0.85, 0.6));
        let [hp, st, ho, pa] = hind[sx];
        f.add(loft::muscle(hp + v(0.0, 0.5, 0.8), st + v(0.0, 0.3, 0.1), 1.5, 2.15, 0.62), 0.55);
        f.add(loft::muscle(hp + v(0.0, 1.2, 0.0), st + (ho - st) * 0.45 + v(0.0, 0.4, 0.4), 1.0, 1.15, 0.6), 0.4);
        f.add(Sphere(st, 1.0), 0.4);
        f.add(Cone(st, ho, 1.05, 0.7), 0.3);
        f.add(loft::muscle(st + v(sx * 0.1, 0.2, 0.1), st + (ho - st) * 0.7, 0.95, 1.2, 0.6), 0.3);
        f.add(Cone(ho + (st - ho) * 0.5 + v(0.0, 0.8, 0.5), ho + v(0.0, 0.5, 0.35), 0.38, 0.42), 0.2);
        f.add(Ellipsoid(ho, v(0.7, 0.8, 0.85), M3::ID), 0.2);
        let w = pa + v(0.0, 0.45, 1.35);
        f.add(Cone(ho, w, 0.74, 0.76), 0.2);
        paw(cfg, &mut f, w, pa, sx * 6.0, 0.63, 0.0);
        bones.push((hp, st, 2.5, 1.05, 0.35));
        bones.push((st, ho, 1.7, 0.9, 0.1));
        bones.push((ho, w, 1.1, 0.8, 0.5));
    }
    // short fur, then the stripes
    let grain = Noise3::new(0.36, seed);
    let amp = cfg.pick(0.06, 0.04);
    f.ripple(0.3, |p| amp * grain.at(v(p[0], 0.22 * (0.6 * p[1] - 0.8 * p[2]), 0.8 * p[1] + 0.6 * p[2])));
    stripes(&mut f, &bones, cfg.pick(0.15, 0.15));
    // the coat
    let tuft =
        |f: &mut Field, rng: &mut Rng, o: V3, nrm: V3, flow: V3, ll: f64, w: f64, lift: f64, t: f64, droop: f64, k: f64| {
            let nrm = nrm.unit();
            let o = (0..3).fold(o, |o, _| o - nrm * f.sample(o).clamp(-0.2, 0.7)); // root it on the surface
            let flow = (flow - nrm * flow.dot(nrm)).unit();
            let d = (flow + nrm * lift + V3(std::array::from_fn(|_| rng.uniform(-0.12, 0.12)))).unit();
            let b = (flow - nrm * 0.15 + v(0.0, 0.0, -droop) + V3(std::array::from_fn(|_| rng.uniform(-0.14, 0.14)))).unit();
            f.add(
                hair(
                    cfg,
                    o - nrm * 0.15,
                    d,
                    ll * rng.uniform(0.85, 1.2),
                    w * rng.uniform(0.85, 1.15),
                    d.cross(nrm),
                    b,
                    t,
                    8,
                    rng.uniform(0.03, 0.09) * rng.choice(&[-1.0, 1.0]),
                ),
                k,
            );
        };
    let on = |lf: &Loft, t: f64, ang: f64, sx: f64| {
        let a = lf.surf(t, ang, sx, 0.0);
        (a, (lf.surf(t, ang, sx, 0.5) - a).unit(), lf.station(t).t)
    };
    for (i, t) in linspace(0.03, 0.97, 19).enumerate() {
        // tail to neck, each row over the one behind it
        let hi = if t < 0.93 { 172.0 } else { 100.0 };
        for sx in [-1.0, 1.0] {
            for ang in arange(7.0 + 7.0 * (i % 2) as f64, hi, 14.5).collect::<Vec<_>>() {
                if (60.0 < ang && ang < 128.0) && (t < 0.33 || 0.7 < t) {
                    // shoulder and thigh stay short and striped
                    continue;
                }
                let (o, nr, tt) = on(&barrel, t, ang, sx);
                let a = ang.to_radians();
                tuft(
                    &mut f,
                    &mut rng,
                    o,
                    nr,
                    -tt + v(0.0, 0.0, -0.75 * a.sin()),
                    1.75 + (if ang > 135.0 { 0.5 } else { 0.0 }),
                    0.46,
                    if ang > 25.0 { 0.3 } else { 0.5 },
                    0.29,
                    0.2 + (if ang > 135.0 { 0.4 } else { 0.0 }),
                    0.07,
                );
            }
        }
    }
    for (i, t) in linspace(0.05, 0.95, 6).enumerate() {
        // mane over the neck and brisket
        for sx in [-1.0, 1.0] {
            for ang in arange(8.0 + 8.0 * (i % 2) as f64, 176.0, 17.0).collect::<Vec<_>>() {
                let (o, nr, tt) = on(&neck, t, ang, sx);
                tuft(
                    &mut f,
                    &mut rng,
                    o,
                    nr,
                    -tt + v(0.0, 0.0, -0.8 * ang.to_radians().sin()),
                    2.1 + (if ang > 120.0 { 0.5 } else { 0.0 }),
                    0.5,
                    0.45,
                    0.29,
                    0.3,
                    0.07,
                );
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // where the coat gives way to the legs; breeches
        let (sh, hp, ho) = (fore[sx][0], hind[sx][0], hind[sx][2]);
        for row in [0.0, 1.0] {
            for j in 0..5 {
                let (y, z) = (0.85 * (j as f64 + 0.5 * row), 0.75 * row + rng.uniform(-0.25, 0.25));
                tuft(
                    &mut f,
                    &mut rng,
                    sh + v(sx * 1.4, -1.7 + y, 0.5 - 0.12 * j as f64 + z),
                    v(sx, -0.3 + 0.14 * j as f64, 0.2),
                    v(0.0, 0.9, -0.9),
                    1.9,
                    0.5,
                    0.2,
                    0.29,
                    0.3,
                    0.07,
                );
                tuft(
                    &mut f,
                    &mut rng,
                    hp + v(sx * 1.5, -1.8 + y, 0.8 + z),
                    v(sx, -0.2 + 0.12 * j as f64, 0.3),
                    v(0.0, 0.9, -0.9),
                    1.9,
                    0.5,
                    0.2,
                    0.29,
                    0.3,
                    0.07,
                );
            }
        }
        for j in 0..2 {
            for x in [-0.6, 0.0, 0.6] {
                tuft(
                    &mut f,
                    &mut rng,
                    hp + (ho - hp) * (0.08 + 0.15 * j as f64 + (if x == 0.0 { 0.06 } else { 0.0 })) + v(x, 1.2, 0.3),
                    v(x * 0.6, 1.0, 0.1),
                    v(0.0, 0.1, -1.0),
                    1.7,
                    0.52,
                    0.12,
                    0.29,
                    0.0,
                    0.07,
                );
            }
        }
    }
    // the snake: up from the rump, over the back and out past the left shoulder
    let w = |x: f64, y: f64, z: f64, r: f64| (vv(x, y, z), r, r, r);
    f.add(
        Snake::new(
            cfg,
            &[
                w(0.0, 4.8, 12.2, 1.35),
                w(0.0, 7.2, 13.0, 1.35),
                w(-0.3, 9.1, 14.8, 1.3),
                w(-0.7, 9.3, 17.4, 1.25),
                w(-0.4, 7.3, 19.2, 1.2),
                w(0.9, 4.7, 18.9, 1.12),
                w(2.2, 2.7, 17.4, 1.05),
                w(3.3, 0.8, 16.9, 0.98),
                w(3.9, -1.0, 17.7, 0.9),
                w(4.0, -2.3, 18.5, 0.82),
            ],
            70,
        ),
        0.12,
    );
    for i in 0..14 {
        // tufts closing over its root
        let a = 2.0 * PI * i as f64 / 14.0;
        let o = vv(0.0, 6.2, 12.5) + v(a.cos(), -0.35 * a.sin(), a.sin()) * 1.45;
        tuft(&mut f, &mut rng, o, v(a.cos(), 0.0, a.sin()), v(0.0, 1.0, 0.3), 1.6, 0.42, 0.25, 0.29, 0.0, 0.07);
    }
    // roof, cloud, arrow
    tiles(&mut f, vv, r_top, seed + 3);
    onigawara(cfg, &mut f, &Local { c: vv(0.0, -9.9, 2.35), r: M3::ID, s: 0.92 });
    cloud(cfg, &mut f, vv, seed);
    arrow(cfg, &mut f, vv);
    // both heads, on this grid and once more on finer ones
    let hl = Local { c: vv(-0.35, -8.0, 13.5), r: rot(0.0, 0.0, -12.0) * rot(6.0, 0.0, 0.0) * rot(0.0, -5.0, 0.0), s: 1.0 };
    let sl = Local { c: vv(4.05, -3.2, 18.95), r: rot(0.0, 0.0, 8.0) * rot(12.0, 0.0, 0.0), s: 1.0 };
    let face = |g: &mut Field| {
        let mut st = Rng::new(seed + 9);
        head(cfg, g, &hl);
        for (ring, (n, rx, rz, y, ll, back)) in
            [(16, 1.62, 1.72, -0.95, 1.7, 0.7), (18, 1.95, 2.0, -0.2, 2.1, 1.3), (18, 2.05, 2.05, 0.8, 2.0, 2.6)]
                .into_iter()
                .enumerate()
        {
            for j in 0..n {
                // ruff: rings of locks fanning back from the face
                let a = 2.0 * PI * (j as f64 + 0.5 * (ring % 2) as f64) / n as f64;
                let (c, s) = (a.cos(), a.sin());
                if (s < -0.45 && ring == 0) || (s.abs() < 0.42 && ring == 1 && s > -0.1) {
                    // leave the jaw and the ears free
                    continue;
                }
                let e = v(c, 0.0, s);
                let d = (e * 0.9 + v(0.0, back, 0.0)).unit();
                g.add(
                    hair(
                        cfg,
                        hl.p(v(c * rx, y, 0.35 + s * rz)),
                        hl.r * d,
                        ll * st.uniform(0.85, 1.15),
                        0.52,
                        hl.r * v(-s, 0.0, c),
                        hl.r * (e * 0.35 + v(0.0, 1.0, -0.4)).unit(),
                        0.29,
                        8,
                        0.05 * st.choice(&[-1.0, 1.0]),
                    ),
                    0.06,
                );
            }
        }
    };
    let serpent = |g: &mut Field| snake_head(cfg, g, &sl);
    type Boxed<'a> = (&'a Local, V3, V3, &'a dyn Fn(&mut Field));
    let boxes: [Boxed; 2] =
        [(&hl, v(-2.75, -4.1, -4.1), v(2.75, -0.15, 2.55), &face), (&sl, v(-1.6, -3.9, -3.0), v(1.6, 0.3, 1.2), &serpent)];
    let mut fine: Vec<(Field, &Local, V3, V3)> = Vec::new();
    for (ll, lo, hi, model) in boxes {
        let e = (hi - lo) / 2.0;
        let reach = V3(std::array::from_fn(|i| (0..3).map(|k| (ll.r.0[k][i] * e[k]).abs()).sum::<f64>() * ll.s + 0.3));
        let c = ll.p((lo + hi) / 2.0);
        let mut g = f.refined(c - reach, c + reach, cfg.vox(0.06));
        model(&mut g);
        fine.push((g, ll, lo, hi));
    }
    face(&mut f);
    serpent(&mut f);
    if cfg.fdm {
        for g in [&mut f].into_iter().chain(fine.iter_mut().map(|g| &mut g.0)) {
            g.map(|_, d| d - 0.07);
        }
    }
    f.map(|p, d| d.max((hh - 0.55 - p[2]).max(if p[2] < hh + 0.6 { p[0].hypot(p[1]) - (r_top - 0.15) } else { -9.0 })));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (rr - 0.12)));
    // fill air pockets that do not join the outside
    for g in [&mut f].into_iter().chain(fine.iter_mut().map(|g| &mut g.0)) {
        g.fill_voids();
    }
    let head_top = hl.p(v(0.0, 0.5, 2.5))[2] - hh;
    let mut m = f.to_solid()?;
    for (g, ll, lo, hi) in &fine {
        let cut = |e: f64| {
            let (size, c, [x, y, z]) = ((*hi - *lo) * ll.s + V3::splat(2.0 * e), ll.p((*lo + *hi) / 2.0), ll.r.0);
            let m = [x, y, z, c];
            Manifold::cube(size[0], size[1], size[2], true).transform(&std::array::from_fn(|i| m[i / 3][i % 3]))
        };
        m = m.difference(&cut(-0.02)).union(&g.to_solid()?.intersection(&cut(0.0)));
    }
    let m = largest(m.simplify(cfg.vox(0.005)));
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}
