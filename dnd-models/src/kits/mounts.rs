//! What the riding horse, the draft horse and the pony (#1087; no Python original) have in common: the horse of `kits::horse` with points on
//! its hide, straps that lie on it, mane, tail, feathered feet, a saddle's stirrup, bows, a duck.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::folk::{curve, Local};
use crate::kits::horse::{whole_horse, Neck};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::Cfg;
use std::f64::consts::TAU;

/// A horse as a list of parts, with a coarse field of them on which tack is laid.
pub struct Mount {
    pub ops: Vec<Op>,
    pub f: Field,
    pub neck: Neck,
    pub dock: V3,
    /// Frame of the head: the origin between the ears, the face along -y, the muzzle ends at y = -8.9, z up from the face.
    pub head: Local,
    pub s: f64,
    g: f64,
    y0: f64,
}

/// Height of the ground, the foreleg that is lifted (1 left, -1 right, 0 none), pitch of the head in degrees, how high the neck is raised,
/// scale, shift along y.
pub struct Stand {
    pub g: f64,
    pub raised: f64,
    pub pitch: f64,
    pub neck_up: f64,
    pub s: f64,
    pub y0: f64,
}

impl Mount {
    pub fn new(cfg: &Cfg, q: &Stand) -> Mount {
        let (ops, dock, neck) = whole_horse(cfg, q.g, q.raised, q.pitch, q.neck_up, q.s, q.y0);
        let (lo, hi) = ops_bounds(&ops);
        let mut f = Field::new(lo - V3::splat(0.6), hi + V3::splat(0.6), cfg.vox(0.26));
        f.apply_ops(&ops);
        let (sin, cos) = q.pitch.to_radians().sin_cos();
        let y = v(0.0, cos, sin);
        let x = v(1.0, 0.0, 0.0);
        let head = Local(neck.poll, M3([x, y, x.cross(y)]), q.s);
        Mount { ops, f, neck, dock, head, s: q.s, g: q.g, y0: q.y0 }
    }

    /// Point in the units of the horse, z from the ground.
    pub fn at(&self, x: f64, y: f64, z: f64) -> V3 {
        v(x * self.s, self.y0 + y * self.s, self.g + z * self.s)
    }

    /// Points on the hide round c, `out` mm above it: from the direction u toward w, between two angles in degrees.
    pub fn round(&self, c: V3, u: V3, w: V3, [from, to]: [f64; 2], n: usize, out: f64) -> Vec<V3> {
        linspace(from, to, n)
            .filter_map(|a| {
                let (s, k) = a.to_radians().sin_cos();
                let d = u.unit() * k + w.unit() * s;
                self.f.surface_point(c, d, 9.0 * self.s).map(|p| p + d * out)
            })
            .collect()
    }

    /// `round` the trunk in an upright plane at y: 0 degrees is the back, 90 the left side.
    pub fn trunk(&self, y: f64, angles: [f64; 2], n: usize, out: f64) -> Vec<V3> {
        self.round(self.at(0.0, y, 15.4), UP, v(1.0, 0.0, 0.0), angles, n, out)
    }

    /// `round` the head at y of its frame: 0 degrees is the bridge of the nose, 90 the left cheek.
    pub fn face(&self, y: f64, angles: [f64; 2], n: usize) -> Vec<V3> {
        let h = &self.head;
        self.round(h.p(0.0, y, -0.3), h.dir(0.0, 0.0, 1.0), h.dir(1.0, 0.0, 0.0), angles, n, 0.0)
    }

    /// Browband, noseband, cheek straps and the rings of the bit. Returns the middle of the rings, right and left.
    pub fn bridle(&self, cfg: &Cfg, o: &mut Vec<Op>) -> [V3; 2] {
        let along = self.head.dir(0.0, 1.0, 0.0);
        o.extend(strap(cfg, &self.face(-5.6, [0.0, 360.0], 26), along, 0.3, 0.3));
        o.extend(strap(cfg, &self.face(-1.5, [-75.0, 75.0], 14), along, 0.2, 0.3));
        [-1.0, 1.0].map(|s| {
            let line: Vec<V3> = linspace(0.0, 1.0, 9).filter_map(|t| self.face(-1.1 - 5.7 * t, [s * (62.0 + 38.0 * t); 2], 1).pop()).collect();
            let e = line[line.len() - 1];
            o.extend(strap(cfg, &line, UP, 0.15, 0.3));
            let q = e + v(0.15 * s, 0.0, 0.0);
            o.push(add(Ring(q, v(s, 0.0, 0.0), 0.62 * self.s, cfg.pick(0.32, 0.5)), 0.06));
            q
        })
    }

    /// Locks that fall from the crest to these sides. len: their length in the units of the horse.
    pub fn mane(&self, cfg: &Cfg, sides: &[f64], len: f64, seed: u64) -> Vec<Op> {
        let mut rng = Rng::new(seed);
        let mut o = Vec::new();
        let c = &self.neck.crest;
        let e = cfg.pick(0.28, 0.5);
        for i in 0..2 * c.len() - 2 {
            let q = if i % 2 == 0 { c[i / 2] } else { c[i / 2].lerp(c[i / 2 + 1], 0.5) };
            for &x in sides {
                let l = len * rng.uniform(0.8, 1.15);
                let p = [v(-0.2 * x, 0.1, -0.35), v(1.35 * x, 0.25, -0.75), v(1.95 * x, 0.45, -0.5 * l), v(2.05 * x, 0.8, -l)].map(|d| q + d * self.s);
                o.push(add(curve(&p, &[0.7 * self.s, 0.72 * self.s, 0.6 * self.s, e]), 0.15));
            }
        }
        // forelock between the ears
        for x in [-0.4, 0.15, 0.6] {
            o.push(add(self.head.tube(&[[0.5 * x, 0.3, 1.1], [x, -1.0, 1.65], [1.5 * x, -2.9, 1.25]], &[0.6 * self.s, 0.5 * self.s, e]), 0.15));
        }
        o
    }

    /// Tail that hangs from the dock, `len` long in the units of the horse, its end blown to the left by `blown`.
    pub fn tail(&self, cfg: &Cfg, len: f64, blown: f64) -> Vec<Op> {
        let s = self.s;
        let e = cfg.pick(0.3, 0.5);
        let mut o = Vec::new();
        for (i, a) in linspace(-1.0, 1.0, 5).enumerate() {
            let l = len * [0.86, 1.0, 0.92, 1.0, 0.82][i];
            let p = [
                v(0.0, -0.5, 0.2),
                v(0.4 * a, 1.0, -0.16 * l),
                v(0.95 * a + 0.35 * blown, 1.5 - 0.3 * a * a, -0.55 * l),
                v(0.75 * a + blown, 1.6 - 0.5 * a * a, -l),
            ];
            o.push(add(curve(&p.map(|d| self.dock + d * s), &[0.85 * s, 0.8 * s, 0.75 * s, e]), 0.25));
        }
        o
    }

    /// Long hair over the hooves, and thicker shins. standing: which forefeet stand on the ground.
    pub fn feathers(&self, cfg: &Cfg, standing: &[f64], shin: f64) -> Vec<Op> {
        let e = cfg.pick(0.28, 0.5);
        let mut o = Vec::new();
        for s in [-1.0, 1.0] {
            let mut feet = vec![(self.at(2.5 * s, 10.4, 6.4), self.at(2.5 * s, 9.5, 1.9))];
            if standing.contains(&s) {
                feet.push((self.at(2.3 * s, -7.8, 6.0), self.at(2.3 * s, -8.1, 1.9)));
            }
            for (knee, foot) in feet {
                o.push(add(Cone(knee, foot, shin * self.s, 1.12 * shin * self.s), 0.2));
                let n = cfg.choose(11, 7);
                for i in 0..n {
                    let (a, b) = (TAU * i as f64 / n as f64).sin_cos();
                    let d = v(a, b, 0.0) * self.s;
                    let p = [foot + UP * (1.0 * self.s) + d * 0.35, foot + d * 0.95 - UP * (0.35 * self.s), foot + d * 1.32 - UP * (1.35 * self.s)];
                    o.push(add(curve(&p, &[0.5 * self.s, 0.5 * self.s, e]), 0.12));
                }
            }
        }
        o
    }
}

/// Flat strap along these points: tubes side by side, `half` mm to either side of the line.
pub fn strap(cfg: &Cfg, p: &[V3], side: V3, half: f64, r: f64) -> Vec<Op> {
    let r = r.max(cfg.pick(0.28, 0.45));
    let d = side.unit();
    [-half, half].map(|k| add(curve(&p.iter().map(|q| *q + d * k).collect::<Vec<_>>(), &[r]), 0.08)).into()
}

/// Stirrup that hangs from a: iron with a tread. Returns the middle of the tread.
pub fn stirrup(cfg: &Cfg, o: &mut Vec<Op>, a: V3) -> V3 {
    let r = cfg.pick(0.36, 0.52);
    let c = a - UP * 1.05;
    o.push(add(Ring(c, v(0.0, 1.0, 0.0), 1.2, r), 0.08));
    let t = c - UP * 1.2;
    o.push(add(Cuboid(t, v(1.05, 0.7, cfg.pick(0.3, 0.42)), 0.12, M3::ID), 0.08));
    t
}

/// Bow of ribbon at the origin of l, across x, with two ends that hang down.
pub fn bow(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.48);
    let mut o = vec![add(Sphere(l.c, 0.55 * l.s), 0.06)];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[0.0, 0.0, 0.0], [s, -0.1, 0.65], [1.7 * s, 0.0, 0.25], [1.1 * s, 0.1, -0.35], [0.0, 0.0, 0.0]], &[r]), 0.08));
        o.push(add(l.tube(&[[0.0, 0.0, 0.0], [0.5 * s, -0.15, -0.8], [0.8 * s, 0.0, -1.7]], &[r]), 0.08));
    }
    o
}

/// Duck that walks along -y of l, its feet at the origin, 3.4 units high. look: how far the head is thrown back to look up, in units.
pub fn duck(cfg: &Cfg, l: &Local, look: f64) -> Vec<Op> {
    let k = 1.0 / l.s;
    let bill = cfg.pick(0.22, 0.42) * k;
    let mut o = vec![
        add(l.ell([0.0, 0.2, 1.05], [1.05, 1.75, 1.0]), 0.1),
        add(l.cone([0.0, 1.3, 1.3], [0.0, 2.2, 1.95], 0.55, (0.24f64).max(bill)), 0.2 * l.s),
        add(l.cone([0.0, -0.9, 1.4], [0.0, -1.25 + 0.5 * look, 2.55], 0.6, 0.5), 0.2 * l.s),
        add(l.sphere([0.0, -1.35 + 0.5 * look, 2.8], 0.68), 0.1 * l.s),
        add(l.cone([0.0, -1.7 + 0.5 * look, 2.75 + 0.2 * look], [0.0, -2.6 + 0.6 * look, 2.6 + 0.7 * look], 0.36, bill), 0.08 * l.s),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([0.85 * s, 0.45, 1.2], [0.36, 1.35, 0.68], crate::geom::rot(-10.0, 0.0, 6.0 * s)), 0.04));
        o.push(add(Ellipsoid(l.p(0.55 * s, -0.35 * s, 0.1), v(0.45, 0.75, 0.35) * l.s, l.r), 0.12 * l.s));
        o.push(add(l.sphere([0.5 * s, -1.65 + 0.5 * look, 3.05], (0.16f64).max(0.16 * k)), 0.02));
    }
    o
}
