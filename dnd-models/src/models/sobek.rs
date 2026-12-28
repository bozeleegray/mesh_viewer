//! Sobek, Medium, 25 mm base: the crocodile-headed god of the Nile in Egyptian myth, crowned with ram
//! horns, a sun disc and tall ostrich plumes. He strides along the reedy bank of the river, the was-sceptre
//! planted in his right hand and an ankh held out by its loop in his left, a sacred crocodile at his side.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{basis, interp, linspace, modulo, rot, v, Pair, M3, UP, V3};
use crate::kits::common::arange;
use crate::kits::prims::Stretched;
use crate::kits::undead::spline;
use crate::kits::{human, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

fn limb(pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let qq = spline(pts, n);
    Tube::new(
        &qq,
        &linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
            .collect::<Vec<_>>(),
        true,
    )
}

/// Joints of the left and the right side.
struct Joints {
    sh: Pair<V3>,
    el: Pair<V3>,
    wr: Pair<V3>,
    hand: Pair<V3>,
    hip: Pair<V3>,
    kn: Pair<V3>,
    an: Pair<V3>,
}

/// Muscled male torso, arms and legs. J: joints (world).
fn body_ops(hh: f64, jt: &Joints) -> Vec<Op> {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let ee = |x: f64, y: f64, z: f64, r: V3, k: f64, rr: M3| add(Ellipsoid(pp(x, y, z), r, rr), k);
    let mut ops = vec![
        ee(0.0, 0.0, 14.3, v(2.5, 1.85, 2.0), 0.0, M3::ID),
        ee(0.0, -0.1, 17.0, v(2.25, 1.6, 2.5), 0.9, M3::ID),
        ee(0.0, 0.05, 20.4, v(2.95, 1.95, 2.9), 1.0, M3::ID),
        ee(0.0, 0.45, 22.9, v(3.5, 1.35, 1.2), 0.9, M3::ID),
        add(limb(&[pp(0.0, 0.3, 22.8), pp(0.0, 0.1, 24.6), pp(0.0, -0.2, 26.3)], &[1.6, 1.2, 1.2], 6), 0.8),
    ];
    for sx in [-1.0, 1.0] {
        // chest flank shoulder blade small of the back trapezius
        ops.push(ee(sx * 1.4, -1.35, 21.75, v(1.5, 0.8, 1.05), 0.3, rot(-6.0, sx * 14.0, 0.0)));
        ops.push(ee(sx * 2.35, 0.35, 20.0, v(0.85, 1.25, 2.3), 0.5, rot(0.0, sx * 10.0, 0.0)));
        ops.push(ee(sx * 1.55, 1.45, 21.3, v(1.05, 0.65, 1.55), 0.45, rot(0.0, sx * 16.0, 0.0)));
        ops.push(ee(sx * 0.75, 1.45, 17.6, v(0.62, 0.55, 2.0), 0.4, M3::ID));
        ops.push(add(
            limb(&[pp(sx * 0.7, 0.4, 25.0), pp(sx * 2.0, 0.35, 23.9), pp(sx * 3.4, 0.2, 23.2)], &[0.75, 0.8, 0.75], 6),
            0.5,
        ));
        for (i, z) in [19.1, 17.95, 16.8].into_iter().enumerate() {
            // belly
            ops.push(ee(sx * 0.6, -1.5 + 0.05 * i as f64, z, v(0.62, 0.42, 0.6), 0.16, M3::ID));
        }
        ops.push(ee(sx * 1.75, -0.85, 17.4, v(0.6, 0.85, 1.6), 0.35, rot(0.0, -sx * 12.0, 0.0))); // side of the belly
        let [sh, el, wr, hd] = [jt.sh[sx], jt.el[sx], jt.wr[sx], jt.hand[sx]];
        let u = (el - sh).unit();
        let vv = (wr - el).unit();
        let front = u.cross(v(0.0, -1.0, 0.1)).cross(u).unit();
        // deltoid biceps triceps
        ops.push(add(Ellipsoid(sh + u * 0.55, v(1.2, 1.25, 1.7), basis(u, front)), 0.45));
        ops.push(add(limb(&[sh, el], &[0.95, 0.72], 6), 0.4));
        ops.push(add(Ellipsoid(sh + (el - sh) * 0.58 + front * 0.32, v(0.72, 0.68, 1.45), basis(u, front)), 0.25));
        ops.push(add(Ellipsoid(sh + (el - sh) * 0.52 - front * 0.42, v(0.7, 0.6, 1.6), basis(u, front)), 0.25));
        ops.push(add(Sphere(el, 0.72), 0.25));
        ops.push(add(limb(&[el, el + (wr - el) * 0.35, wr], &[0.72, 0.86, 0.55], 6), 0.3));
        ops.push(add(Ellipsoid(el + vv * 1.1 + front * 0.2, v(0.72, 0.8, 1.35), basis(vv, front)), 0.25));
        ops.push(add(limb(&[wr, hd], &[0.55, 0.6], 6), 0.2));
        let [hp, kn, an] = [jt.hip[sx], jt.kn[sx], jt.an[sx]];
        let (t, s) = ((kn - hp).unit(), (an - kn).unit());
        // teardrop kneecap calf shin
        ops.push(add(limb(&[hp, (hp + kn) / 2.0, kn], &[1.65, 1.42, 0.98], 6), 0.6));
        ops.push(add(
            Ellipsoid(hp + (kn - hp) * 0.72 + v(sx * -0.45, -0.35, 0.0), v(0.6, 0.65, 1.2), basis(t, v(0.0, -1.0, 0.0))),
            0.25,
        ));
        ops.push(add(
            Ellipsoid(hp + (kn - hp) * 0.66 + v(sx * 0.5, -0.35, 0.0), v(0.6, 0.65, 1.5), basis(t, v(0.0, -1.0, 0.0))),
            0.25,
        ));
        ops.push(add(Ellipsoid(kn + v(0.0, -0.55, 0.05), v(0.62, 0.5, 0.7), M3::ID), 0.18));
        ops.push(add(limb(&[kn, kn + (an - kn) * 0.45, an], &[0.95, 0.82, 0.55], 6), 0.35));
        ops.push(add(
            Ellipsoid(kn + (an - kn) * 0.33 + v(sx * 0.1, 0.55, 0.0), v(0.85, 0.72, 1.75), basis(s, v(0.0, 1.0, 0.0))),
            0.35,
        ));
        ops.push(add(limb(&[kn + v(0.0, -0.6, -0.9), an + v(0.0, -0.35, 0.8)], &[0.4, 0.3], 6), 0.3));
    }
    ops
}

/// Crocodile head. Local -Y is forward.
fn head(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64) {
    let ll = |x: f64, y: f64, z: f64| c + mm * (v(x, y, z) * s);
    let gape = mm * rot(9.0, 0.0, 0.0);
    let snout = |pts: &[V3], rs: &[f64], flat: V3, mmm: M3| {
        Stretched::new(
            limb(
                &pts.iter().copied().map(|p| p * s).collect::<Vec<_>>(),
                &rs.iter().copied().map(|r| r * s).collect::<Vec<_>>(),
                6,
            ),
            c,
            mmm,
            flat,
        )
    };
    f.add(Ellipsoid(ll(0.0, 0.4, 0.1), v(1.55, 1.75, 1.2) * s, mm), 0.4);
    f.add(Cuboid(ll(0.0, 0.25, 0.85), v(1.15, 1.35, 0.42) * s, 0.35 * s, mm), 0.35); // flat skull table
                                                                                     // upper jaw
    f.add(
        snout(
            &[v(0.0, -0.6, 0.45), v(0.0, -2.2, 0.28), v(0.0, -3.8, 0.18), v(0.0, -5.0, 0.22), v(0.0, -5.55, 0.22)],
            &[0.85, 0.62, 0.5, 0.56, 0.42],
            v(1.42, 1.0, 1.0),
            mm,
        ),
        0.35,
    );
    for sx in [-1.0, 1.0] {
        // bulge that carries the big upper teeth
        f.add(Ellipsoid(ll(sx * 0.6, -3.0, 0.12), v(0.32, 0.6, 0.4) * s, mm), 0.25);
        f.add(Ellipsoid(ll(sx * 1.05, 0.75, -0.35), v(0.7, 1.15, 0.85) * s, mm), 0.35);
        // jaw muscle
    }
    f.add(
        snout(
            &[v(0.0, 0.6, -0.95), v(0.0, -1.2, -0.78), v(0.0, -3.2, -0.62), v(0.0, -5.0, -0.55)],
            &[0.72, 0.55, 0.42, 0.38],
            v(1.45, 1.0, 1.0),
            gape,
        ),
        0.18,
    );
    // mouth: the gap between the jaws
    // teeth along both jaws, standing outside the lips
    for sx in [-1.0, 1.0] {
        for (_, [y, ln]) in
            [[-5.2, 0.5], [-4.5, 0.75], [-3.8, 0.5], [-3.05, 0.85], [-2.3, 0.6], [-1.55, 0.5]].into_iter().enumerate()
        {
            if let Some(q) = f.surface_point(ll(0.0, y, 0.12), mm * v(sx, 0.0, -0.35).unit(), 3.0) {
                f.add(
                    limb(
                        &[
                            q - mm * (v(sx * 0.12, 0.0, -0.12) * s),
                            q + mm * (v(sx * 0.06, -0.04, -0.45 * ln) * s),
                            q + mm * (v(sx * 0.02, 0.0, -ln) * s),
                        ],
                        &[cfg.r_feature(0.24), cfg.r_feature(0.2), cfg.choose(0.11, cfg.r_feature(0.08))],
                        3,
                    ),
                    0.05,
                );
            }
        }
        for (_, [y, ln]) in [[-4.85, 0.7], [-4.1, 0.5], [-2.7, 0.5], [-1.95, 0.42]].into_iter().enumerate() {
            if let Some(q) = f.surface_point(c + gape * (v(0.0, y, -0.6) * s), mm * v(sx, 0.0, 0.3).unit(), 1.6) {
                f.add(
                    limb(
                        &[
                            q - mm * (v(sx * 0.12, 0.0, 0.1) * s),
                            q + mm * (v(sx * 0.1, 0.0, 0.4 * ln) * s),
                            q + mm * (v(sx * 0.06, 0.0, ln) * s),
                        ],
                        &[cfg.r_feature(0.22), cfg.r_feature(0.18), cfg.choose(0.11, cfg.r_feature(0.08))],
                        3,
                    ),
                    0.05,
                );
            }
        }
        // raised eye: a lidded dome on the edge of the skull table
        let e = ll(sx * 0.98, -0.85, 1.05);
        f.add(Ellipsoid(e, v(0.5, 0.7, 0.5) * s, mm * rot(0.0, 0.0, sx * 12.0)), 0.15);
        let o = mm * v(sx * 0.95, -0.5, 0.05).unit();
        f.sub(Ellipsoid(e + o * 0.5 * s, v(0.24, 0.46, 0.3) * s, mm * rot(0.0, 0.0, sx * 12.0)), 0.05);
        f.add(Ellipsoid(e + o * 0.2 * s, v(0.3, 0.36, 0.25) * s, mm * rot(0.0, 0.0, sx * 12.0)), 0.02);
        // brow into the table's edge
        f.add(
            limb(
                &[ll(sx * 0.5, -1.5, 0.95), ll(sx * 0.95, -1.0, 1.5), ll(sx * 1.2, 0.0, 1.35), ll(sx * 1.15, 1.2, 1.2)],
                &[0.18, 0.22, 0.2, 0.2],
                4,
            ),
            0.15,
        );
        // nostril
        f.add(Ellipsoid(ll(sx * 0.3, -5.25, 0.68), v(0.3, 0.36, 0.24) * s, mm), 0.12);
        f.sub(Sphere(ll(sx * 0.33, -5.35, 0.9), 0.15 * s), 0.05);
    }
    // scutes: two rows of keels down the snout, rows over the skull table and nape
    for y in arange(-4.4, -1.2, 0.62) {
        for sx in [-1.0, 1.0] {
            if let Some(q) = f.surface_point(ll(sx * 0.3, y, 0.2), mm * v(0.0, 0.0, 1.0), 2.0) {
                f.add(Ellipsoid(q, v(0.24, 0.3, 0.14) * s, mm), 0.06);
            }
        }
    }
    for y in [-0.3, 0.45, 1.15] {
        for x in [-0.55, 0.0, 0.55] {
            if let Some(q) = f.surface_point(ll(x, y, 0.4), mm * v(0.0, 0.0, 1.0), 2.0) {
                f.add(Ellipsoid(q, v(0.27, 0.34, 0.15) * s, mm), 0.05);
            }
        }
    }
}

/// Finely pleated kilt wrapped to the front, with a stiff banded apron panel.
fn kilt(cfg: &Cfg, hh: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (z0, z1) = (hh + 9.2, hh + 15.7);
    let ns = Noise3::new(2.0, 5);
    let fn_ = move |p: V3| {
        let q = ((z1 - p[2]) / (z1 - z0)).clamp(0.0, 1.05);
        let cy = -0.1 - 0.42 * q;
        let (rx, ry) = (2.5 + 0.98 * q.powf(0.7), 1.95 + 1.75 * q.powf(0.62));
        let y = p[1] - cy;
        let r = ((p[0] / rx).abs().powf(2.6) + (y / ry).abs().powf(2.6)).powf(1.0 / 2.6) + 1e-06;
        let a = p[0].atan2(-y);
        let pl = 0.13 * (17.0 * a + 0.35 * ns.at(p)).sin().abs() * (q * 5.0).clamp(0.2, 1.0);
        let d = (r - 1.0) * rx.min(ry) * 0.92 + pl;
        let hem = z0 + 0.55 * a.cos().clamp(-0.6, 0.0) * -1.0;
        // hollow under the hem
        smax(smax(d, (p[2] - z1).max(hem - p[2]), 0.12), -(p[2] - hem - 1.0).max(d + cfg.pick(0.7, 1.1)), 0.2)
    };
    Func(fn_, v(-3.8, -4.6, z0 - 0.1), v(3.8, 3.5, z1 + 0.1))
}

/// Ostrich plume: a broad blade with a rib and slanting barbs, its tip curling forward.
fn plume(b: V3, mm: M3, ln: f64, w: f64, t: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let d = p - b;
        let [u, vv, z] = mm.inv(d).0;
        let q = (z / ln).clamp(0.0, 1.0);
        let vv = vv - 0.75 * ((q - 0.65) / 0.35).clamp(0.0, 1.0).powi(2); // curl
        let half = w
            * (0.55 + 0.45 * (PI * (0.1 + 0.6 * q).clamp(0.0, 1.0)).sin())
            * (1.0 - ((q - 0.82) / 0.18).clamp(0.0, 1.0).powi(2)).clamp(0.0, 1.0).sqrt();
        let barb = 0.07 * ((0.92 - q) / 0.1).clamp(0.0, 1.0) * ((z - 0.9 * u.abs()) * 2.0 * PI / 0.62).sin();
        let rib = 0.16 * (-(u / 0.16).powi(2)).exp();
        let side = u.abs() - half + 0.8 * barb;
        smax(side, vv.abs() - t / 2.0 - rib + barb * (u.abs() / 0.25).clamp(0.0, 1.0), 0.22) * 0.8
    };
    let f = Func(
        move |p: V3| fn_(p).max((b[2] - 0.3 - p[2]).max(p[2] - b[2] - ln - 0.3)),
        b - v(2.2, 2.2, 0.4),
        b + v(2.2, 2.2, ln + 0.5),
    );
    f
}

fn crown(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64) {
    let ll = |x: f64, y: f64, z: f64| c + mm * (v(x, y, z) * s);
    let (up, fw) = (mm * v(0.0, 0.0, 1.0), mm * v(0.0, -1.0, 0.0));
    let o = ll(0.0, 0.45, 1.15);
    f.add(Cone(o - up * 0.3, o + up * 0.75, 1.0, 0.95), 0.12);
    for j in 0..2 {
        f.add(Ring(o + up * (0.2 + 0.75 * j as f64), up.unit(), 1.02, cfg.r_feature(0.2)), 0.04);
    }
    let base = o + up * 1.15;
    f.add(Ellipsoid(base, v(1.0, 0.8, 0.5), mm), 0.2);
    for sx in [-1.0, 1.0] {
        // ram horns: waved, level, twisted
        let pts = [
            v(sx * 0.3, 0.0, 0.1),
            v(sx * 1.3, 0.0, 0.42),
            v(sx * 2.3, -0.05, 0.02),
            v(sx * 3.3, -0.1, 0.42),
            v(sx * 4.3, -0.15, 0.15),
        ]
        .into_iter()
        .map(|q| base + mm * q)
        .collect::<Vec<_>>();
        let qq = spline(&pts, 7);
        let rs = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.58, 0.46, cfg.r_feature(0.27)]))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &rs, true), 0.1);
        for i in (2..qq.len() - 2).step_by(2) {
            let t = (qq[i + 1] - qq[i - 1] + mm * v(0.0, 0.0, 0.25)).unit();
            f.add(Ring(qq[i], t.unit(), rs[i] * 0.95, 0.11), 0.05);
        }
    }
    let dc = base + up * 2.15 + fw * 0.15;
    f.add(Ellipsoid(dc, v(1.62, 0.5, 1.62), mm), 0.12); // sun disc
    f.add(Ring(dc, fw.unit(), 1.6, cfg.r_feature(0.24)), 0.06);
    for sx in [-1.0, 1.0] {
        let pm = mm * rot(3.0, sx * 5.0, 0.0);
        f.add(plume(base + mm * v(sx * 0.82, 0.5, -0.2), M3([pm.0[0], -pm.0[1], pm.0[2]]), 7.4, 0.86, cfg.pick(0.62, 1.0)), 0.12);
    }
    // rearing cobra on the drum
    let cb = vec![o + fw * 0.95 + up * 0.0, o + fw * 1.25 + up * 0.55, o + fw * 1.05 + up * 1.15, o + fw * 1.45 + up * 1.55];
    f.add(limb(&cb, &[0.3, 0.34, 0.36, cfg.r_feature(0.28)], 4), 0.06);
    f.add(Ellipsoid(cb[2] + fw * 0.05 - up * 0.1, v(0.55, 0.3, 0.6), mm), 0.08);
}

/// Striped three-part wig: a cap behind the crocodile head, lappets on the chest and a fall down the back.
fn wig(hh: f64, c: V3, mm: M3, s: f64) -> Vec<Op> {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut ops = vec![
        add(Ellipsoid(c + mm * v(0.0, 1.15, -0.55) * s, v(1.95, 1.4, 1.95), mm), 0.0),
        add(
            Stretched::new(
                limb(&[v(0.0, 1.0, 1.0), v(0.0, 1.45, -1.4), v(0.0, 1.6, -4.0)], &[1.0, 0.85, 0.75], 6),
                pp(0.0, 0.1, 26.0),
                M3::ID,
                v(1.9, 1.0, 1.0),
            ),
            0.6,
        ),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Stretched::new(
                limb(
                    &[v(0.0, 0.95, 1.6), v(0.0, -0.1, -0.4), v(0.0, -1.1, -2.0), v(0.0, -1.5, -4.3)],
                    &[0.75, 0.7, 0.58, 0.5],
                    6,
                ),
                pp(sx * 1.75, 0.0, 25.4),
                rot(0.0, 0.0, sx * 14.0),
                v(1.35, 1.0, 1.0),
            ),
            0.35,
        ));
    }
    ops
}

/// The sacred crocodile, hauled out on his left with its tail curling to the back.
fn small_croc(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let z = hh + 0.95;
    let pts = vec![
        v(6.3, -6.1, z),
        v(6.9, -4.2, z + 0.1),
        v(7.4, -1.8, z + 0.15),
        v(7.6, 0.6, z + 0.1),
        v(7.1, 3.0, z - 0.15),
        v(5.8, 5.2, z - 0.3),
        v(4.0, 6.6, z - 0.4),
        v(2.2, 6.9, z - 0.45),
    ];
    let qq = spline(&pts, 7);
    let rs = linspace(0.0, 1.0, qq.len())
        .map(|u| interp(u, &[0.0, 0.12, 0.25, 0.45, 0.6, 0.8, 1.0], &[0.72, 0.78, 1.05, 1.05, 0.75, 0.55, 0.34]))
        .collect::<Vec<_>>();
    let mut ops = vec![add(
        Stretched::new(
            Tube::new(&qq.iter().map(|&q| q - v(0.0, 0.0, z)).collect::<Vec<_>>(), &rs, true),
            v(0.0, 0.0, z),
            M3::ID,
            v(1.0, 1.0, 0.85),
        ),
        0.0,
    )];
    let d = (qq[0] - qq[3]).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0));
    let h = qq[0];
    ops.push(add(Ellipsoid(h + d * 0.2 + v(0.0, 0.0, 0.1), v(0.95, 1.0, 0.7), basis(v(0.0, 0.0, 1.0), d)), 0.3));
    ops.push(add(
        limb(&[h + d * 0.6, h + d * 1.9 - v(0.0, 0.0, 0.12), h + d * 3.0 - v(0.0, 0.0, 0.12)], &[0.68, 0.5, 0.46], 6),
        0.25,
    ));
    ops.push(add(Ellipsoid(h + d * 3.0 + v(0.0, 0.0, 0.05), v(0.5, 0.45, 0.42), basis(v(0.0, 0.0, 1.0), d)), 0.15));
    for sg in [-1.0, 1.0] {
        ops.push(add(Sphere(h + d * 0.55 + sd * sg * 0.48 + v(0.0, 0.0, 0.62), 0.32), 0.1));
        ops.push(add(Sphere(h + d * 3.05 + sd * sg * 0.2 + v(0.0, 0.0, 0.42), 0.18), 0.08));
        ops.push(sub(
            limb(
                &[
                    h + d * 0.3 + sd * sg * 1.0 - v(0.0, 0.0, 0.1),
                    h + d * 1.7 + sd * sg * 0.55 - v(0.0, 0.0, 0.12),
                    h + d * 3.2 + sd * sg * 0.48 - v(0.0, 0.0, 0.12),
                ],
                &vec![0.07; 3],
                4,
            ),
            0.06,
        ));
    }
    for (i, ft) in [(9, 1.0), (21, -1.0)] {
        let t = (qq[i - 1] - qq[i + 1]).unit();
        for sg in [-1.0, 1.0] {
            let o = t.cross(v(0.0, 0.0, 1.0)) * sg;
            let a = qq[i] + o * 0.8 - v(0.0, 0.0, 0.1);
            let e = qq[i] + o * 1.75 - t * 0.4 * ft + v(0.0, 0.0, 0.05);
            let mut w = qq[i] + o * 2.0 + t * 0.6;
            w[2] = hh + 0.45;
            ops.push(add(limb(&[a, e, w], &[0.55, 0.45, 0.4], 4), 0.15));
            for k in [-0.4, 0.0, 0.4] {
                ops.push(add(limb(&[w, w + t * 0.75 + o * k - v(0.0, 0.0, 0.05)], &[0.32, cfg.r_feature(0.22)], 2), 0.06));
            }
        }
    }
    for i in 6..qq.len() - 3 {
        // back scutes: two rows, joining on the tail
        let t = (qq[i + 1] - qq[i - 1]).unit();
        let o = t.cross(v(0.0, 0.0, 1.0));
        let w = if i < 24 {
            0.42
        } else {
            if i < 33 {
                0.24
            } else {
                0.0
            }
        };
        for sg in (if w != 0.0 { &[-1.0, 1.0][..] } else { &[0.0][..] }).iter().copied() {
            ops.push(add(
                Ellipsoid(
                    qq[i] + o * sg * w + v(0.0, 0.0, rs[i] * 0.83 - 0.02),
                    v(0.2, 0.3, cfg.pick(0.3, 0.24)),
                    basis(v(0.0, 0.0, 1.0), t),
                ),
                0.05,
            ));
        }
        if i < 24 {
            for sg in [-1.0, 1.0] {
                ops.push(add(
                    Ellipsoid(qq[i] + o * sg * 0.88 + v(0.0, 0.0, rs[i] * 0.42), v(0.2, 0.28, 0.2), basis(v(0.0, 0.0, 1.0), t)),
                    0.05,
                ));
            }
        }
    }
    ops
}

fn papyrus(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    for [x, y, h, lx, ly] in
        [[-3.6, 7.6, 9.5, -0.6, 0.5], [-5.6, 6.6, 7.4, -1.3, 0.3], [-1.8, 8.6, 6.6, 0.3, 0.6], [-7.2, 5.2, 5.4, -1.0, -0.4]]
    {
        let b = v(x, y, hh - 0.1);
        let t = b + v(lx, ly, h);
        ops.push(add(limb(&[b, (b + t) / 2.0 + v(lx * -0.15, 0.0, 0.0), t], &[0.6, 0.48, 0.42], 6), 0.15));
        ops.push(add(limb(&[t - v(0.0, 0.0, 0.1), t + v(0.0, 0.0, 0.55)], &[0.5, 0.62], 2), 0.1));
        for j in 0..9 {
            // umbel: a mop of rays, thick enough to print
            let a = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.15, 0.15);
            let d = v(a.cos(), a.sin(), 0.0);
            ops.push(add(
                limb(
                    &[
                        t + v(0.0, 0.0, 0.35),
                        t + d * 0.75 + v(0.0, 0.0, 1.35),
                        t + d * 1.55 + v(0.0, 0.0, 1.5 + 0.35 * rng.unit()),
                    ],
                    &[0.34, cfg.r_feature(0.3), cfg.r_feature(0.25)],
                    3,
                ),
                0.12,
            ));
        }
        for j in 0..5 {
            // inner rays, standing up
            let a = 2.0 * PI * j as f64 / 5.0 + 0.3;
            let d = v(a.cos(), a.sin(), 0.0);
            ops.push(add(
                limb(
                    &[t + v(0.0, 0.0, 0.4), t + d * 0.35 + v(0.0, 0.0, 1.5), t + d * 0.75 + v(0.0, 0.0, 2.2)],
                    &[0.34, cfg.r_feature(0.3), cfg.r_feature(0.25)],
                    3,
                ),
                0.12,
            ));
        }
        for j in 0..3 {
            // sheath leaves at the foot
            let a = 2.1 * j as f64 + x;
            let d = v(a.cos(), a.sin(), 0.0);
            ops.push(add(
                limb(
                    &[b + d * 0.2, b + d * 0.65 + v(0.0, 0.0, 1.5), b + d * 1.15 + v(0.0, 0.0, 2.3)],
                    &[0.42, 0.36, cfg.r_feature(0.24)],
                    4,
                ),
                0.1,
            ));
        }
    }
    ops
}

fn bank(hh: f64, r_top: f64, seed: u64) -> impl Prim {
    let nz = Noise3::new(2.2, seed);
    let fn_ = move |p: V3| {
        let n = nz.at(v(p[0], p[1], 0.0));
        let shore = -6.7 - 0.1 * p[0] + 0.55 * (0.7 * p[0] + 1.0).sin() + 0.4 * n; // water in front of this line
        let w = ((p[1] - shore) / 1.1).clamp(0.0, 1.0);
        let w = w * w * (3.0 - 2.0 * w);
        let ds = (p[1] - shore).abs();
        let water = 0.18 + 0.12 * (4.2 * (p[1] - shore) + 0.8 * n).sin() * (-ds / 6.0).exp();
        let r = ((p[0] + 1.2).powi(2) + (p[1] + 9.0).powi(2)).sqrt();
        let water = water + 0.07 * (5.0 * r).sin() * (-r / 1.6).exp();
        let land = 0.85 + 0.16 * n + 0.05 * nz.at(v(p[0] * 3.0, p[1] * 3.0, 4.0));
        let edge = ((r_top - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - hh + 0.1 - (water * (1.0 - w) + land * w + 0.1) * edge) * 0.8
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.5), v(r_top, r_top, hh + 1.2))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7303;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let el = Pair([pp(-5.9, 0.9, 18.6), pp(5.4, 0.2, 18.4)]);
    let hand = Pair([pp(-5.5, -3.6, 16.4), pp(4.7, -4.5, 19.0)]);
    let jt = Joints {
        sh: Pair([pp(-3.75, 0.1, 23.0), pp(3.75, 0.0, 23.0)]),
        wr: Pair([-1.0, 1.0].map(|sx| el[sx] + (hand[sx] - el[sx]) * 0.8)),
        el,
        hand,
        hip: Pair([pp(-1.45, 0.2, 13.9), pp(1.45, -0.1, 13.9)]),
        kn: Pair([pp(-1.75, 0.5, 7.9), pp(1.7, -2.5, 8.1)]),
        an: Pair([pp(-1.75, 3.0, 1.75), pp(1.65, -2.6, 1.75)]),
    };
    let mut f = Field::new(v(-8.6, -10.2, hh - 0.3), v(8.6, 7.2, hh + 40.5), cfg.vox(cfg.pick(0.095, 0.104)));
    let mut ops = body_ops(hh, &jt);
    let mut det = Vec::new();
    for (sx, fwd) in [(-1.0, v(-0.12, -1.0, 0.0)), (1.0, v(0.12, -1.0, 0.0))] {
        let (b, d) = human::bare_foot_ops(cfg, jt.an[sx], fwd, hh + 0.7, 0.92, 1.0);
        ops.extend(b);
        det.extend(d);
    }
    f.apply_ops(&ops);
    f.apply_ops(&det);
    // furrows: breast bone, spine, collar bones
    f.sub(
        limb(
            &[pp(0.0, -2.2, 22.3), pp(0.0, -2.05, 20.4), pp(0.0, -1.98, 18.0), pp(0.0, -1.85, 16.2)],
            &[0.16, 0.16, 0.13, 0.1],
            6,
        ),
        0.3,
    );
    f.sub(limb(&[pp(0.0, 2.05, 23.0), pp(0.0, 2.1, 20.5), pp(0.0, 1.95, 17.0)], &[0.2, 0.25, 0.2], 6), 0.35);
    f.sub(Sphere(pp(0.0, -1.75, 17.35), 0.16), 0.1);
    // broad collar: bead rows raised out of the skin round the neck
    let (lo, hi) = (pp(-4.2, -3.2, 20.0), pp(4.2, 3.0, 25.4));
    let collar = |p: V3| {
        let r = ((p[0] / 1.18).powi(2) + ((p[1] - 0.15) * 1.12).powi(2) + (0.72 * (p[2] - hh - 24.6)).powi(2)).sqrt();
        let a = p[0].atan2(-(p[1] - 0.15));
        let mut lift = 0.1 * ((2.95 - r) / 0.1).clamp(0.0, 1.0);
        for (j, [r0, n]) in [[1.55, 22.0], [1.95, 26.0], [2.36, 30.0], [2.8, 26.0]].into_iter().enumerate() {
            let hw = if j < 3 { 0.23 } else { 0.3 };
            lift =
                lift.max(0.24 * (1.0 - ((r - r0) / hw).powi(2)).clamp(0.0, 1.0).sqrt() * (0.6 + 0.4 * (a * n / 2.0).cos().abs()));
        }
        if p[0].abs() < 3.45 {
            -lift
        } else {
            0.0
        }
    };
    f.map_box(lo, hi, |p, d| if d.abs() < 0.8 { d + collar(p) } else { d });
    // kilt, belt, apron
    f.add(kilt(cfg, hh), 0.08);
    let bl = pp(0.0, -0.1, 15.6);
    f.add(Stretched::new(Ring(v(0.0, 0.0, 0.0), UP, 2.05, 0.36), bl, M3::ID, v(1.24, 1.0, 1.1)), 0.06);
    let am = rot(-14.0, 0.0, 0.0);
    let ac = pp(0.0, -3.42, 12.45);
    let apron = |p: V3| {
        let d = p - ac;
        let [u, vv, w] = am.inv(d).0;
        let half = 0.72 - 0.16 * w / 3.2;
        let fan = 0.09 * (2.0 * PI * u / (0.46 * half / 0.72)).sin().abs();
        let band = (modulo(w + 3.3, 1.5) - 0.75).abs() < 0.2;
        smax(smax(u.abs() - half, w.abs() - 3.25, 0.12), vv.abs() - 0.42 + (if band { -0.1 } else { fan }), 0.1) * 0.85
    };
    f.add(Func(apron, ac - v(1.3, 1.6, 3.7), ac + v(1.3, 1.6, 3.7)), 0.05);
    f.add(Ellipsoid(pp(0.0, -2.42, 15.6), v(0.75, 0.32, 0.55), M3::ID), 0.05); // buckle
    f.sub(Ring(pp(0.0, -2.72, 15.6), v(0.0, 1.0, 0.0).unit(), 0.32, 0.07), 0.03);
    // bands
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.el[sx], jt.wr[sx]);
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        for t in [-0.32, 0.0, 0.32] {
            f.add(Ring(sh + (el - sh) * 0.6 + u * t, u.unit(), 1.0, 0.2), 0.06);
        }
        for t in [-0.3, 0.0, 0.3] {
            f.add(Ring(wr - vv * 0.25 + vv * t, vv.unit(), 0.62, 0.2), 0.06);
        }
    }
    // head, turned a little to his left
    let mm = rot(6.0, 0.0, 14.0);
    let s = 1.12;
    let c = pp(0.1, -0.75, 27.9);
    f.apply_ops(&wig(hh, c, mm, s));
    // stripes only where the wig itself makes the surface
    let mut wf = f.like();
    wf.apply_ops(&wig(hh, c, mm, s));
    let (n, lo, h) = (f.n, f.lo, f.h);
    for (i, (d, w)) in f.d.iter_mut().zip(&wf.d).enumerate() {
        if d.abs() < 0.6 && (w - *d).abs() < 0.05 {
            let (x, z) = (lo[0] + h * (i / n[1] / n[2]) as f64, lo[2] + h * (i % n[2]) as f64);
            let stripe = (0.4 + 1.6 * (2.0 * PI * (z + 0.2 * x.abs()) / 0.78).sin()).clamp(0.0, 1.0);
            *d += (0.09 * stripe * ((z - hh - 21.3) / 0.4).clamp(0.0, 1.0)) as f32;
        }
    }
    drop(wf);
    head(cfg, &mut f, c, mm, s);
    crown(cfg, &mut f, c, mm, s);
    // was-sceptre
    let hr = jt.hand[-1.0];
    let rh = cfg.r_haft(0.4);
    let (foot, top) = (v(hr[0], hr[1], hh + 0.6), v(hr[0], hr[1], hh + 27.0));
    f.add(Tube::new(&[foot + v(0.0, 0.0, 1.4), top], &[rh, rh], false), 0.05);
    for sg in [-1.0, 1.0] {
        f.add(
            limb(&[foot + v(0.0, 0.0, 1.7), foot + v(0.0, sg * 0.45, 0.8), foot + v(0.0, sg * 0.75, 0.0)], &[rh, rh, rh], 3),
            0.08,
        );
    }
    f.add(
        limb(
            &[top - v(0.0, 0.0, 0.6), top + v(0.0, -0.2, 0.35), top + v(0.0, -1.3, 0.2), top + v(0.0, -2.4, -0.7)],
            &[0.52, 0.62, 0.48, cfg.r_feature(0.34)],
            6,
        ),
        0.08,
    );
    for sg in [-1.0, 1.0] {
        f.add(limb(&[top + v(sg * 0.25, 0.1, 0.5), top + v(sg * 0.35, 0.35, 1.7)], &[0.34, cfg.r_feature(0.3)], 2), 0.06);
    }
    for z in [0.3, 0.85, 4.6, 5.1, 12.0, 12.5] {
        f.add(Ring(top - v(0.0, 0.0, 0.9 + z), UP, rh, 0.16), 0.03);
    }
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, hr, v(0.0, 0.0, 1.0), v(-1.0, 0.25, 0.0), 1.0);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    // ankh, held out by its loop
    let hl = jt.hand[1.0];
    let n = v(0.72, -0.69, 0.0).unit();
    let u = v(0.0, 0.0, 1.0).cross(n);
    let ak = M3([u, n, v(0.0, 0.0, 1.0)]);
    let w = cfg.pick(0.34, 0.52);
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, hl, n, v(0.25, 0.2, 1.0), 1.0);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    let lc = hl + v(0.0, 0.0, -1.0);
    f.add(Stretched::new(Ring(v(0.0, 0.0, 0.0), v(0.0, 1.0, 0.0).unit(), 0.92, w), lc, ak, v(1.0, 1.0, 1.4)), 0.05);
    let cb = lc + v(0.0, 0.0, -1.65);
    for q0 in [-1.55, 1.55] {
        f.add(Tube::new(&[cb, cb + u * q0], &[w, w * 1.45], true), 0.04);
    }
    f.add(Tube::new(&[cb, cb - v(0.0, 0.0, 3.0)], &[w, w * 1.5], true), 0.04);
    if cfg.fdm {
        f.map(|_, d| d - 0.08);
    }
    f.floor(hh + 0.1);
    let head_top = 29.6;
    let m_fig = f.to_solid()?;
    // river bank
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 12.4), cfg.vox(0.1));
    g.add(bank(hh, r_top, seed), 0.0);
    g.apply_ops(&small_croc(cfg, hh + 0.5));
    g.apply_ops(&papyrus(cfg, hh + 0.5, seed));
    let lp = pp(-6.0, -7.6, 0.28); // lily pad with its slit, and a bud
    g.add(Stretched::new(Sphere(v(0.0, 0.0, 0.0), 1.0), lp, M3::ID, v(1.45, 1.25, 0.32)), 0.03);
    g.sub(Cuboid(lp + v(0.9, -0.5, 0.3), v(0.9, 0.12, 0.4), 0.0, rot(0.0, 0.0, -30.0)), 0.03);
    g.add(Ellipsoid(lp + v(-2.0, 1.1, 0.35), v(0.5, 0.5, 0.8), M3::ID), 0.08);
    for (x, y, r) in [(-8.6, 0.6, 0.8), (-7.7, -0.9, 0.5), (3.5, -6.0, 0.55), (-3.4, -4.6, 0.42)] {
        g.add(Ellipsoid(pp(x, y, 0.8), v(r, r * 0.8, r * 0.6), M3::ID), 0.08);
    }
    if cfg.fdm {
        g.map(|_, d| d - 0.08);
    }
    g.floor(hh - 0.5);
    g.within(r_top - 0.2);
    figure(bevel_base(diam, cfg).union(&g.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
