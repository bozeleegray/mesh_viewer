//! Haunted Gothic Town (#141), batch 1: Shuttered Row Houses (#143), 3x1. Terrace of three abandoned houses with a stone
//! ground floor. From the left: half-timbered gable with a painted cross on the door; crow-stepped stone gable with the
//! roof fallen in and a notice under boards; plank gable with a hoist beam and a struck-out ring on the door.
//!
//! Units mm, Z up, front = -Y. Prints: base (plate, ground floors, railings), upper (the three upper floors), roof_a,
//! roof_c.
use crate::geom::v;
use crate::kits::capital::{bed, chest, hearth, relief, shelf, stool, table};
use crate::kits::gothic::{
    Lean, Roof, Warning, Wear, ZF, ZG, boarded, cobweb, dead_ivy, doorway, fence, shut_door, shut_shutters, shutter, stone,
    stone_skin, storey, timber_skin, wet_plate, window,
};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin::{beam, mound, rubble};
use crate::kits::ruin_props::{barrel, skull, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, Opening, T, bx, cyl_y, diff, hull, prism, sphere, union};
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{floorboards, lip_frame, opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Party walls of the houses. The middle one laps 0.1 mm into its neighbors.
const X: [[f64; 2]; 3] = [[-36.9, -12.3], [-12.4, 12.4], [12.3, 36.9]];
/// Front of the ground floors and of the upper floors, back of both.
const Y0: f64 = -8.6;
const Y1: f64 = -9.6;
const YB: f64 = 11.2;
/// Floor joint and wall heads.
const Z1: f64 = 36.0;
const HEAD: [f64; 3] = [66.0, 56.0, 68.0];
/// The front walls of the outer houses hang over the street, per mm of height.
const KY: [f64; 3] = [-0.02, 0.0, -0.015];
/// Way of the ladders through the upper floors, from the middle of the house [x0, x1, y0, y1].
const HATCH: [f64; 4] = [-7.4, -1.6, -1.6, 7.0];
/// Door and window of a ground floor.
const DOOR_U: f64 = -4.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(143);
    let rng = &mut rng;
    let lean = KY.map(|ky| Lean::new(0.0, ky, Z1));
    let base = base(cfg, rng);
    let mut upper = vec![lean[0].of(&house_a(cfg, rng)), house_b(cfg, rng), lean[2].of(&house_c(cfg, rng))];
    for x in X {
        let m = lip_frame(x[1] - x[0], YB - Y0, Z1 + 0.5, 3.5, T, 1.6, 0.0);
        upper.push(m.translate((x[0] + x[1]) / 2.0, (YB + Y0) / 2.0, 0.0));
    }
    let roof = |k: usize, pitch: f64, sag: f64, gable, window, stack, lost: &[[f64; 4]], rng: &mut Rng| {
        let r = [X[k][0], X[k][1], Y1, YB];
        Roof { r, z: HEAD[k], pitch, sag, over: [1.2, 0.6], gable, window: Some(window), stack: Some(stack), lost }.build(cfg, rng)
    };
    let attic = Opening { kind: "round", u: 0.0, z0: HEAD[2] + 5.0, w: 5.0, h: 5.0, shutters: false, ..Opening::default() };
    let lost_a = [[-1.0, -4.0, 3.0, 4.4], [1.0, 3.0, 5.0, 4.4], [-1.0, 5.0, 6.0, 3.8]];
    let lost_c = [[1.0, -3.0, 4.0, 5.0], [-1.0, -5.0, 3.0, 3.8], [1.0, 5.0, 7.0, 3.8]];
    let roof_a = roof(0, 60.0, 1.2, "timber", window(0.0, HEAD[0] + 4.2, 4.0, 9.0), [-5.2, 5.0, 4.8], &lost_a, rng);
    let roof_c = roof(2, 64.0, 1.6, "plank", attic, [5.0, 4.6, 4.8], &lost_c, rng);
    // beam of the hoist over the round window
    let y = Y1 - 1.7;
    let (z, x) = (HEAD[2] + 13.4, (X[2][0] + X[2][1]) / 2.0);
    let hoist = hull(&[bx(x - 0.9, x + 0.9, y, Y1 + 0.5, z + 1.7, z + 2.4), bx(x - 0.9, x + 0.9, Y1 - 0.1, Y1 + 0.5, z, z + 0.5)]);
    let roof_c = lean[2].of(&(&roof_c + &hoist));
    filled(vec![("base", base), ("upper", union(&upper)), ("roof_a", lean[0].of(&roof_a)), ("roof_c", roof_c)])
}

fn mid(k: usize) -> f64 {
    (X[k][0] + X[k][1]) / 2.0
}

fn crack(u: f64, z: f64, s: f64) -> Wear {
    Wear::Crack(vec![[u, z], [u + s * 1.3, z - 2.8], [u - s * 0.5, z - 5.6], [u + s * 0.9, z - 9.0]])
}

fn lath(u: f64, z: f64) -> Wear {
    Wear::Lath(vec![[u - 1.8, z - 2.4], [u + 1.2, z - 3.0], [u + 2.2, z + 0.4], [u + 0.6, z + 2.8], [u - 2.0, z + 1.6]])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let dry = [[X[0][0], X[2][1], Y0, YB]];
    let mut parts = vec![wet_plate(cfg, 1.5 * G, G / 2.0, rng, &dry, &[[-1.0, -11.0, 2.0], [31.0, -10.9, 1.6]], 8)];
    let warnings = [Warning::Cross, Warning::Notice, Warning::Ring];
    for k in 0..3 {
        let (r, c) = ([X[k][0], X[k][1], Y0, YB], mid(k));
        let door = doorway(DOOR_U, ZF, 9.0, 30.0);
        let light = window(6.8, 15.0, 5.0, 11.0);
        let rear = window([5.6, 0.0, -5.6][k], 16.0, 5.0, 11.0);
        let end = window(-1.2, 15.0, 4.6, 11.0);
        let mut ops = vec![("front", vec![door, light]), ("back", vec![rear])];
        let mut wear = vec![("back", vec![crack([-4.0, 7.0, 4.0][k], 33.0, 1.0)])];
        // the end walls of the terrace
        if k != 1 {
            let face = if k == 0 { "left" } else { "right" };
            ops.push((face, vec![end]));
            wear.push((face, vec![crack(5.4, 32.0, -1.0)]));
        }
        let shell = storey(cfg, r, [1.4, Z1, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, Z1), rng);
        parts.push(diff(&shell, &flag_joints(cfg, r[0] + T, r[1] - T, Y0 + T, YB - T, ZF, rng, 4.8, &[])));
        let on = |m: Manifold, face: &str| face_xf(&m, face, r[0], r[1], r[2], r[3]);
        parts.push(on(shut_door(cfg, &door, warnings[k]), "front"));
        parts.push(bx(c + DOOR_U - 5.2, c + DOOR_U + 5.2, Y0 - 2.2, Y0 + 0.2, 1.2, ZG + 0.5));
        parts.push(on(if k == 1 { boarded(cfg, &light, 3, rng) } else { shut_shutters(cfg, &light) }, "front"));
        parts.push(on(if k == 1 { shut_shutters(cfg, &rear) } else { boarded(cfg, &rear, 2, rng) }, "back"));
    }
    let r = [X[0][0], X[0][1], Y0, YB];
    let ivy = dead_ivy(cfg, &[[4.6, 2.0], [6.0, 8.0], [4.4, 14.0], [6.4, 20.0], [5.0, 26.0], [6.6, 32.0]], rng);
    parts.push(face_xf(&ivy, "left", r[0], r[1], r[2], r[3]));
    let ivy = dead_ivy(cfg, &[[8.8, 2.0], [8.0, 9.0], [9.4, 16.0], [7.6, 23.0], [8.8, 30.0]], rng);
    parts.push(face_xf(&ivy, "back", X[2][0], X[2][1], Y0, YB));
    // railings before the windows of the outer houses
    for c in [mid(0), mid(2)] {
        parts.push(fence(cfg, c + 1.4, c + 11.6, ZG, 10.0).translate(0.0, -11.5, 0.0));
    }
    // left: cold hearth, stool
    let (yi, ya) = (YB - T, Y0 + T);
    parts.extend([hearth(cfg, mid(0) + 4.6, yi, ZF, 1.0), stool(cfg, mid(0) + 4.0, -2.0, ZF, 4.2)]);
    // middle: the sick bed stood here; a skull on the table
    parts.extend([
        table(cfg, mid(1) + 5.0, 5.0, ZF, 7.6, 5.4, 6.2),
        skull(mid(1) + 5.4, 4.8, ZF + 6.1, 1.0, 20.0),
        barrel(cfg, mid(1) - 6.6, 5.6, ZF - 0.2, 2.4, 6.4, true),
    ]);
    // what has come down through the hole in the floor
    let heap = rubble(cfg, &mound(-1.6, 0.6, 4.4, 3.6, 2.2), [-6.4, 3.4, -3.4, 4.6], rng, 12, [1.4, 2.6], ZF - 0.2, &[], 0.4, &[]);
    parts.push(heap);
    // right: goods left behind
    parts.extend([
        wooden_crate(cfg, mid(2) + 6.6, 5.4, ZF - 0.2, 6.0, 4.6),
        wooden_crate(cfg, mid(2) + 7.2, -0.6, ZF - 0.2, -12.0, 3.6),
        shelf(mid(2) - 2.0, mid(2) + 3.4, yi, ZF + 14.0, 2.4, 1.0),
    ]);
    for k in [0, 2] {
        let x = mid(k) - 4.5;
        parts.push(ladder(cfg, [x, ya + 3.0, ZF - 0.4], [x, 4.6, Z1 - 1.2], 4.0, 8, 0.7, 0.55, 0.0));
    }
    union(&parts)
}

/// Upper floor of an outer house, upright: walls, boards, hatch.
fn upper_floor(cfg: &Cfg, k: usize, ops: &[(&str, Vec<Opening>)], wear: &[(&str, Vec<Wear>)], rng: &mut Rng) -> Manifold {
    let r = [X[k][0], X[k][1], Y1, YB];
    let zf = Z1 + 2.0;
    let shell = storey(cfg, r, [Z1, HEAD[k], zf], ops, wear, "timber", &timber_skin(cfg, Z1, HEAD[k]), rng);
    let c = mid(k);
    let boards = floorboards(r[1] - r[0], YB - Y1, zf, T, cfg.pick(2.6, 3.4)).translate(c, (YB + Y1) / 2.0, 0.0);
    let [hx0, hx1, hy0, hy1] = HATCH;
    let hatch = bx(c + hx0, c + hx1, hy0, hy1, Z1 - 1.0, zf + 1.0);
    let rim = &bx(c + hx0 - 0.8, c + hx1 + 0.8, hy0 - 0.8, hy1 + 0.8, zf - 0.4, zf + 0.8) - &hatch.translate(0.0, 0.0, 1.0);
    &diff(&shell, &[boards, hatch.clone()]) + &rim
}

fn house_a(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (zf, c) = (Z1 + 2.0, mid(0));
    let front = [window(-5.4, zf + 6.0, 5.0, 12.0), window(5.4, zf + 6.0, 5.0, 12.0)];
    let end = window(2.0, zf + 6.0, 5.0, 12.0);
    let ops = [("front", front.to_vec()), ("left", vec![end]), ("back", vec![window(-4.0, zf + 6.0, 5.0, 12.0)])];
    let wear = [
        ("front", vec![lath(0.0, zf + 22.4), crack(9.4, zf + 26.0, -1.0)]),
        ("left", vec![lath(-5.6, zf + 18.0)]),
        ("right", vec![crack(-3.0, zf + 27.0, 1.0), crack(4.6, zf + 27.4, -1.0)]),
        ("back", vec![lath(5.0, zf + 18.0), crack(0.6, zf + 26.0, 1.0)]),
    ];
    let shell = upper_floor(cfg, 0, &ops, &wear, rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, X[0][0], X[0][1], Y1, YB);
    union(&[
        shell,
        on(shut_shutters(cfg, &front[0]), "front"),
        on(shutter(cfg, &front[1], 1.0, 12.0), "front"),
        on(boarded(cfg, &end, 3, rng), "left"),
        bed(c + 2.4, c + 8.6, -2.6, YB - T + 0.1, zf),
        cobweb(
            cfg,
            v(c + 8.2, -5.8, zf + 14.0),
            &[v(c + 10.0, -2.2, zf + 15.6), v(c + 10.0, -3.8, zf + 10.0), v(c + 8.6, Y1 + T - 0.2, zf + 21.0), v(c + 5.2, Y1 + T - 0.2, zf + 20.0)],
        ),
    ])
}

fn house_c(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (zf, c) = (Z1 + 2.0, mid(2));
    let front = [window(-5.4, zf + 7.0, 5.0, 12.0), window(5.4, zf + 7.0, 5.0, 12.0)];
    let end = window(-2.0, zf + 7.0, 5.0, 12.0);
    let ops = [("front", front.to_vec()), ("right", vec![end]), ("back", vec![window(4.0, zf + 7.0, 5.0, 12.0)])];
    let wear = [
        ("front", vec![crack(-0.4, zf + 28.0, 1.0)]),
        ("right", vec![lath(5.6, zf + 20.0)]),
        ("left", vec![crack(3.0, zf + 29.0, 1.0), crack(-5.0, zf + 28.6, -1.0)]),
        ("back", vec![lath(-5.0, zf + 19.0), crack(0.6, zf + 28.0, 1.0)]),
    ];
    let shell = upper_floor(cfg, 2, &ops, &wear, rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, X[2][0], X[2][1], Y1, YB);
    // furniture under a dust sheet
    let sheet = hull(&[bx(c + 2.8, c + 9.6, 3.0, 8.6, zf - 0.3, zf + 0.6), bx(c + 4.0, c + 8.6, 4.4, 7.6, zf + 5.4, zf + 5.8)]);
    let folds = [3.6, 5.4, 7.2, 8.8].map(|x| {
        hull(&[sphere(0.7, 12).translate(c + x, 3.1, zf), sphere(0.5, 12).translate(c + 0.68 * x + 2.0, 4.6, zf + 5.0)])
    });
    union(&[
        vec![
            shell,
            on(shutter(cfg, &front[0], -1.0, -10.0), "front"),
            on(shutter(cfg, &front[0], 1.0, 0.0), "front"),
            on(boarded(cfg, &front[1], 3, rng), "front"),
            on(shut_shutters(cfg, &end), "right"),
            chest(cfg, c + 3.2, c + 9.0, -7.3, -3.8, zf, 3.6),
            sheet,
        ],
        folds.to_vec(),
    ]
    .concat())
}

/// The middle house: its front gable stands, the back of the roof hangs on, the rest lies on and under the upper floor.
fn house_b(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (zf, zh) = (Z1 + 2.0, HEAD[1]);
    let r = [X[1][0], X[1][1], Y1, YB];
    let light = window(0.0, zf + 4.0, 6.4, 12.6);
    let rear = window(-4.6, zf + 4.0, 4.6, 10.0);
    let wear = [("front", vec![crack(7.0, zh, -1.0), crack(-6.6, zf + 14.0, 1.0)]), ("back", vec![crack(4.0, zh, 1.0)])];
    let ops = [("front", vec![light]), ("back", vec![rear])];
    let shell = storey(cfg, r, [Z1, zh, zf], &ops, &wear, "stone", &stone_skin(cfg, Z1, zh), rng);
    let boards = floorboards(r[1] - r[0], YB - Y1, zf, T, cfg.pick(2.6, 3.4)).translate(0.0, (YB + Y1) / 2.0, 0.0);
    // hole with splintered boards
    let hole = [[-5.4, -2.2], [-1.6, -3.4], [-1.0, -2.4], [2.4, -2.8], [2.0, 0.4], [3.4, 1.0], [0.6, 3.8], [-0.4, 2.8], [-4.4, 3.6], [-3.8, 1.0], [-5.8, 0.6]];
    let hole = crate::kits::ruin_props::plan(&hole, Z1 - 1.0, zf + 1.0);
    let on = |m: Manifold, face: &str| face_xf(&m, face, r[0], r[1], r[2], r[3]);
    let mut parts = vec![diff(&shell, &[boards, hole]), on(boarded(cfg, &light, 3, rng), "front"), on(boarded(cfg, &rear, 2, rng), "back")];
    parts.push(crow_gable(cfg, rng));

    // the back third of the roof; without its lip, for it stays where it is
    let rest = Roof {
        r,
        z: zh - 0.05,
        pitch: 55.0,
        sag: 0.0,
        over: [1.2, 0.6],
        gable: "stone",
        window: None,
        stack: None,
        lost: &[[1.0, 8.0, 3.0, 3.8], [-1.0, 7.4, 5.0, 3.8]],
    }
    .build(cfg, rng);
    let edge = [[-12.3, 13.0], [-12.3, 5.4], [-10.0, 4.2], [-7.6, 6.2], [-5.0, 5.0], [-2.4, 7.4], [0.6, 6.4], [3.0, 7.8], [5.4, 5.6], [8.0, 6.6], [10.4, 3.4], [12.3, 4.6], [12.3, 13.0]];
    let rest = &rest ^ &crate::kits::ruin_props::plan(&edge, 40.0, 90.0);
    parts.push(&rest - &bx(r[0] + T - 0.05, r[1] - T + 0.05, Y1 + T, YB - T + 0.05, 40.0, zh));

    // broken rafters on the wall heads, along the old slope
    let tan = 55.0_f64.to_radians().tan();
    for (s, y, run) in [(-1.0, 1.6, 4.6), (-1.0, -3.4, 3.0), (1.0, -0.4, 5.4), (1.0, -4.6, 2.6)] {
        let foot = v(s * 11.2, y, zh - 0.4);
        parts.push(beam(cfg, foot, foot + v(-s * run, 0.0, run * tan), cfg.pick(1.6, 1.9), rng, [false, true], false, None, 0.0));
    }
    // on the floor: slates, stones and a rafter that leans on the wall
    let heap = |x: f64, y: f64, q: [f64; 3], area: [f64; 4], rng: &mut Rng| {
        rubble(cfg, &mound(x, y, q[0], q[1], q[2]), area, rng, 10, [1.3, 2.4], zf - 0.2, &[], 0.4, &[])
    };
    parts.push(heap(7.0, 5.6, [3.4, 3.6, 3.0], [3.8, 10.2, 2.0, 8.9], rng));
    parts.push(heap(-7.6, -4.6, [2.8, 2.6, 2.0], [-10.2, -5.0, -7.3, -2.2], rng));
    parts.push(beam(cfg, v(4.0, -4.8, zf - 0.2), v(10.2, 0.6, zf + 9.0), cfg.pick(1.6, 1.9), rng, [true, false], false, None, 0.0));
    for (x, y, a) in [(5.6, -5.4, 20.0), (8.2, -3.6, -35.0), (-7.8, 2.0, 50.0), (-8.4, 6.6, 10.0)] {
        let slate = bx(-1.2, 1.2, -1.5, 1.5, -0.3, cfg.pick(0.7, 1.0));
        parts.push(slate.rotate(rng.uniform(-6.0, 6.0), rng.uniform(-6.0, 6.0), a).translate(x, y, zf));
    }
    union(&parts)
}

/// Stepped stone gable on the front wall, open to the sky behind.
fn crow_gable(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (zh, n, h) = (HEAD[1], 6, 3.2);
    // under the eaves of the neighbors the steps stay clear
    let half = |k: usize| 12.3 - 2.0 * k as f64;
    let mut poly = Vec::new();
    for k in 0..n {
        let (z0, z1) = (if k == 0 { zh - 0.4 } else { zh + h * k as f64 }, zh + h * (k + 1) as f64);
        poly.extend([[half(k), z0], [half(k), z1]]);
    }
    let left: Vec<[f64; 2]> = poly.iter().rev().map(|p| [-p[0], p[1]]).collect();
    let poly = [poly, left].concat();
    let top = zh + h * n as f64;
    let light = window(0.0, zh + 3.6, 4.4, 9.6);
    let texture = |rng: &mut Rng| &stone(cfg, 24.6, zh, top, rng, 0) ^ &relief(&poly, 2.0, 2.0);
    let (outside, inside) = (texture(rng), texture(rng));
    let wall = union(&[relief(&poly, 0.0, T), outside, inside.rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0)]);
    let mut parts = vec![diff(&wall, &[opening_cut(cfg, &light, T)]), opening_dress(cfg, &light, "stone", T)];
    // cap stones; one is gone
    for k in 0..n {
        for s in [-1.0, 1.0] {
            let z = zh + h * (k + 1) as f64;
            let (a, b) = (half(k + 1).max(0.0), half(k));
            if (k == 2 && s > 0.0) || (k == n - 1 && s > 0.0) {
                continue;
            }
            let x = if k == n - 1 { [-b, b] } else if s > 0.0 { [a - 0.2, b] } else { [-b, 0.2 - a] };
            let side = [[0.1, z - 0.3], [-0.5, z + 0.3], [-0.5, z + 0.9], [T + 0.5, z + 0.9], [T + 0.5, z + 0.3], [T - 0.1, z - 0.3]];
            parts.push(prism(&side, x[0], x[1]));
        }
    }
    parts.push(cyl_y(0.0, zh + 16.0, 0.9, -0.9, 0.5, 20));
    union(&parts).translate(0.0, Y1, 0.0)
}
