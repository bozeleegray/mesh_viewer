//! Parts of the yuan-ti: a serpent's head that can be set at any scale, the hood of a cobra, the tail as a coiled body, poison.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::folk::Local;
use crate::kits::serpent::Serpent;
use crate::kits::sculpt::step;
use crate::sdf::{add, sub, Cone, Op, Sphere};
use crate::Cfg;

/// Frame at c whose local -y looks along `d`, with +z as near to `up` as it gets.
pub fn facing(c: V3, d: V3, up: V3, s: f64) -> Local {
    let back = -d.unit();
    let z = up.perp(back).unit();
    Local(c, M3([back.cross(z), back, z]), s)
}

/// Head of a serpent in the frame of a person's head (radius about 2, face toward -y), the jaws open by `gape` degrees.
pub fn head(cfg: &Cfg, l: &Local, gape: f64) -> Vec<Op> {
    let least = |r: f64, fdm: f64| r.max(cfg.pick(0.13, fdm) / l.s);
    let (n, k) = gape.to_radians().sin_cos();
    // point of the lower jaw: x, distance from the hinge, height
    let jaw = |x: f64, d: f64, z: f64| [x, -0.2 - d * k + z * n, -0.75 - d * n + z * k];
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.25], [1.75, 1.95, 1.25]), 0.3 * l.s),
        add(l.ell([0.0, -1.7, 0.1], [1.25, 1.95, 0.85]), 0.6 * l.s),
        add(l.ell([0.0, -2.9, 0.05], [0.85, 0.85, 0.62]), 0.4 * l.s),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.25, 0.15, -0.25], [0.75, 1.25, 0.85]), 0.4 * l.s)); // venom glands
    }
    if gape > 5.0 {
        o.push(sub(l.ell([0.0, -2.3, -0.95], [1.0, 1.9, 0.55]), 0.2 * l.s)); // palate
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[jaw(s * 1.35, -0.2, 0.0), jaw(s * 1.1, 1.4, 0.0), jaw(s * 0.4, 3.1, 0.05)], &[0.55, 0.46, 0.42]), 0.2 * l.s));
    }
    let floor = [jaw(0.0, -0.4, -0.1), jaw(0.0, 1.2, -0.15), jaw(0.0, 2.8, -0.05)];
    o.push(add(l.tube(&floor, &[1.0, 0.72, 0.45]), 0.3 * l.s));
    if gape > 5.0 {
        for s in [-1.0, 1.0] {
            let (a, b, c) = ([s * 0.6, -3.0, -0.35], [s * 0.6, -3.15, -1.05], [s * 0.55, -2.9, -1.75]);
            o.push(add(l.tube(&[a, b, c], &[least(0.3, 0.42), least(0.24, 0.4), least(0.1, 0.27)]), 0.06));
        }
    } else {
        // the lips meet in one line
        let line: Vec<[f64; 3]> = linspace(-1.0, 1.0, 13).map(|t: f64| [1.55 * t, -3.55 + 3.1 * t * t, -0.42 - 0.12 * (3.0 * t).cos()]).collect();
        o.push(sub(l.tube(&line, &[least(0.09, 0.14)]), 0.03));
    }
    // tongue: out over the chin, forked
    let r = least(0.17, 0.38);
    let tip = jaw(0.0, 4.4, 0.7);
    o.push(add(l.tube(&[jaw(0.0, 1.2, 0.25), jaw(0.0, 3.0, 0.5), tip], &[1.3 * r, 1.1 * r, r]), 0.05));
    for s in [-1.0, 1.0] {
        let e = jaw(s * 0.62, 5.3, 1.0);
        o.push(add(l.tube(&[tip, jaw(s * 0.25, 4.9, 0.8), e], &[r, r, 0.85 * r]), 0.04));
        // brow plate, eye with an upright pupil, nostril, ridge to the snout
        o.push(add(l.ell_r([s * 1.02, -1.3, 0.92], [0.55, 0.95, 0.32], crate::geom::rot(0.0, s * 14.0, s * 10.0)), 0.12 * l.s));
        o.push(add(l.sphere([s * 1.12, -1.45, 0.45], 0.47), 0.04));
        if !cfg.fdm {
            o.push(sub(l.tube(&[[s * 1.5, -1.7, 0.72], [s * 1.52, -1.72, 0.18]], &[0.09]), 0.02));
        }
        o.push(sub(l.sphere([s * 0.5, -3.55, 0.35], least(0.15, 0.2)), 0.03));
        o.push(add(l.tube(&[[s * 1.0, -2.0, 0.7], [s * 0.75, -2.8, 0.6], [s * 0.45, -3.4, 0.45]], &[0.26, 0.22, 0.2]), 0.12 * l.s));
    }
    if !cfg.fdm {
        // plates of the crown
        for x in [-0.55, 0.55] {
            o.push(sub(l.tube(&[[0.3 * x, -2.4, 0.95], [x, -0.6, 1.47], [0.7 * x, 1.1, 1.42]], &[0.07]), 0.03));
        }
    }
    o
}

/// Hood of a cobra, spread behind the head and neck by the half width `w`: ribs behind, plates in front.
pub fn hood(cfg: &Cfg, l: &Local, w: f64) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 1.0, -1.9], [w, 0.75, 3.7]), 0.4 * l.s),
        add(l.ell([0.0, 1.1, -3.6], [0.72 * w, 0.95, 2.8]), 0.5 * l.s),
        add(l.ell([0.0, 0.5, -2.4], [1.3, 1.0, 3.2]), 0.4 * l.s), // the neck in it
    ];
    let r = cfg.pick(0.24, 0.36) / l.s;
    for i in 0..5 {
        // plates of the throat
        let z = -1.9 - 0.85 * f64::from(i);
        o.push(add(l.tube(&[[-1.1, -0.1, z + 0.1], [0.0, -0.5, z], [1.1, -0.1, z + 0.1]], &[r]), 0.1));
    }
    for s in [-1.0, 1.0] {
        for (x, z) in [(0.92, -0.3), (1.0, -1.7), (0.92, -3.2)] {
            o.push(add(l.tube(&[[s * 0.5, 1.5, z + 0.2], [s * 0.6 * w * x, 1.7, z], [s * 0.93 * w * x, 1.15, z - 0.35]], &[r, r, 0.8 * r]), 0.12));
        }
        // the eye on the back of the hood
        let ring: Vec<[f64; 3]> = (0..=16).map(|i| { let (n, k) = (22.5 * f64::from(i)).to_radians().sin_cos(); [s * 1.35 + 0.6 * n, 1.72, -1.0 + 0.6 * k] }).collect();
        o.push(add(l.tube(&ring, &[r]), 0.06));
    }
    o
}

/// The tail as a serpent from its tip to the hips. The back looks out and up on the coils and to the rear at the hips; the last `end` points
/// turn from the one to the other.
pub fn tail(cfg: &Cfg, p: Vec<V3>, r: Vec<f64>, center: V3, end: usize) -> Op {
    let n = p.len();
    let back: Vec<V3> = p.iter().enumerate().map(|(i, q)| {
        let out = (*q - center).with_z(0.0).unit();
        (UP * 0.8 + out * 0.6).lerp(v(0.0, 1.0, 0.1), step((n - end) as f64, (n - 4) as f64, i as f64))
    }).collect();
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let whole = s[n - 1];
    let up = move |t: f64| back[s.partition_point(|x| *x < t * whole).min(n - 1)];
    add(Serpent::new(cfg, p, r, cfg.pick(0.26, 0.32), up), 0.2)
}

/// Ball of poison of radius r that boils and drips.
pub fn poison(cfg: &Cfg, c: V3, r: f64, seed: u64) -> Vec<Op> {
    let mut rng = crate::rng::Rng::new(seed);
    let mut o = vec![add(Sphere(c, r), 0.15)];
    for i in 0..11 {
        let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / 11.0;
        let (a, q) = (2.4 * f64::from(i), (1.0 - z * z).sqrt());
        let d = v(q * a.cos(), q * a.sin(), z);
        o.push(add(Sphere(c + d * (0.9 * r), r * rng.uniform(0.28, 0.45)), 0.1));
        if z < 0.2 {
            let e = c + d * (1.05 * r) - UP * (r * rng.uniform(0.5, 1.0));
            o.push(add(Cone(c + d * (0.95 * r), e, 0.24 * r, cfg.pick(0.2, 0.32)), 0.1));
            o.push(add(Sphere(e, cfg.pick(0.32, 0.42)), 0.05));
        }
    }
    // bubbles that rise from it
    for (x, y, z, k) in [(0.35, -0.3, 1.0, 0.3), (-0.4, 0.1, 1.05, 0.26), (0.2, -0.1, 1.4, 0.26)] {
        o.push(add(Sphere(c + v(x, y, z) * r, (k * r).max(cfg.pick(0.35, 0.45))), 0.06));
    }
    o
}

/// Way of a tail from its tip to the hips: round the center c on the ground, up in a screw, then over the back to the hips.
pub struct Coils {
    /// Center on the ground.
    pub c: V3,
    /// Distance from the center at the tip and on top.
    pub wide: [f64; 2],
    /// Angle of the tip in degrees, turns.
    pub turn: [f64; 2],
    /// Height gained, and the part of the way after which the climb begins.
    pub climb: [f64; 2],
    /// Radius at the tip and at the hips.
    pub r: [f64; 2],
    pub hips: V3,
    /// Scale of the body.
    pub s: f64,
}

impl Coils {
    pub fn way(&self) -> (Vec<V3>, Vec<f64>) {
        let (mut p, mut r) = (Vec::new(), Vec::new());
        for t in linspace(0.0, 1.0, 100) {
            let (s, c) = (self.turn[0] + 360.0 * self.turn[1] * t).to_radians().sin_cos();
            let rr = self.r[0] + (self.r[1] - self.r[0]) * t.powf(0.6);
            let q = self.wide[0] + (self.wide[1] - self.wide[0]) * step(0.0, 0.75, t);
            let k = ((t - self.climb[1]) / (1.0 - self.climb[1])).max(0.0);
            p.push(self.c + v(q * c, q * s, 0.9 * rr + self.climb[0] * (k * k * (1.6 - 0.6 * k))));
            r.push(rr);
        }
        let e = p[p.len() - 1];
        let d = (e - p[p.len() - 2]).unit();
        let (h, k) = (self.hips, self.s);
        let rise = crate::kits::folk::spline(&[e, e + d * (2.2 * k) + UP * (0.7 * k), h + v(0.9, 2.7, -3.1) * k, h + v(0.1, 1.4, -1.4) * k, h + v(0.0, 0.2, 0.8) * k], 6);
        for (i, q) in rise.iter().enumerate().skip(1) {
            p.push(*q);
            r.push(self.r[1] + 0.35 * k * i as f64 / (rise.len() - 1) as f64);
        }
        (p, r)
    }
}

/// Panics if the way has a kink.
#[cfg(test)]
pub fn assert_smooth(p: &[V3]) {
    for w in p.windows(3) {
        let (a, b) = (w[1] - w[0], w[2] - w[1]);
        assert!(a.unit().dot(b.unit()) > 0.75, "{w:?}");
    }
}
