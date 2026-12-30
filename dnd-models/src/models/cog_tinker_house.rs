//! Tinker's House (#1604), 2x2. Pieces: house, roof.
use crate::geom::{rot, v};
use crate::kits::cog::{
    boiler, brick_joints, chick, dial, gauge, hen, pipe, plate, porthole, rivet, street, upright, valve, weathercock, Gear, GROUND, SINK,
};
use crate::kits::eth::curl;
use crate::kits::folk::Local;
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{ball, chest, filled, frustum, inset, lathe, seat_hole, seat_plate, stool};
use crate::kits::village::{arange, bx, chain, cyl, cyl_y, diff, hull, rod, torus, union, T};
use crate::kits::village_base::barrel;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Outer faces of the walls (x0, x1, y0, y1).
const R: [f64; 4] = [-19.0, 19.0, -11.0, 21.0];
/// Floor and wall head.
const FZ: f64 = 3.4;
const ZW: f64 = 45.0;
/// Axis, clear width and height of the round-headed door.
const DOOR: [f64; 3] = [-9.0, 13.0, 30.4];
/// Workbench window: axis, sill, clear width and height.
const WINDOW: [f64; 4] = [10.0, 12.6, 11.0, 17.0];
/// Barrel of the roof: foot, half width and rise of its elliptical section.
const EAVES: f64 = ZW + 1.6;
const BARREL: [f64; 2] = [20.6, 17.0];
/// Depth of the seat of the roof.
const SEAT: f64 = 1.8;
/// Thickness of the gears.
const GEAR: f64 = 1.8;
/// Half the width of a plate.
const LIM: f64 = 25.2;
/// The rails, and what stands in the street in front of the house.
const RAILS: [f64; 2] = [-23.4, -17.8];

/// The train up the front: over the door, two on the gable of the roof, one on the chimney, one on the mast of the vane.
fn train() -> [Gear; 5] {
    let door = Gear { c: [DOOR[0], 40.4], n: 8, a: 14.0 };
    let big = door.next(75.0, 14, 0.6);
    let mid = big.next(20.0, 10, 0.4);
    let chimney = mid.next(78.0, 8, 0.4);
    [door, big, mid, chimney, chimney.next(155.0, 8, 0.4)]
}

/// Round-headed outline of an opening as a solid between y0 and y1, `grow` wider all round but not downward.
fn arch(cfg: &Cfg, [x, z0, w, h]: [f64; 4], grow: f64, y0: f64, y1: f64) -> Manifold {
    let r = w / 2.0 + grow;
    let zs = z0 + h - w / 2.0;
    union(&[bx(x - r, x + r, y0, y1, z0, zs), cyl_y(x, zs, r, y0, y1, cfg.seg(64))])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1604);
    let gears = train();
    let inn = inset(R, T);
    let room = [inn[1] - inn[0], inn[3] - inn[2]];
    let door = [DOOR[0], FZ, DOOR[1], DOOR[2]];

    // brick shell, bare of joints where the roof sits
    let sides = [("front", R[1] - R[0]), ("back", R[1] - R[0]), ("left", R[3] - R[2]), ("right", R[3] - R[2])];
    let mut cuts = seat_hole(inn, FZ, ZW, SEAT);
    for (face, l) in sides {
        cuts.push(outer(&brick_joints(cfg, l, FZ + 2.6, ZW - 2.4), face, R));
        let l = if matches!(face, "front" | "back") { room[0] } else { room[1] };
        cuts.push(&inner(&brick_joints(cfg, l - 0.8, FZ + 1.2, ZW - 2.6), face, inn) ^ &bx(R[0] + 1.0, R[1] - 1.0, R[2] + 1.0, R[3] - 1.0, 0.0, 99.0));
    }
    let shell = diff(&bx(R[0], R[1], R[2], R[3], GROUND - 0.5, ZW), &cuts);

    // timber posts and wall plate, riveted band at the foot, frames
    let mut dress = Vec::new();
    for (face, l) in sides {
        let e = l / 2.0;
        let mut d = vec![plate(cfg, -e - 0.5, e + 0.5, GROUND - 0.5, FZ + 2.6), bx(-e - 0.6, e + 0.6, -0.6, SINK, ZW - 2.6, ZW)];
        d.extend([-1.0, 1.0].map(|s| post(cfg, s * (e - 1.0), 1.6, FZ + 2.4, ZW - 2.4)));
        dress.push(outer(&union(&d), face, R));
    }
    let mut openings = Vec::new();
    let mut bars = Vec::new();
    let front = front(cfg, door);
    dress.push(outer(&front, "front", R));
    for (face, u, z, r) in [("left", -8.5, 24.6, 4.4), ("right", 8.6, 27.0, 4.4)] {
        let [frame, cut, cross] = porthole(cfg, u, z, r, T);
        dress.push(outer(&frame, face, R));
        openings.push(outer(&cut, face, R));
        bars.push(outer(&cross, face, R));
    }
    dress.push(outer(&left(cfg), "left", R));
    dress.push(outer(&right(cfg), "right", R));
    dress.push(outer(&back(cfg), "back", R));
    // the lowest teeth of the gear on the gable hang in front of the wall
    let big = gears[1];
    let swing = cyl_y(big.c[0], big.c[1], big.tip() + 0.4, R[2] - 9.0, R[2] - 0.001, cfg.seg(64));
    let dress = diff(&union(&dress), &[swing, bx(inn[0], inn[1], inn[2], inn[3], FZ, 99.0)]);
    openings.push(outer(&union(&[arch(cfg, door, 0.0, -4.0, T + 1.0), arch(cfg, WINDOW, 0.0, -4.0, T + 1.0)]), "front", R));
    // the tools stand in the opening
    bars.push(outer(&tools(cfg).translate(WINDOW[0], -1.9, WINDOW[1]), "front", R));
    let floor = &bx(R[0], R[1], R[2], R[3], GROUND - 0.5, FZ) - &boards(cfg, inn);
    let walls = union(&[vec![diff(&(&shell + &dress), &openings), floor], bars].concat());

    // furniture reaches into the walls, never through them
    let fit = &union(&furniture(cfg, inn)) ^ &bx(R[0] + 1.2, R[1] - 1.2, R[2] + 1.2, R[3] - 1.2, FZ - 0.4, ZW - 6.0);

    let first = outer(&gears[0].solid(cfg, GEAR), "front", R);
    let ground = street(
        cfg,
        2.0,
        2.0,
        &RAILS,
        &[[R[0] - 0.5, R[1] + 0.5, R[2] - 0.5, R[3] + 0.5], [-16.6, 2.8, -15.4, -10.0], [-20.4, -14.0, -22.4, -18.8], [11.6, 16.4, -23.0, -18.2]],
        &mut rng,
    );
    let house = union(&[vec![walls, fit, first, ground], yard(cfg, &gears[0])].concat());
    // the gear over the door is higher than the wall: its top tooth stands free in front of the gable
    let above = bx(-LIM, LIM, R[2] - 0.25, LIM, ZW, 99.0);
    let house = &(&house ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 99.0)) - &above;
    filled(vec![("house", house), ("roof", roof(cfg, &gears, inn))])
}

/// Timber post on a wall, w wide on either side of x, with two pegs.
fn post(cfg: &Cfg, x: f64, w: f64, z0: f64, z1: f64) -> Manifold {
    let pegs = [z0 + 3.0, z1 - 2.0].map(|z| cyl_y(x, z, cfg.pick(0.45, 0.6), -0.9, 0.0, 12));
    union(&[bx(x - w, x + w, -0.6, SINK, z0, z1), union(&pegs)])
}

/// Joints of the floor boards.
fn boards(cfg: &Cfg, r: [f64; 4]) -> Manifold {
    let g = cfg.pick(0.17, 0.25);
    let ys = arange(r[2] + 3.4, r[3] - 1.0, 3.4);
    let mut cuts: Vec<Manifold> = ys.iter().map(|y| bx(r[0] + 0.5, r[1] - 0.5, y - g, y + g, FZ - 0.3, FZ + 1.0)).collect();
    cuts.extend(ys.iter().enumerate().map(|(i, y)| {
        let x = [-6.0, 7.0, 0.5][i % 3];
        bx(x - g, x + g, y - 3.4, *y, FZ - 0.3, FZ + 1.0)
    }));
    union(&cuts)
}

/// What is on the front besides the gears: the iron frame of the door, and the window with its bench.
fn front(cfg: &Cfg, door: [f64; 4]) -> Manifold {
    let rr = cfg.pick(0.42, 0.55);
    let studs = |[x, z0, w, h]: [f64; 4], q: f64, from: f64| {
        let (r, zs) = (w / 2.0 + q, z0 + h - w / 2.0);
        let mut m: Vec<Manifold> = (0..=6).map(|k| (PI * k as f64 / 6.0).sin_cos()).map(|(s, c)| rivet(cfg, x + r * c, -0.9, zs + r * s, rr)).collect();
        m.extend(arange(from, zs - 1.5, 4.0).into_iter().flat_map(|z| [-r, r].map(|u| rivet(cfg, x + u, -0.9, z, rr))));
        union(&m)
    };
    let [x, z0, w, _] = WINDOW;
    let (e, d) = (w / 2.0 + 1.6, 4.2);
    let mut out = vec![
        arch(cfg, door, 1.6, -0.9, SINK),
        studs(door, 0.8, FZ + 4.0),
        arch(cfg, WINDOW, 1.4, -0.9, SINK),
        studs(WINDOW, 0.7, z0 + 2.0),
        // bench: a board on a bracket that rises at 45 degrees, let into the wall up to the opening
        bx(x - e, x + e, -d, T, z0 - 1.2, z0),
        hull(&[bx(x - e + 0.8, x + e - 0.8, -d + 0.6, SINK, z0 - 1.21, z0 - 1.2), bx(x - e + 0.8, x + e - 0.8, -0.01, SINK, z0 - 5.8, z0 - 5.7)]),
    ];
    // plate with rivets on the front edge of the board
    out.extend([-1.5, -0.5, 0.5, 1.5].map(|k| rivet(cfg, x + 3.4 * k, -d, z0 - 0.6, 0.45)));
    out.extend([plate(cfg, 5.0, 15.0, 33.2, 40.0), gauge(cfg, 10.0, -0.4, 36.6, 2.3, 130.0)]);
    union(&out)
}

/// Tools on the bench of the window, their stand along X on the origin: hammer, spanner and screwdriver stand on end in a rack,
/// beside them a vise that holds a gear.
fn tools(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.55, 0.65);
    let post = |x: f64, h: f64| cyl(x, 0.0, 0.5, r, h, 16);
    let flat = |poly: &[[f64; 2]], x: f64| upright(poly, -r, r).translate(x, 0.0, 0.0);
    let spanner = &cyl_y(0.0, 8.2, 1.5, -r, r, cfg.seg(24)) - &bx(-0.6, 0.6, -2.0, 2.0, 8.2, 11.0);
    union(&[
        bx(-5.2, 2.4, -1.1, 1.1, -0.3, 1.5),
        // hammer
        post(-4.3, 6.4),
        bx(-5.7, -3.1, -0.8, 0.8, 6.4, 8.0),
        // spanner
        post(-1.9, 6.6),
        spanner.translate(-1.9, 0.0, 0.0),
        // screwdriver, its handle down
        cyl(0.1, 0.0, 0.5, 0.95, 3.0, 16),
        post(0.1, 6.2),
        flat(&[[-0.9, 7.4], [-0.9, 6.6], [0.0, 5.7], [0.9, 6.6], [0.9, 7.4]], 0.1),
        // vise
        bx(3.2, 5.6, -1.0, 1.0, -0.3, 0.9),
        bx(3.2, 4.0, -1.0, 1.0, 0.0, 2.6),
        bx(4.8, 5.6, -1.0, 1.0, 0.0, 2.6),
        Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.0).scale(0.6, 0.6, 0.6).rotate(0.0, 0.0, 90.0).translate(4.1, 0.0, 3.4),
    ])
}

/// Left wall: two meshing gears with a crank to wind the works by hand, a rain pipe into the barrel, a gauge.
fn left(cfg: &Cfg) -> Manifold {
    let low = Gear { c: [8.4, 18.0], n: 14, a: 8.0 };
    let high = low.next(84.0, 10, 0.4);
    let [x, z] = low.c;
    // crank: arm on the hub, handle away from the wall
    let y = -GEAR - 0.3;
    let r = cfg.pick(0.75, 0.85);
    let crank = [
        chain(&[v(x, y, z), v(x - 3.4, y, z + 3.4)], &[1.1, 1.0], 20),
        rod(v(x - 3.4, y, z + 3.4), v(x - 3.4, y - 2.6, z + 3.4), r, 20),
        ball(cfg, x - 3.4, y - 2.6, z + 3.4, 1.1, [1.0; 3], 20),
    ];
    union(&[
        vec![
            low.solid(cfg, GEAR),
            high.solid(cfg, GEAR),
            pipe(cfg, &[v(-1.0, 0.3, 40.4), v(-1.0, -1.6, 38.8), v(-1.0, -1.6, 17.0), v(-1.0, -2.9, 15.4), v(-1.0, -2.9, 12.4)], 1.0, &[(1, 0.12), (1, 0.8)]),
            plate(cfg, -13.0, -4.0, 32.0, 39.4),
            gauge(cfg, -8.5, -0.4, 35.7, 2.4, 40.0),
            // coal hatch with its handle
            plate(cfg, -12.4, -4.6, 7.6, 16.4),
            bx(-10.6, -6.4, -1.3, 0.0, 11.3, 12.7),
        ],
        crank.to_vec(),
    ]
    .concat())
}

/// Right wall: pipes from the boiler into the house and along the wall, with a valve on each.
fn right(cfg: &Cfg) -> Manifold {
    let line = [v(-4.6, -1.9, 24.0), v(-4.6, -1.9, 34.6), v(5.0, -1.9, 38.6), v(12.4, -1.9, 38.6), v(12.4, 0.3, 38.6)];
    let foot = [v(-2.0, -2.2, 8.4), v(10.2, -2.2, 8.4), v(12.2, -2.2, 10.4), v(12.2, -2.2, 17.0), v(12.2, 0.3, 19.0)];
    union(&[
        pipe(cfg, &line, 1.15, &[(0, 0.7), (1, 0.5), (2, 0.5)]),
        pipe(cfg, &foot, 1.0, &[(0, 0.35), (0, 0.75), (2, 0.5)]),
        valve(cfg, v(-4.6, -1.9, 30.0), 2.0, 2.4),
        valve(cfg, v(4.6, -2.2, 8.4), 1.8, 2.2),
        plate(cfg, 2.4, 8.4, 12.4, 18.4),
        gauge(cfg, 5.4, -0.4, 15.4, 2.1, 110.0),
    ])
}

/// Rear wall: a clock that two small gears drive, a patch of riveted plates, a pipe with a valve and a steam whistle.
fn back(cfg: &Cfg) -> Manifold {
    let small = Gear { c: [-10.0, 21.0], n: 10, a: 0.0 };
    let less = small.next(-68.0, 8, 0.4);
    let whistle = lathe(cfg, &[[0.0, 0.0], [1.1, 0.0], [1.1, 1.0], [0.7, 1.6], [1.2, 2.2], [1.2, 5.0], [0.6, 6.0], [0.0, 6.0]], 11.0, -1.9, 33.0, 24);
    union(&[
        dial(cfg, 0.5, 29.0, 7.4, [148.0, 62.0]),
        small.solid(cfg, GEAR),
        less.solid(cfg, GEAR),
        pipe(cfg, &[v(11.0, 0.3, 10.0), v(11.0, -1.9, 12.0), v(11.0, -1.9, 33.6)], 1.0, &[(1, 0.15), (1, 0.55), (1, 0.93)]),
        valve(cfg, v(11.0, -1.9, 19.0), 1.8, 1.4),
        whistle,
        plate(cfg, -14.6, -8.6, 32.0, 39.6),
        plate(cfg, -1.6, 7.0, 9.0, 17.0),
        gauge(cfg, 2.7, -0.4, 13.0, 2.4, 75.0),
    ])
}

/// Door leaf, bench under the window with a chick in the works, folding bed, chest, shelf with finished chicks, drawers, stool.
fn furniture(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    // the leaf stands open against the left wall: iron on wood, with a round light
    let (w, t) = (11.8, 1.6);
    let leaf = arch(cfg, [0.0, 0.0, w, DOOR[2] - 1.0], 0.0, -0.6, t);
    let g = cfg.pick(0.17, 0.25);
    let mut cut: Vec<Manifold> = [-0.25, 0.0, 0.25].iter().map(|q| bx(q * w - g, q * w + g, t - 0.3, t + 1.0, 0.8, 19.0)).collect();
    cut.push(cyl_y(0.0, 23.4, 2.4, t - 0.7, t + 2.0, cfg.seg(32)));
    let mut leaf = vec![diff(&leaf, &cut), &cyl_y(0.0, 23.4, 3.2, 0.0, t + 0.5, cfg.seg(32)) - &cyl_y(0.0, 23.4, 2.4, t - 0.7, t + 2.0, cfg.seg(32))];
    for z in [4.0, 16.0] {
        leaf.push(bx(-w / 2.0, w / 2.0, 0.0, t + 0.4, z - 0.9, z + 0.9));
        leaf.extend([-0.36, -0.12, 0.12, 0.36].map(|q| rivet(cfg, q * w, t + 0.4, z, cfg.pick(0.42, 0.55))));
    }
    leaf.push(ball(cfg, 0.38 * w, t + 0.5, 11.6, 0.9, [1.0; 3], 16));
    let leaf = union(&leaf).rotate(0.0, 0.0, -90.0).translate(inn[0], inn[2] + w / 2.0 + 0.2, FZ - 0.2);

    let mut out = vec![leaf, stool(cfg, 4.0, 2.6, FZ, 5.2, 2.0), chest(cfg, inn[0] + 2.8, 6.9, FZ, 90.0, 6.4, 4.4, 3.4)];

    // bench: a board on two trestles and a back; on it the chick in the works, its head, a gear
    let (x0, x1, y1, top) = (2.6, inn[1], inn[2] + 5.6, FZ + 8.4);
    out.extend([
        bx(x0, x1 + 0.5, inn[2] - 0.5, y1, top - 1.4, top),
        bx(x0 + 0.8, x0 + 2.6, inn[2] - 0.5, y1 - 0.8, FZ - 0.3, top - 1.0),
        bx(x1 - 2.0, x1 + 0.5, inn[2] - 0.5, y1 - 0.8, FZ - 0.3, top - 1.0),
        bx(x0 + 1.0, x1, inn[2] - 0.5, inn[2] + 1.0, FZ - 0.3, top - 1.0),
        chick(cfg, false).rotate(0.0, 0.0, 200.0).translate(7.6, y1 - 2.6, top),
        ball(cfg, 11.2, y1 - 2.0, top + 1.1, 1.4, [1.0; 3], 32),
        rod(v(11.2, y1 - 2.0, top + 1.1), v(12.9, y1 - 2.6, top + 0.9), cfg.pick(0.5, 0.6), 12),
        Gear { c: [0.0, 0.0], n: 10, a: 0.0 }.solid(cfg, 1.0).scale(0.42, 0.7, 0.42).rotate(-90.0, 0.0, 0.0).translate(14.4, y1 - 2.2, top + 0.2),
        rod(v(3.6, y1 - 3.6, top + 0.4), v(4.6, y1 - 1.0, top + 0.4), cfg.pick(0.5, 0.6), 12),
        bx(4.0, 5.3, y1 - 1.7, y1 - 0.5, top - 0.2, top + 1.1),
    ]);
    out.push(inner(&bed(cfg).translate(-6.6, 0.0, 0.0), "back", inn));

    // drawers for small parts, in the other rear corner; on them an oil can
    let (dw, dh) = (8.6, 12.0);
    let mut faces = Vec::new();
    for i in 0..3 {
        for j in 0..4 {
            let (u, z) = (-dw / 2.0 + dw * (i as f64 + 0.5) / 3.0, 0.7 + (dh - 1.4) * (j as f64 + 0.5) / 4.0);
            faces.push(bx(u - 1.15, u + 1.15, -5.6, -4.0, z - 1.05, z + 1.05));
            faces.push(ball(cfg, u, -5.6, z, 0.5, [1.0; 3], 12));
        }
    }
    // no smaller than the walls of a print allow
    let small = cfg.pick(0.8, 1.0);
    let can = lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.6, 1.4], [0.6, 3.0], [0.55, 4.8], [0.0, 4.8]], 1.4, -2.6, dh, 24);
    let drawers = union(&[vec![bx(-dw / 2.0, dw / 2.0, -5.2, 0.5, -0.3, dh), can, chick(cfg, true).scale(small, small, small).translate(-2.0, -2.6, dh)], faces].concat());
    out.push(inner(&drawers.translate(room_x(inn) - dw / 2.0, 0.0, FZ), "back", inn));

    // the brood on its shelf looks at the room
    let shelf = hull(&[bx(-7.0, 7.0, -4.2, 0.5, -1.0, 0.0), bx(-7.0, 7.0, 0.0, 0.5, -5.2, -5.1)]);
    let brood = [-4.6, 0.0, 4.6].map(|x| chick(cfg, true).rotate(0.0, 0.0, 4.0 * x).translate(x, -1.9, 0.0));
    out.push(inner(&union(&[vec![shelf], brood.to_vec()].concat()).translate(1.6, 0.0, FZ + 10.0), "right", inn));

    // left wall behind the door: a board with a saw, a square and a coil of wire
    let mut board = vec![bx(-4.6, 4.6, -0.8, 0.5, 0.0, 7.6)];
    let saw = [[-3.8, 1.2], [-2.2, 1.2], [2.6, 2.6], [2.6, 3.4], [-2.2, 4.0], [-3.8, 4.0]];
    board.push(upright(&saw, -1.5, 0.0));
    board.push(torus(1.3, cfg.pick(0.4, 0.5), 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(2.6, -0.9, 5.6));
    board.push(upright(&[[-3.4, 5.0], [0.2, 5.0], [0.2, 6.0], [-2.4, 6.0], [-2.4, 7.0], [-3.4, 7.0]], -1.4, 0.0));
    out.push(inner(&union(&board).translate(3.0, 0.0, FZ + 7.6), "left", inn));
    out
}

/// Half the length of the rear wall inside.
fn room_x(inn: [f64; 4]) -> f64 {
    (inn[1] - inn[0]) / 2.0
}

/// Bed that folds up into its frame on the wall, let down on its legs; face-local, 17 long. Two chains hold its outer corners.
fn bed(cfg: &Cfg) -> Manifold {
    let (e, d, z) = (8.5, 7.8, FZ + 5.0);
    let r = cfg.pick(0.5, 0.65);
    let mut m = vec![
        bx(-e, e, -d, SINK, z - 1.2, z),
        // mattress, blanket with a fold, pillow
        hull(&[bx(-e + 0.7, e - 0.7, -d + 0.7, 0.0, z - 0.1, z + 0.9), bx(-e + 1.1, e - 1.1, -d + 1.1, 0.0, z - 0.1, z + 1.3)]),
        hull(&[bx(-2.6, e - 0.5, -d + 0.5, 0.0, z - 0.1, z + 1.2), bx(-2.2, e - 0.9, -d + 0.9, 0.0, z - 0.1, z + 1.7)]),
        bx(-3.4, -1.8, -d + 0.5, 0.0, z - 0.1, z + 2.0),
        ball(cfg, -e + 2.9, -d / 2.0, z + 1.5, 1.0, [1.7, 2.7, 0.9], 28),
        // the frame it folds into
        bx(-e - 0.9, -e + 0.5, -0.9, SINK, z - 1.2, z + 10.4),
        bx(e - 0.5, e + 0.9, -0.9, SINK, z - 1.2, z + 10.4),
        bx(-e - 0.9, e + 0.9, -0.9, SINK, z + 9.2, z + 10.6),
    ];
    for s in [-1.0, 1.0] {
        let x = s * (e - 0.8);
        // leg, hinge, chain
        m.push(bx(x - 0.8, x + 0.8, -d + 0.2, -d + 1.8, FZ - 0.3, z - 1.0));
        m.push(rod(v(x - 1.6 * s, -0.7, z + 0.1), v(x + 0.9 * s, -0.7, z + 0.1), 0.8, 16));
        m.push(rod(v(x, -d + 0.8, z - 0.4), v(x, 0.2, z + 8.2), r, 12));
        m.extend((1..6).map(|k| k as f64 / 6.0).map(|q| ball(cfg, x, (-d + 0.8) * (1.0 - q) + 0.2 * q, z - 0.4 + 8.6 * q, r + 0.35, [1.0; 3], 16)));
    }
    union(&m)
}

/// In front of and beside the house: doorstep, the treadle that turns the first gear, steam vent, a chick on its way, boiler, barrel.
fn yard(cfg: &Cfg, first: &Gear) -> Vec<Manifold> {
    let y = R[2];
    let mut out = vec![
        // doorstep, a riveted plate on top
        bx(-16.4, -1.6, y - 3.4, y + 0.5, GROUND - 0.5, FZ - 0.4),
        bx(-15.8, -2.2, y - 2.8, y + 0.5, GROUND, FZ),
    ];
    out.extend([-15.0, -9.0, -3.0].map(|x| ball(cfg, x, y - 2.0, FZ, cfg.pick(0.45, 0.55), [1.0, 1.0, 0.7], 16)));
    // whoever steps on the treadle turns the gear over the door by a rod
    let r = cfg.pick(0.75, 0.85);
    let pin = [first.c[0] + 2.4, first.c[1] - 0.9];
    let face = y - GEAR - 0.4;
    out.push(cyl_y(pin[0], pin[1], 1.05, face - 0.5, y, 20));
    out.push(chain(&[v(pin[0], face, pin[1]), v(0.8, y - 0.9, 35.4), v(0.8, y - 0.9, 3.0)], &[r], 20));
    out.push(ball(cfg, 0.8, y - 0.9, 35.4, 1.3, [1.0; 3], 20));
    out.extend([10.0, 28.0].map(|z| bx(-0.7, 2.3, y - 1.4, y + SINK, z - 0.7, z + 0.7)));
    out.push(hull(&[bx(-0.7, 2.3, y - 3.4, y - 3.3, GROUND - 0.5, GROUND + 0.5), bx(-0.7, 2.3, y - 0.6, y, GROUND - 0.5, GROUND + 1.6)]));

    // steam vent between the rails
    let (vx, vy) = (-17.2, (RAILS[0] + RAILS[1]) / 2.0);
    let slots: Vec<Manifold> = [-1.0, 0.0, 1.0].map(|k| bx(vx + 1.1 * k - 0.28, vx + 1.1 * k + 0.28, vy - 1.0, vy + 1.0, GROUND + 0.1, 9.0)).to_vec();
    out.push(diff(&cyl(vx, vy, GROUND - 0.5, 2.1, 1.0, cfg.seg(40)), &slots));
    out.push(curl(cfg, v(vx, vy, GROUND + 0.6), 7.6, 0.0, 1.0));

    // the chick that got away, following the rails toward the door
    let run = chick(cfg, true).rotate(0.0, 0.0, -78.0).translate(14.0, vy, GROUND);
    out.push(run);

    // boiler, its fire door toward the street
    out.push(boiler(cfg, R[1] + 1.2, 0.4, GROUND, 4.2, 20.0, 40.0));
    out.push(barrel(cfg, -21.9, 6.0, GROUND - 0.5, 2.9, 9.6));
    // coal for the boiler
    for (x, y, r) in [(21.6, -7.6, 1.5), (23.4, -6.6, 1.2), (21.4, -9.4, 1.1), (23.4, -8.8, 1.2), (22.4, -8.0, 1.7)] {
        out.push(ball(cfg, x, y, GROUND + 0.2, r, [1.0, 1.0, 0.95], 8));
    }
    out
}

/// Half-ellipse of the roof, `d` smaller, as a solid between y0 and y1.
fn vault(cfg: &Cfg, d: f64, y0: f64, y1: f64) -> Manifold {
    let n = cfg.seg(96) / 2;
    let p: Vec<[f64; 2]> = (0..=n).map(|k| PI * k as f64 / n as f64).map(|t| [(BARREL[0] - d) * t.cos(), EAVES + (BARREL[1] - d) * t.sin()]).collect();
    upright(&p, y0, y1)
}

/// The roof: an old boiler of copper plates cut in half, with brick gables, the upper gears, chimney, weathercock and hen.
fn roof(cfg: &Cfg, gears: &[Gear; 5], inn: [f64; 4]) -> Manifold {
    let [y0, y1] = [R[2], R[3]];
    // gables in brick within a copper rim
    let body = union(&[
        frustum(&R, ZW, &[-BARREL[0], BARREL[0], y0, y1], EAVES),
        bx(-BARREL[0], BARREL[0], y0, y1, EAVES - 0.01, EAVES + 0.01),
        vault(cfg, 0.0, y0, y1),
    ]);
    let brick = &union(&[
        outer(&brick_joints(cfg, 36.0, EAVES + 0.8, EAVES + 16.0), "front", R),
        outer(&brick_joints(cfg, 36.0, EAVES + 0.8, EAVES + 16.0), "back", R),
    ]) ^ &vault(cfg, 1.9, y0 - 2.0, y1 + 2.0);
    let mut out = vec![&body - &brick, seat_plate(inn, ZW, SEAT)];

    // bands with a row of rivets on either side
    let rr = cfg.pick(0.42, 0.55);
    let bands = [y0 + 0.9, y0 + 7.8, y0 + 16.0, y0 + 24.2, y1 - 0.9];
    for (i, y) in bands.iter().enumerate() {
        out.push(vault(cfg, -0.5, y - 0.9, y + 0.9));
        let rows: &[f64] = if i == 0 || i == bands.len() - 1 { &[0.0] } else { &[-1.8, 1.8] };
        for dy in rows {
            let d = if *dy == 0.0 { 0.5 } else { 0.0 };
            out.extend((1..16).map(|k| PI * k as f64 / 16.0).map(|t| {
                ball(cfg, (BARREL[0] + d) * t.cos(), y + dy, EAVES + (BARREL[1] + d) * t.sin(), rr, [1.0; 3], 12)
            }));
        }
    }

    // chimney on the front gable, behind its gear
    let [cx, _] = gears[3].c;
    let ch = [cx - 3.7, cx + 3.7, y0, y0 + 7.4];
    let zc = gears[3].c[1] + 11.0;
    let mut joints: Vec<Manifold> = ["front", "right", "back", "left"].map(|f| outer(&brick_joints(cfg, 7.4, 56.0, zc - 1.2), f, ch)).to_vec();
    joints.push(cyl(cx, y0 + 3.7, zc - 5.0, 1.6, 20.0, cfg.seg(32)));
    let cap = inset(ch, -0.9);
    let stack = union(&[
        bx(ch[0], ch[1], ch[2], ch[3], 50.0, zc),
        frustum(&ch, zc - 0.9, &cap, zc),
        bx(cap[0], cap[1], cap[2], cap[3], zc - 0.01, zc + 1.2),
        lathe(cfg, &[[0.0, zc + 1.1], [2.6, zc + 1.1], [2.6, zc + 1.6], [2.2, zc + 2.0], [2.2, zc + 3.4], [2.8, zc + 4.0], [2.8, zc + 4.8], [0.0, zc + 4.8]], cx, y0 + 3.7, 0.0, 40),
    ]);
    out.push(diff(&stack, &joints));
    out.push(curl(cfg, v(cx + 2.4, y0 + 3.7, zc + 4.4), 8.0, 0.0, 1.2));

    // mast of the weathercock: an iron post on the crest, behind the last gear
    let [mx, mz] = gears[4].c;
    let (my, top) = (y0 + 2.0, mz + 5.6);
    let half = 2.0;
    out.push(bx(mx - half, mx + half, y0, y0 + 2.0 * half, 58.0, top));
    out.push(frustum(&[mx - half, mx + half, y0, y0 + 2.0 * half], top - 0.01, &[mx - 1.2, mx + 1.2, my - 1.2, my + 1.2], top + 1.2));
    for x in [mx - half, mx + half] {
        out.extend([64.6, 68.0, 71.4].map(|z| ball(cfg, x, my, z, 0.5, [0.8, 1.0, 1.0], 12)));
    }
    let zv = top + 7.0;
    out.push(cyl(mx, my, top, cfg.pick(1.0, 1.1), zv - top, 24));
    out.push(ball(cfg, mx, my, top + 3.6, 1.7, [1.0; 3], 24));
    // the wind has turned him to the hen
    out.push(weathercock(cfg).rotate(0.0, 0.0, 72.0).translate(mx, my, zv));

    out.extend(gears[1..].iter().map(|g| outer(&g.solid(cfg, GEAR), "front", R)));

    // the hen has built her nest on the warm copper
    let (hy, hz) = (y0 + 20.1, EAVES + BARREL[1]);
    out.push(ball(cfg, 0.0, hy, hz + 0.1, 3.2, [1.0, 1.0, 0.35], 32));
    for (k, (r, z)) in [(3.1, 0.3), (3.4, 0.9), (3.0, 1.5)].into_iter().enumerate() {
        // rings of straw, each tilted a little
        out.push(torus(r, cfg.pick(0.65, 0.75), 12, cfg.seg(40)).rotate(3.0 * (k as f64 - 1.0), 3.0, 0.0).translate(0.0, hy, hz + z));
    }
    out.push(hen(cfg, &Local(v(0.0, hy + 0.5, hz + 0.9), rot(0.0, 0.0, 0.0), 1.0)));
    out.extend([[-1.9, -2.2], [1.9, -2.3]].map(|[x, y]| ball(cfg, x, hy + y, hz + 2.1, 0.95, [1.0, 1.0, 1.2], 20)));

    // hollow under the barrel: a gable of 45 degrees, open between the walls
    let (e, z) = (inn[1] - 2.0, EAVES - 0.1);
    let peak = [[-e, ZW - 9.0], [e, ZW - 9.0], [e, z], [0.6, z + e - 0.6], [-0.6, z + e - 0.6], [-e, z]];
    let hollow = upright(&peak, inn[2] + 2.0, inn[3] - 2.0);
    // nothing but the seat below the wall head, except the teeth in front of the wall
    let rub = bx(-LIM, LIM, y0 - 0.25, inn[2] - SEAT, ZW - 9.0, ZW);
    &diff(&union(&out), &[hollow, rub]) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 120.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and the roof does not cut into the house.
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

    /// The upper gears stay on the gable, below the crest where they lie on it, and in front of what carries them.
    #[test]
    fn train_fits_the_front() {
        let [door, big, mid, chimney, vane] = train();
        assert!(door.c[1] - door.tip() > FZ + DOOR[2] + 1.6, "the gear cuts the frame of the door");
        assert!(big.c[1] - big.tip() > ZW - SEAT, "the roof would stand on a tooth");
        for g in [big, mid] {
            for k in 0..72 {
                let (s, c) = (PI * k as f64 / 36.0).sin_cos();
                let (x, z) = (g.c[0] + g.tip() * c, g.c[1] + g.tip() * s - EAVES);
                assert!(z < 0.0 || (x / BARREL[0]).hypot(z / BARREL[1]) < 1.0, "beyond the gable: {x:.1}, {z:.1}");
            }
        }
        // chimney and mast stand clear of each other
        assert!(chimney.c[0] - 3.7 - (vane.c[0] + 2.0) > 1.0);
    }
}
