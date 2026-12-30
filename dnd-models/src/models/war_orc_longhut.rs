//! Goblinoid War Camp (#189), batch 1: Orc Longhut (#191), 3x2. The hut of a clan, its ridge along the long side, with a
//! door 36 mm high in front. Pieces: `base`, with the walls, a hearth with a pot on a tripod, three sleeping places, a weapon
//! rack, stores and trophy poles at the door; `roof`, a heavy cover of stitched hides with a smoke hole, which lifts off.
//!
//! Detail pass (#2645): beside the right wall the fiercest warrior of the clan has fled onto a cask from a mouse. It stands
//! on one leg with its hands on its cheeks; the mouse shows it a piece of cheese. The axe lies where the orc dropped it, and
//! the cat sleeps through it all on a sack.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{rot, v};
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::place::Local;
use crate::kits::steppe_camp::{pot_tripod, rock, sack};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, chain, cyl, diff, hull, make_room, on_face, solid, sphere, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, Mud, PH, Roof, axe, banner, clan_mark, iron_plate, log, mud, put, round_shield, sleeping_place, stake, table,
    timber_walls, trophy_pole, tusk, weapon_rack,
};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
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
/// Beside the right wall: the cask with its radius and the height of its top, the mouse, the middle of the sack.
const CASK: [f64; 2] = [39.9, -7.0];
const CASK_R: f64 = 3.1;
const CASK_TOP: f64 = DEEP + 7.4;
const MOUSE: [f64; 2] = [38.2, -14.2];
const SACK: [f64; 2] = [40.3, 5.5];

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
    for (x, a) in [(-22.0, 91.0), (-6.6, 88.0), (8.8, 91.0)] {
        parts.push(put(&sleeping_place(cfg, 7.4, 14.4, rng), x, 11.7, Z, a));
    }
    // weapons on the right wall
    parts.push(put(&weapon_rack(cfg, 16.0, rng), W - T - 0.7, 1.0, Z, -90.0));
    parts.extend(stores(cfg, rng));
    parts.extend(yard(cfg, rng));
    parts.extend(scare(cfg));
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
    inside(round_shield(cfg, 3.0), "back", -25.0, 17.0);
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
    let ham = union(&[
        sphere(1.0, cfg.seg(20)).scale(1.9, 1.3, 1.2).translate(20.8, 12.6, top + 0.8),
        bone(cfg, v(22.0, 12.6, top + 0.8), v(24.0, 12.9, top + 0.8), 0.5),
    ]);
    out.push(ham);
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
    &union(&out) ^ &bx(-CX, CX, -CY, CY, ZW - 3.4, 120.0)
}

// ---------------------------------------------------------------- the orc and the mouse
// Nothing here draws random numbers: the rest of the hut stays as it was. Each being faces -Y in its own frame.

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The orc on its cask, the mouse before it, the dropped axe, and the cat on its sack.
fn scare(cfg: &Cfg) -> Vec<Manifold> {
    let axe = axe(cfg, 13.0).rotate(-90.0, 0.0, 0.0);
    vec![
        cask(cfg),
        sculpted(cfg, &scared_orc(cfg)),
        sculpted(cfg, &mouse(cfg)),
        // flat in the mud, its edge away from the wall
        put(&axe, 38.6, -28.0, PH + 0.2, -12.0),
        sack(cfg, SACK[0], SACK[1], PH - 0.4, 90.0, 1.5),
        sculpted(cfg, &cat(cfg)),
    ]
}

/// The cask, its head filled up to the rim so that there is something to stand on.
fn cask(cfg: &Cfg) -> Manifold {
    let [x, y] = CASK;
    let lid = cyl(x, y, CASK_TOP - 1.6, 0.8 * CASK_R, 1.6, cfg.seg(40));
    &barrel(cfg, x, y, DEEP, CASK_R, CASK_TOP - DEEP) + &lid
}

/// Orc warrior, 23 mm high, on its right leg, the left knee drawn up, both hands on its cheeks: it stares down at the mouse
/// and screams. The origin is under the sole.
fn scared_orc(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(CASK[0], CASK[1], CASK_TOP - 0.15), rot(0.0, 0.0, 0.0), 1.0);
    let finger = cfg.r_feature(0.38);
    let mut o = vec![
        // hips, belly, chest
        add(k.ell([0.0, 0.5, 9.8], [2.4, 2.0, 1.9]), 0.0),
        add(k.ell([0.0, 0.1, 12.0], [2.5, 2.2, 2.2]), 0.6),
        add(k.ell([0.0, 0.5, 15.0], [3.1, 2.2, 2.5]), 0.7),
        // bull neck
        add(k.cone([0.0, 0.1, 16.6], [0.0, -0.9, 18.6], 1.8, 1.35), 0.5),
        // the leg it stands on
        add(k.cone([-1.3, 0.4, 9.4], [-1.5, -1.1, 5.4], 1.55, 1.05), 0.4),
        add(k.cone([-1.5, -1.1, 5.4], [-0.5, 0.3, 1.3], 1.05, 0.7), 0.2),
        add(k.ell_r([-1.1, -0.1, 4.0], [0.95, 1.0, 1.5], rot(-19.0, 0.0, 0.0)), 0.3),
        add(k.cone([-0.5, 0.6, 0.65], [-0.5, -1.5, 0.55], 0.75, 0.7), 0.25),
        // the leg it has drawn up, the foot hanging
        add(k.cone([1.3, 0.3, 9.5], [2.0, -3.6, 9.0], 1.55, 1.1), 0.4),
        add(k.cone([2.0, -3.6, 9.0], [1.6, -2.2, 5.0], 1.05, 0.7), 0.2),
        add(k.ell_r([1.85, -2.6, 7.3], [0.95, 1.0, 1.5], rot(19.0, 0.0, 0.0)), 0.3),
        add(k.cone([1.6, -2.1, 4.6], [1.6, -3.7, 3.6], 0.75, 0.7), 0.25),
        sub(k.sphere([0.0, -2.3, 11.6], cfg.pick(0.3, 0.38)), 0.1), // navel
    ];
    for d in cfg.choose(vec![-0.6, 0.0, 0.6], vec![-0.5, 0.5]) {
        o.push(add(k.cone([-0.5 + 0.8 * d, -1.7, 0.5], [-0.5 + d, -2.5, 0.42], 0.42, finger), 0.06));
        o.push(add(k.cone([1.6 + 0.8 * d, -3.8, 3.5], [1.6 + d, -4.5, 3.6], 0.42, finger), 0.06));
    }
    // trousers of hide: a belt, a flap behind, rolled hems
    let belt: Vec<[f64; 3]> = (0..=16)
        .map(|i| f64::to_radians(22.5 * i as f64))
        .map(|a| [2.4 * a.sin(), 0.35 + 2.0 * a.cos(), 10.7])
        .collect();
    o.push(add(k.vine(&belt, &[cfg.pick(0.5, 0.6)]), 0.08));
    o.push(add(k.cuboid([0.0, -1.85, 10.7], [0.75, 0.4, 0.7], 0.2), 0.05));
    o.push(add(k.cuboid_r([0.0, 2.4, 8.9], [1.5, 0.45, 1.8], 0.3, rot(8.0, 0.0, 0.0)), 0.15));
    o.push(add(Ring(k.p(-0.75, -0.1, 2.3), k.dir(0.42, 0.55, -1.7), 0.82, 0.42), 0.05));
    o.push(add(Ring(k.p(1.65, -2.4, 5.6), k.dir(0.2, -0.6, 1.7), 0.82, 0.42), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.25 * s, -1.15, 15.4], [1.3, 0.85, 1.0]), 0.3));
        // arm, and the hand on the cheek
        o.push(add(k.sphere([3.0 * s, 0.2, 16.2], 1.35), 0.4));
        o.push(add(k.cone([3.1 * s, 0.1, 16.1], [3.6 * s, -2.9, 14.0], 1.15, 0.85), 0.3));
        o.push(add(k.cone([3.6 * s, -2.9, 14.0], [2.05 * s, -2.6, 18.1], 0.9, 0.62), 0.15));
        o.push(add(k.ell([1.95 * s, -2.55, 18.7], [0.62, 0.85, 0.95]), 0.15));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.5, 0.5]) {
            o.push(add(k.cone([1.95 * s, -2.5 + d, 19.0], [1.7 * s, -2.3 + 1.2 * d, 20.4], 0.42, finger), 0.05));
        }
    }
    // iron cap with a spike on the right shoulder
    o.push(add(k.ell_r([-3.2, 0.3, 16.8], [1.5, 1.6, 1.05], rot(0.0, -24.0, 0.0)), 0.05));
    o.push(add(k.cone([-3.4, 0.4, 17.6], [-3.9, 0.5, 19.2], 0.6, cfg.tip(0.2)), 0.05));

    let h = Local::new(k.p(0.0, -1.3, 19.9), rot(20.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.2], [1.75, 1.85, 1.85]), 0.3),
        add(h.ell([0.0, -0.75, -1.35], [1.45, 1.35, 1.1]), 0.3),
        // the scream
        sub(h.ell([0.0, -2.1, -1.3], [0.62, 0.75, 0.62]), 0.08),
        add(h.ell([0.0, -1.85, 0.0], [0.62, 0.5, 0.42]), 0.12),
        // topknot, which stands on end
        add(h.cone([0.0, 0.3, 1.7], [0.0, 0.5, 2.6], 0.7, 0.55), 0.15),
        add(Ring(h.p(0.0, 0.45, 2.5), h.dir(0.0, 0.2, 1.0), 0.5, 0.36), 0.04),
    ]);
    for (x, y) in cfg.choose(vec![(-0.8, 0.5), (0.0, 0.0), (0.8, 0.5), (0.0, 1.2)], vec![(-0.8, 0.5), (0.8, 0.5)]) {
        o.push(add(h.cone([0.4 * x, 0.5, 2.6], [x, 0.3 + y, 4.2], 0.45, finger), 0.06));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([1.5 * s, 0.1, 0.3], [3.0 * s, 0.6, 1.2], 0.7, cfg.r_feature(0.32)), 0.15));
        // tusks beside the mouth
        o.push(add(h.cone([0.85 * s, -1.75, -1.6], [1.0 * s, -2.25, -0.35], 0.4, cfg.pick(0.26, 0.5)), 0.05));
        // bulging eyes under raised brows
        o.push(add(h.sphere([0.72 * s, -1.4, 0.75], 0.58), 0.04));
        o.push(sub(h.sphere([0.66 * s, -1.98, 0.6], cfg.pick(0.22, 0.3)), 0.03));
        o.push(add(h.vine(&[[0.25 * s, -1.4, 1.65], [0.8 * s, -1.4, 1.6], [1.4 * s, -0.95, 1.2]], &[cfg.pick(0.3, 0.45)]), 0.08));
    }
    o
}

/// The mouse, 7 mm high with its cheese, on a clod: it looks up at the orc and holds the cheese over its head.
fn mouse(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(MOUSE[0], MOUSE[1], PH), rot(0.0, 0.0, 160.0), 1.0);
    let h = Local::new(k.p(0.0, -0.25, 3.9), k.r * rot(-20.0, 0.0, 0.0), 1.0);
    let limb = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.ell([0.0, 0.0, -0.2], [2.1, 1.9, 0.65]), 0.0),
        add(k.ell([0.0, 0.2, 1.7], [1.5, 1.4, 1.75]), 0.1),
        add(h.ell([0.0, 0.0, 0.0], [1.15, 1.15, 1.05]), 0.2),
        add(h.cone([0.0, -0.7, -0.2], [0.0, -1.65, -0.35], 0.68, cfg.pick(0.38, 0.5)), 0.2),
        add(h.sphere([0.0, -1.95, -0.3], cfg.pick(0.3, 0.45)), 0.04),
        // tail, round one side on the clod
        add(k.vine(&[[0.0, 1.4, 0.6], [1.2, 1.7, 0.4], [1.9, 0.8, 0.35], [2.0, -0.3, 0.3]], &[limb]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.25 * s, 0.4, 0.95], [0.95, cfg.pick(0.42, 0.56), 0.95]), 0.12));
        o.push(add(h.sphere([0.55 * s, -0.88, 0.3], cfg.pick(0.26, 0.34)), 0.03));
        o.push(add(k.cone([0.8 * s, -0.5, 0.4], [0.9 * s, -1.6, 0.36], 0.5, limb), 0.1));
        o.push(add(k.cone([1.0 * s, -0.4, 2.7], [1.8 * s, -1.4, 3.9], 0.5, limb), 0.1));
        o.push(add(k.cone([1.8 * s, -1.4, 3.9], [1.15 * s, -1.0, 5.4], limb, limb), 0.06));
    }
    // it rests on the crown of the head
    o.push(add(k.cuboid_r([0.0, -0.7, 5.8], [1.4, 1.0, 0.95], 0.2, rot(0.0, 0.0, 12.0)), 0.04));
    for q in [[-0.7, -1.8, 6.1], [0.9, -1.7, 5.6], [0.4, -0.5, 6.9], [-0.6, 0.45, 5.9]] {
        o.push(sub(k.sphere(q, 0.42), 0.03));
    }
    o
}

/// The cat, curled up on the sack with its chin on its tail, the face away from the wall.
fn cat(cfg: &Cfg) -> Vec<Op> {
    // the sack is 3.2 mm high above PH - 0.4
    let k = Local::new(v(SACK[0], SACK[1] - 0.6, PH + 2.45), rot(0.0, 0.0, 90.0), 1.0);
    let h = Local::new(k.p(-1.1, -1.35, 1.15), k.r * rot(12.0, 0.0, 18.0), 1.0);
    let tail = [[1.9, 0.8, 0.7], [2.2, -0.5, 0.6], [1.2, -1.7, 0.55], [-0.3, -2.05, 0.5]];
    let mut o = vec![
        add(k.ell([0.0, 0.1, 0.9], [2.2, 1.7, 1.15]), 0.0),
        add(k.ell([1.05, 0.0, 1.1], [1.1, 1.3, 1.05]), 0.12),
        add(k.vine(&tail, &[cfg.pick(0.5, 0.58)]), 0.08),
        add(h.ell([0.0, 0.0, 0.0], [1.0, 0.9, 0.85]), 0.12),
        add(h.ell([0.0, -0.75, -0.25], [0.5, 0.42, 0.38]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.6 * s, 0.1, 0.55], [0.78 * s, 0.15, 1.35], 0.5, cfg.r_feature(0.3)), 0.06));
        let lid = [[0.25 * s, -0.95, 0.12], [0.5 * s, -0.88, 0.0], [0.75 * s, -0.68, 0.14]];
        o.push(sub(h.vine(&lid, &[cfg.pick(0.14, 0.22)]), 0.03));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Orc and cask, mouse, cat and sack are one body each, keep clear of the wall and of each other, and stay on the plate.
    #[test]
    fn scare_holds_together() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let orc = &sculpted(cfg, &scared_orc(cfg)) + &cask(cfg);
            let mouse = sculpted(cfg, &mouse(cfg));
            let cat = &sculpted(cfg, &cat(cfg)) + &sack(cfg, SACK[0], SACK[1], PH - 0.4, 90.0, 1.5);
            // planks, rails and the frame of the slit stand out by up to 2.1 mm
            let wall = bx(0.0, W + 2.1, -D, D, 0.0, ZW);
            for (name, m) in [("orc", &orc), ("mouse", &mouse), ("cat", &cat)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                assert!((m ^ &wall).volume() < 1e-6, "{name} in the wall, fdm {fdm}");
                assert!(m.bounding_box().unwrap().max()[0] < CX, "{name} over the edge, fdm {fdm}");
            }
            assert!((&orc ^ &mouse).volume() + (&orc ^ &cat).volume() < 1e-6, "fdm {fdm}");
        }
    }
}
