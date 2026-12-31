//! Taffy Ooze, Large, 50 mm base: a vat of saltwater taffy that kept on pulling itself. It heaves up a twisted trunk
//! that folds over at the top into a slack, stringing maw, and throws out ropes of itself to stick to anything that
//! moves.
//!
//! It has caught a confectioner's halfling apprentice by the ankle and pulls. The apprentice has both arms locked round
//! the hook post, cheek against the wood, and is stretched level between the two, screaming, apron hanging down, the
//! toque already on the floor. A skein of the ooze's own taffy is looped over the hook. The one before had a helmet: it
//! is sunk in the body, taffy welling out of its face, and a hand still gropes out of the folds beside it.
//!
//! Built from the confectionery kit (`kits::candy`, #481): pulled strands wound round a leaning trunk, all of them with the
//! satin lines of the pulling, burst bubbles, sagging folds at the foot, strings across the mouth, ribbons that have come
//! away from the trunk.
//!
//! Base: piped frosting under a spreading skirt of taffy, the toque, sprinkles. Original design. Stand-in stat block:
//! Ochre Jelly.
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::common::{arclen, tube_chunks};
use crate::kits::person;
use crate::kits::place::{facing, Local};
use crate::kits::prims::Blade;
use crate::kits::undead::{even, spline};
use crate::noise::{bubbles, Noise3};
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 4819;

/// Point above the top of the base.
fn zz(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, base_dims(DIAM).1 + z)
}

/// Line of the trunk with its arc length and radii.
fn trunk() -> (Vec<V3>, Vec<f64>, Vec<f64>) {
    let p = spline(
        &[
            zz(0.6, 5.6, 1.0),
            zz(0.2, 5.4, 6.0),
            zz(-0.8, 5.0, 12.0),
            zz(-0.6, 3.6, 18.0),
            zz(0.2, 0.0, 22.8),
            zz(0.6, -4.6, 23.6),
        ],
        12,
    );
    let s = arclen(&p);
    let r = s.iter().map(|&q| interp(q, &[0.0, 5.0, 11.0, 18.0, 24.0, s[s.len() - 1]], &[9.4, 7.6, 5.9, 5.3, 5.6, 5.4])).collect();
    (p, s, r)
}

/// Thread of taffy that sags between two points, thinnest in the middle.
fn thread(cfg: &Cfg, a: V3, b: V3, sag: f64, ends: f64, mid: f64) -> Op {
    let p: Vec<V3> = linspace(0.0, 1.0, 13).map(|t| a.lerp(b, t) - UP * (4.0 * sag * t * (1.0 - t))).collect();
    let r: Vec<f64> = linspace(-1.0, 1.0, 13).map(|t: f64| candy::stout(cfg, mid + (ends - mid) * t.abs().powi(3))).collect();
    add(Tube::new(&p, &r, true), 0.4)
}

/// Folds at the foot, maw, ropes, ribbons and threads.
fn taffy(cfg: &Cfg, end: V3) -> Vec<Op> {
    let mut more = Vec::new();
    // folds slumping round the foot, each of them a pulled rope; they close at the back
    for (z, r0, rr, a0) in [(1.6, 12.6, 2.3, 0f64), (3.9, 10.2, 2.1, 1.7), (6.2, 8.0, 1.8, 3.0)] {
        let q: Vec<V3> = linspace(0.5 * PI, 2.5 * PI, 25)
            .map(|a| {
                zz(
                    0.4 + (r0 + 1.5 * (3.0 * a + a0).sin()) * a.cos(),
                    3.4 + (0.93 * r0 + 1.3 * (2.0 * a + a0).cos()) * a.sin(),
                    z + 0.7 * (2.0 * a + a0).sin(),
                )
            })
            .collect();
        let r: Vec<f64> = linspace(0.5 * PI, 2.5 * PI, 25).map(|t| rr * (0.96 + 0.2 * (5.0 * t + a0).sin())).collect();
        more.push(add(TwistTube::tapered(&q, &r, 5, 0.4, 26.0), 0.45));
    }
    // the maw: the end of the trunk folded open, strings of taffy across it
    let md = v(0.05, -1.0, -0.28).unit();
    let bb = basis(md, UP);
    let at = |x: f64, z: f64, out: f64| end + md * out + bb.0[0] * x + bb.0[1] * z;
    more.push(add(Ellipsoid(at(0.0, 0.0, 0.6), v(6.6, 6.2, 3.8), bb), 1.5));
    more.push(sub(Ellipsoid(at(0.0, 0.0, 4.0), v(4.6, 4.1, 5.8), bb), 0.8));
    // the gullet drawn into pleats that run to the bottom of it
    for i in 0..11 {
        let a = 2.0 * PI * f64::from(i) / 11.0 + 0.2;
        let line = [(4.1, 1.9), (3.7, 0.2), (2.5, -1.2), (0.9, -1.9)].map(|(q, out)| at(q * a.cos(), 0.9 * q * a.sin(), out));
        more.push(add(Tube::new(&spline(&line, 4), &linspace(0.62, 0.42, 13).collect::<Vec<_>>(), true), 0.35));
    }
    let lip: Vec<V3> = linspace(0.0, 2.0 * PI, 21).map(|a| at(5.5 * a.cos(), 5.0 * a.sin(), 2.4 + 0.6 * (3.0 * a).sin())).collect();
    let lip_r: Vec<f64> = linspace(0.0, 2.0 * PI, 21).map(|a| 1.25 + 0.3 * (4.0 * a).sin()).collect();
    more.push(add(TwistTube::tapered(&lip, &lip_r, 4, 0.28, 13.0), 0.4));
    for (x, sag) in [(-3.6f64, 0.4), (-1.9, -0.7), (-0.2, 0.5), (1.6, -0.5), (3.4, 0.6)] {
        let h = 5.0 * (1.0 - (x / 5.5).powi(2)).max(0.1).sqrt();
        let (a, b) = (at(x, h, 2.6), at(x + sag, -h, 2.4));
        let mid = (a + b) / 2.0 + md * 0.5;
        let r: Vec<f64> = linspace(0.0, 1.0, 13).map(|q| interp(q, &[0.0, 0.3, 0.5, 0.7, 1.0], &[1.05, 0.56, 0.46, 0.58, 1.15])).collect();
        more.push(add(Tube::new(&spline(&[a, mid, b], 6), &r, true), 0.4));
    }
    // strings that run into one another half way
    for (a, b) in [((-3.4, 1.4), (-1.9, -1.0)), ((-0.1, 1.2), (1.6, -0.6)), ((1.7, 1.6), (3.5, 0.2)), ((-1.8, 2.6), (-0.3, 1.5))] {
        more.push(add(Tube::new(&[at(a.0, a.1, 2.9), at(b.0, b.1, 2.9)], &[candy::stout(cfg, 0.36); 2], true), 0.3));
    }
    // drips from the lower lip: a neck, then the drop
    for (x, l) in [(-4.2f64, 3.4), (-1.0, 6.4), (2.6, 4.4), (4.8, 2.4)] {
        let a = at(x, -5.2 * (1.0 - (x / 6.2).powi(2)).sqrt(), 2.4);
        more.push(add(Tube::new(&[a, a - UP * (0.35 * l), a - UP * (0.75 * l), a - UP * l], &[1.3, 0.68, 0.5, 0.62], true), 0.6));
        more.push(add(Ellipsoid(a - UP * (l + 0.15), v(0.82, 0.82, 1.05), M3::ID), 0.3));
    }
    // ropes: reaching to the figure's right and left, sticking to the ground
    let ropes: [(&[V3], &[f64]); 4] = [
        (&[zz(-4.4, 2.4, 13.4), zz(-11.0, -2.4, 17.6), zz(-15.6, -8.6, 13.4), zz(-16.2, -11.6, 6.6), zz(-15.4, -13.2, 1.0)], &[2.6, 1.7, 1.35, 1.3, 2.3]),
        (&[zz(4.4, 3.0, 12.2), zz(11.4, 0.0, 14.6), zz(16.4, -4.6, 11.6), zz(18.0, -7.0, 14.4), zz(17.2, -9.0, 17.2)], &[2.6, 1.8, 1.5, 1.35, 1.7]),
        (&[zz(5.6, 9.6, 9.0), zz(12.4, 12.4, 10.0), zz(16.4, 11.6, 5.0), zz(17.4, 11.0, 0.8)], &[2.4, 1.6, 1.3, 2.2]),
        (&[zz(-5.6, 8.4, 9.4), zz(-12.6, 11.0, 12.0), zz(-16.8, 10.4, 7.6), zz(-17.0, 10.0, 0.8)], &[2.4, 1.5, 1.2, 2.2]),
    ];
    for (i, (q, rr)) in ropes.into_iter().enumerate() {
        more.push(add(TwistTube::tapered(q, rr, 4, 0.34, 11.0), 0.9));
        // where it sticks, it has spread into toes
        let foot = q[q.len() - 1];
        for k in 0..5 {
            let a = 2.0 * PI * f64::from(k) / 5.0 + i as f64;
            let d = v(a.cos(), a.sin(), 0.0);
            if i != 1 {
                more.push(add(Cone(foot + UP * 0.2, foot + d * (2.7 + 0.5 * (2.0 * a).sin()) - UP * 0.5, 1.3, 0.6), 0.6));
            }
        }
    }
    // the free end splays into fingers with sticky pads
    for a in (0..5).map(|i| 2.0 * PI * f64::from(i) / 5.0) {
        let e = zz(17.2, -9.0, 17.2);
        let d = v(a.cos() * 0.8, -0.5, 0.45 + a.sin() * 0.8).unit();
        let tip = e + d * 4.0 - UP * 0.7;
        more.push(add(Tube::new(&[e, e + d * 2.4, tip], &[1.0, 0.62, 0.5], true), 0.4));
        more.push(add(Ellipsoid(tip, v(0.78, 0.78, 0.6), basis(d, UP)), 0.2));
    }
    // webs between the fingers' roots
    more.push(add(Ellipsoid(zz(17.2, -9.7, 17.9), v(1.9, 0.9, 1.9), M3::ID), 0.5));
    // ribbons that have come away from the trunk and sag before they join it again
    for (q, w) in [
        ([zz(-5.2, 6.2, 17.5), zz(-7.4, 6.6, 14.5), zz(-8.2, 6.4, 11.0), zz(-6.4, 6.0, 7.4)], 0.95),
        ([zz(3.2, 8.2, 19.0), zz(5.4, 9.6, 16.0), zz(5.8, 10.4, 12.4), zz(3.9, 10.2, 9.0)], 1.05),
        ([zz(-2.0, 8.6, 18.4), zz(-2.8, 11.2, 15.0), zz(-2.0, 12.2, 11.2), zz(-0.4, 11.4, 7.6)], 0.85),
        ([zz(4.6, 1.8, 19.4), zz(6.4, 0.4, 17.4), zz(6.9, 0.6, 14.6), zz(5.0, 2.0, 12.4)], 0.8),
    ] {
        more.push(add(TwistTube::tapered(&q, &[1.5 * w, w, 0.9 * w, 1.5 * w], 3, 0.24, 7.0), 0.6));
    }
    // threads from rope to rope and down to the skirt
    for (a, b, sag) in [
        (zz(-10.6, -2.0, 16.9), zz(-5.0, 1.0, 8.4), 1.2),
        (zz(-15.4, -8.4, 12.8), zz(-10.6, -4.4, 2.0), 0.8),
        (zz(12.0, 0.0, 13.6), zz(9.2, 2.0, 4.6), 0.7),
        (zz(12.0, 12.4, 9.0), zz(6.6, 12.6, 4.0), 0.9),
        (zz(-12.4, 11.0, 11.2), zz(-8.2, 10.2, 4.0), 1.0),
        (zz(-16.4, 10.3, 8.0), zz(-12.0, 8.0, 1.6), 0.6),
    ] {
        more.push(thread(cfg, a, b, sag, 1.0, 0.4));
    }
    more
}

/// The one before: a riveted helmet with taffy welling out of its face, and a hand groping out of the folds.
fn last_meal(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(zz(-5.0, -4.6, 6.0), rot(-28.0, 26.0, 20.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [3.1, 3.4, 3.6]), 0.35),
        // a dent, and the opening for the face
        sub(l.ell([2.0, -1.6, 3.2], [1.2, 1.0, 0.8]), 0.25),
        sub(l.ell([0.0, -3.4, -1.7], [2.1, 1.7, 1.5]), 0.12),
        add(Ring(l.p(0.0, 0.0, 0.3), l.r.0[2], 3.24, 0.36), 0.06),
        add(Ring(l.p(0.0, 0.0, -0.3), l.r.0[2], 3.24, 0.36), 0.06),
        add(l.sphere([0.0, 0.0, 3.75], 0.62), 0.12),
        add(l.cone([0.0, 0.0, 4.0], [0.0, 0.0, 5.0], 0.4, cfg.tip(0.2)), 0.15),
        // nose guard and cheek plates
        add(l.cone([0.0, -3.45, 0.3], [0.0, -3.7, -2.5], 0.44, 0.56), 0.08),
        // what has filled it wells out on both sides of the nose guard
        add(l.ell([-0.9, -2.7, -1.9], [1.1, 1.1, 0.9]), 0.3),
        add(l.ell([1.0, -2.6, -2.1], [0.95, 1.0, 1.0]), 0.3),
    ];
    for sx in [-1.0, 1.0] {
        o.push(add(l.ell_r([sx * 2.35, -2.0, -1.9], [0.45, 1.2, 1.7], rot(0.0, 0.0, sx * 40.0)), 0.12));
        // bands over the crown
        let side: Vec<V3> = linspace(0.0, 88.0, 7).map(|a: f64| l.p(sx * 3.2 * a.to_radians().cos(), 0.0, 3.68 * a.to_radians().sin())).collect();
        let front: Vec<V3> = linspace(0.0, 88.0, 7).map(|a: f64| l.p(0.0, sx * 3.5 * a.to_radians().cos(), 3.68 * a.to_radians().sin())).collect();
        o.push(add(even(&side, 0.4), 0.08));
        o.push(add(even(&front, 0.4), 0.08));
    }
    for i in 0..cfg.choose(14, 8) {
        let a = 2.0 * PI * (i as f64 + 0.5) / cfg.choose(14, 8) as f64;
        o.push(add(l.sphere([3.58 * a.cos(), 3.6 * a.sin(), 0.0], cfg.r_feature(0.24)), 0.03));
    }
    let (elbow, wrist, fwd) = (zz(-3.6, 1.2, 7.0), zz(-8.8, -2.6, 9.3), v(-0.4, -0.5, 0.8).unit());
    o.push(add(Tube::new(&[elbow, wrist], &[1.5, 0.78], true), 0.5));
    o.push(add(Cone(wrist, wrist + fwd * 0.8, 0.78, 0.66), 0.25));
    o.extend(person::open_hand(cfg, wrist + fwd * 1.7, fwd, v(0.5, -0.75, -0.2), 1.1, 0.5, 0.5, false));
    // it drags the taffy along
    o.push(add(Tube::new(&spline(&[zz(-5.6, -0.6, 7.0), zz(-7.0, -1.2, 7.3), wrist], 5), &linspace(1.7, 0.9, 11).collect::<Vec<_>>(), true), 0.5));
    o.push(thread(cfg, wrist + fwd * 1.2, zz(-6.9, -4.6, 6.6), 0.5, 0.7, 0.36));
    o
}

/// The confectioner's halfling apprentice, stretched between the strand at the ankle and the hook post.
fn apprentice(cfg: &Cfg) -> Vec<Op> {
    // t: from the ankle toward the post, s: across, h: up
    let ankle = zz(4.2, -5.2, 11.6);
    let d = v(0.79, -0.61, 0.0).unit();
    let m = basis(d, UP);
    let q = |t: f64, s: f64, h: f64| ankle + d * t + m.0[0] * s + UP * h;
    let grain = Noise3::new(1.3, SEED + 2);
    let cloth = move |p: V3| {
        let l = m.inv(p - ankle);
        0.1 * (2.7 * l[2] + 1.6 * (1.1 * l[0]).sin() + 1.2 * grain.at(p * 0.5)).sin()
    };
    let mut o = vec![
        // shirt and breeches, pulled lengthwise
        add(Displace(Ellipsoid(q(9.3, 0.0, -0.5), v(1.8, 1.4, 2.5), m), cloth.clone(), 0.14), 0.3),
        add(Displace(Ellipsoid(q(6.7, 0.0, -0.75), v(1.65, 1.35, 1.7), m), cloth.clone(), 0.14), 0.35),
        add(Ring(q(7.9, 0.0, -0.65), d + UP * 0.06, 1.42, cfg.r_feature(0.3)), 0.08), // apron string
        add(Cone(q(10.9, 0.0, -0.3), q(12.0, 0.0, 0.3), 0.8, 0.72), 0.25),
        add(Ring(q(11.35, 0.0, 0.0), d + UP * 0.4, 0.86, cfg.r_feature(0.32)), 0.1), // collar
    ];
    // its bow on the back
    for s in [-1.0, 1.0] {
        o.push(add(Tube::new(&[q(7.9, 0.1 * s, 0.75), q(8.5, 0.9 * s, 1.25), q(7.7, 1.2 * s, 1.15), q(7.9, 0.1 * s, 0.75)], &[cfg.r_feature(0.28); 4], true), 0.06));
        o.push(add(Tube::new(&[q(7.9, 0.1 * s, 0.75), q(7.2, 0.6 * s, 0.75), q(6.4, 0.9 * s, 0.6)], &[cfg.r_feature(0.27); 3], true), 0.08));
    }
    // the apron hangs straight down from chest and waist
    let hang = [q(9.0, 0.0, -1.5), q(8.9, 0.1, -2.9), q(8.7, 0.2, -4.2), q(8.3, 0.3, -5.3)];
    let wave = move |p: V3| 0.14 * (3.1 * (p - ankle).dot(m.0[0]) + 0.5 * p[2]).sin();
    o.push(add(Displace(Blade::new(&hang, &[1.5, 1.6, 1.75, 1.9], cfg.pick(0.75, 1.1), (d * 0.98 + UP * 0.12).unit()), wave, 0.16), 0.15));

    // the caught leg is dead straight, the other one kicks
    for (hip, knee, foot, free) in [(q(6.4, 0.85, -0.8), q(3.2, 0.6, -0.35), q(0.0, 0.0, 0.0), false), (q(6.4, -0.9, -0.8), q(3.6, -1.9, -2.6), q(1.4, -1.6, -0.6), true)] {
        o.push(add(Displace(Cone(hip, knee, 1.15, 0.92), cloth.clone(), 0.14), 0.3));
        o.push(add(Ring(knee + (foot - knee) * 0.12, foot - knee, 0.82, cfg.r_feature(0.32)), 0.08)); // breeches gathered below the knee
        o.push(add(Cone(knee, foot, 0.78, 0.55), 0.12));
        o.push(add(Ellipsoid(knee.lerp(foot, 0.35) - UP * 0.12, v(0.74, 0.74, 1.1), basis(foot - knee, UP)), 0.2));
        if free {
            // a bare foot, sole to the ooze
            let toe = v(-0.35, -0.2, 0.9).unit();
            let fm = basis(toe, foot - knee);
            o.push(add(Ellipsoid(foot + toe * 0.75, v(0.72, 0.5, 1.5), fm), 0.2));
            for k in 0..cfg.choose(5, 3) {
                let x = 0.27 * (k as f64 - (cfg.choose(5, 3) - 1) as f64 / 2.0) * cfg.pick(1.0, 1.6);
                o.push(add(Ellipsoid(foot + toe * (2.15 - 0.6 * x * x) + fm.0[0] * x, v(cfg.pick(0.19, 0.5), 0.3, 0.36), fm), 0.05));
            }
        }
    }
    // the arms, round the post and locked behind it
    let post = 15.0;
    for s in [-1.0, 1.0] {
        let (sh, el, wr) = (q(10.6, 1.75 * s, -0.2), q(13.1, 2.35 * s, -0.7), q(15.5, 1.2 * s, 0.2));
        o.push(add(Displace(Cone(sh, el, 1.0, 0.86), cloth.clone(), 0.14), 0.3));
        o.push(add(Ring(el + (wr - el) * 0.12, wr - el, 0.76, cfg.r_feature(0.34)), 0.08)); // sleeve rolled up
        o.push(add(Cone(el, wr, 0.68, 0.5), 0.12));
        let fwd = (m.0[0] * -s + d * 0.25 + UP * (0.25 * s)).unit();
        o.extend(person::open_hand(cfg, q(post + 1.0, 0.62 * s, 0.35 + 0.35 * s), fwd, -d, 0.72, 0.5, 0.25, s > 0.0));
        o.push(add(Cone(wr, q(post + 0.95, 0.75 * s, 0.3 + 0.3 * s), 0.5, 0.45), 0.15));
    }
    // the head, turned to the viewer
    let hm = facing(v(-0.1, -0.98, 0.1), UP + d * 0.35);
    let c = q(12.75, 0.0, 1.15);
    o.extend(person::head(cfg, c, hm, 0.8, 1.2));
    // curls, blown back toward the ooze
    let l = Local::new(c, hm, 0.8);
    for i in 0..cfg.choose(26, 14) {
        let k = i as f64 + 0.5;
        let up = 1.0 - 0.95 * k / cfg.choose(26, 14) as f64;
        let (sn, cs) = (2.4 * k).sin_cos();
        let e = (1.0 - up * up).sqrt();
        if e * cs < -0.62 && up < 0.7 {
            continue; // not over the face
        }
        let p = l.p(1.8 * e * sn, 0.35 + 2.15 * e * cs, 0.25 + 2.1 * up);
        o.push(add(Displace(Sphere(p, 0.62), move |p: V3| 0.1 * (7.0 * (p[0] + p[2]) + 5.0 * p[1]).sin(), 0.12), 0.08));
    }
    // the strand that has the ankle, pulled taut from the body, and its turns round the shin
    let pull = spline(&[zz(0.8, 1.6, 14.4), zz(2.6, -2.4, 12.8), q(0.0, 0.0, 0.0), q(2.0, 0.35, -0.2)], 6);
    let n = pull.len();
    o.push(add(TwistTube::tapered(&[pull[0], pull[n / 3], pull[2 * n / 3], pull[n - 1]], &[2.3, 1.15, 1.2, 0.85], 3, 0.24, 6.0), 0.4));
    o.push(add(Tube::new(&spline(&[pull[0], zz(2.6, -2.4, 12.8), q(0.0, 0.0, 0.0)], 6), &[1.0; 13], true), 0.4));
    for (t, r) in [(0.5, 1.12), (1.3, 1.02), (2.1, 0.92)] {
        o.push(add(Ring(q(t, 0.18 * t, -0.1 * t), d + UP * 0.3 + m.0[0] * 0.2, 0.55, r - 0.5), 0.15));
    }
    o.push(add(Tube::new(&[q(1.0, 0.2, -0.6), q(1.05, 0.2, -2.0), q(1.0, 0.2, -3.0)], &[0.7, 0.5, 0.62], true), 0.4));
    o.push(add(Tube::new(&[q(0.0, 0.0, 0.2), q(0.6, -0.9, 0.0), q(1.5, -1.5, -0.6)], &[0.7, 0.5, 0.6], true), 0.3)); // the other heel sticks too

    // the hook post: weathered wood on a foot, an iron hook, a skein of taffy over it
    let foot = v(q(post, 0.0, 0.0)[0], q(post, 0.0, 0.0)[1], base_dims(DIAM).1);
    let wood = Noise3::new(0.8, SEED + 5);
    let relief = move |p: V3| {
        let a = (p[1] - foot[1]).atan2(p[0] - foot[0]);
        0.09 * (9.0 * a + 2.0 * wood.at(v(p[0], p[1], 0.18 * p[2]))).sin().powi(3) + 0.05 * wood.at(v(p[0], p[1], 0.3 * p[2]))
    };
    let up = |z: f64| foot + UP * z;
    o.push(add(Displace(Cone(up(0.0), up(19.0), 0.95, 0.88), relief, 0.16), 0.2));
    o.push(add(candy::marshmallow(up(0.9), UP, 1.75, 0.8, 0.3), 0.15));
    o.push(add(candy::marshmallow(up(2.0), UP, 1.3, 0.5, 0.2), 0.1));
    o.push(add(candy::marshmallow(up(18.6), UP, 1.22, 0.42, 0.15), 0.08));
    let hook = [up(19.0), up(20.8), up(21.9) + v(-0.9, 0.0, 0.0), up(21.7) + v(-2.4, 0.0, 0.0), up(20.4) + v(-3.1, 0.0, 0.0), up(19.9) + v(-3.9, 0.0, 0.0)];
    o.push(add(Tube::new(&spline(&hook, 5), &linspace(0.75, cfg.pick(0.45, 0.55), 26).collect::<Vec<_>>(), true), 0.1));
    for (dy, w, long) in [(-0.35, 1.0, 2.4), (0.35, 1.15, 2.0)] {
        let ring: Vec<V3> = linspace(0.5 * PI, 2.5 * PI, 13).map(|t| up(21.2 - long) + v(-2.6 + w * t.cos(), dy + 0.25 * t.sin(), long * t.sin())).collect();
        let r: Vec<f64> = linspace(0.5 * PI, 2.5 * PI, 13).map(|t| 0.62 - 0.12 * t.sin()).collect();
        o.push(add(TwistTube::tapered(&ring, &r, 3, 0.16, 3.4), 0.25));
    }
    o
}

/// The whole figure as one list, for the test of its parts; `build` works the trunk over before it adds the rest.
#[cfg(test)]
fn parts(cfg: &Cfg) -> Vec<Op> {
    let (p, _, r) = trunk();
    let mut o: Vec<Op> = tube_chunks(&p, &r, 20, true).into_iter().map(|t| add(t, 0.1)).collect();
    o.extend(taffy(cfg, p[p.len() - 1]));
    o.extend(last_meal(cfg));
    o.extend(apprentice(cfg));
    o
}

/// Lost toque on its side: a band with a hem and a crown of puffs.
fn toque(c: V3, axis: V3) -> Vec<Op> {
    let m = basis(axis, UP);
    let q = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let mut o = vec![add(candy::marshmallow(c, axis, 1.6, 0.95, 0.2), 0.05), add(Ring(q(0.0, 0.0, -0.8), m.0[2], 1.55, 0.26), 0.05)];
    for i in 0..7 {
        let a = 2.0 * PI * f64::from(i) / 7.0;
        o.push(add(Ellipsoid(q(1.15 * a.cos(), 1.15 * a.sin(), 1.55), v(0.95, 0.95, 1.1), m), 0.12));
    }
    o.push(add(Ellipsoid(q(0.2, 0.1, 2.0), v(1.2, 1.2, 1.0), m), 0.15));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, hh, r_top) = base_dims(DIAM);
    let (p, s, r) = trunk();
    let ops: Vec<Op> = tube_chunks(&p, &r, 20, true).into_iter().map(|t| add(t, 0.1)).collect();
    let mut f: Field = candy::open_field(cfg, &ops, hh, 0.145, 16.0);
    candy::twist_pass(&mut f, &p, &s, &r, 9, 1.5, 46.0, 2.2, 1.35);
    f.apply_ops(&taffy(cfg, p[p.len() - 1]));
    // air that was folded in with the pulling: small bubbles, some of them burst, some still under the skin
    let (burst, blister) = (bubbles(2.6, 0.3, (0.3, 0.55), SEED), bubbles(3.7, 0.25, (0.5, 0.9), SEED + 9));
    f.ripple(0.7, move |p| 0.24 * burst(p) - 0.2 * blister(p));
    f.apply_ops(&last_meal(cfg));
    f.apply_ops(&apprentice(cfg));
    let n = Noise3::new(3.4, SEED);
    let fine = Noise3::new(1.5, SEED + 3);
    // the skirt has run outward in tongues
    let skirt = Displace(
        Ellipsoid(zz(0.0, 0.6, 0.4), v(17.6, 16.6, 2.3), M3::ID),
        move |p: V3| {
            let (a, q) = (p[1].atan2(p[0]), p[0].hypot(p[1]));
            1.35 * n.at(v(p[0], p[1], 0.0)) + 0.12 * (24.0 * a + 0.5 * q + 2.0 * fine.at(v(p[0], p[1], 0.0))).sin()
        },
        1.6,
    );
    let mut ground = vec![candy::frosting(hh, r_top, SEED, 0.7, 1.0), add(skirt, 0.4)];
    ground.extend(candy::wrapped(cfg, zz(-0.4, -14.6, 2.6), v(0.9, -0.3, 0.25), 1.9));
    ground.extend(candy::wrapped(cfg, zz(-12.6, -9.4, 1.6), v(0.3, 0.9, 0.35), 1.5));
    ground.extend(toque(zz(6.6, -18.6, 2.2), v(-0.75, -0.55, 0.35)));
    let clear = [(0.0, 0.6, 16.4), (6.6, -18.6, 3.6), (16.1, -14.4, 2.6)];
    ground.extend(candy::sprinkles(cfg, hh, r_top, 50, SEED, &clear, 0.7));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.125)?.into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn nothing_hangs_in_the_air() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
