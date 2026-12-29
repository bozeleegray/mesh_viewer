//! What the weasels share (Giant Weasel, Weasel): the long flat head with its open mouth, and the clawed paws.
use crate::geom::{rot, v, M3, V3};
use crate::kits::parts::tapered;
use crate::kits::place::Local;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::Cfg;

const SIDES: [f64; 2] = [-1.0, 1.0];

/// How the head of a weasel is set. The small parts have fixed sizes: made for a frame of scale 1.
pub struct Head {
    /// Its frame: -y forward, z up.
    pub l: Local,
    /// How wide the jaws are open, in degrees.
    pub gape: f64,
    /// How low the upper lids lie toward the nose: 0.3 scowls, below 0 they lift.
    pub scowl: f64,
}

impl Head {
    /// Lower jaw, swung down about its hinge.
    pub fn jaw(&self) -> Local {
        let l = &self.l;
        Local::new(l.p(0.0, -0.35, -0.75), l.r * rot(self.gape, 0.0, 0.0), l.s)
    }

    /// Long flat skull, full cheeks, short muzzle and open jaw.
    pub fn mass(&self) -> Vec<Op> {
        let (l, j) = (&self.l, self.jaw());
        let mut ops = vec![
            add(l.ell([0.0, 0.0, 0.0], [1.85, 2.15, 1.4]), 0.9),
            add(l.ell([0.0, -1.5, 0.05], [1.3, 1.5, 0.95]), 0.6),
            add(l.cone([0.0, -1.5, -0.1], [0.0, -3.3, -0.3], 1.0, 0.68), 0.5),
            add(l.ell([0.0, -3.2, -0.35], [0.85, 0.8, 0.55]), 0.3),
        ];
        for x in SIDES {
            ops.push(add(l.ell([x * 1.15, -0.1, -0.5], [0.95, 1.45, 0.95]), 0.6));
            ops.push(add(l.ell([x * 0.42, -3.1, -0.42], [0.52, 0.72, 0.46]), 0.2)); // whisker pad
        }
        ops.push(sub(Ellipsoid(l.p(0.0, -2.6, -1.1), v(0.95, 1.9, 0.5), l.r * rot(self.gape * 0.35, 0.0, 0.0)), 0.12));
        ops.push(add(j.cone([0.0, 0.0, -0.35], [0.0, -2.65, -0.3], 0.8, 0.52), 0.3));
        ops.push(add(j.ell([0.0, -2.65, -0.25], [0.55, 0.5, 0.42]), 0.2));
        ops.push(sub(j.ell([0.0, -1.5, 0.22], [0.4, 1.4, 0.28]), 0.1));
        ops
    }

    /// Eyes, ears, nose, teeth and whiskers.
    pub fn features(&self, cfg: &Cfg, f: &mut Field) {
        let (l, j) = (&self.l, self.jaw());
        f.add(l.ell([0.0, -3.98, -0.12], [0.5, 0.34, 0.36]), 0.06);
        for x in SIDES {
            if !cfg.fdm {
                f.sub(l.ell_r([x * 0.24, -4.3, -0.12], [0.12, 0.22, 0.13], rot(0.0, 0.0, x * 25.0)), 0.03);
                f.sub(tapered(&[l.p(0.0, -4.35, -0.35), l.p(0.0, -4.1, -0.75)], &[0.08, 0.08], 3), 0.03);
            }
            // bright eye between its lids
            let o = l.dir(x * 0.72, -0.55, 0.6);
            if let Some(e) = f.surface_point(l.p(x * 0.25, -1.55, 0.0), o, 4.0) {
                // the lids are caps of a slightly larger ball
                let fore = l.dir(0.0, -1.0, 0.0).perp(o);
                let over = o.cross(fore) * -x;
                let c = e - o * 0.27;
                f.add(Sphere(c, 0.56), 0.02);
                f.sub(Sphere(c + (o + fore * 0.25).unit() * 0.6, 0.17), 0.02);
                for (n, from) in [((over + fore * self.scowl).unit(), 0.42), (-over, 0.42)] {
                    let cap = move |p: V3| ((p - c).len() - 0.72).max(from - (p - c).dot(n));
                    f.add(Func(cap, c - V3::splat(0.75), c + V3::splat(0.75)), 0.07);
                }
            }
            // small round ear, laid back
            let m = rot(-24.0, x * 34.0, x * 24.0);
            if let Some(e) = f.surface_point(l.p(x * 0.7, 0.85, 0.0), l.dir(x * 0.85, 0.12, 0.6), 4.0) {
                let c = e + l.dir(x * 0.6, 0.2, 0.75) * 0.3;
                f.add(Ellipsoid(c, v(0.78, cfg.pick(0.42, 0.6), 0.82), l.r * m), 0.2);
                f.sub(Ellipsoid(c + l.r * m * v(0.0, -cfg.pick(0.46, 0.66), 0.08), v(0.5, 0.28, 0.54), l.r * m), 0.06);
            }
            // lips drawn up from the teeth
            f.add(tapered(&[l.p(x * 1.15, -1.0, -0.8), l.p(x * 0.95, -2.1, -0.6), l.p(x * 0.72, -3.1, -0.62), l.p(x * 0.25, -3.85, -0.6)], &[0.28, 0.28, 0.28, 0.24], 6), 0.1);
            f.add(tapered(&[j.p(x * 0.78, -0.6, 0.0), j.p(x * 0.55, -1.7, 0.0), j.p(x * 0.36, -2.6, 0.02)], &[0.28, 0.27, 0.27], 6), 0.1);
            let r = |r: f64| cfg.r_feature(r);
            f.add(tapered(&[l.p(x * 0.55, -3.3, -0.6), l.p(x * 0.57, -3.42, -1.15), l.p(x * 0.5, -3.25, -1.7)], &[r(0.28), r(0.24), cfg.tip(0.17)], 5), 0.03);
            f.add(tapered(&[j.p(x * 0.34, -2.6, 0.0), j.p(x * 0.38, -2.8, 0.55), j.p(x * 0.34, -2.65, 1.0)], &[r(0.26), r(0.22), cfg.tip(0.17)], 5), 0.03);
            for k in 0..cfg.choose(3, 0) {
                let t = f64::from(k) / 2.0;
                let a = l.p(x * (0.68 + 0.22 * t), -2.6 + 1.1 * t, -0.62);
                f.add(Cone(a, a - l.dir(0.0, 0.0, 1.0) * 0.5, 0.26, 0.13), 0.03);
            }
            // whiskers lying back along the cheek
            for k in 0..cfg.choose(3, 0) {
                let k = f64::from(k);
                let hair: Vec<V3> = (0..5)
                    .filter_map(|i| {
                        let t = f64::from(i) / 4.0;
                        let y = -3.2 + 2.5 * t;
                        let o = l.p(0.0, y, -0.25);
                        f.surface_point(o, l.dir(x, 0.0, -0.32 + 0.3 * k * (0.35 + 0.65 * t)), 3.5)
                    })
                    .collect();
                if hair.len() == 5 {
                    f.add(Tube::new(&hair, &[0.13, 0.13, 0.12, 0.1, 0.07], false), 0.03);
                }
            }
        }
    }
}

/// A paw with five clawed toes. c: middle of the palm; m: -y along the toes, z the back of the paw.
pub struct Paw {
    pub c: V3,
    pub m: M3,
    /// How far the toes fan out, in degrees.
    pub spread: f64,
}

impl Paw {
    fn toe(&self, k: usize) -> (V3, V3) {
        let a = (self.spread * (k as f64 - 2.0) / 2.0).to_radians();
        let reach = [0.85, 1.12, 1.22, 1.12, 0.85][k];
        (self.c + self.m * v(a.sin() * reach * 1.1, -a.cos() * reach, -0.08), self.m * v(a.sin(), -a.cos(), 0.0))
    }
    pub fn mass(&self) -> Vec<Op> {
        let mut ops = vec![add(Ellipsoid(self.c, v(0.88, 1.05, 0.58), self.m), 0.35)];
        ops.extend((0..5).map(|k| add(Ellipsoid(self.toe(k).0, v(0.33, 0.48, 0.38), self.m), 0.12)));
        ops
    }
    pub fn claws(&self, cfg: &Cfg, f: &mut Field) {
        let up = self.m.0[2];
        for k in 0..5 {
            let (t, d) = self.toe(k);
            let a = t + d * 0.25 + up * 0.08;
            f.add(tapered(&[a, a + d * 0.42 + up * 0.03, a + d * 0.72 - up * 0.32], &[cfg.r_feature(0.27), cfg.r_feature(0.28), cfg.tip(0.13)], 5), 0.04);
        }
    }
}
