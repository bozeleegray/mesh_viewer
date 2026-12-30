//! Haunted Gothic Town (#141), batch 5: Stopped Clock Tower (#154), 2x2. A square stone tower whose four dials stand at
//! midnight: keeper's room with a solid stair, clock room with the gear train, its weight and a pendulum that hangs
//! still in mid-swing, bell chamber with a cracked bell between four gargoyles, bent slate spire. A goblin that came to steal
//! the hands of the clock dangles from the big hand of the front dial; a raven on the rim eyes its fingers.
//!
//! Units mm, Z up, front = -Y. Prints: base, clock, belfry, spire.
use crate::geom::v;
use crate::kits::capital::{bell, chest, stool, table};
use crate::kits::eth_house::{buttress, string_course};
use crate::kits::gothic::{
    Wear, ZF, ZG, bare_tree, boarded, cobweb, dead_ivy, doorway, fence, floor_joints, floor_lip, grave, shut_shutters,
    stone_skin, storey, wet_plate, window,
};
use crate::kits::gothic_props::raven;
use crate::kits::gothic_trades::{all_round, candle, closed_stair, dial, spire, spouting_gargoyle, vane_raven};
use crate::kits::infernal::cog;
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin::crack;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, chain, cone, cyl, cyl_y, diff, rod, rope, sphere, union};
use crate::kits::village_props::ladder;
use crate::kits::war::{Mood, goblin_head};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half width of the tower, its walls, the heights at which its floors meet.
const A: f64 = 16.0;
const R: [f64; 4] = [-A, A, -A, A];
const Z1: f64 = 38.0;
const Z2: f64 = 74.0;
const Z3: f64 = 104.0;
/// Middle of the dials, and their radius without the rim.
const ZD: f64 = 57.0;
const RD: f64 = 9.4;
/// Ways through the floors [x0, x1, y0, y1].
const HATCH1: [f64; 4] = [6.9, 13.6, -1.0, 9.2];
const HATCH2: [f64; 4] = [-12.6, -6.4, 5.4, 11.8];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(154);
    let rng = &mut rng;
    let stair = bx(HATCH1[0] - 0.6, 14.6, HATCH1[2] - 0.5, 14.6, Z1 - 5.0, Z1 + 1.0);
    let clock = &clock(cfg, rng) + &floor_lip(R, Z1, &[stair]);
    let belfry = &belfry(cfg, rng) + &floor_lip(R, Z2, &[]);
    filled(vec![("base", base(cfg, rng)), ("clock", clock), ("belfry", belfry), ("spire", spire(cfg, A, Z3, 40.0, 1.4, 2.6, rng))])
}

fn on(m: Manifold, face: &str) -> Manifold {
    face_xf(&m, face, R[0], R[1], R[2], R[3])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let side = window(0.0, 14.0, 5.6, 14.0);
    let ops = [("front", vec![doorway(0.0, ZF, 11.0, 30.0)]), ("left", vec![side]), ("right", vec![window(-5.0, 16.0, 5.0, 13.0)]), ("back", vec![side])];
    let wear = [
        ("left", vec![Wear::Crack(vec![[7.0, 37.0], [5.6, 30.0], [7.6, 23.0], [6.0, 16.0]])]),
        ("back", vec![Wear::Crack(vec![[-7.0, 36.0], [-5.8, 28.0], [-7.4, 20.0]])]),
    ];
    let shell = storey(cfg, R, [1.4, Z1, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, Z1), rng);
    let support = buttress(cfg, 33.0, 3.6, 3.4, false).translate(0.0, 0.0, 1.7);
    let supports = all_round(A, &union(&[-13.4, 13.4].map(|u| support.translate(u, 0.0, 0.0))));
    let gear = |r: f64, n: i64| cog(cfg, r, -0.7, 0.7, n, 0.32, 4);
    union(&[
        wet_plate(cfg, G, G, rng, &[R], &[[-9.0, -21.6, 2.8], [21.4, 4.0, 2.4], [-21.6, 11.0, 2.2]], 14),
        diff(&shell, &flag_joints(cfg, -13.6, 13.6, -13.6, 13.6, ZF, rng, 5.6, &[])),
        supports,
        bx(-7.4, 7.4, -19.8, -15.8, 1.2, ZG + 0.5),
        on(shut_shutters(cfg, &side), "left"),
        on(boarded(cfg, &side, 3, rng), "back"),
        on(dead_ivy(cfg, &[[-7.0, 2.0], [-5.6, 9.0], [-7.6, 16.0], [-6.0, 23.0], [-7.2, 30.0]], rng), "left"),
        on(dead_ivy(cfg, &[[6.6, 2.0], [8.0, 9.0], [6.4, 17.0], [7.8, 25.0]], rng), "back"),
        // keeper's room: stair, workbench with spare wheels, chest, stool
        closed_stair(cfg, [7.0, 13.8], [-12.0, 9.0, 13.8], [ZF, Z1 - 0.6], 11),
        table(cfg, -10.2, 4.0, ZF, 6.4, 13.0, 6.6),
        gear(2.8, 9).rotate(90.0, 0.0, 0.0).translate(-10.4, 0.6, ZF + 7.2),
        gear(1.9, 7).rotate(90.0, 0.0, 0.0).translate(-9.8, 6.0, ZF + 7.2),
        candle(cfg, -11.4, 9.0, ZF + 6.6, 0.9, 3.0),
        stool(cfg, -4.2, 3.0, ZF, 4.4),
        chest(cfg, -6.4, -1.8, 9.4, 13.7, ZF, 4.0),
        gear(3.0, 10).rotate(12.0, 0.0, 0.0).translate(2.6, 12.4, ZF + 3.9),
        cobweb(cfg, v(-11.6, -11.6, ZF + 16.0), &[v(-13.8, -7.4, ZF + 18.0), v(-13.8, -9.0, ZF + 11.0), v(-10.2, -13.8, ZF + 10.0), v(-7.6, -13.8, ZF + 17.0)]),
        // yard: railing with graves in front, a dead tree
        fence(cfg, 9.4, 25.0, ZG, 9.0).translate(0.0, -24.0, 0.0),
        grave(cfg, 0, 8.0).translate(-21.4, 20.0, ZG),
        grave(cfg, 2, 9.0).rotate(0.0, 0.0, 7.0).translate(14.6, -21.2, ZG),
        bare_tree(cfg, v(-21.0, -20.4, 1.7), 27.0, [-25.0, -15.0, -25.0, -13.0, 31.0], rng),
    ])
}

fn clock(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z1 + 2.0;
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.0, z - 3.0], [u - 0.6, z - 6.0]]);
    let wear = [("front", vec![crack(-11.0, 72.0)]), ("right", vec![crack(10.6, 48.0)]), ("left", vec![crack(-10.4, 72.0)])];
    let shell = storey(cfg, R, [Z1, Z2, zf], &[], &wear, "stone", &stone_skin(cfg, Z1 + 2.4, Z2), rng);
    let [hx0, hx1, hy0, hy1] = HATCH1;
    let g = cfg.pick(0.17, 0.28);
    let rail = &bx(hx0 - 1.5, hx0, hy0 - 0.4, hy1, zf - 0.4, zf + 7.0)
        - &union(&[2.2, 4.4, 6.6, 8.6].map(|d| bx(hx0 - 2.5, hx0 - 1.2, hy0 + d - g, hy0 + d + g, zf + 0.8, zf + 5.8)));
    union(&[
        diff(&shell, &[floor_joints(cfg, R, zf), bx(hx0, hx1, hy0, hy1, Z1 - 1.0, zf + 1.0)]),
        string_course(R, Z1 + 1.9, 1.3, 2.0),
        all_round(A, &dial(cfg, 0.0, ZD, RD)),
        on(clock_thief(cfg), "front"),
        on(watching_raven(cfg), "front"),
        rail,
        ladder(cfg, [-1.0, 8.6, zf - 0.4], [-9.4, 8.6, Z2 - 0.8], 4.4, 8, 0.7, 0.55, 0.0),
        movement(cfg, zf),
        cobweb(cfg, v(-11.8, -11.4, zf + 24.0), &[v(-13.8, -7.0, zf + 27.0), v(-13.8, -9.0, zf + 18.0), v(-10.0, -13.8, zf + 17.0), v(-6.0, -13.8, zf + 26.0)]),
    ])
}

/// Gear train in its iron frame on the floor at zf: great wheel with the drum and its weight, second wheel, escape wheel,
/// arbor to the front dial, pendulum stopped to one side.
fn movement(cfg: &Cfg, zf: f64) -> Manifold {
    let (lo, hi) = (zf + 10.0, ZD);
    let (great, second) = ([-3.0, lo], [4.9, hi]);
    let (ya, yb) = (-3.0, 4.0);
    let b = 0.75;
    let mut parts = Vec::new();
    for y in [ya, yb] {
        parts.extend([-8.2, 3.0].map(|x| bx(x - b, x + b, y - b, y + b, zf - 0.4, hi + 2.4)));
        parts.push(bx(-9.0, 3.8, y - b, y + b, lo - 0.9, lo + 0.9));
        parts.push(bx(-9.0, 6.4, y - b, y + b, hi - 0.9, hi + 0.9));
        parts.push(bx(-9.6, 4.4, y - 1.3, y + 1.3, zf - 0.4, zf + 1.0));
        parts.extend([-8.2, 3.0].map(|x| sphere(1.15, 14).translate(x, y, hi + 3.0)));
    }
    let arbor = |[x, z]: [f64; 2], r: f64| cyl_y(x, z, r, ya - 1.6, yb + 1.6, 14);
    parts.extend([
        arbor(great, 0.8),
        arbor(second, 0.75),
        cog(cfg, 6.0, 0.0, 1.8, 18, 0.24, 6).translate(great[0], 0.0, great[1]),
        cog(cfg, 3.2, 0.0, 1.8, 10, 0.3, 4).translate(second[0], 0.0, second[1]),
        // escape wheel over the pendulum's axle
        cog(cfg, 2.4, -1.6, -0.3, 8, 0.34, 3).translate(second[0], 0.0, second[1]),
        cyl_y(great[0], great[1], 2.0, 1.7, yb, 24),
        // arbor to the front dial, with its wheel
        cyl_y(0.0, hi, 0.8, -A + 1.4, ya, 14),
        cog(cfg, 3.0, -8.4, -7.0, 10, 0.34, 4).translate(0.0, 0.0, hi),
        cyl_y(0.0, hi, 2.6, -14.0, -12.6, 24),
    ]);
    // the weight has run down to the floor; the rope of the second one is torn
    let weight = |x: f64, z: f64| union(&[cyl(x, 2.8, z, 1.4, 5.4, 20), cone(x, 2.8, z + 5.39, 1.4, 0.7, 0.9, 20)]);
    parts.extend([weight(-0.9, zf - 0.3), rope(&[v(-1.0, 2.8, lo), v(-0.9, 2.8, zf + 5.4)], cfg.pick(0.5, 0.65))]);
    parts.push(rope(&[v(-1.8, 2.8, lo - 1.0), v(-1.7, 2.8, zf + 1.2)], cfg.pick(0.5, 0.65)));
    // pendulum: rod, disc with a raised rim; threads tie it to the frame
    let (top, bob) = (v(-5.8, -1.5, hi), v(-9.8, -1.5, zf + 4.2));
    let disc = union(&[cyl_y(bob[0], bob[2], 2.5, -2.3, -0.7, 32), cyl_y(bob[0], bob[2], 1.4, -2.7, -0.3, 24)]);
    parts.extend([cyl_y(top[0], hi, 0.8, ya, yb, 14), rod(top, bob, cfg.pick(0.65, 0.8), 14), disc]);
    let hub = v(-9.0, -1.5, zf + 6.8);
    parts.push(cobweb(cfg, hub, &[v(-8.4, -2.8, zf + 12.0), v(-13.8, -2.6, zf + 11.0), v(-13.8, -1.0, zf + 6.0)]));
    union(&parts)
}

fn belfry(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z2 + 2.0;
    let light = doorway(0.0, zf + 4.0, 13.0, 16.0);
    let ops = ["front", "right", "back", "left"].map(|f| (f, vec![light]));
    let shell = storey(cfg, R, [Z2, Z3, zf], &ops, &[], "stone", &stone_skin(cfg, Z2 + 2.4, Z3), rng);
    let [hx0, hx1, hy0, hy1] = HATCH2;
    // sill of the openings
    let sill = bx(-8.6, 8.6, -1.3, 0.4, zf + 2.8, zf + 4.0);
    let zb = Z3 - 6.6;
    let r = cfg.pick(0.5, 0.65);
    let cracked = crack(cfg, &[[0.6, 0.0], [-0.3, -1.4], [0.7, -3.0], [0.0, -5.0]], 0.0, 1.2).translate(0.4, -4.4, zb - 4.8);
    let mut parts = vec![
        diff(&shell, &[floor_joints(cfg, R, zf), bx(hx0, hx1, hy0, hy1, Z2 - 1.0, zf + 1.0)]),
        string_course(R, Z2 + 1.9, 1.3, 2.0),
        all_round(A, &sill),
        // coaming of the hatch
        &bx(hx0 - 0.9, hx1 + 0.9, hy0 - 0.9, hy1 + 0.9, zf - 0.4, zf + 0.8) - &bx(hx0, hx1, hy0, hy1, zf - 1.0, zf + 2.0),
        // headstock in the walls, bell with its straps and clapper
        bx(-13.8, 13.8, -1.3, 1.3, zb, zb + 3.0),
        &bell(cfg, 0.0, 0.0, zb + 0.1, 5.6, 9.0) - &cracked,
        cyl(0.0, 0.0, zb - 11.2, 0.8, 4.0, 14),
        sphere(1.3, 16).translate(0.0, 0.0, zb - 11.2),
        vane_raven(cfg).rotate(0.0, 0.0, 60.0).translate(4.0, -15.0, zf + 4.0),
        vane_raven(cfg).rotate(0.0, 0.0, 200.0).translate(8.0, 0.0, zb + 3.0),
        // what is left of the bell rope
        chain(&[v(-9.0, 0.0, zb + 0.4), v(-9.2, 0.3, zb - 6.0), v(-8.7, 0.0, zb - 11.0)], &[r, r, r + 0.3], 10),
    ];
    parts.extend([-2.6, 2.6].map(|x| bx(x - 0.8, x + 0.8, -1.7, 1.7, zb - 0.4, zb + 3.4)));
    // a gargoyle on a corbel at every corner
    let beast = &spouting_gargoyle(cfg, 0.62) + &cone(0.0, 0.0, -4.4, 0.8, 3.8, 4.5, 24);
    for (sx, sy, turn) in [(-1.0, -1.0, -45.0), (1.0, -1.0, 45.0), (1.0, 1.0, 135.0), (-1.0, 1.0, 225.0)] {
        parts.push(beast.rotate(0.0, 0.0, turn).translate(sx * 16.8, sy * 16.8, zf + 5.0));
    }
    union(&parts)
}

/// Ellipsoid with the half axes r round p.
fn ell(cfg: &Cfg, p: [f64; 3], r: [f64; 3]) -> Manifold {
    sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2])
}

/// The goblin on the front dial, face-local: both fists round the big hand, its back on the hub, one foot on the rim, the other
/// one in the air. The wrench it meant to use is still in its belt.
fn clock_thief(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let p = |x: f64, y: f64, z: f64| v(x, y, ZD + z);
    let mut out = vec![
        // chest, belly, breeches
        chain(&[p(0.0, -2.9, 0.4), p(0.1, -3.0, -1.6), p(0.1, -2.9, -3.4)], &[1.25, 1.4, 1.3], s),
        // belt with its buckle
        cyl(0.1, -2.95, ZD - 2.9, 1.55, 0.9, cfg.seg(24)),
        bx(-0.5, 0.7, -4.8, -4.2, ZD - 3.0, ZD - 1.9),
        goblin_head(cfg, Mood::Terror, [v(2.2, 0.0, -0.8), v(3.3, 0.2, -1.8)]).translate(0.0, -3.3, ZD + 3.0),
    ];
    for q in [-1.0, 1.0] {
        // one fist above the other
        let fist = p(q * 0.4, -2.5, 6.5 + 0.5 * q);
        out.push(chain(&[p(q * 1.1, -2.9, 0.8), p(q * 2.4, -3.1, 3.7), fist], &[0.75, 0.62, 0.6], s));
        out.push(ell(cfg, fist.0, [0.85, 0.85, 0.75]));
    }
    // the foot on the rim, and the one that kicks
    out.push(chain(&[p(0.8, -2.9, -3.6), p(1.6, -4.0, -6.6), p(1.5, -2.0, -9.0)], &[0.95, 0.75, 0.6], s));
    out.push(ell(cfg, [1.6, -2.1, ZD - 9.4], [0.75, 1.3, 0.6]));
    out.push(chain(&[p(-0.7, -2.9, -3.6), p(-2.6, -4.2, -5.4), p(-4.4, -3.4, -7.4)], &[0.95, 0.75, 0.6], s));
    out.push(ell(cfg, [-4.9, -3.9, ZD - 7.8], [0.8, 1.2, 0.6]));
    // the wrench across the belt, its jaw beside the hip
    let (tail, jaw) = (p(1.9, -3.9, -4.0), p(-2.6, -3.9, -1.0));
    out.push(chain(&[tail, jaw], &[cfg.pick(0.5, 0.6)], s));
    let ring = cyl_y(jaw[0], jaw[2], 1.35, jaw[1] - 0.6, jaw[1] + 0.6, 24);
    out.push(&ring - &bx(-0.5, 0.5, -1.0, 1.0, 0.0, 3.0).rotate(0.0, -56.0, 0.0).translate(jaw[0], jaw[1], jaw[2]));
    union(&out)
}

/// The raven, face-local: on the rim to the right of the hands, bent over the fingers.
fn watching_raven(cfg: &Cfg) -> Manifold {
    let x: f64 = 6.0;
    let r = RD + cfg.pick(1.0, 1.3);
    raven(cfg).rotate(25.0, 0.0, 0.0).rotate(0.0, 0.0, -90.0).translate(x, -1.0, ZD + (r * r - x * x).sqrt() - 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// The goblin is one body, and dial, goblin and raven hold together.
    #[test]
    fn the_thief_hangs_on_the_clock() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            assert_eq!(bodies(&clock_thief(cfg)), 1, "fdm {fdm}");
            let dial = dial(cfg, 0.0, ZD, RD);
            assert_eq!(bodies(&(&dial + &clock_thief(cfg))), 1, "goblin, fdm {fdm}");
            assert_eq!(bodies(&(&dial + &watching_raven(cfg))), 1, "raven, fdm {fdm}");
            // the raven looks, it does not touch
            assert!((&clock_thief(cfg) ^ &watching_raven(cfg)).is_empty(), "fdm {fdm}");
        }
    }
}
