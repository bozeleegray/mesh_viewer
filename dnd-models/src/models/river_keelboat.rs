//! Moored Keelboat (#1522), 4x2. A cargo keelboat of 98 mm lies at the bank with its bow against the current, which breaks
//! into a bow wave there. Its deck is clear for figures: two 25 mm bases stand on the fore deck, one on the flat roof of the low
//! cabin and one on the after deck. The roof lifts off; the cabin holds a bunk, a stove, a chest and a table. A steering sweep
//! rests on the stern quarter with its blade in the river, and setting poles lie on both gunwales. Two lines run to posts on the
//! bank, where a gull watches the cargo; a gangplank leads aboard. Pieces: boat (with river and bank) and roof.
use crate::geom::v;
use crate::kits::capital::bed;
use crate::kits::coast::{gull, sack};
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, bottle, coil, crate_box, mooring_post, reeds, table};
use crate::kits::underdark::{chest, filled, stool};
use crate::kits::village::{Opening, T, arange, bx, cyl, cyl_x, diff, hull, jar, rod, sphere, union};
use crate::kits::village_walls::{lip_frame, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Length and beam of the hull, bottom, deck and gunwale.
const L: f64 = 98.0;
const B: f64 = 29.0;
const KEEL: f64 = 0.5;
const DK: f64 = 9.0;
const RAIL: f64 = 11.2;
/// Width of the gunwale.
const WALL: f64 = 1.5;
/// Cabin: middle, length, width, top of its walls.
const CX: f64 = -12.25;
const CL: f64 = 18.5;
const CW: f64 = 22.0;
const CH: f64 = 13.0;
const C0: f64 = DK - 0.3;
/// Middle of the boat in y, and height of the bank.
const YB: f64 = -4.0;
const LAND: f64 = 7.0;

/// From the frame of the boat (bow toward +X, middle line at y = 0) to the river: the bow points against the current.
fn afloat(m: &Manifold) -> Manifold {
    m.rotate(0.0, 0.0, 180.0).translate(0.0, YB, 0.0)
}

fn boat_hull(cfg: &Cfg) -> Manifold {
    let body = boat_body(L, B, KEEL, RAIL, 0.0);
    // joints of the strakes
    let core = boat_body(L, B, KEEL, RAIL, 0.35);
    let strakes: Vec<Manifold> = [3.9, 5.9, 7.9].map(|z| &bx(-60.0, 60.0, -20.0, 20.0, z - 0.2, z + 0.2) - &core).to_vec();
    // rub rail on a 45-degree chamfer
    let rub = hull(&[boat_slab(L, B, 0.05, 9.3, 9.4), boat_slab(L, B, -0.6, 10.0, RAIL)]);
    let well = boat_slab(L, B, WALL, DK, RAIL + 1.0);
    let inside = boat_slab(L, B, WALL, DK - 1.0, DK + 1.0);
    // deck planks along the boat, their butts in turn
    let mut seams: Vec<Manifold> = arange(-13.2, 13.5, 3.3).into_iter().map(|y| bx(-60.0, 60.0, y - 0.17, y + 0.17, DK - 0.35, DK + 1.0)).collect();
    for (k, y) in arange(-13.2, 13.5, 3.3).into_iter().enumerate() {
        for x in [-36.0, 4.0, 30.0] {
            let x = x + [0.0, 7.0, -6.0][k % 3];
            seams.push(bx(x - 0.17, x + 0.17, y, y + 3.3, DK - 0.35, DK + 1.0));
        }
    }
    let hull_ = diff(&union(&[diff(&body, &strakes), rub]), &[well, &union(&seams) ^ &inside]);
    // stem with a knob, and cleats on the gunwales
    let mut parts = vec![
        hull_,
        hull(&[bx(46.0, 48.6, -0.9, 0.9, DK - 1.0, DK), bx(47.4, 49.6, -0.9, 0.9, 14.0, 14.6)]),
        sphere(1.4, cfg.seg(20)).translate(48.4, 0.0, 15.2),
    ];
    for (x, s) in [(30.0, -1.0), (-28.0, -1.0), (30.0, 1.0), (-28.0, 1.0)] {
        let y = s * (B / 2.0 - 0.6);
        parts.push(bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, RAIL - 0.2, RAIL + 1.4));
        parts.push(bx(x - 2.0, x + 2.0, y - 0.7, y + 0.7, RAIL + 0.9, RAIL + 2.0));
    }
    union(&parts)
}

/// The low cabin with what stands in it.
fn cabin(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pane = |u: f64| window(u, 5.0, 4.4, 4.4, false);
    let faces: [(&str, Vec<Opening>); 4] = [
        ("front", vec![pane(-4.4), pane(4.4)]),
        ("back", vec![pane(-4.4), pane(4.4)]),
        ("left", vec![pane(-5.4), pane(5.4)]),
        ("right", vec![doorway(0.0, 0.3, 7.0, 10.6, "")]),
    ];
    let r = cfg.r_haft(0.8);
    let z = DK - 0.1;
    union(&[
        walls(cfg, CL, CW, CH, &faces, "plank", rng, 0.0, 0.0, T, -1.0).translate(CX, 0.0, C0),
        // bunk across the after end
        bed(-19.2, -14.0, -8.7, 3.4, DK),
        chest(cfg, -16.6, 6.6, DK, -90.0, 4.0, 3.4, 2.6),
        // stove with its pipe
        cyl(-8.0, 6.3, z, 1.8, 4.6, cfg.seg(24)),
        cyl(-8.0, 6.3, DK + 4.3, 2.1, 0.8, cfg.seg(24)),
        cyl(-8.0, 6.3, DK + 4.5, r, 4.4, 16),
        table(cfg, -11.6, -7.0, -8.4, -4.4, z, 5.4),
        bottle(cfg, -9.0, -6.4, DK + 5.25, 0.8, 2.6),
        stool(cfg, -9.4, -1.6, DK, 3.4, 1.4),
    ])
}

/// Flat roof of planks with a lip. It is 25.4 x 26.4 mm, room for one base, and prints upside down.
fn roof() -> Manifold {
    let (z, t) = (C0 + CH, 2.3);
    let (x0, x1, y) = (CX - 12.7, CX + 12.7, 13.2);
    let seams: Vec<Manifold> = arange(-y + 3.3, y - 1.0, 3.3).into_iter().map(|a| bx(x0 - 1.0, x1 + 1.0, a - 0.17, a + 0.17, z + t - 0.35, z + t + 1.0)).collect();
    let mut plate = diff(&bx(x0, x1, -y, y, z, z + t), &seams);
    // ends of the roof beams along both sides
    for x in arange(x0 + 2.2, x1 - 1.0, 5.25) {
        for s in [-1.0, 1.0] {
            plate = &plate + &bx(x - 0.8, x + 0.8, s * y - 0.45, s * y + 0.45, z, z + 1.4);
        }
    }
    union(&[plate, lip_frame(CL, CW, 0.0, 2.6, T, 1.6, 0.0).translate(CX, 0.0, z + 0.05)])
}

/// Steering sweep on the quarter toward the river, between two thole pins; and a setting pole with an iron shoe on each gunwale.
fn sweep_and_poles(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.85, 0.95);
    let (a, b) = (v(-42.6, 5.6, 21.5), v(-48.4, 18.4, 4.5));
    let on = |t: f64| a + (b - a) * t;
    let pin = |t: f64, side: f64| {
        let p = on(t);
        cyl(p[0] + side * 1.5, p[1] + side * 0.7, RAIL - 0.6, cfg.pick(0.55, 0.65), 3.6, 16)
    };
    // the blade stands on edge in the water
    let blade = |t: f64, half: f64| {
        let p = on(t);
        sphere(cfg.pick(0.55, 0.65), 16).scale(1.0, 1.0, half / cfg.pick(0.55, 0.65)).translate(p[0], p[1], p[2])
    };
    // where the sweep crosses the gunwale
    let rest = (B / 2.0 - 2.1 - a[1]) / (b[1] - a[1]);
    let p = on(rest);
    let mut parts = vec![
        rod(a, b, r, cfg.seg(16)),
        sphere(r * 1.25, cfg.seg(16)).translate(a[0], a[1], a[2]),
        hull(&[blade(0.72, 1.1), blade(0.86, 2.2), blade(1.0, 2.2)]),
        // block under the sweep
        bx(p[0] - 1.6, p[0] + 1.6, p[1] - 0.8, p[1] + 0.8, RAIL - 0.4, p[2] - 0.2),
        pin(rest, 1.0),
        pin(rest, -1.0),
    ];
    let pole = cfg.pick(0.75, 0.85);
    for (s, x0, x1) in [(1.0, -25.0, 26.0), (-1.0, -24.0, 27.0)] {
        let (y, z) = (s * (B / 2.0 - 0.7), RAIL + pole - 0.3);
        parts.push(cyl_x(y, z, pole, x0, x1, cfg.seg(16)));
        parts.push(cyl_x(y, z, pole + 0.3, x1 - 3.0, x1 - 0.6, cfg.seg(16)));
        parts.push(sphere(pole + 0.35, cfg.seg(16)).translate(x0, y, z));
    }
    union(&parts)
}

/// The bank with the mooring posts, the gangplank and the cargo that waits.
fn landing(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = LAND - 0.4;
    let (post, line) = (17.4, LAND + 5.4);
    let plank = hull(&[bx(3.4, 10.4, 8.6, 9.2, RAIL - 0.2, RAIL + 1.1), bx(3.4, 10.4, 21.2, 21.8, LAND - 0.7, LAND + 0.7)]);
    // cleats across it
    let slope = (RAIL + 1.1 - LAND - 0.7) / 12.6;
    let cleats: Vec<Manifold> =
        [11.0, 13.6, 16.2, 18.8].map(|y| bx(3.8, 10.0, y - 0.45, y + 0.45, 4.0, 5.0).translate(0.0, 0.0, RAIL + 1.1 - slope * (y - 8.6) - 4.4)).to_vec();
    union(&[
        bank(cfg, [-50.6, 50.6, 8.4, 25.2], LAND, 7.0, 1522),
        plank,
        union(&cleats),
        mooring_post(cfg, -37.0, post, LAND + 9.0),
        mooring_post(cfg, 36.0, post, LAND + 9.0),
        gull(cfg).rotate(0.0, 0.0, 30.0).translate(36.0, post, LAND + 10.4),
        // the cleats of the boat lie at x = -30 and 28 here, at y = 9.9
        mooring_line(cfg, [-36.0, post - 1.2, line], [-30.6, 10.0, RAIL + 1.4], 0.8),
        mooring_line(cfg, [35.0, post - 1.2, line], [28.6, 10.0, RAIL + 1.4], 0.8),
        bale(cfg, 7.0, 5.0, 4.2).translate(-27.0, 20.8, z),
        bale(cfg, 7.0, 5.0, 4.2).rotate(0.0, 0.0, 6.0).translate(-18.8, 21.0, z),
        bale(cfg, 6.2, 4.6, 3.8).rotate(0.0, 0.0, -5.0).translate(-22.8, 20.9, z + 4.1),
        tapped_cask(cfg, 2.6, 6.4).translate(-9.0, 20.4, z),
        crate_box(cfg, 16.4, 21.0, z, 5.0, 8.0),
        crate_box(cfg, 16.6, 21.0, z + 4.2, 3.8, -12.0),
        sack(cfg, 23.0, 21.6, LAND - 0.25, 10.0, 5.0, 3.2, 2.4),
        sack(cfg, 23.4, 18.4, LAND - 0.25, -6.0, 5.0, 3.2, 2.4),
        jar(cfg, 29.4, 21.6, z, 1.5, 5.0, false),
        jar(cfg, 32.8, 22.0, z, 1.5, 5.0, false),
        barrel(cfg, 42.4, 20.6, z, 2.3, 5.4),
        coil(cfg, -43.8, 20.6, z, 2.6, 3),
        rat(cfg, -13.4, 17.0, LAND - 0.1, 15.0, 0.9),
        reeds(cfg, 44.6, 12.6, 5, rng, 2.2, 1.6, [7.0, 11.0]),
        reeds(cfg, -44.6, 12.8, 4, rng, 2.2, 1.4, [6.0, 10.0]),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1522);
    let rng = &mut rng;
    let boat = union(&[boat_hull(cfg), cabin(cfg, rng), sweep_and_poles(cfg)]);
    // the round of the bow is the pile that throws the wave
    let river = water(cfg, 4.0, 2.0, &[[-L / 2.0 + 0.55 * B, YB, 0.55 * B - 1.0]], 1522);
    filled(vec![("boat", union(&[river, landing(cfg, rng), afloat(&boat)])), ("roof", afloat(&roof()))])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
