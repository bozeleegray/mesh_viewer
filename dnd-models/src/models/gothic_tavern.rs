//! Haunted Gothic Town (#141), batch 4: Black Raven Inn (#151), 3x2. Stone taproom with a bar, a hearth and three tables
//! behind a barred, clawed front door; the yard door at the right side stands open. Garlic hangs at the windows. The upper
//! floor hangs out over the street: landing, two guest rooms. Sagging slate roof with a gable over the street.
//!
//! Units mm, Z up, front = -Y. Prints: ground, upper, roof.
use crate::geom::v;
use crate::kits::capital::{bed, bench, chest, hearth, houses_jar, shelf, stool, table};
use crate::kits::gothic::{
    Roof, Wear, ZF, ZG, boarded, dead_ivy, doorway, floor_joints, floor_lip, shut_shutters, shutter, stair, stone_skin,
    storey, timber_skin, wet_plate, window,
};
use crate::kits::gothic_props::{SIGN_R, garlic, raven, raven_sign, wall_lantern};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, Opening, T, arange, bx, cone, cyl, cyl_y, diff, hull, prism, rod, rope, sphere, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Walls of the two floors [x0, x1, y0, y1]; heights where they and the roof meet.
const R0: [f64; 4] = [-33.0, 33.0, -14.0, 22.0];
const R1: [f64; 4] = [-33.0, 33.0, -16.5, 22.0];
const Z1: f64 = 36.0;
const Z2: f64 = 69.0;
/// Middle of the upper floor in y.
const YC: f64 = (R1[2] + R1[3]) / 2.0;
const PITCH: f64 = 52.0;
/// Inner faces of the ground floor's walls.
const XI: f64 = R0[1] - T;
const YA: f64 = R0[2] + T;
const YB: f64 = R0[3] - T;
/// Stair along the back wall, rising to the left: x of its top and foot, its front.
const STAIR: [f64; 3] = [4.0, 29.8, 13.0];
/// Its way through the upper floor [x0, x1, y0, y1].
const HATCH: [f64; 4] = [3.8, 26.0, 13.0, YB];
/// Middle of the hearth.
const XH: f64 = -10.5;
/// Front door.
const DOOR_U: f64 = -2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(151);
    let rng = &mut rng;
    // the lip leaves out the stair and the chimney breast
    let keep = [bx(STAIR[0] - 0.7, 31.0, STAIR[2] - 0.6, 21.0, Z1 - 5.0, Z1 + 1.0), bx(XH - 4.0, XH + 4.0, 14.8, 21.0, Z1 - 5.0, Z1 + 1.0)];
    let upper = &upper(cfg, rng) + &floor_lip(R0, Z1, &keep);
    filled(vec![("ground", ground(cfg, rng)), ("upper", upper), ("roof", roof(cfg, rng))])
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = [doorway(DOOR_U, ZF, 11.0, 30.0), window(-20.0, 13.0, 6.2, 15.0), window(13.0, 13.0, 6.2, 15.0), window(25.0, 13.0, 5.4, 15.0)];
    let left = [window(-8.0, 14.0, 5.4, 13.0), window(8.0, 14.0, 5.4, 13.0)];
    let back = [window(24.0, 15.0, 5.4, 13.0), window(0.9, 15.0, 4.6, 13.0), window(-22.0, 20.0, 5.0, 11.0)];
    let right = [doorway(-8.0, ZF, 11.0, 30.0), window(7.6, 15.0, 5.0, 12.0)];
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("back", back.to_vec()), ("right", right.to_vec())];
    let crack = |u: f64, z: f64, s: f64| Wear::Crack(vec![[u, z], [u + s * 1.5, z - 4.0], [u - s * 0.8, z - 8.0], [u + s * 1.0, z - 13.0], [u, z - 17.0]]);
    let wear = [
        ("front", vec![crack(-29.6, 34.0, 1.0), crack(6.6, 35.0, -1.0)]),
        ("left", vec![crack(0.4, 34.0, 1.0)]),
        ("back", vec![crack(10.0, 34.0, -1.0), crack(-10.0, 35.0, 1.0)]),
        ("right", vec![crack(14.0, 34.0, -1.0)]),
    ];
    let shell = storey(cfg, R0, [1.4, Z1, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, Z1), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R0[0], R0[1], R0[2], R0[3]);
    let mut parts = vec![
        wet_plate(cfg, 1.5 * G, G, rng, &[R0], &[[10.0, -20.6, 2.6], [-31.6, -20.0, 2.8], [35.4, 12.6, 1.6]], 18),
        diff(&shell, &flag_joints(cfg, -XI, XI, YA, YB, ZF, rng, 5.8, &[])),
        // worn steps before both doors
        bx(DOOR_U - 6.6, DOOR_U + 6.6, R0[2] - 3.4, R0[2] + 0.2, 1.2, ZG + 0.5),
        bx(R0[1] - 0.2, R0[1] + 3.2, -10.6, 2.6, 1.2, ZG + 0.5),
        on(barred_door(cfg, &front[0]), "front"),
        on(shut_shutters(cfg, &front[3]), "front"),
        on(shutter(cfg, &front[1], -1.0, 0.0), "front"),
        on(shut_shutters(cfg, &left[0]), "left"),
        on(boarded(cfg, &left[1], 3, rng), "left"),
        on(boarded(cfg, &back[0], 3, rng), "back"),
        on(shut_shutters(cfg, &back[1]), "back"),
        on(boarded(cfg, &right[1], 2, rng), "right"),
        on(dead_ivy(cfg, &[[-30.6, 2.0], [-29.0, 9.0], [-31.0, 16.0], [-29.4, 23.0], [-30.6, 31.0]], rng), "back"),
        on(dead_ivy(cfg, &[[-14.0, 2.0], [-12.4, 8.0], [-14.6, 15.0], [-12.8, 21.0], [-14.0, 27.0]], rng), "back"),
        on(dead_ivy(cfg, &[[14.4, 2.0], [15.6, 9.0], [14.0, 16.0], [15.8, 24.0], [14.6, 31.0]], rng), "left"),
    ];
    // garlic: strings beside the windows and the door, swags over two windows
    let hang = |u: f64, z1: f64, z0: f64| garlic(cfg, &[[u, z1], [u, z0]]);
    let swag = |u: f64, w: f64, z: f64| garlic(cfg, &[[u - w, z], [u - w * 0.5, z - 1.7], [u, z - 2.3], [u + w * 0.5, z - 1.7], [u + w, z]]);
    for m in [hang(-14.8, 29.0, 17.0), hang(19.0, 29.0, 16.0), swag(-20.0, 4.6, 33.6), swag(13.0, 4.8, 33.6)] {
        parts.push(on(m, "front"));
    }
    parts.extend([on(hang(-12.8, 29.0, 18.0), "left"), on(hang(3.4, 29.0, 18.0), "left"), on(hang(1.4, 29.6, 18.6), "right")]);
    // brackets under the upper floor
    for x in [-31.8, -8.9, 5.0, 31.8] {
        let side = [[-13.8, 29.6], [-13.8, Z1 - 0.2], [-16.3, Z1 - 0.2], [-16.3, 34.4]];
        parts.push(prism(&side, x - 0.9, x + 0.9));
    }
    parts.push(sign(cfg));
    parts.push(on(wall_lantern(cfg).translate(6.7, 0.0, 27.0), "front"));
    // street: casks, crate, a bench under the window
    parts.extend([
        barrel(cfg, 34.8, -17.0, ZG - 0.2, 2.4, 6.8, false),
        barrel(cfg, 31.0, -20.6, ZG - 0.2, 2.4, 6.8, true),
        wooden_crate(cfg, 25.4, -20.4, ZG - 0.2, 12.0, 4.6),
        bench(cfg, -27.0, -15.0, -18.4, ZG, 4.6, 3.2),
    ]);
    parts.extend(taproom(cfg, rng));
    union(&parts)
}

/// Iron-bound plank door: a peephole with a grille, claw marks outside, the great bar in its hooks inside.
fn barred_door(cfg: &Cfg, o: &Opening) -> Manifold {
    let (y, g) = (0.7, cfg.pick(0.17, 0.28));
    let leaf = pointed_shape(cfg, o.u, o.z0 - 0.1, o.w, o.h + 0.1, y, y + 1.5, 0.15, None);
    let mut cuts: Vec<Manifold> = arange(o.u - o.w / 2.0 + 2.2, o.u + o.w / 2.0 - 1.0, cfg.pick(2.2, 3.0))
        .into_iter()
        .map(|x| bx(x - g, x + g, y - 1.0, y + 0.3, o.z0, o.z0 + o.h))
        .collect();
    // four claws have raked the planks
    let c = cfg.pick(0.28, 0.42);
    for k in 0..4 {
        let x = o.u - 2.6 + 1.5 * k as f64;
        cuts.push(rod(v(x, y - 0.05, o.z0 + 14.0 - 0.5 * k as f64), v(x + 1.6, y - 0.05, o.z0 + 7.4 + 0.4 * k as f64), c, 8));
    }
    let peep = |r: f64, y0: f64, y1: f64| bx(o.u - r, o.u + r, y0, y1, o.z0 + 19.0 - r, o.z0 + 19.0 + r);
    cuts.push(peep(1.5, y - 1.0, y + 0.7));
    let mut parts = vec![diff(&leaf, &cuts), &peep(2.2, y - 0.45, y + 0.4) - &peep(1.4, -3.0, 5.0)];
    let bar = cfg.pick(0.35, 0.5);
    parts.push(bx(o.u - bar, o.u + bar, y - 0.2, y + 0.9, o.z0 + 17.4, o.z0 + 20.6));
    parts.push(bx(o.u - 1.6, o.u + 1.6, y - 0.2, y + 0.9, o.z0 + 19.0 - bar, o.z0 + 19.0 + bar));
    let shape = pointed_shape(cfg, o.u, o.z0 - 0.1, o.w, o.h + 0.1, y - 1.0, y + 1.0, 0.15, None);
    for z in [2.6, 14.8, 23.0] {
        parts.push(&bx(o.u - 6.0, o.u + 6.0, y - 0.4, y + 0.4, o.z0 + z, o.z0 + z + 1.4) ^ &shape);
        let half = if z > 20.0 { 2.6 } else { 4.4 };
        parts.extend([-1.0, -0.33, 0.33, 1.0].map(|f| sphere(cfg.pick(0.5, 0.6), 10).translate(o.u + f * half, y - 0.4, o.z0 + z + 0.7)));
    }
    // ring to pull, inside: the bar in two hooks, on the wall behind the door frame
    parts.push(cyl_y(o.u + 3.6, o.z0 + 12.0, 1.0, y - 0.6, y + 0.4, 18));
    let (z, w) = (o.z0 + 12.0, o.w / 2.0 + 3.0);
    parts.push(bx(o.u - w, o.u + w, T - 0.3, T + 1.6, z, z + 2.4));
    for s in [-1.0, 1.0] {
        let x = o.u + s * (o.w / 2.0 + 1.6);
        parts.push(prism(&[[T - 0.2, z - 2.6], [T + 2.4, z - 0.2], [T + 2.4, z + 1.4], [T + 1.5, z + 1.4], [T + 1.5, z - 0.1], [T - 0.2, z - 0.1]], x - 0.8, x + 0.8));
    }
    union(&parts)
}

/// Arm from the front wall with the raven's board across the street.
fn sign(cfg: &Cfg) -> Manifold {
    let (x, y, za) = (-12.0, -20.0, 34.2);
    let r = cfg.pick(0.65, 0.8);
    let zs = za - 1.8 - SIGN_R;
    let yw = R0[2];
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, yw - 0.9, yw + 0.3, 28.0, 35.6),
        rod(v(x, yw + 0.2, za), v(x, y - 3.8, za), r, 14),
        sphere(r * 1.5, 16).translate(x, y - 3.8, za),
        raven_sign(cfg).translate(x, y, zs),
    ];
    // two hangers from the arm to the rim
    parts.extend([-2.6, 2.6].map(|d| rod(v(x, y + d, za), v(x, y + d, zs + 3.4), cfg.pick(0.42, 0.6), 12)));
    union(&parts)
}

/// Bar with casks, hearth, three tables, stair.
fn taproom(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![];
    // counter: a long and a short leg, panels in front
    let (h, x1) = (9.0, -17.4);
    let g = cfg.pick(0.2, 0.3);
    let frame = |a: f64, b: f64| {
        &bx(x1 - 0.35, x1 + 1.0, a, b, ZF + 1.4, ZF + h - 2.2) - &bx(x1 - 1.0, x1 + 2.0, a + 2.0 * g, b - 2.0 * g, ZF + 1.4 + 2.0 * g, ZF + h - 2.2 - 2.0 * g)
    };
    let panels: Vec<Manifold> = [2.8, 7.0, 11.2, 15.4].map(|y| frame(y, y + 3.4)).to_vec();
    out.push(diff(&bx(x1 - 2.4, x1, 2.0, YB + 0.1, ZF - 0.3, ZF + h - 0.9), &panels));
    out.push(bx(x1 - 7.6, x1 - 2.3, 2.0, 4.4, ZF - 0.3, ZF + h - 0.9));
    let top = |e: f64, z0: f64, z1: f64| [bx(x1 - 2.9 - e, x1 + e, 2.0 - e, YB + 0.1, z0, z1), bx(x1 - 7.6, x1 + e, 2.0 - e, 4.9 + e, z0, z1)];
    out.extend(top(0.6, ZF + h - 0.9, ZF + h));
    // on it: mugs, a jug, a candle
    let zt = ZF + h;
    let mug = |x: f64, y: f64, z: f64| {
        let m = &cyl(x, y, z - 0.2, 0.95, 2.0, 16) - &cyl(x, y, z + 1.3, 0.95 - cfg.pick(0.45, 0.5), 2.0, 16);
        &m + &bx(x + 0.8, x + 1.6, y - 0.35, y + 0.35, z + 0.2, z + 1.5)
    };
    let candle = |x: f64, y: f64, z: f64| {
        union(&[cyl(x, y, z - 0.2, 1.2, 0.7, 16), cone(x, y, z, 0.7, 0.55, 2.8, 14), sphere(0.6, 10).scale(1.0, 1.0, 1.6).translate(x, y, z + 3.2)])
    };
    out.extend([mug(-18.6, 6.6, zt), mug(-19.2, 9.4, zt), houses_jar(cfg, -18.8, 16.6, zt - 0.1, 1.2, 2.8), candle(-22.6, 3.3, zt)]);
    // casks in a cradle on the left wall, bottles on a shelf under the back window
    out.push(bx(-XI - 0.1, -XI + 5.6, 6.6, 18.6, ZF - 0.3, ZF + 1.6));
    for y in [9.4, 15.6] {
        let zc = ZF + 3.8;
        let cask = barrel(cfg, 0.0, 0.0, -3.1, 2.7, 6.3, false).rotate(0.0, 90.0, 0.0);
        out.push(cask.translate(-XI + 3.0, y, zc));
        // tap
        out.push(union(&[rod(v(-XI + 5.0, y, zc - 1.2), v(-XI + 7.0, y, zc - 1.2), 0.55, 10), cyl(-XI + 6.6, y, zc - 1.8, 0.5, 1.8, 10)]));
    }
    let zs = ZF + 10.0;
    out.push(shelf(-29.6, -18.6, YB, zs, 2.6, 1.0));
    for (k, x) in [-28.2, -25.8, -23.4, -21.0].into_iter().enumerate() {
        out.push(houses_jar(cfg, x, YB - 1.2, zs + 0.9, 0.95, [3.4, 2.4, 3.8, 2.8][k]));
    }
    // hearth with a fire, its breast up to the ceiling, a kettle on the mantel
    out.push(hearth(cfg, XH, YB, ZF, 1.0));
    let breast = bx(XH - 3.4, XH + 3.4, YB - 2.2, YB + 0.3, ZF + 9.5, Z1 - 0.3);
    let courses: Vec<Manifold> =
        arange(ZF + 12.6, Z1 - 1.0, 3.2).into_iter().map(|z| bx(XH - 5.0, XH + 5.0, YB - 3.0, YB - 1.9, z, z + cfg.pick(0.35, 0.5))).collect();
    out.push(diff(&breast, &courses));
    for (x, a, z) in [(-1.3, -14.0, 3.6), (0.0, 4.0, 4.4), (1.2, 16.0, 3.4)] {
        let flame = hull(&[sphere(0.8, 12), sphere(cfg.pick(0.35, 0.5), 8).translate(0.0, 0.0, z - 1.0)]);
        out.push(flame.rotate(0.0, a, 0.0).translate(XH + x, YB - 1.3, ZF + 1.2));
    }
    // three tables with stools; one stool has been knocked over
    for (x, y, w, d) in [(-10.0, 4.6, 9.0, 6.4), (13.0, -6.6, 10.0, 6.4), (23.6, 7.0, 9.0, 6.4)] {
        out.push(table(cfg, x, y, ZF, w, d, 7.0));
        let z = ZF + 7.0;
        out.extend([mug(x - 2.6, y - 1.2, z), mug(x + 2.0, y + 1.0, z), candle(x - 0.2, y + 0.4, z)]);
    }
    for (x, y) in [(-12.4, -1.0), (-7.4, -1.0), (-8.2, 10.4), (10.4, -1.2), (15.6, -1.0), (20.4, 1.4)] {
        out.push(stool(cfg, x, y, ZF, 4.4));
    }
    let fallen = union(&[cyl(0.0, 0.0, -2.0, 1.6, 1.0, 24), cyl(0.0, 0.0, -1.2, 0.9, 3.0, 16), cyl(0.0, 0.0, 1.0, 1.3, 1.4, 24)]);
    out.push(fallen.rotate(0.0, 86.0, 34.0).translate(5.4, 2.6, ZF + 1.3));
    out.push(bench(cfg, -28.0, -14.0, -9.8, ZF, 4.4, 3.0));
    // stair: modeled along y, then turned to rise toward -X; boards of its side
    let [xa, xb, ys] = STAIR;
    let solid = stair(ys, YB + 0.1, [-xb, ZF], [-xa, Z1 - 0.6], 11).rotate(0.0, 0.0, 90.0);
    let slope = (Z1 - 0.6 - ZF) / (xb - xa);
    let q = cfg.pick(0.2, 0.32);
    let joints: Vec<Manifold> = arange(xa + 2.6, xb - 3.4, 3.0)
        .into_iter()
        .map(|x| bx(x - q, x + q, ys - 1.0, ys + 0.35, ZF + 0.4, ZF + (xb - x) * slope - 1.4))
        .collect();
    out.push(diff(&solid, &joints));
    out.push(wooden_crate(cfg, -27.8, -2.4, ZF - 0.2, rng.uniform(-10.0, 10.0), 4.4));
    out
}

fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z1 + 2.0;
    let light = |u: f64| window(u, zf + 6.0, 5.4, 14.0);
    let front = [light(-24.0), light(-12.6), light(1.4), light(14.4), light(25.0)];
    let left = [light(-8.0), light(8.0)];
    let right = [light(-7.0), light(12.8)];
    let back = [light(22.0), light(0.8), light(-16.0)];
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("right", right.to_vec()), ("back", back.to_vec())];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.2, z - 2.8], [u + 1.0, z - 3.4], [u + 2.6, z - 0.4], [u + 1.4, z + 2.8], [u - 2.0, z + 2.0]]);
    let crack = |u: f64, z: f64, s: f64| Wear::Crack(vec![[u, z], [u + s * 1.4, z - 3.2], [u - s * 0.5, z - 6.0], [u + s * 1.0, z - 10.0]]);
    let wear = [
        ("front", vec![lath(-5.4, zf + 24.0), crack(8.0, zf + 28.0, 1.0), crack(-18.4, zf + 28.0, -1.0)]),
        ("left", vec![lath(0.0, zf + 21.0), crack(15.0, zf + 28.0, -1.0)]),
        ("right", vec![lath(3.0, zf + 9.0), crack(4.0, zf + 28.0, 1.0)]),
        ("back", vec![lath(11.0, zf + 22.0), crack(-7.6, zf + 28.0, 1.0), lath(-25.0, zf + 12.0)]),
    ];
    let shell = storey(cfg, R1, [Z1, Z2, zf], &ops, &wear, "timber", &timber_skin(cfg, Z1, Z2), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R1[0], R1[1], R1[2], R1[3]);
    let [hx0, hx1, hy0, hy1] = HATCH;
    let mut parts = vec![
        diff(&shell, &[floor_joints(cfg, R1, zf), bx(hx0, hx1, hy0, hy1, Z1 - 1.0, zf + 1.0)]),
        on(shut_shutters(cfg, &front[0]), "front"),
        on(shutter(cfg, &front[1], 1.0, 12.0), "front"),
        on(shutter(cfg, &front[2], -1.0, 0.0), "front"),
        on(shut_shutters(cfg, &front[3]), "front"),
        on(boarded(cfg, &front[4], 3, rng), "front"),
        on(boarded(cfg, &left[0], 2, rng), "left"),
        on(shut_shutters(cfg, &left[1]), "left"),
        on(shutter(cfg, &right[0], -1.0, -10.0), "right"),
        on(shut_shutters(cfg, &right[1]), "right"),
        on(shutter(cfg, &back[0], -1.0, 9.0), "back"),
        on(boarded(cfg, &back[2], 3, rng), "back"),
    ];
    let swag = |u: f64, w: f64, z: f64| garlic(cfg, &[[u - w, z], [u - w * 0.5, z - 1.7], [u, z - 2.3], [u + w * 0.5, z - 1.7], [u + w, z]]);
    for u in [-12.6, 1.4] {
        parts.push(on(swag(u, 4.4, zf + 25.8), "front"));
    }
    parts.push(on(garlic(cfg, &[[-1.8, zf + 21.0], [-1.8, zf + 10.0]]), "right"));
    // partitions: left room, landing, right room. The roof's lip runs along the outer walls above them
    let zt = Z2 - 0.3;
    let (xl, xr, yr) = (-6.0, 7.0, 11.0);
    let t = 1.8;
    let wall = |x0: f64, x1: f64, y0: f64, y1: f64| {
        let (g, pitch) = (cfg.pick(0.17, 0.28), cfg.pick(2.6, 3.6));
        let mut m = vec![bx(x0, x1, y0, y1, zf - 0.4, zt)];
        // sill and head stand proud of the boards
        let k = 0.4;
        let trim = |a: f64, b: f64| if x1 - x0 < 3.0 { bx(x0 - k, x1 + k, y0, y1, a, b) } else { bx(x0, x1, y0 - k, y1 + k, a, b) };
        m.push(trim(zf - 0.4, zf + 1.6));
        let grooves: Vec<Manifold> = if x1 - x0 < 3.0 {
            arange(y0 + pitch, y1 - 1.2, pitch).into_iter().flat_map(|y| [x0, x1].map(|x| bx(x - 0.3, x + 0.3, y - g, y + g, zf + 1.6, zt + 1.0))).collect()
        } else {
            arange(x0 + pitch, x1 - 1.2, pitch).into_iter().flat_map(|x| [y0, y1].map(|y| bx(x - g, x + g, y - 0.3, y + 0.3, zf + 1.6, zt + 1.0))).collect()
        };
        diff(&union(&m), &grooves)
    };
    let (ya, yb, xo) = (R1[2] + T - 0.1, R1[3] - T + 0.1, R1[1] - T + 0.1);
    // gaps of 10 mm for the doors, open to the top; posts beside them
    let (dl, dr) = ([-2.0, 8.0], [-1.0, 9.0]);
    let mut inner = vec![
        wall(xl, xl + t, ya, dl[0]),
        wall(xl, xl + t, dl[1], yb),
        wall(xr, xr + t, ya, dr[0]),
        wall(xr, xr + t, dr[1], yr + t),
        wall(xr, xo, yr, yr + t),
    ];
    for (x, d) in [(xl, dl), (xr, dr)] {
        inner.extend(d.map(|y| bx(x - 0.5, x + t + 0.5, y - 0.9, y + 0.9, zf - 0.4, zt)));
    }
    let breast = bx(XH - 3.4, XH + 3.4, YB - 2.2, YB + 0.3, zf - 0.4, zt);
    let courses: Vec<Manifold> =
        arange(zf + 3.0, zt - 1.0, 3.2).into_iter().map(|z| bx(XH - 5.0, XH + 5.0, YB - 3.0, YB - 1.9, z, z + cfg.pick(0.35, 0.5))).collect();
    inner.push(diff(&breast, &courses));
    let e = 4.8;
    let lip = &bx(R1[0] + T, R1[1] - T, R1[2] + T, R1[3] - T, Z2 - 3.5, Z2 + 1.0) - &bx(R1[0] + e, R1[1] - e, R1[2] + e, R1[3] - e, 0.0, Z2 + 2.0);
    parts.push(&union(&inner) - &lip);
    // railing at the head of the stairwell, between the partition and the hatch's edge
    parts.push(bx(hx0 - 0.4, xr + 0.3, yr + 0.6, yr + t, zf - 0.4, zf + 8.0));
    // left room: bed with garlic over it, chest, washstand, stool
    parts.extend([
        bed(-30.0, -23.0, 4.4, YB + 0.1, zf),
        chest(cfg, -30.2, -24.4, -13.4, -9.6, zf, 4.0),
        table(cfg, -17.0, -10.6, zf, 7.0, 5.0, 6.8),
        cone(-17.0, -10.6, zf + 6.7, 1.1, 1.7, 1.2, 20),
        houses_jar(cfg, -14.6, -9.6, zf + 6.7, 0.8, 1.9),
        stool(cfg, -10.0, -6.4, zf, 4.4),
        garlic(cfg, &[[-2.4, zf + 15.0], [0.0, zf + 13.0], [2.4, zf + 15.0]]).translate(-27.8, YB, 0.0),
    ]);
    // right room: two narrow beds, night table, a coat on its hooks
    parts.extend([
        bed(11.4, 17.0, -4.6, yr + 0.1, zf),
        bed(24.6, 30.2, -4.6, yr + 0.1, zf),
        table(cfg, 20.8, 7.8, zf, 4.6, 4.4, 5.6),
        cone(20.8, 7.8, zf + 5.5, 0.7, 0.55, 2.8, 14),
        chest(cfg, 18.0, 23.6, -13.6, -9.8, zf, 3.8),
        coat(cfg).rotate(0.0, 0.0, 90.0).translate(xr + t, -7.4, zf + 17.0),
        // on the landing
        chest(cfg, -3.6, 1.6, 15.8, YB, zf, 3.4),
    ]);
    union(&parts)
}

/// Travelling coat and hat on a board with hooks, on a face at y = 0 that looks to -Y; z = 0 is the board.
fn coat(cfg: &Cfg) -> Manifold {
    let ball = |x: f64, y: f64, z: f64, r: [f64; 3]| sphere(1.0, 18).scale(r[0], r[1], r[2]).translate(x, y, z);
    let mut parts = vec![
        bx(-4.6, 4.6, -0.7, 0.3, -0.7, 0.8),
        hull(&[ball(-1.4, -0.6, -1.0, [0.9, 0.8, 0.8]), ball(-3.0, -0.5, -10.4, [0.9, 0.8, 0.5]), ball(0.4, -0.5, -10.0, [0.9, 0.8, 0.5])]),
        hull(&[cyl_y(2.8, -0.2, 2.0, -1.0, 0.2, 24), cyl_y(2.8, -0.2, 1.8, -1.1, 0.2, 24)]),
        hull(&[cyl_y(2.8, -0.2, 1.1, -2.2, 0.0, 20), cyl_y(2.8, -0.2, 0.9, -2.5, 0.0, 20)]),
    ];
    // folds
    let r = cfg.pick(0.4, 0.55);
    parts.extend([-2.6, -1.4, -0.2].map(|x| rope(&[v(-1.4 + 0.3 * (x + 1.4), -1.2, -2.0), v(x, -1.2, -9.8)], r)));
    union(&parts)
}

/// Roof with its ridge along x: built with the ridge along y, then turned. A gable over the street, two ravens.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (hw, hl) = ((R1[3] - R1[2]) / 2.0, (R1[1] - R1[0]) / 2.0);
    let sag = 1.8;
    // in this frame x is the world's y - YC and y is the world's -x
    let main = Roof {
        r: [-hw, hw, -hl, hl],
        z: Z2,
        pitch: PITCH,
        sag,
        over: [1.8, 1.2],
        gable: "timber",
        window: Some(window(0.0, Z2 + 4.6, 5.4, 11.0)),
        stack: Some([10.6, -XH, 5.4]),
        lost: &[
            [-1.0, 24.0, 4.0, 5.0], [-1.0, 15.0, 7.0, 4.4], [-1.0, -14.0, 3.0, 5.2], [-1.0, -26.0, 6.0, 4.4],
            [1.0, -20.0, 5.0, 5.0], [1.0, -4.0, 8.0, 4.4], [1.0, 24.0, 3.0, 5.2],
        ],
    }
    .build(cfg, rng);
    let main = main.rotate(0.0, 0.0, 90.0).translate(0.0, YC, 0.0);
    let (xg, wg) = (1.4, 7.6);
    let gable = Roof {
        r: [xg - wg, xg + wg, R1[2], -3.0],
        z: Z2,
        pitch: 62.0,
        sag: 0.0,
        over: [1.2, 1.0],
        gable: "timber",
        window: Some(window(0.0, Z2 + 5.0, 3.6, 7.0)),
        stack: None,
        lost: &[[1.0, -3.0, 3.0, 3.6]],
    }
    .build(cfg, rng);
    // only what stands on the slope of the main roof: nothing below its underside, no lip
    let rise = hw * PITCH.to_radians().tan();
    let hollow = prism(&[[R1[2] - 6.0, Z2 - 12.0], [R1[2], Z2], [YC, Z2 + rise], [YC, Z2 - 12.0]], -hl, hl);
    let gable = diff(&gable, &[hollow, bx(-hl, hl, R1[2] - 6.0, YC, Z2 - 12.0, Z2 + 0.05)]);
    // ridge of the main roof at x, where it has sunk by the sag
    let top = |x: f64| Z2 + rise + T / PITCH.to_radians().cos() + 1.8 - sag * (1.0 - (x / hl).powi(2));
    union(&[
        main,
        gable,
        raven(cfg).rotate(0.0, 0.0, 12.0).translate(21.0, YC, top(21.0) - 0.4),
        raven(cfg).rotate(0.0, 0.0, -36.0).translate(27.4, YC, top(27.4) - 0.4),
    ])
}
