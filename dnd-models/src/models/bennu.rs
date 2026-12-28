//! Bennu, Medium, 25 mm base: the sun bird of Egyptian myth, linked with Ra, creation and rebirth, drawn
//! in New Kingdom art as a great grey heron with a long beak and a crest of two feathers. It stands on
//! the benben stone, the first mound of creation, with a sun disc on its head.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::grounded;
use crate::kits::monster::young_dragon::catmull;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const Y0: f64 = 1.2;
const W0: f64 = 4.6;
const W1: f64 = 1.7;
const HT: f64 = 4.2;
fn tube(pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let qq = catmull(pts, n);
    Tube::new(
        &qq,
        &linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
            .collect::<Vec<_>>(),
        true,
    )
}

/// A feather lying from p along d, its face toward nrm: a pointed lens with a raised shaft.
fn feather(cfg: &Cfg, p: V3, d: V3, nrm: V3, ll: f64, w: f64, t: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let w = cfg.pick(w, w.max(0.6));
    let d = d.unit();
    let nrm = (nrm - d * nrm.dot(d)).unit();
    let x = d.cross(nrm);
    let fn_ = move |at: V3| {
        let (dx, dy, dz) = (at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [u, vv, h] = [x, d, nrm].map(|e| dx * e[0] + dy * e[1] + dz * e[2]);
        let q = (vv / ll).clamp(0.0, 1.0);
        let half = w * (1.5 * (1.0 - q).clamp(0.0, 1.0).sqrt()).min(1.0) * (0.55 + 0.45 * (q * 3.0).min(1.0));
        let shaft = 0.09 * (1.0 - u.abs() / 0.13).clamp(0.0, 1.0);
        smax(smax(u.abs() - half, (-vv).max(vv - ll), 0.08), h.abs() - t * (1.0 - 0.45 * (u / w).powi(2)) - shaft, 0.12) * 0.8
    };
    let m = ll + w + 0.3;
    let c = p + d * ll / 2.0;
    let r = ll / 2.0 + w + 0.3;
    Func(fn_, (c - V3::splat(r)).max(p - V3::splat(m)), (c + V3::splat(r)).min(p + V3::splat(m)))
}

fn frustum(hh: f64, seed: u64) -> impl Prim {
    let b = (W0 - W1) / HT;
    let k = (1.0 + b * b).sqrt();
    let (n1, n2) = (Noise3::new(1.3, seed), Noise3::new(0.45, seed + 1));
    let fn_ = move |p: V3| {
        let z = p[2] - hh;
        let w = W0 - b * z;
        let q = n1.at(p);
        let (fx, fy) = ((p[0].abs() - w) / k, ((p[1] - Y0).abs() - w) / k);
        let d = smax(fx + 0.12 * q, fy - 0.12 * q, 0.35); // worn arrises
        let d = smax(d, z - HT, 0.2);
        let mut groove = 0.0_f64;
        for zc in [1.35, 2.75] {
            groove = groove.max(0.17 * (1.0 - (z - zc).abs() / 0.13).clamp(0.0, 1.0));
        }
        for (side, along) in [(fy, p[0]), (fx, p[1] - Y0)] {
            // upright joints, breaking bond from course to course
            for (lo, hi, js) in [(-1.0, 1.35, &[-1.7, 1.7][..]), (1.35, 2.75, &[0.0])] {
                if z > lo && z < hi && side > -0.4 {
                    groove = js.iter().fold(groove, |g, j| g.max(0.15 * (1.0 - (along - j).abs() / 0.12).clamp(0.0, 1.0)));
                }
            }
        }
        (d + groove + 0.05 * q + 0.03 * n2.at(p)).max(hh - 0.6 - p[2])
    };
    Func(fn_, v(-W0 - 0.5, Y0 - W0 - 0.5, hh - 0.7), v(W0 + 0.5, Y0 + W0 + 0.5, hh + HT + 0.5))
}

/// A sun disc between two wings, raised on the front face of the stone.
fn winged_sun(cfg: &Cfg, f: &mut Field, hh: f64) {
    let b = (W0 - W1) / HT;
    let n = v(0.0, -1.0, b).unit();
    let up = v(0.0, b, 1.0).unit();
    let zc = 2.05;
    let c = v(0.0, Y0 - (W0 - b * zc), hh + zc);
    let x = v(1.0, 0.0, 0.0);
    f.sub(Ellipsoid(c + n * 0.35, v(2.35, 0.95, 0.5), M3([x, up, n])), 0.1);
    f.add(Ellipsoid(c, v(0.62, 0.62, 0.36), M3([x, up, n])), 0.05);
    for sx in [-1.0, 1.0] {
        for j in 0..4 {
            let a = (12.0 - 17.0 * j as f64).to_radians();
            let d = x * sx * a.cos() + up * a.sin();
            let o = c + x * sx * 0.6 + up * (0.2 - 0.12 * j as f64) - n * 0.08;
            f.add(Cone(o, o + d * (1.45 - 0.22 * j as f64), cfg.r_feature(0.22), cfg.r_feature(0.16)), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8383;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let bb = hh + HT;
    let t_f = cfg.pick(0.26, 0.62);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, bb + 20.5), cfg.vox(0.072));
    f.add(frustum(hh, seed), 0.0);
    winged_sun(cfg, &mut f, hh);
    // body, pitched up toward the breast
    let rb = rot(-38.0, 0.0, 0.0);
    let bc = v(0.0, 1.9, bb + 7.6);
    let pp = |q: V3| bc + rb * q;
    let vv = |q: V3| rb * q;
    let ee = |q: V3, r: V3, k: f64| add(Ellipsoid(pp(q), r, rb), k);
    let neck = vec![
        pp(v(0.0, -2.2, 0.7)),
        pp(v(0.0, -3.7, 1.5)),
        v(0.0, -2.1, bb + 12.0),
        v(0.05, -0.7, bb + 13.7),
        v(0.1, -0.5, bb + 15.3),
        v(0.2, -1.5, bb + 16.4),
    ];
    let mut ops = vec![
        ee(v(0.0, 0.0, 0.0), v(1.85, 3.9, 2.0), 0.0),
        ee(v(0.0, -2.4, 0.2), v(1.6, 1.8, 1.7), 0.8),
        ee(v(0.0, 3.2, -0.2), v(1.1, 1.8, 0.9), 0.8),
        add(tube(&neck, &[1.6, 1.32, 0.92, 0.68, 0.6, 0.58], 8), 0.8),
    ];
    // legs
    for [sx, dy] in [[-1.0, 0.35], [1.0, -0.35]] {
        let (ft, ak, kn) = (v(sx * 0.95, 1.3 + dy, bb + 0.3), v(sx * 0.9, 1.95 + dy, bb + 3.7), v(sx * 0.8, 1.2 + dy, bb + 6.2));
        ops.push(add(
            tube(&[ft, (ft + ak) / 2.0 + v(0.0, 0.05, 0.0), ak], &[cfg.r_haft(0.36), cfg.r_haft(0.33), cfg.r_haft(0.36)], 6),
            0.08,
        ));
        ops.push(add(tube(&[ak, (ak + kn) / 2.0 + v(0.0, 0.12, 0.0), kn], &[cfg.r_haft(0.36), 0.52, 1.0], 6), 0.15));
        ops.push(add(Ellipsoid(ak, v(cfg.r_haft(0.47), 0.55, 0.62), M3::ID), 0.12));
        for j in 0..6 {
            // thigh feathers
            let a = 2.0 * PI * j as f64 / 6.0;
            let d = v(a.cos(), a.sin(), 0.0);
            let q = kn * 0.8 + ak * 0.2;
            ops.push(add(
                tube(
                    &[kn + d * 0.55, q + d * 0.72 - v(0.0, 0.0, 0.2), q + d * 0.42 - v(0.0, 0.0, 1.0)],
                    &[0.42, 0.36, cfg.r_feature(0.24)],
                    3,
                ),
                0.12,
            ));
        }
        if !cfg.fdm {
            // scutes down the front of the shank
            for j in 0..7 {
                let q = ft + (ak - ft) * (0.16 + 0.1 * j as f64);
                ops.push(sub(Ring(q, (ak - ft).unit(), cfg.r_haft(0.35) + 0.03, 0.07), 0.03));
            }
        }
        for [a, ll] in [[-40.0, 1.75], [0.0, 2.05], [40.0, 1.75], [180.0, 1.15]] {
            // jointed toes, claws hooked over the edge
            let d = rot(0.0, 0.0, a) * v(sx * 0.08, -1.0, 0.0);
            let e = ft + d * ll;
            let drop = if a != 180.0 { 0.28 } else { 0.12 };
            ops.push(add(
                tube(
                    &[ft + v(0.0, 0.0, 0.12), ft + d * ll * 0.5 + v(0.0, 0.0, 0.12), e - v(0.0, 0.0, 0.05)],
                    &[cfg.r_haft(0.33), cfg.r_haft(0.3), cfg.r_haft(0.27)],
                    4,
                ),
                0.1,
            ));
            ops.push(add(Sphere(ft + d * ll * 0.52 + v(0.0, 0.0, 0.12), cfg.r_haft(0.34)), 0.08));
            ops.push(add(tube(&[e, e + d * 0.4 - v(0.0, 0.0, drop)], &[cfg.r_feature(0.24), cfg.r_feature(0.13)], 2), 0.05));
        }
    }
    // tail: seven layered feathers
    for j in [-3.0_f64, 3.0, -2.0, 2.0, -1.0, 1.0, 0.0] {
        let d = vv(v(0.12 * j, 1.0, -0.04 - 0.02 * j.abs()));
        ops.push(add(
            feather(cfg, pp(v(0.2 * j, 3.2, 0.25 - 0.1 * j.abs())), d, vv(v(0.12 * j, 0.0, 1.0)), 3.7 - 0.22 * j.abs(), 0.5, t_f),
            0.04,
        ));
    }
    // wings: a folded slab each, primaries under secondaries under coverts
    let wx = |y: f64, z: f64| 1.62 + 0.55 * (1.0 - ((y - 0.4) / 3.9).powi(2) - ((z - 0.35) / 1.95).powi(2)).max(0.0).sqrt();
    for sx in [-1.0, 1.0] {
        ops.push(ee(v(sx * 1.35, 0.4, 0.35), v(0.75, 3.6, 1.7), 0.3));
        // leading edge, over the roots of the coverts
        ops.push(add(
            tube(
                &[pp(v(sx * 1.55, -2.75, 1.55)), pp(v(sx * 1.98, -2.5, 0.4)), pp(v(sx * 1.75, -1.9, -1.25))],
                &[0.5, 0.62, 0.45],
                6,
            ),
            0.25,
        ));
        for j in 0..5 {
            // primaries, crossing over the rump
            ops.push(add(
                feather(
                    cfg,
                    pp(v(sx * (1.45 - 0.1 * j as f64), 1.6, 0.85 - 0.36 * j as f64)),
                    vv(v(-sx * 0.2, 1.0, 0.02 + 0.02 * j as f64)),
                    vv(v(sx * 1.0, 0.1, 0.45)),
                    5.2 - 0.35 * j as f64,
                    0.42,
                    t_f,
                ),
                0.04,
            ));
        }
        for j in 0..6 {
            // secondaries
            let z = 1.35 - 0.46 * j as f64;
            ops.push(add(
                feather(
                    cfg,
                    pp(v(sx * wx(0.6, z) - sx * 0.1, 0.3, z)),
                    vv(v(-sx * 0.14, 1.0, -0.16)),
                    vv(v(sx, 0.0, 0.25 * z)),
                    3.4 - 0.16 * j as f64,
                    0.44,
                    t_f,
                ),
                0.03,
            ));
        }
        for rr in 0..4 {
            // coverts, overlapping toward the tail like shingles
            let row = 3 - rr;
            let y = -2.5 + 0.88 * row as f64;
            let zs = linspace(1.35, -1.3 + 0.12 * row as f64, 6)
                .map(|tt| tt + (if row % 2 == 1 { 0.2 } else { 0.0 }))
                .collect::<Vec<_>>();
            for z in zs.iter().copied() {
                let sh = (1.0 - ((y - 0.4) / 3.9).powi(2) - ((z - 0.35) / 1.95).powi(2)).max(0.0);
                if sh <= 0.02 {
                    continue;
                }
                ops.push(add(
                    feather(
                        cfg,
                        pp(v(sx * (wx(y, z) + 0.02), y, z)),
                        vv(v(sx * 0.06, 1.0, -0.22)),
                        vv(v(sx, -0.12, 0.3 * z)),
                        1.25 + 0.16 * row as f64,
                        0.36 + 0.02 * row as f64,
                        t_f,
                    ),
                    0.03,
                ));
            }
        }
        for j in 0..4 {
            // scapulars over the back
            ops.push(add(
                feather(
                    cfg,
                    pp(v(sx * (0.45 + 0.12 * j as f64), -1.6 + 0.9 * j as f64, 1.95 - 0.1 * j as f64)),
                    vv(v(sx * 0.1, 1.0, -0.1)),
                    vv(v(sx * 0.35, 0.0, 1.0)),
                    2.2,
                    0.42,
                    t_f,
                ),
                0.05,
            ));
        }
    }
    // breast plumes in two layers
    for (layer, (n, ll, z0)) in [(7, 3.5, 0.0), (6, 2.5, 0.55)].into_iter().enumerate() {
        for j in 0..n {
            let t = (j as f64 - (n as f64 - 1.0) / 2.0) / ((n as f64 - 1.0) / 2.0);
            let a = pp(v(t * 1.05, -3.35 + 0.55 * t * t, 0.15 + z0));
            let l = ll * (1.0 - 0.22 * t * t);
            ops.push(add(
                tube(
                    &[
                        a + v(0.0, 0.35, 0.1),
                        a + v(t * 0.12, -0.32 - 0.12 * layer as f64, -0.35 * l),
                        a + v(t * 0.05, -0.1 - 0.1 * layer as f64, -l),
                    ],
                    &[0.36, 0.32, cfg.r_feature(0.2)],
                    4,
                ),
                0.1,
            ));
        }
    }
    // head
    let h_r = rot(6.0, 0.0, 16.0);
    let hc = v(0.3, -2.0, bb + 16.75);
    let qq = |q: V3| hc + h_r * q;
    ops.push(add(Ellipsoid(hc, v(0.72, 1.15, 0.72), h_r), 0.35));
    ops.push(add(Ellipsoid(qq(v(0.0, -0.75, -0.08)), v(0.5, 0.8, 0.5), h_r), 0.25));
    let bw = cfg.pick(0.0, 0.14);
    ops.push(add(
        tube(
            &[qq(v(0.0, -1.0, -0.06)), qq(v(0.0, -2.6, -0.2)), qq(v(0.0, -4.9, -0.5))],
            &[0.45 + bw, 0.36 + bw, cfg.r_feature(0.2) + bw / 2.0],
            5,
        ),
        0.12,
    ));
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(qq(v(sx * 0.72, -0.5, 0.12)), 0.32), 0.08));
        ops.push(add(Sphere(qq(v(sx * 0.54, -0.5, 0.12)), 0.27), 0.03));
        ops.push(add(
            tube(
                &[qq(v(sx * 0.42, -0.95, 0.3)), qq(v(sx * 0.64, -0.5, 0.42)), qq(v(sx * 0.6, 0.05, 0.34))],
                &vec![cfg.r_feature(0.14); 3],
                3,
            ),
            0.08,
        ));
        if !cfg.fdm {
            // gape
            ops.push(sub(
                tube(
                    &[qq(v(sx * 0.5, -0.9, -0.16)), qq(v(sx * 0.42, -2.2, -0.24)), qq(v(sx * 0.3, -3.9, -0.4))],
                    &vec![0.07; 3],
                    4,
                ),
                0.03,
            ));
            ops.push(sub(Cone(qq(v(sx * 0.4, -1.5, 0.08)), qq(v(sx * 0.38, -1.9, 0.04)), 0.07, 0.07), 0.03)); // nostril
        }
        // crest plume
        ops.push(add(
            tube(
                &[qq(v(sx * 0.18, 0.6, 0.4)), qq(v(sx * 0.3, 1.9, 0.75)), qq(v(sx * 0.45, 3.4, 0.3)), qq(v(sx * 0.6, 4.7, -0.9))],
                &[cfg.r_feature(0.36), cfg.r_feature(0.34), cfg.r_feature(0.3), cfg.r_feature(0.22)],
                6,
            ),
            0.1,
        ));
        // short horns cradling the disc
        ops.push(add(
            tube(
                &[
                    qq(v(sx * 0.25, 0.1, 0.55)),
                    qq(v(sx * 1.0, 0.1, 0.95)),
                    qq(v(sx * 1.5, 0.1, 1.75)),
                    qq(v(sx * 1.45, 0.1, 2.6)),
                ],
                &[cfg.r_feature(0.32), cfg.r_feature(0.32), cfg.r_feature(0.3), cfg.r_feature(0.2)],
                6,
            ),
            0.1,
        ));
    }
    let (dc, dn) = (qq(v(0.0, 0.1, 2.1)), h_r * v(0.0, -1.0, 0.0));
    let th = cfg.pick(0.36, 0.52);
    let disc = move |p: V3| {
        let (dx, dy, dz) = (p[0] - dc[0], p[1] - dc[1], p[2] - dc[2]);
        let h = dx * dn[0] + dy * dn[1] + dz * dn[2];
        let r = (dx * dx + dy * dy + dz * dz - h * h).max(0.0).sqrt();
        smax(
            r - 1.45,
            h.abs() - th - (if r > 1.12 { 0.12 } else { 0.0 }) + (if r < 1.0 { 0.05 } else { 0.0 }) * (r / 1.45).powi(2),
            0.12,
        )
    };
    ops.push(add(Func(disc, dc - V3::splat(1.8), dc + V3::splat(1.8)), 0.06));
    f.apply_ops(&ops);
    // papyrus and lotus
    let mut rng = Rng::new(seed);
    for (x, y, ll, lean) in [(-7.6, 4.4, 10.2, [-0.6, 0.5]), (-8.6, 2.2, 7.4, [-0.6, -0.5]), (-6.6, 6.6, 7.8, [0.2, 1.0])] {
        let a = v(x, y, hh - 0.1);
        let e = a + v(lean[0], lean[1], ll);
        f.add(tube(&[a, (a + e) / 2.0 - v(lean[0], lean[1], 0.0) * 0.25, e], &[0.62, 0.5, 0.46], 6), 0.15);
        for j in 0..9 {
            // umbel
            let t = 2.0 * PI * j as f64 / 9.0;
            let d = v(t.cos(), t.sin(), 0.0);
            f.add(
                tube(
                    &[
                        e - v(0.0, 0.0, 0.3),
                        e + d * 0.6 + v(0.0, 0.0, 0.9),
                        e + d * 1.35 + v(0.0, 0.0, 1.5 + 0.12 * (j % 2) as f64),
                    ],
                    &[cfg.pick(0.4, 0.56), cfg.pick(0.34, 0.54), cfg.pick(0.34, 0.54)],
                    3,
                ),
                0.15,
            );
        }
        f.add(Ellipsoid(e + v(0.0, 0.0, 0.7), v(0.75, 0.75, 0.85), M3::ID), 0.2);
        for j in 0..3 {
            // sheath leaves at the foot
            let t = 2.0 * PI * j as f64 / 3.0 + rng.uniform(0.0, 1.0);
            let d = v(t.cos(), t.sin(), 0.0);
            f.add(
                tube(
                    &[a + d * 0.3, a + d * 0.75 + v(0.0, 0.0, 1.0), a + d * 1.15 + v(0.0, 0.0, 2.0)],
                    &[cfg.pick(0.42, 0.62), cfg.pick(0.4, 0.6), cfg.pick(0.3, 0.54)],
                    3,
                ),
                0.12,
            );
        }
    }
    let lc = v(7.4, -3.6, hh + 0.25);
    for (r0, n, tilt, ll) in [(0.9_f64, 8, 62.0_f64, 1.75_f64), (0.5, 6, 30.0, 1.7)] {
        for j in 0..n {
            let t = 2.0 * PI * j as f64 / n as f64 + r0;
            let d = v(t.cos(), t.sin(), 0.0);
            let ax = d * tilt.to_radians().sin() + v(0.0, 0.0, tilt.to_radians().cos());
            let tn = v(-d[1], d[0], 0.0);
            f.add(
                Ellipsoid(lc + d * r0 * 0.4 + ax * ll * 0.62, v(0.5, ll * 0.72, cfg.pick(0.36, 0.7)), M3([tn, ax, tn.cross(ax)])),
                0.06,
            );
        }
    }
    f.add(Ellipsoid(lc + v(0.0, 0.0, 0.35), v(0.9, 0.9, 0.8), M3::ID), 0.15);
    f.add(Ellipsoid(lc + v(0.5, 2.9, 0.0), v(1.5, 1.35, 0.42), rot(0.0, 0.0, 25.0)), 0.12); // lily pad
    f.sub(Cone(lc + v(0.4, 2.9, 0.5), lc + v(2.2, 3.4, 0.5), 0.16, 0.36), 0.05);
    let fine = Noise3::new(0.6, seed);
    f.ripple(0.25, |p| 0.012 * fine.at(p));
    f.floor(hh - 0.6);
    let head_top = hc[2] + 0.72 - hh;
    // the papyrus and the lotus stand on the plate by themselves; anything not rooted in it is a sliver
    let m = grounded(f.to_solid()?, 0.0, hh);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
