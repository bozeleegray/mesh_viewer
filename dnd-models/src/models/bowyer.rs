//! Bowyer (#1697), half-elf, Medium NPC, 25 mm base: one eye shut, he sights along a new bow that lies in the notch of the
//! tillering post. It would be dead straight if a wren had not sat down on the end of it.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::{brows, combed, leg, sole};
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::plumage::Plume;
use crate::kits::rustic::{apron, arm, basket, Hold};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Height of the ground over the base top.
const G: f64 = 0.3;
const SIDES: [f64; 2] = [-1.0, 1.0];
const LEGS: (f64, f64) = (4.35, 4.25);

// ---------------------------------------------------------------- frames

/// As he stands at the back of the base: -Y ahead of him, x > 0 his left; turned to the post.
fn stand() -> Local {
    Local(at(-4.8, 3.6, G), rot(0.0, 0.0, 48.0), 1.0)
}
/// Trunk, z from the soles: bent a little over the bow.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(5.0, 0.0, 0.0);
    Local(b.p(0.0, -0.1, 8.9) - m * v(0.0, 0.0, 8.9), m, 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(-0.2, -0.7, 19.5), stand().r * rot(4.0, 6.0, -4.0), 0.95)
}
/// Near end of the bow, against the cheek under his right eye, and where it lies in the notch of the post.
fn bow_ends() -> (V3, V3) {
    (head_frame().p(-0.8, -1.95, -0.62), stand().p(-0.7, -14.2, 16.9))
}
fn along() -> V3 {
    let (a, b) = bow_ends();
    (b - a).unit()
}
/// How far the bow runs beyond the notch.
const BEYOND: f64 = 3.0;

// ---------------------------------------------------------------- bow

fn bow(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = bow_ends();
    let (d, l) = (along(), (b - a).len() + BEYOND);
    // the limbs give a little under the wren
    let q: Vec<V3> = linspace(0.0, 1.0, 25).map(|t| a + d * (l * t) - UP * (0.35 * (t - 0.8).max(0.0) / 0.2)).collect();
    let r = |t: f64| cfg.r_haft(interp(t, &[(0.0, 0.46), (0.36, 0.6), (0.44, 0.78), (0.58, 0.78), (0.66, 0.6), (1.0, 0.46)]));
    let rs: Vec<f64> = linspace(0.0, 1.0, 25).map(r).collect();
    let mut o = vec![add(Tube::new(&q, &rs, true), 0.03)];
    // cord round the handle, a peg of horn at each end
    for t in cfg.choose(vec![0.45, 0.475, 0.5, 0.525, 0.55], vec![0.45, 0.55]) {
        o.push(add(hoop(a + d * (l * t), d, 0.76, cfg.pick(0.2, 0.3)), 0.04));
    }
    for (i, j) in [(0, 1), (24, 23)] {
        o.push(add(Sphere(q[i], cfg.pick(0.56, 0.62)), 0.05));
        o.push(sub(hoop(mix(q[i], q[j], 1.4), d, 0.56, cfg.pick(0.12, 0.16)), 0.04));
    }
    o
}

/// Wren on the end of the bow, its tail straight up, looking back at him along the stave.
fn wren(cfg: &Cfg) -> Vec<Op> {
    let d = along();
    let feet = bow_ends().1 + d * (BEYOND - 0.75) + UP * 0.1;
    let back = v(d[0], d[1], 0.0).unit();
    let l = Local(feet, M3([back.cross(UP), back, UP]), 1.0);
    let mut o = vec![
        add(l.ell_r([0.0, 0.05, 1.45], [0.88, 1.1, 0.88], rot(-14.0, 0.0, 0.0)), 0.06),
        add(l.sphere([0.0, -0.75, 2.25], 0.68), 0.15),
        add(l.cone([0.0, -1.2, 2.3], [0.0, -2.0, 2.42], cfg.pick(0.27, 0.44), cfg.pick(0.17, 0.4)), 0.06),
        add(l.tube(&[[0.0, 0.8, 1.7], [0.0, 1.25, 2.3], [0.0, 1.35, 3.3]], &[0.5, 0.42, cfg.pick(0.34, 0.48)]), 0.1),
    ];
    for s in SIDES {
        o.push(add(l.cone([s * 0.32, -0.1, 0.8], [s * 0.36, -0.1, -0.1], cfg.pick(0.31, 0.46), cfg.pick(0.31, 0.46)), 0.08));
        o.push(add(l.ell_r([s * 0.72, 0.3, 1.5], [0.32, 0.9, 0.55], rot(-22.0, 0.0, s * 8.0)), 0.06));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.5, -1.1, 2.42], 0.13), 0.02));
            for z in [1.3, 1.6] {
                o.push(sub(l.tube(&[[s * 1.04, 0.0, z], [s * 1.0, 0.5, z - 0.12], [s * 0.8, 1.0, z - 0.3]], &[0.08]), 0.03));
            }
        }
    }
    o
}

// ---------------------------------------------------------------- base

/// Tillering post: a notch on top for the bow, saw cuts down its side, wedges and stones round its foot.
fn post(cfg: &Cfg) -> Vec<Op> {
    let (_, b) = bow_ends();
    let g = H + G;
    let turn = rot(0.0, 0.0, 48.0);
    let top = b[2] + 0.55;
    let e = cfg.pick(0.78, 0.85);
    let c = v(b[0], b[1], 0.5 * (g + top));
    let mut o = vec![add(Cuboid(c, v(e, e, 0.5 * (top - g) + 0.2), 0.12, turn), 0.05)];
    // notches for longer and longer draws, on the side toward the viewer
    let front = turn * v(-1.0, 0.0, 0.0);
    for z in linspace(g + 5.0, top - 2.2, cfg.choose(6, 4)) {
        let p = v(b[0], b[1], z) + front * e;
        let across = turn * v(0.0, 1.0, 0.0);
        o.push(sub(Cone(p - across * 1.2, p + across * 1.2, cfg.pick(0.24, 0.32), cfg.pick(0.24, 0.32)), 0.05));
    }
    // a cord with the plumb stone, against the post
    let side = turn * v(0.0, -1.0, 0.0) * (e + 0.1);
    let hang = |z: f64| v(b[0], b[1], z) + side;
    let r = cfg.pick(0.3, 0.45);
    o.push(add(Cone(hang(top - 1.2), hang(g + 6.4), r, r), 0.06));
    o.push(add(hoop(v(b[0], b[1], top - 1.4), UP, e + 0.12, r), 0.06));
    o.push(add(Ellipsoid(hang(g + 5.8), v(0.62, 0.62, 0.95), M3::ID), 0.06));
    for (i, a) in round(5, 0.5).enumerate() {
        let r = 0.95 + 0.16 * (i % 3) as f64;
        o.push(add(boulder(v(b[0] + 1.5 * a.cos(), b[1] + 1.5 * a.sin(), g + 0.4), v(r, 0.85 * r, 0.8), rot(0.0, 0.0, a.to_degrees()), 1697 + i as u64), 0.08));
    }
    o
}

/// Shaving horse: x along the bench, its seat at -x, the head of the clamp over the bridge at +x.
fn horse_frame() -> Local {
    Local(at(-2.9, -7.3, G), rot(0.0, 0.0, -7.0), 1.0)
}
fn shaving_horse(cfg: &Cfg) -> Vec<Op> {
    let l = horse_frame();
    let mut o = vec![add(l.cuboid([0.0, 0.0, 2.9], [4.7, 0.95, 0.42], 0.15), 0.05)];
    for (x, y) in [(-3.7, -0.6), (-3.7, 0.6), (3.7, -0.6), (3.7, 0.6)] {
        o.push(add(l.cone([x, y, 2.8], [1.12 * x, 2.4 * y, -0.1], 0.5, 0.5), 0.1));
    }
    // sloping bridge on its block
    o.push(add(l.cuboid([2.9, 0.0, 3.75], [0.45, 0.85, 0.75], 0.1), 0.06));
    let slope = rot(0.0, -14.0, 0.0);
    o.push(add(l.cuboid_r([1.9, 0.0, 4.35], [2.2, 0.9, 0.34], 0.1, slope), 0.06));
    // clamp: two arms through the bench, a treadle under it, the head on the stave
    for s in SIDES {
        o.push(add(l.cone([2.2, s * 1.15, 6.3], [1.5, s * 1.15, 0.9], cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.06));
    }
    o.push(add(l.cone([1.5, -1.7, 0.95], [1.5, 1.7, 0.95], 0.5, 0.5), 0.06));
    o.push(add(l.cuboid_r([2.2, 0.0, 6.2], [0.68, 1.45, 0.62], 0.15, slope), 0.06));
    // the stave: shaved smooth toward the seat, bark on the rest
    let at_x = |x: f64| [x, 0.0, 5.05 + 0.25 * (x - 1.9)];
    o.push(add(l.cone(at_x(-1.9), at_x(2.4), cfg.r_haft(0.5), 0.62), 0.05));
    o.push(add(l.cone(at_x(2.4), at_x(4.6), 0.68, 0.72), 0.05));
    if !cfg.fdm {
        for a in round(6, 0.3) {
            let q = |x: f64| { let p = at_x(x); [p[0], p[1] + 0.71 * a.cos(), p[2] + 0.71 * a.sin()] };
            o.push(sub(l.tube(&[q(3.0), q(3.7), q(4.5)], &[0.09]), 0.03));
        }
        for y in [-0.45, 0.1, 0.5] {
            o.push(sub(l.tube(&[[-4.4, y, 3.33], [-2.5, y + 0.12, 3.33], [-0.6, y, 3.33]], &[0.08]), 0.03));
        }
    }
    // a long shaving still hanging from the stave
    let end = at_x(-1.3);
    let curl: Vec<[f64; 3]> = linspace(0.0, 1.0, 15)
        .map(|t| {
            let (s, c) = (TAU * 1.6 * t).sin_cos();
            [end[0] - 0.55 * s, -0.55 - 0.95 * t, end[2] - 0.45 - 0.55 * (1.0 - c) - 1.0 * t]
        })
        .collect();
    o.push(add(l.tube(&curl, &[cfg.pick(0.31, 0.46)]), 0.08));
    o
}

/// Curled shavings on the ground: a flat spiral standing on its edge.
fn shaving(cfg: &Cfg, x: f64, y: f64, turn: f64, r: f64) -> Op {
    let l = Local(at(x, y, G - 0.1), rot(0.0, 0.0, turn), 1.0);
    let line: Vec<[f64; 3]> = linspace(0.0, 1.0, 19)
        .map(|t| {
            let (s, c) = (TAU * 1.45 * t).sin_cos();
            let q = r * (1.0 - 0.42 * t);
            [q * s, 1.1 * t - 0.5, r - q * c]
        })
        .collect();
    add(l.tube(&line, &[cfg.pick(0.3, 0.46)]), 0.06)
}

/// Basket of goose feathers for the fletching, one of them blown out of it.
fn feathers(cfg: &Cfg) -> Vec<Op> {
    let c = at(5.0, 5.5, G - 0.15);
    let mut o = basket(cfg, c, 2.05, 2.9);
    let th = cfg.pick(0.32, 0.5);
    let mut plume = |root: V3, dir: V3, n: V3, len: f64| {
        let mut p = Plume::new(root, dir, n, len, cfg.pick(0.72, 0.85), th);
        p.barbs = cfg.pick(0.06, 0.0);
        p.sag = 0.35;
        o.push(add(p, 0.05));
    };
    let n = cfg.choose(8, 6);
    for (i, a) in round(n, 0.35).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let len = 3.7 + 0.45 * (i % 3) as f64;
        plume(c + d * 0.95 + UP * 1.5, d * 0.42 + UP, d * -1.0 + UP * 0.4, len);
    }
    plume(c + UP * 1.6, v(0.1, -0.12, 1.0), v(0.3, -1.0, 0.0), 4.7);
    plume(at(8.2, 0.9, G + 0.1), v(-0.7, 0.75, 0.05), v(0.0, -0.1, 1.0), 3.0);
    o
}

// ---------------------------------------------------------------- the bowyer

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let mut o = Vec::new();
    for (s, x, y, turn) in [(1.0, 1.6, -2.3, 10.0), (-1.0, -1.7, 1.1, -28.0)] {
        let fwd = b.r * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        o.extend(leg(cfg, t.p(1.05 * s, 0.05, 8.7), b.p(x, y, sole(1.0)), fwd, fwd, LEGS, 1.0, true).0);
    }
    let folds = |a: f64, z: f64| ((9.5 - z) / 4.0).clamp(0.0, 1.0) * (0.2 * (7.0 * a + (2.0 * a).sin()).cos() + 0.06 * (4.0 * a).cos());
    let tunic = Gown {
        rows: vec![[5.9, 3.05, 2.75, 0.0, 0.1], [7.6, 2.6, 2.3, 0.0, 0.1], [9.4, 2.2, 1.85, 0.0, 0.05], [11.2, 1.95, 1.65, 0.0, 0.0], [13.4, 2.3, 1.8, 0.0, -0.05], [15.0, 2.5, 1.7, 0.0, 0.1], [16.2, 1.8, 1.35, 0.0, 0.2], [17.0, 1.15, 1.08, 0.0, 0.15]],
        folds,
        frame: t,
    };
    let sheet = Gown {
        rows: vec![[4.6, 3.6, 3.4, 0.0, 0.0], [7.6, 2.9, 2.62, 0.0, 0.05], [9.4, 2.5, 2.15, 0.0, 0.05], [11.2, 2.25, 1.95, 0.0, 0.0], [13.4, 2.6, 2.1, 0.0, -0.05], [14.6, 2.75, 2.05, 0.0, 0.05]],
        folds: |a: f64, z: f64| ((9.0 - z) / 4.0).clamp(0.0, 1.0) * 0.12 * (5.0 * a + 0.4).cos(),
        frame: t,
    };
    let belt = 10.6;
    let mut trim = vec![
        add(tunic.band(-180.0, 180.0, 6.15, 0.0, cfg.pick(0.3, 0.42)), 0.08),
        add(sheet.band(-180.0, 180.0, belt, -0.08, cfg.pick(0.4, 0.52)), 0.08),
    ];
    for s in SIDES {
        // strap of the apron round the neck
        trim.push(add(t.tube(&[[s * 1.2, -1.95, 14.3], [s * 1.45, -1.0, 16.0], [s * 1.1, 0.9, 16.75], [0.0, 1.5, 16.6]], &[cfg.pick(0.32, 0.46)]), 0.1));
        // the bow of its string behind
        trim.push(add(t.tube(&[[0.0, 1.95, belt], [s * 0.85, 2.5, belt + 0.6], [s * 1.5, 2.3, belt], [s * 0.7, 2.2, belt - 0.4], [0.0, 1.95, belt]], &[cfg.pick(0.31, 0.48)]), 0.06));
        trim.push(add(t.tube(&[[0.0, 1.95, belt], [s * 0.5, 2.4, belt - 1.2], [s * 0.75, 2.6, belt - 2.3]], &[cfg.pick(0.32, 0.48)]), 0.08));
    }
    // a coiled bowstring on the belt in front of the left hip
    let (p, n) = sheet.on(52.0, belt - 1.35, 0.15);
    for (r, w) in cfg.choose(vec![(1.05, 0.0), (0.8, 0.12)], vec![(0.95, 0.0)]) {
        trim.push(add(hoop(p + n * w, n, r, cfg.pick(0.27, 0.42)), 0.06));
    }
    o.push(add(tunic, 0.2));
    o.push(add(Cone(t.p(0.0, 0.2, 16.4), l.p(0.0, 0.4, -1.2), 1.12, 1.05), 0.3));
    o.extend(apron(cfg, sheet, &[(4.6, 1.75), (7.6, 1.7), (10.6, 1.45), (14.6, 1.1)]));
    o.extend(trim);
    o.extend(arrows(cfg));
    o
}

/// Bundle of finished arrows at his right hip, tied twice, the feathers behind his shoulder.
fn arrows(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (a, b) = (t.p(-2.5, 1.35, 6.3), t.p(-2.15, 3.1, 14.6));
    let d = (b - a).unit();
    let m = basis(d, UP * -1.0);
    let mut o = Vec::new();
    let r = cfg.pick(0.45, 0.52);
    let n = cfg.choose(5, 3);
    let wide = cfg.pick(0.72, 0.68);
    for (i, w) in round(n, 0.4).enumerate() {
        let off = m.0[0] * (wide * w.cos()) + m.0[1] * (wide * w.sin());
        let up = d * (0.35 * (i % 3) as f64);
        o.push(add(Cone(a + off, b + off * 1.25 + up, r, r), 0.04));
        // blunt heads below, three vanes above
        o.push(add(Cone(a + off + d * 0.2, a + off * 0.85 - d * 0.9, r + 0.1, cfg.pick(0.26, 0.45)), 0.05));
        if !cfg.fdm {
            for k in round(3, 0.7 * i as f64) {
                let x = m.0[0] * k.cos() + m.0[1] * k.sin();
                let c = b + off * 1.25 + up - d * 1.3;
                o.push(add(Ellipsoid(c + x * 0.45, v(0.31, 0.5, 1.15), basis(d, x)), 0.04));
            }
        } else {
            let c = b + off * 1.25 + up - d * 1.2;
            o.push(add(Ellipsoid(c, v(0.85, 0.85, 1.3), m), 0.08));
        }
    }
    for u in [2.3, 4.6] {
        o.push(add(hoop(a + d * u, d, wide + r - 0.1, cfg.pick(0.28, 0.42)), 0.06));
    }
    // held against the belt
    o.push(add(Cone(t.p(-1.8, 0.6, 10.5), a + d * 4.4, 0.55, 0.55), 0.12));
    o
}

/// Left hand under the bow, a leather guard on the forearm; the drawknife hangs from the right.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let d = along();
    let left = Hold { c: bow_ends().0 + d * 3.0, axis: d, rh: cfg.r_haft(0.55), out: b.dir(0.35, 0.35, -1.0), thumb: 1.0 };
    let (mut o, e, w) = arm(cfg, t.p(2.3, 0.1, 15.0), left, b.dir(0.9, 0.1, -1.0), 0.95, 1.0);
    let a = (w - e).unit();
    o.push(add(Cone(mix(e, w, 0.3), mix(e, w, 0.92), 1.08, 0.82), 0.05));
    for u in [0.32, 0.9] {
        o.push(add(hoop(mix(e, w, u), a, interp(u, &[(0.3, 1.05), (0.92, 0.8)]), cfg.pick(0.27, 0.36)), 0.05));
    }
    if !cfg.fdm {
        // laced on the outer side
        let n = b.dir(1.0, 0.0, 0.2).perp(a).unit();
        let x = a.cross(n);
        for (i, u) in linspace(0.42, 0.8, 4).enumerate() {
            let s = if i % 2 == 0 { 0.4 } else { -0.4 };
            let (p, r) = (mix(e, w, u), 1.02 - 0.25 * (u - 0.3));
            o.push(add(Cone(p + n * (r * 0.95) - x * s, p + n * (r * 0.95) + x * s + a * 0.3, 0.16, 0.16), 0.03));
        }
    }
    // drawknife: a handle in the fist, the blade down from it, the other handle
    let (c, ax) = (b.p(-4.5, -1.7, 8.3), b.dir(0.1, -1.0, -0.12).unit());
    let r = cfg.r_haft(0.5);
    let right = Hold { c, axis: ax, rh: r, out: b.dir(-1.0, 0.1, 0.5), thumb: 1.0 };
    o.extend(arm(cfg, t.p(-2.3, 0.1, 15.0), right, b.dir(-0.6, 1.0, -0.2), 0.95, 1.0).0);
    let down = b.dir(-0.05, -0.12, -1.0).perp(ax).unit();
    let p = c + ax * 2.3;
    let q = p + down * 4.7;
    for (h, back) in [(p, 4.4), (q, 3.4)] {
        o.push(add(Cone(h, h - ax * back, r * 0.95, r), 0.05));
        o.push(add(Sphere(h - ax * back, r + 0.12), 0.05));
        o.push(add(hoop(h - ax * 0.75, ax, r, cfg.pick(0.22, 0.3)), 0.04));
    }
    let m = M3([ax.cross(down), ax, down]);
    o.push(add(Cuboid(mix(p, q, 0.5) + ax * 0.25, v(cfg.pick(0.32, 0.5), 0.72, 2.75), 0.1, m), 0.05));
    if !cfg.fdm {
        // bevel of the edge
        o.push(sub(Cone(p + ax * 1.05 + m.0[0] * 0.42 + down * 0.2, q + ax * 1.05 + m.0[0] * 0.42 - down * 0.2, 0.3, 0.3), 0.03));
    }
    o
}

/// The left eye shut tight, the right one on the stave; hair tied back, a pencil behind the ear.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (0.0, -0.08), (0.45, 0.36), 0.35);
    // lid over the left eye, the cheek drawn up under it
    o.push(add(l.ell([0.72, -1.79, 0.06], [0.5, 0.37, 0.44]), 0.05));
    o.push(add(l.ell([0.95, -1.62, -0.5], [0.58, 0.48, 0.4]), 0.15));
    o.push(sub(l.tube(&[[0.28, -2.08, -0.06], [0.72, -2.2, -0.12], [1.2, -1.95, 0.02]], &[cfg.pick(0.1, 0.17)]), 0.03));
    if !cfg.fdm {
        for (z, dz) in [(0.14, 0.18), (-0.02, 0.0), (-0.18, -0.16)] {
            o.push(sub(l.tube(&[[1.3, -1.75, z], [1.62, -1.45, z + dz]], &[0.08]), 0.03));
        }
    }
    o.extend(brows(cfg, &l, [(0.62, 0.95), (0.38, 0.5)], 0.18));
    let knot = [0.0, 2.3, -0.5];
    o.extend(combed(cfg, &l, knot, 100.0));
    o.push(add(l.sphere(knot, 0.55), 0.1));
    o.push(add(hoop(l.p(0.0, 2.55, -0.65), l.dir(0.0, 0.8, -0.6), 0.52, cfg.pick(0.27, 0.4)), 0.05));
    o.extend(lock(cfg, &l, &[knot, [0.0, 3.0, -1.2], [0.1, 3.0, -2.6], [-0.1, 2.7, -4.2]], [1.0, 0.0, 0.0], 0.42, 4, (0.4, 0.27), 0.1));
    // over the ears of `face`: a half-elf's, not as long as an elf's
    o.extend(pointed_ears(cfg, &l, [0.75, 0.75, 1.0]));
    // pencil behind the left ear
    let r = cfg.pick(0.31, 0.46);
    o.push(add(l.cone([2.1, 1.2, 0.35], [1.95, -1.45, 0.75], r, r), 0.06));
    o.push(add(l.cone([1.95, -1.45, 0.75], [1.92, -1.95, 0.83], r, cfg.pick(0.16, 0.4)), 0.02));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Earth, 1697);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| G - 0.2 + relief(x, y))];
    ops.extend(shaving_horse(cfg));
    for (x, y, a, r) in [(1.9, -5.0, 20.0, 0.75), (3.4, -9.4, 75.0, 0.65), (0.6, -2.2, 130.0, 0.8), (-7.6, -4.4, 50.0, 0.7), (4.4, -2.6, -20.0, 0.6)] {
        ops.push(shaving(cfg, x, y, a, r));
    }
    ops.extend(post(cfg));
    ops.extend(feathers(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(bow(cfg));
    ops.extend(wren(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.62)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
