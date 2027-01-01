//! Fur Trader (#1785), dwarf, Medium NPC, 25 mm base: a pelt over one arm, two fingers up for the price, a gold tooth in the
//! smile. The top fur on his bale is not for sale: it is a fox, asleep.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{circle, fur, hand, hem_fur, locks, sleeve_on, trap};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.7;

// ---------------------------------------------------------------- frames

fn trunk() -> Local {
    Local(at(0.0, 1.2, 7.6), rot(2.0, 0.0, 0.0), 1.0)
}
/// Head, turned a little toward the raised hand.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.5, 10.1), rot(0.0, 0.0, -9.0) * rot(-3.0, 3.0, 0.0), 1.05)
}
/// Elbow and wrist of the arm with the pelt, and of the raised one.
fn left_arm() -> [V3; 3] {
    [trunk().p(3.4, 0.1, 6.1), at(5.0, 0.3, 10.1), at(3.3, -3.5, 10.3)]
}
fn right_arm() -> [V3; 3] {
    [trunk().p(-3.4, 0.1, 6.1), at(-6.0, -0.6, 11.6), at(-5.7, -3.2, 14.3)]
}
/// The bale on his left, x along the rim of the base, y toward the middle.
fn bale_frame() -> Local {
    let a = 106f64.to_radians();
    Local(at(7.9 * a.sin(), -7.9 * a.cos(), SNOW), rot(0.0, 0.0, 106.0), 1.0)
}
const LAYERS: usize = 4;
const LAYER: f64 = 1.08;

// ---------------------------------------------------------------- base

fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1785), Noise2::new(0.8, 1786));
    let fine = cfg.pick(0.07, 0.03);
    // packed: flatter than fresh snow
    ground(base_dims(DIAM).2, 1.3, move |x, y| SNOW + 0.12 * big.at(x, y) + fine * small.at(x, y))
}

/// Pelts laid flat on each other, tied with rope.
fn bale(cfg: &Cfg) -> Vec<Op> {
    let l = bale_frame();
    let amp = cfg.pick(0.3, 0.2);
    let w = cfg.pick(0.62, 0.95);
    let mut o = Vec::new();
    for i in 0..LAYERS {
        let (hx, hy) = (2.85 - 0.12 * ((i * 2) % 3) as f64, 2.15 - 0.1 * (i % 2) as f64);
        let z = 0.5 + LAYER * i as f64;
        let phase = 0.37 * i as f64;
        let part = move |p: V3| {
            let q = l.local(p);
            let (dx, dy) = (q[0].abs() - hx + 0.5, q[1].abs() - hy + 0.5);
            let side = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 0.5;
            // the hair hangs over the edge of each pelt
            let u = if dx > dy { q[1] } else { q[0] };
            let hair = amp * locks(u + phase, z - q[2], w, 1.3);
            smax(side - hair, (q[2] - z).abs() - 0.5 * LAYER - 0.05, 0.4) * 0.8
        };
        let (c, e) = (l.p(0.0, 0.0, z), l.r.extent(v(3.3, 2.6, 0.0)) + UP * 0.8);
        o.push(add(Func(part, c - e, c + e), 0.02));
    }
    let top = LAYER * LAYERS as f64;
    let r = cfg.pick(0.34, 0.46);
    for x in [-1.75, 1.75] {
        let y = 2.25;
        let p = [[x, -y, 0.0], [x, -y - 0.12, 0.5 * top], [x, -y + 0.1, top], [x, 0.0, top + 0.08], [x, y - 0.1, top], [x, y + 0.12, 0.5 * top], [x, y, 0.0]];
        for q in p.windows(2) {
            o.push(add(l.cone(q[0], q[1], r, r), 0.06));
        }
    }
    o
}

/// Fox rolled up on the bale, the nose under the tail.
fn fox(cfg: &Cfg) -> Vec<Op> {
    let b = bale_frame();
    // the head lies on the outer side, in front
    let l = Local(b.p(0.0, -0.1, LAYER * LAYERS as f64), rot(0.0, 0.0, 28.0), 1.0);
    let ring = |a: f64, r: f64, z: f64| [r * a.to_radians().sin(), -r * a.to_radians().cos(), z];
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.7], [1.5, 1.4, 0.9]), 0.1),
        // back, from the shoulders round to the rump
        add(l.tube(&[ring(60.0, 1.15, 0.9), ring(110.0, 1.3, 1.05), ring(170.0, 1.3, 1.1), ring(230.0, 1.3, 1.05), ring(280.0, 1.25, 0.9)], &[0.75, 0.9, 0.95, 1.0, 0.95]), 0.15),
        // tail along the front, over the nose
        add(l.tube(&[ring(285.0, 1.6, 0.6), ring(320.0, 1.85, 0.55), ring(355.0, 1.85, 0.6), ring(385.0, 1.75, 0.75)], &[0.45, 0.68, 0.7, cfg.pick(0.36, 0.5)]), 0.05),
        // head
        add(union![0.3; l.ell_r([0.95, -0.75, 1.3], [0.78, 0.8, 0.62], rot(0.0, 0.0, -35.0)), l.cone([0.7, -1.1, 1.2], [0.1, -1.75, 1.05], 0.42, cfg.pick(0.26, 0.4))], 0.06),
        add(l.sphere([0.05, -1.82, 1.1], cfg.pick(0.24, 0.42)), 0.04),
    ];
    for (x, y) in [(0.62, -0.35), (1.5, -0.65)] {
        o.push(add(l.cone([x, y, 1.6], [x + 0.1, y + 0.2, 2.6], 0.42, cfg.pick(0.18, 0.4)), 0.08));
    }
    if !cfg.fdm {
        for p in [[[0.5, -1.25, 1.62], [0.72, -1.18, 1.52], [0.85, -1.0, 1.62]], [[0.98, -1.5, 1.45], [1.18, -1.42, 1.35], [1.35, -1.25, 1.42]]] {
            o.push(sub(l.tube(&p, &[0.1]), 0.03)); // eyes shut
        }
        for i in 0..5 {
            let a = 312.0 + 14.0 * i as f64;
            o.push(sub(l.tube(&[ring(a, 2.5, 0.35), ring(a + 9.0, 2.35, 0.95), ring(a + 14.0, 1.95, 1.3)], &[0.1]), 0.05)); // hair of the tail
        }
    }
    o
}

/// Small keg with a balance on it: a lump of gold outweighs the other pan.
fn keg(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.5, 1.7, SNOW - 0.1), M3::ID, 1.0);
    let top = 4.9;
    let deep = cfg.pick(0.09, 0.07);
    let staves = move |p: V3| {
        let q = p - l.c;
        let t = 2.0 * q[2] / top - 1.0;
        let a = q[0].atan2(q[1]);
        let r = 2.3 - 0.35 * t * t - deep * (1.0 - (7.0 * a).sin().abs()).powi(4);
        smax(q[0].hypot(q[1]) - r, (q[2] - top).max(-0.2 - q[2]), 0.12) * 0.9
    };
    let mut o = vec![add(Func(staves, l.p(-2.5, -2.5, -0.3), l.p(2.5, 2.5, top + 0.1)), 0.05), sub(l.disc([0.0, 0.0, top - 0.3], [0.0, 0.0, top + 0.5], 1.65, 1.65, 0.05), 0.03)];
    for z in [0.55, 1.45, 3.45, 4.35] {
        let t = 2.0 * z / top - 1.0;
        o.push(add(hoop(l.p(0.0, 0.0, z), UP, 2.3 - 0.35 * t * t, cfg.pick(0.26, 0.4)), 0.04));
    }
    o.push(add(l.cone([0.3, -2.2, 1.0], [0.3, -2.95, 0.95], 0.42, 0.36), 0.06)); // tap
    o.push(add(l.cone([0.3, -2.75, 0.8], [0.3, -2.75, 1.75], cfg.pick(0.3, 0.45), cfg.pick(0.34, 0.45)), 0.05));
    // balance
    let r = cfg.pick(0.36, 0.5);
    let z = top - 0.3;
    o.push(add(l.disc([0.0, 0.0, z - 0.1], [0.0, 0.0, z + 0.4], 0.85, 0.7, 0.1), 0.06));
    o.push(add(l.cone([0.0, 0.0, z], [0.0, 0.0, z + 4.0], r + 0.05, r), 0.06));
    o.push(add(l.sphere([0.0, 0.0, z + 4.3], 0.5), 0.05));
    let (a, b) = ([-1.65, 0.0, z + 3.45], [1.65, 0.0, z + 4.05]);
    o.push(add(l.cone(a, b, r, r), 0.05));
    for (e, drop) in [(a, 2.75), (b, 2.5)] {
        let pan = e[2] - drop;
        o.push(add(l.ell([e[0], 0.0, pan], [0.95, 0.95, cfg.pick(0.34, 0.45)]), 0.04));
        for y in [-0.7, 0.7] {
            o.push(add(l.cone(e, [e[0], y, pan], cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.04));
        }
    }
    o.push(add(boulder(l.p(-1.65, 0.0, a[2] - 2.75 + 0.5), v(0.5, 0.45, 0.45), M3::ID, 1785), 0.03));
    o
}

/// The trap he sells, set, with its chain and stake.
fn wares(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-0.6, -7.7, SNOW - 0.1), rot(0.0, 0.0, -6.0), 1.0);
    let mut o = trap(cfg, &l, 2.15, true);
    let line = spline(&[l.p(3.4, 0.0, 0.35), l.p(4.3, -0.6, 0.3), l.p(5.2, 0.4, 0.3), l.p(6.2, 0.7, 0.45)], 8);
    let r = cfg.pick(0.27, 0.42);
    o.push(add(curve(&[line[0], line[8], line[16], line[24]], &[r]), 0.04));
    if !cfg.fdm {
        for (i, w) in line.windows(2).enumerate().step_by(3) {
            let d = (w[1] - w[0]).unit();
            let axis = if (i / 3) % 2 == 0 { UP } else { d.cross(UP) };
            o.push(add(hoop(w[0], axis, 0.34, 0.2), 0.03));
        }
    }
    let e = line[24];
    o.push(add(Cone(e - UP * 0.8, e + UP * 1.3, 0.42, 0.52), 0.06));
    o.push(add(Ellipsoid(e + UP * 1.4, v(0.72, 0.72, cfg.fdm_min(0.36, 0.5)), M3::ID), 0.05));
    o
}

// ---------------------------------------------------------------- clothes

/// Folds of the long coat, deep at the hem.
fn folds(a: f64, z: f64) -> f64 {
    0.26 * (7.0 * a + 0.6 * (2.0 * a).sin()).cos() * ((1.0 - z) / 6.0).clamp(0.0, 1.0)
}

fn coat() -> Gown<fn(f64, f64) -> f64> {
    Gown {
        rows: vec![
            [-6.4, 4.6, 4.15, 0.0, 0.1],
            [-3.0, 4.2, 3.7, 0.0, 0.1],
            [0.2, 3.85, 3.3, 0.0, 0.0],
            [2.4, 3.75, 3.15, 0.0, 0.0],
            [4.8, 3.7, 2.9, 0.0, 0.05],
            [6.6, 3.1, 2.35, 0.0, 0.1],
            [7.9, 1.8, 1.6, 0.0, 0.1],
        ],
        folds,
        frame: trunk(),
    }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l, c) = (trunk(), head_frame(), coat());
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(shoe(at(1.95 * s, -0.7, SNOW + 1.05), v(0.28 * s, -1.0, 0.0), 1.12));
        o.push(add(Cone(at(1.95 * s, -0.6, SNOW + 1.1), at(1.8 * s, 0.4, 5.0), 1.2, 1.4), 0.2));
    }
    o.push(add(Cone(t.p(0.0, 0.2, 7.0), l.p(0.0, 0.4, -1.2), 1.7, 1.55), 0.4));
    o.push(add(coat(), 0.2));
    o.extend(hem_fur(cfg, &c, 51));
    // fur down the closing edge
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(-5.9, 5.6, 21).map(|z| c.on(4.0, z, 0.0)).unzip();
    o.extend(fur(cfg, &p, &x, 0.5, 0.85, UP * -0.9, 52));
    // belt with a square buckle beside the fur
    for z in cfg.choose(vec![1.75, 2.35], vec![2.05]) {
        o.push(add(c.band(0.0, 360.0, z, 0.14, cfg.pick(0.38, 0.55)), 0.06));
    }
    let (q, n) = c.on(-16.0, 2.05, 0.4);
    let m = side_on(q, n);
    o.push(add(m.cuboid([0.0, 0.0, 0.0], [0.9, cfg.pick(0.34, 0.45), 0.85], 0.12), 0.04));
    o.push(sub(m.cuboid([0.0, -0.4, 0.0], [0.5, 0.25, 0.45], 0.06), 0.03));
    if !cfg.fdm {
        // stitched band above the hem
        let z: Vec<(f64, f64)> = (0..=56).map(|i| (12.0 + 6.0 * i as f64, if i % 2 == 0 { -4.6 } else { -3.9 })).collect();
        o.push(sub(curve(&c.line(&z, 0.0), &[0.12]), 0.04));
    }
    o.extend(abacus(cfg, &c));
    o.extend(arms(cfg));
    // collar
    let (p, x) = circle(t.p(0.0, 0.1, 7.35), t.r, 2.35, 2.15);
    o.extend(fur(cfg, &p, &x, 0.85, 1.05, UP * -0.5, 53));
    o
}

/// Frame of something that hangs against the cloth at q: -y out of it, z up.
fn side_on(q: V3, n: V3) -> Local {
    let y = -v(n[0], n[1], 0.0).unit();
    Local(q, M3([y.cross(UP), y, UP]), 1.0)
}

/// Abacus on a loop from the belt.
fn abacus(cfg: &Cfg, c: &Gown<fn(f64, f64) -> f64>) -> Vec<Op> {
    let (q, n) = c.on(-52.0, -0.9, 0.55);
    let l = side_on(q, n);
    let r = cfg.pick(0.34, 0.48);
    let (w, h) = (1.45, 1.75);
    let mut o = vec![add(l.cuboid([0.0, 0.25, 0.0], [w, 0.3, h], 0.08), 0.04)];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * w, 0.0, -h], [s * w, 0.0, h], r, r), 0.03));
        o.push(add(l.cone([-w, 0.0, s * h], [w, 0.0, s * h], r, r), 0.03));
        o.push(add(l.cone([s * w, 0.0, h], [0.0, 0.2, h + 1.5], cfg.pick(0.26, 0.42), cfg.pick(0.26, 0.42)), 0.04));
    }
    let rows: &[(f64, &[f64])] = cfg.choose(
        &[(1.05, &[-0.95, -0.35, 0.95]), (0.35, &[-0.95, 0.35, 0.95]), (-0.35, &[-0.95, -0.35, 0.25]), (-1.05, &[-0.35, 0.35, 0.95])],
        &[(0.75, &[-0.6, 0.6]), (-0.7, &[-0.6, 0.5])],
    );
    for (z, beads) in rows {
        o.push(add(l.cone([-w, -0.12, *z], [w, -0.12, *z], cfg.pick(0.16, 0.3), cfg.pick(0.16, 0.3)), 0.02));
        for x in *beads {
            o.push(add(l.ell([*x, -0.15, *z], [cfg.pick(0.26, 0.42), 0.34, cfg.pick(0.32, 0.42)]), 0.02));
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // the left arm carries the pelt, the hand spread under it
    let a = left_arm();
    let d = (a[2] - a[1]).unit();
    o.extend(sleeve_on(cfg, a, (0.8, 0.68), 54));
    let h = a[2] + d * 1.3;
    o.push(add(Cone(a[2], h - d * 0.2, 0.68, 0.6), 0.2));
    o.extend(hand(cfg, h, d, UP, 1.15, true, [(10.0, 1.0), (13.0, 1.05), (16.0, 1.0), (20.0, 0.95)], 0.0));
    o.extend(pelt_over(cfg, a[1], a[2]));
    // the right one names the price
    let a = right_arm();
    let d = v(0.06, -0.2, 1.0).unit();
    o.extend(sleeve_on(cfg, a, (0.8, 0.68), 55));
    let h = a[2] + d * 1.25 - v(0.0, 0.25, 0.0);
    o.push(add(Cone(a[2], h - d * 0.2, 0.68, 0.62), 0.2));
    o.extend(hand(cfg, h, d, v(0.25, -1.0, 0.0), 1.15, false, [(3.0, 1.12), (3.0, 1.2), (82.0, 0.95), (82.0, 0.9)], 0.95));
    o
}

/// The pelt over the forearm from e to w: a sheet bent over it, hair outward, the tail at the end of the outer flap.
fn pelt_over(cfg: &Cfg, e: V3, w: V3) -> Vec<Op> {
    let d = w - e;
    let x = v(d[0], d[1], 0.0).unit();
    // y points away from the body
    let l = Local(mix(e, w, 0.47) - UP * 0.05, M3([x, UP.cross(x), UP]), 1.0);
    let th = cfg.pick(0.42, 0.55);
    let (amp, wide) = (cfg.pick(0.26, 0.16), cfg.pick(0.55, 0.9));
    const BEND: f64 = 1.5;
    let (long, short) = (5.0, 3.2);
    let sheet = move |p: V3| {
        let q = l.local(p);
        // s: along the hide from the top of the arm, down either side
        let (off, s) = if q[2] > 0.0 {
            (q[1].hypot(q[2]) - BEND, BEND * q[1].atan2(q[2]).abs())
        } else {
            (q[1].abs() - BEND, 1.571 * BEND - q[2])
        };
        let end = 1.571 * BEND + if q[1] > 0.0 { long } else { short };
        // narrow at the flanks, wide at the legs
        let half = 1.55 + 0.32 * (1.15 * (end - s)).cos();
        let hair = amp * locks(q[0], s, wide, 1.15);
        let edge = smax(q[0].abs() - half, s - end + 0.35 * (2.2 * q[0]).cos(), 0.4);
        smax(edge - 0.6 * hair, off.abs() - th - if off > 0.0 { hair } else { 0.0 }, 0.25) * 0.75
    };
    let c = l.p(0.0, 0.0, -1.7);
    let r = l.r.extent(v(2.3, 2.4, 0.0)) + UP * 4.0;
    let mut o = vec![add(Func(sheet, c - r, c + r), 0.1)];
    let z = -long + 0.2;
    let tail = [[0.0, BEND, z], [0.1, BEND + 0.15, z - 0.9], [0.25, BEND + 0.2, z - 2.0], [0.2, BEND + 0.1, z - 3.0], [0.0, BEND, z - 3.6]];
    o.push(add(l.tube(&tail, &[0.5, 0.75, 0.95, 0.75, cfg.pick(0.27, 0.5)]), 0.15));
    if !cfg.fdm {
        for x in [-0.55, 0.0, 0.55] {
            o.push(sub(l.tube(&[[0.6 * x, BEND + 0.85, z - 0.7], [x + 0.15, BEND + 1.2, z - 1.9], [0.5 * x + 0.15, BEND + 0.8, z - 3.1]], &[0.12]), 0.06));
        }
    }
    // hind legs of the skin beside it
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.2, BEND, z + 0.4], [s * 1.55, BEND + 0.05, z - 0.6], [s * 1.5, BEND, z - 1.4]], &[0.5, 0.45, cfg.pick(0.36, 0.5)]), 0.12));
    }
    o
}

// ---------------------------------------------------------------- head

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    let mut o = face(cfg, &l, Mouth::Grit, (-0.12, 0.0), (0.8, 0.72), 0.0);
    // one brow up; full cheeks
    for (s, up) in [(-1.0, 0.3), (1.0, 0.0)] {
        o.push(add(l.tube(&[[s * 0.25, -2.12, 0.62], [s * 0.85, -2.2, 0.86 + up], [s * 1.5, -1.65, 0.5 + 0.6 * up]], &[thin(0.32, 0.4), thin(0.38, 0.44), thin(0.24, 0.36)]), 0.07));
        o.push(add(l.sphere([s * 1.05, -1.62, -0.7], 0.55), 0.25));
    }
    // the gold tooth: larger than the others, a sparkle cut into it
    o.push(add(l.cuboid([0.36, -2.02, -1.2], [cfg.pick(0.19, 0.28), 0.22, 0.27], 0.08), 0.02));
    if !cfg.fdm {
        o.push(sub(l.cone([0.28, -2.25, -1.28], [0.44, -2.25, -1.12], 0.06, 0.06), 0.01));
    }
    // beard: a mass under the lip with rows of locks, the middle braided
    o.push(add(union![0.5; l.ell([0.0, -1.15, -2.25], [1.75, 1.1, 0.75]), l.ell([0.0, -1.7, -3.3], [1.55, 0.85, 1.35])], 0.2));
    for (n, z, k, len) in cfg.choose(vec![(9, -1.75, 1.0, 2.3), (8, -2.7, 0.92, 2.7)], vec![(6, -2.0, 1.0, 2.9)]) {
        for a in linspace(-88.0, 88.0, n) {
            let (s, c) = f64::to_radians(a).sin_cos();
            let (x, y) = (1.9 * s * k, -0.75 - 1.5 * c);
            let up = 1.0 * s * s;
            o.extend(lock(cfg, &l, &[[0.95 * x, y, z + up], [1.12 * x, y - 0.4 * c, z + up - 0.5 * len], [0.8 * x, y - 0.55 * c, z + up - len]], [c, s, 0.0], 0.26, 2, (0.38, 0.27), 0.09));
        }
    }
    let braid = [l.p(0.0, -2.35, -3.4), l.p(0.05, -2.85, -4.5), l.p(0.0, -2.75, -5.8), l.p(-0.05, -2.4, -7.2)];
    o.extend(plait(cfg, &braid, l.dir(0.0, -1.0, 0.0), 0.8));
    o.push(add(curve(&braid[..3], &[0.6, 0.55]), 0.06));
    o.push(add(hoop(mix(braid[1], braid[2], 0.2), braid[2] - braid[1], 0.8, cfg.pick(0.34, 0.45)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.22, -2.55, -0.92], [s * 1.0, -2.4, -0.98], [s * 1.75, -1.95, -1.6], [s * 2.0, -1.95, -2.5], [s * 2.3, -2.1, -2.9]], &[thin(0.34, 0.4), 0.46, 0.44, 0.38, thin(0.26, 0.42)]), 0.06));
    }
    o.extend(hat(cfg, &l));
    o
}

/// Huge fur hat with a turned-up front and flaps over the ears.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let l = Local(l.p(0.0, 0.25, 0.85), l.r * rot(-5.0, 0.0, 0.0), l.s);
    let (amp, w) = (cfg.pick(0.42, 0.28), cfg.pick(0.7, 1.05));
    let drum = move |p: V3| {
        let q = l.local(p);
        let r = q[0].hypot(q[1]);
        let n = (TAU * 2.9 / w).round();
        let hair = amp * locks(q[0].atan2(-q[1]) / TAU * n * w, 4.0 - q[2] + 0.45 * r, w, 1.35);
        // wider toward the top, the crown a shallow dome
        let side = r - 2.7 - 0.09 * q[2];
        smax(side, (q[2] - 4.1 + 0.05 * r * r).max(-q[2]), 0.9) * 0.8 - 0.8 * hair
    };
    let c = l.p(0.0, 0.0, 2.0);
    let e = V3::splat(4.3);
    let mut o = vec![add(Func(drum, c - e, c + e), 0.08)];
    // turned-up front
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(-62.0, 62.0, 13).map(|a: f64| {
        let (s, k) = a.to_radians().sin_cos();
        (l.p(2.85 * s, -2.85 * k, 0.75), l.dir(s, -k, 0.0))
    }).unzip();
    o.extend(fur(cfg, &p, &x, 0.75, 0.9, UP * 0.7, 56));
    for s in [-1.0, 1.0] {
        // ear flap, its cord ending in a tassel
        o.push(add(l.ell_r([s * 2.45, 0.0, -0.9], [cfg.pick(0.5, 0.6), 1.15, 1.75], rot(0.0, s * 8.0, 0.0)), 0.15));
        let line: Vec<V3> = linspace(-2.6, 2.6, 11).map(|t: f64| l.p(s * (2.6 + 0.12 * t.abs()), 1.15 * (t * 0.6).sin(), -0.8 - 1.75 * (t * 0.6).cos())).collect();
        let out: Vec<V3> = linspace(-2.6, 2.6, 11).map(|t: f64| l.dir(0.5 * s, (t * 0.6).sin(), -(t * 0.6).cos())).collect();
        o.extend(fur(cfg, &line, &out, 0.45, 0.75, UP * -0.4, 57 + u64::from(s > 0.0)));
    }
    o.push(add(Sphere(l.p(0.0, 0.0, 3.75), 0.55), 0.1)); // button on the crown
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(bale(cfg));
    ops.extend(keg(cfg));
    ops.extend(wares(cfg));
    ops.extend(fox(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    // peg with the price tally in the bale
    let b = bale_frame();
    ops.push(add(rod(b.p(2.3, 0.6, LAYER * LAYERS as f64 - 0.5), b.p(2.5, 0.7, LAYER * LAYERS as f64 + 2.2), cfg.r_haft(0.45)), 0.05));
    ops.push(add(b.cuboid([2.5, 0.7, LAYER * LAYERS as f64 + 2.4], [0.42, 0.95, 0.75], 0.12), 0.04));
    let crown = head_frame().p(0.0, 0.2, 4.9)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
