//! Upside-Down Tavern (#1593), 3x2: a tavern built the wrong way up. It stands on its roof; the chimney is at the foot and smokes
//! along the ground, the doorstep and the front garden are at the top. The door is hung upside down, and so are the windows, the
//! shutters and the picture on the sign, which stands on its chains. Guests sit on the floor and on the ceiling, which has a bar of
//! its own. Pieces: tavern, ceiling (lifts off), garden (lies on the ceiling).
use crate::geom::{rot, v, V3};
use crate::kits::cavern::path;
use crate::kits::eth::mark;
use crate::kits::fey::{flower, meadow, GROUND};
use crate::kits::fey_trade::{overhead, tankard};
use crate::kits::folk::{mouse, sleeping_cat, Local};
use crate::kits::infernal::bottle;
use crate::kits::underdark::{ball, filled, frustum, rock, stool, table};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, hull, rod, union, Opening, T};
use crate::kits::village_base::barrel;
use crate::kits::village_terrain::moss_plate;
use crate::kits::village_walls::{floorboards, lip_frame, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const HALF: [f64; 2] = [37.9, 25.2];
/// The house: width, depth, y of its middle.
const W: f64 = 56.0;
const D: f64 = 33.0;
const CY: f64 = 5.0;
/// Eaves of the roof on which it stands, height of the walls above them, floor.
const EAVES: f64 = 14.0;
const WALL: f64 = 35.0;
const FZ: f64 = EAVES + 2.1;
/// Top of the walls: the ceiling lies on them.
const TOP: f64 = EAVES + WALL;
/// Thickness of the ceiling, depth of its lip.
const SLAB: f64 = 3.4;
const LIP: f64 = 2.3;
/// How far the roof stands out, and the height of its lowest edge.
const OVER: f64 = 1.6;
const RIDGE: f64 = 1.8;
/// Door: x of its middle, clear width and height.
const DOOR: [f64; 3] = [6.0, 13.0, 30.5];
/// Steps up to the door: x where they begin, tread, number of risers, depth.
const STEPS: [f64; 4] = [DOOR[0] + DOOR[1] / 2.0 + 0.5, 4.0, 6.0, 6.4];
/// Pegs of the garden in the ceiling: |x|, radius, length.
const PEG: [f64; 3] = [18.0, 1.6, 1.5];

/// Outer face of the front wall.
const YF: f64 = CY - D / 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1593);
    let [hx, hy] = HALF;
    let keep: Vec<[f64; 3]> = [
        vec![[-31.0, 7.0, 6.4], [-33.0, 1.0, 4.0], [-14.6, -19.6, 5.6], [-24.0, -14.0, 3.0]],
        (0..5).map(|k| [2.0 + 7.4 * f64::from(k), -17.0, 6.0]).collect(),
        (-4..=4).flat_map(|k| [[5.4 * f64::from(k), CY, 9.4]]).collect(),
    ]
    .concat();
    let mut parts = vec![meadow(cfg, 3.0, 2.0, &mut rng, &keep, &[[-30.6, -18.6, 2.8]], 7), roof(cfg), house(cfg, &mut rng), chimney(cfg), steps()];
    parts.extend(guests(cfg));
    parts.extend(yard(cfg, &mut rng));
    let tavern = &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, TOP);
    filled(vec![("tavern", tavern), ("ceiling", ceiling(cfg)), ("garden", garden(cfg, &mut rng))])
}

/// The roof upside down: courses of shingles that widen at 45 degrees from the ground to the eaves.
fn roof(cfg: &Cfg) -> Manifold {
    let rect = |g: f64| [-W / 2.0 - g, W / 2.0 + g, CY - D / 2.0 - g, CY + D / 2.0 + g];
    let n = 5;
    let high = (EAVES - 1.2 - RIDGE) / f64::from(n);
    let lap = cfg.pick(0.5, 0.7);
    let mut out = vec![bx(rect(OVER)[0], rect(OVER)[1], rect(OVER)[2], rect(OVER)[3], EAVES - 1.3, EAVES)];
    let mut slits = Vec::new();
    let g = cfg.pick(0.22, 0.3);
    for k in 0..n {
        let z = RIDGE + high * f64::from(k);
        let low = OVER - (EAVES - 1.2 - z);
        // every course stands out over the one above it, as the lap of a shingle does upside down
        out.push(frustum(&rect(low - 0.05), z - 0.05, &rect(low + high), z + high));
        out.push(frustum(&rect(low + high - 1.2 + lap - 1.2), z + high - 2.4, &rect(low + high - 0.3 + lap - 0.3), z + high - 0.6));
        let q = 4.4;
        let shift = if k % 2 == 0 { 0.0 } else { 0.5 * q };
        for i in -7..=7 {
            let x = q * f64::from(i) + shift;
            for s in [-1.0, 1.0] {
                let at = |g: f64, z: f64| v(x, CY + s * (D / 2.0 + g), z);
                slits.push(rod(at(low + 0.4, z), at(low + high + 0.3, z + high - 0.1), g, 8));
                let at = |g: f64, z: f64| v(s * (W / 2.0 + g), CY + x * 0.98, z);
                slits.push(rod(at(low + 0.4, z), at(low + high + 0.3, z + high - 0.1), g, 8));
            }
        }
    }
    // slits only where the course is
    let body = union(&out);
    let edge = rect(OVER - (EAVES - 1.2 - RIDGE));
    diff(&body, &[&union(&slits) ^ &hull(&[bx(edge[0] - 1.0, edge[1] + 1.0, edge[2] - 1.0, edge[3] + 1.0, RIDGE + 0.4, RIDGE + 0.5), bx(rect(OVER + 1.0)[0], rect(OVER + 1.0)[1], rect(OVER + 1.0)[2], rect(OVER + 1.0)[3], EAVES - 1.7, EAVES - 1.6)])])
}

/// Walls, floor, door and windows. The walls are built upright and then turned over, so everything on them is upside down.
fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let win = |u: f64, z0: f64, w: f64, h: f64, kind: &'static str| Opening { kind, u, z0, w, h, shutters: kind == "window", ..Opening::default() };
    let door = Opening { kind: "door", u: -DOOR[0], z0: WALL + EAVES - FZ - DOOR[2], w: DOOR[1], h: DOOR[2], leaf: "left", ..Opening::default() };
    // turned over, the back is the front; x stays what it is on the plate, so u is -x there
    let faces = [
        ("back", vec![door, win(14.4, 11.0, 7.6, 10.0, "window")]),
        ("front", vec![win(-16.0, 11.0, 7.6, 10.0, "window"), win(0.0, 9.0, 6.4, 13.0, "arch"), win(16.0, 11.0, 7.6, 10.0, "window")]),
        ("left", vec![win(-6.0, 9.0, 6.0, 12.0, "arch"), win(7.4, 12.0, 6.0, 6.0, "round")]),
        ("right", vec![win(-6.6, 12.0, 6.0, 6.0, "round"), win(5.4, 9.0, 6.0, 12.0, "arch")]),
    ];
    let upright = walls(cfg, W, D, WALL, &faces, "timber", rng, 3.6, 0.0, T, 0.0);
    let turned = upright.rotate(180.0, 0.0, 0.0).translate(0.0, CY, TOP);
    let floor = diff(&bx(-W / 2.0 + 0.4, W / 2.0 - 0.4, YF + 0.4, YF + D - 0.4, EAVES - 0.2, FZ), &[floorboards(W, D, FZ, T, 3.4).translate(0.0, CY, 0.0)]);
    // the doorstep hangs over the door like an eave, its mat below; a lamp beside the door burns upward from its hook
    let x = DOOR[0];
    let zs = FZ + DOOR[2];
    let step = hull(&[bx(x - 8.0, x + 8.0, YF - 0.1, YF + 0.2, zs, TOP - 0.01), bx(x - 7.4, x + 7.4, YF - 2.8, YF, TOP - 1.2, TOP - 0.01)]);
    let r = cfg.pick(0.7, 0.85);
    let lx = x - 9.4;
    let lamp = [
        chain(&[v(lx, YF + 0.4, 31.0), v(lx, YF - 2.0, 33.2)], &[r], 14),
        cyl(lx, YF - 2.2, 33.0, 1.5, 3.4, cfg.seg(20)),
        hull(&[cyl(lx, YF - 2.2, 36.3, 1.9, 0.4, cfg.seg(20)), cyl(lx, YF - 2.2, 38.0, 0.6, 0.2, cfg.seg(20))]),
        hull(&[cyl(lx, YF - 2.2, 33.0, 1.9, 0.4, cfg.seg(20)), cyl(lx, YF - 1.6, 31.8, 0.6, 0.2, cfg.seg(20))]),
    ];
    // the walls stand on the floor plate: below it the shell is closed by the roof
    union(&[vec![turned, floor, step], lamp.to_vec()].concat())
}

/// The chimney comes out of the roof downward and stands on its two pots; the smoke creeps away over the grass.
fn chimney(cfg: &Cfg) -> Manifold {
    let (x, y) = (-26.4, 7.0);
    let r = cfg.pick(0.8, 0.95);
    let mut m = vec![bx(x - 2.8, x + 2.8, y - 3.8, y + 3.8, 6.2, EAVES - 1.0), frustum(&[x - 2.8, x + 2.8, y - 3.8, y + 3.8], 4.6, &[x - 3.6, x + 3.6, y - 4.6, y + 4.6], 5.4), bx(x - 3.6, x + 3.6, y - 4.6, y + 4.6, 5.3, 6.6)];
    let joints: Vec<Manifold> = [8.0, 9.5, 11.0].iter().map(|&z| bx(x - 9.0, x + 9.0, y - 9.0, y + 9.0, z - 0.17, z + 0.17)).collect();
    let bricks = &union(&joints) - &bx(x - 2.5, x + 2.5, y - 3.5, y + 3.5, 0.0, 20.0);
    m = vec![diff(&union(&m), &[bricks])];
    for (dy, way) in [(-2.0, -1.0), (2.0, 1.0)] {
        m.push(cyl(x, y + dy, GROUND - 0.3, 1.5, 3.4, cfg.seg(28)));
        m.push(cyl(x, y + dy, GROUND + 1.0, 1.8, 0.8, cfg.seg(28)));
        // three wisps from every pot
        for (i, (l, a)) in [(5.0, 0.5f64), (7.4, 0.1), (4.4, -0.7)].into_iter().enumerate() {
            let (s, c) = (a * way).sin_cos();
            let at = |q: f64, side: f64| v(x - 1.0 - q * c - side * s, y + dy + way * 0.4 + q * s - side * c, GROUND + 0.1);
            let b = 1.2 + 0.3 * i as f64;
            m.push(chain(&[at(0.0, 0.0), at(0.4 * l, 0.5 * way), at(0.8 * l, -0.4 * way), at(l, 0.3 * way), at(l - 0.3, b * way), at(l - 1.7, b * way)], &[r, 1.1 * r, 1.2 * r, r, r, 0.9 * r], cfg.seg(14)));
        }
    }
    union(&m)
}

/// The way up to the door, along the front wall from the right; its landing lies level with the floor.
fn steps() -> Manifold {
    let [x0, tread, n, deep] = STEPS;
    let rise = (FZ - GROUND) / n;
    let (y0, y1) = (YF - deep, YF + 0.2);
    let left = DOOR[0] - DOOR[1] / 2.0 - 1.4;
    let mut m = vec![bx(left, x0, y0, y1, GROUND - 0.3, FZ)];
    let mut cuts = vec![bx(left - 1.0, x0 + 0.1, y0 + 3.0, y0 + 3.3, FZ - 0.3, FZ + 1.0)];
    for k in 1..n as i64 {
        let q = k as f64;
        let z = FZ - q * rise;
        m.push(bx(x0 - 0.2 + (q - 1.0) * tread, x0 + q * tread, y0, y1, GROUND - 0.3, z));
        cuts.push(bx(x0 + (q - 1.0) * tread + 0.9, x0 + q * tread - 0.9, y0 - 1.0, y0 + 0.4, z - 1.7, z - 0.9));
    }
    // courses on the face of the landing
    for z in [5.0, 8.0, 11.0, 14.0] {
        cuts.push(bx(left - 1.0, x0 - 0.4, y0 - 1.0, y0 + 0.3, z - 0.17, z + 0.17));
    }
    diff(&union(&m), &cuts)
}

/// What stands on the floor: the first bar with barrels, tables and stools, the cat, a stove.
fn guests(cfg: &Cfg) -> Vec<Manifold> {
    let (xi, yb) = (W / 2.0 - T, YF + D - T);
    let mut m = vec![
        diff(&bx(-23.0, -6.0, 10.6, 13.4, FZ - 0.3, FZ + 9.0), &(-6..=-1).map(|k| bx(2.8 * f64::from(k) - 3.4, 2.8 * f64::from(k) - 3.05, 10.0, 10.9, FZ + 0.6, FZ + 8.4)).collect::<Vec<_>>()),
        hull(&[bx(-23.0, -6.0, 10.6, 13.4, FZ + 8.4, FZ + 8.5), bx(-23.4, -5.4, 10.0, 13.8, FZ + 9.0, FZ + 9.9)]),
        bottle(cfg, -20.4, 12.2, FZ + 9.8, 1.0, 4.2, 0.0),
        cyl(-16.4, 11.6, FZ + 9.7, 0.95, 2.0, cfg.seg(20)),
        cyl(-13.6, 12.4, FZ + 9.7, 0.95, 2.0, cfg.seg(20)),
        // the stove, whose pipe goes down
        bx(xi - 5.6, xi + 0.2, 9.0, yb + 0.2, FZ - 0.3, FZ + 9.4),
        bx(xi - 6.2, xi + 0.2, 8.4, yb + 0.2, FZ + 8.8, FZ + 10.0),
    ];
    let [x, y] = [xi - 3.0, 9.0];
    let mouth = hull(&[cyl_y(x, FZ + 4.4, 1.6, y - 1.0, y + 3.0, cfg.seg(28)), bx(x - 1.6, x + 1.6, y - 1.0, y + 3.0, FZ + 1.6, FZ + 1.7)]);
    m = vec![diff(&union(&m), &[mouth]), ball(cfg, x, y + 1.8, FZ + 1.8, 1.0, [1.2, 1.0, 0.9], 14)];
    for k in 0..3 {
        m.push(barrel(cfg, -21.4 + 5.6 * f64::from(k), yb - 2.3, FZ - 0.1, 2.3, 6.6));
    }
    for [x, y, a] in [[-14.0, 0.6, 20.0], [15.4, -1.6, 70.0], [4.0, 10.6, 0.0]] {
        m.push(table(cfg, x, y, FZ, 3.9, 8.4));
        for k in 0..3 {
            let (s, c) = f64::to_radians(a + 120.0 * f64::from(k)).sin_cos();
            m.push(stool(cfg, x + 6.4 * c, y + 6.4 * s, FZ, 5.0, 1.9));
        }
    }
    let cat = Local(v(xi - 3.0, 12.6, FZ + 9.9), rot(0.0, 0.0, 170.0), 0.85);
    m.push(rock(cfg, &sleeping_cat(cfg, &cat), 0.14));
    m
}

/// Sign, bench of barrels and flowers in front of the house.
fn yard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, r) = (-24.0, cfg.pick(0.85, 1.0));
    let ys = [YF - 3.6, YF - 8.4];
    let mut m = vec![
        chain(&[v(x, YF + 0.4, 25.0), v(x, YF - 9.6, 25.0 + 1.0)], &[r], 14),
        chain(&[v(x, YF + 0.4, 16.4), v(x, YF - 5.0, 21.0), v(x, YF - 9.0, 25.6)], &[r], 14),
    ];
    // the chains stand up, and the board on them
    let q = cfg.pick(0.6, 0.75);
    for y in ys {
        for k in 0..3 {
            let z = 26.6 + 1.7 * f64::from(k);
            m.push(ball(cfg, x, y, z, 1.0, if k % 2 == 0 { [q, 1.0, 1.15] } else { [1.0, q, 1.15] }, 14));
        }
    }
    let yc = (ys[0] + ys[1]) / 2.0;
    let board = hull(&[bx(-4.4, 4.4, -0.8, 0.8, 31.0, 40.0), bx(-3.0, 3.0, -0.8, 0.8, 30.6, 41.6)]);
    let face = union(&[tankard(cfg, -0.6).translate(-0.4, -0.8, 34.6), mark(cfg, 1, 1.5, -0.4, 0.3).rotate(0.0, 180.0, 0.0).translate(0.0, -0.8, 39.4)]);
    m.push(union(&[board, face.clone(), face.rotate(0.0, 0.0, 180.0)]).rotate(0.0, 0.0, 90.0).translate(x, yc, 0.0));
    m.push(barrel(cfg, -16.6, -19.4, GROUND - 0.2, 2.9, 7.4));
    // this one stands on its head and has lost its bung
    m.push(barrel(cfg, -10.6, -20.0, GROUND - 0.2, 2.5, 6.2));
    m.push(cyl(-16.6, -19.4, GROUND + 7.0, 1.0, 2.1, cfg.seg(20)));
    m.push(flower(cfg, 35.0, -8.0, GROUND, 13.0, 2.6, [-0.4, 0.2], rng));
    m.push(flower(cfg, 35.2, 15.0, GROUND, 17.0, 2.5, [-0.2, -0.4], rng));
    m.push(flower(cfg, -35.0, -9.0, GROUND, 15.0, 2.6, [0.2, 0.2], rng));
    m
}

/// The ceiling, with the lip that holds it in the walls. Tables, stools and the second bar stand on its underside.
fn ceiling(cfg: &Cfg) -> Manifold {
    let g = 0.6;
    let z = TOP + 0.01;
    let slab = bx(-W / 2.0 - g, W / 2.0 + g, YF - g, YF + D + g, z, z + SLAB);
    let mut m = vec![slab, lip_frame(W, D, z + 0.02, LIP, T, 2.0, 0.0).translate(0.0, CY, 0.0)];
    let hang = |p: &Manifold, x: f64, y: f64| overhead(p, x, y, z + 0.02);
    // the second bar
    let bar = union(&[
        bx(-8.0, 8.0, -1.4, 1.4, -0.2, 8.0),
        hull(&[bx(-8.0, 8.0, -1.4, 1.4, 7.4, 7.5), bx(-8.5, 8.5, -2.0, 2.0, 8.0, 8.9)]),
        bottle(cfg, -5.8, 0.2, 8.8, 0.95, 3.6, 2.0),
        bottle(cfg, 5.6, 0.0, 8.8, 0.9, 3.8, 1.0),
        cyl(-2.4, -0.4, 8.7, 0.95, 2.0, cfg.seg(20)),
        mark(cfg, 0, 2.2, -0.4, 0.4).translate(-4.0, -1.4, 4.0),
        mark(cfg, 2, 2.2, -0.4, 0.4).translate(4.0, -1.4, 4.0),
    ]);
    // `overhead` turns the front to the back: the marks have to face the guests, not the barrels
    m.push(hang(&bar.rotate(0.0, 0.0, 180.0), 13.0, 9.0));
    for x in [7.0, 12.8, 18.6] {
        m.push(hang(&barrel(cfg, 0.0, 0.0, -0.2, 2.1, 5.8), x, YF + D - T - 4.8));
    }
    for [x, y, a] in [[-13.4, 9.0, 40.0], [-1.0, -0.6, 90.0], [15.0, -0.4, 10.0]] {
        m.push(hang(&table(cfg, 0.0, 0.0, 0.0, 3.8, 8.0), x, y));
        for k in 0..3 {
            let (s, c) = f64::to_radians(a + 120.0 * f64::from(k)).sin_cos();
            m.push(hang(&stool(cfg, 0.0, 0.0, 0.0, 4.8, 1.9), x + 6.2 * c, y + 6.2 * s));
        }
    }
    // a mouse drinks at the table of the ceiling
    let l = Local(v(-0.6, 2.2, 8.0), rot(0.0, 0.0, 20.0), 1.5);
    m.push(hang(&rock(cfg, &mouse(cfg, &l, &[[0.2, 0.7, 0.3], [0.9, 1.0, 0.3], [1.1, 0.2, 0.3]]), 0.13), -13.4, 9.0));
    let holes = [-PEG[0], PEG[0]].map(|x| cyl(x, CY, z + SLAB - PEG[2] - 0.4, PEG[1] + cfg.pick(0.3, 0.4), 9.0, cfg.seg(36)));
    diff(&union(&m), &holes)
}

/// The front garden, where the sky should be: a path from the gap in the fence to the doorstep, boots on the mat, a letter box.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = TOP + SLAB + 0.03;
    let (hx, hy) = (W / 2.0 + 0.2, D / 2.0 + 0.2);
    let x = DOOR[0];
    let keep = [[x, -hy + 2.4, 6.6], [x, -5.0, 4.0], [x, 2.0, 4.0], [x, 9.0, 4.0], [-20.0, 6.0, 4.4], [18.0, 7.0, 3.2], [x - 9.6, -12.0, 2.4]];
    let boxes = [[-hx, hx, hy - 2.6, hy], [-hx, -hx + 2.6, -hy, hy], [hx - 2.6, hx, -hy, hy]];
    let mut m = vec![
        moss_plate(cfg, hx, hy, rng, &keep, &boxes, 26.0, 8.0, [400.0, 300.0], 2.0, 1.8, [1.7, 0.85]),
        path(&[[x - 0.4, 13.4], [x + 0.7, 9.0], [x - 0.6, 4.6], [x + 0.5, 0.2], [x - 0.3, -4.2]], rng, GROUND, [1.9, 2.3]),
        // doorstep, mat and boots
        bx(x - 7.4, x + 7.4, -hy, -hy + 6.4, 0.6, GROUND + 1.3),
        diff(&bx(x - 4.0, x + 4.0, -hy + 1.4, -hy + 5.0, GROUND + 1.0, GROUND + 2.0), &(-4..=4).map(|k| bx(x + 0.9 * f64::from(k) - 0.17, x + 0.9 * f64::from(k) + 0.17, -hy + 1.9, -hy + 4.5, GROUND + 1.6, GROUND + 3.0)).collect::<Vec<_>>()),
    ];
    for (bxx, a) in [(x + 5.4, 8.0), (x + 7.0, -14.0)] {
        let boot = union(&[ball(cfg, 0.0, -0.6, 0.5, 0.9, [0.8, 1.5, 0.8], 16), chain(&[v(0.0, 0.3, 0.6), v(0.0, 0.5, 2.6)], &[0.75, 0.9], 16)]);
        m.push(boot.scale(0.95, 0.95, 0.95).rotate(0.0, 0.0, a).translate(bxx - 0.6, -hy + 3.4, GROUND + 1.2));
    }
    // fence on three sides, open to the path at the back
    let r = cfg.pick(0.7, 0.9);
    let (ex, ey) = (hx - 1.3, hy - 1.3);
    let corner = |p: &[[f64; 2]]| -> Vec<Manifold> {
        let mut out = Vec::new();
        for w in p.windows(2) {
            let (a, b) = (V3([w[0][0], w[0][1], 0.0]), V3([w[1][0], w[1][1], 0.0]));
            let n = ((b - a).len() / 2.9).round();
            for i in 0..=n as usize {
                let q = a.lerp(b, i as f64 / n);
                out.push(hull(&[cyl(q[0], q[1], GROUND - 0.3, r, 5.4, 12), cyl(q[0], q[1], GROUND + 6.2, 0.45 * r, 0.1, 12)]));
            }
            for h in [2.0, 4.0] {
                let up = v(0.0, 0.0, GROUND + h);
                out.push(rod(a + up, b + up, 0.85 * r, 10));
            }
        }
        out
    };
    m.extend(corner(&[[-ex, -ey + 1.0], [-ex, ey], [x - 3.6, ey]]));
    m.extend(corner(&[[ex, -ey + 1.0], [ex, ey], [x + 3.6, ey]]));
    // letter box, flowers
    let lx = x - 9.6;
    m.push(chain(&[v(lx, -12.0, GROUND - 0.3), v(lx, -12.0, GROUND + 6.0)], &[r], 14));
    m.push(hull(&[bx(lx - 1.5, lx + 1.5, -13.6, -10.4, GROUND + 7.0, GROUND + 7.8), cyl_y(lx, GROUND + 7.8, 1.5, -13.6, -10.4, cfg.seg(24)), bx(lx - 0.5, lx + 0.5, -12.5, -11.5, GROUND + 5.6, GROUND + 5.7)]));
    m.push(flower(cfg, -20.0, 6.0, GROUND, 11.0, 3.4, [0.6, -0.6], rng));
    m.push(flower(cfg, 18.0, 7.0, GROUND, 8.0, 2.6, [-0.4, -0.4], rng));
    let top = &union(&m) ^ &bx(-hx, hx, -hy, hy, 0.0, 40.0);
    let pegs = [-PEG[0], PEG[0]].map(|x| cyl(x, 0.0, -PEG[2], PEG[1], PEG[2] + 0.5, cfg.seg(36)));
    union(&[vec![top], pegs.to_vec()].concat()).translate(0.0, CY, z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The door is 30 mm high and lies between floor and ceiling; the steps end on the plate and are low enough to climb; what hangs
    /// from the ceiling clears what stands on the floor.
    #[test]
    fn the_tavern_fits() {
        assert!(DOOR[2] >= 30.0 && FZ + DOOR[2] + 0.1 <= TOP - LIP + 0.3);
        let [x0, tread, n, deep] = STEPS;
        assert!(x0 + (n - 1.0) * tread < HALF[0] && YF - deep > -HALF[1] && (FZ - GROUND) / n < 3.0);
        assert!(W / 2.0 + OVER < HALF[0] && CY + D / 2.0 + OVER < HALF[1]);
        // bar with a bottle below, bar with a bottle above
        assert!(FZ + 9.9 + 4.6 < TOP - 8.9 - 4.2);
        // the pegs do not come through
        assert!(SLAB - PEG[2] - 0.4 >= 1.4);
    }
}
