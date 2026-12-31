//! Cactus Cat (#2765), Medium, 25 mm base: the cat of American tall tales from the deserts of the Southwest, with thorns for fur, blades of
//! bone on its forelegs and a branched tail. It slashes a cactus, comes back when the sap has fermented, drinks it and shrieks all night.
//! This is the party's last guest: slumped against the saguaro with one foreleg round it, cross-eyed, a flower behind its ear, it raises
//! the cup once more. The elf owl that lives upstairs has not slept.
//! The cat faces -y; the saguaro stands at its right side (x < 0).
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, curve};
use crate::kits::legends::{eye, floor, hide, soil};
use crate::kits::lumberwoods::{cat_head, paw, sitter};
use crate::kits::place::{facing, Local};
use crate::kits::sculpt::{self, boulder, lerp, spline};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, sub, Cone, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2765;
const SEAT: V3 = at(3.6, 0.2, 0.4);
const HEAD: V3 = at(-0.7, -2.1, 9.9);
/// Axis of the saguaro and its radius at the height of the cat.
const TREE: V3 = at(-4.6, 0.6, 0.0);
const GIRTH: f64 = 2.7;
/// Door of the owl, over the ground.
const HOLE: f64 = 17.2;
/// Middle of the bowl on the ground, and of the cup in the paw.
const BOWL: V3 = at(-5.1, -4.5, 0.3);
const CUP: V3 = at(8.0, -4.4, 9.2);
/// Height of the cat's ears in the frame of the head.
const EAR: f64 = 1.8;
/// Flower behind the left ear, in the frame of the head.
const FLOWER: V3 = v(2.45, -0.6, 1.65);

fn seat() -> Local {
    Local::new(SEAT, rot(0.0, -10.0, 0.0), 0.95)
}

fn head_frame() -> Local {
    Local::new(HEAD, rot(-8.0, -12.0, 8.0), 1.05)
}

fn owl_frame() -> Local {
    Local::new(TREE + v(0.62, -2.35, HOLE), facing(v(0.3, -1.0, -0.12), UP), 0.95)
}

fn cup_frame() -> Local {
    Local::new(CUP, facing(v(0.0, -1.0, -0.25), v(0.35, -0.25, 1.0)), 1.0)
}

/// Point on the front of the saguaro.
fn on_tree(x: f64, z: f64) -> V3 {
    at(x, TREE[1] - (GIRTH * GIRTH - (x - TREE[0]).powi(2)).max(0.0).sqrt(), z)
}

/// Stem of a cactus along a line in a plane that is square to y: `n` ribs with tufts of spines on them. r: radius at both ends.
fn stem(cfg: &Cfg, line: &[V3], r: [f64; 2], n: f64) -> impl Prim {
    let line = line.to_vec();
    let mut run = vec![0.0];
    for w in line.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).len());
    }
    let total = run[run.len() - 1];
    let (rib, spine) = (cfg.pick(0.075, 0.065), cfg.pick(0.26, 0.2));
    let (lo, hi) = line.iter().fold((line[0], line[0]), |(a, b), p| (a.min(*p), b.max(*p)));
    let m = V3::splat(r[0].max(r[1]) * 1.1 + 0.4);
    let f = move |p: V3| {
        // nearest point of the line
        let (mut best, mut s, mut d) = (f64::INFINITY, 0.0, UP);
        for (i, w) in line.windows(2).enumerate() {
            let e = w[1] - w[0];
            let t = ((p - w[0]).dot(e) / e.dot(e)).clamp(0.0, 1.0);
            let far = (p - w[0] - e * t).len();
            if far < best {
                (best, s, d) = (far, run[i] + t * e.len(), e.unit());
            }
        }
        let i = run.iter().rposition(|x| *x <= s).unwrap_or(0).min(line.len() - 2);
        let c = line[i] + d * (s - run[i]);
        let q = p - c;
        let (out, y) = (q.dot(v(d[2], 0.0, -d[0])), q[1]);
        let around = out.hypot(y);
        let r = lerp(r[0], r[1], s / total);
        // the ribs run together on the crown
        let fade = (around / (0.6 * r)).min(1.0);
        let crest = 0.5 + 0.5 * (n * y.atan2(out)).cos();
        let tuft = crest.powi(3) * (0.5 + 0.5 * (TAU * s / 1.6).cos()).powi(4);
        0.75 * (best - r - fade * (rib * r * (2.0 * crest - 1.0) + spine * tuft))
    };
    Func(f, lo - m, hi + m)
}

/// Flower of a cactus, r wide on each side, open toward n.
fn blossom(o: &mut Vec<Op>, cfg: &Cfg, c: V3, n: V3, r: f64) {
    let l = Local::new(c, facing(n, if n.unit()[2].abs() > 0.8 { v(0.0, 1.0, 0.0) } else { UP }), r);
    o.push(add(l.cone([0.0, 0.7, 0.0], [0.0, -0.05, 0.0], 0.4, 0.5), 0.1));
    let petals = cfg.choose(8, 5);
    for i in 0..petals {
        let (s, k) = (TAU * f64::from(i) / f64::from(petals)).sin_cos();
        o.push(add(l.cone([0.3 * k, 0.0, 0.3 * s], [0.85 * k, -0.35, 0.85 * s], 0.36, cfg.pick(0.28, 0.4) / r), 0.05));
    }
    o.push(add(l.sphere([0.0, -0.3, 0.0], 0.38), 0.04));
}

fn saguaro(o: &mut Vec<Op>, cfg: &Cfg) {
    let ribs = cfg.choose(14.0, 11.0);
    o.push(add(stem(cfg, &[TREE - UP * 0.8, TREE + UP * 20.6], [GIRTH, 2.5], ribs), 0.2));
    let arm = |p: [V3; 5]| spline(&p, 6);
    let low = arm([at(-4.6, 0.6, 8.3), at(-7.4, 0.6, 8.3), at(-9.0, 0.6, 8.9), at(-9.7, 0.6, 10.4), at(-9.7, 0.6, 14.6)]);
    let high = arm([at(-4.6, 1.0, 15.4), at(-2.0, 1.0, 15.4), at(-0.3, 1.0, 15.9), at(0.5, 1.0, 17.4), at(0.5, 1.0, 20.2)]);
    for line in [&low, &high] {
        o.push(add(stem(cfg, line, [1.3, 1.3], cfg.choose(9.0, 7.0)), 0.3));
    }
    for (x, y, z, n) in [(-5.7, -0.1, 22.6, v(-0.6, -0.5, 1.0)), (-3.6, -0.3, 22.5, v(0.5, -0.7, 1.0)), (-4.4, 1.7, 22.6, v(0.1, 0.6, 1.0))] {
        blossom(o, cfg, at(x, y, z), n, 1.2);
    }
    blossom(o, cfg, at(-9.7, 0.4, 15.9), v(-0.1, -0.35, 1.0), 1.15);
    blossom(o, cfg, at(0.7, 0.7, 21.5), v(0.3, -0.35, 1.0), 1.15);

    // two cuts of the blades, and the sap that runs out of the lower one
    let r = cfg.pick(0.36, 0.42);
    for z in [0.0, 1.0] {
        let line: Vec<V3> = linspace(0.0, 1.0, 6).map(|t| on_tree(lerp(-6.4, -3.1, t), lerp(4.6, 3.3, t) + z)).collect();
        o.push(sub(curve(&line, &[0.6 * r, r, r, 0.6 * r]), 0.06));
    }
    let sap = [on_tree(-5.0, 4.0), on_tree(-5.05, 3.3) - v(0.0, 0.2, 0.0), at(-5.1, -2.95, 2.75), at(-5.1, -3.75, 2.2), at(-5.1, -4.0, 1.2)];
    o.push(add(curve(&sap, &[0.45, 0.5, cfg.r_haft(0.45), cfg.r_haft(0.45), 0.6]), 0.1));
}

/// Elf owl in its door: brows down, bags under the eyes, looking at the singer.
fn owl(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = owl_frame();
    o.push(sub(l.ell([0.0, 0.0, 0.0], [1.7, 1.6, 2.0]), 0.2));
    o.push(add(l.cone([0.0, 2.4, -0.8], [0.0, 0.3, -0.5], 1.2, 1.2), 0.1));
    o.push(add(hide(l.ell([0.0, 0.0, 0.0], [1.4, 1.25, 1.3]), 0.6, cfg.pick(0.07, 0.04), SEED + 1), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([0.62 * s, -0.85, 0.05], [0.68, 0.42, 0.72]), 0.05));
        o.extend(eye(cfg, &l, [0.6 * s, -1.0, 0.1], 0.46, [0.3, -1.0, -0.35], [0.42, 0.42]));
        let brow = cfg.pick(0.3, 0.42);
        o.push(add(l.cone([0.12 * s, -1.5, 0.4], [1.3 * s, -0.95, 1.05], brow, 0.8 * brow), 0.04));
        if !cfg.fdm {
            o.push(add(l.vine(&[[0.25 * s, -1.2, -0.42], [0.62 * s, -1.25, -0.58], [1.0 * s, -1.05, -0.42]], &[0.2]), 0.04));
        }
        // its feet on the sill
        for x in cfg.choose(vec![0.4, 0.8], vec![0.6]) {
            o.push(add(l.vine(&[[x * s, -0.1, -1.5], [x * s, -0.45, -1.7], [x * s, -0.2, -2.3]], &[cfg.pick(0.32, 0.5)]), 0.05));
        }
    }
    o.push(add(l.cone([0.0, -1.2, -0.05], [0.0, -1.65, -0.5], 0.32, cfg.pick(0.2, 0.4)), 0.04));
}

/// Joints of a foreleg: shoulder, elbow, wrist.
fn foreleg(left: bool) -> [V3; 3] {
    if left {
        [seat().p(1.7, -1.0, 6.2), at(7.2, -2.4, 5.0), at(8.3, -3.5, 8.1)]
    } else {
        [seat().p(-1.6, -1.2, 6.2), at(-1.6, -3.3, 5.9), at(-4.7, -2.9, 7.0)]
    }
}

/// Line of the blade of bone on a foreleg, from the wrist past the elbow.
fn blade_line(left: bool) -> [V3; 4] {
    if left {
        [at(8.5, -3.4, 7.3), at(9.2, -2.9, 5.8), at(9.3, -2.4, 4.0), at(8.5, -1.9, 2.3)]
    } else {
        [at(-3.6, -3.5, 6.3), at(-2.2, -4.0, 5.4), at(-0.7, -4.5, 4.3), at(0.3, -5.0, 2.8)]
    }
}

/// Blade that is thin along y.
fn blade(cfg: &Cfg, line: [V3; 4]) -> Op {
    let flat = cfg.pick(2.0, 1.6);
    let squash = move |p: V3| v(p[0], p[1] * flat, p[2]);
    let r = [0.7, 1.0, 1.05, 0.9, cfg.pick(0.62, 0.85)];
    let tube = curve(&line.map(squash), &r);
    let (lo, hi) = line.iter().fold((line[0], line[0]), |(a, b), p| (a.min(*p), b.max(*p)));
    add(Func(move |p: V3| tube.at(squash(p)) / flat, lo - V3::splat(1.5), hi + V3::splat(1.5)), 0.08)
}

/// The tail and its two branches.
fn tail() -> [Vec<V3>; 3] {
    [
        vec![at(3.9, 2.4, 1.6), at(5.2, 4.9, 1.4), at(5.6, 5.5, 4.0), at(5.3, 5.2, 8.0), at(5.0, 4.8, 11.5), at(5.0, 4.6, 14.2)],
        vec![at(5.2, 5.1, 9.4), at(6.8, 5.0, 9.9), at(7.4, 4.9, 11.0), at(7.4, 4.8, 12.6)],
        vec![at(5.1, 4.9, 10.8), at(3.6, 4.9, 11.2), at(3.1, 4.9, 12.1), at(3.1, 4.8, 13.4)],
    ]
}

/// Thorns that stand on a body made of these parts, in rings round axes given as (from, to, rings, thorns in a ring). size: (radius,
/// length).
fn thorns(cfg: &Cfg, body: &[Op], axes: &[(V3, V3, usize, usize)], size: (f64, f64), keep: impl Fn(V3) -> bool) -> Vec<Op> {
    let (lo, hi) = ops_bounds(body);
    let mut f = Field::new(lo - V3::splat(0.6), hi + V3::splat(0.6), cfg.vox(0.24));
    f.apply_ops(body);
    let mut rng = Rng::new(SEED + 2);
    let mut o = Vec::new();
    for &(a, b, rings, count) in axes {
        let d = (b - a).unit();
        let M3([side, other, _]) = basis(d, if d[1].abs() > 0.9 { UP } else { v(0.0, 1.0, 0.0) });
        for i in 0..rings {
            let from = a.lerp(b, (i as f64 + 0.5) / rings as f64);
            for j in 0..count {
                let turn = TAU * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.12, 0.12)) / count as f64;
                let long = size.1 * rng.uniform(0.85, 1.15);
                let out = side * turn.cos() + other * turn.sin();
                let Some(q) = f.surface_point(from, out, 6.0) else { continue };
                if keep(q) {
                    let n = (f.normal(q) - UP * 0.25).unit();
                    o.push(add(Cone(q - n * 0.35, q + n * long, size.0, cfg.pick(0.2, 0.42)), 0.12));
                }
            }
        }
    }
    o
}

fn cat(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = seat();
    let mut body = sitter(&l);
    body.push(add(Cone(l.p(0.0, -0.5, 6.6), HEAD + v(0.3, 0.5, -0.5), 1.8, 1.6), 0.6));
    for left in [false, true] {
        body.push(add(curve(&foreleg(left), &[1.25, 0.95, 0.82]), 0.4));
    }
    let [trunk, right, left] = tail();
    body.push(add(curve(&trunk, &[1.0, 1.0, 0.95, 0.9, 0.85, 0.75]), 0.4));
    body.push(add(curve(&right, &[0.7, 0.7, 0.65]), 0.25));
    body.push(add(curve(&left, &[0.7, 0.7, 0.65]), 0.25));
    let few = |n: usize| cfg.choose(n, n.div_ceil(2));
    let axes = [
        (l.p(0.0, 0.3, 1.0), l.p(0.0, -0.4, 7.4), few(6), few(11)),
        (l.p(1.9, -2.0, 1.9), l.p(2.0, 1.2, 1.9), few(3), few(9)),
        (l.p(-1.9, -2.0, 1.9), l.p(-2.0, 1.2, 1.9), few(3), few(9)),
        (foreleg(true)[0], foreleg(true)[1], few(3), few(6)),
        (foreleg(false)[0], foreleg(false)[1], few(3), few(6)),
        (trunk[2], trunk[3], few(4), few(6)),
        (trunk[3], trunk[5], few(5), few(6)),
        (right[2], right[3], few(3), few(5)),
        (left[2], left[3], few(3), few(5)),
    ];
    // none under the chin, in the ground or in the saguaro
    let keep = |p: V3| p[2] > at(0.0, 0.0, 1.5)[2] && (p - HEAD).len() > 3.0 && (p - TREE)[0].hypot((p - TREE)[1]) > GIRTH + 0.8;
    let coat = thorns(cfg, &body, &axes, (cfg.pick(0.4, 0.52), 0.85), keep);
    o.extend(body.into_iter().enumerate().map(|(i, b)| add(hide(b.prim, 0.8, cfg.pick(0.1, 0.05), SEED + 10 + i as u64), b.k)));
    o.extend(coat);

    for (x, turn) in [(0.7, -0.35), (6.5, 0.45)] {
        paw(cfg, o, at(x, -2.9, 0.95), v(turn, -1.0, 0.0), 1.05, 0.7);
        o.push(add(Cone(at(x, -2.9, 1.1), at(lerp(x, SEAT[0], 0.3), -1.4, 1.7), 0.8, 1.0), 0.3));
    }
    // the paw on the saguaro
    let hand = foreleg(false)[2];
    o.push(add(Ellipsoid(hand, v(1.0, 0.8, 0.9), M3::ID), 0.2));
    for a in cfg.choose(vec![-0.75, 0.0, 0.75], vec![-0.5, 0.5]) {
        o.push(add(Cone(hand, hand + v(-1.35, 0.35, 0.2 + a), 0.45, 0.45), 0.1));
    }
    o.push(blade(cfg, blade_line(false)));
    o.push(blade(cfg, blade_line(true)));
    toast(o, cfg);
    face(o, cfg);
}

/// The cup, hollowed out of a small cactus, in the raised paw; it is not held straight any more.
fn toast(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = cup_frame();
    let ribs = move |p: V3| {
        let q = c.local(p);
        0.09 * (10.0 * q[1].atan2(q[0])).cos()
    };
    o.push(add(crate::sdf::Displace(c.disc([0.0, 0.0, -1.1], [0.0, 0.0, 1.2], 0.95, 1.4, 0.25), ribs, 0.09), 0.06));
    o.push(sub(c.disc([0.0, 0.0, 0.5], [0.0, 0.0, 2.2], 0.75, 1.0, 0.1), 0.06));
    // it runs over the rim, and the last drop hangs on
    let w = cfg.r_haft(0.42);
    o.push(add(c.vine(&[[-0.3, -0.2, 0.6], [-0.75, -0.75, 1.15], [-1.0, -1.05, 1.0], [-0.95, -1.0, 0.0], [-0.85, -0.9, -0.5]], &[w, w, w, w, w + 0.12]), 0.08));
    let hand = foreleg(true)[2];
    o.push(add(Sphere(hand, 0.95), 0.2));
    let round = |deg: f64, z: f64| {
        let (s, k) = deg.to_radians().sin_cos();
        [1.3 * k, 1.3 * s, z]
    };
    for z in cfg.choose(vec![-0.75, -0.05, 0.65], vec![-0.6, 0.45]) {
        let r = cfg.pick(0.38, 0.5);
        o.push(add(Cone(hand, c.at(V3(round(20.0, z))), 0.6, r), 0.1));
        o.push(add(c.vine(&[round(20.0, z), round(-15.0, z), round(-50.0, z)], &[r]), 0.06));
    }
}

fn face(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = head_frame();
    o.extend(cat_head(cfg, &l, EAR));
    let tip = cfg.pick(0.2, 0.42);
    // the mouth hangs open, the tongue out of its corner
    o.push(sub(l.ell([0.2, -2.25, -1.25], [0.75, 0.6, 0.3]), 0.06));
    o.push(add(l.vine(&[[0.45, -1.6, -1.2], [0.6, -2.5, -1.3], [0.7, -2.75, -2.1]], &[0.42, 0.42, 0.42]), 0.06));
    // it squints at its own nose; one lid is lower than the other
    for (s, r, lid) in [(-1.0, 0.68, 0.68), (1.0, 0.62, 0.52)] {
        o.extend(eye(cfg, &l, [0.86 * s, -1.5, 0.25], r, [-0.62 * s, -1.0, -0.3], [0.34, 0.34]));
        o.push(add(l.ell_r([0.88 * s, -1.5, lid + 0.18], [0.8, 0.8, 0.3], rot(0.0, 10.0 * s, 0.0)), 0.05));
        // whiskers of thorn
        for z in cfg.choose(vec![-0.45, -0.95], vec![-0.7]) {
            o.push(add(l.cone([0.7 * s, -1.9, -0.75], [2.4 * s, -2.3, z], 0.3, cfg.pick(0.24, 0.42)), 0.05));
        }
    }
    for x in [-0.55, 0.0, 0.55] {
        o.push(add(l.cone([x, -0.7, 1.4], [1.5 * x, -0.5, 2.7 - x.abs()], 0.42, tip), 0.1));
    }
    blossom(o, cfg, l.at(FLOWER), l.dir(0.55, -0.9, 0.3), 1.05);
}

/// What stands and lies about: the bowl under the cut, one that is empty, a barrel cactus, stones.
fn camp(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = Local::new(BOWL, M3::ID, 1.0);
    o.push(add(b.disc([0.0, 0.0, -0.2], [0.0, 0.0, 1.6], 1.25, 1.9, 0.15), 0.08));
    o.push(sub(b.disc([0.0, 0.0, 1.05], [0.0, 0.0, 2.6], 1.3, 1.6, 0.1), 0.05));
    // the sap ferments
    for (x, y, r) in [(0.6, -0.5, 0.42), (-0.5, -0.6, 0.35), (0.1, -0.95, 0.3)] {
        o.push(add(b.sphere([x, y, 1.05], r), 0.03));
    }
    let e = Local::new(at(3.6, -7.9, 1.6), facing(v(0.2, 0.0, -1.0), v(-0.45, -1.0, 0.12)), 1.0);
    o.push(add(e.disc([0.0, 0.0, -0.9], [0.0, 0.0, 0.8], 1.1, 1.55, 0.15), 0.1));
    o.push(sub(e.disc([0.0, 0.0, -0.3], [0.0, 0.0, 1.6], 0.75, 1.05, 0.1), 0.05));

    let p = at(-9.2, -4.4, 0.0);
    o.push(add(stem(cfg, &[p - UP * 0.3, p + UP * 1.1], [1.35, 1.3], 9.0), 0.1));
    blossom(o, cfg, p + v(0.1, -0.2, 2.35), v(0.1, -0.35, 1.0), 0.95);
    let mut rng = Rng::new(SEED + 3);
    for (x, y, s) in [(-7.6, 6.4, 1.3), (-5.8, 8.0, 0.9), (0.6, 8.6, 1.2), (9.2, 2.2, 1.1), (-1.0, -9.4, 0.9)] {
        o.push(add(boulder(at(x, y, 0.6), v(1.0, 0.85, 0.8) * s, &mut rng, 14), 0.08));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    // what is cut out of the bowl must not cut the sap that runs into it, nor the owl's door the cat
    let mut o = vec![floor(DIAM, soil(cfg, SEED + 4))];
    camp(&mut o, cfg);
    saguaro(&mut o, cfg);
    owl(&mut o, cfg);
    cat(&mut o, cfg);
    o
}

/// Tip of the higher ear over the base top.
fn ear_top(cfg: &Cfg) -> f64 {
    let l = head_frame();
    (l.p(1.6, 0.2, 1.1 + EAR) - at(0.0, 0.0, 0.0))[2] + cfg.pick(0.3, 0.45) * l.s
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", ear_top(cfg))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// Distance to the parts, added and cut in order without the blends. Far from the box of a part, the distance to the box will do.
    fn distance(o: &[(Op, V3, V3)], p: V3) -> f64 {
        o.iter().fold(1e3, |d: f64, (a, lo, hi)| {
            let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
            let near = if far > 1.5 { far } else { a.prim.at(p) };
            if a.cut { d.max(-near) } else { d.min(near) }
        })
    }

    fn boxed(o: Vec<Op>) -> Vec<(Op, V3, V3)> {
        o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect()
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above
        let view = v(0.0, -0.96, 0.28).unit();
        let (l, w, c) = (head_frame(), owl_frame(), cup_frame());
        let front = v(0.0, -1.0, 0.0);
        let points = [
            ("right eye", l.p(-0.6, -2.3, 0.05)),
            ("left eye", l.p(0.6, -2.25, 0.05)),
            ("tongue", l.p(0.7, -2.75, -2.0) + front * 0.65),
            ("flower", l.at(FLOWER) + l.dir(0.55, -0.9, 0.3) * 1.0),
            ("owl's right eye", w.p(-0.5, -1.6, 0.0)),
            ("owl's left eye", w.p(0.7, -1.6, 0.0)),
            ("lower cut", on_tree(-4.0, 3.65) + front * 0.4),
            ("upper cut", on_tree(-5.6, 5.3) + front * 0.4),
            ("bowl", BOWL + v(0.2, -0.3, 1.6)),
            ("cup", c.p(0.0, -1.6, 0.9)),
            ("right blade", blade_line(false)[2] + front * 0.8),
            ("left blade", blade_line(true)[2] + front * 0.8),
            ("paw on the saguaro", foreleg(false)[2] + front * 1.1),
            ("tail", tail()[0][5] + v(0.0, -1.0, 0.0)),
        ];
        let mut covered = Vec::new();
        for cfg in both() {
            let o = boxed(parts(&cfg));
            for (name, q) in &points {
                if let Some((t, d)) = linspace(0.0, 22.0, 200).map(|t| (t, distance(&o, *q + view * t))).find(|(_, d)| *d <= 0.0) {
                    covered.push(format!("fdm {}: {name}, {t:.1} mm before it ({d:.2})", cfg.fdm));
                }
            }
        }
        assert!(covered.is_empty(), "covered: {covered:#?}");
    }

    #[test]
    fn leans_on_the_saguaro_and_keeps_clear_of_its_arm() {
        for cfg in both() {
            let (mut a, mut b) = (vec![], vec![]);
            saguaro(&mut a, &cfg);
            face(&mut b, &cfg);
            let (a, b) = (boxed(a), boxed(b));
            let (mut cheek, mut arm) = (f64::INFINITY, f64::INFINITY);
            for x in linspace(-4.0, 4.0, 41) {
                for y in linspace(-5.0, 3.0, 41) {
                    for z in linspace(7.0, 17.0, 51) {
                        let p = at(x, y, z);
                        let d = distance(&a, p).max(0.0) + distance(&b, p).max(0.0);
                        if z < 12.0 {
                            cheek = cheek.min(d);
                        } else if x > -1.5 {
                            arm = arm.min(d); // the trunk ends at -1.9
                        }
                    }
                }
            }
            assert!(cheek < 0.05, "fdm {}: the cheek is {cheek:.2} mm off the saguaro", cfg.fdm);
            // the ear on that side leans on the trunk, but is not sunk in it
            let tip = distance(&a, head_frame().p(-1.6, 0.2, 1.1 + EAR));
            assert!(tip > -0.15, "fdm {}: the tip of the ear is {:.2} mm deep in the saguaro", cfg.fdm, -tip);
            assert!(arm > 0.4, "fdm {}: only {arm:.2} mm between the ears and the arm of the saguaro", cfg.fdm);
        }
    }

    #[test]
    fn height_and_outline() {
        let mut wrong = Vec::new();
        for cfg in both() {
            // the height in the Python file
            if (ear_top(&cfg) - 13.5).abs() > 0.25 {
                wrong.push(format!("fdm {}: the ear ends at {:.2}", cfg.fdm, ear_top(&cfg)));
            }
            let o = boxed(parts(&cfg));
            for a in linspace(0.0, 360.0, 241) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 26.0, 100) {
                    if distance(&o, at(12.2 * k, 12.2 * s, z)) < 0.0 {
                        wrong.push(format!("fdm {}: over the rim at {a:.0} degrees, {z:.1}", cfg.fdm));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(20)]);
    }
}
