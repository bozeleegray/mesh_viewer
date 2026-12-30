//! Boatyard (#1524), 3x2, where river boats are built and mended. Three ways run down the bank into the river; across them
//! stands a boat on its cradle, to be launched sideways: planked to the gunwale at the stern, to half height amidships, and only
//! frames toward the bow. On the right an open shed on four posts shelters a steam box with its boiler, and a pair of trestles
//! with planks on them; its roof lifts off. Behind the boat lie a stack of sawn timber and a pile of logs. A pitch pot warms in
//! front of the shed beside the sign of the yard. Pieces: yard and roof.
use crate::geom::v;
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::coast::log_pile;
use crate::kits::swamp::{barrel, hearth};
use crate::kits::underdark::filled;
use crate::kits::village::{T, arange, bx, cyl, cyl_y, diff, hull, prism, rod, sphere, union};
use crate::kits::village_props::ladder;
use crate::kits::village_walls::{gable_roof, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LAND: f64 = 6.0;
/// The boat: length, beam, middle, keel and gunwale.
const L: f64 = 45.0;
const B: f64 = 17.0;
const HX: f64 = -14.6;
const HY: f64 = -1.0;
const KEEL: f64 = 9.0;
const RAIL: f64 = 21.6;
/// The ways, and where the cradle stands.
const WAYS: [f64; 3] = [-29.0, -15.0, -1.0];
/// Shed: middle, size and height of its posts and plates.
const SX: f64 = 23.4;
const SY: f64 = 11.4;
const SW: f64 = 26.0;
const SD: f64 = 24.0;
const SH: f64 = 34.0;

/// Top of the ways at y: 8.2 mm behind, 3 mm at the foot, which lies just above the river.
fn way(y: f64) -> f64 {
    8.2 - (11.0 - y) * 5.2 / 35.5
}

fn slip(cfg: &Cfg) -> Manifold {
    let mut parts = Vec::new();
    for x in WAYS {
        parts.push(prism(&[[-24.5, 0.5], [11.0, 0.5], [11.0, way(11.0)], [-24.5, way(-24.5)]], x - 1.2, x + 1.2));
    }
    // sleepers, notched under the ways
    for y in [-22.5, -17.0, -11.5, 5.0, 9.6] {
        parts.push(bx(-33.0, 3.0, y - 1.0, y + 1.0, 0.5, way(y) - 0.9));
    }
    // cradle: a block on each way, and a chock under the turn of the hull on both sides
    let half = |z: f64| B / 2.0 * (0.8 + 0.2 * (z - KEEL) / (RAIL - KEEL));
    for x in WAYS {
        parts.push(bx(x - 1.6, x + 1.6, HY - 8.6, HY + 8.6, 4.6, KEEL + 0.3));
        for s in [-1.0, 1.0] {
            let foot = [HY + s * 6.2, HY + s * 8.6];
            let head = [HY + s * (half(14.0) - 0.4), HY + s * (half(14.0) + 0.9)];
            parts.push(hull(&[
                bx(x - 1.1, x + 1.1, foot[0].min(foot[1]), foot[0].max(foot[1]), KEEL, KEEL + 0.3),
                bx(x - 0.8, x + 0.8, head[0].min(head[1]), head[0].max(head[1]), 13.8, 14.0),
            ]));
        }
    }
    // two rollers wait on the ways
    for y in [-14.4, 8.0] {
        let r = cfg.pick(1.0, 1.1);
        parts.push(cyl(0.0, 0.0, -34.0, r, 38.0, cfg.seg(20)).rotate(0.0, 90.0, 0.0).translate(0.0, y, way(y) + r - 0.25));
    }
    union(&parts)
}

/// The boat in frame.
fn hull_in_frame(cfg: &Cfg) -> Manifold {
    let skin = cfg.pick(1.2, 1.4);
    let body = |off: f64| boat_body(L, B, KEEL, RAIL, off);
    let slab = |x0: f64, x1: f64, z0: f64, z1: f64| bx(x0, x1, -20.0, 20.0, z0, z1);
    let shell = &body(0.0) - &body(skin);
    let joints: Vec<Manifold> = [11.5, 14.0, 16.5, 19.0].map(|z| &slab(-40.0, 40.0, z - 0.19, z + 0.19) - &body(0.35)).to_vec();
    // how far the planking has come: each strake ends on a frame
    let done = union(&[
        slab(-40.0, -9.0, 0.0, 30.0),
        slab(-9.5, -0.6, 0.0, 19.0),
        slab(-1.0, 7.8, 0.0, 16.5),
        slab(7.0, 40.0, 0.0, 14.0),
    ]);
    let mut parts = vec![&diff(&shell, &joints) ^ &done];
    let ribs = &(&body(0.2) - &body(skin + cfg.pick(1.3, 1.4))) ^ &slab(-40.0, 40.0, KEEL, RAIL);
    for x in arange(-18.6, 19.0, 4.2) {
        parts.push(&ribs ^ &slab(x - 0.75, x + 0.75, 0.0, 40.0));
    }
    // the gunwale already runs round and holds the heads of the frames
    parts.push(&(&body(0.0) - &body(skin + 0.8)) ^ &slab(-40.0, 40.0, RAIL - 1.5, RAIL));
    // keelson, stem and sternpost
    parts.push(bx(-20.0, 20.0, -1.0, 1.0, KEEL + 0.4, KEEL + 2.6));
    let r = cfg.pick(0.9, 1.0);
    parts.push(rod(v(20.6, 0.0, KEEL + 1.0), v(22.6, 0.0, RAIL + 2.6), r, cfg.seg(16)));
    parts.push(sphere(r, cfg.seg(16)).translate(22.6, 0.0, RAIL + 2.6));
    parts.push(rod(v(-20.8, 0.0, KEEL + 1.0), v(-22.0, 0.0, RAIL + 2.0), r, cfg.seg(16)));
    // two thwarts
    for x in [-12.3, -3.9] {
        parts.push(&bx(x - 1.0, x + 1.0, -9.0, 9.0, RAIL - 2.6, RAIL - 1.3) ^ &body(0.6));
    }
    union(&parts).translate(HX, HY, 0.0)
}

/// Sawn timber in layers along X, on bearers and with sticks between the layers.
fn timber(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], layers: usize) -> Manifold {
    let (gap, xs) = (cfg.pick(0.45, 0.7), [x0 + 1.6, (x0 + x1) / 2.0, x1 - 1.6]);
    let n = ((y1 - y0 + gap) / (2.0 + gap)).floor() as usize;
    let wide = (y1 - y0 + gap) / n as f64;
    let mut parts: Vec<Manifold> = xs.map(|x| bx(x - 0.9, x + 0.9, y0 - 0.4, y1 + 0.4, LAND - 0.5, LAND + 1.3)).to_vec();
    for k in 0..layers {
        let z = LAND + 1.2 + 2.0 * k as f64;
        for i in 0..n {
            let (a, short) = (y0 + i as f64 * wide, [0.0, 0.9, 0.4][(i + 2 * k) % 3]);
            parts.push(bx(x0 + short, x1 - 0.9 + short, a, a + wide - gap, z, z + 1.2));
        }
        if k + 1 < layers {
            parts.extend(xs.map(|x| bx(x - 0.7, x + 0.7, y0 - 0.2, y1 + 0.2, z + 1.1, z + 2.1)));
        }
    }
    union(&parts)
}

/// Trestle: a beam along Y, `l` long, on four splayed legs, its top `h` above z = 0.
fn trestle(cfg: &Cfg, l: f64, h: f64) -> Manifold {
    let r = cfg.pick(0.7, 0.8);
    let mut parts = vec![bx(-0.9, 0.9, -l / 2.0, l / 2.0, h - 1.7, h)];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let y = sy * (l / 2.0 - 1.1);
            parts.push(rod(v(sx * 2.0, y, -0.2), v(sx * 0.2, y, h - 1.0), r, cfg.seg(16)));
        }
    }
    union(&parts)
}

/// Boiler on a stone firebox, the steam box it feeds on two trestles, planks on trestles for the next strake.
fn works(cfg: &Cfg) -> Manifold {
    let z = LAND - 0.4;
    let (bx0, by) = (16.0, 18.4);
    let block = bx(bx0 - 2.9, bx0 + 2.9, by - 2.9, by + 2.9, z, LAND + 5.4);
    let mouth = union(&[
        bx(bx0 - 1.2, bx0 + 1.2, by - 4.0, by - 0.4, LAND - 0.2, LAND + 2.2),
        cyl_y(bx0, LAND + 2.2, 1.2, by - 4.0, by - 0.4, cfg.seg(20)),
    ]);
    let mut joints: Vec<Manifold> = [1.8, 3.6]
        .map(|h| &bx(0.0, 30.0, 10.0, 25.0, LAND + h - 0.18, LAND + h + 0.18) - &bx(bx0 - 2.6, bx0 + 2.6, by - 2.6, by + 2.6, 0.0, 30.0))
        .to_vec();
    joints.push(mouth);
    let mut parts = vec![
        diff(&block, &joints),
        sphere(1.0, 16).scale(1.0, 0.8, 0.8).translate(bx0, by - 1.6, LAND + 0.1),
        cyl(bx0, by, LAND + 5.2, 2.5, 5.4, cfg.seg(32)),
        sphere(2.5, cfg.seg(32)).scale(1.0, 1.0, 0.5).translate(bx0, by, LAND + 10.6),
        cyl(bx0, by, LAND + 6.4, 2.8, 1.0, cfg.seg(32)),
        cyl(bx0, by, LAND + 9.2, 2.8, 1.0, cfg.seg(32)),
        cyl(bx0, by, LAND + 11.0, 1.0, 8.4, cfg.seg(20)),
        cyl(bx0, by, LAND + 19.2, 1.5, 1.1, cfg.seg(20)),
    ];
    // the steam box, its door at the right end
    let (x0, x1, y0, y1, zb) = (20.6, 33.4, by - 2.3, by + 2.3, LAND + 7.0);
    let seams: Vec<Manifold> = [1.6, 3.2].map(|h| bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y0 + 0.3, zb + h - 0.17, zb + h + 0.17)).to_vec();
    parts.push(diff(&bx(x0, x1, y0, y1, zb, zb + 4.8), &seams));
    for x in [22.6, 27.0, 31.4] {
        parts.push(bx(x - 0.55, x + 0.55, y0 - 0.35, y1 + 0.35, zb - 0.35, zb + 5.15));
    }
    parts.push(bx(x1 - 0.1, x1 + 0.7, y0 + 0.4, y1 - 0.4, zb + 0.4, zb + 4.4));
    parts.push(rod(v(bx0 + 2.0, by, LAND + 8.4), v(x0 + 0.4, by, zb + 2.6), cfg.pick(0.7, 0.8), cfg.seg(16)));
    for x in [23.6, 30.6] {
        parts.push(trestle(cfg, 5.0, 7.4).translate(x, by, LAND - 0.2));
    }
    // planks for the next strake
    for x in [16.6, 30.0] {
        parts.push(trestle(cfg, 7.4, 7.2).translate(x, 5.0, LAND - 0.2));
    }
    for (k, y) in [2.6, 5.0, 7.4].into_iter().enumerate() {
        let e = [0.0, -0.7, 0.5][k];
        parts.push(bx(13.4 + e, 33.0 + e, y - 1.0, y + 1.0, LAND + 6.9, LAND + 8.1));
    }
    // an adze on them
    let r = cfg.pick(0.55, 0.65);
    parts.push(rod(v(20.0, 3.4, LAND + 8.4), v(26.4, 6.6, LAND + 8.4), r, 12));
    parts.push(hull(&[bx(25.6, 27.2, 5.8, 7.4, LAND + 8.0, LAND + 9.0), bx(27.4, 28.2, 4.6, 5.8, LAND + 8.0, LAND + 8.6)]));
    union(&parts)
}

/// Four posts with knee braces under a frame of plates, T wide, that takes the lip of the roof.
fn shed(cfg: &Cfg) -> Manifold {
    let top = LAND + SH;
    let p = 1.3;
    let mut parts = vec![&shell(SW, SD, SH, T, -1.0, 0.0).translate(SX, SY, LAND) ^ &bx(0.0, 60.0, -30.0, 30.0, top - 3.4, top)];
    let b = cfg.pick(0.75, 0.85);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (SX + sx * (SW / 2.0 - p), SY + sy * (SD / 2.0 - p));
            parts.push(bx(x - p, x + p, y - p, y + p, LAND - 1.0, top - 1.0));
            parts.push(bx(x - p - 0.5, x + p + 0.5, y - p - 0.5, y + p + 0.5, LAND - 1.0, LAND + 1.4));
            // knees along both plates
            let knee = |ux: f64, uy: f64| {
                let at = |d: f64, z: f64| bx(x + ux * d - b, x + ux * d + b, y + uy * d - b, y + uy * d + b, z, z + 0.5);
                hull(&[at(0.4, top - 10.6), at(0.4, top - 9.0), at(6.4, top - 3.5), at(7.6, top - 3.5)])
            };
            parts.push(knee(-sx, 0.0));
            parts.push(knee(0.0, -sy));
        }
    }
    union(&parts)
}

/// The sign of the yard on two posts in the ground.
fn yard_sign(cfg: &Cfg) -> Manifold {
    let mut parts = vec![trade_sign(cfg, 14.0, 7.6, Emblem::Boat).translate(0.0, 0.0, 13.0)];
    for x in [-5.4, 5.4] {
        parts.push(bx(x - 0.9, x + 0.9, -0.2, 1.6, -1.0, 21.6));
        parts.push(bx(x - 1.3, x + 1.3, -0.6, 2.0, 21.4, 22.6));
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1524);
    let rng = &mut rng;
    let yard = union(&[
        water(cfg, 3.0, 2.0, &[[-29.0, -23.6, 1.6], [-15.0, -23.6, 1.6], [-1.0, -23.6, 1.6]], 1524),
        bank(cfg, [-37.9, 37.9, -19.0, 25.2], LAND, 11.0, 1524),
        slip(cfg),
        hull_in_frame(cfg),
        // a ladder to climb aboard
        ladder(cfg, [-24.0, 12.0, LAND - 0.3], [-24.0, 7.7, RAIL + 0.6], 4.2, 4, 0.65, 0.55, 1.5),
        timber(cfg, [-36.4, -13.0, 15.0, 23.8], 4),
        log_pile(cfg, -9.4, 6.4, 13.0, 24.0, LAND - 0.1, 3, rng),
        shed(cfg),
        works(cfg),
        yard_sign(cfg).translate(29.0, -7.6, LAND),
        hearth(cfg, 14.6, -6.6, 2.9, 9, true).translate(0.0, 0.0, LAND - 0.3),
        barrel(cfg, 20.4, -7.4, LAND - 0.4, 2.1, 5.0),
        rat(cfg, 9.6, 6.6, LAND - 0.1, 70.0, 0.9),
    ]);
    let (roof, _) = gable_roof(cfg, SW, SD, LAND + SH, rng, 45.0, "shingle", 1.6, 1.4, T, "plank", None, None, 2.8, Some(3.6));
    filled(vec![("yard", yard), ("roof", roof.translate(SX, SY, 0.0))])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
