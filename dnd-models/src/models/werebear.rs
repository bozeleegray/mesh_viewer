//! Werebear (hybrid form), Medium, 25 mm base: a towering, shaggy man-bear rearing up on a mossy forest floor, both
//! clawed paws raised and spread, its jaws open in a roar, a woodsman's rope belt still cinched round its gut and a
//! broken axe-haft stuck in the ground at its feet.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{rot, v, Pair, M3, UP, V3};
use crate::kits::human;
use crate::kits::human::Pose;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// Broad padded paw with five long hooked claws.
fn paw(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = (palm - f * palm.dot(f)).unit();
    let sd = pn.cross(f);
    let m = M3([sd, pn, f]);
    let mut ops = vec![add(Ellipsoid(c + f * 0.4 * s, v(1.25, 0.7, 1.1) * s, m), 0.3)];
    for i in 0..5 {
        let x = (-1.0 + 0.5 * (i as f64)) * s;
        let a = c + sd * x + f * (1.2 - 0.12 * (i as f64 - 2.0).abs()) * s;
        ops.push(add(Sphere(a, 0.42 * s), 0.15)); // finger pad
        let t1 = a + f * 0.7 * s + sd * x * 0.25;
        let t2 = t1 + f * 0.45 * s + pn * 0.55 * s;
        ops.push(add(Cone(a, t1, 0.34, 0.3), 0.08));
        ops.push(add(Cone(t1, t2, 0.3, cfg.r_feature(0.24)), 0.05)); // hooked claw
    }
    ops
}

/// Round bear skull, short heavy muzzle, roaring open jaw. Returns (body ops, detail ops, crown).
fn bear_head(cfg: &Cfg, hc: V3, rr: M3, s: f64) -> (Vec<Op>, Vec<Op>, V3) {
    let p = |q: V3| hc + rr * (q * s);
    let e = |q: V3, r: V3, k: f64, m: M3| add(Ellipsoid(p(q), r * s, m), k);
    let jawr = rr * rot(28.0, 0.0, 0.0);
    let body = vec![
        e(v(0.0, 0.2, 0.2), v(2.1, 2.0, 1.85), 0.0, rr),       // skull
        e(v(0.0, -0.6, -0.6), v(1.9, 1.6, 1.5), 0.6, rr),      // cheeks / jowls
        e(v(0.0, -2.2, -0.15), v(1.05, 1.4, 0.8), 0.5, rr),    // upper muzzle
        e(v(0.0, -2.0, -1.25), v(0.85, 1.3, 0.42), 0.3, jawr), // lower jaw, dropped
        e(v(0.0, -0.2, 1.3), v(1.7, 1.2, 0.7), 0.5, rr),       // heavy brow
    ];
    let mut det = Vec::new();
    det.push(sub(Ellipsoid(p(v(0.0, -2.3, -0.75)), v(0.7, 1.1, 0.3) * s, rr * rot(14.0, 0.0, 0.0)), 0.2)); // mouth gape
    det.push(add(Ellipsoid(p(v(0.0, -3.45, 0.0)), v(0.55, 0.38, 0.38) * s, rr), 0.12)); // nose
    for sx in [-1.0, 1.0] {
        // nostrils
        det.push(sub(Sphere(p(v(sx * 0.22, -3.75, 0.0)), 0.13 * s), 0.04));
        // upper fang
        det.push(add(Cone(p(v(sx * 0.6, -3.0, -0.55)), p(v(sx * 0.62, -3.05, -1.1)), 0.24, cfg.r_feature(0.22)), 0.05));
        // lower fang
        det.push(add(Cone(p(v(sx * 0.55, -3.0, -1.35)), p(v(sx * 0.6, -3.05, -0.95)), 0.22, cfg.r_feature(0.2)), 0.05));
        det.push(add(Ellipsoid(p(v(sx * 1.45, 0.6, 1.75)), v(0.55, 0.4, 0.55) * s, rr), 0.2)); // round ear
        det.push(sub(Ellipsoid(p(v(sx * 1.45, 0.3, 1.8)), v(0.3, 0.2, 0.32) * s, rr), 0.1)); // ear hollow
        det.push(sub(Sphere(p(v(sx * 0.85, -1.3, 0.75)), 0.25 * s), 0.08)); // eye socket
        det.push(add(Sphere(p(v(sx * 0.85, -1.25, 0.72)), 0.2 * s), 0.04)); // small eye
    }
    (body, det, p(v(0.0, 0.2, 2.0)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1088;
    let diam = 25.0;
    let (_, top, r_top) = base_dims(diam);
    let h = cfg.vox(0.085);
    let zz = |z: f64| top + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.2, zz(11.8)),
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(-8.0, 0.0, 0.0),
        head_rot: v(-10.0, 0.0, 0.0),
        span_mul: 1.15,
        head_scale: 1.0,
        leg_mul: 0.9,
        ankle: Pair([v(-2.9, -0.8, zz(1.8)), v(2.9, 2.6, zz(1.8))]),
        toe: Pair([v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        hand: Pair([v(-7.6, -2.6, zz(22.8)), v(7.4, -2.2, zz(22.2))]),
        elbow_pole: Pair([v(-1.0, 0.3, -0.5), v(1.0, 0.3, -0.5)]),
        ..Pose::default()
    };
    let jt = human::solve_pose(&pose);
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = human::torso_ops(&jt, 1.2, 1.35);
    ops.extend([
        add(Ellipsoid(pc(v(0.0, 1.3, 2.0)), v(3.4, 2.2, 2.3) * s, rc), 0.9), // shoulder hump
        add(Ellipsoid(pc(v(0.0, -1.1, -2.2)), v(3.0, 2.4, 2.4) * s, rc), 0.9), // pot belly
    ]);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.35, false));
        ops.extend(human::leg_ops(&jt, sx, 1.3));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(UP);
        let fc = v(an[0], an[1], zz(0.6)) + tf * 0.8;
        let mf = M3([sd, tf, UP]);
        ops.push(add(Cone(an, fc, 1.05, 0.95), 0.3));
        ops.push(add(Ellipsoid(fc + tf * 0.5, v(1.25, 1.7, 0.65), mf), 0.3)); // broad bear foot
        for i in 0..5 {
            let x = -0.9 + 0.45 * (i as f64);
            let tp = fc + tf * (1.9 - 0.15 * (i as f64 - 2.0).abs()) + sd * x;
            // toe pad
            ops.push(add(Sphere(tp + v(0.0, 0.0, -0.05), 0.36), 0.1));
            // claw
            det.push(add(Cone(tp + tf * 0.2, tp + tf * 0.75 + v(0.0, 0.0, -0.35), 0.26, cfg.r_feature(0.22)), 0.04));
        }
        let wr = jt.wrist[sx];
        let fwd = (jt.hand[sx] - jt.elbow[sx] + v(0.0, 0.0, 2.0)).unit();
        ops.extend(paw(cfg, wr + fwd * 0.3, fwd, v(0.0, -1.0, 0.2), s * 1.3));
    }
    // roaring bear head
    let hr = jt.rh * rot(-6.0, 0.0, 0.0);
    let hc = jt.head + jt.rh * v(0.0, -0.2, 0.0);
    let (hb, hd, crown) = bear_head(cfg, hc, hr, s * 1.0);
    ops.extend(hb);
    // thick neck
    ops.push(add(Cone(jt.neck, hc, 1.9, 1.7), 0.8));
    det.extend(hd);
    let mut f = Field::new(v(-r_top, -r_top, top - 0.7), v(r_top, r_top, zz(31.0)), h);
    f.apply_ops(&ops);
    // shaggy coat
    let (n1, n2) = (Noise3::new(0.8, seed), Noise3::new(0.32, seed + 1));
    f.ripple(0.5, |p| 0.07 * n1.at(p) - 0.05 * n2.at(p).abs());
    f.apply_each(&det);
    // shaggy fur tufts: back of the head, shoulders, spine and forearms
    let mut tufts = Vec::new();
    for j in 0..12 {
        let t = j as f64 / 11.0;
        let o = hc + (jt.pelvis - hc) * t;
        tufts.push((o, rc * v(rng.uniform(-0.6, 0.6), 1.0, 0.2 - 0.6 * t).unit()));
    }
    for sx in [-1.0, 1.0] {
        for t in [0.3, 0.55, 0.8] {
            let o = jt.elbow[sx] + (jt.wrist[sx] - jt.elbow[sx]) * t;
            tufts.push((o, v(sx * 1.0, 0.6, -0.3).unit()));
        }
        tufts.push((jt.sh[sx], v(sx * 1.0, 0.3, 0.4).unit()));
    }
    for (o, d) in tufts.iter().copied() {
        let Some(tp) = f.surface_point(o, d, 8.0) else {
            continue;
        };
        for _ in 0..2 {
            let dd = (d + rng.normal3() * 0.25 + v(0.0, 0.0, -0.5)).unit();
            f.add(Cone(tp - dd * 0.3, tp + dd * rng.uniform(0.6, 0.95), 0.55, cfg.r_feature(0.38)), 0.25);
        }
    }
    // torn shirt rags and a rope belt
    let pel = jt.pelvis;
    let up = rp * UP;
    f.add(Ring(pel + up * 0.8, up.unit(), 3.2 * s, cfg.r_feature(0.38)), 0.15);
    f.floor(top - 0.6);
    f.within(r_top - 0.25);
    let head_top = crown[2] - top;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // forest floor: moss, pine cones, a fallen log, a broken axe haft
    let mut gops = vec![add(Cone(v(-9.5, 5.5, zz(0.4)), v(-2.0, 10.0, zz(0.4)), 1.1, 0.95), 0.3)]; // fallen log
    gops.push(add(Cone(v(-2.2, 9.9, zz(0.4)), v(-1.2, 9.4, zz(1.6)), 0.4, 0.34), 0.15)); // snapped branch
    for _ in 0..6 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.5, 10.5));
        let c = v(r * a.cos(), r * a.sin(), zz(0.35));
        if c[1] > 4.0 && c[0] < -1.0 {
            continue;
        }
        let m = rot(0.0, 80.0, rng.uniform(0.0, 180.0));
        gops.push(add(Ellipsoid(c, v(0.5, 0.5, 0.8), m), 0.05)); // pine cone
        for k_ in 0..3 {
            gops.push(add(Ellipsoid(c + m * v(0.0, 0.0, -0.5 + 0.5 * (k_ as f64)), v(0.6, 0.6, 0.2), m), 0.05));
        }
    }
    for _ in 0..5 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(3.0, 10.0));
        gops.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), zz(0.0)), v(1.4, 1.1, 0.45), M3::ID), 0.4));
        // moss mound
    }
    let hb_ = v(6.5, -6.5, zz(0.0));
    gops.push(add(Cone(hb_, hb_ + v(1.2, 0.8, 4.2), 0.42, 0.4), 0.1)); // axe haft stuck in the ground
    gops.push(add(Cuboid(hb_ + v(1.2, 0.8, 3.8), v(0.3, 1.2, 0.7), 0.12, rot(0.0, 15.0, 35.0)), 0.05)); // axe head
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(top - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Earth, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
