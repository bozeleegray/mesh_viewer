//! Bridge Weaver (#1828), tabaxi, Medium NPC, 25 mm base: astride the first cable of a new bridge he pulls the knot tight that is
//! to carry it, with both paws and his teeth. What is tied into it is his own tail. A monkey on the anchor stone has borrowed
//! his awl and has seen it.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::jungle_folk::{broad_leaf, cable, lashing, orchid};
use crate::kits::marsh_folk::{coil, mire, MUD};
use crate::kits::rustic::Hold;
use crate::kits::temple_folk::{bare_arm, bare_leg, monkey, sign, Sign};
use crate::models::tabaxi_rogue::cat_head_ops;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

// ---------------------------------------------------------------- frames

/// The cable runs along y of this frame, from the anchor stone (y > 0) to the post at the front; he sits at the origin.
fn span() -> Local {
    Local(at(-0.7, 1.0, 0.0), rot(0.0, 0.0, 33.0), 1.0)
}
/// Thickness of the cable, on each side.
const ROPE: f64 = 0.85;
/// The cable: y and height.
const CABLE: [(f64, f64); 7] = [(7.4, 10.9), (5.4, 10.3), (2.8, 9.4), (0.0, 8.95), (-3.8, 8.95), (-6.8, 9.3), (-9.6, 9.9)];

fn line() -> Vec<V3> {
    CABLE.map(|(y, z)| span().p(0.0, y, z)).into()
}
/// Point on the cable.
fn on_cable(y: f64) -> V3 {
    let i = CABLE.iter().position(|q| q.0 <= y).unwrap_or(CABLE.len() - 1).max(1);
    let (a, b) = (CABLE[i - 1], CABLE[i]);
    span().p(0.0, y, a.1 + (b.1 - a.1) * (y - a.0) / (b.0 - a.0))
}

fn body() -> Body {
    Body::sitting(span().p(0.0, 0.0, 8.95 + ROPE + 1.0), span().r, rot(17.0, 0.0, 0.0), rot(15.0, 5.0, 6.0), 1.12)
}
/// The knot, on top of the cable before him, and what the paws pull out of it.
fn knot() -> V3 {
    on_cable(-4.3) + UP * 0.55
}
fn end(s: f64) -> V3 {
    knot() + span().r * v(2.5 * s, 0.25, 1.25)
}
fn teeth() -> V3 {
    body().head.p(0.0, -2.3, -1.1)
}

// ---------------------------------------------------------------- base

/// Jungle floor with a stream under the bridge, the anchor stone and the post.
fn ravine(cfg: &Cfg) -> Vec<Op> {
    const STREAM: &[[f64; 4]] = &[[5.2, 2.6, 4.6, 2.9], [0.4, 0.2, 3.4, 2.4], [-5.4, -3.4, 4.4, 2.6], [10.4, 4.4, 3.4, 2.6], [-10.2, -5.6, 3.2, 2.4]];
    let mut o = vec![mire(cfg, DIAM, 1828, STREAM, &[(3.6, 2.2)])];
    for (i, (x, y, r, h)) in [(2.4, -2.6, 1.15, 0.8), (-2.8, -5.7, 1.3, 0.95), (7.6, -0.9, 1.0, 0.75), (-8.9, -1.4, 1.2, 0.9), (4.4, 5.6, 1.1, 0.8), (-6.4, -6.4, 0.8, 0.6)].into_iter().enumerate() {
        o.push(add(boulder(at(x, y, 0.35), v(r, 0.85 * r, h), rot(0.0, 0.0, 47.0 * i as f64), 1840 + i as u64), 0.15));
    }
    o.extend(anchor(cfg));
    o.extend(post(cfg));
    for (x, y, list) in [
        (-9.6, 2.6, vec![(190.0, 1.0, 3.6, 2.6), (250.0, 1.3, 2.6, 2.7), (110.0, 1.0, 4.6, 2.5)]),
        (7.4, 7.0, vec![(10.0, 1.4, 3.6, 3.0), (80.0, 1.2, 4.8, 2.9), (160.0, 1.4, 3.0, 2.9), (-70.0, 1.4, 2.6, 2.9)]),
    ] {
        let c = at(x, y, MUD - 0.35);
        o.push(add(Ellipsoid(c + UP * 0.2, v(0.95, 0.95, 0.6), M3::ID), 0.15));
        for (deg, out, h, len) in list {
            let (s, k) = f64::to_radians(deg).sin_cos();
            let e = v(k, s, 0.0);
            o.extend(broad_leaf(cfg, c + e * 0.3, c + e * out + UP * h, e + UP * 0.1, UP + e * 0.45, len));
        }
    }
    for (x, y, s) in [(0.8, 8.9, 1.2), (1.9, 9.6, 0.9), (-9.8, -4.0, 0.9)] {
        o.extend(mushroom(cfg, at(x, y, MUD - 0.2), v(0.1, -0.1, 1.0), s * cfg.pick(1.0, 1.2)));
    }
    o
}

/// The anchor stone: a stepped block with two carved faces, the cable through its head.
fn anchor(cfg: &Cfg) -> Vec<Op> {
    let b = span();
    let l = Local(b.p(0.0, 7.7, 0.0), b.r, 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.1, 0.7], [3.1, 2.1, 0.95], 0.2), 0.1),
        add(l.cuboid([0.0, 0.0, 6.6], [2.35, 1.55, 6.3], 0.25), 0.1),
        add(l.cuboid([0.0, 0.0, 12.7], [2.75, 1.85, 0.6], 0.2), 0.1),
        add(l.cuboid([0.0, 0.0, 9.0], [2.55, 1.75, 0.35], 0.12), 0.06),
        // the hole, its rim worn
        add(hoop(l.p(0.0, -1.5, 10.8), l.dir(0.0, -1.0, 0.0), ROPE + 0.35, cfg.pick(0.4, 0.5)), 0.1),
    ];
    // signs: two on the front, one on each side
    let front = |x: f64, z: f64, s: f64| Local(l.p(x, -1.56, z), l.r, s);
    o.extend(sign(cfg, &front(-1.15, 5.2, 0.85), Sign::Spiral));
    o.extend(sign(cfg, &front(1.15, 5.2, 0.85), Sign::Number(3)));
    o.extend(sign(cfg, &front(0.0, 7.3, 0.8), Sign::Star));
    for s in [-1.0, 1.0] {
        let side = Local(l.p(2.36 * s, 0.0, 6.4), l.r * rot(0.0, 0.0, 90.0 * s), 1.0);
        o.extend(sign(cfg, &side, if s > 0.0 { Sign::Spiral } else { Sign::Star }));
    }
    // a crack from the top, moss in it and on the step
    o.push(sub(l.tube(&[[-1.3, -1.75, 13.3], [-1.0, -1.75, 11.8], [-1.75, -1.6, 10.4], [-1.55, -1.6, 9.3]], &[0.22, 0.17, 0.14, 0.1]), 0.06));
    for (q, r) in [([-2.2, -1.2, 13.1], [0.9, 0.9, 0.45]), ([2.4, -1.5, 1.6], [0.9, 0.7, 0.45]), ([-2.6, -0.6, 1.6], [0.7, 1.1, 0.4])] {
        o.push(add(l.ell(q, r), 0.25));
    }
    // orchids have settled on it
    for (q, n, s) in [([2.75, -1.5, 12.7], [0.7, -1.0, 0.25], 1.3), ([2.75, -0.1, 12.3], [1.0, -0.3, 0.1], 1.1), ([-2.6, -1.7, 9.1], [-0.6, -1.0, 0.2], 1.15)] {
        let n = l.dir(n[0], n[1], n[2]);
        let c = l.p(q[0], q[1], q[2]);
        o.extend(orchid(cfg, c + n * 0.35, n, s));
        o.extend(leaf_pair(cfg, c, n));
    }
    // the other cables wait: one coil on the ground against the stone, its end up through a ring
    let k = Local(b.p(-3.7, 4.6, MUD + 0.75), b.r, 1.0);
    o.extend(coil(cfg, &k, 1.6, cfg.choose(4, 3)));
    o.push(add(b.tube(&[[-2.5, 5.2, 1.6], [-2.2, 5.6, 3.6], [-1.75, 6.0, 6.2], [-1.6, 6.15, 8.6]], &[cfg.r_haft(0.45)]), 0.12));
    o
}

/// Two narrow leaves at the foot of an orchid.
fn leaf_pair(cfg: &Cfg, c: V3, n: V3) -> Vec<Op> {
    let side = UP.cross(n).unit();
    [-1.0, 1.0].iter().flat_map(|s| crate::kits::common::leaf(cfg, c, n + UP * 0.3, side * *s - UP * 0.7, cfg.pick(0.95, 1.15))).collect()
}

/// Post at the front end, the cable lashed over its fork.
fn post(cfg: &Cfg) -> Vec<Op> {
    let b = span();
    let y = -9.3;
    let mut o = vec![root(cfg, &[b.p(0.1, y - 0.1, -0.4), b.p(-0.1, y, 3.2), b.p(0.1, y, 6.4), b.p(0.0, y, 9.0)], &[1.35, 1.0, 0.95, 1.0], 1829)];
    for s in [-1.0, 1.0] {
        o.push(add(b.tube(&[[0.0, y, 8.0], [0.9 * s, y, 9.3], [1.25 * s, y, 11.1]], &[0.85, 0.7, 0.62]), 0.15));
        o.push(add(b.sphere([1.25 * s, y, 11.2], 0.72), 0.08));
    }
    let c = b.p(0.0, y, 0.0);
    // cord crosswise over cable and fork, and round the post
    for s in [-1.0, 1.0] {
        o.push(add(b.tube(&[[1.2 * s, y + 0.2, 10.4], [0.5 * s, y + 0.75, 10.75], [-0.5 * s, y + 0.75, 9.6], [-1.0 * s, y + 0.55, 8.7]], &[cfg.pick(0.34, 0.46)]), 0.06));
    }
    o.extend(lashing(cfg, c + UP * 7.3, UP, 0.95, cfg.choose(4, 3)));
    // the frayed end of the cable
    let e = b.p(0.0, -9.6, 9.9);
    for (dx, dz) in cfg.choose(vec![(-0.5, 0.35), (0.45, 0.5), (0.05, -0.45)], vec![(-0.4, 0.4), (0.4, -0.2)]) {
        o.push(add(curve(&[e, e + b.r * v(0.5 * dx, -0.7, 0.5 * dz), e + b.r * v(1.4 * dx, -1.25, dz - 0.35)], &[0.5, 0.42, cfg.pick(0.3, 0.46)]), 0.1));
    }
    // a vine round the post with leaves
    let climb: Vec<V3> = linspace(0.0, 1.0, 6).map(|t| { let (s, k) = (0.6 + 4.6 * t).sin_cos(); c + v(k, s, 0.0) * 1.15 + UP * (0.5 + 5.4 * t) }).collect();
    o.extend(ivy(cfg, &climb, move |p| (p - c).with_z(0.2), 0.8));
    o
}

/// The bridge so far: a cable, and one plank slung under it.
fn bridge(cfg: &Cfg) -> Vec<Op> {
    let b = span();
    let mut o = cable(cfg, &line(), ROPE, 4.6);
    let y = -6.9;
    let l = Local(b.p(0.0, y, 5.6), b.r * rot(0.0, 4.0, 0.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [3.3, 0.85, cfg.pick(0.38, 0.5)], 0.12), 0.05));
    if !cfg.fdm {
        for k in [-0.4, 0.05, 0.5] {
            for z in [-0.38, 0.38] {
                o.push(sub(l.tube(&[[-3.1, k, z], [-0.6, k + 0.12, z], [1.2, k - 0.08, z], [3.1, k, z]], &[0.09]), 0.04)); // grain
            }
        }
        o.push(sub(l.tube(&[[3.4, -0.1, 0.3], [2.6, -0.05, 0.4], [2.0, 0.0, 0.45]], &[0.13]), 0.03)); // split end
    }
    let r = cfg.pick(0.42, 0.5);
    let top = on_cable(y) + UP * (ROPE + 0.05);
    for s in [-1.0, 1.0] {
        let e = l.p(2.35 * s, 0.0, 0.0);
        o.push(add(curve(&[top, mix(top, e, 0.12) - UP * 0.1, mix(top, e, 0.55), e], &[r]), 0.08));
        // turns round the end of the plank
        for dx in cfg.choose(vec![-0.32, 0.32], vec![0.0]) {
            let loop_: Vec<[f64; 3]> = linspace(0.0, TAU, 17).map(|a| [2.35 * s + dx, 1.0 * a.cos(), cfg.pick(0.5, 0.6) * a.sin()]).collect();
            o.push(add(l.tube(&loop_, &[cfg.pick(0.34, 0.46)]), 0.06));
        }
    }
    o.extend(lashing(cfg, on_cable(y), b.dir(0.0, 1.0, 0.0), ROPE, 3));
    // an orchid travels along on the cable
    let c = b.p(-0.75, 4.1, 10.3);
    let n = b.dir(-1.0, -0.5, 0.3);
    o.extend(orchid(cfg, c + n * 0.2, n, 1.15));
    o
}

// ---------------------------------------------------------------- the weaver

/// From the rump twice round the cable, below his seat and into the knot; the tip looks out at the top.
fn tail_line() -> Vec<V3> {
    let b = body().stand;
    let mut p = vec![b.p(0.0, 1.3, 9.0), b.p(0.5, 2.5, 9.1)];
    let l = span();
    let n = 13;
    for i in 0..n {
        let t = i as f64 / (n - 1) as f64;
        let y = 3.3 - 6.7 * t;
        let c = on_cable(y);
        let (s, k) = (0.35 + 2.5 * TAU * t).sin_cos();
        p.push(c + l.r * v(1.42 * s, 0.0, 1.42 * k));
    }
    let k = knot();
    p.extend([k + UP * 0.3, k + l.r * v(-0.1, -0.7, 1.5), k + l.r * v(0.55, -1.55, 2.5), k + l.r * v(1.35, -2.0, 3.4)]);
    p
}

fn seat(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let s0 = b.stand;
    let mut o = vec![add(union![0.8; s0.ell([0.0, 0.3, 9.4], [2.0, 1.75, 1.35]), s0.ell([0.0, 0.2, 10.4], [1.85, 1.5, 1.4])], 0.3)];
    for s in [-1.0, 1.0] {
        // the thighs grip the cable, the lower legs hang
        let (hip, foot) = (s0.p(1.2 * s, 0.0, 9.3), s0.p(2.7 * s, -1.0, 2.6));
        let (k, a) = two_bone(hip, foot, 4.2, 4.2, s0.dir(0.75 * s, -1.0, 0.1));
        o.extend(bare_leg([hip, k, a], s0.dir(0.0, 1.0, 0.0), 0.82));
        // short breeches, rolled over the knee
        let hem = mix(hip, k, 0.8);
        o.push(add(Cone(hip, hem, 1.55, 1.22), 0.25));
        o.push(add(hoop(hem, k - hip, 1.08, cfg.pick(0.32, 0.45)), 0.08));
        // hind paw, toes spread
        let l = Local(a - UP * 0.7, s0.r * rot(24.0, 0.0, 14.0 * s), 1.0);
        o.push(add(union![0.4; Cone(a, l.p(0.0, 0.3, 0.1), 0.6, 0.72), l.ell([0.0, -0.75, -0.05], [0.82, 1.2, 0.52])], 0.15));
        for (x, y) in [(-0.55, -1.65), (0.0, -1.95), (0.55, -1.65)] {
            o.push(add(l.ell([x, y, -0.08], [cfg.pick(0.35, 0.42), 0.52, 0.42]), 0.05));
            if !cfg.fdm {
                o.push(add(l.cone([x, y - 0.35, -0.1], [x, y - 0.8, -0.35], 0.22, 0.15), 0.05));
            }
        }
    }
    o.push(add(curve(&tail_line(), &[0.85, 0.72, 0.62, 0.6, 0.6, 0.62, 0.62, 0.66, cfg.pick(0.4, 0.5)]), 0.12));
    o
}

/// Harness over the bare chest, belt with tools.
fn harness(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let j = b.jerkin(0.95, 0.0);
    let t = b.trunk;
    let r = cfg.pick(0.36, 0.48);
    let mut late = vec![add(j.band(-180.0, 180.0, 10.3, 0.08, cfg.pick(0.46, 0.54)), 0.06)];
    for s in [-1.0, 1.0] {
        // straps over both shoulders, crossed on the chest and on the back
        late.push(add(curve(&j.line(&[(62.0 * s, 16.1), (42.0 * s, 15.0), (8.0 * s, 13.2), (-26.0 * s, 11.4), (-40.0 * s, 10.3)], 0.08), &[r]), 0.06));
        late.push(add(curve(&j.line(&[(62.0 * s, 16.1), (125.0 * s, 15.4), (178.0 * s, 13.2), (206.0 * s, 11.6), (222.0 * s, 10.3)], 0.08), &[r]), 0.06));
    }
    let (p, n) = j.on(0.0, 12.9, 0.1);
    late.push(add(hoop(p + n * 0.12, n, 0.62, cfg.pick(0.28, 0.4)), 0.05)); // ring where they cross
    // coil of thin vine at the left hip
    let (p, n) = j.on(88.0, 9.6, 0.65);
    late.extend(coil(cfg, &Local(p - UP * 0.4, basis(n, UP * -1.0), 1.0), 1.25, cfg.choose(3, 2)));
    // mallet and the empty loop of the awl at the right one
    let (p, n) = j.on(-92.0, 10.0, 0.55);
    let l = Local(p, basis(UP + n * 0.25, t.dir(0.0, -1.0, 0.0)), 1.0);
    let h = cfg.r_haft(0.45);
    late.push(add(l.cone([0.0, 0.0, 0.6], [0.0, 0.0, -2.6], h, h), 0.08));
    late.push(add(l.disc([0.0, -1.0, 0.9], [0.0, 1.0, 0.9], 0.72, 0.72, 0.12), 0.05));
    let (p, n) = j.on(-52.0, 9.8, 0.2);
    late.push(add(hoop(p - UP * 0.45, n + UP * 0.2, 0.55, cfg.pick(0.28, 0.42)), 0.05));
    let mut o = vec![add(j, 0.35), b.neck(1.15)];
    if !cfg.fdm {
        // tufts on the chest
        for (x, z) in [(-0.5, 14.9), (0.45, 14.8), (0.0, 14.2)] {
            o.extend(lock(cfg, &t, &[[x, -1.7, z], [x, -2.15, z - 0.5], [0.8 * x, -2.05, z - 1.15]], [1.0, 0.0, 0.0], 0.3, 2, (0.32, 0.27), 0.12));
        }
    }
    o.extend(late);
    o
}

/// The knot: turns round the cable, two bights over them, and the three ends.
fn tying(cfg: &Cfg) -> Vec<Op> {
    let l = span();
    let k = knot();
    let r = cfg.pick(0.42, 0.5);
    let axis = l.dir(0.0, 1.0, 0.0);
    let mut o = Vec::new();
    for x in cfg.choose(vec![-0.95, -0.3, 0.35, 1.0], vec![-0.8, 0.0, 0.8]) {
        o.push(add(hoop(k - UP * 0.55 + axis * x, axis + l.r * v(0.12, 0.0, 0.0), ROPE + 0.3, r), 0.06));
    }
    o.push(add(Ellipsoid(k + UP * 0.45, v(1.25, 1.0, 0.8), l.r), 0.15));
    let q = |x: f64, y: f64, z: f64| k + l.r * v(x, y, z);
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[q(-0.9 * s, 0.7, 0.1), q(-0.2 * s, 0.75, 1.1), q(0.8 * s, 0.0, 1.05), q(0.7 * s, -0.8, 0.2)], &[r]), 0.06));
        // the end he pulls on: through the paw and a hand's breadth out of it
        let e = end(s);
        let d = (e - q(0.6 * s, 0.1, 0.75)).unit();
        o.push(add(curve(&[q(0.2 * s, 0.1, 0.65), mix(k + UP * 0.75, e, 0.5), e, e + d * 1.8, e + d * 2.4 - UP * 1.2], &[cfg.r_haft(0.45)]), 0.08));
    }
    // the third end, taut to the teeth and out at the corner of the mouth
    let m = teeth();
    let h = body().head;
    o.push(add(rod(q(0.0, 0.3, 0.9), m, cfg.r_haft(0.45)), 0.08));
    o.push(add(curve(&[m - h.dir(1.0, 0.0, 0.0) * 0.2, h.p(1.05, -2.15, -1.05), h.p(1.75, -2.3, -1.6), h.p(1.95, -2.2, -3.0)], &[cfg.r_haft(0.45), cfg.r_haft(0.45), cfg.pick(0.4, 0.5)]), 0.08));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let furry: Sleeve = |c, x| bare_arm(c, x, 0.98, 0.3);
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let c = end(s);
        let axis = (c - knot() - UP * 0.2).unit();
        let hold = Hold { c, axis, rh: cfg.r_haft(0.45), out: b.shoulder(s) - c, thumb: 1.0 };
        o.extend(holding(cfg, b.shoulder(s), hold, b.trunk.dir(1.0 * s, 0.35, -0.35), furry).0);
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let ([skull, detail, ears], _, _) = cat_head_ops(cfg, l.c, l.r, l.s);
    let mut o = skull;
    // mouth pulled open round the vine, two fangs over it
    o.push(add(l.ell([0.0, -1.85, -1.35], [0.62, 0.5, 0.32]), 0.12));
    o.extend(detail);
    o.push(sub(l.ell([0.0, -2.42, -1.12], [0.62, 0.3, 0.24]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.45, -2.15, -0.9], [s * 0.45, -2.35, -1.3], cfg.pick(0.24, 0.32), cfg.pick(0.15, 0.3)), 0.04));
        // brows drawn together with the effort
        o.push(add(l.tube(&[[s * 0.3, -1.95, 0.55], [s * 0.8, -1.95, 0.85], [s * 1.35, -1.5, 1.0]], &[cfg.pick(0.24, 0.36)]), 0.1));
    }
    o.extend(ears);
    // stripes on the crown
    if !cfg.fdm {
        for (x, y0, y1) in [(0.0, -1.5, 0.4), (-0.55, -1.35, 0.1), (0.55, -1.35, 0.1)] {
            o.push(sub(l.tube(&[[x, y0, 1.32], [1.1 * x, 0.5 * (y0 + y1), 1.86], [1.2 * x, y1, 1.92]], &[0.1, 0.16, 0.1]), 0.06));
        }
    }
    o
}

/// The monkey on the anchor stone; it scratches its ear with the awl.
fn onlooker(cfg: &Cfg) -> Vec<Op> {
    let b = span();
    let l = Local(b.p(0.3, 7.4, 13.2), b.r * rot(0.0, 0.0, -14.0), 0.95);
    let mut o = monkey(cfg, &l, [[-1.55, -0.7, 3.4], [0.9, -1.3, 1.3]], (10.0, -14.0));
    let w = l.p(-1.55, -0.7, 3.4);
    let d = l.dir(0.55, 0.25, 0.75);
    o.push(add(Cone(w - d * 1.1, w + d * 0.4, 0.5, 0.42), 0.05)); // handle
    o.push(add(Cone(w + d * 0.3, w + d * 1.7, cfg.pick(0.36, 0.45), cfg.pick(0.24, 0.42)), 0.04));
    o.push(add(Sphere(w - d * 1.2, 0.58), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = ravine(cfg);
    ops.extend(bridge(cfg));
    ops.extend(seat(cfg));
    ops.extend(harness(cfg));
    ops.extend(head(cfg));
    ops.extend(tying(cfg));
    ops.extend(arms(cfg));
    ops.extend(onlooker(cfg));
    let mut f = field(cfg, &ops, 0.115);
    // fur on the tail, laid toward its tip
    let tail = tail_line();
    let along = spline(&tail, 6);
    // rays from the tail that end on his arms or his chest grow nothing
    let line = along.clone();
    let keep = move |p: V3| line.iter().any(|q| (*q - p).len() < 1.15);
    let flow = move |p: V3, out: V3| {
        let near = |i: &usize| (along[*i] - p).len();
        let i = (0..along.len() - 1).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(0);
        (along[i + 1] - along[i]).unit() + out * 0.12
    };
    // only on the free tip and behind his back: between them the tail lies against the cable
    let n = tail.len();
    let mut tufts = pelt(cfg, &f, &tail[n - 4..], 0.62, (0.27, 0.95), 1828, flow.clone(), &keep);
    tufts.extend(pelt(cfg, &f, &tail[..4], 0.7, (0.27, 0.9), 1829, flow, &keep));
    f.apply_ops(&tufts);
    let l = body().head;
    let crown = l.p(0.0, 0.0, 0.85 + 1.9 * 20f64.to_radians().cos())[2] - H + 0.3;
    figure(finish(cfg, f, DIAM)?, &[("crown", crown)])
}
