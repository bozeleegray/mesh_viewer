//! Leaf Bridge (#1601), 3x1: five giant leaves, each lying over the next, carried across a stream by two stalks. Their veins are the
//! ribs underneath. The railings are tendrils that end in coils, tied by a creeper. Below, a mouse passes in a nutshell.
//! Pieces: bridge, clip (for the joint to the next tile).
use crate::geom::{linspace, rot, smoothstep, v, V3};
use crate::kits::fey::creeper;
use crate::kits::fey_garden::{cane, lily_pad, tendril};
use crate::kits::folk::{mouse, Local};
use crate::kits::forest;
use crate::kits::underdark::{filled, rock};
use crate::kits::village::{bx, diff, relief_slab, section, sphere, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half the plate.
const HALF: [f64; 2] = [37.9, 12.5];
/// Deck at the ends, and how far it rises to the middle.
const END: f64 = 8.0;
const RISE: f64 = 7.0;
/// The deck is level beyond this distance from the middle.
const FLAT: f64 = 28.0;
/// The hollow under the deck reaches this far, the stream a little less.
const BANK: f64 = 26.4;
const STREAM: f64 = 21.0;
const WATER: f64 = 1.3;
/// Thickness of a leaf without its ribs, length of a leaf, and how far a tip stands over the next leaf.
const THICK: f64 = 2.2;
const LEAF: f64 = 14.0;
const STEP: f64 = 0.8;
/// Axis of the railings, and their radius.
const RAIL: f64 = 11.4;
const TWIG: f64 = 0.75;
/// Joint of the ends: depth, width of the bar, radius of its heads, reach.
const JOINT: [f64; 4] = [2.0, 3.0, 2.6, 5.5];

/// The deck without the relief of its leaves.
fn deck(x: f64) -> f64 {
    let t = (x.abs() / FLAT).min(1.0);
    END + 0.5 * RISE * (1.0 + (PI * t).cos())
}

/// 1 where the leaves lie, 0 on the level landings.
fn leafy(x: f64) -> f64 {
    1.0 - smoothstep(FLAT - 5.0, FLAT - 0.5, x.abs())
}

/// Bump of width 2 and height 1.
fn bump(t: f64) -> f64 {
    (1.0 - t * t).max(0.0)
}

/// Distance to the nearest side vein; they run from the midrib outward and toward the tip (+X).
fn vein(x: f64, y: f64, pitch: f64) -> f64 {
    let q = (x - 0.9 * y.abs()).rem_euclid(pitch);
    q.min(pitch - q) * 0.74
}

/// Top of the deck: every leaf rises to its pointed tip, with raised veins.
fn upper(cfg: &Cfg, x: f64, y: f64) -> f64 {
    let along = ((x + 0.045 * y * y + 2.5 * LEAF) / LEAF).rem_euclid(1.0);
    let w = cfg.pick(0.5, 0.7);
    let veins = (0.45 * bump(y / (1.6 * w))).max(0.35 * bump(vein(x, y, 0.32 * LEAF) / w));
    deck(x) + leafy(x) * (STEP * (along - 0.5) + veins)
}

/// Underside of the deck with the veins as ribs.
fn lower(x: f64, y: f64) -> f64 {
    let rib = (2.0 * bump(y / 2.0)).max(1.3 * bump(vein(x, y, 0.64 * LEAF) / 1.2));
    deck(x) - THICK - 0.5 * STEP * leafy(x) - rib
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1601);
    let [hx, hy] = HALF;
    let step = cfg.vox(0.25);
    let grid = |h: f64| linspace(-h, h, (2.0 * h / step).ceil() as usize + 1).collect::<Vec<f64>>();
    let top = relief_slab(&grid(hx), &grid(hy), 0.0, |x, y| upper(cfg, x, y));
    let hollow = relief_slab(&grid(BANK), &grid(hy + 0.5), -1.0, lower);
    let mut parts = vec![&diff(&top, &[hollow]) ^ &outline(), stream(cfg, &grid(hx), &grid(hy))];
    for s in [-1.0, 1.0] {
        // a stalk from bank to bank under either half of the leaves
        let stalk = [-1.0, -0.68, -0.32, 0.0, 0.32, 0.68, 1.0].map(|t| {
            let x = t * (BANK + 0.6);
            v(x, s * 6.4, deck(x) - THICK - 1.1 - 3.0 * smoothstep(0.68, 1.0, f64::abs(t)))
        });
        parts.push(cane(cfg, &stalk, 1.6));
        parts.push(railing(cfg, s, &mut rng));
    }
    parts.extend(under(cfg, &mut rng));
    let all = &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 60.0);
    let [depth, w, r, reach] = JOINT;
    let edge = hx + 0.2;
    let bridge = diff(&all, &[dogbone_socket(cfg, [edge, 0.0, 0.0], END, depth, w, r, reach), dogbone_socket(cfg, [-edge, 0.0, 180.0], END, depth, w, r, reach)]);
    // the clip lies across the left landing
    let clip = dogbone_clip(cfg, -33.4, 0.0, END + 0.01, 90.0, depth, w, r, reach);
    filled(vec![("bridge", bridge), ("clip", clip)])
}

/// Outline of the deck from above: straight at the landings, waved where the leaves are.
fn outline() -> Manifold {
    let edge = |x: f64| {
        let q = ((x + 2.5 * LEAF) / LEAF).rem_euclid(1.0);
        HALF[1] - 0.1 - 0.5 * leafy(x) * (2.0 * q - 1.0).powi(2)
    };
    let xs: Vec<f64> = linspace(-HALF[0], HALF[0], 153).collect();
    let mut p: Vec<[f64; 2]> = xs.iter().map(|&x| [x, -edge(x)]).collect();
    p.extend(xs.iter().rev().map(|&x| [x, edge(x)]));
    Manifold::extrude(&section(&p), 40.0)
}

/// Bed of the stream, which flows along Y between two mossy banks.
fn stream(cfg: &Cfg, xs: &[f64], ys: &[f64]) -> Manifold {
    let (lines, bend) = (Noise2::new(cfg.pick(1.5, 2.2), 1601), Noise2::new(6.0, 1602));
    let high = cfg.pick(0.3, 0.45);
    relief_slab(xs, ys, 0.0, |x, y| {
        // the crests lie where the noise crosses zero; it is stretched along the current
        let n = lines.at(x + 0.8 * bend.at(x + 60.0, y + 60.0) + 60.0, 0.22 * y + 60.0);
        let shore = STREAM + 1.1 * bend.at(30.0 + x.signum(), y + 60.0);
        let bank = smoothstep(shore - 0.4, shore + 1.6, x.abs());
        WATER + high * bump(n / 0.22) * (1.0 - bank) + 0.9 * bank
    })
}

/// Railing on the side s: tendrils with coils to the left and right in turn, tied by a creeper that ends in the deck.
fn railing(cfg: &Cfg, s: f64, rng: &mut Rng) -> Manifold {
    let y = s * RAIL;
    let r = cfg.pick(TWIG, 0.8);
    let mut out: Vec<Manifold> = (0..7)
        .map(|k| {
            let x = -24.0 + 8.0 * k as f64;
            tendril(cfg, v(x, y, deck(x) - 0.9), if k % 2 == 0 { 9.4 } else { 8.2 }, if k % 2 == 0 { 1.0 } else { -1.0 }, 2.2, r)
        })
        .collect();
    let mut pts = vec![v(-30.0, y, END - 0.4), v(-27.6, y, END + 2.6)];
    pts.extend((0..13).map(|k| -24.0 + 4.0 * k as f64).enumerate().map(|(k, x)| v(x, y, deck(x) + if k % 2 == 0 { 3.9 } else { 4.7 })));
    pts.extend([v(27.6, y, END + 2.6), v(30.0, y, END - 0.4)]);
    out.push(cane(cfg, &pts, r));
    // leaves on its outer side
    let line: Vec<(V3, V3)> = pts[2..15].iter().map(|&p| (p + v(0.0, 0.3 * s, 0.0), v(0.0, 0.35 * s, 1.0).unit())).collect();
    out.push(creeper(cfg, &line, rng, 3, 2.3));
    // no leaf reaches into the way
    let y = [s * (RAIL - r), s * 14.0];
    &union(&out) ^ &bx(-HALF[0], HALF[0], y[0].min(y[1]), y[0].max(y[1]), 0.0, 40.0)
}

/// What is under the bridge: rocks, lily pads, the mouse in its boat.
fn under(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for [x, y, a, b, h] in [[-20.0, -9.4, 2.4, 1.8, 2.4], [-22.0, 8.6, 2.6, 2.0, 2.8], [21.0, -7.8, 2.6, 2.0, 2.6], [19.8, 9.6, 2.0, 1.7, 2.0], [12.0, 7.6, 1.6, 1.3, 1.6]] {
        out.push(forest::rock(cfg, x, y, WATER - 0.4, a, b, h, rng, 40.0 * x));
    }
    for [x, y, r, a] in [[-11.6, -8.4, 2.8, 30.0], [-14.6, 6.6, 2.2, 200.0], [11.6, -9.4, 2.0, 120.0]] {
        out.push(lily_pad(cfg, x, y, WATER, r, a).0);
    }
    let shell = |q: f64, z: f64| sphere(1.0, cfg.seg(36)).scale(2.5 - q, 3.3 - q, 2.2 - q).translate(0.0, 0.0, z);
    let t = cfg.pick(0.7, 0.9);
    let hull = diff(&(&shell(0.0, 2.0) ^ &bx(-4.0, 4.0, -4.0, 4.0, 0.0, 2.2)), &[&shell(t, 2.0) ^ &bx(-4.0, 4.0, -4.0, 4.0, 0.9, 9.0)]);
    out.push(hull.translate(1.5, -8.4, WATER - 0.5));
    let l = Local(v(1.5, -8.2, WATER + 0.35), rot(0.0, 0.0, 10.0), 1.35);
    out.push(rock(cfg, &mouse(cfg, &l, &[[0.2, 0.7, 0.3], [0.8, 1.0, 0.4], [0.9, 0.2, 0.5]]), 0.13));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The way over is 20 mm wide, the landings are level for the joint, no leaf is thinner than 1.5 mm, and the mouse has room.
    #[test]
    fn the_deck_fits() {
        for fdm in [false, true] {
            let cfg = &Cfg { fdm, ..Cfg::default() };
            assert!(2.0 * (RAIL - cfg.pick(TWIG, 0.8)) >= 20.0);
            for x in linspace(-HALF[0], HALF[0], 300) {
                for y in linspace(-12.0, 12.0, 60) {
                    let z = upper(cfg, x, y);
                    assert!(x.abs() < FLAT || (z - END).abs() < 1e-9, "{x} {y}");
                    assert!(z - lower(x, y) > 1.5, "{x} {y}");
                    assert!(x.abs() > 6.0 || lower(x, y) > WATER + 6.0, "{x} {y}");
                }
            }
        }
        assert!(33.4 - JOINT[2] > FLAT, "the clip lies on the level landing");
    }
}
