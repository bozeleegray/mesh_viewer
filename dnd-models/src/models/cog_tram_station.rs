//! Tram Station (#1620), 3x2. Pieces: station, canopy, tram.
//!
//! The track lies as far from the edge of the plate as the one before the Great Clock Hall. The canopy of iron and glass lifts off
//! its columns; the car rolls on the rails.
use crate::kits::cog::{brick_joints, dial, gauge, plate, rivet, street, upright, Gear, GROUND, SINK};
use crate::kits::cog_house::{lamp, outline, partition, riser, studs, Head, GEAR};
use crate::kits::cog_works::{crate_box, lattice, strut, tram, GAUGE, RAIL, TRACK};
use crate::kits::capital::bench;
use crate::kits::infernal::outer;
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, hull, torus, union, CLEAR};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Middle of the track.
const Y: f64 = -25.4 + TRACK;
/// The platform (x0, x1, y0, y1) and its top.
const P: [f64; 4] = [-37.4, 37.4, -9.8, 24.4];
const ZP: f64 = 8.4;
/// Rear wall (x0, x1, y0, y1); its head and those of the columns carry the canopy.
const WALL: [f64; 4] = [-31.0, 31.0, 19.4, 21.8];
const HEAD: f64 = 44.0;
/// Columns: their x, their y, their radius, height and radius of the pins on them.
const COLUMNS: [f64; 4] = [-28.4, -9.8, 9.8, 28.4];
const CY: f64 = -5.4;
const PIN: [f64; 2] = [1.6, 1.3];
/// Canopy (x0, x1, y0, y1), height of its frame; three gables side by side.
const C: [f64; 4] = [-30.6, 30.6, -8.8, 22.4];
const BEAM: f64 = 2.6;
const GABLES: usize = 3;
/// The signal at the end of the platform.
const SIGNAL: [f64; 2] = [34.4, -5.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1620);
    filled(vec![("station", station(cfg, &mut rng)), ("canopy", canopy(cfg)), ("tram", tram(cfg).translate(-4.0, Y, GROUND + RAIL[1]))])
}

fn station(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rails = [Y - GAUGE / 2.0, Y + GAUGE / 2.0];
    let keep = [[P[0] - 0.6, P[1] + 0.6, P[2] - 0.6, P[3] + 0.9]];
    let mut out = vec![street(cfg, 3.0, 2.0, &rails, &keep, rng)];
    // platform: brick sides, flags, a studded edge; three steps at the left end
    let (l, d) = (P[1] - P[0], P[3] - P[2]);
    let mut cuts = Vec::new();
    for (f, w) in [("front", l), ("back", l), ("left", d), ("right", d)] {
        cuts.push(outer(&brick_joints(cfg, w, GROUND, ZP - 1.4), f, P));
    }
    let g = cfg.pick(0.18, 0.26);
    let (y0, y1) = (P[2] + 3.2, P[3] - 0.8);
    cuts.extend(arange(y0, y1, 6.4).into_iter().map(|y| bx(P[0] + 0.8, P[1] - 0.8, y - g, y + g, ZP - 0.35, ZP + 1.0)));
    for (k, y) in arange(y0, y1, 6.4).into_iter().enumerate() {
        cuts.extend(arange(P[0] + 4.0 + 3.6 * (k % 2) as f64, P[1] - 1.0, 7.2).into_iter().map(|x| bx(x - g, x + g, y, (y + 6.4).min(y1), ZP - 0.35, ZP + 1.0)));
    }
    let rise = (ZP - GROUND) / 4.0;
    cuts.extend((0..3).map(|k| bx(P[0] - 1.0, P[0] + 2.2 * (3 - k) as f64, 2.0, 16.0, GROUND + rise * (k + 1) as f64, ZP + 1.0)));
    out.push(diff(&bx(P[0], P[1], P[2], P[3], GROUND - 0.5, ZP), &cuts));
    out.push(bx(P[0], P[1], P[2] - 0.2, P[2] + 1.6, ZP - 1.3, ZP + 0.2));
    out.extend(arange(P[0] + 1.4, P[1], 2.9).into_iter().map(|x| ball(cfg, x, P[2] + 0.8, ZP + 0.2, cfg.pick(0.5, 0.6), [1.0, 1.0, 0.7], 12)));

    out.push(rear_wall(cfg));
    // columns: a gear as collar, brackets at 45 degrees toward the track and along it
    for x in COLUMNS {
        let prof = [[0.0, ZP - 0.5], [2.4, ZP - 0.5], [2.4, ZP + 1.0], [1.5, ZP + 2.4], [1.5, HEAD - 5.0], [2.6, HEAD - 3.9], [2.6, HEAD], [PIN[1], HEAD], [PIN[1], HEAD + PIN[0] - 0.4], [PIN[1] - 0.4, HEAD + PIN[0]], [0.0, HEAD + PIN[0]]];
        out.push(lathe(cfg, &prof, x, CY, 0.0, 40));
        out.push(Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.2).scale(0.6, 0.6, 1.0).rotate(-90.0, 0.0, 0.0).translate(x, CY, ZP + 12.0));
    }
    // benches with their backs to the wall, trunks, a weighing machine
    for x in [-19.0, 19.0] {
        out.push(bench(cfg, x - 7.0, x + 7.0, WALL[2] - 3.6, ZP, 5.0, 4.0));
        out.push(bx(x - 7.0, x + 7.0, WALL[2] - 1.0, WALL[2] + 0.4, ZP + 7.0, ZP + 11.0));
        out.extend([-5.0, 0.0, 5.0].map(|d| rivet(cfg, x + d, WALL[2] - 1.0, ZP + 9.0, 0.5)));
    }
    out.push(crate_box(cfg, [-15.4, 4.0, ZP], [7.6, 4.6, 5.4], 12.0));
    out.push(crate_box(cfg, [-15.8, 4.2, ZP + 5.4], [5.4, 3.6, 3.2], -10.0));
    out.push(scale_machine(cfg).translate(18.4, 4.4, ZP));
    out.push(signal(cfg).translate(SIGNAL[0], SIGNAL[1], ZP));
    out.push(lamp(cfg, -34.4, -5.8, 26.0).translate(0.0, 0.0, ZP - GROUND));
    &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 99.0)
}

/// Brick wall behind the platform: clock, two round-headed doorways, a timetable; on its rear the works of the clock.
fn rear_wall(cfg: &Cfg) -> Manifold {
    let w = WALL;
    let e = (w[1] - w[0]) / 2.0;
    let door = |x: f64| [x, ZP, 9.0, 27.0];
    let mut front = vec![plate(cfg, -e, e, ZP - 0.5, ZP + 2.4), bx(-e - 0.4, e + 0.4, -0.7, SINK, HEAD - 2.4, HEAD), dial(cfg, 0.0, 34.0, 6.6, [120.0, 0.0])];
    // timetable below the clock: a board with rows of slots
    let rows: Vec<Manifold> = (0..5).map(|k| ZP + 8.0 + 2.2 * k as f64).flat_map(|z| [bx(-4.2, -0.6, -2.0, -0.7, z, z + 1.0), bx(0.2, 4.2, -2.0, -0.7, z, z + 1.0)]).collect();
    front.push(&bx(-5.6, 5.6, -1.2, SINK, ZP + 6.0, ZP + 19.6) - &union(&rows));
    let mut back = vec![plate(cfg, -e, e, ZP - 0.5, ZP + 2.4), bx(-e - 0.4, e + 0.4, -0.7, SINK, HEAD - 2.4, HEAD)];
    let big = Gear { c: [0.0, 34.0], n: 14, a: 0.0 };
    back.extend([big.solid(cfg, GEAR), big.next(-80.0, 10, 0.4).solid(cfg, GEAR), big.next(200.0, 8, 0.4).solid(cfg, GEAR), big.next(-20.0, 8, 0.4).solid(cfg, GEAR)]);
    back.extend([-20.0, 20.0].map(|x| riser(cfg, x, ZP + 4.0, HEAD - 4.0)));
    let mut holes = Vec::new();
    for s in [-1.0, 1.0] {
        let o = door(s * 25.4);
        for f in [&mut front, &mut back] {
            f.extend([outline(cfg, o, Head::Round, 0.9, -0.8, SINK), studs(cfg, o, Head::Round, 0.45, ZP + 4.0)]);
        }
        holes.push(outer(&outline(cfg, o, Head::Round, 0.0, -4.0, 7.0), "front", w));
    }
    let mid = [19.0, 27.4, 3.6];
    let mut bars = Vec::new();
    for s in [-1.0, 1.0] {
        // round windows over the benches
        let [frame, cut, cross] = crate::kits::cog::porthole(cfg, s * mid[0], mid[1], mid[2], w[3] - w[2]);
        front.push(frame.clone());
        holes.push(outer(&cut, "front", w));
        bars.push(outer(&cross, "front", w));
    }
    let m = union(&[partition(cfg, w, ZP - 0.5, HEAD), outer(&union(&front), "front", w), outer(&union(&back), "back", w)]);
    union(&[vec![diff(&m, &holes)], bars].concat())
}

/// Weighing machine on the origin: a column with a dial over its plate.
fn scale_machine(cfg: &Cfg) -> Manifold {
    union(&[
        bx(-2.6, 2.6, -3.4, 2.4, -0.4, 1.0),
        lathe(cfg, &[[0.0, 0.5], [1.6, 0.5], [1.1, 2.0], [1.1, 11.0], [0.0, 11.0]], 0.0, 0.8, 0.0, 24),
        cyl_y(0.0, 13.4, 3.0, -0.6, 2.0, cfg.seg(40)),
        gauge(cfg, 0.0, -0.4, 13.4, 2.7, 65.0),
        ball(cfg, 0.0, 0.8, 16.8, 0.9, [1.0; 3], 16),
    ])
}

/// Signal on the origin, 46 high: a lattice post, two arms that reach across the track, lamps, a rod and lever.
fn signal(cfg: &Cfg) -> Manifold {
    let mut out = vec![lathe(cfg, &[[0.0, -0.5], [2.4, -0.5], [2.4, 1.0], [1.4, 2.2], [1.1, 20.0], [1.0, 44.0], [1.6, 44.8], [0.8, 46.6], [0.0, 47.4]], 0.0, 0.0, 0.0, 32)];
    let t = cfg.pick(0.55, 0.65);
    for (z, a) in [(41.0, 0.0), (32.0, 38.0)] {
        // arm with its spectacle
        let arm = union(&[
            &bx(0.0, 9.4, -t, t, -1.1, 1.1) - &bx(7.4, 8.2, -9.0, -t + 0.3, -2.0, 2.0),
            &cyl_y(-2.4, 0.0, 1.9, -t, t, 28) - &cyl_y(-2.4, 0.0, 0.9, -9.0, 9.0, 20),
            cyl_y(0.0, 0.0, 1.5, -t - 0.6, t + 0.6, 24),
        ]);
        out.push(arm.rotate(0.0, a, 0.0).translate(0.0, -0.9, z).rotate(0.0, 0.0, -90.0));
    }
    out.push(bx(1.0, 2.2, -0.6, 0.6, 5.0, 34.0));
    out.push(hull(&[bx(-0.5, 2.4, -0.6, 0.6, 4.0, 6.0), bx(-0.5, 0.0, -0.6, 0.6, 1.6, 1.7)]));
    out.push(torus(1.4, cfg.pick(0.45, 0.55), 12, cfg.seg(24)).translate(0.0, 0.0, 24.0));
    union(&out)
}

/// Canopy: a level frame with holes for the pins, on it three glazed gables across the platform, their slopes at 45 degrees.
fn canopy(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = C;
    let (z0, z1) = (HEAD, HEAD + BEAM);
    let w = (x1 - x0) / GABLES as f64;
    let b = 1.5;
    let mut out = vec![bx(x0, x1, y0, y0 + 2.0 * b, z0, z1), bx(x0, x1, y1 - 2.0 * b, y1, z0, z1), bx(x0, x1, CY - 2.6, CY + 2.6, z0, z1)];
    out.extend((0..=GABLES).map(|k| x0 + w * k as f64).map(|x| bx((x - b).max(x0), (x + b).min(x1), y0, y1, z0, z1)));
    let t = 1.5 * std::f64::consts::SQRT_2;
    let g = cfg.pick(1.0, 1.2);
    for k in 0..GABLES {
        let (a, c) = (x0 + w * k as f64, x0 + w * (k + 1) as f64);
        let xm = (a + c) / 2.0;
        let h = w / 2.0;
        let roof = upright(&[[a, z1 - 0.01], [c, z1 - 0.01], [xm, z1 + h]], y0, y1);
        let inner = upright(&[[a + t, z1 - 1.0], [c - t, z1 - 1.0], [c - t, z1], [xm, z1 + h - t], [a + t, z1]], y0 + 1.4, y1 - 1.4);
        // panes: openings between the bars
        let n = 5;
        let pitch = (y1 - y0 - 2.8 - g) / n as f64;
        let mut panes = vec![inner];
        for i in 0..n {
            let y = y0 + 1.4 + g + pitch * i as f64;
            for (u0, u1) in [(2.2, 0.5 * h + 0.6 - g / 2.0), (0.5 * h + 0.6 + g / 2.0, h - 1.4)] {
                panes.push(bx(a + u0, a + u1, y, y + pitch - g, z1 + 0.6, 99.0));
                panes.push(bx(c - u1, c - u0, y, y + pitch - g, z1 + 0.6, 99.0));
            }
        }
        // the gable ends are open round a gear
        let tri = |y: f64| upright(&[[a + 3.6, z1 + 0.6], [c - 3.6, z1 + 0.6], [xm, z1 + h - 3.0]], y, y + 6.0);
        panes.extend([tri(y0 - 3.0), tri(y1 - 3.0)]);
        out.push(diff(&roof, &panes));
        for (y, turn) in [(y0, 0.0), (y1, 180.0)] {
            let wheel = Gear { c: [0.0, 0.0], n: 7, a: 90.0 }.solid(cfg, 0.9).scale(0.72, 0.9, 0.72);
            let end = union(&[wheel.translate(0.0, 0.2, z1 + 3.0), bx(-0.7, 0.7, 0.0, 1.2, z1 - 0.2, z1 + h - 2.0), strut([-5.6, z1 + 1.0], [0.0, z1 + 3.2], 0.55, 0.0, 1.1), strut([5.6, z1 + 1.0], [0.0, z1 + 3.2], 0.55, 0.0, 1.1)]);
            out.push(end.rotate(0.0, 0.0, turn).translate(xm, y, 0.0));
        }
        // ridge with knobs
        out.push(cyl_y(xm, z1 + h - 0.6, 1.0, y0 - 0.5, y1 + 0.5, 24));
        out.extend([y0 + 1.0, (y0 + y1) / 2.0, y1 - 1.0].map(|y| lathe(cfg, &[[0.0, 0.0], [1.0, 0.0], [0.6, 1.4], [1.1, 2.4], [0.0, 3.8]], xm, y, z1 + h, 20)));
    }
    // rivets round the frame, a name board toward the track
    out.extend(arange(x0 + 2.0, x1 - 1.0, 5.2).into_iter().flat_map(|x| [rivet(cfg, x, y0, z0 + 1.3, 0.5), rivet(cfg, x, y1, z0 + 1.3, 0.5)]));
    out.push(lattice(cfg, -9.0, 9.0, z0, z0 + 5.4, y0 - 1.0, y0 + 0.4));
    let holes = COLUMNS.map(|x| cyl(x, CY, z0 - 1.0, PIN[1] + CLEAR, PIN[0] + 1.3, cfg.seg(32)));
    &diff(&union(&out), &holes) ^ &bx(-37.9, 37.9, -25.2, 25.2, z0, 99.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::cog_works::CAR;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The car passes the platform and the canopy with room to spare and stays over the plate.
    #[test]
    fn car_passes_the_platform() {
        assert!(Y - CAR[1] - 0.2 > -25.4 && Y + CAR[1] + 0.2 < P[2] - 0.2 - 0.3);
        assert!(C[2] - 1.0 - 0.6 > Y + CAR[1] + 0.2, "the car catches the canopy");
        assert!(CAR[0] + 1.7 + 4.0 < 38.1);
    }

    /// The canopy reaches over the columns and rests on the wall; the signal stands beside it.
    #[test]
    fn canopy_is_carried() {
        assert!(C[2] < CY - 2.6 && C[3] - 3.0 < WALL[3] && C[0] < COLUMNS[0] - PIN[1] - CLEAR);
        assert!(SIGNAL[0] - 2.4 > C[1] + 0.6 && PIN[0] + 0.3 < BEAM - 0.6);
        assert!(HEAD - ZP > 34.0, "a figure does not fit under the canopy");
    }
}
