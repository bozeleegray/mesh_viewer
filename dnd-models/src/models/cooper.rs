//! Cooper (#1711), Medium NPC, 25 mm base: a dwarf cooper about to drive a hoop down a half-raised barrel, hammer over
//! his shoulder, the driver set on the hoop. The cat that was asleep in the barrel has just found out.
//! He stands behind his right half of the base and is turned toward the barrel.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const BARREL: V3 = v(4.5, -3.3, H);
const TALL: f64 = 8.8;
/// The hoop that is being driven.
const HOOP_Z: f64 = 5.4;

/// Radius of the barrel: drawn together at the top, still splayed at the foot.
fn barrel_r(z: f64) -> f64 {
    3.15 + 1.35 * (1.0 - z / TALL).clamp(0.0, 1.0).powf(1.35)
}

fn barrel(cfg: &Cfg) -> Vec<Op> {
    let n = cfg.pick(13.0, 10.0);
    let mut rng = Rng::new(1711);
    let tops = rng.uniforms(-0.4, 0.3, 13);
    let gap = cfg.pick(0.16, 0.22);
    let f = move |p: V3| {
        let q = p - BARREL;
        let (rho, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]) + PI);
        let i = (a / TAU * n).floor();
        let da = a - (i + 0.5) * TAU / n;
        let r = barrel_r(q[2]);
        let side = rho * (PI / n - da.abs()).sin(); // distance from the joint
        let open = gap * (0.55 + 1.6 * (1.0 - q[2] / TALL).clamp(0.0, 1.0));
        let groove = (1.0 - side / open).clamp(0.0, 1.0) * (0.35 + 0.5 * (1.0 - q[2] / TALL).max(0.0));
        let wall = (rho * da.cos() - r + groove) * 0.8;
        let well = (rho - r + 0.95).max(TALL - 1.9 - q[2]); // hollow top
        wall.max(q[2] - TALL - tops[(i as usize).min(12)]).max(-well)
    };
    let e = 4.7;
    let mut o = vec![add(Func(f, BARREL - v(e, e, 0.6), BARREL + v(e, e, TALL + 0.6)), 0.0)];
    // flat iron hoops, each with its lap and rivets
    for (z, t) in [(TALL - 0.9, 0.55), (HOOP_Z, 0.55)] {
        let g = move |p: V3| {
            let q = p - BARREL;
            let r = q[0].hypot(q[1]) - barrel_r(z) + 0.05;
            (r.abs() - 0.42).max((q[2] - z).abs() - t) * 0.9
        };
        o.push(add(Func(g, BARREL + v(-e, -e, z - t), BARREL + v(e, e, z + t)), 0.03));
        for a in [-1.75, -1.5] {
            o.push(add(Sphere(BARREL + v(f64::cos(a), f64::sin(a), 0.0) * (barrel_r(z) + 0.36) + UP * z, cfg.pick(0.22, 0.32)), 0.03));
        }
    }
    o
}

/// The cat, up on its hind legs in the barrel with both paws on the rim, staring at the hammer.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let l = Local(BARREL + v(-0.1, -0.9, TALL + 2.1), rot(-16.0, 5.0, -14.0), 1.0);
    let c = BARREL + UP * (TALL - 1.8);
    let mut o = vec![
        add(union![0.6; Ellipsoid(c + v(0.0, 0.35, 0.2), v(1.8, 1.5, 1.6), M3::ID), Cone(c + UP * 0.4, l.p(0.0, 0.5, -0.5), 1.45, 1.0)], 0.1),
        add(l.ell([0.0, 0.0, 0.0], [1.5, 1.25, 1.2]), 0.3),
        add(l.ell([0.0, -1.05, -0.38], [0.72, 0.55, 0.45]), 0.15),
        add(l.sphere([0.0, -1.58, -0.12], cfg.pick(0.17, 0.26)), 0.05),
        sub(l.ell([0.0, -1.62, -0.62], [0.26, 0.4, 0.2]), 0.05), // mid-yowl
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.62, -0.92, 0.28], 0.4), 0.04));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 0.6, -1.33, 0.34], [0.1, 0.16, 0.24]), 0.02));
        }
        o.push(add(l.cone([s * 0.95, 0.15, 0.7], [s * 1.55, 0.35, 1.7], 0.6, cfg.pick(0.24, 0.5)), 0.12)); // ears
        o.push(sub(l.cone([s * 1.15, -0.38, 1.0], [s * 1.5, -0.1, 1.55], 0.24, 0.12), 0.05));
        let rim = BARREL + v(s * 1.35, -2.75, TALL + 0.35);
        o.push(add(curve(&[c + v(s * 1.2, -0.4, 0.9), rim + v(0.0, 0.9, 0.35), rim, rim + v(0.0, -0.55, -0.65)], &[0.6, 0.55, 0.55, 0.6]), 0.12));
        for x in [-0.26, 0.0, 0.26] {
            o.push(add(Sphere(rim + v(x * 1.2, -0.72, -1.0), 0.3), 0.06)); // toes
        }
        if !cfg.fdm {
            for z in [-0.1, 0.12] {
                o.push(sub(l.tube(&[[s * 0.8, -1.12, -0.35 + z], [s * 1.5, -0.7, -0.3 + z * 2.0]], &[0.07]), 0.03));
            }
        }
    }
    if !cfg.fdm {
        for x in [-0.4, 0.0, 0.4] {
            o.push(sub(l.tube(&[[x, -0.85, 0.95], [x * 1.2, -0.1, 1.25], [x * 1.3, 0.7, 1.0]], &[0.09]), 0.04)); // tabby stripes
        }
    }
    o
}

fn dwarf(cfg: &Cfg) -> Vec<Op> {
    let b = Local(at(-3.5, 2.7, 0.3), rot(0.0, 0.0, 36.0), 1.0);
    let mut o = Vec::new();
    // legs: braced wide
    for (s, ankle, toe) in [(1.0, [2.7, -1.7, 1.15], [0.35, -1.0, 0.0]), (-1.0, [-2.7, 1.3, 1.15], [-0.6, -1.0, 0.0])] {
        let (hip, a, f) = (b.p(s * 1.5, 0.2, 5.6), b.p(ankle[0], ankle[1], ankle[2]), b.dir(toe[0], toe[1], toe[2]));
        let (k, a) = two_bone(hip, a, 2.6, 2.6, f);
        o.push(add(union![0.4; Cone(hip, k, 1.75, 1.45), Cone(k, a + UP * 0.6, 1.4, 1.2)], 0.3));
        o.extend(shoe(a, f, 1.12));
        for z in [0.75, 1.15] {
            o.push(add(hoop(a + (k - a).unit() * z, k - a, 1.1, cfg.pick(0.3, 0.4)), 0.08)); // rolled boot top
        }
    }
    // shirt without sleeves
    let shirt = Gown {
        rows: vec![[4.3, 3.25, 2.85, 0.0, 0.1], [6.2, 3.15, 2.85, 0.0, -0.05], [8.2, 3.1, 2.7, 0.0, 0.0], [10.3, 3.35, 2.4, 0.0, 0.2], [11.9, 2.9, 1.9, 0.0, 0.35], [12.9, 1.5, 1.3, 0.0, 0.2]],
        folds: |a: f64, z: f64| ((7.0 - z) / 3.0).clamp(0.0, 1.0) * 0.2 * (9.0 * a + (2.0 * a).sin()).cos(),
        frame: b,
    };
    let apron = Gown {
        rows: vec![[1.9, 3.5, 3.3, 0.0, -0.1], [4.3, 3.6, 3.35, 0.0, 0.0], [6.2, 3.55, 3.3, 0.0, -0.05], [8.2, 3.5, 3.2, 0.0, 0.0], [10.3, 3.7, 2.95, 0.0, 0.2], [11.3, 3.5, 2.75, 0.0, 0.3]],
        folds: |a: f64, z: f64| ((5.5 - z) / 3.0).clamp(0.0, 1.0) * 0.18 * (6.0 * a + 0.6).cos(),
        frame: b,
    };
    // the apron covers the front: wide below the belt, a bib above it. Hollow below the shirt.
    let half = |z: f64| interp(z, &[(1.9, 3.0), (6.3, 2.75), (7.6, 2.0), (11.3, 1.6)]);
    let m = b;
    let front = Func(
        move |p: V3| {
            let q = m.r.inv(p - m.c);
            (q[0].abs() - half(q[2])).max(q[1] + 0.9).max(-(v(q[0], q[1] - 0.1, 0.0).zip(v(2.7, 2.45, 1.0), |a, r| a / r).len() - 1.0) * 2.0 - 0.6 * (q[2] - 4.0).max(0.0))
        },
        b.c - v(5.0, 5.0, 0.0),
        b.c + v(5.0, 5.0, 12.0),
    );
    let edge: Vec<(f64, f64)> = vec![(-58.0, 6.2), (-38.0, 7.7), (-33.0, 9.5), (-30.0, 11.0), (0.0, 11.1), (30.0, 11.0), (33.0, 9.5), (38.0, 7.7), (58.0, 6.2)];
    let edge = apron.line(&edge, 0.1);
    let belt = apron.band(-180.0, 180.0, 6.3, 0.05, cfg.pick(0.4, 0.55));
    let straps: Vec<[f64; 3]> = vec![[1.5, -2.1, 11.1], [2.1, -0.9, 12.3], [1.8, 1.0, 12.4], [1.0, 2.55, 10.8], [-0.3, 2.85, 8.8], [-1.4, 2.75, 6.6]];
    let pocket = apron.line(&[(-22.0, 5.4), (-21.0, 3.9), (21.0, 3.9), (22.0, 5.4)], 0.0);
    let pocket_top = apron.line(&[(-23.0, 5.4), (0.0, 5.25), (23.0, 5.4)], 0.1);
    let pencil = apron.on(-9.0, 5.3, 0.25).0;
    let hem_line = shirt.band(-180.0, 180.0, 4.5, 0.0, cfg.pick(0.28, 0.4));
    o.push(add(shirt, 0.15));
    o.push(add(hem_line, 0.1));
    o.push(add(Clip(apron, front, 0.12), 0.05));
    if !cfg.fdm {
        o.push(add(curve(&edge, &[0.3]), 0.06));
        o.push(sub(Tube::new(&pocket, &[0.1; 4], true), 0.04));
    }
    o.push(add(curve(&pocket_top, &[cfg.pick(0.24, 0.4)]), 0.08));
    o.push(add(belt, 0.1));
    o.push(add(Cone(pencil - UP * 0.6, pencil + UP * 1.0 + b.dir(-0.4, -0.2, 0.0) * 0.4, cfg.r_feature(0.33), cfg.r_feature(0.33)), 0.06)); // chalk
    for s in [-1.0, 1.0] {
        o.push(add(b.tube(&straps.iter().map(|q| [s * q[0], q[1], q[2]]).collect::<Vec<_>>(), &[cfg.pick(0.42, 0.5)]), 0.12));
        // bow at the back
        o.push(add(b.tube(&[[0.0, 3.2, 6.3], [s * 0.9, 3.7, 7.0], [s * 1.6, 3.5, 6.4], [s * 0.8, 3.4, 6.1], [0.0, 3.2, 6.3]], &[cfg.pick(0.32, 0.5)]), 0.06));
        o.push(add(b.tube(&[[0.0, 3.2, 6.3], [s * 0.6, 3.5, 5.2], [s * 0.9, 3.45, 4.2]], &[cfg.pick(0.34, 0.5)]), 0.06));
    }
    // the croze in the belt, at his right hip: a half-round board with its cutter post
    let c = b.p(-3.7, 0.3, 5.2);
    let m = b.r * rot(0.0, -8.0, -88.0);
    o.push(add(Clip(Disc(c - m.0[1] * 0.5, c + m.0[1] * 0.5, 1.75, 0.1), Cuboid(c - UP * 0.9, v(2.2, 2.2, 1.1), 0.05, m), 0.05), 0.05));
    o.push(add(Cone(c + UP * 0.2 - m.0[1] * 0.15, c + UP * 1.9 - m.0[1] * 0.15, 0.45, 0.5), 0.08));

    // driver: an iron-shod wedge standing on the hoop, on his side of the barrel
    let side = (b.c - BARREL).zip(v(1.0, 1.0, 0.0), |a, k| a * k);
    let side = (side.unit() + v(-0.35, -0.35, 0.0)).unit();
    let foot = BARREL + side * (barrel_r(HOOP_Z) + 0.35) + UP * (HOOP_Z + 0.45);
    let up = (UP + side * 0.1).unit();
    let dm = basis(up, side);
    o.push(add(Cuboid(foot + up * 0.85, v(0.95, 0.5, 0.95), 0.12, dm), 0.04));
    o.push(add(Cone(foot + up * 1.2, foot + up * 4.6, 0.55, 0.55), 0.1));
    o.push(add(Disc(foot + up * 4.5, foot + up * 5.3, 0.85, 0.15), 0.06));
    let left = foot + up * 3.0;

    // hammer over the right shoulder
    let right = b.p(-5.0, -0.4, 15.0);
    let ax = b.dir(0.32, 0.42, 0.85);
    let head = right + ax * 3.7;
    let across = b.dir(0.25, -0.88, 0.35);
    let hm = basis(across, ax);
    o.push(add(Cone(right - ax * 1.7, head + ax * 0.9, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.04));
    o.push(add(Sphere(right - ax * 1.7, 0.6), 0.08));
    o.push(add(Cuboid(head, v(1.0, 1.0, 1.35), 0.15, hm), 0.05));
    o.push(add(Disc(head + across * 1.0, head + across * 2.3, 1.2, 0.2), 0.06));
    o.push(add(Cuboid(head - across * 1.8, v(0.95, 0.42, 0.7), 0.15, hm), 0.15));

    // bare arms
    for (s, hand, out, axis, thumb, pole) in [
        (1.0, left, (b.dir(0.75, 0.55, 0.0) - side * 0.2).unit(), up, 1.0, b.dir(0.9, 0.5, -0.5)),
        (-1.0, right, b.dir(-0.75, 0.35, 0.1), ax, 1.0, b.dir(-1.0, 0.1, -0.25)),
    ] {
        let out = (out - axis * out.dot(axis)).unit();
        let sh = b.p(s * 3.35, 0.35, if s > 0.0 { 11.0 } else { 11.5 });
        let (e, w) = two_bone(sh, hand + out * 1.5, 3.4, 3.2, pole);
        let (d1, d2) = ((e - sh).unit(), (w - e).unit());
        let bend = (d2 - d1 * d1.dot(d2)).unit();
        o.push(add(union![0.5; Sphere(sh, 1.65), Cone(sh, e, 1.3, 1.05), Ellipsoid(mix(sh, e, 0.55) + bend * 0.4, v(1.1, 1.1, 1.5), basis(d1, bend)),
            Ellipsoid(mix(e, w, 0.32), v(1.25, 1.2, 1.55), basis(d2, bend)), Cone(e, w, 1.05, 0.75)], 0.25));
        o.push(add(hoop(mix(e, w, 0.8), d2, 0.72, cfg.pick(0.36, 0.45)), 0.05)); // leather wrist strap
        o.push(add(Cone(w - d2 * 0.3, hand + out * 0.9, 0.78, 0.7), 0.15));
        o.extend(grip(cfg, hand, axis, out, if s > 0.0 { 0.55 } else { cfg.r_haft(0.45) }, 1.2, thumb));
        // the arm hole
        o.push(add(hoop(b.p(s * 2.75, 0.35, if s > 0.0 { 11.0 } else { 11.3 }), b.dir(s, 0.0, 0.25), 1.62, cfg.pick(0.26, 0.4)), 0.1));
    }

    // head: teeth clenched, one eye on the driver
    let l = Local(b.p(0.1, -1.0, 14.9), b.r * rot(12.0, 3.0, 4.0), 1.1);
    o.push(add(Cone(b.p(0.0, 0.3, 12.0), l.p(0.0, 0.3, -0.8), 1.6, 1.5), 0.4));
    o.extend(face(cfg, &l, Mouth::Grit, (0.05, -0.1), (0.75, 0.52), 0.0));
    for s in [-1.0, 1.0] {
        o.extend(lock(cfg, &l, &[[s * 0.2, -2.12, 0.5], [s * 0.75, -2.25, 0.62], [s * 1.35, -1.85, 0.72], [s * 1.8, -1.6, 0.95]], [0.0, 0.0, 1.0], 0.16, 2, (0.27, 0.2), 0.08)); // brows
        // mustache
        o.extend(lock(cfg, &l, &[[s * 0.15, -2.3, -0.92], [s * 0.8, -2.3, -1.05], [s * 1.35, -2.1, -1.6], [s * 1.65, -2.15, -2.2]], [0.0, -0.3, 1.0], 0.2, 3, (0.32, 0.22), 0.08));
        // sideburns down into the beard
        o.extend(lock(cfg, &l, &[[s * 1.75, -0.6, 0.6], [s * 1.8, -0.9, -0.8], [s * 1.5, -1.35, -1.9], [s * 1.2, -1.9, -2.9]], [0.0, 1.0, 0.0], 0.6, 4, (0.34, 0.28), 0.06));
        // the two forks, each bound with a ring
        o.extend(lock(cfg, &l, &[[s * 0.55, -1.7, -1.75], [s * 0.95, -2.2, -2.7], [s * 1.15, -2.55, -3.7], [s * 1.35, -2.75, -4.6]], [1.0, 0.0, 0.0], 0.85, 5, (0.33, 0.3), 0.06));
        o.push(add(l.cone([s * 0.5, -1.4, -1.9], [s * 1.1, -2.2, -3.7], 0.6, 0.35), 0.1));
        o.push(add(hoop(l.p(s * 1.35, -2.75, -4.6), l.dir(0.2 * s, -0.25, -1.0), 0.42, cfg.pick(0.32, 0.36)), 0.05));
        o.push(add(l.cone([s * 1.38, -2.8, -4.7], [s * 1.5, -2.85, -5.7], 0.42, cfg.pick(0.24, 0.48)), 0.06));
    }
    // hair swept back under a headband into a short tail
    for (i, a) in linspace(-78.0, 78.0, if cfg.fdm { 7 } else { 13 }).enumerate() {
        let a: f64 = a;
        let (s, c) = a.to_radians().sin_cos();
        let q = |y: f64, z: f64, w: f64| [1.98 * s * w, y, 0.3 + (z - 0.3) * (0.35 + 0.65 * c)];
        let r = cfg.pick(0.32, 0.62) + 0.05 * (i % 3) as f64;
        o.push(add(l.tube(&[q(-1.6, 1.85, 0.85), q(-0.6, 2.5, 1.0), q(0.9, 2.25, 0.98), q(1.95, 1.1, 0.7), [0.35 * s, 2.35, 0.2]], &[r * 0.8, r, r, r]), 0.05));
    }
    // the nape, combed up into the tail
    for x in linspace(-1.3, 1.3, if cfg.fdm { 4 } else { 7 }) {
        o.push(add(l.tube(&[[x * 1.15, 1.35 - 0.2 * x.abs(), -1.3], [x, 1.95 - 0.25 * x.abs(), -0.5], [x * 0.3, 2.4, 0.1]], &[cfg.pick(0.34, 0.55)]), 0.06));
    }
    o.push(add(l.ell([0.0, 0.7, 0.4], [1.95, 1.65, 1.95]), 0.2));
    o.extend(lock(cfg, &l, &[[0.0, 2.2, 0.2], [0.0, 2.9, -0.5], [0.1, 2.9, -1.7], [0.3, 2.6, -2.6]], [1.0, 0.0, 0.0], 0.55, 4, (0.36, 0.25), 0.07));
    o.push(add(hoop(l.p(0.0, 2.55, 0.0), l.dir(0.0, 0.7, -0.7), 0.5, cfg.pick(0.28, 0.35)), 0.05));
    let band: Vec<[f64; 3]> = linspace(-180.0, 180.0, 25).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.12 * s, 0.12 - 2.04 * c, 1.12 + 0.25 * c] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.32, 0.42)]), 0.08));
    o
}

/// Stave lying at c, turned by `yaw`, bowed.
fn stave(cfg: &Cfg, c: V3, yaw: f64, len: f64) -> Op {
    let m = rot(0.0, 0.0, yaw);
    let t = cfg.pick(0.36, 0.52);
    let f = move |p: V3| {
        let q = m.inv(p - c);
        let bow = 0.6 * (1.0 - (2.0 * q[1] / len).powi(2));
        let w = 0.78 - 0.6 * (q[1] / len).powi(2); // narrower at the ends
        (q[0].abs() - w).max(((q[2] - bow).abs() - t) * 0.9).max(q[1].abs() - len / 2.0)
    };
    let e = v(len / 2.0 + 0.8, len / 2.0 + 0.8, 1.3);
    add(Func(f, c - e, c + e), 0.02)
}

fn yard(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // fire basket for bending the staves, front right
    let c = at(-6.0, -6.0, 0.0);
    let n = if cfg.fdm { 6 } else { 9 };
    for a in round(n, 0.2) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(curve(&[c + d * 1.25 + UP * 0.9, c + d * 1.75 + UP * 1.8, c + d * 2.1 + UP * 3.3], &[cfg.r_feature(0.33)]), 0.05));
    }
    for a in round(3, 0.5) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(Cone(c + d * 1.1 + UP * 1.0, c + d * 1.9, 0.42, 0.45), 0.05));
    }
    for (z, r) in [(0.95, 1.25), (2.05, 1.85), (3.3, 2.1)] {
        o.push(add(hoop(c + UP * z, UP, r, cfg.r_feature(0.33)), 0.05));
    }
    o.push(add(Disc(c + UP * 0.7, c + UP * 1.1, 1.3, 0.1), 0.05));
    o.push(add(Ellipsoid(c + UP * 1.9, v(1.65, 1.65, 1.25), M3::ID), 0.1));
    let mut rng = Rng::new(5);
    for i in 0..9 {
        let (a, r) = (i as f64 * 2.4, 0.45 * (i as f64).sqrt());
        o.push(add(Cuboid(c + v(r * a.cos(), r * a.sin(), 2.85 - 0.12 * r), v(0.5, 0.42, 0.45), 0.1, rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), 0.0)), 0.04)); // coals
    }
    for (x, y, h, lx, ly) in [(0.0, 0.1, 4.4, 0.5, 0.3), (-0.9, 0.3, 3.0, -0.5, 0.2), (0.8, -0.5, 2.9, 0.4, -0.5), (0.2, 1.0, 3.2, -0.3, 0.6), (-0.5, -0.8, 2.6, -0.2, -0.5)] {
        o.push(tongue(cfg, c + v(x, y, 2.5), v(lx, ly, 0.0), h, cfg.pick(0.62, 0.72)));
    }
    // staves waiting, and two spare hoops leaning on them
    for (x, y, z, yaw) in [(5.2, 6.4, 0.45, 62.0), (4.2, 5.0, 0.5, 58.0), (4.9, 5.8, 1.3, 66.0), (4.3, 6.2, 2.15, 50.0)] {
        o.push(stave(cfg, at(x, y, z), yaw, 7.6));
    }
    let t = cfg.pick(0.45, 0.5);
    o.push(add(hoop(at(8.0, 2.6, 1.7), v(0.75, -0.35, 0.85), 2.2, t), 0.06));
    o.push(add(hoop(at(-8.0, 0.2, 0.5), v(0.1, 0.1, 1.0), 1.9, t), 0.06));
    // curls of shaved wood
    for (x, y, a, s) in [(-1.3, -7.2, 0.3, 1.0), (0.4, -9.2, 2.0, 0.85), (-9.1, -2.8, 1.2, 0.8), (-2.6, -9.6, 4.0, 0.8), (-1.6, 9.0, 0.9, 1.0), (1.6, 8.6, 2.6, 0.8)] {
        let ax = v(f64::cos(a), f64::sin(a), 0.0);
        let sd = UP.cross(ax);
        let q: Vec<V3> = linspace(0.0, 1.0, 26).map(|t: f64| { let (g, r) = (t * 9.5, (1.0 - 0.55 * t) * 0.85 * s); at(x, y, 0.95 * s) + ax * (t * 1.5 - 0.6) + (sd * g.cos() - UP * g.sin()) * r }).collect();
        o.push(add(Tube::new(&q, &[cfg.pick(0.32, 0.5); 26], true), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Cobblestone, 1711);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(yard(cfg));
    ops.extend(barrel(cfg));
    ops.extend(cat(cfg));
    ops.extend(dwarf(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
