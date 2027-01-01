//! Wagon Ferry (#1526), 3x2. A scow with room for a 50 mm base lies in its berth before a corduroy landing and crosses the river
//! on a cable. Its deck is clear between two railings, 50.5 mm apart; hinged ramps slope down at both ends, below the level of
//! the deck, so that a base may reach over them. On the bank beside it stands the winch house of squared logs with its capstan,
//! under a roof that lifts off. The cable comes out through the door, takes three turns round a braced post on the bank and dips
//! into the river. A frog keeps watch on a rock in the current. Pieces: ground, ferry, roof and passengers.
//!
//! Detail pass (#2838): the riddle of the wolf, the goat and the cabbage. The ferryman sits on a crate, chin on his fist, chalk in
//! hand, and works out who may be left alone with whom; his slate leans against the crate. Behind his back the wolf and the goat
//! eat the cabbage together. They stand on a cargo platform at the far end of the deck, a piece of its own: a 25 mm base fits
//! before it, a 50 mm base once it is taken off.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::city::{brows, hold, leg, reach, sole};
use crate::kits::coast::{egg, gull, sack};
use crate::kits::folk::{Local, Mouth, face, hoop, sleeved};
use crate::kits::goat::{Goat, goat};
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, coil, frog};
use crate::kits::underdark::{filled, stool};
use crate::kits::village::{T, arange, bx, chain, cyl, cyl_x, cyl_y, diff, field, hull, on_face, prism, rod, solid, sphere, torus, union};
use crate::kits::village_props::{cabbage, leaf, walks_rope};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::sdf::{Cone, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Ferry: middle in x, half width of its hull, half length of its deck, ends of the ramps, bottom and deck.
const FX: f64 = -10.25;
const HALF: f64 = 27.2;
const FY: f64 = 21.0;
const TIP: f64 = 25.1;
const KEEL: f64 = WATER - 0.14;
const DK: f64 = 8.0;
/// Middle of the railings, from the middle of the ferry.
const RAIL: f64 = 26.3;
/// Level of the bank, and its edge toward the berth.
const LAND: f64 = 7.0;
const EDGE: f64 = 18.4;
/// Winch house: middle, size, foot and height of its walls, level of the floor.
const HX: f64 = 27.55;
const HY: f64 = 12.4;
const W: f64 = 18.0;
const D: f64 = 22.0;
const H: f64 = 35.0;
const Z0: f64 = LAND + 0.1;
const FLOOR: f64 = LAND + 0.6;
/// The cable post, and the height at which the cable runs from the capstan to it.
const PX: f64 = 23.2;
const PY: f64 = -4.6;
const CABLE: f64 = FLOOR + 3.6;
/// Middle of the cargo platform in y, half its length and width, its top over the deck.
const CARGO: f64 = 13.2;
const LONG: f64 = 19.2;
const WIDE: f64 = 6.4;
const TOP: f64 = 1.3;
/// The crate the ferryman sits on: middle in x and height over the platform.
const CRATE: f64 = -10.3;
const SEAT: f64 = 4.4;
/// The cabbage on the platform, in x.
const CABBAGE: f64 = 5.5;
/// The middle of the goat, in x.
const GOAT: f64 = CABBAGE + 8.2;

/// The scow, at its place in the berth.
fn ferry(cfg: &Cfg) -> Manifold {
    let hull_ = |x: f64| prism(&[[-FY, 4.42], [-15.0, KEEL], [15.0, KEEL], [FY, 4.42], [FY, DK], [-FY, DK]], -x, x);
    let core = hull_(HALF - 0.35);
    // joints of the side planks, and of the deck planks, which lie across the way of the wagons
    let mut cuts: Vec<Manifold> = [4.2, 6.1].map(|z| &bx(-30.0, 30.0, -30.0, 30.0, z - 0.19, z + 0.19) - &core).to_vec();
    cuts.extend(arange(-FY + 3.5, FY - 1.0, 3.5).into_iter().map(|y| bx(-RAIL + 1.2, RAIL - 1.2, y - 0.17, y + 0.17, DK - 0.35, DK + 1.0)));
    let mut parts = vec![diff(&hull_(HALF), &cuts)];
    for s in [-1.0, 1.0] {
        // ramp: boards on a wedge that carries on the rake of the hull; the hinge lies level with the deck
        let ramp = prism(&[[s * (FY - 0.3), DK - 0.1], [s * TIP, 7.0], [s * TIP, 5.9], [s * (FY - 0.3), 4.31]], -RAIL + 1.2, RAIL - 1.2);
        let boards: Vec<Manifold> = arange(-RAIL + 5.4, RAIL - 2.0, 4.2)
            .into_iter()
            .map(|x| hull(&[bx(x - 0.17, x + 0.17, s * (FY + 1.2) - 0.05, s * (FY + 1.2) + 0.05, 7.3, 9.0), bx(x - 0.17, x + 0.17, s * 26.0 - 0.05, s * 26.0 + 0.05, 6.4, 9.0)]))
            .collect();
        parts.push(diff(&ramp, &boards));
        let r = 0.8;
        let gaps: Vec<Manifold> = arange(-20.0, 21.0, 8.0).into_iter().map(|x| bx(x - 0.25, x + 0.25, s * FY - 1.2, s * FY + 1.2, DK - 0.35, DK + 1.0)).collect();
        parts.push(diff(&cyl_x(s * FY, DK - r, r, -RAIL + 1.2, RAIL - 1.2, cfg.seg(20)), &gaps));
        // railings along both sides, on the edge of the hull
        parts.push(railing(cfg, [s * RAIL, -FY + 1.2], [s * RAIL, FY - 1.2], DK, 9.0));
    }
    // two rollers on the rail toward the winch lead the cable
    let (x, y, top) = (RAIL, 12.0, DK + 13.2);
    let mut line = vec![v(x, -FY + 0.9, DK + 0.6)];
    for s in [-1.0, 1.0] {
        parts.push(bx(x - 0.9, x + 0.9, s * y - 0.9, s * y + 0.9, DK + 8.6, top));
        parts.push(cyl_x(s * y, top, 1.9, x - 0.95, x + 0.95, cfg.seg(28)));
        parts.push(cyl(x, s * (FY - 0.9), DK - 0.5, 0.85, 1.7, cfg.seg(16)));
        line.push(v(x, s * y, top + 1.9));
    }
    line.push(v(x, FY - 0.9, DK + 0.6));
    parts.push(crate::kits::village::rope(&line, cfg.pick(0.5, 0.6)));
    union(&parts).translate(FX, 0.0, 0.0)
}

/// What the ferry lands on: a sill of planks with two rows of logs, lower than the ramp above it.
fn landing(cfg: &Cfg) -> Manifold {
    let mut parts = vec![bx(-34.0, 13.6, 21.6, 25.15, 0.5, 3.1)];
    parts.extend([22.6, 24.25].map(|y| cyl_x(y, 3.0, 0.85, -34.6, 14.2, cfg.seg(20))));
    // logs that hold the bank beside the berth
    parts.extend([1.9, 3.8, 5.7].map(|z| cyl_y(EDGE + 0.1, z, 1.0, -4.0, 25.15, cfg.seg(24))));
    union(&parts)
}

/// Oar hanging upright on a wall whose face is y = 0, its blade up, from z = 0 to 24.
fn oar(cfg: &Cfg) -> Manifold {
    let (r, y) = (cfg.pick(0.65, 0.75), -0.5);
    let blade = [bx(-0.7, 0.7, y - 0.5, 0.1, 15.0, 15.2), bx(-1.5, 1.5, y - 0.5, 0.1, 18.0, 24.0)];
    let hooks = [2.6, 13.4].map(|z| bx(-1.2, 1.2, y - 0.9, 0.1, z, z + 1.1));
    union(&[cyl(0.0, y, 0.0, r, 16.0, cfg.seg(16)), hull(&blade), union(&hooks)])
}

fn winch_house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pane = |u: f64| window(u, 16.0, 6.0, 7.0, false);
    let faces = [
        ("front", vec![doorway(0.0, 0.5, 10.0, 30.5, "")]),
        ("back", vec![pane(0.0)]),
        ("left", vec![pane(0.0)]),
        ("right", vec![pane(0.0)]),
    ];
    let (hx, hy) = (W / 2.0 + 0.5, D / 2.0 + 0.5);
    let seams: Vec<Manifold> = arange(-hy + 3.0, hy - 1.0, 2.9).into_iter().map(|y| bx(-hx + 0.6, hx - 0.6, y - 0.17, y + 0.17, 0.3, 2.0)).collect();
    union(&[
        // the sill the house stands on, and its floor
        bx(-hx, hx, -hy, hy, 0.5 - LAND, 0.35),
        diff(&bx(-hx + 0.4, hx - 0.4, -hy + 0.4, hy - 0.4, 0.0, FLOOR - LAND), &seams),
        log_walls(cfg, W, D, H, None, &faces, rng).translate(0.0, 0.0, Z0 - LAND),
        on_face(&trade_sign(cfg, 13.0, 7.0, Emblem::Boat).translate(0.0, 0.05, 26.4), "left", W, D),
        // a pair of oars hangs beside the window toward the land
        on_face(&oar(cfg).translate(-7.2, 0.0, 6.0), "right", W, D),
        on_face(&oar(cfg).translate(7.2, 0.0, 6.0), "right", W, D),
    ])
    .translate(HX, HY, LAND)
}

/// The capstan with the cable, the post on the bank and the end that goes down into the river.
fn cable(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let round = 2.0;
    let mut parts = vec![
        capstan(cfg, 5.8).translate(HX, HY, FLOOR - 0.05),
        // the cable leaves the drum and passes the post on the same side
        rod(v(HX - 2.35, HY, CABLE), v(PX + round, PY, CABLE), r, 12),
        cyl(PX, PY, 0.6, 1.7, LAND + 12.0, cfg.seg(28)),
        cyl(PX, PY, LAND + 11.0, 2.2, 1.0, cfg.seg(28)),
        sphere(1.7, cfg.seg(28)).scale(1.0, 1.0, 0.6).translate(PX, PY, LAND + 12.6),
        // brace against the pull
        rod(v(PX, PY - 0.6, LAND + 9.0), v(PX, PY - 5.6, 2.4), 0.9, cfg.seg(16)),
        walks_rope(cfg, [PX - round, PY, CABLE], [19.4, -23.4, WATER - 0.4], 0.8, r, 2.5),
    ];
    parts.extend([-0.95, 0.0, 0.95].map(|e| torus(round - 0.2, r, 12, 32).translate(PX, PY, CABLE + e)));
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1526);
    let rng = &mut rng;
    let rock = [31.0, -17.6, 2.4];
    // the ferry lies on smooth water, a hair under the level of the river
    let berth = bx(-40.0, EDGE - 1.0, -FY - 1.0, FY - 1.0, WATER - 0.15, WATER + 5.0);
    let z = LAND - 0.4;
    let ground = union(&[
        &water(cfg, 3.0, 2.0, &[rock], 1526) - &berth,
        bank(cfg, [EDGE, 37.9, -11.0, 25.2], LAND, 8.0, 1526),
        landing(cfg),
        winch_house(cfg, rng),
        cable(cfg),
        // in the house: a stool in the corner, a coil of spare cable, grease for the winch
        stool(cfg, HX + 4.7, HY - 6.6, FLOOR, 3.2, 1.4),
        coil(cfg, HX - 4.0, HY + 6.2, FLOOR - 0.1, 2.2, 3),
        barrel(cfg, HX + 4.4, HY + 6.4, FLOOR - 0.1, 1.9, 4.6),
        rat(cfg, HX + 0.6, HY + 7.2, FLOOR, 200.0, 0.85),
        // on the bank
        barrel(cfg, 35.0, -1.8, z, 2.2, 5.2),
        sack(cfg, 34.6, -5.0, LAND - 1.1, 80.0, 4.8, 3.2, 2.4),
        coil(cfg, 29.4, -2.6, LAND - 0.3, 2.4, 2),
        gull(cfg).rotate(0.0, 0.0, 60.0).translate(PX, PY, LAND + 13.9),
        egg(cfg, v(rock[0], rock[1], WATER), v(3.0, 2.4, 1.9)),
        egg(cfg, v(rock[0] + 2.6, rock[1] + 1.4, WATER - 0.2), v(1.7, 1.4, 1.3)),
        frog(cfg, rock[0], rock[1], WATER + 1.6, 20.0, 0.9),
    ]);
    let (roof, _) = gable_roof(cfg, W, D, Z0 + H, rng, 45.0, "shingle", 1.6, 1.2, T, "plank", None, None, 2.8, Some(3.6));
    filled(vec![("ground", ground), ("ferry", ferry(cfg)), ("roof", roof.translate(HX, HY, 0.0)), ("passengers", passengers(cfg))])
}

// ---------------------------------------------------------------- the riddle

/// The platform with everything on it, at its place on the deck.
fn passengers(cfg: &Cfg) -> Manifold {
    let man = sculpted(cfg, &ferryman(cfg));
    union(&[platform(cfg), crate_and_slate(cfg), man, sculpted(cfg, &wolf(cfg)), nanny(cfg), supper(cfg)]).translate(FX, CARGO, DK)
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(field(cfg, ops, 0.11, 0.6))
}

/// Planks across two runners, closed underneath, with a batten at each end.
fn platform(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.17, 0.25);
    let seams: Vec<Manifold> = arange(-LONG + 3.2, LONG - 1.0, 3.2).into_iter().map(|x| bx(x - g, x + g, -10.0, 10.0, TOP - 0.4, TOP + 1.0)).collect();
    let mut parts = vec![diff(&bx(-LONG, LONG, -WIDE, WIDE, 0.0, TOP), &seams)];
    for s in [-1.0, 1.0] {
        for y in [-4.6, 4.6] {
            // nail heads
            parts.push(sphere(cfg.pick(0.4, 0.55), 12).scale(1.0, 1.0, 0.6).translate(s * (LONG - 1.2), y, TOP));
        }
    }
    union(&parts)
}

/// The crate, and the slate that leans against its front: the river on the left, on the right as far as he has got.
fn crate_and_slate(cfg: &Cfg) -> Manifold {
    let (hx, hy, top) = (2.8, 2.7, TOP + SEAT);
    let g = cfg.pick(0.17, 0.25);
    let mut cuts = Vec::new();
    for z in [TOP + 1.5, TOP + 2.95] {
        let ring = &bx(-9.0, 9.0, -9.0, 9.0, z - g, z + g) - &bx(-hx + 0.35, hx - 0.35, -hy + 0.35, hy - 0.35, 0.0, 20.0);
        cuts.push(ring);
    }
    let mut parts = vec![diff(&bx(-hx, hx, -hy, hy, TOP - 0.2, top), &cuts)];
    for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (x, y) = (sx * (hx - 0.4), sy * (hy - 0.4));
        parts.push(bx(x - 0.6, x + 0.6, y - 0.6, y + 0.6, TOP - 0.2, top - 0.3));
    }

    // slate: x across, z up its face, which is y = 0; the back is let into the crate
    let (w, h) = (3.1, 5.0);
    let r = cfg.pick(0.2, 0.28);
    let face = &bx(-w, w, 0.0, 1.0, 0.0, h) - &bx(-w + 0.6, w - 0.6, -1.0, 0.4, 0.6, h - 0.6);
    let river = |x: f64| -> Vec<V3> { linspace(0.9, h - 0.9, 7).enumerate().map(|(i, z)| v(x + if i % 2 == 0 { 0.2 } else { -0.2 }, 0.35, z)).collect() };
    let mark = [[0.35, 3.4], [0.6, 3.9], [1.15, 4.05], [1.65, 3.8], [1.7, 3.2], [1.25, 2.7], [1.1, 2.1]].map(|[x, z]| v(x, 0.35, z));
    let mut chalk = vec![chain(&mark, &[r], 10), sphere(1.4 * r, 12).translate(1.1, 0.35, 1.25)];
    chalk.extend(cfg.choose(vec![-1.9, -1.0], vec![-1.4]).into_iter().map(|x| chain(&river(x), &[r], 10)));
    parts.push(union(&[vec![face], chalk].concat()).rotate(-14.0, 0.0, 0.0).translate(0.0, -hy - 1.55, TOP - 0.15));
    union(&parts).translate(CRATE, 0.0, 0.0)
}

/// The ferryman's frame: he faces the end of the platform (-X), his left side to the front; z = 0 is the seat.
fn man_place() -> Local {
    Local(v(CRATE, 0.0, TOP + SEAT), rot(0.0, 0.0, -90.0), 1.0)
}

/// The ferryman, bent over his riddle: left elbow on his knee, chin on the fist; the chalk in his right hand.
fn ferryman(cfg: &Cfg) -> Vec<Op> {
    let k = man_place();
    let mut o = vec![
        // seat, trunk, shoulders, neck
        add(k.ell([0.0, 0.1, 1.2], [2.4, 2.1, 1.7]), 0.0),
        add(k.cone([0.0, 0.1, 1.6], [0.0, -1.4, 5.6], 2.15, 2.05), 0.5),
        add(k.ell([0.0, -1.9, 6.9], [2.9, 1.65, 1.4]), 0.6),
        add(k.cone([0.0, -2.3, 7.5], [0.0, -3.3, 9.6], 1.15, 1.05), 0.3),
        // skirt of the smock over the thighs, belt, neckerchief with its knot at the back
        add(k.ell([0.0, -1.5, 1.6], [2.5, 2.0, 1.3]), 0.4),
        add(hoop(k.p(0.0, -0.35, 2.9), k.dir(0.0, -0.35, 1.0), 2.2, cfg.pick(0.42, 0.52)), 0.08),
        add(hoop(k.p(0.0, -2.5, 8.1), k.dir(0.0, -0.42, 1.0), 1.3, cfg.pick(0.48, 0.55)), 0.1),
        add(k.cone([0.0, -1.0, 8.4], [0.3, -0.1, 7.1], 0.55, 0.5), 0.12),
        add(k.cone([0.0, -1.0, 8.4], [-0.7, -0.2, 7.4], 0.5, 0.5), 0.12),
    ];
    for s in [-1.0, 1.0] {
        let ankle = k.p(1.6 * s, -4.4, sole(0.9) - SEAT - 0.08);
        o.extend(leg(cfg, k.p(1.2 * s, -0.2, 1.3), ankle, k.dir(0.12 * s, -1.0, 0.0), k.dir(0.0, -1.0, 1.0), (4.6, 4.6), 0.9, true).0);
    }

    // left arm, the elbow on the thigh, the fist under the chin
    let (elbow, fist) = (k.p(1.8, -4.3, 2.9), k.p(0.5, -5.2, 7.75));
    o.extend(sleeved(cfg, k.p(2.5, -1.9, 6.8), elbow, elbow.lerp(fist, 0.8), 0.82));
    o.push(add(Cone(elbow.lerp(fist, 0.75), fist, 0.55, 0.7), 0.15));
    o.push(add(k.ell([0.45, -5.2, 7.8], [0.95, 0.75, 0.85]), 0.15));
    let r = cfg.pick(0.32, 0.5);
    for x in cfg.choose(vec![-0.35, 0.18, 0.71, 1.2], vec![-0.2, 0.9]) {
        o.push(add(k.cone([x, -5.8, 8.15], [x, -5.85, 7.35], r, r), 0.06));
    }
    // right hand on the other knee, round the chalk
    let (c, axis) = (k.p(-1.9, -5.0, 3.3), k.dir(0.25, -0.7, 1.0));
    let sh = k.p(-2.5, -1.9, 6.8);
    let rh = cfg.pick(0.45, 0.55);
    let (e, w, out) = reach(sh, c, axis, rh, (4.1, 3.7), k.dir(-1.0, 0.4, -0.3));
    o.extend(sleeved(cfg, sh, e, w, 0.82));
    o.extend(hold(cfg, w, c, axis, out, rh, 0.85, 1.0));
    o.push(add(Cone(c - axis * 1.0, c + axis * 2.0, rh, rh), 0.03));

    // head: he looks at nothing, one eyebrow up
    let h = Local(k.p(0.0, -3.7, 10.7), k.r * rot(8.0, 0.0, 0.0), 0.88);
    o.extend(face(cfg, &h, Mouth::Shut, (0.12, 0.16), (0.7, 0.42), 0.3));
    o.extend(brows(cfg, &h, [(0.62, 0.68), (0.8, 1.12)], 0.22));
    for s in [-1.0, 1.0] {
        // moustache and side whiskers
        o.push(add(h.tube(&[[0.12 * s, -2.2, -0.95], [0.7 * s, -2.1, -1.15], [1.25 * s, -1.65, -1.6]], &[0.3, 0.33, cfg.pick(0.2, 0.4)]), 0.06));
        o.push(add(h.cone([1.75 * s, -0.55, 0.3], [1.55 * s, -0.8, -1.2], 0.4, 0.4), 0.1));
    }
    // knitted cap with a rolled edge
    o.push(add(h.ell([0.0, 0.25, 1.1], [1.95, 2.1, 1.75]), 0.05));
    o.push(add(hoop(h.p(0.0, 0.2, 1.1), h.dir(0.0, 0.12, 1.0), 1.75, cfg.pick(0.42, 0.52)), 0.05));
    o.push(add(h.sphere([0.0, 0.5, 2.9], 0.6), 0.08));
    o
}

/// The wolf's frame: it faces the goat (+X), z = 0 is the platform.
fn wolf_place() -> Local {
    Local(v(-0.2, 0.0, TOP), rot(0.0, 0.0, 90.0), 1.0)
}

/// The wolf, down on its forelegs like a dog that wants to play, tail up, a paw on either side of the cabbage.
fn wolf(cfg: &Cfg) -> Vec<Op> {
    let k = wolf_place();
    let thin = cfg.pick(0.35, 0.52);
    let mut o = vec![
        add(k.cone([0.0, 3.5, 6.5], [0.0, -0.4, 4.1], 1.85, 2.0), 0.0),
        add(k.ell([0.0, 3.9, 6.5], [1.9, 2.0, 2.0]), 0.5),
        add(k.ell([0.0, -0.8, 4.1], [2.0, 1.9, 2.1]), 0.5),
        // neck and ruff
        add(k.cone([0.0, -0.9, 5.0], [0.0, -2.0, 7.0], 1.7, 1.3), 0.5),
        // the tail wags
        add(k.vine(&[[0.0, 5.4, 7.4], [0.2, 6.2, 9.2], [0.9, 5.9, 11.2], [1.7, 5.0, 12.9]], &[0.65, 1.0, 1.0, thin]), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // hind leg
        o.push(add(k.cone([1.2 * s, 4.0, 5.8], [1.6 * s, 2.9, 3.5], 1.45, 0.95), 0.5));
        o.push(add(k.cone([1.6 * s, 2.9, 3.5], [1.6 * s, 4.8, 2.1], 0.9, 0.6), 0.25));
        o.push(add(k.cone([1.6 * s, 4.8, 2.1], [1.6 * s, 4.1, 0.5], 0.6, 0.58), 0.15));
        o.push(add(k.ell([1.6 * s, 3.6, 0.35], [0.75, 1.05, 0.55]), 0.15));
        // foreleg, flat on the planks from the elbow on
        o.push(add(k.cone([1.4 * s, -0.6, 3.6], [2.0 * s, 0.5, 1.1], 1.1, 0.8), 0.4));
        o.push(add(k.cone([2.0 * s, 0.5, 1.0], [2.4 * s, -3.4, 0.55], 0.8, 0.62), 0.2));
        o.push(add(k.ell([2.4 * s, -4.1, 0.4], [0.78, 1.1, 0.6]), 0.15));
        if !cfg.fdm {
            for x in [-0.25, 0.25] {
                o.push(sub(k.cone([2.4 * s + x, -4.6, 0.75], [2.4 * s + x, -5.3, 0.4], 0.1, 0.1), 0.04));
            }
        }
    }
    // locks of fur: round the neck, along the back, on the breeches
    let lock = |o: &mut Vec<Op>, p: V3, q: V3, r: f64| o.push(add(Cone(p, q, r, thin), 0.12));
    let n = cfg.choose(11, 7);
    for i in 0..n {
        let (s, c) = (360.0 * i as f64 / n as f64).to_radians().sin_cos();
        // in the plane across the neck, which rises 61 degrees
        let p = k.p(1.35 * s, -1.2 + 1.35 * 0.88 * c, 5.6 + 1.35 * 0.48 * c);
        let q = p + (k.dir(s, 0.88 * c, 0.48 * c) * 0.75 + k.dir(0.0, 0.48, -0.88) * 1.25);
        lock(&mut o, p, q, 0.65);
    }
    for t in linspace(0.0, 1.0, cfg.choose(6, 4)) {
        for s in [-1.0, 1.0] {
            let p = k.p(0.55 * s, -0.1 + 3.9 * t, 5.75 + 2.35 * t);
            lock(&mut o, p, p + k.dir(0.45 * s, 1.0, 0.75) * 1.3, 0.6);
        }
    }
    for s in [-1.0, 1.0] {
        for (y, z) in [(5.0, 6.2), (4.6, 5.0)] {
            let p = k.p(1.1 * s, y, z);
            lock(&mut o, p, p + k.dir(0.3 * s, 0.8, -0.7) * 1.4, 0.65);
        }
    }

    // head: eyes shut, chewing
    let h = Local(k.p(0.0, -2.3, 7.4), k.r * rot(38.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.55, 1.6, 1.4]), 0.3),
        add(h.cone([0.0, -0.9, -0.15], [0.0, -3.1, -0.4], 0.98, 0.65), 0.3),
        add(h.cone([0.0, -0.7, -0.9], [0.0, -2.7, -1.3], 0.7, 0.5), 0.15),
        add(h.sphere([0.0, -3.65, -0.15], 0.42), 0.06),
        sub(h.vine(&[[-1.05, -1.3, -0.85], [-0.75, -2.7, -0.95], [0.0, -3.8, -0.95], [0.75, -2.7, -0.95], [1.05, -1.3, -0.85]], &[cfg.pick(0.13, 0.2)]), 0.04),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.ell_r([1.2 * s, 0.2, -0.5], [0.7, 1.1, 0.95], rot(0.0, 0.0, 15.0 * s)), 0.3));
        for (y, z) in [(0.9, -0.1), (0.8, -0.95)] {
            let p = h.p(1.35 * s, 0.4, z);
            lock(&mut o, p, h.p(2.0 * s, y + 0.5, z - 0.2), 0.5);
        }
        // ear
        o.push(add(h.cone([0.85 * s, 0.35, 0.9], [1.15 * s, 0.7, 2.75], 0.75, thin), 0.12));
        o.push(sub(h.cone([0.9 * s, -0.4, 1.35], [1.1 * s, 0.15, 2.2], 0.32, 0.12), 0.06));
        if !cfg.fdm {
            // shut eye under its brow
            o.push(sub(h.tube(&[[0.5 * s, -1.45, 0.35], [0.85 * s, -1.25, 0.6], [1.25 * s, -0.85, 0.35]], &[0.13]), 0.03));
        }
        o.push(add(h.ell([0.65 * s, -1.05, 0.85], [0.5, 0.4, 0.3]), 0.15));
    }
    o
}

/// The goat across from the wolf, head down to the cabbage.
fn nanny(cfg: &Cfg) -> Manifold {
    let g = Goat { fore: [-2.4, -3.0], neck: v(0.0, -4.8, 5.6), head: [48.0, 0.0] };
    goat(cfg, &g).rotate(0.0, 0.0, -90.0).translate(GOAT, 0.0, TOP - 0.15)
}

/// The cabbage between the two, and what they have dropped of it.
fn supper(cfg: &Cfg) -> Manifold {
    let rng = &mut Rng::new(2838);
    let th = cfg.pick(1.1, 1.6);
    let mut parts = vec![cabbage(cfg, CABBAGE, 0.0, TOP - 0.2, rng, 3.4)];
    // torn leaves lie flat, half sunk
    for (x, y, az) in [(4.6, -4.9, 20.0), (9.6, -4.3, 130.0), (9.0, 4.6, 250.0)] {
        parts.push(leaf(cfg, x, y, TOP + 0.05, az, 90.0, 2.4, 1.7, th));
    }
    union(&parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    /// Wolf and goat have the cabbage between them and keep off the ferryman; he sits on the crate, feet on the planks, fist under
    /// his chin; everything stays on the platform.
    #[test]
    fn the_riddle_solves_itself() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (man, wolf) = (sculpted(cfg, &ferryman(cfg)), sculpted(cfg, &wolf(cfg)));
            let (goat, food, seat, planks) = (nanny(cfg), supper(cfg), crate_and_slate(cfg), platform(cfg));
            for (name, m) in [("man", &man), ("wolf", &wolf), ("goat", &goat), ("crate", &seat), ("platform", &planks)] {
                assert!(whole(m), "{name} {:.2?}, fdm {fdm}", bounds(m));
                let b = bounds(m);
                assert!(b[0] > -LONG - 0.01 && b[3] < LONG + 0.6 && b[1] > -WIDE - 0.01 && b[4] < WIDE + 0.01, "{name} {b:.2?}, fdm {fdm}");
            }
            assert!(whole(&union(&[man.clone(), wolf.clone(), goat.clone(), food.clone(), seat.clone(), planks.clone()])), "scene, fdm {fdm}");

            let cut = |a: &Manifold, b: &Manifold| (a ^ b).volume();
            // the mouths, over the paws
            let above = bx(-30.0, 30.0, -9.0, 9.0, TOP + 2.0, 30.0);
            for (name, m) in [("wolf", &wolf), ("goat", &goat)] {
                let bite = cut(&(m ^ &above), &food);
                assert!(bite > 0.1, "{name} goes hungry, fdm {fdm}");
                assert!(cut(m, &man) == 0.0 && cut(m, &seat) == 0.0, "{name} at the ferryman, fdm {fdm}");
            }
            assert!(cut(&wolf, &goat) == 0.0, "nose to nose, fdm {fdm}");
            assert!(cut(&man, &seat) > 1.0, "seat, fdm {fdm}");

            // feet: each ferryman's boot, each paw and each hoof
            let mut feet = Vec::new();
            for s in [-1.0, 1.0] {
                feet.push((&man, man_place().p(1.7 * s, -5.4, -SEAT)));
                feet.push((&wolf, wolf_place().p(1.6 * s, 3.6, 0.0)));
                feet.push((&wolf, wolf_place().p(2.4 * s, -4.1, 0.0)));
                feet.push((&goat, v(GOAT + 2.8, 1.1 * s, TOP)));
                feet.push((&goat, v(GOAT - 2.7, 1.1 * s, TOP)));
            }
            for (m, p) in feet {
                assert!(cut(m, &(&planks ^ &sphere(1.4, 24).translate(p[0], p[1], p[2]))) > 0.01, "foot at {p:?}, fdm {fdm}");
            }
        }
    }

    /// The platform lies on the deck between the railings and leaves 25.4 mm of the deck free before it.
    #[test]
    fn the_platform_fits_the_deck() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (load, boat) = (passengers(cfg), ferry(cfg));
            assert!(whole(&load), "fdm {fdm}");
            assert!(crate::check::overlaps(&[("load", &load), ("boat", &boat)]).is_empty(), "fdm {fdm}");
            let b = bounds(&load);
            assert!((b[2] - DK).abs() < 1e-6 && b[4] < FY - 0.8 && b[1] > 1.2 - FY + 25.4, "{b:.2?}, fdm {fdm}");
        }
    }
}
