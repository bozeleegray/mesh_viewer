//! Goblinoid War Camp (#189), batch 1: Orc Longhut (#191), 3x2. The hut of a clan, its ridge along the long side, with a
//! door 36 mm high in front. Pieces: `base`, with the walls, a hearth with a pot on a tripod, three sleeping places, a weapon
//! rack, stores and trophy poles at the door; `roof`, a heavy cover of stitched hides with a smoke hole, which lifts off.
//!
//! Mice have taken the hut. A grown orc has fled onto its bed, on tiptoe, its back to the wall and its kilt pulled up, away
//! from a mouse with a bone for a club. A second mouse eats the ham, a third keeps watch on a skull outside, and the clan's
//! cat has fled to the ridge of the roof.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, v};
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::steppe_camp::{pot_tripod, rock, sack};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, chain, cyl, diff, hull, make_room, on_face, sphere, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, Mud, PH, Roof, axe, banner, clan_mark, iron_plate, log, mud, put, round_shield, sleeping_place, stake, table,
    timber_walls, trophy_pole, tusk, weapon_rack,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sides of the plate.
const CX: f64 = 1.5 * G;
const CY: f64 = G;
/// Half width and half depth of the hut (outer faces).
const W: f64 = 32.6;
const D: f64 = 18.6;
/// Height of the walls: a lintel over a door 36 mm high.
const ZW: f64 = 43.0;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Center and width of the door.
const DOOR: [f64; 2] = [-8.0, 20.0];
const HEARTH: [f64; 2] = [12.0, -4.6];

/// Middle of the first bed, and where the orc stands on it, at the height of the fur.
const BED: [f64; 2] = [-22.0, 11.7];
const ORC: V3 = v(-18.4, 13.9, 4.0);
/// The mice: on the pillow of that bed, on the ham, on the skull outside.
const RAIDER: V3 = v(-27.2, 11.4, 4.8);
const EATER: V3 = v(20.8, 12.6, 9.7);
const LOOKOUT: V3 = v(35.8, 13.6, 3.7);
/// Place of the cat along the ridge, between two ties of the ridge log.
const CAT_X: f64 = 5.6;

const ROOF: Roof = Roof { hw: D, hl: W, z1: ZW, t: T, over: 2.2 };

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(191);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-W, W, -D, D]],
        ruts: &[[-37.0, -23.6, 37.0, -22.8]],
        prints: &[
            [-9.6, -23.0, 85.0, 4.4], [-6.4, -19.6, 95.0, 4.4], [-9.4, -13.0, 82.0, 4.4], [-6.6, -8.6, 98.0, 4.4],
            [-3.0, -1.0, 30.0, 4.2], [18.0, -21.6, 10.0, 4.0], [24.0, -22.6, 4.0, 4.0], [-36.0, 4.0, 90.0, 3.8], [35.8, -6.0, 84.0, 3.8],
        ],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground)];
    let gaps = [
        ("front", vec![Gap::door(DOOR[0], DOOR[1], 36.0), Gap::slit(20.0, 24.0)]),
        // u = -x
        ("back", vec![Gap::slit(-17.0, 25.0), Gap::slit(15.0, 23.4)]),
        ("left", vec![Gap::slit(0.0, 24.0)]),
        ("right", vec![Gap::slit(-9.6, 26.0)]),
    ];
    parts.push(timber_walls(cfg, 2.0 * W, 2.0 * D, ZW, rng, &gaps, &[14.6]));
    parts.extend(dressing(cfg, rng));
    parts.extend(hearth(cfg, rng));
    // sleeping places in a row along the back wall; in front of them there is room for a 25 mm base
    for (x, a) in [(BED[0], 91.0), (-6.6, 88.0), (8.8, 91.0)] {
        parts.push(put(&sleeping_place(cfg, 7.4, 14.4, rng), x, BED[1], Z, a));
    }
    parts.push(scared_orc(cfg).translate(ORC[0], ORC[1], ORC[2]));
    parts.push(put(&mouse(cfg, Mouse::Clubs), RAIDER[0], RAIDER[1], RAIDER[2], 90.0));
    // weapons on the right wall
    parts.push(put(&weapon_rack(cfg, 16.0, rng), W - T - 0.7, 1.0, Z, -90.0));
    parts.extend(stores(cfg, rng));
    parts.extend(yard(cfg, rng));
    &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 90.0)
}

/// What hangs on the walls, outside and inside.
fn dressing(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mut hang = |m: Manifold, face: &str, u: f64, y: f64, z: f64| {
        out.push(on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D));
    };
    hang(iron_plate(cfg, 6.4, 5.0, rng), "front", 9.2, -0.9, 8.0);
    hang(round_shield(cfg, 3.3), "front", 27.0, -0.9, 8.6);
    hang(clan_mark(cfg, 0, 4.2), "front", 11.4, -0.8, 27.0);
    hang(iron_plate(cfg, 5.4, 6.4, rng), "front", 27.4, -0.9, 27.6);
    hang(iron_plate(cfg, 7.0, 4.4, rng), "front", -26.6, -0.9, 28.0);
    hang(round_shield(cfg, 3.0), "front", -26.8, -0.9, 7.6);
    let cloth = banner(cfg, 8.0, 17.0, 2, rng);
    hang(cloth, "back", 0.0, -1.0, 36.0);
    for (u, z) in [(-26.0, 9.0), (25.0, 31.0), (8.6, 7.4)] {
        hang(iron_plate(cfg, 6.6, 4.8, rng), "back", u, -0.9, z);
    }
    for (u, z, r) in [(-9.0, 8.0, 3.3), (24.6, 8.6, 3.2), (-26.4, 30.0, 3.0)] {
        hang(round_shield(cfg, r), "back", u, -0.9, z);
    }
    hang(clan_mark(cfg, 1, 4.0), "left", 9.4, -0.8, 28.0);
    hang(iron_plate(cfg, 5.6, 6.4, rng), "left", -9.6, -0.9, 28.0);
    hang(round_shield(cfg, 3.3), "left", 6.0, -0.9, 8.0);
    hang(iron_plate(cfg, 6.0, 4.6, rng), "left", -7.0, -0.9, 8.0);
    hang(clan_mark(cfg, 2, 4.2), "right", 5.0, -0.8, 28.0);
    hang(round_shield(cfg, 3.2), "right", 7.0, -0.9, 8.4);
    hang(iron_plate(cfg, 6.0, 5.0, rng), "right", -6.0, -0.9, 7.6);
    let mut inside = |m: Manifold, face: &str, u: f64, z: f64| {
        let m = m.translate(u, -0.4, z).rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        out.push(on_face(&m, face, 2.0 * W, 2.0 * D));
    };
    // seen from inside: u = x on the back wall, -x on the front wall, y on the left one
    let head = union(&[horned_skull(cfg, 0.0, -1.2, 0.0, 1.8, 0.0, true), bx(-1.0, 1.0, -1.4, 1.2, 0.4, 2.0)]);
    // clear of the orc on the bed
    inside(round_shield(cfg, 3.0), "back", -26.6, 17.0);
    inside(head.clone(), "back", -6.0, 20.0);
    inside(round_shield(cfg, 2.8), "back", 3.4, 16.0);
    let cloth = banner(cfg, 7.4, 16.0, 0, rng);
    inside(cloth, "back", 23.0, 35.0);
    inside(head, "front", -26.6, 24.0);
    inside(iron_plate(cfg, 6.0, 5.0, rng), "front", 25.0, 27.0);
    let cloth = banner(cfg, 7.0, 14.0, 1, rng);
    inside(cloth, "left", -9.0, 35.0);
    inside(round_shield(cfg, 3.2), "left", 9.6, 27.0);
    out
}

/// Ring of stones with embers, burning logs and a pot on three legs.
fn hearth(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x, y] = HEARTH;
    let mut out = vec![sphere(1.0, cfg.seg(28)).scale(3.9, 3.9, 0.9).translate(x, y, Z)];
    for k in 0..11 {
        let a = 2.0 * std::f64::consts::PI * k as f64 / 11.0;
        out.push(rock(cfg, x + 4.4 * a.cos(), y + 4.4 * a.sin(), PH + 0.3, 1.5, rng, 0.85, 0.12));
    }
    for k in 0..4 {
        let a = 1.57 * k as f64 + 0.5;
        let p = |r: f64, z: f64| v(x + r * a.cos(), y + r * a.sin(), z);
        out.push(log(cfg, p(3.3, PH + 0.5), p(-0.8, PH + 1.3), 0.85, rng));
    }
    // the fire burns round the pot, not through it
    for k in 0..3 {
        let a = 2.1 * k as f64 + 1.05;
        out.push(flame(cfg, x + 3.2 * a.cos(), y + 3.2 * a.sin(), PH + 0.3, 3.2, 1.0, rng, 4));
    }
    out.push(pot_tripod(cfg, x, y, PH, 15.0, 3.0));
    out
}

/// By the walls: grog, sacks, a chopping table with meat; seats at the fire.
fn stores(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        barrel(cfg, 26.6, -12.6, Z, 2.7, 7.4),
        barrel(cfg, 20.8, -13.0, Z, 2.5, 6.6),
        sack(cfg, -27.0, -13.0, Z, 80.0, 1.2),
        sack(cfg, -23.0, -12.4, Z, 95.0, 1.1),
        put(&table(cfg, 9.0, 4.4, 6.4, rng), 22.4, 12.6, Z, 0.0),
        put(&table(cfg, 7.0, 2.6, 3.8, rng), 4.6, -4.6, Z, 90.0),
    ];
    let top = Z + 6.4;
    out.push(ham(cfg, top));
    out.push(mouse(cfg, Mouse::Eats).translate(EATER[0], EATER[1], EATER[2]));
    out.push(skull(cfg, 25.2, 12.8, top + 1.0, 2.4, 20.0));
    // round of a tree trunk as a second seat, with an axe in it
    let s = cfg.seg(32);
    out.push(cyl(20.2, -4.6, DEEP, 2.4, Z + 3.4 - DEEP, s));
    out.push(axe(cfg, 9.0).rotate(-150.0, 0.0, 0.0).translate(20.2, -7.6, Z + 9.6));
    for (x, y, a) in [(3.6, -11.4, 20.0), (-16.0, -6.4, -40.0), (20.6, 3.6, 70.0), (-1.6, -12.6, 120.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.8;
        out.push(bone(cfg, v(x, y, PH + 0.3) - d, v(x, y, PH + 0.3) + d, 0.52));
    }
    out
}

/// Ham with its bone on a table with its top at z.
fn ham(cfg: &Cfg, z: f64) -> Manifold {
    union(&[
        sphere(1.0, cfg.seg(20)).scale(1.9, 1.3, 1.2).translate(20.8, 12.6, z + 0.8),
        bone(cfg, v(22.0, 12.6, z + 0.8), v(24.0, 12.9, z + 0.8), 0.5),
    ])
}

/// Outside: a trophy pole on each side of the door, under the eave, stakes and bones.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (q, h) in [(-1.0, 29.0), (1.0, 27.0)] {
        out.push(put(&trophy_pole(cfg, h, rng), DOOR[0] + q * (DOOR[1] / 2.0 + 4.6), -22.6, DEEP, 0.0));
    }
    for (x, q) in [(-33.6, -1.0), (-29.6, -1.0), (-25.6, -1.0), (15.0, 1.0), (19.4, 1.0), (24.0, 1.0), (28.6, 1.0), (33.4, 1.0)] {
        let h = rng.uniform(7.0, 9.4);
        out.push(stake(cfg, v(x, -20.6, DEEP), v(x + 0.8 * q, -24.6, PH + h), 1.0));
    }
    let bank = |a: f64, b: f64| {
        let end = |x: f64| sphere(1.0, cfg.seg(20)).scale(2.0, 1.9, 1.6).translate(x, -20.8, PH - 0.3);
        hull(&[end(a), end(b)])
    };
    out.extend([bank(-35.0, -25.0), bank(14.4, 35.0)]);
    for (x, y, a) in [(-36.2, -6.0, 80.0), (36.0, 8.0, 100.0), (6.0, 22.8, 5.0), (-22.0, 23.0, -8.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.7;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    out.push(skull(cfg, 35.8, 13.6, PH + 0.8, 2.6, 80.0));
    out.push(put(&mouse(cfg, Mouse::Watches), LOOKOUT[0], LOOKOUT[1], LOOKOUT[2], 80.0));
    out.push(skull(cfg, -8.0, 22.9, PH + 0.8, 2.6, 170.0));
    out
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let places = [-24.0, -12.0, 0.0, 12.0, 24.0];
    // near the hearth, between two rafters: on the back slope x runs the other way
    let hole = [-6.0, ROOF.slope() - 7.5, 2.8];
    let mut out = vec![diff(&union(&ROOF.frame(cfg, rng, &places)), &[ROOF.hole(cfg, hole)])];
    let patches = [(-24.0, 12.0, 4.4, false), (-3.0, 20.0, 4.0, false), (13.0, 8.0, 4.6, false), (27.0, 20.0, 3.8, false), (-20.0, 9.0, 4.4, true), (12.0, 21.0, 4.0, true), (25.0, 10.0, 4.2, true)];
    out.extend(ROOF.hides(cfg, rng, 12.0, &patches, Some(hole)));
    out.extend(ROOF.ridge_log(cfg, rng, 8.6));
    // gables: a horned skull and tusks, a clan mark and iron
    let gable = |m: Manifold, face: &str, u: f64, y: f64, z: f64| on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D);
    let head = union(&[horned_skull(cfg, 0.0, -1.4, 0.0, 2.6, 0.0, true), bx(-1.4, 1.4, -1.6, 1.6, 0.6, 3.0)]);
    out.push(gable(head, "right", 0.0, -0.9, ZW + 5.0));
    out.push(gable(clan_mark(cfg, 0, 4.0), "left", 0.0, -0.8, ZW + 8.0));
    for face in ["left", "right"] {
        for q in [-1.0, 1.0] {
            let plate = if q < 0.0 { iron_plate(cfg, 5.0, 3.8, rng) } else { round_shield(cfg, 2.6) };
            out.push(gable(plate, face, q * 10.6, -0.9, ZW + 4.0));
        }
    }
    // cords over the hides, held down by bones
    for (x, back) in [(-18.0, false), (6.0, false), (20.0, false), (-13.0, true), (2.4, true), (19.0, true)] {
        let r = cfg.pick(0.45, 0.6);
        let cord = chain(&[v(x, 1.6, 2.35), v(x + 0.6, 12.0, 2.4), v(x, ROOF.slope() - 1.0, 2.4)], &[r], 8);
        let pin = bone(cfg, v(x - 2.0, 1.8, 2.5), v(x + 2.0, 2.2, 2.5), 0.65);
        out.push(ROOF.on_slope(&union(&[cord, pin]), back));
    }
    // jaw bones on the ends of the ridge
    for q in [-1.0, 1.0] {
        let z = ROOF.ridge();
        let x = q * (W - 5.0);
        out.push(tusk(cfg, &[v(x, 0.0, z + 1.0), v(x + q * 0.6, 0.0, z + 3.4), v(x + q * 2.4, 0.0, z + 5.6)], 0.9));
    }
    // the cat stands on the ridge log
    out.push(scared_cat(cfg).translate(CAT_X, 0.0, ROOF.ridge() + 1.7));
    &union(&out) ^ &bx(-CX, CX, -CY, CY, ZW - 3.4, 120.0)
}

/// Ellipsoid at p with the half axes r.
fn egg(cfg: &Cfg, p: [f64; 3], r: [f64; 3]) -> Manifold {
    sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2])
}

/// Orc 28 mm high that is afraid of a mouse: on tiptoe, knees together, both fists round the hem of its kilt. Faces -Y; the
/// origin is between its toes, on the fur. The cape on its back runs 0.9 mm into the wall, which is 2.3 mm behind the origin.
fn scared_orc(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(20);
    let e = |p: [f64; 3], r: [f64; 3]| egg(cfg, p, r);
    let mut out = vec![
        // belly, chest, and the cape of fur
        e([0.0, -0.1, 14.2], [3.2, 2.5, 2.7]),
        e([0.0, 0.1, 17.2], [3.9, 2.4, 2.9]),
        e([0.0, 1.6, 16.4], [3.5, 1.6, 4.2]),
        // belt with a round buckle
        e([0.0, 0.0, 12.5], [3.45, 2.75, 0.75]),
        e([0.0, -2.65, 12.5], [0.95, 0.55, 0.95]),
        chain(&[v(0.0, 0.0, 18.6), v(0.0, -0.9, 20.4)], &[2.0, 1.7], s),
        // it looks down at the mouse beside it
        orc_head(cfg).rotate(14.0, 0.0, -42.0).translate(0.0, -1.1, 21.4),
    ];
    // kilt: held up in front, it hangs down behind
    let mut kilt = vec![e([0.0, 0.0, 12.2], [3.2, 2.5, 0.7])];
    for q in [-1.0, 1.0] {
        kilt.push(sphere(0.6, 14).translate(q * 3.3, -2.7, 10.3));
        kilt.push(sphere(0.6, 14).translate(q * 2.9, 1.5, 8.6));
        // folds that run to the fists
        out.push(chain(&[v(q * 0.9, -2.3, 12.0), v(q * 3.0, -3.0, 10.5)], &[0.45], 12));
        out.push(chain(&[v(q * 2.2, -1.9, 12.0), v(q * 3.4, -2.7, 10.6)], &[0.45], 12));
        // legs: hip, knee, raised heel, toes
        let (knee, heel) = (v(q * 1.1, -1.5, 6.6), v(q * 1.25, 0.6, 2.5));
        out.push(chain(&[v(q * 1.7, 0.1, 10.4), knee, heel], &[1.75, 1.3, 0.95], s));
        out.push(chain(&[heel, v(q * 1.3, -0.7, 0.5)], &[0.95, 0.85], s));
        out.push(e([q * 1.35, -1.2, 0.3], [1.0, 0.9, 0.6]));
        // rag bound round the shin
        out.push(e([q * 1.18, -0.4, 4.5], [1.4, 1.4, 0.55]));
        // arms
        let fist = v(q * 3.5, -3.0, 10.6);
        out.push(chain(&[v(q * 4.0, 0.1, 18.6), v(q * 4.9, -1.0, 14.4), fist], &[1.75, 1.35, 1.0], s));
        out.push(e([q * 3.5, -3.1, 10.6], [1.15, 1.1, 1.05]));
        for k in [-1.0, 0.0, 1.0] {
            out.push(e([q * 3.4 + 0.62 * k, -4.0, 10.6], [cfg.pick(0.34, 0.4), 0.45, 0.65]));
        }
        // bracer
        out.push(e([q * 4.3, -1.9, 12.6], [1.55, 1.55, 0.7]));
    }
    out.push(hull(&kilt));
    // iron on one shoulder: a cap with a rim and a spike, on the side away from the mouse
    out.push(e([4.3, 0.1, 19.1], [2.1, 2.1, 1.7]));
    out.push(e([4.3, 0.1, 18.6], [2.4, 2.35, 0.5]));
    out.push(stake(cfg, v(4.4, 0.1, 20.2), v(5.0, 0.1, 22.8), 0.75));
    // strap across the chest
    out.push(chain(&[v(3.2, -1.7, 18.6), v(0.6, -2.35, 16.4), v(-2.4, -1.9, 13.8)], &[cfg.pick(0.5, 0.6)], 12));
    union(&out)
}

/// Head of the orc, which screams: brows up, wide eyes, tusks, a topknot whose hair stands on end. Faces -Y; the origin is
/// the middle of the skull.
fn orc_head(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(18);
    let e = |p: [f64; 3], r: [f64; 3]| egg(cfg, p, r);
    let mut out = vec![
        e([0.0, 0.0, 0.0], [2.2, 2.1, 2.2]),
        // the jaw has dropped
        e([0.0, -0.8, -1.9], [1.9, 1.75, 1.6]),
        e([0.0, -2.1, -0.1], [0.85, 0.65, 0.55]),
        chain(&[v(0.0, 0.4, 1.7), v(0.0, 0.7, 3.5)], &[0.95, 0.8], s),
        // the cord round the topknot
        e([0.0, 0.6, 2.9], [1.15, 1.15, 0.5]),
    ];
    let mut cut = vec![e([0.0, -2.5, -1.9], [1.05, 1.1, 0.85])];
    let mut teeth = Vec::new();
    for q in [-1.0, 1.0] {
        out.push(sphere(0.62, 16).translate(q * 0.9, -1.75, 0.7));
        cut.push(sphere(cfg.pick(0.24, 0.32), 10).translate(q * 0.95, -2.36, 0.6));
        out.push(chain(&[v(q * 0.45, -1.7, 1.75), v(q * 1.5, -1.4, 1.35)], &[cfg.pick(0.36, 0.45)], 10));
        out.push(chain(&[v(q * 1.8, 0.1, 0.1), v(q * 3.0, 0.4, 0.6), v(q * 3.8, 0.6, 1.1)], &[0.95, 0.7, cfg.pick(0.38, 0.55)], 12));
        // tusks of the lower jaw
        teeth.push(chain(&[v(q * 1.15, -2.0, -2.5), v(q * 1.3, -2.45, -1.7), v(q * 1.35, -2.5, -0.8)], &[0.55, 0.48, cfg.pick(0.3, 0.42)], 12));
    }
    let hair = cfg.choose(&[-1.6, -0.8, 0.0, 0.8, 1.6][..], &[-1.5, 0.0, 1.5][..]);
    out.extend(hair.iter().map(|&x| {
        chain(&[v(0.25 * x, 0.7, 3.4), v(x, 0.9, 5.9 - 0.35 * x * x)], &[0.65, cfg.pick(0.32, 0.48)], 10)
    }));
    teeth.push(diff(&union(&out), &cut));
    union(&teeth)
}

/// What a mouse does with its hands.
#[derive(Clone, Copy, Debug)]
enum Mouse {
    /// Swings a bone over its head and points at its enemy.
    Clubs,
    /// Holds a piece of ham to its mouth.
    Eats,
    /// Shades its eyes with one hand, the other on its hip.
    Watches,
}

/// Mouse upright on its hind legs, 5.5 mm high with its ears. Faces -Y; the origin is under its belly.
fn mouse(cfg: &Cfg, what: Mouse) -> Manifold {
    let s = cfg.seg(14);
    let e = |p: [f64; 3], r: [f64; 3]| egg(cfg, p, r);
    let arm = cfg.pick(0.4, 0.5);
    let mut out = vec![
        chain(&[v(0.0, 0.1, 1.0), v(0.0, 0.0, 2.6)], &[1.15, 0.85], s),
        e([0.0, -0.3, 3.8], [0.98, 1.0, 0.88]),
        chain(&[v(0.0, -0.9, 3.65), v(0.0, -1.65, 3.5)], &[0.55, cfg.pick(0.36, 0.45)], 12),
        // the tail lies round it
        chain(&[v(0.0, 0.9, 0.6), v(1.1, 0.9, 0.2), v(1.6, 0.1, -0.2)], &[cfg.pick(0.4, 0.5)], 10),
    ];
    let mut cut = Vec::new();
    for q in [-1.0, 1.0] {
        out.push(e([q * 0.95, 0.0, 4.65], [0.8, cfg.pick(0.4, 0.5), 0.8]));
        cut.push(e([q * 1.0, -0.5, 4.7], [0.42, 0.28, 0.42]));
        cut.push(sphere(cfg.pick(0.2, 0.28), 10).translate(q * 0.5, -1.13, 4.05));
        out.push(e([q * 0.65, -0.5, 0.25], [0.5, 0.85, 0.42]));
    }
    let mut hold = |pts: &[V3]| out.push(chain(pts, &[arm], 10));
    match what {
        Mouse::Clubs => {
            hold(&[v(0.6, -0.1, 2.6), v(1.6, -0.4, 2.9), v(1.8, -0.7, 4.0)]);
            hold(&[v(-0.6, -0.1, 2.6), v(-1.1, -1.0, 2.3), v(-1.0, -1.9, 2.6)]);
            out.push(bone(cfg, v(1.75, -0.7, 3.3), v(2.1, -0.8, 6.6), 0.45));
        }
        Mouse::Eats => {
            for q in [-1.0, 1.0] {
                hold(&[v(q * 0.6, -0.1, 2.5), v(q * 1.15, -0.8, 2.1), v(q * 0.45, -1.4, 2.7)]);
            }
            out.push(e([0.0, -1.55, 2.95], [0.8, 0.5, 0.5]));
        }
        Mouse::Watches => {
            hold(&[v(0.6, -0.1, 2.6), v(1.5, -0.7, 3.2), v(0.7, -1.35, 4.5)]);
            hold(&[v(-0.6, -0.1, 2.6), v(-1.5, -0.2, 2.1), v(-0.9, -0.4, 1.4)]);
        }
    }
    diff(&union(&out), &cut)
}

/// Cat with its back arched and its hair on end, 10 mm high with its tail. It stands along X with its head at -X and hisses
/// to the front; the origin is between its paws.
fn scared_cat(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| egg(cfg, p, r);
    let spine = [v(-2.0, 0.0, 3.7), v(-0.9, 0.0, 4.9), v(0.8, 0.0, 5.1), v(2.0, 0.0, 4.0)];
    let mut out = vec![
        chain(&spine, &[1.1, 1.15, 1.15, 1.1], s),
        chain(&[v(-2.0, 0.0, 3.9), v(-3.0, -0.5, 4.4)], &[1.05, 1.0], s),
        e([-3.2, -0.8, 4.6], [1.35, 1.2, 1.15]),
        e([-3.2, -1.75, 4.2], [0.75, 0.6, 0.55]),
        // tail like a bottle brush
        chain(&[v(2.3, 0.0, 4.3), v(3.5, 0.0, 5.6), v(3.5, 0.0, 7.4), v(3.0, 0.0, 9.4)], &[0.6, 0.95, 1.05, 0.5], s),
    ];
    let mut cut = vec![e([-3.2, -2.2, 3.95], [0.4, 0.5, 0.35])];
    for q in [-1.0, 1.0] {
        let x = -3.2 + 0.75 * q;
        out.push(chain(&[v(x, -0.6, 5.3), v(x + 0.25 * q, -0.5, 6.4)], &[0.6, cfg.pick(0.3, 0.45)], 10));
        cut.push(sphere(cfg.pick(0.24, 0.32), 10).translate(-3.2 + 0.52 * q, -1.88, 4.95));
        for x in [-1.0, 1.0] {
            // stiff legs, the paws close together under the arch
            out.push(chain(&[v(1.9 * x, 0.45 * q, 3.6), v(1.6 * x, 0.6 * q, 0.4)], &[0.85, 0.6], 12));
            out.push(e([1.6 * x, 0.6 * q - 0.15, 0.3], [0.65, 0.75, 0.45]));
        }
    }
    // tufts along the back
    for (x, z) in [(-1.5, 5.4), (-0.5, 5.9), (0.5, 6.0), (1.5, 5.5)] {
        out.push(chain(&[v(x, 0.0, z - 0.4), v(1.3 * x, 0.0, z + 0.9)], &[0.6, cfg.pick(0.3, 0.45)], 10));
    }
    diff(&union(&out), &cut)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each animal and the orc, at both print targets: one closed body, and one body with what it stands on.
    #[test]
    fn the_scared_and_the_mice_stand_fast() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let one = |name: &str, m: &Manifold| {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
            };
            let to = |m: &Manifold, p: V3, a: f64| put(m, p[0], p[1], p[2], a);
            let bed = put(&sleeping_place(cfg, 7.4, 14.4, &mut Rng::new(191)), BED[0], BED[1], Z, 91.0);
            let orc = to(&scared_orc(cfg), ORC, 0.0);
            let raider = to(&mouse(cfg, Mouse::Clubs), RAIDER, 90.0);
            let shelf = skull(cfg, 35.8, 13.6, PH + 0.8, 2.6, 80.0);
            let log = crate::kits::village::rod(v(-9.0, 0.0, -1.7), v(9.0, 0.0, -1.7), 1.9, 24);
            let pairs = [
                ("orc", orc.clone(), bed.clone()),
                ("mouse on the bed", raider.clone(), bed),
                ("mouse on the ham", to(&mouse(cfg, Mouse::Eats), EATER, 0.0), ham(cfg, Z + 6.4)),
                ("mouse on the skull", to(&mouse(cfg, Mouse::Watches), LOOKOUT, 80.0), shelf),
                ("cat", scared_cat(cfg), log),
            ];
            for (name, m, under) in &pairs {
                one(name, m);
                one(&format!("{name} with its support"), &(m + under));
                let b = bounds(m);
                println!("{name} fdm {fdm}: {b:.1?}, in its support {:.2} mm3", (m ^ under).volume());
            }
            // the orc leans on the back wall but does not come through it, and the mouse does not reach it
            let back = bounds(&orc)[4];
            assert!(back > D - T + 0.4 && back < D - 0.8, "back of the orc at {back}");
            assert!((&orc ^ &raider).is_empty());
            // lookout: inside the plate and clear of the wall
            let b = bounds(&pairs[3].1);
            assert!(b[0] > W + 1.0, "{b:?}");
        }
    }
}
