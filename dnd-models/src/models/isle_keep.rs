//! Sea Keep (#1544), 4x4. Pieces: base, bridge, hall, solar, deck, spire.
//!
//! The great keep on the crown of the island. The living rock is cut to a plinth with a cellar in it; hall and solar stand on it, each
//! on a floor that lifts off; the deck carries the parapet and the turrets. The door lies 13 mm over the court and is reached by a
//! timber bridge stair that can be taken away. A stair winds up in the rear left turret, which rises over the others.
//!
//! Something lives in the well of the cellar. Its arm has come up through the hatch and lifts the roast from the table of the hall,
//! while the lord sits in the tub on the floor above and commands a toy ship.
use crate::geom::{V3, linspace, smoothstep, v};
use crate::kits::capital::{bed, bench, bookcase, chest, conical_roof, cornice, hearth, high_chair, round_ashlar_cuts, stool, table};
use crate::kits::capital::{ashlar_face, xz_prism};
use crate::kits::coast::gull;
use crate::kits::gothic::stair;
use crate::kits::isle::{EDGE, YARD, Z_WALK, beast_spout, parapet, wedge};
use crate::kits::isle_house::{tentacle, toy_ship, trident, winding_stair};
use crate::kits::mountain::{barrel, fire_basket, flag_joints};
use crate::kits::swamp::crate_box;
use crate::kits::underdark::{filled, lathe, turn};
use crate::kits::village::{G, Opening, at, bx, chain, cyl, diff, hull, make_room, on_face, relief_slab, rod, sphere, torus, union};
use crate::kits::village_flat::roof_hatch;
use crate::kits::village_walls::{opening_cut, opening_dress, pointed_shape};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate, half the body of the keep, and its walls.
const HALF: f64 = 2.0 * G - EDGE;
const B: f64 = 33.0;
const W: f64 = 3.0;
const ROOM: f64 = B - W;
/// The turrets: place of their axes, radius outside, inside, and over the deck.
const TC: f64 = 31.0;
const TR: f64 = 9.0;
const BORE: f64 = 6.4;
const TOP: f64 = 10.2;
/// The corners, turning left from the front left one; the stair is in the last.
const CORNERS: [[f64; 2]; 4] = [[-TC, -TC], [TC, -TC], [TC, TC], [-TC, TC]];
const STAIR: usize = 3;
/// Head of the rock, floor and head of the hall, of the solar, and the deck.
const ROCK: f64 = 14.0;
const HALL: f64 = 16.0;
const L1: f64 = 48.0;
const SOLAR: f64 = 50.0;
const L2: f64 = 80.0;
const DECK: f64 = 82.4;
/// Floor of the cellar and half its width.
const CELLAR: f64 = 4.0;
const PIT: f64 = 27.0;
/// How far parapet and turret heads stand out.
const OUT: f64 = 2.2;
/// Head of the tall turret.
const TALL: f64 = 116.0;
/// The hatch [x0, x1, y0, y1] in the floor of the hall, and the place of the arm in it.
const HATCH: [f64; 4] = [12.0, 20.0, -12.0, -4.0];
const ARM: [f64; 2] = [18.6, -8.0];
/// The bridge: front and rear edge of its flight, foot and head of this, left end and rear edge of the landing.
const FLIGHT: [f64; 2] = [-49.6, -41.8];
const RUN: [f64; 2] = [27.0, 7.0];
const LANDING: [f64; 2] = [-8.0, -35.2];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1544);
    let mut pieces = vec![
        ("base", base(cfg, &mut rng)),
        ("bridge", bridge(cfg)),
        ("hall", hall(cfg, &mut rng)),
        ("solar", solar(cfg, &mut rng)),
        ("deck", deck(cfg, &mut rng)),
        ("spire", spire(cfg)),
    ];
    make_room(&mut pieces, "base", "hall", 60.0, 80.0);
    make_room(&mut pieces, "hall", "solar", 60.0, 80.0);
    make_room(&mut pieces, "solar", "deck", 60.0, 80.0);
    filled(pieces)
}

// ---------------------------------------------------------------- shell

/// Outline of the keep with its turrets, `grow` larger, from z0 to z1.
fn mass(cfg: &Cfg, grow: f64, z0: f64, z1: f64) -> Manifold {
    let b = B + grow;
    let mut out = vec![bx(-b, b, -b, b, z0, z1)];
    out.extend(CORNERS.map(|[x, y]| cyl(x, y, z0, TR + grow, z1 - z0, cfg.seg(80))));
    union(&out)
}

/// The room of a storey and the round ones in the turrets, as a cutter.
fn rooms(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    let turrets = CORNERS.map(|[x, y]| cyl(x, y, z0 - 1.0, TR, z1 - z0 + 2.0, cfg.seg(80)));
    let bores = CORNERS.map(|[x, y]| cyl(x, y, z0, BORE, z1 - z0, cfg.seg(64)));
    &diff(&bx(-ROOM, ROOM, -ROOM, ROOM, z0, z1), &turrets) + &union(&bores)
}

/// Direction from a turret to the middle of the keep, as an angle of `kits::underdark::polar`.
fn inward(i: usize) -> f64 {
    let [x, y] = CORNERS[i];
    (-x).atan2(y).to_degrees()
}

/// Pointed door of turret i on the floor z, w wide and h high, in a wall between the radii BORE and r: what to cut and its frame.
fn turret_door(cfg: &Cfg, i: usize, z: f64, [w, h]: [f64; 2], r: f64) -> [Manifold; 2] {
    let [x, y] = CORNERS[i];
    let put = |m: &Manifold| turn(m, 0.0, 0.0, inward(i)).translate(x, y, 0.0);
    let frame = &pointed_shape(cfg, 0.0, z, w, h, -r - 0.6, 1.0 - r, 1.5, None) ^ &cyl(0.0, 0.0, z, r + 0.5, h + 4.0, cfg.seg(80));
    [put(&pointed_shape(cfg, 0.0, z, w, h, -r - 2.0, -4.6, 0.0, None)), put(&frame)]
}

/// A part made for a wall that looks to -Y, on a face of the body.
fn on(m: &Manifold, face: &str) -> Manifold {
    on_face(m, face, 2.0 * B, 2.0 * B)
}

/// Walls of a storey from zb to zt with the floor at z and its openings, ashlar outside, and a door from the room to every turret,
/// `doors` high.
fn storey(cfg: &Cfg, [zb, z, zt]: [f64; 3], ops: &[(&str, Vec<Opening>)], doors: [f64; 4], rng: &mut Rng) -> Manifold {
    let mut out = vec![&mass(cfg, 0.0, zb, zt) - &rooms(cfg, z, zt + 1.0)];
    let mut dress = Vec::new();
    let mut cuts = Vec::new();
    // the joints of the turrets do not run on inside the walls of the body
    let inside = &bx(-B, B, -B, B, zb - 1.0, zt + 1.0) - &bx(-ROOM, ROOM, -ROOM, ROOM, zb - 1.0, zt + 1.0);
    for (i, [x, y]) in CORNERS.into_iter().enumerate() {
        cuts.push(round_ashlar_cuts(cfg, x, y, TR, zb, zt, rng, 3.5, 6.0, &inside));
        let [hole, frame] = turret_door(cfg, i, z, [if i == STAIR { 8.0 } else { 7.0 }, doors[i]], TR);
        cuts.push(hole.clone());
        dress.push(&frame - &hole);
        // an arrow slit to either side of the corner
        for a in [-40.0, 40.0] {
            let slit = bx(-0.6, 0.6, -TR - 1.0, -4.0, z + 11.0, z + 20.0);
            cuts.push(turn(&slit, 0.0, 0.0, inward(i) + 180.0 + a).translate(x, y, 0.0));
        }
    }
    for (k, (face, list)) in ops.iter().enumerate() {
        let holes: Vec<Manifold> = list.iter().map(|o| opening_cut(cfg, o, W)).collect();
        let keep: Vec<Manifold> = list.iter().map(crate::kits::capital::clear).collect();
        let stones = crate::kits::capital::drop(&ashlar_face(cfg, 43.6, zb, zt, rng, k as i64, false), &keep);
        out.push(on(&stones, face));
        cuts.push(on(&union(&holes), face));
        let frames = union(&list.iter().map(|o| opening_dress(cfg, o, "stone", W)).collect::<Vec<_>>());
        dress.push(on(&(&frames ^ &bx(-B, B, -5.0, W, zb, zt - 0.02)), face));
    }
    union(&[diff(&union(&out), &cuts), union(&dress)])
}

/// Lip under a floor at z: four rails inside the walls of the storey below, `h` from the middle and 2 * l long.
fn rails(h: f64, l: f64, z: f64) -> Manifold {
    let rail = bx(-l, l, -h, 1.6 - h, z - 3.0, z + 0.05);
    union(&[0.0, 90.0, 180.0, 270.0].map(|a| rail.rotate(0.0, 0.0, a)))
}

fn window(u: f64, z0: f64, h: f64) -> Opening {
    Opening { kind: "pointed", u, z0, w: 5.0, h, shutters: false, leaf: "", carve: false }
}

/// In the frame of the stair turret.
fn in_stair(m: &Manifold) -> Manifold {
    let [x, y] = CORNERS[STAIR];
    m.translate(x, y, 0.0)
}

/// What is cut from the floor of the stair turret between z0 and z1: all but the landing before the door.
fn stairwell(cfg: &Cfg, z0: f64, z1: f64) -> Manifold {
    in_stair(&(&cyl(0.0, 0.0, z0, BORE, z1 - z0, cfg.seg(64)) - &wedge(2.0 * BORE, 45.0, 85.0, z0 - 1.0, z1 + 1.0)))
}

// ---------------------------------------------------------------- rock, cellar, bridge

/// Distance of a point outside the outline of the keep.
fn outside(x: f64, y: f64) -> f64 {
    let turret = (x.abs() - TC).hypot(y.abs() - TC) - TR;
    turret.min(x.abs().max(y.abs()) - B)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (rough, broad) = (Noise3::new(3.0, 1544), Noise3::new(9.0, 1545));
    let bed = 2.7;
    let height = |x: f64, y: f64| {
        let d = outside(x, y) - 1.4;
        if d <= 0.0 {
            return ROCK;
        }
        // the court before the door is cut level into the rock
        if x > -10.5 && x < 40.0 && y < -30.0 {
            return YARD;
        }
        let wild = 2.4 * broad.at(v(x, y, 0.0)) + 0.9 * rough.at(v(x, y, 5.0));
        let h = ROCK - 1.05 * d + wild * smoothstep(0.0, 3.0, d);
        // the rock breaks in level beds
        let k = (h / bed).floor();
        let ledge = bed * (k + smoothstep(0.45, 1.0, h / bed - k)) + 0.25 * rough.at(v(x, y, 20.0));
        ledge.clamp(2.2 + 0.3 * rough.at(v(x, y, 40.0)), ROCK - 0.2)
    };
    let axis: Vec<f64> = linspace(-HALF, HALF, cfg.choose(if cfg.draft { 145 } else { 241 }, 181)).collect();
    let rock = relief_slab(&axis, &axis, 0.0, height);
    let pit = diff(
        &bx(-PIT, PIT, -PIT, PIT, CELLAR, ROCK + 1.0),
        &CORNERS.map(|[x, y]| cyl(x, y, 0.0, TR + 4.0, 40.0, cfg.seg(80))),
    );
    let flags = |x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng| union(&flag_joints(cfg, x0, x1, y0, y1, z, rng, 6.0, &[]));
    let court = &flags(-10.0, 39.0, -HALF, -34.8, YARD, rng) - &mass(cfg, 1.9, 0.0, 40.0);
    let floor = &flags(-PIT, PIT, -PIT, PIT, CELLAR, rng) ^ &pit.translate(0.0, 0.0, -1.0);
    let mut out = vec![diff(&rock, &[pit, court, floor])];
    out.extend(cellar(cfg));
    union(&out)
}

/// Pillars of rock, the stores, and the well with its lodger.
fn cellar(cfg: &Cfg) -> Vec<Manifold> {
    let z = CELLAR - 0.1;
    let pillar = [[0.0, z], [3.2, z], [2.3, z + 1.6], [2.1, z + 5.0], [3.6, ROCK - 1.0], [3.6, ROCK - 0.05], [0.0, ROCK - 0.05]];
    let mut out: Vec<Manifold> = [[-9.0, -9.0], [-9.0, 9.0], [9.0, 10.0]].map(|[x, y]| lathe(cfg, &pillar, x, y, 0.0, 12)).into();
    // casks along the rear and the left wall, crates in front
    out.extend([-15.0, -9.0, -3.0, 3.0, 9.0].map(|x| barrel(cfg, x, 21.8, z, 2.6, 6.4)));
    out.extend([-6.0, 0.0, 6.0].map(|y| barrel(cfg, -21.8, y, z, 2.6, 6.4)));
    for (x, y, s, a) in [(-3.0, -20.0, 5.6, 6.0), (4.0, -20.6, 4.6, -12.0), (-9.4, -20.8, 4.4, 20.0)] {
        out.push(crate_box(cfg, x, y, z, s, a));
    }
    // the well
    let [x, y] = [ARM[0] - 1.4, ARM[1]];
    let g = cfg.pick(0.18, 0.3);
    let wall = &cyl(x, y, z, 5.6, 3.1, cfg.seg(64)) - &cyl(x, y, z + 1.2, 4.2, 5.0, cfg.seg(64));
    let joints: Vec<Manifold> = (0..12).map(|k| turn(&bx(-g, g, -7.0, -5.2, z + 0.5, z + 4.0), 0.0, 0.0, 30.0 * f64::from(k)).translate(x, y, 0.0)).collect();
    out.push(diff(&wall, &joints));
    let top = z + 3.1;
    let arm = tentacle(
        cfg,
        &[v(x, y, z + 0.6), v(x + 0.4, y, z + 4.0), v(ARM[0], y, z + 7.2), v(ARM[0], y, ROCK + 1.0)],
        &[2.6, 2.4, 2.2, 2.1],
        v(-1.0, 0.0, 0.0),
    );
    out.push(&arm ^ &bx(-HALF, HALF, -HALF, HALF, 0.0, ROCK - 0.15));
    // two more arms hang over the rim and feel their way
    for (q, reach) in [(-1.0, 4.6), (1.0, 3.4)] {
        let line = [
            v(x - 1.6, y + 1.8 * q, z + 0.8),
            v(x - 3.0, y + 3.2 * q, top + 0.7),
            v(x - 4.4, y + 4.6 * q, top + 0.6),
            v(x - 5.6, y + 5.6 * q, z + 1.0),
            v(x - 5.8 - reach, y + 6.2 * q, z + 0.6),
        ];
        out.push(tentacle(cfg, &line, &[1.3, 1.2, 1.05, 0.9, cfg.pick(0.5, 0.6)], v(0.0, 0.0, -1.0)));
    }
    out
}

/// The bridge stair: a boarded flight, and a landing over an arch whose last planks lie on the rock before the door.
fn bridge(cfg: &Cfg) -> Manifold {
    let [y0, y1] = FLIGHT;
    let [x0, back] = LANDING;
    let [foot, head] = RUN;
    let g = cfg.pick(0.17, 0.28);
    let flight = stair(y0, y1, [-foot, YARD + 0.42], [-head + 0.1, HALL], 6).rotate(0.0, 0.0, 90.0);
    let body = union(&[
        flight,
        bx(x0, head, y0, back, YARD + 0.02, HALL),
        // these planks reach to the wall over the cut edge of the rock
        bx(x0 + 1.4, head - 1.4, back - 1.0, -B - 0.8, ROCK + 0.05, HALL),
    ]);
    let lx = 0.5 * (x0 + head);
    let mut cuts = vec![
        pointed_shape(cfg, lx, YARD, 10.0, 10.8, -60.0, -30.0, 0.0, None),
        pointed_shape(cfg, 13.4, YARD, 5.0, 7.0, -60.0, -30.0, 0.0, None),
    ];
    // boards of the sides and planks of the landing
    for z in linspace(YARD + 2.4, HALL - 2.2, 4) {
        cuts.push(&bx(x0 - 1.0, foot + 1.0, y0 - 1.0, back + 1.0, z - g, z + g) - &bx(x0 + 0.3, foot - 0.3, y0 + 0.3, back - 0.3, 0.0, 30.0));
    }
    cuts.extend(linspace(x0 + 2.5, head - 2.5, 5).map(|x| bx(x - g, x + g, y0 - 1.0, -B, HALL - 0.35, HALL + 1.0)));
    let mut out = vec![diff(&body, &cuts)];
    // railing: posts, a rope from one to the next
    let (r, w, y) = (cfg.pick(0.5, 0.65), 0.8, y0 + 0.9);
    let post = |x: f64, y: f64, z: f64| union(&[bx(x - w, x + w, y - w, y + w, z - 1.0, z + 7.6), at(&sphere(1.05, cfg.seg(20)), v(x, y, z + 7.9))]);
    let slope = (HALL - YARD) / (foot - head);
    let tread = |x: f64| HALL - slope * (x - head);
    let places = [
        v(x0 + 0.9, back - 1.2, HALL),
        v(x0 + 0.9, y, HALL),
        v(head - 1.2, y, HALL),
        v(16.6, y, tread(16.6)),
        v(26.0, y, YARD + 1.2),
    ];
    out.extend(places.map(|p| post(p[0], p[1], p[2])));
    for w in places.windows(2) {
        let (a, b) = (w[0] + v(0.0, 0.0, 6.4), w[1] + v(0.0, 0.0, 6.4));
        out.push(chain(&[a, a.lerp(b, 0.5) - v(0.0, 0.0, 1.1), b], &[r], 14));
    }
    // two rings to lift the bridge by when guests are not wanted
    let ring = torus(1.3, cfg.pick(0.45, 0.6), 12, cfg.seg(28)).rotate(90.0, 0.0, 0.0);
    out.extend([x0 + 3.4, head - 3.4].map(|x| ring.translate(x, y0 - 0.15, HALL - 3.0)));
    union(&out)
}

// ---------------------------------------------------------------- hall

fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let door = Opening { kind: "arch_door", u: 0.0, z0: HALL, w: 12.0, h: 30.5, shutters: false, leaf: "", carve: false };
    let z = HALL + 9.0;
    let ops = [
        ("front", vec![door, window(-15.0, z, 17.0), window(15.0, z, 17.0)]),
        ("right", vec![window(-14.0, z, 17.0), window(14.0, z, 17.0)]),
        ("back", vec![window(-13.0, z, 17.0), window(13.0, z, 17.0)]),
        ("left", [-14.0, 0.0, 14.0].map(|u| window(u, z, 17.0)).to_vec()),
    ];
    let shell = storey(cfg, [ROCK, HALL, L1], &ops, [26.0, 26.0, 26.0, 30.5], rng);
    let [hx0, hx1, hy0, hy1] = HATCH;
    let [hole, lid] = roof_hatch(cfg, hx0, hx1, hy0, hy1, HALL, "+x", HALL - ROCK);
    let keep = bx(hx0 - 0.8, 2.0 * hx1 - hx0 + 1.2, hy0 - 0.8, hy1 + 0.8, 0.0, 40.0);
    let flags = &union(&flag_joints(cfg, -ROOM, ROOM, -ROOM, ROOM, HALL, rng, 6.5, &[keep])) ^ &rooms(cfg, HALL - 1.0, L1);
    let mut out = vec![
        diff(&shell, &[hole, flags]),
        lid,
        rails(PIT - 0.4, 12.0, ROCK),
        in_stair(&winding_stair(cfg, BORE, [HALL, L1], 80.0, 13)),
        on(&beast_spout(cfg).scale(1.25, 1.25, 1.25).translate(0.0, 0.0, L1 - 0.2 - 3.6 + 0.4), "back"),
    ];
    // the leaves of the door stand open inside
    let t = cfg.pick(0.6, 0.75);
    for q in [-1.0, 1.0] {
        let leaf = bx(q * 7.0 - t, q * 7.0 + t, -ROOM - 0.2, -ROOM + 5.8, HALL - 0.1, HALL + 27.0);
        let bands = [5.0, 13.0, 21.0].map(|h| bx(q * 7.0 - t - 0.4, q * 7.0 + t + 0.4, -ROOM - 0.1, -ROOM + 5.2, HALL + h, HALL + h + 1.4));
        out.push(&leaf + &union(&bands));
    }
    out.extend(feast(cfg));
    union(&out)
}

/// Table and benches, the seat of the lord on its dais, the hearth, and the arm that takes the roast.
fn feast(cfg: &Cfg) -> Vec<Manifold> {
    let (s, z) = (cfg.seg(24), HALL);
    let top = z + 7.0;
    let mut out = vec![
        table(cfg, -3.0, 4.0, z, 30.0, 8.0, 7.0),
        bench(cfg, -16.0, 10.0, -2.6, z, 4.2, 3.0),
        bench(cfg, -16.0, 10.0, 10.6, z, 4.2, 3.0),
        hull(&[bx(-9.0, 9.0, 20.0, ROOM + 0.1, z - 0.1, z + 0.6), bx(-8.4, 8.4, 20.6, ROOM + 0.1, z + 1.1, z + 1.2)]),
        high_chair(cfg, 0.0, 0.0, 0.0, 1.0).scale(1.15, 1.15, 1.15).rotate(0.0, 0.0, -90.0).translate(0.0, 25.6, z + 1.25),
        trident(cfg, 0.0, z + 22.0, 1.15).translate(0.0, ROOM, 0.0),
        hearth(cfg, 0.0, 0.0, 0.0, 1.0).scale(1.6, 1.5, 1.6).rotate(0.0, 0.0, -90.0).translate(ROOM, 0.0, z + 0.05),
    ];
    // plates, mugs, a bowl
    // solid on FDM, where the rim would be too thin
    let well = cfg.pick(0.4, 0.7);
    let plate = [[0.0, -0.1], [1.0, -0.1], [1.6, 0.5], [1.6, 0.7], [1.2, 0.7], [0.9, well], [0.0, well]];
    for (x, y) in [(-14.0, 1.8), (-7.0, 1.8), (0.0, 1.8), (-11.0, 6.2), (-3.6, 6.2), (3.6, 6.2)] {
        out.push(lathe(cfg, &plate, x, y, top, 28));
        let mug = [[0.0, -0.1], [0.75, -0.1], [0.75, 1.9], [cfg.pick(0.4, 0.75), 1.9], [cfg.pick(0.4, 0.75), 1.3], [0.0, 1.3]];
        out.push(lathe(cfg, &mug, x + 2.5, y + 0.4, top, 20));
    }
    let bowl = [[0.0, -0.1], [1.2, -0.1], [2.2, 1.3], [2.2, 1.6], [1.7, 1.6], [0.0, 1.1]];
    out.push(lathe(cfg, &bowl, 7.4, 6.0, top, 32));
    // the platter is empty
    out.push(cyl(8.6, 2.0, top - 0.1, 2.3, 0.6, s));
    let [ax, ay] = ARM;
    let arm = tentacle(
        cfg,
        &[v(ax, ay, ROCK - 1.0), v(ax, ay, z + 3.0), v(ax - 0.4, ay + 0.8, z + 8.0), v(ax - 2.4, ay + 3.2, z + 12.2), v(ax - 5.6, ay + 6.4, z + 13.6), v(ax - 8.0, ay + 9.0, z + 12.2), v(ax - 8.6, ay + 10.4, z + 9.8)],
        &[2.1, 2.0, 1.75, 1.5, 1.2, 0.95, 0.75],
        v(-1.0, 0.8, -0.4),
    );
    out.push(&arm ^ &bx(-HALF, HALF, -HALF, HALF, ROCK + 0.15, 99.0));
    // the roast with its bone
    let c = v(ax - 9.4, ay + 10.2, z + 10.2);
    out.push(at(&sphere(1.0, s).scale(2.4, 1.75, 1.6), c));
    out.push(rod(c, c + v(-4.0, 0.3, -0.5), 0.6, s));
    out.extend([0.5, -0.5].map(|q| at(&sphere(0.75, s), c + v(-4.1, 0.3 + q, -0.5))));
    out
}

// ---------------------------------------------------------------- solar

fn solar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = SOLAR + 8.0;
    let pair = |a: f64| vec![window(-a, z, 14.0), window(a, z, 14.0)];
    let ops = [("front", [-14.0, 0.0, 14.0].map(|u| window(u, z, 14.0)).to_vec()), ("right", pair(14.0)), ("back", pair(12.0)), ("left", pair(9.0))];
    let shell = storey(cfg, [L1, SOLAR, L2], &ops, [25.0, 25.0, 25.0, 26.0], rng);
    let boards: Vec<Manifold> = linspace(-ROOM + 3.0, ROOM - 3.0, 19).map(|y| bx(-ROOM, ROOM, y - 0.16, y + 0.16, SOLAR - 0.3, SOLAR + 1.0)).collect();
    let boards = &union(&boards) ^ &rooms(cfg, SOLAR - 1.0, L2);
    let mut out = vec![
        diff(&shell, &[stairwell(cfg, L1 - 1.0, SOLAR + 0.5), boards]),
        rails(ROOM - 0.3, 17.0, L1),
        in_stair(&winding_stair(cfg, BORE, [SOLAR, L2], 85.0, 12)),
    ];
    // corbels that carry the parapet: brackets with a pointed gap between them, on the turrets a plain flare
    let gap = xz_prism(&[[-0.8, L2 - 5.0], [0.8, L2 - 5.0], [0.8, L2 - 2.6], [0.0, L2 - 1.8], [-0.8, L2 - 2.6]], -OUT - 1.0, -0.02);
    let band = diff(&cornice(-22.6, 22.6, L2, OUT, 1.6), &linspace(-19.5, 19.5, 14).map(|u| gap.translate(u, 0.0, 0.0)).collect::<Vec<_>>());
    out.extend(["front", "right", "back", "left"].map(|f| on(&band, f)));
    let flare = [[TR - 0.3, L2 - 1.9 - OUT], [TR, L2 - 1.6 - OUT], [TR + OUT, L2 - 1.6], [TR + OUT, L2], [TR - 0.3, L2]];
    let flares = union(&CORNERS.map(|[x, y]| lathe(cfg, &flare, x, y, 0.0, 80)));
    out.push(&flares - &bx(-ROOM, ROOM, -ROOM, ROOM, 0.0, 200.0));
    out.extend(chamber(cfg, rng));
    union(&out)
}

/// The bed with its posts, books, hearth, table, privy, and the lord in the tub.
fn chamber(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (s, z) = (cfg.seg(28), SOLAR);
    let mut out = vec![
        bed(-5.4, 5.4, 15.0, ROOM + 0.1, z),
        chest(cfg, -4.0, 4.0, 10.6, 14.0, z, 3.6),
        hearth(cfg, 0.0, 0.0, 0.0, 1.0).scale(1.4, 1.3, 1.4).rotate(0.0, 0.0, -90.0).translate(ROOM, 0.0, z + 0.05),
        bookcase(cfg, -20.0, -10.0, -ROOM + 0.05, z, 7.0, -1.0, 3.4, 2, rng),
        table(cfg, 15.0, -21.0, z, 9.0, 6.0, 6.4),
        stool(cfg, 15.0, -15.6, z, 4.4),
    ];
    // posts and tester of the bed
    let p = cfg.pick(0.65, 0.75);
    for x in [-5.4 + p, 5.4 - p] {
        out.extend([15.0 + p, ROOM - p].map(|y| bx(x - p, x + p, y - p, y + p, z - 0.2, z + 17.0)));
    }
    out.push(&bx(-6.0, 6.0, 14.4, ROOM + 0.1, z + 16.6, z + 18.4) - &bx(-4.2, 4.2, 16.4, ROOM - 1.6, z + 10.0, z + 20.0));
    // privy in the front left turret: a board with a hole over the corner
    let [x, y] = CORNERS[0];
    let seat = &(&cyl(x, y, z - 0.1, BORE + 0.2, 4.4, s) ^ &turn(&bx(-9.0, 9.0, 1.2, 9.0, 0.0, 99.0), 0.0, 0.0, inward(0)).translate(x, y, 0.0))
        - &turn(&cyl(0.0, 3.8, z + 1.0, 1.4, 9.0, s), 0.0, 0.0, inward(0)).translate(x, y, 0.0);
    out.push(seat);
    // letters on the table, a candle
    out.push(bx(12.6, 15.0, -22.6, -19.6, z + 6.3, z + 6.9));
    out.push(lathe(cfg, &[[0.0, -0.1], [1.1, -0.1], [1.1, 0.5], [0.6, 0.9], [0.6, 3.2], [0.35, 3.6], [0.0, 4.4]], 17.6, -21.4, z + 6.4, 20));
    out.extend(tub(cfg));
    out
}

/// The lord of the keep in the tub: knees, belly, beard and the fleet.
fn tub(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let c = v(-17.0, 3.0, SOLAR);
    let oval = |r: f64, z: f64, h: f64| cyl(0.0, 0.0, 0.0, r, h, cfg.seg(64)).scale(1.45, 1.0, 1.0).translate(c[0], c[1], c[2] + z);
    let egg = |x: f64, y: f64, z: f64, a: f64, b: f64, h: f64| sphere(1.0, s).scale(a, b, h).translate(c[0] + x, c[1] + y, c[2] + z);
    let mut out = vec![
        &oval(4.6, -0.1, 6.2) - &oval(3.7, 4.6, 5.0),
        oval(4.85, 1.0, 1.0),
        oval(4.85, 4.0, 1.0),
        // trunk against the head of the tub, arms on the rim
        egg(-3.4, 0.0, 6.0, 1.8, 2.5, 3.4),
        egg(-3.4, 0.0, 10.4, 1.4, 1.35, 1.6),
        egg(-2.3, 0.0, 9.5, 1.0, 1.15, 1.6),
        egg(-2.0, 0.0, 10.6, 0.45, 0.4, 0.45),
        // knees out of the water
        egg(2.9, -1.3, 5.6, 0.95, 0.9, 1.6),
        egg(3.3, 1.4, 5.3, 0.95, 0.9, 1.5),
        at(&toy_ship(cfg, 0.62), c + v(0.5, -0.4, 4.35)),
    ];
    for q in [-1.0, 1.0] {
        let p = |x: f64, y: f64, z: f64| c + v(x, q * y, z);
        out.push(chain(&[p(-3.4, 2.0, 8.2), p(-2.4, 3.6, 6.6), p(-0.6, 3.95, 6.3)], &[0.85, 0.7, 0.75], 18));
        out.push(at(&sphere(cfg.pick(0.28, 0.4), 12), p(-2.15, 0.6, 11.0)));
    }
    // a crown is never taken off
    let ring = &cyl(c[0] - 3.4, c[1], c[2] + 11.0, 1.45, 1.0, s) - &cyl(c[0] - 3.4, c[1], c[2] + 11.6, 0.8, 3.0, s);
    out.push(ring);
    for k in 0..6 {
        let (sin, cos) = (60.0 * f64::from(k)).to_radians().sin_cos();
        out.push(at(&crate::kits::village::cone(0.0, 0.0, 0.0, 0.5, 0.3, 1.0, 12), c + v(-3.4 + 1.05 * cos, 1.05 * sin, 11.8)));
    }
    out
}

// ---------------------------------------------------------------- deck and spire

/// Head of a low turret at (x, y) with its floor 9.6 over the deck: hollow below, crenels round the rim.
fn turret_head(cfg: &Cfg, [x, y]: [f64; 2]) -> [Manifold; 2] {
    let (z, out) = (DECK + 9.6, TOP + 1.2);
    let prof = [[0.0, DECK - 0.1], [TOP, DECK - 0.1], [TOP, z - 1.2], [out, z], [out, z + 2.6], [out - 2.2, z + 2.6], [out - 2.2, z], [0.0, z]];
    let ring = &cyl(x, y, z + 2.5, out, 4.0, cfg.seg(80)) - &cyl(x, y, z + 1.0, out - 2.2, 9.0, cfg.seg(80));
    let gaps: Vec<Manifold> = (0..8).map(|k| turn(&bx(-2.0, 2.0, -20.0, -5.0, z + 2.6, z + 9.0), 0.0, 0.0, 45.0 * f64::from(k)).translate(x, y, 0.0)).collect();
    // the hollow closes at 45 degrees
    let void = [[0.0, L2 - 1.0], [BORE, L2 - 1.0], [BORE, DECK - 0.6], [1.0, DECK - 0.6 + BORE - 1.0], [0.0, DECK - 0.6 + BORE - 1.0]];
    [&lathe(cfg, &prof, x, y, 0.0, 80) + &diff(&ring, &gaps), lathe(cfg, &void, x, y, 0.0, 64)]
}

fn deck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let slab = mass(cfg, OUT, L2, DECK);
    let [tx, ty] = CORNERS[STAIR];
    // the tall turret with its flared head
    let tall = [[0.0, DECK - 0.1], [TOP, DECK - 0.1], [TOP, TALL - 3.2], [TOP + 1.2, TALL - 2.0], [TOP + 1.2, TALL], [0.0, TALL]];
    let mut solid = vec![slab, lathe(cfg, &tall, tx, ty, 0.0, 80)];
    let mut cuts = vec![
        stairwell(cfg, L2 - 1.0, DECK + 0.5),
        in_stair(&cyl(0.0, 0.0, DECK, BORE, 60.0, cfg.seg(64))),
        round_ashlar_cuts(cfg, tx, ty, TOP, DECK, TALL - 3.4, rng, 3.5, 6.0, &Manifold::empty()),
    ];
    for i in 0..3 {
        let [head, void] = turret_head(cfg, CORNERS[i]);
        solid.push(head);
        cuts.push(void);
        cuts.push(round_ashlar_cuts(cfg, CORNERS[i][0], CORNERS[i][1], TOP, DECK, DECK + 8.3, rng, 3.5, 6.0, &Manifold::empty()));
    }
    let [door, frame] = turret_door(cfg, STAIR, DECK, [8.0, 30.5], TOP);
    cuts.push(door.clone());
    // slits that light the stair
    for (a, z) in [(0.0, 12.0), (-60.0, 19.0), (60.0, 19.0)] {
        cuts.push(in_stair(&turn(&bx(-0.6, 0.6, -TOP - 2.0, -4.0, DECK + z, DECK + z + 7.0), 0.0, 0.0, inward(STAIR) + 180.0 + a)));
    }
    let area = diff(
        &bx(-B + 0.6, B - 0.6, -B + 0.6, B - 0.6, DECK - 1.0, DECK + 1.0),
        &CORNERS.map(|[x, y]| cyl(x, y, 60.0, TOP + 0.8, 40.0, cfg.seg(64))),
    );
    cuts.push(&union(&flag_joints(cfg, -B, B, -B, B, DECK, rng, 6.5, &[])) ^ &area);
    let mut out = vec![diff(&union(&solid), &cuts), &frame - &door, rails(ROOM - 0.3, 17.0, L2)];
    let wall = parapet(-21.8, 21.8, 4).translate(0.0, -OUT, DECK - Z_WALK);
    let spout = beast_spout(cfg).translate(0.0, -OUT, DECK + 2.2);
    for f in ["front", "right", "back", "left"] {
        out.push(on(&union(&[wall.clone(), spout.translate(-9.0, 0.0, 0.0), spout.translate(9.0, 0.0, 0.0)]), f));
    }
    out.extend(watch(cfg, rng));
    union(&out)
}

/// Signal fire, flag, stones for the ballista, a deck chair with a bucket, and the gull that has the best place.
fn watch(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (s, z) = (cfg.seg(24), DECK);
    let floor = DECK + 9.6;
    let [fx, fy] = CORNERS[1];
    let mut out = vec![
        cyl(fx, fy, floor - 0.1, 3.4, 1.3, s),
        fire_basket(cfg, fx, fy, floor + 1.1, rng),
        at(&gull(cfg).rotate(0.0, 0.0, 90.0), v(CORNERS[2][0], CORNERS[2][1], floor + 1.6)),
        lathe(cfg, &[[0.0, -0.1], [2.6, -0.1], [1.4, 1.2], [1.0, 1.6], [0.0, 1.6]], CORNERS[2][0], CORNERS[2][1], floor, 24),
    ];
    // flag with the trident's three tails
    let [x, y] = CORNERS[0];
    let r = cfg.pick(0.7, 0.8);
    out.push(cyl(x, y, floor - 0.1, r, 19.0, s));
    out.push(crate::kits::village::cone(x, y, floor - 0.1, 2.0, r, 2.0, s));
    out.push(at(&sphere(1.2, s), v(x, y, floor + 19.2)));
    let t = cfg.pick(0.4, 0.55);
    let edge = [[0.0, 10.0], [4.0, 9.2], [9.6, 10.8], [6.8, 12.0], [9.8, 13.6], [6.8, 15.2], [9.6, 17.0], [4.0, 17.0], [0.0, 18.0]];
    out.push(xz_prism(&edge, -t, t).translate(x, y, floor));
    // round shot in a pyramid
    let ball = |x: f64, y: f64, h: f64| at(&sphere(1.7, s), v(x, y, z + h));
    out.extend([[24.5, -14.0], [27.7, -14.0], [26.1, -11.2]].map(|[x, y]| ball(x, y, 1.5)));
    out.push(ball(26.1, -13.0, 4.1));
    // the chair: two frames and the canvas between them
    let c = v(-6.0, -23.0, z);
    let bar = cfg.pick(0.5, 0.65);
    for q in [-2.4, 2.4] {
        out.push(rod(c + v(q, -3.2, 0.2), c + v(q, 3.0, 7.6), bar, 14));
        out.push(rod(c + v(q, 2.8, 0.2), c + v(q, -2.4, 4.2), bar, 14));
    }
    out.push(rod(c + v(-2.6, 3.0, 7.6), c + v(2.6, 3.0, 7.6), bar, 14));
    out.push(rod(c + v(-2.6, -2.4, 4.2), c + v(2.6, -2.4, 4.2), bar, 14));
    let seat = [v(0.0, 3.0, 7.6), v(0.0, 1.6, 4.0), v(0.0, 0.0, 2.6), v(0.0, -2.4, 4.2)];
    for w in seat.windows(2) {
        let across = |p: V3| rod(c + p - v(2.5, 0.0, 0.0), c + p + v(2.5, 0.0, 0.0), cfg.pick(0.4, 0.55), 12);
        out.push(hull(&[across(w[0]), across(w[1])]));
    }
    // a bucket with a fish in it
    let bucket = [[0.0, -0.1], [1.2, -0.1], [1.7, 2.8], [cfg.pick(1.2, 0.7), 2.8], [cfg.pick(1.1, 0.5), 2.0], [0.0, 2.0]];
    let fin = cfg.pick(0.35, 0.5);
    out.push(lathe(cfg, &bucket, c[0] + 5.6, c[1], z, 28));
    out.push(hull(&[at(&sphere(0.6, 14), c + v(5.6, 0.0, 1.8)), at(&sphere(fin, 12), c + v(5.8, 0.0, 4.0))]));
    out.push(hull(&[at(&sphere(fin, 12), c + v(5.8, 0.0, 3.9)), at(&sphere(fin, 12), c + v(5.0, 0.0, 5.1)), at(&sphere(fin, 12), c + v(6.7, 0.0, 5.0))]));
    out
}

/// Slate roof of the tall turret.
fn spire(cfg: &Cfg) -> Manifold {
    let [x, y] = CORNERS[STAIR];
    conical_roof(cfg, x, y, TOP + 1.2, TALL, 21.0, BORE, 1.4, 3.0, 2.8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn whole(name: &str, m: &Manifold, cfg: &Cfg) {
        let bodies: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
        assert_eq!(bodies.len(), 1, "{name}, fdm {}: {bodies:.1?}", cfg.fdm);
    }

    /// The bridge is one body between the court and the sill of the door and misses the rock and the walls.
    #[test]
    fn bridge_fits() {
        for cfg in &cfgs() {
            let m = bridge(cfg);
            whole("bridge", &m, cfg);
            let b = bounds(&m);
            assert!(b[1] > -HALF && b[2] > YARD && b[3] < HALF && b[4] < -B - 0.7, "{b:.1?}");
            assert!((&m ^ &mass(cfg, 1.8, 0.0, ROCK)).volume() < 0.01 && (&m ^ &mass(cfg, 0.75, 0.0, L1)).volume() < 0.01);
            whole("spire", &spire(cfg), cfg);
        }
    }

    /// What stands in the rooms stands on the floor or is fixed to a wall, and stays below the lip of the floor above.
    #[test]
    fn nothing_floats() {
        for cfg in &cfgs() {
            let box_ = |half: f64, z: f64, h: f64| &bx(-half - 3.0, half + 3.0, -half - 3.0, half + 3.0, z - 2.0, z + h) - &bx(-half, half, -half, half, z, z + h + 1.0);
            let [hole, _] = roof_hatch(cfg, HATCH[0], HATCH[1], HATCH[2], HATCH[3], HALL, "+x", HALL - ROCK);
            let turret = |i: usize, z: f64| {
                let [x, y] = CORNERS[i];
                &cyl(x, y, z - 2.0, TR, 7.0, 64) - &cyl(x, y, z, BORE, 9.0, 64)
            };
            let solar = &(&box_(ROOM, SOLAR, 26.0) - &cyl(-TC, -TC, SOLAR, TR - 0.5, 40.0, 64)) + &turret(0, SOLAR);
            let crown = union(&[bx(-33.0, 33.0, -33.0, 33.0, L2, DECK), turret_head(cfg, CORNERS[0])[0].clone(), turret_head(cfg, CORNERS[1])[0].clone(), turret_head(cfg, CORNERS[2])[0].clone()]);
            for (name, room, things, top) in [
                ("cellar", box_(PIT, CELLAR, 9.0), union(&cellar(cfg)), ROCK),
                ("hall", &box_(ROOM, HALL, 26.0) - &hole, union(&feast(cfg)), L1 - 3.0),
                ("solar", solar, union(&chamber(cfg, &mut Rng::new(1))), L2 - 3.0),
                ("deck", crown, union(&watch(cfg, &mut Rng::new(1))), 120.0),
            ] {
                assert!(bounds(&things)[5] < top, "{name}: {:.1?}", bounds(&things));
                whole(name, &(&room + &things), cfg);
            }
        }
    }

    /// 25 mm bases stand in the hall and in the solar, a 50 mm base on the deck.
    #[test]
    fn bases_fit() {
        for cfg in &cfgs() {
            let round = |x: f64, y: f64, z: f64, r: f64| cyl(x, y, z + 0.1, r, 3.0, 96);
            let free = |things: &[Manifold], base: &Manifold| (&union(things) ^ base).volume() < 0.01;
            assert!(free(&feast(cfg), &round(-4.0, -17.0, HALL, 12.5)), "hall, fdm {}", cfg.fdm);
            assert!(free(&chamber(cfg, &mut Rng::new(1)), &round(4.0, -4.0, SOLAR, 12.5)), "solar, fdm {}", cfg.fdm);
            assert!(free(&watch(cfg, &mut Rng::new(1)), &round(0.0, 8.0, DECK, 25.0)), "deck, fdm {}", cfg.fdm);
        }
    }

    /// Each piece is one body, and no piece cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for cfg in &cfgs() {
            let built = build(cfg).unwrap();
            for (name, m) in &built.pieces {
                whole(name, m, cfg);
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {}: {shared:?}", cfg.fdm);
        }
    }
}
