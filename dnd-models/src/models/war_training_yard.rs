//! Goblinoid War Camp (#189), batch 3: Training Yard (#198), 3x2, solid scenery in one piece. Two archery butts behind a
//! firing line, an obstacle beam over stakes, two pells, three straw soldiers, a rack of weapons, and the platform of the
//! drill-master with a war drum.
//!
//! Detail pass (#2517): training goes badly. Halfway along the beam a goblin recruit has frozen over the stakes and hugs it;
//! a hen on her way across has walked onto its back, and her three chicks wait in line behind it. The straw soldier with the
//! shield has knocked out a second recruit. A crow sits on a butt, the safest place in the yard, with an arrow in its beak.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, rot, v};
use crate::kits::goblin::{self, Mood};
use crate::kits::infernal::bone;
use crate::kits::place::Local;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cone, on_face, solid, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::war::{
    DEEP, Mud, PH, along, boards, clan_mark, cleaver, iron_plate, log, mud, put, round_shield, stake, table, tie, trophy_pole, weapon_rack,
};
use crate::kits::war_yard::{arrow, butt, dummy, pell, war_drum};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Half sides of the plate.
const CX: f64 = 1.5 * G;
const CY: f64 = G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Platform: center, half width, half depth, and the height of its deck.
const STAGE: [f64; 2] = [25.0, 15.9];
const SW: f64 = 12.0;
const SD: f64 = 8.5;
const DECK: f64 = PH + 8.4;
/// Obstacle beam: its two ends, its y and the height of its axis.
const BEAM: [f64; 4] = [-34.5, -1.5, -17.5, 8.3];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(198);
    let rng = &mut rng;
    // files of soldiers have marched to and fro in front of the dummies, and archers stood at their line
    let mut prints = Vec::new();
    for i in 0..7 {
        for (row, y) in [-13.2, -9.8].into_iter().enumerate() {
            let x = -30.0 + 5.0 * i as f64 + 2.4 * row as f64;
            prints.push([x, y + rng.uniform(-0.4, 0.4), if row == 0 { 0.0 } else { 180.0 } + rng.uniform(-9.0, 9.0), 4.0]);
        }
    }
    prints.extend([[-29.4, -3.8, 88.0, 4.0], [-26.0, -4.2, 97.0, 4.0], [-15.0, -3.8, 85.0, 4.0], [-11.4, -4.2, 95.0, 4.0]]);
    prints.extend([[11.0, -10.6, 85.0, 4.0], [14.6, -10.2, 100.0, 4.0], [22.0, -14.0, 70.0, 4.0], [8.8, 5.6, 130.0, 4.0], [1.0, 6.0, 60.0, 4.0]]);
    let ground = Mud { level: &[], ruts: &[[-20.0, -2.0, -20.0, 12.0]], prints: &prints, pits: &[] };
    let mut parts = vec![mud(cfg, CX, CY, rng, &ground)];
    parts.extend(range(cfg, rng));
    parts.extend(beam(cfg, rng));
    parts.push(put(&pell(cfg, 19.0, true, rng), 3.8, 10.4, Z, 0.0));
    parts.push(put(&pell(cfg, 16.6, false, rng), -1.8, 1.4, Z, 40.0));
    parts.push(put(&dummy(cfg, 0, rng), 11.6, -4.6, Z, -6.0));
    parts.push(put(&dummy(cfg, 1, rng), 27.0, -7.0, Z, 8.0));
    parts.push(put(&dummy(cfg, 2, rng), 32.0, -17.0, Z, -4.0));
    parts.push(put(&weapon_rack(cfg, 12.0, rng), 3.4, 22.8, Z, 0.0));
    parts.push(platform(cfg, rng).translate(STAGE[0], STAGE[1], 0.0));
    parts.extend(stores(cfg, rng));
    parts.push(sculpted(cfg, &clinger(cfg)));
    parts.push(sculpted(cfg, &hen(cfg)));
    parts.extend(CHICKS.into_iter().map(|(at, turn, tilt)| sculpted(cfg, &chick(cfg, at, turn, tilt))));
    parts.push(&sculpted(cfg, &beaten(cfg)) ^ &bx(-CX, CX, -CY, CY, DEEP, 30.0));
    parts.push(&sculpted(cfg, &cooking_pot(cfg)) ^ &bx(-CX, CX, -CY, CY, DEEP, 30.0));
    parts.push(sculpted(cfg, &crow(cfg)));
    filled(vec![("base", &union(&parts) ^ &bx(-CX, CX, -CY, CY, 0.0, 90.0))])
}

/// The butts, straw that fell out of them, the log that marks the firing line, and a basket of arrows.
fn range(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let y = 19.2;
    let mut out = vec![
        put(&butt(cfg, &[[0.5, 0.6], [-2.8, 1.8], [2.4, -2.6]], rng), -28.4, y, Z, 0.0),
        put(&butt(cfg, &[[-0.9, -0.4], [3.4, 2.2]], rng), -12.6, y, Z, 0.0),
        log(cfg, v(-34.4, -6.6, 1.9), v(-7.6, -6.6, 2.0), 1.05, rng),
    ];
    for x in [-28.0, -12.0] {
        out.push(sphere(1.0, 20).scale(4.0, 2.0, 1.0).translate(x, y - 1.6, PH - 0.1));
    }
    // two shots that missed
    for (x, y, dx) in [(-20.4, 17.6, 0.12), (-6.6, 13.0, -0.2)] {
        let p = v(x, y, DEEP);
        out.push(along(&arrow(cfg, 7.4), p, p + v(dx, -0.8, 1.0)));
    }
    let (bx0, by0) = (-35.0, -2.0);
    out.push(cone(bx0, by0, Z - 0.4, 1.7, 2.1, 5.0, 28));
    for z in [0.8, 2.6, 4.5] {
        out.push(torus(1.75 + 0.07 * z, cfg.pick(0.42, 0.55), 8, 28).translate(bx0, by0, Z - 0.4 + z));
    }
    for k in 0..5 {
        let a = 1.2566 * k as f64 + 0.3;
        let p = v(bx0 + 0.9 * a.cos(), by0 + 0.9 * a.sin(), Z + 3.0);
        out.push(along(&arrow(cfg, 8.0), p, p + v(0.12 * a.cos(), 0.12 * a.sin(), 1.0)));
    }
    out
}

/// Beam on three pairs of crossed poles, stakes in the mud below it, and two stumps to climb up.
fn beam(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x0, x1, y, z] = BEAM;
    let mut out = vec![log(cfg, v(x0, y, z), v(x1, y, z + 0.2), 1.5, rng)];
    for x in [x0 + 3.4, (x0 + x1) / 2.0, x1 - 3.4] {
        for q in [-1.0, 1.0] {
            out.push(log(cfg, v(x + 0.5 * q, y - 3.0 * q, DEEP), v(x + 0.5 * q, y + 1.4 * q, 10.4), 0.95, rng));
        }
        out.extend([-1.9, 1.9].map(|d| tie(cfg, v(x + d, y, z), v(1.0, 0.0, 0.0), 1.55)));
    }
    for i in 0..8 {
        let x = x0 + 6.4 + 2.9 * i as f64;
        let q = if i % 2 == 0 { -1.0 } else { 1.0 };
        out.push(stake(cfg, v(x, y + 1.3 * q, DEEP), v(x + rng.uniform(-0.4, 0.4), y + 2.0 * q, PH + 3.2), 0.85));
    }
    out.push(log(cfg, v(1.6, y, DEEP), v(1.6, y, PH + 4.2), 2.2, rng));
    out.push(log(cfg, v(6.2, y - 0.8, DEEP), v(6.2, y - 0.8, PH + 2.2), 2.1, rng));
    out
}

/// Platform on the origin: a closed frame behind upright planks, a deck, three steps in front, a rail at the back and on
/// the right, the drum, and a trophy pole.
fn platform(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let under = DECK - 1.2;
    let mut out = vec![bx(-SW, SW, -SD, SD, DEEP, under)];
    for face in ["front", "back", "left", "right"] {
        let e = if matches!(face, "front" | "back") { SW } else { SD };
        out.push(on_face(&boards(cfg, [-e, e], [DEEP, under], rng, [0.5, 1.0], true), face, 2.0 * SW, 2.0 * SD));
    }
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        out.push(log(cfg, v(a * (SW - 0.4), b * (SD - 0.4), DEEP), v(a * (SW - 0.4), b * (SD - 0.4), under), 1.4, rng));
    }
    // deck of planks from front to back on a solid layer
    out.push(bx(-SW - 0.6, SW + 0.6, -SD - 0.6, SD + 0.6, under - 0.1, DECK - 0.4));
    let (n, g) = (9, cfg.pick(0.35, 0.5));
    let w = 2.0 * (SW + 0.9) / n as f64;
    for i in 0..n {
        let x = -SW - 0.9 + w * i as f64;
        let (a, b) = (rng.uniform(0.0, 0.5), rng.uniform(0.0, 0.4));
        out.push(bx(x + g / 2.0, x + w - g / 2.0, -SD - 1.2 + a, SD + 0.9 - b, DECK - 0.9, DECK + rng.uniform(-0.1, 0.1)));
    }
    let rise = (DECK - PH) / 4.0;
    for i in 0..3 {
        let (y, z) = (-SD - 2.4 * (3 - i) as f64, PH + rise * (i + 1) as f64);
        out.push(bx(-7.0, 0.0, y, -SD + 0.2, DEEP, z - 0.4));
        out.push(bx(-7.4, 0.4 + rng.uniform(-0.2, 0.2), y - 0.4, y + 2.6, z - 1.0, z));
    }
    // rail
    let top = DECK + 6.4;
    let posts = [(-SW + 0.6, SD - 0.4), (-3.6, SD - 0.4), (4.0, SD - 0.4), (SW - 0.4, SD - 0.4), (SW - 0.4, 0.0), (SW - 0.4, -SD + 0.6)];
    for (i, (x, y)) in posts.into_iter().enumerate() {
        out.push(log(cfg, v(x, y, under - 0.4), v(x, y, top + 1.4), 0.95, rng));
        out.push(tie(cfg, v(x, y, top), if i < 4 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) }, 0.95));
    }
    out.push(log(cfg, v(-SW - 0.2, SD - 0.4, top), v(SW + 0.8, SD - 0.4, top + 0.3), 0.9, rng));
    out.push(log(cfg, v(SW - 0.4, SD + 0.4, top + 0.2), v(SW - 0.4, -SD - 0.4, top - 0.2), 0.9, rng));
    out.push(put(&war_drum(cfg, 4.4, 7.6, rng), 5.2, 1.4, DECK - 0.3, 20.0));
    out.push(put(&trophy_pole(cfg, 34.0, rng), -7.8, SD - 1.6, DEEP, 0.0));
    // on the planks
    let mut hang = |m: Manifold, face: &str, u: f64, z: f64| {
        out.push(on_face(&m.translate(u, -0.8, z), face, 2.0 * SW, 2.0 * SD));
    };
    hang(clan_mark(cfg, 0, 2.7), "front", 6.0, 5.8);
    hang(iron_plate(cfg, 3.6, 4.4, rng), "front", -9.6, 5.4);
    hang(round_shield(cfg, 2.6), "left", 3.4, 5.6);
    hang(clan_mark(cfg, 2, 2.4), "left", -4.0, 5.8);
    hang(iron_plate(cfg, 5.0, 3.8, rng), "right", 4.0, 5.4);
    hang(iron_plate(cfg, 3.8, 4.4, rng), "back", -6.0, 5.6);
    hang(clan_mark(cfg, 1, 2.6), "back", 2.0, 5.8);
    union(&out)
}

/// Cask with blunted blades, a bench, and bones of those who did not learn fast enough.
fn stores(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y) = (13.4, -20.4);
    let mut out = vec![barrel(cfg, x, y, Z, 2.7, 7.0), put(&table(cfg, 9.0, 3.0, 3.8, rng), 21.6, -21.0, Z, 0.0)];
    for (k, l) in [11.0, 10.0, 11.6].into_iter().enumerate() {
        let a = 2.1 * k as f64 + 0.4;
        let p = v(x + 0.8 * a.cos(), y + 0.8 * a.sin(), Z + 5.4);
        // grips up
        let grip = p + v(0.14 * a.cos(), 0.14 * a.sin(), 1.0).unit() * l;
        out.push(along(&cleaver(cfg, l), grip, p));
    }
    for (x, y, a) in [(-36.0, 8.0, 80.0), (7.6, -22.6, 15.0), (18.0, -14.6, 60.0), (-20.6, 23.6, 5.0), (36.0, -2.0, 95.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.7;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    out
}

// ---------------------------------------------------------------- the recruits
// Each being is modeled in its own frame and faces -Y there. None of them draws random numbers: the yard stays as it was.

/// Top of the beam under the recruit's belly; the recruit faces -X. The posts of the beam stand 6.4 mm to either side.
const PERCH: V3 = V3([-11.6, BEAM[2], 9.85]);
/// The chicks: feet, turn from -Y, and how far the head tips back. One on the end of the beam, one on each stump.
const CHICKS: [(V3, f64, f64); 3] = [
    (V3([-2.7, BEAM[2], 9.75]), -90.0, 0.0),
    (V3([1.8, BEAM[2], PH + 4.1]), -90.0, -25.0),
    (V3([6.3, BEAM[2] - 0.8, PH + 2.1]), -70.0, -25.0),
];

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The recruit on the beam: flat on its belly, arms and legs wrapped round the wood, eyes wide open.
/// z = 0 is the top of the beam, whose axis lies 1.43 lower.
fn clinger(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(PERCH, rot(0.0, 0.0, -90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 2.8, 1.4], [1.75, 1.6, 1.6]), 0.0),
        add(k.cone([0.0, 2.6, 1.4], [0.0, -1.0, 1.5], 1.45, 1.5), 0.4),
        add(k.ell([0.0, -1.3, 1.5], [2.05, 1.7, 1.5]), 0.5),
        add(k.cone([0.0, -2.0, 1.9], [0.0, -3.7, 2.6], 1.0, 0.95), 0.3),
        // belt
        add(Ring(k.p(0.0, 1.5, 1.4), k.dir(0.0, 1.0, 0.0), 1.45, cfg.pick(0.35, 0.5)), 0.06),
    ];
    let finger = cfg.r_feature(0.36);
    for s in [-1.0, 1.0] {
        // arm: down the side of the beam and under it, the fingers up the other side
        let y = if s < 0.0 { -3.9 } else { -2.5 };
        o.push(add(k.cone([1.8 * s, -1.6, 1.6], [1.95 * s, y + 0.3, -0.7], 0.95, 0.7), 0.25));
        o.push(add(k.cone([1.95 * s, y + 0.3, -0.7], [1.7 * s, y, -2.2], 0.7, 0.58), 0.12));
        o.push(add(k.cone([1.7 * s, y, -2.2], [0.5 * s, y, -3.1], 0.58, 0.6), 0.12));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.5, 0.5]) {
            o.push(add(k.cone([0.4 * s, y + 0.8 * d, -3.1], [-0.75 * s, y + d, -3.05], finger, finger), 0.06));
            o.push(add(k.cone([-0.75 * s, y + d, -3.05], [-1.45 * s, y + d, -2.35], finger, finger), 0.05));
        }
        // leg: the knee squeezes the beam, the feet are crossed under it
        let y = if s < 0.0 { 4.4 } else { 3.3 };
        o.push(add(k.cone([0.95 * s, 2.9, 1.3], [1.95 * s, 1.5, -0.5], 1.2, 0.9), 0.3));
        o.push(add(k.cone([1.95 * s, 1.5, -0.5], [1.65 * s, y, -2.2], 0.88, 0.62), 0.15));
        o.push(add(k.cone([1.65 * s, y, -2.2], [0.2 * s, y, -3.15], 0.62, 0.6), 0.12));
        for d in cfg.choose(vec![-0.4, 0.05, 0.5], vec![-0.4, 0.45]) {
            o.push(add(k.cone([0.2 * s, y + 0.7 * d, -3.1], [-1.2 * s, y + d, -2.75], 0.42, finger), 0.06));
        }
    }
    // the head is turned a little to the front
    let head = Local::new(k.p(0.0, -4.4, 3.1), k.r * rot(6.0, 0.0, 30.0), 0.9);
    o.extend(goblin::head(cfg, &head, Mood::Stare, [3.9, 0.3, 2.6]));
    o
}

/// The recruit that lost to the straw soldier: flat on its back, its head against the stones at the soldier's foot, a bump on
/// the forehead, its tongue out and its wooden sword broken. The crosses over its eyes are those sewn on the winner.
/// The frame lies on the mud with the head toward +Y, so -X is the right side.
fn beaten(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(15.4, -11.2, PH - 0.1), rot(0.0, 0.0, 30.0), 0.95);
    let finger = cfg.r_feature(0.36);
    let mut o = vec![
        add(k.ell([0.0, -2.6, 1.3], [1.75, 1.6, 1.4]), 0.0),
        add(k.cone([0.0, -2.2, 1.3], [0.0, 1.0, 1.4], 1.4, 1.5), 0.4),
        add(k.ell([0.0, 1.2, 1.5], [2.1, 1.8, 1.5]), 0.5),
        add(k.ell([0.0, -0.8, 1.9], [1.6, 1.7, 1.3]), 0.4),
        add(k.cone([0.0, 2.0, 1.6], [0.0, 3.4, 2.0], 1.05, 1.0), 0.3),
        // belt
        add(Ring(k.p(0.0, -1.9, 1.4), k.dir(0.0, 1.0, 0.1), 1.55, cfg.pick(0.35, 0.5)), 0.06),
    ];
    // right leg stretched out, left knee in the air
    o.push(add(k.cone([-0.9, -3.0, 1.2], [-1.7, -5.0, 1.0], 1.15, 0.85), 0.3));
    o.push(add(k.cone([-1.7, -5.0, 1.0], [-1.9, -7.0, 0.7], 0.8, 0.62), 0.15));
    o.push(add(k.cone([0.9, -3.0, 1.4], [1.5, -4.6, 3.7], 1.15, 0.85), 0.3));
    o.push(add(k.cone([1.5, -4.6, 3.7], [1.7, -5.9, 0.8], 0.8, 0.62), 0.15));
    // the right foot points up, the left one stands on the mud
    for (heel, ball, spread) in [([-1.9, -7.2, 0.7], [-2.1, -7.4, 2.1], [0.1, -0.1, 0.9]), ([1.7, -5.9, 0.6], [1.8, -7.2, 0.5], [0.0, -0.9, -0.1])] {
        o.push(add(k.cone(heel, ball, 0.7, 0.62), 0.15));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.5, 0.5]) {
            let toe = |f: f64, g: f64| [ball[0] + f * d + g * spread[0], ball[1] + g * spread[1], ball[2] + g * spread[2]];
            o.push(add(k.cone(toe(0.7, 0.0), toe(1.2, 1.0), 0.42, finger), 0.06));
        }
    }
    // left arm flung out, the hand open
    o.push(add(k.cone([1.8, 1.6, 1.5], [3.7, 0.3, 0.8], 0.95, 0.68), 0.25));
    o.push(add(k.cone([3.7, 0.3, 0.8], [5.1, 0.8, 0.7], 0.66, 0.55), 0.12));
    o.push(add(k.ell([5.4, 1.0, 0.65], [0.8, 0.8, 0.5]), 0.12));
    for (x, y) in cfg.choose(vec![(5.0, 2.5), (5.9, 2.5), (6.8, 1.8), (6.6, 0.6)], vec![(4.9, 2.5), (6.4, 2.4), (6.8, 0.7)]) {
        o.push(add(k.cone([5.4, 1.0, 0.6], [x, y, 0.6], 0.42, finger), 0.06));
    }
    // right arm, the fist round what is left of the sword
    let (fist, way) = (V3([-4.6, -0.7, 0.8]), V3([-0.75, -0.66, 0.0]));
    let on = |t: f64, z: f64| {
        let q = fist + way * t;
        [q[0], q[1], q[2] + z]
    };
    o.push(add(k.cone([-1.8, 1.6, 1.5], [-3.6, 1.0, 0.8], 0.95, 0.68), 0.25));
    o.push(add(k.cone([-3.6, 1.0, 0.8], on(0.0, 0.0), 0.66, 0.6), 0.12));
    o.push(add(k.sphere(on(0.0, 0.0), 0.85), 0.12));
    o.push(add(k.cone(on(-1.4, 0.0), on(1.4, 0.0), 0.5, 0.5), 0.05));
    let blade = rot(0.0, 0.0, 41.3); // X along the sword
    o.push(add(k.cuboid_r(on(1.3, 0.0), [0.38, 1.35, 0.5], 0.15, blade), 0.04)); // guard
    o.push(add(k.cuboid_r(on(2.4, 0.0), [1.1, 0.7, cfg.pick(0.4, 0.55)], 0.12, blade), 0.04));
    // the splinters of the break
    for (side, l) in [(-0.4, 1.0), (0.05, 0.5), (0.45, 1.3)] {
        let root = V3(on(3.2, 0.0)) + V3([way[1], -way[0], 0.0]) * side;
        let tip = root + way * l;
        o.push(add(k.cone([root[0], root[1], root[2]], [tip[0], tip[1], tip[2]], 0.4, cfg.r_feature(0.25)), 0.03));
    }
    // the face looks up and to the front
    let h = Local::new(k.p(0.0, 4.0, 2.0), k.r * rot(-62.0, 0.0, 0.0), 0.95);
    o.extend(goblin::head(cfg, &h, Mood::Wince, [4.2, 0.5, 0.9]));
    let r = cfg.pick(0.27, 0.42);
    for s in [-1.0, 1.0] {
        // the lids filled up, and the cross on them
        o.push(add(h.ell([0.98 * s, -1.65, 0.5], [0.85, 0.5, 0.8]), 0.1));
        for q in [-1.0, 1.0] {
            o.push(add(h.cone([(0.98 - 0.45 * q) * s, -2.08, 0.0], [(0.98 + 0.45 * q) * s, -2.08, 1.05], r, r), 0.03));
        }
    }
    o.push(add(h.ell([0.75, -1.0, 2.1], [0.75, 0.75, 0.95]), 0.12)); // the bump
    o.push(add(h.vine(&[[0.5, -1.9, -1.5], [0.95, -2.35, -1.75], [1.6, -2.0, -1.95]], &[0.4, 0.45, 0.42]), 0.05)); // tongue
    o
}

/// The cooking pot it wore for a helmet, upright on the mud.
fn cooking_pot(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(16.8, -3.1, PH), rot(0.0, 0.0, -8.0), 1.0);
    vec![
        add(k.disc([0.0, 0.0, -0.4], [0.0, 0.0, 2.6], 1.7, 2.1, 0.3), 0.0),
        add(Ring(k.p(0.0, 0.0, 2.5), k.dir(0.0, 0.0, 1.0), 2.05, cfg.pick(0.35, 0.5)), 0.03),
        add(k.cone([1.9, 0.0, 2.1], [5.0, 0.0, 2.4], 0.6, 0.5), 0.1),
        sub(k.disc([0.0, 0.0, 0.7], [0.0, 0.0, 4.0], 0.95, 1.35, 0.1), 0.05),
        // the dent
        sub(k.sphere([-1.3, -2.3, 1.7], 0.8), 0.15),
    ]
}

/// The crow on the rim of the right butt, beside the poles, with a stolen arrow across its beak.
fn crow(cfg: &Cfg) -> Vec<Op> {
    // the rim is 5.7 mm above the middle of the butt here
    let k = Local::new(v(-15.6, 18.9, Z + 16.8), rot(0.0, 0.0, 12.0), 1.1);
    let mut o = vec![
        add(k.ell_r([0.0, 0.15, 1.55], [1.0, 1.6, 1.0], rot(-24.0, 0.0, 0.0)), 0.0),
        add(k.cone([0.0, -0.6, 2.0], [0.0, -0.9, 2.9], 0.82, 0.68), 0.3),
        // tail
        add(k.cuboid_r([0.0, 2.1, 0.95], [0.6, 1.3, cfg.pick(0.36, 0.5)], 0.2, rot(-20.0, 0.0, 0.0)), 0.2),
    ];
    let leg = cfg.r_haft(0.42);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([0.8 * s, 0.55, 1.5], [0.38, 1.7, 0.75], rot(-26.0, 0.0, -5.0 * s)), cfg.pick(0.05, 0.2)));
        o.push(add(k.cone([0.45 * s, 0.0, 1.0], [0.48 * s, -0.1, -0.3], leg, leg), 0.1));
        o.push(add(k.ell([0.48 * s, -0.35, -0.05], [0.42, 0.7, 0.35]), 0.05));
    }
    // the head is held high and a little to one side
    let h = Local::new(k.p(0.0, -1.0, 3.2), k.r * rot(0.0, 10.0, 0.0), 1.1);
    o.push(add(h.sphere([0.0, 0.0, 0.0], 0.82), 0.2));
    o.push(add(h.cone([0.0, -0.55, 0.0], [0.0, -1.9, -0.2], 0.48, cfg.r_feature(0.28)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.55 * s, -0.48, 0.25], cfg.pick(0.26, 0.34)), 0.02));
    }
    // the arrow: shaft, point and feathers
    let shaft = cfg.r_haft(0.45);
    o.push(add(h.cone([-3.2, -1.25, -0.15], [3.4, -1.25, -0.15], shaft, shaft), 0.04));
    o.push(add(h.cone([-3.1, -1.25, -0.15], [-4.4, -1.25, -0.15], 0.75, cfg.r_feature(0.25)), 0.03));
    let vane = cfg.pick(0.3, 0.5);
    o.push(add(h.cuboid([2.7, -1.25, -0.15], [0.9, vane, 1.0], 0.12), 0.03));
    o
}

/// The hen on the recruit's back, in mid-stride, her head turned to the front.
fn hen(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(PERCH + v(1.0, 0.0, 2.8), rot(0.0, 0.0, -90.0), 1.0);
    let mut o = vec![
        add(k.ell_r([0.0, 0.3, 2.5], [1.4, 1.95, 1.4], rot(-10.0, 0.0, 0.0)), 0.0),
        add(k.ell([0.0, -0.8, 2.6], [1.15, 1.2, 1.25]), 0.4),
        add(k.cone([0.0, -1.1, 3.2], [0.0, -1.5, 4.7], 0.95, 0.65), 0.35),
    ];
    // tail: three feathers, one above the other
    let quill = cfg.pick(0.42, 0.55);
    for (y, z) in [(3.1, 4.0), (2.9, 4.8), (2.3, 5.3)] {
        o.push(add(k.cone([0.0, 1.5, 2.9], [0.0, y, z], 0.75, quill), 0.15));
    }
    let toe = cfg.r_haft(0.42);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([1.2 * s, 0.5, 2.6], [0.45, 1.45, 0.9], rot(-12.0, 0.0, 0.0)), 0.06));
        if !cfg.fdm {
            // two joints between the feathers of the wing
            for z in [2.35, 2.85] {
                o.push(sub(k.cone([1.65 * s, 0.4, z], [1.5 * s, 1.6, z + 0.25], 0.13, 0.13), 0.04));
            }
        }
        // one foot forward, one back; the toes sink into the shirt
        let y = -0.75 * s;
        o.push(add(k.cone([0.55 * s, 0.1, 1.6], [0.55 * s, y, 0.1], 0.6, toe), 0.12));
        for d in [-0.55, 0.0, 0.55] {
            o.push(add(k.cone([0.55 * s, y, 0.15], [0.55 * s + d, y - 0.9, 0.0], toe, toe), 0.05));
        }
    }
    let h = Local::new(k.p(0.0, -1.55, 5.0), k.r * rot(0.0, 0.0, 55.0), 1.0);
    let thin = cfg.r_feature(0.36);
    o.push(add(h.sphere([0.0, 0.0, 0.0], 0.85), 0.2));
    o.push(add(h.cone([0.0, -0.6, 0.0], [0.0, -1.6, -0.15], 0.42, cfg.r_feature(0.26)), 0.05));
    for (y, z, r) in [(-0.55, 0.85, 0.36), (0.0, 1.05, 0.42), (0.55, 0.85, 0.36_f64)] {
        o.push(add(h.sphere([0.0, y, z], r.max(thin)), 0.06)); // comb
    }
    o.push(add(h.ell([0.0, -0.8, -0.75], [thin, thin, 0.55]), 0.05)); // wattle
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.62 * s, -0.42, 0.2], cfg.pick(0.28, 0.36)), 0.02));
    }
    o
}

/// A chick in line, its beak open. `tilt`: turn of the head about X, below zero to look up.
fn chick(cfg: &Cfg, at: V3, turn: f64, tilt: f64) -> Vec<Op> {
    let k = Local::new(at, rot(0.0, 0.0, turn), cfg.pick(1.0, 1.2));
    let mut o = vec![
        add(k.ell([0.0, 0.25, 1.15], [0.9, 1.05, 0.85]), 0.0),
        add(k.cone([0.0, 0.9, 1.4], [0.0, 1.45, 1.8], 0.42, 0.34), 0.2), // tail
    ];
    let h = Local::new(k.p(0.0, -0.45, 2.3), k.r * rot(tilt, 0.0, 0.0), k.s);
    let point = cfg.pick(0.22, 0.4);
    o.push(add(h.sphere([0.0, 0.0, 0.0], 0.75), 0.2));
    o.push(add(h.cone([0.0, -0.45, 0.15], [0.0, -1.25, 0.4], 0.32, point), 0.05));
    o.push(add(h.cone([0.0, -0.45, -0.15], [0.0, -1.15, -0.4], 0.3, point), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.55 * s, -0.35, 0.2], cfg.pick(0.24, 0.32)), 0.03));
        o.push(add(k.ell([0.85 * s, 0.35, 1.25], [0.32, 0.7, 0.45]), 0.08)); // wing
        o.push(add(k.cone([0.4 * s, 0.1, 0.6], [0.42 * s, 0.0, 0.2], 0.45, 0.42), 0.1));
        o.push(add(k.cone([0.42 * s, 0.1, 0.2], [0.5 * s, -0.7, 0.2], 0.42, 0.36), 0.1)); // foot
    }
    o
}
