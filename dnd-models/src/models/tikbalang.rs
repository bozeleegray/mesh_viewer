//! Tikbalang, Medium, 25 mm base: the tall, horse-headed trickster spirit of Philippine folklore that makes travellers
//! walk in circles. It sits in a balete tree with a cigar, its knees level with its shoulders, crooking a finger at
//! whoever is on the path. The last one left a salakot behind.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::common;
use crate::kits::monster::loft::Loft;
use crate::kits::monster::loft::cord as lcord;
use crate::kits::monster::loft::curve3;
use crate::kits::monster::loft::lock;
use crate::kits::monster::loft::muscle;
use crate::mesh::no_specks;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const PEL: V3 = v(-0.8, 2.0, 8.9);
const WAIST: V3 = v(-0.8, 1.9, 11.4);
const CHEST: V3 = v(-0.9, 0.7, 14.4);
const NECK: V3 = v(-1.0, -0.2, 17.2);
const POLL: V3 = v(-1.2, -1.2, 22.0);
const HIP: Pair<V3> = Pair([v(-2.4, 1.5, 9.0), v(0.8, 1.5, 9.0)]);
const KNEE: Pair<V3> = Pair([v(-7.0, -1.6, 17.8), v(5.0, -2.2, 17.6)]);
const HOCK: Pair<V3> = Pair([v(-6.0, -1.7, 6.6), v(4.4, -1.9, 7.4)]);
const FET: Pair<V3> = Pair([v(-5.6, -5.0, 2.0), v(4.6, -5.0, 2.9)]);
const SHO: Pair<V3> = Pair([v(-3.5, 0.0, 16.4), v(1.6, -0.1, 16.3)]);
const ELB: Pair<V3> = Pair([v(-7.4, -3.0, 19.4), v(5.6, -3.2, 19.3)]);
const WRI: Pair<V3> = Pair([v(-7.6, -6.3, 15.0), v(7.7, -5.0, 22.6)]);
const TREE: V3 = v(4.7, 5.7, 0.0);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    head_top: f64,
}

/// `loft.cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> impl Prim + 'static {
    lcord(pts, &rs.iter().map(|&r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

fn torso_ops(cfg: &Cfg, u: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let mut o = Vec::<Op>::new();
    o.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = u(PEL - v(0.0, 0.0, 0.8));
                    [q0[0], q0[1], q0[2], 1.7, 1.2, 1.3]
                },
                {
                    let q0 = u(PEL + v(0.0, 0.0, 0.6));
                    [q0[0], q0[1], q0[2], 1.85, 1.3, 1.25]
                },
                {
                    let q0 = u(WAIST);
                    [q0[0], q0[1], q0[2], 1.3, 1.0, 1.05]
                },
                {
                    let q0 = u(CHEST - v(0.0, 0.1, 1.2));
                    [q0[0], q0[1], q0[2], 1.95, 1.4, 1.5]
                },
                {
                    let q0 = u(CHEST + v(0.0, -0.2, 0.7));
                    [q0[0], q0[1], q0[2], 2.2, 1.55, 1.6]
                },
                {
                    let q0 = u(NECK - v(0.0, -0.2, 0.7));
                    [q0[0], q0[1], q0[2], 1.7, 1.1, 1.0]
                },
            ],
            Some(v(0.0, 1.0, 0.3)),
            16,
        ),
        0.0,
    ));
    // neck: deep and arched like a horse's
    o.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = u(NECK + v(0.0, 0.5, -1.4));
                    [q0[0], q0[1], q0[2], 1.3, 1.5, 1.3]
                },
                {
                    let q0 = u(NECK + v(0.0, 0.3, 0.8));
                    [q0[0], q0[1], q0[2], 0.98, 1.45, 1.2]
                },
                {
                    let q0 = u(NECK + v(-0.05, -0.1, 2.9));
                    [q0[0], q0[1], q0[2], 0.85, 1.4, 1.15]
                },
                {
                    let q0 = u(POLL + v(0.0, 0.1, -0.6));
                    [q0[0], q0[1], q0[2], 0.85, 1.2, 1.1]
                },
            ],
            Some(v(0.0, 1.0, 0.2)),
            14,
        ),
        0.7,
    ));
    for s in [-1.0, 1.0] {
        o.push(add(muscle(u(NECK + v(s * 0.6, -0.4, -0.8)), u(POLL + v(s * 0.55, -0.5, -1.6)), 0.36, 0.5, 0.5), 0.25));
        o.push(add(
            cord(
                cfg,
                &[u(NECK + v(s * 0.3, -1.1, -1.4)), u(NECK + v(s * 1.4, -0.9, -0.95)), u(SHO[s] + v(0.0, -0.4, 0.5))],
                &[0.3, 0.3, 0.36],
            ),
            0.15,
        )); // collar bone
        o.push(add(Ellipsoid(u(CHEST + v(s * 1.25, 1.35, 1.0)), v(0.9, 0.4, 1.4), rot(12.0, s * -14.0, s * 12.0)), 0.3)); // shoulder blade
        o.push(add(muscle(u(CHEST + v(s * 0.4, -1.5, 0.9)), u(SHO[s] + v(0.0, -0.5, -0.4)), 0.8, 0.4, 0.55), 0.4)); // pectoral
        for i in 0..4 {
            // ribs, sloping down to the front
            let z = 0.55 - 0.72 * i as f64;
            let (r, dep) = (2.12 - 0.13 * i as f64, 1.5 - 0.09 * i as f64);
            let mut pts: Vec<V3> = Vec::new();
            for mut a in linspace(80.0, -62.0, 8) {
                a = a.to_radians();
                pts.push(u(CHEST + v(s * r * a.cos(), 0.0 + 0.16 * i as f64 + dep * a.sin(), z - 0.45 * (1.0 - a.sin()))));
            }
            o.push(add(lcord(&pts, &vec![0.24; 8]), 0.14));
        }
        o.push(add(Ellipsoid(u(PEL + v(s * 1.45, -0.75, 1.1)), v(0.55, 0.5, 0.6), M3::ID), 0.4)); // hip bone
    }
    let sp = curve3(
        &[
            u(PEL + v(0.0, 1.2, 0.4)),
            u(WAIST + v(0.0, 1.0, 0.0)),
            u(CHEST + v(0.0, 1.5, -0.4)),
            u(CHEST + v(0.0, 1.45, 1.6)),
            u(NECK + v(0.0, 1.6, 0.0)),
        ],
        13,
    );
    for q in sp {
        o.push(add(Ellipsoid(q, v(0.36, 0.42, 0.33), M3::ID), 0.16));
    }
    o.push(sub(lcord(&[u(WAIST + v(0.0, -1.15, 1.2)), u(WAIST + v(0.0, -1.2, -0.6))], &[0.13, 0.13]), 0.3));
    // legs
    for s in [-1.0, 1.0] {
        let [h, k, c, t] = [HIP, KNEE, HOCK, FET].map(|d| u(d[s]));
        let m = h + (k - h) * 0.45;
        o.push(add(
            Loft::new(
                &vec![
                    [h[0], h[1], h[2], 1.35, 1.3, 1.3],
                    {
                        let q0 = h + (k - h) * 0.3 + v(0.0, 0.0, -0.25);
                        [q0[0], q0[1], q0[2], 1.2, 1.15, 1.35]
                    },
                    [m[0], m[1], m[2], 1.0, 0.95, 1.2],
                    {
                        let q0 = h + (k - h) * 0.8;
                        [q0[0], q0[1], q0[2], 0.68, 0.7, 0.8]
                    },
                    [k[0], k[1], k[2], 0.72, 0.74, 0.74],
                ],
                Some(v(0.0, -0.5, 1.0)),
                14,
            ),
            0.5,
        ));
        o.push(add(Sphere(k + v(0.0, -0.12, 0.2), 0.86), 0.3)); // knee cap
        o.push(add(
            cord(
                cfg,
                &[h + (k - h) * 0.25 + v(0.0, -0.8, 0.6), h + (k - h) * 0.6 + v(0.0, -0.6, 0.45), k + v(0.0, -0.4, 0.4)],
                &[0.3, 0.36, 0.28],
            ),
            0.3,
        ));
        // shin: calf at the top, tendon down to the point of the hock
        let d = c - k;
        o.push(add(
            Loft::new(
                &vec![
                    [k[0], k[1], k[2], 0.72, 0.7, 0.72],
                    {
                        let q0 = k + d * 0.2;
                        [q0[0], q0[1], q0[2], 0.78, 0.72, 1.12]
                    },
                    {
                        let q0 = k + d * 0.42;
                        [q0[0], q0[1], q0[2], 0.64, 0.62, 0.92]
                    },
                    {
                        let q0 = k + d * 0.75;
                        [q0[0], q0[1], q0[2], 0.48, 0.5, 0.52]
                    },
                    [c[0], c[1], c[2], 0.56, 0.6, 0.62],
                ],
                Some(v(0.0, -1.0, 0.0)),
                16,
            ),
            0.25,
        ));
        o.push(add(
            cord(
                cfg,
                &[k + d * 0.4 + v(0.0, 0.8, 0.0), k + d * 0.75 + v(0.0, 0.62, 0.0), c + v(0.0, 0.85, 0.45)],
                &[0.24, 0.26, 0.36],
            ),
            0.18,
        ));
        o.push(add(Ellipsoid(c + v(0.0, 0.45, 0.15), v(0.5, 0.72, 0.66), M3::ID), 0.25));
        let e = t - c;
        o.push(add(
            Loft::new(
                &vec![
                    [c[0], c[1], c[2], 0.56, 0.6, 0.6],
                    {
                        let q0 = c + e * 0.3;
                        [q0[0], q0[1], q0[2], 0.44, 0.46, 0.5]
                    },
                    {
                        let q0 = c + e * 0.75;
                        [q0[0], q0[1], q0[2], 0.42, 0.44, 0.5]
                    },
                    [t[0], t[1], t[2], 0.58, 0.6, 0.64],
                ],
                Some(v(0.0, -0.7, 0.7)),
                10,
            ),
            0.2,
        ));
        // pastern and hoof
        let b = t + v(0.0, -0.75, -0.85);
        o.push(add(cord(cfg, &[t, b], &[0.52, 0.6]), 0.15));
        let z0 = t[2] - 1.95;
        let hoof = move |p: V3| {
            let z = p[2] - z0;
            let y = p[1] - b[1] + 0.33 * z;
            let rr = ((p[0] - b[0]).powi(2) + (y / 1.12).powi(2)).sqrt();
            let d = rr - (1.22 - 0.27 * z);
            smax(d, (z - 0.7).abs() - 0.75, 0.15) * 0.85
        };
        o.push(add(Func(hoof, v(b[0] - 1.6, b[1] - 1.9, z0 - 0.1), v(b[0] + 1.5, b[1] + 1.6, z0 + 1.6)), 0.05));
    }
    // arms
    for s in [-1.0, 1.0] {
        let [a, e, w] = [SHO, ELB, WRI].map(|d| u(d[s]));
        let (d, g) = (e - a, w - e);
        o.push(add(Ellipsoid(a + v(s * 0.1, 0.0, 0.1), v(1.0, 0.95, 1.0), M3::ID), 0.5));
        o.push(add(
            Loft::new(
                &vec![
                    [a[0], a[1], a[2], 0.85, 0.85, 0.85],
                    {
                        let q0 = a + d * 0.4;
                        [q0[0], q0[1], q0[2], 0.62, 0.78, 0.7]
                    },
                    {
                        let q0 = a + d * 0.75;
                        [q0[0], q0[1], q0[2], 0.5, 0.52, 0.55]
                    },
                    [e[0], e[1], e[2], 0.56, 0.56, 0.56],
                ],
                Some(v(0.0, 0.0, 1.0)),
                10,
            ),
            0.35,
        ));
        o.push(add(Sphere(e + v(0.0, 0.1, 0.18), 0.58), 0.2));
        o.push(add(
            Loft::new(
                &vec![
                    [e[0], e[1], e[2], 0.55, 0.55, 0.55],
                    {
                        let q0 = e + g * 0.25;
                        [q0[0], q0[1], q0[2], 0.62, 0.62, 0.72]
                    },
                    {
                        let q0 = e + g * 0.6;
                        [q0[0], q0[1], q0[2], 0.44, 0.46, 0.5]
                    },
                    [w[0], w[1], w[2], 0.42, 0.42, 0.42],
                ],
                Some(v(0.0, 0.0, 1.0)),
                12,
            ),
            0.22,
        ));
        o.push(add(cord(cfg, &[e + g * 0.3 + v(s * 0.35, 0.0, 0.35), e + g * 0.9 + v(s * 0.12, 0.0, 0.3)], &[0.24, 0.2]), 0.18));
        o.push(add(Sphere(w + v(s * 0.3, 0.0, 0.12), cfg.pick(0.3, 0.4)), 0.15));
    }
    o
}

/// Long hand from the wrist w along d; back: direction of the back of the hand; s: side (thumb toward -s in the
/// frame). curls: for the four fingers from the index, degrees each joint bends to the palm.
fn hand_ops(cfg: &Cfg, w: V3, d: V3, back: V3, s: f64, curls: [f64; 4], spread: f64, l: f64) -> Vec<Op> {
    let mut o = Vec::<Op>::new();
    let d = d.unit();
    let back = (back - d * back.dot(d)).unit();
    let q = d.cross(back).unit() * s; // toward the little finger
    let m = M3([q, d, back]);
    o.push(add(Ellipsoid(w + d * 0.95 * l, v(0.95, 1.2 * l, 0.42), m), 0.25));
    for i in 0..4 {
        let x = (i as f64 - 1.5) * cfg.pick(0.6, 0.72);
        let p = w + d * (1.75 - 0.08 * (i as f64 - 1.0).abs()) * l + q * x;
        o.push(add(Sphere(p + back * 0.12, 0.36), 0.12)); // knuckle
        let yaw = ((i as f64 - 1.5) * spread).to_radians();
        let f0 = d * yaw.cos() + q * yaw.sin();
        let (mut pts, mut ang) = (vec![p], 0.0);
        for (j, ln) in [1.35, 1.0, 0.75].into_iter().enumerate() {
            ang += (curls[i] * (if j == 0 { 0.8 } else { 1.0 })).to_radians();
            pts.push(
                pts[pts.len() - 1]
                    + (f0 * ang.cos() - back * ang.sin()) * ln * l * (if [1, 2].contains(&i) { 1.0 } else { 0.88 }),
            );
        }
        for j in 0..3 {
            o.push(add(Cone(pts[j], pts[j + 1], cfg.pick(0.33 - 0.015 * j as f64, 0.52), cfg.pick(0.31, 0.5)), 0.04));
        }
        for j in [1, 2] {
            o.push(add(Sphere(pts[j] + back * 0.04, cfg.pick(0.37, 0.54)), 0.05));
        }
        o.push(add(Cone(pts[3], pts[3] + (pts[3] - pts[2]).unit() * 0.55, 0.32, cfg.pick(0.2, 0.42)), 0.02)); // nail
    }
    let t0 = w + d * 0.6 * l - q * 0.75;
    let t1 = t0 + (d * 0.75 - q * 0.65 - back * 0.25) * l;
    let t2 = t1 + (d * 0.95 - q * 0.05 - back * 0.45) * l;
    o.push(add(cord(cfg, &[t0, t1, t2], &[0.42, 0.36, 0.3]), 0.15));
    o
}

fn head_ops(cfg: &Cfg, l: Local) -> Vec<Op> {
    let mut o = Vec::<Op>::new();
    let p = |q: V3| l.p(q);
    let up = l.r * v(0.0, 0.0, 1.0);
    o.push(add(l.ball(v(0.0, -0.8, -0.35), v(1.3, 1.6, 1.3)), 0.0));
    o.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = p(v(0.0, -0.6, -0.4));
                    [q0[0], q0[1], q0[2], 1.15, 1.15, 1.3]
                },
                {
                    let q0 = p(v(0.0, -2.0, -0.45));
                    [q0[0], q0[1], q0[2], 1.12, 0.98, 1.1]
                },
                {
                    let q0 = p(v(0.0, -3.8, -0.85));
                    [q0[0], q0[1], q0[2], 0.76, 0.78, 0.6]
                },
                {
                    let q0 = p(v(0.0, -5.4, -1.2));
                    [q0[0], q0[1], q0[2], 0.8, 0.74, 0.5]
                },
                {
                    let q0 = p(v(0.0, -6.5, -1.45));
                    [q0[0], q0[1], q0[2], 0.86, 0.68, 0.5]
                },
            ],
            Some(up),
            14,
        ),
        0.4,
    ));
    // lower jaw, dropped
    o.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = p(v(0.0, -0.9, -1.7));
                    [q0[0], q0[1], q0[2], 0.95, 0.7, 0.8]
                },
                {
                    let q0 = p(v(0.0, -2.6, -2.35));
                    [q0[0], q0[1], q0[2], 0.7, 0.5, 0.6]
                },
                {
                    let q0 = p(v(0.0, -4.5, -3.0));
                    [q0[0], q0[1], q0[2], 0.6, 0.4, 0.45]
                },
                {
                    let q0 = p(v(0.0, -5.7, -3.3));
                    [q0[0], q0[1], q0[2], 0.7, 0.36, 0.5]
                },
            ],
            Some(up),
            12,
        ),
        0.3,
    ));
    o.push(add(l.ball(v(0.0, -5.7, -3.65), v(0.55, 0.6, 0.4)), 0.2)); // chin
    for s in [-1.0, 1.0] {
        o.push(add(l.ball(v(s * 0.72, -1.25, -1.5), v(0.55, 1.35, 1.35)), 0.25)); // cheek disc
        o.push(add(
            lcord(&[p(v(s * 1.0, -1.9, -0.75)), p(v(s * 1.0, -3.0, -1.0)), p(v(s * 0.78, -4.0, -1.2))], &[0.3, 0.28, 0.16]),
            0.18,
        )); // facial crest
        o.push(add(l.ball(v(s * 0.62, -6.35, -1.15), v(0.5, 0.7, 0.6)), 0.2)); // nostril wing
        o.push(sub(l.ell(v(s * 1.0, -6.6, -1.05), v(0.42, 0.36, 0.34), rot(25.0, 0.0, s * 20.0)), 0.08));
        o.push(sub(
            lcord(&[p(v(s * 0.85, -3.4, -0.35)), p(v(s * 0.88, -4.6, -0.65)), p(v(s * 0.8, -5.6, -0.7))], &[0.1, 0.2, 0.12]),
            0.35,
        )); // beside the nasal bone
        // eye
        let e = v(s * 1.08, -1.75, 0.05);
        o.push(sub(l.ball(e + v(s * 0.1, 0.85, 0.35), v(0.35, 0.5, 0.35)), 0.3)); // hollow above it
        o.push(sub(l.ball(e + v(s * 0.15, 0.0, 0.0), v(0.42, 0.68, 0.5)), 0.15));
        o.push(add(l.sphere(e, 0.5), 0.0));
        o.push(add(
            lcord(
                &[
                    p(e + v(s * 0.05, 0.75, -0.05)),
                    p(e + v(s * 0.34, 0.25, 0.42)),
                    p(e + v(s * 0.3, -0.35, 0.4)),
                    p(e + v(s * -0.02, -0.85, -0.1)),
                ],
                &[0.2, 0.27, 0.27, 0.16],
            ),
            0.08,
        ));
        o.push(add(
            lcord(
                &[p(e + v(s * 0.05, 0.7, -0.1)), p(e + v(s * 0.28, 0.0, -0.45)), p(e + v(s * -0.02, -0.8, -0.15))],
                &[0.15, 0.2, 0.14],
            ),
            0.08,
        ));
        if !cfg.fdm {
            o.push(sub(l.sphere(e + v(s * 0.52, -0.12, -0.02), 0.17), 0.03));
        }
        // ear: a leaf with a hollow front, pricked
        let (a, b, c) = (v(s * 0.72, 0.0, 0.7), v(s * 1.15, 0.15, 1.9), v(s * 1.05, 0.0, 3.3));
        o.push(add(
            Loft::new(
                &vec![
                    {
                        let q0 = p(a);
                        [q0[0], q0[1], q0[2], 0.42, 0.45, 0.45]
                    },
                    {
                        let q0 = p(b);
                        [q0[0], q0[1], q0[2], cfg.pick(0.42, 0.55), 0.66, 0.66]
                    },
                    {
                        let q0 = p(b + (c - b) * 0.55);
                        [q0[0], q0[1], q0[2], cfg.pick(0.36, 0.52), 0.48, 0.48]
                    },
                    {
                        let q0 = p(c);
                        [q0[0], q0[1], q0[2], cfg.pick(0.28, 0.5), 0.28, 0.28]
                    },
                ],
                Some(l.r * v(1.0, 0.0, 0.0)),
                12,
            )
            .cap(1.0),
            0.15,
        ));
        o.push(sub(
            lcord(
                &[p(a + v(s * 0.1, -0.42, 0.5)), p(b + v(0.0, -0.5, 0.0)), p(b + (c - b) * 0.6 + v(0.0, -0.42, 0.0))],
                &[0.14, 0.27, 0.1],
            ),
            0.08,
        ));
    }
    // lips drawn back, gums and teeth
    let n = cfg.choose(5, 4);
    for row in [0.0, 1.0] {
        let (base_y, base_z) = if row == 0.0 { (-6.75, -1.95) } else { (-5.98, -2.98) };
        for i in 0..n {
            // incisors round the front of the jaw
            let t = (i as f64 - (n as f64 - 1.0) / 2.0) / ((n as f64 - 1.0) / 2.0);
            let x = 0.7 * (t * 1.25).sin();
            let y = base_y + 0.62 * (1.0 - (t * 1.25).cos());
            o.push(add(
                l.cuboid(
                    v(x, y + 0.25, base_z + (if row == 0.0 { 0.0 } else { 0.05 })),
                    v(cfg.pick(0.2, 0.27), 0.36, 0.42),
                    0.07,
                    rot(0.0, 0.0, (t * 0.9).to_degrees()),
                ),
                0.0,
            ));
        }
        for s in [-1.0, 1.0] {
            // cheek teeth showing where the lip is pulled up
            for j in 0..cfg.choose(4, 0) {
                let y = -5.6 + 0.62 * j as f64;
                let z = if row == 0.0 { -1.8 + 0.1 * j as f64 } else { -2.75 + 0.21 * j as f64 };
                o.push(add(l.cuboid(v(s * (0.56 + 0.02 * j as f64), y, z), v(0.3, 0.29, 0.34), 0.07, M3::ID), 0.0));
            }
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(
            lcord(
                &[
                    p(v(s * 0.25, -7.05, -1.55)),
                    p(v(s * 0.72, -6.6, -1.6)),
                    p(v(s * 0.85, -5.6, -1.45)),
                    p(v(s * 0.82, -4.2, -1.3)),
                    p(v(s * 0.85, -2.95, -1.6)),
                ],
                &[0.24, 0.27, 0.22, 0.22, 0.2],
            ),
            0.12,
        ));
        o.push(add(
            lcord(
                &[
                    p(v(s * 0.2, -6.25, -3.4)),
                    p(v(s * 0.62, -5.8, -3.35)),
                    p(v(s * 0.72, -4.4, -2.85)),
                    p(v(s * 0.85, -2.95, -1.85)),
                ],
                &[0.24, 0.25, 0.22, 0.2],
            ),
            0.12,
        ));
    }
    o.push(add(
        Loft::new(
            &vec![
                {
                    let q0 = p(v(0.0, -2.8, -2.1));
                    [q0[0], q0[1], q0[2], 0.4, 0.3, 0.4]
                },
                {
                    let q0 = p(v(0.0, -4.4, -2.55));
                    [q0[0], q0[1], q0[2], 0.42, 0.25, 0.4]
                },
                {
                    let q0 = p(v(0.0, -5.4, -2.75));
                    [q0[0], q0[1], q0[2], 0.38, 0.24, 0.35]
                },
            ],
            Some(up),
            8,
        ),
        0.05,
    )); // tongue
    o
}

fn mane_ops(cfg: &Cfg, uu: &dyn Fn(V3) -> V3, l: Local, rng: &mut Rng) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let p = |q: V3| l.p(q);
    let crest = curve3(
        &[
            p(v(0.0, -0.6, 1.0)),
            p(v(0.0, 0.6, 0.7)),
            uu(NECK + v(-0.05, 1.35, 2.7)),
            uu(NECK + v(0.0, 1.7, 0.8)),
            uu(NECK + v(0.0, 1.75, -1.2)),
            uu(CHEST + v(0.0, 1.6, 0.6)),
        ],
        15,
    );
    for (i, q) in crest[1..].iter().copied().enumerate() {
        let u = i as f64 / 13.0;
        for s in [-1.0, 1.0] {
            let j = V3(std::array::from_fn(|_| rng.uniform(-1.0, 1.0)));
            let d = v(s * (0.75 + 0.2 * j[0]), 0.75, 0.35);
            ops.push(add(
                lock(
                    cfg,
                    q + v(s * 0.12, -0.25, 0.0),
                    d,
                    3.1 - 0.7 * u + 0.5 * j[1],
                    0.55,
                    v(0.1 * j[2], 0.75, 0.5),
                    v(s * 0.15, 0.55, -1.0),
                    0.34,
                    11,
                    0.1,
                ),
                0.06,
            ));
        }
        if i % 2 == 0 {
            // standing row over the parting
            ops.push(add(
                lock(
                    cfg,
                    q,
                    v(0.2 * rng.uniform(-1.0, 1.0), 0.8, 0.9),
                    2.0,
                    0.5,
                    v(0.0, 0.6, -0.8),
                    v(0.0, 1.0, -0.5),
                    0.34,
                    11,
                    0.1,
                ),
                0.08,
            ));
        }
    }
    for x in [-0.35, 0.05, 0.4] {
        // forelock
        ops.push(add(
            lock(
                cfg,
                p(v(x * 0.6, -0.2, 1.0)),
                l.r * v(x * 0.5, -1.0, 0.45),
                2.2,
                0.42,
                l.r * v(1.0, 0.1, 0.0),
                l.r * v(x * 0.3, -0.7, -1.0),
                0.34,
                11,
                0.1,
            ),
            0.06,
        ));
    }
    // the three spines
    let tip = cfg.pick(0.3, 0.5);
    for (i, (k, ln, x)) in [(2, 4.4, 0.1), (5, 5.0, -0.14), (8, 4.4, 0.12)].into_iter().enumerate() {
        let q = crest[k];
        let d = v(x, 0.95, 0.75 - 0.3 * i as f64).unit();
        let e = q + d * ln;
        ops.push(add(
            cord(cfg, &[q - d * 0.4, q + d * ln * 0.5 + v(0.0, 0.0, -0.15), e + v(0.0, 0.0, 0.1)], &[0.58, 0.48, tip]),
            0.05,
        ));
        for r in (if !cfg.fdm { vec![0.42, 0.6] } else { vec![] }).into_iter() {
            // quill bands
            ops.push(add(Ring(q + d * ln * r + v(0.0, 0.0, -0.14), d.unit(), 0.45, 0.13), 0.04));
        }
    }
    ops
}

/// Feathered fetlocks, and the tail over the back of the root.
fn fur_ops(cfg: &Cfg, u: &dyn Fn(V3) -> V3, rng: &mut Rng) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for s in [-1.0, 1.0] {
        let t = u(FET[s]);
        for a in linspace(-1.3, 1.3, 6) {
            // feathers lying down over the pastern
            let d = v(a.sin(), a.cos(), 0.0);
            ops.push(add(
                lock(
                    cfg,
                    t + d * 0.32 + v(0.0, 0.0, 0.55),
                    d * 0.35 + v(0.0, 0.0, -0.9),
                    2.0,
                    0.42,
                    v(a.cos(), -a.sin(), 0.0),
                    d * 0.25 + v(0.0, 0.0, -1.0),
                    0.34,
                    11,
                    0.1,
                ),
                0.1,
            ));
        }
    }
    let r = u(PEL + v(0.0, 1.4, -0.4));
    let dock = vec![r, r + v(-0.4, 1.4, 0.3), r + v(-0.8, 2.3, -0.8)];
    ops.push(add(cord(cfg, &dock, &[0.55, 0.5, 0.45]), 0.2));
    for i in 0..9 {
        let j = V3(std::array::from_fn(|_| rng.uniform(-1.0, 1.0)));
        let x = (i as f64 - 4.0) / 4.0;
        ops.push(add(
            lock(
                cfg,
                dock[1] + (dock[2] - dock[1]) * (i % 3) as f64 / 2.0,
                v(0.35 * x - 0.1, 0.8, -0.1),
                7.2 + 0.7 * j[0],
                0.72,
                v(1.0, 0.2 * j[1], 0.0),
                v(0.28 * x - 0.12, 0.35, -1.35),
                0.34,
                11,
                0.05,
            ),
            0.08,
        ));
    }
    ops
}

/// Bahag: twisted belt and a long woven flap falling over the root.
fn cloth_ops(cfg: &Cfg, u: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let mut o = Vec::<Op>::new();
    let c = u(PEL + v(0.0, 0.0, 1.25));
    let ring = linspace(0.0, 2.0 * PI, 19)
        .map(|a| c + v(1.95 * a.cos(), 1.32 * a.sin(), 0.12 * (2.0 * a).sin() - 0.25 * a.sin()))
        .collect::<Vec<_>>();
    o.push(add(cord(cfg, &ring, &vec![0.36; 19]), 0.05));
    o.push(add(Ellipsoid(c + v(0.0, -1.6, 0.1), v(0.6, 0.45, 0.45), M3::ID), 0.1));
    let t = cfg.pick(0.34, 0.55);
    let line = curve3(
        &[
            c + v(0.0, -1.5, 0.0),
            c + v(0.05, -2.15, -1.7),
            c + v(0.1, -2.7, -3.2),
            c + v(0.0, -2.75, -5.2),
            c + v(0.15, -3.0, -6.8),
        ],
        12,
    );
    let fl = Loft::new(
        &line
            .iter()
            .copied()
            .enumerate()
            .map(|(i, q)| [q[0], q[1], q[2], t, 1.0 + 0.045 * i as f64, 1.0 + 0.045 * i as f64])
            .collect::<Vec<_>>(),
        Some(v(1.0, 0.0, 0.0)),
        16,
    )
    .blade(0.0);
    let (x0, z0) = (c[0], c[2]);
    let amp = cfg.pick(0.09, 0.0);
    let weave = move |p: V3| {
        let (z, x) = (z0 - p[2], p[0] - x0);
        let band = (modulo(z, 2.3) - 1.15).abs() < 0.62;
        let zig = (modulo(x + 4.0, 1.0) - 0.5).abs() * 1.1 + (modulo(z, 2.3) - 1.15);
        let rel = if band { (zig * 2.0 * PI / 0.8).cos() } else { 0.4 * (z * 2.0 * PI / 0.52).cos() };
        amp * rel * ((1.0 - x.abs()) / 0.2).clamp(0.0, 1.0) // plain selvedge
    };
    o.push(add(Displace(fl, weave, 0.1), 0.04));
    let e = line[line.len() - 1];
    for i in 0..cfg.choose(5, 3) {
        // fringe
        let x = (i as f64 / (cfg.choose(5, 3) as f64 - 1.0) - 0.5) * 2.4;
        o.push(add(cord(cfg, &[e + v(x, 0.0, 0.1), e + v(x * 1.05, -0.1, -0.95)], &[0.32, 0.3]), 0.03));
    }
    // amulet
    let n = u(NECK);
    let pts = vec![
        n + v(-1.15, 0.2, 0.0),
        n + v(-0.85, -1.15, -1.1),
        n + v(0.0, -1.75, -2.2),
        n + v(0.85, -1.15, -1.1),
        n + v(1.15, 0.2, 0.0),
    ];
    o.push(add(cord(cfg, &curve3(&pts, 11), &[0.25; 11]), 0.05));
    let q = n + v(0.0, -1.95, -2.6);
    o.push(add(Ellipsoid(q, v(0.72, 0.36, 0.72), M3::ID), 0.05));
    if !cfg.fdm {
        o.push(sub(Ring(q + v(0.0, -0.36, 0.0), v(0.0, 1.0, 0.0), 0.42, 0.1), 0.03));
    }
    o
}

fn tree_ops(cfg: &Cfg, uu: &dyn Fn(V3) -> V3, rng: &mut Rng) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let bark = Noise3::new(1.3, 11);
    let fine = Noise3::new(0.5, 12);
    let skin = move |p: V3| 0.12 * bark.at(v(p[0], p[1], 0.35 * p[2])) + 0.12 * fine.at(v(p[0], p[1], 0.16 * p[2]));
    let add_ = |ops: &mut Vec<Op>, p: Box<dyn Prim>, k: f64| ops.push(add(Displace(p, skin.clone(), 0.2), k));
    add_(
        &mut ops,
        Box::new(Loft::new(
            &[(-0.5, 3.0), (4.0, 2.3), (10.0, 1.9), (16.0, 1.8), (23.0, 1.9)]
                .into_iter()
                .map(|(z, r)| {
                    let q0 = uu(TREE + v(0.0, 0.0, z));
                    [q0[0], q0[1], q0[2], r, r, r]
                })
                .collect::<Vec<_>>(),
            None,
            14,
        )),
        0.0,
    );
    // plaited roots: two families winding opposite ways, fusing where they cross
    for (fam, n, w) in [(1.0, 6, 1.5), (-1.0, 5, 1.9)] {
        for i in 0..n {
            let a0 = 2.0 * PI * i as f64 / n as f64 + (if fam < 0.0 { 0.4 } else { 0.0 });
            let j = rng.uniforms(-1.0, 1.0, 5);
            let top: f64 = 23.5;
            let mut rows: Vec<[f64; 6]> = Vec::new();
            for u in linspace(0.0, 1.0, 9) {
                let a = a0 + fam * w * u + 0.22 * (5.0 * u + 3.0 * j[1]).sin();
                let r = 2.05 + 1.3 * (1.0 - u).powi(3) + 0.15 * j[2];
                let rad = (if fam > 0.0 { 0.85 } else { 0.62 }) * (1.0 - 0.35 * u) * (1.0 + 0.15 * j[3]);
                let rad = rad.max(cfg.pick(0.4, 0.6));
                rows.push({
                    let q0 = uu(TREE + v(r * a.cos(), r * a.sin(), -0.3 + top * u));
                    [q0[0], q0[1], q0[2], rad, rad, rad]
                });
            }
            add_(&mut ops, Box::new(Loft::new(&rows, None, 26).cap(0.9)), 0.15);
        }
    }
    // snapped off above: a slanting break with splinters standing round it
    let c = uu(TREE + v(0.0, 0.0, 19.2));
    let jag = Noise3::new(1.25, 13);
    let snap = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        (c[2] + 0.45 * x + 0.35 * y + 1.7 * jag.at(v(p[0], p[1], 0.0 * p[2])) + 0.35 * x.hypot(y) - p[2]) * 0.5
    };
    ops.push(sub(Func(snap, c - v(4.0, 4.0, 5.0), c + v(4.0, 4.0, 6.0)), 0.1));
    // the seat: a buttress root arching out to the rim on its right
    let seat = [
        (TREE + v(-0.5, -0.5, 7.0), 1.5),
        (v(2.4, 4.2, 7.0), 1.5),
        (v(-0.8, 2.6, 6.2), 1.45),
        (v(-4.6, 2.2, 5.0), 1.3),
        (v(-7.8, 2.6, 2.7), 1.2),
        (v(-10.0, 3.2, 0.2), 1.1),
    ]
    .into_iter()
    .map(|(q, r)| {
        let q0 = uu(q);
        [q0[0], q0[1], q0[2], r, r * 1.05, r * 1.25]
    })
    .collect::<Vec<_>>();
    add_(&mut ops, Box::new(Loft::new(&seat, Some(v(0.0, 0.0, 1.0)), 18)), 0.5);
    let twist = |ph: f64| {
        seat.iter()
            .enumerate()
            .map(|(i, q)| v(q[0], q[1], q[2]) + v(0.0, (ph + 1.1 * i as f64).cos(), (ph + 1.1 * i as f64).sin()) * (q[3] * 0.95))
            .collect::<Vec<_>>()
    };
    for ph in [0.3, 2.4, 4.5] {
        add_(&mut ops, Box::new(cord(cfg, &twist(ph), &[0.6, 0.55, 0.5, 0.5, 0.45, 0.4])), 0.15);
    }
    // props dropping from the seat to the ground
    for (x, y, z, dx) in [(-0.4, 3.3, 5.6, 0.5), (-3.2, 2.9, 5.0, -0.5), (1.9, 3.6, 6.0, 0.3)] {
        add_(
            &mut ops,
            Box::new(cord(
                cfg,
                &[uu(v(x, y, z)), uu(v(x + dx, y + 0.2, z * 0.5)), uu(v(x + dx * 0.4, y - 0.3, -0.3))],
                &[0.6, 0.52, 0.75],
            )),
            0.25,
        );
    }
    // ground roots
    let roots: [(Vec<V3>, f64); 5] = [
        (vec![TREE + v(0.0, -2.5, 0.6), v(5.2, 1.0, 0.8), v(3.4, -2.5, 0.35), v(4.8, -6.0, 0.35), v(7.0, -8.8, -0.2)], 0.95),
        (vec![TREE + v(2.0, -1.5, 0.6), v(8.8, 1.5, 0.6), v(9.4, -2.0, 0.2), v(10.6, -4.5, -0.3)], 0.8),
        (vec![v(2.6, 4.0, 0.5), v(-1.0, 0.6, 0.5), v(-3.4, -2.8, 0.2), v(-6.6, -4.8, 0.1), v(-9.8, -6.0, -0.3)], 0.8),
        (vec![TREE + v(-2.0, 1.0, 0.8), v(0.0, 7.6, 0.6), v(-3.2, 7.8, 0.3), v(-6.0, 9.2, -0.3)], 0.8),
        (vec![v(-1.0, 0.6, 0.3), v(-1.6, -2.4, 0.2), v(-0.4, -4.8, -0.3)], 0.6),
    ];
    for (pts, r) in roots {
        let m = curve3(&pts.iter().map(|&p| uu(p)).collect::<Vec<_>>(), 9);
        add_(&mut ops, Box::new(cord(cfg, &m, &linspace(1.0, 0.55, 9).map(|t| r * t).collect::<Vec<_>>())), 0.3);
    }
    add_(&mut ops, Box::new(Ellipsoid(uu(v(4.7, -5.75, 0.1)), v(1.7, 1.7, 0.95), M3::ID)), 0.4); // burl under the left hoof
    // leafy twigs sprouting from the bark
    for (q, mut d, n) in [
        (TREE + v(0.3, -2.0, 16.6), v(0.35, -0.8, 0.5), 5),
        (TREE + v(2.0, -1.4, 11.5), v(0.75, -0.75, 0.5), 5),
        (TREE + v(0.4, 2.2, 14.0), v(-0.5, 0.75, 0.6), 5),
    ] {
        d = d.unit();
        let side = d.cross(v(0.0, 0.0, 1.0)).unit();
        let nrm = side.cross(d);
        let tw = curve3(&[uu(q) - d * 0.6, uu(q) + d * 1.0 + v(0.0, 0.0, 0.2), uu(q) + d * 2.3 + v(0.0, 0.0, 0.1)], n);
        ops.push(add(
            cord(cfg, &tw, &{
                let mut all: Vec<f64> = vec![0.42; n - 1];
                all.extend(vec![0.34]);
                all
            }),
            0.1,
        ));
        for i in 1..n {
            let sg = if i % 2 != 0 { 1.0 } else { -1.0 };
            let e = if i < n - 1 { (d * 0.65 + side * sg - nrm * 0.25).unit() } else { (d - nrm * 0.4).unit() };
            leaf(cfg, &mut ops, tw[i] + e * 0.95, e, nrm, 1.05);
        }
    }
    ops
}

/// Pointed oval leaf with a midrib.
fn leaf(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, along: V3, nrm: V3, l: f64) {
    let along = along.unit();
    let nrm = (nrm - along * nrm.dot(along)).unit();
    let m = M3([along.cross(nrm), along, nrm]);
    ops.push(add(Ellipsoid(c, v(0.62 * l, 1.15 * l, cfg.pick(0.44, 0.62)), m), 0.05));
    if !cfg.fdm {
        ops.push(sub(Cone(c - along * 0.9 * l + nrm * 0.5, c + along * 0.9 * l + nrm * 0.47, 0.13, 0.13), 0.05));
    }
}

/// Wide woven hat with a finial, lying tipped against the root.
fn salakot_ops(cfg: &Cfg, uu: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let p = uu(v(-0.6, -8.2, 1.15));
    let (u, vv, w) = frame(v(0.12, -0.62, 0.8).unit(), UP);
    let f = {
        let cfg = *cfg;
        move |q: V3| {
            let d = v(q[0] - p[0], q[1] - p[1], q[2] - p[2]);
            let [a, b, h] = [u, vv, w].map(|k| k[0] * d[0] + k[1] * d[1] + k[2] * d[2]);
            let r = a.hypot(b);
            let th = b.atan2(a);
            let rel =
                if !cfg.fdm { 0.08 * (r * 2.0 * PI / 0.72).cos() * (th * 9.0).cos() * (r - 0.5).clamp(0.0, 1.0) } else { 0.0 };
            smax((h - 1.55 * (1.0 - (r / 3.0).powf(1.25))) * 0.72 - rel * 0.8, smax(r - 2.95, -h - 0.35, 0.15), 0.18)
        }
    };
    let mut ops =
        vec![add(Func(f, p - V3::splat(3.2), p + V3::splat(3.2)), 0.03), add(Ring(p - w * 0.05, w.unit(), 2.85, 0.3), 0.05)];
    ops.push(add(Sphere(p + w * 1.75, 0.5), 0.1));
    ops.push(add(Cone(p + w * 1.7, p + w * 2.5, 0.36, cfg.pick(0.3, 0.5)), 0.05));
    ops.push(add(Ellipsoid(p - v(0.0, 0.0, 0.9), v(2.2, 2.0, 0.9), M3::ID), 0.1)); // earth under it
    ops
}

fn cigar_ops(cfg: &Cfg, c: V3, d: V3) -> Vec<Op> {
    let r = cfg.pick(0.42, 0.6);
    let d = d.unit();
    let (a, b) = (c - d * 1.3, c + d * 2.3);
    let mut o = Vec::<Op>::new();
    o.push(add(Cone(a, b, r * 0.9, r), 0.03));
    if !cfg.fdm {
        o.push(add(Ring(c - d * 0.6, d, r * 0.95, 0.13), 0.03));
    }
    o.push(add(Sphere(b + d * 0.1, r * 1.12), 0.04));
    o
}

/// Field.apply_ops with windows wide enough for the final growth, which would otherwise cut round tips off flat.
fn put(f: &mut Field, ops: &[Op]) {
    let boxes: Vec<_> = ops.iter().map(|o| o.prim.bbox()).collect();
    for (i, op) in ops.iter().enumerate() {
        let reach = (i + 1..ops.len()).filter(|&j| ops[j].k > 0.0).fold(0.0f64, |r, j| {
            let e = 1.5 * ops[j].k;
            let w = e + 2.0 * f.h + ops[j].prim.pad();
            let near = (0..3).all(|a| boxes[i].0[a] - e <= boxes[j].1[a] + w && boxes[i].1[a] + e >= boxes[j].0[a] - w);
            if near { r.max(ops[j].k) } else { r }
        });
        f.apply(&*op.prim, op.cut, op.k, reach.max(0.2));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1521;
    let mut st = State::default();
    let d = DIAM;
    let (rr, hh, _) = base_dims(d);
    let mut rng = Rng::new(seed);
    let u = |q: V3| q + v(0.0, 0.0, hh);
    let mut f = Field::new(v(-rr, -rr, hh - 0.7), v(rr, rr, hh + 30.5), cfg.vox(0.08));
    put(&mut f, &{
        let mut all: Vec<Op> = tree_ops(cfg, &u, &mut rng);
        all.extend(salakot_ops(cfg, &u));
        all
    });
    let mut gops: Vec<Op> = Vec::new();
    for _ in 0..16 {
        // fallen leaves
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(5.0, 10.6));
        let t = rng.uniform(0.0, 2.0 * PI);
        leaf(
            cfg,
            &mut gops,
            v(a.cos() * r, a.sin() * r, hh + 0.12),
            v(t.cos(), t.sin(), rng.uniform(-0.1, 0.25)),
            v(0.0, 0.0, 1.0),
            0.9,
        );
    }
    put(&mut f, &gops);
    // the figure on its own, so that it does not melt into the tree
    let mut w = f.like();
    put(&mut w, &torso_ops(cfg, &u));
    let (hide, streak) = (Noise3::new(0.8, seed), Noise3::new(0.33, seed + 1));
    w.map(|p, dist| {
        let b = dist.abs() < 0.4;
        if b { dist + (0.05 * hide.at(p) + 0.045 * streak.at(v(p[0], p[1], 0.3 * p[2]))) } else { dist }
    });
    let l = Local { c: u(POLL), r: rot(0.0, 0.0, -34.0) * rot(10.0, 0.0, 0.0) * rot(0.0, -7.0, 0.0), s: 1.0 };
    put(&mut w, &{
        let mut all: Vec<Op> = mane_ops(cfg, &u, l, &mut rng);
        all.extend(fur_ops(cfg, &u, &mut rng));
        all
    });
    let mut h = f.like();
    put(&mut h, &head_ops(cfg, l));
    w.merge(&h);
    put(&mut w, &cloth_ops(cfg, &u));
    let wr = Pair([-1.0, 1.0].map(|s: f64| u(WRI[s])));
    put(&mut w, &hand_ops(cfg, wr[-1.0], v(0.6, -0.62, -0.15), v(0.0, -0.2, -1.0), 1.0, [30.0, 62.0, 68.0, 72.0], 9.0, 1.0));
    let (dl, bl) = (v(-0.1, -0.1, 1.0).unit(), v(0.45, -0.85, 0.0).unit());
    put(&mut w, &hand_ops(cfg, wr[1.0], dl, bl, -1.0, [6.0, 10.0, 42.0, 50.0], 9.0, 1.0));
    let q = -dl.cross(bl).unit();
    put(&mut w, &cigar_ops(cfg, wr[1.0] + dl * 3.0 - bl * 0.15 - q * 0.65, bl + dl * 0.25));
    // grow everything a little: hair tips, fingers and bark splinters end just under the smallest printable size
    let (grow_f, grow_w) = (cfg.pick(0.03, 0.09) as f32, cfg.pick(0.035, 0.15) as f32);
    f.d.iter_mut().zip(&w.d).for_each(|(a, &b)| *a = (*a - grow_f).min(b - grow_w));
    f.map(|p, dist| dist.max(hh - 0.6 - p[2]));
    f.map(|p, dist| dist.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (rr - 0.15)));
    f.fill_voids();
    st.head_top = l.p(v(0.0, 0.0, 3.3))[2] - hh;
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.013);
    }
    let base = textured_base(d, Style::Earth, seed, cfg)?;
    let out = no_specks(&base.union(&m), 400)?;
    let parts = common::largest(out);
    figure(parts, &[("head_top", st.head_top)])
}
