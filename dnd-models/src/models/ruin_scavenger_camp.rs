//! Fallen City and Sewers (#211), batch 5: Scavengers' Camp (#223), 2x2. The back and the left wall of a house still
//! stand; people who pick the ruins over have moved into the corner. Pieces: `base`, with the walls, a campfire with its
//! pot, two made beds and a rolled one, salvage sorted into dressed stone, timber, metal and goods, and a barricade of a
//! door, a cart wheel and stakes across the gap in front; `tarp`, the patched canvas on its poles, which stands in two
//! stone sockets, lies on two corbels of the back wall and lifts off.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, v};
use crate::kits::ruin::{
    Hole, PH, STOREY, beam, block, course, crack, creeper, flags, paving_plate, pits_spalls, tuft, wall,
};
use crate::kits::ruin_props::{H, ZF, ZT, campfire, jar, pebbles, place, pot, wooden_crate};
use crate::kits::steppe_camp::{bedroll, sack, wheel};
use crate::kits::steppe_stakes::pointed;
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, cone, cyl, cyl_x, diff, hull, lashing, relief_slab, rod, rope, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half width of the house (outer face).
const W: f64 = 22.0;
/// Corbels that carry the tarpaulin: their places, and the height of their tops.
const CORBELS: [f64; 2] = [-13.0, 4.0];
const CZ: f64 = 35.5;
/// Front poles of the tarpaulin: places, line and radius.
const POLES: [f64; 2] = [-16.2, 6.2];
const POLE_Y: f64 = 2.4;
const POLE_R: f64 = 1.0;
/// Pole along the wall: line and height. The canvas falls from it at 45 degrees to (`LOW_Y`, `LOW_Z`).
const TOP_Y: f64 = 17.9;
const TOP_Z: f64 = CZ + 0.92;
const LOW_Y: f64 = 1.2;
const LOW_Z: f64 = TOP_Z - 0.25 - (TOP_Y - LOW_Y);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(223);
    let base = base(cfg, &mut rng);
    filled(vec![("base", base), ("tarp", tarp(cfg, &mut rng))])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![
        paving_plate(cfg, H, H, rng, 6.4),
        flags(cfg, -W + 1.0, W - 1.0, -W + 1.0, W - 1.0, PH - 0.5, ZF, rng, 5.6, 0.12, 0.25, None),
    ];
    parts.extend(walls(cfg, rng));
    parts.extend(fittings(cfg, rng));
    parts.extend(living(cfg, rng));
    parts.extend(salvage(cfg, rng));
    parts.extend(barricade(cfg, rng));
    parts.extend(pebbles(cfg, &[[-12.0, -8.4], [10.6, -14.0], [-23.6, 3.0], [23.8, -9.0], [16.0, 23.8]], rng, [1.4, 2.2], PH));
    parts.extend([
        tuft(cfg, -23.8, -12.0, PH, rng, 2.4, None),
        tuft(cfg, 23.9, 4.0, PH, rng, 2.6, None),
        tuft(cfg, -20.8, 23.9, PH, rng, 2.4, None),
        tuft(cfg, 9.6, -23.9, PH, rng, 2.2, None),
    ]);
    let m = &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 80.0);
    let pits = (0..12).map(|_| v(rng.uniform(-8.0, 20.0), W + 0.3, rng.uniform(5.0, 24.0))).collect::<Vec<_>>();
    diff(&m, &pits_spalls(cfg, &pits, &[], rng, 1.0))
}

/// Back and left wall up to the first floor, stubs in front and on the right.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let n = (STOREY / course(cfg)).round() as i64;
    let window = |u: f64| Hole { u, z0: 14.6, w: 6.4, h: 12.6, arch: true, ..Default::default() };
    let l = 2.0 * W;
    let back = wall(
        cfg, l, PH, n, rng, &[[-22.0, 13.0], [-17.0, 19.0], [-12.0, 29.0], [-9.4, ZT], [22.0, ZT]], &[window(4.6)], 1, T, T,
        &[vec![[16.0, 37.0], [14.4, 30.0], [16.6, 22.0], [15.0, 13.0]], vec![[-12.6, 24.0], [-14.0, 17.0], [-12.2, 9.0]]], true,
    );
    let left = wall(
        cfg, l, PH, n, rng, &[[-22.0, ZT], [0.0, ZT], [3.0, 33.0], [9.0, 25.0], [15.0, 17.0], [22.0, 11.0]], &[window(-9.6)], 2, T, T,
        &[vec![[-1.4, 36.0], [0.4, 29.0], [-1.8, 21.0], [-0.2, 12.0]]], true,
    );
    let front = wall(
        cfg, l, PH, n, rng, &[[-22.0, 12.0], [-17.0, 9.0], [-10.6, 6.0], [-9.8, PH], [12.6, PH], [13.4, 6.0], [17.0, 9.0], [22.0, 13.0]],
        &[], 0, T, T, &[], true,
    );
    let right = wall(
        cfg, l, PH, n, rng, &[[-22.0, 13.0], [-15.0, 8.0], [-8.0, 6.0], [2.0, 6.0], [9.0, 9.0], [15.0, 7.0], [22.0, 13.0]], &[], 1, T,
        T, &[], true,
    );
    // boards nailed over the left window from outside, and a sign scratched beside it
    let boards = [(16.4, 5.0), (20.6, -7.0), (24.6, 4.0)].map(|(z, a)| {
        let b = bx(-5.6, 5.6, -0.6, 0.6, -1.4, 1.4);
        let nails = [-4.6, 4.6].map(|x| sphere(cfg.pick(0.4, 0.55), 10).translate(x, -0.6, 0.0));
        union(&[vec![b], nails.to_vec()].concat()).rotate(0.0, a, 0.0).translate(-9.6, -0.95, z)
    });
    let left = union(&[vec![left], boards.to_vec()].concat());
    let tally = (0..5).map(|k| crack(cfg, &[[4.6 + 1.5 * k as f64, 17.0], [4.9 + 1.5 * k as f64, 13.6]], 0.0, 0.6));
    let left = diff(&left, &tally.collect::<Vec<_>>());
    let vine = creeper(cfg, &[[17.6, PH], [16.0, 9.0], [18.0, 17.0], [16.4, 26.0], [18.0, 34.0]], rng, None, None, 1.7);
    let vine2 = creeper(cfg, &[[-9.0, PH], [-7.4, 9.0], [-9.2, 17.0], [-7.6, 24.0]], rng, None, None, 1.7);
    vec![
        place(&union(&[back, vine, vine2]), "back", 0.0, W),
        place(&left, "left", -W, 0.0),
        place(&front, "front", 0.0, -W),
        place(&right, "right", W, 0.0),
    ]
}

/// What the tarpaulin stands on: corbels with ropes over the wall that a stone holds down, and sockets for the poles.
fn fittings(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let y = W - T;
    for x in CORBELS {
        out.push(hull(&[
            bx(x - 1.5, x + 1.5, TOP_Y - 1.0, y + 0.6, CZ - 1.2, CZ),
            bx(x - 1.5, x + 1.5, y + 0.2, y + 0.6, CZ - 4.6, CZ - 4.5),
        ]));
        let pts = [v(x, y + 0.2, CZ - 0.6), v(x, y + 0.2, ZT + 0.3), v(x, W + 0.3, ZT + 0.3), v(x, W + 0.3, 27.6)];
        out.push(rope(&pts, cfg.pick(0.5, 0.65)));
        out.push(block(cfg, x, W + 1.4, 26.4, 3.2, rng, 12.0));
    }
    for x in POLES {
        let stone = hull(&[bx(x - 2.5, x + 2.5, POLE_Y - 2.4, POLE_Y + 2.4, ZF - 0.5, ZF + 2.0), cyl(x, POLE_Y, ZF, 1.9, 2.8, 8)]);
        out.push(diff(&stone, &[cyl(x, POLE_Y, ZF + 0.6, POLE_R + 0.35, 5.0, cfg.seg(24))]));
    }
    out
}

/// Fire, seats and beds.
fn living(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![campfire(cfg, 0.6, -7.2, ZF, rng)];
    out.push(beam(cfg, v(-7.0, -10.4, ZF + 0.9), v(-6.0, -3.0, ZF + 0.9), 2.4, rng, [false, true], false, None, 0.0));
    out.push(block(cfg, 7.4, -8.6, ZF + 0.8, 3.8, rng, 6.0));
    for (x, y, a) in [(-12.0, 11.0, 2.0), (-4.0, 10.4, -7.0)] {
        out.push(bed(cfg, rng).rotate(0.0, 0.0, a).translate(x, y, ZF));
    }
    out.push(bedroll(cfg, 2.6, 15.6, ZF - 0.15, 6.0, 1.5, 84.0));
    // boots by the bed and a pot on the floor
    for x in [-8.6, -7.0] {
        out.push(union(&[cyl(x, 5.4, ZF - 0.1, 0.62, 2.0, 14), sphere(1.0, 14).scale(0.62, 1.1, 0.55).translate(x, 4.7, ZF + 0.3)]));
    }
    out.push(pot(cfg, 2.0, 8.6, ZF - 0.05));
    out
}

/// Bed on the floor, 5.6 x 14: a straw mat, a rolled coat as a pillow and a blanket thrown back.
fn bed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let k = rng.uniform(0.0, 3.0);
    let xs: Vec<f64> = linspace(-2.9, 2.9, 14).collect();
    let ys: Vec<f64> = linspace(-6.8, 2.4, 22).collect();
    let blanket = relief_slab(&xs, &ys, 0.2, |x, y| {
        let body = 0.7 * (1.0 - (x / 3.4).powi(2));
        1.5 + body + 0.24 * ((y * 1.3 + k).sin() + (x * 1.7 + y * 0.6).sin())
    });
    let fold = cyl_x(2.4, 1.6, 0.85, -2.9, 2.9, cfg.seg(16));
    let pillow = cyl_x(5.4, 1.5, 1.2, -2.2, 2.2, cfg.seg(20));
    let ties = [-1.2, 1.2].map(|x| cyl_x(5.4, 1.5, 1.45, x - 0.4, x + 0.4, cfg.seg(20)));
    union(&[vec![bx(-2.7, 2.7, -7.0, 7.0, -0.2, 0.9), blanket, fold, pillow], ties.to_vec()].concat())
}

/// Salvage, sorted: dressed stone and timber on the right, metal in front of them, goods along the left wall.
fn salvage(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    // three courses of dressed stone on a core
    let (sx, sy, sz, g) = (3.6, 2.7, 2.1, cfg.pick(0.35, 0.55));
    out.push(bx(9.4 + 0.5, 9.4 + 3.0 * sx - 0.5, 13.4 + 0.5, 13.4 + 2.0 * sy - 0.5, ZF - 0.3, ZF + 2.9 * sz));
    for k in 0..3 {
        for i in 0..3 {
            for j in 0..2 {
                if k == 2 && i == 2 {
                    continue;
                }
                let (x, y, z) = (9.4 + i as f64 * sx, 13.4 + j as f64 * sy, ZF - 0.1 + k as f64 * sz);
                let e = rng.uniform(-0.2, 0.2);
                out.push(bx(x + g / 2.0, x + sx - g / 2.0, y + g / 2.0 + e, y + sy - g / 2.0 + e, z, z + sz - 0.2));
            }
        }
    }
    out.push(block(cfg, 12.0, 11.8, ZF + 0.7, 2.6, rng, 12.0));
    // timber
    for (k, (y, z)) in [(4.2, 0.9), (6.5, 0.9), (8.8, 0.9), (5.4, 2.85), (7.7, 2.85)].into_iter().enumerate() {
        let (a, b) = (9.6 + rng.uniform(-0.6, 0.6), 19.0 + rng.uniform(-0.8, 0.5));
        out.push(beam(cfg, v(a, y, ZF + z), v(b, y, ZF + z), 2.1, rng, [k % 2 == 0, k % 3 == 1], false, None, 0.0));
    }
    // metal: a heap with a shield, a helmet, a sword and a pot sticking out of it
    let (x, y) = (14.4, -4.6);
    out.push(sphere(1.0, cfg.seg(28)).scale(5.0, 4.2, 2.2).translate(x, y, ZF - 0.2));
    let s = cfg.seg(36);
    let shield = union(&[
        cyl(0.0, 0.0, 0.0, 3.2, 1.0, s),
        diff(&cyl(0.0, 0.0, 0.0, 3.2, 1.5, s), &[cyl(0.0, 0.0, -1.0, 3.2 - cfg.pick(0.7, 1.0), 4.0, s)]),
        sphere(1.1, cfg.seg(20)).scale(1.0, 1.0, 0.8).translate(0.0, 0.0, 1.0),
    ]);
    out.push(shield.rotate(38.0, 0.0, -20.0).translate(x - 1.0, y - 2.0, ZF + 1.4));
    let helmet = union(&[
        &sphere(1.6, cfg.seg(28)).scale(1.0, 1.1, 1.15) ^ &bx(-3.0, 3.0, -3.0, 3.0, 0.0, 3.0),
        cyl(0.0, 0.0, -0.5, 1.95, 0.8, cfg.seg(28)),
        bx(-0.4, 0.4, -2.1, -1.3, -1.4, 0.6),
    ]);
    out.push(helmet.rotate(-14.0, 10.0, 30.0).translate(x + 2.2, y - 0.6, ZF + 2.0));
    let (bw, bt) = (cfg.pick(0.65, 0.8), cfg.pick(0.35, 0.55));
    let sword = union(&[
        hull(&[bx(-bw, bw, -bt, bt, 0.0, 9.0), bx(-0.3, 0.3, -bt, bt, -1.6, -1.5)]),
        bx(-2.0, 2.0, -0.55, 0.55, 8.6, 9.7),
        cyl(0.0, 0.0, 9.0, 0.6, 3.0, 14),
        sphere(0.95, 14).translate(0.0, 0.0, 12.3),
    ]);
    out.push(sword.rotate(9.0, -14.0, 25.0).translate(x + 0.4, y + 1.6, ZF - 0.6));
    out.push(pot(cfg, 0.0, 0.0, 0.0).rotate(64.0, 0.0, 70.0).translate(x - 3.6, y + 1.4, ZF + 1.3));
    out.push(cone(x + 4.0, y + 1.8, ZF - 0.1, 1.6, 1.3, 1.6, s));
    // goods under the left wall: crates, a jar and sacks
    out.extend([
        wooden_crate(cfg, -17.0, -10.6, ZF, 4.0, 4.4),
        wooden_crate(cfg, -16.8, -5.6, ZF, -7.0, 4.0),
        wooden_crate(cfg, -17.2, -8.6, ZF + 3.95, 12.0, 3.2),
        jar(cfg, -16.6, -4.8, ZF + 3.95, 1.4, 3.6, 0.0, rng),
        jar(cfg, -17.6, -14.4, ZF, 1.6, 4.6, 0.0, rng),
        sack(cfg, -13.0, -9.8, ZF, 30.0, 1.0),
        sack(cfg, -12.6, -6.4, ZF, 100.0, 0.9),
    ]);
    out
}

/// The barricade in the gap of the front wall: a door leaning on struts, a cart wheel, a plank, a barrel and stakes.
fn barricade(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    // the door: planks, two ledges and a ring
    let g = cfg.pick(0.35, 0.5);
    let mut door = vec![diff(
        &bx(-5.2, 5.2, -0.8, 0.8, 0.0, 15.0),
        &[-3.1, -1.0, 1.1, 3.2].map(|x| bx(x - g / 2.0, x + g / 2.0, -2.0, -0.45, -1.0, 16.0)),
    )];
    door.extend([2.4, 11.4].map(|z| bx(-4.8, 4.8, -1.3, -0.5, z, z + 1.7)));
    door.push(sphere(cfg.pick(0.7, 0.8), 14).translate(3.9, -1.0, 7.4));
    out.push(union(&door).rotate(-14.0, 0.0, 0.0).translate(-4.4, -21.0, ZF - 0.5));
    for x in [-7.6, -1.6] {
        out.push(rod(v(x, -18.2, ZF + 10.4), v(x + 0.4, -12.6, ZF - 0.4), 0.95, cfg.seg(16)));
    }
    out.push(wheel(cfg, 0.0, 0.0, 0.0, 5.4, 8).rotate(0.0, 0.0, 90.0).rotate(-10.0, 0.0, 0.0).translate(4.6, -20.4, ZF - 0.4));
    // a plank across both, and a barrel full of stones behind the wheel
    out.push(beam(cfg, v(-12.0, -20.9, ZF + 3.0), v(9.6, -20.6, ZF + 5.4), 1.3, rng, [true, true], false, Some(2.4), 0.0));
    let s = cfg.seg(32);
    let (bx_, by) = (9.4, -18.4);
    out.push(union(&[
        cone(bx_, by, ZF - 0.05, 2.1, 2.6, 3.4, s),
        cone(bx_, by, ZF + 3.34, 2.6, 2.1, 3.4, s),
        cyl(bx_, by, ZF + 1.0, 2.65, 0.8, s),
        cyl(bx_, by, ZF + 4.8, 2.7, 0.8, s),
    ]));
    out.extend([(8.6, -18.8), (10.2, -17.8)].map(|(x, y)| block(cfg, x, y, ZF + 6.9, 2.0, rng, 20.0)));
    // sharpened stakes through the barricade
    for (x, dx, z) in [(-8.2, -1.0, 9.0), (-4.6, 0.8, 10.4), (-0.6, -0.4, 9.4), (3.4, 1.2, 10.0)] {
        out.push(pointed(cfg, v(x, -17.0, ZF - 0.3), v(x + dx, -24.6, ZF + z), 0.95));
    }
    out
}

/// The canvas: a ridge pole for the corbels, two poles for the sockets, a patch, a hole and a ragged hem.
fn tarp(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ct = cfg.pick(1.0, 1.4);
    let (x0, x1) = (-18.6, 8.4);
    let l = (TOP_Y - LOW_Y) * 2.0_f64.sqrt();
    let xs: Vec<f64> = linspace(x0, x1, 48).collect();
    let ss: Vec<f64> = linspace(0.0, l, 44).collect();
    // it hangs through between the poles and the wall
    let sag = |x: f64, s: f64| {
        let f = (PI * s / l).sin();
        0.9 * f * (PI * (x - x0) / (x1 - x0)).sin() + 0.2 * f * (x * 1.5).sin()
    };
    let sheet = &relief_slab(&xs, &ss, -4.0, |x, s| ct - sag(x, s)) - &relief_slab(&xs, &ss, -5.0, |x, s| -sag(x, s));
    // the patch follows the canvas
    let (px, ps): (Vec<f64>, Vec<f64>) = (linspace(-0.6, 4.6, 12).collect(), linspace(7.0, 12.4, 12).collect());
    let p = cfg.pick(0.35, 0.5);
    let mut on = vec![sheet, relief_slab(&px, &ps, -0.1, |x, s| ct - sag(x, s) + p)];
    if !cfg.fdm {
        for t in [0.8, 2.2, 3.6] {
            for (x, s) in [(-0.6 + t, 7.0), (-0.6 + t, 12.4), (-0.6, 7.2 + t), (4.6, 7.2 + t)] {
                on.push(sphere(0.42, 8).translate(x, s, ct - sag(x, s) + 0.25));
            }
        }
    }
    let mut cuts = vec![union(&[cyl(-10.4, 13.6, -4.0, 1.5, 8.0, 7), cyl(-9.0, 14.6, -4.0, 1.0, 8.0, 5)])];
    // the hem, whole at the poles
    let mut x = x0 + 5.0;
    while x < x1 - 5.0 {
        cuts.push(cyl(x, -0.5, -4.0, rng.uniform(0.9, 1.7), 8.0, 7));
        x += rng.uniform(2.6, 4.0);
    }
    let canvas = diff(&union(&on), &cuts).rotate(45.0, 0.0, 0.0).translate(0.0, LOW_Y, LOW_Z);
    // room for the corbels
    let room = CORBELS.map(|x| bx(x - 1.9, x + 1.9, TOP_Y - 1.4, W, 28.0, CZ + 0.02));
    let mut out = vec![diff(&canvas, &room), cyl_x(TOP_Y, TOP_Z, 0.9, x0 - 0.2, x1 + 0.6, cfg.seg(20))];
    for x in [-17.4, -8.6, -4.4, 0.4, 7.6] {
        out.push(lashing(cfg, 0.0, 0.0, 0.0, 0.9).rotate(0.0, 90.0, 0.0).translate(x, TOP_Y, TOP_Z));
    }
    for x in POLES {
        let top = LOW_Z + (POLE_Y - LOW_Y) + 4.4;
        out.push(cyl(x, POLE_Y, ZF + 0.62, POLE_R, top - ZF - 0.62, cfg.seg(20)));
        out.push(sphere(POLE_R, cfg.seg(20)).scale(1.0, 1.0, 0.6).translate(x, POLE_Y, top));
        out.push(lashing(cfg, x, POLE_Y, top - 1.6, POLE_R));
    }
    union(&out)
}
