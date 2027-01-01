//! Signal Tower (#1554), 2x2. Pieces: base, signal_room, lamp.
//!
//! Two rooms, 25.6 mm wide and 31 mm high or more, under a platform with the shuttered fire. Each floor lifts off with the storey
//! above it and has a hatch over the ladder. The mast behind the lamp carries a yard with two flags: the second one is somebody's
//! long johns, which the code board on the rear lists as a sign like any other.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::isle::*;
use crate::kits::isle_life::*;
use crate::kits::mountain::{barrel, fire_basket};
use crate::kits::swamp::{crate_box, water_plate};
use crate::kits::cavern::paving;
use crate::kits::underdark::{cabinet, filled, lathe, polar, seat_cut, seat_plug, stool, turn, up};
use crate::kits::village::{at, bx, chain, cyl, cyl_x, diff, hull, prism, rod, sphere, union, G};
use crate::kits::village_arch::arch_shape;
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the width of the plate, and radius of the tower's outer edge at `inset` 0.
const HALF: f64 = G - EDGE;
const R: f64 = 22.0;
/// Rooms of the base and of the storey above it.
const ROOM: f64 = 13.2;
const UPPER: f64 = 12.8;
/// Where the storeys part, and the floors on them.
const Z1: f64 = 38.0;
const Z2: f64 = 74.0;
const SLAB: f64 = 2.0;
/// Foot of the cove under the platform, outer radius of the platform, thickness of its parapet.
const COVE: f64 = 70.1;
const RIM: f64 = 19.5;
const THICK: f64 = 2.4;
/// Sill of the arrow slits and of the upper windows.
const SILL: f64 = 15.0;
const WINDOW: f64 = 52.0;
/// Angles of the two ladders with their hatches, distance of a hatch from the middle and half its width.
const CLIMB: [f64; 2] = [-128.0, 150.0];
const HATCH: [f64; 2] = [8.4, 3.0];
/// Middle of the lamp house, half its width, its foot and its eaves.
const LAMP: f64 = -5.4;
const FRAME: f64 = 6.0;
const EAVES: f64 = 97.0;
/// Place of the mast, height of the yard and top.
const MAST: [f64; 2] = [-5.5, 10.0];
const YARD_ARM: f64 = 119.0;
const TRUCK: f64 = 126.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1554);
    filled(vec![("base", base(cfg, &mut rng)), ("signal_room", signal_room(cfg)), ("lamp", lamp(cfg, &mut rng))])
}

/// Point and normal of the round face at an angle and a height.
fn on_drum(a: f64, z: f64) -> (V3, V3) {
    (up(polar(0.0, 0.0, R - inset(z), a), z), sloped(up(polar(0.0, 0.0, 1.0, a), 0.0)))
}

/// Ladder from the floor z0 through the hatch in the floor above, whose top lies at z1, with two stays to the wall at the radius r.
fn climb(cfg: &Cfg, a: f64, z0: f64, z1: f64, r: f64) -> Manifold {
    let foot = up(polar(0.0, 0.0, HATCH[0] - 1.4, a), z0 - 0.1);
    let head = up(polar(0.0, 0.0, HATCH[0] + 1.4, a), z1 - 0.6);
    let out = up(polar(0.0, 0.0, 1.0, a), 0.0);
    let side = UP.cross(out).unit() * 1.8;
    let mid = foot.lerp(head, 0.8);
    let stay = |q: f64| rod(mid + side * q, mid + side * q + out * (r - HATCH[0]) - UP * 2.4, 0.65, cfg.seg(16));
    union(&[ladder(cfg, foot.0, head.0, 3.6, 9, 0.65, 0.55, 0.0), stay(1.0), stay(-1.0)])
}

/// Cutter for a hatch at the angle a, `d` wider.
fn hatch(a: f64, d: f64) -> Manifold {
    let [r, h] = HATCH;
    turn(&bx(-h - d, h + d, -r - h - d, h + d - r, 0.0, 200.0), 0.0, 0.0, a)
}

/// Floor of a storey at z with its plug for the room of radius r below, a raised rim round the hatch, and flags.
fn floor(cfg: &Cfg, z: f64, r: f64, a: f64, key: f64, wide: f64, inner: f64, rng: &mut Rng) -> Manifold {
    let top = z + SLAB;
    let slab = union(&[cyl(0.0, 0.0, z + 0.02, wide, SLAB - 0.02, cfg.seg(128)), seat_plug(cfg, 0.0, 0.0, r, z + 0.02, key, 0.0)]);
    let rim = &hatch(a, 0.9) ^ &bx(-20.0, 20.0, -20.0, 20.0, top - 0.1, top + 0.8);
    let flags = &paving(cfg, 0.0, 0.0, inner - 0.6, top, rng) - &hatch(a, 1.6);
    &diff(&union(&[slab, rim]), &[hatch(a, 0.0), flags])
        ^ &bx(-HALF, HALF, -HALF, HALF, 0.0, 200.0)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let face = R - inset(SILL + 5.0);
    let head = R - inset(35.6);
    let slits = [-62.0, 0.0, 62.0, 118.0];
    // a string course closes the base
    let course = [[0.0, 35.0], [head, 35.0], [head, 35.6], [head + 1.5, 37.1], [head + 1.5, Z1], [0.0, Z1]];
    let frames = union(&slits.map(|a| turn(&slit_frame(face, SILL), 0.0, 0.0, a)));
    let ring = arch_shape(cfg, "round", 0.0, YARD, 12.0, 30.5, 10.0, 24.0, 1.7, None);
    let shell = union(&[
        &drum(cfg, R, 0.0, 0.0, 35.6) - &round_joints(cfg, R, 13, rng),
        lathe(cfg, &course, 0.0, 0.0, 0.0, 128),
        &union(&[frames, ring]) ^ &drum(cfg, R, 0.6, 0.0, 35.6),
        water_plate(cfg, 2.0, 2.0, rng, &[], None, &[]),
        // landing before the door
        bx(-13.0, 13.0, 12.0, HALF, 0.0, YARD),
    ]);
    let mut cuts = vec![
        cyl(0.0, 0.0, YARD, ROOM, Z1, cfg.seg(112)),
        seat_cut(cfg, 0.0, 0.0, ROOM, Z1, 60.0),
        paving(cfg, 0.0, 0.0, ROOM - 0.4, YARD, rng),
        arch_shape(cfg, "round", 0.0, YARD, 12.0, 30.5, 6.0, HALF + 1.0, 0.0, None),
        pits(cfg, &on_drum, [-140.0, 140.0], [11.0, 34.0], cfg.choose(50, 22), rng),
        flagstones(cfg, [-13.0, 13.0, 18.6, HALF + 0.6], YARD, rng, &[]),
    ];
    cuts.extend(slits.map(|a| turn(&slit(cfg, ROOM, face, SILL), 0.0, 0.0, a)));
    let g = cfg.pick(0.35, 0.6);
    cuts.extend((1..8).map(|i| cyl(0.0, 0.0, BED + COURSE * f64::from(i) - 0.5 * g, ROOM + 0.35, g, cfg.seg(112))));

    let mut out = vec![diff(&shell, &cuts), climb(cfg, CLIMB[0], YARD, Z1 + SLAB, ROOM)];
    out.extend(sea(cfg, rng));
    let (p, n) = on_drum(-34.0, 18.0);
    out.push(mooring_ring(cfg, p, n));
    let (p, _) = on_drum(31.0, 32.0);
    out.push(beast_spout(cfg).rotate(0.0, 0.0, 31.0).translate(p[0], p[1], p[2]));
    // oil and firewood for the lamp
    let place = |r: f64, a: f64| polar(0.0, 0.0, r, a);
    for (r, a, w, h) in [(9.8, 40.0, 2.4, 7.0), (10.2, 72.0, 2.0, 5.8)] {
        let [x, y] = place(r, a);
        out.push(barrel(cfg, x, y, YARD - 0.1, w, h));
    }
    let [x, y] = place(9.0, -20.0);
    out.push(crate_box(cfg, x, y, YARD - 0.1, 4.6, 12.0));
    let s = cfg.seg(20);
    let logs: Vec<Manifold> = [(-1.7, 1.0), (0.0, 1.0), (1.7, 1.0), (-0.85, 2.45), (0.85, 2.45), (0.0, 3.9)]
        .map(|(u, z)| cyl_x(u, z, 0.98, -3.2, 3.2, s))
        .into();
    // along the wall
    out.push(turn(&union(&logs).translate(0.0, -10.2, YARD - 0.1), 0.0, 0.0, -78.0));
    &union(&out) ^ &bx(-HALF, HALF, -HALF, HALF, 0.0, 60.0)
}

/// Rocks, surf, weed and barnacles.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let rock = |stones: &[[f64; 6]], seed: u64| {
        sea_rock(cfg, &stones.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed)
    };
    let line: Vec<[f64; 2]> = linspace(-135.0, 135.0, 30).map(|a| polar(0.0, 0.0, R - 2.1, a)).collect();
    vec![
        rock(&[[-19.4, -19.6, 2.2, 5.2, 5.0, 9.6], [-13.4, -22.4, 2.0, 3.6, 2.6, 4.4], [-23.0, -12.6, 2.0, 2.6, 3.8, 5.6]], 1554),
        rock(&[[19.8, -19.0, 2.2, 4.6, 5.0, 6.4], [23.0, -11.8, 2.0, 2.4, 3.4, 3.8]], 1555),
        rock(&[[-20.6, 18.4, 2.2, 4.4, 4.8, 7.0], [-22.8, 11.0, 2.0, 2.4, 3.2, 4.0]], 1556),
        rock(&[[20.8, 18.8, 2.2, 4.0, 4.4, 5.2]], 1557),
        foam(cfg, &line, 0.9, 1558),
        splash(cfg, &on_drum, -20.0, 17.0, 13.0),
        splash(cfg, &on_drum, 70.0, 14.0, 9.0),
        weed(cfg, &on_drum, [-138.0, 138.0], 4.9, rng),
        barnacles(cfg, &on_drum, [-134.0, 134.0], 4.6, cfg.choose(60, 30), rng),
    ]
}

/// The storey of the signalers.
fn signal_room(cfg: &Cfg) -> Manifold {
    let rng = &mut Rng::new(15542);
    let foot = 16.6;
    let neck = 16.0;
    let outer = [[0.0, Z1 + 0.5], [foot, Z1 + 0.5], [neck, COVE], [RIM, COVE + RIM - neck], [RIM, Z2], [0.0, Z2]];
    let face = |z: f64| foot + (neck - foot) * (z - Z1) / (COVE - Z1);
    let windows = [-120.0, -60.0, 0.0, 60.0];
    let ring = |grow: f64, y0: f64, y1: f64| arch_shape(cfg, "round", 0.0, WINDOW, 5.0, 12.0, y0, y1, grow, None);
    let frames = union(&windows.map(|a| {
        turn(&union(&[ring(1.3, -20.0, -13.6), bx(-4.2, 4.2, -20.0, -13.6, WINDOW - 1.5, WINDOW)]), 0.0, 0.0, a)
    }));
    let skin = cyl(0.0, 0.0, Z1, face(WINDOW + 6.0) + 0.7, 30.0, cfg.seg(128));
    let g = cfg.pick(0.35, 0.6);
    // courses of the wall outside
    let mut cuts: Vec<Manifold> = (1..8)
        .map(|i| Z1 + 2.0 + COURSE * f64::from(i))
        .map(|z| &cyl(0.0, 0.0, z - 0.5 * g, 30.0, g, cfg.seg(128)) - &cyl(0.0, 0.0, z - g, face(z) - 0.35, 2.0 * g, cfg.seg(128)))
        .collect();
    // the floor is added below, with its hatch
    let room = &cyl(0.0, 0.0, Z1, UPPER, Z2, cfg.seg(112)) + &seat_cut(cfg, 0.0, 0.0, UPPER, Z2, 60.0);
    let wall = &diff(&lathe(cfg, &outer, 0.0, 0.0, 0.0, 128), &cuts) + &(&frames ^ &skin);
    cuts = vec![room];
    cuts.extend(windows.map(|a| turn(&ring(0.0, -20.0, -8.0), 0.0, 0.0, a)));
    // corbels under the platform
    cuts.extend((0..16).map(|k| {
        let c = corbel_recess().scale(0.75, 0.75, 0.75).translate(0.0, -neck - 0.5 * (RIM - neck), COVE + 0.5 * (RIM - neck));
        c.rotate(0.0, 0.0, 22.5 * f64::from(k))
    }));
    let mut out = vec![
        diff(&wall, &cuts),
        floor(cfg, Z1, ROOM, CLIMB[0], 60.0, foot, UPPER, rng),
        code_board(cfg),
        climb(cfg, CLIMB[1], Z1 + SLAB, Z2 + SLAB, UPPER),
        // locker with rolled flags
        cabinet(cfg, 0.0, 0.0, 100.0, UPPER, Z1 + SLAB, 10.0, 15.0, 3.0, 3, 3),
    ];
    // spyglass at the front window
    let z = Z1 + SLAB;
    let s = cfg.seg(20);
    let hub = v(0.0, -7.4, z + 11.0);
    out.extend([0.0, 120.0, 240.0].map(|a| rod(up(polar(0.0, -7.4, 2.8, a), z - 0.1), hub, 0.65, s)));
    let aim = v(0.0, -1.0, 0.12).unit();
    out.push(at(&sphere(1.0, s), hub));
    out.push(union(&[
        rod(hub - aim * 3.6 + UP * 1.0, hub + UP * 1.0, 0.8, s),
        rod(hub + UP * 1.0 - aim * 0.4, hub + aim * 2.6 + UP * 1.0, 1.05, s),
        rod(hub + UP * 1.0 + aim * 2.2, hub + aim * 4.4 + UP * 1.0, 1.35, s),
    ]));
    // desk with the log book, stool
    let desk = union(&[
        trestle(cfg, [-3.4, 3.4, -11.0, -7.0], 0.0, 9.0),
        hull(&[bx(-1.7, 1.7, -9.9, -8.1, 8.9, 9.5), bx(-1.4, 1.4, -9.7, -8.3, 9.5, 9.7)]),
        mug(cfg, v(2.5, -9.4, 9.0), 90.0),
    ]);
    out.push(turn(&desk, 0.0, 0.0, -62.0).translate(0.0, 0.0, z));
    let [x, y] = polar(0.0, 0.0, 4.4, -62.0);
    out.push(stool(cfg, x, y, z, 5.4, 1.9));
    union(&out)
}

/// The signs of the code: strokes in a cell from -1 to 1. The last one shows what hangs from the yard.
const SIGNS: [&[[f64; 4]]; 12] = [
    &[[-1.0, -1.0, 0.0, 1.0], [0.0, 1.0, 1.0, -1.0]],
    &[[-1.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 1.0]],
    &[[-1.0, 1.0, 1.0, 1.0], [0.0, 1.0, 0.0, -1.0]],
    &[[-1.0, -1.0, 1.0, 1.0], [-1.0, 0.4, -0.2, 1.0]],
    &[[-0.8, -1.0, -0.8, 1.0], [0.8, -1.0, 0.8, 1.0]],
    &[[-1.0, 0.6, 0.0, -1.0], [0.0, -1.0, 1.0, 0.6], [-1.0, 0.6, 1.0, 0.6]],
    &[[-1.0, -0.6, 1.0, -0.6], [-1.0, 0.6, 1.0, 0.6]],
    &[[-0.8, 1.0, -0.8, -1.0], [-0.8, 1.0, 0.9, 0.4], [0.9, 0.4, -0.8, -0.1]],
    &[[-1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 1.0, 0.0], [1.0, 0.0, 0.0, -1.0], [0.0, -1.0, -1.0, 0.0]],
    &[[-1.0, -1.0, 1.0, 1.0], [-1.0, 1.0, 1.0, -1.0]],
    &[[-1.0, 0.8, -0.3, -0.9], [-0.3, -0.9, 0.3, 0.6], [0.3, 0.6, 1.0, -0.9]],
    &[[-0.8, 1.0, 0.8, 1.0], [-0.8, 1.0, -0.9, -1.0], [0.8, 1.0, 0.9, -1.0], [-0.9, -1.0, -0.3, -1.0], [0.9, -1.0, 0.3, -1.0], [-0.3, -1.0, 0.0, 0.2], [0.3, -1.0, 0.0, 0.2]],
];

/// The code board on the rear of the storey: twelve signs in three columns under a small ledge.
fn code_board(cfg: &Cfg) -> Manifold {
    let (z0, w, h) = (46.0, 6.9, 20.4);
    let face = -17.7;
    let r = cfg.pick(0.32, 0.45);
    let mut out = vec![
        prism(&[[face, z0], [-13.6, z0 - 4.1], [-13.6, z0 + h], [face, z0 + h]], -w, w),
        prism(&[[face - 0.9, z0 + h + 0.2], [face + 0.3, z0 + h - 1.0], [-13.6, z0 + h - 1.0], [-13.6, z0 + h + 1.8], [face - 0.9, z0 + h + 1.0]], -w - 0.5, w + 0.5),
    ];
    // battens between the signs
    for x in [-w + 0.4, -2.25, 2.25, w - 0.4] {
        out.push(bx(x - 0.35, x + 0.35, face - 0.35, face + 0.2, z0 + 0.1, z0 + h - 0.5));
    }
    for (i, sign) in SIGNS.iter().enumerate() {
        let (x, z) = (4.5 * ((i % 3) as f64 - 1.0), z0 + h - 3.6 - 4.9 * (i / 3) as f64);
        for [a, b, c, d] in sign.iter() {
            let p = |a: f64, b: f64| v(x + 1.25 * a, face, z + 1.6 * b);
            out.push(chain(&[p(*a, *b), p(*c, *d)], &[r], cfg.seg(12)));
        }
    }
    turn(&union(&out), 0.0, 0.0, 180.0)
}

/// The platform: parapet, fire in its shuttered house, mast.
fn lamp(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = Z2 + SLAB;
    let c = 0.4;
    let (breast, high) = (z + 3.6, z + 7.4);
    let ring = [[RIM - THICK, z - 0.1], [RIM, z - 0.1], [RIM, high - c], [RIM - c, high], [RIM - THICK + c, high], [RIM - THICK, high - c]];
    let gaps: Vec<Manifold> = (0..10).map(|k| turn(&bx(-2.2, 2.2, -RIM - 1.0, 2.0 - RIM + THICK, breast, high + 1.0), 0.0, 0.0, 18.0 + 36.0 * f64::from(k))).collect();
    let mut out = vec![
        floor(cfg, Z2, UPPER, CLIMB[1], 60.0, RIM, RIM - THICK, rng),
        diff(&lathe(cfg, &ring, 0.0, 0.0, 0.0, 128), &gaps),
        house(cfg, rng).translate(0.0, LAMP, z),
        mast(cfg, z),
    ];
    // a pile of billets for the night
    let s = cfg.seg(20);
    let logs: Vec<Manifold> =
        [(-0.95, 0.9), (0.95, 0.9), (0.0, 2.45)].map(|(u, z)| cyl_x(u, z, 1.0, -2.8, 2.8, s)).into();
    out.push(turn(&union(&logs).translate(0.0, -14.6, z - 0.1), 0.0, 0.0, 82.0));
    union(&out)
}

/// Louvered shutter 10 mm wide with its lever, the slats turned by `tilt` degrees; its foot at the origin, the outside toward -Y.
fn shutter(cfg: &Cfg, tilt: f64, h: f64) -> Manifold {
    let t = cfg.pick(0.45, 0.6);
    let r = cfg.pick(0.5, 0.65);
    let slat = bx(-FRAME, FRAME, -1.45, 1.45, -t, t).rotate(tilt, 0.0, 0.0);
    let n = 5;
    let mut out: Vec<Manifold> = (0..n).map(|i| slat.translate(0.0, 0.0, 2.6 + (h - 4.8) * f64::from(i) / f64::from(n - 1))).collect();
    out.push(rod(v(3.0, -0.9, 0.4), v(3.0, -0.9, h - 1.2), r, cfg.seg(16)));
    out.push(at(&sphere(1.0, cfg.seg(20)), v(3.0, -0.9, 0.7)));
    union(&out)
}

/// The house of the fire: hearth, burning basket, four posts, shutters to the front and both sides, a lead roof with a flue. The rear
/// is open.
fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = EAVES - Z2 - SLAB;
    let (sill, w) = (4.4, FRAME + 1.0);
    let hearth = lathe(cfg, &[[0.0, -0.1], [4.4, -0.1], [4.4, 0.8], [3.4, 1.8], [3.4, 3.0], [4.2, 3.8], [4.2, sill], [0.0, sill]], 0.0, 0.0, 0.0, 48);
    let mut out = vec![
        hearth,
        fire_basket(cfg, 0.0, 0.0, sill - 0.1, rng),
        fire(cfg, 9.0, rng).translate(0.0, 0.0, sill + 1.6),
        cyl(0.0, 0.0, sill, 1.5, 3.4, cfg.seg(24)),
    ];
    for x in [-FRAME, FRAME] {
        for y in [-FRAME, FRAME] {
            out.push(bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, -0.1, h + 0.1));
        }
        // beams and sills to the sides
        out.push(bx(x - 1.0, x + 1.0, -FRAME, FRAME, h - 1.6, h + 0.1));
        out.push(bx(x - 0.8, x + 0.8, -FRAME, FRAME, -0.1, sill - 2.0));
    }
    for y in [-FRAME, FRAME] {
        out.push(bx(-FRAME, FRAME, y - 1.0, y + 1.0, h - 1.6, h + 0.1));
    }
    out.push(bx(-FRAME, FRAME, -FRAME - 0.8, 0.8 - FRAME, -0.1, sill - 2.0));
    // front and left shutter stand open, the right one is shut
    for (a, tilt) in [(0.0, 45.0), (-90.0, 45.0), (90.0, 78.0)] {
        out.push(turn(&shutter(cfg, tilt, h - sill + 2.0).translate(0.0, -FRAME, sill - 2.2), 0.0, 0.0, a));
    }
    // the roof: a pyramid of 45 degrees, hollow, open at the top
    let square = |q: f64, z: f64| bx(-q, q, -q, q, z, z + 0.01);
    let o = 1.3;
    let roof = union(&[
        hull(&[square(w, h), square(w + o, h + o)]),
        hull(&[square(w + o, h + o - 0.01), square(w + o, h + o + 0.8)]),
        hull(&[square(w + o, h + o + 0.79), square(2.6, h + 2.0 * o + 0.8 + w - 2.6)]),
        bx(-2.4, 2.4, -2.4, 2.4, h + 5.0, h + 10.6),
        bx(-2.9, 2.9, -2.9, 2.9, h + 9.4, h + 10.4),
    ]);
    let q = w - 2.0;
    let hollow = &hull(&[square(q, h - 0.2), square(1.2, h - 0.2 + q - 1.2)]) + &bx(-1.2, 1.2, -1.2, 1.2, h, h + 20.0);
    out.push(&roof - &hollow);
    // rolls of lead down the hips
    for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let p = |q: f64, z: f64| v(x * q, y * q, z);
        out.push(chain(&[p(w + o - 0.3, h + o + 0.9), p(2.6, h + 2.0 * o + 0.6 + w - 2.6)], &[0.6], cfg.seg(16)));
    }
    union(&out)
}

/// The mast from the platform at z: collar, yard, the flag of the day and the long johns of somebody, a cap.
fn mast(cfg: &Cfg, z: f64) -> Manifold {
    let s = cfg.seg(28);
    let [x, y] = MAST;
    let (zy, arm) = (YARD_ARM, 11.6);
    let p = |a: f64, b: f64, c: f64| v(x + a, y + b, c);
    let mut out = vec![
        lathe(cfg, &[[0.0, z - 0.1], [2.6, z - 0.1], [2.6, z + 1.2], [1.8, z + 2.4], [1.7, z + 4.0], [0.0, z + 4.0]], x, y, 0.0, 40),
        rod(p(0.0, 0.0, z), p(0.0, 0.0, TRUCK - 6.0), 1.6, s),
        rod(p(0.0, 0.0, TRUCK - 7.0), p(0.0, 0.0, TRUCK), 1.3, s),
        lathe(cfg, &[[0.0, TRUCK - 0.6], [1.2, TRUCK - 0.6], [2.0, TRUCK + 0.4], [2.0, TRUCK + 0.9], [1.0, TRUCK + 2.0], [0.0, TRUCK + 2.2]], x, y, 0.0, 32),
        // the yard, bound to the mast
        chain(&[p(-arm, -0.9, zy), p(0.0, -0.9, zy), p(arm, -0.9, zy)], &[0.9, 1.25, 0.9], s),
        cyl(x, y, zy - 1.8, 2.0, 3.6, s),
        flag(cfg, -10.6, 0.0, 12.4).translate(x, y - 0.9, zy),
        johns(cfg).translate(x + 6.2, y - 0.9, zy),
    ];
    // a cross on the flag, on both sides
    let r = cfg.pick(0.5, 0.6);
    for side in [-1.0, 1.0] {
        out.push(rod(p(-6.6, -0.9 + 0.75 * side, zy - 0.6), p(-6.6, -0.9 + 0.75 * side, zy - 5.0), r, cfg.seg(12)));
        out.push(rod(p(-9.6, -0.9 + 0.75 * side, zy - 2.2), p(-0.8, -0.9 + 0.75 * side, zy - 2.2), r, cfg.seg(12)));
    }
    // halyard down to its cleat
    out.push(rod(p(0.0, -1.65, z + 6.0), p(0.0, -1.65, zy - 2.0), cfg.pick(0.45, 0.6), cfg.seg(12)));
    out.push(bx(x - 1.7, x + 1.7, y - 2.4, y, z + 6.4, z + 7.6));
    union(&out)
}

/// Long johns hung up by the waist at the origin, 11 mm long, one leg in the wind, a patch on the seat.
fn johns(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(20);
    let mut out = vec![
        hull(&[bx(-2.6, 2.6, -0.75, 0.75, -1.8, 0.4), bx(-3.0, 3.0, -0.9, 0.9, -4.2, -3.8)]),
        bx(-2.8, 2.8, -0.95, 0.95, -1.7, -0.7),
        chain(&[v(-1.7, 0.0, -4.0), v(-1.9, 0.2, -7.4), v(-1.8, -0.1, -10.4)], &[1.35, 1.2, 1.0], s),
        chain(&[v(1.7, 0.0, -4.0), v(2.2, -0.5, -7.2), v(3.0, -0.2, -10.0)], &[1.35, 1.2, 1.0], s),
        cyl(-1.8, -0.1, -11.4, 1.3, 1.0, s),
        cyl(3.0, -0.2, -11.0, 1.3, 1.0, s),
        // patch
        bx(0.2, 1.9, 0.5, 1.15, -4.2, -2.6),
    ];
    // pegs
    let peg = cfg.pick(0.45, 0.5);
    out.extend([-2.0, 2.0].map(|x| bx(x - peg, x + peg, -1.5, 1.5, -1.2, 1.4)));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts of the platform are whole, and the mast stands clear of the lamp house and of the hatch.
    #[test]
    fn platform_parts() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let house = house(cfg, &mut Rng::new(1)).translate(0.0, LAMP, Z2 + SLAB);
            let mast = mast(cfg, Z2 + SLAB);
            // hearth and posts stand on the platform
            let on_floor = &house + &cyl(0.0, 0.0, Z2, RIM, SLAB, 64);
            for (name, m) in [("house", &on_floor), ("mast", &mast), ("board", &code_board(cfg))] {
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
            }
            assert!((&house ^ &mast).is_empty());
            let hatch = &hatch(CLIMB[1], 0.9) ^ &bx(-20.0, 20.0, -20.0, 20.0, 70.0, 95.0);
            assert!((&hatch ^ &union(&[house, mast])).is_empty(), "fdm {fdm}");
        }
    }

    /// A ladder goes through its hatch.
    #[test]
    fn ladders_pass() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            for (k, z0, z1, r) in [(0, YARD, Z1 + SLAB, ROOM), (1, Z1 + SLAB, Z2 + SLAB, UPPER)] {
                let floor = floor(cfg, z1 - SLAB, r, CLIMB[k], 60.0, 16.0, 12.0, &mut Rng::new(2));
                assert!((&floor ^ &climb(cfg, CLIMB[k], z0, z1, r)).is_empty(), "{k}, fdm {fdm}");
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
