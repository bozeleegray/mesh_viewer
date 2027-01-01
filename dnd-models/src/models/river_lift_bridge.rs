//! Lift Bridge (#1527), 1x4. The river runs along X as on every plate of the set, and the bridge along Y across it, the booth in
//! front. In this file the bridge lies along X with the booth on the left; `build` turns it a quarter at the end. Two abutments of stone-filled cribs at the height of the wharf leave a gap of 33 mm. The span between them is a
//! separate piece that sits on four pins, either on the ledges of the abutments or, raised, on the cross beams of the two frames,
//! 30.5 mm above the deck: lift it out, push it in from the side, set it down. Over each frame lies a pair of balance beams with
//! a chest of stones at the end toward the land. The bridge-keeper's booth stands on four posts astride that end, with a
//! ladder, a windlass and a bunk; it is low by design. A troll looks out from under the far ledge. The ends take the clips of
//! the wharf. Pieces: bridge, span and roof.
use crate::geom::v;
use crate::kits::capital::bed;
use crate::kits::coast::{egg, gull};
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::underdark::{filled, stool};
use crate::kits::village::{Axis, G, Opening, T, bx, cone, cyl_y, diff, hull, ring, rod, union};
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// End of the timber, front of an abutment, front of its ledge, end of the span.
const X1: f64 = 2.0 * G - 0.15;
const PIER: f64 = 19.9;
const LEDGE: f64 = 16.6;
/// Underside of its lowest baulk.
const FOOT: f64 = 1.8;
const SPAN: f64 = 18.9;
/// Half widths: crib, planks; middle of the railings and of the posts of the frames.
const CRIB: f64 = 11.7;
const DECK_Y: f64 = 12.0;
const RAIL: f64 = 11.4;
const POST: f64 = 11.25;
/// Half thickness of a post across the way: 20.2 mm stay clear.
const PT: f64 = 1.15;
const RAIL_H: f64 = 8.5;
/// Underside of the span on the ledges and on the cross beams, and the pins that hold it.
const LOW: f64 = DECK - 3.0;
const HIGH: f64 = DECK + 32.5;
const PIN: [f64; 2] = [17.75, 6.0];
/// Foot of the balance beams.
const BEAM: f64 = 63.6;
/// Booth: middle, length, width, floor and height of its walls.
const CX: f64 = -40.5;
const CL: f64 = 18.0;
const CW: f64 = 23.0;
const FLOOR: f64 = 49.0;
const CH: f64 = 14.0;

fn pins(cfg: &Cfg, z: f64) -> Vec<Manifold> {
    [-1.0, 1.0].map(|s| cone(PIN[0], s * PIN[1], z - 0.2, 1.1, 0.9, 1.4, cfg.seg(20))).to_vec()
}

/// The abutment on the right: crib, planks and the ledge for the span, which is solid to the bed of the river.
fn abutment(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let joints: Vec<Manifold> = (1..5)
        .map(|k| FOOT + k as f64 * LOG)
        .map(|z| &bx(LEDGE - 1.0, PIER, -10.0, 10.0, z - 0.19, z + 0.19) - &bx(LEDGE + 0.35, 30.0, -8.45, 8.45, 0.0, 30.0))
        .collect();
    let mut parts = vec![
        crib(cfg, [PIER, X1, -CRIB, CRIB], [true, false, true, true], rng),
        planks(cfg, PIER - 0.5, X1, -DECK_Y, DECK_Y, [true, true], rng),
        diff(&bx(LEDGE, PIER + 1.5, -8.8, 8.8, 0.5, LOW), &joints),
    ];
    parts.extend(pins(cfg, LOW));
    union(&parts)
}

/// The frame on the right with its pair of balance beams, which reach `arm` mm toward the land.
fn frame(cfg: &Cfg, arm: f64) -> Manifold {
    let (a, b, x) = (19.6, 22.4, 21.0);
    let mut parts = vec![
        // cross beam that carries the raised span, and the head of the frame
        bx(LEDGE + 0.3, b, -POST - PT, POST + PT, HIGH - 2.0, HIGH),
        bx(a, b, -POST - PT, POST + PT, BEAM - 2.4, BEAM + 0.1),
    ];
    parts.extend(pins(cfg, HIGH));
    let end = x + arm;
    for s in [-1.0, 1.0] {
        let (y0, y1) = (s * POST - PT, s * POST + PT);
        parts.push(bx(a, b, y0, y1, DECK - 1.0, BEAM));
        // bracket under the cross beam, and knees across the way
        parts.push(hull(&[bx(a, b, y0, y1, HIGH - 7.0, HIGH - 6.5), bx(LEDGE + 0.3, b, y0, y1, HIGH - 2.1, HIGH - 1.9)]));
        for z in [HIGH - 2.0, BEAM - 2.4] {
            let q = |y: f64, z: f64| bx(x - 0.8, x + 0.8, s * y - 0.5, s * y + 0.5, z, z + 0.2);
            parts.push(hull(&[q(POST - 0.8, z - 4.2), q(POST - 0.8, z), q(POST - 4.8, z)]));
        }
        // beam, tapered toward the span, held down by a strap over its pivot
        let y = s * 10.6;
        parts.push(hull(&[
            bx(x - 1.0, end, y - 0.95, y + 0.95, BEAM, BEAM + 2.6),
            bx(8.0, 9.0, y - 0.85, y + 0.85, BEAM + 0.4, BEAM + 2.2),
        ]));
        parts.push(bx(x - 0.9, x + 0.9, y - 1.3, y + 1.3, BEAM - 1.6, BEAM + 3.0));
        // eye for the tackle of the span
        parts.push(bx(8.1, 9.5, y - 0.8, y + 0.8, BEAM - 0.4, BEAM + 1.0));
        parts.push(ring(0.85, cfg.pick(0.4, 0.5), Axis::Y).translate(8.8, y, BEAM - 0.2));
    }
    // rod between the tips
    parts.push(cyl_y(9.6, BEAM + 1.4, cfg.pick(0.7, 0.8), -10.6, 10.6, cfg.seg(16)));
    // chest of stones, slung under the ends of the beams with two iron straps
    let (c0, c1, z0, z1) = (end - 4.2, end, BEAM - 2.6, BEAM + 0.2);
    parts.push(bx(c0, c1, -11.5, 11.5, z0, z1));
    for y in [-6.2, 0.0, 6.2] {
        parts.push(bx(c0 - 0.35, c1 + 0.35, y - 0.7, y + 0.7, z0 - 0.3, z1));
    }
    for (k, y) in [-7.6, -4.6, -1.4, 1.8, 4.9, 7.8].into_iter().enumerate() {
        let r = [1.9, 1.7, 2.0, 1.8, 1.9, 1.6][k];
        parts.push(egg(cfg, v((c0 + c1) / 2.0 + [0.1, -0.2, 0.2][k % 3], y, z1), v(1.8, r, 1.5)));
    }
    union(&parts)
}

/// The troll in the shadow of the ledge: head, ears, nose and the fingers of both hands on a baulk.
fn troll(cfg: &Cfg) -> Manifold {
    let (x, y, z) = (16.4, -2.0, 4.2);
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(x + c[0], y + c[1], z + c[2]), v(r[0], r[1], r[2]));
    let mut parts = vec![
        e([0.0, 0.0, 0.0], [2.3, 2.7, 2.6]),
        // heavy brow, drooping nose, lower lip
        e([-1.5, 0.0, 0.95], [0.9, 1.9, 0.6]),
        hull(&[e([-1.9, 0.0, 0.4], [0.6, 0.5, 0.5]), e([-2.5, 0.0, -0.7], [0.7, 0.75, 0.7])]),
        e([-1.7, 0.0, -1.5], [0.7, 1.4, 0.5]),
    ];
    for s in [-1.0, 1.0] {
        parts.push(hull(&[e([0.0, 2.3 * s, 0.3], [0.6, 0.7, 0.9]), e([0.2, 4.1 * s, 1.2], [0.5, 0.5, 0.5])]));
        parts.push(e([-1.95, 0.95 * s, 0.2], [cfg.pick(0.4, 0.55), 0.5, 0.45]));
        // a hand
        for k in 0..3 {
            let u = 6.1 * s + 1.05 * (k as f64 - 1.0);
            parts.push(hull(&[e([0.2, u, 5.0], [0.55, 0.55, 0.55]), e([0.0, u, 3.4], [0.6, 0.55, 0.55])]));
        }
        parts.push(e([0.3, 6.1 * s, 3.2], [0.8, 1.6, 0.9]));
    }
    union(&parts)
}

/// Ladder from the deck to the landing of the booth.
fn way_up(cfg: &Cfg) -> Manifold {
    ladder(cfg, [-28.2, 11.5, DECK - 0.3], [-28.2, 11.6, FLOOR + 5.0], 3.8, 11, 0.65, 0.55, 1.0)
}

/// Railings from the frames to both ends. Behind, on the left, it stops at the post of the booth: the ladder stands in its line.
fn rails(cfg: &Cfg) -> Vec<Manifold> {
    let rail = |x0: f64, x1: f64, y: f64| railing(cfg, [x0, y], [x1, y], DECK, RAIL_H);
    let (end, frame, post) = (X1 - 1.2, 23.4, CX + CL / 2.0 - 1.9);
    vec![rail(frame, end, -RAIL), rail(frame, end, RAIL), rail(-end, -frame, -RAIL), rail(-end, post, RAIL)]
}

/// The booth on its posts, with the ladder and what stands inside.
fn booth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, half) = (CX - CL / 2.0, CX + CL / 2.0, CW / 2.0);
    let pane = |u: f64| window(u, 5.0, 5.0, 5.0, false);
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![pane(0.0)]),
        ("back", vec![pane(0.0)]),
        ("left", vec![pane(-5.0), pane(5.0)]),
        ("right", vec![pane(-5.0), doorway(6.4, 0.3, 6.4, 11.2, "")]),
    ];
    let seams: Vec<Manifold> = [-6.0, -3.0, 0.0, 3.0, 6.0].map(|x| bx(CX + x - 0.17, CX + x + 0.17, -half + T, half - T, FLOOR - 0.35, FLOOR + 1.0)).to_vec();
    let z = FLOOR - 0.1;
    let mut parts = vec![
        diff(&bx(x0, x1, -half, half, FLOOR - 2.4, FLOOR), &seams),
        walls(cfg, CL, CW, CH, &faces, "plank", rng, 0.0, 0.0, T, -1.0).translate(CX, 0.0, FLOOR - 0.1),
        bed(-47.0, -42.2, -8.9, 1.6, FLOOR),
        stool(cfg, -44.6, 6.2, FLOOR, 3.4, 1.4),
        rat(cfg, -39.6, 3.6, FLOOR, 250.0, 0.85),
        // landing before the door, on a bracket from the post; the ladder comes up beside it
        bx(x1 - 0.2, -26.0, 3.2, 11.0, FLOOR - 2.0, FLOOR + 0.1),
        way_up(cfg),
        hull(&[bx(-32.6, -31.6, 9.9, 11.0, FLOOR - 7.6, FLOOR - 7.0), bx(-32.6, -26.6, 9.9, 11.0, FLOOR - 2.1, FLOOR - 1.9)]),
        // windlass: two cheeks, drum with rope, crank
        cyl_y(-37.4, z + 3.6, 1.5, -8.0, -2.6, cfg.seg(24)),
        cyl_y(-37.4, z + 3.6, cfg.pick(0.65, 0.75), -3.0, -0.6, 16),
        bx(-38.0, -36.8, -1.6, -0.5, z + 3.0, z + 6.4),
        cyl_y(-37.4, z + 5.9, cfg.pick(0.6, 0.7), -1.2, 0.9, 16),
    ];
    for y in [-8.2, -2.6] {
        parts.push(hull(&[bx(-39.4, -35.4, y - 0.6, y + 0.6, z, z + 1.0), bx(-38.2, -36.6, y - 0.6, y + 0.6, z + 5.0, z + 5.4)]));
    }
    for y in [-6.6, -5.4, -4.2] {
        parts.push(ring(1.5, cfg.pick(0.45, 0.6), Axis::Y).translate(-37.4, y, z + 3.6));
    }
    for s in [-1.0, 1.0] {
        for (x, inward) in [(x0 + 1.2, 1.0), (x1 - 1.2, -1.0)] {
            let y = s * POST;
            parts.push(bx(x - 1.2, x + 1.2, y - PT, y + PT, DECK - 1.0, FLOOR - 1.0));
            // knees along the way
            let q = |d: f64, z: f64| bx(x + inward * d - 0.5, x + inward * d + 0.5, y - 0.8, y + 0.8, z, z + 0.2);
            parts.push(hull(&[q(0.6, FLOOR - 8.0), q(0.6, FLOOR - 2.4), q(6.0, FLOOR - 2.4)]));
        }
        // ties to the frame
        parts.push(bx(x1 - 1.0, -21.0, s * POST - 0.9, s * POST + 0.9, HIGH - 2.0, HIGH - 0.1));
    }
    union(&parts)
}

fn span(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sockets: Vec<Manifold> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|a| [-1.0, 1.0].map(|b| cone(a * PIN[0], b * PIN[1], LOW - 1.0, 1.45, 1.35, 2.5, cfg.seg(20))))
        .collect();
    let mut parts = vec![
        bx(-SPAN, SPAN, -DECK_Y + 0.4, DECK_Y - 0.4, LOW + 0.01, DECK - 1.4),
        planks(cfg, -SPAN, SPAN, -DECK_Y, DECK_Y, [true, true], rng),
    ];
    for s in [-1.0, 1.0] {
        parts.push(railing(cfg, [-SPAN + 1.0, s * RAIL], [SPAN - 1.0, s * RAIL], DECK, RAIL_H));
    }
    diff(&union(&parts), &sockets)
}

/// From the frame of this file to the plate, whose river runs along X: the left end comes to the front.
fn across(m: &Manifold) -> Manifold {
    m.rotate(0.0, 0.0, 90.0)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1527);
    let rng = &mut rng;
    let mirrored = |m: &Manifold| m.mirror([1.0, 0.0, 0.0]);
    let timber = union(&[abutment(cfg, rng), mirrored(&abutment(cfg, rng))]);
    let [depth, bar, r, reach] = JOINT;
    let sockets = [[2.0 * G, MID, 0.0], [-2.0 * G, MID, 180.0]].map(|e| dogbone_socket(cfg, e, DECK, depth, bar, r, reach));
    let mut parts = vec![
        diff(&timber, &sockets),
        frame(cfg, 13.0),
        mirrored(&frame(cfg, 8.4)),
        booth(cfg, rng),
        troll(cfg),
        // the sign of the crossing over the way, on two studs, toward the land on the right
        trade_sign(cfg, 13.0, 7.0, Emblem::Boat).rotate(0.0, 0.0, 90.0).translate(22.3, 0.0, HIGH - 1.9),
        gull(cfg).rotate(0.0, 0.0, 20.0).translate(27.0, 10.6, BEAM + 3.2),
    ];
    for s in [-1.0, 1.0] {
        parts.push(bx(20.6, 22.4, s * 5.0 - 0.8, s * 5.0 + 0.8, HIGH - 0.2, HIGH + 5.0));
        // stays on the right
        parts.push(rod(v(21.6, s * POST, 40.0), v(31.5, s * POST, DECK - 0.4), 0.9, cfg.seg(16)));
    }
    let (roof, _) = gable_roof(cfg, CL, CW, FLOOR - 0.1 + CH, rng, 45.0, "shingle", 1.1, 0.9, T, "plank", None, None, 2.6, Some(3.6));
    parts.extend(rails(cfg));
    let bridge = &across(&union(&parts)) + &water(cfg, 1.0, 4.0, &[], 1527);
    filled(vec![("bridge", bridge), ("span", across(&span(cfg, rng))), ("roof", across(&roof.translate(CX, 0.0, 0.0)))])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No railing runs through the ladder; 1.5 mm to either side stay free.
    #[test]
    fn ladder_is_free() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (rails, up) = (union(&rails(cfg)), way_up(cfg));
            for d in [-1.5, 0.0, 1.5] {
                assert!((&rails ^ &up.translate(d, 0.0, 0.0)).is_empty(), "{d}, fdm {fdm}");
            }
        }
    }

    /// On the plate the bridge runs along Y over its whole length of four squares; the river runs along X.
    #[test]
    fn bridge_lies_across_the_river() {
        let cfg = &Cfg { draft: true, ..Cfg::default() };
        let b = crate::kits::village::bounds(&across(&abutment(cfg, &mut Rng::new(1))));
        assert!(b[0] > -G / 2.0 && b[3] < G / 2.0 && b[1] > 0.0 && b[4] > X1 - 0.1 && b[4] < 2.0 * G, "{b:.2?}");
    }

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
