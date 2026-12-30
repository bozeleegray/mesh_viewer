//! Great Clock Hall (#1607), 3x3. Pieces: hall, roof, tower, spire.
//!
//! The council meets on the ground floor. The roof carries the clock tower, whose floor closes the opening in its level top;
//! behind the two dials (26.8 across) walkways run past the great wheels.
use crate::geom::v;
use crate::kits::cog::{gauge, pipe, plate, rivet, street, valve, Gear, GROUND};
use crate::kits::cog_house::{
    chimney, dormer, finial, great_dial, lamp, leaf, railing, riser, vent, Head, Mansard, Storey, GEAR, SEAT,
};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{ball, filled, inset, lathe, seat_hole, seat_plate, stool};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull, rod, torus, union, T};
use crate::kits::village_props::ladder;
use crate::kits::{capital, cog::upright};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the hall and of the tower (x0, x1, y0, y1).
const HALL: [f64; 4] = [-32.0, 32.0, -14.0, 32.0];
const TOWER: [f64; 4] = [-16.0, 16.0, -8.0, 24.0];
/// Floor and wall head of the hall.
const F1: f64 = 3.4;
const W1: f64 = 40.0;
/// Level top of the roof, floor and wall head of the tower.
const TOP: f64 = W1 + 1.6 + 10.0;
const F2: f64 = TOP + 1.4;
const W2: f64 = F2 + 43.0;
/// Dials: radius, height of the middle, hands. Ten past ten.
const DIAL: f64 = 13.4;
const ZC: f64 = F2 + 26.0;
const HANDS: [f64; 2] = [145.0, 30.0];
/// Walkway: height of its top, depth.
const WALK: f64 = F2 + 13.0;
const DEEP: f64 = 6.4;
/// Teeth of the wheels behind the dials.
const WHEEL: usize = 20;
/// Axis of the shaft that drives both.
const AXIS: [f64; 2] = [0.0, 8.0];
const RAILS: [f64; 2] = [-33.4, -27.8];
const DOOR: [f64; 4] = [0.0, F1, 16.0, 31.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1607);
    filled(vec![("hall", hall(cfg, &mut rng)), ("roof", roof(cfg)), ("tower", tower(cfg)), ("spire", spire(cfg))])
}

fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(HALL, [GROUND - 0.5, F1, W1]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, DOOR, Head::Round).window(cfg, [-20.6, 13.0, 9.0, 18.0], Head::Round, true).window(cfg, [20.6, 13.0, 9.0, 18.0], Head::Round, true);
    front.add([riser(cfg, -12.2, 8.0, 36.0), riser(cfg, 12.2, 8.0, 36.0), valve(cfg, v(-12.2, -1.7, 16.0), 1.8, 1.4), valve(cfg, v(12.2, -1.7, 16.0), 1.8, 1.4)]);
    back.window(cfg, [-18.0, 13.0, 9.0, 18.0], Head::Cut, false).window(cfg, [18.0, 13.0, 9.0, 18.0], Head::Cut, false);
    let big = Gear { c: [0.0, 21.0], n: 18, a: 0.0 };
    back.add([big.solid(cfg, GEAR)]);
    back.add([-60.0, 90.0, 240.0].map(|a| big.next(a, 8, 0.4).solid(cfg, GEAR)));
    for (face, turn) in [(&mut *left, 1.0), (&mut *right, -1.0)] {
        face.window(cfg, [-9.0 * turn, 13.0, 9.0, 18.0], Head::Cut, true);
        let low = Gear { c: [9.0 * turn, 15.0], n: 14, a: 0.0 };
        face.add([low.solid(cfg, GEAR), low.next(90.0 - 14.0 * turn, 10, 0.4).solid(cfg, GEAR)]);
        face.add([plate(cfg, 14.6 * turn - 2.6, 14.6 * turn + 2.6, 24.0, 34.0), gauge(cfg, 14.6 * turn, -0.4, 29.0, 2.0, 70.0)]);
    }
    let fit = &union(&council(cfg, inn, rng)) ^ &s.space();

    let y = HALL[2];
    let keep = [[HALL[0] - 0.6, HALL[1] + 0.6, y - 0.6, HALL[3] + 0.6], [-14.4, 14.4, y - 8.4, y], [-23.4, -18.6, -24.4, -19.6], [18.6, 23.4, -24.4, -19.6]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 3.0, 3.0, &RAILS, &keep, rng)];
    // steps up to the door
    out.push(bx(-14.0, 14.0, y - 8.0, y + 0.5, GROUND - 0.5, F1 - 0.7));
    out.push(bx(-12.0, 12.0, y - 5.0, y + 0.5, GROUND, F1));
    out.extend((0..7).map(|k| ball(cfg, -11.0 + 11.0 * k as f64 / 3.0, y - 4.2, F1, 0.5, [1.0, 1.0, 0.7], 12)));
    out.extend([-21.0, 21.0].map(|x| lamp(cfg, x, -22.0, 30.0)));
    out.push(vent(cfg, -33.8, -20.6, 7.0));
    out.push(vent(cfg, 33.0, (RAILS[0] + RAILS[1]) / 2.0, 0.0));
    &union(&out) ^ &bx(-37.9, 37.9, -37.9, 37.9, 0.0, 99.0)
}

/// Council chamber: a long table with a model of the town on it, seven chairs, a desk for whoever speaks, archive and banners.
fn council(cfg: &Cfg, r: [f64; 4], rng: &mut Rng) -> Vec<Manifold> {
    let z = F1;
    let (cy, top) = (9.0, z + 8.6);
    let chair = |x: f64, y: f64, a: f64| capital::high_chair(cfg, 0.0, 0.0, z, 1.0).rotate(0.0, 0.0, a).translate(x, y, 0.0);
    let mut out = vec![
        bx(-13.0, 13.0, cy - 5.4, cy + 5.4, top - 1.4, top),
        bx(-11.0, -8.6, cy - 3.6, cy + 3.6, z - 0.3, top - 1.0),
        bx(8.6, 11.0, cy - 3.6, cy + 3.6, z - 0.3, top - 1.0),
        bx(-9.0, 9.0, cy - 0.8, cy + 0.8, z + 1.0, z + 2.6),
        inner(&leaf(cfg, 14.6, 30.0, Head::Round).translate(-12.6, 0.0, z - 0.2), "left", r),
        capital::bookcase(cfg, -27.0, -11.0, r[3], z, 8.6, 1.0, 3.2, 2, rng),
        capital::bookcase(cfg, 11.0, 27.0, r[3], z, 8.6, 1.0, 3.2, 2, rng),
        // the town in small: houses, the hall with its tower
        bx(-6.4, 6.4, cy - 3.4, cy + 3.4, top - 0.2, top + 0.7),
        bx(-1.6, 1.6, cy - 1.2, cy + 2.0, top, top + 3.0),
        cyl(0.0, cy + 0.4, top + 2.8, 0.9, 2.6, 20),
        ball(cfg, 0.0, cy + 0.4, top + 5.4, 1.0, [1.0; 3], 16),
        // speaker's desk on a low platform at the left
        bx(r[0] - 0.5, r[0] + 9.0, cy - 6.0, cy + 6.0, z - 0.3, z + 1.2),
        hull(&[bx(r[0] + 5.4, r[0] + 7.4, cy - 2.4, cy + 2.4, z + 1.0, z + 8.6), bx(r[0] + 4.6, r[0] + 7.8, cy - 2.8, cy + 2.8, z + 7.4, z + 8.4)]),
    ];
    for [x, y] in [[-4.6, -1.8], [-4.4, 1.6], [4.4, -1.6], [4.8, 1.8], [2.6, -2.2]] {
        out.push(hull(&[bx(x - 0.9, x + 0.9, cy + y - 0.8, cy + y + 0.8, top, top + 1.8), bx(x - 0.3, x + 0.3, cy + y - 0.8, cy + y + 0.8, top, top + 2.7)]));
    }
    for x in [-8.6, 0.0, 8.6] {
        out.push(chair(x, cy - 8.8, 90.0));
        out.push(chair(x, cy + 8.8, 270.0));
    }
    out.push(chair(17.4, cy, 180.0));
    // round gong that calls to order, on the right wall
    let gong = union(&[cyl_y(0.0, z + 15.0, 5.0, -1.0, 0.5, cfg.seg(48)), torus(4.8, 0.7, 12, cfg.seg(48)).rotate(90.0, 0.0, 0.0).translate(0.0, -1.0, z + 15.0), ball(cfg, 0.0, -1.0, z + 15.0, 1.5, [1.0, 0.7, 1.0], 20)]);
    out.push(inner(&gong.translate(4.0, 0.0, 0.0), "right", r));
    // banners with a gear, on the left wall and between the archive shelves
    let banner = || {
        let cloth = upright(&[[-3.4, 1.8], [0.0, 0.0], [3.4, 1.8], [3.4, 16.0], [-3.4, 16.0]], -0.7, 0.5);
        let bar = rod(v(-4.2, -0.5, 16.0), v(4.2, -0.5, 16.0), 0.8, 16);
        union(&[cloth, bar, Gear { c: [0.0, 9.4], n: 8, a: 22.5 }.solid(cfg, 1.2).scale(0.55, 1.0, 0.55).translate(0.0, 0.0, 4.2)])
    };
    out.push(inner(&banner().translate(-1.0, 0.0, z + 13.0), "left", r));
    out.push(inner(&banner().translate(0.0, 0.0, z + 13.0), "back", r));
    out
}

/// Roof of the hall; the floor of the tower sits in the opening of its level top.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(HALL, W1, 10.0, 5.0);
    let ze = m.eaves();
    let mut more: Vec<Manifold> = Vec::new();
    for (u, face) in [(-22.0, "front"), (22.0, "front"), (-22.0, "back"), (22.0, "back")] {
        more.push(outer(&dormer(cfg, u, ze, 6.0), face, HALL));
    }
    more.push(chimney(cfg, [-23.4, 21.0], 3.0, ze + 4.0, TOP + 18.0, 8.0));
    more.push(chimney(cfg, [23.4, 21.0], 3.0, ze + 4.0, TOP + 14.0, 0.0));
    for x in [-26.6, 26.6] {
        more.push(railing(cfg, &[-8.0, -1.0, 6.0, 13.0].map(|y| [x, y, TOP + 0.4]), 8.0));
    }
    // boiler pipes run over the roof into the tower's foot
    for s in [-1.0, 1.0] {
        more.push(pipe(cfg, &[v(23.4 * s, 18.5, TOP + 1.6), v(23.4 * s, 4.0, TOP + 1.6), v(20.0 * s, 1.0, TOP + 1.6), v(20.0 * s, -3.0, TOP - 1.0)], 1.1, &[(0, 0.3), (0, 0.75)]));
    }
    let seams = bx(TOWER[0] - 1.4, TOWER[1] + 1.4, TOWER[2] - 1.4, TOWER[3] + 1.4, TOP, TOP + 9.0);
    let inn = inset(TOWER, T);
    let mut cuts = seat_hole(inn, W1 - 9.0, TOP, SEAT);
    cuts.push(seams);
    diff(&m.solid(cfg, &more), &cuts)
}

fn tower(cfg: &Cfg) -> Manifold {
    let mut s = Storey::new(TOWER, [TOP, F2, W2]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    for face in [front, right] {
        face.add([great_dial(cfg, 0.0, ZC, DIAL, HANDS)]);
        face.add([plate(cfg, -9.0, 9.0, F2 + 4.4, F2 + 10.0), gauge(cfg, -5.0, -0.4, F2 + 7.2, 2.0, 40.0), gauge(cfg, 5.0, -0.4, F2 + 7.2, 2.0, 120.0)]);
        face.add([valve(cfg, v(0.0, -0.4, F2 + 7.2), 1.9, 1.0)]);
    }
    let big = Gear { c: [0.0, F2 + 27.0], n: 16, a: 0.0 };
    for face in [back, left] {
        face.add([big.solid(cfg, GEAR), big.next(-120.0, 8, 0.4).solid(cfg, GEAR), big.next(-60.0, 8, 0.4).solid(cfg, GEAR)]);
        face.porthole(cfg, 0.0, F2 + 10.0, 3.6);
        face.add([-11.0, 11.0].map(|x| riser(cfg, x, F2 + 5.0, F2 + 38.0)));
    }

    let (x0, x1, y0, y1) = (inn[0], inn[1], inn[2], inn[3]);
    let g = cfg.pick(0.2, 0.28);
    // walkways: a grated floor on a shelf that rises at 45 degrees, along the walls with the dials
    let shelf = |x0: f64, x1: f64, y0: f64, y1: f64, wall: [f64; 4]| hull(&[bx(x0, x1, y0, y1, WALK - 1.2, WALK), bx(wall[0], wall[1], wall[2], wall[3], WALK - 1.2 - DEEP, WALK)]);
    let mut slots: Vec<Manifold> = (0..12).map(|k| x0 + 1.6 + 2.2 * k as f64).map(|x| bx(x - g, x + g, y0 + 0.8, y0 + DEEP - 0.9, WALK - 0.35, WALK + 1.0)).collect();
    slots.extend((0..8).map(|k| y0 + DEEP + 1.6 + 2.2 * k as f64).map(|y| bx(x1 - DEEP + 0.9, x1 - 0.8, y - g, y + g, WALK - 0.35, WALK + 1.0)));
    let walk = union(&[
        shelf(x0 - 0.5, x1 + 0.5, y0 - 0.5, y0 + DEEP, [x0 - 0.5, x1 + 0.5, y0 - 0.5, y0 + 0.05]),
        shelf(x1 - DEEP, x1 + 0.5, y0 - 0.5, y1 - 2.0, [x1 - 0.05, x1 + 0.5, y0 - 0.5, y1 - 2.0]),
    ]);
    let (ex, ey) = (x1 - DEEP + 0.9, y0 + DEEP - 0.9);
    let rail = railing(cfg, &[[x0 + 7.4, ey, WALK], [0.6, ey, WALK], [ex, ey, WALK], [ex, 6.0, WALK], [ex, 12.4, WALK], [ex, y1 - 2.9, WALK]], 7.0);
    let climb = ladder(cfg, [x0 + 3.4, y0 + DEEP + 3.4, F2 - 0.3], [x0 + 3.4, y0 + DEEP - 0.1, WALK + 0.2], 4.4, 4, 0.85, 0.8, 5.0);
    // the great wheels behind the dials, on shafts that meet over the axis of the drive
    let wheel = Gear { c: [0.0, ZC], n: WHEEL, a: 0.0 }.solid(cfg, GEAR);
    let cy = (y0 + y1) / 2.0;
    let mut works = vec![inner(&wheel, "front", inn), inner(&wheel, "right", inn)];
    works.push(rod(v(0.0, y0 - 0.5, ZC), v(0.0, AXIS[1], ZC), 1.3, 24));
    works.push(rod(v(x1 + 0.5, cy, ZC), v(AXIS[0], cy, ZC), 1.3, 24));
    works.push(drive(cfg).translate(AXIS[0], AXIS[1], 0.0));
    // barrel of the weights in the rear left corner, a stool and an oil can for the keeper
    works.push(lathe(cfg, &[[0.0, -0.3], [3.2, -0.3], [3.2, 0.8], [2.4, 1.4], [2.4, 7.0], [3.2, 7.6], [3.2, 8.8], [0.0, 8.8]], x0 + 4.0, y1 - 4.0, F2, 40));
    works.extend([2.4, 4.0, 5.6].map(|h| torus(2.4, 0.75, 12, cfg.seg(40)).translate(x0 + 4.0, y1 - 4.0, F2 + h)));
    works.push(rod(v(x0 + 4.0, y1 - 4.0, F2 + 8.0), v(x0 + 4.0, y1 - 4.0, W2 - 9.0), 0.95, 16));
    works.push(rod(v(x0 + 4.0, y1 - 4.0, W2 - 9.0), v(x0 - 0.6, y1 - 4.0, W2 - 7.0), 0.95, 16));
    works.push(stool(cfg, 7.0, y1 - 4.0, F2, 5.0, 1.8));
    let fit = &union(&[vec![diff(&walk, &slots), rail, climb], works].concat()) ^ &s.space();
    union(&[s.solid(cfg), fit, seat_plate(inn, TOP, SEAT)])
}

/// The upright shaft that turns the great wheels, with two gears at its foot and a ball where the cross shafts meet it.
fn drive(cfg: &Cfg) -> Manifold {
    let level = |n: usize, z: f64| Gear { c: [0.0, 0.0], n, a: 0.0 }.solid(cfg, 1.6).rotate(-90.0, 0.0, 0.0).translate(0.0, 0.0, z);
    let foot = [[0.0, -0.3], [3.4, -0.3], [3.4, 1.2], [1.5, 2.6], [1.5, ZC - F2], [0.0, ZC - F2]];
    union(&[lathe(cfg, &foot, 0.0, 0.0, F2, 32), level(12, F2 + 4.4), level(8, F2 + 8.0), ball(cfg, 0.0, 0.0, ZC, 2.4, [1.0; 3], 32)])
}

/// Steep copper spire with a dormer on each side; on its tip a sun with the teeth of a gear.
fn spire(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(TOWER, W2, 24.0, 15.0);
    let (ze, zt) = (m.eaves(), m.top());
    let mut more: Vec<Manifold> = ["front", "back", "left", "right"].map(|f| outer(&dormer(cfg, 0.0, ze, 10.0), f, TOWER)).to_vec();
    let cy = (TOWER[2] + TOWER[3]) / 2.0;
    let sun = Gear { c: [0.0, 0.0], n: 14, a: 0.0 }.solid(cfg, 1.6).scale(0.62, 1.0, 0.62);
    more.push(finial(cfg).translate(0.0, cy, zt));
    more.push(cyl(0.0, cy, zt + 8.0, 1.0, 5.0, 20));
    more.push(sun.translate(0.0, cy + 0.6, zt + 17.0));
    more.push(cyl_y(0.0, zt + 17.0, 2.0, cy - 1.8, cy + 1.8, cfg.seg(32)));
    more.push(rivet(cfg, 0.0, cy + 1.8, zt + 17.0, 0.9));
    m.solid(cfg, &more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The dials are as large as the issue asks and stay on their walls; the wheels behind them clear the walkway and each other.
    #[test]
    fn clock_fits_the_tower() {
        let half = (TOWER[1] - TOWER[0]) / 2.0;
        assert!(2.0 * DIAL >= 25.0 && DIAL <= half - 2.4);
        assert!(ZC + DIAL < W2 - 2.6 && ZC - DIAL > F2 + 10.0 + 0.5);
        let tip = WHEEL as f64 / 2.0 + 0.8;
        assert!(ZC - tip > WALK, "a wheel stands in the walkway");
        assert!(half - T - tip > GEAR + 0.5, "the wheels meet in the corner");
        assert!((TOWER[2] + TOWER[3]) / 2.0 == AXIS[1], "the shafts miss each other");
    }
}
