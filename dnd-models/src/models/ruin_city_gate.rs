//! Fallen City and Sewers (#211), batch 4: Breached City Gate (#221), 3x2. The city wall runs along the back row of
//! squares with the joints of `ruin_wall_segments`, so wall and gate make one walk, 38 mm up. The gate arch is 26 mm
//! wide and 30 mm high. The left tower stands; its roofless guard room opens on the walk. The right tower has come down:
//! its rubble makes a ramp from the ground to a gap in the parapet. The portcullis is stuck half open, bent inward and
//! with its left half torn away, and under it lies the wrecked ram that did it. Piece: gate.
//!
//! Units mm, Z up, front = -Y (the outer side).
use crate::geom::{V3, v};
use crate::kits::rampart::{JOINT_Y, WALK_Z, WALL_B, ivy, mass, rob, slit, stones, wall_sockets, wall_top, wn};
use crate::kits::ruin::{Hole, PH, STOREY, beam, block, course, crack, creeper, flags, paving_plate, pits_spalls, rubble, tuft, wall};
use crate::kits::ruin_props::{eye, place, skull};
use crate::kits::steppe_camp::wheel;
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, chain, cone, cyl, diff, hull, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half length and half depth of the tile.
const HX: f64 = 1.5 * G;
const HY: f64 = G;
/// Middle of the wall: the back row of squares.
const WY: f64 = G / 2.0;
/// Half width and springing of the gate arch.
const AW: f64 = 13.0;
const AZ: f64 = PH + 17.2;
/// Plan of the towers: middle (left -, right +), width, front of the left and of the right tower, back.
const TX: f64 = 26.65;
const TW: f64 = 20.9;
const TF: f64 = -22.0;
const RF: f64 = -20.0;
const TB: f64 = 2.9;
/// Line of the portcullis.
const PY: f64 = 5.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(221);
    let rng = &mut rng;
    let tower_front = |h: f64| v(-TX, TF, h);
    let mut parts = vec![paving_plate(cfg, HX, HY, rng, 6.4), curtain(cfg, rng), tower(cfg, rng)];
    parts.extend(fallen_tower(cfg, rng));
    parts.push(portcullis(cfg));
    parts.push(ram(cfg, rng));
    // the city's sign on the tower, and what grew over it since
    parts.push(eye(cfg, 4.2, 0.9, true).translate(-TX, TF, 30.2));
    let at_front = |m: Manifold| {
        let o = tower_front(0.0);
        m.translate(o[0], o[1], o[2])
    };
    parts.extend([
        at_front(creeper(cfg, &[[-8.6, PH], [-7.0, 10.0], [-8.8, 19.0], [-6.6, 27.0], [-8.2, 34.0]], rng, None, None, 1.7)),
        at_front(creeper(cfg, &[[-7.0, 10.0], [-5.0, 14.0], [-4.8, 19.0]], rng, None, None, 1.7)),
        place(&creeper(cfg, &[[7.0, PH], [5.4, 11.0], [7.6, 20.0], [6.0, 30.0]], rng, None, None, 1.7), "left", -TX - TW / 2.0, 0.0),
        ivy(cfg, &[[-31.0, PH], [-29.4, 9.0], [-31.6, 18.0], [-29.8, 27.0]], 1.0, WALL_B, rng).translate(0.0, WY, 0.0),
        ivy(cfg, &[[22.0, PH], [24.0, 10.0], [21.8, 19.0], [23.6, 29.0]], 1.0, WALL_B, rng).translate(0.0, WY, 0.0),
        ivy(cfg, &[[24.0, 10.0], [28.4, 16.0], [29.6, 22.0]], 1.0, WALL_B, rng).translate(0.0, WY, 0.0),
    ]);
    for (x, y) in [(-36.6, -23.8), (-14.4, -20.0), (-14.8, -4.0), (14.6, -21.6), (-20.0, 24.5), (30.6, 24.5), (36.8, -22.6)] {
        parts.push(tuft(cfg, x, y, PH, rng, 2.4, None));
    }
    parts.push(tuft(cfg, -8.0, 22.0, WALK_Z, rng, 2.2, None));
    parts.extend(stones(cfg, &[[-10.6, -23.2], [-3.0, -21.4], [11.6, 21.0], [-11.0, 14.0]], rng, PH, [1.6, 2.4], 20.0));
    parts.extend(stones(cfg, &[[3.0, 20.6], [12.6, 11.0]], rng, WALK_Z, [1.6, 2.2], 15.0));
    let m = &union(&parts) ^ &bx(-HX, HX, -HY, HY, 0.0, 120.0);
    let sockets = wall_sockets(cfg, &[v(HX, JOINT_Y, 0.0), v(-HX, JOINT_Y, 180.0)]).translate(0.0, WY, 0.0);
    let pits: Vec<V3> = (0..16).map(|_| v(-TX + rng.uniform(-9.0, 9.0), TF - 0.3, rng.uniform(6.0, 60.0))).collect();
    filled(vec![("gate", diff(&m, &[vec![sockets], pits_spalls(cfg, &pits, &[], rng, 1.0)].concat()))])
}

/// The city wall with the gate arch, its walk and its parapet.
fn curtain(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let n = wn(cfg);
    let c = STOREY / n as f64;
    let m = mass(cfg, 2.0 * HX, WALL_B, PH, STOREY, n as f64, rng, &[v(0.0, AW, AZ)], 2.4, &[], 0.0, 1.4);
    let spots = [[30.0, 6.0, 6.0, 1.0], [21.0, 2.0, 5.2, 1.0], [-24.0, 6.0, 5.6, 1.0], [-33.0, 3.0, 5.0, 1.0], [-19.4, 1.0, 5.0, 1.0]];
    let m = rob(cfg, &m, &spots, WALL_B, PH, c, rng);
    let states = [(-31.75, "gone"), (-19.05, "gone"), (-6.35, "whole"), (6.35, "low"), (19.05, "gone"), (31.75, "gone")];
    let m = union(&[m, wall_top(cfg, -HX, HX, rng, &states)]);
    let back = [
        crack(cfg, &[[-3.0, 37.0], [-1.6, 34.0]], 0.0, 0.7),
        crack(cfg, &[[25.0, 33.0], [26.8, 26.0], [24.4, 19.0], [25.6, 12.0]], 0.0, 0.7),
        crack(cfg, &[[-20.0, 24.0], [-21.8, 17.0], [-19.6, 10.0]], 0.0, 0.7),
    ];
    let back = union(&back).rotate(0.0, 0.0, 180.0).translate(0.0, WALL_B, 0.0);
    let m = diff(&m, &[back]).translate(0.0, WY, 0.0);
    diff(
        &m,
        &[
            // way through the parapet from the tower's room
            bx(-TX - 4.5, -TX + 4.5, -2.0, 4.0, WALK_Z + 0.01, WALK_Z + 20.0),
            // the gap where the rubble ramp comes up
            bx(18.4, 34.9, -2.0, 8.0, 30.4, WALK_Z + 20.0),
            // grooves of the portcullis
            bx(-AW - 1.3, AW + 1.3, PY - 1.4, PY + 1.4, PH, AZ),
        ],
    )
}

/// The standing tower: solid up to the walk, above it a room without a roof, broken down toward the gate.
fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let n = (STOREY / course(cfg)).round() as i64;
    let (x0, x1) = (-TX - TW / 2.0, -TX + TW / 2.0);
    let (ym, d) = ((TF + TB) / 2.0, TB - TF);
    let mut parts = vec![
        bx(x0 + 0.8, x1 - 0.8, TF + 0.8, TB, PH - 0.5, WALK_Z - 0.6),
        flags(cfg, x0 + 1.0, x1 - 1.0, TF + 1.0, TB, WALK_Z - 1.0, WALK_Z, rng, 5.6, 0.12, 0.25, None),
    ];
    let (fr, sl) = slit(cfg, 0.0, 9.6);
    let (fs, ss) = (fr.clone(), sl.clone());
    let window = |u: f64, z0: f64| Hole { u, z0, w: 4.6, h: 11.0, arch: true, ..Default::default() };
    for (k, z) in [PH, WALK_Z].into_iter().enumerate() {
        let up = k == 1;
        let top = |p: &[[f64; 2]]| if up { p.to_vec() } else { Vec::new() };
        let hole = |u: f64| if up { vec![window(u, WALK_Z + 10.0)] } else { Vec::new() };
        let front = wall(
            cfg, TW, z, n, rng, &top(&[[-10.45, 74.0], [2.0, 74.0], [5.0, 68.0], [10.45, 60.0]]), &hole(0.0), 0, 2.4, 2.4,
            &[vec![[6.6, z + 26.0], [5.2, z + 19.0], [7.4, z + 12.0], [6.0, z + 6.0]]], true,
        );
        let left = wall(
            cfg, d, z, n, rng, &top(&[[-12.45, 63.0], [-7.0, 70.0], [-3.0, 74.0], [12.45, 74.0]]), &hole(1.0), 2, 2.4, 2.4,
            &[vec![[-6.0, z + 24.0], [-7.6, z + 16.0], [-5.4, z + 9.0]]], true,
        );
        let right = wall(
            cfg, d, z, n, rng, &top(&[[-12.45, 60.0], [-6.0, 55.0], [2.0, 51.0], [12.45, 48.0]]), &[], 1, 2.4, 2.4,
            &[vec![[3.0, z + 30.0], [4.4, z + 22.0], [2.2, z + 14.0]]], true,
        );
        parts.extend([
            place(&front, "front", -TX, TF),
            place(&left, "left", x0, ym),
            place(&right, "right", x1, ym),
        ]);
    }
    // back wall of the room with the door to the walk; its left end carries the height of the tower
    let door = Hole { u: 0.0, z0: WALK_Z, w: 9.0, h: 24.0, arch: true, door: true };
    let prof = [[-10.45, 56.0], [-8.8, 68.0], [10.45, 68.0]];
    parts.push(place(&wall(cfg, TW, WALK_Z, n, rng, &prof, &[door], 1, 2.4, 2.4, &[], true), "back", -TX, TB));
    // string course at the height of the walk, on three sides
    let k = 0.85;
    let ring = hull(&[
        bx(x0, x1, TF, TB - 2.6, WALK_Z - 2.4, WALK_Z - 2.3),
        bx(x0 - k, x1 + k, TF - k, TB - 2.6, WALK_Z - 1.3, WALK_Z + 0.4),
    ]);
    parts.push(diff(&ring, &[bx(x0 + 1.4, x1 - 1.4, TF + 1.4, TB, WALK_Z - 0.7, WALK_Z + 2.0)]));
    // battered foot
    parts.push(hull(&[bx(x0 - 0.7, x1 + 0.9, TF - 1.0, TB - 2.0, PH - 0.4, PH + 2.0), bx(x0, x1, TF, TB - 2.0, PH + 2.0, PH + 3.4)]));
    parts.push(fr.translate(-TX, TF, 0.0));
    parts.push(place(&fs, "left", x0, ym));
    // stones and a fallen joist in the room
    parts.extend(stones(cfg, &[[-20.6, -16.0], [-22.4, -18.2], [-19.6, -8.0]], rng, WALK_Z, [2.0, 3.0], 20.0));
    parts.push(beam(cfg, v(-33.6, -18.6, WALK_Z + 0.8), v(-17.4, -12.0, WALK_Z + 11.0), 2.0, rng, [false, true], false, None, 0.0));
    parts.push(tuft(cfg, -32.6, -2.0, WALK_Z, rng, 2.4, None));
    diff(&union(&parts), &[sl.translate(-TX, TF, 0.0), place(&ss, "left", x0, ym)])
}

/// Stubs of the fallen tower and the ramp of its rubble up to the walk.
fn fallen_tower(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let n = (STOREY / course(cfg)).round() as i64;
    let (x0, x1) = (TX - TW / 2.0, TX + TW / 2.0);
    let (ym, d) = ((RF + TB) / 2.0, TB - RF);
    let h = d / 2.0;
    let front = wall(
        cfg, TW, PH, n, rng, &[[-10.45, 13.0], [-7.4, 8.0], [-6.4, PH], [5.6, PH], [6.8, 9.0], [10.45, 16.0]], &[], 0, 2.4, 2.4,
        &[], true,
    );
    let left = wall(
        cfg, d, PH, n, rng, &[[-h, 38.0], [-5.0, 31.0], [2.0, 23.0], [8.0, 16.0], [h, 12.0]], &[], 2, 2.4, 2.4,
        &[vec![[-4.0, 24.0], [-2.6, 17.0], [-4.8, 10.0]]], true,
    );
    let right = wall(
        cfg, d, PH, n, rng, &[[-h, 15.0], [-6.0, 21.0], [0.0, 27.0], [6.0, 34.0], [h, 38.0]], &[], 1, 2.4, 2.4,
        &[vec![[3.0, 28.0], [1.4, 20.0], [3.4, 12.0]]], true,
    );
    // 36 mm up over a run of 33 mm, narrowing in front of the tower
    let ramp = |x: f64, y: f64| {
        let side = if y < RF { ((x - TX).abs() - 5.5).max(0.0) * 0.9 } else { 0.0 };
        STOREY * ((y + 25.0) / 32.4).min(1.0) - side
    };
    let keep = [bx(0.0, HX, 5.4, HY, WALK_Z + 0.02, 80.0)];
    let heap =
        rubble(cfg, &ramp, [x0 + 1.2, x1 - 1.6, -25.0, 8.3], rng, cfg.choose(64, 40) as usize, [2.0, 4.2], PH, &[], 0.45, &keep);
    let mut out = vec![place(&front, "front", TX, RF), place(&left, "left", x0, ym), place(&right, "right", x1, ym), heap];
    // big stones that give a foothold on the way up
    for (x, y, s) in [(23.0, -19.0, 4.6), (30.6, -14.4, 5.0), (23.6, -9.8, 4.8), (30.0, -5.0, 4.8), (24.4, -0.4, 4.6)] {
        out.push(block(cfg, x, y, PH + ramp(x, y) + 0.4, s, rng, 9.0));
    }
    // a roof beam that came down with it
    let foot = v(20.6, -21.4, PH + 4.0);
    out.push(beam(cfg, foot, v(35.4, -6.6, PH + 24.0), 2.2, rng, [true, true], false, None, 0.0));
    out
}

/// Grid of iron bars hanging from the vault. The ram has torn off its left half and bent the rest inward.
fn portcullis(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.75, 0.95);
    // how far the grid is pushed in, and its slant
    let p = |x: f64, z: f64| {
        let push = 4.2 * (-((x - 5.0) / 6.5).powi(2)).exp() * ((30.0 - z) / 14.0).clamp(0.0, 1.2);
        v(x + (32.0 - z) * 0.05, PY + push, z)
    };
    let vault = |x: f64| AZ + (AW * AW - x * x).max(0.0).sqrt();
    let mut out = Vec::new();
    for (x, foot) in [(-10.4, 26.0), (-6.2, 29.4), (-2.1, 29.0), (2.1, 14.6), (6.2, 13.2), (10.2, 13.8)] {
        let top = vault(x) + 1.2;
        let n = 6;
        let pts: Vec<V3> = (0..=n).map(|i| p(x, top + (foot - top) * i as f64 / n as f64)).collect();
        out.push(chain(&pts, &[r], 10));
        if x > 0.0 {
            // the points that close the gate
            let (a, b) = (p(x, foot), p(x, foot - 2.6));
            out.push(hull(&[sphere(r * 1.25, 10).translate(a[0], a[1], a[2]), sphere(0.4, 8).translate(b[0], b[1], b[2])]));
        }
    }
    // cross bars, torn off beside the first whole bar
    for (z, xa) in [(27.4, 0.9), (22.4, 1.6), (17.4, 1.3)] {
        let xb = if z < AZ { AW + 0.8 } else { (AW * AW - (z - AZ).powi(2)).sqrt() + 0.9 };
        let n = 8;
        let pts: Vec<V3> = (0..=n).map(|i| p(xa + (xb - xa) * i as f64 / n as f64, z)).collect();
        out.push(chain(&pts, &[r * 0.95], 10));
    }
    union(&out)
}

/// The siege ram, wrecked: the log has dropped from its frame and lies on the sills, one wheel stands, one lies flat.
fn ram(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(32);
    let z = PH;
    let w = 1.9;
    let (a, b) = (v(8.6, -19.4, z + 3.0), v(6.4, 9.6, z + 7.4));
    let d = (b - a).unit();
    let on = |t: f64| a + d * t;
    let mut out = vec![rod(a, b, 2.2, s)];
    // iron head: a blunt cap with a band behind it, and bands along the log
    let l = (b - a).len();
    out.push(hull(&[rod(on(l - 3.0), on(l - 0.4), 2.75, s), rod(on(l), on(l + 1.0), 1.7, s)]));
    for t in [2.0, 9.0, 16.4, 22.0] {
        out.push(rod(on(t), on(t + cfg.pick(1.0, 1.3)), 2.55, s));
    }
    // sills and cross beams
    let mut timber = |p: V3, q: V3, broken: [bool; 2]| out.push(beam(cfg, p, q, w, rng, broken, false, None, 0.0));
    timber(v(2.4, -17.6, z + 0.8), v(1.8, 3.4, z + 0.8), [true, false]);
    timber(v(13.2, -16.4, z + 0.8), v(11.4, 3.4, z + 0.8), [false, false]);
    timber(v(1.4, -12.6, z + 2.3), v(14.0, -12.6, z + 2.3), [false, false]);
    timber(v(0.8, 1.6, z + 4.0), v(12.6, 1.6, z + 4.0), [false, true]);
    // the front pair of legs still stands, the left one is broken off; of the back pair one leans on the ruin
    timber(v(11.6, 1.7, z + 0.6), v(6.6, 1.7, z + 21.0), [false, true]);
    timber(v(1.8, 1.7, z + 0.6), v(3.8, 1.7, z + 9.6), [false, true]);
    timber(v(9.8, -20.4, z + 0.7), v(16.2, -8.6, z + 14.0), [false, true]);
    // axle with one wheel; the other lies in front of the tower
    let ax = z + 4.4;
    out.push(rod(v(0.6, -5.4, ax), v(14.2, -5.4, ax), 0.95, cfg.seg(16)));
    out.push(wheel(cfg, 13.6, -5.4, z - 0.1, 4.5, 8));
    out.push(wheel(cfg, 0.0, 0.0, -4.5, 4.5, 8).rotate(0.0, 84.0, 20.0).translate(-7.6, -14.4, z + 0.7));
    // a rope that carried the log, still tied to the leg
    out.push(rod(v(7.4, 1.7, z + 17.6), v(7.2, 0.6, z + 6.0), cfg.pick(0.5, 0.65), 10));
    // what is left of the crew, and arrows from the walls
    out.push(skull(-2.6, -8.0, z + 0.1, 1.15, -30.0));
    for (x, y, dx, dy) in [(-4.4, -17.6, 1.6, -2.0), (-10.6, -8.4, 1.0, -2.4), (4.6, -21.6, -1.4, -1.6)] {
        out.push(rod(v(x, y, z - 0.4), v(x + dx, y + dy, z + 6.4), cfg.pick(0.45, 0.62), 10));
        let q = v(x + dx, y + dy, z + 6.4) - v(x, y, z - 0.4);
        let (e, q) = (v(x + dx, y + dy, z + 6.4), q.unit());
        out.push(hull(&[
            sphere(0.45, 8).translate(e[0], e[1], e[2]),
            sphere(0.9, 8).translate(e[0] - q[0] * 1.0, e[1] - q[1] * 1.0, e[2] - q[2] * 1.0),
            sphere(0.5, 8).translate(e[0] - q[0] * 2.6, e[1] - q[1] * 2.6, e[2] - q[2] * 2.6),
        ]));
    }
    out.push(cone(-9.0, -2.4, z - 0.1, 2.0, 1.2, 1.1, s));
    out.push(cyl(-9.0, -2.4, z + 0.9, 0.7, 0.9, 16));
    union(&out)
}
