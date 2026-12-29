//! Haunted Gothic Town (#141), batch 1: Crooked House (#142), 2x2. Three floors, each 2.5 to 3 mm farther out over the
//! street than the one below and each leaning more to the right: stone ground floor with a cold hearth, a cobwebbed table
//! and a solid stair; bedroom with a ladder; study under a sagging slate roof with a crooked chimney.
//!
//! Units mm, Z up, front = -Y. Prints: ground (with plate, fence and tree), first, second, roof.
use crate::geom::v;
use crate::kits::capital::{bed, bookcase, chest, hearth, stool, table};
use crate::kits::gothic::{
    Lean, Roof, Wear, ZF, ZG, bare_tree, boarded, cobweb, dead_ivy, doorway, fence, gate, shut_shutters, shutter, stair,
    stone_skin, storey, timber_skin, wet_plate, window,
};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, bx, cone, cyl, diff, prism, sphere, union};
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{floorboards, lip_frame};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Walls of the three floors [x0, x1, y0, y1], and the heights at which they meet.
const R0: [f64; 4] = [-19.0, 15.0, -14.0, 20.0];
const R1: [f64; 4] = [-19.0, 15.0, -17.0, 20.0];
const R2: [f64; 4] = [-19.0, 15.0, -19.5, 20.0];
const Z1: f64 = 36.0;
const Z2: f64 = 62.0;
const Z3: f64 = 86.0;
/// Middle of the front, the origin of u on the front and back faces.
const XC: f64 = -2.0;
/// Way of the stair and of the ladder through the floors above [x0, x1, y0, y1].
const HATCH1: [f64; 4] = [5.9, 12.6, 0.0, 15.5];
const HATCH2: [f64; 4] = [-14.4, -8.4, 4.0, 14.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(142);
    let rng = &mut rng;
    let lean1 = Lean::new(0.08, -0.03, Z1);
    let lean2 = lean1.above(0.13, -0.04, Z2);
    // each lip follows the walls of the floor below it
    let keep1 = [
        bx(HATCH1[0] - 0.5, 14.0, HATCH1[2] - 0.5, 19.0, Z1 - 5.0, Z1 + 1.0), // stair
        bx(-12.0, -2.0, 13.6, 19.0, Z1 - 5.0, Z1 + 1.0),                     // chimney breast
    ];
    let first = &lean1.of(&first(cfg, rng)) + &lip(R0, Z1, &keep1);
    let second = &lean2.of(&second(cfg, rng)) + &lean1.of(&lip(R1, Z2, &[]));
    let roof = Roof {
        r: R2,
        z: Z3,
        pitch: 57.0,
        sag: 2.2,
        over: [1.8, 1.2],
        gable: "timber",
        window: Some(window(0.0, Z3 + 4.4, 5.0, 10.5)),
        stack: Some([-7.4, 8.0, 5.6]),
        lost: &[[1.0, -8.0, 4.0, 5.0], [1.0, 6.0, 2.0, 4.0], [1.0, 9.0, 7.0, 4.4], [-1.0, -11.0, 3.0, 4.4], [-1.0, -3.0, 6.0, 5.2]],
    }
    .build(cfg, rng);
    filled(vec![("ground", ground(cfg, rng)), ("first", first), ("second", second), ("roof", lean2.of(&roof))])
}

/// Locating lip under the floor at z inside the walls r of the floor below, without the solids `keep`.
fn lip(r: [f64; 4], z: f64, keep: &[Manifold]) -> Manifold {
    let m = lip_frame(r[1] - r[0], r[3] - r[2], z + 0.5, 3.5, T, 1.6, 0.0);
    diff(&m.translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0), keep)
}

/// Boards of the floor at z between the walls r.
fn boards(cfg: &Cfg, r: [f64; 4], z: f64) -> Manifold {
    floorboards(r[1] - r[0], r[3] - r[2], z, T, cfg.pick(2.8, 3.6)).translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0)
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = [doorway(-8.0, ZF, 11.0, 30.0), window(7.0, 14.0, 6.0, 13.0)];
    let left = window(-6.0, 14.0, 5.4, 13.0);
    let right = window(-9.0, 13.0, 5.4, 13.0);
    let ops = [("front", front.to_vec()), ("left", vec![left]), ("right", vec![right]), ("back", vec![window(-9.0, 16.0, 5.0, 12.0)])];
    let crack = |pts: &[[f64; 2]]| Wear::Crack(pts.to_vec());
    let wear = [
        ("front", vec![crack(&[[2.0, 35.0], [3.4, 31.5], [1.6, 28.0], [2.4, 24.0]])]),
        ("right", vec![crack(&[[6.0, 34.0], [4.6, 28.0], [7.0, 22.0], [5.4, 15.0], [6.6, 9.0]])]),
        ("back", vec![crack(&[[6.0, 33.0], [7.6, 26.0], [5.6, 20.0], [6.8, 14.0]])]),
    ];
    let shell = storey(cfg, R0, [1.4, Z1, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, Z1), rng);
    let shell = diff(&shell, &flag_joints(cfg, -16.6, 12.6, -11.6, 17.6, ZF, rng, 5.6, &[]));
    let on = |m: Manifold, face: &str| face_xf(&m, face, R0[0], R0[1], R0[2], R0[3]);
    let mut parts = vec![
        wet_plate(cfg, G, G, rng, &[R0], &[[4.0, -19.6, 3.4], [-21.8, -21.4, 2.4], [18.6, 9.0, 2.2]], 14),
        shell,
        // worn doorstep
        bx(-16.4, -3.6, -17.6, -13.8, 1.2, ZG + 0.5),
        on(boarded(cfg, &front[1], 3, rng), "front"),
        on(shut_shutters(cfg, &left), "left"),
        on(dead_ivy(cfg, &[[9.0, 2.0], [8.0, 8.0], [10.6, 14.0], [8.4, 20.0], [10.8, 26.0], [9.4, 32.0]], rng), "left"),
        on(dead_ivy(cfg, &[[0.0, 2.0], [1.4, 9.0], [-0.6, 16.0], [1.8, 23.0], [0.6, 30.0]], rng), "back"),
    ];
    // brackets that carry the floor above
    for x in [-17.8, -1.6, 13.8] {
        let side = [[-13.8, 29.6], [-13.8, Z1 - 0.2], [-16.8, Z1 - 0.2], [-16.8, 34.6]];
        parts.push(prism(&side, x - 0.9, x + 0.9));
    }
    // cold hearth, its breast up to the ceiling; a pot lies in the ash
    parts.push(hearth(cfg, -7.0, 17.6, ZF, 1.0));
    let breast = bx(-10.4, -3.6, 15.4, 17.9, ZF + 9.5, Z1 - 0.3);
    let joints: Vec<Manifold> = (0..6).map(|k| bx(-12.0, -2.0, 15.0, 15.7, ZF + 12.8 + 3.2 * k as f64, ZF + 13.2 + 3.2 * k as f64)).collect();
    parts.push(diff(&breast, &joints));
    parts.push(sphere(1.0, 20).scale(2.8, 1.5, 0.7).translate(-7.0, 14.6, ZF));
    parts.push(cobweb_table(cfg));
    parts.push(stool(cfg, -13.6, -5.4, ZF, 4.4));
    parts.push(cyl(-2.4, -5.0, ZF - 0.3, 1.5, 3.2, 16)); // stump for a seat
    parts.push(steps(cfg));
    // yard: barrel and crates at the left wall, railing with a gate at the right, tree in the front corner
    parts.push(barrel(cfg, -22.4, 13.0, ZG - 0.2, 2.5, 7.0, false));
    parts.push(wooden_crate(cfg, -22.4, 19.0, ZG - 0.2, 8.0, 4.0));
    let along = |m: Manifold, y: f64| m.rotate(0.0, 0.0, 90.0).translate(23.4, y, 0.0);
    parts.push(along(fence(cfg, -9.0, 6.0, ZG, 12.0), 0.0));
    parts.push(along(gate(cfg, 8.2, ZG, 12.0), 5.6));
    parts.push(along(fence(cfg, 13.4, 24.4, ZG, 12.0), 0.0));
    parts.push(bare_tree(cfg, v(20.8, -18.4, 1.7), 30.0, [16.2, 24.9, -24.9, -9.6, 34.0], rng));
    union(&parts)
}

/// Table with a burned-down candle; spiders have tied both to the wall.
fn cobweb_table(cfg: &Cfg) -> Manifold {
    let (x, y, h) = (-9.6, 3.0, 6.6);
    let top = ZF + h;
    let wick = v(x + 0.6, y, top + 4.4);
    let corner = v(x - 4.2, y, top - 0.4);
    let wall = |y: f64, z: f64| v(-16.8, y, z);
    union(&[
        table(cfg, x, y, ZF, 9.6, 6.4, h),
        cyl(wick[0], y, top - 0.2, 1.5, 0.9, 20),
        cone(wick[0], y, top, 0.9, 0.75, 4.7, 16),
        cobweb(cfg, wick, &[v(x + 4.2, y - 2.6, top - 0.2), v(x + 4.4, y, top - 0.2), v(x + 4.2, y + 2.6, top - 0.2)]),
        cobweb(cfg, corner, &[wall(y - 5.0, top + 0.6), wall(y - 2.0, top + 4.0), wall(y + 1.6, top + 5.0), wall(y + 5.0, top + 1.4)]),
    ])
}

/// Solid stair along the right wall with a cupboard door in its side.
fn steps(cfg: &Cfg) -> Manifold {
    let (x0, y0, y1) = (6.2, -8.0, 17.8);
    let body = stair(x0, 12.8, [y0, ZF], [y1, Z1 - 0.6], 11);
    let g = cfg.pick(0.2, 0.32);
    let mut cuts: Vec<Manifold> = [9.2, 11.4, 13.6].map(|y| bx(x0 - 1.0, x0 + 0.35, y - g, y + g, ZF + 0.6, ZF + 14.0)).to_vec();
    let frame = &bx(x0 - 1.0, x0 + 0.4, 6.6, 16.2, ZF, ZF + 14.6) - &bx(x0 - 2.0, x0 + 1.0, 7.1, 15.7, 0.0, ZF + 14.1);
    cuts.push(frame);
    // boards of the stringer in front of it
    cuts.extend([-4.6, -1.4, 1.8].map(|y| bx(x0 - 1.0, x0 + 0.35, y - g, y + g, ZF, ZF + (y - y0) * 1.2 - 1.6)));
    union(&[diff(&body, &cuts), sphere(0.75, 14).translate(x0 - 0.1, 14.6, ZF + 7.0)])
}

fn first(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z1 + 2.0;
    let front = [window(-8.0, zf + 5.0, 5.6, 13.0), window(7.6, zf + 5.0, 5.6, 13.0)];
    let left = [window(-6.0, zf + 5.0, 5.0, 12.0), window(5.6, zf + 5.0, 5.0, 12.0)];
    let right = window(-8.4, zf + 6.0, 5.0, 12.0);
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("right", vec![right]), ("back", vec![window(6.0, zf + 5.0, 5.0, 12.0)])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.4, z - 2.6], [u + 1.0, z - 3.4], [u + 2.8, z - 0.6], [u + 1.6, z + 2.8], [u - 1.8, z + 2.2]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.4, z - 3.0], [u - 0.4, z - 5.6], [u + 1.0, z - 9.0]]);
    let wear = [
        ("front", vec![lath(-0.2, zf + 16.4), crack(12.0, zf + 21.0)]),
        ("left", vec![crack(1.0, zf + 20.0)]),
        ("right", vec![lath(6.4, zf + 14.6), crack(-1.0, zf + 20.0)]),
        ("back", vec![lath(-8.0, zf + 15.0), crack(-1.6, zf + 20.0)]),
    ];
    let shell = storey(cfg, R1, [Z1, Z2, zf], &ops, &wear, "timber", &timber_skin(cfg, Z1, Z2), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R1[0], R1[1], R1[2], R1[3]);
    let [hx0, _, hy0, hy1] = HATCH1;
    // boarded railing beside the stairwell
    let g = cfg.pick(0.17, 0.28);
    let rail = &bx(hx0 - 1.5, hx0, hy0 - 0.4, hy1, zf - 0.4, zf + 7.0)
        - &union(&[2.6, 5.2, 7.8, 10.4, 13.0].map(|y| bx(hx0 - 2.5, hx0 - 1.2, y - g, y + g, zf + 0.8, zf + 5.8)));
    let parts = vec![
        diff(&shell, &[boards(cfg, R1, zf), bx(HATCH1[0], HATCH1[1], hy0, hy1, Z1 - 1.0, zf + 1.0)]),
        // one shutter hangs by its last hinge, one has lost its partner
        on(shutter(cfg, &front[0], -1.0, 0.0), "front"),
        on(shutter(cfg, &front[0], 1.0, 13.0), "front"),
        on(shutter(cfg, &front[1], -1.0, -9.0), "front"),
        on(shut_shutters(cfg, &left[0]), "left"),
        on(boarded(cfg, &right, 3, rng), "right"),
        rail,
        bed(-5.4, 1.6, 6.0, 17.7, zf),
        chest(cfg, -4.0, 2.6, -14.7, -10.8, zf, 3.6),
        stool(cfg, 9.6, -10.6, zf, 4.4),
        ladder(cfg, [-11.4, 4.6, zf - 0.4], [-11.4, 11.2, Z2 - 0.8], 4.6, 6, 0.7, 0.55, 0.0),
        cobweb(cfg, v(-15.0, -13.0, zf + 15.0), &[v(-16.8, -8.8, zf + 17.0), v(-16.8, -10.0, zf + 11.0), v(-13.8, -14.8, zf + 10.0), v(-11.6, -14.8, zf + 16.0)]),
    ];
    union(&parts)
}

fn second(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z2 + 2.0;
    let front = [window(-7.6, zf + 4.4, 5.4, 12.0), window(8.0, zf + 4.4, 5.4, 12.0)];
    let left = window(0.0, zf + 5.0, 5.0, 11.0);
    let right = [window(-7.6, zf + 5.0, 5.0, 11.0), window(8.0, zf + 5.0, 5.0, 11.0)];
    let ops = [("front", front.to_vec()), ("left", vec![left]), ("right", right.to_vec()), ("back", vec![window(-6.0, zf + 5.0, 5.0, 11.0)])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.0, z - 3.0], [u + 1.6, z - 2.2], [u + 2.6, z + 1.2], [u - 0.4, z + 3.0], [u - 2.6, z + 1.0]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u - 1.2, z - 3.2], [u + 0.6, z - 6.0], [u - 0.6, z - 8.4]]);
    let wear = [
        ("front", vec![crack(0.6, zf + 19.0)]),
        ("left", vec![lath(-10.4, zf + 13.0), crack(9.0, zf + 19.0)]),
        ("right", vec![crack(0.4, zf + 19.0)]),
        ("back", vec![lath(6.4, zf + 14.0), crack(12.0, zf + 19.0)]),
    ];
    let shell = storey(cfg, R2, [Z2, Z3, zf], &ops, &wear, "timber", &timber_skin(cfg, Z2, Z3), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R2[0], R2[1], R2[2], R2[3]);
    let [hx0, hx1, hy0, hy1] = HATCH2;
    let c = |x: f64| x + XC;
    union(&[
        diff(&shell, &[boards(cfg, R2, zf), bx(hx0, hx1, hy0, hy1, Z2 - 1.0, zf + 1.0)]),
        // coaming of the hatch
        &bx(hx0 - 0.9, hx1 + 0.9, hy0 - 0.9, hy1 + 0.9, zf - 0.4, zf + 0.8) - &bx(hx0, hx1, hy0, hy1, zf - 1.0, zf + 2.0),
        on(shut_shutters(cfg, &front[0]), "front"),
        on(shutter(cfg, &front[1], 1.0, 0.0), "front"),
        on(boarded(cfg, &right[1], 2, rng), "right"),
        on(shutter(cfg, &left, -1.0, -11.0), "left"),
        bookcase(cfg, c(8.4), c(14.4), 17.6, zf, 17.0, 1.0, 3.0, 4, rng),
        table(cfg, 6.6, -9.6, zf, 9.0, 6.0, 6.4),
        // an open book on the table, a trunk at the wall
        bx(4.4, 8.8, -11.2, -8.2, zf + 6.2, zf + 7.0),
        bx(6.2, 7.0, -11.2, -8.2, zf + 6.2, zf + 7.5),
        chest(cfg, -16.7, -10.6, -10.0, -5.6, zf, 4.0),
        stool(cfg, 7.4, -3.4, zf, 4.2),
        cobweb(cfg, v(-15.0, 15.8, zf + 13.0), &[v(-16.8, 11.8, zf + 14.0), v(-16.8, 13.6, zf + 9.0), v(-15.4, 17.8, zf + 8.6), v(-12.6, 17.8, zf + 17.4)]),
    ])
}
