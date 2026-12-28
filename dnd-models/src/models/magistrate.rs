//! Magistrate (#1689), Medium, 25 mm base: an elderly judge risen from the bench to pass sentence, the gavel swung high, her
//! left hand flat on the open law book. The accused sits on a stack of statutes with the evidence still in its paws: a mouse,
//! up for the theft of the cheese that lies before the court as an exhibit.
use crate::bases::base_dims;
use crate::geom::{linspace, modulo, rot, v, UP, V3};
use crate::kits::folk::*;
use crate::sdf::{add, smax, sub, Cone, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// The platform of the bench: its height, its front edge and its radius.
const STEP: f64 = 1.1;
const FRONT: f64 = -3.0;
const REACH: f64 = 10.6;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Frame of the magistrate, on the platform.
fn stand() -> Local {
    Local(at(-0.6, 2.4, STEP), rot(0.0, 0.0, -5.0), 1.0)
}

/// Frame of the lectern, on the floor in front of the platform.
fn lectern_at() -> Local {
    Local(at(5.0, -5.2, 0.0), rot(0.0, 0.0, -8.0), 1.0)
}

/// Frame of its sloping board; the reader stands at +y, where the board is lower.
fn board() -> Local {
    let l = lectern_at();
    Local(l.p(0.0, 0.0, 8.9), l.r * rot(-14.0, 0.0, 0.0), 1.0)
}

/// 1 inside a band of half width w round 0, 0 outside, with a soft edge of 0.12.
fn within(x: f64, w: f64) -> f64 {
    ((w - x.abs()) / 0.12 + 0.5).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------- the courtroom
/// Square floor tiles, every other one with a sunk square.
fn tiles(x: f64, y: f64) -> f64 {
    const W: f64 = 3.4;
    let (i, j) = (((x + 0.6) / W).floor(), ((y + 0.3) / W).floor());
    let (p, q) = (modulo(x + 0.6, W) - W / 2.0, modulo(y + 0.3, W) - W / 2.0);
    let edge = p.abs().max(q.abs());
    let inlay = if modulo(i + j, 2.0) < 0.5 { 0.16 * within(edge - 0.95, 0.17) } else { 0.0 };
    0.38 * (W / 2.0 - edge).min(0.3) / 0.3 + 0.03 * (i * 3.1 + j * 1.7).sin() - inlay
}

/// The platform: boards that run front to back, a molding along the front.
fn platform() -> Vec<Op> {
    let f = |p: V3| {
        let x = modulo(p[0] + 1.3, 2.6) - 1.3;
        let groove = 0.2 * (1.0 - x.abs() / 0.16).max(0.0);
        let side = smax(p[0].hypot(p[1]) - REACH, FRONT - p[1], 0.2);
        smax(side, (p[2] - H - STEP + groove) * 0.85, 0.15)
    };
    let half = (REACH * REACH - FRONT * FRONT).sqrt() - 0.2;
    vec![
        add(Func(f, at(-REACH, FRONT, -0.6), at(REACH, REACH, STEP + 0.2)), 0.0),
        sub(Cone(at(-half, FRONT, 0.55), at(half, FRONT, 0.55), 0.17, 0.17), 0.05),
    ]
}

/// Paneled lectern with the law book open on it.
fn lectern(cfg: &Cfg) -> Vec<Op> {
    let l = lectern_at();
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.4], [2.5, 2.0, 0.7], 0.12), 0.02),
        add(l.cuboid([0.0, 0.0, 1.25], [2.25, 1.8, 0.3], 0.15), 0.06),
        add(l.cuboid([0.0, 0.0, 4.6], [1.95, 1.55, 3.7], 0.1), 0.05),
        add(l.cuboid([0.0, 0.0, 7.65], [2.2, 1.8, 0.35], 0.15), 0.06),
        add(l.cuboid([0.0, 0.0, 8.2], [1.9, 1.5, 0.75], 0.1), 0.05),
    ];
    // sunk panels in the front and the sides, each with a raised field
    o.push(sub(l.cuboid([0.0, -1.62, 4.5], [1.3, 0.36, 2.35], 0.05), 0.04));
    o.push(add(l.cuboid([0.0, -1.3, 4.5], [0.9, 0.22, 1.95], 0.15), 0.03));
    for s in SIDES {
        o.push(sub(l.cuboid([s * 2.02, 0.0, 4.5], [0.36, 0.95, 2.35], 0.05), 0.04));
        o.push(add(l.cuboid([s * 1.7, 0.0, 4.5], [0.22, 0.55, 1.95], 0.15), 0.03));
    }
    // a pair of scales carved on the front
    let r = cfg.pick(0.24, 0.4);
    o.push(add(l.cone([0.0, -1.6, 3.3], [0.0, -1.6, 5.7], r, r), 0.05));
    o.push(add(l.cone([-0.62, -1.6, 5.35], [0.62, -1.6, 5.35], r, r), 0.05));
    for s in SIDES {
        o.push(add(l.ell([s * 0.62, -1.58, 4.45], [cfg.pick(0.36, 0.42), 0.34, 0.24]), 0.04));
        if !cfg.fdm {
            o.push(add(l.cone([s * 0.62, -1.55, 5.3], [s * 0.62, -1.55, 4.5], 0.17, 0.17), 0.04));
        }
    }

    let b = board();
    o.push(add(b.cuboid([0.0, 0.0, 0.0], [2.95, 2.3, 0.38], 0.15), 0.08));
    o.push(add(b.cone([-2.7, 2.12, 0.42], [2.7, 2.12, 0.42], cfg.pick(0.32, 0.45), cfg.pick(0.32, 0.45)), 0.05)); // ledge
    let pages = move |p: V3| {
        let q = b.r.inv(p - b.c) - v(0.0, -0.15, 0.85);
        let x = q[0].abs();
        let top = page(x) - if writing(q) { 0.07 } else { 0.0 };
        smax((q[2] - top) * 0.8, (x - 2.35).max(q[1].abs() - 1.75).max(-0.3 - q[2]), 0.05)
    };
    let c = b.p(0.0, 0.0, 1.0);
    o.push(add(b.cuboid([0.0, -0.15, 0.6], [2.6, 1.95, 0.27], 0.1), 0.03));
    o.push(add(Func(pages, c - V3::splat(3.6), c + V3::splat(3.6)), 0.02));
    // ribbon over the front edge
    let w = cfg.pick(0.3, 0.45);
    o.push(add(b.tube(&[[0.35, -1.3, 1.35], [0.45, -2.1, 0.95], [0.5, -2.45, 0.2], [0.6, -2.35, -0.6]], &[w]), 0.05));
    o
}

/// Height of a page above the fold line's level at a distance x from the fold.
fn page(x: f64) -> f64 {
    0.34 + 0.42 * (x / 0.75).min(1.0).powf(0.6) - 0.32 * (x / 2.5).powi(2)
}

/// Lines of writing on the open pages.
fn writing(q: V3) -> bool {
    let x = q[0].abs();
    x > 0.5 && x < 2.0 && q[1].abs() < 1.45 && modulo(q[1], 0.42) < 0.17
}

/// Standing scales, gone down on the side with the coins.
fn scales(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.9, 4.9, STEP), rot(0.0, 0.0, 52.0), 1.0);
    let r = cfg.pick(0.32, 0.5);
    let mut o = vec![
        add(Disc(l.p(0.0, 0.0, -0.3), l.p(0.0, 0.0, 0.5), 1.45, 0.15), 0.05),
        add(l.cone([0.0, 0.0, 0.5], [0.0, 0.0, 1.3], 1.05, 0.55), 0.15),
        add(l.cone([0.0, 0.0, 0.5], [0.0, 0.0, 8.3], cfg.r_haft(0.52), cfg.r_haft(0.42)), 0.1),
        add(l.sphere([0.0, 0.0, 8.8], 0.62), 0.12),
    ];
    for (z, q, t) in [(2.0, 0.85, 0.4), (4.6, 0.75, 0.3), (6.6, 0.75, 0.3)] {
        o.push(add(l.ell([0.0, 0.0, z], [q, q, t]), 0.12));
    }
    let ends = [(-2.8, 8.45), (2.8, 7.25)];
    o.push(add(l.tube(&[[-2.8, 0.0, 8.45], [-1.3, 0.0, 8.35], [0.0, 0.0, 7.85], [1.3, 0.0, 7.75], [2.8, 0.0, 7.25]], &[r * 1.1, r * 1.3, r * 1.5, r * 1.3, r * 1.1]), 0.1));
    for (x, z) in ends {
        let pan = z - 3.6;
        o.push(add(l.sphere([x, 0.0, z], r * 1.45), 0.08));
        o.push(add(l.ell([x, 0.0, pan], [1.4, 1.4, 0.62]), 0.05));
        o.push(sub(l.ell([x, 0.0, pan + 0.75], [1.2, 1.2, 0.62]), 0.05));
        o.push(add(hoop(l.p(x, 0.0, pan + 0.12), UP, 1.3, cfg.pick(0.3, 0.45)), 0.05));
        for a in round(3, PI / 2.0) {
            o.push(add(l.cone([x, 0.0, z], [x + 1.25 * a.cos(), 1.25 * a.sin(), pan + 0.15], r * 0.95, r), 0.06));
        }
    }
    for (x, y, z) in [(2.65, 0.1, 0.1), (2.95, -0.1, 0.5)] {
        let c = l.p(x, y, 3.65 + z);
        o.push(add(Disc(c - UP * 0.25, c + UP * 0.25, 0.66, 0.08), 0.03));
    }
    o
}

/// The accused on two volumes of the statutes.
fn accused(cfg: &Cfg) -> Vec<Op> {
    let lower = Local(at(-5.6, -6.1, 0.85), rot(0.0, 0.0, 14.0), 1.0);
    let upper = Local(at(-5.55, -6.0, 2.05), rot(0.0, 0.0, -13.0), 1.0);
    let mut o = book(cfg, &lower, [2.25, 1.75, 0.65]);
    o.extend(book(cfg, &upper, [1.95, 1.5, 0.62]));
    let m = Local(at(-5.5, -6.2, 2.62), rot(0.0, 0.0, 38.0), 1.15);
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.35], [-0.35, 1.15, 0.2], [-1.0, 0.95, 0.15], [-1.2, 0.2, 0.15]]));
    o
}

/// Exhibit A: a wedge of cheese with holes, gnawed at the point.
fn cheese(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-1.9, -6.4, 0.2), rot(0.0, 0.0, -24.0), 1.0);
    // the point of the wedge toward -y, the rind at +y
    let wedge = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let flank = (q[0].abs() - 0.42 * (q[1] + 2.0)) * 0.92;
        let rind = q[0].hypot(q[1] + 2.0) - 3.5;
        smax(smax(flank, rind, 0.15), (q[2] - 1.55).max(-0.4 - q[2]), 0.15)
    };
    let c = l.p(0.0, 0.0, 0.8);
    let mut o = vec![add(Func(wedge, c - V3::splat(2.8), c + V3::splat(2.8)), 0.02)];
    for (q, r) in [([0.35, 0.75, 1.72], 0.42), ([-0.55, 0.2, 1.7], 0.3), ([-0.85, 0.15, 0.75], 0.4), ([0.95, 0.35, 0.8], 0.42), ([0.45, -0.85, 1.1], 0.27)] {
        o.push(sub(l.sphere(q, cfg.pick(r, r + 0.1)), 0.04));
    }
    for (x, y, z) in [(-0.35, -1.75, 1.35), (0.3, -1.85, 1.2), (0.0, -1.9, 0.5)] {
        o.push(sub(l.sphere([x, y, z], 0.55), 0.03)); // tooth marks
    }
    o
}

/// Rolled writs at the foot of the lectern, one with a ribbon and its seal.
fn writs(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (c, turn, half, r) in [(at(4.3, -8.5, 0.72), 6.0, 1.95, 0.72), (at(0.9, -8.7, 0.62), -52.0, 1.5, 0.62)] {
        let l = Local(c, rot(0.0, 0.0, turn), 1.0);
        o.push(add(Disc(l.p(-half, 0.0, 0.0), l.p(half, 0.0, 0.0), r, 0.08), 0.04));
        // the edge of the sheet along the roll, and its windings at the ends
        o.push(add(l.cone([-half + 0.1, -0.42 * r, 0.82 * r], [half - 0.1, -0.42 * r, 0.82 * r], cfg.pick(0.17, 0.27), cfg.pick(0.17, 0.27)), 0.04));
        for s in SIDES {
            o.push(sub(hoop(l.p(s * half, 0.0, 0.0), l.dir(1.0, 0.0, 0.0), 0.52 * r, 0.1), 0.02));
        }
    }
    let l = Local(at(4.3, -8.5, 0.72), rot(0.0, 0.0, 6.0), 1.0);
    o.push(add(hoop(l.p(-0.2, 0.0, 0.0), l.dir(1.0, 0.0, 0.0), 0.68, cfg.pick(0.24, 0.35)), 0.04));
    let c = l.p(-0.2, -0.62, 0.3);
    let n = l.dir(0.0, -1.0, 0.5);
    o.push(add(Disc(c - n * 0.2, c + n * 0.42, 0.62, 0.15), 0.05));
    if !cfg.fdm {
        o.push(sub(hoop(c + n * 0.44, n, 0.36, 0.08), 0.02));
    }
    o
}

// ---------------------------------------------------------------- the magistrate
type Folds = fn(f64, f64) -> f64;

/// Half of the angle (radians) by which the robe stands open in front.
fn opening(z: f64) -> f64 {
    interp(z, &[(-1.0, 0.5), (3.0, 0.42), (8.0, 0.34), (11.0, 0.3), (12.6, 0.34), (15.0, 0.6)])
}

/// Dress under the robe: a placket down the front, soft pleats in the skirt.
fn dress() -> Gown<Folds> {
    let folds: Folds = |a, z| {
        let placket = within(a * 3.0, 0.42);
        let pleats = ((8.0 - z) / 6.0).clamp(0.0, 1.0) * 0.24 * (14.0 * a + 0.4 * (3.0 * a).sin()).cos();
        pleats * (1.0 - placket) + 0.16 * placket
    };
    Gown {
        rows: vec![[-0.3, 3.8, 3.75, 0.0, 0.0], [3.0, 3.3, 3.2, 0.0, 0.0], [7.0, 2.9, 2.75, 0.0, 0.0], [9.5, 2.8, 2.55, 0.0, 0.0], [12.0, 2.9, 2.4, 0.0, 0.0], [13.6, 2.6, 2.0, 0.0, 0.1], [15.0, 1.35, 1.3, 0.0, 0.1]],
        folds,
        frame: stand(),
    }
}

/// The robe as if it were closed: deep folds that run out at the shoulders.
fn robe() -> Gown<Folds> {
    let folds: Folds = |a, z| {
        let fall = ((13.0 - z) / 9.0).clamp(0.0, 1.0);
        0.42 * fall * (11.0 * a + 0.7 * (2.0 * a).sin() + 0.1 * z).cos() + 0.14 * within(z - 0.1, 0.5)
    };
    Gown {
        rows: vec![[-0.9, 5.1, 4.8, 0.0, 1.0], [0.4, 4.7, 4.4, 0.0, 0.7], [4.0, 4.1, 3.75, 0.0, 0.25], [8.0, 3.7, 3.3, 0.0, 0.05], [11.0, 3.65, 3.05, 0.0, 0.1], [13.0, 3.4, 2.7, 0.0, 0.15], [14.3, 2.5, 2.2, 0.0, 0.2], [15.3, 1.7, 1.75, 0.0, 0.25]],
        folds,
        frame: stand(),
    }
}

/// Fur down one front edge of the robe, over the shoulder and round to the nape: a roll covered in tufts.
fn fur(cfg: &Cfg, s: f64) -> Vec<Op> {
    let g = robe();
    let mut p = Vec::new();
    let mut n = Vec::new();
    for z in [0.6, 2.4, 4.2, 6.0, 7.8, 9.6] {
        let (q, out) = g.on(s * (opening(z).to_degrees() + 6.0), z, 0.05);
        p.push(q);
        n.push(out);
    }
    for (deg, z, up) in [(24.0, 11.3, 0.1), (32.0, 12.8, 0.3), (55.0, 14.0, 0.8), (90.0, 14.6, 1.0), (135.0, 14.7, 0.9), (180.0, 14.6, 0.8)] {
        let (q, out) = g.on(s * deg, z, 0.1);
        p.push(q);
        n.push((out + UP * up).unit());
    }
    let thick = |t: f64| interp(t, &[(0.0, 0.6), (5.0, 0.62), (7.0, 0.85), (9.0, 1.05), (11.0, 1.05)]);
    let last = (p.len() - 1) as f64;
    let line = spline(&p, 6);
    let m = line.len();
    let along = |i: usize| i as f64 / (m - 1) as f64 * last;
    let rs: Vec<f64> = (0..m).map(|i| thick(along(i))).collect();
    let mut o = vec![add(Tube::new(&line, &rs, true), 0.15)];
    let step = cfg.pick(0.62, 1.05);
    let (r, tip) = (cfg.pick(0.33, 0.5), cfg.pick(0.27, 0.5));
    let mut run = step;
    let mut row = 0;
    for i in 1..m {
        run += (line[i] - line[i - 1]).len();
        if run < step {
            continue;
        }
        run = 0.0;
        row += 1;
        let t = along(i);
        let k = (t.floor() as usize).min(p.len() - 2);
        let out = mix(n[k], n[k + 1], t - k as f64).unit();
        let up = (line[i] - line[i - 1]).unit();
        let side = up.cross(out).unit();
        // tufts lie down the edge; on the collar they fan out from the neck
        let lie = (up * -1.0 + UP * -0.5 * ((t - 6.0) / 3.0).clamp(0.0, 1.0)).unit();
        let fan = if row % 2 == 0 { [-62.0, 0.0, 62.0] } else { [-88.0, -30.0, 30.0] };
        for (j, a) in fan.into_iter().enumerate() {
            let (sa, ca) = f64::to_radians(a).sin_cos();
            let d = out * ca + side * sa;
            let q = line[i] + d * (rs[i] * 0.78);
            let long = 0.95 + 0.18 * (row as f64 * 2.3 + j as f64 * 1.7).sin();
            o.push(add(Tube::new(&[q, q + lie * (0.55 * long) + d * 0.2, q + lie * long + d * 0.26], &[r, r, tip], true), 0.07));
        }
    }
    o
}

/// Chain of office: links over the shoulders, a round medallion on the breast.
fn chain(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let g = robe();
    // angle, height, and how far it stands off the robe: it lies over the fur
    let path = [(-62.0, 12.9, 0.3), (-50.0, 11.6, 0.25), (-36.0, 10.5, 0.45), (-19.0, 9.7, 0.95), (0.0, 9.4, 0.5), (19.0, 9.7, 0.95), (36.0, 10.5, 0.45), (50.0, 11.6, 0.25), (62.0, 12.9, 0.3)];
    let line = spline(&path.map(|(a, z, out)| g.on(a, z, out).0), 4);
    let m = line.len();
    let r = cfg.pick(0.27, 0.42);
    let mut o = vec![add(Tube::new(&line, &vec![r; m], true), 0.05)];
    for i in (0..m).step_by(cfg.choose(2, 4)) {
        o.push(add(Sphere(line[i], cfg.pick(0.43, 0.6)), 0.03));
    }
    let c = Local(g.on(0.0, 8.7, 0.1).0, b.r, 1.0);
    let disc = |y0: f64, y1: f64, r: f64| Disc(c.p(0.0, y0, 0.0), c.p(0.0, y1, 0.0), r, 0.1);
    o.push(add(disc(0.9, -0.45, 1.25), 0.05));
    o.push(sub(disc(-0.3, -0.7, 0.92), 0.03));
    o.push(add(c.sphere([0.0, -0.3, 0.0], 0.42), 0.04));
    if !cfg.fdm {
        for a in round(6, 0.0) {
            o.push(add(c.cone([0.0, -0.32, 0.0], [0.7 * a.cos(), -0.3, 0.7 * a.sin()], 0.2, 0.17), 0.03));
        }
    }
    o
}

/// Lined, unforgiving old face, white hair drawn back to a knot, and the flat cap of the bench.
fn head(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let l = Local(b.p(0.0, -0.75, 17.6), b.r * rot(7.0, 0.0, -9.0), 0.96);
    let mut o = vec![add(Cone(b.p(0.0, 0.1, 14.0), l.p(0.0, 0.3, -0.8), 1.2, 1.05), 0.3)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.08, -0.1), (0.62, 0.36), 0.75));
    // hair: a smooth cap of it, strands to the knot at the nape
    o.push(add(l.ell([0.0, 0.5, 0.15], [1.96, 1.98, 2.0]), 0.08));
    for s in SIDES {
        for (z0, z1, z2) in [(1.05, 0.95, 0.35), (0.65, 0.75, 0.0)] {
            let p = [[s * 1.55, -1.05, z0], [s * 1.98, -0.1, z1], [s * 1.8, 1.35, z2 + 0.25], [s * 0.6, 2.5, z2 - 0.1]];
            o.extend(lock(cfg, &l, &p, [0.0, 0.0, 1.0], 0.24, 2, (0.36, 0.3), 0.08));
        }
        for (x, z) in [(1.72, -0.45), (1.45, -1.05)] {
            let p = [[s * x, 0.95, z], [s * (x - 0.3), 1.75, z + 0.05], [s * 0.45, 2.5, -0.5 + 0.3 * z]];
            o.extend(lock(cfg, &l, &p, [0.0, 0.0, 1.0], 0.24, 2, (0.36, 0.3), 0.1));
        }
        // a wisp that has come loose before the ear
        o.extend(lock(cfg, &l, &[[s * 1.72, -0.75, 0.75], [s * 1.86, -0.8, -0.2], [s * 1.66, -0.9, -1.1]], [0.0, 1.0, 0.0], 0.12, 1, (0.3, 0.27), 0.08));
        // brows drawn down to the nose
        let y = cfg.pick(0.0, 0.3);
        o.extend(lock(cfg, &l, &[[s * 0.26, -2.14 + y, 0.5 + 0.3 * y], [s * 0.85, -2.1 + y, 0.76 + 0.3 * y], [s * 1.5, -1.74 + y, 0.5 + 0.5 * y]], [0.0, 0.0, 1.0], 0.09, 2, (0.27, 0.23), 0.06));
        if !cfg.fdm {
            for q in [
                [[0.5, -2.05, -0.5], [0.95, -1.95, -0.8], [1.02, -1.75, -1.35]],
                [[0.42, -2.05, -1.5], [0.62, -1.9, -1.8], [0.62, -1.75, -2.1]],
                [[0.35, -2.0, -0.42], [0.72, -2.05, -0.5], [1.15, -1.85, -0.36]],
                [[1.25, -1.72, 0.1], [1.5, -1.5, 0.15], [1.7, -1.25, 0.3]],
            ] {
                let q = q.map(|c| [s * c[0], c[1], c[2]]);
                o.push(sub(l.tube(&q, &[0.05, 0.1, 0.05]), 0.06));
            }
        }
    }
    let k = Local(l.p(0.0, 2.75, -0.45), l.r * rot(20.0, 0.0, 0.0), l.s);
    o.push(add(k.ell([0.0, 0.0, 0.0], [1.15, 0.95, 1.05]), 0.12));
    let coil: Vec<V3> = linspace(0.0, 1.0, 30).map(|t| {
        let (a, r) = (TAU * 1.9 * t, 0.98 - 0.72 * t);
        k.p(r * a.cos(), 0.95 * (1.0 - (r / 1.2).powi(2)).max(0.0).sqrt() - 0.05, 0.92 * r * a.sin())
    }).collect();
    o.push(add(Tube::new(&coil, &[cfg.pick(0.27, 0.42); 30], true), 0.05));

    // cap: a band round the brow, a soft square crown wider than the head, a knot of silk on top
    let c = Local(l.p(0.0, 0.2, 1.05), l.r * rot(-5.0, 4.0, 0.0), l.s);
    o.push(add(Disc(c.p(0.0, 0.0, 0.0), c.p(0.0, 0.0, 1.35), 2.12, 0.15), 0.06));
    for z in cfg.choose(vec![0.18, 0.72], vec![0.3]) {
        o.push(add(hoop(c.p(0.0, 0.0, z), c.dir(0.0, 0.0, 1.0), 2.0, cfg.pick(0.24, 0.35)), 0.05));
    }
    let crown = move |p: V3| {
        let q = c.r.inv(p - c.c) / c.s;
        let (x, y) = (q[0] * 0.5f64.sqrt() + q[1] * 0.5f64.sqrt(), q[1] * 0.5f64.sqrt() - q[0] * 0.5f64.sqrt());
        // between a circle and a square standing on its corner
        let r = (x.powi(4) + y.powi(4)).powf(0.25);
        let seam = 0.09 * (1.0 - x.abs().min(y.abs()) / 0.14).max(0.0);
        let mid = 1.55 - 0.03 * r * r;
        smax(r - 2.72, (q[2] - mid).abs() - 0.52 + seam, 0.4) * 0.8 * c.s
    };
    let m = c.p(0.0, 0.0, 1.5);
    o.push(add(Func(crown, m - V3::splat(3.6), m + V3::splat(3.6)), 0.1));
    o.push(add(c.ell([0.0, 0.0, 2.05], [0.62, 0.62, 0.42]), 0.08));
    o
}

/// Raised right arm with the gavel.
fn gavel_arm(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let c = b.p(-6.0, -2.2, 18.6);
    let d = b.dir(-0.3, 0.12, 0.94);
    let out = b.dir(-0.85, 0.5, 0.0);
    let out = (out - d * out.dot(d)).unit();
    let sh = b.p(-2.7, 0.1, 13.1);
    let wrist = c + out * 0.95 + b.dir(0.1, 0.55, -0.8) * 1.15;
    let (mut o, ..) = wide_sleeve(cfg, sh, wrist, b.dir(-1.0, 0.45, -0.9), 0.45, c + out * 0.75, 1.9, cfg.pick(0.55, 0.75));
    let r = cfg.r_haft(0.42);
    // axis turned round: the grip is made for the left hand
    o.extend(grip(cfg, c, d * -1.0, out, r, 1.05, -1.0));
    let top = c + d * 4.1;
    o.push(add(Cone(c - d * 1.55, top, r, r), 0.04));
    o.push(add(Sphere(c - d * 1.6, r + 0.2), 0.08));
    let h = b.dir(0.72, -0.66, 0.0);
    let h = (h - d * h.dot(d)).unit();
    o.push(add(Disc(top - h * 1.85, top + h * 1.85, 1.12, 0.2), 0.05));
    for s in SIDES {
        o.push(add(hoop(top + h * (1.2 * s), h, 1.08, cfg.pick(0.24, 0.35)), 0.04));
        o.push(add(hoop(top + h * (0.55 * s), h, 1.06, cfg.pick(0.18, 0.28)), 0.04));
    }
    o
}

/// Left arm: the hand pressed flat on the law book.
fn book_arm(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let k = board();
    let h = Local(k.p(-0.95, 0.15, 0.85 + page(0.95) - 0.1), k.r * rot(0.0, 0.0, 8.0), 1.0);
    let sh = b.p(2.7, 0.1, 13.1);
    let (mut o, ..) = wide_sleeve(cfg, sh, h.p(0.1, 1.55, 0.95), b.dir(1.0, 0.3, -0.5), 0.5, h.p(0.0, 0.45, 0.5), 1.75, cfg.pick(0.55, 0.75));
    let r = cfg.pick(0.31, 0.5);
    o.push(add(h.ell([0.0, 0.0, 0.42], [0.95, 1.0, 0.44]), 0.15));
    for (x, y) in cfg.choose(vec![(-0.66, -1.85), (-0.22, -2.1), (0.22, -2.0), (0.66, -1.6)], vec![(-0.66, -1.75), (0.05, -1.9), (0.75, -1.6)]) {
        o.push(add(h.tube(&[[x, -0.5, 0.46], [1.15 * x, -1.15, 0.5], [1.35 * x, y, 0.2]], &[r * 1.12, r * 1.05, r * 0.92]), 0.06));
    }
    o.push(add(h.tube(&[[-0.55, 0.25, 0.4], [-1.15, -0.2, 0.36], [-1.5, -0.8, 0.22]], &[r * 1.25, r * 1.1, r * 0.95]), 0.08));
    o
}

fn magistrate(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    for (s, y) in [(1.0, -2.75), (-1.0, -2.5)] {
        o.extend(shoe(b.p(s * 1.2, y, 0.95), b.dir(0.2 * s, -1.0, 0.0), 0.8));
    }
    let g = dress();
    for z in linspace(2.2, 7.6, cfg.choose(5, 3)).chain([10.6]) {
        o.push(add(Sphere(g.on(0.0, z, 0.08).0, cfg.pick(0.3, 0.45)), 0.03)); // buttons
    }
    o.push(add(g, 0.08));
    // robe, cut open in front
    let g = robe();
    let (lo, hi) = g.bbox();
    let open = move |p: V3| {
        let q = b.r.inv(p - b.c);
        let a = q[0].atan2(-q[1]).abs();
        let gap = (opening(q[2]) - a) * q[0].hypot(q[1]);
        smax(g.at(p), if a > 1.5 { -1.0 } else { gap * 0.9 }, 0.15)
    };
    o.push(add(Func(open, lo, hi), 0.06));
    // the two white bands at the throat
    for s in SIDES {
        let t = Local(b.p(s * 0.5, -2.5, 12.7), b.r * rot(-14.0, s * -7.0, 0.0), 1.0);
        o.push(add(t.cuboid([0.0, 0.1, 0.0], [0.42, 0.48, 1.25], 0.12), 0.03));
    }
    o.push(add(b.cone([0.0, 0.0, 14.0], [0.0, -0.1, 15.0], 1.55, 1.4), 0.1)); // collar
    for s in SIDES {
        o.extend(fur(cfg, s));
    }
    o.extend(gavel_arm(cfg));
    o.extend(book_arm(cfg));
    o.extend(chain(cfg));
    o.extend(head(cfg));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![ground(base_dims(DIAM).2, 1.0, tiles)];
    ops.extend(platform());
    ops.extend(scales(cfg));
    ops.extend(magistrate(cfg));
    ops.extend(lectern(cfg));
    ops.extend(accused(cfg));
    ops.extend(cheese(cfg));
    ops.extend(writs(cfg));
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.045); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    Ok(finish(cfg, f, DIAM)?.into())
}
