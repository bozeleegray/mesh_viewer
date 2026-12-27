//! Jointed limbs of insects and crustaceans (`detailed/arthro.py`), and a spline body with a frame at each point
//! (`Sweep` and `spike` of `detailed/purple_worm.py`).
use crate::Cfg;
use crate::geom::{V3, interp, linspace};
use crate::kits::common::{arclen, gradient, tube_chunks};
use crate::kits::parts::HardUnion;
use crate::kits::undead::spline;
use crate::sdf::{Op, Prim, Sphere, Tube, add};

/// Round limb segment from a to b with flat ends: `r` the radii at the fractions `t` of its length. The rim of one
/// segment covers the narrower base of the next.
pub struct Podomere {
    a: V3,
    b: V3,
    t: [f64; 5],
    r: [f64; 5],
}

impl Prim for Podomere {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r.iter().copied().fold(0.0, f64::max) + 0.05);
        (self.a.min(self.b) - m, self.a.max(self.b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let l = (self.b - self.a).len();
        let d = (self.b - self.a) / l;
        let q = p - self.a;
        let s = q.dot(d);
        let side = (q - d * s).len() - interp((s / l).clamp(0.0, 1.0), &self.t, &self.r);
        side.max(-s).max(s - l)
    }
}

/// Jointed limb through pts. `prof`: per segment the radii at its base, belly and end, and the belly's place. The first
/// segment is blended into the body with `k_base`, the others are one part blended with `k_rest`.
pub fn jointed(cfg: &Cfg, ops: &mut Vec<Op>, pts: &[V3], prof: &[(f64, f64, f64, f64)], k_base: f64, k_rest: f64) {
    let n = pts.len() - 1;
    let segment = |i: usize| {
        let (ra, rm, rb, tm) = prof[i];
        let (ra, rb) = if i == n - 1 { (cfg.r_haft(ra), cfg.r_haft(rb)) } else { (ra, rb) };
        let neck = if i == 0 { 1.0 } else { 0.72 };
        let r = [ra * neck, ra, rm, rb, rb * 1.06].map(|r| r.max(cfg.pick(0.0, 0.5)));
        Podomere { a: pts[i], b: pts[i + 1], t: [0.0, 0.12, tm, 0.9, 1.0], r }
    };
    let membrane = |i: usize| {
        let r = 0.8 * prof[i - 1].2.min(prof[i].0);
        Sphere(pts[i], r.max(cfg.r_haft(0.3)).max(cfg.pick(0.0, 0.55)))
    };
    ops.push(add(segment(0), k_base));
    let rest = (1..n).flat_map(|i| [Box::new(segment(i)) as Box<dyn Prim>, Box::new(membrane(i))]);
    ops.push(add(HardUnion(rest.collect()), k_rest));
}

/// A spline body: points, tangents, back and side directions, radii, and the length up to each point.
pub struct Sweep {
    pub p: Vec<V3>,
    pub t: Vec<V3>,
    pub d: Vec<V3>,
    pub s: Vec<V3>,
    pub r: Vec<f64>,
    pub len: Vec<f64>,
}

/// Place on a `Sweep`: point, tangent, back and side directions, radius.
pub struct Station {
    pub p: V3,
    pub t: V3,
    pub d: V3,
    pub s: V3,
    pub r: f64,
}

impl Sweep {
    /// Body through `ctrl`, with a radius and a rough back direction at each of its points.
    pub fn new(ctrl: &[V3], radii: &[f64], back: &[V3]) -> Sweep {
        let p = spline(ctrl, 12);
        let k: Vec<f64> = (0..ctrl.len()).map(|i| i as f64).collect();
        let u: Vec<f64> = linspace(0.0, k[k.len() - 1], p.len()).collect();
        let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
        let hint = [0, 1, 2].map(|i| back.iter().map(|b| b[i]).collect::<Vec<_>>());
        let d: Vec<V3> = u.iter().map(|&u| V3([0, 1, 2].map(|i| interp(u, &k, &hint[i])))).zip(&t).map(|(h, &t)| (h - t * h.dot(t)).unit()).collect();
        let s = d.iter().zip(&t).map(|(d, t)| d.cross(*t)).collect();
        Sweep { r: u.iter().map(|&u| interp(u, &k, radii)).collect(), len: arclen(&p), p, t, d, s }
    }
    pub fn length(&self) -> f64 {
        self.len[self.len.len() - 1]
    }
    /// The place at length x along the body.
    pub fn at(&self, x: f64) -> Station {
        let i = self.len.partition_point(|l| *l <= x).clamp(1, self.len.len() - 1);
        let w = ((x - self.len[i - 1]) / (self.len[i] - self.len[i - 1])).clamp(0.0, 1.0);
        let mix = |a: &[V3]| a[i - 1] + (a[i] - a[i - 1]) * w;
        Station { p: mix(&self.p), t: mix(&self.t), d: mix(&self.d), s: mix(&self.s), r: self.r[i - 1] + (self.r[i] - self.r[i - 1]) * w }
    }
    /// Lengths at which the body's segments meet, each segment `pitch` body radii long.
    pub fn rings(&self, pitch: f64) -> Vec<f64> {
        let mut out = vec![0.0];
        let mut s = 0.0;
        while s < self.length() {
            s += (pitch * interp(s, &self.len, &self.r)).max(1.3);
            out.push(s);
        }
        out
    }
}

/// A point in body coordinates.
pub struct Skin {
    /// Distance to the center line.
    pub dist: f64,
    /// Length along the body.
    pub s: f64,
    /// Angle round the body: 0 on the spine, +-pi on the belly.
    pub a: f64,
    /// Body radius here.
    pub r: f64,
}

impl Sweep {
    /// Body coordinates of a point, from the nearest of the points every 0.1 mm along the center line.
    pub fn skin(&self) -> impl Fn(V3) -> Skin + Sync {
        let l = self.length();
        let fine: Vec<f64> = linspace(0.0, l, (l / 0.1) as usize + 2).collect();
        let at: Vec<Station> = fine.iter().map(|&s| self.at(s)).collect();
        move |q| {
            let (mut i, mut best) = (0, f64::INFINITY);
            for (j, c) in at.iter().enumerate() {
                let d = (q - c.p).dot(q - c.p);
                if d < best {
                    (i, best) = (j, d);
                }
            }
            let c = &at[i];
            let v = q - c.p;
            Skin { dist: best.sqrt(), s: (fine[i] + v.dot(c.t)).clamp(0.0, l), a: v.dot(c.s).atan2(v.dot(c.d)), r: c.r }
        }
    }
}

/// Number of the segment that holds length s, between the `rings` of a body.
pub fn segment(joints: &[f64], s: f64) -> usize {
    joints.partition_point(|&j| j <= s).saturating_sub(1).min(joints.len() - 2)
}

/// A slightly curved horn from `base` along d, bending towards `bend`.
pub fn spike(base: V3, d: V3, length: f64, r0: f64, r1: f64, bend: V3) -> Vec<Tube> {
    let d = d.unit();
    let t = [0.0, 0.35, 0.7, 1.0];
    tube_chunks(&t.map(|t| base + d * length * t + bend * length * t * t), &t.map(|t| r0 + (r1 - r0) * t), 6, true)
}
