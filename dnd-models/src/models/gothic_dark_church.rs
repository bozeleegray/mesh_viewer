//! Haunted Gothic Town (#141), batch 3: Desecrated Church (#147), 3x3. Nave with a broken rose window over the portal, a
//! defiled altar, pews standing and overturned; a bell tower with a cracked bell at the front right; an aisle at the left
//! whose rear bay has collapsed. Graves behind a railing.
//!
//! Units mm, Z up, front = -Y. Prints: church (with plate), roof, roof_aisle, belfry, spire.
use crate::geom::v;
use crate::kits::capital::{bell, relief};
use crate::kits::eth_house::{buttress, courses};
use crate::kits::gothic::{
    Lean, Roof, Wear, ZF, ZG, bare_tree, boarded, candelabrum, cobweb, dead_ivy, doorway, fence, gargoyle, grave, party_wall,
    pew, rose_window, stone, stone_skin, storey, wet_plate, window,
};
use crate::kits::infernal::octagon;
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin::{beam, column_stump, crack, mound, rubble, step_cuts};
use crate::kits::ruin_props::{eye, skull};
use crate::kits::underdark::filled;
use crate::kits::village::{CLEAR, G, T, arange, bx, cyl, cyl_y, diff, hull, prism, rod, sphere, union};
use crate::kits::village_walls::{floorboards, lip_frame, opening_cut, opening_dress, roof_rows, slope_xf};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Nave and tower [x0, x1, y0, y1]. They share the wall between x = 9.6 and x = 12.
const RN: [f64; 4] = [-16.0, 12.0, -30.0, 34.0];
const RT: [f64; 4] = [9.6, 31.0, -31.0, -9.6];
/// Aisle: outer left face, front and back. Its roof covers it up to YR; the bay behind has collapsed.
const XL: f64 = -31.0;
const YL: [f64; 2] = [-18.0, 26.0];
const YR: f64 = 9.0;
/// The underside of the aisle's roof is the plane z = SLOPE + x.
const SLOPE: f64 = 55.0;
/// Head of the nave and foot of the belfry, head of the belfry.
const ZN: f64 = 52.0;
const ZT: f64 = 84.0;
/// Middles of the nave and of the tower.
const XN: f64 = (RN[0] + RN[1]) / 2.0;
const YN: f64 = (RN[2] + RN[3]) / 2.0;
const XT: f64 = (RT[0] + RT[1]) / 2.0;
const YT: f64 = (RT[2] + RT[3]) / 2.0;
/// Middle, height and radius of the rose window over the portal.
const ROSE: [f64; 2] = [43.6, 5.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(147);
    let rng = &mut rng;
    let church = church(cfg, rng);
    let nave = Roof {
        r: RN,
        z: ZN,
        pitch: 60.0,
        sag: 2.4,
        over: [1.2, 1.2],
        gable: "stone",
        window: Some(window(0.0, ZN + 5.0, 4.0, 9.0)),
        stack: None,
        lost: &[
            [-1.0, -22.0, 3.0, 5.0],
            [-1.0, -9.0, 6.0, 4.4],
            [-1.0, 4.0, 2.0, 5.2],
            [-1.0, 17.0, 5.0, 5.0],
            [-1.0, 26.0, 8.0, 4.4],
            [1.0, -4.0, 4.0, 5.0],
            [1.0, 8.0, 7.0, 4.4],
            [1.0, 14.0, 1.0, 5.0],
            [1.0, 25.0, 4.0, 5.2],
        ],
    };
    let roof = &nave.build(cfg, rng) + &nave.cresting(cfg, rng);
    // room for the tower, whose quoins stand 0.5 mm proud
    let roof = &roof - &bx(RT[0] - 0.8, 60.0, -60.0, RT[3] + 0.8, 0.0, 200.0);
    let (aisle, belfry, spire) = (roof_aisle(cfg, rng), belfry(cfg, rng), spire(cfg, rng));
    filled(vec![("church", church), ("roof", roof), ("roof_aisle", aisle), ("belfry", belfry), ("spire", spire)])
}

fn cracked(u: f64, z: f64, s: f64) -> Wear {
    Wear::Crack(vec![[u, z], [u + s * 1.4, z - 3.6], [u - s * 0.6, z - 7.4], [u + s * 1.0, z - 11.0], [u - s * 0.2, z - 14.6]])
}

fn on(m: &Manifold, r: [f64; 4], face: &str) -> Manifold {
    face_xf(m, face, r[0], r[1], r[2], r[3])
}

fn church(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let tall = |u: f64| window(u, 15.0, 5.2, 24.0);
    let high = |u: f64| window(u, 44.4, 3.6, 6.4);
    // u runs along +y on the right side and along -y on the left side
    let arcade = [-9.6, 3.4, 16.4].map(|y| doorway(YN - y, ZF, 9.0, 25.0));
    let mut left = arcade.to_vec();
    left.extend([-9.6, 3.4, 16.4, 27.6].map(|y| high(YN - y)));
    let east = [window(-7.8, 15.0, 4.4, 22.0), window(0.0, 15.0, 5.6, 29.0), window(7.8, 15.0, 4.4, 22.0)];
    let right = [tall(0.0 - YN), tall(13.0 - YN), tall(26.0 - YN)];
    let ops = [("front", vec![doorway(0.0, ZF, 11.0, 30.0)]), ("left", left), ("right", right.to_vec()), ("back", east.to_vec())];
    let wear = [
        ("front", vec![cracked(-9.4, 50.0, 1.0)]),
        ("left", vec![cracked(YN - 22.6, 51.0, 1.0), cracked(YN + 23.0, 40.0, -1.0)]),
        ("right", vec![cracked(20.0 - YN, 50.0, 1.0)]),
        ("back", vec![cracked(-11.6, 50.0, -1.0)]),
    ];
    let nave = storey(cfg, RN, [1.4, ZN, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, ZN), rng);
    let slit = |u: f64, z: f64| window(u, z, 3.4, 11.0);
    let ops = [("front", vec![slit(0.0, 14.0), slit(0.0, 34.0)]), ("right", vec![slit(0.0, 14.0), slit(0.0, 34.0)]), ("back", vec![slit(-2.0, 30.0)])];
    let wear = [("front", vec![cracked(-5.6, 46.0, 1.0)]), ("right", vec![cracked(5.6, 32.0, -1.0)])];
    let tower = storey(cfg, RT, [1.4, ZN, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, ZN), rng);
    let shell = party_wall(cfg, (&nave, RN, ZN), (&tower, RT, ZN), &doorway(-20.4, ZF, 9.0, 30.0));
    let [zr, r] = ROSE;
    let [tracery, hole] = rose_window(cfg, 0.0, zr, r, [12.0, 118.0]);
    // the stones make room for the moldings
    let clear = cyl_y(0.0, zr, r + 2.2, -3.0, -0.05, 64);
    let mut joints = flag_joints(cfg, RN[0] + T, RN[1] - T, RN[2] + T, RN[3] - T, ZF, rng, 6.0, &[]);
    joints.extend(flag_joints(cfg, RT[0] + T, RT[1] - T, RT[2] + T, RT[3] - T, ZF, rng, 5.0, &[]));
    joints.extend([hole, clear].map(|m| on(&m, RN, "front")));

    let dry = [RN, RT, [XL, RN[0] + 1.0, YL[0], YL[1]]];
    let mut parts = vec![
        wet_plate(cfg, 1.5 * G, 1.5 * G, rng, &dry, &[[-22.0, -32.4, 2.6], [18.0, 12.6, 1.8], [34.4, 8.6, 2.2]], 26),
        diff(&shell, &joints),
        on(&tracery, RN, "front"),
        // two worn steps before the portal
        bx(XN - 8.4, XN + 8.4, RN[2] - 4.6, RN[2] + 0.2, 1.2, ZG + 0.3),
        bx(XN - 7.0, XN + 7.0, RN[2] - 2.4, RN[2] + 0.2, 1.2, ZF - 0.1),
        aisle(cfg, rng),
        on(&boarded(cfg, &right[1], 4, rng), RN, "right"),
        on(&dead_ivy(cfg, &[[12.8, 2.0], [11.6, 10.0], [12.8, 18.0], [11.4, 26.0], [12.6, 34.0]], rng), RN, "back"),
        on(&dead_ivy(cfg, &[[-7.6, 2.0], [-6.2, 9.0], [-8.0, 16.0], [-6.4, 23.0], [-7.6, 30.0]], rng), RT, "right"),
    ];
    // buttresses; the ones at the corners carry gargoyles
    for y in [6.5, 19.5] {
        parts.push(on(&buttress(cfg, 42.0, 3.6, 4.6, false).translate(y - YN, 0.0, ZG), RN, "right"));
    }
    parts.push(pier(cfg, 38.0).rotate(0.0, 0.0, 90.0).translate(RN[1], RN[3] - 2.0, 0.0));
    parts.push(pier(cfg, 38.0).rotate(0.0, 0.0, -90.0).translate(RN[0], RN[3] - 2.0, 0.0));
    parts.push(pier(cfg, 38.0).translate(RN[0] + 2.2, RN[2], 0.0));
    parts.push(pier(cfg, 44.0).translate(RT[1] - 2.2, RT[2], 0.0));
    parts.push(pier(cfg, 44.0).rotate(0.0, 0.0, 90.0).translate(RT[1], RT[3] - 2.2, 0.0));
    parts.extend(inside(cfg, rng));
    parts.extend(yard(cfg, rng));
    union(&parts)
}

/// Buttress before the plane y = 0 with a gargoyle on its head.
fn pier(cfg: &Cfg, h: f64) -> Manifold {
    let step = h * 0.5;
    let side = [[0.3, 1.2], [0.3, h], [-3.2, h], [-3.2, step + 2.2], [-4.8, step], [-4.8, 1.2]];
    let foot = hull(&[bx(-2.5, 2.5, -5.4, 0.3, 1.2, ZG + 1.8), bx(-1.9, 1.9, -4.8, 0.3, 1.2, ZG + 3.0)]);
    let cap = hull(&[bx(-1.9, 1.9, -3.2, 0.3, h - 1.0, h - 0.9), bx(-2.6, 2.6, -3.9, 0.3, h - 0.2, h + 0.6)]);
    union(&[prism(&side, -1.9, 1.9), foot, cap, gargoyle(cfg, 0.95).translate(0.0, -1.8, h + 0.6)])
}

/// Aisle: outer wall and end walls under a lean-to; from YR on they are broken down, and the vault lies on the floor.
fn aisle(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [y0, y1] = YL;
    let r = [XL, RN[0] + 0.2, y0, y1];
    let ym = (y0 + y1) / 2.0;
    let light = |y: f64| window(ym - y, 9.0, 4.6, 12.4);
    // broken top along u, which runs against y on the left face
    let fall = [[ym - y1, 6.0], [ym - 23.0, 9.4], [ym - 18.0, 4.6], [ym - 14.0, 8.0], [ym - 11.0, 15.0], [ym - YR + 0.4, 22.6], [ym - YR + 1.0, 29.0], [ym - y0, 29.0]];
    let rear = [[-7.7, 20.0], [-3.0, 12.0], [2.0, 5.0], [7.7, 7.0]];
    let mut walls = Vec::new();
    for (face, l, zt, ops, prof) in [
        ("left", y1 - y0, 29.0, vec![light(-11.0), light(1.6)], &fall[..]),
        ("front", r[1] - r[0], 40.0, vec![window(-1.0, 9.0, 5.0, 15.0)], &[][..]),
        ("back", r[1] - r[0], 24.0, Vec::new(), &rear[..]),
    ] {
        let li = l - 2.0 * T;
        let joints = courses(cfg, li, ZF + 0.2, zt, rng, 0.3, cfg.choose([3.4, 4.0], [4.4, 5.0]), cfg.choose([5.0, 9.0], [8.0, 12.0]));
        let body = &bx(-l / 2.0, l / 2.0, 0.0, T, 1.4, zt) - &joints.rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0);
        let facing = stone(cfg, l, 1.5, zt, rng, (face == "left") as i64);
        let mut cuts: Vec<Manifold> = ops.iter().map(|o| opening_cut(cfg, o, T)).collect();
        if !prof.is_empty() {
            cuts.extend(step_cuts(cfg, -l / 2.0, l / 2.0, prof, ZG, zt, rng, T, None, None));
        }
        let dress: Vec<Manifold> = ops.iter().map(|o| opening_dress(cfg, o, "stone", T)).collect();
        walls.push(on(&union(&[vec![diff(&union(&[body, facing]), &cuts)], dress].concat()), r, face));
    }
    // what stands ends under the slope of the roof; nothing reaches into the nave
    let above = relief(&[[-50.0, SLOPE - 50.0], [RN[0] + 1.0, SLOPE + RN[0] + 1.0], [RN[0] + 1.0, 90.0], [-50.0, 90.0]], 40.0, 40.0);
    let walls = &(&union(&walls) - &above) - &bx(RN[0] + 0.3, 0.0, -40.0, 40.0, 0.0, 90.0);
    // ledger on the wall of the nave, broken off in the open bay
    let (a, b) = (RN[0] + 0.3, RN[0] - 2.6);
    let side = [[b, 34.5], [a, 31.6], [a, SLOPE + a], [b, SLOPE + b]];
    let ledger = &relief(&side, -(y0 + T - 0.2), 15.2) - &step_ends();
    let paving = flag_joints(cfg, XL + T, RN[0], y0 + T, y1 - T, ZF, rng, 5.6, &[]);
    let floor = diff(&bx(XL + 0.1, RN[0] + 0.2, y0 + 0.1, y1 - 0.1, 1.2, ZF), &paving);
    let heap = mound(-23.6, 18.6, 7.4, 8.6, 5.4);
    let heap = rubble(cfg, &heap, [XL + 1.0, RN[0] - 0.6, YR + 1.0, y1 - 1.0], rng, 46, [1.8, 3.8], ZF - 0.2, &[], 0.6, &[]);
    // it has spilled over the broken wall
    let spill = rubble(cfg, &mound(-32.8, 18.8, 4.6, 6.8, 2.6), [-37.2, XL + 0.6, 12.0, 25.6], rng, 18, [1.6, 3.0], ZG - 0.2, &[], 0.5, &[]);
    // rafters under the fallen stones
    let timbers = [
        beam(cfg, v(-28.0, 11.4, ZF + 0.8), v(-19.6, 21.0, ZF + 11.0), 1.9, rng, [true, true], true, None, 10.0),
        beam(cfg, v(-20.0, 12.0, ZF + 0.8), v(-27.4, 22.4, ZF + 8.4), 1.9, rng, [true, true], false, None, 24.0),
        beam(cfg, v(-34.8, 15.0, ZG + 0.6), v(-27.4, 17.4, ZF + 9.0), 1.9, rng, [true, true], false, None, 0.0),
    ];
    union(&[vec![walls, ledger, floor, heap, spill], timbers.to_vec()].concat())
}

/// Takes the end of the ledger off along a slanting break.
fn step_ends() -> Manifold {
    hull(&[bx(-30.0, 0.0, 14.6, 30.0, 28.0, 28.1), bx(-30.0, 0.0, 11.4, 30.0, 44.0, 44.1)])
}

/// Nave: pews in all states, the altar on its steps, font, fallen cross, a skull on the lectern.
fn inside(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let z = ZF;
    let l = 8.0;
    let (xl, xr) = (XN - 6.8, XN + 6.6);
    let stand = |x: f64, y: f64, a: f64| pew(cfg, l).translate(0.0, -1.9, -0.2).rotate(0.0, 0.0, a).translate(x, y, z);
    // on its back, on its face; both lie on the floor
    let back = |x: f64, y: f64, a: f64| pew(cfg, l).rotate(90.0, 0.0, a).translate(x, y, z + 0.1);
    let face = |x: f64, y: f64, a: f64| pew(cfg, l).rotate(-90.0, 0.0, a).translate(x, y, z + 3.6);
    let mut out = vec![
        stand(xl, -14.0, 0.0),
        stand(xl, -6.6, 4.0),
        back(xl + 0.6, 5.4, 14.0),
        stand(xr, -13.6, -3.0),
        face(xr - 0.6, -8.4, -12.0),
        stand(xr, 3.0, 0.0),
        // one thrown across another
        pew(cfg, l).rotate(0.0, 24.0, 68.0).translate(xr - 1.6, 5.4, z + 1.5),
    ];
    // altar on two steps
    let ya = 26.4;
    let ax = XN;
    let top = z + 2.2 + 7.2;
    out.push(bx(ax - 11.4, ax + 11.4, 19.6, RN[3] - T + 0.1, z - 0.2, z + 1.1));
    out.push(bx(ax - 8.2, ax + 8.2, 21.8, RN[3] - T + 0.1, z - 0.2, z + 2.2));
    let block = union(&[
        bx(ax - 5.4, ax + 5.4, ya - 2.3, ya + 2.3, z + 2.0, top - 1.2),
        hull(&[bx(ax - 5.4, ax + 5.4, ya - 2.3, ya + 2.3, top - 1.9, top - 1.8), bx(ax - 6.1, ax + 6.1, ya - 3.0, ya + 3.0, top - 1.2, top)]),
        bx(ax - 5.9, ax + 5.9, ya - 2.8, ya + 2.8, z + 2.0, z + 3.2),
        // the sign of another god over what was carved there
        eye(cfg, 1.7, cfg.pick(0.6, 0.8), true).translate(ax, ya - 2.3, z + 6.2),
    ]);
    // split from top to foot; channels run from the middle of the table over its edge
    let split = [[ax + 4.0, top + 0.5], [ax + 3.0, top - 2.4], [ax + 4.2, top - 4.6], [ax + 3.2, top - 7.4]];
    let g = cfg.pick(0.35, 0.5);
    let mut cuts = vec![crack(cfg, &split, ya - 3.0, 1.6)];
    cuts.extend([-2.6, 0.0, 2.6].map(|x| bx(ax + x - g, ax + x + g, ya - 4.0, ya + 0.4, top - 0.45, top + 1.0)));
    cuts.push(bx(ax - 2.6 - g, ax + 2.6 + g, ya + 0.4 - g, ya + 0.4 + g, top - 0.45, top + 1.0));
    out.push(diff(&block, &cuts));
    out.push(skull(ax, ya + 1.4, top - 0.1, 1.1, 0.0));
    // candle stumps in their own wax
    for (x, y, h) in [(ax - 4.8, ya + 1.2, 2.4), (ax - 3.7, ya - 0.6, 1.4), (ax + 4.8, ya + 0.8, 1.8)] {
        out.push(sphere(1.0, 16).scale(1.1, 1.1, 0.5).translate(x, y, top));
        out.push(cyl(x, y, top - 0.1, cfg.pick(0.6, 0.8), h, 16));
    }
    out.push(candelabrum(cfg, 10.0).translate(ax - 9.6, 24.4, z + 1.0));
    // the other one has been knocked over
    out.push(candelabrum(cfg, 10.0).rotate(0.0, 0.0, 90.0).rotate(0.0, 90.0, -58.0).translate(ax + 3.0, 18.4, z + 1.1));
    // the great cross, torn down, leans head first on the steps
    let c = cfg.pick(0.8, 1.0);
    let cross = union(&[bx(-c, c, -c, c, -14.0, 5.6), bx(-4.4, 4.4, -c, c, -1.2 - c, c - 1.2), cyl_y(0.0, -1.2, 1.9, -c - 0.4, c + 0.4, 28)]);
    out.push(cross.rotate(180.0, 0.0, 0.0).rotate(-24.0, 0.0, 0.0).rotate(0.0, 0.0, -20.0).translate(ax + 8.0, 25.6, z + 6.1));
    // font with a broken rim, near the door
    let (fx, fy) = (XN - 8.2, -23.4);
    out.push(column_stump(cfg, fx, fy, z, 5.4, 1.5, rng));
    let bowl = &octagon(fx, fy, z + 3.4, z + 6.8, 1.5, Some(3.2)) - &sphere(1.0, 24).scale(2.4, 2.4, 1.9).translate(fx, fy, z + 6.9);
    out.push(&bowl - &bx(fx - 4.0, fx - 1.3, fy - 1.4, fy + 1.9, z + 5.4, z + 9.0));
    // foot of the tower: the end of the bell rope in coils, a bench of stone
    let coil = |r: f64, z: f64| &cyl(XT, YT, z, r + 0.6, 1.2, 32) - &cyl(XT, YT, z - 1.0, r - 0.6, 3.0, 24);
    out.push(union(&[coil(2.3, z - 0.2), coil(1.9, z + 0.7), sphere(0.9, 16).translate(XT + 1.9, YT, z + 2.0)]));
    out.push(bx(RT[1] - T - 3.4, RT[1] - T + 0.1, RT[2] + T + 1.2, RT[3] - T - 1.2, z - 0.2, z + 4.0));
    out.push(cobweb(cfg, v(26.4, -13.8, z + 15.0), &[v(28.8, -15.4, z + 17.0), v(28.8, -14.6, z + 11.0), v(26.0, -11.8, z + 10.0), v(23.4, -11.8, z + 15.6)]));
    out
}

/// Graves behind a railing, a dead tree.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let e = 1.5 * G - 1.4;
    let along = |m: Manifold, x: f64| m.rotate(0.0, 0.0, 90.0).translate(x, 0.0, 0.0);
    let mut out = vec![
        along(fence(cfg, -3.0, 17.4, ZG, 11.0), e),
        along(fence(cfg, 16.6, e, ZG, 11.0), e),
        fence(cfg, 19.0, e + 0.85, ZG, 11.0).translate(0.0, e, 0.0),
        fence(cfg, -e - 0.85, -20.0, ZG, 11.0).translate(0.0, -e, 0.0),
        along(fence(cfg, -e, -21.0, ZG, 11.0), -e),
    ];
    for (x, y, kind, h, a) in [(22.0, 0.6, 2, 9.6, 5.0), (29.0, 1.4, 1, 8.0, -6.0), (23.0, 14.6, 0, 9.2, -4.0), (30.6, 16.4, 2, 8.6, 9.0), (-27.6, -23.0, 1, 8.4, 4.0)] {
        out.push(grave(cfg, kind, h).rotate(0.0, 0.0, a).translate(x, y, ZG));
        let hill = sphere(1.0, 24).scale(2.7, 3.8, 1.2).translate(x, y - 4.6, ZG - 0.1);
        out.push(&hill ^ &bx(-e, e, -e + 1.2, e, 1.0, 9.0));
    }
    // an open grave, the spade still in the heap
    out.push(rubble(cfg, &mound(24.0, 26.4, 3.6, 5.6, 2.2), [20.4, 27.6, 20.8, 32.0], rng, 14, [1.2, 2.2], ZG - 0.2, &[], 0.5, &[]));
    let r = cfg.pick(0.55, 0.7);
    let spade = union(&[
        hull(&[bx(-1.3, 1.3, -0.5, 0.5, 2.0, 3.6), bx(-0.7, 0.7, -0.5, 0.5, 0.0, 0.4)]),
        cyl(0.0, 0.0, 3.0, r, 7.4, 12),
        rod(v(-1.4, 0.0, 10.4), v(1.4, 0.0, 10.4), r, 12),
    ]);
    out.push(spade.rotate(-9.0, 7.0, 20.0).translate(24.2, 26.4, ZG + 1.0));
    out.push(bare_tree(cfg, v(31.4, 25.6, 1.7), 33.0, [18.6, 37.6, 10.0, 37.4, 42.0], rng));
    out
}

/// Lean-to over the front bays of the aisle: lies on the ledger, the outer wall and the front wall; broken off at the back.
fn roof_aisle(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (e, x1, y0) = (XL - 1.1, RN[0] - 1.0, YL[0] - 1.2);
    let under = |x: f64| SLOPE + x;
    let (tv, s) = (T * 2.0_f64.sqrt(), cfg.pick(0.9, 1.4));
    let slab = [[e, under(e + s)], [e + s, under(e + s)], [x1, under(x1)], [x1, under(x1) + tv], [e, under(e) + tv]];
    let q = 0.5_f64.sqrt();
    let (dir, n) = (v(q, 0.0, q), v(-q, 0.0, q));
    // the slates' frame: a up the slope, b off it, e against y
    let eave = v(e, 0.0, under(e) + tv);
    let put = |m: &Manifold| slope_xf(m, eave, dir.cross(n), dir, n);
    let ym = (y0 + YR) / 2.0;
    let len = (x1 - e) / q;
    let rows = roof_rows(cfg, YR - y0, len, "slate", rng, None).translate(0.0, 0.0, -ym);
    let gap = |k: f64, y: f64, w: f64, b0: f64, b1: f64, a0: f64, a1: f64| bx(k * 2.6 + a0, k * 2.6 + a1, b0, b1, -y - w / 2.0, w / 2.0 - y);
    let lost = [[1.0, -12.0, 4.4], [4.0, -4.0, 5.2], [6.0, -14.0, 4.0], [2.0, 2.0, 5.0]];
    let mut cuts: Vec<Manifold> = lost.map(|[k, y, w]| put(&gap(k, y, w, -0.3, 2.0, 0.0, 2.6))).to_vec();
    // the broken end steps back row by row
    let rows_n = (len / 2.6).ceil() as usize;
    let back = [1.4, 2.8, 0.6, 3.6, 2.0, 0.0, 2.6, 1.2, 3.2, 0.8];
    cuts.extend((0..rows_n).map(|k| {
        let d = back[k % back.len()];
        let (lo, hi) = (if k == 0 { -4.0 } else { k as f64 * 2.6 }, if k + 1 == rows_n { len + 6.0 } else { (k + 1) as f64 * 2.6 });
        put(&bx(lo, hi, -T - 1.0, 3.0, -YR - 1.0, -YR + d))
    }));
    let battens = lost.map(|[k, y, w]| put(&gap(k, y, w + 0.4, -0.5, 0.15, 0.8, 1.8)));
    // locating lips inside the outer wall and the front wall
    let lip = |a: f64, b: f64, d: f64| [[a, under(a) - d], [b, under(b) - d], [b, under(b) + 0.5], [a, under(a) + 0.5]];
    let (xi, yi) = (XL + T + CLEAR, YL[0] + T + CLEAR);
    let mut parts = vec![
        diff(&union(&[relief(&slab, -y0, YR), put(&rows)]), &cuts),
        relief(&lip(xi, xi + 1.6, 2.4), -yi, YR - 5.0),
        relief(&lip(xi + 0.5, RN[0] - 3.2, 2.4), -yi, yi + 1.6),
    ];
    parts.extend(battens);
    // purlins stick out of the break
    for (x, reach) in [(-28.4, 3.6), (-23.6, 2.4), (-19.4, 4.2)] {
        let z = under(x) + tv / 2.0;
        parts.push(beam(cfg, v(x, YR - 7.0, z), v(x, YR + reach, z), 1.6, rng, [false, true], false, None, 45.0));
    }
    union(&parts)
}

/// Bell storey: pointed openings on all sides, the cracked bell in its frame, a trap in the floor.
fn belfry(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = ZN + 2.0;
    let o = doorway(0.0, zf + 6.0, 8.0, 18.0);
    let ops = ["front", "right", "back", "left"].map(|f| (f, vec![o]));
    let short = |u: f64, z: f64, s: f64| Wear::Crack(vec![[u, z], [u + s * 1.2, z - 3.0], [u - s * 0.4, z - 6.0], [u + s * 0.8, z - 9.0]]);
    let wear = [("front", vec![short(8.0, 82.6, -1.0)]), ("right", vec![short(-7.6, 70.0, 1.0)])];
    let w = RT[1] - RT[0];
    let shell = storey(cfg, RT, [ZN, ZT, zf], &ops, &wear, "stone", &stone_skin(cfg, ZN, ZT), rng);
    let trap = bx(XT - 6.0, XT - 1.0, YT + 1.4, YT + 5.4, ZN - 4.0, zf + 1.0);
    let boards = floorboards(w, w, zf, T, cfg.pick(2.8, 3.6)).translate(XT, YT, 0.0);
    let mut parts = vec![
        diff(&shell, &[boards, trap]),
        lip_frame(w, w, ZN + 0.5, 3.5, T, 1.6, 0.0).translate(XT, YT, 0.0),
        &bx(XT - 6.9, XT - 0.1, YT + 0.5, YT + 6.3, zf - 0.4, zf + 0.8) - &bx(XT - 6.0, XT - 1.0, YT + 1.4, YT + 5.4, zf - 1.0, zf + 2.0),
    ];
    // sills; on the left the roof of the nave stands too close
    for f in ["front", "right", "back"] {
        parts.push(on(&bx(-6.4, 6.4, -1.0, 0.3, zf + 4.8, zf + 6.0), RT, f));
    }
    // frame: two trestles and the headstock across them
    let zh = 77.6;
    for s in [-1.0, 1.0] {
        let y = YT + s * 7.0;
        for d in [-1.0, 1.0] {
            let leg = |z: f64, x: f64| bx(XT + x - 0.9, XT + x + 0.9, y - 0.9, y + 0.9, z, z + 0.1);
            parts.push(hull(&[leg(zf - 0.2, d * 4.4), leg(zh + 1.0, d * 0.6)]));
        }
        parts.push(bx(XT - 3.0, XT + 3.0, y - 0.7, y + 0.7, zf + 9.0, zf + 10.8));
    }
    parts.push(bx(XT - 1.2, XT + 1.2, YT - 7.9, YT + 7.9, zh - 1.2, zh + 1.2));
    // the bell hangs askew; a crack runs up from its lip, where a piece has broken out
    let r = 4.8;
    let m = bell(cfg, 0.0, 0.0, -1.8, r, 8.6);
    let groove = cfg.pick(0.35, 0.5);
    let zig = [[-0.4, -12.0], [0.8, -8.6], [-0.6, -6.4], [0.5, -4.2]];
    let split: Vec<Manifold> = zig
        .windows(2)
        .map(|q| hull(&[q[0], q[1]].map(|p| bx(p[0] - groove, p[0] + groove, -9.0, -1.6, p[1] - 0.2, p[1] + 0.2))))
        .collect();
    let chip = hull(&[bx(-2.0, 1.4, -9.0, -2.6, -13.0, -12.9), bx(-0.6, 0.6, -9.0, -3.0, -9.3, -9.2)]);
    let bands = [(-4.0, 0.56), (-8.4, 0.75)].map(|(z, k)| &cyl(0.0, 0.0, z, r * k + 0.45, 0.9, 48) - &cyl(0.0, 0.0, z - 1.0, r * 0.4, 3.0, 24));
    let m = diff(&union(&[vec![m], bands.to_vec()].concat()), &[split, vec![chip]].concat());
    // clapper under the mouth, the rope down through the floor
    let clapper = [rod(v(0.0, 0.0, -9.0), v(0.0, 0.0, -12.6), 0.7, 12), sphere(1.3, 18).translate(0.0, 0.0, -12.8)];
    let m = union(&[vec![m], clapper.to_vec()].concat()).rotate(0.0, 11.0, 0.0).translate(XT, YT, zh);
    parts.push(m);
    let rope = cfg.pick(0.55, 0.7);
    let end = v(XT - 12.8 * 11.0_f64.to_radians().sin(), YT, zh - 12.6);
    parts.push(rod(end, v(XT - 1.6, YT, zf - 0.2), rope, 12));
    union(&parts)
}

/// Leaning slate spire on a square slab, eight-sided, with gargoyles at the corners and a bent cross; lifts off.
fn spire(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = (RT[1] - RT[0]) / 2.0;
    let z0 = ZT + 2.4;
    let (a0, a1, tall) = (9.0, 0.9, 40.0);
    let slope = (a0 - a1) / tall;
    let row = cfg.pick(2.6, 3.4);
    let n = (tall / row).round() as usize;
    let dz = tall / n as f64;
    let at = |z: f64| a0 - slope * z;
    let mut slates = vec![octagon(0.0, 0.0, z0 - 0.4, z0 + tall, a0, Some(a1))];
    let mut joints = Vec::new();
    for k in 0..n {
        let z = k as f64 * dz;
        let butt = cfg.pick(0.45, 0.6);
        // a row: a blunt lower edge, then back to the surface of the next one
        let blunt = cfg.pick(0.7, 0.9);
        slates.push(octagon(0.0, 0.0, z0 + z, z0 + z + blunt, at(z) + butt, None));
        slates.push(octagon(0.0, 0.0, z0 + z + blunt - 0.01, z0 + z + dz + 0.1, at(z) + butt, Some(at(z + dz) + 0.05)));
        if !cfg.fdm && at(z) > 2.4 {
            // upright joints on the eight sides
            let side = at(z) * 2.0 * (std::f64::consts::PI / 8.0).tan();
            for f in 0..8 {
                for u in arange(-side / 2.0 + rng.uniform(0.9, 2.6), side / 2.0 - 0.7, 3.2) {
                    let cut = bx(u - 0.17, u + 0.17, -at(z) - 2.0, -at(z) + 0.1, z0 + z - 0.01, z0 + z + dz);
                    joints.push(cut.rotate(0.0, 0.0, 45.0 * f as f64));
                }
            }
        }
    }
    // places where slates are gone
    for (f, k, w) in [(0, 2, 3.4), (1, 6, 2.8), (3, 3, 3.6), (6, 4, 3.4), (7, 1, 4.0)] {
        let z = k as f64 * dz;
        joints.push(bx(-w / 2.0, w / 2.0, -at(z) - 2.0, -at(z) - 0.05, z0 + z - 0.01, z0 + z + dz - 0.01).rotate(0.0, 0.0, 45.0 * f as f64));
    }
    let top = z0 + tall;
    let r = cfg.pick(0.6, 0.75);
    // the cross has been bent over
    let cross = union(&[
        cyl(0.0, 0.0, -1.0, r, 7.4, 14),
        rod(v(-2.4, 0.0, 4.0), v(2.4, 0.0, 4.0), r, 14),
        sphere(r * 1.5, 12).translate(-2.4, 0.0, 4.0),
        sphere(r * 1.5, 12).translate(2.4, 0.0, 4.0),
        sphere(r * 1.5, 12).translate(0.0, 0.0, 6.4),
    ]);
    let tip = [
        octagon(0.0, 0.0, top - 1.6, top + 0.6, 1.7, Some(1.3)),
        sphere(1.6, 20).translate(0.0, 0.0, top + 1.4),
        cross.rotate(6.0, 17.0, 24.0).translate(0.0, 0.0, top + 2.4),
    ];
    // everything above the slab leans
    let lean = Lean::new(0.05, 0.03, z0);
    let cone = lean.of(&union(&[vec![diff(&union(&slates), &joints)], tip.to_vec()].concat()));
    // square slab, coved below
    let sq = |g: f64, z: f64, t: f64| bx(-h - g, h + g, -h - g, h + g, z, z + t);
    let slab = union(&[hull(&[sq(0.0, ZT, 0.1), sq(0.7, ZT + 0.7, 0.1)]), sq(0.7, ZT + 0.7, 1.7)]);
    let mut parts = vec![cone, slab, lip_frame(2.0 * h, 2.0 * h, ZT + 0.5, 3.5, T, 1.6, 0.0)];
    for k in 0..4 {
        let g = gargoyle(cfg, 0.8).rotate(0.0, 0.0, 45.0).translate(h - 1.5, 1.5 - h, z0 - 0.1);
        parts.push(g.rotate(0.0, 0.0, 90.0 * k as f64));
    }
    // hollow, steeper than the outside
    let hollow = octagon(0.0, 0.0, ZT - 0.1, ZT + 26.0, h - T - CLEAR - 1.7, Some(0.7));
    (&union(&parts) - &hollow).translate(XT, YT, 0.0)
}
