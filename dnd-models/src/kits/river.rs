//! River Trading Post (#1518): flowing water, stone-filled log cribs, plank deck, stairs of baulks and cargo. (Rust only)
//!
//! What the pieces of the set share: the river runs along +X on every plate with its surface at `WATER`; decks lie at `DECK`,
//! the height of the Stone Quay and the Wooden Dock; the front of a wharf stands `FRONT` before the middle of its square.
use crate::geom::{linspace, v};
use crate::kits::coast::stone;
use crate::kits::village::{G, bx, cyl, diff, hull, prism, relief_slab, sphere, union};
use crate::noise::Noise2;
use crate::rng::Rng;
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
        bx(-0.8, 0.8, front - 1.0 - t, front - 1.0 + t, tap[2] + 1.1, tap[2] + 1.9),
        // what runs out
        cyl(0.0, tap[1], 0.0, cfg.pick(0.42, 0.5), tap[2], 16),
        sphere(1.0, cfg.seg(32)).scale(1.9, 1.4, 0.5).translate(0.3, tap[1] - 0.3, 0.0),
        sphere(1.0, cfg.seg(32)).scale(1.2, 1.0, 0.5).translate(1.7, tap[1] - 0.7, 0.0),
    ]);
    &union(&parts) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 40.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body of the expected height, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1518);
            let heads = [-G / 3.0, 0.0, G / 3.0];
            let parts = [
                ("water", water(cfg, 1.0, 1.0, &[[-4.0, -6.0, 1.5]], 1), 0.0, WATER + 0.75),
                ("crib_face", crib_face(cfg, -END, END, &heads, rng), LOG0, DECK - PLANK_H),
                ("stair", stair(cfg, [-5.0, 5.0], 5.5, 2.8, 4, 3.6), 0.5, DECK - 2.4),
                ("bale", bale(cfg, 7.0, 5.0, 4.0), 0.0, 5.2),
                ("tapped_cask", tapped_cask(cfg, 2.6, 6.4), 0.0, 6.2),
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
