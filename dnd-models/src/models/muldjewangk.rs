//! Muldjewangk (#174), Gargantuan, 50 mm base: the water creature of the Ngarrindjeri in the Murray River and Lake Alexandrina, South
//! Australia. It hides under floating clumps of weed, wrecks fishing nets and takes hold of boats: a steamboat captain is said to have shot at
//! two great hands that had gripped the hull of his vessel, and to have fared badly for it. Here it takes a closer look at the vessel.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, Local};
use crate::kits::legends::{blades, eye, floor, hide, on, water, WIDE};
use crate::kits::sculpt;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const HEAD: V3 = on(0.0, 4.0, 26.4);

/// Frame of the boat: its bow at +x, its deck at z = 1.4.
fn boat() -> Local {
    Local(on(0.0, -9.6, 12.4), rot(-6.0, -15.0, 0.0), 1.0)
}

/// Paddle steamer, 31 mm long, with a wheel on either side, a deckhouse, a funnel and its captain on the roof.
fn steamer(cfg: &Cfg) -> Vec<Op> {
    let l = boat();
    let hull = move |p: V3| {
        let q = l.local(p);
        let t = (q[0].abs() / 15.4).min(1.0);
        // sharp bow, round stern
        let w = 3.7 * (1.0 - t.powf(if q[0] > 0.0 { 2.2 } else { 4.0 })).max(0.0) * (0.72 + 0.1 * (q[2] + 2.4));
        let sheer = 1.4 + 1.4 * t.powi(3);
        let plank = 0.1 * (q[2] * 4.4).cos();
        (0.7 * (q[1].abs() - w + plank)).max(0.9 * (q[2] - sheer)).max(-2.6 - q[2])
    };
    let mut o = vec![add(Func(hull, l.c - V3::splat(16.6), l.c + V3::splat(16.6)), 0.0)];
    let deck: Vec<[f64; 3]> = linspace(-14.6, 14.6, 19).map(|x| { let t = x.abs() / 15.4; [x, -3.5 * (1.0 - t.powf(if x > 0.0 { 2.2 } else { 4.0 })), 1.6 + 1.4 * t.powi(3)] }).collect();
    for s in [1.0, -1.0] {
        o.push(add(l.tube(&deck.iter().map(|q| [q[0], s * q[1], q[2]]).collect::<Vec<_>>(), &[0.42]), 0.08)); // bulwark
        // paddle box with a rayed front
        let c = [0.2, s * 4.1, 0.9];
        o.push(add(l.disc([c[0], c[1] - 0.7 * s, c[2]], [c[0], c[1] + 0.7 * s, c[2]], 2.9, 2.9, 0.12), 0.06));
        o.push(add(Ring(l.p(c[0], c[1] + 0.75 * s, c[2]), l.dir(0.0, 1.0, 0.0), 2.6, 0.3), 0.04));
        for i in 0..8 {
            let (n, k) = (TAU * i as f64 / 8.0).sin_cos();
            o.push(add(l.cone([c[0], c[1] + 0.75 * s, c[2]], [c[0] + 2.4 * k, c[1] + 0.75 * s, c[2] + 2.4 * n], 0.28, 0.28), 0.04));
        }
    }
    // deckhouse in two stories with windows and a flat roof
    o.push(add(l.cuboid([-0.6, 0.0, 3.0], [6.6, 2.3, 1.9], 0.15), 0.05));
    o.push(add(l.cuboid([-0.6, 0.0, 4.9], [7.3, 2.9, 0.34], 0.1), 0.05));
    o.push(add(l.cuboid([2.6, 0.0, 6.3], [2.4, 1.7, 1.5], 0.12), 0.05));
    o.push(add(l.cuboid([2.6, 0.0, 7.8], [2.9, 2.2, 0.32], 0.1), 0.05));
    for s in [-1.0, 1.0] {
        for x in [-6.0, -4.4, 4.0, 5.2] {
            o.push(sub(l.cuboid([x, s * 2.35, 3.2], [0.45, 0.35, 0.7], 0.08), 0.03));
        }
        for x in [1.4, 2.6, 3.8] {
            o.push(sub(l.cuboid([x, s * 1.75, 6.5], [0.4, 0.3, 0.6], 0.08), 0.03));
        }
    }
    o.push(add(l.cone([-3.2, 0.0, 4.6], [-3.4, 0.0, 10.4], 0.95, 0.85), 0.08));
    o.push(add(l.disc([-3.4, 0.0, 9.9], [-3.4, 0.0, 10.9], 1.0, 1.35, 0.1), 0.05));
    o.push(sub(l.sphere([-3.4, 0.0, 11.0], 0.75), 0.06));
    // the last of the smoke
    o.push(add(union![0.5; l.sphere([-3.9, 0.3, 11.4], 0.95), l.sphere([-5.0, 0.7, 12.4], 1.2), l.sphere([-6.6, 1.0, 12.9], 1.0)], 0.2));
    // captain: legs apart, one fist raised, a gun he should not have fired
    let m = Local(l.p(3.2, -0.6, 8.0), rot(0.0, 0.0, 150.0), 1.0);
    for s in [-1.0, 1.0] {
        o.push(add(m.cone([0.75 * s, 0.0, 0.0], [0.4 * s, 0.0, 2.0], 0.48, 0.55), 0.06));
    }
    o.push(add(union![0.3; m.cone([0.0, 0.0, 1.9], [0.0, 0.0, 3.5], 0.75, 0.85), m.sphere([0.0, -0.1, 4.7], 0.72)], 0.08));
    o.push(add(m.disc([0.0, -0.1, 5.0], [0.0, -0.1, 5.6], 0.85, 0.8, 0.12), 0.05));
    o.push(add(m.ell([0.0, -0.75, 5.0], [0.6, 0.45, cfg.pick(0.2, 0.32)]), 0.05));
    o.push(add(m.tube(&[[0.7, 0.0, 3.4], [1.7, -0.4, 3.9], [1.6, -0.9, 5.3]], &[cfg.tip(0.42)]), 0.08));
    o.push(add(m.tube(&[[-0.7, 0.0, 3.4], [-1.4, -0.9, 2.8], [-0.9, -1.7, 3.3]], &[cfg.tip(0.42)]), 0.08));
    let g = cfg.r_haft(0.32);
    o.push(add(m.cone([-1.2, -0.6, 2.8], [-0.3, -4.0, 4.4], g * 1.2, g), 0.06));
    o
}

/// The creature: chest and shoulders out of the water, broad fish's face, the weed it hides under still on its head.
fn creature(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(hide(Ellipsoid(on(0.0, 8.0, 9.0), v(10.0, 7.4, 13.5), M3::ID), 2.4, 0.3, 1812), 0.4),
        add(Ellipsoid(on(0.0, 7.0, 18.0), v(11.0, 5.6, 5.0), M3::ID), 2.5),
    ];
    let b = boat();
    let mut rng = Rng::new(1813);
    for s in [-1.0, 1.0] {
        let x = 8.8 * s;
        // arm round to the keel
        let wrist = b.p(x, 4.6, -3.4);
        let line = [on(9.0 * s, 6.6, 19.0), on(16.0 * s, 5.4, 13.6 - 2.0 * s), wrist];
        o.push(add(hide(curve(&line, &[4.0, 3.1, 2.1]), 1.6, 0.18, 1814), 1.4));
        o.push(add(b.ell([x, 2.2, -3.6], [3.4, 3.0, 1.3]), 0.8));
        // fin on the forearm
        for t in [0.25, 0.5, 0.75] {
            let c = line[1].lerp(line[2], t) + v(1.6 * s, 0.9, 1.2);
            o.push(add(Ellipsoid(c, v(0.5, 1.0, 2.6 - t), rot(-30.0, 18.0 * s, 0.0)), 0.4));
        }
        // four fingers under the keel and up the other side, webbed; the thumb on the deck
        let q = |u: f64, k: f64| [x + 1.75 * u * (1.0 + 0.1 * k), 0.0, 0.0];
        for u in [-1.5, -0.5, 0.5, 1.5] {
            let p = |k: f64, y: f64, z: f64| { let a = q(u, k); [a[0], y, z] };
            o.push(add(b.tube(&[p(0.0, 1.6, -3.7), p(1.0, -1.8, -3.9), p(2.0, -4.4, -2.0), p(2.6, -4.3, 0.9)], &[1.05, 0.98, 0.9, 0.7]), 0.25));
            o.push(add(b.sphere(p(2.0, -4.3, -2.0), 1.05), 0.2));
            o.push(add(b.cone(p(2.6, -4.6, 0.6), p(2.7, -4.0, 2.5), 0.62, cfg.pick(0.24, 0.42)), 0.12)); // nail
        }
        for u in [-1.0, 0.0, 1.0] {
            o.push(add(b.tube(&[[x + 1.75 * u, 0.0, -3.5], [x + 1.75 * u, -2.6, -3.3], [x + 1.8 * u, -3.7, -2.0]], &[0.7, 0.6, 0.45]), 0.3));
        }
        o.push(add(b.tube(&[[x - 2.6 * s, 4.4, -2.6], [x - 3.2 * s, 5.0, 0.6], [x - 3.1 * s, 3.4, 2.2]], &[1.25, 1.1, 0.8]), 0.35));
        // gills
        for k in 0..3 {
            let z = 19.4 - 1.5 * k as f64;
            o.push(sub(curve(&[on(4.2 * s, 1.4, z + 0.6), on(6.0 * s, 1.8, z), on(7.2 * s, 2.8, z - 0.6)], &[0.3]), 0.2));
        }
    }
    // head
    let l = Local(HEAD, rot(20.0, 0.0, 0.0), 1.0);
    o.push(add(union![1.6; l.ell([0.0, 0.4, 0.8], [6.0, 5.4, 4.6]), l.ell([0.0, -2.0, -1.8], [6.3, 4.4, 2.9])], 1.6));
    let lip = |dz: f64| -> Vec<[f64; 3]> { linspace(-5.6, 5.6, 15).map(|x| [x, -6.35 + 0.085 * x * x, -1.9 + 0.035 * x * x + dz]).collect() };
    o.push(add(l.tube(&lip(0.75), &[0.75]), 0.3));
    o.push(add(l.tube(&lip(-0.75), &[0.85]), 0.3));
    o.push(sub(l.tube(&lip(0.0), &[0.38]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 3.5, -3.0, 2.0], [1.95, 1.7, 1.75]), 0.5));
        o.extend(eye(cfg, &l, [s * 3.5, -3.7, 2.0], 1.4, [-0.25 * s, -1.0, -0.35], [0.36, 0.36]));
        o.push(add(l.tube(&[[s * 1.9, -4.5, 3.0], [s * 3.5, -4.7, 3.6], [s * 5.2, -3.2, 2.7]], &[0.55]), 0.25));
        o.push(sub(l.sphere([s * 0.9, -5.7, 0.7], 0.42), 0.15));
        // barbels
        o.push(add(l.tube(&[[s * 5.0, -4.6, -1.8], [s * 6.6, -5.6, -4.0], [s * 5.8, -5.4, -7.0]], &[0.62, 0.5, cfg.tip(0.4)]), 0.2));
    }
    // weed: a wet mat on the crown, ribbons down over the shoulders
    o.push(add(hide(l.ell([0.0, 1.2, 2.6], [6.2, 5.6, 3.9]), 0.9, 0.4, 1815), 0.3));
    for i in 0..cfg.choose(26, 15) {
        let a = -2.6 + 5.2 * i as f64 / cfg.choose(25.0, 14.0);
        let (s, c) = a.sin_cos();
        let p = |r: f64, z: f64| HEAD + v(r * s, 1.4 + 0.9 * r * c, z);
        // short over the face, long behind
        let long = if a.abs() > 2.0 { 3.0 } else { rng.uniform(9.0, 15.0) };
        let sway = v(rng.uniform(-0.9, 0.9), 0.0, 0.0);
        o.push(add(curve(&[p(3.0, 6.0), p(5.9, 4.2), p(7.1, 4.2 - 0.45 * long) + sway, p(7.4 + 0.12 * long, 4.2 - long)], &[0.8, 0.85, 0.75, cfg.pick(0.4, 0.55)]), 0.2));
    }
    for (x, y, z) in [(-2.4, 0.4, 6.4), (1.6, 2.6, 6.7), (3.4, -0.2, 5.6)] {
        o.push(add(Sphere(HEAD + v(x, y, z), 0.8), 0.15)); // bladders of the weed
    }
    o
}

/// The river: rings round the body, floating weed, a torn net with corks, the tail coming up behind.
fn river(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, water(1811, vec![[0.0, 6.0, 17.0], [14.0, 17.0, 6.0], [-13.0, -15.0, 6.0]]))];
    let tail = [on(6.0, 14.0, -1.0), on(11.0, 17.4, 3.6), on(14.4, 16.4, 9.0), on(15.4, 14.0, 13.0)];
    o.push(add(hide(curve(&tail, &[3.4, 2.7, 1.8, 1.1]), 1.4, 0.18, 1816), 0.8));
    for s in [-1.0, 1.0] {
        let d = (v(0.75, -0.55, 0.0) * s + UP * 0.55).unit();
        for (a, l) in [(-0.45, 5.4), (0.0, 6.6), (0.45, 5.6)] {
            let e = (d + UP * a).unit();
            o.push(add(curve(&[tail[3] - UP * 0.6, tail[3] + e * (0.5 * l), tail[3] + e * l + UP * 0.6], &[1.0, 0.95, 0.5]), 0.7));
        }
    }
    // net, adrift
    let n = |i: f64, k: f64| { let (x, y) = (-15.4 + 2.2 * i + 0.5 * k, -17.0 + 2.2 * k - 0.5 * i); on(x, y, 0.75 + 0.25 * (1.7 * i + 2.3 * k).sin()) };
    let t = cfg.pick(0.32, 0.45);
    for i in 0..5 {
        let i = i as f64;
        o.push(add(curve(&[n(i, 0.0), n(i, 1.5), n(i, 3.0 + 0.6 * (2.0 * i).sin())], &[t]), 0.1));
        if i < 4.0 {
            o.push(add(curve(&[n(0.0, i), n(2.0, i), n(4.0 - 0.5 * i, i)], &[t]), 0.1));
        }
        o.push(add(Ellipsoid(n(i, 0.0) + UP * 0.35, v(0.8, 0.65, 0.65), M3::ID), 0.05));
    }
    for (i, (x, y)) in [(-19.0, 6.0), (-16.0, 13.0), (18.4, 4.0), (12.4, -17.0)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.4), 6.0, cfg.choose(9, 6), 1820 + i as u64));
    }
    // water that runs from the keel, which also carries it
    let b = boat();
    for (x, r) in [(-4.0, 0.7), (0.4, 0.9), (4.2, 0.7)] {
        let a = b.p(x, 0.0, -2.4);
        o.push(add(Cone(a, on(a[0], a[1], 0.2), r, r * 1.3), 0.35));
        o.push(add(Ellipsoid(on(a[0], a[1], 0.5), v(2.0 * r, 2.0 * r, 0.7), M3::ID), 0.3));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = river(cfg);
    ops.extend(steamer(cfg));
    ops.extend(creature(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 32.8)])
}
