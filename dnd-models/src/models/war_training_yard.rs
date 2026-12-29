//! Goblinoid War Camp (#189), batch 3: Training Yard (#198), 3x2, solid scenery in one piece. Two archery butts behind a
//! firing line, an obstacle beam over stakes, two pells, three straw soldiers, a rack of weapons, and the platform of the
//! drill-master with a war drum.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::v;
use crate::kits::infernal::bone;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cone, on_face, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::war::{
    DEEP, Mud, PH, along, boards, clan_mark, cleaver, iron_plate, log, mud, put, round_shield, stake, table, tie, trophy_pole, weapon_rack,
};
use crate::kits::war_yard::{arrow, butt, dummy, pell, war_drum};
use crate::rng::Rng;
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
