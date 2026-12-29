//! Haunted Gothic Town (#141), batch 4: Plague Doctor's House (#152), 2x2. Consulting room with the beaked mask on its
//! stand, a coat rack, a still, leeches and a solid stair; above it, 3 mm out over the street, the quarantine ward with two
//! beds behind curtains. A fumigation brazier burns at the door, herbs grow at the right wall.
//!
//! Units mm, Z up, front = -Y. Prints: ground (with plate), ward, roof.
use crate::geom::v;
use crate::kits::capital::{bed, bookcase, chest, houses_jar, shelf, stool, table};
use crate::kits::gothic::{
    Lean, Roof, Wear, ZF, ZG, boarded, dead_ivy, doorway, fence, floor_joints, floor_lip, shut_shutters, shutter,
    stone_skin, storey, timber_skin, wet_plate, window,
};
use crate::kits::gothic_trades::{candle, closed_stair, coat_rack, curtain, fumigator, inner, leech_jar, mask_stand, patient, still};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin::tuft;
use crate::kits::ruin_props::barrel;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl_x, cyl_y, diff, hull, prism, rod, sphere, union};
use crate::kits::village_props::skull;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Walls of the two floors [x0, x1, y0, y1], and the heights at which they end.
const R0: [f64; 4] = [-20.0, 16.0, -15.0, 21.0];
const R1: [f64; 4] = [-20.0, 16.0, -18.0, 21.0];
const Z1: f64 = 36.0;
const Z2: f64 = 62.0;
/// Way of the stair through the floor of the ward [x0, x1, y0, y1].
const HATCH: [f64; 4] = [6.9, 13.6, 1.0, 13.2];
/// Herb bed at the right wall.
const HERBS: [f64; 4] = [17.4, 24.6, -1.0, 14.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(152);
    let rng = &mut rng;
    let lean = Lean::new(-0.05, -0.02, Z1);
    let stair = bx(HATCH[0] - 0.6, 14.6, HATCH[2] - 0.5, 19.6, Z1 - 5.0, Z1 + 1.0);
    let ward = &lean.of(&ward(cfg, rng)) + &floor_lip(R0, Z1, &[stair]);
    let roof = Roof {
        r: R1,
        z: Z2,
        pitch: 57.0,
        sag: 2.0,
        over: [1.8, 1.2],
        gable: "timber",
        window: Some(window(0.0, Z2 + 4.6, 5.0, 10.5)),
        stack: Some([8.0, 7.0, 5.4]),
        lost: &[[-1.0, -9.0, 4.0, 5.0], [-1.0, 4.0, 2.0, 4.0], [-1.0, 11.0, 6.0, 4.4], [1.0, -10.0, 3.0, 4.4], [1.0, -2.0, 6.0, 5.0]],
    }
    .build(cfg, rng);
    filled(vec![("ground", ground(cfg, rng)), ("ward", ward), ("roof", lean.of(&roof))])
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = [doorway(-7.0, ZF, 11.0, 30.0), window(7.5, 14.0, 6.0, 13.0)];
    let left = window(11.0, 14.0, 5.0, 12.0);
    let right = window(-9.0, 14.0, 5.0, 12.0);
    let rear = window(7.0, 20.0, 5.0, 11.0);
    let ops = [("front", front.to_vec()), ("left", vec![left]), ("right", vec![right]), ("back", vec![rear])];
    let crack = |pts: &[[f64; 2]]| Wear::Crack(pts.to_vec());
    let wear = [
        ("left", vec![crack(&[[-6.0, 34.0], [-4.4, 28.0], [-6.6, 22.0], [-5.0, 16.0]])]),
        ("right", vec![crack(&[[8.0, 34.0], [6.6, 27.0], [8.6, 21.0]])]),
        ("back", vec![crack(&[[-6.0, 33.0], [-7.4, 26.0], [-5.6, 19.0], [-6.8, 12.0]])]),
    ];
    let shell = storey(cfg, R0, [1.4, Z1, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, Z1), rng);
    let shell = diff(&shell, &flag_joints(cfg, -17.6, 13.6, -12.6, 18.6, ZF, rng, 5.6, &[]));
    let on = |m: Manifold, face: &str| face_xf(&m, face, R0[0], R0[1], R0[2], R0[3]);
    let mut parts = vec![
        wet_plate(cfg, G, G, rng, &[R0, HERBS], &[[-20.6, -21.0, 3.0], [9.0, -21.6, 2.4], [-22.6, 9.0, 1.8]], 14),
        shell,
        // doorstep
        bx(-16.4, -1.6, -18.6, -14.8, 1.2, ZG + 0.5),
        on(boarded(cfg, &left, 3, rng), "left"),
        on(shutter(cfg, &right, 1.0, 11.0), "right"),
        on(dead_ivy(cfg, &[[-12.0, 2.0], [-10.6, 9.0], [-12.4, 16.0], [-10.8, 23.0], [-12.0, 30.0]], rng), "left"),
        on(dead_ivy(cfg, &[[-13.0, 2.0], [-12.0, 8.0], [-13.6, 15.0], [-12.2, 22.0]], rng), "back"),
        closed_stair(cfg, [7.2, 13.8], [-10.0, 13.0, 18.8], [ZF, Z1 - 0.6], 11),
        mask_stand(cfg).rotate(0.0, 0.0, -60.0).translate(2.6, -8.4, ZF),
        inner(&coat_rack(cfg).translate(-3.0, 0.0, ZF), "left", R0),
        table(cfg, -4.6, 15.4, ZF, 15.0, 6.2, 6.6),
        still(cfg).translate(-5.2, 15.4, ZF + 6.6),
        jars(cfg),
        // tub with more leeches, a stool
        barrel(cfg, -15.0, 11.0, ZF - 0.2, 2.5, 5.4, false),
        stool(cfg, -3.0, 9.4, ZF, 4.4),
        fumigator(cfg, 8.0, rng).translate(1.0, -21.6, ZG),
        sign(cfg),
        herbs(cfg, rng),
        barrel(cfg, 21.0, 19.8, ZG - 0.2, 2.6, 7.0, false),
        fence(cfg, 14.6, 25.2, ZG, 9.0).translate(0.0, -23.8, 0.0),
    ];
    // brackets that carry the ward
    for x in [-18.8, -0.4, 14.8] {
        let side = [[-14.8, 29.6], [-14.8, Z1 - 0.2], [-17.8, Z1 - 0.2], [-17.8, 34.6]];
        parts.push(prism(&side, x - 0.9, x + 0.9));
    }
    union(&parts)
}

/// Two shelves on the left wall: medicine jars above, leeches and salves below.
fn jars(cfg: &Cfg) -> Manifold {
    let (u0, u1, y) = (3.6, 15.0, -1.6);
    let [low, high] = [ZF + 10.0, ZF + 18.0];
    let mut parts = vec![shelf(u0, u1, 0.0, low, 3.2, 1.0), shelf(u0, u1, 0.0, high, 3.2, 1.0)];
    parts.extend([5.8, 13.0].map(|u| leech_jar(cfg).translate(u, y - 0.2, low + 1.0)));
    parts.push(houses_jar(cfg, 9.4, y, low + 0.9, 1.2, 3.2));
    for (k, h) in [3.4, 2.4, 3.8, 2.8].into_iter().enumerate() {
        parts.push(houses_jar(cfg, 5.0 + 2.9 * k as f64, y, high + 0.9, 1.1, h));
    }
    inner(&union(&parts), "left", R0)
}

/// Beaked head with a broad hat, cut from a board, that hangs at the right corner.
fn sign(cfg: &Cfg) -> Manifold {
    let (x, yw, z) = (12.8, R0[2], 33.6);
    let (t, r) = (0.65, cfg.pick(0.65, 0.8));
    let slab = |y0: f64, y1: f64, z0: f64, z1: f64| bx(x - t, x + t, y0, y1, z0, z1);
    let disc = |y: f64, z: f64, r: f64, t: f64| cyl_x(y, z, r, x - t, x + t, 28);
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, yw - 0.9, yw + 0.3, 27.0, 35.4),
        cyl_y(x, z, r, yw - 7.0, yw + 0.3, 14),
        sphere(r * 1.5, 16).translate(x, yw - 7.0, z),
        rod(v(x, yw - 0.4, 28.4), v(x, yw - 2.6, z), r, 14),
        disc(-18.8, 25.2, 2.4, t),
        hull(&[disc(-19.2, 25.0, 1.8, t), disc(-23.8, 22.6, 0.6, t)]),
        slab(-22.2, -16.2, 27.0, 28.1),
        slab(-20.8, -17.0, 28.0, 30.4),
        &disc(-19.4, 25.6, 1.15, t + 0.4) - &disc(-19.4, 25.6, 0.5, t + 1.0),
    ];
    parts.extend([-20.2, -17.6].map(|y| rod(v(x, y, 30.0), v(x, y, z), cfg.pick(0.42, 0.6), 12)));
    union(&parts)
}

/// Raised bed with a plank rim and three rows of herbs.
fn herbs(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = HERBS;
    let mut parts = vec![&bx(x0, x1, y0, y1, 1.0, 5.0) - &bx(x0 + 1.1, x1 - 1.1, y0 + 1.1, y1 - 1.1, 4.2, 6.0)];
    for y in [y0 + 0.6, y1 - 0.6] {
        parts.extend([x0 + 0.6, x1 - 0.6].map(|x| bx(x - 0.8, x + 0.8, y - 0.8, y + 0.8, 1.0, 5.8)));
    }
    for k in 0..4 {
        for x in [x0 + 2.2, x1 - 2.2] {
            let y = y0 + 2.4 + 3.4 * k as f64;
            parts.push(tuft(cfg, x + rng.uniform(-0.3, 0.3), y, 4.2, rng, 2.8, None));
        }
    }
    // the band is clear of the wall it leans on
    &union(&parts) ^ &bx(x0 - 0.4, 25.2, y0 - 2.0, y1 + 2.0, 0.8, 9.0)
}

fn ward(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z1 + 2.0;
    let front = [window(-7.6, zf + 5.0, 5.6, 13.0), window(7.6, zf + 5.0, 5.6, 13.0)];
    let left = [window(-9.0, zf + 6.0, 5.0, 12.0), window(9.0, zf + 6.0, 5.0, 12.0)];
    let right = window(8.4, zf + 6.0, 5.0, 12.0);
    let rear = window(6.0, zf + 7.0, 5.0, 11.0);
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("right", vec![right]), ("back", vec![rear])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.4, z - 2.4], [u + 1.0, z - 3.2], [u + 2.6, z - 0.4], [u + 1.4, z + 2.8], [u - 2.0, z + 2.0]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u - 1.4, z - 3.0], [u + 0.4, z - 5.6], [u - 1.0, z - 9.0]]);
    let wear = [
        ("front", vec![crack(0.4, zf + 20.0)]),
        ("left", vec![lath(0.4, zf + 14.0), crack(14.0, zf + 20.0)]),
        ("right", vec![lath(-7.0, zf + 15.0), crack(1.0, zf + 20.0)]),
        ("back", vec![lath(-7.0, zf + 14.0), crack(-0.6, zf + 20.0)]),
    ];
    let shell = storey(cfg, R1, [Z1, Z2, zf], &ops, &wear, "timber", &timber_skin(cfg, Z1, Z2), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R1[0], R1[1], R1[2], R1[3]);
    let [hx0, hx1, hy0, hy1] = HATCH;
    // boarded railing beside the stairwell
    let g = cfg.pick(0.17, 0.28);
    let rail = &bx(hx0 - 1.5, hx0, hy0 - 0.4, hy1, zf - 0.4, zf + 7.0)
        - &union(&[2.4, 4.8, 7.2, 9.6].map(|d| bx(hx0 - 2.5, hx0 - 1.2, hy0 + d - g, hy0 + d + g, zf + 0.8, zf + 5.8)));
    let (sick, empty) = ([-16.8, -10.4, 4.2, 18.7], [-5.8, 0.6, 4.2, 18.7]);
    // curtains before the beds: the left one drawn, the right one pushed aside
    let (yc, zc) = (2.2, zf + 16.0);
    let mut parts = vec![
        diff(&shell, &[floor_joints(cfg, R1, zf), bx(hx0, hx1, hy0, hy1, Z1 - 1.0, zf + 1.0)]),
        on(shut_shutters(cfg, &left[0]), "left"),
        on(shutter(cfg, &left[1], -1.0, -10.0), "left"),
        on(shutter(cfg, &front[0], -1.0, 0.0), "front"),
        on(shutter(cfg, &front[0], 1.0, 12.0), "front"),
        on(boarded(cfg, &front[1], 3, rng), "front"),
        on(boarded(cfg, &rear, 2, rng), "back"),
        rail,
        cyl_x(yc, zc, cfg.pick(0.7, 0.8), -17.8, 4.4, 14),
        bx(2.9, 4.5, yc - 0.8, yc + 0.8, zf - 0.4, zc + 1.4),
        sphere(1.1, 14).translate(3.7, yc, zc + 2.0),
        curtain(cfg, -17.8, -9.0, zf, zc).translate(0.0, yc, 0.0),
        curtain(cfg, 0.0, 3.4, zf, zc).translate(0.0, yc, 0.0),
        stool(cfg, -8.0, 16.0, zf, 4.4),
        candle(cfg, -8.0, 16.0, zf + 4.4, 0.8, 2.2),
        // basin on the floor between the beds
        barrel(cfg, -8.0, 7.0, zf - 0.2, 1.7, 3.0, false),
        // the doctor's desk with a book and a skull, books, a chest
        table(cfg, -6.0, -11.6, zf, 11.0, 6.4, 6.6),
        bx(-7.6, -3.4, -13.4, -10.4, zf + 6.4, zf + 7.2),
        bx(-5.8, -5.2, -13.4, -10.4, zf + 6.4, zf + 7.7),
        skull(cfg, -9.8, -11.4, zf + 8.0, 3.4, 10.0),
        stool(cfg, -5.6, -5.6, zf, 4.4),
        chest(cfg, -17.7, -13.4, -4.6, 0.0, zf, 3.8),
    ];
    for [x0, x1, y0, y1] in [sick, empty] {
        parts.push(bed(x0, x1, y0, y1, zf));
    }
    parts.push(patient(cfg, sick[0], sick[1], sick[2], sick[3], zf));
    // the other one has been turned back
    parts.push(hull(&[bx(-5.4, 0.2, 9.0, 11.6, zf + 3.4, zf + 3.6), bx(-5.4, 0.2, 9.6, 11.0, zf + 4.4, zf + 4.6)]));
    parts.push(inner(&bookcase(cfg, 6.6, 15.6, 0.0, zf, 16.0, 1.0, 3.0, 4, rng), "right", R1));
    union(&parts)
}
