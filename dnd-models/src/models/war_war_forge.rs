//! Goblinoid War Camp (#189), batch 4: War Forge (#199), 3x2. An open-fronted shed round a furnace shaped like a tusked head.
//! Pieces: `base`, with the walls, the furnace and its bellows, an anvil, a quenching cask, molds with a crucible, coal, a
//! heap of scrap and the finished blades; `roof`, sheets of scrap iron with a smoke hole, which lifts off.
//!
//! Detail pass (#2636): a young rust monster has found the forge. The goblin smith has fled onto the anvil, stands there on one
//! leg and holds the last good cleaver over its head. The monster has its forepaws on the anvil and begs like a dog; its tail
//! hangs out of the narrow bay beside the post. On its way in it has tasted two of the shields outside.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, rot, v};
use crate::kits::goblin::{self, Mood};
use crate::kits::infernal::horned_skull;
use crate::kits::place::Local;
use crate::kits::steppe_camp::{rock, sack};
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, T, bx, chain, cyl, cyl_x, cyl_y, diff, hull, make_room, on_face, solid, sphere, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, Mud, PH, Roof, along, axe, clan_mark, cleaver, iron_plate, log, mud, put, round_shield, stake, table, tie, timber_walls,
};
use crate::kits::war_yard::{bellows, furnace, molds, scrap_heap, stump_anvil};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, rod, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half sides of the plate.
const CX: f64 = 1.5 * G;
const CY: f64 = G;
/// Half width and half depth of the shed (outer faces).
const W: f64 = 32.6;
const D: f64 = 18.6;
/// Height of the walls, and of the opening in front.
const ZW: f64 = 40.0;
const OPEN: f64 = 32.0;
/// Center and width of the opening, and the post that holds its lintel: 25.8 mm are clear on the left of it.
const FRONT: [f64; 2] = [-6.0, 36.0];
const POST: f64 = 3.0;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Center of the furnace and the height of its chimney, which ends under the smoke hole.
const FIRE: [f64; 2] = [-17.0, 8.0];
const STACK: f64 = 44.0;
/// Center of the anvil and the height of its face over `Z`.
const ANVIL: [f64; 2] = [8.4, -5.6];
const FACE: f64 = 9.37;

const ROOF: Roof = Roof { hw: D, hl: W, z1: ZW, t: T, over: 2.2 };
/// Smoke hole: along the ridge, up the slope, radius. On the back slope x runs the other way.
const HOLE: [f64; 3] = [17.0, 19.6, 4.4];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(199);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-W, W, -D, D]],
        ruts: &[[-37.0, -22.2, 16.0, -23.4], [-37.0, -19.6, 0.0, -20.6]],
        prints: &[[-14.0, -14.0, 88.0, 4.2], [-10.0, -9.0, 95.0, 4.2], [-15.0, -6.4, 85.0, 4.2], [3.6, -10.8, 60.0, 4.2], [10.0, 3.4, 95.0, 4.2], [18.8, 2.6, 40.0, 4.2]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground)];
    let gaps = [
        ("front", vec![Gap::door(FRONT[0], FRONT[1], OPEN), Gap::slit(24.6, 22.0)]),
        // u = -x
        ("back", vec![Gap::slit(-4.0, 23.0), Gap::slit(-23.0, 24.4)]),
        ("left", vec![Gap::slit(8.0, 23.0)]),
        ("right", vec![Gap::slit(0.0, 24.0)]),
    ];
    parts.push(timber_walls(cfg, 2.0 * W, 2.0 * D, ZW, rng, &gaps, &[13.6]));
    let y = -D - 0.7;
    parts.push(log(cfg, v(POST, y, DEEP), v(POST, y, PH + OPEN + 1.4), 1.2, rng));
    parts.push(tie(cfg, v(POST, y, PH + OPEN - 0.6), v(0.0, 0.0, 1.0), 1.2));
    parts.extend(dressing(cfg, rng));
    parts.push(put(&furnace(cfg, STACK, rng), FIRE[0], FIRE[1], Z, 0.0));
    // the nozzle ends in the side of the furnace
    parts.push(put(&bellows(cfg, rng), -2.2, 9.0, Z, 0.0));
    parts.push(put(&stump_anvil(cfg, rng), ANVIL[0], ANVIL[1], Z, 0.0));
    parts.extend(smith(cfg));
    parts.push(sculpted(cfg, &rust_monster(cfg)));
    parts.extend(casting(cfg, 12.6, 11.2, rng));
    parts.extend(blades(cfg, rng));
    parts.push(put(&scrap_heap(cfg, 5.2, rng), 23.6, -8.0, Z, 0.0));
    parts.extend(coal(cfg, rng));
    parts.extend(yard(cfg, rng));
    &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 90.0)
}

/// What hangs on the walls, outside and inside.
fn dressing(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mut hang = |m: Manifold, face: &str, u: f64, z: f64| {
        out.push(on_face(&m.translate(u, -0.9, z), face, 2.0 * W, 2.0 * D));
    };
    for (face, u, z, w, h) in [
        ("front", 18.4, 8.0, 5.0, 6.0), ("front", 28.4, 18.2, 5.4, 3.8), ("front", -29.0, 29.0, 4.4, 6.0), ("back", -14.0, 8.0, 7.0, 4.6),
        ("back", 12.0, 30.0, 7.0, 5.0), ("back", 27.0, 8.4, 6.0, 5.4), ("left", 9.0, 8.0, 6.0, 5.0), ("left", -10.0, 30.0, 5.6, 6.0),
        ("right", -8.6, 30.0, 6.4, 5.0), ("right", 9.0, 7.6, 5.4, 5.0),
    ] {
        hang(iron_plate(cfg, w, h, rng), face, u, z);
    }
    for (face, u, z, r) in [("front", 28.0, 8.0, 3.2), ("back", 4.0, 7.8, 3.2), ("left", -8.0, 8.0, 3.2), ("right", -8.0, 8.0, 3.2)] {
        let shield = round_shield(cfg, r);
        // the rust monster came round the right front corner
        let tasted = match face {
            "front" => bitten(&shield, r, 40.0),
            "right" => bitten(&shield, r, 130.0),
            _ => shield,
        };
        hang(tasted, face, u, z);
    }
    for (face, u, z, k) in [("front", 18.4, 27.0, 0), ("back", 24.0, 26.0, 2), ("back", -13.4, 27.0, 1), ("left", 0.0, 26.0, 2), ("right", 8.4, 27.0, 0)] {
        hang(clan_mark(cfg, k, 3.9), face, u, z);
    }
    // seen from inside: u = x on the back wall, -x on the front wall, y on the left one, -y on the right one
    let mut inside = |m: Manifold, face: &str, u: f64, z: f64| {
        let m = m.translate(u, -0.5, z).rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        out.push(on_face(&m, face, 2.0 * W, 2.0 * D));
    };
    // finished weapons hang on the back and right walls
    for (u, z, l) in [(9.4, 18.0, 13.0), (13.6, 17.0, 15.0), (17.6, 18.0, 13.0)] {
        inside(cleaver(cfg, l), "back", u, z);
    }
    inside(axe(cfg, 14.0), "right", -10.4, 16.0);
    inside(axe(cfg, 13.0), "right", -5.6, 17.0);
    inside(round_shield(cfg, 2.9), "right", 9.4, 25.0);
    inside(round_shield(cfg, 2.7), "back", 27.2, 18.0);
    inside(iron_plate(cfg, 6.0, 5.0, rng), "back", -3.4, 27.0);
    // tongs on the front wall beside the opening
    let r = cfg.pick(0.45, 0.6);
    let tongs = union(&[
        chain(&[v(-1.4, -0.2, 0.0), v(-0.2, -0.2, 6.6), v(1.0, -0.2, 8.0), v(0.3, -0.2, 10.0)], &[r], 10),
        chain(&[v(1.4, -0.2, 0.0), v(0.2, -0.2, 6.6), v(-1.0, -0.2, 8.0), v(-0.3, -0.2, 10.0)], &[r], 10),
        bx(-1.6, 1.6, -0.6, 0.9, 6.0, 7.2),
    ]);
    inside(tongs, "front", -17.6, 14.0);
    inside(horned_skull(cfg, 0.0, -1.0, 0.0, 1.6, 0.0, true), "front", -27.6, 24.0);
    inside(iron_plate(cfg, 6.4, 4.8, rng), "left", -9.0, 11.0);
    out
}

/// A face-local shield of radius r with a bite out of its rim, `ang` degrees up from its right: three teeth wide.
fn bitten(shield: &Manifold, r: f64, ang: f64) -> Manifold {
    let teeth = [-24.0, 0.0, 24.0].map(|d| {
        let a = f64::to_radians(ang + d);
        cyl_y((r - 0.1) * a.cos(), (r - 0.1) * a.sin(), 0.85, -6.0, 4.0, 16)
    });
    diff(shield, &teeth)
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The goblin smith on the anvil, 13 mm high, on one leg between the hammer and the blade, both
/// fists round the grip of a cleaver over its head. It looks down at the monster in front of it. In its frame -X is the right side; the soles are at z = 0.
fn smith(cfg: &Cfg) -> Vec<Manifold> {
    let k = Local::new(v(ANVIL[0] + 0.3, ANVIL[1] + 0.6, Z + FACE - 0.1), rot(0.0, 0.0, 0.0), 0.95);
    let mut o = vec![
        add(k.ell([0.0, 0.3, 4.3], [1.6, 1.4, 1.3]), 0.0),
        add(k.ell([0.0, -0.1, 5.6], [1.7, 1.6, 1.4]), 0.5),
        add(k.ell([0.0, -0.1, 7.2], [1.95, 1.4, 1.5]), 0.5),
        add(k.cone([0.0, -0.2, 8.1], [0.0, -0.6, 9.4], 1.0, 0.95), 0.3),
        // leather apron and its belt
        add(k.cuboid([0.0, -1.55, 5.2], [1.3, 0.35, 2.1], 0.25), 0.1),
        add(Ring(k.p(0.0, 0.0, 5.0), k.dir(0.0, 0.0, 1.0), 1.62, cfg.pick(0.35, 0.5)), 0.06),
        // the leg it stands on
        add(k.cone([-0.75, 0.3, 4.0], [-0.95, -0.4, 2.2], 1.15, 0.85), 0.3),
        add(k.cone([-0.95, -0.4, 2.2], [-0.8, 0.3, 0.6], 0.82, 0.65), 0.15),
        // the leg it has pulled up
        add(k.cone([0.85, 0.2, 4.2], [1.9, -1.9, 4.7], 1.15, 0.85), 0.3),
        add(k.cone([1.9, -1.9, 4.7], [1.8, -0.7, 2.6], 0.8, 0.62), 0.15),
    ];
    let finger = cfg.r_feature(0.36);
    for (heel, ball) in [([-0.8, 0.4, 0.55], [-0.85, -1.0, 0.45]), ([1.8, -0.6, 2.4], [1.85, -1.9, 2.0])] {
        o.push(add(k.cone(heel, ball, 0.68, 0.6), 0.15));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.5, 0.5]) {
            let toe = |f: f64, y: f64, z: f64| [ball[0] + f * d, ball[1] + y, ball[2] + z];
            o.push(add(k.cone(toe(0.7, 0.0, 0.0), toe(1.2, -0.95, -0.1), 0.42, finger), 0.06));
        }
    }
    // the cleaver from its pommel up to the left, and where the two fists close round its grip
    let (pommel, way) = (k.p(-1.5, 0.5, 13.3), v(0.76, 0.06, 0.65).unit());
    for (s, t) in [(-1.0, 0.85), (1.0, 2.05)] {
        let fist = k.local(pommel + way * t);
        let fist = [fist[0], fist[1], fist[2]];
        let elbow = [3.75 * s, -0.1, 10.1];
        o.push(add(k.cone([1.75 * s, -0.1, 7.7], elbow, 0.98, 0.7), 0.25));
        o.push(add(k.cone(elbow, fist, 0.68, 0.58), 0.12));
        o.push(add(k.sphere(fist, 0.92), 0.12));
    }
    // ears laid back behind its arms
    let head = Local::new(k.p(0.0, -0.9, 10.5), k.r * rot(16.0, 0.0, 0.0), 0.9 * k.s);
    o.extend(goblin::head(cfg, &head, Mood::Stare, [3.0, 2.7, 1.0]));
    vec![sculpted(cfg, &o), along(&cleaver(cfg, 11.0), pommel, pommel + way)]
}

/// Young rust monster on its hind legs, 14 mm to the crown and 18 mm to its antennae, its forepaws on the side of the anvil.
/// It faces the goblin (+Y), so +X of its frame points to the left of the shed.
fn rust_monster(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(6.9, -13.0, PH - 0.1), rot(0.0, 0.0, 180.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.4, 2.6], [2.6, 2.4, 2.4]), 0.0),
        add(k.ell_r([0.0, -0.3, 5.4], [2.5, 2.1, 2.9], rot(14.0, 0.0, 0.0)), 0.6),
        add(k.ell([0.0, -1.3, 8.0], [2.1, 1.8, 1.8]), 0.6),
        add(k.cone([0.0, -1.7, 8.6], [0.0, -2.2, 10.2], 1.5, 1.3), 0.4),
    ];
    // plates down its back, each with its lower edge over the next one, and a knob in the middle
    for (y, z, w, a) in [(2.3, 2.2, 2.2, 5.0), (1.8, 4.2, 2.35, 22.0), (1.3, 6.1, 2.2, 32.0), (0.15, 8.0, 1.9, 42.0), (-0.7, 9.6, 1.4, 38.0)] {
        o.push(add(k.ell_r([0.0, y, z], [w, 0.75, 1.35], rot(a, 0.0, 0.0)), 0.08));
        let out = f64::to_radians(a);
        o.push(add(k.sphere([0.0, y + 0.7 * out.cos(), z + 0.7 * out.sin()], cfg.pick(0.4, 0.55)), 0.1));
    }
    let claw = cfg.r_feature(0.28);
    for s in [-1.0, 1.0] {
        // hind leg, the knee outward
        o.push(add(k.cone([1.8 * s, 0.2, 2.6], [3.0 * s, -1.4, 3.3], 1.35, 0.95), 0.35));
        o.push(add(k.cone([3.0 * s, -1.4, 3.3], [2.8 * s, -1.0, 0.7], 0.9, 0.65), 0.12));
        // foreleg, the paw on the anvil with its claws up
        o.push(add(k.cone([1.6 * s, -1.9, 7.9], [2.4 * s, -3.3, 6.7], 1.1, 0.78), 0.3));
        o.push(add(k.cone([2.4 * s, -3.3, 6.7], [1.9 * s, -5.1, 7.5], 0.75, 0.62), 0.12));
        o.push(add(k.sphere([1.9 * s, -5.3, 7.6], 0.78), 0.12));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.5, 0.5]) {
            o.push(add(k.cone([2.8 * s + 0.6 * d, -1.2, 0.5], [2.8 * s + 1.4 * d, -2.7, 0.35], 0.5, claw), 0.08));
            o.push(add(k.cone([1.9 * s + 0.7 * d, -5.35, 7.8], [1.9 * s + 1.1 * d, -5.5, 8.8], 0.42, claw), 0.06));
        }
    }
    // the tail lies on the sill and curls up outside, with the paddles of its tip on both sides
    let tail = [[0.0, 2.0, 1.6], [-0.1, 4.4, 1.0], [-0.4, 6.6, 1.3], [-0.6, 8.1, 2.9], [-0.6, 8.6, 5.0]];
    o.push(add(k.vine(&tail, &[1.45, 1.05, 0.85, 0.7, 0.62]), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([-0.6 + 1.7 * s, 8.6, 5.5], [1.75, cfg.pick(0.45, 0.6), 0.95], rot(0.0, -16.0 * s, 0.0)), 0.12));
        o.push(add(k.cone([-0.6, 8.6, 5.0], [-0.6 + 2.6 * s, 8.6, 5.75], 0.62, 0.55), 0.08));
    }

    // the head is laid back to look up at the cleaver: wide eyes, open mouth, the tongue out
    let h = Local::new(k.p(0.0, -2.5, 10.9), k.r * rot(-38.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.1], [1.65, 1.75, 1.4]), 0.35));
    o.push(add(h.ell([0.0, -1.6, -0.2], [1.25, 1.3, 0.95]), 0.4));
    o.push(add(h.ell_r([0.0, 0.75, 1.0], [1.9, 0.95, 0.7], rot(-22.0, 0.0, 0.0)), 0.1));
    o.push(add(h.ell_r([0.0, -1.3, -1.35], [1.05, 1.35, 0.45], rot(14.0, 0.0, 0.0)), 0.15));
    o.push(sub(h.ell([0.0, -2.35, -0.85], [1.05, 1.0, 0.34]), 0.1));
    o.push(add(h.vine(&[[0.4, -1.7, -1.05], [0.6, -2.7, -1.15], [0.75, -3.05, -1.85]], &[0.45, 0.48, 0.42]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([1.0 * s, -0.95, 0.75], 0.68), 0.05));
        o.push(sub(h.sphere([1.2 * s, -1.6, 0.95], cfg.pick(0.24, 0.32)), 0.03));
        // antennae, feathered above and below
        let root = h.p(0.7 * s, -0.4, 1.0);
        let line = [root, k.p(2.0 * s, -2.4, 13.6), k.p(3.4 * s, -2.9, 15.0), k.p(4.9 * s, -3.2, 15.0)];
        let stalk = cfg.pick(0.38, 0.56);
        for w in line.windows(2) {
            o.push(add(rod(w[0], w[1], stalk), 0.1));
        }
        o.extend(barbs(cfg, &line[1..], s));
    }
    o
}

/// Barbs in pairs along the outer part of an antenna, up and down, slanted toward its tip. `s`: the side it is on.
fn barbs(cfg: &Cfg, line: &[V3], s: f64) -> Vec<Op> {
    let r = cfg.pick(0.29, 0.5);
    let n = cfg.choose(4, 2);
    let mut out = Vec::new();
    for w in line.windows(2) {
        let d = (w[1] - w[0]).unit();
        // square to the stalk in the plane that is seen from the front
        let side = d.cross(v(0.0, s, 0.0)).unit();
        for i in 0..n {
            let p = w[0].lerp(w[1], (i as f64 + 0.5) / n as f64);
            out.extend([-1.25, 1.25].map(|l| add(rod(p, p + side * l + d * 0.6, r), 0.05)));
        }
    }
    out
}

/// Molds on a bench of stones, a crucible with its tongs beside them, and three castings that cool.
fn casting(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Vec<Manifold> {
    let h = 3.2;
    let mut out = vec![hull(&[bx(-6.6, 6.6, -4.2, 4.2, -0.4, h - 0.6), bx(-6.2, 6.2, -3.9, 3.9, h - 0.6, h)]).translate(x, y, Z)];
    for i in 0..6 {
        out.push(rock(cfg, x - 5.6 + 2.25 * i as f64, y - 3.9, Z + 1.4, 1.6, rng, 0.9, 0.08));
    }
    out.push(put(&molds(cfg), x, y, Z + h - 0.1, 0.0));
    // crucible with metal in it
    let (cx, cy) = (x - 2.8, y - 7.6);
    let pot = [[0.0, 0.0], [1.5, 0.0], [2.2, 1.6], [2.3, 3.2], [2.7, 3.6], [2.7, 4.3], [1.7, 4.3], [1.6, 3.4], [0.0, 3.4]];
    out.push(lathe(cfg, &pot, cx, cy, Z - 0.2, 36));
    let r = cfg.pick(0.45, 0.6);
    for q in [-1.0, 1.0] {
        let p = |a: f64, b: f64, c: f64| v(cx + a, cy + q * b, Z + c);
        out.push(chain(&[p(-1.0, 2.4, 2.4), p(1.8, 2.3, 2.4), p(3.6, 0.3, 2.2), p(8.4, -0.9, 0.5)], &[r], 10));
    }
    out
}

/// A table with cleavers in a pile and a cask full of blades with their grips up.
fn blades(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y, h) = (25.2, 8.4, 6.0);
    let mut out = vec![put(&table(cfg, 11.0, 5.4, h, rng), x, y, Z, 90.0)];
    let t = cfg.pick(0.75, 1.05);
    for (k, (a, dx, dy)) in [(86.0, -1.2, -4.6), (97.0, 1.6, -4.4), (78.0, -0.6, -4.0), (103.0, 0.8, -4.2)].into_iter().enumerate() {
        // laid flat: the blade lies in the XZ plane when it is built
        let m = cleaver(cfg, 9.0).rotate(-90.0, 0.0, 0.0);
        let m = m.rotate(0.0, 0.0, a - 90.0).translate(x + dx, y + dy, Z + h + 0.3 + t * k as f64);
        out.push(m);
    }
    let (cx, cy) = (16.8, -13.0);
    out.push(barrel(cfg, cx, cy, Z, 2.5, 6.6));
    for k in 0..4 {
        let a = 1.57 * k as f64 + 0.5;
        let p = v(cx + 0.9 * a.cos(), cy + 0.9 * a.sin(), Z + 5.2);
        let grip = p + v(0.16 * a.cos(), 0.16 * a.sin(), 1.0).unit() * 10.0;
        out.push(along(&cleaver(cfg, 10.0), grip, p));
    }
    out
}

/// Coal in the corner behind the front wall with a shovel in it, and the cask in which blades are quenched.
fn coal(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y, r) = (-26.4, -9.6, 3.6);
    let mut out = vec![sphere(1.0, 24).scale(r, 1.3 * r, 2.4).translate(x, y, Z)];
    for k in 0..26 {
        let (a, d) = (2.4 * k as f64, ((k as f64 + 0.5) / 26.0).sqrt());
        let z = Z + 2.3 * (1.0 - d * d).max(0.0).sqrt() + 0.2;
        out.push(rock(cfg, x + r * d * a.cos(), y + 1.3 * r * d * a.sin(), z, 1.15, rng, 0.9, 0.12));
    }
    let shovel = union(&[
        cyl(0.0, 0.0, 0.0, cfg.pick(0.5, 0.65), 13.0, 12),
        hull(&[bx(-1.5, 1.5, -0.4, 0.4, -3.6, -0.4), bx(-0.6, 0.6, -0.4, 0.4, -4.6, 0.8)]),
        bx(-1.4, 1.4, -0.6, 0.6, 12.4, 13.6),
    ]);
    out.push(along(&shovel, v(x + 0.4, y + 1.0, Z + 3.6), v(x - 1.8, y + 3.0, Z + 16.0)));
    // water with a hot blade in it: the lid of the cask is its surface
    let (cx, cy) = (-1.0, -3.0);
    out.push(barrel(cfg, cx, cy, Z, 2.9, 6.0));
    out.push(along(&cleaver(cfg, 11.0), v(cx + 2.6, cy - 0.8, Z + 13.4), v(cx, cy, Z + 4.8)));
    out
}

/// In front: a grindstone, sacks of ore, stakes and a log pile under the eave.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y, z) = (24.4, -22.3, PH + 4.2);
    let s = cfg.seg(40);
    let wheel = diff(&cyl_x(0.0, 0.0, 2.6, -0.9, 0.9, s), &[cyl_x(0.0, 0.0, 1.5, 0.55, 2.0, s), cyl_x(0.0, 0.0, 1.5, -2.0, -0.55, s)]);
    let r = cfg.pick(0.6, 0.7);
    let mut out = vec![wheel.translate(x, y, z), cyl_x(y, z, r, x - 3.4, x + 3.4, 14)];
    for q in [-1.0, 1.0] {
        for a in [-1.0, 1.0] {
            out.push(log(cfg, v(x + 2.4 * q, y + 1.9 * a, DEEP), v(x + 2.4 * q, y - 0.25 * a, z + 1.0), 0.75, rng));
        }
    }
    // crank
    out.push(chain(&[v(x + 3.4, y, z), v(x + 3.5, y, z + 1.8), v(x + 5.0, y, z + 1.8)], &[r], 12));
    out.push(sack(cfg, -29.0, -22.4, Z, 10.0, 1.1));
    out.push(sack(cfg, -34.4, -21.6, Z, 75.0, 1.0));
    for (dx, dz) in [(0.0, 0.0), (0.0, 1.9)] {
        out.push(log(cfg, v(12.4 + dx, -22.0, PH + 0.5 + dz), v(18.4, -22.2 - 0.3 * dz, PH + 0.6 + dz), 1.1, rng));
    }
    out.push(log(cfg, v(12.0, -24.0, PH + 0.5), v(18.0, -23.9, PH + 0.6), 1.0, rng));
    for (x, lean) in [(32.2, 0.4), (35.8, 0.9)] {
        out.push(stake(cfg, v(x, -21.4, DEEP), v(x + lean, -24.0, PH + rng.uniform(7.0, 9.0)), 1.0));
    }
    out.push(skull(cfg, 35.6, 12.0, PH + 0.8, 2.6, 80.0));
    out.push(skull(cfg, -35.6, -4.0, PH + 0.8, 2.6, -80.0));
    // bars of raw iron against the back wall
    for (i, x) in [-12.0, -10.4, -8.6].into_iter().enumerate() {
        out.push(chain(&[v(x, 22.6 - 0.4 * i as f64, DEEP + 0.4), v(x + 0.4, D + 0.6, 12.0 + 1.6 * i as f64)], &[0.7], 8));
    }
    out
}

/// Roof of scrap iron.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = ROOF.frame(cfg, rng, &[-28.0, -9.5, 0.0, 9.5, 28.0]);
    for back in [false, true] {
        out.push(ROOF.on_slope(&sheets(cfg, rng), back));
    }
    let [x, s, r] = HOLE;
    let hole = ROOF.on_slope(&cyl(x, s, -6.0, r, 20.0, cfg.seg(48)), true);
    let mut out = vec![diff(&union(&out), &[hole.clone()])];
    // a sleeve of iron round the smoke hole, riveted
    let mut sleeve = vec![diff(&cyl(x, s, 0.4, r + 1.0, 5.0, cfg.seg(48)), &[cyl(x, s, -1.0, r, 9.0, cfg.seg(48))])];
    for k in 0..10 {
        let a = PI * k as f64 / 5.0;
        sleeve.push(sphere(cfg.pick(0.5, 0.65), 10).translate(x + (r + 1.0) * a.cos(), s + (r + 1.0) * a.sin(), 4.5));
    }
    out.push(ROOF.on_slope(&union(&sleeve), true));
    out.extend(ROOF.ridge_log(cfg, rng, 7.6));
    // gables: a horned skull between shields, a clan mark between plates
    let gable = |m: Manifold, face: &str, u: f64, y: f64, z: f64| on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D);
    let head = union(&[horned_skull(cfg, 0.0, -1.4, 0.0, 2.5, 0.0, true), bx(-1.4, 1.4, -1.6, 1.6, 0.6, 3.0)]);
    out.push(gable(head, "left", 0.0, -0.9, ZW + 5.0));
    out.push(gable(clan_mark(cfg, 0, 4.0), "right", 0.0, -0.8, ZW + 8.0));
    for q in [-1.0, 1.0] {
        out.push(gable(round_shield(cfg, 2.6), "left", q * 10.6, -0.9, ZW + 4.0));
        out.push(gable(iron_plate(cfg, 5.4, 4.0, rng), "right", q * 10.4, -0.9, ZW + 4.0));
    }
    &union(&out) ^ &bx(-CX, CX, -CY, CY, ZW - 3.4, 120.0)
}

/// Sheets of iron in four rows on one slope, each lapped over the row below it: ribbed ones, riveted ones, some with a patch
/// or an old shield nailed on, and all with ragged lower edges.
fn sheets(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (e, len) = (W + ROOF.over + 1.0, ROOF.slope());
    let mut out = Vec::new();
    for row in 0..4 {
        let s0 = 7.7 * row as f64 - 0.9;
        let s1 = (s0 + 9.0).min(len + 0.2);
        let mut x = -e;
        while e - x > 0.5 {
            let mut w = rng.uniform(6.0, 10.0);
            if e - x - w < 4.0 {
                w = e - x;
            }
            let (c, h) = (x + w / 2.0, w / 2.0 - 0.15);
            x += w;
            // the lower edge lies on the row below
            let up = rng.uniform(0.0, 0.35);
            let mut m = hull(&[bx(-h, h, s0, s0 + 0.1, 1.0, 3.1 + up), bx(-h, h, s1 - 0.1, s1, 1.0, 2.1 + up)]);
            let bites: Vec<Manifold> = (0..2)
                .map(|_| cyl(rng.uniform(-0.8, 0.8) * h, s0 - 0.4, 0.0, rng.uniform(0.8, 1.4), 6.0, 9))
                .collect();
            m = diff(&m, &bites);
            let mut on = vec![m];
            let top = |s: f64| 3.1 + up - (s - s0) / (s1 - s0);
            if rng.unit() < 0.5 {
                let n = (w / 1.9) as usize;
                let r = cfg.pick(0.42, 0.55);
                for i in 0..n {
                    let u = -h + 2.0 * h * (i as f64 + 0.5) / n as f64;
                    on.push(chain(&[v(u, s0 + 1.6, top(s0 + 1.6)), v(u, s1 - 0.8, top(s1 - 0.8))], &[r], 8));
                }
            } else {
                let k = cfg.pick(0.5, 0.65);
                for u in [-h + 1.1, 0.0, h - 1.1] {
                    on.extend([s0 + 1.7, s0 + 6.4].map(|s| sphere(k, 10).translate(u, s, top(s))));
                }
                let shift = rng.uniform(-0.25, 0.25) * h;
                let lie = |m: Manifold| m.rotate(-90.0, 0.0, 0.0).translate(shift, s0 + 4.2, top(s0 + 4.2) + 0.1);
                if row % 2 == 1 {
                    on.push(lie(round_shield(cfg, 2.4)));
                } else {
                    on.push(lie(iron_plate(cfg, 3.6, 2.8, rng).rotate(0.0, 12.0, 0.0)));
                }
            }
            out.push(union(&on).translate(c, 0.0, 0.0));
        }
    }
    union(&out)
}
