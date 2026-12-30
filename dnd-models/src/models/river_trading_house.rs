//! Trading House (#1519), 3x3, the main building of the River Trading Post: two storeys of squared logs on stone-filled cribs.
//! The upper storey carries a gallery over the whole front; under it lies the trade porch, where a hatch in the wall opens on a
//! counter with scales. Ground floor: the store room behind the front door, with a rack, casks, bales, hides and a ladder; on
//! the other side of a log wall the factor's office with a desk, a ledger, a strongbox and shelves. Upper floor: the living
//! quarters with a fireplace, bed, table and chest. The roof of shakes has a chimney and a lookout cupola with a flagpole.
//! The river runs along the front, where a loaded boat is tied up; a stair leads from the back door to the bank. Pieces:
//! ground, upper, roof.
use crate::geom::v;
use crate::kits::capital::bed;
use crate::kits::coast::{gull, rowing_boat, sack};
use crate::kits::desert::rug;
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, bottle, cabinet, crate_box, mooring_post, shelf_load, table};
use crate::kits::underdark::{chest, filled, stool};
use crate::kits::village::{Opening, T, arange, bx, cyl, cyl_x, cyl_y, diff, hull, jar, on_face, prism, union};
use crate::kits::village_flat::roof_hatch;
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, planks as boards};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outside of the walls and middle of the house in y.
const W: f64 = 62.0;
const D: f64 = 40.0;
const YC: f64 = 8.0;
/// Height of a storey's walls, level of the ring of the ground floor and of the slab of the upper floor.
const H: f64 = 35.0;
const Z0: f64 = DECK - 0.5;
const Z1: f64 = Z0 + H;
/// Upper floor and wall head.
const FLOOR_1: f64 = Z1 + 2.0;
const Z2: f64 = Z1 + H;
/// Front of the porch and of the gallery above it.
const PORCH: f64 = -29.5;
const GALLERY: f64 = -28.2;
const LAND: f64 = 5.0;
/// Wall between store and office.
const PART: [f64; 2] = [1.0, 3.4];
/// Hatch over the ladder: x0, x1, y0, y1.
const HATCH: [f64; 4] = [-26.4, -18.6, 0.0, 8.0];

/// Hides in a pile, n of them.
fn hides(cfg: &Cfg, n: usize) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let layers: Vec<Manifold> = (0..n)
        .map(|k| {
            let (z, turn) = (k as f64 * (t - 0.05), [0.0, 7.0, -6.0, 3.0][k % 4]);
            hull(&[bx(-3.6, 3.6, -1.8, 1.8, z, z + t), bx(-2.4, 2.4, -2.6, 2.6, z, z + t)]).rotate(0.0, 0.0, turn)
        })
        .collect();
    union(&layers)
}

/// Open ledger, its pages rising from the fold; about 5 x 3.4 mm, on z = 0.
fn ledger(cfg: &Cfg) -> Manifold {
    let page = [[0.0, 0.0], [2.5, 0.0], [2.5, 0.6], [1.0, 0.95], [0.0, 0.6]];
    let side = prism_on_y(&page, -1.7, 1.7);
    let lines: Vec<Manifold> =
        if cfg.fdm { vec![] } else { [-0.9, 0.0, 0.9].map(|y| bx(0.6, 2.2, y - 0.12, y + 0.12, 0.55, 2.0)).to_vec() };
    let right = diff(&side, &lines);
    union(&[right.mirror([1.0, 0.0, 0.0]), right])
}

fn prism_on_y(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    crate::kits::village::prism_on(poly, y0, y1, AXZ, v(0.0, 0.0, 0.0))
}

fn ground_walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // the trade hatch is a door that begins at the counter
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![doorway(-10.0, 0.5, 12.0, 30.5, "left"), doorway(14.0, 10.0, 14.0, 13.0, "both")]),
        ("back", vec![doorway(14.0, 0.5, 12.0, 30.5, "left"), window(-17.0, 14.0, 8.0, 9.0, true)]),
        ("left", vec![window(9.0, 15.0, 7.0, 8.0, true)]),
        ("right", vec![window(9.0, 14.0, 8.0, 9.0, true)]),
    ];
    let hide = stretched_hide(cfg);
    let part = |y0: f64, y1: f64| {
        let wall = bx(PART[0], PART[1], y0, y1, Z0, Z1 - 3.4);
        let joints: Vec<Manifold> = (1..8)
            .flat_map(|k| {
                let z = Z0 + k as f64 * H / 8.0;
                [bx(0.0, PART[0] + 0.25, y0, y1, z - 0.22, z + 0.22), bx(PART[1] - 0.25, 5.0, y0, y1, z - 0.22, z + 0.22)]
            })
            .collect();
        diff(&wall, &joints)
    };
    let jamb = |y: f64| bx(PART[0] - 0.5, PART[1] + 0.5, y - 0.8, y + 0.8, Z0, Z1 - 3.4);
    let (inner0, inner1) = (YC - D / 2.0 + T - 0.2, YC + D / 2.0 - T + 0.2);
    union(&[
        log_walls(cfg, W, D, H, None, &faces, rng).translate(0.0, YC, Z0),
        on_face(&hide.translate(-8.0, 0.0, 18.0), "left", W, D).translate(0.0, YC, Z0),
        on_face(&hide.translate(-9.0, 0.0, 18.0), "right", W, D).translate(0.0, YC, Z0),
        part(inner0, 9.0),
        part(20.0, inner1),
        jamb(8.4),
        jamb(20.6),
    ])
}

/// Posts, header and knee braces that carry the gallery, and the ends of the header back to the wall.
fn porch_frame(cfg: &Cfg) -> Manifold {
    let (y, top) = (-26.9, Z1 - 0.15);
    let mut parts = vec![bx(-30.6, 30.6, y - 1.0, y + 1.0, top - 3.0, top)];
    for x in [-29.4, 29.4] {
        parts.push(bx(x - 1.1, x + 1.1, y, YC - D / 2.0 + 0.4, top - 3.0, top));
    }
    let b = cfg.pick(0.7, 0.8);
    for x in [-29.4, -9.8, 9.8, 29.4] {
        parts.push(bx(x - 1.1, x + 1.1, y - 1.1, y + 1.1, DECK - 0.5, top));
        parts.push(bx(x - 1.5, x + 1.5, y - 1.5, y + 1.5, DECK - 0.5, DECK + 1.6));
        for s in [-1.0, 1.0] {
            if (x + s * 7.0).abs() < 30.0 {
                let at = |d: f64, z: f64| bx((x + s * d).min(x + s * (d + 1.2)), (x + s * d).max(x + s * (d + 1.2)), y - b, y + b, z, z + 0.4);
                parts.push(hull(&[at(0.5, top - 9.4), at(0.5, top - 7.8), at(5.6, top - 3.1), at(6.4, top - 3.1)]));
            }
        }
    }
    union(&parts)
}

/// Counter under the hatch, with scales, a pile of hides and a jar.
fn counter(cfg: &Cfg) -> Manifold {
    let (front, wall, top) = (-16.8, YC - D / 2.0 + 0.1, Z0 + 10.0);
    union(&[
        boards(6.4, 21.6, DECK - 0.1, top - 0.9, front, wall, true, 2.6, 0.3),
        bx(5.9, 22.1, front - 0.7, wall, top - 1.1, top),
        hull(&[bx(5.9, 22.1, front - 0.7, front, top - 1.1, top - 1.0), bx(6.4, 21.6, front, front + 0.1, top - 1.8, top - 1.0)]),
        scales(cfg).translate(9.8, -14.9, top - 0.05),
        hides(cfg, 3).rotate(0.0, 0.0, 90.0).translate(17.2, -14.9, top - 0.05),
        jar(cfg, 20.6, -14.6, top - 0.05, 1.1, 3.6, false),
    ])
}

fn porch_goods(cfg: &Cfg) -> Manifold {
    let z = DECK - 0.1;
    union(&[
        bale(cfg, 7.0, 5.0, 4.2).rotate(0.0, 0.0, 86.0).translate(26.2, -20.4, z),
        bale(cfg, 6.0, 4.6, 3.8).rotate(0.0, 0.0, 98.0).translate(26.2, -20.4, z + 4.1),
        barrel(cfg, 19.6, -23.8, z, 2.3, 5.4),
        jar(cfg, 15.6, -24.2, z, 1.5, 5.0, false),
        crate_box(cfg, -26.0, -21.6, z, 5.2, 6.0),
        crate_box(cfg, -25.8, -21.4, z + 4.4, 4.0, -9.0),
        sack(cfg, -19.8, -22.8, DECK, 80.0, 5.0, 3.2, 2.4),
        sack(cfg, -16.2, -23.0, DECK, 97.0, 5.0, 3.2, 2.4),
        sack(cfg, -18.0, -22.8, DECK + 2.0, 88.0, 4.8, 3.2, 2.3),
    ])
}

fn store(cfg: &Cfg) -> Manifold {
    let z = DECK - 0.1;
    union(&[
        // along the side wall
        rack(cfg, 15.0, 2).rotate(0.0, 0.0, 90.0).translate(-25.7, 17.6, z),
        ladder(cfg, [-22.5, -3.6, DECK - 0.2], [-22.5, 4.6, Z1 - 0.8], 5.0, 7, 0.7, 0.55, 0.0),
        barrel(cfg, -26.0, -7.0, z, 2.2, 5.2),
        bale(cfg, 6.6, 5.0, 4.0).translate(-3.0, 22.6, z),
        bale(cfg, 5.8, 4.4, 3.6).rotate(0.0, 0.0, 7.0).translate(-3.0, 22.6, z + 3.9),
        hides(cfg, 5).rotate(0.0, 0.0, 90.0).translate(-2.2, 3.4, z),
        sack(cfg, -1.6, -5.6, DECK, 90.0, 5.0, 3.2, 2.4),
        rat(cfg, -10.0, 23.6, DECK, 200.0, 0.9),
    ])
}

/// The factor's office: desk with ledger and inkwell, stool, strongbox, and shelves of rolled charts and jars.
fn office(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = DECK - 0.1;
    let desk = DECK + 8.2;
    let t = cfg.pick(0.8, 1.1);
    let mut charts = vec![cabinet(cfg, -6.0, 6.0, -2.2, 2.2, 0.0, 13.0, &[4.6, 8.8], "y1")];
    for (level, zz) in [0.0, 4.6, 8.8].into_iter().enumerate() {
        for k in 0..5 {
            let x = -4.0 + 2.0 * k as f64 + 0.3 * level as f64 - 0.3;
            charts.push(cyl_y(x, zz + 0.75, 0.85, -1.9, 1.6, cfg.seg(16)));
            if k % 2 == 0 {
                charts.push(cyl_y(x + 1.0, zz + 2.1, 0.85, -1.7, 1.6, cfg.seg(16)));
            }
        }
    }
    charts.push(shelf_load(cfg, &[-4.0, -1.2, 1.6, 4.2], 0.0, 13.0 + t, rng));
    union(&[
        table(cfg, 11.0, 23.0, 12.0, 18.0, z, 8.3),
        ledger(cfg).translate(16.4, 14.6, desk - 0.05),
        cyl(20.8, 16.4, desk - 0.05, 0.8, 1.4, 16),
        cfg.choose(cyl(20.8, 16.4, desk, 0.4, 3.6, 12), Manifold::empty()),
        hides(cfg, 2).scale(0.45, 0.6, 1.0).translate(13.2, 15.2, desk - 0.05),
        stool(cfg, 16.6, 21.6, DECK, 4.8, 1.9),
        chest(cfg, 9.0, 22.8, DECK, 0.0, 8.0, 4.6, 4.2),
        union(&charts).rotate(0.0, 0.0, -90.0).translate(26.5, 1.0, z),
        crate_box(cfg, 7.0, -6.4, z, 4.6, 5.0),
    ])
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x, back) = (34.6, 29.8);
    let (d0, d1, dock) = (-32.0, -5.0, 36.8);
    let post = [-16.0, -32.2];
    // loaded with bales, its bow against the current
    let boat = rowing_boat(cfg, 19.0, 6.4, 3.4, false).rotate(0.0, 0.0, 180.0).translate(4.0, -34.0, WATER - 0.8);
    union(&[
        water(cfg, 3.0, 3.0, &[[post[0], post[1], 1.6], [30.0, -32.2, 1.6]], 1519),
        bank(cfg, [-37.9, 37.9, -24.0, 37.9], LAND, 13.0, 1519),
        crib(cfg, [-x, x, PORCH, back], [true; 4], rng),
        crib(cfg, [d0, d1, back - 1.0, dock], [true, true, false, true], rng),
        planks(cfg, -x, x, PORCH, back, [true, false], rng),
        planks(cfg, d0, d1, back, dock, [false, true], rng),
        stair(cfg, [back + 0.3, dock - 0.2], -d1, 2.7, 4, LAND).rotate(0.0, 0.0, 90.0),
        ground_walls(cfg, rng),
        porch_frame(cfg),
        counter(cfg),
        porch_goods(cfg),
        store(cfg),
        office(cfg, rng),
        barrel(cfg, -28.6, 33.6, DECK - 0.1, 2.2, 5.2),
        crate_box(cfg, 14.0, 33.8, LAND - 0.4, 5.0, 8.0),
        crate_box(cfg, 20.0, 33.6, LAND - 0.4, 4.4, -14.0),
        mooring_post(cfg, post[0], post[1], DECK + 5.0),
        mooring_post(cfg, 30.0, -32.2, DECK + 5.0),
        boat,
        bale(cfg, 5.0, 3.6, 2.8).translate(1.4, -34.0, WATER + 0.3),
        bale(cfg, 5.0, 3.6, 2.8).translate(8.0, -34.0, WATER + 0.3),
        mooring_line(cfg, [post[0] + 1.4, post[1] - 0.4, DECK], [-5.2, -34.0, WATER + 2.3], 2.0),
    ])
}

/// Fireplace against the back wall, its breast under the chimney of the roof: stone courses, a mouth with a fire, a mantel.
fn fireplace(cfg: &Cfg) -> Manifold {
    let (x0, x1, y0, y1) = (15.0, 25.0, 18.6, YC + D / 2.0 - T + 0.1);
    let top = Z2 - 3.5;
    let mut cuts = vec![hull(&[
        bx(17.4, 22.6, y0 - 1.0, y0 + 4.2, FLOOR_1, FLOOR_1 + 5.0),
        bx(19.0, 21.0, y0 - 1.0, y0 + 4.2, FLOOR_1 + 5.0, FLOOR_1 + 7.6),
    ])];
    for (k, z) in arange(FLOOR_1 + 3.0, top - 1.0, 3.0).into_iter().enumerate() {
        cuts.push(bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y0 + 0.3, z - 0.18, z + 0.18));
        for x in [15.0, 18.4, 21.8, 25.2] {
            let x = x + if k % 2 == 0 { 0.0 } else { 1.7 };
            cuts.push(bx(x - 0.18, x + 0.18, y0 - 1.0, y0 + 0.3, z, (z + 3.0).min(top)));
        }
    }
    let r = cfg.r_haft(0.7);
    union(&[
        diff(&bx(x0, x1, y0, y1, FLOOR_1 - 0.1, top), &cuts),
        bx(x0 - 0.8, x1 + 0.8, y0 - 1.0, y0 + 0.4, FLOOR_1 + 9.6, FLOOR_1 + 10.8),
        hull(&[bx(x0 - 0.8, x1 + 0.8, y0 - 1.0, y0 + 0.4, FLOOR_1 + 9.6, FLOOR_1 + 9.7), bx(x0, x1, y0, y0 + 0.4, FLOOR_1 + 8.6, FLOOR_1 + 8.7)]),
        bx(x0 - 0.6, x1 + 0.6, y0 - 3.0, y0 + 0.1, FLOOR_1 - 0.1, FLOOR_1 + 0.6),
        cyl_x(y0 + 1.6, FLOOR_1 + 0.6, r, 17.6, 22.4, 12),
        cyl_x(y0 + 3.0, FLOOR_1 + 0.6, r, 17.3, 22.7, 12),
        cyl_x(y0 + 2.3, FLOOR_1 + 1.6, r, 17.6, 22.4, 12),
        jar(cfg, 16.6, y0 - 0.1, FLOOR_1 + 10.75, 0.9, 2.8, false),
    ])
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![doorway(-16.0, 2.0, 12.0, 30.0, "right"), window(15.0, 13.0, 8.0, 10.0, true)]),
        ("back", vec![window(12.0, 13.0, 8.0, 10.0, true), window(-4.0, 13.0, 7.0, 10.0, true)]),
        ("left", vec![window(8.0, 13.0, 7.0, 10.0, true), window(-8.0, 13.0, 7.0, 10.0, true)]),
        ("right", vec![window(-7.0, 13.0, 8.0, 10.0, true)]),
    ];
    let walls = &log_walls(cfg, W, D, H, Some(2.0), &faces, rng) - &floorboards(W, D, 2.0, T, 3.2);
    let slab = bx(-W / 2.0, W / 2.0, GALLERY, YC - D / 2.0 + 0.1, Z1, FLOOR_1);
    let gaps: Vec<Manifold> =
        arange(-W / 2.0 + 3.6, W / 2.0 - 1.0, 3.6).into_iter().map(|x| bx(x - 0.17, x + 0.17, GALLERY - 1.0, YC - D / 2.0 - 1.7, FLOOR_1 - 0.35, FLOOR_1 + 1.0)).collect();
    let [hx0, hx1, hy0, hy1] = HATCH;
    let [hole, lid] = roof_hatch(cfg, hx0, hx1, hy0, hy1, FLOOR_1, "+x", 6.0);
    let shell = union(&[
        walls.translate(0.0, YC, Z1),
        diff(&slab, &gaps),
        lip_frame(W, D, 0.0, 3.0, T, 1.6, 0.0).translate(0.0, YC, Z1 + 0.05),
    ]);
    let (e, y) = (W / 2.0 - 1.0, GALLERY + 1.0);
    let z = FLOOR_1 - 0.1;
    union(&[
        &shell - &hole,
        lid,
        railing(cfg, [-e, y], [e, y], FLOOR_1, 9.0),
        railing(cfg, [-e, y], [-e, YC - D / 2.0 - 1.6], FLOOR_1, 9.0),
        railing(cfg, [e, y], [e, YC - D / 2.0 - 1.6], FLOOR_1, 9.0),
        trade_sign(cfg, 21.0, 9.0, Emblem::Scales).translate(0.0, GALLERY + 0.25, Z1 + 0.4),
        fireplace(cfg),
        bed(-28.2, -20.4, 12.0, 25.2, FLOOR_1),
        chest(cfg, -14.6, 22.9, FLOOR_1, 0.0, 7.6, 4.6, 4.0),
        table(cfg, 6.0, 15.0, 1.0, 8.0, z, 8.0),
        bottle(cfg, 8.4, 5.6, FLOOR_1 + 7.85, 1.0, 3.6),
        cyl(12.0, 3.4, FLOOR_1 + 7.85, 1.5, cfg.pick(0.7, 1.0), cfg.seg(20)),
        stool(cfg, 10.4, -2.0, FLOOR_1, 4.8, 1.8),
        stool(cfg, 10.4, 11.0, FLOOR_1, 4.8, 1.8),
        rug(cfg, -6.0, 5.0, 12.0, 22.0, FLOOR_1),
        rack(cfg, 13.0, 1).rotate(0.0, 0.0, -90.0).translate(25.7, 10.4, z),
        // out on the gallery
        barrel(cfg, 26.0, -15.8, z, 2.1, 5.0),
        stool(cfg, 20.6, -15.4, FLOOR_1, 4.4, 1.7),
    ])
}

/// Lookout on the ridge, in the frame of the roof: a square boarded shaft with a trapdoor in its floor, a parapet, four posts
/// and a pyramid of shakes that is hollow at 45 degrees below; on its tip the flagpole.
fn cupola(cfg: &Cfg, x: f64, under: f64, top: f64) -> Manifold {
    let c = 7.0;
    let floor = top + 2.2;
    let (rail, eave) = (floor + 5.0, floor + 15.0);
    let base = bx(-c, c, -c, c, under - 12.0, floor);
    let grooves: Vec<Manifold> = arange(-c + 2.4, c - 1.0, 2.3)
        .into_iter()
        .flat_map(|a| {
            [-1.0, 1.0].into_iter().flat_map(move |s: f64| {
                let [lo, hi] = if s < 0.0 { [-c - 1.0, -c + 0.3] } else { [c - 0.3, c + 1.0] };
                [bx(a - 0.17, a + 0.17, lo, hi, 0.0, rail - 1.0), bx(lo, hi, a - 0.17, a + 0.17, 0.0, rail - 1.0)]
            })
        })
        .collect();
    let ring = |z0: f64, z1: f64, t: f64, out: f64| &bx(-c - out, c + out, -c - out, c + out, z0, z1) - &bx(-c + t, c - t, -c + t, c - t, z0 - 1.0, z1 + 1.0);
    let mut parts = vec![
        diff(&union(&[base, ring(floor - 0.1, rail, 1.5, 0.0)]), &grooves),
        ring(rail - 0.6, rail + 0.4, 1.5, 0.4),
        ring(eave - 1.8, eave + 0.1, 1.8, 0.0),
        // trapdoor
        boards(-2.6, 2.6, -2.6, 2.6, -cfg.pick(0.5, 0.8), 0.1, true, 1.7, 0.25).rotate(-90.0, 0.0, 0.0).translate(0.0, 0.0, floor),
    ];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let p = c - 1.0;
            parts.push(bx(sx * p - 1.0, sx * p + 1.0, sy * p - 1.0, sy * p + 1.0, rail - 1.0, eave));
        }
    }
    let square = |h: f64, z: f64| bx(-h, h, -h, h, z, z + 0.01);
    let mut hood = vec![hull(&[square(8.8, eave), square(8.8, eave + 0.7), square(7.4, eave + 2.1)])];
    for k in 0..5 {
        let (h, z) = (8.4 - 1.9 * k as f64, eave + 0.9 + 1.9 * k as f64);
        hood.push(hull(&[square(h + 0.5, z), square(h + 0.5, z + 0.3), square((h - 2.4).max(0.6), z + 2.2)]));
    }
    let hollow = hull(&[square(c - 1.8, eave - 0.1), square(0.1, eave + c - 1.9)]);
    parts.push(&union(&hood) - &hollow);
    parts.push(pennant(cfg, 15.0).translate(0.0, 0.0, eave + 9.4));
    let slope = D / 2.0 + 1.0;
    let hw = under - D / 2.0;
    let room = prism(&[[-slope, hw - 1.0], [0.0, under], [slope, hw - 1.0], [slope, hw - 20.0], [-slope, hw - 20.0]], -c - 1.0, c + 1.0);
    (&union(&parts) - &room).translate(x, 0.0, 0.0)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1519);
    let rng = &mut rng;
    let (ground, upper) = (ground(cfg, rng), upper(cfg, rng));
    let gable = [window(0.0, Z2 + 4.0, 7.0, 7.0, false)];
    let (roof, info) =
        gable_roof(cfg, W, D, Z2, rng, 45.0, "shingle", 2.5, 2.0, T, "plank", Some(&gable), Some([20.0, 13.4, 7.0]), 3.0, Some(4.0));
    let roof = union(&[
        roof,
        cupola(cfg, -8.0, info.ridge_under, info.ridge_top),
        gull(cfg).translate(9.0, 0.0, info.ridge_top + 1.75),
    ])
    .translate(0.0, YC, 0.0);
    filled(vec![("ground", ground), ("upper", upper), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
