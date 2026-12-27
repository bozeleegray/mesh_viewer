//! Hoko, Medium, 25 mm base: the tree spirit of Japanese folklore (from the Hakutakuzu and the Soushenji), the
//! spirit of a thousand-year-old camphor tree that looks like a tailless black dog with a human face. Cut the tree
//! and it bleeds; cook the Hoko and it tastes like dog. It stands at the foot of its ancient, gnarled camphor tree,
//! half stepping out of a hollow in the trunk between the great buttress roots, its strangely human face turned
//! to the viewer.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::on_base;

use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2121;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 23.6), cfg.vox(0.085));
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;

    // the ancient camphor trunk, twisted, with bark ridges
    let tc = v(1.5, 4.2, 0.0);
    let tops = g + 20.0;
    let trunk = |p: V3| {
        let t = ((p[2] - g) / 20.0).clamp(0.0, 1.0);
        let a = 0.9 * t;
        let cx = tc[0] + 0.8 * (t * 2.5).sin();
        let cy = tc[1] + 0.5 * t;
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let r = (dx * dx + dy * dy).sqrt();
        let th = dy.atan2(dx);
        let rad = 4.2 - 1.3 * t + 1.4 * (-((p[2] - g) / 2.0).powi(2)).exp() + 0.22 * (9.0 * (th + a)).cos();
        let ds = r - rad;
        let jag = 1.9 * (0.5 + 0.5 * (5.0 * th + 1.3).sin()).powi(2) + 0.6 * (0.5 + 0.5 * (11.0 * th + 0.4).sin()).powi(3);
        // a jagged, broken crown: shards round the rim, a lower, rotted centre
        let crown = tops - 1.6 + jag * ((r - 0.9) / 1.4).clamp(0.0, 1.0);
        ds.max((p[2] - crown) * 0.7)
    };

    f.add(
        Displace(
            Func(&trunk, v(tc[0] - 8.0, tc[1] - 8.0, g - 1.0), v(tc[0] + 8.0, tc[1] + 8.0, tops + 1.5)),
            |p: V3| 0.12 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.6)),
            0.15,
        ),
        0.2,
    );
    // dark hollow in the trunk, facing the viewer, where the Hoko lives
    f.sub(Ellipsoid(v(0.8, 0.6, g + 4.4), v(1.8, 2.0, 3.3), M3::ID), 0.5);
    // buttress roots
    for a in [-150.0_f64, -110.0, -60.0, -20.0, 30.0, 80.0, 140.0] {
        let r = a.to_radians();
        let ds = v(r.cos(), r.sin(), 0.0);
        let b = v(tc[0], tc[1], g + 2.6) + ds * 3.0;
        let ps = spline(&[b, b + ds * 2.2 + v(0.0, 0.0, -1.6), b + ds * 3.6 + v(0.0, 0.0, -2.4)], 3);
        f.add(Tube::new(&ps, &[1.3, 1.1, 0.9, 0.75, 0.6, 0.55, 0.5], false), 0.4);
    }
    // sawn limb stump weeping sap, and a living branch
    let lb = v(tc[0] - 2.4, tc[1] - 0.5, g + 13.5);
    f.add(
        Func(
            |p: V3| {
                (((p[1] - lb[1]).powi(2) + (p[2] - lb[2]).powi(2)).sqrt() - 1.1)
                    .max((p[0] - (lb[0] + 1.0)).max(lb[0] - 1.6 - p[0]))
            },
            lb - V3::splat(2.0),
            lb + V3::splat(2.0),
        ),
        0.3,
    );
    // growth rings on the sawn face
    for rr in if !cfg.fdm { vec![0.35, 0.7] } else { vec![0.55] } {
        f.add(Ring(v(lb[0] - 1.6, lb[1], lb[2]), v(1.0, 0.0, 0.0), rr, fp(0.1, 0.22)), 0.03);
    }
    // bark lip
    f.add(Ring(v(lb[0] - 1.55, lb[1], lb[2]), v(1.0, 0.0, 0.0), 1.05, fp(0.14, 0.24)), 0.04);
    let mut trick = Vec::new();
    // red sap bleeding from the cut and trickling down the bark
    for z in linspace(lb[2] - 0.8, g + 2.2, 12) {
        let t = (z - g) / 20.0;
        let cx = tc[0] + 0.8 * (t * 2.5).sin();
        let cy = tc[1] + 0.5 * t;
        let rad = 4.2 - 1.3 * t + 1.4 * (-((z - g) / 2.0).powi(2)).exp();
        let a1 = PI + 0.25 + 0.12 * (z * 1.3).sin();
        trick.push(v(cx + (rad + 0.05) * a1.cos(), cy + (rad + 0.05) * a1.sin(), z));
    }
    f.add(even(&[&[lb + v(-1.55, -0.3, -0.7)][..], &trick].concat(), fp(0.3, 0.45)), 0.15);
    // a pool of it on the root
    f.add(Ellipsoid(trick[trick.len() - 1] + v(-0.9, -0.3, -0.5), v(1.5, 1.1, fp(0.42, 0.6)), M3::ID), 0.4);
    let br = v(tc[0] + 2.2, tc[1] - 0.4, g + 17.0);
    f.add(
        Tube::new(
            &spline(&[br, br + v(2.2, -0.8, 1.6), br + v(3.4, -1.6, 2.6)], 3),
            &[1.0, 0.85, 0.7, 0.6, 0.5, 0.45, 0.42],
            false,
        ),
        0.3,
    );
    let ctop = v(tc[0] + 0.8 * 2.5_f64.sin(), tc[1] + 0.5, tops);
    // splinters standing up round the broken crown
    for j in 0..9 {
        let a1 = j as f64 * 2.0 * PI / 9.0 + 0.3;
        let q = ctop + v(2.6 * a1.cos(), 2.6 * a1.sin(), -0.6 + 0.6 * (5.0 * a1 + 1.3).sin());
        f.add(Cone(q, q + v(0.2 * a1.cos(), 0.2 * a1.sin(), rng.uniform(0.7, 1.5)), fp(0.35, 0.56), fp(0.3, 0.5)), 0.1);
    }
    let leaf = |p: V3| fp(0.1, 0.04) * nz.at(p * 3.0);
    let br2 = ctop + v(-2.0, 0.8, -1.0);
    // a second living branch
    f.add(
        Tube::new(
            &spline(&[br2, br2 + v(-1.6, 0.5, 1.6), br2 + v(-2.6, 0.2, 2.6)], 3),
            &[0.7, 0.6, 0.52, 0.46, 0.42, 0.4, 0.4],
            false,
        ),
        0.3,
    );
    for c in [br + v(3.4, -1.6, 2.9), br + v(2.2, -0.8, 2.0), br2 + v(-2.6, 0.2, 2.9), br2 + v(-1.5, 0.5, 2.0)] {
        // camphor leaf clusters: bunches of small glossy leaves
        for _ in 0..5 {
            let q = c + v(rng.uniform(-0.9, 0.9), rng.uniform(-0.9, 0.9), rng.uniform(-0.3, 0.5));
            f.add(
                Displace(
                    Ellipsoid(q, v(0.75, 0.6, fp(0.42, 0.55)), rot(0.0, rng.uniform(-30.0, 30.0), rng.uniform(0.0, 180.0))),
                    &leaf,
                    0.18,
                ),
                0.2,
            );
        }
    }
    // shimenawa: twisted straw rope round the trunk, with zigzag paper streamers
    let zr = g + 9.4;
    for i in 0..48 {
        let a = i as f64 * 2.0 * PI / 48.0;
        let t = (zr - g) / 20.0;
        let cx = tc[0] + 0.8 * (t * 2.5).sin();
        let cy = tc[1] + 0.5 * t;
        let rr = 4.2 - 1.3 * t + 0.35;
        let p = v(cx + rr * a.cos(), cy + rr * a.sin(), zr + 0.18 * (3.0 * a).sin());
        f.add(Sphere(p, 0.55), 0.15);
    }
    // zigzag shide paper streamers, thick enough to print
    for a1 in [-2.3_f64, -1.85, -1.4, -0.95] {
        let t = (zr - g) / 20.0;
        let cx = tc[0] + 0.8 * (t * 2.5).sin();
        let cy = tc[1] + 0.5 * t;
        let rr = 4.2 - 1.3 * t + 0.75;
        let out = v(a1.cos(), a1.sin(), 0.0);
        let tan = v(-out[1], out[0], 0.0);
        let mut z1 = v(cx + rr * a1.cos(), cy + rr * a1.sin(), zr - 0.3);
        for k in 0..4 {
            let (a0, b0) = (z1, z1 + v(0.0, 0.0, -0.65) + tan * (if k % 2 == 0 { 0.5 } else { -0.5 }));
            f.add(Cuboid((a0 + b0) / 2.0, v(0.55, fp(0.3, 0.46), 0.38), 0.05, M3([tan, out, UP])), 0.05);
            z1 = b0;
        }
    }

    // the Hoko: a lean, tailless black dog with a man's face, scaled up, shaggy and matted
    let sds = 1.2;
    let piv = v(-1.6, -3.0, g);
    let d1 = |vs: V3| piv + (vs - piv) * sds;
    let shag = |p: V3| 0.15 * nz.at(p * 2.6);
    let bc = v(-1.6, -3.0, g + 5.2);
    let ax = v(-0.35, -1.0, -0.05).unit();
    f.add(Displace(Ellipsoid(d1(bc), v(1.9, 3.4, 1.9) * sds, rot(0.0, 0.0, -20.0)), &shag, 0.17), 0.6);
    // deep chest
    f.add(Displace(Ellipsoid(d1(bc + ax * 2.2 + v(0.0, 0.0, 0.3)), v(1.9, 1.8, 2.1) * sds, M3::ID), &shag, 0.17), 0.7);
    // haunches, no tail
    f.add(Displace(Ellipsoid(d1(bc - ax * 2.4 + v(0.0, 0.0, 0.2)), V3::splat(1.6) * sds, M3::ID), &shag, 0.17), 0.6);
    let sd = ax.cross(UP).unit();
    // rough fur ridge along the back
    for j in 0..8 {
        let p = d1(bc + ax * (2.6 - 0.75 * j as f64) + v(0.0, 0.0, 1.75 - 0.08 * (j as f64 - 3.0).abs()));
        f.add(Cone(p, p + v(0.2 * (-1.0_f64).powf(j as f64), 0.5, 0.7) * sds, 0.5, rf(0.25)), 0.15);
    }
    // matted locks hanging from the flanks and belly
    for j in 0..14 {
        let u = -2.6 + 5.2 * (j / 2) as f64 / 6.0;
        let sx = if j % 2 != 0 { 1.0 } else { -1.0 };
        let root = d1(bc + ax * u + sd * sx * 1.6 + v(0.0, 0.0, -0.6));
        let tip = root + v(0.0, 0.0, -rng.uniform(0.9, 1.4)) + sd * sx * 0.25 - ax * 0.2;
        f.add(Cone(root, tip, fp(0.5, 0.56), fp(0.3, 0.5)), 0.2);
    }
    // legs, mid-stride
    for (fwd, sx, step) in [(2.4, 1.0, -0.9), (2.4, -1.0, 0.5), (-2.3, 1.0, 0.6), (-2.3, -1.0, -0.6)] {
        let top = bc + ax * fwd + sd * sx * 1.1 + v(0.0, 0.0, -0.6);
        let knee = top + ax * (step + (if fwd < 0.0 { 0.5 } else { 0.1 })) + v(0.0, 0.0, -2.0);
        let paw = v(top[0] + ax[0] * step * 1.4, top[1] + ax[1] * step * 1.4, g + 0.45);
        f.add(Tube::new(&[d1(top), d1(knee), d1(paw)], &[0.95 * sds, 0.6 * sds, 0.5 * sds], false), 0.35);
        f.add(Ellipsoid(d1(paw + ax * 0.4 + v(0.0, 0.0, -0.05)), v(0.65, 0.85, 0.45) * sds, rot(0.0, 0.0, -20.0)), 0.2);
    }
    // neck and the old man's face, turned toward the viewer: lined, sorrowful, uncanny
    let nb = d1(bc + ax * 3.4 + UP);
    let hc = nb + v(-0.5, -1.4, 1.5) * sds;
    let fqs = |vs: V3| hc + vs * sds;
    f.add(Tube::new(&[nb, fqs(v(0.0, 0.6, -0.6))], &[1.5 * sds, 1.2 * sds], false), 0.5);
    // skull
    f.add(Ellipsoid(hc, v(1.35, 1.45, 1.6) * sds, M3::ID), 0.4);
    let fcs = fqs(v(0.0, -1.15, -0.1));
    let fc1 = |vs: V3| fcs + vs * sds;
    // flat human face plane
    f.add(Ellipsoid(fcs, v(1.1, 0.55, 1.2) * sds, M3::ID), 0.4);
    for sx in [-1.0, 1.0] {
        // brows raised at their inner ends: sorrow
        f.add(
            Ellipsoid(
                fc1(v(sx * 0.45, -0.18, 0.62 - 0.08)),
                v(0.5, fp(0.2, 0.3), fp(0.15, 0.28)) * sds,
                rot(0.0, sx * 18.0, 0.0),
            ),
            0.1,
        );
        let e = fc1(v(sx * 0.45, -0.25, 0.25));
        // deep-set sockets
        f.sub(Sphere(e, 0.3 * sds), 0.08);
        // eyes
        f.add(Sphere(e + v(0.0, 0.05, 0.0) * sds, 0.22 * sds), 0.03);
        // drooping lid
        f.add(
            Ellipsoid(e + v(0.0, -0.1, 0.18) * sds, v(0.34, fp(0.16, 0.24), fp(0.12, 0.22)) * sds, rot(0.0, -sx * 18.0, 0.0)),
            0.04,
        );
        // bag under the eye
        f.add(Ellipsoid(e + v(0.0, -0.12, -0.28) * sds, v(0.3, fp(0.14, 0.22), fp(0.12, 0.22)) * sds, M3::ID), 0.05);
        // crow's feet
        for k in 0..cfg.choose(2, 0) {
            f.sub(
                even(
                    &[e + v(sx * 0.32, -0.1, 0.05 - 0.15 * k as f64) * sds, e + v(sx * 0.62, -0.02, 0.12 - 0.3 * k as f64) * sds],
                    fp(0.07, 0.12) * sds,
                ),
                0.02,
            );
        }
        // human ears, long-lobed
        f.add(Ellipsoid(fc1(v(sx * 1.05, 0.4, 0.3)), v(0.25, 0.35, 0.5) * sds, M3::ID), 0.1);
        // cheekbones
        f.add(Ellipsoid(fc1(v(sx * 0.55, -0.2, -0.25)), v(0.35, 0.3, 0.3) * sds, M3::ID), 0.12);
        // sagging jowls
        f.add(Ellipsoid(fc1(v(sx * 0.62, -0.05, -0.85)), v(0.32, 0.3, 0.38) * sds, M3::ID), 0.15);
        // deep line from nose to mouth
        f.sub(
            even(
                &[fc1(v(sx * 0.28, -0.6, -0.15)), fc1(v(sx * 0.5, -0.5, -0.55)), fc1(v(sx * 0.58, -0.42, -0.85))],
                fp(0.08, 0.13) * sds,
            ),
            0.03,
        );
    }
    // lines across the forehead
    for k in 0..cfg.choose(3, 0) {
        let z0 = 0.85 + 0.17 * k as f64;
        f.sub(
            even(
                &linspace(-0.6, 0.6, 5).map(|x| fc1(v(x, -0.45 + 0.08 * x.abs(), z0 - 0.05 * x * x))).collect::<Vec<_>>(),
                fp(0.07, 0.12) * sds,
            ),
            0.02,
        );
    }
    // long nose
    f.add(Cone(fc1(v(0.0, -0.4, 0.15)), fc1(v(0.0, -0.78, -0.32)), 0.24 * sds, rf(0.26)), 0.12);
    let mouth =
        linspace(-0.45, 0.45, 5).map(|x| fc1(v(x, -0.58 + 0.05 * x.abs(), -0.68 - 0.2 * (x / 0.45).powi(2)))).collect::<Vec<_>>();
    // a thin mouth, turned down at the corners
    f.sub(even(&mouth, fp(0.09, 0.14) * sds), 0.03);
    // beard of fur under the jaw
    for j in 0..5 {
        let p = fc1(v(-0.6 + 0.3 * j as f64, -0.1, -0.95));
        f.add(Cone(p, p + v(0.1 * (j as f64 - 2.0), 0.3, -0.9) * sds, 0.4, rf(0.25)), 0.12);
    }
    // mane over the crown and nape
    for j in 0..5 {
        let p = fqs(v(-0.8 + 0.4 * j as f64, 0.4, 1.2));
        f.add(Cone(p, p + v(0.1 * (j as f64 - 2.0), 1.0, 0.1) * sds, 0.48, rf(0.28)), 0.15);
    }
    let head_top = tops + 3.0 - h;

    // stones on the forest floor
    for (x, y, s) in [(6.5, -5.5, 1.1), (-7.0, 2.0, 0.9), (3.5, -8.5, 0.8)] {
        f.add(Ellipsoid(v(x, y, g + 0.1), v(s * 1.2, s, s * 0.7), M3::ID), 0.2);
    }
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}
