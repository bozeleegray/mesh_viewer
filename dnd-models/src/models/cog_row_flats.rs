//! Stacked Flats (#1605), 3x1. Pieces: ground, upper, roof, lift.
//!
//! Two homes on the ground, one above, and the room of the winding gear, round a shaft that is open to the street. The lift cage
//! stands loose in it and fits into the shaft of either storey.
use crate::geom::v;
use crate::kits::cog::{boiler, chick, gauge, pipe, plate, rivet, street, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{chimney, flight, leaf, partition, rack, railing, riser, vent, Head, Mansard, Storey, GEAR, SEAT};
use crate::kits::infernal::{inner, tool_board};
use crate::kits::underdark::{ball, chest, filled, frustum, inset, seat_plate, stool};
use crate::kits::village::{bx, chain, cyl, cyl_x, cyl_y, diff, hull, rod, torus, union};
use crate::kits::{capital, cog::upright, village_base::barrel};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1).
const R: [f64; 4] = [-34.5, 34.5, -8.2, 11.9];
/// Floor and wall head of the ground storey, floor and wall head of the upper one.
const F1: f64 = 3.4;
const W1: f64 = 38.4;
const F2: f64 = 39.8;
const W2: f64 = 74.6;
/// Half the clear width of the shaft, and of its opening to the street.
const SHAFT: f64 = 9.0;
const MOUTH: f64 = 8.6;
/// Clear height of the opening: up to the landing.
const LIFT: f64 = 32.6;
/// The cage (x0, x1, y0, y1) and its height.
const CAGE: [f64; 4] = [-7.7, 7.7, -5.4, 7.4];
const CAGE_H: f64 = 31.9;
/// Outer edge of landing and stairs.
const EDGE: f64 = -12.2;
/// The three doors [middle on their face, floor, width, height].
const DOOR_LEFT: [f64; 4] = [-25.4, F1, 12.0, 30.4];
const DOOR_RIGHT: [f64; 4] = [0.0, F1, 11.6, 30.2];
const DOOR_UP: [f64; 4] = [-17.4, F2, 11.0, 30.2];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1605);
    filled(vec![("ground", ground(cfg, &mut rng)), ("upper", upper(cfg)), ("roof", roof(cfg)), ("lift", lift(cfg))])
}

/// The walls on either side of the shaft, from the floor up to the seat of the piece above.
fn shaft(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    let at = |x0: f64| partition(cfg, [x0, x0 + 2.4, R[2] + 1.2, R[3] - 1.2], z0 - 0.4, z1 - SEAT);
    &at(-SHAFT - 2.4) + &at(SHAFT)
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F1, W1]);
    let inn = s.inn();
    let mouth = [0.0, F1, 2.0 * MOUTH, LIFT];
    let [front, back, left, right] = &mut s.faces;
    // front: the first door, the shaft, a window under the stairs, a gauge above them
    front.door(cfg, DOOR_LEFT, Head::Round);
    front.holes.push(bx(-MOUTH, MOUTH, -4.0, 4.0, mouth[1], mouth[1] + mouth[3]));
    front.add([
        plate(cfg, -MOUTH - 2.5, -MOUTH, F1 + 2.0, W1 - 4.0),
        plate(cfg, MOUTH, MOUTH + 2.5, F1 + 2.0, W1 - 6.0),
        riser(cfg, -13.9, 9.0, 31.0),
        valve(cfg, v(-13.9, -1.7, 15.0), 1.7, 1.2),
    ]);
    front.window(cfg, [14.8, 9.8, 6.0, 8.4], Head::Flat, true);
    front.add([plate(cfg, 23.4, 32.0, 24.6, 33.4), gauge(cfg, 27.7, -0.4, 29.0, 2.7, 70.0)]);
    // rear: the pipes that all three homes share, with a meter for each
    back.porthole(cfg, -22.5, 22.0, 4.2).porthole(cfg, 22.5, 22.0, 4.2);
    let main = [v(-31.0, 0.3, 11.0), v(-29.0, -1.7, 11.0), v(29.0, -1.7, 11.0), v(31.0, 0.3, 11.0)];
    back.add([pipe(cfg, &main, 1.1, &[(1, 0.12), (1, 0.37), (1, 0.63), (1, 0.88)]), riser(cfg, 11.5, 12.0, 34.0), riser(cfg, -11.5, 12.0, 34.0)]);
    back.add([plate(cfg, -9.0, 9.0, 16.4, 25.0)]);
    back.add([-5.6, 0.0, 5.6].map(|x| gauge(cfg, x, -0.4, 20.7, 2.1, 60.0 + 9.0 * x)));
    let big = Gear { c: [-3.6, 30.6], n: 10, a: 0.0 };
    back.add([big.solid(cfg, GEAR), big.next(-8.0, 8, 0.4).solid(cfg, GEAR)]);
    back.add([valve(cfg, v(-20.0, -1.7, 11.0), 1.8, 1.4), valve(cfg, v(20.0, -1.7, 11.0), 1.8, 1.4)]);
    // left end: window with its box, a letter flap; right end: the second door
    left.window(cfg, [0.0, 13.0, 7.6, 14.0], Head::Round, true).add([plate(cfg, -4.0, 4.0, 31.4, 35.2)]);
    right.door(cfg, DOOR_RIGHT, Head::Flat);

    let fit = &union(&furniture(cfg, inn)) ^ &s.space();
    let track = rack(0.0, F1 + 1.0, W1 - 4.5).translate(0.0, inn[3], 0.0);
    let keep = [[R[0] - 0.6, R[1] + 0.6, R[2] - 0.6, R[3] + 0.6]];
    let mut out = vec![s.solid(cfg), shaft(cfg, F1, W1), fit, track, street(cfg, 3.0, 1.0, &[], &keep, rng)];

    // threshold plate before the shaft and the first door, step before the second
    out.push(bx(-31.9, MOUTH, -10.6, R[2] + 0.5, GROUND - 0.5, F1 - 0.4));
    out.extend([-30.6, -25.4, -19.8, -14.0, -6.0, 0.0, 6.0].map(|x| ball(cfg, x, -9.9, F1 - 0.4, 0.5, [1.0, 1.0, 0.7], 12)));
    out.push(bx(R[1] - 0.5, 37.1, -4.6, 8.3, GROUND - 0.5, F1 - 0.4));
    out.push(vent(cfg, -34.0, -10.0, 0.0));

    // stairs up to the landing: from the right end to the shaft
    let (x0, x1) = (35.6, 9.4);
    let n = 12;
    out.push(flight(x0 - x1, W1 - GROUND, n, 0.0, R[2] + SINK - EDGE).rotate(0.0, 0.0, 180.0).translate(x0, R[2] + SINK, GROUND));
    let slope = (W1 - GROUND) / (x0 - x1);
    let rail: Vec<[f64; 3]> = (0..5).map(|k| x0 - 1.1 - 6.0 * k as f64).map(|x| [x, EDGE + 1.0, GROUND + (x0 - x) * slope + 0.8]).collect();
    out.push(railing(cfg, &rail, 8.0));
    // landing: a level slab, on a shelf of 45 degrees beside the shaft, with an iron rail in front of the third door
    let (l0, l1) = (-24.2, x1 + 0.4);
    out.push(bx(l0, l1, EDGE, R[2] + SINK, W1 - 2.2, W1));
    out.push(hull(&[bx(-16.4, -MOUTH - 0.4, EDGE, R[2] + SINK, W1 - 2.3, W1 - 2.2), bx(-16.4, -MOUTH - 0.4, R[2] - 0.01, R[2] + SINK, W1 - 6.3, W1 - 6.2)]));
    out.push(hull(&[bx(l0, l0 + 1.4, EDGE, R[2] + SINK, W1 - 2.3, W1 - 2.2), bx(l0, l0 + 1.4, R[2] - 0.01, R[2] + SINK, W1 - 6.3, W1 - 6.2)]));
    out.push(railing(cfg, &[-23.2, -16.4, -9.8].map(|x| [x, EDGE + 1.0, W1]), 8.6));
    out.extend([-21.0, -15.0, -9.0, -3.0, 3.0].map(|x| ball(cfg, x, EDGE, W1 - 1.1, 0.55, [1.0; 3], 12)));

    // under the stairs a rain butt, and a chick that has missed the lift
    out.push(barrel(cfg, 19.8, -9.0, GROUND - 0.4, 2.2, 4.8));
    out.push(chick(cfg, true).rotate(0.0, 0.0, -90.0).translate(25.6, -10.2, GROUND));
    &union(&out) ^ &bx(-37.9, 37.9, -12.5, 12.5, 0.0, 99.0)
}

/// Both homes on the ground: on the left a bachelor with a bed and a workbench, on the right a family with a stove.
fn furniture(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F1;
    let (y0, y1) = (inn[2], inn[3]);
    vec![
        // the leaf of the first door stands open against the left wall
        inner(&leaf(cfg, 11.0, 29.4, Head::Round).translate(-1.6, 0.0, z - 0.2), "left", inn),
        capital::bed(-3.3, 3.3, -7.6, 7.6, z).rotate(0.0, 0.0, 90.0).translate(-20.2, y1 - 3.0, 0.0),
        capital::table(cfg, -14.6, y0 + 4.6, z, 5.0, 6.4, 8.0),
        chick(cfg, false).translate(-14.8, y0 + 4.4, z + 8.0),
        inner(&tool_board(cfg, 14.0, z + 23.0).translate(2.0, 0.0, 0.0), "right", [0.0, -SHAFT - 2.4, y0, y1]),
        // right: the leaf of the second door against the front wall, stove, table with stools, shelf
        inner(&leaf(cfg, 10.6, 29.2, Head::Flat).translate(-26.6, 0.0, z - 0.2), "front", inn),
        boiler(cfg, 15.4, y1 - 4.0, z, 3.0, 16.0, 0.0),
        rod(v(15.4, y1 - 4.0, z + 16.0), v(15.4, y1 - 4.0, z + 24.0), 1.1, 20),
        rod(v(15.4, y1 - 4.0, z + 24.0), v(15.4, y1 + 1.0, z + 27.6), 1.1, 20),
        capital::table(cfg, 25.4, y1 - 3.6, z, 7.0, 6.0, 8.0),
        cyl(24.0, y1 - 3.6, z + 7.9, 1.1, 2.0, cfg.seg(20)),
        cyl(27.0, y1 - 4.2, z + 7.9, 1.6, 0.8, cfg.seg(20)),
        stool(cfg, 20.0, y1 - 6.4, z, 5.0, 1.7),
        capital::shelf(20.0, 31.0, y1, z + 15.0, 3.0, 1.0),
        union(&[21.6, 24.4, 27.2, 29.6].map(|x| cyl(x, y1 - 1.6, z + 15.9, 0.95, 2.6 + 0.4 * (x % 3.0), 16))),
        // toy on the floor
        chick(cfg, true).rotate(0.0, 0.0, 40.0).translate(14.6, y0 + 3.4, z),
    ]
}

fn upper(cfg: &Cfg) -> Manifold {
    let mut s = Storey::new(R, [W1, F2, W2]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, DOOR_UP, Head::Cut).window(cfg, [-28.4, F2 + 13.0, 4.8, 12.0], Head::Cut, true);
    front.holes.push(bx(-MOUTH, MOUTH, -4.0, 4.0, F2, F2 + LIFT));
    front.add([plate(cfg, MOUTH, MOUTH + 2.5, F2 + 4.0, W2 - 4.0)]);
    // the winding gear shows on the wall of its room
    let big = Gear { c: [21.0, F2 + 18.6], n: 16, a: 6.0 };
    let less = big.next(-38.0, 8, 0.4);
    front.add([big.solid(cfg, GEAR), less.solid(cfg, GEAR), big.next(42.0, 8, 0.4).solid(cfg, GEAR)]);
    front.add([plate(cfg, 14.0, 24.0, F2 + 3.4, F2 + 8.2), gauge(cfg, 15.6, -0.4, F2 + 30.0, 2.0, 100.0)]);
    back.porthole(cfg, -20.0, F2 + 19.0, 4.6).porthole(cfg, 20.0, F2 + 19.0, 4.6);
    back.add([riser(cfg, 11.5, F2 + 5.0, W2 - 4.0), riser(cfg, -11.5, F2 + 5.0, W2 - 4.0), plate(cfg, -8.0, 8.0, F2 + 5.0, F2 + 13.0)]);
    let mid = Gear { c: [0.0, F2 + 22.6], n: 14, a: 0.0 };
    back.add([mid.solid(cfg, GEAR), gauge(cfg, -4.0, -0.4, F2 + 9.0, 2.1, 30.0), gauge(cfg, 4.0, -0.4, F2 + 9.0, 2.1, 120.0)]);
    left.window(cfg, [0.0, F2 + 12.0, 7.6, 14.0], Head::Round, false);
    right.porthole(cfg, 0.0, F2 + 20.0, 4.6).add([plate(cfg, -6.0, 6.0, F2 + 5.0, F2 + 10.0)]);

    let z = F2;
    let (y0, y1) = (inn[2], inn[3]);
    // winch: a drum of rope between two cheeks, a gear and a brake lever
    let (wx, wy, wz) = (21.6, 3.6, z + 8.0);
    let rope: Vec<Manifold> = (0..6).map(|k| torus(3.0, 0.7, 12, cfg.seg(40)).rotate(0.0, 90.0, 0.0).translate(wx - 3.2 + 1.28 * k as f64, wy, wz)).collect();
    let gear = Gear { c: [0.0, 0.0], n: 14, a: 0.0 }.solid(cfg, 1.4).scale(0.8, 1.0, 0.8).rotate(0.0, 0.0, 90.0);
    let cheek = |x: f64| hull(&[bx(x - 0.8, x + 0.8, wy - 4.0, wy + 4.0, z - 0.3, z + 0.6), cyl_x(wy, wz, 1.8, x - 0.8, x + 0.8, cfg.seg(24))]);
    let winch = union(&[
        vec![cheek(wx - 5.0), cheek(wx + 5.0), cyl_x(wy, wz, 3.0, wx - 4.4, wx + 4.4, cfg.seg(40)), cyl_x(wy, wz, 1.1, wx - 5.4, wx + 7.0, cfg.seg(20))],
        vec![gear.translate(wx + 6.0, wy, wz)],
        rope,
    ]
    .concat());
    let lever = chain(&[v(14.4, y0 + 3.0, z - 0.2), v(14.4, y0 + 1.6, z + 9.0)], &[0.95], 16);
    let things = [
        winch,
        lever,
        ball(cfg, 14.4, y0 + 1.6, z + 9.4, 1.3, [1.0; 3], 20),
        bx(12.8, 16.0, y0 + 1.6, y0 + 4.6, z - 0.3, z + 1.2),
        inner(&tool_board(cfg, 12.0, z + 24.0), "right", inn),
        // the third home: bed, chest, stove shelf; its leaf stands against the shaft
        inner(&leaf(cfg, 10.4, 29.4, Head::Cut).translate(1.8, 0.0, z - 0.2), "right", [0.0, -SHAFT - 2.4, y0, y1]),
        capital::bed(-3.2, 3.2, -7.6, 7.6, z).rotate(0.0, 0.0, 90.0).translate(-23.4, y1 - 3.0, 0.0),
        chest(cfg, -29.6, y0 + 3.2, z, 90.0, 5.6, 4.0, 3.0),
        capital::shelf(-31.0, -26.6, y1, z + 14.0, 3.0, 1.0),
        cyl(-28.8, y1 - 1.7, z + 14.9, 1.1, 3.0, 20),
    ];
    let fit = &union(&things) ^ &s.space();
    let track = rack(0.0, F2 + 1.0, W2 - 4.5).translate(0.0, inn[3], 0.0);
    union(&[s.solid(cfg), shaft(cfg, F2, W2), fit, track, seat_plate(inn, W1, SEAT)])
}

/// Copper roof with a gable over the shaft that carries the headgear of the lift, and a chimney for each home.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W2, 12.6, 9.4);
    let (ze, y0) = (m.eaves(), R[2]);
    // gable: its cheeks end inside of the slope behind it
    let house = &[[-9.6, W2 + 0.01], [9.6, W2 + 0.01], [9.6, ze + 8.0], [0.0, ze + 17.6], [-9.6, ze + 8.0]];
    let gable = upright(house, y0 - 0.6, 1.0);
    let trim = upright(house, y0 - 1.3, y0 - 0.6);
    let field = upright(&[[-7.6, W2 - 1.0], [7.6, W2 - 1.0], [7.6, ze + 7.2], [0.0, ze + 14.8], [-7.6, ze + 7.2]], y0 - 3.0, y0 - 0.6);
    let wheel = Gear { c: [0.0, ze + 6.4], n: 10, a: 18.0 };
    let face = y0 - 0.6;
    let mut more = vec![gable, &trim - &field, wheel.solid(cfg, GEAR).translate(0.0, face, 0.0)];
    more.extend([-8.6, 8.6].map(|x| rivet(cfg, x, y0 - 1.3, ze + 2.0, 0.55)));
    more.push(rivet(cfg, 0.0, y0 - 1.3, ze + 15.8, 0.6));
    for (x, h, s) in [(-26.0, 21.0, 7.0), (26.0, 18.0, 0.0), (18.4, 24.0, 6.0)] {
        more.push(chimney(cfg, [x, 1.9], 2.7, ze + 6.0, ze + h, s));
    }
    // pipe that links the chimneys on the right, along the crest
    let zp = m.top() + 1.6;
    more.push(pipe(cfg, &[v(-26.0, 1.9, zp), v(18.4, 1.9, zp)], 1.1, &[(0, 0.15), (0, 0.5), (0, 0.85)]));
    m.solid(cfg, &more)
}

/// The cage: a grated floor, four posts, a lattice on three sides, a hipped top with an eye for the rope.
fn lift(cfg: &Cfg) -> Manifold {
    let c = CAGE;
    let (z, zt) = (F1, F1 + CAGE_H);
    let b = cfg.pick(0.65, 0.75);
    let zr = zt - 6.6;
    let grooves: Vec<Manifold> = [-4.8, -1.6, 1.6, 4.8].map(|x| bx(x - 0.3, x + 0.3, c[2] + 1.2, c[3] - 1.2, z + 1.1, z + 3.0)).to_vec();
    let mut out = vec![diff(&bx(c[0], c[1], c[2], c[3], z, z + 1.5), &grooves)];
    for x in [c[0] + 0.9, c[1] - 0.9] {
        for y in [c[2] + 0.9, c[3] - 0.9] {
            out.push(bx(x - 0.9, x + 0.9, y - 0.9, y + 0.9, z + 1.0, zr + 0.5));
        }
        out.extend([0.3, 0.5, 0.7].map(|t| c[2] + t * (c[3] - c[2])).map(|y| bx(x - b, x + b, y - b, y + b, z + 1.0, zr + 0.5)));
        out.extend([10.0, 18.0].map(|h| bx(x - b, x + b, c[2] + 0.4, c[3] - 0.4, z + h - b, z + h + b)));
    }
    let y = c[3] - 0.9;
    out.extend([-4.2, -1.4, 1.4, 4.2].map(|x| bx(x - b, x + b, y - b, y + b, z + 1.0, zr + 0.5)));
    out.extend([10.0, 18.0].map(|h| bx(c[0] + 0.4, c[1] - 0.4, y - b, y + b, z + h - b, z + h + b)));
    // lever of the operator, in a corner
    out.push(cyl(c[1] - 3.4, c[3] - 2.6, z + 1.0, 1.0, 8.0, 20));
    out.push(ball(cfg, c[1] - 3.4, c[3] - 2.6, z + 9.4, 1.4, [1.0; 3], 20));
    // top: hollow at 45 degrees
    let top = inset(c, 4.0);
    let hat = union(&[bx(c[0], c[1], c[2], c[3], zr, zr + 1.0), frustum(&c, zr + 0.99, &top, zr + 5.0)]);
    let low = inset(c, 1.5);
    let hollow = union(&[bx(low[0], low[1], low[2], low[3], zr - 1.0, zr + 0.2), frustum(&low, zr + 0.19, &inset(low, 3.0), zr + 3.2)]);
    out.push(&hat - &hollow);
    out.extend([-5.6, 0.0, 5.6].map(|x| rivet(cfg, x, c[2], zr + 0.5, 0.45)));
    let eye = &cyl_y(0.0, zr + 5.0, 1.6, 0.2, 1.8, 24) - &cyl_y(0.0, zr + 5.2, 0.7, -1.0, 3.0, 16);
    out.push(eye);
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The cage goes through the mouth of either storey with room to spare.
    #[test]
    fn cage_fits_the_shaft() {
        assert!(MOUTH - CAGE[1] >= 0.5 && LIFT - CAGE_H >= 0.4);
        assert!(R[3] - 2.4 - 1.6 - CAGE[3] >= 0.3, "the cage touches the rack");
        assert!(W2 - SEAT >= F2 + LIFT && W1 - 2.2 >= F1 + LIFT, "the lintel is too low");
        assert!(DOOR_UP[0] + DOOR_UP[2] / 2.0 < -SHAFT - 2.4, "the door opens into the wall of the shaft");
    }
}
