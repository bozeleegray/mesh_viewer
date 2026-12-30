//! What the performers (#1069) and the pirates (#1070) have in common (no Python original): boards, a dressed body, a coat open in
//! front, boots, a ruff, feathers in a hat, a hat worn across the head, a parrot, a hat full of coins.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::front_opening;
use crate::kits::cult;
use crate::kits::folk::{curve, shoe, Gown, Local};
use crate::kits::pose::{self, Joints};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// Height of a floor of boards that run along y, `wide` mm each; at most 0.45 mm.
pub fn boards(seed: u64, wide: f64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let n = Noise3::new(1.2, seed);
    move |x, y| {
        let u = (x / wide).rem_euclid(1.0);
        let gap = (u.min(1.0 - u) * wide / 0.24).min(1.0);
        0.12 + 0.28 * gap + 0.05 * n.at(v(6.0 * x, 0.6 * y, 0.0))
    }
}

/// Trunk, arms and trousers with bare hands. sleeve, legs: how loose the cloth is, 1 for tight. Shoes and boots are up to the figure.
pub fn dressed(j: &Joints, chest: f64, sleeve: f64, legs: f64) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, chest);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, sleeve, false));
        o.extend(pose::leg(j, s, legs));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.62 * j.s, 0.6 * j.s), 0.12));
    }
    o
}

/// Shoe of side s with a band round the ankle.
pub fn slipper(cfg: &Cfg, j: &Joints, s: f64) -> Vec<Op> {
    let mut o = shoe(j.ankle[s], j.toe[s], j.s);
    o.push(add(Ring(j.ankle[s].lerp(j.knee[s], 0.12), (j.knee[s] - j.ankle[s]).unit(), 0.86 * j.s, cfg.pick(0.32, 0.44)), 0.08));
    o
}

/// Boot of side s up to the fraction `top` of the shin, its mouth turned down.
pub fn boot(cfg: &Cfg, j: &Joints, s: f64, top: f64) -> Vec<Op> {
    let (a, k) = (j.ankle[s], j.knee[s]);
    let d = (k - a).unit();
    let m = a.lerp(k, top);
    let mut o = shoe(a, j.toe[s], j.s);
    o.push(add(Cone(a, m, 1.0 * j.s, 1.3 * j.s), 0.2));
    o.push(add(Cone(m - d * 1.1, m + d * 0.1, 1.38 * j.s, 1.6 * j.s), 0.08));
    for t in [0.1, 0.22] {
        o.push(add(Ring(a.lerp(k, t), (d + v(0.0, 0.3 - 2.0 * t, 0.0)).unit(), 0.98 * j.s, cfg.pick(0.24, 0.36)), 0.15));
    }
    o
}

/// Coat down to the height `floor` of the world, open in front: over the chest by `open[0]` degrees to either side, at its hem by
/// `open[1]`. Put it first in the list, the body after it: the opening is cut out. Its rolled edges are returned as well.
pub fn coat(cfg: &Cfg, j: &Joints, floor: f64, yaw: f64, hem: [f64; 2], open: [f64; 2]) -> (Vec<Op>, Vec<Op>) {
    let g = cult::robe(j, floor, yaw, hem, 5.0);
    let (z0, z1) = (g.rows[0][0], g.rows[g.rows.len() - 1][0]);
    let half = move |z: f64| {
        let t = ((1.5 - z) / (1.5 - z0)).clamp(0.0, 1.0);
        open[0] + (open[1] - open[0]) * t
    };
    let r = cfg.pick(0.38, 0.5);
    let mut edge = Vec::new();
    for s in [-1.0, 1.0] {
        let p: Vec<V3> = linspace(z0 + 0.4, z1 - 1.2, 12).map(|z| g.on(s * (half(z) + 2.0), z, -0.05).0).collect();
        edge.push(add(curve(&p, &[r]), 0.1));
    }
    let from = half(z0) + 2.0;
    let line: Vec<V3> = linspace(from, 360.0 - from, 40).map(|a| g.on(a, z0 + 0.4, 0.0).0).collect();
    edge.push(add(curve(&line, &[r]), 0.08));
    let cut = front_opening(g.frame, z0 - 0.3, z1 + 0.3, half);
    (vec![add(g, 0.2), cut], edge)
}

/// Starched collar in n waves round the neck, r wide in the units of the figure.
pub fn ruff(cfg: &Cfg, j: &Joints, r: f64, n: f64) -> Vec<Op> {
    let l = Local(j.neck + j.rh * v(0.0, -0.1, 0.55 * j.s), j.rh, j.s);
    let ring = |r: f64, h: f64| -> Vec<[f64; 3]> {
        linspace(0.0, TAU, 113).map(|a| [r * a.sin(), -r * a.cos(), h * (n * a).cos()]).collect()
    };
    let t = cfg.pick(0.34, 0.5);
    vec![
        add(l.disc([0.0, 0.0, -0.35], [0.0, 0.0, 0.35], r - 0.35, r - 0.35, 0.2), 0.1),
        add(l.tube(&ring(r, 0.5), &[t]), 0.05),
        add(l.tube(&ring(r - 0.6, 0.45), &[t]), 0.12),
    ]
}

/// Ostrich feather: a line of points from the root, soft and broad in the middle, its tip curling over. w: half its width.
pub fn plume(cfg: &Cfg, p: &[V3], w: f64) -> Vec<Op> {
    let q = crate::kits::undead::spline(p, 6);
    let n = q.len() - 1;
    let mut o = vec![add(curve(p, &[cfg.pick(0.4, 0.55), cfg.pick(0.42, 0.58), cfg.pick(0.36, 0.52)]), 0.08)];
    for i in 1..=n {
        let t = i as f64 / n as f64;
        let d = (q[i] - q[i - 1]).unit();
        let half = w * (0.35 + 0.65 * (3.0 * t).min(1.0)) * (1.0 - 0.35 * t);
        let side = d.cross(if d[2].abs() > 0.9 { v(0.0, 1.0, 0.0) } else { UP }).unit();
        let m = basis(d, d.cross(side));
        let r = v(half, cfg.pick(0.42, 0.55), 0.55 + 0.4 * (q[i] - q[i - 1]).len());
        o.push(add(Ellipsoid(q[i], r, m), 0.1));
    }
    o
}

/// Hat with its brim turned up before and behind, worn across the head: l stands at the middle of its lower edge, w is half its width.
pub fn bicorne(cfg: &Cfg, l: &Local, w: f64) -> Vec<Op> {
    let t = cfg.pick(0.3, 0.44) / l.s;
    let mut o = vec![add(l.ell([0.0, 0.0, 0.25 * w], [0.55 * w, 0.5 * w, 0.42 * w]), 0.15)];
    for s in [-1.0, 1.0] {
        let y = |k: f64| s * k * w;
        o.push(add(l.ell_r([0.0, y(0.4), 0.36 * w], [w, 0.17 * w, 0.5 * w], rot(10.0 * s, 0.0, 0.0)), 0.12));
        let edge = [[-w, 0.0, 0.2 * w], [-0.62 * w, y(0.42), 0.6 * w], [0.0, y(0.5), 0.86 * w], [0.62 * w, y(0.42), 0.6 * w], [w, 0.0, 0.2 * w]];
        o.push(add(l.tube(&edge, &[t * l.s]), 0.1)); // braid
        // the brim closes at the corners
        o.push(add(l.cone([0.5 * w * s, 0.0, 0.25 * w], [w * s, 0.0, 0.2 * w], 0.3 * w, 0.12 * w), 0.15));
    }
    // cockade
    o.push(add(l.ell([0.42 * w, -0.52 * w, 0.5 * w], [0.2 * w, 0.14 * w, 0.2 * w]), 0.06));
    o
}

/// Hat upside down, full of coins: l stands on the middle of its crown, r is the radius of the brim.
pub fn takings(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let h = 0.75 * r;
    let t = cfg.pick(0.32, 0.5) / l.s;
    let mut o = vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, h], 0.55 * r, 0.66 * r, 0.2), 0.1),
        add(l.disc([0.0, 0.0, h - t], [0.0, 0.0, h + t], r, r, 0.5 * t), 0.1),
        add(l.ell([0.0, 0.0, h], [0.56 * r, 0.56 * r, 0.3 * r]), 0.05),
    ];
    let c = cfg.pick(0.5, 0.62) / l.s;
    for i in 0..cfg.choose(9, 5) {
        let a = 2.4 * f64::from(i);
        let q = 0.13 * r * f64::from(i).sqrt();
        let m = rot(26.0 * a.cos(), 26.0 * a.sin(), 0.0);
        let p = l.p(q * a.cos(), q * a.sin(), h + 0.3 * r * (1.0 - (q / (0.56 * r)).powi(2)).max(0.0).sqrt());
        o.push(add(Ellipsoid(p, v(c, c, 0.42 * c) * l.s, l.r * m), 0.02));
    }
    o
}

/// Rose or other cut flower lying at c: a stem of length len along d, wrapped petals at its end.
pub fn rose(cfg: &Cfg, c: V3, d: V3, len: f64) -> Vec<Op> {
    let d = d.unit();
    let e = c + d * len;
    let m = basis(d, UP);
    let r = cfg.pick(0.36, 0.5);
    let mut o = vec![add(Cone(c, e, r, r), 0.08), add(Ellipsoid(e + d * 0.4, v(0.85, 0.85, 1.0), m), 0.1)];
    for i in 0..5 {
        let (s, k) = (TAU * f64::from(i) / 5.0).sin_cos();
        let x = m.0[0] * k + m.0[1] * s;
        o.push(add(Ellipsoid(e + d * 0.7 + x * 0.62, v(0.62, cfg.pick(0.32, 0.45), 0.8), basis(d + x * 0.35, x)), 0.06));
    }
    let q = c + d * (0.55 * len);
    o.push(add(Ellipsoid(q + m.0[0] * 0.6, v(0.6, 0.36, 0.9), basis(d + m.0[0], m.0[1])), 0.08));
    o
}

/// Parrot that sits upright, its feet at the origin of l, facing -y, 4.4 units high; the tail hangs down behind.
pub fn parrot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = |r: f64, f: f64| cfg.pick(r, f) / l.s;
    let mut o = vec![
        add(l.cone([0.0, 0.25, 0.9], [0.0, -0.1, 2.4], 0.95, 0.75), 0.15),
        add(l.sphere([0.0, -0.3, 3.4], 0.88), 0.25),
        add(l.tube(&[[0.0, -1.0, 3.65], [0.0, -1.55, 3.4], [0.0, -1.5, 2.85]], &[0.46 * l.s, 0.4 * l.s, cfg.pick(0.24, 0.42)]), 0.06),
        add(l.cone([0.0, 0.7, 0.8], [0.0, 1.5, -1.6], 0.6, t(0.36, 0.5)), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([0.82 * s, 0.35, 1.7], [0.36, 0.72, 1.35], rot(-16.0, 0.0, 0.0)), 0.06));
        o.push(add(l.sphere([0.62 * s, -0.82, 3.62], t(0.2, 0.3)), 0.02));
        o.push(add(l.sphere([0.42 * s, -0.45, 0.15], t(0.34, 0.46)), 0.1));
    }
    o
}

/// Bent map or sheet: points from a corner line, `w` half its width, z from z0 to z1, its middle bulging toward -y by `bow`.
pub fn sheet(cfg: &Cfg, l: &Local, w: f64, [z0, z1]: [f64; 2], bow: f64) -> Op {
    let mut p = Vec::new();
    for x in linspace(-w, w, 90) {
        for z in linspace(z0, z1, 70) {
            let u = x / w;
            p.push(l.p(x, -bow * (1.0 - u * u) + 0.25 * (2.2 * u + 0.4 * z).sin(), z));
        }
    }
    add(crate::kits::courtly::Sheet::new(p, cfg.pick(0.95, 1.2)), 0.04)
}

/// Epaulet on the shoulder of side s, its fringe hanging down.
pub fn epaulet(cfg: &Cfg, j: &Joints, s: f64) -> Vec<Op> {
    let l = Local(j.sh[s] + j.rc * v(0.25 * s, 0.0, 1.25) * j.s, j.rc * rot(0.0, 12.0 * s, 0.0), j.s);
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [1.75, 1.5, 0.5]), 0.08), add(l.cuboid([-1.2 * s, 0.0, 0.05], [1.3, 0.7, 0.35], 0.2), 0.08)];
    let n = cfg.choose(11, 7);
    for i in 0..n {
        let a = (90.0 * s - 100.0 + 200.0 * i as f64 / (n - 1) as f64).to_radians();
        let q = |r: f64, z: f64| [1.75 * r * a.sin(), -1.5 * r * a.cos(), z];
        o.push(add(l.cone(q(0.92, 0.0), q(1.08, -1.25), cfg.pick(0.34, 0.5), cfg.pick(0.32, 0.5)), 0.05));
    }
    o
}

/// Broken plate or other flat shard on the ground.
pub fn shard(cfg: &Cfg, c: V3, r: f64, turn: f64) -> Vec<Op> {
    let m = rot(9.0, 0.0, turn);
    let t = cfg.pick(0.34, 0.5);
    vec![
        add(crate::kits::common::Blade::new(&[c, c + m.0[0] * (0.9 * r), c + m.0[0] * (1.7 * r)], &[0.95 * r, 0.7 * r, 0.2], 2.0 * t, m.0[2]), 0.05),
        add(Sphere(c, 0.5), 0.1),
    ]
}

/// Chest with a rounded lid and iron bands in the frame l: half sizes e, the origin in its middle.
pub fn chest(cfg: &Cfg, l: &Local, e: [f64; 3]) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.45);
    let mut o = vec![add(Cuboid(l.c, V3(e) * l.s, 0.25, l.r), 0.05), add(l.ell([0.0, 0.0, e[2]], [e[0], e[1], 0.75 * e[1]]), 0.08)];
    for x in [-0.7, 0.0, 0.7] {
        let x = x * e[0];
        let k = (1.0 - (x / e[0]).powi(2)).sqrt();
        o.push(add(l.tube(&[[x, -e[1], -e[2]], [x, -e[1], e[2]], [x, -0.6 * e[1] * k, e[2] + 0.6 * e[1] * k], [x, 0.0, e[2] + 0.75 * e[1] * k], [x, 0.6 * e[1] * k, e[2] + 0.6 * e[1] * k], [x, e[1], e[2]]], &[r]), 0.05));
    }
    o.push(add(l.cuboid([0.0, -e[1], 0.7 * e[2]], [0.55, 0.35, 0.65], 0.15), 0.04));
    if !cfg.fdm {
        o.push(sub(l.sphere([0.0, -e[1] - 0.36, 0.7 * e[2]], 0.18), 0.03));
    }
    o
}

/// Flat disc in any direction, such as a plate or a coin.
pub fn plate(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let (n, t) = (n.unit(), cfg.pick(0.34, 0.5));
    vec![add(crate::kits::sculpt::disc(c - n * t, c + n * t, 0.72 * r, r, 0.2), 0.05), add(Ring(c + n * t, n, r - 0.25, t), 0.06)]
}

/// Buttons, medals or studs on a `Gown`: (angle, height, radius).
pub fn studs<F: Fn(f64, f64) -> f64 + Send + Sync>(cfg: &Cfg, g: &Gown<F>, at: &[(f64, f64, f64)]) -> Vec<Op> {
    at.iter().map(|&(a, z, r)| add(Sphere(g.on(a, z, 0.05).0, cfg.pick(r, r.max(0.45))), 0.04)).collect()
}

/// Half a turned vessel or a foot for something: a cone with flat ends along the third axis of m.
pub fn turned(c: V3, m: M3, z: [f64; 2], r: [f64; 2]) -> Op {
    add(crate::kits::sculpt::disc(c + m.0[2] * z[0], c + m.0[2] * z[1], r[0], r[1], 0.15), 0.06)
}
