//! Wagon Ferry (#1526), 3x2. A scow with room for a 50 mm base lies in its berth before a corduroy landing and crosses the river
//! on a cable. Its deck is clear between two railings, 50.5 mm apart; hinged ramps slope down at both ends, below the level of
//! the deck, so that a base may reach over them. On the bank beside it stands the winch house of squared logs with its capstan,
//! under a roof that lifts off. The cable comes out through the door, takes three turns round a braced post on the bank and dips
//! into the river. A frog keeps watch on a rock in the current. Pieces: ground, ferry and roof.
use crate::geom::v;
use crate::kits::coast::{egg, gull, sack};
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, coil, frog};
use crate::kits::underdark::{filled, stool};
use crate::kits::village::{T, arange, bx, cyl, cyl_x, cyl_y, diff, hull, on_face, prism, rod, sphere, torus, union};
use crate::kits::village_props::walks_rope;
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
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
    filled(vec![("ground", ground), ("ferry", ferry(cfg)), ("roof", roof.translate(HX, HY, 0.0))])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
