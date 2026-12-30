//! Watch Spire (#1576), 1x1. Pieces: spire, cap.
//!
//! A spire of coral, twisted like a horn, with a guard room at its foot. Swimmers keep watch on two perches, one above the other on
//! opposite sides. Between them hangs a conch to sound the alarm; the cap carries a pearl lamp.
use crate::geom::{interp, v, M3, UP};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{filled, polar, stool, urn};
use crate::kits::village::{at, bx, chain, cone, cyl, diff, place, sphere, union, G};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const H: f64 = G / 2.0 - EDGE;
const FZ: f64 = 2.4;
/// Guard room: radius and height of its straight part; above it the vault rises at 45 degrees.
const ROOM: [f64; 2] = [6.9, 29.0];
const DOOR: [f64; 2] = [8.0, 30.2];
/// Joint under the cap: height, radius and depth of the bore.
const ZT: f64 = 60.0;
const BORE: [f64; 2] = [3.3, 4.0];
/// Tip of the twisted cone in the cap.
const TIP: f64 = 73.0;
/// Perches: angle and height.
const PERCHES: [[f64; 2]; 2] = [[92.0, 41.0], [-88.0, 54.0]];

fn body() -> Round {
    let prof = vec![[1.0, 11.3], [30.0, 10.7], [38.0, 8.9], [46.0, 7.4], [ZT, 5.9], [TIP, 2.0]];
    Round { x: 0.0, y: 0.0, prof }
}

/// Three ridges that wind up the spire, flatter where the wall is thin.
fn twist(ang: f64, z: f64) -> f64 {
    interp(z, &[30.0, 42.0, 60.0, TIP], &[0.5, 0.9, 0.8, 0.3]) * (3.0 * (ang - 3.6 * z)).to_radians().cos()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1576);
    filled(vec![("spire", spire(cfg, &mut rng)), ("cap", cap(cfg, &mut rng))])
}

fn spire(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = body();
    let on = |a: f64, z: f64| {
        let (p, n) = body.on(a, z);
        (p + n.with_z(0.0).unit() * twist(a, z), n)
    };
    let [frame, door] = door(cfg, &body, DOOR[0], DOOR[1], FZ);
    let mut grown = vec![column(cfg, &body, 1.0, ZT, twist, 0.35, 1576), frame];
    let mut cuts = vec![door];
    for [a, z] in [[112.0, 19.0], [-118.0, 22.0]] {
        let [ring, hole] = porthole(cfg, &body, a, z, 2.3);
        grown.push(ring);
        cuts.push(hole);
    }
    for [a, z] in PERCHES {
        let [x, y] = polar(0.0, 0.0, body.r(z) - 0.3, a);
        grown.push(perch(cfg, v(x, y, z), 4.4));
        // something to hold on to
        let [x, y] = polar(0.0, 0.0, body.r(z) + 2.4, a - 14.0);
        grown.push(branch_coral(cfg, v(x, y, z - 0.4), UP, 6.4, cfg.pick(0.95, 1.1), rng));
    }
    for (a, z, top) in [(-55.0, 1.6, 33.0), (62.0, 1.6, 34.0), (178.0, 1.6, 40.0), (30.0, 37.0, 52.0), (160.0, 44.0, 58.0)] {
        grown.push(climbing(cfg, &on, a, [z, top], 6.0, cfg.pick(1.0, 1.15), rng));
    }
    for (a, z, n) in [(84.0, 9.0, 5), (-86.0, 10.0, 6), (148.0, 30.0, 5), (-140.0, 38.0, 4)] {
        grown.push(barnacles(cfg, &on, a, z, 5.6, n, rng));
    }
    for (a, z, r) in [(-90.0, 32.0, 2.3), (145.0, 11.0, 2.4), (0.0, 47.0, 2.2)] {
        let (p, n) = on(a, z);
        grown.push(starfish(cfg, p, n, r, a));
    }
    grown.push(horn(cfg));
    let grown = &union(&grown) ^ &bx(-H, H, -H, H, 0.0, ZT);

    let [r, h] = ROOM;
    cuts.extend([
        cyl(0.0, 0.0, FZ, r, h - FZ, cfg.seg(96)),
        cone(0.0, 0.0, h - 0.01, r, 0.05, r, cfg.seg(96)),
        cyl(0.0, 0.0, ZT - BORE[1], BORE[0], BORE[1] + 1.0, cfg.seg(64)),
        // the bottom of the bore is a cone, so that nothing in it is flat
        cone(0.0, 0.0, ZT - BORE[1] - 1.5, 1.8, BORE[0], 1.51, cfg.seg(64)),
    ]);
    let shell = diff(&grown, &cuts);
    let g = GROUND;
    let q = 10.3;
    let mut out = vec![
        seabed(cfg, [H, H], &[[0.0, 0.0, 11.2], [0.0, -11.0, 5.0]], 1576),
        cyl(0.0, 0.0, 0.5, 9.5, FZ - 0.5, cfg.seg(64)),
        shell,
        stool(cfg, -3.2, 2.8, FZ, 4.6, 1.9),
        urn(cfg, 3.4, 3.4, FZ, 1.6, 5.0),
        sea_grass(cfg, -q, -q, g, 7.5, 6, rng),
        anemone(cfg, q, -q, g, 1.7, rng),
        branch_coral(cfg, v(q, q, g - 0.2), UP, 8.0, 1.2, rng),
        sea_grass(cfg, -q, q, g, 6.0, 6, rng),
    ];
    // rung of coral from the floor to the portholes: a perch inside
    out.push(&perch(cfg, v(0.0, r, 17.0), 3.6) ^ &cyl(0.0, 0.0, FZ, r + 0.6, 20.0, cfg.seg(64)));
    &union(&out) ^ &bx(-H, H, -H, H, 0.0, 90.0)
}

/// The conch on its bracket at the front right corner, mouth outward and up.
fn horn(cfg: &Cfg) -> Manifold {
    let (a, z) = (45.0, 47.5);
    let r = body().r(z);
    let at_r = |q: f64, z: f64| {
        let [x, y] = polar(0.0, 0.0, q, a);
        v(x, y, z)
    };
    let out = at_r(1.0, 0.0);
    let d = (out * 0.62 + UP * 0.78).unit();
    let side = out.cross(UP).unit();
    let shell = place(&conch(cfg, 8.4), M3([d, side, d.cross(side)]), at_r(r + 3.6, z + 1.2));
    let t = cfg.pick(0.75, 0.9);
    let arm = chain(&[at_r(r - 0.8, z - 5.6), at_r(r + 1.6, z - 3.4), at_r(r + 3.2, z + 0.4)], &[1.4 * t, 1.15 * t, t], cfg.seg(16));
    // a loop of weed ties it on
    let tie = place(&crate::kits::village::torus(1.55, t, 12, cfg.seg(32)), M3([side, d.cross(side), d]), at_r(r + 3.4, z + 1.0));
    union(&[shell, arm, tie])
}

/// The rest of the twisted cone with a plug below, and three claws of coral that hold the pearl.
fn cap(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = body();
    let r = BORE[0] - cfg.pick(0.3, 0.35);
    let pearl = v(0.0, 0.0, TIP + 2.0);
    let mut out = vec![
        cyl(0.0, 0.0, ZT - BORE[1] + 0.4, r, BORE[1] - 0.3, cfg.seg(64)),
        column(cfg, &body, ZT, TIP, twist, 0.3, 1577),
        at(&sphere(2.6, cfg.seg(48)), pearl),
    ];
    let t = cfg.pick(0.7, 0.85);
    for k in 0..3 {
        let a = 120.0 * k as f64 + 20.0;
        let p = |q: f64, z: f64, turn: f64| {
            let [x, y] = polar(0.0, 0.0, q, a + turn);
            v(x, y, z)
        };
        out.push(chain(&[p(1.6, TIP - 1.8, 0.0), p(2.9, TIP + 0.4, 14.0), p(2.95, TIP + 2.6, 28.0), p(2.2, TIP + 4.6, 42.0)], &[1.5 * t, 1.2 * t, 1.05 * t, t], cfg.seg(16)));
        let (q, n) = body.on(a + 60.0, ZT + 5.0);
        out.push(barnacles(cfg, &|u, z| body.on(u, z), a + 10.0, ZT + 3.6, 11.0, 3, rng));
        out.push(starfish(cfg, q, n, 1.9, 30.0 * k as f64));
    }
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
