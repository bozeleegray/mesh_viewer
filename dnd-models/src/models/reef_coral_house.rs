//! Living Coral House (#1563), 2x2. Pieces: house, top.
//!
//! A round house whose wall is one head of brain coral. Branching coral climbs it from the seabed and frames the openings. The top
//! lifts off; swimmers come in through the oculus in its middle.
use crate::geom::{linspace, v, UP};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, filled, polar, table, urn};
use crate::kits::village::{bx, cyl, diff, union};
use crate::kits::village_dome::seat_plug;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Axis of the house: it stands behind the middle, so that the garden fits in front of it.
const CY: f64 = 2.4;
/// Floor, top of the wall and radius of its mouth.
const FZ: f64 = 2.6;
const ZT: f64 = 38.0;
const MOUTH: f64 = 14.4;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [12.0, 30.5];
/// Radius of the oculus, and radius and height of the ring round it.
const OCULUS: f64 = 5.5;
const RIM: f64 = 7.9;
const RISE: f64 = 11.5;
const LIM: f64 = 25.2;

fn body() -> Round {
    let prof = vec![[1.0, 18.8], [8.0, 20.2], [16.0, 20.6], [26.0, 19.7], [34.0, 18.1], [ZT, 17.4]];
    Round { x: 0.0, y: CY, prof }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1563);
    let house = house(cfg, &mut rng);
    filled(vec![("house", house), ("top", top(cfg, &mut rng))])
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = body();
    let on = |a: f64, z: f64| body.on(a, z);
    let du = (1.0 / 19.5f64).to_degrees();
    let [frame, door] = door(cfg, &body, DOOR[0], DOOR[1], FZ);
    let mut grown = vec![brain_column(cfg, &body, 1.0, ZT, 0.5, 1563), frame];
    let mut cuts = vec![door];
    for [a, z, r] in [[-62.0, 21.0, 3.6], [68.0, 24.0, 3.2], [152.0, 19.0, 3.8], [-148.0, 26.0, 2.8]] {
        let [ring, hole] = porthole(cfg, &body, a, z, r);
        grown.push(ring);
        cuts.push(hole);
    }
    // the frame of the house: branching coral between the openings
    for (a, top) in [(-36.0, 35.0), (38.0, 34.5), (-92.0, 35.5), (98.0, 35.0), (-120.0, 24.0), (124.0, 35.5), (180.0, 35.5), (-176.0, 22.0)] {
        grown.push(climbing(cfg, &on, a, [1.6, top], du, cfg.pick(1.2, 1.35), rng));
    }
    for (a, z, n) in [(-78.0, 9.0, 7), (84.0, 12.0, 6), (140.0, 8.0, 8), (-134.0, 12.0, 6), (52.0, 31.0, 5), (-164.0, 33.0, 5)] {
        grown.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    for (a, z, r, spin) in [(-50.0, 31.0, 2.6, 12.0), (110.0, 24.0, 2.8, 40.0), (-108.0, 29.0, 2.4, 60.0), (166.0, 31.0, 2.6, 5.0)] {
        let (p, n) = on(a, z);
        grown.push(starfish(cfg, p, n, r, spin));
    }
    // kelp that leans on the wall
    for a in [-76.0, 116.0, 166.0] {
        let line = [1.6, 7.0, 13.0, 19.0, 25.0].map(|z: f64| {
            let (p, n) = on(a + 3.0 * (0.4 * z).sin(), z);
            p + n * 0.4
        });
        grown.push(kelp(cfg, &line, on(a, 14.0).1, 4.2));
    }
    // nothing of the wall rises into the top
    let grown = &union(&grown) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, ZT);

    // room: winding ridges on its wall, straight sides under the top
    let inner = Round { x: 0.0, y: CY, prof: body.prof.iter().map(|q| [q[0], q[1] - 3.0]).collect() };
    cuts.push(brain_column(cfg, &inner, FZ, 34.0, 0.4, 77));
    cuts.push(cyl(0.0, CY, 33.0, MOUTH, ZT - 32.0, cfg.seg(128)));
    let shell = diff(&grown, &cuts);

    let fit = &union(&furniture(cfg, rng)) ^ &body.solid(cfg, -1.4, FZ - 0.4, ZT - 5.0);
    let mut all = vec![
        seabed(cfg, [LIM, LIM], &[[0.0, CY, 21.4], [0.0, -21.0, 6.4]], 1563),
        cyl(0.0, CY, 0.5, 17.6, FZ - 0.5, cfg.seg(96)),
        shell,
        fit,
    ];
    all.extend(garden(cfg, rng));
    &union(&all) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 60.0)
}

/// Bed of sponge, clam with pearls, table on a coral foot, shelf with jars, pearl lamp.
fn furniture(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    // the bed: a cushion of sponge with a bolster and holes
    let c = v(-7.4, CY + 7.4, FZ);
    let pad = union(&[ball(cfg, c[0], c[1], FZ + 1.2, 6.4, [1.0, 0.78, 0.42], 40), ball(cfg, c[0] - 3.4, c[1] + 1.2, FZ + 3.7, 2.4, [0.8, 1.3, 0.7], 24)]);
    let holes: Vec<Manifold> = (0..cfg.choose(12, 6))
        .map(|i| {
            let (s, co) = (2.39996 * i as f64).sin_cos();
            let q = 1.25 * (i as f64 + 1.0).sqrt();
            ball(cfg, c[0] + 1.6 + q * co * 0.8, c[1] - 0.6 + q * s * 0.7, FZ + 3.9, 0.55, [1.0; 3], 12)
        })
        .collect();
    out.push(diff(&pad, &holes));
    out.push(clam_chest(cfg, 8.8, CY + 8.0, FZ, 3.8, -45.0));
    out.push(table(cfg, 9.4, CY - 3.4, FZ, 3.8, 7.2));
    out.push(sponge(cfg, 4.2, CY - 1.4, FZ, 1.9, 4.6));
    // shelves of coral on the wall, with jars
    let inner = |a: f64, z: f64| {
        let [x, y] = polar(0.0, CY, 16.6, a);
        v(x, y, z)
    };
    for a in [172.0, 188.0] {
        let p = inner(a, 19.0);
        out.push(perch(cfg, p, 4.0));
        let q = p.lerp(v(0.0, CY, 19.0), 0.11);
        out.push(urn(cfg, q[0], q[1], 19.0, 1.3, 3.6));
    }
    let p = inner(-100.0, 15.0);
    out.push(pearl_lamp(cfg, p.lerp(v(0.0, CY, 15.0), 0.02), v(0.0, CY, 15.0) - p));
    out.push(sponges(cfg, -12.2, CY - 5.4, FZ, 1.5, 7.5, 4, rng));
    out
}

/// Anemones on both sides of the door, sea grass, corals and shells round the house.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = Vec::new();
    for [x, y, r] in [[-10.4, -20.6, 2.5], [-14.8, -22.2, 2.0], [-15.6, -17.4, 2.3], [10.6, -21.2, 2.3], [14.8, -18.6, 2.5], [15.4, -22.8, 1.7], [-10.0, -23.6, 1.3], [19.4, -21.4, 1.9]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y, h, r] in [[-20.8, -20.4, 13.0, 1.5], [21.2, 20.6, 14.0, 1.6], [-21.0, 21.0, 11.0, 1.4]] {
        out.push(branch_coral(cfg, v(x, y, g - 0.2), v(-0.08 * x / 20.0, -0.08 * y / 20.0, 1.0), h, r, rng));
    }
    for [x, y] in [[22.8, -16.4], [-22.8, -13.8], [16.6, 22.8], [-15.8, 23.0], [22.8, 14.6]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(5.0, 7.5), 6, rng));
    }
    out.push(scallop(cfg, v(5.4, -23.0, g), UP, 1.5, 25.0));
    out.push(starfish(cfg, v(-5.0, -23.2, g + 0.2), UP, 1.9, 20.0));
    out.push(brain_ball(cfg, v(22.0, -12.2, g + 0.5), 2.4, 31));
    out
}

/// The lift-off top: a dome of brain coral on a plug, open in the middle, with a wreath of corals round the oculus.
fn top(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [plug, hollow] = seat_plug(cfg, 0.0, CY, ZT, MOUTH, 3.0);
    let r0 = 17.4;
    let t1 = (RIM / r0).acos();
    let mut prof = vec![[ZT - 0.01, r0]];
    prof.extend(linspace(0.05, t1, 20).map(|t| [ZT + RISE * t.sin() / t1.sin(), r0 * t.cos()]));
    let dome = Round { x: 0.0, y: CY, prof };
    let on = |a: f64, z: f64| dome.on(a, z);
    let zr = ZT + RISE;
    let mut out = vec![plug, brain_column(cfg, &dome, ZT - 0.01, zr, 0.5, 63)];
    // rim: tube sponges that lean on each other, and a bead
    out.push(crate::kits::village::torus(RIM - 0.9, cfg.pick(1.1, 1.2), cfg.seg(16), cfg.seg(96)).translate(0.0, CY, zr - 0.2));
    for k in 0..12 {
        let [x, y] = polar(0.0, CY, RIM - 0.5, 30.0 * k as f64);
        out.push(sponge(cfg, x, y, zr - 0.2, rng.uniform(1.3, 1.7), rng.uniform(2.6, 5.4)));
    }
    for k in 0..6 {
        let a = 60.0 * k as f64 + 12.0;
        let (p, n) = on(a, ZT + 6.6);
        out.push(branch_coral(cfg, p - n * 0.4, (n + UP * 0.9).unit(), rng.uniform(7.0, 9.5), cfg.pick(1.15, 1.3), rng));
        let (p, n) = on(a + 30.0, ZT + 5.0);
        out.push(match k % 3 {
            0 => starfish(cfg, p, n, 2.6, 20.0 * k as f64),
            1 => urchin(cfg, p, n, 2.2),
            _ => scallop(cfg, p, n, 2.3, 0.0),
        });
        out.push(barnacles(cfg, &on, a + 16.0, ZT + 3.6, 3.4, 4, rng));
    }
    let bore = cyl(0.0, CY, ZT + 1.0, OCULUS, 40.0, cfg.seg(64));
    &diff(&union(&out), &[hollow, bore]) ^ &bx(-LIM, LIM, -LIM, LIM, ZT - 5.0, ZT + 40.0)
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
