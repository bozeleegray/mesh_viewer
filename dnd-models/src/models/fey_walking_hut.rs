//! Hut on Bird Legs (#1589), 2x2: a crooked log hut that walks on two giant bird legs, after the tale of Baba Yaga. One foot is set
//! forward, the claws dig into the moss; feathers grow out of the belly behind. A ladder hangs from the doorstep. The fence round
//! the yard is of bones with burning skulls on it, and one post is still without. Under the lift-off roof of leaves are the stove,
//! on which the cat sleeps, the mortar and the broom she flies with. Pieces: hut, roof.
use crate::geom::{rot, v, V3};
use crate::kits::fey::{door_leaf, meadow, round_arch, GROUND};
use crate::kits::fey_garden::{bird_leg, bone, leaf_roof, skull_lamp};
use crate::kits::folk::{sleeping_cat, Local};
use crate::kits::jungle::leaf;
use crate::kits::underdark::{ball, filled, lathe, rock, urn};
use crate::kits::village::{bx, chain, cone, cyl, cyl_y, diff, hull, on_face, rod, union, T};
use crate::kits::village_masonry::log_walls;
use crate::kits::village_props::{crow, skull};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the width of a plate.
const LIM: f64 = 25.2;
/// Floor of the hut.
const FZ: f64 = 30.0;
/// The hut in its own frame, before it leans: width, depth, height of the walls.
const SIZE: [f64; 3] = [29.0, 26.0, 34.0];
/// Foot of its axis, and how far it leans toward +X per mm of height.
const FOOT: [f64; 2] = [-1.0, 1.0];
const LEAN: f64 = 0.06;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [12.0, 30.5];
/// Depth of the seat of the roof.
const SEAT: f64 = 3.2;
/// Radius of a shin.
const SHIN: f64 = 1.7;

/// From the frame of the hut (floor at z = 0) to the plate. Level planes stay level.
fn lean(m: &Manifold) -> Manifold {
    m.transform(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, LEAN, 0.0, 1.0, FOOT[0], FOOT[1], FZ])
}

/// Middle of the top of the walls.
fn top() -> [f64; 3] {
    [FOOT[0] + LEAN * SIZE[2], FOOT[1], FZ + SIZE[2]]
}

/// Half the room.
fn room() -> [f64; 2] {
    [SIZE[0] / 2.0 - T, SIZE[1] / 2.0 - T]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1589);
    let ankle = GROUND + 1.3 * SHIN;
    let mut parts = vec![
        meadow(cfg, 2.0, 2.0, &mut rng, &keep(), &[], 3),
        bird_leg(cfg, v(-7.0, -1.5, 24.0), v(-9.6, 2.6, 14.0), v(-10.5, -6.0, ankle), -4.0, SHIN),
        bird_leg(cfg, v(7.0, 3.0, 24.0), v(9.6, 12.4, 14.4), v(10.5, 6.0, ankle), 6.0, SHIN),
        body(cfg),
        ladder(cfg),
    ];
    parts.extend(fence(cfg));
    let [x, y, z] = top();
    let [a, b] = room();
    let hut = diff(&union(&parts), &[bx(x - a, x + a, y - b, y + b, z - SEAT, z + 1.0)]);
    let hut = &hut ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 120.0);
    filled(vec![("hut", hut), ("roof", roof(cfg))])
}

/// Places in the yard that stay clear: under the feet, along the fence, at the ladder.
fn keep() -> Vec<[f64; 3]> {
    let mut out = vec![[-10.5, -9.0, 10.0], [10.5, 4.0, 10.0], [0.0, -21.8, 5.6]];
    out.extend(posts().iter().map(|&[x, y, _]| [x, y, 2.2]));
    out
}

/// Belly and floor, the crooked hut with its furniture, the feathers behind.
fn body(cfg: &Cfg) -> Manifold {
    let [w, d, h] = SIZE;
    let mut shell = vec![log_walls(cfg, w, d, h, 1.5, 3.0, 1.6), round_arch(cfg, DOOR[0] + 3.4, DOOR[1] + 1.8, 0.0, -d / 2.0 - 1.9, -d / 2.0 + 1.0)];
    let mut cuts = vec![round_arch(cfg, DOOR[0], DOOR[1], 0.0, -d / 2.0 - 5.0, -d / 2.0 + 5.0)];
    let mut bars = Vec::new();
    for (face, u, z, r) in [("right", -3.4, 17.0, 3.3), ("left", 2.6, 24.6, 2.5), ("back", 6.4, 21.0, 2.3)] {
        let [frame, pane, cross] = window(cfg, u, z, r).map(|m| on_face(&m, face, w, d));
        shell.push(frame);
        cuts.push(pane);
        bars.push(cross);
    }
    let hut = union(&[vec![diff(&union(&shell), &cuts)], bars, furniture(cfg)].concat());
    let mut out = vec![belly(), lean(&hut)];
    out.extend(feathers(cfg));
    union(&out)
}

/// Tail feathers: they lie on the sloping back of the belly and reach past the edge of the floor.
fn feathers(cfg: &Cfg) -> Vec<Manifold> {
    // from the foot of the slope at y = 9.5, z = 20 to its top at y = 16.4, z = FZ - 2
    let up = v(0.0, 6.9, FZ - 22.0).unit();
    let n = v(0.0, up[2], -up[1]);
    let feather = |k: i32| {
        let q = f64::from(k);
        let p = v(2.8 * q, 9.5, 20.0) + up * (6.6 - 0.3 * q * q) + n * 0.35;
        leaf(cfg, p, n, up + v(0.22 * q, 0.0, 0.0), 11.5 - q.abs(), 4.4)
    };
    (-2..=2).map(feather).collect()
}

/// The belly, which widens at 45 degrees, with the floor on it.
fn belly() -> Manifold {
    union(&[
        hull(&[bx(-9.0, 9.0, -7.0, 9.5, 20.0, 20.1), bx(-16.8, 16.8, -15.2, 16.4, FZ - 2.0, FZ - 1.9)]),
        bx(-16.8, 16.8, -15.9, 16.4, FZ - 2.0, FZ),
    ])
}

/// Round window in the frame of a face: [frame, cutter, cross of the glazing bars].
fn window(cfg: &Cfg, u: f64, z: f64, r: f64) -> [Manifold; 3] {
    let b = cfg.pick(0.5, 0.65);
    let disc = |r: f64, y0: f64, y1: f64| cyl_y(u, z, r, y0, y1, cfg.seg(40));
    let cross = union(&[bx(u - b, u + b, 0.2, 1.7, z - r - 1.0, z + r + 1.0), bx(u - r - 1.0, u + r + 1.0, 0.2, 1.7, z - b, z + b)]);
    [disc(r + 1.4, -1.7, 1.0), disc(r, -4.0, 5.0), &cross ^ &disc(r + 0.7, -1.0, 3.0)]
}

/// Stove with the cat, mortar and pestle, broom, a shelf, the open leaf of the door. All stands in the frame of the hut.
fn furniture(cfg: &Cfg) -> Vec<Manifold> {
    let [a, b] = room();
    let sx = 8.0;
    let stove = diff(
        &union(&[bx(3.8, a + 0.2, 2.6, b + 0.2, -0.2, 10.6), bx(3.2, a + 0.2, 2.0, b + 0.2, 10.0, 11.4), bx(3.2, a + 0.2, 0.6, 3.0, -0.2, 1.4)]),
        &[round_arch(cfg, 4.2, 4.6, 2.0, 0.0, 6.4).translate(sx, 0.0, 0.0), bx(sx - 1.6, sx + 1.6, 1.0, 4.4, 7.7, 9.0)],
    );
    let cat = Local(v(7.4, 6.0, 11.3), rot(0.0, 0.0, 6.0), 0.95);
    let (mx, my) = (-7.4, 5.0);
    let bowl = [[0.0, -0.2], [2.3, -0.2], [2.4, 0.6], [1.6, 1.7], [3.1, 4.6], [3.4, 6.4], [2.6, 6.4], [2.2, 4.0], [0.0, 3.6]];
    let shelf = hull(&[bx(-a - 0.2, -a + 0.2, -0.2, b + 0.2, 13.4, 13.5), bx(-a - 0.2, -a + 2.6, -0.2, b + 0.2, 15.8, 16.8)]);
    let t = cfg.pick(0.6, 0.75);
    let mut out = vec![
        stove,
        rock(cfg, &sleeping_cat(cfg, &cat), 0.14),
        // embers in the stove, its pipe up the corner
        ball(cfg, sx, 4.4, 2.3, 1.2, [1.3, 1.0, 0.8], 14),
        cyl(a - 1.5, b - 1.5, 11.0, 1.4, SIZE[2] - SEAT - 0.4 - 11.0, cfg.seg(24)),
        lathe(cfg, &bowl, mx, my, 0.0, 36),
        chain(&[v(mx, my, 3.8), v(mx + 2.0, my + 1.0, 9.6)], &[1.1, 0.8], cfg.seg(16)),
        shelf,
        urn(cfg, -a + 1.4, 1.4, 16.8, 1.1, 3.4),
        urn(cfg, -a + 1.4, 8.6, 16.8, 1.3, 2.8),
        skull(cfg, -a + 1.5, 5.0, 18.2, 3.0, 90.0),
        // the broom leans on the back wall, its twigs down
        lathe(cfg, &[[0.0, -0.2], [1.9, -0.2], [1.7, 2.4], [0.9, 5.4], [0.0, 5.4]], 0.4, b - 2.2, 0.0, 20),
        chain(&[v(0.4, b - 2.2, 4.8), v(-0.6, b - 0.3, 18.0)], &[t], cfg.seg(12)),
    ];
    let slot = cyl_y(0.0, 23.0, 1.5, -1.0, 4.0, cfg.seg(24));
    let leaf = door_leaf(cfg, DOOR, &[slot]);
    out.push(leaf.translate(5.3, 0.0, 0.0).rotate(0.0, 0.0, 84.0).translate(-6.9, -b - 0.5, -0.2));
    out
}

/// Ladder from the yard to the doorstep.
fn ladder(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.8, 0.95);
    let at = |x: f64, t: f64| v(x, -22.6, GROUND - 0.3).lerp(v(x, -15.6, FZ + 0.6), t);
    let mut out: Vec<Manifold> = [-3.6, 3.6].iter().map(|&x| chain(&[at(x, 0.0), at(x, 1.0)], &[r], cfg.seg(14))).collect();
    out.extend((1..9).map(|k| f64::from(k) / 9.0).map(|t| rod(at(-3.6, t), at(3.6, t), 0.9 * r, cfg.seg(12))));
    union(&out)
}

/// Posts of the fence: x, y and the way out (0: -Y, 90: +X), from the front left corner round to the front right.
fn posts() -> Vec<[f64; 3]> {
    let e = 22.9;
    let side = [-22.9, -13.7, -4.6, 4.6, 13.7];
    let mut out = vec![[-12.6, -e, 0.0]];
    out.extend(side.map(|y| [-e, y, -90.0]));
    out.extend([-22.9, -11.4, 0.0, 11.4].map(|x| [x, e, 180.0]));
    out.extend(side.map(|y| [e, -y, 90.0]));
    out.extend([[e, -e, 90.0], [12.6, -e, 0.0]]);
    out
}

fn fence(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.75, 0.9);
    let all = posts();
    let mut out = Vec::new();
    for (i, &[x, y, ang]) in all.iter().enumerate() {
        out.push(bone(cfg, v(x, y, GROUND - 0.2), v(x, y, 10.2), r));
        out.push(ball(cfg, x, y, GROUND, 1.7, [1.0, 1.0, 0.5], 16));
        // the last post waits for its skull
        if i % 2 == 0 && i + 1 < all.len() {
            out.push(skull_lamp(cfg, v(x, y, 12.6), 4.2, ang));
        }
    }
    for w in all.windows(2) {
        let p = |q: [f64; 3], z: f64| V3([q[0], q[1], z]);
        out.push(bone(cfg, p(w[0], 5.6), p(w[1], 6.6), 0.9 * r));
    }
    out
}

/// The roof: three crooked tiers of leaves with the chimney of the stove and a crow on its tip.
fn roof(cfg: &Cfg) -> Manifold {
    let [x, y, z] = top();
    let [a, b] = room().map(|q| q - 0.3);
    let level = |dx: f64, dy: f64, hx: f64, hy: f64, h: f64| ([x + dx - hx, x + dx + hx, y + dy - hy, y + dy + hy], z + h);
    let levels = [level(0.0, 0.0, 17.4, 15.6, 0.0), level(1.0, 0.4, 8.2, 7.4, 11.0), level(3.0, 0.8, 3.4, 3.2, 19.0), level(4.6, 0.4, 0.8, 0.8, 26.0)];
    let (cx, cy) = (x + 9.4, y + 6.4);
    let pipe = [v(cx, cy, z + 5.0), v(cx, cy, z + 13.0), v(cx + 1.6, cy, z + 16.0), v(cx + 1.6, cy, z + 20.0)];
    let mut out = vec![
        bx(x - a, x + a, y - b, y + b, z - SEAT + 0.2, z + 0.01),
        leaf_roof(cfg, &levels, 4.8),
        chain(&pipe, &[1.6], cfg.seg(24)),
        cone(cx + 1.6, cy, z + 19.6, 1.6, 2.6, 1.0, cfg.seg(28)),
        cone(cx + 1.6, cy, z + 20.6, 2.6, 0.6, 1.8, cfg.seg(28)),
        crow(cfg, x + 4.6, y + 0.4, z + 25.9, 200.0),
    ];
    out.push(ball(cfg, x + 4.6, y + 0.4, z + 25.4, 1.2, [1.0, 1.0, 0.8], 16));
    // hollow at 45 degrees
    let (p, q, z0) = (a - 2.0, b - 2.0, z - SEAT + 0.2);
    let hollow = hull(&[bx(x - p, x + p, y - q, y + q, z0 - 0.1, z0), bx(x - p + q - 0.2, x + p - q + 0.2, y - 0.2, y + 0.2, z0 + q - 0.3, z0 + q - 0.2)]);
    diff(&union(&out), &[hollow])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The door fits under the seat of the roof and beside the walls; the eave stays on the plate and beyond the ends of the logs.
    #[test]
    fn the_hut_fits() {
        assert!(DOOR[1] >= 30.0 && DOOR[1] < SIZE[2] - SEAT + 0.4 && DOOR[0] / 2.0 + 2.0 < room()[0]);
        let [x, _, _] = top();
        assert!(x + 17.4 + 2.0 < LIM && 17.4 > SIZE[0] / 2.0 + 1.6 && 15.6 > SIZE[1] / 2.0 + 1.6);
        assert!(posts().iter().all(|p| p[0].abs() + 2.2 < LIM && p[1].abs() + 2.2 < LIM));
    }

    /// The feathers are rooted in the belly, but most of each can be seen; they stay on the plate and over the skulls of the fence.
    #[test]
    fn the_feathers_show() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (i, f) in feathers(cfg).iter().enumerate() {
                let sunk = (f ^ &belly()).volume() / f.volume();
                assert!(sunk > 0.1 && sunk < 0.5, "feather {i}, fdm {fdm}: {sunk}");
                let b = crate::kits::village::bounds(f);
                assert!(b[4] < LIM && b[2] > 18.0, "feather {i}, fdm {fdm}: {b:?}");
            }
        }
    }
}
