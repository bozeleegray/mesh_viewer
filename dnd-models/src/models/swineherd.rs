//! Swineherd (#1717), Medium NPC, 25 mm base: a barefoot boy running through the mud with a runaway piglet clamped
//! under one arm. The piglet squeals and paddles, the straw hat is coming off, the slop bucket is already over, and a
//! bigger pig sits and watches. Boy and piglet live in the frame of `run()`, turned so that the piglet faces the viewer.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere, Tube};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Mean height of the mud above the base top.
const MUD: f64 = 0.75;

fn run() -> Local {
    Local(at(0.5, 0.7, MUD), rot(0.0, 0.0, -24.0), 1.0)
}

/// Trunk, leaning into the run. The hips are at z = 7.6.
fn trunk() -> Local {
    let b = run();
    let m = b.r * rot(15.0, 5.0, 8.0);
    Local(b.p(0.0, 0.3, 7.8) - m * v(0.0, 0.0, 7.6), m, 1.0)
}

fn piglet() -> Local {
    let b = run();
    Local(b.p(3.75, -1.7, 10.3), b.r * rot(-14.0, 6.0, 16.0), 1.0)
}

/// Pig's head, facing -y, origin in the middle of the skull. `open`: squealing.
fn pig_head(cfg: &Cfg, l: &Local, open: bool) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.35, 1.5, 1.3]), 0.3),
        add(l.ell([0.0, -0.2, -0.55], [1.25, 1.15, 0.95]), 0.3),
        add(l.cone([0.0, -0.9, 0.0], [0.0, -2.1, -0.05], 0.88, 0.62), 0.25),
        add(Disc(l.p(0.0, -2.0, -0.02), l.p(0.0, -2.55, 0.02), 0.74 * l.s, 0.14), 0.06),
    ];
    if open {
        o.push(add(l.cone([0.0, -0.6, -0.95], [0.0, -1.75, -1.5], 0.62, cfg.pick(0.42, 0.55)), 0.12));
        o.push(sub(l.ell_r([0.0, -1.75, -0.92], [0.46, 0.85, 0.27], rot(14.0, 0.0, 0.0)), 0.06));
        if !cfg.fdm {
            o.push(add(l.ell_r([0.0, -1.35, -1.12], [0.28, 0.55, 0.14], rot(20.0, 0.0, 0.0)), 0.04)); // tongue
        }
    } else {
        o.push(add(l.cone([0.0, -0.7, -0.7], [0.0, -1.75, -0.72], 0.7, 0.42), 0.12));
        for s in [-1.0, 1.0] {
            o.push(sub(l.tube(&[[s * 0.2, -2.15, -0.68], [s * 0.62, -1.65, -0.62], [s * 0.95, -1.05, -0.45], [s * 1.12, -0.85, -0.2]], &[0.11]), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.29, -2.62, 0.05], [0.16, 0.25, 0.23]), 0.04));
        o.push(sub(l.sphere([s * 0.72, -1.32, 0.5], 0.27), 0.12));
        o.push(add(l.sphere([s * 0.7, -1.08, 0.48], cfg.pick(0.29, 0.36)), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.74, -1.38, 0.5], 0.12), 0.02));
        }
        o.push(add(l.tube(&[[s * 0.38, -1.28, 0.72], [s * 0.75, -1.2, 0.88], [s * 1.08, -0.9, 0.68]], &[cfg.pick(0.14, 0.25)]), 0.06));
        // ear: a leaf that stands up and folds forward at the tip
        let m = rot(28.0, s * 34.0, s * -18.0);
        o.push(add(l.ell_r([s * 1.12, -0.05, 1.3], [0.66, cfg.pick(0.4, 0.58), 0.98], m), 0.1));
        o.push(add(l.cone([s * 1.5, -0.4, 1.95], [s * 1.62, -1.1, 1.75], cfg.pick(0.4, 0.57), cfg.pick(0.36, 0.57)), 0.2));
        if !cfg.fdm {
            o.push(sub(l.ell_r([s * 1.12, -0.5, 1.28], [0.4, 0.2, 0.68], m), 0.08));
        }
    }
    o
}

/// Trotter: lower leg from a to b with a cloven hoof at its end, the cleft facing `front`.
fn trotter(cfg: &Cfg, a: V3, b: V3, r: f64, front: V3) -> Vec<Op> {
    let d = (b - a).unit();
    let f = (front - d * front.dot(d)).unit();
    let mut o = vec![
        add(Cone(a, b, r * 1.3, cfg.r_haft(r)), 0.2),
        add(Disc(b - d * 0.1, b + d * 0.62, r * 1.2 + 0.05, 0.12), 0.05),
    ];
    if !cfg.fdm {
        let c = b + d * 0.75 + f * r;
        o.push(sub(Cone(c, c - d * 0.75, 0.2, 0.1), 0.04));
    }
    o
}

fn curl(cfg: &Cfg, l: &Local, root: [f64; 3], r: f64) -> Op {
    let p: Vec<[f64; 3]> = linspace(0.0, 1.0, 15).map(|t| {
        let a = 1.35 * TAU * t;
        let k = 0.62 * (t * 4.0).min(1.0);
        [root[0] + k * a.sin(), root[1] + 1.25 * t, root[2] + 0.4 * t + k * (1.0 - a.cos())]
    }).collect();
    add(l.tube(&p, &[cfg.pick(r, 0.5), cfg.pick(0.3, 0.5)]), 0.08)
}

/// The runaway: head up, squealing, all four legs going.
fn runaway(cfg: &Cfg) -> Vec<Op> {
    let l = piglet();
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.75, 3.0, 1.7]), 0.12),
        add(l.ell([0.0, 1.5, 0.1], [1.65, 1.6, 1.65]), 0.3),
        add(l.cone([0.0, -1.6, 0.35], [0.0, -2.9, 1.0], 1.45, 1.1), 0.4),
    ];
    for (s, k, h) in [(-1.0, [-1.1, -3.1, -1.5], [-1.15, -4.2, -1.1]), (1.0, [1.25, -2.6, -1.9], [1.5, -3.5, -2.7])] {
        let k = l.p(k[0], k[1], k[2]);
        o.push(add(Cone(l.p(s * 0.95, -1.7, -0.7), k, 0.85, 0.6), 0.3));
        o.extend(trotter(cfg, k, l.p(h[0], h[1], h[2]), 0.46, l.dir(0.0, -1.0, 0.4)));
    }
    for (s, k, h) in [(-1.0, [-1.0, 3.0, -1.5], [-1.0, 3.7, -2.5]), (1.0, [1.3, 3.1, -0.8], [1.55, 4.4, -1.3])] {
        let k = l.p(k[0], k[1], k[2]);
        o.push(add(Cone(l.p(s * 0.95, 1.7, -0.4), k, 1.05, 0.6), 0.3));
        o.extend(trotter(cfg, k, l.p(h[0], h[1], h[2]), 0.46, l.dir(0.0, -0.4, -1.0)));
    }
    o.push(curl(cfg, &l, [0.0, 2.8, 0.7], 0.36));
    o.extend(pig_head(cfg, &Local(l.p(0.1, -3.5, 1.35), l.r * rot(-14.0, 0.0, 16.0), 0.94), true));
    o
}

/// The bigger pig, sitting like a dog, muzzle up at the noise.
fn onlooker(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.3, 3.9, MUD - 0.15), rot(0.0, 0.0, 28.0), 1.0);
    let mut o = vec![
        add(union![1.0; l.ell_r([0.0, 1.0, 2.2], [2.25, 2.3, 2.2], M3::ID), l.cone([0.0, 0.5, 2.8], [0.0, -0.9, 4.7], 1.95, 1.55)], 0.1),
        add(l.cone([0.0, -0.7, 4.7], [0.0, -1.1, 6.1], 1.5, 1.25), 0.5),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.0, -1.1, 3.9], [s * 1.12, -1.75, 2.0], 1.0, 0.68), 0.3));
        o.extend(trotter(cfg, l.p(s * 1.12, -1.75, 2.0), l.p(s * 1.15, -1.95, 0.55), 0.55, l.dir(0.0, -1.0, 0.0)));
        o.push(add(l.ell_r([s * 1.75, 0.75, 1.5], [0.95, 1.6, 1.45], rot(0.0, 0.0, s * -12.0)), 0.15));
        o.extend(trotter(cfg, l.p(s * 2.1, -0.1, 0.55), l.p(s * 2.2, -1.2, 0.5), 0.5, l.dir(0.0, 0.0, 1.0)));
    }
    o.push(curl(cfg, &l, [0.0, 2.9, 1.7], 0.38));
    o.extend(pig_head(cfg, &Local(l.p(0.0, -1.35, 6.6), l.r * rot(-14.0, 6.0, 8.0), 1.12), false));
    o
}

/// Bare foot of side s: ankle, direction of the toes, direction up the shin side of the instep.
fn bare_foot(cfg: &Cfg, a: V3, fwd: V3, up: V3, s: f64) -> Vec<Op> {
    let y = -fwd.unit();
    let z = (up - y * up.dot(y)).unit();
    let l = Local(a, M3([y.cross(z), y, z]), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.35, -0.5], [0.72, 0.8, 0.6]), 0.2),
        add(l.cone([0.0, -0.1, -0.1], [0.0, -1.5, -0.62], 0.66, 0.48), 0.2),
        add(l.ell([s * 0.04, -1.55, -0.72], [0.92, 0.75, 0.4]), 0.2),
    ];
    if cfg.fdm {
        o.push(add(l.ell([0.0, -2.1, -0.75], [0.9, 0.55, 0.4]), 0.1));
    } else {
        for i in 0..5 {
            let i = i as f64;
            let r = if i == 0.0 { 0.38 } else { 0.31 - 0.015 * i };
            o.push(add(l.ell([s * (-0.62 + 0.36 * i + if i > 0.0 { 0.06 } else { 0.0 }), -2.35 + 0.05 * i * i, -0.76], [r, r * 1.45, r]), 0.03));
        }
    }
    o
}

fn legs(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (run(), trunk());
    let mut o = vec![add(t.ell([0.0, 0.25, 7.9], [2.05, 1.75, 1.6]), 0.2)];
    // the right leg lands, the left pushes off from the toes
    let legs = [
        (-1.0, [-1.25, -3.3, 1.02], b.dir(-0.12, -1.0, 0.0), UP),
        (1.0, [1.3, 4.7, 2.35], b.dir(0.1, -0.55, -0.8), b.dir(0.0, -0.8, 0.55)),
    ];
    for (s, a, toes, up) in legs {
        let hip = t.p(s * 1.0, 0.1, 7.7);
        let (k, a) = two_bone(hip, b.p(a[0], a[1], a[2]), 3.9, 4.0, b.dir(s * 0.22, -1.0, 0.2));
        let d = (a - k).unit();
        let hem = mix(k, a, 0.4);
        o.push(add(union![0.4; Cone(hip, k, 1.5, 1.18), Cone(k, hem, 1.16, 1.2)], 0.25));
        o.push(add(hoop(hem, d, 1.08, cfg.pick(0.32, 0.45)), 0.08));
        if !cfg.fdm {
            // frayed hem and the creases of the knee
            let m = basis(d, b.dir(0.0, -1.0, 0.0));
            for (i, q) in round(11, 0.4).enumerate() {
                let e = m.0[0] * q.cos() + m.0[1] * q.sin();
                let l = 0.5 + 0.2 * (i as f64 * 2.3).sin();
                o.push(add(Cone(hem + e * 1.08, hem + e * 1.0 + d * l, 0.31, 0.3), 0.05));
            }
            let back = (hip - k).unit() + (a - k).unit();
            for u in [-0.55, 0.1, 0.65] {
                let c = k + d * u;
                let side = b.dir(1.0, 0.0, 0.0);
                let n = back.unit();
                o.push(sub(curve(&[c + side * 1.25 - n * 0.1, c + n * 1.22, c - side * 1.25 - n * 0.1], &[0.05, 0.17, 0.05]), 0.12));
            }
        }
        // calf and foot
        o.push(add(union![0.3; Cone(k, a, 0.72, 0.56), Ellipsoid(mix(k, a, 0.42) - b.dir(0.0, -0.5, 0.0) * 0.18, v(0.85, 0.85, 1.35), basis(d, UP))], 0.1));
        o.extend(bare_foot(cfg, a, toes, up, s));
        // patch sewn on the thigh
        let n0 = if s < 0.0 { b.dir(-0.2, -0.6, 0.8) } else { b.dir(1.0, -0.5, 0.1) };
        let ax = (k - hip).unit();
        let n = (n0 - ax * n0.dot(ax)).unit();
        let c = mix(hip, k, 0.66) + n * 1.1;
        let m = M3([n.cross(ax), n, ax]) * rot(0.0, 14.0 * s, 0.0);
        let t = cfg.pick(0.36, 0.42);
        o.push(add(Cuboid(c, v(0.88, t, 0.88), 0.12, m), 0.02));
        if !cfg.fdm {
            for u in [-0.42, 0.42] {
                for (x, z) in [(u, 0.86), (u, -0.86), (0.86, u), (-0.86, u)] {
                    let q = c + m * v(x, 0.2, z);
                    let e = if x.abs() > 0.8 { m.0[0] } else { m.0[2] };
                    o.push(add(Cone(q - e * 0.17, q + e * 0.17, 0.17, 0.17), 0.06));
                }
            }
        }
    }
    o
}

fn shirt(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let g = Gown {
        rows: vec![[8.3, 1.95, 1.6, 0.0, 0.2], [9.1, 2.2, 1.85, 0.0, 0.15], [10.4, 2.25, 1.85, 0.0, 0.1], [12.2, 2.3, 1.75, 0.0, 0.05], [13.8, 2.35, 1.55, 0.0, 0.15], [14.8, 1.6, 1.25, 0.0, 0.2], [15.5, 1.05, 1.05, 0.0, 0.1]],
        folds: |a: f64, z: f64| {
            let k = ((13.0 - z) / 3.5).clamp(0.0, 1.0);
            0.1 * k * (8.0 * a + 1.2 * (3.0 * a).sin() + 0.3 * z).cos()
        },
        frame: t,
    };
    let band = g.band(-180.0, 180.0, 8.75, 0.02, cfg.pick(0.45, 0.55));
    let r = cfg.pick(0.34, 0.5);
    let braces: Vec<Tube> = [-1.0, 1.0].into_iter().flat_map(|s| [
        curve(&g.line(&[(s * 34.0, 8.8), (s * 36.0, 10.6), (s * 40.0, 12.4), (s * 52.0, 13.7), (s * 78.0, 14.45)], 0.12), &[r]),
        curve(&g.line(&[(s * 78.0, 14.45), (s * 130.0, 14.0), (s * 155.0, 12.6), (s * 180.0, 11.0), (s * 206.0, 8.8)], 0.12), &[r]),
    ]).collect();
    let knobs: Vec<V3> = [-34.0, 34.0].map(|a| g.on(a, 8.95, 0.42).0).into();
    let slit = g.line(&[(0.0, 15.6), (2.0, 14.6), (0.0, 13.2)], 0.1);
    let lace: Vec<Vec<V3>> = [13.9, 14.5].iter().map(|&z| g.line(&[(-16.0, z), (0.0, z + 0.12), (16.0, z)], 0.12)).collect();
    // the shirt tail that has come out at the back
    let tail = [g.on(158.0, 9.2, 0.1).0, g.on(160.0, 8.2, 0.75).0, g.on(162.0, 7.0, 1.0).0 + t.dir(0.0, 0.8, 0.0) * 0.6];
    let mut o = vec![add(g, 0.15), add(band, 0.06)];
    if !cfg.fdm {
        o.push(sub(curve(&slit, &[0.34, 0.24, 0.1]), 0.08));
        o.extend(lace.iter().map(|p| add(curve(p, &[0.15]), 0.03)));
    }
    for w in [-0.55, 0.0, 0.55] {
        let side = t.dir(1.0, 0.0, 0.0) * w;
        let p: Vec<V3> = tail.iter().enumerate().map(|(i, &q)| q + side * (1.0 + 0.4 * i as f64)).collect();
        o.push(add(curve(&p, &[0.45, 0.45, cfg.pick(0.38, 0.5)]), 0.2));
    }
    o.extend(braces.into_iter().map(|c| add(c, 0.04)));
    o.extend(knobs.into_iter().map(|p| add(Sphere(p, cfg.pick(0.32, 0.45)), 0.03)));
    o.push(add(hoop(t.p(0.0, 0.0, 15.35), t.dir(0.0, -0.2, 1.0), 1.12, cfg.pick(0.36, 0.48)), 0.1)); // collar
    o
}

fn arm(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let d = (e - sh).unit();
    let f = (w - e).unit();
    let r = cfg.pick(0.34, 0.45);
    let mut o = vec![
        add(union![0.4; Sphere(sh, 1.12), Cone(sh, mix(sh, e, 0.85), 1.1, 1.05)], 0.3),
        add(union![0.25; Cone(mix(sh, e, 0.6), e, 0.62, 0.62), Cone(e, w, 0.66, 0.5)], 0.08),
        // sleeve rolled up over the elbow
        add(hoop(mix(sh, e, 0.72), d, 0.98, r), 0.08),
        add(hoop(mix(sh, e, 0.86), d, 0.95, r), 0.08),
    ];
    if !cfg.fdm {
        let m = basis(d, f);
        for (u, k) in [(0.25, 0.0), (0.45, 2.2)] {
            let c = mix(sh, e, u);
            let q = |a: f64| c + (m.0[0] * (a + k).cos() + m.0[1] * (a + k).sin()) * 1.12 + d * (0.3 * a);
            o.push(sub(curve(&[q(-0.9), q(0.0), q(0.9)], &[0.05, 0.16, 0.05]), 0.1));
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (run(), trunk(), piglet());
    // left arm: over the piglet's back, the fingers dug in under its belly
    let on = |deg: f64, y: f64, out: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        let k = (1.0 - (y / 3.0f64).powi(2)).max(0.0).sqrt();
        l.p((1.75 * k + out) * c, y, (1.7 * k + out) * s)
    };
    let w = on(8.0, -0.5, 0.5);
    let sh = t.p(2.2, 0.1, 13.9);
    let (e, w) = two_bone(sh, w, 3.5, 3.5, b.dir(1.0, 1.0, 0.25));
    let mut o = arm(cfg, sh, e, w);
    let palm = on(-14.0, -0.75, 0.32);
    o.push(add(union![0.3; Cone(w, palm, 0.55, 0.62), Ellipsoid(palm, v(0.95, 0.5, 0.95), basis(l.dir(0.0, 1.0, 0.0), palm - l.c))], 0.08));
    let n = cfg.choose(4, 3);
    for i in 0..n {
        let y = -0.75 + (i as f64 - (n - 1) as f64 / 2.0) * cfg.pick(0.62, 0.95);
        let p = [on(-28.0, y * 0.9, 0.35), on(-52.0, y * 1.1, 0.32), on(-76.0, y * 1.15, 0.22), on(-92.0, y * 1.15, 0.02)];
        o.push(add(curve(&p, &[cfg.pick(0.36, 0.5), cfg.pick(0.33, 0.5), cfg.pick(0.3, 0.5)]), 0.04));
    }
    o.push(add(curve(&[on(-2.0, -1.2, 0.4), on(6.0, -1.85, 0.34), on(4.0, -2.4, 0.22)], &[cfg.pick(0.36, 0.5), cfg.pick(0.32, 0.5)]), 0.06));

    // right arm: flung up with the switch
    let sh = t.p(-2.2, 0.1, 13.9);
    let hand = b.p(-5.9, -1.4, 17.0);
    let ax = b.dir(-0.2, 0.55, 0.85);
    let to = (sh + b.dir(-1.0, 0.0, 0.0) * 1.6 - hand).unit();
    let out = (to - ax * to.dot(ax)).unit();
    let r = cfg.r_haft(0.46);
    let (e, w) = two_bone(sh, hand + out * (r + 0.95), 3.5, 3.5, b.dir(-0.6, 0.7, -1.0));
    o.extend(arm(cfg, sh, e, w));
    o.push(add(Cone(w, hand + out * (r + 0.4), 0.52, 0.55), 0.12));
    o.extend(grip(cfg, hand, ax, out, r, 0.95, 1.0));
    let side = b.dir(-0.2, 1.0, -0.4);
    o.push(add(curve(&[hand - ax * 1.9, hand, hand + ax * 2.6, hand + ax * 5.0 + side * 0.5, hand + ax * 7.0 + side * 1.6], &[r + 0.06, r, r, r]), 0.0));
    for (u, s) in [(1.9, 1.0), (3.6, -1.0)] {
        // stubs of twigs
        let q = hand + ax * u;
        o.push(add(Cone(q, q + (ax * 0.7 + side * s).unit() * 0.85, cfg.pick(0.33, 0.5), cfg.pick(0.3, 0.5)), 0.08));
    }
    o
}

/// Round face with a snub nose, eyes wide, brows up and the mouth open in a yell. Same size and origin as `folk::face`.
fn boy_face(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.35], [1.85, 2.05, 2.05]), 0.1),
        add(l.ell([0.0, -0.6, -0.85], [1.5, 1.4, 1.3]), 0.5),
        add(l.ell([0.0, -1.35, -1.9], [0.62, 0.55, 0.42]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.02, -1.35, -0.75], [0.62, 0.6, 0.52]), 0.3));
        o.push(sub(l.ell([s * 0.74, -2.2, 0.15], [0.5, 0.34, 0.48]), 0.15));
        o.push(add(l.ell([s * 0.74, -1.66, 0.14], [0.47, 0.42, 0.47]), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.72 + 0.08, -2.14, 0.08], 0.2), 0.03));
        }
        o.push(add(l.tube(&[[s * 0.36, -1.96, 0.98], [s * 0.8, -1.92, 1.1], [s * 1.34, -1.6, 0.72]], &[cfg.pick(0.2, 0.28), cfg.pick(0.15, 0.26)]), 0.05));
        o.push(add(l.ell_r([s * 1.95, 0.15, -0.1], [cfg.pick(0.33, 0.55), 0.55, 0.75], rot(-12.0, 0.0, s * 24.0)), 0.12));
    }
    o.push(add(l.cone([0.0, -1.85, 0.1], [0.0, -2.12, -0.4], 0.2, 0.3), 0.15));
    o.push(add(l.sphere([0.0, -2.2, -0.45], 0.34), 0.1));
    // mouth: a wide hollow with the upper teeth in it
    o.push(add(l.ell([0.0, -1.55, -1.28], [0.9, 0.5, 0.62]), 0.2));
    o.push(sub(l.ell([0.0, -2.1, -1.32], [0.62, 0.5, 0.4]), 0.05));
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.72, -1.02], [0.5, 0.27, 0.15]), 0.03));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.1, -0.75, 17.6), run().r * rot(-4.0, 5.0, 24.0), 0.98);
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 14.6), l.p(0.0, 0.5, -1.0), 0.92, 0.85), 0.2)];
    o.extend(boy_face(cfg, &l));
    // a mop of hair, blown back from the forehead
    let nh = cfg.choose(17, 10);
    for (i, a) in linspace(-172.0, 172.0, nh).enumerate() {
        let (s, c) = f64::to_radians(a).sin_cos();
        let j = i as f64;
        let front = c.max(0.0).powi(2);
        let end = -0.95 + 2.75 * front + 0.3 * (j * 2.4).sin();
        let q = |r: f64, z: f64| [r * s, 0.1 - 1.08 * r * c, z];
        let flip = 2.12 + 0.25 * (j * 1.7).sin().abs();
        o.push(add(l.tube(&[[0.1, 0.4, 2.35], q(1.35, 1.95), q(1.98, 0.5 * (end + 1.75)), q(flip, end)], &[cfg.pick(0.45, 0.6), cfg.pick(0.5, 0.62), cfg.pick(0.3, 0.5)]), 0.08));
    }
    for (x, d) in [(-0.7, -0.5), (0.0, 0.15), (0.65, 0.6)] {
        // forelock
        o.push(add(l.tube(&[[x * 0.6, -0.9, 2.15], [x, -1.7, 2.12], [x + d * 0.9, -1.95, 1.78]], &[cfg.pick(0.45, 0.55), cfg.pick(0.29, 0.5)]), 0.08));
    }
    o.extend(hat(cfg, &l));
    o
}

/// Straw hat, slid off to the back of the head, one bite out of its brim; a cord under the chin still holds it.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let h = Local(l.p(0.35, 1.45, 1.35), l.r * rot(-52.0, 12.0, 0.0), 1.0);
    let t = cfg.pick(0.38, 0.52);
    let grooves = cfg.pick(0.055, 0.0);
    let warp = |x: f64, y: f64| {
        let r = x.hypot(y);
        0.32 * (r / 3.9).powi(2) * (2.0 * y.atan2(x) + 0.7).sin() - 0.03 * r * r
    };
    let brim = move |p: V3| {
        let q = h.r.inv(p - h.c);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let edge = r - 3.85 - 0.06 * (9.0 * a).sin() - 0.03 * (23.0 * a + 1.0).sin();
        let bite = 0.75 - (q[0] - 3.7).hypot(q[1] - 1.7);
        let weave = grooves * (TAU * r / 0.52).cos();
        smax(smax((q[2] - warp(q[0], q[1])).abs() - t - weave, edge, 0.15), bite, 0.12) * 0.8
    };
    let crown = move |p: V3| {
        let q = h.r.inv(p - h.c);
        let r = q[0].hypot(q[1] * 1.05);
        let weave = grooves * (TAU * q[2] / 0.52).cos();
        smax(r - 2.15 + 0.14 * q[2] - weave, q[2] - 2.0 + 0.35 * (1.0 - r / 1.6).max(0.0), 0.7).max(-0.3 - q[2]) * 0.85
    };
    let e = V3::splat(4.6);
    let mut o = vec![add(Func(brim, h.c - e, h.c + e), 0.0), add(Func(crown, h.c - e, h.c + e), 0.1)];
    let ribbon: Vec<V3> = linspace(0.0, TAU, 25).map(|a| h.p(2.12 * a.cos(), 2.02 * a.sin(), 0.45)).collect();
    o.push(add(Tube::new(&ribbon, &[cfg.pick(0.32, 0.45); 25], true), 0.04));
    for (a, k) in [(2.5, 0.9), (4.2, 0.8), (5.4, 1.0), (0.9, 0.7)] {
        // loose straws
        let p = |r: f64| h.p(r * f64::cos(a), r * f64::sin(a), warp(r * f64::cos(a), r * f64::sin(a)));
        o.push(add(Cone(p(3.4), p(3.9 + k * 0.7), cfg.pick(0.31, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    }
    let r = cfg.pick(0.32, 0.52);
    let cord = [[-2.0, 0.75, 0.6], [-2.05, 0.1, -0.9], [-1.25, -0.9, -2.05], [0.0, -1.35, -2.38], [1.25, -0.9, -2.05], [2.05, 0.1, -0.9], [2.05, 0.75, 0.6]];
    o.push(add(l.tube(&cord, &[r]), 0.06));
    o
}

/// Trough of two boards on cross legs with slop in it.
fn trough(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.3, 3.6, MUD - 0.3), rot(0.0, 0.0, 24.0), 1.0);
    let (len, t) = (3.35, cfg.pick(0.36, 0.5));
    let mut o = vec![add(l.cuboid([0.0, 0.0, 1.35], [0.95, len - 0.3, 0.6], 0.2), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(add(Cuboid(l.p(s * 1.2, 0.0, 1.9), v(t, len, 1.35), 0.12, l.r * rot(0.0, s * 27.0, 0.0)), 0.03));
        o.push(add(l.cuboid([0.0, s * (len - 0.35), 1.75], [1.35, t, 1.05], 0.12), 0.04));
        for x in [-1.0, 1.0] {
            o.push(add(l.cone([x * 1.35, s * (len - 0.9), 0.0], [x * 0.7, s * (len - 0.9), 1.3], 0.5, 0.5), 0.05));
            o.push(add(l.sphere([x * 0.7, s * (len + 0.02), 1.95], cfg.pick(0.24, 0.32)), 0.03));
        }
        if !cfg.fdm {
            // grain of the boards
            for (z, y) in [(1.4, -0.6), (2.0, 0.5), (2.55, -0.2)] {
                let x = 1.2 + 0.51 * (z - 1.9) + t + 0.05;
                o.push(sub(l.tube(&[[s * x, y - 2.0, z], [s * x, y, z + 0.1], [s * x, y + 2.2, z - 0.04]], &[0.07, 0.11, 0.06]), 0.04));
            }
        }
    }
    // slop: porridge with a turnip, a crust and peelings
    o.push(add(l.ell([0.0, 0.0, 1.9], [1.35, len - 0.4, 0.55]), 0.15));
    for (x, y, r) in [(-0.35, -1.7, 0.62), (0.4, -0.6, 0.45), (-0.3, 0.6, 0.55), (0.35, 1.8, 0.6)] {
        o.push(add(l.sphere([x, y, 2.35], r), 0.08));
    }
    o.push(add(l.cone([-0.35, -1.7, 2.8], [-0.7, -2.1, 3.5], cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.08));
    o
}

/// The slop bucket, kicked over: opening toward the front.
fn bucket(cfg: &Cfg) -> Vec<Op> {
    let ax = v(-0.72, -0.6, -0.1).unit();
    let c = at(5.4, -5.5, MUD + 1.35);
    let m = basis(ax, UP);
    let (a, z) = (c - ax * 1.9, c + ax * 1.9);
    let mut o = vec![add(Cone(a + ax * 1.2, z, 1.3, 1.7), 0.0), add(Disc(a, a + ax * 2.6, 1.36, 0.12), 0.1)];
    o.push(sub(Disc(z, z + ax * 3.0, 4.0, 0.0), 0.02));
    for (u, r) in [(-1.2, 1.4), (1.0, 1.6)] {
        o.push(add(hoop(c + ax * u, ax, r, cfg.pick(0.27, 0.42)), 0.04));
    }
    if !cfg.fdm {
        for q in round(12, 0.2) {
            let e = m.0[0] * q.cos() + m.0[1] * q.sin();
            o.push(sub(Cone(a + e * 1.4, z + e * 1.72, 0.08, 0.08), 0.04));
        }
    }
    o.push(sub(Cone(c - ax * 0.7, z + ax * 0.4, cfg.pick(0.65, 0.4), cfg.pick(1.05, 0.72)), 0.1));
    // handle, fallen forward on the mud
    let side = ax.cross(UP).unit();
    let r = cfg.pick(0.34, 0.55);
    let p = |s: f64, f: f64, d: f64| z - ax * 0.35 + side * (1.65 * s) + ax * f - UP * d;
    o.push(add(curve(&[p(1.0, 0.0, 0.0), p(1.12, 1.2, 0.75), p(0.65, 2.2, 1.2), p(-0.65, 2.2, 1.2), p(-1.12, 1.2, 0.75), p(-1.0, 0.0, 0.0)], &[r]), 0.05));
    // what ran out of it
    let q = z + ax * 0.9;
    let floor = at(0.0, 0.0, MUD + 0.05)[2];
    let on = |f: f64, s: f64, h: f64| { let w = q + ax * f + side * s; v(w[0], w[1], floor + h) };
    o.push(add(union![0.6; Ellipsoid(on(-0.9, 0.0, 0.05), v(1.3, 1.5, 0.75), M3::ID), Ellipsoid(on(0.8, 0.4, 0.0), v(1.7, 1.3, 0.42), M3::ID), Ellipsoid(on(1.6, -1.0, 0.0), v(0.9, 0.8, 0.35), M3::ID)], 0.15));
    for (f, s, r) in [(0.3, -0.7, 0.5), (1.3, 0.8, 0.55), (-0.5, 0.35, 0.55), (0.9, -0.1, 0.36)] {
        o.push(add(Sphere(on(f, s, 0.45), r), 0.06));
    }
    o
}

/// Churned mud: lumps, prints of trotters and feet, a spatter thrown up by the landing foot.
fn mud(cfg: &Cfg) -> Vec<Op> {
    let (big, small) = (Noise2::new(2.6, 1717), Noise2::new(1.1, 1718));
    let b = run();
    let puddle = |x: f64, y: f64| ((x + 0.5) / 3.6).hypot((y + 8.2) / 2.0);
    let mut o = vec![ground(base_dims(DIAM).2, 2.0, move |x, y| {
        let lumps = MUD + 0.3 * big.at(x, y) + 0.16 * small.at(x, y);
        let d = puddle(x, y);
        let k = ((d - 0.85) / 0.3).clamp(0.0, 1.0);
        let water = 0.42 + 0.07 * (9.0 * d).sin();
        water + (lumps - water) * k * k * (3.0 - 2.0 * k)
    })];
    // cloven prints along the piglet's way, bare ones behind the boy
    for (x, y, a) in [(-8.6, -2.6, -30.0), (-7.0, -4.6, -10.0), (-9.0, 0.0, -40.0), (1.4, 8.8, 10.0), (-1.2, 7.6, -14.0), (4.4, -1.6, -24.0), (8.8, -2.6, 20.0)] {
        let l = Local(at(x, y, MUD + 0.15), rot(0.0, 0.0, a), 1.0);
        for s in [-1.0, 1.0] {
            o.push(sub(l.ell_r([s * 0.33, 0.0, 0.0], [0.26, 0.62, 0.42], rot(0.0, 0.0, s * 10.0)), 0.06));
        }
    }
    let foot = b.p(-1.4, -4.4, 0.0);
    for (i, q) in round(9, 0.3).enumerate() {
        let e = v(q.cos(), q.sin(), 0.0);
        let k = 0.75 + 0.35 * (i as f64 * 2.1).sin();
        let a = foot + e * 1.55 - UP * 0.35;
        o.push(add(curve(&[a, a + e * (0.55 * k) + UP * (0.95 * k), a + e * (1.25 * k) + UP * (1.45 * k)], &[0.6, 0.42, cfg.pick(0.31, 0.5)]), 0.2));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = bucket(cfg); // first: its hollow is cut with a wide tool
    ops.extend(mud(cfg));
    ops.extend(trough(cfg));
    ops.extend(onlooker(cfg));
    ops.extend(legs(cfg));
    ops.extend(shirt(cfg));
    ops.extend(runaway(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}
