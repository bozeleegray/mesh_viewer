//! Night Market Dealer (#1836), kobold, Small NPC, 25 mm base: he holds his coat wide open, and everything in it was somebody
//! else's this morning. On the carpet his scale proves that the empty pan is the heavier one; and one of the purses in the
//! lining has teeth, which he has not noticed yet.
use crate::bases::Style;
use crate::geom::{frame, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::folk::{curve, hoop, interp, mix, shell, Disc, Gown, Local};
use crate::kits::forest_folk::{turned, Cloth};
use crate::kits::kobold::{self, Body, Footing, Stance};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const HEAD: V3 = v(0.0, -0.8, 14.7);
const HEAD_TURN: V3 = v(4.0, 0.0, -12.0);
/// How far below its upper end the hands hold the edge of the coat: height over the base top.
const HOLD: f64 = 10.9;
/// Height of the carpet, and its middle and half sizes.
const PILE: f64 = 0.42;
const CARPET: [f64; 4] = [0.0, -6.0, 4.7, 2.6];

/// The outside of the coat, in the frame of the base top; angle 90 is its edge at his left hand.
fn coat(top: f64) -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.32 * ((9.0 - z) / 8.0).clamp(0.0, 1.0) * (11.0 * a).cos()
    }
    let rows = vec![
        [0.3, 7.2, 5.2, 0.0, 1.2],
        [4.0, 6.9, 4.8, 0.0, 0.8],
        [8.0, 6.6, 4.0, 0.0, 0.0],
        [11.0, 6.4, 3.3, 0.0, -0.7],
        [12.0, 6.35, 3.2, 0.0, -0.75],
    ];
    Gown { rows, folds, frame: Local(UP * top, M3::ID, 1.0) }
}

/// Where a hand holds the edge, over the base top.
fn hold(s: f64) -> V3 {
    coat(0.0).on(90.0 * s, HOLD, -0.3).0
}
/// Out of the back of the hands: toward the customer.
const BACK: V3 = v(0.0, -1.0, 0.1);
fn r_edge(cfg: &Cfg) -> f64 {
    cfg.pick(0.42, 0.5)
}

fn stance(cfg: &Cfg) -> Stance {
    let leg = |s: f64| [v(1.1 * s, 2.2, 6.35), v(1.75 * s, 0.15, 4.15), v(1.8 * s, 3.0, 2.0), v(1.95 * s, 1.65, 0.45)];
    let arm = |s: f64| {
        let elbow = v(3.6 * s, -0.2, 9.95);
        let c = hold(s);
        (elbow, c + BACK.perp(UP) * (r_edge(cfg) + 0.5) + (elbow - c).unit() * 0.75)
    };
    Stance {
        pelvis: v(0.0, 2.1, 6.6),
        lean: 12.0,
        head: HEAD,
        head_rot: HEAD_TURN,
        legs: Pair([leg(-1.0), leg(1.0)]),
        feet: Pair([v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)]),
        arms: Pair([arm(-1.0), arm(1.0)]),
        tail: vec![v(0.3, 4.5, 4.4), v(1.2, 5.1, 2.0), v(2.9, 4.9, 0.85), v(4.7, 3.6, 0.5), v(5.5, 1.7, 0.45)],
        top: 20.5,
    }
}

/// Coat with sleeves, a raised collar, rolled edges and turned-up cuffs.
fn cloth(cfg: &Cfg, b: &Body) -> Vec<Op> {
    let wall = cfg.pick(0.75, 0.95);
    // only what lies behind the line from hand to hand
    let front = |q: V3| interp(q[2], &[(0.3, 1.2), (4.0, 0.8), (8.0, 0.0), (11.0, -0.7), (12.0, -0.75)]) - q[1];
    let g = coat(b.top);
    let mut o = vec![add(shell(coat(b.top), wall, front), 0.08)];
    for s in [-1.0, 1.0] {
        let edge: Vec<(f64, f64)> = linspace(0.5, 11.8, 8).map(|z| (90.0 * s, z)).collect();
        o.push(add(curve(&g.line(&edge, -0.3), &[r_edge(cfg)]), 0.1));
        let [sh, e, w] = b.arms[s];
        let cuff = mix(e, w, 0.72);
        let d = (w - e).unit();
        o.push(add(Cone(sh, e, 1.05, 0.95), 0.35));
        o.push(add(Cone(e, cuff, 0.95, 0.88), 0.2));
        o.push(add(Cone(cuff - d * 0.55, cuff, 0.98, 1.05), 0.05));
        o.push(add(hoop(cuff, d, 0.9, cfg.pick(0.27, 0.42)), 0.05));
        // the coat hangs from the sleeve
        o.push(add(Cone(b.up(v(2.4 * s, 1.3, 10.7)), b.up(v(5.3 * s, 0.3, 10.7)), 0.85, 0.8), 0.5));
        // two buttons that nobody has used for years
        for z in [8.9, 7.2] {
            let (p, n) = g.on(96.0 * s, z, -wall);
            o.push(add(Sphere(p - n * 0.05, cfg.pick(0.32, 0.45)), 0.04));
        }
    }
    // hem
    o.push(add(g.band(94.0, 266.0, 0.75, -0.1, cfg.pick(0.36, 0.48)), 0.08));
    // collar, open in front
    let rows = vec![[10.9, 2.0, 1.75, 0.0, 0.0], [12.1, 1.95, 1.7, 0.0, 0.15], [13.6, 2.6, 2.3, 0.0, 0.4]];
    let k = || -> Cloth { Gown { rows: rows.clone(), folds: crate::kits::forest_folk::smooth, frame: Local(b.up(v(0.0, 0.75, 0.0)), M3::ID, 1.0) } };
    o.push(add(shell(k(), cfg.pick(0.62, 0.9), |q: V3| -0.35 - q[1]), 0.12));
    o.push(add(k().band(100.0, 260.0, 13.35, -0.25, cfg.pick(0.34, 0.46)), 0.08));
    // seams down the back
    if !cfg.fdm {
        for a in [148.0, 212.0] {
            o.push(sub(curve(&g.line(&[(a, 11.0), (a, 7.5), (a, 4.0), (a, 1.6)], 0.0), &[0.1]), 0.05));
        }
        // a patch with stitches
        let (p, n) = g.on(165.0, 5.2, 0.0);
        let m = M3([n.cross(UP).unit(), n, UP]);
        o.push(add(Cuboid(p, v(1.0, 0.24, 0.85), 0.1, m), 0.04));
        for i in 0..4 {
            let x = -0.75 + 0.5 * i as f64;
            for z in [-0.8, 0.8] {
                let q = p + m * v(x, 0.2, z);
                o.push(add(rod(q - UP * 0.22, q + UP * 0.22, 0.13), 0.02));
            }
        }
    }
    o
}

/// Frame of a ware on the lining: x along the cloth, -y toward the customer, z up; the origin lies on the cloth.
fn peg(b: &Body, deg: f64, z: f64, wall: f64) -> Local {
    let (p, n) = coat(b.top).on(deg, z, -wall);
    let n = v(n[0], n[1], 0.0).unit();
    Local(p, M3([n.cross(UP).unit(), n, UP]), 1.0)
}

/// The tab of cloth that a ware hangs from.
fn tab(cfg: &Cfg, l: &Local) -> Op {
    add(l.cone([0.0, 0.0, 0.3], [0.0, -0.4, -0.15], cfg.pick(0.34, 0.46), cfg.pick(0.3, 0.44)), 0.06)
}

/// What hangs in his coat, on the side s.
fn wares(cfg: &Cfg, b: &Body) -> Vec<Op> {
    let wall = cfg.pick(0.75, 0.95);
    let thin = cfg.pick(0.27, 0.42);
    let at = |deg: f64, z: f64| peg(b, deg, z, wall);
    let mut o = Vec::new();
    // pocket watch, a little open
    let l = at(105.0, 8.6);
    o.push(tab(cfg, &l));
    o.push(add(l.tube(&[[0.0, -0.4, 0.0], [0.45, -0.3, -0.5], [0.0, -0.3, -0.95]], &[thin]), 0.05));
    o.push(add(l.disc([0.0, 0.1, -1.75], [0.0, -0.55, -1.75], 0.85, 0.85, 0.12), 0.05));
    o.push(add(hoop(l.p(0.0, -0.5, -1.75), l.r.0[1], 0.72, cfg.pick(0.2, 0.3)), 0.04));
    if !cfg.fdm {
        for q in [[0.0, -0.58, -1.3], [0.32, -0.58, -1.9]] {
            o.push(add(l.cone([0.0, -0.55, -1.75], q, 0.14, 0.12), 0.02));
        }
    }
    // dagger with the point down
    let l = at(127.0, 8.9);
    o.push(tab(cfg, &l));
    o.push(add(l.sphere([0.0, -0.4, -0.2], cfg.pick(0.38, 0.5)), 0.05));
    o.push(add(l.cone([0.0, -0.4, -0.2], [0.0, -0.35, -1.3], thin, thin), 0.04));
    o.push(add(l.cone([-0.75, -0.35, -1.35], [0.75, -0.35, -1.35], thin, thin), 0.05));
    o.push(add(l.ell([0.0, -0.2, -2.3], [0.42, cfg.pick(0.27, 0.42), 1.25]), 0.06));
    // goblet, upside down
    let l = at(104.0, 5.1);
    o.push(tab(cfg, &l));
    o.push(add(l.disc([0.0, -0.5, 0.0], [0.0, -0.5, -0.32], 0.72, 0.62, 0.1), 0.05));
    o.push(add(l.cone([0.0, -0.5, -0.2], [0.0, -0.5, -1.2], thin, thin), 0.12));
    o.push(add(l.ell([0.0, -0.45, -1.75], [0.78, 0.72, 0.8]), 0.08));
    o.push(add(l.disc([0.0, -0.45, -1.7], [0.0, -0.45, -2.45], 0.76, 0.85, 0.1), 0.05));
    o.push(sub(l.cone([0.0, -0.45, -2.3], [0.0, -0.45, -3.0], 0.55, 0.62), 0.05));
    // string of pearls, in two loops
    let l = at(125.0, 5.0);
    o.push(tab(cfg, &l));
    for (wide, deep, n) in cfg.choose(vec![(0.55, 1.5, 11), (0.95, 2.5, 17)], vec![(0.85, 2.4, 11)]) {
        let q = |i: usize| {
            let a = TAU * i as f64 / n as f64;
            l.p(wide * a.sin(), -0.25, -0.15 - 0.5 * deep * (1.0 - a.cos()))
        };
        o.push(add(curve(&(0..=n).map(q).collect::<Vec<_>>(), &[cfg.pick(0.2, 0.38)]), 0.05));
        for i in 0..n {
            o.push(add(Sphere(q(i), cfg.pick(0.27, 0.44)), 0.03));
        }
    }
    // lockpicks in a strap
    let l = at(-104.0, 8.7);
    o.push(add(l.cuboid([0.0, -0.1, -1.0], [1.05, 0.3, 0.36], 0.1), 0.05));
    for (i, x) in cfg.choose(vec![-0.72, -0.24, 0.24, 0.72], vec![-0.65, 0.0, 0.65]).into_iter().enumerate() {
        let hook = if i % 2 == 0 { 0.32 } else { -0.3 };
        let len = -2.0 - 0.25 * (i % 3) as f64;
        o.push(add(l.tube(&[[x, -0.3, -0.1], [x, -0.35, -1.0], [x, -0.2, len], [x + hook, -0.2, len - 0.12]], &[cfg.pick(0.22, 0.4)]), 0.05));
        o.push(add(l.sphere([x, -0.3, -0.05], cfg.pick(0.29, 0.44)), 0.03));
    }
    // ring with other people's keys
    let l = at(-126.0, 8.7);
    o.push(tab(cfg, &l));
    o.push(add(hoop(l.p(0.0, -0.35, -0.7), l.r.0[1], 0.62, cfg.pick(0.22, 0.38)), 0.04));
    for (x, len) in [(-0.62, 1.5), (0.0, 1.85), (0.62, 1.45)] {
        let (a, e) = ([0.6 * x, -0.32, -1.2], [1.35 * x, -0.2, -1.2 - len]);
        o.push(add(l.cone(a, e, cfg.pick(0.22, 0.4), cfg.pick(0.22, 0.4)), 0.05));
        o.push(add(l.cone([e[0], e[1], e[2] + 0.1], [e[0] + 0.42, e[1], e[2] + 0.1], cfg.pick(0.22, 0.4), cfg.pick(0.22, 0.4)), 0.04));
    }
    // bottle in a loop
    let l = at(-126.0, 4.8);
    o.push(tab(cfg, &l));
    o.push(add(l.ell([0.0, -0.45, -1.75], [0.82, 0.7, 0.85]), 0.06));
    o.push(add(l.cone([0.0, -0.45, -1.1], [0.0, -0.45, -0.35], 0.36, cfg.pick(0.32, 0.42)), 0.1));
    o.push(add(l.disc([0.0, -0.45, -0.45], [0.0, -0.45, -0.15], 0.45, 0.45, 0.08), 0.03));
    o.push(sub(hoop(l.p(0.0, -0.45, -1.35), UP, 0.74, 0.1), 0.03));
    o.extend(purse(cfg, &at(-103.0, 4.9)));
    o
}

/// The purse that is none: a slit with teeth, a tongue, an eye that looks up at him.
fn purse(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        tab(cfg, l),
        add(l.ell([0.0, -0.45, -1.6], [1.02, 0.85, 1.05]), 0.08),
        add(l.cone([0.0, -0.4, -0.7], [0.0, -0.4, -0.15], 0.42, 0.66), 0.15),
        add(hoop(l.p(0.0, -0.4, -0.6), UP, 0.45, cfg.pick(0.25, 0.4)), 0.04),
        sub(l.ell([0.0, -1.35, -1.75], [0.78, 0.5, 0.36]), 0.05),
        // tongue, out over the lower lip
        add(l.tube(&[[0.1, -0.95, -1.85], [0.15, -1.4, -1.95], [0.25, -1.5, -2.5]], &[0.32, 0.34, cfg.pick(0.28, 0.42)]), 0.06),
        add(l.sphere([0.3, -1.05, -1.05], cfg.pick(0.32, 0.42)), 0.04),
    ];
    if !cfg.fdm {
        o.push(sub(l.sphere([0.34, -1.3, -0.92], 0.14), 0.02));
    }
    for x in cfg.choose(vec![-0.6, -0.3, 0.0, 0.3, 0.6], vec![-0.45, 0.45]) {
        let y = -1.22 + 0.42 * x * x;
        o.push(add(l.cone([x, y, -1.38], [x, y - 0.06, -1.78], cfg.pick(0.17, 0.3), cfg.pick(0.07, 0.26)), 0.03));
    }
    for x in cfg.choose(vec![-0.45, -0.2, 0.62], vec![]) {
        let y = -1.2 + 0.42 * x * x;
        o.push(add(l.cone([x, y, -2.12], [x, y - 0.06, -1.8], 0.16, 0.07), 0.03));
    }
    o
}

/// Three pairs of spectacles: on the snout, on the brow and on top of the head.
fn spectacles(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let wire = cfg.pick(0.2, 0.36);
    let mut o = Vec::new();
    for (x, y, z, r, bridge, ear) in [
        (0.8, -2.35, 0.78, 0.62, 0.74, [0.92, -0.2, 0.3]),
        (0.86, -1.5, 1.5, 0.72, 1.12, [0.95, 0.35, 0.85]),
        (0.78, -0.35, 2.0, 0.68, 1.35, [0.85, 0.95, 0.95]),
    ] {
        o.push(add(h.tube(&[[-x + 0.45, y, z - 0.1], [0.0, y - 0.03, bridge], [x - 0.45, y, z - 0.1]], &[wire + 0.03]), 0.06));
        for s in [-1.0, 1.0] {
            let n = h.dir(0.22 * s, -1.0, 0.2);
            let c = h.p(s * x, y, z);
            o.push(add(Disc(c - n * 0.2, c + n * 0.17, r, 0.08), 0.03));
            o.push(add(hoop(c, n, r, wire), 0.04));
            if !cfg.fdm {
                let m = crate::geom::basis(n, UP);
                o.push(sub(rod(c + n * 0.24 + m * v(-0.25, 0.05, 0.0), c + n * 0.24 + m * v(0.05, 0.35, 0.0), 0.09), 0.03)); // glint
            }
            // the arm runs back into the head
            o.push(add(h.cone([s * (x + 0.8 * r), y + 0.05, z], [s * ear[0], ear[1], ear[2]], wire, wire), 0.04));
        }
    }
    o
}

/// Slabs are the base; on them the carpet with fringe, a border and lozenges.
fn carpet(cfg: &Cfg, top: f64) -> Vec<Op> {
    let [x, y, w, d] = CARPET;
    let c = v(x, y, top);
    let r = cfg.pick(0.11, 0.17);
    let mut o = vec![add(Cuboid(c + UP * (0.5 * PILE - 0.2), v(w, d, 0.5 * PILE + 0.2), 0.15, M3::ID), 0.05)];
    let p = |i: f64, j: f64| c + v(i * w, j * d, PILE + 0.03);
    for k in cfg.choose(vec![0.9, 0.78], vec![0.84]) {
        let (i, j) = (k + 0.04, k - 0.03);
        for (a, e) in [(p(-i, -j), p(i, -j)), (p(i, -j), p(i, j)), (p(i, j), p(-i, j)), (p(-i, j), p(-i, -j))] {
            o.push(sub(rod(a, e, r), 0.03));
        }
    }
    for i in [-0.5, 0.0, 0.5] {
        let q = [p(i - 0.2, 0.0), p(i, -0.55), p(i + 0.2, 0.0), p(i, 0.55), p(i - 0.2, 0.0)];
        for s in q.windows(2) {
            o.push(sub(rod(s[0], s[1], r), 0.03));
        }
    }
    let n = cfg.choose(9, 5);
    for s in [-1.0, 1.0] {
        for (i, j) in linspace(-0.92, 0.92, n).enumerate() {
            let a = c + v(s * (w - 0.1), j * d, 0.18);
            o.push(add(Cone(a, a + v(s * 0.75, if i % 2 == 0 { 0.12 } else { -0.1 }, -0.08), cfg.pick(0.27, 0.42), cfg.pick(0.25, 0.4)), 0.05));
        }
    }
    o
}

/// The scale: a bar of gold in the high pan, nothing in the low one.
fn scale(cfg: &Cfg, top: f64) -> Vec<Op> {
    let l = Local(v(-2.35, -6.3, top + PILE - 0.05), rot(0.0, 0.0, 8.0), 1.0);
    let thin = cfg.pick(0.27, 0.42);
    let mut o = vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.45], 0.95, 0.85, 0.1), 0.05),
        add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 4.9], cfg.pick(0.42, 0.5), cfg.pick(0.36, 0.46)), 0.15),
        add(l.sphere([0.0, 0.0, 5.05], 0.5), 0.05),
        add(l.cone([0.0, 0.0, 5.2], [0.0, 0.0, 5.95], 0.32, cfg.pick(0.2, 0.4)), 0.05),
        // the beam
        add(l.tube(&[[-1.75, 0.0, 4.35], [-0.8, 0.0, 4.95], [0.0, 0.0, 4.95], [0.8, 0.0, 5.15], [1.75, 0.0, 5.5]], &[thin, 0.36, 0.4, 0.36, thin]), 0.06),
    ];
    for (x, z, pan) in [(-1.75, 4.35, 1.15), (1.75, 5.5, 2.75)] {
        o.push(add(l.sphere([x, 0.0, z], cfg.pick(0.34, 0.46)), 0.04));
        o.push(add(l.disc([x, 0.0, pan - 0.25], [x, 0.0, pan + 0.12], 0.8, 1.05, 0.1), 0.04));
        o.push(add(hoop(l.p(x, 0.0, pan + 0.1), UP, 0.98, cfg.pick(0.22, 0.32)), 0.04));
        for a in [0.5, 0.5 + TAU / 3.0, 0.5 + 2.0 * TAU / 3.0] {
            o.push(add(l.cone([x, 0.0, z], [x + 0.95 * a.cos(), 0.95 * a.sin(), pan + 0.1], cfg.pick(0.25, 0.4), cfg.pick(0.25, 0.4)), 0.04));
        }
    }
    // the empty pan rests on the foot of the scale and the carpet
    o.push(add(l.cone([-1.75, 0.0, 0.0], [-1.75, 0.0, 1.0], 0.4, 0.5), 0.08));
    o.push(add(l.cuboid_r([1.75, 0.0, 3.05], [0.6, 0.34, 0.27], 0.08, rot(0.0, 0.0, 28.0)), 0.04));
    o
}

/// Jar with fungus that glows: caps press against the glass, the lid has holes.
fn jar(cfg: &Cfg, top: f64) -> Vec<Op> {
    let l = Local(v(2.75, -6.9, top + PILE - 0.05), rot(0.0, 0.0, -10.0), 1.0);
    let mut o = vec![
        add(turned(l, &[(0.0, 1.05), (0.25, 1.2), (0.7, 1.25), (2.1, 1.25), (2.6, 1.05), (2.85, 0.8), (3.0, 0.8)]), 0.05),
        add(l.disc([0.0, 0.0, 2.9], [0.0, 0.0, 3.4], 0.98, 0.92, 0.1), 0.04),
        add(l.sphere([0.0, 0.0, 3.6], cfg.pick(0.36, 0.45)), 0.06),
    ];
    for z in [0.3, 2.35] {
        o.push(add(hoop(l.p(0.0, 0.0, z), UP, if z < 1.0 { 1.15 } else { 1.12 }, cfg.pick(0.24, 0.34)), 0.05));
    }
    for (deg, z, r) in cfg.choose(vec![(-70.0, 1.55, 0.42), (-25.0, 1.2, 0.36), (15.0, 1.75, 0.45), (60.0, 1.3, 0.38)], vec![(-45.0, 1.5, 0.48), (25.0, 1.55, 0.5)]) {
        let (s, c) = f64::to_radians(deg).sin_cos();
        o.push(add(l.ell_r([1.18 * s, -1.18 * c, z], [r, 0.25, 0.75 * r], rot(0.0, 0.0, deg)), 0.03));
        o.push(add(l.cone([1.2 * s, -1.2 * c, z - 0.1], [1.2 * s, -1.2 * c, 0.4], cfg.pick(0.17, 0.27), cfg.pick(0.2, 0.3)), 0.03));
    }
    // a handle, folded down on the far side
    o.push(add(l.tube(&[[-1.1, 0.0, 2.55], [-0.9, 1.05, 1.95], [0.0, 1.5, 1.7], [0.9, 1.05, 1.95], [1.1, 0.0, 2.55]], &[cfg.pick(0.28, 0.42)]), 0.05));
    o
}

/// One boot, two dice, a small idol.
fn odds(cfg: &Cfg, top: f64) -> Vec<Op> {
    let z = top + PILE - 0.05;
    let mut o = Vec::new();
    let l = Local(v(3.55, -4.45, z), rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(l.cone([0.0, 0.0, 0.5], [0.0, 0.1, 1.9], 0.58, 0.66), 0.1));
    o.push(add(l.ell([0.0, -0.65, 0.42], [0.56, 1.15, 0.48]), 0.2));
    o.push(add(l.cuboid([0.0, -0.5, 0.12], [0.58, 1.3, 0.16], 0.12), 0.03));
    o.push(add(hoop(l.p(0.0, 0.1, 1.95), l.dir(0.0, 0.05, 1.0), 0.56, cfg.pick(0.27, 0.38)), 0.04));
    o.push(sub(l.cone([0.0, 0.1, 2.6], [0.0, 0.1, 1.4], 0.4, 0.34), 0.03));
    for (x, y, turn) in [(0.75, -5.0, 20.0), (1.35, -5.75, 52.0)] {
        let d = Local(v(x, y, z + 0.36), rot(0.0, 0.0, turn), 1.0);
        o.push(add(d.cuboid([0.0, 0.0, 0.0], [0.42, 0.42, 0.42], 0.1), 0.02));
        if !cfg.fdm {
            for q in [[0.0, 0.0, 0.46], [-0.17, -0.46, 0.17], [0.17, -0.46, -0.17]] {
                o.push(sub(d.sphere(q, 0.12), 0.02));
            }
        }
    }
    // the idol: big ears, hands on its belly
    let l = Local(v(0.35, -7.55, z), rot(0.0, 0.0, 6.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.15], [0.62, 0.55, 0.22], 0.08), 0.03));
    o.push(add(l.ell([0.0, 0.0, 0.95], [0.58, 0.52, 0.72]), 0.05));
    o.push(add(l.ell([0.0, -0.05, 1.85], [0.52, 0.48, 0.5]), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.62, 0.0, 1.9], [0.3, cfg.pick(0.25, 0.4), 0.36]), 0.05));
        if !cfg.fdm {
            o.push(add(l.tube(&[[s * 0.5, -0.1, 1.25], [s * 0.62, -0.35, 0.9], [s * 0.12, -0.56, 0.85]], &[0.17]), 0.04));
            o.push(sub(l.sphere([s * 0.2, -0.53, 1.95], 0.11), 0.02));
        }
    }
    o
}

/// Scarf round the neck, one end down the chest.
fn scarf(cfg: &Cfg, f: &Field, b: &Body) -> Vec<Op> {
    let (n0, n1) = b.neck;
    let ax = (n1 - n0).unit();
    let c = n0 + ax * 0.55;
    let (u, w, _) = frame(ax, v(0.0, -1.0, 0.0));
    let r = cfg.pick(0.44, 0.55);
    let ring: Vec<V3> = linspace(0.0, 2.0 * PI, 13)
        .filter_map(|a| {
            let d = w * a.cos() + u * a.sin();
            f.surface_point(c, d, 3.0).map(|q| q + d * 0.12 - ax * (0.35 * a.cos().max(0.0)))
        })
        .collect();
    let mut o = Vec::new();
    if ring.len() > 3 {
        o.push(add(curve(&ring, &[r]), 0.06));
    }
    let end: Vec<V3> = [4.3, 3.5, 2.6, 1.7]
        .into_iter()
        .enumerate()
        .filter_map(|(i, z)| f.surface_point(b.trunk(v(0.3 + 0.12 * i as f64, 0.0, z)), v(0.0, -1.0, 0.0), 4.0).map(|q| q + v(0.0, -0.12, 0.0)))
        .collect();
    if end.len() > 2 {
        o.push(add(Sphere(end[0], 0.62), 0.06));
        o.push(add(curve(&end, &[0.42, 0.5, cfg.pick(0.52, 0.58)]), 0.06));
        for x in [-0.32, 0.0, 0.32] {
            let q = end[end.len() - 1] + v(x, 0.0, 0.1);
            o.push(add(Cone(q, q + v(0.4 * x, -0.05, -0.8), cfg.pick(0.24, 0.38), cfg.pick(0.22, 0.36)), 0.04));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1836;
    let on = Footing { height: 0.0, base: Style::Flagstone, vox: 0.07 };
    kobold::build_on(cfg, &stance(cfg), &on, seed, |f, b| {
        kobold::loincloth(cfg, f, b.trunk(v(0.0, 0.0, 0.3))[2], seed, b.pelvis[1] + 0.1, 0.8);
        let scarf = scarf(cfg, f, b);
        f.apply_ops(&cloth(cfg, b));
        f.apply_ops(&wares(cfg, b));
        f.apply_ops(&scarf);
        let t = HEAD_TURN;
        f.apply_ops(&spectacles(cfg, &Local(b.up(HEAD), rot(t[0], t[1], t[2]), 1.0)));
        for s in [-1.0, 1.0] {
            // the fingers close round the edge from the front to the outside
            let (u, _, _) = frame(UP, BACK);
            let hand = if u[0] * s > 0.0 { 1.0 } else { -1.0 };
            kobold::wrap_grip(cfg, f, b.up(hold(s)), UP, BACK, r_edge(cfg), 0.9, hand);
        }
        // a coin on a cord at his belt: his own, the only thing here that is
        let (from, d) = (b.trunk(v(0.0, 0.0, 0.4)), v(-0.6, -1.0, 0.0));
        if let Some(q) = f.surface_point(from, d, 4.0) {
            let d = d.unit();
            let e = q - UP * 1.3 + d * 0.15;
            f.apply_ops(&[
                add(rod(q, e, cfg.pick(0.27, 0.42)), 0.05),
                add(Ellipsoid(e - UP * 0.4, v(0.6, 0.6, cfg.pick(0.27, 0.42)), crate::geom::basis(d, UP)), 0.04),
            ]);
        }
        for part in [carpet(cfg, b.top), scale(cfg, b.top), jar(cfg, b.top), odds(cfg, b.top)] {
            f.apply_ops(&part);
        }
    })
}
