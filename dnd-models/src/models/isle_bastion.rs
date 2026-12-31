//! Round Bastion (#1543), 2x2. Pieces: bastion, deck, ballista, clip.
//!
//! The corner of the fortress: a wall arrives at the left end, in the rear row of squares, another one leaves at the rear end, in the
//! right column. The round body stands before the first and flush with the second, so four of them turned by 90 degrees close a ring.
//! The parapet has a gap at the front left, over the rungs. There, and over the walls, a 50 mm base finds the room that a full
//! circle of parapet on two squares would not leave it.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::capital::xz_prism;
use crate::kits::cavern::paving;
use crate::kits::isle::*;
use crate::kits::mountain::{barrel, flag_joints};
use crate::kits::place::Local;
use crate::kits::swamp::{crate_box, water_plate};
use crate::kits::underdark::{filled, lathe, polar, stool, turn, up};
use crate::kits::village::{at, bx, chain, cyl, cyl_y, diff, hull, rod, solid, torus, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Field, Op};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::FRAC_1_SQRT_2;

/// Outer edge: half the width of the plate and radius of the round body.
const R: f64 = crate::kits::village::G - EDGE;
/// Vaulted room, and the height of its wall. The deck rests in a funnel above it.
const ROOM: f64 = 14.0;
const VAULT: f64 = 35.5;
/// Radius of the well in which the deck lies between the walls, and of the ledge that carries it.
const WELL: f64 = R - 5.2;
const LEDGE: f64 = 18.0;
/// Middle of the door in the rear wall, its clear width and height.
const DOOR: [f64; 3] = [-6.5, 12.0, 30.5];
/// Angles of the arrow slits, their sills, and the angles of the piers under the ribs of the vault.
const SLITS: [f64; 4] = [-19.0, 15.0, 52.0, 86.0];
const SILL: f64 = 15.0;
const PIERS: [f64; 5] = [-107.0, -36.0, 33.0, 104.0, 176.0];
/// Angle of the rungs, outside from the sea to the gap in the parapet, inside up to the hatch.
const CLIMB: f64 = -72.0;
/// Place of the ballista on the deck: distance from the middle and angle; it shoots through the third embrasure.
const MOUNT: [f64; 2] = [7.0, 32.8];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1543);
    let [x, y] = polar(0.0, 0.0, MOUNT[0], MOUNT[1]);
    filled(vec![
        ("bastion", bastion(cfg, &mut rng)),
        ("deck", deck(cfg, &mut rng)),
        ("ballista", ballista(cfg).rotate(0.0, 0.0, MOUNT[1]).translate(x, y, Z_WALK)),
        ("clip", clip(cfg, -6.0, 10.5, Z_WALK + 0.01)),
    ])
}

/// Point and normal of the round face at an angle and a height.
fn on_drum(ang: f64, z: f64) -> (V3, V3) {
    let r = R - inset(z);
    (up(polar(0.0, 0.0, r, ang), z), sloped(up(polar(0.0, 0.0, 1.0, ang), 0.0)))
}

/// Point and normal of the straight face on the right, y from the middle.
fn on_right(y: f64, z: f64) -> (V3, V3) {
    (v(R - inset(z), y, z), sloped(v(1.0, 0.0, 0.0)))
}

/// From the frame of a `wall` (outer edge on y = 0, facing -Y) to the wall on the left and to the one on the right.
fn left(m: &Manifold) -> Manifold {
    m.translate(0.0, EDGE, 0.0)
}

fn right(m: &Manifold) -> Manifold {
    m.rotate(0.0, 0.0, 90.0).translate(R, 0.0, 0.0)
}

fn bastion(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let outer = |x0: f64, x1: f64, rng: &mut Rng| flat_joints(cfg, x0, x1, 9, inset, rng);
    let inner = flat_joints(cfg, -2.8, R, 10, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, INNER, 0.0);
    let round = &drum(cfg, R, 0.0, 0.0, CORBEL) - &round_joints(cfg, R, 14, rng);
    let near = left(&diff(&wall(-R, 4.0), &[outer(-R, -12.0, rng), inner]));
    let far = right(&(&wall(EDGE, R) - &outer(EDGE, R, rng)));

    let face = R - inset(SILL + 5.0);
    let frames = union(&SLITS.map(|a| turn(&slit_frame(face, SILL), 0.0, 0.0, a)));
    let shell = union(&[
        round,
        near,
        far,
        water_plate(cfg, 2.0, 2.0, rng, &[], None, &[]),
        bx(-R, R - INNER + 0.1, 21.0, R, 0.0, YARD),
        &frames ^ &drum(cfg, R, 0.5, 5.0, CORBEL),
        door_frame(cfg),
        emblem(cfg),
    ]);

    // the well with the funnel for the deck, the room, and what is cut through and into the walls
    let well = [[0.0, VAULT], [ROOM, VAULT], [LEDGE, CORBEL], [WELL, CORBEL], [WELL, Z_WALK + 1.0], [0.0, Z_WALK + 1.0]];
    let mut cuts = vec![
        lathe(cfg, &well, 0.0, 0.0, 0.0, 128),
        cyl(0.0, 0.0, YARD, ROOM, VAULT - YARD + 0.1, cfg.seg(96)),
        paving(cfg, 0.0, 0.0, ROOM - 0.4, YARD, rng),
        arch(cfg, DOOR[1], DOOR[2], 4.0, R + 1.0),
        turn(&store(), 0.0, 0.0, 140.0),
        joint(cfg, -R, EDGE + 0.5 * DEEP, 180.0),
        joint(cfg, R - 0.5 * DEEP, R, 90.0),
        pits(cfg, &on_drum, [-80.0, 88.0], [11.0, 38.0], cfg.choose(46, 20), rng),
        pits(cfg, &on_right, [2.0, 24.0], [11.0, 38.0], cfg.choose(12, 5), rng),
        walk_flags(cfg, rng),
    ];
    cuts.extend(SLITS.map(|a| turn(&slit(cfg, ROOM, face, SILL), 0.0, 0.0, a)));
    // courses of the room
    let g = cfg.pick(0.35, 0.6);
    cuts.extend((1..8).map(|i| cyl(0.0, 0.0, BED + COURSE * f64::from(i) - g / 2.0, ROOM + 0.35, g, cfg.seg(96))));
    cuts.extend((0..5).map(|i| {
        corbel_recess().translate(2.9 + 5.0 * f64::from(i), inset(CORBEL) / 2.0 - R, corbel_middle()).rotate(0.0, 0.0, 90.0)
    }));

    let mut out = vec![diff(&shell, &cuts), right(&parapet(EDGE, R - JOINT_GAP, 2)), leaf(cfg)];
    out.extend(sea(cfg, rng));
    out.extend(inside(cfg));
    for a in [-45.0, 33.5] {
        let (p, _) = on_drum(a, 36.0);
        out.push(beast_spout(cfg).rotate(0.0, 0.0, a).translate(p[0], p[1], p[2]));
    }
    out.extend(linspace(8.2, 37.6, 8).map(|z| on_drum(CLIMB, z)).map(|(p, n)| rung(cfg, p, n, 5.0)));
    let (p, n) = on_right(11.0, 19.0);
    out.push(mooring_ring(cfg, p, n));
    let (p, n) = on_drum(-45.0, 17.0);
    out.push(mooring_ring(cfg, p, n));
    out.push(rock_chain(cfg));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 70.0)
}

/// Round-headed opening in the rear wall, w wide and h high from the floor, between y0 and y1.
fn arch(cfg: &Cfg, w: f64, h: f64, y0: f64, y1: f64) -> Manifold {
    let (x, r) = (DOOR[0], w / 2.0);
    &bx(x - r, x + r, y0, y1, YARD, YARD + h - r) + &cyl_y(x, YARD + h - r, r, y0, y1, cfg.seg(64))
}

/// Dressed frame of the door with a keystone.
fn door_frame(cfg: &Cfg) -> Manifold {
    let y = EDGE + INNER;
    let top = YARD + DOOR[2];
    let key = [[-1.0, top - 1.0], [1.0, top - 1.0], [1.6, top + 2.2], [-1.6, top + 2.2]].map(|[a, b]| [a + DOOR[0], b]);
    // what fills the opening is cut out with the door
    union(&[arch(cfg, DOOR[1] + 3.2, DOOR[2] + 1.6, y - 1.0, y + 0.7), xz_prism(&key, y - 1.0, y + 1.2)])
}

/// The door stands wide open against the rear wall: planks, three iron bands, a ring to pull.
fn leaf(cfg: &Cfg) -> Manifold {
    let (x0, x1) = (-R + 0.2, -14.2);
    let (xm, r) = (0.5 * (x0 + x1), 0.5 * (x1 - x0));
    let (y0, y) = (EDGE + INNER - 0.2, EDGE + INNER + 1.4);
    let spring = YARD + DOOR[2] - 0.8 - r;
    let board = &bx(x0, x1, y0, y, YARD - 0.2, spring) + &cyl_y(xm, spring, r, y0, y, cfg.seg(48));
    let g = cfg.pick(0.18, 0.3);
    let gaps: Vec<Manifold> = [-0.5, 0.0, 0.5].map(|q| xm + q * r).map(|x| bx(x - g, x + g, y - 0.35, y + 1.0, YARD + 0.6, spring + 3.6)).into();
    let mut out = vec![diff(&board, &gaps)];
    for z in [7.5, 16.5, 25.5] {
        out.push(bx(x0 + 1.0, x1 + 0.9, y - 0.5, y + 0.4, z - 0.8, z + 0.8));
        if !cfg.fdm {
            out.extend([-0.7, -0.25, 0.25, 0.7].map(|q| crate::kits::village::sphere(0.45, 12).translate(xm + q * r, y + 0.4, z)));
        }
    }
    let ring = torus(1.2, cfg.pick(0.45, 0.6), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0);
    out.push(ring.translate(x0 + 2.6, y + 0.25, 20.4));
    union(&out)
}

/// Arms of the fortress over the door: a trident in a ring of rope.
fn emblem(cfg: &Cfg) -> Manifold {
    let (x, y, z) = (DOOR[0], EDGE + INNER + 0.1, 40.1);
    let r = cfg.pick(0.5, 0.6);
    let p = |a: f64, b: f64| v(x + a, y, z + b);
    let ring = torus(3.7, 0.65, 12, cfg.seg(64)).rotate(90.0, 0.0, 0.0).translate(x, y, z);
    let fork = chain(&[p(-1.7, 2.3), p(-1.6, 0.6), p(-0.8, -0.2), p(0.8, -0.2), p(1.6, 0.6), p(1.7, 2.3)], &[r], cfg.seg(16));
    union(&[ring, fork, rod(p(0.0, -3.4), p(0.0, 2.7), r, cfg.seg(16))])
}

/// Cutter for the store of bolts, a pointed niche in the thick corner between the walls, for a wall that looks to -Y.
fn store() -> Manifold {
    xz_prism(&[[-4.6, 6.0], [4.6, 6.0], [4.6, 13.5], [0.0, 18.1], [-4.6, 13.5]], -20.5, -12.0)
}

/// Joints of the flags on the walls, clear of the deck, the parapet and the joints for the next walls.
fn walk_flags(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let area = diff(
        &bx(-R + 0.6, R - PARAPET[0] - 0.4, EDGE + 0.6, R - 0.6, Z_WALK - 1.0, Z_WALK + 1.0),
        &[
            cyl(0.0, 0.0, 0.0, WELL + 0.8, 60.0, cfg.seg(96)),
            bx(-R, -R + 7.0, 9.4, 16.0, 40.0, 60.0),
            bx(9.4, 16.0, R - 7.0, R, 40.0, 60.0),
        ],
    );
    &union(&flag_joints(cfg, -R, R, 0.0, R, Z_WALK, rng, 5.5, &[])) ^ &area
}

/// Rocks, surf, weed and barnacles at the foot, and the seal that has found the helmet of a guard.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let rock = |stones: &[[f64; 6]], seed: u64| {
        sea_rock(cfg, &stones.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed)
    };
    // the foam follows the foot of the round body
    let line: Vec<[f64; 2]> = linspace(-84.0, 84.0, 24).map(|a| polar(0.0, 0.0, R - 2.2, a)).collect();
    vec![
        // the seal's rock, and a step to the rungs
        rock(&[[-19.2, -19.8, 2.2, 5.6, 5.4, 5.6], [-14.6, -22.6, 2.0, 2.8, 2.4, 2.6]], 11),
        rock(&[[-23.0, -9.0, 2.0, 2.4, 3.4, 4.6]], 12),
        // the sharp one that breaks the waves
        rock(&[[20.4, -20.2, 2.2, 4.4, 4.2, 9.6], [23.2, -14.6, 2.0, 2.6, 3.0, 4.6], [14.6, -22.8, 2.0, 3.4, 2.4, 3.6]], 13),
        foam(cfg, &line, 0.9, 14),
        foam(cfg, &[[11.0, -24.0], [15.0, -24.2], [19.6, -24.0], [23.9, -22.0], [24.0, -17.0], [24.2, -12.0]], 0.85, 15),
        splash(cfg, &on_drum, 35.0, 15.0, 11.5),
        weed(cfg, &on_drum, [-88.0, 89.0], 4.2, rng),
        weed(cfg, &on_right, [1.0, 23.8], 1.6, rng),
        barnacles(cfg, &on_drum, [-84.0, 84.0], 4.0, cfg.choose(45, 24), rng),
        barnacles(cfg, &on_right, [2.0, 23.6], 1.5, cfg.choose(12, 7), rng),
        solid(Field::from_ops(&seal(cfg), cfg.vox(0.1), 0.6)),
    ]
}

/// Chain from the mooring ring at the front left down to the rock, past the seal's tail.
fn rock_chain(cfg: &Cfg) -> Manifold {
    let line = [12.4, 7.0].map(|z| on_drum(-45.0, z)).map(|(p, n)| p + n * 0.4);
    iron_chain(cfg, &[line[0], line[1], line[1] + v(1.4, -2.4, -1.2)], on_drum(-45.0, 17.0).1)
}

/// The seal lies on its rock with its chest up and keeps a straight face under a kettle hat that is too large for it.
fn seal(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-20.1, -20.1, 6.0), rot(0.0, 0.0, -24.0), 1.0);
    let spine = [[0.0, 4.4, 0.4], [0.0, 2.4, 0.9], [0.0, 0.0, 1.3], [0.0, -1.5, 2.9], [0.0, -1.7, 4.6]];
    let thin = cfg.pick(0.4, 0.55);
    let mut o = vec![
        add(k.vine(&spine, &[0.75, 1.5, 2.0, 1.65, 1.15]), 0.0),
        add(k.ell([0.0, -1.0, 0.6], [1.7, 1.8, 1.4]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        // fore and hind flippers on the rock
        o.push(add(k.cone([1.2 * s, -1.6, 1.6], [2.5 * s, -2.2, 0.5], 0.75, 0.5), 0.25));
        o.push(add(k.ell_r([2.8 * s, -2.5, 0.3], [1.1, 0.75, thin.max(0.6)], rot(0.0, 0.0, -25.0 * s)), 0.2));
        o.push(add(k.ell_r([0.75 * s, 5.2, 0.5], [0.65, 1.4, thin.max(0.55)], rot(0.0, 0.0, -22.0 * s)), 0.25));
    }
    let h = Local::new(k.p(0.0, -1.9, 5.3), k.r * rot(-6.0, 0.0, 14.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.35, 1.5, 1.25]), 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.42 * s, -1.3, -0.25], [0.6, 0.6, 0.5]), 0.12)); // whisker pad
        o.push(add(h.sphere([0.68 * s, -1.12, 0.35], cfg.pick(0.33, 0.4)), 0.02));
        if !cfg.fdm {
            for (x, z) in [(0.4, -0.12), (0.68, -0.24), (0.45, -0.46)] {
                o.push(sub(h.sphere([x * s, -1.9, z], 0.13), 0.02));
            }
        }
    }
    o.push(add(h.ell([0.0, -1.82, 0.08], [0.32, 0.25, 0.24]), 0.04));
    // kettle hat, pushed to the back of the head: brim that slopes down, bowl with a ridge
    let hat = Local::new(h.p(0.0, 0.25, 0.75), h.r * rot(9.0, 5.0, 0.0), 1.0);
    o.push(add(hat.disc([0.0, 0.0, -0.1], [0.0, 0.0, 0.75], 2.45, 1.5, 0.15), 0.05));
    o.push(add(hat.ell([0.0, 0.0, 0.7], [1.55, 1.6, 1.45]), 0.12));
    o.push(add(hat.vine(&[[0.0, -1.5, 1.0], [0.0, -0.9, 1.95], [0.0, 0.0, 2.25], [0.0, 0.9, 1.95], [0.0, 1.5, 1.0]], &[0.35; 5]), 0.08));
    o
}

/// Piers of the vault, rungs to the hatch, the bolts in their store, and the few things of the watch.
fn inside(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let on = |r: f64, a: f64, z: f64| up(polar(0.0, 0.0, r, a), z);
    // a pier with a flared head, which stays below the deck
    let pier = [[0.0, YARD - 0.2], [1.5, YARD - 0.2], [1.5, YARD + 0.8], [1.1, YARD + 1.6], [1.1, 32.6], [1.9, 33.6], [1.9, VAULT - 0.1], [0.0, VAULT - 0.1]];
    let piers = PIERS.map(|a| polar(0.0, 0.0, ROOM - 0.1, a)).map(|[x, y]| lathe(cfg, &pier, x, y, 0.0, 32));
    let mut out = vec![&union(&piers) ^ &cyl(0.0, 0.0, 0.0, ROOM + 0.4, 50.0, cfg.seg(96))];
    for z in linspace(7.0, 32.0, 7) {
        let n = -up(polar(0.0, 0.0, 1.0, CLIMB), 0.0);
        out.push(rung(cfg, on(ROOM, CLIMB, z), n, 5.0));
    }
    // butts of the stored bolts, each with a nock
    let mut bolts = Vec::new();
    for (row, n) in [4, 3, 2].into_iter().enumerate() {
        for i in 0..n {
            let (x, z) = (2.2 * (i as f64 - 0.5 * (n - 1) as f64), 6.95 + 1.85 * row as f64);
            let y = -15.2 - 0.5 * ((i + 2 * row) % 3) as f64;
            let nock = bx(x - 0.3, x + 0.3, y - 0.7, y + 1.0, z - 2.0, z + 2.0);
            bolts.push(&cyl_y(x, z, 1.17, -21.0, y, s) - &nock);
        }
    }
    out.push(turn(&union(&bolts), 0.0, 0.0, 140.0));
    // a barrel of more bolts under the front slits, a crate, a stool with a mug
    let [x, y] = polar(0.0, 0.0, 10.8, -2.0);
    out.push(barrel(cfg, x, y, YARD - 0.1, 2.3, 6.4));
    for (a, b, l) in [(-0.9, 0.5, 7.0), (0.8, 0.7, 8.4), (0.1, -0.9, 6.0)] {
        let (p, d) = (v(x + a, y + b, YARD + 5.6), v(0.12 * a, 0.12 * b, 1.0).unit());
        out.push(rod(p, p + d * l, 0.6, s));
        out.push(hull(&[at(&cyl(0.0, 0.0, 0.0, 1.0, 0.3, s), p + d * (l - 2.6)), at(&cyl(0.0, 0.0, 0.0, 0.3, 0.2, s), p + d * l)]));
    }
    let [x, y] = polar(0.0, 0.0, 9.6, 84.0);
    out.push(crate_box(cfg, x, y, YARD - 0.1, 4.4, -8.0));
    let [x, y] = polar(0.0, 0.0, 9.8, 48.0);
    out.push(stool(cfg, x, y, YARD, 4.6, 1.9));
    out.push(cyl(x, y, YARD + 4.5, 0.75, 1.5, s));
    out
}

/// The fighting deck: a stopper whose underside is the ribbed vault of the room, with the corbels and the parapet to the sea.
fn deck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let r = WELL - 0.3;
    let low = VAULT + 0.1;
    let core = [[0.0, low], [ROOM - 0.7, low], [ROOM - 0.7 + CORBEL - low, CORBEL], [r, CORBEL], [r, Z_WALK], [0.0, Z_WALK]];
    let rise = R - r;
    let ring = [[r - 1.0, CORBEL], [r, CORBEL], [R, CORBEL + rise], [R, Z_WALK], [r - 1.0, Z_WALK]];
    let sea_side = bx(-R - 1.0, R + 1.0, -R - 1.0, -0.1, 30.0, 70.0);
    let body = union(&[
        lathe(cfg, &core, 0.0, 0.0, 0.0, 128),
        &lathe(cfg, &ring, 0.0, 0.0, 0.0, 128) ^ &sea_side,
        round_parapet(cfg, R, -55.0, 89.7, 4),
    ]);

    // the vault: a 45-degree cone with a level crown
    let (spring, crown) = (ROOM - 2.5, 45.0);
    let cone = [[0.0, low - 1.0], [spring + 1.0, low - 1.0], [spring - (crown - low), crown], [0.0, crown]];
    let mut cuts = vec![lathe(cfg, &cone, 0.0, 0.0, 0.0, 96)];
    let z = corbel_middle();
    cuts.extend((0..14).map(|k| {
        corbel_recess().translate(0.0, -(r + z - CORBEL), z).rotate(0.0, 0.0, -83.0 + 166.0 * f64::from(k) / 13.0)
    }));
    let [x, y] = polar(0.0, 0.0, MOUNT[0], MOUNT[1]);
    cuts.push(ballista_socket(cfg).translate(x, y, Z_WALK));
    let hatch = |half: f64| turn(&bx(-half, half, -10.6 - half, half - 10.6, Z_WALK - 0.45, Z_WALK + 1.0), 0.0, 0.0, CLIMB);
    let g = cfg.pick(0.4, 0.6);
    let [hx, hy] = polar(0.0, 0.0, 12.0, CLIMB);
    cuts.push(&hatch(3.2) - &hatch(3.2 - g));
    cuts.push(torus(0.9, 0.5 * g, 10, cfg.seg(24)).translate(hx, hy, Z_WALK));
    // flags, clear of the hatch and of the plate of the ballista
    let area = union(&[
        cyl(0.0, 0.0, 40.0, r - 0.7, 20.0, cfg.seg(96)),
        &cyl(0.0, 0.0, 40.0, R - PARAPET[0] - 0.4, 20.0, cfg.seg(96)) ^ &bx(-R, R, -R, -0.8, 30.0, 70.0),
    ]);
    let keep = [hatch(3.7), cyl(x, y, 40.0, 5.4, 20.0, cfg.seg(48))];
    cuts.push(&union(&flag_joints(cfg, -R, R, -R, R, Z_WALK, rng, 5.5, &keep)) ^ &area);

    let ribs = union(&PIERS.map(|a| {
        let p = |q: f64, z: f64| up(polar(0.0, 0.0, q, a), z);
        rod(p(spring + 0.6, low - 0.6), p(1.5, crown + 0.4), 0.95, cfg.seg(20))
    }));
    // the last rung hangs under the edge, between the corbels
    let (z, q) = (42.6, FRAC_1_SQRT_2);
    let out = up(polar(0.0, 0.0, 1.0, CLIMB), 0.0);
    let last = rung(cfg, out * (r + z - CORBEL) + UP * z, (out - UP) * q, 5.0);
    union(&[diff(&body, &cuts), &ribs ^ &bx(-R, R, -R, R, low, crown + 1.0), last])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 50 mm base has room on the deck, set back and to the left: nothing of the bastion stands above the walk there.
    #[test]
    fn large_base_misses_the_parapet() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let base = cyl(-2.4, 6.0, Z_WALK + 0.05, 25.0, 4.0, 128);
            let walls = &round_parapet(cfg, R, -55.0, 89.7, 4) + &right(&parapet(EDGE, R - JOINT_GAP, 2));
            assert!((&walls ^ &base).volume() < 0.01, "fdm {fdm}");
        }
    }

    /// Each piece is one body, and no piece cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }

    /// The hind flippers of the seal stay out of the wall, its hat stays on the plate, and the chain runs past it.
    #[test]
    fn the_seal_lies_free() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let seal = solid(Field::from_ops(&seal(cfg), cfg.vox(0.1), 0.6));
            assert!((&seal ^ &drum(cfg, R, 0.0, 0.0, CORBEL)).volume() < 0.1, "fdm {fdm}");
            assert!((&seal ^ &rock_chain(cfg)).volume() < 0.1, "fdm {fdm}");
            assert!((&seal - &bx(-R, R, -R, R, 0.0, 70.0)).volume() < 1e-6, "fdm {fdm}");
        }
    }
}
