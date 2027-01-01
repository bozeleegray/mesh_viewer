//! Ballista Tower (#1553), 2x2. Pieces: tower, top, ballista.
//!
//! A squat tower with cut-off corners on the rocks, open to the yard behind. The crew's room is 32 mm high under the gun floor,
//! which lifts off with the walls round it. The ballista of `kits::isle` turns a full circle on its peg and shoots through splayed
//! openings to the front and both sides; a crane behind it brings the bolts up. A crab below has armed itself with one that fell.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::capital::xz_prism;
use crate::kits::isle::*;
use crate::kits::isle_life::*;
use crate::kits::isle_yard::crab;
use crate::kits::mountain::barrel;
use crate::kits::place::Local;
use crate::kits::swamp::{crate_box, water_plate};
use crate::kits::underdark::{filled, polar, stool, turn, up};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull, hull_points, rod, solid, torus, union, G};
use crate::kits::village_arch::arch_shape;
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::sdf::{add, Field};
use crate::{Built, Cfg, Manifold, Result};

/// Outer edge of the plate and of the four main faces at `inset` 0, and the same for the faces across the corners.
const R: f64 = G - EDGE;
const Q: f64 = 28.6;
/// Foot of the corbels, how far they reach, top of the tower's walls, gun floor.
const FOOT: f64 = 35.8;
const OUT: f64 = 3.2;
const TOP: f64 = 39.0;
const DECK: f64 = 41.0;
/// Room of the crew, half width to the main and to the corner faces, the underside of the gun floor and the ledge that carries it.
const ROOM: [f64; 2] = [16.2, 19.6];
const CEIL: f64 = 35.0;
const LEDGE: f64 = 3.9;
/// Walls round the gun floor: outer and inner faces, top of the wall and height of the merlons.
const HIGH: [f64; 2] = [23.4, 26.8];
const GUNS: [f64; 2] = [18.6, 21.8];
const WALL: f64 = 65.0;
const MERLON: f64 = 3.4;
/// The low wall at the rear, and the gap in it for the loads of the crane.
const REAR: f64 = 48.5;
const GAP: [f64; 2] = [-6.5, 4.5];
/// Sill of the arrow slits; angle of the ladder and distances of its foot, its top and the hatch from the middle.
const SILL: f64 = 15.0;
const CLIMB: f64 = -135.0;
const RUNGS: [f64; 3] = [13.0, 16.6, 15.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1553);
    filled(vec![
        ("tower", tower(cfg, &mut rng)),
        ("top", top(cfg, &mut rng)),
        ("ballista", ballista(cfg).translate(0.0, 0.0, DECK)),
    ])
}

/// Block with cut-off corners between two levels: at each the distance of the main and of the corner faces from the axis.
fn block([a0, q0]: [f64; 2], z0: f64, [a1, q1]: [f64; 2], z1: f64) -> Manifold {
    let ring = |a: f64, q: f64, z: f64| {
        let c = q * 2f64.sqrt() - a;
        [[a, -c], [a, c], [c, a], [-c, a], [-a, c], [-a, -c], [-c, -a], [c, -a]].map(|[x, y]| v(x, y, z))
    };
    hull_points(&[ring(a0, q0, z0), ring(a1, q1, z1)].concat())
}

fn grown([a, q]: [f64; 2], d: f64) -> [f64; 2] {
    [a + d, q + d]
}

/// The sloped body from the ground to the foot of the corbels, `d` wider.
fn body(d: f64) -> Manifold {
    let at = |z: f64| grown([R, Q], d - inset(z));
    &block(at(BED), 0.0, at(BED), BED + 0.01) + &block(at(BED), BED, at(FOOT), FOOT)
}

/// Point and normal of a face: `far` its distance from the axis at `inset` 0, a its angle, u along it.
fn on_side(far: f64, a: f64) -> impl Fn(f64, f64) -> (V3, V3) {
    move |u, z| {
        let m = rot(0.0, 0.0, a);
        (m * v(u, inset(z) - far, z), sloped(m * v(0.0, -1.0, 0.0)))
    }
}

fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let top = grown([R, Q], -inset(FOOT));
    let wide = grown(top, OUT);
    let mut stone = union(&[body(0.0), block(top, FOOT - 0.01, wide, FOOT + OUT), block(wide, FOOT + OUT - 0.01, wide, TOP)]);
    // ashlar of the main faces and of the corners
    let mut joints = Vec::new();
    for k in 0..4 {
        let a = 90.0 * f64::from(k);
        joints.push(turn(&flat_joints(cfg, -14.6, 14.6, 8, inset, rng).translate(0.0, -R, 0.0), 0.0, 0.0, a));
        joints.push(turn(&flat_joints(cfg, -6.4, 6.4, 8, inset, rng).translate(0.0, -Q, 0.0), 0.0, 0.0, a + 45.0));
        let n = if k == 2 { 0 } else { 5 };
        joints.extend((0..n).map(|i| {
            let recess = corbel_recess().scale(0.75, 0.75, 0.75).translate(4.8 * (f64::from(i) - 2.0), -top[0] - 0.5 * OUT, FOOT + 0.5 * OUT);
            turn(&recess, 0.0, 0.0, a)
        }));
    }
    stone = diff(&stone, &joints);

    let face = R - inset(SILL + 5.0);
    let frames = union(&[0.0, 90.0, -90.0].map(|a| turn(&slit_frame(face, SILL), 0.0, 0.0, a)));
    let gate = arch_shape(cfg, "round", 0.0, YARD, 15.0, 30.5, 14.0, R, 0.0, None);
    let shell = union(&[
        stone,
        &union(&[frames, arch_shape(cfg, "round", 0.0, YARD, 15.0, 30.5, 14.0, R, 1.7, None)]) ^ &body(0.6),
        water_plate(cfg, 2.0, 2.0, rng, &[], None, &[]),
        bx(-R, R, 17.0, R, 0.0, YARD),
    ]);
    let mut cuts = vec![
        block(ROOM, YARD, ROOM, CEIL + 0.01),
        block(ROOM, CEIL, grown(ROOM, LEDGE), CEIL + LEDGE),
        block(grown(ROOM, LEDGE), CEIL + LEDGE - 0.01, grown(ROOM, LEDGE), TOP + 1.0),
        gate,
        &flagstones(cfg, [-ROOM[0], ROOM[0], -ROOM[0], R], YARD, rng, &[]) ^ &union(&[block(grown(ROOM, -0.6), 0.0, grown(ROOM, -0.6), 10.0), bx(-R, R, 17.0, R, 0.0, 10.0)]),
    ];
    for a in [0.0, 90.0, -90.0] {
        cuts.push(turn(&slit(cfg, ROOM[0], face, SILL), 0.0, 0.0, a));
        cuts.push(pits(cfg, &on_side(R, a), [-13.0, 13.0], [11.0, 34.0], cfg.choose(16, 7), rng));
    }
    let mut out = vec![diff(&shell, &cuts)];
    out.extend(sea(cfg, rng));
    out.extend(crew(cfg));
    for a in [45.0, -45.0] {
        let (p, _) = on_side(Q, a)(0.0, 32.0);
        out.push(beast_spout(cfg).rotate(0.0, 0.0, a).translate(p[0], p[1], p[2]));
    }
    let (p, n) = on_side(R, -90.0)(8.0, 17.0);
    out.push(mooring_ring(cfg, p, n));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 60.0)
}

/// Rocks, surf, weed and barnacles on the three sides to the sea.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let rock = |stones: &[[f64; 6]], seed: u64| {
        sea_rock(cfg, &stones.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed)
    };
    let mut out = vec![
        // the rock of the crab, and a sharp one on the other side
        rock(&[[20.0, -20.0, 2.0, 5.6, 5.2, 4.6], [24.0, -14.6, 2.0, 2.4, 3.0, 3.4]], 1553),
        rock(&[[-21.4, -21.2, 2.2, 4.6, 4.4, 10.4], [-14.6, -23.6, 2.0, 3.2, 2.2, 3.6], [-24.0, -14.0, 2.0, 2.2, 3.2, 5.0]], 1554),
        rock(&[[-22.6, 20.6, 2.4, 3.0, 3.6, 5.6]], 1555),
        rock(&[[22.8, 21.0, 2.4, 2.8, 3.2, 4.2]], 1556),
        guard(cfg),
    ];
    // the foam follows the foot of the walls
    let (a, q) = (R - inset(0.0) + 0.5, Q - inset(0.0) + 0.5);
    let c = q * 2f64.sqrt() - a;
    out.push(foam(cfg, &[[-a, 15.0], [-a, 0.0], [-a, -c], [-c, -a], [0.0, -a], [c, -a], [a, -c], [a, 0.0], [a, 15.0]], 0.9, 1557));
    for (side, far, half) in [(0.0, R, 13.6), (90.0, R, 13.6), (-90.0, R, 13.6), (45.0, Q, 5.4), (-45.0, Q, 5.4)] {
        let on = on_side(far, side);
        out.push(weed(cfg, &on, [-half, half], 1.7, rng));
        out.push(barnacles(cfg, &on, [-half, half], 1.5, cfg.choose((1.2 * half) as usize, (0.6 * half) as usize), rng));
    }
    out.push(splash(cfg, &on_side(R, 0.0), -6.0, 6.0, 12.0));
    out.push(splash(cfg, &on_side(R, 90.0), 2.0, 5.0, 9.0));
    out
}

/// Crab on the front right rock that holds a bolt upright in one claw, as the guards do.
fn guard(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(19.4, -19.4, 6.0), rot(0.0, 0.0, 45.0), 1.1);
    let mut o = crab(cfg, &k, [[2.6, -1.6, 3.6], [-2.9, -1.6, 2.4]]);
    // the hump of the rock under its shell
    o.push(add(k.ell([0.0, 0.3, 0.0], [2.0, 1.5, 1.2]), 0.3));
    let p = k.p(-2.9, -2.5, -1.4);
    &solid(Field::from_ops(&o, cfg.vox(0.1), 0.6)) + &bolt(cfg, 14.0).rotate(0.0, 0.0, 45.0).translate(p[0], p[1], p[2])
}

/// The crew's room: ladder, racks full of bolts, a table with the watch's breakfast, crate and barrel.
fn crew(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(20);
    let z = YARD - 0.1;
    let foot = up(polar(0.0, 0.0, RUNGS[0], CLIMB), z);
    let head = up(polar(0.0, 0.0, RUNGS[1], CLIMB), DECK - 0.6);
    let mut out = vec![ladder(cfg, foot.0, head.0, 4.0, 9, 0.7, 0.6, 0.0)];
    // stays from the ladder to the wall
    let mid = foot.lerp(head, 0.82);
    let side = UP.cross(up(polar(0.0, 0.0, 1.0, CLIMB), 0.0)).unit() * 1.9;
    let back = up(polar(0.0, 0.0, 5.0, CLIMB), -3.5);
    out.extend([-1.0, 1.0].map(|q| rod(mid + side * q, mid + side * q + back, 0.65, s)));
    for (a, u) in [(-90.0, 7.8), (90.0, 7.8), (90.0, -7.8)] {
        // on the inside of a wall the room lies toward +Y of its frame
        let rack = bolt_rack(cfg, 3).rotate(0.0, 0.0, 180.0).translate(u, -ROOM[0], YARD);
        out.push(turn(&rack, 0.0, 0.0, a));
    }
    out.push(trestle(cfg, [-6.0, 4.0, -14.6, -8.8], YARD, 9.0));
    out.push(fish_plate(cfg, v(-3.2, -11.4, YARD + 9.0), 200.0));
    out.push(mug(cfg, v(1.0, -12.2, YARD + 9.0), 40.0));
    out.push(stool(cfg, 7.4, -11.4, YARD, 5.4, 2.0));
    out.push(stool(cfg, -8.7, -9.0, YARD, 5.4, 2.0));
    // in the corners, beside the racks
    out.push(barrel(cfg, 10.4, 13.4, z, 2.5, 7.0));
    out.push(crate_box(cfg, -10.3, -13.7, z, 3.6, 0.0));
    out
}

/// Firing opening in the front wall: narrow at the engine, wide outside, with a pointed head that prints without supports.
fn embrasure() -> Manifold {
    let shape = |w: f64, z0: f64, spring: f64| [[-w, z0], [w, z0], [w, spring], [0.0, spring + w], [-w, spring]];
    hull(&[
        xz_prism(&shape(4.0, DECK + 5.0, 54.0), 1.0 - GUNS[0], 1.01 - GUNS[0]),
        xz_prism(&shape(6.0, DECK + 3.0, 53.4), -HIGH[0] - 1.0, -HIGH[0] - 0.99),
    ])
}

/// The gun floor with the walls round it and the crane.
fn top(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plug = grown(ROOM, -0.3);
    let slab = union(&[
        block(plug, CEIL + 0.05, grown(plug, LEDGE), CEIL + 0.05 + LEDGE),
        block(grown(plug, LEDGE), CEIL + LEDGE, grown(plug, LEDGE), DECK),
        block(HIGH, TOP + 0.05, HIGH, DECK),
    ]);
    let ring = &block(HIGH, DECK - 0.1, HIGH, WALL + MERLON) - &block(GUNS, DECK - 1.0, GUNS, 80.0);
    let g = 2.5;
    let mut cuts = vec![
        // the walls step down to the rear
        bx(-30.0, 30.0, 8.0, 30.0, WALL, 80.0),
        bx(-30.0, 30.0, 12.0, 30.0, 57.0, 80.0),
        bx(-30.0, 30.0, 16.0, 30.0, REAR, 80.0),
        bx(GAP[0], GAP[1], 17.0, 30.0, DECK, 80.0),
    ];
    // gaps between the merlons
    for a in [-90.0, -67.0, -45.0, -22.0, 0.0, 22.0, 45.0, 67.0, 90.0] {
        cuts.push(turn(&bx(-0.5 * g, 0.5 * g, -40.0, -10.0, WALL, 80.0), 0.0, 0.0, a));
    }
    for a in [0.0, 90.0, -90.0] {
        cuts.push(turn(&embrasure(), 0.0, 0.0, a));
        let joints = flat_joints(cfg, -14.4, 14.4, 6, |_| -HIGH[0], rng).translate(0.0, 0.0, 38.4);
        cuts.push(turn(&joints, 0.0, 0.0, a));
    }
    let mut walls = diff(&ring, &cuts);
    // an iron frame round each opening, outside
    let rim = |d: f64| {
        let w = 6.0 - 0.4 + d;
        let q = 53.4 + 0.41 * d;
        xz_prism(&[[-w, DECK + 3.2 - d], [w, DECK + 3.2 - d], [w, q], [0.0, q + w], [-w, q]], -HIGH[0] - 0.6, 0.6 - HIGH[0])
    };
    let frame = &rim(1.5) - &embrasure();
    walls = &walls + &union(&[0.0, 90.0, -90.0].map(|a| turn(&frame, 0.0, 0.0, a)));

    let hatch = turn(&bx(-3.4, 3.4, -RUNGS[2] - 3.1, 3.1 - RUNGS[2], 30.0, 80.0), 0.0, 0.0, CLIMB);
    let rim = turn(&bx(-4.2, 4.2, -RUNGS[2] - 3.4, 3.9 - RUNGS[2], DECK - 0.1, DECK + 0.8), 0.0, 0.0, CLIMB);
    let floor = grown(GUNS, -0.5);
    let keep = [turn(&bx(-4.8, 4.8, -20.0, 4.4 - RUNGS[2], 30.0, 80.0), 0.0, 0.0, CLIMB), cyl(0.0, 0.0, 30.0, 5.4, 30.0, cfg.seg(48))];
    let flags = &flagstones(cfg, [-19.0, 19.0, -19.0, 19.0], DECK, rng, &keep) ^ &block(floor, 30.0, floor, 60.0);
    let mut out = vec![diff(&union(&[slab, walls, rim]), &[hatch, flags, ballista_socket(cfg).translate(0.0, 0.0, DECK)])];
    // racks in the front corners
    out.extend([-45.0, 45.0].map(|a| turn(&bolt_rack(cfg, 3).rotate(0.0, 0.0, 180.0).translate(0.0, -GUNS[1], DECK), 0.0, 0.0, a)));
    out.extend(crane(cfg));
    union(&out)
}

/// Crane on the rear wall: post, jib and brace, winch, and a bundle of bolts that stands in the gap on the end of the rope.
fn crane(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let [x, y] = [9.6, 21.0];
    let end = v(-1.0, 21.6, 65.0);
    let r = cfg.pick(0.55, 0.7);
    let mut out = vec![
        cyl(x, y, DECK, 1.6, 26.0, s),
        cyl(x, y, 66.6, 2.0, 1.2, s),
        cyl(x, y, REAR - 0.1, 2.3, 1.2, s),
        rod(v(x, y, 65.0), end, 1.2, s),
        rod(v(x, y, 54.6), end.lerp(v(x, y, 65.0), 0.3), 0.95, s),
        // sheave at the end, the rope over it and along the jib
        &cyl_y(end[0], end[2], 1.9, end[1] - 0.8, end[1] + 0.8, s) + &cyl_y(end[0], end[2], 0.7, end[1] - 1.4, end[1] + 1.4, s),
        rod(v(end[0] - 1.5, end[1], 65.0), v(end[0] - 1.5, end[1], 53.0), r, s),
        rod(end + v(0.0, 0.0, 1.7), v(x, y, 66.7), r, s),
        rod(v(x, y - 1.5, 66.0), v(x, y - 1.5, 52.0), r, s),
        winch(cfg, 2.0, 3.0).translate(x, y - 2.8, 52.0),
    ];
    let c = v(end[0] - 1.5, end[1], DECK - 0.2);
    for (i, a) in linspace(0.0, 288.0, 5).enumerate() {
        let [dx, dy] = polar(0.0, 0.0, 1.35, a);
        out.push(bolt(cfg, 11.6 + 0.3 * (i % 3) as f64).translate(c[0] + dx, c[1] + dy, c[2]));
    }
    out.push(cyl(c[0], c[1], c[2], 1.2, 10.8, s));
    out.extend([3.8, 7.6].map(|z| torus(1.95, r, cfg.seg(12), s).translate(c[0], c[1], c[2] + z)));
    // eye of the rope over the heads
    out.push(hull(&[cyl(c[0], c[1], 51.0, 1.5, 0.2, s), cyl(c[0], c[1], 54.0, r, 0.2, s)]));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ballista turns a full circle on the gun floor without touching the walls, the racks or the crane.
    #[test]
    fn ballista_turns() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let sweep = cyl(0.0, 0.0, DECK + 1.0, 14.4, 40.0, 96);
            let racks = [-45.0, 45.0].map(|a| turn(&bolt_rack(cfg, 3).rotate(0.0, 0.0, 180.0).translate(0.0, -GUNS[1], DECK), 0.0, 0.0, a));
            let round = union(&[crane(cfg), racks.to_vec(), vec![&block(HIGH, DECK, HIGH, WALL) - &block(GUNS, DECK, GUNS, WALL)]].concat());
            assert!((&round ^ &sweep).is_empty(), "fdm {fdm}");
        }
    }

    /// Racks, table, stools, barrel and crate stand free of each other, and the barrel leaves the gate open.
    #[test]
    fn crew_has_room() {
        for fdm in [false, true] {
            let crew = crew(&Cfg { draft: true, fdm, ..Cfg::default() });
            // the first three are the ladder and its stays
            assert_apart(&crew[3..]);
            let gate = bx(-7.5, 7.5, 9.0, R, YARD + 0.5, YARD + 30.0);
            assert!((&gate ^ &union(&crew[3..])).is_empty(), "fdm {fdm}");
            let q = crate::kits::village::bounds(&union(&crew[crew.len() - 2..]));
            assert!(q[1] > -ROOM[0] && q[4] < ROOM[0], "fdm {fdm}: {q:?}");
        }
    }

    #[test]
    fn guard_and_crane_are_whole() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for m in [guard(cfg), union(&crane(cfg))] {
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "fdm {fdm}");
                let b = crate::kits::village::bounds(&m);
                assert!(b[3] < R && b[1] > -R && b[4] < R, "{b:.2?}");
            }
        }
    }

    /// Each piece is one body, and no piece cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            check_pieces(build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap());
        }
    }
}
