//! Goblinoid War Camp (#189), batch 6: War-God's Shrine (#204), 2x2, one piece. An idol of plate armor and bones on a
//! boulder, an altar whose blood runs down a channel and along the ground, and round both a ring of captured banners and
//! weapons; two skulls full of fire light the place in front, where a 25 mm base has room.
//!
//! The god speaks today: a goblin stands on a cask behind the idol and shouts through a horn, past the idol's hip. A
//! believer kneels on the right and offers a roast hen. On the left a goblin child has seen the swindle and points at it.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, v};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::steppe_camp::rock;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, bx, chain, cone, cyl, cyl_y, diff, hull, prism, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::skull;
use crate::kits::war::{
    DEEP, Mud, PH, along, axe, beast_skull, bone_heap, cleaver, iron_plate, log, mud, put, round_shield, spear, stake,
    standing_stone, tie, tusk,
};
use crate::kits::war_goblin::goblin_head;
use crate::kits::war_ritual::{captured_banner, propped, skull_brazier, sword};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half side of the plate.
const C: f64 = G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Middle of the idol, and the front of the altar.
const IDOL: f64 = 13.4;
const ALTAR: f64 = 0.4;
/// Top of the altar.
const TOP: f64 = 9.8;
/// Middle of the breastplate over the foot of the idol.
const TORSO: f64 = 28.0;
/// Middle of the cask behind the idol, and its height.
const CASK: [f64; 2] = [-7.9, 18.0];
const CASK_H: f64 = 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let rng = &mut Rng::new(204);
    let ground = Mud {
        level: &[[-12.6, 12.6, -25.0, 0.0]],
        ruts: &[],
        prints: &[
            [-5.4, -21.0, 80.0, 4.4], [5.6, -18.4, 100.0, 4.4], [-5.0, -13.0, 86.0, 4.4], [5.2, -10.4, 94.0, 4.4], [-13.0, -5.0, 60.0, 4.2],
            [13.4, -6.0, 120.0, 4.2],
        ],
        // the gutter from the altar to a pool
        pits: &[[-0.8, 0.8, -18.0, 0.6, 1.3], [-2.6, 2.6, -22.4, -17.6, 1.3], [-3.4, 3.4, -21.2, -18.8, 1.3]],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    parts.push(idol(cfg, rng).translate(0.0, IDOL, Z));
    parts.push(altar(cfg, rng).translate(0.0, ALTAR, 0.0));
    parts.extend(ring(cfg, rng));
    for q in [-1.0, 1.0] {
        parts.push(put(&skull_brazier(cfg, rng), q * 18.0, -16.4, Z, q * 12.0));
    }
    parts.extend(litter(cfg, rng));
    parts.extend(swindle(cfg));
    filled(vec![("base", &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 120.0))])
}

/// The idol, facing -Y, its boulder on the ground at the origin: about 27 mm wide and 58 mm high.
fn idol(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(28);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, s).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        standing_stone(cfg, v(-8.6, -5.6, -0.7), v(8.6, 6.8, 4.6), rng),
        // the pole inside carries everything
        log(cfg, v(0.0, 0.8, 0.0), v(0.0, 0.8, 42.0), 2.1, rng),
    ];
    for q in [-1.0, 1.0] {
        out.push(log(cfg, v(q * 4.8, 0.0, 3.4), v(q * 3.0, 0.2, 19.0), 2.0, rng));
        // greaves with a spiked knee, and a thigh bone bound to the front
        out.push(hull(&[cyl(q * 4.7, -0.1, 4.6, 2.6, 0.6, s), cyl(q * 4.1, 0.0, 10.0, 2.3, 0.6, s)]));
        out.push(e([q * 4.0, -1.0, 11.4], [2.2, 2.0, 2.0]));
        out.push(stake(cfg, v(q * 4.0, -2.0, 11.6), v(q * 4.6, -5.6, 13.0), 0.8));
        out.push(bone(cfg, v(q * 3.6, -1.7, 12.6), v(q * 2.8, -3.0, 18.6), 0.85));
        out.push(tie(cfg, v(q * 3.35, 0.1, 15.6), v(q * -0.115, 0.0, 1.0), 2.0));
        // foot of claws
        for x in [-1.6, 0.0, 1.6] {
            let p = |y: f64, z: f64| v(q * 4.8 + x, y, z);
            out.push(tusk(cfg, &[p(-1.4, 4.8), p(-3.8, 5.6), p(-5.4, 4.3)], 0.8));
        }
    }
    // hips: a belt with a skull, and straps of iron over a rag
    out.push(e([0.0, 0.2, 19.6], [5.6, 3.9, 3.4]));
    out.push(torus(5.2, 0.8, 10, s).scale(1.0, 0.74, 1.0).translate(0.0, 0.2, 20.8));
    for (x, h) in [(-4.4, 5.4), (-2.3, 6.4), (2.3, 6.0), (4.4, 5.0)] {
        let y = 0.2 - 3.9 * (1.0_f64 - (x / 5.6) * (x / 5.6)).sqrt();
        out.push(bx(x - 0.9, x + 0.9, y - 0.4, y + 1.3, 19.4 - h, 20.4));
        out.push(sphere(cfg.pick(0.42, 0.55), 10).translate(x, y - 0.4, 20.4 - h));
    }
    out.push(horned_skull(cfg, 0.0, -3.9, 15.6, 1.9, 0.0, true));
    // breastplate with a keel, over it ribs from behind; captured mail shows as rings at the waist
    let chest = |x: f64, y: f64, dz: f64| {
        // on the surface of the breastplate at the height dz, in units of its half widths
        let f = (1.0 - (dz / 7.2) * (dz / 7.2)).sqrt();
        v(6.4 * f * x, 0.4 + 4.4 * f * y, TORSO + dz)
    };
    out.push(e([0.0, 0.4, TORSO], [6.4, 4.4, 7.2]));
    out.push(hull(&[-5.0, 0.0, 5.0].map(|dz| sphere(0.7, 12).translate(0.0, chest(0.0, -1.0, dz)[1] + 0.1, TORSO + dz))));
    for (dz, r) in [(-3.4, 0.66), (-0.4, 0.72), (2.6, 0.7)] {
        for q in [-1.0, 1.0] {
            // from the back round the side to the front, on the surface
            let p = |deg: f64, dz: f64| {
                let (s, c) = f64::to_radians(deg).sin_cos();
                chest(q * c, -s, dz)
            };
            out.push(tusk(cfg, &[p(-50.0, dz + 1.0), p(-10.0, dz + 0.7), p(35.0, dz), p(72.0, dz - 0.9)], r));
        }
    }
    out.push(lathe(cfg, &[[0.0, 33.0], [4.6, 33.0], [4.2, 34.4], [3.0, 35.4], [3.4, 37.0], [0.0, 37.0]], 0.0, 0.6, 0.0, 32));
    // pauldrons in three plates with spikes
    for q in [-1.0, 1.0] {
        for (x, z, r) in [(6.4, 34.0, 3.5), (7.6, 32.6, 3.3), (8.5, 31.0, 3.0)] {
            out.push(e([q * x, 0.4, z], [r, r, 0.8 * r]));
        }
        for (dx, dy, dz) in [(0.55, 0.0, 1.0), (1.0, -0.2, 0.75), (0.2, 0.3, 1.0)] {
            let a = v(q * 7.0, 0.4, 34.0);
            out.push(stake(cfg, a + v(q * dx, dy, dz) * 1.6, a + v(q * dx, dy, dz) * 5.4, 0.85));
        }
    }
    // right arm, raised: bones with a gauntlet that swings an axe
    let fist = v(-12.4, -2.6, 39.6);
    out.push(bone(cfg, v(-8.2, 0.4, 31.4), v(-12.0, -0.6, 32.2), 1.25));
    out.push(bone(cfg, v(-12.0, -0.6, 32.2), fist, 1.15));
    out.push(hull(&[at_ball(v(-12.2, -1.4, 35.4), 1.7), at_ball(v(-12.35, -2.2, 38.0), 2.0)]));
    out.push(at_ball(fist, 1.75));
    out.push(axe(cfg, 15.0).scale(1.3, 1.5, 1.3).rotate(0.0, 8.0, 180.0).translate(-11.4, -2.6, 33.6));
    // left arm, bent, with a captured shield
    let wrist = v(11.0, -5.2, 28.0);
    out.push(bone(cfg, v(8.6, 0.4, 30.6), v(11.8, -0.6, 25.4), 1.25));
    out.push(bone(cfg, v(11.8, -0.6, 25.4), wrist, 1.15));
    out.push(hull(&[at_ball(v(11.6, -1.8, 26.0), 1.6), at_ball(v(11.2, -4.0, 27.4), 1.8)]));
    out.push(round_shield(cfg, 5.0).translate(11.0, -6.4, 27.6));
    // head, and behind it a crown of blades
    out.push(beast_skull(cfg, 4.4).translate(0.0, 1.8, 36.6));
    for (i, a) in [-58.0, -34.0, -11.0, 11.0, 34.0, 58.0].into_iter().enumerate() {
        let m = if i % 2 == 0 {
            cleaver(cfg, 16.0 - 0.03 * f64::abs(a))
        } else {
            sword(cfg, 16.6 - 0.03 * f64::abs(a)).rotate(0.0, 180.0, 0.0).translate(0.0, 0.0, 16.6 - 0.03 * f64::abs(a))
        };
        out.push(m.rotate(0.0, a, 0.0).translate(0.0, 2.4 + 0.25 * (i % 2) as f64, 37.4));
    }
    // offerings on the boulder
    for (x, a) in [(-7.0, -25.0), (7.2, 20.0), (-1.4, 6.0), (1.7, -14.0)] {
        out.push(skull(cfg, x, -4.2, 5.4, 2.5, a));
    }
    union(&out)
}

fn at_ball(p: V3, r: f64) -> Manifold {
    sphere(r, 20).translate(p[0], p[1], p[2])
}

/// The altar, its front at y = 0: a slab with a groove round the place of the victim that ends in a spout.
fn altar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(20);
    let edge = |z: f64, d: f64| bx(-8.4 + d, 8.4 - d, -0.9 + d, 5.9 - d, z, z + 0.02);
    let slab = hull(&[edge(7.2, 0.8), edge(8.0, 0.0), edge(TOP - 0.5, 0.0), edge(TOP - 0.02, 0.5)]);
    let mut blocks = vec![standing_stone(cfg, v(-7.0, 0.3, DEEP), v(-0.4, 5.6, 7.9), rng), standing_stone(cfg, v(0.2, 0.2, DEEP), v(7.0, 5.7, 7.9), rng)];
    blocks.push(bx(-5.4, 5.4, 0.9, 5.0, DEEP, 7.8));
    // spout in the middle of the front
    blocks.push(hull(&[sphere(1.5, s).translate(0.0, -0.3, TOP - 1.4), sphere(1.2, s).translate(0.0, -1.2, TOP - 1.6)]));
    let r = cfg.pick(0.6, 0.75);
    let groove = |pts: &[V3]| chain(pts, &[r], 12);
    let p = |x: f64, y: f64| v(x, y, TOP);
    let cuts = [
        groove(&[p(-6.9, 0.9), p(6.9, 0.9), p(6.9, 4.6), p(-6.9, 4.6), p(-6.9, 0.9)]),
        groove(&[p(0.0, 0.9), v(0.0, -0.8, TOP - 0.2), v(0.0, -3.4, TOP - 0.8)]),
    ];
    let mut out = vec![diff(&union(&[blocks, vec![slab]].concat()), &cuts)];
    // blood that has run down the front, thick at the foot
    out.push(chain(&[v(0.0, -1.7, TOP - 1.6), v(0.1, -0.7, 6.6), v(-0.1, -0.3, 3.6), v(0.0, -0.6, 1.4)], &[0.7, 0.6, 0.65, 0.9], 12));
    out.extend([(-0.9, 4.6), (1.0, 5.6)].map(|(x, z)| chain(&[v(x * 0.4, -0.9, 7.6), v(x, 0.0, z)], &[0.55, 0.7], 12)));
    // shackles, a cleaver left in the stone, and candles in pools of wax
    for (x, y) in [(-5.6, 1.9), (-5.6, 3.7), (5.6, 1.9), (5.6, 3.7)] {
        out.push(torus(0.85, cfg.pick(0.35, 0.5), 8, 18).rotate(90.0, 0.0, 30.0).translate(x, y, TOP + 0.35));
    }
    out.push(cleaver(cfg, 9.0).rotate(0.0, 196.0, 0.0).translate(1.6, 2.8, TOP + 7.6));
    for (x, y, h) in [(-7.7, 5.2, 2.6), (7.7, 5.2, 3.2), (7.6, 0.0, 1.8)] {
        out.push(cyl(x, y, TOP - 0.4, 0.62, h + 0.4, 14));
        out.push(sphere(1.0, 14).scale(0.95, 0.95, 0.5).translate(x, y, TOP - 0.05));
        out.push(sphere(1.0, 12).scale(cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5), 0.9).translate(x, y, TOP + h + 0.4));
    }
    for q in [-1.0, 1.0] {
        out.push(horned_skull(cfg, q * 4.2, -0.2, 3.0, 1.6, 0.0, true));
    }
    union(&out)
}

/// The voice of the god behind the idol, with what is left of earlier offerings; the believer; the child that points.
fn swindle(cfg: &Cfg) -> Vec<Manifold> {
    let [x, y] = CASK;
    vec![
        barrel(cfg, x, y, Z, 2.2, CASK_H),
        voice(cfg).translate(x, y, Z + CASK_H - 0.1),
        put(&cheese(cfg), -11.7, 21.2, Z, -70.0),
        put(&believer(cfg), 16.6, -7.4, Z, 218.0),
        put(&child(cfg), -16.2, -6.2, Z, 130.0),
    ]
}

/// The goblin that speaks for the god, 12 mm high: it leans forward past the idol, holds on to the rope round its thigh and
/// shouts through a horn 7 mm long. The leg of a hen sticks in its belt behind. Faces -Y; the origin is between its feet.
fn voice(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        chain(&[v(0.0, 0.3, 4.2), v(-0.1, -1.0, 8.0)], &[1.35, 1.2], s),
        cone(0.0, 0.3, 2.9, 1.8, 1.4, 1.8, s),
        // belt
        torus(1.45, cfg.pick(0.35, 0.5), 8, 20).rotate(12.0, 0.0, 0.0).translate(0.0, 0.2, 4.7),
        hen_leg(cfg).rotate(0.0, 150.0, 0.0).translate(0.5, 1.9, 6.4),
        // the right arm holds the horn from below, the left one the idol
        chain(&[v(-1.4, -0.9, 7.8), v(-2.9, -2.8, 6.9), v(-0.6, -5.7, 8.0)], &[0.65, 0.58, 0.55], s),
        e([-0.6, -5.8, 8.2], [0.8, 0.8, 0.6]),
        chain(&[v(1.2, -0.9, 7.8), v(2.6, -0.8, 8.0), v(2.9, -2.6, 9.6)], &[0.65, 0.58, 0.55], s),
        e([2.9, -2.8, 9.7], [0.7, 0.8, 0.65]),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.8, 0.3, 4.0), v(q * 1.05, -0.4, 2.2), v(q * 0.9, 0.2, 0.6)], &[0.85, 0.7, 0.6], s));
        out.push(e([q * 0.9, -0.3, 0.45], [0.7, 1.1, 0.6]));
    }
    // cheeks full of air
    let mut head = vec![goblin_head(cfg, true, [v(2.3, 0.9, 0.9), v(2.8, 1.5, 1.9)])];
    head.extend([-1.0, 1.0].map(|q| e([q * 1.0, -0.9, -0.65], [0.75, 0.75, 0.65])));
    out.push(union(&head).rotate(-15.0, 0.0, 0.0).translate(-0.2, -2.0, 10.2));
    // the horn, bound with two rings, and its bell
    let (a, b) = (v(-0.6, -7.4, 9.7), v(-1.0, -10.0, 11.3));
    out.push(chain(&[v(-0.2, -3.4, 9.45), v(-0.35, -5.2, 9.0), a], &[cfg.pick(0.5, 0.6), 0.75, 1.25], s));
    let n = cfg.seg(28);
    let bell = union(&[cone(0.0, 0.0, 0.0, 1.25, 2.2, 3.0, n), cyl(0.0, 0.0, 2.5, 2.35, 0.7, n)]);
    let bell = diff(&bell, &[cone(0.0, 0.0, 0.9, 0.35, cfg.pick(1.65, 1.35), 2.35, n)]);
    let ring = |r: f64| torus(r, cfg.pick(0.35, 0.5), 8, 20);
    let bell = union(&[bell, ring(1.25)]);
    out.push(along(&bell, a, b));
    out.push(along(&ring(0.75), v(-0.35, -5.0, 9.05), v(-0.35, -6.0, 9.05)));
    union(&out)
}

/// The believer on its knees, 14 mm high with the dish that it holds up over its head: eyes and mouth wide open in awe.
/// Faces -Y; the origin is on the ground under its hips.
fn believer(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let dish = 11.0;
    let mut out = vec![
        e([0.0, 0.8, 2.2], [1.75, 1.5, 1.4]),
        chain(&[v(0.0, 0.7, 2.5), v(0.0, -0.1, 6.2)], &[1.4, 1.2], s),
        // the flap of the loincloth between the knees
        hull(&[e([0.0, -0.5, 2.3], [1.0, 0.6, 0.5]), e([0.0, -1.6, 0.2], [1.0, 0.5, 0.5])]),
        // it looks up; the ears lie back
        goblin_head(cfg, false, [v(1.9, 1.2, -0.1), v(2.2, 2.2, -0.5)]).rotate(-22.0, 0.0, 0.0).translate(0.0, -0.6, 8.2),
        // dish with a rim, and the hen on it
        cone(0.0, -1.7, dish, 1.5, 2.3, 0.7, cfg.seg(32)),
        torus(2.1, cfg.pick(0.35, 0.5), 8, cfg.seg(32)).translate(0.0, -1.7, dish + 0.6),
        put(&roast_hen(cfg), 0.0, -1.7, dish + 0.5, 90.0),
    ];
    for q in [-1.0, 1.0] {
        // thighs, shins on the ground, soles up behind
        out.push(chain(&[v(q * 0.9, 0.6, 2.2), v(q * 1.3, -1.9, 0.75)], &[0.95, 0.75], s));
        out.push(chain(&[v(q * 1.3, -1.9, 0.6), v(q * 1.2, 1.9, 0.5)], &[0.75, 0.6], s));
        out.push(e([q * 1.2, 2.5, 0.75], [0.65, 0.55, 1.0]));
        out.push(chain(&[v(q * 1.2, -0.1, 6.1), v(q * 2.8, -0.6, 8.3), v(q * 1.6, -1.6, dish - 0.2)], &[0.65, 0.58, 0.55], s));
        out.push(e([q * 1.6, -1.6, dish], [0.7, 0.9, 0.5]));
    }
    union(&out)
}

/// Goblin child in a shirt that is too long for it, 9 mm high. It points up to its left with one arm, turns its head the
/// other way and shouts with a hand beside its mouth. Faces -Y; the origin is on the ground between its feet.
fn child(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let hand = v(2.6, -2.7, 6.3);
    let mut out = vec![
        cone(0.0, 0.0, 1.5, 1.7, 1.0, 3.6, s),
        sphere(1.0, s).translate(0.0, 0.0, 5.0),
        // patch on the shirt
        bx(-0.6, 0.6, 0.9, 1.75, 1.9, 3.1).rotate(0.0, 0.0, 15.0),
        goblin_head(cfg, false, [v(2.4, 0.3, 0.8), v(3.1, 0.5, 1.7)]).rotate(0.0, 0.0, -40.0).translate(0.0, -0.4, 6.9),
        chain(&[v(0.8, -0.1, 4.8), v(1.8, -1.4, 5.5), hand], &[0.62, 0.56, 0.55], s),
        chain(&[hand, hand + v(0.7, -1.15, 0.65)], &[cfg.pick(0.36, 0.5)], 10),
        chain(&[v(-0.8, -0.1, 4.8), v(-2.3, -0.2, 4.6), v(-2.0, -0.9, 5.9)], &[0.62, 0.56, 0.5], s),
        e([-1.95, -1.0, 6.0], [0.6, 0.6, 0.75]),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.75, 0.0, 2.2), v(q * 0.8, 0.0, 0.5)], &[0.65, 0.55], s));
        out.push(e([q * 0.8, -0.35, 0.4], [0.62, 1.0, 0.55]));
    }
    union(&out)
}

/// Roast hen on its back, 4 mm long, its legs toward -Y; it lies on z = 0.
fn roast_hen(cfg: &Cfg) -> Manifold {
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![e([0.0, 0.2, 0.9], [1.2, 1.6, 1.1]), e([0.0, 0.7, 1.2], [1.0, 1.0, 1.1])];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.85, -0.4, 1.0), v(q * 0.7, -1.4, 1.7)], &[0.75, 0.5], 14));
        out.push(chain(&[v(q * 0.7, -1.4, 1.7), v(q * 0.65, -2.0, 2.2)], &[cfg.pick(0.35, 0.5)], 10));
        out.push(sphere(cfg.pick(0.5, 0.6), 12).translate(q * 0.65, -2.0, 2.25));
        out.push(e([q * 1.15, 0.6, 1.0], [0.4, 0.8, 0.55]));
    }
    union(&out)
}

/// Leg of a roast hen, 4 mm long: the meat round the origin, the bone up.
fn hen_leg(cfg: &Cfg) -> Manifold {
    union(&[
        chain(&[v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.3)], &[0.95, 0.5], 16),
        chain(&[v(0.0, 0.0, 1.3), v(0.0, 0.0, 2.6)], &[cfg.pick(0.38, 0.5)], 10),
        sphere(cfg.pick(0.52, 0.62), 12).translate(0.0, 0.0, 2.7),
    ])
}

/// Wheel of cheese, 3.8 mm wide, with holes and without the slice that has been eaten, and a hen's leg on it.
fn cheese(cfg: &Cfg) -> Manifold {
    let wheel = cyl(0.0, 0.0, -0.4, 1.9, 2.0, cfg.seg(32));
    // `prism` runs along X: turned on end, the slice opens toward -X
    let slice = prism(&[[0.0, 0.0], [-3.0, -1.7], [-3.0, 1.7]], -3.0, 3.0).rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, -90.0);
    let hole = |x: f64, y: f64, z: f64| sphere(cfg.pick(0.35, 0.5), 12).translate(x, y, z);
    let cut = [slice, hole(1.9, 0.2, 0.8), hole(1.2, 1.5, 0.6), hole(1.3, -1.4, 1.0), hole(0.9, 1.2, 1.7)];
    union(&[diff(&wheel, &cut), hen_leg(cfg).rotate(90.0, 0.0, 25.0).translate(0.7, 0.6, 2.2)])
}

/// Banners and weapons of beaten enemies, planted in a ring that is open in front. Angles from +X.
fn ring(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let mut plant = |m: &Manifold, r: f64, deg: f64| {
        let (s, c) = f64::to_radians(deg).sin_cos();
        out.push(put(m, r * c, r * s, DEEP, deg - 90.0));
    };
    for (deg, h, arms) in [(14.0, 33.0, 0), (50.0, 38.0, 1), (130.0, 37.0, 2), (166.0, 34.0, 3)] {
        plant(&captured_banner(cfg, h, 7.0, 15.0, arms, rng), 21.6, deg);
    }
    plant(&propped(cfg, &round_shield(cfg, 3.3), 4.2, rng), 22.2, 32.0);
    plant(&propped(cfg, &kite_shield(), 4.6, rng), 22.2, 148.0);
    for (deg, tilt) in [(24.0, 5.0), (39.0, -6.0), (156.0, 6.0), (141.0, -4.0)] {
        plant(&sword(cfg, 15.0).rotate(0.0, tilt, 0.0).translate(0.0, 0.0, -0.7), 22.6, deg);
    }
    for (deg, l, tilt) in [(70.0, 34.0, 4.0), (78.0, 31.0, -3.0), (102.0, 32.0, 3.0), (110.0, 35.0, -4.0)] {
        plant(&spear(cfg, l).rotate(0.0, tilt, 0.0), 23.2, deg);
    }
    for (deg, l) in [(-4.0, 17.0), (184.0, 18.0)] {
        // head down in the mud, as it fell
        plant(&axe(cfg, l).rotate(0.0, 172.0, 0.0).translate(0.0, 0.0, l), 22.0, deg);
    }
    plant(&put(&spear(cfg, 27.0), 0.0, 0.0, 0.0, 90.0), 22.6, -11.0);
    plant(&put(&spear(cfg, 28.0), 0.0, 0.0, 0.0, 90.0), 22.6, 191.0);
    out
}

/// Face-local shield of a knight with a cross and a dent, 6 mm wide.
fn kite_shield() -> Manifold {
    let dot = |x: f64, z: f64, r: f64, y0: f64| cyl_y(x, z, r, y0, 1.6, 14);
    let body = |g: f64, y0: f64| hull(&[dot(-2.2, 2.6, 0.8 + g, y0), dot(2.2, 2.6, 0.8 + g, y0), dot(-2.2, 0.0, 0.8 + g, y0), dot(2.2, 0.0, 0.8 + g, y0), dot(0.0, -3.6, 0.6 + g, y0)]);
    let m = union(&[
        diff(&body(0.0, -0.9), &[body(-0.55, -3.0).translate(0.0, -2.1, 0.0)]),
        bx(-0.5, 0.5, -0.9, 0.6, -3.4, 2.8),
        bx(-2.4, 2.4, -0.9, 0.6, 0.6, 1.6),
    ]);
    diff(&m, &[sphere(1.2, 14).translate(1.6, -1.5, -0.6)])
}

/// Bones, stones and scrap round the ring.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![put(&bone_heap(cfg, 3.0, rng), -13.4, 7.0, Z, 20.0), put(&bone_heap(cfg, 2.8, rng), 13.6, 6.4, Z, 160.0)];
    for (x, y, r) in [(-23.4, -7.6, 1.6), (23.2, -9.4, 1.7), (-22.6, 22.8, 1.8), (22.8, 22.4, 1.9), (0.0, 23.4, 1.5), (-11.4, -23.6, 1.3), (23.6, -23.4, 1.5)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.2));
    }
    for (x, y, a) in [(-9.6, -22.0, 30.0), (10.4, -22.4, -20.0), (-14.6, -9.6, 100.0), (17.4, 1.0, 100.0), (9.8, -2.4, 10.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.8;
        out.push(bone(cfg, v(x, y, PH + 0.3) - d, v(x, y, PH + 0.3) + d, 0.55));
    }
    out.push(iron_plate(cfg, 5.0, 4.4, rng).rotate(-90.0, 0.0, 24.0).translate(-12.0, -1.6, PH + 0.1));
    out.push(skull(cfg, -10.4, -0.8, PH + 0.9, 2.6, 40.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each creature is one body, the horn included, and the voice holds on to the idol.
    #[test]
    fn swindle_holds_together() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let parts = [("voice", voice(cfg)), ("believer", believer(cfg)), ("child", child(cfg)), ("cheese", cheese(cfg))];
            // the slice is gone on the side away from the leg of the hen
            let gap = cyl(-1.4, 0.0, 0.2, 0.3, 1.0, 12);
            assert!((&cheese(cfg) ^ &gap).volume() < 1e-6, "fdm {fdm}");
            for (name, m) in parts {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.001).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
            }
            let idol = idol(cfg, &mut Rng::new(204)).translate(0.0, IDOL, Z);
            let voice = voice(cfg).translate(CASK[0], CASK[1], Z + CASK_H - 0.1);
            // only the hand touches it
            let touch = &idol ^ &voice;
            assert!(touch.volume() > 0.01, "fdm {fdm}");
            let b = touch.bounding_box().unwrap();
            assert!(b.min()[2] > Z + CASK_H + 8.0 && b.max()[2] < Z + CASK_H + 11.0, "fdm {fdm}: {:?} {:?}", b.min(), b.max());
        }
    }

    /// The place between the braziers stays free for a 25 mm base, and nobody touches the ring, a brazier or the altar.
    #[test]
    fn swindle_leaves_room() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(204);
            let base = cyl(0.0, -12.6, PH + 0.6, 12.5, 30.0, 48);
            let mut others = ring(cfg, rng);
            others.push(altar(cfg, rng).translate(0.0, ALTAR, 0.0));
            others.extend([-1.0, 1.0].map(|q| put(&skull_brazier(cfg, rng), q * 18.0, -16.4, Z, q * 12.0)));
            for (i, m) in swindle(cfg).iter().enumerate() {
                assert!((m ^ &base).volume() < 1e-6, "{i} on the base, fdm {fdm}");
                for (k, o) in others.iter().enumerate() {
                    assert!((m ^ o).volume() < 1e-6, "{i} in {k}, fdm {fdm}");
                }
            }
        }
    }
}
