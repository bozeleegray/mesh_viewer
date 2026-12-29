//! Haunted Gothic Town (#141), batch 1: Undertaker's Shop (#144), 2x2. Workshop with coffins in three stages (boards on
//! trestles, open box, finished), an embalming table with jars, a coffin-shaped sign and headstones for sale before the
//! door. The hearse stands in a side bay under a lean-to.
//!
//! Units mm, Z up, front = -Y. Prints: base, roof, roof_bay (lifts off after the shop roof).
use crate::geom::v;
use crate::kits::capital::{houses_jar, relief, shelf};
use crate::kits::eth_house::courses;
use crate::kits::gothic::{
    Coffin, Roof, Wear, ZF, ZG, boarded, coffin, dead_ivy, doorway, fence, grave, shut_shutters, shutter, stone,
    storey, upright, warped_timber, wet_plate, window,
};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin_props::plan;
use crate::kits::steppe_camp::wheel;
use crate::kits::underdark::filled;
use crate::kits::village::{CLEAR, G, T, bx, cone, cyl, cyl_x, cyl_y, diff, hull, jar, prism, rod, sphere, union};
use crate::kits::village_walls::{opening_cut, opening_dress, roof_rows, slope_xf};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Walls of the shop [x0, x1, y0, y1], top of its stone part, wall head.
const R: [f64; 4] = [-22.6, 8.0, -17.0, 22.0];
const ZS: f64 = 15.0;
const ZH: f64 = 44.0;
/// Bay: outer right face, front and back of its walls. The underside of its roof is the plane z = SLOPE - x.
const XB: f64 = 23.4;
const YF: f64 = -10.0;
const SLOPE: f64 = 44.0;
/// Middle of the hearse.
const XH: f64 = 14.4;
/// Middle of the embalming table.
const YT: f64 = 15.4;
/// Middle of the front, the origin of u on the front and back faces.
const XC: f64 = (R[0] + R[1]) / 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(144);
    let rng = &mut rng;
    let mut base = vec![
        wet_plate(cfg, G, G, rng, &[R, [R[1], XB, YF, R[3]]], &[[14.6, -20.2, 3.6], [2.0, -21.8, 2.2]], 14),
        shop(cfg, rng),
        bay(cfg, rng),
        yard(cfg, rng),
        sign(cfg),
        hearse(cfg).translate(XH, 0.0, 0.0),
    ];
    base.extend(workshop(cfg));
    base.push(embalming(cfg));
    let roof = Roof {
        r: R,
        z: ZH,
        pitch: 58.0,
        sag: 2.0,
        over: [1.8, 1.0],
        gable: "timber",
        window: Some(window(0.0, ZH + 4.2, 4.8, 10.0)),
        stack: Some([-6.6, 10.0, 5.2]),
        lost: &[[1.0, -9.0, 4.0, 5.0], [1.0, 5.0, 2.0, 4.0], [-1.0, -4.0, 5.0, 5.0], [-1.0, 3.0, 2.0, 4.0], [1.0, 12.0, 7.0, 4.4]],
    }
    .build(cfg, rng);
    filled(vec![("base", union(&base)), ("roof", roof), ("roof_bay", bay_roof(cfg, rng))])
}

fn shop(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = [doorway(-1.0 - XC, ZF, 11.0, 30.0), window(-15.0 - XC, 12.0, 8.4, 20.0)];
    let left = [window(-9.0, 19.0, 5.6, 13.0), window(8.0, 19.0, 5.6, 13.0)];
    let rear = window(7.6, 19.0, 5.6, 13.0);
    let ops = [("front", front.to_vec()), ("left", left.to_vec()), ("back", vec![rear])];
    let lath = |u: f64, z: f64| Wear::Lath(vec![[u - 2.2, z - 2.6], [u + 1.2, z - 3.2], [u + 2.6, z + 0.2], [u + 0.8, z + 2.8], [u - 2.4, z + 1.8]]);
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.4, z - 3.2], [u - 0.6, z - 6.0], [u + 1.0, z - 10.0]]);
    let wear = [
        ("front", vec![crack(-1.4, 41.0)]),
        ("left", vec![lath(0.0, 33.0), crack(14.0, 41.0)]),
        ("back", vec![lath(-6.0, 32.0), crack(1.0, 41.0)]),
    ];
    // stone to a sloped cap, half-timber above
    let skin = |face: &str, l: f64, rng: &mut Rng| {
        let parity = if matches!(face, "front" | "back") { 0 } else { 1 };
        let cap = prism(&[[0.3, ZS - 1.4], [-0.6, ZS - 0.5], [-0.9, ZS + 0.2], [-0.9, ZS + 0.6], [0.3, ZS + 1.8]], -l / 2.0 - 0.6, l / 2.0 + 0.6);
        union(&[stone(cfg, l, 1.5, ZS, rng, parity), cap, warped_timber(cfg, l, ZS + 0.5, ZH, rng)])
    };
    let shell = storey(cfg, R, [1.4, ZH, ZF], &ops, &wear, "stone", &skin, rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R[0], R[1], R[2], R[3]);
    let ivy = [[-1.2, 2.0], [0.6, 8.0], [-1.0, 14.0], [1.0, 20.0], [-0.6, 26.0]];
    union(&[
        diff(&shell, &flag_joints(cfg, R[0] + T, R[1] - T, R[2] + T, R[3] - T, ZF, rng, 5.8, &[])),
        bx(-7.4, 5.4, R[2] - 3.4, R[2] + 0.2, 1.2, ZG + 0.5),
        on(boarded(cfg, &rear, 3, rng), "back"),
        on(shut_shutters(cfg, &left[0]), "left"),
        on(shutter(cfg, &left[1], 1.0, 12.0), "left"),
        on(dead_ivy(cfg, &ivy, rng), "left"),
        on(dead_ivy(cfg, &[[-12.0, 2.0], [-10.4, 9.0], [-12.2, 16.0], [-10.8, 23.0], [-12.0, 30.0]], rng), "back"),
    ])
}

/// Three coffins: begun on trestles, open against the wall, finished beside it.
fn workshop(cfg: &Cfg) -> Vec<Manifold> {
    let (l, w) = (24.0, 8.4);
    let mut out = Vec::new();
    let (x, y, top) = (-15.0, -13.8, ZF + 6.4);
    for q in [y + 5.0, y + 16.0] {
        // trestle: beam on two pairs of splayed legs
        out.push(bx(x - 4.6, x + 4.6, q - 0.8, q + 0.8, top - 1.6, top + 0.1));
        for sx in [-3.6, 3.6] {
            out.extend([-1.8, 1.8].map(|d| rod(v(x + sx, q + d, ZF - 0.2), v(x + sx, q + 0.15 * d, top - 0.9), cfg.pick(0.55, 0.7), 10)));
        }
    }
    out.push(coffin(cfg, l, w, 6.6, Coffin::Begun).translate(x, y, top));
    // saw on the bottom board, planks and shavings on the floor
    let t = cfg.pick(1.0, 1.3);
    let blade = plan(&[[-0.8, 0.0], [0.8, 0.0], [1.5, 6.0], [-1.5, 6.0]], 0.0, cfg.pick(0.7, 1.0));
    let grip = &bx(-1.7, 1.7, 5.6, 8.6, 0.0, 1.1) - &bx(-0.7, 0.7, 6.4, 7.8, -1.0, 2.0);
    out.push(union(&[blade, grip]).rotate(0.0, 0.0, 12.0).translate(x - 0.6, y + 9.6, top + t - 0.1));
    out.push(bx(-20.0, -17.2, 0.0, 9.0, ZF - 0.2, ZF + 1.0));
    out.push(bx(-19.4, -16.8, 1.2, 9.4, ZF + 0.9, ZF + 2.0));
    let xw = R[1] - T + 0.1;
    out.push(upright(&coffin(cfg, l, w, 5.0, Coffin::Open), v(xw, 10.6, ZF - 0.2)));
    out.push(upright(&coffin(cfg, l, w, 4.6, Coffin::Done), v(xw, 1.0, ZF - 0.2)));
    out
}

/// Stone table with a gutter, a body under a sheet, jars on a shelf and under it, a bucket for what runs off.
fn embalming(cfg: &Cfg) -> Manifold {
    let ([x0, x1, y0, y1], h) = ([-19.0, -2.0, 12.0, 18.8], ZF + 6.6);
    let g = cfg.pick(0.5, 0.6);
    let slab = bx(x0, x1, y0, y1, h - 1.6, h);
    let ring = &bx(x0 + 0.8, x1 - 0.8, y0 + 0.8, y1 - 0.8, h - 0.5, h + 1.0)
        - &bx(x0 + 0.8 + 2.0 * g, x1 - 0.8 - 2.0 * g, y0 + 0.8 + 2.0 * g, y1 - 0.8 - 2.0 * g, h - 1.0, h + 2.0);
    let drain = bx(x1 - 1.4, x1 + 1.0, YT - g, YT + g, h - 0.5, h + 1.0);
    let foot = |x: f64| {
        let side = [[13.1, ZF - 0.3], [17.7, ZF - 0.3], [17.7, h - 2.6], [18.7, h - 1.5], [12.1, h - 1.5], [13.1, h - 2.6]];
        prism(&side, x - 1.0, x + 1.0)
    };
    // the body: head, chest with folded hands, legs, feet
    let ball = |x: f64, z: f64, r: [f64; 3]| sphere(1.0, 24).scale(r[0], r[1], r[2]).translate(x, YT, h + z);
    let sheet = [
        ball(-16.6, 0.9, [1.4, 1.2, 1.3]),
        hull(&[ball(-14.2, 0.4, [1.0, 2.2, 1.4]), ball(-10.4, 0.4, [1.4, 1.9, 1.6])]),
        hull(&[ball(-10.4, 0.4, [1.4, 1.9, 1.5]), ball(-5.2, 0.3, [0.9, 1.3, 1.2])]),
        ball(-4.7, 0.8, [0.7, 1.2, 1.7]),
        hull(&[ball(-15.6, 0.0, [0.7, 0.9, 0.9]), ball(-14.4, 0.2, [0.7, 1.4, 1.1])]),
    ];
    let sheet = &union(&sheet) ^ &bx(x0, x1, y0, y1, h - 0.4, h + 9.0);
    let yw = R[3] - T;
    let zs = ZF + 13.0;
    let mut parts = vec![diff(&slab, &[ring, drain]), foot(-15.6), foot(-5.4), sheet, shelf(-20.0, -10.6, yw, zs, 3.0, 1.0)];
    for (k, x) in [-18.6, -15.4, -12.2].into_iter().enumerate() {
        parts.push(houses_jar(cfg, x, yw - 1.4, zs + 0.9, 1.15, [3.4, 2.6, 3.8][k]));
    }
    parts.push(jar(cfg, -10.6, YT, ZF, 1.9, 4.2, false));
    parts.push(houses_jar(cfg, -7.8, YT - 1.4, ZF - 0.2, 1.1, 3.6));
    let pail = &cone(-0.6, YT, ZF - 0.2, 1.4, 1.9, 3.4, 24) - &cone(-0.6, YT, ZF + 1.6, 1.0, 1.3, 3.0, 24);
    parts.push(pail);
    union(&parts)
}

/// Bracket beside the door with a coffin-shaped board on two hangers.
fn sign(cfg: &Cfg) -> Manifold {
    let (x, yw) = (-9.0, R[2]);
    let (z, y) = (39.6, yw - 4.0);
    let r = cfg.pick(0.65, 0.8);
    // foot at the lower end: the outline of a coffin 9.4 mm long, seen from the street's end
    let shape = |g: f64| [[-1.2 - g, -g], [1.2 + g, -g], [2.2 + g, 6.6], [1.4 + g, 9.4 + g], [-1.4 - g, 9.4 + g], [-2.2 - g, 6.6]];
    let zb = 27.0;
    // the board hangs in the plane of the wall's normal and shows both its faces along the street
    let board = |g: f64, t: f64| prism(&shape(g).map(|p| [y + p[0], zb + p[1]]), x - t, x + t);
    let c = cfg.pick(0.35, 0.5);
    let cross = [bx(x - 1.0, x + 1.0, y - c, y + c, zb + 2.6, zb + 8.6), bx(x - 1.0, x + 1.0, y - 1.3, y + 1.3, zb + 6.2 - c, zb + 6.2 + c)];
    let rim = &board(0.0, 0.95) - &board(-0.6, 2.0);
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, yw - 0.9, yw + 0.3, 32.6, 42.0),
        cyl_y(x, z, r, yw - 6.6, yw + 0.3, 14),
        sphere(r * 1.5, 16).translate(x, yw - 6.6, z),
        rod(v(x, yw - 0.4, 33.6), v(x, y - 0.6, z), r, 14),
        board(0.0, 0.65),
        rim,
    ];
    parts.extend(cross);
    parts.extend([-1.0, 1.0].map(|d| rod(v(x, y + d, zb + 9.0), v(x, y + d, z), cfg.pick(0.42, 0.6), 12)));
    union(&parts)
}

/// Graves for sale before the shop window, behind a railing.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![fence(cfg, -25.0, -10.4, ZG, 8.0).translate(0.0, -24.2, 0.0)];
    for (x, kind, h) in [(-22.4, 0, 8.4), (-17.4, 2, 9.2), (-12.6, 1, 7.4)] {
        parts.push(grave(cfg, kind, h).rotate(0.0, 0.0, rng.uniform(-6.0, 6.0)).translate(x, -20.4, ZG));
    }
    union(&parts)
}

/// Walls of the bay on two sides, open to the street; the shop carries the high side of the roof on a ledger.
fn bay(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (yb, z0) = (R[3], ZG + 0.4);
    let r = [R[1], XB, YF, yb];
    let lights = vec![window(-7.0, 8.6, 4.8, 8.4), window(6.0, 8.6, 4.8, 8.4)];
    let rear = vec![window(0.6, 11.0, 5.0, 11.0)];
    let mut walls = Vec::new();
    // (face, length, top, how far it runs into the shop, openings)
    for (face, l, zt, lap, ops) in [("right", yb - YF, 23.4, 0.0, lights), ("back", XB - R[1], 37.0, 0.3, rear)] {
        let joints = courses(cfg, l, z0 + 0.2, zt, rng, 0.3, cfg.choose([3.4, 4.0], [4.4, 5.0]), cfg.choose([5.0, 9.0], [8.0, 12.0]));
        let body = &bx(-l / 2.0, l / 2.0 + lap, 0.0, T, 1.4, zt) - &joints.rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        let facing = stone(cfg, l, 1.5, zt, rng, (face == "right") as i64);
        let cuts: Vec<Manifold> = ops.iter().map(|o| opening_cut(cfg, o, T)).collect();
        let dress: Vec<Manifold> = ops.iter().map(|o| opening_dress(cfg, o, "stone", T)).collect();
        let wall = union(&[vec![diff(&union(&[body, facing]), &cuts)], dress].concat());
        walls.push(face_xf(&wall, face, r[0], r[1], r[2], r[3]));
    }
    // both end under the slope of the roof
    let above = relief(&[[0.0, SLOPE], [40.0, SLOPE - 40.0], [40.0, 80.0], [0.0, 80.0]], 40.0, 40.0);
    let walls = &union(&walls) - &above;
    let (a, b) = (R[1] - 0.3, R[1] + 2.6);
    let ledger = relief(&[[a, 29.6], [b, 32.5], [b, SLOPE - b], [a, SLOPE - a]], -YF, yb - T + 0.2);
    // paved floor with the ruts of the hearse
    let floor = bx(R[1] - 0.1, XB - 0.1, YF, yb - 0.1, 1.2, z0);
    let mut cuts = flag_joints(cfg, R[1], XB - T, YF, yb - T, z0, rng, 5.0, &[]);
    cuts.extend([-4.7, 4.7].map(|d| bx(XH + d - 0.8, XH + d + 0.8, YF - 1.0, 17.0, z0 - 0.3, z0 + 1.0)));
    union(&[walls, ledger, diff(&floor, &cuts)])
}

/// Lean-to over the bay: lies on the ledger and on two walls, with a lip inside each wall.
fn bay_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y0, y1) = (R[1] + 1.0, 24.5, YF - 1.2, R[3] + 1.2);
    let under = |x: f64| SLOPE - x;
    let (tv, soffit) = (T * 2.0_f64.sqrt(), cfg.pick(0.9, 1.4));
    let slab = [
        [x0, under(x0)],
        [x1 - soffit, under(x1 - soffit)],
        [x1, under(x1 - soffit)],
        [x1, under(x1) + tv],
        [x0, under(x0) + tv],
    ];
    let q = 0.5_f64.sqrt();
    let (dir, n) = (v(-q, 0.0, q), v(q, 0.0, q));
    let eave = v(x1, (y0 + y1) / 2.0, under(x1) + tv);
    let put = |m: &Manifold| slope_xf(m, eave, dir.cross(n), dir, n);
    let rows = roof_rows(cfg, y1 - y0, (x1 - x0) / q, "slate", rng, None);
    // missing slates [row, middle, width] with the batten under them
    let lost = [[2.0, -9.0, 4.4], [5.0, 4.0, 5.2], [3.0, 11.0, 4.0]];
    let cuts = lost.map(|[k, e, w]| put(&bx(k * 2.6, k * 2.6 + 2.6, -0.3, 2.0, e - w / 2.0, e + w / 2.0)));
    let battens = lost.map(|[k, e, w]| put(&bx(k * 2.6 + 0.8, k * 2.6 + 1.8, -0.5, 0.15, e - w / 2.0 - 0.2, e + w / 2.0 + 0.2)));
    let lip = |a: f64, b: f64, d: f64| [[a, under(a) + 0.5], [b, under(b) + 0.5], [b, under(b) - d], [a, under(a) - d]];
    let (xi, yi) = (XB - T - CLEAR, R[3] - T - CLEAR);
    let mut parts = vec![diff(&union(&[relief(&slab, -y0, y1), put(&rows)]), &cuts)];
    parts.extend(battens);
    parts.push(relief(&lip(xi - 1.6, xi, 2.4), -(YF + 1.0), yi));
    parts.push(relief(&lip(R[1] + 3.0, xi - 0.5, 2.4), -(yi - 1.6), yi));
    union(&parts)
}

/// Hearse, its middle at x = 0: bed on two axles, coffin, canopy with crosses on four posts, box seat, shafts on the ground.
fn hearse(cfg: &Cfg) -> Manifold {
    let z0 = ZG;
    let (zb, w) = (9.0, 3.7);
    let mut parts = vec![bx(-w, w, -7.0, 15.0, zb - 1.4, zb)];
    for (y, r) in [(-3.0, 3.6), (11.0, 4.5)] {
        let z = z0 + r;
        parts.push(cyl_x(y, z, 0.7, -4.9, 4.9, 16));
        parts.push(prism(&[[y - 0.8, z], [y + 0.8, z], [y + 1.8, zb - 1.0], [y - 1.8, zb - 1.0]], -2.6, 2.6));
        parts.extend([-4.7, 4.7].map(|x| wheel(cfg, x, y, z0, r, 8)));
        parts.extend([-5.3, 5.3].map(|x| sphere(0.85, 14).translate(x, y, z)));
    }
    // side boards with panels
    let g = cfg.pick(0.2, 0.3);
    for s in [-1.0, 1.0] {
        let x = s * (w - 0.6);
        let panels: Vec<Manifold> =
            [-5.4, 1.2, 7.8].map(|y| &bx(s * w - 0.3, s * w + 0.3, y + 0.5, y + 6.0, zb - 0.9, zb + 1.3) - &bx(s * w - 1.0, s * w + 1.0, y + 0.5 + 2.0 * g, y + 6.0 - 2.0 * g, zb - 0.9 + 2.0 * g, zb + 1.3 - 2.0 * g)).to_vec();
        parts.push(diff(&bx(x - 0.6, x + 0.6, -6.0, 14.6, zb - 1.4, zb + 1.8), &panels));
        for y in [-5.2, 13.8] {
            parts.push(cyl(x, y, zb - 0.2, 0.6, 11.0, 16));
            parts.push(sphere(0.95, 14).translate(x, y, zb + 5.0));
        }
    }
    // canopy: 45 degrees inside and outside
    let roof = [[-4.4, 18.8], [-3.4, 18.8], [0.0, 22.2], [3.4, 18.8], [4.4, 18.8], [4.4, 19.6], [0.0, 24.0], [-4.4, 19.6]];
    parts.push(relief(&roof, 6.4, 15.0));
    for y in [-5.6, 14.2] {
        let c = cfg.pick(0.5, 0.65);
        parts.push(bx(-c, c, y - c, y + c, 23.0, 27.2));
        parts.push(bx(-1.5, 1.5, y - c, y + c, 25.2, 25.2 + 2.0 * c));
    }
    parts.push(coffin(cfg, 16.0, 5.0, 3.8, Coffin::Done).translate(0.0, -2.6, zb - 0.1));
    // seat of the driver, shafts
    parts.push(hull(&[bx(-3.0, 3.0, -8.8, -6.6, zb + 1.0, zb + 2.4), bx(-3.0, 3.0, -7.0, -6.6, zb - 1.4, zb)]));
    for s in [-1.0, 1.0] {
        parts.push(rod(v(s * 2.0, -4.0, z0 + 4.2), v(s * 2.6, -15.4, ZG + 0.4), cfg.pick(0.6, 0.75), 12));
    }
    parts.push(rod(v(-2.6, -15.4, ZG + 0.4), v(2.6, -15.4, ZG + 0.4), cfg.pick(0.6, 0.75), 12));
    union(&parts)
}
