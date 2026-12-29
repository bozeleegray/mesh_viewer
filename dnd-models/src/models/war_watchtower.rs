//! Goblinoid War Camp (#189), batch 7: Rickety Watchtower (#209), 2x2. Four stolen beams lean 8 degrees to the right and
//! are held by two shores and a heap of stones. Open ground floor with walls of scrap and a cart wheel; a deck at 36 mm
//! with a hoist and a bucket on a rope; a second deck at 68 mm with an alarm gong and a mast. A ladder leads up to each.
//! The decks are level. Pieces: `base`; `top`, the upper deck, which lifts off.
//!
//! The tower is built upright on the origin and then sheared: `lean`. Units mm, Z up, front = -Y.
use crate::geom::v;
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::steppe_camp::{bucket, rock, sack, wheel};
use crate::kits::underdark::filled;
use crate::kits::village::{G, at, bx, diff, make_room, on_face, rod, union};
use crate::kits::village_props::{crow, ladder, rope_coil, skull};
use crate::kits::war::{DEEP, Mud, PH, banner, clan_mark, iron_plate, log, mud, round_shield, stake, tie};
use crate::kits::war_defense::{decking, gong, pickets, plank_wall, within};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Lean: mm to the right for 1 mm of height, and where the axis stands at z = 0.
const K: f64 = 0.14;
const X0: f64 = -6.0;
/// Distance of the legs from the axis, and the half side of the decks.
const LEG: f64 = 15.0;
const E: f64 = 16.6;
/// Tops of the decks, and the seat of the upper one.
const LOWER: f64 = 36.4;
const SEAT: f64 = 65.6;
const UPPER: f64 = 68.0;
/// Inner half side of the ring under the seat, and the hatch over the upper ladder: x0, x1, y0, y1.
const RING: f64 = 13.8;
const HATCH: [f64; 4] = [6.0, 13.0, 8.4, 14.5];
/// Place of the lower ladder, and of the hoist.
const LADDER_X: f64 = -7.5;
const HOIST_Y: f64 = -4.0;

fn lean(m: &Manifold) -> Manifold {
    m.transform(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, K, 0.0, 1.0, X0, 0.0, 0.0])
}

/// Where a point of the upright tower ends up.
fn axis(z: f64) -> f64 {
    X0 + K * z
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(209);
    let mut pieces = vec![("base", base(cfg, rng)), ("top", top(cfg, rng))];
    make_room(&mut pieces, "top", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-18.0, 6.0, -12.0, 12.0]],
        ruts: &[],
        prints: &[
            [-4.4, -23.0, 95.0, 3.4], [-7.8, -19.0, 84.0, 3.4], [-4.6, -14.6, 92.0, 3.4], [-7.4, -9.6, 88.0, 3.4], [12.6, -9.0, 20.0, 3.4],
            [17.4, 3.0, 100.0, 3.4], [16.0, 8.6, 84.0, 3.4], [-4.0, 21.0, 185.0, 3.4], [2.6, 22.0, 176.0, 3.4],
        ],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, G, G, rng, &ground), lean(&union(&frame(cfg, rng)))];
    parts.extend(yard(cfg, rng));
    within(&union(&parts), G, G, &[])
}

/// Legs, walls, lower deck and ladders, upright.
fn frame(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (x, y) in [(-LEG, -LEG), (LEG, -LEG), (LEG, LEG), (-LEG, LEG)] {
        // each leg is pieced together from two beams
        out.push(log(cfg, v(x, y, DEEP), v(x, y, 41.0), 1.9, rng));
        out.push(log(cfg, v(x, y, 39.0), v(x, y, SEAT - 2.4), 1.85, rng));
        out.push(tie(cfg, v(x, y, 48.0), v(0.0, 0.0, 1.0), 1.9));
    }
    // ground floor: walls on the left and at the back, crossed braces on the right, open in front
    let side = 2.0 * (LEG + 1.0);
    let hang = |m: &Manifold, face: &str, u: f64, z: f64| on_face(&m.translate(u, -0.9, z), face, side, side);
    out.push(on_face(&plank_wall(cfg, [-LEG, LEG], [DEEP, 23.0], rng), "left", side, side));
    out.push(on_face(&plank_wall(cfg, [-LEG, 2.0], [DEEP, 17.0], rng), "back", side, side));
    out.push(on_face(&plank_wall(cfg, [1.8, LEG], [DEEP, 11.0], rng), "back", side, side));
    out.push(on_face(&pickets(cfg, [-14.0, 1.4], 17.0, rng), "back", side, side));
    out.push(wheel(cfg, -LEG - 2.4, 2.0, 8.6, 5.4, 8));
    out.push(hang(&clan_mark(cfg, 1, 3.0), "left", 9.6, 17.6));
    out.push(hang(&iron_plate(cfg, 5.6, 5.0, rng), "left", 10.0, 7.6));
    out.push(hang(&iron_plate(cfg, 6.4, 5.0, rng), "back", -8.0, 10.4));
    out.push(log(cfg, v(LEG + 1.4, -14.4, 5.0), v(LEG + 1.4, 14.4, 30.0), 1.2, rng));
    out.push(log(cfg, v(LEG + 1.0, 14.4, 6.0), v(LEG + 1.0, -14.4, 29.0), 1.2, rng));
    out.push(tie(cfg, v(LEG + 1.2, 0.0, 17.5), v(0.0, 1.0, 1.0), 1.6));
    for q in [-1.0, 1.0] {
        out.push(log(cfg, v(q * LEG, -LEG - 1.2, 22.0), v(q * 6.0, -LEG - 0.6, 33.4), 1.1, rng));
    }

    // lower deck, 30 mm over the ground
    for q in [-LEG, LEG] {
        out.push(log(cfg, v(q, -E - 0.6, 33.7), v(q, E + 0.4, 33.7), 1.4, rng));
        out.push(log(cfg, v(-E - 0.4, q, 33.8), v(E + 0.6, q, 33.8), 1.4, rng));
    }
    out.push(log(cfg, v(0.0, -LEG, 33.9), v(0.0, LEG, 33.9), 1.3, rng));
    out.push(decking(cfg, [-E, E], [-E, E], LOWER, rng));
    out.extend(breastwork(cfg, rng, LOWER, [10.0, 9.0, 9.4, 8.6]));
    let on = |m: &Manifold, face: &str, u: f64, z: f64| on_face(&m.translate(u, -0.9, z), face, 2.0 * E, 2.0 * E);
    out.push(on(&round_shield(cfg, 3.0), "front", -9.0, 41.0));
    out.push(on(&clan_mark(cfg, 0, 3.0), "front", 0.4, 41.0));
    out.push(on(&iron_plate(cfg, 6.0, 5.0, rng), "front", 9.4, 40.6));
    out.push(on(&iron_plate(cfg, 6.4, 4.8, rng), "left", -6.0, 40.4));
    out.push(on(&round_shield(cfg, 2.7), "left", 6.4, 40.6));
    out.push(on(&clan_mark(cfg, 2, 2.8), "right", 7.6, 40.6));
    out.push(on(&round_shield(cfg, 2.7), "back", -8.0, 40.4));

    // the ladders: outside at the back, and inside up to the ring
    out.push(ladder(cfg, [LADDER_X, 23.6, 1.4], [LADDER_X, E + 0.3, LOWER], 5.6, 9, 0.7, 0.6, 3.6));
    out.push(ladder(cfg, [9.5, 7.0, LOWER - 0.6], [9.5, RING - 0.3, SEAT - 0.6], 5.0, 8, 0.7, 0.6, 0.6));

    // upper storey: a brace on three sides, beams, and the flat ring that the top stands on
    let brace = |a, b, rng: &mut Rng| log(cfg, a, b, 1.15, rng);
    out.push(brace(v(-LEG, -LEG - 1.2, 46.0), v(LEG, -LEG - 1.2, 61.5), rng));
    out.push(brace(v(LEG, LEG + 1.2, 46.0), v(-LEG, LEG + 1.2, 61.5), rng));
    out.push(brace(v(-LEG - 1.2, LEG, 46.0), v(-LEG - 1.2, -LEG, 61.5), rng));
    for q in [-LEG, LEG] {
        out.push(log(cfg, v(q, -E, 61.9), v(q, E, 61.9), 1.4, rng));
        out.push(log(cfg, v(-E, q, 61.9), v(E, q, 61.9), 1.4, rng));
    }
    let r = RING + 2.6;
    out.push(&bx(-r, r, -r, r, SEAT - 3.4, SEAT) - &bx(-RING, RING, -RING, RING, SEAT - 6.0, SEAT + 1.0));

    // arm of the hoist
    let z = LOWER + 9.4;
    out.push(log(cfg, v(LEG - 2.0, HOIST_Y, z), v(LEG + 5.4, HOIST_Y, z), 1.15, rng));
    out.push(log(cfg, v(E, HOIST_Y, LOWER + 1.6), v(LEG + 4.2, HOIST_Y, z - 0.4), 0.9, rng));
    out.push(tie(cfg, v(LEG + 4.6, HOIST_Y, z), v(1.0, 0.0, 0.0), 1.15));
    out
}

/// Plank walls round the lower deck, whose top is at z: heights at the front, back, left and right. A gap at the back lets
/// the ladder through.
fn breastwork(cfg: &Cfg, rng: &mut Rng, z: f64, h: [f64; 4]) -> Vec<Manifold> {
    let (e, w) = (E - 0.2, 2.0 * E);
    let mut out = Vec::new();
    // on the back face u = -x
    let gap = [-LADDER_X - 3.9, -LADDER_X + 3.9];
    for (face, ends, h) in [
        ("front", [-e, e], h[0]),
        ("back", [-e, gap[0]], h[1]),
        ("back", [gap[1], e], h[1]),
        ("left", [-e, e], h[2]),
        ("right", [-e, e], h[3]),
    ] {
        out.push(on_face(&plank_wall(cfg, ends, [z - 1.8, z + h], rng), face, w, w));
    }
    out.push(on_face(&pickets(cfg, [-10.0, 10.0], z + h[0], rng), "front", w, w));
    out
}

/// What stands on the ground, and the rope with its bucket, which hangs plumb.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let z = PH - 0.3;
    let mut out = Vec::new();
    // shores against the lean, each with a stone at its foot
    for q in [-1.0, 1.0] {
        let y = q * (LEG - 1.4);
        out.push(log(cfg, v(22.6, y, DEEP), v(LEG + axis(28.0) - 0.4, y, 28.0), 1.5, rng));
        out.push(rock(cfg, 23.0, y + q * 2.6, 2.6, 1.8, rng, 0.85, 0.1));
        out.push(rock(cfg, 20.6, y - q * 2.8, 2.4, 1.5, rng, 0.85, 0.1));
        // stones that weigh down the feet on the other side
        for (dx, dy, r) in [(-1.6, 4.0, 2.6), (2.6, 4.4, 2.1), (-2.0, 0.2, 2.0)] {
            let x = axis(2.0) - LEG + dx;
            out.push(rock(cfg, x.max(r - G + 0.3), q * (LEG + dy), 2.4, r, rng, 0.85, 0.1));
        }
    }
    let x = axis(LOWER + 9.4) + LEG + 4.6;
    out.push(bucket(cfg, x, HOIST_Y, z, 2.6, 5.0));
    out.push(rod(v(x, HOIST_Y, z + 6.4), v(x, HOIST_Y, LOWER + 9.4), cfg.pick(0.6, 0.8), 12));
    out.push(rope_coil(cfg, 17.0, 3.4, z, 2.8, 2));
    out.push(sack(cfg, 13.6, -21.0, z, 20.0, 0.95));
    out.push(sack(cfg, 14.4, -17.6, z, 200.0, 0.85));
    out.push(skull(cfg, 4.0, -22.6, PH + 0.8, 2.6, 20.0));
    out.push(horned_skull(cfg, 8.6, 21.6, z, 1.6, 170.0, true));
    for (x, y, a) in [(-14.0, -22.4, 20.0), (1.0, -18.6, 120.0), (14.6, 20.6, 60.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.4;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    for x in [-19.4, -15.0, -10.4] {
        out.push(stake(cfg, v(x, -21.0, DEEP), v(x + 0.4, -23.8, PH + rng.uniform(7.4, 9.6)), 0.95));
    }
    out
}

/// The upper deck with a lip inside the ring, its breastwork, the gong and the mast.
fn top(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = E - 0.2;
    let w = 2.0 * E;
    let lip = RING - 0.35;
    let [hx0, hx1, hy0, hy1] = HATCH;
    let mut floor = vec![
        bx(-e, e, -e, e, SEAT, UPPER - 0.8),
        decking(cfg, [-E, E], [-E, E], UPPER, rng),
        &bx(-lip, lip, -lip, lip, SEAT - 2.1, SEAT + 0.4) - &bx(1.6 - lip, lip - 1.6, 1.6 - lip, lip - 1.6, SEAT - 3.0, SEAT + 1.0),
    ];
    let mut out = Vec::new();
    for (face, h) in [("front", 9.0), ("back", 6.4), ("left", 4.0), ("right", 7.6)] {
        floor.push(on_face(&plank_wall(cfg, [-e, e], [SEAT, UPPER + h], rng), face, w, w));
    }
    let hatch = [bx(hx0, hx1, hy0, hy1, SEAT - 4.0, UPPER + 12.0), bx(hx0 - 0.4, hx1 + 0.4, hy0, hy1, SEAT - 4.0, SEAT)];
    out.push(diff(&union(&floor), &hatch));
    let hang = |m: &Manifold, face: &str, u: f64, z: f64| on_face(&m.translate(u, -0.9, z), face, w, w);
    out.push(on_face(&pickets(cfg, [-9.0, 13.0], UPPER + 9.0, rng), "front", w, w));
    out.push(on_face(&pickets(cfg, [-13.0, 9.0], UPPER + 7.6, rng), "right", w, w));
    out.push(hang(&banner(cfg, 7.0, 9.0, 1, rng), "front", 0.0, UPPER + 7.6));
    out.push(hang(&round_shield(cfg, 2.9), "front", 9.6, UPPER + 3.4));
    out.push(hang(&iron_plate(cfg, 5.6, 5.0, rng), "front", -9.6, UPPER + 3.4));
    out.push(hang(&iron_plate(cfg, 6.4, 5.0, rng), "right", -7.0, UPPER + 2.6));
    out.push(hang(&clan_mark(cfg, 0, 2.9), "right", 5.0, UPPER + 2.8));
    out.push(hang(&round_shield(cfg, 2.7), "back", 5.0, UPPER + 1.8));
    out.push(hang(&clan_mark(cfg, 2, 2.6), "back", -6.0, UPPER + 2.0));

    // corner posts; the front left one and a second post carry the gong, the back left one is the mast
    let (c, bar) = (LEG, UPPER + 16.0);
    out.push(log(cfg, v(c, -c, SEAT + 0.4), v(c, -c, UPPER + 12.0), 1.5, rng));
    out.push(horned_skull(cfg, c, -c, UPPER + 11.6, 1.7, 20.0, true));
    out.push(log(cfg, v(c, c, SEAT + 0.4), v(c, c, UPPER + 10.0), 1.5, rng));
    out.push(crow(cfg, c, c, UPPER + 9.9, 215.0));
    for y in [-c, -1.0] {
        out.push(log(cfg, v(-c, y, SEAT + 0.4), v(-c, y, bar + 1.6), 1.4, rng));
        out.push(tie(cfg, v(-c, y, bar), v(0.0, 0.0, 1.0), 1.4));
    }
    out.push(log(cfg, v(-c, -c - 1.6, bar), v(-c, 0.8, bar), 1.0, rng));
    out.push(at(&gong(cfg, 4.2).rotate(0.0, 0.0, -90.0), v(-c, -8.0, bar - 0.4)));
    out.push(stake(cfg, v(-c, c, SEAT + 0.4), v(-c, c, UPPER + 30.0), 1.4));
    out.push(banner(cfg, 8.0, 12.0, 0, rng).translate(-c, c - 0.7, UPPER + 25.0));
    out.push(tie(cfg, v(-c, c, UPPER + 25.0), v(0.0, 0.0, 1.0), 1.4));
    within(&lean(&union(&out)), G, G, &[])
}
