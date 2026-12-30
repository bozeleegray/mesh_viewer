//! Coral Market (#1568), 3x2. Piece: market.
//!
//! Four stalls stand on both sides of an aisle 26 mm wide, each under three sea fans that lean over its counter: pearls, shells,
//! salvage and live eels. A net with glass floats hangs between the two rear stalls.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::coast::{glass_float, sack};
use crate::kits::reef_growth::*;
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::underdark::{ball, basket, filled, lathe, polar};
use crate::kits::village::{at, bx, chain, hull, sphere, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HX: f64 = 37.9;
const HY: f64 = 25.2;
/// Middle of a stall, half the length of its counter, and the front and rear edge of the counter.
const STALL: f64 = 22.6;
const HALF: f64 = 12.0;
const COUNTER: [f64; 2] = [13.3, 18.3];
/// Top of the counters.
const TOP: f64 = 10.0;
/// Foot of the fans.
const FAN_Y: f64 = 22.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1568);
    let rng = &mut rng;
    let g = GROUND;
    let mut out = vec![seabed(cfg, [HX, HY], &[[-26.0, 0.0, 11.0], [-9.0, 0.0, 11.0], [9.0, 0.0, 11.0], [26.0, 0.0, 11.0]], 1568)];
    // each stall is modeled at the rear with its counter to -Y; the front ones are turned round
    for (i, (x, front)) in [(-STALL, false), (STALL, false), (-STALL, true), (STALL, true)].into_iter().enumerate() {
        let goods = match i {
            0 => pearls(cfg, rng),
            1 => eels(cfg, rng),
            2 => salvage(cfg, rng),
            _ => shells(cfg, rng),
        };
        let m = union(&[stand(cfg, rng), goods]);
        out.push(at(&if front { m.rotate(0.0, 0.0, 180.0) } else { m }, v(x, 0.0, 0.0)));
    }
    // the net between the rear stalls
    let [y, z] = [20.6, 31.0];
    out.push(net_panel(cfg, [-6.6, 6.6], y, [8.0, z], g - 0.4));
    for x in [-3.9, 0.0, 3.9] {
        out.push(glass_float(cfg, x, y, z + 0.7, 1.6));
    }
    for (x, z) in [(-2.4, 11.0), (2.6, 13.5), (-0.6, 17.4)] {
        out.push(at(&sphere(1.7, cfg.seg(28)), v(x, y - 1.2, z)));
        out.push(at(&torus(1.7, cfg.pick(0.5, 0.6), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0), v(x, y - 1.2, z)));
    }
    out.push(starfish(cfg, v(1.6, y - 0.4, 23.0), v(0.0, -1.0, 0.0), 2.5, 12.0));
    // the sign of the market between the front stalls: a scallop on a post
    let p = v(0.0, -20.6, g);
    out.push(chain(&[p - UP * 0.4, p + v(0.3, 0.0, 12.0), p + UP * 25.0], &[1.6, 1.4, 1.3], cfg.seg(18)));
    for (n, spin) in [(-1.0, 0.0), (1.0, 0.0)] {
        out.push(scallop(cfg, p + v(0.0, 0.7 * n, 25.4), v(0.0, n, 0.0), 3.6, spin));
    }
    out.push(crate::kits::underdark::crystals(cfg, 0.0, -20.6, g, 5, 4.6, rng, 1.0, 2.8, 26.0));
    // borders
    for [x, y, r] in [[-5.4, -23.0, 1.9], [5.6, -22.6, 2.1]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y] in [[-4.6, -17.4], [4.8, -17.2], [-36.2, 23.4], [36.2, 23.4], [-36.2, -23.4], [36.2, -23.4], [0.0, 23.6]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 6.5), 6, rng));
    }
    filled(vec![("market", &union(&out) ^ &bx(-HX, HX, -HY, HY, 0.0, 80.0))])
}

/// Counter of planks on heads of coral, and three sea fans that lean over it.
fn stand(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let [y0, y1] = COUNTER;
    let y = 0.5 * (y0 + y1);
    let mut out = Vec::new();
    for x in [-7.6, 0.0, 7.6] {
        // a foot that widens at 45 degrees below the planks
        let c = |z: f64, a: f64, b: f64| bx(x - a, x + a, y - b, y + b, z, z + 0.1);
        out.push(hull(&[c(g - 0.4, 1.9, 1.7), c(g + 4.0, 1.5, 1.3)]));
        out.push(hull(&[c(g + 4.0, 1.5, 1.3), c(TOP - 1.4, 3.6, 2.3)]));
        out.push(barnacles(cfg, &|u, z| (v(x + u, y - 1.5, z), v(0.0, -1.0, 0.0)), 0.0, g + 2.4, 1.0, 5, rng));
    }
    let w = (y1 - y0) / 3.0;
    for i in 0..3 {
        let a = y0 + w * f64::from(i);
        let l = HALF + rng.uniform(-0.5, 0.2);
        out.push(hull(&[bx(-l, l, a + 0.03, a + w - 0.03, TOP - 1.4, TOP - 0.3), bx(-l + 0.3, l - 0.3, a + 0.25, a + w - 0.25, TOP - 0.3, TOP)]));
    }
    out.push(bx(-HALF + 0.6, HALF - 0.6, y0 + 0.5, y1 - 0.5, TOP - 1.4, TOP - 0.4));
    // the canopy: fans on stems, side by side, so that they carry each other
    for (x, h, lean, turn) in [(-7.6, 28.0, 16.0, 6.0), (7.6, 28.0, 16.0, -6.0), (0.0, 31.0, 15.0, 0.0)] {
        let o = V3::splat(0.0);
        let stem = chain(&[o, UP * (0.35 * h), UP * (0.75 * h)], &[1.9, 1.5, 0.9], cfg.seg(16));
        let fan = union(&[fan_coral(cfg, o, v(1.0, 0.0, 0.0), 0.56 * h, h, rng), stem]);
        out.push(at(&fan.rotate(lean, 0.0, turn), v(x, FAN_Y, g)));
        out.push(brain_ball(cfg, v(x, FAN_Y, g + 0.2), 2.4, 60 + h as u64));
    }
    union(&out)
}

fn dish(cfg: &Cfg, x: f64, y: f64, r: f64) -> Manifold {
    let z = TOP;
    let mut out = vec![lathe(cfg, &[[0.0, -0.3], [0.62 * r, -0.3], [r, 1.0], [0.76 * r, 1.0], [0.62 * r, 0.6], [0.0, 0.6]], x, y, z, 32)];
    for k in 0..7 {
        let [a, b] = polar(x, y, if k == 6 { 0.0 } else { 0.45 * r }, 60.0 * f64::from(k));
        out.push(ball(cfg, a, b, z + if k == 6 { 1.4 } else { 0.95 }, (0.24 * r).max(cfg.pick(0.5, 0.65)), [1.0; 3], 18));
    }
    union(&out)
}

/// Pearls in dishes, a great pearl on a shell, a clam with more of them beside the counter.
fn pearls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let y = 0.5 * (COUNTER[0] + COUNTER[1]);
    let mut out = vec![dish(cfg, -8.6, y, 2.2), dish(cfg, -3.8, y - 0.2, 2.0), dish(cfg, 8.8, y, 2.2)];
    out.push(scallop(cfg, v(2.6, y, TOP), UP, 1.8, 0.0));
    out.push(ball(cfg, 2.6, y, TOP + 2.4, 2.0, [1.0; 3], 32));
    out.push(oyster(cfg, 5.9, y + 0.9, TOP, 1.2, 10.0, false));
    out.push(clam_chest(cfg, -4.2, 21.0, GROUND, 2.6, 0.0));
    out.push(sack(cfg, 4.4, 20.8, GROUND, rng.uniform(-10.0, 10.0), 5.0, 3.4, 2.8));
    union(&out)
}

/// Two tubs from which eels rise, and more of them in a basket on the counter.
fn eels(cfg: &Cfg, _rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let mut out = Vec::new();
    let y = 0.5 * (COUNTER[0] + COUNTER[1]);
    let r = cfg.pick(0.8, 0.95);
    let tub = |x: f64, y: f64, z: f64, w: f64, h: f64| barrel(cfg, x, y, z, w, h, false);
    let rise = |x: f64, y: f64, z: f64, a: f64, h: f64| {
        // it winds upward and looks over the rim
        let pts: Vec<V3> = linspace(0.0, 1.0, 7)
            .map(|t| {
                let [px, py] = polar(x, y, 0.9 + 1.5 * t * t, a + 150.0 * t);
                v(px, py, z - 0.8 + h * t)
            })
            .collect();
        eel(cfg, &pts, r)
    };
    out.push(tub(-7.8, y, TOP, 2.4, 4.4));
    out.push(tub(7.4, y, TOP, 2.4, 4.4));
    for (x, a, h) in [(-7.8, 40.0, 6.4), (-7.8, 210.0, 5.0), (7.4, 120.0, 5.4), (7.4, 300.0, 6.6)] {
        out.push(rise(x, y, TOP + 4.0, a, h));
    }
    // one of them gets away along the counter
    let line = [[-3.8, 0.8], [-2.2, -0.8], [-0.4, 0.7], [1.4, -0.7], [3.2, 0.3]].map(|[a, b]| v(a, y + b, TOP + 0.75 * r));
    out.push(eel(cfg, &line, r));
    out.push(tub(-4.4, 20.9, g, 2.2, 6.0));
    out.push(basket(cfg, 4.4, 20.9, g, 2.1, 4.4, None));
    union(&out)
}

/// What the divers brought up: a crate, a ship's wheel, an anchor, a cask, a chest of bars.
fn salvage(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let y = 0.5 * (COUNTER[0] + COUNTER[1]);
    let s = cfg.seg(20);
    let mut out = vec![wooden_crate(cfg, -8.8, y, TOP, 12.0, 4.0), barrel(cfg, 9.2, y, TOP, 1.9, 4.6, false)];
    out.push(crate::kits::ruin_props::skull(5.6, y - 0.4, TOP - 0.3, 1.35, 10.0));
    // the wheel lies on the counter
    let r = cfg.pick(0.55, 0.7);
    let mut wheel = vec![torus(2.0, r, 14, s), ball(cfg, 0.0, 0.0, 0.0, 0.9, [1.0; 3], 16)];
    for k in 0..4 {
        let (sn, c) = (45.0 * f64::from(k)).to_radians().sin_cos();
        let d = v(c, sn, 0.0) * 2.55;
        wheel.push(chain(&[-d, d], &[cfg.pick(0.45, 0.55)], 12));
    }
    out.push(at(&union(&wheel), v(-3.2, y, TOP + 0.4)));
    // a stack of plates
    out.push(lathe(cfg, &[[0.0, -0.2], [0.9, -0.2], [1.5, 0.6], [1.0, 0.6], [1.6, 1.4], [1.0, 1.4], [1.6, 2.2], [0.0, 2.2]], 1.6, y, TOP, 24));
    // the anchor leans on the counter from the aisle side of the seller
    let a = [v(0.0, 0.0, 0.8), v(0.0, 0.0, 9.0)];
    let mut anchor = vec![chain(&a, &[1.0, 0.8], s), at(&torus(1.1, cfg.pick(0.5, 0.6), 12, s).rotate(90.0, 0.0, 0.0), v(0.0, 0.0, 10.4))];
    let arc: Vec<V3> = linspace(-68.0, 68.0, 9).map(|d: f64| { let (sn, c) = d.to_radians().sin_cos(); v(3.6 * sn, 0.0, 4.4 - 3.6 * c) }).collect();
    anchor.push(chain(&arc, &[0.65, 0.8, 0.9, 1.0, 1.0, 1.0, 0.9, 0.8, 0.65], s));
    for k in [-1.0, 1.0] {
        let tip = arc[if k < 0.0 { 0 } else { 8 }];
        anchor.push(hull(&[at(&sphere(0.55, 12), tip + v(-1.3 * k, 0.0, -0.1)), at(&sphere(0.55, 12), tip + v(0.6 * k, 0.0, -0.9)), at(&sphere(0.55, 12), tip + v(0.3 * k, 0.0, 1.5))]));
    }
    anchor.push(chain(&[v(-2.4, 0.0, 8.0), v(2.4, 0.0, 8.0)], &[0.7], s));
    out.push(at(&union(&anchor).rotate(14.0, 0.0, 0.0), v(3.4, 20.6, g - 0.4)));
    out.push(sack(cfg, -4.0, 20.8, g, rng.uniform(170.0, 190.0), 5.0, 3.4, 3.0));
    union(&out)
}

/// Conches, scallops, sponges and a starfish.
fn shells(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let y = 0.5 * (COUNTER[0] + COUNTER[1]);
    let mut out = Vec::new();
    for (x, l, a) in [(-8.4, 5.6, 20.0), (0.4, 5.0, 160.0)] {
        out.push(at(&conch(cfg, l).rotate(0.0, 0.0, a), v(x, y, TOP + 0.16 * l)));
    }
    for (x, dy, r) in [(-3.9, -0.9, 1.15), (-4.0, 1.4, 1.0), (4.6, 0.9, 1.2), (4.4, -1.3, 1.0)] {
        out.push(scallop(cfg, v(x, y + dy, TOP), UP, r, rng.uniform(-30.0, 30.0)));
    }
    out.push(starfish(cfg, v(7.2, y - 0.4, TOP + 0.2), UP, 1.7, 8.0));
    out.push(sponge(cfg, 10.0, y + 0.8, TOP, 1.2, 4.2));
    out.push(sponge(cfg, 10.4, y - 1.4, TOP, 1.0, 3.0));
    out.push(basket(cfg, -4.4, 20.8, g, 2.2, 4.6, None));
    for k in 0..4 {
        let [a, b] = polar(-4.4, 20.8, if k == 0 { 0.0 } else { 1.2 }, 120.0 * f64::from(k));
        out.push(scallop(cfg, v(a, b, g + 4.6 + if k == 0 { 1.2 } else { 0.6 }), v(a + 4.4, b - 20.8, 1.6).unit(), 1.1, 50.0 * f64::from(k)));
    }
    out.push(at(&conch(cfg, 6.0).rotate(0.0, 0.0, 80.0), v(4.4, 21.0, g + 0.9)));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}
