//! Goblinoid War Camp (#189), batch 5: Fighting Pit (#203), 3x3. A round arena 51 mm across inside a bank of earth that is
//! lined with logs. In front the way in, under a beast's skull; round the pit ledges and benches for the crowd over a rim of
//! spikes; in the back corners a cell for the beast, behind a gate, and the chief's box on a crib of timber. Pieces: `base`
//! and `gate`, a grate that slides up and out between its posts.
//!
//! The beast that the chief kept in the cell is a goose, and it has won. It stands in the pit on the shield of the goblins'
//! champion with the champion's sword in its bill; the champion has fled up to the rim. One goblin had bet on the goose.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{M3, linspace, rot, v};
use crate::kits::goose;
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::place::Local;
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::filled;
use crate::kits::village::{
    G, bx, chain, cone, cyl, cyl_y, diff, field, hull, on_face, prism_on, relief_slab, solid, sphere, torus, union,
};
use crate::kits::village_base::barrel;
use crate::kits::village_props::{ladder, skull};
use crate::kits::war::{
    DEEP, Mud, PH, banner, beast_skull, boards, clan_mark, cleaver, iron_plate, log, mud, put, round_shield, stake, tie, trophy_pole, tusk,
};
use crate::kits::war_goblin::goblin_head;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, SQRT_2};

/// Half side of the plate, and of the bank without its boards.
const C: f64 = 1.5 * G;
const B: f64 = 37.3;
/// Radius of the hole in the bank, and of the circle on which the logs of its lining stand.
const HOLE: f64 = 26.6;
const LINING: f64 = 26.9;
/// Height of the ledge round the pit, and of the chief's box.
const LEDGE: f64 = 13.0;
const DECK: f64 = 26.0;
/// Half width of the way in.
const WAY: f64 = 10.0;
/// Chief's box: from here to B in x and y. Its floor reaches in to this radius.
const BOX: f64 = 10.6;
const FRONT: f64 = 20.4;
/// The gate: distance from the middle of the pit, half width of the opening and of the slot, half thickness of the slot, and
/// its lower edge. The gate has 0.3 mm of room on every side.
const GATE: f64 = 28.0;
const OPEN: f64 = 9.0;
const SLOT: [f64; 3] = [11.2, 1.3, 1.6];
/// The cell: where its room begins, half its width, and the height of its wall.
const CELL: [f64; 3] = [31.2, 11.2, 23.0];
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Where the goose stands, and the top of the shield under its feet.
const VICTOR: [f64; 2] = [0.0, 13.0];
const SHIELD: f64 = PH + 1.1;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(203);
    let base = base(cfg, rng);
    filled(vec![("base", base), ("gate", to_corner(&gate(cfg)))])
}

/// From the frame of the cell (x across it, y away from the pit, whose middle is the origin) to the back left corner.
fn to_corner(m: &Manifold) -> Manifold {
    m.rotate(0.0, 0.0, 45.0)
}

/// Angle in degrees between two directions.
fn apart(a: f64, b: f64) -> f64 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-18.4, 18.4, -18.4, 18.4], [-WAY, WAY, -38.0, -18.0]],
        ruts: &[],
        prints: &[
            [-3.0, -33.0, 88.0, 4.6], [3.2, -27.6, 94.0, 4.6], [-6.4, -14.0, 40.0, 4.6], [-1.0, -8.6, 70.0, 4.6], [8.0, -3.6, 200.0, 5.0],
            [2.6, 1.6, 230.0, 5.0], [12.4, 6.6, 160.0, 5.0], [-11.6, 9.0, -40.0, 6.4], [-6.0, 4.2, -44.0, 6.4], [-16.6, 12.6, -48.0, 6.4],
            [-14.0, -4.0, 100.0, 4.6], [5.0, 14.0, 20.0, 4.6], [16.0, -9.6, 130.0, 4.6],
        ],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground), bank(cfg, rng)];
    parts.push(lining(cfg, rng));
    parts.push(spikes(cfg, rng));
    parts.extend(way_in(cfg, rng));
    parts.extend(cell(cfg, rng).iter().map(to_corner));
    parts.extend(chiefs_box(cfg, rng));
    parts.extend(crowd(cfg, rng));
    parts.extend(remains(cfg, rng));
    parts.extend(victory(cfg));
    let slot = bx(-SLOT[0], SLOT[0], GATE - SLOT[1], GATE + SLOT[1], SLOT[2], 90.0);
    &diff(&union(&parts), &[to_corner(&slot)]) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// Room of the cell, open at the top.
fn cell_room() -> Manifold {
    let [near, w, _] = CELL;
    // corner of the room at x = -35.2, y = 35.2
    let far = 35.2 * SQRT_2;
    prism_on(&[[-w, near], [w, near], [w, far - w], [0.0, far], [-w, far - w]], 0.0, 60.0, M3::ID, v(0.0, 0.0, 0.0))
}

/// What the gate opens: from the pit to the room.
fn gateway() -> Manifold {
    bx(-OPEN, OPEN, 19.0, CELL[0] + 0.8, 0.0, 60.0)
}

/// Bank of earth, boarded outside, with the pit, the way in and the cell cut out of it.
fn bank(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let step = cfg.vox(cfg.pick(0.6, 0.85));
    let line: Vec<f64> = linspace(-B, B, (2.0 * B / step) as usize + 1).collect();
    let k = [0.0; 4].map(|_: f64| rng.uniform(0.0, 6.0));
    let earth = relief_slab(&line, &line, 0.5, |x, y| {
        LEDGE - 0.1 + 0.14 * (0.9 * x + k[0]).sin() + 0.14 * (0.8 * y + 0.4 * x + k[1]).sin() + 0.1 * (1.9 * x - 1.3 * y + k[2]).sin()
    });
    let mut out = vec![earth];
    for face in ["front", "back", "left", "right"] {
        out.push(on_face(&boards(cfg, [-B, B], [DEEP, LEDGE + 0.6], rng, [0.3, 0.6], false), face, 2.0 * B, 2.0 * B));
    }
    let hole = cyl(0.0, 0.0, 0.0, HOLE, 60.0, cfg.seg(160));
    diff(&union(&out), &[hole, bx(-WAY, WAY, -40.0, -20.0, 0.0, 60.0), to_corner(&cell_room()), to_corner(&gateway())])
}

/// Upright logs round the pit, of uneven height; under the chief's box they reach its floor.
fn lining(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let n = 70;
    let mut out = Vec::new();
    for i in 0..n {
        let deg = 360.0 * i as f64 / n as f64;
        if apart(deg, 270.0) < 23.5 || apart(deg, 135.0) < 21.5 {
            continue;
        }
        let (s, c) = deg.to_radians().sin_cos();
        let top = if apart(deg, 45.0) < 21.5 {
            DECK - 1.0
        } else if apart(deg, 225.0) < 24.0 || apart(deg, 315.0) < 24.0 {
            // a base stands on the ledge here
            LEDGE - rng.uniform(0.2, 0.7)
        } else {
            LEDGE + rng.uniform(0.2, 1.6)
        };
        let r = 1.25;
        out.push(log(cfg, v(LINING * c, LINING * s, DEEP), v(LINING * c, LINING * s, top), r, rng));
    }
    union(&out)
}

/// Rim of spikes: over the pit where the crowd stands in the corners, upright elsewhere.
fn spikes(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let n = 50;
    let mut out = Vec::new();
    for i in 0..n {
        let deg = 360.0 * (i as f64 + 0.5) / n as f64;
        if apart(deg, 270.0) < 27.0 || apart(deg, 135.0) < 27.0 || apart(deg, 45.0) < 24.0 {
            continue;
        }
        let (s, c) = deg.to_radians().sin_cos();
        let p = |r: f64, z: f64| v(r * c, r * s, z);
        let low = apart(deg, 225.0) < 24.0 || apart(deg, 315.0) < 24.0;
        out.push(if low || i % 2 == 0 {
            stake(cfg, p(27.4, 7.4), p(23.6, LEDGE - 0.2), 0.95)
        } else {
            stake(cfg, p(28.3, LEDGE - 2.0), p(27.2, LEDGE + rng.uniform(5.0, 7.0)), 1.05)
        });
    }
    union(&out)
}

/// The way in: logs along its sides, a gate of two posts with a beast's skull on the beam, and a ladder to the ledge.
fn way_in(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        for i in 0..5 {
            let (x, y) = (q * (WAY + 0.6), -36.2 + 2.4 * i as f64);
            out.push(log(cfg, v(x, y, DEEP), v(x, y, LEDGE + rng.uniform(-0.4, 1.0)), 1.25, rng));
        }
        let x = q * 11.8;
        out.push(log(cfg, v(x, -35.2, DEEP), v(x, -35.2, 38.4), 1.8, rng));
        out.push(tie(cfg, v(x, -35.2, 36.4), v(1.0, 0.0, 0.0), 1.75));
        out.push(tie(cfg, v(x, -35.2, 24.0), v(0.0, 0.0, 1.0), 1.75));
        for (x, h) in [(6.4, 4.6), (9.2, 5.4), (13.8, 4.8)] {
            out.push(stake(cfg, v(q * x, -35.2, 36.6), v(q * (x + 0.8), -35.6, 38.0 + h), 0.9));
        }
        // skulls hang at the posts, a clan mark on the boards beside them
        out.push(horned_skull(cfg, x, -36.6, 26.0, 1.7, 0.0, true));
        out.push(on_face(&clan_mark(cfg, if q < 0.0 { 0 } else { 2 }, 3.6).translate(q * 22.0, -0.4, 7.4), "front", 2.0 * B, 2.0 * B));
        out.push(on_face(&iron_plate(cfg, 6.0, 4.6, rng).translate(q * 31.0, -0.3, 6.0), "front", 2.0 * B, 2.0 * B));
        let y = -35.4;
        out.push(stake(cfg, v(q * 17.0, y, LEDGE - 2.0), v(q * 17.0, y, LEDGE + 11.0), 1.0));
        out.push(skull(cfg, q * 17.0, y - 0.2, LEDGE + 9.0, 3.0, q * 10.0));
    }
    out.push(log(cfg, v(-15.4, -35.2, 36.2), v(15.2, -35.2, 36.6), 1.7, rng));
    out.push(beast_skull(cfg, 3.6).translate(0.0, -31.6, 36.9));
    out.push(bx(-1.4, 1.4, -34.6, -31.9, 36.6, 39.8));
    out.push(ladder(cfg, [6.0, -30.6, Z - 0.3], [9.2, -30.6, LEDGE + 0.4], 5.0, 4, 0.8, 0.65, 2.6));
    out
}

/// The beast's cell in its own frame: a palisade round it, the posts between which the gate slides, straw, bones, a chain.
fn cell(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [_, w, top] = CELL;
    let far = 35.2 * SQRT_2;
    // a stake every 2.3 mm along the middle of the wall
    let line = [[w + 1.1, 32.4], [w + 1.1, far - w + 0.45], [0.0, far + 1.55]];
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        for (i, l) in line.windows(2).enumerate() {
            let (dx, dy) = (l[1][0] - l[0][0], l[1][1] - l[0][1]);
            let n = (dx.hypot(dy) / 2.3).round() as usize;
            for j in 0..n + i {
                let t = j as f64 / n as f64;
                let (x, y) = (q * (l[0][0] + dx * t), l[0][1] + dy * t);
                out.push(stake(cfg, v(x, y, LEDGE - 3.0), v(x + rng.uniform(-0.3, 0.3), y, top + rng.uniform(1.0, 3.6)), 1.3));
            }
            // a rail outside
            let p = |[x, y]: [f64; 2]| v(q * x, y, LEDGE + 5.4);
            out.push(log(cfg, p(l[0]) + v(q * 0.9, 0.0, 0.0), p(l[1]) + v(q * 0.9, 0.0, 0.0), 0.95, rng));
        }
        // posts before and behind the slot, joined over it at the sides
        for y in [GATE - 3.0, GATE + 3.0] {
            out.push(log(cfg, v(q * 11.0, y, DEEP), v(q * 11.0, y, 38.0), 2.0, rng));
            out.push(tie(cfg, v(q * 11.0, y, 35.9), v(1.0, 0.0, 0.0), 1.75));
        }
        for z in [18.0, 33.4] {
            out.push(log(cfg, v(q * 12.7, GATE - 4.8, z), v(q * 12.7, GATE + 4.8, z + 0.2), 1.2, rng));
        }
        out.push(bx(q * 12.6 - 1.2, q * 12.6 + 1.2, GATE - 2.0, GATE + 4.6, DEEP, LEDGE));
        out.push(tusk(cfg, &[v(q * 11.4, GATE - 3.0, 37.0), v(q * 12.8, GATE - 3.6, 41.0), v(q * 11.6, GATE - 4.0, 44.6)], 1.0));
    }
    for y in [GATE - 3.0, GATE + 3.0] {
        out.push(log(cfg, v(-14.0, y, 35.9), v(14.0, y, 36.1), 1.6, rng));
    }
    out.push(horned_skull(cfg, 0.0, GATE - 4.4, 34.6, 2.3, 0.0, true));
    // straw with bones in it, and a ring in the wall with a chain and an empty collar
    out.push(sphere(1.0, cfg.seg(28)).scale(6.4, 4.0, 1.5).translate(0.0, 41.4, PH - 0.2));
    for _ in 0..12 {
        let (a, d) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.2, 0.9));
        let p = v(5.6 * d * a.cos(), 41.4 + 3.4 * d * a.sin(), PH + 1.35 * (1.0 - d * d).sqrt() - 0.3);
        let e = rng.uniform(0.0, PI);
        let half = v(1.7 * e.cos(), 1.7 * e.sin(), 0.0);
        out.push(chain(&[p - half, p + half], &[cfg.pick(0.38, 0.52)], 8));
    }
    out.push(bone(cfg, v(-3.0, 39.4, PH + 0.9), v(0.4, 38.6, PH + 0.6), 0.65));
    out.push(skull(cfg, 3.0, 39.6, PH + 1.7, 3.0, 20.0));
    let r = cfg.pick(0.42, 0.55);
    out.push(torus(1.2, r, 8, 20).rotate(0.0, 90.0, 0.0).translate(w - 0.4, 36.0, 11.0));
    let links = [v(w - 0.4, 36.0, 9.8), v(w - 0.9, 36.2, 6.4), v(w - 1.4, 36.6, 3.2), v(w - 3.2, 37.0, PH + 0.2), v(5.8, 36.2, PH + 0.2)];
    out.push(chain(&links, &[r], 8));
    for l in links.windows(2) {
        for t in [0.2, 0.6] {
            let p = l[0].lerp(l[1], t);
            out.push(sphere(cfg.pick(0.72, 0.85), 10).translate(p[0], p[1], p[2]));
        }
    }
    out.push(torus(1.7, cfg.pick(0.5, 0.65), 8, 24).translate(4.2, 35.6, PH + 0.3));
    out
}

/// The grate in the frame of the cell, in its slot: seven bars with points, four cross bars, scars of claws, a ring to lift it.
fn gate(cfg: &Cfg) -> Manifold {
    let (w, t, z0) = (SLOT[0] - 0.3, SLOT[1] - 0.3, SLOT[2]);
    let b = 0.85;
    let mut out = Vec::new();
    for (i, x) in linspace(-9.6, 9.6, 7).enumerate() {
        let top = [26.6, 27.4, 26.2, 27.8, 26.8, 27.2, 26.4][i];
        out.push(bx(x - b, x + b, GATE - t, GATE + t, z0 + 2.6, top));
        out.push(hull(&[
            bx(x - b, x + b, GATE - t, GATE + t, z0 + 2.58, z0 + 2.62),
            bx(x - 0.4, x + 0.4, GATE - 0.45, GATE + 0.45, z0, z0 + 0.02),
        ]));
    }
    for (z, k) in [(6.0, 0.25), (12.6, -0.3), (19.2, 0.2), (25.0, -0.15)] {
        // crooked: one end higher than the other
        let end = |x: f64, z: f64| bx(x - 0.02, x + 0.02, GATE - 0.65, GATE + 0.65, z - 0.9, z + 0.9);
        out.push(hull(&[end(-w + 0.02, z - k), end(w - 0.02, z + k)]));
        for x in linspace(-8.0, 8.0, 6) {
            for q in [-1.0, 1.0] {
                out.push(sphere(0.5, 10).scale(1.0, 0.7, 1.0).translate(x, GATE + q * 0.6, z + k * x / w));
            }
        }
    }
    let ring = torus(2.0, 0.8, 12, cfg.seg(28)).rotate(90.0, 0.0, 0.0).translate(0.0, GATE, 29.2);
    let scars = [-1.0, 0.0, 1.0].map(|k| {
        let p = |x: f64, z: f64| v(x + 1.5 * k, GATE + t, z);
        chain(&[p(-4.6, 18.0), p(-1.6, 14.6)], &[0.32], 8)
    });
    let room = bx(-w, w, GATE - t, GATE + t, z0, 60.0);
    diff(&(&union(&[union(&out), ring]) ^ &room), &scars)
}

/// The chief's box in the back right corner: a crib of timber with a floor that juts out over the pit, a throne in the
/// corner, a fence, banners and a ladder.
fn chiefs_box(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (mid, w) = ((BOX + B) / 2.0, B - BOX);
    let mut crib = vec![bx(BOX, B, BOX, B, 0.5, DECK - 1.4)];
    for (face, z0) in [("front", LEDGE - 1.0), ("left", LEDGE - 1.0), ("back", LEDGE), ("right", LEDGE)] {
        let m = boards(cfg, [-w / 2.0, w / 2.0], [z0, DECK - 1.6], rng, [0.3, 0.6], false);
        crib.push(on_face(&m, face, w, w).translate(mid, mid, 0.0));
    }
    let mut out = vec![diff(&union(&crib), &[cyl(0.0, 0.0, 0.0, HOLE, 60.0, cfg.seg(160))])];
    // the part over the pit rises at 45 degrees from the lining
    let rise = HOLE + 0.4 - FRONT;
    let jut = bx(BOX, B, BOX, B, DECK - 1.3 - rise, DECK - 1.2);
    out.push(diff(&jut, &[cone(0.0, 0.0, DECK - 1.4 - rise, HOLE + 0.5, FRONT, rise + 0.1, cfg.seg(160)), cyl(0.0, 0.0, 0.0, FRONT, 60.0, cfg.seg(160))]));
    let n = 8;
    let pitch = w / n as f64;
    let planks: Vec<Manifold> = (0..n)
        .map(|i| {
            let y = BOX + pitch * i as f64;
            let g = cfg.pick(0.18, 0.25);
            bx(BOX - rng.uniform(0.0, 0.7), B + 0.3, y + g, y + pitch - g, DECK - 1.6, DECK + rng.uniform(-0.12, 0.08))
        })
        .collect();
    out.push(diff(&union(&planks), &[cyl(0.0, 0.0, 0.0, FRONT - 0.3, 60.0, cfg.seg(160))]));
    for deg in [32.0, 45.0, 58.0] {
        let (s, c) = f64::to_radians(deg).sin_cos();
        let p = |r: f64, z: f64| v(r * c, r * s, z);
        out.push(log(cfg, p(26.4, 14.6), p(21.6, DECK - 1.6), 1.1, rng));
    }
    // fence of stakes on the two outer sides
    let e = 36.5;
    for i in 0..11 {
        let u = BOX + 1.0 + 2.5 * i as f64;
        let h = rng.uniform(8.0, 11.0);
        out.push(stake(cfg, v(u, e, DECK - 3.0), v(u, e, DECK + h), 1.25));
        if i < 10 {
            let h = rng.uniform(8.0, 11.0);
            out.push(stake(cfg, v(e, u, DECK - 3.0), v(e, u, DECK + h), 1.25));
        }
    }
    out.push(log(cfg, v(BOX, e - 0.9, DECK + 5.0), v(B, e - 0.9, DECK + 5.3), 0.8, rng));
    out.push(log(cfg, v(e - 0.9, BOX, DECK + 5.3), v(e - 0.9, B, DECK + 5.0), 0.8, rng));
    out.push(throne(cfg, rng).rotate(0.0, 0.0, -45.0).translate(33.2, 33.2, DECK));
    for (x, y, k) in [(33.2, 11.8, 1), (21.0, 35.9, 0)] {
        out.push(log(cfg, v(x, y, DECK - 4.0), v(x, y, DECK + 25.0), 1.05, rng));
        out.push(sphere(1.4, 16).translate(x, y, DECK + 25.4));
        out.push(banner(cfg, 6.6, 13.0, k, rng).translate(x, y - 1.7, DECK + 23.6));
    }
    out.push(ladder(cfg, [6.6, 33.0, LEDGE - 0.6], [9.8, 33.0, DECK], 5.0, 4, 0.8, 0.65, 3.0));
    let hang = |m: Manifold, u: f64, z: f64| on_face(&m.translate(u, -0.3, z), "front", w, w).translate(mid, mid, 0.0);
    out.push(hang(round_shield(cfg, 3.2), 8.6, 19.4));
    // on the outer sides: marks, iron and shields
    for (face, u, z) in [("right", 24.0, 17.6), ("back", -24.0, 17.6)] {
        out.push(on_face(&clan_mark(cfg, 1, 4.4).translate(u, -0.4, z), face, 2.0 * B, 2.0 * B));
    }
    for (face, u, z) in [("right", 32.0, 9.0), ("back", -15.0, 10.0), ("back", -32.0, 8.0)] {
        out.push(on_face(&iron_plate(cfg, 6.4, 5.0, rng).translate(u, -0.3, z), face, 2.0 * B, 2.0 * B));
    }
    out
}

/// Seat of the chief, facing -Y, 6 mm wide, on the origin.
fn throne(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![bx(-3.0, 3.0, -2.2, 2.8, -0.6, 3.6)];
    out.push(boards(cfg, [-3.0, 3.0], [0.0, 3.4], rng, [0.3, 0.6], false).translate(0.0, -2.2, 0.0));
    out.push(sphere(1.0, cfg.seg(24)).scale(2.9, 2.1, 0.8).translate(0.0, -0.4, 3.7));
    out.push(bx(-2.6, 2.6, 1.4, 2.8, 3.0, 12.6));
    out.push(boards(cfg, [-2.6, 2.6], [3.6, 12.6], rng, [0.3, 0.6], false).translate(0.0, 1.4, 0.0));
    out.push(horned_skull(cfg, 0.0, 1.6, 12.0, 1.7, 0.0, true));
    for q in [-1.0, 1.0] {
        out.push(bone(cfg, v(q * 2.9, 1.8, 6.4), v(q * 2.9, -2.0, 6.2), 0.7));
        out.push(bone(cfg, v(q * 2.9, -2.0, 6.2), v(q * 2.8, -1.9, 3.0), 0.7));
        out.push(tusk(cfg, &[v(q * 2.4, 2.2, 9.0), v(q * 4.6, 1.8, 11.6), v(q * 4.8, 1.4, 15.4)], 0.85));
    }
    union(&out)
}

/// For the crowd: benches in two steps on both sides, a cask and a trophy pole at the back, marks on the outside.
fn crowd(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (q, y0, y1) in [(-1.0, -11.0, 11.0), (1.0, -12.0, 5.6)] {
        let row = |x: f64, z: f64, r: f64, rng: &mut Rng| log(cfg, v(q * x, y0, z), v(q * x, y1, z + 0.2), r, rng);
        out.push(row(31.9, LEDGE + 0.9, 1.4, rng));
        out.push(bx((q * 34.0).min(q * 37.2), (q * 34.0).max(q * 37.2), y0 + 0.6, y1 - 0.6, LEDGE - 1.0, LEDGE + 2.6));
        out.push(row(35.4, LEDGE + 2.9, 1.5, rng));
    }
    // left on the benches: a helmet of bone, a mug, a purse
    out.push(skull(cfg, -35.4, 4.0, LEDGE + 5.0, 2.8, 80.0));
    out.push(cyl(35.4, -6.0, LEDGE + 3.8, 1.0, 2.6, cfg.seg(20)));
    out.push(torus(0.8, cfg.pick(0.38, 0.52), 8, 16).rotate(90.0, 0.0, 0.0).translate(36.3, -6.0, LEDGE + 5.3));
    out.push(sphere(1.0, 16).scale(1.0, 1.1, 1.2).translate(35.2, 0.4, LEDGE + 5.0));
    out.push(barrel(cfg, -6.4, 33.4, LEDGE - 0.5, 2.7, 7.0));
    out.push(put(&trophy_pole(cfg, 25.0, rng), 0.0, 34.4, LEDGE - 1.0, 0.0));
    for (face, u, z, k) in [("left", 0.0, 7.0, 1), ("left", 22.0, 7.2, 2), ("right", -4.0, 7.0, 0), ("back", 4.0, 7.2, 2)] {
        out.push(on_face(&clan_mark(cfg, k, 3.8).translate(u, -0.4, z), face, 2.0 * B, 2.0 * B));
    }
    for (face, u, z) in [("left", -14.0, 6.4), ("left", 11.0, 6.0), ("right", -22.0, 6.4), ("right", 10.0, 6.6), ("back", 18.0, 6.2), ("back", 30.0, 8.0)] {
        out.push(on_face(&iron_plate(cfg, 6.2, 4.8, rng).translate(u, -0.3, z), face, 2.0 * B, 2.0 * B));
    }
    out
}

/// In the pit, near its wall: what is left of earlier fights.
fn remains(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        skull(cfg, 21.6, -10.4, PH + 0.9, 3.0, -60.0),
        skull(cfg, -22.8, 1.0, PH + 0.9, 2.8, 70.0),
        // a sword nobody picked up, flat on the ground, and a broken shield
        cleaver(cfg, 12.0).rotate(90.0, 0.0, 28.0).translate(-16.6, -13.4, PH + 0.2),
        round_shield(cfg, 3.0).rotate(-90.0, 0.0, 0.0).translate(18.6, 11.6, PH - 0.2),
    ];
    for (x, y, a) in [(23.0, 1.0, 85.0), (-12.0, -20.6, 20.0), (-21.4, -7.0, 110.0), (3.0, 23.0, 5.0), (12.0, -20.0, -25.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.9;
        out.push(bone(cfg, v(x, y, PH + 0.3) - d, v(x, y, PH + 0.3) + d, 0.6));
    }
    for (x, y, r) in [(24.2, 5.6, 1.3), (-3.4, 24.4, 1.4), (-24.0, -4.0, 1.2)] {
        out.push(rock(cfg, x, y, PH + 0.1, r, rng, 0.8, 0.2));
    }
    out
}

/// The end of the fight: the goose in the pit, the champion on the rim behind it, the winner of the bet on the right-hand
/// bench, feathers on the ground, and an egg in the straw of the cell.
fn victory(cfg: &Cfg) -> Vec<Manifold> {
    let [x, y] = VICTOR;
    let mut out = vec![
        // the shield lies on its face
        round_shield(cfg, 3.7).rotate(90.0, 0.0, 0.0).translate(x, y, SHIELD - 1.6),
        gander(cfg),
        // between the upright spikes at 82.8 and 97.2 degrees
        champion(cfg).translate(0.0, 27.2, 14.6),
        put(&winner(cfg), 35.4, -2.8, LEDGE + 5.5, -90.0),
        to_corner(&sphere(1.0, cfg.seg(24)).scale(1.25, 0.95, 0.95).rotate(0.0, 0.0, 25.0).translate(-1.6, 42.4, PH + 1.75)),
    ];
    for (x, y, a) in [(-7.6, 7.4, 30.0), (6.8, 5.0, 160.0), (-4.6, 19.4, 75.0)] {
        let quill = chain(&[v(-2.6, 0.0, 0.0), v(1.4, 0.0, 0.1)], &[cfg.pick(0.32, 0.45)], 8);
        let vane = sphere(1.0, cfg.seg(20)).scale(1.7, 0.75, cfg.pick(0.4, 0.5)).translate(0.3, 0.0, 0.0);
        out.push(put(&union(&[quill, vane]), x, y, PH + 0.15, a));
    }
    out
}

/// The goose on the shield, 13 mm high, its wings 21 mm wide and 17 mm high, the sword across its bill.
fn gander(cfg: &Cfg) -> Manifold {
    let turn = rot(0.0, 0.0, -10.0);
    let k = Local::new(v(VICTOR[0], VICTOR[1], SHIELD - 0.1), turn, 1.35);
    let mut ops = goose::trunk(cfg, &k);
    ops.push(add(k.vine(&[[0.0, -1.7, 4.2], [0.0, -2.6, 5.8], [0.0, -2.6, 7.6], [0.0, -3.0, 9.2]], &[1.05, 0.8, 0.68, 0.66]), 0.3));
    let h = Local::new(k.p(0.0, -3.2, 9.4), turn, k.s);
    ops.extend(goose::head(cfg, &h, 24.0));
    for q in [-1.0, 1.0] {
        ops.extend(goose::spread_wing(cfg, &k, q));
    }
    // the grip lies between the halves of the bill, the blade points to the goose's left with its edge down
    let grip = h.p(0.0, -1.45, -0.15);
    let sword = cleaver(cfg, 11.0).rotate(0.0, 0.0, 180.0).translate(0.0, 0.0, -1.9).rotate(0.0, 90.0, -10.0);
    union(&[solid(field(cfg, &ops, cfg.pick(0.22, 0.3), 0.8)), sword.translate(grip[0], grip[1], grip[2])])
}

/// The champion of the goblins, who sits on the logs of the rim with its knees drawn up and holds on to a spike on either
/// side. Faces -Y, 7 mm high; the origin is in its hips.
fn champion(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.2, 0.3), v(0.0, 0.0, 3.6)], &[1.4, 1.2], s),
        cone(0.0, 0.2, -2.1, 1.7, 1.4, 2.6, s),
        goblin_head(cfg, false, [v(2.4, 0.7, -0.6), v(3.0, 0.9, -1.5)]).translate(0.0, -0.7, 5.5),
        // one shoulder in iron, with a spike
        e([-1.4, 0.0, 3.8], [1.05, 1.0, 0.85]),
        chain(&[v(-1.6, 0.0, 4.2), v(-2.3, 0.2, 5.3)], &[0.55, cfg.pick(0.35, 0.5)], 10),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, 0.0, 0.3), v(q * 1.5, -2.3, 2.5), v(q * 1.3, -2.2, 0.2)], &[0.85, 0.72, 0.6], s));
        out.push(e([q * 1.3, -2.7, -0.2], [0.7, 1.15, 0.55]));
        let hand = v(q * 3.45, 0.0, 2.5);
        out.push(chain(&[v(q * 1.3, 0.0, 3.6), v(q * 2.9, -1.3, 3.2), hand], &[0.65, 0.58, 0.55], s));
        out.push(e([hand[0], hand[1], hand[2]], [0.95, 0.95, 0.65]));
    }
    union(&out)
}

/// The goblin that bet on the goose: it sits on the upper bench with its feet on the lower one, laughs, holds up a coin and
/// keeps its other hand on the purse. Faces -Y, 8 mm high; the origin is in its hips.
fn winner(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let (purse, fist) = (v(-2.7, -0.3, 0.6), v(2.1, -2.7, 7.2));
    let mut out = vec![
        chain(&[v(0.0, 0.0, 0.2), v(0.0, -0.3, 3.9)], &[1.4, 1.2], s),
        cone(0.0, 0.0, -1.3, 1.8, 1.4, 1.8, s),
        goblin_head(cfg, true, [v(2.5, 0.4, 0.5), v(3.3, 0.7, 1.1)]).translate(0.0, -0.9, 6.2),
        chain(&[v(-1.3, -0.3, 3.7), v(-2.7, 0.1, 2.5), purse], &[0.65, 0.58, 0.55], s),
        e([purse[0], purse[1], purse[2]], [0.8, 0.8, 0.6]),
        chain(&[v(1.3, -0.3, 3.7), v(2.2, -2.0, 4.6), fist], &[0.65, 0.58, 0.55], s),
        e([fist[0], fist[1], fist[2]], [0.72, 0.72, 0.72]),
        cyl_y(fist[0], fist[2] + 1.2, 1.05, fist[1] - cfg.pick(0.35, 0.5), fist[1] + cfg.pick(0.35, 0.5), cfg.seg(24)),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, -0.2, 0.0), v(q * 1.3, -2.7, 0.2), v(q * 1.2, -3.1, -2.4)], &[0.85, 0.72, 0.6], s));
        out.push(e([q * 1.2, -3.5, -2.9], [0.7, 1.15, 0.55]));
    }
    union(&out)
}
