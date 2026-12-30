//! Treadwheel Crane (#1536), 2x2. A wharf on a log crib, as high as the Wharf Segments, carries a walking wheel 44 mm
//! across. The wheel is spoked toward the river and open toward the land: a 25 mm base goes in from behind and stands on
//! a flat footboard with 35 mm of headroom. The axle winds the rope on a drum before its bearing. In front of it stands
//! the mast, and on the mast's pin turns the jib, a separate piece with its hook and cargo net: it swings a quarter turn
//! to either side of the river. Both ends of the wharf take the clips of the Wharf Segments. Pieces: crane, jib.
//!
//! The cargo is a pig. It was weighed with the rest and has opinions about the height.
use crate::geom::v;
use crate::kits::coast::{egg, sack};
use crate::kits::river::*;
use crate::kits::swamp::{barrel, coil, crate_box, mooring_post};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, cyl, cyl_x, cyl_y, diff, hull, jar, rod, torus, union};
use crate::kits::village_join::dogbone_socket;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// End of the timber, which meets that of the next piece.
const X1: f64 = G - 0.15;
/// The front of the crib lies in line with a wharf in the front row of squares; the back ends on the edge of the plate.
const Y0: f64 = -G / 2.0 - FRONT;
const Y1: f64 = G - 0.2;
/// Treadwheel: outer and inner radius, height of the axle (the rim runs 0.6 mm in the deck), its two faces.
const R: f64 = 22.0;
const RI: f64 = 20.0;
const AXLE: f64 = DECK + R - 0.6;
const RIVER_FACE: [f64; 2] = [-6.0, -4.0];
const LAND_FACE: [f64; 2] = [20.8, 22.8];
/// Top of the footboard: a chord wide enough for a 25 mm base.
const FLOOR: f64 = AXLE - RI + 4.8;
/// Mast: its axis in y and the height of its head, on which the jib turns.
const MAST_Y: f64 = -15.5;
const HEAD: f64 = 50.0;
/// Where the hoisting rope hangs, in y.
const HANG: f64 = -22.0;

/// The walking wheel on its axle.
fn wheel(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(96);
    let ring = |[y0, y1]: [f64; 2]| {
        diff(&cyl_y(0.0, AXLE, R, y0, y1, seg), &[cyl_y(0.0, AXLE, RI, y0 - 1.0, y1 + 1.0, seg)])
    };
    let mut parts = vec![ring(RIVER_FACE), ring(LAND_FACE)];
    // tread boards between the two rims, with gaps to see the walker through
    let board = bx(-1.9, 1.9, RIVER_FACE[0] + 0.5, LAND_FACE[1] - 0.5, -(RI + 1.4), -RI);
    parts.extend((0..24).map(|k| board.rotate(0.0, 15.0 * k as f64, 0.0).translate(0.0, 0.0, AXLE)));
    // four arms through the hub make eight spokes, only on the river side
    let arm = bx(-RI - 0.5, RI + 0.5, RIVER_FACE[0] + 0.1, RIVER_FACE[1] - 0.1, -1.1, 1.1);
    parts.extend((0..4).map(|k| arm.rotate(0.0, 45.0 * k as f64 + 11.0, 0.0).translate(0.0, 0.0, AXLE)));
    // pegs that lock the rim joints
    for k in 0..16 {
        let a = std::f64::consts::TAU * (k as f64 + 0.5) / 16.0;
        let (x, z) = ((R - 1.0) * a.cos(), AXLE + (R - 1.0) * a.sin());
        parts.push(cyl_y(x, z, cfg.pick(0.5, 0.65), RIVER_FACE[0] - 0.45, RIVER_FACE[0] + 0.1, 12));
        parts.push(cyl_y(x, z, cfg.pick(0.5, 0.65), LAND_FACE[1] - 0.1, LAND_FACE[1] + 0.45, 12));
    }
    parts.push(cyl_y(0.0, AXLE, 3.6, -7.4, RIVER_FACE[1], cfg.seg(32)));
    // the flat board the walker stands on
    let footboard = bx(-13.2, 13.2, RIVER_FACE[1] - 0.2, LAND_FACE[1], AXLE - R, FLOOR);
    parts.push(&footboard ^ &cyl_y(0.0, AXLE, RI + 1.0, -G, G, seg));
    union(&parts)
}

/// Axle, its bearing on two raking legs, and the drum with turns of rope.
fn bearing(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let mut parts = vec![
        cyl_y(0.0, AXLE, 2.0, -13.0, -5.0, seg),
        // cap on the end of the axle
        cyl_y(0.0, AXLE, 2.6, -13.2, -12.4, seg),
        cyl_y(0.0, AXLE, 3.2, -12.5, -9.2, seg),
        cyl_y(0.0, AXLE, 4.2, -9.8, -9.2, seg),
        bx(-3.2, 3.2, -9.4, -7.2, AXLE - 3.6, AXLE + 3.6),
    ];
    let r = cfg.pick(0.5, 0.6);
    parts.extend([-11.8, -10.7].map(|y| torus(3.2, r, 12, seg).rotate(90.0, 0.0, 0.0).translate(0.0, y, AXLE)));
    for s in [-1.0, 1.0] {
        parts.push(hull(&[
            bx(12.0 * s - 1.5, 12.0 * s + 1.5, -9.4, -7.2, DECK - 0.2, DECK + 0.8),
            bx(1.8 * s - 1.4, 1.8 * s + 1.4, -9.4, -7.2, AXLE - 2.5, AXLE),
        ]));
    }
    // tie between the legs, under the drum
    parts.push(bx(-7.5, 7.5, -9.2, -7.4, DECK + 8.0, DECK + 10.0));
    union(&parts)
}

/// Mast with its braces, the sheave that takes the rope off the drum, and the pin of the jib.
fn mast(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let (back, front) = (MAST_Y + 1.9, MAST_Y - 1.9);
    let mut parts = vec![
        bx(-1.9, 1.9, front, back, DECK - 0.5, HEAD),
        // collar under the head
        bx(-2.7, 2.7, MAST_Y - 2.7, MAST_Y + 2.7, HEAD - 2.4, HEAD),
        cyl(0.0, MAST_Y, HEAD - 0.1, 1.7, 4.6, seg),
        // sheave on the back of the mast
        cyl_x(back + 0.4, 46.0, 1.7, -0.9, 0.9, seg),
        rod(v(-2.9, -11.2, AXLE + 1.4), v(0.0, back + 1.2, 46.8), cfg.pick(0.55, 0.65), 12),
    ];
    // short braces, low enough for the net to swing over them
    for s in [-1.0, 1.0] {
        parts.push(hull(&[
            bx(6.0 * s - 1.0, 6.0 * s + 1.0, MAST_Y - 1.1, MAST_Y + 1.1, DECK - 0.2, DECK + 0.6),
            bx(1.4 * s - 1.0, 1.4 * s + 1.0, MAST_Y - 1.1, MAST_Y + 1.1, DECK + 5.0, DECK + 6.6),
        ]));
    }
    union(&parts)
}

/// Bundle in a net at `c`, and the pig that makes up most of it: its head looks out toward +x, its legs hang through.
fn pig_in_net(cfg: &Cfg, c: [f64; 3]) -> Manifold {
    let [x, y, z] = c;
    let e = |d: [f64; 3], r: [f64; 3]| egg(cfg, v(x + d[0], y + d[1], z + d[2]), v(r[0], r[1], r[2]));
    let mut parts = vec![
        e([0.0, 0.0, 0.0], [4.0, 2.4, 3.4]),
        // head, snout, ears
        e([3.4, 0.0, 0.9], [2.2, 1.8, 1.8]),
        e([5.1, 0.0, 0.6], [0.9, 1.0, 0.8]),
    ];
    for s in [-1.0, 1.0] {
        parts.push(hull(&[e([3.0, 1.0 * s, 2.0], [0.7, 0.6, 0.6]), e([3.7, 1.6 * s, 3.5], [0.45, 0.45, 0.45])]));
        parts.push(e([4.9, 0.85 * s, 1.75], [0.45, 0.45, 0.45]));
        // legs
        for dx in [-2.0, 1.8] {
            let r = cfg.pick(0.8, 0.9);
            parts.push(rod(v(x + dx, y + 0.9 * s, z - 2.0), v(x + dx + 0.4, y + 1.2 * s, z - 5.0), r, 12));
        }
    }
    // curly tail
    let t = cfg.pick(0.45, 0.6);
    parts.push(torus(1.0, t, 10, 20).rotate(90.0, 0.0, 0.0).translate(x - 4.6, y, z + 0.6));
    // the meshes of the net
    let r = cfg.pick(0.45, 0.55);
    let loop_ = || torus(1.0, r / 3.4, 8, cfg.seg(48));
    // level rings, then upright ones
    for (dz, k) in [(-1.7, 0.87), (0.6, 0.99)] {
        parts.push(loop_().scale(4.0 * k, 2.4 * k + 0.1, 3.4).translate(x, y, z + dz));
    }
    for ang in [0.0, 55.0, 125.0] {
        parts.push(loop_().rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, ang).scale(4.0, 2.5, 3.5).translate(x, y, z));
    }
    union(&parts)
}

/// The jib: a head that turns on the pin of the mast, the boom and its strut, the rope, the hook and the load.
fn jib(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let r = cfg.pick(0.55, 0.65);
    let socket = cyl(0.0, MAST_Y, HEAD - 1.0, cfg.pick(1.95, 2.05), 5.9, seg);
    let head = bx(-2.7, 2.7, MAST_Y - 2.7, MAST_Y + 2.7, HEAD, HEAD + 7.0);
    let boom = hull(&[
        bx(-1.5, 1.5, MAST_Y - 1.0, MAST_Y + 2.0, HEAD + 4.0, HEAD + 7.0),
        bx(-1.5, 1.5, HANG + 0.8, HANG + 2.6, 65.0, 67.8),
    ]);
    let strut = rod(v(0.0, MAST_Y - 2.7, HEAD + 1.2), v(0.0, (MAST_Y + HANG) / 2.0 + 0.6, 60.5), 0.9, 16);
    let sheave = HANG + 1.7;
    let hook = HEAD - 14.5;
    let mut parts = vec![
        head,
        boom,
        strut,
        cyl_x(sheave, 67.2, 2.0, -0.9, 0.9, seg),
        cyl_x(sheave, 67.2, 0.8, -1.8, 1.8, 16),
        // from the cleat on the head up the back of the boom, over the sheave and down
        bx(-0.8, 0.8, MAST_Y + 0.6, MAST_Y + 2.2, HEAD + 6.8, HEAD + 8.4),
        rod(v(0.0, MAST_Y + 1.4, HEAD + 7.8), v(0.0, sheave, 69.2), r, 12),
        rod(v(0.0, sheave, 69.2), v(0.0, HANG, 67.2), r, 12),
        rod(v(0.0, HANG, 67.4), v(0.0, HANG, hook + 1.0), r, 12),
        // hook
        torus(1.4, cfg.pick(0.55, 0.65), 12, seg).rotate(90.0, 0.0, 0.0).translate(0.0, HANG, hook),
    ];
    let load = hook - 8.0;
    for s in [-1.0, 1.0] {
        parts.push(rod(v(0.0, HANG, hook - 1.3), v(2.8 * s, HANG, load + 2.0), r, 12));
    }
    parts.push(pig_in_net(cfg, [0.0, HANG, load]));
    // the socket is cut last, through the head and the heel of the boom
    diff(&union(&parts), &[socket])
}

/// The wharf: water, crib, planks and the sockets for the clips of the Wharf Segments.
fn wharf(cfg: &Cfg, posts: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    let piles: Vec<[f64; 3]> = posts.iter().map(|&[x, y]| [x, y, 1.5]).collect();
    let heads = [-0.8 * G, -0.4 * G, 0.0, 0.4 * G, 0.8 * G];
    // the face toward the land ends on the edge of the plate
    let land = crib_face(cfg, -X1, X1, &heads, rng).rotate(0.0, 0.0, 180.0).translate(0.0, Y1, 0.0);
    let timber = union(&[
        crib_body([-X1, X1, Y0, Y1], [false, false, true, true]),
        crib_face(cfg, -X1, X1, &heads, rng).translate(0.0, Y0, 0.0),
        &land ^ &bx(-G, G, -G, Y1, 0.0, DECK),
        planks(cfg, -X1, X1, Y0, Y1, [true, false], rng),
    ]);
    let [depth, bar, r, reach] = JOINT;
    let at = -G / 2.0 + MID;
    let sockets = [[G, at, 0.0], [-G, at, 180.0]].map(|e| dogbone_socket(cfg, e, DECK, depth, bar, r, reach));
    union(&[water(cfg, 2.0, 2.0, &piles, 1536), diff(&timber, &sockets)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1536);
    let posts = [[-17.0, Y0 - 1.2], [17.0, Y0 - 1.2]];
    let z = DECK - 0.1;
    let mut parts = vec![
        wharf(cfg, &posts, &mut rng),
        wheel(cfg),
        bearing(cfg),
        mast(cfg),
        // the step up to the footboard
        bx(-6.0, 6.0, LAND_FACE[1] - 0.3, Y1, z, DECK + 3.0),
        // cargo waiting before the wheel
        bale(cfg, 7.4, 5.2, 4.0).rotate(0.0, 0.0, 6.0).translate(-16.5, -13.0, z),
        bale(cfg, 6.0, 4.4, 3.4).rotate(0.0, 0.0, -8.0).translate(-16.3, -13.0, z + 3.85),
        sack(cfg, -10.6, -13.4, DECK, 70.0, 5.0, 3.2, 2.4),
        barrel(cfg, 17.8, -13.2, z, 2.4, 5.6),
        crate_box(cfg, 11.6, -13.4, z, 4.6, 12.0),
        coil(cfg, 5.0, -11.4, z, 2.2, 3),
        // and under the flanks of the wheel
        sack(cfg, -21.6, 3.0, DECK, 96.0, 5.0, 3.2, 2.4),
        sack(cfg, -21.5, 8.0, DECK, 84.0, 5.0, 3.2, 2.4),
        jar(cfg, -21.8, 15.0, z, 1.7, 5.2, false),
        jar(cfg, -21.6, 19.4, z, 1.6, 4.6, false),
        crate_box(cfg, 21.6, 5.0, z, 4.4, -6.0),
        jar(cfg, 21.8, 13.0, z, 1.7, 5.2, false),
        jar(cfg, 21.6, 17.6, z, 1.6, 4.6, false),
        // the sign on the mast
        trade_sign(cfg, 9.0, 6.6, Emblem::Bale).translate(0.0, MAST_Y - 1.8, DECK + 0.4),
    ];
    parts.extend(posts.iter().map(|&[x, y]| mooring_post(cfg, x, y, DECK + 5.5)));
    filled(vec![("crane", union(&parts)), ("jib", jib(cfg))])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
