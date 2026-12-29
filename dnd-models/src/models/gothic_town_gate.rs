//! Haunted Gothic Town (#141), batch 6: Iron Town Gate (#156), 3x1. Two stone piers with gargoyles, an iron double gate that
//! stands ajar under a wrought arch, a toll booth in the left pier with a counter to the road and a door on the town side.
//! A stub of wall at each end takes a dog-bone clip in its top, 16 mm up.
//!
//! Units mm, Z up, front = -Y. Prints: base, cap (lifts off the booth), clip.
use crate::geom::{V3, v};
use crate::kits::capital::{FACES, chest, dogbone, shelf, stool, walk_socket};
use crate::kits::eth_house::string_course;
use crate::kits::gothic::{
    Wear, ZF, ZG, cobweb, dead_ivy, doorway, floor_lip, gate, stone, stone_skin, storey, wet_plate, window,
};
use crate::kits::gothic_trades::{inner, spouting_gargoyle, vane_raven};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, rod, sphere, torus, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Piers [x0, x1, y0, y1]: the booth, the solid one; their head.
const BOOTH: [f64; 4] = [-31.4, -11.5, -10.5, 10.5];
const PIER: [f64; 4] = [15.5, 31.4, -10.5, 10.5];
const ZP: f64 = 44.0;
/// End of the stubs of wall, top of them.
const XE: f64 = 37.95;
const ZS: f64 = 16.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(156);
    let rng = &mut rng;
    let mut base = vec![
        wet_plate(cfg, 1.5 * G, G / 2.0, rng, &[BOOTH, PIER, [-38.1, -31.4, -4.0, 4.0], [31.4, 38.1, -4.0, 4.0]], &[[5.6, -7.6, 2.6]], 10),
        booth(cfg, rng),
        pier(cfg, rng),
        crown(cfg, PIER, 9.0),
        leaves(cfg),
        overthrow(cfg),
    ];
    base.extend([-1.0, 1.0].map(|s| stub(cfg, s)));
    // nothing stands over the edge of the squares
    let base = &union(&base) ^ &bx(-1.5 * G, 1.5 * G, -G / 2.0, G / 2.0, -1.0, 100.0);
    let cap = &crown(cfg, BOOTH, -9.0) + &floor_lip(BOOTH, ZP, &[]);
    filled(vec![("base", base), ("cap", cap), ("clip", dogbone(cfg, 2.0, -8.6, ZG + 0.6))])
}

fn booth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // the watch window has no bars: the toll is paid through it
    let hatch = doorway(0.0, 14.0, 7.4, 14.0);
    let spy = window(-5.6, 18.0, 3.6, 10.0);
    let ops = [("front", vec![hatch]), ("right", vec![spy]), ("back", vec![doorway(0.0, ZF, 9.0, 30.0)]), ("left", vec![window(0.0, 21.0, 4.4, 11.0)])];
    let wear = [("front", vec![Wear::Crack(vec![[6.0, 43.0], [4.8, 38.0], [6.6, 33.0]])]), ("left", vec![Wear::Crack(vec![[-6.0, 42.0], [-7.2, 34.0], [-5.6, 27.0]])])];
    let shell = storey(cfg, BOOTH, [1.4, ZP, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, ZP), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, BOOTH[0], BOOTH[1], BOOTH[2], BOOTH[3]);
    // counter on two corbels, outside and inside the wall
    let counter = union(&[
        bx(-4.9, 4.9, -2.0, 4.6, 12.8, 14.0),
        hull(&[bx(-3.4, -2.0, -1.8, 0.3, 12.7, 12.8), bx(-3.4, -2.0, 0.0, 0.3, 10.4, 10.5)]),
        hull(&[bx(2.0, 3.4, -1.8, 0.3, 12.7, 12.8), bx(2.0, 3.4, 0.0, 0.3, 10.4, 10.5)]),
        // coins and the toll bowl
        &cyl(1.8, 0.8, 13.9, 1.3, 1.3, 20) - &cyl(1.8, 0.8, 14.6, 0.8, 2.0, 20),
        cyl(-1.6, -0.6, 13.9, 0.75, 0.9, 14),
        cyl(-2.8, 0.6, 13.9, 0.75, 0.6, 14),
    ]);
    // ledger, jug and lamp on a shelf
    let wall = union(&[
        shelf(-1.0, 7.0, 0.0, ZF + 13.0, 2.8, 1.0),
        bx(0.0, 2.2, -2.4, 0.2, ZF + 13.9, ZF + 17.0),
        bx(2.6, 3.6, -2.4, 0.2, ZF + 13.9, ZF + 16.4),
        cyl(5.4, -1.4, ZF + 13.9, 1.1, 2.6, 18),
        cone(5.4, -1.4, ZF + 16.4, 1.1, 0.6, 0.8, 18),
    ]);
    let xc = (BOOTH[0] + BOOTH[1]) / 2.0;
    union(&[
        diff(&shell, &flag_joints(cfg, BOOTH[0] + 2.4, BOOTH[1] - 2.4, -8.1, 8.1, ZF, rng, 5.4, &[])),
        on(counter, "front"),
        on(dead_ivy(cfg, &[[6.4, 2.0], [7.6, 9.0], [6.2, 17.0], [7.8, 25.0], [6.6, 34.0]], rng), "front"),
        inner(&wall, "left", BOOTH),
        stool(cfg, xc + 1.0, -2.6, ZF, 5.0),
        chest(cfg, BOOTH[1] - 6.6, BOOTH[1] - 2.3, 2.0, 7.8, ZF, 3.8),
        cobweb(
            cfg,
            v(BOOTH[1] - 4.0, -6.4, ZF + 26.0),
            &[v(BOOTH[1] - 2.2, -2.6, ZF + 28.0), v(BOOTH[1] - 2.2, -4.0, ZF + 21.0), v(BOOTH[1] - 5.6, -8.3, ZF + 20.0), v(BOOTH[1] - 7.8, -8.3, ZF + 28.0)],
        ),
        // step at the door
        bx(xc - 6.0, xc + 6.0, 10.3, 12.4, 1.2, ZG + 0.5),
    ])
}

/// Solid pier: a niche with a candle lantern to the road, a board with the tolls to the town.
fn pier(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = PIER;
    let on = |m: &Manifold, face: &str| face_xf(m, face, x0, x1, y0, y1);
    let mut parts = vec![bx(x0, x1, y0, y1, 1.4, ZP + 0.5)];
    for (k, face) in FACES.into_iter().enumerate() {
        let l = if k % 2 == 0 { x1 - x0 } else { y1 - y0 };
        parts.push(on(&stone(cfg, l, 1.5, ZP, rng, (k % 2) as i64), face));
    }
    let niche = pointed_shape(cfg, 0.0, 14.0, 7.0, 15.0, -3.0, 4.6, 0.0, None);
    let ring = &pointed_shape(cfg, 0.0, 14.0, 7.0, 15.0, -0.8, 0.3, 1.6, None) - &niche;
    let sill = bx(-5.6, 5.6, -1.6, 0.4, 12.6, 14.0);
    // lantern: foot, four bars round a candle, hood
    let b = cfg.pick(0.45, 0.55);
    let mut lamp = vec![cyl(0.0, 0.0, 13.8, 2.0, 1.0, 20), cyl(0.0, 0.0, 14.0, 0.8, 3.6, 14), cone(0.0, 0.0, 17.5, 0.8, 0.3, 1.4, 12), cone(0.0, 0.0, 20.4, 2.2, 0.6, 2.0, 20), torus(0.7, b, 8, 16).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 22.9)];
    lamp.extend([45.0_f64, 135.0, 225.0, 315.0].map(|a| cyl(1.5 * a.to_radians().cos(), 1.5 * a.to_radians().sin(), 14.0, b, 6.6, 10)));
    // notice board: a frame, two sheets, lines of writing
    let g = cfg.pick(0.2, 0.3);
    let line = |x0: f64, x1: f64, z: f64| bx(x0, x1, -2.0, -1.1, z - g, z + g);
    let board = diff(
        &union(&[
            &bx(-5.4, 5.4, -1.5, 0.3, 18.0, 30.0) - &bx(-4.4, 4.4, -3.0, -0.9, 19.0, 29.0),
            bx(-3.8, -0.4, -1.4, 0.0, 20.0, 28.0),
            bx(0.4, 3.8, -1.4, 0.0, 22.0, 28.0),
            hull(&[bx(-6.2, 6.2, -2.4, 0.3, 30.0, 30.9), bx(-6.2, 6.2, 0.0, 0.3, 32.4, 32.8)]),
        ]),
        &[26.4, 24.8, 23.2].iter().flat_map(|&z| [line(-3.2, -1.0, z), line(1.0, 3.2, z)]).collect::<Vec<_>>(),
    );
    let ivy = dead_ivy(cfg, &[[-6.0, 2.0], [-4.6, 10.0], [-6.4, 18.0], [-4.8, 26.0], [-6.0, 36.0]], rng);
    union(&[
        diff(&union(&parts), &[on(&niche, "front")]),
        on(&union(&[ring, sill, union(&lamp).translate(0.0, 2.0, 0.0)]), "front"),
        on(&board, "back"),
        on(&ivy, "right"),
    ])
}

/// Coping over a pier with the gargoyle on its block, turned by `turn` degrees.
fn crown(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], turn: f64) -> Manifold {
    let rect = |g: f64, za: f64, zb: f64| bx(x0 - g, x1 + g, y0 - g, y1 + g, za, zb);
    let (xc, yc) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let block = |g: f64, za: f64, zb: f64| bx(xc - 6.4 - g, xc + 6.4 + g, yc - 7.0 - g, yc + 7.0 + g, za, zb);
    let low = [
        hull(&[rect(0.0, ZP, ZP + 0.01), rect(1.3, ZP + 1.3, ZP + 2.4)]),
        hull(&[rect(1.3, ZP + 2.3, ZP + 2.4), block(0.6, ZP + 4.2, ZP + 4.3)]),
        block(0.0, ZP + 4.0, ZP + 6.0),
    ];
    // it leans over the block toward the road
    let beast = spouting_gargoyle(cfg, 1.0).rotate(0.0, 0.0, turn).translate(xc, yc - 0.4, ZP + 5.9);
    &union(&low) + &beast
}

/// Stub of wall at the end s (-1 or 1) with the socket for a clip in its top.
fn stub(cfg: &Cfg, s: f64) -> Manifold {
    let g = cfg.pick(0.2, 0.3);
    let (a, b) = (s * 31.2, s * XE);
    let (x0, x1) = (a.min(b), a.max(b));
    let mut m = vec![bx(x0, x1, -4.0, 4.0, 1.4, ZS)];
    m.push(&string_course([x0 - 4.0, x1 + 4.0, -4.0, 4.0], ZS - 1.6, 0.9, 1.2) ^ &bx(x0, x1, -6.0, 6.0, 0.0, ZS));
    let mut cuts = vec![walk_socket(cfg, b, s, 0.0, ZS)];
    let core = bx(-50.0, 50.0, -3.65, 3.65, 0.0, 60.0);
    for (k, z) in [5.0, 8.6, 12.0].into_iter().enumerate() {
        cuts.push(&bx(x0 - 1.0, x1 + 1.0, -5.0, 5.0, z - g, z + g) - &core);
        let x = (x0 + x1) / 2.0 + if k % 2 == 0 { 1.4 } else { -1.4 };
        cuts.push(&bx(x - g, x + g, -5.0, 5.0, z - 3.5, z) - &core);
    }
    diff(&union(&m), &cuts)
}

/// Both leaves on their pintles, open toward the town by a third and by two thirds of a right angle; a chain hangs loose.
fn leaves(cfg: &Cfg) -> Manifold {
    let (w, h) = (13.2, 29.0);
    let leaf = gate(cfg, w, ZG, h);
    // strap hinges run from the pier over the stile
    let t = cfg.pick(0.65, 0.8);
    let hinges = |x: f64, s: f64| [6.0, 26.0].map(|z| union(&[cyl(x, 0.0, ZG + z - 1.4, 1.25, 2.8, 16), bx(x.min(x - s * 2.2), x.max(x - s * 2.2), -1.1, 1.1, ZG + z - 0.9, ZG + z + 0.9)]));
    let (xl, xr) = (BOOTH[1] - 0.3, PIER[0] + 0.3);
    let mut parts = vec![leaf.rotate(0.0, 0.0, 32.0).translate(xl, 0.0, 0.0), leaf.mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, -60.0).translate(xr, 0.0, 0.0)];
    parts.extend(hinges(xl, 1.0));
    parts.extend(hinges(xr, -1.0));
    // chain round the free stile of the left leaf
    let q = f64::to_radians(32.0);
    let e = v(xl + (w - 0.7) * q.cos(), (w - 0.7) * q.sin(), ZG + 15.0);
    parts.push(torus(1.35, t, 10, 24).translate(e[0], e[1], e[2]));
    parts.push(chain(&[e + v(0.9, -1.0, 0.0), e + v(1.1, -1.4, -3.0), e + v(1.0, -1.2, -6.0)], &[t, t + 0.15, t], 10));
    union(&parts)
}

/// Wrought arch between the piers: two bows with rings between them, spear heads, a raven on the crown.
fn overthrow(cfg: &Cfg) -> Manifold {
    let (xa, xb) = (BOOTH[1] - 0.4, PIER[0] + 0.4);
    let t = cfg.pick(0.7, 0.85);
    let bow = |f: f64, z0: f64, rise: f64| v(xa + (xb - xa) * f, 0.0, z0 + rise * (PI * f).sin());
    let line = |z0: f64, rise: f64| chain(&(0..=18).map(|k| bow(k as f64 / 18.0, z0, rise)).collect::<Vec<V3>>(), &[t], 10);
    let (low, high) = ((35.4, 4.0), (37.6, 7.4));
    let mut parts = vec![line(low.0, low.1), line(high.0, high.1)];
    for k in 1..8 {
        let f = k as f64 / 8.0;
        let (a, b) = (bow(f, low.0, low.1), bow(f, high.0, high.1));
        parts.push(rod(a, b, cfg.pick(0.5, 0.65), 10));
        if k != 4 {
            let r = cfg.choose([0.45, 0.85], [0.6, 0.9]);
            parts.push(chain(&[b, b + v(0.0, 0.0, 1.6), b + v(0.0, 0.0, 2.6)], &[r[0], r[1], r[0]], 10));
        }
    }
    // disc with a crescent on the middle bar
    let (a, b) = (bow(0.5, low.0, low.1), bow(0.5, high.0, high.1));
    let m = a.lerp(b, 0.5);
    let moon = &cyl_y(m[0], m[2], 2.0, -1.1, 1.1, 28) - &cyl_y(m[0] + 0.9, m[2] + 0.4, 1.5, -2.0, -0.4, 24);
    parts.extend([moon, cyl_x(0.0, high.0 + 0.2, 1.1, xa - 0.6, xa + 1.2, 16), cyl_x(0.0, high.0 + 0.2, 1.1, xb - 1.2, xb + 0.6, 16)]);
    parts.push(sphere(1.1, 16).translate(b[0], b[1], b[2] + 0.4));
    parts.push(vane_raven(cfg).rotate(0.0, 0.0, 25.0).translate(b[0], b[1], b[2] + 1.6));
    union(&parts)
}
