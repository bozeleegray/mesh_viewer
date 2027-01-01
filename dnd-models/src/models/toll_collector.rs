//! Toll Collector (#1688), Medium NPC, 25 mm base: a dwarf behind her lowered barrier, one hand on the pole and the other
//! held out for the coin. The one who has to pay is a snail that thought it could cross along the pole.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::dwarf::dwarf;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::person::open_hand;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.96;
/// The barrier: y and height of the pole, x of the post it turns in and of the fork it lies in.
const POLE_Y: f64 = -4.7;
const POLE_Z: f64 = 9.6 + H;
const POST: f64 = -8.0;
const FORK: f64 = 9.0;
const POLE_R: f64 = 0.64;
/// Middle of the snail's shell along the pole.
const SNAIL: f64 = 7.0;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.4, 9.4),
        pelvis_rot: v(3.0, 0.0, 0.0),
        chest_rot: v(7.0, 0.0, 5.0),
        head_rot: v(8.0, 3.0, 20.0),
        span_mul: 1.1,
        hand: Sides(v(-3.3, POLE_Y, POLE_Z), at(2.7, -6.1, 11.9)),
        elbow_pole: Sides(v(-0.9, 0.3, -0.5), v(0.8, 0.5, -0.8)),
        ankle: Sides(at(-2.4, -0.4, 1.35), at(2.5, 0.6, 1.35)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        ..dwarf()
    }
    .solve()
}

/// Planks across the bridge, with butt joints, nails and a little grain.
fn planks(x: f64, y: f64) -> f64 {
    let u = (y + 1.1) / 2.7;
    let i = u.floor();
    let side = (u - i).min(1.0 - (u - i)) * 2.7;
    let w = x + 5.3 * (1.9 * i).sin();
    let end = (w - 14.0 * (w / 14.0).round()).abs();
    let nail = ((u - i - 0.5).abs() * 2.7 - 0.7).hypot(end - 0.75);
    let grain = 0.035 * (9.0 * (u - i) + 0.7 * (0.8 * x + i).sin()).sin();
    0.42 * ((side.min(end) - 0.08) / 0.2).clamp(0.0, 1.0) + 0.05 * (3.0 * i).sin() + grain + 0.13 * ((0.4 - nail) / 0.12).clamp(0.0, 1.0)
}

/// The coat above the belt, in the frame of the chest.
fn coat(j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    Gown {
        rows: vec![
            [-3.0, 3.0, 2.5, 0.0, -0.05],
            [-1.6, 3.0, 2.5, 0.0, -0.1],
            [0.0, 3.15, 2.45, 0.0, -0.05],
            [1.2, 3.15, 2.15, 0.0, 0.05],
            [1.9, 2.6, 1.7, 0.0, 0.1],
            [2.6, 1.5, 1.25, 0.0, 0.12],
        ],
        folds: |_: f64, _: f64| 0.0,
        frame: Local(j.chest, j.rc, 1.0),
    }
}

/// Its long skirts, in the frame of the pelvis.
fn tails(cfg: &Cfg, j: &Joints) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(1.0, 0.8);
    Gown {
        rows: vec![
            [-7.1, 4.5, 4.3, 0.0, 0.0],
            [-5.0, 4.2, 3.95, 0.0, 0.0],
            [-2.5, 3.8, 3.45, 0.0, 0.0],
            [0.0, 3.4, 2.95, 0.0, 0.0],
            [1.5, 3.1, 2.6, 0.0, 0.0],
            [2.6, 3.0, 2.5, 0.0, 0.0],
            [3.3, 3.0, 2.5, 0.0, 0.0],
        ],
        // flat in front, where it buttons
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(-7.1, 0.34), (-3.0, 0.2), (1.5, 0.05), (2.5, 0.0)]);
            deep * amp * smoothstep(0.3, 0.9, a.abs()) * (8.0 * a.abs() + 0.4).cos()
        },
        frame: Local(j.pelvis, j.rp, 1.0),
    }
}

/// Large flat button with its rim, on a surface with the normal n.
fn button(cfg: &Cfg, c: V3, n: V3) -> Vec<Op> {
    let r = 0.58;
    let mut o = vec![add(Disc(c - n * 0.35, c + n * cfg.pick(0.22, 0.32), r, 0.1), 0.04)];
    if !cfg.fdm {
        o.push(add(hoop(c + n * 0.2, n, r - 0.1, 0.16), 0.03));
        for s in [-1.0, 1.0] {
            o.push(sub(Sphere(c + n * 0.26 + UP * (0.15 * s), 0.09), 0.02));
        }
    }
    o
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (top, low) = (coat(j), tails(cfg, j));
    let c = Local(j.chest, j.rc, 1.0);
    let l = low.frame;
    let rim = cfg.pick(0.32, 0.46);
    let mut o = vec![add(tails(cfg, j), 0.0)];
    o.push(sub(l.ell([0.0, 0.0, -7.7], [3.7, 3.5, 1.9]), 0.12)); // hollow under the hem
    o.push(add(coat(j), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(c.ell([s * 1.2, -1.55, -0.1], [1.3, 0.95, 1.05]), 0.8));
    }
    o.push(add(low.band(-180.0, 180.0, -6.75, 0.05, rim), 0.08)); // bound hem
    // the overlap of the front, open below the last button
    let edge: Vec<(f64, f64)> = [2.2, 0.0, -2.5, -5.0, -7.0].map(|z| (9.0, z)).into();
    o.push(add(curve(&low.line(&edge, 0.0), &[rim]), 0.1));
    o.push(sub(curve(&low.line(&[(3.5, -4.2), (2.5, -5.6), (1.5, -7.3)], 0.1), &[0.1, cfg.pick(0.4, 0.5), cfg.pick(0.75, 0.85)]), 0.1));
    for z in [1.0, -1.0, -3.1] {
        let (p, n) = low.on(-1.0, z, 0.1);
        o.extend(button(cfg, p, n));
    }
    for z in [1.3, -0.4, -1.8] {
        let (p, n) = top.on(0.0, z, 0.22);
        o.extend(button(cfg, p, n));
    }
    // pocket flaps
    for s in [-1.0, 1.0] {
        let flap = low.line(&[(s * 34.0, -1.2), (s * 48.0, -1.0), (s * 62.0, -1.2)], 0.12);
        o.push(add(curve(&flap, &[cfg.pick(0.4, 0.5)]), 0.1));
        if !cfg.fdm {
            o.push(sub(curve(&low.line(&[(s * 34.0, -1.75), (s * 48.0, -1.6), (s * 62.0, -1.75)], 0.05), &[0.1]), 0.04));
        }
    }
    // belt and buckle
    for z in cfg.choose(vec![2.2, 2.75], vec![2.5]) {
        o.push(add(low.band(-180.0, 180.0, z, 0.12, cfg.pick(0.36, 0.55)), 0.06));
    }
    let (p, n) = low.on(0.0, 2.5, 0.45);
    let m = basis(n, UP);
    o.push(add(Cuboid(p, v(0.95, 0.8, cfg.pick(0.32, 0.45)), 0.12, m), 0.04));
    o.push(sub(Cuboid(p + n * 0.4, v(0.55, 0.42, 0.3), 0.08, m), 0.04));
    o.push(add(Cone(p + n * 0.15 - m.0[0] * 0.7, p + n * 0.15 + m.0[0] * 0.6, cfg.pick(0.16, 0.3), cfg.pick(0.16, 0.3)), 0.03));
    // standing collar, open at the throat
    let collar: Vec<[f64; 3]> = linspace(28.0, 332.0, 15).map(|a: f64| {
        let (s, k) = a.to_radians().sin_cos();
        [1.62 * s, 0.15 - 1.5 * k, 2.75 + 0.25 * (1.0 - k) * 0.5]
    }).collect();
    o.push(add(c.tube(&collar, &[cfg.pick(0.46, 0.55)]), 0.12));
    o
}

/// Neck, sleeves with turned-back cuffs, the hand on the pole and the open one, boots.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let mut o = vec![add(Cone(c.p(0.0, 0.3, 1.9), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.25 * S, 1.1 * S), 0.3)];
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(j.sh[s], 1.5), 0.5));
        o.extend(bandit::arm_ops(j, s, 1.14, false));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        let d = (w - e).unit();
        o.push(add(Cone(mix(e, w, 0.55), mix(e, w, 0.88), 1.12, 1.24), 0.08));
        o.push(add(hoop(mix(e, w, 0.9), d, 1.02, cfg.pick(0.32, 0.45)), 0.06));
        o.push(sub(Cone(mix(e, w, 0.93), w + d * 0.6, 0.72, 0.9), 0.06));
        o.push(add(Cone(mix(e, w, 0.7), w, 0.72, 0.62), 0.08));
        let out = v(s, 0.0, 0.0).perp(d).unit();
        o.push(add(Sphere(mix(e, w, 0.74) + out * 1.2, cfg.pick(0.32, 0.46)), 0.04)); // cuff button
        o.extend(bandit::leg_ops(j, s, 1.05));
        let (boot, detail) = bandit::boot_ops(cfg, j, s, H + 0.36, 0.7, false, 0.3);
        o.extend(boot);
        o.extend(detail);
    }
    // right hand over the pole, the thumb toward the middle
    let (h, w) = (j.hand[-1.0], j.wrist[-1.0]);
    let a = v(1.0, 0.0, 0.0);
    let out = (w - h).perp(a).unit();
    o.extend(grip(cfg, h, -a, out, POLE_R, 1.05, -1.0));
    o.push(add(Cone(w, h + out * (POLE_R + 0.4), 0.62, 0.62), 0.25));
    // left hand flat, palm up
    let (h, w) = (j.hand[1.0], j.wrist[1.0]);
    let f = v(0.1, -1.0, 0.04).unit();
    o.extend(open_hand(cfg, h, f, UP, 1.12, 0.2, 0.3, true));
    o.push(add(Cone(w, h - f * 0.5, 0.62, 0.5), 0.25));
    o
}

/// Braid laid round the head like a crown: two rows of lobes that lean together.
fn crown(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let m = Local(l.p(0.0, 0.25, 1.2), l.r * rot(-14.0, 0.0, 0.0), l.s);
    let n = cfg.choose(17, 10);
    let (a, b, w) = (1.85, 2.05, cfg.pick(0.74, 0.9));
    let mut o = Vec::new();
    let ring: Vec<V3> = linspace(0.0, TAU, 33).map(|t| m.p(a * t.sin(), b * t.cos(), 0.0)).collect();
    o.push(add(Tube::new(&ring, &[0.5 * l.s; 33], true), 0.05));
    for t in round(n, 0.1) {
        let (s, c) = t.sin_cos();
        let (along, out) = (v(a * c, -b * s, 0.0).unit(), v(s, c, 0.55).unit());
        let across = along.cross(out);
        for k in [-1.0, 1.0] {
            let lean = m.r * (along + across * (0.62 * k)).unit();
            let q = m.p(a * s, b * c, 0.0) + m.r * (out * 0.12 - across * (0.4 * k * w));
            o.push(add(Ellipsoid(q, v(0.6, 0.7, 0.92) * w, basis(lean, m.r * out)), cfg.pick(0.04, 0.12)));
        }
    }
    o
}

/// Broad face, one eyebrow up at the snail; the braids.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = woman(cfg, &l, &Woman {
        look: (0.13, -0.12),
        brows: [0.0, 0.28],
        nose: (0.62, 0.38),
        broad: 1.16,
        // firmly shut, the corners down
        mouth: [[-0.62, -1.8, -1.5], [-0.25, -2.1, -1.36], [0.25, -2.1, -1.36], [0.62, -1.8, -1.52]],
    });
    o.extend(crown(cfg, &l));
    let c = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        // ears stand out from the hair
        o.push(add(l.ell_r([s * 1.95, 0.0, -0.3], [cfg.pick(0.32, 0.46), 0.5, 0.72], rot(-12.0, 0.0, s * 18.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 2.26, -0.12, -0.25], [0.18, 0.24, 0.4]), 0.06));
            o.push(add(l.sphere([s * 2.05, -0.15, -1.15], 0.32), 0.05)); // ear stud
        }
        let line = [
            l.p(s * 1.6, 0.5, -0.9),
            l.p(s * 1.95, 0.1, -1.9),
            c.p(s * 2.35, -1.15, 1.75),
            c.p(s * 2.6, -1.95, 0.1),
            c.p(s * 2.6, -2.15, -1.5),
            c.p(s * 2.5, -2.3, -2.7),
        ];
        o.extend(plait(cfg, &line, v(0.2 * s, -1.0, 0.1), 0.78));
        o.push(add(curve(&line[..5], &[0.5]), 0.05)); // core
    }
    o
}

/// The badge on its chain, the coin box on its strap, tally stick and keys.
fn office(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (top, low) = (coat(j), tails(cfg, j));
    let c = Local(j.chest, j.rc, 1.0);
    let mut o = Vec::new();
    // chain, hanging to her right
    let (hang, n) = top.on(-27.0, -1.1, 0.42);
    let mut chain: Vec<V3> = vec![c.p(-1.7, 0.2, 2.45), c.p(-1.8, -1.3, 1.95)];
    chain.extend(top.line(&[(-42.0, 0.7)], 0.3));
    chain.push(hang + UP * 0.8);
    chain.extend(top.line(&[(2.0, 0.55), (26.0, 1.5)], 0.32));
    chain.push(c.p(1.7, -0.9, 2.35));
    chain.push(c.p(1.7, 0.2, 2.45));
    if cfg.fdm {
        o.push(add(curve(&chain, &[0.46]), 0.06));
    } else {
        o.push(add(curve(&chain, &[0.24]), 0.05));
        let q = spline(&chain, 12);
        let mut run = 0.0;
        for i in 1..q.len() {
            run += (q[i] - q[i - 1]).len();
            if run > 0.68 {
                run = 0.0;
                o.push(add(Ellipsoid(q[i], v(0.36, 0.36, 0.42), basis(q[i] - q[i - 1], n)), 0.03));
            }
        }
    }
    // badge: the arch of the bridge over a wave
    let m = basis(n, UP);
    let on = |x: f64, y: f64, z: f64| hang + m.0[0] * x + m.0[1] * y + n * z;
    o.push(add(Disc(on(0.0, 0.0, -0.4), on(0.0, 0.0, 0.2), 1.02, 0.1), 0.05));
    o.push(add(hoop(on(0.0, 0.0, 0.18), n, 0.92, cfg.pick(0.2, 0.3)), 0.04));
    let r = cfg.pick(0.17, 0.3);
    o.push(add(curve(&[on(-0.6, -0.15, 0.2), on(-0.3, 0.32, 0.22), on(0.3, 0.32, 0.22), on(0.6, -0.15, 0.2)], &[r]), 0.04));
    if !cfg.fdm {
        o.push(add(curve(&[on(-0.55, -0.45, 0.2), on(-0.2, -0.33, 0.2), on(0.15, -0.5, 0.2), on(0.55, -0.38, 0.2)], &[0.13]), 0.03));
    }

    // coin box at her left hip, a coin stuck in the slot
    let b = Local(j.pelvis + j.rp * v(4.35, 0.1, -0.2), j.rp * rot(0.0, -6.0, 8.0), 1.0);
    o.push(add(b.cuboid([0.0, 0.0, 0.0], [1.0, 1.55, 1.15], 0.12), 0.05));
    o.push(add(b.cuboid([0.0, 0.0, 1.2], [1.12, 1.67, cfg.pick(0.3, 0.42)], 0.12), 0.03));
    for y in [-1.0, 1.0] {
        o.push(add(b.cuboid([0.12, y, 0.0], [1.02, 0.28, 1.3], 0.08), 0.03)); // iron straps
    }
    o.push(add(b.cuboid([1.0, 0.0, 0.45], [0.26, 0.42, 0.5], 0.1), 0.04)); // lock
    o.push(sub(b.cone([1.3, 0.0, 0.5], [1.3, 0.0, 0.2], cfg.pick(0.13, 0.16), 0.09), 0.02));
    let coin = cfg.pick(0.31, 0.5);
    o.push(add(Disc(b.p(-coin, 0.0, 1.75), b.p(coin, 0.0, 1.75), 0.75, 0.08), 0.03));
    // its strap over her right shoulder
    let box_at = |y: f64| c.r.inv(b.p(-0.1, y, 1.3) - c.c).0;
    let strap = [
        box_at(-1.3),
        [2.75, -1.75, -1.7],
        [1.7, -2.6, -0.7],
        [0.3, -2.75, 0.35],
        [-1.15, -2.0, 1.55],
        [-1.75, -0.4, 2.35],
        [-1.6, 0.9, 2.2],
        [-0.8, 2.15, 1.1],
        [0.7, 2.6, -0.5],
        [2.4, 2.0, -2.0],
        box_at(1.3),
    ];
    o.push(add(c.tube(&strap, &[cfg.pick(0.42, 0.55)]), 0.06));

    // tally stick behind the belt
    let (p, n) = low.on(-46.0, 2.4, 0.35);
    let m = basis((UP + v(-0.15, 0.0, 0.0)).unit(), n);
    let half = cfg.pick(0.34, 0.5);
    o.push(add(Cuboid(p, v(half + 0.08, half, 2.3), 0.1, m), 0.05));
    for k in 0..cfg.choose(5, 3) {
        let q = p + m.0[2] * (2.0 - cfg.pick(0.42, 0.7) * f64::from(k)) + m.0[1] * (half + 0.05);
        o.push(sub(Cone(q - m.0[0] * 0.7, q + m.0[0] * 0.7, cfg.pick(0.12, 0.18), cfg.pick(0.12, 0.18)), 0.02));
    }
    // ring of keys at her right hip
    let (p, n) = low.on(-92.0, 1.2, 0.5);
    let side = UP.cross(n).unit();
    let r = cfg.pick(0.31, 0.48);
    o.push(add(hoop(p, n, 0.85, r), 0.05));
    o.push(add(Cone(p + UP * 0.8, p + UP * 1.6 - n * 0.2, r, r), 0.05));
    for (x, len) in cfg.choose(vec![(-0.75, 2.2), (0.05, 2.8), (0.8, 2.0)], vec![(-0.55, 2.4), (0.75, 2.0)]) {
        let a = p + side * (0.6 * x) - UP * 0.75 + n * 0.05;
        let e = low.on(-92.0 + 12.0 * x, 0.4 - len, 0.4).0;
        o.push(add(Cone(a, e, r, r), 0.05));
        o.push(add(Cone(e + UP * 0.1, e + UP * 0.1 + side * 0.75, r, r), 0.04)); // bit
    }
    o
}

/// Pole, post, fork and counterweight.
fn barrier(cfg: &Cfg) -> Vec<Op> {
    let p = |x: f64| v(x, POLE_Y, POLE_Z);
    let stripe = cfg.pick(0.09, 0.0);
    let (x0, x1) = (-10.4, 10.0);
    let pole = move |q: V3| {
        let (y, z) = (q[1] - POLE_Y, q[2] - POLE_Z);
        // painted in a spiral, the paint standing proud
        let band = smoothstep(-0.12, 0.12, (y.atan2(z) + 1.5 * q[0]).sin()) - 0.5;
        smax((y.hypot(z) - POLE_R - stripe * band) * 0.9, (x0 - q[0]).max(q[0] - x1), 0.15)
    };
    let mut o = vec![add(Func(pole, v(x0 - 0.2, POLE_Y - 1.0, POLE_Z - 1.0), v(x1 + 0.2, POLE_Y + 1.0, POLE_Z + 1.0)), 0.0)];
    o.push(add(Sphere(p(x1), POLE_R + 0.12), 0.08));
    // post with a slot, a pin and a sloping cap
    let c = at(POST, POLE_Y, 0.0);
    o.push(add(Cuboid(c + UP * 5.6, v(0.85, 0.85, 5.9), 0.12, M3::ID), 0.1));
    o.push(add(Cuboid(c + UP * 11.6, v(1.1, 1.1, cfg.fdm_min(0.35, 0.5)), 0.12, M3::ID), 0.06));
    o.push(add(Cone(c + UP * 11.7, c + UP * 12.5, 0.8, 0.45), 0.1));
    o.push(add(Cuboid(c + UP * 0.6, v(1.15, 1.15, 0.6), 0.15, M3::ID), 0.1));
    let pin = cfg.pick(0.36, 0.5);
    o.push(add(Cone(p(POST) - v(0.0, 1.15, 0.0), p(POST) + v(0.0, 1.15, 0.0), pin, pin), 0.04));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(add(hoop(p(POST) + v(0.0, 0.9 * s, 0.0), v(0.0, 1.0, 0.0), 0.5, 0.18), 0.03));
            let grain = [c + v(0.35 * s, -0.88, 1.6), c + v(0.2 * s, -0.88, 4.0), c + v(0.4 * s, -0.88, 7.8)];
            o.push(sub(curve(&grain, &[0.08]), 0.03));
        }
    }
    // stone tied to the short end
    let w = p(-9.95) - UP * 2.0;
    o.push(add(boulder(w, v(1.0, 0.95, 1.25), M3::ID, 1688), 0.05));
    let r = cfg.pick(0.34, 0.48);
    o.push(add(hoop(p(-9.95), v(1.0, 0.0, 0.0), POLE_R + 0.12, r), 0.05));
    o.push(add(Cone(p(-9.95) - UP * 0.7, w + UP * 0.6, r + 0.08, r + 0.08), 0.06));
    o.push(add(hoop(w, v(1.0, 0.0, 0.2), 1.02, r), 0.05));
    // forked rest at the other end
    let f = at(FORK, POLE_Y, 0.0);
    o.push(add(Cone(f - UP * 0.3, f + UP * 7.9, 0.8, 0.66), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[f + UP * 7.4, f + v(0.0, 1.0 * s, 8.6), f + v(0.0, 1.2 * s, 10.6)], &[0.6, 0.52, cfg.pick(0.44, 0.52)]), 0.15));
    }
    for z in cfg.choose(vec![6.7, 7.2], vec![7.0]) {
        o.push(add(hoop(f + UP * z, UP, 0.68, r), 0.05));
    }
    o
}

/// The snail on the pole, drawn up to look at the hand and at her.
fn snail(cfg: &Cfg) -> Vec<Op> {
    let l = Local(v(SNAIL, POLE_Y, POLE_Z + POLE_R), M3::ID, 1.0);
    let mut o = vec![
        // foot along the pole, neck and head up
        add(l.tube(&[[1.9, 0.0, 0.0], [0.6, 0.0, 0.2], [-1.2, 0.0, 0.3], [-2.0, 0.0, 0.9], [-2.3, 0.0, 1.75]], &[cfg.pick(0.32, 0.5), 0.62, 0.68, 0.6, 0.6]), 0.1),
        add(l.ell([-0.4, 0.0, 0.05], [1.9, 0.8, 0.35]), 0.15),
    ];
    // shell: a coil that tightens and rises toward her left side
    let coil: Vec<[f64; 3]> = linspace(0.0, 4.4 * PI, 45).map(|t| {
        let k = (-0.115 * t).exp();
        [0.35 + 1.0 * k * (t + 2.6).cos(), 0.18 * (1.0 - k), 1.55 + 1.0 * k * (t + 2.6).sin()]
    }).collect();
    let rs: Vec<f64> = linspace(0.0, 4.4 * PI, 45).map(|t| 0.72 * (-0.115 * t).exp()).collect();
    let pts: Vec<V3> = coil.iter().map(|q| l.p(q[0], q[1], q[2])).collect();
    for s in [-1.0, 1.0] {
        let bulge = v(0.0, 0.3 * s, 0.0);
        let side: Vec<V3> = pts.iter().enumerate().map(|(i, &q)| q + bulge * (0.4 + 0.02 * i as f64)).collect();
        o.push(add(Tube::new(&side, &rs, true), 0.03));
    }
    o.push(add(l.ell([0.35, 0.0, 1.55], [1.25, 0.6, 1.25]), 0.03));
    let r = cfg.pick(0.31, 0.5);
    for s in [-1.0, 1.0] {
        let e = [-2.45 - 0.1 * s, 0.45 * s + 0.1, 3.1 + 0.2 * s];
        o.push(add(l.cone([-2.35, 0.25 * s, 1.95], e, r, r), 0.08));
        o.push(add(l.sphere(e, cfg.pick(0.4, 0.54)), 0.05));
        if !cfg.fdm {
            o.push(add(l.cone([-2.7, 0.2 * s, 1.6], [-3.15, 0.35 * s, 1.35], 0.3, 0.3), 0.05)); // feelers
        }
    }
    o
}

/// Bridge planks, the signboard with its coin, the lantern on its bollard.
fn bridge(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![ground(base_dims(DIAM).2, 1.0, planks)];
    // sign: a post, two boards, a coin
    let q = at(-6.1, 6.4, 0.0);
    o.push(add(Cone(q - UP * 0.3, q + UP * 16.4, 0.82, 0.66), 0.12));
    o.push(add(Sphere(q + UP * 16.5, 0.85), 0.08));
    let b = Local(q + v(-0.1, -0.95, 13.3), rot(0.0, 3.0, -8.0), 1.0);
    let t = cfg.pick(0.38, 0.55);
    for (z, w, shift) in [(1.02, 2.95, 0.05), (-1.02, 2.85, -0.1)] {
        o.push(add(b.cuboid([shift, 0.0, z], [w, t, 1.0], 0.14), 0.02));
    }
    o.push(add(b.cuboid([0.0, 0.35, 0.0], [0.7, 0.4, 1.7], 0.1), 0.05));
    let disc = |r: f64, y0: f64, y1: f64| Disc(b.p(0.0, y0, 0.0), b.p(0.0, y1, 0.0), r, 0.08);
    o.push(add(disc(1.62, 0.0, -t - 0.3), 0.03));
    o.push(add(hoop(b.p(0.0, -t - 0.3, 0.0), b.dir(0.0, 1.0, 0.0), 1.45, cfg.pick(0.2, 0.3)), 0.04));
    // crown on the coin
    let r = cfg.pick(0.17, 0.3);
    let y = -t - 0.32;
    let zigzag = [[-0.75, y, -0.5], [-0.85, y, 0.5], [-0.38, y, 0.0], [0.0, y, 0.7], [0.38, y, 0.0], [0.85, y, 0.5], [0.75, y, -0.5], [-0.75, y, -0.5]];
    o.push(add(Tube::new(&zigzag.map(|q| b.p(q[0], q[1], q[2])), &[r; 8], true), 0.03));
    if !cfg.fdm {
        for (x, z) in [(-2.4, 1.0), (2.45, 1.0), (-2.4, -1.0), (2.2, -1.0)] {
            o.push(add(b.sphere([x, -t, z], 0.2), 0.03)); // nails
        }
        for z in [1.4, 0.75, -0.7, -1.35] {
            for s in [-1.0, 1.0] {
                o.push(sub(b.cone([s * 1.8, -t - 0.03, z], [s * 2.7, -t - 0.03, z + 0.08 * s], 0.07, 0.05), 0.02));
            }
        }
    }
    // bollard with a turn of rope, the lantern on it
    let c = at(7.2, 4.6, 0.0);
    let k = |z: f64| c + UP * z;
    o.push(add(Cone(k(-0.3), k(4.0), 1.35, 1.25), 0.1));
    o.push(add(Disc(k(3.7), k(4.5), 1.6, 0.25), 0.08));
    let coil: Vec<V3> = linspace(0.0, 2.6 * TAU, 60).map(|a| k(1.5 + 0.68 * a / TAU) + v(a.cos(), a.sin(), 0.0) * 1.45).collect();
    o.push(add(Tube::new(&coil, &[cfg.pick(0.36, 0.45); 60], true), 0.05));
    o.push(add(Disc(k(4.4), k(5.1), 1.35, 0.1), 0.04));
    o.push(add(Ellipsoid(k(6.5), v(0.95, 0.95, 1.6), M3::ID), 0.06)); // glass
    let bar = cfg.pick(0.32, 0.48);
    for a in round(4, 0.5) {
        let d = v(a.cos(), a.sin(), 0.0) * 1.08;
        o.push(add(Cone(k(5.0) + d, k(8.0) + d, bar, bar), 0.04));
    }
    o.push(add(Disc(k(7.8), k(8.35), 1.45, 0.12), 0.04));
    o.push(add(Cone(k(8.3), k(9.3), 1.05, 0.5), 0.06));
    o.push(add(hoop(k(10.0), v(0.5, 1.0, 0.0), 0.75, cfg.pick(0.32, 0.48)), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = clothes(cfg, &j);
    ops.extend(bridge(cfg)); // after the hollow of the coat
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(office(cfg, &j));
    ops.extend(barrier(cfg));
    ops.extend(snail(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.112), DIAM)?.into())
}
