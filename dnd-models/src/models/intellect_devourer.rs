//! Intellect Devourer, Tiny, 25 mm base: a living brain on four clawed, beast-like legs, which eats the mind of its
//! victim and moves into the skull. A wizard has dozed off over his spellbook, cheek on his fist. The devourer has
//! climbed the pile of books behind him; one forepaw lifts the hat off his bald head, the other tests the skull. Only
//! the owl on the desk has noticed.
use crate::bases::base_dims;
use crate::geom::{interp, rot, v, M3, UP, V3};
use crate::kits::limbs::limb;
use crate::kits::person;
use crate::kits::sculpt::{bump, finish, ground, spline, step, Local, Profile};
use crate::kits::undead::taper;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 1140;
/// Size of the devourer, against the first sculpt, where it was alone on the base.
const SIZE: f64 = 0.8;
/// Top of the desk and of the pile of books over the base top.
const DESK: f64 = 5.4;
const PILE: f64 = 9.6;

/// Cut winding sulci and the fissure into the brain field fc. The zero lines of a sum of plane waves of one
/// wavelength in random directions wander at an even spacing, as the folds of a brain do; the distance to the
/// nearest line comes from the gradient.
fn fold(cfg: &Cfg, fc: &mut Field, m: M3, c: V3) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let mut smooth = fc.clone();
    smooth.map(|_, d| d.min(4.0));
    smooth.blur(3.0);
    let mut rng = Rng::new(SEED + 7);
    let k: Vec<V3> = (0..26).map(|_| rng.normal3(0.0, 1.0).unit() * (TAU / 2.25)).collect();
    let waves: Vec<(V3, f64)> = k.into_iter().zip(rng.uniforms(0.0, TAU, 26)).collect();
    let step = [v(fc.h, 0.0, 0.0), v(0.0, fc.h, 0.0), v(0.0, 0.0, fc.h)];
    fc.map(|p, d| {
        if d.abs() >= 1.8 {
            return d;
        }
        // evaluate the pattern at the nearest surface point, so the grooves cut straight in and leave no thin flakes
        let n = V3(step.map(|e| (smooth.sample(p + e) - smooth.sample(p - e)) / (2.0 * e.len())));
        let n = n / n.len().max(0.2);
        let at = p - n * d;
        let (mut q, mut slope) = (0.0, V3::splat(0.0));
        for (k, phase) in &waves {
            let t = k.dot(at) + phase;
            q += t.cos();
            slope = slope - *k * t.sin();
        }
        // along the surface
        let slope = slope - n * slope.dot(n);
        let dist = q.abs() / slope.len().max(3.0);
        let t = (1.0 - dist / 0.62).clamp(0.0, 1.0);
        // rounded folds
        let groove = (1.0 - (1.0 - t * t).max(0.0).sqrt()) * fp(0.8, 0.65);
        let V3([u, _, w]) = m.inv(p - c);
        let fissure = (1.0 - u.abs() / 0.6).clamp(0.0, 1.0) * ((w + 1.5) / 2.0).clamp(0.0, 1.0);
        d * 0.85 + groove.max(fissure) - 0.25
    });
    fc.map(|_, d| d.min(4.0));
    fc.blur(0.7);
}

/// Leg from root over joint (elbow or knee) and wrist (or hock) to a clawed paw centred on `paw`; the toes
/// point along yaw (degrees, 0 = -Y) and tip down by pitch degrees.
fn leg(cfg: &Cfg, [root, joint, wrist, paw]: [V3; 4], yaw: f64, pitch: f64, r: [f64; 3], bulge: f64) -> Vec<Op> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);

    let mut ops = vec![add(Cone(root, joint, r[0], r[1]), 0.6)];
    let (up, lo) = ((joint - root).unit(), (wrist - joint).unit());
    // points out of the bend, over the joint
    let bend = (up - lo).unit();
    // upper bellies, front and back
    for (a, s, rad) in [(0.42, 0.78, 0.62), (0.5, -0.72, 0.58)] {
        ops.push(add(
            Cone(
                root + (joint - root) * (a - 0.28) + bend * s * r[0],
                root + (joint - root) * (a + 0.32) + bend * s * 0.75 * r[1],
                r[0] * rad * bulge,
                r[1] * 0.55,
            ),
            0.12,
        ));
    }
    let side = up.cross(lo).unit();
    // flank strands, running from the upper leg over the joint into the lower
    for sg in [-1.0, 1.0] {
        let q = [
            root + (joint - root) * 0.1 + side * sg * r[0] * 0.3,
            root + (joint - root) * 0.5 + side * sg * r[0] * 0.62,
            joint + side * sg * r[1] * 0.82 - bend * 0.15,
            joint + (wrist - joint) * 0.6 + side * sg * r[2] * 0.72,
            wrist + side * sg * r[2] * 0.6,
        ];
        ops.push(add(taper(&spline(&q, 8), 0.62, 0.34), 0.1));
    }
    // creased skin over the joint
    for t in [0.0, 0.3, 0.6] {
        ops.push(sub(
            Tube::new(
                &[-0.9, 0.0, 0.9]
                    .map(|vs: f64| joint + (wrist - joint) * (0.1 + 0.16 * t) + bend * r[1] * 1.25 + side * vs * r[1]),
                &[0.2, 0.26, 0.2],
                false,
            ),
            0.08,
        ));
    }
    // veins winding over the skin
    if !cfg.fdm {
        for (sg, t0) in [(1.0, 0.25), (-1.0, 0.4)] {
            let q = [
                root.lerp(joint, t0) + bend * r[0] * 0.85 + side * sg * r[0] * 0.35,
                root.lerp(joint, 0.75) + bend * r[1] * 0.75 + side * sg * r[1] * 0.75,
                joint.lerp(wrist, 0.3) + bend * r[1] * 0.3 + side * sg * r[1] * 0.95,
                joint.lerp(wrist, 0.65) + bend * r[2] * 0.75 + side * sg * r[2] * 0.6,
                wrist + bend * r[2] * 0.95,
            ];
            ops.push(add(taper(&spline(&q, 6), 0.2, 0.17), 0.06));
        }
    }
    // the point of the joint
    ops.push(add(Sphere(joint + bend * 0.4, r[1] * 0.8), 0.12));
    ops.push(add(Cone(joint, wrist, r[1], r[2]), 0.3));
    // lower belly
    ops.push(add(
        Cone(joint + (wrist - joint) * 0.12 - bend * 0.5, joint + (wrist - joint) * 0.55 - bend * 0.35, r[1] * 0.85, r[2] * 0.75),
        0.12,
    ));
    // tendon
    ops.push(add(Cone(joint + (wrist - joint) * 0.35 + bend * r[2] * 0.75, wrist + bend * r[2] * 0.55, 0.42, 0.36), 0.08));
    ops.push(add(Cone(wrist, paw, r[2], fp(0.95, 1.0)), 0.3));
    let ps = rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0);
    ops.push(add(Ellipsoid(paw, v(1.45, 1.3, 0.85), ps), 0.35));
    let ns = cfg.choose(4, 3);
    for j in 0..ns {
        let t = (j as f64 - (ns as f64 - 1.0) / 2.0) / ((ns as f64 - 1.0) / 2.0);
        let ts = ps * rot(0.0, 0.0, t * 34.0);
        let base = paw + ps * v(t * 0.95, -0.45, 0.1);
        let ln = 1.0 - 0.18 * t.abs();
        // knuckle
        let k = base + ts * v(0.0, -1.0 * ln, 0.45);
        let e = base + ts * v(0.0, -1.85 * ln, -0.15);
        ops.push(add(Cone(base, k, 0.58, fp(0.56, 0.62)), 0.12));
        ops.push(add(Cone(k, e, fp(0.54, 0.62), fp(0.48, 0.58)), 0.1));
        let cl = [v(0.0, 0.1, 0.12), v(0.0, -0.7, 0.2), v(0.0, -1.3, -0.1), v(0.0, -1.6, -0.6)].map(|q| e + ts * q);
        ops.push(add(taper(&spline(&cl, 5), fp(0.44, 0.56), cfg.tip(0.2)), 0.06));
    }
    ops
}

/// The devourer: brain, cerebellum, the sinew under them and the four legs.
fn devourer(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let c = v(0.9, 3.9, h + 18.4);
    let m = rot(15.0, -7.0, -10.0); // front low, bent over the sleeper
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * SIZE;
    let e = |x: f64, y: f64, z: f64| v(x, y, z) * SIZE;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(l(sx * 2.3, -0.2, 0.5), e(3.5, 6.5, 4.3), m), if sx < 0.0 { 0.0 } else { 0.3 }));
        ops.push(add(Ellipsoid(l(sx * 3.3, -0.9, -1.6), e(2.7, 4.3, 2.4), m), 0.4)); // temporal lobe
    }
    ops.push(add(Ellipsoid(l(0.0, -0.2, 0.2), e(3.0, 6.1, 3.9), m), 0.45)); // keeps the fissure from splitting it
    let mut brain = Field::from_ops(&ops, cfg.vox(0.095), 0.9);
    fold(cfg, &mut brain, m, c);
    let (lo, hi) = (brain.lo + V3::splat(brain.h), brain.lo + v(brain.n[0] as f64, brain.n[1] as f64, brain.n[2] as f64) * brain.h - V3::splat(2.0 * brain.h));
    o.push(add(Func(move |p| brain.sample(p), lo, hi), 0.0));
    // cerebellum: two finely ridged lobes, and the stump of the brain stem
    for sx in [-1.0, 1.0] {
        let ridge = |p: V3| 0.13 * (7.0 * (p[2] - 0.3 * p[1])).sin();
        o.push(add(Displace(Ellipsoid(l(sx * 1.35, 5.2, -2.3), e(2.1, 2.0, 1.8), m), ridge, 0.2), 0.12));
    }
    o.push(add(limb(&[l(0.0, 3.6, -3.4), l(0.0, 5.0, -4.9), l(0.1, 5.7, -6.2)], &[1.1, 0.85, 0.7], 6), 0.4));
    o.push(add(Ellipsoid(l(0.0, -0.4, -3.3), e(3.7, 5.0, 1.5), m), 0.45)); // sinew

    let z = |x: f64, y: f64, z: f64| v(x, y, h + z);
    // on the wizard's crown
    o.extend(leg(cfg, [l(3.0, -3.0, -3.0), z(5.8, -1.3, 17.0), z(3.3, -2.9, 17.0), z(1.3, -3.2, 15.35)], -62.0, 16.0, [1.4, 0.82, 0.62], 1.15));
    // on the tip of the hat
    o.extend(leg(cfg, [l(-3.0, -3.2, -2.6), z(-5.0, -0.4, 17.9), z(-6.6, -2.7, 19.6), z(-7.0, -3.7, 19.3)], -18.0, 52.0, [1.4, 0.82, 0.62], 1.15));
    // on the pile
    o.extend(leg(cfg, [l(3.1, 2.8, -3.2), z(5.7, 4.0, 13.7), z(4.5, 8.3, 12.5), z(3.6, 6.7, PILE + 0.7)], 18.0, 0.0, [1.8, 1.05, 0.72], 1.1));
    o.extend(leg(cfg, [l(-3.1, 2.8, -3.0), z(-4.0, 4.2, 13.6), z(-3.0, 8.4, 12.5), z(-2.0, 6.9, PILE + 0.7)], -18.0, 0.0, [1.8, 1.05, 0.72], 1.1));
}

/// Closed book, its spine toward -x of m; `e`: half length, half depth, half thickness.
fn book(cfg: &Cfg, c: V3, m: M3, e: V3, o: &mut Vec<Op>) {
    let l = Local::new(c, m, 1.0);
    let [a, b, t] = e.0;
    let (board, deep) = (cfg.pick(0.24, 0.3), cfg.pick(0.35, 0.16)); // half thickness of a board; how far the leaves lie back
    let leaves = move |p: V3| {
        let q = l.local(p);
        let line = 0.06 * (TAU * q[2] / 0.5).cos();
        (q[0].abs() - a + deep).max(q[1].abs() - b + deep).max(q[2].abs() - t + 0.1) + line
    };
    let r = V3::splat(a.max(b) + 0.4);
    o.push(add(Func(leaves, c - r, c + r), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([0.0, 0.0, s * (t - board)], [a, b, board], 0.08), 0.0));
    }
    // rounded spine with its bands
    let back = move |p: V3| {
        let q = l.local(p);
        let band = 0.16 * (bump(q[1].abs() - 0.62 * b, 0.4) + bump(q[1].abs() - 0.2 * b, 0.35));
        ((q[0] + a - 0.35).hypot(0.8 * q[2]) - 0.8 * t - 0.12 - band).max(q[1].abs() - b).max(q[2].abs() - t).max(q[0] + a - 0.3)
    };
    o.push(add(Func(back, c - r - V3::splat(t), c + r + V3::splat(t)), 0.03));
}

/// The pile the devourer has climbed, and the smaller one with the skull of an earlier host.
fn books(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let mut z = h - 0.1;
    let rows = [(0.4, 7.0, 4.6, 2.9, 0.95, 4.0), (0.9, 6.9, 4.3, 2.8, 0.7, 173.0), (0.3, 7.0, 4.5, 2.7, 0.9, -7.0), (1.2, 7.0, 4.0, 2.75, 0.75, 188.0), (0.6, 6.9, 4.4, 2.6, 0.85, 6.0), (0.8, 7.0, 4.3, 2.7, 0.72, 176.0)];
    let k = (PILE + 0.1) / rows.iter().map(|r| 2.0 * r.4).sum::<f64>();
    for (x, y, a, b, t, turn) in rows {
        let t = k * t;
        book(cfg, v(x, y, z + t), rot(0.0, 0.0, turn), v(a, b, t + 0.02), o);
        z += 2.0 * t;
    }
    let mut z = h - 0.1;
    for (x, y, a, b, t, turn) in [(8.0, 1.9, 2.3, 2.0, 0.75, 100.0), (7.8, 2.1, 2.0, 1.75, 0.6, 62.0)] {
        book(cfg, v(x, y, z + t), rot(0.0, 0.0, turn), v(a, b, t + 0.02), o);
        z += 2.0 * t;
    }
    o.extend(person::skull(cfg, v(8.0, 1.9, z + 1.75), rot(-6.0, 4.0, 28.0), 0.82, false));
    o.push(add(Ellipsoid(v(8.0, 2.2, z + 0.4), v(0.9, 0.9, 0.7), M3::ID), 0.1)); // it stands on this
}

fn desk(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let grain = |p: V3| 0.05 * (5.5 * p[1] + 1.2 * (0.7 * p[0]).sin()).sin();
    o.push(add(Displace(Cuboid(v(0.0, -5.75, h + DESK - 0.45), v(7.5, 3.1, 0.45), 0.15, M3::ID), grain, 0.06), 0.0));
    o.push(add(Cuboid(v(0.0, -5.6, h + 2.3), v(6.7, 2.45, 2.7), 0.1, M3::ID), 0.05));
    o.push(add(Cuboid(v(0.0, -5.7, h + 0.35), v(7.2, 2.85, 0.5), 0.15, M3::ID), 0.08));
    // panels: a raised field in a sunken frame, front and sides
    for x in [-4.4, 0.0, 4.4] {
        o.push(sub(Cuboid(v(x, -8.05, h + 2.7), v(1.85, 0.32, 1.45), 0.1, M3::ID), 0.05));
        o.push(add(Cuboid(v(x, -7.75, h + 2.7), v(1.3, 0.28, 0.95), 0.15, M3::ID), 0.08));
        o.push(add(Sphere(v(x, -8.1, h + 2.7), 0.36), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(Cuboid(v(s * 6.7, -5.6, h + 2.7), v(0.3, 1.75, 1.45), 0.1, M3::ID), 0.05));
        o.push(add(Cuboid(v(s * 6.45, -5.6, h + 2.7), v(0.28, 1.2, 0.95), 0.15, M3::ID), 0.08));
    }
    // the open spellbook
    let c = v(0.3, -6.35, h + DESK);
    let lines = cfg.pick(0.12, 0.0);
    let pages = move |p: V3| {
        let q = p - c;
        let x = q[0].abs();
        let top = 0.35 + 0.75 * step(0.0, 0.9, x) * (1.0 - 0.45 * step(1.2, 3.4, x));
        let ink = lines * step(0.25, 0.4, (q[1] * 2.9).sin().abs()) * step(0.55, 0.75, x) * step(2.9, 2.7, x) * step(1.75, 1.6, q[1].abs());
        smax(0.8 * (q[2] - top - lines * 0.5 + ink), (x - 3.25).max(q[1].abs() - 2.05).max(-0.15 - q[2]), 0.08)
    };
    o.push(add(Func(pages, c - v(3.6, 2.4, 0.5), c + v(3.6, 2.4, 1.6)), 0.0));
    o.push(add(Cuboid(c + UP * 0.1, v(3.55, 2.35, 0.24), 0.1, M3::ID), 0.0));
    // candle in its dish, burnt low
    let q = v(5.7, -7.2, h + DESK);
    let l = Local::new(q, M3::ID, 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.1], [0.0, 0.0, 0.4], 1.0, 1.25, 0.1), 0.05));
    o.push(add(l.disc([0.0, 0.0, 0.2], [0.0, 0.0, 2.7], 0.8, 0.72, 0.15), 0.25));
    for (a, low, r) in [(0.3, 0.5, 0.3), (1.7, 1.4, 0.26), (2.9, 0.6, 0.3), (4.1, 1.1, 0.28), (5.2, 0.4, 0.32)] {
        let d = v(f64::cos(a), f64::sin(a), 0.0) * 0.74;
        o.push(add(Cone(q + d + UP * 2.55, q + d * 1.12 + UP * low, 0.22, r), 0.1));
    }
    o.push(add(l.vine(&[[0.0, 0.0, 2.5], [0.0, 0.0, 3.3], [0.1, 0.0, 4.0], [-0.05, 0.0, 4.9]], &[0.36, 0.55, 0.42, cfg.pick(0.18, 0.45)]), 0.06));
}

/// The sleeping wizard, sitting on the floor.
fn wizard(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let body = Profile(vec![
        [0.0, 5.3, 3.9, 0.0, 1.0],
        [1.4, 5.0, 3.7, 0.0, 1.0],
        [3.2, 3.7, 2.9, 0.0, 0.9],
        [5.6, 3.0, 2.2, 0.0, 0.4],
        [7.8, 3.3, 1.9, 0.0, -0.2],
        [9.2, 2.8, 1.6, 0.0, -0.6],
        [10.2, 1.3, 1.1, -0.1, -1.0],
    ]);
    let (lo, hi) = body.bbox(0.5);
    let nz = Noise3::new(2.0, SEED + 2);
    let robe = move |p: V3| {
        let q = v(p[0], p[1], p[2] - h);
        let (a, d, r) = body.polar(q[0], q[1], q[2]);
        let deep = interp(q[2], &[0.0, 2.0, 6.0, 9.0], &[0.42, 0.36, 0.2, 0.0]);
        let fold = deep * (9.0 * a + 1.6 * nz.at(q * 0.5) + 0.25 * q[2]).sin();
        (0.72 * (d - r - fold)).max(q[2] - 10.3).max(-0.4 - q[2])
    };
    o.push(add(Func(robe, lo + UP * h, hi + UP * h), 0.0));
    // hood of the robe, lying on the back; a cord round the waist
    o.push(add(Ellipsoid(v(0.0, 1.0, h + 9.0), v(2.3, 1.25, 1.35), rot(-28.0, 0.0, 0.0)), 0.3));
    o.push(add(Ring(v(0.0, -0.7, h + 10.0), v(0.0, -0.45, 0.9).unit(), 1.55, 0.55), 0.2));

    let sleeve = |sh: V3, el: V3, wr: V3, o: &mut Vec<Op>| {
        let d = (wr - el).unit();
        o.push(add(limb(&[sh, sh.lerp(el, 0.5), el], &[1.25, 1.15, 1.05], 5), 0.4));
        o.push(add(Cone(el, wr - d * 0.9, 1.05, 1.3), 0.25)); // wide cuff
        o.push(sub(Cone(wr - d * 0.5, wr + d, 0.75, 0.95), 0.1));
        o.push(add(Cone(wr - d * 1.5, wr + d * 0.3, 0.6, 0.52), 0.05));
        let u = (el - sh).unit();
        for (a, b, t, r) in [(sh, el, 0.35, 1.05), (sh, el, 0.7, 0.98), (el, wr, 0.15, 0.95), (el, wr, 0.42, 1.02)] {
            let w = (b - a).unit();
            o.push(add(Ring(a.lerp(b, t), (w + u.cross(d).unit() * 0.4).unit(), r, 0.24), 0.2));
        }
    };
    let z = |x: f64, y: f64, q: f64| v(x, y, h + q);
    // the arm that carries the head
    let wr = z(-3.0, -3.8, 9.0);
    sleeve(z(-2.7, -0.4, 8.7), z(-4.4, -4.0, 6.4), wr, o);
    let fist = z(-2.75, -3.75, 10.3);
    o.push(add(Ellipsoid(fist, v(0.75, 0.95, 0.9), rot(0.0, 18.0, 0.0)), 0.15));
    for i in 0..cfg.choose(4, 3) {
        let y = -4.55 + cfg.pick(0.46, 0.62) * f64::from(i);
        o.push(add(Cone(z(-3.35, y, 10.55), z(-2.9, y - 0.05, 11.15), cfg.pick(0.27, 0.36), cfg.pick(0.26, 0.34)), 0.05));
    }
    o.push(add(Cone(z(-3.2, -4.4, 9.8), z(-2.5, -4.85, 10.5), 0.3, 0.27), 0.05));
    // the other lies on the page, the quill slipping out of it
    let wr = z(3.2, -5.0, 7.0);
    sleeve(z(2.7, -0.4, 8.7), z(5.1, -2.9, 6.7), wr, o);
    let f = v(-0.85, -0.6, -0.12);
    o.extend(person::open_hand(cfg, wr + f.unit() * 0.9 - UP * 0.1, f, v(0.0, 0.0, -1.0), 1.0, 0.45, 0.35, true));
    let (a, b) = (z(1.7, -6.9, 6.5), z(5.6, -5.0, 10.9));
    o.push(add(Cone(a, b, cfg.pick(0.24, 0.45), cfg.pick(0.2, 0.42)), 0.05));
    let (mid, half) = (a.lerp(b, 0.66), cfg.pick(0.34, 0.52));
    let along = (b - a).unit();
    let side = along.cross(v(0.0, 1.0, 0.0)).unit();
    let face = along.cross(side);
    let vane = move |p: V3| {
        let q = p - mid;
        let (x, y, t) = (q.dot(side), q.dot(face), q.dot(along));
        let barb = 0.08 * (TAU * (t - 0.9 * x.abs()) / 0.9).sin();
        let w = 0.92 * (1.0 - (t / 2.1).powi(2)).max(0.0).sqrt();
        smax(y.abs() - half + 0.07 * step(-0.5, 0.5, (TAU * (t - 0.9 * x.abs()) / 0.9).sin()) * step(0.15, 0.3, x.abs()), (x.abs() - w - barb).max(t.abs() - 2.1), 0.1) * 0.8
    };
    o.push(add(Func(vane, mid - V3::splat(2.5), mid + V3::splat(2.5)), 0.04));

    // neck and head
    let hd = Local::new(z(-0.55, -2.95, 12.25), rot(13.0, -17.0, -6.0), 1.0);
    o.push(add(Cone(z(0.0, -0.7, 9.6), hd.p(0.0, 0.6, -1.0), 1.15, 1.05), 0.25));
    o.extend(person::head(cfg, hd.c, hd.r, hd.s, 1.0));
    for s in [-1.0, 1.0] {
        // closed lids, their lashes, bags under them
        o.push(add(hd.ell([s * 0.64, -1.93, 0.0], [0.5, 0.34, 0.4]), 0.06));
        o.push(sub(hd.vine(&[[s * 0.2, -2.3, -0.12], [s * 0.64, -2.36, -0.27], [s * 1.08, -2.14, -0.1]], &[0.09, 0.13, 0.09]), 0.03));
        // brows, tufts of hair over the ears, moustache
        o.push(add(hd.vine(&[[s * 0.3, -2.3, 0.95], [s * 0.85, -2.3, 0.98], [s * 1.6, -1.85, 0.4]], &[0.26, 0.33, cfg.pick(0.18, 0.4)]), 0.06));
        for (y, q, w) in [(-0.3, 0.5, 1.5), (0.4, 0.75, 1.9), (1.1, 0.7, 2.0), (1.7, 0.5, 1.7)] {
            let x = 1.86 * (1.0 - (y / 2.45_f64).powi(2)).max(0.1).sqrt();
            o.push(add(hd.vine(&[[s * x * 0.86, y, q + 0.35], [s * (x + 0.28), y + 0.1, q - 0.3], [s * (x + 0.45), y + 0.25, q - w], [s * (x + 0.95), y + 0.35, q - w - 0.55]], &[0.38, 0.5, 0.42, cfg.pick(0.2, 0.45)]), 0.08));
        }
        o.push(add(hd.vine(&[[s * 0.1, -2.5, -1.06], [s * 0.8, -2.4, -1.12], [s * 1.35, -2.1, -1.7], [s * 1.75, -2.0, -2.8]], &[0.24, 0.33, 0.3, cfg.pick(0.18, 0.42)]), 0.05));
    }
    for x in [-0.75, 0.0, 0.75] {
        o.push(add(hd.vine(&[[x * 0.8, 2.0, 0.7], [x, 2.55, -0.2], [x * 1.1, 2.6, -1.4], [x * 1.3, 2.9, -2.2]], &[0.35, 0.5, 0.42, cfg.pick(0.22, 0.45)]), 0.08));
    }
    // beard: from the jaw down onto the book, in waves
    let chin = hd.p(0.0, -1.55, -3.05);
    let end = z(0.35, -6.0, 6.75);
    o.push(add(limb(&[chin, chin.lerp(end, 0.4) + v(0.1, 0.05, 0.0), chin.lerp(end, 0.75), end], &[0.95, 1.15, 0.95, 0.6], 6), 0.2));
    for i in 0..9 {
        let t = f64::from(i) / 4.0 - 1.0;
        let root = hd.p(1.25 * t, -1.95 + 1.1 * t * t, -2.9 + 1.3 * t * t);
        let tip = end + v(1.55 * t, -0.9 + 0.75 * t * t, -0.05 + 0.25 * t.abs());
        let w = 0.32 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let out = v(0.75 * t, -0.75, 0.0);
        let pts = [root, root.lerp(tip, 0.3) + out + v(w, 0.0, 0.0), root.lerp(tip, 0.62) + out * 0.9 - v(w, 0.0, 0.0), tip];
        o.push(add(limb(&pts, &[0.36, 0.46, 0.42, cfg.pick(0.22, 0.42)], 6), 0.06));
    }
    snore(&hd, o);
}

/// Cut after the beard, which would fill it: the mouth, wide open.
fn snore(hd: &Local, o: &mut Vec<Op>) {
    o.push(sub(hd.ell([0.0, -2.3, -1.98], [0.62, 0.95, 0.52]), 0.12));
    o.push(add(hd.ell([0.0, -1.55, -2.35], [0.45, 0.5, 0.22]), 0.08)); // tongue
}

/// The hat, dangling from the claws by its tip.
fn hat(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-6.9, -4.6, h + 12.7), rot(8.0, 9.0, 0.0), 1.0);
    let half = cfg.pick(0.42, 0.55);
    let brim = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let z = -0.35 * (r / 3.0).powi(2) + 0.28 * (r / 3.0).powi(2) * (3.0 * a + 0.6).sin();
        smax((q[2] - z).abs() - half, r - 3.0, 0.3) * 0.85
    };
    o.push(add(Func(brim, l.c - V3::splat(3.6), l.c + V3::splat(3.6)), 0.0));
    o.push(add(l.vine(&[[0.0, 0.0, 0.3], [0.15, 0.0, 1.8], [-0.15, 0.0, 3.4], [0.1, 0.2, 4.8], [0.55, 0.3, 6.5]], &[1.75, 1.42, 1.02, 0.72, 0.42]), 0.15));
    for (z, r, t) in [(2.3, 1.22, 0.3), (3.5, 0.94, -0.35), (4.6, 0.7, 0.3)] {
        o.push(add(Ring(l.p(0.0, 0.03, z), l.dir(t, 0.2, 1.0).unit(), r, 0.22), 0.15)); // creases
    }
    o.push(add(Ring(l.p(0.0, 0.0, 0.55), l.dir(0.0, 0.0, 1.0), 1.65, 0.33), 0.03));
    o.push(add(l.cuboid([0.0, -1.95, 0.6], [0.55, 0.3, 0.55], 0.08), 0.02));
    o.push(sub(l.cuboid([0.0, -2.25, 0.6], [0.24, 0.15, 0.24], 0.03), 0.02));
    o.push(sub(l.ell([0.0, 0.0, -0.2], [1.0, 1.0, 1.0]), 0.2)); // hollow
}

/// The owl: bolt upright, eyes wide, looking up at what has the hat.
fn owl(cfg: &Cfg, h: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-5.5, -7.0, h + DESK), rot(0.0, 0.0, -4.0), 1.0);
    o.push(add(l.ell([0.0, 0.1, 1.45], [1.1, 1.0, 1.65]), 0.0));
    o.push(add(l.vine(&[[0.0, 0.7, 1.0], [0.0, 1.15, 0.2]], &[0.55, 0.4]), 0.15)); // tail
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.0, 0.2, 1.5], [0.36, 0.85, 1.25], rot(-10.0, s * 8.0, 0.0)), 0.06));
        for x in [-0.22, 0.22] {
            o.push(add(l.cone([s * 0.5 + x, -0.7, 0.2], [s * 0.5 + 1.3 * x, -1.1, 0.12], 0.24, 0.2), 0.05));
        }
    }
    if !cfg.fdm {
        for (z, n) in [(0.95, 3), (1.45, 4), (1.95, 3)] {
            for i in 0..n {
                let a = (f64::from(i) - 0.5 * f64::from(n - 1)) * 0.42;
                let k = (1.0 - ((z - 1.45) / 1.65_f64).powi(2)).sqrt();
                o.push(add(l.ell([1.1 * k * a.sin(), 0.1 - 0.98 * k * a.cos(), z], [0.2, 0.12, 0.26]), 0.03));
            }
        }
    }
    let f = Local::new(l.p(0.0, 0.0, 3.35), l.r * rot(-24.0, 5.0, 0.0), 1.0);
    o.push(add(f.ell([0.0, 0.0, 0.0], [1.22, 1.05, 1.0]), 0.12));
    for s in [-1.0, 1.0] {
        let c = [s * 0.55, -0.9, 0.08];
        o.push(add(f.ell_r(c, [0.6, 0.25, 0.6], rot(0.0, 0.0, s * 18.0)), 0.03));
        o.push(sub(f.ell_r([s * 0.57, -1.18, 0.08], [0.42, 0.2, 0.42], rot(0.0, 0.0, s * 18.0)), 0.03));
        o.push(add(f.sphere([s * 0.55, -0.98, 0.08], 0.24), 0.02));
        o.push(add(f.cone([s * 0.65, -0.35, 0.65], [s * 1.05, -0.3, 1.45], 0.38, cfg.pick(0.18, 0.4)), 0.1)); // ear tufts, up
    }
    o.push(add(f.cone([0.0, -1.05, -0.05], [0.0, -1.3, -0.5], 0.24, cfg.pick(0.15, 0.3)), 0.03));
}

/// A tub of scrolls, and sheets that have slid to the floor.
fn litter(h: f64, o: &mut Vec<Op>) {
    let l = Local::new(v(-8.0, 2.2, h), M3::ID, 1.0);
    let staves = move |p: V3| {
        let q = l.local(p);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let side = 1.85 + 0.16 * (q[2] * 0.9).sin();
        let gap = 0.12 * bump((6.0 * a).sin(), 0.35);
        smax(r - side + gap, (q[2] - 3.4).max(-0.4 - q[2]), 0.12).max(-(r - side + 0.55).max(2.7 - q[2])) * 0.85
    };
    o.push(add(Func(staves, l.p(-2.4, -2.4, -0.4), l.p(2.4, 2.4, 3.8)), 0.0));
    for z in [0.8, 2.6] {
        o.push(add(Ring(l.p(0.0, 0.0, z), UP, 1.9, 0.2), 0.03));
    }
    for (x, y, dx, dy, z, r) in [(-0.6, -0.5, -0.5, -0.7, 6.2, 0.56), (0.6, -0.6, 0.6, -0.5, 5.4, 0.5), (0.1, 0.6, -0.2, 0.8, 7.0, 0.6), (-0.9, 0.5, -0.9, 0.4, 5.3, 0.46), (0.95, 0.45, 0.9, 0.6, 6.0, 0.48)] {
        let (a, b) = (l.p(x, y, 1.0), l.p(x + dx, y + dy, z));
        let d = (b - a).unit();
        o.push(add(Local::new(a, M3::ID, 1.0).disc([0.0; 3], (b - a).0, r, r, 0.06), 0.03));
        o.push(sub(Cone(b - d * 0.25, b + d, 0.5 * r, 0.5 * r), 0.03));
        o.push(add(Sphere(b - d * 0.2, 0.2), 0.02));
        o.push(add(Ring(a.lerp(b, 0.72), d, r, 0.14), 0.02)); // ribbon
    }
    let sheet = |x: f64, y: f64, a: f64, b: f64, turn: f64, o: &mut Vec<Op>| {
        let l = Local::new(v(x, y, h + 0.3), rot(0.0, 0.0, turn), 1.0);
        let f = move |p: V3| {
            let q = l.local(p);
            let curl = 0.4 * step(0.2 * a, a, q[0]);
            smax(0.8 * (q[2] - curl - 0.2), (q[0].abs() - a).max(q[1].abs() - b), 0.08).max(-0.6 - q[2])
        };
        let e = V3::splat(a.max(b) * 1.5);
        o.push(add(Func(f, l.c - e, l.c + e), 0.0));
    };
    sheet(9.4, -3.2, 1.3, 1.0, 70.0, o);
    sheet(-9.6, -2.6, 1.2, 0.95, 118.0, o);
}

/// Floorboards with their joints and nails.
fn boards() -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let nz = Noise3::new(1.5, SEED + 1);
    move |x, y| {
        let row = (x / 2.6).floor();
        let u = x - 2.6 * (row + 0.5);
        let joint = (y + 5.1 * row).rem_euclid(9.5) - 4.75;
        let gap = bump(1.3 - u.abs(), 0.24).max(bump(joint, 0.22));
        let nail = bump((u.abs() - 0.8).hypot(joint.abs() - 0.6), 0.35);
        let grain = 0.05 * (6.0 * u + 1.6 * nz.at(v(0.6 * x, 0.25 * y, row))).sin();
        0.22 + 0.06 * (2.3 * row).sin() + grain - 0.28 * gap + 0.12 * nail
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = vec![ground(h, r_top, 1.2, boards())];
    desk(cfg, h, &mut o);
    books(cfg, h, &mut o);
    litter(h, &mut o);
    owl(cfg, h, &mut o);
    wizard(cfg, h, &mut o);
    hat(cfg, h, &mut o);
    devourer(cfg, h, &mut o);
    let solid = finish(cfg, DIAM, 0.1, cfg.pick(0.04, 0.09), &o)?;
    let top = solid.bounding_box().ok_or("empty figure")?.max()[2] - h;
    figure(solid, &[("head_top", top)])
}
