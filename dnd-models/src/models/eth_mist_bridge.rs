//! Mist Bridge (#1513), 3x1. Pieces: bridge, clip. Two flights of stone steps whose upper courses break up toward a middle
//! span of mist; railings of stone on the steps and of twisted mist over the span. A socket at each end takes the clip.
use crate::geom::{V3, linspace, v};
use crate::kits::eth::*;
use crate::kits::eth_house::{ashlar, star_disc, star_finial, steps, window};
use crate::kits::underdark::{Area, filled};
use crate::kits::village::{ccw, diff};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Func, Op, add};
use crate::{Built, Cfg, Manifold, Result};

/// Half size of the plate, less a hair.
const HX: f64 = 37.9;
const HY: f64 = 12.5;
/// Top of the landings at the ends and of the span.
const ZE: f64 = 5.0;
const ZD: f64 = 16.0;
/// Ends of a flight of steps, measured from the middle of the bridge.
const X0: f64 = 13.0;
const X1: f64 = 31.0;
/// Outer face of the parapets, middle line of the railings.
const YS: f64 = 11.8;
const YR: f64 = 11.3;
/// Newel posts at the foot and at the head of the steps; height of the railings.
const NF: f64 = 34.2;
const NH: f64 = 14.8;
const RAIL: f64 = 9.0;
/// Joint: depth, bar, radius and reach of the clip.
const JOINT: [f64; 4] = [3.0, 2.4, 2.2, 4.0];

/// Side view (x, z) of the parapet of the end at +x.
const PARAPET: [[f64; 2]; 7] = [[NH - 1.5, 1.0], [HX, 1.0], [HX, ZE], [NF + 1.1, ZE + 1.1], [X1 + 0.5, ZE + 1.9], [16.6, ZD + 1.2], [NH - 1.5, ZD + 1.2]];

/// Middle span: a ridge of mist with a pointed passage under it, level enough on top to stand on.
fn span(seed: u64) -> Op {
    let (n1, n2, w) = (Noise3::new(5.0, seed), Noise3::new(2.4, seed + 1), Noise3::new(8.0, seed + 2));
    let f = move |p: V3| {
        let [x, y, z] = p.0;
        // long streaks that dip toward the middle of the span
        let q = v(x * 0.45 + 2.0 * w.at(p), y * 0.6, z + 0.012 * x * x + 2.2 * w.at(v(z, x, y)));
        let b = 0.9 * n1.at(q).abs().powf(0.8) + 0.35 * n2.at(q).abs().powf(0.8);
        // it swells round the broken ends of the stone, and narrows a little toward the ground
        let swell = 0.7 * (-((x.abs() - 14.5) / 2.2).powi(2)).exp();
        let half = 9.4 + 1.7 * ((z - PH) / (ZD - PH)).clamp(0.0, 1.0) + swell + 0.9 * b;
        let side = (y.abs() - half) * 0.7;
        let top = z - (ZD - 0.75 + 0.6 * b);
        let ends = x.abs() - 17.0;
        let passage = ((ZD - 4.4 + 0.5 * b - z) * 0.9 - x.abs()) * 0.7;
        side.max(top).max(ends).max(passage).max(1.0 - z)
    };
    add(Func(f, v(-17.0, -HY, 1.0), v(17.0, HY, ZD + 1.0)), 0.5)
}

/// Rail or curb from p to q, half as wide as `hy` across and `hz` high from the line down.
fn bar(p: V3, q: V3, hy: f64, hz: f64) -> Manifold {
    let mut c = Vec::new();
    for e in [p, q] {
        for s in [-1.0, 1.0] {
            c.extend([v(e[0], e[1] + s * hy, e[2] - hz), v(e[0], e[1] + s * hy, e[2] - 0.35), v(e[0], e[1] + s * (hy - 0.35), e[2])]);
        }
    }
    hull(&c)
}

/// Newel post at (x, y) from z0 to z1 with a molded cap and a star.
fn newel(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let h = 1.1;
    let sq = |a: f64, b: f64, lo: f64, hi: f64| cyl(lo, hi - lo, a * 2f64.sqrt(), b * 2f64.sqrt(), 4).rotate(0.0, 0.0, 45.0).translate(x, y, 0.0);
    union(vec![
        sq(h, h, z0, z1),
        sq(h - 0.1, h + 0.2, z1 - 1.6, z1 - 1.2),
        sq(h + 0.2, h + 0.2, z1 - 1.21, z1 - 0.6),
        sq(h + 0.2, 0.7, z1 - 0.61, z1 + 0.3),
        star_finial(cfg, x, y, z1 + 0.2, cfg.pick(1.9, 2.1), 0.9),
    ])
}

/// The stone end at +x: landing, steps, parapets and railings. Its stars leave the clip room between them.
fn stone_end(cfg: &Cfg, rng: &mut Rng, first_mark: usize) -> Manifold {
    let mut out = vec![
        cuboid([X1 - 1.0, HX], [-YS, YS], [1.0, ZE]),
        cuboid([X0 + 0.4, X1], [-YS + 0.6, YS - 0.6], [1.0, ZE + 0.2]),
        // the flight is built rising toward +y
        steps(cfg, -10.6, 10.6, -X1, -X0, ZE, ZD, 5).rotate(0.0, 0.0, 90.0),
    ];
    for s in [-1.0, 1.0] {
        out.push(star_disc(cfg, 34.4, s * 8.2, ZE, 1.9, 0.35, false, 0.0));
    }
    // two parapets with ashlar, a sunk panel and a mark on the outer side
    let (mut cuts, mut marks) = (Vec::new(), Vec::new());
    for (i, s) in [-1.0f64, 1.0].into_iter().enumerate() {
        // local view of the side: x runs to the right for someone who looks at it
        let sx = -s;
        let put = |m: &Manifold| turn(m, if s < 0.0 { 0.0 } else { 180.0 });
        let view = shape(&ccw(&PARAPET.map(|[x, z]| [sx * x, z])));
        let u = sx * 19.0;
        let niche = pointed_shape(cfg, u, PH + 1.8, 5.0, 8.4, -4.0, 0.9, 0.0, None).translate(0.0, -YS, 0.0);
        let frame = window(cfg, u, PH + 1.8, 5.0, 8.4, 2.4, false, false, false).0.translate(0.0, -YS, 0.0);
        let len = HX - NH + 1.5;
        let blocks = ashlar(cfg, len, PH - 0.6, ZD + 1.2, rng, [3.0, 3.8], [4.6, 7.6], false, [0.12, 0.4]).translate(sx * (HX - len / 2.0), -YS, 0.0);
        let blocks = &blocks ^ &upright(&view, -HY - 1.0, -YS + 0.5);
        out.push(put(&upright(&view, -YS, -YS + 1.6)));
        out.push(put(&diff(&blocks, &[niche.clone(), frame.clone()])));
        // the frame stays below the slope of the steps
        out.push(put(&(&frame ^ &upright(&view, -HY - 1.0, 0.0))));
        cuts.push(put(&niche));
        marks.push(put(&mark(cfg, first_mark + i, 1.4, 0.2, 1.4).translate(u, -YS, PH + 5.4)));
    }
    let mut out = vec![diff(&union(out), &cuts)];
    out.extend(marks);
    // railings
    let r = cfg.pick(0.7, 0.85);
    for y in [-YR, YR] {
        out.extend([newel(cfg, NF, y, 1.5, ZE + RAIL + 1.6), newel(cfg, NH, y, ZD - 4.0, ZD + RAIL + 1.6)]);
        let (p, q) = (v(NF, y, ZE + RAIL), v(NH, y, ZD + RAIL));
        out.push(bar(p, q, cfg.pick(0.85, 0.95), 1.4));
        for t in linspace(0.0, 1.0, 7).skip(1).take(5) {
            let c = p + (q - p) * t;
            let foot = ZE + (ZD - ZE) * ((X1 - c[0]) / (X1 - X0)).clamp(0.0, 1.0) - 0.5;
            let top = c[2] - 0.8;
            out.push(cyl(foot, top - foot, r, r, 16).translate(c[0], y, 0.0));
            // knop
            let m = (foot + top) / 2.0 + 0.6;
            out.push(union(vec![cyl(m - 0.9, 0.9, r, r + 0.45, 16), cyl(m - 0.01, 0.9, r + 0.45, r, 16)]).translate(c[0], y, 0.0));
        }
    }
    out.extend(broken_edge(cfg, rng));
    union(out)
}

/// Blocks of uneven length at the head of the steps: paving in five rows and three courses on each side.
fn broken_edge(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let gap = cfg.pick(0.18, 0.28);
    let mut out = Vec::new();
    for k in 0..5 {
        let y = -10.3 + 4.12 * k as f64;
        let mut x = 16.0;
        let n = 1 + (k * 2 + 1) % 3;
        for i in 0..n {
            let l = if i == 0 { rng.uniform(4.2, 5.4) } else { rng.uniform(2.0, 2.8) };
            let sink = 0.12 * i as f64;
            out.push(cuboid([x - l + gap, x + 0.02], [y + gap, y + 4.12 - gap], [ZD - 3.4, ZD - sink]));
            // joined under the open joint
            out.push(cuboid([x - l, x + 0.1], [y, y + 4.12], [ZD - 3.2, ZD - 0.55]));
            x -= l;
        }
    }
    for s in [-1.0, 1.0] {
        for (k, l) in [(0, rng.uniform(1.2, 2.0)), (1, rng.uniform(2.4, 3.2)), (2, rng.uniform(3.6, 4.6))] {
            let z = ZD - 11.4 + 3.6 * k as f64;
            let (a, b) = (s * 8.0, s * (YS + 0.15));
            out.push(cuboid([X0 + 1.4 - l, X0 + 2.0], [a.min(b), a.max(b)], [z + gap, z + 3.6 - gap]));
        }
    }
    out
}

/// Railing over the span: two ribbons of mist wound round each other from newel to newel, on three stems.
fn mist_railing(cfg: &Cfg, y: f64) -> Vec<Manifold> {
    let r = cfg.pick(0.62, 0.75);
    let line = |x: f64| ZD + RAIL - 0.7 - 2.6 * (1.0 - (x / NH).powi(2));
    let mut out = Vec::new();
    for phase in [0.0, std::f64::consts::PI] {
        let pts: Vec<V3> = linspace(-NH, NH, 17)
            .map(|x| {
                let a = 2.0 * std::f64::consts::PI * x / 10.0 + phase;
                v(x, y + 0.45 * a.cos(), line(x) + 0.75 * a.sin())
            })
            .collect();
        out.push(wisp(cfg, &pts, r, r, 14));
    }
    for (x, d) in [(-8.0, 1.0), (0.2, -1.0), (8.2, -1.0)] {
        let top = line(x);
        let pts = [v(x - d, y - 0.4 * y.signum(), ZD - 1.6), v(x + 0.9 * d, y, ZD + 1.6), v(x - 0.7 * d, y, ZD + 3.8), v(x, y, top)];
        out.push(wisp(cfg, &pts, 1.05, 0.7, 14));
    }
    out
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1513;
    let mut rng = Rng::new(SEED);
    let mut ops = vec![span(SEED)];
    for (x, y, r, h) in [(-12.0, -10.4, 3.0, 3.6), (11.4, -10.6, 2.8, 2.8), (-11.0, 10.6, 2.8, 3.0), (12.4, 10.4, 3.0, 4.0)] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    let ends = [Area::Rect([X0, 40.0, -20.0, 20.0]), Area::Rect([-40.0, -X0, -20.0, 20.0])];
    let mut parts = vec![mist_plate(cfg, 3, 1, SEED, &ends, &[[0.0, -5.4, 5.0, 1.0], [0.6, 6.0, 4.6, -1.0]], ops, 0.3)?];
    parts.push(stone_end(cfg, &mut rng, 0));
    parts.push(turn(&stone_end(cfg, &mut rng, 1), 180.0));
    for y in [-YR, YR] {
        parts.extend(mist_railing(cfg, y));
    }
    // stepping stones that the mist still carries, the middle one with a star
    parts.push(star_disc(cfg, 0.0, 0.0, ZD, 3.8, 0.4, true, 0.0));
    parts.push(cyl(ZD - 3.0, 2.6, 3.0, 3.8, cfg.seg(48)));
    for (x, y, a, b, turned) in [(-5.6, 5.6, 1.9, 1.6, 14.0), (5.2, -6.0, 2.0, 1.5, -11.0), (-5.0, -6.4, 1.6, 1.4, -20.0), (5.8, 5.4, 1.7, 1.6, 24.0)] {
        parts.push(cuboid([-a, a], [-b, b], [ZD - 3.0, ZD - 0.05]).rotate(0.0, 0.0, turned).translate(x, y, 0.0));
    }
    parts.extend([
        curl(cfg, v(-10.4, -10.9, PH + 1.2), 5.6, 15.0, 0.95),
        curl(cfg, v(10.4, 10.9, PH + 1.4), 6.2, 190.0, 0.95),
    ]);
    let all = &union(parts) ^ &cuboid([-HX, HX], [-HY, HY], [0.0, 60.0]);
    let [depth, w, r, reach] = JOINT;
    let edge = HX + 0.2;
    let bridge = diff(&all, &[dogbone_socket(cfg, [edge, 0.0, 0.0], ZE, depth, w, r, reach), dogbone_socket(cfg, [-edge, 0.0, 180.0], ZE, depth, w, r, reach)]);
    // the clip lies across the left landing, clear of the stars
    let clip = dogbone_clip(cfg, -34.4, 0.0, ZE + 0.01, 90.0, depth, w, r, reach);
    filled(vec![("bridge", bridge), ("clip", clip)])
}
