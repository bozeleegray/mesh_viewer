//! Tram Station (#1620), 3x2. Pieces: station, canopy, tram.
//!
//! The track lies as far from the edge of the plate as the one before the Great Clock Hall. The canopy of iron and glass lifts off
//! its columns; the car rolls on the rails.
//!
//! Detail pass (#2861): the tram is late, because a giant snail crawls along the rails in front of it. Of the passenger on the
//! bench only the skeleton is left; it still looks at its pocket watch, and a pigeon broods in a nest on its skull. A mouse with a
//! bag has changed to the snail.
use crate::geom::{rot, v, V3};
use crate::kits::bones::{leg, limb, plain_skull, spread, torso};
use crate::kits::cog::{brick_joints, dial, gauge, plate, rivet, street, upright, Gear, GROUND, SINK};
use crate::kits::cog_house::{lamp, outline, partition, riser, studs, Head, GEAR};
use crate::kits::cog_works::{crate_box, lattice, strut, tram, GAUGE, RAIL, TRACK};
use crate::kits::capital::bench;
use crate::kits::infernal::outer;
use crate::kits::place::Local;
use crate::kits::snail::snail;
use crate::kits::underdark::{ball, filled, lathe};
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, field, hull, solid, torus, union, CLEAR};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Op, Ring};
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
/// Middle of the car on the track. In front of it, toward +x, is room for the snail.
const CAR_X: f64 = -8.0;
/// Benches between the timetable and the doorways: distance of their middle from the clock, half their length, height of the seat.
const BENCH: [f64; 3] = [12.8, 6.6, 5.0];
/// Doorways in the rear wall: distance of their middle from the clock, clear width and height.
const DOOR: [f64; 3] = [25.4, 9.0, 27.0];
/// The snail: middle of its foot and its scale. Its foot hangs over the rails down to the street.
const SNAIL: [f64; 2] = [24.6, 0.9];
/// The top of its shell, in its own frame.
const SHELL_TOP: [f64; 3] = [1.0, -0.9, 14.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1620);
    filled(vec![("station", station(cfg, &mut rng)), ("canopy", canopy(cfg)), ("tram", tram(cfg).translate(CAR_X, Y, GROUND + RAIL[1]))])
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
    out.push(benches(cfg));
    out.push(crate_box(cfg, [-15.4, 4.0, ZP], [7.6, 4.6, 5.4], 12.0));
    out.push(crate_box(cfg, [-15.8, 4.2, ZP + 5.4], [5.4, 3.6, 3.2], -10.0));
    out.push(scale_machine(cfg).translate(18.4, 4.4, ZP));
    out.push(signal(cfg).translate(SIGNAL[0], SIGNAL[1], ZP));
    out.push(lamp(cfg, -34.4, -5.8, 26.0).translate(0.0, 0.0, ZP - GROUND));
    out.extend([passenger(cfg), pigeon(cfg)].map(|o| sculpted(cfg, &o)));
    out.extend([sculpted(cfg, &snail(cfg, &on_rails(), true)), sculpted(cfg, &mouse(cfg))]);
    &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 99.0)
}

/// Two benches, each with a board to lean on at the wall. They end before the doorways.
fn benches(cfg: &Cfg) -> Manifold {
    let [xm, l, h] = BENCH;
    let mut out = Vec::new();
    for x in [-xm, xm] {
        out.push(bench(cfg, x - l, x + l, WALL[2] - 3.6, ZP, h, 4.0));
        out.push(bx(x - l, x + l, WALL[2] - 1.0, WALL[2] + 0.4, ZP + 7.0, ZP + 11.0));
        out.extend([-5.0, 0.0, 5.0].map(|d| rivet(cfg, x + d, WALL[2] - 1.0, ZP + 9.0, 0.5)));
    }
    union(&out)
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(field(cfg, ops, 0.11, 0.6))
}

/// Where the passenger sits: z = 0 is the seat of the right bench, -y points to the track.
fn seat() -> Local {
    Local::new(v(11.9, WALL[2] - 3.8, ZP + BENCH[2]), rot(0.0, 0.0, 0.0), 1.0)
}

/// Hips of the passenger, bent over the watch.
fn hips() -> Local {
    Local::new(seat().p(0.0, 0.6, 0.6), rot(16.0, 0.0, 0.0), 1.0)
}

/// Middle of the passenger's skull.
fn skull() -> V3 {
    hips().p(0.0, -0.2, 10.6)
}

/// The passenger, a skeleton by now: the watch in the right hand, the left one on the suitcase.
fn passenger(cfg: &Cfg) -> Vec<Op> {
    let (k, t) = (seat(), hips());
    let mut o = torso(cfg, &t);
    for s in [-1.0, 1.0] {
        leg(cfg, &mut o, &k, k.p(0.95 * s, 0.5, 0.35), [1.2 * s, -4.1 - 0.3 * s, -BENCH[2]]);
    }
    let h = Local::new(skull(), rot(24.0, 0.0, 0.0), 0.9);
    o.extend(plain_skull(cfg, h.c, h.r, h.s, None));
    // the jaw has dropped
    o.push(add(h.ell([0.0, -1.2, -2.75], [1.05, 1.1, 0.55]), 0.08));

    // watch on the open hand, its dial toward the eyes
    let hand = k.p(-1.5, -5.0, 5.2);
    limb(cfg, &mut o, t.p(-2.4, 0.0, 7.2), hand, [3.4, 3.2], v(-0.6, 0.2, -1.0));
    spread(cfg, &mut o, hand, v(0.25, -1.0, 0.0).unit(), v(1.0, 0.0, 0.0), 1.5);
    let w = Local::new(hand + v(0.3, -1.3, 0.55), rot(-22.0, 0.0, 0.0), 1.0);
    o.push(add(w.disc([0.0, 0.0, -0.5], [0.0, 0.0, 0.45], 1.6, 1.6, 0.15), 0.05));
    o.push(add(w.sphere([0.0, -1.85, 0.0], cfg.pick(0.45, 0.6)), 0.08));
    if !cfg.fdm {
        // rim and hands
        o.push(add(Ring(w.p(0.0, 0.0, 0.45), w.dir(0.0, 0.0, 1.0), 1.4, 0.17), 0.03));
        o.push(sub(w.cone([0.0, 0.0, 0.5], [0.0, 0.95, 0.5], 0.14, 0.12), 0.02));
        o.push(sub(w.cone([0.0, 0.0, 0.5], [0.6, -0.35, 0.5], 0.14, 0.14), 0.02));
    }
    // its chain, to the ribs
    let r = cfg.pick(0.32, 0.5);
    let ribs = k.local(t.p(0.6, -1.5, 4.2)).0;
    o.push(add(k.vine(&[k.local(w.p(0.9, 0.9, -0.2)).0, [0.2, -4.2, 3.6], [0.6, -2.9, 3.4], ribs], &[r; 4]), 0.05));

    // suitcase on the bench: lid, two straps, a handle
    let c = k.p(5.1, 0.1, 0.0);
    let c = Local::new(c, rot(0.0, 0.0, -4.0), 1.0);
    o.push(add(c.cuboid([0.0, 0.0, 1.55], [2.0, 1.25, 1.75], 0.25), 0.0));
    let q = cfg.pick(0.12, 0.2);
    for x in [-1.1, 1.1] {
        o.push(add(c.cuboid([x, 0.0, 1.55], [cfg.pick(0.32, 0.5), 1.25 + q, 1.75 + q], 0.1), 0.02));
    }
    if !cfg.fdm {
        o.push(sub(c.cone([-2.5, -1.3, 2.35], [2.5, -1.3, 2.35], 0.12, 0.12), 0.02));
    }
    let hand = c.p(-0.9, -0.1, 3.85);
    limb(cfg, &mut o, t.p(2.4, 0.0, 7.2), hand, [3.4, 3.2], v(1.0, 0.5, 0.2));
    spread(cfg, &mut o, hand + v(0.0, 0.0, -0.15), v(0.8, -0.6, -0.12).unit(), v(0.6, 0.8, 0.0), 1.1);
    o
}

/// A pigeon broods on the passenger's skull; its nest sits there like a hat.
fn pigeon(cfg: &Cfg) -> Vec<Op> {
    let n = Local::new(skull() + v(0.0, 0.1, 2.35), rot(0.0, 0.0, -24.0), 1.0);
    let straw = cfg.r_feature(0.32);
    let mut o = vec![add(n.ell([0.0, 0.0, 0.0], [2.5, 2.6, 1.05]), 0.0)];
    for (z, r) in [(-0.1, 2.35), (0.5, 2.3)] {
        o.push(add(Ring(n.p(0.0, 0.0, z), n.dir(0.06, 0.1 * z, 1.0), r, cfg.pick(0.42, 0.55)), 0.06));
    }
    let count = cfg.choose(13, 8);
    for i in 0..count {
        let a = 360.0 * f64::from(i) / f64::from(count);
        let at = |a: f64, r: f64, z: f64| {
            let (s, c) = a.to_radians().sin_cos();
            n.p(r * c, r * s, z)
        };
        let up = f64::from(i % 3) * 0.45;
        o.push(add(Cone(at(a, 2.2, 0.0), at(a + 52.0, 3.0, up - 0.2), straw, straw), 0.05));
    }
    let b = Local::new(n.p(0.0, 0.0, 0.55), n.r, 1.0);
    o.push(add(b.ell_r([0.0, 0.15, 1.15], [1.35, 1.95, 1.2], rot(-12.0, 0.0, 0.0)), 0.1));
    o.push(add(b.cone([0.0, -1.0, 1.5], [0.0, -1.35, 2.75], 0.9, 0.62), 0.25));
    o.push(add(b.ell([0.0, -1.5, 3.05], [0.68, 0.78, 0.68]), 0.12));
    o.push(add(b.cone([0.0, -2.0, 3.0], [0.0, -2.75, 2.75], 0.36, cfg.pick(0.3, 0.5)), 0.06));
    o.push(add(b.ell_r([0.0, 2.3, 1.45], [0.75, 1.5, cfg.pick(0.4, 0.55)], rot(10.0, 0.0, 0.0)), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell_r([1.15 * s, 0.55, 1.4], [0.42, 1.65, 0.8], rot(-10.0, 0.0, 9.0 * s)), 0.05));
        if !cfg.fdm {
            o.push(sub(b.sphere([0.66 * s, -1.8, 3.2], 0.17), 0.02));
            for z in [1.15, 1.6] {
                o.push(sub(b.cone([1.62 * s, 0.6, z], [1.3 * s, 2.0, z + 0.05], 0.1, 0.1), 0.03));
            }
        }
    }
    o
}

/// The frame of the snail: it crawls toward +x, away from the car.
fn on_rails() -> Local {
    Local::new(v(SNAIL[0], Y, GROUND + RAIL[0] - 0.3), rot(0.0, 0.0, 180.0), SNAIL[1])
}

/// A mouse on top of the shell, half turned to the front: the right paw waves, the left one holds a bag.
fn mouse(cfg: &Cfg) -> Vec<Op> {
    let m = Local::new(on_rails().at(V3(SHELL_TOP)), rot(0.0, 0.0, 24.0), 1.0);
    let r = cfg.r_haft(0.42);
    let mut o = vec![
        add(m.ell([0.0, 0.1, 1.2], [1.2, 1.15, 1.5]), 0.0),
        add(m.ell([0.0, -0.45, 3.2], [0.95, 1.0, 0.9]), 0.2),
        add(m.cone([0.0, -1.0, 3.05], [0.0, -1.95, 2.85], 0.6, 0.38), 0.15),
        add(m.vine(&[[0.0, 1.0, 0.4], [-0.9, 1.7, 0.15], [-2.0, 1.6, 0.0], [-2.9, 0.9, -0.35]], &[r + 0.05, r, r, r]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(m.ell([0.9 * s, -0.1, 4.0], [0.72, cfg.pick(0.34, 0.5), 0.72]), 0.06));
        o.push(add(m.ell([0.65 * s, -1.05, 0.2], [0.48, 0.85, 0.5]), 0.1));
        if !cfg.fdm {
            o.push(sub(m.sphere([0.9 * s, -0.5, 4.05], 0.34), 0.04));
            o.push(sub(m.sphere([0.55 * s, -1.28, 3.5], 0.17), 0.02));
        }
    }
    for [a, b, c] in [[[-0.8, -0.1, 2.1], [-1.9, -0.45, 2.6], [-2.2, -0.6, 4.1]], [[0.8, -0.2, 2.1], [1.6, -0.5, 1.7], [2.0, -0.4, 1.45]]] {
        o.push(add(m.cone(a, b, r + 0.05, r), 0.1));
        o.push(add(m.cone(b, c, r, r), 0.05));
        o.push(add(m.sphere(c, r + 0.13), 0.05));
    }
    // the bag stands on the shell
    o.push(add(m.cuboid([2.1, -0.2, 0.2], [0.85, 0.7, 1.05], 0.25), 0.05));
    o
}

/// Brick wall behind the platform: clock, two round-headed doorways, a timetable; on its rear the works of the clock.
fn rear_wall(cfg: &Cfg) -> Manifold {
    let w = WALL;
    let e = (w[1] - w[0]) / 2.0;
    let door = |x: f64| [x, ZP, DOOR[1], DOOR[2]];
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
        let o = door(s * DOOR[0]);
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
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn hit(a: &Manifold, b: &Manifold) -> f64 {
        (a ^ b).volume()
    }

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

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
        assert!(CAR[0] + 1.7 + CAR_X.abs() < 38.1);
    }

    /// The canopy reaches over the columns and rests on the wall; the signal stands beside it.
    #[test]
    fn canopy_is_carried() {
        assert!(C[2] < CY - 2.6 && C[3] - 3.0 < WALL[3] && C[0] < COLUMNS[0] - PIN[1] - CLEAR);
        assert!(SIGNAL[0] - 2.4 > C[1] + 0.6 && PIN[0] + 0.3 < BEAM - 0.6);
        assert!(HEAD - ZP > 34.0, "a figure does not fit under the canopy");
    }

    /// Benches, passenger and luggage leave both doorways free.
    #[test]
    fn the_doorways_are_free() {
        for cfg in &cfgs() {
            let all = union(&[benches(cfg), sculpted(cfg, &passenger(cfg)), sculpted(cfg, &pigeon(cfg))]);
            for s in [-1.0, 1.0] {
                let way = bx(s * DOOR[0] - DOOR[1] / 2.0 - 0.9, s * DOOR[0] + DOOR[1] / 2.0 + 0.9, P[2], P[3], ZP + 0.1, ZP + DOOR[2]);
                assert!(hit(&all, &way) < 1e-6, "side {s}: {:.3}, fdm {}", hit(&all, &way), cfg.fdm);
            }
        }
    }

    /// The passenger sits on the bench with both feet on the platform and the pigeon on the skull, clear of everything else.
    #[test]
    fn the_passenger_waits() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let (m, bird) = (sculpted(cfg, &passenger(cfg)), sculpted(cfg, &pigeon(cfg)));
            let (b, n) = (bounds(&m), bounds(&bird));
            assert!(whole(&m) && whole(&bird), "{} and {} bodies, fdm {fdm}", m.decompose().len(), bird.decompose().len());
            assert!(whole(&union(&[m.clone(), bird.clone()])) && hit(&m, &bird) > 1.0, "nest: {:.2}, fdm {fdm}", hit(&m, &bird));
            // in front of the board at the wall, below the canopy, over the flags but not through them
            assert!(b[4] < WALL[2] - 1.0 && n[4] < WALL[2] - 1.0 && n[5] < HEAD - 5.0, "{b:.2?} {n:.2?}, fdm {fdm}");
            assert!(b[2] > ZP - 0.7, "{b:.2?}, fdm {fdm}");
            let k = seat();
            for s in [-1.0, 1.0] {
                let q = k.p(1.2 * s, -4.9 - 0.3 * s, 0.0);
                let foot = &m ^ &bx(q[0] - 1.0, q[0] + 1.0, q[1] - 1.5, q[1] + 1.5, ZP - 1.0, ZP - 0.1);
                assert!(foot.volume() > 0.1, "foot {s}: {:.3}, fdm {fdm}", foot.volume());
            }
            assert!(hit(&m, &benches(cfg)) > 0.5, "seat: {:.3}, fdm {fdm}", hit(&m, &benches(cfg)));
            assert!(hit(&m, &scale_machine(cfg).translate(18.4, 4.4, ZP)) < 1e-6, "fdm {fdm}");
        }
    }

    /// The snail is on the rails and the street, clear of car and platform and on the plate; the mouse sits on its shell.
    #[test]
    fn the_snail_is_ahead_of_the_tram() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let (m, rider) = (sculpted(cfg, &snail(cfg, &on_rails(), true)), sculpted(cfg, &mouse(cfg)));
            let b = bounds(&m);
            assert!(whole(&m) && whole(&rider), "{} and {} bodies, fdm {fdm}", m.decompose().len(), rider.decompose().len());
            assert!(whole(&union(&[m.clone(), rider.clone()])) && hit(&m, &rider) > 0.5, "mouse: {:.2}, fdm {fdm}", hit(&m, &rider));
            let car = bounds(&tram(cfg).translate(CAR_X, Y, GROUND + RAIL[1]));
            assert!(b[0] > car[3] + 0.5 && b[3] < 37.8, "{b:.2?}, car {car:.2?}, fdm {fdm}");
            assert!(b[1] > -25.0 && b[4] < P[2] - 1.0, "{b:.2?}, fdm {fdm}");
            assert!(bounds(&rider)[5] < 30.0, "fdm {fdm}");
            let street = bx(-37.9, 37.9, -25.2, P[2], 0.0, GROUND);
            assert!(hit(&m, &street) > 3.0, "street: {:.2}, fdm {fdm}", hit(&m, &street));
        }
    }
}
