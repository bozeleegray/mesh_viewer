//! What the three animal lords (#1044; no Python original) have in common: the rays of light behind the head, the torc, and the
//! bare chest, arms and legs of a person under an animal's head.
use crate::geom::{basis, rot, v, V3};
use crate::kits::bandit;
use crate::kits::folk::{curve, Local};
use crate::kits::pose::{self, Joints};
use crate::sdf::{add, Cone, Op, Ring, Sphere};
use crate::Cfg;

/// Rays of light on a ring, in the plane x-z of the frame l round q. radii: where the rays begin, the ring, where they end; every
/// second one ends halfway. Begin the rays inside something solid: they carry the ring. arc: from, to in degrees from the top.
pub fn glory(cfg: &Cfg, l: &Local, q: [f64; 3], radii: [f64; 3], n: usize, arc: [f64; 2]) -> Vec<Op> {
    let r = cfg.r_haft(0.45) / l.s;
    let at = |a: f64, d: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [q[0] + d * s, q[1], q[2] + d * c]
    };
    let ring: Vec<[f64; 3]> = (0..=36).map(|i| at(arc[0] + (arc[1] - arc[0]) * f64::from(i) / 36.0, radii[1])).collect();
    let mut o = vec![add(l.tube(&ring, &[r]), 0.05)];
    for i in 0..n {
        let a = arc[0] + (arc[1] - arc[0]) * (i as f64 + 0.5) / n as f64;
        let end = if i % 2 == 0 { radii[2] } else { 0.5 * (radii[1] + radii[2]) };
        o.push(add(l.cone(at(a, radii[0]), at(a, radii[1]), r, 1.25 * r), 0.1));
        o.push(add(l.cone(at(a, radii[1]), at(a, end), 1.3 * r, cfg.pick(0.22, 0.5) / l.s), 0.05));
    }
    o
}

/// Bare trunk, arms and legs. bulk: breadth of the chest and the limbs, 1 for a lean person.
pub fn body(j: &Joints, bulk: f64) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, bulk);
    o.extend(bandit::torso_extra_ops(j));
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 0.95 * bulk, true));
        o.extend(pose::leg(j, s, 0.95 * bulk));
    }
    o
}

/// Neck from the shoulders to the middle of the head. r: radius at either end.
pub fn neck(j: &Joints, r: [f64; 2]) -> Op {
    add(Cone(j.chest + j.rc * v(0.0, 0.5, 2.4 * j.s), j.on_head(v(0.0, 0.5, -0.4)), r[0], r[1]), 0.7)
}

/// Torc: an open twisted ring round the base of the neck, with a knob at either end. r: its radius.
pub fn torc(cfg: &Cfg, j: &Joints, r: f64) -> Vec<Op> {
    let l = Local(j.neck - j.rc * v(0.0, 0.0, 0.1), j.rc * rot(14.0, 0.0, 0.0), j.s);
    let t = cfg.pick(0.36, 0.52) / j.s;
    let p = |a: f64| [r * a.to_radians().sin(), -r * a.to_radians().cos(), 0.0];
    let line: Vec<[f64; 3]> = (0..=24).map(|i| p(18.0 + 324.0 * f64::from(i) / 24.0)).collect();
    vec![add(l.tube(&line, &[t]), 0.08), add(l.sphere(p(18.0), 1.7 * t), 0.05), add(l.sphere(p(-18.0), 1.7 * t), 0.05)]
}

/// Band round a limb from a to b, at t of its length.
pub fn band(cfg: &Cfg, a: V3, b: V3, t: f64, r: f64) -> Op {
    add(Ring(a.lerp(b, t), (b - a).unit(), r, cfg.pick(0.32, 0.48)), 0.06)
}

/// Rabbit that stands on its hind legs, feet at the origin of l, 8 units high to the tips of its ears. It looks along -y and up.
pub fn rabbit(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.cone([0.0, 0.5, 1.2], [0.0, -0.2, 3.6], 1.3, 0.85), 0.2),
        add(l.ell([0.0, -0.6, 4.9], [0.85, 1.1, 0.9]), 0.3),
        add(l.ell([0.0, -1.5, 4.8], [0.55, 0.55, 0.5]), 0.2),
        add(l.sphere([0.0, 1.8, 1.2], 0.6), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.95, 0.3, 1.1], [0.62, 1.1, 1.1]), 0.15)); // haunch
        o.push(add(l.ell([s * 0.85, -0.8, 0.35], [0.45, 1.3, 0.42]), 0.12)); // foot
        o.push(add(l.cone([s * 0.6, -0.6, 3.2], [s * 0.35, -1.7, 3.0], 0.42, cfg.pick(0.34, 0.5) / l.s), 0.12)); // forepaw
        let ear = [[s * 0.35, -0.2, 5.4], [s * 0.6, 0.5, 6.8], [s * 0.85, 0.8, 8.0]];
        o.push(add(l.tube(&ear, &[0.4, 0.5, cfg.pick(0.32, 0.5) / l.s]), 0.1));
        o.push(add(l.sphere([s * 0.68, -1.05, 5.15], 0.24), 0.02));
    }
    o
}

/// Butterfly with its wings half raised, feet at p, looking along `dir`; `up`: away from what it sits on. s: length of a wing.
pub fn butterfly(cfg: &Cfg, p: V3, dir: V3, up: V3, s: f64) -> Vec<Op> {
    let m = basis(up, -dir); // -y of the frame: the way it looks
    let l = Local(p + up.unit() * (0.16 * s), m, s);
    let t = cfg.pick(0.3, 0.5) / s;
    let mut o = vec![add(l.cone([0.0, -0.4, 0.0], [0.0, 0.55, 0.0], 1.1 * t, t), 0.05)];
    for k in [-1.0, 1.0] {
        for (y, turn, len) in [(-0.35, -34.0, 0.62), (0.3, 38.0, 0.46)] {
            let r = rot(0.0, -34.0 * k, turn * k);
            let c = r * v(k * len, 0.0, 0.0);
            o.push(add(l.ell_r([c[0], y * 0.5 + c[1], c[2]], [len, 0.72 * len, t], r), 0.05));
        }
    }
    o
}

/// The hem or edge of something: a tube through points.
pub fn cord(cfg: &Cfg, p: &[V3], r: f64) -> Op {
    add(curve(p, &[cfg.r_haft(r)]), 0.08)
}

/// Fangs or beads hanging from the front of the torc, n of them.
pub fn fangs(cfg: &Cfg, j: &Joints, r: f64, n: usize) -> Vec<Op> {
    let l = Local(j.neck - j.rc * v(0.0, 0.0, 0.1), j.rc * rot(14.0, 0.0, 0.0), j.s);
    let mut o = Vec::new();
    for i in 0..n {
        let a = (24.0 + 38.0 * (i / 2) as f64).to_radians() * if i % 2 == 0 { 1.0 } else { -1.0 };
        let q = |d: f64, z: f64| [d * a.sin(), -d * a.cos(), z];
        o.push(add(l.cone(q(r, -0.1), q(r + 0.25, -1.5), 0.42, cfg.pick(0.2, 0.5) / j.s), 0.05));
    }
    o.push(add(Sphere(l.p(0.0, -r, 0.0), 0.2), 0.0));
    o
}
