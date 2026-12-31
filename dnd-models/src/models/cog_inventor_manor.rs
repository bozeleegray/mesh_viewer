//! Inventor's Manor (#1606), 3x3. Pieces: house, conservatory, workshop_roof, upper, roof.
//!
//! The house with the salon, the workshop wing on its right and a round conservatory before the wing. The upper floor stands on
//! the house alone; the wing and the conservatory have a roof and a glass dome of their own.
use crate::geom::{v, M3, V3};
use crate::kits::cog::{boiler, chick, dial, gauge, pipe, plate, street, valve, Gear, GROUND};
use crate::kits::cog_house::{
    chimney, dome, dome_height, doorman, dormer, drum, finial, flight, hoop, lamp, leaf, on_drum, outline, riser, round_plug, round_seat,
    skylight, studs, vent, Head, Mansard, Storey, GEAR, SEAT,
};
use crate::kits::infernal::{inner, tool_board};
use crate::kits::underdark::{ball, chest, filled, lathe, rock, seat_hole, seat_plate, stool};
use crate::kits::village::{bx, chain, cyl, cyl_x, diff, rod, union, CLEAR};
use crate::kits::{capital, eth_house::globe};
use crate::rng::Rng;
use crate::sdf::{add, sub, Ellipsoid, RoundCone};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Outer faces (x0, x1, y0, y1) of the house and of the wing; the wall between them belongs to both.
const MAIN: [f64; 4] = [-34.6, 11.0, -6.0, 34.0];
const WING: [f64; 4] = [8.6, 34.6, 2.0, 34.0];
/// Floors and wall heads.
const F1: f64 = 3.4;
const W1: f64 = 38.0;
const F2: f64 = 39.4;
const W2: f64 = 71.0;
/// The wing's seat leaves the wall head beside the house to the upper floor.
const WING_SEAT: [f64; 4] = [13.5, 32.2, 4.4, 31.6];
/// Conservatory: center, outer radius, bore, wall head.
const GLASS: [f64; 2] = [23.3, -12.8];
const RO: f64 = 12.4;
const RI: f64 = 10.0;
const WG: f64 = 37.0;
/// Middle of the lane in front. It has no rails: on the track of the town (`cog_works::TRACK`) they would run under the step of
/// the conservatory, and the car would hit its wall.
const LANE: f64 = -32.3;
/// Entrance on the front of the house, door of the conservatory on its drum.
const DOOR: [f64; 4] = [-8.2, F1, 13.0, 30.6];
const DOOR_GLASS: [f64; 4] = [0.0, F1, 11.4, 30.2];
/// Passage to the workshop (y0, y1) and its height.
const PASSAGE: [f64; 2] = [8.0, 20.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1606);
    let main = Mansard::new(MAIN, W2, 14.0, 12.0);
    let wing = workshop_roof();
    filled(vec![
        ("house", house(cfg, &mut rng)),
        ("conservatory", glass_dome(cfg).translate(GLASS[0], GLASS[1], 0.0)),
        ("workshop_roof", wing_cover(cfg, &wing)),
        ("upper", upper(cfg, &mut rng)),
        ("roof", main_cover(cfg, &main)),
    ])
}

/// Wing roof: it leans on nothing, its upright side stands clear of the upper floor.
fn workshop_roof() -> Mansard {
    Mansard { r: [12.6, WING[1], WING[2], WING[3]], zw: W1, over: [0.0, 1.6, 0.9, 1.6], rise: 10.0, run: 10.0, seat: WING_SEAT }
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut main = Storey::new(MAIN, [GROUND - 0.5, F1, W1]);
    let mut wing = Storey::new(WING, [GROUND - 0.5, F1, W1]);
    wing.seat = WING_SEAT;
    let [front, back, left, _] = &mut main.faces;
    front.door(cfg, DOOR, Head::Round).window(cfg, [11.6, 13.0, 9.0, 16.0], Head::Round, true);
    front.add([
        plate(cfg, -21.4, -16.8, 24.0, 33.4),
        gauge(cfg, -19.1, -0.4, 28.7, 1.9, 60.0),
        plate(cfg, 1.4, 5.0, 14.0, 34.0),
    ]);
    back.window(cfg, [-10.0, 13.0, 9.0, 16.0], Head::Cut, true).add([riser(cfg, 0.0, 8.0, 34.0), valve(cfg, v(0.0, -1.7, 15.0), 1.8, 1.4), riser(cfg, -18.4, 8.0, 34.0)]);
    let wheel = Gear { c: [11.6, 21.6], n: 14, a: 0.0 };
    back.add([wheel.solid(cfg, GEAR), wheel.next(-115.0, 8, 0.4).solid(cfg, GEAR), wheel.next(55.0, 8, 0.4).solid(cfg, GEAR)]);
    left.window(cfg, [-9.0, 13.0, 9.0, 16.0], Head::Cut, false);
    // train on the left wall: whatever turns it, it winds the doorman every morning
    let big = Gear { c: [8.4, 19.6], n: 18, a: 0.0 };
    let mid = big.next(-60.0, 8, 0.4);
    left.add([big.solid(cfg, GEAR), mid.solid(cfg, GEAR), big.next(75.0, 8, 0.4).solid(cfg, GEAR)]);

    let [front, back, _, right] = &mut wing.faces;
    front.add([plate(cfg, -11.0, -4.0, 26.0, 34.0), plate(cfg, 8.0, 12.0, 12.0, 34.0)]);
    back.porthole(cfg, -5.6, 23.0, 4.4).add([dial(cfg, 5.6, 24.0, 5.4, [120.0, 40.0]), plate(cfg, -9.0, 9.0, 8.4, 14.0)]);
    back.add([-5.0, 0.0, 5.0].map(|x| gauge(cfg, x, -0.4, 11.2, 2.0, 90.0 - 8.0 * x)));
    // workshop: a pipe with valves under two round windows
    right.porthole(cfg, -9.6, 25.0, 3.4).porthole(cfg, 9.6, 25.0, 3.4);
    let line = [v(-13.0, 0.3, 11.0), v(-11.0, -1.7, 11.0), v(11.0, -1.7, 11.0), v(13.0, 0.3, 11.0)];
    right.add([pipe(cfg, &line, 1.1, &[(1, 0.12), (1, 0.5), (1, 0.88)]), valve(cfg, v(-5.4, -1.7, 11.0), 1.9, 0.8), valve(cfg, v(5.4, -1.7, 11.0), 1.9, 0.8)]);
    let one = Gear { c: [0.0, 28.0], n: 8, a: 0.0 };
    right.add([one.solid(cfg, 1.4), one.next(-90.0, 8, 0.4).solid(cfg, 1.4)]);

    // neither shell reaches into the room or the seat of the other
    let (im, iw) = (main.inn(), wing.inn());
    let mut taken = seat_hole(im, F1, W1, SEAT);
    taken.push(bx(im[0], im[1], im[2], im[3], F1, W1 + 9.0));
    let shell = &(&main.solid(cfg) - &bx(iw[0], iw[1], iw[2], iw[3], F1, W1 + 9.0)) + &diff(&wing.solid(cfg), &taken);
    let shell = diff(&shell, &[bx(MAIN[1] - 4.0, MAIN[1] + 2.0, PASSAGE[0], PASSAGE[1], F1, F1 + 30.2)]);
    let salon = &union(&salon(cfg, im, rng)) ^ &main.space();
    let works = &union(&workshop(cfg, iw)) ^ &wing.space();
    let bore = cyl(GLASS[0], GLASS[1], F1, RI, 90.0, cfg.seg(128));
    let garden = garden_room(cfg).translate(GLASS[0], GLASS[1], 0.0);

    let keep = [
        [MAIN[0] - 0.6, WING[1] + 0.6, WING[2] - 0.6, MAIN[3] + 0.6],
        [MAIN[0] - 0.6, MAIN[1] + 0.6, MAIN[2] - 0.6, 4.0],
        [GLASS[0] - 11.0, GLASS[0] + 11.0, GLASS[1] - 8.0, 3.0],
        [GLASS[0] - 7.4, GLASS[0] + 7.4, GLASS[1] - RO - 2.8, 0.0],
        [-28.4, -2.6, -14.8, -5.0],
    ];
    let mut out = vec![shell, street(cfg, 3.0, 3.0, &[], &keep, rng)];
    // entrance: two steps with a rivet border; the doorman has come out to greet
    let (y, step) = (MAIN[2], F1 - 0.4);
    out.push(bx(-28.0, -3.0, y - 8.4, y + 0.5, GROUND - 0.5, step));
    out.push(bx(-27.4, -12.6, y - 2.8, y + 0.5, GROUND, F1));
    out.extend((0..7).map(|k| ball(cfg, -26.8 + 3.8 * k as f64, y - 7.6, step, 0.5, [1.0, 1.0, 0.7], 12)));
    out.push(doorman(cfg).translate(-8.2, y - 6.6, step));
    out.push(lamp(cfg, -33.2, -19.0, 28.0));
    out.push(vent(cfg, -24.0, -21.0, 7.4));
    out.push(vent(cfg, 0.0, LANE, 0.0));
    out.push(bx(GLASS[0] - 7.0, GLASS[0] + 7.0, GLASS[1] - RO - 2.4, GLASS[1] - RO + 2.0, GROUND - 0.5, step));
    // clockwork chicks walk to the garden in a row
    out.extend([[2.0, -19.0], [-4.4, -21.0]].map(|[x, y]| chick(cfg, true).rotate(0.0, 0.0, 78.0).translate(x, y, GROUND)));
    let solid = union(&[&union(&out) - &bore, garden, salon, works]);
    &solid ^ &bx(-37.9, 37.9, -37.9, 37.9, 0.0, 99.0)
}

/// Salon on the ground floor: stairs, fireplace, table with chairs, books.
fn salon(cfg: &Cfg, r: [f64; 4], rng: &mut Rng) -> Vec<Manifold> {
    let z = F1;
    let chair = |x: f64, y: f64, a: f64| capital::high_chair(cfg, 0.0, 0.0, z, 1.0).rotate(0.0, 0.0, a).translate(x, y, 0.0);
    let table = [[0.0, -0.3], [2.8, -0.3], [2.8, 0.6], [1.1, 1.8], [1.1, 4.4], [5.4, 7.8], [5.4, 8.8], [0.0, 8.8]];
    vec![
        inner(&leaf(cfg, 12.4, 29.6, Head::Round).translate(-11.2, 0.0, z - 0.2), "left", r),
        // stairs along the left wall, up toward the rear
        flight(24.0, 31.0, 11, 0.0, 6.4).rotate(0.0, 0.0, 90.0).translate(r[0] + 6.3, r[3] - 23.9, z),
        capital::hearth(cfg, -11.0, r[3], z, 1.0),
        capital::bookcase(cfg, -3.0, 7.6, r[3], z, 22.0, 1.0, 3.2, 4, rng),
        lathe(cfg, &table, -11.0, 13.0, z, 48),
        globe(cfg, -11.0, 13.0, z + 8.6, 1.9),
        chair(-18.8, 13.0, 0.0),
        chair(-3.6, 13.0, 180.0),
        chair(-11.0, 5.6, 90.0),
        // a chick for company
        chick(cfg, true).rotate(0.0, 0.0, 30.0).translate(-8.4, 14.8, z + 8.8),
    ]
}

/// Workshop: the covered project on its trolley, a bench with tools, a boiler.
fn workshop(cfg: &Cfg, r: [f64; 4]) -> Vec<Manifold> {
    let z = F1;
    let bench = [
        bx(r[1] - 6.0, r[1] + 0.5, 16.0, 30.0, z + 7.4, z + 8.8),
        bx(r[1] - 5.4, r[1] + 0.5, 16.8, 18.4, z - 0.3, z + 7.6),
        bx(r[1] - 5.4, r[1] + 0.5, 27.6, 29.2, z - 0.3, z + 7.6),
        chick(cfg, false).translate(r[1] - 3.0, 20.0, z + 8.8),
        Gear { c: [0.0, 0.0], n: 10, a: 0.0 }.solid(cfg, 1.2).scale(0.5, 0.9, 0.5).rotate(-90.0, 0.0, 0.0).translate(r[1] - 3.2, 26.0, z + 9.0),
        stool(cfg, r[1] - 8.6, 25.6, z, 5.2, 1.8),
    ];
    let mut out = vec![
        project(cfg).translate(19.6, 17.0, z),
        inner(&tool_board(cfg, 14.0, z + 26.0), "front", r),
        boiler(cfg, 15.0, r[3] - 3.6, z, 3.0, 17.0, 30.0),
        rod(v(15.0, r[3] - 3.6, z + 17.0), v(15.0, r[3] - 3.6, z + 24.0), 1.1, 20),
        rod(v(15.0, r[3] - 3.6, z + 24.0), v(15.0, r[3] + 1.0, z + 28.0), 1.1, 20),
        chest(cfg, r[1] - 3.2, 7.6, z, -90.0, 6.0, 4.4, 3.4),
    ];
    out.extend(bench);
    out
}

/// What the inventor does not want to be seen yet, 21 long, on a trolley: under the sheet sits something with a long neck and
/// folded wings; a jointed tail and two claws of brass have slipped out.
fn project(cfg: &Cfg) -> Manifold {
    let cone = |a: V3, b: V3, p: f64, q: f64| RoundCone(a, b, p, q);
    let mut o = vec![
        add(Ellipsoid(v(0.0, 0.0, 9.0), v(5.0, 6.4, 5.2), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 0.0, 5.0), v(6.2, 7.6, 2.6), M3::ID), 1.6),
        add(cone(v(0.0, -4.0, 11.0), v(0.0, -5.4, 17.0), 2.8, 1.9), 2.0),
        add(cone(v(0.0, -5.4, 17.4), v(0.0, -8.0, 16.6), 1.8, 1.2), 1.0),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(cone(v(3.4 * s, 1.0, 11.0), v(4.6 * s, 3.6, 15.4), 1.9, 1.0), 1.4));
    }
    // folds run down to the hem
    for k in 0..14 {
        let (s, c) = (2.0 * PI * (k as f64 + 0.5) / 14.0).sin_cos();
        o.push(sub(cone(v(4.6 * c, 5.8 * s, 9.6), v(7.0 * c, 8.4 * s, 3.4), 0.2, 0.7), 0.5));
    }
    let sheet = &rock(cfg, &o, 0.2) - &bx(-20.0, 20.0, -20.0, 20.0, -9.0, 3.6);
    let mut out = vec![sheet, bx(-5.6, 5.6, -7.6, 7.6, 2.2, 4.0)];
    for y in [-5.4, 5.4] {
        out.push(cyl_x(y, 1.5, 0.8, -5.8, 5.8, cfg.seg(16)));
        out.extend([-5.8, 4.6].map(|x| cyl_x(y, 1.5, 1.8, x, x + 1.2, cfg.seg(32))));
        out.push(bx(-1.0, 1.0, y - 0.9, y + 0.9, 1.0, 2.6));
    }
    // tail of jointed rings, claws on the edge of the trolley
    let tail = [v(0.0, 5.0, 5.0), v(0.6, 8.6, 5.0), v(2.8, 10.4, 4.4), v(5.4, 9.8, 4.6), v(6.6, 7.4, 5.8)];
    out.push(chain(&tail, &[1.5, 1.3, 1.1, 0.9, 0.7], 16));
    out.extend(tail[1..4].iter().zip([1.75, 1.55, 1.35]).map(|(p, r)| ball(cfg, p[0], p[1], p[2], r, [1.0; 3], 20)));
    for s in [-1.0, 1.0] {
        for d in [-0.95, 0.0, 0.95] {
            out.push(chain(&[v(2.8 * s, -5.6, 4.6), v(2.8 * s + d, -8.0, 4.7), v(2.8 * s + 1.3 * d, -8.6, 3.4)], &[0.9, 0.7, cfg.pick(0.4, 0.5)], 14));
        }
    }
    union(&out)
}

/// Round wall of the conservatory with its door, tall windows and what grows inside, on the origin.
fn garden_room(cfg: &Cfg) -> Manifold {
    let wall = &drum(cfg, RO, RI, F1, WG) - &round_seat(cfg, RI, WG);
    let frame = |o: [f64; 4], from: f64| union(&[outline(cfg, o, Head::Round, 1.5, -0.9, 2.0), studs(cfg, o, Head::Round, 0.75, from)]);
    let mut dress = vec![hoop(cfg, RO, 0.7, GROUND, F1 + 2.6), hoop(cfg, RO, 0.7, WG - 2.0, WG), on_drum(&frame(DOOR_GLASS, F1 + 4.0), RO, 0.0)];
    let mut holes = vec![on_drum(&outline(cfg, DOOR_GLASS, Head::Round, 0.0, -5.0, 6.0), RO, 0.0)];
    let mut bars = Vec::new();
    let w = [0.0, 10.6, 5.6, 20.4];
    let b = cfg.pick(0.45, 0.6);
    for a in [-94.0, -52.0, 52.0, 94.0] {
        dress.push(on_drum(&frame(w, 13.0), RO, a));
        holes.push(on_drum(&outline(cfg, w, Head::Round, 0.0, -5.0, 6.0), RO, a));
        let mut grid = vec![bx(-b, b, 0.8, 0.8 + 2.0 * b, w[1] - 0.4, w[1] + w[3] + 0.4)];
        grid.extend([6.0, 12.0].map(|z| bx(-3.3, 3.3, 0.8, 0.8 + 2.0 * b, w[1] + z - b, w[1] + z + b)));
        bars.push(on_drum(&union(&grid), RO, a));
    }
    let dress = &union(&dress) - &cyl(0.0, 0.0, F1, RI, 60.0, cfg.seg(128));
    let floor = cyl(0.0, 0.0, GROUND - 0.5, RO, F1 - GROUND + 0.5, cfg.seg(128));
    let ring = &cyl(0.0, 0.0, F1 - 0.3, 7.2, 2.0, cfg.seg(96)) - &cyl(0.0, 0.0, F1 - 1.0, 6.7, 4.0, cfg.seg(96));
    let mut out = vec![diff(&(&wall + &dress), &holes), &floor - &ring];
    out.extend(bars);

    // beds of flowers along the rear wall, a palm in a riveted tub
    let z = F1;
    let bed = &(&cyl(0.0, 0.0, z - 0.3, RI + 0.8, 3.7, cfg.seg(96)) - &cyl(0.0, 0.0, z - 1.0, RI - 3.4, 9.0, cfg.seg(96))) ^ &bx(-20.0, 20.0, 3.0, 20.0, 0.0, 99.0);
    out.push(bed);
    for (k, a) in [32.0_f64, 52.0, 72.0, 110.0, 130.0, 150.0].into_iter().enumerate() {
        let (x, y) = (8.1 * a.to_radians().cos(), 8.1 * a.to_radians().sin());
        let h = [5.6, 8.4, 6.6][k % 3];
        out.push(ball(cfg, x, y, z + 3.6, 1.5, [1.0, 1.0, 0.8], 16));
        out.push(rod(v(x, y, z + 3.0), v(0.94 * x, 0.94 * y, z + h), cfg.pick(0.5, 0.6), 12));
        out.push(ball(cfg, 0.94 * x, 0.94 * y, z + h + 0.5, 1.2, [1.0, 1.0, 0.75], 16));
    }
    out.push(lathe(cfg, &[[0.0, -0.3], [2.2, -0.3], [2.8, 4.0], [3.2, 4.2], [3.2, 5.0], [0.0, 5.0]], 0.0, 2.4, z, 40));
    let top = v(0.6, 1.8, z + 19.0);
    out.push(chain(&[v(0.0, 2.4, z + 4.0), v(-0.8, 2.6, z + 11.0), top], &[1.5, 1.1, 1.0], 20));
    out.extend([7.0, 9.6, 12.2, 14.8].map(|h| ball(cfg, -0.4, 2.45, z + h, 1.45, [1.0, 1.0, 0.45], 20)));
    for k in 0..7 {
        let (s, c) = (2.0 * PI * k as f64 / 7.0).sin_cos();
        let at = |d: f64, h: f64| top + v(d * c, d * s, h);
        out.push(chain(&[top, at(2.6, 2.0), at(5.0, 1.4), at(6.6, -1.4)], &[1.0, 0.95, 0.8, cfg.pick(0.45, 0.55)], 14));
    }
    out.push(ball(cfg, top[0], top[1], top[2], 1.5, [1.0; 3], 20));
    union(&out)
}

/// The glass dome: a copper ring, eight ribs and three hoops, open between them.
fn glass_dome(cfg: &Cfg) -> Manifold {
    let (r, h) = (RO - 0.4, 1.8);
    let z0 = WG + h;
    let base = &(&round_plug(cfg, RI, WG) + &cyl(0.0, 0.0, WG, RO, h, cfg.seg(128))) - &cyl(0.0, 0.0, WG - 5.0, RI - CLEAR - 1.7, 9.0, cfg.seg(128));
    let ribs: Vec<Manifold> = (0..8).map(|k| bx(-0.95, 0.95, 0.0, 30.0, -1.0, 40.0).rotate(0.0, 0.0, 45.0 * k as f64)).collect();
    let panes = [[1.8, 5.8], [7.2, 11.2]].map(|[a, b]| cyl(0.0, 0.0, a, 20.0, b - a, 32));
    let glass = &dome(cfg, r, 1.8, 8) - &diff(&union(&panes), &ribs);
    union(&[base, glass.translate(0.0, 0.0, z0), finial(cfg).translate(0.0, 0.0, z0 + dome_height(r))])
}

fn wing_cover(cfg: &Cfg, m: &Mansard) -> Manifold {
    let zt = m.top();
    let [curb, cut, bars] = skylight(cfg, 18.6, 15.0, zt, [6.4, 6.0], 9.0);
    let solid = m.solid(cfg, &[curb, chimney(cfg, [22.4, 24.6], 2.8, zt - 7.0, zt + 14.0, 7.0)]);
    union(&[diff(&solid, &[cut]), bars])
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(MAIN, [W1, F2, W2]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    // gears between two tall windows
    front.window(cfg, [-13.6, F2 + 8.0, 9.0, 17.0], Head::Round, true).window(cfg, [13.6, F2 + 8.0, 9.0, 17.0], Head::Round, true);
    let big = Gear { c: [0.0, F2 + 18.6], n: 12, a: 0.0 };
    front.add([big.solid(cfg, GEAR), big.next(-90.0, 8, 0.4).solid(cfg, GEAR)]);
    front.add([plate(cfg, -21.0, -18.4, F2 + 5.0, F2 + 27.0), plate(cfg, 18.8, 21.4, F2 + 5.0, F2 + 27.0)]);
    back.porthole(cfg, -12.0, F2 + 17.0, 5.0).porthole(cfg, 12.0, F2 + 17.0, 5.0);
    back.add([dial(cfg, 0.0, F2 + 18.0, 6.4, [60.0, 200.0]), plate(cfg, -8.0, 8.0, F2 + 4.6, F2 + 9.4), riser(cfg, 19.8, F2 + 4.6, W2 - 4.0)]);
    left.window(cfg, [0.0, F2 + 8.0, 10.0, 17.0], Head::Cut, true);
    let side = Gear { c: [-12.6, F2 + 17.0], n: 10, a: 0.0 };
    left.add([side.solid(cfg, GEAR), side.next(75.0, 8, 0.4).solid(cfg, GEAR), riser(cfg, 12.6, F2 + 5.0, W2 - 4.0)]);
    // the lower half of this wall is behind the roof of the wing
    right.porthole(cfg, -7.0, F2 + 21.4, 3.6).porthole(cfg, 7.0, F2 + 21.4, 3.6).add([gauge(cfg, 0.0, 0.0, F2 + 21.4, 2.6, 45.0)]);

    let z = F2;
    let (x0, y0, y1) = (inn[0], inn[2], inn[3]);
    let plan = Gear { c: [0.0, 0.0], n: 10, a: 0.0 }.solid(cfg, 0.6).scale(0.4, 1.0, 0.4).rotate(-90.0, 0.0, 0.0);
    let things = [
        capital::bed(-4.4, 4.4, -16.0, 0.4, z).translate(x0 + 7.0, y1, 0.0),
        chest(cfg, x0 + 7.0, y1 - 18.8, z, 0.0, 7.0, 4.4, 3.4),
        capital::bookcase(cfg, -8.0, 7.6, y1, z, 9.0, 1.0, 3.2, 2, rng),
        // drawing table with the plan of a gear and a lamp
        capital::table(cfg, -3.0, 13.0, z, 14.0, 8.0, 8.6),
        bx(-8.4, 0.4, 10.4, 15.6, z + 8.4, z + 9.2),
        plan.translate(-4.0, 13.0, z + 9.2),
        lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.6, 0.6], [0.6, 1.2], [0.6, 3.6], [1.7, 4.2], [1.0, 5.8], [0.0, 5.8]], 2.2, 14.8, z + 8.6, 24),
        capital::high_chair(cfg, 0.0, 0.0, z, 1.0).rotate(0.0, 0.0, 90.0).translate(-3.0, 5.4, 0.0),
        globe(cfg, x0 + 5.0, y0 + 5.0, z, 3.0),
        // shelf with the first chicks he built
        inner(&capital::shelf(-6.0, 6.0, 0.0, z + 9.0, 3.6, 1.0), "right", inn),
        inner(&union(&[-3.8, 0.0, 3.8].map(|x| chick(cfg, true).translate(x, -2.0, z + 10.0))), "right", inn),
        inner(&tool_board(cfg, 13.0, z + 26.0).translate(1.0, 0.0, 0.0), "front", inn),
    ];
    let hatch = |d: f64| bx(x0 + 0.6 - d, x0 + 7.4 + d, y0 + 9.6 - d, y0 + 16.4 + d, z - 0.35, z + 1.0);
    let fit = &union(&things) ^ &s.space();
    &union(&[s.solid(cfg), fit, seat_plate(inn, W1, SEAT)]) - &(&hatch(0.0) - &hatch(-0.6))
}

/// Copper roof with dormers on three sides; on its level top a small dome and an iron rail, and two chimneys.
fn main_cover(cfg: &Cfg, m: &Mansard) -> Manifold {
    let (ze, zt) = (m.eaves(), m.top());
    let c = [(MAIN[0] + MAIN[1]) / 2.0, (MAIN[2] + MAIN[3]) / 2.0];
    let on = |u: f64, face: &str| crate::kits::infernal::outer(&dormer(cfg, u, ze, 13.0), face, MAIN);
    let small = 5.2;
    let lantern = union(&[
        cyl(0.0, 0.0, -0.5, small + 0.6, 3.0, cfg.seg(64)),
        dome(cfg, small, 1.6, 8).translate(0.0, 0.0, 2.4),
        cyl(0.0, 0.0, 2.0, small - 0.4, 1.4, cfg.seg(48)),
        finial(cfg).translate(0.0, 0.0, 2.4 + dome_height(small)),
    ]);
    let mut more = vec![on(-11.0, "front"), on(11.0, "front"), on(0.0, "left"), on(-11.0, "back"), on(11.0, "back")];
    more.push(lantern.translate(c[0], c[1], zt));
    more.extend([-9.4, 9.4].map(|d| chimney(cfg, [c[0] + d, c[1]], 2.9, zt - 6.0, zt + 11.0, if d < 0.0 { 8.0 } else { 0.0 })));
    more.push(pipe(cfg, &[v(c[0] - 9.4, c[1] + 1.0, zt + 1.6), v(c[0] + 9.4, c[1] + 1.0, zt + 1.6)], 1.0, &[(0, 0.2), (0, 0.8)]));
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

    /// The sheet over the project, the tail and the claws are one body on the trolley, which fits between the walls.
    #[test]
    fn project_is_one_body() {
        for fdm in [false, true] {
            let m = project(&Cfg { draft: true, fdm, ..Cfg::default() });
            assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "fdm {fdm}");
            let b = crate::kits::village::bounds(&m);
            assert!(b[0] + 19.6 > 11.0 && b[3] + 19.6 < 28.0 && b[1] + 17.0 > 4.4 && b[4] + 17.0 < 30.0, "{b:.1?}");
        }
    }

    /// The conservatory keeps out of the salon and of the lane, and the wing's roof out of the upper floor.
    #[test]
    fn wings_fit() {
        let corner = [MAIN[1] - 2.4 - GLASS[0], MAIN[2] + 2.4 - GLASS[1]];
        assert!(corner[0].hypot(corner[1]) > RO + 0.5, "the drum reaches into the salon");
        assert!(GLASS[1] + RO < WING[2] + 2.4, "the drum reaches into the workshop");
        assert!(GLASS[1] - RO - 2.4 > LANE + 4.6, "the step lies in the lane");
        // the ring of the dome stands beside the foot of the upper floor
        let foot = [MAIN[1] + 0.84 - GLASS[0], MAIN[2] - 0.84 - GLASS[1]];
        assert!(foot[0].hypot(foot[1]) > RO + 0.2 + 0.1, "the dome touches the upper floor");
        assert!(workshop_roof().r[0] - MAIN[1] >= 1.4);
    }
}
