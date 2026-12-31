//! Goblin Market (#1592), 3x2: a price here is a name, a year or a shadow. Three crooked stalls: bottled voices under a toadstool,
//! masks under a patched cloth, fruit under a folded leaf. Across the aisle a snail pulls the cart, the board names the prices,
//! and shadows that were paid sit in cages. Lanterns hang on creepers from pole to pole and from stall to stall. One piece.
use crate::geom::{rot, v, V3};
use crate::kits::eth::mark;
use crate::kits::fey::{branch, meadow, snail, GROUND};
use crate::kits::fey_garden::tendril;
use crate::kits::fey_trade::{cage, garland, heap, mask, peaked, trader, voice, wheel};
use crate::kits::folk::Local;
use crate::kits::forest::{sack, small_toadstool};
use crate::kits::gothic_props::raven;
use crate::kits::goblin::Mood;
use crate::kits::jungle::leaf;
use crate::kits::underdark::{ball, basket, filled, rock, toadstool};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, hull, rod, union};
use crate::kits::village_base::barrel;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const HALF: [f64; 2] = [37.9, 25.2];
/// Middles of the stalls, and how far each is turned.
const STALLS: [[f64; 2]; 3] = [[-24.6, 2.0], [0.0, -2.2], [24.4, 1.8]];
/// Fronts of the counters, half their width, their height, the depth of a stall.
const FRONT: f64 = 12.3;
const A: f64 = 9.6;
const TOP: f64 = 10.4;
const DEEP: f64 = 12.4;
/// Radius of the fruit in the cart; rows and radius of the fruit in the two heaps on the counter.
const CART_FRUIT: f64 = 0.95;
const COUNTER_FRUIT: [(usize, f64); 2] = [(3, 0.95), (2, 1.3)];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1592);
    let [hx, hy] = HALF;
    let mut keep = vec![[-28.0, -20.0, 7.2], [-14.6, -19.8, 5.4], [2.6, -20.4, 5.0], [-6.6, -20.6, 2.8], [33.6, -20.6, 2.8], [14.0, -19.6, 5.0], [23.4, -20.4, 4.4], [-34.6, -20.0, 3.4]];
    for [x, _] in STALLS {
        keep.extend([[x - 6.0, 18.0, 8.4], [x + 6.0, 18.0, 8.4]]);
    }
    // the trodden aisle stays bare
    keep.extend((-5..=5).map(|k| [7.4 * f64::from(k), -1.2, 9.0]));
    let mut parts = vec![meadow(cfg, 3.0, 2.0, &mut rng, &keep, &[], 6)];
    for (k, [x, turn]) in STALLS.into_iter().enumerate() {
        parts.push(stall(cfg, k, &mut rng).rotate(0.0, 0.0, turn).translate(x, FRONT, 0.0));
    }
    parts.extend(cart(cfg, &mut rng));
    parts.extend(strip(cfg, &mut rng));
    // from stall to stall
    parts.push(garland(cfg, v(-17.5, 15.5, 32.6), v(-8.6, 12.6, 26.6), 0.8, &[0.6], &mut rng));
    parts.push(garland(cfg, v(8.8, 12.0, 26.2), v(17.6, 15.6, 26.8), 1.6, &[0.5], &mut rng));
    let market = &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 60.0);
    filled(vec![("market", market)])
}

/// A stall with its front at y = 0, toward -Y: counter, back wall, trader, wares and roof.
fn stall(cfg: &Cfg, kind: usize, rng: &mut Rng) -> Manifold {
    let g = GROUND - 0.3;
    let grooves: Vec<Manifold> = (-3..=3).map(|k| bx(2.4 * f64::from(k) - 0.18, 2.4 * f64::from(k) + 0.18, -0.2, 0.55, g, TOP)).collect();
    let mut m = vec![
        diff(&bx(-A, A, 0.2, 4.2, g, TOP - 1.0), &grooves),
        hull(&[bx(-A, A, 0.2, 4.4, TOP - 1.6, TOP - 1.5), bx(-A - 0.5, A + 0.5, -0.3, 4.6, TOP - 1.1, TOP)]),
        bx(-A, A, 10.8, DEEP, g, 19.0),
        // the box on which the trader stands
        bx([-8.6, -3.2, -3.4][kind], [-2.6, 3.2, 3.4][kind], 5.4, 10.9, g, 5.2),
    ];
    let mood = [Mood::Stare, Mood::Grin, Mood::Grin][kind];
    let l = Local(v([-5.6, 0.0, 0.2][kind], 7.8, 5.0), rot(0.0, 0.0, [12.0, -6.0, 8.0][kind]), 1.0);
    m.push(rock(cfg, &trader(cfg, &l, mood), 0.14));
    m.push(mark(cfg, kind, 2.4, -0.4, 0.6).translate(0.0, 0.2, 5.6));
    match kind {
        0 => {
            m.push(toadstool(cfg, 0.0, 0.0, GROUND, 21.0, 11.2, Some(2.3), Some(rng), 56).scale(1.0, 0.62, 1.0).translate(-0.4, 5.9, 0.0));
            m.push(bx(1.0, A, 8.6, 11.0, 12.6, 13.8));
            m.push(hull(&[bx(1.0, A, 10.4, 11.0, 10.4, 10.5), bx(1.0, A, 8.6, 11.0, 12.6, 12.7)]));
            for (x, y, z, r, h, k) in [(-8.4, 2.4, TOP, 1.2, 5.6, 1), (0.6, 2.2, TOP, 1.3, 5.2, 2), (4.2, 1.8, TOP, 1.8, 5.0, 0), (8.0, 2.4, TOP, 1.4, 4.6, 2), (3.0, 9.8, 13.8, 1.1, 4.4, 1), (5.6, 9.8, 13.8, 1.1, 3.6, 2), (8.2, 9.8, 13.8, 1.2, 4.0, 0)] {
                m.push(voice(cfg, x, y, z, r, h, k));
            }
            // one voice has got out
            m.push(tendril(cfg, v(8.0, 2.4, TOP + 4.4), 5.6, -1.0, 2.0, cfg.pick(0.6, 0.75)));
        }
        1 => {
            // patched cloth over four crooked posts
            let cloth = [[-11.2, -1.2], [-6.0, 0.4], [0.0, -1.4], [6.4, 0.3], [11.2, -1.0], [10.0, 5.6], [11.2, DEEP], [-11.2, DEEP], [-10.0, 6.0]];
            m.push(peaked(&cloth, 36.0, cfg.pick(1.3, 1.5)));
            for [x, y, dx] in [[-9.0, 1.4, -0.5], [9.0, 1.4, 0.6], [-9.2, 11.4, 0.0], [9.2, 11.4, 0.0]] {
                m.push(chain(&[v(x, y, g), v(x + dx, y, 14.0), v(x, y, 35.0 - x.abs())], &[1.15, 1.0, 1.0], cfg.seg(16)));
            }
            m.push(cyl_y(0.0, 34.0, 1.1, 0.6, DEEP, cfg.seg(20)));
            m.push(bx(-A, A, 10.8, DEEP, 18.0, 25.4));
            let t = cfg.pick(0.5, 0.7);
            for (s, a, y) in [(-1.0, 3.6, 3.4), (-1.0, 7.6, 8.4), (1.0, 5.6, 4.6), (1.0, 3.2, 9.6)] {
                // patches with stitches at their corners
                let p = bx(-1.9, 1.9, -1.7, 1.7, -0.6, t);
                let st = [-1.0, 1.0].map(|q| bx(-0.3 + 1.5 * q, 0.3 + 1.5 * q, -2.3, 2.3, -0.6, t + 0.35));
                m.push(union(&[p, st[0].clone(), st[1].clone()]).rotate(0.0, 45.0 * s, 0.0).translate(s * a, y, 36.0 - a));
            }
            for (x, y, z, k, s) in [(-6.4, 10.8, 15.4, 0, 0.92), (6.4, 10.8, 17.4, 2, 1.05), (0.0, 10.8, 22.4, 1, 0.8), (-6.4, 0.2, 5.4, 2, 0.8), (6.6, 0.2, 5.2, 1, 0.66)] {
                m.push(mask(cfg, k, s).translate(x, y, z));
            }
            // one mask looks up from the counter
            m.push(mask(cfg, 0, 0.72).rotate(-90.0, 0.0, 0.0).translate(-6.0, 1.0, TOP));
            m.push(basket(cfg, 6.4, 2.2, TOP, 1.7, 1.9, None));
        }
        _ => {
            // a giant leaf folded over its rib
            let half = [[0.0, -5.4], [4.0, -2.2], [8.0, 0.4], [11.0, 4.2], [11.4, 8.0], [9.6, 11.2], [7.0, DEEP]];
            let mut plan: Vec<[f64; 2]> = half.to_vec();
            plan.extend(half.iter().rev().filter(|p| p[0] > 0.0).map(|p| [-p[0], p[1]]));
            m.push(peaked(&plan, 35.4, cfg.pick(1.3, 1.5)));
            let r = cfg.pick(0.6, 0.75);
            m.push(rod(v(0.0, -4.6, 35.4), v(0.0, DEEP, 35.4), 0.95, cfg.seg(16)));
            for s in [-1.0, 1.0] {
                for (y, l) in [(9.6, 5.4), (5.4, 8.4), (1.4, 7.6), (-1.8, 4.0)] {
                    m.push(rod(v(0.0, y, 35.4), v(s * l, y - 0.42 * l, 35.4 - l), r, cfg.seg(12)));
                }
            }
            for [x, y, dx] in [[-8.4, 3.4, 0.7], [8.6, 3.4, -0.4], [-8.4, 11.2, 0.0], [8.4, 11.2, 0.0]] {
                m.push(branch(cfg, &[v(x, y, g), v(x + dx, y, 14.0), v(x, y, 34.4 - x.abs())], [1.3, 1.0], 0, 0.0, rng));
            }
            m.push(heap(cfg, -6.0, 2.1, TOP, COUNTER_FRUIT[0].0, COUNTER_FRUIT[0].1));
            m.push(heap(cfg, 6.6, 2.1, TOP, COUNTER_FRUIT[1].0, COUNTER_FRUIT[1].1));
            // on the shelf behind: pots and one more leaf
            m.push(leaf(cfg, v(-5.6, 10.6, 15.0), v(0.0, -1.0, 0.1), v(0.2, 0.0, 1.0), 7.0, 4.4));
            m.push(leaf(cfg, v(5.8, 10.6, 15.0), v(0.0, -1.0, 0.1), v(-0.2, 0.0, 1.0), 7.0, 4.4));
        }
    }
    // crooked: the higher, the farther to one side
    union(&m).transform(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, [0.035, -0.03, 0.02][kind], 0.0, 1.0, -[0.035, -0.03, 0.02][kind] * GROUND, 0.0, 0.0])
}

/// The cart with fruit, bottles and a mask, and the snail that pulls it toward +X.
fn cart(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y) = (-28.0, -20.0);
    let r = 3.7;
    let z = GROUND + r - 0.2;
    let bed = &hull(&[bx(x - 5.0, x + 5.0, y - 2.2, y + 2.2, z - 0.4, z), bx(x - 6.0, x + 6.0, y - 3.4, y + 3.4, z + 4.4, z + 4.6)])
        - &hull(&[bx(x - 4.0, x + 4.0, y - 1.3, y + 1.3, z + 2.4, z + 2.5), bx(x - 4.9, x + 4.9, y - 2.3, y + 2.3, z + 4.6, z + 4.8)]);
    let boards: Vec<Manifold> = (-2..=2).map(|k| x + 2.2 * f64::from(k)).flat_map(|q| [-1.0, 1.0].map(|s| rod(v(q, y + 2.35 * s, z), v(q + 0.2, y + 3.55 * s, z + 4.7), 0.3, 8))).collect();
    let mut m = vec![
        if cfg.fdm { bed } else { diff(&bed, &boards) },
        cyl_y(x, z, 1.0, y - 3.6, y + 3.6, cfg.seg(20)),
        wheel(cfg, x, y - 3.9, z, r, 1.4),
        wheel(cfg, x, y + 3.9, z, r, 1.4),
        // the block under the cart
        bx(x - 1.6, x + 1.6, y - 1.6, y + 1.6, GROUND - 0.3, z),
        heap(cfg, x - 1.8, y, z + 2.4, 3, CART_FRUIT),
        voice(cfg, x + 3.0, y - 0.9, z + 2.4, 1.2, 4.6, 1),
        // at the tail, where no wheel hides it
        tail_mask(cfg, x, y, z),
    ];
    let l = Local(v(-14.4, -19.8, GROUND - 0.1), rot(0.0, 0.0, 90.0), 1.75);
    m.push(rock(cfg, &snail(cfg, &l), 0.14));
    for s in [-1.0, 1.0] {
        let shaft = [[x + 5.0, y + 2.0 * s, z + 1.2], [-19.0, -19.8 + 2.4 * s, z + 0.4], [-14.9, -19.8 + 1.7 * s, z - 0.6]].map(V3);
        m.push(branch(cfg, &shaft, [0.9, 0.8], 0, 0.0, rng));
    }
    m
}

/// Mask at the tail of the cart, whose bed has its middle at (x, y) and its floor at z; it looks to -X.
fn tail_mask(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    mask(cfg, 2, 0.8).rotate(0.0, 0.0, -90.0).translate(x - 5.6, y, z + 2.5)
}

/// The front of the market: two poles with a string of lanterns, the board of prices, cages, a barrel, baskets.
fn strip(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND - 0.3;
    let y = -20.6;
    let mut m = Vec::new();
    for (x, s) in [(-6.6, 1.0), (33.6, -1.0)] {
        m.push(branch(cfg, &[v(x, y, g), v(x - 0.8 * s, y, 12.0), v(x, y, 23.0), v(x + 0.6 * s, y, 31.6)], [1.7, 1.0], 0, 0.0, rng));
        m.push(ball(cfg, x, y, GROUND, 2.6, [1.0, 1.0, 0.5], 24));
        m.push(tendril(cfg, v(x + 0.6 * s, y, 31.0), 5.0, -s, 2.0, 0.8));
        m.push(leaf(cfg, v(x - 0.5 * s, y - 1.0, 14.0), v(0.0, -1.0, 0.3), v(s, 0.0, 0.8), 4.4, 3.0));
        m.push(leaf(cfg, v(x, y - 0.9, 21.0), v(0.0, -1.0, 0.3), v(-s, 0.0, 0.8), 4.0, 2.8));
    }
    m.push(garland(cfg, v(-6.2, y, 31.0), v(33.2, y, 31.0), 4.2, &[0.13, 0.38, 0.62, 0.86], rng));
    // the board: a name, a year, a shadow
    let x = 2.6;
    let board = bx(x - 6.0, x + 6.0, y - 0.8, y + 0.8, 8.0, 15.4);
    m.push(board);
    for q in [-4.4, 4.4] {
        m.push(chain(&[v(x + q, y, g), v(x + q + 0.3, y, 16.6)], &[1.1, 0.95], cfg.seg(16)));
    }
    for (k, q) in [-3.8, 0.0, 3.8].into_iter().enumerate() {
        m.push(mark(cfg, k, 1.75, -0.4, 0.4).translate(x + q, y - 0.8, 11.7));
        m.push(mark(cfg, k, 1.75, -0.4, 0.4).rotate(0.0, 0.0, 180.0).translate(x - q, y + 0.8, 11.7));
    }
    m.push(raven(cfg).translate(x + 0.4, y, 15.3));
    // shadows that were paid
    m.push(bx(10.0, 18.0, -23.6, -15.6, g, 5.0));
    m.push(diff(&bx(9.6, 18.4, -24.0, -15.2, 4.6, 5.8), &[bx(9.0, 19.0, -19.75, -19.45, 5.5, 6.0)]));
    m.push(cage(cfg, 14.0, -19.6, 5.8, 3.3, 10.4));
    m.push(cage(cfg, 23.4, -21.6, GROUND, 2.6, 8.0));
    m.push(barrel(cfg, 28.8, -20.6, g, 2.5, 6.8));
    m.push(heap(cfg, 28.8, -20.6, g + 6.7, 2, 1.1));
    m.push(basket(cfg, 22.6, -16.4, GROUND, 1.8, 2.4, Some("fungi")));
    m.push(sack(cfg, -35.0, -16.4, g));
    m.push(small_toadstool(cfg, -35.6, 9.6, g, 4.6, 2.2));
    m.push(small_toadstool(cfg, 35.6, 9.8, g, 3.8, 1.9));
    m.push(cyl(-20.6, -15.8, g, 1.2, 1.6, 7));
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// What stands in front of the aisle ends here.
    const STRIP: f64 = -14.0;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The aisle is at least one square wide between the counters and what stands in front, and the stalls do not touch.
    #[test]
    fn a_figure_walks_through() {
        let tilt = STALLS.iter().map(|s| (A + 0.5) * s[1].to_radians().sin().abs()).fold(0.0, f64::max);
        assert!(FRONT - 0.3 - tilt - STRIP >= 25.4);
        assert!(STALLS.windows(2).all(|w| w[1][0] - w[0][0] > 2.0 * (11.4 + 0.6)));
        // the deepest things in the strip: the crate of the cage, the upper wheel, the basket
        for y in [-15.2, -20.0 + 3.9 + 1.2, -16.4 + 2.2] {
            assert!(y <= STRIP);
        }
        assert!(FRONT + DEEP < HALF[1]);
    }

    /// The fruit lies within the cart and on the counter, and the wheels stand clear of the mask, which hangs on the cart.
    #[test]
    fn the_wares_lie_on_their_stands() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            // the bed of the cart as in `cart`, its floor at 0
            let bed = hull(&[bx(-5.0, 5.0, -2.2, 2.2, -0.4, 0.0), bx(-6.0, 6.0, -3.4, 3.4, 4.4, 4.6)]);
            let fruit = &heap(cfg, -1.8, 0.0, 2.4, 3, CART_FRUIT) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 4.4);
            assert!((&fruit - &bed).volume() < 1e-3, "fdm {fdm}");
            let m = tail_mask(cfg, 0.0, 0.0, 0.0);
            let hung = (&m ^ &bed).volume() / m.volume();
            assert!(hung > 0.1 && hung < 0.5, "fdm {fdm}: {hung}");
            assert!(bounds(&m)[3] < -3.7, "fdm {fdm}: behind a wheel");
            for (n, r) in COUNTER_FRUIT {
                let b = bounds(&heap(cfg, 0.0, 2.1, TOP, n, r));
                assert!(b[1] > -0.8 && b[4] < 5.1, "fdm {fdm}: {b:?}");
            }
        }
    }
}
