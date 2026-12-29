//! Silk Spinner (#1831), drow, Medium NPC, 25 mm base: he draws the thread straight from the spider and has eyes only for the
//! spindle. The spider is patient. It has passed the time by spinning his legs in.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::{brows, combed};
use crate::kits::desert_folk::sash;
use crate::kits::drow_folk::{spun, tame_spider};
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::fungus::toadstool;
use crate::kits::temple_folk::bare_arm;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const ROCK: f64 = 0.7;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.3, 4.0);

// ---------------------------------------------------------------- frames

/// Where he stands, turned a little to the spider.
fn stand() -> Local {
    Local(at(-2.2, 1.9, ROCK), rot(0.0, 0.0, 14.0), 1.0)
}
/// Trunk from the pelvis up; shoulders at z = 6.8.
fn trunk() -> Local {
    Local(stand().p(0.0, 0.0, 9.2), stand().r * rot(-3.0, 4.0, 0.0), 1.0)
}
/// Eyes up on the spindle.
fn head_frame() -> Local {
    Local(trunk().p(0.05, -0.25, 11.0), rot(0.0, 0.0, 40.0) * rot(-17.0, -4.0, 0.0), 1.0)
}
/// The ledge of the spider, which turns its back on him.
fn spider_frame() -> Local {
    Local(at(4.7, -5.1, ROCK + 1.5), rot(0.0, 0.0, 38.0), 0.85)
}
/// Where the thread leaves the spider, runs through his right hand, and reaches the spindle.
fn thread_line() -> [V3; 3] {
    let (h, d) = spindle();
    [spider_frame().p(0.0, 3.5, 2.65), at(1.7, -3.7, 13.0), h + d * 3.3 + v(0.0, -0.8, 0.0)]
}
/// Left hand on the foot of the spindle, and the way that points.
fn spindle() -> (V3, V3) {
    (at(3.6, -1.6, 21.0), v(0.12, -0.12, 1.0).unit())
}

// ---------------------------------------------------------------- base

/// Cave floor: worn rock with a drip hollow.
fn floor(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1831), Noise2::new(0.8, 1832));
    let fine = cfg.pick(0.1, 0.03);
    ground(base_dims(DIAM).2, 1.6, move |x, y| {
        // broken into flat ledges
        let h = 0.45 * big.at(x, y);
        ROCK + 0.6 * h + 0.18 * (h * 9.0).sin() * 0.5 + fine * small.at(x, y)
    })
}

/// The spider's ledge with its cushion, a bowl of moths, cocoons, toadstools.
fn cave(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    o.push(add(boulder(at(5.0, -5.4, ROCK - 0.2), v(5.2, 4.8, 1.65), rot(0.0, 0.0, 24.0), 1831), 0.15));
    o.push(add(Disc(at(4.9, -5.3, 0.0), at(4.9, -5.3, ROCK + 1.5), 4.1, 0.5), 0.5));
    o.push(add(boulder(at(8.2, -2.2, ROCK + 0.2), v(2.0, 2.3, 1.5), rot(6.0, 0.0, 70.0), 1833), 0.2));
    // cocoons stand at the back like bobbins on a shelf
    for (i, (x, y, r, h)) in [(-8.3, -1.2, 1.55, 2.3), (-7.6, -4.9, 1.45, 1.95), (-8.0, 2.7, 1.35, 2.7), (6.6, 6.2, 1.7, 2.5), (3.7, 8.2, 1.4, 1.9)].into_iter().enumerate() {
        let c = at(x, y, ROCK - 0.15 + 0.88 * h);
        o.push(add(spun(cfg, c, v(r, r, h), rot(5.0 - 4.0 * i as f64, 7.0 - 3.0 * i as f64, 40.0 * i as f64), i as f64), 0.15));
        if i == 0 {
            // reeled off: its loose end lies on the floor
            let t = cfg.pick(0.27, 0.42);
            let e = |a: f64, b: f64| at(x + a, y + b, ROCK + 0.12);
            o.push(add(curve(&[c + v(1.2, -0.7, 0.3), e(2.1, -1.4), e(2.9, -2.8), e(1.9, -4.1), e(2.9, -5.2)], &[t]), 0.08));
        }
    }
    // moths in a bowl: wages
    let b = Local(at(-1.2, -8.7, ROCK - 0.1), M3::ID, 1.0);
    o.push(add(b.disc([0.0, 0.0, 0.0], [0.0, 0.0, 1.25], 0.85, 1.6, 0.15), 0.06));
    o.push(sub(b.ell([0.0, 0.0, 1.5], [1.25, 1.25, 0.8]), 0.06));
    o.push(add(hoop(b.p(0.0, 0.0, 1.2), UP, 1.45, cfg.pick(0.27, 0.4)), 0.05));
    for (x, y, a) in [(-0.35, 0.2, 20.0), (0.45, -0.3, 130.0)] {
        let m = Local(b.p(x, y, 1.15), rot(12.0, 0.0, a), 1.0);
        o.push(add(m.ell([0.0, 0.0, 0.1], [cfg.pick(0.27, 0.36), 0.62, 0.32]), 0.05));
        for s in SIDES {
            o.push(add(m.ell_r([0.5 * s, 0.15, 0.25], [0.55, 0.45, cfg.pick(0.24, 0.34)], rot(0.0, -18.0 * s, 20.0 * s)), 0.05));
        }
    }
    for (x, y, r, len, seed) in [(9.4, 2.0, 1.2, 2.2, 1), (8.3, 3.6, 0.85, 1.5, 2), (-4.9, 8.2, 1.3, 2.6, 3), (-6.4, 7.0, 0.85, 1.4, 4)] {
        toadstool(cfg, at(x, y, ROCK - 0.1), UP, r, len, seed, &mut o);
    }
    o
}

// ---------------------------------------------------------------- silk

fn silk(cfg: &Cfg) -> Vec<Op> {
    let t = cfg.pick(0.3, 0.46);
    let [a, b, c] = thread_line();
    let mut o = vec![add(Cone(a, b, t, t), 0.05), add(Cone(b, c, t, t), 0.05)];
    // spindle: shaft, whorl, the cop of thread
    let (h, d) = spindle();
    let r = cfg.r_haft(0.42);
    o.push(add(Cone(h - d * 1.9, h + d * 6.0, r, cfg.pick(0.32, 0.46)), 0.05));
    o.push(add(Disc(h + d * 1.35, h + d * 1.95, 1.35, 0.15), 0.06));
    o.push(add(Ellipsoid(h + d * 3.4, v(1.15, 1.15, 1.55), basis(d, UP + v(1.0, 0.0, 0.0))), 0.06));
    let n = cfg.choose(7, 4);
    for i in 0..n {
        // the thread crosses over itself
        let u = 2.0 * (i as f64 + 0.5) / n as f64 - 1.0;
        let tilt = v(0.35, 0.2, 0.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
        o.push(add(hoop(h + d * (3.4 + 1.2 * u), d + tilt, 1.12 * (1.0 - 0.62 * u * u).sqrt(), cfg.pick(0.19, 0.3)), 0.05));
    }
    o.push(add(Sphere(h + d * 6.0, cfg.pick(0.44, 0.52)), 0.05));

    // what the spider has done meanwhile: turn upon turn round his robe
    let g = robe();
    for (i, z) in cfg.choose(vec![1.5, 2.2, 2.9, 3.6, 4.3, 5.0], vec![1.8, 3.1, 4.4]).into_iter().enumerate() {
        let s = if i % 2 == 0 { 0.5 } else { -0.5 };
        let line: Vec<V3> = linspace(0.0, 360.0, 33).map(|a| g.on(a, z + s * (a.to_radians() + 0.4 * i as f64).sin(), 0.05).0).collect();
        o.push(add(curve(&line, &[cfg.pick(0.27, 0.42)]), 0.05));
    }
    // and the end of it, on the raised foot of the spider
    let foot = spider_frame().p(1.9, -4.0, 1.7);
    let p = g.on(18.0, 3.6, 0.0).0;
    o.push(add(curve(&[p, at(1.2, -4.9, 3.4), at(3.0, -8.3, 3.4), foot], &[t]), 0.05));
    o
}

// ---------------------------------------------------------------- the spinner

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Sleeveless robe down to the feet, drawn in where the thread is wound.
fn robe() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        let tied = (-((z - 3.2) / 2.0).powi(2)).exp();
        0.26 * (1.0 - 0.75 * tied) * ((8.8 - z) / 5.0).clamp(0.0, 1.0) * (8.0 * a + 0.7 * (2.0 * a).sin()).cos()
    }
    let rows = vec![[0.35, 4.0, 3.8, 0.0, 0.0], [1.3, 3.3, 3.1, 0.0, 0.0], [3.2, 2.45, 2.3, 0.0, 0.0], [5.2, 2.6, 2.4, 0.0, 0.0], [7.6, 2.6, 2.25, 0.0, 0.0], [10.2, 2.35, 1.95, 0.1, 0.0]];
    Gown { rows, folds, frame: stand() }
}
fn bodice() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.1 * (6.0 * a + 1.3 * z).cos() * ((6.0 - z) / 3.0).clamp(0.0, 1.0)
    }
    let rows = vec![[-1.0, 2.5, 2.1, 0.0, 0.0], [1.0, 2.3, 1.9, 0.0, 0.0], [3.4, 2.45, 1.95, 0.0, 0.0], [5.6, 2.65, 1.9, 0.0, 0.0], [7.0, 2.2, 1.6, 0.0, 0.1], [8.2, 1.3, 1.2, 0.0, 0.1]];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let (r, g) = (robe(), bodice());
    let mut o = Vec::new();
    for s in SIDES {
        o.extend(shoe(b.p(1.3 * s, -1.7, 0.95), b.dir(0.3 * s, -1.0, 0.0), 0.92));
        o.push(add(t.ell([1.1 * s, -1.2, 5.3], [1.25, 0.9, 1.0]), 0.6));
    }
    o.push(add(r.band(0.0, 360.0, 0.75, 0.0, cfg.pick(0.32, 0.46)), 0.08));
    o.push(add(r, 0.12));
    o.extend(sash(cfg, &g, -0.6, 1.1, -52.0, 4.0));
    // edges crossed on the breast, collar
    let e = cfg.pick(0.34, 0.48);
    for (s, end) in [(1.0, 1.2), (-1.0, 3.6)] {
        o.push(add(curve(&g.line(&[(155.0 * s, 8.0), (80.0 * s, 7.9), (34.0 * s, 6.9), (4.0 * s, 4.9), (-26.0 * s, end)], 0.02), &[e]), 0.07));
    }
    if !cfg.fdm {
        // web embroidered on the back
        for a in [150.0, 165.0, 180.0, 195.0, 210.0] {
            o.push(add(curve(&g.line(&[(180.0, 4.6), (a, 2.6), (2.0 * a - 180.0, 1.4)], 0.0), &[0.18]), 0.05));
        }
    }
    o.push(add(g, 0.3));
    o.push(add(Cone(t.p(0.0, 0.1, 7.5), l.p(0.0, 0.5, -1.3), 1.05, 1.0), 0.3));
    // spools and shears on the sash
    for (a, len) in [(38.0, 1.7), (62.0, 2.3)] {
        let (p, n) = bodice().on(a, -0.4, 0.45);
        let q = p - UP * len + n * 0.2;
        o.push(add(Cone(p, q, cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.05));
        o.push(add(Disc(q - UP * 1.5, q, 0.5, 0.1), 0.05));
        for z in [0.0, -1.5] {
            o.push(add(Disc(q + UP * (z - 0.2), q + UP * (z + 0.2), 0.78, 0.08), 0.04));
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    // left arm: straight up to the spindle
    let sh = t.p(2.6, 0.1, 6.7);
    let (h, d) = spindle();
    let r = cfg.r_haft(0.42);
    let out = (sh - h).perp(d).unit();
    let (e, w) = two_bone(sh, h + out * (r + 0.9), ARM.0, ARM.1, v(1.0, 0.3, -0.2));
    let mut o = bare_arm(cfg, [sh, e, w], 0.92, 0.2);
    o.push(add(Cone(w, h + out * (r + 0.4), 0.55, 0.52), 0.2));
    o.extend(grip(cfg, h, d, out, r, 1.02, 1.0));
    // right arm: the thread runs over hooks on the fingertips
    let sh = t.p(-2.6, 0.1, 6.7);
    let c = thread_line()[1];
    let f = v(0.88, -0.3, 0.32).unit();
    let palm = v(0.1, -0.6, -0.8);
    let k = c - f * 1.5 - palm.perp(f) * 0.55;
    let (e, w) = two_bone(sh, k - f * 1.0, ARM.0, ARM.1, v(-0.6, -0.5, -1.0));
    o.extend(bare_arm(cfg, [sh, e, w], 0.92, 0.2));
    o.push(add(Cone(w, k, 0.55, 0.5), 0.2));
    let bend = [30.0, 24.0, 20.0, 12.0];
    o.extend(hand(cfg, k, f, palm, 1.05, false, bend.map(|b| (b, 1.0)), 0.6));
    let pn = palm.perp(f).unit();
    let side = pn.cross(f);
    for i in 0..cfg.choose(4, 2) {
        let x = -0.62 + cfg.pick(0.44, 1.0) * i as f64;
        let a = k + side * (1.15 * x) + f * 1.45 + pn * 0.25;
        o.push(add(curve(&[a, a + f * 0.7 + pn * 0.35, a + f * 0.75 + pn * 1.0, a + f * 0.2 + pn * 1.15], &[0.32, cfg.pick(0.3, 0.42), cfg.pick(0.27, 0.42), cfg.pick(0.2, 0.4)]), 0.06));
    }
    o
}

/// Lips pursed, one brow up; white hair in a knot that a dozen bones hold together.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (0.05, 0.12), (0.42, 0.34), 0.45);
    o.extend(brows(cfg, &l, [(0.52, 0.78), (0.56, 1.0)], 0.2));
    o.extend(pointed_ears(cfg, &l, [1.6, 1.0, 1.15]));
    o.extend(combed(cfg, &l, [0.0, 1.85, 1.2], 104.0));
    let k = l.p(0.0, 2.5, 1.5);
    let m = l.r * rot(-52.0, 0.0, 0.0);
    o.push(add(Ellipsoid(k, v(1.45, 1.45, 1.05), m), 0.1));
    for (i, r) in [1.2, 0.72].into_iter().enumerate() {
        o.push(add(hoop(k + m.0[2] * (0.3 + 0.4 * i as f64), m.0[2], r, cfg.pick(0.4, 0.5)), 0.1));
    }
    // hairpins of bone, knobbed like the ends of ribs
    for i in 0..cfg.choose(5, 3) {
        let a = TAU * (i as f64 + 0.2) / cfg.pick(5.0, 3.0);
        let u = (m.0[0] * a.cos() + m.0[1] * a.sin() + m.0[2] * 0.25).unit();
        let e = k + u * (2.7 + 0.3 * (i % 2) as f64);
        o.push(add(Cone(k + u * 0.8, e, cfg.pick(0.27, 0.42), cfg.pick(0.3, 0.44)), 0.05));
        for s in SIDES {
            o.push(add(Sphere(e + m.0[2] * (0.2 * s), cfg.pick(0.34, 0.46)), 0.05));
        }
    }
    // a strand has come loose at each temple
    for s in SIDES {
        let r = cfg.pick(0.27, 0.45);
        o.push(add(l.tube(&[[s * 1.5, -1.05, 1.0], [s * 1.95, -1.1, -0.2], [s * 1.75, -1.15, -1.6], [s * 1.9, -1.0, -2.6]], &[r, r, r]), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(cave(cfg));
    // the spider: one forefoot lifted with the thread for the next turn
    let s = spider_frame();
    ops.extend(tame_spider(cfg, &s, 1.6));
    ops.push(add(s.ell([0.0, 0.9, 0.35], [2.0, 2.3, 0.75]), 0.12)); // its cushion
    for (x, y) in [(-1.7, -0.9), (1.7, -0.9), (-1.7, 2.7), (1.7, 2.7)] {
        ops.push(add(s.sphere([x, y, 0.35], cfg.pick(0.42, 0.52)), 0.08));
    }
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(silk(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.2, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
