//! Wharf Segments (#1521), 3x1 in three one-square modules on log cribs filled with stone: a straight, a stair down to the
//! water and an outer corner. The river runs along +X in front of them. Every end has the same section and a socket in the
//! deck for a dog-bone clip, so the modules join in any order; two clips lie in place. Pieces: straight, stair, corner,
//! clip, clip_2.
//!
//! The otters have found the wine. On the straight a cask runs into a puddle, and an otter drifts past on its back with a full
//! tankard on its belly. On the stair a second one brings the next round down to the river.
use crate::geom::{M3, V3, v};
use crate::kits::coast::sack;
use crate::kits::place::Local;
use crate::kits::river::*;
use crate::kits::swamp::{barrel, bollard, coil, crate_box, mooring_post};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, diff, jar, solid, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Middle line of the walkway, where the clips lie.
const MID: f64 = 3.25;
/// Joint: depth, bar, radius and reach of the clip. It leaves 1.6 mm of wood beside the stair.
const JOINT: [f64; 4] = [3.0, 2.4, 1.9, 3.2];
/// Cross logs stand a third of a square apart.
const HEADS: [f64; 3] = [-G / 3.0, 0.0, G / 3.0];
/// Mooring posts: how far before the middle of the square, radius, top.
const POST_Y: f64 = -FRONT - 1.2;
const POST_R: f64 = 1.5;
const POST_Z: f64 = DECK + 5.5;
/// Stair: half width, edge of the deck above it, tread, height and front of the landing stage.
const SW: f64 = 5.6;
const S_TOP: f64 = 5.5;
const TREAD: f64 = 2.8;
const STAGE: f64 = WATER + 1.2;
const STAGE_Y: f64 = -11.0;

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Faces toward the river (in front) and toward the land (behind) of a crib that runs through from end to end.
fn long_faces(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = crib_face(cfg, -END, END, &HEADS, rng).translate(0.0, -FRONT, 0.0);
    union(&[front, land_face(cfg, rng)])
}

/// The side toward the land. It ends on the edge of the square, so its cross logs are cut off flush.
fn land_face(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    &crib_face(cfg, -END, END, &HEADS, rng).rotate(0.0, 0.0, 180.0).translate(0.0, END, 0.0) ^ &bx(-G, G, -G, END, 0.0, 30.0)
}

/// The timber of a module with a socket at each of the `ends` (x, y, direction).
fn with_sockets(cfg: &Cfg, m: &Manifold, ends: &[[f64; 3]]) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    diff(m, &ends.iter().map(|&e| dogbone_socket(cfg, e, DECK, depth, bar, r, reach)).collect::<Vec<_>>())
}

const EAST: [f64; 3] = [G / 2.0, MID, 0.0];
const WEST: [f64; 3] = [-G / 2.0, MID, 180.0];
/// End of the corner toward the land: that of a module turned a quarter to the left.
const NORTH: [f64; 3] = [-MID, G / 2.0, 90.0];

fn straight(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(1521);
    let post = [-G / 6.0, POST_Y];
    let timber = union(&[
        crib_body([-END, END, -FRONT, END], [false, false, true, true]),
        long_faces(cfg, &mut rng),
        planks(cfg, -END, END, -FRONT, END, [true, false], &mut rng),
    ]);
    let z = DECK - 0.1;
    union(&[
        water(cfg, 1.0, 1.0, &[[post[0], post[1], POST_R]], 1521),
        with_sockets(cfg, &timber, &[EAST, WEST]),
        mooring_post(cfg, post[0], post[1], POST_Z),
        // cargo along the land side: bales, sacks, wine jars
        bale(cfg, 7.4, 5.2, 4.0).rotate(0.0, 0.0, 4.0).translate(-7.6, 9.2, z),
        bale(cfg, 6.0, 4.4, 3.4).rotate(0.0, 0.0, -9.0).translate(-7.4, 9.2, z + 3.85),
        sack(cfg, 0.6, 10.7, DECK, 4.0, 5.0, 3.0, 2.2),
        sack(cfg, 0.4, 7.9, DECK, -8.0, 5.0, 3.0, 2.2),
        sack(cfg, 0.5, 9.3, DECK + 1.8, 12.0, 4.8, 3.0, 2.1),
        jar(cfg, 6.6, 10.3, z, 1.7, 5.2, false),
        jar(cfg, 10.2, 10.4, z, 1.7, 5.2, false),
        jar(cfg, 8.4, 7.6, z, 1.6, 4.6, false),
        tapped_cask(cfg, 2.6, 6.4).translate(0.8, 1.2, z),
        sculpted(cfg, &drifter(cfg, v(4.9, -9.9, WATER))),
    ])
}

fn stair_module(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(1522);
    let block = union(&[
        crib_body([-END, END, -FRONT, END], [false, false, true, true]),
        long_faces(cfg, &mut rng),
        planks(cfg, -END, END, -FRONT, END, [true, false], &mut rng),
    ]);
    // the well of the stair, and the joints between the logs in its two cheeks
    let mut cuts = vec![bx(-SW, SW, -G, S_TOP, 1.0, 30.0)];
    for k in 1..5 {
        let z = DECK - 2.0 - k as f64 * LOG;
        cuts.push(bx(-SW - 0.3, SW + 0.3, -G, S_TOP, z - 0.17, z + 0.17));
    }
    // beside the well the filling is closed off by the last cross log
    let jambs = [-1.0, 1.0].map(|s: f64| {
        let (a, b) = (s * (SW - 0.1), s * (G / 3.0));
        bx(a.min(b), a.max(b), -FRONT + 0.05, -FRONT + 2.0, 1.0, DECK - 1.0)
    });
    let timber = diff(&union(&[vec![block], jambs.to_vec()].concat()), &cuts);
    let posts = [-1.0, 1.0].map(|s| [s * G / 3.0, POST_Y]);
    let gaps: Vec<Manifold> =
        [-8.2, -6.0].iter().map(|y| bx(-SW - 3.0, SW + 3.0, y - 0.17, y + 0.17, STAGE - 0.4, STAGE + 1.0)).collect();
    let stage = diff(&bx(-7.4, 7.4, STAGE_Y, -FRONT + 0.4, 0.5, STAGE), &gaps);
    let z = DECK - 0.1;
    // the otter stands on the third step
    let step = DECK - 3.0 * (DECK - STAGE) / 5.0;
    union(&[
        water(cfg, 1.0, 1.0, &posts.map(|[x, y]| [x, y, POST_R]), 1522),
        with_sockets(cfg, &timber, &[EAST, WEST]),
        // it goes a hair into the cheeks
        stair(cfg, [-SW - 0.35, SW + 0.35], S_TOP, TREAD, 4, STAGE),
        stage,
        mooring_post(cfg, posts[0][0], posts[0][1], POST_Z),
        mooring_post(cfg, posts[1][0], posts[1][1], POST_Z),
        coil(cfg, -8.8, 9.2, z, 3.0, 3),
        crate_box(cfg, 0.2, 9.4, z, 4.8, 7.0),
        crate_box(cfg, 0.4, 9.3, z + 4.0, 3.6, -10.0),
        barrel(cfg, 7.6, 9.6, z, 2.3, 5.2),
        sculpted(cfg, &waiter(cfg, v(-1.2, S_TOP - 2.0 * TREAD - 1.4, step))),
    ])
}

/// Outer corner: the wharf comes from the left and turns toward the land; the river is in front and on the right.
fn corner(cfg: &Cfg) -> Manifold {
    let mut rng = Rng::new(1523);
    // the logs of both faces cross at the corner, and their ends stand out
    let out = FRONT + 0.7;
    let post = FRONT - LOG / 2.0;
    let front = crib_face(cfg, -END, out, &[HEADS[0], HEADS[1], post], &mut rng).translate(0.0, -FRONT, 0.0);
    let side = crib_face(cfg, -out, END, &[-post, HEADS[1], HEADS[2]], &mut rng).rotate(0.0, 0.0, 90.0).translate(FRONT, 0.0, 0.0);
    let timber = union(&[
        crib_body([-END, FRONT, -FRONT, END], [false, true, true, false]),
        front,
        side,
        planks(cfg, -END, FRONT + 0.3, -FRONT, END, [true, false], &mut rng),
    ]);
    let post = [FRONT + 1.1, -FRONT - 1.1];
    let z = DECK - 0.1;
    union(&[
        water(cfg, 1.0, 1.0, &[[post[0], post[1], POST_R]], 1523),
        with_sockets(cfg, &timber, &[WEST, NORTH]),
        mooring_post(cfg, post[0], post[1], POST_Z),
        bollard(cfg, 2.6, -2.6, DECK, 1.5, 4.0),
        coil(cfg, -4.4, -1.8, z, 2.9, 3),
        crate_box(cfg, -9.2, 9.4, z, 5.0, -6.0),
        sack(cfg, -9.4, 9.4, DECK + 4.1, 25.0, 4.4, 2.8, 2.0),
        crate_box(cfg, 2.4, 9.0, z, 4.6, 9.0),
        jar(cfg, 2.6, 4.4, z, 1.6, 4.8, false),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let [depth, bar, r, reach] = JOINT;
    // the clip ends 0.2 mm under the deck
    let clip = |x: f64| dogbone_clip(cfg, x, MID, DECK - depth + 0.01, 0.0, depth, bar, r, reach);
    filled(vec![
        ("straight", straight(cfg).translate(-G, 0.0, 0.0)),
        ("stair", stair_module(cfg)),
        ("corner", corner(cfg).translate(G, 0.0, 0.0)),
        ("clip", clip(-G / 2.0)),
        ("clip_2", clip(G / 2.0)),
    ])
}

// ---------------------------------------------------------------- the otters

/// Tankard with a head of froth, its foot at `foot` in the frame k, its handle toward `side` (-1 or 1) in x.
fn tankard(cfg: &Cfg, k: &Local, foot: [f64; 3], side: f64) -> Vec<Op> {
    let [x, y, z] = foot;
    vec![
        add(k.disc([x, y, z], [x, y, z + 2.2], 1.0, 0.9, 0.1), 0.05),
        add(k.ell([x, y, z + 2.3], [0.95, 0.95, 0.5]), 0.05),
        add(k.sphere([x + 0.3 * side, y - 0.4, z + 2.6], 0.45), 0.08),
        add(Ring(k.p(x + 1.0 * side, y, z + 1.1), k.dir(0.0, 1.0, 0.0), 0.65, cfg.r_haft(0.42)), 0.05),
    ]
}

/// Face of an otter round the middle of its head, looking toward -Y: broad muzzle, nose, eyes and small ears.
fn face(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.3, 1.25, 1.1]), 0.25),
        add(k.ell([0.0, -1.05, -0.3], [0.85, 0.65, 0.55]), 0.15),
        add(k.ell([0.0, -1.65, 0.0], [0.42, 0.32, 0.32]), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.58 * s, -1.0, 0.4], cfg.pick(0.32, 0.5)), 0.03));
        o.push(add(k.sphere([1.1 * s, 0.25, 0.65], cfg.r_feature(0.42)), 0.08));
    }
    if !cfg.fdm {
        // the smile
        o.push(sub(k.vine(&[[-0.6, -1.5, -0.45], [0.0, -1.75, -0.62], [0.6, -1.5, -0.45]], &[0.13; 3]), 0.03));
    }
    o
}

/// The otter that drifts by on its back, feet first, and looks at its tankard. `c`: on the water, under its middle.
fn drifter(cfg: &Cfg, c: V3) -> Vec<Op> {
    let k = Local::new(c, M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.2], [3.7, 1.6, 1.25]), 0.0),
        // tail, along the current
        add(k.vine(&[[3.0, 0.0, 0.2], [4.9, 0.35, 0.15], [6.6, -0.2, 0.2]], &[0.95, 0.75, 0.5]), 0.3),
        add(k.cone([-2.6, 0.0, 0.5], [-3.9, 0.0, 1.3], 1.15, 1.05), 0.3),
    ];
    // the head, lifted from the water, looks toward +x over the belly
    let turn = crate::geom::rot(0.0, 0.0, 90.0);
    o.extend(face(cfg, &Local::new(k.p(-4.3, 0.0, 1.7), turn, 1.0)));
    o.extend(tankard(cfg, &k, [-0.2, 0.0, 1.2], 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[-2.4, 1.1 * s, 0.9], [-1.6, 1.45 * s, 1.7], [-0.6, 0.85 * s, 2.3]], &[0.6, 0.5, 0.5]), 0.1));
        // webbed hind feet, toes up
        o.push(add(k.cone([2.6, 0.9 * s, 0.5], [3.4, 1.0 * s, 1.3], 0.65, 0.5), 0.2));
        o.push(add(k.ell([3.6, 1.05 * s, 1.75], [0.45, 0.75, 0.8]), 0.1));
    }
    o
}

/// The otter that comes down the stair on its hind legs with the next tankard in both paws. `feet`: between them, on the step.
fn waiter(cfg: &Cfg, feet: V3) -> Vec<Op> {
    let k = Local::new(feet, M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.7], [1.6, 1.45, 1.8]), 0.0),
        add(k.cone([0.0, 0.0, 2.0], [0.0, -0.1, 4.6], 1.4, 1.05), 0.4),
        // the tail lies on the step
        add(k.vine(&[[0.4, 0.6, 0.8], [2.2, 0.5, 0.5], [4.4, -0.1, 0.4]], &[0.95, 0.75, 0.5]), 0.3),
    ];
    o.extend(face(cfg, &Local::new(k.p(0.0, -0.3, 6.0), M3::ID, 1.0)));
    o.extend(tankard(cfg, &k, [0.0, -2.2, 1.9], 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.85 * s, -0.8, 0.25], [0.7, 1.15, 0.45]), 0.12));
        o.push(add(k.vine(&[[0.95 * s, -0.1, 4.3], [1.6 * s, -0.9, 3.4], [0.8 * s, -1.9, 3.2]], &[0.6, 0.5, 0.5]), 0.12));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
            }
            let all: Vec<(&str, &Manifold)> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            assert!(crate::check::overlaps(&all).is_empty(), "fdm {fdm}");
        }
    }
}
