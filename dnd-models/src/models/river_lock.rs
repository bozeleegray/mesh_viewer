//! River Lock (#1528), 3x2. A stone lock takes boats past the rapids: the upper reach lies on the left, 8 mm above the river,
//! and two pairs of mitred gates point against it. At the edge of the plate it runs over a weir and down three falls to the common
//! level, where the next piece goes on. The lower pair is shut as well and the chamber is emptied, so that a rowing
//! boat lies on the lower level between them. Balance beams with paddle gear cross the walls. The lock-keeper's walk behind the
//! chamber is paved, 22 mm wide and as high as the wharf; both of its ends take the clips of the wharf. In front of the lock the
//! river runs round the rocks at the common level. A duck waits with three ducklings for the lower gates to open. One piece: lock.
use crate::geom::v;
use crate::kits::coast::{egg, rowing_boat};
use crate::kits::river::*;
use crate::kits::swamp::{bollard, coil, frog};
use crate::kits::underdark::filled;
use crate::kits::village::{G, arange, bx, cyl, diff, hull, prism, prism_on, rod, rope, union};
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_masonry::ashlar_texture;
use crate::kits::village_props::ladder;
use crate::kits::village_walls::floor_flags;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// End of the masonry, which meets that of the next piece.
const X1: f64 = 1.5 * G - 0.15;
/// Outer wall, chamber and walk, from the river (front) to the land (back).
const FRONT_Y: f64 = -17.5;
const Y0: f64 = -9.0;
const Y1: f64 = 2.6;
const BACK: f64 = 24.9;
const MIDDLE: f64 = (Y0 + Y1) / 2.0;
/// The upper reach stands this much higher.
const STEP: f64 = 8.0;
/// Heel posts of the upper and the lower gates, and how far each pair points upstream.
const UPPER: f64 = -21.0;
const LOWER: f64 = 17.0;
const MITRE: f64 = 2.2;
/// Crest of the weir at the left end of the upper reach, and how far apart its three falls are.
const CREST: f64 = -X1 + 6.4;
const TREAD: f64 = 1.9;
/// Coping: height of the course and how far it stands out.
const COPE: f64 = 3.0;
const OUT: f64 = 0.6;

/// Masonry of a wall face at y, seen from `side` (-1: from the front, 1: from behind), up to the coping.
fn facing(cfg: &Cfg, y: f64, side: f64, rng: &mut Rng) -> Manifold {
    let face = ashlar_texture(cfg, 2.0 * X1, 1.6, DECK - COPE - 0.6, rng, 0, false, true, None, [6.0, 8.5]);
    // no block reaches past the ends of the piece
    let face = &face ^ &bx(-X1, X1, -2.0, 2.0, 0.0, DECK);
    face.rotate(0.0, 0.0, if side < 0.0 { 0.0 } else { 180.0 }).translate(0.0, y, 0.0)
}

/// Coping along a wall edge at y that faces `side`, on a 45-degree weathering.
fn coping(y: f64, side: f64) -> Manifold {
    let (back, front, z) = (y - side * 0.3, y + side * OUT, DECK - COPE);
    prism(&[[back, z - 0.9], [front, z], [front, DECK], [back, DECK]], -X1, X1)
}

/// The joints of that coping: across it, down its face, and along its back edge.
fn coping_joints(cfg: &Cfg, y: f64, side: f64) -> Vec<Manifold> {
    let g = cfg.pick(0.17, 0.22);
    let slab = |a: f64, b: f64, x: [f64; 2], z: [f64; 2]| bx(x[0], x[1], a.min(b), a.max(b), z[0], z[1]);
    let back = y - side * 3.0;
    let mut out = vec![slab(back - g, back + g, [-X1 - 1.0, X1 + 1.0], [DECK - 0.35, DECK + 1.0])];
    for x in arange(-X1 + 6.3, X1 - 2.0, 6.32) {
        out.push(slab(back, y + side * 1.6, [x - g, x + g], [DECK - 0.35, DECK + 1.0]));
        out.push(slab(y + side * (OUT - 0.35), y + side * 1.6, [x - g, x + g], [DECK - COPE, DECK + 1.0]));
    }
    out
}

/// The two walls with their facing, coping and paving, and the sockets for the clips of the wharf.
fn masonry(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let edges = [(FRONT_Y, -1.0), (Y0, 1.0), (Y1, -1.0)];
    let mut parts = vec![bx(-X1, X1, FRONT_Y, Y0, 0.5, DECK), bx(-X1, X1, Y1, BACK, 0.5, DECK)];
    for (y, side) in edges {
        parts.push(facing(cfg, y, side, rng));
        parts.push(coping(y, side));
    }
    parts.push(facing(cfg, BACK, 1.0, rng));
    let mut cuts: Vec<Manifold> = edges.iter().flat_map(|&(y, side)| coping_joints(cfg, y, side)).collect();
    // flags of the walk, behind its coping
    let paved = [Y1 + 3.0, BACK];
    cuts.push(floor_flags(2.0 * X1, paved[1] - paved[0], DECK, rng, 0.0, 6.2).translate(0.0, (paved[0] + paved[1]) / 2.0, 0.0));
    // the wharf goes on in the row of squares behind
    let [depth, bar, r, reach] = JOINT;
    let at = G / 2.0 + MID;
    cuts.extend([[1.5 * G, at, 0.0], [-1.5 * G, at, 180.0]].map(|e| dogbone_socket(cfg, e, DECK, depth, bar, r, reach)));
    diff(&union(&parts), &cuts)
}

/// Upper reach: solid to the bed of the river, from the weir to the line of the upper gates.
fn upper_reach(cfg: &Cfg) -> Manifold {
    let (x0, x1, half) = (CREST, UPPER + 0.5, (Y1 - Y0) / 2.0 + 0.3);
    let size = |l: f64| (l + 0.4) / G;
    let surface = water(cfg, size(x1 - x0), size(2.0 * half), &[], 1529).translate((x0 + x1) / 2.0, MIDDLE, STEP);
    let plan = [[x0, Y0 - 0.3], [UPPER, Y0 - 0.3], [UPPER - MITRE, MIDDLE], [UPPER, Y1 + 0.3], [x0, Y1 + 0.3]];
    let plan = |z0: f64, z1: f64| prism_on(&plan, z0, z1, crate::geom::M3::ID, v(0.0, 0.0, 0.0));
    union(&[&surface ^ &plan(0.0, 30.0), plan(0.5, STEP + 0.6)])
}

/// The weir: the water of the upper reach falls from `CREST` over two steps to the river. All of it stays 1 mm from the edge.
fn weir(cfg: &Cfg) -> Manifold {
    let rng = &mut Rng::new(1530);
    let (y0, y1) = (Y0 - 0.3, Y1 + 0.3);
    let top = |k: usize| WATER + STEP * (3 - k) as f64 / 3.0;
    let face = |k: usize| CREST - k as f64 * TREAD;
    let r = cfg.pick(0.4, 0.55);
    let mut parts: Vec<Manifold> = (0..3).map(|k| bx(face(k), CREST + 0.4, y0, y1, 0.5, top(k))).collect();
    for k in 0..3 {
        for y in arange(Y0 + 0.7, Y1 - 0.3, 1.25) {
            // a strand over the edge, and the foam where it lands
            let y = y + rng.uniform(-0.25, 0.25);
            let (x, z) = (face(k), top(k));
            parts.push(rope(&[v(x + 0.35, y, z - 0.1), v(x - 0.1, y, z - 0.5), v(x - 0.2, y, top(k + 1))], r));
            parts.push(egg(cfg, v(x - 0.45, y, top(k + 1)), v(0.7, 0.75, rng.uniform(0.5, 0.8))));
        }
    }
    union(&parts)
}

/// Leaf of a gate in the frame of its heel post: the leaf runs along +X for `l`, its downstream side toward `down` in y; the
/// balance beam goes `tail` mm the other way, on the wall.
fn leaf(cfg: &Cfg, l: f64, tail: f64, down: f64) -> Manifold {
    let t = 0.9;
    let side = |x0: f64, x1: f64, out: f64, z0: f64, z1: f64| {
        let y = down * (t + out);
        bx(x0, x1, y.min(0.0), y.max(0.0), z0, z1)
    };
    // boards between the posts
    let seams: Vec<Manifold> = arange(1.9, l - 0.6, 1.5)
        .into_iter()
        .map(|x| {
            let (a, b) = (down * (t - 0.25), down * (t + 0.6));
            bx(x - 0.16, x + 0.16, a.min(b), a.max(b), 1.0, DECK - 1.0)
        })
        .collect();
    let mut parts = vec![diff(&bx(0.0, l, -t, t, 0.5, DECK), &seams), cyl(0.0, 0.0, 0.5, 1.35, DECK - 0.5, cfg.seg(24))];
    // rails, mitre post and brace
    let up = cfg.pick(0.45, 0.6);
    parts.extend([3.4, 8.0, 13.8].map(|z| side(0.0, l, up, z, z + 1.5)));
    parts.push(side(l - 1.3, l, up, 0.5, DECK));
    let y = down * (t + up);
    let foot = |x: f64, z: f64| bx(x - 0.6, x + 0.6, y.min(0.0), y.max(0.0), z, z + 0.3);
    parts.push(hull(&[foot(1.4, 8.6), foot(l - 1.4, 14.2)]));
    // balance beam, thicker toward its end; it lies on the wall
    parts.push(hull(&[
        bx(l - 0.6, l, -0.8, 0.8, DECK - 0.1, DECK + 1.6),
        bx(-1.5, 1.5, -1.0, 1.0, DECK - 0.1, DECK + 2.2),
        bx(-tail, 0.6 - tail, -1.5, 1.5, DECK - 0.1, DECK + 2.8),
    ]));
    for x in [-1.2, 1.2] {
        parts.push(bx(x - 0.5, x + 0.5, -1.4, 1.4, DECK - 0.1, DECK + 2.6));
    }
    // paddle gear: a rack in its post, and the key on its spindle
    let x = 0.6 * l;
    parts.push(bx(x - 0.8, x + 0.8, -0.8, 0.8, DECK + 1.0, DECK + 5.4));
    parts.push(bx(x - 0.55, x + 0.55, -0.55, 0.55, DECK + 5.2, DECK + 7.0));
    let r = cfg.pick(0.5, 0.6);
    parts.push(rod(v(x, 0.0, DECK + 4.2), v(x, down * 2.0, DECK + 4.2), r, 16));
    parts.push(bx(x - 0.5, x + 0.5, (down * 1.4).min(down * 2.4), (down * 1.4).max(down * 2.4), DECK + 2.6, DECK + 4.7));
    union(&parts)
}

/// Pair of gates with their heel posts at x.
fn gates(cfg: &Cfg, x: f64) -> Manifold {
    let half = (Y1 - Y0) / 2.0;
    let l = half.hypot(MITRE) + 0.2;
    let turn = half.atan2(-MITRE).to_degrees();
    union(&[
        // from the outer wall toward the middle, and from the walk
        leaf(cfg, l, 7.6, -1.0).rotate(0.0, 0.0, turn).translate(x, Y0, 0.0),
        leaf(cfg, l, 11.0, 1.0).rotate(0.0, 0.0, -turn).translate(x, Y1, 0.0),
    ])
}

/// Duck on the water at (x, y), its bill toward `ang`, `s` times 5 mm long.
fn duck(cfg: &Cfg, x: f64, y: f64, ang: f64, s: f64) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(c[0], c[1], c[2]), v(r[0], r[1], r[2]));
    let tip = cfg.pick(0.35, 0.55) / s;
    let mut parts = vec![
        e([0.0, 0.0, 0.5], [2.0, 1.25, 1.1]),
        hull(&[e([-1.4, 0.0, 0.9], [0.7, 0.7, 0.5]), e([-2.4, 0.0, 1.6], [tip, tip, tip])]),
        hull(&[e([1.2, 0.0, 1.0], [0.7, 0.65, 0.7]), e([1.6, 0.0, 2.3], [0.85, 0.8, 0.8])]),
        hull(&[e([2.0, 0.0, 2.15], [0.5, 0.5, 0.4]), e([2.9, 0.0, 1.95], [tip, 0.45_f64.max(tip), tip])]),
    ];
    parts.extend([-1.0, 1.0].map(|q| e([-0.4, 0.95 * q, 1.0], [1.4, 0.5, 0.6])));
    union(&parts).scale(s, s, s).rotate(0.0, 0.0, ang).translate(x, y, WATER)
}

/// Board with marks every 2 mm on the wall of the walk, which shows the level.
fn gauge(cfg: &Cfg, x: f64) -> Manifold {
    let (y, g) = (Y1 - 0.9, cfg.pick(0.18, 0.25));
    let marks: Vec<Manifold> = (2..7).map(|k| bx(x - 2.0, x + if k % 2 == 0 { 0.9 } else { 0.2 }, y - 1.0, y + 0.35, 2.0 * k as f64 - g, 2.0 * k as f64 + g)).collect();
    diff(&bx(x - 1.2, x + 1.2, y, Y1 + 0.2, 1.0, DECK - 1.0), &marks)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1528);
    let rng = &mut rng;
    // rocks of the rapids: middle and half width
    let rocks = [[-31.0, -21.4, 1.9], [-19.5, -22.8, 1.5], [-8.0, -21.0, 2.1], [6.0, -22.4, 1.6], [19.5, -21.2, 2.0], [31.5, -22.8, 1.4]];
    let (bx_, by) = (-4.0, MIDDLE);
    let mut parts = vec![
        water(cfg, 3.0, 2.0, &rocks, 1528),
        masonry(cfg, rng),
        upper_reach(cfg),
        weir(cfg),
        gates(cfg, UPPER),
        gates(cfg, LOWER),
        // the boat in the chamber, and its line over the coping to a bollard
        rowing_boat(cfg, 24.0, 8.0, 4.0, true).translate(bx_, by, WATER - 0.9),
        rope(
            &[v(-8.0, by + 3.4, WATER + 2.6), v(-8.0, Y1 - 1.0, WATER + 3.4), v(-8.0, Y1 - 1.0, DECK + 0.3), v(-8.0, Y1 + 3.4, DECK + 1.6)],
            cfg.r_haft(0.5),
        ),
        bollard(cfg, -8.0, Y1 + 4.4, DECK, 1.4, 3.6),
        ladder(cfg, [6.0, Y1 - 0.75, 1.6], [6.0, Y1 - 0.75, DECK - 0.2], 3.6, 4, 0.6, 0.55, 0.3),
        gauge(cfg, LOWER + 5.0),
        gauge(cfg, UPPER - 7.0),
        bollard(cfg, 30.0, Y1 + 4.4, DECK, 1.4, 3.6),
        bollard(cfg, -8.0, (FRONT_Y + Y0) / 2.0, DECK, 1.4, 3.6),
        coil(cfg, 1.0, (FRONT_Y + Y0) / 2.0, DECK - 0.1, 2.2, 3),
        frog(cfg, 31.5, (FRONT_Y + Y0) / 2.0, DECK - 0.05, 190.0, 0.9),
        // the sign of the lock, at the back edge of the walk
        standing_sign(cfg, 14.0, 7.6, 9.0, Emblem::Boat).translate(-1.0, BACK - 1.9, DECK),
        // who waits below
        duck(cfg, 25.0, MIDDLE - 0.6, 180.0, 1.0),
    ];
    for (x, y, a) in [(29.2, 0.8, 190.0), (31.8, -1.2, 172.0), (34.4, 0.6, 200.0)] {
        parts.push(duck(cfg, x, MIDDLE + y, a, 0.62));
    }
    for [x, y, r] in rocks {
        parts.push(egg(cfg, v(x, y, WATER), v(r + 0.5, r, 0.9 * r)));
        parts.push(egg(cfg, v(x + r + 0.4, y + 0.3, WATER - 0.1), v(0.7 * r, 0.6 * r, 0.55 * r)));
    }
    filled(vec![("lock", union(&parts))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// The upper reach and its weir are one body and leave the edge of the plate to the river; the weir ends under the reach.
    #[test]
    fn upper_level_ends_before_the_edge() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (reach, weir) = (upper_reach(cfg), weir(cfg));
            assert!(bounds(&weir)[0] > -X1 + 1.0 && bounds(&reach)[0] > CREST - 0.1, "fdm {fdm}");
            assert!(bounds(&weir)[5] < WATER + STEP + 1.0, "fdm {fdm}");
            let bodies = (&reach + &weir).decompose().iter().filter(|b| b.volume() > 0.01).count();
            assert_eq!(bodies, 1, "fdm {fdm}");
        }
    }

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
