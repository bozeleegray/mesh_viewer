//! Fish Weir (#1537), 2x2. Two woven fences make a V in the side channel, its mouth against the current, and lead the fish into a
//! trap basket at the point. A plank walk on piles goes out to it over the water. On the bank stands a small hut of wattle with
//! split fish on poles under a thatched roof that lifts off, and beside it a rack with more of them. A heron on the last stake of
//! the weir has helped itself: the fish across its bill is wider than its throat. Pieces: weir, roof.
use crate::geom::{rot, v};
use crate::kits::coast::{egg, hanging_fish};
use crate::kits::place::Local;
use crate::kits::river::*;
use crate::kits::swamp::{basket, coil, reeds, trap, wattle_texture};
use crate::kits::underdark::filled;
use crate::kits::village::{T, bx, cone, cyl, cyl_x, diff, hull, on_face, rod, union};
use crate::kits::village_walls::{gable_roof, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Level of the bank.
const LAND: f64 = 6.0;
/// Hut: middle, size, foot and height of its walls.
const HX: f64 = -13.0;
const HY: f64 = 15.4;
const W: f64 = 21.0;
const D: f64 = 17.0;
const Z0: f64 = LAND - 1.0;
const H: f64 = 36.0;
/// Its open front: half width, head.
const OPEN: f64 = 7.0;
const HEAD: f64 = 32.4;
/// Point of the weir, and the height of the fences.
const PX: f64 = 7.6;
const PY: f64 = -10.2;
const TOP: f64 = 8.4;
/// Walk: sides, front end and top. It leads over the tail of the trap.
const WALK: [f64; 3] = [14.2, 23.8, -17.0];
const WZ: f64 = 11.0;

/// The two fences, and the stake with the heron.
fn fences(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gap = 2.7;
    let perch = [-9.0, -17.7];
    let bird = Local::new(v(perch[0], perch[1], 13.2), rot(0.0, 0.0, 200.0), 1.0);
    union(&[
        woven_fence(cfg, [-23.6, -23.2], [PX, PY - gap], 0.8, TOP, rng),
        woven_fence(cfg, [-23.6, 1.6], [PX, PY + gap], 0.8, TOP, rng),
        // a thicker stake holds the first fence in the middle
        cone(perch[0], perch[1], 0.8, 1.7, 1.5, 12.6, cfg.seg(24)),
        heron(cfg, &bird),
    ])
}

/// Fish that swims with the current toward +X, its back and tail out of the water.
fn swimmer(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    let t = cfg.pick(0.5, 0.6);
    let fish = union(&[
        egg(cfg, v(0.0, 0.0, -0.1), v(2.6, 0.95, 1.1)),
        hull(&[bx(-0.9, 0.9, -t, t, 0.4, 0.6), bx(-0.6, 0.0, -t, t, 1.7, 1.8)]),
        hull(&[bx(-2.6, -2.0, -t, t, -0.4, 0.4), bx(-3.9, -3.4, -t, t, -0.4, 1.4)]),
    ]);
    fish.rotate(0.0, 0.0, ang).translate(x, y, WATER)
}

/// Plank walk from the bank out to the point, on four piles with stringers.
fn walk(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0] = WALK;
    let y1 = 7.6;
    let (a, b) = (x0 + 1.2, x1 - 1.2);
    let mut parts = vec![bx(a - 0.8, a + 0.8, y0 + 0.5, y1, WZ - 3.4, WZ - 1.5), bx(b - 0.8, b + 0.8, y0 + 0.5, y1, WZ - 3.4, WZ - 1.5)];
    for y in [y0 + 2.0, -1.6] {
        for x in [a, b] {
            // the piles in front stand higher, to tie a boat to
            let top = if y < -10.0 { WZ + 5.0 } else { WZ - 1.0 };
            parts.push(cone(x, y, 0.6, 1.5, 1.3, top - 0.6, cfg.seg(24)));
        }
    }
    let n = 9;
    let wide = (y1 - y0) / n as f64;
    let g = cfg.pick(0.17, 0.24);
    parts.extend((0..n).map(|k| {
        let y = y0 + k as f64 * wide;
        bx(x0 + rng.uniform(0.0, 0.5), x1 - rng.uniform(0.0, 0.5), y + g, y + wide - g, WZ - 1.7, WZ)
    }));
    // two steps down to the bank
    parts.push(bx(x0 + 0.6, x1 - 0.6, y1 - 0.4, y1 + 2.0, LAND - 2.0, LAND + 3.2));
    parts.push(bx(x0 + 0.6, x1 - 0.6, y1 - 0.4, y1 + 4.2, LAND - 2.0, LAND + 1.6));
    // rope with which the trap is lifted, over the last pile
    parts.push(rod(v(a, y0 + 2.0, WZ + 3.6), v(PX + 3.4, PY, 6.6), cfg.r_haft(0.5), 12));
    parts.push(coil(cfg, x0 + 3.6, -7.0, WZ - 0.1, 2.2, 3));
    union(&parts)
}

/// Walls of wattle between corner posts, open in front, with a smoke hole in either gable wall, and fish on two poles.
fn hut(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![shell(W, D, H, T, -1.0, 0.0)];
    for (face, l) in [("front", W), ("right", D), ("back", W), ("left", D)] {
        parts.push(on_face(&wattle_texture(cfg, l, 1.4, H - 0.2, rng, 2.8), face, W, D));
    }
    let (px, py) = (W / 2.0 - 1.0, D / 2.0 - 1.0);
    for x in [-px, px] {
        for y in [-py, py] {
            parts.push(cyl(x, y, 0.0, 1.5, H, cfg.seg(24)));
        }
    }
    let mut cuts = vec![bx(-OPEN, OPEN, -D, -D / 2.0 + T + 0.5, 1.2, HEAD)];
    for s in [-1.0, 1.0] {
        cuts.push(bx(s * W / 2.0 - 3.0, s * W / 2.0 + 3.0, -2.6, 2.6, 20.0, 24.0));
    }
    let walls = diff(&union(&parts), &cuts);
    let mut out = vec![walls];
    // posts and header of the opening
    let y = -D / 2.0;
    out.extend([-1.0, 1.0].map(|s| cyl(s * (OPEN + 0.6), y - 0.1, 0.0, 1.2, HEAD + 0.6, cfg.seg(24))));
    out.push(cyl_x(y - 0.1, HEAD + 0.6, 1.2, -OPEN - 2.4, OPEN + 2.4, cfg.seg(24)));
    let r = cfg.pick(0.7, 0.8);
    let half = W / 2.0 - T;
    for (y, z, shift) in [(0.6, 30.4, 0.0), (4.2, 32.6, 0.6)] {
        out.push(cyl_x(y, z, r, -half - 0.6, half + 0.6, cfg.seg(16)));
        out.extend((0..4).map(|k| -5.4 + 3.4 * f64::from(k) + shift).map(|x| hanging_fish(cfg, x, y, z, rng.uniform(7.0, 8.4))));
    }
    // a basket of the morning's catch stands in the corner
    out.push(basket(cfg, -4.8, 3.0, 0.6, 2.2, 2.9, 4.2, 3, Some(rng)));
    union(&out).translate(HX, HY, Z0)
}

/// Rack with two poles of split fish on crossed legs, behind the walk.
fn rack(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y) = (0.6, 23.4, 20.0);
    let top = LAND + 21.0;
    let mut parts = Vec::new();
    for x in [x0 + 1.4, x1 - 1.4] {
        for s in [-1.0, 1.0] {
            parts.push(rod(v(x, y + 3.6 * s, LAND - 1.5), v(x, y - 0.9 * s, top + 2.4), 0.8, cfg.seg(16)));
        }
        parts.push(cyl_x(y, top, 1.0, x - 1.2, x + 1.2, cfg.seg(16)));
        parts.push(bx(x - 0.7, x + 0.7, y - 2.4, y + 2.4, LAND + 9.2, LAND + 10.6));
    }
    let r = cfg.pick(0.7, 0.8);
    for (y, z, n, shift) in [(y, top, 5, 0.0), (y, LAND + 10.2, 4, 1.7)] {
        parts.push(cyl_x(y, z, r, x0, x1, cfg.seg(16)));
        parts.extend((0..n).map(|k| 5.2 + 3.4 * f64::from(k) + shift).map(|x| hanging_fish(cfg, x, y, z, rng.uniform(6.8, 8.0))));
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1537);
    let rng = &mut rng;
    let [x0, x1, y0] = WALK;
    let piles = [[x0 + 1.2, y0 + 2.0, 1.4], [x1 - 1.2, y0 + 2.0, 1.4], [-9.0, -17.7, 1.6]];
    let weir = union(&[
        water(cfg, 2.0, 2.0, &piles, 1537),
        bank(cfg, [-25.2, 25.2, 0.4, 25.2], LAND, 6.0, 1538),
        fences(cfg, rng),
        // the trap lies at the point, its mouth in the gap
        trap(cfg, PX + 0.4, PY, 4.4, 11.0, 3.0, 1.0, Some(0.0)),
        swimmer(cfg, -11.0, -8.6, 8.0),
        swimmer(cfg, -3.2, -11.4, -4.0),
        swimmer(cfg, -17.0, -12.6, 14.0),
        walk(cfg, rng),
        hut(cfg, rng),
        rack(cfg, rng),
        // a spare trap stands on the bank, with a basket for the catch
        trap(cfg, 3.0, 11.6, LAND - 0.5, 9.0, 2.9, 1.0, None),
        basket(cfg, 9.2, 12.2, LAND - 0.5, 2.0, 2.7, 3.8, 3, Some(rng)),
        reeds(cfg, 2.2, 3.4, 5, rng, 3.4, 1.2, [7.0, 10.0]),
        egg(cfg, v(21.0, -21.4, WATER), v(2.4, 1.9, 1.5)),
        egg(cfg, v(-21.4, 4.2, LAND - 2.4), v(1.9, 1.6, 1.5)),
    ]);
    let (roof, _) = gable_roof(cfg, W, D, Z0 + H, rng, 45.0, "thatch", 1.2, 1.0, T, "plank", None, None, 2.8, None);
    filled(vec![("weir", weir), ("roof", roof.translate(HX, HY, 0.0))])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
