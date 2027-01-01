//! Harbor Chain Tower (#1548), 2x2. Pieces: tower, watch, deck.
//!
//! Round tower in the surf that closes the harbor. On the ground the windlass room with the great drum, whose chain leaves through
//! the jaws of a sea beast and goes down into the water; over it the room of the watch; on top the fighting deck with the signal
//! fire, where the washing of the watch dries between two poles. Watch and deck lift off.
//!
//! The deck has the corbels and the parapet of the walls, `LIFT` higher.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::capital::{bed, table, xz_prism};
use crate::kits::cavern::paving;
use crate::kits::isle::*;
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, fire_basket};
use crate::kits::place::Local;
use crate::kits::river::sculpted;
use crate::kits::swamp::{coil, crate_box, water_plate};
use crate::kits::underdark::{ball, filled, lathe, polar, stool, turn, up};
use crate::kits::village::{bx, chain, cyl, cyl_x, cyl_y, diff, hull, prism, rod, torus, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Manifold, Result};

/// Outer edge: half the width of the plate and radius of the tower.
const R: f64 = crate::kits::village::G - EDGE;
/// How much higher than on a wall the deck lies, and the foot of its corbels: the seat of the deck.
const LIFT: f64 = 26.0;
const HEAD: f64 = CORBEL + LIFT;
/// Radius of the tower over the sloped foot.
const NECK: f64 = 20.0;
/// Windlass room: radius, and the top of its walls, where the watch lies.
const ROOM: f64 = 15.5;
const SEAT: f64 = 35.0;
/// Room of the watch: radius and floor.
const WATCH: f64 = 17.0;
const FLOOR: f64 = 40.0;
/// Door at the rear: clear width and height. Outer face of its porch.
const DOOR: [f64; 2] = [12.0, 30.5];
const PORCH: f64 = 23.5;
/// Middle of the beast's mouth and of the drum: height, and the place of the drum's axle (y).
const MOUTH: f64 = 13.0;
const AXLE: f64 = -0.6;
/// Slits of both rooms, their sills.
const LOW: [f64; 4] = [-100.0, -52.0, 52.0, 100.0];
const HIGH: [f64; 5] = [-120.0, -60.0, 0.0, 60.0, 120.0];
const SILLS: [f64; 2] = [19.0, 46.0];
/// Angles of the keys under the watch and under the deck.
const KEYS: [f64; 3] = [-28.0, 78.0, 150.0];
/// Crab on the wall: angle, height, and where its lower claw is, in its own axes.
const SNIPPER: [f64; 2] = [18.5, 4.9];
const SNIP: [f64; 3] = [1.6, -5.8, 0.5];
/// Angle of the rungs in both rooms.
const CLIMB: f64 = -142.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1548);
    filled(vec![("tower", tower(cfg, &mut rng)), ("watch", watch(cfg, &mut rng)), ("deck", deck(cfg, &mut rng))])
}

/// Point and normal of the sloped face at an angle and a height.
fn face(ang: f64, z: f64) -> (V3, V3) {
    (up(polar(0.0, 0.0, R - inset(z), ang), z), sloped(up(polar(0.0, 0.0, 1.0, ang), 0.0)))
}

/// Joints of courses round a wall of radius r that looks inward, from the height z0 up.
fn courses(cfg: &Cfg, r: f64, z0: f64, n: usize) -> Vec<Manifold> {
    let g = cfg.pick(0.35, 0.6);
    (0..n).map(|i| cyl(0.0, 0.0, z0 + COURSE * i as f64 - g / 2.0, r + 0.35, g, cfg.seg(96))).collect()
}

/// Rungs in the wall of a round room of radius r.
fn rungs(cfg: &Cfg, r: f64, z: [f64; 2], n: usize) -> Vec<Manifold> {
    let out = up(polar(0.0, 0.0, 1.0, CLIMB), 0.0);
    linspace(z[0], z[1], n).map(|z| rung(cfg, out * r + UP * z, -out, 4.6)).collect()
}

fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [w, h] = DOOR;
    let far = R - inset(SILLS[0] + 5.0);
    let porch = &bx(-9.6, 9.6, 12.0, PORCH, 0.0, SEAT) - &flat_joints(cfg, -9.6, 9.6, 8, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, PORCH, 0.0);
    let frames = union(&LOW.map(|a| turn(&slit_frame(far, SILLS[0]), 0.0, 0.0, a)));
    let shell = union(&[
        &drum(cfg, R, 0.0, 0.0, SEAT) - &round_joints(cfg, R, 14, rng),
        porch,
        water_plate(cfg, 2.0, 2.0, rng, &[[0.0, -R + 0.6, 1.2]], None, &[]),
        // the yard behind the tower
        bx(-R, R, 12.5, R, 0.0, YARD),
        &frames ^ &drum(cfg, R, 0.5, 5.0, SEAT),
        door_frame(w, h).rotate(0.0, 0.0, 180.0).translate(0.0, PORCH, YARD),
    ]);
    let mut cuts = vec![
        cyl(0.0, 0.0, YARD, ROOM, SEAT, cfg.seg(96)),
        paving(cfg, 0.0, 0.0, ROOM - 0.4, YARD, rng),
        xz_prism(&opening(w, h), 5.0, R + 2.0).translate(0.0, 0.0, YARD),
        pits(cfg, &face, [-120.0, 120.0], [18.0, 33.0], cfg.choose(36, 16), rng),
        &union(&crate::kits::mountain::flag_joints(cfg, -R, R, 12.0, R, YARD, rng, 5.5, &[]))
            ^ &diff(&bx(0.8 - R, R - 0.8, 13.4, R - 0.8, 0.0, 9.0), &[cyl(0.0, 0.0, 0.0, R - 1.0, 9.0, 64), bx(-10.0, 10.0, 0.0, R, 0.0, 9.0)]),
    ];
    cuts.extend(LOW.map(|a| turn(&slit(cfg, ROOM, far, SILLS[0]), 0.0, 0.0, a)));
    cuts.extend(courses(cfg, ROOM, BED + COURSE, 7));

    // the hole for the chain goes on through the throat of the beast
    cuts.push(cyl_y(0.0, MOUTH, 2.9, -R - 1.0, 1.0 - ROOM, cfg.seg(48)));

    let mut out = vec![diff(&shell, &cuts), sculpted(cfg, &beast(cfg))];
    out.extend(KEYS.map(|a| turn(&key(3.0, [0.0, -17.9], 0.0, SEAT), 0.0, 0.0, a)));
    out.extend(rungs(cfg, ROOM, [7.4, 32.0], 7));
    out.extend(sea(cfg, rng));
    out.extend(windlass_room(cfg));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 60.0)
}

/// Head of a sea beast on the front of the tower round the hole of the chain. Coordinates: along the face, up, out of it.
fn beast(cfg: &Cfg) -> Vec<Op> {
    let (c, n) = face(0.0, MOUTH);
    let k = Local::new(c, crate::geom::basis(n, UP), 1.0);
    let thin = cfg.pick(0.45, 0.6);
    let mut o = vec![
        add(k.ell([0.0, 1.0, -0.6], [6.6, 7.2, 2.0]), 0.0),
        add(k.ell([0.0, 5.2, 0.4], [4.2, 2.6, 1.8]), 0.8), // brow
        add(k.ell([0.0, -4.6, 0.2], [4.0, 1.8, 1.6]), 0.6), // chin
    ];
    // lips round the mouth
    let lips: Vec<[f64; 3]> = (0..=16).map(|i| (std::f64::consts::TAU * f64::from(i) / 16.0).sin_cos()).map(|(s, c)| [3.9 * s, 3.7 * c, 1.0]).collect();
    o.push(add(k.vine(&lips, &[0.95; 17]), 0.3));
    o.push(sub(k.cone([0.0, 0.0, 6.0], [0.0, 0.0, -6.0], 2.7, 2.7), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([3.3 * s, 5.4, 1.5], 1.25), 0.15));
        o.push(add(k.vine(&[[1.2 * s, 5.6, 2.0], [3.2 * s, 7.2, 2.0], [5.4 * s, 6.6, 1.2]], &[0.7, 0.8, 0.5]), 0.25));
        o.push(add(k.sphere([0.9 * s, 5.3, 2.0], 0.6), 0.25)); // nostril
        // fins like a frill on both sides
        for (a, l) in [(62.0f64, 5.2), (90.0, 6.0), (118.0, 5.2), (146.0, 4.0)] {
            let (x, y) = (s * a.to_radians().sin(), a.to_radians().cos());
            // they follow the round wall
            let tip = (5.2 + l) * x;
            o.push(add(k.cone([5.2 * x, 1.0 + 5.6 * y, 0.0], [tip, 1.0 + (5.6 + l) * y, 0.2 - tip * tip / 44.0], 1.0, thin), 0.45));
        }
        // teeth over and under the hole
        for (x, y, d) in [(1.3, 3.2, -1.2), (2.7, 2.2, -1.0), (1.5, -3.1, 1.2)] {
            o.push(add(k.cone([x * s, y, 1.4], [x * s * 0.95, y + d, 1.5], 0.7, thin), 0.08));
        }
        if !cfg.fdm {
            o.push(sub(k.sphere([3.3 * s, 5.2, 2.75], 0.42), 0.05));
            o.push(sub(k.sphere([0.95 * s, 5.2, 2.6], 0.24), 0.05));
        }
    }
    o
}

/// Surf at the foot, and rocks on both sides of the chain.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let rock = |s: &[[f64; 6]], seed: u64| sea_rock(cfg, &s.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed);
    let foot = |a0: f64, a1: f64| linspace(a0, a1, 16).map(|a| polar(0.0, 0.0, R - 2.2, a)).collect::<Vec<_>>();
    let mut out = vec![
        rock(&[[-19.6, -20.0, 2.2, 5.0, 4.8, 8.4], [-23.0, -13.6, 2.0, 2.4, 3.2, 4.4], [-13.6, -23.0, 2.0, 3.0, 2.2, 3.4]], 21),
        rock(&[[20.2, -19.4, 2.2, 4.6, 5.2, 5.6], [14.8, -23.0, 2.0, 3.0, 2.0, 2.8], [23.2, -11.0, 2.0, 2.0, 3.0, 3.6]], 22),
        foam(cfg, &foot(-104.0, -7.0), 0.9, 23),
        foam(cfg, &foot(7.0, 104.0), 0.9, 24),
        splash(cfg, &face, -40.0, 14.0, 11.0),
        // no weed where the beast has its chin and the crab climbs
        weed(cfg, &face, [-106.0, -16.0], 4.2, rng),
        weed(cfg, &face, [30.0, 106.0], 4.2, rng),
        barnacles(cfg, &face, [-104.0, -28.0], 4.0, cfg.choose(24, 12), rng),
        barnacles(cfg, &face, [28.0, 104.0], 4.0, cfg.choose(24, 12), rng),
    ];
    let (p, n) = face(76.0, 16.0);
    out.push(mooring_ring(cfg, p, n));
    out.push(sculpted(cfg, &snipper(cfg)));
    out
}

/// Crab on the wall right of the chain, which snips at it with its lower claw and waves the other.
fn snipper(cfg: &Cfg) -> Vec<Op> {
    let (p, n) = face(SNIPPER[0], SNIPPER[1]);
    crab(cfg, &Local::new(p, crate::geom::basis(n, UP) * rot(0.0, 0.0, -90.0), 1.0), [SNIP, [-2.6, -0.9, 2.8]])
}

/// The great drum with its chain, wheel and pawl, and what the crew needs.
fn windlass_room(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(48);
    let (y, z) = (AXLE, MOUTH);
    let r = 4.9;
    let wire = cfg.pick(0.75, 0.85);
    let mut out = vec![cyl_x(y, z, r, -6.6, 6.6, s), cyl_x(y, z, 1.1, -8.8, 11.4, s)];
    for q in [-1.0, 1.0] {
        // flanges and the frames that carry the axle
        out.push(cyl_x(y, z, 6.7, 6.0 * q - 0.6, 6.0 * q + 0.6, s));
        let x = 8.0 * q;
        out.push(hull(&[bx(x - 0.9, x + 0.9, y - 5.2, y - 3.0, YARD - 0.2, YARD + 1.0), cyl_x(y, z, 2.0, x - 0.9, x + 0.9, s)]));
        out.push(hull(&[bx(x - 0.9, x + 0.9, y + 3.0, y + 5.2, YARD - 0.2, YARD + 1.0), cyl_x(y, z, 2.0, x - 0.9, x + 0.9, s)]));
        out.push(bx(x - 1.1, x + 1.1, y - 6.0, y + 6.0, YARD - 0.2, YARD + 1.3));
    }
    // the chain on the drum, fused to it, and the heap under it that carries the drum
    out.extend((-3..=3).map(|i| torus(r + 0.3, wire, 12, s).rotate(0.0, 90.0, 0.0).translate(1.6 * f64::from(i), y, z)));
    let mound = [[0.0, -0.2], [5.4, -0.2], [5.0, 1.2], [3.6, 3.0], [2.6, 6.0], [0.0, 6.0]];
    out.push(lathe(cfg, &mound, 0.0, y, YARD, 40));
    out.extend([(5.1, 0.9), (4.3, 2.1), (3.5, 3.4)].map(|(r, h)| torus(r, 0.7, 10, s).translate(0.0, y, YARD + h)));
    // wheel of eight handles, to be walked round by two
    out.push(cyl_x(y, z, 2.0, 9.8, 11.4, s));
    let grip = cfg.pick(0.6, 0.7);
    for i in 0..4 {
        let (b, a) = (22.5 + 45.0 * f64::from(i)).to_radians().sin_cos();
        let d = v(0.0, a, b) * 7.6;
        out.push(rod(v(10.6, y, z) - d, v(10.6, y, z) + d, grip, 16));
    }
    // pawl on the left flange
    out.push(hull(&[cyl_x(y + 5.6, z + 5.0, 0.8, -7.8, -6.2, 20), cyl_x(y + 3.4, z + 6.8, 0.5, -7.8, -6.2, 20)]));
    out.push(hull(&[bx(-8.6, -7.2, y + 4.9, y + 6.3, z + 4.2, z + 5.6), bx(-8.6, -7.2, y + 3.4, y + 5.2, YARD, YARD + 1.0)]));

    // chain: from the front of the drum through the mouth, over the lip and down into the sea
    let lip = 1.5 - R;
    let line = [v(0.0, y - r - 0.4, z), v(0.0, lip, MOUTH - 1.2), v(0.0, lip, 1.6)];
    out.push(iron_chain(cfg, &line, v(1.0, 0.0, 0.0)));

    // grease tub, a crate, a stool with a mug, rope
    let [x, y] = polar(0.0, 0.0, 12.0, -78.0);
    out.push(barrel(cfg, x, y, YARD - 0.1, 2.3, 5.6));
    let [x, y] = polar(0.0, 0.0, 12.0, 126.0);
    out.push(crate_box(cfg, x, y, YARD - 0.1, 4.6, 38.0));
    out.push(cyl(x, y, YARD + 3.6, 0.8, 1.7, 24));
    let [x, y] = polar(0.0, 0.0, 11.6, -112.0);
    out.push(stool(cfg, x, y, YARD, 4.6, 1.9));
    let [x, y] = polar(0.0, 0.0, 12.0, 24.0);
    out.push(coil(cfg, x, y, YARD - 0.1, 2.6, 3));
    out
}

/// Room of the watch: goes on from the sloped foot to an upright wall, with five slits; its floor lies on the walls below.
fn watch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let low = SEAT + 0.05;
    let cone = &drum(cfg, R, 0.0, low, CORBEL) - &round_joints(cfg, R, 14, rng);
    let wall = cyl(0.0, 0.0, CORBEL - 0.1, NECK, HEAD - CORBEL + 0.1, cfg.seg(128));
    // the courses of the upright part are those of the foot, moved up
    let ring = lathe(cfg, &[[NECK - 1.0, -1.5], [NECK, -1.5], [NECK + 0.8, -0.7], [NECK + 0.8, 0.5], [NECK, 1.3], [NECK - 1.0, 1.3]], 0.0, 0.0, CORBEL + 1.0, 128);
    let (g, dep) = (cfg.pick(0.35, 0.6), cfg.pick(0.35, 0.4));
    let mut joints = Vec::new();
    for i in 1..7 {
        let z = CORBEL + 2.3 + COURSE * i as f64;
        if z < HEAD - 1.5 {
            joints.push(&cyl(0.0, 0.0, z - g / 2.0, NECK + 2.0, g, cfg.seg(128)) - &cyl(0.0, 0.0, z - g, NECK - dep, 2.0 * g, cfg.seg(128)));
        }
        if !cfg.fdm {
            let slot = bx(-g / 2.0, g / 2.0, -NECK - 2.0, dep - NECK, z - COURSE, z.min(HEAD - 1.0));
            let shift = 0.5 * (i % 2) as f64 + rng.uniform(-0.1, 0.1);
            joints.extend((0..14).map(|k| slot.rotate(0.0, 0.0, 360.0 * (f64::from(k) + shift) / 14.0)));
        }
    }
    let frames = union(&HIGH.map(|a| turn(&slit_frame(NECK, SILLS[1]), 0.0, 0.0, a)));
    let grown = cyl(0.0, 0.0, CORBEL, NECK + 0.5, HEAD - CORBEL, cfg.seg(128));
    let shell = union(&[cone, &wall - &union(&joints), ring, &frames ^ &grown]);

    let mut cuts = vec![
        cyl(0.0, 0.0, FLOOR, WATCH, 40.0, cfg.seg(96)),
        paving(cfg, 0.0, 0.0, WATCH - 0.4, FLOOR, rng),
        hatch(cfg, FLOOR, ROOM - 4.0),
    ];
    cuts.extend(HIGH.map(|a| turn(&slit(cfg, WATCH, NECK, SILLS[1]), 0.0, 0.0, a)));
    cuts.extend(courses(cfg, WATCH, CORBEL + 2.3 + COURSE, 5));
    cuts.extend(KEYS.map(|a| turn(&keyhole(cfg, 3.0, [0.0, -17.9], 0.0, SEAT), 0.0, 0.0, a)));

    let mut out = vec![diff(&shell, &cuts)];
    out.extend(KEYS.map(|a| turn(&key(1.8, [0.0, -18.5], 0.0, HEAD), 0.0, 0.0, a)));
    out.extend(rungs(cfg, WATCH, [FLOOR + 4.0, HEAD - 3.0], 5));
    out.extend(quarters(cfg));
    union(&out)
}

/// Outline of a trapdoor in a floor at z, at the distance r on the side of the rungs, with the slot of its handle.
fn hatch(cfg: &Cfg, z: f64, r: f64) -> Manifold {
    let g = cfg.pick(0.4, 0.6);
    let square = |a: f64, d: f64| bx(-a, a, -r - a, a - r, z - d, z + 1.0);
    let ring = torus(1.0, cfg.pick(0.3, 0.4), 12, cfg.seg(32)).translate(0.0, -r, z);
    turn(&union(&[&square(3.0, 0.45) - &square(3.0 - g, 1.0), ring]), 0.0, 0.0, CLIMB)
}

/// Bed, table with a chart, spyglass on three legs, signal flags, a barrel.
fn quarters(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let z = FLOOR;
    let leg = cfg.r_haft(0.5);
    let mut out = vec![
        bed(6.0, 13.2, -8.2, 9.4, z),
        table(cfg, -5.6, 7.8, z, 9.4, 6.0, 7.6),
        // chart with a compass, a candle
        bx(-9.0, -3.4, 5.9, 9.7, z + 7.5, z + 8.0),
        torus(1.1, 0.4, 10, s).translate(-5.4, 7.6, z + 8.0),
        cyl(-2.0, 6.6, z + 7.4, 0.6, 2.4, s),
        stool(cfg, -6.0, 2.0, z, 4.6, 1.9),
        barrel(cfg, 4.6, 13.0, z - 0.1, 2.2, 6.0),
        // a boot beside the bed, the other one has walked under the table
        hull(&[cyl(3.8, 4.0, z - 0.1, 0.8, 2.6, s), bx(3.1, 4.5, 1.8, 2.4, z - 0.1, z + 0.8)]),
        hull(&[cyl(-7.8, 7.0, z - 0.1, 0.8, 2.6, s), bx(-8.5, -7.1, 4.8, 5.4, z - 0.1, z + 0.8)]),
    ];
    // spyglass that looks out of the front slit
    let (c, d) = (v(0.0, -10.4, z + 9.6), v(0.0, -1.0, 0.06).unit());
    out.extend([v(-2.4, -8.4, z - 0.1), v(2.4, -8.4, z - 0.1), v(0.0, -13.2, z - 0.1)].map(|p| rod(p, c, leg, 16)));
    out.push(union(&[rod(c - d * 5.0, c, 0.8, s), rod(c - d * 0.4, c + d * 4.6, 1.15, s), rod(c + d * 3.8, c + d * 4.8, 1.5, s)]));
    // rolled signal flags in a box against the wall
    out.push(bx(-16.0, -11.6, -5.6, 1.4, z - 0.2, z + 5.0));
    for (i, y) in [-4.4, -2.1, 0.2].into_iter().enumerate() {
        out.push(cyl(-13.6, y, z + 4.0, 0.95, 8.4 + i as f64, s));
        out.push(cyl(-13.6, y, z + 4.0, leg, 10.4 + i as f64, s));
    }
    out
}

/// The fighting deck with the signal fire and the washing line.
fn deck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let top = Z_WALK + LIFT;
    let low = HEAD + 0.05;
    let rise = R - NECK;
    let body = lathe(cfg, &[[0.0, low], [NECK, low], [R, HEAD + rise], [R, top], [0.0, top]], 0.0, 0.0, 0.0, 128);
    let mut cuts: Vec<Manifold> = (0..24)
        .map(|k| corbel_recess().translate(0.0, -(NECK + 0.5 * rise), corbel_middle() + LIFT).rotate(0.0, 0.0, 15.0 * f64::from(k)))
        .collect();
    // a shallow dome lightens the deck: 45 degrees up to a level crown
    let (a, crown) = (WATCH - 1.0, 5.0);
    cuts.push(lathe(cfg, &[[0.0, low - 1.0], [a, low - 1.0], [a, low], [a - crown, low + crown], [0.0, low + crown]], 0.0, 0.0, 0.0, 96));
    cuts.extend(KEYS.map(|a| turn(&keyhole(cfg, 1.8, [0.0, -18.5], 0.0, HEAD), 0.0, 0.0, a)));
    cuts.push(paving(cfg, 0.0, 0.0, R - PARAPET[0] - 0.8, top, rng));
    cuts.push(hatch(cfg, top, WATCH - 4.4));
    let mut out = vec![diff(&body, &cuts)];
    out.extend([-90.0, 90.0].map(|a| round_parapet(cfg, R, a, a + 180.0, 5).translate(0.0, 0.0, LIFT)));

    // signal fire on a stone foot, away from the front, where a figure has room
    let [x, y] = polar(0.0, 0.0, 12.6, 128.0);
    out.push(lathe(cfg, &[[0.0, top - 0.2], [4.0, top - 0.2], [4.0, top + 1.0], [2.4, top + 2.4], [2.4, top + 4.0], [3.4, top + 5.0], [3.4, top + 5.8], [0.0, top + 5.8]], x, y, 0.0, 40));
    out.push(fire_basket(cfg, x, y, top + 5.6, rng));
    // the washing: long johns, a shirt and one sock on a line between two poles at the parapet
    let (a, b) = (up(polar(0.0, 0.0, 20.6, -124.0), top), up(polar(0.0, 0.0, 20.6, 172.0), top));
    out.push(washing(cfg, a, b));
    union(&out)
}

fn washing(cfg: &Cfg, a: V3, b: V3) -> Manifold {
    let s = cfg.seg(20);
    let l = (b - a).len();
    let (h, t) = (17.0, cfg.pick(0.45, 0.6));
    let line = cfg.r_haft(0.45);
    let flat = |poly: &[[f64; 2]], x: f64| xz_prism(poly, -t, t).translate(x, 0.0, h);
    // long johns with a flap, shirt with sleeves, sock; they hang down to the floor, so they print as they stand
    let johns = [[-2.8, 0.3], [-2.8, -9.0], [-3.2, -17.2], [-1.0, -17.2], [0.0, -7.8], [1.0, -17.2], [3.2, -17.2], [2.8, -9.0], [2.8, 0.3]];
    let shirt = [[-2.6, 0.3], [-2.6, -2.4], [-5.2, -8.2], [-3.6, -9.0], [-2.6, -6.6], [-3.0, -11.0], [3.0, -11.0], [2.6, -6.6], [3.6, -9.0], [5.2, -8.2], [2.6, -2.4], [2.6, 0.3]];
    let sock = [[-0.9, 0.3], [-0.9, -4.0], [-2.6, -5.0], [-2.6, -6.2], [0.4, -6.4], [0.9, -5.0], [0.9, 0.3]];
    let mut out = vec![
        cyl(0.0, 0.0, -0.3, 1.0, h + 2.2, s),
        cyl(l, 0.0, -0.3, 1.0, h + 2.2, s),
        chain(&[v(0.0, 0.0, h + 0.6), v(0.5 * l, 0.0, h), v(l, 0.0, h + 0.6)], &[line], 16),
        flat(&johns, 0.2 * l),
        flat(&shirt, 0.58 * l),
        flat(&sock, l - 1.9),
        // flap with two buttons
        prism(&[[-t - 0.4, -5.6], [0.0, -5.2], [0.0, -2.4], [-t - 0.4, -2.4]], -1.8, 1.8).translate(0.2 * l, 0.0, h),
    ];
    // pegs on the line
    let peg = cfg.pick(0.4, 0.5);
    out.extend([-2.2, 2.2].into_iter().flat_map(|q| [0.2 * l + q, 0.58 * l + q]).map(|x| bx(x - peg, x + peg, -0.9, 0.9, h - 1.0, h + 1.1)));
    out.push(ball(cfg, 0.0, 0.0, h + 2.4, 1.3, [1.0, 1.0, 1.0], 20));
    out.push(ball(cfg, l, 0.0, h + 2.4, 1.3, [1.0, 1.0, 1.0], 20));
    union(&out).rotate(0.0, 0.0, (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees()).translate(a[0], a[1], a[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The crab sits on the wall with its claw at the chain, its lowest legs in the surf.
    #[test]
    fn crab_reaches_the_chain() {
        let cfg = Cfg::default();
        let crab = sculpted(&cfg, &snipper(&cfg));
        assert_eq!(crab.decompose().len(), 1);
        let chain = iron_chain(&cfg, &[v(0.0, 1.5 - R, MOUTH - 1.2), v(0.0, 1.5 - R, 1.6)], v(1.0, 0.0, 0.0));
        let wall = drum(&cfg, R, 0.0, 0.0, SEAT);
        let (all, snip, sunk) = (crab.volume(), (&crab ^ &chain).volume(), (&crab ^ &wall).volume());
        let [_, y0, z0, ..] = crate::kits::village::bounds(&crab);
        assert!(snip > 0.0 && snip < 1.5, "{snip} mm3 of the chain");
        assert!(sunk < 0.15 * all, "{sunk} of {all} mm3 in the wall");
        assert!(y0 > -R && z0 > 0.5, "y from {y0}, z from {z0}");
    }

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
