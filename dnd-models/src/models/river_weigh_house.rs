//! Weigh House (#1531), 2x2, where cargo is weighed, taxed and paid for. It stands on a wharf that joins the Wharf Segments. The front
//! half is a porch, open on three sides, with the great balance and a press that stamps the seal on a sealed packet. In the log wall
//! behind it a door leads into the office, and the money changer sits behind a grille under the tariff board, with coins,
//! a ledger, a strongbox and shelves of rolls. Pieces: ground and a removable roof with a sturgeon for a weathervane.
//!
//! The balance is level: a duck in one pan weighs exactly as much as a frog with a pointed hat in the other.
use crate::geom::{M3, v};
use crate::kits::coast::sack;
use crate::kits::mounts::duck;
use crate::kits::place::Local;
use crate::kits::river::*;
use crate::kits::swamp::{barrel, cabinet, crate_box, frog, mooring_post};
use crate::kits::underdark::{chest, filled, stool};
use crate::kits::village::{G, Opening, T, bx, cone, cyl, cyl_y, diff, hull, jar, on_face, prism_on, rod, sphere, union};
use crate::kits::village_walls::{gable_roof, planks as boards};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outside of the building in x and y, its middle in y, height of its walls in nine courses, and the level at which they begin.
const W: f64 = 40.0;
const D: f64 = 34.6;
const YC: f64 = 4.7;
const H: f64 = 36.0;
const COURSE: f64 = H / 9.0;
const Z0: f64 = DECK - 0.5;
/// Front of the building and of the wall between porch and office.
const FACE: f64 = YC - D / 2.0;
const PART: f64 = 4.0;
/// Inner faces of the side walls and of the back wall.
const SIDE: f64 = W / 2.0 - T;
const BACK: f64 = YC + D / 2.0 - T;
/// Door of the office and window of the money changer: x0, x1. Its counter and its head.
const DOOR: [f64; 2] = [-17.0, -5.0];
const GRILLE: [f64; 2] = [1.5, 15.5];
const COUNTER: f64 = DECK + 9.5;
const HEAD: f64 = DECK + 21.0;
/// The balance: its foot, half length of its beam, height of the beam and of the pans above the floor.
const BALANCE: [f64; 2] = [4.2, -4.4];
const ARM: f64 = 9.0;
const BEAM: f64 = 24.0;
const PAN: f64 = 6.0;
const PAN_R: f64 = 4.1;
const POSTS: [[f64; 2]; 2] = [[-15.0, -G / 2.0 - FRONT - 1.2], [15.0, -G / 2.0 - FRONT - 1.2]];

/// Log walls round porch and office. Of the porch only the top course is left, a ring beam on two posts.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // middle of the office from the middle of the building
    let u = (PART + YC + D / 2.0) / 2.0 - YC;
    let side = |u: f64| vec![window(u, 13.0, 6.0, 8.0, false)];
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![]),
        ("right", side(u)),
        ("back", vec![window(-11.0, 17.0, 7.0, 8.0, true), window(11.0, 17.0, 7.0, 8.0, true)]),
        ("left", side(-u)),
    ];
    let sign = trade_sign(cfg, 12.0, 6.8, Emblem::Scales);
    let house = union(&[
        log_walls(cfg, W, D, H, None, &faces, rng),
        on_face(&sign.translate(-u, 0.05, 25.2), "left", W, D),
        on_face(&sign.translate(u, 0.05, 25.2), "right", W, D),
        on_face(&stretched_hide(cfg).scale(0.6, 1.0, 0.75).translate(0.0, 0.0, 20.0), "back", W, D),
    ])
    .translate(0.0, YC, Z0);
    let beam = Z0 + H - COURSE;
    let mut parts = vec![diff(&house, &[bx(-30.0, 30.0, FACE - 3.0, PART, 0.0, beam)])];
    let (p, b) = (1.3, cfg.pick(0.75, 0.85));
    for s in [-1.0, 1.0] {
        let (x, y) = (s * (W / 2.0 - p), FACE + p);
        parts.push(bx(x - p, x + p, y - p, y + p, Z0, beam + 0.2));
        // knees to the front beam and to the side beam
        for (dx, dy) in [(-s, 0.0), (0.0, 1.0)] {
            let at = |d: f64, z: f64| bx(x + dx * d - b, x + dx * d + b, y + dy * d - b, y + dy * d + b, z, z + 0.4);
            parts.push(hull(&[at(0.4, beam - 8.0), at(0.4, beam - 6.4), at(5.4, beam - 0.3), at(6.6, beam - 0.3)]));
        }
        parts.push(railing(cfg, [x, y + 1.4], [x, PART - 0.4], DECK, 8.6));
    }
    union(&parts)
}

/// Log wall with the door and the grille, 0.4 mm short of the lip of the roof.
fn partition(cfg: &Cfg) -> Manifold {
    let (y0, y1, top) = (PART, PART + T, Z0 + H - 3.4);
    let g = cfg.pick(0.22, 0.3);
    let mut cuts: Vec<Manifold> = (1..8)
        .flat_map(|k| {
            let z = Z0 + k as f64 * COURSE;
            [bx(-SIDE, SIDE, y0 - 1.0, y0 + 0.3, z - g, z + g), bx(-SIDE, SIDE, y1 - 0.3, y1 + 1.0, z - g, z + g)]
        })
        .collect();
    cuts.push(bx(DOOR[0], DOOR[1], y0 - 1.0, y1 + 1.0, DECK, DECK + 30.0));
    cuts.push(bx(GRILLE[0], GRILLE[1], y0 - 1.0, y1 + 1.0, COUNTER, HEAD));
    let mut parts = vec![diff(&bx(-SIDE - 0.2, SIDE + 0.2, y0, y1, Z0, top), &cuts)];
    // frames
    let frame = |x0: f64, x1: f64, z0: f64, z1: f64| {
        let f = 1.5;
        &bx((x0 - f).max(-SIDE - 0.1), x1 + f, y0 - 0.6, y0 + 0.3, z0, z1 + f) - &bx(x0, x1, y0 - 2.0, y0 + 2.0, z0 - 1.0, z1)
    };
    parts.push(frame(DOOR[0], DOOR[1], Z0, DECK + 30.0));
    parts.push(frame(GRILLE[0], GRILLE[1], COUNTER - 0.2, HEAD));
    // bars, with a slot under them through which the money goes
    let (y, r, slot) = ((y0 + y1) / 2.0, cfg.pick(0.5, 0.65), COUNTER + 2.6);
    parts.push(bx(GRILLE[0] - 0.2, GRILLE[1] + 0.2, y - 0.7, y + 0.7, slot, slot + 1.2));
    parts.push(bx(GRILLE[0] - 0.2, GRILLE[1] + 0.2, y - 0.6, y + 0.6, slot + 4.6, slot + 5.7));
    let n = 7;
    parts.extend((1..n).map(|k| cyl(GRILLE[0] + (GRILLE[1] - GRILLE[0]) * k as f64 / n as f64, y, slot + 0.2, r, HEAD - slot, 16)));
    // the counter on both sides of the wall; the desk under it stands in the office
    parts.push(bx(GRILLE[0] - 0.8, GRILLE[1] + 0.8, y0 - 2.6, y1 + 4.0, COUNTER - 1.1, COUNTER));
    parts.push(boards(GRILLE[0], GRILLE[1], DECK - 0.1, COUNTER - 1.0, y1 - 0.1, y1 + 3.4, true, 2.6, 0.3));
    for x in [GRILLE[0] + 1.6, GRILLE[1] - 1.6] {
        parts.push(hull(&[bx(x - 0.8, x + 0.8, y0 - 2.2, y0 + 0.1, COUNTER - 1.2, COUNTER - 1.0), bx(x - 0.8, x + 0.8, y0 - 0.1, y0 + 0.1, COUNTER - 3.8, COUNTER - 1.0)]));
    }
    union(&parts)
}

/// Tariff board, 14 mm wide and 7.6 high, its back at y = 0 and its face toward -Y: for bale, jar and boat a picture and the duty in strokes.
fn tariff(cfg: &Cfg) -> Manifold {
    let (w, h, t, up) = (14.0, 7.6, cfg.pick(1.1, 1.3), cfg.pick(0.4, 0.55));
    let raised = |poly: &[[f64; 2]]| prism_on(poly, -t - up, -t + 0.1, AXZ, v(0.0, 0.0, 0.0));
    let mut parts = vec![
        bx(-w / 2.0, w / 2.0, -t, 0.0, 0.0, h),
        &bx(-w / 2.0, w / 2.0, -t - up, -t + 0.1, 0.0, h) - &bx(-w / 2.0 + 0.8, w / 2.0 - 0.8, -5.0, 1.0, 0.8, h - 0.8),
    ];
    let (e, s) = (cfg.pick(0.3, 0.45), cfg.pick(1.2, 1.7));
    for (k, n) in [2, 4, 3].into_iter().enumerate() {
        let z = h - 1.8 - 2.0 * k as f64;
        let x = -4.6;
        parts.push(match k {
            0 => raised(&[[x - 1.2, z - 0.7], [x + 1.2, z - 0.7], [x + 1.2, z + 0.7], [x - 1.2, z + 0.7]]),
            1 => cyl_y(x, z, 0.8, -t - up, -t + 0.1, cfg.seg(24)),
            _ => raised(&[[x - 1.5, z + 0.5], [x - 0.9, z - 0.7], [x + 0.9, z - 0.7], [x + 1.5, z + 0.5]]),
        });
        parts.extend((0..n).map(|i| {
            let x = -1.4 + s * i as f64;
            raised(&[[x - e, z - 0.7], [x + e, z - 0.7], [x + e, z + 0.7], [x - e, z + 0.7]])
        }));
    }
    union(&parts)
}

/// The great balance at the origin, 26.5 mm high: a column on a footplate, the beam along X and two pans on four rods each.
fn balance(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let mut parts = vec![
        bx(-2.6, 2.6, -2.6, 2.6, -0.1, 1.2),
        cone(0.0, 0.0, 1.1, 2.4, 1.3, 1.2, seg),
        cyl(0.0, 0.0, 1.0, 1.3, BEAM - 1.0, seg),
        // capital and pivot
        cone(0.0, 0.0, BEAM - 3.0, 1.3, 2.2, 0.9, seg),
        cyl(0.0, 0.0, BEAM - 2.15, 2.2, 1.0, seg),
        cyl_y(0.0, BEAM, 1.7, -1.5, 1.5, seg),
        sphere(1.1, cfg.seg(24)).translate(0.0, 0.0, BEAM + 2.2),
        prism_on(
            &[[-ARM - 0.9, BEAM - 0.8], [ARM + 0.9, BEAM - 0.8], [ARM + 0.9, BEAM + 0.5], [0.0, BEAM + 1.8], [-ARM - 0.9, BEAM + 0.5]],
            -0.9,
            0.9,
            AXZ,
            v(0.0, 0.0, 0.0),
        ),
    ];
    let r = cfg.r_haft(0.5);
    for s in [-1.0, 1.0] {
        let x = s * ARM;
        let pan = union(&[cone(x, 0.0, PAN - 1.2, PAN_R - 1.4, PAN_R - 0.2, 1.2, seg), cyl(x, 0.0, PAN - 0.1, PAN_R, 1.5, seg)]);
        parts.push(diff(&pan, &[cyl(x, 0.0, PAN + 0.7, PAN_R - 0.9, 2.0, seg)]));
        parts.push(sphere(1.2, cfg.seg(24)).translate(x, 0.0, BEAM - 1.2));
        // between the rods the front is open
        for a in [45.0f64, 135.0, 225.0, 315.0] {
            let (sn, c) = a.to_radians().sin_cos();
            let q = PAN_R - 0.5;
            parts.push(rod(v(x + q * c, q * sn, PAN + 1.0), v(x + 0.4 * c, 0.4 * sn, BEAM - 1.4), r, 12));
        }
    }
    union(&parts)
}

/// What is weighed: the duck, and the frog with its hat. The origin is the foot of the balance.
fn suspects(cfg: &Cfg) -> Manifold {
    let z = PAN + 0.6;
    let s = 1.35;
    // the frog grows on FDM
    let k = s * cfg.pick(1.0, 1.25);
    let (y, brow) = (-1.0 * k, 2.0 * k);
    let seg = cfg.seg(32);
    union(&[
        sculpted(cfg, &duck(cfg, &Local::new(v(-ARM, -0.2, z), M3::ID, 1.3), 0.0)),
        frog(cfg, ARM, 0.0, z - 0.05, 0.0, s),
        // brim and point, which leans back
        cyl(ARM, y, z + brow, 1.9, cfg.pick(0.7, 0.9), seg),
        hull(&[cyl(ARM, y, z + brow + 0.5, 1.2, 0.1, seg), sphere(0.5, 16).translate(ARM + 0.4, y + 0.7, z + brow + 4.2)]),
    ])
}

/// Press that stamps the seal, on a block at the origin, 14 mm high; under its die lies a corded packet.
fn seal_press(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(24);
    let mut parts = vec![
        boards(-2.6, 2.6, -0.1, 5.0, -2.1, 2.1, true, 1.7, 0.3),
        bx(-2.9, 2.9, -2.4, 2.4, 4.7, 5.6),
        bx(-1.6, 1.6, -1.5, 1.5, 5.5, 6.7),
        bx(-0.35, 0.35, -1.7, 1.7, 5.5, 6.7 + cfg.pick(0.25, 0.4)),
        cyl(0.0, 0.0, 6.6, 1.2, 1.2, seg),
        cyl(0.0, 0.0, 7.7, 0.75, 6.0, seg),
        bx(-2.8, 2.8, -0.9, 0.9, 10.0, 11.6),
        rod(v(-3.2, 0.0, 13.3), v(3.2, 0.0, 13.3), cfg.pick(0.55, 0.65), 16),
    ];
    for s in [-1.0, 1.0] {
        parts.push(bx(2.2 * s - 0.6, 2.2 * s + 0.6, -0.7, 0.7, 5.5, 10.2));
        parts.push(sphere(1.0, seg).translate(3.4 * s, 0.0, 13.3));
    }
    union(&parts)
}

/// The office behind the grille.
fn office(cfg: &Cfg) -> Manifold {
    let z = DECK - 0.1;
    let y = PART + T + 2.2;
    let coin = cfg.pick(0.65, 0.8);
    let mut parts = vec![
        ledger(cfg).translate(8.6, y, COUNTER - 0.05),
        stool(cfg, 8.6, 13.4, DECK, 5.2, 1.7),
        chest(cfg, 12.4, BACK - 2.5, DECK, 0.0, 7.6, 4.6, 4.2),
        barrel(cfg, 2.4, BACK - 2.4, z, 2.0, 4.8),
    ];
    // coins in stacks of different height
    for (k, n) in [1.0, 2.6, 1.8, 3.4].into_iter().enumerate() {
        let (i, j) = ((k % 2) as f64, (k / 2) as f64);
        parts.push(cyl(12.0 + 1.7 * i, y - 0.9 + 1.8 * j, COUNTER - 0.05, coin, n, 20));
    }
    parts.push(hull(&[bx(2.6, 5.4, y - 1.2, y + 1.2, COUNTER - 0.05, COUNTER + 0.1), bx(2.9, 5.1, y - 0.9, y + 0.9, COUNTER, COUNTER + 1.0)]));
    // shelves of rolls, their ends toward the room
    let (x0, x1, y0) = (-14.4, -3.4, BACK - 4.2);
    let shelves = [0.0, 4.6, 8.8];
    parts.push(cabinet(cfg, x0, x1, y0, BACK + 0.1, z, 13.0, &shelves[1..], "y1"));
    for (level, zz) in shelves.into_iter().enumerate() {
        for k in 0..4 {
            let x = x0 + 2.0 + 2.2 * k as f64 + 0.3 * level as f64;
            parts.push(cyl_y(x, z + zz + 0.8, 0.9, y0 + 0.3, BACK, cfg.seg(16)));
        }
    }
    union(&parts)
}

/// Vane on the ridge at the origin, 15 mm high: a sturgeon over a cross with a ball at each end.
fn weathervane(cfg: &Cfg) -> Manifold {
    let (t, r) = (cfg.pick(0.65, 0.75), cfg.pick(0.6, 0.7));
    let fish = [
        [7.4, 0.3],
        [4.6, 1.3],
        [1.4, 2.1],
        [-1.0, 2.0],
        [-2.4, 3.4],
        [-3.0, 1.5],
        [-5.0, 0.9],
        [-7.6, 3.2],
        [-6.6, 0.2],
        [-7.4, -1.9],
        [-5.0, -0.6],
        [-2.0, -1.4],
        [0.6, -2.6],
        [1.4, -1.6],
        [4.8, -0.9],
    ];
    let mut parts = vec![
        cone(0.0, 0.0, -0.4, 1.9, 1.0, 2.4, cfg.seg(24)),
        cyl(0.0, 0.0, 0.0, 0.85, 12.0, cfg.seg(16)),
        prism_on(&fish, -t, t, AXZ, v(0.0, 0.0, 11.6)),
    ];
    for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        parts.push(rod(v(0.0, 0.0, 5.6), v(4.0 * x, 4.0 * y, 5.6), r, 12));
        parts.push(sphere(1.0, 16).translate(4.2 * x, 4.2 * y, 5.6));
    }
    if cfg.fdm {
        return union(&parts);
    }
    // bony plates along the flank, and the eye
    let mut cuts = Vec::new();
    for s in [-1.0, 1.0] {
        let [y0, y1] = if s < 0.0 { [-t - 1.0, -t + 0.2] } else { [t - 0.2, t + 1.0] };
        cuts.extend((0..5).map(|k| cyl_y(3.0 - 1.5 * k as f64, 12.2, 0.35, y0, y1, 12)));
        cuts.push(cyl_y(5.2, 12.0, 0.3, y0, y1, 12));
    }
    diff(&union(&parts), &cuts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1531);
    let rng = &mut rng;
    let z = DECK - 0.1;
    let [bx_, by] = BALANCE;
    let edge = W / 2.0 + 2.7;
    let ground = union(&[
        quay(cfg, [2, 2], &POSTS, 1531, rng),
        walls(cfg, rng),
        partition(cfg),
        tariff(cfg).translate((GRILLE[0] + GRILLE[1]) / 2.0, PART + 0.05, HEAD + 1.9),
        union(&[balance(cfg), suspects(cfg)]).translate(bx_, by, DECK),
        seal_press(cfg).translate(-14.2, -7.4, DECK),
        office(cfg),
        // cargo that has been weighed, beside the office
        bale(cfg, 6.4, 4.2, 4.0).rotate(0.0, 0.0, 90.0).translate(edge, 9.0, z),
        bale(cfg, 5.6, 3.8, 3.6).rotate(0.0, 0.0, 94.0).translate(edge, 9.0, z + 3.9),
        jar(cfg, edge, 15.4, z, 1.6, 5.2, false),
        jar(cfg, edge, 19.4, z, 1.7, 5.6, false),
        crate_box(cfg, 0.2 - edge, 8.0, z, 3.4, 5.0),
        crate_box(cfg, 0.2 - edge, 13.2, z, 3.5, -4.0),
        sack(cfg, -edge, 19.6, DECK, 90.0, 5.0, 3.2, 2.4),
        // and behind it
        sack(cfg, -4.0, 23.6, DECK, 0.0, 5.0, 3.0, 2.4),
        sack(cfg, 3.6, 23.6, DECK, 180.0, 5.0, 3.0, 2.4),
        mooring_post(cfg, POSTS[0][0], POSTS[0][1], DECK + 5.5),
        mooring_post(cfg, POSTS[1][0], POSTS[1][1], DECK + 5.5),
    ]);
    let hw = Z0 + H;
    let vent = [window(0.0, hw + 4.0, 6.0, 6.0, false)];
    let (roof, info) = gable_roof(cfg, W, D, hw, rng, 45.0, "shingle", 2.5, 2.0, T, "plank", Some(&vent), None, 3.0, Some(3.8));
    let roof = union(&[roof, weathervane(cfg).translate(0.0, 0.0, info.ridge_top + 1.6)]).translate(0.0, YC, 0.0);
    filled(vec![("ground", ground), ("roof", roof)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The pans hang clear of the posts, of the counter and of the way to the door, and the beam stays under the ring beam.
    #[test]
    fn the_balance_has_room() {
        let [x, y] = BALANCE;
        assert!(x + ARM + PAN_R <= SIDE - 0.2 && x - ARM - PAN_R >= DOOR[1] - 4.0);
        assert!(y - PAN_R >= FACE + 1.5 && y + PAN_R <= PART - 2.6 - 1.0);
        assert!(BEAM + 3.3 < H - COURSE - 0.5);
        assert!(DECK + 30.0 + 1.5 <= Z0 + H - 3.4 + 0.01);
    }
}
