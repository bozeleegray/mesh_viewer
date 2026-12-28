//! Bake-kujira, Large, 50 mm base: the ghost whale of Japanese folklore, the bleached skeleton of a great
//! baleen whale that swims up near the shore on rainy nights with a train of eerie birds and fish, and brings
//! plague and fire to the villages that see it. Here it breaches over a fishing boat: it comes up out of the
//! sea at the back of the base in one long diagonal, jaws open over the front edge, one flipper slapping the
//! water, while its tail flukes break the surface behind it.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, basis, interp, linspace, rot, v};
use crate::kits::common::arclen;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::smax;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const BREACH: [f64; 2] = [0.0, 15.6];
const FLUKE: [f64; 2] = [14.1, 10.8];
const SLAP: [f64; 2] = [16.4, -4.6];
/// Tube along a spline through pts, its radii interpolated from rs.
fn taper(pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let qq = spline(pts, n);
    Tube::new(
        &qq,
        &linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
            .collect::<Vec<_>>(),
        false,
    )
}

/// Shaft with a waist and swollen ends.
fn long_bone(a: V3, b: V3, r: f64, bow: V3, ends: f64, k: f64) -> Vec<Op> {
    let (a, b, bow) = (a, b, bow);
    let t = linspace(0.0, 1.0, 11).collect::<Vec<_>>();
    vec![add(
        Tube::new(
            &t.iter().copied().map(|u| a + (b - a) * u + bow * (PI * u).sin()).collect::<Vec<_>>(),
            &t.iter().copied().map(|u| r * (1.0 + (ends - 1.0) * (2.0 * u - 1.0).abs().powi(3))).collect::<Vec<_>>(),
            false,
        ),
        k,
    )]
}

/// Right whale skull, about 17 mm long. Local frame: beak towards -y, z up, c at the neck joint.
fn skull(cfg: &Cfg, c: V3, mm: M3, gape: f64, rng: &mut Rng) -> Vec<Op> {
    let pp = |qq: V3| c + mm * qq;
    let tt = |pts: &[V3], rs: &[f64], n: usize| taper(&pts.iter().copied().map(|q| pp(q)).collect::<Vec<_>>(), &rs, n);
    let ee = |p: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(p), r, rr.map_or(mm, |rr| mm * rr));
    let beak = |u: f64| v(0.0, -3.0 - 13.4 * u, 1.9 + 3.0 * (PI * (0.18 + 0.74 * u).min(1.0)).sin() - 3.4 * u.powi(2));
    let half = |u: f64| 2.5 * (1.0 - u).powf(0.75) + 0.55;
    let mut ops = vec![
        add(ee(v(0.0, -0.9, 0.7), v(3.7, 2.6, 2.7), Some(M3::ID)), 0.0),
        add(ee(v(0.0, 0.5, -0.6), v(2.0, 1.4, 1.6), Some(M3::ID)), 0.6),
        add(ee(v(0.0, -2.6, 1.9), v(3.0, 2.4, 1.9), Some(M3::ID)), 1.0),
    ];
    // occipital shield: a raised crest round the back of the skull
    ops.push(add(
        tt(
            &[v(-3.6, -0.2, 0.2), v(-2.7, 0.0, 2.6), v(0.0, -0.7, 3.8), v(2.7, 0.0, 2.6), v(3.6, -0.2, 0.2)],
            &[0.6, 0.65, 0.75, 0.65, 0.6],
            6,
        ),
        0.4,
    ));
    for s in [-1.0, 1.0] {
        // brow beam out to the socket, cheek bone below it, and the hinge of the jaw
        ops.push(add(tt(&[v(s * 1.8, -2.6, 2.2), v(s * 4.0, -3.4, 1.4), v(s * 5.7, -3.9, -0.4)], &[1.2, 0.95, 0.85], 6), 0.6));
        ops.push(add(tt(&[v(s * 5.7, -3.9, -0.4), v(s * 5.9, -2.4, -1.9), v(s * 5.0, -0.2, -2.0)], &[0.8, 0.6, 0.95], 6), 0.3));
        ops.push(add(tt(&[v(s * 2.6, -0.4, 0.2), v(s * 4.3, 0.1, -0.7), v(s * 5.0, -0.2, -2.0)], &[1.5, 1.15, 1.05], 6), 0.6));
        ops.push(sub(ee(v(s * 4.7, -2.3, -0.4), v(1.25, 1.15, 1.0), Some(M3::ID)), 0.25));
    }
    let us = linspace(0.0, 1.0, 15).collect::<Vec<_>>();
    ops.push(add(
        Tube::new(
            &us.iter().copied().map(|u| pp(beak(u))).collect::<Vec<_>>(),
            &us.iter().copied().map(|u| 0.95 - 0.35 * u).collect::<Vec<_>>(),
            false,
        ),
        0.8,
    ));
    for s in [-1.0, 1.0] {
        // upper jaw: two bones, a groove between them
        let edge = us.iter().copied().map(|u| beak(u) + v(s * half(u), 0.0, -0.55)).collect::<Vec<_>>();
        let mid = us.iter().copied().map(|u| beak(u) + v(s * half(u) * 0.5, 0.0, -0.1)).collect::<Vec<_>>();
        ops.push(add(
            Tube::new(
                &mid.iter().copied().map(|q| pp(q)).collect::<Vec<_>>(),
                &us.iter().copied().map(|u| 0.85 - 0.25 * u).collect::<Vec<_>>(),
                false,
            ),
            0.45,
        ));
        ops.push(add(
            Tube::new(
                &edge.iter().copied().map(|q| pp(q)).collect::<Vec<_>>(),
                &us.iter().copied().map(|u| 0.75 - 0.2 * u).collect::<Vec<_>>(),
                false,
            ),
            0.4,
        ));
        ops.push(sub(
            Tube::new(
                &us[1..us.len() - 2]
                    .iter()
                    .copied()
                    .map(|u| pp(beak(u) + v(s * half(u) * 0.36, 0.0, 0.92 - 0.3 * u)))
                    .collect::<Vec<_>>(),
                &vec![0.2; 12],
                false,
            ),
            0.08,
        ));
        ops.push(sub(ee(v(s * 0.75, -4.1, 4.75), v(0.5, 1.35, 1.0), Some(rot(0.0, 0.0, s * 12.0))), 0.12)); // blowhole
    }
    // baleen: overlapping plates hung from the edge of the beak, frayed, with torn gaps
    let n = cfg.choose(17, 12);
    let rb = cfg.pick(0.4, 0.54);
    for s in [-1.0, 1.0] {
        for (i, u) in linspace(0.13, 0.86, n).enumerate() {
            let gaps: &[(f64, usize)] = cfg.choose(&[(1.0, 5), (1.0, 6), (-1.0, 10), (-1.0, 3)], &[(1.0, 4), (-1.0, 7)]);
            let torn = gaps.contains(&(s, i));
            let ll = (4.6 * (PI * (0.25 + 0.7 * u).min(1.0)).sin() + rng.uniform(-0.45, 0.35)) * (if torn { 0.35 } else { 1.0 });
            let a = beak(u) + v(s * half(u), 0.0, -0.7);
            let b = a + v(s * 0.3, 0.25, -ll * 0.6);
            let e = a + v(s * 0.05 + rng.uniform(-0.12, 0.12), 0.7, -ll);
            ops.push(add(Tube::new(&[pp(a), pp(b), pp(e)], &[rb * 1.15, rb, cfg.tip(0.3)], false), 0.1));
            ops.push(add(Cone(pp(a + v(-s * 0.6, 0.0, 0.0)), pp(b + v(-s * 0.5, 0.0, 0.0)), rb, rb * 0.8), 0.1));
        }
    }
    // lower jaw, swung open about the hinge
    let piv = v(0.0, -0.2, -2.4);
    let rj = rot(gape, 0.0, 0.0);
    let jt = |qq: V3| pp(piv + rj * (qq - piv));
    for s in [-1.0, 1.0] {
        let path = vec![
            v(s * 5.0, 0.0, -2.7),
            v(s * 6.2, -4.2, -3.2),
            v(s * 5.9, -9.0, -3.5),
            v(s * 3.7, -13.6, -3.1),
            v(s * 0.7, -16.4, -2.5),
        ];
        let up = path
            .iter()
            .copied()
            .zip([0.3, 0.9, 0.8, 0.6, 0.4].into_iter())
            .map(|(V3([x, y, z]), dz)| v(x, y, z + dz))
            .collect::<Vec<_>>();
        ops.push(add(taper(&path.iter().copied().map(|q| jt(q)).collect::<Vec<_>>(), &[1.25, 0.95, 0.9, 0.85, 0.8], 7), 0.3));
        ops.push(add(taper(&up.iter().copied().map(|q| jt(q)).collect::<Vec<_>>(), &[1.0, 0.75, 0.7, 0.65, 0.65], 7), 0.4));
        ops.push(add(Cone(jt(v(s * 5.8, -2.8, -2.6)), jt(v(s * 5.5, -2.7, -1.0)), 0.75, 0.5), 0.5));
        for u in [0.36, 0.5, 0.64, 0.78] {
            // nerve openings along the outside
            let qqq = spline(&path, 7);
            let q = qqq[(u * (qqq.len() as f64 - 1.0)) as usize];
            ops.push(sub(Sphere(jt(v(q[0] + s * 0.95, q[1] - 0.25, q[2] + 0.5)), 0.3), 0.1));
        }
    }
    ops.push(add(Sphere(jt(v(0.0, -16.5, -2.3)), 0.85), 0.5));
    ops
}

/// Backbone, ribs. Returns ops, the head joint and its direction, and the shoulder vertebra.
fn spine(cfg: &Cfg, hh: f64) -> (Vec<Op>, V3, Vec<(V3, V3, V3, V3)>) {
    let mut ops = Vec::new();
    let dense = spline(
        &[
            v(BREACH[0] + 1.6, BREACH[1] + 2.4, hh - 1.5),
            v(0.6, 14.2, hh + 5.4),
            v(-0.4, 9.6, hh + 11.6),
            v(-0.7, 3.8, hh + 16.4),
            v(-0.3, -1.6, hh + 19.6),
            v(0.0, -5.4, hh + 21.2),
        ],
        24,
    );
    let s = arclen(&dense);
    let [dx, dy, dz] = [0, 1, 2].map(|k| dense.iter().map(|q| q[k]).collect::<Vec<_>>());
    let at = |u: f64| v(interp(u, &s, &dx), interp(u, &s, &dy), interp(u, &s, &dz));
    let pitch = 2.0;
    let n = (s[s.len() - 1] / pitch) as usize;
    ops.push(add(
        Tube::new(
            &dense.iter().copied().step_by(3).collect::<Vec<_>>(),
            &vec![0.95; dense.iter().copied().step_by(3).collect::<Vec<_>>().len()],
            false,
        ),
        0.1,
    ));
    let mut vert = Vec::new();
    for i in 0..n + 1 {
        // vertebrae, counted from the head
        let u = s[s.len() - 1] - i as f64 * pitch;
        let (q, t) = (at(u), (at(u + 0.5) - at(u - 0.5)).unit());
        let side = (v(1.0, 0.0, 0.0) - t * t[0]).unit();
        vert.push((q, t, side, t.cross(side)));
    }
    for (i, (q, t, side, dor)) in vert.iter().copied().enumerate() {
        let mm = M3([side, t.cross(side), t]);
        let r = if i < 3 { 1.3 } else { 1.6 };
        for e in [-0.42, 0.42] {
            // two raised rims with a waist between them
            ops.push(add(Ellipsoid(q + t * e, v(r, r * 0.95, 0.46), mm), 0.12));
        }
        let ll = [0.9, 1.2, 1.9, 2.8, 3.3, 3.5, 3.6, 3.6, 3.5, 3.4, 3.2, 3.0][i.min(11)];
        let root = q + dor * 0.8;
        for e in [-0.35, 0.0, 0.35] {
            // bladed dorsal process, leaning back
            ops.push(add(Cone(root + t * e, root + dor * ll - t * (0.85 - e), 0.45, cfg.r_feature(0.4)), 0.12));
        }
        if i > 1 {
            let ww = if i < 11 { 1.5 } else { 3.0 };
            for sx in [-1.0, 1.0] {
                ops.push(add(Cone(q, q + side * sx * (r + ww * 0.8) - t * 0.35 + dor * 0.1, 0.62, cfg.r_feature(0.46)), 0.15));
            }
        }
    }
    // ribs hang in near-parallel planes, so they stay apart although the spine curves
    let down = v(0.0, -0.6, -0.8).unit();
    let ww = [4.9, 6.2, 7.1, 7.6, 7.8, 7.7, 7.3, 6.7, 5.9];
    let dp = [6.6, 9.2, 10.8, 11.6, 11.8, 11.4, 10.6, 9.6, 8.4];
    for (j, (w, d)) in ww.iter().copied().zip(dp.iter().copied()).enumerate() {
        let (q, t, side, _dor) = vert[j + 2];
        for sx in [-1.0, 1.0] {
            let g = |x: f64, dn: f64, bk: f64| q + side * sx * x + down * dn - t * bk;
            let mut qq = spline(
                &[
                    g(0.9, -0.5, 0.0),
                    g(w * 0.52, -0.55, 0.2),
                    g(w * 0.92, d * 0.2, 0.7),
                    g(w * 1.02, d * 0.46, 1.4),
                    g(w * 0.88, d * 0.75, 2.1),
                    g(w * 0.52, d, 2.7),
                ],
                7,
            );
            // two are snapped
            let f = if (sx, j) == (1.0, 5) {
                0.62
            } else if (sx, j) == (-1.0, 2) {
                0.7
            } else {
                1.0
            };
            if f < 1.0 {
                qq.truncate((qq.len() as f64 * f) as usize);
            }
            let m = qq.len();
            let r = cfg.r_feature(0.5);
            let mut rs =
                linspace(0.0, 1.0, m).map(|t| interp(t, &[0.0, 0.2, 0.8, 1.0], &[r * 1.15, r, r, r * 1.2])).collect::<Vec<_>>();
            if f < 1.0 {
                rs[m - 1] = cfg.tip(0.22);
            }
            for e in [-0.2, 0.2] {
                // flattened, wider along the body
                ops.push(add(Tube::new(&qq.iter().copied().map(|p| p + t * e).collect::<Vec<_>>(), &rs, false), 0.1));
            }
        }
    }
    (ops, dense[dense.len() - 1], vert)
}

/// Shoulder blade, arm bones and a hand of four long jointed fingers ending at `tips`.
fn flipper(cfg: &Cfg, sh: V3, el: V3, wr: V3, tips: &[V3], blade: (V3, V3), nrm: V3) -> Vec<Op> {
    let mut ops = Vec::new();
    let rr = cfg.r_feature(0.42);
    let (a, b) = blade;
    for u in linspace(0.0, 1.0, 9) {
        // fan-shaped shoulder blade
        ops.push(add(Cone(sh, a + (b - a) * u + (sh - (a + b) / 2.0).unit() * -0.9 * (PI * u).sin(), rr * 1.5, rr), 0.25));
    }
    ops.push(add(Sphere(sh, 1.15), 0.3));
    ops.extend(long_bone(sh, el, 0.95, v(0.0, 0.0, 0.0), 1.3, 0.2));
    let across = (wr - el).cross(nrm).unit();
    for e in [-0.85, 0.85] {
        ops.extend(long_bone(el + across * e * 0.7, wr + across * e, 0.66, across * e * 0.3, 1.35, 0.2));
    }
    let f = (wr - el).unit();
    for (u, vv) in [(-1.3, 0.3), (0.0, 0.45), (1.3, 0.3), (-0.65, 1.2), (0.65, 1.2)] {
        // wrist
        ops.push(add(Sphere(wr + across * u + f * vv, 0.72), 0.15));
    }
    let mut order = tips.to_vec();
    order.sort_by(|a, b| (*a - wr).dot(across).total_cmp(&(*b - wr).dot(across)));
    let r = cfg.r_feature(0.5);
    for (i, tip) in order.iter().copied().enumerate() {
        let p0 = wr + across * (-1.35 + 0.9 * i as f64) + f * 1.5;
        let bow = f * 0.12 * (tip - p0).len();
        let path =
            [0.0, 0.34, 0.63, 0.85, 1.0].into_iter().map(|u| p0 + (tip - p0) * u + bow * (PI * u).sin()).collect::<Vec<_>>();
        for j in 0..4 {
            let (aa, bb) = (path[j], path[j + 1]);
            let s = 1.0 - 0.09 * j as f64;
            let ts = linspace(0.0, 1.0, 7).collect::<Vec<_>>();
            ops.push(add(
                Tube::new(
                    &ts.iter().copied().map(|z| aa + (bb - aa) * z).collect::<Vec<_>>(),
                    &ts.iter().copied().map(|z| r * s * (0.95 + 0.4 * (2.0 * z - 1.0).abs().powi(3))).collect::<Vec<_>>(),
                    false,
                ),
                0.08,
            ));
            if j < 3 {
                ops.push(add(Sphere(bb, r * s * 1.42), 0.08));
            }
        }
    }
    ops
}

/// The end of the tail, standing out of the water, and its two flukes.
fn flukes(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let base = v(FLUKE[0], FLUKE[1], hh - 0.5);
    let yaw = rot(0.0, 0.0, -28.0);
    let gg = |x: f64, y: f64, z: f64| base + yaw * v(x, y, z);
    let stem = spline(&[gg(0.0, -1.2, 0.0), gg(0.0, -0.5, 3.5), gg(0.0, 0.3, 6.6), gg(0.0, 1.4, 9.2)], 8);
    ops.push(add(Tube::new(&stem, &linspace(0.95, 0.75, stem.len()).collect::<Vec<_>>(), false), 0.1));
    for i in 0..6 {
        let u = 0.12 + 0.16 * i as f64;
        let k = (u * (stem.len() as f64 - 1.0)) as usize;
        let (q, t) = (stem[k], (stem[k + 1] - stem[k - 1]).unit());
        let mm = basis(t, yaw * v(0.0, 1.0, 0.0));
        let r = 1.45 - 0.1 * i as f64;
        for e in [-0.32, 0.32] {
            ops.push(add(Ellipsoid(q + t * e, v(r, r * 0.9, 0.4), mm), 0.1));
        }
        if i < 4 {
            ops.push(add(Cone(q, q + yaw * v(0.0, 1.9 - 0.2 * i as f64, 0.2), 0.6, cfg.r_feature(0.42)), 0.12));
        }
    }
    let rr = cfg.r_feature(0.44);
    let th = cfg.pick(0.34, 0.52);
    for s in [-1.0, 1.0] {
        let root = (0..5).map(|i| gg(s * 0.4, 0.5 + 0.18 * i as f64, 7.0 + 0.45 * i as f64)).collect::<Vec<_>>();
        let lead = vec![v(7.4, 2.9, 10.6), v(6.3, 3.3, 12.1), v(4.7, 3.4, 12.6), v(3.0, 3.2, 12.4), v(1.3, 2.7, 11.6)];
        let mut rays = Vec::new();
        for (i, V3([x, y, z])) in lead.iter().copied().enumerate() {
            let b = gg(s * x, y, z);
            let m = root[i] + (b - root[i]) * 0.5 + v(0.0, 0.0, -0.55 + 0.1 * i as f64);
            let qq = spline(&[root[i], m, b], 7);
            rays.push(qq.clone());
            ops.push(add(
                Tube::new(
                    &qq,
                    &linspace(0.0, 1.0, qq.len())
                        .map(|t| {
                            interp(
                                t,
                                &[0.0, 0.6, 1.0],
                                &[rr * (if i == 0 { 1.6 } else { 1.15 }), rr * (if i == 0 { 1.35 } else { 1.0 }), cfg.tip(0.3)],
                            )
                        })
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.12,
            ));
        }
        for i in 0..4 {
            // torn skin between the rays: it stops short of the tips in ragged bays
            let (aa, bb) = (&rays[i], &rays[i + 1]);
            let m = aa.len();
            for vv in linspace(0.12, 0.88, 6) {
                let stop = 0.97
                    - 0.17 * (PI * vv).sin()
                    - (if (i + usize::from(s > 0.0)) % 3 == 1 && 0.2 < vv && vv < 0.7 { 0.2 } else { 0.0 });
                let qq = (0..((stop * m as f64) as usize).max(3)).map(|k| aa[k] * (1.0 - vv) + bb[k] * vv).collect::<Vec<_>>();
                ops.push(add(Tube::new(&qq, &vec![th; qq.len()], false), 0.12));
            }
        }
    }
    ops
}

/// A gaunt crow, about 4 mm long. Local frame: beak towards -y. wings: raised (True) or folded.
fn crow(cfg: &Cfg, c: V3, mm: M3, s: f64, wings: bool) -> Vec<Op> {
    let pp = |q: V3| c + mm * (q * s);
    let ee = |p: V3, r: V3, rr: M3| Ellipsoid(pp(p), r * s, mm * rr);
    let mut ops = vec![
        add(ee(v(0.0, 0.0, 1.6), v(0.85, 1.45, 0.9), rot(-24.0, 0.0, 0.0)), 0.1),
        add(Cone(pp(v(0.0, -0.9, 2.1)), pp(v(0.0, -1.35, 2.9)), 0.6 * s, 0.5 * s), 0.3),
        add(Sphere(pp(v(0.0, -1.45, 3.05)), 0.68 * s), 0.15),
        add(Cone(pp(v(0.0, -1.8, 3.0)), pp(v(0.0, -3.0, 2.6)), 0.44 * s, cfg.tip(0.2)), 0.1),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(pp(v(sx * 0.62, -1.75, 3.2)), 0.27 * s), 0.05));
        ops.push(add(
            Cone(pp(v(sx * 0.4, 0.0, 1.0)), pp(v(sx * 0.45, -0.1, -0.35)), cfg.r_feature(0.34), cfg.r_feature(0.34)),
            0.12,
        ));
        ops.push(add(Cone(pp(v(sx * 0.25, 1.1, 1.2)), pp(v(sx * 0.4, 2.9, 0.65)), 0.5 * s, cfg.r_feature(0.3)), 0.2));
        if wings {
            for i in 0..5 {
                let a = (66.0 - 19.0 * i as f64).to_radians();
                let tip = v(sx * (0.7 + 3.5 * a.cos()), 0.5 + 0.38 * i as f64, 2.0 + (3.6 - 0.35 * i as f64) * a.sin());
                ops.push(add(
                    Tube::new(
                        &[
                            pp(v(sx * 0.5, -0.4 + 0.3 * i as f64, 2.0)),
                            pp(v(sx * 0.6, 0.0, 2.0) * 0.4 + tip * 0.6 + v(0.0, 0.0, 0.25)),
                            pp(tip),
                        ],
                        &[cfg.r_feature(0.46), cfg.r_feature(0.46), cfg.tip(0.34)],
                        false,
                    ),
                    0.22,
                ));
            }
        } else {
            for i in 0..3 {
                ops.push(add(
                    Cone(
                        pp(v(sx * 0.72, -0.7 + 0.2 * i as f64, 2.1 - 0.35 * i as f64)),
                        pp(v(sx * (0.6 - 0.12 * i as f64), 2.3 - 0.35 * i as f64, 0.95 - 0.1 * i as f64)),
                        0.4 * s,
                        cfg.r_feature(0.26),
                    ),
                    0.08,
                ));
            }
        }
    }
    ops
}

/// A gaping fish with a spined back fin leaping on a rope of water. Local frame: head towards -y.
fn fish(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, s: f64, sea_z: impl Fn(f64, f64) -> f64) -> Vec<Op> {
    let mm = rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0);
    let pp = |q: V3| c + mm * (q * s);
    let bend = |y: f64| -0.1 * y * y;
    let mut ops = Vec::new();
    let ys = linspace(-2.2, 2.6, 10).collect::<Vec<_>>();
    let prof: Vec<f64> = ys.iter().map(|&y| interp(y, &[-2.2, -1.2, 0.0, 1.5, 2.6], &[0.55, 1.0, 1.05, 0.6, 0.36])).collect();
    for e in [-0.35, 0.35] {
        // deep, narrow body
        ops.push(add(
            Tube::new(
                &ys.iter().copied().zip(prof.iter().copied()).map(|(y, p)| pp(v(0.0, y, bend(y) + e * p))).collect::<Vec<_>>(),
                &prof.iter().copied().map(|p| (p * 0.75 * s).max(cfg.r_feature(0.3))).collect::<Vec<_>>(),
                false,
            ),
            0.2,
        ));
    }
    ops.push(sub(Cone(pp(v(-1.0, -2.75, bend(-2.4) - 0.05)), pp(v(1.0, -2.75, bend(-2.4) - 0.05)), 0.42 * s, 0.42 * s), 0.05));
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(pp(v(sx * 0.78, -1.45, bend(-1.45) + 0.4)), 0.33 * s), 0.05));
        ops.push(add(Sphere(pp(v(sx * 0.55, -1.45, bend(-1.45) + 0.4)), 0.26 * s), 0.0));
        ops.push(sub(
            Tube::new(
                &[
                    pp(v(sx * 0.95, -0.75, bend(-0.7) + 0.75)),
                    pp(v(sx * 1.0, -0.5, bend(-0.5))),
                    pp(v(sx * 0.95, -0.75, bend(-0.7) - 0.75)),
                ],
                &vec![0.16; 3],
                false,
            ),
            0.05,
        ));
        ops.push(add(
            Cone(
                pp(v(sx * 0.6, -0.3, bend(0.0) - 0.3)),
                pp(v(sx * 1.6, 0.9, bend(0.6) - 0.7)),
                cfg.r_feature(0.42),
                cfg.r_feature(0.28),
            ),
            0.12,
        ));
        ops.push(add(
            Cone(pp(v(0.0, 2.4, bend(2.4))), pp(v(0.0, 3.9, bend(3.6) + sx * 1.15)), cfg.r_feature(0.42), cfg.r_feature(0.28)),
            0.15,
        ));
    }
    for (i, y) in [-0.6, 0.1, 0.8, 1.4].into_iter().enumerate() {
        ops.push(add(
            Cone(
                pp(v(0.0, y, bend(y) + 0.8)),
                pp(v(0.0, y + 0.55, bend(y) + 2.0 - 0.22 * i as f64)),
                cfg.r_feature(0.36),
                cfg.tip(0.22),
            ),
            0.15,
        ));
    }
    let a = pp(v(0.0, 0.9, bend(0.9) - 0.4));
    let g = v(a[0] + 0.3, a[1] + 0.5, sea_z(a[0], a[1]) - 0.4);
    ops.push(add(Tube::new(&[a, a * 0.5 + g * 0.5, g], &[0.62, 0.72, 1.35], false), 0.4));
    ops
}

/// A torn crown of water round c: a thin sheet rising to n leaning points, a few of them with a drop at the tip.
fn splash(cfg: &Cfg, sea_z: impl Fn(f64, f64) -> f64, c: &[f64], rad: f64, hgt: f64, n: usize, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    let m = 5 * n;
    let peak: Vec<f64> = rng.uniforms(0.5, 1.0, n).into_iter().map(|p| hgt * p).collect();
    let ph = rng.uniform(0.0, 2.0 * PI);
    for i in 0..m {
        // w = 0 at a point of the crown, 1 in the notch beside it
        let (k, w) = (i / 5, ((i % 5) as f64 - 2.0).abs() / 2.0);
        let a = ph + 2.0 * PI * (i as f64 + 0.5) / m as f64;
        let o = v(a.cos(), a.sin(), 0.0);
        let low = 0.32 * peak[k].min(peak[(k + if i % 5 > 2 { 1 } else { n - 1 }) % n]);
        let ll = low + (peak[k] - low) * (1.0 - w).powf(1.3);
        let (x, y) = (c[0] + o[0] * rad, c[1] + o[1] * rad);
        if x.hypot(y) > 21.4 {
            continue;
        }
        let b = v(x, y, sea_z(x, y) - 0.4);
        let e = b + o * ll * 0.55 + v(0.0, 0.0, ll + 0.3);
        let mid = b + o * ll * 0.55 * 0.3 + v(0.0, 0.0, 0.55 * ll + 0.3);
        let rt = cfg.r_feature(0.35);
        ops.push(add(taper(&[b, mid, e], &[0.62 + 0.05 * ll, rt.max(0.46), rt], 5), 0.3));
        if i % 5 == 2 && k % 3 == 0 {
            ops.push(add(Sphere(e + v(0.0, 0.0, 0.15), 0.46), 0.12));
        }
    }
    ops
}

fn foam(cfg: &Cfg, sea_z: impl Fn(f64, f64) -> f64, c: &[f64], r0: f64, r1: f64, n: usize, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    for _ in 0..n {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(r0, r1));
        let (x, y) = (c[0] + r * a.cos(), c[1] + r * a.sin());
        if x.hypot(y) < 21.6 {
            let q = rng.uniform(0.32, 0.62) * cfg.pick(1.0, 1.25);
            ops.push(add(Sphere(v(x, y, sea_z(x, y) + 0.1 * q), q), 0.1));
        }
    }
    ops
}

/// Height of the water above the base top.
struct Sea {
    r_out: f64,
    n: [Noise2; 3],
}

impl Sea {
    fn new(seed: u64, r_out: f64) -> Sea {
        Sea { r_out, n: [Noise2::new(7.0, seed), Noise2::new(2.2, seed + 1), Noise2::new(0.9, seed + 2)] }
    }
    fn z(&self, x: f64, y: f64) -> f64 {
        let [w, n2, n3] = [0, 1, 2].map(|i| self.n[i].at(x, y));
        // swells with sharp crests and round troughs
        let crest = |ph: f64, e: f64, p: f64| (1.04 - (ph.sin().powi(2) + e).sqrt()).powf(p);
        let mut h = 1.75 + 1.15 * (crest(0.5 * y + 0.24 * x + 1.7 * w, 0.02, 1.4) - 0.4);
        h += 0.34 * (crest(1.15 * x - 0.55 * y + 2.4 * w + 0.8 * n2, 0.03, 1.6) - 0.35) + 0.12 * n2 + 0.07 * n3;
        for (c, rad, surge) in [(BREACH, 5.0, 2.0), (FLUKE, 2.6, 1.1), (SLAP, 3.0, 0.5)] {
            let d = (x - c[0]).hypot(y - c[1]) + 0.35 * n2;
            h += surge * (-(d / rad).powi(4)).exp();
            h += 0.34 * (2.0 * PI * (d - rad) / 2.3).cos() * (-((d - rad - 1.6) / 2.8).powi(2)).exp();
        }
        let fade = ((self.r_out - x.hypot(y)) / 1.7).clamp(0.0, 1.0).powf(0.6);
        h.max(0.45) * fade - 0.15 * (1.0 - fade)
    }
}

/// Planked skiff, pointed at the bow (+y local) and square at the stern, hollow. t: thickness of the hull.
#[derive(Clone, Copy)]
struct Boat {
    c: V3,
    r: M3,
    t: f64,
}

impl Boat {
    const L: f64 = 5.6;
    const W: f64 = 2.3;
    const HT: f64 = 2.1;
    /// Local coordinates, distance beyond the side and beyond the ends.
    fn hull(&self, p: V3) -> ([f64; 3], f64, f64) {
        let [x, y, z] = self.r.inv(p - self.c).0;
        let u = (y / Self::L).clamp(-1.0, 1.0);
        let w = Self::W * (1.0 - u.max(0.0).powf(2.3)) - 0.35 * (-u).max(0.0).powi(2);
        let zz = (z / Self::HT).clamp(0.0, 1.4);
        ([x, y, z], (x.abs() - w * (0.62 + 0.38 * zz)) * 0.85, (y - Self::L * (0.86 + 0.12 * zz)).max(-Self::L - y))
    }
    /// Inside of the boat, open at the top: where no water may stand.
    fn hold(&self, p: V3) -> f64 {
        let ([_, _, z], side, ends) = self.hull(p);
        (side.max(ends) + self.t * 0.6).max(self.t * 0.5 - z)
    }
}

impl Prim for Boat {
    fn bbox(&self) -> (V3, V3) {
        (self.c - V3::splat(Self::L + 1.2), self.c + V3::splat(Self::L + 1.2))
    }
    fn at(&self, p: V3) -> f64 {
        let ([_, y, z], side, ends) = self.hull(p);
        let u = y / Self::L;
        let sheer = Self::HT + 0.9 * u.clamp(0.0, 1.0).powi(2) + 0.25 * (-u).clamp(0.0, 1.0).powi(2);
        let lap = 0.09 * ((z / 0.62).rem_euclid(1.0) - 0.5).abs(); // lapped planks
        let out = smax((side + lap).max(ends).max(-z), z - sheer, 0.2);
        smax(out, -(side.max(ends) + self.t * 1.15).max(self.t - z), 0.15)
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1838;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let r_out = r_top - 0.2;
    let sea = Sea::new(seed, r_out);
    let zz = |x: f64, y: f64| hh + sea.z(x, y);
    let (mut ops, neck, vert) = spine(cfg, hh);
    let ms = rot(0.0, 0.0, 7.0) * rot(0.0, -5.0, 0.0) * rot(-9.0, 0.0, 0.0);
    let sc = neck + v(0.0, -0.9, 0.5);
    ops.extend(skull(cfg, sc, ms, 24.0, &mut rng));
    // left flipper slaps the water; the right one is thrown up and back
    ops.extend(flipper(
        cfg,
        v(7.2, -2.0, hh + 13.6),
        v(10.6, -3.2, hh + 11.4),
        v(13.0, -4.0, hh + 8.2),
        &[
            v(15.6, -10.6, zz(15.6, -10.6) - 0.5),
            v(17.6, -8.8, zz(17.6, -8.8) - 0.5),
            v(18.9, -6.4, zz(18.9, -6.4) - 0.5),
            v(18.9, -3.6, zz(18.9, -3.6) - 0.5),
        ],
        (v(4.6, 0.6, hh + 19.0), v(6.2, 5.0, hh + 16.4)),
        v(0.6, 0.0, 0.8),
    ));
    ops.extend(flipper(
        cfg,
        v(-7.2, -2.0, hh + 14.2),
        v(-10.8, -1.6, hh + 15.2),
        v(-13.9, 0.2, hh + 16.6),
        &[v(-20.4, 0.4, hh + 20.0), v(-21.9, 3.2, hh + 21.8), v(-21.2, 6.0, hh + 21.6), v(-19.0, 7.6, hh + 20.2)],
        (v(-4.8, 0.6, hh + 19.0), v(-6.4, 5.0, hh + 16.4)),
        v(0.2, 0.0, 1.0),
    ));
    ops.extend(flukes(cfg, hh));
    // crows: one lands on the beak, one rides the back
    let bk = sc + ms * v(0.0, -10.2, 4.75);
    ops.extend(crow(cfg, bk, rot(0.0, 0.0, 24.0), 1.0, true));
    let (q, t, _, dor) = vert[9];
    ops.extend(crow(cfg, q + dor * 4.2 - t * 0.7, rot(0.0, 0.0, -62.0), 1.0, false));
    // harpoon stuck in between the ribs, its rope trailing
    let (a, d) = (v(-2.2, 4.4, hh + 8.6), v(-0.86, 0.1, 0.42).unit());
    let rh = cfg.r_haft(0.45);
    let e = a + d * 14.5;
    ops.push(add(Cone(a, e, rh, rh), 0.05));
    ops.push(add(Cone(a, a - d * 2.4, 0.75, cfg.tip(0.2)), 0.1));
    for sg in [-1.0, 1.0] {
        ops.push(add(Cone(a - d * 1.2, a + d * 0.6 + v(0.0, sg * 1.0, 0.0), 0.4, cfg.tip(0.25)), 0.1));
    }
    ops.push(add(
        Tube::new(
            &linspace(0.0, 12.0, 6)
                .enumerate()
                .map(|(i, w)| e - d * (0.8 + 0.5 * i as f64) + v(0.0, w.cos(), w.sin()) * (rh * 0.55))
                .collect::<Vec<_>>(),
            &vec![0.4; 6],
            false,
        ),
        0.05,
    ));
    // fishing boat rearing on the wave at the front right, with its oar and a mast stump
    let (bx, by) = (-11.6, -11.4);
    let rb = rot(0.0, 0.0, 142.0) * rot(13.0, -10.0, 0.0);
    let bc = v(bx, by, zz(bx, by) + 0.45);
    let boat = Boat { c: bc, r: rb, t: cfg.pick(0.66, 0.98) };
    let bb = |qq: V3| bc + rb * qq;
    ops.push(add(boat, 0.0));
    for y in [-2.6, 0.2, 2.4] {
        ops.push(add(Cuboid(bb(v(0.0, y, 1.35)), v(if y < 2.0 { 1.8 } else { 1.4 }, 0.5, cfg.pick(0.32, 0.5)), 0.08, rb), 0.05));
    }
    ops.push(add(Cone(bb(v(0.0, 4.6, 2.2)), bb(v(0.0, 5.9, 3.3)), 0.55, cfg.r_feature(0.42)), 0.2));
    let (o0, mut o1) = (bb(v(-0.6, -3.4, 2.0)), bb(v(-4.4, -5.0, -0.1)));
    o1[2] = zz(o1[0], o1[1]) + 0.1;
    ops.push(add(Cone(bb(v(1.0, -2.0, 2.0)), o1, rh, rh), 0.05));
    ops.push(add(Ellipsoid(o1, v(0.75, 1.5, 0.45), basis(v(0.0, 0.0, 1.0), o1 - o0)), 0.15));
    // fish leaping round the whale
    for [x, y, zf, yaw, pit, s] in [
        [8.6, -16.4, 6.0, 38.0, -24.0, 1.0],
        [1.0, -17.6, 4.2, -30.0, -32.0, 0.85],
        [-13.4, 13.4, 6.6, -64.0, -22.0, 1.0],
        [20.0, 2.8, 5.0, 12.0, -26.0, 0.8],
    ] {
        ops.extend(fish(cfg, v(x, y, hh + zf), yaw, pit, s, zz));
        ops.extend(splash(cfg, zz, &[x + 0.3, y + 0.5], 1.5, 1.0, 6, &mut rng));
    }
    ops.extend(splash(cfg, zz, &BREACH, 4.6, 4.2, 15, &mut rng));
    ops.extend(foam(cfg, zz, &BREACH, 4.4, 8.0, 60, &mut rng));
    ops.extend(splash(cfg, zz, &FLUKE, 2.5, 2.4, 9, &mut rng));
    ops.extend(foam(cfg, zz, &FLUKE, 2.2, 4.0, 24, &mut rng));
    ops.extend(splash(cfg, zz, &[SLAP[0] + 0.6, SLAP[1] - 1.6], 4.4, 2.6, 12, &mut rng));
    ops.extend(foam(cfg, zz, &SLAP, 1.5, 5.6, 40, &mut rng));
    ops.extend(foam(cfg, zz, &[bx, by], 3.2, 5.6, 26, &mut rng));
    let h = cfg.vox(0.115);
    let mut f = Field::new(v(-rr, -rr, hh - 0.7), v(rr, rr, hh + 34.0), h);
    f.apply_ops(&ops);
    // weathered bone: fine pitting, only evaluated near the surface (FDM: grown by 0.05 mm, so pits stay above the minimum)
    let (coarse, fine, grow) = (Noise3::new(0.75, seed + 7), Noise3::new(2.2, seed + 8), cfg.pick(0.0, 0.05));
    f.ripple(0.35, |p| 0.05 * coarse.at(p) + 0.05 * fine.at(p) - grow);
    f.floor(hh - 0.6);
    f.map(|p, d| d.max(if p[2] < hh + 3.0 { (p[0].powi(2) + p[1].powi(2)).sqrt() - r_out } else { -1000.0 }));
    let fig = f.to_solid()?.simplify(cfg.vox(0.008));
    let mut g = Field::new(v(-r_out - 0.4, -r_out - 0.4, hh - 0.6), v(r_out + 0.4, r_out + 0.4, hh + 7.0), cfg.vox(0.16));
    // the sea stops at the boat's planks, so the hull stays dry inside
    g.map(|p, _d| ((p[2] - zz(p[0], p[1])) * 0.75).max(hh - 0.5 - p[2]).max(p[0].hypot(p[1]) - r_out));
    let (lo, hi) = boat.bbox();
    g.sub(Func(move |p: V3| boat.hold(p), lo, hi), 0.0);
    let m = bevel_base(diam, cfg).union(&g.to_solid()?.simplify(cfg.vox(0.008))).union(&fig);
    let head_top = (sc + ms * v(0.0, -6.0, 6.0))[2] - hh;
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}
