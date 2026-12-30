//! Sea Witch's Apothecary (#1570), 2x2. Pieces: shop, roof.
//!
//! A pot-bellied hut of reef rock, overgrown with anemones and urchins. A cauldron stands over a small vent in the middle of a
//! witch's circle; jars and specimens line the wall. The crooked roof of overlapping shells lifts off.
use crate::geom::{basis, v, UP, V3};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::swamp::bottle;
use crate::kits::underdark::{ball, filled, lathe, polar, stool, table, turn, urn};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, jar, rod, torus, union};
use crate::kits::village_dome::seat_plug;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// Axis of the hut, its floor, the top of its wall and the radius of the bore for the roof.
const CY: f64 = 2.4;
const FZ: f64 = 2.6;
const ZT: f64 = 38.0;
const MOUTH: f64 = 13.4;
const DOOR: [f64; 2] = [11.5, 30.5];
/// Top of the vent under the cauldron, and the place of both.
const POT: [f64; 3] = [0.0, CY + 3.0, FZ + 3.4];

fn body() -> Round {
    let prof = vec![[1.0, 18.4], [6.0, 19.9], [14.0, 20.4], [22.0, 19.8], [30.0, 18.0], [ZT, 16.6]];
    Round { x: 0.0, y: CY, prof }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1570);
    let shop = shop(cfg, &mut rng);
    filled(vec![("shop", shop), ("roof", roof(cfg, &mut rng))])
}

/// Anemone on a wall; it turns a little upward.
fn wall_anemone(cfg: &Cfg, p: V3, n: V3, r: f64, rng: &mut Rng) -> Manifold {
    let up = (n + UP * 0.35).unit();
    crate::kits::village::place(&anemone(cfg, 0.0, 0.0, 0.0, r, rng), basis(up, UP), p - n * 0.35)
}

fn shop(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = body();
    let lumps = Noise3::new(6.5, 1570);
    let swell = |a: f64, z: f64| {
        let [x, y] = polar(0.0, 0.0, body.r(z), a);
        // even round the door
        let door = ((a + 180.0).rem_euclid(360.0) - 180.0).abs();
        (1.1 * lumps.at(v(x, y, z)).clamp(-0.7, 0.7)) * ((door - 22.0) / 16.0).clamp(0.0, 1.0)
    };
    let on = |a: f64, z: f64| {
        let (p, n) = body.on(a, z);
        (p + n.with_z(0.0).unit() * swell(a, z), n)
    };
    let du = (1.0 / 19.0f64).to_degrees();
    let [frame, door] = door(cfg, &body, DOOR[0], DOOR[1], FZ);
    let mut grown = vec![column(cfg, &body, 1.0, ZT, swell, 0.35, 1571), frame];
    let mut cuts = vec![door];
    for [a, z, r] in [[-72.0, 22.0, 3.2], [78.0, 25.0, 2.9], [160.0, 22.0, 3.3]] {
        let [ring, hole] = porthole(cfg, &body, a, z, r);
        grown.push(ring);
        cuts.push(hole);
    }
    // anemones and urchins all over the wall
    for (a, z, r) in [
        (-44.0, 9.0, 2.5), (-52.0, 28.0, 2.3), (44.0, 14.0, 2.6), (54.0, 31.0, 2.1), (96.0, 11.0, 2.4), (112.0, 28.0, 2.4), (-98.0, 9.0, 2.4),
        (-112.0, 27.0, 2.5), (-140.0, 14.0, 2.4), (136.0, 9.0, 2.2), (-166.0, 27.0, 2.3), (-40.0, 19.0, 2.0),
    ] {
        let (p, n) = on(a, z);
        grown.push(wall_anemone(cfg, p, n, r, rng));
    }
    for (a, z, r) in [
        (-60.0, 13.0, 2.4), (38.0, 24.0, 2.3), (62.0, 7.5, 2.5), (100.0, 20.0, 2.3), (-94.0, 32.0, 2.2), (-124.0, 18.0, 2.5), (124.0, 18.0, 2.4),
        (180.0, 11.0, 2.4), (-156.0, 8.0, 2.3), (142.0, 31.0, 2.2),
    ] {
        let (p, n) = on(a, z);
        grown.push(urchin(cfg, p - n * 0.2, n, r));
    }
    for (a, z, n) in [(-32.0, 29.0, 6), (58.0, 21.0, 5), (-82.0, 14.0, 6), (118.0, 34.0, 5), (-178.0, 33.0, 6), (152.0, 13.0, 5)] {
        grown.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    for (a, z) in [(-150.0, 33.0), (88.0, 34.0)] {
        grown.push(climbing(cfg, &on, a, [1.6, z], du, cfg.pick(1.1, 1.25), rng));
    }
    let grown = &union(&grown) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT);

    let inner = Round { x: 0.0, y: CY, prof: body.prof.iter().map(|q| [q[0], q[1] - 3.0]).collect() };
    cuts.push(brain_column(cfg, &inner, FZ, 34.0, 0.35, 78));
    cuts.push(cyl(0.0, CY, 33.0, MOUTH, ZT - 32.0, cfg.seg(128)));
    // the grooves go into the wall's own base too, which fills the floor
    cuts.extend(circle(cfg));
    let shell = diff(&grown, &cuts);
    let floor = diff(&cyl(0.0, CY, 0.5, 17.0, FZ - 0.5, cfg.seg(96)), &circle(cfg));
    let fit = &union(&[potion(cfg, rng), union(&wares(cfg, &inner, rng))]) ^ &body.solid(cfg, -1.4, FZ - 0.4, ZT - 5.0);
    let mut all = vec![seabed(cfg, [LIM, LIM], &[[0.0, CY, 20.6], [0.0, -21.0, 6.0]], 1570), floor, shell, fit];
    all.extend(garden(cfg, rng));
    &union(&all) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0)
}

/// Grooves of the witch's circle in the floor: two rings and a star with seven points.
fn circle(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.35, 0.5);
    let c = v(0.0, POT[1] - 2.0, FZ + 0.1);
    let mut out: Vec<Manifold> = [9.0, 11.2].map(|q| at(&torus(q, r, 12, cfg.seg(80)), c)).into();
    let p = |k: i32| {
        let [x, y] = polar(c[0], c[1], 9.0, 360.0 / 7.0 * f64::from(k));
        v(x, y, c[2])
    };
    out.extend((0..7).map(|k| rod(p(k), p(k + 3), r, 12)));
    out
}

/// The cauldron on a small vent, boiling, with a ladle in it.
fn potion(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y, z] = POT;
    let mouth = Round { x, y, prof: vec![[1.0, 5.4], [FZ, 4.6], [z, 3.0]] };
    let mut out = vec![vent(cfg, &mouth, z, [1.0, 0.6], 61, rng)];
    // three stones carry the pot
    for k in 0..3 {
        let [a, b] = polar(x, y, 3.0, 120.0 * f64::from(k) + 60.0);
        out.push(ball(cfg, a, b, z + 0.4, 1.5, [1.0, 1.0, 1.1], 12));
    }
    let side = [
        [0.0, 0.0], [2.2, 0.0], [3.5, 1.3], [4.1, 3.0], [3.9, 4.8], [3.4, 5.6], [4.2, 6.5], [4.2, 7.3], [2.9, 7.3], [2.9, 6.3], [0.0, 6.3],
    ];
    out.push(lathe(cfg, &side, x, y, z + 0.6, 56));
    let brew = z + 6.8;
    for (a, b, r) in [(-1.3, 0.6, 0.9), (0.9, 1.4, 0.85), (1.5, -0.7, 0.8), (-0.4, -1.4, 0.9), (0.1, 0.2, 0.75)] {
        out.push(ball(cfg, x + a, y + b, brew, r, [1.0; 3], 18));
    }
    // bubbles that rise from the brew
    out.push(bubbles(cfg, v(x - 0.4, y + 0.5, brew + 0.4), 9.0, 1.15, rng));
    // ladle
    let r = cfg.pick(0.6, 0.75);
    out.push(chain(&[v(x + 1.2, y - 0.6, brew - 0.4), v(x + 3.0, y - 1.7, brew + 3.4), v(x + 3.9, y - 2.3, brew + 6.4)], &[r], 14));
    // handles
    for q in [-1.0, 1.0] {
        let ring = [v(q * 3.8, -1.2, 5.2), v(q * 4.9, -0.9, 4.4), v(q * 4.9, 0.9, 4.4), v(q * 3.8, 1.2, 5.2)].map(|p| p + v(x, y, z + 0.6));
        out.push(chain(&ring, &[cfg.pick(0.5, 0.65)], 12));
    }
    union(&out)
}

/// Shelves with jars, specimens on brackets between them, a table and a stool.
fn wares(cfg: &Cfg, inner: &Round, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let place = |a: f64, z: f64, inset: f64| {
        let [x, y] = polar(0.0, CY, inner.r(z) - inset, a);
        v(x, y, z)
    };
    // two rows of shelves; each carries two vessels
    for (i, (a, z)) in [(112.0, 12.0), (142.0, 12.0), (218.0, 12.0), (248.0, 12.0), (180.0, 11.0), (108.0, 25.0), (212.0, 25.0), (252.0, 25.5)].into_iter().enumerate() {
        out.push(perch(cfg, place(a, z, -0.2), 4.4));
        for (k, d) in [-5.6, 5.6].into_iter().enumerate() {
            let q = place(a + d, z, 1.9);
            out.push(match (i + k) % 4 {
                0 => jar(cfg, q[0], q[1], z, 1.35, 4.2, false),
                1 => bottle(cfg, q[0], q[1], z - 0.1, 1.2, 4.6),
                2 => urn(cfg, q[0], q[1], z, 1.3, 3.8),
                _ => union(&[lathe(cfg, &[[0.0, -0.2], [1.35, -0.2], [1.35, 2.6], [1.0, 3.0], [1.45, 3.3], [1.45, 4.0], [0.0, 4.0]], q[0], q[1], z, 24), ball(cfg, q[0], q[1], z + 4.0, 0.7, [1.0; 3], 14)]),
            });
        }
    }
    // specimens hang flat against a rib on the wall
    for (a, z, kind) in [(130.0, 30.0, 0), (143.0, 32.0, 1), (184.0, 30.0, 2), (232.0, 22.5, 0), (324.0, 28.0, 3), (270.0, 20.0, 1)] {
        out.push(turn(&specimen(cfg, inner.r(z - 4.0), z, kind), 0.0, CY, a));
    }
    let p = place(-84.0, 14.0, -0.1);
    out.push(pearl_lamp(cfg, p, v(0.0, CY, 14.0) - p));
    // the counter with a mortar and an open shell, a stool, a sack of a sponge
    let [tx, ty] = [10.8, CY - 4.6];
    out.push(table(cfg, tx, ty, FZ, 3.6, 7.6));
    out.push(stool(cfg, 6.6, CY - 8.0, FZ, 4.6, 1.7));
    out.push(sponges(cfg, -12.4, CY - 5.0, FZ, 1.7, 6.4, 4, rng));
    out.push(anemone(cfg, -7.6, CY - 10.6, FZ, 1.7, rng));
    out
}

/// A specimen at the front of the origin on a wall of radius r, below a bracket at the height z.
fn specimen(cfg: &Cfg, r: f64, z: f64, kind: usize) -> Manifold {
    let y = -(r - 1.3);
    let wall = -(r + 0.6);
    let t = cfg.pick(0.55, 0.7);
    let s = cfg.seg(16);
    // the wall lies toward -Y, the room toward +Y
    let bracket = hull(&[bx(-0.8, 0.8, wall, y + 1.4, z, z + 1.0), bx(-0.8, 0.8, wall, wall + 0.2, z - 2.4, z - 2.3)]);
    let rib = |low: f64| hull(&[bx(-0.6, 0.6, wall, y, low + 0.8, z + 0.5), bx(-0.6, 0.6, wall, wall + 0.2, low - 0.6, low - 0.5)]);
    let mut out = vec![bracket];
    match kind {
        // a dried fish, head down
        0 => {
            let low = z - 8.0;
            out.push(rib(low + 0.6));
            out.push(hull(&[ball(cfg, 0.0, y, low + 1.6, 1.0, [1.7, t, 1.7], 20), ball(cfg, 0.0, y, low + 0.6, 1.0, [0.8, t, 0.8], 16), ball(cfg, 0.0, y, z - 2.0, 1.0, [0.6, t, 0.6], 16)]));
            out.push(hull(&[ball(cfg, 0.0, y, z - 2.2, 0.6, [1.0; 3], 14), ball(cfg, -1.3, y, z - 0.1, 0.6, [1.0; 3], 14), ball(cfg, 1.3, y, z - 0.1, 0.6, [1.0; 3], 14)]));
            out.push(ball(cfg, 0.7, y + t, low + 1.2, cfg.pick(0.35, 0.5), [1.0; 3], 12));
        }
        // an eel in a loop
        1 => {
            let low = z - 9.0;
            out.push(rib(low));
            let line = [v(0.0, y, z), v(-1.0, y, z - 2.4), v(1.0, y, z - 4.6), v(-0.9, y, z - 6.8), v(0.4, y, low)];
            out.push(chain(&line, &[0.65, 0.85, 1.0, 0.95, 1.15], s));
        }
        // a starfish
        2 => {
            out.push(rib(z - 4.4));
            out.push(starfish(cfg, v(0.0, y - 0.2, z - 2.8), v(0.0, 1.0, 0.0), 2.6, 0.0));
        }
        // a seahorse
        _ => {
            let low = z - 8.0;
            out.push(rib(low + 0.4));
            let line = [v(-1.5, y, z - 2.0), v(0.1, y, z - 1.1), v(0.5, y, z - 2.6), v(-0.2, y, z - 4.6), v(0.5, y, z - 6.4), v(0.0, y, low), v(-0.9, y, low + 0.6)];
            out.push(chain(&line, &[0.55, 1.05, 0.9, 1.3, 0.85, 0.65, 0.6], s));
        }
    }
    union(&out)
}

/// Sign with a bottle on it, jars at the door, spines and stings round the hut.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = Vec::new();
    // the sign: a board under an arm of driftwood, both along the post
    let (x, y) = (-20.6, -21.6);
    let s = cfg.seg(16);
    out.push(chain(&[v(x, y, g - 0.5), v(x + 0.3, y, 13.0), v(x, y, 27.0)], &[1.35, 1.2, 1.1], s));
    out.push(ball(cfg, x, y, g, 2.2, [1.0, 1.0, 0.6], 16));
    out.push(rod(v(x, y, 25.0), v(x + 9.0, y, 25.0), 0.95, s));
    out.push(rod(v(x, y, 8.4), v(x + 8.0, y, 17.0), 0.9, s));
    out.push(hull(&[bx(x, x + 8.2, y - 0.7, y + 0.7, 16.6, 25.0), bx(x, x + 0.4, y - 0.7, y + 0.7, 8.6, 9.0)]));
    let face = y - 0.7;
    let icon = union(&[ball(cfg, x + 4.6, face, 18.8, 1.9, [1.0, 0.35, 1.0], 24), bx(x + 3.9, x + 5.3, face - 0.6, face + 0.2, 19.6, 22.6), bx(x + 3.5, x + 5.7, face - 0.6, face + 0.2, 22.0, 22.9)]);
    out.push(icon);
    out.push(starfish(cfg, v(x + 1.9, face, 22.6), v(0.0, -1.0, 0.0), 1.3, 15.0));
    // jars at the door
    out.push(jar(cfg, 10.6, -20.0, g, 2.1, 6.0, false));
    out.push(jar(cfg, 14.2, -21.8, g, 1.7, 4.8, false));
    out.push(bottle(cfg, 11.2, -23.2, g - 0.2, 1.3, 4.6));
    for [x, y, r] in [[-11.0, -20.0, 2.4], [-13.6, -23.0, 1.8], [18.6, -17.8, 2.4], [21.8, -21.6, 2.0], [22.4, 22.4, 1.9]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y, r] in [[18.2, -22.6, 2.0], [-22.4, -14.2, 2.2], [-8.6, -23.2, 1.5], [22.6, -13.6, 2.0]] {
        out.push(urchin(cfg, v(x, y, g), UP, r));
    }
    out.push(branch_coral(cfg, v(-21.2, 21.4, g - 0.2), UP, 12.0, 1.5, rng));
    out.push(sea_grass(cfg, 22.8, 17.6, g, 6.0, 6, rng));
    out.push(sea_grass(cfg, -23.0, 16.6, g, 6.0, 6, rng));
    out
}

/// The roof: five tiers of scallop shells on a cone with a crooked tip that carries an urchin.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [plug, hollow] = seat_plug(cfg, 0.0, CY, ZT, MOUTH, 3.0);
    let cone = Round { x: 0.0, y: CY, prof: vec![[ZT - 0.01, 18.6], [43.0, 15.2], [49.0, 11.2], [55.0, 7.6], [61.0, 4.6], [66.0, 2.6]] };
    let mut out = vec![cone.solid(cfg, 0.0, ZT - 0.01, 66.0)];
    for (tier, (z, r)) in [(42.0, 3.5), (46.6, 3.2), (51.0, 2.9), (55.2, 2.5), (59.2, 2.1), (62.8, 1.7)].into_iter().enumerate() {
        let round = 2.0 * std::f64::consts::PI * cone.r(z);
        let n = (round / (1.45 * r)).round().max(4.0);
        for k in 0..n as usize {
            let a = 360.0 * (k as f64 + 0.5 * (tier % 2) as f64) / n;
            let (p, d) = cone.on(a, z + rng.uniform(-0.2, 0.2));
            // the free edge of each shell stands a little off the tier below
            out.push(scallop(cfg, p, (d + UP * 0.16).unit(), r, 180.0 + rng.uniform(-6.0, 6.0)));
        }
    }
    // the crooked tip
    let tip = [v(0.0, CY, 64.0), v(0.5, CY - 0.2, 68.0), v(2.0, CY - 0.6, 71.4), v(3.4, CY - 1.0, 73.4)];
    out.push(chain(&tip, &[3.0, 2.2, 1.6, 1.3], cfg.seg(24)));
    out.push(urchin(cfg, tip[3], UP, 2.5));
    // a few things that settled between the shells
    for (a, z, r) in [(24.0, 48.4, 2.0), (-128.0, 44.4, 2.2), (150.0, 53.0, 1.8)] {
        let (p, n) = cone.on(a, z);
        out.push(urchin(cfg, p + n * 1.0, n, r));
    }
    for (a, z, r) in [(-52.0, 53.4, 1.8), (92.0, 44.6, 2.1)] {
        let (p, n) = cone.on(a, z);
        out.push(wall_anemone(cfg, p + n * 1.0, n, r, rng));
    }
    // nothing hangs below the top of the wall but the plug
    let over = &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, ZT, ZT + 50.0);
    diff(&union(&[over, plug]), &[hollow])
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
