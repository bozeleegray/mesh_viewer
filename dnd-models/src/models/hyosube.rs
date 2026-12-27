//! Hyosube, Small, 25 mm base: the hairy river imp of Kyushu folklore, a kappa-kin that crosses the mountains in
//! autumn calling "hyo-hyo", covered in shaggy fur, bald-headed with a grinning, wrinkled face, that sneaks into eggplant
//! fields at night to gorge on the crop and bathes in the farmers' bathtubs; whoever sees it laugh catches a fever. It
//! crouches in an eggplant patch, a half-eaten eggplant in one long-fingered hand and another grabbed in the other,
//! laughing with its mouth wide open.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::on_base;

use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// A hanging aubergine from `top` along d, with a calyx cap.
fn eggplant(cfg: &Cfg, f: &mut Field, top: V3, d: V3, l: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let d = d.unit();
    f.add(
        Tube::new(&spline(&[top, top + d * l * 0.4, top + d * l], 2), &[fp(0.45, 0.5), 0.6, 0.7, 0.65, fp(0.4, 0.5)], false),
        0.2,
    );
    for j in 0..4 {
        let a = j as f64 * PI / 2.0;
        let s = d.cross(v(a.cos(), a.sin(), 0.3)).unit();
        // calyx
        f.add(Cone(top, top + d * 0.5 + s * 0.55, fp(0.3, 0.47), rf(0.2)), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 6363;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 15.0), cfg.vox(fp(0.065, 0.07)));
    let nz = Noise3::new(0.8, SEED);
    let g = h + 0.2;

    // field rows and eggplant plants on stakes
    // tilled furrow ridges with rounded ends and raked soil
    for y in [-6.5, 5.0] {
        let xe = ((r_top - 1.6).powi(2) - y * y).max(1.0).sqrt();
        f.add(
            Displace(
                even(&[v(-xe, y, g - 0.1), v(xe, y, g - 0.1)], 1.2),
                |p: V3| 0.12 * nz.at(p * 2.5) + 0.07 * (p[0] * 4.0).sin() * (p[1] * 3.0).cos(),
                0.2,
            ),
            0.2,
        );
    }
    // thinned, kept clear of the figure
    let plants = [(-6.0, 5.0), (-2.2, 5.4), (7.2, -5.8), (-7.2, -5.6)];
    for (x, y) in plants.iter().copied() {
        let b = v(x, y, g + 0.4);
        // bamboo stake
        f.add(Tube::new(&[b, b + v(0.0, 0.0, 5.5)], &[fp(0.32, 0.48), fp(0.3, 0.47)], false), 0.04);
        // stem
        f.add(Tube::new(&[b + v(0.3, 0.0, 0.0), b + v(0.5, 0.2, 4.5)], &[fp(0.4, 0.5), fp(0.3, 0.47)], false), 0.1);
        // leaves
        for j in 0..4 {
            let a = j as f64 * 2.0 * PI / 4.0 + 0.5;
            let p = b + v(0.4, 0.1, 2.0 + 0.7 * j as f64);
            let d = v(a.cos(), a.sin(), 0.3);
            f.add(Ellipsoid(p + d * 0.9, v(0.9, fp(0.5, 0.6), fp(0.4, 0.5)), rot(0.0, 0.0, a.to_degrees())), 0.08);
        }
        eggplant(cfg, &mut f, b + v(0.6, -0.2, 3.2), v(0.2, -0.3, -1.0), 1.8);
    }

    // the goemonburo behind: a staved tub on a stone firebox, logs burning in the fire-hole, steam rising
    let bt = v(7.0, 2.0, g);
    // stone firebox
    f.add(Cuboid(bt + v(0.0, 0.0, 0.6), v(2.5, 2.5, 0.95), 0.25, M3::ID), 0.05);
    // arched fire-hole
    f.sub(
        Func(
            |p: V3| {
                (((p[0] - bt[0]).powi(2) + (p[2] - bt[2] - 0.3).max(0.0).powi(2)).sqrt() - 1.0)
                    .max(bt[2] - 0.3 - p[2])
                    .max((p[1] - (bt[1] - 2.2)).abs() - 0.9)
            },
            bt + v(-1.3, -3.4, -0.5),
            bt + v(1.3, -1.0, 1.5),
        ),
        0.05,
    );
    for (o, yaw) in [(-0.3, 20.0_f64), (0.35, -25.0)] {
        // logs
        f.add(
            even(
                &[
                    bt + v(o - 0.6 * yaw.to_radians().cos(), -2.2 - 0.6 * yaw.to_radians().sin(), 0.0),
                    bt + v(o + 0.6 * yaw.to_radians().cos(), -2.2 + 0.6 * yaw.to_radians().sin(), 0.0),
                ],
                fp(0.28, 0.47),
            ),
            0.06,
        );
    }
    for (dx, hs) in [(-0.3, 0.9), (0.2, 1.1), (0.0, 0.7)] {
        // flames
        f.add(Cone(bt + v(dx, -2.2, 0.15), bt + v(dx * 1.3, -2.2, 0.15 + hs), fp(0.3, 0.47), rf(0.15)), 0.12);
    }
    let tb = g + 1.55;
    let tub = |p: V3| {
        let r = ((p[0] - bt[0]).powi(2) + (p[1] - bt[1]).powi(2)).sqrt();
        let outer = (r - 2.2).max((p[2] - (tb + 2.7)).max(tb - 0.1 - p[2]));
        let inner = (r - 1.3).max(tb + 0.9 - p[2]);
        outer.max(-inner)
    };

    f.add(Func(&tub, v(bt[0], bt[1], tb) - v(2.6, 2.6, 0.3), v(bt[0], bt[1], tb) + v(2.6, 2.6, 2.9)), 0.05);
    let nst = cfg.choose(16, 10);
    // stave ridges
    for j in 0..nst {
        let a = j as f64 * 2.0 * PI / nst as f64;
        let dr = v(a.cos(), a.sin(), 0.0);
        f.add(even(&[v(bt[0], bt[1], tb) + dr * 2.17, v(bt[0], bt[1], tb + 2.65) + dr * 2.17], fp(0.22, 0.36)), 0.05);
    }
    for z in [0.6, 2.2] {
        // hoops
        f.add(Ring(v(bt[0], bt[1], tb + z), UP, 2.3, fp(0.25, 0.47)), 0.02);
    }
    // hot water
    f.add(
        Func(
            |p: V3| {
                (((p[0] - bt[0]).powi(2) + (p[1] - bt[1]).powi(2)).sqrt() - 1.35).max((p[2] - (tb + 2.2)).max(tb + 0.8 - p[2]))
            },
            v(bt[0] - 1.5, bt[1] - 1.5, tb + 1.8),
            v(bt[0] + 1.5, bt[1] + 1.5, tb + 2.6),
        ),
        0.05,
    );
    // wisps of steam
    for (ph, hgt) in [(0.0, 3.6), (2.1, 3.0), (4.2, 3.3)] {
        let sq = linspace(0.0, 1.0, 10)
            .map(|t| {
                v(
                    bt[0] + 0.7 * (ph + t * 3.0).cos() * (1.0 - 0.4 * t),
                    bt[1] + 0.7 * (ph + t * 3.0).sin() * (1.0 - 0.4 * t),
                    tb + 2.2 + 0.6 * hgt * t,
                )
            })
            .collect::<Vec<_>>();
        f.add(taper(&sq, 0.6, fp(0.32, 0.5)), 0.3);
    }

    // the hyosube, crouching, enlarged, in a continuous shaggy coat
    let c = v(-0.8, -0.8, 0.0);
    let bc = v(c[0], c[1], g + 3.4);
    let (brx, bry, brz) = (2.3, 2.05, 2.4);
    // pot-bellied furry body
    f.add(Displace(Ellipsoid(bc, v(brx, bry, brz), M3::ID), |p: V3| 0.2 * nz.at(p * 2.5), 0.25), 0.6);
    // layered rows of long hair hanging down over each other
    for (row, el) in [60.0_f64, 30.0, 0.0, -25.0].into_iter().enumerate() {
        let nl = 15;
        for j in 0..nl {
            let a = (j as f64 + 0.5 * (row % 2) as f64) * 2.0 * PI / nl as f64;
            let (ce, se) = (el.to_radians().cos(), el.to_radians().sin());
            let dr = v(ce * a.cos(), ce * a.sin(), se);
            let p0 = bc + dr.zip(v(brx, bry, brz), |a, b| a * b) * 0.9;
            let outw = v(a.cos(), a.sin(), 0.0);
            let l = 1.3 + 0.35 * ((j * 7 + row * 3) % 4) as f64 / 3.0;
            let p1 = p0 + outw * 0.35 + v(0.0, 0.0, -l * 0.55);
            let p2 = p0 + outw * 0.45 + v(0.1 * (j as f64).sin(), 0.1 * (j as f64).cos(), -l);
            f.add(taper(&spline(&[p0, p1, p2], 2), fp(0.38, 0.52), fp(0.28, 0.47)), 0.15);
        }
    }
    // short bowed legs, big flat feet
    for sx in [-1.0, 1.0] {
        let hp = bc + v(sx * 1.1, 0.2, -1.6);
        let kn = hp + v(sx * 1.0, -0.8, -0.2);
        let ft = v(hp[0] + sx * 0.8, hp[1] - 0.6, g + 0.35);
        f.add(Tube::new(&[hp, kn, ft + v(0.0, 0.0, 0.3)], &[0.75, 0.55, 0.45], false), 0.25);
        f.add(Ellipsoid(ft + v(0.0, -0.5, 0.0), v(0.65, 1.1, 0.35), M3::ID), 0.15);
        for k in 0..3 {
            // toes
            f.add(Sphere(ft + v((k as f64 - 1.0) * 0.35, -1.45, 0.0), fp(0.3, 0.47)), 0.05);
        }
    }
    // long gangly arms: one to the mouth with a half-eaten eggplant, one grabbing another
    let mut hands = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = bc + v(sx * 1.95, -0.2, 1.4);
        let (el, hd) = if sx < 0.0 {
            let el = sh + v(-1.8, -0.6, -1.2);
            let hd = el + v(1.2, -1.6, 1.8);
            (el, hd)
        } else {
            let el = sh + v(1.6, -1.0, -0.2);
            let hd = el + v(0.6, -1.6, -1.6);
            (el, hd)
        };
        f.add(Tube::new(&[sh, el, hd], &[0.55, fp(0.4, 0.5), fp(0.36, 0.48)], false), 0.2);
        // knobbly elbow
        f.add(Sphere(el, 0.45), 0.1);
        f.add(Sphere(hd, 0.45), 0.1);
        for k in 0..4 {
            let d = v(sx * 0.3 * (k as f64 - 1.5), -1.0, if sx < 0.0 { 0.3 } else { -0.6 }).unit();
            // long fingers
            f.add(even(&[hd, hd + d * 0.9], fp(0.27, 0.47)), 0.03);
        }
        hands.push(hd);
    }
    // half-eaten, held up
    eggplant(cfg, &mut f, hands[0] + v(0.3, -0.3, 0.3), v(0.4, -0.2, 1.0), 1.4);
    // grabbed one
    eggplant(cfg, &mut f, hands[1] + v(0.1, -0.4, -0.2), v(0.2, -0.4, -1.0), 1.8);

    // bald round head, enlarged, roaring with laughter
    let hc = bc + v(0.0, -0.6, 3.5);
    let hr = 1.75;
    f.add(Sphere(hc, hr), 0.4);
    // wrinkled brow
    for z in [0.65, 0.95] {
        f.add(even(&[hc + v(-1.0, -1.38, z), hc + v(0.0, -1.6, z + 0.05), hc + v(1.0, -1.38, z)], fp(0.15, 0.4)), 0.05);
    }
    for sx in [-1.0, 1.0] {
        // droopy ears
        f.add(Ellipsoid(hc + v(sx * 1.75, 0.0, -0.2), v(fp(0.38, 0.47), 0.6, 0.85), rot(0.0, sx * 25.0, 0.0)), 0.1);
        let e = hc + v(sx * 0.58, -1.55, 0.25);
        let eq = linspace(0.2, PI - 0.2, 6).map(|t| e + v(sx * 0.3 * t.cos(), -0.02, 0.12 * t.sin())).collect::<Vec<_>>();
        // eyes squeezed shut into laughing crescents
        f.add(even(&eq, fp(0.12, 0.38)), 0.03);
        // crow's feet
        for k in 0..3 {
            f.add(
                Tube::new(
                    &[e + v(sx * 0.35, 0.05, 0.0), e + v(sx * 0.8, 0.35, 0.25 * (k as f64 - 1.0))],
                    &[fp(0.11, 0.36), fp(0.1, 0.34)],
                    false,
                ),
                0.04,
            );
        }
        // bunched cheeks
        f.add(Sphere(hc + v(sx * 0.85, -1.3, -0.45), 0.42), 0.12);
        // laugh lines
        f.add(
            even(
                &spline(&[hc + v(sx * 0.45, -1.7, -0.25), hc + v(sx * 0.95, -1.45, -0.85), hc + v(sx * 0.95, -1.25, -1.45)], 2),
                fp(0.14, 0.4),
            ),
            0.06,
        );
    }
    // big nose
    f.add(Sphere(hc + v(0.0, -1.85, -0.05), 0.5), 0.1);
    let mo = hc + v(0.0, -1.45, -1.05);
    // huge, wide laughing mouth
    f.sub(Ellipsoid(mo, v(1.15, 0.6, 0.55), M3::ID), 0.06);
    for j in 0..7 {
        let x = -0.75 + 0.25 * j as f64;
        // teeth
        f.add(Cuboid(mo + v(x, -0.32, 0.38), v(fp(0.1, 0.15), fp(0.13, 0.16), 0.15), 0.03, M3::ID), 0.01);
    }
    // tongue
    f.add(Ellipsoid(mo + v(0.0, -0.05, -0.3), v(0.6, 0.35, 0.15), M3::ID), 0.05);
    let head_top = hc[2] + hr - h;
    figure(on_base(cfg, f, DIAM, Style::Earth, SEED)?, &[("head_top", head_top)])
}
