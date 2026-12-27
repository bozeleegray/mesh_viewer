//! Enenra, Medium, 25 mm base: the smoke yokai of Japanese folklore, a monster made of smoke that rises from bonfires
//! in human form; only the pure of heart can see it. It billows up out of a crackling bonfire of logs as a twisting
//! column of smoke that swells into a gaunt human torso with long, wispy arms reaching out, its face formed from the
//! smoke, hollow-eyed, its hair streaming away in curls.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3333;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.0), cfg.vox(0.08));
    let nz = Noise3::new(0.9, SEED);
    let g = h + 0.2;
    let fc = v(0.0, 1.5, g);

    // ring of hearth stones
    for j in 0..12 {
        let a = j as f64 * 2.0 * PI / 12.0;
        let p = fc + v(4.1 * a.cos(), 4.1 * a.sin(), 0.3);
        f.add(Displace(Ellipsoid(p, v(0.95, 0.8, 0.7), rot(0.0, 0.0, a.to_degrees())), |p: V3| 0.1 * nz.at(p * 4.0), 0.12), 0.15);
    }

    // stack of split logs leaning into a cone
    for j in 0..6 {
        let a = j as f64 * 2.0 * PI / 6.0 + 0.3;
        let b = fc + v(3.1 * a.cos(), 3.1 * a.sin(), 0.4);
        let t = fc + v(0.6 * a.cos(), 0.6 * a.sin(), 3.0);
        f.add(
            Displace(Tube::new(&[b, t], &[0.6, 0.5], false), |p: V3| 0.06 * nz.at(v(p[0] * 6.0, p[1] * 6.0, p[2] * 2.0)), 0.08),
            0.1,
        );
    }
    // flame tongues licking up between and around the logs
    for j in 0..13 {
        let a = j as f64 * 2.0 * PI / 13.0;
        let rr = 1.0 + 1.1 * (j % 2) as f64;
        let b = fc + v(rr * a.cos(), rr * a.sin(), 0.9);
        let tip = b + v(
            -0.35 * rr * a.cos() + 0.5 * (a + 1.6).cos(),
            -0.35 * rr * a.sin() + 0.5 * (a + 1.6).sin(),
            2.6 + 0.8 * (j * 7 % 3) as f64 / 2.0,
        );
        let q = spline(&[b, (b + tip) / 2.0 + v(0.35 * (a + 0.8).cos(), 0.35 * (a + 0.8).sin(), 0.0), tip], 3);
        f.add(taper(&q, 0.62, fp(0.27, 0.46)), 0.25);
    }

    // the twisting smoke column, rising from just above the flames
    let c1 = spline(&[fc + v(0.0, 0.0, 3.6), fc + v(0.5, -0.3, 5.6), fc + v(-0.6, -0.8, 8.0), fc + v(0.2, -1.2, 10.0)], 5);
    let mut cr = Vec::new();
    for (i, p) in c1.iter().copied().enumerate() {
        let r = 0.55 + 0.11 * i as f64;
        cr.push(r);
        for k in 0..3 {
            let a = i as f64 * 1.1 + k as f64 * 2.1;
            let off = v(0.45 * r * a.cos(), 0.45 * r * a.sin(), 0.0);
            f.add(Sphere(p + off, r * (0.6 + 0.25 * ((i + k) % 3) as f64 / 2.0)), 0.2);
        }
    }
    // trailing wisps spiralling round the column and up round the torso
    let tc = fc + v(0.2, -1.4, 11.8);
    for ph in [0.0, PI] {
        let mut w = Vec::new();
        let ns = 40;
        for i in 0..ns {
            let t = i as f64 / (ns as f64 - 1.0);
            let (ax, rr) = if t < 0.7 {
                let u = t / 0.7 * (c1.len() as f64 - 1.0);
                let i0 = (u as usize).min(c1.len() - 2);
                let ax = c1[i0] + (c1[i0 + 1] - c1[i0]) * (u - i0 as f64);
                let rr = cr[i0] * 1.05 + 0.15;
                (ax, rr)
            } else {
                let u = (t - 0.7) / 0.3;
                let ax = c1[c1.len() - 1] + (tc + UP - c1[c1.len() - 1]) * u;
                let rr = 1.3 + 0.9 * (PI * u).sin();
                (ax, rr)
            };
            let a = ph + t * 4.2 * PI;
            w.push(ax + v(rr * a.cos(), rr * a.sin() * 0.8, 0.0));
        }
        f.add(even(&spline(&w.iter().step_by(2).copied().collect::<Vec<_>>(), 3), fp(0.3, 0.48)), 0.2);
    }

    // the smoke torso, ribbed
    f.add(Displace(Ellipsoid(tc, v(2.3, 1.5, 2.2), M3::ID), |p: V3| 0.18 * nz.at(p * 1.8), 0.25), 0.7);
    // gaunt ribs
    for z in [-0.6, 0.0, 0.6] {
        f.add(
            Tube::new(
                &[tc + v(-1.5, -1.0, z), tc + v(0.0, -1.45, z - 0.2), tc + v(1.5, -1.0, z)],
                &[fp(0.22, 0.45), fp(0.24, 0.47), fp(0.22, 0.45)],
                false,
            ),
            0.15,
        );
    }
    // long arms: solid to the elbow, then unravelling into twisting strands of smoke and long ethereal fingers
    for sx in [-1.0, 1.0] {
        let sh = tc + v(sx * 2.0, 0.0, 1.3);
        let el = sh + v(sx * 2.2, -1.2, if sx > 0.0 { 0.4 } else { -0.8 });
        let hd = el + v(sx * 1.8, -1.6, if sx > 0.0 { 1.4 } else { -0.2 });
        f.add(
            Displace(Tube::new(&[sh, (sh + el) / 2.0, el], &[0.85, 0.75, 0.62], false), |p: V3| 0.07 * nz.at(p * 2.0), 0.08),
            0.4,
        );
        let fa = hd - el;
        let u1 = fa.cross(UP).unit();
        let u2 = fa.cross(u1).unit();
        // strands twisting from the elbow to the hand
        for k in 0..3 {
            let mut st = Vec::new();
            for i in 0..9 {
                let t = i as f64 / 8.0;
                let a = k as f64 * 2.0 * PI / 3.0 + t * 1.6 * PI;
                let rr = 0.42 * (PI * t).sin() + 0.12;
                st.push(el + fa * t + (u1 * a.cos() + u2 * a.sin()) * rr);
            }
            f.add(taper(&st, fp(0.36, 0.48), fp(0.28, 0.47)), 0.15);
        }
        // palm of smoke
        f.add(Ellipsoid(hd, v(0.5, 0.5, 0.4), M3::ID), 0.2);
        // long, tapering, curling fingers
        for k in 0..4 {
            let a = (-45.0 + 30.0 * k as f64).to_radians();
            let d = v(sx * a.cos(), -0.8, a.sin()).unit();
            let sd = d.cross(UP).unit();
            let fs = spline(
                &[
                    hd,
                    hd + d * 1.2,
                    hd + d * 2.0 + sd * sx * 0.45,
                    hd + d * 2.1 + sd * sx * 1.0 + v(0.0, 0.0, -0.45),
                    hd + d * 1.8 + sd * sx * 1.2 + v(0.0, 0.0, -0.7),
                ],
                2,
            );
            f.add(taper(&fs, fp(0.32, 0.48), fp(0.27, 0.46)), 0.1);
        }
    }

    // the smoke face
    let hc = tc + v(0.0, -0.6, 3.0);
    f.add(Tube::new(&[tc + v(0.0, 0.0, 1.6), hc], &[1.0, 0.95], false), 0.5);
    f.add(Ellipsoid(hc, v(1.25, 1.3, 1.5), M3::ID), 0.4);
    // brow
    f.add(Ellipsoid(hc + v(0.0, -0.95, 0.55), v(1.05, 0.4, 0.3), M3::ID), 0.2);
    for sx in [-1.0, 1.0] {
        // hollow eyes
        f.sub(Ellipsoid(hc + v(sx * 0.45, -1.2, 0.1), v(0.32, 0.3, 0.4), M3::ID), 0.08);
        // cheekbones
        f.add(Ellipsoid(hc + v(sx * 0.7, -0.9, -0.35), v(0.3, 0.25, 0.3), M3::ID), 0.12);
    }
    f.add(Cone(hc + v(0.0, -1.2, 0.15), hc + v(0.0, -1.5, -0.3), 0.24, rf(0.25)), 0.1);
    // moaning mouth
    f.sub(Ellipsoid(hc + v(0.0, -1.2, -0.85), v(0.4, 0.3, 0.35), M3::ID), 0.06);
    // smoke hair: many fine wisps streaming up and back, each ending in a curl
    for j in 0..14 {
        let a = (-95.0 + 190.0 * j as f64 / 13.0).to_radians();
        let els = 0.6 + 0.35 * (j * 5 % 3) as f64;
        let p = hc + v(1.05 * a.sin(), 0.75 * a.cos() + 0.2, 0.7 + 0.3 * a.cos());
        let l = 2.2 + 0.7 * (j * 3 % 4) as f64 / 3.0;
        let e = p + v(2.2 * a.sin(), l, els + 0.6);
        let cs = if j % 2 != 0 { 1.0 } else { -1.0 };
        let q = spline(
            &[
                p,
                p + v(1.0 * a.sin(), 0.9, els + 0.4),
                e,
                e + v(0.45 * cs, 0.45, -0.25),
                e + v(0.55 * cs, 0.05, -0.55),
                e + v(0.2 * cs, -0.05, -0.35),
            ],
            2,
        );
        f.add(taper(&q, fp(0.42, 0.55), fp(0.27, 0.46)), 0.15);
    }
    let head_top = hc[2] + 2.0 - h;

    // a wooden bucket of water left at the fire's edge, a ladle across it
    let bk = v(6.2, -4.6, g - 0.1);
    let cyls = |c: V3, r: f64, z0: f64, z1: f64| {
        Func(
            move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((p[2] - z1).max(z0 - p[2])),
            v(c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1),
            v(c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1),
        )
    };
    f.add(cyls(bk, 1.3, g - 0.4, g + 2.0), 0.05);
    if !cfg.fdm {
        // the water, below the rim
        f.sub(cyls(bk, 0.95, g + 1.7, g + 2.6), 0.03);
        for z in [0.5, 1.5] {
            // hoops
            f.add(Ring(bk + v(0.0, 0.0, z + 0.1), UP, 1.32, 0.12), 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        // handle staves
        f.add(Cuboid(bk + v(sx * 1.25, 0.0, 2.3), v(fp(0.3, 0.45), fp(0.3, 0.5), 0.6), 0.06, M3::ID), 0.05);
    }
    // handle bar
    f.add(even(&[bk + v(-1.3, 0.0, 2.75), bk + v(1.3, 0.0, 2.75)], fp(0.28, 0.47)), 0.05);
    let lb = bk + v(-0.4, -0.6, 2.0);
    // ladle handle propped on the rim
    f.add(even(&[lb, lb + v(-2.2, -0.9, -1.85)], fp(0.28, 0.46)), 0.05);
    // ladle cup on the ground
    f.add(Ellipsoid(lb + v(-2.35, -0.95, -1.9), v(0.55, 0.55, fp(0.3, 0.46)), M3::ID), 0.08);

    // a few scattered firewood pieces
    for (x, y, yaw) in [(-7.0, -3.5, 30.0_f64), (-3.0, -8.5, -20.0), (6.0, 6.0, 70.0)] {
        let a = yaw.to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let p = v(x, y, g + 0.25);
        f.add(Tube::new(&[p - d * 1.5, p + d * 1.5], &[fp(0.5, 0.55), fp(0.45, 0.52)], false), 0.1);
    }
    figure(on_base(cfg, f, DIAM, Style::Earth, SEED)?, &[("head_top", head_top)])
}
