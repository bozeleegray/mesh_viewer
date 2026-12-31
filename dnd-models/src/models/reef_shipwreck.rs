//! Sunken Ship (#1580), 3x2. Pieces: wreck, deck.
//!
//! A merchant ship sits upright on the seabed, its bow to the right, its near side torn open. The hold is a store; the upper deck is
//! the home and lifts out. The bed is the ship's own dinghy, and a crab has taken the helm. The figurehead lies in the sand.
use crate::geom::{rot, v, UP, V3, M3};
use crate::kits::coast::sack;
use crate::kits::isle_house::anchor;
use crate::kits::isle_yard::crab;
use crate::kits::place::Local;
use crate::kits::reef_growth::*;
use crate::kits::reef_wreck::*;
use crate::kits::river::{boat_body, boat_plan, sculpted};
use crate::kits::ruin_props::{barrel, plan, wooden_crate};
use crate::kits::underdark::{ball, chest, filled, lathe, stool};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, cyl_y, diff, hull, prism_on, rod, torus, union};
use crate::kits::village_props::rope_coil;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HX: f64 = 37.9;
const HY: f64 = 25.2;
/// Middle of the ship. All its parts are modeled round it.
const O: V3 = v(-1.8, 6.0, 0.0);
const SHIP: Wreck = Wreck { l: 68.0, b: 34.0, z0: 1.0, z1: 45.0, wall: 2.6 };
/// Floor of the hold, underside and top of the deck.
const FZ: f64 = 3.6;
const ZD: f64 = 36.0;
const DT: f64 = 38.4;
/// Mast, and the hatch [x0, x1, y0, y1].
const MAST: f64 = 14.0;
const HATCH: [f64; 4] = [0.6, 9.4, 2.6, 11.0];
/// Round openings: x in the far side, y in the stern; their height and radius.
const FAR: [f64; 2] = [-17.1, 8.6];
const STERN: [f64; 2] = [-5.6, 5.6];
const PORT: [f64; 2] = [21.0, 3.3];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1580);
    let wreck = wreck(cfg, &mut rng);
    filled(vec![("wreck", wreck), ("deck", at(&deck(cfg, &mut rng), O))])
}

/// Prism with the outline (x, z) between two depths y.
fn slab(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    prism_on(poly, -y1, -y0, M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]), V3::splat(0.0))
}

fn wreck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut ship = vec![shell(cfg)];
    ship.extend(hold(cfg, rng));
    let mut out = vec![
        seabed(cfg, [HX, HY], &[[0.0, -14.0, 9.0], [-14.0, 6.0, 15.0], [10.0, 6.0, 15.0]], 1580),
        at(&union(&ship), O),
        growth(cfg, rng),
    ];
    out.extend(sand(cfg, rng));
    &union(&out) ^ &bx(-HX, HX, -HY, HY, 0.0, 90.0)
}

/// Hull with stem, rudder and rail, the breach in its near side and a gap in the far rail.
fn shell(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(18);
    let mut rail: Vec<V3> = boat_plan(SHIP.l, SHIP.b, 1.2).iter().map(|p| v(p[0], p[1], SHIP.z1)).collect();
    rail.push(rail[0]);
    let mut parts = vec![SHIP.solid(cfg, 4.2, 8.6, 2.4, ZD), chain(&rail, &[1.5], s)];
    // stem with a broken scroll where the figurehead was
    parts.push(chain(&[v(31.0, 0.0, 1.6), v(33.0, 0.0, 20.0), v(34.4, 0.0, 40.0), v(34.6, 0.0, 48.0), v(32.8, 0.0, 51.4), v(30.4, 0.0, 51.0)], &[1.9, 1.9, 1.9, 1.7, 1.5, 1.2], s));
    parts.push(hull(&[bx(-35.6, -30.0, -0.8, 0.8, 1.4, 1.5), bx(-35.6, -31.0, -0.8, 0.8, 11.0, 11.1), bx(-34.6, -32.0, -0.8, 0.8, 17.0, 17.1)]));
    let mut cuts = Vec::new();
    let [z, r] = PORT;
    let r1 = cfg.pick(0.85, 1.0);
    for x in FAR {
        let y = SHIP.half(z);
        parts.push(at(&torus(r + 0.6 * r1, r1, 12, cfg.seg(40)).rotate(90.0, 0.0, 0.0), v(x, y - 0.1, z)));
        parts.push(&perch(cfg, v(x, y - 0.3, z - r - 0.9), 2.4) ^ &bx(-60.0, 60.0, y - 1.6, 60.0, 0.0, 60.0));
        cuts.push(cyl_y(x, z, r, 4.0, 30.0, cfg.seg(40)));
    }
    for y in STERN {
        let x = -0.5 * SHIP.l * (0.94 + 0.06 * z / SHIP.z1);
        parts.push(at(&torus(r - 0.3 + 0.6 * r1, r1, 12, cfg.seg(40)).rotate(0.0, 90.0, 0.0), v(x + 0.1, y, z)));
        cuts.push(cyl_x(y, z, r - 0.3, -50.0, -26.0, cfg.seg(40)));
    }
    // the breach: splintered planks, wide enough for a base of 25 mm
    let breach = [
        [-23.0, 60.0], [-21.4, 43.0], [-24.0, 39.4], [-20.2, 33.6], [-22.4, 29.0], [-18.6, 24.8], [-20.8, 20.6], [-16.4, 16.4], [-18.0, 12.2], [-14.6, 8.0], [-15.4, FZ], [14.6, FZ], [13.4, 7.6],
        [17.2, 12.2], [15.8, 16.0], [19.6, 20.6], [17.6, 25.4], [21.6, 29.0], [19.8, 33.2], [23.6, 38.0], [21.2, 42.6], [22.6, 60.0],
    ];
    cuts.push(slab(&breach, -30.0, -6.0));
    cuts.push(slab(&[[-8.6, 60.0], [-7.4, 43.4], [-4.8, 44.0], [-3.0, 41.2], [-0.6, 42.6], [0.8, 60.0]], 4.0, 30.0));
    let mut out = vec![diff(&union(&parts), &cuts)];
    // the mast goes down to the keel; two posts carry the edge of the deck over the breach
    out.push(cyl(MAST, 0.0, FZ - 0.4, 2.3, ZD - FZ + 0.4, cfg.seg(28)));
    out.push(lathe(cfg, &[[0.0, -0.4], [4.0, -0.4], [4.0, 1.2], [3.0, 2.2], [0.0, 2.2]], MAST, 0.0, FZ, 8));
    for x in [-16.4, 16.4] {
        out.push(cyl(x, -9.4, FZ - 0.4, 1.4, ZD - FZ + 0.4, s));
        out.push(rod(v(x, -9.4, ZD - 6.4), v(x - 4.2 * x.signum(), -9.4, ZD - 1.4), 1.0, s));
        out.push(hull(&[bx(x - 1.4, x + 1.4, -10.8, -8.0, ZD - 2.6, ZD), bx(x - 0.6, x + 0.6, -10.8, -8.0, ZD - 4.0, ZD)]));
        out.push(bx(x.min(x - 5.4 * x.signum()), x.max(x - 5.4 * x.signum()), -10.6, -8.2, ZD - 2.0, ZD));
    }
    // stumps of planks and a rope over the edge of the breach
    out.push(chain(&[v(-23.6, -14.6, 45.4), v(-22.6, -16.9, 41.0), v(-22.2, -16.6, 33.0), v(-22.8, -16.2, 26.0)], &[cfg.pick(0.7, 0.85)], 12));
    union(&out)
}

/// The store: crates and casks toward both ends, jars along the far side, all clear of the floor before the breach.
fn hold(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let z = FZ;
    let mut out = vec![
        wooden_crate(cfg, -24.2, 6.4, z, 4.0, 6.6),
        wooden_crate(cfg, -23.8, -1.4, z, -8.0, 6.2),
        wooden_crate(cfg, -24.0, 5.8, z + 6.6, 14.0, 5.0),
        barrel(cfg, 21.6, 5.0, z, 3.0, 8.0, false),
        barrel(cfg, 21.8, -1.8, z, 2.9, 7.6, false),
        barrel(cfg, 26.6, 1.4, z, 2.4, 6.6, true),
        sack(cfg, -23.6, -7.4, z, 20.0, 5.6, 3.8, 3.2),
        sack(cfg, -16.8, 9.2, z, 80.0, 5.4, 3.8, 3.0),
        chest(cfg, 14.0, 9.0, z, 0.0, 6.6, 4.4, 3.6),
        coins(cfg, 8.0, 10.6, z, 2.4, rng),
    ];
    for (i, x) in [-10.8, -6.4, -2.2, 2.2].into_iter().enumerate() {
        out.push(at(&amphora(cfg, 1.8, [8.4, 7.6, 8.8, 7.2][i]).rotate(0.0, 0.0, rng.uniform(-25.0, 25.0)), v(x, 10.6, z)));
    }
    // a shelf across two frames, with shells for sale
    let y = SHIP.half(27.0) - SHIP.wall;
    out.push(hull(&[bx(-5.0, 5.0, y - 0.2, y + 0.6, 22.4, 22.5), bx(-5.0, 5.0, y - 4.4, y + 0.6, 26.8, 28.0)]));
    for (x, r) in [(-3.4, 1.4), (0.0, 1.6), (3.4, 1.3)] {
        out.push(ball(cfg, x, y - 2.2, 28.0 + 0.85 * r, r, [1.0; 3], 20));
        out.push(scallop(cfg, v(x, y - 2.2, 28.0), UP, 0.8 * r, 0.0));
    }
    out
}

/// Upper deck, dropped into the hull from above.
fn deck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = HATCH;
    let plate = SHIP.deck(cfg.pick(0.4, 0.45), ZD, DT);
    let mut cuts = deck_seams(cfg, [-34.0, 34.0, -15.0, 15.0], DT, 3.0, rng);
    cuts.push(bx(x0, x1, y0, y1, ZD - 1.0, DT + 1.0));
    // bitten edge over the breach
    cuts.push(plan(&[[-12.0, -20.0], [-10.6, -12.2], [-7.4, -13.0], [-6.0, -11.2], [-2.8, -12.8], [-1.0, -10.8], [2.0, -12.6], [4.6, -11.6], [6.0, -20.0]], ZD - 1.0, DT + 1.0));
    let mut out = vec![diff(&plate, &cuts)];
    let w = cfg.pick(1.0, 1.2);
    out.push(&bx(x0 - w, x1 + w, y0 - w, y1 + w, DT - 0.4, DT + 1.4) - &bx(x0, x1, y0, y1, ZD, DT + 3.0));
    // mast with a pearl lamp and what is left of the rigging
    out.push(at(&mast_stump(cfg, 2.3, 17.0), v(MAST, 0.0, DT)));
    out.push(at(&pearl_lamp(cfg, V3::splat(0.0), v(-1.0, 0.0, 0.0)), v(MAST - 2.1, 0.0, DT + 8.6)));
    out.push(rope_coil(cfg, 21.0, -7.4, DT, 3.0, 3));
    out.push(helm_and_crab(cfg));
    // the bed: the dinghy with a mattress of sponge, a pillow and a blanket of weed
    let c = v(-8.4, 7.6, DT - 0.3);
    let boat = &boat_body(14.0, 7.6, 0.0, 4.4, 0.0) - &boat_body(14.0, 7.6, 0.0, 4.4, 1.3);
    let bedding = &union(&[ball(cfg, -0.8, 0.0, 2.6, 5.6, [1.0, 0.5, 0.3], 36), ball(cfg, -4.2, 0.0, 4.2, 1.6, [0.8, 1.2, 0.6], 20), ball(cfg, 1.8, 0.0, 3.4, 4.2, [0.95, 0.66, 0.36], 30)]) ^ &boat_body(13.0, 6.6, 0.0, 9.0, 0.0);
    let ribs = [-0.4, 1.8, 4.0].map(|x| chain(&[v(x, -2.2, 4.2), v(x, 0.0, 4.95), v(x, 2.2, 4.2)], &[cfg.pick(0.4, 0.5)], 10));
    out.push(at(&union(&[vec![boat, bedding], ribs.into()].concat()), c));
    // a cask for a table, stools, clam chest, a tub of sea grass
    out.push(barrel(cfg, 22.4, 3.4, DT, 2.9, 6.6, false));
    out.push(lathe(cfg, &[[0.0, -0.8], [2.1, -0.8], [2.1, 0.2], [1.5, 0.5], [0.0, 0.5]], 22.4, 3.4, DT + 6.6, 28));
    out.push(ball(cfg, 22.4, 3.4, DT + 7.3, 0.9, [1.4, 0.8, 0.7], 16));
    out.push(stool(cfg, 17.6, 6.4, DT, 4.6, 1.7));
    out.push(stool(cfg, 25.6, -0.8, DT, 4.6, 1.7));
    out.push(clam_chest(cfg, -17.4, 8.6, DT, 2.8, 0.0));
    out.push(sponges(cfg, 26.8, 4.6, DT, 1.3, 6.4, 3, rng));
    out.push(at(&bell(cfg, 1.9), v(-18.0, -8.6, DT)));
    out.push(amphora(cfg, 1.7, 7.0).translate(12.8, 9.6, DT));
    // nothing sticks through the planks of the hull or hangs below the deck
    let room = &SHIP.room(SHIP.wall + cfg.pick(0.4, 0.45)) ^ &bx(-60.0, 60.0, -60.0, 60.0, ZD, SHIP.z1 + 4.9);
    &union(&out) ^ &hull(&[room.clone(), room.translate(0.0, 0.0, 40.0)])
}

/// The wheel on its stand at the stern, and the crab on a crate that steers.
fn helm_and_crab(cfg: &Cfg) -> Manifold {
    let x = -26.4;
    let mut out = vec![
        hull(&[bx(x - 2.0, x + 0.8, -2.0, 2.0, DT - 0.3, DT + 0.6), bx(x - 1.4, x + 0.2, -1.2, 1.2, DT + 8.4, DT + 8.5)]),
        at(&helm(cfg, 4.2).rotate(0.0, 0.0, 90.0), v(x + 1.4, 0.0, DT + 7.6)),
        cyl_x(0.0, DT + 7.6, 1.0, x - 0.8, x + 2.0, cfg.seg(18)),
        wooden_crate(cfg, x + 6.4, 0.0, DT, 0.0, 4.6),
    ];
    let k = Local::new(v(x + 6.0, 0.0, DT + 4.5), rot(0.0, 0.0, -90.0), 1.0);
    out.push(sculpted(cfg, &crab(cfg, &k, [[3.3, -3.5, 1.1], [-2.4, -3.2, 2.9]])));
    union(&out)
}

/// Coral along the keel on the far side and at both ends, on the planks and on the rail.
fn growth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = GROUND;
    let far = |u: f64, z: f64| (O + v(u, SHIP.half(z), z), v(0.0, 1.0, -0.08).unit());
    let mut out = Vec::new();
    for (u, z) in [(-22.0, 34.0), (-9.6, 26.0), (0.6, 38.0), (14.6, 30.0)] {
        out.push(climbing(cfg, &far, u, [1.6, z], 1.0, cfg.pick(1.15, 1.3), rng));
    }
    for (u, z, n) in [(-13.0, 37.0, 7), (-3.6, 14.0, 8), (4.4, 30.0, 6), (12.6, 11.0, 7), (-20.0, 10.0, 6)] {
        out.push(barnacles(cfg, &far, u, z, 1.0, n, rng));
    }
    let (p, n) = far(-4.0, 31.0);
    out.push(starfish(cfg, p, n, 2.8, 14.0));
    // along the foot of the hull
    for (i, x) in [-21.0, -12.6, -5.0, 3.0, 9.6].into_iter().enumerate() {
        let y = O[1] + 14.8;
        match i % 3 {
            0 => out.push(brain_ball(cfg, v(x, y, g + 0.6), rng.uniform(1.9, 2.3), 40 + i as u64)),
            1 => out.push(sponges(cfg, x, y + 0.6, g, 1.3, 5.6, 3, rng)),
            _ => out.push(branch_coral(cfg, v(x, y + 0.4, g - 0.2), UP, 8.0, 1.3, rng)),
        }
    }
    // at the bow
    out.push(branch_coral(cfg, v(33.4, 12.4, g - 0.2), UP, 17.0, 1.7, rng));
    out.push(fan_coral(cfg, v(33.6, 0.4, g), v(0.4, 1.0, 0.0), 7.0, 11.0, rng));
    out.push(brain_ball(cfg, v(31.0, 6.6, g + 0.8), 2.8, 51));
    out.push(sponges(cfg, 27.6, 20.4, g, 1.6, 8.0, 4, rng));
    out.push(anemone(cfg, 34.8, 20.8, g, 2.2, rng));
    // at the stern
    out.push(branch_coral(cfg, v(-34.4, 21.6, g - 0.2), UP, 12.0, 1.5, rng));
    out.push(anemone(cfg, -35.0, -9.4, g, 2.0, rng));
    for [x, y] in [[-36.0, 15.0], [35.6, -6.4], [21.0, 23.2], [-28.0, 23.0]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(5.0, 8.0), 6, rng));
    }
    union(&out)
}

/// Before the breach: a drift of sand up to the floor, the figurehead, the anchor and spilled cargo.
fn sand(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = vec![
        hull(&[bx(-11.0, 10.0, -8.6, -6.6, 1.0, FZ), bx(-13.6, 12.4, -15.4, -15.3, 1.0, 1.9)]),
        // she looks up out of the sand
        at(&figurehead(cfg).rotate(0.0, -7.0, -20.0), v(15.4, -14.6, g + 0.5)),
        at(&anchor(cfg, 17.0).rotate(-13.0, 0.0, 24.0), v(-27.6, -17.4, g - 0.6)),
        ball(cfg, -27.6, -17.4, g, 3.0, [1.4, 1.0, 0.45], 24),
        wooden_crate(cfg, -18.6, -19.6, g - 0.8, 28.0, 5.4),
        barrel(cfg, 0.0, 0.0, 0.0, 2.6, 7.0, false).rotate(90.0, 0.0, 62.0).translate(-11.6, -18.6, g + 1.9),
        coins(cfg, 8.2, -20.2, g, 3.4, rng),
        amphora(cfg, 1.8, 7.6).rotate(78.0, 0.0, 205.0).translate(3.4, -17.6, g + 1.0),
        scallop(cfg, v(-3.8, -22.4, g), UP, 1.6, 20.0),
        starfish(cfg, v(-20.6, -11.8, g + 0.2), UP, 2.1, 30.0),
        anemone(cfg, 34.6, -13.0, g, 1.9, rng),
    ];
    // the chain of the anchor
    let line = [[-26.4, -18.2, 15.4], [-31.0, -20.6, 8.0], [-33.4, -20.0, 2.6], [-34.6, -15.4, 2.4], [-33.8, -12.4, 2.4]];
    out.push(chain(&line.map(V3), &[cfg.pick(0.75, 0.9)], cfg.seg(12)));
    for [x, y] in [[-35.6, -23.0], [14.8, -23.0], [35.4, -22.8], [-14.6, -23.6], [25.0, -10.6]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.0, 6.5), 6, rng));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
