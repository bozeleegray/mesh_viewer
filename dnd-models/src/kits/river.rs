//! River Trading Post (#1518): flowing water, stone-filled log cribs, plank deck, stairs of baulks and cargo. (Rust only)
//!
//! What the pieces of the set share: the river runs along +X on every plate with its surface at `WATER`; decks lie at `DECK`,
//! the height of the Stone Quay and the Wooden Dock; the front of a wharf stands `FRONT` before the middle of its square.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::coast::{sack, stone};
use crate::kits::place::Local;
use crate::kits::swamp::{barrel, cabinet, crate_box};
use crate::kits::village::{
    G, Opening, T, bounds, bx, chain, cone, cyl, cyl_x, cyl_y, diff, face_ops, hull, hull_points, jar, on_face, prism, prism_on, relief_slab,
    rod, section, solid, sphere, union,
};
use crate::kits::village_join::dogbone_socket;
use crate::kits::village_walls::{face_len, opening_cut, opening_dress, shell};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
use crate::{Cfg, Manifold};

/// Water surface, as in the swamp and on the coast.
pub const WATER: f64 = crate::kits::swamp::WATER;
/// Top of every deck.
pub const DECK: f64 = 16.0;
/// Width of a plank with its gap: seven to a square, so that the rhythm runs on across joints.
pub const PLANK: f64 = G / 7.0;
/// Distance from the middle of a square to the front of its crib: a plank and a half, so that planks end there on a corner too.
pub const FRONT: f64 = 1.5 * PLANK;
/// Half length of the plate of a square, and of the timber on it, which meets that of the next piece.
pub const PLATE: f64 = G / 2.0 - 0.2;
pub const END: f64 = G / 2.0 - 0.15;
/// Lowest log, height of a log; five of them reach the planks.
const LOG0: f64 = 1.8;
pub const LOG: f64 = (DECK - PLANK_H - LOG0) / 5.0;
const PLANK_H: f64 = 2.0;
/// Where the clips of the wharf lie across a deck: this far behind the middle of its square.
pub const MID: f64 = 3.25;
/// Joint of the wharf: depth, bar, radius and reach of the clip (`village_join`). It leaves 1.6 mm of wood beside the stair.
pub const JOINT: [f64; 4] = [3.0, 2.4, 1.9, 3.2];
/// How far the stone filling lies behind the front of the logs.
const FILL: f64 = 1.1;

fn bump(x: f64) -> f64 {
    (-x * x).exp()
}

/// Water plate of nx x ny squares: current lines along +X, a bow wave before each of the `piles` (x, y, r), two arms of wake
/// behind it and an eddy that turns in its lee. The surface is level where it meets the next plate.
pub fn water(cfg: &Cfg, nx: f64, ny: f64, piles: &[[f64; 3]], seed: u64) -> Manifold {
    let (hx, hy) = (nx * G / 2.0 - 0.2, ny * G / 2.0 - 0.2);
    let (lines, bend) = (Noise2::new(cfg.pick(1.5, 2.2), seed), Noise2::new(7.0, seed + 1));
    let high = cfg.pick(0.34, 0.5);
    let step = cfg.vox(0.22);
    let grid = |h: f64| linspace(-h, h, (2.0 * h / step).ceil() as usize + 1).collect::<Vec<f64>>();
    relief_slab(&grid(hx), &grid(hy), 0.0, |x, y| {
        // the crests lie where the noise crosses zero; it is stretched five times along the current
        let n = lines.at(0.2 * x + 40.0, y + 0.9 * bend.at(x + 40.0, y + 40.0) + 40.0);
        let mut h = 0.8 * high * bump(n / 0.22);
        for &[px, py, r] in piles {
            let (dx, dy) = (x - px, y - py);
            let d = dx.hypot(dy);
            // the wake calms the lines
            h *= 1.0 - 0.8 * bump((d - r) / 2.4);
            if dx < 0.0 {
                h += high * bump((d - r - 0.6) / 0.6);
            } else {
                let arm = dy.abs() - (r + 0.6 + 0.3 * dx);
                h += high * bump(arm / 0.6) * (-dx / 6.0).exp();
            }
            let (ex, ey) = (dx - r - 2.3, dy);
            let e = ex.hypot(ey);
            h += 0.8 * high * bump(e / 1.5) * (0.5 + 0.5 * (ey.atan2(ex) - 2.4 * e).cos());
        }
        let edge = ((hx - x.abs()).min(hy - y.abs()) / 1.6).clamp(0.0, 1.0);
        WATER + h.min(1.5 * high) * edge * edge * (3.0 - 2.0 * edge)
    })
}

/// Squared log along X from x0 to x1, its front face at y = 0 and its underside at z, `deep` from front to back.
fn squared_log(cfg: &Cfg, x0: f64, x1: f64, z: f64, deep: f64, rng: &mut Rng) -> Manifold {
    let c = 0.4;
    let log = prism(
        &[[c, z], [deep, z], [deep, z + LOG], [c, z + LOG], [0.0, z + LOG - c], [0.0, z + c]],
        x0,
        x1,
    );
    if cfg.fdm {
        return log;
    }
    // marks of the hewing axe, a slanting nick every few millimeters
    let n = ((x1 - x0) / 4.0) as usize;
    let nicks: Vec<Manifold> = (0..n)
        .map(|i| {
            let x = x0 + (i as f64 + rng.uniform(0.3, 0.7)) * (x1 - x0) / n as f64;
            bx(-0.16, 0.16, -1.0, 0.22, -0.65, 0.65).rotate(0.0, rng.uniform(15.0, 35.0), 0.0).translate(x, 0.0, z + LOG / 2.0)
        })
        .collect();
    diff(&log, &nicks)
}

/// Front of a crib in face coordinates: x from x0 to x1 along the face, y < 0 outward, the front of the logs at y = 0. Long logs
/// in the first, third and fifth course; between them the ends of the cross logs at `heads`, and the stones that fill the crib.
/// The body behind it has to begin at y = `FILL` at the latest: see `crib_body`.
pub fn crib_face(cfg: &Cfg, x0: f64, x1: f64, heads: &[f64], rng: &mut Rng) -> Manifold {
    let deep = LOG;
    let mut out: Vec<Manifold> = [0.0, 2.0, 4.0].iter().map(|k| squared_log(cfg, x0, x1, LOG0 + k * LOG, deep, rng)).collect();
    for z in [LOG0 + LOG, LOG0 + 3.0 * LOG] {
        for &x in heads {
            let end = bx(x - LOG / 2.0, x + LOG / 2.0, -0.45, deep, z - 0.05, z + LOG + 0.05);
            // checks in the end grain
            let cracks: Vec<Manifold> = cfg
                .choose(vec![0.0, 65.0, 125.0], vec![])
                .into_iter()
                .map(|a| bx(-0.75, 0.0, -1.0, -0.2, -0.15, 0.15).rotate(0.0, a + rng.uniform(-12.0, 12.0), 0.0).translate(x, 0.0, z + LOG / 2.0))
                .collect();
            out.push(diff(&end, &cracks));
        }
        // openings between the cross logs
        let mut from = x0;
        let mut stones = Vec::new();
        for to in heads.iter().map(|x| x - LOG / 2.0).chain([x1]) {
            let wide = to - from;
            if wide > 0.8 {
                let n = (wide / 2.1).round().max(1.0);
                let half = wide / n / 2.0;
                for i in 0..n as usize {
                    let x = from + (2 * i + 1) as f64 * half;
                    let (sink, high) = (rng.uniform(0.0, 0.25), LOG / 2.0 + 0.3);
                    stones.push(stone(cfg, x, FILL + 0.2 + sink, z + LOG / 2.0, half + 0.3, 1.5, high, rng, Some(0.0)));
                }
            }
            from = to + LOG;
        }
        out.push(&union(&stones) ^ &bx(x0, x1, 0.1, deep, z - 0.4, z + LOG + 0.4));
    }
    union(&out)
}

/// Solid body of a crib with its faces at x0, x1, y0, y1. `open`: the sides [x0, x1, y0, y1] that get a `crib_face`; the
/// body stands back there.
pub fn crib_body([x0, x1, y0, y1]: [f64; 4], open: [bool; 4]) -> Manifold {
    let back = open.map(|o| if o { FILL } else { 0.0 });
    bx(x0 + back[0], x1 - back[1], y0 + back[2], y1 - back[3], 0.5, DECK - 0.5)
}

/// Planks across a walkway: they run along Y from y0 to y1, and their gaps lie `PLANK` apart, counted from the edge of the square.
/// Their ends stand out a little over the open sides `ends` (front, back), unevenly on resin.
pub fn planks(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, ends: [bool; 2], rng: &mut Rng) -> Manifold {
    let gap = cfg.pick(0.17, 0.24);
    let first = ((x0 + G / 2.0) / PLANK + 0.01).floor() as i64;
    let mut out = Vec::new();
    for k in first.. {
        let a = -G / 2.0 + k as f64 * PLANK;
        if a > x1 - 0.5 {
            break;
        }
        // the last plank goes on to x1, past the next gap or short of it
        let (a, b) = ((a + gap).max(x0), if a + PLANK > x1 - 0.5 { x1 } else { a + PLANK - gap });
        let past = |open: bool, rng: &mut Rng| if open { cfg.pick(rng.uniform(0.1, 0.5), 0.3) } else { 0.0 };
        let (ya, yb) = (y0 - past(ends[0], rng), y1 + past(ends[1], rng));
        let plank = bx(a, b, ya, yb, DECK - PLANK_H, DECK);
        // nail heads driven below the surface
        let mut nails = Vec::new();
        if !cfg.fdm && b - a > 2.0 {
            for y in [y0 + 1.2, y1 - 1.2] {
                nails.extend([a + 0.8, b - 0.8].map(|x| cyl(x, y, DECK - 0.25, 0.24, 1.0, 12)));
            }
        }
        out.push(diff(&plank, &nails));
    }
    union(&out)
}

/// Stair of `n` steps that goes down toward -Y from the deck, whose edge is at `y_top`, to a step at height z0; each step is a
/// solid baulk with a shadow line under its nosing. x0, x1: its sides. The last of its steps ends `n` * `tread` before `y_top`.
pub fn stair(cfg: &Cfg, [x0, x1]: [f64; 2], y_top: f64, tread: f64, n: usize, z0: f64) -> Manifold {
    let rise = (DECK - z0) / (n + 1) as f64;
    let mut out = Vec::new();
    for i in 1..=n {
        let (z, front) = (DECK - i as f64 * rise, y_top - i as f64 * tread);
        let lip = cfg.pick(0.35, 0.5);
        out.push(bx(x0, x1, front, y_top + 0.3, 0.5, z));
        // the nosing, on a 45-degree chamfer
        out.push(hull(&[
            bx(x0, x1, front - lip, front + 0.3, z - 0.9, z),
            bx(x0, x1, front, front + 0.3, z - 0.9 - lip, z),
        ]));
    }
    union(&out)
}

/// Bale of cloth or furs, tied with rope: l along X, w along Y, h high, standing on z = 0.
pub fn bale(cfg: &Cfg, l: f64, w: f64, h: f64) -> Manifold {
    let r = 0.8;
    let ball = sphere(r, cfg.seg(24));
    let mut corners = Vec::new();
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            corners.extend([r, h - r].map(|z| ball.translate(x * (l / 2.0 - r), y * (w / 2.0 - r), z)));
            // a flat underside
            corners.push(bx(-0.3, 0.3, -0.3, 0.3, 0.0, 0.3).translate(x * (l / 2.0 - 0.7), y * (w / 2.0 - 0.7), 0.0));
        }
    }
    let (t, b) = (cfg.pick(0.35, 0.5), cfg.pick(0.28, 0.4));
    let band = |x0: f64, x1: f64, y0: f64, y1: f64| {
        let (lo, hi) = (bx(x0, x1, y0, y1, 0.0, h - 0.4), bx(x0.max(-l / 2.0 + 0.5), x1.min(l / 2.0 - 0.5), y0.max(-w / 2.0 + 0.5), y1.min(w / 2.0 - 0.5), 0.0, h + b));
        hull(&[lo, hi])
    };
    let mut parts = vec![hull(&corners)];
    parts.extend([-0.24, 0.24].map(|q| band(q * l - t, q * l + t, -w / 2.0 - b, w / 2.0 + b)));
    parts.push(band(-l / 2.0 - b, l / 2.0 + b, -t, t));
    // knot
    parts.push(sphere(1.0, cfg.seg(16)).scale(0.9, 0.7, 0.6).translate(0.24 * l, 0.0, h + b));
    union(&parts)
}

/// A cask on its side at the origin, on two chocks, its head with the tap toward -Y; the tap runs into a puddle. r: radius,
/// h: length. Everything stands on z = 0.
pub fn tapped_cask(cfg: &Cfg, r: f64, h: f64) -> Manifold {
    let z = r + 0.5;
    let cask = crate::kits::swamp::barrel(cfg, 0.0, 0.0, 0.0, r, h).rotate(90.0, 0.0, 0.0).translate(0.0, h / 2.0, z);
    let (t, front) = (cfg.pick(0.5, 0.6), -h / 2.0);
    let mut parts = vec![cask];
    for y in [-0.28 * h, 0.28 * h] {
        parts.push(bx(-0.95 * r, 0.95 * r, y - 0.7, y + 0.7, 0.0, 0.5 * r));
    }
    let tap = v(0.0, front - 1.6, z - 0.5 * r);
    parts.extend([
        crate::kits::village::rod(v(0.0, front + 0.5, tap[2]), tap, t, cfg.seg(16)),
        sphere(t, cfg.seg(16)).translate(tap[0], tap[1], tap[2]),
        // the handle of the tap
        cyl(0.0, front - 1.0, tap[2], cfg.pick(0.42, 0.5), 1.5, 16),
        bx(-0.8, 0.8, front - 1.0 - t, front - 1.0 + t, tap[2] + 1.1, tap[2] + cfg.pick(1.9, 2.1)),
        // what runs out
        cyl(0.0, tap[1], 0.0, cfg.pick(0.42, 0.5), tap[2], 16),
        sphere(1.0, cfg.seg(32)).scale(1.9, 1.4, 0.5).translate(0.3, tap[1] - 0.3, 0.0),
        sphere(1.0, cfg.seg(32)).scale(1.2, 1.0, 0.5).translate(1.7, tap[1] - 0.7, 0.0),
    ]);
    &union(&parts) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 40.0)
}

/// Axes that take a profile (a, b) extruded over e to x = a, y = e, z = b.
pub const AXZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);

/// Muddy bank over [x0, x1, y0, y1], solid down to z = 0: it comes out of the water at y0, reaches the height z `slope` further
/// back and is level along the other three sides.
pub fn bank(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], z: f64, slope: f64, seed: u64) -> Manifold {
    let (lumps, ruts) = (Noise2::new(5.0, seed), Noise2::new(1.7, seed + 1));
    let step = cfg.vox(0.35);
    let grid = |a: f64, b: f64| linspace(a, b, ((b - a) / step).ceil() as usize + 1).collect::<Vec<f64>>();
    let low = WATER - 0.6;
    relief_slab(&grid(x0, x1), &grid(y0, y1), 0.0, |x, y| {
        let t = ((y - y0) / slope).clamp(0.0, 1.0);
        let up = t * t * (3.0 - 2.0 * t);
        let edge = ((x - x0).min(x1 - x).min(y1 - y) / 1.6).clamp(0.0, 1.0);
        let rough = (0.3 * lumps.at(x + 80.0, y + 80.0) + cfg.pick(0.12, 0.0) * ruts.at(0.4 * x + 80.0, y + 80.0)).clamp(-0.35, 0.35);
        low + up * (z - low) + rough * up * edge
    })
}

/// Crib over [x0, x1, y0, y1] with a `crib_face` on each of its `open` sides [x0, x1, y0, y1]. Where two of them meet, the logs
/// cross and stand 0.7 mm out.
pub fn crib(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], open: [bool; 4], rng: &mut Rng) -> Manifold {
    // a face from a to b along the wall, seen from outside, between the sides before and after it
    let mut face = |a: f64, b: f64, before: bool, after: bool| {
        let (from, to) = (a + LOG / 2.0, b - LOG / 2.0);
        let n = ((to - from) / (G / 3.0)).round().max(1.0) as usize;
        let heads: Vec<f64> = linspace(from, to, n + 1).collect();
        crib_face(cfg, a - if before { 0.7 } else { 0.0 }, b + if after { 0.7 } else { 0.0 }, &heads, rng)
    };
    let [left, right, front, back] = open;
    let mut parts = vec![crib_body([x0, x1, y0, y1], open)];
    if front {
        parts.push(face(x0, x1, left, right).translate(0.0, y0, 0.0));
    }
    if right {
        parts.push(face(y0, y1, front, back).rotate(0.0, 0.0, 90.0).translate(x1, 0.0, 0.0));
    }
    if back {
        parts.push(face(-x1, -x0, right, left).rotate(0.0, 0.0, 180.0).translate(0.0, y1, 0.0));
    }
    if left {
        parts.push(face(-y1, -y0, back, front).rotate(0.0, 0.0, -90.0).translate(x0, 0.0, 0.0));
    }
    union(&parts)
}

/// Door of a log or plank wall; `leaf` as in `Opening`.
pub fn doorway(u: f64, z0: f64, w: f64, h: f64, leaf: &'static str) -> Opening {
    Opening { kind: "door", u, z0, w, h, leaf, ..Opening::default() }
}

pub fn window(u: f64, z0: f64, w: f64, h: f64, shutters: bool) -> Opening {
    Opening { kind: "window", u, z0, w, h, shutters, ..Opening::default() }
}

/// Walls of squared logs, w x d outside and hw high, from z = 0: joints between the courses outside and inside, axe marks on
/// resin, and at the corners the dovetailed ends of the logs, by turns on either face. `floor`: thickness of a floor slab;
/// without one the walls are an open ring that stands on a deck.
pub fn log_walls(cfg: &Cfg, w: f64, d: f64, hw: f64, floor: Option<f64>, faces: &[(&str, Vec<Opening>)], rng: &mut Rng) -> Manifold {
    let n = (hw / 4.2).round().max(1.0) as usize;
    let course = hw / n as f64;
    let (g, deep) = (cfg.pick(0.22, 0.3), cfg.pick(0.35, 0.45));
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = face_len(face, w, d);
        let ops = face_ops(faces, face);
        // no joints and marks under doors, frames and shutters
        let dress: Vec<Manifold> = ops.iter().map(|o| opening_dress(cfg, o, "plank", T)).collect();
        let keep: Vec<Manifold> = dress
            .iter()
            .map(|m| {
                let b = bounds(m);
                bx(b[0], b[3], -3.0, 1.0, b[2], b[5])
            })
            .collect();
        let mut marks = Vec::new();
        for k in 0..n {
            let z = k as f64 * course;
            if k > 0 {
                marks.push(bx(-l / 2.0 - 1.0, l / 2.0 + 1.0, -1.0, deep, z - g, z + g));
                if floor.is_none_or(|f| z > f + 1.0) {
                    cuts.push(on_face(&bx(-l / 2.0 + T, l / 2.0 - T, T - 0.25, T + 1.0, z - g, z + g), face, w, d));
                }
            }
            if !cfg.fdm {
                let m = (l / 7.0) as usize;
                marks.extend((0..m).map(|j| {
                    let x = (j as f64 + rng.uniform(0.25, 0.75)) * (l - 8.0) / m as f64 - l / 2.0 + 4.0;
                    bx(-0.17, 0.17, -1.0, 0.22, -1.0, 1.0).rotate(0.0, rng.uniform(18.0, 38.0), 0.0).translate(x, 0.0, z + course / 2.0)
                }));
            }
            if (k + i) % 2 == 0 {
                for s in [-1.0, 1.0] {
                    let (edge, inner) = (s * l / 2.0, s * (l / 2.0 - 2.9));
                    let tail = [[edge, z + g], [edge, z + course - g], [inner, z + course - g - 0.7], [inner, z + g + 0.7]];
                    adds.push(on_face(&prism_on(&tail, -0.35, 0.6, AXZ, v(0.0, 0.0, 0.0)), face, w, d));
                }
            }
        }
        cuts.push(on_face(&diff(&union(&marks), &keep), face, w, d));
        cuts.extend(ops.iter().map(|o| on_face(&opening_cut(cfg, o, T), face, w, d)));
        adds.extend(dress.iter().map(|m| on_face(m, face, w, d)));
    }
    union(&[vec![diff(&shell(w, d, hw, T, floor.unwrap_or(-1.0), 0.0), &cuts)], adds].concat())
}

/// What a trade sign shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Emblem {
    /// A pair of scales: the trading house.
    Scales,
    /// A corded bale: stores and carriers.
    Bale,
    /// A keelboat with its mast: boat builders.
    Boat,
    /// Two dice and a diamond of the cards: games.
    Dice,
    /// A hide, lying on its side: furs.
    Pelt,
}

/// Trade sign: a board of planks with a raised border and an emblem in relief. x from -w/2 to w/2, z from 0 to h, its back at
/// y = 0 and its face toward -Y. `h` at least 6.
pub fn trade_sign(cfg: &Cfg, w: f64, h: f64, emblem: Emblem) -> Manifold {
    let (t, up, rim) = (cfg.pick(1.1, 1.3), cfg.pick(0.45, 0.6), cfg.pick(0.8, 1.1));
    let raised = |poly: &[[f64; 2]]| prism_on(poly, -t - up, -t + 0.1, AXZ, v(0.0, 0.0, h / 2.0));
    let rect = |x0: f64, x1: f64, z0: f64, z1: f64| raised(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]]);
    let disc = |x: f64, z: f64, r: f64| cyl_y(x, h / 2.0 + z, r, -t - up, -t + 0.1, cfg.seg(24));
    // half height of the picture
    let s = h / 2.0 - rim - 0.5;
    let thin = cfg.pick(0.35, 0.55);
    let picture = match emblem {
        Emblem::Scales => vec![
            rect(-thin, thin, -s, s),
            rect(-0.45 * s, 0.45 * s, -s, -s + 2.0 * thin),
            rect(-1.3 * s, 1.3 * s, 0.6 * s, 0.6 * s + 2.0 * thin),
            raised(&[[-1.7 * s, -0.2 * s], [-0.7 * s, -0.2 * s], [-1.2 * s, 0.7 * s]]),
            raised(&[[0.7 * s, -0.2 * s], [1.7 * s, -0.2 * s], [1.2 * s, 0.7 * s]]),
        ],
        Emblem::Bale => {
            let cord = |x: f64| bx(x - 0.25, x + 0.25, -t - 2.0, -t, h / 2.0 - s - 1.0, h / 2.0 + s + 1.0);
            let bale = rect(-1.5 * s, 1.5 * s, -0.8 * s, 0.8 * s);
            vec![diff(&bale, &[cord(-0.7 * s), cord(0.7 * s), bx(-2.0 * s, 2.0 * s, -t - 2.0, -t, h / 2.0 - 0.25, h / 2.0 + 0.25)])]
        }
        Emblem::Boat => vec![
            raised(&[[-1.7 * s, -0.1 * s], [-1.3 * s, -0.9 * s], [1.1 * s, -0.9 * s], [1.8 * s, 0.05 * s]]),
            rect(-thin, thin, -0.3 * s, s),
            raised(&[[thin - 0.05, 0.1 * s], [1.1 * s, 0.1 * s], [thin - 0.05, 0.9 * s]]),
        ],
        Emblem::Pelt => vec![raised(&hide_outline().iter().map(|[a, b]| [0.24 * s * b, 0.21 * s * a]).collect::<Vec<_>>())],
        Emblem::Dice => {
            let die = |x: f64, pips: &[[f64; 2]]| {
                let q = 0.62 * s;
                let holes: Vec<Manifold> =
                    pips.iter().map(|[a, b]| cyl_y(x + a * q, h / 2.0 + b * q, 0.2 * q, -t - 2.0, -t - 0.05, cfg.seg(16))).collect();
                diff(&rect(x - q, x + q, -q, q), &holes)
            };
            let mut out = vec![
                die(-1.7 * s, &[[-0.5, -0.5], [0.0, 0.0], [0.5, 0.5]]),
                die(1.7 * s, &[[-0.5, -0.5], [-0.5, 0.5], [0.5, -0.5], [0.5, 0.5]]),
                raised(&[[-0.65 * s, 0.0], [0.0, -s], [0.65 * s, 0.0], [0.0, s]]),
            ];
            out.extend([-1.0, 1.0].map(|e| disc(e * (w / 2.0 - rim - 0.9), s - 0.3, 0.5)));
            out
        }
    };
    let board = bx(-w / 2.0, w / 2.0, -t, 0.0, 0.0, h);
    let hollow = bx(-w / 2.0 + rim, w / 2.0 - rim, -5.0, 5.0, rim, h - rim);
    let frame = &bx(-w / 2.0, w / 2.0, -t - up, -t + 0.1, 0.0, h) - &hollow;
    // the joints between its planks, on the back too
    let joints = if cfg.fdm {
        Manifold::empty()
    } else {
        union(&[1.0, 2.0].map(|k| bx(-w, w, -t - 1.0, -t + 0.2, k * h / 3.0 - 0.15, k * h / 3.0 + 0.15)))
    };
    union(&[vec![&board - &joints, frame], picture].concat())
}

/// Railing from a to b (x, y) on a floor at z, h high: squared posts, a handrail, and crossed braces in every bay, which print
/// without support.
pub fn railing(cfg: &Cfg, a: [f64; 2], b: [f64; 2], z: f64, h: f64) -> Manifold {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    let bays = (l / (0.85 * h)).round().max(1.0) as usize;
    let (p, r, hr) = (cfg.pick(0.75, 0.85), cfg.r_haft(0.45), cfg.pick(0.6, 0.65));
    let xs: Vec<f64> = linspace(0.0, l, bays + 1).collect();
    let mut parts: Vec<Manifold> = xs.iter().map(|&x| bx(x - p, x + p, -p, p, z - 0.2, z + h)).collect();
    parts.push(bx(-p - 0.2, l + p + 0.2, -p - 0.2, p + 0.2, z + h - 2.0 * hr, z + h + 0.2));
    for q in xs.windows(2) {
        let (lo, hi) = (z + 0.4, z + h - hr);
        parts.push(rod(v(q[0], 0.0, lo), v(q[1], 0.0, hi), r, 12));
        parts.push(rod(v(q[1], 0.0, lo), v(q[0], 0.0, hi), r, 12));
    }
    union(&parts).rotate(0.0, 0.0, dy.atan2(dx).to_degrees()).translate(a[0], a[1], 0.0)
}

/// Plan of a river boat of length l and beam b, its rounded bow toward +X and a square stern, `off` inside its outline.
pub fn boat_plan(l: f64, b: f64, off: f64) -> Vec<[f64; 2]> {
    let (nose, half) = (0.55 * b, b / 2.0 - off);
    let mut side = vec![[-l / 2.0 + off, half - 0.07 * b], [-l / 2.0 + 0.3 * b, half]];
    side.extend((0..=12).map(|k| {
        let a = std::f64::consts::FRAC_PI_2 * (1.0 - k as f64 / 12.0);
        [l / 2.0 - nose + (nose - off) * a.cos(), half * a.sin()]
    }));
    let other: Vec<[f64; 2]> = side.iter().rev().skip(1).map(|&[x, y]| [x, -y]).collect();
    side.extend(other);
    side
}

/// Hull of such a boat as a solid from the bottom at z0 to the gunwale at z1; its sides flare. With `off` > 0 it is the hollow:
/// that far inside the outline and above the bottom, and open at the top.
pub fn boat_body(l: f64, b: f64, z0: f64, z1: f64, off: f64) -> Manifold {
    let plan = boat_plan(l, b, off);
    let mut pts: Vec<V3> = plan.iter().map(|p| v(0.94 * p[0], 0.8 * p[1], z0 + off)).collect();
    pts.extend(plan.iter().map(|p| v(p[0], p[1], z1)));
    if off > 0.0 {
        pts.extend(plan.iter().map(|p| v(p[0], p[1], z1 + 5.0)));
    }
    hull_points(&pts)
}

/// The plan of a boat as a solid from z0 to z1.
pub fn boat_slab(l: f64, b: f64, off: f64, z0: f64, z1: f64) -> Manifold {
    let mut plan = boat_plan(l, b, off);
    plan.reverse();
    Manifold::extrude(&section(&plan), z1 - z0).translate(0.0, 0.0, z0)
}

/// Balance on a foot, its beam along X, standing at the origin; 7 mm high.
pub fn scales(cfg: &Cfg) -> Manifold {
    let r = cfg.r_haft(0.45);
    let mut parts = vec![
        cyl(0.0, 0.0, 0.0, 1.5, 0.9, cfg.seg(24)),
        cyl(0.0, 0.0, 0.5, cfg.pick(0.55, 0.65), 6.0, 16),
        bx(-3.7, 3.7, -0.5, 0.5, 5.8, 6.9),
        sphere(0.75, 16).translate(0.0, 0.0, 7.0),
    ];
    for x in [-3.2, 3.2] {
        parts.push(rod(v(x, 0.0, 2.0), v(x, 0.0, 6.2), r, 12));
        parts.push(cone(x, 0.0, 1.2, 0.8, 1.8, 1.0, cfg.seg(24)));
        parts.push(cyl(x, 0.0, 2.1, 1.8, cfg.pick(0.6, 0.9), cfg.seg(24)));
    }
    // what is weighed
    parts.push(sphere(1.0, 16).scale(1.2, 1.0, 0.8).translate(3.2, 0.0, 3.0));
    union(&parts)
}

/// Flagpole at the origin, h high, with a pennant toward +X whose lower edge rises at 45 degrees.
pub fn pennant(cfg: &Cfg, h: f64) -> Manifold {
    let t = cfg.pick(0.4, 0.55);
    union(&[
        cone(0.0, 0.0, -0.3, 0.95, 0.65, h + 0.3, cfg.seg(16)),
        sphere(1.0, cfg.seg(16)).translate(0.0, 0.0, h),
        prism_on(&[[0.0, h - 8.0], [6.5, h - 1.5], [6.5, h - 0.8], [0.0, h - 0.8]], -t, t, AXZ, v(0.0, 0.0, 0.0)),
    ])
}

/// Goods rack of length l along X at the origin, 6 mm deep and 14 mm high, its back toward +Y, standing on z = 0: bales, wine
/// jars, crates and sacks on the ground, on the shelf and on top, in another order for every `first`.
pub fn rack(cfg: &Cfg, l: f64, first: usize) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let mut parts = vec![cabinet(cfg, -l / 2.0, l / 2.0, -3.0, 3.0, 0.0, 13.4, &[t, 7.0], "y1")];
    let bays = ((l - 2.0 * t - 0.4) / 6.2).floor().max(1.0) as usize;
    let wide = (l - 2.0 * t - 0.4) / bays as f64;
    for (level, z) in [t, 7.0, 13.4 + t].into_iter().enumerate() {
        for bay in 0..bays {
            let (x, y) = ((bay as f64 + 0.5) * wide - (l - 2.0 * t - 0.4) / 2.0, -0.5);
            let load = match (first + bay + 2 * level) % 4 {
                0 => bale(cfg, 5.0, 4.2, 4.2),
                1 => union(&[-1.45, 1.45].map(|e| jar(cfg, e, 0.0, 0.2, 1.3, 4.8, false))),
                2 => crate_box(cfg, 0.0, 0.0, 0.0, 4.0, 0.0),
                _ => union(&[sack(cfg, -0.4, 0.0, 0.1, 0.0, 4.4, 3.6, 2.4), sack(cfg, 0.4, 0.0, 2.2, 180.0, 4.2, 3.4, 2.2)]),
            };
            parts.push(load.translate(x, y, z - 0.1));
        }
    }
    union(&parts)
}

/// Casks lying in two tiers on a pair of rails, `n` below and one less above, their heads toward -Y; centered at the origin, on
/// z = 0. Each takes 6.2 mm in x; 9 mm deep, 12 mm high.
pub fn cask_tier(cfg: &Cfg, n: usize) -> Manifold {
    let (r, h, pitch) = (2.9, 8.6, 6.1);
    let lying = |x: f64, z: f64| barrel(cfg, 0.0, 0.0, 0.0, r, h).rotate(90.0, 0.0, 0.0).translate(x, h / 2.0, z);
    let mut parts: Vec<Manifold> = [-2.6, 2.6].map(|y| bx(-(n as f64) * pitch / 2.0, n as f64 * pitch / 2.0, y - 0.8, y + 0.8, 0.0, 1.8)).to_vec();
    parts.extend((0..n).map(|k| lying((k as f64 - (n as f64 - 1.0) / 2.0) * pitch, r + 0.8)));
    parts.extend((1..n).map(|k| lying((k as f64 - n as f64 / 2.0) * pitch, r + 0.8 + 5.1)));
    union(&parts)
}

/// Outline (x, z) of a hide, tail up: 9.6 mm wide, 12.7 high.
fn hide_outline() -> Vec<[f64; 2]> {
    let half = [
        [0.0, 6.0], [1.3, 6.3], [2.0, 4.6], [4.7, 5.9], [3.4, 2.4], [3.1, -1.6], [4.8, -5.7], [2.3, -4.6], [0.7, -5.2], [0.0, -6.4],
    ];
    let mut hide = half.to_vec();
    hide.extend(half[1..9].iter().rev().map(|&[x, z]| [-x, z]));
    hide
}

/// Hide stretched on a frame of four poles against a wall whose face is y = 0, its middle at the origin: 11 mm wide, 14.5 high.
pub fn stretched_hide(cfg: &Cfg) -> Manifold {
    let hide = hide_outline();
    let r = cfg.pick(0.6, 0.7);
    let mut parts = vec![prism_on(&hide, -cfg.pick(0.75, 1.0), 0.1, AXZ, v(0.0, 0.0, 0.0))];
    for s in [-1.0, 1.0] {
        parts.push(cyl(s * 5.0, -0.3, -7.2, r, 14.4, 12));
        parts.push(cyl_x(-0.3, s * 6.2, r, -5.8, 5.8, 12));
    }
    union(&parts)
}

/// Rope `r` thick from a post to a boat, hanging `sag` low in the middle.
pub fn mooring_line(cfg: &Cfg, a: [f64; 3], b: [f64; 3], sag: f64) -> Manifold {
    crate::kits::village_props::walks_rope(cfg, a, b, sag, cfg.r_haft(0.5), 2.5)
}

/// Trade sign on two posts in the ground at the origin: w x h, its lower edge at z, its face toward -Y.
pub fn standing_sign(cfg: &Cfg, w: f64, h: f64, z: f64, emblem: Emblem) -> Manifold {
    let mut parts = vec![trade_sign(cfg, w, h, emblem).translate(0.0, 0.0, z)];
    for x in [1.6 - w / 2.0, w / 2.0 - 1.6] {
        parts.push(bx(x - 0.9, x + 0.9, -0.2, 1.6, -1.0, z + h + 1.0));
        parts.push(bx(x - 1.3, x + 1.3, -0.6, 2.0, z + h + 0.8, z + h + 2.0));
    }
    union(&parts)
}

/// Capstan at the origin on z = 0, 8.6 mm high: a ribbed drum on a footplate with turns of rope round its waist (at z = 3 to 4.4,
/// 2.5 mm from the axis) and four bars through its head that reach `reach` out.
pub fn capstan(cfg: &Cfg, reach: f64) -> Manifold {
    let seg = cfg.seg(32);
    let mut parts = vec![
        cyl(0.0, 0.0, 0.0, 3.4, 0.9, seg),
        cone(0.0, 0.0, 0.8, 2.7, 2.0, 2.2, seg),
        cyl(0.0, 0.0, 2.9, 2.0, 1.8, seg),
        // the head widens at 45 degrees
        cone(0.0, 0.0, 4.6, 2.0, 2.8, 0.8, seg),
        cyl(0.0, 0.0, 5.3, 2.8, 2.3, seg),
        sphere(1.0, seg).scale(2.2, 2.2, 1.0).translate(0.0, 0.0, 7.6),
    ];
    for k in 0..6 {
        let rib = hull(&[bx(1.0, 3.0, -0.45, 0.45, 0.8, 1.0), bx(1.0, 2.3, -0.45, 0.45, 2.8, 3.0)]);
        parts.push(rib.rotate(0.0, 0.0, 60.0 * k as f64));
    }
    let r = cfg.pick(0.45, 0.55);
    parts.extend([3.2, 4.1].map(|z| crate::kits::village::torus(2.05, r, 12, seg).translate(0.0, 0.0, z)));
    let bar = cfg.pick(0.6, 0.7);
    for k in 0..4 {
        let a = std::f64::consts::FRAC_PI_2 * k as f64 + 0.6;
        parts.push(rod(v(0.0, 0.0, 6.4), v(reach * a.cos(), reach * a.sin(), 6.4), bar, 16));
    }
    union(&parts)
}

/// Trodden ground over [x0, x1, y0, y1], solid from z = 0 to about `z` and level along all four sides; wheel ruts run along Y at
/// the `ruts` (x).
pub fn trodden(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], z: f64, ruts: &[f64], seed: u64) -> Manifold {
    let (lumps, grit) = (Noise2::new(4.0, seed), Noise2::new(1.5, seed + 1));
    let step = cfg.vox(0.35);
    let grid = |a: f64, b: f64| linspace(a, b, ((b - a) / step).ceil() as usize + 1).collect::<Vec<f64>>();
    relief_slab(&grid(x0, x1), &grid(y0, y1), 0.0, |x, y| {
        let edge = ((x - x0).min(x1 - x).min(y - y0).min(y1 - y) / 1.6).clamp(0.0, 1.0);
        let rough = 0.3 * lumps.at(x + 80.0, y + 80.0) + cfg.pick(0.12, 0.0) * grit.at(x + 80.0, y + 80.0);
        let rut: f64 = ruts.iter().map(|r| bump((x - r - 0.3 * (0.3 * y).sin()) / 0.9)).sum();
        z + (rough.clamp(-0.35, 0.35) - 0.55 * rut) * edge
    })
}

/// Fence of withies woven round stakes, from a to b (x, y), z0 to z1; the stakes stand up to 2 mm higher.
pub fn woven_fence(cfg: &Cfg, a: [f64; 2], b: [f64; 2], z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    let r = cfg.pick(0.65, 0.75);
    let bays = (l / 3.0).round().max(2.0) as usize;
    let wide = l / bays as f64;
    let mut parts: Vec<Manifold> = (0..=bays)
        .map(|i| cyl(i as f64 * wide, 0.0, z0, cfg.pick(0.75, 0.85), z1 - z0 + rng.uniform(0.6, 2.0), cfg.seg(16)))
        .collect();
    let rows = ((z1 - z0 - r) / (1.7 * r)) as usize;
    for k in 0..rows {
        // no withy dips below z0
        let z = (z0 + r + k as f64 * 1.7 * r + rng.uniform(-0.08, 0.08)).max(z0 + r);
        let side = if k % 2 == 0 { 0.55 } else { -0.55 };
        let line: Vec<V3> = (0..=4 * bays)
            .map(|j| v(j as f64 * wide / 4.0, side * (std::f64::consts::PI * j as f64 / 4.0).cos(), z))
            .collect();
        parts.push(chain(&line, &[r], 12));
    }
    union(&parts).rotate(0.0, 0.0, dy.atan2(dx).to_degrees()).translate(a[0], a[1], 0.0)
}

/// Heron on both feet at the origin of k, looking to -Y, with a fish across its bill that is wider than its throat. 15.5 mm high,
/// from y = -6.5 to 5.
pub fn heron(cfg: &Cfg, k: &Local) -> Manifold {
    let thin = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.ell_r([0.0, 0.4, 7.2], [1.6, 3.0, 1.7], rot(-25.0, 0.0, 0.0)), 0.0),
        add(k.cone([0.0, 2.4, 6.2], [0.0, 4.4, 4.8], 0.95, 0.55), 0.4),
        add(k.vine(&[[0.0, -1.4, 8.2], [0.0, -3.0, 9.8], [0.0, -2.3, 11.6], [0.0, -1.2, 13.0], [0.0, -1.9, 14.4]], &[1.2, 0.8, 0.65, 0.65, 0.7]), 0.4),
        add(k.ell([0.0, -2.3, 14.6], [0.75, 1.2, 0.75]), 0.2),
        add(k.cone([0.0, -3.0, 14.6], [0.0, -6.0, 14.3], 0.5, thin), 0.1),
        add(k.cone([0.0, -1.6, 15.0], [0.0, 0.6, 14.7], thin, thin), 0.1),
        // the fish
        add(k.ell([0.0, -4.9, 14.3], [2.7, cfg.pick(0.65, 0.75), 1.0]), 0.05),
        add(k.cone([2.3, -4.9, 14.3], [3.7, -4.9, 15.2], thin, thin), 0.15),
        add(k.cone([2.3, -4.9, 14.3], [3.7, -4.9, 13.4], thin, thin), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.65 * s, 0.3, 6.4], [0.65 * s, 0.2, 0.2], 0.5, 0.5), 0.15));
        o.push(add(k.ell([0.65 * s, -0.4, 0.2], [0.5, 1.2, 0.5]), 0.1));
        o.push(add(k.ell_r([1.25 * s, 0.8, 7.2], [0.6, 2.5, 1.2], rot(-25.0, 0.0, 0.0)), 0.1));
        o.push(add(k.sphere([0.62 * s, -2.7, 14.85], cfg.pick(0.26, 0.35)), 0.02));
    }
    solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))
}

/// Woodpecker on the side of an upright log: the log's face passes through the origin of k and looks to -X; the bird hangs at it
/// by its feet, tail on the wood, its bill in a hole. From z = -2.7 to 4.9, 2.6 mm out.
pub fn woodpecker(cfg: &Cfg, k: &Local) -> Manifold {
    let thin = cfg.r_haft(0.4);
    let mut o = vec![
        add(k.cone([-1.15, 0.0, 0.0], [-1.2, 0.0, 2.1], 1.0, 0.9), 0.0),
        add(k.cone([-1.0, 0.0, -0.4], [0.1, 0.0, -2.2], 0.75, thin), 0.3),
        add(k.sphere([-1.1, 0.0, 3.3], 0.9), 0.3),
        add(k.cone([-0.5, 0.0, 3.4], [0.5, 0.0, 3.3], thin, thin), 0.1),
        add(k.cone([-1.2, 0.0, 3.9], [-2.0, 0.0, 4.4], 0.5, thin), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([-0.8, 0.45 * s, 0.4], [0.4, 0.45 * s, 0.6], thin, thin), 0.1));
        o.push(add(k.cone([-1.3, 0.7 * s, 1.8], [-1.0, 0.55 * s, -0.8], 0.6, thin), 0.1));
        o.push(add(k.sphere([-1.0, 0.8 * s, 3.5], cfg.pick(0.25, 0.32)), 0.02));
    }
    solid(Field::from_ops(&o, cfg.vox(0.09), 0.5))
}

/// Lantern that stands on a post or a table at the origin, 8.4 mm high: foot, glass between four bars (on resin), cap and ring.
pub fn standing_lantern(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(24);
    let r = cfg.r_haft(0.45);
    let mut parts = vec![
        cyl(0.0, 0.0, 0.0, 1.9, 0.9, s),
        cyl(0.0, 0.0, 0.8, 1.3, 3.8, s),
        // the cap widens at 45 degrees from the glass
        cone(0.0, 0.0, 3.9, 1.3, 2.0, 0.7, s),
        cone(0.0, 0.0, 4.5, 2.0, 0.8, 1.6, s),
        crate::kits::village::torus(0.95, r, 12, s).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, 7.0),
    ];
    if !cfg.fdm {
        parts.extend([45.0f64, 135.0, 225.0, 315.0].map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            cyl(1.35 * c, 1.35 * s, 0.8, r, 3.4, 12)
        }));
    }
    union(&parts)
}

/// Hides in a pile, n of them.
pub fn hides(cfg: &Cfg, n: usize) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let layers: Vec<Manifold> = (0..n)
        .map(|k| {
            let (z, turn) = (k as f64 * (t - 0.05), [0.0, 7.0, -6.0, 3.0][k % 4]);
            hull(&[bx(-3.6, 3.6, -1.8, 1.8, z, z + t), bx(-2.4, 2.4, -2.6, 2.6, z, z + t)]).rotate(0.0, 0.0, turn)
        })
        .collect();
    union(&layers)
}

/// Open ledger, its pages rising from the fold; about 5 x 3.4 mm, on z = 0.
pub fn ledger(cfg: &Cfg) -> Manifold {
    let page = [[0.0, 0.0], [2.5, 0.0], [2.5, 0.6], [1.0, 0.95], [0.0, 0.6]];
    let side = prism_on(&page, -1.7, 1.7, AXZ, v(0.0, 0.0, 0.0));
    let lines: Vec<Manifold> =
        if cfg.fdm { vec![] } else { [-0.9, 0.0, 0.9].map(|y| bx(0.6, 2.2, y - 0.12, y + 0.12, 0.55, 2.0)).to_vec() };
    let right = diff(&side, &lines);
    union(&[right.mirror([1.0, 0.0, 0.0]), right])
}

/// Tankard with a head of froth, its foot at `foot` in the frame k, its handle toward `side` (-1 or 1) in x.
pub fn tankard(cfg: &Cfg, k: &Local, foot: [f64; 3], side: f64) -> Vec<Op> {
    let [x, y, z] = foot;
    vec![
        add(k.disc([x, y, z], [x, y, z + 2.2], 1.0, 0.9, 0.1), 0.05),
        add(k.ell([x, y, z + 2.3], [0.95, 0.95, 0.5]), 0.05),
        add(k.sphere([x + 0.3 * side, y - 0.4, z + 2.6], 0.45), 0.08),
        add(Ring(k.p(x + 1.0 * side, y, z + 1.1), k.dir(0.0, 1.0, 0.0), 0.65, cfg.r_haft(0.42)), 0.05),
    ]
}

/// Face of an otter round the middle of its head, looking toward -Y: broad muzzle, nose, eyes and small ears.
fn otter_face(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.3, 1.25, 1.1]), 0.25),
        add(k.ell([0.0, -1.05, -0.3], [0.85, 0.65, 0.55]), 0.15),
        add(k.ell([0.0, -1.65, 0.0], [0.42, 0.32, 0.32]), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.58 * s, -1.0, 0.4], cfg.pick(0.32, 0.5)), 0.03));
        o.push(add(k.sphere([1.1 * s, 0.25, 0.65], cfg.r_feature(0.42)), 0.08));
    }
    if !cfg.fdm {
        // the smile
        o.push(sub(k.vine(&[[-0.6, -1.5, -0.45], [0.0, -1.75, -0.62], [0.6, -1.5, -0.45]], &[0.13; 3]), 0.03));
    }
    o
}

/// Otter that drifts on its back, feet first, and looks at its tankard. `c`: on the water, under its middle.
pub fn otter_afloat(cfg: &Cfg, c: V3) -> Vec<Op> {
    let k = Local::new(c, M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.2], [3.7, 1.6, 1.25]), 0.0),
        // tail, along the current
        add(k.vine(&[[3.0, 0.0, 0.2], [4.9, 0.35, 0.15], [6.6, -0.2, 0.2]], &[0.95, 0.75, 0.5]), 0.3),
        add(k.cone([-2.6, 0.0, 0.5], [-3.9, 0.0, 1.3], 1.15, 1.05), 0.3),
    ];
    // the head, lifted from the water, looks toward +x over the belly
    let turn = crate::geom::rot(0.0, 0.0, 90.0);
    o.extend(otter_face(cfg, &Local::new(k.p(-4.3, 0.0, 1.7), turn, 1.0)));
    o.extend(tankard(cfg, &k, [-0.2, 0.0, 1.2], 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[-2.4, 1.1 * s, 0.9], [-1.6, 1.45 * s, 1.7], [-0.6, 0.85 * s, 2.3]], &[0.6, 0.5, 0.5]), 0.1));
        // webbed hind feet, toes up
        o.push(add(k.cone([2.6, 0.9 * s, 0.5], [3.4, 1.0 * s, 1.3], 0.65, 0.5), 0.2));
        o.push(add(k.ell([3.6, 1.05 * s, 1.75], [0.45, 0.75, 0.8]), 0.1));
    }
    o
}

/// Otter on its hind legs with a tankard in both paws. `feet`: between them, on the ground.
pub fn otter_upright(cfg: &Cfg, feet: V3) -> Vec<Op> {
    let k = Local::new(feet, M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.7], [1.6, 1.45, 1.8]), 0.0),
        add(k.cone([0.0, 0.0, 2.0], [0.0, -0.1, 4.6], 1.4, 1.05), 0.4),
        // the tail lies on the ground
        add(k.vine(&[[0.4, 0.6, 0.8], [2.2, 0.5, 0.5], [4.4, -0.1, 0.4]], &[0.95, 0.75, 0.5]), 0.3),
    ];
    o.extend(otter_face(cfg, &Local::new(k.p(0.0, -0.3, 6.0), M3::ID, 1.0)));
    o.extend(tankard(cfg, &k, [0.0, -2.2, 1.9], 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.85 * s, -0.8, 0.25], [0.7, 1.15, 0.45]), 0.12));
        o.push(add(k.vine(&[[0.95 * s, -0.1, 4.3], [1.6 * s, -0.9, 3.4], [0.8 * s, -1.9, 3.2]], &[0.6, 0.5, 0.5]), 0.12));
    }
    o
}

/// Solid of a small sculpted part.
pub fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Wharf over a whole plate of nx x ny squares, on which a building stands: water, crib, planks, and at both ends the sockets for the
/// clips of the Wharf Segments. Its front lies in line with a wharf in the front row of squares, its back on the edge of the plate.
/// `posts` (x, y): mooring posts in the water, for their wakes.
pub fn quay(cfg: &Cfg, [nx, ny]: [usize; 2], posts: &[[f64; 2]], seed: u64, rng: &mut Rng) -> Manifold {
    let (nx, ny) = (nx as f64, ny as f64);
    let (x1, row) = (nx * G / 2.0 - 0.15, -(ny - 1.0) * G / 2.0);
    let (y0, y1) = (row - FRONT, ny * G / 2.0 - 0.2);
    let piles: Vec<[f64; 3]> = posts.iter().map(|&[x, y]| [x, y, 1.5]).collect();
    // cross logs 0.4 of a square apart
    let n = ((x1 - 2.0) / (0.4 * G)).floor() as i32;
    let heads: Vec<f64> = (-n..=n).map(|k| 0.4 * k as f64 * G).collect();
    // the face toward the land ends on the edge of the plate
    let land = crib_face(cfg, -x1, x1, &heads, rng).rotate(0.0, 0.0, 180.0).translate(0.0, y1, 0.0);
    let timber = union(&[
        crib_body([-x1, x1, y0, y1], [false, false, true, true]),
        crib_face(cfg, -x1, x1, &heads, rng).translate(0.0, y0, 0.0),
        &land ^ &bx(-x1, x1, y0, y1, 0.0, DECK),
        planks(cfg, -x1, x1, y0, y1, [true, false], rng),
    ]);
    let x = nx * G / 2.0;
    union(&[water(cfg, nx, ny, &piles, seed), diff(&timber, &[wharf_socket(cfg, [x, row + MID, 0.0]), wharf_socket(cfg, [-x, row + MID, 180.0])])])
}

/// Cutter for the clip of the Wharf Segments at the end (x, y, direction) of a deck.
pub fn wharf_socket(cfg: &Cfg, end: [f64; 3]) -> Manifold {
    let [depth, bar, r, reach] = JOINT;
    dogbone_socket(cfg, end, DECK, depth, bar, r, reach)
}

/// Every piece of a building is one body, and none cuts into another, at both print targets. (For the tests of the models.)
#[cfg(test)]
pub fn whole_and_fit(build: fn(&Cfg) -> crate::Result<crate::Built>) {
    for fdm in [false, true] {
        let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
        for (name, m) in &built.pieces {
            let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
            assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
        }
        let all: Vec<(&str, &Manifold)> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
        assert!(crate::check::overlaps(&all).is_empty(), "fdm {fdm}: {:?}", crate::check::overlaps(&all));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The birds are one body each and keep to the room their descriptions give.
    #[test]
    fn birds_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let k = Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0);
            for (name, m, low, high) in [
                ("heron", heron(cfg, &k), [-2.2, -6.7, -0.5], [4.4, 5.1, 15.8]),
                ("woodpecker", woodpecker(cfg, &k), [-2.7, -1.5, -2.9], [1.1, 1.5, 5.1]),
            ] {
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.6 && b[i + 3] < high[i] + 0.3), "{name}, fdm {fdm}: {b:.2?}");
            }
        }
    }

    /// Each part is one closed body of the expected height, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1518);
            let heads = [-G / 3.0, 0.0, G / 3.0];
            let faces = [
                ("front", vec![doorway(-5.0, 2.0, 12.0, 30.0, "right")]),
                ("back", vec![window(0.0, 14.0, 7.0, 8.0, true)]),
                ("left", vec![window(0.0, 14.0, 6.0, 8.0, false)]),
            ];
            let parts = [
                ("water", water(cfg, 1.0, 1.0, &[[-4.0, -6.0, 1.5]], 1), 0.0, WATER + 0.75),
                ("crib_face", crib_face(cfg, -END, END, &heads, rng), LOG0, DECK - PLANK_H),
                ("stair", stair(cfg, [-5.0, 5.0], 5.5, 2.8, 4, 3.6), 0.5, DECK - 2.4),
                ("bale", bale(cfg, 7.0, 5.0, 4.0), 0.0, 5.2),
                ("tapped_cask", tapped_cask(cfg, 2.6, 6.4), 0.0, 6.2),
                ("bank", bank(cfg, [-12.0, 12.0, -10.0, 10.0], 5.0, 8.0, 3), 0.0, 5.36),
                ("crib", crib(cfg, [-12.0, 14.0, -9.0, 9.0], [true, false, true, true], rng), 0.5, DECK),
                ("ring", log_walls(cfg, 34.0, 24.0, 35.0, None, &faces, rng), 0.0, 35.0),
                ("storey", log_walls(cfg, 34.0, 24.0, 35.0, Some(2.0), &faces, rng), 0.0, 35.0),
                ("scales sign", trade_sign(cfg, 13.0, 7.0, Emblem::Scales), 0.0, 7.0),
                ("bale sign", trade_sign(cfg, 13.0, 7.0, Emblem::Bale), 0.0, 7.0),
                ("boat sign", trade_sign(cfg, 13.0, 7.0, Emblem::Boat), 0.0, 7.0),
                ("dice sign", trade_sign(cfg, 18.0, 8.0, Emblem::Dice), 0.0, 8.0),
                ("pelt sign", trade_sign(cfg, 11.0, 6.4, Emblem::Pelt), 0.0, 6.4),
                ("hides", hides(cfg, 5), 0.0, 5.4),
                ("ledger", ledger(cfg), 0.0, 1.0),
                // from the ground up
                ("otter_upright", &sculpted(cfg, &otter_upright(cfg, v(0.0, 0.0, 0.0))) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 9.0), 0.0, 8.0),
                ("quay", quay(cfg, [2, 2], &[[-17.0, -19.3]], 1, rng), 0.0, DECK),
                ("railing", railing(cfg, [3.0, 2.0], [3.0, 30.0], 2.0, 9.0), 1.8, 11.2),
                ("boat_body", boat_body(60.0, 20.0, 0.5, 10.0, 0.0), 0.5, 10.0),
                ("boat shell", &boat_body(60.0, 20.0, 0.5, 10.0, 0.0) - &boat_body(60.0, 20.0, 0.5, 10.0, 1.3), 0.5, 10.0),
                ("boat_slab", boat_slab(60.0, 20.0, 1.0, 2.0, 5.0), 2.0, 5.0),
                ("scales", scales(cfg), 0.0, 7.8),
                ("pennant", pennant(cfg, 13.0), -0.3, 14.0),
                ("rack", rack(cfg, 19.0, 0), 0.0, 21.0),
                ("cask_tier", cask_tier(cfg, 3), 0.0, 12.2),
                ("stretched_hide", stretched_hide(cfg), -7.2, 7.3),
                ("standing_sign", standing_sign(cfg, 14.0, 7.6, 13.0, Emblem::Boat), -1.0, 22.6),
                ("capstan", capstan(cfg, 6.0), 0.0, 8.6),
                ("trodden", trodden(cfg, [-12.5, 12.5, -12.5, 12.5], 6.0, &[-5.0, 5.0], 5), 0.0, 6.36),
                ("woven_fence", woven_fence(cfg, [-10.0, 4.0], [12.0, -6.0], 0.8, 8.0, rng), 0.8, 10.0),
                ("standing_lantern", standing_lantern(cfg), 0.0, 8.5),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                assert_eq!(bodies, 1, "{name}, fdm {fdm}");
                assert!((b[2] - low).abs() < 0.01 && b[5] > low + 0.5 && b[5] < high + 0.01, "{name}, fdm {fdm}: {b:.2?}");
            }
        }
    }
}
