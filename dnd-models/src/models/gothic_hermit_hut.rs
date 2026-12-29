//! Haunted Gothic Town (#141), batch 7: Fortune Teller's Wagon (#159), 2x1. A tall bow-roofed wagon on spoked wheels with an
//! eye and a moon on its sides, a door 30 mm high, steps let down on chains and a lantern. Inside are a card table with
//! a crystal ball between two stools, a bunk and a shelf. A campfire burns before the steps, a rope lies by the empty
//! tethering post. The roof lifts off.
//!
//! Units mm, Z up, front = -Y. Modeled with the wagon along Y and its door at -Y, then turned: local (x, y) is (y, -x).
//! Prints: base, roof.
use crate::geom::v;
use crate::kits::capital::{houses_jar, relief, shelf, stool};
use crate::kits::gothic::{ZG, shutter, stair, window};
use crate::kits::gothic_outskirts::{earth, eye_sign, hung_lantern, leaves};
use crate::kits::mountain::face_xf;
use crate::kits::ruin_props::{arch_poly, campfire};
use crate::kits::steppe_camp::wheel;
use crate::kits::underdark::filled;
use crate::kits::village::{
    CLEAR, G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, prism, rod, rope, sphere, torus, union,
};
use crate::kits::village_props::crow;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sizes of the plate.
const HX: f64 = G / 2.0;
const HY: f64 = G;
/// The body: half its width, its ends (door first), underside, floor, eaves.
const W: f64 = 8.5;
const Y0: f64 = -7.0;
const Y1: f64 = 20.0;
const ZB: f64 = 7.5;
const ZF: f64 = 9.5;
const ZE: f64 = 34.0;
/// The arch of its ends and of the roof on them: radius and height of the center.
const RA: f64 = 8.516;
const ZC: f64 = 33.484;
/// Thickness of the roof.
const TR: f64 = 2.2;
/// Wheels: y of the axle, radius.
const WHEELS: [[f64; 2]; 2] = [[-1.4, 4.8], [14.6, 3.9]];
const XW: f64 = 10.1;
/// How far the wheels stand in their ruts.
const RUT: f64 = 0.45;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(159);
    let rng = &mut rng;
    let ground = earth(cfg, HX, HY, 1590, |x, y, z| {
        let rut = (1.0 - ((x.abs() - XW) / 1.2).powi(2)).max(0.0) * ((18.6 - y) / 2.0).clamp(0.0, 1.0);
        z - (RUT - 0.2) * rut
    });
    let base = union(&[
        ground,
        body(cfg),
        gear(cfg),
        inside(cfg),
        steps(cfg),
        campfire(cfg, -6.4, -20.0, ZG, rng),
        tether(cfg),
        leaves(cfg, 7, [HX, HY, ZG], rng, |x, y| (y > 5.0 && x.abs() < 7.6) || ((x - 4.0).abs() < 2.0 && y < -16.0)),
    ]);
    filled(vec![("base", base.rotate(0.0, 0.0, 90.0)), ("roof", roof(cfg).rotate(0.0, 0.0, 90.0))])
}

/// Section of the wagon [x, z] under the arch of radius r, down to z0.
fn section(cfg: &Cfg, r: f64, z0: f64) -> Vec<[f64; 2]> {
    let n = cfg.seg(64);
    let low = (z0.max(ZE) - ZC).max(0.0);
    let a0 = (low / r).asin();
    let arc = (0..=n).map(|i| a0 + (PI - 2.0 * a0) * i as f64 / n as f64).map(|a| [r * a.cos(), ZC + r * a.sin()]);
    let x = r * a0.cos();
    [vec![[-x, z0], [x, z0]], arc.collect()].concat()
}

fn body(cfg: &Cfg) -> Manifold {
    let shell = relief(&section(cfg, RA, ZB), -Y0, Y1);
    let room = bx(T - W, W - T, Y0 + T, Y1 - T, ZF, 60.0);
    let g = cfg.pick(0.2, 0.32);
    let pitch = cfg.pick(2.3, 3.2);
    let mut cuts = vec![room];
    // boards of the walls and of the floor
    for y in arange(Y0 + pitch, Y1 - 1.0, pitch) {
        cuts.extend([-W, W].map(|x| bx(x - 0.3, x + 0.3, y - g, y + g, ZB + 2.0, ZE)));
    }
    for x in arange(pitch - W, W - 1.0, pitch) {
        cuts.extend([Y0, Y1].map(|y| bx(x - g, x + g, y - 0.3, y + 0.3, ZB + 2.0, 60.0)));
        cuts.push(bx(x - g, x + g, Y0 + T, Y1 - T, ZF - 0.35, ZF + 1.0));
    }
    // sill, waist and cornice, posts at the corners
    let belt = |p: f64, z0: f64, z1: f64| &bx(-W - p, W + p, Y0 - p, Y1 + p, z0, z1) - &bx(0.6 - W, W - 0.6, Y0 + 0.6, Y1 - 0.6, z0 - 1.0, z1 + 1.0);
    let mut trim = vec![belt(0.6, ZB, ZB + 1.8), belt(0.45, 17.0, 18.2), belt(0.6, ZE - 1.6, ZE)];
    for x in [-W, W] {
        for y in [Y0, Y1] {
            trim.push(bx(x - 0.45, x + 0.45, y - 0.45, y + 0.45, ZB, ZE));
        }
    }
    let win = window(0.0, 20.0, 5.0, 10.0);
    let on = |m: Manifold, face: &str| face_xf(&m, face, -W, W, Y0, Y1);
    let mut dress = Vec::new();
    for face in ["left", "right"] {
        cuts.push(on(opening_cut(cfg, &win, T), face));
        dress.push(on(opening_dress(cfg, &win, "plank", T), face));
        dress.push(on(shutter(cfg, &win, -1.0, 0.0), face));
        dress.push(on(shutter(cfg, &win, 1.0, if face == "left" { 9.0 } else { 0.0 }), face));
        dress.push(on(eye_sign(cfg, -10.0, 26.0), face));
        dress.push(on(moon(cfg).translate(10.0, 0.0, 26.0), face));
    }
    // doorway 30 mm high; its frame stops at the arch
    let door = |grow: f64, y0: f64, y1: f64| relief(&arch_poly(8.4 + 2.0 * grow, 30.0 + grow, 33), -y0, y1).translate(0.0, 0.0, ZF);
    dress.push(&(&door(1.1, Y0 - 0.55, Y0 + 0.4) - &door(0.0, Y0 - 2.0, Y0 + 2.0)) ^ &relief(&section(cfg, RA, ZF), 20.0, 40.0));
    cuts.push(door(0.0, Y0 - 3.0, Y0 + T + 0.5));
    union(&[vec![diff(&union(&[vec![shell], trim].concat()), &cuts)], dress].concat())
}

/// Crescent with a star between its horns.
fn moon(cfg: &Cfg) -> Manifold {
    let disc = |x: f64, r: f64, y0: f64| cyl_y(x, 0.0, r, y0, 0.3, cfg.seg(40));
    union(&[&disc(-0.4, 2.1, -0.55) - &disc(0.7, 1.6, -2.0).translate(0.0, 0.5, 0.0), cyl_y(1.3, 0.2, cfg.pick(0.5, 0.6), -0.55, 0.3, 5)])
}

/// Wheels, axles, props under the front, shafts turned up.
fn gear(cfg: &Cfg) -> Manifold {
    let z0 = ZG - RUT;
    let mut parts = Vec::new();
    for [y, r] in WHEELS {
        let z = z0 + r;
        parts.extend([-XW, XW].map(|x| wheel(cfg, x, y, z0, r, 10)));
        parts.extend([-XW - 0.9, XW + 0.9].map(|x| sphere(0.95, 14).translate(x, y, z)));
        parts.push(cyl_x(y, z, 0.8, -XW - 0.6, XW + 0.6, 16));
        parts.push(hull(&[bx(-6.6, 6.6, y - 0.9, y + 0.9, z - 0.9, z), bx(-7.6, 7.6, y - 1.8, y + 1.8, ZB, ZB + 0.3)]));
    }
    let r = cfg.pick(0.75, 0.85);
    for s in [-1.0, 1.0] {
        parts.push(rod(v(s * 5.6, 18.4, ZG - 0.8), v(s * 5.6, 18.4, ZB + 0.3), r, 14));
        parts.push(rod(v(s * 4.6, Y1 - 1.0, ZB + 0.9), v(s * 5.0, 23.8, 27.0), r, 14));
    }
    parts.push(rod(v(-5.6, 23.4, 24.8), v(5.6, 23.4, 24.8), r, 14));
    union(&parts)
}

fn inside(cfg: &Cfg) -> Manifold {
    let (yt, h) = (4.4, ZF + 6.8);
    // table under a cloth with a fringe; cards laid out round the ball
    let mut parts = vec![
        cyl(0.0, yt, h - 0.9, 2.9, 0.9, cfg.seg(40)),
        cone(0.0, yt, ZF - 0.3, 1.7, 1.0, 6.4, cfg.seg(24)),
        cone(0.0, yt, h - 0.1, 0.9, 0.7, 0.7, 20),
        sphere(1.1, 24).translate(0.0, yt, h + 1.4),
        stool(cfg, 0.0, -1.0, ZF, 4.4),
        stool(cfg, 0.0, 9.4, ZF, 4.4),
    ];
    for a in [-64.0, -32.0, 0.0, 32.0, 64.0] {
        parts.push(bx(-0.5, 0.5, -2.6, -1.3, h - 0.2, h + cfg.pick(0.35, 0.45)).rotate(0.0, 0.0, a).translate(0.0, yt, 0.0));
    }
    // bunk over drawers across the end
    let (x, y0, y1) = (W - T + 0.1, 12.6, Y1 - T + 0.1);
    let g = cfg.pick(0.2, 0.3);
    let drawer = |x0: f64, x1: f64| {
        let (a, b) = (ZF + 0.9, ZF + 6.0);
        &bx(x0, x1, y0 - 1.0, y0 + 0.35, a, b) - &bx(x0 + 2.0 * g, x1 - 2.0 * g, y0 - 2.0, y0 + 1.0, a + 2.0 * g, b - 2.0 * g)
    };
    parts.push(diff(&bx(-x, x, y0, y1, ZF - 0.3, ZF + 7.4), &[drawer(-5.4, -0.5), drawer(0.5, 5.4)]));
    parts.extend([-2.95, 2.95].map(|q| sphere(0.55, 12).translate(q, y0, ZF + 3.5)));
    let quilt = hull(&[bx(-x, 2.6, y0 + 0.3, y1, ZF + 7.2, ZF + 8.2), bx(-x, 2.2, y0 + 0.8, y1, ZF + 8.2, ZF + 8.8)]);
    let seams = [-4.4, -2.6, -0.8, 1.0].map(|q| bx(q - g, q + g, y0 - 1.0, y1, ZF + 8.5, ZF + 10.0));
    parts.push(diff(&quilt, &seams));
    parts.push(sphere(1.0, 20).scale(1.7, 2.2, 1.1).translate(4.2, 15.2, ZF + 8.0));
    parts.push(bx(2.0, x, y0 + 0.5, y1, ZF + 7.2, ZF + 7.9));
    // shelf with jars over it
    let zs = 27.0;
    parts.push(shelf(-5.2, 5.2, Y1 - T, zs, 2.6, 1.0));
    for (x, r, h) in [(-3.8, 0.9, 2.6), (-1.4, 1.1, 3.4), (1.2, 0.9, 2.2), (3.7, 1.05, 3.0)] {
        parts.push(houses_jar(cfg, x, Y1 - T - 1.3, zs + 0.9, r, h));
    }
    union(&parts)
}

/// Steps let down on two chains, and the lantern beside the door.
fn steps(cfg: &Cfg) -> Manifold {
    let foot = Y0 - 7.4;
    let r = cfg.pick(0.5, 0.65);
    let mut parts = vec![stair(-4.0, 4.0, [foot, ZG], [Y0 + 0.3, ZF], 4), cyl_x(Y0 - 0.6, ZF - 1.0, 0.8, -4.9, 4.9, 14)];
    for s in [-1.0, 1.0] {
        // cheek of the stair, chain with its ring
        let cheek = [[Y0 + 0.2, ZF - 0.2], [Y0 - 0.8, ZF], [foot, ZG + 1.6], [foot, ZG - 0.4], [Y0 + 0.2, ZG - 0.4]];
        parts.push(prism(&cheek, s * 4.4 - 0.6, s * 4.4 + 0.6));
        parts.push(rod(v(s * 5.4, Y0 + 0.2, 19.6), v(s * 4.6, Y0 - 5.6, ZG + 2.8), r, 12));
        parts.push(sphere(0.95, 14).translate(s * 5.4, Y0 - 0.1, 19.6));
    }
    let (x, z, b) = (7.0, 31.4, cfg.pick(0.6, 0.75));
    parts.push(rod(v(x, Y0 + 0.4, z), v(x, Y0 - 4.6, z), b, 14));
    parts.push(rod(v(x, Y0 + 0.4, z - 3.8), v(x, Y0 - 3.0, z), b, 14));
    parts.push(hung_lantern(cfg, v(x, Y0 - 4.0, z - 0.4)));
    union(&parts)
}

/// Tethering post; whatever was tied to it has gone.
fn tether(cfg: &Cfg) -> Manifold {
    let (x, y, r) = (7.6, -20.6, cfg.pick(0.5, 0.65));
    let coil = torus(2.0, r, 8, 28).translate(x - 0.4, y + 0.6, ZG);
    let turn = torus(1.0, r, 8, 20).translate(x, y, ZG + 9.0);
    union(&[
        cone(x, y, ZG - 0.8, 1.2, 0.95, 13.0, 16),
        sphere(1.15, 16).translate(x, y, ZG + 12.2),
        rod(v(x - 2.8, y, ZG + 10.6), v(x + 2.8, y, ZG + 10.6), r + 0.1, 12),
        turn,
        coil,
        rope(&[v(x - 1.0, y, ZG + 9.0), v(x - 1.7, y - 0.3, ZG + 6.0), v(x - 1.6, y - 0.6, ZG + 2.6), v(x - 2.2, y - 0.3, ZG)], r),
    ])
}

/// Bow roof of boards with hoops, a patch and a stovepipe; two rails inside the walls hold it.
fn roof(cfg: &Cfg) -> Manifold {
    let ro = RA + TR;
    let (ya, yb) = (Y0 - 1.4, Y1 + 1.4);
    let arch = |r: f64, y0: f64, y1: f64| relief(&section(cfg, r, ZE), -y0, y1);
    let mut parts = vec![arch(ro, ya, yb)];
    parts.extend([ya, 0.8, 12.0, yb - 1.4].map(|y| arch(ro + 0.6, y, y + 1.4)));
    let seam = cfg.pick(0.28, 0.4);
    let cuts: Vec<Manifold> = (1..8).map(|k| (PI * k as f64 / 8.0).sin_cos()).map(|(s, c)| cyl_y(ro * c, ZC + ro * s, seam, ya - 1.0, yb + 1.0, 8)).collect();
    let mut shell = vec![diff(&union(&parts), &cuts)];
    // patch with its nails
    let mut patch = vec![bx(-2.4, 2.4, 4.0, 9.6, ro - 1.0, ro + 0.6)];
    if !cfg.fdm {
        for x in [-1.8, 1.8] {
            patch.extend([4.6, 9.0].map(|y| cyl(x, y, ro, 0.4, 0.9, 8)));
        }
    }
    shell.push(union(&patch).rotate(0.0, -34.0, 0.0).translate(0.0, 0.0, ZC));
    // stovepipe over the bunk, bent, with its hat
    let (x, y) = (4.4, 15.6);
    shell.push(rod(v(x, y, ZC + 8.0), v(x, y, ZC + 13.4), 1.1, 16));
    shell.push(rod(v(x, y, ZC + 13.4), v(x + 0.9, y - 0.4, ZC + 16.6), 1.1, 16));
    shell.push(sphere(1.1, 16).translate(x, y, ZC + 13.4));
    shell.push(cone(x + 0.9, y - 0.4, ZC + 16.0, 2.0, 0.5, 1.8, 20));
    shell.push(crow(cfg, 0.0, -3.4, ZC + ro - 0.1, 200.0));
    // clear of the walls by CLEAR; rooted in the roof
    let (a, b) = (W - T - CLEAR - 1.6, W - T - CLEAR);
    let rails: Vec<Manifold> = [-1.0, 1.0]
        .map(|s: f64| bx((s * a).min(s * b), (s * a).max(s * b), Y0 + T + CLEAR, Y1 - T - CLEAR, ZE + 2.6, ZC + RA))
        .iter()
        .map(|m| m ^ &arch(RA + 0.8, Y0, Y1))
        .collect();
    let hollow = relief(&section(cfg, RA, ZE - 1.0), 40.0, 40.0);
    union(&[vec![diff(&union(&shell), &[hollow])], rails].concat())
}
