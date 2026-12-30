//! Piston and Pint Tavern (#1616), 3x2. Pieces: ground, upper, roof.
//!
//! Taproom with the organ that pours the ale, a bar and a stage for three mechanical musicians; stairs to the floor with the guest
//! rooms, which lifts off.
use crate::geom::v;
use crate::kits::capital::{bed, bench, shelf, table as board_table};
use crate::kits::cog::{gauge, pipe, plate, rivet, street, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{chimney, dormer, flight, lamp, partition, railing, riser, vent, Head, Mansard, Storey, GEAR, SEAT};
use crate::kits::cog_works::{legs, strut, trunk};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{ball, chest, filled, lathe, seat_plate, stool, table};
use crate::kits::village::{bx, chain, cyl, cyl_y, cylinder, diff, hull, rod, torus, union};
use crate::kits::village_base::barrel;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1); floor and wall head of the taproom, of the floor above.
const R: [f64; 4] = [-34.5, 34.5, -14.5, 21.5];
const F1: f64 = 3.4;
const W1: f64 = 38.4;
const F2: f64 = 39.8;
const W2: f64 = 73.4;
/// Stairs along the left wall: their edges in x, foot and head in y.
const STAIR: [f64; 4] = [-32.5, -26.6, -10.6, 17.6];
/// The well in the floor above them.
const WELL: [f64; 4] = [-32.1, -26.4, -5.4, 18.0];
/// Stage (x0, x1, front), its height; where the musicians stand.
const STAGE: [f64; 4] = [-25.0, 1.4, 8.6, 3.0];
const BAND: [f64; 3] = [-20.2, -11.6, -3.0];
/// The bar (x0, x1, y0, y1) and the drink organ behind it.
const BAR: [f64; 4] = [7.0, 28.0, 3.6, 7.0];
const ORGAN: [f64; 3] = [8.4, 30.4, 14.4];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1616);
    filled(vec![("ground", ground(cfg, &mut rng)), ("upper", upper(cfg)), ("roof", roof(cfg))])
}

/// Sign of the house, face-local, 23 high: a pint whose ale a piston presses down, its rod on the crank of a gear.
fn piston_sign(cfg: &Cfg) -> Manifold {
    let wheel = Gear { c: [0.0, 17.6], n: 10, a: 0.0 };
    let pin = [2.4, 19.0];
    let mut out = vec![
        wheel.solid(cfg, 1.4),
        // the pint: walls in section, a thick foot, the handle
        bx(-4.8, -3.5, -2.8, SINK, 0.0, 11.4),
        bx(3.5, 4.8, -2.8, SINK, 0.0, 11.4),
        bx(-5.2, 5.2, -3.2, SINK, 0.0, 1.8),
        bx(-3.6, 3.6, -1.0, SINK, 1.0, 11.0),
        bx(-3.6, 3.6, -1.9, SINK, 1.0, 5.4),
        &(&cyl_y(4.8, 5.8, 3.4, -2.2, SINK, cfg.seg(40)) - &cyl_y(4.8, 5.8, 2.0, -9.0, 9.0, cfg.seg(40))) ^ &bx(4.0, 12.0, -9.0, 9.0, 0.0, 12.0),
        // piston with two rings, its rod, the crank pin
        &bx(-3.6, 3.6, -2.6, SINK, 6.0, 9.6) - &union(&[bx(-3.6, 3.6, -9.0, -2.2, 6.9, 7.4), bx(-3.6, 3.6, -9.0, -2.2, 8.2, 8.7)]),
        strut([0.0, 9.0], pin, cfg.pick(0.7, 0.8), -3.0, -0.4),
        cyl_y(pin[0], pin[1], 1.2, -3.4, 0.0, 24),
        cyl_y(0.0, 9.4, 1.2, -3.2, 0.0, 24),
        // cylinder guides up to the gear
        bx(-4.8, -3.8, -1.2, SINK, 11.0, 14.6),
        bx(3.8, 4.8, -1.2, SINK, 11.0, 14.6),
    ];
    // bubbles in the ale
    out.extend([[-2.2, 2.8], [0.4, 3.6], [2.3, 2.6], [-0.8, 4.8], [1.8, 4.9]].map(|[x, z]| rivet(cfg, x, -1.9, z, cfg.pick(0.5, 0.6))));
    union(&out)
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F1, W1]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    front.door(cfg, [-4.0, F1, 14.0, 30.4], Head::Round);
    front.window(cfg, [-22.6, 12.0, 9.0, 15.0], Head::Round, true).window(cfg, [12.4, 12.0, 9.0, 15.0], Head::Round, true);
    front.add([riser(cfg, -14.6, 8.0, 34.0), piston_sign(cfg).translate(24.6, 0.0, 10.4), plate(cfg, 7.4, 17.4, 30.6, 35.0)]);
    back.porthole(cfg, -23.0, 22.0, 4.4).porthole(cfg, 23.0, 22.0, 4.4);
    let big = Gear { c: [-3.0, 24.0], n: 16, a: 0.0 };
    back.add([big.solid(cfg, GEAR), big.next(10.0, 8, 0.4).solid(cfg, GEAR), big.next(-120.0, 8, 0.4).solid(cfg, GEAR)]);
    // beer main with a valve for each barrel
    let main = [v(-31.0, 0.3, 9.0), v(-29.0, -1.7, 9.0), v(29.0, -1.7, 9.0), v(31.0, 0.3, 9.0)];
    back.add([pipe(cfg, &main, 1.1, &[(1, 0.12), (1, 0.37), (1, 0.63), (1, 0.88)])]);
    back.add([-15.0, 15.0].map(|x| valve(cfg, v(x, -1.7, 9.0), 1.8, 1.2)));
    // left: the foot of the stairs has its light; right: cellar hatch and a window
    left.porthole(cfg, 6.0, 25.0, 4.0).add([riser(cfg, -8.0, 8.0, 34.0), Gear { c: [-1.0, 14.6], n: 10, a: 0.0 }.solid(cfg, GEAR), plate(cfg, 5.0, 14.0, 8.0, 15.0)]);
    right.window(cfg, [0.0, 14.0, 9.0, 14.0], Head::Flat, false);
    right.add([plate(cfg, -13.6, -7.4, 8.0, 18.0), gauge(cfg, -10.5, -0.4, 13.0, 2.2, 60.0), riser(cfg, 10.0, 8.0, 34.0)]);

    let fit = &union(&taproom(cfg, inn)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 3.0, 2.0, &[], &keep, rng)];
    out.push(bx(-12.8, 4.8, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, F1 - 0.4));
    // benches before the windows, barrels, a lamp
    out.push(bench(cfg, -30.0, -17.0, -21.6, GROUND, 5.0, 3.6));
    out.extend([[30.6, -21.0, 2.9, 6.6], [24.4, -21.4, 2.7, 6.2]].map(|[x, y, r, h]| barrel(cfg, x, y, GROUND - 0.3, r, h)));
    out.push(lamp(cfg, 12.4, -21.6, 27.0));
    out.push(vent(cfg, -10.0, -22.4, 0.0));
    // a patron who has had enough: his hat and his mug on the bench
    out.push(mug(cfg).translate(-27.0, -21.6, GROUND + 5.0));
    out.push(lathe(cfg, &[[0.0, -0.2], [2.4, -0.2], [2.4, 0.5], [1.5, 0.7], [1.6, 3.2], [0.0, 3.2]], -20.4, -21.6, GROUND + 5.0, 28));
    &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 99.0)
}

/// Mug with foam on the origin.
fn mug(cfg: &Cfg) -> Manifold {
    let handle = torus(0.95, cfg.pick(0.35, 0.5), 10, cfg.seg(20)).rotate(90.0, 0.0, 0.0).translate(1.3, 0.0, 1.3);
    union(&[cyl(0.0, 0.0, -0.3, 1.2, 2.7, cfg.seg(24)), handle, ball(cfg, 0.2, 0.1, 2.4, 1.1, [1.0, 1.0, 0.6], 16)])
}

/// Mechanical musician on the origin, looking toward -Y: 0 drummer, 1 fiddler, 2 horn player.
fn musician(cfg: &Cfg, kind: usize) -> Manifold {
    let r = cfg.pick(0.9, 1.0);
    let arm = |s: f64, elbow: [f64; 3], hand: [f64; 3]| {
        let e = v(s * elbow[0], elbow[1], elbow[2]);
        let h = v(s * hand[0], hand[1], hand[2]);
        union(&[ball(cfg, 3.9 * s, 0.0, 17.0, 1.5, [1.0; 3], 24), chain(&[v(4.0 * s, 0.0, 16.8), e, h], &[r], 20), ball(cfg, h[0], h[1], h[2], 1.2, [1.0; 3], 20)])
    };
    let mut out = vec![legs(cfg), trunk(cfg, false, false, true)];
    match kind {
        0 => {
            // drum on its strap, two sticks
            out.push(lathe(cfg, &[[0.0, 8.0], [2.5, 8.0], [2.9, 8.5], [2.9, 9.1], [2.6, 9.4], [2.6, 11.4], [2.9, 11.7], [2.9, 12.3], [0.0, 12.3]], 0.0, -4.6, 0.0, 36));
            for s in [-1.0, 1.0] {
                out.push(arm(s, [4.7, -1.6, 13.4], [3.3, -4.0, 14.4]));
                out.push(chain(&[v(3.4 * s, -4.0, 14.4), v(1.0 * s, -5.0, 12.4)], &[cfg.pick(0.45, 0.55), 0.7], 12));
            }
        }
        1 => {
            // fiddle under the chin, the bow across it
            out.push(arm(1.0, [4.7, -2.6, 14.6], [3.6, -5.2, 17.4]));
            out.push(arm(-1.0, [4.7, -2.0, 13.4], [2.6, -5.0, 14.4]));
            let body = union(&[ball(cfg, 0.0, 0.0, 0.0, 1.9, [1.0, 0.45, 1.0], 28), ball(cfg, 0.0, 0.0, 2.3, 1.5, [1.0, 0.5, 1.0], 24), rod(v(0.0, 0.0, 2.0), v(0.0, 0.0, 6.4), cfg.pick(0.55, 0.65), 12)]);
            out.push(body.rotate(0.0, 62.0, 0.0).translate(-1.4, -3.9, 15.2));
            out.push(rod(v(-3.0, -5.1, 14.2), v(2.6, -5.1, 19.6), cfg.pick(0.42, 0.55), 12));
        }
        _ => {
            for s in [-1.0, 1.0] {
                out.push(arm(s, [4.6, -2.4, 15.0], [1.5, -5.0, 19.6]));
            }
            let horn = union(&[rod(v(0.0, 0.0, 0.0), v(0.0, 0.0, 5.4), 0.85, 20), cylinder(3.6, 0.85, 2.6, cfg.seg(32)).translate(0.0, 0.0, 5.0), torus(2.6, cfg.pick(0.35, 0.5), 12, cfg.seg(32)).translate(0.0, 0.0, 8.6)]);
            out.push(horn.rotate(84.0, 0.0, 0.0).translate(0.0, -1.8, 20.6));
        }
    }
    union(&out)
}

/// The organ that pours: nine pipes on a wind chest, keys in two rows, four spouts over a drip shelf.
fn organ(cfg: &Cfg, inn: [f64; 4]) -> Manifold {
    let [x0, x1, y0] = ORGAN;
    let z = F1;
    let xm = (x0 + x1) / 2.0;
    let mut out = vec![
        bx(x0, x1, y0, inn[3] + 0.4, z - 0.4, z + 6.0),
        bx(x0, x1, y0 + 1.8, inn[3] + 0.4, z + 5.9, z + 12.0),
        bx(x0 - 0.5, x1 + 0.5, y0 + 1.4, inn[3] + 0.4, z + 11.0, z + 13.0),
        plate(cfg, x0 + 0.6, x1 - 0.6, z + 0.8, z + 4.6).translate(0.0, y0, 0.0),
    ];
    for k in 0..9 {
        let x = xm + 2.35 * (k as f64 - 4.0);
        let top = z + 18.0 + 2.9 * (k as f64 - 4.0).abs();
        let r = 1.0;
        let y = y0 + 3.4;
        let tube = &cyl(x, y, z + 12.0, r, top - z - 12.0, cfg.seg(24)) - &cyl(x, y, top - 1.6, r - cfg.pick(0.4, 0.55), 3.0, 16);
        // mouth of the pipe
        out.push(&tube - &hull(&[bx(x - 0.55, x + 0.55, y - 2.0, y - 0.5, z + 14.6, z + 15.2), bx(x - 0.1, x + 0.1, y - 2.0, y - 0.5, z + 15.7, z + 15.8)]));
    }
    // rail that holds the pipes, scrolls of brass at its ends
    out.push(bx(xm - 10.6, xm + 10.6, y0 + 3.6, inn[3] + 0.4, z + 16.4, z + 17.6));
    // keys, spouts with their mugs, stops with gauges
    let n = cfg.pick(12.0, 8.0) as usize;
    out.extend((0..n).map(|k| x0 + 3.0 + (x1 - x0 - 6.0) * (k as f64 + 0.5) / n as f64).map(|x| bx(x - 0.45, x + 0.45, y0 + 0.6, y0 + 2.0, z + 5.8, z + 6.0 + cfg.pick(0.7, 0.9))));
    for k in 0..4 {
        let x = x0 + 3.4 + 5.06 * k as f64;
        out.push(chain(&[v(x, y0 + 2.4, z + 9.4), v(x, y0 + 0.4, z + 9.4), v(x, y0 - 0.2, z + 8.0)], &[0.75], 16));
        out.push(chain(&[v(x, y0 + 0.8, z + 9.6), v(x, y0 + 0.6, z + 11.4)], &[0.6, 0.75], 12));
    }
    out.extend([-1.0, 1.0].map(|s| gauge(cfg, xm + 9.4 * s, y0 + 1.8, z + 9.0 - 0.0, 1.5, 90.0 - 40.0 * s)));
    union(&out)
}

fn taproom(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F1;
    let [x0, x1, y0, y1] = STAIR;
    let mut out = vec![flight(y1 - y0, F2 - F1, 12, -x1, -x0).rotate(0.0, 0.0, 90.0).translate(0.0, y0, z)];
    let slope = (F2 - F1) / (y1 - y0);
    let rail: Vec<[f64; 3]> = (0..4).map(|k| y0 + 1.4 + 6.0 * k as f64).map(|y| [x1 - 0.9, y, z + (y - y0) * slope + 0.6]).collect();
    out.push(railing(cfg, &rail, 7.6));
    // stage with footlights, the band
    let [s0, s1, sy, sh] = STAGE;
    out.push(bx(s0, s1, sy, inn[3] + 0.4, z - 0.4, z + sh));
    out.push(bx(s0 - 0.4, s1 + 0.4, sy - 0.5, sy + 0.6, z + sh - 1.2, z + sh));
    out.extend([-22.0, -17.0, -12.0, -7.0, -2.0].map(|x| ball(cfg, x, sy + 0.2, z + sh, 0.9, [1.0; 3], 16)));
    out.extend(BAND.iter().enumerate().map(|(k, x)| musician(cfg, k).translate(*x, 14.8, z + sh)));
    // organ, bar with a brass foot rail, mugs, stools before it
    out.push(organ(cfg, inn));
    let b = BAR;
    out.push(bx(b[0] + 0.6, b[1], b[2] + 0.6, b[3], z - 0.4, z + 8.4));
    out.push(bx(b[0], b[1] + 0.2, b[2], b[3] + 0.4, z + 8.0, z + 9.2));
    out.push(plate(cfg, b[0] + 1.6, b[1] - 1.0, z + 1.0, z + 6.6).translate(0.0, b[2] + 0.6, 0.0));
    out.extend([[9.6, 5.0], [14.0, 5.6], [23.4, 5.2], [26.0, 4.8]].map(|[x, y]| mug(cfg).translate(x, y, z + 9.2)));
    out.push(ball(cfg, 18.8, 5.4, z + 9.0, 1.7, [1.0, 1.0, 0.8], 24));
    out.extend([9.4, 15.0, 20.6, 26.2].map(|x| stool(cfg, x, 0.6, z, 5.8, 1.7)));
    // tables
    for (x, y, r) in [(-18.6, -4.2, 4.0), (12.0, -7.4, 3.6), (24.6, -7.4, 3.6)] {
        out.push(table(cfg, x, y, z, r, 8.0));
        out.push(mug(cfg).translate(x - 1.4, y - 1.7, z + 8.0));
    }
    out.extend([[-12.8, -5.0], [-19.4, 1.8], [18.2, -8.0]].map(|[x, y]| stool(cfg, x, y, z, 5.0, 1.8)));
    // shelf with bottles on the right wall
    out.push(inner(&crate::kits::cog_works::flask_shelf(cfg, 10.6, 9.0, z + 20.0, 1), "right", inn));
    out
}

fn upper(cfg: &Cfg) -> Manifold {
    let mut s = Storey::new(R, [W1, F2, W2]);
    let inn = s.inn();
    let z = F2;
    let [front, back, left, right] = &mut s.faces;
    for x in [-23.0, 0.0, 23.0] {
        front.window(cfg, [x, z + 9.0, 8.0, 14.0], Head::Cut, true);
    }
    front.add([-11.5, 11.5].map(|x| Gear { c: [x, z + 20.0], n: 12, a: 3.0 * x }.solid(cfg, GEAR)));
    front.add([-11.5, 11.5].map(|x| plate(cfg, x - 4.0, x + 4.0, z + 4.6, z + 9.6)));
    back.porthole(cfg, -20.0, z + 17.0, 4.4).porthole(cfg, 4.0, z + 17.0, 4.4).porthole(cfg, 23.0, z + 17.0, 4.4);
    back.add([-8.0, 13.6].map(|x| riser(cfg, x, z + 4.6, W2 - 4.0)));
    left.porthole(cfg, 0.0, z + 17.0, 4.4).add([riser(cfg, -10.4, z + 4.6, W2 - 4.0), Gear { c: [10.2, z + 17.0], n: 8, a: 0.0 }.solid(cfg, GEAR)]);
    right.window(cfg, [-4.0, z + 10.0, 8.0, 14.0], Head::Round, false).add([riser(cfg, 10.4, z + 4.6, W2 - 4.0), plate(cfg, 3.0, 8.0, z + 14.0, z + 22.0)]);

    // guest rooms at the rear, the hall with the well of the stairs before them
    let top = W2 - SEAT;
    let doors = [-3.0, 19.0].map(|x| bx(x - 5.4, x + 5.4, 0.0, 9.0, z, z + 29.0));
    let walls = union(&[partition(cfg, [-15.4, 33.0, 3.6, 5.6], z - 0.4, top), partition(cfg, [-15.4, -13.4, 4.0, 20.3], z - 0.4, top), partition(cfg, [6.6, 8.6, 4.0, 20.3], z - 0.4, top)]);
    let rails = [[WELL[1] + 1.0, 11.4, z], [WELL[1] + 1.0, 3.0, z], [WELL[1] + 1.0, WELL[2] - 1.0, z], [inn[0] + 0.4, WELL[2] - 1.0, z]];
    let y1 = inn[3];
    let things = [
        diff(&walls, &doors),
        railing(cfg, &rails, 8.6),
        bed(-3.2, 3.2, -7.4, 7.4, z).rotate(0.0, 0.0, 90.0).translate(-3.4, y1 - 2.9, 0.0),
        chest(cfg, -10.6, 8.6, z, 90.0, 5.0, 3.8, 2.8),
        shelf(-1.0, 5.0, y1, z + 12.0, 2.6, 1.0),
        ball(cfg, 1.0, y1 - 1.4, z + 14.0, 1.1, [1.0; 3], 16),
        bed(-3.2, 3.2, -7.4, 7.4, z).rotate(0.0, 0.0, 90.0).translate(23.6, y1 - 2.9, 0.0),
        board_table(cfg, 11.6, y1 - 2.4, z, 4.4, 4.4, 7.4),
        mug(cfg).translate(11.6, y1 - 2.4, z + 7.4),
        chest(cfg, 29.4, 8.4, z, 90.0, 5.0, 3.8, 2.8),
        // hall: card table, stove with its pipe, a bench under the window
        table(cfg, 13.0, -5.0, z, 4.0, 7.6),
        stool(cfg, 19.0, -6.0, z, 4.8, 1.8),
        stool(cfg, 9.0, 0.4, z, 4.8, 1.8),
        stool(cfg, 7.4, -7.4, z, 4.8, 1.8),
        crate::kits::cog::boiler(cfg, 27.8, -2.0, z, 2.9, 15.0, 0.0),
        pipe(cfg, &[v(27.8, -2.0, z + 15.0), v(27.8, -2.0, z + 23.0), v(33.0, -2.0, z + 27.0)], 1.1, &[(0, 0.6)]),
        bench(cfg, -16.0, -4.0, inn[2] + 1.8, z, 5.0, 3.4),
    ];
    let fit = &union(&things) ^ &s.space();
    let floor = &(&s.solid(cfg) + &seat_plate(inn, W1, SEAT)) - &bx(WELL[0], WELL[1], WELL[2], WELL[3], W1 - 9.0, F2 + 0.01);
    &floor + &fit
}

/// Hipped roof with dormers, two chimneys, and the pipes of the organ's lowest notes.
fn roof(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W2, 13.0, 11.4);
    let (ze, zt) = (m.eaves(), m.top());
    let cy = (R[2] + R[3]) / 2.0;
    let mut more: Vec<Manifold> = [-22.0, 0.0, 22.0].map(|u| outer(&dormer(cfg, u, ze, 12.0), "front", R)).to_vec();
    more.extend([-12.0, 12.0].map(|u| outer(&dormer(cfg, u, ze, 12.0), "back", R)));
    more.push(chimney(cfg, [-18.0, cy], 3.0, zt - 4.0, zt + 15.0, 8.0));
    more.push(chimney(cfg, [18.0, cy], 3.0, zt - 4.0, zt + 13.0, 0.0));
    for (k, h) in [12.0, 16.0, 20.0, 16.0, 12.0].into_iter().enumerate() {
        let x = -7.2 + 3.6 * k as f64;
        let tube = [[0.0, -1.0], [1.7, -1.0], [1.7, 0.6], [1.2, 1.2], [1.2, h - 1.6], [2.0, h], [2.0, h + 0.8], [0.0, h + 0.8]];
        more.push(&lathe(cfg, &tube, x, cy, zt, 32) - &cyl(x, cy, zt + h - 1.4, cfg.pick(1.0, 0.8), 9.0, 24));
    }
    more.push(bx(-9.4, 9.4, cy - 2.2, cy + 2.2, zt - 0.4, zt + 1.6));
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

    /// The stairs end inside of the well, the band stands between them and the organ.
    #[test]
    fn taproom_has_room() {
        assert!(STAIR[1] <= WELL[1] - 0.1 && STAIR[3] <= WELL[3]);
        assert!(BAND[0] - 5.9 > STAIR[1] && BAND[2] + 5.9 < ORGAN[0]);
        assert!(BAND.windows(2).all(|p| p[1] - p[0] > 8.0));
        assert!(F1 + STAGE[3] + 27.4 < W1 - SEAT - 0.4 && F1 + 18.0 + 11.6 < W1 - SEAT - 0.4);
        assert!(ORGAN[2] - BAR[3] > 6.0, "no room behind the bar");
    }

    /// Each part of the furniture that is modeled here is one body.
    #[test]
    fn small_parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let wall = bx(-9.0, 9.0, 0.0, 2.4, -1.0, 26.0);
            let parts = [("mug", mug(cfg)), ("sign", &piston_sign(cfg) + &wall), ("drummer", musician(cfg, 0)), ("fiddler", musician(cfg, 1)), ("horn", musician(cfg, 2)), ("organ", organ(cfg, [-32.1, 32.1, -12.1, 19.1]))];
            for (name, m) in parts {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}");
            }
        }
    }
}
