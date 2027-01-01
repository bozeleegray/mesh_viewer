//! Galley Shed (#1547), 4x2. Pieces: shed, roof, galley.
//!
//! Two vaults side by side on a row of piers, open to the sea at the right end. The war galley lies in the front one, on a slip
//! that goes down into the water; the rear one, on the level of the paving, is the workshop. The front wall is an arcade, so the
//! galley shows from the yard. The roof with both vaults lifts off, the galley as well. Its crew is ashore: crabs sit on the
//! benches and hold the oars upright, as for an admiral.
use crate::geom::{v, V3};
use crate::kits::capital::{table, xz_prism};
use crate::kits::coast::log_pile;
use crate::kits::isle::*;
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, flag_joints};
use crate::kits::place::Local;
use crate::kits::river::sculpted;
use crate::kits::swamp::{coil, crate_box, water_plate, WATER};
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, cyl_y, diff, hull, hull_points, prism, rod, sphere, torus, union};
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

const X: f64 = 2.0 * crate::kits::village::G - EDGE;
const Y: f64 = crate::kits::village::G - EDGE;
/// Open end of the shed, and the faces of the wall at its closed end.
const MOUTH: f64 = 26.0;
const END: f64 = -49.8;
const REAR: f64 = -47.4;
/// Walls and the row of piers, from the front: arcade, ship bay, piers, workshop, rear wall.
const ARCADE: [f64; 2] = [-24.8, -22.4];
const PIERS: [f64; 2] = [-6.2, -3.2];
const WALL: [f64; 2] = [22.2, 24.6];
/// Seat of the roof.
const TOP: f64 = 35.0;
/// Arches of the arcade and between the bays: width, width of a pier, how many.
const ARCH: [f64; 3] = [10.88, 3.2, 5.0];
/// Door in the closed end, to the workshop: middle (y), width, height.
const DOOR: [f64; 3] = [9.5, 12.0, 30.5];
/// The slip meets the water at this x and rises by this much per mm toward the closed end.
const SHORE: f64 = 48.0;
const SLOPE: f64 = 0.055;
/// Line of the surf on the slip.
const SURF: [[f64; 2]; 5] = [[46.4, -22.0], [47.8, -18.0], [46.8, -14.0], [48.0, -10.0], [46.6, -6.4]];
/// Coils of rope on the closed end of the workshop (y), on both sides of its door.
const HANKS: [f64; 2] = [0.1, 18.9];
/// Height of the sleepers over the slip.
const SLEEPER: f64 = 0.9;
/// Middle of the ship bay, and where the middle of the galley lies.
const BAY: f64 = 0.5 * (ARCADE[1] + PIERS[0]);
const SHIP: f64 = -8.0;
/// Keys of the roof: (x, y, direction of the wall, thickness).
const KEYS: [[f64; 4]; 4] =
    [[-48.6, BAY, 90.0, 2.4], [-48.6, 19.6, 90.0, 2.4], [22.5, -4.7, 0.0, 3.0], [-9.0, 23.4, 0.0, 2.4]];

fn slip(x: f64) -> f64 {
    WATER + (SHORE - x) * SLOPE
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1547);
    let afloat = galley(cfg).rotate(0.0, SLOPE.atan().to_degrees(), 0.0).translate(SHIP, BAY, slip(SHIP) + SLEEPER + 0.05);
    filled(vec![("shed", shed(cfg, &mut rng)), ("roof", roof(cfg)), ("galley", afloat)])
}

/// Left edges of the arches.
fn arches() -> impl Iterator<Item = f64> {
    (0..ARCH[2] as usize).map(|i| REAR + 3.0 + (ARCH[0] + ARCH[1]) * i as f64)
}

fn shed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [a0, a1] = ARCADE;
    let [p0, p1] = PIERS;
    let [w0, w1] = WALL;
    // walls with the ashlar of their outer faces; the plate is that of the yard, with the sea before the open end
    let mut walls = union(&[bx(END, MOUTH, a0, a1, 0.0, TOP), bx(END, MOUTH, w0, w1, 0.0, TOP), bx(END, REAR, a0, w1, 0.0, TOP), bx(REAR - 0.5, MOUTH, p0, p1, 0.0, TOP)]);
    walls = &walls - &ashlar_box(cfg, [END, MOUTH, a0, w1], false, 8, rng);
    let [dy, dw, dh] = DOOR;
    let left = |m: Manifold| m.rotate(0.0, 0.0, 270.0);
    let [frame, hole, bars] = barred_window(cfg, 6.0, 8.0, w1 - w0, 19.0);
    let rear = |m: &Manifold, x: f64| m.rotate(0.0, 0.0, 180.0).translate(x, w1, 0.0);
    let lights = [-36.0, -9.0, 16.0];
    let slope = [[REAR - 1.0, 0.0], [SHORE + 2.0, 0.0], [SHORE + 2.0, slip(SHORE + 2.0)], [REAR - 1.0, slip(REAR - 1.0)]];
    let mut solid = vec![
        walls,
        water_plate(cfg, 4.0, 2.0, rng, &[[44.0, 12.0, 1.4], [44.0, -4.0, 1.4]], None, &[]),
        // yard under the shed and the quay before the workshop
        bx(-X, MOUTH, -Y, Y, 0.0, YARD),
        &bx(MOUTH - 1.0, 38.0, p0, Y, 0.0, YARD) - &flat_joints(cfg, p0, Y, 1, |_| 0.0, rng).rotate(0.0, 0.0, 90.0).translate(38.0, 0.0, 0.0),
        &xz_prism(&slope, a1 - 0.5, p0 + 0.5) ^ &bx(-X, X, -Y, Y, 0.0, 30.0),
        left(door_frame(dw, dh)).translate(END, dy, YARD),
    ];
    solid.extend(lights.map(|x| rear(&frame, x)));

    let mut cuts: Vec<Manifold> = Vec::new();
    for x in arches() {
        let c = x + 0.5 * ARCH[0];
        // in front down to the yard, between the bays down to the slip
        cuts.push(xz_prism(&opening(ARCH[0], TOP - 3.0 - YARD), a0 - 1.0, a1).translate(c, 0.0, YARD));
        let low = slip(x) - 0.1;
        cuts.push(xz_prism(&opening(ARCH[0], TOP - 3.0 - low), p0, p1).translate(c, 0.0, low));
    }
    cuts.push(xz_prism(&opening(dw, dh), -4.0, 4.0).rotate(0.0, 0.0, 90.0).translate(REAR - 1.0, dy, YARD));
    cuts.extend(lights.map(|x| rear(&hole, x)));
    // courses inside the workshop and the ship bay
    let inside = ashlar_box(cfg, [REAR, MOUTH + 12.0, p1, w0], true, 8, rng);
    cuts.push(&inside ^ &bx(-X, MOUTH, 5.0, Y, YARD, TOP));
    cuts.push(&flat_joints(cfg, a1, p0, 8, |_| 0.0, rng).rotate(0.0, 0.0, 90.0).translate(REAR, 0.0, 0.0) ^ &bx(-X, REAR + 1.0, a1, p0, slip(REAR) + 0.4, TOP));
    // flags of the workshop and the quay
    cuts.push(&union(&flag_joints(cfg, REAR, 38.0, p1, Y, YARD, rng, 6.6, &[])) ^ &union(&[bx(REAR + 0.4, MOUTH, p1 + 0.4, w0 - 0.4, 0.0, 9.0), bx(MOUTH, 37.4, p1, Y - 0.6, 0.0, 9.0)]));

    let mut out = vec![diff(&union(&solid), &cuts)];
    out.extend(lights.map(|x| rear(&bars, x)));
    out.extend(KEYS.map(|[x, y, a, t]| key(t, [x, y], a, TOP)));
    // sleepers across the slip, and two guide rails that run down into the water
    let turn = |m: Manifold| m.rotate(0.0, SLOPE.atan().to_degrees(), 0.0);
    for i in 0..13 {
        let x = REAR + 5.0 + 7.2 * f64::from(i);
        let m = turn(bx(-1.1, 1.1, -5.6, 5.6, -1.0, SLEEPER)).translate(x, BAY, slip(x));
        out.push(&m ^ &bx(-X, X, -Y, Y, 0.0, 30.0));
    }
    let r = 1.0;
    for q in [-6.6, 6.6] {
        let p = |x: f64| v(x, BAY + q, slip(x) + 0.5);
        out.push(rod(p(REAR + 2.0), p(SHORE), r, cfg.seg(20)));
    }
    out.extend(quay(cfg));
    out.extend(workshop(cfg, rng));
    &union(&out) ^ &bx(-X, X, -Y, Y, 0.0, 70.0)
}

/// Before the open end: surf on the slip, mooring posts, rings, a windlass to haul the galley up, rocks.
fn quay(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let post = [[0.0, 0.0], [1.4, 0.0], [1.4, 6.0], [1.0, 6.6], [1.0, 7.4], [1.7, 8.1], [1.7, 9.0], [0.0, 9.8]];
    let mut out = vec![
        lathe(cfg, &post, 44.0, 12.0, 1.0, 32),
        lathe(cfg, &post, 44.0, -4.0, 1.0, 32),
        // on the slip the sea ends at SHORE
        foam(cfg, &SURF, 0.8, 41),
        foam(cfg, &[[39.4, -2.0], [39.0, 4.0], [39.5, 10.0], [38.9, 16.0], [39.4, 23.6]], 0.8, 42),
        sea_rock(cfg, &[(v(47.4, 21.4, 2.0), v(3.2, 3.6, 5.4)), (v(43.4, 23.6, 2.0), v(2.6, 1.8, 3.0))], 43),
        sea_rock(cfg, &[(v(31.6, -24.4, 2.0), v(4.0, 1.6, 2.8)), (v(47.6, -23.4, 2.0), v(2.8, 2.0, 4.0))], 44),
        coil(cfg, 34.0, 20.4, YARD - 0.1, 2.8, 3),
    ];
    // rings on the piers at the open end
    for y in [PIERS[0] + 1.5, WALL[0] + 1.2] {
        out.push(mooring_ring(cfg, v(MOUTH - 0.2, y, 17.0), v(1.0, 0.0, 0.0)));
    }
    // capstan on the quay with three turns of rope
    let (x, y, z) = (31.6, 4.0, YARD);
    out.push(lathe(cfg, &[[0.0, -0.2], [3.2, -0.2], [3.2, 0.9], [1.7, 2.0], [1.5, 5.0], [2.6, 6.2], [2.6, 8.0], [0.0, 8.6]], x, y, z, 40));
    out.extend([2.6, 3.7, 4.8].map(|h| torus(1.75, 0.55, 12, s).translate(x, y, z + h)));
    for a in [20.0, 110.0f64] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * 5.4;
        out.push(rod(v(x, y, z + 7.1) - d, v(x, y, z + 7.1) + d, cfg.r_haft(0.55), 16));
    }
    out
}

/// Coil of rope on a peg of a wall that faces -Y.
fn hank(cfg: &Cfg) -> Manifold {
    let turns = [2.0, 2.6].map(|r| torus(r, 0.6, 12, cfg.seg(48)).rotate(90.0, 0.0, 0.0).translate(0.0, -0.5, -r + 0.2));
    union(&[peg(cfg, 0.0, 0.0, 0.8, 2.6), union(&turns)])
}

/// Workbench, oars, spare spars, stores; the rear wall carries shields, the ropes hang at the closed end.
fn workshop(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let z = YARD;
    let wall = |m: Manifold, x: f64, h: f64| m.translate(x, WALL[0], z + h);
    let mut out = vec![
        // bench with a plank in the making, an adze and a pot of tar
        table(cfg, -21.0, 18.6, z, 17.0, 6.6, 9.0),
        bx(-28.0, -14.6, 16.4, 18.8, z + 8.9, z + 9.8),
        rod(v(-25.0, 20.4, z + 9.4), v(-20.4, 20.8, z + 9.4), cfg.r_haft(0.5), 16),
        bx(-20.8, -19.8, 19.6, 22.0, z + 8.9, z + 10.0),
        lathe(cfg, &[[0.0, -0.1], [1.3, -0.1], [1.7, 1.0], [1.2, 2.2], [1.5, 2.6], [cfg.pick(0.8, 0.5), 2.6], [cfg.pick(0.6, 0.3), 1.8], [0.0, 1.8]], -15.0, 20.6, z + 9.0, 28),
        log_pile(cfg, -1.4, 11.2, 17.2, 22.3, z, 2, rng),
        barrel(cfg, -44.6, 19.0, z - 0.1, 2.5, 7.0),
        barrel(cfg, -39.4, 19.6, z - 0.1, 2.3, 6.2),
        crate_box(cfg, -44.0, 0.2, z - 0.1, 5.0, 6.0),
        crate_box(cfg, -43.8, 0.4, z + 4.1, 3.8, -14.0),
        coil(cfg, -39.4, 0.0, z - 0.1, 2.8, 4),
    ];
    for x in [-28.6, 3.0] {
        out.push(wall(shield(cfg, 8.0, 10.0), x, 30.0));
    }
    // oars in a rack against the wall
    let e = 6.6;
    out.push(wall(bx(-e, e, -2.4, 0.3, -0.2, 1.2), 18.6, 0.0));
    out.push(wall(prism(&[[0.3, 15.2], [0.3, 18.6], [-2.2, 18.6], [-2.2, 17.8]], -e, e), 18.6, 0.0));
    for i in 0..5 {
        let x = 18.6 - 5.2 + 2.6 * f64::from(i);
        out.push(at(&oar(cfg, 26.0 - f64::from(i % 2)), v(x, WALL[0] - 1.4, z + 0.8)));
    }
    // coils of rope on pegs at the closed end
    out.extend(HANKS.map(|y| hank(cfg).rotate(0.0, 0.0, 90.0).translate(REAR, y, z + 24.0)));
    // the figurehead waits for its paint on its block: a sea beast's neck
    let (x, y) = (-9.0, 19.0);
    out.push(bx(x - 2.6, x + 2.6, y - 2.2, y + 2.2, z - 0.2, z + 3.4));
    out.push(chain(&[v(x + 1.0, y, z + 3.0), v(x + 1.4, y, z + 7.0), v(x - 0.4, y, z + 10.4)], &[1.9, 1.5, 1.4], s));
    out.push(beast_spout(cfg).rotate(0.0, 0.0, 270.0).translate(x - 0.2, y, z + 10.8));
    out
}

/// Oar standing on its handle, l high, its blade across the X axis.
fn oar(cfg: &Cfg, l: f64) -> Manifold {
    let t = cfg.pick(0.45, 0.6);
    let edge = [[-0.5, l - 8.6], [0.5, l - 8.6], [1.15, l - 5.4], [1.15, l - 0.8], [0.6, l], [-0.6, l], [-1.15, l - 0.8], [-1.15, l - 5.4]];
    union(&[cyl(0.0, 0.0, 0.0, cfg.pick(0.5, 0.6), l - 2.6, 16), xz_prism(&edge, -t, t)])
}

/// Outline (y, z) of a vault over a bay of the half width a round y = c: upright for `up` over the seat, then steep, then 45 degrees
/// to a level crown.
fn vault(c: f64, a: f64, up: f64) -> Vec<[f64; 2]> {
    let half = [[a, TOP - 1.0], [a, TOP + up], [0.72 * a, TOP + up + 0.5 * a], [1.0, TOP + up + 1.22 * a - 1.0]];
    half.iter().map(|&[y, z]| [c + y, z]).chain(half.iter().rev().map(|&[y, z]| [c - y, z])).collect()
}

/// Two vaults under lead with rolls, equally high; the valley drains through the jaws of a sea beast over the open end.
fn roof(cfg: &Cfg) -> Manifold {
    let over = TOP + 0.05;
    // middle, half width and upright part of each bay
    let bays = [(BAY, 0.5 * (PIERS[0] - ARCADE[1]), 5.9), (0.5 * (PIERS[1] + WALL[0]), 0.5 * (WALL[0] - PIERS[1]), 0.5)];
    let skin = |grow: f64, x0: f64, x1: f64| {
        let m = union(&bays.map(|(c, a, up)| prism(&vault(c, a + grow, up), x0, x1)));
        &m ^ &bx(-X, X, ARCADE[0] - 0.4, WALL[1] + 0.2, over, 90.0)
    };
    let mut solid = vec![skin(2.4, END, MOUTH)];
    let n = 11;
    let w = cfg.pick(0.5, 0.6);
    solid.extend((0..=n).map(|i| END + 0.6 + (MOUTH - END - 1.2) * f64::from(i) / f64::from(n)).map(|x| skin(2.9, (x - w).max(END), (x + w).min(MOUTH))));
    let mut cuts: Vec<Manifold> = bays.iter().map(|&(c, a, up)| prism(&vault(c, a, up), REAR, MOUTH + 1.0)).collect();
    cuts.extend(KEYS.map(|[x, y, a, t]| keyhole(cfg, t, [x, y], a, TOP)));
    // joints between the stones of the arches on the open end
    let g = cfg.pick(0.35, 0.6);
    for &(c, a, up) in &bays {
        for i in -4..=4 {
            let ray = bx(MOUTH - 0.4, MOUTH + 1.0, -g / 2.0, g / 2.0, 0.6 * a, a + 6.0).rotate(17.0 * f64::from(i), 0.0, 0.0);
            cuts.push(ray.translate(0.0, c, TOP + up));
        }
    }
    // ventilators along the crowns: slots under a cap
    let mut out = vec![diff(&union(&solid), &cuts)];
    for &(c, a, up) in &bays {
        let z = TOP + up + 1.22 * (a + 2.4) - 1.6;
        for x in [-36.0, -12.0, 12.0] {
            let slots = union(&[-1.4, 0.0, 1.4].map(|q| bx(x + q - 0.35, x + q + 0.35, c - 3.0, c + 3.0, z + 1.4, z + 2.8)));
            let cap = prism(&[[-2.5, z + 3.4], [2.5, z + 3.4], [2.5, z + 3.9], [0.0, z + 6.0], [-2.5, z + 3.9]], x - 2.9, x + 2.9).translate(0.0, c, 0.0);
            let neck = hull(&[bx(x - 2.1, x + 2.1, c - 1.7, c + 1.7, z, z + 2.9), bx(x - 2.8, x + 2.8, c - 2.4, c + 2.4, z + 3.5, z + 3.6)]);
            let body = union(&[neck, cap]);
            out.push(if cfg.fdm { body } else { &body - &(&slots - &bx(x - 3.0, x + 3.0, c - 1.4, c + 1.4, z, z + 4.0)) });
        }
    }
    let valley = 0.5 * (PIERS[0] + PIERS[1]);
    out.push(beast_spout(cfg).rotate(0.0, 0.0, 90.0).translate(MOUTH, valley, TOP + 3.6));
    let m = union(&out);
    &m ^ &bx(-X, X, -Y, Y, 0.0, 90.0)
}

/// Stations of the hull: x, half width of the bottom and of the rail, height of the bottom and of the rail.
const HULL: [[f64; 5]; 8] = [
    [-37.5, 0.6, 1.5, 7.0, 13.0],
    [-33.0, 1.2, 3.4, 2.8, 10.2],
    [-27.0, 2.2, 4.8, 0.0, 8.2],
    [-12.0, 2.8, 5.4, 0.0, 7.2],
    [10.0, 2.8, 5.4, 0.0, 7.2],
    [24.0, 2.0, 4.2, 0.0, 7.8],
    [31.0, 1.0, 2.2, 0.0, 9.0],
    [35.0, 0.6, 0.8, 1.2, 10.2],
];

/// Solid between the stations from i0 to i1, `off` thinner on all sides, from `rise` over the bottom to `top` over the rail.
fn shell(i0: usize, i1: usize, off: f64, rise: f64, top: f64) -> Manifold {
    let ring = |[x, a, b, z0, z1]: [f64; 5]| {
        let mid = z0 + 0.55 * (z1 - z0);
        [(a - off, z0 + rise), (b - off, mid.max(z0 + rise)), (b - off, z1 + top)].into_iter().flat_map(move |(y, z)| [v(x, -y.max(0.2), z), v(x, y.max(0.2), z)]).collect::<Vec<V3>>()
    };
    union(&(i0..i1).map(|i| hull_points(&[ring(HULL[i]), ring(HULL[i + 1])].concat())).collect::<Vec<_>>())
}

/// Rail of the hull at x: half width and height.
fn rail(x: f64) -> [f64; 2] {
    let xs: Vec<f64> = HULL.iter().map(|h| h[0]).collect();
    [2, 4].map(|k| crate::geom::interp(x, &xs, &HULL.iter().map(|h| h[k]).collect::<Vec<_>>()))
}

/// Deck of the galley.
const DECK: f64 = 4.4;

/// War galley with its keel on z = 0 along X, the bow toward +X: ram with three fins, eyes, outriggers, benches with the crabs, a
/// cabin roof at the stern under a curled stern post, two steering oars.
fn galley(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(24);
    let wall = cfg.pick(1.0, 1.2);
    // the hold is open between the stern platform and the foredeck
    let hold = &shell(1, 6, wall, 0.0, 3.0) ^ &bx(-26.0, 22.0, -9.0, 9.0, DECK, 30.0);
    let mut out = vec![&shell(0, 7, 0.0, 0.0, 0.0) - &hold];
    // rail and wale along the sides
    for q in [-1.0, 1.0] {
        let line = |off: f64, dz: f64| -> Vec<V3> {
            HULL.iter().map(|h| h[0]).map(|x| (x, rail(x))).map(|(x, [b, z])| v(x, q * (b + off), z + dz)).collect()
        };
        out.push(chain(&line(-0.3, 0.0), &[0.75], s));
        out.push(chain(&line(0.0, -2.6)[1..7], &[cfg.pick(0.5, 0.6)], s));
        // outrigger with the tholes of the oars, on a 45-degree bracket
        let b = 5.2;
        out.push(prism(&[[b - 0.6, 4.6], [6.7, 6.4], [6.7, 7.6], [b - 0.6, 7.6]], -21.0, 18.0).scale(1.0, q, 1.0));
        // eye at the bow
        let [b, z] = rail(28.0);
        let eye = union(&[sphere(1.5, s).scale(1.3, 0.5, 1.0), torus(1.5, cfg.pick(0.4, 0.5), 10, s).rotate(90.0, 0.0, 0.0).scale(1.3, 1.0, 1.0)]);
        out.push(eye.rotate(0.0, 0.0, -14.0 * q).translate(28.0, q * (b - 0.35), z - 2.8));
        // steering oar
        let a = v(-29.0, q * 5.4, 12.6);
        let d = v(-33.4, q * 5.4, 1.8);
        out.push(rod(a, d, 0.65, s));
        let t = cfg.pick(0.45, 0.55);
        out.push(hull(&[at(&cyl_y(0.0, 0.0, 0.6, -t, t, 16), a.lerp(d, 0.62)), at(&bx(-1.9, 1.3, -t, t, -0.9, 0.4), d)]));
        out.push(rod(v(-29.9, q * 2.4, 9.6), v(-29.9, q * 5.6, 10.3), 0.7, s));
    }
    // ram: a beam in the line of the keel with three fins
    out.push(hull(&[bx(28.0, 28.2, -0.9, 0.9, 0.0, 4.0), bx(41.0, 41.2, -0.7, 0.7, 1.0, 2.8)]));
    // two thicker ones on FDM, where three would leave gaps of a tenth of a millimeter
    for z in cfg.choose(vec![1.0, 1.9, 2.8], vec![1.1, 2.7]) {
        let t = cfg.pick(0.32, 0.5);
        out.push(hull(&[bx(36.0, 36.2, -0.8, 0.8, z - t, z + t), bx(41.0, 42.6, -1.5, 1.5, z - t, z + t)]));
    }
    // stem that curls back over the foredeck, stern post that curls forward
    out.push(chain(&[v(34.6, 0.0, 8.0), v(35.4, 0.0, 12.0), v(34.6, 0.0, 14.6), v(32.8, 0.0, 15.2), v(32.0, 0.0, 14.0)], &[0.9, 0.9, 0.85, 0.8, 1.1], s));
    out.push(chain(&[v(-36.8, 0.0, 10.0), v(-38.4, 0.0, 14.6), v(-37.6, 0.0, 18.8), v(-34.6, 0.0, 20.6), v(-32.2, 0.0, 19.2), v(-32.8, 0.0, 17.4)], &[1.4, 1.3, 1.15, 1.0, 0.95, 1.2], s));
    // cabin at the stern: a ribbed awning that grows out of the platform
    let hood = |x0: f64, x1: f64, r: f64| &cyl_x(0.0, 8.6, r, x0, x1, cfg.seg(48)) ^ &bx(x0, x1, -6.0, 6.0, 7.4, 20.0);
    out.push(&hood(-31.0, -24.6, 3.6) - &hood(-26.6, -24.0, 2.5));
    out.extend([-30.4, -27.8, -25.2].map(|x| hood(x - 0.4, x + 0.4, 4.1)));
    // foredeck with a coil and a small bollard
    out.push(torus(1.3, 0.5, 10, s).translate(25.4, 0.0, 8.1));
    out.push(cyl(29.0, 0.0, 7.4, 0.7, 3.0, s));

    // benches with their crew
    let mut ops = Vec::new();
    for i in 0..6 {
        let x = -20.6 + 7.4 * f64::from(i);
        out.push(bx(x - 1.5, x + 1.5, -5.0, 5.0, DECK - 0.4, DECK + 1.5));
        // they look aft, as rowers do; two of them are not quite awake
        let k = Local::new(v(x, 0.0, DECK + 1.4), crate::geom::rot(0.0, 0.0, -90.0 + [0.0, 7.0, -5.0, 24.0, 4.0, -8.0][i as usize]), 1.0);
        let grip = |q: f64| {
            let p = k.local(v(x - 2.9, 3.0 * q, DECK + 4.4));
            [p[0], p[1], p[2]]
        };
        // local x > 0 lies at y < 0 here
        ops.extend(crab(cfg, &k, [grip(-1.0), grip(1.0)]));
        for q in [-1.0, 1.0] {
            out.push(at(&oar(cfg, 25.0), v(x - 2.9, 3.0 * q, DECK - 0.3)));
        }
    }
    out.push(sculpted(cfg, &ops));
    // the coxswain under a kettle hat on the awning
    let k = Local::new(v(-27.8, 0.0, 11.7), crate::geom::rot(0.0, 0.0, 90.0), 1.0);
    let mut cox = crab(cfg, &k, [[2.8, -2.2, 3.4], [-2.4, -2.4, 1.2]]);
    cox.push(add(k.ell([0.0, 0.5, 2.4], [1.4, 1.3, 1.1]), 0.2));
    cox.extend(kettle_hat(&Local::new(k.p(0.0, 0.7, 3.2), k.r, 1.0)));
    out.push(sculpted(cfg, &cox));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The surf on the slip stands out of the stone, and the coils of rope hang between the walls and the door.
    #[test]
    fn surf_and_ropes_have_room() {
        assert!(SURF.iter().all(|p| slip(p[0]) - WATER < 0.1));
        let [x0, _, _, x1, ..] = crate::kits::village::bounds(&hank(&Cfg::default()));
        for y in HANKS {
            assert!(y + x0 > PIERS[1] && y + x1 < WALL[0], "{y} and the walls");
            assert!(y + x1 < DOOR[0] - 0.5 * DOOR[1] || y + x0 > DOOR[0] + 0.5 * DOOR[1], "{y} and the door");
        }
    }

    /// The galley with its outriggers lies free between the arcade and the piers, over the guide rails.
    #[test]
    fn galley_has_room_in_its_bay() {
        let half = 0.5 * (PIERS[0] - ARCADE[1]);
        assert!(HULL.iter().all(|h| h[2] + 0.5 < half) && 6.7 < half - 1.0);
    }
}
