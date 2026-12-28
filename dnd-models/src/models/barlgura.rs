//! Barlgura, Large, 50 mm base (#1103): a six-fingered ape demon of the Abyss coming over a fallen tree.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, interp, linspace, rot, v};
use crate::kits::monster::barlgura::{GROW, coat, horn, lock, tip};
use crate::kits::loft::muscle;
use crate::kits::monster::loft::cord;
use crate::kits::monster::undead::ik;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Finger from the knuckle b along d, bending toward n by `curl` radians at each of its joints, then a claw.
fn digit(cfg: &Cfg, f: &mut Field, b: V3, d: V3, n: V3, ln: f64, r: f64, curl: [f64; 3]) {
    let (mut p, mut a) = (b, 0.0);
    let mut pts = vec![p];
    for (c, l) in curl.into_iter().zip([0.46, 0.32, 0.22]) {
        a += c;
        p = p + (d * a.cos() + n * a.sin()) * ln * l;
        pts.push(p);
    }
    let rs = [r * 1.05, r, r * 0.92, r * 0.86];
    for i in 0..3 {
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12);
        f.add(Sphere(pts[i] - n * r * 0.12, rs[i] * 1.1), 0.12); // knuckle
    }
    let e = d * a.cos() + n * a.sin();
    let e2 = d * (a + 0.9).cos() + n * (a + 0.9).sin();
    let o = d * -a.sin() + n * a.cos();
    f.add(Sphere(pts[3], rs[3] * 1.04), 0.1);
    horn(
        cfg,
        f,
        &[pts[3] - o * r * 0.2, pts[3] + e * r * 2.0 - o * r * 0.1, pts[3] + e * r * 2.9 + e2 * r * 1.4],
        r * 0.72,
        0.34,
        0.03,
        1.9,
        6,
    );
}

/// Hand of five fingers and a thumb. d: finger direction, n: palm side, inner: the thumb's side.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, n: V3, inner: V3, s: f64, curl: [f64; 3], spread: f64, thumb: V3) {
    let d = d.unit();
    let n = (n - d * n.dot(d)).unit();
    let w = d.cross(n).unit();
    let w = if w.dot(inner) > 0.0 { w } else { -w };
    let mm = M3([w * w.dot(n.cross(d)).signum(), n, d]);
    f.add(Ellipsoid(wr + d * 1.7 * s, v(2.45 * s, 1.15 * s, 2.3 * s), mm), 0.7);
    f.add(Ellipsoid(wr + d * 1.0 * s + w * 1.5 * s + n * 0.5 * s, v(0.95 * s, 0.9 * s, 1.5 * s), mm), 0.4); // ball of the thumb
    for i in 0..5 {
        let u = (i as f64 - 2.0) / 2.0; // +1 is the finger next to the thumb
        let b = wr + (d * (3.15 - 0.45 * u * u) + w * 2.15 * u) * s;
        let e = (d + w * spread * u).unit();
        let nn = (n - e * n.dot(e)).unit();
        let ln = (4.9 - 0.75 * u * u) * s;
        if !cfg.fdm {
            // tendon over the back of the hand
            f.add(Cone(wr + d * 0.5 * s + w * 0.6 * u * s - n * 0.8 * s, b - n * 0.35 * s, 0.34 * s, 0.42 * s), 0.3);
        }
        digit(cfg, f, b, e, nn, ln, 0.74 * s, curl.map(|c| c * (1.0 + 0.12 * (3.0 * i as f64 + 1.0).sin())));
    }
    let e = (w * thumb[0] + d * thumb[1] + n * thumb[2]).unit();
    let nn = (n * 0.6 + d * 0.8 - e * (n * 0.6 + d * 0.8).dot(e)).unit();
    digit(cfg, f, wr + (d * 1.0 + w * 2.0 + n * 0.3) * s, e, nn, 3.6 * s, 0.84 * s, [0.05, 0.3, 0.35]);
}

/// Fallen trunk from a to b: furrowed bark, a splintered end at b.
fn bark<'a>(cfg: &Cfg, a: V3, b: V3, r: f64, nz: &'a Noise3, seed: u64) -> impl Prim + 'a {
    let (ax, ll) = ((b - a).unit(), (b - a).len());
    let e1 = ax.cross(UP).unit();
    let e2 = e1.cross(ax);
    let mut rng = Rng::new(seed);
    let ph = rng.uniforms(0.0, 6.28, 5);
    let (coarse, fine) = (cfg.pick(1.9, 0.4), cfg.pick(0.8, 0.0));
    let shape = move |p: V3| {
        let q = p - a;
        let (t, u, w) = (q.dot(ax), q.dot(e1), q.dot(e2));
        let (rr, th) = ((u * u + w * w).sqrt(), w.atan2(u));
        let wob = 0.9 * nz.at(p * 0.55);
        let ridge = (7.5 * th + wob * 1.7 + 0.22 * t).sin().abs();
        let cross = (1.0 - (0.62 * t + 2.0 * (3.0 * th + ph[0]).sin() + wob).sin().abs() / 0.16).clamp(0.0, 1.0);
        let rad = r * (1.0 + 0.05 * (0.4 * t + ph[1]).sin()) + 0.42 * (ridge * 1.6).min(1.0) - 0.25 * cross;
        let jag = coarse * nz.at(v(u * 0.85 + ph[2], w * 0.85, t * 0.06))
            + fine * nz.at(v(u * 1.9, w * 1.9 + ph[3], t * 0.06))
            + 0.25 * u;
        let end = (t - (ll - 1.6 + jag)) * 0.55;
        let rings = 0.13 * (rr * 5.2).sin();
        ((rr - rad) * 0.72).max(end).max(rings - t)
    };
    let m = V3::splat(r + 1.3);
    Func(shape, a.min(b) - m, a.max(b) + m)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1103;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let mut f =
        Field::new(v(-r_b - 0.4, -r_b - 0.4, hh - 0.7), v(r_b + 0.4, r_b + 0.4, hh + 53.0), cfg.vox(cfg.pick(0.18, 0.18)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(1.0, seed);
    let stone = |p: V3| 0.22 * nz.at(p * 0.5) + 0.09 * nz.at(p * 1.5);
    // trunk: a barrel chest over a narrow pelvis, leaning forward
    let (pelvis, belly, chest) = (pp(0.3, 6.6, 13.6), pp(0.2, 3.6, 17.6), pp(-0.3, 0.0, 23.2));
    let mc = rot(28.0, -7.0, -9.0);
    let cc = Local { c: chest, r: mc, s: 1.0 };
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(pelvis, v(4.8, 4.2, 4.0), M3::ID), 0.0));
    ops.push(add(Ellipsoid(belly, v(5.6, 5.2, 5.2), M3::ID), 1.6));
    ops.push(add(cc.ell(v(0.0, 0.0, 0.0), v(7.4, 5.6, 6.0), M3::ID), 1.8));
    ops.push(add(cc.ell(v(0.0, 2.2, 3.0), v(6.4, 4.0, 3.6), M3::ID), 1.4)); // hump of the shoulders
    for sx in [-1.0, 1.0] {
        ops.push(add(cc.ell(v(sx * 2.75, -4.1, 1.5), v(3.0, 1.9, 2.35), rot(0.0, sx * 14.0, 0.0)), 0.45)); // pectorals
        ops.push(add(cc.ell(v(sx * 6.2, 1.4, -0.4), v(2.0, 3.4, 4.6), M3::ID), 1.0));
        for i in 0..3 {
            ops.push(add(cc.ell(v(sx * 1.35, -5.0 + 0.3 * i as f64, -2.2 - 2.0 * i as f64), v(1.4, 1.2, 1.05), M3::ID), 0.45));
        }
        for i in 0..3 {
            // ribs showing at the flank
            ops.push(add(
                Tube::new(
                    &spline(
                        &[
                            cc.p(v(sx * 7.2, -0.6, -0.6 - 1.4 * i as f64)),
                            cc.p(v(sx * 5.6, -3.7, -1.5 - 1.4 * i as f64)),
                            cc.p(v(sx * 3.4, -4.7, -1.1 - 1.5 * i as f64)),
                        ],
                        5,
                    ),
                    &vec![0.5; 11],
                    false,
                ),
                0.5,
            ));
        }
    }
    // legs: short and bowed
    let feet = Pair([[pp(-9.3, 4.2, 2.5), v(-0.55, -1.0, 0.0)], [pp(9.6, 2.4, 2.5), v(0.5, -1.0, 0.0)]]);
    let mut legs = Pair([[V3::splat(0.0); 3]; 2]);
    for sx in [-1.0, 1.0] {
        let [an, _] = feet[sx];
        let hip = pelvis + v(sx * 3.4, -0.4, -0.6);
        let kn = pp(sx * 11.0, -0.6 + (if sx < 0.0 { 1.0 } else { 0.0 }), 10.4);
        legs.0[usize::from(sx > 0.0)] = [hip, kn, an];
        ops.push(add(muscle(hip - (kn - hip).unit() * 1.5, kn + (kn - hip).unit() * 0.6, 3.4, 3.1, 0.5), 1.0));
        ops.push(add(Cone(hip, kn, 3.1, 2.1), 0.8));
        ops.push(add(Sphere(kn, 2.15), 0.5));
        ops.push(add(Cone(kn, an, 1.9, 1.45), 0.4));
        ops.push(add(muscle(kn + v(0.0, 0.8, -0.2), an + v(0.0, 0.7, 1.5), 1.9, 2.0, 0.5), 0.5));
    }
    // arms, longer than the legs
    let (wr_l, wr_r) = (pp(11.4, -6.6, 8.9), pp(-17.2, -3.2, 37.2));
    let (sh_l, sh_r) = (cc.p(v(8.0, -0.2, 2.6)), cc.p(v(-7.9, 0.0, 3.4)));
    let mut arms = Pair([[V3::splat(0.0); 3]; 2]);
    for (sx, sh, wr, pole) in [(1.0, sh_l, wr_l, v(1.0, 0.5, 0.15)), (-1.0, sh_r, wr_r, v(-1.0, 0.9, -0.5))] {
        let el = ik(sh, wr, 10.4, 10.6, pole);
        arms.0[usize::from(sx > 0.0)] = [sh, el, wr];
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        ops.push(add(Sphere(sh, 3.5), 1.2));
        ops.push(add(muscle(sh - u * 2.6, sh + u * 5.4, 3.3, 3.2, 0.5), 0.6));
        ops.push(add(Cone(sh, el, 2.7, 1.9), 0.6));
        let fr = (vv - u * vv.dot(u)).unit();
        ops.push(add(muscle(sh + u * 2.5 + fr * 1.1, el - u * 0.6 + fr * 0.8, 1.9, 1.8, 0.5), 0.35)); // biceps
        ops.push(add(muscle(sh + u * 2.5 - fr * 1.2, el - u * 0.4 - fr * 0.7, 2.0, 1.8, 0.5), 0.35)); // triceps
        ops.push(add(Sphere(el - fr * 0.4, 2.05), 0.4));
        ops.push(add(Cone(el, wr, 2.1, 1.45), 0.5));
        ops.push(add(muscle(el - vv * 0.4, el + vv * 7.0, 2.6, 2.5, 0.5), 0.5));
    }
    // neck
    let hc = pp(-0.6, -9.2, 27.6);
    ops.push(add(Cone(cc.p(v(0.0, 0.4, 3.6)), hc + v(0.0, 2.0, 0.2), 4.4, 3.3), 1.2));
    f.apply_ops(&ops);
    let snap = Field { d: f.d.clone(), ..f };
    // fur
    let front = |d: V3| mc.inv(d)[1];
    let down = cc.r * v(0.0, 0.15, -1.0);
    coat(
        cfg,
        &mut f,
        &snap,
        &mut rng,
        cc.p(v(0.0, 0.8, 5.0)),
        belly + v(0.0, 1.2, 0.0),
        8,
        24,
        down,
        4.8,
        0.78,
        9.5,
        &|_, d| front(d) < -0.05,
        0.5,
        0.3,
    );
    coat(
        cfg,
        &mut f,
        &snap,
        &mut rng,
        belly + v(0.0, 0.8, 1.0),
        pelvis + v(0.0, 0.4, -1.5),
        5,
        20,
        v(0.0, 0.2, -1.0),
        4.2,
        0.75,
        7.0,
        &|_, d| d[1] < -0.35,
        0.5,
        0.3,
    );
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = arms[sx];
        let (u, vv) = ((el - sh).unit(), (wr - el).unit());
        let inn = v(-sx, 0.0, 0.0);
        coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            sh - u * 0.6,
            el - u * 0.5,
            5,
            13,
            u,
            4.6,
            0.75,
            4.6,
            &|_, d| d.dot(inn) > 0.6,
            0.5,
            0.3,
        );
        for _ in 0..44 {
            // cap of the shoulder
            let d = ((if sx > 0.0 { v(0.7, -0.15, 0.8) } else { v(-0.25, -0.75, 0.55) }) + rng.normal3(0.0, 0.45)).unit();
            if let Some(p) = snap.surface_point(sh, d, 7.5) {
                let tg = (u - UP * 0.3 + d * 0.1 - d * (u - UP * 0.3).dot(d)).unit();
                let l = rng.uniform(3.6, 4.8);
                f.add(
                    lock(cfg, p - d * 0.3, tg + d * 0.3, l, 0.75, d.cross(tg), (tg - UP * 0.4 - d * 0.2).unit(), 0.4, 11, 0.1),
                    0.08,
                );
            }
        }
        // the ape's forearm hair: long, and hanging where the arm is raised
        coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            el - vv * 0.8,
            wr - vv * 1.2,
            6,
            12,
            if sx > 0.0 { vv } else { -vv * 0.4 - UP * 0.6 },
            4.6,
            0.75,
            3.9,
            &|_, _| false,
            if sx > 0.0 { 0.6 } else { 1.0 },
            0.3,
        );
        let [hip, kn, an] = legs[sx];
        coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            hip + (kn - hip).unit() * 1.0,
            kn,
            4,
            13,
            (kn - hip).unit() * 0.5 - UP * 0.7,
            4.0,
            0.72,
            4.3,
            &|_, d| d.dot(inn) > 0.75,
            0.5,
            0.3,
        );
        coat(
            cfg,
            &mut f,
            &snap,
            &mut rng,
            kn + (an - kn) * 0.12,
            an - (an - kn) * 0.12,
            3,
            11,
            an - kn,
            3.6,
            0.7,
            3.4,
            &|_, _| false,
            0.5,
            0.3,
        );
    }
    // nape and mane, standing up a little
    coat(
        cfg,
        &mut f,
        &snap,
        &mut rng,
        hc + v(0.0, 2.6, 0.6),
        cc.p(v(0.0, 1.6, 4.2)),
        4,
        17,
        v(0.0, 1.0, -0.15),
        5.2,
        0.85,
        7.0,
        &|_, d| d[2] < -0.35,
        0.35,
        0.55,
    );
    // hands
    hand(
        cfg,
        &mut f,
        wr_l,
        v(0.12, -1.0, -0.12),
        v(0.0, -0.1, -1.0),
        v(-1.0, 0.0, 0.0),
        1.0,
        [0.2, 0.55, 0.5],
        0.3,
        v(1.0, 0.45, 0.35),
    );
    let v_r = (arms[-1.0][2] - arms[-1.0][1]).unit();
    hand(
        cfg,
        &mut f,
        wr_r,
        (v_r * 0.5 + v(0.1, 0.25, 1.0)).unit(),
        v(0.2, -1.0, 0.1),
        v(1.0, 0.0, 0.0),
        1.06,
        [0.05, 0.38, 0.42],
        0.55,
        v(1.0, 0.55, 0.35),
    );
    // feet: five toes and an opposed big toe
    for sx in [-1.0, 1.0] {
        let [an, toe] = feet[sx];
        let d = toe.unit();
        let w = UP.cross(d).unit();
        let w = if (w[0] * sx) < 0.0 { w } else { -w }; // inner side
        let g = an - UP * (an[2] - hh - 1.15);
        f.add(Ellipsoid(g - d * 0.6 + UP * 0.35, v(1.75, 1.75, 1.35), M3::ID), 0.6);
        let mm = M3([d.cross(UP), d, UP]);
        f.add(Ellipsoid(g + d * 1.7, v(2.25, 2.7, 1.05), mm), 0.6);
        for i in 0..5 {
            let q = (i as f64 - 2.0) / 2.0;
            let e = (d + w * 0.28 * q).unit();
            digit(
                cfg,
                &mut f,
                g + d * (3.6 - 0.4 * q * q) + w * 1.9 * q + UP * 0.05,
                e,
                -UP,
                3.1 - 0.4 * q * q,
                0.72,
                [-0.12, 0.3, 0.2],
            );
        }
        let e = (w + d * 0.45).unit();
        digit(cfg, &mut f, g + w * 1.5 + d * 0.5, e, -UP, 3.2, 0.85, [-0.05, 0.2, 0.2]);
    }
    // head
    let mh = rot(4.0, 6.0, -10.0);
    let kk = Local { c: hc, r: mh, s: 1.12 };
    let mut h = Vec::new();
    h.push(add(kk.ell(v(0.0, 0.6, 0.9), v(3.5, 3.7, 3.2), M3::ID), 0.0));
    h.push(add(kk.cone(v(0.0, -0.8, 3.2), v(0.0, 2.6, 3.6), 1.0, 1.3), 0.9)); // sagittal crest
    for sx in [-1.0, 1.0] {
        h.push(add(kk.ell(v(sx * 3.3, -0.9, -0.7), v(1.0, 0.85, 2.2), rot(0.0, sx * -10.0, sx * 24.0)), 0.5)); // cheek pads
    }
    h.push(add(kk.ell(v(0.0, -2.7, -0.7), v(2.45, 2.3, 1.65), M3::ID), 0.6)); // upper muzzle
    let jaw = rot(27.0, 0.0, 0.0);
    h.push(add(kk.ell(v(0.0, -1.9, -4.15), v(2.5, 2.9, 1.15), jaw), 0.4)); // dropped lower jaw
    h.push(add(kk.ell(v(0.0, -3.6, -5.0), v(1.7, 1.1, 1.0), jaw), 0.4)); // chin
    for sx in [-1.0, 1.0] {
        h.push(add(kk.cone(v(sx * 2.5, 0.2, -1.0), v(sx * 2.2, -0.9, -3.8), 1.15, 1.0), 0.4));
    }
    h.push(sub(kk.ell(v(0.0, -3.6, -2.7), v(1.95, 3.0, 1.25), rot(13.0, 0.0, 0.0)), 0.2)); // mouth
    h.push(add(kk.ell(v(0.0, -2.7, -3.55), v(0.95, 1.9, 0.42), jaw), 0.15)); // tongue
    f.apply_ops(&h);
    // lips, brow, eyes, nose
    f.add(
        Tube::new(
            &spline(
                &[
                    kk.p(v(-2.05, -2.7, -1.75)),
                    kk.p(v(-1.45, -4.3, -1.3)),
                    kk.p(v(0.0, -4.95, -1.1)),
                    kk.p(v(1.45, -4.3, -1.3)),
                    kk.p(v(2.05, -2.7, -1.75)),
                ],
                6,
            ),
            &vec![0.42; 25],
            false,
        ),
        0.2,
    );
    f.add(
        Tube::new(
            &spline(
                &[
                    kk.p(v(-2.05, -2.4, -3.2)),
                    kk.p(v(-1.75, -4.1, -4.1)),
                    kk.p(v(0.0, -4.75, -4.4)),
                    kk.p(v(1.75, -4.1, -4.1)),
                    kk.p(v(2.05, -2.4, -3.2)),
                ],
                6,
            ),
            &vec![0.45; 25],
            false,
        ),
        0.2,
    );
    for sx in [-1.0, 1.0] {
        f.sub(kk.ell(v(sx * 1.4, -3.05, 1.35), v(0.95, 0.8, 0.62), rot(0.0, sx * -14.0, 0.0)), 0.15);
        f.add(kk.sphere(v(sx * 1.4, -2.95, 1.22), 0.62), 0.04);
        f.add(kk.ell(v(sx * 1.42, -3.15, 0.66), v(0.8, 0.45, 0.24), rot(0.0, sx * -8.0, 0.0)), 0.1); // lower lid
        // brow
        f.add(
            Tube::new(
                &spline(&[kk.p(v(sx * 0.2, -3.3, 1.8)), kk.p(v(sx * 1.35, -3.1, 2.4)), kk.p(v(sx * 2.7, -1.95, 2.6))], 6),
                &linspace(0.8, 0.75, 13).collect::<Vec<_>>(),
                false,
            ),
            0.9,
        );
        if !cfg.fdm {
            f.sub(kk.sphere(v(sx * 1.33, -3.62, 1.2), 0.2), 0.03); // pupil
        }
        f.add(kk.ell(v(sx * 0.72, -4.3, 0.1), v(0.72, 0.62, 0.55), M3::ID), 0.25); // nostril wings
        f.sub(kk.ell(v(sx * 0.68, -4.95, 0.02), v(0.34, 0.45, 0.26), rot(0.0, sx * 20.0, 0.0)), 0.1);
        for i in 0..3 {
            // snarl wrinkles
            f.add(
                Tube::new(
                    &spline(
                        &[
                            kk.p(v(sx * 0.55, -4.05 + 0.22 * i as f64, 0.72 + 0.32 * i as f64 - 0.1)),
                            kk.p(v(sx * 1.25, -3.95 + 0.25 * i as f64, 0.32 + 0.2 * i as f64)),
                            kk.p(v(sx * 2.0, -3.25 + 0.1 * i as f64, -0.45 - 0.05 * i as f64)),
                        ],
                        5,
                    ),
                    &vec![0.27; 11],
                    false,
                ),
                0.12,
            );
        }
        let e = kk.p(v(sx * 3.5, 1.5, 0.9)); // ear: a small cup
        let ed = (mh * v(sx * 1.0, 0.1, 0.35)).unit();
        f.add(Ellipsoid(e + ed * 0.7, v(1.35, 0.75, 1.5), mh * rot(0.0, sx * 20.0, sx * 25.0)), 0.2);
        f.sub(Ellipsoid(e + ed * 0.8 + mh * v(0.0, -0.75, 0.0), v(0.75, 0.5, 0.9), mh * rot(0.0, sx * 20.0, sx * 25.0)), 0.12);
        // tusks up from the lower jaw, fangs down from the upper
        horn(
            cfg,
            &mut f,
            &[
                kk.p(v(sx * 1.75, -3.7, -4.2)),
                kk.p(v(sx * 2.35, -4.75, -3.0)),
                kk.p(v(sx * 2.6, -4.95, -1.4)),
                kk.p(v(sx * 2.3, -4.7, 0.3)),
            ],
            0.82,
            0.28,
            0.12,
            1.9,
            6,
        );
        horn(
            cfg,
            &mut f,
            &[kk.p(v(sx * 1.45, -4.05, -1.4)), kk.p(v(sx * 1.5, -4.3, -2.3)), kk.p(v(sx * 1.45, -4.2, -3.2))],
            0.6,
            0.26,
            0.06,
            1.8,
            6,
        );
        for [x, y] in [[0.35, -4.6], [0.95, -4.4]] {
            // incisors
            f.add(kk.cone(v(sx * x, y, -1.4), v(sx * x, y - 0.05, -2.05), 0.34, tip(cfg, 0.31)), 0.04);
            f.add(kk.cone(v(sx * x, y + 0.25, -4.3), v(sx * x, y + 0.1, -3.5), 0.34, tip(cfg, 0.31)), 0.04);
        }
        for y in [-3.2, -2.5] {
            // side teeth
            f.add(kk.cone(v(sx * 1.8, y, -1.6), v(sx * 1.75, y - 0.05, -2.35), 0.38, tip(cfg, 0.31)), 0.04);
            f.add(kk.cone(v(sx * 1.85, y + 0.2, -3.6), v(sx * 1.8, y, -2.95), 0.38, tip(cfg, 0.31)), 0.04);
        }
    }
    // hair of the head: a crest swept back, and a beard along the jaw
    for i in 0..5 {
        for j in -2..3 {
            let q = v(
                j as f64 * 0.95 + rng.uniform(-0.15, 0.15),
                -1.5 + 1.15 * i as f64 + 0.25 * (j as f64).abs(),
                4.0 - 0.38 * j as f64 * j as f64 - 0.05 * i as f64 * i as f64,
            );
            let (i, j) = (i as f64, j as f64);
            let l = rng.uniform(3.6, 4.6);
            let wob = rng.uniform(-0.1, 0.1);
            let (d, side, bend) = (v(j * 0.22, 0.75, 0.85 - 0.1 * i), v(1.0, 0.0, -0.35 * j), v(j * 0.2, 1.0, -0.35));
            f.add(lock(cfg, kk.p(q), mh * d, l, 0.72, mh * side, mh * bend, 0.34, 11, wob), 0.1);
        }
    }
    for sx in [-1.0, 1.0] {
        for i in 0..5 {
            let q = v(sx * (3.55 - 0.1 * i as f64), 0.7 - 0.55 * i as f64, -1.6 - 0.75 * i as f64);
            let l = rng.uniform(3.2, 4.2);
            let (d, side, bend) = (v(sx * 0.7, 0.35, -0.7), v(0.2, 1.0, 0.0), v(sx * 0.05, 0.3, -1.0));
            f.add(lock(cfg, kk.p(q), mh * d, l, 0.7, mh * side, mh * bend, 0.34, 11, 0.1), 0.12);
        }
    }
    for j in -2..3 {
        let j = j as f64;
        let (q, d, bend) = (v(j * 0.65, -3.5 + 0.2 * j.abs(), -5.6), v(j * 0.15, -0.35, -1.0), v(0.0, 0.3, -1.0));
        f.add(lock(cfg, kk.p(q), mh * d, 3.4 - 0.35 * j.abs(), 0.62, mh * v(1.0, 0.0, 0.0), mh * bend, 0.34, 11, 0.1), 0.12);
    }
    let head_top = kk.p(v(0.0, 1.0, 4.6))[2] - hh;
    // hide: fine grain on the bare skin
    f.map(|p, d| if d.abs() < 0.4 { d + 0.05 * nz.at(p * 1.1) } else { d });
    // the fallen tree
    let (ta, tb) = (pp(-17.6, -13.6, 2.6), pp(18.6, -9.6, 3.1));
    let tax = (tb - ta).unit();
    f.add(bark(cfg, ta, tb, 3.35, &nz, seed), 0.05);
    let br = ta + tax * 4.5;
    f.add(
        Displace(
            cord(&[br, br + v(0.4, -0.6, 3.6), br + v(-0.8, -1.0, 6.6), br + v(-0.5, -1.4, 9.0)], &[1.5, 1.05, 0.85, 0.6]),
            move |p: V3| 0.12 * (5.0 * (p[1] - br[1]).atan2(p[0] - br[0])).sin(),
            0.15,
        ),
        0.5,
    );
    f.add(cord(&[br + v(-0.6, -0.95, 6.0), br + v(-2.2, -1.2, 7.6), br + v(-2.7, -1.0, 9.4)], &[0.75, 0.6, 0.45]), 0.2);
    for i in 0..4 {
        // furrows clawed in the bark
        let a = ta + tax * (14.2 + 1.35 * i as f64);
        let pts = linspace(12.0, 92.0, 12)
            .map(|t| a + rot(t, 0.0, 0.0) * v(0.0, 0.0, 3.7) + tax * (t - 60.0) * 0.012)
            .collect::<Vec<_>>();
        f.sub(
            Tube::new(
                &pts,
                &linspace(0.0, 1.0, 12)
                    .map(|t| interp(t, &[0.0, 0.3, 1.0], &[0.12, cfg.pick(0.36, 0.5), 0.15]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.08,
        );
    }
    // kettle hat, stoved in
    let ss = Local { c: pp(-14.8, 9.6, 1.5), r: rot(-24.0, 14.0, 20.0), s: 1.0 };
    f.add(ss.ell(v(0.0, 0.0, 0.3), v(2.9, 2.9, 3.0), M3::ID), 0.0);
    f.add(Displace(ss.ell(v(0.0, 0.0, 0.0), v(4.5, 4.5, 0.62), M3::ID), |p: V3| 0.1 * nz.at(p * 0.4), 0.12), 0.2);
    f.add(
        Tube::new(
            &linspace(0.0, 2.0 * PI, 41).map(|a| ss.p(v(4.35 * a.cos(), 4.35 * a.sin(), 0.0))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.42, 0.5); 41],
            false,
        ),
        0.08,
    );
    f.add(
        Tube::new(
            &linspace(0.0, PI, 21).map(|a| ss.p(v(0.0, 3.0 * a.cos(), 0.3 + 3.1 * a.sin()))).collect::<Vec<_>>(),
            &vec![0.42; 21],
            false,
        ),
        0.1,
    );
    for i in 0..10 {
        let a = 2.0 * PI * i as f64 / 10.0;
        f.add(ss.sphere(v(2.95 * a.cos(), 2.95 * a.sin(), 0.95), 0.36), 0.04);
    }
    f.sub(ss.ell(v(2.0, -1.2, 3.1), v(1.7, 1.5, 1.3), M3::ID), 0.25);
    // snapped spear
    let r = cfg.pick(0.52, 0.6);
    let (a, b) = (pp(3.0, 18.6, 0.75), pp(14.6, 14.2, 0.85));
    let d = (b - a).unit();
    f.add(Cone(a, b, r, r), 0.12);
    for g in [-1.0, 0.0, 1.0] {
        f.add(Cone(a, a - d * (1.6 + 0.5 * g) + v(0.0, 0.3 * g, 0.2 * g), 0.36, tip(cfg, 0.26)), 0.1);
    }
    let s = d.cross(UP);
    let mm = M3([d, s, d.cross(s)]);
    f.add(Ellipsoid(b + d * 2.6, v(3.2, 1.35, 0.55), mm), 0.05);
    f.add(Cone(b + d * 0.2, b + d * 5.2, 0.55, 0.36), 0.1);
    for i in 0..3 {
        f.add(Ring(b - d * (0.2 + 0.75 * i as f64), d.unit(), r + 0.08, 0.3), 0.05);
    }
    // stones and toadstools
    for (x, y, q) in [
        (17.5, 6.0, 2.0),
        (19.8, 2.6, 1.2),
        (-19.6, 1.4, 1.5),
        (-3.0, 17.2, 1.8),
        (-6.2, 19.4, 1.1),
        (0.5, -19.8, 1.4),
        (12.5, -17.4, 1.1),
        (15.8, 9.4, 1.0),
    ] {
        f.add(Displace(Ellipsoid(pp(x, y, 0.2), v(q * 1.25, q, q * 0.85), rot(9.0, 12.0, 57.0 * x)), &stone, 0.35), 0.25);
    }
    for (x, y, q) in
        [(-9.2_f64, -18.6_f64, 1.3_f64), (-7.0, -19.6, 0.95), (-11.6, -18.0, 0.85), (7.6, 19.4, 1.1), (5.6, 20.4, 0.8)]
    {
        let t = pp(x, y, 1.6 * q + 0.5);
        f.add(Cone(pp(x, y, -0.2), t, 0.5 * q.powf(0.5) + 0.05, 0.42 * q.powf(0.5) + 0.05), 0.2);
        f.add(Ellipsoid(t, v(1.25 * q, 1.25 * q, 0.85 * q), rot(8.0, -6.0, 0.0)), 0.1);
    }
    if cfg.fdm {
        f.map(|_, d| d - GROW);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    f.fill_voids();
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
