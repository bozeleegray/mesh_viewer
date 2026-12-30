//! Sea Wall Segments (#1542): a straight wall of 2x1 squares, an outer and an inner corner of one square each, laid out together on 2x2. The
//! walls share profile, wall-walk and joints with the Round Bastion, so that they close into a ring in any order. Two casemates
//! open to the yard behind the arrow slits of the straight wall; rungs lead up between them. On its sea side an octopus has taken a
//! guard's sword. The outer corner breaks the waves, with a gull on its merlon; a store of ballista stones is let into the inner one.
//! Pieces: straight, outer_corner, inner_corner, clip, clip_2.
use crate::geom::{linspace, v, V3};
use crate::kits::capital::xz_prism;
use crate::kits::coast::{egg, gull};
use crate::kits::isle::*;
use crate::kits::mountain::{barrel, flag_joints};
use crate::kits::swamp::water_plate;
use crate::kits::underdark::{filled, stool};
use crate::kits::village::{bx, cyl, diff, hull, prism, rod, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half lengths of the straight wall and of a corner. The outer edge of a wall lies on y = 0, its square reaches to y = `DEEP`.
const LONG: f64 = G - EDGE;
const HALF: f64 = 0.5 * G - EDGE;
/// Middle of a square, from the outer edge.
const MID: f64 = 0.5 * DEEP;
/// Casemates: how far to either side, half width, height of the head, front wall.
const ROOM: f64 = 12.7;
const RW: f64 = 6.0;
const RH: f64 = 30.5;
const RY: f64 = 9.2;
const SILL: f64 = 15.0;
/// Inner face of the wall that goes on from the inner corner to the front, from its left side.
const TURN: f64 = INNER - HALF;

/// Point and normal of the sea face in front.
fn front(u: f64, z: f64) -> (V3, V3) {
    (v(u, inset(z), z), sloped(v(0.0, -1.0, 0.0)))
}

/// The same for the sea face on the right of the outer corner, u along Y.
fn right(u: f64, z: f64) -> (V3, V3) {
    (v(HALF - inset(z), u, z), sloped(v(1.0, 0.0, 0.0)))
}

/// Opening with a head at 45 degrees, half width w and height h from the yard, from y0 to y1.
fn casemate(x: f64, w: f64, h: f64, y0: f64, y1: f64) -> Manifold {
    let top = YARD + h;
    xz_prism(&[[x - w, YARD], [x + w, YARD], [x + w, top - w], [x, top], [x - w, top - w]], y0, y1)
}

/// Joints of the inner face, for a wall that looks to +Y at y = `INNER`.
fn inner_joints(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng) -> Manifold {
    flat_joints(cfg, -x1, -x0, 10, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, INNER, 0.0)
}

/// Joints of the flags on the walk over [x0, x1, y0, y1], clear of the joints at the `ends` (x, y).
fn flags(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], ends: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    let keep: Vec<Manifold> = ends.iter().map(|&[x, y]| bx(x - 7.0, x + 7.0, y - 7.0, y + 7.0, 40.0, 60.0)).collect();
    let all = union(&flag_joints(cfg, x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, Z_WALK, rng, 5.5, &keep));
    &all ^ &bx(x0, x1, y0, y1, Z_WALK - 1.0, Z_WALK + 1.0)
}

/// Recesses between the corbels at the places xs.
fn corbels(xs: &[f64]) -> Manifold {
    union(&xs.iter().map(|x| corbel_recess().translate(*x, 0.5 * inset(CORBEL), corbel_middle())).collect::<Vec<_>>())
}

/// Rock in the water, or on the yard.
fn rock(cfg: &Cfg, stones: &[[f64; 6]], seed: u64) -> Manifold {
    sea_rock(cfg, &stones.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed)
}

fn straight(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let face = -inset(SILL + 5.0);
    let rooms = [-ROOM, ROOM];
    let shell = union(&[
        wall(-LONG, LONG),
        water_plate(cfg, 2.0, 1.0, rng, &[], None, &[]).translate(0.0, MID, 0.0),
        bx(-LONG, LONG, RY + 0.5, DEEP, 0.0, YARD),
        // dressed stones round the slits, 0.5 mm proud of the face
        &union(&rooms.map(|x| slit_frame(face, SILL).translate(x, 0.0, 0.0))) ^ &wall(-LONG, LONG).translate(0.0, -0.5, 0.0),
        // and round the mouths of the casemates
        union(&rooms.map(|x| casemate(x, RW + 1.5, RH + 1.5, INNER - 1.0, INNER + 0.7))),
    ]);
    let mut cuts = vec![
        flat_joints(cfg, -LONG, LONG, 9, inset, rng),
        &inner_joints(cfg, -LONG, LONG, rng) - &union(&rooms.map(|x| casemate(x, RW + 1.5, RH + 1.5, 20.0, 26.0))),
        pits(cfg, &front, [-LONG + 1.5, LONG - 1.5], [11.0, 38.0], cfg.choose(44, 18), rng),
        corbels(&linspace(-22.5, 22.5, 10).collect::<Vec<_>>()),
        joint(cfg, LONG, MID, 0.0),
        joint(cfg, -LONG, MID, 180.0),
        flags(cfg, [-LONG + 0.6, LONG - 0.6, PARAPET[0] + 0.4, DEEP - 0.6], &[[LONG, MID], [-LONG, MID]], rng),
    ];
    for x in rooms {
        cuts.push(casemate(x, RW, RH, RY, DEEP + 1.0));
        cuts.push(slit(cfg, -RY, face, SILL).translate(x, 0.0, 0.0));
    }
    let mut out = vec![
        diff(&shell, &cuts),
        parapet(-LONG + JOINT_GAP, LONG - JOINT_GAP, 4),
        weed(cfg, &front, [-LONG + 1.0, LONG - 1.0], 1.6, rng),
        barnacles(cfg, &front, [-LONG + 1.5, LONG - 1.5], 1.5, cfg.choose(38, 18), rng),
        splash(cfg, &front, 17.0, 6.6, 11.0),
        octopus(cfg, &front, 0.0, 22.0),
        rock(cfg, &[[-19.6, 2.0, 2.0, 3.8, 1.9, 3.6], [-15.4, 1.8, 2.0, 2.2, 1.5, 2.2]], 1542),
        rock(cfg, &[[6.4, 2.0, 2.0, 2.4, 1.8, 2.6]], 1543),
        foam(cfg, &[[-24.0, 2.4], [-12.0, 1.8], [0.0, 2.2], [12.0, 1.7], [24.0, 2.4]], 0.85, 1544),
        // in one casemate the stool of the watch and a mug, in the other a cask of bolts
        stool(cfg, -ROOM + 2.2, 15.4, YARD, 4.6, 1.9),
        cyl(-ROOM + 2.2, 15.4, YARD + 4.5, 0.75, 1.5, cfg.seg(24)),
        barrel(cfg, ROOM - 2.4, 14.4, YARD - 0.1, 2.3, 6.4),
    ];
    for (a, b, l) in [(-0.9, 0.5, 7.0), (0.8, 0.6, 8.6), (0.1, -0.9, 6.0)] {
        let (p, d) = (v(ROOM - 2.4 + a, 14.4 + b, YARD + 5.6), v(0.12 * a, 0.12 * b, 1.0).unit());
        out.push(rod(p, p + d * l, 0.6, cfg.seg(16)));
        let head = [cyl(0.0, 0.0, 0.0, 1.0, 0.3, cfg.seg(16)), cyl(0.0, 0.0, 2.6, 0.3, 0.2, cfg.seg(16))];
        out.push(hull(&head).translate(p[0] + d[0] * l, p[1] + d[1] * l, p[2] + d[2] * l - 0.3));
    }
    for x in [-19.5, 19.5] {
        let (p, _) = front(x, 36.0);
        out.push(beast_spout(cfg).translate(p[0], p[1], p[2]));
    }
    let (p, n) = front(-19.5, 20.0);
    out.push(mooring_ring(cfg, p, n));
    out.extend(linspace(8.0, 42.5, 8).map(|z| rung(cfg, v(0.0, INNER, z), v(0.0, 1.0, 0.0), 5.0)));
    &union(&out) ^ &bx(-LONG, LONG, 0.0, DEEP, 0.0, 70.0)
}

/// A wall from x0 to x1 whose body goes back to `DEEP` at every height: two of them, crossed, make a corner.
fn slope(x0: f64, x1: f64) -> Manifold {
    let (foot, top) = (inset(0.0), inset(CORBEL));
    prism(&[[foot, 0.0], [DEEP, 0.0], [DEEP, Z_WALK], [0.0, Z_WALK], [0.0, CORBEL + top], [top, CORBEL], [foot, BED]], x0, x1)
}

/// From the frame of the wall in front to that on the right side of a corner, which looks to +X.
fn to_right(m: &Manifold) -> Manifold {
    m.rotate(0.0, 0.0, 90.0).translate(HALF, MID, 0.0)
}

/// The sea lies in front and on the right.
fn outer_corner(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let shell = union(&[
        &slope(-HALF, HALF) ^ &to_right(&slope(-MID, MID)),
        water_plate(cfg, 1.0, 1.0, rng, &[], None, &[]).translate(0.0, MID, 0.0),
    ]);
    let xs = [-10.0, -5.0, 0.0, 5.0];
    let cuts = [
        flat_joints(cfg, -HALF, HALF, 9, inset, rng),
        to_right(&flat_joints(cfg, -MID, MID, 9, inset, rng)),
        corbels(&xs),
        to_right(&corbels(&xs.map(|x| -x))),
        pits(cfg, &front, [-11.0, 6.0], [11.0, 38.0], cfg.choose(16, 7), rng),
        pits(cfg, &right, [7.0, 24.0], [11.0, 38.0], cfg.choose(16, 7), rng),
        joint(cfg, -HALF, MID, 180.0),
        joint(cfg, 0.0, DEEP, 90.0),
        flags(cfg, [-HALF + 0.6, HALF - PARAPET[0] - 0.4, PARAPET[0] + 0.4, DEEP - 0.6], &[[-HALF, MID], [0.0, DEEP]], rng),
    ];
    let mut out = vec![
        diff(&shell, &cuts),
        parapet(-HALF + JOINT_GAP, HALF, 2),
        to_right(&parapet(-MID, MID - JOINT_GAP, 2)),
        weed(cfg, &front, [-11.5, 9.0], 1.6, rng),
        weed(cfg, &right, [3.6, 24.0], 1.6, rng),
        barnacles(cfg, &front, [-11.0, 8.4], 1.5, cfg.choose(14, 7), rng),
        barnacles(cfg, &right, [4.2, 23.4], 1.5, cfg.choose(14, 7), rng),
        splash(cfg, &front, 2.0, 5.2, 13.0),
        splash(cfg, &right, 10.0, 5.0, 9.0),
        // the rock that the corner stands on
        rock(cfg, &[[9.0, 3.2, 2.0, 3.0, 2.8, 4.6], [4.4, 2.0, 2.0, 2.6, 1.7, 2.6], [10.2, 7.8, 2.0, 1.9, 2.6, 2.8]], 1545),
        foam(cfg, &[[-11.4, 2.4], [-3.0, 1.8], [5.0, 1.0], [11.0, 1.4], [11.4, 8.0], [10.6, 16.0], [10.2, 23.6]], 0.85, 1546),
        // the gull looks out to sea from the corner merlon
        gull(cfg).rotate(0.0, 0.0, 135.0).translate(HALF - 1.6, 1.6, Z_WALK + PARAPET[2] + 0.5),
    ];
    let (p, _) = front(-7.5, 36.0);
    out.push(beast_spout(cfg).translate(p[0], p[1], p[2]));
    let (p, _) = right(18.0, 36.0);
    out.push(beast_spout(cfg).rotate(0.0, 0.0, 90.0).translate(p[0], p[1], p[2]));
    let (p, n) = right(15.0, 21.0);
    out.push(mooring_ring(cfg, p, n));
    &union(&out) ^ &bx(-HALF, HALF, 0.0, DEEP, 0.0, 70.0)
}

/// Wall without a sea face from x0 to x1: its inner side as in `wall`, solid to y = 0 in front.
fn landward(x0: f64, x1: f64) -> Manifold {
    prism(&[[0.0, 0.0], [INNER, 0.0], [INNER, Z_WALK - 0.7 - (DEEP - INNER)], [DEEP, Z_WALK - 0.7], [DEEP, Z_WALK], [0.0, Z_WALK]], x0, x1)
}

/// A wall comes from the left, another one goes on toward the front; the sea reaches the corner between them at the front left.
fn inner_corner(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // from the frame of the wall that comes from the left to that of the other one, whose inner side looks to +X
    let turned = |m: &Manifold| m.rotate(0.0, 0.0, -90.0).translate(-HALF, MID, 0.0);
    let block = &landward(-HALF, HALF) ^ &turned(&landward(-MID, MID));
    let shell = union(&[block, bx(-HALF, HALF, 0.0, DEEP, 0.0, YARD)]);
    // where the two sea faces meet
    let square = |a: f64, z: f64| bx(-HALF - 1.0, a - HALF, -1.0, a, z - 0.005, z + 0.005);
    let nook = union(&[
        hull(&[square(inset(0.0), WATER_LINE), square(inset(0.0), BED + 0.5)]),
        hull(&[square(inset(0.0), BED + 0.4), square(inset(CORBEL), CORBEL)]),
        hull(&[square(inset(CORBEL), CORBEL - 0.01), square(0.0, CORBEL + inset(CORBEL))]),
    ]);
    // the store: a niche in the rear face, right of the joint that comes from the front
    let (sx, sw, sh) = (-3.4, 5.0, 22.0);
    let frame = casemate(sx, sw + 1.4, sh + 1.4, INNER - 1.0, INNER + 0.7);
    let door = casemate(sx, sw + 1.4, sh + 1.4, 20.0, 26.0);
    let cuts = [
        nook,
        &inner_joints(cfg, -HALF, TURN, rng) - &door,
        // seen from the yard on the right, the other inner face
        turned(&flat_joints(cfg, -MID, MID, 10, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, INNER, 0.0)),
        casemate(sx, sw, sh, 13.0, DEEP + 1.0),
        joint(cfg, -HALF, MID, 180.0),
        joint(cfg, 0.0, 0.0, -90.0),
        flags(cfg, [-HALF + 4.0, HALF - 0.6, 0.6, DEEP - 0.6], &[[-HALF, MID], [0.0, 0.0]], rng),
    ];
    // merlon on the corner, between the parapets of the neighbors
    let (a, h) = (3.2, Z_WALK + PARAPET[2]);
    let top = |q: f64, z: f64| bx(-HALF + q, -HALF + a - q, q, a - q, z - 0.005, z + 0.005);
    let merlon = hull(&[top(0.0, Z_WALK - 0.3), top(0.0, h - 0.5), top(0.5, h)]);
    let mut out = vec![diff(&union(&[shell, &frame ^ &bx(-HALF, TURN, 0.0, DEEP, 0.0, 60.0)]), &cuts), merlon];
    // stones for the ballista, heaped at 45 degrees against the back of the niche
    let r = 1.55;
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for i in 0..n {
            for k in 0..2 {
                let x = sx + 2.9 * (f64::from(i) - 0.5 * f64::from(n - 1));
                let (y, z) = (14.4 + 2.9 * f64::from(k), YARD + r - 0.2 + 2.3 * row as f64);
                out.push(egg(cfg, v(x, y, z), V3::splat(r + 0.05 * f64::from((i + k) % 2))));
            }
        }
    }
    // rungs up the face toward the other yard, with a lamp bracket's ring beside them
    out.extend(linspace(8.0, 42.5, 8).map(|z| rung(cfg, v(TURN, 11.4, z), v(1.0, 0.0, 0.0), 5.0)));
    out.push(mooring_ring(cfg, v(TURN, 4.6, 24.0), v(1.0, 0.0, 0.0)));
    // weed in the nook
    out.push(weed(cfg, &|u, z| (v(u, inset(z), z), v(0.0, -1.0, 0.0)), [-HALF + 0.4, -HALF + 2.2], 0.9, rng));
    &union(&out) ^ &bx(-HALF, HALF, 0.0, DEEP, 0.0, 70.0)
}

/// Surface of the water in the nook of the inner corner.
const WATER_LINE: f64 = crate::kits::swamp::WATER;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1542);
    let rng = &mut rng;
    let shift = |m: Manifold, x: f64, y: f64| m.translate(x, y, 0.0);
    filled(vec![
        ("straight", shift(straight(cfg, rng), 0.0, -LONG)),
        ("outer_corner", shift(outer_corner(cfg, rng), 0.5 * G, EDGE)),
        ("inner_corner", shift(inner_corner(cfg, rng), -0.5 * G, EDGE)),
        // the clips lie on the walk of the straight wall
        ("clip", clip(cfg, -9.0, 15.0 - LONG, Z_WALK + 0.01)),
        ("clip_2", clip(cfg, 9.0, 15.0 - LONG, Z_WALK + 0.01)),
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
