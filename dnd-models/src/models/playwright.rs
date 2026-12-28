//! Playwright (#1728), Medium NPC, 25 mm base: he plays all the parts himself to an empty stage. The skull on his palm is
//! the king and wears a crown folded from a page of the script; his own lines he has crushed in the other fist.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::*;
use crate::kits::folk::*;
use crate::kits::person::{open_hand, skull};
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the stage boards and of the bundle of plays above the base top.
const STAGE: f64 = 0.9;
const PLAYS: f64 = 2.9;
const LEGS: (f64, f64) = (4.3, 4.2);
const ARMS: (f64, f64) = (4.1, 4.0);

/// As he stands: -Y ahead of him, x > 0 his left; turned a little toward the skull.
fn stand() -> Local {
    Local(at(-0.3, 1.5, STAGE), rot(0.0, 0.0, 14.0), 1.0)
}
/// Trunk: leans back from the skull. z counts from the soles.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(-5.0, -4.0, 6.0);
    Local(b.p(0.0, -0.3, 8.9) - m * v(0.0, 0.0, 8.9), m, 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(0.1, -0.45, 19.5), stand().r * rot(-6.0, 5.0, 34.0), 0.95)
}
/// The palm under the skull.
fn palm() -> V3 {
    stand().p(7.3, -4.4, 16.6)
}

// ---------------------------------------------------------------- stage

fn boards(cfg: &Cfg) -> Op {
    let grain = Noise2::new(1.1, 1728);
    let deep = cfg.pick(0.3, 0.4);
    let fine = cfg.pick(0.07, 0.0);
    ground(base_dims(DIAM).2, 1.6, move |x, y| {
        let row = (x / 2.9 + 0.5).floor();
        let u = x - 2.9 * row;
        let end = (y + 3.7 * row).rem_euclid(11.0);
        let gap = (1.45 - u.abs()).min(end.min(11.0 - end));
        STAGE + 0.06 * (3.0 * row).sin() + fine * grain.at(3.0 * x, 0.35 * y) - deep * (1.0 - gap / 0.2).clamp(0.0, 1.0)
    })
}

/// Bundle of older plays, tied with string, under his left foot.
fn plays(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let l = Local(b.p(1.9, -4.3, 0.0), b.r * rot(0.0, 0.0, -9.0), 1.0);
    let mid = 0.5 * (PLAYS - STAGE);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, mid - 0.45], [1.75, 2.65, 0.62], 0.1), 0.02),
        add(l.cuboid_r([0.06, -0.05, mid + 0.5], [1.7, 2.55, 0.5], 0.1, rot(0.0, 0.0, 4.0)), 0.02),
    ];
    if !cfg.fdm {
        // edges of the pages
        for z in linspace(0.35, 2.0 * mid - 0.3, 6) {
            for s in [-1.0, 1.0] {
                o.push(sub(l.tube(&[[s * 1.8, -2.4, z], [s * 1.78, 0.0, z + 0.05], [s * 1.8, 2.4, z]], &[0.08]), 0.02));
            }
            o.push(sub(l.tube(&[[-1.55, -2.68, z], [0.0, -2.66, z - 0.04], [1.55, -2.68, z]], &[0.08]), 0.02));
        }
    }
    let r = cfg.pick(0.27, 0.42);
    let top = 2.0 * mid;
    for y in [-1.75, 1.75] {
        o.push(add(l.tube(&[[-1.85, y, 0.0], [-1.85, y, top - 0.15]], &[r]), 0.04));
        o.push(add(l.tube(&[[1.85, y, 0.0], [1.85, y, top - 0.15]], &[r]), 0.04));
        o.push(add(l.tube(&[[-1.85, y, top - 0.1], [1.85, y, top - 0.1]], &[r]), 0.04));
    }
    o
}

/// Theater mask: a face 4.2 high that looks along -Y of l. mood: +1 laughs, -1 weeps.
fn mask(cfg: &Cfg, l: &Local, mood: f64) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [1.75, 0.95, 2.15]), 0.05), add(l.ell([0.0, -0.8, -0.05], [0.36, 0.42, 0.62]), 0.15)];
    let r = cfg.pick(0.26, 0.36);
    for s in [-1.0, 1.0] {
        // brow and the eye below it: arched for comedy, slanting for tragedy
        let (z0, z1, z2) = if mood > 0.0 { (0.95, 1.4, 0.85) } else { (1.4, 1.1, 0.55) };
        o.push(add(l.tube(&[[s * 0.3, -0.86, z0], [s * 0.8, -0.74, z1], [s * 1.3, -0.5, z2]], &[r, r, 0.8 * r]), 0.08));
        o.push(add(l.ell([s * 0.95, -0.65, -0.5], [0.5, 0.35, 0.42]), 0.2));
        o.push(sub(l.tube(&[[s * 0.42, -0.98, 0.48 - 0.12 * mood], [s * 0.78, -0.92, 0.48 + 0.2 * mood], [s * 1.15, -0.72, 0.42 - 0.12 * mood]], &[cfg.pick(0.27, 0.34)]), 0.05));
        // ribbon
        let q = if mood > 0.0 { [[s * 1.65, 0.1, 0.4], [s * 2.3, 0.35, -0.1], [s * 2.6, 0.5, -1.1], [s * 3.1, 0.75, -1.6]] } else { [[s * 1.65, 0.1, 0.4], [s * 2.2, 0.4, 0.9], [s * 2.9, 0.6, 0.7], [s * 3.2, 0.7, 1.5]] };
        o.push(add(l.tube(&q, &[cfg.pick(0.32, 0.46)]), 0.06));
        if mood < 0.0 {
            o.push(add(l.sphere([s * 0.92, -0.95, -0.35], cfg.pick(0.24, 0.36)), 0.05)); // tear
        }
    }
    o.push(sub(l.tube(&[[-0.85, -0.72, -1.05 + 0.3 * mood], [-0.4, -0.92, -1.12 - 0.12 * mood], [0.0, -0.95, -1.12 - 0.25 * mood], [0.4, -0.92, -1.12 - 0.12 * mood], [0.85, -0.72, -1.05 + 0.3 * mood]], &[0.2, cfg.pick(0.3, 0.36), 0.2]), 0.06));
    o
}

/// The two masks, balls of paper, a page with writing, the inkwell he has kicked over.
fn litter(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // tragedy flat on the boards, comedy leaning on it
    o.extend(mask(cfg, &Local(at(-6.7, -4.3, STAGE + 0.35), rot(-78.0, 0.0, -24.0), 1.0), -1.0));
    o.extend(mask(cfg, &Local(at(-3.6, -6.6, STAGE + 1.05), rot(-48.0, 0.0, 12.0), 1.0), 1.0));
    for (i, (x, y, r)) in [(-7.6, 1.2, 1.05), (7.3, -3.6, 0.95), (5.9, 4.4, 1.15), (0.9, 8.4, 0.9)].into_iter().enumerate() {
        let i = i as u64;
        o.push(add(boulder(at(x, y, STAGE + 0.7 * r), v(r, 0.92 * r, 0.88 * r), rot(25.0 * i as f64, 40.0, 70.0 * i as f64), 1730 + i), 0.05));
    }
    let t = cfg.pick(0.22, 0.36);
    let page = Local(at(5.6, -7.2, STAGE + t - 0.12), rot(0.0, 0.0, 32.0), 1.0);
    o.push(add(page.cuboid([0.0, 0.0, 0.0], [1.3, 1.75, t], 0.05), 0.02));
    if !cfg.fdm {
        for (i, y) in linspace(1.3, -1.3, 6).enumerate() {
            o.push(sub(page.tube(&[[-0.95, y, t], [0.0, y + 0.06, t], [[0.95, 0.4][i % 2], y, t]], &[0.09]), 0.02));
        }
    }
    let w = Local(at(-4.7, 6.3, STAGE + 0.75), rot(0.0, 84.0, 20.0), 1.0);
    o.push(add(w.disc([0.0, 0.0, -1.0], [0.0, 0.0, 0.55], 0.95, 0.85, 0.15), 0.06));
    o.push(add(w.cone([0.0, 0.0, 0.5], [0.0, 0.0, 1.1], 0.5, 0.5), 0.1));
    o.push(add(hoop(w.p(0.0, 0.0, 1.15), w.dir(0.0, 0.0, 1.0), 0.45, cfg.pick(0.27, 0.36)), 0.04));
    for (x, y, r) in [(-2.7, 6.9, 1.0), (-1.7, 7.3, 0.75), (-2.3, 6.1, 0.6)] {
        o.push(add(Ellipsoid(at(x, y, STAGE), v(r, 0.85 * r, cfg.pick(0.24, 0.34)), M3::ID), 0.25));
    }
    o
}

// ---------------------------------------------------------------- the man

const ROWS: [[f64; 5]; 8] = [[8.0, 1.95, 1.65, 0.0, 0.1], [9.4, 1.95, 1.6, 0.0, 0.1], [11.2, 1.7, 1.4, 0.0, 0.0], [13.4, 2.05, 1.6, 0.0, -0.05], [15.0, 2.3, 1.5, 0.0, 0.1], [16.2, 1.7, 1.2, 0.0, 0.2], [17.0, 1.05, 0.98, 0.0, 0.15], [17.5, 0.98, 0.9, 0.0, 0.1]];

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    // jerkin, unlaced and hanging open
    let vest = Gown {
        rows: ROWS[..7].iter().enumerate().map(|(i, r)| [if i == 0 { 7.1 } else { r[0] - 0.1 }, r[1] + if i == 0 { 0.75 } else { 0.36 }, r[2] + if i == 0 { 0.75 } else { 0.36 }, r[3], r[4]]).collect(),
        folds: |a: f64, z: f64| 0.16 * ((10.0 - z) / 3.0).clamp(0.0, 1.0) * (6.0 * a).cos(),
        frame: t,
    };
    let open = |z: f64| interp(z, &[(7.0, 42.0), (10.5, 27.0), (13.0, 32.0), (15.0, 44.0), (16.9, 75.0)]);
    let edges = [-1.0, 1.0].map(|s| curve(&vest.line(&[7.4, 9.0, 10.5, 12.0, 13.5, 14.8, 15.8].map(|z| (s * open(z), z)), -0.05), &[cfg.pick(0.32, 0.46)]));
    let hem = vest.band(open(7.3), 360.0 - open(7.3), 7.35, 0.0, cfg.pick(0.32, 0.46));
    let eyes: Vec<V3> = [9.0, 10.5, 12.0, 13.5].iter().flat_map(|&z| [-1.0, 1.0].map(|s| vest.on(s * (open(z) + 9.0), z, 0.1).0)).collect();
    let back = [-1.0, 1.0].map(|s| curve(&vest.line(&[(180.0 + s * 14.0, 15.4), (180.0 + s * 30.0, 12.0), (180.0 + s * 22.0, 7.6)], 0.05), &[0.1]));
    let mut o = vec![add(vest, 0.1)];
    if !cfg.fdm {
        o.extend(back.into_iter().map(|q| sub(q, 0.05)));
    }
    o.push(front_opening(t, 6.6, 17.6, open));
    // shirt, open to the breastbone
    let shirt = Gown {
        rows: ROWS.to_vec(),
        folds: |a: f64, z: f64| 0.09 * (5.0 * a + 0.9 * z).cos() * ((z - 9.0) / 2.0).clamp(0.0, 1.0) * ((16.0 - z) / 2.0).clamp(0.0, 1.0),
        frame: t,
    };
    let slit = curve(&shirt.line(&[(-14.0, 17.0), (-9.0, 15.4), (0.0, 13.4)], 0.12), &[cfg.pick(0.3, 0.42)]);
    let slit2 = curve(&shirt.line(&[(14.0, 17.0), (9.0, 15.4), (0.0, 13.4)], 0.12), &[cfg.pick(0.3, 0.42)]);
    let bare = curve(&shirt.line(&[(0.0, 16.6), (0.0, 15.2), (0.0, 14.1)], 0.1), &[0.42, 0.34, 0.15]);
    let belt = shirt.band(-180.0, 180.0, 9.0, 0.1, cfg.pick(0.42, 0.52));
    let buckle = shirt.on(4.0, 9.0, 0.35);
    o.push(add(shirt, 0.05));
    o.push(sub(bare, 0.12));
    o.extend([slit, slit2].map(|q| add(q, 0.08)));
    // falling collar, its points spread
    for s in [-1.0, 1.0] {
        let p = [[s * 0.35, 1.25, 17.35], [s * 1.3, 0.5, 17.1], [s * 1.35, -0.85, 16.6], [s * 1.5, -1.75, 15.5]];
        o.push(add(t.tube(&p, &[cfg.pick(0.4, 0.5), 0.5, 0.58, cfg.pick(0.32, 0.5)]), 0.12));
    }
    o.push(add(belt, 0.06));
    o.push(add(hoop(buckle.0, buckle.1, 0.55, cfg.pick(0.27, 0.38)), 0.04));
    for e in edges {
        o.push(add(e, 0.06));
    }
    o.push(add(hem, 0.08));
    if !cfg.fdm {
        o.extend(eyes.into_iter().map(|p| add(Sphere(p, 0.26), 0.03)));
    }
    // left foot up on the plays, right leg stretched back
    for (s, foot, turn) in [(1.0, [1.6, -3.1, PLAYS - STAGE], 6.0), (-1.0, [-1.8, 2.3, 0.0], -38.0)] {
        let fwd = b.r * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        let (l, _) = leg(cfg, t.p(0.95 * s, 0.1, 8.9), b.p(foot[0], foot[1], foot[2] + sole(0.95)), fwd, fwd + b.dir(0.3 * s, 0.0, 0.0), LEGS, 0.95, false);
        o.extend(l);
    }
    o.push(add(Ellipsoid(t.p(0.0, 0.2, 8.6), v(2.0, 1.65, 1.2), t.r), 0.4));
    o
}

/// Left arm out, the skull on the open palm, with its paper crown.
fn king(cfg: &Cfg) -> Vec<Op> {
    let (b, t, c) = (stand(), trunk(), palm());
    let sh = t.p(2.15, 0.15, 14.9);
    let fwd = b.dir(0.75, -0.75, 0.1);
    let (e, w) = two_bone(sh, c - fwd * 1.15 - UP * 0.1, ARMS.0, ARMS.1, b.dir(0.3, 0.3, -1.0));
    let mut o = ruffled_sleeve(cfg, sh, e, w);
    o.push(add(Cone(w, c, 0.6, 0.5), 0.2));
    o.extend(open_hand(cfg, c, fwd, UP, 1.25, 0.16, 0.45, true));
    let s = 0.86;
    let l = Local(c + UP * (0.25 + 3.4 * s) + fwd * 0.2, rot(-4.0, 0.0, -38.0), s);
    o.extend(skull(cfg, l.c, l.r, s, true));
    // crown: a strip of paper cut in points, one of them bent over
    let th = cfg.pick(0.24, 0.4);
    let k = l;
    let crown = move |p: V3| {
        let q = k.local(p) - v(0.0, 0.25, 1.0);
        let q = rot(-10.0, 6.0, 0.0).inv(q);
        let (r, a) = (q[0].hypot(q[1] * 0.88), q[0].atan2(-q[1]));
        let saw = (7.0 * a / PI).rem_euclid(2.0);
        let top = 1.35 + 1.25 * (1.0 - (saw - 1.0).abs());
        smax((r - 1.8 - 0.14 * q[2]).abs() - th, smax((q[2] - top) * 0.6, 0.1 - q[2], 0.05), 0.08) * k.s * 0.85
    };
    o.push(add(Func(crown, l.p(0.0, 0.2, 2.2) - V3::splat(3.1), l.p(0.0, 0.2, 2.2) + V3::splat(3.1)), 0.05));
    o
}

/// Right arm flung down and back, the pages of his part crushed in the fist.
fn script(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let c = b.p(-7.4, 3.0, 8.4);
    let axis = b.dir(-0.25, -0.75, 0.62);
    let sh = t.p(-2.15, 0.15, 14.9);
    let (e, w, out) = reach(sh, c, axis, 0.55, ARMS, b.dir(-1.0, 0.8, 0.1));
    let mut o = ruffled_sleeve(cfg, sh, e, w);
    o.extend(hold(cfg, w, c, axis, out, 0.55, 1.0, 1.0));
    // three sheets, pinched in the hand and spread at both ends
    let m = basis(axis, out);
    let th = cfg.pick(0.26, 0.42);
    for (i, (turn, lo, hi)) in [(-14.0, -2.5, 3.9), (4.0, -3.0, 3.5), (20.0, -2.7, 4.2)].into_iter().enumerate() {
        let l = Local(c, m * rot(0.0, 0.6 * turn, turn), 1.0);
        let ph = 1.7 * i as f64;
        let sheet = move |p: V3| {
            let q = l.local(p);
            let far = ((q[2].abs() - 0.7) / 2.2).clamp(0.0, 1.0);
            let wide = 0.45 + 1.15 * far;
            let y = q[1] - far * (0.32 * (2.1 * q[0] + ph).sin() + 0.25 * (1.5 * q[2] + ph).cos());
            smax(smax(q[0].abs() - wide, (q[2] - hi).max(lo - q[2]), 0.1), y.abs() - th, 0.08) * 0.75
        };
        let e = V3::splat(4.6);
        o.push(add(Func(sheet, c - e, c + e), 0.08));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 16.2), l.p(0.0, 0.45, -1.2), 0.95, 0.88), 0.2)];
    o.extend(face(cfg, &l, Mouth::Grit, (0.0, 0.06), (1.05, 0.38), 0.7));
    o.extend(talking(cfg, &l, 0.5, 0.42));
    o.extend(brows(cfg, &l, [(0.62, 0.72), (0.85, 1.12)], 0.17));
    // thin mustache, turned up
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.08, -2.3, -0.86], [s * 0.55, -2.18, -0.92], [s * 1.0, -1.88, -0.72]], &[cfg.pick(0.17, 0.27), cfg.pick(0.16, 0.26), cfg.pick(0.1, 0.25)]), 0.05));
    }
    // ink: a smear and two drops on the chin
    if !cfg.fdm {
        o.push(add(l.tube(&[[0.2, -1.98, -2.2], [0.5, -1.82, -2.1], [0.75, -1.6, -1.9]], &[0.16, 0.2, 0.12]), 0.04));
        for (x, y, z) in [(0.05, -1.95, -2.42), (0.9, -1.4, -2.1)] {
            o.push(add(l.sphere([x, y, z], 0.16), 0.03));
        }
    }
    // hair to the collar, tossed back
    o.push(add(l.ell([0.0, 0.4, 0.6], [1.95, 2.0, 2.0]), 0.1));
    let n = cfg.choose(15, 8);
    for (i, a) in linspace(88.0, 272.0, n).enumerate() {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = |r: f64, z: f64| [r * s, 0.25 - 1.08 * r * c, z];
        let w = 0.22 * [1.0, -1.0, 0.4][i % 3];
        o.extend(lock(cfg, &l, &[q(1.5, 1.75), q(2.05, 0.7), q(2.05 + w, -0.6), q(2.0 - w, -1.7), q(2.55 + w, -2.6)], [-c, s, 0.0], 0.24, 2, (0.38, 0.26), 0.08));
    }
    for (i, x) in linspace(-1.2, 1.2, cfg.choose(6, 4)).enumerate() {
        let up = 0.28 * [1.0, 0.0, 0.6][i % 3];
        o.extend(lock(cfg, &l, &[[0.9 * x, -1.65, 1.5], [1.15 * x, -1.5, 2.45 + up], [1.3 * x, 0.1, 2.75 + 0.5 * up - 0.25 * x * x], [1.4 * x, 1.9, 1.5]], [1.0, 0.0, 0.0], 0.24, 2, (0.38, 0.32), 0.08));
    }
    // quill behind the right ear
    let (a, e) = ([-1.95, -1.35, 0.35], [-2.75, 3.4, 2.5]);
    o.push(add(l.tube(&[a, [-2.25, 0.3, 0.95], e], &[cfg.pick(0.3, 0.45), cfg.pick(0.32, 0.46), cfg.pick(0.26, 0.42)]), 0.08));
    let ax = (l.p(e[0], e[1], e[2]) - l.p(-2.25, 0.3, 0.95)).unit();
    let m = basis(ax, l.dir(1.0, 0.0, 0.0));
    let c = l.p(-2.58, 2.2, 1.95);
    o.push(add(Ellipsoid(c, v(0.85, cfg.pick(0.3, 0.44), 1.75), m), 0.08));
    if !cfg.fdm {
        for z in [-0.7, 0.0, 0.7] {
            for s in [-1.0, 1.0] {
                for y in [-0.3, 0.3] {
                    o.push(sub(Cone(c + m * v(s * 0.15, y, z), c + m * v(s * 0.85, y, z + 0.45), 0.07, 0.09), 0.03));
                }
            }
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![boards(cfg)];
    ops.extend(plays(cfg));
    ops.extend(litter(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(king(cfg));
    ops.extend(script(cfg));
    let crown = head_frame().p(0.0, 0.1, 2.75)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
