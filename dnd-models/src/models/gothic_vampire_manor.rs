//! Haunted Gothic Town (#141), batch 2: Vampire's Manor (#145), 3x3. Decaying manor on a raised crypt. A steep stair between
//! gargoyles climbs to a pointed porch; behind it the great hall with a long table, portraits and a stair to a gallery; at
//! the right a library under its own roof. The hall lifts off the crypt, where the lord's coffin stands open on its steps.
//!
//! Units mm, Z up, front = -Y. Prints: crypt (with plate and yard), hall (floor, walls, porch), roof, roof_wing (lifts off
//! after the roof).
use crate::geom::v;
use crate::kits::capital::{bench, bookcase, chest, hearth, high_chair, relief, shelf, stool, table};
use crate::kits::gothic::{
    Coffin, Roof, Wear, ZF, ZG, bare_tree, boarded, candelabrum, cobweb, coffin, dead_ivy, doorway, fence, gargoyle, gate,
    grave, party_wall, portrait, shut_shutters, shutter, stair, stone, stone_skin, storey, warped_timber, wet_plate, window,
};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin_props::skull;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, cyl, cyl_y, diff, hull, prism, sphere, union};
use crate::kits::village_arch::column;
use crate::kits::village_walls::{floorboards, lip_frame, opening_dress, pointed_shape, roof_rows, slope_xf};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Main block and wing [x0, x1, y0, y1]. They share the wall between x = 4.6 and x = 7.
const RA: [f64; 4] = [-33.0, 7.0, -12.0, 34.0];
const RB: [f64; 4] = [4.6, 31.0, -6.0, 34.0];
/// Top of the crypt, floor of the hall, top of its stone part, wall heads.
const Z1: f64 = 20.0;
const ZH: f64 = 22.0;
const ZS: f64 = 45.0;
const HEAD_A: f64 = 67.0;
const HEAD_B: f64 = 56.0;
/// Middle of the front of the main block and of the wing.
const XA: f64 = (RA[0] + RA[1]) / 2.0;
const XB: f64 = (RB[0] + RB[1]) / 2.0;
/// Middle of the long sides.
const YA: f64 = (RA[2] + RA[3]) / 2.0;
const YB: f64 = (RB[2] + RB[3]) / 2.0;
/// Way of the crypt stair through the floor of the hall [x0, x1, y0, y1].
const HATCH: [f64; 4] = [RA[0] + T, -23.4, -5.0, 13.3];
/// Front and top of the gallery.
const YG: f64 = 23.0;
const ZGAL: f64 = 38.0;
/// How far the porch stands out from the front, with its buttresses.
const PORCH: f64 = 8.0;
const LANDING: f64 = 10.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(145);
    let rng = &mut rng;
    let crypt = crypt(cfg, rng);
    let hall = hall(cfg, rng);
    let main = Roof {
        r: RA,
        z: HEAD_A,
        pitch: 55.0,
        sag: 2.6,
        over: [1.2, 1.2],
        gable: "timber",
        window: Some(window(0.0, HEAD_A + 6.0, 5.6, 12.0)),
        stack: Some([-9.6, 12.0, 6.0]),
        lost: &[
            [1.0, -14.0, 3.0, 5.0],
            [1.0, -2.0, 7.0, 4.4],
            [1.0, 13.0, 2.0, 5.2],
            [-1.0, -15.0, 6.0, 5.0],
            [-1.0, -6.0, 2.0, 4.4],
            [-1.0, 2.0, 9.0, 5.0],
            [-1.0, 17.0, 4.0, 4.0],
        ],
    };
    let roof = &main.build(cfg, rng) + &main.cresting(cfg, rng);
    let side = Roof {
        r: RB,
        z: HEAD_B,
        pitch: 50.0,
        sag: 1.8,
        over: [1.2, 1.2],
        gable: "timber",
        window: Some(window(0.0, HEAD_B + 4.0, 4.6, 9.0)),
        stack: Some([4.4, 11.0, 5.2]),
        lost: &[[1.0, -12.0, 2.0, 4.4], [1.0, -4.0, 5.0, 5.0], [1.0, 3.0, 1.0, 4.0], [-1.0, -8.0, 5.0, 4.4], [-1.0, 6.0, 4.0, 5.0]],
    };
    // the side toward the main block ends short of its wall
    let wing = &side.build(cfg, rng) + &side.cresting(cfg, rng);
    let wing = &wing - &bx(-60.0, RA[1] + 0.8, -60.0, 60.0, 0.0, 200.0);
    filled(vec![("crypt", crypt), ("hall", hall), ("roof", roof), ("roof_wing", wing)])
}

fn crack(u: f64, z: f64, s: f64) -> Wear {
    Wear::Crack(vec![[u, z], [u + s * 1.4, z - 3.2], [u - s * 0.5, z - 6.2], [u + s * 0.9, z - 9.6]])
}

fn lath(u: f64, z: f64) -> Wear {
    Wear::Lath(vec![[u - 2.4, z - 2.6], [u + 1.0, z - 3.2], [u + 2.6, z - 0.4], [u + 1.2, z + 2.8], [u - 2.0, z + 2.0]])
}

/// Face of the main block (a) or of the wing.
fn on(m: &Manifold, a: bool, face: &str) -> Manifold {
    let r = if a { RA } else { RB };
    face_xf(m, face, r[0], r[1], r[2], r[3])
}

/// Onto the inner side of a wall of the rectangle r, seen from the room.
fn within(m: &Manifold, r: [f64; 4], wall: &str) -> Manifold {
    let [x0, x1, y0, y1] = r;
    match wall {
        "front" => face_xf(m, "back", x0, x1, y0, y0 + T),
        "back" => face_xf(m, "front", x0, x1, y1 - T, y1),
        "left" => face_xf(m, "right", x0, x0 + T, y0, y1),
        _ => face_xf(m, "left", x1 - T, x1, y0, y1),
    }
}

fn crypt(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let low = |u: f64| window(u, 7.6, 3.8, 8.0);
    let ops_a = [("left", vec![low(-16.0), low(-7.0)]), ("back", vec![low(-11.0), low(1.0)]), ("front", vec![low(-15.6), low(15.6)])];
    let ops_b = [("right", vec![low(-10.5)]), ("back", vec![low(-2.0)]), ("front", vec![low(4.0)])];
    let wear_a = [("left", vec![crack(14.0, 19.0, 1.0)]), ("back", vec![crack(10.0, 18.0, -1.0)])];
    let wear_b = [("right", vec![crack(0.0, 19.0, 1.0)]), ("front", vec![crack(-3.0, 18.0, 1.0)])];
    let a = storey(cfg, RA, [1.4, Z1, ZF], &ops_a, &wear_a, "stone", &stone_skin(cfg, 1.5, Z1), rng);
    let b = storey(cfg, RB, [1.4, Z1, ZF], &ops_b, &wear_b, "stone", &stone_skin(cfg, 1.5, Z1), rng);
    // way to the tombs under the wing; the lips of the hall hang above it
    let shell = party_wall(cfg, (&a, RA, Z1), (&b, RB, Z1), &doorway(9.0, ZF, 7.0, 12.2));
    let mut joints = flag_joints(cfg, RA[0] + T, RA[1] - T, RA[2] + T, RA[3] - T, ZF, rng, 5.8, &[]);
    joints.extend(flag_joints(cfg, RB[0] + T, RB[1] - T, RB[2] + T, RB[3] - T, ZF, rng, 5.8, &[]));
    let mut parts = vec![
        wet_plate(cfg, 1.5 * G, 1.5 * G, rng, &[RA, RB, [XA - 11.0, XA + 11.0, -36.0, -11.0]], &[[-31.0, -22.0, 3.6], [6.0, -20.0, 3.0], [35.0, 6.0, 2.4]], 26),
        diff(&shell, &joints),
        front_stair(cfg, rng),
        // stair from the hall
        stair(RA[0] + T - 0.1, HATCH[1] - 0.2, [-7.0, ZF], [13.0, Z1 - 0.6], 9),
    ];
    parts.extend(tomb(cfg));
    parts.extend(yard(cfg, rng));
    parts.push(on(&dead_ivy(cfg, &[[5.0, 2.0], [6.4, 7.0], [4.6, 12.0], [6.0, 18.0]], rng), true, "left"));
    parts.push(on(&dead_ivy(cfg, &[[16.0, 2.0], [14.6, 8.0], [16.2, 13.0], [15.0, 18.0]], rng), true, "back"));
    parts.push(on(&dead_ivy(cfg, &[[15.0, 2.0], [16.2, 8.0], [14.6, 13.0], [15.8, 18.0]], rng), false, "right"));
    union(&parts)
}

/// Podium of the porch, the steps up to it between two walls, a gargoyle at the foot of each.
fn front_stair(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (yf, w) = (RA[2] - LANDING, 11.4);
    let podium = bx(XA - w, XA + w, yf, RA[2] + 0.2, 1.2, Z1);
    let faced = |l: f64, rng: &mut Rng| stone(cfg, l, 1.5, Z1, rng, 0);
    // the sides are short: no quoins to meet at the house
    let sides = ["left", "right"].map(|face| {
        let m = faced(LANDING, rng);
        let m = &m ^ &bx(-LANDING / 2.0 - 1.0, LANDING / 2.0 + 1.0, -2.0, 1.0, 0.0, Z1);
        face_xf(&m, face, XA - w, XA + w, yf, RA[2])
    });
    let front = face_xf(&faced(2.0 * w, rng), "front", XA - w, XA + w, yf, RA[2]);
    let (n, y0) = (7, yf - 14.0);
    let rise = (ZH - ZG) / (n + 1) as f64;
    let steps = stair(XA - 6.4, XA + 6.4, [y0, ZG], [yf + 0.2, ZH - rise], n);
    let mut parts = vec![podium, front, steps];
    parts.extend(sides);
    let slope = (ZH - rise - ZG) / (yf - y0);
    for s in [-1.0, 1.0] {
        let x = XA + s * 7.3;
        let (za, zb) = (ZG + 3.4, ZG + 3.4 + slope * (yf - y0 - 3.0));
        let string = prism(&[[y0 + 3.0, 1.2], [yf + 0.2, 1.2], [yf + 0.2, zb.min(Z1)], [yf - 0.6, zb.min(Z1)], [y0 + 3.0, za]], x - 1.0, x + 1.0);
        parts.push(string);
        // pier under the gargoyle
        parts.push(bx(x - 2.1, x + 2.1, y0 - 0.4, y0 + 3.8, 1.2, ZG + 6.0));
        parts.push(hull(&[
            bx(x - 2.1, x + 2.1, y0 - 0.4, y0 + 3.8, ZG + 5.4, ZG + 5.5),
            bx(x - 2.7, x + 2.7, y0 - 1.0, y0 + 4.4, ZG + 6.1, ZG + 6.9),
        ]));
        parts.push(gargoyle(cfg, 1.0).rotate(0.0, 0.0, s * 12.0).translate(x, y0 + 1.8, ZG + 6.9));
    }
    union(&parts)
}

/// The lord asleep in his open coffin, the lid beside it; pillars, candles, the family's coffins under the wing.
fn tomb(cfg: &Cfg) -> Vec<Manifold> {
    let (x, y) = (-9.6, 4.0);
    let (l, w, h) = (23.0, 8.6, 5.2);
    let top = ZF + 2.6;
    let mut out = vec![
        bx(x - 7.6, x + 7.6, y - 3.4, y + l + 1.8, ZF - 0.2, ZF + 1.3),
        bx(x - 5.8, x + 5.8, y - 1.6, y + l + 0.6, ZF - 0.2, top),
        coffin(cfg, l, w, h, Coffin::Open).translate(x, y, top - 0.1),
        // the lid stands against the steps
        coffin(cfg, l, w, 0.2, Coffin::Done).rotate(0.0, 58.0, 0.0).translate(x + 7.2, y - 0.6, ZF + 3.7),
    ];
    // sleeper: head, body under a cloak, crossed arms, shoes
    let t = top + cfg.pick(0.9, 1.2);
    let ball = |dx: f64, dy: f64, z: f64, r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(x + dx, y + dy, t + z);
    out.push(hull(&[ball(0.0, 19.6, 0.4, [1.9, 1.6, 0.8]), ball(0.0, 20.0, 0.6, [1.5, 1.3, 0.9])]));
    out.push(ball(0.0, 19.2, 1.7, [1.25, 1.45, 1.25]));
    out.push(hull(&[ball(0.0, 16.0, 0.7, [2.7, 1.2, 1.5]), ball(0.0, 10.0, 0.6, [2.1, 1.6, 1.4])]));
    out.push(hull(&[ball(0.0, 10.0, 0.6, [2.1, 1.6, 1.4]), ball(0.0, 3.0, 0.4, [1.6, 1.0, 1.1])]));
    for s in [-1.0, 1.0] {
        out.push(hull(&[ball(s * 2.6, 14.6, 1.2, [0.7, 0.8, 0.8]), ball(-s * 0.9, 13.4 + s * 0.5, 2.3, [0.6, 0.6, 0.6])]));
        // high collar
        out.push(hull(&[ball(s * 1.0, 17.2, 1.2, [0.5, 0.5, 0.8]), ball(s * 1.9, 18.6, 1.6, [0.45, 0.6, 1.0])]));
        out.push(ball(s * 0.8, 2.6, 1.0, [0.65, 0.7, 1.3]));
        out.push(candelabrum(cfg, 9.0).translate(x + s * 6.9, y - 5.0, ZF));
    }
    for [cx, cy] in [[-18.6, -4.4], [-1.5, -4.4], [-18.6, 23.4]] {
        out.push(column(cfg, cx, cy, ZF - 0.1, Z1 - 0.3, 1.7, 1.2));
    }
    // skulls on a ledge along the back wall
    let yw = RA[3] - T;
    out.push(shelf(-29.0, -17.0, yw, 12.0, 2.8, 1.0));
    out.extend([(-27.4, 8.0), (-24.4, -14.0), (-21.4, 22.0), (-18.6, 0.0)].map(|(x, a)| skull(x, yw - 1.5, 12.9, 0.95, a)));
    // under the wing: coffins on ledges, one above the other
    let x = 23.6;
    for (z, h) in [(ZF - 0.2, 3.4), (ZF + 7.4, 3.6)] {
        out.push(coffin(cfg, 20.0, 7.2, h, Coffin::Done).translate(x, 7.0, z + 0.9));
        if z > ZF {
            let k = x - 3.0;
            // ledge on two brackets out of the wall
            let side = [[k, z], [RB[1] - T + 0.2, z], [RB[1] - T + 0.2, z + 1.2], [k, z + 1.2]];
            out.push(relief(&side, -6.0, 28.0));
            let bracket = [[RB[1] - T + 0.2, z - 6.0], [RB[1] - T + 0.2, z + 0.2], [RB[1] - T - 6.0, z + 0.2]];
            out.extend([8.0, 25.0].map(|y| relief(&bracket, 1.0 - y, y + 1.0)));
        } else {
            out.push(bx(x - 4.0, x + 4.0, 6.4, 27.6, ZF - 0.2, ZF + 1.0));
        }
    }
    out.push(chest(cfg, 9.0, 14.4, 27.6, 31.4, ZF, 3.6));
    out.push(cobweb(cfg, v(10.0, 30.0, ZF + 11.0), &[v(6.9, 27.0, ZF + 12.4), v(6.9, 28.0, ZF + 8.0), v(9.0, 31.7, ZF + 7.6), v(12.6, 31.7, ZF + 12.6)]));
    out
}

/// Railing and gate along the street, the family's graves, a dead tree.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let e = 1.5 * G - 1.4;
    let along = |m: Manifold, x: f64, y: f64| m.rotate(0.0, 0.0, 90.0).translate(x, y, 0.0);
    let mut out = vec![
        fence(cfg, -e, XA - 11.6, ZG, 12.0).translate(0.0, -e, 0.0),
        fence(cfg, XA + 11.6, 12.0, ZG, 12.0).translate(0.0, -e, 0.0),
        fence(cfg, 11.0, e, ZG, 12.0).translate(0.0, -e, 0.0),
        along(fence(cfg, -e, -14.0, ZG, 12.0), e, 0.0),
        along(gate(cfg, 8.4, ZG, 12.0), e, -14.2),
        along(fence(cfg, -6.0, 5.0, ZG, 12.0), e, 0.0),
        along(fence(cfg, -e, -15.0, ZG, 12.0), -e, 0.0),
    ];
    for (x, y, kind, h, a) in [(12.0, -28.0, 2, 10.0, 6.0), (19.4, -26.6, 0, 9.0, -5.0), (13.0, -16.4, 1, 8.2, -8.0), (21.0, -14.8, 2, 9.0, 7.0)] {
        out.push(grave(cfg, kind, h).rotate(0.0, 0.0, a).translate(x, y, ZG));
        // the mound before the stone
        out.push(&sphere(1.0, 24).scale(2.9, 4.0, 1.3).translate(x, y - 4.8, ZG - 0.1) ^ &bx(-e, e, -e + 1.2, e, 1.0, 9.0));
    }
    out.push(bare_tree(cfg, v(30.6, -24.0, 1.7), 34.0, [23.6, 37.6, -37.6, -10.0, 42.0], rng));
    out
}

/// Lip under the floor of the hall inside the walls r of the crypt.
fn lip(r: [f64; 4]) -> Manifold {
    lip_frame(r[1] - r[0], r[3] - r[2], Z1 + 0.5, 3.0, T, 1.6, 0.0).translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0)
}

fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let tall = |u: f64| window(u, ZH + 5.0, 5.0, 14.4);
    let high = |u: f64| window(u, ZS + 6.0, 5.0, 11.0);
    let door = doorway(0.0, ZH, 11.0, 30.0);
    // rear windows light the niches under the gallery: u runs against x there
    let niche = window(XA + 25.0, ZH + 3.0, 4.6, 10.6);
    let ops_a = [
        ("front", vec![door, tall(-14.2), tall(14.2), high(-14.2), high(14.2)]),
        ("left", vec![tall(-8.6), tall(14.0), high(-16.0), high(-2.0), high(12.0)]),
        ("back", vec![niche, window(XA + 12.6, ZH + 3.0, 4.6, 10.6), high(-10.0), high(10.0)]),
    ];
    let wear_a = [
        ("front", vec![crack(8.6, 44.0, 1.0), lath(-6.6, 63.4)]),
        ("left", vec![crack(3.0, 43.0, -1.0), lath(5.0, 57.0), crack(-9.0, 65.0, 1.0)]),
        ("back", vec![lath(0.0, 58.0), crack(-12.0, 43.0, 1.0)]),
        ("right", vec![crack(-20.0, 43.0, 1.0)]),
    ];
    let mixed = |face: &str, l: f64, rng: &mut Rng| {
        let parity = if matches!(face, "front" | "back") { 0 } else { 1 };
        let cap = prism(&[[0.3, ZS - 1.4], [-0.6, ZS - 0.5], [-0.9, ZS + 0.2], [-0.9, ZS + 0.6], [0.3, ZS + 1.8]], -l / 2.0 - 0.6, l / 2.0 + 0.6);
        union(&[stone(cfg, l, Z1, ZS, rng, parity), cap, warped_timber(cfg, l, ZS + 0.5, HEAD_A, rng)])
    };
    let main = storey(cfg, RA, [Z1, HEAD_A, ZH], &ops_a, &wear_a, "stone", &mixed, rng);

    let light = |u: f64| window(u, ZH + 7.0, 5.0, 14.0);
    let ops_b = [("front", vec![light(-4.6), light(6.0)]), ("right", vec![light(-13.0), light(0.0), light(13.0)])];
    let wear_b = [
        ("front", vec![lath(0.8, 50.4)]),
        ("right", vec![lath(-6.4, 49.0), crack(6.6, 54.0, 1.0)]),
        ("back", vec![lath(5.0, 34.0), crack(-6.0, 53.0, 1.0), lath(-7.0, 40.0)]),
    ];
    let timber = |_: &str, l: f64, rng: &mut Rng| {
        // a long wall has a second rail and shorter posts
        let zm = 0.5 * (Z1 + HEAD_B);
        &warped_timber(cfg, l, Z1, zm + 1.0, rng) + &warped_timber(cfg, l, zm - 0.7, HEAD_B, rng)
    };
    let wing = storey(cfg, RB, [Z1, HEAD_B, ZH], &ops_b, &wear_b, "timber", &timber, rng);
    let shell = party_wall(cfg, (&main, RA, HEAD_A), (&wing, RB, HEAD_B), &doorway(1.8, ZH, 8.4, 30.0));

    let [hx0, hx1, hy0, hy1] = HATCH;
    let mut cuts = flag_joints(cfg, RA[0] + T, RA[1] - T, RA[2] + T, RA[3] - T, ZH, rng, 6.4, &[]);
    cuts.push(floorboards(RB[1] - RB[0], RB[3] - RB[2], ZH, T, cfg.pick(2.8, 3.6)).translate(XB, YB, 0.0));
    cuts.push(bx(hx0, hx1, hy0, hy1, Z1 - 1.0, ZH + 1.0));
    let lips = diff(&(&lip(RA) + &lip(RB)), &[bx(-40.0, hx1 + 0.4, hy0 - 3.0, hy1 + 0.4, 0.0, Z1)]);
    let mut parts = vec![
        diff(&shell, &cuts),
        lips,
        porch(cfg, rng),
        // coaming of the hatch
        &bx(hx0 - 0.1, hx1 + 1.0, hy0 - 0.9, hy1 + 1.0, ZH - 0.4, ZH + 0.8) - &bx(hx0, hx1, hy0, hy1, 0.0, 99.0),
        gallery(cfg),
        on(&boarded(cfg, &ops_a[0].1[1], 3, rng), true, "front"),
        on(&shutter(cfg, &ops_a[0].1[4], -1.0, -9.0), true, "front"),
        on(&boarded(cfg, &ops_a[1].1[0], 3, rng), true, "left"),
        on(&shut_shutters(cfg, &ops_a[1].1[3]), true, "left"),
        on(&boarded(cfg, &ops_a[2].1[2], 2, rng), true, "back"),
        on(&shut_shutters(cfg, &ops_b[0].1[1]), false, "front"),
        on(&shut_shutters(cfg, &ops_b[1].1[1]), false, "right"),
        on(&shutter(cfg, &ops_b[1].1[2], -1.0, -11.0), false, "right"),
        on(&dead_ivy(cfg, &[[-15.6, 20.6], [-14.2, 27.0], [-16.0, 34.0], [-14.4, 41.0]], rng), true, "back"),
        on(&dead_ivy(cfg, &[[18.4, 20.6], [17.4, 27.0], [18.6, 34.0]], rng), false, "right"),
    ];
    parts.extend(furniture(cfg, rng));
    union(&parts)
}

/// Porch on the landing: pointed arch in front, lights at the sides, steep slate roof, a gargoyle on each buttress.
fn porch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, ze, k) = (8.6, 45.0, 1.7);
    let top = ze + w * k;
    // in the frame of the front face, x from the middle of the door
    let slab = bx(-11.4, 11.4, -LANDING, 0.3, Z1, ZH);
    let outer = relief(&[[-w, ZH - 0.2], [w, ZH - 0.2], [w, ze], [0.0, top], [-w, ze]], PORCH, 0.2);
    let (wi, ti) = (w - T, top - T * (1.0 + k * k).sqrt());
    let inner = relief(&[[-wi, ZH], [wi, ZH], [wi, ti - wi * k], [0.0, ti], [-wi, ti - wi * k]], PORCH - T, 1.0);
    let o = doorway(0.0, ZH, 10.4, 30.0);
    let arch = pointed_shape(cfg, 0.0, ZH, o.w, o.h, -20.0, -PORCH + T + 1.0, 0.0, None);
    // side lights: outline along y, cut through both walls
    let ym = (-PORCH + T) / 2.0 - 0.4;
    let lights = pointed_shape(cfg, ym, ZH + 6.0, 3.4, 13.0, -20.0, 20.0, 0.0, None).rotate(0.0, 0.0, 90.0);
    let walls = diff(&outer, &[inner, arch, lights]);
    let ring = opening_dress(cfg, &o, "stone", T).translate(0.0, -PORCH, 0.0);
    // roof: slabs that end blunt, slates, ridge
    let (e, tv) = (w + 1.0, 2.0);
    let u = |x: f64| top - k * x;
    let b = 0.7;
    let roof = relief(
        &[[-e, u(e - b)], [-e + b, u(e - b)], [0.0, top - 0.3], [e - b, u(e - b)], [e, u(e - b)], [e, u(e) + tv], [0.0, top + tv], [-e, u(e) + tv]],
        PORCH + 0.8,
        0.2,
    );
    let mut parts = vec![slab, walls, ring, roof];
    let (sin, cos) = k.atan().sin_cos();
    let depth = PORCH + 0.8;
    for s in [-1.0, 1.0] {
        let (dir, n) = (v(-s * cos, 0.0, sin), v(s * sin, 0.0, cos));
        let rows = roof_rows(cfg, depth, e / cos, "slate", rng, None);
        parts.push(slope_xf(&rows, v(s * e, -depth / 2.0, u(e) + tv), dir.cross(n), dir, n));
        // buttress with a sloped head, the gargoyle looks out over the steps
        let x = s * 9.4;
        parts.push(bx(x - 1.9, x + 1.9, -LANDING + 0.2, -PORCH + 2.2, ZH - 0.2, 34.0));
        parts.push(hull(&[
            bx(x - 1.9, x + 1.9, -LANDING + 0.2, -PORCH + 2.2, 33.0, 33.1),
            bx(x - 2.5, x + 2.5, -LANDING - 0.4, -PORCH + 2.6, 33.8, 34.6),
        ]));
        parts.push(gargoyle(cfg, 1.0).rotate(0.0, 0.0, s * 24.0).translate(x, -PORCH + 0.2, 34.6));
    }
    parts.push(cyl_y(0.0, top + tv, 1.1, -depth, 0.2, 24));
    // spike on the gable, a boss under it
    parts.push(cyl(0.0, -depth + 1.1, top + tv, 1.0, 3.4, 16));
    parts.push(sphere(1.35, 18).translate(0.0, -depth + 1.1, top + tv + 3.4));
    parts.push(cyl_y(0.0, top - 4.2, 1.3, -PORCH - 0.7, -PORCH + 0.3, 24));
    face_xf(&union(&parts), "front", RA[0], RA[1], RA[2], RA[3])
}

/// Gallery over two pointed niches along the back wall, with its stair and railing.
fn gallery(cfg: &Cfg) -> Manifold {
    let (x0, x1, y1) = (RA[0] + T - 0.1, RA[1] - T + 0.1, RA[3] - T + 0.1);
    let block = bx(x0, x1, YG, y1, ZH - 0.2, ZGAL);
    let mut cuts: Vec<Manifold> = [-25.0, -12.6].map(|x| pointed_shape(cfg, x, ZH, 8.8, 14.0, YG - 1.0, y1 + 1.0, 0.0, None)).to_vec();
    // boards of the gallery, moldings of its front
    let g = cfg.pick(0.17, 0.28);
    let n = ((x1 - x0) / cfg.pick(2.8, 3.6)) as usize;
    cuts.extend((1..n).map(|k| x0 + (x1 - x0) * k as f64 / n as f64).map(|x| bx(x - g, x + g, YG - 1.0, y1, ZGAL - 0.35, ZGAL + 1.0)));
    let rings = [-25.0, -12.6].map(|x| {
        &pointed_shape(cfg, x, ZH, 8.8, 14.0, YG - 0.6, YG + 0.3, 1.2, None) - &pointed_shape(cfg, x, ZH - 1.0, 8.8, 15.0, YG - 2.0, YG + 1.0, 0.0, None)
    });
    let edge = hull(&[bx(x0, x1, YG - 0.1, YG, ZGAL - 1.7, ZGAL), bx(x0, x1, YG - 0.8, YG, ZGAL - 0.9, ZGAL)]);
    let xs = RA[1] - T - 7.4;
    union(&[
        diff(&block, &cuts),
        rings[0].clone(),
        rings[1].clone(),
        edge,
        stair(xs, x1, [7.4, ZH], [YG + 0.1, ZGAL - 2.0], 7),
        // string board that carries the rail of the stair
        prism(&[[7.0, ZH - 0.2], [YG, ZH - 0.2], [YG, ZGAL + 1.0], [YG - 0.6, ZGAL + 1.0], [8.2, ZH + 3.4], [7.0, ZH + 3.4]], xs - 1.1, xs + 0.1),
        cyl(xs - 0.5, 7.4, ZH - 0.2, 1.1, 8.0, 18),
        sphere(1.4, 18).translate(xs - 0.5, 7.4, ZH + 8.6),
        fence(cfg, x0, xs - 0.2, ZGAL, 7.4).translate(0.0, YG + 0.4, 0.0),
        // on the gallery: a chest, an old chair
        chest(cfg, -28.6, -22.8, 27.4, 31.4, ZGAL, 3.8),
        high_chair(cfg, -8.0, 28.4, ZGAL, -1.0),
    ])
}

/// Hall: long table laid for guests who never left, portraits. Library: shelves, hearth, reading table.
fn furniture(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y, h) = (XA, 9.4, 6.6);
    let l = 17.0;
    let top = ZH + h;
    let mut out = vec![table(cfg, x, y, ZH, 7.2, l, h)];
    for s in [-1.0, 1.0] {
        out.push(bench(cfg, -l / 2.0 + 1.0, l / 2.0 - 1.0, 0.0, ZH, 4.0, 2.2).rotate(0.0, 0.0, 90.0).translate(x + s * 5.6, y, 0.0));
        for d in [-5.4, 0.0, 5.4] {
            // plate with a rim, goblet
            let (px, py) = (x + s * 2.1, y + d);
            out.push(&cyl(px, py, top - 0.2, 1.2, 0.8, 24) - &cyl(px, py, top + 0.35, 0.75, 1.0, 20));
            if (d + s).abs() > 1.5 {
                let q = v(x + s * 1.0, py + 2.2, 0.0);
                let r = cfg.pick(0.4, 0.55);
                out.push(union(&[cyl(q[0], q[1], top - 0.2, 0.7, 0.6, 14), cyl(q[0], q[1], top, r, 1.2, 12), hull(&[cyl(q[0], q[1], top + 1.0, r, 0.1, 14), cyl(q[0], q[1], top + 1.6, 0.8, 0.9, 14)])]));
            }
        }
    }
    out.push(candelabrum(cfg, 4.6).rotate(0.0, 0.0, 90.0).translate(x, y - 0.4, top));
    // the host's place at the far end
    out.push(high_chair(cfg, 0.0, 0.0, ZH, 1.0).rotate(0.0, 0.0, -90.0).translate(x, y + l / 2.0 + 2.2, 0.0));

    // u of a place on an inner wall, from where it is in the room
    let hang = |wall: &str, at: f64, z: f64, w: f64, h: f64, torn: bool| {
        let u = match wall {
            "front" => XA - at,
            "back" => at - XA,
            "left" => at - YA,
            _ => YA - at,
        };
        within(&portrait(cfg, u, z, w, h, torn), RA, wall)
    };
    out.extend([
        hang("front", XA - 8.7, ZH + 9.0, 3.9, 6.4, false),
        hang("front", XA + 8.7, ZH + 9.0, 3.9, 6.4, true),
        hang("left", 6.4, ZH + 9.0, 6.4, 9.0, false),
        hang("left", 6.4, ZS + 4.0, 5.0, 7.0, true),
        hang("right", 12.0, ZGAL + 5.0, 5.4, 8.0, false),
        hang("right", 20.6, ZGAL + 5.0, 5.4, 8.0, true),
        hang("back", XA, ZGAL + 9.0, 6.6, 9.4, false),
    ]);

    // library
    let (xi, yi) = (RA[1], RB[3] - T);
    out.push(bookcase(cfg, xi - 0.1, xi + 8.6, yi + 0.1, ZH, 22.0, 1.0, 3.2, 5, rng));
    out.push(hearth(cfg, 21.4, yi, ZH, 1.0));
    out.push(&bx(18.6, 24.2, yi - 2.0, yi + 0.2, ZH + 9.6, HEAD_B - 3.6) - &union(&(0..5).map(|k| bx(18.0, 25.0, yi - 3.0, yi - 1.7, ZH + 12.6 + 3.4 * k as f64, ZH + 13.0 + 3.4 * k as f64)).collect::<Vec<_>>()));
    // a case along the wall to the hall, seen from the side
    let case = bookcase(cfg, -5.6, 5.6, 0.1, 0.0, 18.0, 1.0, 3.0, 4, rng);
    out.push(case.rotate(0.0, 0.0, 90.0).translate(xi, 17.6, ZH));
    out.push(table(cfg, 19.4, 13.0, ZH, 8.4, 6.0, 6.4));
    out.push(skull(17.2, 13.6, ZH + 6.3, 0.95, 24.0));
    out.push(candelabrum(cfg, 4.4).translate(20.8, 14.2, ZH + 6.4));
    out.push(union(&[bx(18.8, 22.4, 10.4, 12.4, ZH + 6.2, ZH + 7.0), bx(20.3, 20.9, 10.4, 12.4, ZH + 6.2, ZH + 7.4)]));
    out.push(stool(cfg, 19.4, 7.6, ZH, 4.2));
    out.push(chest(cfg, 23.0, 28.7, -3.7, 0.4, ZH, 4.0));
    // a globe on its stand
    let (gx, gy) = (25.4, 20.6);
    out.push(union(&[
        cyl(gx, gy, ZH - 0.2, 1.7, 1.0, 20),
        cyl(gx, gy, ZH, cfg.pick(0.6, 0.75), 6.0, 14),
        sphere(2.2, 28).translate(gx, gy, ZH + 7.4),
        sphere(cfg.pick(0.5, 0.65), 12).translate(gx + 1.3, gy, ZH + 9.2),
    ]));
    out.push(cobweb(cfg, v(27.2, -2.4, ZH + 15.0), &[v(28.8, -2.0, ZH + 19.0), v(28.8, -2.0, ZH + 11.0), v(27.0, -3.8, ZH + 10.6), v(26.8, -3.8, ZH + 19.0)]));
    out
}
