//! Ubume, Medium, 25 mm base: the birthing ghost of Japanese folklore, the spirit of a woman who died in childbirth,
//! who waits at river crossings at night, holding out her swaddled baby and begging passers-by to hold it for a moment;
//! the child grows heavier and heavier in the arms of whoever takes it. She stands at the edge of a stream
//! by a little plank bridge, stooped, in a white burial kimono with its skirt trailing in rippling shallows, long hair hanging
//! loose, holding the swaddled infant out toward the viewer.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::on_base;
use crate::kits::garb::{Dress, Gown};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3737;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 18.0), cfg.vox(0.075));
    let nz = Noise3::new(0.8, SEED);
    let g = h + 0.2;

    // banks and a shallow recessed stream channel with a rippled water surface
    let w = g + 0.05;
    // downstream
    let sd = v(0.958, 0.287, 0.0);
    let ground = |p: V3| {
        let band = (p[1] - 0.3 * p[0] - 0.5).abs();
        let t = ((band - 2.9) / 0.9).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let wat = w + 0.05 * (p[0] * 2.2 + p[1] * 0.8).sin() * (p[1] * 1.3 - p[0] * 0.4).sin();
        let bank = g + 0.65 + 0.12 * nz.at(v(p[0] * 1.5, p[1] * 1.5, 0.0 * p[0]));
        let hs = wat * (1.0 - t) + bank * t;
        ((p[2] - hs) * 0.8).max((g - 0.7 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.8)))
    };

    f.add(Func(&ground, v(-r_top, -r_top, g - 0.8), v(r_top, r_top, g + 1.2)), 0.05);
    // stones breaking the water
    for (x, y, s) in [(6.5, -2.0, 0.9), (-7.0, -1.5, 0.8), (3.5, 4.0, 0.7)] {
        f.add(Displace(Ellipsoid(v(x, y, w), v(s * 1.3, s, s * 0.8), M3::ID), |p: V3| 0.1 * nz.at(p * 4.0), 0.12), 0.15);
    }

    // the plank bridge: stringers, uneven planks, posts and rails, a lantern post at its end
    let mut rng = Rng::new(SEED);
    for (x, y) in [(6.2, -6.5), (8.4, -6.5), (8.4, 4.5), (6.2, 4.5), (6.2, -1.0), (8.4, -1.0)] {
        f.add(even(&[v(x, y, g - 0.4), v(x, y, g + 5.0)], fp(0.42, 0.54)), 0.05);
    }
    for x in [6.45, 8.15] {
        // stringers
        f.add(Cuboid(v(x, -1.0, g + 2.75), v(fp(0.25, 0.5), 6.0, fp(0.3, 0.5)), 0.06, M3::ID), 0.03);
    }
    for j in 0..10 {
        let y = -6.3 + 1.2 * j as f64;
        // planks
        f.add(
            Cuboid(
                v(7.3, y, g + 3.25 + rng.uniform(-0.07, 0.07)),
                v(1.7 + rng.uniform(-0.1, 0.1), 0.5, fp(0.28, 0.5)),
                0.08,
                rot(rng.uniform(-3.0, 3.0), 0.0, rng.uniform(-4.0, 4.0)),
            ),
            0.02,
        );
    }
    for x in [6.2, 8.4] {
        for z in [4.9, 4.1] {
            // rails
            f.add(even(&[v(x, -6.5, g + z), v(x, 4.5, g + z)], fp(0.29, 0.52)), 0.04);
        }
    }
    let lp = v(5.0, -7.4, 0.0);
    // lantern post
    f.add(even(&[v(lp[0], lp[1], g - 0.3), v(lp[0], lp[1], g + 5.6)], fp(0.3, 0.52)), 0.05);
    // paper lantern box
    f.add(Cuboid(v(lp[0], lp[1], g + 6.2), v(0.55, 0.55, 0.65), 0.08, M3::ID), 0.05);
    // little roof
    f.add(Cone(v(lp[0], lp[1], g + 6.85), v(lp[0], lp[1], g + 7.6), 0.8, fp(0.12, 0.46)), 0.05);
    for zz in [5.75, 6.65] {
        f.add(Cuboid(v(lp[0], lp[1], g + zz), v(0.65, 0.65, fp(0.1, 0.46)), 0.03, M3::ID), 0.02);
    }
    // reeds on the far bank
    for j in 0..6 {
        let b = v(-7.5 + 1.0 * j as f64, 6.5 - 0.3 * j as f64, g + 0.3);
        f.add(Cone(b, b + v(0.3 * (-1.0_f64).powf(j as f64), 0.4, 4.0 + 0.6 * (j % 3) as f64), fp(0.38, 0.5), rf(0.25)), 0.08);
    }
    // a stone jizo on the near bank: lotus pedestal, robed body, round head under a knitted hood, bib, staff
    let jz = v(-6.8, -6.0, g + 0.5);
    // pedestal
    f.add(Cone(jz, jz + v(0.0, 0.0, 0.5), 1.1, 1.2), 0.05);
    for a in
        linspace(0.0, TAU, 9).collect::<Vec<_>>()[..linspace(0.0, TAU, 9).collect::<Vec<_>>().len() - 1].to_vec().iter().copied()
    {
        // lotus petals
        f.add(Sphere(jz + v(1.05 * a.cos(), 1.05 * a.sin(), 0.5), 0.35), 0.08);
    }
    // robed body
    f.add(Ellipsoid(jz + v(0.0, 0.0, 1.9), v(0.85, 0.7, 1.45), M3::ID), 0.2);
    let jh = jz + v(0.0, -0.05, 3.55);
    // head
    f.add(Sphere(jh, 0.66), 0.2);
    // knitted hood
    f.add(Ellipsoid(jh + v(0.0, 0.1, 0.22), v(0.72, 0.72, 0.6), M3::ID), 0.06);
    // hood brim
    f.add(Ring(jh + v(0.0, 0.0, 0.05), v(0.0, 0.35, 1.0).unit(), 0.68, fp(0.12, 0.22)), 0.04);
    for sx in [-1.0, 1.0] {
        // closed eyes
        f.sub(Ellipsoid(jh + v(sx * 0.22, -0.6, -0.05), v(0.14, 0.1, 0.05), M3::ID), 0.02);
    }
    // bib
    f.add(Ellipsoid(jz + v(0.0, -0.55, 2.75), v(0.75, fp(0.25, 0.4), 0.45), M3::ID), 0.1);
    // jewel held at the chest
    f.add(Sphere(jz + v(0.0, -0.75, 2.1), 0.3), 0.06);
    let st = jz + v(0.8, -0.45, 0.2);
    // shakujo staff
    f.add(even(&[st, st + v(0.0, 0.0, 4.4)], fp(0.28, 0.5)), 0.05);
    // its ring head
    f.add(Ring(st + v(0.0, 0.0, 4.55), v(0.0, 1.0, 0.0), 0.42, fp(0.28, 0.5)), 0.03);
    // hand on the staff
    f.add(Ellipsoid(jz + v(0.65, -0.45, 2.3), v(0.3, 0.3, 0.35), M3::ID), 0.08);

    // the ghost woman, stooped, in a white burial kimono trailing into the water
    let c = v(-0.6, 0.6, 0.0);
    // skirt ending above the water
    f.add(
        Gown::new(
            Dress {
                c: v(c[0], c[1], g),
                rx: 1.45,
                ry: 1.25,
                z_top: g + 7.0,
                z_bot: g + 1.4,
                flare: 0.22,
                folds: (0.25, 11.0),
                hem_amp: 0.3,
                bead: fp(0.2, 0.45),
                back_bulge: 0.0,
            },
            0.5,
            SEED,
            0.0,
            (0.0, 0.0),
        ),
        0.3,
    );
    // her body fading down into the water
    f.add(Cone(v(c[0], c[1], w - 0.3), v(c[0], c[1], g + 2.6), 1.75, 1.6), 0.4);
    let mut rng2 = Rng::new(SEED + 1);
    // the hem dissolving into wisps that drift downstream and sink into the water
    for j in 0..11 {
        let a = j as f64 * 2.0 * PI / 11.0 + 0.2;
        let rr = 1.45 + 0.22 * 5.6;
        let p0 = v(c[0] + rr * 0.92 * a.sin(), c[1] - rr * 0.85 * a.cos(), g + 1.9);
        let drift = sd * (1.4 + rng2.uniform(0.0, 1.4)) + V3::splat(0.0);
        let qs = spline(
            &[p0, p0 + v(0.0, 0.0, -0.8) + drift * 0.35, p0 + drift + v(0.0, 0.0, -1.6), p0 + drift * 1.3 + v(0.2, 0.1, -1.95)],
            3,
        );
        f.add(taper(&qs, fp(0.5, 0.55), fp(0.28, 0.46)), 0.25);
    }
    let tc = v(c[0], c[1] - 0.3, g + 8.4);
    // stooped torso
    f.add(Ellipsoid(tc, v(1.45, 1.15, 1.8), rot(18.0, 0.0, 0.0)), 0.6);
    // thin obi
    f.add(Ring(v(c[0], c[1] - 0.05, g + 6.9), v(0.0, 0.2, 1.0).unit(), 1.45, 0.35), 0.2);
    // left-over-right burial collar
    f.add(even(&[tc + v(-0.7, -0.7, 1.4), tc + v(0.25, -1.15, 0.2), tc + v(0.5, -1.15, -1.2)], fp(0.22, 0.46)), 0.1);
    f.add(even(&[tc + v(0.7, -0.7, 1.4), tc + v(-0.1, -1.05, 0.5)], fp(0.22, 0.46)), 0.1);
    // gaunt head bowed forward, triangular headband
    let hc = tc + v(0.0, -1.25, 2.4);
    f.add(Tube::new(&[tc + v(0.0, -0.4, 1.4), hc + v(0.0, 0.3, -0.5)], &[0.6, 0.55], false), 0.3);
    f.add(Ellipsoid(hc, v(1.0, 1.1, 1.25), rot(15.0, 0.0, 0.0)), 0.3);
    // hitai-kakushi
    f.add(
        Func(
            |p: V3| {
                ((p[1] - (hc[1] - 0.95)).abs() - fp(0.3, 0.46))
                    .max((p[0] - hc[0]).abs() + 0.8 * (p[2] - (hc[2] + 0.45)) - 0.5)
                    .max(hc[2] + 0.25 - p[2])
            },
            hc - V3::splat(1.5),
            hc + V3::splat(1.5),
        ),
        0.08,
    );
    for sx in [-1.0, 1.0] {
        // downcast eyes
        f.sub(Ellipsoid(hc + v(sx * 0.38, -1.0, 0.05), v(0.25, 0.2, fp(0.14, 0.18)), M3::ID), 0.05);
    }
    // nose
    f.add(Cone(hc + v(0.0, -1.05, 0.0), hc + v(0.0, -1.25, -0.35), 0.2, rf(0.2)), 0.08);
    for sx in [-1.0, 1.0] {
        // brows raised in grief
        f.add(
            Tube::new(&[hc + v(sx * 0.12, -1.06, 0.36), hc + v(sx * 0.62, -0.93, 0.14)], &[fp(0.14, 0.4), fp(0.13, 0.38)], false),
            0.05,
        );
        // swollen lower lids
        f.add(Ellipsoid(hc + v(sx * 0.4, -0.98, -0.12), v(0.24, 0.12, 0.1), M3::ID), 0.05);
        // hollow cheeks
        f.sub(Ellipsoid(hc + v(sx * 0.62, -0.82, -0.4), v(0.22, 0.15, 0.3), M3::ID), 0.06);
    }
    let ml = spline(&[hc + v(-0.35, -0.98, -0.72), hc + v(0.0, -1.08, -0.6), hc + v(0.35, -0.98, -0.72)], 3);
    // downturned mouth
    f.sub(even(&ml, fp(0.07, 0.11)), 0.03);
    // strands of hair fallen across the face
    for (x0, x1) in [(0.35, 0.25), (0.55, 0.62), (-0.5, -0.42)] {
        let hss = spline(
            &[hc + v(x0 * 0.6, -0.55, 1.15), hc + v(x0, -1.0, 0.45), hc + v(x1, -1.12, -0.35), hc + v(x1 * 1.1, -0.95, -1.05)],
            3,
        );
        f.add(even(&hss.iter().copied().map(|q| q + v(0.0, 0.1, 0.0)).collect::<Vec<_>>(), fp(0.22, 0.42)), 0.05);
    }
    // long straight hair falling forward over the shoulders and down the back
    for j in 0..13 {
        let a = (-170.0 + 340.0 * j as f64 / 12.0).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let p = hc + d * 0.85 + v(0.0, 0.1, 0.55);
        let front = a.abs() > 110.0_f64.to_radians();
        if front {
            continue;
        }
        let drop = if !front { 4.2 } else { 3.6 };
        let qs = spline(
            &[
                p,
                p + d * 0.6 + v(0.0, if !front { 0.1 } else { -0.2 }, -1.4),
                p + d * 0.8 + v(0.0, if !front { 0.25 } else { -0.7 }, -drop),
            ],
            2,
        );
        f.add(Tube::new(&qs, &[fp(0.42, 0.5), fp(0.42, 0.5), fp(0.4, 0.48), fp(0.38, 0.48), fp(0.36, 0.47)], false), 0.2);
    }
    // thin arms holding out the swaddled baby
    let bb = tc + v(0.0, -3.4, -0.2);
    for sx in [-1.0, 1.0] {
        let sh = tc + v(sx * 1.3, -0.2, 1.0);
        let el = sh + v(sx * 0.5, -1.2, -1.3);
        let hd = bb + v(sx * 0.9, 0.3, -0.4);
        f.add(Tube::new(&[sh, el], &[0.6, 0.55], false), 0.25);
        // hanging sleeve
        f.add(Ellipsoid(el + v(0.0, 0.25, -0.6), v(0.55, 0.7, 0.9), M3::ID), 0.25);
        f.add(Tube::new(&[el, hd], &[fp(0.36, 0.5), fp(0.3, 0.48)], false), 0.12);
        f.add(Sphere(hd, 0.33), 0.08);
    }
    // swaddle
    f.add(Ellipsoid(bb, v(1.15, 0.8, 0.85), rot(0.0, 15.0, 0.0)), 0.15);
    for t in [-0.4, 0.2] {
        // wrapping folds
        f.add(Ring(bb + v(t, 0.0, 0.0), v(1.0, 0.0, 0.25).unit(), 0.8, fp(0.12, 0.2)), 0.03);
    }
    let bh = bb + v(-1.0, -0.15, 0.35);
    // baby's head
    f.add(Sphere(bh, 0.55), 0.15);
    // hood rim
    f.add(Ring(bh + v(0.1, 0.0, 0.0), v(1.0, 0.0, 0.0), 0.5, fp(0.15, 0.3)), 0.05);
    // tiny mouth
    f.sub(Sphere(bh + v(-0.15, -0.5, 0.05), fp(0.12, 0.15)), 0.02);
    let head_top = hc[2] + 1.5 - h;

    // ripples spreading round her on the water
    for r in [2.4, 3.2] {
        f.add(Ring(v(c[0], c[1], w - 0.05), UP, r, fp(0.28, 0.4)), 0.1);
    }
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}
