//! Azukiarai, Small, 25 mm base: the bean washer of Japanese folklore, a small, hunched old man heard by
//! rivers at dusk washing azuki beans with a "shoki shoki" sound and singing about whether to wash beans or
//! catch a man to eat. He squats on the bank of a stream, grinning, a bamboo sieve of beans in both hands dipped
//! over the water, beans spilling from it onto a flat stone, a bundle of beans in a cloth beside him.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{clipped, whole};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4243;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 16.0), cfg.vox(0.07));
    let nz = Noise3::new(0.5, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.25;
    let cloth = |p: V3| 0.06 * nz.at(p);

    // the stream: a raised bank behind, a channel in front with ripples, a flat stone
    // bank: a heightfield that slopes down to the stream in front and fades into the base at the rim
    let bank = |p: V3| {
        let rr = (p[0].powi(2) + p[1].powi(2)).sqrt();
        // wavy water's edge
        let edge = -2.6 + 0.5 * (p[0] * 0.45).sin();
        let rise = ((p[1] - edge) / 2.4).clamp(0.0, 1.0);
        let rise = rise * rise * (3.0 - 2.0 * rise);
        let fade = ((r_top - 0.6 - rr) / 2.2).clamp(0.0, 1.0);
        let top = g - 0.45 + (1.35 + 0.12 * nz.at(v(p[0] * 0.6, p[1] * 0.6, 0.0 * p[2]))) * rise * fade;
        (p[2] - top) * 0.7
    };

    f.add(Func(&bank, v(-r_top, -4.0, h - 0.7), v(r_top, r_top, g + 1.3)), 0.3);
    // flat stepping stone in the stream
    f.add(Displace(Ellipsoid(v(-2.2, -4.6, h - 0.05), v(2.2, 1.7, 0.6), M3::ID), |p: V3| 0.1 * nz.at(p), 0.12), 0.3);
    // bank top
    let b = g + 0.9;

    // squatting legs and bare feet
    let pel = v(0.0, 1.6, b + 3.2);
    for sx in [-1.0, 1.0] {
        let hip = pel + v(sx * 1.0, 0.0, 0.0);
        let knee = v(sx * 1.8, -0.9, b + 4.4);
        let ank = v(sx * 1.6, 0.1, b + 0.9);
        // thigh
        f.add(Tube::new(&[hip, knee], &[0.85, 0.58], false), 0.4);
        // bony knee
        f.add(Sphere(knee, 0.58), 0.2);
        // shin
        f.add(Tube::new(&[knee, ank], &[0.65 + fp(0.0, 0.1), 0.5 + fp(0.0, 0.12)], false), 0.3);
        // foot
        f.add(Ellipsoid(v(sx * 1.7, -0.5, b + 0.45), v(0.65, 1.25, 0.42), M3::ID), 0.3);
        for (i, x) in [-0.4, -0.13, 0.13, 0.4].into_iter().enumerate() {
            // toes
            f.add(Sphere(v(sx * 1.7 + x, -1.7 + 0.08 * (i as f64 - 1.5).abs(), b + 0.35), rf(0.26)), 0.08);
        }
    }

    // hunched body in a ragged short kimono with a rope belt
    // seat and hips
    f.add(Displace(Ellipsoid(pel + v(0.0, 0.3, 0.9), v(2.1, 2.0, 1.6), M3::ID), &cloth, 0.07), 0.6);
    let torso = [pel + v(0.0, 0.5, 1.0), pel + v(0.0, 0.3, 3.2), pel + v(0.0, -0.8, 4.8)];
    // hunched back
    f.add(Displace(Tube::new(&spline(&torso, 3), &[2.0, 2.0, 1.95, 1.9, 1.85, 1.75, 1.6], false), &cloth, 0.07), 0.6);
    // hump
    f.add(Displace(Ellipsoid(pel + v(0.0, 1.2, 3.8), v(1.9, 1.2, 1.5), M3::ID), &cloth, 0.07), 0.8);
    // ragged hem strips hanging round the hips
    for j in 0..7 {
        let a = (-160.0 + 50.0 * j as f64).to_radians();
        let c = pel + v(2.1 * a.sin(), 0.3 + 2.0 * a.cos(), 0.5);
        f.add(
            Cuboid(c + v(0.0, 0.0, -0.35), v(0.45, 0.25, 0.55), 0.12, rot(rng.uniform(-10.0, 10.0), 0.0, -a.to_degrees())),
            0.12,
        );
    }
    // rope belt
    f.add(Ring(pel + v(0.0, 0.45, 1.9), v(0.0, 0.15, 1.0).unit(), 2.0, 0.24), 0.06);
    // crossed collar
    for sx in [-1.0, 1.0] {
        f.add(even(&[pel + v(sx * 1.1, -0.3, 5.1), pel + v(-sx * 0.3, -1.5, 3.4)], 0.26), 0.12);
    }
    for (q, nrm, w, hs) in [
        (pel + v(0.9, 2.05, 2.6), v(0.3, 1.0, 0.0), 0.75, 0.6),
        (pel + v(-1.0, 1.85, 3.9), v(-0.4, 1.0, 0.3), 0.6, 0.55),
        (pel + v(1.85, 0.6, 1.0), v(1.0, 0.2, 0.0), 0.55, 0.5),
    ] {
        // sewn-on patches with stitches
        let nrm = nrm.unit();
        let u = UP.cross(nrm).unit();
        let ms = M3([u, nrm.cross(u), nrm]);
        f.add(Cuboid(q, v(w, hs, fp(0.12, 0.2)), 0.06, ms), 0.04);
        if !cfg.fdm {
            for t in linspace(-1.0, 1.0, 5) {
                for sgn in [-1.0, 1.0] {
                    f.sub(Sphere(q + u * t * w * 0.85 + nrm.cross(u) * sgn * hs * 0.85 + nrm * 0.12, 0.08), 0.01);
                }
            }
        }
    }
    // folds of cloth bunched above the belt
    for (j, dz) in [2.35, 2.75].into_iter().enumerate() {
        f.add(Ring(pel + v(0.0, 0.4 - 0.05 * j as f64, dz), v(0.0, 0.2, 1.0).unit(), 2.0 - 0.05 * j as f64, fp(0.17, 0.3)), 0.15);
    }

    // the head: bald dome, fringe of wild hair, bushy brows, big ears, long nose, toothy grin
    let hc = pel + v(0.0, -2.0, 6.4);
    // neck
    f.add(Cone(pel + v(0.0, -0.9, 4.8), hc + v(0.0, 0.5, -1.2), 0.75, 0.8), 0.3);
    f.add(Ellipsoid(hc, v(2.0, 1.9, 2.05), M3::ID), 0.3);
    // jaw
    f.add(Ellipsoid(hc + v(0.0, -0.6, -1.0), v(1.55, 1.3, 1.1), M3::ID), 0.5);
    let head_top = hc[2] + 2.05 - h;
    let hr = fp(0.17, 0.5);
    // thin, wispy white hair round the back and sides
    for j in 0..cfg.choose(22, 11) {
        let a = (-125.0 + 250.0 * j as f64 / (cfg.choose(22, 11) as f64 - 1.0)).to_radians() + rng.uniform(-0.05, 0.05);
        let p0 = hc + v(1.8 * a.sin(), 1.7 * a.cos(), rng.uniform(-0.1, 0.5));
        let d = v(a.sin(), a.cos(), 0.0).unit();
        let l = rng.uniform(1.2, 2.0);
        let pts = [
            p0,
            p0 + d * l * 0.45 + v(0.0, 0.0, 0.15),
            p0 + d * l * 0.8 + v(0.2 * rng.uniform(-1.0, 1.0), 0.0, -0.35),
            p0 + d * l + v(0.3 * rng.uniform(-1.0, 1.0), 0.0, -0.9),
        ];
        f.add(even(&spline(&pts, 3), rf(hr)), 0.03);
    }
    let fy = hc[1] - 1.85;
    for sx in [-1.0, 1.0] {
        // bushy brow
        f.add(Ellipsoid(v(hc[0] + sx * 0.75, fy + 0.25, hc[2] + 0.75), v(0.75, 0.38, 0.32), rot(0.0, sx * 15.0, 0.0)), 0.12);
        let e = v(hc[0] + sx * 0.7, fy + 0.35, hc[2] + 0.3);
        // squinting eye
        f.sub(Ellipsoid(e, v(0.42, 0.3, 0.25), M3::ID), 0.08);
        // lower lid crease
        f.add(Ellipsoid(v(hc[0] + sx * 0.7, fy + 0.3, hc[2] + 0.12), v(0.42, 0.25, 0.14), M3::ID), 0.06);
        // big ears
        f.add(Ellipsoid(hc + v(sx * 2.0, 0.1, 0.1), v(0.35, 0.8, 1.0), rot(0.0, 0.0, sx * 20.0)), 0.15);
    }
    // long nose
    f.add(Cone(v(hc[0], fy + 0.15, hc[2] + 0.35), v(hc[0], fy - 0.55, hc[2] - 0.45), 0.3, 0.42), 0.2);
    let mc = v(hc[0], fy + 0.15, hc[2] - 1.05);
    let mouth = [-1.1, -0.55, 0.0, 0.55, 1.1]
        .map(|x: f64| mc + v(x, -0.05 * (1.0 - x.abs() / 1.1) - fp(0.0, 0.2), 0.35 * (x / 1.1).powi(2)));
    // wide grin
    f.sub(Tube::new(&mouth, &[0.2, 0.32, 0.36, 0.32, 0.2].map(|r: f64| r + fp(0.0, 0.15)), false), 0.06);
    // crooked teeth, one missing
    for (x, dz) in if !cfg.fdm { vec![(-0.6, 0.0), (-0.2, -0.06), (0.6, 0.05)] } else { vec![(-0.4, 0.0), (0.6, 0.05)] } {
        f.add(Cuboid(mc + v(x, 0.12, 0.08 + dz + 0.2 * (x / 1.1).powi(2)), v(fp(0.16, 0.28), 0.18, 0.22), 0.05, M3::ID), 0.03);
    }
    // forehead wrinkles
    for &dz in cfg.choose(&[1.25, 1.6][..], &[1.4]) {
        let pts = linspace(-1.1, 1.1, 6).map(|x: f64| {
            hc + v(
                x,
                -1.9 * (1.0 - (x / 2.0).powi(2) - (dz / 2.05_f64).powi(2)).max(0.05).sqrt() + 0.12,
                dz + 0.08 * (x * 2.0).cos(),
            )
        });
        f.add(even(&pts.collect::<Vec<_>>(), rf(0.15)), 0.08);
    }
    if !cfg.fdm {
        // crow's feet fanning from the eye corners
        for sx in [-1.0, 1.0] {
            let c0 = v(hc[0] + sx * 1.25, fy + 0.6, hc[2] + 0.3);
            for a in [-25.0_f64, 0.0, 25.0] {
                let r = a.to_radians();
                f.add(Cone(c0, c0 + v(sx * 0.6 * r.cos(), 0.25, 0.6 * r.sin()), 0.15, 0.12), 0.04);
            }
        }
        // deep lines from the nose to the mouth corners
        for sx in [-1.0, 1.0] {
            f.add(
                even(&[v(hc[0] + sx * 0.45, fy + 0.15, hc[2] - 0.2), v(hc[0] + sx * 1.05, fy + 0.25, hc[2] - 0.95)], 0.15),
                0.06,
            );
        }
    }

    // thin arms and the sieve of beans held over the water
    // held up, shaken over the stream
    let sv = v(0.0, -3.9, b + 3.5);
    for sx in [-1.0, 1.0] {
        let sh = pel + v(sx * 1.75, -0.7, 4.6);
        let el = v(sx * 2.9, -1.4, b + 4.3);
        let wr = sv + v(sx * 2.0, 0.1, 0.35);
        f.add(
            Tube::new(&spline(&[sh, el, wr], 3), &[0.62, 0.55, 0.5, 0.45, 0.42, 0.4, 0.38].map(|r: f64| r + fp(0.0, 0.1)), false),
            0.25,
        );
        // short kimono sleeve over the upper arm, folded at the elbow; the right one torn
        let sl = linspace(0.0, 0.85, 5).map(|t: f64| sh + (el - sh) * t).collect::<Vec<_>>();
        f.add(Displace(Tube::new(&sl, &[0.95, 1.0, 1.02, 1.0, 0.95], false), &cloth, 0.07), 0.3);
        let ad = (el - sh).unit();
        // folds bunched toward the elbow
        for t in if !cfg.fdm { vec![0.62, 0.78] } else { vec![0.7] } {
            f.add(Ring(sh + (el - sh) * t, ad.unit(), 0.95, fp(0.17, 0.28)), 0.12);
        }
        // FDM: no torn strips
        if sx < 0.0 && !cfg.fdm {
            let hem = sh + (el - sh) * 0.85;
            let e1 = ad.cross(UP).unit();
            let e2 = ad.cross(e1);
            // ragged strips hanging from the torn hem
            for k in 0..6 {
                let a = k as f64 * PI / 3.0 + 0.3;
                let q = hem + (e1 * a.cos() + e2 * a.sin()) * 0.85;
                let l = rng.uniform(0.6, 1.2);
                f.add(
                    Cuboid(
                        q + v(0.0, 0.0, -l / 2.0) + ad * 0.2,
                        v(0.3, fp(0.15, 0.45), l / 2.0),
                        0.08,
                        rot(0.0, 0.0, a.to_degrees()),
                    ),
                    0.08,
                );
            }
        }
        // hand on the rim
        f.add(Ellipsoid(wr + v(-sx * 0.1, 0.0, 0.1), v(0.42, 0.5, 0.38), M3::ID), 0.12);
        for j in 0..3 {
            // fingers over the rim
            f.add(
                Cone(
                    wr + v(-sx * 0.15, -0.3 + 0.3 * j as f64, 0.1),
                    wr + v(-sx * 0.55, -0.3 + 0.3 * j as f64, -0.35),
                    rf(0.2),
                    rf(0.18),
                ),
                0.05,
            );
        }
    }
    let bowl = Func(
        |p: V3| {
            ((((p[0] - sv[0]).powi(2) + (p[1] - sv[1]).powi(2) + (p[2] - (sv[2] + 1.6)).powi(2)).sqrt() - 2.6).abs()
                - fp(0.4, 0.52))
            .max(p[2] - (sv[2] + 0.4))
        },
        sv - v(3.0, 3.0, 1.4),
        sv + v(3.0, 3.0, 0.8),
    );
    // shallow woven sieve
    f.add(&bowl, 0.1);
    // bound rim, centred on the wall
    f.add(Ring(sv + v(0.0, 0.0, 0.4), UP, 2.31, fp(0.46, 0.56)), 0.15);
    for a in (0..360).step_by(30) {
        let r = (a as f64).to_radians();
        // woven ribs on the underside of the sieve
        if a % 60 == 0 {
            f.add(
                even(
                    &[
                        sv + v(0.3 * r.cos(), 0.3 * r.sin(), -1.0 - 0.38),
                        sv + v(1.3 * r.cos(), 1.3 * r.sin(), -0.62 - 0.4),
                        sv + v(2.15 * r.cos(), 2.15 * r.sin(), 0.05),
                    ],
                    rf(0.2),
                ),
                0.1,
            );
        }
    }
    // a mound under the beans, so the gaps between them stay shallow
    if cfg.fdm {
        f.add(Ellipsoid(sv + v(0.0, 0.0, -0.25), v(1.5, 1.5, 0.5), M3::ID), 0.2);
    }
    // crisp, uniform small beans heaped in the sieve
    for j in 0..cfg.choose(38, 22) {
        let r = 1.5 * ((j as f64 + 0.5) / cfg.choose(38, 22) as f64).sqrt();
        let a = j as f64 * 2.39996;
        let z = sv[2] - 0.35 + 0.6 * (1.0 - r / 1.5);
        f.add(
            Ellipsoid(
                v(sv[0] + r * a.cos(), sv[1] + r * a.sin(), z),
                v(0.32, 0.23, 0.23) * fp(1.0, 1.45),
                rot(0.0, 0.0, a.to_degrees() + 90.0),
            ),
            fp(0.015, 0.12),
        );
    }
    // water running out of the sieve: a trickle down to the stream (which also carries the sieve) and drips
    // spilling over the front of the rim
    let bot = sv + v(0.4, -2.15, 0.15);
    let surf = v(0.9, -7.6, h - 0.1);
    f.add(
        Tube::new(
            &spline(&[bot, bot + v(0.15, -1.2, -0.6), (bot + surf) / 2.0 + v(0.2, -0.9, 0.2), surf], 3),
            &[&[fp(0.36, 0.5); 9][..], &[0.55]].concat(),
            false,
        ),
        0.1,
    );
    // splash ring where it hits
    f.add(Ellipsoid(surf, v(0.9, 0.8, 0.2), M3::ID), 0.2);
    // drips hanging from the weave
    for (dx, dy, l) in [(-1.0, 0.4, 0.9), (1.2, 0.5, 0.7), (-0.3, 1.1, 0.6)] {
        let q = sv + v(dx, dy, -0.75);
        f.add(Cone(q, q - v(0.0, 0.0, l), rf(0.22), rf(0.25)), 0.05);
        f.add(Sphere(q - v(0.0, 0.0, l + 0.1), rf(0.32)), 0.08);
    }
    // spilled beans on the stone
    for (j, (x, y)) in [(-1.2, -4.4), (-2.0, -4.1), (-2.8, -4.9), (-1.6, -5.1), (-3.3, -4.2)].into_iter().enumerate() {
        f.add(Ellipsoid(v(x, y, h + 0.6), v(0.38, 0.28, 0.28) * fp(1.0, 1.4), rot(0.0, 0.0, 40.0 * j as f64)), 0.05);
    }

    // a bundle of beans in a knotted cloth on the bank
    let bc = v(5.0, 2.8, b + 1.1);
    f.add(Displace(Ellipsoid(bc, v(1.6, 1.4, 1.2), M3::ID), &cloth, 0.07), 0.3);
    for sx in [-1.0, 1.0] {
        // knot ears
        f.add(Ellipsoid(bc + v(sx * 0.45, 0.0, 1.25), v(0.5, fp(0.3, 0.48), 0.55), rot(0.0, sx * 35.0, 0.0)), 0.12);
    }
    let body = whole(clipped(f, h, r_top - 0.3).to_solid()?);

    // the stream along the front, sunk into the base
    let channel = move |p: V3| {
        let edge = -2.6 + 0.5 * (p[0] * 0.45).sin();
        let side = (p[1] - edge - 1.6 * (p[2] - (h - 0.45))) * 0.5;
        side.max(h - 0.45 - p[2]).max(p[0].hypot(p[1]) - (r_top - 1.7))
    };
    let lo = v(-r_top, -r_top, h - 0.6);
    let mut bed = Field::new(lo, v(r_top, 0.0, h + 1.0), cfg.vox(0.09));
    bed.add(Func(channel, lo, v(r_top, 0.0, h + 1.0)), 0.0);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?.difference(&bed.to_solid()?);
    let mut water = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, 0.0, h + 6.0), cfg.vox(0.08));
    water.add(Func(move |p: V3| (channel(p) - 0.12).max(p[2] - (h - 0.2)), lo, v(r_top, 0.0, h)), 0.0);
    // ripples
    for (y0, x0, x1) in [(-5.6, -8.5, -3.2), (-7.2, -4.0, 3.5), (-8.8, 0.5, 6.5), (-6.4, 3.8, 8.2), (-3.9, 2.8, 7.0)] {
        let line = linspace(x0, x1, 9).map(|x: f64| v(x, y0 + 0.25 * (x * 0.8 + y0).sin(), h - 0.2));
        water.add(even(&line.collect::<Vec<_>>(), rf(fp(0.16, 0.3))), 0.05);
    }
    // reeds
    let rr = fp(0.4, 0.55);
    for (cx, cy) in [(-7.2, -4.6), (6.6, -4.4)] {
        for k in 0..5 {
            let a = k as f64 * 1.26 + cx;
            let out = v(a.cos(), a.sin(), 0.0);
            let b0 = v(cx, cy, h - 0.3) + out * fp(0.45, 0.95);
            let tip = b0 + out * 0.5 + UP * (3.0 + 1.6 * (k * 7 % 5) as f64 / 4.0);
            let stem = spline(&[b0, b0.lerp(tip, 0.5) + out * 0.1, tip], 3);
            water.add(taper(&stem, rr, rr * 0.88), 0.1);
        }
    }
    water.floor(h - 0.6);
    figure(Manifold::batch_union(&[base, water.to_solid()?, body]), &[("head_top", head_top)])
}
