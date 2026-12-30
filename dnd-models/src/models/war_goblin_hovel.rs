//! Goblinoid War Camp (#189), batch 2: Goblin Hovel Cluster (#193), 2x2. Three scrap huts round an alley 18 mm wide: the
//! back one has a cover of stitched hides, the two in front lean on it, one under an overturned boat, the other under a
//! lean-to of planks and iron, and a bridge of ropes and planks joins their roofs over the alley. The doors are 20 to 22 mm
//! high, for Small figures. Pieces: `base`, with a rat spit and two heaps of junk; `roof`, the hides, which lift off the
//! back hut.
//!
//! A goblin has taken command of the overturned boat: it sits astride the keel in a captain's hat, looks for land through a
//! spyglass and rows in the air. Its mate hangs over the rail of the rope bridge, seasick. They have dropped anchor.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, v};
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::sewer::rat;
use crate::kits::steppe_camp::{rock, sack};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, chain, cone, cyl_y, diff, hull, make_room, on_face, prism, rod, sphere, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::{crow, skull};
use crate::kits::war::{
    DEEP, Gap, Mood, Mud, PH, Roof, boards, clan_mark, cleaver, goblin_head, iron_plate, log, mud, put, round_shield, sleeping_place,
    spear, stake, timber_walls,
};
use crate::kits::war_goblin::{boat, hollowed, junk_heap, pot, rope_bridge};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half side of the plate.
const C: f64 = G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Back hut: half width and half depth (outer faces), y of its center, height of its walls.
const W: f64 = 15.4;
const D: f64 = 15.0;
const YC: f64 = 6.6;
const ZW: f64 = 37.5;
/// Front huts: half width and half depth, distance of their centers from the middle, y of their centers.
const FW: f64 = 6.5;
const FD: f64 = 7.9;
const FX: f64 = 17.3;
const FY: f64 = -15.9;
/// Height of their walls: under the boat, and at the low edge of the lean-to.
const ZB: f64 = 25.6;
const ZL: f64 = 25.6;
/// Rise of the lean-to from its outer edge to the alley.
const RISE: f64 = 6.5;

const ROOF: Roof = Roof { hw: W, hl: D, z1: ZW, t: T, over: 1.4 };

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(193);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-W, W, YC - D, YC + D]],
        ruts: &[],
        prints: &[
            [-2.2, -22.6, 84.0, 3.4], [1.6, -19.0, 98.0, 3.4], [-1.6, -14.8, 82.0, 3.4], [2.0, -11.0, 96.0, 3.4], [-1.4, -3.6, 88.0, 3.4],
            [6.4, -17.6, 20.0, 3.2], [-6.2, -13.6, 170.0, 3.2], [2.4, 1.6, 60.0, 3.2],
        ],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    parts.push(back_hut(cfg, rng).translate(0.0, YC, 0.0));
    let leaning = [(boat_hut(cfg, rng), FX), (plank_hut(cfg, rng), -FX)];
    for (hut, x) in &leaning {
        parts.push(lean(hut).translate(*x, FY, 0.0));
    }
    // from the high edge of the lean-to to the gunwale of the boat
    let (a, b) = (v(-FX + FW + 0.6, -17.4, ZL + RISE + 1.2), v(FX - FW - 0.9, -17.4, ZB + 3.2));
    parts.push(rope_bridge(cfg, a, b, 5.4, 1.4, 4.4, rng));
    // over the front rail, between two of the ropes that carry it
    parts.push(seasick_mate(cfg).translate(-3.2, -19.4, 35.05));
    parts.push(anchor(cfg));
    parts.extend(yard(cfg, rng));
    &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// A front hut leaned 3 degrees back against the big one.
fn lean(m: &Manifold) -> Manifold {
    const K: f64 = 0.05;
    m.transform(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, K, 1.0, 0.0, -K * PH, 0.0])
}

/// The largest hut, without its roof: two beds and a table made from a cask and a stolen shield.
fn back_hut(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gaps = [
        ("front", vec![Gap::door(0.0, 12.0, 22.0)]),
        ("back", vec![Gap::slit(3.0, 17.0)]),
        ("left", vec![Gap::slit(2.4, 19.0)]),
        ("right", vec![Gap::slit(-3.0, 16.0)]),
    ];
    let mut parts = vec![timber_walls(cfg, 2.0 * W, 2.0 * D, ZW, rng, &gaps, &[13.0])];
    let mut hang = |m: Manifold, face: &str, u: f64, z: f64| {
        parts.push(on_face(&m.translate(u, -0.9, z), face, 2.0 * W, 2.0 * D));
    };
    hang(clan_mark(cfg, 1, 3.4), "front", 0.0, 32.6);
    hang(iron_plate(cfg, 5.6, 4.6, rng), "back", -8.0, 25.0);
    hang(round_shield(cfg, 2.8), "back", 9.4, 27.4);
    hang(clan_mark(cfg, 0, 3.6), "back", -8.4, 7.4);
    hang(iron_plate(cfg, 5.0, 5.6, rng), "back", 9.0, 7.6);
    hang(iron_plate(cfg, 6.4, 4.4, rng), "left", -7.0, 27.0);
    hang(clan_mark(cfg, 2, 3.4), "left", 9.0, 26.0);
    hang(clan_mark(cfg, 0, 3.4), "right", -9.4, 26.4);
    hang(iron_plate(cfg, 5.4, 5.0, rng), "right", 7.0, 25.6);
    // inside: loot on the walls. Seen from inside, u = x on the back wall, y on the left one, -y on the right one
    let mut inside = |m: Manifold, face: &str, u: f64, z: f64| {
        let m = m.translate(u, -0.4, z).rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        parts.push(on_face(&m, face, 2.0 * W, 2.0 * D));
    };
    inside(round_shield(cfg, 2.6), "back", 7.0, 20.0);
    inside(horned_skull(cfg, 0.0, -1.1, 0.0, 1.5, 0.0, true), "back", -7.0, 18.6);
    inside(cleaver(cfg, 12.0).rotate(0.0, 16.0, 0.0), "left", -4.0, 9.0);
    inside(iron_plate(cfg, 5.0, 4.0, rng), "right", 5.0, 25.0);
    for x in [-8.0, 8.0] {
        parts.push(put(&sleeping_place(cfg, 7.0, 11.0, rng), x, 6.2, Z, 0.0));
    }
    parts.push(barrel(cfg, 0.0, 8.6, Z, 2.0, 4.6));
    parts.push(round_shield(cfg, 2.9).rotate(-90.0, 0.0, 0.0).translate(0.0, 8.6, Z + 4.4));
    parts.push(sack(cfg, 9.4, -9.4, Z, 160.0, 0.9));
    union(&parts)
}

/// Hut under a boat that was turned over, its door on the alley (the left face).
fn boat_hut(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gaps = [("left", vec![Gap::door(0.0, 9.0, 20.0)]), ("front", vec![Gap::slit(0.4, 12.0)])];
    let mut parts = vec![timber_walls(cfg, 2.0 * FW, 2.0 * FD, ZB, rng, &gaps, &[])];
    // planks close the corners that the hull leaves open; the stern is toward the big hut
    let deck = bx(-FW - 0.9, FW + 0.6, -FD - 0.6, FD - 0.2, ZB - 0.1, ZB + 1.1);
    let hull = boat(cfg, 2.0 * FD, 7.7, 7.4, rng).rotate(0.0, 0.0, -90.0).translate(0.0, -0.6, ZB + 0.9);
    parts.push(hollowed(&union(&[deck, hull]), [FW - T, FD - T], ZB, 1.6, [0.0, 4.2]));
    // the crow is the figurehead
    parts.push(crow(cfg, 0.0, -6.6, ZB + 8.1, -90.0));
    parts.push(captain(cfg).translate(0.0, -1.8, ZB + 9.0));
    let mut hang = |m: Manifold, face: &str, u: f64, z: f64| {
        parts.push(on_face(&m.translate(u, -0.9, z), face, 2.0 * FW, 2.0 * FD));
    };
    hang(iron_plate(cfg, 5.0, 4.2, rng), "front", 0.6, 7.0);
    hang(clan_mark(cfg, 2, 2.6), "front", -0.4, 21.6);
    hang(iron_plate(cfg, 5.4, 4.6, rng), "right", 3.0, 18.4);
    hang(round_shield(cfg, 2.6), "right", -3.4, 9.0);
    parts.push(sack(cfg, 1.4, 2.8, Z, 70.0, 0.85));
    parts.push(barrel(cfg, 1.6, -3.2, Z, 1.8, 4.4));
    union(&parts)
}

/// Goblin astride the keel, 9 mm high to the top of its hat. It holds a spyglass to its left eye and an oar in its right hand,
/// the blade over the alley in front of the rope bridge. Faces -Y; the origin is on top of the keel.
fn captain(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.1, 0.8), v(0.0, -0.2, 4.2)], &[1.35, 1.2], s),
        cone(0.0, 0.1, -0.4, 1.8, 1.4, 1.9, s),
        goblin_head(cfg, Mood::Laughs, [v(2.5, 0.4, -0.1), v(3.4, 0.7, 0.2)]).translate(0.0, -0.4, 6.1),
    ];
    // legs down both sides of the hull
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.7, 0.0, 0.8), v(q * 2.6, -1.6, -2.0), v(q * 4.0, -1.1, -3.1)], &[0.85, 0.72, 0.58], s));
        out.push(e([q * 4.2, -1.6, -3.2], [0.7, 1.1, 0.6]));
    }
    // cocked hat, wide from ear to ear, with a button
    let brim = 6.95;
    let hat = cyl_y(0.0, 0.0, 2.7, -1.3, 0.5, cfg.seg(32)).scale(1.0, 1.0, 0.85).translate(0.0, 0.0, brim);
    out.push(&hat ^ &bx(-4.0, 4.0, -3.0, 3.0, brim, brim + 4.0));
    out.push(sphere(0.6, 14).translate(0.0, -1.3, brim + 1.2));

    // spyglass of two tubes, the front one hollow at its end
    let (eye, joint, lens) = (v(0.8, -1.6, 6.7), v(1.2, -4.2, 7.0), v(1.46, -5.9, 7.2));
    let glass = union(&[rod(eye, joint, cfg.pick(0.52, 0.65), s), rod(joint, lens, 0.85, s)]);
    let step = (lens - joint) / (lens - joint).len();
    out.push(diff(&glass, &[rod(lens - step * 0.5, lens + step, cfg.pick(0.5, 0.45), s)]));
    let hand = v(1.15, -3.5, 6.5);
    out.push(chain(&[v(1.3, -0.1, 4.0), v(2.7, -1.8, 4.3), hand], &[0.65, 0.58, 0.55], s));
    out.push(e(hand.0, [0.8, 0.75, 0.7]));

    // the oar: a pole and a flat blade
    let (top, tip) = (v(-2.6, -1.6, 4.2), v(-8.2, -7.6, -5.6));
    let d = (tip - top) / (tip - top).len();
    let grip = top + d * 2.3;
    out.push(chain(&[v(-1.3, -0.1, 4.0), v(-2.8, -0.6, 2.6), grip], &[0.65, 0.58, 0.55], s));
    out.push(e(grip.0, [0.8, 0.8, 0.75]));
    out.push(chain(&[top, tip - d * 2.0], &[cfg.pick(0.42, 0.55)], 12));
    let across = v(0.73, -0.68, 0.0);
    let corners = [(3.8, -0.7), (3.8, 0.7), (0.0, -1.1), (0.0, 1.1)];
    out.push(hull(&corners.map(|(back, side)| {
        let p: V3 = tip - d * back + across * side;
        sphere(cfg.pick(0.38, 0.55), 12).translate(p[0], p[1], p[2])
    })));
    union(&out)
}

/// Goblin that hangs over the handrail of the rope bridge with its tongue out, one foot on the planks, the other in the
/// air. Faces -Y; the origin is on the axis of the rail, which falls 0.3 mm per mm to the right.
fn seasick_mate(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let head = union(&[
        goblin_head(cfg, Mood::Laughs, [v(2.3, 0.4, -0.9), v(2.8, 0.3, -2.0)]),
        chain(&[v(0.0, -1.0, -1.15), v(0.0, -1.7, -1.5), v(0.0, -1.8, -2.4)], &[cfg.pick(0.38, 0.52)], 12),
    ]);
    let mut out = vec![
        chain(&[v(0.0, 0.8, 0.7), v(0.0, -1.9, -0.2)], &[1.4, 1.2], s),
        head.rotate(35.0, 0.0, 0.0).translate(0.0, -3.2, -1.3),
        // the leg that stands, and the one that kicks
        chain(&[v(-0.7, 1.0, 0.4), v(-1.0, 1.0, -1.6), v(-0.9, 1.7, -3.0)], &[0.85, 0.7, 0.58], s),
        e([-0.9, 1.3, -3.3], [0.7, 1.1, 0.6]),
        chain(&[v(0.7, 1.0, 0.4), v(1.0, 1.7, -1.4), v(1.1, 3.0, -0.4)], &[0.85, 0.7, 0.58], s),
        e([1.1, 3.3, -0.4], [0.65, 0.6, 1.0]),
    ];
    for q in [-1.0, 1.0] {
        let hand = v(q * 2.3, 0.0, -0.7 * q);
        out.push(chain(&[v(q * 1.2, -1.6, 0.1), v(q * 2.7, -1.4, 0.9 - 0.4 * q), hand], &[0.65, 0.58, 0.55], s));
        out.push(e(hand.0, [0.7, 0.8, 0.8]));
    }
    union(&out)
}

/// The anchor, half sunk in the mud against the corner post of the boat hut, on a rope from the gunwale.
fn anchor(cfg: &Cfg) -> Manifold {
    let (x, y, r) = (8.7, -22.9, cfg.pick(0.6, 0.7));
    let s = cfg.seg(14);
    let ring = [[0.0, 9.4], [-0.9, 10.4], [0.0, 11.4], [0.9, 10.4], [0.0, 9.4]].map(|[dy, z]| v(x + 0.3, y + dy, z));
    let mut out = vec![
        chain(&[v(x, y, DEEP), v(x + 0.3, y, 9.4)], &[r], s),
        chain(&[v(x + 0.2, y - 1.6, 7.9), v(x + 0.2, y + 1.6, 7.9)], &[r], s),
        // the ring, seen from the alley
        chain(&ring, &[cfg.pick(0.4, 0.55)], 10),
        // down along the post, which leans back
        chain(&[v(10.4, -22.0, 27.3), v(9.2, -22.1, 26.7), v(9.2, -22.6, 18.0), v(x + 0.3, y, 11.2)], &[cfg.pick(0.5, 0.65)], 12),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(x, y, 2.4), v(x, y + q * 1.2, 3.0), v(x, y + q * 1.8, 4.6)], &[r], s));
        out.push(cone(x, y + q * 1.75, 4.0, 1.0, cfg.pick(0.3, 0.5), 1.9, s));
    }
    union(&out)
}

/// Hut under a lean-to of planks and iron that falls from the alley to the edge of the plate, its door on the alley (the
/// right face).
fn plank_hut(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gaps = [("right", vec![Gap::door(0.0, 9.0, 20.0)]), ("front", vec![Gap::slit(-0.6, 14.0)])];
    let mut parts = vec![timber_walls(cfg, 2.0 * FW, 2.0 * FD, ZL, rng, &gaps, &[])];
    // `prism` takes (y, z) along x: turned, its y runs along -x
    let (e, k) = (FW + 0.8, RISE / (2.0 * FW + 1.6));
    let wedge = [[e, ZL - 0.1], [e, ZL + 1.0], [-e, ZL + 1.0 + RISE], [-e, ZL - 0.1]];
    let wedge = prism(&wedge, -FD - 0.4, FD - 0.2).rotate(0.0, 0.0, 90.0);
    parts.push(hollowed(&wedge, [FW - T, FD - T], ZL, 2.6, [1.4, 3.4]));
    // planks up the slope with a ragged lower edge, and a sheet of iron and a stone to hold them down
    let len = (2.0 * e).hypot(RISE);
    let mut cover = vec![boards(cfg, [-FD + 0.2, FD + 0.4], [-0.4, len + 0.7], rng, [0.6, 1.3], true)];
    cover.push(iron_plate(cfg, 6.4, 6.0, rng).translate(-3.4, -1.0, 5.4));
    cover.push(iron_plate(cfg, 4.6, 4.0, rng).translate(3.8, -1.0, 9.6));
    let cover = union(&cover).rotate(-90.0, 0.0, 0.0).rotate(k.atan().to_degrees(), 0.0, 0.0).rotate(0.0, 0.0, -90.0);
    parts.push(cover.translate(-e, 0.0, ZL + 1.0));
    parts.push(rock(cfg, -3.8, -3.6, ZL + 1.0 + RISE * 0.22 + 1.4, 1.5, rng, 0.9, 0.12));
    let mut hang = |m: Manifold, face: &str, u: f64, z: f64| {
        parts.push(on_face(&m.translate(u, -0.9, z), face, 2.0 * FW, 2.0 * FD));
    };
    hang(clan_mark(cfg, 0, 2.8), "front", 0.0, 8.0);
    hang(iron_plate(cfg, 4.8, 3.6, rng), "front", 2.0, 24.0);
    hang(round_shield(cfg, 2.7), "left", 3.2, 17.6);
    hang(iron_plate(cfg, 5.2, 4.6, rng), "left", -3.0, 8.6);
    parts.push(put(&sleeping_place(cfg, 5.4, 9.4, rng), -1.2, 0.0, Z, 0.0));
    union(&parts)
}

/// Beside the back hut: rats on a spit to the right, junk to the left and in the back corner; bones and stakes.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![junk_heap(cfg, 4.0, rng).rotate(0.0, 0.0, 90.0).translate(-21.0, 3.2, Z)];
    out.push(junk_heap(cfg, 3.7, rng).rotate(0.0, 0.0, -20.0).translate(21.3, 20.0, Z));
    out.extend(rat_spit(cfg, rng));
    out.push(barrel(cfg, -20.6, 13.4, Z, 2.4, 6.4));
    out.push(pot(cfg, 2.0).translate(-21.4, 19.4, Z + 4.9));
    // a spear left leaning on the wall of the back hut
    out.push(spear(cfg, 21.0).rotate(0.0, 8.0, 0.0).translate(-19.0, 17.0, Z - 0.3));
    for (x, y, a) in [(-9.0, -24.0, 15.0), (6.6, -23.4, -30.0), (-7.8, -10.4, 80.0), (4.0, 23.8, 5.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.3;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.52));
    }
    out.push(skull(cfg, -4.6, 23.6, PH + 0.8, 2.5, 170.0));
    for x in [-12.0, -8.6, 9.0, 12.4] {
        out.push(stake(cfg, v(x, 22.2, DEEP), v(x + 0.6, 24.2, PH + rng.uniform(7.0, 9.4)), 0.95));
    }
    out
}

/// Two rats on a spit over a fire between two forked stakes.
fn rat_spit(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y0, y1, z) = (21.2, -2.6, 12.4, PH + 9.0);
    let s = cfg.seg(14);
    let mut out = vec![chain(&[v(x, y0 - 1.6, z), v(x, y1 + 1.6, z)], &[cfg.pick(0.5, 0.65)], s)];
    // crank
    out.push(chain(&[v(x, y0 - 1.6, z), v(x + 1.6, y0 - 1.7, z + 0.6), v(x + 1.7, y0 - 2.6, z + 0.7)], &[cfg.pick(0.5, 0.65)], s));
    for y in [y0, y1] {
        out.push(log(cfg, v(x, y, DEEP), v(x, y, z - 0.6), 0.95, rng));
        for q in [-1.0, 1.0] {
            out.push(chain(&[v(x, y, z - 1.0), v(x + q * 1.5, y, z + 1.4)], &[0.7, 0.6], s));
        }
    }
    // the rod goes through their bodies, 0.9 x 1.15 mm above their feet
    for y in [1.6, 8.6] {
        out.push(rat(cfg, x, y, z - 0.8, 90.0, 0.9));
    }
    let (fy, n) = (0.5 * (y0 + y1), 8);
    for k in 0..n {
        let a = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
        out.push(rock(cfg, x + 2.7 * a.cos(), fy + 3.6 * a.sin(), PH + 0.2, 1.2, rng, 0.85, 0.1));
    }
    for (dy, h) in [(-1.6, 3.2), (0.2, 4.2), (1.8, 3.4)] {
        out.push(flame(cfg, x, fy + dy, PH, h, 1.0, rng, 4));
    }
    out.push(log(cfg, v(x - 1.6, fy - 2.4, PH + 0.3), v(x + 1.4, fy + 2.4, PH + 0.7), 0.85, rng));
    out
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let hole = [0.0, ROOF.slope() - 7.0, 2.0];
    let mut out = vec![diff(&union(&ROOF.frame(cfg, rng, &[-9.6, 9.6])), &[ROOF.hole(cfg, hole)])];
    let patches = [(-7.0, 8.0, 3.6, false), (6.0, 14.0, 3.8, false), (8.0, 7.0, 3.4, true), (-9.0, 13.0, 3.6, true)];
    out.extend(ROOF.hides(cfg, rng, 9.6, &patches, Some(hole)));
    out.extend(ROOF.ridge_log(cfg, rng, 5.6));
    let gable = |m: Manifold, face: &str, u: f64, y: f64, z: f64| on_face(&m.translate(u, y, z), face, 2.0 * D, 2.0 * W);
    let head = union(&[horned_skull(cfg, 0.0, -1.1, 0.0, 1.9, 0.0, true), bx(-1.0, 1.0, -1.2, 1.4, 0.4, 2.2)]);
    out.push(gable(head, "right", 0.0, -0.7, ZW + 6.0));
    out.push(gable(clan_mark(cfg, 1, 3.6), "left", 0.0, -0.8, ZW + 6.6));
    for face in ["left", "right"] {
        out.push(gable(iron_plate(cfg, 4.8, 3.6, rng), face, -8.0, -0.9, ZW + 3.4));
        out.push(gable(round_shield(cfg, 2.2), face, 8.0, -0.9, ZW + 3.6));
    }
    let m = union(&out).rotate(0.0, 0.0, -90.0).translate(0.0, YC, 0.0);
    &m ^ &bx(-C, C, -C, C, ZW - 3.4, 120.0)
}
