//! Floating Gaming House (#1525), 4x2: a broad barge with a gaming hall of two storeys, moored at a landing on log cribs.
//! Galleries with railings run round both storeys; the upper one stands on turned posts and is reached by a ladder at the
//! stern. In the hall: a stage with a curtain and footlights, three card tables with a hand dealt, and a wheel of fortune. Upstairs: a
//! dice table, a bar with bottles and a strongbox. The sign with dice hangs on the upper gallery, and two pennants fly
//! from the ridge. Two rats have a hand of their own on the lower gallery. Pieces: barge, upper, roof, gangplank.
use crate::geom::v;
use crate::kits::desert::rug;
use crate::kits::gothic_trades::curtain;
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, cabinet, coil, crate_box, mooring_post, shelf_load};
use crate::kits::underdark::{chest, filled, stool};
use crate::kits::village::{Opening, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, prism_on, rod, sphere, union};
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, planks as boards, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Deck of the barge and its outline (x0, x1, half width).
const DK: f64 = 12.5;
const X0: f64 = -49.4;
const X1: f64 = 35.0;
const HALF: f64 = 22.0;
/// The hall: middle in x, outside, height of a storey's walls.
const CX: f64 = -7.25;
const W: f64 = 62.0;
const D: f64 = 30.0;
const H: f64 = 33.5;
const Z0: f64 = DK - 0.5;
const Z1: f64 = Z0 + H;
/// Upper storey: gallery floor, its outline, height and head of its walls.
const FLOOR_1: f64 = Z1 + 2.0;
const U0: f64 = -48.6;
const U1: f64 = 34.2;
const UY: f64 = 21.0;
const H1: f64 = 35.0;
const Z2: f64 = Z1 + H1;
/// Hatch of the ladder in the upper gallery: x0, x1, y0, y1.
const HATCH: [f64; 4] = [-46.4, -39.8, -1.0, 9.0];
/// Edge of the landing.
const STAGE: f64 = 40.8;

fn barge() -> Manifold {
    let scow = |off: f64| {
        hull(&[
            bx(X0 + off, X1 - off, -HALF + off, HALF - off, 8.0, DK),
            bx(X0 + 6.0 + off, X1 - 6.0 - off, -HALF + 1.6 + off, HALF - 1.6 - off, 0.5 + off, 1.0 + off),
        ])
    };
    let core = scow(0.35);
    let strakes: Vec<Manifold> = [4.2, 6.2, 8.2].map(|z| &bx(-60.0, 60.0, -30.0, 30.0, z - 0.2, z + 0.2) - &core).to_vec();
    let rub = hull(&[
        bx(X0, X1, -HALF, HALF, DK - 2.6, DK - 0.2),
        bx(X0 - 0.6, X1 + 0.6, -HALF - 0.6, HALF + 0.6, DK - 2.0, DK - 0.2),
    ]);
    // deck planks along the barge
    let seams: Vec<Manifold> = arange(-HALF + 3.4, HALF - 1.0, 3.4).into_iter().map(|y| bx(X0 + 1.0, X1 - 1.0, y - 0.17, y + 0.17, DK - 0.35, DK + 1.0)).collect();
    diff(&union(&[diff(&scow(0.0), &strakes), rub]), &seams)
}

/// Turned post from the deck to the frieze.
fn column(cfg: &Cfg, x: f64, y: f64, top: f64) -> Manifold {
    let s = cfg.seg(24);
    union(&[
        cyl(x, y, DK - 0.2, 0.95, top - DK + 0.2, s),
        bx(x - 1.25, x + 1.25, y - 1.25, y + 1.25, DK - 0.2, DK + 1.2),
        cone(x, y, DK + 9.0, 0.95, 1.3, 0.8, s),
        cone(x, y, DK + 9.8, 1.3, 0.95, 0.8, s),
        // capital, flaring at 45 degrees
        cone(x, y, top - 1.6, 0.95, 2.0, 1.1, s),
        cyl(x, y, top - 0.55, 2.0, 0.55, s),
    ])
}

/// Posts and railing of the lower gallery with the frieze that joins the heads of the posts. The way to the gangplank is open.
fn lower_gallery(cfg: &Cfg) -> Manifold {
    let (xs, y) = ([-47.0, -31.2, -15.2, 0.8, 16.8, 32.8], 19.8);
    let top = Z1 - 2.6;
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        parts.extend(xs.map(|x| column(cfg, x, s * y, top + 0.1)));
        parts.extend([xs[0], xs[5]].map(|x| column(cfg, x, s * 6.6, top + 0.1)));
        parts.push(railing(cfg, [xs[0], s * y], [xs[5], s * y], DK, 9.0));
        parts.push(railing(cfg, [xs[5], s * 6.6], [xs[5], s * y], DK, 9.0));
    }
    parts.push(railing(cfg, [xs[0], -y], [xs[0], y], DK, 9.0));
    let ring = |a: f64, z0: f64, z1: f64| bx(xs[0] - a, xs[5] + a, -y - a, y + a, z0, z1);
    parts.push(&ring(1.1, top, Z1 - 0.15) - &ring(-1.1, top - 1.0, Z1 + 1.0));
    // a row of drops along the frieze
    let r = cfg.pick(0.9, 1.0);
    for s in [-1.0, 1.0] {
        let n = 20;
        for k in 0..n {
            let x = xs[0] + 1.6 + (xs[5] - xs[0] - 3.2) * k as f64 / (n - 1) as f64;
            let [y0, y1] = if s < 0.0 { [-y - 1.6, -y - 0.9] } else { [y + 0.9, y + 1.6] };
            parts.push(cyl_y(x, top + 1.25, r, y0, y1, cfg.seg(20)));
        }
        let n = 9;
        for k in 0..n {
            let q = -y + 1.8 + (2.0 * y - 3.6) * k as f64 / (n - 1) as f64;
            let [x0, x1] = if s < 0.0 { [xs[0] - 1.6, xs[0] - 0.9] } else { [xs[5] + 0.9, xs[5] + 1.6] };
            parts.push(cyl_x(q, top + 1.25, r, x0, x1, cfg.seg(20)));
        }
    }
    union(&parts)
}

/// Round card table with three stools, the first at `turn` degrees, a hand on the table before each, a deck and the stakes.
fn card_table(cfg: &Cfg, turn: f64) -> Manifold {
    let (h, s) = (7.4, cfg.seg(32));
    let mut parts = vec![
        cyl(0.0, 0.0, -0.1, 1.9, 0.9, s),
        cyl(0.0, 0.0, 0.0, 0.9, h - 0.5, s),
        cone(0.0, 0.0, h - 2.4, 0.9, 2.4, 1.5, s),
        cyl(0.0, 0.0, h - 1.0, 4.2, 1.0, s),
        &cyl(0.0, 0.0, h - 0.2, 4.2, 0.6, s) - &cyl(0.0, 0.0, h - 1.0, 3.5, 3.0, s),
        bx(-0.7, 0.7, -0.5, 0.5, h - 0.1, h + 0.7),
    ];
    let card = cfg.pick(0.3, 0.45);
    for k in 0..3 {
        let a = turn + 120.0 * k as f64;
        let mut seat = vec![stool(cfg, 6.4, 0.0, 0.0, 4.6, 1.6)];
        for (j, b) in [-1.0, 1.0].into_iter().enumerate() {
            seat.push(bx(2.0, 3.2, b * 0.75 - 0.6, b * 0.75 + 0.6, h - 0.1, h + card + 0.15 * j as f64));
        }
        parts.push(union(&seat).rotate(0.0, 0.0, a));
        // coins
        let c = (a + 60.0).to_radians();
        parts.push(cyl(2.3 * c.cos(), 2.3 * c.sin(), h - 0.1, cfg.pick(0.5, 0.6), 0.6 + 0.4 * k as f64, 16));
    }
    union(&parts)
}

/// Wheel of fortune on a stand, 19 mm high, its face toward -Y: eight fields between raised spokes, pegs on the rim, a pointer.
fn fortune_wheel(cfg: &Cfg) -> Manifold {
    let (r, zc, s) = (6.6, 10.6, cfg.seg(64));
    let mut parts = vec![
        cyl_y(0.0, zc, r, -0.7, 0.7, s),
        &cyl_y(0.0, zc, r, -1.3, 0.0, s) - &cyl_y(0.0, zc, r - 1.0, -2.0, 0.5, s),
        cyl_y(0.0, zc, 1.3, -1.9, 1.6, cfg.seg(24)),
    ];
    let w = cfg.pick(0.35, 0.5);
    for k in 0..8 {
        let a = 45.0 * k as f64 + 22.5;
        parts.push(bx(0.0, r - 0.5, -1.2, 0.0, -w, w).rotate(0.0, a, 0.0).translate(0.0, 0.0, zc));
        let (sn, c) = ((a + 22.5) * PI / 180.0).sin_cos();
        // every second field carries a boss
        if k % 2 == 0 {
            parts.push(cyl_y(4.0 * c, zc + 4.0 * sn, 0.9, -1.15, 0.0, cfg.seg(16)));
        }
        if !cfg.fdm {
            let b = (a * PI / 180.0).sin_cos();
            parts.push(cyl_y((r - 0.5) * b.1, zc + (r - 0.5) * b.0, 0.32, -1.9, 0.0, 12));
        }
    }
    // stand behind it: two legs that meet at the axle, a foot, and an upright with the pointer
    for e in [-1.0, 1.0] {
        parts.push(hull(&[bx(e * 5.6 - 0.8, e * 5.6 + 0.8, 0.6, 2.4, -0.1, 0.6), bx(e * 0.6 - 0.8, e * 0.6 + 0.8, 0.6, 2.4, zc, zc + 0.6)]));
        parts.push(bx(e * 5.6 - 1.1, e * 5.6 + 1.1, -2.0, 3.0, -0.1, 0.9));
    }
    parts.push(bx(-0.8, 0.8, 0.6, 2.4, zc, zc + r + 2.2));
    parts.push(hull(&[bx(-1.2, 1.2, -1.6, 2.4, zc + r + 1.6, zc + r + 2.6), bx(-0.4, 0.4, -1.6, 2.4, zc + r - 0.1, zc + r + 0.1)]));
    union(&parts)
}

/// The hall on the deck: walls, stage, tables, wheel.
fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pane = |u: f64| window(u, 10.0, 6.0, 13.0, false);
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![pane(-24.0), pane(-13.4), doorway(0.0, 0.5, 12.0, 30.5, ""), pane(13.4), pane(24.0)]),
        ("back", vec![pane(-24.0), pane(-12.0), pane(0.0), pane(12.0), pane(24.0)]),
        ("left", vec![]),
        ("right", vec![doorway(0.0, 0.5, 12.0, 30.5, "both")]),
    ];
    // inner side of the end wall behind the stage
    let xw = CX - W / 2.0 + T;
    let z = DK - 0.1;
    let mut parts = vec![
        walls(cfg, W, D, H, &faces, "plank", rng, 0.0, 0.0, T, -1.0).translate(CX, 0.0, Z0),
        // stage: boards, a step, the curtain on its rail, footlights
        boards(-11.5, 11.5, 0.0, 3.0, -9.0, 0.1, true, 2.9, 0.3).rotate(0.0, 0.0, 90.0).translate(xw, 0.0, z),
        bx(xw + 8.9, xw + 11.0, -3.0, 3.0, z, DK + 1.5),
        curtain(cfg, -10.4, 10.4, 0.0, 21.0).rotate(0.0, 0.0, 90.0).translate(xw + 1.5, 0.0, DK + 2.9),
        cyl_y(xw + 1.5, DK + 24.0, cfg.pick(0.9, 1.1), -12.8, 12.8, cfg.seg(16)),
        card_table(cfg, 90.0).translate(-18.0, -5.0, DK),
        card_table(cfg, 270.0).translate(-9.4, 5.6, DK),
        card_table(cfg, 90.0).translate(12.6, -5.0, DK),
        fortune_wheel(cfg).translate(10.6, 9.6, DK),
        barrel(cfg, 20.4, 9.6, z, 2.0, 4.8),
    ];
    for k in 0..5 {
        parts.push(cone(xw + 8.0, -8.0 + 4.0 * k as f64, DK + 2.8, 0.9, 0.55, 1.5, cfg.seg(16)));
    }
    // the sign on the end wall, by the ladder
    let sign = trade_sign(cfg, 18.0, 8.0, Emblem::Dice).rotate(0.0, 0.0, -90.0);
    parts.push(sign.translate(CX - W / 2.0 + 0.05, 0.0, DK + 13.0));
    union(&parts)
}

/// Landing of planks on a crib at the right edge of the plate, level with the wharf.
fn landing(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x1, y) = (49.8, 24.2);
    let z = DECK - 0.1;
    union(&[
        crib(cfg, [STAGE, x1, -y, y], [true; 4], rng),
        planks(cfg, STAGE, x1, -y, y, [true, true], rng),
        mooring_post(cfg, 45.4, 18.6, DECK + 6.5),
        mooring_post(cfg, 45.4, -18.6, DECK + 6.5),
        // to the corner posts of the lower gallery
        mooring_line(cfg, [44.2, 18.7, DECK + 2.6], [33.4, 19.8, DK + 4.5], 1.2),
        mooring_line(cfg, [44.2, -18.7, DECK + 2.6], [33.4, -19.8, DK + 4.5], 1.2),
        crate_box(cfg, 45.6, 11.6, z, 5.0, 6.0),
        barrel(cfg, 45.2, -11.6, z, 2.2, 5.2),
        coil(cfg, 47.2, -7.0, z, 2.2, 2),
    ])
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pane = |u: f64| window(u, 13.0, 6.0, 11.0, false);
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![pane(-25.0), doorway(-13.0, 2.0, 11.0, 30.0, ""), pane(0.0), pane(12.0), pane(24.0)]),
        ("back", vec![pane(-24.0), pane(-12.0), pane(0.0), pane(12.0), pane(24.0)]),
        ("left", vec![doorway(8.0, 2.0, 11.0, 30.0, "")]),
        ("right", vec![pane(-7.0), pane(7.0)]),
    ];
    let storey = &walls(cfg, W, D, H1, &faces, "plank", rng, 0.0, 0.0, T, 2.0) - &floorboards(W, D, 2.0, T, 3.2);
    let hall = bx(CX - W / 2.0 - 1.2, CX + W / 2.0 + 1.2, -D / 2.0 - 1.2, D / 2.0 + 1.2, 0.0, 100.0);
    let gaps: Vec<Manifold> = arange(U0 + 3.6, U1 - 1.0, 3.6)
        .into_iter()
        .map(|x| &bx(x - 0.17, x + 0.17, -UY - 1.0, UY + 1.0, FLOOR_1 - 0.35, FLOOR_1 + 1.0) - &hall)
        .collect();
    // the slab leaves out the inside, whose floor belongs to the storey
    let slab = &bx(U0, U1, -UY, UY, Z1, FLOOR_1) - &bx(CX - W / 2.0 + 0.5, CX + W / 2.0 - 0.5, -D / 2.0 + 0.5, D / 2.0 - 0.5, 0.0, 100.0);
    let [hx0, hx1, hy0, hy1] = HATCH;
    let slab = &diff(&slab, &gaps) - &bx(hx0, hx1, hy0, hy1, Z1 - 1.0, FLOOR_1 + 1.0);
    let (a, b, y) = (U0 + 1.1, U1 - 1.1, UY - 1.1);
    let z = FLOOR_1 - 0.1;
    let t = cfg.pick(0.8, 1.1);
    // dice table: a tray with a rim on two trestle feet
    let dice = union(&[
        &bx(-9.0, 9.0, -4.0, 4.0, 5.6, 8.6) - &bx(-8.0, 8.0, -3.0, 3.0, 6.8, 10.0),
        bx(-7.0, -5.0, -3.2, 3.2, -0.1, 5.7),
        bx(5.0, 7.0, -3.2, 3.2, -0.1, 5.7),
        bx(-7.6, -4.4, -3.7, 3.7, -0.1, 0.9),
        bx(4.4, 7.6, -3.7, 3.7, -0.1, 0.9),
        bx(-0.6, 0.6, -0.6, 0.6, 6.7, 7.9).rotate(0.0, 0.0, 20.0).translate(3.0, 0.8, 0.0),
        bx(-0.6, 0.6, -0.6, 0.6, 6.7, 7.9).rotate(0.0, 0.0, 55.0).translate(5.2, -1.0, 0.0),
        cyl(-5.0, 0.6, 6.7, 0.7, 1.4, 16),
        cyl(-3.2, 1.4, 6.7, 0.7, 0.9, 16),
    ]);
    union(&[
        storey.translate(CX, 0.0, Z1),
        slab,
        lip_frame(W, D, 0.0, 3.0, T, 1.6, 0.0).translate(CX, 0.0, Z1 + 0.05),
        railing(cfg, [a, -y], [b, -y], FLOOR_1, 9.0),
        railing(cfg, [a, y], [b, y], FLOOR_1, 9.0),
        railing(cfg, [a, -y], [a, y], FLOOR_1, 9.0),
        railing(cfg, [b, -y], [b, y], FLOOR_1, 9.0),
        trade_sign(cfg, 26.0, 9.6, Emblem::Dice).translate(CX + 6.0, -UY + 0.2, Z1 + 0.3),
        dice.translate(-10.0, 1.0, FLOOR_1),
        stool(cfg, -10.0, -6.0, FLOOR_1, 4.6, 1.6),
        stool(cfg, -21.6, 1.0, FLOOR_1, 4.6, 1.6),
        rug(cfg, -34.0, -25.0, -6.0, 6.0, FLOOR_1),
        // the bar: counter, stools, and bottles on the wall behind it
        boards(3.0, 20.0, z, FLOOR_1 + 7.6, 3.0, 5.4, true, 2.4, 0.3),
        bx(2.4, 20.6, 2.2, 6.0, FLOOR_1 + 7.5, FLOOR_1 + 8.6),
        stool(cfg, 7.0, -0.4, FLOOR_1, 5.4, 1.5),
        stool(cfg, 12.0, -0.6, FLOOR_1, 5.4, 1.5),
        cabinet(cfg, 3.0, 20.0, 9.6, 12.7, z, 12.0, &[4.4, 8.2], "y1"),
        shelf_load(cfg, &[4.8, 7.4, 10.0, 12.6, 15.2, 17.8], 11.0, FLOOR_1 + 4.3, rng),
        shelf_load(cfg, &[5.4, 8.0, 10.6, 13.2, 15.8], 11.0, FLOOR_1 + 8.1, rng),
        shelf_load(cfg, &[4.8, 7.4, 10.0, 12.6, 15.2, 17.8], 11.0, FLOOR_1 + 11.9 + t, rng),
        chest(cfg, 16.4, -9.8, FLOOR_1, 180.0, 7.0, 4.2, 3.8),
        chest(cfg, -20.0, 9.8, FLOOR_1, 0.0, 6.0, 4.0, 3.4),
    ])
}

/// Gangplank from the deck, between the posts of the gallery, over the edge of the landing: it rests on both.
fn gangplank(cfg: &Cfg) -> Manifold {
    let (xa, xb) = (30.6, 44.0);
    let slope = (DECK + 0.05 - DK - 0.05) / (STAGE - xa);
    let (za, zb, t) = (DK + 0.05, DK + 0.05 + slope * (xb - xa), 1.5);
    let profile = |x0: f64, x1: f64, lo: f64, hi: f64| {
        let at = |x: f64| za + slope * (x - xa);
        [[x0, at(x0) + lo], [x1, at(x1) + lo], [x1, at(x1) + hi], [x0, at(x0) + hi]]
    };
    let turned = |poly: &[[f64; 2]], y0: f64, y1: f64| prism_on(poly, y0, y1, AXZ, v(0.0, 0.0, 0.0));
    let mut parts = vec![turned(&[[xa, za], [xb, zb], [xb, zb + t], [xa, za + t]], -4.4, 4.4)];
    for x in arange(xa + 1.8, xb - 1.0, 2.6) {
        parts.push(turned(&profile(x - 0.5, x + 0.5, t - 0.2, t + cfg.pick(0.5, 0.7)), -4.0, 4.0));
    }
    let seams: Vec<Manifold> = [-1.5, 1.5].map(|y| turned(&profile(xa - 1.0, xb + 1.0, t - 0.3, t + 0.05), y - 0.17, y + 0.17)).to_vec();
    parts[0] = diff(&parts[0], &seams);
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1525);
    let rng = &mut rng;
    let r = cfg.pick(0.35, 0.5);
    let barge = union(&[
        water(cfg, 4.0, 2.0, &[[33.0, -20.6, 2.0], [33.0, 20.6, 2.0]], 1525),
        barge(),
        hall(cfg, rng),
        lower_gallery(cfg),
        landing(cfg, rng),
        // to the upper gallery
        ladder(cfg, [-43.1, -11.6, DK - 0.2], [-43.1, 4.6, Z1 - 0.9], 4.0, 7, 0.7, 0.55, 0.0),
        // the rats' own game: a crate, two cards, a coin
        crate_box(cfg, 10.0, -17.3, DK - 0.1, 2.6, 0.0),
        bx(8.9, 9.7, -17.8, -16.8, DK + 2.0, DK + 2.2 + r),
        bx(10.3, 11.1, -18.4, -17.4, DK + 2.0, DK + 2.2 + r),
        cyl(10.6, -16.6, DK + 2.0, 0.5, 0.8, 16),
        rat(cfg, 4.4, -17.3, DK, 0.0, 0.95),
        rat(cfg, 15.6, -17.3, DK, 180.0, 0.95),
    ]);
    let upper = upper(cfg, rng);
    let vent = [window(0.0, Z2 + 3.4, 5.0, 5.0, false)];
    let (roof, info) = gable_roof(cfg, W, D, Z2, rng, 45.0, "shingle", 2.5, 2.0, T, "plank", Some(&vent), None, 3.0, None);
    // a finial and a pennant at either end of the ridge
    let mut top = vec![roof];
    for x in [-27.0, 20.0] {
        top.push(pennant(cfg, 15.0).translate(x, 0.0, info.ridge_top + 1.6));
    }
    top.push(union(&[
        cone(0.0, 0.0, -0.4, 1.8, 0.9, 2.4, cfg.seg(24)),
        sphere(1.9, cfg.seg(24)).translate(0.0, 0.0, 3.2),
        rod(v(0.0, 0.0, 4.4), v(0.0, 0.0, 7.0), cfg.r_haft(0.5), 12),
    ])
    .translate(-3.0, 0.0, info.ridge_top + 1.6));
    let roof = union(&top).translate(CX, 0.0, 0.0);
    filled(vec![("barge", barge), ("upper", upper), ("roof", roof), ("gangplank", gangplank(cfg))])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
