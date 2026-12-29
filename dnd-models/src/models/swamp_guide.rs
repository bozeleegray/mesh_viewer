//! Swamp Guide (#1800), Small goblin NPC, 25 mm base: at the end of the dock he points both ways at once, arms crossed, sure of
//! himself. His own signpost has given up, and something has taken a bite out of his punt and left a tooth in it.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::folk::*;
use crate::kits::goblin::{self, foot_ops, Mood};
use crate::kits::marsh_folk::{coil, deck, firefly, mire, POOL};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Top of the dock over the base top; its sides and its front end.
const DECK: f64 = 2.5;
const DOCK: (f64, f64) = (-5.3, 5.2);
const FRONT: f64 = -5.4;
/// Tip of the lantern pole in his frame.
const TIP: [f64; 3] = [-3.7, -4.7, 16.7];
/// Foot of the signpost.
const POST: (f64, f64) = (8.1, 3.4);

/// His own frame: the soles at z = 0, -y ahead of him.
fn body() -> Local {
    Local(at(-0.1, 0.9, DECK), rot(0.0, 0.0, -5.0), 1.0)
}
fn head_frame() -> Local {
    let k = body();
    Local(k.p(0.0, -1.3, 12.4), k.r * rot(0.0, 0.0, 12.0) * rot(-4.0, 5.0, 0.0), 1.05)
}

// ---------------------------------------------------------------- scene

/// Piles at the corners of the dock, lashed with rope.
fn piles(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, h) in [(DOCK.0 + 0.5, FRONT - 0.5, 4.4), (DOCK.1 - 0.4, FRONT - 0.4, 3.7)] {
        o.push(add(Disc(at(x, y, -0.4), at(x, y, h), 0.95, 0.15), 0.08));
        for z in cfg.choose(vec![1.5, 2.0, 2.5], vec![1.7, 2.6]) {
            o.push(add(hoop(at(x, y, z), v(0.1, 0.12, 1.0), 0.98, cfg.pick(0.3, 0.42)), 0.05));
        }
        if !cfg.fdm {
            for r in [0.32, 0.62] {
                o.push(sub(hoop(at(x, y, h), UP, r, 0.09), 0.03)); // rings of the wood
            }
        }
    }
    o
}

/// The bow half of his punt, moored at his right, water in it. The bite is in the side toward the viewer's left.
fn punt(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-8.5, -0.8, 0.0), rot(0.0, 0.0, -3.0), 1.0);
    let wall = cfg.pick(0.55, 0.75);
    let width = |y: f64| interp(y, &[(-7.0, 1.2), (-4.8, 1.75), (-1.0, 1.95), (9.0, 1.95)]);
    let floor = |y: f64| interp(y, &[(-7.0, 1.5), (-4.0, 0.0), (0.0, -0.3), (9.0, -0.3)]);
    let rim = |y: f64| interp(y, &[(-7.0, 2.7), (-4.0, 2.25), (0.0, 2.1), (9.0, 2.1)]);
    let hull = move |p: V3| {
        let q = l.local(p);
        let (x, y, z) = (q[0].abs() - 0.16 * q[2], q[1], q[2]);
        let out = smax((x - width(y)).max(z - rim(y)), (floor(y) - z).max(-7.0 - y), 0.15);
        let hollow = (x - width(y) + wall).max(floor(y) + 0.65 - z).max(-5.7 - y);
        smax(out, -hollow, 0.1) * 0.8
    };
    let mut o = vec![add(Func(hull, l.p(-2.8, -7.4, -0.5), l.p(2.8, 9.0, 3.0)), 0.0)];
    // rubbing strakes, a thwart, frames
    for s in SIDES {
        let line: Vec<[f64; 3]> = linspace(-6.9, 8.0, 12).map(|y| [s * (width(y) + 0.16 * rim(y) - 0.05), y, rim(y) - 0.15]).collect();
        o.push(add(l.tube(&line, &[cfg.pick(0.32, 0.45)]), 0.06));
        for y in [-3.2, 3.4] {
            o.push(add(l.cone([s * (width(y) - wall + 0.1), y, 0.2], [s * (width(y) - wall + 0.35), y, 1.8], 0.34, 0.34), 0.06));
        }
    }
    o.push(add(l.cuboid([0.0, 1.0, 1.35], [1.85, 0.7, cfg.pick(0.27, 0.4)], 0.1), 0.05));
    // the bite: teeth marks along an arc, one tooth still in the wood
    for i in 0..5 {
        let a = f64::from(i) * 0.7 + 0.17;
        o.push(sub(l.sphere([-2.2, -2.2 + 1.35 * a.cos() * 1.1, 2.3 - 1.05 * a.sin()], 0.55), 0.05));
    }
    o.push(sub(l.ell([-2.2, -2.2, 2.4], [1.2, 1.4, 1.0]), 0.05));
    o.push(add(l.cone([-1.95, -0.55, 1.55], [-2.75, -0.75, 2.55], 0.42, cfg.tip(0.12)), 0.04));
    // painter: from the bow round the pile
    let pile = at(DOCK.0 + 0.5, FRONT - 0.5, 3.1);
    let r = cfg.pick(0.33, 0.48);
    o.push(add(hoop(pile, v(0.0, 0.1, 1.0), 1.0, r), 0.05));
    o.push(add(curve(&[l.p(0.4, -6.3, 2.5), l.p(1.6, -5.9, 2.2), pile + v(-0.95, 0.1, 0.0)], &[r]), 0.06));
    o.push(add(l.sphere([0.4, -6.3, 2.6], 0.55), 0.08));
    o
}

/// Board of the signpost in the frame l: x along it, z up, y through it. It runs from the post to `long`, where it ends in a
/// point or in splinters.
fn board(cfg: &Cfg, l: Local, long: f64, point: bool) -> Vec<Op> {
    let t = cfg.pick(0.36, 0.5);
    let grain = cfg.pick(0.05, 0.0);
    let wood = move |p: V3| {
        let q = l.local(p);
        let (x, z) = (q[0], q[2]);
        let saw = ((z * 1.45 + 0.3).rem_euclid(1.0) - 0.5).abs();
        let end = if point { (x - long + 1.15 * z.abs()) * 0.65 } else { (x - long + 2.2 * saw) * 0.5 };
        let edge = smax(end, (z.abs() - 0.95).max(-1.0 - x), 0.08);
        smax(edge, q[1].abs() - t + grain * (8.5 * z + 0.7 * x.sin()).cos(), 0.1) * 0.85
    };
    let e = l.r.extent(v(0.6 * long + 1.0, 0.8, 1.2));
    let c = l.p(0.5 * long - 0.4, 0.0, 0.0);
    let mut o = vec![add(Func(wood, c - e, c + e), 0.04)];
    if !cfg.fdm && point {
        // what is left of the writing
        for (x, a) in [(0.9, 0.5), (1.45, -0.4), (2.0, 0.45), (2.6, -0.3)] {
            o.push(sub(l.cone([x, -t - 0.05, -0.45], [x + 0.3 * a, -t - 0.05, 0.45], 0.1, 0.1), 0.02));
        }
    }
    o
}

/// Signpost at his left: one arm snapped off short, one hanging from its last nail and pointing at the water.
fn signpost(cfg: &Cfg) -> Vec<Op> {
    let (x, y) = POST;
    let q = |z: f64| at(x + 0.035 * z, y + 0.02 * z, z);
    let mut o = vec![
        add(curve(&[q(-0.4), q(7.0), q(15.4)], &[0.85, 0.74, 0.7]), 0.1),
        add(Ellipsoid(q(0.1), v(1.6, 1.5, 0.55), rot(0.0, 0.0, 0.0)), 0.3),
        add(Sphere(q(15.5), 0.85), 0.1),
    ];
    let front = |z: f64| q(z) - UP.cross(v(1.0, 0.0, 0.0)) * 0.75;
    o.extend(board(cfg, Local(front(13.6), rot(0.0, -7.0, 188.0), 1.0), 3.0, false));
    o.extend(board(cfg, Local(front(11.0), rot(0.0, 78.0, 6.0), 1.0), 5.0, true));
    for z in [13.6, 11.0] {
        o.push(add(Sphere(front(z) + v(0.0, -0.35, 0.0), cfg.pick(0.34, 0.48)), 0.03));
    }
    o.extend(firefly(cfg, &Local(q(16.1), rot(0.0, 0.0, 50.0), 1.0)));
    o
}

// ---------------------------------------------------------------- the goblin

fn legs(cfg: &Cfg) -> Vec<Op> {
    let k = body();
    let mut o = Vec::new();
    for s in SIDES {
        let (hip, knee, foot) = (k.p(0.95 * s, 0.4, 4.4), k.p(1.95 * s, -0.85, 2.8), k.p(1.75 * s, 0.7, 1.05));
        let hem = mix(knee, foot, 0.35);
        let d = (foot - knee).unit();
        o.push(add(union![0.4; Cone(hip, knee, 1.25, 0.98), Cone(knee, hem, 0.98, 0.9)], 0.4));
        o.push(add(union![0.3; Cone(knee, foot, 0.66, 0.46), Ellipsoid(mix(knee, foot, 0.4), v(0.7, 0.72, 0.8), basis(d, UP))], 0.1));
        o.push(add(hoop(hem, d, 0.78, cfg.pick(0.32, 0.44)), 0.06)); // breeches tied below the knee
        let (b, det) = foot_ops(cfg, foot, k.dir(0.42 * s, -1.0, 0.0), k.c[2] - 0.1, s, 0.0, 0.95, knee - foot);
        o.extend(b);
        o.extend(det);
    }
    o
}

/// Cape of reeds in three layers, open in front, over a short tunic.
fn clothes(cfg: &Cfg) -> Vec<Op> {
    let k = body();
    let mut o = vec![
        add(union![0.5; k.ell([0.0, 0.4, 4.5], [1.75, 1.5, 1.35]), k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), k.ell([0.0, -0.05, 7.8], [2.0, 1.45, 1.7])], 0.3),
        add(k.cone([0.0, 0.1, 8.8], [0.0, -0.9, 11.2], 0.95, 0.9), 0.35),
    ];
    // skirt of the tunic
    let hem = Gown { rows: vec![[3.0, 2.25, 2.05, 0.0, 0.1], [4.2, 1.95, 1.8, 0.0, 0.05], [5.2, 1.8, 1.72, 0.0, 0.0]], folds: |a: f64, z: f64| 0.14 * (5.2 - z).max(0.0) * 0.5 * (8.0 * a).cos(), frame: k };
    let belt = hem.band(-180.0, 180.0, 4.75, 0.12, cfg.pick(0.38, 0.5));
    // knife in its sheath at the left front
    let (p, n) = hem.on(52.0, 4.6, 0.45);
    let b = Local(p, basis(k.dir(0.25, 0.1, 1.0), n), 1.0);
    o.push(add(hem, 0.12));
    o.push(add(belt, 0.08));
    o.push(add(b.cone([0.0, 0.0, -2.0], [0.0, 0.0, 0.3], cfg.pick(0.34, 0.5), 0.52), 0.06));
    o.push(add(b.cuboid([0.0, 0.0, 0.45], [0.72, 0.4, 0.2], 0.12), 0.04));
    o.push(add(b.cone([0.0, 0.0, 0.5], [0.0, 0.0, 1.55], cfg.pick(0.34, 0.48), 0.44), 0.04));
    // rope coil at the right hip
    let (p, n) = (k.p(-1.75, -1.35, 3.9), k.dir(-0.75, -0.65, 0.12));
    o.extend(coil(cfg, &Local(p, basis(n, UP * -1.0), 1.0), 1.25, cfg.choose(3, 2)));

    let rows = vec![[2.6, 3.1, 2.75, 0.0, 0.35], [5.0, 2.85, 2.45, 0.0, 0.3], [7.2, 2.65, 2.1, 0.0, 0.2], [8.7, 2.25, 1.7, 0.0, 0.1], [9.7, 1.25, 1.15, 0.0, 0.05]];
    let cape = Gown { rows, folds: |a: f64, _: f64| 0.1 * (18.0 * a).cos(), frame: k };
    let (lo, hi) = crate::sdf::Prim::bbox(&cape);
    let n = cfg.choose(21, 11);
    let mut reeds = Vec::new();
    for (row, (z0, len)) in [(5.0, 3.1), (7.3, 3.3), (9.3, 3.2)].into_iter().enumerate() {
        for i in 0..n {
            let j = (i * 7 + row * 5) % 11;
            let a = 52.0 + 256.0 * (i as f64 + 0.5 * (row % 2) as f64) / (n as f64 - 0.5);
            let z1 = z0 - len * (0.86 + 0.028 * j as f64);
            let line = [cape.on(a, z0, 0.0).0, cape.on(a + 1.0, 0.5 * (z0 + z1), 0.2).0, cape.on(a + 0.4 * (j as f64 - 5.0), z1.max(2.0), 0.42).0];
            reeds.push(add(curve(&line, &[0.36, cfg.pick(0.4, 0.52), cfg.pick(0.27, 0.5)]), cfg.pick(0.05, 0.12)));
        }
    }
    o.push(add(Func(move |p: V3| smax(crate::sdf::Prim::at(&cape, p), -0.55 - k.local(p)[1], 0.2), lo, hi), 0.08));
    o.extend(reeds);
    // cord of the necklace with teeth of several sizes
    let ring = |a: f64, r: f64, z: f64| { let (s, c) = a.to_radians().sin_cos(); [r * s, -0.25 - r * c, z - 0.45 * c] };
    let cord: Vec<[f64; 3]> = linspace(-180.0, 180.0, 29).map(|a| ring(a, 1.24, 9.5)).collect();
    o.push(add(k.tube(&cord, &[cfg.pick(0.3, 0.44)]), 0.06));
    let m = cfg.choose(7, 5);
    for (i, a) in linspace(-72.0, 72.0, m).enumerate() {
        let long = if i % 2 == 0 { 0.85 } else { 1.15 };
        let (p, mut q) = (ring(a, 1.3, 9.45), ring(a, 1.75, 9.45));
        q[2] -= long;
        o.push(add(k.cone(p, q, cfg.pick(0.3, 0.44), cfg.tip(0.13)), 0.03));
    }
    o
}

/// Crossed arms, each hand pointing its own way; on one finger a firefly has settled.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let k = body();
    let mut o = Vec::new();
    let long = cfg.pick(0.3, 0.5);
    for (s, wrist, pole, fwd) in [
        (-1.0, [2.7, -3.0, 6.7], [-1.0, -0.6, -0.8], [1.0, -0.22, 0.04]),
        (1.0, [-2.7, -3.4, 8.1], [1.0, -0.6, 0.0], [-1.0, -0.18, 0.16]),
    ] {
        let sh = k.p(2.0 * s, -0.1, 8.35);
        let (e, w) = two_bone(sh, k.p(wrist[0], wrist[1], wrist[2]), 3.35, 3.35, k.dir(pole[0], pole[1], pole[2]));
        o.extend(sleeved(cfg, sh, e, w, 0.68));
        let f = k.dir(fwd[0], fwd[1], fwd[2]).unit();
        // back of the hand up, the index straight, the others folded into the palm
        let c = w + f * 0.75;
        o.push(add(Cone(w - f * 0.2, c, 0.44, 0.5), 0.12));
        let palm = UP * -1.0 + k.dir(0.0, 0.35, 0.0);
        o.extend(hand(cfg, c, f, palm, 0.86, s > 0.0, [(0.0, 1.3), (82.0, 1.1), (86.0, 1.05), (88.0, 1.0)], 0.7));
        // the pointing finger once more, bony and with a claw
        let pn = palm.perp(f);
        let sd = pn.cross(f) * -s;
        let root = c + sd * (-0.63 * 0.86) + f * 0.6;
        let d = (f + sd * -0.14).unit();
        let tip = root + d * 1.95;
        o.push(add(Cone(root, tip, long, long), 0.05));
        o.push(add(Sphere(root + d * 0.75, long + 0.07), 0.05));
        o.push(add(Cone(tip, tip + d * 0.65 - UP * 0.12, long * 0.95, cfg.tip(0.1)), 0.03));
        if s < 0.0 {
            o.extend(firefly(cfg, &Local(tip - d * 0.35 + UP * (long - 0.12), k.r * rot(0.0, 0.0, 40.0), 0.85)));
        }
    }
    o
}

/// Head with a lily pad for a hat, its flower at the side.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = goblin::head_ears(cfg, &l, Mood::Grin, [[4.7, 1.5, 0.1], [4.5, 1.8, 1.3]]);
    let m = Local(l.p(0.0, 0.35, 2.1), l.r * rot(9.0, -7.0, 0.0), l.s);
    let t = cfg.pick(0.3, 0.46);
    let veins = cfg.pick(0.09, 0.07);
    let pad = move |p: V3| {
        let q = m.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[0].atan2(-q[1]));
        // notch at his left back
        let b = (a - 2.45).abs();
        let notch = r * (0.17 - b).min(1.0);
        let z = 0.28 - 0.075 * r * r + 0.11 * (3.0 * a + 0.6).sin() * (r / 2.8).powi(2);
        let rib = veins * (11.0 * a).cos().max(0.0).powi(3) * (r / 1.2).min(1.0);
        smax(smax((q[2] - z).abs() - t - rib, r - 2.85, 0.12), notch, 0.1) * 0.8
    };
    let (c, e) = (m.p(0.0, 0.0, 0.0), V3::splat(3.5));
    o.push(add(m.ell([0.0, 0.0, -0.45], [1.5, 1.6, 0.75]), 0.1));
    o.push(add(Func(pad, c - e, c + e), 0.05));
    // water lily
    let f = Local(m.p(1.35, 0.7, 0.45), m.r * rot(-8.0, 16.0, 0.0), 1.0);
    o.push(add(f.ell([0.0, 0.0, 0.2], [0.5, 0.5, 0.45]), 0.06));
    for (n, r, h) in cfg.choose(vec![(8, 1.15, 0.75), (5, 0.65, 1.15)], vec![(5, 1.05, 0.95)]) {
        for a in round(n, 0.3 * h) {
            o.push(add(f.cone([0.25 * a.cos(), 0.25 * a.sin(), 0.1], [r * a.cos(), r * a.sin(), h], cfg.pick(0.32, 0.45), cfg.pick(0.24, 0.42)), 0.04));
        }
    }
    o
}

/// The pole on his back, bent over his head, and the lantern on it.
fn lantern(cfg: &Cfg) -> Vec<Op> {
    let k = body();
    let r = cfg.r_haft(0.45);
    let p = |q: [f64; 3]| k.p(q[0], q[1], q[2]);
    let mut o = vec![add(curve(&[p([1.3, 2.9, 2.2]), p([0.7, 2.55, 8.4]), p([-0.7, 2.35, 14.4]), p([-2.7, -1.2, 17.6]), p(TIP)], &[r + 0.1, r + 0.08, r + 0.04, r, r]), 0.05)];
    for z in [5.2, 8.2] {
        // tied to his back
        let c = mix(p([1.3, 2.9, 2.2]), p([0.7, 2.55, 8.4]), (z - 2.2) / 6.2);
        for d in [-0.3, 0.3] {
            o.push(add(hoop(c + UP * d, UP, r + 0.15, cfg.pick(0.29, 0.42)), 0.06));
        }
    }
    o.push(add(Sphere(p(TIP), r + 0.18), 0.05));
    let l = Local(p(TIP) - UP * 1.0, k.r, 1.0);
    o.push(add(hoop(l.p(0.0, 0.0, 0.15), l.dir(1.0, 0.0, 0.0), 0.55, cfg.pick(0.3, 0.42)), 0.04)); // ring
    o.push(add(l.disc([0.0, 0.0, -1.35], [0.0, 0.0, -0.45], 1.15, 0.4, 0.1), 0.05)); // roof
    o.push(add(l.disc([0.0, 0.0, -3.75], [0.0, 0.0, -3.3], 1.08, 1.08, 0.1), 0.04));
    o.push(add(l.cone([0.0, 0.0, -3.4], [0.0, 0.0, -1.3], 0.72, 0.72), 0.04)); // glass
    for a in round(4, TAU / 8.0) {
        let (x, y) = (0.86 * a.cos(), 0.86 * a.sin());
        o.push(add(l.cone([x, y, -3.4], [x, y, -1.2], cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.04));
    }
    if !cfg.fdm {
        // the fireflies in it
        for (a, z) in [(-1.5f64, -2.1), (-0.1, -2.7), (1.6, -2.3), (3.1, -2.6), (-1.7, -2.95)] {
            o.push(add(l.ell([0.72 * a.cos(), 0.72 * a.sin(), z], [0.2, 0.2, 0.27]), 0.03));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const WATER: &[[f64; 4]] = &[[0.0, 0.0, 60.0, 60.0]];
    let mut ops = vec![mire(cfg, DIAM, 1800, WATER, &[(8.1, 3.4), (7.4, -6.2), (-5.4, -9.2)])];
    ops.extend(punt(cfg));
    ops.extend(deck(cfg, DIAM, DECK, DOCK, FRONT));
    ops.extend(piles(cfg));
    ops.extend(signpost(cfg));
    // a lily pad on the water
    let pad = Local(at(7.4, -6.2, POOL), rot(0.0, 0.0, 20.0), 1.0);
    ops.push(add(pad.disc([0.0, 0.0, -0.3], [0.0, 0.0, cfg.pick(0.35, 0.45)], 1.9, 1.9, 0.12), 0.04));
    ops.push(sub(pad.cone([0.3, -0.3, 0.45], [2.0, -1.6, 0.45], 0.2, 0.6), 0.05));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(lantern(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.7)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.1), DIAM)?, &[("crown", crown)])
}
