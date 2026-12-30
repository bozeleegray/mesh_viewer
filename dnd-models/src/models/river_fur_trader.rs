//! Fur Trader's Store (#1530), 2x2: a low log store that stands with its gable to the river, on a wharf that joins the Wharf Segments.
//! Pelts are stretched on frames on both sides and behind. In the yard beside it stands the screw press, with a pile of furs under
//! the platen, and the pressed bales next to it. Inside, a counter with scales runs across the room; behind it are a rack, a strongbox and
//! hides on the walls. A canoe-sized boat with bales is tied up in front. Pieces: ground and a removable roof of shakes.
//!
//! A beaver has taken up position beside the door with a placard: a pelt, crossed out.
use crate::geom::{M3, v};
use crate::kits::coast::{gull, rowing_boat, sack};
use crate::kits::place::Local;
use crate::kits::river::*;
use crate::kits::swamp::{barrel, crate_box, mooring_post};
use crate::kits::underdark::{chest, filled, stool};
use crate::kits::village::{G, Opening, T, bx, cyl, hull, jar, on_face, rod, torus, union};
use crate::kits::village_walls::{gable_roof, planks as boards};
use crate::rng::Rng;
use crate::sdf::{add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Outside of the walls in x and y, middle of the house, height of the walls and the level at which their ring begins.
const W: f64 = 30.8;
const D: f64 = 27.6;
const XC: f64 = 7.0;
const YC: f64 = 8.2;
const H: f64 = 34.0;
const Z0: f64 = DECK - 0.5;
/// Faces of the room.
const LEFT: f64 = XC - W / 2.0 + T;
const RIGHT: f64 = XC + W / 2.0 - T;
const BACK: f64 = YC + D / 2.0 - T;
/// Mooring posts in the river.
const POSTS: [[f64; 2]; 2] = [[-17.0, -G / 2.0 - FRONT - 1.2], [20.0, -G / 2.0 - FRONT - 1.2]];

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![doorway(-6.0, 0.5, 12.0, 30.5, "right")]),
        ("left", vec![window(0.0, 14.0, 7.0, 8.0, false)]),
        ("back", vec![window(0.0, 14.0, 7.0, 8.0, false)]),
        ("right", vec![]),
    ];
    let hide = |k: f64, u: f64, z: f64| stretched_hide(cfg).scale(k, 1.0, k).translate(u, 0.0, z);
    let mut parts = vec![log_walls(cfg, W, D, H, None, &faces, rng)];
    // on either side of the windows, and two large ones on the wall without a window
    for (face, k, u, z) in [("left", 0.8, 9.0, 17.0), ("back", 0.8, 10.4, 17.0), ("right", 1.0, 6.9, 18.0)] {
        parts.extend([-u, u].map(|u| on_face(&hide(k, u, z), face, W, D)));
    }
    union(&parts).translate(XC, YC, Z0)
}

/// Screw press on the origin, 28 mm high: bed, two posts, head beam with the screw and its bar, and a pile of furs under the platen.
fn press(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let n = cfg.choose(10, 7);
    // height of a pile of n hides (`hides`), which is brought to 8.2 mm
    let t = cfg.pick(0.8, 1.1);
    let pile = (n - 1) as f64 * (t - 0.05) + t;
    let mut parts = vec![
        bx(-7.0, 7.0, -3.6, 3.6, -0.1, 2.0),
        hides(cfg, n).scale(1.1, 1.1, 8.2 / pile).translate(0.0, 0.0, 1.9),
        // platen with the boss of the screw
        bx(-4.0, 4.0, -3.0, 3.0, 10.0, 11.5),
        hull(&[bx(-2.6, 2.6, -2.2, 2.2, 11.4, 11.5), cyl(0.0, 0.0, 13.0, 1.6, 0.4, seg)]),
        cyl(0.0, 0.0, 11.4, 1.25, 16.4, seg),
        // head beam, chamfered below between the posts
        bx(-7.2, 7.2, -1.7, 1.7, 19.0, 22.6),
        cyl(0.0, 0.0, 22.5, 2.1, 0.8, seg),
    ];
    let r = cfg.pick(0.35, 0.5);
    parts.extend((0..4).map(|k| torus(1.25, r, 10, seg).translate(0.0, 0.0, 13.9 + 1.4 * k as f64)));
    for s in [-1.0, 1.0] {
        let x = 5.9 * s;
        parts.push(bx(x - 1.1, x + 1.1, -1.4, 1.4, 1.9, 23.4));
        // knee under the beam, clear of the platen
        parts.push(hull(&[bx(x - 1.0, x + 1.0, -0.9, 0.9, 15.6, 16.0), bx(4.1 * s - 1.0, 4.1 * s + 1.0, -0.9, 0.9, 18.6, 19.1)]));
        // foot braces across the bed
        parts.push(hull(&[bx(x - 0.9, x + 0.9, -3.4, 3.4, 1.9, 2.4), bx(x - 0.9, x + 0.9, -1.4, 1.4, 5.0, 5.4)]));
    }
    // the bar through the head of the screw
    let bar = |s: f64| rod(v(0.0, 0.0, 26.2), v(6.6 * s, 3.4 * s, 26.2), 0.8, 16);
    parts.extend([cyl(0.0, 0.0, 24.6, 1.8, 3.2, seg), bar(-1.0), bar(1.0)]);
    union(&parts)
}

/// Beaver on its hind legs, 7 mm high without the placard, its feet at the origin, looking toward -Y, with a placard on a pole.
fn protester(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 2.2], [1.9, 1.7, 2.3]), 0.0),
        add(k.ell([0.0, -0.4, 5.4], [1.35, 1.4, 1.25]), 0.5),
        add(k.ell([0.0, -1.6, 5.1], [0.95, 0.7, 0.65]), 0.15),
        add(k.ell([0.0, -2.2, 5.45], [0.45, 0.35, 0.32]), 0.04),
        // the two front teeth
        add(k.ell([0.0, -1.95, 4.45], [0.55, cfg.pick(0.32, 0.5), 0.6]), 0.04),
        // the flat tail lies on the deck
        add(k.ell([0.0, 2.9, 0.55], [1.4, 2.4, cfg.pick(0.5, 0.6)]), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.65 * s, -1.4, 5.95], cfg.pick(0.32, 0.5)), 0.03));
        o.push(add(k.sphere([1.1 * s, 0.1, 6.35], cfg.r_feature(0.45)), 0.08));
        o.push(add(k.ell([0.95 * s, -1.1, 0.3], [0.75, 1.25, 0.45]), 0.12));
    }
    // one paw on the pole, the other on the hip
    o.push(add(k.vine(&[[1.3, -0.6, 3.6], [2.0, -1.5, 3.2], [2.6, -1.7, 3.9]], &[0.65, 0.55, 0.6]), 0.12));
    o.push(add(k.vine(&[[-1.3, -0.5, 3.6], [-2.5, -0.7, 2.9], [-1.7, -1.1, 2.2]], &[0.65, 0.55, 0.55]), 0.12));
    if !cfg.fdm {
        // the slit between the teeth, and the scales of the tail
        o.push(sub(k.cone([0.0, -2.3, 4.7], [0.0, -2.3, 3.9], 0.1, 0.1), 0.02));
        for e in [-0.7, 0.0, 0.7] {
            o.push(sub(k.cone([e, 1.9, 1.08], [e, 4.6, 0.95], 0.12, 0.12), 0.02));
        }
    }
    let r = cfg.pick(0.6, 0.7);
    let board = trade_sign(cfg, 8.4, 6.4, Emblem::Pelt).translate(2.7, -1.4, 8.4);
    // the stroke through the pelt
    let bar = cfg.pick(0.4, 0.55);
    let slash = hull(&[-1.0, 1.0].map(|s: f64| bx(-bar, bar, -0.9, 0.2, -bar, bar).translate(3.0 * s, 0.0, 2.0 * s)));
    union(&[
        &sculpted(cfg, &o) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 20.0),
        cyl(2.7, -1.7, 0.0, r, 9.0, 16),
        board,
        slash.translate(2.7, -1.4 - cfg.pick(1.1, 1.3), 8.4 + 3.2),
    ])
}

/// Counter across the room, rack, strongbox and what hangs on the walls.
fn store(cfg: &Cfg) -> Manifold {
    let z = DECK - 0.1;
    let (x0, y0, y1, top) = (1.6, 7.4, 9.8, DECK + 9.4);
    // hides on the inner side of a wall whose face looks toward +x (s = 1) or -x (s = -1)
    let inside = |k: f64, s: f64, x: f64, y: f64| stretched_hide(cfg).scale(k, 1.0, k).rotate(0.0, 0.0, 90.0 * s).translate(x, y, DECK + 16.0);
    union(&[
        boards(x0, RIGHT + 0.2, z, top - 0.9, y0, y1, true, 2.6, 0.3),
        bx(x0 - 0.5, RIGHT + 0.2, y0 - 0.7, y1 + 0.4, top - 1.1, top),
        scales(cfg).translate(6.4, 8.6, top - 0.05),
        hides(cfg, 3).translate(14.4, 8.5, top - 0.05),
        rack(cfg, 19.0, 0).translate(RIGHT - 9.4, BACK - 2.9, z),
        chest(cfg, -2.6, BACK - 2.4, DECK, 0.0, 6.0, 4.4, 4.0),
        stool(cfg, 12.0, 12.0, DECK, 4.8, 1.6),
        inside(0.65, 1.0, LEFT, 15.6),
        inside(0.7, -1.0, RIGHT, 1.4),
        barrel(cfg, 17.2, -0.8, z, 2.2, 5.2),
        hides(cfg, 5).rotate(0.0, 0.0, 90.0).translate(12.4, -0.2, z),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1530);
    let rng = &mut rng;
    let z = DECK - 0.1;
    // its bow against the current
    let boat = rowing_boat(cfg, 17.0, 5.0, 3.2, false).rotate(0.0, 0.0, 180.0).translate(2.0, -21.8, WATER - 0.8);
    let ground = union(&[
        quay(cfg, [2, 2], &POSTS, 1530, rng),
        walls(cfg, rng),
        store(cfg),
        press(cfg).translate(-17.0, 5.4, DECK),
        protester(cfg).translate(14.0, -13.2, DECK - 0.05),
        // pressed bales, and what waits for the press
        bale(cfg, 8.4, 5.4, 4.4).translate(-18.4, 21.0, z),
        bale(cfg, 8.4, 5.4, 4.4).rotate(0.0, 0.0, 3.0).translate(-18.4, 15.0, z),
        bale(cfg, 7.6, 5.0, 4.2).rotate(0.0, 0.0, -5.0).translate(-18.2, 18.0, z + 4.3),
        hides(cfg, 7).rotate(0.0, 0.0, 84.0).translate(-21.4, -3.2, z),
        crate_box(cfg, -12.4, -3.0, z, 4.6, 8.0),
        // behind the store
        sack(cfg, 1.0, 23.6, DECK, 0.0, 5.0, 3.0, 2.4),
        jar(cfg, 14.0, 23.6, z, 1.4, 4.6, false),
        mooring_post(cfg, POSTS[0][0], POSTS[0][1], DECK + 5.5),
        mooring_post(cfg, POSTS[1][0], POSTS[1][1], DECK + 5.5),
        boat,
        bale(cfg, 4.4, 2.8, 2.6).translate(-0.6, -21.8, WATER + 0.3),
        bale(cfg, 4.4, 2.8, 2.6).translate(5.0, -21.8, WATER + 0.3),
        mooring_line(cfg, [POSTS[0][0] + 1.4, POSTS[0][1] - 0.4, DECK], [-6.0, -21.8, WATER + 2.1], 2.0),
    ]);
    // the ridge runs toward the river: the roof is made along X and turned
    let hw = Z0 + H;
    let (roof, info) = gable_roof(cfg, D, W, hw, rng, 45.0, "shingle", 2.5, 2.0, T, "plank", None, None, 3.0, Some(3.6));
    let sign = trade_sign(cfg, 11.0, 6.4, Emblem::Pelt).translate(0.0, 0.1, hw + 1.6);
    let hide = stretched_hide(cfg).scale(0.65, 1.0, 0.65).translate(0.0, 0.1, hw + 6.0);
    let roof = union(&[
        roof,
        on_face(&sign, "left", D, W),
        on_face(&hide, "right", D, W),
        gull(cfg).translate(-7.0, 0.0, info.ridge_top + 1.75),
    ])
    .rotate(0.0, 0.0, 90.0)
    .translate(XC, YC, 0.0);
    filled(vec![("ground", ground), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
