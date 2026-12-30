//! Raised railway of the Clockwork Artificer Town: section, joints, arches, ladder, shared by the straight and the curved module.
//! (Rust only)
use crate::kits::cog::{brick_joints, plate, rivet, upright, Gear, GROUND, SINK};
use crate::kits::cog_house::{outline, railing, studs, Head};
use crate::kits::cog_works::{GAUGE, RAIL};
use crate::kits::village::{arange, bx, cyl_x, rod, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::geom::v;
use crate::{Cfg, Manifold};

/// Top of the deck, half its width, half the width of the piers, crown of the arches.
pub const DECK: f64 = 47.0;
pub const EDGE: f64 = 10.6;
pub const BODY: f64 = 7.0;
pub const CROWN: f64 = 40.0;
/// Outer lines of the section (from the middle of the track, z), from the pier up: the deck spreads at 45 degrees.
pub const SPREAD: [[f64; 2]; 3] = [[BODY, CROWN + 0.4], [EDGE, CROWN + 4.0], [EDGE, DECK]];
/// Joints of an end: distance from the middle of the track, depth, width of the bar, radius of the bulb, reach.
pub const JOINT: [f64; 5] = [7.6, 2.4, 1.6, 1.6, 3.0];

/// Cutter for the two joints of an end whose middle is (x, y) and that looks toward `ang`.
pub fn joints(cfg: &Cfg, [x, y, ang]: [f64; 3]) -> Manifold {
    let [off, depth, bar, r, reach] = JOINT;
    union(&[-off, off].map(|o| dogbone_socket(cfg, [0.0, o, 0.0], DECK, depth, bar, r, reach))).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn clip(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let [_, depth, bar, r, reach] = JOINT;
    dogbone_clip(cfg, x, y, z, 0.0, depth, bar, r, reach)
}

/// Opening of an arch w wide, face-local, between y0 and y1.
pub fn arch(cfg: &Cfg, x: f64, w: f64, y0: f64, y1: f64) -> Manifold {
    outline(cfg, [x, GROUND, w, CROWN - GROUND], Head::Round, 0.0, y0, y1)
}

/// Dress of a side of the viaduct, face-local, 2e long: iron ribs with rivets round the arches, `piers` with a gear in the spandrel
/// and a plate at the foot. The second solid holds the joints of the bricks, to be cut.
pub fn side(cfg: &Cfg, e: f64, w: f64, arches: &[f64], piers: &[f64]) -> [Manifold; 2] {
    let mut out = Vec::new();
    for &x in arches {
        let o = [x, GROUND - 0.5, w, CROWN - GROUND + 0.5];
        out.extend([outline(cfg, o, Head::Round, 1.7, -0.9, SINK), studs(cfg, o, Head::Round, 0.85, GROUND + 3.0)]);
    }
    for &x in piers {
        out.push(Gear { c: [x, CROWN - 5.6], n: 7, a: 0.0 }.solid(cfg, 1.5));
        out.push(rivet(cfg, x, 0.0, CROWN - 12.0, 0.7));
        out.push(plate(cfg, x - 2.4, x + 2.4, GROUND - 0.5, 9.0));
    }
    [union(&out), brick_joints(cfg, 2.0 * e, GROUND + 1.0, CROWN - 0.4)]
}

/// Straight track along X: rails and ballast between sleepers. The first solid is to be added to the deck, the second to be cut from
/// it before.
pub fn track(x0: f64, x1: f64) -> [Manifold; 2] {
    let rails = [-GAUGE / 2.0, GAUGE / 2.0].map(|y| bx(x0, x1, y - RAIL[0] / 2.0, y + RAIL[0] / 2.0, DECK - 0.6, DECK + RAIL[1]));
    let gaps: Vec<Manifold> = arange(x0 + 2.2, x1 - 1.0, 4.2).into_iter().map(|x| bx(x - 1.1, x + 1.1, -5.0, 5.0, DECK - 0.4, DECK + 1.0)).collect();
    [union(&rails), union(&gaps)]
}

/// Maintenance ladder on the side toward -Y of a pier at x = 0, from the ground over the edge of the deck, with stays to the pier.
pub fn ladder(cfg: &Cfg) -> Manifold {
    let (y0, y1) = (-EDGE - 1.3, -EDGE + 0.3);
    let r = cfg.pick(0.6, 0.7);
    let ym = (y0 + y1) / 2.0;
    let mut out = Vec::new();
    for x in [-2.2, 2.2] {
        out.push(bx(x - 0.7, x + 0.7, y0, y1, GROUND - 0.4, DECK + 8.6));
        out.extend([14.0, 30.0].map(|z| rod(v(x, ym, z), v(x, ym + 6.8, z - 6.8), 0.8, 16)));
    }
    out.extend(arange(GROUND + 3.4, DECK + 4.0, 3.8).into_iter().map(|z| cyl_x(ym, z, r, -2.4, 2.4, cfg.seg(16))));
    union(&out)
}

/// Rail through the points (x, y) on the deck.
pub fn guard(cfg: &Cfg, pts: &[[f64; 2]]) -> Manifold {
    railing(cfg, &pts.iter().map(|p| [p[0], p[1], DECK]).collect::<Vec<_>>(), 8.6)
}

/// Section of the deck along X from x0 to x1.
pub fn deck(x0: f64, x1: f64) -> Manifold {
    let mut p = vec![[-BODY, CROWN - 0.6], [BODY, CROWN - 0.6]];
    p.extend(SPREAD);
    p.extend(SPREAD.iter().rev().map(|q| [-q[0], q[1]]));
    // the prism runs along Y; the turn maps its x to y
    upright(&p, -x1, -x0).rotate(0.0, 0.0, 90.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::cog_works::{tram, CAR};
    use crate::kits::village::bounds;

    /// Two ends that meet take the same clips; the deck keeps material below and beside the sockets.
    #[test]
    fn joints_match() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let ends = &joints(cfg, [0.0, 0.0, 0.0]) + &joints(cfg, [0.0, 0.0, 180.0]);
            for y in [-JOINT[0], JOINT[0]] {
                assert!((&clip(cfg, 0.0, y, DECK - JOINT[1]) - &ends).volume() < 1e-6, "the clip does not fit");
            }
            let b = bounds(&joints(cfg, [0.0, 0.0, 0.0]));
            assert!(b[4] < EDGE - 0.9, "the socket breaks through the edge: {b:?}");
            // the slope below the outer edge of the socket
            assert!(b[2] - (CROWN + 0.4 + b[4] - BODY) > 0.8, "the socket breaks through the underside");
        }
    }

    /// The tram runs on the raised track and passes the guards.
    #[test]
    fn tram_fits_the_deck() {
        let cfg = &Cfg { draft: true, ..Cfg::default() };
        let [rails, gaps] = track(-37.9, 37.9);
        let way = &(&deck(-37.9, 37.9) - &gaps) + &rails;
        let guards = [-1.0, 1.0].map(|s| guard(cfg, &[[-30.0, s * (EDGE - 0.6)], [0.0, s * (EDGE - 0.6)], [30.0, s * (EDGE - 0.6)]]));
        let way = &way + &union(&guards);
        assert_eq!(way.decompose().len(), 1);
        let car = tram(cfg).translate(0.0, 0.0, DECK + RAIL[1]);
        assert!((&car ^ &way).volume() < 1e-6);
        assert!(CAR[1] + 0.2 < EDGE - 0.6 - 1.05, "the car scrapes the guards");
        assert!(CROWN - GROUND >= 36.0);
    }

    #[test]
    fn dress_is_attached() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [add, _] = side(cfg, 37.9, 28.0, &[-17.2, 17.2], &[0.0]);
            let wall = &bx(-37.9, 37.9, 0.0, 3.0, GROUND, CROWN + 3.0) + &add;
            assert_eq!(wall.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1);
            assert_eq!(ladder(cfg).decompose().len(), 1);
        }
    }
}
