//! Wishing Pool (#1591), 2x2: a round pool in a rim of polished stones with invented marks. A hand rises from the water and offers a
//! coin. A giant water lily blooms between its pads. There is always a catch: the frog with the crown on the nearest pad left his
//! shoes at the front corner. A toad on a stool guards the pool with a spear and takes the toll. One piece: pool.
use crate::geom::{rot, v};
use crate::kits::capital::ripples;
use crate::kits::eth::mark;
use crate::kits::fey::{dancing_shoe, flower, meadow, GROUND};
use crate::kits::fey_garden::{lily_pad, water_lily};
use crate::kits::folk::{hoop, Local};
use crate::kits::forest::small_toadstool;
use crate::kits::forest_folk::frog;
use crate::kits::underdark::{filled, lathe, polar, rock, turn};
use crate::kits::village::{bx, cyl, diff, hull, torus, union};
use crate::rng::Rng;
use crate::sdf::{add, Op};
use crate::{Built, Cfg, Manifold, Result};

/// Half the width of a plate.
const LIM: f64 = 25.2;
/// Top of the water.
const WATER: f64 = GROUND + 0.6;
/// Radius of the ring through the middles of the stones, their number, and half a stone along the radius.
const RIM: f64 = 19.0;
const STONES: usize = 16;
const STONE: f64 = 3.0;
/// The hand, the lily and its radius, the pads (x, y, radius, where the notch points).
const HAND: [f64; 2] = [-4.6, 1.6];
const LILY: [f64; 3] = [6.6, 5.2, 6.2];
const PADS: [[f64; 4]; 4] = [[-7.8, -8.0, 4.2, 20.0], [3.4, -9.6, 3.6, 200.0], [11.6, -3.8, 2.6, 80.0], [-8.4, 10.6, 2.8, -60.0]];
/// The toad's stool: place, radius and height.
const STOOL: [f64; 4] = [20.4, 20.4, 4.3, 8.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1591);
    let keep = [[0.0, 0.0, RIM + STONE + 0.6], [STOOL[0], STOOL[1], 3.0], [-20.4, -21.0, 4.6], [21.4, -21.4, 2.8], [-21.4, 21.2, 2.8], [23.4, 13.6, 2.0]];
    let water = cyl(0.0, 0.0, GROUND - 0.3, RIM - 1.0, WATER - GROUND + 0.3, cfg.seg(96));
    let mut parts = vec![
        meadow(cfg, 2.0, 2.0, &mut rng, &keep, &[], 5),
        diff(&water, &[ripples(cfg, HAND[0], HAND[1], WATER, 2.2, 9.6, Some(cfg.pick(1.6, 2.2)), &[])]),
        rim(cfg),
        water_lily(cfg, v(LILY[0], LILY[1], WATER), LILY[2]),
        hand(cfg),
    ];
    let mut deck = WATER;
    for [x, y, r, a] in PADS {
        let (pad, top) = lily_pad(cfg, x, y, WATER, r, a);
        parts.push(pad);
        deck = top;
    }
    parts.extend(prince(cfg, deck));
    parts.extend(guardian(cfg));
    // his shoes, neatly side by side
    for [x, y, a] in [[-21.8, -20.6, -40.0], [-19.2, -22.0, -52.0]] {
        parts.push(dancing_shoe(cfg).scale(0.95, 0.95, 0.95).rotate(0.0, 0.0, a + 180.0).translate(x, y, GROUND));
    }
    parts.push(flower(cfg, 21.4, -21.4, GROUND, 16.0, 3.4, [0.0, 0.4], &mut rng));
    parts.push(small_toadstool(cfg, -21.4, 21.2, GROUND, 7.0, 3.3));
    parts.push(small_toadstool(cfg, -17.6, 23.2, GROUND, 2.6, 1.6));
    let m = &union(&parts) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0);
    filled(vec![("pool", m)])
}

/// Polished stones set in a ring, every one with a mark in its top.
fn rim(cfg: &Cfg) -> Manifold {
    let r = 1.1;
    let stone = hull(&[torus(STONE - r, r, cfg.seg(20), cfg.seg(40))]).scale(1.28, 1.0, 1.0);
    let bed = &cyl(0.0, 0.0, GROUND - 0.3, RIM + 2.2, 2.2, cfg.seg(96)) - &cyl(0.0, 0.0, 0.0, RIM - 2.2, 9.0, cfg.seg(96));
    let mut out = vec![bed];
    for k in 0..STONES {
        // some lie a little higher
        let z = GROUND + 2.3 + [0.0, 0.3, 0.1, 0.4][k % 4];
        let m = diff(&stone, &[mark(cfg, k, 1.35, -0.3, 0.5).rotate(-90.0, 0.0, 0.0).translate(0.0, 0.0, r)]);
        out.push(turn(&m.translate(0.0, -RIM, z), 0.0, 0.0, 360.0 * k as f64 / STONES as f64));
    }
    union(&out)
}

/// The hand, three times as large as life, a coin between its fingers and its thumb.
fn hand(cfg: &Cfg) -> Manifold {
    let l = Local(v(HAND[0], HAND[1], WATER), rot(0.0, 0.0, -14.0), 1.0);
    let mut o = vec![
        add(l.tube(&[[0.0, 1.6, -1.6], [0.0, 1.2, 3.0], [0.0, 0.7, 8.0]], &[2.1, 1.75, 1.35]), 0.2),
        add(l.ell([0.0, 0.7, 10.4], [2.1, 1.05, 2.5]), 0.6),
        add(l.tube(&[[1.6, 0.4, 9.6], [2.6, -0.8, 11.8], [1.5, -1.0, 14.0]], &[0.95, 0.8, 0.62]), 0.25),
    ];
    for (i, h) in [(-1.5, 16.2), (-0.5, 17.5), (0.5, 17.8), (1.5, 16.9)] {
        o.push(add(l.tube(&[[0.95 * i, 0.8, 11.6], [1.1 * i, 1.5, 14.4], [0.95 * i, 0.9, h]], &[0.75, 0.7, 0.6]), 0.15));
    }
    o.push(add(l.disc([0.0, -0.5, 15.0], [0.0, 0.7, 15.0], 3.1, 3.1, 0.15), 0.05));
    // a raised rim and a star on the coin
    o.push(add(hoop(l.p(0.0, -0.5, 15.0), l.dir(0.0, 1.0, 0.0), 2.6, cfg.pick(0.22, 0.35)), 0.04));
    for a in [0.0, 60.0, 120.0f64] {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(l.tube(&[[-1.4 * c, -0.5, 15.0 - 1.4 * s], [1.4 * c, -0.5, 15.0 + 1.4 * s]], &[cfg.pick(0.22, 0.35)]), 0.04));
    }
    rock(cfg, &o, 0.17)
}

/// The frog that was a prince an hour ago.
fn prince(cfg: &Cfg, z: f64) -> Vec<Manifold> {
    let [x, y, ..] = PADS[0];
    let l = Local(v(x, y + 0.3, z - 0.1), rot(0.0, 0.0, 30.0), 1.35);
    let mut o = frog(cfg, &l);
    let r = cfg.pick(0.34, 0.45) / l.s;
    let c = [0.0, -0.3, 2.35];
    o.push(add(l.cone([0.0, -0.4, 1.7], [0.0, -0.3, 2.3], 0.62, 0.62), 0.05));
    for k in 0..5 {
        let (s, q) = (72.0 * k as f64).to_radians().sin_cos();
        o.push(add(l.cone([c[0] + 0.55 * q, c[1] + 0.55 * s, c[2]], [c[0] + 0.72 * q, c[1] + 0.72 * s, c[2] + 0.75], 1.1 * r, r), 0.04));
    }
    vec![rock(cfg, &o, 0.14)]
}

/// The toad on its stool, a nutshell for a helmet, a spear beside it, and what it has taken so far.
fn guardian(cfg: &Cfg) -> Vec<Manifold> {
    let [x, y, r, h] = STOOL;
    let stool = [[0.0, -0.3], [1.9, -0.3], [1.5, 1.0], [1.5, h - 1.6 - (r - 1.5)], [r, h - 1.6], [r, h - 1.0], [r - 0.7, h - 0.2], [r - 1.3, h], [0.0, h]];
    let l = Local(v(x, y, GROUND + h - 0.15), rot(0.0, 0.0, -45.0), 1.7);
    let mut o: Vec<Op> = frog(cfg, &l);
    for [a, b, c] in [[0.5, 0.6, 1.75], [-0.5, 0.75, 1.7], [0.05, 1.15, 1.5], [0.85, 0.2, 1.5], [-0.85, 0.3, 1.5], [0.55, 1.35, 1.1], [-0.6, 1.35, 1.1]] {
        o.push(add(l.sphere([a, b, c], cfg.pick(0.24, 0.32)), 0.08));
    }
    o.push(add(l.ell([0.0, -0.35, 2.15], [0.72, 0.72, 0.62]), 0.05));
    o.push(add(l.cone([0.0, -0.35, 2.6], [0.0, -0.35, 3.1], 0.2, cfg.pick(0.2, 0.28)), 0.08));
    // the spear stands on the stool under its forefoot
    let q = cfg.pick(0.5, 0.65) / l.s;
    let [a, b] = [1.05, -1.25];
    o.push(add(l.cone([a, b, -0.1], [a, b, 5.0], q, q), 0.03));
    o.push(add(l.ell([a, b, 5.5], [0.52, 0.4, 1.0]), 0.05));
    o.push(add(l.cone([0.85, -0.9, 0.9], [a, b, 1.3], 0.32, 0.36), 0.08));
    let mut out = vec![lathe(cfg, &stool, x, y, GROUND, 40), rock(cfg, &o, 0.15)];
    // coins in a crooked pile
    for (k, [dx, dy]) in [[0.0, 0.0], [0.25, -0.2], [-0.2, 0.1]].into_iter().enumerate() {
        out.push(cyl(23.2 + dx, 13.6 + dy, GROUND - 0.2 + 0.75 * k as f64, 1.45, 0.9, cfg.seg(28)));
    }
    let [cx, cy] = polar(23.2, 13.6, 2.4, -30.0);
    out.push(cyl(cx, cy, GROUND - 0.2, 1.3, 0.85, cfg.seg(28)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn piece_is_whole() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The rim stays on the plate and closes; pads, lily and hand lie within it, clear of each other, and so does the stool outside.
    #[test]
    fn the_pool_fits() {
        assert!(RIM + STONE < LIM);
        assert!(2.0 * 1.28 * STONE > 2.0 * RIM * (std::f64::consts::PI / STONES as f64).sin(), "gaps between the stones");
        let mut all: Vec<[f64; 3]> = PADS.iter().map(|p| [p[0], p[1], p[2]]).collect();
        all.extend([LILY, [HAND[0], HAND[1], 3.1]]);
        for (i, a) in all.iter().enumerate() {
            assert!(a[0].hypot(a[1]) + a[2] < RIM - STONE + 0.7, "{a:?}");
            for b in &all[..i] {
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) > a[2] + b[2] + 0.3, "{a:?} {b:?}");
            }
        }
        assert!(STOOL[0].hypot(STOOL[1]) - STOOL[2] > RIM + STONE && STOOL[0] + STOOL[2] < LIM);
    }
}
