//! The kuo-toa (#1062): scaly body, fish head, fins and webbed hands and feet of the Kuo-toa, in any stance.
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::membrane::Sheet;
use crate::kits::undead::{flat, spline};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::{PI, TAU};
use std::ops::Range;

/// Scaly skin swept along a curve with an oval section.
pub struct Swept {
    p: Vec<V3>,
    s: Vec<f64>,
    /// Half width and half depth at each point.
    r: Vec<(f64, f64)>,
    /// The way the belly faces.
    front: V3,
    /// Scale length, scales round the section, half angle of the belly plates (0: none), relief.
    scale: (f64, f64, f64, f64),
}

impl Swept {
    pub fn new(joints: &[V3], r: &[(f64, f64)], front: V3, scale: (f64, f64, f64, f64)) -> Swept {
        assert_eq!(joints.len(), r.len());
        let p = spline(joints, 6);
        let mut s = vec![0.0];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + (w[1] - w[0]).len());
        }
        let knots: Vec<f64> = (0..r.len()).map(|i| i as f64 * 6.0).collect();
        let (a, b): (Vec<f64>, Vec<f64>) = r.iter().copied().unzip();
        let r = (0..p.len()).map(|i| (interp(i as f64, &knots, &a), interp(i as f64, &knots, &b))).collect();
        Swept { p, s, r, front, scale }
    }

    /// Point of the surface seen from the axis at height z, phi radians from the front to its left, pushed out by `off`.
    pub fn on(&self, z: f64, phi: f64, off: f64) -> V3 {
        let i = self.p.partition_point(|q| q[2] < z).clamp(1, self.p.len() - 1);
        let (a, b) = (self.p[i - 1], self.p[i]);
        let c = a + (b - a) * ((z - a[2]) / (b[2] - a[2])).clamp(0.0, 1.0);
        let d = flat(phi - PI / 2.0);
        let mut t = 0.0;
        while self.at(c + d * t) < 0.0 {
            t += 0.03;
        }
        c + d * (t + off)
    }
}

impl Prim for Swept {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r.iter().fold(0.0f64, |m, r| m.max(r.0).max(r.1)) + self.scale.3);
        let lo = self.p.iter().fold(V3::splat(1e9), |m, p| m.min(*p));
        let hi = self.p.iter().fold(V3::splat(-1e9), |m, p| m.max(*p));
        (lo - r, hi + r)
    }
    fn at(&self, w: V3) -> f64 {
        let (mut best, mut at) = (f64::INFINITY, (0, 0.0));
        for i in 0..self.p.len() - 1 {
            let (d, q) = (self.p[i + 1] - self.p[i], w - self.p[i]);
            let u = (q.dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = q - d * u;
            if e.dot(e) < best {
                best = e.dot(e);
                at = (i, u);
            }
        }
        let (i, u) = at;
        let mix = |a: f64, b: f64| a + (b - a) * u;
        let m = basis(self.p[i + 1] - self.p[i], self.front); // side, front, axis
        let q = m.inv(w - self.p[i] - (self.p[i + 1] - self.p[i]) * u);
        let (rw, rd) = (mix(self.r[i].0, self.r[i + 1].0), mix(self.r[i].1, self.r[i + 1].1));
        let rad = v(rw, rd, rw.min(rd));
        let k = q.zip(rad, |a, r| a / r);
        let n = k.len();
        let d = if n < 1e-3 { -rw.min(rd) } else { n * (n - 1.0) / k.zip(rad, |a, r| a / r).len() };
        if d.abs() > 0.8 {
            return d;
        }
        let (len, count, plates, amp) = self.scale;
        let (s, phi) = (mix(self.s[i], self.s[i + 1]), q[0].atan2(q[1]));
        let (a, b) = (s / len, phi / TAU * count);
        let cell = |o: f64| {
            let (x, y) = (a + o - (a + o).round(), b + o - (b + o).round());
            (1.0 - ((x * 1.9).powi(2) + (y * 1.9).powi(2)).sqrt()).clamp(0.0, 0.45) / 0.45 * (0.75 + 0.5 * x)
        };
        let belly = ((plates - phi.abs()) / 0.12).clamp(0.0, 1.0);
        let g = s / 1.25;
        let groove = (1.0 - ((g - g.round()).abs() * 1.25 / 0.2)).clamp(0.0, 1.0);
        d - amp * (cell(0.0).max(cell(0.5)) * (1.0 - belly) - 0.9 * groove * belly)
    }
}

/// Smooth curve through the points, its radius running from r0 to r1.
pub fn taper(p: &[V3], r0: f64, r1: f64) -> Tube {
    let q = spline(p, 6);
    let rs: Vec<f64> = linspace(r0, r1, q.len()).collect();
    Tube::new(&q, &rs, true)
}

/// A fin: rays from their roots to their tips, skin between them.
pub fn fin(cfg: &Cfg, rays: &[(V3, V3)], scallop: f64, k: f64) -> Vec<Op> {
    let line = |r: &(V3, V3)| [r.0, r.0 + (r.1 - r.0) * 0.5, r.1];
    let mut ops: Vec<Op> = rays.windows(2).map(|w| add(Sheet::new(&line(&w[0]), &line(&w[1]), scallop, V3::splat(0.0), cfg.pick(0.38, 0.56)), k)).collect();
    ops.extend(rays.iter().map(|r| add(Cone(r.0, r.1, cfg.pick(0.52, 0.62), cfg.pick(0.38, 0.55)), 0.08)));
    ops
}

/// Webbed foot: heel, three toes with claws, skin between them. a: ankle, yaw: degrees outward, ground: height of the floor.
pub fn foot(cfg: &Cfg, a: V3, yaw: f64, ground: f64) -> Vec<Op> {
    let m = rot(0.0, 0.0, yaw);
    let g = 0.55;
    let c = v(a[0], a[1], ground) + UP * g;
    let mut ops = vec![add(Ellipsoid(c + m * v(0.0, 0.3, 0.1), v(0.85, 1.05, 0.7), m), 0.4)];
    let tips = [v(-1.75, -3.1, 0.0), v(0.0, -3.9, 0.0), v(1.75, -3.1, 0.0)].map(|p| c + m * p);
    let rays = tips.map(|t| spline(&[c + m * v(0.0, -0.3, 0.35), c + (t - c) * 0.55 + UP * 0.28, t - UP * 0.05], 4));
    for w in rays.windows(2) {
        ops.push(add(Sheet::new(&w[0], &w[1], 0.25, -UP * 0.2, cfg.pick(0.36, 0.56)), 0.1));
    }
    for r in &rays {
        let rs: Vec<f64> = linspace(0.68, 0.46, r.len()).collect();
        ops.push(add(Tube::new(r, &rs, true), 0.12));
        ops.push(add(Sphere(r[4], 0.68), 0.12)); // toe joint
        let (t, d) = (r[r.len() - 1], (r[r.len() - 1] - c).unit());
        ops.push(add(Cone(t + UP * 0.1, t + d * 0.75 - UP * 0.15, 0.36, cfg.tip(0.18)), 0.05)); // claw
    }
    ops
}

/// The head. c: its middle, m: left, back, up.
pub fn head(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let e = |x: f64, y: f64, z: f64, a: f64, b: f64, d: f64, tilt: f64| Ellipsoid(p(x, y, z), v(a, b, d), m * rot(tilt, 0.0, 0.0));
    // the skull carries smaller scales, fading out toward the face
    let n = cfg.pick(1.0, 0.7);
    let scales = move |w: V3| {
        let q = m.inv(w - c);
        let (lon, lat) = (q[0].atan2(q[2]) * 2.9 * n, q[1] * 1.15 * n);
        let cell = |o: f64| {
            let (x, y) = (lat + o - (lat + o).round(), lon + o - (lon + o).round());
            (1.0 - 1.9 * x.hypot(y)).clamp(0.0, 0.45) / 0.45 * (0.75 + 0.5 * x)
        };
        -0.15 * cell(0.0).max(cell(0.5)) * ((q[1] + 0.3) / 1.2).clamp(0.0, 1.0)
    };
    let mut ops = vec![
        add(Displace(e(0.0, 0.7, 0.2, 2.6, 2.9, 2.5, 0.0), scales, 0.16), 0.8),
        add(e(0.0, -1.7, 0.35, 2.05, 2.1, 1.45, 12.0), 0.8),  // snout
        add(e(0.0, -1.35, -1.75, 2.3, 2.5, 1.3, -8.0), 0.6), // heavy lower jaw, jutting out
    ];
    // the mouth: wide, the corners drawn down
    let gape = move |w: V3| {
        let q = m.inv(w - c);
        let mid = -0.72 - 0.13 * q[0] * q[0] + 0.05 * (q[1] + 3.0);
        ((q[2] - mid).abs() - 0.36 - 0.05 * (-q[1] - 1.0).max(0.0)).max(q[1] + 0.9).max(q[0].abs() - 2.5) * 0.85
    };
    let b = V3::splat(4.6);
    ops.push(sub(Func(gape, c - b, c + b), 0.12));
    ops.push(add(e(0.0, -1.0, -0.8, 1.7, 1.75, 0.9, 0.0), 0.05)); // the dark of the throat, closed off
    let lip = |wide: f64, z: f64, y: f64, r: f64| {
        let q: Vec<V3> = (0..=16)
            .map(|i| {
                let a = -1.35 + 2.7 * i as f64 / 16.0;
                let x = wide * a.sin();
                p(x, y - 2.25 * a.cos(), z - 0.13 * x * x)
            })
            .collect();
        Tube::new(&q, &vec![r; q.len()], true)
    };
    ops.push(add(lip(1.88, -0.22, -1.15, 0.29), 0.25));
    ops.push(add(lip(2.12, -1.32, -1.4, 0.33), 0.3));
    // needle teeth in the lower jaw
    for x in if cfg.fdm { &[-1.2, 0.0, 1.2][..] } else { &[-1.6, -0.95, -0.32, 0.32, 0.95, 1.6] } {
        let y = -1.25 - 2.25 * (1.0 - (x / 2.12f64).powi(2)).sqrt();
        ops.push(add(Cone(p(*x, y, -1.2 - 0.13 * x * x), p(*x, y + 0.05, -0.45 - 0.13 * x * x), cfg.pick(0.31, 0.5), cfg.pick(0.2, 0.42)), 0.04));
    }
    for sx in [-1.0, 1.0] {
        // bulging eyes set wide, each in a fleshy ring, with a slit pupil
        let o = p(sx * 2.0, -0.95, 1.35);
        let d = m * v(sx * 0.8, -0.58, 0.16).unit();
        ops.push(add(Sphere(o, 1.42), 0.35));
        ops.push(add(Ring(o + d * 0.55, d, 1.24, 0.3), 0.12));
        ops.push(add(Sphere(o + d * 0.22, 1.24), 0.03));
        ops.push(sub(Ellipsoid(o + d * 1.48, v(0.24, 0.62, 0.3), basis(d, m.0[2])), 0.04));
        ops.push(sub(Sphere(p(sx * 0.55, -3.45, 1.2), 0.2), 0.08)); // nostril
        // gill cover: a plate whose rear edge stands off, slits behind it
        for (i, y) in [0.75, 1.45, 2.15].into_iter().enumerate() {
            let i = i as f64;
            let slit = [p(sx * (2.72 - 0.12 * i), y, 0.1), p(sx * (2.68 - 0.13 * i), y + 0.35, -0.7), p(sx * (2.25 - 0.13 * i), y + 0.1, -1.6)];
            ops.push(sub(taper(&slit, 0.3, 0.26), 0.1));
        }
        // cheek fin
        let root = |z: f64| p(sx * 2.0, 1.9, z + 0.4);
        let rays = [(root(1.0), p(sx * 4.0, 3.1, 2.8)), (root(0.3), p(sx * 4.6, 3.4, 1.1)), (root(-0.5), p(sx * 4.2, 3.2, -0.8))];
        ops.extend(fin(cfg, &rays, 0.28, 0.12));
        // barbels
        let r = cfg.pick(0.34, 0.52);
        ops.push(add(taper(&[p(sx * 1.35, -3.0, -1.75), p(sx * 1.75, -3.4, -2.7), p(sx * 1.6, -3.0, -3.7), p(sx * 2.0, -3.1, -4.4)], r + 0.06, r), 0.12));
    }
    ops
}

/// A scallop shell: center, frame (its face looks along the third axis, the hinge is at -second), radius.
pub fn scallop(cfg: &Cfg, c: V3, m: M3, r: f64) -> Op {
    let ribs = cfg.pick(13.0, 9.0);
    let lift = cfg.pick(0.0, 0.25);
    let f = move |w: V3| {
        let q = m.inv(w - c);
        let (x, y) = (q[0], q[1] + r * 0.8);
        let (rad, a) = (x.hypot(y), x.atan2(y));
        let edge = r * 1.75 * (1.0 - 0.13 * a * a) + 0.05 * (a * ribs).cos();
        let dome = 0.5 * (1.0 - (rad / (r * 1.75) - 0.45).powi(2) * 1.9) + 0.1 * (a * ribs).cos() * (rad / r - 0.25).clamp(0.0, 1.0) + lift;
        ((rad - edge).max(a.abs() * rad - 1.05 * rad).max(q[2] - dome).max(-q[2] - 0.9)) * 0.75
    };
    let e = V3::splat(r * 1.5 + 0.6);
    add(Func(f, c - e, c + e), 0.04)
}

/// How a kuo-toa stands. Everything but `o` counts from `o`; right side first.
pub struct Stance {
    /// Middle of the body on the ground.
    pub o: V3,
    /// How far the neck is from its place over the hips.
    pub lean: V3,
    /// Ankles, and how far the feet turn (degrees).
    pub feet: [(V3, f64); 2],
    /// Shoulder, elbow, wrist.
    pub arms: [[V3; 3]; 2],
    /// Middle of the head, and its turn.
    pub head: (V3, M3),
}

/// Points on the trunk where its gear and its fins go.
pub struct Marks {
    strap: Vec<V3>,
    belt: Vec<V3>,
    shells: Vec<V3>,
    spine: Vec<V3>,
    pouch: V3,
    /// Middle of the breast.
    pub breast: V3,
}

/// Trunk, legs and arms, without the hands.
pub fn body(cfg: &Cfg, st: &Stance) -> (Vec<Op>, Marks) {
    let b = |x: f64, y: f64, z: f64| st.o + v(x, y, z);
    let t = |x: f64, y: f64, z: f64| b(x, y, z) + st.lean * ((z - 5.7) / 10.7);
    let floor = st.o[2];
    let amp = cfg.pick(0.17, 0.2);
    let len = cfg.pick(1.15, 1.6);
    let front = v(0.0, -1.0, 0.0);
    let trunk = Swept::new(
        &[t(0.0, 0.9, 5.7), t(0.0, 0.6, 7.0), t(0.0, -0.1, 9.2), t(0.0, 0.1, 11.6), t(0.0, 0.1, 13.4), t(0.1, -0.7, 15.0), t(0.2, -1.4, 16.4)],
        &[(1.9, 1.6), (2.65, 2.15), (3.0, 2.85), (2.95, 2.5), (2.9, 2.15), (2.3, 2.0), (2.1, 2.0)],
        front,
        (len, cfg.pick(18.0, 13.0), 0.8, amp),
    );
    // straps and belt follow the trunk; the points are taken before it moves into the list
    let marks = Marks {
        strap: (0..=40).map(|i| { let a = TAU * i as f64 / 40.0; trunk.on(floor + 10.6 + 2.6 * (a + 0.75 * PI).cos(), a, 0.12) }).collect(),
        belt: (0..=40).map(|i| trunk.on(floor + 7.5, TAU * i as f64 / 40.0, 0.1)).collect(),
        shells: [-1.15, -0.62, 0.62, 1.15].iter().map(|a| trunk.on(floor + 7.3, *a, 0.65)).collect(),
        spine: [6.8, 8.6, 10.4, 12.2, 13.9].iter().map(|z| trunk.on(floor + *z, PI, -0.3)).collect(),
        pouch: trunk.on(floor + 7.0, -PI * 0.55, 0.5),
        breast: trunk.on(floor + 11.4, 0.0, 0.0),
    };
    let mut ops = vec![add(trunk, 0.0)];

    // legs: bent, on long webbed feet
    for (sx, (ankle, yaw)) in [-1.0, 1.0].into_iter().zip(st.feet) {
        let ankle = st.o + ankle;
        let (hip, knee) = (b(sx * 1.5, 0.7, 6.4), v(ankle[0] - sx * 0.05, ankle[1] - 2.2, floor + 4.6));
        let q = [hip, (hip + knee) * 0.5 + v(sx * 0.35, 0.1, 0.25), knee, (knee + ankle) * 0.5 + v(0.0, 0.35, 0.0), ankle];
        let r = [(1.65, 1.75), (1.6, 1.65), (1.12, 1.15), (1.05, 1.15), (0.72, 0.78)];
        ops.push(add(Swept::new(&q, &r, v(0.0, -1.0, 0.3), (len * 0.9, cfg.pick(9.0, 7.0), 0.0, amp * 0.9)), 0.45));
        ops.push(add(Ellipsoid(knee + v(0.0, -0.55, 0.1), v(0.75, 0.6, 0.8), M3::ID), 0.3));
        ops.extend(foot(cfg, ankle, yaw, floor));
        // fin on the calf
        let c = |t: f64| knee + (ankle - knee) * t + v(0.0, 0.75, 0.2);
        ops.extend(fin(cfg, &[(c(0.2), c(0.2) + v(sx * 0.3, 1.5, 1.1)), (c(0.5), c(0.5) + v(sx * 0.4, 1.8, 0.5)), (c(0.8), c(0.8) + v(sx * 0.2, 1.1, 0.0))], 0.25, 0.12));
    }

    // arms
    for (i, arm) in st.arms.into_iter().enumerate() {
        let [sh, el, wr] = arm.map(|p| st.o + p);
        let sx = if i == 0 { -1.0 } else { 1.0 };
        let q = [sh, (sh + el) * 0.5 + v(sx * 0.15, 0.0, 0.1), el, (el + wr) * 0.5, wr];
        let r = [(1.35, 1.35), (1.1, 1.1), (0.88, 0.88), (0.92, 0.88), (0.64, 0.64)];
        ops.push(add(Swept::new(&q, &r, v(0.0, -1.0, 0.2), (len * 0.85, cfg.pick(7.0, 5.0), 0.0, amp * 0.85)), 0.4));
        // elbow fin
        let c = |t: f64| el + (wr - el) * t + v(0.0, 0.5, -0.1);
        let out = v(sx * 0.5, 1.0, -0.15).unit();
        ops.extend(fin(cfg, &[(c(0.0), c(0.0) + out * 2.3 + UP * 0.5), (c(0.25), c(0.25) + out * 2.1), (c(0.5), c(0.5) + out * 1.3)], 0.25, 0.12));
    }
    (ops, marks)
}

/// Hand closed round a haft at `grip` that runs along d. palm: from the haft to the ball of the hand, which the wrist joins;
/// turn: 1 for the right hand, -1 for the left one.
pub fn grip(cfg: &Cfg, grip: V3, d: V3, palm: V3, turn: f64) -> Vec<Op> {
    let m = basis(d, palm); // second axis: toward the palm
    let side = m.0[0] * turn;
    let mut ops = vec![add(Ellipsoid(grip + m.0[1] * 0.85, v(0.95, 0.7, 1.3), m), 0.3)];
    for i in 0..4 {
        let c = grip + d * (0.95 - 0.68 * i as f64);
        let arc: Vec<V3> = (0..=8).map(|j| { let a = PI * (0.5 - 1.3 * j as f64 / 8.0); c + (side * a.cos() + m.0[1] * a.sin()) * 0.92 - d * (0.03 * j as f64) }).collect();
        if i < 3 {
            ops.push(add(Tube::new(&arc, &[0.42, 0.42, 0.42, 0.41, 0.4, 0.39, 0.38, 0.37, 0.35].map(|r: f64| cfg.fdm_min(r, 0.54)), true), 0.06));
        } else {
            let arc: Vec<V3> = (0..=5).map(|j| { let a = PI * (0.5 + 0.8 * j as f64 / 5.0); grip + d * (0.55 + 0.08 * j as f64) + (side * a.cos() + m.0[1] * a.sin()) * 0.95 }).collect();
            ops.push(add(Tube::new(&arc, &[0.48, 0.46, 0.44, 0.42, 0.4, 0.37], true), 0.06)); // thumb
        }
    }
    ops
}

/// Webbed hand laid on something round, its fingers spread and bent down over it. m: its frame, the third axis along the back
/// of the hand, away from what it lies on; the fingers point to about 40 degrees from the first axis toward minus the second.
pub fn splayed(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(c + m * v(-0.1, 0.0, 0.15), v(1.05, 0.95, 0.55), m * rot(0.0, 8.0, 0.0)), 0.25)];
    let n = m.0[2];
    let rays: Vec<Vec<V3>> = [(-1.75, 1.0), (-1.05, 1.12), (-0.35, 1.15), (0.4, 1.0)]
        .iter()
        .map(|(a, l)| { let o = m * flat(*a); spline(&[c + o * 0.4 + n * 0.2, c + o * (1.15 * l) + n * 0.1, c + o * (1.75 * l) - n * 0.25, c + o * (2.15 * l) - n * 0.85], 4) })
        .collect();
    for w in rays.windows(2) {
        let n = 9;
        ops.push(add(Sheet::new(&w[0][..n], &w[1][..n], 0.3, V3::splat(0.0), cfg.pick(0.34, 0.5)), 0.08));
    }
    for r in &rays {
        let rs: Vec<f64> = linspace(cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.54), r.len()).collect();
        ops.push(add(Tube::new(r, &rs, true), 0.08));
    }
    ops
}

/// Harness, belt with cowries, pouch, loincloth.
pub fn dress(cfg: &Cfg, st: &Stance, marks: &Marks) -> Vec<Op> {
    let rope = |q: &[V3], r: f64| Tube::new(q, &vec![r; q.len()], true);
    let mut ops = vec![add(rope(&marks.strap, cfg.pick(0.42, 0.6)), 0.06), add(rope(&marks.belt, cfg.pick(0.46, 0.58)), 0.06)];
    ops.push(add(Ellipsoid(marks.pouch, v(0.7, 1.0, 1.1), M3::ID), 0.12));
    let (cfg, o) = (*cfg, st.o);
    let front_y = marks.belt[0][1];
    let back_y = marks.belt[20][1];
    for (y0, sy, bottom) in [(front_y, -1.0, 2.7), (back_y, 1.0, 3.2)] {
        let cloth = move |p: V3| {
            let z = p[2] - o[2];
            let (x, t) = (p[0] - o[0], (7.6 - z) / 4.5);
            let y = y0 + sy * (0.1 + 0.25 * t) + (cfg.pick(0.08, 0.05) + 0.13 * t) * (x * 3.9 + 0.4).sin();
            let hem = bottom + 0.3 * (x * 2.9 + sy).sin();
            ((p[1] - y).abs() - cfg.pick(0.47, 0.66)).max(x.abs() - 1.45 - 0.25 * t).max(hem - z).max(z - 7.5) * 0.8
        };
        ops.push(add(Func(cloth, v(o[0] - 2.0, y0 - 1.2, o[2] + 2.2), v(o[0] + 2.0, y0 + 1.2, o[2] + 7.6)), 0.25));
    }
    for c in &marks.shells {
        // cowries, each with its slit
        let n = v(c[0] - o[0], c[1] - o[1] - 0.3, 0.0).unit();
        ops.push(add(Ellipsoid(*c - UP * 0.35, v(0.62, 0.95, cfg.pick(0.6, 0.75)), basis(n, UP)), 0.05));
        if !cfg.fdm {
            ops.push(sub(Cone(*c + n * 0.62 + UP * 0.15, *c + n * 0.62 - UP * 0.85, 0.15, 0.15), 0.04));
        }
    }
    ops
}

/// The rays of the crest from the brow to the hips; the first four stand on the head.
pub const CREST: Range<usize> = 0..9;

/// Head, and these rays of the crest.
pub fn head_and_crest(cfg: &Cfg, st: &Stance, marks: &Marks, keep: Range<usize>) -> Vec<Op> {
    let (hc, hm) = (st.o + st.head.0, st.head.1);
    let mut ops = head(cfg, hc, hm);
    let h = |y: f64, z: f64| hc + hm * v(0.0, y, z);
    let mut rays = vec![(h(-1.2, 1.7), h(-0.7, 3.5)), (h(0.0, 2.2), h(1.1, 5.0)), (h(1.3, 2.2), h(3.1, 5.2)), (h(2.4, 1.5), h(4.8, 3.9))];
    for (i, s) in marks.spine.iter().rev().enumerate() {
        let l = [2.5, 2.3, 2.0, 1.6, 1.1][i];
        rays.push((*s, *s + v(0.0, 1.0, 0.55).unit() * (l + 0.3)));
    }
    ops.extend(fin(cfg, &rays[keep], 0.25, 0.12));
    ops
}

/// Height of wet, worn rock over (x, y), about 0.5 mm: the floor of the scenes.
pub fn rock(cfg: &Cfg, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (big, fine) = (Noise3::new(3.1, seed), Noise3::new(0.8, seed + 1));
    let k = cfg.pick(0.07, 0.03);
    move |x, y| (0.5 + 0.16 * big.at(v(x, y, 0.0)) + k * fine.at(v(x, y, 4.0))).clamp(0.2, 0.8)
}

/// Shaft of driftwood from a to b with n turns of cord round its upper end.
pub fn shaft(cfg: &Cfg, a: V3, b: V3, r: f64, n: usize) -> Vec<Op> {
    let (d, l) = ((b - a).unit(), (b - a).len());
    let side = d.cross(v(0.0, 1.0, 0.0)).unit();
    let r = cfg.r_haft(r);
    let pts: Vec<V3> = (0..=10).map(|i| a + d * (l * i as f64 / 10.0) + side * (0.09 * (i as f64 * 2.1).sin())).collect();
    let mut ops = vec![add(Tube::new(&pts, &[r; 11], true), 0.0)];
    ops.extend((0..n).map(|i| add(Ring(b - d * (0.9 + 0.48 * i as f64), d, r + 0.08, cfg.pick(0.29, 0.4)), 0.04)));
    ops
}
