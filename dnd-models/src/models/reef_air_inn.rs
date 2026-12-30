//! Air Bell Inn (#1569), 3x2. Pieces: inn, dome.
//!
//! Under the dome of framed panes the air stays: a dry common room with a bar, tables and the pool by which guests come up. A bell
//! from a ship catches the bubbles of a vent beside the house and leads them to the room through a pipe. The dome lifts off.
use crate::geom::{interp, linspace, smoothstep, v, UP, V3};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::ruin::sector;
use crate::kits::ruin_props::{barrel, wooden_crate};
use crate::kits::swamp::bottle;
use crate::kits::underdark::{ball, filled, lathe, polar, stool, table};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, jar, rod, sphere, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HX: f64 = 37.9;
const HY: f64 = 25.2;
/// Axis of the common room, its floor, the top of its wall and the radius of the bore for the dome.
const C: [f64; 2] = [-13.6, 0.8];
const FZ: f64 = 5.0;
const ZT: f64 = 40.0;
const BORE: f64 = 19.4;
const DOOR: [f64; 2] = [12.0, 30.5];
/// Dome: radius at its foot, height at which its boss closes it, radius of the boss.
const DOME: [f64; 3] = [22.0, 18.0, 5.6];
/// Pool: place from the axis, and radius.
const POOL: [f64; 3] = [-8.2, -3.4, 6.0];
/// Bell over the vent: axis, and height of its mouth.
const BELL: [f64; 3] = [22.4, 9.6, 25.0];

fn body() -> Round {
    Round { x: C[0], y: C[1], prof: vec![[1.0, 23.0], [8.0, 23.6], [20.0, 23.4], [32.0, 22.6], [ZT, 22.3]] }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1569);
    let inn = inn(cfg, &mut rng);
    filled(vec![("inn", inn), ("dome", dome(cfg, &mut rng))])
}

fn inn(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let body = body();
    let on = |a: f64, z: f64| body.on(a, z);
    let du = (1.0 / 23.0f64).to_degrees();
    let [frame, door] = door(cfg, &body, DOOR[0], DOOR[1], FZ);
    let mut grown = vec![brain_column(cfg, &body, 1.0, ZT, 0.45, 1569), frame];
    let mut cuts = vec![door];
    for [a, z, r] in [[-52.0, 24.0, 4.0], [-100.0, 24.0, 4.0], [-146.0, 24.0, 4.0], [178.0, 24.0, 4.0], [50.0, 24.0, 3.8]] {
        let [ring, hole] = porthole(cfg, &body, a, z, r);
        grown.push(ring);
        cuts.push(hole);
    }
    for (a, z) in [(-27.0, 37.0), (28.0, 36.0), (-76.0, 37.5), (-123.0, 36.0), (-162.0, 37.0), (142.0, 36.5), (76.0, 30.0)] {
        grown.push(climbing(cfg, &on, a, [1.6, z], du, cfg.pick(1.2, 1.35), rng));
    }
    for (a, z, n) in [(-40.0, 8.0, 7), (-96.0, 10.0, 7), (-150.0, 9.0, 6), (156.0, 10.0, 7), (38.0, 12.0, 6), (-60.0, 36.0, 5)] {
        grown.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    for (a, z, r) in [(-66.0, 13.0, 2.6), (128.0, 28.0, 2.8), (-110.0, 35.0, 2.3), (60.0, 34.0, 2.5)] {
        let (p, n) = on(a, z);
        grown.push(starfish(cfg, p, n, r, 0.4 * a));
    }
    let grown = &union(&grown) ^ &bx(-HX, HX, -HY, HY, 0.0, ZT);
    let inner = Round { x: C[0], y: C[1], prof: body.prof.iter().map(|q| [q[0], q[1] - 3.0]).collect() };
    cuts.push(brain_column(cfg, &inner, FZ, ZT - 4.0, 0.35, 79));
    cuts.push(cyl(C[0], C[1], ZT - 5.0, BORE, 10.0, cfg.seg(128)));
    // the pool goes down through the floor
    let [px, py] = [C[0] + POOL[0], C[1] + POOL[1]];
    let well = lathe(cfg, &[[0.0, 2.4], [POOL[2] - 1.0, 2.4], [POOL[2], 3.4], [POOL[2], 12.0], [0.0, 12.0]], px, py, 0.0, 72);
    cuts.push(well);
    cuts.extend(tiles(cfg));
    // the wall's solid base is the floor
    let shell = diff(&grown, &cuts);
    let fit = &union(&room(cfg, rng)) ^ &body.solid(cfg, -1.4, 2.0, ZT - 5.2);
    let keep = [[C[0], C[1], 24.0], [C[0], -22.0, 6.0], [23.0, -11.0, 12.0], [BELL[0], BELL[1], 7.0]];
    let mut all = vec![seabed(cfg, [HX, HY], &keep, 1569), shell, fit];
    // step in front of the door
    all.push(lathe(cfg, &[[0.0, 0.5], [7.6, 0.5], [7.6, 3.2], [7.2, 3.6], [0.0, 3.6]], C[0], C[1] - 18.0, 0.0, 48));
    all.push(bellows(cfg, rng));
    all.extend(garden(cfg, rng));
    &union(&all) ^ &bx(-HX, HX, -HY, HY, 0.0, 80.0)
}

/// Joints of the floor: two rings, and lines between them.
fn tiles(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.3, 0.45);
    let c = v(C[0], C[1], FZ + 0.1);
    let mut out: Vec<Manifold> = [6.0, 11.0, 16.0].map(|q| at(&torus(q, r, 10, cfg.seg(96)), c)).into();
    for (q0, q1, n) in [(1.0, 6.0, 6), (6.0, 11.0, 12), (11.0, 16.0, 18), (16.0, 20.0, 24)] {
        for k in 0..n {
            let a = 360.0 * (f64::from(k) + 0.5) / f64::from(n);
            let p = |q: f64| {
                let [x, y] = polar(c[0], c[1], q, a);
                v(x, y, c[2])
            };
            out.push(rod(p(q0), p(q1), r, 10));
        }
    }
    out
}

/// Pool with a rim of shells and a ladder, the bar with its shelf, tables, helmets of the divers.
fn room(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    let c = v(C[0], C[1], 0.0);
    let s = cfg.seg(18);
    // the pool: rim, water with rings, and a swimmer's wake of bubbles
    let p = v(c[0] + POOL[0], c[1] + POOL[1], 0.0);
    let r = POOL[2];
    out.push(at(&torus(r + 0.5, cfg.pick(0.7, 0.8), 14, cfg.seg(72)), p + UP * FZ));
    for q in [1.4, 2.9, 4.4] {
        out.push(at(&torus(q, cfg.pick(0.55, 0.65), 12, cfg.seg(48)), p + UP * 2.5));
    }
    out.push(ball(cfg, p[0], p[1], 2.4, 0.9, [1.0; 3], 16));
    for k in 0..14 {
        let a = 360.0 * f64::from(k) / 14.0;
        let [x, y] = polar(p[0], p[1], r + 0.9, a);
        out.push(ball(cfg, x, y, FZ + 0.2, 1.0, [1.0, 1.0, 0.8], 14));
    }
    // two rails by which one climbs out
    for d in [-1.3, 1.3] {
        let q = p + v(r - 0.7, d, 0.0);
        out.push(chain(&[q + UP * 2.2, q + UP * 8.2, q + v(1.4, 0.0, 9.8), q + v(2.8, 0.0, 8.2), q + v(2.8, 0.0, FZ - 0.2)], &[cfg.pick(0.6, 0.7)], s));
    }
    // the bar: a curved counter at the rear right, bottles and mugs on it, a shelf with casks behind it
    let turned = |m: Manifold| m.translate(c[0], c[1], 0.0);
    let (a0, a1) = (18.0, 82.0);
    let ring = |r0: f64, r1: f64, z0: f64, z1: f64| turned(sector(cfg, r0, r1, a0, a1, z0, z1));
    out.push(ring(11.2, 13.2, FZ - 0.3, 12.6));
    out.push(ring(10.4, 13.8, 12.6, 13.8));
    out.push(ring(10.8, 13.5, 11.6, 12.7));
    let dir = |q: f64, a: f64, z: f64| {
        let (sn, co) = a.to_radians().sin_cos();
        v(c[0] + q * co, c[1] + q * sn, z)
    };
    for k in 0..9 {
        // staves of driftwood on the front of the bar
        let a = a0 + 3.0 + 7.3 * f64::from(k);
        out.push(chain(&[dir(11.1, a, FZ - 0.2), dir(11.1, a, 11.8)], &[0.7], s));
    }
    for (k, a) in [24.0, 34.0, 47.0, 58.0, 74.0].into_iter().enumerate() {
        let q = dir(12.1, a, 13.8);
        out.push(if k % 2 == 0 { mug(cfg, q, 40.0 * k as f64) } else { bottle(cfg, q[0], q[1], q[2] - 0.1, 0.95, 4.2) });
    }
    for a in [22.0, 40.0, 58.0, 76.0] {
        let q = dir(8.4, a, FZ);
        out.push(stool(cfg, q[0], q[1], FZ, 5.4, 1.6));
    }
    // the shelf on the wall, on a slope of 45 degrees
    let shelf = |z: f64| turned(lathe(cfg, &[[20.6, z - 5.4], [20.6, z], [16.6, z], [16.6, z - 1.2]], 0.0, 0.0, 0.0, 96));
    let wedge = turned(sector(cfg, 10.0, 24.0, a0 + 4.0, a1 - 4.0, 0.0, 40.0));
    out.push(&union(&[shelf(17.0), shelf(26.4)]) ^ &wedge);
    for (k, a) in linspace(a0 + 9.0, a1 - 9.0, 5).enumerate() {
        let q = dir(18.4, a, 17.0);
        out.push(if k % 2 == 0 { barrel(cfg, q[0], q[1], q[2], 1.7, 4.4, false) } else { jar(cfg, q[0], q[1], q[2], 1.5, 4.6, false) });
        let q = dir(18.3, a, 26.4);
        out.push(if k % 2 == 1 { jar(cfg, q[0], q[1], q[2], 1.4, 4.0, false) } else { bottle(cfg, q[0], q[1], q[2] - 0.1, 1.15, 4.8) });
    }
    // tables with stools
    for [x, y, t] in [[7.6, -11.0, 60.0], [-7.6, 9.6, 50.0]] {
        out.push(table(cfg, c[0] + x, c[1] + y, FZ, 3.7, 7.6));
        for k in 0..3 {
            let [a, b] = polar(c[0] + x, c[1] + y, 5.6, t + 120.0 * f64::from(k));
            out.push(stool(cfg, a, b, FZ, 5.0, 1.6));
        }
    }
    // helmets of guests who breathe air, on a ledge
    for (a, z) in [(-122.0, 15.0), (-76.0, 15.0)] {
        let [x, y] = polar(c[0], c[1], 20.6, a);
        out.push(perch(cfg, v(x, y, z), 4.8));
        let [x, y] = polar(c[0], c[1], 18.0, a);
        out.push(helmet(cfg, v(x, y, z), a + 180.0));
    }
    let [x, y] = polar(c[0], c[1], 20.4, 88.0);
    out.push(pearl_lamp(cfg, v(x, y, 18.0), v(c[0] - x, c[1] - y, 0.0)));
    out.push(sponges(cfg, c[0] + 15.6, c[1] - 6.6, FZ, 1.5, 6.6, 4, rng));
    out
}

fn mug(cfg: &Cfg, p: V3, ang: f64) -> Manifold {
    let m = lathe(cfg, &[[0.0, -0.2], [1.0, -0.2], [0.9, 2.2], [1.05, 2.3], [1.05, 2.7], [0.0, 2.7]], 0.0, 0.0, 0.0, 20);
    let foam = ball(cfg, 0.0, 0.0, 2.7, 0.85, [1.0, 1.0, 0.6], 16);
    let r = cfg.pick(0.35, 0.5);
    let ear = chain(&[v(0.8, 0.0, 0.5), v(1.7, 0.0, 0.8), v(1.7, 0.0, 1.8), v(0.8, 0.0, 2.1)], &[r], 12);
    at(&union(&[m, foam, ear]).rotate(0.0, 0.0, ang), p)
}

/// Diver's helmet that stands on p and looks in the direction `ang`.
fn helmet(cfg: &Cfg, p: V3, ang: f64) -> Manifold {
    let s = cfg.seg(28);
    let r = cfg.pick(0.4, 0.5);
    let mut out = vec![
        lathe(cfg, &[[0.0, -0.2], [2.1, -0.2], [2.1, 0.5], [1.5, 1.1], [0.0, 1.1]], 0.0, 0.0, 0.0, 28),
        ball(cfg, 0.0, 0.0, 2.5, 1.85, [1.0, 1.0, 1.0], 28),
        at(&torus(1.0, r, 12, s).rotate(90.0, 0.0, 0.0), v(0.0, -1.55, 2.6)),
        ball(cfg, 0.0, 0.0, 4.4, 0.55, [1.0; 3], 12),
    ];
    for d in [-1.0, 1.0] {
        out.push(at(&torus(0.7, r, 12, s).rotate(0.0, 90.0, 0.0), v(1.65 * d, 0.0, 2.6)));
    }
    at(&union(&out).rotate(0.0, 0.0, ang), p)
}

/// Vent with a column of bubbles, a ship's bell on three legs above it, and the pipe to the common room.
fn bellows(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y, z] = BELL;
    let s = cfg.seg(24);
    let mouth = Round { x, y, prof: vec![[1.0, 6.6], [5.0, 5.0], [11.0, 3.6]] };
    let mut out = vec![vent(cfg, &mouth, 11.0, [1.7, 4.0], 71, rng)];
    out.push(bubbles(cfg, v(x, y, 8.0), z, 1.7, rng));
    for k in 0..2 {
        let a = 1.3 + 2.6 * f64::from(k);
        out.push(bubbles(cfg, v(x + 2.1 * a.cos(), y + 2.1 * a.sin(), 11.0), 9.0 + 3.0 * f64::from(k), 1.2, rng));
    }
    // the bell; its hollow rises at 45 degrees
    let bell = [
        [4.9, 0.0], [6.4, 0.0], [6.4, 0.9], [5.4, 2.2], [4.8, 5.0], [4.4, 7.6], [3.2, 9.6], [2.2, 10.2], [2.2, 11.6], [0.0, 11.6], [0.0, 7.8], [3.0, 5.0], [3.6, 2.4],
    ];
    out.push(lathe(cfg, &bell, x, y, z, 64));
    for h in [2.6, 7.4] {
        let r = interp(h, &[2.2, 5.0, 7.6], &[5.4, 4.8, 4.4]);
        out.push(at(&torus(r, cfg.pick(0.4, 0.5), 12, cfg.seg(64)), v(x, y, z + h)));
    }
    // legs of driftwood, lashed to the rim
    for k in 0..3 {
        let a = 120.0 * f64::from(k) + 30.0;
        let p = |q: f64, h: f64| {
            let [a, b] = polar(x, y, q, a);
            v(a, b, h)
        };
        out.push(chain(&[p(8.0, 1.6), p(7.4, 12.0), p(6.6, z + 0.6), p(6.3, z + 3.4)], &[1.35, 1.2, 1.1, 1.0], s));
        out.push(rod(p(7.0, z - 4.0), p(4.6, z + 1.0), 0.9, s));
    }
    // the pipe
    let wall = body().on(100.0, 33.6).0;
    let top = v(x, y, z + 11.0);
    let line = [top, top + v(-1.0, -0.2, 2.6), top.lerp(wall, 0.4) + UP * 3.2, top.lerp(wall, 0.75) + UP * 1.6, wall];
    out.push(chain(&line, &[1.7], s));
    for p in [line[2], line[3]] {
        out.push(at(&torus(1.7, cfg.pick(0.5, 0.6), 12, s).rotate(0.0, 80.0, 8.0), p));
    }
    union(&out)
}

/// Sign, luggage of the guests and plants.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let s = cfg.seg(16);
    let mut out = Vec::new();
    // the sign: a mug on a board
    let (x, y) = (9.6, -21.8);
    out.push(chain(&[v(x, y, g - 0.4), v(x + 0.3, y, 13.0), v(x, y, 26.0)], &[1.4, 1.25, 1.1], s));
    out.push(ball(cfg, x, y, g, 2.2, [1.0, 1.0, 0.6], 16));
    out.push(hull(&[bx(x, x + 9.0, y - 0.7, y + 0.7, 15.6, 24.4), bx(x, x + 0.4, y - 0.7, y + 0.7, 6.8, 7.2)]));
    for d in [-1.0, 1.0] {
        let relief = union(&[
            bx(3.4, 6.6, -0.5, 0.5, 17.0, 21.4),
            hull(&[ball(cfg, 3.6, 0.0, 21.8, 0.8, [1.0, 0.8, 1.0], 14), ball(cfg, 6.4, 0.0, 21.8, 0.8, [1.0, 0.8, 1.0], 14)]),
            chain(&[v(6.4, 0.0, 17.9), v(7.9, 0.0, 18.2), v(7.9, 0.0, 20.0), v(6.4, 0.0, 20.4)], &[0.5], 12),
        ]);
        out.push(relief.translate(x, y + 0.75 * d, 0.0));
    }
    // luggage by the wall
    out.push(wooden_crate(cfg, 15.6, -1.4, g, 14.0, 6.0));
    out.push(wooden_crate(cfg, 15.4, -1.6, g + 6.0, -8.0, 4.0));
    out.push(barrel(cfg, 34.0, -1.0, g, 2.6, 7.0, false));
    out.push(barrel(cfg, 34.4, 4.6, g, 2.4, 6.4, true));
    for [x, y, h] in [[34.4, 21.6, 14.0], [-35.0, 22.4, 9.0], [10.6, 22.0, 12.0]] {
        out.push(branch_coral(cfg, v(x, y, g - 0.2), UP, h, 1.5, rng));
    }
    for [x, y, r] in [[-22.8, -22.6, 2.0], [-4.6, -22.8, 2.0], [-34.6, -20.8, 2.3], [35.2, -22.4, 2.2], [14.6, 22.4, 2.0]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y] in [[-31.6, -23.0], [35.6, -8.0], [29.0, 23.2], [-36.2, 17.6], [16.4, -23.4]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 7.0), 6, rng));
    }
    out.push(starfish(cfg, v(30.0, -22.6, g + 0.2), UP, 2.0, 15.0));
    out
}

/// The dome: panes between frames of coral in four tiers, a boss with a pearl, and a ring that drops into the wall.
fn dome(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [r0, rise, boss] = DOME;
    let tm = (boss / r0).acos();
    let curve = |r: f64, up: f64| linspace(0.0, tm, 25).map(move |t| [ZT + up * t.sin(), r * t.cos()]).collect::<Vec<_>>();
    let outer = Round { x: C[0], y: C[1], prof: curve(r0, rise) };
    let top = outer.prof[24][0];
    // the frames: rings between the tiers, and posts that stand between those of the tier below
    let half = cfg.pick(0.75, 0.9);
    let tiers = [0.0, 0.34, 0.62, 0.84, 1.0].map(|t| ZT + rise * (t * tm).sin());
    let count = 16.0;
    let frame = |a: f64, z: f64| {
        let k = tiers.iter().rposition(|&q| q <= z).unwrap_or(0).min(3);
        let ring = tiers.iter().fold(9.0f64, |d, q| d.min((z - q).abs() * (rise / r0).max(0.9)));
        let n = if k == 3 { 0.5 * count } else { count };
        let turn = a * n / 360.0 + if k % 2 == 1 { 0.5 } else { 0.0 };
        let post = (turn - turn.round()).abs() * 2.0 * std::f64::consts::PI * outer.r(z) / n;
        1.0 - smoothstep(half, half + 0.5, ring.min(post))
    };
    let pane = cfg.pick(0.8, 0.7);
    let shell = column(cfg, &outer, ZT, top, |a, z| -pane * (1.0 - frame(a, z)), 0.0, 1);
    let inner = Round { x: C[0], y: C[1], prof: curve(r0 - 2.6, rise - 2.6) };
    let in_top = inner.prof[24][0];
    let room = column(cfg, &inner, ZT - 0.01, in_top, |a, z| -0.4 * frame(a, z), 0.0, 1);
    let rp = BORE - cfg.pick(0.3, 0.4);
    let s = cfg.seg(128);
    // the ring, and a flange that joins it to the foot of the dome
    let ring = &cyl(C[0], C[1], ZT - 3.0, rp, 3.01, s) + &cyl(C[0], C[1], ZT, r0 - 1.2, 1.8, s);
    let ring = &ring - &cyl(C[0], C[1], ZT - 4.0, rp - 2.2, 10.0, s);
    let mut out = vec![diff(&shell, &[room]), ring];
    out.push(outer.bead(cfg, ZT + 1.3, cfg.pick(0.9, 1.0)));
    // the boss: a scalloped cap with a pearl in a wreath of tubes
    let c = v(C[0], C[1], top);
    out.push(lathe(cfg, &[[0.0, -3.0], [boss, -3.0], [boss + 1.2, -1.0], [boss + 1.2, 0.4], [boss, 1.2], [0.0, 1.2]], c[0], c[1], c[2], 64));
    out.push(at(&sphere(2.7, cfg.seg(36)), c + UP * 3.2));
    for k in 0..8 {
        let [x, y] = polar(c[0], c[1], boss - 1.0, 45.0 * f64::from(k));
        out.push(sponge(cfg, x, y, c[2] + 1.2, rng.uniform(1.2, 1.5), rng.uniform(2.4, 4.6)));
    }
    // life on the frames
    for (a, z) in [(33.75, tiers[1]), (-90.0, tiers[1]), (150.0, tiers[2])] {
        let (p, n) = outer.on(a, z);
        out.push(starfish(cfg, p, n, 2.4, a));
    }
    for (a, z) in [(-33.75, tiers[1]), (101.25, tiers[1]), (-135.0, tiers[2])] {
        let (p, n) = outer.on(a, z);
        out.push(branch_coral(cfg, p - n * 0.4, (n + UP).unit(), 6.5, cfg.pick(1.05, 1.2), rng));
    }
    let m = union(&out);
    // the ring stands inside the wall; nothing else hangs below its top
    let drop = cyl(C[0], C[1], ZT - 3.0, rp, 3.0, s);
    &m ^ &union(&[drop, bx(-HX, HX, -HY, HY, ZT, ZT + 60.0)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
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
}
