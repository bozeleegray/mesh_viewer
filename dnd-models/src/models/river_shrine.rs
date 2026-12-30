//! River Spirit's Shrine (#1538), 1x1. An old boat, set on its stern at the head of a landing step, is the niche of the shrine; its
//! stem curls over and carries a lantern. Inside stands the carved spirit of the river: a bearded swimmer with a crown of reeds and
//! the tail of a fish, who holds out a bowl. Crews leave coins, rope and bread. A frog sits on the coins and guards them like a
//! dragon. The high-water marks are cut into a post beside the steps; a gull keeps the records. One piece: shrine.
use crate::geom::{M3, V3, interp, rot, v};
use crate::kits::coast::{egg, gull};
use crate::kits::place::Local;
use crate::kits::river::*;
use crate::kits::swamp::{coil, frog, lantern, reeds};
use crate::kits::underdark::filled;
use crate::kits::village::{arange, bx, chain, cyl, diff, hull, hull_points, solid, union};
use crate::rng::Rng;
use crate::sdf::{Field, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Level of the bank, and top of the plinth.
const LAND: f64 = 6.0;
const P: f64 = 8.6;
/// Open side of the upended boat.
const FACE: f64 = 4.5;
/// The boat above the plinth: heights, half width and depth.
const Z: [f64; 7] = [0.0, 5.0, 12.0, 20.0, 26.0, 30.0, 33.0];
const HALF: [f64; 7] = [4.9, 5.9, 6.3, 5.4, 3.6, 1.9, 0.55];
const DEEP: [f64; 7] = [4.6, 5.9, 6.6, 5.8, 4.2, 2.7, 1.3];
/// Water-mark post: its middle and top.
const MARK: [f64; 2] = [9.4, -4.4];
const MARK_TOP: f64 = 33.0;

/// Point of the hull at the height z over the plinth, `a` degrees round from the right gunwale, `off` inside its skin.
fn skin(z: f64, a: f64, off: f64) -> V3 {
    let (s, c) = a.to_radians().sin_cos();
    let (w, d) = (interp(z, &Z, &HALF) - off, interp(z, &Z, &DEEP) - off);
    v(w * c, FACE + d * s, P + z)
}

/// The hull as a solid from z0 to z1, `off` inside its skin; the hollow is open in front.
fn body(z0: f64, z1: f64, off: f64) -> Manifold {
    let mut heights: Vec<f64> = Z.iter().copied().filter(|z| *z > z0 && *z < z1).collect();
    heights.extend([z0, z1]);
    let mut pts = Vec::new();
    for z in heights {
        for i in 0..=24 {
            let p = skin(z, 7.5 * f64::from(i), off);
            pts.push(p);
            if off > 0.0 && (i == 0 || i == 24) {
                pts.push(v(p[0], FACE - 3.0, p[2]));
            }
        }
    }
    hull_points(&pts)
}

/// The boat: strakes outside, ribs inside, gunwale, and the stem that curls forward with the lantern.
fn boat(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.26, 0.34);
    let mut cuts = vec![body(0.6, 28.6, 1.5)];
    for a in [22.0, 50.0, 76.0, 104.0, 130.0, 158.0] {
        let line: Vec<V3> = [-1.0, 5.0, 12.0, 20.0, 26.0, 29.0].map(|z: f64| skin(z.max(0.0), a, 0.0) + v(0.0, 0.0, z.min(0.0))).to_vec();
        cuts.push(chain(&line, &[g], 10));
    }
    let mut parts = vec![diff(&body(0.0, 33.0, 0.0), &cuts)];
    // ribs
    let ring = &body(0.7, 28.0, 1.4) - &body(0.6, 28.6, cfg.pick(2.1, 2.4));
    let slabs: Vec<Manifold> = [6.0, 13.0, 20.0].map(|z| bx(-9.0, 9.0, FACE - 0.1, 20.0, P + z, P + z + 1.2)).to_vec();
    parts.push(&ring ^ &union(&slabs));
    // gunwale round the opening
    let r = cfg.pick(0.75, 0.85);
    for a in [0.0, 180.0] {
        let line: Vec<V3> = Z.iter().map(|&z| skin(z, a, 0.5 * interp(z, &[26.0, 33.0], &[1.0, 0.0])) + v(0.0, 0.1, if z == 0.0 { 0.5 } else { 0.0 })).collect();
        parts.push(chain(&line, &[r], cfg.seg(16)));
    }
    let stem = [[5.0, 32.0], [5.4, 34.4], [4.6, 36.6], [2.6, 37.8], [0.6, 37.4], [-0.3, 36.0]].map(|[y, z]| v(0.0, y, P + z));
    parts.push(chain(&stem, &[1.2, 1.2, 1.1, 1.0, 0.9, 0.9], cfg.seg(20)));
    parts.push(lantern(cfg, 0.0, -0.3, P + 35.6, 1.2));
    union(&parts)
}

/// The carved spirit, 20 mm high, its foot at the origin of k, looking to -Y.
fn spirit(cfg: &Cfg, k: &Local) -> Manifold {
    let thin = cfg.pick(0.45, 0.55);
    let mut o = vec![
        // a wave carries it
        add(k.disc([0.0, 0.0, -0.3], [0.0, 0.0, 1.4], 3.1, 2.5, 0.2), 0.0),
        add(k.cone([0.0, 0.2, 1.0], [0.0, 0.1, 7.6], 2.2, 1.7), 0.5),
        // the tail turns to the front beside it
        add(k.vine(&[[0.8, -0.4, 1.6], [2.8, -1.4, 1.5], [3.7, -2.4, 2.7], [3.3, -2.6, 4.4]], &[1.4, 1.1, 0.75, 0.65]), 0.3),
        add(k.ell_r([3.0, -2.6, 5.6], [0.7, 0.55, 1.6], rot(0.0, 32.0, 0.0)), 0.2),
        add(k.ell_r([2.2, -2.6, 5.2], [0.7, 0.55, 1.5], rot(0.0, -40.0, 0.0)), 0.2),
        // trunk, shoulders and neck
        add(k.cone([0.0, 0.1, 7.4], [0.0, 0.0, 11.4], 1.75, 2.1), 0.5),
        add(k.ell([0.0, 0.0, 12.2], [2.9, 1.5, 1.2]), 0.5),
        add(k.cone([0.0, 0.0, 12.6], [0.0, -0.3, 14.6], 1.0, 0.95), 0.3),
        add(k.ell([0.0, -0.4, 15.8], [1.45, 1.5, 1.75]), 0.2),
        add(k.cone([0.0, -1.85, 16.2], [0.0, -2.15, 15.5], 0.35, 0.45), 0.1),
        // beard, in three locks
        add(k.vine(&[[0.0, -1.6, 14.9], [0.0, -2.2, 13.0], [0.1, -2.2, 10.9]], &[1.0, 0.9, 0.5]), 0.25),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[0.7 * s, -1.4, 14.9], [1.1 * s, -1.9, 13.4], [1.0 * s, -2.0, 11.8]], &[0.75, 0.65, 0.45]), 0.12));
        o.push(add(k.vine(&[[1.0 * s, 0.0, 16.6], [1.8 * s, 0.0, 14.6], [2.2 * s, -0.5, 12.4], [2.0 * s, -1.1, 10.8]], &[0.8, 0.75, 0.65, 0.5]), 0.12));
        // brow, moustache and eyes
        o.push(add(k.cone([0.25 * s, -1.75, 16.7], [1.05 * s, -1.35, 16.9], 0.35, 0.3), 0.1));
        o.push(add(k.cone([0.2 * s, -1.95, 15.0], [1.1 * s, -1.7, 14.5], 0.42, 0.35), 0.1));
        o.push(add(k.sphere([0.6 * s, -1.6, 16.2], cfg.pick(0.3, 0.36)), 0.03));
        // the arms hold the bowl out
        o.push(add(k.vine(&[[2.5 * s, 0.0, 12.2], [3.0 * s, -1.1, 10.0], [1.6 * s, -2.8, 9.0]], &[0.95, 0.8, 0.7]), 0.25));
        // scales are cut as rings round the tail
        if !cfg.fdm && s > 0.0 {
            for z in [2.6, 3.9, 5.2, 6.5] {
                o.push(sub(Ring(k.p(0.0, 0.15, z), k.dir(0.0, 0.0, 1.0), 2.25 - 0.08 * z, 0.18), 0.05));
            }
        }
    }
    // crown of reeds
    for (x, h) in [(-1.1, 1.6), (-0.55, 2.3), (0.0, 2.7), (0.55, 2.3), (1.1, 1.6)] {
        o.push(add(k.cone([x, -0.7 + 0.4 * x * x, 16.8], [1.35 * x, -0.8 + 0.4 * x * x, 17.2 + h], 0.5, thin), 0.12));
    }
    o.extend([
        add(k.disc([0.0, -3.2, 8.2], [0.0, -3.2, 9.7], 1.0, 1.8, 0.1), 0.1),
        // a coin on its edge, and what lies under it
        add(k.ell([0.0, -3.2, 9.7], [1.4, 1.4, 0.45]), 0.05),
        add(k.disc([0.3, -3.5, 10.4], [0.4, -3.0, 10.4], 0.8, 0.8, 0.05), 0.05),
    ]);
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))
}

/// Post with the marks of six floods: a notch round it for each, with a tally of strokes above. The last one is the highest.
fn marks(cfg: &Cfg) -> Manifold {
    let [x, y] = MARK;
    let h = 1.5;
    let post = union(&[
        bx(x - h, x + h, y - h, y + h, 0.5, MARK_TOP - 1.4),
        hull(&[
            bx(x - h - 0.5, x + h + 0.5, y - h - 0.5, y + h + 0.5, MARK_TOP - 1.0, MARK_TOP - 0.3),
            bx(x - h, x + h, y - h, y + h, MARK_TOP - 1.6, MARK_TOP),
        ]),
    ]);
    let g = cfg.pick(0.22, 0.3);
    let core = bx(x - h + 0.4, x + h - 0.4, y - h + 0.4, y + h - 0.4, 0.0, 50.0);
    let mut cuts = Vec::new();
    for (i, z) in [8.6, 11.6, 14.4, 19.0, 22.0, 28.4].into_iter().enumerate() {
        cuts.push(&bx(x - 3.0, x + 3.0, y - 3.0, y + 3.0, z - g, z + g) - &core);
        let n = i % 3 + 1;
        cuts.extend((0..n).map(|k| {
            let u = x + 0.8 * (k as f64 - (n as f64 - 1.0) / 2.0);
            bx(u - 0.8 * g, u + 0.8 * g, y - 3.0, y - h + 0.35, z + 0.7, z + 1.9)
        }));
    }
    diff(&post, &cuts)
}

/// Plinth of two courses of baulks, with the stone steps before it.
fn plinth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = cfg.pick(0.17, 0.24);
    let upper = bx(-7.2, 7.2, -1.2, 11.9, 6.8, P);
    let joints: Vec<Manifold> = arange(1.2, 11.0, 2.6).into_iter().map(|y| bx(-9.0, 9.0, y - g, y + g, P - 0.4, P + 1.0)).collect();
    let mut parts = vec![diff(&upper, &joints), bx(-7.7, 7.7, -1.8, 12.2, 0.5, 7.0)];
    for (front, z) in [(-3.9, 7.0), (-6.3, 5.4), (-8.9, 3.8)] {
        // each step is two worn slabs
        let x = rng.uniform(-1.4, 1.4);
        parts.push(diff(&bx(-4.4, 4.4, front, -1.0, 0.5, z), &[bx(x - g, x + g, front - 1.0, front + 2.4, z - 0.4, z + 1.0), bx(x - g, x + g, front - 1.0, front + 0.35, z - 1.5, z + 1.0)]));
    }
    union(&parts)
}

/// Bread, coins with their guard, and a coil of rope.
fn offerings(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(24);
    let g = cfg.pick(0.18, 0.28);
    let loaf = egg(cfg, v(0.3, 0.7, P + 0.6), v(2.0, 1.15, 1.1));
    let slashes: Vec<Manifold> = [-0.8, 0.0, 0.8].map(|q| bx(-g, g, -1.2, 1.2, P + 1.35, P + 3.0).rotate(0.0, 0.0, 25.0).translate(0.3 + q, 0.7, 0.0)).to_vec();
    let mut parts = vec![diff(&loaf, &slashes), coil(cfg, 4.9, 1.3, P - 0.1, 2.1, 3)];
    // the coins: a heap of flat stacks
    for (x, y, r, h) in [(-4.9, 1.4, 1.9, 1.3), (-3.4, 0.2, 0.9, 0.8), (-6.0, 0.0, 0.9, 1.4), (-3.2, 2.4, 0.9, 1.6)] {
        parts.push(cyl(x, y, P - 0.1, r, h + 0.1, s));
        if !cfg.fdm {
            // each coin lies a little askew on the one below
            parts.extend((0..(h / 0.45) as usize).filter(|i| i % 2 == 1).map(|i| cyl(x + 0.12, y - 0.1, P + 0.45 * i as f64, r, 0.4, s)));
        }
    }
    parts.push(frog(cfg, -4.9, 1.4, P + 1.2, -14.0, 0.85));
    union(&parts)
}

/// Votive paddle standing in the ground at (x, y), its blade up.
fn paddle(cfg: &Cfg, x: f64, y: f64, h: f64) -> Manifold {
    let t = cfg.pick(0.5, 0.6);
    union(&[
        cyl(x, y, LAND - 2.0, 0.75, h - 6.0, cfg.seg(16)),
        hull(&[bx(x - t, x + t, y - 0.6, y + 0.6, LAND + h - 9.4, LAND + h - 9.0), bx(x - t, x + t, y - 1.7, y + 1.7, LAND + h - 6.0, LAND + h)]),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1538);
    let rng = &mut rng;
    let shrine = union(&[
        water(cfg, 1.0, 1.0, &[[MARK[0], MARK[1] - 3.0, 1.5]], 1538),
        bank(cfg, [-12.5, 12.5, -7.0, 12.5], LAND, 5.0, 1539),
        plinth(cfg, rng),
        boat(cfg),
        spirit(cfg, &Local::new(v(0.0, 6.5, P), M3::ID, 1.0)),
        offerings(cfg),
        marks(cfg),
        gull(cfg).scale(0.8, 0.8, 0.8).rotate(0.0, 0.0, 90.0).translate(MARK[0], MARK[1], MARK_TOP + 0.5),
        paddle(cfg, -9.6, 7.4, 27.0),
        paddle(cfg, 9.6, 8.6, 24.0),
        reeds(cfg, -8.6, -5.4, 5, rng, 4.0, 1.2, [6.0, 8.0]),
        egg(cfg, v(-9.6, -9.0, WATER), v(1.9, 1.6, 1.3)),
    ]);
    filled(vec![("shrine", shrine)])
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
