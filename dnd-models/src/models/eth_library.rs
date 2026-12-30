//! Library of Unwritten Books (#1512), 3x2. Pieces: library, gallery, roof.
//!
//! Built with its length along Y, so that `gable_roof` can run its ridge along the house, and turned at the end: here the
//! front is the face "left" (-X), and the corner that breaks up is the one of "back" (+Y) and "right" (+X).
use crate::geom::{V3, v};
use crate::kits::capital::bookcase;
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright, wisp};
use crate::kits::eth_house::{
    Joints, buttress, candles, constellation, crystal_row, door_leaf, doorway, fade, fade_gable, gable_roof, globe, lantern, seat_cut,
    spiral_stair, star_disc, star_finial, steps, string_course, tracery, walls, window,
};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{Area, PH, filled, frustum, inset, lathe, stool, turn};
use crate::kits::village::{T, at, bx, cyl, diff, hull_points, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sizes of the 2x3 plate, less a hair.
const LX: f64 = 25.3;
const LY: f64 = 38.0;
/// Outside and inside of the walls.
const R: [f64; 4] = [-17.0, 19.0, -32.0, 32.0];
const IN: [f64; 4] = [R[0] + T, R[1] - T, R[2] + T, R[3] - T];
/// Floor, ledge under the gallery, floor of the gallery, wall head.
const FZ: f64 = 5.0;
const Z1: f64 = 37.0;
const Z2: f64 = 39.4;
const ZW: f64 = 68.0;
/// Middle of the door along the front.
const DOOR: f64 = -4.0;
/// Well of the gallery: open to the front wall between the two ends. x of its rear edge, its ends.
const WELL: [f64; 3] = [6.0, -14.6, 3.4];
/// Stair: x, y, radius.
const STAIR: [f64; 3] = [IN[0] + 7.6, IN[2] + 7.6, 5.2];
/// Depth of the bookcases.
const CASE: f64 = 3.4;
/// Clearance of the gallery in the room.
const GAP: f64 = 0.3;

/// Open book about 5 mm wide, its spine along Y through the origin, its pages up; `lift`: rise of the covers in degrees.
fn book(cfg: &Cfg, lift: f64) -> Manifold {
    let (w, d, t) = (2.5, 1.9, cfg.pick(0.95, 1.2));
    let leaf = union(&[
        bx(-0.1, w, -d, d, -t / 2.0, t / 2.0),
        // pages: a block on the cover, a little smaller
        hull_points(
            &[-d + 0.3, d - 0.3]
                .into_iter()
                .flat_map(|y| [v(0.0, y, 0.0), v(w - 0.35, y, 0.0), v(w - 0.35, y, t / 2.0 + 0.3), v(0.9, y, t / 2.0 + 0.7), v(0.0, y, t / 2.0 + 0.2)])
                .collect::<Vec<_>>(),
        ),
    ]);
    let right = leaf.rotate(0.0, -lift, 0.0);
    let left = right.rotate(0.0, 0.0, 180.0);
    union(&[right, left])
}

/// Ribbon of mist through pts that carries books, one at each of `on` (index of the point, turn, tilt, lift).
fn ribbon(cfg: &Cfg, pts: &[V3], r: [f64; 2], on: &[(usize, f64, f64, f64)]) -> Manifold {
    let mut m = vec![wisp(cfg, pts, r[0], r[1], 14)];
    for &(i, turned, tilt, lift) in on {
        m.push(at(&book(cfg, lift).rotate(tilt, 0.0, 0.0).rotate(0.0, 0.0, turned), pts[i] + v(0.0, 0.0, 0.7)));
    }
    union(&m)
}

/// Reading desk, its front toward -Y, standing on z = 0: two pierced stone ends, a board, a sloped rest with a blank book, a
/// pen in its well and candles.
fn desk(cfg: &Cfg) -> Manifold {
    let (e, h) = (5.6, 8.2);
    let mut m = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * (e - 1.2);
        let end = bx(x - 0.75, x + 0.75, -2.6, 2.6, -0.3, h - 0.9);
        let hole = pointed_shape(cfg, 0.0, 1.6, 2.6, 4.6, -2.0, 2.0, 0.0, None).rotate(0.0, 0.0, 90.0).translate(x, 0.0, 0.0);
        m.push(diff(&end, &[hole]));
        m.push(bx(x - 1.15, x + 1.15, -3.0, 3.0, -0.3, 0.8));
    }
    m.push(bx(-e + 1.0, e - 1.0, -0.6, 0.6, 1.8, 3.2));
    m.push(hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [[e - 0.7, 3.0, h - 1.6], [e, 3.6, h - 0.9], [e, 3.6, h]]
                    .into_iter()
                    .flat_map(move |[x, y, z]| [v(s * x, y, z), v(s * x, -y, z)])
            })
            .collect::<Vec<_>>(),
    ));
    // sloped rest
    m.push(hull_points(
        &[-2.9, 2.9].into_iter().flat_map(|x| [v(x, -2.6, h - 0.1), v(x, 1.8, h - 0.1), v(x, -2.6, h + 0.5), v(x, 1.8, h + 2.2)]).collect::<Vec<_>>(),
    ));
    m.push(at(&book(cfg, 6.0).rotate(21.0, 0.0, 0.0), v(0.0, -0.4, h + 1.7)));
    m.push(candles(cfg, -4.2, 1.6, h - 0.05, 4.4, 1.1));
    // inkwell with a quill
    m.push(lathe(cfg, &[[0.0, -0.2], [0.95, -0.2], [0.95, 0.8], [0.6, 1.3], [0.0, 1.3]], 4.2, 1.0, h, 16));
    let q = cfg.pick(0.42, 0.6);
    m.push(hull_points(
        &[-q, q].into_iter().flat_map(|y| [v(4.0, 1.0 + y, h + 0.8), v(4.4, 1.0 + y, h + 0.8), v(5.3, 1.0 + y, h + 4.6), v(4.3, 1.0 + y, h + 4.2)]).collect::<Vec<_>>(),
    ));
    union(&m)
}

/// Globe of the planes on a turned stand, in two rings, ribbons of mist round its foot.
fn great_globe(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let h = 5.4;
    let mut m = vec![
        lathe(cfg, &[[0.0, -0.3], [2.9, -0.3], [2.9, 0.7], [1.4, 1.9], [1.1, h - 1.4], [1.9, h - 0.5], [1.9, h], [0.0, h]], x, y, FZ, 28),
        globe(cfg, x, y, FZ + h - 0.1, 3.1),
        star_finial(cfg, x, y, FZ + h + 8.4, 1.6, 0.5),
    ];
    // horizon ring on the two sides of the upright one
    let (z, w) = (FZ + h - 0.1 + 5.1, cfg.pick(0.6, 0.8));
    m.push(&cyl(x, y, z - w, 3.1 + w + 0.15, 2.0 * w, cfg.seg(36)) - &cyl(x, y, z - 3.0, 2.8, 6.0, cfg.seg(36)));
    for s in [-1.0, 1.0] {
        m.push(wisp(cfg, &[v(x + 2.2 * s, y, FZ + 0.4), v(x + 1.6 * s, y + 1.8 * s, FZ + 2.8), v(x - 0.6 * s, y + 1.4 * s, FZ + 4.6)], 0.8, 0.6, 12));
    }
    union(&m)
}

/// Open book under a star, relief on a front face: the sign over the door.
fn emblem(cfg: &Cfg) -> Manifold {
    let page = |s: f64| {
        hull_points(&[-1.0, 0.4].into_iter().flat_map(|y| [v(0.0, y, -1.8), v(s * 4.6, y, -0.8), v(s * 4.6, y, 3.8), v(0.0, y, 2.8)]).collect::<Vec<_>>())
    };
    let g = cfg.pick(0.2, 0.32);
    let mut lines = vec![bx(-g, g, -2.0, -0.6, -3.0, 5.0)];
    // blank pages: a border and nothing in it
    for s in [-1.0, 1.0] {
        lines.push(hull_points(
            &[-2.0, -0.7].into_iter().flat_map(|y| [v(s * 1.0, y, -0.7), v(s * 3.8, y, -0.1), v(s * 3.8, y, 2.7), v(s * 1.0, y, 2.1)]).collect::<Vec<_>>(),
        ));
    }
    let star = upright(&star(cfg, 2.0, 8, 0.4), -0.9, 0.4).translate(0.0, 0.0, 6.6);
    union(&[diff(&union(&[page(-1.0), page(1.0)]), &lines), star])
}

/// Gallery: floor on three sides of the well, a pierced parapet round it, the upper bookcases against the walls.
fn gallery(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = inset(IN, GAP);
    let [xw, y0, y1] = WELL;
    let well = bx(-99.0, xw, y0, y1, Z1 - 1.0, 99.0);
    let slab = &bx(g[0], g[1], g[2], g[3], Z1 + 0.02, Z2) - &well;
    let hole = cyl(STAIR[0], STAIR[1], Z1 - 1.0, STAIR[2] + 0.6, 9.0, cfg.seg(64));
    let flags = floor_flags(g[1] - g[0], g[3] - g[2], Z2, rng, 0.0, 5.6).translate((g[0] + g[1]) / 2.0, 0.0, 0.0);
    let mut m = vec![diff(&slab, &[hole, flags])];
    // parapet on the edges of the well
    let (t, h) = (1.5, 6.4);
    let runs = [
        (bx(xw, xw + t, y0 - t, y1 + t, Z2 - 0.3, Z2 + h), true, y0, y1),
        (bx(g[0], xw + t, y1, y1 + t, Z2 - 0.3, Z2 + h), false, g[0], xw),
        // the stair comes up behind this one
        (bx(g[0], xw + t, y0 - t, y0, Z2 - 0.3, Z2 + h), false, g[0], xw),
    ];
    for (k, (wall, along_y, a, b)) in runs.into_iter().enumerate() {
        let n = 5;
        let p = (b - a) / n as f64;
        let holes: Vec<Manifold> = (0..n)
            .map(|i| {
                let arch = pointed_shape(cfg, 0.0, Z2 + 1.0, 2.5, 4.0, -9.0, 9.0, 0.0, None);
                let u = a + p * (i as f64 + 0.5);
                if along_y {
                    &arch.rotate(0.0, 0.0, 90.0).translate(xw, u, 0.0) ^ &bx(xw - 1.0, xw + 3.0, -99.0, 99.0, 0.0, 99.0)
                } else {
                    let y = if k == 1 { y1 } else { y0 - t };
                    &arch.translate(u, y, 0.0) ^ &bx(-99.0, 99.0, y - 1.0, y + 3.0, 0.0, 99.0)
                }
            })
            .collect();
        m.push(diff(&wall, &holes));
    }
    for y in [y0 - t / 2.0, y1 + t / 2.0] {
        m.push(bx(xw - 0.4, xw + t + 0.4, y - 1.15, y + 1.15, Z2 - 0.3, Z2 + h + 0.9));
        m.push(star_finial(cfg, xw + t / 2.0, y, Z2 + h + 0.7, 1.9, 0.8));
    }
    // upper bookcases; the ones against the front stop short of the windows
    let h = 21.0;
    let case = |a: f64, b: f64, rng: &mut Rng| bookcase(cfg, a, b, 0.0, Z2, h, 1.0, CASE, 4, rng);
    for (f, a, b) in [("right", -28.8, -10.0), ("right", -9.2, 8.6), ("right", 9.4, 28.8), ("back", -11.6, 11.6), ("front", -11.6, 0.4)] {
        m.push(inner(&case(a, b, rng), f, g));
    }
    // reading place over the desk, and a ribbon that takes books out of the end case
    m.push(star_disc(cfg, -3.6, 15.0, Z2, 4.4, 0.35, true, 0.0));
    m.push(chair(cfg, -10.4, 9.4));
    let p = [v(-6.0, g[3] - CASE + 0.8, Z2 + 11.6), v(-6.6, 22.4, Z2 + 13.4), v(-4.6, 18.6, Z2 + 16.8), v(-0.4, 16.8, Z2 + 18.8), v(2.6, 19.4, Z2 + 21.0)];
    m.push(ribbon(cfg, &p, [0.95, 0.75], &[(1, 20.0, 8.0, 24.0), (3, 70.0, -8.0, 30.0)]));
    let m = union(&m);
    // the floor goes with the corner of the house
    let m = fade(&m, [g[1], g[3]], [Z1 - 1.0, Z2 + h + 3.0], &|z: f64| 6.5 + 0.14 * (z - Z1), rng, [4.6, 4.6, 3.8], 0.0, 2.0, [-1.0, -1.0], CASE + 0.8);
    &m ^ &bx(g[0], g[1], g[2], g[3], Z1 + 0.02, ZW - 3.6)
}

/// Stone chair, its back toward the front wall.
fn chair(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let back = pointed_shape(cfg, 0.0, -0.3, 4.4, 10.4, -0.6, 0.6, 0.0, None);
    let hole = pointed_shape(cfg, 0.0, 5.6, 1.8, 2.8, -2.0, 2.0, 0.0, None);
    union(&[diff(&back, &[hole]).translate(0.0, -2.0, 0.0), bx(-2.2, 2.2, -2.2, 2.2, -0.3, 4.6), bx(-1.9, 1.9, -1.8, 2.5, 4.5, 5.2)])
        .rotate(0.0, 0.0, -90.0)
        .translate(x, y, Z2)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1512;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, q, h) in [
        (-21.8, -28.0, 4.2, 4.6),
        (-22.4, -17.6, 2.8, 3.0),
        (-21.8, 27.0, 4.4, 4.8),
        (-22.4, 14.0, 3.0, 3.0),
        (22.0, -34.0, 3.8, 3.8),
        (22.4, -12.0, 2.6, 2.8),
        (20.6, 34.0, 4.8, 5.0),
        (2.0, 35.6, 3.4, 3.2),
        (-4.0, -35.8, 3.2, 3.0),
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let flat = [Area::Rect([-26.0, -16.0, DOOR - 9.4, DOOR + 9.4])];
    let eddies = [[-21.6, -35.0, 3.2, 1.0], [-22.4, 20.6, 2.8, -1.0], [11.0, 35.2, 2.8, 1.0], [22.2, 4.0, 2.8, -1.0]];
    let plate = mist_plate(cfg, 2, 3, SEED, &flat, &eddies, ops, 0.32)?;
    let plinth = union(&[
        frustum(&inset(R, -1.6), PH - 0.4, &inset(R, -1.1), PH + 1.5),
        frustum(&inset(R, -0.8), PH + 1.4, &inset(R, -0.4), FZ),
    ]);
    let plinth = diff(&plinth, &[floor_flags(R[1] - R[0], R[3] - R[2], FZ, &mut rng, T, 5.6).translate(1.0, 0.0, 0.0)]);

    // walls through both storeys. On the front u runs toward -y, on the left end ("front") toward +x, on the right one toward -x
    let low = |u: f64, w: f64| window(cfg, u, FZ + 8.6, w, 18.0, T, true, true, true);
    // nothing stands proud of the wall inside, where the gallery has to pass
    let high = |u: f64, w: f64| window(cfg, u, Z2 + 6.4, w, 16.0, T, true, true, false);
    let mut front = vec![doorway(cfg, -DOOR, FZ, 13.0, 30.0, T, true)];
    front.extend([23.6, -11.6, -25.8].map(|u| low(u, 5.8)));
    front.extend([23.6, -11.6, -25.8].map(|u| high(u, 5.8)));
    let faces = vec![("left", front), ("front", vec![low(-8.4, 5.8), high(-8.4, 5.8)])];
    let (shell, mut dress, cuts) = walls(cfg, R, FZ, ZW, &faces, &mut rng, &["right"]);
    dress.push(&string_course(R, FZ + 1.0, 0.8, 1.3) - &bx(-99.0, R[0] + 1.0, DOOR - 9.6, DOOR + 9.6, 0.0, FZ + 9.0));
    dress.push(string_course(R, Z1 + 1.2, 0.8, 1.3));
    // tall buttresses. No window lights the rear wall, where the books stand
    for (f, u) in [
        ("left", 30.8),
        ("left", 16.0),
        ("left", -18.7),
        ("right", -30.2),
        ("right", -15.2),
        ("right", 0.0),
        ("right", 14.0),
        ("front", 0.8),
        ("front", 15.6),
        ("back", -0.6),
        ("back", 15.6),
    ] {
        dress.push(outer(&buttress(cfg, 55.0, 2.8, 2.6, true).translate(u, 0.0, FZ), f, R));
    }
    // invented skies in the blind bays, marks above and below them
    let sky = [[-0.95, -0.7], [-0.35, -0.1], [0.4, -0.45], [0.9, 0.3], [0.1, 0.65], [-0.7, 0.95]];
    let links = [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]];
    let bays = [("right", -22.7, 4.6), ("right", -7.6, 4.6), ("right", 7.0, 4.4), ("right", 21.4, 3.8), ("front", 8.2, 4.6), ("back", 7.4, 4.8), ("back", -8.0, 3.8)];
    for (k, (f, u, s)) in bays.into_iter().enumerate() {
        dress.push(outer(&constellation(cfg, &sky, &links, s, -0.8, 0.3, 1.2).translate(u, 0.0, FZ + 16.0), f, R));
        dress.push(outer(&mark(cfg, k, 2.6, -0.8, 0.3).translate(u, 0.0, FZ + 27.0), f, R));
        dress.push(outer(&constellation(cfg, &sky[..5], &links[..4], s * 0.9, -0.8, 0.3, 1.15).translate(u, 0.0, Z2 + 10.0), f, R));
        dress.push(outer(&mark(cfg, k + 1, 2.4, -0.8, 0.3).translate(u, 0.0, Z2 + 20.0), f, R));
    }
    dress.push(outer(&emblem(cfg).translate(-DOOR, 0.0, Z2 + 10.0), "left", R));
    for u in [-9.0, 9.0] {
        dress.push(outer(&lantern(cfg, -DOOR + u, 0.0, FZ + 27.0, 3.8, 0.0, 1.0), "left", R));
    }
    let m = diff(&union(&[vec![shell], dress].concat()), &cuts);
    let m = union(&[vec![m], tracery(&faces, R)].concat());
    let m = union(&[diff(&m, &[seat_cut(IN, ZW)]), plinth]);

    // ledge for the gallery on a 45-degree corbel; none across the well and the door
    let grown = inset(IN, -0.3);
    let ledge = &bx(grown[0], grown[1], grown[2], grown[3], Z1 - 1.6, Z1) - &frustum(&IN, Z1 - 1.61, &inset(IN, 1.6), Z1 + 0.01);
    let ledge = &ledge - &bx(-99.0, WELL[0], WELL[1], WELL[2], 0.0, 99.0);
    // columns under the corners of the well
    let column = |x: f64, y: f64| {
        let h = Z1 - FZ;
        lathe(
            cfg,
            &[[0.0, -0.3], [2.3, -0.3], [2.3, 0.9], [1.5, 1.9], [1.3, h - 4.2], [1.9, h - 3.6], [1.5, h - 3.0], [3.2, h - 1.2], [3.2, h], [0.0, h]],
            x,
            y,
            FZ,
            28,
        )
    };
    let mut fit = vec![
        ledge,
        column(WELL[0] + 1.6, WELL[2] + 1.6),
        column(WELL[0] + 1.6, WELL[1] - 1.6),
        door_leaf(cfg, 12.6, 29.2).translate(IN[0] - 0.4, DOOR - 8.5, FZ),
        spiral_stair(cfg, STAIR[0], STAIR[1], FZ, Z2, STAIR[2], 90.0, 24.0, 2.1, 1.0),
        desk(cfg).rotate(0.0, 0.0, 180.0).translate(-4.6, 17.0, FZ),
        stool(cfg, -4.6, 22.4, FZ, 5.0, 2.0),
        great_globe(cfg, 7.6, 14.6),
        star_disc(cfg, 0.4, -5.6, FZ, 4.6, 0.35, true, 0.0),
    ];
    // lower bookcases, up to the ledge
    let h = Z1 - FZ - 1.6;
    for (f, a, b) in [("right", -28.6, -10.0), ("right", -9.2, 8.6), ("right", 9.4, 28.6), ("back", -12.8, 12.6), ("front", -12.6, -0.6)] {
        fit.push(inner(&bookcase(cfg, a, b, 0.3, FZ, h, 1.0, CASE + 0.3, 6, &mut rng), f, IN));
    }
    // the books leave: one ribbon rises from the star through the well, one comes to it out of the rear case
    let rise = [
        v(0.4, -5.6, FZ + 0.4),
        v(2.4, -8.2, FZ + 7.0),
        v(-0.6, -10.6, FZ + 14.0),
        v(-3.6, -7.6, FZ + 21.0),
        v(-1.4, -3.6, FZ + 28.0),
        v(1.8, -5.4, FZ + 35.4),
        v(0.2, -8.6, FZ + 42.0),
        v(-3.0, -6.4, FZ + 47.6),
    ];
    let on = [(1, 30.0, 10.0, 26.0), (2, 100.0, -10.0, 32.0), (3, 160.0, 8.0, 22.0), (4, 220.0, -12.0, 34.0), (5, 290.0, 10.0, 28.0), (6, 20.0, -8.0, 36.0), (7, 80.0, 0.0, 24.0)];
    fit.push(ribbon(cfg, &rise, [1.15, 0.9], &on));
    let out = [v(IN[1] - CASE + 0.9, -3.0, FZ + 12.6), v(9.4, -3.6, FZ + 14.6), v(5.4, -6.6, FZ + 15.2), v(0.6, -10.2, FZ + 12.6)];
    fit.push(ribbon(cfg, &out, [1.0, 0.9], &[(1, 80.0, 0.0, 28.0)]));
    let room = bx(IN[0] - 0.4, IN[1] + 0.4, IN[2] - 0.4, IN[3] + 0.4, FZ - 0.4, ZW - 4.0);
    let m = union(&[m, &union(&fit) ^ &room]);
    // the corner breaks up through both storeys
    let m = fade(&m, [R[1], R[3]], [PH - 0.5, ZW], &|z: f64| 4.6 + 0.17 * (z - FZ).max(0.0), &mut rng, [4.6, 4.6, 3.8], 0.0, 2.2, [-1.0, -1.0], T + 0.7);
    let step = turn(&steps(cfg, -DOOR - 9.0, -DOOR + 9.0, -25.2, R[0] + 0.6, PH, FZ, 2), 0.0, 0.0, -90.0);
    let ground = vec![
        plate,
        m,
        step,
        drift(
            cfg,
            &[v(17.8, 19.0, 14.0), v(21.2, 23.6, 21.0), v(21.6, 29.4, 29.0), v(18.6, 33.4, 37.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.8], r: 1.0, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(18.6, 33.4, 37.0), v(14.6, 34.0, 44.0), v(17.4, 32.0, 52.0), v(20.4, 27.6, 59.0)],
            &mut rng,
            Drift { n: 4, size: [3.6, 2.4], r: 0.95, end: 5.4, ang: -90.0 },
        ),
        drift(
            cfg,
            &[v(6.4, 30.8, 14.0), v(11.0, 33.6, 20.0), v(16.0, 34.0, 27.0), v(18.7, 33.2, 36.4)],
            &mut rng,
            Drift { n: 3, size: [4.2, 2.6], r: 0.95, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(15.0, 27.6, 3.4), v(19.0, 31.0, 8.0), v(22.0, 30.6, 15.0), v(21.4, 25.6, 23.6)],
            &mut rng,
            Drift { n: 3, size: [4.2, 2.8], r: 1.05, end: 0.0, ang: 0.0 },
        ),
        curl(cfg, v(-22.6, -24.0, PH + 1.0), 7.4, 90.0, 1.0),
        curl(cfg, v(-22.6, 23.0, PH + 1.0), 6.8, 90.0, 0.95),
        curl(cfg, v(-13.0, 35.8, PH + 0.4), 6.0, 0.0, 0.9),
        curl(cfg, v(14.0, -35.8, PH + 0.6), 6.4, 180.0, 0.9),
    ];
    let lim = bx(-LX, LX, -LY, LY, 0.0, 220.0);
    let ground = &union(&ground) ^ &lim;
    let upper = gallery(cfg, &mut rng);

    let (h, n, over, bow, t) = (23.0, 8, 1.7, 1.22, 2.7);
    let mut jt = Joints::new();
    let rf = gable_roof(cfg, R, ZW, h, &mut rng, n, over, bow, t, (0, 0.0), &mut jt);
    let rf = fade_gable(cfg, &rf, R, ZW, h, &mut rng, n, over, bow, [20.0, 12.0], 9.0, &jt, t);
    let (xc, zr) = ((R[0] + R[1]) / 2.0, ZW + h + over);
    let roof = union(&[
        rf,
        crystal_row(cfg, [xc, R[2] + 2.4], [xc, 11.0], zr + 0.6, &mut rng, 11, [3.0, 7.4], [0.9, 1.35], 0.3),
        star_finial(cfg, xc, R[2] - 0.1, zr + 0.6, 2.8, 2.5),
        drift(
            cfg,
            &[v(xc, 13.0, zr - 0.6), v(xc + 0.6, 19.4, zr + 1.0), v(xc + 2.2, 25.4, zr + 4.2), v(xc - 0.4, 30.4, zr + 8.6)],
            &mut rng,
            Drift { n: 5, size: [4.8, 2.6], r: 1.15, end: 5.6, ang: -90.0 },
        ),
    ]);
    // the front to -Y
    let place = |m: &Manifold| (m ^ &lim).rotate(0.0, 0.0, 90.0);
    filled(vec![("library", place(&ground)), ("gallery", place(&upper)), ("roof", place(&roof))])
}
