//! Boatmen's Inn (#1532), 3x2, built out over the water. A porch of planks on three crib piers runs along the left of the front, with the river
//! under it, and joins the Wharf Segments at its left end. Behind it stands the common room, of logs: bar with bottles and casks, hearth,
//! tables and a stair along the back wall. The clapboarded upper floor lifts off, with a room for one guest, a landing and a dormitory. The sign
//! is a ship's steering paddle, with a tankard on its blade. Pieces: ground, upper, roof.
//!
//! It is a rowdy house. The railing at the end of the porch is broken, and the guest who went through it is upside down in the river. The otters
//! of the wharf have seen it: one drinks to it on the porch, one has drifted over for a closer look.
use crate::geom::v;
use crate::kits::capital::{bed, bench};
use crate::kits::coast::{egg, gull, rowing_boat};
use crate::kits::desert::rug;
use crate::kits::river::*;
use crate::kits::swamp::{barrel, cabinet, mooring_post, shelf_load, table};
use crate::kits::underdark::{chest, filled, stool};
use crate::kits::village::{Axis, G, Opening, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, prism_on, ring, rod, torus, union};
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, planks as boards, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outside of the walls, middle of the house in y, height of a storey.
const W: f64 = 66.0;
const D: f64 = 27.4;
const YC: f64 = 8.7;
const H: f64 = 35.0;
/// Level of the ring of the ground floor and of the slab of the upper floor; upper floor; head of the upper walls.
const Z0: f64 = DECK - 0.5;
const Z1: f64 = Z0 + H;
const FLOOR_1: f64 = Z1 + 2.0;
const Z2: f64 = Z1 + H;
/// Front of the house, inner faces of its walls.
const FACE: f64 = YC - D / 2.0;
const SIDE: f64 = W / 2.0 - T;
const NEAR: f64 = FACE + T;
const FAR: f64 = YC + D / 2.0 - T;
/// Crib under the house: x to either side, front, back.
const CRIB: [f64; 3] = [36.2, FACE - 1.0, 24.3];
/// Porch: its left end on the edge of the plate, its right end, its front in line with the wharf. The piers under it: x0, x1.
const P0: f64 = -1.5 * G + 0.15;
const P1: f64 = 14.0;
const PY: f64 = -G / 2.0 - FRONT;
const PIERS: [[f64; 2]; 3] = [[P0, -29.0], [-16.5, -7.5], [5.0, P1]];
/// Stair: foot, head, front; steps.
const STAIR: [f64; 3] = [-21.6, 1.8, 12.7];
const STEPS: usize = 12;
/// Hearth: middle in y, half width, front of the breast.
const HEARTH: [f64; 3] = [2.5, 5.5, SIDE - 4.8];
/// Walls upstairs: front of the wall along the stair, left side of the wall of the guest's room and of the dormitory.
const ALONG: f64 = 9.8;
const GUEST: f64 = -1.4;
const DORM: f64 = 9.0;

/// Tankard, its handle toward `a` degrees.
fn mug(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64) -> Manifold {
    let s = cfg.seg(20);
    let body = &cyl(0.0, 0.0, 0.0, 0.95, 2.2, s) - &cyl(0.0, 0.0, 1.9, 0.5, 1.0, s);
    union(&[body, ring(0.65, cfg.r_haft(0.42), Axis::Y).translate(1.0, 0.0, 1.1)]).rotate(0.0, 0.0, a).translate(x, y, z - 0.05)
}

/// The porch with its piers, the joists between them and the socket for the clip of the wharf.
fn porch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let back = CRIB[1] + 0.4;
    let mut parts = vec![planks(cfg, P0, P1, PY, back, [true, false], rng)];
    for (k, [x0, x1]) in PIERS.into_iter().enumerate() {
        // the first ends flush on the edge of the plate
        parts.push(crib(cfg, [x0, x1, PY, back], [k > 0, true, true, false], rng));
    }
    parts.extend([PY + 1.4, -12.2, -7.4].map(|y| bx(P0, P1 - 0.4, y - 1.0, y + 1.0, DECK - 5.0, DECK - 1.9)));
    diff(&union(&parts), &[wharf_socket(cfg, [-1.5 * G, PY + FRONT + MID, 180.0])])
}

/// Railing of the porch, and at its right end what is left of it.
fn porch_rail(cfg: &Cfg) -> Manifold {
    let (x, y) = (P1 - 1.0, PY + 1.0);
    let r = cfg.r_haft(0.6);
    let stub = |y: f64, h: f64, lean: f64| {
        // broken off on the slant, with a splinter
        let post = bx(-0.8, 0.8, -0.8, 0.8, -0.3, h);
        let slant = bx(-3.0, 3.0, -3.0, 3.0, 0.0, 6.0).rotate(0.0, lean, 0.0).translate(0.0, 0.0, h - 0.8);
        (&post - &slant).translate(x, y, DECK)
    };
    union(&[
        railing(cfg, [-36.2, y], [x, y], DECK, 9.0),
        stub(-12.6, 5.4, 35.0),
        stub(-8.0, 6.6, -30.0),
        // a piece of the handrail still hangs on the corner post; its end lies on the planks
        rod(v(x, y + 0.4, DECK + 7.6), v(x + 0.2, y + 5.6, DECK + 0.4), r, 12),
    ])
}

/// The guest: two legs that stick out of the river, 12 mm high, with a ring of water round them. The origin is on the surface.
fn guest(cfg: &Cfg) -> Manifold {
    let mut parts = vec![torus(3.4, cfg.pick(0.45, 0.6), 12, cfg.seg(48)), hull(&[egg(cfg, v(0.0, 0.0, -0.4), v(2.7, 1.7, 1.4)), bx(-1.0, 1.0, -0.5, 0.5, -1.4, -1.2)])];
    for (s, bend) in [(-1.0, 1.6), (1.0, -0.6)] {
        let (hip, knee, foot) = (v(1.1 * s, 0.0, 0.0), v(1.9 * s, -bend, 5.6), v(2.4 * s, 0.4 * bend, 10.4));
        parts.push(rod(hip, knee, 1.35, 16));
        parts.push(egg(cfg, knee, v(1.4, 1.4, 1.4)));
        // boot: shaft with a turned-down top, sole up
        parts.push(rod(knee, foot, 1.3, 16));
        parts.push(egg(cfg, knee + (foot - knee) * 0.3, v(1.75, 1.75, 0.7)));
        parts.push(hull(&[egg(cfg, foot, v(1.35, 1.4, 1.1)), egg(cfg, foot + v(0.3 * s, -2.4, 0.5), v(1.15, 1.1, 0.8))]));
    }
    union(&parts)
}

/// Stone breast against a wall whose face is y = 0, from there toward -Y: `w` wide, `deep`, `h` high, with a fire under a mantel
/// if `mouth`. Its middle is the origin.
fn breast(cfg: &Cfg, w: f64, deep: f64, h: f64, mouth: bool) -> Manifold {
    let (x, y0) = (w / 2.0, -deep);
    let g = cfg.pick(0.18, 0.26);
    let mut cuts = Vec::new();
    for (k, z) in arange(3.2, h - 1.0, 3.2).into_iter().enumerate() {
        cuts.push(&bx(-x - 1.0, x + 1.0, y0 - 1.0, 0.0, z - g, z + g) - &bx(-x + 0.3, x - 0.3, y0 + 0.3, 1.0, z - 1.0, z + 1.0));
        let shift = if k % 2 == 0 { 0.0 } else { 1.9 };
        cuts.extend([-3.8, 0.0, 3.8].map(|q: f64| q + shift - 0.95).into_iter().filter(|q| q.abs() < x - 1.0).map(|q| bx(q - g, q + g, y0 - 1.0, y0 + 0.3, z, (z + 3.2).min(h))));
    }
    let body = bx(-x, x, y0, 0.1, -0.1, h);
    if !mouth {
        return diff(&body, &cuts);
    }
    // the mouth narrows upward and closes at 45 degrees
    cuts.push(hull(&[bx(-3.2, 3.2, y0 - 1.0, y0 + 3.6, 0.0, 5.4), bx(-0.6, 0.6, y0 - 1.0, y0 + 3.6, 5.4, 8.0)]));
    let r = cfg.r_haft(0.75);
    let flame = |q: f64, h: f64| cone(q, y0 + 2.4, 1.4, 1.0, cfg.pick(0.3, 0.5), h, 16);
    union(&[
        diff(&body, &cuts),
        // mantel on a chamfer, hearthstone, logs with flames
        bx(-x - 0.7, x + 0.7, y0 - 1.0, 0.1, 10.4, 11.6),
        hull(&[bx(-x - 0.7, x + 0.7, y0 - 1.0, 0.1, 10.4, 10.5), bx(-x, x, y0, 0.1, 9.4, 9.5)]),
        bx(-x - 0.4, x + 0.4, y0 - 2.6, y0 + 0.1, -0.1, 0.7),
        cyl_x(y0 + 1.6, 0.6, r, -2.7, 2.7, 12),
        cyl_x(y0 + 3.0, 0.6, r, -2.9, 2.9, 12),
        cyl_x(y0 + 2.3, 1.6, r, -2.6, 2.6, 12),
        flame(-1.2, 2.4),
        flame(0.2, 3.6),
        flame(1.4, 2.0),
        mug(cfg, -3.6, y0 + 0.4, 11.6, 200.0),
        mug(cfg, 1.4, y0 + 0.4, 11.6, 20.0),
    ])
}

/// Stair of solid steps along the back wall, its side boarded, with a cask in a niche under it.
fn stairs(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0] = STAIR;
    let rise = (FLOOR_1 - DECK) / (STEPS + 1) as f64;
    let tread = (x1 - x0) / STEPS as f64;
    let steps: Vec<Manifold> =
        (1..=STEPS).map(|k| bx(x0 + (k - 1) as f64 * tread, x1, y0, FAR + 0.1, DECK - 0.1, DECK + k as f64 * rise)).collect();
    // upright boards; the niche closes at 45 degrees
    let mut cuts: Vec<Manifold> = arange(x0 + 2.6, x1 - 1.0, 2.6).into_iter().map(|x| bx(x - 0.17, x + 0.17, y0 - 1.0, y0 + 0.3, DECK, Z1)).collect();
    let niche = [[-8.6, DECK], [-0.6, DECK], [-0.6, DECK + 7.0], [-4.6, DECK + 11.0], [-8.6, DECK + 7.0]];
    cuts.push(prism_on(&niche, y0 - 1.0, y0 + 5.2, AXZ, v(0.0, 0.0, 0.0)));
    union(&[diff(&union(&steps), &cuts), barrel(cfg, -4.6, y0 + 2.6, DECK - 0.1, 2.3, 5.4)])
}

/// The bar: counter with stools, a tapped cask and tankards on it, bottles on the wall behind.
fn bar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y0, y1, top) = (8.0, 24.0, 10.4, 12.8, DECK + 9.6);
    let (z, t, c) = (DECK - 0.1, cfg.pick(0.8, 1.1), FAR - 1.7);
    union(&[
        boards(x0, x1, z, top - 0.9, y0, y1, true, 2.4, 0.3),
        bx(x0 - 0.6, x1 + 0.6, y0 - 0.9, y1 + 0.5, top - 1.1, top),
        cabinet(cfg, x0, x1, FAR - 3.4, FAR + 0.1, z, 11.0, &[3.8, 7.4], "y1"),
        shelf_load(cfg, &[9.8, 12.4, 15.0, 17.6, 20.2, 22.4], c, z + 3.8, rng),
        shelf_load(cfg, &[10.4, 13.0, 15.6, 18.2, 20.8], c, z + 7.4, rng),
        shelf_load(cfg, &[9.6, 12.2, 14.8, 17.4, 20.0, 22.4], c, z + 11.0 + t, rng),
        barrel(cfg, SIDE - 2.4, FAR - 2.6, z, 2.3, 5.6),
        barrel(cfg, SIDE - 2.4, FAR - 7.6, z, 2.3, 5.6),
        mug(cfg, 11.0, 11.4, top, 200.0),
        mug(cfg, 14.2, 11.8, top, 310.0),
        mug(cfg, 21.4, 11.2, top, 240.0),
        stool(cfg, 11.0, 7.6, DECK, 5.6, 1.6),
        stool(cfg, 16.2, 7.8, DECK, 5.6, 1.6),
        stool(cfg, 21.2, 7.6, DECK, 5.6, 1.6),
    ])
}

fn common_room(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = DECK - 0.1;
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![doorway(-6.0, 0.5, 12.0, 30.5, "left"), window(9.2, 13.0, 7.0, 10.0, true), window(24.2, 13.0, 7.0, 10.0, true)]),
        ("right", vec![window(5.6, 15.0, 6.0, 8.0, false)]),
        ("back", vec![window(-16.0, 19.0, 7.0, 8.0, true), window(26.4, 14.0, 6.0, 9.0, false)]),
        ("left", vec![window(5.6, 13.0, 7.0, 10.0, true)]),
    ];
    let hide = stretched_hide(cfg).scale(0.75, 1.0, 0.85);
    let front = |x: f64, y: f64| [x, x + 8.6, y, y + 4.8];
    let ([a0, a1, a2, a3], [b0, b1, b2, b3]) = (front(-28.0, 0.6), front(5.2, -0.4));
    let t = DECK + 7.3;
    // half thickness of the knife in the table, at its point, at its heel and of its guard
    let (point, blade, guard) = (cfg.pick(0.15, 0.5), cfg.pick(0.3, 0.5), cfg.pick(0.4, 0.6));
    let hearth = breast(cfg, 2.0 * HEARTH[1], SIDE - HEARTH[2], H - 3.9, true);
    union(&[
        log_walls(cfg, W, D, H, None, &faces, rng).translate(0.0, YC, Z0),
        on_face(&hide.translate(-7.0, 0.0, 17.0), "left", W, D).translate(0.0, YC, Z0),
        on_face(&hide.translate(12.0, 0.0, 17.0), "back", W, D).translate(0.0, YC, Z0),
        // a pair of oars beside the window in the back
        union(&[-1.0, 1.0].map(|s: f64| {
            let y = YC + D / 2.0 + 0.4;
            union(&[
                rod(v(2.0 - 2.4 * s, y, DECK - 0.1), v(2.0 + 2.4 * s, y, DECK + 24.0), cfg.pick(0.7, 0.8), 12),
                hull(&[cyl_y(2.0 + 2.0 * s, DECK + 20.0, 1.1, y - 0.6, y + 0.6, 16), cyl_y(2.0 + 2.7 * s, DECK + 27.0, 1.4, y - 0.6, y + 0.6, 16)]),
            ])
        })),
        hearth.rotate(0.0, 0.0, -90.0).translate(SIDE, HEARTH[0], DECK),
        stairs(cfg),
        bar(cfg, rng),
        table(cfg, a0, a1, a2, a3, z, 7.4),
        bench(cfg, a0, a1, a3 + 2.4, DECK, 4.6, 2.0),
        mug(cfg, a0 + 2.0, a2 + 1.6, t, 30.0),
        mug(cfg, a0 + 6.4, a2 + 3.2, t, 190.0),
        table(cfg, b0, b1, b2, b3, z, 7.4),
        mug(cfg, b0 + 2.2, b2 + 1.4, t, 120.0),
        // a knife stuck in the board
        union(&[
            hull(&[bx(-point, point, -point, point, -0.5, -0.4), bx(-0.6, 0.6, -blade, blade, 2.0, 2.1)]),
            bx(-1.0, 1.0, -guard, guard, 2.0, cfg.pick(2.7, 3.0)),
            cyl(0.0, 0.0, 2.6, cfg.pick(0.5, 0.6), 2.0, 16),
        ])
        .translate(b0 + 6.0, b2 + 2.8, t),
        stool(cfg, b1 + 2.2, 2.2, DECK, 4.6, 1.6),
        // this one was thrown
        stool(cfg, 0.0, 0.0, 0.0, 4.6, 1.6).rotate(90.0, 0.0, 25.0).translate(-14.8, 5.2, DECK + 1.5),
    ])
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [cx, cy0, cy1] = CRIB;
    let posts = [[-24.0, PY - 1.2], [10.0, PY - 1.2], [34.0, PY - 1.2]];
    let fallen = [20.4, -13.2];
    let mut piles: Vec<[f64; 3]> = posts.iter().map(|&[x, y]| [x, y, 1.5]).collect();
    piles.push([fallen[0], fallen[1], 3.0]);
    let z = DECK - 0.1;
    let t = DECK + 6.9;
    let mut parts = vec![
        water(cfg, 3.0, 2.0, &piles, 1532),
        crib(cfg, [-cx, cx, cy0, cy1], [true; 4], rng),
        planks(cfg, -cx, cx, cy0, cy1, [false, true], rng),
        porch(cfg, rng),
        porch_rail(cfg),
        common_room(cfg, rng),
        // out on the porch
        table(cfg, -27.0, -18.6, -14.2, -9.8, z, 7.0),
        mug(cfg, -25.0, -12.6, t, 60.0),
        mug(cfg, -20.4, -11.4, t, 170.0),
        stool(cfg, -29.4, -11.8, DECK, 4.4, 1.5),
        stool(cfg, -16.2, -12.4, DECK, 4.4, 1.5),
        tapped_cask(cfg, 2.5, 5.2).translate(9.4, -8.6, z),
        sculpted(cfg, &otter_upright(cfg, v(3.6, -12.4, DECK))),
        guest(cfg).translate(fallen[0], fallen[1], WATER),
        sculpted(cfg, &otter_afloat(cfg, v(30.2, -11.6, WATER))),
        // its bow against the current
        rowing_boat(cfg, 17.0, 5.0, 3.2, true).rotate(0.0, 0.0, 180.0).translate(22.0, -21.8, WATER - 0.8),
        mooring_line(cfg, [posts[1][0] + 1.4, posts[1][1] - 0.4, DECK], [14.0, -21.8, WATER + 2.1], 1.2),
    ];
    parts.extend(posts.map(|[x, y]| mooring_post(cfg, x, y, DECK + 5.5)));
    // firewood along the wall behind the hearth
    for (row, xs) in [&[34.0, 35.6][..], &[34.8][..]].into_iter().enumerate() {
        let zz = DECK + 0.8 + 1.4 * row as f64;
        parts.extend(xs.iter().map(|&x| cyl_y(x, zz, 0.92, -3.4 + 0.3 * row as f64, 8.0, cfg.seg(16))));
    }
    union(&parts)
}

/// The sign: a steering paddle 44 mm long, its shaft along X through the origin, with a tankard in relief on the blade. Its
/// back is at y = 0.3.
fn paddle_sign(cfg: &Cfg) -> Manifold {
    let up = cfg.pick(0.5, 0.65);
    let raised = |x0: f64, x1: f64, z0: f64, z1: f64| bx(x0, x1, -1.5 - up, -1.4, z0, z1);
    let blade = [[4.0, -0.9], [8.0, -3.2], [19.6, -3.6], [22.0, -2.0], [22.0, 2.0], [19.6, 3.6], [8.0, 3.2], [4.0, 0.9]];
    let g = cfg.pick(0.35, 0.5);
    let mut parts = vec![
        cyl_x(-0.6, 0.0, 1.1, -21.0, 6.0, cfg.seg(24)),
        // grip across the end
        hull(&[-2.0, 2.0].map(|z| cyl_y(-21.0, z, 0.9, -1.5, 0.3, 16))),
        prism_on(&blade, -1.5, 0.3, AXZ, v(0.0, 0.0, 0.0)),
        // the tankard: body, hoop, handle, froth
        raised(11.0, 14.6, -2.4, 1.2),
        bx(10.8, 14.8, -1.7 - up, -1.4, -1.5, -1.5 + 2.0 * g),
        &cyl_y(14.9, -0.5, 1.4, -1.5 - up, -1.4, cfg.seg(24)) - &cyl_y(14.9, -0.5, cfg.pick(0.7, 0.6), -5.0, 0.0, cfg.seg(16)),
    ];
    parts.extend([11.5, 12.8, 14.1].map(|x| cyl_y(x, 1.5, 0.95, -1.8 - up, -1.4, cfg.seg(20))));
    // straps that hold it to the wall
    parts.extend([-14.0, -2.0].map(|x| bx(x - 0.8, x + 0.8, -2.1, 0.3, -1.6, 1.6)));
    union(&parts)
}

/// Wall between rooms, boarded on both sides, 0.5 mm short of the lip of the roof.
fn room_wall([x0, x1, y0, y1]: [f64; 4]) -> Manifold {
    let (z0, z1) = (FLOOR_1 - 0.1, Z2 - 3.5);
    let mut cuts = Vec::new();
    if x1 - x0 > y1 - y0 {
        for x in arange(x0 + 2.8, x1 - 1.0, 2.8) {
            cuts.extend([(y0 - 1.0, y0 + 0.3), (y1 - 0.3, y1 + 1.0)].map(|(a, b)| bx(x - 0.17, x + 0.17, a, b, z0, z1 + 1.0)));
        }
    } else {
        for y in arange(y0 + 2.8, y1 - 1.0, 2.8) {
            cuts.extend([(x0 - 1.0, x0 + 0.3), (x1 - 0.3, x1 + 1.0)].map(|(a, b)| bx(a, b, y - 0.17, y + 0.17, z0, z1 + 1.0)));
        }
    }
    diff(&bx(x0, x1, y0, y1, z0, z1), &cuts)
}

/// A guest who sleeps with bare feet out at the end of the bed, whose head is at y1.
fn sleeper(cfg: &Cfg, x: f64, y0: f64, y1: f64) -> Manifold {
    let z = FLOOR_1 + 3.4;
    let mut parts = vec![
        hull(&[egg(cfg, v(x, y1 - 6.0, z), v(2.1, 1.6, 1.5)), egg(cfg, v(x, y0 + 1.6, z), v(1.6, 1.2, 1.0))]),
        egg(cfg, v(x, y1 - 3.0, z + 0.9), v(1.3, 1.4, 1.2)),
        egg(cfg, v(x, y1 - 3.3, z + 2.0), v(cfg.pick(0.35, 0.5), 0.5, 0.5)),
    ];
    for s in [-0.85, 0.85] {
        parts.push(hull(&[egg(cfg, v(x + s, y0 + 0.6, z + 0.2), v(0.7, 0.8, 0.7)), egg(cfg, v(x + 1.2 * s, y0 - 0.1, z + 1.6), v(0.7, 0.55, 0.8))]));
    }
    union(&parts)
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pane = |u: f64| window(u, 12.0, 7.0, 10.0, true);
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![pane(-18.0), pane(5.2), pane(21.4)]),
        ("right", vec![window(6.0, 12.0, 6.0, 10.0, false)]),
        ("back", vec![pane(-20.0), pane(9.0), window(27.0, 12.0, 6.0, 10.0, false)]),
        ("left", vec![pane(4.6)]),
    ];
    let walls = &walls(cfg, W, D, H, &faces, "plank", rng, 0.0, 0.0, T, 2.0) - &floorboards(W, D, 2.0, T, 3.2);
    let shell = union(&[walls.translate(0.0, YC, Z1), lip_frame(W, D, 0.0, 3.0, T, 1.6, 0.0).translate(0.0, YC, Z1 + 0.05)]);
    // the well of the stair, through the lip too, whose back rail it passes
    let [s0, s1, sy] = STAIR;
    let well = bx(s0 - 0.3, s1 + 0.3, sy - 0.3, FAR, Z1 - 5.0, FLOOR_1 + 1.0);
    let (z, e) = (FLOOR_1 - 0.1, 0.2);
    let top = FLOOR_1 + 7.9;
    let [hy, hw, hx] = HEARTH;
    union(&[
        &shell - &well,
        paddle_sign(cfg).translate(0.0, FACE - 0.1, Z1 + 28.0),
        // walls: along the stair, beside it, of the guest's room and of the dormitory, with ways through
        room_wall([s0 - 0.4 - T, GUEST + T, ALONG, ALONG + T]),
        room_wall([s0 - 0.4 - T, s0 - 0.4, ALONG, FAR + e]),
        bx(GUEST, GUEST + T, NEAR - e, NEAR + 1.8, z, Z2 - 3.5),
        room_wall([DORM, DORM + T, NEAR - e, NEAR + 1.8 + T]),
        room_wall([DORM, DORM + T, 10.4, FAR + e]),
        // the guest's room: bed in the corner behind the stair, table, chest
        bed(-SIDE - 0.1, -SIDE + 6.2, 7.6, FAR + 0.1, FLOOR_1),
        table(cfg, -15.0, -7.4, NEAR - 0.1, 2.0, z, 8.0),
        mug(cfg, -12.8, 0.2, top, 140.0),
        cyl(-9.6, -0.4, top, 0.7, 2.4, 16),
        stool(cfg, -11.0, 4.4, FLOOR_1, 4.8, 1.6),
        chest(cfg, -26.8, NEAR + 2.4, FLOOR_1, 180.0, 6.6, 4.4, 3.8),
        // the dormitory: two beds, one taken, and the chimney
        bed(12.8, 18.4, 8.6, FAR + 0.1, FLOOR_1),
        bed(20.6, 26.2, 8.6, FAR + 0.1, FLOOR_1),
        sleeper(cfg, 23.4, 8.6, FAR + 0.1),
        breast(cfg, 2.0 * hw, SIDE - hx, Z2 - 3.5 - FLOOR_1, false).rotate(0.0, 0.0, -90.0).translate(SIDE, hy, FLOOR_1),
        chest(cfg, 16.0, NEAR + 2.4, FLOOR_1, 180.0, 6.4, 4.2, 3.6),
        rug(cfg, 14.4, 23.4, 1.6, 7.4, FLOOR_1),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1532);
    let rng = &mut rng;
    let (ground, upper) = (ground(cfg, rng), upper(cfg, rng));
    let gable = [window(0.0, Z2 + 3.4, 6.0, 6.0, false)];
    // the chimney stands on the breasts of the hearth
    let chimney = [SIDE - 3.6, HEARTH[0] - YC, 7.0];
    let (roof, info) = gable_roof(cfg, W, D, Z2, rng, 45.0, "shingle", 2.5, 2.0, T, "plank", Some(&gable), Some(chimney), 3.0, Some(3.6));
    let roof = union(&[roof, gull(cfg).translate(-14.0, 0.0, info.ridge_top + 1.75)]).translate(0.0, YC, 0.0);
    filled(vec![("ground", ground), ("upper", upper), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The stair ends under the upper floor and beside the landing, clear of the walls upstairs.
    #[test]
    fn the_stair_meets_the_landing() {
        let [x0, x1, y0] = STAIR;
        let rise = (FLOOR_1 - DECK) / (STEPS + 1) as f64;
        assert!(rise < 3.0 && DECK + STEPS as f64 * rise < Z1 - 0.1);
        assert!(y0 - 0.3 >= ALONG + T && FAR - y0 >= 7.0);
        assert!(DORM - x1 >= 7.0 && x0 + SIDE >= 8.0);
    }
}
