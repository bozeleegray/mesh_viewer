//! River Sawmill (#1535), 3x2: an open saw floor on a stone-filled crib at the river. An undershot wheel, a separate piece that drops into its
//! bearings from above, turns a crank; the crank drives a sash with one upright blade, and a log on a carriage runs into it, cut to the middle. On
//! the left a ramp brings rafted logs up out of the river, drawn by a capstan; on the right a raft waits. The roof on six posts lifts off;
//! a 25 mm base stands on the saw floor beyond the end of the log. Pieces: mill, wheel, roof.
//!
//! A beaver has a bet with the sawyer which of them gets through the log first. The beaver is ahead.
use crate::geom::v;
use crate::kits::coast::{egg, gull};
use crate::kits::river::*;
use crate::kits::rustic_village::{notched_block, water_wheel};
use crate::kits::sewer::rat;
use crate::kits::swamp::{barrel, coil, mooring_post};
use crate::kits::underdark::filled;
use crate::kits::village::{T, arange, bx, cyl, cyl_x, cyl_y, diff, hull, prism, prism_on, rod, union};
use crate::kits::village_walls::{gable_roof, planks as boards, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LAND: f64 = 5.0;
/// Crib under the saw floor and the lower one behind the ramp: x0, x1, y0, y1.
const FLOOR: [f64; 4] = [-19.2, 36.6, -12.6, 24.0];
const YARD: [f64; 4] = [-36.8, -18.0, -2.0, 24.0];
/// Shed: middle, size, height of the plates.
const SX: f64 = 8.8;
const SY: f64 = 4.7;
const SW: f64 = 53.6;
const SD: f64 = 32.6;
const HEAD: f64 = DECK + 34.0;
/// Wheel: middle in x, height of the axle, radius of the rim (the floats reach 0.8 mm further), its two faces in y.
const WX: f64 = -3.0;
const AXLE: f64 = 19.0;
const R: f64 = 16.6;
const FACES: [f64; 2] = [-22.4, -15.8];
/// Bearing blocks outside and inside, in y; the axle of the wheel ends in the second one, where the shaft of the mill begins.
const OUTER: [f64; 2] = [-24.9, -23.1];
const INNER: [f64; 2] = [-15.1, -12.4];
/// Line of the saw in y; the log on it: radius, height of its axis, ends.
const SAW: f64 = 1.4;
const LOG_R: f64 = 3.2;
const LOG_Z: f64 = DECK + 6.0;
const LOG_X: [f64; 2] = [-18.8, 9.0];
/// Where the beaver is at work.
const BITE: f64 = -13.6;
/// Windows in the wall toward the land, in x.
const WINDOWS: [f64; 2] = [-11.0, 22.6];
/// Ramp: y and height at its foot and at its head.
const RAMP: [[f64; 2]; 2] = [[-24.6, 2.9], [-1.9, DECK]];

/// Log along X from x0 to x1 round (y, z): furrows in the bark, rings in the end grain.
fn trunk(cfg: &Cfg, [x0, x1]: [f64; 2], y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let body = cyl_x(y, z, r, x0, x1, cfg.seg(40));
    let mut cuts = Vec::new();
    let n = (r * 4.0).round() as usize;
    let g = cfg.pick(0.16, 0.24);
    for k in 0..n {
        let a = 360.0 / n as f64 * (k as f64 + rng.uniform(-0.2, 0.2));
        let (from, to) = (x0 + rng.uniform(0.6, 3.0), x1 - rng.uniform(0.6, 3.0));
        cuts.push(bx(from, to, -g, g, r - 0.3, r + 1.0).rotate(a, 0.0, 0.0).translate(0.0, y, z));
    }
    if !cfg.fdm {
        for q in [0.35, 0.68] {
            for (a, b) in [(x0 - 1.0, x0 + 0.2), (x1 - 0.2, x1 + 1.0)] {
                cuts.push(&cyl_x(y, z, q * r + 0.14, a, b, 32) - &cyl_x(y, z, q * r - 0.14, a - 1.0, b + 1.0, 32));
            }
        }
    }
    diff(&body, &cuts)
}

/// Height of the ramp at y.
fn ramp_z(y: f64) -> f64 {
    let [[y0, z0], [y1, z1]] = RAMP;
    z0 + (y - y0) * (z1 - z0) / (y1 - y0)
}

/// Three skids out of the river on sleepers, two logs on their way up, and the rope that draws them.
fn ramp(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [[y0, z0], [y1, z1]] = RAMP;
    let mut parts = Vec::new();
    for x in [-35.2, -29.2, -23.2] {
        parts.push(prism(&[[y0, 0.5], [y1 + 0.6, 0.5], [y1 + 0.6, z1], [y1, z1], [y0, z0]], x - 1.1, x + 1.1));
    }
    for y in [-23.0, -18.0, -13.0, -8.0, -4.0] {
        parts.push(bx(-36.6, -21.8, y - 1.0, y + 1.0, 0.5, ramp_z(y) - 1.2));
    }
    // a log lies on the skids with its axis at right angles above the point of contact
    let slope = ((z1 - z0) / (y1 - y0)).atan();
    let r = 2.2;
    let lie = |y: f64| [y - (r - 0.15) * slope.sin(), ramp_z(y) + (r - 0.15) * slope.cos()];
    let (low, high) = (lie(-19.6), lie(-7.6));
    parts.push(trunk(cfg, [-36.8, -21.8], low[0], low[1], r, rng));
    parts.push(trunk(cfg, [-36.4, -22.2], high[0], high[1], r, rng));
    // chocks below them
    for y in [-19.6, -7.6] {
        let c = y - 2.9;
        for x in [-35.2, -23.2] {
            parts.push(bx(x - 0.8, x + 0.8, c - 0.7, c + 0.7, ramp_z(c) - 1.0, ramp_z(c) + 1.3));
        }
    }
    // the capstan of the yard and its rope, looped round the upper log
    let cap = [-29.2, 8.6];
    parts.push(capstan(cfg, 5.6).translate(cap[0], cap[1], DECK - 0.05));
    parts.push(mooring_line(cfg, [cap[0], cap[1] - 2.2, DECK + 3.6], [cap[0], high[0] + 1.6, high[1] + 1.4], 0.4));
    parts.push(cyl_x(high[0], high[1], r + cfg.pick(0.4, 0.5), cap[0] - 0.7, cap[0] + 0.7, cfg.seg(40)));
    union(&parts)
}

/// Logs that wait behind the capstan, two and one.
fn waiting(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let r = 2.2;
    let z = DECK + r - 0.15;
    let mut parts = vec![
        trunk(cfg, [-36.0, -20.6], 17.4, z, r, rng),
        trunk(cfg, [-36.4, -21.0], 21.6, z, r, rng),
        trunk(cfg, [-35.6, -20.8], 19.5, z + 3.65, r, rng),
    ];
    // stakes that keep them from rolling
    for x in [-34.0, -23.0] {
        parts.push(bx(x - 0.8, x + 0.8, 14.0, 15.5, DECK - 0.2, DECK + 4.4));
    }
    union(&parts)
}

/// The two bearing blocks, open at the top, with footings in the river and on the front of the crib.
fn bearings(cfg: &Cfg) -> Manifold {
    let rn = 1.3 + cfg.pick(0.3, 0.4);
    let block = |[y0, y1]: [f64; 2]| {
        // built with the axle along X, then turned to run along Y
        notched_block(cfg, y0, y1, -2.6, 2.6, 0.5, AXLE + 2.4, AXLE, rn).rotate(0.0, 0.0, 90.0).translate(WX, 0.0, 0.0)
    };
    let mut parts = vec![block(OUTER), block(INNER)];
    // raking struts in the plane of the outer block
    for s in [-1.0, 1.0] {
        parts.push(hull(&[
            bx(WX + 7.0 * s - 1.0, WX + 7.0 * s + 1.0, OUTER[0], OUTER[1], 0.5, 1.5),
            bx(WX + 2.2 * s - 0.5, WX + 2.2 * s + 0.5, OUTER[0], OUTER[1], AXLE - 6.0, AXLE - 3.6),
        ]));
    }
    union(&parts)
}

/// Shaft, crank and connecting rod, the fixed frame, the sash that slides on it, and its blade.
fn saw(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let (z, top) = (DECK - 0.3, DECK + 25.6);
    // the rod runs on the river side of the frame
    let (disc, rod_y) = ([-9.4, -8.2], -7.3);
    let pin = [WX + 1.2, AXLE + 1.2];
    let mut parts = vec![
        cyl_y(WX, AXLE, 1.3, INNER[1] - 0.3, disc[0] + 0.2, seg),
        cyl_y(WX, AXLE, 1.9, INNER[1] - 0.1, INNER[1] + 0.9, seg),
        cyl_y(WX, AXLE, 2.5, disc[0], disc[1], seg),
        cyl_y(pin[0], pin[1], 0.8, disc[0] + 0.2, rod_y + 1.1, seg),
        rod(v(pin[0], rod_y, pin[1]), v(WX, rod_y, top), 0.9, 16),
        cyl_y(pin[0], pin[1], 1.5, rod_y - 0.7, rod_y + 0.7, seg),
        cyl_y(WX, top, 1.5, rod_y - 0.7, rod_y + 0.7, seg),
        // sash: head rail out to the rod, stiles down into the floor
        bx(WX - 1.0, WX + 1.0, rod_y - 0.8, SAW + 5.8, top - 1.2, top + 1.2),
    ];
    for s in [-1.0, 1.0] {
        let y = SAW + 4.8 * s;
        parts.push(bx(WX - 1.0, WX + 1.0, y - 0.9, y + 0.9, z, top + 1.2));
        // post of the frame behind it, with guides round the stile, and a brace downstream
        parts.push(bx(WX + 1.6, WX + 3.6, y - 1.0, y + 1.0, z, DECK + 30.0));
        for h in [12.0, 21.0, 28.0] {
            parts.push(bx(WX - 1.4, WX + 1.8, y + s * 0.8 - 0.6, y + s * 0.8 + 0.6, DECK + h - 0.8, DECK + h + 0.8));
        }
        parts.push(hull(&[bx(WX + 8.4, WX + 9.8, y - 0.8, y + 0.8, z, z + 0.6), bx(WX + 2.4, WX + 3.2, y - 0.8, y + 0.8, DECK + 17.0, DECK + 19.0)]));
    }
    parts.push(bx(WX + 1.6, WX + 3.6, SAW - 5.8, SAW + 5.8, DECK + 28.0, DECK + 30.0));
    // the blade, its teeth toward the log
    let t = cfg.pick(0.4, 0.5);
    parts.push(bx(WX - 0.7, WX + 0.9, SAW - t, SAW + t, z, top));
    let pitch = cfg.pick(1.3, 2.0);
    for h in arange(DECK + 1.0, top - 2.4, pitch) {
        parts.push(prism_on(&[[WX - 0.6, h], [WX - 1.5, h + 0.2], [WX - 0.6, h + 0.85 * pitch]], SAW - t, SAW + t, AXZ, v(0.0, 0.0, 0.0)));
    }
    union(&parts)
}

/// Carriage on its rails with the log: sawn from its right end to the blade, and gnawed round near the left one.
fn carriage(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1] = LOG_X;
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        let y = SAW + 2.7 * s;
        parts.push(bx(x0 - 0.1, x1 + 0.2, y - 0.8, y + 0.8, DECK - 0.1, DECK + 0.7));
        parts.push(bx(x0 + 0.4, x1 - 0.3, y - 0.6, y + 0.6, DECK + 1.3, DECK + 2.6));
        for x in [-17.4, -9.6, -6.0, 1.6, 7.6] {
            parts.push(cyl_y(x, DECK + 1.2, 0.8, y - 0.7, y + 0.7, 20));
        }
    }
    // bolsters under the log, iron dogs that hold it
    for x in [-17.4, -9.6, 1.6, 7.6] {
        parts.push(bx(x - 0.9, x + 0.9, SAW - 3.8, SAW + 3.8, DECK + 2.2, LOG_Z - LOG_R + 0.4));
        for s in [-1.0, 1.0] {
            parts.push(bx(x - 0.5, x + 0.5, SAW + s * 3.1 - 0.5, SAW + s * 3.1 + 0.5, DECK + 2.4, LOG_Z + 0.6));
        }
    }
    let log = trunk(cfg, LOG_X, SAW, LOG_Z, LOG_R, rng);
    // one slab is off already: the side toward the river is flat
    let log = &log ^ &bx(-40.0, 40.0, SAW - 2.6, SAW + 9.0, 0.0, 60.0);
    // the beaver's cut: two cones that meet at a neck, with the marks of its teeth
    let (neck, wide, seg) = (cfg.pick(1.1, 1.3), LOG_R + 1.2, 11);
    let disc = |x: f64, r: f64| cyl_x(SAW, LOG_Z, r, x - 0.01, x + 0.01, seg);
    let stub = |s: f64| hull(&[disc(BITE, neck), disc(BITE + 3.0 * s, wide)]);
    let gap = &cyl_x(SAW, LOG_Z, wide + 1.0, BITE - 2.9, BITE + 2.9, 40) - &union(&[stub(-1.0), stub(1.0), cyl_x(SAW, LOG_Z, neck, BITE - 0.5, BITE + 0.5, seg)]);
    // the kerf, wider than the blade, begins at its teeth
    let k = cfg.pick(0.65, 0.8);
    let kerf = bx(WX - 1.1, x1 + 1.0, SAW - k, SAW + k, LOG_Z - LOG_R - 0.1, LOG_Z + LOG_R + 1.0);
    parts.push(diff(&log, &[gap, kerf]));
    union(&parts)
}

/// Beaver upright at the origin, facing -Y: 8 mm high, its front teeth 3 mm before the origin at a height of 5.6 mm.
fn beaver(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, v(c[0], c[1], c[2]), v(r[0], r[1], r[2]));
    let mut parts = vec![
        e([0.0, 0.0, 2.8], [2.1, 1.9, 3.0]),
        e([0.0, -0.7, 6.4], [1.5, 1.5, 1.35]),
        e([0.0, -1.8, 6.1], [0.95, 1.0, 0.8]),
        e([0.0, -2.7, 6.5], [0.45, 0.4, 0.35]),
        // front teeth
        bx(-0.5, 0.5, -3.2, -2.0, 5.0, cfg.pick(5.8, 6.0)),
    ];
    for s in [-1.0, 1.0] {
        parts.push(e([1.15 * s, -0.2, 7.5], [0.5, 0.45, 0.5]));
        parts.push(e([0.75 * s, -1.75, 7.1], [0.38, 0.38, 0.4]));
        parts.push(e([1.2 * s, -0.9, 0.3], [0.85, 1.5, 0.6]));
        // forepaws on the wood
        parts.push(hull(&[e([1.5 * s, -0.8, 4.4], [0.7, 0.7, 0.7]), e([1.3 * s, -2.8, 4.6], [0.55, 0.55, 0.5])]));
    }
    // flat tail on the floor, with its scales
    let tail = hull(&[e([0.0, 1.4, 0.4], [0.9, 0.6, 0.5]), e([0.0, 3.6, 0.3], [1.5, 1.6, 0.45]), e([0.0, 4.6, 0.3], [1.2, 1.2, 0.4])]);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        for k in 0..4 {
            for a in [-45.0, 45.0] {
                cuts.push(bx(-3.0, 3.0, -0.12, 0.12, 0.55, 2.0).rotate(0.0, 0.0, a).translate(0.0, 2.6 + 0.8 * k as f64, 0.0));
            }
        }
    }
    parts.push(diff(&tail, &cuts));
    &union(&parts) ^ &bx(-9.0, 9.0, -9.0, 9.0, -0.3, 20.0)
}

/// Six posts with knees under a frame that takes the lip of the roof, and the boarded side toward the land.
fn shed(cfg: &Cfg) -> Manifold {
    let p = 1.3;
    let frame = shell(SW, SD, HEAD - DECK, T, -1.0, 0.0).translate(SX, SY, DECK);
    let mut parts = vec![&frame ^ &bx(-60.0, 60.0, -30.0, 30.0, HEAD - 3.4, HEAD)];
    let b = cfg.pick(0.75, 0.85);
    let half = SW / 2.0 - p;
    for sx in [-1.0, 0.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (SX + sx * half, SY + sy * (SD / 2.0 - p));
            parts.push(bx(x - p, x + p, y - p, y + p, DECK - 1.0, HEAD - 1.0));
            parts.push(bx(x - p - 0.3, x + p + 0.3, y - p - 0.3, y + p + 0.3, DECK - 0.5, DECK + 1.4));
            let mut knee = |ux: f64, uy: f64| {
                let at = |d: f64, z: f64| bx(x + ux * d - b, x + ux * d + b, y + uy * d - b, y + uy * d + b, z, z + 0.5);
                parts.push(hull(&[at(0.4, HEAD - 10.6), at(0.4, HEAD - 9.0), at(6.4, HEAD - 3.5), at(7.6, HEAD - 3.5)]));
            };
            if sx == 0.0 {
                knee(1.0, 0.0);
                knee(-1.0, 0.0);
            } else {
                knee(-sx, 0.0);
                knee(0.0, -sy);
            }
        }
    }
    // boards on both faces of the wall behind, a rail inside and battens outside
    let y = SY + SD / 2.0 - p;
    let (x0, x1, z1) = (SX - half, SX + half, HEAD - 3.3);
    let face = boards(x0, x1, DECK - 0.1, z1, -0.8, 0.1, true, 2.9, 0.3);
    let both = (&face + &face.mirror([0.0, 1.0, 0.0])).translate(0.0, y, 0.0);
    let window = |x: f64| bx(x - 4.0, x + 4.0, y - 5.0, y + 5.0, DECK + 14.0, DECK + 23.0);
    let holes = WINDOWS.map(window);
    parts.push(diff(&both, &holes));
    for h in [6.0, 26.0] {
        parts.push(bx(x0, x1, y - 1.3, y + 1.3, DECK + h, DECK + h + 1.6));
    }
    for hole in WINDOWS {
        let ring = &bx(hole - 5.2, hole + 5.2, y - 1.2, y + 1.2, DECK + 12.8, DECK + 24.2) - &window(hole);
        parts.push(ring);
        parts.push(bx(hole - 0.5, hole + 0.5, y - 0.5, y + 0.5, DECK + 13.8, DECK + 23.2));
        parts.push(bx(hole - 4.2, hole + 4.2, y - 0.5, y + 0.5, DECK + 18.0, DECK + 19.0));
    }
    union(&parts)
}

/// A long saw for two men on the wall whose face is y = 0, its middle at the origin, teeth down.
fn long_saw(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let mut poly = vec![[8.0, -0.6], [8.0, 0.8], [0.0, 1.6], [-8.0, 0.8], [-8.0, -0.6]];
    let n = cfg.choose(12, 8);
    for k in 0..n {
        let w = 16.0 / n as f64;
        let x = -8.0 + k as f64 * w;
        poly.push([x + w / 2.0, -1.5]);
        poly.push([x + w, -0.6]);
    }
    poly.pop();
    let mut parts = vec![prism_on(&poly, -t, 0.1, AXZ, v(0.0, 0.0, 0.0))];
    parts.extend([-7.4, 7.4].map(|x| cyl(x, -t / 2.0 - 0.1, -0.4, cfg.pick(0.6, 0.7), 3.8, 12)));
    union(&parts)
}

/// Sawn boards in layers along X with sticks between them, on z = 0: `l` long, `w` deep.
fn lumber(cfg: &Cfg, l: f64, w: f64, layers: usize) -> Manifold {
    let gap = cfg.pick(0.45, 0.7);
    let n = ((w + gap) / (2.0 + gap)).floor() as usize;
    let wide = (w + gap) / n as f64;
    let xs = [1.6, l / 2.0, l - 1.6];
    let mut parts: Vec<Manifold> = xs.map(|x| bx(x - 0.9, x + 0.9, -0.2, w + 0.2, -0.2, 0.9)).to_vec();
    for k in 0..layers {
        let z = 0.8 + 2.0 * k as f64;
        for i in 0..n {
            let (a, off) = (i as f64 * wide, [0.0, 0.8, 0.4][(i + 2 * k) % 3]);
            parts.push(bx(off, l - 0.8 + off, a, a + wide - gap, z, z + 1.2));
        }
        if k + 1 < layers {
            parts.extend(xs.map(|x| bx(x - 0.7, x + 0.7, -0.1, w + 0.1, z + 1.1, z + 2.1)));
        }
    }
    union(&parts)
}

/// What lies on the saw floor and hangs on its wall; the middle of the right half stays free.
fn goods(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let face = SY + SD / 2.0 - 1.3 - 0.75;
    let z = DECK;
    let mut parts = vec![
        long_saw(cfg).scale(0.75, 1.0, 1.0).translate(0.4, face, z + 21.6),
        lumber(cfg, 23.0, 2.1, 4).translate(10.0, 16.1, z),
        barrel(cfg, 0.6, 15.4, z - 0.1, 2.3, 5.4),
        rat(cfg, 5.4, 13.6, z, 200.0, 0.85),
        // sign on the plate toward the river
        saw_sign(cfg).translate(21.0, SY - SD / 2.0 + 0.1, HEAD - 6.9),
    ];
    // sawdust under the blade, on both sides of the rails
    for (x, y, r) in [(-2.4, -2.2, 1.7), (-0.4, -2.6, 1.3), (0.2, 5.2, 1.6), (4.0, 5.6, 1.2)] {
        parts.push(egg(cfg, v(x, y, z), v(1.3 * r, r, 0.6 * r)));
    }
    // chips round the beaver, big ones
    for k in 0..12 {
        let (a, d) = (k as f64 * 0.62 - 0.4, rng.uniform(2.6, 4.6));
        let (x, y) = (BITE + d * a.cos(), 6.8 + 0.8 * d * a.sin());
        if y > 4.8 {
            let s = cfg.pick(0.7, 0.9);
            parts.push(bx(-s, s, -0.7 * s, 0.7 * s, -0.4, 0.6 * s).rotate(0.0, rng.uniform(-14.0, 14.0), rng.uniform(0.0, 180.0)).translate(x, y, z));
        }
    }
    // it stands on a heap of them
    parts.push(egg(cfg, v(BITE, 6.0, z - 0.2), v(3.0, 2.6, 1.0)));
    parts.push(beaver(cfg).translate(BITE, SAW + 1.0 + 3.1, LOG_Z - 5.6));
    union(&parts)
}

/// Board with a saw blade in relief; its lower edge at z = 0, its back at y = 0.
fn saw_sign(cfg: &Cfg) -> Manifold {
    let (w, h, t, up) = (15.0, 6.6, cfg.pick(1.1, 1.3), cfg.pick(0.45, 0.6));
    let rim = cfg.pick(0.8, 1.1);
    let frame = &bx(-w / 2.0, w / 2.0, -t - up, -t + 0.1, 0.0, h) - &bx(-w / 2.0 + rim, w / 2.0 - rim, -9.0, 9.0, rim, h - rim);
    let mut blade = vec![[4.6, 2.7], [4.6, 3.7], [-3.0, 4.6], [-4.6, 3.6], [-4.6, 2.7]];
    let n = cfg.choose(8, 5);
    let pitch = 9.2 / n as f64;
    for k in 0..n {
        let x = -4.6 + k as f64 * pitch;
        blade.push([x + pitch / 2.0, 1.7]);
        blade.push([x + pitch, 2.7]);
    }
    blade.pop();
    union(&[bx(-w / 2.0, w / 2.0, -t, 0.0, 0.0, h), frame, prism_on(&blade, -t - up, -t + 0.1, AXZ, v(0.0, 0.0, 0.0))])
}

/// Raft that waits below the mill: five logs under two poles, tied to a post.
fn raft(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (y0, r) = (-23.4, 1.35);
    let mut parts = Vec::new();
    for k in 0..4 {
        let (a, b) = (rng.uniform(0.0, 1.4), rng.uniform(0.0, 1.4));
        parts.push(trunk(cfg, [17.0 + a, 36.4 - b], y0 + 2.5 * k as f64, WATER + 0.5, r, rng));
    }
    for x in [20.6, 32.6] {
        parts.push(cyl(0.0, 0.0, 0.0, cfg.pick(0.65, 0.75), 9.6, 16).rotate(-90.0, 0.0, 0.0).translate(x, y0 - 1.0, WATER + 1.9));
    }
    parts.push(coil(cfg, 26.6, y0 + 3.8, WATER + 1.4, 2.2, 2));
    parts.push(mooring_post(cfg, 34.6, -14.6, DECK + 4.6));
    parts.push(mooring_line(cfg, [34.2, -15.8, DECK - 0.6], [32.6, y0 + 6.6, WATER + 2.2], 1.0));
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1535);
    let rng = &mut rng;
    // the wheel dips into a trench in the water that leaves 1.1 mm of the plate
    let trench = cyl_y(WX, AXLE, R + 1.3, FACES[0] - 0.5, FACES[1] + 0.5, cfg.seg(128));
    let river = water(cfg, 3.0, 2.0, &[[WX, (OUTER[0] + OUTER[1]) / 2.0, 2.2], [34.6, -14.6, 1.6]], 1535);
    let mill = union(&[
        &river - &trench,
        bank(cfg, [-37.9, 37.9, -10.0, 25.2], LAND, 9.0, 1535),
        crib(cfg, FLOOR, [true; 4], rng),
        crib(cfg, YARD, [true, false, true, true], rng),
        planks(cfg, FLOOR[0], FLOOR[1], FLOOR[2], FLOOR[3], [true, true], rng),
        planks(cfg, YARD[0], FLOOR[0] - 0.2, YARD[2], YARD[3], [false, true], rng),
        ramp(cfg, rng),
        waiting(cfg, rng),
        bearings(cfg),
        saw(cfg),
        carriage(cfg, rng),
        shed(cfg),
        goods(cfg, rng),
        raft(cfg, rng),
    ]);
    // built with its axle along X, then turned to run along Y
    let wheel = water_wheel(cfg, FACES[0], FACES[1], AXLE, R, [OUTER[0] + 0.1, INNER[1] - 0.6]).rotate(0.0, 0.0, 90.0).translate(WX, 0.0, 0.0);
    let (roof, info) = gable_roof(cfg, SW, SD, HEAD, rng, 45.0, "shingle", 1.6, 1.4, T, "plank", None, None, 2.8, Some(3.8));
    let roof = &roof + &gull(cfg).translate(-14.0, 0.0, info.ridge_top + 1.75);
    filled(vec![("mill", mill), ("wheel", wheel), ("roof", roof.translate(SX, SY, 0.0))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The wheel turns clear of the plate, the ramp, the raft, the crib and its bearings, and lifts out before the eave.
    #[test]
    fn the_wheel_has_room() {
        let reach = (R + 0.8).hypot(0.6);
        assert!(AXLE - reach >= 1.1 + 0.4);
        assert!(WX - reach > -21.8 + 0.4 && WX + reach < 17.0);
        assert!(FACES[0] - 0.4 - OUTER[1] >= 0.2 && INNER[0] - FACES[1] - 0.4 >= 0.2);
        assert!(FACES[1] + 0.4 < SY - SD / 2.0 - 1.6);
    }

    /// A 25 mm base stands on the saw floor beyond the log, clear of the posts and the lumber.
    #[test]
    fn a_base_fits() {
        let c = [22.0, 3.0];
        assert!(c[0] - 12.5 >= LOG_X[1] + 0.2);
        let (px, py) = (SX + SW / 2.0 - 2.9, SD / 2.0 - 2.9);
        for [x, y] in [[px, SY + py], [px, SY - py], [SX + 1.6, SY - py]] {
            assert!((c[0] - x).hypot(c[1] - y) >= 12.5, "{x} {y}");
        }
        assert!(c[1] + 12.5 <= 15.9 && c[0] + 12.5 <= FLOOR[1]);
        assert!(HEAD - 3.4 - DECK >= 30.0);
        // the roof stays on the plate
        assert!(SX + SW / 2.0 + 1.4 <= 37.9 && SY + SD / 2.0 + 1.6 <= 25.2);
    }
}
