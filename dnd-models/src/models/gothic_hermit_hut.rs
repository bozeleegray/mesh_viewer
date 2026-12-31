//! Haunted Gothic Town (#141), batch 7: Fortune Teller's Wagon (#159), 2x1. A tall bow-roofed wagon on spoked wheels with an
//! eye and a moon on its sides, a door 30 mm high, steps let down on chains and a lantern. Inside are a card table with
//! a crystal ball between two stools, a bunk and a shelf. A campfire burns before the steps, a rope lies by the empty
//! tethering post. The roof lifts off.
//!
//! Detail pass (#2794): the donkey that was tied to the post sits on the seer's stool and tells fortunes itself. It leans out of
//! the door in her headscarf, hoop earrings and shawl, has laid a hoof on the palm of a goblin and eats the card he drew. The
//! goblin, aghast, holds the fee ready: a carrot. The seer sleeps in her bunk, a mask with a third eye over the other two.
//!
//! Units mm, Z up, front = -Y. Modeled with the wagon along Y and its door at -Y, then turned: local (x, y) is (y, -x).
//! Prints: base, roof.
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::capital::{houses_jar, relief, shelf, stool};
use crate::kits::folk::{Gown, Local, grip, hoop, kerchief_head, two_bone};
use crate::kits::goblin::{self, Mood};
use crate::kits::gothic::{ZG, shutter, stair, window};
use crate::kits::gothic_outskirts::{earth, eye_sign, hung_lantern, leaves};
use crate::kits::mountain::face_xf;
use crate::kits::person::open_hand;
use crate::kits::place::Disc;
use crate::kits::ruin_props::{arch_poly, campfire};
use crate::kits::steppe_camp::wheel;
use crate::kits::underdark::filled;
use crate::kits::village::{
    CLEAR, G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, prism, rod, rope, solid, sphere, torus, union,
};
use crate::kits::village_props::crow;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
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
        // these draw no random numbers, so everything else stays as it was
        sculpted(cfg, &donkey(cfg)),
        sculpted(cfg, &customer(cfg)),
        sculpted(cfg, &seer(cfg)),
        dropped_cards(cfg),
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

/// Tethering post; the donkey that was tied to it has gone inside.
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

// ---------------------------------------------------------------- the donkey, its customer and the seer

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The hoof that the donkey has laid on the goblin's palm: fetlock and middle of the sole.
const READING: [V3; 2] = [v(3.2, -13.0, 15.4), v(3.5, -13.9, 13.4)];

/// The donkey's head: over the steps, bent down and turned a little to the goblin.
fn donkey_head() -> Local {
    Local::new(v(0.0, -8.3, 30.4), rot(0.0, 0.0, 16.0) * rot(25.0, 0.0, 0.0), 0.9)
}

/// Leg from a to the fetlock b over a joint, and its hoof with the sole at c.
fn leg(cfg: &Cfg, [a, joint, b, c]: [V3; 4], [ra, rj, rb]: [f64; 3]) -> Vec<Op> {
    let d = (c - b).unit();
    vec![
        add(Cone(a, joint, ra, rj), 0.5),
        add(Sphere(joint, rj * 1.08), 0.2),
        add(Cone(joint, b, rj, rb), 0.2),
        add(hoop(b + d * 0.35, d, rb, cfg.pick(0.3, 0.42)), 0.12),
        add(Disc::new(b + d * 0.3, c, 0.85, 1.15), 0.06),
    ]
}

/// It sits on the front stool like a person, hind hooves on the sill.
fn donkey(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(v(0.0, -0.8, 16.7), v(3.2, 2.7, 3.1), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, -2.9, 19.6), v(3.1, 2.8, 3.4), M3::ID), 0.8),
        add(Ellipsoid(v(0.0, -4.9, 22.8), v(3.0, 2.7, 3.2), M3::ID), 0.8),
        add(Cone(v(0.0, -5.6, 24.2), v(0.0, -8.0, 29.4), 2.1, 1.55), 0.8),
        // tail down beside the stool, with its tuft on the floor
        add(Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0).tube(&[[1.6, 0.6, 15.6], [2.7, 1.2, 13.0], [2.9, 0.9, 10.6]], &[0.6, 0.5, 0.55]), 0.2),
        add(Ellipsoid(v(2.9, 0.9, 10.6), v(0.8, 0.8, 1.5), M3::ID), 0.2),
    ];
    for s in [-1.0, 1.0] {
        // hind leg over the edge of the stool
        let way = [v(2.0 * s, -2.0, 16.4), v(2.7 * s, -6.2, 16.7), v(2.7 * s, -6.8, 11.4), v(2.7 * s, -6.9, ZF - 0.15)];
        o.extend(leg(cfg, way, [1.7, 1.15, 0.8]));
    }
    // right foreleg: the hoof on its own knee
    let (a, b, c) = (v(-2.3, -6.0, 21.6), v(-2.6, -7.5, 19.0), v(-2.6, -6.9, 17.5));
    let (joint, b) = two_bone(a, b, 3.6, 3.4, v(-0.2, -1.0, 0.2));
    o.extend(leg(cfg, [a, joint, b, c], [1.3, 0.95, 0.75]));
    // left foreleg: the hoof on the goblin's palm
    let a = v(2.3, -6.2, 21.8);
    let (joint, b) = two_bone(a, READING[0], 5.1, 4.8, v(0.0, -1.0, 1.0));
    o.extend(leg(cfg, [a, joint, b, READING[1]], [1.35, 0.95, 0.75]));

    // brush mane between shawl and scarf
    for t in linspace(0.2, 0.7, 5) {
        let c = v(0.0, -5.6, 24.2).lerp(v(0.0, -8.0, 29.4), t) + v(0.0, 0.91, 0.41) * (2.0 - 0.5 * t);
        o.push(add(Cone(c - v(0.0, 0.4, 0.1), c + v(0.0, 0.5, 0.75), 0.55, cfg.r_feature(0.4)), 0.12));
    }
    o.extend(shawl(cfg));
    o.extend(donkey_face(cfg));
    o
}

/// Shawl round the shoulders, knotted on the chest, with a fringe.
fn shawl(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0);
    let mut o = vec![add(k.ell([0.0, -4.75, 23.2], [3.35, 3.05, 2.7]), 0.15)];
    let strand = cfg.r_feature(0.32);
    for s in [-1.0, 1.0] {
        let hem = [[0.0, -1.75, 22.2], [2.2 * s, -2.3, 21.9], [3.25 * s, -4.4, 21.5], [2.6 * s, -6.9, 21.3], [0.9 * s, -7.8, 21.6], [0.0, -7.95, 22.2]];
        o.push(add(k.tube(&hem, &[cfg.pick(0.4, 0.5)]), 0.12));
        // fringe, rooted in the body behind it
        let threads = cfg.choose(
            vec![[1.4, -2.0, 21.9], [2.6, -2.8, 21.8], [3.15, -3.9, 21.6], [3.2, -5.0, 21.4], [1.75, -7.4, 21.4], [0.9, -7.75, 21.6]],
            vec![[2.6, -2.8, 21.8], [3.2, -4.6, 21.5], [1.4, -7.5, 21.5]],
        );
        for [x, y, z] in threads {
            o.push(add(k.cone([x * s, y, z], [x * s * 0.98, y, z - 1.5], strand, strand), 0.08));
        }
        // ends of the knot
        o.push(add(k.cone([0.0, -8.1, 22.2], [0.75 * s, -8.2, 20.7], 0.45, 0.55), 0.1));
    }
    o.push(add(k.sphere([0.0, -8.15, 22.3], 0.72), 0.08));
    o
}

fn donkey_face(cfg: &Cfg) -> Vec<Op> {
    let k = donkey_head();
    let mut o = vec![
        add(k.ell([0.0, -1.05, 0.0], [1.55, 1.75, 1.5]), 0.6),
        add(k.ell([0.0, -2.6, -0.9], [1.5, 1.7, 1.7]), 0.6), // jowl
        add(k.cone([0.0, -1.8, 0.6], [0.0, -7.2, 0.15], 1.15, 0.92), 0.5),
        add(k.cone([0.0, -3.1, -1.2], [0.0, -7.5, -0.75], 0.9, 0.7), 0.5),
        add(k.ell([0.0, -7.9, -0.1], [1.15, 1.05, 1.0]), 0.35),
        add(k.ell([0.0, -8.0, -1.3], [0.8, 0.8, 0.5]), 0.2), // lower lip
        sub(k.vine(&[[-1.0, -7.0, -0.95], [0.0, -9.0, -0.9], [1.0, -7.0, -0.95]], &[cfg.pick(0.15, 0.22); 3]), 0.05),
    ];
    // the headscarf over the crown, its rolled edge down to the knot under the jaw
    let edge = cfg.pick(0.4, 0.52);
    o.push(add(k.ell([0.0, -0.45, 0.2], [1.85, 1.6, 1.85]), 0.12));
    for s in [-1.0, 1.0] {
        let line = [[0.0, -1.75, 1.75], [0.95 * s, -1.65, 1.4], [1.55 * s, -1.55, 0.3], [1.6 * s, -1.6, -1.0], [0.8 * s, -1.7, -2.3], [0.0, -1.8, -2.6]];
        o.push(add(k.tube(&line, &[edge]), 0.1));
        o.push(add(k.cone([0.0, -1.9, -2.7], [0.8 * s, -1.9, -4.0], 0.42, 0.55), 0.1));
        // nostril; eye half shut under a heavy lid
        o.push(sub(k.ell_r([0.66 * s, -8.55, 0.2], [0.26, 0.42, 0.34], rot(0.0, 0.0, 35.0 * s)), 0.08));
        o.push(add(k.sphere([1.0 * s, -2.75, 0.62], 0.55), 0.05));
        o.push(add(k.ell([1.05 * s, -2.75, 0.98], [0.6, 0.75, 0.36]), 0.06));
        if !cfg.fdm {
            o.push(sub(k.sphere([1.55 * s, -2.95, 0.5], 0.17), 0.02));
        }
        // ear through the scarf, held out to the side
        let d = k.dir(0.55 * s, 0.35, 1.0);
        let open = k.dir(0.3 * s, -1.0, 0.0).perp(d);
        let m = M3([open.cross(d), open, d]);
        let a = k.p(0.8 * s, -0.2, 1.1);
        o.push(add(Cone(a - d * 0.4, a + d * 1.0, 0.62, 0.62), 0.12));
        o.push(add(Ellipsoid(a + d * 2.2, v(0.95, 0.58, 2.4), m), 0.12));
        o.push(sub(Ellipsoid(a + d * 2.4 + open * 0.58, v(0.5, 0.34, 1.6), m), 0.06));
        // hoop earring through its outer edge
        let (r, t) = (0.95, cfg.pick(0.32, 0.48));
        let hole = a + d * 1.7 + k.dir(s, 0.0, 0.0).perp(d) * 0.8;
        o.push(add(hoop(hole - UP * (r - 0.15), k.dir(0.0, 1.0, 0.0), r, t), 0.03));
    }
    o.push(add(k.sphere([0.0, -1.85, -2.7], 0.6), 0.06));
    // coins along the edge over the forehead
    for x in cfg.choose(vec![-1.0, -0.5, 0.0, 0.5, 1.0], vec![-0.8, 0.0, 0.8]) {
        let z = 1.72 - 0.38 * f64::powi(x, 2);
        o.push(add(k.ell([x, -2.1, z - 0.1], [cfg.pick(0.31, 0.42), 0.3, cfg.pick(0.36, 0.45)]), 0.02));
    }
    // the card between its lips; one corner is already eaten
    let q = Local::new(k.p(0.15, -9.5, -0.95), k.r * rot(6.0, 0.0, 8.0), 1.0);
    let t = cfg.pick(0.32, 0.5);
    o.push(add(q.cuboid([0.0, 0.0, 0.0], [1.15, 1.75, t], 0.08), 0.04));
    for (x, y) in [(-1.15, -1.75), (-0.35, -2.0), (-1.4, -0.95)] {
        o.push(sub(q.cone([x, y, -1.5], [x, y, 1.5], 0.5, 0.5), 0.02));
    }
    if !cfg.fdm {
        // the sun on it
        o.push(sub(q.sphere([0.3, -0.5, t + 0.3], 0.45), 0.02));
    }
    o
}

/// The goblin stands beside the steps and faces them.
fn customer_frame() -> Local {
    Local::new(v(9.6, -13.1, ZG - 0.1), rot(0.0, 0.0, -90.0), 1.0)
}

fn customer(cfg: &Cfg) -> Vec<Op> {
    let k = customer_frame();
    let deep = cfg.pick(0.12, 0.0);
    let tunic = Gown {
        rows: vec![
            [2.5, 2.1, 1.85, 0.0, 0.1],
            [4.4, 1.8, 1.65, 0.0, 0.05],
            [6.2, 1.7, 1.6, 0.0, -0.05],
            [8.0, 1.8, 1.35, 0.0, 0.0],
            [9.2, 1.05, 0.9, 0.0, -0.05],
        ],
        folds: move |a: f64, z: f64| deep * (7.0 * a).cos() * ((4.6 - z) / 2.0).clamp(0.0, 1.0),
        frame: k,
    };
    let belt = tunic.band(0.0, 360.0, 5.0, 0.05, cfg.pick(0.34, 0.5));
    let mut o = vec![
        add(tunic, 0.0),
        add(belt, 0.05),
        add(k.cuboid([0.0, -1.85, 5.0], [0.6, 0.3, 0.55], 0.12), 0.03), // buckle
        add(k.cone([0.0, 0.0, 8.6], [0.0, -0.25, 10.4], 0.85, 0.8), 0.2),
    ];
    let toe = cfg.r_feature(0.38);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.85 * s, 0.05, 3.2], [1.0 * s, 0.1, 0.7], 0.78, 0.62), 0.12));
        o.push(add(k.ell([1.05 * s, -0.55, 0.3], [0.8, 1.45, 0.9]), 0.2));
        for d in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.42, 0.42]) {
            o.push(add(k.cone([1.05 * s + d, -1.5, 0.25], [1.1 * s + 1.35 * d, -2.5, 0.05], 0.48, toe), 0.08));
        }
    }

    // left arm: the palm up under the hoof
    let [b, c] = READING;
    let down = (c - b).unit();
    let palm = c + down * 0.2;
    let fwd = v(-1.0, 0.1, 0.1).perp(down);
    let shoulder = k.p(1.6, 0.0, 8.4);
    let (elbow, wrist) = two_bone(shoulder, palm - fwd * 1.1, 3.3, 3.1, v(0.0, -0.4, -1.0));
    o.extend([add(Sphere(shoulder, 0.95), 0.25), add(Cone(shoulder, elbow, 0.92, 0.85), 0.2), add(Cone(elbow, wrist, 0.6, 0.5), 0.1)]);
    o.push(add(Cone(wrist, palm, 0.5, 0.45), 0.15));
    o.extend(open_hand(cfg, palm, fwd, down * -1.0, 1.0, 0.25, 0.5, true));

    // right arm: the carrot against his chest, the hand and the leaves clear of the chain of the steps
    let c = k.p(-0.2, -2.3, 6.0);
    let axis = k.dir(-0.15, -0.5, 1.0);
    let out = k.dir(-1.0, -0.2, 0.0).perp(axis);
    o.push(add(Cone(c - axis * 2.3, c + axis * 1.5, cfg.r_feature(0.32), 0.85), 0.0));
    let leaf = cfg.r_feature(0.36);
    for (x, y) in [(-0.45, 0.0), (0.4, 0.25), (0.1, -0.45)] {
        o.push(add(Cone(c + axis * 1.6, c + axis * 3.4 + k.dir(1.0, 0.0, 0.0) * (1.6 * x) + k.dir(0.0, 1.0, 0.0) * (1.6 * y), leaf, leaf + 0.14), 0.08));
    }
    o.extend(grip(cfg, c, axis, out, 0.58, 0.95, 1.0));
    let shoulder = k.p(-1.6, 0.0, 8.4);
    let (elbow, wrist) = two_bone(shoulder, c + out * 1.1, 2.9, 2.7, k.dir(-1.0, 0.6, -0.6));
    o.extend([add(Sphere(shoulder, 0.95), 0.25), add(Cone(shoulder, elbow, 0.92, 0.85), 0.2), add(Cone(elbow, wrist, 0.6, 0.5), 0.1)]);
    o.push(add(Cone(wrist, c + out * 0.8, 0.5, 0.5), 0.15));

    // it is bad news; he looks up at the donkey
    let head = Local::new(k.p(0.0, -0.3, 11.5), k.r * rot(-24.0, 0.0, 0.0), 0.95);
    o.extend(goblin::head(cfg, &head, Mood::Stare, [4.3, 1.2, -0.3]));
    o
}

/// The seer on her back in the bunk, her head on the pillow, the crown toward +X.
fn seer(cfg: &Cfg) -> Vec<Op> {
    let h = Local::new(v(3.95, 15.2, 20.1), M3([v(0.0, -1.0, 0.0), v(0.0, 0.0, -1.0), v(1.0, 0.0, 0.0)]), 0.8);
    let mut o = kerchief_head(cfg, &h, (0.0, 0.0), [(0.75, 0.2); 2], &[[-0.45, -2.1, -1.36], [0.05, -2.15, -1.32], [0.5, -2.1, -1.36]]);
    // sleeping mask with one more eye on it
    o.push(add(h.cuboid([0.0, -1.85, 0.15], [1.35, 0.55, 0.62], 0.2), 0.05));
    o.push(add(h.ell([0.0, -2.42, 0.15], [0.8, cfg.pick(0.26, 0.4), 0.45]), 0.02));
    o.push(sub(h.sphere([0.0, -2.8, 0.15], cfg.pick(0.27, 0.36)), 0.02));
    for s in [-1.0, 1.0] {
        o.push(add(h.tube(&[[1.2 * s, -1.8, 0.15], [1.85 * s, -0.8, 0.15], [2.0 * s, 0.6, 0.15]], &[cfg.pick(0.32, 0.5)]), 0.05));
    }
    // what the quilt shows of her: shoulders, body, feet; her hands lie on it
    let k = Local::new(v(0.0, 15.2, 0.0), M3::ID, 1.0);
    o.push(add(k.cone([3.2, 0.0, 19.0], [1.2, 0.0, 18.6], 0.9, 1.1), 0.2));
    o.push(add(k.ell([1.1, 0.0, 18.3], [1.4, 2.2, 1.7]), 0.3));
    o.push(add(k.ell([-1.6, 0.0, 18.2], [3.6, 1.9, 1.7]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([-4.8, 0.6 * s, 18.6], [0.75, 0.62, 1.6]), 0.2));
        o.push(add(k.cone([0.9, 1.9 * s, 19.0], [-0.6, 0.6 * s, 19.9], 0.62, 0.5), 0.1));
        o.push(add(k.ell([-0.8, 0.45 * s, 20.0], [0.75, 0.6, 0.42]), 0.08));
    }
    o
}

/// Cards that it has dropped: one on the steps, one on the ground before them.
fn dropped_cards(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(0.35, 0.5);
    let card = |z: f64| bx(-0.8, 0.8, -1.15, 1.15, z - 0.6, z + t);
    let tread = ZG + 2.0 * (ZF - ZG) / 4.0;
    union(&[card(tread).rotate(0.0, 0.0, 62.0).translate(-1.6, -11.5, 0.0), card(ZG + 0.25).rotate(0.0, 0.0, -24.0).translate(-0.6, -16.7, 0.0)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(name: &str, m: &Manifold, fdm: bool) {
        let bodies: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
        assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:.1?}");
    }

    /// The donkey fits through the door and under the roof, its hoof lies on the goblin's palm, and the seer in her bunk.
    #[test]
    fn the_donkey_tells_fortunes() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [donkey, goblin, seer] = [donkey(cfg), customer(cfg), seer(cfg)].map(|o| sculpted(cfg, &o));
            whole("donkey", &donkey, fdm);
            whole("goblin", &goblin, fdm);
            whole("seer", &seer, fdm);

            // on the stool and the sill, and nowhere else in the way
            let (walls, front) = (body(cfg), steps(cfg));
            let above = bx(-HX, HX, -HY, HY, ZF + 0.4, 80.0);
            let hit = &(&donkey ^ &walls) ^ &above;
            assert!(hit.volume() < 1e-6, "in the door frame: {:.2?}, fdm {fdm}", bounds(&hit));
            let hit = &(&donkey ^ &front) ^ &above;
            assert!(hit.volume() < 1e-6, "in chains or lantern: {:.2?}, fdm {fdm}", bounds(&hit));
            assert!((&donkey ^ &walls).volume() > 0.1, "hooves on the sill, fdm {fdm}");
            assert!((&donkey ^ &stool(cfg, 0.0, -1.0, ZF, 4.4)).volume() > 0.1, "on the stool, fdm {fdm}");
            // the roof is free, also while it is lifted
            let lid = roof(cfg);
            for up in [0.0, 2.0, 5.0, 10.0] {
                for (name, m) in [("donkey", &donkey), ("seer", &seer)] {
                    let hit = m ^ &lid.translate(0.0, 0.0, up);
                    assert!(hit.volume() < 1e-6, "{name}, roof {up} mm up: {:.2?}, fdm {fdm}", bounds(&hit));
                }
            }

            let touch = &donkey ^ &goblin;
            assert!(touch.volume() > 0.02 && touch.volume() < 4.0, "hoof on palm {}, fdm {fdm}", touch.volume());
            let e = bounds(&touch);
            assert!(e[0] > 1.8 && e[3] < 5.4 && e[2] > 12.0 && e[5] < 15.0, "only there: {e:.2?}, fdm {fdm}");
            let hit = &goblin ^ &front;
            assert!(hit.volume() < 1e-6, "goblin in the steps: {:.2?}, fdm {fdm}", bounds(&hit));
            assert!((&goblin ^ &union(&[gear(cfg), tether(cfg)])).volume() < 1e-6, "goblin in wheel or post, fdm {fdm}");
            let e = bounds(&goblin);
            assert!(e[3] < HX - 0.1 && e[2] < ZG - 0.5 && e[2] > 0.6, "goblin {e:.2?}, fdm {fdm}");

            assert!((&seer ^ &inside(cfg)).volume() > 5.0, "in the bunk, fdm {fdm}");
            let e = bounds(&seer);
            assert!(e[3] < W && e[4] < Y1 && e[5] < 26.0, "seer {e:.2?}, fdm {fdm}");
        }
    }
}
