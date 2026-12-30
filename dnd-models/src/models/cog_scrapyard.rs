//! Scrapyard (#1623), 2x2. Pieces: yard, crane.
//!
//! A cart's width of clear ground runs along the front; behind it the broken machines lie in heaps, and something has laid eggs in a
//! nest of wire. The crane turns on a pin.
use crate::geom::v;
use crate::kits::cog::{brick_joints, chick, gauge, plate, rivet, street, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::riser;
use crate::kits::cog_works::{claw, coil, heap, lattice, soldier, strut, warning};
use crate::kits::infernal::outer;
use crate::kits::underdark::{ball, filled, lathe, polar};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, hull, rod, torus, union};
use crate::kits::village_join::join_clear;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// The heaps stay behind this line; the ground in front of it is clear.
const PATH: f64 = 0.4;
/// Crane: its place, radius and head of the base, radius and height of the pin.
const CRANE: [f64; 2] = [16.4, 13.6];
const BASE: [f64; 2] = [5.6, 20.0];
const PIN: [f64; 2] = [2.0, 4.0];
/// Jib: height of its foot above the base, its length, its slope (degrees); direction it is shown in.
const JIB: [f64; 3] = [9.0, 22.0, 50.0];
const TURN: f64 = 200.0;
/// Nest: its place, the level of its rim, its radius.
const NEST: [f64; 4] = [-14.0, 16.6, GROUND + 9.6, 5.2];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1623);
    let crane = crane(cfg).rotate(0.0, 0.0, TURN).translate(CRANE[0], CRANE[1], BASE[1]);
    filled(vec![("yard", yard(cfg, &mut rng)), ("crane", crane)])
}

/// Gear lying on its back round the origin, tilted, then turned.
fn scrap_gear(cfg: &Cfg, n: usize, t: f64, tilt: [f64; 3], p: [f64; 3]) -> Manifold {
    Gear { c: [0.0, 0.0], n, a: 0.0 }.solid(cfg, t).rotate(-90.0, 0.0, 0.0).rotate(tilt[0], tilt[1], tilt[2]).translate(p[0], p[1], p[2])
}

/// Bent plate with rivets round its edge, in the plane XY on the origin.
fn scrap_plate(cfg: &Cfg, w: f64, d: f64) -> Manifold {
    let t = cfg.pick(1.2, 1.5);
    let body = hull(&[bx(-w / 2.0, w / 2.0 - 1.6, -d / 2.0, d / 2.0, 0.0, t), bx(-w / 2.0 + 1.0, w / 2.0, -d / 2.0 + 1.2, d / 2.0 - 0.6, 0.0, t)]);
    let q = cfg.pick(0.5, 0.6);
    let mut out = vec![body];
    out.extend([-1.0, 1.0].iter().flat_map(|a| [-1.0, 0.0, 1.0].map(|b| ball(cfg, a * (w / 2.0 - 2.0), b * (d / 2.0 - 1.4), t, q, [1.0, 1.0, 0.8], 12))));
    let m = union(&out);
    // a dent and a torn corner
    diff(&m, &[ball(cfg, 0.1 * w, 0.0, t + 1.5, 2.0, [1.0; 3], 24), bx(0.0, 3.0, 0.0, 3.0, -1.0, 5.0).rotate(0.0, 0.0, 45.0).translate(w / 2.0 - 0.4, -d / 2.0 - 1.6, 0.0)])
}

/// Fence of old boiler plates, face-local with its face at y = 0, from u0 to u1.
fn fence(cfg: &Cfg, u0: f64, u1: f64, rng: &mut Rng) -> Manifold {
    let n = ((u1 - u0) / 8.0).round() as usize;
    let w = (u1 - u0) / n as f64;
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b) = (u0 + w * k as f64, u0 + w * (k + 1) as f64);
        let (h, s) = (rng.uniform(15.0, 20.0), rng.uniform(-1.6, 1.6));
        out.push(crate::kits::cog::upright(&[[a, GROUND - 0.5], [b, GROUND - 0.5], [b, GROUND + h + s], [a, GROUND + h - s]], 0.0, 1.9));
        // both sides are plated
        let p = plate(cfg, a + 0.5, b - 0.5, GROUND + 1.0, GROUND + h - 2.4);
        out.extend([p.clone(), p.rotate(0.0, 0.0, 180.0).translate(a + b, 1.9, 0.0)]);
        out.push(bx(a - 0.8, a + 0.8, -0.8, 2.7, GROUND - 0.5, GROUND + h + s.abs() + 1.4));
    }
    out.push(bx(u1 - 1.6, u1, -0.8, 2.7, GROUND - 0.5, GROUND + 19.0));
    union(&out)
}

fn yard(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = [[-25.4, 25.4, PATH + 0.6, 25.4]];
    let mut out = vec![street(cfg, 2.0, 2.0, &[], &keep, rng)];
    out.push(fence(cfg, -25.0, 24.8, rng).translate(0.0, 22.2, 0.0));
    // on the left the plates run along Y: the face looks to the outside
    out.push(outer(&fence(cfg, -22.4, -1.4, rng), "left", [-24.2, 0.0, 0.0, 0.0]));
    // heaps, the large one under the nest
    out.push(heap(cfg, [-13.0, 15.4], [9.6, 7.0], GROUND, 9.0, 2.6, rng));
    out.push(heap(cfg, [2.0, 18.0], [6.6, 4.2], GROUND, 5.6, 2.2, rng));
    out.push(heap(cfg, [21.0, 20.4], [3.6, 2.4], GROUND, 4.0, 1.8, rng));
    // gears in them
    out.push(scrap_gear(cfg, 20, 2.0, [68.0, 0.0, 4.0], [3.4, 18.2, GROUND + 9.4]));
    out.push(scrap_gear(cfg, 12, 1.8, [24.0, -18.0, 0.0], [-2.6, 13.8, GROUND + 3.6]));
    out.push(scrap_gear(cfg, 10, 1.8, [-14.0, 30.0, 0.0], [-20.0, 10.8, GROUND + 4.0]));
    out.push(scrap_gear(cfg, 14, 2.0, [0.0, 0.0, 12.0], [7.8, 8.4, GROUND + 0.4]));
    out.push(scrap_gear(cfg, 8, 1.6, [12.0, 6.0, 0.0], [9.2, 9.6, GROUND + 2.4]));
    // plates
    out.push(scrap_plate(cfg, 11.0, 8.0).rotate(38.0, 10.0, 20.0).translate(-5.4, 17.6, GROUND + 4.6));
    out.push(scrap_plate(cfg, 9.0, 7.0).rotate(-34.0, -22.0, -10.0).translate(-18.8, 19.8, GROUND + 6.0));
    out.push(scrap_plate(cfg, 8.0, 6.0).rotate(6.0, 0.0, -24.0).translate(20.4, 4.4, GROUND + 0.3));
    // pipes, stacked and thrown
    let tube = |l: f64, r: f64| &rod(v(0.0, 0.0, 0.0), v(l, 0.0, 0.0), r, cfg.seg(28)) - &rod(v(l - 3.0, 0.0, 0.0), v(l + 1.0, 0.0, 0.0), r - cfg.pick(0.7, 0.9), cfg.seg(28));
    for (x, y, z, a) in [(12.6, 2.6, 1.5, 2.0), (12.8, 5.4, 1.5, -2.0), (13.0, 4.0, 3.8, 1.0)] {
        out.push(tube(11.0, 1.7).rotate(0.0, 0.0, a).translate(x, y, GROUND + z - 0.2));
    }
    out.push(tube(15.0, 1.6).rotate(0.0, -38.0, 130.0).translate(-6.0, 12.4, GROUND + 1.6));
    out.push(chain(&[v(-22.0, 14.0, GROUND + 0.6), v(-21.4, 15.0, GROUND + 8.0), v(-18.6, 17.0, GROUND + 12.4), v(-18.2, 20.4, GROUND + 12.6)], &[1.2], cfg.seg(20)));
    // broken boiler drum with its gauge
    let drum = union(&[
        lathe(cfg, &[[0.0, -0.4], [3.4, -0.4], [3.4, 7.0], [2.6, 8.8], [0.0, 9.6]], 0.0, 0.0, 0.0, 40),
        torus(3.4, cfg.pick(0.5, 0.6), 12, cfg.seg(40)).translate(0.0, 0.0, 2.0),
        torus(3.4, cfg.pick(0.5, 0.6), 12, cfg.seg(40)).translate(0.0, 0.0, 6.4),
        gauge(cfg, 0.0, -3.2, 4.2, 1.7, 150.0),
    ]);
    out.push(drum.rotate(0.0, 14.0, -20.0).translate(9.4, 17.8, GROUND + 0.4));
    out.push(automaton(cfg));
    out.push(nest(cfg));
    out.push(crane_base(cfg).translate(CRANE[0], CRANE[1], 0.0));
    // sign at the end of the fence, toward the path
    out.push(union(&[bx(-0.9, 0.9, -0.9, 0.9, GROUND - 0.4, GROUND + 14.0), warning(cfg, 0.0, GROUND + 9.0, 3.4, 2).translate(0.0, -0.9, 0.0)]).translate(-21.6, 2.4, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.0, 0.0, 99.0)
}

/// The crushed automaton: on its back, a boiler plate and a gear over its legs, one eye lit.
fn automaton(cfg: &Cfg) -> Manifold {
    let lying = soldier(cfg, 3).rotate(-72.0, 0.0, 0.0);
    // its left eye is out, a dent; the right one glows: a lens with a ring and rays
    let (yaw, p) = (100.0, [4.0, 6.4, GROUND + 2.2]);
    let eye = |x: f64| v(x, -2.0, 21.8);
    let lit = union(&[
        cyl_y(0.8, 21.8, 1.15, -2.7, -1.0, 28),
        ball(cfg, 0.8, -2.7, 21.8, 0.8, [1.0; 3], 20),
        union(&(0..6).map(|k| bx(-0.3, 0.3, -2.5, -1.6, 1.0, 1.0 + cfg.pick(0.9, 1.1)).rotate(0.0, 60.0 * k as f64, 0.0).translate(0.8, 0.0, 21.8)).collect::<Vec<_>>()),
    ])
    .rotate(-72.0, 0.0, 0.0);
    let e = eye(-0.8);
    let dent = ball(cfg, e[0], e[1] - 0.5, e[2], 0.9, [1.0; 3], 20).rotate(-72.0, 0.0, 0.0);
    let load = union(&[
        scrap_plate(cfg, 12.0, 9.0).rotate(14.0, 12.0, 0.0).translate(0.4, 6.0, 1.4),
        scrap_gear(cfg, 10, 1.8, [10.0, 14.0, 0.0], [1.6, 7.0, 4.2]),
        bx(-5.0, 5.0, 3.0, 9.6, -2.4, 1.6),
    ]);
    let m = union(&[&lying - &dent, lit, load]).rotate(0.0, 0.0, yaw).translate(p[0], p[1], p[2]);
    // nothing reaches over the path
    &m ^ &bx(-23.0, 12.0, PATH + 0.8, 25.0, GROUND - 0.4, 40.0)
}

/// Nest of wire on the large heap: three eggs with cog marks and a clockwork chick.
fn nest(cfg: &Cfg) -> Manifold {
    let [x, y, z, r] = NEST;
    let q = cfg.pick(0.65, 0.8);
    let mut out = vec![lathe(cfg, &[[0.0, -7.0], [2.0, -7.0], [r + 0.2, -3.6], [r + 0.6, 0.0], [r - 0.9, 0.0], [r - 2.4, -2.2], [0.0, -2.6]], 0.0, 0.0, 0.0, 48)];
    out.push(coil(cfg, r + 0.3, q, -3.4, 1.15, 3.0));
    // loose ends stick out
    for k in 0..9 {
        let a = 40.0 * k as f64;
        let (p, s) = (polar(0.0, 0.0, r - 0.6, a), polar(0.0, 0.0, r + 2.4, a + 34.0));
        out.push(rod(v(p[0], p[1], -1.2), v(s[0], s[1], 1.2 + 0.5 * (k % 3) as f64), q, 12));
    }
    for (a, t) in [(0.0, 12.0), (100.0, -10.0)] {
        let p = polar(0.0, 0.0, 1.9, a);
        let egg = union(&[ball(cfg, 0.0, 0.0, 1.5, 1.5, [1.0, 1.0, 1.3], 32), torus(1.5, cfg.pick(0.3, 0.4), 12, 32).translate(0.0, 0.0, 1.5)]);
        out.push(egg.rotate(t, t, 0.0).translate(p[0], p[1], -2.8));
    }
    let p = polar(0.0, 0.0, 1.9, 235.0);
    out.push(chick(cfg, true).scale(0.8, 0.8, 0.8).rotate(0.0, 0.0, -20.0).translate(p[0], p[1], -2.4));
    union(&out).translate(x, y, z)
}

/// Base of the crane on the origin: a brick pier in iron hoops, the pin on its head.
fn crane_base(cfg: &Cfg) -> Manifold {
    let [r, z] = BASE;
    let a = 0.86 * r;
    let sq = [-a, a, -a, a];
    let mut out = vec![diff(&bx(-a, a, -a, a, GROUND - 0.5, z), &crate::kits::cog_house::FACES.map(|f| outer(&brick_joints(cfg, 2.0 * a, 7.0, z - 3.0), f, sq)))];
    for f in crate::kits::cog_house::FACES {
        out.push(outer(&plate(cfg, -a - 0.5, a + 0.5, GROUND - 0.5, 6.6), f, sq));
        out.push(outer(&(&bx(-a - 0.7, a + 0.7, -0.7, SINK, z - 2.6, z) + &rivet(cfg, 0.0, -0.7, z - 1.3, 0.6)), f, sq));
    }
    out.push(outer(&gauge(cfg, 0.0, 0.0, 12.4, 2.4, 60.0), "front", sq));
    out.push(outer(&riser(cfg, 0.0, 8.0, z - 3.0), "back", sq));
    out.push(outer(&valve(cfg, v(0.0, 0.0, 12.0), 1.9, 1.6), "right", sq));
    out.push(outer(&Gear { c: [0.0, 12.0], n: 7, a: 0.0 }.solid(cfg, 1.5), "left", sq));
    let [p, h] = PIN;
    out.push(lathe(cfg, &[[0.0, z - 0.5], [p, z - 0.5], [p, z + h - 0.5], [p - 0.5, z + h], [0.0, z + h]], 0.0, 0.0, 0.0, 48));
    union(&out)
}

/// The crane on the origin, its jib toward +X: turntable with a socket for the pin, engine, lattice jib, chain and claw.
fn crane(cfg: &Cfg) -> Manifold {
    let [foot, l, slope] = JIB;
    let (s, c) = slope.to_radians().sin_cos();
    let mut out = vec![lathe(cfg, &[[0.0, 0.0], [4.9, 0.0], [4.9, 2.2], [4.2, 3.0], [4.2, 5.6], [0.0, 5.6]], 0.0, 0.0, 0.0, 64)];
    out.extend((0..12).map(|k| rivet(cfg, 0.0, -4.9, 1.1, 0.5).rotate(0.0, 0.0, 30.0 * k as f64)));
    // house of the engine with a wheel on each side, its weight behind
    out.push(hull(&[bx(-4.0, 3.4, -2.6, 2.6, 5.0, 11.0), bx(-3.0, 1.6, -2.0, 2.0, 11.0, 13.6)]));
    out.push(hull(&[bx(-4.0, -2.0, -2.6, 2.6, 5.4, 11.0), bx(-7.4, -2.0, -2.6, 2.6, 8.8, 11.4)]));
    let wheel = Gear { c: [0.4, 8.4], n: 8, a: 0.0 }.solid(cfg, 1.5);
    out.extend([wheel.translate(0.0, -2.6, 0.0), Gear { c: [-0.4, 8.4], n: 8, a: 0.0 }.solid(cfg, 1.5).rotate(0.0, 0.0, 180.0).translate(0.0, 2.6, 0.0)]);
    out.push(cyl(-2.4, 0.0, 12.0, 1.0, 5.0, 24));
    out.push(lathe(cfg, &[[0.0, 16.0], [1.0, 16.0], [1.7, 17.0], [1.7, 17.8], [0.0, 17.8]], -2.4, 0.0, 0.0, 24));
    // jib
    let jib = lattice(cfg, 0.0, l, -1.9, 1.9, -1.3, 1.3);
    let other = lattice(cfg, 0.0, l, -1.9, 1.9, -1.3, 1.3).rotate(0.0, 0.0, 180.0).translate(l, 0.0, 0.0);
    out.push((&jib + &other).rotate(0.0, -slope, 0.0).translate(1.0, 0.0, foot));
    let tip = [1.0 + l * c, foot + l * s];
    let q = cfg.pick(1.0, 1.1);
    // stay from the house to the head of the jib
    out.push(strut([-1.4, 12.6], [tip[0] - 1.6, tip[1]], 0.75, -0.75, 0.75));
    out.push(cyl_y(tip[0], tip[1], 2.6, -1.4, 1.4, cfg.seg(40)));
    out.push(cyl_y(tip[0], tip[1], 1.2, -2.1, 2.1, cfg.seg(24)));
    let zc = tip[1] - 8.6;
    out.push(rod(v(tip[0], 0.0, zc + 1.6), v(tip[0], 0.0, tip[1]), q, 20));
    // the claw has just picked up a gear
    out.push(claw(cfg).translate(tip[0], 0.0, zc));
    out.push(Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.8).scale(0.95, 1.0, 0.95).rotate(0.0, 0.0, 30.0).translate(tip[0], 0.6, zc - 4.8));
    let j = join_clear(cfg);
    &union(&out) - &cyl(0.0, 0.0, -1.0, PIN[0] + j, PIN[1] + 1.0 + j, cfg.seg(48))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The way through is a grid square wide.
    #[test]
    fn path_is_clear() {
        assert!(PATH + 25.2 >= 25.4);
    }

    /// The claw swings over the fence and the heaps, and stays over the plate where it is shown.
    #[test]
    fn crane_swings_free() {
        let [foot, l, a] = JIB;
        let (s, c) = a.to_radians().sin_cos();
        let (reach, low) = (1.0 + l * c, BASE[1] + foot + l * s - 8.6 - 8.4);
        assert!(low > GROUND + 22.5, "the claw hits the fence");
        assert!(low > NEST[2] + 6.0);
        let (x, y) = (CRANE[0] + reach * TURN.to_radians().cos(), CRANE[1] + reach * TURN.to_radians().sin());
        assert!(x.abs() + 6.0 < 25.4 && y.abs() + 6.0 < 25.4);
    }

    #[test]
    fn small_parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1);
            for (name, m) in [("plate", scrap_plate(cfg, 11.0, 8.0)), ("fence", fence(cfg, -25.0, 24.8, rng)), ("nest", nest(cfg)), ("automaton", automaton(cfg))] {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}");
                assert!(name != "automaton" || bounds(&m)[1] > PATH);
            }
        }
    }
}
