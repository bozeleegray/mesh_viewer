//! Goblinoid War Camp (#189), batch 1: Warchief's Hall (#190), 3x3. A great hall of scrap timber with its gable to the
//! front. Pieces: `base`, with the walls, a throne of weapons and bones on a dais, a fire trench between two feast tables,
//! grog and plunder; `roof`, stitched hides on a boarded frame with tusks at both ends of the ridge and the skull of a giant
//! beast over the door, which lies on the walls and lifts off.
//!
//! Detail pass (#2657): the warchief is out. A kitchen goblin has climbed on his throne, with a soup pot for a crown and a ladle
//! for a scepter, and gives a speech. The pot has slipped over its eyes, so it does not see who listens: only a wolf, which
//! howls.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::v;
use crate::kits::arctic_village::fur;
use crate::kits::infernal::{bone, flame, horned_skull};
use crate::kits::steppe_camp::{rock, sack};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, chain, cone, cyl, cyl_y, diff, hull, make_room, on_face, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Gap, Mood, Mud, PH, Roof, along, axe, banner, beast_skull, bone_heap, boards, clan_mark, cleaver, goblin_head, iron_plate, log, mud,
    put, round_shield, spear, stake, table, timber_walls, trophy_pole, tusk,
};
use crate::kits::war_goblin::{Hound, hound, pot};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half side of the plate.
const C: f64 = 1.5 * G;
/// Half width and half depth of the hall (outer faces), and how far it stands back.
const W: f64 = 31.0;
const D: f64 = 29.5;
const CY: f64 = 4.0;
/// Height of the walls.
const ZW: f64 = 38.0;
/// Inner face of the back wall.
const Y1: f64 = CY + D - T;
/// Height at which things are set down: a little below the mean height of the floor.
const Z: f64 = PH - 0.3;
/// Fire trench: half width and ends.
const TRENCH: [f64; 3] = [3.2, -5.0, 12.0];

/// Where the throne stands, and the wolf between the fire and the left table, with its turn (degrees).
const THRONE: [f64; 3] = [0.0, 24.6, Z + 2.6];
const WOLF: [f64; 3] = [-9.6, -2.0, 165.0];

const ROOF: Roof = Roof { hw: W, hl: D, z1: ZW, t: T, over: 2.2 };

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(190);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("roof", roof(cfg, &mut rng))];
    make_room(&mut pieces, "roof", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [tx, t0, t1] = TRENCH;
    let ground = Mud {
        level: &[[-W, W, CY - D, CY + D]],
        ruts: &[[-5.6, -38.0, -4.6, -27.0], [5.0, -38.0, 5.4, -27.0], [-37.0, -36.4, 37.0, -34.8]],
        prints: &[
            [-1.8, -34.0, 88.0, 4.4], [1.6, -30.6, 95.0, 4.4], [-1.6, -27.4, 84.0, 4.4], [2.0, -20.0, 92.0, 4.2],
            [-2.2, -15.6, 86.0, 4.2], [18.0, -33.0, 20.0, 4.0], [23.0, -31.0, 12.0, 4.0], [-22.0, -33.4, 160.0, 4.0],
            [-27.0, -31.4, 172.0, 4.0], [35.4, -8.0, 84.0, 3.8], [34.4, 0.0, 95.0, 3.8], [-35.0, 12.0, -92.0, 3.8],
        ],
        pits: &[[-tx, tx, t0, t1, 1.2]],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    let gaps = [
        ("front", vec![Gap::door(0.0, 20.0, 32.0)]),
        ("left", vec![Gap::slit(-13.0, 21.0), Gap::slit(12.0, 23.0)]),
        ("right", vec![Gap::slit(-11.0, 22.4), Gap::slit(14.0, 20.6)]),
        ("back", vec![Gap::slit(-21.0, 22.0), Gap::slit(21.0, 23.0)]),
    ];
    let walls = timber_walls(cfg, 2.0 * W, 2.0 * D, ZW, rng, &gaps, &[13.0]);
    parts.push(union(&[vec![walls], dressing(cfg, rng)].concat()).translate(0.0, CY, 0.0));
    parts.extend(fire(cfg, rng));
    parts.extend(dais(cfg, rng));
    parts.push(put(&throne(cfg, rng), THRONE[0], THRONE[1], THRONE[2], 0.0));
    parts.push(put(&pretender(cfg), THRONE[0], THRONE[1], THRONE[2], 0.0));
    parts.push(put(&hound(cfg, Hound::Howling), WOLF[0], WOLF[1], Z, WOLF[2]));
    parts.extend(feast(cfg, rng));
    parts.extend(stores(cfg, rng));
    parts.extend(yard(cfg, rng));
    &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// What hangs on the walls, about the middle of the hall. Outside: banners, shields, scrap iron and clan marks; inside:
/// banners beside the throne, shields and trophies.
fn dressing(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mut hang = |m: Manifold, face: &str, u: f64, y: f64, z: f64| {
        out.push(on_face(&m.translate(u, y, z), face, 2.0 * W, 2.0 * D));
    };
    let (l, r) = (banner(cfg, 7.4, 17.0, 0, rng), banner(cfg, 7.0, 15.0, 1, rng));
    hang(l, "front", -21.4, -1.0, 34.4);
    hang(r, "front", 21.8, -1.0, 34.0);
    hang(iron_plate(cfg, 7.0, 5.0, rng), "front", -21.0, -0.9, 7.4);
    hang(round_shield(cfg, 3.3), "front", 17.6, -0.9, 8.6);
    hang(round_shield(cfg, 2.9), "front", 25.0, -0.9, 7.2);
    for (face, k) in [("left", 0.0), ("right", 1.4), ("back", -1.6)] {
        hang(iron_plate(cfg, 6.6, 4.8, rng), face, -20.6 + k, -0.9, 33.2);
        hang(iron_plate(cfg, 5.2, 6.4, rng), face, 22.0 - k, -0.9, 7.6);
        hang(clan_mark(cfg, if face == "left" { 2 } else { 1 }, 4.4), face, k, -0.8, 27.0);
        hang(round_shield(cfg, 3.4), face, -7.6 - k, -0.9, 7.4);
        hang(round_shield(cfg, 2.8), face, 4.6 + k, -0.9, 6.8);
        hang(iron_plate(cfg, 4.6, 3.6, rng), face, -21.0, -0.9, 6.4);
    }
    // inside, seen from the hall: the face turned round and moved to the inner side of the wall
    let mut inside = |m: Manifold, face: &str, u: f64, z: f64| {
        let m = m.translate(u, -0.4, z).rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        out.push(on_face(&m, face, 2.0 * W, 2.0 * D));
    };
    let (a, b) = (banner(cfg, 7.0, 17.0, 2, rng), banner(cfg, 7.0, 16.0, 0, rng));
    inside(a, "back", -14.6, 33.2);
    inside(b, "back", 14.6, 33.0);
    for (face, u, s) in [("left", -3.0, 3.2), ("left", 21.0, 2.8), ("right", 2.0, 3.0), ("right", -21.0, 3.2)] {
        inside(round_shield(cfg, s), face, u, 25.0);
        let blades = [axe(cfg, 11.0), cleaver(cfg, 11.0)];
        for (q, m) in [-1.0, 1.0].into_iter().zip(blades) {
            inside(m.rotate(0.0, 38.0 * q, 0.0).translate(-3.4 * q, -0.2, -4.4), face, u, 25.0);
        }
    }
    for u in [-19.0, 19.0] {
        // skull on a peg
        let head = union(&[horned_skull(cfg, 0.0, -1.2, 0.0, 1.8, 0.0, true), bx(-1.0, 1.0, -1.4, 1.2, 0.4, 2.0)]);
        inside(head, "front", u, 24.0);
    }
    out
}

/// The fire trench: kerb of field stones, embers, burning logs and an iron spit with a roast at the far end.
fn fire(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [tx, t0, t1] = TRENCH;
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        let mut y = t0 + 0.6;
        while y < t1 {
            out.push(rock(cfg, q * (tx + 0.7), y, PH + 0.1, 1.35, rng, 0.8, 0.12));
            y += 2.0;
        }
    }
    for y in [t0 - 0.4, t1 + 0.4] {
        out.extend([-2.2, 0.0, 2.2].map(|x| rock(cfg, x, y, PH + 0.1, 1.35, rng, 0.8, 0.12)));
    }
    for _ in 0..cfg.choose(46, 26) {
        let (x, y) = (rng.uniform(-tx + 0.4, tx - 0.4), rng.uniform(t0 + 0.6, t1 - 0.6));
        out.push(rock(cfg, x, y, 1.4, rng.uniform(0.7, 1.0), rng, 0.8, 0.2));
    }
    for (a, b) in [(v(-2.0, 2.0, 1.9), v(1.8, 6.4, 2.6)), (v(2.0, 3.0, 1.9), v(-1.6, 8.0, 2.9)), (v(-1.8, 7.0, 1.8), v(1.8, 10.6, 2.3))] {
        out.push(log(cfg, a, b, 0.9, rng));
    }
    out.push(flame(cfg, 0.2, 5.4, 1.8, 5.6, 1.5, rng, 5));
    out.push(flame(cfg, -0.6, 8.8, 1.8, 4.4, 1.3, rng, 4));
    // spit across the trench
    let y = 7.0;
    for q in [-1.0, 1.0] {
        let x = q * (tx + 2.0);
        out.push(log(cfg, v(x, y, DEEP), v(x, y, 11.6), 0.8, rng));
        out.extend([-1.0, 1.0].map(|k| stake(cfg, v(x, y, 10.6), v(x, y + 1.7 * k, 13.2), 0.6)));
    }
    let bar = cfg.pick(0.5, 0.6);
    out.push(chain(&[v(-tx - 3.4, y, 11.9), v(tx + 3.4, y, 11.9)], &[bar], 12));
    out.push(chain(&[v(tx + 3.4, y, 11.9), v(tx + 3.4, y - 1.8, 11.9), v(tx + 4.6, y - 1.8, 11.9)], &[bar], 12));
    out.push(roast(cfg).translate(0.0, y, 11.9));
    out
}

/// Boar on a spit along X, about the origin.
fn roast(cfg: &Cfg) -> Manifold {
    let e = |x: f64, z: f64, a: f64, b: f64, c: f64| sphere(1.0, cfg.seg(24)).scale(a, b, c).translate(x, 0.0, z);
    let s = cfg.seg(14);
    let mut out = vec![
        hull(&[e(-1.4, 0.0, 1.5, 1.4, 1.5), e(1.1, 0.1, 1.5, 1.5, 1.7)]),
        hull(&[e(2.4, 0.2, 1.1, 1.1, 1.2), e(4.0, -0.2, 0.5, 0.6, 0.6)]),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(1.6, q * 0.9, -0.7), v(2.4, q * 1.1, -1.9), v(1.8, q * 1.1, -2.7)], &[0.75, 0.55, 0.5], s));
        out.push(chain(&[v(-1.8, q * 0.9, -0.6), v(-2.8, q * 1.1, -1.8), v(-2.2, q * 1.1, -2.7)], &[0.8, 0.55, 0.5], s));
        out.push(tusk(cfg, &[v(3.4, q * 0.4, -0.3), v(3.9, q * 0.95, 0.0), v(3.8, q * 1.05, 0.9)], 0.42));
        out.push(sphere(0.55, 10).translate(2.0, q * 0.8, 1.2));
    }
    union(&out)
}

/// Dais of split logs in two steps against the back wall.
fn dais(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (hx, y0, h) in [(11.0, 16.6, 1.3), (8.6, 19.0, 2.6)] {
        out.push(bx(-hx, hx, y0, Y1 + 0.4, DEEP, Z + h));
        let front = boards(cfg, [-hx, hx], [DEEP, Z + h], rng, [0.2, 0.5], false);
        out.push(front.translate(0.0, y0, 0.0));
        // gaps between the planks of the tread
        let mut x = -hx + rng.uniform(1.8, 3.0);
        let mut cuts = Vec::new();
        let g = cfg.pick(0.16, 0.25);
        while x < hx - 1.2 {
            cuts.push(bx(x - g, x + g, y0 - 1.0, Y1 - 0.8, Z + h - 0.4, Z + h + 1.0));
            x += rng.uniform(2.2, 3.4);
        }
        let k = out.len() - 2;
        out[k] = diff(&out[k], &cuts);
    }
    for (x, a) in [(-9.6, 20.0), (9.8, -24.0)] {
        out.push(skull(cfg, x, 17.8, Z + 2.5, 2.9, a));
    }
    out
}

/// The throne, facing -Y, on the origin: a seat walled with long bones, a back with a fan of weapons, ribs that curve
/// round the sitter, skulls under the hands and a fur.
fn throne(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = vec![
        bx(-4.6, 4.6, -3.2, 4.4, -0.4, 5.4),
        hull(&[bx(-4.6, 4.6, 2.6, 4.6, 5.0, 5.2), bx(-3.4, 3.4, 3.2, 4.8, 16.0, 16.2)]),
        fur(cfg, -3.9, 3.9, -3.9, 2.9, 5.3, rng),
    ];
    // bones stand round the seat
    for i in 0..5 {
        let x = -4.0 + 2.0 * i as f64;
        out.push(bone(cfg, v(x, -3.4, 0.3), v(x + rng.uniform(-0.3, 0.3), -3.4, 4.7), 0.62));
    }
    for q in [-1.0, 1.0] {
        for i in 0..3 {
            let y = -1.8 + 2.3 * i as f64;
            out.push(bone(cfg, v(q * 4.8, y, 0.3), v(q * 4.8, y + rng.uniform(-0.3, 0.3), 4.7), 0.6));
        }
        // arms
        out.push(bone(cfg, v(q * 5.2, -3.4, 0.0), v(q * 5.4, -3.4, 8.4), 0.8));
        out.push(log(cfg, v(q * 5.4, -4.0, 8.8), v(q * 4.4, 4.0, 9.4), 0.95, rng));
        out.push(skull(cfg, q * 5.4, -3.6, 10.5, 2.7, 0.0));
        // ribs from the back
        for (i, z) in [10.6, 12.8, 15.0].into_iter().enumerate() {
            let k = 1.0 - 0.14 * i as f64;
            let pts = [v(q * 3.0, 3.6, z), v(q * 5.6 * k, 2.4, z + 0.8), v(q * 6.0 * k, -0.2, z + 2.0), v(q * 4.8 * k, -1.8, z + 3.0)];
            out.push(tusk(cfg, &pts, 0.72));
        }
    }
    // fan of weapons
    let fan = [(-58.0, axe(cfg, 13.0)), (-34.0, cleaver(cfg, 15.0)), (-12.0, spear(cfg, 18.0)), (12.0, axe(cfg, 17.0)), (34.0, cleaver(cfg, 15.0)), (58.0, axe(cfg, 13.0))];
    for (a, m) in fan {
        out.push(m.rotate(0.0, a, 0.0).translate(0.05 * a, 4.3, 9.4));
    }
    // the backrest: slats of bone and a skull over the head
    for x in [-2.4, -0.8, 0.8, 2.4] {
        out.push(bone(cfg, v(x, 2.9, 7.0), v(0.86 * x, 3.2, 14.6), 0.6));
    }
    out.push(horned_skull(cfg, 0.0, 3.2, 15.6, 2.1, 0.0, true));
    union(&out)
}

/// Two feast tables with a bench each along the walls, and what is left on them.
fn feast(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let s = cfg.seg(28);
    let rim = cfg.pick(0.5, 0.7);
    let plate = |r: f64| union(&[cyl(0.0, 0.0, -0.3, r, 0.9, s), torus(r - 0.4, rim * 0.8, 8, s).translate(0.0, 0.0, 0.6)]);
    let mug = union(&[
        diff(&cone(0.0, 0.0, -0.3, 1.15, 1.0, 2.7, s), &[cyl(0.0, 0.0, 1.8, 1.0 - rim, 3.0, s)]),
        torus(0.9, cfg.pick(0.35, 0.5), 8, 16).rotate(90.0, 0.0, 0.0).translate(1.2, 0.0, 1.2),
    ]);
    let ham = union(&[
        hull(&[sphere(1.0, 16).scale(1.5, 1.2, 1.2).translate(0.0, 0.0, 0.9), sphere(0.6, 12).translate(1.9, 0.0, 0.8)]),
        bone(cfg, v(1.6, 0.0, 0.8), v(3.4, 0.0, 0.8), 0.5),
    ]);
    let ribs = union(&[
        vec![bx(-2.0, 2.0, 0.6, 1.4, -0.2, 0.9)],
        [-1.6, -0.5, 0.6, 1.7].map(|x| tusk(cfg, &[v(x, 1.0, 0.4), v(x, 0.0, 1.8), v(x, -1.3, 1.6)], 0.5)).to_vec(),
    ].concat());
    for q in [-1.0, 1.0] {
        let (x, y, h) = (q * 18.6, 3.0, 7.4);
        out.push(put(&table(cfg, 21.0, 7.0, h, rng), x, y, Z, 90.0));
        out.push(put(&table(cfg, 19.0, 2.6, 4.2, rng), q * 25.4, y - 0.6, Z, 90.0));
        let top = Z + h;
        let mut set = |m: &Manifold, dx: f64, dy: f64, a: f64| out.push(put(m, x + q * dx, y + dy, top, a));
        set(&plate(2.3), 0.0, -7.0, 0.0);
        set(&ham, 0.0, -7.0, 40.0 * q);
        set(&plate(2.0), 1.0, 6.4, 0.0);
        set(&ribs, 1.0, 6.4, 70.0);
        set(&mug, 1.8, -3.4, 30.0);
        set(&mug, -1.6, -1.6, 200.0);
        set(&mug, 1.6, 2.6, 120.0);
        set(&skull(cfg, 0.0, 0.0, 1.0, 2.5, 0.0), -1.4, 2.0, -70.0 * q);
        // a knife stuck in the board
        let knife = cleaver(cfg, 6.0).rotate(170.0, 0.0, 0.0).translate(0.0, 0.0, 5.0);
        set(&knife, -0.6, -4.2 + 9.0 * f64::from(q > 0.0), 25.0);
    }
    // bones thrown under and beside the tables
    for (x, y, a) in [(-12.4, -3.0, 20.0), (11.6, 9.0, -50.0), (-11.8, 12.6, 80.0), (12.6, -8.0, 130.0), (9.4, 14.0, 10.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.8;
        out.push(bone(cfg, v(x, y, PH + 0.3) - d, v(x, y, PH + 0.3) + d, 0.52));
    }
    out
}

/// Grog in the right front corner, plunder in the left one, a log basket and spears by the dais.
fn stores(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        barrel(cfg, 24.6, -16.8, Z, 3.0, 8.2),
        barrel(cfg, 18.2, -17.6, Z, 2.8, 7.4),
        barrel(cfg, 24.8, -10.8, Z, 2.7, 7.0),
        sack(cfg, -18.0, -11.6, Z, 40.0, 1.15),
        sack(cfg, -25.2, -11.0, Z, 100.0, 1.1),
    ];
    // chest with coins, a shield and swords leaning on the wall
    let (cx, cy) = (-22.6, -17.0);
    let s = cfg.seg(28);
    let e = cfg.pick(0.7, 1.0);
    let body = diff(&bx(-4.0, 4.0, -2.4, 2.4, 0.0, 4.4), &[bx(-4.0 + e, 4.0 - e, -2.4 + e, 2.4 - e, 3.2, 9.0)]);
    let bands = [-2.6, 2.6].map(|x| bx(x - 0.6, x + 0.6, -2.8, 2.8, 0.0, 3.6));
    let lid = hull(&[bx(-4.0, 4.0, 2.0, 3.4, 3.8, 9.0), bx(-4.0, 4.0, 3.0, 4.2, 4.6, 8.2)]);
    let mut chest = vec![body, bands[0].clone(), bands[1].clone(), lid, sphere(1.0, s).scale(3.6, 2.0, 1.5).translate(0.0, 0.0, 3.4)];
    let (cr, ch) = (cfg.pick(0.8, 1.05), cfg.pick(0.6, 0.9));
    for _ in 0..cfg.choose(26, 14) {
        let (x, y) = (rng.uniform(-3.0, 3.0), rng.uniform(-1.6, 1.6));
        let z = 3.4 + 1.5 * (1.0 - (x / 3.6).powi(2) - (y / 2.0).powi(2)).max(0.0).sqrt();
        let coin = cyl(0.0, 0.0, -ch / 2.0, cr, ch, 12).rotate(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), 0.0);
        chest.push(coin.translate(x, y, z));
    }
    // lid against the front wall
    out.push(put(&union(&chest), cx, cy, Z, 180.0));
    out.push(put(&bone_heap(cfg, 3.6, rng), 21.6, 22.0, Z, 0.0));
    let logs = [(0.0, 0.7), (2.2, 0.7), (4.4, 0.7), (1.1, 2.6), (3.3, 2.6), (2.2, 4.5)];
    for (dx, dz) in logs {
        out.push(log(cfg, v(-26.4 + dx, 20.0, Z + dz), v(-26.4 + dx, 29.0, Z + dz + 0.1), 1.15, rng));
    }
    for (x, l) in [(-12.0, 27.0), (12.2, 26.0)] {
        // spears lean on the back wall beside the banners
        out.push(along(&spear(cfg, l), v(x, Y1 - 3.6, Z - 0.2), v(x, Y1 - 0.9, Z + 25.0)));
    }
    out
}

/// In front of the hall: stakes on both sides of the way in, trophy poles, bones; firewood behind it.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        out.push(put(&trophy_pole(cfg, 27.0, rng), q * 13.4, -31.6, DEEP, -6.0 * q));
        // a low bank with stakes that point outward
        let bank = [17.6, 34.6].map(|x| sphere(1.0, cfg.seg(24)).scale(2.6, 2.4, 2.0).translate(q * x, -31.4, PH - 0.4));
        out.push(hull(&bank));
        for i in 0..5 {
            let x = q * (18.0 + 4.0 * i as f64 + rng.uniform(-0.4, 0.4));
            let (dx, h) = (rng.uniform(-0.8, 0.8), rng.uniform(8.6, 11.4));
            out.push(stake(cfg, v(x, -30.4, DEEP), v(x + dx, -36.6, PH + h), 1.05));
        }
    }
    for (x, y, a) in [(8.6, -36.0, 30.0), (-9.0, -35.4, -20.0), (35.6, 16.0, 80.0), (-35.4, -14.0, 100.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.9;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    out.push(skull(cfg, 35.2, 21.0, PH + 0.9, 2.8, 60.0));
    out.push(skull(cfg, -35.2, -20.0, PH + 0.9, 2.8, -70.0));
    for (x, dz) in [(0.0, 0.8), (1.9, 0.8), (0.95, 2.4)] {
        let y = CY + D + 1.5 + x;
        out.push(log(cfg, v(-14.0, y, Z + dz), v(-1.0, y, Z + dz + 0.2), 1.0, rng));
        out.push(log(cfg, v(1.4, y, Z + dz), v(13.0, y, Z + dz + 0.2), 1.0, rng));
    }
    out
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let places = [-20.0, -10.0, 0.0, 10.0, 20.0];
    let hole = [-5.0, ROOF.slope() - 8.5, 3.0];
    let mut out = ROOF.frame(cfg, rng, &places);
    out = vec![diff(&union(&out), &[ROOF.hole(cfg, hole)])];
    let patches = [(-19.0, 9.0, 4.4, false), (6.0, 29.0, 4.0, false), (21.0, 16.0, 3.6, false), (-6.0, 33.0, 3.4, false), (17.0, 8.0, 4.6, true), (-22.0, 26.0, 4.2, true), (19.0, 31.0, 3.4, true)];
    out.extend(ROOF.hides(cfg, rng, 10.0, &patches, Some(hole)));
    out.extend(ROOF.ridge_log(cfg, rng, 11.0));
    // front gable: the skull on two stakes, scrap iron and shields beside it; back gable: a clan mark
    let gable = |m: Manifold, face: &str, u: f64, y: f64, z: f64| on_face(&m.translate(u, y, z), face, 2.0 * D, 2.0 * W);
    let z = ZW + 3.4;
    out.push(gable(beast_skull(cfg, 6.4), "right", 0.0, -0.9, z));
    for q in [-1.0, 1.0] {
        let peg = chain(&[v(q * 3.6, 1.0, 1.6), v(q * 2.6, -4.4, 1.0)], &[0.95], cfg.seg(14));
        out.push(gable(peg, "right", 0.0, -0.9, z));
        out.push(gable(round_shield(cfg, 3.2), "right", q * 15.4, -0.9, ZW + 5.4));
        out.push(gable(iron_plate(cfg, 5.4, 4.0, rng), "right", q * 22.4, -0.9, ZW + 3.6));
        let tip = tusk(cfg, &[v(q * 7.0, 0.6, 0.0), v(q * 9.4, -1.8, 0.6), v(q * 10.6, -2.4, 3.6)], 1.1);
        out.push(gable(tip, "right", 0.0, -0.9, ZW + 2.0));
    }
    out.push(gable(clan_mark(cfg, 0, 6.0), "left", 0.0, -0.8, ZW + 13.0));
    out.push(gable(iron_plate(cfg, 7.0, 4.4, rng), "left", -14.0, -0.9, ZW + 5.0));
    out.push(gable(round_shield(cfg, 3.2), "left", 13.6, -0.9, ZW + 5.4));
    // pegs through the lower edge of the hides
    let pins: Vec<Manifold> = [-15.0, -5.0, 5.0, 15.0].map(|x| cyl_y(x, 0.0, 0.8, -1.2, 1.2, 12)).to_vec();
    out.push(ROOF.on_slope(&union(&pins).translate(0.0, 2.4, 2.4), false));
    let m = union(&out).rotate(0.0, 0.0, -90.0).translate(0.0, CY, 0.0);
    // nothing hangs below the top of the walls but the lips and the lower edge of the hides
    &m ^ &bx(-C, C, -C, C, ZW - 3.4, 120.0)
}

/// The kitchen goblin on the throne, in the frame of `throne`: its feet do not reach the edge of the dais, one hand holds
/// up the ladle, the other one stresses a word.
fn pretender(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let head = v(0.0, -1.3, 12.4);
    let mut out = vec![
        chain(&[v(0.0, -0.5, 6.7), v(0.0, -0.8, 10.0)], &[1.45, 1.2], s),
        // a full belly, and the knot of its apron on it
        e([0.0, -1.3, 7.7], [1.5, 1.35, 1.45]),
        e([0.0, -2.6, 8.0], [0.5, 0.45, 0.45]),
        goblin_head(cfg, Mood::Laughs, [v(2.5, 0.4, -0.5), v(3.3, 0.7, -1.2)]).translate(head[0], head[1], head[2]),
    ];
    // the pot, upside down: its rim lies on the nose, and its handle is the chin strap
    let r = 2.0;
    let crown = pot(cfg, r).translate(0.0, 0.0, 2.55 * r).rotate(180.0, 0.0, 0.0);
    out.push(crown.rotate(0.0, 6.0, 0.0).translate(head[0], head[1] + 0.1, head[2] + 0.15 + 1.75 * r));
    for q in [-1.0, 1.0] {
        // the legs stick out over the edge of the seat
        out.push(chain(&[v(q * 0.8, -0.9, 6.5), v(q * 1.2, -4.0, 6.7), v(q * 1.3, -4.9, 4.5)], &[0.9, 0.72, 0.58], s));
        out.push(e([q * 1.35, -5.4, 4.1], [0.7, 1.15, 0.55]));
    }
    // the ladle, its bowl open to the front
    let (hand, top) = (v(-2.9, -3.9, 11.8), v(-3.4, -4.4, 17.2));
    let handle = hand - (top - hand) * 0.35;
    out.push(chain(&[v(-1.2, -0.8, 9.8), v(-2.8, -2.0, 9.9), hand], &[0.68, 0.6, 0.58], s));
    out.push(e([hand[0], hand[1], hand[2]], [0.85, 0.85, 0.75]));
    out.push(chain(&[handle, top], &[cfg.pick(0.45, 0.58)], 12));
    let bowl = diff(&sphere(1.6, cfg.seg(24)), &[sphere(cfg.pick(1.1, 0.95), 16).translate(0.0, -0.95, 0.1)]);
    out.push(bowl.translate(top[0], top[1], top[2] + 1.2));
    // the other hand, open
    let palm = v(2.9, -4.2, 12.0);
    out.push(chain(&[v(1.2, -0.8, 9.8), v(2.8, -2.1, 10.0), palm], &[0.68, 0.6, 0.58], s));
    out.push(e([palm[0], palm[1], palm[2] + 0.2], [0.8, 0.6, 0.75]));
    for t in cfg.choose(vec![-0.75, 0.0, 0.75], vec![-0.6, 0.6]) {
        out.push(chain(&[palm + v(0.6 * t, 0.0, 0.5), palm + v(1.1 * t, -0.3, 1.7 - 0.3 * t.abs())], &[cfg.pick(0.36, 0.5)], 10));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// The goblin is one body and sits on the throne; the wolf keeps clear of the spit.
    #[test]
    fn the_court_is_in_its_place() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let goblin = pretender(cfg);
            assert_eq!(bodies(&goblin), 1, "fdm {fdm}");
            assert_eq!(bodies(&(&goblin + &throne(cfg, &mut Rng::new(190)))), 1, "with the throne, fdm {fdm}");
            let wolf = put(&hound(cfg, Hound::Howling), WOLF[0], WOLF[1], Z, WOLF[2]);
            let spit = bx(-TRENCH[0] - 3.9, 0.0, 6.2, 7.8, 5.0, 16.0);
            assert!((&wolf ^ &spit).is_empty(), "fdm {fdm}");
        }
    }
}
