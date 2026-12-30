//! Orrery Observatory (#1609), 2x2. Pieces: house, gallery, dome.
//!
//! A round house. On its star floor stands the orrery; the gallery above carries the telescope on its geared mount, below a
//! copper dome with a slot. The toothed ring of the dome meets a pinion on the wall: the dome can be turned to any angle.
use crate::geom::v;
use crate::kits::cog::{dial, gauge, pipe, plate, porthole, street, valve, weathercock, Gear, GROUND, SINK};
use crate::kits::cog_house::{dome, dome_height, drum, finial, hoop, lamp, on_drum, outline, round_plug, round_seat, studs, vent, Head, CROWN, GEAR, SEAT};
use crate::kits::underdark::{ball, filled, lathe, stool};
use crate::kits::village::{bx, chain, cyl, cyl_x, cyl_y, diff, hull, rod, torus, union, CLEAR};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Center of the house on the plate, outer radius and bore of its wall.
const C: [f64; 2] = [0.0, 4.4];
const RO: f64 = 19.6;
const RI: f64 = 17.2;
/// Floor and wall head of the house, floor and wall head of the gallery.
const F1: f64 = 3.4;
const W1: f64 = 40.0;
const F2: f64 = 41.6;
const W2: f64 = 50.0;
/// Teeth of the ring below the dome; its pitch radius is half of it.
const RING: usize = 41;
/// Direction of the pinion, degrees from -Y toward +X.
const TURN: f64 = 45.0;
/// The door [middle, sill, width, height].
const DOOR: [f64; 4] = [0.0, F1, 12.4, 30.4];
/// The planets: distance from the sun, height of the arm, direction (degrees), radius.
const PLANETS: [[f64; 4]; 5] = [[5.2, 11.4, 250.0, 1.3], [7.4, 14.2, 20.0, 1.7], [9.6, 17.0, 140.0, 1.9], [11.4, 19.8, 305.0, 2.6], [11.8, 22.6, 80.0, 2.2]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1609);
    let put = |m: Manifold| m.translate(C[0], C[1], 0.0);
    filled(vec![("house", house(cfg, &mut rng)), ("gallery", put(gallery(cfg))), ("dome", put(shell(cfg)))])
}

/// The toothed ring of the dome, seen from above.
fn teeth() -> Gear {
    Gear { c: [0.0, 0.0], n: RING, a: 0.0 }
}

/// Ring between two radii and two heights.
fn ring(cfg: &Cfg, r: f64, q: f64, z0: f64, z1: f64) -> Manifold {
    &cyl(0.0, 0.0, z0, r, z1 - z0, cfg.seg(128)) - &cyl(0.0, 0.0, z0 - 1.0, q, z1 - z0 + 2.0, cfg.seg(128))
}

/// Star of n points, flat, between two heights.
fn star(n: usize, r: f64, q: f64, z0: f64, z1: f64) -> Manifold {
    let p: Vec<[f64; 2]> = (0..2 * n)
        .map(|k| (PI * k as f64 / n as f64 + PI / 2.0, if k % 2 == 0 { r } else { q }))
        .map(|(t, r)| [r * t.cos(), r * t.sin()])
        .collect();
    Manifold::extrude(&crate::kits::village::section(&p), z1 - z0).translate(0.0, 0.0, z0)
}

fn house(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let wall = &drum(cfg, RO, RI, F1, W1) - &round_seat(cfg, RI, W1);
    let mut dress = vec![hoop(cfg, RO, 0.7, GROUND, F1 + 2.8), hoop(cfg, RO, 0.7, W1 - 3.0, W1), hoop(cfg, RO, 0.6, 22.4, 24.6)];
    let mut holes = vec![on_drum(&outline(cfg, DOOR, Head::Round, 0.0, -6.0, 6.0), RO, 0.0)];
    let mut bars = Vec::new();
    // the frames of the openings are deep enough for the bend of the wall
    dress.push(on_drum(&union(&[outline(cfg, DOOR, Head::Round, 1.6, -0.9, 2.1), studs(cfg, DOOR, Head::Round, 0.8, F1 + 4.0)]), RO, 0.0));
    for a in [82.0, 180.0, -62.0] {
        let [frame, cut, cross] = porthole(cfg, 0.0, 18.0, 4.2, 2.6);
        let back = cyl_y(0.0, 18.0, 5.7, -0.8, 1.6, cfg.seg(64));
        dress.push(on_drum(&union(&[frame, back]), RO, a));
        holes.push(on_drum(&cut, RO, a));
        bars.push(on_drum(&cross.translate(0.0, 0.3, 0.0), RO, a));
    }
    // plates carry what is mounted on the round wall
    let pad = |x0: f64, x1: f64, z0: f64, z1: f64| &plate(cfg, x0, x1, z0, z1) + &bx(x0, x1, -0.4, 1.6, z0, z1);
    // pinion with its crank, in mesh with the ring of the dome
    let pinion = teeth().next(TURN - 90.0, 8, 0.6);
    let pin_r = RING as f64 / 2.0 + pinion.r() + 0.6;
    let (z1, side) = (W1 - 6.0, pin_r - RO);
    let post = union(&[
        hull(&[bx(-2.2, 2.2, -0.2, 1.6, z1 - 7.4, z1), cyl(0.0, -side, z1 - 1.0, 1.9, 1.0, cfg.seg(24))]),
        cyl(0.0, -side, z1 - 0.5, 1.2, W2 - z1 + 1.4, cfg.seg(24)),
        // hand wheel at the foot of the shaft
        torus(2.4, cfg.pick(0.55, 0.65), 12, cfg.seg(32)).translate(0.0, -side, z1 + 2.2),
        bx(-2.4, 2.4, -side - 0.6, -side + 0.6, z1 + 1.7, z1 + 2.7),
    ]);
    bars.push(on_drum(&post, RO, TURN));
    bars.push(pinion.solid(cfg, 1.8).rotate(-90.0, 0.0, 0.0).translate(0.0, 0.0, W2 + 0.7));
    dress.push(on_drum(&union(&[pad(-3.4, 3.4, 8.0, 16.0), gauge(cfg, 0.0, -0.4, 12.0, 2.3, 60.0)]), RO, TURN));
    dress.push(on_drum(&union(&[pad(-3.2, 3.2, 27.0, 34.6), gauge(cfg, 0.0, -0.4, 30.8, 2.3, 110.0)]), RO, -32.0));
    // star clock over the rear window, gears beside it
    dress.push(on_drum(&union(&[dial(cfg, 0.0, 30.6, 5.4, [100.0, 20.0]), cyl_y(0.0, 30.6, 5.4, -0.7, 1.4, cfg.seg(64))]), RO, 180.0));
    let one = Gear { c: [0.0, 30.0], n: 10, a: 0.0 };
    let hub = |g: &Gear| cyl_y(g.c[0], g.c[1], 2.2, -1.0, 1.6, cfg.seg(24));
    for (a, g) in [(-62.0, one), (82.0, one), (-118.0, Gear { c: [0.0, 14.0], n: 14, a: 0.0 })] {
        dress.push(on_drum(&union(&[g.solid(cfg, GEAR), hub(&g)]), RO, a));
    }
    // pipe up the wall, with a valve
    let line = [v(0.0, 1.0, 8.0), v(0.0, -1.9, 10.6), v(0.0, -1.9, 33.0), v(0.0, 1.0, 35.6)];
    dress.push(on_drum(&union(&[pipe(cfg, &line, 1.1, &[(1, 0.15), (1, 0.5), (1, 0.85)]), valve(cfg, v(0.0, -1.9, 18.0), 1.9, 1.4)]), RO, 125.0));

    let bore = cyl(0.0, 0.0, F1, RI, 60.0, cfg.seg(128));
    let shell = diff(&(&wall + &(&union(&dress) - &bore)), &holes);
    // star floor with a brass ring
    let g = cfg.pick(0.2, 0.28);
    let mut inlay = vec![star(8, 14.6, 6.4, F1 - 0.35, F1 + 1.0)];
    inlay.extend((0..16).map(|k| bx(15.2, RI - 0.2, -g, g, F1 - 0.35, F1 + 1.0).rotate(0.0, 0.0, 22.5 * k as f64)));
    let floor = union(&[
        diff(&cyl(0.0, 0.0, GROUND - 0.5, RO, F1 - GROUND + 0.5, cfg.seg(128)), &inlay),
        star(8, 13.6, 5.7, F1 - 0.5, F1),
        ring(cfg, 15.9, 14.9, F1 - 0.4, F1 + 0.5),
    ]);
    let heads = (0..24).map(|k| ball(cfg, 15.4, 0.0, F1 + 0.5, 0.42, [1.0, 1.0, 0.7], 12).rotate(0.0, 0.0, 15.0 * k as f64 + 7.5));
    let mut out = vec![shell, floor, orrery(cfg)];
    out.extend(bars);
    out.extend(heads);
    // things along the wall, clear of the planets
    let fit = &union(&[
        on_drum(&star_map(cfg), RI, 128.0),
        ladder(cfg, [-3.2, RI - 1.6, F1 - 0.3], [-3.2, RI - 1.0, W1 - SEAT - 0.8], 4.6, 9, 0.8, 0.75, 0.0),
    ]) ^ &cyl(0.0, 0.0, F1 - 0.4, RI + 1.2, W1 - SEAT - F1, cfg.seg(128));
    out.push(fit);
    let tower = union(&out).translate(C[0], C[1], 0.0);

    let y = C[1] - RO;
    let keep = [[-9.4, 9.4, y - 5.0, 0.0], [-RO, RO, C[1] - 12.0, C[1] + 12.0], [-14.0, 14.0, C[1] - 18.0, C[1] + 19.0]];
    let mut yard = vec![
        tower,
        street(cfg, 2.0, 2.0, &[], &keep, rng),
        bx(-8.4, 8.4, y - 4.2, y + 2.0, GROUND - 0.5, F1 - 0.4),
        bx(-7.6, 7.6, y - 3.2, y + 2.0, GROUND, F1),
        lamp(cfg, -19.6, -19.6, 27.0),
        vent(cfg, 20.6, 21.8, 0.0),
        // a sundial for those who come by day
        lathe(cfg, &[[0.0, -0.5], [2.6, -0.5], [2.6, 0.6], [1.3, 1.8], [1.3, 6.0], [3.0, 7.8], [3.0, 8.8], [0.0, 8.8]], 19.6, -19.4, GROUND, 32),
        crate::kits::cog::upright(&[[-2.2, 0.0], [1.6, 0.0], [1.6, 3.4]], -0.5, 0.5).rotate(0.0, 0.0, 60.0).translate(19.6, -19.4, GROUND + 8.6),
    ];
    yard.extend([-6.4, 0.0, 6.4].map(|x| ball(cfg, x, y - 2.5, F1, 0.5, [1.0, 1.0, 0.7], 12)));
    &union(&yard) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

/// Chart of a constellation on the inner side of the wall; its face toward +Y.
fn star_map(cfg: &Cfg) -> Manifold {
    let pts = [[-3.4, 14.0], [-1.0, 18.4], [2.2, 17.0], [3.6, 21.4], [0.2, 24.0]];
    let mut out = vec![bx(-5.4, 5.4, -1.2, 1.7, F1 + 7.6, F1 + 23.0), bx(-6.0, 6.0, -1.2, 2.3, F1 + 22.4, F1 + 24.0), bx(-6.0, 6.0, -1.2, 2.3, F1 + 6.6, F1 + 8.2)];
    out.extend(pts.windows(2).map(|p| rod(v(p[0][0], 1.7, p[0][1]), v(p[1][0], 1.7, p[1][1]), cfg.pick(0.4, 0.5), 12)));
    out.extend(pts.iter().map(|p| ball(cfg, p[0], 1.7, p[1], 0.8, [1.0, 0.9, 1.0], 16)));
    union(&out)
}

/// The great model of the heavens: a geared foot, the sun, and five planets on bent arms.
fn orrery(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.8, 0.9);
    let level = |g: Gear, t: f64| g.solid(cfg, t).rotate(-90.0, 0.0, 0.0);
    let low = Gear { c: [0.0, 0.0], n: 8, a: 0.0 };
    let foot = [[0.0, -0.4], [4.4, -0.4], [4.4, 1.0], [3.6, 1.8], [2.0, 2.6], [1.6, 5.0], [1.6, 25.0], [0.0, 25.0]];
    let sun = F1 + 27.6;
    let mut out = vec![
        lathe(cfg, &foot, 0.0, 0.0, F1, 48),
        level(low, 1.4).translate(0.0, 0.0, F1 + 5.0),
        level(low, 1.4).scale(0.72, 0.72, 1.0).translate(0.0, 0.0, F1 + 8.2),
        ball(cfg, 0.0, 0.0, sun, 3.2, [1.0; 3], 48),
    ];
    // rays of the sun
    out.extend((0..8).map(|k| rod(v(2.6, 0.0, 0.0), v(4.4, 0.0, 0.0), r, 16).rotate(0.0, 0.0, 45.0 * k as f64).translate(0.0, 0.0, sun)));
    for (i, [d, z, a, q]) in PLANETS.into_iter().enumerate() {
        // collar on the shaft, arm, upright, planet
        let mut arm = vec![
            cyl(0.0, 0.0, -0.9, 2.3, 1.8, cfg.seg(32)),
            chain(&[v(0.0, 0.0, 0.0), v(d, 0.0, 0.0), v(d, 0.0, 2.2)], &[r + 0.1], 20),
            ball(cfg, d, 0.0, 2.2 + q, q, [1.0; 3], 32),
        ];
        if i == 3 {
            // the one with a ring
            let band = &cyl(0.0, 0.0, -0.5, q + 1.4, 1.0, cfg.seg(40)) - &cyl(0.0, 0.0, -2.0, q - 0.4, 4.0, cfg.seg(40));
            arm.push(band.rotate(18.0, 0.0, 0.0).translate(d, 0.0, 2.2 + q));
        }
        if i == 2 {
            // the one with a moon
            arm.push(rod(v(d, 0.0, 2.2 + q), v(d - 1.8, 2.0, 3.2 + q), r, 12));
            arm.push(ball(cfg, d - 1.8, 2.0, 3.2 + q, 1.1, [1.0; 3], 20));
        }
        // counterweight
        arm.push(rod(v(0.0, 0.0, 0.0), v(-3.6, 0.0, 0.0), r, 16));
        arm.push(ball(cfg, -3.8, 0.0, 0.0, 1.2, [1.0; 3], 20));
        out.push(union(&arm).rotate(0.0, 0.0, a).translate(0.0, 0.0, F1 + z));
    }
    union(&out)
}

/// Floor of the telescope with a low wall; it sits in the wall head of the house.
fn gallery(cfg: &Cfg) -> Manifold {
    let q = RI - 0.6;
    let wall = &(&cyl(0.0, 0.0, W1, RO, W2 - W1, cfg.seg(128)) - &cyl(0.0, 0.0, F2, q, 20.0, cfg.seg(128))) - &round_seat(cfg, q, W2);
    let g = cfg.pick(0.2, 0.28);
    let mut marks: Vec<Manifold> = (0..36)
        .map(|k| bx(q - if k % 3 == 0 { 3.4 } else { 2.0 }, q - 0.3, -g, g, F2 - 0.35, F2 + 1.0).rotate(0.0, 0.0, 10.0 * k as f64))
        .collect();
    marks.push(ring(cfg, 11.6, 11.6 - 2.0 * g, F2 - 0.35, F2 + 1.0));
    marks.push(ring(cfg, 7.4, 7.4 - 2.0 * g, F2 - 0.35, F2 + 1.0));
    let hatch = |d: f64| bx(-6.2 - d, -0.2 + d, 9.6 - d, 14.2 + d, F2 - 0.35, F2 + 1.0);
    marks.push(&hatch(0.0) - &hatch(-0.6));
    // round lights in the low wall are blind: its inside carries the seat
    let mut out = vec![diff(&wall, &marks), round_plug(cfg, RI, W1), hoop(cfg, RO, 0.7, W1 + 1.0, W1 + 3.4)];
    for k in 0..12 {
        let a = 30.0 * k as f64 + 15.0;
        // keep clear of the shaft that turns the dome
        if (a - TURN).abs() < 5.0 {
            continue;
        }
        let boss = union(&[star_face(cfg), cyl_y(0.0, W1 + 5.6, 1.5, -0.5, 1.0, cfg.seg(24))]);
        out.push(on_drum(&boss, RO, a));
    }
    out.push(telescope(cfg).translate(0.0, 1.6, F2));
    out.push(stool(cfg, 9.6, 8.6, F2, 5.0, 1.8));
    // desk with an open book
    out.push(bx(-11.4, -5.8, -7.4, -2.6, F2 + 5.0, F2 + 6.2));
    out.push(bx(-9.6, -7.6, -6.0, -4.0, F2 - 0.3, F2 + 5.2));
    out.push(hull(&[bx(-10.6, -8.7, -6.4, -3.6, F2 + 6.0, F2 + 7.0), bx(-8.6, -8.5, -6.4, -3.6, F2 + 6.0, F2 + 6.7)]));
    out.push(hull(&[bx(-8.5, -6.6, -6.4, -3.6, F2 + 6.0, F2 + 7.0), bx(-8.7, -8.6, -6.4, -3.6, F2 + 6.0, F2 + 6.7)]));
    union(&out)
}

/// Star with four points on the wall of the gallery, face-local.
fn star_face(cfg: &Cfg) -> Manifold {
    let q = cfg.pick(0.7, 0.8);
    let p: Vec<[f64; 2]> = (0..8).map(|k| (PI * k as f64 / 4.0, if k % 2 == 0 { 2.4 } else { q })).map(|(t, r)| [r * t.cos(), W1 + 5.6 + r * t.sin()]).collect();
    crate::kits::cog::upright(&p, -0.9, SINK)
}

/// Telescope looking up toward -Y at 45 degrees, on a turntable with a fork; a toothed quadrant and a pinion set its height.
fn telescope(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(40);
    let zc = 11.0;
    // along the tube: +Z of its own frame, tilted later
    let tube = union(&[
        lathe(cfg, &[[0.0, -8.0], [1.1, -8.0], [1.1, -5.6], [1.7, -5.0], [1.7, 1.0], [2.3, 1.6], [2.3, 9.6], [2.9, 10.2], [2.9, 11.8], [0.0, 11.8]], 0.0, 0.0, 0.0, 40),
        cyl(0.0, 0.0, -1.2, 2.3, 1.6, seg),
        lathe(cfg, &[[0.0, 4.6], [2.3, 4.6], [2.8, 5.1], [2.8, 6.1], [2.3, 6.6], [0.0, 6.6]], 0.0, 0.0, 0.0, 40),
        // finder on top
        rod(v(0.0, 3.2, -3.0), v(0.0, 3.2, 3.4), 0.95, 20),
        bx(-0.6, 0.6, 1.0, 3.2, -2.0, -0.8),
        bx(-0.6, 0.6, 1.0, 3.2, 1.6, 2.8),
    ]);
    let lens = &tube - &cyl(0.0, 0.0, 11.0, 2.0, 3.0, seg);
    // quadrant: half of a gear under the tube, in the plane of its tilt
    let disc = Gear { c: [0.0, 0.0], n: 14, a: 0.0 }.solid(cfg, 1.0).scale(0.8, 1.0, 0.8).rotate(0.0, 0.0, 90.0).translate(1.1, 0.0, 0.0);
    let tilted = union(&[lens.rotate(45.0, 0.0, 0.0), disc]).translate(0.0, 0.0, zc);
    let cheek = |x: f64| hull(&[bx(x - 0.7, x + 0.7, -3.4, 3.4, 1.4, 2.4), cyl_x(0.0, zc, 1.7, x - 0.7, x + 0.7, cfg.seg(24))]);
    let table = Gear { c: [0.0, 0.0], n: 16, a: 0.0 }.solid(cfg, 1.6).rotate(-90.0, 0.0, 0.0);
    union(&[
        cyl(0.0, 0.0, -0.4, 6.4, 1.2, cfg.seg(64)),
        table.translate(0.0, 0.0, 0.4),
        cyl(0.0, 0.0, 0.0, 5.6, 2.2, cfg.seg(64)),
        cheek(-3.6),
        cheek(3.6),
        cyl_x(0.0, zc, 1.0, -5.2, 5.2, cfg.seg(24)),
        // hand wheel on the axle
        torus(2.0, cfg.pick(0.5, 0.6), 12, cfg.seg(32)).rotate(0.0, 90.0, 0.0).translate(5.2, 0.0, zc),
        bx(4.7, 5.7, -2.0, 2.0, zc - 0.6, zc + 0.6),
        tilted,
    ])
}

/// The dome: a toothed ring on a seat, the shell with its slot from the ring to beyond the crown, shutters at the sides.
fn shell(cfg: &Cfg) -> Manifold {
    let q = RI - 0.6;
    let (r, h) = (RO - 0.6, 3.0);
    let z0 = W2 + h;
    // the outline of the ring gear without its spokes
    let gear = &teeth().solid(cfg, 1.8).rotate(-90.0, 0.0, 0.0) ^ &ring(cfg, 40.0, 10.0, 0.0, 1.8);
    let base = union(&[round_plug(cfg, q, W2), cyl(0.0, 0.0, W2, RO, h, cfg.seg(128)), gear.translate(0.0, 0.0, W2 + 0.7), hoop(cfg, RO - 0.5, 0.6, W2 + 1.8, z0)]);
    let hole = cyl(0.0, 0.0, W2 - 9.0, q - CLEAR - 1.8, 9.0 + h + 0.01, cfg.seg(128));
    let bowl = dome(cfg, r, 2.0, 12).translate(0.0, 0.0, z0);
    // slot toward the front, up to the crown
    let w = 3.6;
    let top = z0 + dome_height(r);
    let slot = bx(-w, w, -r - 5.0, -CROWN - 1.6, z0 + 1.6, top + 9.0);
    let skin = dome(cfg, r + 1.1, 2.6, 6).translate(0.0, 0.0, z0 - 0.4);
    let cheeks = &skin ^ &union(&[bx(-w - 1.5, -w + 0.01, -r - 5.0, -CROWN - 1.0, z0 + 0.6, top + 9.0), bx(w - 0.01, w + 1.5, -r - 5.0, -CROWN - 1.0, z0 + 0.6, top + 9.0)]);
    let shell = diff(&union(&[&base - &hole, bowl, cheeks]), &[slot]);
    // shutter, rolled up behind the crown on its rail
    let roll = cyl_x(5.6, top - 1.0, 1.7, -4.8, 4.8, cfg.seg(32));
    let vane = weathercock(cfg).rotate(0.0, 0.0, 30.0).translate(0.0, 0.0, top + 15.4);
    union(&[
        shell,
        roll,
        finial(cfg).translate(0.0, 0.0, top),
        cyl(0.0, 0.0, top + 9.0, cfg.pick(0.9, 1.0), 6.6, 24),
        vane,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The planets pass each other, the ladder and the wall, and the sun stays below the floor of the gallery.
    #[test]
    fn planets_have_room() {
        for (i, [d, z, a, q]) in PLANETS.into_iter().enumerate() {
            assert!(d + q < RI - 1.0, "planet {i} touches the wall");
            let at = |d: f64, z: f64, a: f64, q: f64| v(d * a.to_radians().cos(), d * a.to_radians().sin(), z + 2.2 + q);
            for [e, y, b, p] in &PLANETS[i + 1..] {
                assert!((at(d, z, a, q) - at(*e, *y, *b, *p)).len() > q + p + 0.6, "planet {i} touches another");
            }
        }
        assert!(F1 + 27.6 + 3.2 < W1 - SEAT - 1.0);
    }

    /// The pinion stands clear of the gallery and of the dome when that is lifted.
    #[test]
    fn pinion_clears_the_gallery() {
        let axis = RING as f64 / 2.0 + 4.0 + 0.6;
        assert!(axis - 1.2 > RO + 0.7 + 0.6, "the shaft touches the hoop");
        assert!(RING as f64 / 2.0 - 1.0 < RO, "the teeth hang free");
        let (x, y) = (axis * TURN.to_radians().sin(), C[1] - axis * TURN.to_radians().cos());
        assert!(x + 4.8 < 25.4 && y - 4.8 > -25.4, "the pinion leaves the plate: {x:.1}, {y:.1}");
    }
}
