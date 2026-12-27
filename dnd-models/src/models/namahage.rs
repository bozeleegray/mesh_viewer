//! Namahage, Medium, 25 mm base: the New Year's Eve ogre-visitors of the Oga Peninsula (Akita), demon-gods who come
//! down from the mountains in snowy darkness, wearing great red-faced ogre masks and straw capes, stamping into houses
//! with knives and buckets, roaring "Are there any crybabies here? Any lazy children?" to scare idleness out of the
//! household. It strides through the snow, a huge deba knife raised in one hand and a wooden bucket in the other,
//! its shaggy straw cape and leggings bristling.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// A ring of n hanging straw bunches round `top` (radius r), varied in length, splay and twist; on resin each
/// bunch is three fused strands, so fine grooves run down it.
fn straw(cfg: &Cfg, f: &mut Field, top: V3, n: usize, r: f64, length: f64, z_jit: f64, phase: f64, out: f64, k: f64, width: f64) {
    let key = top[0] * 131.0 + top[1] * 71.0 + top[2] * 37.0 + phase * 997.0;
    let mut rng = Rng::new(key.abs() as u64 % 100_000);
    for j in 0..n {
        let a = phase + j as f64 * 2.0 * PI / n as f64 + rng.uniform(-0.12, 0.12);
        let d = v(a.cos(), a.sin(), 0.0);
        let sd = v(-a.sin(), a.cos(), 0.0);
        let p = top + d * r;
        let l = length * (1.0 - z_jit + z_jit * (j * 7 % 5) as f64 / 4.0) * rng.uniform(0.75, 1.3);
        let o = out * rng.uniform(0.4, 1.7);
        let tw = rng.uniform(-0.3, 0.3);
        let tip = p + d * o * l + sd * tw * l + v(0.0, 0.0, -l);
        let mid = (p + tip) / 2.0 + d * 0.12 * l;
        if cfg.fdm {
            f.add(taper(&spline(&[p, mid, tip], 2), width.max(0.52), 0.47), k);
        } else {
            for sgn in [-1.0, 0.0, 1.0] {
                let off = sd * sgn * width * 0.62;
                f.add(taper(&spline(&[p + off * 0.8, mid + off, tip + off * (1.2 + 0.3 * sgn * tw)], 2), 0.31, 0.28), k * 0.5);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4141;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 20.0), cfg.vox(0.075));
    let nz = Noise3::new(0.8, SEED);
    let g = h + 0.2;

    // snow drifts
    for (x, y, sxs, sy, sz) in
        [(-6.0, 4.5, 3.5, 2.6, 1.3), (6.5, 3.5, 3.0, 2.8, 1.1), (5.5, -6.0, 2.6, 2.0, 0.9), (-6.5, -5.0, 2.2, 2.0, 0.8)]
    {
        f.add(
            Displace(Ellipsoid(v(x, y, g), v(sxs, sy, sz), M3::ID), |p: V3| 0.12 * nz.at(v(p[0] * 1.2, p[1] * 1.2, p[2])), 0.15),
            0.5,
        );
    }

    // striding legs in straw leggings and boots
    let c = v(0.0, 0.5, 0.0);
    let hip = v(c[0], c[1], g + 6.0);
    for (sx, dy) in [(-1.0, -1.6), (1.0, 1.3)] {
        // the front foot raised mid-stamp
        let ft = v(c[0] + sx * 1.1, c[1] + dy, g + (if sx < 0.0 { 1.1 } else { 0.0 }));
        let kn = (hip + ft) / 2.0 + v(sx * 0.2, if dy < 0.0 { -0.5 } else { 0.2 }, 0.3);
        f.add(Tube::new(&[hip + v(sx * 0.8, 0.0, 0.0), kn, ft + UP], &[1.0, 0.8, 0.75], false), 0.3);
        // straw boot
        f.add(Ellipsoid(ft + v(0.0, -0.4, 0.5), v(0.85, 1.3, 0.6), M3::ID), 0.2);
        for z in [0.35, 0.65] {
            let q = ft + (kn - ft) * z + v(0.0, 0.0, 0.5);
            // straw leggings
            straw(cfg, &mut f, q, 8, 0.75, 1.2, 0.3, z * 3.0, 0.2, 0.08, 0.42);
        }
    }
    // snow bursting up under the stamping foot, kicked-up clumps, and a trail of footprints behind
    let sf = v(c[0] - 1.1, c[1] - 2.0, g);
    for (o, rs) in [
        (v(0.0, 0.0, 0.3), 1.1),
        (v(0.6, -0.6, 0.6), 0.75),
        (v(-0.7, -0.4, 0.5), 0.7),
        (v(0.1, -1.0, 0.9), 0.6),
        (v(-0.3, 0.2, 1.0), 0.8),
    ] {
        f.add(Displace(Sphere(sf + o, rs), |p: V3| 0.1 * nz.at(p * 3.0), 0.12), 0.4);
    }
    // flying clumps on spray stalks
    for (o, rs) in [(v(1.2, -1.6, 1.6), 0.42), (v(-1.3, -1.4, 1.9), 0.38), (v(0.4, -2.2, 2.3), 0.35)] {
        f.add(Tube::new(&[sf + v(o[0] * 0.4, o[1] * 0.4, 0.8), sf + o], &[fp(0.35, 0.47), fp(0.3, 0.47)], false), 0.2);
        f.add(Displace(Sphere(sf + o, rs + 0.1), |p: V3| 0.08 * nz.at(p * 4.0), 0.1), 0.15);
    }
    let tr = v(c[0] + 0.6, c[1] + 6.0, g);
    // snow trail
    f.add(Displace(Ellipsoid(tr, v(2.2, 3.8, 0.7), M3::ID), |p: V3| 0.08 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2])), 0.1), 0.5);
    for (dx, dy, sg) in [(-0.6, -2.4, 1.0), (0.8, -0.6, -1.0), (-0.5, 1.2, 1.0), (0.7, 2.9, -1.0)] {
        // footprints
        f.sub(Ellipsoid(tr + v(dx, dy, 0.65), v(0.6, 0.95, 0.35), rot(0.0, 0.0, 8.0 * sg)), 0.06);
    }

    // layered straw kede skirt and cape
    // bulky body
    f.add(Ellipsoid(v(c[0], c[1], g + 7.8), v(2.4, 1.9, 2.4), M3::ID), 0.8);
    // skirt
    straw(cfg, &mut f, v(c[0], c[1], g + 7.0), 18, 2.0, 3.6, 0.25, 0.0, 0.25, 0.15, 0.55);
    // straw rope belt
    f.add(Ring(v(c[0], c[1], g + 7.1), UP, 2.1, fp(0.38, 0.48)), 0.15);
    // cape tier
    straw(cfg, &mut f, v(c[0], c[1] + 0.2, g + 10.6), 16, 2.0, 3.2, 0.3, 0.2, 0.25, 0.15, 0.55);

    // arms in straw sleeves: right raises the deba knife, left swings a bucket
    let sh_y = c[1];
    let mut hands = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = v(c[0] + sx * 2.2, sh_y, g + 10.0);
        let (el, hd) = if sx < 0.0 {
            let el = sh + v(-1.2, -0.6, 1.3);
            let hd = el + v(0.2, -0.6, 2.2);
            (el, hd)
        } else {
            let el = sh + v(1.0, -0.4, -1.8);
            let hd = el + v(0.3, -0.6, -1.7);
            (el, hd)
        };
        f.add(Tube::new(&[sh, el, hd], &[1.0, 0.8, 0.6], false), 0.4);
        for t in [0.3, 0.75] {
            let q = if t < 0.5 { sh + (el - sh) * t * 2.0 } else { el + (hd - el) * (t - 0.5) * 2.0 };
            // straw sleeve tufts
            straw(cfg, &mut f, q, 7, 0.8, 1.3, 0.3, t * 4.0, 0.25, 0.08, 0.42);
        }
        f.add(Sphere(hd, 0.6), 0.15);
        hands.push(hd);
    }
    // deba knife raised high
    let kh = hands[0];
    // handle
    f.add(even(&[kh + v(0.0, 0.0, -0.9), kh + v(0.0, 0.0, 0.9)], 0.4), 0.05);
    let kb = kh + v(0.0, 0.0, 0.9);
    // collar
    f.add(Cuboid(kb + v(0.0, 0.0, 0.05), v(0.5, 0.5, 0.12), 0.05, M3::ID), 0.03);
    let (ts, te) = (fp(0.34, 0.47), fp(0.28, 0.47));
    // broad cleaver facing forward: straight spine, curved belly, a bevel along the edge
    let deba = |p: V3| {
        let u = p[0] - kb[0];
        let z = (p[2] - kb[2]).clamp(0.0, 3.8);
        let ue = -(1.25 + 0.4 * (PI * z / 4.4).sin()) + 0.25 * (z - 3.0).max(0.0).powi(2);
        let half = te + (ts - te) * ((u - ue) / 0.45).clamp(0.0, 1.0);
        (((p[1] - kb[1]).abs() - half).max((u - 0.35).max(ue - u)) * 0.85).max((kb[2] - p[2]).max(p[2] - kb[2] - 3.8))
    };

    f.add(Func(&deba, kb - v(2.2, 1.0, 0.3), kb + v(1.0, 1.0, 4.2)), 0.04);
    // wooden bucket in the left hand
    let bh = hands[1];
    let bc = bh + v(0.25, -0.2, -2.7);
    f.add(
        Func(
            |p: V3| {
                (((p[0] - bc[0]).powi(2) + (p[1] - bc[1]).powi(2)).sqrt() - (1.5 + 0.12 * (p[2] - bc[2])))
                    .max((p[2] - bc[2]).abs() - 1.3)
            },
            bc - V3::splat(2.0),
            bc + V3::splat(2.0),
        ),
        0.05,
    );
    for z in [-0.8, 0.8] {
        // hoops
        f.add(Ring(bc + v(0.0, 0.0, z), UP, 1.5 + 0.12 * z + 0.05, fp(0.16, 0.3)), 0.02);
    }
    // lid, pushed aside
    f.add(
        Func(
            |p: V3| {
                (((p[0] - bc[0] - 0.25).powi(2) + (p[1] - bc[1]).powi(2)).sqrt() - 1.45)
                    .max((p[2] - bc[2] - 1.42).abs() - fp(0.14, 0.47))
            },
            bc + v(-1.6, -1.8, 1.0),
            bc + v(2.0, 1.8, 2.0),
        ),
        0.04,
    );
    // lid knob
    f.add(Sphere(bc + v(0.25, 0.0, 1.75), 0.32), 0.04);
    // ladle handle
    f.add(even(&[bc + v(-1.1, -0.3, 1.0), bc + v(-2.0, -0.6, 2.4)], fp(0.22, 0.47)), 0.04);
    // rope handle
    f.add(even(&spline(&[bc + v(-1.45, 0.0, 1.2), bh + v(0.0, 0.0, 0.1), bc + v(1.55, 0.0, 1.2)], 2), fp(0.3, 0.47)), 0.04);

    // the great ogre mask with a wild straw mane
    let nk = v(c[0], c[1] - 0.2, g + 11.6);
    let mc = nk + v(0.0, -0.6, 2.0);
    // lacquered face, pitted
    f.add(Displace(Ellipsoid(mc, v(1.9, 1.5, 2.1), M3::ID), |p: V3| 0.07 * nz.at(p * 5.0), 0.08), 0.5);
    // heavy brow
    f.add(Ellipsoid(mc + v(0.0, -1.0, 0.9), v(1.7, 0.6, 0.55), M3::ID), 0.3);
    for sx in [-1.0, 1.0] {
        // horns
        f.add(Cone(mc + v(sx * 0.9, -0.3, 1.6), mc + v(sx * 1.6, -0.1, 3.6), 0.55, rf(0.25)), 0.12);
        let e = mc + v(sx * 0.7, -1.15, 0.35);
        // deep sockets under the brow
        f.sub(Ellipsoid(e + v(0.0, -0.35, 0.05), v(0.62, 0.5, 0.52), M3::ID), 0.1);
        // glaring eyes set deep
        f.add(Sphere(e, 0.42), 0.05);
        f.sub(Sphere(e + v(0.0, -0.38, 0.0), 0.2), 0.02);
        // flared nostril wings
        f.add(Sphere(mc + v(sx * 0.42, -1.9, -0.25), 0.36), 0.12);
        // nostrils
        f.sub(Ellipsoid(mc + v(sx * 0.3, -2.12, -0.42), v(0.17, 0.2, 0.13), M3::ID), 0.03);
        // raised wrinkle ridges over brow and cheeks
        for t in 0..3 {
            f.add(
                even(
                    &[
                        mc + v(sx * 0.25, -1.45 + 0.05 * t as f64, 1.25 + 0.22 * t as f64),
                        mc + v(sx * 1.2, -1.15, 1.1 + 0.25 * t as f64),
                    ],
                    fp(0.13, 0.4),
                ),
                0.06,
            );
        }
        f.add(
            even(
                &[mc + v(sx * 0.75, -1.5, -0.35), mc + v(sx * 1.25, -1.2, -0.95), mc + v(sx * 1.2, -1.05, -1.6)],
                fp(0.15, 0.42),
            ),
            0.08,
        );
        // cheeks
        f.add(Ellipsoid(mc + v(sx * 1.25, -0.9, -0.5), v(0.6, 0.5, 0.55), M3::ID), 0.2);
    }
    // broad nose
    f.add(Cone(mc + v(0.0, -1.4, 0.4), mc + v(0.0, -1.9, -0.3), 0.45, 0.6), 0.2);
    let mo = mc + v(0.0, -1.25, -1.2);
    // gaping mouth
    f.sub(Ellipsoid(mo, v(1.15, 0.6, 0.55), M3::ID), 0.08);
    for sx in [-1.0, 1.0] {
        // upper fangs
        f.add(Cone(mo + v(sx * 0.75, -0.3, 0.5), mo + v(sx * 0.75, -0.35, -0.3), fp(0.28, 0.4), rf(0.15)), 0.03);
        // lower tusks
        f.add(Cone(mo + v(sx * 0.45, -0.3, -0.55), mo + v(sx * 0.45, -0.35, 0.15), fp(0.28, 0.4), rf(0.15)), 0.03);
    }
    // wild mane of straw hair
    for j in 0..16 {
        let a = (-160.0 + 320.0 * j as f64 / 15.0).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let p = mc + d * 1.6 + v(0.0, 0.4, 1.0 - 0.3 * (a / 2.0).cos().abs());
        let l = 2.6 + 0.8 * (j * 3 % 4) as f64 / 3.0;
        f.add(Cone(p, p + d * 1.0 + v(0.0, 0.6, -l), 0.5, rf(0.28)), 0.15);
    }
    let head_top = mc[2] + 3.6 - h;
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}
