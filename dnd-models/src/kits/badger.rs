//! What the badgers share (Giant Badger, Badger): the head with its striped mask, the digging paws, the coat of pointed locks.
use crate::geom::{interp, rot, smoothstep, v, M3, V3};
use crate::kits::foliage::scatter;
use crate::kits::limbs::FlatCone;
use crate::kits::parts::tapered;
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere, Tube};
use crate::Cfg;

const SIDES: [f64; 2] = [-1.0, 1.0];

/// How the head of a badger is set: its frame (-y forward, z up), and the angle of the gape in degrees.
pub struct Head {
    pub l: Local,
    pub gape: f64,
    /// Seed of the hair.
    pub seed: u64,
}

impl Head {
    /// Frame of the lower jaw, swung down about its hinge.
    pub fn jaw(&self) -> Local {
        let hinge = self.l.p(0.0, -0.5, -0.95);
        Local::new(hinge, self.l.r * rot(self.gape, 0.0, 0.0), self.l.s)
    }

    /// Skull, muzzle and jaw: a broad wedge with full cheeks.
    pub fn mass(&self) -> Vec<Op> {
        let (l, j, s) = (&self.l, self.jaw(), self.l.s);
        let mut ops = vec![
            add(l.ell([0.0, 0.0, 0.0], [2.35, 2.6, 1.85]), 0.0),
            add(l.ell([0.0, -1.7, 0.25], [1.6, 1.9, 1.15]), 0.7 * s),
            add(l.cone([0.0, -1.8, 0.0], [0.0, -4.7, -0.3], 1.3, 0.78), 0.6 * s),
            add(l.ell([0.0, -4.3, -0.35], [0.95, 0.95, 0.62]), 0.35 * s),
        ];
        for x in SIDES {
            ops.push(add(l.ell([x * 1.45, -0.2, -0.75], [1.2, 1.75, 1.15]), 0.7 * s));
        }
        if self.gape > 5.0 {
            // the open mouth, its roof arched
            ops.push(sub(Ellipsoid(l.p(0.0, -3.3, -1.45), v(1.15, 2.35, 0.62) * s, l.r * rot(self.gape * 0.35, 0.0, 0.0)), 0.15 * s));
        }
        ops.push(add(j.cone([0.0, 0.0, -0.5], [0.0, -3.35, -0.42], 0.98, 0.62), 0.35 * s));
        ops.push(add(j.ell([0.0, -3.4, -0.36], [0.66, 0.58, 0.5]), 0.2 * s));
        if self.gape > 5.0 {
            ops.push(sub(j.ell([0.0, -1.95, 0.2], [0.48, 1.7, 0.3]), 0.12 * s));
        }
        ops
    }

    /// Where p lies on the dark band of its side: 1 on it, 0 off it. The bands run from the nose over eye and ear.
    pub fn band(&self, p: V3) -> f64 {
        let q = self.l.local(p);
        if q[1] > 2.6 || q[1] < -4.9 || q[2] < -0.9 {
            return 0.0;
        }
        let a = q[0].abs().atan2(q[2] + 0.55).to_degrees();
        let (lo, hi) = (interp(q[1], &[-4.6, -2.5, 0.5, 2.0], &[28.0, 25.0, 27.0, 30.0]), interp(q[1], &[-4.6, -2.5, 0.5, 2.0], &[72.0, 74.0, 72.0, 74.0]));
        smoothstep(lo - 4.0, lo + 4.0, a) * smoothstep(hi + 4.0, hi - 4.0, a) * smoothstep(2.6, 1.6, q[1]) * smoothstep(-4.9, -4.3, q[1])
    }

    /// The bands raised over the pale stripes, both with fine short hair.
    pub fn coat(&self, cfg: &Cfg, f: &mut Field) {
        let (l, s) = (&self.l, self.l.s);
        let n = [Noise3::new(1.0, self.seed + 5), Noise3::new(1.0, self.seed + 6)];
        let (lift, hair) = (cfg.pick(0.27, 0.3) * s.sqrt(), cfg.pick(0.1, 0.0) * s);
        f.ripple(0.8 * s, |p| {
            let q = l.local(p);
            if q[1] > 3.2 || q[1] < -4.95 || q[0].abs() > 3.4 || q[2].abs() > 3.2 {
                return 0.0;
            }
            let b = self.band(p);
            // hairs run back over the skull: grooves long in y
            let g = |n: &Noise3, w: f64| (1.0 - n.at(v(q[0] / w, q[1] / (w * 6.0), q[2] / w)).abs() / 0.3).clamp(0.0, 1.0);
            let eye = (v(q[0].abs(), q[1], q[2]) - v(1.35, -2.75, 0.75)).len();
            let fade = smoothstep(3.2, 2.2, q[1]) * smoothstep(-4.9, -3.9, q[1]) * smoothstep(0.6, 1.1, eye);
            -lift * b + fade * hair * (0.12 + 1.1 * b) * (g(&n[0], 0.3) + 0.5 * g(&n[1], 0.18))
        });
    }

    /// Nose, eyes, ears, teeth and tongue.
    pub fn features(&self, cfg: &Cfg, f: &mut Field) {
        let (l, j, s) = (&self.l, self.jaw(), self.l.s);
        let r = |r: f64| cfg.r_feature(r * s);
        f.add(l.ell([0.0, -5.05, -0.12], [0.66, 0.42, 0.46]), 0.1 * s);
        for x in SIDES {
            f.sub(l.ell_r([x * 0.3, -5.45, -0.1], [0.15, 0.3, 0.17], rot(0.0, x * 25.0, 0.0)), 0.04 * s);
            // small eye under a brow, in the dark band
            let o = l.dir(x * 0.8, -0.42, 0.62);
            if let Some(e) = f.surface_point(l.p(x * 0.2, -2.3, 0.0), o, 4.0) {
                f.sub(Ellipsoid(e, v(0.5, 0.68, 0.44) * s, l.r), 0.1 * s);
                f.add(Sphere(e - o * 0.12 * s, 0.42 * s), 0.02);
                // heavy lid, low toward the nose: a scowl
                let over = l.dir(-x * 0.62, 0.0, 0.8).perp(o);
                let along = over.cross(o) * x;
                f.add(Cone(e + over * 0.36 * s - along * 0.6 * s, e + over * 0.5 * s + along * 0.6 * s, 0.22 * s, 0.22 * s), 0.2 * s);
            }
            // round ear with a thick pale rim
            let m = rot(-14.0, x * 38.0, x * 18.0);
            if let Some(e) = f.surface_point(l.p(x * 0.6, 0.9, 0.0), l.dir(x * 0.85, 0.1, 0.62), 5.0) {
                let c = e + l.dir(x * 0.6, 0.1, 0.75) * 0.22 * s;
                f.add(Ellipsoid(c, v(0.8, cfg.fdm_min(0.5, 0.68), 0.78) * s, l.r * m), 0.25 * s);
                f.sub(Ellipsoid(c + l.r * m * v(0.0, -0.44, 0.06) * s, v(0.45, 0.26, 0.45) * s, l.r * m), 0.08 * s);
            }
            if self.gape < 5.0 {
                let lips: Vec<V3> = [(0.12f64, -4.95f64, -0.75), (0.75, -4.3, -0.85), (1.15, -2.9, -0.95), (1.5, -1.6, -0.85)]
                    .iter()
                    .filter_map(|&(a, b, c)| f.surface_point(l.p(x * a * 0.3, b.max(-4.6), c + 0.15), l.dir(x, if b < -4.8 { -1.5 } else { 0.0 }, -0.2), 3.0))
                    .collect();
                if lips.len() > 1 {
                    f.sub(Tube::new(&lips, &vec![0.17 * s; lips.len()], false), 0.05);
                }
                continue;
            }
            // lips drawn up from the teeth, canines, and the shearing teeth behind them
            f.add(tapered(&[l.p(x * 1.3, -1.5, -1.05), l.p(x * 1.05, -2.9, -0.82), l.p(x * 0.78, -4.1, -0.78), l.p(x * 0.3, -4.95, -0.72)], &[0.26 * s, 0.24 * s, 0.24 * s, 0.2 * s], 6), 0.1 * s);
            f.add(tapered(&[j.p(x * 0.95, -0.7, 0.05), j.p(x * 0.68, -2.1, 0.0), j.p(x * 0.45, -3.4, 0.0)], &[0.24 * s, 0.22 * s, 0.2 * s], 6), 0.1 * s);
            f.add(tapered(&[l.p(x * 0.6, -4.2, -0.75), l.p(x * 0.62, -4.3, -1.4), l.p(x * 0.55, -4.12, -1.95)], &[r(0.3), r(0.24), cfg.pick(0.1 * s, 0.4)], 5), 0.04);
            f.add(tapered(&[j.p(x * 0.42, -3.35, 0.05), j.p(x * 0.46, -3.6, 0.7), j.p(x * 0.42, -3.5, 1.1)], &[cfg.pick(r(0.27), 0.38), cfg.pick(r(0.22), 0.36), cfg.pick(0.1 * s, 0.34)], 5), 0.04);
            for k in 0..cfg.choose(4, 0) {
                let t = f64::from(k) / 3.0;
                let (a, b) = (l.p(x * (0.72 + 0.3 * t), -3.45 + 1.5 * t, -0.85), j.p(x * (0.5 + 0.22 * t), -2.75 + 1.6 * t, 0.1));
                f.add(Cone(a, a - l.dir(0.0, 0.0, 1.0) * (0.42 + 0.14 * t) * s, r(0.24), cfg.tip(0.12 * s)), 0.04);
                f.add(Cone(b, b + j.dir(0.0, 0.0, 1.0) * (0.34 + 0.14 * t) * s, r(0.22), cfg.tip(0.12 * s)), 0.04);
            }
            for k in 0..cfg.choose(2, 0) {
                let a = x * (0.14 + 0.24 * f64::from(k));
                f.add(Cone(l.p(a, -4.75, -0.75), l.p(a, -4.8, -1.12), r(0.15), cfg.tip(0.12 * s)), 0.03);
            }
        }
        if self.gape > 5.0 {
            f.add(tapered(&[j.p(0.0, -0.4, 0.0), j.p(0.0, -1.7, 0.18), j.p(0.0, -2.9, 0.34), j.p(0.0, -3.5, 0.6)], &[0.5 * s, 0.5 * s, 0.42 * s, r(0.28)], 6), 0.08);
            if !cfg.fdm {
                f.sub(Tube::new(&[j.p(0.0, -1.4, 0.72), j.p(0.0, -2.6, 0.72), j.p(0.0, -3.4, 0.95)], &[0.07 * s; 3], false), 0.04);
            }
        }
    }

    /// Tufts behind the cheeks.
    pub fn ruff(&self, cfg: &Cfg, f: &mut Field) {
        let l = &self.l;
        for x in SIDES {
            for k in 0..6 {
                let a = (20.0 + 26.0 * f64::from(k)).to_radians();
                let o = l.dir(x * a.sin(), 0.25, a.cos() * 0.8 - 0.15);
                if let Some(p) = f.surface_point(l.p(x * 0.5, 1.0, -0.2), o, 5.0) {
                    let d = l.dir(x * a.sin() * 0.35, 1.0, -0.35);
                    f.add(FlatCone::new(p - o * 0.35 - d * 0.6, p + d * 1.0 - o * 0.05, cfg.pick(0.62, 0.8), cfg.pick(0.14, 0.45), cfg.pick(0.5, 0.95), o.cross(d)).rounded(0.2), 0.12);
                }
            }
        }
    }
}

/// Paw with five toes and digging claws. c: middle of the palm; m: -y along the toes, z the back of the paw.
/// `claw`: length of the longest claw; `spread`: how far the toes fan out, in degrees.
pub struct Paw {
    pub c: V3,
    pub m: M3,
    pub claw: f64,
    pub spread: f64,
}

impl Paw {
    fn toe(&self, k: usize) -> (V3, V3) {
        let a = (self.spread * (k as f64 - 2.0) / 2.0).to_radians();
        let reach = [1.3, 1.6, 1.7, 1.6, 1.3][k];
        (self.c + self.m * v(a.sin() * reach * 1.15, -a.cos() * reach, -0.12), self.m * v(a.sin(), -a.cos(), 0.0))
    }
    pub fn mass(&self) -> Vec<Op> {
        let mut ops = vec![add(Ellipsoid(self.c, v(1.45, 1.55, 0.85), self.m), 0.5)];
        ops.extend((0..5).map(|k| add(Ellipsoid(self.toe(k).0, v(0.5, 0.62, 0.52), self.m), 0.22)));
        ops
    }
    pub fn claws(&self, cfg: &Cfg, f: &mut Field, pads: bool) {
        let down = self.m.0[2] * -1.0;
        for k in 0..5 {
            let (t, d) = self.toe(k);
            let len = self.claw * [0.78, 0.95, 1.0, 0.95, 0.78][k];
            let a = t + d * 0.3 - down * 0.18;
            let pts = [a, a + d * len * 0.45 - down * 0.12 * len, a + d * len * 0.8 + down * 0.06 * len, a + d * len + down * 0.38 * len];
            f.add(tapered(&pts, &[cfg.r_haft(0.45), cfg.r_haft(0.42), cfg.r_feature(0.34), cfg.tip(0.2)], 6), 0.06);
            if pads {
                f.add(Ellipsoid(t + down * 0.38, v(0.38, 0.45, 0.25), self.m), 0.05);
            }
        }
        if pads {
            f.add(Ellipsoid(self.c + down * 0.72, v(1.0, 0.62, 0.32), self.m), 0.08);
            for x in SIDES {
                f.add(Ellipsoid(self.c + self.m * v(x * 0.62, 0.75, -0.6), v(0.45, 0.4, 0.3), self.m), 0.06);
            }
        }
    }
}

/// Overlapping pointed tufts laid on the skin where `keep` allows. `flow`: the way the hair lies at a point; `size`: length and half
/// width of a tuft there.
pub fn locks(cfg: &Cfg, f: &mut Field, rng: &mut Rng, keep: impl Fn(V3) -> bool, flow: impl Fn(V3) -> V3, size: impl Fn(V3) -> (f64, f64)) {
    let spots = scatter(f, cfg.pick(0.7, 0.95), rng, keep);
    let skin = Field { lo: f.lo, h: f.h, n: f.n, d: f.d.clone() };
    for (p, n) in spots {
        let back = flow(p);
        let d = back - n * back.dot(n);
        if d.len() < 0.2 {
            continue;
        }
        let (len, w) = size(p);
        let len = len * rng.uniform(0.8, 1.25);
        let d = (d.unit() + n.cross(d.unit()) * rng.uniform(-0.28, 0.28)).unit();
        let w = w * rng.uniform(0.85, 1.15);
        // the tip lies on the skin, however that curves
        let b = p + d * len * 0.8;
        let m = skin.normal(b);
        let (a, b) = (p - n * 0.16 - d * 0.2 * len, b - m * (skin.sample(b) - rng.uniform(-0.1, 0.04)));
        f.add(FlatCone::new(a, b, w, cfg.pick(0.1, 0.3), cfg.pick(0.46, 0.64), n.cross(d)).rounded(cfg.pick(0.18, 0.28)), 0.05);
    }
}
