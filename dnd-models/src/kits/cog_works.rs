//! Works, shops and railway of the Clockwork Artificer Town (#1603), on the parts of `kits::cog`: clockwork soldiers in four stages,
//! the tram car and its gauge, lattice girders, crane claw, great keys, coiled pipes, heaps, crates, shelves of flasks, shutters,
//! warning signs. (Rust only)
use crate::geom::{v, V3};
use crate::kits::capital::shelf;
use crate::kits::cog::{gauge, plate, rivet, upright, wind_key, Gear, SINK};
use crate::kits::cog_house::{outline, Head};
use crate::kits::infernal::bottle;
use crate::kits::underdark::{ball, frustum, inset, lathe};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, cylinder, diff, hull, rod, torus, union};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Distance between the middles of the two rails of a track, as in the street before the Great Clock Hall.
pub const GAUGE: f64 = 5.6;
/// From the edge of a plate to the middle of the track that runs along it, as before the Great Clock Hall.
pub const TRACK: f64 = 7.5;
/// Width and height of a rail above the ground it lies on.
pub const RAIL: [f64; 2] = [1.2, 0.6];
/// Half the length, half the width over the eaves, half the wheelbase of the tram car.
pub const CAR: [f64; 3] = [21.0, 7.2, 8.0];

/// Bar 2w wide from a to b (x, z) between y0 and y1.
pub fn strut(a: [f64; 2], b: [f64; 2], w: f64, y0: f64, y1: f64) -> Manifold {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dz);
    let n = [-dz / l * w, dx / l * w];
    upright(&[[a[0] - n[0], a[1] - n[1]], [b[0] - n[0], b[1] - n[1]], [b[0] + n[0], b[1] + n[1]], [a[0] + n[0], a[1] + n[1]]], y0, y1)
}

/// Riveted lattice girder that stands on z0: two chords, uprights and crossed bars at about 45 degrees, between y0 and y1.
pub fn lattice(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, y0: f64, y1: f64) -> Manifold {
    let (w, c) = (cfg.pick(0.5, 0.6), 0.75);
    let n = ((x1 - x0) / (z1 - z0)).round().max(1.0) as usize;
    let xs: Vec<f64> = (0..=n).map(|k| x0 + c + (x1 - x0 - 2.0 * c) * k as f64 / n as f64).collect();
    let (a, b) = (z0 + c, z1 - c);
    let mut out = vec![bx(x0, x1, y0, y1, z0, z0 + 2.0 * c), bx(x0, x1, y0, y1, z1 - 2.0 * c, z1)];
    out.extend(xs.iter().map(|x| bx(x - c, x + c, y0, y1, z0, z1)));
    for p in xs.windows(2) {
        out.extend([strut([p[0], a], [p[1], b], w, y0 + 0.2, y1 - 0.2), strut([p[0], b], [p[1], a], w, y0 + 0.2, y1 - 0.2)]);
    }
    let r = cfg.pick(0.42, 0.55);
    out.extend(xs.iter().flat_map(|x| [a, b].map(|z| rivet(cfg, *x, y0, z, r))));
    union(&out)
}

/// Legs of a clockwork soldier on the origin, up to the hip at 10.8; the soldier looks toward -Y and is 27.4 tall.
pub fn legs(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.95, 1.05);
    let mut out = vec![bx(-2.9, 2.9, -1.7, 1.7, 8.6, 10.8)];
    for s in [-1.0, 1.0] {
        let x = 1.7 * s;
        out.extend([
            hull(&[bx(x - 1.25, x + 1.25, -2.8, 1.3, -0.3, 0.6), bx(x - 0.9, x + 0.9, -1.5, 1.0, 0.6, 1.7)]),
            chain(&[v(x, 0.0, 0.9), v(1.85 * s, -0.4, 4.9), v(1.5 * s, 0.0, 9.2)], &[r], 20),
            ball(cfg, 1.85 * s, -0.5, 4.9, 1.4, [1.0; 3], 20),
            rivet(cfg, 1.7 * s, -1.7, 9.7, 0.55),
        ]);
    }
    union(&out)
}

/// Trunk of the soldier above those legs. `open`: without its breastplate, the works show; `arms`: hanging arms; `head`: with a tall
/// cap. The shoulders are at (+-4.0, 0, 17.0).
pub fn trunk(cfg: &Cfg, open: bool, arms: bool, head: bool) -> Manifold {
    let shell = lathe(cfg, &[[0.0, 10.4], [2.6, 10.4], [3.6, 12.4], [4.1, 16.6], [3.1, 18.7], [0.0, 18.7]], 0.0, 0.0, 0.0, 40).scale(1.0, 0.85, 1.0);
    let mut out = if open {
        let works = Gear { c: [0.0, 0.0], n: 8, a: 10.0 }.solid(cfg, 1.4).scale(0.5, 0.8, 0.5).translate(0.0, 0.4, 14.8);
        vec![&shell - &bx(-2.4, 2.4, -9.0, 0.4, 12.2, 17.3), works]
    } else {
        let badge = Gear { c: [0.0, 0.0], n: 8, a: 22.5 }.solid(cfg, 1.0).scale(0.42, 0.6, 0.42).translate(0.0, -3.0, 15.4);
        vec![shell, badge, rivet(cfg, 0.0, -2.75, 11.8, 0.5)]
    };
    out.push(cyl(0.0, 0.0, 18.2, 1.3, 1.4, cfg.seg(24)));
    if arms {
        let r = cfg.pick(0.9, 1.0);
        for s in [-1.0, 1.0] {
            out.push(ball(cfg, 4.1 * s, 0.0, 17.0, 1.6, [1.0; 3], 24));
            out.push(chain(&[v(4.4 * s, 0.0, 16.8), v(5.4 * s, 0.1, 13.2), v(5.1 * s, -1.4, 10.0)], &[r], 20));
            out.push(ball(cfg, 5.4 * s, 0.1, 13.2, 1.2, [1.0; 3], 20));
            out.push(ball(cfg, 5.1 * s, -1.5, 9.6, 1.25, [1.0; 3], 20));
        }
    }
    if head {
        let face = [[0.0, 19.2], [1.7, 19.2], [2.2, 20.2], [2.2, 23.0], [1.6, 24.0], [0.0, 24.0]];
        let cap = [[0.0, 22.7], [2.3, 22.7], [2.75, 23.3], [2.4, 23.9], [2.5, 27.2], [2.1, 27.4], [0.0, 27.4]];
        out.extend([lathe(cfg, &face, 0.0, 0.0, 0.0, 32), lathe(cfg, &cap, 0.0, 0.0, 0.0, 32)]);
        out.extend([-0.8, 0.8].map(|x| ball(cfg, x, -2.0, 21.8, 0.6, [1.0, 0.8, 1.0], 16)));
        out.push(bx(-1.0, 1.0, -2.3, -1.0, 20.1, 20.1 + cfg.pick(0.65, 0.9)));
        out.push(rivet(cfg, 0.0, -2.4, 25.6, 0.8));
    }
    union(&out)
}

/// Clockwork soldier at a stage of his assembly: 0 the legs, 1 with the open trunk, 2 closed and with arms, 3 complete with head and
/// key.
pub fn soldier(cfg: &Cfg, stage: usize) -> Manifold {
    let mut out = vec![legs(cfg)];
    if stage > 0 {
        out.push(trunk(cfg, stage == 1, stage > 1, stage > 2));
    }
    if stage > 2 {
        out.push(wind_key(cfg, v(0.0, 3.0, 14.6)));
    }
    union(&out)
}

/// Great key in the plane XZ, 2t thick: the stem runs from the origin along +X to the bow, two rings of radius r, `l` away. `bit`:
/// with the bit of a door key near the origin.
pub fn great_key(cfg: &Cfg, l: f64, r: f64, t: f64, bit: bool) -> Manifold {
    let seg = cfg.seg(48);
    let rings: Vec<Manifold> = [-1.0, 1.0].map(|s| &cyl_y(l, 0.95 * r * s, r, -t, t, seg) - &cyl_y(l, 1.05 * r * s, 0.45 * r, -9.0, 9.0, seg)).to_vec();
    let q = (0.3 * r).max(cfg.pick(0.7, 0.8));
    let mut out = vec![bx(0.0, l, -t, t, -q, q), cyl_y(l - 1.3 * r, 0.0, 1.7 * q, -t - 0.3, t, 32), rivet(cfg, l, -t, 0.0, 0.5 * q + 0.25)];
    out.extend(rings);
    if bit {
        let b = &bx(0.5, 0.5 + 1.5 * r, -t, t, -1.6 * r, 0.0) - &bx(0.5 + 0.55 * r, 0.5 + 0.95 * r, -9.0, 9.0, -9.0, -0.9 * r);
        out.push(b);
    }
    union(&out)
}

/// Coil of pipe round the origin, its turns `pitch` apart from z0 up. Wind it round a core of radius `r` or more: then no turn hangs
/// free, and what is left of the overhang is less than the radius q of the pipe.
pub fn coil(cfg: &Cfg, r: f64, q: f64, z0: f64, pitch: f64, turns: f64) -> Manifold {
    let n = cfg.pick(20.0, 20.0);
    let p: Vec<V3> = (0..=(turns * n) as usize)
        .map(|k| k as f64 / n)
        .map(|t| v(r * (2.0 * PI * t).cos(), r * (2.0 * PI * t).sin(), z0 + pitch * t))
        .collect();
    chain(&p, &[q], cfg.seg(16))
}

/// Claw of a crane below the origin, closed to about 8 across; its hub has an eye above z = 0.
pub fn claw(cfg: &Cfg) -> Manifold {
    let (r, tip) = (cfg.pick(0.85, 0.95), cfg.pick(0.5, 0.65));
    let mut out = vec![
        lathe(cfg, &[[0.0, -2.0], [1.4, -2.0], [2.1, -1.2], [2.1, 0.2], [1.2, 1.1], [0.0, 1.1]], 0.0, 0.0, 0.0, 32),
        &cyl_y(0.0, 1.9, 1.5, -0.7, 0.7, 24) - &cyl_y(0.0, 2.1, 0.6, -3.0, 3.0, 16),
    ];
    for k in 0..3 {
        let finger = [
            chain(&[v(0.0, -1.2, -0.6), v(0.0, -4.0, -2.4), v(0.0, -4.2, -5.2), v(0.0, -1.7, -7.6)], &[r, r, r, tip], 16),
            ball(cfg, 0.0, -4.0, -2.4, 1.25, [1.0; 3], 16),
        ];
        out.push(union(&finger).rotate(0.0, 0.0, 120.0 * k as f64));
    }
    union(&out)
}

/// Heap of lumps of the size s on z, h high, on an oval with the half axes a.
pub fn heap(cfg: &Cfg, [x, y]: [f64; 2], a: [f64; 2], z: f64, h: f64, s: f64, rng: &mut Rng) -> Manifold {
    let core = cylinder(0.85 * h + 0.4, 0.92, 0.15, cfg.seg(24)).scale(a[0], a[1], 1.0).translate(0.0, 0.0, -0.4);
    let mut out = vec![core];
    let n = (2.2 * a[0] * a[1] / (s * s)).ceil() as usize;
    for k in 0..n {
        let q = ((k as f64 + 0.5) / n as f64).sqrt();
        let t = 2.399963 * k as f64 + rng.uniform(-0.2, 0.2);
        let lump = Manifold::cube(s * rng.uniform(0.9, 1.2), s * rng.uniform(0.75, 1.0), s * rng.uniform(0.7, 0.9), true);
        let turns = [rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0)];
        let up = 0.85 * h * (1.0 - q) + 0.1 * s;
        out.push(lump.rotate(turns[0], turns[1], turns[2]).translate(0.9 * q * a[0] * t.cos(), 0.9 * q * a[1] * t.sin(), up));
    }
    &union(&out).translate(x, y, z) ^ &bx(x - 60.0, x + 60.0, y - 60.0, y + 60.0, z - 0.4, z + 60.0)
}

/// Crate of boards, w long, d deep, h high, on (x, y, z), turned by `ang`.
pub fn crate_box(cfg: &Cfg, [x, y, z]: [f64; 3], [w, d, h]: [f64; 3], ang: f64) -> Manifold {
    let (e, g) = (0.9, cfg.pick(0.17, 0.25));
    let mut cuts = Vec::new();
    for s in [-1.0, 1.0] {
        let (a, b) = ((s * w / 2.0 - 0.35 * s).min(s * w), (s * w / 2.0 - 0.35 * s).max(s * w));
        cuts.push(bx(a, b, -d / 2.0 + e, d / 2.0 - e, e, h - e));
        let (a, b) = ((s * d / 2.0 - 0.35 * s).min(s * d), (s * d / 2.0 - 0.35 * s).max(s * d));
        cuts.push(bx(-w / 2.0 + e, w / 2.0 - e, a, b, e, h - e));
    }
    let n = (w / 2.4).round().max(2.0);
    cuts.extend((1..n as usize).map(|k| -w / 2.0 + w * k as f64 / n).map(|x| bx(x - g, x + g, -d, d, h - 0.35, h + 1.0)));
    diff(&bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, -0.4, h), &cuts).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Shelf l long on a wall, face-local to the inner side as in `kits::infernal::inner`, with a row of bottles; `first` picks the
/// shapes.
pub fn flask_shelf(cfg: &Cfg, x: f64, l: f64, z: f64, first: usize) -> Manifold {
    let n = (l / 3.1).floor() as usize;
    let mut out = vec![shelf(x - l / 2.0, x + l / 2.0, 0.0, z, 3.4, 1.0)];
    out.extend((0..n).map(|k| {
        let u = x - l / 2.0 + l * (k as f64 + 0.5) / n as f64;
        let i = first + k;
        bottle(cfg, u, -1.8, z + 1.0, 1.15 + 0.1 * (i % 2) as f64, 3.6 + 0.7 * (i % 3) as f64, ((i * 2 + i / 3) % 3) as f64)
    }));
    union(&out)
}

/// Pair of iron blast shutters beside the opening [middle, sill, width, height] of a wall, folded back against it.
pub fn shutters(cfg: &Cfg, [x, z0, w, h]: [f64; 4]) -> Manifold {
    let q = 0.5 * w - 0.2;
    let leaf = |s: f64| {
        let a = x + s * (w / 2.0 + 1.5);
        let b = a + s * q;
        let (l, r) = (a.min(b), a.max(b));
        let mut m = vec![plate(cfg, l, r, z0 - 0.6, z0 + h + 0.6)];
        m.extend([0.2, 0.8].map(|t| bx(l - if s > 0.0 { 1.0 } else { 0.0 }, r + if s < 0.0 { 1.0 } else { 0.0 }, -1.2, SINK, z0 + t * h - 0.7, z0 + t * h + 0.7)));
        union(&m)
    };
    &leaf(-1.0) + &leaf(1.0)
}

/// Warning sign on a wall, face-local: a triangle 2s wide on z with a raised rim and an invented mark: 0 a broken bolt between two
/// dots, 1 a drop with three rays, 2 a spiral over a bar.
pub fn warning(cfg: &Cfg, x: f64, z: f64, s: f64, mark: usize) -> Manifold {
    let tri = |g: f64, y0: f64, y1: f64| {
        let (a, h) = (s - 1.73 * g, 1.73 * s - 3.0 * g);
        upright(&[[x - a, z + g], [x + a, z + g], [x + 0.12 * a, z + g + 0.9 * h], [x - 0.12 * a, z + g + 0.9 * h]], y0, y1)
    };
    let w = cfg.pick(0.34, 0.5);
    let line = |p: &[[f64; 2]]| {
        let d: Vec<Manifold> = p.iter().map(|q| cyl_y(x + q[0] * s, z + q[1] * s, w, -1.1, 0.0, 12)).collect();
        union(&d.windows(2).map(|e| hull(e)).collect::<Vec<_>>())
    };
    let dot = |a: f64, b: f64| cyl_y(x + a * s, z + b * s, 1.4 * w, -1.1, 0.0, 16);
    let marks = match mark {
        0 => vec![line(&[[0.1, 1.15], [-0.18, 0.72], [0.14, 0.66], [-0.1, 0.25]]), dot(-0.42, 0.36), dot(0.42, 0.36)],
        1 => vec![dot(0.0, 0.42), line(&[[0.0, 0.42], [0.0, 0.75]]), line(&[[0.0, 1.0], [0.0, 1.2]]), line(&[[-0.32, 0.72], [-0.44, 0.44]]), line(&[[0.32, 0.72], [0.44, 0.44]])],
        _ => {
            let p: Vec<[f64; 2]> = (0..=10).map(|k| (0.55 * k as f64, 0.06 + 0.022 * k as f64)).map(|(t, r)| [r * t.cos(), 0.7 + r * t.sin()]).collect();
            vec![line(&p), line(&[[-0.45, 0.27], [0.45, 0.27]])]
        }
    };
    union(&[vec![&tri(0.0, -1.1, SINK) - &tri(cfg.pick(0.5, 0.65), -3.0, -0.5)], marks].concat())
}

/// Wheel set of the tram: two wheels on their axle on the rails, whose tops are at z = 0, the axle at x. The flanges run 0.3 beside
/// the rails and end 0.1 above the ground.
fn wheels(cfg: &Cfg, x: f64) -> Manifold {
    let (r, f) = (3.0, 3.5);
    let edge = (GAUGE - RAIL[0]) / 2.0 - 0.3;
    let seg = cfg.seg(48);
    let side = |s: f64| {
        let span = |a: f64, b: f64, r: f64| cyl_y(x, 3.0, r, (s * a).min(s * b), (s * a).max(s * b), seg);
        let outer = GAUGE / 2.0 + RAIL[0] / 2.0 + 0.2;
        union(&[span(edge - 1.0, outer, r), cyl_y(x, r, f, (s * (edge - 1.0)).min(s * edge), (s * (edge - 1.0)).max(s * edge), seg)])
    };
    union(&[side(1.0), side(-1.0), cyl_y(x, r, 1.2, -5.2, 5.2, cfg.seg(24))])
}

/// The spring-driven tram car along X on its rails, whose tops are at z = 0: an open platform at each end, benches inside behind four
/// windows on a side, on the roof the mainspring in its drum, the key behind it. About 37 high.
pub fn tram(cfg: &Cfg) -> Manifold {
    let [e, w, b] = CAR;
    let (z0, z1, wall) = (6.0, 26.4, 6.4);
    let saloon = 13.0;
    let rr = cfg.pick(0.42, 0.55);
    let mut out = vec![wheels(cfg, -b), wheels(cfg, b)];
    // sole plate, axle boxes, side frames
    out.push(bx(-e, e, -wall, wall, z0, z0 + 1.6));
    out.push(bx(-b, b, -0.9, 0.9, 2.0, z0 + 0.5));
    for s in [-1.0, 1.0] {
        let (a, c) = ((s * 4.0f64).min(s * 5.2), (s * 4.0f64).max(s * 5.2));
        out.push(hull(&[bx(-b - 3.0, b + 3.0, a, c, 4.4, z0 + 0.1), bx(-b - 1.2, b + 1.2, a, c, 2.4, 2.5)]));
        out.extend([-b, b].map(|x| rivet(cfg, x, s * 5.2, 3.6, 0.9)));
        out.extend([-3.0, 0.0, 3.0].map(|x| rivet(cfg, x, s * 5.2, 4.2, rr)));
    }
    // body: walls with windows, and doorways to the platforms; the hollow closes at 45 degrees below the roof
    let q = wall - 1.4;
    let hollow = union(&[bx(-saloon + 1.4, saloon - 1.4, -q, q, z0 + 1.6, z1 - 1.4), frustum(&[-saloon + 1.4, saloon - 1.4, -q, q], z1 - 1.41, &[-saloon + 1.4, saloon - 1.4, -0.3, 0.3], z1 - 1.7 + q)]);
    let mut cuts = vec![hollow];
    let mut body = vec![bx(-saloon, saloon, -wall, wall, z0 + 1.0, z1 + 0.5)];
    for k in 0..4 {
        let x = -9.0 + 6.0 * k as f64;
        cuts.push(outline(cfg, [x, z0 + 9.0, 4.2, 9.6], Head::Round, 0.0, -9.0, 9.0));
        for s in [-1.0, 1.0] {
            let y = s * wall;
            body.push(&outline(cfg, [x, z0 + 9.0, 4.2, 9.6], Head::Round, 0.7, (y - 0.4).min(y + 0.4), (y - 0.4).max(y + 0.4)) ^ &bx(-40.0, 40.0, -9.0, 9.0, 0.0, 60.0));
            // panels below the windows
            body.push(bx(x - 2.1, x + 2.1, (y - 0.4).min(y + 0.4), (y - 0.4).max(y + 0.4), z0 + 2.8, z0 + 7.0));
            body.push(rivet(cfg, x, y + 0.4 * s, z0 + 4.9, 0.7));
        }
    }
    cuts.push(bx(-20.0, 20.0, -2.6, 2.6, z0 + 1.6, z0 + 16.0));
    cuts.push(hull(&[bx(-20.0, 20.0, -2.6, 2.6, z0 + 15.9, z0 + 16.0), bx(-20.0, 20.0, -0.2, 0.2, z0 + 18.3, z0 + 18.4)]));
    out.push(diff(&union(&body), &cuts));
    // benches along the walls
    for s in [-1.0, 1.0] {
        out.push(bx(-saloon + 1.0, saloon - 1.0, (s * 2.7f64).min(s * (q + 0.4)), (s * 2.7f64).max(s * (q + 0.4)), z0 + 1.0, z0 + 6.0));
    }
    // roof: a barrel over the whole length, its eaves at 45 degrees; a clerestory
    let arch: Vec<[f64; 2]> = (0..=16).map(|k| PI * k as f64 / 16.0).map(|t| [w * t.cos(), z1 + w - wall + 4.6 * t.sin()]).collect();
    let shape = [vec![[-wall, z1], [wall, z1]], arch].concat();
    let along = |p: &[[f64; 2]], x0: f64, x1: f64| upright(p, x0, x1).rotate(0.0, 0.0, 90.0);
    let roof = along(&shape, -e, e);
    out.push(diff(&roof, &[frustum(&[-saloon + 1.4, saloon - 1.4, -q, q], z1 - 1.41, &[-saloon + 1.4, saloon - 1.4, -0.3, 0.3], z1 - 1.7 + q)]));
    let zt = z1 + w - wall + 4.6;
    out.push(bx(-e + 3.0, e - 3.0, -2.6, 2.6, zt - 2.0, zt + 1.2));
    out.push(bx(-e + 2.6, e - 2.6, -3.0, 3.0, zt + 1.1, zt + 2.0));
    out.extend(arange(-e + 5.0, e - 4.0, 3.2).into_iter().flat_map(|x| [-2.6, 2.6].map(|y| rivet(cfg, x, y, zt + 0.2, rr))));
    // mainspring in its drum, the key behind it
    out.push(cyl_x(0.0, zt + 3.2, 2.6, -5.0, 5.0, cfg.seg(40)));
    out.extend([-3.6, 0.0, 3.6].map(|x| torus(2.6, cfg.pick(0.35, 0.5), 12, cfg.seg(40)).rotate(0.0, 90.0, 0.0).translate(x, 0.0, zt + 3.2)));
    out.push(great_key(cfg, 6.6, 1.9, cfg.pick(0.6, 0.7), false).translate(4.6, 0.0, zt + 3.4));
    // platforms at the ends: dash with a lamp, posts, a brake wheel
    for s in [-1.0, 1.0] {
        let at = |m: Manifold| if s > 0.0 { m } else { m.rotate(0.0, 0.0, 180.0) };
        let dash = &hull(&[bx(e - 1.2, e, -4.6, 4.6, z0, z0 + 10.0), bx(e - 3.4, e - 2.2, -wall, wall, z0, z0 + 10.0)]) - &hull(&[
            bx(e - 2.6, e - 1.3, -4.0, 4.0, z0 + 1.6, 60.0),
            bx(e - 9.0, e - 3.5, -wall + 1.2, wall - 1.2, z0 + 1.6, 60.0),
        ]);
        let mut p = vec![dash];
        for y in [-wall + 1.0, wall - 1.0] {
            p.push(bx(e - 3.6, e - 1.9, y - 0.85, y + 0.85, z0 + 0.5, z1 + 0.5));
            // corbel of the roof over the post
            p.push(hull(&[bx(e - 3.6, e - 1.9, y - 0.85, y + 0.85, z1 - 2.6, z1 - 2.5), bx(e - 6.0, e, y - 0.85, y + 0.85, z1, z1 + 0.3)]));
        }
        p.push(lathe(cfg, &[[0.0, 0.0], [1.7, 0.0], [2.1, 0.5], [2.1, 1.4], [1.5, 1.4], [1.0, 0.9], [0.0, 0.9]], 0.0, 0.0, 0.0, 32).rotate(0.0, 90.0, 0.0).translate(e - 0.4, 0.0, z0 + 6.4));
        p.push(ball(cfg, e + 0.5, 0.0, z0 + 6.4, 0.9, [1.0; 3], 16));
        p.push(cyl(e - 6.2, -4.0, z0 + 1.0, cfg.pick(0.7, 0.8), 9.6, 16));
        p.push(torus(1.7, cfg.pick(0.5, 0.6), 12, cfg.seg(28)).translate(e - 6.2, -4.0, z0 + 10.4));
        p.push(bx(e - 7.9, e - 4.5, -4.5, -3.5, z0 + 9.9, z0 + 10.9));
        out.push(at(union(&p)));
    }
    // gauge of the spring beside the doorway
    out.push(gauge(cfg, 0.0, 0.0, 0.0, 1.8, 40.0).rotate(0.0, 0.0, 90.0).translate(saloon, 4.6, z0 + 13.0));
    union(&out)
}

/// Round-topped safe on the origin, its door toward -Y: a wheel, a dial, three hinges and rivets.
pub fn safe(cfg: &Cfg, w: f64, d: f64, h: f64) -> Manifold {
    let r = [-w / 2.0, w / 2.0, -d / 2.0, d / 2.0];
    let y = -d / 2.0;
    let wheel = torus(1.7, cfg.pick(0.45, 0.55), 12, cfg.seg(28)).rotate(90.0, 0.0, 0.0);
    let mut out = vec![
        bx(r[0], r[1], r[2], r[3], -0.4, h),
        frustum(&r, h - 0.01, &inset(r, 1.0), h + 1.0),
        bx(r[0] + 1.0, r[1] - 1.0, y - 0.7, y + 1.0, 1.2, h - 1.2),
        wheel.translate(0.6, y - 1.5, 0.45 * h),
        cyl_y(0.6, 0.45 * h, 0.8, y - 2.0, y, 20),
        bx(-1.1, 2.3, y - 1.9, y - 1.1, 0.45 * h - 0.4, 0.45 * h + 0.4),
        cyl_y(0.6, 0.76 * h, 1.2, y - 1.3, y, cfg.seg(24)),
    ];
    out.extend([0.22, 0.5, 0.78].map(|t| cyl(r[0] + 1.0, y - 0.5, t * h - 0.8, 0.8, 1.6, 16)));
    out.extend([0.12, 0.88].iter().flat_map(|t| [r[0] + 2.4, r[1] - 1.9].map(|x| rivet(cfg, x, y - 0.7, t * h + 0.4, cfg.pick(0.42, 0.55)))));
    union(&out)
}

/// Shovel that leans from its blade at p to its grip at q.
pub fn shovel(cfg: &Cfg, p: V3, q: V3) -> Manifold {
    let d = (q - p).unit();
    let r = cfg.pick(0.65, 0.8);
    let side = d.cross(v(0.0, 0.0, 1.0)).unit();
    let bar = |a: V3, w: f64, r: f64| rod(a - side * w, a + side * w, r, 12);
    union(&[rod(p + d * 2.0, q, r, 16), bar(q, 1.4, r), hull(&[bar(p, 1.0, 0.5), bar(p + d * 1.0, 1.7, 0.5), bar(p + d * 3.6, 1.7, 0.6)])])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        let mut wrong = Vec::new();
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1610);
            let wall = |m: Manifold| &m + &bx(-12.0, 12.0, 0.0, 2.4, 0.0, 24.0);
            let [e, w, _] = CAR;
            let parts = [
                ("lattice", lattice(cfg, -20.0, 20.0, 0.0, 8.0, -1.0, 1.0), [-20.0, -1.6, 0.0], [20.0, 1.0, 8.0]),
                ("soldier 0", soldier(cfg, 0), [-3.4, -2.9, -0.3], [3.4, 1.8, 10.9]),
                ("soldier 1", soldier(cfg, 1), [-4.2, -3.6, -0.3], [4.2, 3.6, 19.7]),
                ("soldier 2", soldier(cfg, 2), [-6.7, -4.4, -0.3], [6.7, 3.6, 19.7]),
                ("soldier 3", soldier(cfg, 3), [-6.7, -4.4, -0.3], [6.7, 5.4, 27.5]),
                ("key", great_key(cfg, 12.0, 3.0, 0.8, true), [0.0, -1.6, -6.0], [15.1, 0.9, 6.0]),
                ("coil", &coil(cfg, 4.2, 1.0, 2.0, 3.0, 4.0) + &cyl(0.0, 0.0, 0.0, 4.2, 16.0, 40), [-5.3, -5.3, 0.0], [5.3, 5.3, 16.0]),
                ("claw", claw(cfg), [-5.4, -5.6, -8.4], [5.4, 5.6, 3.5]),
                ("heap", heap(cfg, [0.0, 0.0], [7.0, 5.0], 0.0, 5.0, 1.8, rng), [-8.0, -6.2, -0.4], [8.0, 6.2, 6.6]),
                ("crate", crate_box(cfg, [0.0; 3], [7.0, 6.0, 5.0], 0.0), [-3.6, -3.1, -0.4], [3.6, 3.1, 5.0]),
                ("flasks", wall(flask_shelf(cfg, 0.0, 18.0, 10.0, 1)), [-12.0, -3.8, 0.0], [12.0, 2.4, 24.0]),
                ("shutters", wall(shutters(cfg, [0.0, 7.0, 7.0, 11.0])), [-12.0, -1.3, 0.0], [12.0, 2.4, 24.0]),
                ("bolt sign", warning(cfg, 0.0, 0.0, 4.0, 0), [-4.0, -1.2, 0.0], [4.0, 0.5, 7.0]),
                ("drop sign", warning(cfg, 0.0, 0.0, 4.0, 1), [-4.0, -1.2, 0.0], [4.0, 0.5, 7.0]),
                ("spiral sign", warning(cfg, 0.0, 0.0, 4.0, 2), [-4.0, -1.2, 0.0], [4.0, 0.5, 7.0]),
                ("tram", tram(cfg), [-e - 1.7, -w - 0.2, -0.55], [e + 1.7, w + 0.2, 40.0]),
                ("safe", safe(cfg, 9.0, 7.0, 12.0), [-4.6, -5.8, -0.4], [4.6, 3.6, 13.1]),
                ("shovel", shovel(cfg, v(0.0, 0.0, 0.0), v(4.0, 0.0, 14.0)), [-1.0, -2.6, -0.8], [5.0, 2.6, 15.0]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                if bodies != 1 || !(0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02) {
                    wrong.push(format!("{name}, fdm {fdm}: {bodies} bodies, {b:.2?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The wheels stand on the rails of a street of the town: they touch them from above and nowhere else, and they stay on the
    /// rails of the curve of the raised track (radius 63.5).
    #[test]
    fn tram_runs_on_the_rails() {
        let cfg = &Cfg { draft: true, ..Cfg::default() };
        let rails = [-GAUGE / 2.0, GAUGE / 2.0];
        let street = crate::kits::cog::street(cfg, 3.0, 1.0, &rails, &[], &mut Rng::new(1));
        let car = tram(cfg).translate(0.0, 0.0, crate::kits::cog::GROUND + RAIL[1]);
        assert!((&car ^ &street).volume() < 1e-6, "the car cuts into the street");
        assert!((&car.translate(0.0, 0.0, -0.05) ^ &street).volume() > 1e-3, "the car hangs in the air");
        // a flange reaches 0.5 below the rail over this half length; on the curve it stands across the rail by this angle
        let half = (3.5_f64 * 3.5 - 9.0).sqrt();
        let slip = half * CAR[2] / 63.5 + half * half / (2.0 * 63.5);
        assert!(slip < 0.3, "the flanges climb the rails of the curve: {slip:.2}");
    }
}
