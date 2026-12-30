//! Goblinoid War Camp (#189), batch 1: Ogre's Den (#192), 2x2. Boulders piled into four walls, with a door 45 mm high
//! between two standing stones. Pieces: `base`, with the walls, a huge stew pot over a fire, a heap of bones, a bed of hides
//! and a cage with a captive, whose friend stands on a chopping block and picks the lock; `roof`, logs lashed to a frame with a hide thrown over them, which lifts off.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, v};
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, bx, chain, cone, cyl, hull, make_room, on_face, relief_slab, section, sphere, union};
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, Mud, PH, Roof, along, bone_heap, boulder_walls, clan_mark, cleaver, iron_plate, log, mud, put, sleeping_place, stake, tie, tusk,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half side of the plate.
const C: f64 = G;
/// Half width and half depth of the den (faces of the wall core), and the thickness of its walls.
const W: f64 = 19.8;
const D: f64 = 21.4;
const TW: f64 = 3.2;
/// Height of the walls and of the door.
const ZW: f64 = 52.0;
const DOOR: f64 = 45.0;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
const POT: [f64; 2] = [-7.6, 7.6];
/// Cage: center, half width and height.
const CAGE: [f64; 4] = [9.6, 11.0, 4.9, 15.0];
/// Height of the cage's lock, as a share of the cage.
const LOCK: f64 = 0.58;
/// Height of the chopping block the rescuer stands on: it puts their hands level with the lock.
const BLOCK: f64 = 4.2;

const ROOF: Roof = Roof { hw: W, hl: D, z1: ZW, t: TW, over: 1.6 };

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(192);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-W, W, -D, D]],
        ruts: &[],
        // the owner has large feet
        prints: &[[-3.4, -20.0, 86.0, 8.0], [3.6, -11.6, 96.0, 8.0], [-3.0, -4.6, 84.0, 8.0]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    let gaps = [("front", vec![Gap::door(0.0, 22.0, DOOR)])];
    parts.push(boulder_walls(cfg, 2.0 * W, 2.0 * D, TW, ZW, rng, &gaps));
    // lintel: a tree trunk with skulls hanging from it
    let zl = PH + DOOR + 2.3;
    parts.push(log(cfg, v(-15.6, -D - 0.4, zl), v(15.2, -D - 0.4, zl + 0.3), 2.15, rng));
    for x in [-13.4, 13.2] {
        parts.push(tie(cfg, v(x, -D - 0.4, zl + 0.1), v(1.0, 0.0, 0.0), 2.2));
    }
    parts.extend(dressing(cfg, rng));
    parts.push(put(&stew_pot(cfg, rng), POT[0], POT[1], Z, 0.0));
    parts.push(put(&cage(cfg, rng), CAGE[0], CAGE[1], Z, 0.0));
    parts.push(put(&bone_heap(cfg, 4.6, rng), -11.0, -8.6, Z, 30.0));
    parts.push(put(&bed(cfg, rng), 11.2, -4.8, Z, 0.0));
    parts.extend(litter(cfg, rng));
    // in front of the lock, a little way back from it
    let [x, y, e, _] = CAGE;
    parts.push(put(&rescuer(cfg), x + e / 2.0 + 1.0, y - e - 4.4, Z, 0.0));
    &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// On the walls: skulls on stakes driven between the stones, scrap iron, clan marks.
fn dressing(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let peg = union(&[
        horned_skull(cfg, 0.0, -1.6, 0.0, 1.9, 0.0, true),
        chain(&[v(0.0, 2.0, 1.2), v(0.0, -1.4, 2.0)], &[0.8], 12),
    ]);
    let mut hang = |m: &Manifold, face: &str, u: f64, y: f64, z: f64| {
        out.push(on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D));
    };
    // there is less room behind the den than beside it
    for (face, u, y, z) in [("left", -9.0, -1.0, 34.0), ("right", 7.0, -1.0, 32.0), ("back", 2.0, -0.2, 36.0)] {
        hang(&peg, face, u, y, z);
    }
    for (face, u, z, k) in [("left", 6.0, 24.0, 2), ("right", -7.4, 22.0, 0), ("back", -9.0, 21.0, 1)] {
        hang(&clan_mark(cfg, k, 4.2), face, u, -1.2, z);
    }
    for (face, u, z) in [("left", 12.0, 41.0), ("right", -12.0, 40.0), ("back", 11.6, 14.0), ("left", -12.0, 11.0)] {
        hang(&iron_plate(cfg, 6.4, 5.0, rng), face, u, -1.2, z);
    }
    // inside: a cleaver as long as a man, and joints of meat on hooks
    let mut inside = |m: Manifold, face: &str, u: f64, z: f64| {
        let m = m.translate(u, -0.9, z).rotate(0.0, 0.0, 180.0).translate(0.0, TW, 0.0);
        out.push(on_face(&m, face, 2.0 * W, 2.0 * D));
    };
    let blade = cleaver(cfg, 17.0).scale(1.25, 1.6, 1.0).rotate(0.0, 14.0, 0.0);
    inside(blade, "right", 0.0, 25.0);
    for (u, k) in [(10.4, 1.0), (4.6, 0.8)] {
        let meat = union(&[
            hull(&[sphere(1.0, 16).scale(1.7, 1.3, 2.0), sphere(0.7, 12).translate(0.0, 0.0, 3.4)]),
            bone(cfg, v(0.0, 0.0, 3.0), v(0.0, 0.0, 5.2), 0.55),
            chain(&[v(0.0, -0.2, 5.0), v(0.0, 0.4, 6.6), v(0.0, 2.0, 6.8)], &[cfg.pick(0.5, 0.6)], 10),
        ]);
        inside(meat.scale(k, 1.0, k), "back", u, 27.0);
    }
    out
}

/// The stew: a pot wide enough for a dwarf on three stones over a fire, with a ladle made from an oar.
fn stew_pot(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let r = 5.4;
    let wall = cfg.pick(0.9, 1.1);
    let mut out = Vec::new();
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.5;
        out.push(rock(cfg, 4.0 * a.cos(), 4.0 * a.sin(), 1.4, 2.3, rng, 0.95, 0.12));
        let b = a + PI / 3.0;
        out.push(log(cfg, v(6.2 * b.cos(), 6.2 * b.sin(), 0.6), v(0.6 * b.cos(), 0.6 * b.sin(), 1.6), 0.95, rng));
        out.push(flame(cfg, 3.7 * b.cos(), 3.7 * b.sin(), 0.8, 4.2, 1.2, rng, 4));
    }
    let z = 2.4;
    // the stew stands 1.8 mm under the rim
    let prof = [
        [0.0, 0.0], [2.6, 0.0], [4.4, 1.3], [r, 3.6], [r, 6.0], [r - 0.7, 7.8], [r - 0.3, 8.2], [r + 0.3, 8.6], [r + 0.3, 9.6],
        [r - 0.7 - wall, 9.6], [r - 0.7 - wall, 7.8], [0.0, 8.0],
    ];
    out.push(lathe(cfg, &prof, 0.0, 0.0, z, 64));
    let s = cfg.seg(16);
    for q in [-1.0, 1.0] {
        let ring = [v(q * (r - 0.2), -1.5, z + 6.8), v(q * (r + 1.2), -1.2, z + 6.0), v(q * (r + 1.2), 1.2, z + 6.0), v(q * (r - 0.2), 1.5, z + 6.8)];
        out.push(chain(&ring, &[cfg.pick(0.5, 0.65)], s));
    }
    // floating in it: bubbles, bones, a skull and a boot
    for (x, y, k) in [(-2.4, 1.0, 0.8), (1.0, 2.4, 0.9), (2.6, -0.8, 0.7), (-0.6, -2.6, 0.8), (-2.6, -1.6, 0.6), (0.2, 0.2, 0.7)] {
        out.push(sphere(k, 14).translate(x, y, z + 7.8));
    }
    out.push(skull(cfg, -1.4, -0.6, z + 8.4, 2.3, 10.0));
    out.push(bone(cfg, v(1.2, 0.6, z + 7.6), v(2.6, 1.8, z + 10.0), 0.52));
    let boot = union(&[
        cyl(0.0, 0.0, -0.8, 0.75, 2.2, 14),
        hull(&[sphere(0.8, 14), sphere(0.6, 14).translate(0.0, -1.6, -0.1)]).translate(0.0, 0.0, 1.8),
    ]);
    out.push(boot.translate(1.6, -1.8, z + 8.2));
    // the oar leans on the rim
    let oar = union(&[cyl(0.0, 0.0, 0.0, 0.75, 14.0, 14), bx(-1.6, 1.6, -0.5, 0.5, 12.6, 18.4)]);
    out.push(along(&oar, v(-1.0, 1.8, z + 7.2), v(-4.4, 4.6, z + 21.0)));
    union(&out)
}

/// Cage of poles with a captive holding on to the bars, its door at the front with a lock.
fn cage(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [_, _, e, h] = CAGE;
    let r = cfg.pick(0.55, 0.65);
    let mut out = vec![bx(-e, e, -e, e, -0.5, 0.8)];
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        out.push(log(cfg, v(a * e, b * e, -0.5), v(a * e, b * e, h + 1.4), 0.95, rng));
    }
    for z in [1.0, h] {
        for q in [-1.0, 1.0] {
            out.push(log(cfg, v(-e - 0.9, q * e, z), v(e + 0.9, q * e, z + 0.2), 0.85, rng));
            out.push(log(cfg, v(q * e, -e - 0.9, z), v(q * e, e + 0.9, z + 0.2), 0.85, rng));
        }
    }
    for i in 0..3 {
        let u = -e / 2.0 + e / 2.0 * i as f64;
        let bend = rng.uniform(-0.3, 0.3);
        for q in [-1.0, 1.0] {
            out.push(chain(&[v(u, q * e, 0.6), v(u + bend, q * e, 0.5 * h), v(u, q * e, h)], &[r], 12));
            out.push(chain(&[v(q * e, u, 0.6), v(q * e, u + bend, 0.5 * h), v(q * e, u, h)], &[r], 12));
        }
        // the top
        out.push(chain(&[v(u, -e, h + 0.2), v(u, e, h + 0.2)], &[r], 12));
    }
    out.push(chain(&[v(-e, -e, LOCK * h), v(e, -e, LOCK * h)], &[r], 12));
    // lock on the corner post, and ropes round the corners
    out.push(bx(-1.1, 1.1, -1.2, 0.4, -1.5, 1.3).translate(e / 2.0 + 1.0, -e, LOCK * h));
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        out.push(tie(cfg, v(a * e, b * e, h - 1.8), v(0.0, 0.0, 1.0), 1.0));
    }
    out.push(captive(cfg).translate(0.0, -e + 4.3, 0.7));
    union(&out)
}

/// Gnome sitting on the floor, facing -Y: both hands on bars 4.3 mm in front of the back.
fn captive(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.0, 1.1), v(0.0, 0.2, 2.8), v(0.0, -0.1, 4.6)], &[1.6, 1.5, 1.2], s),
        e([0.0, -0.3, 6.5], [1.35, 1.35, 1.4]),
        e([0.0, -1.7, 6.3], [0.42, 0.5, 0.42]),
        // beard and pointed cap
        hull(&[e([0.0, -1.0, 5.8], [1.1, 0.7, 0.7]), e([0.0, -1.3, 3.6], [0.45, 0.4, 0.4])]),
        cone(0.0, -0.2, 7.1, 1.5, 0.45, 3.4, s).rotate(4.0, 0.0, 0.0),
        cyl(0.0, -0.2, 6.9, 1.65, cfg.pick(0.7, 1.0), s),
    ];
    for q in [-1.0, 1.0] {
        out.push(e([q * 1.4, -0.3, 6.4], [0.5, 0.45, 0.6]));
        out.push(chain(&[v(q * 0.8, -0.2, 0.9), v(q * 1.4, -2.2, 2.5), v(q * 1.3, -2.9, 0.4)], &[0.85, 0.75, 0.65], s));
        out.push(e([q * 1.3, -3.4, 0.35], [0.65, 1.0, 0.55]));
        // the bars stand 2.45 mm to the left and right of the middle one
        out.push(chain(&[v(q * 1.2, 0.0, 4.4), v(q * 2.1, -1.8, 4.1), v(q * 2.45, -4.0, 5.4)], &[0.75, 0.62, 0.6], s));
        out.push(e([q * 2.45, -4.2, 5.5], [0.85, 0.85, 0.7]));
    }
    union(&out)
}

/// The captive's friend on a chopping block, facing +Y, both fists round a bent bone that is in the lock.
fn rescuer(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        // leaning in to the work
        chain(&[v(0.0, 0.0, 2.2), v(0.0, 0.25, 3.6), v(0.0, 0.4, 4.9)], &[1.45, 1.35, 1.1], s),
        e([0.0, 0.7, 6.4], [1.35, 1.35, 1.4]),
        e([0.0, 2.1, 6.2], [0.42, 0.5, 0.42]),
        hull(&[e([0.0, 1.4, 5.7], [1.1, 0.7, 0.7]), e([0.0, 1.6, 4.3], [0.45, 0.4, 0.4])]),
        // the same pointed cap as the captive's, pushed back
        cone(0.0, 0.0, 0.0, 1.5, 0.45, 3.4, s).rotate(10.0, 0.0, 0.0).translate(0.0, 0.6, 7.0),
        cyl(0.0, 0.6, 6.8, 1.65, cfg.pick(0.7, 1.0), s),
        // the bone pick: its crooked end sticks up behind the fists
        chain(&[v(-0.6, 1.7, 5.4), v(0.0, 2.4, 4.5), v(0.0, 3.8, 4.5)], &[cfg.pick(0.4, 0.55)], s),
        sphere(cfg.pick(0.55, 0.65), 12).translate(-0.6, 1.7, 5.4),
    ];
    for q in [-1.0, 1.0] {
        out.push(e([q * 1.4, 0.7, 6.3], [0.5, 0.45, 0.6]));
        out.push(chain(&[v(q * 0.8, 0.0, 2.4), v(q * 1.0, 0.1, 0.4)], &[0.8, 0.7], s));
        out.push(e([q * 1.0, 0.45, 0.35], [0.65, 1.0, 0.55]));
        out.push(chain(&[v(q * 1.1, 0.4, 4.6), v(q * 1.7, 1.4, 3.9), v(q * 0.55, 2.5, 4.5)], &[0.75, 0.62, 0.6], s));
        out.push(e([q * 0.5, 2.6, 4.5], [0.7, 0.7, 0.7]));
    }
    // the block reaches down into the mud through the foot of the bed
    let block = cyl(0.0, 0.0, -0.5, 2.2, BLOCK + 0.5, cfg.seg(28));
    union(&[block, union(&out).translate(0.0, 0.0, BLOCK - 0.1)])
}

/// Bed of the ogre: hides in layers on brushwood, a rock for a pillow. Along Y, 9 x 15 mm.
fn bed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let m = sleeping_place(cfg, 8.8, 15.0, rng);
    union(&[m, rock(cfg, 0.6, 6.0, 1.6, 2.3, rng, 0.8, 0.15)])
}

/// Club by the door, bones, and stones that rolled off the walls.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    // a club as tall as a man, with spikes, leans on the left wall
    let club = union(&[
        cone(0.0, 0.0, 0.0, 0.9, 1.1, 11.0, 16),
        cone(0.0, 0.0, 10.9, 1.1, 2.0, 7.0, 16),
        sphere(2.0, 16).translate(0.0, 0.0, 17.9),
    ]);
    let mut spiked = vec![club];
    for k in 0..7 {
        let (a, z) = (2.4 * k as f64, 13.0 + 0.8 * k as f64);
        spiked.push(stake(cfg, v(1.0 * a.cos(), 1.0 * a.sin(), z), v(3.3 * a.cos(), 3.3 * a.sin(), z + 0.4), 0.6));
    }
    out.push(along(&union(&spiked), v(-11.6, 1.0, Z - 0.3), v(-15.2, 0.0, Z + 17.6)));
    for (x, y, a) in [(3.4, 1.4, 30.0), (-2.6, 15.4, -10.0), (5.2, -14.4, 70.0), (-6.6, -14.6, 110.0), (1.4, 15.0, 80.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.9;
        out.push(bone(cfg, v(x, y, PH + 0.3) - d, v(x, y, PH + 0.3) + d, 0.55));
    }
    for (x, y, r) in [(-23.4, -14.0, 1.7), (23.2, 4.0, 1.9), (-14.6, -23.2, 1.7), (15.6, -23.4, 1.6), (23.4, -18.0, 1.6), (-23.2, 17.0, 1.8), (9.0, 24.0, 1.4)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.2));
    }
    // stakes with a skull each beside the way in
    for q in [-1.0, 1.0] {
        let (x, y) = (q * 21.8, -22.9);
        out.push(stake(cfg, v(x, y, DEEP), v(x, y, 15.0), 0.95));
        out.push(skull(cfg, x, y - 0.2, 13.4, 3.0, 12.0 * q));
        out.push(tie(cfg, v(x, y, 10.8), v(0.0, 0.0, 1.0), 1.0));
    }
    out
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = ROOF.frame(cfg, rng, &[-13.0, 0.0, 13.0]);
    let (len, e) = (ROOF.slope(), D + 1.6);
    for back in [false, true] {
        // logs side by side down the slope, and two poles lashed across them
        let n = (2.0 * e / 2.95).round() as usize;
        let pitch = 2.0 * e / n as f64;
        let mut slope: Vec<Manifold> = (0..n)
            .map(|i| {
                let x = -e + pitch * (i as f64 + 0.5);
                log(cfg, v(x, rng.uniform(0.2, 1.2), 1.9), v(x + rng.uniform(-0.2, 0.2), len + 0.2, 1.9), 1.36, rng)
            })
            .collect();
        for f in [0.24, 0.66] {
            let s = f * len;
            slope.push(log(cfg, v(-e - 0.6, s, 3.7), v(e + 0.6, s + 0.8, 3.7), 0.85, rng));
            slope.extend((1..n).step_by(4).map(|i| {
                let x = -e + pitch * (i as f64 + 0.5);
                tie(cfg, v(x, s + 0.4, 3.7), v(1.0, 0.0, 0.0), 0.9)
            }));
        }
        out.push(ROOF.on_slope(&union(&slope), back));
    }
    out.extend(ROOF.ridge_log(cfg, rng, 8.0));
    out.push(ROOF.on_slope(&thrown_hide(cfg, rng), true));
    out.push(ROOF.on_slope(&thrown_hide(cfg, rng).translate(9.0, -2.0, 0.0), false));
    // over the door: the skull of something the owner ate, with ribs like rays round it; behind: a clan mark
    let gable = |m: Manifold, face: &str, u: f64, y: f64, z: f64| on_face(&m.translate(u, y, z), face, 2.0 * D, 2.0 * W);
    let head = union(&[horned_skull(cfg, 0.0, -0.9, 0.0, 2.3, 0.0, true), bx(-1.2, 1.2, -1.2, 1.6, 0.6, 2.6)]);
    out.push(gable(head, "right", 0.0, -0.6, ZW + 6.0));
    for q in [-1.0, 1.0] {
        for (i, a) in [15.0, 50.0].into_iter().enumerate() {
            let (s, c) = f64::to_radians(a).sin_cos();
            let p = |d: f64, y: f64| v(q * d * c, y, d * s);
            let ray = tusk(cfg, &[p(2.6, 0.6), p(5.2, -1.4), p(8.0 - i as f64, -1.8)], 0.8);
            out.push(gable(ray, "right", 0.0, -0.5, ZW + 5.6));
        }
    }
    out.push(gable(clan_mark(cfg, 1, 4.4), "left", 0.0, -0.8, ZW + 8.0));
    out.push(gable(iron_plate(cfg, 6.0, 4.0, rng), "left", -10.0, -0.9, ZW + 4.0));
    let m = union(&out).rotate(0.0, 0.0, -90.0);
    &m ^ &bx(-C, C, -C, C, ZW - 3.4, 120.0)
}

/// Hide with a torn edge that lies over the logs of a slope, stitched to a pole; about 13 x 11 mm, in the plane of the slope.
fn thrown_hide(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, s0) = (-4.0, 0.42 * ROOF.slope());
    let k = rng.uniform(0.0, 6.0);
    let xs: Vec<f64> = linspace(x0 - 7.0, x0 + 7.0, cfg.choose(30, 20)).collect();
    let ss: Vec<f64> = linspace(s0 - 6.0, s0 + 6.0, cfg.choose(26, 18)).collect();
    let sheet = relief_slab(&xs, &ss, 1.9, |x, s| 4.0 + 0.25 * (2.1 * x + k).sin() + 0.2 * (0.9 * s + 0.4 * x).sin());
    let outline: Vec<[f64; 2]> = (0..11)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / 11.0;
            let d = if i % 2 == 0 { rng.uniform(0.9, 1.0) } else { rng.uniform(0.7, 0.8) };
            [x0 + 6.8 * d * a.cos(), s0 + 5.8 * d * a.sin()]
        })
        .collect();
    &sheet ^ &Manifold::extrude(&section(&outline), 12.0)
}
